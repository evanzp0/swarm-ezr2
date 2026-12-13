use ratatui::{
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
    Frame,
};

use crate::app::{App, SbKey};

use super::*;

pub(crate) const CMD_W: u16 = 78;
pub(crate) const CMD_H: u16 = 16;

pub(crate) fn draw_cmd(f: &mut Frame, app: &mut App, area: Rect) {
    let dw = CMD_W.min(area.width);
    let dh = CMD_H.min(area.height);
    let rect = match app.cmd_pos {
        Some((px, py)) => Rect {
            x: px.min(area.width.saturating_sub(dw)),
            y: py.min(area.height.saturating_sub(dh)),
            width: dw,
            height: dh,
        },
        None => {
            let r = dialog_rect(area, CMD_W, CMD_H);
            app.cmd_pos = Some((r.x, r.y));
            r
        }
    };
    f.render_widget(Clear, rect);
    clip_wide_at_edges(f, rect);

    let title = " 请输入命令或链接 ";
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(panel_border_style(true))
        .title(Span::styled(title, panel_title_style(true)));
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    app.popup_close_rect = draw_close_btn(f, app, rect, w(title));
    if inner.width < 24 || inner.height < 6 {
        app.cmd_area = Some(rect);
        return;
    }

    let box_h = inner.height.saturating_sub(3);
    let box_rect = Rect {
        x: inner.x + 2,
        y: inner.y + 1,
        width: inner.width.saturating_sub(4),
        height: box_h,
    };
    let focused_box = app.cmd_focus == 0;
    let rendered = draw_multi_line_input(
        f,
        box_rect,
        None,
        "",
        focused_box,
        app.sb_arrow_pressed(SbKey::CmdText),
        None,
        true,
        false,
        &mut app.cmd,
    );
    app.cmd_area = Some(rect);
    app.cmd_text_area = Some(rendered.inner);
    app.cmd_sb = rendered.sb;
    app.cmd_cursor_screen = rendered.cursor;

    let btn_row = inner.y + inner.height - 2;
    let label = "[ 确定 ]";
    let bw = w(label) + 2;
    let bx = inner.x as usize + ((inner.width as usize).saturating_sub(bw)) / 2;
    let btn_rect = Rect {
        x: bx as u16,
        y: btn_row,
        width: bw as u16,
        height: 1,
    };
    let focused_btn = app.cmd_focus == 1;
    f.render_widget(
        Paragraph::new(Line::from(button_spans("确定", focused_btn))),
        btn_rect,
    );
    app.cmd_btn_rect = Some(btn_rect);
}
