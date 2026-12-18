pub mod dht;
pub mod engine;
pub mod lsd;
pub mod metasession;
pub mod qbt;
pub use libtorrent::{magnet_uri as magnet, torrent_info as metainfo, tracker};

use crate::model::BtFile;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BtTaskCmd {
    Pause,
    Cancel,
    StopSeed,
    Disconnect(usize),
    UpdateTrackers(Vec<String>),
    SeedPeers(Vec<tracker::PeerAddr>),
    SetSuperSeeding(bool),
    Reconfigure {
        concurrency: usize,
        files: Vec<BtFile>,
        proxy_endpoint: Option<crate::model::ProxyEndpoint>,
        max_download_speed: u64,
        max_upload_speed: u64,
        sequential: bool,
    },
}
