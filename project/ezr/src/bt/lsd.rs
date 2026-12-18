use std::net::UdpSocket;

use libtorrent::lsd::{parse_announce, LSD_PORT};

#[derive(Clone)]
pub struct LsdHandle {
    port: u16,
}

impl LsdHandle {
    pub fn start(listen_port: u16) -> Option<LsdHandle> {
        let handle = LsdHandle { port: listen_port };
        match UdpSocket::bind(("0.0.0.0", LSD_PORT)) {
            Ok(sock) => {
                std::thread::spawn(move || {
                    sock.set_read_timeout(Some(std::time::Duration::from_secs(1)))
                        .ok();
                    let mut buf = [0u8; 2048];
                    loop {
                        if let Ok((len, _from)) = sock.recv_from(&mut buf) {
                            let datagram = String::from_utf8_lossy(&buf[..len]).into_owned();
                            let found = parse_announce(&datagram);
                            let _ = found;
                        }
                    }
                });
                Some(handle)
            }
            Err(_) => None,
        }
    }

    pub fn announce(&self, infohash_hex: &str) {
        let payload = libtorrent::lsd::build_announce(self.port, infohash_hex);
        for endpoint in libtorrent::lsd::multicast_endpoints() {
            let v6 = endpoint.starts_with('[');
            let bind_addr = if v6 { "[::]:0" } else { "0.0.0.0:0" };
            if let Ok(sock) = UdpSocket::bind(bind_addr) {
                let _ = sock.send_to(payload.as_bytes(), &endpoint);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn announce_datagram_is_lsd_compliant() {
        let hex = "0123456789abcdef0123456789abcdef01234567";
        let datagram = libtorrent::lsd::build_announce(6881, hex);
        let found = parse_announce(&datagram);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].port, 6881);
    }
}
