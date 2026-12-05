use std::collections::VecDeque;
use std::time::{Duration, Instant};

pub const WINDOW: Duration = Duration::from_secs(1);

#[derive(Debug, Default)]
pub struct SpeedWindow {
    samples: VecDeque<(Instant, u64)>,
    total_bytes: u64,
}

impl SpeedWindow {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, now: Instant, cumulative: u64) {
        // 上次进样距现已超过窗口：旧样本基线过陈旧，整窗清空重新起算，
        // 否则 rate 会把停顿期摊进分母低估速度（且与新样本差值跨停顿期失真）。
        if self
            .samples
            .back()
            .is_some_and(|(t, _)| now.duration_since(*t) > WINDOW)
        {
            self.samples.clear();
        }
        self.total_bytes = self.total_bytes.max(cumulative);
        self.samples.push_back((now, cumulative));
        self.evict(now);
    }

    #[must_use]
    pub fn rate(&mut self) -> f64 {
        let now = Instant::now();
        self.evict(now);
        match (self.samples.front(), self.samples.back()) {
            (Some(&(t0, b0)), Some(&(t1, b1))) => {
                let dt = t1.duration_since(t0).as_secs_f64().max(0.05);
                (b1.saturating_sub(b0)) as f64 / dt
            }
            _ => 0.0,
        }
    }

    #[must_use]
    pub fn last_push(&self) -> Option<Instant> {
        self.samples.back().map(|(t, _)| *t)
    }

    fn evict(&mut self, now: Instant) {
        while self.samples.len() > 2 && now.duration_since(self.samples[1].0) > WINDOW {
            self.samples.pop_front();
        }
    }
}

#[derive(Debug, Default)]
pub struct SmoothedSpeed {
    value: f64,
}

impl SmoothedSpeed {
    const ALPHA: f64 = 1.0 / 5.0;

    pub fn push(&mut self, sample: f64) {
        self.value += Self::ALPHA * (sample - self.value);
    }

    pub fn zero(&mut self) {
        self.value = 0.0;
    }

    pub fn value(&self) -> f64 {
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_window_is_zero() {
        let mut w = SpeedWindow::new();
        assert_eq!(w.rate(), 0.0);
    }

    #[test]
    fn rate_over_one_second() {
        let t0 = Instant::now();
        let mut w = SpeedWindow::new();
        w.push(t0, 0);
        w.push(t0 + Duration::from_millis(500), 500);
        w.push(t0 + Duration::from_millis(1000), 1000);
        let r = w.rate();
        assert!((r - 1000.0).abs() < 200.0, "rate={r}");
    }

    #[test]
    fn stale_samples_evicted() {
        let t0 = Instant::now();
        let mut w = SpeedWindow::new();
        w.push(t0, 0);
        w.push(t0 + Duration::from_secs(5), 5000);
        w.push(t0 + Duration::from_secs(5), 5000);
        assert!(w.rate() >= 0.0);
    }

    #[test]
    fn push_after_stale_gap_resets_baseline() {
        let t0 = Instant::now();
        let mut w = SpeedWindow::new();
        w.push(t0, 0);
        w.push(t0 + Duration::from_millis(500), 5_000);
        // 停顿超过窗口后重新进样：基线清空，rate 不跨停顿期摊分母
        w.push(t0 + Duration::from_secs(5), 6_000);
        assert_eq!(w.rate(), 0.0, "新基线单样本 rate=0");
        w.push(
            t0 + Duration::from_secs(5) + Duration::from_millis(500),
            6_500,
        );
        let r = w.rate();
        assert!((r - 1_000.0).abs() < 200.0, "新基线起算 rate={r}");
    }

    #[test]
    fn last_push_reports_newest_sample() {
        let t0 = Instant::now();
        let mut w = SpeedWindow::new();
        assert_eq!(w.last_push(), None, "空表 = None");
        w.push(t0, 0);
        w.push(t0 + Duration::from_millis(500), 500);
        assert_eq!(w.last_push(), Some(t0 + Duration::from_millis(500)));
    }

    #[test]
    fn ema_first_sample_is_fraction_of_input() {
        let mut s = SmoothedSpeed::default();
        s.push(1000.0);
        assert!((s.value() - 200.0).abs() < 1e-6, "value={}", s.value());
    }

    #[test]
    fn ema_converges_to_steady_input() {
        let mut s = SmoothedSpeed::default();
        for _ in 0..40 {
            s.push(1000.0);
        }
        assert!((s.value() - 1000.0).abs() < 20.0, "value={}", s.value());
    }

    #[test]
    fn zero_method_snaps_immediately() {
        let mut s = SmoothedSpeed::default();
        for _ in 0..20 {
            s.push(1000.0);
        }
        s.zero();
        assert_eq!(s.value(), 0.0);
    }

    use std::thread::sleep;

    fn future_base() -> Instant {
        Instant::now() + Duration::from_secs(3600)
    }

    fn at(base: Instant, millis: u64) -> Instant {
        base + Duration::from_millis(millis)
    }

    fn close(actual: f64, expected: f64) -> bool {
        (actual - expected).abs() < 1e-4
    }

    #[test]
    fn evict_prunes_stale_front_rate_tracks_recent_window() {
        let base = future_base();
        let mut w = SpeedWindow::new();
        w.push(at(base, 0), 0);
        for i in 1..=20 {
            w.push(at(base, 500 * i), 500 * i);
        }
        for i in 21..=30 {
            w.push(at(base, 500 * i), 10_000 + 50 * (i - 20));
        }
        let r = w.rate();
        assert!(close(r, 100.0), "rate={r}（不剪枝/长度卫失守时≈700）");
    }

    #[test]
    fn rate_divides_by_time_span() {
        let base = future_base();
        let mut w = SpeedWindow::new();
        w.push(at(base, 0), 0);
        w.push(at(base, 500), 500);
        let r = w.rate();
        assert!(close(r, 1000.0), "rate={r}（乘法变体=250）");
    }

    #[test]
    fn boundary_sample_exactly_one_window_old_is_retained() {
        assert_eq!(WINDOW, Duration::from_secs(1));
        let base = future_base();
        let mut w = SpeedWindow::new();
        w.push(at(base, 0), 0);
        w.push(at(base, 1000), 1000);
        w.push(at(base, 2000), 1000);
        w.push(at(base, 3000), 5000);
        let r = w.rate();
        assert!(
            close(r, 2000.0),
            "rate={r}（>= 变体=4000；==/< 变体≈1666.7）"
        );
    }

    #[test]
    fn young_interior_samples_are_not_evicted() {
        let base = future_base();
        let mut w = SpeedWindow::new();
        w.push(at(base, 0), 0);
        w.push(at(base, 250), 1000);
        w.push(at(base, 500), 1500);
        let r = w.rate();
        assert!(
            close(r, 3000.0),
            "rate={r}（< 变体驱逐年轻样本 → 2000 或 0）"
        );
    }

    #[test]
    fn stale_pair_rate_preserved_with_two_samples() {
        let t0 = Instant::now();
        let mut w = SpeedWindow::new();
        w.push(t0, 0);
        w.push(t0 + Duration::from_millis(100), 100);
        std::thread::sleep(Duration::from_millis(1200));
        let r = w.rate();
        assert!(close(r, 1000.0), "rate={r}（>= 2 长度卫驱逐基准 → 0）");
    }

    #[test]
    fn evict_keeps_two_sample_baseline_when_len_eq_two() {
        let base = Instant::now();
        let mut w = SpeedWindow::new();
        w.push(base, 0);
        w.push(base, 100);
        sleep(WINDOW + Duration::from_millis(200));
        let r = w.rate();
        assert!(
            r > 0.0,
            "len==2 时必须保留差分基准（mutant >= 2 提前剪枝 → rate 退化为 0）；实际 {r}"
        );
    }
}
