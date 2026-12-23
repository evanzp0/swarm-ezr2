use std::time::Duration;

use crate::model::PeerTransports;

pub const TIME_SCALE_ENV: &str = "EZR_TIME_SCALE";
pub const FAST_EXTENSION_ENV: &str = "EZR_FAST_EXTENSION";
pub const TIME_SCALE_MIN: f64 = 1.0;
pub const TIME_SCALE_MAX: f64 = 86400.0;

pub const DEFAULT_PEER_PIPELINE: usize = 64;
pub const DEFAULT_UPLOAD_SLOTS: usize = 4;
pub const DEFAULT_IDLE_EVICTION_SECS: u64 = 60;
pub const DEFAULT_CONNECT_TIMEOUT_SECS: u64 = 3;
pub const DEFAULT_HANDSHAKE_TIMEOUT_SECS: u64 = 10;
pub const DEFAULT_REQUEST_TIMEOUT_SECS: u64 = 20;
pub const DEFAULT_REQUESTS_PER_PIECE: usize = 64;
pub const DEFAULT_RECHOKE_INTERVAL_SECS: u64 = 10;
pub const DEFAULT_OPTIMISTIC_INTERVAL_SECS: u64 = 30;
pub const DEFAULT_PROGRESS_EMIT_MIN_INTERVAL_MS: u64 = 250;
pub const DEFAULT_TRACKER_NUMWANT: u32 = 200;
pub const DEFAULT_PEER_RETRY_BASE_SECS: u64 = 5;
pub const DEFAULT_PEER_RETRY_CAP_SECS: u64 = 120;
pub const DEFAULT_TRACKER_BACKOFF_START_SECS: u64 = 8;
pub const DEFAULT_TRACKER_BACKOFF_CAP_SECS: u64 = 60;
pub const DEFAULT_UDP_BASE_TIMEOUT_SECS: u64 = 15;
pub const DEFAULT_UDP_RETRIES: u32 = 3;
pub const DEFAULT_UPNP_LEASE_SECS: u32 = 7200;
pub const DEFAULT_NATPMP_LIFETIME_SECS: u32 = 7200;
pub const DEFAULT_LEECH_BAN_MINUTES: u64 = 60;

#[derive(Clone, Debug)]
pub struct BtTunables {
    pub peer_pipeline: usize,
    pub upload_slots: usize,
    pub idle_eviction_secs: u64,
    pub connect_timeout_secs: u64,
    pub handshake_timeout_secs: u64,
    pub request_timeout_secs: u64,
    pub requests_per_piece: usize,
    pub rechoke_interval_secs: u64,
    pub optimistic_interval_secs: u64,
    pub progress_emit_min_interval_ms: u64,
    pub tracker_numwant: u32,
    pub peer_retry_base_secs: u64,
    pub peer_retry_cap_secs: u64,
    pub tracker_backoff_start_secs: u64,
    pub tracker_backoff_cap_secs: u64,
    pub udp_base_timeout_secs: u64,
    pub udp_retries: u32,
    /// 反吸血封禁时长（分钟）：leech 判据命中后对端 IP 在此时长内被拒绝
    /// 入连与拨号（候选与入站臂查黑名单时自动过期解封）。
    pub leech_ban_minutes: u64,
    pub transports: PeerTransports,
    pub use_dht: bool,
    pub use_pex: bool,
    pub use_lsd: bool,
    pub super_seeding: bool,
    pub anonymous: bool,
    pub use_upnp: bool,
    pub use_natpmp: bool,
}

impl Default for BtTunables {
    fn default() -> Self {
        Self {
            peer_pipeline: DEFAULT_PEER_PIPELINE,
            upload_slots: DEFAULT_UPLOAD_SLOTS,
            idle_eviction_secs: DEFAULT_IDLE_EVICTION_SECS,
            connect_timeout_secs: DEFAULT_CONNECT_TIMEOUT_SECS,
            handshake_timeout_secs: DEFAULT_HANDSHAKE_TIMEOUT_SECS,
            request_timeout_secs: DEFAULT_REQUEST_TIMEOUT_SECS,
            requests_per_piece: DEFAULT_REQUESTS_PER_PIECE,
            rechoke_interval_secs: DEFAULT_RECHOKE_INTERVAL_SECS,
            optimistic_interval_secs: DEFAULT_OPTIMISTIC_INTERVAL_SECS,
            progress_emit_min_interval_ms: DEFAULT_PROGRESS_EMIT_MIN_INTERVAL_MS,
            tracker_numwant: DEFAULT_TRACKER_NUMWANT,
            peer_retry_base_secs: DEFAULT_PEER_RETRY_BASE_SECS,
            peer_retry_cap_secs: DEFAULT_PEER_RETRY_CAP_SECS,
            tracker_backoff_start_secs: DEFAULT_TRACKER_BACKOFF_START_SECS,
            tracker_backoff_cap_secs: DEFAULT_TRACKER_BACKOFF_CAP_SECS,
            udp_base_timeout_secs: DEFAULT_UDP_BASE_TIMEOUT_SECS,
            udp_retries: DEFAULT_UDP_RETRIES,
            leech_ban_minutes: DEFAULT_LEECH_BAN_MINUTES,
            transports: PeerTransports::default(),
            use_dht: true,
            use_pex: true,
            use_lsd: true,
            super_seeding: false,
            anonymous: false,
            use_upnp: false,
            use_natpmp: false,
        }
    }
}

#[must_use]
pub fn parse_time_scale(raw: Option<&str>) -> f64 {
    raw.and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|s| s.is_finite() && (TIME_SCALE_MIN..=TIME_SCALE_MAX).contains(s))
        .unwrap_or(1.0)
}

#[must_use]
pub fn periodic_time_scale() -> f64 {
    parse_time_scale(std::env::var(TIME_SCALE_ENV).ok().as_deref())
}

#[must_use]
pub fn scaled_periodic(secs: u64, scale: f64) -> Duration {
    Duration::from_secs_f64(secs as f64 / parse_time_scale_valid(scale))
}

#[must_use]
pub fn scaled_periodic_secs(secs: u64) -> Duration {
    scaled_periodic(secs, periodic_time_scale())
}

fn parse_time_scale_valid(scale: f64) -> f64 {
    if scale.is_finite() && (TIME_SCALE_MIN..=TIME_SCALE_MAX).contains(&scale) {
        scale
    } else {
        1.0
    }
}

#[must_use]
pub fn parse_fast_flag(raw: Option<&str>) -> bool {
    match raw {
        None => true,
        Some(v) => {
            let t = v.trim().to_ascii_lowercase();
            !matches!(t.as_str(), "0" | "false" | "off" | "no")
        }
    }
}

#[must_use]
pub fn fast_extension_enabled() -> bool {
    parse_fast_flag(std::env::var(FAST_EXTENSION_ENV).ok().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_time_scale_validates_domain_and_falls_back_to_one() {
        assert_eq!(parse_time_scale(None), 1.0);
        assert_eq!(parse_time_scale(Some("")), 1.0);
        assert_eq!(parse_time_scale(Some("abc")), 1.0);
        assert_eq!(parse_time_scale(Some("0.5")), 1.0);
        assert_eq!(parse_time_scale(Some("0")), 1.0);
        assert_eq!(parse_time_scale(Some("-3")), 1.0);
        assert_eq!(parse_time_scale(Some("inf")), 1.0);
        assert_eq!(parse_time_scale(Some("nan")), 1.0);
        assert_eq!(parse_time_scale(Some("86401")), 1.0);
        assert_eq!(parse_time_scale(Some("45")), 45.0);
        assert_eq!(parse_time_scale(Some(" 60 ")), 60.0);
        assert_eq!(parse_time_scale(Some("1e3")), 1000.0);
        assert_eq!(parse_time_scale(Some("86400")), 86400.0);
    }

    #[test]
    fn scaled_periodic_divides_thresholds_and_guards_invalid_scale() {
        assert_eq!(scaled_periodic(900, 1.0), Duration::from_secs(900));
        assert_eq!(scaled_periodic(900, 45.0), Duration::from_secs(20));
        assert_eq!(scaled_periodic(1800, 60.0), Duration::from_secs(30));
        assert_eq!(scaled_periodic(900, 0.0), Duration::from_secs(900));
        assert_eq!(scaled_periodic(900, f64::NAN), Duration::from_secs(900));
        assert_eq!(
            scaled_periodic(300, 86400.0),
            Duration::from_secs_f64(300.0 / 86400.0)
        );
    }

    #[test]
    fn parse_fast_flag_defaults_on_and_honors_off_forms() {
        assert!(parse_fast_flag(None));
        assert!(parse_fast_flag(Some("")));
        assert!(parse_fast_flag(Some("1")));
        assert!(parse_fast_flag(Some("on")));
        assert!(parse_fast_flag(Some("TRUE")));
        assert!(parse_fast_flag(Some(" garbage ")));
        assert!(!parse_fast_flag(Some("0")));
        assert!(!parse_fast_flag(Some("false")));
        assert!(!parse_fast_flag(Some("OFF")));
        assert!(!parse_fast_flag(Some(" no ")));
    }
}
