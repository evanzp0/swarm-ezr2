use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use crate::app::{App, Panel, SbKey};
use crate::scrollable_panel::{ScrollablePanel, ScrollbarMode};

use super::*;

/// HTTP 四列数据宽（FR-05-13 v1.2/D94：序号 4 / 下载速度 12 / 累计下载 10 /
/// 信息 18，内容宽 47，与产品 ezr HTTP_COLW/HTTP_CONTENT_W 同构）。
const HTTP_COLW: [usize; 4] = [4, 12, 10, 18];
const HTTP_CONTENT_W: usize = 47;

fn http_info_text(c: &crate::app::Connection) -> String {
    // 三态判定（与产品 ezr activity_text 同构）：重试臂 > 连接臂 > 接收臂。
    let activity = if let Some(reason) = &c.retry_reason {
        ConnActivity::Retrying(reason.clone())
    } else if c.phase == ConnPhase::Connecting || c.cum_down == 0 {
        ConnActivity::Connecting
    } else {
        ConnActivity::Receiving
    };
    activity.text()
}

pub(crate) fn draw_conns(f: &mut Frame, app: &mut App, area: Rect) {
    app.conns_v_sb = None;
    app.conns_h_sb = None;
    app.conns_max_hscroll = 0;

    let (is_bt, rows_idx, max_conc, empty) = match app.sel_task() {
        Some(t) => {
            let shows = t.state.shows_conns();
            let idx: Vec<usize> = if shows {
                t.connections
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.is_active())
                    .map(|(i, _)| i)
                    .collect()
            } else {
                Vec::new()
            };

            let empty = idx.is_empty();
            (t.protocol.is_bt(), idx, t.concurrency, empty)
        }
        None => (false, Vec::new(), 0, true),
    };

    let focused = app.focus == Panel::Conns && !overlay_open(app);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(panel_border_style(focused))
        .title(Span::styled(" 并发连接 ", panel_title_style(focused)))
        .title(
            Line::from(Span::styled(
                format!(" {}/{} 项 ", rows_idx.len(), max_conc),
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

    const PAD_X: u16 = 2;
    let view = Rect {
        x: inner.x.saturating_add(PAD_X),
        y: inner.y,
        width: inner.width.saturating_sub(PAD_X * 2),
        height: inner.height,
    };
    let rows = (view.height as usize).saturating_sub(1);

    let Some(t) = app.sel_task() else {
        app.visible_conns_rows = 0;

        app.conns_area = None;
        f.render_widget(
            Paragraph::new(Span::styled("（未选中任务）", Style::default().fg(DIM)))
                .alignment(Alignment::Center),
            inner,
        );
        return;
    };
    if empty {
        app.visible_conns_rows = 0;

        app.conns_area = None;
        f.render_widget(
            Paragraph::new(Span::styled("（无并发连接）", Style::default().fg(DIM)))
                .alignment(Alignment::Center),
            inner,
        );
        return;
    }

    let mut colw: Vec<usize> = if is_bt {
        vec![18, 4, 12, 12, 10, 10, 34, 7, 8]
    } else {
        HTTP_COLW.to_vec()
    };
    if is_bt {
        let vw = view.width as usize;
        let base = colw.iter().sum::<usize>() + colw.len().saturating_sub(1);
        if base > vw {
            colw[6] = vw.saturating_sub(89).max(26);
        }
    }
    let content_w = if is_bt {
        colw.iter().sum::<usize>() + colw.len().saturating_sub(1)
    } else {
        HTTP_CONTENT_W
    };

    let head_cell = |s: &str, wd: usize| Span::styled(pad_right(s, wd), Style::default().fg(DIM));
    let head_cell_r = |s: &str, wd: usize| Span::styled(pad_left(s, wd), Style::default().fg(DIM));

    let head = if is_bt {
        vec![
            head_cell("地址", 18),
            Span::raw(" "),
            head_cell("标志", 4),
            Span::raw(" "),
            head_cell_r("下载速度", 12),
            Span::raw(" "),
            head_cell_r("上传速度", 12),
            Span::raw(" "),
            head_cell_r("累计下载", 10),
            Span::raw(" "),
            head_cell_r("累计上传", 10),
            Span::raw(" "),
            head_cell("客户端", colw[6]),
            Span::raw(" "),
            head_cell_r("相关度", 7),
            Span::raw(" "),
            head_cell("协议", 8),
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
    };

    let hmax = content_w.saturating_sub(view.width as usize) + 1;
    let mut hscroll = app.conns_hscroll.min(hmax);
    if is_bt {
        let edge = hscroll + view.width as usize;
        if edge + 4 > content_w && edge < content_w {
            hscroll = hmax;
        }
    }

    let mut lines = vec![Line::from(slice_spans(&head, hscroll))];

    let total_rows = rows_idx.len();
    let start = app.conns_scroll.min(total_rows.saturating_sub(rows));
    let data_rows = rows;
    let end = (start + data_rows).min(total_rows);

    for (ri, &ci) in rows_idx[start..end].iter().enumerate() {
        let disp = start + ri;
        let c = &t.connections[ci];

        let sel = focused && disp == app.conns_sel;

        let bg = if sel { SEL_BG } else { Color::Reset };
        let up_on = c.up_speed > 0.0;
        let dl_on = c.speed > 0.0;
        let cell = |s: String, wd: usize, col: Color| {
            Span::styled(pad_left(&s, wd), Style::default().fg(col).bg(bg))
        };
        let spans = if is_bt {
            vec![
                Span::styled(
                    pad_right(&c.addr_display(), 18),
                    Style::default()
                        .fg(if sel { Color::White } else { FG })
                        .bg(bg),
                ),
                Span::styled(" ", Style::default().bg(bg)),
                Span::styled(pad_right(&c.flags, 4), Style::default().fg(DIM).bg(bg)),
                Span::styled(" ", Style::default().bg(bg)),
                cell(
                    if dl_on {
                        fmt_speed(c.speed)
                    } else {
                        "-".to_string()
                    },
                    colw[2],
                    if dl_on { LIGHT_BLUE } else { DIM2 },
                ),
                Span::styled(" ", Style::default().bg(bg)),
                cell(
                    if up_on {
                        fmt_speed(c.up_speed)
                    } else {
                        "-".to_string()
                    },
                    colw[3],
                    if up_on { MAGENTA } else { DIM2 },
                ),
                Span::styled(" ", Style::default().bg(bg)),
                cell(fmt_size(c.cum_down), colw[4], FG),
                Span::styled(" ", Style::default().bg(bg)),
                cell(fmt_size(c.cum_up), colw[5], FG),
                Span::styled(" ", Style::default().bg(bg)),
                Span::styled(
                    pad_right(&truncate(c.client, colw[6]), colw[6]),
                    Style::default().fg(DIM).bg(bg),
                ),
                Span::styled(" ", Style::default().bg(bg)),
                cell(format!("{:.1}%", c.relevance * 100.0), colw[7], FG),
                Span::styled(" ", Style::default().bg(bg)),
                Span::styled(
                    pad_right(c.transport.label(), 8),
                    Style::default().fg(DIM).bg(bg),
                ),
            ]
        } else {
            vec![
                cell(
                    format!("{}", c.id),
                    HTTP_COLW[0],
                    if sel { Color::White } else { FG },
                ),
                Span::styled(" ", Style::default().bg(bg)),
                cell(
                    if c.cum_down > 0 {
                        fmt_speed(c.speed)
                    } else {
                        "-".to_string()
                    },
                    HTTP_COLW[1],
                    if c.cum_down > 0 { LIGHT_BLUE } else { DIM2 },
                ),
                Span::styled(" ", Style::default().bg(bg)),
                cell(fmt_size(c.cum_down), HTTP_COLW[2], FG),
                Span::styled(" ", Style::default().bg(bg)),
                Span::styled(
                    pad_right(&truncate(&http_info_text(c), HTTP_COLW[3]), HTTP_COLW[3]),
                    Style::default().fg(FG).bg(bg),
                ),
            ]
        };
        lines.push(Line::from(slice_spans(&spans, hscroll)));
    }

    app.conns_max_hscroll = hmax;
    app.visible_conns_rows = data_rows;
    f.render_widget(Paragraph::new(lines), view);

    sb.vertical(total_rows, data_rows, app.conns_scroll)
        .horizontal(content_w, view.width as usize, hscroll as usize);
    let bars = sb.render_bars(f, area);
    app.conns_v_sb = bars.vertical;
    app.conns_h_sb = bars.horizontal;
}
