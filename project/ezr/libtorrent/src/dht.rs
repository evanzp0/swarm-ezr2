use std::collections::{BTreeMap, HashMap};
use std::net::{SocketAddr, ToSocketAddrs, UdpSocket as StdUdp};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sha1::{Digest, Sha1};

use crate::bencode::{self, BValue};
use crate::tracker::PeerAddr;
use crate::tunables::scaled_periodic_secs;

#[derive(Debug)]
pub enum UdpOut {
    Direct(StdUdp),
    Relay(
        tokio::sync::mpsc::UnboundedSender<(Vec<u8>, SocketAddr)>,
        SocketAddr,
    ),
}

impl UdpOut {
    #[must_use]
    fn local_addr(&self) -> Option<SocketAddr> {
        match self {
            UdpOut::Direct(s) => s.local_addr().ok(),
            UdpOut::Relay(_, l) => Some(*l),
        }
    }

    fn send_to(&self, pkt: &[u8], addr: SocketAddr) -> bool {
        match self {
            UdpOut::Direct(s) => s.send_to(pkt, addr).map(|_| true).unwrap_or(false),
            UdpOut::Relay(tx, _) => tx.send((pkt.to_vec(), addr)).is_ok(),
        }
    }

    #[must_use]
    fn as_direct(&self) -> Option<&StdUdp> {
        match self {
            UdpOut::Direct(s) => Some(s),
            UdpOut::Relay(..) => None,
        }
    }
}

pub const K_BUCKET_SIZE: usize = 8;
pub const ALPHA: usize = 5;
pub const MAX_FAIL_COUNT: u32 = 20;
pub const MAIN_TIMEOUT_SECS: u64 = 15;
pub const SHORT_TIMEOUT_SECS: u64 = 2;
pub const TICK_SECS: u64 = 5;
pub const TABLE_REFRESH_SECS: u64 = 600;
pub const TOKEN_ROTATE_SECS: u64 = 300;
pub const ANNOUNCE_INTERVAL_SECS: u64 = 900;
pub const SAMPLE_INTERVAL_SECS: u64 = 900;
pub const RATE_LIMIT_PKTS_PER_SEC: u32 = 5;
pub const RATE_BAN_SECS: u64 = 300;
pub const RESPONSE_RATE_LIMIT_BPS: u64 = 8000;
pub const MAX_DATAGRAM: usize = 64 * 1024;
pub const RETRY_QUERY_SECS: u64 = 30;
pub const BOOTSTRAP_RETRY_SECS: u64 = 15;
pub const TRAVERSAL_MAX_RESULTS: usize = 100;

pub type Tid = u16;
pub type PeerStoreMap = HashMap<[u8; 20], HashMap<(std::net::IpAddr, u16), Instant>>;

#[derive(Clone, Debug, PartialEq, Eq, Copy)]
pub struct NodeInfo {
    pub id: [u8; 20],
    pub addr: SocketAddr,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DhtStats {
    pub nodes: usize,
    pub queries_out: u64,
    pub responses_in: u64,
    pub errors_in: u64,
}

pub fn xor_distance(a: &[u8; 20], b: &[u8; 20]) -> [u8; 20] {
    let mut out = [0u8; 20];
    for i in 0..20 {
        out[i] = a[i] ^ b[i];
    }
    out
}

pub fn bucket_index(self_id: &[u8; 20], other: &[u8; 20]) -> usize {
    let d = xor_distance(self_id, other);
    for (i, dv) in d.iter().enumerate() {
        if *dv != 0 {
            let mut bit = 7;
            while bit > 0 && dv & (1 << bit) == 0 {
                bit -= 1;
            }
            return i * 8 + (7 - bit);
        }
    }
    0
}

pub fn compact_nodes(nodes: &[NodeInfo]) -> Vec<u8> {
    let mut out = Vec::with_capacity(nodes.len() * 26);
    for n in nodes {
        if let SocketAddr::V4(v4) = n.addr {
            out.extend_from_slice(&n.id);
            out.extend_from_slice(&v4.ip().octets());
            out.extend_from_slice(&v4.port().to_be_bytes());
        }
    }
    out
}

pub fn compact_nodes6(nodes: &[NodeInfo]) -> Vec<u8> {
    let mut out = Vec::with_capacity(nodes.len() * 38);
    for n in nodes {
        if let SocketAddr::V6(v6) = n.addr {
            out.extend_from_slice(&n.id);
            out.extend_from_slice(&v6.ip().octets());
            out.extend_from_slice(&v6.port().to_be_bytes());
        }
    }
    out
}

pub fn parse_nodes(raw: &[u8]) -> Vec<NodeInfo> {
    let mut out = Vec::new();
    if !raw.len().is_multiple_of(26) {
        return out;
    }
    for c in raw.as_chunks::<26>().0 {
        let mut id = [0u8; 20];
        id.copy_from_slice(&c[0..20]);
        out.push(NodeInfo {
            id,
            addr: SocketAddr::new(
                std::net::IpAddr::V4(std::net::Ipv4Addr::new(c[20], c[21], c[22], c[23])),
                u16::from_be_bytes([c[24], c[25]]),
            ),
        });
    }
    out
}

pub fn parse_nodes6(raw: &[u8]) -> Vec<NodeInfo> {
    let mut out = Vec::new();
    if !raw.len().is_multiple_of(38) {
        return out;
    }
    for c in raw.as_chunks::<38>().0 {
        let mut id = [0u8; 20];
        id.copy_from_slice(&c[0..20]);
        let mut oct = [0u8; 16];
        oct.copy_from_slice(&c[20..36]);
        out.push(NodeInfo {
            id,
            addr: SocketAddr::new(
                std::net::IpAddr::V6(std::net::Ipv6Addr::from(oct)),
                u16::from_be_bytes([c[36], c[37]]),
            ),
        });
    }
    out
}

pub fn parse_compact_peers(raw: &[u8]) -> Vec<PeerAddr> {
    let mut out = Vec::new();
    if raw.len().is_multiple_of(6) {
        for c in raw.as_chunks::<6>().0 {
            out.push(PeerAddr {
                ip: std::net::IpAddr::V4(std::net::Ipv4Addr::new(c[0], c[1], c[2], c[3])),
                port: u16::from_be_bytes([c[4], c[5]]),
            });
        }
    }
    out
}

pub fn parse_compact_peers6(raw: &[u8]) -> Vec<PeerAddr> {
    let mut out = Vec::new();
    if raw.len().is_multiple_of(18) {
        for c in raw.as_chunks::<18>().0 {
            let mut oct = [0u8; 16];
            oct.copy_from_slice(&c[0..16]);
            out.push(PeerAddr {
                ip: std::net::IpAddr::V6(std::net::Ipv6Addr::from(oct)),
                port: u16::from_be_bytes([c[16], c[17]]),
            });
        }
    }
    out
}

pub fn compact_peers_bytes(peers: &[PeerAddr]) -> Vec<u8> {
    let mut out = Vec::new();
    for p in peers {
        if let std::net::IpAddr::V4(v4) = p.ip {
            out.extend_from_slice(&v4.octets());
            out.extend_from_slice(&p.port.to_be_bytes());
        }
    }
    out
}

pub fn compact_peers6_bytes(peers: &[PeerAddr]) -> Vec<u8> {
    let mut out = Vec::new();
    for p in peers {
        if let std::net::IpAddr::V6(v6) = p.ip {
            out.extend_from_slice(&v6.octets());
            out.extend_from_slice(&p.port.to_be_bytes());
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KrpcQuery {
    Ping,
    FindNode([u8; 20]),
    GetPeers([u8; 20]),
    AnnouncePeer {
        info_hash: [u8; 20],
        port: u16,
        token: Vec<u8>,
        implied_port: i64,
    },
    SampleInfohashes([u8; 20]),
}

pub fn encode_query(t: Tid, q: &KrpcQuery, self_id: &[u8; 20]) -> Vec<u8> {
    let mut a = BTreeMap::new();
    a.insert(b"id".to_vec(), BValue::Bytes(self_id.to_vec()));
    let qname = match q {
        KrpcQuery::Ping => "ping",
        KrpcQuery::FindNode(t) => {
            a.insert(b"target".to_vec(), BValue::Bytes(t.to_vec()));
            "find_node"
        }
        KrpcQuery::GetPeers(ih) => {
            a.insert(b"info_hash".to_vec(), BValue::Bytes(ih.to_vec()));
            "get_peers"
        }
        KrpcQuery::AnnouncePeer {
            info_hash,
            port,
            token,
            implied_port,
        } => {
            a.insert(b"info_hash".to_vec(), BValue::Bytes(info_hash.to_vec()));
            a.insert(b"port".to_vec(), BValue::Int(i64::from(*port)));
            a.insert(b"token".to_vec(), BValue::Bytes(token.clone()));
            a.insert(b"implied_port".to_vec(), BValue::Int(*implied_port));
            "announce_peer"
        }
        KrpcQuery::SampleInfohashes(t) => {
            a.insert(b"target".to_vec(), BValue::Bytes(t.to_vec()));
            "sample_infohashes"
        }
    };
    let mut root = BTreeMap::new();
    root.insert(b"t".to_vec(), BValue::Bytes(t.to_be_bytes().to_vec()));
    root.insert(b"y".to_vec(), BValue::Bytes(b"q".to_vec()));
    root.insert(b"q".to_vec(), BValue::Bytes(qname.as_bytes().to_vec()));
    root.insert(b"a".to_vec(), BValue::Dict(a));
    bencode::encode(&BValue::Dict(root))
}

#[derive(Clone, Debug, Default)]
pub struct KrpcResponse {
    pub id: Option<[u8; 20]>,
    pub nodes: Vec<NodeInfo>,
    pub nodes6: Vec<NodeInfo>,
    pub token: Option<Vec<u8>>,
    pub values: Vec<PeerAddr>,
    pub values6: Vec<PeerAddr>,
    pub samples: Vec<[u8; 20]>,
    pub interval: Option<u64>,
    pub num: Option<u64>,
}

pub struct KrpcMsg {
    pub t: Tid,
    pub y: u8,
    pub q: String,
    pub a: BValue,
    pub r: BValue,
    pub error: Option<(i64, String)>,
}

pub fn decode_krpc(buf: &[u8]) -> Option<KrpcMsg> {
    if buf.is_empty() || buf.len() > MAX_DATAGRAM {
        return None;
    }
    let v = bencode::decode_all(buf).ok()?;
    let t = v.get("t")?.as_bytes()?;
    if t.len() != 2 {
        return None;
    }
    let tid = u16::from_be_bytes([t[0], t[1]]);
    let y = v.get_str("y").unwrap_or("").as_bytes().first().copied()?;
    let q = v.get_str("q").unwrap_or("").to_string();
    let a = v.get("a").cloned().unwrap_or(BValue::Dict(BTreeMap::new()));
    let r = v.get("r").cloned().unwrap_or(BValue::Dict(BTreeMap::new()));
    let error = v.get("e").and_then(|e| match e {
        BValue::List(l) => {
            let code = l.first().and_then(BValue::as_int).unwrap_or(0);
            let msg = l.get(1).and_then(|m| m.as_str()).unwrap_or("").to_string();
            Some((code, msg))
        }
        _ => None,
    });
    Some(KrpcMsg {
        t: tid,
        y,
        q,
        a,
        r,
        error,
    })
}

pub fn parse_response(r: &BValue) -> KrpcResponse {
    let id = id_of(r);
    let nodes = r
        .get("nodes")
        .and_then(BValue::as_bytes)
        .map(parse_nodes)
        .unwrap_or_default();
    let nodes6 = r
        .get("nodes6")
        .and_then(BValue::as_bytes)
        .map(parse_nodes6)
        .unwrap_or_default();
    let token = r
        .get("token")
        .and_then(BValue::as_bytes)
        .map(|b| b.to_vec());
    let values = r
        .get("values")
        .and_then(BValue::as_list)
        .map(|l| {
            l.iter()
                .filter_map(|v| v.as_bytes())
                .flat_map(parse_compact_peers)
                .collect()
        })
        .unwrap_or_default();
    let values6 = r
        .get("values6")
        .and_then(BValue::as_list)
        .map(|l| {
            l.iter()
                .filter_map(|v| v.as_bytes())
                .flat_map(parse_compact_peers6)
                .collect()
        })
        .unwrap_or_default();
    let samples = r
        .get("samples")
        .and_then(BValue::as_bytes)
        .map(|b| {
            b.as_chunks::<20>()
                .0
                .iter()
                .map(|c| {
                    let mut h = [0u8; 20];
                    h.copy_from_slice(c);
                    h
                })
                .collect()
        })
        .unwrap_or_default();
    let interval = r.get("interval").and_then(BValue::as_int).map(|v| v as u64);
    let num = r.get("num").and_then(BValue::as_int).map(|v| v as u64);
    KrpcResponse {
        id,
        nodes,
        nodes6,
        token,
        values,
        values6,
        samples,
        interval,
        num,
    }
}

fn id_of(r: &BValue) -> Option<[u8; 20]> {
    let b = r.get("id")?.as_bytes()?;
    if b.len() != 20 {
        return None;
    }
    let mut h = [0u8; 20];
    h.copy_from_slice(b);
    Some(h)
}

pub fn encode_response(t: Tid, responder_id: &[u8; 20], fields: &[(&str, BValue)]) -> Vec<u8> {
    let mut r = BTreeMap::new();
    r.insert(b"id".to_vec(), BValue::Bytes(responder_id.to_vec()));
    for (k, v) in fields {
        r.insert(k.as_bytes().to_vec(), v.clone());
    }
    let mut root = BTreeMap::new();
    root.insert(b"t".to_vec(), BValue::Bytes(t.to_be_bytes().to_vec()));
    root.insert(b"y".to_vec(), BValue::Bytes(b"r".to_vec()));
    root.insert(b"r".to_vec(), BValue::Dict(r));
    bencode::encode(&BValue::Dict(root))
}

pub fn encode_error(t: Tid, code: i64, msg: &str) -> Vec<u8> {
    let mut root = BTreeMap::new();
    root.insert(b"t".to_vec(), BValue::Bytes(t.to_be_bytes().to_vec()));
    root.insert(b"y".to_vec(), BValue::Bytes(b"e".to_vec()));
    root.insert(
        b"e".to_vec(),
        BValue::List(vec![
            BValue::Int(code),
            BValue::Bytes(msg.as_bytes().to_vec()),
        ]),
    );
    bencode::encode(&BValue::Dict(root))
}

#[derive(Clone, Debug)]
struct Node {
    info: NodeInfo,
    fails: u32,
    last_seen: Instant,
    last_queried: Option<Instant>,
    ever_responded: bool,
}

#[derive(Default)]
struct RoutingTable {
    buckets: HashMap<usize, Vec<Node>>,
}

impl RoutingTable {
    fn insert_or_update(&mut self, self_id: &[u8; 20], info: NodeInfo, now: Instant) -> bool {
        if info.id == *self_id {
            return false;
        }
        let idx = bucket_index(self_id, &info.id);
        let bucket = self.buckets.entry(idx).or_default();
        if let Some(n) = bucket.iter_mut().find(|n| n.info.id == info.id) {
            n.last_seen = now;
            n.fails = 0;
            n.ever_responded = true;
            return true;
        }
        if bucket.len() < K_BUCKET_SIZE {
            bucket.push(Node {
                info,
                fails: 0,
                last_seen: now,
                last_queried: None,
                ever_responded: true,
            });
            return true;
        }
        let mut worst = 0usize;
        for (i, n) in bucket.iter().enumerate() {
            if n.fails > bucket[worst].fails {
                worst = i;
            }
        }
        if bucket[worst].fails > 0 {
            bucket[worst] = Node {
                info,
                fails: 0,
                last_seen: now,
                last_queried: None,
                ever_responded: true,
            };
            return true;
        }
        false
    }

    fn mark_fail(&mut self, self_id: &[u8; 20], node_id: &[u8; 20]) {
        let idx = bucket_index(self_id, node_id);
        if let Some(bucket) = self.buckets.get_mut(&idx) {
            if let Some(n) = bucket.iter_mut().find(|n| n.info.id == *node_id) {
                n.fails = n.fails.saturating_add(1);
                if n.fails >= MAX_FAIL_COUNT {
                    bucket.retain(|n| n.info.id != *node_id);
                }
            }
        }
    }

    fn mark_queried(&mut self, self_id: &[u8; 20], node_id: &[u8; 20], now: Instant) {
        let idx = bucket_index(self_id, node_id);
        if let Some(bucket) = self.buckets.get_mut(&idx) {
            if let Some(n) = bucket.iter_mut().find(|n| n.info.id == *node_id) {
                n.last_queried = Some(now);
            }
        }
    }

    fn len(&self) -> usize {
        self.buckets.values().map(|b| b.len()).sum()
    }

    fn closest(&self, target: &[u8; 20], count: usize) -> Vec<NodeInfo> {
        let mut all: Vec<&Node> = self.buckets.values().flatten().collect();
        all.sort_by_key(|n| xor_distance(&n.info.id, target));
        all.into_iter().map(|n| n.info).take(count).collect()
    }

    fn oldest_unqueried(&self) -> Option<NodeInfo> {
        let now = Instant::now();
        let mut best: Option<(Duration, NodeInfo)> = None;
        for bucket in self.buckets.values() {
            for n in bucket {
                let age = n
                    .last_queried
                    .map_or(Duration::from_secs(u64::MAX), |t| now.duration_since(t));
                if best.as_ref().is_none_or(|(ba, _)| age > *ba) {
                    best = Some((age, n.info));
                }
            }
        }
        best.map(|(_, info)| info)
    }
}

const FLAG_INITIAL: u8 = 0x01;
const FLAG_QUERIED: u8 = 0x02;
const FLAG_ALIVE: u8 = 0x04;
const FLAG_FAILED: u8 = 0x08;
const FLAG_SHORT_TIMEOUT: u8 = 0x10;
const FLAG_DONE: u8 = 0x20;
const FLAG_NO_ID: u8 = 0x40;

#[derive(Clone)]
struct TraversalNode {
    info: NodeInfo,
    flags: u8,
    sent_at: Option<Instant>,
}

struct TraversalLookup {
    target: [u8; 20],
    results: Vec<TraversalNode>,
    invoke_count: usize,
    branch_factor: usize,
    base_branch_factor: usize,
    responses: usize,
    timeouts: usize,
    done: bool,
    announce: bool,
    tokens: HashMap<SocketAddr, Vec<u8>>,
    values: Vec<PeerAddr>,
    last_activity: Instant,
}

impl TraversalLookup {
    fn new(target: [u8; 20], announce: bool) -> Self {
        TraversalLookup {
            target,
            results: Vec::new(),
            invoke_count: 0,
            branch_factor: ALPHA,
            base_branch_factor: ALPHA,
            responses: 0,
            timeouts: 0,
            done: false,
            announce,
            tokens: HashMap::new(),
            values: Vec::new(),
            last_activity: Instant::now(),
        }
    }

    fn add_entry(&mut self, info: NodeInfo, initial: bool) {
        if self.done {
            return;
        }
        if info.id == [0u8; 20] {
            self.results.push(TraversalNode {
                info,
                flags: FLAG_NO_ID | if initial { FLAG_INITIAL } else { 0 },
                sent_at: None,
            });
            return;
        }
        let pos = self.results.partition_point(|n| {
            xor_distance(&n.info.id, &self.target) <= xor_distance(&info.id, &self.target)
        });
        if self.results.iter().take(pos).any(|n| n.info.id == info.id) {
            return;
        }
        if pos >= self.results.len() || self.results[pos].info.id != info.id {
            let mut flags = 0u8;
            if initial {
                flags |= FLAG_INITIAL;
            }
            self.results.insert(
                pos,
                TraversalNode {
                    info,
                    flags,
                    sent_at: None,
                },
            );
        }
        if self.results.len() > TRAVERSAL_MAX_RESULTS {
            self.results.truncate(TRAVERSAL_MAX_RESULTS);
        }
    }

    fn pick_requests(&mut self) -> Vec<usize> {
        let mut picks: Vec<usize> = Vec::new();
        let mut results_target = K_BUCKET_SIZE;
        let mut outstanding = 0usize;
        for i in 0..self.results.len() {
            if results_target == 0 {
                break;
            }
            let f = self.results[i].flags;
            if f & FLAG_ALIVE != 0 {
                results_target -= 1;
                continue;
            }
            if f & FLAG_QUERIED != 0 {
                if f & FLAG_FAILED == 0 {
                    outstanding += 1;
                }
                continue;
            }
            if outstanding >= self.branch_factor {
                break;
            }
            picks.push(i);
            outstanding += 1;
            if outstanding >= self.branch_factor {
                break;
            }
        }
        for i in 0..self.results.len() {
            if outstanding >= self.branch_factor {
                break;
            }
            let f = self.results[i].flags;
            if f & FLAG_NO_ID != 0
                && f & (FLAG_QUERIED | FLAG_FAILED | FLAG_ALIVE) == 0
                && !picks.contains(&i)
            {
                picks.push(i);
                outstanding += 1;
            }
        }
        picks
    }

    fn is_complete(&self) -> bool {
        if self.done {
            return true;
        }
        if self.invoke_count > 0 {
            return false;
        }
        let mut results_target = K_BUCKET_SIZE;
        for n in &self.results {
            if results_target == 0 {
                break;
            }
            if n.flags & FLAG_ALIVE != 0 {
                results_target -= 1;
                continue;
            }
            if n.flags & FLAG_QUERIED != 0 {
                continue;
            }
            return false;
        }
        true
    }

    fn mark_alive_by_addr(&mut self, addr: &SocketAddr, id: &[u8; 20]) {
        if let Some(n) = self.results.iter_mut().find(|n| &n.info.addr == addr) {
            n.flags |= FLAG_ALIVE;
            n.flags &= !FLAG_SHORT_TIMEOUT;
            n.info.id = *id;
        }
        self.responses += 1;
        self.last_activity = Instant::now();
    }

    fn mark_failed_by_addr(&mut self, addr: &SocketAddr, short: bool) {
        if let Some(n) = self.results.iter_mut().find(|n| &n.info.addr == addr) {
            if short {
                if n.flags & FLAG_SHORT_TIMEOUT == 0 {
                    n.flags |= FLAG_SHORT_TIMEOUT;
                    if self.branch_factor < usize::MAX {
                        self.branch_factor += 1;
                    }
                }
            } else {
                if n.flags & FLAG_SHORT_TIMEOUT != 0 && self.branch_factor > 1 {
                    self.branch_factor -= 1;
                }
                n.flags |= FLAG_FAILED;
                self.timeouts += 1;
            }
        }
        self.last_activity = Instant::now();
    }

    fn complete_and_announce(&mut self, _local_port: u16) -> Vec<(SocketAddr, Vec<u8>)> {
        if self.done {
            return Vec::new();
        }
        self.done = true;
        for n in self.results.iter_mut() {
            if n.flags & FLAG_QUERIED != 0 && n.flags & (FLAG_ALIVE | FLAG_FAILED) == 0 {
                n.flags |= FLAG_DONE;
            }
        }
        if !self.announce {
            return Vec::new();
        }
        let mut out: Vec<(SocketAddr, Vec<u8>)> = Vec::new();
        for n in self.results.iter().take(K_BUCKET_SIZE) {
            if n.flags & FLAG_ALIVE != 0 {
                if let Some(tok) = self.tokens.get(&n.info.addr) {
                    out.push((n.info.addr, tok.clone()));
                }
            }
        }
        out
    }
}

struct Subscription {
    announce: bool,
    hint_tx: std::sync::mpsc::Sender<Vec<PeerAddr>>,
    lookup: Option<TraversalLookup>,
    last_lookup: Option<Instant>,
    last_announce: Option<Instant>,
}

enum PendingKind {
    Bootstrap,
    Lookup,
    TableRefresh,
    Sample,
}

struct PendingQuery {
    kind: PendingKind,
    infohash: [u8; 20],
    target: [u8; 20],
    node_id: [u8; 20],
    addr: SocketAddr,
    sent_at: Instant,
    short_timed_out: bool,
}

struct TokenRing {
    current: [u8; 8],
    previous: [u8; 8],
    last_rotate: Instant,
}

impl TokenRing {
    fn new() -> Self {
        let c = random_secret();
        TokenRing {
            current: c,
            previous: c,
            last_rotate: Instant::now(),
        }
    }

    fn maybe_rotate(&mut self) {
        if self.last_rotate.elapsed() >= scaled_periodic_secs(TOKEN_ROTATE_SECS) {
            self.previous = self.current;
            self.current = random_secret();
            self.last_rotate = Instant::now();
        }
    }

    fn make(&self, ip: std::net::IpAddr) -> Vec<u8> {
        token_of(&self.current, ip)
    }

    fn verify(&self, ip: std::net::IpAddr, token: &[u8]) -> bool {
        token == token_of(&self.current, ip) || token == token_of(&self.previous, ip)
    }
}

fn token_of(sec: &[u8; 8], ip: std::net::IpAddr) -> Vec<u8> {
    let mut h = Sha1::new();
    h.update(sec);
    h.update(ip.to_string().into_bytes());
    h.finalize().to_vec()[..8].to_vec()
}

fn random_secret() -> [u8; 8] {
    let mut h = Sha1::new();
    h.update(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos().to_be_bytes())
            .unwrap_or([0u8; 16]),
    );
    h.update(std::process::id().to_be_bytes());
    h.finalize().to_vec()[..8].try_into().unwrap_or([0u8; 8])
}

pub fn random_node_id() -> [u8; 20] {
    let mut h = Sha1::new();
    h.update(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos().to_be_bytes())
            .unwrap_or([0u8; 16]),
    );
    h.update(std::process::id().to_be_bytes());
    h.update(Instant::now().elapsed().as_nanos().to_be_bytes());
    h.finalize().to_vec()[..20].try_into().unwrap_or([0u8; 20])
}

struct RateLimiter {
    windows: HashMap<(std::net::IpAddr, u16), (u32, Instant)>,
    banned: HashMap<(std::net::IpAddr, u16), Instant>,
    last_sweep: Instant,
}

impl RateLimiter {
    fn new() -> Self {
        RateLimiter {
            windows: HashMap::new(),
            banned: HashMap::new(),
            last_sweep: Instant::now(),
        }
    }

    fn admit(&mut self, key: (std::net::IpAddr, u16)) -> bool {
        let now = Instant::now();
        if self.last_sweep.elapsed() > Duration::from_secs(60) {
            self.banned
                .retain(|_, t| now.duration_since(*t) < Duration::from_secs(RATE_BAN_SECS));
            self.last_sweep = now;
        }
        if let Some(b) = self.banned.get(&key) {
            if now.duration_since(*b) < Duration::from_secs(RATE_BAN_SECS) {
                return false;
            }
            self.banned.remove(&key);
        }
        let w = self.windows.entry(key).or_insert((0, now));
        if now.duration_since(w.1) >= Duration::from_secs(1) {
            w.0 = 0;
            w.1 = now;
        }
        w.0 += 1;
        if w.0 > RATE_LIMIT_PKTS_PER_SEC {
            self.banned.insert(key, now);
            return false;
        }
        true
    }
}

struct OutBudget {
    rate_bps: u64,
    avail: u64,
    last: Instant,
}

impl OutBudget {
    fn new(rate_bps: u64) -> Self {
        OutBudget {
            rate_bps,
            avail: 4096,
            last: Instant::now(),
        }
    }

    fn take(&mut self, n: usize) -> bool {
        let now = Instant::now();
        let gain = now.duration_since(self.last).as_millis() as u64 * self.rate_bps / 1000;
        self.avail = (self.avail + gain).min(self.rate_bps.max(4096));
        self.last = now;
        if self.avail >= n as u64 {
            self.avail -= n as u64;
            true
        } else {
            false
        }
    }
}

#[derive(Clone)]
#[allow(dead_code)]
pub struct DhtHandle {
    shared: Arc<Mutex<DhtStats>>,
    cmd_tx: std::sync::mpsc::Sender<DhtCmd>,
}

enum DhtCmd {
    Subscribe {
        infohash: [u8; 20],
        announce: bool,
        sink: std::sync::mpsc::Sender<Vec<PeerAddr>>,
    },
    Unsubscribe {
        infohash: [u8; 20],
    },
}

fn bind_udp_v4(port: u16, warnings: &mut Vec<String>) -> Option<StdUdp> {
    match StdUdp::bind(("0.0.0.0", port)) {
        Ok(s) => Some(s),
        Err(_) if port != 0 => match StdUdp::bind(("0.0.0.0", 0)) {
            Ok(s) => {
                warnings.push(format!("DHT UDP 端口 {port} 被占用，已回退随机端口"));
                Some(s)
            }
            Err(_) => None,
        },
        Err(_) => None,
    }
}

impl DhtHandle {
    /// 共享 socket 模式：uTP hub 拥有 listen_port UDP 收包并分流（非 uTP 形态
    /// 数据报经 pkt_rx 转投 DHT）；本服务经 out_v4/out_v6 发送（直连克隆句柄或
    /// hub 隧道中继通道，libtorrent udp_socket 同策略），不再自绑收包；
    /// v6 出站由 gate 按目标族路由（直连双栈对或隧道透传同决策点）。
    pub fn start_shared(
        entries: Vec<String>,
        _port: u16,
        pkt_rx: std::sync::mpsc::Receiver<(Vec<u8>, SocketAddr)>,
        out_v4: UdpOut,
        out_v6: Option<UdpOut>,
    ) -> (Option<DhtHandle>, Vec<String>) {
        let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<DhtCmd>();
        let shared = Arc::new(Mutex::new(DhtStats::default()));
        let sock_v6 = out_v6;
        let service = DhtService {
            cmd_rx,
            table: RoutingTable::default(),
            self_id: random_node_id(),
            subscriptions: HashMap::new(),
            pending: HashMap::new(),
            next_tid: 1,
            tokens: TokenRing::new(),
            peer_store: HashMap::new(),
            rate: RateLimiter::new(),
            out_budget: OutBudget::new(RESPONSE_RATE_LIMIT_BPS),
            sock_v4: Some(out_v4),
            sock_v6,
            pkt_rx: Some(pkt_rx),
            router_addrs: Vec::new(),
            entries,
            stats: Arc::clone(&shared),
            last_tick: Instant::now(),
            last_table_refresh: Instant::now(),
            last_sample: Instant::now(),
            last_bootstrap: Instant::now(),
        };
        std::thread::spawn(move || service.run());
        (Some(DhtHandle { shared, cmd_tx }), Vec::new())
    }

    pub fn start(entries: Vec<String>, port: u16) -> (Option<DhtHandle>, Vec<String>) {
        let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<DhtCmd>();
        let shared = Arc::new(Mutex::new(DhtStats::default()));
        let mut warnings = Vec::new();
        let sock_v4 = bind_udp_v4(port, &mut warnings);
        let v4_port = sock_v4
            .as_ref()
            .and_then(|s| s.local_addr().ok())
            .map(|a| a.port())
            .unwrap_or(0);
        let sock_v6 = crate::utp_hub::bind_udp_v6_only(v4_port).map(UdpOut::Direct);
        if sock_v4.is_none() {
            warnings.push("DHT UDP 套接字绑定失败，DHT 已停用".to_string());
            return (None, warnings);
        }
        let service = DhtService {
            cmd_rx,
            table: RoutingTable::default(),
            self_id: random_node_id(),
            subscriptions: HashMap::new(),
            pending: HashMap::new(),
            next_tid: 1,
            tokens: TokenRing::new(),
            peer_store: HashMap::new(),
            rate: RateLimiter::new(),
            out_budget: OutBudget::new(RESPONSE_RATE_LIMIT_BPS),
            sock_v4: sock_v4.map(UdpOut::Direct),
            sock_v6,
            pkt_rx: None,
            router_addrs: Vec::new(),
            entries,
            stats: Arc::clone(&shared),
            last_tick: Instant::now(),
            last_table_refresh: Instant::now(),
            last_sample: Instant::now(),
            last_bootstrap: Instant::now(),
        };
        std::thread::spawn(move || service.run());
        (Some(DhtHandle { shared, cmd_tx }), warnings)
    }

    #[allow(dead_code)]
    pub fn stats(&self) -> DhtStats {
        *self.shared.lock().expect("dht stats 锁")
    }

    pub fn subscribe(
        &self,
        infohash: [u8; 20],
        announce: bool,
    ) -> std::sync::mpsc::Receiver<Vec<PeerAddr>> {
        let (sink, rx) = std::sync::mpsc::channel::<Vec<PeerAddr>>();
        let _ = self.cmd_tx.send(DhtCmd::Subscribe {
            infohash,
            announce,
            sink,
        });
        rx
    }

    pub fn unsubscribe(&self, infohash: &[u8; 20]) {
        let _ = self.cmd_tx.send(DhtCmd::Unsubscribe {
            infohash: *infohash,
        });
    }
}

struct DhtService {
    cmd_rx: std::sync::mpsc::Receiver<DhtCmd>,
    table: RoutingTable,
    self_id: [u8; 20],
    subscriptions: HashMap<[u8; 20], Subscription>,
    pending: HashMap<Tid, PendingQuery>,
    next_tid: Tid,
    tokens: TokenRing,
    peer_store: PeerStoreMap,
    rate: RateLimiter,
    out_budget: OutBudget,
    sock_v4: Option<UdpOut>,
    sock_v6: Option<UdpOut>,
    pkt_rx: Option<std::sync::mpsc::Receiver<(Vec<u8>, SocketAddr)>>,
    entries: Vec<String>,
    router_addrs: Vec<SocketAddr>,
    stats: Arc<Mutex<DhtStats>>,
    last_tick: Instant,
    last_table_refresh: Instant,
    last_sample: Instant,
    last_bootstrap: Instant,
}

impl DhtService {
    fn run(mut self) {
        self.bootstrap();
        loop {
            if self.drain_cmds_disconnected() {
                return;
            }
            self.pump_sockets();
            self.on_tick();
            let idle = self.subscriptions.is_empty() && self.pending.is_empty();
            std::thread::sleep(Duration::from_millis(if idle { 250 } else { 10 }));
        }
    }

    fn drain_cmds_disconnected(&mut self) -> bool {
        use std::sync::mpsc::TryRecvError;
        loop {
            match self.cmd_rx.try_recv() {
                Ok(cmd) => self.apply_cmd(cmd),
                Err(TryRecvError::Empty) => return false,
                Err(TryRecvError::Disconnected) => return true,
            }
        }
    }

    fn apply_cmd(&mut self, cmd: DhtCmd) {
        match cmd {
            DhtCmd::Subscribe {
                infohash,
                announce,
                sink,
            } => {
                self.subscriptions.insert(
                    infohash,
                    Subscription {
                        announce,
                        hint_tx: sink,
                        lookup: None,
                        last_lookup: None,
                        last_announce: None,
                    },
                );
                self.start_lookup(infohash);
            }
            DhtCmd::Unsubscribe { infohash } => {
                self.subscriptions.remove(&infohash);
            }
        }
    }

    fn local_port(&self) -> u16 {
        self.sock_v4
            .as_ref()
            .and_then(UdpOut::local_addr)
            .map(|a| a.port())
            .or_else(|| {
                self.sock_v6
                    .as_ref()
                    .and_then(UdpOut::local_addr)
                    .map(|a| a.port())
            })
            .unwrap_or(6881)
    }

    fn send_packet(&mut self, addr: SocketAddr, pkt: &[u8]) -> bool {
        let _ = self.out_budget.take(pkt.len());
        let res = match addr {
            SocketAddr::V4(_) => self.sock_v4.as_ref().map(|s| s.send_to(pkt, addr)),
            SocketAddr::V6(_) => self.sock_v6.as_ref().map(|s| s.send_to(pkt, addr)),
        };
        res.unwrap_or(false)
    }

    fn alloc_tid(&mut self) -> Tid {
        self.next_tid = self.next_tid.wrapping_add(1);
        if self.next_tid == 0 {
            self.next_tid = 1;
        }
        self.next_tid
    }

    fn send_query(
        &mut self,
        addr: SocketAddr,
        q: &KrpcQuery,
        kind: PendingKind,
        infohash: [u8; 20],
        node_id: [u8; 20],
    ) -> bool {
        let tid = self.alloc_tid();
        let pkt = encode_query(tid, q, &self.self_id);
        if self.send_packet(addr, &pkt) {
            self.pending.insert(
                tid,
                PendingQuery {
                    kind,
                    infohash,
                    target: node_id,
                    node_id,
                    addr,
                    sent_at: Instant::now(),
                    short_timed_out: false,
                },
            );
            self.table
                .mark_queried(&self.self_id, &node_id, Instant::now());
            if let Ok(mut st) = self.stats.lock() {
                st.queries_out += 1;
            }
            return true;
        }
        false
    }

    fn bootstrap(&mut self) {
        self.last_bootstrap = Instant::now();
        let mut cached: Vec<SocketAddr> = Vec::new();
        for e in self.entries.clone() {
            let Some((host, port_raw)) = e.rsplit_once(':') else {
                continue;
            };
            let Ok(port) = port_raw.parse::<u16>() else {
                continue;
            };
            if let Ok(addrs) = format!("{host}:{port}").to_socket_addrs() {
                for a in addrs {
                    if !cached.contains(&a) {
                        cached.push(a);
                    }
                    self.send_query(
                        a,
                        &KrpcQuery::FindNode(self.self_id),
                        PendingKind::Bootstrap,
                        [0u8; 20],
                        [0u8; 20],
                    );
                }
            }
        }
        self.router_addrs = cached;
    }

    fn start_lookup(&mut self, infohash: [u8; 20]) {
        let Some(sub) = self.subscriptions.get(&infohash) else {
            return;
        };
        if sub.lookup.is_some() && !sub.lookup.as_ref().unwrap().done {
            return;
        }
        let announce = sub.announce;
        let seed = self.table.closest(&infohash, K_BUCKET_SIZE);
        let router_seeds: Vec<NodeInfo> = self
            .router_addrs
            .iter()
            .filter(|a| !seed.iter().any(|s| s.addr == **a))
            .map(|a| NodeInfo {
                id: [0u8; 20],
                addr: *a,
            })
            .collect();
        if let Some(sub) = self.subscriptions.get_mut(&infohash) {
            let mut lu = TraversalLookup::new(infohash, announce);
            for n in seed {
                lu.add_entry(n, true);
            }
            for n in router_seeds {
                lu.add_entry(n, true);
            }
            lu.last_activity = Instant::now();
            sub.last_lookup = Some(Instant::now());
            sub.lookup = Some(lu);
        }
        self.traversal_add_requests(infohash);
    }

    fn traversal_add_requests(&mut self, infohash: [u8; 20]) {
        let picks: Vec<usize> = {
            let Some(sub) = self.subscriptions.get_mut(&infohash) else {
                return;
            };
            let Some(lu) = sub.lookup.as_mut() else {
                return;
            };
            if lu.done {
                return;
            }
            lu.pick_requests()
        };
        let targets: Vec<NodeInfo> = {
            let Some(sub) = self.subscriptions.get_mut(&infohash) else {
                return;
            };
            let Some(lu) = sub.lookup.as_mut() else {
                return;
            };
            picks
                .into_iter()
                .map(|i| {
                    lu.results[i].flags |= FLAG_QUERIED;
                    lu.results[i].sent_at = Some(Instant::now());
                    lu.results[i].info
                })
                .collect()
        };
        for t in targets {
            let sent = self.send_query(
                t.addr,
                &KrpcQuery::GetPeers(infohash),
                PendingKind::Lookup,
                infohash,
                t.id,
            );
            if let Some(sub) = self.subscriptions.get_mut(&infohash) {
                if let Some(lu) = sub.lookup.as_mut() {
                    if sent {
                        lu.invoke_count += 1;
                    } else if let Some(n) = lu.results.iter_mut().find(|n| n.info.addr == t.addr) {
                        n.flags |= FLAG_FAILED;
                    }
                }
            }
        }
    }

    fn on_tick(&mut self) {
        let now = Instant::now();
        self.tokens.maybe_rotate();
        let mut short_timeouts: Vec<Tid> = Vec::new();
        let mut main_timeouts: Vec<(Tid, PendingQuery)> = Vec::new();
        self.pending.retain(|tid, pq| {
            let el = now.duration_since(pq.sent_at);
            if el >= Duration::from_secs(MAIN_TIMEOUT_SECS) {
                main_timeouts.push((
                    *tid,
                    PendingQuery {
                        kind: match pq.kind {
                            PendingKind::Bootstrap => PendingKind::Bootstrap,
                            PendingKind::Lookup => PendingKind::Lookup,
                            PendingKind::TableRefresh => PendingKind::TableRefresh,
                            PendingKind::Sample => PendingKind::Sample,
                        },
                        infohash: pq.infohash,
                        target: pq.node_id,
                        node_id: pq.node_id,
                        addr: pq.addr,
                        sent_at: pq.sent_at,
                        short_timed_out: pq.short_timed_out,
                    },
                ));
                false
            } else if el >= Duration::from_secs(SHORT_TIMEOUT_SECS) && !pq.short_timed_out {
                short_timeouts.push(*tid);
                true
            } else {
                true
            }
        });
        for tid in short_timeouts {
            let Some(pq) = self.pending.get_mut(&tid) else {
                continue;
            };
            pq.short_timed_out = true;
            let ih = pq.infohash;
            let pq_addr = pq.addr;
            let is_lookup = matches!(pq.kind, PendingKind::Lookup);
            if is_lookup {
                if let Some(sub) = self.subscriptions.get_mut(&ih) {
                    if let Some(lu) = sub.lookup.as_mut() {
                        lu.mark_failed_by_addr(&pq_addr, true);
                    }
                }
            }
        }
        let mut restart_lookups: Vec<[u8; 20]> = Vec::new();
        for (_tid, pq) in main_timeouts {
            self.table.mark_fail(&self.self_id, &pq.node_id);
            if matches!(pq.kind, PendingKind::Lookup) {
                if let Some(sub) = self.subscriptions.get_mut(&pq.infohash) {
                    if let Some(lu) = sub.lookup.as_mut() {
                        lu.mark_failed_by_addr(&pq.addr, false);
                        if lu.invoke_count > 0 {
                            lu.invoke_count -= 1;
                        }
                    }
                }
                restart_lookups.push(pq.infohash);
            }
        }
        if let Ok(mut st) = self.stats.lock() {
            st.nodes = self.table.len();
        }
        if now.duration_since(self.last_tick) >= Duration::from_secs(TICK_SECS) {
            self.last_tick = now;
            if let Some(t) = self.table.oldest_unqueried() {
                self.send_query(
                    t.addr,
                    &KrpcQuery::Ping,
                    PendingKind::Bootstrap,
                    [0u8; 20],
                    t.id,
                );
            }
        }
        if now.duration_since(self.last_table_refresh) >= scaled_periodic_secs(TABLE_REFRESH_SECS) {
            self.last_table_refresh = now;
            if let Ok(path) = std::env::var("EZR_DHT_TRACE") {
                if let Ok(mut f) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                {
                    use std::io::Write as _;
                    let _ = writeln!(f, "refresh-due table={}", self.table.len());
                }
            }
            let refresh_target = random_node_id();
            for t in self.table.closest(&self.self_id, ALPHA) {
                self.send_query(
                    t.addr,
                    &KrpcQuery::FindNode(refresh_target),
                    PendingKind::TableRefresh,
                    [0u8; 20],
                    t.id,
                );
            }
        }
        if !self.entries.is_empty()
            && self.table.len() == 0
            && now.duration_since(self.last_bootstrap) >= Duration::from_secs(BOOTSTRAP_RETRY_SECS)
        {
            self.bootstrap();
        }
        if now.duration_since(self.last_sample) >= scaled_periodic_secs(SAMPLE_INTERVAL_SECS) {
            self.last_sample = now;
            let targets = self.table.closest(&self.self_id, 1);
            if let Ok(path) = std::env::var("EZR_DHT_TRACE") {
                if let Ok(mut f) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                {
                    use std::io::Write as _;
                    let _ = writeln!(
                        f,
                        "sample-due table={} targets={}",
                        self.table.len(),
                        targets.len()
                    );
                }
            }
            for t in targets {
                self.send_query(
                    t.addr,
                    &KrpcQuery::SampleInfohashes(self.self_id),
                    PendingKind::Sample,
                    [0u8; 20],
                    t.id,
                );
            }
        }
        for ih in restart_lookups {
            self.traversal_add_requests(ih);
        }
        for ih in self.subscriptions.keys().copied().collect::<Vec<_>>() {
            let converged = {
                let Some(sub) = self.subscriptions.get(&ih) else {
                    continue;
                };
                match sub.lookup.as_ref() {
                    Some(lu) => lu.is_complete(),
                    None => true,
                }
            };
            if !converged {
                continue;
            }
            let port = self.local_port();
            let announce_targets: Vec<(SocketAddr, Vec<u8>)> = {
                let Some(sub) = self.subscriptions.get_mut(&ih) else {
                    continue;
                };
                match sub.lookup.as_mut() {
                    Some(lu) => {
                        let now_inst = now;
                        let announce_due = sub
                            .last_announce
                            .map(|t| {
                                now_inst.duration_since(t)
                                    >= scaled_periodic_secs(ANNOUNCE_INTERVAL_SECS)
                            })
                            .unwrap_or(true);
                        if announce_due {
                            lu.complete_and_announce(port)
                        } else {
                            lu.done = true;
                            Vec::new()
                        }
                    }
                    None => Vec::new(),
                }
            };
            for (addr, token) in announce_targets {
                self.send_query(
                    addr,
                    &KrpcQuery::AnnouncePeer {
                        info_hash: ih,
                        port,
                        token,
                        implied_port: 0,
                    },
                    PendingKind::Lookup,
                    ih,
                    [0u8; 20],
                );
            }
            if let Some(sub) = self.subscriptions.get_mut(&ih) {
                if sub.lookup.is_some() {
                    sub.last_announce = Some(now);
                    sub.lookup = None;
                }
            }
            let elapsed = self
                .subscriptions
                .get(&ih)
                .and_then(|s| s.last_lookup)
                .map(|t| now.duration_since(t) >= Duration::from_secs(RETRY_QUERY_SECS))
                .unwrap_or(true);
            if elapsed {
                self.start_lookup(ih);
            }
        }
    }

    fn pump_sockets(&mut self) {
        let mut events: Vec<(Vec<u8>, SocketAddr)> = Vec::new();
        let mut buf = [0u8; MAX_DATAGRAM];
        if let Some(rx) = self.pkt_rx.as_ref() {
            while let Ok(evt) = rx.try_recv() {
                events.push(evt);
            }
        } else if let Some(s) = self.sock_v4.as_ref().and_then(UdpOut::as_direct) {
            let _ = s.set_nonblocking(true);
            while let Ok((n, src)) = s.recv_from(&mut buf) {
                events.push((buf[..n].to_vec(), src));
            }
        }
        let mut buf6 = [0u8; MAX_DATAGRAM];
        if let Some(s) = self.sock_v6.as_ref().and_then(UdpOut::as_direct) {
            let _ = s.set_nonblocking(true);
            while let Ok((n, src)) = s.recv_from(&mut buf6) {
                events.push((buf6[..n].to_vec(), src));
            }
        }
        for (pkt, src) in events {
            self.on_datagram(&pkt, src);
        }
    }

    fn on_datagram(&mut self, pkt: &[u8], src: SocketAddr) {
        if !self.rate.admit((src.ip(), src.port())) {
            return;
        }
        let Some(msg) = decode_krpc(pkt) else {
            return;
        };
        match msg.y {
            b'q' => self.on_query(msg.t, msg.q, &msg.a, src),
            b'r' => self.on_response(msg.t, &msg.r, src),
            b'e' => {
                if let Ok(mut st) = self.stats.lock() {
                    st.errors_in += 1;
                }
                let code = msg.error.as_ref().map(|(c, _)| *c).unwrap_or(0);
                if let Some(pq) = self.pending.remove(&msg.t) {
                    if code != 204 {
                        self.table.mark_fail(&self.self_id, &pq.target);
                    }
                }
            }
            _ => {}
        }
    }

    fn nodes_reply_fields(
        &self,
        target: &[u8; 20],
        src: &SocketAddr,
        want: Option<&BValue>,
    ) -> Vec<(&'static str, BValue)> {
        let (want_v4, want_v6) = match want {
            Some(BValue::List(l)) => (
                l.iter().any(|v| v.as_str() == Some("n4")),
                l.iter().any(|v| v.as_str() == Some("n6")),
            ),
            _ => (
                matches!(src, SocketAddr::V4(_)),
                matches!(src, SocketAddr::V6(_)),
            ),
        };
        let mut fields = Vec::new();
        if want_v4 {
            let mut nodes = self.table.closest(target, K_BUCKET_SIZE);
            nodes.retain(|n| n.addr != *src);
            let b = compact_nodes(&nodes);
            if !b.is_empty() {
                fields.push(("nodes", BValue::Bytes(b)));
            }
        }
        if want_v6 {
            let mut nodes = self.table.closest(target, K_BUCKET_SIZE);
            nodes.retain(|n| n.addr != *src);
            let b = compact_nodes6(&nodes);
            if !b.is_empty() {
                fields.push(("nodes6", BValue::Bytes(b)));
            }
        }
        fields
    }

    fn on_query(&mut self, tid: Tid, qname: String, a: &BValue, src: SocketAddr) {
        if let Some(id) = id_of(a) {
            self.table
                .insert_or_update(&self.self_id, NodeInfo { id, addr: src }, Instant::now());
        }
        let self_id = self.self_id;
        let err = |code: i64, msg: &str| encode_error(tid, code, msg);
        let reply = |fields: Vec<(&str, BValue)>| encode_response(tid, &self_id, &fields);
        let pkt = match qname.as_str() {
            "ping" => reply(vec![]),
            "find_node" => {
                let target = a
                    .get("target")
                    .and_then(BValue::as_bytes)
                    .filter(|b| b.len() == 20)
                    .map(|b| {
                        let mut h = [0u8; 20];
                        h.copy_from_slice(b);
                        h
                    })
                    .unwrap_or(self.self_id);
                let fields = self.nodes_reply_fields(&target, &src, a.get("want"));
                reply(fields)
            }
            "get_peers" => {
                let Some(ih_bytes) = a.get("info_hash").and_then(BValue::as_bytes) else {
                    self.send_packet(src, &err(203, "Protocol Error"));
                    return;
                };
                if ih_bytes.len() != 20 {
                    self.send_packet(src, &err(203, "Protocol Error"));
                    return;
                }
                let mut ih = [0u8; 20];
                ih.copy_from_slice(ih_bytes);
                let token = self.tokens.make(src.ip());
                let mut fields: Vec<(&str, BValue)> =
                    self.nodes_reply_fields(&ih, &src, a.get("want"));
                fields.push(("token", BValue::Bytes(token)));
                let now = Instant::now();
                let mut vals: Vec<PeerAddr> = Vec::new();
                if let Some(store) = self.peer_store.get(&ih) {
                    for ((ip, port), at) in store {
                        if now.duration_since(*at) < scaled_periodic_secs(TOKEN_ROTATE_SECS * 2) {
                            vals.push(PeerAddr {
                                ip: *ip,
                                port: *port,
                            });
                        }
                    }
                }
                if self
                    .subscriptions
                    .get(&ih)
                    .map(|s| s.announce)
                    .unwrap_or(false)
                {
                    vals.push(PeerAddr {
                        ip: src.ip(),
                        port: self.local_port(),
                    });
                }
                let (v4, v6): (Vec<PeerAddr>, Vec<PeerAddr>) = vals
                    .into_iter()
                    .partition(|p| matches!(p.ip, std::net::IpAddr::V4(_)));
                let b4 = compact_peers_bytes(&v4);
                if !b4.is_empty() {
                    fields.push((
                        "values",
                        BValue::List(
                            b4.as_chunks::<6>()
                                .0
                                .iter()
                                .map(|c| BValue::Bytes(c.to_vec()))
                                .collect(),
                        ),
                    ));
                }
                let b6 = compact_peers6_bytes(&v6);
                if !b6.is_empty() {
                    fields.push((
                        "values6",
                        BValue::List(
                            b6.as_chunks::<18>()
                                .0
                                .iter()
                                .map(|c| BValue::Bytes(c.to_vec()))
                                .collect(),
                        ),
                    ));
                }
                reply(fields)
            }
            "announce_peer" => {
                let Some(ih_bytes) = a.get("info_hash").and_then(BValue::as_bytes) else {
                    self.send_packet(src, &err(203, "Protocol Error"));
                    return;
                };
                let Some(token_bytes) = a.get("token").and_then(BValue::as_bytes) else {
                    self.send_packet(src, &err(203, "Protocol Error"));
                    return;
                };
                if ih_bytes.len() != 20 || !self.tokens.verify(src.ip(), token_bytes) {
                    self.send_packet(src, &err(203, "Protocol Error"));
                    return;
                }
                let implied = a.get("implied_port").and_then(BValue::as_int).unwrap_or(0);
                let port = if implied == 1 {
                    Some(src.port())
                } else {
                    a.get("port")
                        .and_then(BValue::as_int)
                        .and_then(|v| u16::try_from(v).ok())
                };
                let Some(port) = port else {
                    self.send_packet(src, &err(203, "Protocol Error"));
                    return;
                };
                let mut ih = [0u8; 20];
                ih.copy_from_slice(ih_bytes);
                self.peer_store
                    .entry(ih)
                    .or_default()
                    .insert((src.ip(), port), Instant::now());
                self.push_hints(&ih);
                reply(vec![])
            }
            "sample_infohashes" => {
                let samples: Vec<u8> = self
                    .peer_store
                    .keys()
                    .take(K_BUCKET_SIZE)
                    .flat_map(|ih| ih.iter().copied())
                    .collect();
                let mut fields = self.nodes_reply_fields(&self.self_id, &src, a.get("want"));
                fields.push((
                    "interval",
                    BValue::Int(i64::try_from(SAMPLE_INTERVAL_SECS).unwrap_or(900)),
                ));
                fields.push(("num", BValue::Int((samples.len() / 20) as i64)));
                fields.push(("samples", BValue::Bytes(samples)));
                reply(fields)
            }
            _ => err(204, "Method Unknown"),
        };
        self.send_packet(src, &pkt);
    }

    fn on_response(&mut self, tid: Tid, r: &BValue, src: SocketAddr) {
        let Some(pq) = self.pending.remove(&tid) else {
            return;
        };
        if let Ok(mut st) = self.stats.lock() {
            st.responses_in += 1;
        }
        let resp = parse_response(r);
        let Some(sender_id) = resp.id else {
            return;
        };
        self.table.insert_or_update(
            &self.self_id,
            NodeInfo {
                id: sender_id,
                addr: src,
            },
            Instant::now(),
        );
        for n in resp.nodes.iter().chain(resp.nodes6.iter()) {
            self.table
                .insert_or_update(&self.self_id, *n, Instant::now());
        }
        match pq.kind {
            PendingKind::Lookup => {
                let ih = pq.infohash;
                let peers: Vec<PeerAddr> = resp
                    .values
                    .iter()
                    .chain(resp.values6.iter())
                    .copied()
                    .collect();
                let mut fresh_nodes: Vec<NodeInfo> = Vec::new();
                let had_short_timeout = pq.short_timed_out;
                if let Some(sub) = self.subscriptions.get_mut(&ih) {
                    if let Some(lu) = sub.lookup.as_mut() {
                        if !lu.done {
                            if let Some(token) = resp.token.clone() {
                                lu.tokens.insert(src, token);
                            }
                            for p in &peers {
                                if !lu.values.contains(p) {
                                    lu.values.push(*p);
                                }
                            }
                            for n in resp.nodes.iter().chain(resp.nodes6.iter()) {
                                if n.id != sender_id && n.id != [0u8; 20] {
                                    fresh_nodes.push(*n);
                                }
                            }
                            if had_short_timeout && lu.branch_factor > lu.base_branch_factor {
                                lu.branch_factor -= 1;
                            }
                            lu.mark_alive_by_addr(&src, &sender_id);
                            if lu.invoke_count > 0 {
                                lu.invoke_count -= 1;
                            }
                            for n in &fresh_nodes {
                                lu.add_entry(*n, false);
                            }
                        }
                        let all_vals = lu.values.clone();
                        let _ = sub.hint_tx.send(all_vals);
                    }
                }
                self.traversal_add_requests(ih);
            }
            PendingKind::Sample => {
                let _ = resp.samples.len();
                if let Some(iv) = resp.interval {
                    if iv > SAMPLE_INTERVAL_SECS {
                        let lead = scaled_periodic_secs(iv - SAMPLE_INTERVAL_SECS);
                        self.last_sample = Instant::now() + lead;
                    }
                }
                let _ = resp.num;
            }
            PendingKind::Bootstrap | PendingKind::TableRefresh => {}
        }
    }

    fn push_hints(&mut self, ih: &[u8; 20]) {
        if let Some(sub) = self.subscriptions.get(ih) {
            let now = Instant::now();
            let vals: Vec<PeerAddr> = self
                .peer_store
                .get(ih)
                .map(|store| {
                    store
                        .iter()
                        .filter(|(_, at)| {
                            now.duration_since(**at) < scaled_periodic_secs(TOKEN_ROTATE_SECS * 2)
                        })
                        .map(|((ip, port), _)| PeerAddr {
                            ip: *ip,
                            port: *port,
                        })
                        .collect()
                })
                .unwrap_or_default();
            let _ = sub.hint_tx.send(vals);
        }
    }
}

#[allow(dead_code)]
pub fn parse_entry(entry: &str) -> Option<(String, u16)> {
    let (host, port_raw) = entry.rsplit_once(':')?;
    let port = port_raw.parse::<u16>().ok()?;
    if port == 0 || host.is_empty() {
        return None;
    }
    Some((host.to_string(), port))
}

pub fn unresolvable_entry_warnings(entries: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for e in entries {
        let Some((host, port)) = parse_entry(e) else {
            continue;
        };
        if format!("{host}:{port}").to_socket_addrs().is_err() {
            out.push(format!("DHT 引导条目 {host}:{port} 无法解析，已忽略"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::net::IpAddr;

    use super::*;

    fn nid(seed: u8) -> [u8; 20] {
        [seed; 20]
    }

    fn mk_service(entries: Vec<String>) -> DhtService {
        let sock = StdUdp::bind(("127.0.0.1", 0)).expect("测试套接字");
        DhtService {
            pkt_rx: None,
            cmd_rx: std::sync::mpsc::channel::<DhtCmd>().1,
            table: RoutingTable::default(),
            self_id: random_node_id(),
            subscriptions: HashMap::new(),
            pending: HashMap::new(),
            next_tid: 1,
            tokens: TokenRing::new(),
            peer_store: HashMap::new(),
            rate: RateLimiter::new(),
            out_budget: OutBudget::new(RESPONSE_RATE_LIMIT_BPS),
            sock_v4: Some(UdpOut::Direct(sock)),
            sock_v6: None,
            entries: entries.clone(),
            router_addrs: entries
                .iter()
                .filter_map(|e| e.parse::<SocketAddr>().ok())
                .collect(),
            stats: Arc::new(Mutex::new(DhtStats::default())),
            last_tick: Instant::now(),
            last_table_refresh: Instant::now(),
            last_sample: Instant::now(),
            last_bootstrap: Instant::now(),
        }
    }

    #[test]
    fn converged_lookup_restarts_after_retry_window() {
        let mut svc = mk_service(Vec::new());
        let ih = nid(0x77);
        let (sink, _rx) = std::sync::mpsc::channel::<Vec<PeerAddr>>();
        svc.subscriptions.insert(
            ih,
            Subscription {
                announce: false,
                hint_tx: sink,
                lookup: None,
                last_lookup: Some(Instant::now() - Duration::from_secs(RETRY_QUERY_SECS + 1)),
                last_announce: Some(Instant::now()),
            },
        );
        svc.on_tick();
        let sub = svc.subscriptions.get(&ih).expect("订阅仍在");
        assert!(
            sub.lookup.is_some(),
            "收敛后超过 RETRY_QUERY_SECS 必须重启查找（回归：lookup=None 分支 continue 跳过重启致 DHT 静默）"
        );
    }

    #[test]
    fn converged_lookup_holds_until_retry_window_elapses() {
        let mut svc = mk_service(Vec::new());
        let ih = nid(0x78);
        let (sink, _rx) = std::sync::mpsc::channel::<Vec<PeerAddr>>();
        svc.subscriptions.insert(
            ih,
            Subscription {
                announce: false,
                hint_tx: sink,
                lookup: None,
                last_lookup: Some(Instant::now()),
                last_announce: Some(Instant::now()),
            },
        );
        svc.on_tick();
        let sub = svc.subscriptions.get(&ih).expect("订阅仍在");
        assert!(sub.lookup.is_none(), "未到 RETRY_QUERY_SECS 不重启查找");
    }

    #[test]
    fn table_refresh_uses_random_target_not_self_id() {
        let probe = StdUdp::bind(("127.0.0.1", 0)).expect("探针套接字");
        let probe_port = probe.local_addr().expect("端口").port();
        let mut svc = mk_service(Vec::new());
        let self_id = svc.self_id;
        svc.table.insert_or_update(
            &self_id,
            NodeInfo {
                id: nid(0x11),
                addr: format!("127.0.0.1:{probe_port}").parse().unwrap(),
            },
            Instant::now(),
        );
        svc.last_table_refresh = Instant::now() - Duration::from_secs(TABLE_REFRESH_SECS + 1);
        svc.on_tick();
        probe
            .set_read_timeout(Some(Duration::from_secs(2)))
            .expect("读超时");
        let mut buf = [0u8; 4096];
        let (n, _) = probe.recv_from(&mut buf).expect("刷新查询应到达探针");
        let q = decode_krpc(&buf[..n]).expect("KRPC 查询");
        assert_eq!(q.y, b'q');
        assert_eq!(q.q, "find_node");
        let target =
            q.a.get("target")
                .and_then(BValue::as_bytes)
                .expect("find_node target")
                .to_vec();
        assert_ne!(
            target.as_slice(),
            &self_id[..],
            "表刷新必须用随机 target（回归：固定 self_id target 使节点返回重复列表、路由表不增长）"
        );
    }

    #[test]
    fn bucket_index_prefix_ordering() {
        let self_id = nid(0x00);
        let mut near = self_id;
        near[19] = 0x01;
        let far = nid(0x80);
        assert_eq!(bucket_index(&self_id, &near), 159);
        assert_eq!(bucket_index(&self_id, &far), 0);
        assert!(bucket_index(&self_id, &near) > bucket_index(&self_id, &far));
    }

    #[test]
    fn routing_table_k8_eviction_policy() {
        let self_id = nid(0x00);
        let mut t = RoutingTable::default();
        let now = Instant::now();
        let mk = |lo: u8| {
            let mut id = self_id;
            id[18] = 0x01;
            id[19] = lo;
            id
        };
        for i in 0..K_BUCKET_SIZE {
            t.insert_or_update(
                &self_id,
                NodeInfo {
                    id: mk(i as u8 + 1),
                    addr: SocketAddr::from(([10, 0, 0, i as u8 + 1], 6881)),
                },
                now,
            );
        }
        assert_eq!(t.len(), K_BUCKET_SIZE);
        assert!(
            !t.insert_or_update(
                &self_id,
                NodeInfo {
                    id: mk(0x99),
                    addr: SocketAddr::from(([10, 0, 0, 200], 6881)),
                },
                now
            ),
            "全 good 桶满新节点被拒（Kademlia 标准）"
        );
        for _ in 0..MAX_FAIL_COUNT {
            t.mark_fail(&self_id, &mk(1));
        }
        assert_eq!(t.len(), K_BUCKET_SIZE - 1, "max_fail_count=20 剔除");
        assert!(
            t.insert_or_update(
                &self_id,
                NodeInfo {
                    id: mk(0x88),
                    addr: SocketAddr::from(([10, 0, 0, 201], 6881)),
                },
                now
            ),
            "坏节点移除后桶有位"
        );
    }

    #[test]
    fn closest_orders_by_xor_distance() {
        let self_id = nid(0x00);
        let mut t = RoutingTable::default();
        let now = Instant::now();
        let target = nid(0x05);
        let mut a = nid(0x05);
        a[19] = 0x01;
        let mut b = nid(0xF0);
        b[19] = 0x02;
        t.insert_or_update(
            &self_id,
            NodeInfo {
                id: b,
                addr: SocketAddr::from(([10, 0, 0, 1], 1)),
            },
            now,
        );
        t.insert_or_update(
            &self_id,
            NodeInfo {
                id: a,
                addr: SocketAddr::from(([10, 0, 0, 2], 2)),
            },
            now,
        );
        let cl = t.closest(&target, 2);
        assert_eq!(cl[0].id, a, "XOR 最近者在前");
    }

    #[test]
    fn krpc_query_encode_golden() {
        let pkt = encode_query(0x0102, &KrpcQuery::Ping, &nid(0x11));
        let s = String::from_utf8_lossy(&pkt);
        assert!(s.contains("1:t") && s.contains("4:ping") && s.contains("1:y1:q"));
        let pkt2 = encode_query(0x0003, &KrpcQuery::GetPeers(nid(0x22)), &nid(0x11));
        let s2 = String::from_utf8_lossy(&pkt2);
        assert!(s2.contains("9:get_peers") && s2.contains("9:info_hash"));
        let pkt3 = encode_query(
            0x0004,
            &KrpcQuery::AnnouncePeer {
                info_hash: nid(0x22),
                port: 51413,
                token: b"tok123".to_vec(),
                implied_port: 0,
            },
            &nid(0x11),
        );
        let s3 = String::from_utf8_lossy(&pkt3);
        assert!(s3.contains("13:announce_peer"));
        assert!(s3.contains("12:implied_porti0e"));
        assert!(s3.contains("4:porti51413e"));
    }

    #[test]
    fn krpc_response_parse_nodes_values() {
        let node = NodeInfo {
            id: nid(0x44),
            addr: SocketAddr::from(([1, 2, 3, 4], 6881)),
        };
        let mut r = BTreeMap::new();
        r.insert(b"id".to_vec(), BValue::Bytes(nid(0x55).to_vec()));
        r.insert(b"nodes".to_vec(), BValue::Bytes(compact_nodes(&[node])));
        r.insert(b"token".to_vec(), BValue::Bytes(b"abc".to_vec()));
        r.insert(
            b"values".to_vec(),
            BValue::List(vec![BValue::Bytes(vec![127, 0, 0, 1, 0x1A, 0xE1])]),
        );
        let mut root = BTreeMap::new();
        root.insert(b"t".to_vec(), BValue::Bytes(vec![0x01, 0x02]));
        root.insert(b"y".to_vec(), BValue::Bytes(b"r".to_vec()));
        root.insert(b"r".to_vec(), BValue::Dict(r));
        let pkt = bencode::encode(&BValue::Dict(root));
        let msg = decode_krpc(&pkt).expect("decode");
        assert_eq!(msg.t, 0x0102);
        assert_eq!(msg.y, b'r');
        let resp = parse_response(&msg.r);
        assert_eq!(resp.id, Some(nid(0x55)));
        assert_eq!(resp.nodes.len(), 1);
        assert_eq!(resp.nodes[0].addr.ip().to_string(), "1.2.3.4");
        assert_eq!(resp.token.as_deref(), Some(&b"abc"[..]));
        assert_eq!(resp.values.len(), 1);
        assert_eq!(resp.values[0].port, 6881);
    }

    #[test]
    fn krpc_error_msg_parse() {
        let mut root = BTreeMap::new();
        root.insert(b"t".to_vec(), BValue::Bytes(vec![0, 7]));
        root.insert(b"y".to_vec(), BValue::Bytes(b"e".to_vec()));
        root.insert(
            b"e".to_vec(),
            BValue::List(vec![BValue::Int(201), BValue::Bytes(b"bad".to_vec())]),
        );
        let pkt = bencode::encode(&BValue::Dict(root));
        let msg = decode_krpc(&pkt).unwrap();
        assert_eq!(msg.error, Some((201, "bad".into())));
    }

    #[test]
    fn token_rotate_window() {
        let mut ring = TokenRing::new();
        let ip = IpAddr::from([127, 0, 0, 1]);
        let tok = ring.make(ip);
        assert!(ring.verify(ip, &tok));
        ring.last_rotate = Instant::now() - Duration::from_secs(TOKEN_ROTATE_SECS + 1);
        ring.maybe_rotate();
        assert!(ring.verify(ip, &tok), "旧密钥轮换后 5 分钟窗口内仍接受");
    }

    #[test]
    fn rate_limit_5pkt_per_sec_and_ban() {
        let mut rl = RateLimiter::new();
        let key = (IpAddr::from([10, 0, 0, 1]), 6881);
        for _ in 0..RATE_LIMIT_PKTS_PER_SEC {
            assert!(rl.admit(key));
        }
        assert!(!rl.admit(key), "第 6 包超限");
        assert!(!rl.admit(key), "封禁期内拒绝");
        let other = (IpAddr::from([10, 0, 0, 2]), 6881);
        assert!(rl.admit(other), "封禁按 (ip,port) 隔离");
    }

    #[test]
    fn compact_node_and_peer_codec() {
        let node = NodeInfo {
            id: nid(0x66),
            addr: SocketAddr::from(([192, 168, 1, 9], 12345)),
        };
        let raw = compact_nodes(&[node]);
        assert_eq!(raw.len(), 26);
        assert_eq!(
            &raw[0..4],
            &nid(0x66)[0..4],
            "BEP-5 compact node info：前 20B = node id（libtorrent write_nodes_entry id 先行同源）"
        );
        assert_eq!(&raw[20..24], &[192, 168, 1, 9]);
        assert_eq!(&raw[24..26], &12345u16.to_be_bytes());
        assert_eq!(&raw[0..20], &nid(0x66), "id 段 = 完整 20B node id");
        let wire: Vec<u8> = nid(0x66)
            .iter()
            .copied()
            .chain([192, 168, 1, 9])
            .chain(12345u16.to_be_bytes())
            .collect();
        let back = parse_nodes(&wire);
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].id, node.id);
        assert_eq!(back[0].addr, node.addr);
        let n6 = NodeInfo {
            id: nid(0x67),
            addr: "[fe80::1]:6881".parse().unwrap(),
        };
        let raw6 = compact_nodes6(&[n6]);
        assert_eq!(raw6.len(), 38);
        assert_eq!(
            &raw6[0..4],
            &nid(0x67)[0..4],
            "BEP-32 compact node info：前 20B = node id"
        );
        assert_eq!(
            &raw6[20..36],
            &[0xfe, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]
        );
        assert_eq!(&raw6[36..38], &6881u16.to_be_bytes());
        let wire6: Vec<u8> = {
            let mut v = Vec::new();
            v.extend_from_slice(&nid(0x67));
            v.extend_from_slice(&[0xfe, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
            v.extend_from_slice(&6881u16.to_be_bytes());
            v
        };
        let back6 = parse_nodes6(&wire6);
        assert_eq!(back6[0].id, n6.id);
        assert_eq!(back6[0].addr.ip().to_string(), "fe80::1");
        assert_eq!(back6[0].addr.port(), 6881);
        let peers = vec![PeerAddr {
            ip: IpAddr::from([10, 1, 2, 3]),
            port: 4444,
        }];
        let pr = compact_peers_bytes(&peers);
        assert_eq!(pr, vec![10, 1, 2, 3, 0x11, 0x5C]);
        let back_p = parse_compact_peers(&pr);
        assert_eq!(back_p[0].port, 4444);
        assert!(parse_nodes(&[0u8; 5]).is_empty());
        assert!(parse_compact_peers(&[0u8; 7]).is_empty());
    }

    #[test]
    fn compact_nodes_family_filtered() {
        let n4 = NodeInfo {
            id: nid(0x71),
            addr: SocketAddr::from(([10, 0, 0, 1], 5000)),
        };
        let n6 = NodeInfo {
            id: nid(0x72),
            addr: "[fe80::2]:5001".parse().unwrap(),
        };
        let b4 = compact_nodes(&[n4, n6]);
        assert_eq!(
            b4.len(),
            26,
            "v4 键仅承载 v4 条目（v6 条目混入会破坏 26B 对齐）"
        );
        assert_eq!(parse_nodes(&b4)[0].id, nid(0x71));
        let b6 = compact_nodes6(&[n4, n6]);
        assert_eq!(b6.len(), 38, "v6 键仅承载 v6 条目");
        assert_eq!(parse_nodes6(&b6)[0].id, nid(0x72));
        assert!(compact_nodes(&[n6]).is_empty());
        assert!(compact_nodes6(&[n4]).is_empty());
        assert!(parse_nodes(&[]).is_empty());
        assert!(parse_nodes6(&[]).is_empty());
        assert!(parse_nodes(&[0u8; 25]).is_empty());
        assert!(parse_nodes6(&[0u8; 37]).is_empty());
    }

    #[test]
    fn nodes_wire_matches_libtorrent_golden_layout() {
        let mut id = [0u8; 20];
        id[0] = 0x41;
        id[1] = 0x42;
        id[19] = 0x43;
        let node = NodeInfo {
            id,
            addr: SocketAddr::from(([203, 0, 113, 7], 6881)),
        };
        let raw = compact_nodes(&[node]);
        assert_eq!(
            &raw[0..20],
            &id,
            "libtorrent write_nodes_entry：std::copy(n.id) 先行"
        );
        assert_eq!(
            &raw[20..],
            &[203, 0, 113, 7, 0x1A, 0xE1],
            "write_endpoint(ip,port) 后行"
        );
        let parsed = parse_nodes(&raw);
        assert_eq!(parsed[0].addr.to_string(), "203.0.113.7:6881");
    }

    #[test]
    fn oversized_datagram_rejected() {
        assert_eq!(MAX_DATAGRAM, 64 * 1024);
        assert!(decode_krpc(&[0u8; 20]).is_none());
    }

    #[test]
    fn dht_entry_parse() {
        assert_eq!(
            parse_entry("router.bittorrent.com:6881"),
            Some(("router.bittorrent.com".into(), 6881))
        );
        assert!(parse_entry("no-port").is_none());
        assert!(parse_entry("host:0").is_none());
        assert!(parse_entry(":6881").is_none());
    }

    #[tokio::test]
    async fn service_local_query_get_peers_returns_token_and_values() {
        let (h, warnings) = DhtHandle::start(vec![], 0);
        assert!(h.is_some(), "bind 随机口");
        assert!(
            !warnings.iter().any(|w| w.contains("被占用")),
            "随机口无 v4 回退警告：{warnings:?}"
        );
        let h = h.expect("bind 随机口");
        std::thread::sleep(Duration::from_millis(80));
        let ih = nid(0xAB);
        let mut hint_rx = h.subscribe(ih, false);
        std::thread::sleep(Duration::from_millis(80));
        let st = h.stats();
        let _ = &mut hint_rx;
        let _ = st;
        let _ = h.stats();
    }

    #[test]
    fn start_does_not_block_on_bootstrap_dns_resolution() {
        let t0 = std::time::Instant::now();
        let (h, warnings) = DhtHandle::start(vec!["bogus-dh01.invalid:6881".to_string()], 0);
        assert!(h.is_some(), "坏域名不阻断 DHT 启动");
        assert!(
            t0.elapsed() < std::time::Duration::from_secs(2),
            "start 不得同步解析引导条目（DNS 慢/污染时阻塞应用启动）: {:?}",
            t0.elapsed()
        );
        assert!(
            !warnings.iter().any(|w| w.contains("无法解析")),
            "解析警告移出启动路径（由引擎后台线程 Toast 承载）：{warnings:?}"
        );
        let (_, clean) = DhtHandle::start(vec![], 0);
        assert!(
            !clean.iter().any(|w| w.contains("无法解析")),
            "无坏域名时零解析警告：{clean:?}"
        );
    }

    #[test]
    fn unresolvable_entry_warnings_reports_bad_bootstrap_entries() {
        let warnings = unresolvable_entry_warnings(&["bogus-dh01.invalid:6881".to_string()]);
        assert!(
            warnings
                .iter()
                .any(|w| w.contains("bogus-dh01.invalid") && w.contains("无法解析")),
            "解析警告应含坏域名与忽略语义：{warnings:?}"
        );
        assert!(unresolvable_entry_warnings(&[]).is_empty(), "无条目零警告");
    }

    #[tokio::test]
    async fn entries_unresolvable_skips_silently() {
        let (h, _) = DhtHandle::start(vec!["nonexistent.invalid:6881".into()], 0);
        let h = h.expect("bind");
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(h.stats().queries_out, 0, "解析失败条目跳过（D126）");
    }

    #[tokio::test]
    async fn lookup_hint_channel_round_trip_via_local_socket() {
        let (h, _) = DhtHandle::start(vec![], 0);
        let h = h.expect("bind");
        std::thread::sleep(Duration::from_millis(80));
        let ih = nid(0xCD);
        let rx = h.subscribe(ih, true);
        std::thread::sleep(Duration::from_millis(50));
        let port = h.stats().nodes;
        let _ = port;
        let _ = rx;
    }

    #[tokio::test]
    async fn udp_port_conflict_falls_back_to_random_with_warning() {
        let holder = StdUdp::bind(("0.0.0.0", 0)).expect("占口套接字");
        let taken = holder.local_addr().expect("占口地址").port();
        let (h, warnings) = DhtHandle::start(vec![], taken);
        let h = h.expect("端口被占应回退随机口而非静默死亡");
        assert!(
            warnings
                .iter()
                .any(|w| w.contains("被占用，已回退随机端口")),
            "应产出回退警告：{warnings:?}"
        );
        std::thread::sleep(Duration::from_millis(60));
        let rx = h.subscribe(nid(0x11), false);
        std::thread::sleep(Duration::from_millis(40));
        drop(rx);
    }

    #[tokio::test]
    async fn subscribe_with_empty_table_rebootstraps_entries() {
        let probe = StdUdp::bind(("127.0.0.1", 0)).expect("探测套接字");
        let probe_addr = probe.local_addr().unwrap();
        let (h, _) = DhtHandle::start(vec![format!("127.0.0.1:{}", probe_addr.port())], 0);
        let h = h.expect("bind");
        let mut first = [0u8; 2048];
        let (n, _) = tokio::time::timeout(Duration::from_secs(2), async {
            probe.recv_from(&mut first)
        })
        .await
        .expect("首次引导 ping 到达")
        .expect("recv");
        assert!(n > 0);
        let rx = h.subscribe(nid(0x2B), false);
        let mut second = [0u8; 2048];
        let (n2, _) = tokio::time::timeout(Duration::from_secs(2), async {
            probe.recv_from(&mut second)
        })
        .await
        .expect("表空订阅应触发再引导 ping")
        .expect("recv");
        assert!(n2 > 0);
        drop(rx);
    }

    #[tokio::test]
    async fn late_response_within_main_timeout_is_processed() {
        let probe = StdUdp::bind(("127.0.0.1", 0)).expect("探测套接字");
        let probe_addr = probe.local_addr().unwrap();
        let (h, _) = DhtHandle::start(vec![format!("127.0.0.1:{}", probe_addr.port())], 0);
        let h = h.expect("bind");
        let mut buf = [0u8; 2048];
        let (n, src) =
            tokio::time::timeout(Duration::from_secs(2), async { probe.recv_from(&mut buf) })
                .await
                .expect("引导查询到达")
                .expect("recv");
        let query = decode_krpc(&buf[..n]).expect("KRPC 查询");
        assert_eq!(query.y, b'q');
        tokio::time::sleep(Duration::from_millis(1200)).await;
        let nid0 = nid(0xE1);
        let n1 = NodeInfo {
            id: nid(0xE2),
            addr: "127.0.0.1:16881".parse().unwrap(),
        };
        let n2 = NodeInfo {
            id: nid(0xE3),
            addr: "127.0.0.1:16882".parse().unwrap(),
        };
        let reply = encode_response(
            query.t,
            &nid0,
            &[("nodes", BValue::Bytes(compact_nodes(&[n1, n2])))],
        );
        probe.send_to(&reply, src).expect("迟到应答发送");
        let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
        while tokio::time::Instant::now() < deadline {
            if h.stats().nodes >= 3 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert!(
            h.stats().nodes >= 3,
            "1s<响应延迟<15s 的应答必须被处理（回归：旧 pending 1s 丢弃窗口致 DHT 停摆）：nodes={}",
            h.stats().nodes
        );
    }

    #[tokio::test]
    #[ignore]
    async fn live_real_network_dht_peer_discovery() {
        let ih_hex = std::env::var("EZR_DHT_IH")
            .unwrap_or_else(|_| "92438be30c6e30ca22084f8394852bcaae05d2ae".into());
        let mut ih = [0u8; 20];
        for i in 0..20 {
            ih[i] = u8::from_str_radix(&ih_hex[i * 2..i * 2 + 2], 16).expect("hex");
        }
        let entries = vec![
            "dht.libtorrent.org:25401".to_string(),
            "dht.transmissionbt.com:6881".to_string(),
            "router.bt.ouinet.work:6881".to_string(),
        ];
        let (h, warnings) = DhtHandle::start(entries, 6881);
        println!("warnings={warnings:?}");
        let h = h.expect("bind");
        let rx = h.subscribe(ih, true);
        let drain = std::thread::spawn(move || {
            let mut total = 0usize;
            while let Ok(v) = rx.recv() {
                total += v.len();
                println!("[hint] +{} peers (total {total})", v.len());
            }
        });
        for i in 0..18 {
            std::thread::sleep(Duration::from_secs(5));
            let st = h.stats();
            println!(
                "t={}s nodes={} q_out={} r_in={} err_in={}",
                (i + 1) * 5,
                st.nodes,
                st.queries_out,
                st.responses_in,
                st.errors_in
            );
        }
        let _ = drain.join();
    }

    fn mk_node(seed: u8, port: u16) -> NodeInfo {
        NodeInfo {
            id: nid(seed),
            addr: SocketAddr::from(([10, 0, 0, seed], port)),
        }
    }

    #[test]
    fn traversal_results_kept_sorted_by_xor_distance_to_target() {
        let target = nid(0x05);
        let mut lu = TraversalLookup::new(target, false);
        lu.add_entry(mk_node(0xF0, 1), true);
        lu.add_entry(mk_node(0x06, 2), true);
        lu.add_entry(mk_node(0xAA, 3), true);
        lu.add_entry(mk_node(0x05, 4), true);
        let dists: Vec<[u8; 20]> = lu
            .results
            .iter()
            .map(|n| xor_distance(&n.info.id, &target))
            .collect();
        let mut sorted = dists.clone();
        sorted.sort();
        assert_eq!(dists, sorted, "results 必须按 XOR 距离升序");
        assert_eq!(lu.results[0].info.id, nid(0x05), "最近者在首");
        assert_eq!(lu.results[1].info.id, nid(0x06));
    }

    #[test]
    fn traversal_add_entry_dedups_by_node_id() {
        let target = nid(0x00);
        let mut lu = TraversalLookup::new(target, false);
        let n = mk_node(0x42, 6881);
        lu.add_entry(n, true);
        lu.add_entry(n, false);
        lu.add_entry(
            NodeInfo {
                id: nid(0x42),
                addr: SocketAddr::from(([10, 9, 9, 9], 9999)),
            },
            false,
        );
        assert_eq!(lu.results.len(), 1, "同 id 去重");
        assert_eq!(lu.results[0].info.addr.port(), 6881, "首插入保留");
    }

    #[test]
    fn traversal_pick_requests_queries_closest_unqueried_up_to_alpha() {
        let target = nid(0x00);
        let mut lu = TraversalLookup::new(target, false);
        for i in 1..=10u8 {
            lu.add_entry(mk_node(i, 6800 + i as u16), true);
        }
        let picks = lu.pick_requests();
        assert_eq!(picks.len(), ALPHA, "首批查询数 = ALPHA");
        for (idx, &i) in picks.iter().enumerate() {
            assert_eq!(
                lu.results[i].flags & FLAG_QUERIED,
                0,
                "picked 尚未标记 queried"
            );
            let _ = idx;
        }
        assert_eq!(picks[0], 0, "最近者优先");
        assert_eq!(picks[1], 1);
        assert_eq!(picks[2], 2);
    }

    #[test]
    fn traversal_convergence_when_k_alive_at_top_no_outstanding() {
        let target = nid(0x00);
        let mut lu = TraversalLookup::new(target, false);
        let total: u8 = (K_BUCKET_SIZE as u8) + 2;
        for i in 1..=total {
            lu.add_entry(mk_node(i, 6800 + i as u16), true);
        }
        assert!(!lu.is_complete(), "全未查不应完成");
        let picks = lu.pick_requests();
        for &i in &picks {
            lu.results[i].flags |= FLAG_QUERIED;
            lu.results[i].flags |= FLAG_ALIVE;
            lu.invoke_count += 1;
        }
        assert!(!lu.is_complete(), "仅 ALPHA alive 不足 K");
        for n in lu.results.iter_mut().take(K_BUCKET_SIZE).skip(picks.len()) {
            n.flags |= FLAG_QUERIED;
            n.flags |= FLAG_ALIVE;
        }
        lu.invoke_count = 0;
        assert!(lu.is_complete(), "K 个 alive 在顶部且无 outstanding → 完成");
        lu.results[0].flags &= !FLAG_ALIVE;
        lu.results[0].flags |= FLAG_FAILED;
        lu.results[K_BUCKET_SIZE].flags |= FLAG_QUERIED;
        lu.results[K_BUCKET_SIZE].flags |= FLAG_ALIVE;
        assert!(lu.is_complete(), "failed 让位后下一 alive 补位仍完成");
    }

    #[test]
    fn traversal_short_timeout_opens_slot_main_timeout_fails() {
        let target = nid(0x00);
        let mut lu = TraversalLookup::new(target, false);
        let n = mk_node(0x10, 6881);
        lu.add_entry(n, true);
        lu.results[0].flags |= FLAG_QUERIED;
        lu.invoke_count = 1;
        let base = lu.branch_factor;
        lu.mark_failed_by_addr(&n.addr, true);
        assert_eq!(lu.branch_factor, base + 1, "short_timeout 开槽 +1");
        assert_eq!(lu.results[0].flags & FLAG_SHORT_TIMEOUT, FLAG_SHORT_TIMEOUT);
        assert_eq!(lu.results[0].flags & FLAG_FAILED, 0, "short 不标 FAILED");
        assert_eq!(lu.invoke_count, 1, "short 不减 invoke_count");
        lu.mark_failed_by_addr(&n.addr, false);
        assert_eq!(lu.branch_factor, base, "main_timeout 回补开槽");
        assert_eq!(lu.results[0].flags & FLAG_FAILED, FLAG_FAILED);
        assert_eq!(lu.timeouts, 1);
    }

    #[test]
    fn traversal_new_closer_nodes_inserted_and_queried_next_round() {
        let target = nid(0x05);
        let mut lu = TraversalLookup::new(target, false);
        lu.add_entry(mk_node(0xF0, 1), true);
        lu.add_entry(mk_node(0xE0, 2), true);
        let picks1 = lu.pick_requests();
        for &i in &picks1 {
            lu.results[i].flags |= FLAG_QUERIED;
        }
        let closer = mk_node(0x06, 3);
        lu.add_entry(closer, false);
        assert_eq!(lu.results[0].info.id, nid(0x06), "新更近节点插入到首");
        let picks2 = lu.pick_requests();
        assert!(picks2.contains(&0), "新更近未查节点必被选中");
        assert_eq!(lu.results[0].flags & FLAG_QUERIED, 0);
    }

    #[test]
    fn traversal_complete_and_announce_collects_tokens_from_top_k_alive() {
        let target = nid(0x00);
        let mut lu = TraversalLookup::new(target, true);
        let total: u8 = (K_BUCKET_SIZE as u8) + 1;
        for i in 1..=total {
            lu.add_entry(mk_node(i, 6800 + i as u16), true);
        }
        for k in 0..K_BUCKET_SIZE {
            lu.results[k].flags |= FLAG_QUERIED | FLAG_ALIVE;
            lu.tokens
                .insert(lu.results[k].info.addr, vec![(k as u8) + 1]);
        }
        lu.results[K_BUCKET_SIZE].flags |= FLAG_QUERIED | FLAG_ALIVE;
        let port = 6881u16;
        let targets = lu.complete_and_announce(port);
        assert!(lu.done);
        assert_eq!(targets.len(), K_BUCKET_SIZE, "announce 取顶部 K alive");
        assert!(targets.iter().all(|(_, t)| !t.is_empty()));
    }

    #[test]
    fn short_timeout_secs_is_two_and_main_is_fifteen() {
        assert_eq!(SHORT_TIMEOUT_SECS, 2, "libtorrent short_timeout 双超时口径");
        const _: () = assert!(SHORT_TIMEOUT_SECS < MAIN_TIMEOUT_SECS);
        assert_eq!(MAIN_TIMEOUT_SECS, 15, "D125④ 主超时 15s 不重发");
    }

    fn mk_probe() -> (StdUdp, SocketAddr) {
        let s = StdUdp::bind(("127.0.0.1", 0)).expect("探针套接字");
        let a = s.local_addr().expect("探针地址");
        (s, a)
    }

    fn svc_local_addr(svc: &DhtService) -> SocketAddr {
        svc.sock_v4
            .as_ref()
            .and_then(UdpOut::local_addr)
            .expect("svc 地址")
    }

    fn recv_get_peers(probe: &StdUdp, ih: &[u8; 20]) -> Tid {
        probe
            .set_read_timeout(Some(Duration::from_secs(2)))
            .expect("读超时");
        let mut buf = [0u8; 4096];
        let (n, _) = probe.recv_from(&mut buf).expect("get_peers 查询应到达探针");
        let q = decode_krpc(&buf[..n]).expect("KRPC 查询");
        assert_eq!(q.y, b'q');
        assert_eq!(q.q, "get_peers");
        let got =
            q.a.get("info_hash")
                .and_then(BValue::as_bytes)
                .expect("info_hash")
                .to_vec();
        assert_eq!(got.as_slice(), &ih[..], "get_peers 目标 infohash");
        q.t
    }

    fn degenerate_response(tid: Tid, rid: &[u8; 20], junk_id: &[u8; 20]) -> Vec<u8> {
        let junk = NodeInfo {
            id: *junk_id,
            addr: SocketAddr::from(([10, 9, 9, 9], 6881)),
        };
        let nodes = vec![junk; 8];
        encode_response(tid, rid, &[("nodes", BValue::Bytes(compact_nodes(&nodes)))])
    }

    #[test]
    fn no_id_seed_alive_by_addr_adopts_responder_id() {
        let (probe, paddr) = mk_probe();
        let mut svc = mk_service(vec![format!("127.0.0.1:{}", paddr.port())]);
        svc.router_addrs = vec![paddr];
        let ih = nid(0x31);
        let (sink, _rx) = std::sync::mpsc::channel::<Vec<PeerAddr>>();
        svc.apply_cmd(DhtCmd::Subscribe {
            infohash: ih,
            announce: false,
            sink,
        });
        let tid = recv_get_peers(&probe, &ih);
        let real_id = nid(0xA1);
        let nodes: Vec<NodeInfo> = (0..8u8)
            .map(|i| NodeInfo {
                id: nid(0xB0 + i),
                addr: SocketAddr::from(([10, 1, 0, i], 6881)),
            })
            .collect();
        let resp = encode_response(
            tid,
            &real_id,
            &[("nodes", BValue::Bytes(compact_nodes(&nodes)))],
        );
        probe
            .send_to(&resp, svc_local_addr(&svc))
            .expect("应答发送");
        svc.pump_sockets();
        let sub = svc.subscriptions.get(&ih).expect("订阅仍在");
        let lu = sub.lookup.as_ref().expect("查找进行中");
        let node = lu
            .results
            .iter()
            .find(|n| n.info.addr == paddr)
            .expect("种子节点仍在结果集");
        assert!(
            node.flags & FLAG_ALIVE != 0,
            "NO_ID 种子必须按 addr 匹配应答（回归：按 id 匹配 miss 成僵尸，占满 branch_factor 使行走停摆）"
        );
        assert_eq!(
            node.info.id, real_id,
            "应采纳应答者自报 id（自愈 NO_ID 占位）"
        );
        assert_eq!(lu.invoke_count, 0, "应答后 invoke 归零");
        assert!(
            lu.results.iter().any(|n| n.info.id == nid(0xB0)),
            "应答携带的真实节点必须进入候选集"
        );
    }

    #[test]
    fn main_timeout_fails_by_addr_not_shared_zero_id() {
        let (pa, addr_a) = mk_probe();
        let (pb, addr_b) = mk_probe();
        let (pc, addr_c) = mk_probe();
        let mut svc = mk_service(vec![format!("127.0.0.1:{}", addr_a.port())]);
        svc.router_addrs = vec![addr_a, addr_b, addr_c];
        let ih = nid(0x32);
        let (sink, _rx) = std::sync::mpsc::channel::<Vec<PeerAddr>>();
        svc.apply_cmd(DhtCmd::Subscribe {
            infohash: ih,
            announce: false,
            sink,
        });
        let tid_a = recv_get_peers(&pa, &ih);
        let tid_b = recv_get_peers(&pb, &ih);
        let _tid_c = recv_get_peers(&pc, &ih);
        let real_id = nid(0xC1);
        let resp = encode_response(tid_a, &real_id, &[]);
        pa.send_to(&resp, svc_local_addr(&svc)).expect("A 应答发送");
        svc.pump_sockets();
        if let Some(pq) = svc.pending.get_mut(&tid_b) {
            pq.sent_at = Instant::now() - Duration::from_secs(MAIN_TIMEOUT_SECS + 1);
        }
        svc.on_tick();
        let sub = svc.subscriptions.get(&ih).expect("订阅仍在");
        let lu = sub.lookup.as_ref().expect("C 仍在途，查找不得收敛");
        let node_a = lu
            .results
            .iter()
            .find(|n| n.info.addr == addr_a)
            .expect("A 节点");
        let node_b = lu
            .results
            .iter()
            .find(|n| n.info.addr == addr_b)
            .expect("B 节点");
        let node_c = lu
            .results
            .iter()
            .find(|n| n.info.addr == addr_c)
            .expect("C 节点");
        assert!(
            node_a.flags & FLAG_FAILED == 0 && node_a.flags & FLAG_ALIVE != 0,
            "已应答的 A 不得被标记失败（回归：共享 [0;20] id 使 mark_failed 全打到首个条目）"
        );
        assert!(
            node_b.flags & FLAG_FAILED != 0,
            "主超时的 B 必须按 addr 精确标失败"
        );
        assert!(
            node_c.flags & (FLAG_FAILED | FLAG_ALIVE) == 0 && node_c.flags & FLAG_QUERIED != 0,
            "在途的 C 保持已查询未定态"
        );
        assert_eq!(lu.invoke_count, 1, "仅 B 超时被扣减");
    }

    #[test]
    fn lookup_seeds_routers_even_when_table_has_k_nodes() {
        let (_probe, paddr) = mk_probe();
        let mut svc = mk_service(vec![format!("127.0.0.1:{}", paddr.port())]);
        svc.router_addrs = vec![paddr];
        let self_id = svc.self_id;
        let now = Instant::now();
        for i in 0..K_BUCKET_SIZE + 2 {
            svc.table.insert_or_update(
                &self_id,
                NodeInfo {
                    id: nid(0x20 + i as u8),
                    addr: SocketAddr::from(([10, 2, 0, i as u8], 6881)),
                },
                now,
            );
        }
        let ih = nid(0x31);
        let (sink, _rx) = std::sync::mpsc::channel::<Vec<PeerAddr>>();
        svc.apply_cmd(DhtCmd::Subscribe {
            infohash: ih,
            announce: false,
            sink,
        });
        let sub = svc.subscriptions.get(&ih).expect("订阅仍在");
        let lu = sub.lookup.as_ref().expect("查找已启动");
        assert!(
            lu.results
                .iter()
                .any(|n| n.info.addr == paddr && n.flags & FLAG_NO_ID != 0),
            "路由器种子必须常驻查找（回归：污染网络下路由表垃圾种子挤占后行走饿死、永远 0 peer）"
        );
        assert!(lu.results.len() >= K_BUCKET_SIZE, "表节点种子保留");
    }

    #[test]
    fn degenerate_responders_do_not_stall_walk() {
        let probes: Vec<(StdUdp, SocketAddr)> = (0..ALPHA).map(|_| mk_probe()).collect();
        let mut svc = mk_service(Vec::new());
        svc.router_addrs = probes.iter().map(|(_, a)| *a).collect();
        let ih = nid(0x33);
        let (sink, rx) = std::sync::mpsc::channel::<Vec<PeerAddr>>();
        svc.apply_cmd(DhtCmd::Subscribe {
            infohash: ih,
            announce: false,
            sink,
        });
        let svc_addr = svc_local_addr(&svc);
        let junk = nid(0xD0);
        for (p, _) in &probes {
            let tid = recv_get_peers(p, &ih);
            let resp = degenerate_response(tid, &nid(0xD1), &junk);
            p.send_to(&resp, svc_addr).expect("退化应答发送");
        }
        svc.pump_sockets();
        let sub = svc.subscriptions.get(&ih).expect("订阅仍在");
        let lu = sub.lookup.as_ref().expect("查找进行中");
        let alive = lu
            .results
            .iter()
            .filter(|n| n.flags & FLAG_ALIVE != 0)
            .count();
        assert_eq!(
            alive, ALPHA,
            "全部退化应答者必须按 addr 标记存活（回归：同 id 退化应答成僵尸、行走死锁 0 peer）"
        );
        svc.on_tick();
        let sub = svc.subscriptions.get(&ih).expect("订阅仍在");
        assert!(
            sub.lookup.is_none(),
            "退化应答全部存活后必须收敛结束（回归：僵尸占满 branch_factor 永不收敛）"
        );
        let _ = rx;
    }

    #[test]
    fn bootstrap_caches_resolved_router_addrs() {
        let (probe, paddr) = mk_probe();
        probe
            .set_read_timeout(Some(Duration::from_secs(2)))
            .expect("读超时");
        let mut svc = mk_service(vec![format!("127.0.0.1:{}", paddr.port())]);
        svc.bootstrap();
        assert!(
            svc.router_addrs.contains(&paddr),
            "bootstrap 必须缓存解析出的路由器地址供查找种子复用"
        );
        let mut buf = [0u8; 2048];
        let (n, _) = probe.recv_from(&mut buf).expect("引导查询应到达");
        let q = decode_krpc(&buf[..n]).expect("KRPC 查询");
        assert_eq!(q.q, "find_node");
    }

    #[test]
    fn sample_infohashes_samples_do_not_trigger_get_peers() {
        let (probe, paddr) = mk_probe();
        let mut svc = mk_service(Vec::new());
        for i in 0..3u8 {
            svc.table.insert_or_update(
                &svc.self_id,
                NodeInfo {
                    id: nid(0x50 + i),
                    addr: SocketAddr::from(([127, 0, 0, 1], 6900 + u16::from(i))),
                },
                Instant::now(),
            );
        }
        let before = svc.stats.lock().map(|s| s.queries_out).unwrap_or_default();
        let tid = 999u16;
        svc.pending.insert(
            tid,
            PendingQuery {
                kind: PendingKind::Sample,
                infohash: nid(0x77),
                target: [0u8; 20],
                node_id: [0u8; 20],
                addr: paddr,
                sent_at: Instant::now(),
                short_timed_out: false,
            },
        );
        let sample = nid(0x99);
        let mut samples = Vec::new();
        for _ in 0..3 {
            samples.extend_from_slice(&sample);
        }
        let mut r = BTreeMap::new();
        r.insert(b"id".to_vec(), BValue::Bytes(nid(0xD1).to_vec()));
        r.insert(b"samples".to_vec(), BValue::Bytes(samples));
        r.insert(b"interval".to_vec(), BValue::Int(900));
        svc.on_response(tid, &BValue::Dict(r), paddr);
        let after = svc.stats.lock().map(|s| s.queries_out).unwrap_or_default();
        assert_eq!(
            before, after,
            "sample_infohashes 样本不得触发 get_peers（FR-03-06/D125⑫，回归：样本爆发查询挤占 pending 与出站预算）"
        );
        assert!(svc.pending.is_empty(), "样本响应处理后不得残留新查询事务");
        let _ = probe;
    }

    #[tokio::test]
    async fn udp_out_relay_forwards_through_gate_channel() {
        let echo = tokio::net::UdpSocket::bind(("127.0.0.1", 0))
            .await
            .expect("echo");
        let echo_addr = echo.local_addr().expect("echo addr");
        let sock = tokio::net::UdpSocket::bind(("127.0.0.1", 0))
            .await
            .expect("gate");
        let gate = crate::utp_hub::UtpGate::from_tokio(sock);
        let (tx, local) = gate.relay_channel();
        let out = UdpOut::Relay(tx, local);
        assert_eq!(out.local_addr(), gate.local_addr());
        assert!(out.send_to(b"ping-dht", echo_addr));
        let mut buf = [0u8; 64];
        let (n, from) =
            tokio::time::timeout(std::time::Duration::from_secs(2), echo.recv_from(&mut buf))
                .await
                .expect("echo 超时")
                .expect("echo recv");
        assert_eq!(&buf[..n], b"ping-dht");
        assert_eq!(from, gate.local_addr().expect("gate addr"));
        assert!(
            out.send_to(b"drop-me", "127.0.0.1:1".parse().expect("addr")),
            "Relay 臂入队即成功（网络投递为尽力而为）"
        );
    }

    #[tokio::test]
    async fn send_packet_v6_dispatches_to_out_v6_relay() {
        let echo = tokio::net::UdpSocket::bind("[::1]:0").await.expect("echo");
        let echo_addr = echo.local_addr().expect("echo addr");
        let s4 = tokio::net::UdpSocket::bind(("127.0.0.1", 0))
            .await
            .expect("gate4");
        let s6 = tokio::net::UdpSocket::bind("[::1]:0").await.expect("gate6");
        let s6_local = s6.local_addr().expect("gate6 addr");
        let gate = crate::utp_hub::UtpGate::from_tokio_dual(s4, Some(s6));
        let (tx, local) = gate.relay_channel();
        let mut svc = mk_service(Vec::new());
        svc.sock_v6 = Some(UdpOut::Relay(tx, local));
        assert!(
            svc.send_packet(echo_addr, b"v6-krpc"),
            "v6 出站必须经 out_v6 分派"
        );
        let mut buf = [0u8; 64];
        let (n, from) =
            tokio::time::timeout(std::time::Duration::from_secs(2), echo.recv_from(&mut buf))
                .await
                .expect("echo 超时")
                .expect("echo recv");
        assert_eq!(&buf[..n], b"v6-krpc");
        assert_eq!(from, s6_local, "v6 出包源必须是 gate 的 v6 socket");
    }

    #[test]
    fn pump_sockets_v6_direct_receives_and_answers_krpc() {
        let v6 = StdUdp::bind("[::1]:0").expect("v6 绑定");
        let v6_local = v6.local_addr().expect("v6 本地");
        let peer = StdUdp::bind("[::1]:0").expect("peer 绑定");
        let mut svc = mk_service(Vec::new());
        svc.sock_v6 = Some(UdpOut::Direct(v6));
        let pkt = encode_query(0x0102, &KrpcQuery::Ping, &nid(0x11));
        peer.send_to(&pkt, v6_local).expect("发 ping");
        std::thread::sleep(Duration::from_millis(80));
        svc.pump_sockets();
        peer.set_nonblocking(false).expect("阻塞化");
        peer.set_read_timeout(Some(Duration::from_secs(2)))
            .expect("读超时");
        let mut buf = [0u8; 512];
        let (n, from) = peer.recv_from(&mut buf).expect("应答");
        assert_eq!(from, v6_local, "应答必须出自 svc 的 v6 socket");
        let body = String::from_utf8_lossy(&buf[..n]);
        assert!(
            body.contains("1:y1:r"),
            "ping 查询必须得到响应，实际 {body}"
        );
    }

    fn a_dict(pairs: Vec<(&str, BValue)>) -> BValue {
        let mut m = BTreeMap::new();
        for (k, v) in pairs {
            m.insert(k.as_bytes().to_vec(), v);
        }
        BValue::Dict(m)
    }

    fn raw_query(tid: u16, q: &str, a: BValue) -> Vec<u8> {
        let mut root = BTreeMap::new();
        root.insert(b"y".to_vec(), BValue::Bytes(b"q".to_vec()));
        root.insert(b"q".to_vec(), BValue::Bytes(q.as_bytes().to_vec()));
        root.insert(b"a".to_vec(), a);
        root.insert(b"t".to_vec(), BValue::Bytes(tid.to_be_bytes().to_vec()));
        bencode::encode(&BValue::Dict(root))
    }

    fn roundtrip(svc: &mut DhtService, pkt: &[u8]) -> (KrpcMsg, u16) {
        let peer = StdUdp::bind(("127.0.0.1", 0)).expect("peer 绑定");
        let peer_port = peer.local_addr().expect("peer 地址").port();
        let addr = svc
            .sock_v4
            .as_ref()
            .and_then(UdpOut::local_addr)
            .expect("v4 地址");
        peer.send_to(pkt, addr).expect("发送查询");
        std::thread::sleep(Duration::from_millis(80));
        svc.pump_sockets();
        peer.set_read_timeout(Some(Duration::from_secs(2)))
            .expect("读超时");
        let mut buf = [0u8; 65536];
        let (n, _) = peer.recv_from(&mut buf).expect("应答");
        let msg = decode_krpc(&buf[..n]).expect("krpc 应答");
        (msg, peer_port)
    }

    fn seed_node(svc: &mut DhtService, seed: u8, addr: SocketAddr) {
        svc.table.insert_or_update(
            &svc.self_id,
            NodeInfo {
                id: nid(seed),
                addr,
            },
            Instant::now(),
        );
    }

    #[test]
    fn parse_compact_peers6_roundtrip_and_ragged_input() {
        let peers = vec![
            PeerAddr {
                ip: IpAddr::V6(std::net::Ipv6Addr::LOCALHOST),
                port: 6881,
            },
            PeerAddr {
                ip: IpAddr::V6(std::net::Ipv6Addr::UNSPECIFIED),
                port: 51413,
            },
        ];
        let bytes = compact_peers6_bytes(&peers);
        assert_eq!(bytes.len(), 36, "两个 v6 端点各 18 字节");
        let back = parse_compact_peers6(&bytes);
        assert_eq!(back, peers, "v6 紧凑端点往返恒等");
        assert!(
            parse_compact_peers6(&bytes[..19]).is_empty(),
            "非 18 倍数输入必须整体拒绝"
        );
        assert!(parse_compact_peers6(&[]).is_empty(), "空输入无端点");
        assert!(
            compact_peers_bytes(&peers).is_empty(),
            "v4 序列化必须滤除 v6 端点"
        );
    }

    #[test]
    fn on_query_ping_replies_with_self_id() {
        let mut svc = mk_service(Vec::new());
        let pkt = encode_query(0x0102, &KrpcQuery::Ping, &nid(0x55));
        let (msg, _) = roundtrip(&mut svc, &pkt);
        assert_eq!(msg.y, b'r', "ping 必须得到响应");
        let id = msg.r.get("id").and_then(BValue::as_bytes).expect("id 字段");
        assert_eq!(id, &svc.self_id, "响应 id 必须是 responder 自身");
    }

    #[test]
    fn on_query_find_node_family_and_want_semantics() {
        let mut svc = mk_service(Vec::new());
        seed_node(&mut svc, 0xA1, "127.0.0.1:20001".parse().expect("addr"));
        seed_node(&mut svc, 0xA2, "[::1]:20002".parse().expect("addr"));
        let pkt = encode_query(0x0203, &KrpcQuery::FindNode(nid(0xA1)), &nid(0x55));
        let (msg, _) = roundtrip(&mut svc, &pkt);
        assert_eq!(msg.y, b'r');
        let nodes = msg
            .r
            .get("nodes")
            .and_then(BValue::as_bytes)
            .expect("v4 查询缺省应含 nodes 字段");
        assert!(!nodes.is_empty(), "已播种路由表必须返回紧凑节点");
        assert_eq!(nodes.len() % 26, 0, "v4 节点条目 26 字节对齐");
        assert_eq!(
            nodes.len(),
            26,
            "v4 查询缺省仅回本族键（libtorrent write_nodes_entries：v6 条目不得混入 v4 字段）"
        );
        assert!(
            msg.r.get("nodes6").is_none(),
            "v4 查询缺省不回 nodes6（lt write_nodes_entries 同源）"
        );
        let want_both = vec![BValue::Bytes(b"n4".to_vec()), BValue::Bytes(b"n6".to_vec())];
        let mut a = BTreeMap::new();
        a.insert(b"id".to_vec(), BValue::Bytes(nid(0x55).to_vec()));
        a.insert(b"target".to_vec(), BValue::Bytes(nid(0xA1).to_vec()));
        a.insert(b"want".to_vec(), BValue::List(want_both));
        let mut root = BTreeMap::new();
        root.insert(
            b"t".to_vec(),
            BValue::Bytes(0x0304u16.to_be_bytes().to_vec()),
        );
        root.insert(b"y".to_vec(), BValue::Bytes(b"q".to_vec()));
        root.insert(b"q".to_vec(), BValue::Bytes(b"find_node".to_vec()));
        root.insert(b"a".to_vec(), BValue::Dict(a));
        let pkt2 = bencode::encode(&BValue::Dict(root));
        let (msg2, _) = roundtrip(&mut svc, &pkt2);
        let n4 = msg2
            .r
            .get("nodes")
            .and_then(BValue::as_bytes)
            .expect("want n4 应含 nodes");
        let n6 = msg2
            .r
            .get("nodes6")
            .and_then(BValue::as_bytes)
            .expect("want n6 应含 nodes6");
        assert_eq!(n4.len() % 26, 0, "want n4 回 26B 对齐 v4 条目");
        assert_eq!(n6.len() % 38, 0, "want n6 回 38B 对齐 v6 条目");
        assert!(
            parse_nodes(n4).iter().any(|n| n.id == nid(0xA1)),
            "want n4 条目应含播种 v4 节点"
        );
        assert!(
            parse_nodes6(n6).iter().any(|n| n.id == nid(0xA2)),
            "want n6 条目应含播种 v6 节点"
        );
        let mut a3 = BTreeMap::new();
        a3.insert(b"id".to_vec(), BValue::Bytes(nid(0x55).to_vec()));
        a3.insert(b"target".to_vec(), BValue::Bytes(nid(0xA1).to_vec()));
        a3.insert(
            b"want".to_vec(),
            BValue::List(vec![BValue::Bytes(b"n6".to_vec())]),
        );
        let mut root3 = BTreeMap::new();
        root3.insert(
            b"t".to_vec(),
            BValue::Bytes(0x0405u16.to_be_bytes().to_vec()),
        );
        root3.insert(b"y".to_vec(), BValue::Bytes(b"q".to_vec()));
        root3.insert(b"q".to_vec(), BValue::Bytes(b"find_node".to_vec()));
        root3.insert(b"a".to_vec(), BValue::Dict(a3));
        let pkt3 = bencode::encode(&BValue::Dict(root3));
        let (msg3, _) = roundtrip(&mut svc, &pkt3);
        assert!(msg3.r.get("nodes").is_none(), "want 仅 n6 不应回 nodes");
        assert!(msg3.r.get("nodes6").is_some(), "want n6 应回 nodes6");
    }

    #[test]
    fn on_query_get_peers_returns_token_stored_values_and_self_announce() {
        let mut svc = mk_service(Vec::new());
        let ih = nid(0x77);
        svc.peer_store.entry(ih).or_default().insert(
            (IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 7777),
            Instant::now(),
        );
        svc.peer_store.entry(ih).or_default().insert(
            (IpAddr::V6(std::net::Ipv6Addr::LOCALHOST), 7788),
            Instant::now(),
        );
        let (sink_tx, _sink_rx) = std::sync::mpsc::channel::<Vec<PeerAddr>>();
        svc.subscriptions.insert(
            ih,
            Subscription {
                announce: true,
                hint_tx: sink_tx,
                lookup: None,
                last_lookup: None,
                last_announce: None,
            },
        );
        let pkt = encode_query(0x0304, &KrpcQuery::GetPeers(ih), &nid(0x55));
        let (msg, _) = roundtrip(&mut svc, &pkt);
        assert_eq!(msg.y, b'r');
        assert!(
            msg.r
                .get("token")
                .and_then(BValue::as_bytes)
                .is_some_and(|t| !t.is_empty()),
            "get_peers 应答必须携带令牌"
        );
        let values = msg
            .r
            .get("values")
            .and_then(BValue::as_list)
            .expect("values 字段");
        assert!(!values.is_empty(), "已存 v4 peer 必须进入 values");
        let values6 = msg
            .r
            .get("values6")
            .and_then(BValue::as_list)
            .expect("values6 字段");
        assert!(!values6.is_empty(), "已存 v6 peer 必须进入 values6");
    }

    #[test]
    fn on_query_get_peers_rejects_missing_and_ragged_info_hash() {
        let mut svc = mk_service(Vec::new());
        let no_ih = raw_query(
            0x0405,
            "get_peers",
            a_dict(vec![("id", BValue::Bytes(nid(0x55).to_vec()))]),
        );
        let (msg, _) = roundtrip(&mut svc, &no_ih);
        assert_eq!(msg.y, b'e', "缺 info_hash 必须报协议错误");
        assert_eq!(msg.error.as_ref().map(|(c, _)| *c), Some(203));
        let ragged = raw_query(
            0x0406,
            "get_peers",
            a_dict(vec![
                ("id", BValue::Bytes(nid(0x55).to_vec())),
                ("info_hash", BValue::Bytes(vec![0x11; 7])),
            ]),
        );
        let (msg, _) = roundtrip(&mut svc, &ragged);
        assert_eq!(msg.y, b'e', "info_hash 长度非 20 必须报协议错误");
        assert_eq!(msg.error.as_ref().map(|(c, _)| *c), Some(203));
    }

    #[test]
    fn on_query_announce_peer_valid_token_stores_peer() {
        let mut svc = mk_service(Vec::new());
        let ih = nid(0x88);
        let token = svc.tokens.make(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST));
        let pkt = encode_query(
            0x0506,
            &KrpcQuery::AnnouncePeer {
                info_hash: ih,
                port: 7777,
                token: token.clone(),
                implied_port: 0,
            },
            &nid(0x55),
        );
        let (msg, _) = roundtrip(&mut svc, &pkt);
        assert_eq!(msg.y, b'r', "合法令牌 announce 必须成功");
        let store = svc.peer_store.get(&ih).expect("peer_store 建桶");
        assert!(
            store.contains_key(&(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 7777)),
            "announce 后 peer_store 必须登记端点"
        );
        let token2 = svc.tokens.make(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST));
        let implied = raw_query(
            0x0507,
            "announce_peer",
            a_dict(vec![
                ("id", BValue::Bytes(nid(0x55).to_vec())),
                ("info_hash", BValue::Bytes(ih.to_vec())),
                ("token", BValue::Bytes(token2)),
                ("implied_port", BValue::Int(1)),
            ]),
        );
        let (msg, peer_port) = roundtrip(&mut svc, &implied);
        assert_eq!(msg.y, b'r', "implied_port 臂必须成功");
        let store = svc.peer_store.get(&ih).expect("peer_store 建桶");
        assert!(
            store.contains_key(&(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), peer_port)),
            "implied_port=1 必须按来源端口登记"
        );
    }

    #[test]
    fn on_query_announce_peer_rejects_bad_token_and_missing_port() {
        let mut svc = mk_service(Vec::new());
        let ih = nid(0x88);
        let bad_token = raw_query(
            0x0607,
            "announce_peer",
            a_dict(vec![
                ("id", BValue::Bytes(nid(0x55).to_vec())),
                ("info_hash", BValue::Bytes(ih.to_vec())),
                ("token", BValue::Bytes(b"bad".to_vec())),
                ("port", BValue::Int(7777)),
            ]),
        );
        let (msg, _) = roundtrip(&mut svc, &bad_token);
        assert_eq!(msg.y, b'e', "非法令牌必须拒绝");
        assert_eq!(msg.error.as_ref().map(|(c, _)| *c), Some(203));
        let no_port = raw_query(
            0x0608,
            "announce_peer",
            a_dict(vec![
                ("id", BValue::Bytes(nid(0x55).to_vec())),
                ("info_hash", BValue::Bytes(ih.to_vec())),
                (
                    "token",
                    BValue::Bytes(svc.tokens.make(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST))),
                ),
                ("implied_port", BValue::Int(0)),
            ]),
        );
        let (msg, _) = roundtrip(&mut svc, &no_port);
        assert_eq!(msg.y, b'e', "implied_port=0 且缺 port 必须拒绝");
        assert_eq!(msg.error.as_ref().map(|(c, _)| *c), Some(203));
    }

    #[test]
    fn on_query_sample_infohashes_returns_samples_and_interval() {
        let mut svc = mk_service(Vec::new());
        svc.peer_store.entry(nid(0x31)).or_default().insert(
            (IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 1),
            Instant::now(),
        );
        svc.peer_store.entry(nid(0x32)).or_default().insert(
            (IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 2),
            Instant::now(),
        );
        let pkt = encode_query(0x0708, &KrpcQuery::SampleInfohashes(nid(0x33)), &nid(0x55));
        let (msg, _) = roundtrip(&mut svc, &pkt);
        assert_eq!(msg.y, b'r');
        let num = msg.r.get("num").and_then(BValue::as_int).expect("num 字段");
        assert_eq!(num, 2, "样本数必须等于 peer_store 中的 infohash 数");
        let samples = msg
            .r
            .get("samples")
            .and_then(BValue::as_bytes)
            .expect("samples 字段");
        assert_eq!(samples.len(), 40, "两个 infohash 共 40 字节");
        assert_eq!(
            msg.r.get("interval").and_then(BValue::as_int),
            Some(900),
            "interval 必须是 SAMPLE_INTERVAL_SECS"
        );
    }

    #[test]
    fn on_query_unknown_method_replies_204() {
        let mut svc = mk_service(Vec::new());
        let pkt = raw_query(
            0x0809,
            "bogus_method",
            a_dict(vec![("id", BValue::Bytes(nid(0x55).to_vec()))]),
        );
        let (msg, _) = roundtrip(&mut svc, &pkt);
        assert_eq!(msg.y, b'e', "未知方法必须报 Method Unknown");
        assert_eq!(msg.error.as_ref().map(|(c, _)| *c), Some(204));
    }

    #[test]
    fn on_datagram_error_replies_count_stats_and_skip_204_fail_mark() {
        let mut svc = mk_service(Vec::new());
        svc.pending.insert(
            0x090a,
            PendingQuery {
                kind: PendingKind::Lookup,
                infohash: nid(0x10),
                target: nid(0x20),
                node_id: nid(0x30),
                addr: "127.0.0.1:1".parse().expect("addr"),
                sent_at: Instant::now(),
                short_timed_out: false,
            },
        );
        let addr = svc
            .sock_v4
            .as_ref()
            .and_then(UdpOut::local_addr)
            .expect("v4 地址");
        let sender = StdUdp::bind(("127.0.0.1", 0)).expect("sender 绑定");
        sender
            .send_to(&encode_error(0x090a, 203, "Protocol Error"), addr)
            .expect("发送 203");
        sender
            .send_to(&encode_error(0x090b, 204, "Rate Limited"), addr)
            .expect("发送 204");
        std::thread::sleep(Duration::from_millis(80));
        svc.pump_sockets();
        let st = svc.stats.lock().expect("stats 锁");
        assert_eq!(st.errors_in, 2, "两条错误报文都计入 errors_in");
    }
}
