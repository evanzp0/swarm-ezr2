use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use super::*;
use crate::engine::planner::WorkerId;

pub(super) struct Pace {
    pub(super) started: Instant,
    pub(super) received: u64,
    pub(super) on_disk: Duration,
}

impl Pace {
    pub(super) fn new() -> Self {
        Pace {
            started: Instant::now(),
            received: 0,
            on_disk: Duration::ZERO,
        }
    }

    pub(super) fn on_net(&self) -> Duration {
        self.started.elapsed().saturating_sub(self.on_disk)
    }

    pub(super) fn net_speed(&self) -> u64 {
        rate(self.received, self.on_net())
    }

    pub(super) fn waited(&mut self, hub: &Hub, d: Duration) {
        self.on_disk += d;
        if d >= DISK_HELD {
            *hub.disk_held.lock().expect("disk_held 锁") = Some(Instant::now());
        }
    }
}

pub(super) fn rate(bytes: u64, d: Duration) -> u64 {
    let secs = d.as_secs_f64();
    if secs > 0.0 {
        (bytes as f64 / secs) as u64
    } else {
        u64::MAX
    }
}

pub(super) fn note_best(hub: &Hub, pace: &Pace) {
    if let Some(speed) = yardstick(pace.received, pace.started.elapsed()) {
        hub.best_speed.fetch_max(speed, Ordering::Relaxed);
    }
    note_link(hub);
}

#[derive(Debug, Default)]
pub(super) struct LinkMeter {
    pub(super) since: Option<(Instant, u64)>,
    pub(super) best: u64,
}

pub(super) fn note_link(hub: &Hub) {
    let now = Instant::now();
    let total = hub.received.load(Ordering::Relaxed);
    let held = *hub.disk_held.lock().expect("disk_held 锁");
    let mut m = hub.link.lock().expect("link 锁");
    let Some((since, then)) = m.since else {
        m.since = Some((now, total));
        return;
    };
    let took = now.saturating_duration_since(since);
    if took < LINK_WINDOW {
        return;
    }
    let disk = held.is_some_and(|t| now.saturating_duration_since(t) < took + LINK_WINDOW);
    if !disk {
        m.best = m.best.max(rate(total.saturating_sub(then), took));
    }
    m.since = Some((now, total));
}

pub(super) fn shed_bar(one: u64, link: u64, receiving: usize) -> u64 {
    if link == 0 {
        return one;
    }
    one.min(link.max(one) / receiving.max(1) as u64)
}

pub(super) fn yardstick(received: u64, elapsed: Duration) -> Option<u64> {
    (received >= 256 * 1024 && elapsed >= BEST_AFTER).then(|| rate(received, elapsed))
}

pub(super) fn should_shed(hub: &Hub, id: WorkerId, pace: &Pace, at: u64) -> bool {
    if hub.task_dl.get().is_some() || hub.global_dl.get().is_some() {
        return false;
    }
    let held = hub
        .disk_held
        .lock()
        .expect("disk_held 锁")
        .map(|t| t.elapsed());
    let one = hub.best_speed.load(Ordering::Relaxed);
    let link = hub.link.lock().expect("link 锁").best;
    let (left, receiving) =
        hub.with_planner(|p| (p.room(id, at).unwrap_or(0), p.receiving_workers()));
    too_slow(
        pace.net_speed(),
        pace.on_net(),
        shed_bar(one, link, receiving),
        left,
        held,
    )
}

pub(super) fn too_slow(
    speed: u64,
    on_net: Duration,
    best: u64,
    left: u64,
    held: Option<Duration>,
) -> bool {
    if on_net < SHED_GRACE || held.is_some_and(|ago| ago < SHED_GRACE) {
        return false;
    }
    speed.saturating_mul(SHED_RATIO) < best
        && left as f64 / speed.max(1) as f64 > SHED_LEFT.as_secs_f64()
}
