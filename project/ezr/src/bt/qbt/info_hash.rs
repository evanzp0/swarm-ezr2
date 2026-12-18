use libtorrent::info_hash::InfoHash as LtInfoHash;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InfoHash {
    pub v1: [u8; 20],
}

impl InfoHash {
    pub fn from_v1(raw: [u8; 20]) -> InfoHash {
        InfoHash { v1: raw }
    }

    pub fn from_lt(h: LtInfoHash) -> InfoHash {
        InfoHash { v1: h.0 }
    }

    pub fn to_lt(self) -> LtInfoHash {
        LtInfoHash(self.v1)
    }

    pub fn to_hex(self) -> String {
        LtInfoHash(self.v1).to_hex()
    }

    pub fn from_hex(hex: &str) -> Option<InfoHash> {
        LtInfoHash::from_hex(hex).map(InfoHash::from_lt)
    }

    pub fn from_magnet(uri: &str) -> Option<InfoHash> {
        match libtorrent::magnet_uri::parse(uri) {
            libtorrent::magnet_uri::MagnetParse::Valid(link) => Some(InfoHash { v1: link.btih }),
            libtorrent::magnet_uri::MagnetParse::Invalid => None,
        }
    }

    pub fn to_string(self) -> String {
        self.to_hex()
    }
}

#[derive(Clone, Debug)]
pub struct PeerInfo {
    pub addr: String,
    pub client: String,
    pub progress: f64,
    pub down_speed: f64,
    pub up_speed: f64,
    pub downloaded: u64,
    pub uploaded: u64,
    pub relevance: f64,
    pub flags: String,
    pub is_seed: bool,
}

impl PeerInfo {
    pub fn from_lt(stat: &libtorrent::torrent::PeerStat) -> PeerInfo {
        PeerInfo {
            addr: stat.addr.clone(),
            client: stat.client.clone(),
            progress: stat.relevance,
            down_speed: stat.down_speed,
            up_speed: stat.up_speed,
            downloaded: stat.cum_down,
            uploaded: stat.cum_up,
            relevance: stat.relevance,
            flags: stat.flags.clone(),
            is_seed: stat.seeder,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infohash_round_trip_through_lt_and_hex() {
        let raw = [9u8; 20];
        let h = InfoHash::from_v1(raw);
        assert_eq!(h.to_lt(), LtInfoHash(raw));
        assert_eq!(InfoHash::from_hex(&h.to_hex()), Some(h));
    }

    #[test]
    fn infohash_from_magnet_uri() {
        let hex = LtInfoHash([3u8; 20]).to_hex();
        let uri = format!("magnet:?xt=urn:btih:{hex}&dn=name");
        assert_eq!(InfoHash::from_magnet(&uri), Some(InfoHash { v1: [3; 20] }));
        assert_eq!(InfoHash::from_magnet("http://nope"), None);
    }

    #[test]
    fn peer_info_maps_lt_stat() {
        let stat = libtorrent::torrent::PeerStat {
            id: 1,
            addr: "127.0.0.1:60000".into(),
            client: "libtorrent/2.1.3.0".into(),
            down_speed: 10.0,
            cum_down: 100,
            up_speed: 20.0,
            cum_up: 200,
            seeder: true,
            flags: "KU".into(),
            relevance: 0.5,
        };
        let info = PeerInfo::from_lt(&stat);
        assert_eq!(info.client, "libtorrent/2.1.3.0");
        assert!(info.is_seed);
        assert_eq!(info.uploaded, 200);
    }
}
