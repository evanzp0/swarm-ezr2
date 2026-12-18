use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sha1::{Digest, Sha1};
use tokio::net::UdpSocket;

use crate::bencode::{decode, encode, Entry};
use crate::tracker::PeerAddr;

pub const KAD_K: usize = 8;
pub const NUM_BUCKETS: usize = 160;
pub const TOKEN_SECRET_WINDOW: Duration = Duration::from_secs(300);
pub const QUERY_TIMEOUT: Duration = Duration::from_secs(5);
pub const SAMPLE_INFOHASHES_INTERVAL_SECS: u64 = 21600;
pub const SAMPLE_INFOHASHES_INTERVAL_MAX: i64 = 21600;
pub const SAMPLE_INFOHASHES_MAX_COUNT: usize = 20;

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord, Hash)]
pub struct NodeId(pub [u8; 20]);

impl NodeId {
    pub fn random() -> NodeId {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let mut state = (nanos as u64) ^ 0x9E37_79B9_7F4A_7C15;
        let mut raw = [0u8; 20];
        for slot in raw.iter_mut() {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            *slot = (state >> 33) as u8;
        }
        NodeId(raw)
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<NodeId> {
        let raw: [u8; 20] = bytes.try_into().ok()?;
        Some(NodeId(raw))
    }

    pub fn distance(self, other: NodeId) -> [u8; 20] {
        let mut out = [0u8; 20];
        for i in 0..20 {
            out[i] = self.0[i] ^ other.0[i];
        }
        out
    }

    pub fn bucket_index(self, other: NodeId) -> usize {
        let d = self.distance(other);
        let mut zeros = 0usize;
        for byte in d {
            if byte == 0 {
                zeros += 8;
                continue;
            }
            zeros += byte.leading_zeros() as usize;
            break;
        }
        NUM_BUCKETS - 1 - zeros.min(NUM_BUCKETS - 1)
    }

    pub fn leading_zeros_to(self, target: NodeId) -> [u8; 20] {
        self.distance(target)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DhtQuery {
    Ping,
    FindNode {
        target: NodeId,
    },
    GetPeers {
        info_hash: [u8; 20],
    },
    AnnouncePeer {
        info_hash: [u8; 20],
        port: u16,
        implied_port: bool,
        token: Vec<u8>,
    },
    SampleInfohashes {
        target: NodeId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DhtReply {
    pub id: NodeId,
    pub nodes: Vec<(NodeId, SocketAddr)>,
    pub values: Vec<PeerAddr>,
    pub token: Option<Vec<u8>>,
    pub interval: Option<i64>,
    pub num: Option<i64>,
    pub samples: Vec<[u8; 20]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SampleInfohashesReply {
    pub id: NodeId,
    pub interval: i64,
    pub num: i64,
    pub samples: Vec<[u8; 20]>,
    pub nodes: Vec<(NodeId, SocketAddr)>,
}

pub fn encode_query(transaction: &[u8], q: &DhtQuery, own_id: NodeId) -> Vec<u8> {
    let mut a = Entry::Dict(Vec::new());
    a.insert("id", Entry::Str(own_id.0.to_vec()));
    match q {
        DhtQuery::Ping => {}
        DhtQuery::FindNode { target } => {
            a.insert("target", Entry::Str(target.0.to_vec()));
        }
        DhtQuery::GetPeers { info_hash } => {
            a.insert("info_hash", Entry::Str(info_hash.to_vec()));
        }
        DhtQuery::AnnouncePeer {
            info_hash,
            port,
            implied_port,
            token,
        } => {
            a.insert("info_hash", Entry::Str(info_hash.to_vec()));
            a.insert("port", Entry::Int(i64::from(*port)));
            a.insert(
                "implied_port",
                Entry::Int(i64::from(u8::from(*implied_port))),
            );
            a.insert("token", Entry::Str(token.clone()));
        }
        DhtQuery::SampleInfohashes { target } => {
            a.insert("target", Entry::Str(target.0.to_vec()));
        }
    }
    let mut d = Entry::Dict(Vec::new());
    d.insert("t", Entry::Str(transaction.to_vec()));
    d.insert("y", Entry::str("q"));
    let qname = match q {
        DhtQuery::Ping => "ping",
        DhtQuery::FindNode { .. } => "find_node",
        DhtQuery::GetPeers { .. } => "get_peers",
        DhtQuery::AnnouncePeer { .. } => "announce_peer",
        DhtQuery::SampleInfohashes { .. } => "sample_infohashes",
    };
    d.insert("q", Entry::str(qname));
    d.insert("a", a);
    encode(&d)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DhtIncoming {
    Query {
        transaction: Vec<u8>,
        query: DhtQuery,
    },
    Reply {
        transaction: Vec<u8>,
        reply: DhtReply,
    },
    Error {
        transaction: Vec<u8>,
        code: i64,
    },
    Malformed,
}

pub fn decode_message(data: &[u8]) -> DhtIncoming {
    let Ok(root) = decode(data) else {
        return DhtIncoming::Malformed;
    };
    let Some(transaction) = root
        .get("t")
        .and_then(|v| v.as_str_bytes())
        .map(<[u8]>::to_vec)
    else {
        return DhtIncoming::Malformed;
    };
    match root.get("y").and_then(|v| v.as_str_bytes()) {
        Some(b"q") => {
            let Some(a) = root.get("a") else {
                return DhtIncoming::Malformed;
            };
            if a.get("id")
                .and_then(|v| v.as_str_bytes())
                .and_then(NodeId::from_bytes)
                .is_none()
            {
                return DhtIncoming::Malformed;
            }
            match root.get("q").and_then(|v| v.as_str_bytes()) {
                Some(b"ping") => DhtIncoming::Query {
                    transaction,
                    query: DhtQuery::Ping,
                },
                Some(b"find_node") => {
                    let Some(target) = a
                        .get("target")
                        .and_then(|v| v.as_str_bytes())
                        .and_then(NodeId::from_bytes)
                    else {
                        return DhtIncoming::Malformed;
                    };
                    DhtIncoming::Query {
                        transaction,
                        query: DhtQuery::FindNode { target },
                    }
                }
                Some(b"get_peers") => {
                    let Some(info_hash) = a
                        .get("info_hash")
                        .and_then(|v| v.as_str_bytes())
                        .and_then(|ih| <[u8; 20]>::try_from(ih).ok())
                    else {
                        return DhtIncoming::Malformed;
                    };
                    DhtIncoming::Query {
                        transaction,
                        query: DhtQuery::GetPeers { info_hash },
                    }
                }
                Some(b"announce_peer") => {
                    let Some(info_hash) = a
                        .get("info_hash")
                        .and_then(|v| v.as_str_bytes())
                        .and_then(|ih| <[u8; 20]>::try_from(ih).ok())
                    else {
                        return DhtIncoming::Malformed;
                    };
                    let port = a
                        .get("port")
                        .and_then(|v| v.as_int())
                        .and_then(|p| u16::try_from(p).ok())
                        .unwrap_or(0);
                    let implied_port = a
                        .get("implied_port")
                        .and_then(|v| v.as_int())
                        .is_some_and(|v| v != 0);
                    let token = a
                        .get("token")
                        .and_then(|v| v.as_str_bytes())
                        .map(<[u8]>::to_vec)
                        .unwrap_or_default();
                    DhtIncoming::Query {
                        transaction,
                        query: DhtQuery::AnnouncePeer {
                            info_hash,
                            port,
                            implied_port,
                            token,
                        },
                    }
                }
                Some(b"sample_infohashes") => {
                    let Some(target) = a
                        .get("target")
                        .and_then(|v| v.as_str_bytes())
                        .and_then(NodeId::from_bytes)
                    else {
                        return DhtIncoming::Malformed;
                    };
                    DhtIncoming::Query {
                        transaction,
                        query: DhtQuery::SampleInfohashes { target },
                    }
                }
                _ => DhtIncoming::Malformed,
            }
        }
        Some(b"r") => {
            let Some(r) = root.get("r") else {
                return DhtIncoming::Malformed;
            };
            let Some(id) = r
                .get("id")
                .and_then(|v| v.as_str_bytes())
                .and_then(NodeId::from_bytes)
            else {
                return DhtIncoming::Malformed;
            };
            let nodes = r
                .get("nodes")
                .and_then(|v| v.as_str_bytes())
                .map(unpack_nodes)
                .unwrap_or_default();
            let values = r
                .get("values")
                .and_then(|v| v.as_list())
                .map(|list| {
                    list.iter()
                        .filter_map(|v| v.as_str_bytes())
                        .filter_map(|b| match b.len() {
                            6 => b.try_into().ok().and_then(|c: [u8; 6]| compact_peer(&c)),
                            18 => compact_peer_v6(b),
                            _ => None,
                        })
                        .collect()
                })
                .unwrap_or_default();
            let token = r
                .get("token")
                .and_then(|v| v.as_str_bytes())
                .map(<[u8]>::to_vec);
            let interval = r.get("interval").and_then(|v| v.as_int());
            let num = r.get("num").and_then(|v| v.as_int());
            let samples = r
                .get("samples")
                .and_then(|v| v.as_str_bytes())
                .map(|bytes| {
                    bytes
                        .chunks_exact(20)
                        .filter_map(|c| <[u8; 20]>::try_from(c).ok())
                        .collect()
                })
                .unwrap_or_default();
            DhtIncoming::Reply {
                transaction,
                reply: DhtReply {
                    id,
                    nodes,
                    values,
                    token,
                    interval,
                    num,
                    samples,
                },
            }
        }
        Some(b"e") => {
            let code = root
                .get("e")
                .and_then(|v| v.as_list())
                .and_then(|l| l.first())
                .and_then(|v| v.as_int())
                .unwrap_or(0);
            DhtIncoming::Error { transaction, code }
        }
        _ => DhtIncoming::Malformed,
    }
}

pub fn encode_reply(
    transaction: &[u8],
    own_id: NodeId,
    nodes: &[(NodeId, SocketAddr)],
    values: &[PeerAddr],
    token: Option<&[u8]>,
) -> Vec<u8> {
    let mut r = Entry::Dict(Vec::new());
    r.insert("id", Entry::Str(own_id.0.to_vec()));
    if !nodes.is_empty() {
        r.insert("nodes", Entry::Str(pack_nodes(nodes)));
    }
    if !values.is_empty() {
        let vals: Vec<Entry> = values
            .iter()
            .map(|p| {
                let mut b = match p.ip {
                    std::net::IpAddr::V4(v4) => v4.octets().to_vec(),
                    std::net::IpAddr::V6(v6) => v6.octets().to_vec(),
                };
                b.extend_from_slice(&p.port.to_be_bytes());
                Entry::Str(b)
            })
            .collect();
        r.insert("values", Entry::List(vals));
    }
    if let Some(token) = token {
        r.insert("token", Entry::Str(token.to_vec()));
    }
    let mut d = Entry::Dict(Vec::new());
    d.insert("t", Entry::Str(transaction.to_vec()));
    d.insert("y", Entry::str("r"));
    d.insert("r", r);
    encode(&d)
}

pub fn encode_sample_reply(
    transaction: &[u8],
    own_id: NodeId,
    interval: i64,
    num: i64,
    samples: &[[u8; 20]],
    nodes: &[(NodeId, SocketAddr)],
) -> Vec<u8> {
    let mut r = Entry::Dict(Vec::new());
    r.insert("id", Entry::Str(own_id.0.to_vec()));
    r.insert(
        "interval",
        Entry::Int(interval.clamp(0, SAMPLE_INFOHASHES_INTERVAL_MAX)),
    );
    r.insert("num", Entry::Int(num));
    let mut body = Vec::with_capacity(samples.len() * 20);
    for hash in samples {
        body.extend_from_slice(hash);
    }
    r.insert("samples", Entry::Str(body));
    if !nodes.is_empty() {
        r.insert("nodes", Entry::Str(pack_nodes(nodes)));
    }
    let mut d = Entry::Dict(Vec::new());
    d.insert("t", Entry::Str(transaction.to_vec()));
    d.insert("y", Entry::str("r"));
    d.insert("r", r);
    encode(&d)
}

pub fn pick_sample_keys(keys: &[[u8; 20]], max_count: usize, seed: u64) -> Vec<[u8; 20]> {
    let count = max_count.min(keys.len());
    let mut to_pick = count;
    let mut candidates = keys.len();
    let mut state = seed;
    let mut out = Vec::with_capacity(count);
    for key in keys {
        if to_pick == 0 {
            break;
        }
        candidates = candidates.saturating_sub(1);
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let roll = if candidates == 0 {
            0
        } else {
            ((state >> 33) as u32) % (candidates as u32)
        };
        if roll >= to_pick as u32 {
            continue;
        }
        out.push(*key);
        to_pick -= 1;
    }
    out
}

pub fn sample_refresh_due(
    created_ago: Duration,
    interval_secs: u64,
    cached_count: usize,
    max_count: usize,
) -> bool {
    interval_secs == 0
        || created_ago >= Duration::from_secs(interval_secs)
        || cached_count < max_count
}

pub fn pack_nodes(nodes: &[(NodeId, SocketAddr)]) -> Vec<u8> {
    let mut out = Vec::with_capacity(nodes.len() * 26);
    for (id, addr) in nodes {
        out.extend_from_slice(&id.0);
        match addr.ip() {
            std::net::IpAddr::V4(v4) => out.extend_from_slice(&v4.octets()),
            std::net::IpAddr::V6(v6) => out.extend_from_slice(&v6.octets()),
        }
        out.extend_from_slice(&addr.port().to_be_bytes());
    }
    out
}

pub fn unpack_nodes(bytes: &[u8]) -> Vec<(NodeId, SocketAddr)> {
    bytes
        .chunks_exact(26)
        .filter_map(|c| {
            let id = NodeId::from_bytes(&c[..20])?;
            let ip = std::net::IpAddr::V4(std::net::Ipv4Addr::new(c[20], c[21], c[22], c[23]));
            let port = u16::from_be_bytes([c[24], c[25]]);
            Some((id, SocketAddr::new(ip, port)))
        })
        .collect()
}

pub fn compact_peer_v6(bytes: &[u8]) -> Option<PeerAddr> {
    if bytes.len() != 18 {
        return None;
    }
    let octets: [u8; 16] = bytes.get(..16)?.try_into().ok()?;
    Some(PeerAddr {
        ip: std::net::IpAddr::V6(std::net::Ipv6Addr::from(octets)),
        port: u16::from_be_bytes([bytes[16], bytes[17]]),
    })
}

pub fn compact_peer(bytes: &[u8; 6]) -> Option<PeerAddr> {
    Some(PeerAddr {
        ip: std::net::IpAddr::V4(std::net::Ipv4Addr::new(
            bytes[0], bytes[1], bytes[2], bytes[3],
        )),
        port: u16::from_be_bytes([bytes[4], bytes[5]]),
    })
}

pub struct TokenSecrets {
    current: [u8; 16],
    previous: [u8; 16],
    rotated: Instant,
}

impl TokenSecrets {
    pub fn new() -> TokenSecrets {
        let id = NodeId::random();
        TokenSecrets {
            current: id.0[..16].try_into().unwrap(),
            previous: id.0[..16].try_into().unwrap(),
            rotated: Instant::now(),
        }
    }

    fn rotate_if_due(&mut self) {
        if self.rotated.elapsed() >= TOKEN_SECRET_WINDOW {
            self.previous = self.current;
            let id = NodeId::random();
            self.current = id.0[..16].try_into().unwrap();
            self.rotated = Instant::now();
        }
    }

    pub fn issue(&mut self, addr: SocketAddr) -> Vec<u8> {
        self.rotate_if_due();
        let mut hasher = Sha1::new();
        hasher.update(self.current);
        hasher.update(addr.to_string());
        hasher.finalize()[..5].to_vec()
    }

    pub fn verify(&mut self, addr: SocketAddr, token: &[u8]) -> bool {
        self.rotate_if_due();
        for secret in [self.current, self.previous] {
            let mut hasher = Sha1::new();
            hasher.update(secret);
            hasher.update(addr.to_string());
            if &hasher.finalize()[..5] == token {
                return true;
            }
        }
        false
    }
}

type PeerStore = Mutex<HashMap<[u8; 20], Vec<PeerAddr>>>;

struct SampleCache {
    created: Instant,
    samples: Vec<[u8; 20]>,
}

pub struct DhtNode {
    pub id: NodeId,
    socket: Arc<UdpSocket>,
    peers: Arc<PeerStore>,
    tokens: Arc<Mutex<TokenSecrets>>,
    abort: Arc<std::sync::atomic::AtomicBool>,
}

impl DhtNode {
    pub async fn start() -> std::io::Result<(DhtNode, u16)> {
        let socket = Arc::new(UdpSocket::bind("127.0.0.1:0").await?);
        Self::serve_with(socket)
    }

    pub fn start_sync() -> std::io::Result<(DhtNode, u16)> {
        let std_sock = std::net::UdpSocket::bind("127.0.0.1:0")?;
        std_sock.set_nonblocking(true)?;
        let socket = Arc::new(UdpSocket::from_std(std_sock)?);
        Self::serve_with(socket)
    }

    fn serve_with(socket: Arc<UdpSocket>) -> std::io::Result<(DhtNode, u16)> {
        let port = socket.local_addr()?.port();
        let node = DhtNode {
            id: NodeId::random(),
            socket,
            peers: Arc::new(PeerStore::default()),
            tokens: Arc::new(Mutex::new(TokenSecrets::new())),
            abort: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        };
        let runner = NodeRunner {
            id: node.id,
            socket: node.socket.clone(),
            peers: node.peers.clone(),
            tokens: node.tokens.clone(),
            samples: Arc::new(Mutex::new(None)),
        };
        let abort = node.abort.clone();
        tokio::spawn(async move {
            runner.serve(abort).await;
        });
        Ok((node, port))
    }

    pub fn stop(&self) {
        self.abort.store(true, Ordering::Relaxed);
    }

    pub fn store_peer(&self, info_hash: [u8; 20], peer: PeerAddr) {
        self.peers
            .lock()
            .unwrap()
            .entry(info_hash)
            .or_default()
            .push(peer);
    }

    pub fn stored_peers(&self, info_hash: [u8; 20]) -> Vec<PeerAddr> {
        self.peers
            .lock()
            .unwrap()
            .get(&info_hash)
            .cloned()
            .unwrap_or_default()
    }
}

struct NodeRunner {
    id: NodeId,
    socket: Arc<UdpSocket>,
    peers: Arc<PeerStore>,
    tokens: Arc<Mutex<TokenSecrets>>,
    samples: Arc<Mutex<Option<SampleCache>>>,
}

impl NodeRunner {
    fn sample_reply_data(&self) -> (usize, Vec<[u8; 20]>) {
        let keys: Vec<[u8; 20]> = self.peers.lock().unwrap().keys().copied().collect();
        let num = keys.len();
        let max = SAMPLE_INFOHASHES_MAX_COUNT.min(num);
        let mut cache = self.samples.lock().unwrap();
        let samples = match cache.as_ref() {
            Some(c)
                if !sample_refresh_due(
                    c.created.elapsed(),
                    SAMPLE_INFOHASHES_INTERVAL_SECS,
                    c.samples.len(),
                    max,
                ) =>
            {
                c.samples.clone()
            }
            _ => {
                let seed = keys.first().copied().map_or(0, |k| {
                    u64::from_be_bytes(k[..8].try_into().unwrap_or([0; 8]))
                });
                let picked = pick_sample_keys(&keys, SAMPLE_INFOHASHES_MAX_COUNT, seed);
                *cache = Some(SampleCache {
                    created: Instant::now(),
                    samples: picked.clone(),
                });
                picked
            }
        };
        drop(cache);
        (num, samples)
    }

    async fn serve(self, abort: Arc<std::sync::atomic::AtomicBool>) {
        let mut buf = [0u8; 1500];
        while !abort.load(Ordering::Relaxed) {
            let Ok((len, from)) = self.socket.recv_from(&mut buf).await else {
                break;
            };
            let data = buf[..len].to_vec();
            self.handle(from, &data).await;
        }
    }

    async fn handle(&self, from: SocketAddr, data: &[u8]) {
        let DhtIncoming::Query { transaction, query } = decode_message(data) else {
            return;
        };
        match query {
            DhtQuery::Ping | DhtQuery::FindNode { .. } => {
                let reply = encode_reply(&transaction, self.id, &[], &[], None);
                let _ = self.socket.send_to(&reply, from).await;
            }
            DhtQuery::GetPeers { info_hash } => {
                let token = self.tokens.lock().unwrap().issue(from);
                let values = self
                    .peers
                    .lock()
                    .unwrap()
                    .get(&info_hash)
                    .cloned()
                    .unwrap_or_default();
                let reply = encode_reply(&transaction, self.id, &[], &values, Some(&token));
                let _ = self.socket.send_to(&reply, from).await;
            }
            DhtQuery::AnnouncePeer {
                info_hash,
                port,
                implied_port,
                token,
            } => {
                if self.tokens.lock().unwrap().verify(from, &token) {
                    let announce_port = if implied_port { from.port() } else { port };
                    self.peers
                        .lock()
                        .unwrap()
                        .entry(info_hash)
                        .or_default()
                        .push(PeerAddr {
                            ip: from.ip(),
                            port: announce_port,
                        });
                    let reply = encode_reply(&transaction, self.id, &[], &[], None);
                    let _ = self.socket.send_to(&reply, from).await;
                }
            }
            DhtQuery::SampleInfohashes { target: _ } => {
                let (num, samples) = self.sample_reply_data();
                let reply = encode_sample_reply(
                    &transaction,
                    self.id,
                    SAMPLE_INFOHASHES_INTERVAL_SECS as i64,
                    num as i64,
                    &samples,
                    &[],
                );
                let _ = self.socket.send_to(&reply, from).await;
            }
        }
    }
}

pub struct DhtClient {
    socket: Arc<UdpSocket>,
    transaction: AtomicU32,
}

impl DhtClient {
    pub async fn start() -> std::io::Result<DhtClient> {
        let socket = Arc::new(UdpSocket::bind("0.0.0.0:0").await?);
        Ok(DhtClient {
            socket,
            transaction: AtomicU32::new(1),
        })
    }

    pub fn start_sync() -> std::io::Result<DhtClient> {
        let std_sock = std::net::UdpSocket::bind("0.0.0.0:0")?;
        std_sock.set_nonblocking(true)?;
        Ok(DhtClient {
            socket: Arc::new(UdpSocket::from_std(std_sock)?),
            transaction: AtomicU32::new(1),
        })
    }

    async fn roundtrip(&self, addr: SocketAddr, payload: Vec<u8>) -> Result<Vec<u8>, String> {
        let _ = self.socket.send_to(&payload, addr).await;
        let mut buf = vec![0u8; 1500];
        let deadline = tokio::time::sleep(QUERY_TIMEOUT);
        tokio::select! {
            _ = deadline => Err("查询超时".to_string()),
            res = self.socket.recv_from(&mut buf) => {
                match res {
                    Ok((len, from)) if from == addr => Ok(buf[..len].to_vec()),
                    Ok(_) => Err("来源地址不匹配".to_string()),
                    Err(e) => Err(e.to_string()),
                }
            }
        }
    }

    pub async fn ping(&self, addr: SocketAddr) -> Result<NodeId, String> {
        let t = self
            .transaction
            .fetch_add(1, Ordering::Relaxed)
            .to_be_bytes();
        let q = encode_query(&t, &DhtQuery::Ping, NodeId::random());
        let reply = self.roundtrip(addr, q).await?;
        match decode_message(&reply) {
            DhtIncoming::Reply { reply, .. } => Ok(reply.id),
            DhtIncoming::Error { code, .. } => Err(format!("DHT 错误 {code}")),
            _ => Err("响应形态非法".to_string()),
        }
    }

    pub async fn get_peers(
        &self,
        addr: SocketAddr,
        info_hash: [u8; 20],
    ) -> Result<(Vec<PeerAddr>, Option<Vec<u8>>), String> {
        let t = self
            .transaction
            .fetch_add(1, Ordering::Relaxed)
            .to_be_bytes();
        let q = encode_query(&t, &DhtQuery::GetPeers { info_hash }, NodeId::random());
        let reply = self.roundtrip(addr, q).await?;
        match decode_message(&reply) {
            DhtIncoming::Reply { reply, .. } => Ok((reply.values, reply.token)),
            DhtIncoming::Error { code, .. } => Err(format!("DHT 错误 {code}")),
            _ => Err("响应形态非法".to_string()),
        }
    }

    pub async fn announce_peer(
        &self,
        addr: SocketAddr,
        info_hash: [u8; 20],
        port: u16,
        token: Vec<u8>,
    ) -> Result<(), String> {
        let t = self
            .transaction
            .fetch_add(1, Ordering::Relaxed)
            .to_be_bytes();
        let q = encode_query(
            &t,
            &DhtQuery::AnnouncePeer {
                info_hash,
                port,
                implied_port: false,
                token,
            },
            NodeId::random(),
        );
        let reply = self.roundtrip(addr, q).await?;
        match decode_message(&reply) {
            DhtIncoming::Reply { .. } => Ok(()),
            DhtIncoming::Error { code, .. } => Err(format!("DHT 错误 {code}")),
            _ => Err("响应形态非法".to_string()),
        }
    }

    pub async fn sample_infohashes(
        &self,
        addr: SocketAddr,
        target: NodeId,
    ) -> Result<SampleInfohashesReply, String> {
        let t = self
            .transaction
            .fetch_add(1, Ordering::Relaxed)
            .to_be_bytes();
        let q = encode_query(&t, &DhtQuery::SampleInfohashes { target }, NodeId::random());
        let reply = self.roundtrip(addr, q).await?;
        match decode_message(&reply) {
            DhtIncoming::Reply { reply, .. } => Ok(SampleInfohashesReply {
                id: reply.id,
                interval: reply.interval.unwrap_or_default(),
                num: reply.num.unwrap_or_default(),
                samples: reply.samples,
                nodes: reply.nodes,
            }),
            DhtIncoming::Error { code, .. } => Err(format!("DHT 错误 {code}")),
            _ => Err("响应形态非法".to_string()),
        }
    }

    pub async fn lookup_peers(&self, seeds: &[String], info_hash: [u8; 20]) -> Vec<PeerAddr> {
        let mut found: Vec<PeerAddr> = Vec::new();
        let mut seen: Vec<SocketAddr> = Vec::new();
        for seed in seeds {
            let Ok(resolved) = tokio::net::lookup_host(seed).await else {
                continue;
            };
            for addr in resolved {
                if seen.contains(&addr) {
                    continue;
                }
                seen.push(addr);
                if let Ok((values, token)) = self.get_peers(addr, info_hash).await {
                    for peer in values {
                        if !found.contains(&peer) {
                            found.push(peer);
                        }
                    }
                    if let Some(token) = token {
                        let _ = self.announce_peer(addr, info_hash, 0, token).await;
                    }
                }
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_is_xor() {
        let a = NodeId([0x0f; 20]);
        let b = NodeId([0xf0; 20]);
        assert_eq!(a.distance(b), [0xff; 20]);
        assert_eq!(a.distance(a), [0; 20]);
    }

    #[test]
    fn bucket_index_ranks_shared_prefix() {
        let base = NodeId([0xff; 20]);
        let near = NodeId([
            0xff, 0xff, 0xff, 0xfe, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ]);
        let far = NodeId([
            0x01, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ]);
        assert!(base.bucket_index(near) < base.bucket_index(far));
        assert_eq!(base.bucket_index(base), 0);
        assert!(base.bucket_index(near) < NUM_BUCKETS);
    }

    #[test]
    fn query_decode_round_trip() {
        let t = b"aa";
        let target = NodeId::random();
        let q = encode_query(t, &DhtQuery::FindNode { target }, NodeId::random());
        match decode_message(&q) {
            DhtIncoming::Query {
                transaction,
                query: DhtQuery::FindNode { target: back },
            } => {
                assert_eq!(transaction, t.to_vec());
                assert_eq!(back, target);
            }
            _ => panic!("find_node 应解码"),
        }
        let ih = [9u8; 20];
        let q2 = encode_query(
            b"bb",
            &DhtQuery::AnnouncePeer {
                info_hash: ih,
                port: 6881,
                implied_port: true,
                token: vec![1, 2, 3, 4, 5],
            },
            NodeId::random(),
        );
        match decode_message(&q2) {
            DhtIncoming::Query {
                query:
                    DhtQuery::AnnouncePeer {
                        info_hash: back_ih,
                        port,
                        implied_port,
                        token,
                    },
                ..
            } => {
                assert_eq!(back_ih, ih);
                assert_eq!(port, 6881);
                assert!(implied_port);
                assert_eq!(token, vec![1, 2, 3, 4, 5]);
            }
            _ => panic!("announce_peer 应解码"),
        }
        assert!(matches!(
            decode_message(&q2[..q2.len() - 1]),
            DhtIncoming::Malformed
        ));
    }

    #[test]
    fn values_decode_accepts_ipv6_entries() {
        let v6: Vec<u8> = [0x20u8, 0x01, 0x0d, 0xb8]
            .iter()
            .chain(std::iter::repeat(&0u8).take(12))
            .copied()
            .chain([0x1a, 0xe1])
            .collect();
        assert_eq!(compact_peer_v6(&v6).map(|p| p.port), Some(6881));
        assert!(compact_peer_v6(&v6[..17]).is_none());
        let mut msg: Vec<u8> = b"d1:rd2:id20:".to_vec();
        msg.extend_from_slice(&[7u8; 20]);
        msg.extend_from_slice(b"6:valuesl18:");
        msg.extend_from_slice(&v6);
        msg.extend_from_slice(b"ee1:t2:aa1:y1:re");
        match decode_message(&msg) {
            DhtIncoming::Reply { reply, .. } => {
                assert_eq!(reply.values.len(), 1);
                assert_eq!(
                    reply.values[0].ip,
                    std::net::IpAddr::V6("2001:db8::".parse().unwrap())
                );
            }
            _ => panic!("合法回复应解码"),
        }
    }

    #[test]
    fn malformed_messages_classified() {
        assert!(matches!(
            decode_message(b"not-bencode"),
            DhtIncoming::Malformed
        ));
        assert!(matches!(
            decode_message(b"d1:y1:re"),
            DhtIncoming::Malformed
        ));
        assert!(matches!(
            decode_message(b"d1:t2:aa1:y1:e1:eli204e9:malformedee"),
            DhtIncoming::Error { code: 204, .. }
        ));
    }

    #[test]
    fn nodes_packing_round_trip() {
        let entries = vec![
            (
                NodeId([1; 20]),
                "127.0.0.1:6881".parse::<SocketAddr>().unwrap(),
            ),
            (
                NodeId([2; 20]),
                "10.0.0.9:80".parse::<SocketAddr>().unwrap(),
            ),
        ];
        let packed = pack_nodes(&entries);
        assert_eq!(packed.len(), 52);
        assert_eq!(unpack_nodes(&packed), entries);
        assert_eq!(
            unpack_nodes(&packed[..25]),
            Vec::<(NodeId, SocketAddr)>::new()
        );
    }

    #[test]
    fn token_issue_and_verify_within_window() {
        let mut secrets = TokenSecrets::new();
        let addr: SocketAddr = "127.0.0.1:12345".parse().unwrap();
        let token = secrets.issue(addr);
        assert!(secrets.verify(addr, &token));
        let other: SocketAddr = "127.0.0.1:9999".parse().unwrap();
        assert!(!secrets.verify(other, &token));
        assert!(!secrets.verify(addr, &[9u8; 5]));
    }

    #[tokio::test]
    async fn in_process_node_serves_get_peers_and_announce() {
        let (node, port) = DhtNode::start().await.unwrap();
        let addr: SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();
        let client = DhtClient::start().await.unwrap();
        let id = client.ping(addr).await.unwrap();
        assert_eq!(id, node.id);
        let ih = [7u8; 20];
        let peer = PeerAddr {
            ip: std::net::IpAddr::V4(std::net::Ipv4Addr::new(1, 2, 3, 4)),
            port: 7000,
        };
        node.store_peer(ih, peer);
        let (values, token) = client.get_peers(addr, ih).await.unwrap();
        assert_eq!(values, vec![peer]);
        let token = token.expect("get_peers 应下发 token");
        client.announce_peer(addr, ih, 6881, token).await.unwrap();
        assert!(node.stored_peers(ih).contains(&PeerAddr {
            ip: addr.ip(),
            port: 6881,
        }));
        let bad = client.announce_peer(addr, ih, 6881, vec![0u8; 5]).await;
        assert!(bad.is_err(), "无效 token 的 announce 被拒（无响应）");
        let found = client.lookup_peers(&[addr.to_string()], ih).await;
        assert!(found.contains(&peer));
        node.stop();
    }

    #[test]
    fn sample_infohashes_query_round_trip() {
        let t = b"sm1";
        let target = NodeId::random();
        let q = encode_query(t, &DhtQuery::SampleInfohashes { target }, NodeId::random());
        match decode_message(&q) {
            DhtIncoming::Query {
                transaction,
                query: DhtQuery::SampleInfohashes { target: back },
            } => {
                assert_eq!(transaction, t.to_vec());
                assert_eq!(back, target);
            }
            other => panic!("sample_infohashes 查询应解码: {other:?}"),
        }
        let no_target = {
            let mut a = Entry::Dict(Vec::new());
            a.insert("id", Entry::Str(NodeId::random().0.to_vec()));
            let mut d = Entry::Dict(Vec::new());
            d.insert("t", Entry::str("t2"));
            d.insert("y", Entry::str("q"));
            d.insert("q", Entry::str("sample_infohashes"));
            d.insert("a", a);
            encode(&d)
        };
        assert!(
            matches!(decode_message(&no_target), DhtIncoming::Malformed),
            "缺 target 的 sample_infohashes 按畸形处理"
        );
    }

    #[test]
    fn sample_reply_encode_and_parse() {
        let samples: Vec<[u8; 20]> = vec![[1u8; 20], [2u8; 20], [3u8; 20]];
        let body = encode_sample_reply(b"rt9", NodeId::random(), 21600, 42, &samples, &[]);
        match decode_message(&body) {
            DhtIncoming::Reply { reply, .. } => {
                assert_eq!(reply.interval, Some(21600));
                assert_eq!(reply.num, Some(42));
                assert_eq!(reply.samples, samples);
            }
            other => panic!("样例响应应解码为 Reply: {other:?}"),
        }
        let over = encode_sample_reply(b"rt8", NodeId::random(), 99999, 1, &[], &[]);
        match decode_message(&over) {
            DhtIncoming::Reply { reply, .. } => {
                assert_eq!(reply.interval, Some(SAMPLE_INFOHASHES_INTERVAL_MAX));
            }
            _ => panic!(),
        }
        let mut long_samples = Vec::new();
        for hash in &samples {
            long_samples.extend_from_slice(hash);
        }
        long_samples.extend_from_slice(&[0u8; 7]);
        let padded = {
            let mut r = Entry::Dict(Vec::new());
            r.insert("id", Entry::Str(NodeId::random().0.to_vec()));
            r.insert("interval", Entry::Int(30));
            r.insert("num", Entry::Int(1));
            r.insert("samples", Entry::Str(long_samples));
            let mut d = Entry::Dict(Vec::new());
            d.insert("t", Entry::str("rt7"));
            d.insert("y", Entry::str("r"));
            d.insert("r", r);
            encode(&d)
        };
        match decode_message(&padded) {
            DhtIncoming::Reply { reply, .. } => {
                assert_eq!(reply.samples.len(), 3, "非整 20 字节尾部按整块截断");
            }
            other => panic!("补齐样本应解码为 Reply: {other:?}"),
        }
    }

    #[test]
    fn pick_sample_keys_bounded_and_deterministic() {
        let keys: Vec<[u8; 20]> = (0..30u8).map(|i| [i; 20]).collect();
        let a = pick_sample_keys(&keys, SAMPLE_INFOHASHES_MAX_COUNT, 12345);
        let b = pick_sample_keys(&keys, SAMPLE_INFOHASHES_MAX_COUNT, 12345);
        assert_eq!(a, b, "同种子抽样应确定");
        assert_eq!(a.len(), SAMPLE_INFOHASHES_MAX_COUNT);
        assert!(a.iter().all(|k| keys.contains(k)), "样本必须来自全量键集");
        let all = pick_sample_keys(&keys[..3], SAMPLE_INFOHASHES_MAX_COUNT, 77);
        assert_eq!(all.len(), 3, "键数少于上限时全量返回");
        assert!(pick_sample_keys(&[], 20, 1).is_empty());
    }

    #[test]
    fn sample_refresh_due_rule() {
        assert!(
            !sample_refresh_due(Duration::from_secs(10), 21600, 20, 20),
            "新鲜且满额的缓存不刷新"
        );
        assert!(
            sample_refresh_due(Duration::from_secs(10), 21600, 19, 20),
            "缓存不满额需刷新"
        );
        assert!(
            sample_refresh_due(Duration::from_secs(21600), 21600, 20, 20),
            "过期缓存需刷新"
        );
        assert!(
            sample_refresh_due(Duration::from_secs(1), 0, 20, 20),
            "interval=0 每次刷新"
        );
    }

    #[tokio::test]
    async fn in_process_node_serves_sample_infohashes() {
        let (node, port) = DhtNode::start().await.unwrap();
        let addr: SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();
        let client = DhtClient::start().await.unwrap();
        let peer = PeerAddr {
            ip: std::net::IpAddr::V4(std::net::Ipv4Addr::new(9, 9, 9, 9)),
            port: 6881,
        };
        let mut stored: Vec<[u8; 20]> = Vec::new();
        for i in 0..30u8 {
            let ih = [i; 20];
            node.store_peer(ih, peer);
            stored.push(ih);
        }
        let first = client
            .sample_infohashes(addr, NodeId::random())
            .await
            .unwrap();
        assert_eq!(first.num, 30, "num 应汇报全部已知 infohash 数");
        assert_eq!(first.interval, SAMPLE_INFOHASHES_INTERVAL_SECS as i64);
        assert!(
            first.samples.len() <= SAMPLE_INFOHASHES_MAX_COUNT,
            "样本量受 BEP-51 上限约束"
        );
        assert!(first.samples.iter().all(|s| stored.contains(s)));
        let late = [201u8; 20];
        node.store_peer(late, peer);
        let second = client
            .sample_infohashes(addr, NodeId::random())
            .await
            .unwrap();
        assert_eq!(second.num, 31, "num 实时反映新增");
        assert!(
            second.samples.iter().all(|s| first.samples.contains(s)),
            "interval 窗口内缓存样本不重抽"
        );
        node.stop();
        let (n2, p2) = DhtNode::start().await.unwrap();
        let addr2: SocketAddr = format!("127.0.0.1:{p2}").parse().unwrap();
        let zero = client
            .sample_infohashes(addr2, NodeId::random())
            .await
            .unwrap();
        assert_eq!(zero.num, 0);
        assert!(zero.samples.is_empty());
        n2.stop();
    }
}
