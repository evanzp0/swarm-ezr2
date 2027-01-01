use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph};
use ratatui::Frame;

use super::btn::{clip_wide_at_edges, dialog_rect, draw_close_btn};
use super::text::{truncate, w};
use super::{panel_block, EMPTY, FG, LIGHT_BLUE};
use crate::app::App;
use crate::scrollbar::DIM;

pub(super) fn wrap_by_width(s: &str, max: usize) -> Vec<String> {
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

#[cfg(test)]
mod tests {
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    use super::*;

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
}

#[cfg(test)]
mod popups_pending_hard {
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    use super::*;

    fn meta_app(tag: &str) -> App {
        let mut app = crate::app::testutil::make_app_in("ezr-metapop", tag);
        app.meta_open = true;
        app
    }

    #[test]
    fn wrap_ascii_then_wide_breaks_at_overflow() {
        assert_eq!(
            wrap_by_width("aaaaa中中中", 5),
            vec!["aaaaa", "中中", "中"],
            "溢出即断行：宽字符使 acc 越界时推送当前行"
        );
    }

    #[test]
    fn wrap_exact_budget_stays_one_line() {
        assert_eq!(
            wrap_by_width("中中中", 6),
            vec!["中中中"],
            "acc+cw 恰等于 max 不构成溢出，单行保持"
        );
    }

    #[tokio::test]
    async fn meta_guard_draws_at_inner_width_floor() {
        let mut app = meta_app("floor");
        let mut term = Terminal::new(TestBackend::new(26, 34)).unwrap();
        term.draw(|f| crate::ui::draw(f, &mut app)).unwrap();
        assert!(
            app.meta_btn_rect.is_some(),
            "inner 24×7 恰在守卫下界，取消按钮照常回填"
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn meta_guard_blank_when_width_below_floor() {
        let mut app = meta_app("narrow");
        let mut term = Terminal::new(TestBackend::new(20, 34)).unwrap();
        term.draw(|f| crate::ui::draw(f, &mut app)).unwrap();
        assert!(
            app.meta_btn_rect.is_none(),
            "inner 宽 18 < 24 早退，按钮区不得回填"
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn meta_guard_blank_when_height_below_floor() {
        let mut app = meta_app("short");
        let mut term = Terminal::new(TestBackend::new(110, 8)).unwrap();
        term.draw(|f| crate::ui::draw(f, &mut app)).unwrap();
        assert!(
            app.meta_btn_rect.is_none(),
            "inner 高 6 < 7 早退，按钮区不得回填"
        );
        app.shutdown().await;
    }
}
