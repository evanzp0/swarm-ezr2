use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use crate::multiline::MultiLineBuf;
use crate::scrollable_panel::{ScrollablePanel, ScrollbarMode};
use crate::scrollbar;
use crate::textfield::disp_window;

use super::*;

pub struct MultiLineRendered {
    pub inner: Rect,

    pub sb: Option<scrollbar::Bar>,

    pub h_sb: Option<scrollbar::Bar>,

    pub cursor: Option<(u16, u16)>,
}

pub fn draw_multi_line_input(
    f: &mut Frame,
    rect: Rect,
    title: Option<&str>,
    placeholder: &str,
    focused: bool,
    pressed_v: Option<scrollbar::Arrow>,
    pressed_h: Option<scrollbar::Arrow>,
    wrap: bool,
    no_link: bool,
    buf: &mut MultiLineBuf,
) -> MultiLineRendered {
    let mode = if wrap {
        ScrollbarMode::Vertical
    } else {
        ScrollbarMode::Both
    };
    let mut sb = ScrollablePanel::new(mode);
    sb.thumb(if focused { FOCUS_BORDER } else { BORDER })
        .pressed_v(pressed_v)
        .pressed_h(pressed_h);
    let mut block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(panel_border_style(focused));
    if let Some(t) = title {
        block = block.title(Span::styled(t.to_string(), panel_title_style(focused)));
    }
    let inner = sb.render_block(f, rect, block);

    let text_w = inner.width as usize;
    let view_h = inner.height as usize;

    buf.text_w = text_w;
    buf.wrap = wrap;

    let (rows, total_rows, cursor_vrow, cursor_vcol) = if wrap {
        let rows = buf.wrap_rows(text_w);
        let total = rows.len();
        let (r, c) = buf.cursor_visual(text_w);
        (rows, total, r, c as usize)
    } else {
        let rows = buf.nowrap_rows();
        let total = rows.len();
        let (r, c) = buf.cursor_visual_nowrap();
        (rows, total, r, c)
    };

    let content_w = if wrap { 0 } else { buf.nowrap_content_w() };
    if !wrap {
        buf.max_scroll_x = content_w.saturating_sub(text_w);
        buf.view_x = buf.view_x.min(buf.max_scroll_x);
    }

    if buf.follow {
        if wrap {
            buf.scroll_follow(total_rows, view_h, cursor_vrow);
        } else {
            buf.scroll_follow_nowrap(total_rows, view_h, cursor_vrow, text_w, cursor_vcol);
        }
        buf.follow = false;
    } else {
        buf.clamp_view(total_rows, view_h);
    }
    buf.max_scroll = total_rows.saturating_sub(view_h);
    let start = buf.view;

    let empty = buf.is_buffer_empty();
    let mut lines: Vec<Line> = Vec::with_capacity(view_h);
    for vi in 0..view_h {
        let ri = start + vi;
        let row_spans: Vec<Span> = if empty && vi == 0 && !placeholder.is_empty() {
            vec![Span::styled(
                placeholder.to_string(),
                Style::default().fg(DIM2),
            )]
        } else {
            match rows.get(ri) {
                Some((li, s, n)) => {
                    let text: String = if wrap {
                        buf.lines[*li].value.chars().skip(*s).take(*n).collect()
                    } else {
                        disp_window(&buf.lines[*li].value, buf.view_x, text_w)
                    };
                    let st = Style::default().fg(Color::White);
                    if no_link {
                        link_break_spans(&break_links(&text), st)
                    } else {
                        vec![Span::styled(text, st)]
                    }
                }
                None => vec![Span::styled(String::new(), Style::default())],
            }
        };
        lines.push(Line::from(row_spans));
    }
    f.render_widget(Paragraph::new(lines), inner);

    let cursor = if focused
        && cursor_vrow >= start
        && cursor_vrow < start + view_h
        && cursor_vcol >= buf.view_x
        && cursor_vcol <= buf.view_x + text_w.max(1)
    {
        let disp_col = (cursor_vcol - buf.view_x).min(text_w.saturating_sub(1)) as u16;
        Some((inner.x + disp_col, inner.y + (cursor_vrow - start) as u16))
    } else {
        None
    };

    sb.vertical(total_rows, view_h, start);
    if !wrap {
        sb.horizontal(content_w, text_w, buf.view_x);
    }
    let bars = sb.render_bars(f, rect);

    MultiLineRendered {
        inner,
        sb: bars.vertical,
        h_sb: bars.horizontal,
        cursor,
    }
}
