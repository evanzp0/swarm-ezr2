use serde::{Deserialize, Serialize};

use crate::metainfo::is_pad_path;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BtFile {
    pub path: String,
    pub size: u64,
    pub selected: bool,
}

impl BtFile {
    #[must_use]
    pub fn is_pad_file(&self) -> bool {
        is_pad_path(&self.path)
    }
}

pub fn covered_pieces_of(files: &[BtFile], piece_length: u32) -> Vec<u32> {
    let pl = u64::from(piece_length).max(1);
    let mut acc = 0u64;
    let mut set = std::collections::BTreeSet::new();
    for f in files {
        if (f.selected || f.is_pad_file()) && f.size > 0 {
            let first = acc / pl;
            let last = (acc + f.size - 1) / pl;
            for p in first..=last {
                set.insert(p as u32);
            }
        }
        acc += f.size;
    }
    set.into_iter().collect()
}

pub fn covered_pieces_of_v2(files: &[BtFile], piece_length: u32) -> Vec<u32> {
    let pl = u64::from(piece_length).max(1);
    let mut acc = 0u64;
    let mut set = std::collections::BTreeSet::new();
    for f in files {
        if f.selected && f.size > 0 {
            let first = acc / pl;
            let last = (acc + f.size - 1) / pl;
            for p in first..=last {
                set.insert(p as u32);
            }
            acc = (acc + f.size).div_ceil(pl) * pl;
        }
    }
    set.into_iter().collect()
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TrackerUrl {
    Http(String),
    Ws(String),
    Udp(String),
}

impl TrackerUrl {
    #[must_use]
    pub fn parse(s: &str) -> Option<TrackerUrl> {
        let lower = s.to_ascii_lowercase();
        let rest = lower
            .strip_prefix("https://")
            .or_else(|| lower.strip_prefix("http://"))
            .or_else(|| lower.strip_prefix("wss://"))
            .or_else(|| lower.strip_prefix("ws://"))
            .or_else(|| lower.strip_prefix("udp://"))?;
        if rest.is_empty() {
            return None;
        }
        if lower.starts_with("udp://") {
            udp_host_port(s)?;
            Some(TrackerUrl::Udp(s.to_string()))
        } else if lower.starts_with("ws://") || lower.starts_with("wss://") {
            Some(TrackerUrl::Ws(s.to_string()))
        } else {
            Some(TrackerUrl::Http(s.to_string()))
        }
    }
}

pub fn udp_host_port(url: &str) -> Option<(String, u16)> {
    const SCHEME: &str = "udp://";
    if !url
        .get(..SCHEME.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(SCHEME))
    {
        return None;
    }
    let authority = url[SCHEME.len()..].split(['/', '?']).next()?;
    if authority.is_empty() {
        return None;
    }
    let (host, port_str) = if let Some(bracketed) = authority.strip_prefix('[') {
        let close = bracketed.find(']')?;
        let after = &bracketed[close + 1..];
        (&bracketed[..close], after.strip_prefix(':')?)
    } else {
        let colon = authority.rfind(':')?;
        (&authority[..colon], &authority[colon + 1..])
    };
    if host.is_empty() {
        return None;
    }
    let port: u16 = port_str.parse().ok()?;
    if port == 0 {
        return None;
    }
    Some((host.to_string(), port))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PeerTransport {
    Tcp,
    Utp,
    WebRtc,
}

impl PeerTransport {
    #[must_use]
    pub fn parse(s: &str) -> Option<PeerTransport> {
        let lower = s.trim().to_ascii_lowercase();
        match lower.as_str() {
            "tcp" => Some(PeerTransport::Tcp),
            "utp" | "µtp" => Some(PeerTransport::Utp),
            "webrtc" => Some(PeerTransport::WebRtc),
            _ => None,
        }
    }

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            PeerTransport::Tcp => "TCP",
            PeerTransport::Utp => "uTP",
            PeerTransport::WebRtc => "WebRTC",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeerTransports {
    pub tcp: bool,
    pub utp: bool,
    pub webrtc: bool,
}

impl Default for PeerTransports {
    fn default() -> Self {
        Self {
            tcp: true,
            utp: true,
            webrtc: true,
        }
    }
}

impl PeerTransports {
    #[must_use]
    pub fn allows(self, t: PeerTransport) -> bool {
        match t {
            PeerTransport::Tcp => self.tcp,
            PeerTransport::Utp => self.utp,
            PeerTransport::WebRtc => self.webrtc,
        }
    }
}
