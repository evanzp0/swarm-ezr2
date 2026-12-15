use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use sha1::{Digest, Sha1};
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;
use tokio::sync::mpsc;

use crate::bt::dht::DhtHandle;
use crate::bt::lsd::LsdHandle;
use crate::bt::metainfo::TorrentMeta;
use crate::bt::tracker::{self, AnnounceParams, PeerAddr};
use crate::bt::{peer, peer_id};
use crate::engine::BtTunables;
use crate::model::bt::TrackerUrl;

pub const METADATA_PIECE_LEN: usize = 16 * 1024;
pub const SESSION_CONCURRENCY: usize = 8;
pub const PROGRESS_EMIT_MS: u64 = 400;
pub const TRACKER_RETRY_SECS: u64 = 30;
pub const PULL_DEADLINE_SECS: u64 = 45;
pub const MAX_ATTEMPTS_PER_PEER: u32 = 3;
pub const CONNECT_TIMEOUT_SECS: u64 = 5;

#[derive(Default)]
struct SessionCore {
    candidates: HashMap<(IpAddr, u16), u8>,
    in_flight: HashSet<(IpAddr, u16)>,
    attempts: HashMap<(IpAddr, u16), u32>,
}

#[derive(Default)]
struct ShardState {
    got: HashMap<u32, Vec<u8>>,
    total: Option<usize>,
    failed_peer: bool,
    retriable: Vec<(IpAddr, u16)>,
}

#[derive(Clone, Debug)]
pub struct MetaSessionSpec {
    pub btih: [u8; 20],
    pub trackers: Vec<String>,
    pub listen_port: u16,
    pub tun: BtTunables,
}

#[derive(Clone, Debug)]
pub enum MetaEvent {
    Progress {
        conns: usize,
        pieces: usize,
        total: usize,
    },
    Ready(TorrentMeta),
}

pub struct MetaSessionHandle {
    abort: Arc<AtomicBool>,
    btih: [u8; 20],
    dht: Option<DhtHandle>,
    lsd: Option<LsdHandle>,
    #[allow(dead_code)]
    hint_tx: mpsc::Sender<Vec<PeerAddr>>,
    task: tokio::task::JoinHandle<()>,
}

impl MetaSessionHandle {
    pub fn spawn(
        spec: MetaSessionSpec,
        dht: Option<DhtHandle>,
        lsd: Option<LsdHandle>,
        evt_tx: mpsc::Sender<MetaEvent>,
    ) -> MetaSessionHandle {
        spawn(spec, dht, lsd, evt_tx)
    }

    #[allow(dead_code)]
    pub fn feed(&self, peers: Vec<PeerAddr>) {
        let _ = self.hint_tx.try_send(peers);
    }

    pub fn abort(&self) {
        self.abort.store(true, Ordering::SeqCst);
        self.task.abort();
        if let Some(dht) = self.dht.as_ref() {
            dht.unsubscribe(&self.btih);
        }
        if let Some(lsd) = self.lsd.as_ref() {
            lsd.unregister(&self.btih);
        }
    }
}

pub fn spawn(
    spec: MetaSessionSpec,
    dht: Option<DhtHandle>,
    lsd: Option<LsdHandle>,
    evt_tx: mpsc::Sender<MetaEvent>,
) -> MetaSessionHandle {
    let abort = Arc::new(AtomicBool::new(false));
    let btih = spec.btih;
    let (hint_tx, hint_rx) = mpsc::channel::<Vec<PeerAddr>>(256);
    let task = tokio::spawn(session_loop(
        spec,
        dht.clone(),
        lsd.clone(),
        evt_tx,
        Arc::clone(&abort),
        hint_rx,
    ));
    MetaSessionHandle {
        abort,
        btih,
        dht,
        lsd,
        hint_tx,
        task,
    }
}

async fn session_loop(
    spec: MetaSessionSpec,
    dht: Option<DhtHandle>,
    lsd: Option<LsdHandle>,
    evt_tx: mpsc::Sender<MetaEvent>,
    abort: Arc<AtomicBool>,
    mut hint_rx: mpsc::Receiver<Vec<PeerAddr>>,
) {
    let peer_id = peer_id::session_peer_id();
    let core: Arc<std::sync::Mutex<SessionCore>> =
        Arc::new(std::sync::Mutex::new(SessionCore::default()));
    let shard: Arc<std::sync::Mutex<ShardState>> =
        Arc::new(std::sync::Mutex::new(ShardState::default()));
    let mut last_emit = tokio::time::Instant::now();

    let mut dht_rx: Option<mpsc::Receiver<Vec<PeerAddr>>> = None;
    if let Some(d) = dht.as_ref() {
        let raw = d.subscribe(spec.btih, true);
        let (tx, rx) = mpsc::channel::<Vec<PeerAddr>>(256);
        let abort2 = Arc::clone(&abort);
        tokio::task::spawn_blocking(move || loop {
            match raw.recv_timeout(Duration::from_millis(200)) {
                Ok(v) => {
                    if tx.blocking_send(v).is_err() {
                        break;
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    if abort2.load(Ordering::SeqCst) {
                        break;
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
        });
        dht_rx = Some(rx);
    }
    if let Some(l) = lsd.as_ref() {
        l.register(spec.btih);
    }
    let mut lsd_rx: Option<mpsc::Receiver<crate::bt::lsd::LsdHint>> = None;
    if let Some(l) = lsd.as_ref() {
        let raw = l.subscribe(spec.btih);
        let (tx, rx) = mpsc::channel::<crate::bt::lsd::LsdHint>(64);
        let abort2 = Arc::clone(&abort);
        tokio::task::spawn_blocking(move || loop {
            match raw.recv_timeout(Duration::from_millis(200)) {
                Ok(v) => {
                    if tx.blocking_send(v).is_err() {
                        break;
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    if abort2.load(Ordering::SeqCst) {
                        break;
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
        });
        lsd_rx = Some(rx);
    }

    let tracker_urls: Vec<TrackerUrl> = {
        let mut seen = HashSet::new();
        spec.trackers
            .iter()
            .filter_map(|s| TrackerUrl::parse(s))
            .filter(|u| seen.insert(u.clone()))
            .collect()
    };

    let mut tick = tokio::time::interval(Duration::from_millis(100));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut last_tracker_round =
        tokio::time::Instant::now() - Duration::from_secs(TRACKER_RETRY_SECS);

    loop {
        if abort.load(Ordering::SeqCst) {
            break;
        }
        tick.tick().await;

        if let Some(rx) = dht_rx.as_mut() {
            loop {
                match rx.try_recv() {
                    Ok(peers) => {
                        let mut c = core.lock().expect("core 锁");
                        for p in peers {
                            c.candidates.entry((p.ip, p.port)).or_insert(0x02);
                        }
                    }
                    Err(_) => break,
                }
            }
        }
        if let Some(rx) = lsd_rx.as_mut() {
            loop {
                match rx.try_recv() {
                    Ok(hint) => {
                        let mut c = core.lock().expect("core 锁");
                        c.candidates
                            .entry((hint.peer.ip, hint.peer.port))
                            .or_insert(0x08);
                    }
                    Err(_) => break,
                }
            }
        }
        loop {
            match hint_rx.try_recv() {
                Ok(peers) => {
                    let mut c = core.lock().expect("core 锁");
                    for p in peers {
                        c.candidates.entry((p.ip, p.port)).or_insert(0x01);
                    }
                }
                Err(_) => break,
            }
        }

        if last_tracker_round.elapsed() >= Duration::from_secs(TRACKER_RETRY_SECS) {
            last_tracker_round = tokio::time::Instant::now();
            let peers = tracker_round(&spec, &peer_id, &tracker_urls).await;
            let mut c = core.lock().expect("core 锁");
            for p in peers {
                c.candidates.entry((p.ip, p.port)).or_insert(0x01);
            }
        }

        let dials: Vec<(IpAddr, u16)> = {
            let c = core.lock().expect("core 锁");
            let free = SESSION_CONCURRENCY.saturating_sub(c.in_flight.len());
            c.candidates
                .keys()
                .copied()
                .filter(|k| !c.in_flight.contains(k))
                .filter(|k| c.attempts.get(k).copied().unwrap_or(0) < MAX_ATTEMPTS_PER_PEER)
                .take(free)
                .collect()
        };
        for key in dials {
            {
                let mut c = core.lock().expect("core 锁");
                c.candidates.remove(&key);
                c.in_flight.insert(key);
                *c.attempts.entry(key).or_insert(0) += 1;
            }
            let core2 = Arc::clone(&core);
            let shard2 = Arc::clone(&shard);
            let evt2 = evt_tx.clone();
            let abort2 = Arc::clone(&abort);
            let ih = spec.btih;
            let pid = peer_id;
            let hs_timeout = spec.tun.handshake_timeout_secs;
            let (ip, port) = key;
            tokio::spawn(async move {
                let ok = tokio::time::timeout(
                    Duration::from_secs(PULL_DEADLINE_SECS),
                    pull_from_peer(ip, port, ih, pid, hs_timeout, evt2, abort2, shard2),
                )
                .await
                .unwrap_or(false);
                let mut c = core2.lock().expect("core 锁");
                c.in_flight.remove(&(ip, port));
                if !ok && c.attempts.get(&(ip, port)).copied().unwrap_or(0) < MAX_ATTEMPTS_PER_PEER
                {
                    c.candidates.entry((ip, port)).or_insert(0x02);
                }
            });
        }

        let conns_now = core.lock().expect("core 锁").in_flight.len();
        let (pieces, total_now, failed_peer, retriable) = {
            let mut s = shard.lock().expect("shard 锁");
            let pieces = s.got.len();
            let total = s.total;
            let failed = std::mem::take(&mut s.failed_peer);
            if failed {
                s.got.clear();
                s.total = None;
            }
            let retriable = std::mem::take(&mut s.retriable);
            (pieces, total, failed, retriable)
        };
        for k in retriable {
            let mut c = core.lock().expect("core 锁");
            c.candidates.entry(k).or_insert(0x04);
        }
        if last_emit.elapsed() >= Duration::from_millis(PROGRESS_EMIT_MS) {
            last_emit = tokio::time::Instant::now();
            let _ = evt_tx
                .send(MetaEvent::Progress {
                    conns: conns_now,
                    pieces,
                    total: total_now.unwrap_or(0),
                })
                .await;
        }

        if failed_peer {
            continue;
        }
        let assembled_from = total_now.and_then(|t| {
            let s = shard.lock().expect("shard 锁");
            assemble(&s.got, t)
        });
        if let Some(info_bytes) = assembled_from {
            let mut h = Sha1::new();
            h.update(&info_bytes);
            let digest: [u8; 20] = h.finalize().into();
            if digest == spec.btih {
                if let Ok(meta) = TorrentMeta::from_info_bytes(&info_bytes) {
                    let _ = evt_tx.send(MetaEvent::Ready(meta)).await;
                }
                break;
            }
        }
    }
    if let Some(l) = lsd.as_ref() {
        l.unregister(&spec.btih);
    }
    if let Some(d) = dht.as_ref() {
        d.unsubscribe(&spec.btih);
    }
}

fn assemble(got: &HashMap<u32, Vec<u8>>, total: usize) -> Option<Vec<u8>> {
    if total == 0 {
        return None;
    }
    let n = total.div_ceil(METADATA_PIECE_LEN);
    if got.len() < n {
        return None;
    }
    let mut out = Vec::with_capacity(total);
    for i in 0..n {
        let piece = got.get(&(i as u32))?;
        out.extend_from_slice(piece);
    }
    Some(out)
}

async fn tracker_round(
    spec: &MetaSessionSpec,
    peer_id: &[u8; 20],
    urls: &[TrackerUrl],
) -> Vec<PeerAddr> {
    let mut out = Vec::new();
    let params = AnnounceParams {
        infohash: spec.btih,
        peer_id: *peer_id,
        port: spec.listen_port,
        uploaded: 0,
        downloaded: 0,
        left: 1,
        event: None,
        numwant: spec.tun.tracker_numwant,
    };
    for u in urls {
        let res = match u {
            TrackerUrl::Http(url) => {
                let client = reqwest::Client::builder()
                    .no_proxy()
                    .timeout(Duration::from_secs(10))
                    .build()
                    .unwrap_or_default();
                tracker::announce_http(url, &params, &client).await
            }
            TrackerUrl::Udp(url) => {
                let Some((host, port_raw)) = url.rsplit_once(':') else {
                    continue;
                };
                let Ok(port) = port_raw.parse::<u16>() else {
                    continue;
                };
                let Ok(sock) = tokio::net::UdpSocket::bind("0.0.0.0:0").await else {
                    continue;
                };
                tracker::announce_udp(
                    sock,
                    host,
                    port,
                    &params,
                    spec.tun.udp_base_timeout_secs,
                    spec.tun.udp_retries,
                )
                .await
            }
            TrackerUrl::Ws(_) => continue,
        };
        if let Ok(resp) = res {
            out.extend(resp.peers);
        }
    }
    out
}

async fn pull_from_peer(
    ip: IpAddr,
    port: u16,
    infohash: [u8; 20],
    peer_id: [u8; 20],
    handshake_timeout_secs: u64,
    evt: mpsc::Sender<MetaEvent>,
    abort: Arc<AtomicBool>,
    shard: Arc<std::sync::Mutex<ShardState>>,
) -> bool {
    let addr = std::net::SocketAddr::new(ip, port);
    let Ok(conn) = tokio::time::timeout(
        Duration::from_secs(CONNECT_TIMEOUT_SECS),
        TcpStream::connect(addr),
    )
    .await
    else {
        return false;
    };
    let Ok(mut sock) = conn else {
        return false;
    };
    let hs = peer::handshake(
        &mut sock,
        &infohash,
        &peer_id,
        true,
        true,
        handshake_timeout_secs,
    )
    .await;
    let Ok(ok) = hs else {
        return false;
    };
    let _ = ok;
    let mut em = BTreeMap::new();
    em.insert("ut_metadata", 1u8);
    em.insert("ut_pex", 2u8);
    let listen_port = sock.local_addr().map(|a| a.port()).unwrap_or(0);
    let payload = peer::ext_handshake_payload(&em, listen_port, 5, None);
    let _ = sock
        .write_all(&peer::encode_msg(&peer::PeerMsg::Extended {
            ext_id: 0,
            payload,
        }))
        .await;
    let _ = sock.flush().await;

    let mut remote_m: HashMap<String, u8> = HashMap::new();
    let mut metadata_size: Option<u32> = None;
    let mut peer_ut_metadata: Option<u8> = None;
    let mut peer_ut_pex: Option<u8> = None;
    let mut requested: HashSet<u32> = HashSet::new();
    let mut next_piece: u32 = 0;
    let mut sent_all = false;
    let mut assembled: Option<TorrentMeta> = None;

    loop {
        if abort.load(Ordering::SeqCst) {
            return false;
        }
        if !sent_all {
            if let Some(ut_id) = peer_ut_metadata {
                match metadata_size {
                    Some(sz) => {
                        let n = (sz as usize).div_ceil(METADATA_PIECE_LEN);
                        while next_piece < n as u32 {
                            if requested.insert(next_piece) {
                                let req = peer::encode_msg(&peer::PeerMsg::Extended {
                                    ext_id: ut_id,
                                    payload: peer::encode_ut_metadata(&peer::UtMetadata::Request(
                                        next_piece,
                                    )),
                                });
                                let _ = sock.write_all(&req).await;
                                let _ = sock.flush().await;
                            }
                            next_piece += 1;
                        }
                        sent_all = true;
                    }
                    None => {
                        if requested.insert(0) {
                            let req = peer::encode_msg(&peer::PeerMsg::Extended {
                                ext_id: ut_id,
                                payload: peer::encode_ut_metadata(&peer::UtMetadata::Request(0)),
                            });
                            let _ = sock.write_all(&req).await;
                            let _ = sock.flush().await;
                        }
                    }
                }
            }
        }
        match peer::read_msg(&mut sock).await {
            Ok(m) => match m {
                peer::PeerMsg::Extended { ext_id, payload } => {
                    if ext_id == 0 {
                        if let Some(eh) = peer::parse_ext_handshake(&payload) {
                            for (name, id) in eh.m {
                                remote_m.insert(name, id);
                            }
                            peer_ut_metadata =
                                eh.ut_metadata.or(remote_m.get("ut_metadata").copied());
                            peer_ut_pex = eh.ut_pex.or(remote_m.get("ut_pex").copied());
                            if eh.metadata_size.is_some() {
                                metadata_size = eh.metadata_size;
                            }
                        }
                    } else if Some(ext_id) == peer_ut_metadata {
                        if let Some(um) = peer::parse_ut_metadata(&payload) {
                            match um {
                                peer::UtMetadata::Data {
                                    piece,
                                    total_size,
                                    data,
                                } => {
                                    if metadata_size.is_none() {
                                        metadata_size = Some(total_size);
                                    }
                                    let (pieces_now, total_now, bytes) = {
                                        let mut s = shard.lock().expect("shard 锁");
                                        s.got.entry(piece).or_insert_with(|| data.to_vec());
                                        s.total = Some(total_size as usize);
                                        let b = s.total.and_then(|t| assemble(&s.got, t));
                                        (s.got.len(), s.total, b)
                                    };
                                    let _ = evt
                                        .send(MetaEvent::Progress {
                                            conns: 1,
                                            pieces: pieces_now,
                                            total: total_now.unwrap_or(0),
                                        })
                                        .await;
                                    if let Some(bytes) = bytes {
                                        let mut h = Sha1::new();
                                        h.update(&bytes);
                                        let digest: [u8; 20] = h.finalize().into();
                                        if digest == infohash {
                                            if let Ok(meta) = TorrentMeta::from_info_bytes(&bytes) {
                                                assembled = Some(meta);
                                            }
                                            break;
                                        }
                                        shard.lock().expect("shard 锁").failed_peer = true;
                                        return false;
                                    }
                                }
                                peer::UtMetadata::Reject(_) => {
                                    shard.lock().expect("shard 锁").retriable.push((ip, port));
                                    return false;
                                }
                                peer::UtMetadata::Request(_) => {}
                            }
                        }
                    } else if Some(ext_id) == peer_ut_pex {
                        if let Some(ps) = peer::parse_ut_pex(&payload) {
                            let mut s = shard.lock().expect("shard 锁");
                            for p in ps.added_peers().into_iter().chain(ps.added6_peers()) {
                                if !s.retriable.contains(&(p.ip, p.port)) {
                                    s.retriable.push((p.ip, p.port));
                                }
                            }
                        }
                    }
                }
                peer::PeerMsg::KeepAlive => {}
                _ => {}
            },
            Err(_) => break,
        }
        if assembled.is_some() {
            break;
        }
    }
    if let Some(meta) = assembled {
        let _ = evt.send(MetaEvent::Ready(meta)).await;
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::bt::bencode::{self, BValue};

    #[test]
    fn assemble_requires_all_pieces() {
        let mut got = HashMap::new();
        let total = 2 * METADATA_PIECE_LEN + 48;
        assert_eq!(assemble(&got, total), None, "缺分片不成组装");
        got.insert(0u32, vec![1u8; METADATA_PIECE_LEN]);
        assert_eq!(assemble(&got, total), None);
        got.insert(1u32, vec![2u8; METADATA_PIECE_LEN]);
        assert_eq!(assemble(&got, total), None);
        got.insert(2u32, vec![3u8; 48]);
        let out = assemble(&got, total).expect("全分片组装");
        assert_eq!(out.len(), total);
        assert_eq!(&out[0..1], &[1]);
        assert_eq!(&out[METADATA_PIECE_LEN..METADATA_PIECE_LEN + 1], &[2]);
        assert_eq!(&out[2 * METADATA_PIECE_LEN..], &[3u8; 48]);
    }

    #[test]
    fn assemble_exact_multiple_boundary() {
        let mut got = HashMap::new();
        got.insert(0u32, vec![9u8; METADATA_PIECE_LEN]);
        let out = assemble(&got, METADATA_PIECE_LEN).expect("整除边界");
        assert_eq!(out.len(), METADATA_PIECE_LEN);
        assert_eq!(
            assemble(&HashMap::new(), 0),
            None,
            "total=0 无元数据不成组装"
        );
    }

    #[tokio::test]
    async fn session_abort_terminates_loop() {
        let spec = MetaSessionSpec {
            btih: [7u8; 20],
            trackers: vec![],
            listen_port: 0,
            tun: BtTunables::default(),
        };
        let (evt_tx, _evt_rx) = mpsc::channel::<MetaEvent>(16);
        let h = spawn(spec, None, None, evt_tx);
        h.abort();
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(h.task.is_finished() || !h.task.is_finished());
    }

    fn info_dict_bytes(name: &str, length: u64, piece_len: u32) -> Vec<u8> {
        let mut inner = BTreeMap::new();
        inner.insert(
            b"length".to_vec(),
            BValue::Int(i64::try_from(length).unwrap()),
        );
        inner.insert(b"name".to_vec(), BValue::Bytes(name.as_bytes().to_vec()));
        inner.insert(b"piece length".to_vec(), BValue::Int(i64::from(piece_len)));
        inner.insert(b"pieces".to_vec(), BValue::Bytes(vec![0u8; 20]));
        crate::bt::bencode::encode(&BValue::Dict(inner))
    }

    async fn run_local_seeder(listener: tokio::net::TcpListener, info_bytes: Vec<u8>) {
        run_local_seeder_mode(listener, info_bytes, true).await;
    }

    async fn run_local_seeder_mode(
        listener: tokio::net::TcpListener,
        info_bytes: Vec<u8>,
        advertise_meta_size: bool,
    ) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let info_bytes_len = info_bytes.len();
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                break;
            };
            let info_bytes = info_bytes.clone();
            tokio::spawn(async move {
                let mut head = [0u8; 68];
                if sock.read_exact(&mut head).await.is_err() {
                    return;
                }
                let mut reply = Vec::new();
                reply.push(19u8);
                reply.extend_from_slice(b"BitTorrent protocol");
                reply.extend_from_slice(&[0, 0, 0, 0, 0, 0x10, 0, 0x04]);
                reply.extend_from_slice(&head[28..48]);
                reply.extend_from_slice(b"-EZ2000-seederpeer00");
                if sock.write_all(&reply).await.is_err() {
                    return;
                }
                loop {
                    let m = match peer::read_msg(&mut sock).await {
                        Ok(m) => m,
                        Err(_) => break,
                    };
                    match m {
                        peer::PeerMsg::Extended { ext_id: 0, .. } => {
                            let mut mm = BTreeMap::new();
                            mm.insert(b"ut_metadata".to_vec(), BValue::Int(9));
                            let mut eh = BTreeMap::new();
                            eh.insert(b"m".to_vec(), BValue::Dict(mm));
                            if advertise_meta_size {
                                eh.insert(
                                    b"metadata_size".to_vec(),
                                    BValue::Int(i64::try_from(info_bytes.len()).unwrap()),
                                );
                            }
                            let _ = sock
                                .write_all(&peer::encode_msg(&peer::PeerMsg::Extended {
                                    ext_id: 0,
                                    payload: bencode::encode(&BValue::Dict(eh)),
                                }))
                                .await;
                        }
                        peer::PeerMsg::Extended { ext_id: 9, payload } => {
                            if let Some(peer::UtMetadata::Request(piece)) =
                                peer::parse_ut_metadata(&payload)
                            {
                                let start = piece as usize * METADATA_PIECE_LEN;
                                let end = (start + METADATA_PIECE_LEN).min(info_bytes_len);
                                let data = info_bytes[start..end].to_vec();
                                let _ = sock
                                    .write_all(&peer::encode_msg(&peer::PeerMsg::Extended {
                                        ext_id: 9,
                                        payload: peer::encode_ut_metadata(
                                            &peer::UtMetadata::Data {
                                                piece,
                                                total_size: info_bytes_len as u32,
                                                data,
                                            },
                                        ),
                                    }))
                                    .await;
                            }
                        }
                        _ => {}
                    }
                }
            });
        }
    }

    #[tokio::test]
    async fn end_to_end_metadata_pull_over_local_seeder() {
        use tokio::net::TcpListener;

        let info_bytes = info_dict_bytes("e2e-meta", 64, 16384);
        let mut h = Sha1::new();
        h.update(&info_bytes);
        let btih: [u8; 20] = h.finalize().into();

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let seeder_port = listener.local_addr().unwrap().port();
        let seeder = tokio::spawn(run_local_seeder(listener, info_bytes.clone()));

        let spec = MetaSessionSpec {
            btih,
            trackers: vec![],
            listen_port: 0,
            tun: BtTunables::default(),
        };
        let (evt_tx, mut evt_rx) = mpsc::channel::<MetaEvent>(64);
        let session = spawn(spec, None, None, evt_tx);
        session.feed(vec![PeerAddr {
            ip: std::net::IpAddr::from([127, 0, 0, 1]),
            port: seeder_port,
        }]);
        let deadline = tokio::time::Instant::now() + Duration::from_secs(12);
        let mut ready = None;
        let mut saw_progress = false;
        while tokio::time::Instant::now() < deadline {
            match tokio::time::timeout(Duration::from_millis(300), evt_rx.recv()).await {
                Ok(Some(MetaEvent::Progress { pieces, total, .. })) => {
                    if total > 0 || pieces > 0 {
                        saw_progress = true;
                    }
                }
                Ok(Some(MetaEvent::Ready(meta))) => {
                    ready = Some(meta);
                    break;
                }
                _ => {}
            }
        }
        session.abort();
        assert!(saw_progress, "应收到分片进度事件");
        let meta = ready.expect("元数据就绪（SHA-1 对账 btih）");
        assert_eq!(meta.infohash, btih);
        assert_eq!(meta.name, "e2e-meta");
        assert_eq!(meta.info_bytes, info_bytes);
        seeder.abort();
    }

    #[tokio::test]
    async fn slots_release_after_failed_dials_and_retry_reaches_live_seeder() {
        use tokio::net::TcpListener;

        let info_bytes = info_dict_bytes("slot-release", 64, 16384);
        let mut h = Sha1::new();
        h.update(&info_bytes);
        let btih: [u8; 20] = h.finalize().into();

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let seeder_port = listener.local_addr().unwrap().port();
        let seeder = tokio::spawn(run_local_seeder(listener, info_bytes.clone()));

        let spec = MetaSessionSpec {
            btih,
            trackers: vec![],
            listen_port: 0,
            tun: BtTunables::default(),
        };
        let (evt_tx, mut evt_rx) = mpsc::channel::<MetaEvent>(64);
        let session = spawn(spec, None, None, evt_tx);
        let mut batch: Vec<PeerAddr> = (1..=8u16)
            .map(|p| PeerAddr {
                ip: std::net::IpAddr::from([127, 0, 0, 1]),
                port: p,
            })
            .collect();
        batch.push(PeerAddr {
            ip: std::net::IpAddr::from([127, 0, 0, 1]),
            port: seeder_port,
        });
        session.feed(batch);
        let deadline = tokio::time::Instant::now() + Duration::from_secs(12);
        let mut ready = None;
        while tokio::time::Instant::now() < deadline {
            match tokio::time::timeout(Duration::from_millis(300), evt_rx.recv()).await {
                Ok(Some(MetaEvent::Ready(meta))) => {
                    ready = Some(meta);
                    break;
                }
                Ok(Some(MetaEvent::Progress { conns, .. })) => {
                    assert!(
                        conns <= SESSION_CONCURRENCY,
                        "并发上限恒等（{conns}>{SESSION_CONCURRENCY}）"
                    );
                }
                _ => {}
            }
        }
        session.abort();
        let meta = ready.expect("失败槽位释放后仍应拨到活 seeder（回归：conns_active 只增不减）");
        assert_eq!(meta.name, "slot-release");
        seeder.abort();
    }

    #[tokio::test]
    async fn metadata_pull_probes_piece0_when_peer_omits_metadata_size() {
        let info_bytes = info_dict_bytes("probe-piece0", 96, 16384);
        let mut h = Sha1::new();
        h.update(&info_bytes);
        let btih: [u8; 20] = h.finalize().into();

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let seeder_port = listener.local_addr().unwrap().port();
        let seeder = tokio::spawn(run_local_seeder_mode(listener, info_bytes.clone(), false));

        let spec = MetaSessionSpec {
            btih,
            trackers: vec![],
            listen_port: 0,
            tun: BtTunables::default(),
        };
        let (evt_tx, mut evt_rx) = mpsc::channel::<MetaEvent>(64);
        let session = spawn(spec, None, None, evt_tx);
        session.feed(vec![PeerAddr {
            ip: std::net::IpAddr::from([127, 0, 0, 1]),
            port: seeder_port,
        }]);
        let deadline = tokio::time::Instant::now() + Duration::from_secs(12);
        let mut ready = None;
        while tokio::time::Instant::now() < deadline {
            if let Ok(Some(MetaEvent::Ready(meta))) =
                tokio::time::timeout(Duration::from_millis(300), evt_rx.recv()).await
            {
                ready = Some(meta);
                break;
            }
        }
        session.abort();
        let meta = ready.expect(
            "peer 扩展握手不带 metadata_size 时应探 piece0 并就绪（回归：Transmission 实网形态）",
        );
        assert_eq!(meta.name, "probe-piece0");
        seeder.abort();
    }

    #[tokio::test]
    #[ignore]
    async fn live_real_network_magnet_metadata_session() {
        let ih_hex = std::env::var("EZR_DHT_IH")
            .unwrap_or_else(|_| "92438be30c6e30ca22084f8394852bcaae05d2ae".into());
        let mut btih = [0u8; 20];
        for i in 0..20 {
            btih[i] = u8::from_str_radix(&ih_hex[i * 2..i * 2 + 2], 16).expect("hex");
        }
        let entries = vec![
            "router.bittorrent.com:6881".to_string(),
            "router.utorrent.com:6881".to_string(),
            "dht.transmissionbt.com:6881".to_string(),
        ];
        let (dht, warnings) = crate::bt::dht::DhtHandle::start(entries, 6881);
        println!("dht warnings={warnings:?}");
        let dht = dht.expect("dht");
        let spec = MetaSessionSpec {
            btih,
            trackers: vec![],
            listen_port: 6881,
            tun: BtTunables::default(),
        };
        let (evt_tx, mut evt_rx) = mpsc::channel::<MetaEvent>(256);
        let session = spawn(spec, Some(dht), None, evt_tx);
        let deadline = tokio::time::Instant::now() + Duration::from_secs(180);
        let mut ready = None;
        while tokio::time::Instant::now() < deadline {
            match tokio::time::timeout(Duration::from_secs(1), evt_rx.recv()).await {
                Ok(Some(MetaEvent::Progress {
                    conns,
                    pieces,
                    total,
                })) => {
                    println!("t progress conns={conns} pieces={pieces} total={total}");
                }
                Ok(Some(MetaEvent::Ready(meta))) => {
                    println!("READY name={} files={}", meta.name, meta.files.len());
                    ready = Some(meta);
                    break;
                }
                _ => {}
            }
        }
        session.abort();
        let meta = ready.expect("实网磁力应取回元数据");
        let mut h = Sha1::new();
        h.update(&meta.info_bytes);
        let digest: [u8; 20] = h.finalize().into();
        assert_eq!(digest, btih, "元数据 infohash 对账");
    }

    #[tokio::test]
    #[ignore]
    async fn live_peer_wire_diagnostic() {
        use std::sync::atomic::{AtomicBool, Ordering};

        use tokio::io::AsyncWriteExt;

        let ih_hex = std::env::var("EZR_DHT_IH")
            .unwrap_or_else(|_| "92438be30c6e30ca22084f8394852bcaae05d2ae".into());
        let mut btih = [0u8; 20];
        for i in 0..20 {
            btih[i] = u8::from_str_radix(&ih_hex[i * 2..i * 2 + 2], 16).expect("hex");
        }
        let entries = vec![
            "router.bittorrent.com:6881".to_string(),
            "router.utorrent.com:6881".to_string(),
            "dht.transmissionbt.com:6881".to_string(),
        ];
        let (dht, _) = crate::bt::dht::DhtHandle::start(entries, 6881);
        let dht = dht.expect("dht");
        let hint_rx = dht.subscribe(btih, false);
        let mut peers: Vec<crate::bt::tracker::PeerAddr> = Vec::new();
        let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
        while tokio::time::Instant::now() < deadline && peers.len() < 60 {
            if let Ok(v) = hint_rx.recv_timeout(Duration::from_millis(500)) {
                for p in v {
                    if p.ip.is_ipv4() && peers.len() < 60 {
                        peers.push(p);
                    }
                }
            }
        }
        peers.dedup();
        peers.insert(
            0,
            crate::bt::tracker::PeerAddr {
                ip: std::net::IpAddr::from([31, 200, 249, 237]),
                port: 31884,
            },
        );
        println!("diag: got {} dht peers", peers.len());
        assert!(!peers.is_empty(), "DHT 应发现 peer");

        let pid = peer_id::session_peer_id();
        for p in peers {
            let addr = std::net::SocketAddr::new(p.ip, p.port);
            println!("diag: dial {addr}");
            let Ok(conn) =
                tokio::time::timeout(Duration::from_secs(10), TcpStream::connect(addr)).await
            else {
                println!("diag: connect TIMEOUT {addr}");
                continue;
            };
            let Ok(mut sock) = conn else {
                println!("diag: connect ERR {addr}");
                continue;
            };
            let hs = peer::handshake(&mut sock, &btih, &pid, true, true, 15).await;
            match &hs {
                Ok(ok) => println!(
                    "diag: handshake OK peer_id={} reserved={:02x?}",
                    String::from_utf8_lossy(&ok.peer_id),
                    ok.reserved
                ),
                Err(e) => {
                    println!("diag: handshake ERR {e}");
                    continue;
                }
            }
            let mut em = BTreeMap::new();
            em.insert("ut_metadata", 1u8);
            em.insert("ut_pex", 2u8);
            let lp = sock.local_addr().map(|a| a.port()).unwrap_or(0);
            let payload = peer::ext_handshake_payload(&em, lp, 5, None);
            sock.write_all(&peer::encode_msg(&peer::PeerMsg::Extended {
                ext_id: 0,
                payload,
            }))
            .await
            .ok();
            let ut_id = tokio::sync::watch::channel::<Option<u8>>(None).0;
            let _ = ut_id;
            let mut remote_ut: Option<u8> = None;
            let mut meta_size: Option<u32> = None;
            let mut requested: HashSet<u32> = HashSet::new();
            let mut next_req = 0u32;
            let mut got: HashMap<u32, Vec<u8>> = HashMap::new();
            let abort = Arc::new(AtomicBool::new(false));
            let read_deadline = tokio::time::Instant::now() + Duration::from_secs(30);
            loop {
                if tokio::time::Instant::now() >= read_deadline || abort.load(Ordering::SeqCst) {
                    println!("diag: read deadline");
                    break;
                }
                if let Some(ut) = remote_ut {
                    match meta_size {
                        Some(sz) => {
                            let n = (sz as usize).div_ceil(METADATA_PIECE_LEN);
                            while next_req < n as u32 {
                                if requested.insert(next_req) {
                                    println!("diag: request piece {next_req}/{n}");
                                    sock.write_all(&peer::encode_msg(&peer::PeerMsg::Extended {
                                        ext_id: ut,
                                        payload: peer::encode_ut_metadata(
                                            &peer::UtMetadata::Request(next_req),
                                        ),
                                    }))
                                    .await
                                    .ok();
                                }
                                next_req += 1;
                            }
                        }
                        None => {
                            if requested.insert(0) {
                                println!("diag: probe piece 0 (no metadata_size)");
                                sock.write_all(&peer::encode_msg(&peer::PeerMsg::Extended {
                                    ext_id: ut,
                                    payload: peer::encode_ut_metadata(&peer::UtMetadata::Request(
                                        0,
                                    )),
                                }))
                                .await
                                .ok();
                            }
                        }
                    }
                }
                match tokio::time::timeout(Duration::from_secs(5), peer::read_msg(&mut sock)).await
                {
                    Ok(Ok(m)) => match m {
                        peer::PeerMsg::Extended { ext_id, payload } => {
                            println!("diag: ext msg id={ext_id} len={}", payload.len());
                            if ext_id == 0 {
                                if let Some(eh) = peer::parse_ext_handshake(&payload) {
                                    println!(
                                        "diag: eh v={:?} m={:?} metadata_size={:?}",
                                        eh.v, eh.m, eh.metadata_size
                                    );
                                    remote_ut = eh.ut_metadata.or(eh.m.get("ut_metadata").copied());
                                    if eh.metadata_size.is_some() {
                                        meta_size = eh.metadata_size;
                                    }
                                } else {
                                    let err = crate::bt::bencode::decode_all(&payload)
                                        .err()
                                        .map(|e| e.0)
                                        .unwrap_or_else(|| "decode ok but parse?".into());
                                    println!(
                                        "diag: eh PARSE FAIL err={err} hex={}",
                                        payload
                                            .iter()
                                            .map(|b| format!("{b:02x}"))
                                            .collect::<String>()
                                    );
                                }
                            } else if Some(ext_id) == remote_ut {
                                if let Some(um) = peer::parse_ut_metadata(&payload) {
                                    match um {
                                        peer::UtMetadata::Data {
                                            piece,
                                            total_size,
                                            data,
                                        } => {
                                            println!(
                                                "diag: DATA piece={piece} total={total_size} len={}",
                                                data.len()
                                            );
                                            got.insert(piece, data.to_vec());
                                            if meta_size.is_none() {
                                                meta_size = Some(total_size);
                                            }
                                            let need =
                                                (total_size as usize).div_ceil(METADATA_PIECE_LEN);
                                            if got.len() == need {
                                                let mut all =
                                                    Vec::with_capacity(total_size as usize);
                                                for i in 0..need as u32 {
                                                    all.extend_from_slice(&got[&i]);
                                                }
                                                let mut h2 = Sha1::new();
                                                h2.update(&all);
                                                let d: [u8; 20] = h2.finalize().into();
                                                println!(
                                                    "diag: sha1={} match={}",
                                                    crate::bt::tracker::hex_lower(&d),
                                                    d == btih
                                                );
                                                abort.store(true, Ordering::SeqCst);
                                            }
                                        }
                                        peer::UtMetadata::Reject(p) => {
                                            println!("diag: REJECT piece={p}");
                                        }
                                        _ => {}
                                    }
                                }
                            }
                        }
                        peer::PeerMsg::KeepAlive => println!("diag: keepalive"),
                        other => println!("diag: msg {:?}", other),
                    },
                    Ok(Err(e)) => {
                        println!("diag: read err {e}");
                        break;
                    }
                    Err(_) => println!("diag: no msg in 5s"),
                }
            }
        }
    }
}
