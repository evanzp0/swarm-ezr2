use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use libtorrent::peer::{PeerCmd, PeerContext, PeerEvent, PeerFrame, PeerTask};
use libtorrent::peerwire::ExtensionCaps;
use libtorrent::torrent_info::TorrentMeta;
use libtorrent::tracker::{http_get, parse_tracker_response, PeerAddr};
use tokio::sync::mpsc;

use crate::bt::dht::DhtHandle;
use crate::engine::supervisor::BtTunables;

pub const METADATA_PIECE_LEN: usize = libtorrent::tracker::METADATA_PIECE_LEN;

#[derive(Clone, Debug)]
pub struct MetaSessionSpec {
    pub btih: [u8; 20],
    pub trackers: Vec<String>,
    pub seed_peers: Vec<PeerAddr>,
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
    discovered: Arc<std::sync::Mutex<Vec<PeerAddr>>>,
}

impl MetaSessionHandle {
    pub fn spawn(
        spec: MetaSessionSpec,
        dht: Option<DhtHandle>,
        lsd: Option<crate::bt::lsd::LsdHandle>,
        tx: mpsc::Sender<MetaEvent>,
    ) -> MetaSessionHandle {
        let abort = Arc::new(AtomicBool::new(false));
        let discovered = Arc::new(std::sync::Mutex::new(Vec::new()));
        let handle = MetaSessionHandle {
            abort: abort.clone(),
            discovered: discovered.clone(),
        };
        if let Some(lsd) = &lsd {
            lsd.announce(&libtorrent::info_hash::hex_lower(&spec.btih));
        }
        tokio::spawn(run_session(spec, dht, tx, abort, discovered));
        handle
    }

    pub fn abort(&self) {
        self.abort.store(true, Ordering::Relaxed);
    }

    pub fn discovered(&self) -> Vec<PeerAddr> {
        self.discovered.lock().unwrap().clone()
    }
}

async fn run_session(
    spec: MetaSessionSpec,
    dht: Option<DhtHandle>,
    tx: mpsc::Sender<MetaEvent>,
    abort: Arc<AtomicBool>,
    discovered_log: Arc<std::sync::Mutex<Vec<PeerAddr>>>,
) {
    let mut pool: Vec<PeerAddr> = Vec::new();
    pool.extend(spec.seed_peers.iter().copied());
    if let Some(dht) = &dht {
        let routers = dht.routers().to_vec();
        let found = dht.client().lookup_peers(&routers, spec.btih).await;
        pool.extend(found);
    }
    pool.extend(tracker_seed_peers(&spec).await);
    let total_hint = 1usize;
    let mut reported: Vec<PeerAddr> = Vec::new();
    let mut received: Vec<(u32, Vec<u8>)> = Vec::new();
    let mut total_size: Option<usize> = None;
    let mut conns: usize = 0;
    let _ = total_hint;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(120);
    while !abort.load(Ordering::Relaxed) && tokio::time::Instant::now() < deadline {
        while let Some(peer) = pool.pop() {
            if reported.contains(&peer) {
                continue;
            }
            reported.push(peer);
            if let Ok(mut log) = discovered_log.lock() {
                if !log.contains(&peer) {
                    log.push(peer);
                }
            }
            match fetch_metadata_from(
                peer,
                &spec,
                &tx,
                &abort,
                &mut received,
                &mut total_size,
                &mut conns,
            )
            .await
            {
                Ok(Some(meta)) => {
                    let _ = tx.send(MetaEvent::Ready(meta)).await;
                    return;
                }
                Ok(None) => {}
                Err(_) => {}
            }
        }
        if let Some(size) = total_size {
            let total = size.div_ceil(METADATA_PIECE_LEN).max(1);
            let _ = tx
                .send(MetaEvent::Progress {
                    conns,
                    pieces: received.len(),
                    total,
                })
                .await;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

async fn tracker_seed_peers(spec: &MetaSessionSpec) -> Vec<PeerAddr> {
    let mut out = Vec::new();
    let req = libtorrent::tracker::AnnounceRequest {
        info_hash: spec.btih,
        peer_id: libtorrent::peer_id::session_peer_id(),
        listen_port: spec.listen_port,
        uploaded: 0,
        downloaded: 0,
        left: 0,
        corrupt: 0,
        key: 0x1357_9bdf,
        event: libtorrent::tracker::AnnounceEvent::Started,
        num_want: spec.tun.tracker_numwant as i32,
    };
    for url in &spec.trackers {
        if !url.starts_with("http://") {
            continue;
        }
        let full = format!(
            "{url}{}",
            libtorrent::tracker::build_http_announce_url(url, &req)
        );
        if let Ok(body) = http_get(&full, Duration::from_secs(10)).await {
            let resp = parse_tracker_response(&body);
            out.extend(resp.peers);
        }
    }
    out
}

async fn fetch_metadata_from(
    peer: PeerAddr,
    spec: &MetaSessionSpec,
    tx: &mpsc::Sender<MetaEvent>,
    abort: &Arc<AtomicBool>,
    received: &mut Vec<(u32, Vec<u8>)>,
    total_size: &mut Option<usize>,
    conns: &mut usize,
) -> Result<Option<TorrentMeta>, String> {
    let addr = SocketAddr::new(peer.ip, peer.port);
    let ctx = PeerContext {
        infohash: spec.btih,
        peer_id: libtorrent::peer_id::session_peer_id(),
        caps: ExtensionCaps {
            ut_metadata: Some(1),
            ..Default::default()
        },
    };
    let timeout = Duration::from_secs(spec.tun.handshake_timeout_secs.max(5));
    let task = PeerTask::dial(addr, ctx, timeout).await?;
    let (cmd_tx, cmd_rx) = mpsc::channel::<PeerCmd>(64);
    let (frame_tx, mut frame_rx) = mpsc::channel::<PeerFrame>(64);
    let runner = tokio::spawn(async move {
        task.run(cmd_rx, frame_tx, timeout).await;
    });
    let result = async {
        let mut metadata_size: Option<usize> = None;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
        loop {
            if abort.load(Ordering::Relaxed) {
                return Err("会话中止".into());
            }
            if tokio::time::Instant::now() >= deadline {
                return Err("取元数据超时".into());
            }
            let frame = tokio::time::timeout(Duration::from_secs(2), frame_rx.recv()).await;
            let Some(frame) = frame.ok().flatten() else {
                continue;
            };
            match frame.evt {
                PeerEvent::Connected { caps, .. } => {
                    *conns += 1;
                    metadata_size = caps.metadata_size;
                    if total_size.is_none() {
                        *total_size = caps.metadata_size;
                    }
                    if let (Some(ext), Some(size)) = (caps.ut_metadata, caps.metadata_size) {
                        let total = size.div_ceil(METADATA_PIECE_LEN).max(1);
                        for piece in 0..total as u32 {
                            let _ = cmd_tx
                                .send(PeerCmd::SendMetadataRequest { ext_id: ext, piece })
                                .await;
                        }
                        let _ = tx
                            .send(MetaEvent::Progress {
                                conns: *conns,
                                pieces: received.len(),
                                total,
                            })
                            .await;
                    }
                }
                PeerEvent::Metadata {
                    piece,
                    total_size: size,
                    bytes,
                } => {
                    metadata_size = Some(size);
                    *total_size = Some(size);
                    if !received.iter().any(|(p, _)| *p == piece) {
                        received.push((piece, bytes));
                    }
                    let total = size.div_ceil(METADATA_PIECE_LEN).max(1);
                    let _ = tx
                        .send(MetaEvent::Progress {
                            conns: *conns,
                            pieces: received.len(),
                            total,
                        })
                        .await;
                    if received.len() >= total {
                        let mut info = Vec::new();
                        for idx in 0..total as u32 {
                            let Some((_, data)) = received.iter().find(|(p, _)| *p == idx) else {
                                return Err("元数据片缺失".into());
                            };
                            info.extend_from_slice(data);
                        }
                        info.truncate(size);
                        match TorrentMeta::from_info_bytes(&info) {
                            Ok(meta) if meta.infohash == spec.btih => {
                                let _ = cmd_tx.send(PeerCmd::Disconnect).await;
                                return Ok(Some(meta));
                            }
                            Ok(_) => return Err("元数据 infohash 不匹配".into()),
                            Err(e) => return Err(format!("{e}")),
                        }
                    }
                }
                PeerEvent::Disconnected { reason } => return Err(reason),
                _ => {}
            }
            let _ = metadata_size;
        }
    }
    .await;
    let _ = cmd_tx.send(PeerCmd::Disconnect).await;
    let _ = runner.await;
    result
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};

    use super::*;
    use crate::model::bt::PeerTransports;
    use crate::model::config as cfg;

    fn fixture(btih: [u8; 20], info_bytes: &[u8]) -> u16 {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let info = info_bytes.to_vec();
        std::thread::spawn(move || {
            let (mut sock, _) = listener.accept().unwrap();
            let mut hs = [0u8; libtorrent::peerwire::HANDSHAKE_LEN];
            sock.read_exact(&mut hs).unwrap();
            let reply = libtorrent::peerwire::encode_handshake(
                &btih,
                &libtorrent::peer_id::make_peer_id(),
                libtorrent::peerwire::ReservedBits::NONE.with_extension(),
            );
            sock.write_all(&reply).unwrap();
            let caps = ExtensionCaps {
                ut_metadata: Some(3),
                metadata_size: Some(info.len()),
                ..Default::default()
            };
            sock.write_all(&libtorrent::peerwire::encode_ext_handshake(&caps))
                .unwrap();
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            loop {
                let n = sock.read(&mut chunk).unwrap();
                if n == 0 {
                    return;
                }
                buf.extend_from_slice(&chunk[..n]);
                while buf.len() >= 4 {
                    let frame_len = u32::from_be_bytes(buf[..4].try_into().unwrap()) as usize;
                    if frame_len == 0 {
                        buf.drain(..4);
                        continue;
                    }
                    if buf.len() < 4 + frame_len {
                        break;
                    }
                    let id = buf[4];
                    let payload: Vec<u8> = buf[5..4 + frame_len].to_vec();
                    buf.drain(..4 + frame_len);
                    if id == 20 && payload.first() == Some(&3) {
                        if let Some(libtorrent::peerwire::UtMetadata::Request { piece }) =
                            libtorrent::peerwire::parse_ut_metadata(&payload[1..])
                        {
                            let start = piece as usize * METADATA_PIECE_LEN;
                            if start < info.len() {
                                let end = (start + METADATA_PIECE_LEN).min(info.len());
                                sock.write_all(&libtorrent::peerwire::encode_ut_metadata_data(
                                    3,
                                    piece,
                                    info.len(),
                                    &info[start..end],
                                ))
                                .unwrap();
                            }
                        }
                    }
                }
            }
        });
        port
    }

    #[tokio::test]
    async fn magnet_metadata_fetch_via_direct_peer() {
        let mut info = libtorrent::bencode::Entry::Dict(Vec::new());
        info.insert("name", libtorrent::bencode::Entry::str("meta.bin"));
        info.insert("piece length", libtorrent::bencode::Entry::int(2048));
        info.insert("length", libtorrent::bencode::Entry::int(64));
        info.insert("pieces", libtorrent::bencode::Entry::Str(vec![9u8; 20]));
        let info_bytes = libtorrent::bencode::encode(&info);
        let meta_probe = TorrentMeta::from_info_bytes(&info_bytes).unwrap();
        let btih = meta_probe.infohash;
        let port = fixture(btih, &info_bytes);
        let spec = MetaSessionSpec {
            btih,
            trackers: vec![],
            seed_peers: vec![PeerAddr {
                ip: std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
                port,
            }],
            listen_port: 0,
            tun: BtTunables {
                transports: PeerTransports::default(),
                tracker_numwant: cfg::DEFAULT_TRACKER_NUMWANT,
                handshake_timeout_secs: cfg::DEFAULT_HANDSHAKE_TIMEOUT_SECS,
                ..Default::default()
            },
        };
        let (tx, mut rx) = mpsc::channel::<MetaEvent>(16);
        let handle = MetaSessionHandle::spawn(spec, None, None, tx);
        let ready = tokio::time::timeout(Duration::from_secs(30), async {
            loop {
                match rx.recv().await {
                    Some(MetaEvent::Ready(meta)) => break meta,
                    Some(MetaEvent::Progress { .. }) => continue,
                    None => panic!("通道关闭"),
                }
            }
        })
        .await
        .expect("30 秒内应取得元数据");
        assert_eq!(ready.infohash, btih);
        assert_eq!(ready.name, "meta.bin");
        handle.abort();
    }
}
