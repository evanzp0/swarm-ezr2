use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Instant;

pub struct Throttle {
    rate: Mutex<f64>,
    tokens: Mutex<f64>,
    last: Mutex<Instant>,
    unlimited: AtomicBool,
    burst_secs: f64,
    sleep_ms: u64,
}

pub const BURST_SECS: f64 = 1.0;
pub const SLEEP_MS: u64 = 20;

pub fn bucket_step(
    rate: f64,
    tokens: f64,
    elapsed_secs: f64,
    remaining: f64,
    burst_secs: f64,
    sleep_ms: u64,
) -> (f64, f64, u64) {
    let clamped = (tokens + elapsed_secs * rate).min(rate * burst_secs);
    let take = remaining.min(clamped);
    let tokens = clamped - take;
    let left = remaining - take;
    let wait_ms = if left <= 0.0 {
        0
    } else {
        let proportional = (left / rate * 1000.0).round();
        if proportional < 1.0 {
            sleep_ms
        } else {
            proportional as u64
        }
    };
    (tokens, take, wait_ms)
}

impl Throttle {
    #[must_use]
    pub fn new(rate_bps: u64) -> Self {
        Throttle {
            rate: Mutex::new(rate_bps as f64),
            tokens: Mutex::new(if rate_bps == 0 {
                f64::INFINITY
            } else {
                rate_bps as f64 * BURST_SECS
            }),
            last: Mutex::new(Instant::now()),
            unlimited: AtomicBool::new(rate_bps == 0),
            burst_secs: BURST_SECS,
            sleep_ms: SLEEP_MS,
        }
    }

    pub fn set_rate(&self, rate_bps: u64) {
        let new_rate = rate_bps as f64;
        self.unlimited.store(rate_bps == 0, Ordering::Relaxed);
        *self.rate.lock().unwrap() = new_rate;
        let mut tokens = self.tokens.lock().unwrap();
        *tokens = if rate_bps == 0 {
            f64::INFINITY
        } else {
            (*tokens).min(new_rate * self.burst_secs)
        };
    }

    pub async fn acquire(&self, n: u64) {
        if n == 0 || self.unlimited.load(Ordering::Relaxed) {
            return;
        }
        let mut remaining = n as f64;
        while remaining > 0.0 {
            let wait = {
                let rate = *self.rate.lock().unwrap();
                if rate <= 0.0 {
                    return;
                }
                let mut tokens = self.tokens.lock().unwrap();
                let mut last = self.last.lock().unwrap();
                let now = Instant::now();
                let elapsed = now.duration_since(*last).as_secs_f64();
                *last = now;
                let (tokens_after, taken, wait) = bucket_step(
                    rate,
                    *tokens,
                    elapsed,
                    remaining,
                    self.burst_secs,
                    self.sleep_ms,
                );
                *tokens = tokens_after;
                remaining -= taken;
                wait
            };
            if wait > 0 {
                tokio::time::sleep(std::time::Duration::from_millis(wait.min(200))).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[tokio::test]
    async fn unlimited_is_instant() {
        let t = Throttle::new(0);
        let start = std::time::Instant::now();
        t.acquire(10_000_000).await;
        assert!(start.elapsed().as_millis() < 50);
    }

    #[tokio::test]
    async fn limited_throttles_bulk() {
        let t = Throttle::new(1_000_000);
        let start = std::time::Instant::now();
        t.acquire(2_000_000).await;
        let took = start.elapsed().as_secs_f64();
        assert!(took > 1.0, "took={took}");
        assert!(took < 4.0, "took={took}");
    }

    #[tokio::test]
    async fn small_acquire_within_burst_is_fast() {
        let t = Throttle::new(10_000_000);
        let start = std::time::Instant::now();
        t.acquire(100_000).await;
        assert!(start.elapsed().as_millis() < 100);
    }

    #[test]
    fn bucket_step_headless_decisions() {
        let step = |rate, tokens, elapsed, remaining| {
            bucket_step(rate, tokens, elapsed, remaining, BURST_SECS, SLEEP_MS)
        };
        let (tokens, taken, wait) = step(1_000.0, 0.0, 0.0, 500.0);
        assert_eq!(taken, 0.0, "零流逝空桶无币可取");
        assert_eq!(tokens, 0.0);
        assert!(wait > 0, "未取足应给出等待");
        let (tokens, taken, wait) = step(1_000.0, 500.0, 0.0, 250.0);
        assert_eq!(taken, 250.0);
        assert_eq!(tokens, 250.0);
        assert_eq!(wait, 0, "取足收束");
        let (tokens, taken, _) = step(1_000.0, 400.0, 100.0, 0.0);
        assert_eq!(tokens, 1_000.0, "钳制到 rate*BURST_SECS");
        assert_eq!(taken, 0.0, "remaining=0 不取");
        let (tokens, taken, wait) = step(2_000.0, 1_000.0, 0.0, 4_000.0);
        assert_eq!(taken, 1_000.0);
        assert_eq!(tokens, 0.0);
        assert_eq!(wait, 1_500, "deficit 3000B @ 2000B/s = 1500ms 按比例");
        let (_, _, wait) = step(1_000_000.0, 0.0, 0.0, 1.0);
        assert_eq!(wait, SLEEP_MS, "不足 1 ms 才落入防忙轮询下限");
        let (_, _, wait) = step(1_000_000.0, 0.0, 0.0, 8_192.0);
        assert_eq!(
            wait, 8,
            "8192B @ 1MiB/s = 8ms 按比例，不再被 20 ms 下限钳住"
        );
        let (_, _, wait) = step(1_000_000.0, 0.0, 0.0, 131_072.0);
        assert_eq!(
            wait, 131,
            "128 KiB chunk @ 1 MiB/s = 131 ms，限速贴住设定值"
        );
        let (_, _, wait) = step(8_388_608.0, 0.0, 0.0, 131_072.0);
        assert_eq!(wait, 16, "128 KiB chunk @ 8 MiB/s = 16 ms");
    }

    #[tokio::test]
    async fn set_rate_retargets_bucket_hot() {
        let t = Throttle::new(1_000_000);
        let start = std::time::Instant::now();
        t.acquire(300_000).await;
        assert!(start.elapsed().as_millis() < 400, "突发窗内快取");
        t.set_rate(0);
        let start = std::time::Instant::now();
        t.acquire(10_000_000).await;
        assert!(
            start.elapsed().as_millis() < 50,
            "set_rate(0) = 不限速立即放行"
        );
        let t2 = Throttle::new(0);
        t2.set_rate(1_000_000);
        let start = std::time::Instant::now();
        t2.acquire(2_000_000).await;
        let took = start.elapsed().as_secs_f64();
        assert!(took > 1.0, "0→限速热切换生效 took={took}");
        assert!(took < 4.0, "took={took}");
    }

    #[test]
    fn set_rate_never_grows_tokens_beyond_new_burst() {
        let t = Throttle::new(10_000_000);
        let rate = *t.rate.lock().unwrap();
        assert_eq!(rate, 10_000_000.0);
        t.set_rate(100);
        assert_eq!(*t.rate.lock().unwrap(), 100.0);
        let tokens = *t.tokens.lock().unwrap();
        assert!(
            tokens <= 100.0 * BURST_SECS + 0.001,
            "令牌钳到新速率突发窗内"
        );
    }

    #[tokio::test]
    async fn throttle_burst_sized_acquire_completes() {
        let t = Throttle::new(64 * 1024);
        tokio::time::timeout(Duration::from_secs(2), t.acquire(64 * 1024))
            .await
            .expect("burst-sized acquire must complete without hanging");
    }

    #[tokio::test]
    async fn throttle_zero_sized_acquire_completes() {
        let t = Throttle::new(1024);
        tokio::time::timeout(Duration::from_millis(500), t.acquire(0))
            .await
            .expect("zero-sized acquire must return immediately");
    }
}
