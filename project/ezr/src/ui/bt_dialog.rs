use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::app::{App, DialogKind, FieldWin, SbKey};
use crate::textfield::TextInput;
use crate::ui::btn::draw_button_row;
use crate::ui::dialog::draw_dropdown;
use crate::ui::multiline::draw_multi_line_input;
use crate::ui::text::{fmt_size, pad_right, truncate, w};
use crate::ui::tree::{draw_tree_panel, TreeRow};
use crate::ui::{popup_frame, PopupSlot, ACCENT, DIM, DIM2, GREEN, YELLOW};

fn bt_dialog_frame(is_add: bool) -> (&'static str, u16, u16, u16) {
    if is_add {
        (" 添加任务：BT ", 78, 29, 21)
    } else {
        (" 修改任务：BT ", 78, 27, 20)
    }
}

fn bt_dialog_focus_counts(is_add: bool) -> (usize, usize, usize) {
    if is_add {
        (12, 2, 8)
    } else {
        (9, 0, 6)
    }
}

fn bt_dialog_too_small(inner: Rect, min_h: u16) -> bool {
    inner.width < 30 || inner.height < min_h
}

fn bt_list_rows(inner_height: u16, is_add: bool) -> usize {
    let reserve = if is_add { 20 } else { 19 };
    let cap = if is_add { 7 } else { 6 };
    (inner_height as usize)
        .saturating_sub(reserve)
        .min(cap)
        .max(1)
}

fn clamp_bt_scroll(app: &mut App, list_rows: usize) {
    let d = app.dialog.as_mut().unwrap();
    if d.bt_follow {
        d.bt_scroll_follow(list_rows);
        d.bt_follow = false;
    }
    let max = d.bt_row_count().saturating_sub(list_rows.max(1));
    d.bt_scroll = d.bt_scroll.min(max);
}

fn bt_button_row(is_add: bool) -> Vec<(&'static str, usize)> {
    if is_add {
        vec![("立即下载", 9), ("仅添加", 10), ("取消", 11)]
    } else {
        vec![("确定", 7), ("取消", 8)]
    }
}

fn draw_bt_proxy_dropdown(
    f: &mut Frame,
    app: &mut App,
    area: Rect,
    inner: Rect,
    y: u16,
    proxy_sel: usize,
) {
    let items: Vec<(String, Option<String>)> = app
        .proxy_labels
        .iter()
        .map(|name| (truncate(name, 20), None))
        .collect();
    draw_dropdown(
        f,
        area,
        inner,
        y,
        26,
        " 选择代理 ",
        proxy_sel,
        &items,
        &mut app.dlg_proxy_rects,
    );
}

pub(crate) fn draw_bt_dialog(f: &mut Frame, app: &mut App, area: Rect) {
    let kind = app
        .dialog
        .as_ref()
        .map(|d| d.kind)
        .unwrap_or(DialogKind::AddBt);
    let is_add = kind == DialogKind::AddBt;
    let (title, dw, dh, min_h) = bt_dialog_frame(is_add);
    let (nfocus, list_focus, trackers_focus) = bt_dialog_focus_counts(is_add);

    app.dlg_btfile_rects.clear();
    app.dlg_btbtn_rects.clear();
    app.dlg_bt_sb = None;
    app.dlg_bt_area = None;
    app.dlg_trackers_sb = None;
    app.dlg_trackers_h_sb = None;
    app.dlg_trackers_area = None;

    let inner = popup_frame(f, app, area, dw, dh, title, PopupSlot::Dialog);
    if bt_dialog_too_small(inner, min_h) {
        return;
    }

    let (focus, torrent, dir, conns, down_limit, up_limit, proxy_sel, proxy_open, task_name) = {
        let d = app.dialog.as_ref().unwrap();
        (
            d.focus,
            d.torrent.clone(),
            d.dir.clone(),
            d.conns.clone(),
            d.down_limit.clone(),
            d.up_limit.clone(),
            d.proxy_sel,
            d.proxy_open,
            d.task_name.clone(),
        )
    };
    let proxy_label = app
        .proxy_labels
        .get(proxy_sel)
        .cloned()
        .unwrap_or_else(|| "直连".to_string());

    let avail = (inner.width as usize).saturating_sub(13);

    let mut field_rects: Vec<Option<Rect>> = vec![None; nfocus];
    let mut field_wins: Vec<Option<FieldWin>> = vec![None; nfocus];
    let seq_checked = app.dialog.as_ref().is_some_and(|d| d.sequential);

    let list_y = if is_add { inner.y + 3 } else { inner.y + 2 };
    let list_rows = bt_list_rows(inner.height, is_add);
    let box_rect = Rect {
        x: inner.x + 2,
        y: list_y,
        width: inner.width.saturating_sub(4),
        height: (list_rows + 2) as u16,
    };
    clamp_bt_scroll(app, list_rows);
    let (tree_rows, bt_cursor, bt_scroll, sel_cnt, sel_bytes) = bt_dialog_tree(app, is_add);
    let list_focused = focus == list_focus;
    let tree_title = " 选择下载文件 ";
    let tree_caption = format!("已选 {} 个文件，共 {}", sel_cnt, fmt_size(sel_bytes));
    let tree = draw_tree_panel(
        f,
        box_rect,
        tree_title,
        &tree_caption,
        list_focused,
        app.sb_arrow_pressed(SbKey::BtFiles),
        &tree_rows,
        bt_cursor,
        bt_scroll,
        list_rows,
    );
    app.dlg_bt_sb = tree.sb;
    app.dlg_bt_area = Some(Rect {
        width: tree.inner.width + 1,
        ..tree.inner
    });
    app.dlg_bt_visible = list_rows;
    app.dlg_btfile_rects = tree.row_rects;
    field_rects[list_focus] = Some(box_rect);

    bt_all_none_buttons(f, app, box_rect, list_focused);

    let mut ctx = BtFieldCtx {
        inner,
        conns: &conns,
        down_limit: &down_limit,
        up_limit: &up_limit,
        proxy_label: &proxy_label,
        seq_checked,
        avail,
        list_y,
        box_h: box_rect.height,
        field_rects: &mut field_rects,
        field_wins: &mut field_wins,
    };
    if is_add {
        bt_add_fields(f, app, focus, &torrent, &dir, &mut ctx);
    } else {
        bt_modify_fields(f, app, focus, &task_name, &mut ctx);
    }

    bt_trackers_panel(
        f,
        app,
        focus,
        trackers_focus,
        inner,
        list_y,
        box_rect.height,
        &mut field_rects,
    );

    for i in 0..nfocus {
        if let Some(r) = field_rects[i] {
            app.dlg_field_rects.push((r, i));
            app.dlg_field_wins.push(field_wins[i].take());
        }
    }

    let btn_row = inner.y + inner.height - 2;
    let buttons = bt_button_row(is_add);
    draw_button_row(f, app, inner, btn_row, &buttons, focus);

    if proxy_open {
        draw_bt_proxy_dropdown(f, app, area, inner, list_y + box_rect.height + 1, proxy_sel);
    }
}

fn bt_dialog_tree(app: &App, is_add: bool) -> (Vec<TreeRow>, usize, usize, usize, u64) {
    let d = app.dialog.as_ref().unwrap();
    // 修改对话框树行携带「下载进度」列值（FR-02-03 v1.17/D109）：文件行 = bt_progress_map 按路径取该文件真实已落盘
    // 字节（done piece ∩ 文件字节范围）÷ 文件大小；目录行 = 子树选中文件
    // 已下载合计 ÷ 子树选中文件 size 合计（D109⑤ 第二条 bug 指令改判 +
    // qBittorrent recalculateProgress 口径：未选文件剔出分子分母，选中全满
    // 目录 = 100%；分母 0 → 100% 空臂；size 列仍显子树全部合计）；列值 =
    // 磁盘态（对话框内勾选为待确认编辑态不影响）；添加对话框无任务进度语
    // 义不渲染该列（progress = None）
    let prog_map = if is_add {
        Vec::new()
    } else {
        d.bt_progress_map(&app.tasks)
    };
    let dir_dl = |path: &str| -> u64 {
        let prefix = format!("{path}/");
        prog_map
            .iter()
            .filter(|(p, _)| p.starts_with(&prefix))
            .map(|(_, v)| *v)
            .sum()
    };
    let file_dl = |path: &str| -> u64 {
        prog_map
            .iter()
            .find(|(p, _)| p == path)
            .map(|(_, v)| *v)
            .unwrap_or(0)
    };
    let rows: Vec<TreeRow> = d
        .bt_rows()
        .iter()
        .map(|(_, n)| {
            let progress = if is_add {
                None
            } else {
                let (dl, den) = if n.is_dir {
                    (dir_dl(&n.path), d.bt_dir_selected_size(&n.path))
                } else {
                    (file_dl(&n.path), n.size)
                };
                Some(if den > 0 {
                    (dl as f64 / den as f64).clamp(0.0, 1.0)
                } else {
                    1.0
                })
            };
            TreeRow {
                depth: n.depth,
                is_dir: n.is_dir,
                name: n.name.clone(),
                size: n.size,
                selected: n.selected,
                partial: n.partial,
                expanded: n.expanded,
                progress,
            }
        })
        .collect();
    let sel = d.bt_counts().0;
    let bytes = d.bt_selected_bytes();
    (rows, d.bt_cursor, d.bt_scroll, sel, bytes)
}

fn bt_all_none_buttons(f: &mut Frame, app: &mut App, box_rect: Rect, list_focused: bool) {
    let right = box_rect.x + box_rect.width.saturating_sub(1);
    let none_x = right.saturating_sub(8);
    let all_x = none_x.saturating_sub(1 + 6);
    for (txt, bx, bw, idx) in [
        ("全选", all_x, 6u16, 0usize),
        ("全不选", none_x, 8u16, 1usize),
    ] {
        let r = Rect {
            x: bx,
            y: box_rect.y,
            width: bw,
            height: 1,
        };
        let hot = app.pointer.is_some_and(|(px, py)| {
            px >= r.x
                && px < r.x.saturating_add(r.width)
                && py >= r.y
                && py < r.y.saturating_add(r.height)
        });
        let st = if hot {
            Style::default().fg(YELLOW).add_modifier(Modifier::BOLD)
        } else if list_focused {
            Style::default().fg(DIM)
        } else {
            Style::default().fg(DIM2)
        };
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("[", st),
                Span::styled(txt.to_string(), st),
                Span::styled("]", st),
            ])),
            r,
        );
        app.dlg_btbtn_rects.push((r, idx));
    }
}

struct BtFieldCtx<'a> {
    inner: Rect,
    conns: &'a TextInput,
    down_limit: &'a TextInput,
    up_limit: &'a TextInput,
    proxy_label: &'a str,
    seq_checked: bool,
    avail: usize,
    list_y: u16,
    box_h: u16,
    field_rects: &'a mut [Option<Rect>],
    field_wins: &'a mut [Option<FieldWin>],
}

impl BtFieldCtx<'_> {
    fn row_rect(&self, y: u16) -> Rect {
        Rect {
            x: self.inner.x + 2,
            y,
            width: self.inner.width.saturating_sub(4),
            height: 1,
        }
    }
}

fn bt_add_fields(
    f: &mut Frame,
    app: &mut App,
    focus: usize,
    torrent: &TextInput,
    dir: &TextInput,
    ctx: &mut BtFieldCtx<'_>,
) {
    let r0 = ctx.row_rect(ctx.inner.y + 1);
    ctx.field_rects[0] = Some(r0);
    ctx.field_wins[0] = bt_text_row(f, app, focus, 0, "种子", torrent, "", r0, ctx.avail);
    let r1 = ctx.row_rect(ctx.inner.y + 2);
    ctx.field_rects[1] = Some(r1);
    ctx.field_wins[1] = bt_text_row(
        f,
        app,
        focus,
        1,
        "保存到",
        dir,
        "/srv/downloads",
        r1,
        ctx.avail,
    );
    bt_common_rows(f, app, focus, 3, ctx);
    let r7 = ctx.row_rect(ctx.list_y + ctx.box_h + 4);
    ctx.field_rects[7] = Some(r7);
    bt_checkbox_row(f, focus, 7, "按顺序下载", ctx.seq_checked, r7);
}

fn bt_common_rows(
    f: &mut Frame,
    app: &mut App,
    focus: usize,
    base: usize,
    ctx: &mut BtFieldCtx<'_>,
) {
    let r0 = ctx.row_rect(ctx.list_y + ctx.box_h);
    ctx.field_rects[base] = Some(r0);
    ctx.field_wins[base] = bt_text_row(f, app, focus, base, "并发", ctx.conns, "20", r0, ctx.avail);
    let r1 = ctx.row_rect(ctx.list_y + ctx.box_h + 1);
    ctx.field_rects[base + 1] = Some(r1);
    ctx.field_wins[base + 1] = bt_text_row(
        f,
        app,
        focus,
        base + 1,
        "下载限速",
        ctx.down_limit,
        "0",
        r1,
        ctx.avail,
    );
    let r2 = ctx.row_rect(ctx.list_y + ctx.box_h + 2);
    ctx.field_rects[base + 2] = Some(r2);
    ctx.field_wins[base + 2] = bt_text_row(
        f,
        app,
        focus,
        base + 2,
        "上传限速",
        ctx.up_limit,
        "0",
        r2,
        ctx.avail,
    );
    let r3 = ctx.row_rect(ctx.list_y + ctx.box_h + 3);
    ctx.field_rects[base + 3] = Some(r3);
    bt_dropdown_row(f, focus, base + 3, "代理", ctx.proxy_label, r3);
    let r4 = ctx.row_rect(ctx.list_y + ctx.box_h + 4);
    ctx.field_rects[base + 4] = Some(r4);
    bt_checkbox_row(f, focus, base + 4, "按顺序下载", ctx.seq_checked, r4);
}

fn bt_modify_fields(
    f: &mut Frame,
    app: &mut App,
    focus: usize,
    task_name: &str,
    ctx: &mut BtFieldCtx<'_>,
) {
    let name_rect = ctx.row_rect(ctx.inner.y + 1);
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("任务 ", Style::default().fg(DIM)),
            Span::styled(
                truncate(task_name, (name_rect.width as usize).saturating_sub(10)),
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
        ])),
        name_rect,
    );
    bt_common_rows(f, app, focus, 1, ctx);
}

fn bt_trackers_panel(
    f: &mut Frame,
    app: &mut App,
    focus: usize,
    trackers_focus: usize,
    inner: Rect,
    list_y: u16,
    box_h: u16,
    field_rects: &mut [Option<Rect>],
) {
    let trackers_rect = Rect {
        x: inner.x + 2,
        y: list_y + box_h + 5,
        width: inner.width.saturating_sub(4),
        height: 7,
    };
    let trackers_focused = focus == trackers_focus;
    let trackers_hint = "可输入多行 traker，使用 ALT+ENTER 换行";
    let trackers_pressed_v = app.sb_arrow_pressed(SbKey::BtTrackers);
    let trackers_pressed_h = app.sb_arrow_pressed(SbKey::BtTrackersH);
    let tr = {
        let d = app.dialog.as_mut().unwrap();
        draw_multi_line_input(
            f,
            trackers_rect,
            Some(" trackers "),
            trackers_hint,
            trackers_focused,
            trackers_pressed_v,
            trackers_pressed_h,
            false,
            true,
            &mut d.trackers,
        )
    };
    app.dlg_trackers_sb = tr.sb;
    app.dlg_trackers_h_sb = tr.h_sb;
    app.dlg_trackers_area = Some(tr.inner);
    if let Some((cx, cy)) = tr.cursor {
        app.dlg_cursor_screen = Some((cx, cy));
    }
    field_rects[trackers_focus] = Some(trackers_rect);
}

fn bt_text_row(
    f: &mut Frame,
    app: &mut App,
    focus: usize,
    idx: usize,
    label: &str,
    input: &TextInput,
    ph: &str,
    rect: Rect,
    avail: usize,
) -> Option<FieldWin> {
    let focused = focus == idx;
    let mut spans = vec![
        Span::styled(
            pad_right(label, 7),
            Style::default().fg(if focused { ACCENT } else { DIM }),
        ),
        Span::styled("> ".to_string(), Style::default().fg(DIM2)),
    ];
    let fd = input.field_window(ph, avail, focused);
    let base = Style::default().fg(if input.is_empty() { DIM2 } else { Color::White });
    let label_cols = w(label).max(7) as u16;
    if focused {
        let pre_cols = w(&fd.pre) as u16;
        spans.push(Span::styled(fd.pre.clone(), base));
        spans.push(Span::styled(fd.post.clone(), base));
        app.dlg_cursor_screen = Some((rect.x + label_cols + 2 + pre_cols, rect.y));
    } else {
        spans.push(Span::styled(format!("{}{}", fd.pre, fd.post), base));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), rect);
    let mut win = fd.win;
    win.value_x = rect.x + label_cols + 2;
    Some(win)
}

fn bt_checkbox_row(
    f: &mut Frame,
    focus: usize,
    idx: usize,
    label: &str,
    checked: bool,
    rect: Rect,
) {
    let focused = focus == idx;
    let spans = vec![
        Span::styled(
            pad_right(label, 12),
            Style::default().fg(if focused { ACCENT } else { DIM }),
        ),
        Span::styled("  ".to_string(), Style::default().fg(DIM2)),
        Span::styled(
            if checked { "☑" } else { "☐" }.to_string(),
            Style::default()
                .fg(if checked { GREEN } else { DIM })
                .add_modifier(if focused {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        ),
    ];
    f.render_widget(Paragraph::new(Line::from(spans)), rect);
}

fn bt_dropdown_row(f: &mut Frame, focus: usize, idx: usize, label: &str, value: &str, rect: Rect) {
    let focused = focus == idx;
    let spans = vec![
        Span::styled(
            pad_right(label, 7),
            Style::default().fg(if focused { ACCENT } else { DIM }),
        ),
        Span::styled("> ".to_string(), Style::default().fg(DIM2)),
        Span::styled(
            format!("{value} "),
            Style::default().fg(YELLOW).add_modifier(Modifier::BOLD),
        ),
        Span::styled("▾", Style::default().fg(if focused { YELLOW } else { DIM })),
    ];
    f.render_widget(Paragraph::new(Line::from(spans)), rect);
}

#[cfg(test)]
mod tests {
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    use super::*;
    use crate::bt::metainfo::TorrentMeta;

    fn make_app(tag: &str) -> App {
        crate::app::testutil::make_app_in("ezr-uibtdlg", tag)
    }

    fn write_multi_torrent(dir: &std::path::Path, name: &str) -> String {
        crate::tests::support::write_announce_list_torrent(
            dir,
            name,
            Some(crate::tests::support::TORRENT_FILES),
        )
    }

    #[tokio::test]
    async fn add_bt_dialog_renders_and_backfills() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-uibtdlg-add");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = TorrentMeta::parse(&std::fs::read(&path).unwrap()).unwrap();
        let mut app = make_app("add");
        app.open_add_bt_dialog_with(&path, &meta);
        let mut term = Terminal::new(TestBackend::new(110, 36)).unwrap();
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let s = term.backend().to_string();
        assert!(s.contains("添加任务：BT"), "标题: {s}");
        assert!(s.contains("种子"), "种子行: {s}");
        assert!(s.contains("保存到"), "保存到行: {s}");
        assert!(s.contains("选择下载文件"), "文件列表标题: {s}");
        assert!(s.contains("已选 2 个文件，共 12 B"), "动态统计: {s}");
        assert!(s.contains("trackers"), "trackers 标题: {s}");
        assert!(s.contains("按顺序下载"), "复选项行（FR-02-39）: {s}");
        assert!(s.contains("☐"), "默认不勾选（☐）: {s}");
        assert!(
            s.contains("立即下载") && s.contains("仅添加") && s.contains("取消"),
            "按钮行: {s}"
        );
        assert!(s.contains("全选") && s.contains("全不选"), "右上按钮: {s}");
        assert!(s.contains("tor/"), "目录行（默认收拢仅根层）: {s}");
        assert_eq!(app.dlg_btfile_rects.len(), 1, "收拢态 1 可见行热区");
        assert_eq!(app.dlg_btbtn_rects.len(), 2, "全选/全不选热区");
        assert_eq!(app.dlg_bt_visible, 7, "Add 列表 7 可视行");
        assert!(app.dlg_bt_sb.is_none(), "1 行不超页无滚动条");
        assert!(app.dlg_trackers_area.is_some(), "trackers 内容区回填");
        assert!(app.dlg_bt_area.is_some());
        let field_focuses: Vec<usize> = app.dlg_field_rects.iter().map(|(_, i)| *i).collect();
        assert_eq!(
            field_focuses,
            vec![0, 1, 2, 3, 4, 5, 6, 7, 8],
            "焦点表矩形回填（7 复选 + 8 trackers，FR-02-39）"
        );
        assert_eq!(app.dlg_btn_rects.len(), 3, "三按钮热区");
        let btn_idx: Vec<usize> = app.dlg_btn_rects.iter().map(|(_, i)| *i).collect();
        assert_eq!(btn_idx, vec![9, 10, 11], "按钮焦点表后移一位");
        let rect_of = |i: usize| {
            app.dlg_field_rects
                .iter()
                .find(|(_, fi)| *fi == i)
                .map(|(r, _)| *r)
                .unwrap()
        };
        let seq_rect = rect_of(7);
        let tr_rect = rect_of(8);
        assert_eq!(
            seq_rect.y + 1,
            tr_rect.y,
            "复选行紧邻 trackers 框上方且热区互斥"
        );
        let a = app.dlg_area.unwrap();
        assert_eq!((a.x, a.y, a.width, a.height), (16, 3, 78, 29));
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn modify_bt_dialog_renders_and_backfills() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-uibtdlg-mod");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = TorrentMeta::parse(&std::fs::read(&path).unwrap()).unwrap();
        let mut app = make_app("mod");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        app.selected = 0;
        app.modify_dialog_entry();
        assert_eq!(app.dialog.as_ref().unwrap().kind, DialogKind::ModifyBt);
        let mut term = Terminal::new(TestBackend::new(110, 36)).unwrap();
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let s = term.backend().to_string();
        assert!(s.contains("修改任务：BT"), "标题: {s}");
        assert!(s.contains("任务 "), "任务名静态行: {s}");
        assert!(s.contains("tor"), "任务名值: {s}");
        assert!(s.contains("确定") && s.contains("取消"), "两按钮: {s}");
        assert!(!s.contains("立即下载"), "修改框无立即下载: {s}");
        assert_eq!(app.dlg_bt_visible, 6, "Modify 列表 6 可视行");
        let field_focuses: Vec<usize> = app.dlg_field_rects.iter().map(|(_, i)| *i).collect();
        assert_eq!(
            field_focuses,
            vec![0, 1, 2, 3, 4, 5, 6],
            "焦点表 0–6 矩形回填（5 复选 + 6 trackers，FR-02-39）"
        );
        assert_eq!(app.dlg_btn_rects.len(), 2);
        let btn_idx: Vec<usize> = app.dlg_btn_rects.iter().map(|(_, i)| *i).collect();
        assert_eq!(btn_idx, vec![7, 8], "按钮焦点表后移一位");
        assert!(s.contains("udp://seed/ann"), "trackers 预填渲染: {s}");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn modify_bt_dialog_shows_progress_column_add_dialog_does_not() {
        // QA-MB-14 / FR-02-03 v1.17/D109：修改框树行行尾
        // 「下载进度」列（列值 = 真实 done piece 分布——done={0,2} 乱序：a.txt
        // 4/5=80.0%、b.bin 4/7=57.1%、sub 4/5=80.0%、tor 8/12=66.7%，与分块窗口
        // 🟩 分布同源；对话框内勾选编辑不影响）；添加框无任务进度语义不渲染该列。
        // 树导航走 on_key 用户可达路径（右展开/下移/空格勾选）。
        use crossterm::event::{KeyCode, KeyModifiers};
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-uibtdlg-prog");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = TorrentMeta::parse(&std::fs::read(&path).unwrap()).unwrap();
        let mut app = make_app("prog");
        app.open_add_bt_dialog_with(&path, &meta);
        let mut term = Terminal::new(TestBackend::new(110, 36)).unwrap();
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let s = term.backend().to_string();
        assert!(!s.contains("100.0%"), "添加框无进度列（D109①）: {s}");
        assert!(!s.contains("66.7%"), "添加框无进度列: {s}");
        app.dlg_confirm_add_bt(false);
        app.tasks[0].downloaded = 8;
        app.tasks[0].done_blocks = vec![0, 2];
        app.selected = 0;
        app.modify_dialog_entry();
        let key = |app: &mut App, code: KeyCode| app.on_key(code, KeyModifiers::NONE);
        key(&mut app, KeyCode::Right);
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let s2 = term.backend().to_string();
        assert!(s2.contains("66.7%"), "根目录行 = 子树合计 8/12: {s2}");
        assert!(s2.contains("80.0%"), "子目录行 = 子树合计 4/5: {s2}");
        assert!(s2.contains("57.1%"), "乱序分布文件行（4/7）57.1%: {s2}");
        assert!(
            !s2.contains("100.0%"),
            "乱序 done 分布下首文件非灌满（回归判别式）: {s2}"
        );
        // 列值 = 磁盘态：对话框内取消勾选 b.bin → 重绘列值不变（编辑态不影响）
        key(&mut app, KeyCode::Down);
        key(&mut app, KeyCode::Down);
        key(&mut app, KeyCode::Down);
        key(&mut app, KeyCode::Char(' '));
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let s4 = term.backend().to_string();
        assert!(
            s4.contains("57.1%"),
            "勾选编辑不影响列值（磁盘态，D109②）: {s4}"
        );
        assert!(s4.contains("66.7%"), "目录行聚合值不变: {s4}");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn modify_bt_dialog_dir_progress_excludes_unselected() {
        // D109⑤ 第二条 bug 指令改判 + qBittorrent recalculateProgress 口径：
        // 目录行 = 子树选中文件合计（未选剔出分子分母）。fixture 取消勾选
        // b.bin（tor/sub/a.txt 5 选中、tor/b.bin 7 未选），done={0,1} →
        // a.txt 5/5、b.bin 恒 0；tor 目录行 = 5/5 = 100.0%（旧口径把未选 size
        // 计入分母 → 5/12 = 41.7%，选中全满仍到不了 100%——判别式退役）。
        // 树导航走 on_key 用户可达路径（右展开/下移/空格勾选）。
        use crossterm::event::{KeyCode, KeyModifiers};
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-uibtdlg-dirsel");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = TorrentMeta::parse(&std::fs::read(&path).unwrap()).unwrap();
        let mut app = make_app("dirsel-ui");
        app.open_add_bt_dialog_with(&path, &meta);
        let key = |app: &mut App, code: KeyCode| app.on_key(code, KeyModifiers::NONE);
        key(&mut app, KeyCode::Tab);
        key(&mut app, KeyCode::Tab);
        key(&mut app, KeyCode::Right);
        key(&mut app, KeyCode::Down);
        key(&mut app, KeyCode::Down);
        key(&mut app, KeyCode::Char(' '));
        {
            let d = app.dialog.as_ref().unwrap();
            let (sel, total) = d.bt_counts();
            assert_eq!(
                sel,
                1,
                "space 后仅 a.txt 选中, tree_rows={:?}",
                d.bt_rows()
                    .iter()
                    .map(|(_, n)| (n.name.clone(), n.selected))
                    .collect::<Vec<_>>()
            );
            assert_eq!(total, 2, "共 2 文件");
        }
        app.dlg_confirm_add_bt(false);
        assert_eq!(app.tasks.len(), 1, "confirm 应建任务");
        app.tasks[0].downloaded = 5;
        app.tasks[0].done_blocks = vec![0, 1];
        app.selected = 0;
        app.modify_dialog_entry();
        let mut term = Terminal::new(TestBackend::new(110, 36)).unwrap();
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let s = term.backend().to_string();
        assert!(
            s.contains("100.0%"),
            "tor 目录行 = 选中集 5/5（未选 b.bin 剔出分母）: {s}"
        );
        assert!(
            !s.contains("41.7%"),
            "旧口径 5/12=41.7% 退役（目录分母稀释判别式）: {s}"
        );
        key(&mut app, KeyCode::Right);
        key(&mut app, KeyCode::Down);
        key(&mut app, KeyCode::Right);
        key(&mut app, KeyCode::Down);
        key(&mut app, KeyCode::Char(' '));
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let s2 = term.backend().to_string();
        assert!(
            s2.contains("100.0%") && !s2.contains("41.7%"),
            "编辑态勾选不改列值（磁盘态，快照勾选基准）: {s2}"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn proxy_dropdown_overlay_renders() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-uibtdlg-dd");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = TorrentMeta::parse(&std::fs::read(&path).unwrap()).unwrap();
        let mut app = make_app("dd");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dialog.as_mut().unwrap().proxy_open = true;
        let mut term = Terminal::new(TestBackend::new(110, 36)).unwrap();
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let s = term.backend().to_string();
        assert!(s.contains("选择代理"), "下拉标题: {s}");
        assert!(s.contains("直连"), "代理选项: {s}");
        assert_eq!(
            app.dlg_proxy_rects.len(),
            app.proxy_labels.len(),
            "选项热区"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_limit_focus_cursor_lands_after_last_char() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-uibtdlg-cursorend");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = TorrentMeta::parse(&std::fs::read(&path).unwrap()).unwrap();
        let mut app = make_app("cursorend");
        app.open_add_bt_dialog_with(&path, &meta);
        {
            let d = app.dialog.as_mut().unwrap();
            d.down_limit.set("512 KiB/s");
            d.up_limit.set("2 MiB/s");
        }
        let mut term = Terminal::new(TestBackend::new(110, 36)).unwrap();

        // (focus, label_cols)：并发标签 4 列补齐 7；下载/上传限速标签 8 列（超 7 不截断）
        for (focus, label_cols) in [(3usize, 7u16), (4, 8), (5, 8)] {
            app.dialog.as_mut().unwrap().focus_field(focus);
            term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
                .unwrap();
            let (value, cursor, len) = {
                let d = app.dialog.as_ref().unwrap();
                match focus {
                    3 => (d.conns.value.clone(), d.conns.cursor, d.conns.len_chars()),
                    4 => (
                        d.down_limit.value.clone(),
                        d.down_limit.cursor,
                        d.down_limit.len_chars(),
                    ),
                    _ => (
                        d.up_limit.value.clone(),
                        d.up_limit.cursor,
                        d.up_limit.len_chars(),
                    ),
                }
            };
            assert_eq!(
                cursor, len,
                "focus={focus}: 聚焦即光标在最后字符后方（逻辑口径）"
            );
            let (rect, _) = app
                .dlg_field_rects
                .iter()
                .find(|(_, i)| *i == focus)
                .copied()
                .expect("聚焦字段矩形已回填");
            let (cx, cy) = app.dlg_cursor_screen.expect("聚焦文本行发布终端光标");
            assert_eq!(cy, rect.y, "focus={focus}: 光标行对齐字段行");
            assert_eq!(
                cx,
                rect.x + label_cols + 2 + crate::ui::text::w(&value) as u16,
                "focus={focus}: 终端光标列 = 行首+标签宽+2+值宽（最后字符后方一格）"
            );
        }

        // 点击映射：value_x 动态 = 行首 + 8 列标签 + 2 列提示符（回归：旧硬编码 +9 左偏一列）
        app.dialog.as_mut().unwrap().focus_field(4);
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let (pos4, idx4) = app
            .dlg_field_rects
            .iter()
            .enumerate()
            .find(|(_, (_, i))| *i == 4)
            .map(|(k, (r, _))| (*r, k))
            .expect("下载限速行矩形");
        let win4 = app.dlg_field_wins[idx4].clone().expect("下载限速行窗口");
        assert_eq!(
            win4.value_x,
            pos4.x + 10,
            "限速行 value_x = 行首+8列标签+2列提示符"
        );
        assert_eq!(
            TextInput::click_offset(&win4, win4.value_x),
            0,
            "点击首字符格 = 停其前"
        );
        assert_eq!(
            TextInput::click_offset(&win4, win4.value_x + 8),
            8,
            "点击末字符格 = 停其前"
        );
        assert_eq!(
            TextInput::click_offset(&win4, win4.value_x + 9),
            9,
            "点击越尾 = 最后字符后方"
        );
        assert_eq!(
            TextInput::click_offset(&win4, win4.value_x + 20),
            9,
            "右侧空白 = 末尾"
        );
        // 末尾光标退格删最后字符（通用输入模式语义）
        app.dialog.as_mut().unwrap().down_limit.set_cursor(9);
        app.dialog.as_mut().unwrap().down_limit.backspace();
        assert_eq!(app.dialog.as_ref().unwrap().down_limit.value, "512 KiB/");

        // ModifyBt：并发(1)/下载限速(2)/上传限速(3) 同口径
        app.dlg_confirm_add_bt(false);
        app.selected = 0;
        app.modify_dialog_entry();
        assert_eq!(app.dialog.as_ref().unwrap().kind, DialogKind::ModifyBt);
        for (focus, label_cols) in [(1usize, 7u16), (2, 8), (3, 8)] {
            app.dialog.as_mut().unwrap().focus_field(focus);
            term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
                .unwrap();
            let (value, cursor, len) = {
                let d = app.dialog.as_ref().unwrap();
                match focus {
                    1 => (d.conns.value.clone(), d.conns.cursor, d.conns.len_chars()),
                    2 => (
                        d.down_limit.value.clone(),
                        d.down_limit.cursor,
                        d.down_limit.len_chars(),
                    ),
                    _ => (
                        d.up_limit.value.clone(),
                        d.up_limit.cursor,
                        d.up_limit.len_chars(),
                    ),
                }
            };
            assert_eq!(cursor, len, "ModifyBt focus={focus}: 光标在最后字符后方");
            let (rect, _) = app
                .dlg_field_rects
                .iter()
                .find(|(_, i)| *i == focus)
                .copied()
                .expect("聚焦字段矩形已回填");
            let (cx, cy) = app.dlg_cursor_screen.expect("聚焦文本行发布终端光标");
            assert_eq!(cy, rect.y, "ModifyBt focus={focus}: 光标行对齐字段行");
            assert_eq!(
                cx,
                rect.x + label_cols + 2 + crate::ui::text::w(&value) as u16,
                "ModifyBt focus={focus}: 光标列 = 行首+标签宽+2+值宽"
            );
        }
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn modify_bt_dialog_dir_progress_empty_denominator_full() {
        // D109⑤ 空分母臂（qBittorrent recalculateProgress tSize==0 → progress 1.0）：
        // 子树无选中文件的目录行恒 100.0%——fixture 取消勾选 sub/a.txt（b.bin 选中，
        // done={2} → b.bin 4/7），sub 子树选中集为空 → 分母 0 → 100.0%，而其唯一
        // 子文件 a.txt 行恒 0.0%（未选文件行）、根 tor 行 = 选中集 4/7 = 57.1%。
        use crossterm::event::{KeyCode, KeyModifiers};
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-uibtdlg-emptyden");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = TorrentMeta::parse(&std::fs::read(&path).unwrap()).unwrap();
        let mut app = make_app("emptyden-ui");
        app.open_add_bt_dialog_with(&path, &meta);
        let key = |app: &mut App, code: KeyCode| app.on_key(code, KeyModifiers::NONE);
        key(&mut app, KeyCode::Tab);
        key(&mut app, KeyCode::Tab);
        key(&mut app, KeyCode::Right);
        key(&mut app, KeyCode::Down);
        key(&mut app, KeyCode::Right);
        key(&mut app, KeyCode::Down);
        key(&mut app, KeyCode::Char(' '));
        {
            let d = app.dialog.as_ref().unwrap();
            let (sel, total) = d.bt_counts();
            assert_eq!(sel, 1, "space 后仅 b.bin 选中");
            assert_eq!(total, 2, "共 2 文件");
        }
        app.dlg_confirm_add_bt(false);
        assert_eq!(app.tasks.len(), 1, "confirm 应建任务");
        app.tasks[0].downloaded = 4;
        app.tasks[0].done_blocks = vec![2];
        app.selected = 0;
        app.modify_dialog_entry();
        key(&mut app, KeyCode::Right);
        key(&mut app, KeyCode::Down);
        key(&mut app, KeyCode::Right);
        let mut term = Terminal::new(TestBackend::new(110, 36)).unwrap();
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let s = term.backend().to_string();
        let pcts_of = |name: &str| -> Vec<&str> {
            s.lines()
                .find(|l| l.contains(name) && l.contains('%'))
                .unwrap_or_else(|| panic!("{name} 进度行存在: {s}"))
                .split_whitespace()
                .filter(|t| t.ends_with('%'))
                .collect()
        };
        assert_eq!(
            pcts_of("sub"),
            vec!["100.0%"],
            "空分母目录行 = 100.0%（tSize==0 → 1.0，非未选文件行的 0.0%）"
        );
        assert_eq!(
            pcts_of("a.txt"),
            vec!["0.0%"],
            "未选文件行恒 0（与空分母父目录 100.0% 对照）"
        );
        assert_eq!(
            pcts_of("tor"),
            vec!["57.1%"],
            "根目录行 = 选中集 4/7（选中集分母口径）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    fn rect_of_i(app: &App, i: usize) -> Rect {
        app.dlg_field_rects
            .iter()
            .find(|(_, fi)| *fi == i)
            .map(|(r, _)| *r)
            .unwrap()
    }

    fn row_str(buf: &ratatui::buffer::Buffer, y: u16, x0: u16, x1: u16) -> String {
        (x0..=x1)
            .filter_map(|x| buf.cell((x, y)).map(|c| c.symbol().to_string()))
            .collect()
    }

    fn hot_at(term: &Terminal<TestBackend>, x: u16, y: u16) -> bool {
        let c = term.backend().buffer().cell((x, y)).unwrap();
        c.style().fg == Some(YELLOW) && c.style().add_modifier.contains(Modifier::BOLD)
    }

    async fn add_dialog_app(tag: &str) -> (App, std::path::PathBuf) {
        let dir = crate::model::testenv::uniq_tmp_dir(tag);
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = TorrentMeta::parse(&std::fs::read(&path).unwrap()).unwrap();
        let mut app = make_app(tag);
        app.open_add_bt_dialog_with(&path, &meta);
        (app, dir)
    }

    #[tokio::test]
    async fn bt_dialog_geometry_hard_add() {
        let (mut app, dir) = add_dialog_app("ezr-uibtdlg-gh1").await;
        let mut term = Terminal::new(TestBackend::new(110, 36)).unwrap();
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let area = app.dlg_area.unwrap();
        assert_eq!((area.x, area.y, area.width, area.height), (16, 3, 78, 29));
        let (ix, iy, iw, ih) = (area.x + 1, area.y + 1, area.width - 2, area.height - 2);
        let list_y = iy + 3;
        let b = app.dlg_bt_area.unwrap();
        assert_eq!(
            (b.x, b.y, b.width, b.height),
            (ix + 3, list_y + 1, iw - 5, 7),
            "树框几何（list_y/box x/w/h/dlg_bt_area 链）"
        );
        assert_eq!(
            rect_of_i(&app, 0),
            Rect {
                x: ix + 2,
                y: iy + 1,
                width: iw - 4,
                height: 1
            },
            "种子行 rect"
        );
        assert_eq!(rect_of_i(&app, 1).y, iy + 2, "保存到行 y");
        assert_eq!(
            rect_of_i(&app, 2),
            Rect {
                x: ix + 2,
                y: list_y,
                width: iw - 4,
                height: 9
            },
            "树框 field rect"
        );
        for (i, dy) in [(3usize, 0u16), (4, 1), (5, 2), (6, 3), (7, 4)] {
            assert_eq!(rect_of_i(&app, i).y, list_y + 9 + dy, "common 行 {i} y");
        }
        let t8 = rect_of_i(&app, 8);
        assert_eq!(
            (t8.x, t8.y, t8.width, t8.height),
            (ix + 2, list_y + 14, iw - 4, 7),
            "trackers 框 rect"
        );
        let wins: Vec<bool> = app.dlg_field_wins.iter().map(|w| w.is_some()).collect();
        assert_eq!(
            wins,
            vec![true, true, false, true, true, true, false, false, false],
            "文本行 win 槽位（403 base+2 槽位）"
        );
        let buf = term.backend().buffer();
        assert!(
            row_str(buf, iy + ih - 2, ix, ix + iw - 1)
                .replace(' ', "")
                .contains("立即下载"),
            "按钮行 y = inner.y+inner.height-2"
        );
        assert!(
            row_str(buf, list_y + 12, ix, ix + iw - 1)
                .replace(' ', "")
                .contains("代理"),
            "代理行渲染（bt_dropdown_row 体）"
        );
        app.dialog.as_mut().unwrap().proxy_open = true;
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let pr = app.dlg_proxy_rects.first().map(|(r, _)| *r).unwrap();
        assert_eq!(pr.y, list_y + 12, "代理下拉首项 y = 锚(list_y+box_h+1)+2");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_dialog_geometry_hard_modify() {
        let (mut app, dir) = add_dialog_app("ezr-uibtdlg-gh2").await;
        app.dlg_confirm_add_bt(false);
        app.tasks[0].downloaded = 8;
        app.tasks[0].done_blocks = vec![0, 2];
        app.selected = 0;
        app.modify_dialog_entry();
        assert_eq!(app.dialog.as_ref().unwrap().kind, DialogKind::ModifyBt);
        let mut term = Terminal::new(TestBackend::new(110, 36)).unwrap();
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let area = app.dlg_area.unwrap();
        assert_eq!((area.width, area.height), (78, 27), "修改框外框");
        let (ix, iy, iw) = (area.x + 1, area.y + 1, area.width - 2);
        let list_y = iy + 2;
        let b = app.dlg_bt_area.unwrap();
        assert_eq!(
            (b.x, b.y, b.width, b.height),
            (ix + 3, list_y + 1, iw - 5, 6),
            "修改树框几何（modify list_y=inner.y+2）"
        );
        for (i, dy) in [(1usize, 0u16), (2, 1), (3, 2), (4, 3), (5, 4)] {
            assert_eq!(
                rect_of_i(&app, i).y,
                list_y + 8 + dy,
                "修改 common 行 {i} y"
            );
        }
        let buf = term.backend().buffer();
        assert!(
            row_str(buf, iy + 1, ix, ix + iw - 1)
                .replace(' ', "")
                .contains("任务"),
            "任务名行 y = inner.y+1"
        );
        app.dialog.as_mut().unwrap().focus = 5;
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let buf = term.backend().buffer();
        let r5 = rect_of_i(&app, 5);
        assert_eq!(
            buf.cell((r5.x, r5.y)).unwrap().style().fg,
            Some(ACCENT),
            "按顺序聚焦（base+4 槽位与 == 判定）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_dialog_too_small_hard() {
        let (mut app, dir) = add_dialog_app("ezr-uibtdlg-ts").await;
        for (w, h, body) in [
            (32u16, 40u16, true),
            (31, 40, false),
            (110, 23, true),
            (110, 22, false),
        ] {
            let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
            term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
                .unwrap();
            let s = term.backend().to_string();
            assert_eq!(s.contains("保存到"), body, "小尺寸 {w}x{h} 内容臂");
            assert!(s.contains("添加任务：BT"), "框标题仍在 {w}x{h}");
        }
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_dialog_clamp_scroll_hard() {
        let (mut app, dir) = add_dialog_app("ezr-uibtdlg-cl").await;
        {
            let d = app.dialog.as_mut().unwrap();
            d.bt_scroll = 9;
            d.bt_follow = true;
        }
        let mut term = Terminal::new(TestBackend::new(110, 36)).unwrap();
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let d = app.dialog.as_ref().unwrap();
        assert!(!d.bt_follow, "follow 消费");
        assert_eq!(d.bt_scroll, 0, "滚动钳制到 max");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_dialog_all_none_hot_hard() {
        let (mut app, dir) = add_dialog_app("ezr-uibtdlg-hot").await;
        let mut term = Terminal::new(TestBackend::new(110, 36)).unwrap();
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let rects: Vec<Rect> = app.dlg_btbtn_rects.iter().map(|(r, _)| *r).collect();
        assert_eq!(rects[0].x, rects[1].x - 7, "全选 x = 全不选 x-7");
        assert_eq!((rects[0].width, rects[1].width), (6, 8), "两按钮宽");
        let bx = rects[0].x + 1;
        let by = rects[0].y;
        for (px, py, expect) in [
            (bx, by, true),
            (rects[0].x + rects[0].width, by, false),
            (bx, by + 1, false),
            (rects[0].x - 1, by, false),
            (bx, by - 1, false),
        ] {
            app.pointer = Some((px, py));
            term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
                .unwrap();
            assert_eq!(hot_at(&term, bx, by), expect, "hot ({px},{py})");
        }
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_dialog_focus_styles_hard() {
        let (mut app, dir) = add_dialog_app("ezr-uibtdlg-fs").await;
        app.dialog.as_mut().unwrap().focus = 2;
        let mut term = Terminal::new(TestBackend::new(110, 36)).unwrap();
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let r0 = app.dlg_btbtn_rects[0].0;
        let buf = term.backend().buffer();
        assert_eq!(
            buf.cell((r0.x + 1, r0.y)).unwrap().style().fg,
            Some(DIM),
            "列表聚焦全选 DIM（list_focused ==）"
        );
        app.dialog.as_mut().unwrap().focus = 6;
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let buf = term.backend().buffer();
        let r6 = rect_of_i(&app, 6);
        assert_eq!(
            buf.cell((r6.x, r6.y)).unwrap().style().fg,
            Some(ACCENT),
            "代理聚焦 ACCENT（bt_dropdown_row ==）"
        );
        app.dialog.as_mut().unwrap().focus = 7;
        app.dialog.as_mut().unwrap().sequential = true;
        term.draw(|f| crate::ui::dialog::draw_dialogs(f, &mut app, f.area()))
            .unwrap();
        let buf = term.backend().buffer();
        let r7 = rect_of_i(&app, 7);
        let ck = buf.cell((r7.x + 14, r7.y)).unwrap();
        assert_eq!(ck.symbol(), "☑", "按顺序复选符号");
        assert!(
            ck.style().add_modifier.contains(Modifier::BOLD),
            "聚焦复选 BOLD"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }
}
