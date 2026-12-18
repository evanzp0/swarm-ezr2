pub mod engine;

#[cfg(test)]
pub use libtorrent::bencode;
pub use libtorrent::{
    dht, holepunch, lsd, magnet, metainfo, metasession, natpmp, peer, peer_id, pieces, superseed,
    tracker, webrtc, BtError, REQUEST_BLOCK_LEN,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BtTaskCmd {
    Pause,
    Cancel,
    StopSeed,
    Disconnect(usize),
    UpdateTrackers(Vec<String>),
    SeedPeers(Vec<libtorrent::tracker::PeerAddr>),
    Reconfigure {
        concurrency: usize,
        files: Vec<crate::model::BtFile>,
        proxy_endpoint: Option<crate::model::ProxyEndpoint>,
        max_download_speed: u64,
        max_upload_speed: u64,
        sequential: bool,
    },
}
