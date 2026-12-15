use ratatui::{
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
    Frame,
};

use super::dialogs::{button_spans, dialog_rect_at};
use super::{
    clip_wide_at_edges, draw_close_btn, panel_border_style, panel_title_style, truncate, w, DIM,
    EMPTY, FG, LIGHT_BLUE,
};
use crate::app::{meta_session_progress, App};

pub(crate) const META_W: u16 = 69;
pub(crate) const META_H: u16 = 9;

const META_SEED_ROWS: usize = 2;

fn seed_rows(magnet: &str, width: usize) -> Vec<String> {
    let mut rows: Vec<String> = super::popups::wrap_text(magnet, width.max(1));
    if rows.len() > META_SEED_ROWS {
        rows.truncate(META_SEED_ROWS);
        let last = &mut rows[META_SEED_ROWS - 1];
        *last = truncate(last, width.max(1));
    }
    rows.resize(META_SEED_ROWS, String::new());
    rows
}

pub(crate) fn draw_meta(f: &mut Frame, app: &mut App, area: Rect) {
    let dlg = dialog_rect_at(area, app.meta_pos, META_W, META_H);
    if app.meta_pos.is_none() {
        app.meta_pos = Some((dlg.x, dlg.y));
    }
    app.meta_area = Some(dlg);
    f.render_widget(Clear, dlg);
    clip_wide_at_edges(f, dlg);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(panel_border_style(true))
        .title(Span::styled(" 获取元数据 ", panel_title_style(true)));
    let inner = block.inner(dlg);
    f.render_widget(block, dlg);

    app.popup_close_rect = draw_close_btn(f, app, dlg, w(" 获取元数据 "));
    if inner.width < 24 || inner.height < 7 {
        app.meta_btn_rect = None;
        return;
    }

    let content_x = inner.x + 2;
    let content_w = (inner.width as usize).saturating_sub(4);

    for (i, row) in seed_rows(&app.meta_magnet, content_w).iter().enumerate() {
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

    let (peers, k, n) = meta_session_progress(app.meta_start.elapsed().as_secs_f64());
    let status = if peers == 0 {
        "未发现 peer，持续重试中…".to_string()
    } else {
        format!("连接 peer {peers} 个 · 元数据 {k}/{n} 分片")
    };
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
    let filled = bar_w.saturating_mul(k).checked_div(n).unwrap_or(0);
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
        Paragraph::new(Line::from(button_spans("取消", false))),
        btn_rect,
    );
    app.meta_btn_rect = Some(btn_rect);
}
