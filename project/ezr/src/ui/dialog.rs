use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph};
use ratatui::Frame;

use super::btn::{clip_wide_at_edges, draw_button_row};
use super::delete::draw_delete_dialog;
use super::multiline::draw_multi_line_input;
use super::text::{pad_right, truncate, w};
use super::{
    panel_border_style, panel_title_style, popup_frame, PopupSlot, ACCENT, DIM, DIM2, FG, YELLOW,
};
use crate::app::{App, DialogKind, FieldWin};
use crate::model::checksum::checksum_dropdown;
use crate::scrollbar::Arrow as SbArrow;
use crate::textfield::TextInput;

fn dropdown_rect(area: Rect, inner: Rect, type_row_y: u16, pw: u16, ph: u16) -> Rect {
    let mut py = type_row_y + 1;
    if py + ph > area.y + area.height {
        py = type_row_y.saturating_sub(ph);
    }
    let px = (inner.x + 9)
        .min(area.x + area.width.saturating_sub(pw + 1))
        .max(area.x + 1);
    let y = py.max(area.y);
    Rect {
        x: px,
        y,
        width: pw.min(area.x + area.width.saturating_sub(px)),
        height: ph.min(area.y + area.height.saturating_sub(y)),
    }
}

fn dropdown_frame(
    f: &mut Frame,
    area: Rect,
    inner: Rect,
    row_y: u16,
    pw: u16,
    ph: u16,
    title: &str,
) -> Rect {
    let prect = dropdown_rect(area, inner, row_y, pw, ph);
    f.render_widget(Clear, prect);
    clip_wide_at_edges(f, prect);
    let pblock = ratatui::widgets::Block::default()
        .borders(ratatui::widgets::Borders::ALL)
        .border_type(ratatui::widgets::BorderType::Rounded)
        .border_style(panel_border_style(true))
        .title(Span::styled(title, panel_title_style(true)));
    let pinner = pblock.inner(prect);
    f.render_widget(pblock, prect);
    pinner
}

fn dropdown_main_span(main: String, selected: bool, bg: Color) -> Span<'static> {
    Span::styled(
        main,
        Style::default()
            .fg(if selected { Color::White } else { FG })
            .bg(bg)
            .add_modifier(if selected {
                Modifier::BOLD
            } else {
                Modifier::empty()
            }),
    )
}

fn dropdown_suffix_span(sfx: String, selected: bool, bg: Color) -> Span<'static> {
    Span::styled(
        sfx,
        Style::default()
            .fg(if selected { ACCENT } else { DIM2 })
            .bg(bg),
    )
}

fn dropdown_item(
    f: &mut Frame,
    pinner: Rect,
    i: usize,
    sel: usize,
    main: String,
    suffix: Option<String>,
    rects: &mut Vec<(Rect, usize)>,
) {
    let selected = i == sel;
    let bg = if selected {
        Color::DarkGray
    } else {
        Color::Reset
    };
    let mut spans = vec![
        Span::styled(
            format!("  {} ", if selected { "▸" } else { " " }),
            Style::default()
                .fg(if selected { ACCENT } else { DIM2 })
                .bg(bg),
        ),
        dropdown_main_span(main, selected, bg),
    ];
    if let Some(sfx) = suffix {
        spans.push(dropdown_suffix_span(sfx, selected, bg));
    }
    let irect = Rect {
        x: pinner.x,
        y: pinner.y + i as u16,
        width: pinner.width,
        height: 1,
    };
    f.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(bg)),
        irect,
    );
    rects.push((irect, i));
}

fn push_selector_spans(spans: &mut Vec<Span<'static>>, label: &str, focused: bool) {
    spans.push(Span::styled(
        format!("{label} "),
        Style::default().fg(YELLOW).add_modifier(Modifier::BOLD),
    ));
    spans.push(Span::styled(
        "▾",
        Style::default().fg(if focused { YELLOW } else { DIM }),
    ));
}

pub(super) fn draw_dropdown(
    f: &mut Frame,
    area: Rect,
    inner: Rect,
    anchor_y: u16,
    pw: u16,
    title: &str,
    sel: usize,
    items: &[(String, Option<String>)],
    rects: &mut Vec<(Rect, usize)>,
) {
    let ph = items.len() as u16 + 2;
    let pinner = dropdown_frame(f, area, inner, anchor_y, pw, ph, title);
    for (i, (main, suffix)) in items.iter().enumerate().take(pinner.height as usize) {
        dropdown_item(f, pinner, i, sel, main.clone(), suffix.clone(), rects);
    }
}

pub(super) fn draw_dialogs(f: &mut Frame, app: &mut App, area: Rect) {
    let Some(d) = app.dialog.as_ref() else { return };
    app.dlg_btn_rects.clear();
    app.dlg_field_rects.clear();
    app.dlg_field_wins.clear();
    app.dlg_cursor_screen = None;
    app.dlg_ck_rects.clear();
    app.dlg_proxy_rects.clear();
    match d.kind {
        DialogKind::Add => draw_task_dialog(f, app, area, DialogKind::Add),
        DialogKind::Modify => draw_task_dialog(f, app, area, DialogKind::Modify),
        DialogKind::Delete => draw_delete_dialog(f, app, area),
        DialogKind::AddBt | DialogKind::ModifyBt => super::bt_dialog::draw_bt_dialog(f, app, area),
    }
}

enum RowKind {
    Text,
    CkSel,
    ProxySel,
}

struct Row {
    label: &'static str,
    input: TextInput,
    placeholder: String,
    kind: RowKind,
}
fn task_dialog_rows(
    is_add: bool,
    url: TextInput,
    dir: TextInput,
    conns: TextInput,
    down_limit: TextInput,
    ck_value: TextInput,
) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    if is_add {
        rows.push(Row {
            label: "URL",
            input: url,
            placeholder: String::new(),
            kind: RowKind::Text,
        });
        rows.push(Row {
            label: "保存到",
            input: dir,
            placeholder: "/srv/downloads".to_string(),
            kind: RowKind::Text,
        });
    }
    rows.push(Row {
        label: "并发",
        input: conns,
        placeholder: "4".to_string(),
        kind: RowKind::Text,
    });
    rows.push(Row {
        label: "下载限速",
        input: down_limit,
        placeholder: String::new(),
        kind: RowKind::Text,
    });
    rows.push(Row {
        label: "校验",
        input: TextInput::new(),
        placeholder: String::new(),
        kind: RowKind::CkSel,
    });
    rows.push(Row {
        label: "校验码",
        input: ck_value,
        placeholder: String::new(),
        kind: RowKind::Text,
    });
    rows.push(Row {
        label: "代理",
        input: TextInput::new(),
        placeholder: String::new(),
        kind: RowKind::ProxySel,
    });
    rows
}

fn task_row_spans(
    row: &Row,
    algo_name: &str,
    proxy_label: &str,
    avail: usize,
    focused: bool,
) -> (Vec<Span<'static>>, Option<FieldWin>, u16) {
    let mut spans = vec![
        Span::styled(
            pad_right(row.label, 7),
            Style::default().fg(if focused { ACCENT } else { DIM }),
        ),
        Span::styled("> ".to_string(), Style::default().fg(DIM2)),
    ];
    let mut text_win: Option<FieldWin> = None;
    let mut pre_cols = 0u16;
    match row.kind {
        RowKind::CkSel => {
            push_selector_spans(&mut spans, algo_name, focused);
        }
        RowKind::ProxySel => {
            push_selector_spans(&mut spans, proxy_label, focused);
        }
        RowKind::Text => {
            let fd = row.input.field_window(&row.placeholder, avail, focused);
            let base = Style::default().fg(if row.input.is_empty() {
                DIM2
            } else {
                Color::White
            });
            if focused {
                pre_cols = w(&fd.pre) as u16;
                spans.push(Span::styled(fd.pre, base));
                spans.push(Span::styled(fd.post, base));
            } else {
                spans.push(Span::styled(format!("{}{}", fd.pre, fd.post), base));
            }
            text_win = Some(fd.win);
        }
    }
    (spans, text_win, pre_cols)
}

fn render_task_dialog_rows(
    f: &mut Frame,
    app: &mut App,
    inner: Rect,
    rows: &[Row],
    focus: usize,
    algo_name: &str,
    proxy_label: &str,
) -> (u16, u16) {
    let avail_base = (inner.width as usize).saturating_sub(13);
    let mut ck_row_y = inner.y;
    let mut proxy_row_y = inner.y;
    for (i, row) in rows.iter().enumerate() {
        let focused = focus == i;
        let row_y = inner.y + 1 + i as u16;
        match row.kind {
            RowKind::CkSel => ck_row_y = row_y,
            RowKind::ProxySel => proxy_row_y = row_y,
            RowKind::Text => {}
        }
        let label_cols = w(row.label).max(7);
        let avail = avail_base.saturating_sub(label_cols - 7);
        let (spans, mut text_win, pre_cols) =
            task_row_spans(row, algo_name, proxy_label, avail, focused);
        let rect = Rect {
            x: inner.x + 2,
            y: row_y,
            width: inner.width.saturating_sub(4),
            height: 1,
        };
        f.render_widget(Paragraph::new(Line::from(spans)), rect);
        let mut win = text_win.take();
        if let Some(w0) = win.as_mut() {
            w0.value_x = rect.x + 2 + label_cols as u16;
            if focused {
                app.dlg_cursor_screen = Some((rect.x + 2 + label_cols as u16 + pre_cols, row_y));
            }
        }
        app.dlg_field_rects.push((rect, i));
        app.dlg_field_wins.push(win);
    }
    (ck_row_y, proxy_row_y)
}

fn draw_task_dialog_dropdowns(
    f: &mut Frame,
    app: &mut App,
    area: Rect,
    inner: Rect,
    ck_open: bool,
    proxy_open: bool,
    ck_row_y: u16,
    proxy_row_y: u16,
    ck_sel: usize,
    proxy_sel: usize,
) {
    if ck_open {
        let items: Vec<(String, Option<String>)> = checksum_dropdown()
            .iter()
            .map(|(name, need)| {
                (
                    pad_right(name, 9),
                    Some(if *need == 0 {
                        "—".to_string()
                    } else {
                        format!("{need} 位")
                    }),
                )
            })
            .collect();
        draw_dropdown(
            f,
            area,
            inner,
            ck_row_y,
            24,
            " 校验算法 ",
            ck_sel,
            &items,
            &mut app.dlg_ck_rects,
        );
    }

    if proxy_open {
        let pw = 26u16;
        let items: Vec<(String, Option<String>)> = app
            .proxy_labels
            .iter()
            .map(|name| (truncate(name, (pw as usize).saturating_sub(6)), None))
            .collect();
        draw_dropdown(
            f,
            area,
            inner,
            proxy_row_y,
            pw,
            " 选择代理 ",
            proxy_sel,
            &items,
            &mut app.dlg_proxy_rects,
        );
    }
}

fn draw_task_dialog(f: &mut Frame, app: &mut App, area: Rect, kind: DialogKind) {
    let is_add = kind == DialogKind::Add;
    let (title, dw, dh) = if is_add {
        (" 添加任务：HTTP(S) ", 74u16, 19u16)
    } else {
        (" 修改任务：HTTP(S) ", 74, 17)
    };
    let inner = popup_frame(f, app, area, dw, dh, title, PopupSlot::Dialog);
    let min_h = if is_add { 17 } else { 15 };
    if inner.width < 24 || inner.height < min_h {
        return;
    }

    let (
        focus,
        url,
        dir,
        conns,
        down_limit,
        ck_type,
        ck_value,
        ck_open,
        ck_sel,
        proxy_sel,
        proxy_open,
    ) = {
        let d = app.dialog.as_ref().unwrap();
        (
            d.focus,
            d.url.clone(),
            d.dir.clone(),
            d.conns.clone(),
            d.down_limit.clone(),
            d.ck_type,
            d.ck_value.clone(),
            d.ck_open,
            d.ck_sel,
            d.proxy_sel,
            d.proxy_open,
        )
    };
    let entries = checksum_dropdown();
    let (algo_name, _algo_need) = entries[ck_type.min(entries.len() - 1)];
    let proxy_label = app
        .proxy_labels
        .get(proxy_sel)
        .cloned()
        .unwrap_or_else(|| "直连".to_string());

    let rows = task_dialog_rows(is_add, url, dir, conns, down_limit, ck_value);

    let (ck_row_y, proxy_row_y) =
        render_task_dialog_rows(f, app, inner, &rows, focus, algo_name, &proxy_label);

    let n_rows = rows.len() as u16;

    let cookies_focus = if is_add { 7usize } else { 5usize };
    let cookies_rect = Rect {
        x: inner.x + 2,
        y: inner.y + 1 + n_rows,
        width: inner.width.saturating_sub(4),
        height: 6,
    };
    let cookies_focused = focus == cookies_focus;
    let cookies_pressed_v: Option<SbArrow> = app.sb_arrow_pressed(crate::app::SbKey::DlgCookies);
    let ck_box = {
        let d = app.dialog.as_mut().unwrap();
        draw_multi_line_input(
            f,
            cookies_rect,
            Some(" Cookies "),
            "",
            cookies_focused,
            cookies_pressed_v,
            None,
            true,
            true,
            &mut d.cookies,
        )
    };
    app.dlg_cookies_sb = ck_box.sb;
    app.dlg_cookies_area = Some(ck_box.inner);
    if let Some((cx, cy)) = ck_box.cursor {
        app.dlg_cursor_screen = Some((cx, cy));
    }
    app.dlg_field_rects.push((cookies_rect, cookies_focus));

    let btn_row = inner.y + n_rows + 2 + 6;
    let buttons: Vec<(&str, usize)> = if is_add {
        vec![("立即下载", 8), ("仅添加", 9), ("取消", 10)]
    } else {
        vec![("确定", 6), ("取消", 7)]
    };
    draw_button_row(f, app, inner, btn_row, &buttons, focus);

    draw_task_dialog_dropdowns(
        f,
        app,
        area,
        inner,
        ck_open,
        proxy_open,
        ck_row_y,
        proxy_row_y,
        ck_sel,
        proxy_sel,
    );
}

#[cfg(test)]
mod helper_tests {
    use super::*;

    #[test]
    fn dropdown_rect_prefers_below_and_clamps() {
        let area = Rect {
            x: 0,
            y: 0,
            width: 100,
            height: 30,
        };
        let inner = Rect {
            x: 14,
            y: 10,
            width: 70,
            height: 9,
        };
        let r = dropdown_rect(area, inner, 15, 24, 9);
        assert_eq!(r.y, 16);
        assert_eq!(r.x, 23);
        let r = dropdown_rect(area, inner, 26, 24, 9);
        assert_eq!(r.y, 17);
        let small = Rect {
            x: 0,
            y: 0,
            width: 30,
            height: 30,
        };
        let r = dropdown_rect(small, inner, 15, 24, 9);
        assert_eq!(r.x, 5);
        assert!(r.y >= area.y);
    }

    #[test]
    fn dropdown_rect_clamps_within_area() {
        let area = Rect {
            x: 0,
            y: 0,
            width: 26,
            height: 40,
        };
        let inner = Rect {
            x: 1,
            y: 14,
            width: 24,
            height: 10,
        };
        let r = dropdown_rect(area, inner, 21, 26, 3);
        assert_eq!(r.x, 1, "px 仍触下限钳");
        assert_eq!(r.width, 25, "宽钳为 area.width - 1");
        assert!(r.right() <= area.right(), "右缘不得越界");
        let small = Rect {
            x: 0,
            y: 0,
            width: 80,
            height: 12,
        };
        let inner2 = Rect {
            x: 4,
            y: 1,
            width: 72,
            height: 10,
        };
        let r = dropdown_rect(small, inner2, 7, 26, 15);
        assert_eq!(r.y, 0, "上移展开后顶在 area.y");
        assert_eq!(r.height, 12, "高钳为终端高");
        assert!(r.bottom() <= small.bottom(), "下缘不得越界");
        let wide = Rect {
            x: 0,
            y: 0,
            width: 100,
            height: 30,
        };
        let r = dropdown_rect(wide, inner, 15, 24, 9);
        assert_eq!((r.width, r.height), (24, 9));
    }
}

#[cfg(test)]
mod tests {

    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    use super::super::testfx;

    #[tokio::test]
    async fn dialog_native_cursor_published_and_positioned() {
        let mut app = testfx::make_app_in("ezr-dlgcur", "cur");
        app.open_add_dialog();
        {
            let d = app.dialog.as_mut().unwrap();
            d.url.set("https://ezr.dev/");
            d.focus_field(0);
            d.url.set_cursor(8);
        }
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| crate::ui::draw(f, &mut app)).unwrap();
        assert_eq!(
            app.dlg_cursor_screen,
            Some((43, 12)),
            "聚焦文本行光标屏幕位（值区起点 + pre 宽；74×19 居中 y=10，字段行 0 = y+2）"
        );
        let pos = term.get_cursor_position().unwrap();
        assert_eq!(
            (pos.x, pos.y),
            (43, 12),
            "Terminal 收口把原生光标位下发后端"
        );
        let s = term.backend().to_string();
        assert!(!s.contains('▏'), "内联字形光标退役: {s}");
        assert!(s.contains("https://ezr.dev/"), "URL 原样显示: {s}");
        let win = app.dlg_field_wins[0].as_ref().expect("文本行 win 回填");
        assert_eq!(win.value_x, 35);
        assert_eq!((win.win_lo, win.win_hi), (0, 16));
        assert_eq!(win.cols.last().copied(), Some(16), "cols 末位 = 窗口总宽");
        assert!(app.dlg_field_wins[4].is_none(), "下拉行无窗口几何");
        assert!(app.dlg_field_wins[6].is_none(), "代理行无窗口几何");
        assert!(
            app.dlg_cookies_area.is_some(),
            "Cookies 盒内容区回填（FR-01-120）"
        );
        assert_eq!(
            app.dlg_field_rects.last().map(|(_, i)| *i),
            Some(7),
            "Cookies 盒热区 = 焦点 7（D111 顺延）"
        );
        app.dialog.as_mut().unwrap().url.set_cursor(2);
        term.draw(|f| crate::ui::draw(f, &mut app)).unwrap();
        assert_eq!(app.dlg_cursor_screen, Some((37, 12)), "光标列随 cursor");
        app.shutdown().await;
    }

    #[tokio::test]
    async fn dialog_first_frame_centers_and_backfills() {
        let mut app = testfx::make_app_in("ezr-dlgc", "center");
        app.open_add_dialog();
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        term.draw(|f| crate::ui::draw(f, &mut app)).unwrap();
        assert_eq!(app.dlg_pos, Some((13, 5)), "首帧居中并记忆");
        let a = app.dlg_area.expect("dlg_area 回填");
        assert_eq!((a.x, a.y, a.width, a.height), (13, 5, 74, 19));
        app.shutdown().await;
    }

    #[tokio::test]
    async fn dialog_dragged_position_wins_and_clamps() {
        let mut app = testfx::make_app_in("ezr-dlgp", "drag");
        app.open_add_dialog();
        app.dlg_pos = Some((90, 26));
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        term.draw(|f| crate::ui::draw(f, &mut app)).unwrap();
        assert_eq!(app.dlg_pos, Some((90, 26)), "位置记忆保留原始拖拽点");
        let a = app.dlg_area.expect("dlg_area 回填");
        assert_eq!(
            (a.x, a.y, a.width, a.height),
            (26, 11, 74, 19),
            "绘制矩形钳制终端内"
        );
        let s = term.backend().to_string();
        assert!(s.contains("添加任务：HTTP(S)"), "拖拽位置渲染: {s}");
        app.shutdown().await;
    }

    #[tokio::test]
    async fn add_dialog_74x19_with_cookies_box_four_rows() {
        let mut app = testfx::make_app_in("ezr-ckgeo", "add-geo");
        app.open_add_dialog();
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| crate::ui::draw(f, &mut app)).unwrap();
        let a = app.dlg_area.expect("对话框区域回填");
        assert_eq!(
            (a.width, a.height),
            (74, 19),
            "添加框 74×19（Cookies 盒 +1 行：滚动条轨道可达交互门槛）"
        );
        let s = term.backend().to_string();
        assert!(s.contains(" Cookies "), "Cookies 盒标题渲染: {s}");
        let box_area = app.dlg_cookies_area.expect("Cookies 盒内容区回填");
        assert_eq!(
            box_area.height, 4,
            "可视内容 4 行（外框 6 行：track_len=2 箭头/轨道可命中）"
        );
        assert!(
            app.dlg_cookies_sb.is_none(),
            "空内容不出现垂直滚动条（按需显示）"
        );
        let btns: Vec<usize> = app.dlg_btn_rects.iter().map(|(_, i)| *i).collect();
        assert_eq!(
            btns,
            vec![8, 9, 10],
            "按钮序号顺延 = 立即下载 8 / 仅添加 9 / 取消 10（D111）"
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn cookies_box_vertical_scrollbar_appears_when_overflow() {
        let mut app = testfx::make_app_in("ezr-ckgeo", "sb");
        app.open_add_dialog();
        {
            let d = app.dialog.as_mut().unwrap();
            d.cookies.set_text("l1\nl2\nl3\nl4\nl5");
            d.focus_field(7);
        }
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| crate::ui::draw(f, &mut app)).unwrap();
        assert!(
            app.dlg_cookies_sb.is_some(),
            "内容可视行 > 4 → 垂直滚动条出现（按需显示）"
        );
        let bar = app.dlg_cookies_sb.unwrap();
        assert_eq!(
            bar.panel.height, 6,
            "6 行盒内滚动条（track_len=2，箭头/轨道/拖拽全交互）"
        );
        assert_eq!(bar.track_len(), 2, "轨道长 2 ≥ 2：hit() 不再静默");
        app.shutdown().await;
    }

    #[tokio::test]
    async fn cookies_scrollbar_arrows_track_and_drag_interactive() {
        use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
        let mev = |kind: MouseEventKind, col: u16, row: u16| MouseEvent {
            kind,
            column: col,
            row,
            modifiers: KeyModifiers::empty(),
        };
        let mut app = testfx::make_app_in("ezr-ckgeo", "sb-hit");
        app.open_add_dialog();
        {
            let d = app.dialog.as_mut().unwrap();
            d.cookies.set_text("l1\nl2\nl3\nl4\nl5\nl6\nl7");
            d.focus_field(7);
        }
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| crate::ui::draw(f, &mut app)).unwrap();
        {
            let d = app.dialog.as_mut().unwrap();
            d.cookies.scroll_to(0);
        }
        term.draw(|f| crate::ui::draw(f, &mut app)).unwrap();
        let bar = app.dlg_cookies_sb.expect("溢出时滚动条出现");
        let col = bar.panel.x + bar.panel.width - 1;
        let head = bar.hit(col, bar.panel.y + 1);
        assert!(
            matches!(head, Some(crate::scrollbar::Hit::Head)),
            "上箭头可命中"
        );
        let tail_row = bar.panel.y + bar.panel.height - 2;
        let tail = bar.hit(col, tail_row);
        assert!(
            matches!(tail, Some(crate::scrollbar::Hit::Tail)),
            "下箭头可命中"
        );
        app.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), col, tail_row));
        app.on_mouse(mev(MouseEventKind::Up(MouseButton::Left), col, tail_row));
        assert_eq!(
            app.dialog.as_ref().unwrap().cookies.view,
            1,
            "点击下箭头滚动 1 行（不再静默）"
        );
        let area = app.dlg_cookies_area.expect("盒内容区回填");
        let cx = area.x + area.width / 2;
        let cy = area.y + area.height / 2;
        app.on_mouse(mev(MouseEventKind::ScrollDown, cx, cy));
        app.on_mouse(mev(MouseEventKind::ScrollDown, cx, cy));
        assert_eq!(
            app.dialog.as_ref().unwrap().cookies.view,
            3,
            "滚轮下滚累计（max = 7−4 = 3 钳制）"
        );
        let mid = bar.hit(col, bar.panel.y + 2);
        assert!(
            matches!(
                mid,
                Some(crate::scrollbar::Hit::Track(_)) | Some(crate::scrollbar::Hit::Thumb(_))
            ),
            "轨道/滑块可命中（不再 track_len<2 静默）"
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn modify_dialog_74x17_geometry() {
        let mut app = testfx::make_app_in("ezr-ckgeo", "mod-geo");
        app.tasks.push(crate::model::sample_task());
        app.selected = 0;
        app.open_modify_dialog();
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| crate::ui::draw(f, &mut app)).unwrap();
        let a = app.dlg_area.expect("修改框区域回填");
        assert_eq!(
            (a.width, a.height),
            (74, 17),
            "修改框 74×17（Cookies 盒 +1 行同添加框口径）"
        );
        let box_area = app.dlg_cookies_area.expect("Cookies 盒内容区回填");
        assert_eq!(
            box_area.height, 4,
            "可视内容 4 行（外框 6 行：track_len=2 可交互）"
        );
        let btns: Vec<usize> = app.dlg_btn_rects.iter().map(|(_, i)| *i).collect();
        assert_eq!(btns, vec![6, 7], "按钮序号顺延 = 确定 6 / 取消 7（D111）");
        app.shutdown().await;
    }
}
