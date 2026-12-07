use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use crate::query::qget;

static ORDINALS: LazyLock<Mutex<HashMap<String, u32>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn next_ordinal(path: &str, scope: &str) -> u32 {
    let mut m = ORDINALS.lock().expect("ordinals 锁");
    let key = format!("{path}\u{0}{scope}");
    let n = m.entry(key).or_insert(0);
    *n += 1;
    *n
}

pub fn ordinal_scope(kv: &[(String, String)]) -> String {
    qget(kv, "w").unwrap_or("").to_owned()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate {
    pub from: u32,
    pub until: u32,
}

impl Gate {
    #[allow(dead_code)]
    pub fn all() -> Gate {
        Gate {
            from: 1,
            until: u32::MAX,
        }
    }
    pub fn contains(&self, ordinal: u32) -> bool {
        ordinal >= self.from && ordinal <= self.until
    }
}

fn bound(kv: &[(String, String)], key: &str, default: u32) -> u32 {
    qget(kv, key)
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(default)
}

pub fn gate(kv: &[(String, String)], from_key: &str, until_key: &str) -> Gate {
    Gate {
        from: bound(kv, from_key, 1),
        until: bound(kv, until_key, u32::MAX),
    }
}

pub fn fail_gate(kv: &[(String, String)]) -> Gate {
    gate(kv, "fail_from", "fail_until")
}

pub fn stall_gate(kv: &[(String, String)]) -> Gate {
    gate(kv, "stall_from", "stall_until")
}

pub fn slow_gate(kv: &[(String, String)]) -> Gate {
    gate(kv, "slow_from", "slow_until")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query::kv_pairs as kv;

    #[test]
    fn gate_window_defaults_and_parse() {
        assert_eq!(fail_gate(&kv(&[])), Gate::all());
        assert_eq!(fail_gate(&kv(&[("zz", "1")])), Gate::all());
        assert_eq!(
            fail_gate(&kv(&[("fail_from", "3"), ("fail_until", "4")])),
            Gate { from: 3, until: 4 }
        );
        assert_eq!(
            fail_gate(&kv(&[("fail_from", "zz")])),
            Gate {
                from: 1,
                until: u32::MAX
            }
        );
        assert_eq!(
            gate(&kv(&[("stall_until", "2")]), "stall_from", "stall_until"),
            Gate { from: 1, until: 2 }
        );
    }

    #[test]
    fn gate_contains_boundaries() {
        let g = Gate { from: 3, until: 4 };
        assert!(!g.contains(1));
        assert!(!g.contains(2));
        assert!(g.contains(3));
        assert!(g.contains(4));
        assert!(!g.contains(5));
        assert!(Gate::all().contains(1));
        assert!(Gate::all().contains(999_999));
    }

    #[test]
    fn next_ordinal_counts_per_path_and_scope() {
        let a = format!("/gate-test-a-{}.bin", std::process::id());
        let b = format!("/gate-test-b-{}.bin", std::process::id());
        assert_eq!(next_ordinal(&a, ""), 1);
        assert_eq!(next_ordinal(&a, ""), 2);
        assert_eq!(next_ordinal(&b, ""), 1);
        assert_eq!(next_ordinal(&a, ""), 3);
        assert_eq!(next_ordinal(&a, "w2"), 1, "窗口域独立计数");
        assert_eq!(next_ordinal(&a, "w2"), 2);
        assert_eq!(next_ordinal(&a, ""), 4);
    }
}
