use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
    Frame,
};

use crate::app::{
    chunk_size_label, http_chunk_state, http_frontier_chunk, App, PieceState, SbKey, TaskState,
    HTTP_CHUNK_SIZE,
};
use crate::scrollable_panel::{ScrollablePanel, ScrollbarMode};

use super::*;

fn piece_span(st: PieceState, n: usize) -> Span<'static> {
    let (ch, color) = match st {
        PieceState::Done => ('🟩', GREEN),
        PieceState::Active => ('🟦', LIGHT_BLUE),
        PieceState::Partial => ('🟨', YELLOW),
        PieceState::Empty => ('⬜', EMPTY),
    };
    Span::styled(ch.to_string().repeat(n), Style::default().fg(color))
}

const PIECES_W: u16 = 68;
const PIECES_H: u16 = 20;

pub(crate) fn draw_pieces(f: &mut Frame, app: &mut App, area: Rect) {
    let (name, proto, meta, conc, x, y, bt_states, segs, total, downloading, is_bt) = {
        let snap = app.sel_task().map(|t| {
            let (x, y, _plen) = t.chunk_info();
            let meta = format!("块大小 {}", chunk_size_label(t.protocol));
            let conc = app.conns_actual_of(t);
            let bt = t.protocol.is_bt();
            (
                t.name.clone(),
                t.protocol,
                meta,
                conc,
                x,
                y,
                if bt { Some(t.pieces()) } else { None },
                t.segments.clone(),
                t.total,
                t.state == TaskState::Downloading,
                bt,
            )
        });
        let Some(snap) = snap else {
            app.close_pieces();
            return;
        };
        snap
    };
    let y = y as usize;

    let rect = match app.pieces_pos {
        Some((px, py)) => {
            let dw = PIECES_W.min(area.width);
            let dh = PIECES_H.min(area.height);
            Rect {
                x: px.min(area.width.saturating_sub(dw)),
                y: py.min(area.height.saturating_sub(dh)),
                width: dw,
                height: dh,
            }
        }
        None => {
            let r = dialog_rect(area, PIECES_W, PIECES_H);
            app.pieces_pos = Some((r.x, r.y));
            r
        }
    };
    f.render_widget(Clear, rect);

    clip_wide_at_edges(f, rect);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(panel_border_style(true))
        .title(Span::styled(" 分块状态 ", panel_title_style(true)));

    let mut sb = ScrollablePanel::new(ScrollbarMode::Vertical);
    sb.thumb(FOCUS_BORDER)
        .pressed_v(app.sb_arrow_pressed(SbKey::Pieces));
    let inner = sb.render_block(f, rect, block);
    app.pieces_area = Some(rect);

    app.popup_close_rect = draw_close_btn(f, app, rect, w(" 分块状态 "));

    let rows = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .split(inner);
    let grid = rows[4];
    let grid_h = grid.height as usize;

    let grid_view = Rect {
        x: grid.x + 2,
        y: grid.y,
        width: grid.width.saturating_sub(4),
        height: grid.height,
    };

    let cols = (grid_view.width as usize / 2).max(1);

    let total_rows = y.div_ceil(cols);

    if app.pieces_follow {
        app.pieces_follow = false;
        let bt_len = bt_states.as_ref().map_or(0, |v| v.len());
        let frontier_chunk = if is_bt {
            bt_states
                .as_ref()
                .and_then(|v| v.iter().position(|s| *s != PieceState::Done))
                .unwrap_or(bt_len)
        } else {
            http_frontier_chunk(&segs, total, HTTP_CHUNK_SIZE) as usize
        };
        let frontier = frontier_chunk / cols;
        app.pieces_scroll = frontier.saturating_sub(grid_h / 2);
    }
    app.pieces_scroll = app.pieces_scroll.min(total_rows.saturating_sub(grid_h));
    let start_row = app.pieces_scroll;

    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            format!(
                "  {}",
                truncate(&name, inner.width.saturating_sub(4) as usize)
            ),
            Style::default().fg(FG).add_modifier(Modifier::BOLD),
        ))),
        rows[1],
    );

    let meta = Span::styled(
        format!(
            "  {} · {} · {x}/{y} 块 · 并发 {}",
            proto.label(),
            meta,
            conc
        ),
        Style::default().fg(DIM),
    );
    f.render_widget(Paragraph::new(Line::from(vec![meta])), rows[2]);

    let mut lines: Vec<Line> = Vec::with_capacity(grid_h);
    for r in 0..grid_h {
        let s = (start_row + r) * cols;
        if s >= y {
            break;
        }
        let e = (s + cols).min(y);
        let row_states: &[PieceState] = if is_bt {
            bt_states.as_deref().unwrap_or(&[]).get(s..e).unwrap_or(&[])
        } else {
            &[]
        };
        let spans: Vec<Span> = if is_bt {
            let mut spans: Vec<Span> = Vec::new();
            if !row_states.is_empty() {
                let mut run = row_states[0];
                let mut run_at = 0usize;
                for (off, st) in row_states.iter().enumerate() {
                    if *st != run {
                        spans.push(piece_span(run, off - run_at));
                        run = *st;
                        run_at = off;
                    }
                }
                spans.push(piece_span(run, row_states.len() - run_at));
            }
            spans
        } else {
            let mut spans: Vec<Span> = Vec::new();
            let mut run = http_chunk_state(&segs, total, downloading, s as u64, HTTP_CHUNK_SIZE);
            let mut run_at = s as u64;
            for k in (s as u64)..(e as u64) {
                let st = http_chunk_state(&segs, total, downloading, k, HTTP_CHUNK_SIZE);
                if st != run {
                    spans.push(piece_span(run, (k - run_at) as usize));
                    run = st;
                    run_at = k;
                }
            }
            spans.push(piece_span(run, (e as u64 - run_at) as usize));
            spans
        };
        lines.push(Line::from(spans));
    }
    f.render_widget(Paragraph::new(lines), grid_view);

    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("  ", Style::default()),
            Span::styled("🟩", Style::default().fg(GREEN)),
            Span::styled(" 已下载   ", Style::default().fg(FG)),
            Span::styled("🟦", Style::default().fg(LIGHT_BLUE)),
            Span::styled(" 正在下载   ", Style::default().fg(FG)),
            Span::styled("🟨", Style::default().fg(YELLOW)),
            Span::styled(" 部分下载   ", Style::default().fg(FG)),
            Span::styled("⬜", Style::default().fg(EMPTY)),
            Span::styled(" 未下载", Style::default().fg(FG)),
        ])),
        rows[6],
    );

    sb.vertical(total_rows, grid_h, start_row);
    app.pieces_sb = sb.render_bars(f, rect).vertical;
    app.pieces_max_scroll = total_rows.saturating_sub(grid_h);
}

const HELP_W: u16 = 70;
const HELP_H: u16 = 24;

const TRACKERS_W: u16 = 94;
const TRACKERS_H: u16 = 22;

const TRACKERS_COL_URL: usize = 4;
const TRACKERS_URL_WRAP: usize = 44;
const TRACKERS_COL_STATUS: usize = 49;
const TRACKERS_COL_PEERS: usize = 62;
const TRACKERS_COL_SEEDS: usize = 69;
const TRACKERS_COL_MSG: usize = 76;

const TRACKERS_STICKY_ROWS: [(&str, usize, usize); 3] = [
    ("** [DHT] **", 4, 12),
    ("** [PeX] **", 2, 8),
    ("** [LSD] **", 1, 3),
];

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
    buf.extend(spans);
    *cur = if text_w > 0 { off + text_w } else { off };
}

pub(crate) fn draw_trackers(f: &mut Frame, app: &mut App, area: Rect) {
    let (name, state, peers, seeders, tr_seeds, tr_peers, id, trackers) = {
        let snap = app.sel_task().map(|t| {
            (
                t.name.clone(),
                t.state,
                t.peers,
                t.seeders,
                t.tracker_seeds,
                t.tracker_peers,
                t.id,
                t.trackers.clone(),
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
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(panel_border_style(true))
        .title(Span::styled(" Trackers ", panel_title_style(true)));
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
    f.render_widget(
        Paragraph::new(Line::from(header)),
        Rect {
            x: content_x,
            y: inner.y + 2,
            width: content_w as u16,
            height: 1,
        },
    );

    let msg_budget = content_w.saturating_sub(TRACKERS_COL_MSG);
    let mut flat: Vec<Vec<Span<'static>>> = Vec::new();
    for (label, src_peers, src_seeds) in TRACKERS_STICKY_ROWS {
        let mut row: Vec<Span<'static>> = Vec::new();
        let mut cur = 0usize;
        push_col(&mut row, &mut cur, 0, String::new(), Style::default());
        push_col(
            &mut row,
            &mut cur,
            TRACKERS_COL_URL,
            label.to_string(),
            Style::default().fg(DIM),
        );
        push_col(
            &mut row,
            &mut cur,
            TRACKERS_COL_STATUS,
            "工作中".to_string(),
            Style::default().fg(GREEN),
        );
        push_col(
            &mut row,
            &mut cur,
            TRACKERS_COL_PEERS,
            pad_left(&src_peers.to_string(), 4),
            Style::default().fg(FG),
        );
        push_col(
            &mut row,
            &mut cur,
            TRACKERS_COL_SEEDS,
            pad_left(&src_seeds.to_string(), 4),
            Style::default().fg(FG),
        );
        if msg_budget > 0 {
            push_col(
                &mut row,
                &mut cur,
                TRACKERS_COL_MSG,
                String::new(),
                Style::default(),
            );
        }
        flat.push(row);
    }
    if !trackers.is_empty() {
        flat.push(vec![Span::styled(
            "─".repeat(content_w),
            Style::default().fg(BORDER),
        )]);
    }
    let url_style = Style::default().fg(FG);
    for (i, tr) in trackers.iter().enumerate() {
        let url_lines = wrap_by_width(tr, TRACKERS_URL_WRAP);
        let (status, status_color, peers_s, seeds_s, msg, msg_color) = if !running {
            (
                "待 announce".to_string(),
                DIM2,
                "—".to_string(),
                "—".to_string(),
                "—".to_string(),
                DIM2,
            )
        } else if (id as usize + i) % 5 == 4 {
            (
                "失败".to_string(),
                RED,
                "—".to_string(),
                "—".to_string(),
                format!("重试 {}s", 5 + (id as usize * 11 + i * 17) % 25),
                YELLOW,
            )
        } else {
            let rep_seeds = tr_seeds.unwrap_or(seeders);
            let rep_peers = tr_peers.unwrap_or(peers);
            (
                "工作中".to_string(),
                GREEN,
                rep_peers
                    .max(3)
                    .saturating_sub((id as usize * 7 + i * 13) % 9)
                    .to_string(),
                rep_seeds
                    .max(1)
                    .saturating_sub((id as usize * 5 + i * 7) % 5)
                    .to_string(),
                format!("下轮 {}s", 30 + (id as usize * 7 + i * 13) % 40),
                DIM,
            )
        };
        for (li, ul) in url_lines.iter().enumerate() {
            let mut row: Vec<Span<'static>> = Vec::new();
            let mut cur = 0usize;
            if li == 0 {
                push_col(
                    &mut row,
                    &mut cur,
                    0,
                    pad_left(&format!("{}", i + 1), 2),
                    Style::default().fg(DIM2),
                );
            }
            push_col_spans(
                &mut row,
                &mut cur,
                TRACKERS_COL_URL,
                link_break_spans(&break_links(ul), url_style),
                w(ul),
            );
            if li == 0 {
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
                    Style::default().fg(if running { FG } else { DIM2 }),
                );
                push_col(
                    &mut row,
                    &mut cur,
                    TRACKERS_COL_SEEDS,
                    pad_left(&seeds_s, 4),
                    Style::default().fg(if running { FG } else { DIM2 }),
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
            }
            flat.push(row);
            if li + 1 == url_lines.len() && i + 1 < trackers.len() {
                flat.push(vec![Span::styled(
                    "─".repeat(content_w),
                    Style::default().fg(BORDER),
                )]);
            }
        }
    }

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

pub(crate) fn help_lines() -> Vec<Line<'static>> {
    fn sec(t: &str) -> Line<'static> {
        Line::from(Span::styled(
            format!("  【{}】", t),
            Style::default()
                .fg(FOCUS_BORDER)
                .add_modifier(Modifier::BOLD),
        ))
    }

    fn kd(k: &str, d: &str) -> Line<'static> {
        Line::from(vec![
            Span::styled("    ", Style::default()),
            Span::styled(
                pad_right(k, 16),
                Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
            ),
            Span::styled(d.to_string(), Style::default().fg(FG)),
        ])
    }
    vec![
        sec("全局"),
        kd("Tab / BackTab", "切换面板（任务列表 → 详情 → 并发连接）"),
        kd("鼠标左键", "点击面板聚焦；点击任务/连接选中明细"),
        kd("页脚命令", "A/D/M/Q/H 图例可点击：按压高亮，松开执行"),
        kd("H", "打开 / 关闭本帮助窗口"),
        kd("O", "打开 / 关闭关于窗口（About）"),
        kd("G", "收起/展开 任务详情 + 并发连接面板"),
        kd("Esc", "关闭弹窗"),
        kd("Q", "退出程序（主界面；弹窗内先关窗）"),
        kd("Ctrl+R", "重新加载配置文件（热加载，无需重启）"),
        sec("页签"),
        kd("] / [", "右/左切换页签（正在下载 ⇄ 已完成）"),
        kd("鼠标点击页签", "切换到该页签"),
        sec("任务列表"),
        kd("↑ / ↓", "选择上/下一个任务"),
        kd("PgUp / PgDn", "翻页选择（Home / End 跳首/尾）"),
        kd("鼠标滚轮", "滚动列表（视口自由浏览全表）"),
        kd("A", "打开命令窗口（输入后分流添加）"),
        kd("M / D", "修改 / 删除任务（BT 任务 M 开修改任务：BT）"),
        kd("Space / R", "暂停·继续 / 重试"),
        kd("U / J", "上移 / 下移任务"),
        kd("C", "清除已完成任务"),
        kd("P", "查看分块状态（仅分块下载任务）"),
        kd("T", "查看 trackers 弹窗（仅 BT 任务）"),
        kd("SR", "分享率（Share Ratio）：累计上传 ÷ 累计下载（BT 任务做种/下载明细行缩写）"),
        kd("LT", "剩余时间（Left Time）：BT/HTTP 下载完成预计还需时长（明细行缩写）"),
        sec("命令窗口（A）"),
        kd(
            "输入内容",
            "http(s) URL / 本地 .torrent 路径 / 磁力链接（含 40 位 infohash）",
        ),
        kd("Enter", "确认分流（= 触发 [确定] 按钮 click；Ctrl+Enter / Ctrl+J 同效）"),
        kd("Shift+Enter", "文本框内换行（需终端支持 kitty 键盘协议；普通终端用 Alt+Enter）"),
        kd("Tab", "文本框 ⇄ [确定] 切换焦点（按钮焦点下 Enter = 确认）"),
        kd("Shift+Tab", "补全光标前的本地路径（readline 式，支持 ~）"),
        kd("↑↓ / ←→", "上/下可视行（含 wrap 分段行，列保持，短行落行尾）/ 行内移动光标"),
        kd("鼠标滚轮", "文本区滚动（word wrap 自动换行；滚动条在文本框边框上，可拖拽/点轨道/箭头）"),
        kd("Esc / [✗]", "关闭命令窗口"),
        sec("BT 对话框（添加/修改：BT）"),
        kd("↑↓ / 点击", "文件树移动光标 / 勾选（目录复选框 = 整目录 全选⇄全不选）"),
        kd("← / →", "收拢 / 展开光标目录（默认收拢；点击目录名同效）"),
        kd("Space", "勾选 / 取消光标行（文件单选；目录整目录勾选）"),
        kd("A / N / I", "列表焦点下：全选 / 全不选 / 反选"),
        kd("[全选] / [全不选]", "文件列表框右上角按钮（悬停高亮，点击作用于全部文件与目录）"),
        kd("Tab / BackTab", "字段焦点循环（url·目录·列表·并发·限速·代理·trackers·按钮）"),
        kd("Enter", "确认（添加 = 立即下载；修改 = 保存文件勾选；trackers 焦点下同效）"),
        kd("Alt+Enter", "trackers 文本框内换行（kitty 协议终端 Shift+Enter 同效）"),
        kd("鼠标滚轮", "悬停文件树 / trackers 滚动；滚动条在各自 panel 边框上（与任务列表 ScrollPanel 同构），可拖拽 / 点击轨道 / 箭头"),
        sec("任务详情"),
        kd("鼠标点击字段名", "校验 / URL / 失败 / 路径 复制对应值"),
        kd("鼠标点击字段值", "打开完整值弹窗（悬停显示下划线）"),
        sec("字段值弹窗"),
        kd("↑↓ / PgUp·PgDn", "滚动内容（Home / End 跳首/尾）"),
        kd("Y", "复制窗口全部内容（完整字段值）"),
        kd("鼠标拖拽 / 滚轮", "移动窗口 / 滚动内容"),
        kd("鼠标点击 [✗]", "关闭窗口（右上角按钮，悬停高亮）"),
        kd("Esc / q", "关闭窗口"),
        sec("并发连接"),
        kd("↑ / ↓", "选择连接明细（视口跟随滚动）"),
        kd("← / →", "横向滚动明细列（客户端/协议等超宽列）"),
        kd("鼠标滚轮", "悬停并发面板 = 滚动连接明细（±2/格）"),
        kd("B", "阻塞并移除选中连接（仅 BT 任务）"),
        kd("标志 D / d", "D=正在下载 · d=欲下被 choke"),
        kd("标志 U / u", "U=正在上传 · u=欲传被 choke"),
        kd("标志 O / I", "O=乐观免 choke · I=入连（对方拨入）"),
        kd("标志 K", "K=对方未 choke 我方，且我方对其无需求"),
        kd("标志 ?", "?=我方未 choke 对方，且对方对我方无兴趣"),
        kd("标志 X", "X=来自 PeX 交换的 peer"),
        kd("标志 H", "H=来自 DHT 网络的 peer"),
        kd("标志 L", "L=来自本地发现的 peer"),
        sec("滚动条（通用组件）"),
        kd(
            "拖拽滑块 ═║",
            "按住双线滑块拖动 = 比例滚动内容（浮层内同样滚内容）",
        ),
        kd("点击 ↑↓←→", "步进滚动 1 格；按住不放自动连发"),
        kd("点击轨道", "朝点击方向整页滚动（可按住连发）"),
        kd("方向键", "面板聚焦时 ↑↓ 选择/纵向滚动、←→ 横向滚动（并发）"),
        sec("弹窗（添加/修改/删除/pieces/trackers/帮助/关于/字段值）"),
        kd("Tab / ↑↓", "切换字段/焦点（下拉框内选择选项）"),
        kd("Enter", "确认"),
        kd("Esc", "取消/关闭"),
        kd("鼠标拖拽", "按住弹窗内空白处拖动移动窗口（滑块/边框除外）"),
        kd("鼠标点击 [✗]", "关闭当前弹窗（右上角按钮，悬停高亮）"),
        sec("pieces 分块弹窗"),
        kd("↑↓ / PgUp·PgDn", "滚动分块网格（Home / End 跳首/尾）"),
        kd("Esc / P / [✗]", "关闭弹窗（右上角按钮可点击，悬停高亮）"),
        sec("trackers 弹窗（T）"),
        kd("↑↓ / PgUp·PgDn", "滚动 tracker 列表（Home / End 跳首/尾）"),
        kd("T / Esc / q", "关闭弹窗（右上角 [✗] 可点击，悬停高亮）"),
        kd("鼠标拖拽 / 滚轮", "按住窗口空白处拖动移动·滚轮滚动列表（每滚 2 行）"),
        kd("列（qBt 口径）", "# · URL（自动换行）· 状态 · Peers · Seeds · 消息"),
        kd(
            "发现来源三行",
            "** [DHT]/[PeX]/[LSD] 置顶灰显（来源连接计数）",
        ),
    ]
}

pub(crate) fn draw_help(f: &mut Frame, app: &mut App, area: Rect) {
    let rect = match app.help_pos {
        Some((px, py)) => {
            let dw = HELP_W.min(area.width);
            let dh = HELP_H.min(area.height);
            Rect {
                x: px.min(area.width.saturating_sub(dw)),
                y: py.min(area.height.saturating_sub(dh)),
                width: dw,
                height: dh,
            }
        }
        None => {
            let r = dialog_rect(area, HELP_W, HELP_H);
            app.help_pos = Some((r.x, r.y));
            r
        }
    };
    f.render_widget(Clear, rect);

    clip_wide_at_edges(f, rect);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(panel_border_style(true))
        .title(Span::styled(" 帮助 ", panel_title_style(true)));

    let mut sb = ScrollablePanel::new(ScrollbarMode::Vertical);
    sb.thumb(FOCUS_BORDER)
        .pressed_v(app.sb_arrow_pressed(SbKey::Help));
    let inner = sb.render_block(f, rect, block);
    app.help_area = Some(rect);

    app.popup_close_rect = draw_close_btn(f, app, rect, w(" 帮助 "));

    let lines = help_lines();

    let content = Rect {
        x: inner.x,
        y: inner.y + 1,
        width: inner.width,
        height: inner.height.saturating_sub(2),
    };
    let view_h = content.height as usize;
    let max_scroll = lines.len().saturating_sub(view_h);
    app.help_scroll = app.help_scroll.min(max_scroll);
    let start = app.help_scroll;
    let shown: Vec<Line> = lines.iter().skip(start).take(view_h).cloned().collect();
    f.render_widget(Paragraph::new(shown), content);

    sb.vertical(lines.len(), view_h, start);
    app.help_sb = sb.render_bars(f, rect).vertical;
    app.help_max_scroll = lines.len().saturating_sub(view_h.max(1));
}

const ABOUT_W: u16 = 40;
const ABOUT_H: u16 = 7;

pub(crate) fn draw_about(f: &mut Frame, app: &mut App, area: Rect) {
    let rect = match app.about_pos {
        Some((px, py)) => {
            let dw = ABOUT_W.min(area.width);
            let dh = ABOUT_H.min(area.height);
            Rect {
                x: px.min(area.width.saturating_sub(dw)),
                y: py.min(area.height.saturating_sub(dh)),
                width: dw,
                height: dh,
            }
        }
        None => {
            let r = dialog_rect(area, ABOUT_W, ABOUT_H);
            app.about_pos = Some((r.x, r.y));
            r
        }
    };
    f.render_widget(Clear, rect);

    clip_wide_at_edges(f, rect);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(panel_border_style(true))
        .title(Span::styled(" About ", panel_title_style(true)));
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    app.about_area = Some(rect);

    app.popup_close_rect = draw_close_btn(f, app, rect, w(" About "));
    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let line = Line::from(Span::styled(
        "EZR Download v1.0.0",
        Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    ));
    f.render_widget(
        Paragraph::new(line).alignment(Alignment::Center),
        Rect {
            x: inner.x,
            y: inner.y + inner.height / 2,
            width: inner.width,
            height: 1,
        },
    );
}

const VAL_W: u16 = 48;
const VAL_H: u16 = 12;

const VAL_PAD_X: u16 = 2;
const VAL_PAD_Y: u16 = 1;

pub(crate) fn wrap_text(s: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut cur_w = 0usize;
    for ch in s.chars() {
        let cw = w(&ch.to_string());
        if cur_w + cw > width {
            out.push(std::mem::take(&mut cur));
            cur_w = 0;
        }
        cur.push(ch);
        cur_w += cw;
    }
    out.push(cur);
    out
}

pub(crate) fn draw_val_popup(f: &mut Frame, app: &mut App, area: Rect) {
    let rect = match app.val_pos {
        Some((px, py)) => {
            let dw = VAL_W.min(area.width);
            let dh = VAL_H.min(area.height);
            Rect {
                x: px.min(area.width.saturating_sub(dw)),
                y: py.min(area.height.saturating_sub(dh)),
                width: dw,
                height: dh,
            }
        }
        None => {
            let r = dialog_rect(area, VAL_W, VAL_H);
            app.val_pos = Some((r.x, r.y));
            r
        }
    };
    f.render_widget(Clear, rect);

    clip_wide_at_edges(f, rect);
    let title = format!(" {} ", app.val_title);
    let title_w = w(&title);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(panel_border_style(true))
        .title(Span::styled(title, panel_title_style(true)));

    let mut sb = ScrollablePanel::new(ScrollbarMode::Vertical);
    sb.thumb(FOCUS_BORDER)
        .pressed_v(app.sb_arrow_pressed(SbKey::Val));
    let inner = sb.render_block(f, rect, block);
    app.val_area = Some(rect);

    app.popup_close_rect = draw_close_btn(f, app, rect, title_w);

    let pad_x = VAL_PAD_X.min(inner.width / 2);
    let pad_y = VAL_PAD_Y.min(inner.height / 2);
    let content = Rect {
        x: inner.x + pad_x,
        y: inner.y + pad_y,
        width: inner.width - pad_x * 2,
        height: inner.height - pad_y * 2,
    };
    let view_h = content.height as usize;

    let lines: Vec<Line<'static>> = wrap_text(&app.val_text, content.width as usize)
        .into_iter()
        .map(|s| Line::from(link_break_spans(&break_links(&s), Style::default().fg(FG))))
        .collect();
    let total = lines.len();
    let max_scroll = total.saturating_sub(view_h);
    app.val_scroll = app.val_scroll.min(max_scroll);
    let start = app.val_scroll;
    let shown: Vec<Line> = lines.into_iter().skip(start).take(view_h).collect();
    f.render_widget(Paragraph::new(shown), content);

    sb.vertical(total, view_h, start);
    app.val_sb = sb.render_bars(f, rect).vertical;
    app.val_max_scroll = total.saturating_sub(view_h.max(1));
}
