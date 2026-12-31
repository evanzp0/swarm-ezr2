#![allow(missing_docs)]
#![allow(clippy::multiple_crate_versions)]
#![allow(clippy::pedantic)]
#![allow(clippy::nursery)]
#![allow(
    clippy::cognitive_complexity,
    clippy::too_many_lines,
    clippy::too_many_arguments
)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]
#![allow(dead_code)]
#![allow(clippy::duplicate_mod)]
#![allow(unused_imports)]
#[path = "../../src/engine/limiter.rs"]
mod limiter;
#[path = "../../libtorrent/src/throttle.rs"]
mod throttle;

use std::future::Future;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use limiter::Limiter;
use throttle::Throttle;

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

#[tokio::test(start_paused = true)]
async fn limiter_bucket_cap_is_rate_times_burst() {
    let l = Limiter::new(Some(1024));
    tokio::time::advance(Duration::from_millis(1100)).await;
    let mut p = std::pin::pin!(l.acquire(1025));
    let mut cx = Context::from_waker(Waker::noop());
    assert!(
        p.as_mut().poll(&mut cx).is_pending(),
        "one byte over the burst cap must leave debt even after a long idle refill"
    );
}

#[tokio::test(start_paused = true)]
async fn limiter_refund_at_unlimited_does_not_credit_next_limited_era() {
    let l = Limiter::new(None);
    l.acquire(1000).await;
    l.refund(500);
    l.set(Some(1024));
    let mut p = std::pin::pin!(l.acquire(1024));
    let mut cx = Context::from_waker(Waker::noop());
    assert!(p.as_mut().poll(&mut cx).is_pending());
    tokio::time::advance(Duration::from_millis(600)).await;
    assert!(
        p.as_mut().poll(&mut cx).is_pending(),
        "unlimited-era refund must not shrink the next era's full-second debt"
    );
}

#[tokio::test(start_paused = true)]
async fn limiter_refund_credits_bucket_for_next_take() {
    let l = Limiter::new(Some(1024));
    l.set(None);
    l.set(Some(1024));
    l.refund(1024);
    let t = tokio::time::Instant::now();
    l.acquire(2048).await;
    let ms = t.elapsed().as_millis();
    assert!(
        (1000..=1100).contains(&ms),
        "refunded tokens must fund the first half of the next take: {ms} ms"
    );
}

#[tokio::test(start_paused = true)]
async fn limiter_refund_is_a_noop_when_rate_is_zero_and_limit_never_lapsed() {
    let l = Limiter::new(Some(1024));
    l.acquire(1024).await;
    l.set(None);
    l.refund(1024);
    let t = tokio::time::Instant::now();
    l.set(Some(1024));
    l.acquire(2048).await;
    let ms = t.elapsed().as_millis();
    assert!(
        (2000..=2100).contains(&ms),
        "refund while unlimited must not leak credit across the era reset: {ms} ms"
    );
}
