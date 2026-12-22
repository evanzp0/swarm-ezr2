use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4, ToSocketAddrs, UdpSocket as StdUdp};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use socket2::{Domain, Protocol, Socket, Type};

use crate::tracker::PeerAddr;

pub const LSD_IPV4_GROUP: Ipv4Addr = Ipv4Addr::new(239, 192, 152, 143);
pub const LSD_IPV6_GROUP: &str = "ff15::efc0:988f";
pub const LSD_PORT: u16 = 6771;
pub const REANNOUNCE_SECS: u64 = 300;
pub const DEDUP_WINDOW_SECS: u64 = 60;
pub const INFOHASH_LINES_PER_PACKET: usize = 5;
pub const LSD_MULTICAST_TTL: u32 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LsdHint {
    pub infohash: [u8; 20],
    pub peer: PeerAddr,
}

pub fn bt_search_packet(port: u16, infohashes: &[[u8; 20]]) -> Vec<String> {
    let mut out = Vec::new();
    for chunk in infohashes.chunks(INFOHASH_LINES_PER_PACKET) {
        let mut s = String::from("BT-SEARCH * HTTP/1.1\r\n");
        s.push_str(&format!("Host: {LSD_IPV4_GROUP}:{LSD_PORT}\r\n"));
        s.push_str(&format!("Port: {port}\r\n"));
        for ih in chunk {
            s.push_str(&format!("Infohash: {}\r\n", hex_upper(ih)));
        }
        s.push_str("\r\n");
        out.push(s);
    }
    out
}

pub fn bt_msg_packet(port: u16, infohash: &[u8; 20]) -> String {
    let mut s = String::from("BT-MSG * HTTP/1.1\r\n");
    s.push_str(&format!("Port: {port}\r\n"));
    s.push_str(&format!("Infohash: {}\r\n", hex_upper(infohash)));
    s.push_str("\r\n");
    s
}

pub fn hex_upper(ih: &[u8; 20]) -> String {
    let mut s = String::with_capacity(40);
    for b in ih {
        s.push_str(&format!("{b:02X}"));
    }
    s
}

pub fn parse_infohash_hex(s: &str) -> Option<[u8; 20]> {
    if s.len() != 40 {
        return None;
    }
    let mut out = [0u8; 20];
    for (i, slot) in out.iter_mut().enumerate() {
        let hi = (s.as_bytes()[i * 2] as char).to_digit(16)?;
        let lo = (s.as_bytes()[i * 2 + 1] as char).to_digit(16)?;
        *slot = ((hi << 4) | lo) as u8;
    }
    Some(out)
}

#[must_use]
pub fn local_ip_addrs() -> Vec<IpAddr> {
    let mut out = Vec::new();
    if let Ok(list) = if_addrs::get_if_addrs() {
        for ifa in list {
            let ip = ifa.ip();
            let unspecified = match ip {
                IpAddr::V4(v4) => v4.is_unspecified(),
                IpAddr::V6(v6) => v6.is_unspecified(),
            };
            if !unspecified && !out.contains(&ip) {
                out.push(ip);
            }
        }
    }
    out.sort_by_key(|ip| match ip {
        IpAddr::V4(v4) if v4.is_loopback() => 0,
        IpAddr::V4(_) => 1,
        IpAddr::V6(_) => 2,
    });
    out
}

#[must_use]
pub fn multicast_v4_ifaces() -> Vec<Ipv4Addr> {
    let mut out = Vec::new();
    for ip in local_ip_addrs() {
        if let IpAddr::V4(v4) = ip {
            out.push(v4);
        }
    }
    if out.is_empty() {
        out.push(Ipv4Addr::UNSPECIFIED);
    }
    out
}

fn open_lsd_socket4() -> Option<(StdUdp, Socket, Vec<Ipv4Addr>)> {
    let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP)).ok()?;
    let _ = s.set_reuse_address(true);
    s.bind(&SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, LSD_PORT).into())
        .ok()?;
    let ifaces = multicast_v4_ifaces();
    for iface in &ifaces {
        let _ = s.join_multicast_v4(&LSD_IPV4_GROUP, iface);
    }
    let _ = s.set_multicast_loop_v4(true);
    let _ = s.set_multicast_ttl_v4(LSD_MULTICAST_TTL);
    let ctl = s.try_clone().ok()?;
    let std_sock: StdUdp = s.into();
    std_sock.set_nonblocking(true).ok()?;
    Some((std_sock, ctl, ifaces))
}

fn open_lsd_socket6() -> Option<StdUdp> {
    let s = Socket::new(Domain::IPV6, Type::DGRAM, Some(Protocol::UDP)).ok()?;
    let _ = s.set_reuse_address(true);
    s.bind(
        &format!("[::]:{LSD_PORT}")
            .parse::<SocketAddr>()
            .ok()?
            .into(),
    )
    .ok()?;
    if let Ok(group) = format!("{LSD_IPV6_GROUP}%0").parse() {
        let _ = s.join_multicast_v6(&group, 0);
    }
    let _ = s.set_multicast_hops_v6(LSD_MULTICAST_TTL);
    let std_sock: StdUdp = s.into();
    std_sock.set_nonblocking(true).ok()?;
    Some(std_sock)
}

#[must_use]
pub fn is_self_hint(local_addrs: &[IpAddr], announce_port: u16, ip: IpAddr, port: u16) -> bool {
    port == announce_port && local_addrs.contains(&ip)
}

#[derive(Clone)]
#[allow(dead_code)]
pub struct LsdHandle {
    shared: Arc<Mutex<LsdShared>>,
    cmd_tx: std::sync::mpsc::Sender<LsdCmd>,
}

struct LsdShared {
    #[allow(dead_code)]
    hints_rx: Mutex<Vec<std::sync::mpsc::Receiver<LsdHint>>>,
}

enum LsdCmd {
    Register {
        infohash: [u8; 20],
    },
    Unregister {
        infohash: [u8; 20],
    },
    Subscribe {
        infohash: [u8; 20],
        sink: std::sync::mpsc::Sender<LsdHint>,
    },
}

impl LsdHandle {
    pub fn start(port: u16) -> Option<LsdHandle> {
        let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<LsdCmd>();
        let (sock4, ctl4, ifaces) = open_lsd_socket4()?;
        let sock6 = open_lsd_socket6();
        let shared = Arc::new(Mutex::new(LsdShared {
            hints_rx: Mutex::new(Vec::new()),
        }));
        let service = LsdService {
            cmd_rx,
            sock4,
            sock4_ctl: ctl4,
            sock6,
            multicast_v4: ifaces,
            local_addrs: local_ip_addrs(),
            announce_port: port,
            owned: HashMap::new(),
            subscribers: Vec::new(),
            last_announce: HashMap::new(),
            dedup: HashMap::new(),
        };
        std::thread::spawn(move || service.run());
        Some(LsdHandle { shared, cmd_tx })
    }

    pub fn register(&self, infohash: [u8; 20]) {
        let _ = self.cmd_tx.send(LsdCmd::Register { infohash });
    }

    pub fn unregister(&self, infohash: &[u8; 20]) {
        let _ = self.cmd_tx.send(LsdCmd::Unregister {
            infohash: *infohash,
        });
    }

    pub fn subscribe(&self, infohash: [u8; 20]) -> std::sync::mpsc::Receiver<LsdHint> {
        let (sink, rx) = std::sync::mpsc::channel::<LsdHint>();
        let _ = self.cmd_tx.send(LsdCmd::Subscribe { infohash, sink });
        rx
    }
}

pub fn search_replies(owned: &HashMap<[u8; 20], Instant>, announced: &[[u8; 20]]) -> Vec<[u8; 20]> {
    let mut out = Vec::new();
    for ih in announced {
        if owned.contains_key(ih) && !out.contains(ih) {
            out.push(*ih);
        }
    }
    out
}

fn msg_admit_ref(
    dedup: &mut HashMap<([u8; 20], SocketAddr), Instant>,
    ih: [u8; 20],
    src: SocketAddr,
    now: Instant,
) -> bool {
    let key = (ih, src);
    if let Some(t) = dedup.get(&key) {
        if now.duration_since(*t) < Duration::from_secs(DEDUP_WINDOW_SECS) {
            return false;
        }
    }
    dedup.insert(key, now);
    true
}

#[allow(dead_code)]
pub fn msg_admits(
    dedup: &mut HashMap<([u8; 20], usize), Instant>,
    ih: [u8; 20],
    src: usize,
    now: Instant,
) -> bool {
    let key = (ih, src);
    if let Some(t) = dedup.get(&key) {
        if now.duration_since(*t) < Duration::from_secs(DEDUP_WINDOW_SECS) {
            return false;
        }
    }
    dedup.insert(key, now);
    true
}

struct LsdService {
    cmd_rx: std::sync::mpsc::Receiver<LsdCmd>,
    sock4: StdUdp,
    sock4_ctl: Socket,
    sock6: Option<StdUdp>,
    multicast_v4: Vec<Ipv4Addr>,
    local_addrs: Vec<IpAddr>,
    announce_port: u16,
    owned: HashMap<[u8; 20], Instant>,
    subscribers: Vec<([u8; 20], std::sync::mpsc::Sender<LsdHint>)>,
    last_announce: HashMap<[u8; 20], Instant>,
    dedup: HashMap<([u8; 20], SocketAddr), Instant>,
}

impl LsdService {
    fn run(mut self) {
        loop {
            use std::sync::mpsc::TryRecvError;
            loop {
                match self.cmd_rx.try_recv() {
                    Ok(cmd) => self.apply_cmd(cmd),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => return,
                }
            }
            self.pump();
            self.tick();
            let idle = self.owned.is_empty() && self.subscribers.is_empty();
            std::thread::sleep(Duration::from_millis(if idle { 250 } else { 20 }));
        }
    }

    fn apply_cmd(&mut self, cmd: LsdCmd) {
        match cmd {
            LsdCmd::Register { infohash } => {
                let first = !self.owned.contains_key(&infohash);
                self.owned.insert(infohash, Instant::now());
                self.last_announce.entry(infohash).or_insert(
                    Instant::now() - crate::tunables::scaled_periodic_secs(REANNOUNCE_SECS),
                );
                if first {
                    self.announce(&infohash);
                }
            }
            LsdCmd::Unregister { infohash } => {
                self.owned.remove(&infohash);
                self.last_announce.remove(&infohash);
                self.subscribers.retain(|(sub_ih, _)| sub_ih != &infohash);
            }
            LsdCmd::Subscribe { infohash, sink } => {
                self.subscribers.push((infohash, sink));
            }
        }
    }

    fn local_port(&self) -> u16 {
        self.announce_port
    }

    fn announce(&mut self, ih: &[u8; 20]) {
        let pkts = bt_search_packet(self.local_port(), &[*ih]);
        self.multicast(&pkts);
    }

    fn multicast(&mut self, pkts: &[String]) {
        let Ok(target4) = format!("{LSD_IPV4_GROUP}:{LSD_PORT}")
            .to_socket_addrs()
            .map(|mut a| a.next().unwrap())
        else {
            return;
        };
        for pkt in pkts {
            for iface in &self.multicast_v4 {
                if self.sock4_ctl.set_multicast_if_v4(iface).is_ok() {
                    let _ = self.sock4.send_to(pkt.as_bytes(), target4);
                }
            }
            if let Some(s6) = self.sock6.as_ref() {
                if let Ok(target6) = format!("[{LSD_IPV6_GROUP}]:{LSD_PORT}")
                    .to_socket_addrs()
                    .map(|mut a| a.next().unwrap())
                {
                    let _ = s6.send_to(pkt.as_bytes(), target6);
                }
            }
        }
    }

    fn trace(&self, line: &str) {
        if let Ok(path) = std::env::var("EZR_LSD_TRACE") {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                let _ = writeln!(f, "{line}");
            }
        }
    }

    fn pump(&mut self) {
        let mut events: Vec<(String, SocketAddr)> = Vec::new();
        let mut buf = [0u8; 4096];
        while let Ok((n, src)) = self.sock4.recv_from(&mut buf) {
            self.trace(&format!("rx4 {n}B from {src}"));
            if let Ok(s) = std::str::from_utf8(&buf[..n]) {
                events.push((s.to_string(), src));
            }
        }
        self.trace("pump4-done");
        if let Some(s6) = self.sock6.as_ref() {
            let mut buf6 = [0u8; 4096];
            while let Ok((n, src)) = s6.recv_from(&mut buf6) {
                if let Ok(s) = std::str::from_utf8(&buf6[..n]) {
                    events.push((s.to_string(), src));
                }
            }
        }
        for (pkt, src) in events {
            self.trace(&format!(
                "pkt {} from {}",
                pkt.split("\r\n").next().unwrap_or("?"),
                src
            ));
            self.on_packet(&pkt, src);
        }
    }

    fn on_packet(&mut self, pkt: &str, src: SocketAddr) {
        let Some(p) = parse_lsd_packet(pkt) else {
            return;
        };
        self.trace(&format!(
            "parsed {} port={:?} ihs={} owned={}",
            pkt.split("\r\n").next().unwrap_or("?"),
            p.port,
            p.infohashes.len(),
            self.owned.len()
        ));
        let now = Instant::now();
        self.dedup
            .retain(|_, t| now.duration_since(*t) < Duration::from_secs(DEDUP_WINDOW_SECS));
        if pkt.starts_with("BT-SEARCH") {
            for ih in search_replies(&self.owned, &p.infohashes) {
                let msg = bt_msg_packet(self.local_port(), &ih);
                let sent = self.sock4.send_to(msg.as_bytes(), src);
                self.trace(&format!("reply-msg to {src} ok={sent:?}"));
            }
        } else if pkt.starts_with("BT-MSG") {
            let peer_port = p.port.unwrap_or(0);
            for ih in p.infohashes {
                if is_self_hint(&self.local_addrs, self.announce_port, src.ip(), peer_port) {
                    continue;
                }
                if !msg_admit_ref(&mut self.dedup, ih, src, now) {
                    continue;
                }
                let hint = LsdHint {
                    infohash: ih,
                    peer: PeerAddr {
                        ip: src.ip(),
                        port: peer_port,
                    },
                };
                self.subscribers.retain(|(sub_ih, tx)| {
                    if *sub_ih == ih {
                        tx.send(hint).is_ok()
                    } else {
                        true
                    }
                });
            }
        }
    }

    fn tick(&mut self) {
        let now = Instant::now();
        let mut due: Vec<[u8; 20]> = Vec::new();
        for (ih, last) in self.last_announce.iter() {
            if !self.owned.contains_key(ih) {
                continue;
            }
            if now.duration_since(*last) >= crate::tunables::scaled_periodic_secs(REANNOUNCE_SECS) {
                due.push(*ih);
            }
        }
        for ih in due {
            self.last_announce.insert(ih, now);
            self.announce(&ih);
        }
    }
}

pub fn parse_lsd_packet(buf: &str) -> Option<LsdPacket> {
    let head = buf.split("\r\n").next()?;
    let mut port = None;
    let mut infohashes = Vec::new();
    for line in buf.split("\r\n") {
        if let Some(p) = line.strip_prefix("Port: ") {
            port = p.trim().parse::<u16>().ok();
        }
        if let Some(ih) = line.strip_prefix("Infohash: ") {
            if let Some(h) = parse_infohash_hex(ih.trim()) {
                infohashes.push(h);
            }
        }
    }
    let _ = head;
    if port.is_none() && infohashes.is_empty() {
        return None;
    }
    Some(LsdPacket { port, infohashes })
}

#[derive(Debug)]
pub struct LsdPacket {
    pub port: Option<u16>,
    pub infohashes: Vec<[u8; 20]>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ih(seed: u8) -> [u8; 20] {
        [seed; 20]
    }

    fn mk_service() -> LsdService {
        let sock4 = StdUdp::bind(("0.0.0.0", 0)).expect("测试套接字");
        let ctl = socket2::Socket::from(sock4.try_clone().expect("克隆"));
        LsdService {
            cmd_rx: std::sync::mpsc::channel::<LsdCmd>().1,
            sock4,
            sock4_ctl: ctl,
            sock6: None,
            multicast_v4: vec![Ipv4Addr::LOCALHOST],
            local_addrs: vec![IpAddr::V4(Ipv4Addr::LOCALHOST)],
            announce_port: 0,
            owned: HashMap::new(),
            subscribers: Vec::new(),
            last_announce: HashMap::new(),
            dedup: HashMap::new(),
        }
    }

    #[test]
    fn unregister_drops_subscribers_so_relay_can_exit() {
        let mut svc = mk_service();
        let mark = ih(0x21);
        let (sink, _rx) = std::sync::mpsc::channel::<LsdHint>();
        svc.apply_cmd(LsdCmd::Register { infohash: mark });
        svc.apply_cmd(LsdCmd::Subscribe {
            infohash: mark,
            sink,
        });
        assert_eq!(svc.subscribers.len(), 1, "订阅已登记");
        svc.apply_cmd(LsdCmd::Unregister { infohash: mark });
        assert!(
            svc.subscribers.is_empty(),
            "unregister 必须移除订阅 sender（回归：sender 泄漏使发现中继 raw.recv() 永不返回、退出延迟 5s）"
        );
    }

    #[test]
    fn bt_search_packet_five_infohashes_per_packet() {
        let ihs: Vec<[u8; 20]> = (0..12).map(|i| ih(i as u8)).collect();
        let pkts = bt_search_packet(51413, &ihs);
        assert_eq!(pkts.len(), 3, "12 条分 3 包（单包 ≤5）");
        assert_eq!(pkts[0].matches("Infohash:").count(), 5);
        assert_eq!(pkts[2].matches("Infohash:").count(), 2);
        assert!(pkts[0].starts_with("BT-SEARCH * HTTP/1.1\r\n"));
        assert!(pkts[0].contains("Host: 239.192.152.143:6771\r\n"));
        assert!(pkts[0].contains("Port: 51413\r\n"));
        assert!(pkts[0].ends_with("\r\n\r\n"));
    }

    #[test]
    fn bt_msg_packet_shape() {
        let pkt = bt_msg_packet(6881, &ih(1));
        assert!(pkt.starts_with("BT-MSG * HTTP/1.1\r\n"));
        assert!(pkt.contains("Port: 6881\r\n"));
        assert!(pkt.contains(&format!("Infohash: {}\r\n", hex_upper(&ih(1)))));
        assert!(pkt.ends_with("\r\n\r\n"));
    }

    #[test]
    fn infohash_hex_round_trip() {
        let h = ih(0xAB);
        let s = hex_upper(&h);
        assert_eq!(s.len(), 40);
        assert!(s
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_lowercase()));
        assert_eq!(parse_infohash_hex(&s), Some(h));
        assert_eq!(parse_infohash_hex("zz"), None);
        assert_eq!(parse_infohash_hex("1234"), None);
    }

    #[test]
    fn parse_search_and_msg_packets() {
        let pkt = bt_search_packet(6881, &[ih(1), ih(2)]);
        let pkt = pkt.into_iter().next().expect("单包");
        let parsed = parse_lsd_packet(&pkt).expect("BT-SEARCH 可解析");
        assert_eq!(parsed.port, Some(6881));
        assert_eq!(parsed.infohashes, vec![ih(1), ih(2)]);
        let msg = bt_msg_packet(51413, &ih(3));
        let parsed = parse_lsd_packet(&msg).expect("BT-MSG 可解析");
        assert_eq!(parsed.port, Some(51413));
        assert_eq!(parsed.infohashes, vec![ih(3)]);
        assert!(parse_lsd_packet("garbage").is_none());
    }

    #[test]
    fn search_reply_matches_owned_only() {
        let mut owned = HashMap::new();
        owned.insert(ih(1), Instant::now());
        let replies = search_replies(&owned, &[ih(1), ih(2), ih(1)]);
        assert_eq!(replies, vec![ih(1)], "仅对本端拥有的 infohash 应答");
        assert!(search_replies(&HashMap::new(), &[ih(1)]).is_empty());
    }

    #[test]
    fn msg_candidates_dedup_within_60s_window() {
        let now = Instant::now();
        let mut dedup: HashMap<([u8; 20], usize), Instant> = HashMap::new();
        let src_a = 1;
        let src_b = 2;
        assert!(msg_admits(&mut dedup, ih(1), src_a, now), "首见入候选");
        assert!(
            !msg_admits(&mut dedup, ih(1), src_a, now),
            "60s 窗口内同源同 ih 去重"
        );
        assert!(msg_admits(&mut dedup, ih(1), src_b, now), "异源不去重");
        assert!(msg_admits(&mut dedup, ih(2), src_a, now), "异 ih 不去重");
        let past = now - Duration::from_secs(DEDUP_WINDOW_SECS + 1);
        dedup.insert((ih(1), src_a), past);
        assert!(
            msg_admits(&mut dedup, ih(1), src_a, now),
            "窗口过期后重新入候选"
        );
    }

    #[tokio::test]
    async fn handle_starts_and_registers_without_panic() {
        let h = LsdHandle::start(49152 + 901).expect("LSD socket bind");
        let rx = h.subscribe(ih(0x21));
        std::thread::sleep(Duration::from_millis(50));
        h.register(ih(0x21));
        std::thread::sleep(Duration::from_millis(50));
        h.unregister(&[0x21; 20]);
        let _ = rx;
    }

    #[tokio::test]
    async fn service_loop_drains_register_and_announces_multicast() {
        use std::sync::mpsc::Receiver;
        let h = LsdHandle::start(49152 + 902).expect("LSD socket bind");
        let _rx: Receiver<LsdHint> = h.subscribe(ih(0x55));
        let member = {
            let m = socket2::Socket::new(
                socket2::Domain::IPV4,
                socket2::Type::DGRAM,
                Some(socket2::Protocol::UDP),
            )
            .expect("成员套接字");
            let _ = m.set_reuse_address(true);
            m.bind(&SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, LSD_PORT).into())
                .expect("成员绑定");
            let _ = m.join_multicast_v4(&LSD_IPV4_GROUP, &Ipv4Addr::LOCALHOST);
            let std_m: StdUdp = m.into();
            std_m
                .set_read_timeout(Some(Duration::from_secs(5)))
                .expect("超时");
            std_m
        };
        std::thread::sleep(Duration::from_millis(80));
        h.register(ih(0x55));
        let mut buf = [0u8; 2048];
        let (n, src) = member
            .recv_from(&mut buf)
            .expect("service loop 应消费 register 并发出 BT-SEARCH");
        let body = String::from_utf8_lossy(&buf[..n]).to_string();
        assert!(body.starts_with("BT-SEARCH * HTTP/1.1"), "{body}");
        assert!(body.contains(&hex_upper(&ih(0x55))));
        assert_eq!(src.port(), LSD_PORT, "宣告源应为 LSD socket 绑定端口 6771");
        h.unregister(&[0x55; 20]);
    }

    #[test]
    fn msg_admit_ref_admits_once_then_blocks_until_window_expires() {
        let mut dedup = HashMap::new();
        let now = Instant::now();
        assert!(
            msg_admit_ref(&mut dedup, ih(0x31), src(1), now),
            "首次必须接纳"
        );
        assert!(
            !msg_admit_ref(&mut dedup, ih(0x31), src(1), now),
            "去重窗口内同一来源必须拒绝"
        );
        dedup.insert(
            (ih(0x31), src(1)),
            now - Duration::from_secs(DEDUP_WINDOW_SECS + 1),
        );
        assert!(
            msg_admit_ref(&mut dedup, ih(0x31), src(1), now),
            "窗口过期后必须重新接纳"
        );
    }

    fn src(port: u16) -> SocketAddr {
        SocketAddr::from(([127, 0, 0, 1], port))
    }

    #[test]
    fn on_packet_parse_failure_is_silently_ignored() {
        let mut svc = mk_service();
        svc.on_packet("not an lsd packet", src(40001));
        assert!(svc.dedup.is_empty(), "解析失败不得触碰去重表");
    }

    #[test]
    fn on_packet_bt_search_replies_msg_to_asker() {
        let mut svc = mk_service();
        svc.apply_cmd(LsdCmd::Register { infohash: ih(0x41) });
        let peer = StdUdp::bind(("127.0.0.1", 0)).expect("peer 绑定");
        let peer_addr = peer.local_addr().expect("peer 地址");
        let pkt = bt_search_packet(51413, &[ih(0x41)]).join("");
        svc.on_packet(&pkt, peer_addr);
        peer.set_read_timeout(Some(Duration::from_secs(2)))
            .expect("读超时");
        let mut buf = [0u8; 4096];
        let (n, _) = peer.recv_from(&mut buf).expect("应答报文");
        let body = String::from_utf8_lossy(&buf[..n]).to_string();
        assert!(body.starts_with("BT-MSG"), "搜索方必须收到 BT-MSG 应答");
        assert!(
            body.contains(&hex_upper(&ih(0x41))),
            "应答必须携带所询 infohash"
        );
    }

    #[test]
    fn on_packet_bt_msg_delivers_hint_once_per_dedup_window() {
        let mut svc = mk_service();
        let (sink, rx) = std::sync::mpsc::channel::<LsdHint>();
        svc.apply_cmd(LsdCmd::Subscribe {
            infohash: ih(0x42),
            sink,
        });
        let pkt = bt_msg_packet(6881, &ih(0x42));
        svc.on_packet(&pkt, src(40002));
        let hint = rx.try_recv().expect("首包必须投递提示");
        assert_eq!(hint.infohash, ih(0x42));
        assert_eq!(
            hint.peer,
            PeerAddr {
                ip: src(40002).ip(),
                port: 6881
            }
        );
        svc.on_packet(&pkt, src(40002));
        assert!(rx.try_recv().is_err(), "去重窗口内同源同 ih 不得二次投递");
        svc.on_packet(&pkt, src(40003));
        assert!(rx.try_recv().is_ok(), "不同来源必须被重新接纳并投递");
    }

    #[test]
    fn on_packet_bt_msg_self_hint_is_filtered() {
        let mut svc = mk_service();
        svc.announce_port = 51413;
        let (sink, rx) = std::sync::mpsc::channel::<LsdHint>();
        svc.apply_cmd(LsdCmd::Subscribe {
            infohash: ih(0x46),
            sink,
        });
        let pkt = bt_msg_packet(51413, &ih(0x46));
        svc.on_packet(&pkt, src(40002));
        assert!(
            rx.try_recv().is_err(),
            "本机地址 + 本端 announce_port 的自指候选不得投递"
        );
        let pkt_other = bt_msg_packet(60001, &ih(0x46));
        svc.on_packet(&pkt_other, src(40003));
        assert!(
            rx.try_recv().is_ok(),
            "本机地址但异端口（同机他实例）不得被过滤"
        );
    }

    #[test]
    fn on_packet_bt_msg_ignores_unsubscribed_infohash() {
        let mut svc = mk_service();
        let (sink, rx) = std::sync::mpsc::channel::<LsdHint>();
        svc.apply_cmd(LsdCmd::Subscribe {
            infohash: ih(0x43),
            sink,
        });
        svc.on_packet(&bt_msg_packet(6881, &ih(0x44)), src(40004));
        assert!(rx.try_recv().is_err(), "未订阅 infohash 的消息不得投递");
    }

    #[test]
    fn is_self_hint_requires_both_local_addr_and_announce_port() {
        let locals = [
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            IpAddr::V4(Ipv4Addr::new(10, 0, 0, 9)),
        ];
        assert!(is_self_hint(
            &locals,
            51413,
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            51413
        ));
        assert!(!is_self_hint(
            &locals,
            51413,
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            60001
        ));
        assert!(!is_self_hint(
            &locals,
            51413,
            IpAddr::V4(Ipv4Addr::new(10, 0, 0, 99)),
            51413
        ));
    }

    #[test]
    fn local_ip_addrs_non_empty_and_unique() {
        let addrs = local_ip_addrs();
        assert!(!addrs.is_empty(), "本机至少一个非未指定地址");
        let mut keyed = addrs.clone();
        keyed.sort_by_key(|ip| match ip {
            IpAddr::V4(v4) if v4.is_loopback() => 0,
            IpAddr::V4(_) => 1,
            IpAddr::V6(_) => 2,
        });
        keyed.dedup();
        assert_eq!(keyed, addrs, "地址必须去重");
    }

    #[test]
    fn multicast_v4_ifaces_covers_loopback() {
        let ifaces = multicast_v4_ifaces();
        assert!(
            ifaces.contains(&Ipv4Addr::LOCALHOST),
            "多播接口面应含 loopback（同机成员互通载体）"
        );
    }

    #[test]
    fn lsd_socket_binds_protocol_port_with_reuse() {
        let a = open_lsd_socket4().expect("首个 6771 绑定");
        let b = open_lsd_socket4().expect("SO_REUSEADDR 下重复绑定 6771 应成功");
        assert_eq!(a.0.local_addr().expect("addr").port(), LSD_PORT);
        assert_eq!(b.0.local_addr().expect("addr").port(), LSD_PORT);
    }

    #[test]
    fn tick_reannounces_owned_and_skips_unowned_stale_entries() {
        let mut svc = mk_service();
        svc.apply_cmd(LsdCmd::Register { infohash: ih(0x45) });
        let stale_unowned = ih(0x46);
        let backdated = Instant::now() - Duration::from_secs(REANNOUNCE_SECS + 60);
        svc.last_announce.insert(stale_unowned, backdated);
        let before_owned = *svc.last_announce.get(&ih(0x45)).expect("register 已回填");
        svc.tick();
        let after_owned = *svc.last_announce.get(&ih(0x45)).expect("条目仍在");
        assert!(
            after_owned.duration_since(before_owned)
                >= crate::tunables::scaled_periodic_secs(REANNOUNCE_SECS),
            "到期 owned 条目必须被重新宣告并刷新时间戳"
        );
        assert_eq!(
            svc.last_announce.get(&stale_unowned).copied(),
            Some(backdated),
            "未拥有条目不得被 tick 刷新（时间戳保持回填旧值）"
        );
    }
}
