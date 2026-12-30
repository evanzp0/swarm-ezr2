use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use super::scrollable_panel::{ScrollablePanel, ScrollbarMode};
use super::text::{fmt_size, fmt_speed, pad_left, pad_right, slice_spans, truncate};
use super::{
    panel_border_style, panel_title_style, BORDER, DIM, DIM2, FG, FOCUS_BORDER, LIGHT_BLUE,
    MAGENTA, PINK, SEL_BG,
};
use crate::app::{App, Panel, SbKey};
use crate::model::conns::ConnActivity;

/// BT 九列数据宽（FR-02-33 v1.17：地址 18 / 标志 4 / 下载速度 12 / 上传速度 12 /
/// 累计下载 10 / 累计上传 10 / 客户端 34 / 相关度 7 / 协议 8）。
const BT_COLW: [usize; 9] = [18, 4, 12, 12, 10, 10, 34, 7, 8];
/// 客户端列收缩基线（v1.17：随相关度列同步 81→89，max(26, 视口宽 − 89)）。
const BT_CLIENT_SHRINK_BASE: usize = 89;
const BT_CLIENT_MIN: usize = 26;
const BT_PROTO_TEXT_W: usize = 8;
/// BT 内容宽（v1.17：九列数据 115 + 8 分隔 = 123）。
const BT_CONTENT_W: usize = 123;
const HTTP_COLW: [usize; 4] = [4, 12, 10, 18];
const HTTP_CONTENT_W: usize = 47;

fn activity_text(a: &ConnActivity) -> String {
    match a {
        ConnActivity::Connecting => "正在连接...".to_string(),
        ConnActivity::Receiving => "正在接收数据...".to_string(),
        ConnActivity::Retrying(reason) => format!("正在重试：{reason}"),
    }
}

fn active_title(active: usize, max_conc: usize) -> String {
    format!(" {active}/{max_conc} 项 ")
}

fn mask_ip(ip: &str) -> String {
    let ip = ip.trim_start_matches('[').trim_end_matches(']');
    if ip.contains(':') {
        let first = ip.split(':').next().unwrap_or("");
        let last = ip.rsplit(':').next().unwrap_or("");
        format!("{first}:*:{last}")
    } else {
        let first = ip.split('.').next().unwrap_or("");
        let last = ip.rsplit('.').next().unwrap_or("");
        format!("{first}.*.{last}")
    }
}

fn ip_display(addr: &str) -> String {
    let cell = if !addr.contains(':') {
        return pad_right(&truncate(addr, BT_COLW[0]), BT_COLW[0]);
    } else if let Some(i) = addr.find('[') {
        let inner = &addr[i + 1..];
        let inner = inner.split(']').next().unwrap_or(inner);
        let port = addr
            .split(']')
            .nth(1)
            .and_then(|s| s.strip_prefix(':'))
            .unwrap_or("");
        if port.is_empty() {
            mask_ip(inner)
        } else {
            format!("{}/{}", mask_ip(inner), port)
        }
    } else if addr.matches(':').count() == 1 {
        let (ip, port) = addr.split_once(':').unwrap_or((addr, ""));
        if port.is_empty() {
            mask_ip(ip)
        } else {
            format!("{}/{}", mask_ip(ip), port)
        }
    } else {
        let (ip, port) = addr.rsplit_once(':').unwrap_or((addr, ""));
        if port.is_empty() {
            mask_ip(ip)
        } else {
            format!("{}/{}", mask_ip(ip), port)
        }
    };
    pad_right(&truncate(&cell, BT_COLW[0]), BT_COLW[0])
}

type BtRowCells = (
    String,
    String,
    String,
    f64,
    f64,
    u64,
    u64,
    String,
    bool,
    f64,
);

enum Rows {
    Bt(Vec<BtRowCells>),
    Http(Vec<(usize, f64, u64, bool, String)>),
}

impl Rows {
    fn len(&self) -> usize {
        match self {
            Rows::Bt(v) => v.len(),
            Rows::Http(v) => v.len(),
        }
    }
}

pub(super) fn draw_conns(f: &mut Frame, app: &mut App, area: Rect) {
    app.conns_v_scrollbar = None;
    app.conns_h_scrollbar = None;
    app.conns_max_hscroll = 0;

    let (is_bt, rows, max_conc) = conns_row_data(app);

    let focused = app.focus == Panel::Conns && !app.overlay_open();
    let block = ratatui::widgets::Block::default()
        .borders(ratatui::widgets::Borders::ALL)
        .border_type(ratatui::widgets::BorderType::Rounded)
        .border_style(panel_border_style(focused))
        .title(Span::styled(" 并发连接 ", panel_title_style(focused)))
        .title(
            Line::from(Span::styled(
                active_title(rows.len(), max_conc),
                Style::default().fg(DIM),
            ))
            .alignment(Alignment::Right),
        );
    let mut sb = ScrollablePanel::new(ScrollbarMode::Both);
    sb.thumb(if focused { FOCUS_BORDER } else { BORDER })
        .pressed_v(app.sb_arrow_pressed(SbKey::ConnsV))
        .pressed_h(app.sb_arrow_pressed(SbKey::ConnsH));
    let inner = sb.render_block(f, area, block);
    app.conns_area = Some(inner);

    if app.sel_task().is_none() {
        conns_placeholder(f, app, inner, "（未选中任务）");
        return;
    }
    let n_conns = rows.len();
    if n_conns == 0 {
        conns_placeholder(f, app, inner, "（无并发连接）");
        return;
    }

    let vw_pre = inner.width.saturating_sub(4) as usize;
    let client_w = conns_client_w(is_bt, vw_pre);
    let head = conns_head(is_bt, client_w);

    const PAD_X: u16 = 2;
    let view = Rect {
        x: inner.x.saturating_add(PAD_X),
        y: inner.y,
        width: inner.width.saturating_sub(PAD_X * 2),
        height: inner.height,
    };

    let rows_h = (view.height as usize).saturating_sub(1);
    let data_rows = rows_h.max(1);
    let start = app.conns_scroll.min(n_conns.saturating_sub(data_rows));
    let end = (start + data_rows).min(n_conns);
    let show_sel = focused;
    let vw = view.width as usize;
    let content_w = conns_content_w(is_bt, client_w);
    let hscroll = conns_hscroll(app, is_bt, content_w, vw);

    let lines = conns_row_lines(
        &head,
        &rows,
        start,
        end,
        client_w,
        show_sel,
        app.conns_sel,
        hscroll,
    );

    app.visible_conns_rows = data_rows;
    f.render_widget(Paragraph::new(lines), view);

    sb.vertical(n_conns, data_rows, app.conns_scroll)
        .horizontal(content_w, vw, hscroll);
    let bars = sb.render_bars(f, area);
    app.conns_v_scrollbar = bars.vertical;
    app.conns_h_scrollbar = bars.horizontal;
}

fn conns_row_spans(rows: &Rows, i: usize, sel: bool, client_w: usize) -> Vec<Span<'static>> {
    match rows {
        Rows::Bt(v) => bt_row_spans(&v[i], sel, client_w),
        Rows::Http(v) => http_row_spans(&v[i], sel),
    }
}

fn conns_row_lines(
    head: &[Span<'static>],
    rows: &Rows,
    start: usize,
    end: usize,
    client_w: usize,
    show_sel: bool,
    sel: usize,
    hscroll: usize,
) -> Vec<Line<'static>> {
    let mut lines = vec![Line::from(slice_spans(head, hscroll))];
    for i in start..end {
        let row_sel = show_sel && i == sel;
        let spans = conns_row_spans(rows, i, row_sel, client_w);
        lines.push(Line::from(slice_spans(&spans, hscroll)));
    }
    lines
}

fn speed_cell(cx: &CellCtx, on: bool, speed: f64, wd: usize, on_color: Color) -> Span<'static> {
    cx.cell(
        if on {
            fmt_speed(speed)
        } else {
            "-".to_string()
        },
        wd,
        if on { on_color } else { DIM2 },
    )
}

fn conns_placeholder(f: &mut Frame, app: &mut App, inner: Rect, msg: &str) {
    app.visible_conns_rows = 0;
    app.conns_area = None;
    f.render_widget(
        Paragraph::new(Span::styled(msg, Style::default().fg(DIM))).alignment(Alignment::Center),
        inner,
    );
}

fn conns_row_data(app: &App) -> (bool, Rows, usize) {
    match app.sel_task() {
        Some(t) => {
            let shows = t.state.shows_conns();
            if t.protocol.is_bt() {
                let v: Vec<BtRowCells> = if shows {
                    app.bt_conns
                        .get(&t.id)
                        .map(|cs| {
                            cs.iter()
                                .map(|c| {
                                    let (down, up) = app.bt_conn_speeds_of(t.id, c.id);
                                    (
                                        ip_display(&c.addr),
                                        c.flags.clone(),
                                        c.protocol.clone(),
                                        down,
                                        up,
                                        c.cum_down,
                                        c.cum_up,
                                        c.client.clone(),
                                        c.seeder,
                                        c.relevance,
                                    )
                                })
                                .collect()
                        })
                        .unwrap_or_default()
                } else {
                    Vec::new()
                };
                (true, Rows::Bt(v), t.concurrency)
            } else {
                let v: Vec<(usize, f64, u64, bool, String)> = if shows {
                    app.active_conn_ids()
                        .iter()
                        .filter_map(|cid| {
                            let t = app.sel_task()?;
                            t.connections.iter().find(|c| c.id == *cid)?;
                            let speed = app.conn_speed_of(t.id, *cid);
                            let cum = app.conn_cum_of(t.id, *cid);
                            let info = app
                                .conn_activity_of(t.id, *cid)
                                .map(|a| activity_text(&a))
                                .unwrap_or_default();
                            Some((*cid, speed, cum, cum > 0, info))
                        })
                        .collect()
                } else {
                    Vec::new()
                };
                (false, Rows::Http(v), t.concurrency)
            }
        }
        None => (false, Rows::Http(Vec::new()), 0),
    }
}

fn conns_client_w(is_bt: bool, vw_pre: usize) -> usize {
    if is_bt && BT_CONTENT_W > vw_pre {
        vw_pre
            .saturating_sub(BT_CLIENT_SHRINK_BASE)
            .max(BT_CLIENT_MIN)
    } else {
        BT_COLW[6]
    }
}

fn conns_head(is_bt: bool, client_w: usize) -> Vec<Span<'static>> {
    let head_cell = |s: &str, wd: usize| Span::styled(pad_right(s, wd), Style::default().fg(DIM));
    let head_cell_r = |s: &str, wd: usize| Span::styled(pad_left(s, wd), Style::default().fg(DIM));
    if is_bt {
        vec![
            head_cell("地址", BT_COLW[0]),
            Span::raw(" "),
            head_cell("标志", BT_COLW[1]),
            Span::raw(" "),
            head_cell_r("下载速度", BT_COLW[2]),
            Span::raw(" "),
            head_cell_r("上传速度", BT_COLW[3]),
            Span::raw(" "),
            head_cell_r("累计下载", BT_COLW[4]),
            Span::raw(" "),
            head_cell_r("累计上传", BT_COLW[5]),
            Span::raw(" "),
            head_cell("客户端", client_w),
            Span::raw(" "),
            head_cell_r("相关度", BT_COLW[7]),
            Span::raw(" "),
            head_cell("协议", BT_COLW[8]),
        ]
    } else {
        vec![
            head_cell("序号", HTTP_COLW[0]),
            Span::raw(" "),
            head_cell_r("下载速度", HTTP_COLW[1]),
            Span::raw(" "),
            head_cell_r("累计下载", HTTP_COLW[2]),
            Span::raw(" "),
            head_cell("信息", HTTP_COLW[3]),
        ]
    }
}

fn conns_content_w(is_bt: bool, client_w: usize) -> usize {
    if is_bt {
        BT_CONTENT_W - BT_COLW[6] + client_w
    } else {
        HTTP_CONTENT_W
    }
}

fn conns_hscroll(app: &mut App, is_bt: bool, content_w: usize, vw: usize) -> usize {
    app.conns_max_hscroll = content_w.saturating_sub(vw).saturating_add(1);
    let mut hscroll = app.conns_hscroll.min(app.conns_max_hscroll);
    if is_bt {
        let edge = hscroll + vw;
        if edge + BT_PROTO_TEXT_W > content_w && edge < content_w {
            hscroll = app.conns_max_hscroll;
        }
    }
    hscroll
}

struct CellCtx {
    bg: Color,
}

impl CellCtx {
    fn new(sel: bool) -> Self {
        Self {
            bg: if sel { SEL_BG } else { Color::Reset },
        }
    }

    fn cell(&self, s: String, wd: usize, col: Color) -> Span<'static> {
        Span::styled(pad_left(&s, wd), Style::default().fg(col).bg(self.bg))
    }

    fn cell_left(&self, s: String, wd: usize, col: Color) -> Span<'static> {
        Span::styled(
            pad_right(&truncate(&s, wd), wd),
            Style::default().fg(col).bg(self.bg),
        )
    }

    fn sep(&self) -> Span<'static> {
        Span::styled(" ", Style::default().bg(self.bg))
    }
}

fn bt_row_spans(c: &BtRowCells, sel: bool, client_w: usize) -> Vec<Span<'static>> {
    let (ip, flags, protocol, down, up, cum_down, cum_up, client, seeder, relevance) = c;
    let cx = CellCtx::new(sel);
    let dl_on = *down > 0.0;
    let up_on = *up > 0.0;
    vec![
        Span::styled(
            ip.clone(),
            Style::default()
                .fg(if sel {
                    Color::White
                } else if *seeder {
                    PINK
                } else {
                    FG
                })
                .bg(cx.bg),
        ),
        cx.sep(),
        cx.cell_left(flags.clone(), BT_COLW[1], DIM),
        cx.sep(),
        speed_cell(&cx, dl_on, *down, BT_COLW[2], LIGHT_BLUE),
        cx.sep(),
        speed_cell(&cx, up_on, *up, BT_COLW[3], MAGENTA),
        cx.sep(),
        cx.cell(fmt_size(*cum_down), BT_COLW[4], FG),
        cx.sep(),
        cx.cell(fmt_size(*cum_up), BT_COLW[5], FG),
        cx.sep(),
        cx.cell_left(client.clone(), client_w, DIM),
        cx.sep(),
        cx.cell(format!("{:.1}%", relevance * 100.0), BT_COLW[7], FG),
        cx.sep(),
        cx.cell_left(protocol.clone(), BT_COLW[8], DIM),
    ]
}

fn http_row_spans(c: &(usize, f64, u64, bool, String), sel: bool) -> Vec<Span<'static>> {
    let (cid, speed, cum, transferring, info) = c;
    let cx = CellCtx::new(sel);
    vec![
        cx.cell(
            format!("{cid}"),
            HTTP_COLW[0],
            if sel { Color::White } else { FG },
        ),
        cx.sep(),
        speed_cell(&cx, *transferring, *speed, HTTP_COLW[1], LIGHT_BLUE),
        cx.sep(),
        cx.cell(fmt_size(*cum), HTTP_COLW[2], FG),
        cx.sep(),
        cx.cell_left(info.clone(), HTTP_COLW[3], FG),
    ]
}

#[cfg(test)]
mod tests {

    use ratatui::backend::TestBackend;
    use ratatui::layout::Rect;
    use ratatui::Terminal;

    use super::super::testfx;
    use super::{
        BORDER, BT_CLIENT_SHRINK_BASE, BT_COLW, BT_CONTENT_W, FOCUS_BORDER, HTTP_COLW,
        HTTP_CONTENT_W, SEL_BG,
    };
    use crate::app::{App, BtConnRow, Panel};
    use crate::model::{Connection, Protocol, Task, TaskState};

    fn conns_render(app: &mut App, w: u16, h: u16) -> Terminal<TestBackend> {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        term.draw(|f| {
            super::draw_conns(
                f,
                app,
                Rect {
                    x: 0,
                    y: 0,
                    width: w,
                    height: h,
                },
            )
        })
        .unwrap();
        term
    }

    fn task_with_conns(protocol: Protocol) -> Task {
        let mut t = crate::model::sample_task();
        t.protocol = protocol;
        t.state = TaskState::Downloading;
        t.probed = true;
        t.total = 5_000_000;
        t.connections = (1..=3)
            .map(|i| Connection {
                id: i,
                start: (i as u64 - 1) * 1_000_000,
                end: i as u64 * 1_000_000,
                done: 100,
            })
            .collect();
        t
    }

    #[tokio::test]
    async fn hint_line_retired_entirely() {
        let mut app = testfx::make_app_in("ezr-conns", "hint-retired");
        app.tasks.push(task_with_conns(Protocol::Http));
        app.selected = 0;
        let text = conns_render(&mut app, 60, 14).backend().to_string();
        assert!(!text.contains("Ctrl+↑↓"), "HTTP 提示行退役: {text}");
        assert!(!text.contains("Ctrl+B"), "Ctrl+B 提示退役: {text}");
        assert!(!text.contains("（仅 BT）"), "「（仅 BT）」标注退役: {text}");
        let mut app2 = testfx::make_app_in("ezr-conns", "hint-retired-bt");
        app2.tasks.push(task_with_conns(Protocol::Bt));
        app2.selected = 0;
        let text2 = conns_render(&mut app2, 60, 14).backend().to_string();
        assert!(!text2.contains("Ctrl+"), "BT 提示行退役: {text2}");
    }

    #[tokio::test]
    async fn selected_row_highlight_only_when_focused() {
        let mut app = testfx::make_app_in("ezr-conns", "selvis");
        app.tasks.push(task_with_conns(Protocol::Http));
        app.selected = 0;
        app.conns_sel = 1;
        app.focus = Panel::Conns;
        let term = conns_render(&mut app, 60, 14);
        let buf = term.backend().buffer();
        let sel_cell = buf.cell((3, 3)).unwrap();
        assert_eq!(sel_cell.bg, SEL_BG, "聚焦时选中行深青背景");
        app.focus = Panel::List;
        let term = conns_render(&mut app, 60, 14);
        let buf = term.backend().buffer();
        let cell = buf.cell((3, 3)).unwrap();
        assert_ne!(cell.bg, SEL_BG, "非聚焦时选中行不高亮");
    }

    #[tokio::test]
    async fn scrollbar_thumb_color_follows_focus() {
        let mut app = testfx::make_app_in("ezr-conns", "sbar");
        let mut t = task_with_conns(Protocol::Http);
        t.connections = (1..=12)
            .map(|i| Connection {
                id: i,
                start: (i as u64 - 1) * 1000,
                end: i as u64 * 1000,
                done: 100,
            })
            .collect();
        app.tasks.push(t);
        app.selected = 0;
        app.focus = Panel::Conns;
        let term = conns_render(&mut app, 40, 7);
        let buf = term.backend().buffer();
        let col = 40 - 1;
        let green_thumb = (1..6).any(|y| {
            buf.cell((col, y))
                .map(|c| c.symbol() == "║" && c.fg == FOCUS_BORDER)
                .unwrap_or(false)
        });
        assert!(green_thumb, "聚焦时滑块 ║ 聚焦绿");
        app.focus = Panel::List;
        let term = conns_render(&mut app, 40, 7);
        let buf = term.backend().buffer();
        let dim_thumb = (1..6).any(|y| {
            buf.cell((col, y))
                .map(|c| c.symbol() == "║" && c.fg == BORDER)
                .unwrap_or(false)
        });
        assert!(dim_thumb, "未聚焦时滑块暗色");
        let has_arrow = (1..6).any(|y| {
            buf.cell((col, y))
                .map(|c| c.symbol() == "↑" || c.symbol() == "↓")
                .unwrap_or(false)
        });
        assert!(has_arrow, "上下箭头紧贴角（垂直不留白）");
        let mut app2 = testfx::make_app_in("ezr-conns", "nosbar");
        app2.tasks.push(task_with_conns(Protocol::Http));
        app2.selected = 0;
        let term = conns_render(&mut app2, 40, 12);
        let buf = term.backend().buffer();
        let no_thumb =
            (1..11).all(|y| buf.cell((39, y)).map(|c| c.symbol() != "║").unwrap_or(true));
        assert!(no_thumb, "不超一屏无滚动条");
    }

    #[test]
    fn content_w_matches_colw() {
        assert_eq!(
            BT_CONTENT_W,
            BT_COLW.iter().sum::<usize>() + BT_COLW.len() - 1
        );
        assert_eq!(
            HTTP_CONTENT_W,
            HTTP_COLW.iter().sum::<usize>() + HTTP_COLW.len() - 1
        );
    }

    #[test]
    fn active_title_padded_both_sides() {
        assert_eq!(super::active_title(0, 4), " 0/4 项 ");
        assert_eq!(super::active_title(7, 64), " 7/64 项 ");
    }

    #[tokio::test]
    async fn header_columns_present() {
        let mut app = testfx::make_app_in("ezr-conns", "head");
        app.tasks.push(task_with_conns(Protocol::Http));
        app.selected = 0;
        let text = conns_render(&mut app, 60, 14).backend().to_string();
        assert!(text.contains("序号"), "表头 序号: {text}");
        assert!(
            text.contains("下载速度") && text.contains("累计下载"),
            "数据列: {text}"
        );
        assert!(text.contains("3/4 项"), "活跃口径徽标: {text}");
    }

    #[tokio::test]
    async fn bt_eight_columns_render_engine_rows() {
        fn bt_row(addr: &str, down: f64, cum: u64, flags: &str) -> BtConnRow {
            BtConnRow {
                id: 0,
                addr: addr.to_string(),
                protocol: "TCP".into(),
                down_speed: down,
                cum_down: cum,
                up_speed: 0.0,
                cum_up: 0,
                client: "QB".to_string(),
                seeder: false,
                flags: flags.to_string(),
                relevance: 0.0,
            }
        }
        let mut app = testfx::make_app_in("ezr-conns", "bt8");
        let mut t = task_with_conns(Protocol::Bt);
        t.connections.clear();
        app.tasks.push(t);
        app.selected = 0;
        app.bt_conns.insert(
            1,
            vec![
                bt_row("1.2.3.4:51400", 0.0, 0, "DU"),
                bt_row("5.6.7.8:51401", 1024.0, 4096, "-"),
            ],
        );
        let text = conns_render(&mut app, 78, 14).backend().to_string();
        assert!(text.contains("地址"), "表头 地址: {text}");
        assert!(text.contains("标志"), "表头 标志（FR-02-33 八列）: {text}");
        assert!(
            text.contains("下载速度") && text.contains("累计下载"),
            "表头列: {text}"
        );
        assert!(
            text.contains("上传速度") && text.contains("累计上传"),
            "表头列: {text}"
        );
        assert!(
            text.contains("1.*.4/51400        DU"),
            "标志数据左对齐（连写 DU + 右填充至数据宽 4 + 分隔空白，视觉列宽 5）: {text}"
        );
        assert!(
            text.contains("1.*.4/51400") && text.contains("5.*.8/51401"),
            "IPv4 遮掩/端口（斜杠）: {text}"
        );
        assert!(
            !text.contains("1.*.4:51400"),
            "旧冒号分隔地址形态退役: {text}"
        );
        assert!(!text.contains("1.2.3.4"), "完整 IP 不得出现: {text}");
        assert!(text.contains("2/4 项"), "徽标 x = bt_conns 行数: {text}");
        app.conns_hscroll = app.conns_max_hscroll;
        let text2 = conns_render(&mut app, 78, 14).backend().to_string();
        assert!(text2.contains("TCP"), "协议列恒 TCP: {text2}");
        assert!(text2.contains("4 KB"), "累计下载: {text2}");
    }

    #[tokio::test]
    async fn bt_seeder_ip_renders_pink() {
        fn bt_row(id: usize, addr: &str, seeder: bool) -> BtConnRow {
            BtConnRow {
                id,
                addr: addr.to_string(),
                protocol: "TCP".into(),
                down_speed: 0.0,
                cum_down: 0,
                up_speed: 0.0,
                cum_up: 0,
                client: "QB".to_string(),
                seeder,
                flags: "-".to_string(),
                relevance: 0.0,
            }
        }
        let mut app = testfx::make_app_in("ezr-conns", "btseed");
        let mut t = task_with_conns(Protocol::Bt);
        t.connections.clear();
        app.tasks.push(t);
        app.selected = 0;
        app.bt_conns.insert(
            1,
            vec![
                bt_row(0, "1.2.3.4:51400", true),
                bt_row(1, "5.6.7.8:51401", false),
            ],
        );
        let term = conns_render(&mut app, 60, 14);
        let buf = term.backend().buffer();
        let fg_of = |col: u16, row: u16| buf[(col, row)].fg;
        assert_eq!(
            fg_of(3, 2),
            super::super::PINK,
            "seeder IP 用粉色（首数据行 y=2, IP 列 x=3）"
        );
        assert_eq!(fg_of(3, 3), super::super::FG, "非 seeder IP 保持常规前景色");
    }

    #[test]
    fn mask_ip_demo_rules() {
        assert_eq!(super::mask_ip("1.2.3.4"), "1.*.4", "IPv4 首尾组");
        assert_eq!(super::mask_ip("2001:db8::1"), "2001:*:1", "IPv6 首尾组");
        assert_eq!(super::mask_ip("[2001:db8::1]"), "2001:*:1", "IPv6 括号剥离");
        assert_eq!(super::mask_ip("9.9.9.9"), "9.*.9", "单字符组不膨胀");
    }

    #[test]
    fn ip_display_masks_and_caps_width() {
        assert_eq!(super::ip_display("1.2.3.4:51400"), "1.*.4/51400       ");
        assert_eq!(
            super::ip_display("[2001:db8::1]:51400"),
            "2001:*:1/51400    "
        );
        assert_eq!(super::ip_display("2001:db8::1:51400"), "2001:*:1/51400    ");
        assert_eq!(
            super::ip_display("255.255.255.255:65535"),
            "255.*.255/65535   ",
            "IPv4 极值 15 列，右填充至 18"
        );
        assert_eq!(super::ip_display("noport"), "noport            ");
        assert_eq!(
            super::ip_display("ffff::ffff:65535"),
            "ffff:*:ffff/65535 ",
            "IPv6 极值 17 列 = 列宽 18 − 1 空白"
        );
    }

    #[test]
    fn bt_column_widths_match_spec() {
        assert_eq!(BT_COLW[0], 18, "地址列宽 18（ffff:*:ffff/65535 + 1 空白）");
        assert_eq!(
            BT_COLW[1], 4,
            "标志数据宽 4 + 分隔空白 1 = 视觉列宽 5（D69④ 极值 DUOI 4 枚连写 + 1 空白）"
        );
        assert_eq!(
            BT_COLW[2], 12,
            "下载速度列宽 12（1023.9 MiB/s 极值，bug25）"
        );
        assert_eq!(BT_COLW[3], 12, "上传速度列宽 12（bug25）");
        assert_eq!(BT_COLW[4], 10, "累计下载列宽 10（bug25）");
        assert_eq!(BT_COLW[5], 10, "累计上传列宽 10（bug25）");
        assert_eq!(BT_COLW[6], 34, "客户端列宽 34（v1.36 不变）");
        assert_eq!(
            BT_COLW[7], 7,
            "相关度列宽 7（v1.17：\"100.0%\" 6 显示列 + 1 右对齐余量，FR-02-36）"
        );
        assert_eq!(BT_COLW[8], 8, "协议列宽 8（v1.43：容纳 WebRTC 6 显示列）");
        assert_eq!(
            BT_CONTENT_W, 123,
            "BT 内容宽 = 九列数据 115 + 8 分隔（v1.17：115→123）"
        );
        assert_eq!(
            BT_CLIENT_SHRINK_BASE, 89,
            "客户端收缩基线 89（v1.17：随相关度列 81→89）"
        );
    }

    fn bt_row_proto(client: &str) -> BtConnRow {
        BtConnRow {
            id: 0,
            addr: "1.2.3.4:51400".to_string(),
            protocol: "TCP".to_string(),
            down_speed: 1024.0,
            cum_down: 0,
            up_speed: 0.0,
            cum_up: 0,
            client: client.to_string(),
            seeder: false,
            flags: "-".to_string(),
            relevance: 0.0,
        }
    }

    #[tokio::test]
    async fn bt_protocol_header_complete_at_viewport_115() {
        let mut app = testfx::make_app_in("ezr-conns", "proto115");
        let mut t = task_with_conns(Protocol::Bt);
        t.connections.clear();
        app.tasks.push(t);
        app.selected = 0;
        app.bt_conns
            .insert(1, vec![bt_row_proto("qBittorrent/2.5.0.0")]);
        let text = conns_render(&mut app, 121, 10).backend().to_string();
        let head = text
            .lines()
            .find(|l| l.contains("客户端"))
            .unwrap_or_else(|| panic!("BT 表头行缺失: {text}"));
        assert!(
            head.contains("协议") && head.contains("相关度"),
            "视口 115 默认视图：客户端收缩后整表可见，相关度/协议表头完整（v1.17 基线 89 平移）: {head:?}"
        );
    }

    #[tokio::test]
    async fn bt_protocol_header_snaps_to_complete_at_right_end() {
        for hs in [64usize, 66, 68, 70] {
            let mut app = testfx::make_app_in("ezr-conns", "snap");
            let mut t = task_with_conns(Protocol::Bt);
            t.connections.clear();
            app.tasks.push(t);
            app.selected = 0;
            app.bt_conns
                .insert(1, vec![bt_row_proto("qBittorrent/2.5.0.0")]);
            app.conns_hscroll = hs;
            let text = conns_render(&mut app, 50, 10).backend().to_string();
            let head = text
                .lines()
                .find(|l| l.contains("客户端") || l.contains("协议"))
                .unwrap_or_else(|| panic!("hs={hs} BT 表头行缺失: {text}"));
            assert!(
                head.contains("协议"),
                "hscroll={hs} 吸附后协议表头完整（D63④右端吸附，v1.17 内容宽 115 平移）: {head:?}"
            );
        }
    }

    #[tokio::test]
    async fn bt_client_column_fixed_34_when_viewport_fits() {
        let mut app = testfx::make_app_in("ezr-conns", "fit123");
        let mut t = task_with_conns(Protocol::Bt);
        t.connections.clear();
        app.tasks.push(t);
        app.selected = 0;
        app.bt_conns
            .insert(1, vec![bt_row_proto("qBittorrent/2.5.0.0")]);
        let text = conns_render(&mut app, 129, 10).backend().to_string();
        let data = text
            .lines()
            .find(|l| l.contains("qBittorrent"))
            .unwrap_or_else(|| panic!("明细行缺失: {text}"));
        // 客户端 34 列钦定形态（19+15 填充）+ 分隔 1 + 相关度右对齐至 7
        // （3 前导空格 + "0.0%"）+ 分隔 1 + 协议 → 实测 19 空格 + "0.0% TCP"。
        let expect = format!("qBittorrent/2.5.0.0{}0.0% TCP", " ".repeat(19));
        assert!(
            data.contains(&expect),
            "视口 ≥ 123 维持 34 列钦定形态 + 相关度列（v1.17 内容宽 123 平移）: {data:?}"
        );
    }

    #[tokio::test]
    async fn bt_table_complete_at_viewport_115() {
        let mut app = testfx::make_app_in("ezr-conns", "vw115");
        let mut t = task_with_conns(Protocol::Bt);
        t.connections.clear();
        app.tasks.push(t);
        app.selected = 0;
        app.bt_conns
            .insert(1, vec![bt_row_proto("ArcticTorrent/100.100.100")]);
        let text = conns_render(&mut app, 121, 10).backend().to_string();
        let head = text
            .lines()
            .find(|l| l.contains("标志"))
            .unwrap_or_else(|| panic!("BT 表头行缺失: {text}"));
        assert!(
            head.contains("协议") && head.contains("相关度"),
            "视口 115 整表含标志列无横向滚动完整可见（v1.17 基线 89 平移）: {head:?}"
        );
    }

    #[tokio::test]
    async fn bt_client_floor_26_extreme_sample_complete_at_viewport_80() {
        let mut app = testfx::make_app_in("ezr-conns", "floor26");
        let mut t = task_with_conns(Protocol::Bt);
        t.connections.clear();
        app.tasks.push(t);
        app.selected = 0;
        app.bt_conns
            .insert(1, vec![bt_row_proto("ArcticTorrent/100.100.100")]);
        let text = conns_render(&mut app, 86, 10).backend().to_string();
        assert!(
            !text.contains('…'),
            "视口 80（< 107）下限 26 后客户端单元格无省略号（v1.43 基线平移）: {text}"
        );
        let head = text
            .lines()
            .find(|l| l.contains("客户端"))
            .unwrap_or_else(|| panic!("表头行缺失: {text}"));
        for h in [
            "地址",
            "下载速度",
            "上传速度",
            "累计下载",
            "累计上传",
            "客户端",
        ] {
            assert!(head.contains(h), "默认视图前六列表头完整: {head:?}");
        }
        app.conns_hscroll = 100;
        let text2 = conns_render(&mut app, 86, 10).backend().to_string();
        let head2 = text2
            .lines()
            .find(|l| l.contains("客户端"))
            .unwrap_or_else(|| panic!("滚右表头行缺失: {text2}"));
        assert!(
            head2.contains("协议") && text2.contains("TCP"),
            "滚到最右末列「协议」表头与数据完整（D63④ 吸附臂回归）: {head2:?}"
        );
        assert!(
            text2.contains("ArcticTorrent/100.100.100"),
            "滚到最右客户端值仍完整: {text2}"
        );
    }

    #[tokio::test]
    async fn bt_client_floor_26_applies_below_old_min_regime() {
        let mut app = testfx::make_app_in("ezr-conns", "floor26b");
        let mut t = task_with_conns(Protocol::Bt);
        t.connections.clear();
        app.tasks.push(t);
        app.selected = 0;
        app.bt_conns
            .insert(1, vec![bt_row_proto("ArcticTorrent/100.100.100")]);
        let text = conns_render(&mut app, 78, 10).backend().to_string();
        assert!(
            !text.contains('…'),
            "视口 72（旧口径 client = max(12, 72 − 60) = 12 必截断；D64 下恒 26 无省略号）: {text}"
        );
        app.conns_hscroll = 100;
        let text2 = conns_render(&mut app, 78, 10).backend().to_string();
        assert!(
            text2.contains("ArcticTorrent/100.100.100") && text2.contains("TCP"),
            "逐列横向滚动可完整查看客户端值与末列: {text2}"
        );
    }

    #[tokio::test]
    async fn bt_header_left_aligned_and_ordered() {
        fn bt_row(addr: &str, down: f64, up: f64) -> BtConnRow {
            BtConnRow {
                id: 0,
                addr: addr.to_string(),
                protocol: "TCP".into(),
                down_speed: down,
                cum_down: 0,
                up_speed: up,
                cum_up: 0,
                client: "qBittorrent/2.5.0.0".to_string(),
                flags: "-".to_string(),
                relevance: 0.0,
                seeder: false,
            }
        }
        let mut app = testfx::make_app_in("ezr-conns", "bthead");
        let mut t = task_with_conns(Protocol::Bt);
        t.connections.clear();
        app.tasks.push(t);
        app.selected = 0;
        app.bt_conns
            .insert(1, vec![bt_row("1.2.3.4:51400", 1024.0, 512.0)]);
        let text = conns_render(&mut app, 129, 14).backend().to_string();
        let head_line = text
            .lines()
            .find(|l| l.contains("下载速度") && l.contains("客户端"))
            .unwrap_or_else(|| panic!("BT 表头行缺失: {text}"));
        let up_pos = head_line.find("上传速度").unwrap();
        let cum_pos = head_line.find("累计下载").unwrap();
        let down_pos = head_line.find("下载速度").unwrap();
        assert!(
            down_pos < up_pos && up_pos < cum_pos,
            "列序：累计下载在上传速度后: {head_line}"
        );
        let addr_pos = head_line.find("地址").unwrap();
        let flag_pos = head_line.find("标志").unwrap();
        assert!(
            addr_pos < flag_pos && flag_pos < down_pos,
            "列序：标志列位于地址后第二列（FR-02-33/D69③）: {head_line}"
        );
        assert!(
            head_line[..addr_pos]
                .chars()
                .all(|c| c == '"' || c == '│' || c == ' '),
            "地址表头靠左（边框与 padding 之外无填充空白）: {head_line:?}"
        );
        assert!(
            head_line.contains("地址               标志"),
            "地址列左对齐、右侧空格填充至 18 列（4 列字宽 + 14 填充 + 1 分隔），后接标志表头: {head_line:?}"
        );
        assert!(
            head_line.contains("标志     下载速度"),
            "速度表头右对齐至 12 列（左对齐形态「标志 下载速度」退役；bug25）: {head_line:?}"
        );
        assert!(
            head_line.contains("客户端                              相关度"),
            "客户端列左对齐、右侧空格填充至 34 列（6 列字宽 + 28 填充 + 1 分隔），后接相关度表头（右对齐至 7 列 = 1 前导空格，v1.17）: {head_line:?}"
        );
        assert!(
            head_line.contains("相关度 协议"),
            "相关度表头右对齐至 7 列（3 列字宽 + 1 填充），后接协议表头（左对齐）: {head_line:?}"
        );
        let data_line = text
            .lines()
            .find(|l| l.contains("1.*.4/51400"))
            .unwrap_or_else(|| panic!("明细行缺失: {text}"));
        assert!(
            data_line.contains("1.*.4/51400        -"),
            "地址数据左对齐（右填充至 18）+ 无标志 `-` 左对齐至数据宽 4 + 分隔: {data_line:?}"
        );
        assert!(
            data_line.contains("qBittorrent/2.5.0.0                   0.0% TCP"),
            "客户端数据左对齐至 34 列 + 相关度数据右对齐至 7 列 + 协议左对齐（v1.17）: {data_line:?}"
        );
    }

    #[tokio::test]
    async fn bt_speed_cum_columns_binary_and_right_aligned() {
        fn bt_row(down: f64, up: f64, cum_down: u64, cum_up: u64) -> BtConnRow {
            BtConnRow {
                id: 0,
                addr: "1.2.3.4:51400".to_string(),
                protocol: "TCP".into(),
                down_speed: down,
                cum_down,
                up_speed: up,
                cum_up,
                client: "QB".to_string(),
                flags: "-".to_string(),
                relevance: 0.0,
                seeder: false,
            }
        }
        let mut app = testfx::make_app_in("ezr-conns", "btspeed");
        let mut t = task_with_conns(Protocol::Bt);
        t.connections.clear();
        app.tasks.push(t);
        app.selected = 0;
        app.bt_conns
            .insert(1, vec![bt_row(1024.0, 512.0, 4096, 2048)]);
        testfx::seed_bt_conn_speeds(&mut app, 1, 0, 1100.0, 512.0);
        let text = conns_render(&mut app, 129, 14).backend().to_string();
        let head = text
            .lines()
            .find(|l| l.contains("下载速度") && l.contains("客户端"))
            .unwrap_or_else(|| panic!("BT 表头行缺失: {text}"));
        assert!(
            head.contains("上传速度   累计下载"),
            "上传速度/累计下载表头右对齐（左对齐形态单空格分隔退役，bug25）: {head:?}"
        );
        assert!(
            head.contains("累计下载   累计上传"),
            "累计下载/累计上传表头右对齐（bug25）: {head:?}"
        );
        let data = text
            .lines()
            .find(|l| l.contains("1.*.4/51400"))
            .unwrap_or_else(|| panic!("明细行缺失: {text}"));
        assert!(
            data.contains("-         1 KiB/s"),
            "下载速度数据右对齐至 12 列 + 二进制单位 KiB/s（bug25）: {data:?}"
        );
        assert!(
            data.contains("1 KiB/s      512 B/s"),
            "上传速度数据右对齐至 12 列（bug25）: {data:?}"
        );
        assert!(
            data.contains("512 B/s       4 KB") && data.contains("4 KB       2 KB"),
            "累计两列数据右对齐至 10 列（尺寸口径 fmt_size 不变）: {data:?}"
        );
    }

    #[tokio::test]
    async fn bt_client_cell_left_aligned_and_truncated() {
        fn bt_row(addr: &str, client: &str) -> BtConnRow {
            BtConnRow {
                id: 0,
                addr: addr.to_string(),
                protocol: "TCP".into(),
                down_speed: 0.0,
                cum_down: 0,
                up_speed: 0.0,
                cum_up: 0,
                client: client.to_string(),
                flags: "-".to_string(),
                relevance: 0.0,
                seeder: false,
            }
        }
        let mut app = testfx::make_app_in("ezr-conns", "btclient");
        let mut t = task_with_conns(Protocol::Bt);
        t.connections.clear();
        app.tasks.push(t);
        app.selected = 0;
        app.bt_conns.insert(
            1,
            vec![
                bt_row("1.2.3.4:51400", "BitComet 1.64"),
                bt_row(
                    "5.6.7.8:51401",
                    "Propagate Data Client/35.35.35.359999999999999",
                ),
            ],
        );
        let term = conns_render(&mut app, 129, 14);
        let text = term.backend().to_string();
        let line = text
            .lines()
            .find(|l| l.contains("BitComet 1.64"))
            .unwrap_or_else(|| panic!("v 自报名明细行缺失: {text}"));
        assert!(
            line.contains("0 B BitComet 1.64"),
            "客户端数据左对齐（紧跟前列单元格，无右对齐填充空白）: {line:?}"
        );
        assert!(
            text.contains("Propagate Data Client/35.35.35.35…"),
            "超宽客户端截断（省略号收尾，v 自报名可超极值）: {text}"
        );
    }

    #[tokio::test]
    async fn http_header_left_aligned() {
        let mut app = testfx::make_app_in("ezr-conns", "httphead");
        app.tasks.push(task_with_conns(Protocol::Http));
        app.selected = 0;
        let text = conns_render(&mut app, 60, 14).backend().to_string();
        let head_line = text
            .lines()
            .find(|l| l.contains("序号") && l.contains("下载速度"))
            .unwrap_or_else(|| panic!("HTTP 表头行缺失: {text}"));
        let pos = head_line.find("序号").unwrap();
        assert!(
            head_line[..pos]
                .chars()
                .all(|c| c == '"' || c == '│' || c == ' '),
            "序号表头靠左（边框与 padding 之外无填充空白）: {head_line:?}"
        );
        assert!(
            head_line.contains("序号     下载速度"),
            "下载速度表头右对齐至 12 列（左对齐形态「序号 下载速度」退役；bug25）：序号表头维持左对齐: {head_line:?}"
        );
        assert!(
            head_line.contains("下载速度   累计下载"),
            "HTTP 累计下载表头右对齐至 10 列（bug25）: {head_line:?}"
        );
    }

    #[test]
    fn http_column_widths_and_activity_text_match_spec_v164() {
        assert_eq!(
            HTTP_COLW,
            [4, 12, 10, 18],
            "HTTP 四列数据宽（v1.64/D94：序号 4/下载速度 12/累计下载 10/信息 18）"
        );
        assert_eq!(HTTP_CONTENT_W, 47, "HTTP 内容宽 47（v1.64/D94：28 → 47）");
        assert_eq!(
            super::activity_text(&crate::engine::ConnActivity::Connecting),
            "正在连接..."
        );
        assert_eq!(
            super::activity_text(&crate::engine::ConnActivity::Receiving),
            "正在接收数据..."
        );
        assert_eq!(
            super::activity_text(&crate::engine::ConnActivity::Retrying(
                "连接超时".to_string()
            )),
            "正在重试：连接超时"
        );
    }

    #[tokio::test]
    async fn http_info_header_fourth_column_left_aligned() {
        let mut app = testfx::make_app_in("ezr-conns", "infohead");
        app.tasks.push(task_with_conns(Protocol::Http));
        app.selected = 0;
        let text = conns_render(&mut app, 60, 14).backend().to_string();
        let head_line = text
            .lines()
            .find(|l| l.contains("累计下载") && l.contains("信息"))
            .unwrap_or_else(|| panic!("HTTP 四列表头行缺失: {text}"));
        assert!(
            head_line.contains("累计下载 信息"),
            "信息表头左对齐（字符串列族同序号；累计下载右对齐至 10 后单空格分隔）: {head_line:?}"
        );
        let info_pos = head_line.find("信息").unwrap();
        assert!(
            head_line[info_pos..].starts_with("信息              "),
            "信息表头右填充至 18 列: {head_line:?}"
        );
    }

    #[tokio::test]
    async fn http_info_column_renders_three_states() {
        let mut app = testfx::make_app_in("ezr-conns", "info3");
        app.tasks.push(task_with_conns(Protocol::Http));
        app.selected = 0;
        app.conn_activity
            .insert((1, 1), crate::engine::ConnActivity::Connecting);
        app.conn_activity
            .insert((1, 2), crate::engine::ConnActivity::Receiving);
        app.conn_activity.insert(
            (1, 3),
            crate::engine::ConnActivity::Retrying("连接超时".to_string()),
        );
        let text = conns_render(&mut app, 60, 14).backend().to_string();
        assert!(text.contains("正在连接..."), "Connecting 文案: {text}");
        assert!(text.contains("正在接收数据..."), "Receiving 文案: {text}");
        assert!(
            text.contains("正在重试：连接超时"),
            "Retrying 文案（前缀 + 既有失败分类 reason）: {text}"
        );
    }

    #[tokio::test]
    async fn http_info_cell_overwide_truncated_with_ellipsis() {
        let mut app = testfx::make_app_in("ezr-conns", "infotrunc");
        app.tasks.push(task_with_conns(Protocol::Http));
        app.selected = 0;
        app.conn_activity.insert(
            (1, 1),
            crate::engine::ConnActivity::Retrying(
                "传输中断（连接被远端重置且错误链极长超出列宽）".to_string(),
            ),
        );
        let text = conns_render(&mut app, 60, 14).backend().to_string();
        assert!(text.contains('…'), "超宽信息单元格尾部 … 截断: {text}");
        assert!(text.contains("正在重试："), "重试前缀保留: {text}");
    }

    #[tokio::test]
    async fn http_hscroll_window_narrow_and_wide() {
        let mut app = testfx::make_app_in("ezr-conns", "hscroll47");
        app.tasks.push(task_with_conns(Protocol::Http));
        app.selected = 0;
        let term = conns_render(&mut app, 50, 10);
        assert_eq!(
            app.conns_max_hscroll, 4,
            "右栏数据区视口 44 < 内容宽 47 → 上限 = 47−44+1（v1.34⑤ 平移）"
        );
        assert!(
            app.conns_h_scrollbar.is_some(),
            "视口 44 < 47 出现水平滚动条（v1.64/D94）"
        );
        drop(term);
        let term2 = conns_render(&mut app, 55, 10);
        assert!(
            app.conns_h_scrollbar.is_none(),
            "视口 ≥ 51 整表无横向滚动完整可见"
        );
        drop(term2);
    }

    #[tokio::test]
    async fn http_info_text_left_aligned() {
        let mut app = testfx::make_app_in("ezr-conns", "infofg");
        app.tasks.push(task_with_conns(Protocol::Http));
        app.selected = 0;
        app.conn_activity
            .insert((1, 1), crate::engine::ConnActivity::Receiving);
        let text = conns_render(&mut app, 60, 14).backend().to_string();
        let line = text
            .lines()
            .find(|l| l.contains("正在接收数据"))
            .unwrap_or_else(|| panic!("信息数据行缺失: {text}"));
        assert!(
            line.contains("0 B 正在接收数据..."),
            "信息数据左对齐（累计下载右对齐至 10 后单空格分隔，紧跟数据）: {line:?}"
        );
    }
}
