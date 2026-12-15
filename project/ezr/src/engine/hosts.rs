use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub(crate) const DECAY: Duration = Duration::from_secs(10 * 60);
const NEEDED: u32 = 2;

#[derive(Debug, Default)]
pub(crate) struct HostLimits {
    hosts: Mutex<HashMap<String, Learned>>,
}

#[derive(Debug, Clone, Copy)]
struct Learned {
    cap: u32,
    seen: u32,
    at: Instant,
}

impl HostLimits {
    pub(crate) fn cap(&self, host: &str) -> Option<u32> {
        let mut hosts = self.hosts.lock().expect("hosts 锁");
        match hosts.get(host) {
            Some(l) if l.at.elapsed() >= DECAY => {
                hosts.remove(host);
                None
            }
            Some(l) if l.seen >= NEEDED => Some(l.cap),
            _ => None,
        }
    }

    pub(crate) fn refused(&self, host: &str, working: u32) -> Option<u32> {
        let working = working.max(1);
        let mut hosts = self.hosts.lock().expect("hosts 锁");
        let l = hosts.entry(host.to_owned()).or_insert(Learned {
            cap: working,
            seen: 0,
            at: Instant::now(),
        });
        if l.at.elapsed() >= DECAY {
            *l = Learned {
                cap: working,
                seen: 0,
                at: Instant::now(),
            };
        }
        l.cap = l.cap.max(working);
        l.seen += 1;
        l.at = Instant::now();
        (l.seen >= NEEDED).then_some(l.cap)
    }

    pub(crate) fn working(&self, host: &str, working: u32) {
        let mut hosts = self.hosts.lock().expect("hosts 锁");
        if let Some(l) = hosts.get_mut(host) {
            if working > l.cap {
                l.cap = working;
            }
        }
    }

    /// 学习表面（FR-05-07 事件文案/UI 展示归批次 4）。
    #[cfg(test)]
    pub(crate) fn learned(&self) -> Vec<(String, u32)> {
        let hosts = self.hosts.lock().expect("hosts 锁");
        let mut v: Vec<(String, u32)> = hosts
            .iter()
            .filter(|(_, l)| l.seen >= NEEDED && l.at.elapsed() < DECAY)
            .map(|(h, l)| (h.clone(), l.cap))
            .collect();
        v.sort();
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refusals_teach_the_most_that_worked() {
        let h = HostLimits::default();
        assert_eq!(h.refused("x.org", 1), None, "one refusal can be a hiccup");
        assert_eq!(h.cap("x.org"), None);
        assert_eq!(h.refused("x.org", 2), Some(2));
        assert_eq!(h.refused("x.org", 1), Some(2));
        assert_eq!(h.cap("x.org"), Some(2));
        h.working("x.org", 3);
        h.working("x.org", 1);
        assert_eq!(h.cap("x.org"), Some(3));
        h.working("y.org", 5);
        assert_eq!(h.cap("y.org"), None, "nothing refused there: no cap");
        assert_eq!(h.cap("other.org"), None);
        assert_eq!(h.learned(), vec![("x.org".to_owned(), 3)]);
    }

    #[test]
    fn learned_cap_decays_after_ten_minutes() {
        let h = HostLimits::default();
        assert_eq!(h.refused("d.org", 2), None, "one refusal can be a hiccup");
        assert_eq!(h.refused("d.org", 2), Some(2));
        assert_eq!(h.cap("d.org"), Some(2));
        {
            let mut hosts = h.hosts.lock().expect("hosts 锁");
            let l = hosts.get_mut("d.org").expect("learned entry");
            l.at -= DECAY;
        }
        assert_eq!(h.cap("d.org"), None, "decayed entries are forgotten");
        assert!(h.learned().is_empty());
    }

    #[test]
    fn hardening_decay_window_spans_at_least_two_minutes() {
        let h = HostLimits::default();
        assert_eq!(h.refused("w.org", 2), None, "one refusal can be a hiccup");
        assert_eq!(h.refused("w.org", 2), Some(2));
        assert_eq!(h.cap("w.org"), Some(2));
        {
            let mut hosts = h.hosts.lock().expect("hosts 锁");
            let l = hosts.get_mut("w.org").expect("learned entry");
            l.at -= Duration::from_secs(100);
        }
        assert_eq!(
            h.cap("w.org"),
            Some(2),
            "100s 后仍在衰减窗内（钉住 10 分钟窗，防 70s 短窗回归）"
        );
        assert_eq!(
            h.learned(),
            vec![("w.org".to_owned(), 2)],
            "learned 视图同窗约束"
        );
    }

    #[test]
    fn stale_observation_resets_the_learning() {
        let h = HostLimits::default();
        assert_eq!(h.refused("s.org", 3), None);
        assert_eq!(h.refused("s.org", 3), Some(3));
        {
            let mut hosts = h.hosts.lock().expect("hosts 锁");
            let l = hosts.get_mut("s.org").expect("learned entry");
            l.at -= DECAY;
        }
        assert_eq!(h.refused("s.org", 1), None, "stale: the count restarts");
        assert_eq!(
            h.refused("s.org", 2),
            Some(2),
            "fresh: two observations hold"
        );
        assert_eq!(h.cap("s.org"), Some(2));
    }
}
