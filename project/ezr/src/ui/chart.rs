use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use super::LIGHT_BLUE;
use crate::app::App;

#[must_use]
fn chart_columns(hist: &[u64], w: usize, h: usize) -> Vec<usize> {
    let levels = h * 8;
    let n = (((w + 1) * 2).min(hist.len())).max(2);
    let start = hist.len() - n;
    let raw: Vec<f64> = hist[start..].iter().map(|&v| v as f64).collect();
    const ALPHA: f64 = 0.75;
    let mut sm = raw.clone();
    for i in 1..sm.len() {
        sm[i] = sm[i - 1] + (raw[i] - sm[i - 1]) * ALPHA;
    }
    for i in (0..sm.len() - 1).rev() {
        sm[i] += (sm[i + 1] - sm[i]) * ALPHA;
    }

    let hi = sm.iter().copied().fold(f64::MIN, f64::max);
    let lo = sm.iter().copied().fold(f64::MAX, f64::min);
    let pad = ((hi - lo) * 0.15).max(hi * 0.05).max(1.0);
    let y_min = (lo - pad).max(0.0);
    let span = (hi + pad - y_min).max(1.0);
    let last = sm.len() - 1;

    (0..w)
        .map(|c| {
            let mut m = 0.0f64;
            for k in 0..2 {
                let s = ((c * 2 + k) as f64 + 0.5) * last as f64 / (w * 2) as f64;
                let i = (s as usize).min(last);
                let v = sm[i] + (sm[(i + 1).min(last)] - sm[i]) * (s - i as f64);
                let t = ((v - y_min) / span).clamp(0.0, 1.0);
                m = m.max(t);
            }
            ((m * levels as f64).round() as usize).min(levels)
        })
        .collect()
}

pub(super) fn draw_chart(f: &mut Frame, app: &App, area: Rect) {
    if area.width < 2 || area.height < 1 || app.speed_hist.len() < 2 {
        return;
    }
    let w = area.width as usize;
    let h = area.height as usize;
    const PARTIAL: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let px = chart_columns(&app.speed_hist, w, h);
    for row in 0..h {
        let band0 = (h - 1 - row) * 8;
        let line: String = px
            .iter()
            .map(|&p| {
                let rem = p as isize - band0 as isize;
                if rem <= 0 {
                    ' '
                } else {
                    PARTIAL[(rem.min(8) - 1) as usize]
                }
            })
            .collect();
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                line,
                Style::default().fg(LIGHT_BLUE),
            ))),
            Rect {
                x: area.x,
                y: area.y + row as u16,
                width: area.width,
                height: 1,
            },
        );
    }
}

#[cfg(test)]
mod chart_tests {
    use super::*;

    #[test]
    fn chart_columns_within_bounds() {
        for hist in [
            vec![0u64; 4],
            vec![0, 1],
            (0..90).map(|i| (i * 7 % 23) as u64).collect::<Vec<_>>(),
            vec![u64::MAX / 1024, 0, u64::MAX / 1024],
        ] {
            for w in 2..40usize {
                for h in 1..6usize {
                    let levels = h * 8;
                    for &p in &chart_columns(&hist, w, h) {
                        assert!(p <= levels, "列高 {p} 超出 levels {levels}");
                    }
                }
            }
        }
    }

    #[test]
    fn chart_columns_constant_input_fills() {
        let px = chart_columns(&vec![10u64; 40], 20, 3);
        assert!(px.iter().all(|&p| p > 0), "恒定非零输入应填满各列: {px:?}");
    }

    #[tokio::test]
    async fn draw_chart_smoke_no_panic() {
        let app = crate::ui::testfx::make_app_in("ezr-chart", "guard");
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(40, 6)).unwrap();
        term.draw(|f| {
            super::draw_chart(f, &app, ratatui::layout::Rect::new(0, 0, 20, 3));
        })
        .unwrap();
    }

    #[test]
    #[allow(clippy::type_complexity)]
    fn chart_columns_golden_vectors() {
        let cases: Vec<(Vec<u64>, usize, usize, Vec<usize>)> = vec![
            (
                (0..40).map(|i| (i * 137) % 997).collect(),
                20,
                3,
                vec![
                    10, 17, 20, 19, 12, 17, 18, 14, 13, 17, 17, 9, 17, 21, 21, 12, 16, 17, 14, 5,
                ],
            ),
            (
                vec![0, 0, 0, 500, 500, 500, 0, 250],
                8,
                2,
                vec![4, 7, 11, 14, 14, 11, 8, 6],
            ),
            (vec![5, 1, 6, 3, 9, 2], 4, 1, vec![4, 5, 5, 5]),
            (
                (0..90).map(|i| (i * 7 % 23) * 11).collect(),
                30,
                4,
                vec![
                    23, 21, 21, 28, 24, 23, 19, 16, 18, 25, 26, 22, 20, 21, 28, 28, 24, 19, 19, 18,
                    22, 26, 22, 21, 20, 24, 27, 21, 17, 13,
                ],
            ),
        ];
        for (hist, w, h, expect) in cases {
            assert_eq!(
                chart_columns(&hist, w, h),
                expect,
                "chart_columns 金样漂移（w={w} h={h}）"
            );
        }
    }

    #[tokio::test]
    async fn draw_chart_isolated_goldens() {
        use ratatui::backend::TestBackend;
        use ratatui::Terminal;

        let mut a = crate::ui::testfx::make_app_in("ezr-h118", "chart");
        a.speed_hist = vec![10, 900];

        let mut term = Terminal::new(TestBackend::new(30, 8)).unwrap();
        term.draw(|f| super::draw_chart(f, &a, Rect::new(0, 2, 20, 3)))
            .unwrap();
        let rows = crate::ui::testfx::row_strings(&term);
        assert_eq!(
            rows[0], "                              ",
            "y=0 行必须为空（mutant 会误绘）"
        );
        assert!(
            rows[2].contains('▁') || rows[2].contains('▂') || rows[2].contains('▄'),
            "y=2 行应有图形（mutant 71:66 在 len==2 提前返回）: {:?}",
            rows[2]
        );
        assert!(rows[4].contains('█'), "y=4 行应有满块: {:?}", rows[4]);

        let mut term2 = Terminal::new(TestBackend::new(30, 8)).unwrap();
        term2
            .draw(|f| super::draw_chart(f, &a, Rect::new(0, 0, 1, 3)))
            .unwrap();
        for (i, r) in crate::ui::testfx::row_strings(&term2).iter().enumerate() {
            assert_eq!(r.trim(), "", "w=1 守卫下整帧无图形（row {i}）");
        }
        a.shutdown().await;
    }
}
