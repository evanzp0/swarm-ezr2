use std::time::Instant;

use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph};
use ratatui::Frame;

use super::btn::{clip_wide_at_edges, dialog_rect, draw_close_btn};
use super::scrollable_panel::{ScrollablePanel, ScrollbarMode};
use super::text::{break_links, link_break_spans, pad_left, truncate, w};
use super::{panel_block, BORDER, EMPTY, FG, FOCUS_BORDER, GREEN, LIGHT_BLUE, RED, YELLOW};
use crate::app::{App, SbKey};
use crate::model::TaskState;
use crate::scrollbar::{DIM, DIM2};

const TRACKERS_W: u16 = 94;
const TRACKERS_H: u16 = 22;

const TRACKERS_COL_URL: usize = 4;
const TRACKERS_URL_WRAP: usize = 44;
const TRACKERS_COL_STATUS: usize = 49;
const TRACKERS_COL_PEERS: usize = 62;
const TRACKERS_COL_SEEDS: usize = 69;
const TRACKERS_COL_MSG: usize = 76;

fn wrap_by_width(s: &str, max: usize) -> Vec<String> {
    if max == 0 {
        return vec![s.to_string()];
    }
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut acc = 0;
    for ch in s.chars() {
        let cw = w(&ch.to_string());
        if acc + cw > max && !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
            acc = 0;
        }
        cur.push(ch);
        acc += cw;
    }
    out.push(cur);
    out
}

fn push_col(buf: &mut Vec<Span<'static>>, cur: &mut usize, off: usize, s: String, st: Style) {
    if off > *cur {
        buf.push(Span::raw(" ".repeat(off - *cur)));
    }
    let cw = w(&s);
    if !s.is_empty() {
        buf.push(Span::styled(s, st));
    }
    *cur = if cw > 0 { off + cw } else { off };
}

fn push_col_spans(
    buf: &mut Vec<Span<'static>>,
    cur: &mut usize,
    off: usize,
    spans: Vec<Span<'static>>,
    text_w: usize,
) {
    if off > *cur {
        buf.push(Span::raw(" ".repeat(off - *cur)));
    }
    if !spans.is_empty() {
        buf.extend(spans);
    }
    *cur = if text_w > 0 { off + text_w } else { off };
}

fn meta_rect(app: &mut App, area: Rect) -> Rect {
    const META_W: u16 = 69;
    const META_H: u16 = 9;
    match app.meta_pos {
        Some((px, py)) => {
            let dw = META_W.min(area.width);
            let dh = META_H.min(area.height);
            Rect {
                x: px.min(area.width.saturating_sub(dw)),
                y: py.min(area.height.saturating_sub(dh)),
                width: dw,
                height: dh,
            }
        }
        None => {
            let r = dialog_rect(area, META_W, META_H);
            app.meta_pos = Some((r.x, r.y));
            r
        }
    }
}

fn magnet_seed_rows(magnet: &str, content_w: usize) -> Vec<String> {
    const META_SEED_ROWS: usize = 2;
    let mut seed_rows = wrap_by_width(magnet, content_w.max(1));
    if seed_rows.len() > META_SEED_ROWS {
        seed_rows.truncate(META_SEED_ROWS);
        let last = &mut seed_rows[META_SEED_ROWS - 1];
        *last = truncate(last, content_w.max(1));
    }
    seed_rows.resize(META_SEED_ROWS, String::new());
    seed_rows
}

fn meta_status_line(conns: usize, pieces: usize, n_pieces: usize) -> String {
    if conns == 0 {
        "正在发现并连接 peer…".to_string()
    } else {
        format!("连接 peer {conns} 个 · 元数据 {pieces}/{n_pieces} 分片")
    }
}

fn meta_progress_filled(bar_w: usize, pieces: usize, n_pieces: usize) -> usize {
    if n_pieces > 0 {
        bar_w
            .saturating_mul(pieces.min(n_pieces))
            .checked_div(n_pieces)
            .unwrap_or(0)
    } else {
        0
    }
}

pub(super) fn draw_magnet_meta(f: &mut Frame, app: &mut App, area: Rect) {
    let magnet = app.meta_magnet.clone();
    let conns = app.meta_conns;
    let pieces = app.meta_pieces;
    let total = app.meta_total;

    let rect = meta_rect(app, area);
    f.render_widget(Clear, rect);
    clip_wide_at_edges(f, rect);
    let block = panel_block(" 获取元数据 ", true);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    app.meta_area = Some(rect);
    app.popup_close_rect = draw_close_btn(f, app, rect, w(" 获取元数据 "));
    app.meta_btn_rect = None;
    if inner.width < 24 || inner.height < 7 {
        return;
    }

    let content_x = inner.x + 2;
    let content_w = (inner.width as usize).saturating_sub(4);

    let seed_rows = magnet_seed_rows(&magnet, content_w);
    for (i, row) in seed_rows.iter().enumerate() {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                row.clone(),
                Style::default().fg(FG),
            ))),
            Rect {
                x: content_x,
                y: inner.y + i as u16 + 1,
                width: content_w as u16,
                height: 1,
            },
        );
    }

    let n_pieces = total.div_ceil(crate::bt::metasession::METADATA_PIECE_LEN);
    let status = meta_status_line(conns, pieces, n_pieces);
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(status, Style::default().fg(FG)))),
        Rect {
            x: content_x,
            y: inner.y + 3,
            width: content_w as u16,
            height: 1,
        },
    );

    let bar_w = content_w;
    let filled = meta_progress_filled(bar_w, pieces, n_pieces);
    let bar = Line::from(vec![
        Span::styled("█".repeat(filled), Style::default().fg(LIGHT_BLUE)),
        Span::styled("░".repeat(bar_w - filled), Style::default().fg(EMPTY)),
    ]);
    f.render_widget(
        Paragraph::new(bar),
        Rect {
            x: content_x,
            y: inner.y + 4,
            width: content_w as u16,
            height: 1,
        },
    );

    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "关闭窗口将终止本次任务创建",
            Style::default().fg(DIM),
        ))),
        Rect {
            x: content_x,
            y: inner.y + 5,
            width: content_w as u16,
            height: 1,
        },
    );

    let label = "[ 取消 ]";
    let bw = w(label) + 2;
    let bx = inner.x as usize + ((inner.width as usize).saturating_sub(bw)) / 2;
    let btn_rect = Rect {
        x: bx as u16,
        y: inner.y + 6,
        width: bw as u16,
        height: 1,
    };
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw(" "),
            Span::styled(label, Style::default().fg(FG)),
            Span::raw(" "),
        ])),
        btn_rect,
    );
    app.meta_btn_rect = Some(btn_rect);
}

fn discovery_counts(app: &App, task_id: u32, flag: char) -> (usize, usize) {
    let mut leech = 0usize;
    let mut seed = 0usize;
    if let Some(rows) = app.bt_conns.get(&task_id) {
        for r in rows {
            if r.flags.contains(flag) {
                if r.seeder {
                    seed += 1;
                } else {
                    leech += 1;
                }
            }
        }
    }
    (leech, seed)
}

pub(super) fn draw_trackers(f: &mut Frame, app: &mut App, area: Rect) {
    let (name, state, id, trackers) = {
        let snap = app.sel_task().map(|t| {
            (
                t.name.clone(),
                t.state,
                t.id,
                t.bt.as_ref()
                    .map(|b| b.trackers.clone())
                    .unwrap_or_default(),
            )
        });
        let Some(snap) = snap else {
            app.close_trackers_popup();
            return;
        };
        snap
    };
    let running = matches!(
        state,
        TaskState::Downloading
            | TaskState::Seeding
            | TaskState::Verifying
            | TaskState::PostProcessing
    );

    let rect = match app.trackers_pos {
        Some((px, py)) => {
            let dw = TRACKERS_W.min(area.width);
            let dh = TRACKERS_H.min(area.height);
            Rect {
                x: px.min(area.width.saturating_sub(dw)),
                y: py.min(area.height.saturating_sub(dh)),
                width: dw,
                height: dh,
            }
        }
        None => {
            let r = dialog_rect(area, TRACKERS_W, TRACKERS_H);
            app.trackers_pos = Some((r.x, r.y));
            r
        }
    };
    f.render_widget(Clear, rect);

    clip_wide_at_edges(f, rect);
    let block = panel_block(" Trackers ", true);
    let mut sb = ScrollablePanel::new(ScrollbarMode::Vertical);
    sb.thumb(FOCUS_BORDER)
        .pressed_v(app.sb_arrow_pressed(SbKey::Trackers));
    let inner = sb.render_block(f, rect, block);
    app.trackers_area = Some(rect);

    app.popup_close_rect = draw_close_btn(f, app, rect, w(" Trackers "));
    if inner.width < 50 || inner.height < 12 {
        return;
    }

    let content_x = inner.x + 2;
    let content_w = (inner.width as usize).saturating_sub(4);
    let vis = (inner.height as usize).saturating_sub(3);

    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("任务 ", Style::default().fg(DIM)),
            Span::styled(
                truncate(&name, content_w.saturating_sub(10)),
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
        ])),
        Rect {
            x: content_x,
            y: inner.y + 1,
            width: content_w as u16,
            height: 1,
        },
    );

    f.render_widget(
        Paragraph::new(Line::from(trackers_header_spans())),
        Rect {
            x: content_x,
            y: inner.y + 2,
            width: content_w as u16,
            height: 1,
        },
    );

    let msg_budget = content_w.saturating_sub(TRACKERS_COL_MSG);
    let now = Instant::now();
    let mut flat: Vec<Vec<Span<'static>>> = Vec::new();
    push_sticky_rows(&mut flat, app, id, msg_budget);
    if !trackers.is_empty() {
        flat.push(vec![Span::styled(
            "─".repeat(content_w),
            Style::default().fg(BORDER),
        )]);
    }
    push_tracker_rows(
        &mut flat, app, id, &trackers, running, now, msg_budget, content_w,
    );

    let total = flat.len();
    app.trackers_scroll = app.trackers_scroll.min(total.saturating_sub(vis));
    let start = app.trackers_scroll;
    let end = (start + vis).min(total);
    let lines: Vec<Line> = flat[start..end]
        .iter()
        .map(|sp| Line::from(sp.clone()))
        .collect();
    f.render_widget(
        Paragraph::new(lines),
        Rect {
            x: content_x,
            y: inner.y + 3,
            width: content_w as u16,
            height: vis as u16,
        },
    );

    sb.vertical(total, vis, start);
    app.trackers_sb = sb.render_bars(f, rect).vertical;
    app.trackers_max_scroll = total.saturating_sub(vis);
}

fn trackers_header_spans() -> Vec<Span<'static>> {
    let mut header: Vec<Span<'static>> = Vec::new();
    let mut cur = 0usize;
    let hs = Style::default().fg(DIM2);
    push_col(&mut header, &mut cur, 0, "#".to_string(), hs);
    push_col(
        &mut header,
        &mut cur,
        TRACKERS_COL_URL,
        "URL".to_string(),
        hs,
    );
    push_col(
        &mut header,
        &mut cur,
        TRACKERS_COL_STATUS,
        "状态".to_string(),
        hs,
    );
    push_col(
        &mut header,
        &mut cur,
        TRACKERS_COL_PEERS,
        "Peers".to_string(),
        hs,
    );
    push_col(
        &mut header,
        &mut cur,
        TRACKERS_COL_SEEDS,
        "Seeds".to_string(),
        hs,
    );
    push_col(
        &mut header,
        &mut cur,
        TRACKERS_COL_MSG,
        "消息".to_string(),
        hs,
    );
    header
}

fn sticky_row_fields(
    enabled: bool,
    private: bool,
    leech: usize,
    seeds: usize,
) -> (String, Color, String, String, String, Color) {
    if private {
        (
            "不适用".to_string(),
            DIM2,
            "0".to_string(),
            "0".to_string(),
            "私有种子".to_string(),
            DIM,
        )
    } else if enabled {
        (
            "工作中".to_string(),
            GREEN,
            leech.to_string(),
            seeds.to_string(),
            String::new(),
            DIM2,
        )
    } else {
        (
            "停用".to_string(),
            DIM2,
            "0".to_string(),
            "0".to_string(),
            String::new(),
            DIM2,
        )
    }
}

fn sticky_peer_color(private: bool, enabled: bool) -> Color {
    if private || !enabled {
        DIM2
    } else {
        FG
    }
}

fn push_sticky_rows(flat: &mut Vec<Vec<Span<'static>>>, app: &App, id: u32, msg_budget: usize) {
    let task_private = {
        app.sel_task()
            .map(|t| t.bt.as_ref().map(|b| b.private).unwrap_or(false))
            .unwrap_or(false)
    };
    let (dht_count_leech, dht_count_seed) = discovery_counts(app, id, 'H');
    let (pex_count_leech, pex_count_seed) = discovery_counts(app, id, 'X');
    let (lsd_count_leech, lsd_count_seed) = discovery_counts(app, id, 'L');
    let sticky_rows: Vec<(&str, bool, usize, usize, bool)> = vec![
        (
            "** [DHT] **",
            app.cfg.bt_use_dht,
            dht_count_leech,
            dht_count_seed,
            task_private,
        ),
        (
            "** [PeX] **",
            app.cfg.bt_use_pex,
            pex_count_leech,
            pex_count_seed,
            task_private,
        ),
        (
            "** [LSD] **",
            app.cfg.bt_use_lsd,
            lsd_count_leech,
            lsd_count_seed,
            task_private,
        ),
    ];
    for (label, enabled, leech, seeds, private) in sticky_rows {
        let mut row: Vec<Span<'static>> = Vec::new();
        let mut cur = 0usize;
        let (status, status_color, peers_s, seeds_s, msg, msg_color) =
            sticky_row_fields(enabled, private, leech, seeds);
        let dim_st = Style::default().fg(DIM);
        push_col_spans(
            &mut row,
            &mut cur,
            TRACKERS_COL_URL,
            vec![Span::styled(label.to_string(), dim_st)],
            w(label),
        );
        push_col(
            &mut row,
            &mut cur,
            TRACKERS_COL_STATUS,
            status.clone(),
            Style::default().fg(status_color),
        );
        push_col(
            &mut row,
            &mut cur,
            TRACKERS_COL_PEERS,
            pad_left(&peers_s, 4),
            Style::default().fg(sticky_peer_color(private, enabled)),
        );
        push_col(
            &mut row,
            &mut cur,
            TRACKERS_COL_SEEDS,
            pad_left(&seeds_s, 4),
            Style::default().fg(sticky_peer_color(private, enabled)),
        );
        if msg_budget > 0 {
            push_col(
                &mut row,
                &mut cur,
                TRACKERS_COL_MSG,
                truncate(&msg, msg_budget),
                Style::default().fg(msg_color),
            );
        }
        flat.push(row);
    }
}

fn tracker_status_view(
    app: &App,
    id: u32,
    url: &str,
    running: bool,
    now: Instant,
) -> (String, Color, String, String, String, Color) {
    if !running {
        return (
            "待 announce".to_string(),
            DIM2,
            "—".to_string(),
            "—".to_string(),
            "—".to_string(),
            DIM2,
        );
    }
    match app
        .trackers_status
        .get(&id)
        .and_then(|rows| rows.iter().find(|r| r.url == url))
        .map(|r| (r.working, r.peers, r.seeds, r.next_at))
    {
        Some((true, peers, seeds, next_at)) => {
            let remaining = next_at
                .map(|t| t.saturating_duration_since(now).as_secs())
                .unwrap_or(0);
            (
                "工作中".to_string(),
                GREEN,
                peers.map_or_else(|| "—".to_string(), |v| v.to_string()),
                seeds.map_or_else(|| "—".to_string(), |v| v.to_string()),
                format!("下轮 {remaining}s"),
                DIM,
            )
        }
        Some((false, _, _, next_at)) => {
            let remaining = next_at
                .map(|t| t.saturating_duration_since(now).as_secs())
                .unwrap_or(0);
            (
                "失败".to_string(),
                RED,
                "—".to_string(),
                "—".to_string(),
                format!("重试 {remaining}s"),
                YELLOW,
            )
        }
        None => (
            "待 announce".to_string(),
            DIM2,
            "—".to_string(),
            "—".to_string(),
            "—".to_string(),
            DIM2,
        ),
    }
}

fn tracker_line_spans(
    index: usize,
    first_line: bool,
    url_line: &str,
    status: &str,
    status_color: Color,
    peers_s: &str,
    seeds_s: &str,
    msg: &str,
    msg_color: Color,
    running: bool,
    msg_budget: usize,
) -> Vec<Span<'static>> {
    let mut row: Vec<Span<'static>> = Vec::new();
    let mut cur = 0usize;
    if first_line {
        push_col(
            &mut row,
            &mut cur,
            0,
            pad_left(&format!("{}", index + 1), 2),
            Style::default().fg(DIM2),
        );
    }
    let url_style = Style::default().fg(FG);
    push_col_spans(
        &mut row,
        &mut cur,
        TRACKERS_COL_URL,
        link_break_spans(&break_links(url_line), url_style),
        w(url_line),
    );
    if first_line {
        push_col(
            &mut row,
            &mut cur,
            TRACKERS_COL_STATUS,
            status.to_string(),
            Style::default().fg(status_color),
        );
        push_col(
            &mut row,
            &mut cur,
            TRACKERS_COL_PEERS,
            pad_left(peers_s, 4),
            Style::default().fg(if running { FG } else { DIM2 }),
        );
        push_col(
            &mut row,
            &mut cur,
            TRACKERS_COL_SEEDS,
            pad_left(seeds_s, 4),
            Style::default().fg(if running { FG } else { DIM2 }),
        );
        if msg_budget > 0 {
            push_col(
                &mut row,
                &mut cur,
                TRACKERS_COL_MSG,
                truncate(msg, msg_budget),
                Style::default().fg(msg_color),
            );
        }
    }
    row
}

fn push_tracker_rows(
    flat: &mut Vec<Vec<Span<'static>>>,
    app: &App,
    id: u32,
    trackers: &[String],
    running: bool,
    now: Instant,
    msg_budget: usize,
    content_w: usize,
) {
    for (i, tr) in trackers.iter().enumerate() {
        let url_lines = wrap_by_width(tr, TRACKERS_URL_WRAP);
        let (status, status_color, peers_s, seeds_s, msg, msg_color) =
            tracker_status_view(app, id, tr, running, now);
        for (li, ul) in url_lines.iter().enumerate() {
            flat.push(tracker_line_spans(
                i,
                li == 0,
                ul,
                &status,
                status_color,
                &peers_s,
                &seeds_s,
                &msg,
                msg_color,
                running,
                msg_budget,
            ));
            if li + 1 == url_lines.len() && i + 1 < trackers.len() {
                flat.push(vec![Span::styled(
                    "─".repeat(content_w),
                    Style::default().fg(BORDER),
                )]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    use super::*;
    use crate::model::{Protocol, Task, TaskState};

    fn bt_task_with_trackers(id: u32, trackers: &[&str]) -> Task {
        let mut t = Task::new_queued(
            id,
            format!("bt-{id}.bin"),
            Protocol::Bt,
            format!("/tmp/x{id}.torrent"),
            "/tmp".to_string(),
            2,
            5,
            None,
            crate::model::config::ProxyChoice::Direct,
            0,
        );
        t.state = TaskState::Downloading;
        t.bt = Some(crate::model::BtTaskData {
            source: format!("/tmp/x{id}.torrent"),
            trackers: trackers.iter().map(|s| s.to_string()).collect(),
            piece_length: 16 * 1024,
            files: Vec::new(),
            upload_paused: false,
            sequential: false,
            magnet: None,
            btih_hex: None,
            info_bytes_b64: None,
            private: false,
            seed_peers: Vec::new(),
        });
        t
    }

    #[tokio::test]
    async fn trackers_popup_geometry_columns_and_wrapping() {
        let mut app = crate::app::testutil::make_app_in("ezr-trkpop", "geom");
        let long_url = "http://tracker.example.net/announce?k=abcdefghijklmnopqrstuvwxyz0123456789";
        app.tasks = vec![
            bt_task_with_trackers(
                1,
                &[
                    long_url,
                    "udp://tracker.example:6969/announce",
                    "https://backup.example.org/announce",
                ],
            ),
            Task::new_queued(
                2,
                "http-task.bin".to_string(),
                Protocol::Http,
                "http://x/f.bin".to_string(),
                "/tmp".to_string(),
                2,
                5,
                None,
                crate::model::config::ProxyChoice::Direct,
                0,
            ),
        ];
        app.selected = 0;
        app.open_trackers_popup();
        assert!(app.trackers_open, "BT 任务打开弹窗");
        let mut term = Terminal::new(TestBackend::new(120, 44)).unwrap();
        term.draw(|f| crate::ui::draw(f, &mut app)).unwrap();
        let s = term.backend().to_string();
        assert!(s.contains(" Trackers "), "标题: {s}");
        assert!(
            s.contains("Peers") && s.contains("Seeds") && s.contains("消息"),
            "qBt 六列表头: {s}"
        );
        assert!(
            s.contains("工作中") || s.contains("待 announce"),
            "状态列三态渲染"
        );
        assert!(!s.contains("wss://"), "不支持协议不出现在弹窗");
        let a = app.trackers_area.expect("area 回填");
        assert_eq!(
            (a.width, a.height),
            (94, 22),
            "窗口几何 94×22（bug24 放宽）"
        );

        let buf = term.backend().buffer();
        let row = |y: u16| -> String {
            (a.x + 2..a.right() - 2)
                .map(|x| {
                    buf.cell((x, y))
                        .map(|c| c.symbol().to_string())
                        .unwrap_or_default()
                })
                .collect()
        };
        let header = row(a.y + 3);
        assert!(header.contains('#'), "表头 # 列");
        let body = row(a.y + 4);
        assert!(
            body.contains("** [DHT] **"),
            "sticky 首行 = DHT 三行组（FR-03-12①）: {body}"
        );
        let dht2 = row(a.y + 5);
        assert!(dht2.contains("** [PeX] **"), "sticky 第二行 PeX: {dht2}");
        let dht3 = row(a.y + 6);
        assert!(dht3.contains("** [LSD] **"), "sticky 第三行 LSD: {dht3}");
        let divider = row(a.y + 7);
        assert!(
            divider.matches('─').count() >= 40,
            "sticky 组后与首条真实行之间分隔线"
        );
        let body = row(a.y + 8);
        assert!(
            body.trim_end().ends_with("…") || body.contains("http"),
            "URL 折行/截断渲染: {body}"
        );

        app.selected = 1;
        app.trackers_open = false;
        app.open_trackers_popup();
        assert!(!app.trackers_open, "HTTP 任务拒绝打开");
        assert!(
            app.toast
                .as_deref()
                .is_some_and(|m| m.contains("该任务没有 trackers")),
            "HTTP 门控 toast: {:?}",
            app.toast
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn trackers_popup_real_status_and_thin_lines() {
        let mut app = crate::app::testutil::make_app_in("ezr-trkpop2", "status");
        app.tasks = vec![bt_task_with_trackers(
            7,
            &[
                "udp://a.example/announce",
                "http://b.example/announce",
                "udp://c.example/announce",
            ],
        )];
        app.selected = 0;
        app.trackers_status.insert(
            7,
            vec![
                crate::app::TrackerRow {
                    url: "udp://a.example/announce".into(),
                    working: true,
                    peers: Some(3),
                    seeds: Some(12),
                    next_at: Some(Instant::now() + Duration::from_secs(30)),
                },
                crate::app::TrackerRow {
                    url: "http://b.example/announce".into(),
                    working: false,
                    peers: None,
                    seeds: None,
                    next_at: Some(Instant::now() + Duration::from_secs(8)),
                },
            ],
        );
        app.open_trackers_popup();
        let mut term = Terminal::new(TestBackend::new(120, 44)).unwrap();
        term.draw(|f| crate::ui::draw(f, &mut app)).unwrap();
        let s = term.backend().to_string();
        assert!(s.contains("工作中"), "工作态渲染");
        assert!(
            s.contains("12") && s.contains("3"),
            "Peers/Seeds 真实计数: 片段缺失"
        );
        assert!(s.contains("下轮"), "interval 倒计时消息");
        assert!(
            s.contains("失败") && s.contains("重试"),
            "失败态 + 重试倒计时"
        );
        assert!(s.contains("待 announce"), "未回报 tracker 待态");
        let buf = term.backend().buffer();
        let a = app.trackers_area.expect("area");
        let row = |y: u16| -> String {
            (a.x + 2..a.right() - 2)
                .map(|x| {
                    buf.cell((x, y))
                        .map(|c| c.symbol().to_string())
                        .unwrap_or_default()
                })
                .collect()
        };
        let mut thin_lines = 0;
        for y in a.y + 4..a.bottom() - 1 {
            let t = row(y);
            if t.matches('─').count() >= 40 {
                thin_lines += 1;
            }
        }
        assert_eq!(
            thin_lines, 3,
            "细线 = sticky 第三行与首条真实行之间 1 条 + 相邻明细行 2 条（3 条 tracker；实测 {thin_lines}）"
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn trackers_popup_countdown_fits_multi_digit_seconds() {
        let mut app = crate::app::testutil::make_app_in("ezr-trkpop4", "status");
        app.tasks = vec![bt_task_with_trackers(
            9,
            &["udp://w.example/announce", "udp://x.example/announce"],
        )];
        app.selected = 0;
        app.trackers_status.insert(
            9,
            vec![
                crate::app::TrackerRow {
                    url: "udp://w.example/announce".into(),
                    working: true,
                    peers: Some(1),
                    seeds: Some(2),
                    next_at: Some(Instant::now() + Duration::from_secs(120)),
                },
                crate::app::TrackerRow {
                    url: "udp://x.example/announce".into(),
                    working: false,
                    peers: None,
                    seeds: None,
                    next_at: Some(Instant::now() + Duration::from_secs(3600)),
                },
            ],
        );
        app.open_trackers_popup();
        let mut term = Terminal::new(TestBackend::new(120, 44)).unwrap();
        term.draw(|f| crate::ui::draw(f, &mut app)).unwrap();
        let s = term.backend().to_string();
        let a = app.trackers_area.expect("trackers area");
        assert_eq!(a.width, 94, "窗口放宽后宽度（bug24 列宽同步）");
        // 断言抗秒级漂移（测试与渲染两次 Instant::now() 之间可能流逝 ≥1s）：
        // 取「下轮 」「重试 」后的数字段验证位数与 's' 收尾。旧宽（消息列预算
        // 8 列）下 3 位文案被截成「下轮 11…」——数字段仅 2 位且无 's' 收尾。
        let countdown = |label: &str| {
            let tail = s
                .split(label)
                .nth(1)
                .unwrap_or_else(|| panic!("{label} 倒计时缺失"));
            let digits: String = tail.chars().take_while(|c| c.is_ascii_digit()).collect();
            assert!(
                digits.len() >= 3,
                "{label} 倒计时秒数 ≥3 位完整显示（bug24），实测数字段 = {digits:?}"
            );
            assert!(
                tail[digits.len()..].starts_with('s'),
                "{label} 倒计时以 's' 收尾（截断时为 '…'），实测尾部 = {:?}",
                &tail[digits.len()..]
            );
        };
        countdown("下轮 ");
        countdown("重试 ");
        app.shutdown().await;
    }

    fn make_meta_app(tag: &str, magnet: &str, conns: usize, pieces: usize, total: usize) -> App {
        let mut app = crate::app::testutil::make_app_in("ezr-metapop", tag);
        app.meta_open = true;
        app.meta_magnet = magnet.to_string();
        app.meta_conns = conns;
        app.meta_pieces = pieces;
        app.meta_total = total;
        app
    }

    #[tokio::test]
    async fn meta_window_demo_parity_layout() {
        let long_magnet = format!(
            "magnet:?xt=urn:btih:{}&dn=long-name-example.bin&tr=udp://tracker.example.org:6969/announce",
            "92438be30c6e30ca22084f8394852bcaae05d2ae"
        );
        let mut app = make_meta_app("layout", &long_magnet, 0, 0, 0);
        let mut term = Terminal::new(TestBackend::new(110, 34)).unwrap();
        term.draw(|f| crate::ui::draw(f, &mut app)).unwrap();
        let a = app.meta_area.expect("meta area 回填");
        assert_eq!((a.width, a.height), (69, 9), "窗口 69×9（demo 同构）");
        let buf = term.backend().buffer();
        let row = |y: u16| -> String {
            (a.x..a.right())
                .map(|x| {
                    buf.cell((x, y))
                        .map(|c| c.symbol().to_string())
                        .unwrap_or_default()
                })
                .collect()
        };
        let nospace = |s: &str| s.replace(' ', "");
        assert!(
            nospace(&row(a.y)).contains("获取元数据"),
            "标题行: {}",
            row(a.y)
        );
        assert!(
            row(a.y + 1).trim_matches('│').trim().is_empty(),
            "标题下留白行（demo 钦定）: {:?}",
            row(a.y + 1)
        );
        let seed1 = row(a.y + 2);
        assert!(
            seed1.contains("magnet:?xt=urn:btih:"),
            "种子行起于 inner.y+1: {seed1}"
        );
        let seed2 = row(a.y + 3);
        assert!(
            !seed2.contains("announce") && seed2.trim_matches('│').trim().chars().count() <= 63,
            "种子行 2 行上限且第三行静默丢弃（demo 口径）: {seed2:?}"
        );
        assert!(
            nospace(&row(a.y + 4)).contains("正在发现并连接peer…"),
            "零连接状态行（demo 文案）: {:?}",
            row(a.y + 4)
        );
        let bar = row(a.y + 5);
        let bar_inner = bar.trim_matches('│');
        assert!(
            !bar_inner.contains('█') && bar_inner.contains('░'),
            "零进度全 ░: {bar_inner:?}"
        );
        assert!(
            nospace(&row(a.y + 6)).contains("关闭窗口将终止本次任务创建"),
            "提示行（demo 文案）"
        );
        let btn_row = row(a.y + 7);
        assert!(
            nospace(&btn_row).contains("[取消]"),
            "取消按钮行: {btn_row:?}"
        );
        let inner_x = a.x + 1;
        let inner_w = 67usize;
        let bw = super::super::text::w("[ 取消 ]") + 2;
        let expect_bx = inner_x + ((inner_w - bw) / 2) as u16;
        let b = app.meta_btn_rect.expect("按钮热区回填");
        assert_eq!(
            (b.x, b.y, b.width, b.height),
            (expect_bx as u16, a.y + 7, bw as u16, 1),
            "按钮居中热区（demo 几何）: {b:?}"
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn meta_window_progress_bar_colors_and_piece_ratio() {
        let mut app = make_meta_app(
            "bar",
            "magnet:?xt=urn:btih:92438be30c6e30ca22084f8394852bcaae05d2ae",
            3,
            2,
            4 * crate::bt::metasession::METADATA_PIECE_LEN,
        );
        let mut term = Terminal::new(TestBackend::new(110, 34)).unwrap();
        term.draw(|f| crate::ui::draw(f, &mut app)).unwrap();
        let a = app.meta_area.expect("meta area 回填");
        let buf = term.backend().buffer();
        let row = |y: u16| -> String {
            (a.x..a.right())
                .map(|x| {
                    buf.cell((x, y))
                        .map(|c| c.symbol().to_string())
                        .unwrap_or_default()
                })
                .collect()
        };
        let nospace = |s: &str| s.replace(' ', "");
        let status = row(a.y + 4);
        assert!(
            nospace(&status).contains("连接peer3个·元数据2/4分片"),
            "状态行分片口径（demo k/n）: {status:?}"
        );
        let content_x = a.x + 3;
        let content_w = 63usize;
        let filled = (content_w * 2 / 4) as u16;
        for x in content_x..content_x + filled {
            let cell = buf.cell((x, a.y + 5)).expect("进度条格");
            assert_eq!(cell.symbol(), "█", "前段实格");
            assert_eq!(cell.fg, LIGHT_BLUE, "实格淡蓝（demo LIGHT_BLUE）");
        }
        for x in content_x + filled..content_x + content_w as u16 {
            let cell = buf.cell((x, a.y + 5)).expect("进度条格");
            assert_eq!(cell.symbol(), "░", "后段空格");
            assert_eq!(cell.fg, EMPTY, "空格暗底（demo EMPTY）");
        }
        app.shutdown().await;
    }

    fn conn_row(id: usize, seeder: bool, flags: &str) -> crate::app::BtConnRow {
        crate::app::BtConnRow {
            id,
            addr: format!("127.0.0.1:{}", 9000 + id),
            protocol: "TCP".to_string(),
            down_speed: 0.0,
            cum_down: 0,
            up_speed: 0.0,
            cum_up: 0,
            client: "ez".to_string(),
            seeder,
            flags: flags.to_string(),
            relevance: 0.0,
        }
    }

    #[tokio::test]
    async fn discovery_counts_splits_leech_seed_by_flag() {
        let mut app = crate::app::testutil::make_app_in("ezr-trkpop", "counts");
        app.bt_conns.insert(
            7,
            vec![
                conn_row(0, false, "D"),
                conn_row(1, false, "D U"),
                conn_row(2, true, "D"),
                conn_row(3, true, "U"),
            ],
        );
        assert_eq!(
            discovery_counts(&app, 7, 'D'),
            (2, 1),
            "D 旗标按 seeder 分流"
        );
        assert_eq!(discovery_counts(&app, 7, 'U'), (1, 1), "U 旗标同样分流");
        assert_eq!(discovery_counts(&app, 7, 'X'), (0, 0), "无旗标行不计入");
        assert_eq!(
            discovery_counts(&app, 99, 'D'),
            (0, 0),
            "未知任务无连接行返回零对"
        );
        app.shutdown().await;
    }
}
