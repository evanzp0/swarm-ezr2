use crate::torrent_info::TorrentMeta;

#[derive(Clone, Debug, PartialEq)]
pub enum Alert {
    TorrentAdded {
        infohash: [u8; 20],
        name: String,
    },
    TorrentRemoved {
        infohash: [u8; 20],
    },
    MetadataReceived {
        infohash: [u8; 20],
        meta: TorrentMeta,
    },
    MetadataProgress {
        infohash: [u8; 20],
        conns: usize,
        pieces: usize,
        total: usize,
    },
    TorrentFinished {
        infohash: [u8; 20],
        total: u64,
    },
    TorrentChecked {
        infohash: [u8; 20],
        ok: usize,
        total: usize,
        seeding: bool,
    },
    SaveResumeData {
        infohash: [u8; 20],
        resume: crate::resume_data::ResumeData,
    },
    TrackerReply {
        infohash: [u8; 20],
        url: String,
        peers: usize,
        seeds: usize,
        leechs: usize,
        next_in_secs: u64,
    },
    TrackerFail {
        infohash: [u8; 20],
        url: String,
        reason: String,
    },
    PeerConnect {
        infohash: [u8; 20],
        addr: String,
    },
    PeerDisconnect {
        infohash: [u8; 20],
        addr: String,
    },
    PeerBanned {
        infohash: [u8; 20],
        addr: String,
        reason: String,
    },
    TorrentPaused {
        infohash: [u8; 20],
        downloaded: u64,
    },
    TorrentStopped {
        infohash: [u8; 20],
        downloaded: u64,
    },
    TorrentError {
        infohash: [u8; 20],
        reason: String,
    },
    ListenSucceeded {
        port: u16,
    },
    SessionShutdown,
}

impl Alert {
    pub fn infohash(&self) -> Option<[u8; 20]> {
        match self {
            Alert::TorrentAdded { infohash, .. }
            | Alert::TorrentRemoved { infohash }
            | Alert::MetadataReceived { infohash, .. }
            | Alert::MetadataProgress { infohash, .. }
            | Alert::TorrentFinished { infohash, .. }
            | Alert::TorrentChecked { infohash, .. }
            | Alert::SaveResumeData { infohash, .. }
            | Alert::TrackerReply { infohash, .. }
            | Alert::TrackerFail { infohash, .. }
            | Alert::PeerConnect { infohash, .. }
            | Alert::PeerDisconnect { infohash, .. }
            | Alert::PeerBanned { infohash, .. }
            | Alert::TorrentPaused { infohash, .. }
            | Alert::TorrentStopped { infohash, .. }
            | Alert::TorrentError { infohash, .. } => Some(*infohash),
            Alert::ListenSucceeded { .. } | Alert::SessionShutdown => None,
        }
    }

    pub fn banned_peer(&self) -> Option<(std::net::IpAddr, String)> {
        match self {
            Alert::PeerBanned { addr, reason, .. } => {
                let host = if let Some(rest) = addr.strip_prefix('[') {
                    rest.split_once(']')?.0
                } else {
                    addr.rsplit_once(':')?.0
                };
                Some((host.parse().ok()?, reason.clone()))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infohash_accessor_covers_variants() {
        let a = Alert::TorrentFinished {
            infohash: [1; 20],
            total: 9,
        };
        assert_eq!(a.infohash(), Some([1; 20]));
        let b = Alert::ListenSucceeded { port: 6881 };
        assert_eq!(b.infohash(), None);
        let c = Alert::SessionShutdown;
        assert_eq!(c.infohash(), None);
    }
}
