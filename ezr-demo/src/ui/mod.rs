use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use crate::app::{App, ConnActivity, ConnPhase, Panel, TaskState};

mod cmd;
mod conns;
mod detail;
mod dialogs;
mod err;
mod footer;
mod header;
mod list;
mod meta;
mod multiline;
mod popups;
mod tree;
use cmd::*;
use conns::*;
use detail::*;
use dialogs::*;
use footer::*;
use header::*;
use list::*;
use meta::*;
use multiline::*;
use popups::*;
use tree::*;

pub(crate) const BORDER: Color = Color::Rgb(56, 78, 86);
pub(crate) const FG: Color = Color::Rgb(198, 208, 212);

pub(crate) const DIM: Color = Color::Rgb(126, 141, 147);
pub(crate) const DIM2: Color = Color::Rgb(88, 102, 108);
pub(crate) const SEL_BG: Color = Color::Rgb(22, 42, 48);

pub(crate) const ACCENT: Color = Color::Cyan;
pub(crate) const GREEN: Color = Color::Green;
pub(crate) const YELLOW: Color = Color::Rgb(228, 178, 62);
pub(crate) const RED: Color = Color::Rgb(226, 92, 84);
pub(crate) const MAGENTA: Color = Color::Rgb(214, 112, 214);
pub(crate) const EMPTY: Color = Color::Rgb(54, 68, 74);

const LIGHT_BLUE: Color = Color::Rgb(122, 185, 242);

pub(crate) const FOCUS_BORDER: Color = Color::Green;

pub(crate) fn overlay_open(app: &App) -> bool {
    app.dialog.is_some()
        || app.cmd_open
        || app.err_open
        || app.meta_open
        || app.pieces_open
        || app.trackers_open
        || app.help_open
        || app.about_open
        || app.val_open
}

pub(crate) fn panel_border_style(focused: bool) -> Style {
    if focused {
        Style::default()
            .fg(FOCUS_BORDER)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(BORDER)
    }
}

pub(crate) fn panel_title_style(focused: bool) -> Style {
    if focused {
        Style::default()
            .fg(FOCUS_BORDER)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(DIM)
    }
}

pub(crate) fn state_color(s: TaskState) -> Color {
    match s {
        TaskState::Queued => YELLOW,
        TaskState::Downloading | TaskState::Verifying | TaskState::PostProcessing => LIGHT_BLUE,

        TaskState::Paused => Color::White,
        TaskState::Completed => GREEN,
        TaskState::Failed => RED,
        TaskState::Seeding => MAGENTA,
    }
}

pub(crate) fn w(s: &str) -> usize {
    s.chars()
        .map(|c| {
            let u = c as u32;

            if (0xFE00..=0xFE0F).contains(&u)
                || (0x200B..=0x200F).contains(&u)
                || u == 0x2060
                || u == 0xFEFF
            {
                0
            } else if (0x2E80..=0xA4CF).contains(&u)
                || (0xAC00..=0xD7A3).contains(&u)
                || (0xF900..=0xFAFF).contains(&u)
                || (0xFF00..=0xFF60).contains(&u)
                || (0x3000..=0x303F).contains(&u)
                || (0xFFE0..=0xFFE6).contains(&u)
            {
                2
            } else {
                1
            }
        })
        .sum()
}

pub(crate) fn break_links(s: &str) -> String {
    const VS15: &str = "\u{FE0E}";
    s.replace("https://", &format!("https{VS15}://"))
        .replace("http://", &format!("http{VS15}://"))
        .replace("www.", &format!("www{VS15}."))
}

pub(crate) fn fg_shadow(c: Option<Color>) -> Option<Color> {
    match c {
        Some(Color::Rgb(r, g, 0)) => Some(Color::Rgb(r, g.saturating_add(1), 1)),
        Some(Color::Rgb(r, g, b)) => Some(Color::Rgb(r, g, b - 1)),
        other => other,
    }
}

pub(crate) fn link_break_spans(s: &str, style: Style) -> Vec<Span<'static>> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut rest = s;
    let mut shadow = false;
    while let Some((i, c)) = rest.char_indices().find(|&(_, c)| c == '\u{FE0E}') {
        let (head, tail) = rest.split_at(i + c.len_utf8());
        let st = if shadow {
            Style {
                fg: fg_shadow(style.fg),
                ..style
            }
        } else {
            style
        };
        spans.push(Span::styled(head.to_string(), st));
        rest = tail;
        shadow = !shadow;
    }
    if !rest.is_empty() {
        let st = if shadow {
            Style {
                fg: fg_shadow(style.fg),
                ..style
            }
        } else {
            style
        };
        spans.push(Span::styled(rest.to_string(), st));
    }
    if spans.is_empty() {
        spans.push(Span::styled(String::new(), style));
    }
    spans
}

pub(crate) fn fold_name_dots(s: &str, max: usize) -> String {
    if w(s) <= max {
        return s.to_string();
    }
    let budget = max.saturating_sub(3);
    let mut out = String::new();
    let mut acc = 0;
    for ch in s.chars() {
        let cw = w(&ch.to_string());
        if acc + cw > budget {
            break;
        }
        acc += cw;
        out.push(ch);
    }
    out.push_str("...");
    out
}

pub(crate) fn truncate(s: &str, max: usize) -> String {
    if w(s) <= max {
        return s.to_string();
    }
    let budget = max.saturating_sub(1);
    let mut out = String::new();
    let mut acc = 0;
    for ch in s.chars() {
        let cw = w(&ch.to_string());
        if acc + cw > budget {
            break;
        }
        acc += cw;
        out.push(ch);
    }
    out.push('…');
    out
}

pub(crate) fn pad_right(s: &str, width: usize) -> String {
    let cur = w(s);
    if cur >= width {
        s.to_string()
    } else {
        format!("{}{}", s, " ".repeat(width - cur))
    }
}

pub(crate) fn pad_left(s: &str, width: usize) -> String {
    let cur = w(s);
    if cur >= width {
        s.to_string()
    } else {
        format!("{}{}", " ".repeat(width - cur), s)
    }
}

pub(crate) fn slice_by_width(s: &str, cut: usize) -> String {
    let mut out = String::new();
    let mut acc = 0usize;
    for ch in s.chars() {
        let cw = w(&ch.to_string());
        if acc >= cut {
            out.push(ch);
        } else if acc + cw > cut {
            out.push_str(&" ".repeat(acc + cw - cut));
        }
        acc += cw;
    }
    out
}

pub(crate) fn slice_spans(spans: &[Span<'static>], cut: usize) -> Vec<Span<'static>> {
    let mut out: Vec<Span<'static>> = Vec::new();
    let mut acc = 0usize;
    for sp in spans {
        let tw = w(&sp.content);
        if tw == 0 {
            continue;
        }
        let end = acc + tw;
        if end <= cut {
            acc = end;
            continue;
        }
        if acc >= cut {
            out.push(sp.clone());
            acc = end;
            continue;
        }
        let vis = tw - (cut - acc);
        let mut s = slice_by_width(&sp.content, cut - acc);
        let got = w(&s);
        if got < vis {
            s.push_str(&" ".repeat(vis - got));
        }
        out.push(Span::styled(s, sp.style));
        acc = end;
    }
    out
}

pub(crate) fn fmt_size(bytes: u64) -> String {
    const MB: f64 = 1_000_000.0;
    const GB: f64 = 1_000_000_000.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= 1000.0 {
        format!("{:.0} KB", b / 1000.0)
    } else {
        format!("{} B", bytes)
    }
}

pub(crate) fn fmt_speed(bps: f64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = 1_048_576.0;
    const GIB: f64 = 1_073_741_824.0;
    let bps = if bps == 0.0 { 0.0 } else { bps };
    if bps >= GIB {
        format!("{:.2} GiB/s", bps / GIB)
    } else if bps >= MIB {
        format!("{:.1} MiB/s", bps / MIB)
    } else if bps >= KIB {
        format!("{:.0} KiB/s", bps / KIB)
    } else {
        format!("{:.0} B/s", bps)
    }
}

pub(crate) fn fmt_eta(secs: Option<u64>) -> String {
    match secs {
        None => "--:--".to_string(),
        Some(s) => fmt_dur(s),
    }
}

pub(crate) fn fmt_dur(s: u64) -> String {
    let h = s / 3600;
    let m = (s % 3600) / 60;
    let sec = s % 60;
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, sec)
    } else {
        format!("{:02}:{:02}", m, sec)
    }
}

pub(crate) fn plain_bar(width: usize, frac: f64, fill: Color) -> Vec<Span<'static>> {
    let width = width.max(1);
    let filln = ((width as f64) * frac.clamp(0.0, 1.0)).round() as usize;
    let mut spans = Vec::new();
    if filln > 0 {
        spans.push(Span::styled("█".repeat(filln), Style::default().fg(fill)));
    }
    if filln < width {
        spans.push(Span::styled(
            "░".repeat(width - filln),
            Style::default().fg(EMPTY),
        ));
    }
    spans
}

pub(crate) fn marquee_bar(width: usize, anim: u64, fill: Color) -> Vec<Span<'static>> {
    let width = width.max(1);
    let block = (width / 4).clamp(4, 8);
    let period = width + block;
    let head = ((anim as usize * 2) % period) as isize;
    let tail = head - block as isize;

    let s = tail.clamp(0, width as isize) as usize;
    let e = head.clamp(0, width as isize) as usize;
    let mut spans = Vec::new();
    if s > 0 {
        spans.push(Span::styled("░".repeat(s), Style::default().fg(EMPTY)));
    }
    if s < e {
        spans.push(Span::styled("█".repeat(e - s), Style::default().fg(fill)));
    }
    if e < width {
        spans.push(Span::styled(
            "░".repeat(width - e),
            Style::default().fg(EMPTY),
        ));
    }
    spans
}

pub(crate) fn hovered(pointer: Option<(u16, u16)>, r: Rect) -> bool {
    pointer.is_some_and(|(px, py)| {
        px >= r.x
            && px < r.x.saturating_add(r.width)
            && py >= r.y
            && py < r.y.saturating_add(r.height)
    })
}

pub(crate) fn with_underline(s: Style, on: bool) -> Style {
    if on {
        s.add_modifier(Modifier::UNDERLINED)
    } else {
        s
    }
}

pub(crate) fn draw_close_btn(
    f: &mut Frame,
    app: &App,
    popup: Rect,
    title_w: usize,
) -> Option<Rect> {
    if popup.width < 12 || popup.height < 3 {
        return None;
    }
    let bx = popup.x + popup.width - 5;
    if (bx as usize) < popup.x as usize + 1 + title_w + 2 {
        return None;
    }
    let r = Rect {
        x: bx,
        y: popup.y,
        width: 3,
        height: 1,
    };
    let hot = app.x_press || hovered(app.pointer, r);

    let bracket = panel_border_style(true);
    let x_st = if hot {
        Style::default().fg(RED).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(DIM2).remove_modifier(Modifier::BOLD)
    };
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("[", bracket),
            Span::styled("✗", x_st),
            Span::styled("]", bracket),
        ])),
        r,
    );
    Some(r)
}

pub(crate) fn clip_wide_at_edges(f: &mut Frame, area: Rect) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let buf = f.buffer_mut();
    let x0 = area.x;
    let xr = area.right() - 1;
    for y in area.y..area.bottom() {
        if x0 > 0 {
            let i = buf.index_of(x0 - 1, y);

            if w(buf.content[i].symbol()) > 1 {
                buf.content[i].set_char(' ');
            }
        }
        if xr + 1 < buf.area.width {
            let i = buf.index_of(xr + 1, y);

            if buf.content[i].symbol().is_empty() {
                buf.content[i].set_char(' ');
            }
        }
    }
}

pub fn draw(f: &mut Frame, app: &mut App) {
    app.dlg_cursor_screen = None;
    let area = f.area();
    let outer = Layout::vertical([
        Constraint::Length(5),
        Constraint::Min(8),
        Constraint::Length(4),
    ])
    .split(area);

    let wide = area.width >= 100;

    if !wide || !app.show_panes {
        app.focus = Panel::List;
    }
    if wide {
        draw_header(f, app, outer[0], true);

        if app.show_panes {
            let cols = Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)])
                .split(outer[1]);
            draw_list(f, app, cols[0]);
            let right =
                Layout::vertical([Constraint::Length(12), Constraint::Min(6)]).split(cols[1]);
            draw_detail(f, app, right[0]);
            draw_conns(f, app, right[1]);
        } else {
            app.conns_area = None;
            app.detail_url_rect = None;
            app.detail_ck_rect = None;
            app.detail_fail_rect = None;
            app.detail_save_rect = None;
            app.detail_val_rects = Vec::new();
            draw_list(f, app, outer[1]);
        }
    } else {
        app.conns_area = None;
        app.detail_url_rect = None;
        app.detail_ck_rect = None;
        app.detail_fail_rect = None;
        app.detail_save_rect = None;
        app.detail_val_rects = Vec::new();
        draw_header(f, app, outer[0], false);
        draw_list(f, app, outer[1]);
    }

    draw_footer(f, app, outer[2]);

    app.popup_close_rect = None;

    if app.dialog.is_some() {
        draw_dialogs(f, app, area);
    }

    if app.cmd_open {
        draw_cmd(f, app, area);
    }

    if app.meta_open {
        draw_meta(f, app, area);
    }

    if app.err_open {
        err::draw_err(f, app, area);
    }

    if app.pieces_open {
        draw_pieces(f, app, area);
    }

    if app.trackers_open {
        draw_trackers(f, app, area);
    }

    if app.help_open {
        draw_help(f, app, area);
    }

    if app.about_open {
        draw_about(f, app, area);
    }

    if app.val_open {
        draw_val_popup(f, app, area);
    }

    if let Some((x, y)) = app.dlg_cursor_screen {
        if !app.pieces_open
            && !app.trackers_open
            && !app.help_open
            && !app.about_open
            && !app.val_open
            && !app.cmd_open
        {
            f.set_cursor_position(ratatui::layout::Position { x, y });
        }
    }

    if app.cmd_open {
        if let Some((x, y)) = app.cmd_cursor_screen {
            f.set_cursor_position(ratatui::layout::Position { x, y });
        }
    } else {
        app.cmd_cursor_screen = None;
    }
}

#[cfg(test)]
mod cursor_tests {

    use ratatui::{backend::TestBackend, Terminal};

    use super::*;
    use crate::app::DialogKind;

    #[test]
    fn dialog_native_cursor_published_and_positioned() {
        let mut app = crate::app::App::new();
        app.open_add_dialog();
        {
            let d = app.dialog.as_mut().unwrap();
            assert_eq!(d.kind, DialogKind::Add);
            d.url.set("https://ezr.dev/");
            d.focus_field(0);
            d.url.set_cursor(8);
        }
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| draw(f, &mut app)).unwrap();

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
        term.draw(|f| draw(f, &mut app)).unwrap();
        assert_eq!(app.dlg_cursor_screen, Some((37, 12)), "光标列随 cursor");
    }

    #[test]
    fn dialog_field_click_positions_cursor() {
        let mut app = crate::app::App::new();
        app.open_add_dialog();
        {
            let d = app.dialog.as_mut().unwrap();
            d.url.set("https://example.com/path");
            d.focus_field(0);
        }
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| draw(f, &mut app)).unwrap();

        assert!(app.dlg_field_wins[0].is_some(), "渲染层窗口几何已回填");

        use crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

        let mev = |kind: MouseEventKind, col: u16, row: u16| MouseEvent {
            kind,
            column: col,
            row,
            modifiers: KeyModifiers::empty(),
        };
        let click = |app: &mut crate::app::App, col: u16, row: u16| {
            app.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), col, row));
            app.on_mouse(mev(MouseEventKind::Up(MouseButton::Left), col, row));
        };

        click(&mut app, 40, 12);
        let d = app.dialog.as_ref().unwrap();
        assert_eq!(d.focus, 0, "点击聚焦 URL 行");
        assert_eq!(d.url.cursor, 5, "光标落点击列对应字符偏移（: 前）");
        let _ = KeyCode::Esc;

        click(&mut app, 90, 12);
        assert_eq!(app.dialog.as_ref().unwrap().url.cursor, 24, "越末 → 字段尾");
    }

    #[test]
    fn arrow_keys_move_cursor_in_text_fields() {
        let mut app = crate::app::App::new();
        app.open_add_dialog();
        use crossterm::event::{KeyCode, KeyModifiers};

        app.dialog.as_mut().unwrap().url.clear();

        for c in ['a', 'b', 'c'] {
            app.on_dialog_key(KeyCode::Char(c), KeyModifiers::empty());
        }
        let d = app.dialog.as_ref().unwrap();
        assert_eq!(d.url.value, "abc");
        assert_eq!(d.url.cursor, 3, "键入后光标在字段尾");

        app.on_dialog_key(KeyCode::Left, KeyModifiers::empty());
        app.on_dialog_key(KeyCode::Char('X'), KeyModifiers::empty());
        let d = app.dialog.as_ref().unwrap();
        assert_eq!(d.url.value, "abXc", "中位插入落在光标列");
        assert_eq!(d.url.cursor, 3);
        assert_eq!(d.focus, 0, "方向键不跳焦点");

        app.on_dialog_key(KeyCode::Right, KeyModifiers::empty());
        app.on_dialog_key(KeyCode::Right, KeyModifiers::empty());
        app.on_dialog_key(KeyCode::Down, KeyModifiers::empty());
        let d = app.dialog.as_ref().unwrap();
        assert_eq!(d.url.cursor, 4, "Right/Down 到尾钳制（行尾）");

        for _ in 0..6 {
            app.on_dialog_key(KeyCode::Left, KeyModifiers::empty());
        }
        app.on_dialog_key(KeyCode::Up, KeyModifiers::empty());
        let d = app.dialog.as_ref().unwrap();
        assert_eq!(d.url.cursor, 0, "Left/Up 到头钳制（行首）");

        app.on_dialog_key(KeyCode::Right, KeyModifiers::empty());
        app.on_dialog_key(KeyCode::Backspace, KeyModifiers::empty());
        let d = app.dialog.as_ref().unwrap();
        assert_eq!(d.url.value, "bXc", "光标 1 处退格删前字符");
        assert_eq!(d.url.cursor, 0);

        app.on_dialog_key(KeyCode::Tab, KeyModifiers::empty());
        let d = app.dialog.as_ref().unwrap();
        assert_eq!(d.focus, 1);
        assert_eq!(
            d.dir.cursor,
            d.dir.len_chars(),
            "焦点切换单源：光标迁至新字段尾"
        );
        assert_eq!(d.dir.cursor, 14);
    }

    #[test]
    fn bt_limit_fields_focus_cursor_after_last_char() {
        let mut app = crate::app::App::new();
        app.open_add_bt_dialog_with("/tmp/demo.torrent");
        {
            let d = app.dialog.as_mut().unwrap();
            d.down_limit.set("512 KiB/s");
            d.up_limit.set("2 MiB/s");
        }
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        for (focus, label_cols) in [(3usize, 7u16), (4, 8), (5, 8)] {
            app.dialog.as_mut().unwrap().focus_field(focus);
            term.draw(|f| draw(f, &mut app)).unwrap();
            let value = {
                let d = app.dialog.as_ref().unwrap();
                match focus {
                    3 => d.conns.value.clone(),
                    4 => d.down_limit.value.clone(),
                    _ => d.up_limit.value.clone(),
                }
            };
            let (rect, _) = app
                .dlg_field_rects
                .iter()
                .find(|(_, i)| *i == focus)
                .copied()
                .expect("BT 字段矩形回填");
            let (cx, cy) = app.dlg_cursor_screen.expect("BT 聚焦文本行发布终端光标");
            assert_eq!(cy, rect.y, "focus={focus}: 光标行对齐字段行");
            assert_eq!(
                cx,
                rect.x + label_cols + 2 + crate::textfield::w(&value) as u16,
                "focus={focus}: 光标列 = 行首+标签宽+2+值宽（最后字符后方一格）"
            );
        }
    }
}

#[cfg(test)]
mod conns_flags_tests {
    use ratatui::{backend::TestBackend, Terminal};

    use super::*;
    use crate::app::Panel;

    fn render_conns(app: &mut App, w: u16, h: u16) -> String {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        let area = Rect::new(0, 0, w, h);
        term.draw(|f| draw_conns(f, app, area)).unwrap();
        term.backend().to_string()
    }

    #[test]
    fn bt_conns_panel_renders_nine_columns_with_flags_and_relevance() {
        let mut app = App::new();
        app.focus = Panel::Conns;
        let bt = *app
            .filtered()
            .iter()
            .find(|&&i| app.tasks[i].protocol.is_bt() && app.tasks[i].state.shows_conns())
            .expect("正在下载页签含可显示并发的 BT 任务");
        app.selected = app.filtered().iter().position(|&i| i == bt).unwrap();
        assert!(!app.tasks[bt].connections.is_empty(), "BT 任务有并发明细");
        app.tasks[bt].connections[0].flags = "DUOI".to_string();
        app.tasks[bt].connections[0].speed = 1024.0;
        app.tasks[bt].connections[0].relevance = 1.0;

        let text = render_conns(&mut app, 130, 14);
        let head = text
            .lines()
            .find(|l| l.contains("地址"))
            .unwrap_or_else(|| panic!("BT 表头行缺失: {text}"));
        assert!(
            head.contains("标志"),
            "表头含标志列（FR-02-33 八列）: {head:?}"
        );
        let a = head.find("地址").unwrap();
        let fl = head.find("标志").unwrap();
        let d = head.find("下载速度").unwrap();
        assert!(a < fl && fl < d, "标志列位于地址后第二列: {head:?}");
        assert!(
            head.contains("相关度") && head.contains("协议"),
            "相关度列与末列协议在位（FR-02-36 九列）: {head:?}"
        );
        let cl = head.find("客户端").unwrap();
        let rel = head.find("相关度").unwrap();
        let p = head.find("协议").unwrap();
        assert!(
            cl < rel && rel < p,
            "相关度列位于客户端与协议之间（v1.47）: {head:?}"
        );
        let row = text
            .lines()
            .find(|l| l.contains("TCP"))
            .unwrap_or_else(|| panic!("明细行缺失: {text}"));
        assert!(
            row.contains("DUOI"),
            "极值 4 枚连写 DUOI 左对齐渲染（数据宽 4 + 分隔 1 = 视觉列宽 5）: {row:?}"
        );
        assert!(
            row.contains("100.0%"),
            "相关度百分数一位小数（qBt relevance 口径）: {row:?}"
        );
    }

    #[test]
    fn bt_conns_panel_flags_no_flag_dash_and_shrink_base_89() {
        let mut app = App::new();
        app.focus = Panel::Conns;
        let bt = *app
            .filtered()
            .iter()
            .find(|&&i| app.tasks[i].protocol.is_bt() && app.tasks[i].state.shows_conns())
            .expect("正在下载页签含可显示并发的 BT 任务");
        app.selected = app.filtered().iter().position(|&i| i == bt).unwrap();
        for c in &mut app.tasks[bt].connections {
            c.flags = "-".to_string();
        }
        let text = render_conns(&mut app, 130, 14);
        assert!(text.contains("标志"), "表头含标志列: {text}");
        assert!(!text.contains('…'), "宽视口无省略号截断: {text}");

        let narrow = render_conns(&mut app, 80, 14);
        let head = narrow
            .lines()
            .find(|l| l.contains("地址"))
            .unwrap_or_else(|| panic!("窄视口表头缺失: {narrow}"));
        assert!(head.contains("标志"), "窄视口标志列仍首屏可见: {head:?}");
        assert!(
            !narrow.contains('…'),
            "收缩基线 89（下限 26）后客户端单元格无省略号（v1.47 同构）: {narrow}"
        );
    }

    #[test]
    fn bt_task_line_shows_health_and_share_ratio() {
        let mut app = App::new();
        let seeding = app
            .tasks
            .iter()
            .position(|t| t.state == TaskState::Seeding)
            .expect("演示数据含做种中 BT 任务");
        {
            let t = &mut app.tasks[seeding];
            t.seeders = 0;
            t.peers = 35;
            t.availability = 2.418;
            t.uploaded = 1_712_000_000;
        }
        let lines = list::task_lines(&app.tasks[seeding], false, 160, 0, 0);
        let text = lines
            .iter()
            .map(|l| {
                l.spans
                    .iter()
                    .map(|s| s.content.as_ref())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            text.contains("0(45)/35(120)/2.418"),
            "健康度三段 3 位小数 + x1(x2)/y1(y2)（FR-02-37 v1.3/D80④：做种态 SEEDS 括号外 0、PEERS = 35 非种子直连）: {text}"
        );
        assert!(
            text.contains("SR 0.40"),
            "SR 2 位小数（FR-02-38 v1.21，1712MB/4320MB）: {text}"
        );
    }

    #[test]
    fn help_window_contains_eight_flag_legend_entries() {
        let lines = super::popups::help_lines();
        let text = lines
            .iter()
            .map(|l| {
                l.spans
                    .iter()
                    .map(|s| s.content.as_ref())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(
            lines.len(),
            87,
            "帮助内容 87 行（phase-03：83 + 并发连接组 X/H/L 三条 + trackers 组发现来源三行一条）"
        );
        assert!(
            text.contains("Ctrl+R") && text.contains("重新加载配置文件"),
            "帮助【全局】组含 Ctrl+R 条目（FR-01-119 ⑧ 钦定文案）"
        );
        for needle in [
            "D=正在下载 · d=欲下被 choke",
            "U=正在上传 · u=欲传被 choke",
            "O=乐观免 choke · I=入连（对方拨入）",
            "K=对方未 choke 我方，且我方对其无需求",
            "?=我方未 choke 对方，且对方对我方无兴趣",
            "X=来自 PeX 交换的 peer",
            "H=来自 DHT 网络的 peer",
            "L=来自本地发现的 peer",
        ] {
            assert!(
                text.contains(needle),
                "帮助【并发连接】组标志缩写 8 条目（FR-03-14③/D133）缺失: {needle}"
            );
        }
        assert!(
            text.contains("发现来源三行") && text.contains("** [DHT]/[PeX]/[LSD] 置顶灰显"),
            "帮助【trackers 弹窗（T）】组含 sticky 三行说明条目（FR-03-14③）"
        );
        assert!(
            text.contains("磁力链接（含 40 位 infohash）"),
            "帮助【命令窗口（A）】输入内容恢复磁力文案（FR-03-01⑦）"
        );
    }

    #[test]
    fn ctrl_r_shows_toast_on_main_screen() {
        use crossterm::event::{KeyCode, KeyModifiers};

        let mut app = App::new();
        app.toast = None;
        app.on_key(KeyCode::Char('r'), KeyModifiers::CONTROL);
        assert_eq!(
            app.toast.as_deref(),
            Some("✓ 配置已重新加载（演示）"),
            "Ctrl+R → toast（FR-01-119 demo 同构，D81② 固定文案 + 演示标记）"
        );
        assert!(!app.quit, "Ctrl+R 不退出");
    }

    #[test]
    fn ctrl_r_reaches_inside_overlays() {
        use crossterm::event::{KeyCode, KeyModifiers};

        let mut app = App::new();
        app.toast = None;
        app.help_open = true;
        app.on_key(KeyCode::Char('r'), KeyModifiers::CONTROL);
        assert_eq!(
            app.toast.as_deref(),
            Some("✓ 配置已重新加载（演示）"),
            "帮助窗口内 Ctrl+R 仍达（全局可达，CONTROL 分支先于浮层分发）"
        );
        assert!(app.help_open, "Ctrl+R 不改变浮层状态");

        app.toast = None;
        app.help_open = false;
        app.open_add_dialog();
        app.on_key(KeyCode::Char('r'), KeyModifiers::CONTROL);
        assert_eq!(
            app.toast.as_deref(),
            Some("✓ 配置已重新加载（演示）"),
            "对话框内 Ctrl+R 仍达"
        );
        assert!(app.dialog.is_some(), "对话框状态不变");

        app.toast = None;
        app.dialog = None;
        app.on_key(
            KeyCode::Char('R'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT,
        );
        assert_eq!(
            app.toast.as_deref(),
            Some("✓ 配置已重新加载（演示）"),
            "Ctrl+Shift+R 同臂（kitty 协议修饰上报形态）"
        );
    }

    #[test]
    fn plain_r_keeps_retry_semantics() {
        use crossterm::event::{KeyCode, KeyModifiers};

        let mut app = App::new();
        app.selected = 0;
        app.toast = None;
        app.on_key(KeyCode::Char('r'), KeyModifiers::empty());
        assert_ne!(
            app.toast.as_deref(),
            Some("✓ 配置已重新加载（演示）"),
            "裸 r 仍走 retry 臂，不串台 Ctrl+R toast"
        );
    }

    fn flatten(lines: &[ratatui::text::Line<'static>]) -> Vec<String> {
        lines
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
            .collect()
    }

    fn fmt_size_pair(a: u64, b: u64) -> String {
        const KB: f64 = 1_000.0;
        const MB: f64 = 1_000_000.0;
        const GB: f64 = 1_000_000_000.0;
        let (x, y) = (a as f64, b as f64);
        let unit = if y >= GB {
            ("GB", GB)
        } else if y >= MB {
            ("MB", MB)
        } else if y >= KB {
            ("KB", KB)
        } else {
            ("B", 1.0)
        };
        let (u, div) = unit;
        if u == "GB" {
            format!("{:.2}/{:.2} {}", x / div, y / div, u)
        } else if u == "MB" {
            format!("{:.1}/{:.1} {}", x / div, y / div, u)
        } else {
            format!("{:.0}/{:.0} {}", x / div, y / div, u)
        }
    }

    #[test]
    fn bt_task_title_carries_total_size_and_detail_drops_pair() {
        let app = App::new();
        let bt = app
            .tasks
            .iter()
            .position(|t| t.protocol.is_bt() && t.state == TaskState::Downloading)
            .expect("演示数据含下载中 BT 任务");
        let t = &app.tasks[bt];
        let total_txt = fmt_size(t.total);
        let rows = flatten(&list::task_lines(t, false, 160, 0, 0));
        let l1 = &rows[0];
        let l3 = &rows[2];
        assert!(
            l1.contains(&format!("[下载中] {total_txt}")),
            "任务行状态徽标后以间隔显示 <总字节>（操作者调整轮）: {l1:?}"
        );
        assert!(
            !l3.contains("GB"),
            "明细行不再含 <已下载>/<总字节> 尺寸对: {l3:?}"
        );
        assert!(l3.contains("SR"), "SR 缩写项保留（FR-02-38 v1.21）: {l3:?}");
        assert!(l3.contains("LT"), "LT 缩写项保留（FR-02-38 v1.21）: {l3:?}");
        assert!(
            l3.contains(&format!("{}/{:.3}", sp_txt(t), t.availability)),
            "seeders/peers x1(x2)/y1(y2) + 健康度三段保留（FR-02-37 v1.3，D80④ peers=y1 直读）: {l3:?}"
        );
    }

    #[test]
    fn http_task_rows_move_total_to_title_and_drop_pair() {
        let app = App::new();
        let http = app
            .tasks
            .iter()
            .position(|t| {
                t.state == TaskState::Downloading && !t.protocol.is_bt() && t.size_known()
            })
            .expect("演示数据含尺寸已知的下载中 HTTP(S) 任务");
        let t = &app.tasks[http];
        let total_txt = fmt_size(t.total);
        let rows = flatten(&list::task_lines(t, false, 160, 0, 0));
        let l1 = &rows[0];
        let l3 = &rows[2];
        assert!(
            l1.contains(&format!("[下载中] {total_txt}")),
            "HTTP 任务行状态徽标后以间隔显示 <总字节>（全类型调整轮）: {l1:?}"
        );
        assert!(
            !l3.contains(&fmt_size(t.total)) && !l3.contains(&fmt_size(t.downloaded)),
            "HTTP 明细行不再含 <已下载>/<总字节> 尺寸对: {l3:?}"
        );
        assert!(
            l3.contains(" LT ") && !l3.contains("剩余"),
            "HTTP 明细行「剩余」同改 LT（FR-02-38 v1.22/D77②，v1.54 裁决扩面）: {l3:?}"
        );
    }

    #[test]
    fn unknown_size_http_task_hides_title_size_and_pair() {
        let app = App::new();
        let unk = app
            .tasks
            .iter()
            .position(|t| {
                t.state == TaskState::Downloading && !t.protocol.is_bt() && !t.size_known()
            })
            .expect("演示数据含尺寸未知的下载中 HTTP 任务");
        let t = &app.tasks[unk];
        let rows = flatten(&list::task_lines(t, false, 160, 0, 0));
        let l1 = &rows[0];
        let l3 = &rows[2];
        assert!(
            l1.ends_with("?%"),
            "尺寸未知任务行进度列仍显示 ?%（无伪造总字节）: {l1:?}"
        );
        assert!(
            !l3.contains("? B"),
            "尺寸未知任务明细行不再含 <已下载>/? B 对: {l3:?}"
        );
    }

    #[test]
    fn failed_queued_completed_details_drop_size_items() {
        let app = App::new();
        let f = app
            .tasks
            .iter()
            .position(|t| t.state == TaskState::Failed)
            .expect("演示数据含已失败任务");
        let tf = &app.tasks[f];
        let rows = flatten(&list::task_lines(tf, false, 160, 0, 0));
        assert!(
            rows[0].contains(&format!("[已失败] {}", fmt_size(tf.total))),
            "已失败任务行状态徽标后显示 <总字节>: {:?}",
            rows[0]
        );
        assert!(
            !rows[2].contains("GB") && !rows[2].contains("MB"),
            "已失败明细行不再含尺寸对: {:?}",
            rows[2]
        );
        assert!(
            rows[2].contains("重试"),
            "已失败明细行保留重试信息: {:?}",
            rows[2]
        );
        let q = app
            .tasks
            .iter()
            .position(|t| t.state == TaskState::Queued)
            .expect("演示数据含等待中任务");
        let tq = &app.tasks[q];
        let rows = flatten(&list::task_lines(tq, false, 160, 2, 0));
        assert!(
            rows[0].contains(&format!("[等待中] {}", fmt_size(tq.total))),
            "等待中任务行状态徽标后显示 <总字节>: {:?}",
            rows[0]
        );
        assert!(
            !rows[2].contains("GB") && !rows[2].contains("MB"),
            "等待中明细行不再含尺寸对: {:?}",
            rows[2]
        );
        assert!(
            rows[2].contains("排队") || rows[2].contains("槽位"),
            "等待中明细行保留排队提示: {:?}",
            rows[2]
        );
        let c = app
            .tasks
            .iter()
            .position(|t| t.state == TaskState::Completed)
            .expect("演示数据含已完成任务");
        let tc = &app.tasks[c];
        let rows = flatten(&list::task_lines(tc, false, 160, 0, 0));
        assert!(
            rows[0].contains(&format!("[已完成] {}", fmt_size(tc.total))),
            "已完成任务行状态徽标后显示 <总字节>: {:?}",
            rows[0]
        );
        assert!(
            !rows[2].contains("GB") && !rows[2].contains("MB"),
            "已完成明细行不再含尺寸（总字节已上移任务行）: {:?}",
            rows[2]
        );
        assert!(
            rows[2].contains("校验成功") || rows[2].contains("无校验"),
            "已完成明细行保留校验结论: {:?}",
            rows[2]
        );
    }

    #[test]
    fn seeding_task_title_carries_total_and_detail_drops_uploaded_pair() {
        let app = App::new();
        let seeding = app
            .tasks
            .iter()
            .position(|t| t.state == TaskState::Seeding)
            .expect("演示数据含做种中 BT 任务");
        let t = &app.tasks[seeding];
        let total_txt = fmt_size(t.total);
        let rows = flatten(&list::task_lines(t, false, 160, 0, 0));
        let l1 = &rows[0];
        let l3 = &rows[2];
        assert!(
            l1.contains(&format!("[做种中] {total_txt}")),
            "做种中任务行状态徽标后显示 <总字节>（全类型统一口径）: {l1:?}"
        );
        assert!(
            !l3.contains("已上传") && !l3.contains(&fmt_size_pair(t.uploaded, t.total)),
            "做种明细行已上传对退役（v1.50，上传量仅经分享率体现）: {l3:?}"
        );
        assert!(l3.contains("SR"), "做种明细行保留 SR 缩写项: {l3:?}");
        assert!(
            !l3.contains("剩余做种"),
            "做种明细行剩余做种项退役（FR-02-38 v1.21，退出规则归 FR-02-40）: {l3:?}"
        );
    }

    #[test]
    fn slice_spans_window_width_invariant_mixed_cjk() {
        let spans = vec![
            Span::raw(pad_right("地址", 18)),
            Span::raw(" "),
            Span::raw(pad_left("下载速度", 12)),
            Span::raw(" "),
            Span::raw(pad_right("qBittorrent/5.1.2", 26)),
            Span::raw(" "),
            Span::raw(pad_left("相关度", 7)),
            Span::raw(" "),
            Span::raw(pad_right("TCP", 8)),
        ];
        let total: usize = spans.iter().map(|s| w(&s.content)).sum();
        for cut in 0..=total {
            let out = slice_spans(&spans, cut);
            let got: usize = out.iter().map(|s| w(&s.content)).sum();
            assert_eq!(got, total - cut, "cut={cut} 切片后可见宽度恒等");
        }
    }

    #[test]
    fn slice_spans_keeps_header_and_data_cells_aligned_at_any_offset() {
        let cw = 26usize;
        let head = vec![
            Span::raw(pad_right("地址", 18)),
            Span::raw(" "),
            Span::raw(pad_right("标志", 4)),
            Span::raw(" "),
            Span::raw(pad_left("下载速度", 12)),
            Span::raw(" "),
            Span::raw(pad_left("上传速度", 12)),
            Span::raw(" "),
            Span::raw(pad_left("累计下载", 10)),
            Span::raw(" "),
            Span::raw(pad_left("累计上传", 10)),
            Span::raw(" "),
            Span::raw(pad_right("客户端", cw)),
            Span::raw(" "),
            Span::raw(pad_left("相关度", 7)),
            Span::raw(" "),
            Span::raw(pad_right("协议", 8)),
        ];
        let row = vec![
            Span::raw(pad_right("185.*.92/4829", 18)),
            Span::raw(" "),
            Span::raw(pad_right("DU", 4)),
            Span::raw(" "),
            Span::raw(pad_left("229 KiB/s", 12)),
            Span::raw(" "),
            Span::raw(pad_left("28 KiB/s", 12)),
            Span::raw(" "),
            Span::raw(pad_left("1.4 MB", 10)),
            Span::raw(" "),
            Span::raw(pad_left("242 KB", 10)),
            Span::raw(" "),
            Span::raw(pad_right("qBittorrent/5.1.2", cw)),
            Span::raw(" "),
            Span::raw(pad_left("36.1%", 7)),
            Span::raw(" "),
            Span::raw(pad_right("TCP", 8)),
        ];
        let proto_start = 18 + 1 + 4 + 1 + 12 + 1 + 12 + 1 + 10 + 1 + 10 + 1 + cw + 1 + 7 + 1;
        let pos_of = |spans: &[Span<'static>], token: &str| -> Option<usize> {
            let mut acc = 0usize;
            for s in spans {
                if let Some(i) = s.content.find(token) {
                    return Some(acc + w(&s.content[..i]));
                }
                acc += w(&s.content);
            }
            None
        };
        for cut in 0..proto_start + 8 {
            let h = slice_spans(&head, cut);
            let d = slice_spans(&row, cut);
            let hp = pos_of(&h, "协").map(|p| p + cut);
            let dp = pos_of(&d, "TCP").map(|p| p + cut);
            assert_eq!(
                hp, dp,
                "cut={cut} 协议列单元格起点在任意滚动偏移下表头/数据对齐"
            );
        }
    }

    #[test]
    fn conns_panel_renders_protocol_aligned_at_straddle_scroll() {
        let mut app = App::new();
        app.focus = Panel::Conns;
        let bt = *app
            .filtered()
            .iter()
            .find(|&&i| app.tasks[i].protocol.is_bt() && app.tasks[i].state.shows_conns())
            .expect("正在下载页签含可显示并发的 BT 任务");
        app.selected = app.filtered().iter().position(|&i| i == bt).unwrap();
        app.conns_hscroll = 59;
        let w = 61u16;
        let mut term = Terminal::new(TestBackend::new(w, 12)).unwrap();
        let area = Rect::new(0, 0, w, 12);
        term.draw(|f| draw_conns(f, &mut app, area)).unwrap();
        let buf = term.backend().buffer().clone();
        let cell_at = |x: u16, y: u16| buf[(x, y)].symbol().to_string();
        let mut xie = None;
        let mut tcp = None;
        for y in 0..12u16 {
            for x in 0..w {
                let s = cell_at(x, y);
                if s == "协" && xie.is_none() {
                    xie = Some((x, y));
                }
                if s == "T" && tcp.is_none() {
                    let right: String = (1..3).map(|k| cell_at(x + k, y)).collect();
                    if right == "CP" {
                        tcp = Some((x, y));
                    }
                }
            }
        }
        let (hx, hy) = xie.expect("表头协议列在位");
        let (dx, dy) = tcp.expect("数据 TCP 值在位");
        assert_eq!(
            hx, dx,
            "跨列滚动偏移（hscroll=59 切入「载」右半）下协议表头与数据同列渲染"
        );
        assert_ne!(hy, dy, "表头行与数据行分层");
    }

    #[test]
    fn tab_switch_preserves_and_restores_selection_and_scroll() {
        let mut app = App::new();
        app.selected = 2;
        app.scroll = 0;
        let origin_id = app.tasks[app.filtered()[2]].id;
        app.cycle_filter(1);
        app.selected = app.filtered().len() - 1;
        app.scroll_to_selection();
        assert_ne!(app.sel_task().map(|t| t.id), Some(origin_id));
        app.cycle_filter(-1);
        assert_eq!(app.filter, 0);
        assert_eq!(
            app.sel_task().map(|t| t.id),
            Some(origin_id),
            "切回原页签选回原任务（快照按任务身份还原，FR-01-117）"
        );
        assert_eq!(app.selected, 2, "选中索引还原");
        assert_eq!(app.scroll, 0, "滚动位置还原");
    }

    #[test]
    fn tab_switch_relocates_selection_by_task_identity_when_tab_set_shifts() {
        let mut app = App::new();
        app.selected = 2;
        app.scroll = 0;
        let origin_id = app.tasks[app.filtered()[2]].id;
        app.cycle_filter(1);
        app.tasks[0].state = TaskState::Completed;
        app.cycle_filter(-1);
        assert_eq!(
            app.sel_task().map(|t| t.id),
            Some(origin_id),
            "页签集合位移后仍按任务身份选回原任务"
        );
        assert_eq!(app.selected, 1, "选中索引随集合位移重新定位到原任务新位置");
    }

    #[test]
    fn tab_switch_clamps_restored_state_when_tab_set_shrinks_and_renders_all_rows() {
        let mut app = App::new();
        app.cycle_filter(1);
        app.selected = app.filtered().len() - 1;
        app.scroll_to_selection();
        let tail_id = app.sel_task().map(|t| t.id).expect("页签 1 非空");
        app.cycle_filter(-1);
        let ti = app
            .tasks
            .iter()
            .position(|t| t.id == tail_id)
            .expect("任务仍在 tasks 中");
        app.tasks[ti].state = TaskState::Downloading;
        app.cycle_filter(1);
        let flen = app.filtered().len();
        assert!(
            app.selected < flen,
            "还原状态越界时夹紧（selected={}/len={flen}）",
            app.selected
        );
        assert_eq!(app.selected, flen - 1, "原尾项已移出 → 兜底夹紧到新尾项");
        let w = 110u16;
        let h = 34u16;
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        let area = Rect::new(0, 0, w, h);
        term.draw(|f| draw_list(f, &mut app, area)).unwrap();
        let buf = term.backend().buffer().clone();
        let mut rows: Vec<String> = vec![String::new(); h as usize];
        for y in 0..h {
            for x in 0..w {
                rows[y as usize].push_str(buf[(x, y)].symbol());
            }
        }
        let text = rows.join("\n");
        let compact = text.replace(' ', "");
        assert!(
            compact.contains("[做种中]") && compact.contains("[已完成]"),
            "切回页签后全列表渲染（做种中/已完成行同屏可见）: {text}"
        );
        assert!(
            compact.contains(&format!("{flen}/{flen}项")),
            "列表计数行显示 {flen}/{flen} 项: {text}"
        );
    }
}

#[cfg(test)]
mod fmt_speed_binary_tests {
    use super::*;

    #[test]
    fn speed_units_binary_four_tiers() {
        assert_eq!(fmt_speed(0.0), "0 B/s");
        assert_eq!(fmt_speed(1023.0), "1023 B/s");
        assert_eq!(fmt_speed(1024.0), "1 KiB/s");
        assert_eq!(fmt_speed(1500.0), "1 KiB/s");
        assert_eq!(fmt_speed(307_200.0), "300 KiB/s");
        assert_eq!(fmt_speed(1_048_576.0), "1.0 MiB/s");
        assert_eq!(fmt_speed(1_073_741_824.0), "1.00 GiB/s");
        assert!(!fmt_speed(2_000_000.0).contains("MB/s"));
        assert!(!fmt_speed(1500.0).contains("KB/s"));
    }
}

#[test]
fn fold_name_dots_caps_at_32_display_widths() {
    let exact = "a".repeat(32);
    assert_eq!(fold_name_dots(&exact, 32), exact);
    let long = "a".repeat(33);
    let folded = fold_name_dots(&long, 32);
    assert_eq!(folded, format!("{}...", "a".repeat(29)));
    assert_eq!(w(&folded), 32);
    let cjk16 = "汉".repeat(16);
    assert_eq!(fold_name_dots(&cjk16, 32), cjk16);
    let cjk17 = "汉".repeat(17);
    let folded_cjk = fold_name_dots(&cjk17, 32);
    assert!(folded_cjk.ends_with("..."));
    assert!(w(&folded_cjk) <= 32, "折叠后总长恒 ≤ 32（FR-01-118 上限）");
    assert_eq!(
        w(&folded_cjk),
        31,
        "CJK 粒度边界：预算 29 列容纳 14 个完整汉字（28 列）+ 3 点 = 31 ≤ 32"
    );
    assert!(folded_cjk.starts_with(&"汉".repeat(14)));
    assert!(!folded_cjk.contains('\u{FFFD}'));
    let folded20 = fold_name_dots(&long, 20);
    assert_eq!(w(&folded20), 20);
}

#[test]
fn sp_txt_omits_parens_when_tracker_unknown() {
    let app = App::new();
    let bt = app
        .tasks
        .iter()
        .position(|t| t.protocol.is_bt() && t.tracker_seeds.is_some())
        .expect("演示数据含带 tracker 值的 BT 任务");
    let t = &app.tasks[bt];
    let x2 = t.tracker_seeds.unwrap();
    let y2 = t.tracker_peers.unwrap();
    let y1 = t.peers;
    assert_eq!(
        list::sp_txt(t),
        format!("{}({})/{}({})", t.seeders, x2, y1, y2),
        "y1 = 连接的非种子 peers 数（Task.peers 与产品口径一致直读，FR-02-37 v1.3/D80④）"
    );
    let mut t2 = t.clone();
    t2.tracker_seeds = None;
    t2.tracker_peers = None;
    assert_eq!(
        list::sp_txt(&t2),
        format!("{}/{}", t.seeders, y1),
        "tracker 值未知 → 括号段省略（D78②，qBt total == -1 同款）"
    );
}

#[cfg(test)]
mod phase5_sync_tests {
    use ratatui::{backend::TestBackend, Terminal};

    use super::*;

    fn render_full(app: &mut App, w: u16, h: u16) -> String {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        term.draw(|f| draw(f, app)).unwrap();
        term.backend().to_string()
    }

    fn select_first(app: &mut App, pred: impl Fn(&crate::app::Task) -> bool) -> usize {
        let idx = app.tasks.iter().position(pred).expect("演示数据含目标任务");
        app.set_filter(if pred_is_done(&app.tasks[idx]) { 1 } else { 0 });
        let pos = app
            .filtered()
            .iter()
            .position(|&i| i == idx)
            .expect("目标在所选页签内");
        app.selected = pos;
        pos
    }

    fn pred_is_done(t: &crate::app::Task) -> bool {
        t.state.is_done()
    }

    #[test]
    fn http_detail_chunk_row_shows_dynamic_segments_label() {
        let mut app = App::new();
        select_first(&mut app, |t| {
            !t.protocol.is_bt() && t.state == TaskState::Downloading && t.resumable
        });
        let s = render_full(&mut app, 120, 40);
        assert!(
            s.contains(" · 动态分段"),
            "HTTP 详情分块行 = 字节对 · 动态分段（D83/FR-05-13）: {s}"
        );
        assert!(!s.contains("/块"), "HTTP 动态分段无块口径: {s}");
    }

    #[test]
    fn bt_detail_chunk_row_keeps_block_label() {
        let mut app = App::new();
        select_first(&mut app, |t| {
            t.protocol.is_bt() && t.state == TaskState::Downloading
        });
        let s = render_full(&mut app, 120, 40);
        assert!(s.contains("/块"), "BT 详情分块行保留块口径: {s}");
        assert!(
            s.contains(" · 256 KB/块"),
            "BT 分块行块大小标签 256 KB: {s}"
        );
    }

    #[test]
    fn http_pieces_popup_meta_uses_segments_and_actual_conns() {
        let mut app = App::new();
        select_first(&mut app, |t| {
            !t.protocol.is_bt() && t.state == TaskState::Downloading && t.resumable
        });
        let expected_conns = app
            .sel_task()
            .unwrap()
            .connections
            .iter()
            .filter(|c| c.is_active())
            .count();
        app.open_pieces();
        let s = render_full(&mut app, 120, 40);
        assert!(s.contains("分块状态"), "弹窗标题: {s}");
        assert!(
            s.contains(" · 块大小 1.00 MiB · "),
            "pieces 元信息行 = 块大小 fmt(min_split) 口径（v1.67/D105②）: {s}"
        );
        assert!(
            s.contains(&format!("块 · 并发 {expected_conns}")),
            "计数单位「块」且「并发」= 实际连接数（D99⑤，非设置值）: {s}"
        );
        assert!(
            !s.contains(" · 动态分段 · "),
            "HTTP 弹窗无动态分段口径（D104）: {s}"
        );
    }

    #[test]
    fn paused_http_pieces_popup_zero_conns_and_partial_cells() {
        let mut app = App::new();
        select_first(&mut app, |t| {
            !t.protocol.is_bt() && t.state == TaskState::Paused
        });
        app.open_pieces();
        let s = render_full(&mut app, 120, 40);
        assert!(
            s.contains("块 · 并发 0"),
            "暂停任务「并发」= 0（无活跃连接）且单位「块」（v1.66）: {s}"
        );
        let grid_line = s
            .lines()
            .find(|l| l.contains("🟨") && l.contains("⬜"))
            .expect("网格行含部分段与未下载段");
        assert!(
            !grid_line.contains("🟦"),
            "非下载中网格无 🟦（图例行除外）: {grid_line}"
        );
    }

    #[test]
    fn bt_pieces_popup_meta_keeps_block_size() {
        let mut app = App::new();
        select_first(&mut app, |t| {
            t.protocol.is_bt() && t.state == TaskState::Downloading
        });
        app.open_pieces();
        let s = render_full(&mut app, 120, 40);
        assert!(
            s.contains("块大小 256 KB"),
            "BT pieces 元信息 = 块大小口径: {s}"
        );
        assert!(s.contains(" 块 · 并发 "), "BT pieces 单位「块」: {s}");
        assert!(!s.contains("段 · "), "BT 弹窗无「段」口径: {s}");
    }

    #[test]
    fn http_conns_panel_renders_info_column_with_three_states() {
        let mut app = App::new();
        select_first(&mut app, |t| {
            !t.protocol.is_bt() && t.state == TaskState::Downloading && t.resumable
        });
        let ti = app.filtered()[app.selected];
        let id0 = app.tasks[ti].connections[0].id;
        assert!(app.tasks[ti].connections[1].id > id0, "连接 id 递增编号");
        {
            let t = &mut app.tasks[ti];
            for c in t.connections.iter_mut() {
                c.cum_down = c.cum_down.max(1024);
            }
        }
        let s = {
            let mut term = Terminal::new(TestBackend::new(130, 14)).unwrap();
            term.draw(|f| draw_conns(f, &mut app, Rect::new(0, 0, 130, 14)))
                .unwrap();
            term.backend().to_string()
        };
        let head = s
            .lines()
            .find(|l| l.contains("序号"))
            .unwrap_or_else(|| panic!("HTTP 表头缺失: {s}"));
        assert!(
            head.contains("信息"),
            "HTTP 并发面板「信息」列在位（FR-05-13 v1.2/D94）: {head:?}"
        );
        let seq = head.find("序号").unwrap();
        let info = head.find("信息").unwrap();
        let cum = head.find("累计下载").unwrap();
        assert!(seq < cum && cum < info, "信息列为末列: {head:?}");
        assert!(
            s.contains("正在接收数据..."),
            "在传连接信息 = 正在接收数据...: {s}"
        );
        assert!(
            s.lines().any(|l| l.contains(&format!("{id0}"))),
            "序号列 = 连接 id: {s}"
        );
    }

    #[test]
    fn http_conns_info_connecting_and_retrying_arms() {
        let mut app = App::new();
        select_first(&mut app, |t| {
            !t.protocol.is_bt() && t.state == TaskState::Downloading && t.resumable
        });
        {
            let ti = app.filtered()[app.selected];
            let t = &mut app.tasks[ti];
            t.connections[0].phase = ConnPhase::Connecting;
            t.connections[1].retry_reason = Some("连接超时".to_string());
        }
        let mut term = Terminal::new(TestBackend::new(130, 14)).unwrap();
        term.draw(|f| draw_conns(f, &mut app, Rect::new(0, 0, 130, 14)))
            .unwrap();
        let s = term.backend().to_string();
        assert!(s.contains("正在连接..."), "连接臂: {s}");
        assert!(s.contains("正在重试：连接超时"), "重试臂: {s}");
    }

    #[test]
    fn http_info_cell_blank_for_connecting_speed_dash() {
        let mut app = App::new();
        select_first(&mut app, |t| {
            !t.protocol.is_bt() && t.state == TaskState::Downloading && t.resumable
        });
        {
            let ti = app.filtered()[app.selected];
            let t = &mut app.tasks[ti];
            for c in t.connections.iter_mut() {
                c.cum_down = 0;
            }
        }
        let mut term = Terminal::new(TestBackend::new(130, 14)).unwrap();
        term.draw(|f| draw_conns(f, &mut app, Rect::new(0, 0, 130, 14)))
            .unwrap();
        let s = term.backend().to_string();
        assert!(
            s.contains("正在连接..."),
            "cum=0（未传字节）连接信息呈连接臂口径: {s}"
        );
    }

    #[test]
    fn percent_floors_to_tenth_below_full() {
        let mut app = App::new();
        let idx = select_first(&mut app, |t| t.state == TaskState::Downloading);
        {
            let t = &mut app.tasks[idx];
            t.total = 1_000_000;
            t.downloaded = 999_600;
        }
        let lines = list::task_lines(&app.tasks[idx], false, 80, 0, 0);
        let s: String = lines[0].spans.iter().map(|x| x.content.as_ref()).collect();
        assert!(s.contains("99.9%"), "99.96% 地板到 99.9%: {s}");
        assert!(!s.contains("100.0%"), "未收满不得 100.0%: {s}");
        {
            let t = &mut app.tasks[idx];
            t.downloaded = 1_000_000;
        }
        let lines = list::task_lines(&app.tasks[idx], false, 80, 0, 0);
        let s: String = lines[0].spans.iter().map(|x| x.content.as_ref()).collect();
        assert!(s.contains("100.0%"), "收满即 100.0%: {s}");
    }

    #[test]
    fn failed_countdown_reaches_cap_only_at_max_retries() {
        let mut app = App::new();
        let idx = app
            .tasks
            .iter()
            .position(|t| t.state == TaskState::Failed)
            .expect("演示数据含失败任务");
        {
            let t = &mut app.tasks[idx];
            t.retry_in = None;
            t.retries = 1;
            t.max_retries = 5;
            t.fail_kind = Some(crate::app::FailKind::Transient);
        }
        let lines = list::task_lines(&app.tasks[idx], false, 80, 0, 0);
        let s: String = lines[2].spans.iter().map(|x| x.content.as_ref()).collect();
        assert!(
            s.contains("不自动重试"),
            "未达上限且非 Fatal/Verify → 不自动重试（产品同构）: {s}"
        );
        {
            let t = &mut app.tasks[idx];
            t.retries = 5;
        }
        let lines = list::task_lines(&app.tasks[idx], false, 80, 0, 0);
        let s: String = lines[2].spans.iter().map(|x| x.content.as_ref()).collect();
        assert!(s.contains("已达上限"), "达上限 → 已达上限: {s}");
    }
}

#[cfg(test)]
mod ui_v172_tests {
    use ratatui::{backend::TestBackend, Terminal};

    use super::*;
    use crate::app::{cookies_buf, DialogKind};
    use crate::multiline::MultiLineBuf;
    use crossterm::event::{KeyCode, KeyModifiers};

    fn render_app(app: &mut App) -> String {
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| draw(f, app)).unwrap();
        term.backend().to_string()
    }

    #[test]
    fn add_dialog_74x19_with_cookies_box_four_rows() {
        let mut app = App::new();
        app.open_add_dialog();
        let s = render_app(&mut app);
        let a = app.dialog_area.expect("对话框区域回填");
        assert_eq!(
            (a.width, a.height),
            (74, 19),
            "添加框 74×19（Cookies 盒 +1 行：滚动条轨道达交互门槛）"
        );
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
    }

    #[test]
    fn cookies_box_vertical_scrollbar_appears_when_overflow() {
        let mut app = App::new();
        app.open_add_dialog();
        {
            let d = app.dialog.as_mut().unwrap();
            d.cookies.set_text("l1\nl2\nl3\nl4\nl5");
            d.focus_field(7);
        }
        render_app(&mut app);
        assert!(
            app.dlg_cookies_sb.is_some(),
            "内容可视行 > 4 → 垂直滚动条出现（按需显示）"
        );
        let bar = app.dlg_cookies_sb.expect("滚动条几何");
        assert_eq!(
            bar.panel.height, 6,
            "6 行盒内滚动条（track_len=2，箭头/轨道/拖拽全交互）"
        );
        assert_eq!(bar.track_len(), 2, "轨道长 2 ≥ 2：hit() 不再静默");
        let col = bar.panel.x + bar.panel.width - 1;
        assert!(
            matches!(
                bar.hit(col, bar.panel.y + 1),
                Some(crate::scrollbar::Hit::Head)
            ),
            "上箭头可命中"
        );
        assert!(
            matches!(
                bar.hit(col, bar.panel.y + bar.panel.height - 2),
                Some(crate::scrollbar::Hit::Tail)
            ),
            "下箭头可命中"
        );
    }

    #[test]
    fn cookies_focus_alt_enter_newlines_and_plain_enter_confirms() {
        let mut app = App::new();
        app.open_add_dialog();
        app.dialog.as_mut().unwrap().focus_field(7);
        assert_eq!(
            app.dialog.as_ref().unwrap().focus,
            7,
            "Cookies = 添加框焦点 7"
        );
        for c in "k1=v1".chars() {
            app.on_dialog_key(KeyCode::Char(c), KeyModifiers::NONE);
        }
        app.on_dialog_key(KeyCode::Enter, KeyModifiers::ALT);
        for c in "k2=v2".chars() {
            app.on_dialog_key(KeyCode::Char(c), KeyModifiers::NONE);
        }
        let d = app.dialog.as_ref().unwrap();
        assert_eq!(d.cookies.lines.len(), 2, "ALT+ENTER 换行生效（D113）");
        assert_eq!(d.cookies.trim_lines(), vec!["k1=v1", "k2=v2"]);
        assert_eq!(
            app.dialog.as_ref().unwrap().cookies.row,
            1,
            "光标停在第二行"
        );
        app.dialog.as_mut().unwrap().url.clear();
        app.on_dialog_key(KeyCode::Enter, KeyModifiers::NONE);
        assert!(app.dialog.is_some(), "确认被拒（URL 空）对话框保持");
        assert!(
            app.toast
                .as_deref()
                .is_some_and(|m| m.contains("请输入下载 URL")),
            "空 URL 确认拒绝 toast"
        );
        app.on_dialog_key(KeyCode::Tab, KeyModifiers::NONE);
        assert_eq!(
            app.dialog.as_ref().unwrap().focus,
            8,
            "焦点环绕顺延（D111）"
        );
    }

    #[test]
    fn modify_dialog_cookies_prefill_writeback_and_clear() {
        let mut app = App::new();
        let hi = app
            .filtered()
            .iter()
            .copied()
            .find(|&i| !app.tasks[i].protocol.is_bt())
            .expect("演示数据含 HTTP 任务");
        app.selected = app.filtered().iter().position(|&i| i == hi).unwrap();
        app.tasks[hi].cookies = "k1=v1\nk2=v2".to_string();
        app.open_modify_dialog();
        assert_eq!(app.dialog.as_ref().unwrap().kind, DialogKind::Modify);
        assert_eq!(
            app.dialog
                .as_ref()
                .unwrap()
                .cookies
                .lines
                .iter()
                .map(|l| l.value.as_str())
                .collect::<Vec<_>>(),
            vec!["k1=v1", "k2=v2"],
            "修改框 Cookies 预填：多行存储值按 \n 回显原文（D115 修订）"
        );
        assert_eq!(
            app.dialog.as_ref().unwrap().cookies.text(),
            "k1=v1\nk2=v2",
            "预填不改写原文"
        );
        let _ = render_app(&mut app);
        let a = app.dialog_area.expect("修改框区域回填");
        assert_eq!(
            (a.width, a.height),
            (74, 17),
            "修改框 74×17（Cookies 盒 +1 行同添加框口径）"
        );
        let d = app.dialog.as_mut().unwrap();
        d.cookies.set_text("sid=abc");
        app.on_dialog_key(KeyCode::Enter, KeyModifiers::NONE);
        assert!(app.dialog.is_none(), "Enter 确认关闭对话框（D113）");
        let idx = app
            .tasks
            .iter()
            .position(|x| x.id == app.tasks[hi].id)
            .unwrap();
        assert_eq!(
            app.tasks[idx].cookies, "sid=abc",
            "确认回写任务（归一口径：单行输入归一不变）"
        );
        app.open_modify_dialog();
        app.dialog.as_mut().unwrap().cookies.set_text("");
        app.on_dialog_key(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(app.tasks[idx].cookies, "", "清空确认 = 清除（D114 清除臂）");
    }

    #[test]
    fn cookies_raw_semantics_and_buf_roundtrip() {
        let mut b = MultiLineBuf::new();
        b.set_text("  k1=v1  \n\nk2=v2\n");
        assert_eq!(
            b.text(),
            "  k1=v1  \n\nk2=v2\n",
            "缓冲 = 盒内原文逐字保留（不去 \n、不加分号；落库归一见 D114）"
        );
        assert!(MultiLineBuf::new().text().is_empty(), "空缓冲 = 空串");
        let back = cookies_buf("k1=v1\nk2=v2");
        assert_eq!(
            back.lines
                .iter()
                .map(|l| l.value.as_str())
                .collect::<Vec<_>>(),
            vec!["k1=v1", "k2=v2"],
            "预填按 \n 分行，多行原文回显"
        );
        assert_eq!(back.text(), "k1=v1\nk2=v2", "预填→取文往返不变");
        assert!(cookies_buf("").is_buffer_empty(), "空串 = 空缓冲");
    }

    #[test]
    fn add_confirm_stores_normalized_cookies() {
        let mut app = App::new();
        app.open_add_dialog();
        {
            let d = app.dialog.as_mut().unwrap();
            d.url.set("http://example.com/ck.bin");
            d.cookies.set_text("a=1\nb=2");
        }
        app.on_dialog_key(KeyCode::Enter, KeyModifiers::NONE);
        assert!(app.dialog.is_none());
        let idx = app
            .tasks
            .iter()
            .position(|x| x.url == "http://example.com/ck.bin")
            .expect("任务已创建");
        assert_eq!(
            app.tasks[idx].cookies, "a=1; b=2",
            "添加确认 = 归一落库（D114 钦定：逐行 trim、空行剔除、'; ' 衔接）"
        );
    }
}

#[cfg(test)]
mod ui_v170_tests {
    use ratatui::{backend::TestBackend, Terminal};

    use super::*;
    use crate::app::{BtFile, DialogKind, TaskState};

    fn flatten_lines(lines: &[ratatui::text::Line<'static>]) -> Vec<String> {
        lines
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
            .collect()
    }

    fn mouse_down_up(app: &mut App, col: u16, row: u16) {
        use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
        let mev = |kind: MouseEventKind, col: u16, row: u16| MouseEvent {
            kind,
            column: col,
            row,
            modifiers: KeyModifiers::empty(),
        };
        app.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), col, row));
        app.on_mouse(mev(MouseEventKind::Up(MouseButton::Left), col, row));
    }

    fn pick_bt_downloading(app: &App) -> usize {
        app.filtered()
            .iter()
            .position(|&i| {
                app.tasks[i].protocol.is_bt() && app.tasks[i].state == TaskState::Downloading
            })
            .expect("演示数据含下载中 BT 任务")
    }

    fn pick_http_downloading_known(app: &App) -> usize {
        app.filtered()
            .iter()
            .position(|&i| {
                !app.tasks[i].protocol.is_bt()
                    && app.tasks[i].state == TaskState::Downloading
                    && app.tasks[i].size_known()
            })
            .expect("演示数据含尺寸已知的下载中 HTTP 任务")
    }

    #[test]
    fn lt_dash_when_displayed_speed_is_zero() {
        let app = App::new();

        let bi = pick_bt_downloading(&app);
        let mut t = app.tasks[app.filtered()[bi]].clone();
        t.speed = 0.0;
        let l3 = &flatten_lines(&list::task_lines(&t, false, 160, 0, 0))[2];
        assert!(
            l3.contains("↓ 0 B/s"),
            "下载中速度恰为 0 显示 0 B/s: {l3:?}"
        );
        assert!(l3.contains(" LT -"), "零速 LT 显示 dash（D108）: {l3:?}");
        assert!(!l3.contains("--:--"), "零速不再显示 --:--: {l3:?}");

        t.speed = 0.4;
        let l3 = &flatten_lines(&list::task_lines(&t, false, 160, 0, 0))[2];
        assert!(
            l3.contains("↓ 0 B/s") && l3.contains(" LT -"),
            "微小速度取整显示为 0 → LT dash（D108 显示层口径）: {l3:?}"
        );

        t.speed = 500_000.0;
        let l3 = &flatten_lines(&list::task_lines(&t, false, 160, 0, 0))[2];
        let lt = l3.split(" LT ").nth(1).expect("LT 项在位");
        assert!(
            lt.chars().next().is_some_and(|c| c.is_ascii_digit()),
            "正常速度 LT 仍显示预估时长: {l3:?}"
        );

        let hi = pick_http_downloading_known(&app);
        let mut h = app.tasks[app.filtered()[hi]].clone();
        h.speed = 0.0;
        let l3 = &flatten_lines(&list::task_lines(&h, false, 160, 0, 0))[2];
        assert!(
            l3.contains("↓ 0 B/s") && l3.contains(" LT -") && !l3.contains("--:--"),
            "HTTP 零速臂同口径（D108）: {l3:?}"
        );
        h.speed = 0.4;
        let l3 = &flatten_lines(&list::task_lines(&h, false, 160, 0, 0))[2];
        assert!(l3.contains(" LT -"), "HTTP 微小速度取整 → LT dash: {l3:?}");
        h.speed = 500_000.0;
        let l3 = &flatten_lines(&list::task_lines(&h, false, 160, 0, 0))[2];
        let lt = l3.split(" LT ").nth(1).expect("LT 项在位");
        assert!(
            lt.chars().next().is_some_and(|c| c.is_ascii_digit()),
            "HTTP 正常速度 LT 不变: {l3:?}"
        );

        let ui = app
            .tasks
            .iter()
            .position(|t| {
                t.state == TaskState::Downloading && !t.protocol.is_bt() && !t.size_known()
            })
            .expect("演示数据含尺寸未知的下载中 HTTP 任务");
        let mut u = app.tasks[ui].clone();
        u.speed = 500_000.0;
        let l3 = &flatten_lines(&list::task_lines(&u, false, 160, 0, 0))[2];
        assert!(
            l3.contains(" LT -"),
            "尺寸未知 LT dash 臂不受速度影响（既有口径）: {l3:?}"
        );
    }

    #[test]
    fn modify_bt_dialog_buttons_map_to_current_focus_table() {
        let mut app = App::new();
        let bi = pick_bt_downloading(&app);
        let tid = app.tasks[app.filtered()[bi]].id;
        app.selected = bi;
        app.open_modify_bt_dialog();
        assert!(
            matches!(app.dialog.as_ref().unwrap().kind, DialogKind::ModifyBt),
            "前置：修改任务：BT 对话框已打开"
        );
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| draw(f, &mut app)).unwrap();

        let cr = app
            .dlg_btn_rects
            .iter()
            .find(|(_, i)| *i == 8)
            .map(|(r, _)| *r)
            .expect("取消按钮矩形在位（idx 8 = 现行焦点表）");
        let (cx, cy) = (cr.x + cr.width / 2, cr.y);
        mouse_down_up(&mut app, cx, cy);
        assert!(
            app.dialog.is_none(),
            "取消按钮点击 = 关窗无操作（D110 修复）"
        );

        app.selected = app
            .filtered()
            .iter()
            .position(|&i| app.tasks[i].id == tid)
            .expect("任务仍在原页签");
        app.open_modify_bt_dialog();
        term.draw(|f| draw(f, &mut app)).unwrap();
        let or_ = app
            .dlg_btn_rects
            .iter()
            .find(|(_, i)| *i == 7)
            .map(|(r, _)| *r)
            .expect("确定按钮矩形在位（idx 7 = 现行焦点表）");
        let (ox, oy) = (or_.x + or_.width / 2, or_.y);
        mouse_down_up(&mut app, ox, oy);
        assert!(
            app.toast
                .as_deref()
                .unwrap_or_default()
                .contains("BT 任务已更新"),
            "确定按钮点击 = 确认链生效（修复前误关窗不落库）: {:?}",
            app.toast
        );
        assert!(app.dialog.is_none(), "确认后对话框关闭");
    }

    #[test]
    fn add_bt_dialog_buttons_map_to_current_focus_table() {
        let mut app = App::new();
        let before = app.tasks.len();
        app.open_add_bt_dialog_with("/srv/torrents/demo-set.torrent");
        assert!(
            matches!(app.dialog.as_ref().unwrap().kind, DialogKind::AddBt),
            "前置：添加任务：BT 对话框已打开"
        );
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| draw(f, &mut app)).unwrap();

        let cr = app
            .dlg_btn_rects
            .iter()
            .find(|(_, i)| *i == 11)
            .map(|(r, _)| *r)
            .expect("取消按钮矩形在位（idx 11 = 现行焦点表）");
        let (cx, cy) = (cr.x + cr.width / 2, cr.y);
        mouse_down_up(&mut app, cx, cy);
        assert!(
            app.dialog.is_none(),
            "取消按钮点击 = 关窗无操作（D110 同因修复）"
        );
        assert_eq!(app.tasks.len(), before, "取消不落任务");

        app.open_add_bt_dialog_with("/srv/torrents/demo-set.torrent");
        term.draw(|f| draw(f, &mut app)).unwrap();
        let ar = app
            .dlg_btn_rects
            .iter()
            .find(|(_, i)| *i == 10)
            .map(|(r, _)| *r)
            .expect("仅添加按钮矩形在位（idx 10 = 现行焦点表）");
        let (ax, ay) = (ar.x + ar.width / 2, ar.y);
        mouse_down_up(&mut app, ax, ay);
        assert_eq!(
            app.tasks.len(),
            before + 1,
            "仅添加按钮点击 = 落任务（修复前误关窗）"
        );
        assert!(
            app.toast.as_deref().unwrap_or_default().contains("已暂停"),
            "仅添加 toast（暂停态）: {:?}",
            app.toast
        );
    }

    #[test]
    fn bt_progress_map_follows_done_piece_distribution() {
        let mut app = App::new();
        let bi = pick_bt_downloading(&app);
        let tid = app.tasks[app.filtered()[bi]].id;
        app.selected = bi;
        app.open_modify_bt_dialog();
        {
            let d = app.dialog.as_mut().unwrap();
            d.bt_prog_files = vec![
                BtFile {
                    path: "a.bin".to_string(),
                    size: 100,
                    selected: true,
                },
                BtFile {
                    path: "sub/b.bin".to_string(),
                    size: 50,
                    selected: true,
                },
                BtFile {
                    path: "sub/c.bin".to_string(),
                    size: 80,
                    selected: false,
                },
            ];
        }
        let idx = app.tasks.iter().position(|t| t.id == tid).unwrap();
        app.tasks[idx].chunk_done = 1;
        let d = app.dialog.as_ref().unwrap();
        let m = d.bt_progress_map(&app.tasks);
        assert_eq!(
            m,
            vec![
                ("a.bin".to_string(), 100),
                ("sub/b.bin".to_string(), 50),
                ("sub/c.bin".to_string(), 0),
            ],
            "done piece 前缀覆盖 ∩ 文件字节范围（几何交集，D109③），未选恒 0（D109④）"
        );
        let ti = app.tasks.iter().position(|t| t.id == tid).unwrap();
        app.tasks[ti].chunk_done = 0;
        app.tasks[ti].downloaded = 1_000_000;
        let m = app.dialog.as_ref().unwrap().bt_progress_map(&app.tasks);
        assert_eq!(
            m[0],
            ("a.bin".to_string(), 0),
            "列值 = 磁盘态 done piece 口径，不随 downloaded 漂移（D109③ 同源对账）"
        );
        assert_eq!(m[2], ("sub/c.bin".to_string(), 0), "未选文件恒 0（D109④）");
    }

    #[test]
    fn modify_dialog_tree_renders_progress_column_and_add_dialog_does_not() {
        let mut app = App::new();
        let bi = pick_bt_downloading(&app);
        let tid = app.tasks[app.filtered()[bi]].id;
        let ti = app.tasks.iter().position(|t| t.id == tid).unwrap();
        app.tasks[ti].chunk_done = 99_999;
        app.selected = bi;
        app.open_modify_bt_dialog();
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| draw(f, &mut app)).unwrap();
        let buf = term.backend().buffer().clone();
        let rows: Vec<String> = app
            .dlg_btfile_rects
            .iter()
            .map(|(r, _)| {
                (r.x..r.x + r.width)
                    .map(|x| buf[(x, r.y)].symbol().to_string())
                    .collect::<String>()
            })
            .collect();
        assert!(!rows.is_empty(), "文件树行已渲染");
        for (i, r) in rows.iter().enumerate() {
            let tail = r.trim_end();
            assert!(
                tail.ends_with('%'),
                "修改对话框树行 {i} 行尾 = 下载进度列: {r:?}"
            );
            assert!(
                r.contains("[x]") || r.contains("[ ]") || r.contains("[-]"),
                "勾选列仍在位: {r:?}"
            );
        }
        assert!(
            rows.iter().any(|r| r.contains("100.0%")),
            "done 全满（chunk_done 钳制总块数）→ 目录/文件行 100.0%: {rows:?}"
        );

        app.dialog = None;
        app.open_add_bt_dialog_with("/srv/torrents/demo-set.torrent");
        let mut term2 = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term2.draw(|f| draw(f, &mut app)).unwrap();
        let buf2 = term2.backend().buffer().clone();
        let rows2: Vec<String> = app
            .dlg_btfile_rects
            .iter()
            .map(|(r, _)| {
                (r.x..r.x + r.width)
                    .map(|x| buf2[(x, r.y)].symbol().to_string())
                    .collect::<String>()
            })
            .collect();
        for (i, r) in rows2.iter().enumerate() {
            assert!(
                !r.contains('%'),
                "添加对话框无任务进度语义不渲染进度列（D109①）: 行 {i}: {r:?}"
            );
        }
    }
}

#[cfg(test)]
mod dialog_sb_mouse_tests {
    use ratatui::{backend::TestBackend, Terminal};

    use super::*;
    use crate::app::SbKey;
    use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

    fn mev(kind: MouseEventKind, col: u16, row: u16) -> MouseEvent {
        MouseEvent {
            kind,
            column: col,
            row,
            modifiers: KeyModifiers::NONE,
        }
    }

    fn seed_cookies(app: &mut App) -> crate::scrollbar::Bar {
        app.open_add_dialog();
        {
            let d = app.dialog.as_mut().unwrap();
            d.cookies.set_text("l1\nl2\nl3\nl4\nl5\nl6\nl7");
            d.focus_field(7);
            d.cookies.scroll_to(0);
        }
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| draw(f, app)).unwrap();
        app.dlg_cookies_sb.expect("溢出时垂直滚动条出现")
    }

    #[test]
    fn cookie_arrow_hold_released_on_mouse_up_no_yank_back() {
        let mut app = App::new();
        let bar = seed_cookies(&mut app);
        let col = bar.panel.x + bar.panel.width - 1;
        let head_row = bar.panel.y + 1;
        app.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), col, head_row));
        assert!(
            app.sb_hold.is_some(),
            "上箭头按下进入连发（与命令窗口同款）"
        );
        app.on_mouse(mev(MouseEventKind::Up(MouseButton::Left), col, head_row));
        assert!(
            app.sb_hold.is_none() && app.sb_drag.is_none() && app.sb_pressed.is_none(),
            "松开即释放连发/拖拽/按压态"
        );
        app.on_mouse(mev(MouseEventKind::ScrollDown, col - 3, head_row + 1));
        assert_eq!(
            app.dialog.as_ref().unwrap().cookies.view,
            1,
            "滚轮下滚 1 行"
        );
        assert!(
            app.sb_hold.is_none(),
            "松开上箭头后连发已清空：tick 不再自动滚动，向下滚动不被拽回"
        );
    }

    #[test]
    fn cookie_thumb_drag_moves_view() {
        let mut app = App::new();
        let bar = seed_cookies(&mut app);
        let col = bar.panel.x + bar.panel.width - 1;
        let thumb_row = bar.panel.y + 2;
        app.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), col, thumb_row));
        assert_eq!(
            app.sb_drag,
            Some((SbKey::DlgCookies, 0)),
            "滑块按下进入拖拽"
        );
        app.on_mouse(mev(
            MouseEventKind::Drag(MouseButton::Left),
            col,
            thumb_row + 1,
        ));
        assert_eq!(
            app.dialog.as_ref().unwrap().cookies.view,
            3,
            "滑块拖拽随动（travel=1、max=3）"
        );
        app.on_mouse(mev(
            MouseEventKind::Up(MouseButton::Left),
            col,
            thumb_row + 1,
        ));
        assert!(app.sb_drag.is_none(), "松开清除拖拽态");
    }

    #[test]
    fn cookie_pressed_arrow_unhighlights_when_drag_off() {
        let mut app = App::new();
        let bar = seed_cookies(&mut app);
        let col = bar.panel.x + bar.panel.width - 1;
        let tail_row = bar.panel.y + bar.panel.height - 2;
        app.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), col, tail_row));
        assert_eq!(
            app.sb_pressed,
            Some((SbKey::DlgCookies, crate::scrollbar::Arrow::Tail)),
            "按下尾箭头高亮"
        );
        app.on_mouse(mev(
            MouseEventKind::Drag(MouseButton::Left),
            col,
            bar.panel.y + 1,
        ));
        assert_eq!(app.sb_pressed, None, "拖离箭头解除高亮");
        app.on_mouse(mev(
            MouseEventKind::Up(MouseButton::Left),
            col,
            bar.panel.y + 1,
        ));
        assert!(app.sb_hold.is_none(), "松开释放连发");
    }
}

#[cfg(test)]
mod ui_phase3_tests {
    use std::time::Duration;

    use ratatui::{backend::TestBackend, Terminal};

    use super::*;

    fn magnet() -> String {
        "magnet:?xt=urn:btih:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b".to_string()
    }

    fn session_app() -> App {
        let mut app = App::new();
        app.start_meta_session(crate::app::MagnetInfo {
            magnet: magnet(),
            btih: "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b".to_string(),
            trackers: vec!["http://t.example/a".to_string()],
        });
        app
    }

    fn render_meta_only(app: &mut App) -> String {
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| super::meta::draw_meta(f, app, f.area()))
            .unwrap();
        term.backend().to_string()
    }

    fn render_full(app: &mut App, w: u16, h: u16) -> String {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        term.draw(|f| draw(f, app)).unwrap();
        term.backend().to_string()
    }

    fn render_conns(app: &mut App, w: u16, h: u16) -> String {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        let area = Rect::new(0, 0, w, h);
        term.draw(|f| draw_conns(f, app, area)).unwrap();
        term.backend().to_string()
    }

    #[test]
    fn demo_bt_task_flags_show_discovery_sources_with_multi_source_concat() {
        let app = App::new();
        let dl = app
            .tasks
            .iter()
            .find(|t| t.protocol.is_bt() && t.state == TaskState::Downloading)
            .expect("演示数据含下载中 BT 任务");
        let flags: Vec<&str> = dl.connections.iter().map(|c| c.flags.as_str()).collect();
        assert!(
            flags.contains(&"DH"),
            "至少一条 DH 连写多源样例（FR-03-14②）: {flags:?}"
        );
        assert!(flags.contains(&"X"), "PeX 来源旗标样例: {flags:?}");
        assert!(flags.contains(&"H"), "DHT 来源旗标样例: {flags:?}");
        assert!(flags.contains(&"L"), "LSD 来源旗标样例: {flags:?}");
        let seed = app
            .tasks
            .iter()
            .find(|t| t.state == TaskState::Seeding)
            .expect("演示数据含做种中 BT 任务");
        assert!(
            seed.connections.iter().any(|c| c.flags.contains('X')),
            "做种 BT 行旗标含 PeX 来源: {:?}",
            seed.connections
                .iter()
                .map(|c| &c.flags)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn flags_extreme_concat_truncates_with_ellipsis_at_column_width() {
        let mut app = App::new();
        app.focus = Panel::Conns;
        let bt = *app
            .filtered()
            .iter()
            .find(|&&i| app.tasks[i].protocol.is_bt() && app.tasks[i].state.shows_conns())
            .expect("下载中 BT 任务");
        app.selected = app.filtered().iter().position(|&i| i == bt).unwrap();
        app.tasks[bt].connections[0].flags = "DUOIXHL".to_string();
        let text = render_conns(&mut app, 130, 14);
        let row = text
            .lines()
            .find(|l| l.contains("TCP"))
            .unwrap_or_else(|| panic!("明细行缺失: {text}"));
        assert!(
            row.contains("DUO…"),
            "多源极值连写超列宽按显示宽尾部 … 截断展示（FR-03-13④）: {row:?}"
        );
    }

    #[test]
    fn trackers_popup_shows_sticky_discovery_rows_above_real_trackers() {
        let mut app = App::new();
        let bt = app
            .tasks
            .iter()
            .position(|t| {
                t.protocol.is_bt() && t.state == TaskState::Downloading && !t.trackers.is_empty()
            })
            .expect("演示数据含下载中带 trackers 的 BT 任务");
        app.selected = app
            .filtered()
            .iter()
            .position(|&i| i == bt)
            .expect("下载中页签含该任务");
        app.open_trackers_popup();

        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| draw(f, &mut app)).unwrap();
        let text = term.backend().to_string();
        let rows: Vec<String> = text.lines().map(|l| l.replace('\u{fe0e}', "")).collect();

        for literal in ["** [DHT] **", "** [PeX] **", "** [LSD] **"] {
            assert!(
                rows.iter().any(|l| l.contains(literal)),
                "sticky 三行字面缺失: {literal}"
            );
        }
        let dht_row = rows.iter().position(|l| l.contains("** [DHT] **")).unwrap();
        let pex_row = rows.iter().position(|l| l.contains("** [PeX] **")).unwrap();
        let lsd_row = rows.iter().position(|l| l.contains("** [LSD] **")).unwrap();
        assert!(
            dht_row + 1 == pex_row && pex_row + 1 == lsd_row,
            "三行依次置顶"
        );
        let first_tracker = rows
            .iter()
            .position(|l| l.contains("udp://tracker.example"))
            .expect("真实 tracker 行在位");
        assert!(
            first_tracker > lsd_row,
            "sticky 三行位于真实 tracker 行之前: dht={dht_row} lsd={lsd_row} tracker={first_tracker}"
        );
        let between: Vec<&String> = rows[lsd_row + 1..first_tracker].iter().collect();
        assert!(
            between.len() == 1 && between[0].matches('─').count() >= 30,
            "第三行与首条真实 tracker 行之间恰一条通栏 ─ 分隔线（弹窗外透出文本不计）: {between:?}"
        );
        assert!(
            rows[dht_row].contains("4") && rows[dht_row].contains("12"),
            "DHT 行演示计数 Peers=4 Seeds=12: {:?}",
            rows[dht_row]
        );
        assert!(
            rows[lsd_row].contains("1") && rows[lsd_row].contains("3"),
            "LSD 行演示计数 Peers=1 Seeds=3: {:?}",
            rows[lsd_row]
        );
        assert!(
            rows.iter().any(|l| l.contains("工作中")),
            "sticky 状态列演示 = 工作中"
        );
    }

    #[test]
    fn metadata_window_renders_product_shape_with_demo_values() {
        let mut app = session_app();
        let text = render_full(&mut app, 120, 40);
        assert!(
            text.contains(" 获取元数据 "),
            "标题「 获取元数据 」（D123②）: {text}"
        );
        assert!(
            text.contains("magnet:?xt=urn:btih:9f86d081"),
            "磁力行 = magnet 原文只读（wrap 首行载原文前缀）"
        );
        assert!(
            text.contains("正在发现并连接 peer…"),
            "零连接稳态状态行（D123②③ v1.3 口径，产品 popups 同构）"
        );
        assert!(
            text.contains("关闭窗口将终止本次任务创建"),
            "提示行 DIM 文案（D123②）"
        );
        assert!(text.contains("[ 取消 ]"), "底部 [ 取消 ] 按钮");
        let status_row = text
            .lines()
            .position(|l| l.contains("正在发现并连接 peer…"))
            .expect("无 peer 状态行在位");
        let bar_row = text.lines().nth(status_row + 1).unwrap();
        assert!(
            bar_row.contains('░') && !bar_row.contains('█'),
            "无 peer 态进度条为空轨道: {bar_row:?}"
        );
        let meta_only = render_meta_only(&mut app);
        let meta_area = app.meta_area.expect("meta area 回填");
        assert_eq!(
            (meta_area.width, meta_area.height),
            (69, 9),
            "窗口 69×9（demo 同构，操作者 20261215 钦定 +5，v1.3 ①双侧锁定）"
        );
        let status_row = meta_only
            .lines()
            .position(|l| l.contains("正在发现并连接 peer…"))
            .expect("无 peer 状态行在位");
        let bar_row = meta_only.lines().nth(status_row + 1).unwrap();
        let track = bar_row.matches('░').count();
        assert!(
            track == 63 && !bar_row.contains('█'),
            "进度条 = 内容行全宽 63 列（内框 67 − 左右各 2 列 S2 padding；v1.3 窗口 64→69 同步，操作者 bug 轮全宽改判沿袭，原 40 列定宽退役）: {bar_row:?}"
        );

        app.meta_start -= Duration::from_secs(3);
        let text = render_full(&mut app, 120, 40);
        assert!(
            text.contains("连接 peer 3 个 · 元数据 2/4 分片"),
            "状态行演示数值（FR-03-14④）: {text}"
        );
        assert!(text.contains("█"), "分片完成度进度条填充");
        let meta_only = render_meta_only(&mut app);
        let status_row = meta_only
            .lines()
            .position(|l| l.contains("连接 peer 3 个"))
            .expect("有 peer 状态行在位");
        let bar_row = meta_only.lines().nth(status_row + 1).unwrap();
        let fill = bar_row.matches('█').count();
        let track = bar_row.matches('░').count();
        assert!(
            fill == 31 && fill + track == 63,
            "2/4 分片 → 全宽 63 列内 31 填充 + 32 空轨道（filled = 63×2/4）: fill={fill} track={track}"
        );
    }

    #[test]
    fn magnet_ready_transition_prefills_url_row_with_magnet() {
        let mut app = session_app();
        app.meta_start -= Duration::from_secs(6);
        app.tick();
        assert!(!app.meta_open, "就绪转后元数据窗口关闭");
        let text = render_full(&mut app, 120, 40);
        assert!(
            text.contains("url    > magnet:?xt=urn:btih:9f86d081"),
            "首行字段 title = url，值 = magnet 原文（操作者 bug 轮：改名 url + 预填保持 magnet 原文，非 .torrent 路径）: {text}"
        );
    }

    #[test]
    fn metadata_window_esc_terminate_and_ready_transition_open_bt_dialog() {
        let mut app = session_app();
        app.on_key(
            crossterm::event::KeyCode::Esc,
            crossterm::event::KeyModifiers::empty(),
        );
        assert!(!app.meta_open, "Esc 关闭 = 终止");
        assert!(app.dialog.is_none(), "不建演示任务");

        let mut app = session_app();
        app.meta_start -= Duration::from_secs(6);
        app.tick();
        assert!(!app.meta_open, "就绪后元数据窗口自动关闭");
        let d = app.dialog.as_ref().expect("就绪转演示 BT 对话框");
        assert!(d.torrent_lock, "磁力来源 url 行只读");
        assert_eq!(d.torrent.value, magnet());
        assert_eq!(d.trackers.text(), "http://t.example/a", "tr= 预填");
    }

    #[test]
    fn metadata_window_overlay_blocks_panels_and_q_wont_quit() {
        use crossterm::event::{KeyCode, KeyModifiers};
        let mut app = session_app();
        app.on_key(KeyCode::Char('q'), KeyModifiers::empty());
        assert!(!app.meta_open, "浮层内 q 先关窗（终止演示流程）");
        assert!(!app.quit, "不退出程序");
        app.on_key(KeyCode::Esc, crossterm::event::KeyModifiers::empty());
        assert!(!app.quit, "主界面 Esc 无操作");
    }

    #[test]
    fn magnet_confirm_toast_uses_bt_selected_files_format() {
        use crossterm::event::{KeyCode, KeyModifiers};
        let mut app = session_app();
        app.meta_ready_transition();
        let (sel, total_files) = app.dialog.as_ref().unwrap().bt_counts();
        app.on_dialog_key(KeyCode::Enter, KeyModifiers::empty());
        let toast = app.toast.clone().unwrap_or_default();
        assert!(
            toast.starts_with("✓ 已添加任务 #") && toast.contains("（BT，已选 "),
            "确认 toast 与 .torrent 口径统一（D122③）: {toast}"
        );
        assert!(
            toast.contains(&format!("已选 {sel}/{total_files} 文件")),
            "已选 k/n 文件计数: {toast}"
        );
    }
}
