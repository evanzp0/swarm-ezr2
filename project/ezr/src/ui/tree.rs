use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph};
use ratatui::Frame;

use super::{
    panel_border_style, panel_title_style, ACCENT, DIM, DIM2, FG, FOCUS_BORDER, GREEN, SEL_BG,
    YELLOW,
};
use crate::scrollbar::{Arrow as SbArrow, Bar as SbBar};
use crate::ui::scrollable_panel::{ScrollablePanel, ScrollbarMode};
use crate::ui::text::{fmt_size, truncate, w};

pub struct TreeRow {
    pub depth: usize,

    pub is_dir: bool,

    pub name: String,

    pub size: u64,

    pub selected: bool,

    pub partial: bool,

    pub expanded: bool,

    /// 下载进度（0.0–1.0；Some = 修改对话框渲染行尾「下载进度」列，
    /// None = 无进度语义（添加对话框）不渲染该列；FR-02-03 v1.17/D109）
    pub progress: Option<f64>,
}

pub struct TreePanelRendered {
    pub inner: Rect,

    pub sb: Option<SbBar>,

    pub row_rects: Vec<(Rect, usize)>,
}

fn tree_mark(snap: &TreeRow) -> (&'static str, Color) {
    if snap.is_dir {
        if snap.selected {
            ("[x]", GREEN)
        } else if snap.partial {
            ("[-]", YELLOW)
        } else {
            ("[ ]", DIM2)
        }
    } else if snap.selected {
        ("[x]", GREEN)
    } else {
        ("[ ]", DIM2)
    }
}

fn tree_dir_arrow(snap: &TreeRow, is_cursor: bool) -> Option<Span<'static>> {
    if !snap.is_dir {
        return None;
    }
    Some(Span::styled(
        if snap.expanded { "▾ " } else { "▸ " },
        Style::default().fg(if is_cursor { Color::White } else { ACCENT }),
    ))
}

fn tree_name_span(name: &str, is_dir: bool, is_cursor: bool) -> Span<'static> {
    let bold = if is_dir || is_cursor {
        Modifier::BOLD
    } else {
        Modifier::empty()
    };
    Span::styled(
        name.to_string(),
        Style::default()
            .fg(if is_cursor { Color::White } else { FG })
            .add_modifier(bold),
    )
}

fn tree_size_span(size_str: &str, is_cursor: bool) -> Span<'static> {
    Span::styled(
        size_str.to_string(),
        Style::default().fg(if is_cursor { Color::White } else { DIM }),
    )
}

fn tree_prog_spans(prog: &str, is_cursor: bool) -> Vec<Span<'static>> {
    vec![
        Span::raw("  "),
        Span::styled(
            prog.to_string(),
            Style::default().fg(if is_cursor { Color::White } else { DIM }),
        ),
    ]
}

pub(crate) fn draw_tree_panel(
    f: &mut Frame,
    rect: Rect,
    title: &str,
    caption: &str,
    focused: bool,
    pressed_v: Option<SbArrow>,
    rows: &[TreeRow],
    cursor: usize,
    scroll: usize,
    visible: usize,
) -> TreePanelRendered {
    let mut sb = ScrollablePanel::new(ScrollbarMode::Vertical);
    sb.thumb(if focused { FOCUS_BORDER } else { super::BORDER })
        .pressed_v(pressed_v);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(panel_border_style(focused))
        .title(Span::styled(title.to_string(), panel_title_style(focused)));
    let inner = sb.render_block(f, rect, block);

    let cap_text = format!(" {caption} ");
    let cap_w = w(&cap_text) as u16;
    if rect.width > cap_w + 2 {
        let cap_rect = Rect {
            x: rect.x + rect.width - 1 - cap_w,
            y: rect.y + rect.height - 1,
            width: cap_w,
            height: 1,
        };
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(cap_text, Style::default().fg(DIM)))),
            cap_rect,
        );
    }

    let mut row_rects = Vec::new();
    // 「下载进度」列（FR-02-03 v1.17/D109）：任一行携带进度即整列渲染（列
    // 宽 6 = "100.0%"，右对齐于内容区行尾；尺寸列左移、与进度列 2 列
    // 间隔；样式随尺寸列 DIM 族）；无进度语义（添加对话框）不占宽度
    let show_prog = rows.iter().any(|r| r.progress.is_some());
    for vi in 0..visible.min(inner.height as usize) {
        let i = scroll + vi;
        let Some(snap) = rows.get(i) else { break };
        let y = inner.y + vi as u16;
        let is_cursor = i == cursor;
        let row_rect = Rect {
            x: inner.x,
            y,
            width: inner.width,
            height: 1,
        };
        let content_w = (row_rect.width as usize).saturating_sub(4);
        let indent = "  ".repeat(snap.depth.min(8));
        let (mark, mark_color) = tree_mark(snap);
        let head_w = w(&indent) + 4 + 1 + usize::from(snap.is_dir) * 2;
        let size_str = fmt_size(snap.size);
        let prog_str = show_prog
            .then(|| {
                snap.progress
                    .map(|p| format!("{:5.1}%", (p * 100.0).clamp(0.0, 100.0)))
            })
            .flatten();
        let prog_w = prog_str.as_ref().map_or(0, |s| 2 + w(s));
        let name_disp = if snap.is_dir {
            format!("{}/", snap.name)
        } else {
            snap.name.clone()
        };
        let name_budget = content_w
            .saturating_sub(head_w + w(&size_str) + prog_w)
            .max(4);
        let name = truncate(&name_disp, name_budget);
        let pad = content_w.saturating_sub(head_w + w(&name) + w(&size_str) + prog_w);
        let mut spans = Vec::new();
        spans.push(Span::raw("  "));
        spans.push(Span::styled(indent.clone(), Style::default().fg(DIM2)));
        spans.push(Span::styled(
            mark.to_string(),
            Style::default().fg(mark_color).add_modifier(if is_cursor {
                Modifier::BOLD
            } else {
                Modifier::empty()
            }),
        ));
        spans.push(Span::styled(" ", Style::default()));
        if let Some(arrow) = tree_dir_arrow(snap, is_cursor) {
            spans.push(arrow);
        }
        spans.push(tree_name_span(&name, snap.is_dir, is_cursor));
        let size_pad = format!("{}{}", " ".repeat(pad), size_str);
        spans.push(tree_size_span(&size_pad, is_cursor));
        if let Some(ps) = &prog_str {
            spans.extend(tree_prog_spans(ps, is_cursor));
        }
        let mut para = Paragraph::new(Line::from(spans));
        if is_cursor {
            para = para.style(Style::default().bg(SEL_BG));
        }
        f.render_widget(para, row_rect);
        row_rects.push((row_rect, i));
    }

    sb.vertical(rows.len(), visible.max(1), scroll);
    let bar = sb.render_bars(f, rect).vertical;

    TreePanelRendered {
        inner,
        sb: bar,
        row_rects,
    }
}

#[cfg(test)]
mod tests {
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    use super::*;

    fn row(name: &str, depth: usize, is_dir: bool, size: u64, selected: bool) -> TreeRow {
        TreeRow {
            depth,
            is_dir,
            name: name.to_string(),
            size,
            selected,
            partial: false,
            expanded: false,
            progress: None,
        }
    }

    #[test]
    fn progress_column_renders_right_aligned_when_any_row_carries_progress() {
        // FR-02-03 v1.17/D109⑥：任一行携带进度即整列渲染——列宽 6（"100.0%"）、
        // 与尺寸列 2 列间隔、右对齐于行尾；样式随尺寸列 DIM 族。
        let mut full = row("a.txt", 1, false, 5, true);
        full.progress = Some(1.0);
        let mut part = row("b.bin", 1, false, 7, true);
        part.progress = Some(1.0 / 7.0);
        let rows = vec![full, part];
        let mut term = Terminal::new(TestBackend::new(60, 20)).unwrap();
        term.draw(|f| {
            draw_tree_panel(
                f,
                Rect::new(2, 2, 44, 6),
                " 选择下载文件 ",
                "已选 2 个文件，共 12 B",
                true,
                None,
                &rows,
                0,
                0,
                4,
            );
        })
        .unwrap();
        let s = term.backend().to_string();
        assert!(s.contains("100.0%"), "灌满文件行 100.0%: {s}");
        assert!(s.contains("14.3%"), "部分灌文件行 1/7 = 14.3%: {s}");
        let a_line = s.lines().find(|l| l.contains("a.txt")).expect("a.txt 行");
        let seg = a_line.split('│').nth(1).unwrap_or(a_line);
        assert!(seg.contains("5 B  100.0%"), "与尺寸列 2 列间隔: {seg:?}");
        assert!(
            seg.trim_end().ends_with("100.0%"),
            "进度列右对齐于行尾（尾随仅 padding）: {seg:?}"
        );
    }

    #[test]
    fn no_progress_column_when_no_row_carries_progress() {
        // D109①：无进度语义（添加对话框 progress = None）不占宽度——名称预算
        // 不让位，行尾无百分比形态。
        let rows = vec![
            row("a.txt", 1, false, 5, true),
            row("b.bin", 1, false, 7, true),
        ];
        let mut term = Terminal::new(TestBackend::new(60, 20)).unwrap();
        term.draw(|f| {
            draw_tree_panel(
                f,
                Rect::new(2, 2, 44, 6),
                " 选择下载文件 ",
                "已选 2 个文件，共 12 B",
                true,
                None,
                &rows,
                0,
                0,
                4,
            );
        })
        .unwrap();
        let s = term.backend().to_string();
        assert!(!s.contains("100.0%"), "无进度列: {s}");
        assert!(!s.contains("%"), "无任何百分比形态: {s}");
        let a_line = s.lines().find(|l| l.contains("a.txt")).expect("a.txt 行");
        let seg = a_line.split('│').nth(1).unwrap_or(a_line);
        assert!(
            seg.trim_end().ends_with("5 B"),
            "尺寸列仍右对齐行尾（名称预算不让位）: {seg:?}"
        );
    }

    #[test]
    fn renders_marks_caption_and_row_rects() {
        let rows = vec![
            row("tor", 0, true, 12, false),
            row("a.txt", 1, false, 5, true),
        ];
        let mut term = Terminal::new(TestBackend::new(60, 20)).unwrap();
        let mut rendered_cell: Option<TreePanelRendered> = None;
        term.draw(|f| {
            rendered_cell = Some(draw_tree_panel(
                f,
                Rect::new(2, 2, 40, 7),
                " 选择下载文件 ",
                "已选 1 个文件，共 5 B",
                true,
                None,
                &rows,
                1,
                0,
                5,
            ));
        })
        .unwrap();
        let rendered = rendered_cell.expect("渲染产物");
        let s = term.backend().to_string();
        assert!(s.contains("选择下载文件"), "左上标题: {s}");
        assert!(s.contains("已选 1 个文件，共 5 B"), "右下统计: {s}");
        assert!(s.contains("tor/"), "目录名带尾斜杠: {s}");
        assert!(s.contains("a.txt"));
        assert!(s.contains("[x]"), "选中标记: {s}");
        assert!(s.contains("[ ]"), "未选标记: {s}");
        assert_eq!(rendered.row_rects.len(), 2, "逐行热区");
        assert!(rendered.sb.is_none(), "2 行不超 5 可视行无滚动条");
    }
}
