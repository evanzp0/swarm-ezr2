use std::net::{IpAddr, Ipv4Addr};

use crate::bencode::decode;
pub use crate::info_hash::hex_lower;

pub const METADATA_PIECE_LEN: usize = 16 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeerAddr {
    pub ip: IpAddr,
    pub port: u16,
}

impl std::fmt::Display for PeerAddr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.ip, self.port)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnnounceEvent {
    None,
    Started,
    Completed,
    Stopped,
    Paused,
}

pub fn event_string(e: AnnounceEvent) -> Option<&'static str> {
    match e {
        AnnounceEvent::None => None,
        AnnounceEvent::Started => Some("started"),
        AnnounceEvent::Completed => Some("completed"),
        AnnounceEvent::Stopped => Some("stopped"),
        AnnounceEvent::Paused => Some("paused"),
    }
}

#[derive(Clone, Debug)]
pub struct AnnounceRequest {
    pub info_hash: [u8; 20],
    pub peer_id: [u8; 20],
    pub listen_port: u16,
    pub uploaded: u64,
    pub downloaded: u64,
    pub left: u64,
    pub corrupt: u64,
    pub key: u32,
    pub event: AnnounceEvent,
    pub num_want: i32,
}

pub fn escape_string(s: &[u8]) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(*b));
        } else {
            out.push('%');
            out.push(char::from_digit((b >> 4) as u32, 16).unwrap());
            out.push(char::from_digit((b & 0xf) as u32, 16).unwrap());
        }
    }
    out
}

pub fn build_http_announce_url(tracker: &str, req: &AnnounceRequest) -> String {
    let sep = if tracker.contains('?') { '&' } else { '?' };
    let mut url = format!(
        "{sep}info_hash={}&peer_id={}&port={}&uploaded={}&downloaded={}&left={}&corrupt={}&key={:08x}",
        escape_string(&req.info_hash),
        escape_string(&req.peer_id),
        req.listen_port,
        req.uploaded,
        req.downloaded,
        req.left,
        req.corrupt,
        req.key,
    );
    if let Some(ev) = event_string(req.event) {
        url.push_str("&event=");
        url.push_str(ev);
    }
    url.push_str(&format!("&numwant={}&compact=1&no_peer_id=1", req.num_want));
    url
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackerResponse {
    pub interval: u32,
    pub min_interval: Option<u32>,
    pub complete: u32,
    pub incomplete: u32,
    pub peers: Vec<PeerAddr>,
    pub failure_reason: Option<String>,
    pub tracker_id: Option<String>,
}

impl TrackerResponse {
    pub fn failure(reason: &str) -> TrackerResponse {
        TrackerResponse {
            interval: 0,
            min_interval: None,
            complete: 0,
            incomplete: 0,
            peers: Vec::new(),
            failure_reason: Some(reason.to_string()),
            tracker_id: None,
        }
    }
}

pub fn compact_peers_ipv4(bytes: &[u8]) -> Vec<PeerAddr> {
    bytes
        .chunks_exact(6)
        .map(|c| PeerAddr {
            ip: IpAddr::V4(Ipv4Addr::new(c[0], c[1], c[2], c[3])),
            port: u16::from_be_bytes([c[4], c[5]]),
        })
        .collect()
}

pub fn compact_peers_ipv6(bytes: &[u8]) -> Vec<PeerAddr> {
    bytes
        .chunks_exact(18)
        .map(|c| {
            let octets: [u8; 16] = c[0..16].try_into().expect("chunks_exact 定长");
            PeerAddr {
                ip: IpAddr::V6(std::net::Ipv6Addr::from(octets)),
                port: u16::from_be_bytes([c[16], c[17]]),
            }
        })
        .collect()
}

pub fn parse_tracker_response(body: &[u8]) -> TrackerResponse {
    let Ok(root) = decode(body) else {
        return TrackerResponse::failure("tracker 响应非 bencode");
    };
    if let Some(reason) = root.get("failure reason").and_then(|v| v.as_str_lossy()) {
        return TrackerResponse::failure(&reason);
    }
    let peers = if let Some(compact) = root.get("peers").and_then(|v| v.as_str_bytes()) {
        compact_peers_ipv4(compact)
    } else if let Some(list) = root.get("peers").and_then(|v| v.as_list()) {
        list.iter()
            .filter_map(|p| {
                let ip = p.get("ip")?.as_str_lossy()?;
                let port = p.get("port")?.as_int()?;
                let port = u16::try_from(port).ok()?;
                let ip: IpAddr = ip.parse().ok()?;
                Some(PeerAddr { ip, port })
            })
            .collect()
    } else {
        Vec::new()
    };
    let mut peers = peers;
    if let Some(compact6) = root.get("peers6").and_then(|v| v.as_str_bytes()) {
        for peer in compact_peers_ipv6(compact6) {
            if !peers.contains(&peer) {
                peers.push(peer);
            }
        }
    }
    let g = |key: &str| root.get(key).and_then(|v| v.as_int()).unwrap_or(0);
    TrackerResponse {
        interval: u32::try_from(g("interval")).unwrap_or(1800),
        min_interval: root
            .get("min interval")
            .and_then(|v| v.as_int())
            .and_then(|v| u32::try_from(v).ok()),
        complete: u32::try_from(g("complete")).unwrap_or(0),
        incomplete: u32::try_from(g("incomplete")).unwrap_or(0),
        peers,
        failure_reason: None,
        tracker_id: root.get("tracker id").and_then(|v| v.as_str_lossy()),
    }
}

pub const UDP_CONNECT_MAGIC: u64 = 0x0417_2710_1980;
pub const UDP_ACTION_CONNECT: u32 = 0;
pub const UDP_ACTION_ANNOUNCE: u32 = 1;
pub const UDP_ACTION_ERROR: u32 = 3;

pub fn udp_connect_packet(transaction_id: u32) -> [u8; 16] {
    let mut p = [0u8; 16];
    p[..8].copy_from_slice(&UDP_CONNECT_MAGIC.to_be_bytes());
    p[8..12].copy_from_slice(&UDP_ACTION_CONNECT.to_be_bytes());
    p[12..].copy_from_slice(&transaction_id.to_be_bytes());
    p
}

pub fn parse_udp_connect_response(data: &[u8], transaction_id: u32) -> Option<u64> {
    if data.len() != 16 {
        return None;
    }
    let action = u32::from_be_bytes(data[0..4].try_into().ok()?);
    let tid = u32::from_be_bytes(data[4..8].try_into().ok()?);
    if action != UDP_ACTION_CONNECT || tid != transaction_id {
        return None;
    }
    Some(u64::from_be_bytes(data[8..16].try_into().ok()?))
}

pub fn udp_announce_packet(
    req: &AnnounceRequest,
    connection_id: u64,
    transaction_id: u32,
) -> Vec<u8> {
    let mut p = Vec::with_capacity(98);
    p.extend_from_slice(&connection_id.to_be_bytes());
    p.extend_from_slice(&UDP_ACTION_ANNOUNCE.to_be_bytes());
    p.extend_from_slice(&transaction_id.to_be_bytes());
    p.extend_from_slice(&req.info_hash);
    p.extend_from_slice(&req.peer_id);
    p.extend_from_slice(&req.downloaded.to_be_bytes());
    p.extend_from_slice(&req.left.to_be_bytes());
    p.extend_from_slice(&req.uploaded.to_be_bytes());
    let ev = match req.event {
        AnnounceEvent::None => 0u32,
        AnnounceEvent::Completed => 1,
        AnnounceEvent::Started => 2,
        AnnounceEvent::Stopped => 3,
        AnnounceEvent::Paused => 4,
    };
    p.extend_from_slice(&ev.to_be_bytes());
    p.extend_from_slice(&0u32.to_be_bytes());
    p.extend_from_slice(&req.key.to_be_bytes());
    p.extend_from_slice(&req.num_want.to_be_bytes());
    p.extend_from_slice(&req.listen_port.to_be_bytes());
    p
}

pub fn parse_udp_announce_response(
    data: &[u8],
    transaction_id: u32,
) -> Option<(TrackerResponse, u32)> {
    if data.len() < 20 {
        return None;
    }
    let action = u32::from_be_bytes(data[0..4].try_into().ok()?);
    let tid = u32::from_be_bytes(data[4..8].try_into().ok()?);
    if tid != transaction_id {
        return None;
    }
    if action == UDP_ACTION_ERROR {
        return Some((TrackerResponse::failure(&hex_lower(&data[8..])), tid));
    }
    if action != UDP_ACTION_ANNOUNCE {
        return None;
    }
    let interval = u32::from_be_bytes(data[8..12].try_into().ok()?);
    let complete = u32::from_be_bytes(data[12..16].try_into().ok()?);
    let incomplete = u32::from_be_bytes(data[16..20].try_into().ok()?);
    let peers = compact_peers_ipv4(&data[20..]);
    Some((
        TrackerResponse {
            interval,
            min_interval: None,
            complete,
            incomplete,
            peers,
            failure_reason: None,
            tracker_id: None,
        },
        tid,
    ))
}

pub async fn http_get(url: &str, timeout: std::time::Duration) -> Result<Vec<u8>, String> {
    let strip = url
        .strip_prefix("http://")
        .ok_or("仅支持 http tracker（无 TLS 面为移植受限项）")?;
    let (hostport, path) = match strip.split_once('/') {
        Some((h, p)) => (h.to_string(), format!("/{p}")),
        None => (strip.to_string(), "/".to_string()),
    };
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) => (
            h.to_string(),
            p.parse::<u16>().map_err(|_| "端口非法".to_string())?,
        ),
        None => (hostport.clone(), 80),
    };
    let addr = tokio::net::lookup_host(format!("{host}:{port}"))
        .await
        .map_err(|e| format!("DNS 解析失败：{e}"))?
        .next()
        .ok_or("无地址")?;
    let mut stream = tokio::time::timeout(timeout, tokio::net::TcpStream::connect(addr))
        .await
        .map_err(|_| "连接超时".to_string())?
        .map_err(|e| format!("连接失败：{e}"))?;
    let req = format!("GET {path} HTTP/1.1\r\nHost: {hostport}\r\nUser-Agent: libtorrent/2.1.3.0\r\nAccept: */*\r\nConnection: close\r\n\r\n");
    tokio::time::timeout(timeout, stream.write_all(req.as_bytes()))
        .await
        .map_err(|_| "写超时".to_string())?
        .map_err(|e| format!("写失败：{e}"))?;
    let mut buf = Vec::new();
    tokio::time::timeout(timeout, read_to_end(&mut stream, &mut buf))
        .await
        .map_err(|_| "读超时".to_string())??;
    let split = buf
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or("响应缺头部终止")?;
    let head = String::from_utf8_lossy(&buf[..split]).to_string();
    let mut body = &buf[split + 4..];
    if head
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked")
    {
        let decoded = decode_chunked(body)?;
        return Ok(decoded);
    }
    let _ = &mut body;
    Ok(body.to_vec())
}

async fn read_to_end(stream: &mut tokio::net::TcpStream, buf: &mut Vec<u8>) -> Result<(), String> {
    let mut chunk = [0u8; 4096];
    loop {
        use tokio::io::AsyncReadExt;
        let n = stream.read(&mut chunk).await.map_err(|e| e.to_string())?;
        if n == 0 {
            return Ok(());
        }
        buf.extend_from_slice(&chunk[..n]);
    }
}

fn decode_chunked(body: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    loop {
        let line_end = body[pos..]
            .windows(2)
            .position(|w| w == b"\r\n")
            .ok_or("chunk 尺寸行缺失")?
            + pos;
        let size_str = std::str::from_utf8(&body[pos..line_end])
            .map_err(|_| "chunk 尺寸行非 ASCII".to_string())?;
        let size = usize::from_str_radix(size_str.trim().split(';').next().unwrap_or(""), 16)
            .map_err(|_| "chunk 尺寸非法".to_string())?;
        pos = line_end + 2;
        if size == 0 {
            return Ok(out);
        }
        if body.len() < pos + size {
            return Err("chunk 数据被截断".to_string());
        }
        out.extend_from_slice(&body[pos..pos + size]);
        pos += size + 2;
    }
}

use tokio::io::AsyncWriteExt;

#[cfg(test)]
mod tests {
    use super::*;

    fn req() -> AnnounceRequest {
        AnnounceRequest {
            info_hash: [0x0f; 20],
            peer_id: [b'-'; 20],
            listen_port: 6881,
            uploaded: 100,
            downloaded: 200,
            left: 300,
            corrupt: 0,
            key: 0x1234_5678,
            event: AnnounceEvent::Started,
            num_want: 50,
        }
    }

    #[test]
    fn http_url_contains_lt_param_set_in_order() {
        let url = build_http_announce_url("http://tracker.example/announce", &req());
        assert!(url.starts_with("?info_hash=%0f%0f"));
        assert!(
            url.contains("&peer_id=--------------------"),
            "连字符属非保留字符不转义（RFC3986）"
        );
        assert!(url.contains("&port=6881"));
        assert!(url.contains("&uploaded=100"));
        assert!(url.contains("&downloaded=200"));
        assert!(url.contains("&left=300"));
        assert!(url.contains("&key=12345678"));
        assert!(url.contains("&event=started"));
        assert!(url.contains("&numwant=50"));
        assert!(url.contains("&compact=1"));
        assert!(url.contains("&no_peer_id=1"));
        let with_query = build_http_announce_url("http://t.example/a?k=v", &req());
        assert!(with_query.starts_with('&'));
        let none_ev = build_http_announce_url(
            "http://t.example/a",
            &AnnounceRequest {
                event: AnnounceEvent::None,
                ..req()
            },
        );
        assert!(!none_ev.contains("event="));
    }

    #[test]
    fn compact_response_parse() {
        let body = b"d8:completei5e10:incompletei7e8:intervali1200e5:peers12:\x7f\x00\x00\x01\x1a\xe1\x0a\x00\x00\x02\x1a\xe2e";
        let resp = parse_tracker_response(body);
        assert_eq!(resp.interval, 1200);
        assert_eq!(resp.complete, 5);
        assert_eq!(resp.incomplete, 7);
        assert_eq!(resp.peers.len(), 2);
        assert_eq!(resp.peers[0].ip, IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)));
        assert_eq!(resp.peers[0].port, 6881);
        assert_eq!(resp.peers[1].port, 6882);
    }

    #[test]
    fn dict_response_and_min_interval() {
        let body = b"d8:intervali900e12:min intervali60e5:peersld2:ip9:127.0.0.14:porti6881eed2:ip9:10.0.0.994:porti9999eeee";
        let resp = parse_tracker_response(body);
        assert_eq!(resp.min_interval, Some(60));
        assert_eq!(resp.peers.len(), 2);
        assert_eq!(resp.peers[1].port, 9999);
    }

    #[test]
    fn failure_reason_wins_over_fields() {
        let body = b"d14:failure reason5:busy!8:intervali9ee";
        let resp = parse_tracker_response(body);
        assert_eq!(resp.failure_reason.as_deref(), Some("busy!"));
        assert!(resp.peers.is_empty());
    }

    #[test]
    fn compact_ipv6_peers_parse() {
        let bytes: Vec<u8> = [0x20, 0x01, 0x0d, 0xb8]
            .iter()
            .chain(std::iter::repeat(&0u8).take(12))
            .copied()
            .chain([0x1a, 0xe1])
            .collect();
        assert_eq!(bytes.len(), 18);
        let peers = compact_peers_ipv6(&bytes);
        assert_eq!(peers.len(), 1);
        assert_eq!(peers[0].port, 6881);
        assert_eq!(peers[0].ip, IpAddr::V6("2001:db8::".parse().unwrap()));
        assert!(
            compact_peers_ipv6(&bytes[..17]).is_empty(),
            "非整 18 字节零输出"
        );
    }

    #[test]
    fn response_merges_peers6_into_peer_list() {
        let mut body: Vec<u8> = b"d8:intervali60e6:peers618:".to_vec();
        let v6: Vec<u8> = [0x20u8, 0x01, 0x0d, 0xb8]
            .iter()
            .chain(std::iter::repeat(&0u8).take(12))
            .copied()
            .chain([0x1a, 0xe2])
            .collect();
        body.extend_from_slice(&v6);
        body.extend_from_slice(b"e");
        let resp = parse_tracker_response(&body);
        assert_eq!(resp.peers.len(), 1, "peers6 独立成表");
        assert_eq!(resp.peers[0].port, 6882);
    }

    #[test]
    fn non_bencode_is_failure() {
        assert_eq!(
            parse_tracker_response(b"<html>gone</html>").failure_reason,
            Some("tracker 响应非 bencode".to_string())
        );
    }

    #[test]
    fn udp_connect_round_trip() {
        let pkt = udp_connect_packet(0xABCD);
        assert_eq!(pkt.len(), 16);
        assert_eq!(&pkt[..8], &UDP_CONNECT_MAGIC.to_be_bytes());
        let mut resp: Vec<u8> = Vec::new();
        resp.extend_from_slice(&UDP_ACTION_CONNECT.to_be_bytes());
        resp.extend_from_slice(&0xABCDu32.to_be_bytes());
        resp.extend_from_slice(&0xCAFEBABEu64.to_be_bytes());
        assert_eq!(parse_udp_connect_response(&resp, 0xABCD), Some(0xCAFE_BABE));
        assert_eq!(parse_udp_connect_response(&resp, 0x1111), None);
    }

    #[test]
    fn udp_announce_round_trip() {
        let pkt = udp_announce_packet(&req(), 0x1234_5678_9abc_def0, 77);
        assert_eq!(pkt.len(), 98);
        assert_eq!(&pkt[..8], &0x1234_5678_9abc_def0u64.to_be_bytes());
        let event_word = u32::from_be_bytes(pkt[80..84].try_into().unwrap());
        assert_eq!(event_word, 2, "started = 2");
        let mut resp: Vec<u8> = Vec::new();
        resp.extend_from_slice(&UDP_ACTION_ANNOUNCE.to_be_bytes());
        resp.extend_from_slice(&77u32.to_be_bytes());
        resp.extend_from_slice(&1800u32.to_be_bytes());
        resp.extend_from_slice(&3u32.to_be_bytes());
        resp.extend_from_slice(&4u32.to_be_bytes());
        resp.extend_from_slice(&[127, 0, 0, 1, 0x1a, 0xe1]);
        let (parsed, tid) = parse_udp_announce_response(&resp, 77).unwrap();
        assert_eq!(tid, 77);
        assert_eq!(parsed.interval, 1800);
        assert_eq!(parsed.complete, 3);
        assert_eq!(parsed.incomplete, 4);
        assert_eq!(parsed.peers.len(), 1);
        assert!(parse_udp_announce_response(&resp, 78).is_none());
    }

    #[tokio::test]
    async fn http_get_over_local_server() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let body = b"d8:intervali42ee";
        let expected = body.to_vec();
        let handle = tokio::task::spawn_blocking(move || {
            let (mut sock, _) = listener.accept().unwrap();
            let mut req_bytes = [0u8; 1024];
            let _ = sock.read(&mut req_bytes);
            let mut resp = Vec::new();
            let _ = write!(
                resp,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            resp.extend_from_slice(body);
            let _ = sock.write_all(&resp);
        });
        let url = format!("http://{addr}/announce?x=1");
        let got = http_get(&url, std::time::Duration::from_secs(5))
            .await
            .unwrap();
        assert_eq!(got, expected);
        let _ = handle.await;
    }

    #[tokio::test]
    async fn http_get_decodes_chunked() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let expected: &[u8] = b"d8:intervali42ee";
        let handle = tokio::task::spawn_blocking(move || {
            let (mut sock, _) = listener.accept().unwrap();
            let mut req_bytes = [0u8; 1024];
            let _ = sock.read(&mut req_bytes);
            let mut resp = Vec::new();
            let _ = write!(
                resp,
                "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n"
            );
            let _ = write!(resp, "{:x}\r\n", expected.len());
            resp.extend_from_slice(expected);
            let _ = write!(resp, "\r\n0\r\n\r\n");
            let _ = sock.write_all(&resp);
        });
        let url = format!("http://{addr}/announce");
        let got = http_get(&url, std::time::Duration::from_secs(5))
            .await
            .unwrap();
        assert_eq!(got, expected);
        let _ = handle.await;
    }
}
