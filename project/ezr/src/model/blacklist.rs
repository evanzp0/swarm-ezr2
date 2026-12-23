use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlacklistEntry {
    pub ip: String,
    pub reason: String,
    pub banned_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<u64>,
}

pub fn load(path: &Path) -> (Vec<BlacklistEntry>, Option<String>) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return (Vec::new(), None);
    };
    if text.trim().is_empty() {
        return (Vec::new(), None);
    }
    let parsed: Result<Vec<BlacklistEntry>, _> = serde_yaml::from_str(&text);
    match parsed {
        Ok(entries) => {
            let now = unix_now();
            let valid: Vec<BlacklistEntry> = entries
                .into_iter()
                .filter(|e| e.ip.parse::<std::net::IpAddr>().is_ok())
                .filter(|e| e.expires_at.is_none_or(|u| u > now))
                .collect();
            (valid, None)
        }
        Err(_) => (
            Vec::new(),
            Some(format!(
                "黑名单文件无法解析（{}），已按空名单启动",
                path.display()
            )),
        ),
    }
}

pub fn record_with(path: &Path, ip: std::net::IpAddr, reason: &str, expires_at: Option<u64>) {
    let (mut entries, _) = load(path);
    if entries
        .iter()
        .any(|e| e.ip.parse::<std::net::IpAddr>().ok() == Some(ip))
    {
        return;
    }
    entries.push(BlacklistEntry {
        ip: ip.to_string(),
        reason: reason.to_string(),
        banned_at: unix_now(),
        expires_at,
    });
    let body = match serde_yaml::to_string(&entries) {
        Ok(s) => s,
        Err(_) => return,
    };
    let tmp = path.with_extension("yaml.tmp");
    if std::fs::write(&tmp, body).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_path(tag: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("ezr-blacklist-test-{}-{tag}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        dir.join("blacklist.yaml")
    }

    #[test]
    fn missing_file_loads_empty_without_warning() {
        let p = tmp_path("missing");
        let _ = std::fs::remove_file(&p);
        let (entries, warn) = load(&p);
        assert!(entries.is_empty());
        assert!(warn.is_none());
    }

    #[test]
    fn round_trip_record_and_load() {
        let p = tmp_path("roundtrip");
        let _ = std::fs::remove_file(&p);
        let ip: std::net::IpAddr = "192.0.2.7".parse().unwrap();
        record_with(&p, ip, "leech", None);
        record_with(&p, ip, "leech", None);
        let ip2: std::net::IpAddr = "192.0.2.8".parse().unwrap();
        record_with(&p, ip2, "protocol", None);
        let (entries, warn) = load(&p);
        assert!(warn.is_none());
        assert_eq!(entries.len(), 2, "同 IP 重复封禁不重复记条目");
        assert_eq!(entries[0].ip, "192.0.2.7");
        assert_eq!(entries[0].reason, "leech");
        assert_eq!(entries[1].reason, "protocol");
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
    }

    #[test]
    fn corrupt_file_loads_empty_with_warning() {
        let p = tmp_path("corrupt");
        std::fs::write(&p, "[not yaml ===").unwrap();
        let (entries, warn) = load(&p);
        assert!(entries.is_empty());
        assert!(warn.is_some(), "损坏文件应给出警告文本");
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
    }

    #[test]
    fn entries_with_invalid_ip_are_skipped() {
        let p = tmp_path("badip");
        std::fs::write(&p, "- ip: not-an-ip\n  reason: leech\n  banned_at: 1\n").unwrap();
        let (entries, warn) = load(&p);
        assert!(entries.is_empty(), "非法 IP 条目不进名单");
        assert!(warn.is_none(), "单条非法 IP 不算文件损坏");
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
    }

    #[test]
    fn delete_entry_and_reload_unbans() {
        let p = tmp_path("unban");
        let _ = std::fs::remove_file(&p);
        record_with(&p, "192.0.2.9".parse().unwrap(), "manual", None);
        let body = std::fs::read_to_string(&p).unwrap();
        let kept: Vec<&str> = body.lines().filter(|l| !l.contains("192.0.2.9")).collect();
        let has_entry = kept.iter().any(|l| l.trim_start().starts_with('-'));
        std::fs::write(
            &p,
            if has_entry {
                kept.join("\n")
            } else {
                String::new()
            },
        )
        .unwrap();
        let (entries, warn) = load(&p);
        assert!(warn.is_none(), "删空后的文件按空名单解析: {warn:?}");
        assert!(entries.is_empty(), "手工删除条目后重启 = 解封");
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
    }

    #[test]
    fn temporary_ban_round_trips_expiry_and_permanent_stays() {
        let p = tmp_path("expiry");
        let _ = std::fs::remove_file(&p);
        let ip1: std::net::IpAddr = "192.0.2.11".parse().unwrap();
        let ip2: std::net::IpAddr = "192.0.2.12".parse().unwrap();
        let until = unix_now() + 3600;
        record_with(&p, ip1, "leech", Some(until));
        record_with(&p, ip2, "protocol", None);
        let (entries, warn) = load(&p);
        assert!(warn.is_none());
        assert_eq!(entries.len(), 2);
        let leech = entries.iter().find(|e| e.reason == "leech").unwrap();
        let proto = entries.iter().find(|e| e.reason == "protocol").unwrap();
        assert_eq!(leech.expires_at, Some(until), "限时封禁过期时间落盘");
        assert_eq!(proto.expires_at, None, "永久封禁无过期字段");
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
    }

    #[test]
    fn expired_entries_are_filtered_on_load() {
        let p = tmp_path("stale");
        let past = unix_now().saturating_sub(120);
        let future = unix_now() + 600;
        std::fs::write(
            &p,
            format!(
                "- ip: 192.0.2.21\n  reason: leech\n  banned_at: {past}\n  expires_at: {past}\n- ip: 192.0.2.22\n  reason: leech\n  banned_at: 1\n  expires_at: {future}\n- ip: 192.0.2.23\n  reason: protocol\n  banned_at: 1\n"
            ),
        )
        .unwrap();
        let (entries, warn) = load(&p);
        assert!(warn.is_none());
        let ips: Vec<&str> = entries.iter().map(|e| e.ip.as_str()).collect();
        assert!(
            !ips.contains(&"192.0.2.21"),
            "已过期条目载入即剔除: {ips:?}"
        );
        assert!(ips.contains(&"192.0.2.22"), "未过期限时条目保留");
        assert!(ips.contains(&"192.0.2.23"), "永久条目保留");
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
    }
}
