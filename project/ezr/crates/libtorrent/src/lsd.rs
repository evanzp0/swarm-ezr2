pub const LSD_MULTICAST_ADDR: &str = "239.192.152.143";
pub const LSD_MULTICAST_ADDR_V6: &str = "ff15::efc0:988f";
pub const LSD_PORT: u16 = 6771;

/// BEP-14 双多播端点（v4 站点本地 + v6 链路局部）：广播臂对两组都发送，
/// 报文文本保持 v4 Host 形态（lt broadcast_socket 同源）。
pub fn multicast_endpoints() -> Vec<String> {
    vec![
        format!("{LSD_MULTICAST_ADDR}:{LSD_PORT}"),
        format!("[{LSD_MULTICAST_ADDR_V6}]:{LSD_PORT}"),
    ]
}

pub fn build_announce(listen_port: u16, infohash_hex: &str) -> String {
    format!(
        "BT-SEARCH * HTTP/1.1\r\nHost: {LSD_MULTICAST_ADDR}:{LSD_PORT}\r\nPort: {listen_port}\r\nInfohash: {infohash_hex}\r\n\r\n"
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LsdDiscovery {
    pub infohash: [u8; 20],
    pub port: u16,
}

pub fn parse_announce(datagram: &str) -> Vec<LsdDiscovery> {
    let mut port: Option<u16> = None;
    let mut hashes: Vec<[u8; 20]> = Vec::new();
    for line in datagram.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();
        match key.as_str() {
            "port" => {
                port = value.parse().ok();
            }
            "infohash" => {
                if let Some(hash) = crate::info_hash::InfoHash::from_hex(value) {
                    if !hashes.contains(&hash.0) {
                        hashes.push(hash.0);
                    }
                }
            }
            _ => {}
        }
    }
    hashes
        .into_iter()
        .filter_map(|infohash| port.map(|port| LsdDiscovery { infohash, port }))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn announce_builds_and_parses() {
        let ih = crate::info_hash::InfoHash::from_info_dict(b"lsd").to_hex();
        let datagram = build_announce(6881, &ih);
        assert!(datagram.starts_with("BT-SEARCH * HTTP/1.1\r\n"));
        assert!(datagram.contains(&format!("Host: {LSD_MULTICAST_ADDR}:{LSD_PORT}\r\n")));
        let found = parse_announce(&datagram);
        assert_eq!(found.len(), 1);
        assert_eq!(
            found[0].infohash,
            crate::info_hash::InfoHash::from_hex(&ih).unwrap().0
        );
        assert_eq!(found[0].port, 6881);
    }

    #[test]
    fn parse_is_case_and_order_insensitive() {
        let ih = crate::info_hash::InfoHash::from_info_dict(b"x").to_hex();
        let txt = format!("Infohash:  {ih}\r\nPORT:7000\r\n");
        let found = parse_announce(&txt);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].port, 7000);
    }

    #[test]
    fn parse_ignores_invalid_input() {
        assert!(parse_announce("").is_empty());
        assert!(parse_announce("garbage without colons").is_empty());
        assert!(parse_announce("Port:abc\r\nInfohash:zz\r\n").is_empty());
    }

    #[test]
    fn multicast_endpoints_cover_v4_and_v6_anchors() {
        let endpoints = multicast_endpoints();
        assert_eq!(endpoints.len(), 2, "v4/v6 双多播锚");
        assert!(
            endpoints
                .iter()
                .all(|e| e.parse::<std::net::SocketAddr>().is_ok()),
            "两端点均可解析: {endpoints:?}"
        );
        assert!(endpoints[0].starts_with(LSD_MULTICAST_ADDR));
        assert!(endpoints[1].contains(LSD_MULTICAST_ADDR_V6));
    }
}
