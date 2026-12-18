use crate::model::PeerTransports;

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
