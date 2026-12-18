use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;
use tokio::sync::mpsc;

use crate::alert::Alert;
use crate::dht::{DhtClient, DhtNode};
use crate::peer_id::session_peer_id;
use crate::peerwire::HANDSHAKE_LEN;
use crate::torrent::{SessionServices, TorrentHandle, TorrentParams};

#[derive(Clone, Debug)]
pub struct SessionConfig {
    pub listen_addr: String,
    pub tunables: crate::torrent::Tunables,
    pub listener: Option<Arc<std::net::TcpListener>>,
    pub ip_filter: Option<Arc<crate::ip_filter::IpFilter>>,
}

impl Default for SessionConfig {
    fn default() -> Self {
        SessionConfig {
            listen_addr: "0.0.0.0:0".into(),
            tunables: crate::torrent::Tunables::default(),
            listener: None,
            ip_filter: None,
        }
    }
}

impl SessionConfig {
    pub fn with_listener(mut self, listener: std::net::TcpListener) -> SessionConfig {
        self.listener = Some(Arc::new(listener));
        self
    }
}

type Registry = Arc<Mutex<HashMap<[u8; 20], TorrentHandle>>>;

pub struct SessionHandle {
    registry: Registry,
    pub listen_port: u16,
    services: SessionServices,
    local_addr: SocketAddr,
}

impl SessionHandle {
    pub fn registry(&self) -> Registry {
        self.registry.clone()
    }

    pub fn services(&self) -> SessionServices {
        self.services.clone()
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    pub fn torrent(&self, infohash: &[u8; 20]) -> Option<TorrentHandle> {
        self.registry.lock().unwrap().get(infohash).cloned()
    }

    pub fn torrent_count(&self) -> usize {
        self.registry.lock().unwrap().len()
    }
}

pub async fn start_session(
    config: SessionConfig,
    alert_tx: mpsc::Sender<Alert>,
) -> Result<SessionHandle, String> {
    let listener = match config.listener.clone() {
        Some(std_listener) => {
            std_listener
                .set_nonblocking(true)
                .map_err(|e| format!("监听 socket 设非阻塞失败：{e}"))?;
            let cloned = std_listener
                .try_clone()
                .map_err(|e| format!("监听 socket 克隆失败：{e}"))?;
            tokio::net::TcpListener::from_std(cloned)
                .map_err(|e| format!("监听 socket 注册失败：{e}"))?
        }
        None => TcpListener::bind(&config.listen_addr)
            .await
            .map_err(|e| format!("监听失败：{e}"))?,
    };
    let local_addr = listener.local_addr().map_err(|e| e.to_string())?;
    let dht_node = if config.tunables.use_dht {
        match DhtNode::start().await {
            Ok((node, _port)) => Some(Arc::new(node)),
            Err(_) => None,
        }
    } else {
        None
    };
    let dht_client = if config.tunables.use_dht {
        match DhtClient::start().await {
            Ok(client) => Some(Arc::new(client)),
            Err(_) => None,
        }
    } else {
        None
    };
    let services = SessionServices {
        dht_client,
        dht_node,
        peer_id: session_peer_id(),
        ip_filter: config.ip_filter.clone(),
    };
    let registry: Registry = Arc::new(Mutex::new(HashMap::new()));
    spawn_accept_loop(
        listener,
        registry.clone(),
        config.clone(),
        config.ip_filter.clone(),
    );
    let _ = alert_tx;
    Ok(SessionHandle {
        registry,
        listen_port: local_addr.port(),
        services,
        local_addr,
    })
}

pub fn add_torrent(
    session: &SessionHandle,
    params: TorrentParams,
    alert_tx: mpsc::Sender<Alert>,
) -> TorrentHandle {
    let infohash = params.infohash;
    let listen_port = session.listen_port;
    let mut params = params;
    params.listen_port = listen_port;
    let handle = crate::torrent::TorrentActor::spawn(params, session.services(), alert_tx, 32);
    session
        .registry
        .lock()
        .unwrap()
        .insert(infohash, handle.clone());
    handle
}

pub async fn remove_torrent(session: &SessionHandle, infohash: [u8; 20]) -> bool {
    let handle = session.registry.lock().unwrap().remove(&infohash);
    match handle {
        Some(h) => {
            h.cmd(crate::torrent::TorrentCmd::Cancel).await;
            true
        }
        None => false,
    }
}

fn spawn_accept_loop(
    listener: TcpListener,
    registry: Registry,
    config: SessionConfig,
    ip_filter: Option<Arc<crate::ip_filter::IpFilter>>,
) {
    tokio::spawn(async move {
        loop {
            let Ok((mut stream, addr)) = listener.accept().await else {
                break;
            };
            let registry = registry.clone();
            let handshake_timeout = config.tunables.handshake_timeout;
            let ip_filter = ip_filter.clone();
            tokio::spawn(async move {
                let mut buf = vec![0u8; HANDSHAKE_LEN];
                let read =
                    tokio::time::timeout(handshake_timeout, stream.read_exact(&mut buf)).await;
                if let Ok(Ok(_)) = read {
                    if let Some(hs) = crate::peerwire::parse_handshake(&buf) {
                        let addr_blocked = ip_filter.as_ref().is_some_and(|f| f.blocked(addr.ip()));
                        if addr_blocked {
                            return;
                        }
                        let routed = {
                            let guard = registry.lock().unwrap();
                            guard.get(&hs.infohash).cloned()
                        };
                        if let Some(handle) = routed {
                            let inbound = handle.inbound();
                            let _ = inbound.send((stream, addr, hs)).await;
                        }
                    }
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use sha1::{Digest, Sha1};

    use super::*;
    use crate::bencode::Entry;
    use crate::torrent::{TorrentState, TorrentStatus};
    use crate::torrent_info::TorrentMeta;

    fn build_torrent(file_len: u64, piece_len: u32, content: &[u8]) -> TorrentMeta {
        let mut info = Entry::Dict(Vec::new());
        info.insert("name", Entry::str("pack.bin"));
        info.insert("piece length", Entry::Int(i64::from(piece_len)));
        info.insert("length", Entry::Int(file_len as i64));
        let mut hashes: Vec<u8> = Vec::new();
        for chunk in content.chunks(piece_len as usize) {
            let mut hasher = Sha1::new();
            hasher.update(chunk);
            hashes.extend_from_slice(&hasher.finalize());
        }
        info.insert("pieces", Entry::Str(hashes));
        let mut root = Entry::Dict(Vec::new());
        root.insert("info", info);
        TorrentMeta::parse(&crate::bencode::encode(&root)).unwrap()
    }

    fn write_content(path: &std::path::Path, content: &[u8]) {
        std::fs::write(path, content).unwrap();
    }

    async fn wait_for<F>(mut probe: F, timeout: std::time::Duration) -> bool
    where
        F: FnMut() -> bool,
    {
        let deadline = tokio::time::Instant::now() + timeout;
        while tokio::time::Instant::now() < deadline {
            if probe() {
                return true;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        false
    }

    #[tokio::test]
    async fn full_download_loopback_between_two_sessions() {
        let piece_len = 16 * 1024u32;
        let content: Vec<u8> = (0..piece_len as usize * 2)
            .map(|i| (i % 253) as u8)
            .collect();
        let meta = build_torrent(content.len() as u64, piece_len, &content);
        let root = std::env::temp_dir().join("lt-e2e-two-sessions");
        let seed_dir = root.join("seed");
        let leech_dir = root.join("leech");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&seed_dir).unwrap();
        std::fs::create_dir_all(&leech_dir).unwrap();
        write_content(&seed_dir.join("pack.bin"), &content);

        let (seed_alert_tx, mut seed_alert_rx) = mpsc::channel::<Alert>(64);
        let (leech_alert_tx, mut leech_alert_rx) = mpsc::channel::<Alert>(64);
        let seed_session = start_session(SessionConfig::default(), seed_alert_tx.clone())
            .await
            .unwrap();
        let leech_session = start_session(SessionConfig::default(), leech_alert_tx)
            .await
            .unwrap();

        let mut seed_params =
            TorrentParams::from_meta(meta.clone(), seed_dir.to_string_lossy().into_owned());
        seed_params.recheck_all = true;
        seed_params.tunables.max_connections = 2;
        seed_params.tunables.upload_slots = 2;
        let seed_handle = add_torrent(&seed_session, seed_params, seed_alert_tx);
        let _ = &mut seed_alert_rx;

        let mut leech_params =
            TorrentParams::from_meta(meta.clone(), leech_dir.to_string_lossy().into_owned());
        leech_params.tunables.max_connections = 2;
        leech_params.tunables.upload_slots = 2;
        leech_params.tunables.request_timeout = std::time::Duration::from_secs(10);
        let seed_addr: crate::tracker::PeerAddr = crate::tracker::PeerAddr {
            ip: std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
            port: seed_session.listen_port,
        };
        let (leech_alert_tx2, mut leech_alert_rx2) = mpsc::channel::<Alert>(128);
        let leech_handle = add_torrent(&leech_session, leech_params, leech_alert_tx2);
        let _ = &mut seed_alert_rx;
        let _ = &mut leech_alert_rx;

        leech_handle
            .cmd(crate::torrent::TorrentCmd::SeedPeers(vec![seed_addr]))
            .await;

        let mut dbg_rx = {
            let (tx, rx) = mpsc::channel::<Alert>(128);
            let _ = tx;
            rx
        };
        let _ = &mut dbg_rx;
        let (dbg_tx2, mut dbg_rx2) = mpsc::channel::<Alert>(128);
        let _ = dbg_tx2;
        let done = tokio::time::timeout(std::time::Duration::from_secs(20), async {
            loop {
                while let Ok(alert) = leech_alert_rx2.try_recv() {
                    eprintln!("[leech alert] {alert:?}");
                }
                let status: Option<TorrentStatus> = leech_handle.status().await;
                if let Some(status) = status {
                    eprintln!("[leech status] {:?} peers={} dl={} state={:?} done={:?} partial={:?} active={:?}", status.name, status.num_peers, status.downloaded, status.state, status.done_pieces, status.partial_pieces, status.active_pieces);
                    if status.state == TorrentState::Seeding {
                        break;
                    }
                }
                let seed_status: Option<TorrentStatus> = seed_handle.status().await;
                if let Some(st) = seed_status {
                    eprintln!("[seed status] peers={} state={:?} done={:?}", st.num_peers, st.state, st.done_pieces);
                }
                tokio::time::sleep(std::time::Duration::from_millis(1000)).await;
            }
        })
        .await;
        let _ = &mut dbg_rx2;
        assert!(done.is_ok(), "30 秒内应完成下载进入做种态");
        let status = leech_handle.status().await.unwrap();
        assert_eq!(status.done_pieces.len(), 2);
        assert_eq!(status.downloaded, content.len() as u64);
        let on_disk = std::fs::read(leech_dir.join("pack.bin")).unwrap();
        assert_eq!(on_disk, content, "下载内容与种子一致");
        let seed_status = seed_handle.status().await.unwrap();
        assert_eq!(seed_status.state, TorrentState::Seeding);
        let _ = seed_session;
        let _ = leech_session;
        let _ = std::fs::remove_dir_all(&root);
    }

    async fn wait_until_seeding(handle: &TorrentHandle, secs: u64) -> bool {
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(secs);
        while tokio::time::Instant::now() < deadline {
            if let Some(st) = handle.status().await {
                if st.state == TorrentState::Seeding {
                    return true;
                }
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        false
    }

    #[tokio::test]
    async fn super_seeding_seed_announces_per_have_and_guards_requests() {
        use crate::peer::{PeerCmd, PeerContext, PeerEvent, PeerTask};
        use crate::peerwire::{BlockRequest, ExtensionCaps};

        let piece_len = 16 * 1024u32;
        let content: Vec<u8> = (0..piece_len as usize * 4)
            .map(|i| (i % 211) as u8)
            .collect();
        let meta = build_torrent(content.len() as u64, piece_len, &content);
        let root = std::env::temp_dir().join("lt-e2e-superseeding-proto");
        let seed_dir = root.join("seed");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&seed_dir).unwrap();
        write_content(&seed_dir.join("pack.bin"), &content);

        let seed_session = start_session(SessionConfig::default(), mpsc::channel(64).0)
            .await
            .unwrap();
        let mut seed_params =
            TorrentParams::from_meta(meta.clone(), seed_dir.to_string_lossy().into_owned());
        seed_params.recheck_all = true;
        seed_params.super_seeding = true;
        seed_params.tunables.upload_slots = 2;
        seed_params.tunables.max_connections = 2;
        let seed_handle = add_torrent(&seed_session, seed_params, mpsc::channel(64).0);
        assert!(
            wait_until_seeding(&seed_handle, 10).await,
            "种子校验完成后应进入做种态"
        );

        let ctx = PeerContext {
            infohash: meta.infohash,
            peer_id: crate::peer_id::make_peer_id(),
            caps: ExtensionCaps::default(),
        };
        let seed_addr = std::net::SocketAddr::new(
            std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
            seed_session.listen_port,
        );
        let task = PeerTask::dial(seed_addr, ctx, std::time::Duration::from_secs(5))
            .await
            .unwrap();
        let (cmd_tx, cmd_rx) = mpsc::channel::<PeerCmd>(64);
        let (frame_tx, mut frame_rx) = mpsc::channel::<crate::peer::PeerFrame>(256);
        tokio::spawn(async move {
            task.run(cmd_rx, frame_tx, std::time::Duration::from_secs(30))
                .await;
        });

        async fn next_frame(
            rx: &mut mpsc::Receiver<crate::peer::PeerFrame>,
        ) -> Option<crate::peer::PeerFrame> {
            tokio::time::timeout(std::time::Duration::from_secs(5), rx.recv())
                .await
                .ok()
                .flatten()
        }
        let mut saw_connected = false;
        let mut assigned: Option<u32> = None;
        for _ in 0..6 {
            let Some(frame) = next_frame(&mut frame_rx).await else {
                break;
            };
            match frame.evt {
                PeerEvent::Connected { bitfield, .. } => {
                    saw_connected = true;
                    assert!(bitfield.is_none(), "super-seeding 种子不得随握手广播位图");
                }
                PeerEvent::Bitfield { .. } => {
                    panic!("super-seeding 种子不得发送位图消息");
                }
                PeerEvent::CapsUpdate { .. } | PeerEvent::NotInterested => {}
                PeerEvent::Have { index } => {
                    assigned = Some(index);
                    break;
                }
                other => panic!("意外帧: {other:?}"),
            }
        }
        assert!(saw_connected, "应完成握手");
        let assigned = assigned.expect("连接后应收到首片 Have 声明（逐 have 代替位图）");

        cmd_tx.send(PeerCmd::SendInterested).await.unwrap();
        let _ = cmd_tx.send(PeerCmd::SendUnchoke).await;
        let block = BlockRequest {
            index: assigned,
            begin: 0,
            length: 16 * 1024,
        };
        cmd_tx
            .send(PeerCmd::SendRequests(vec![block]))
            .await
            .unwrap();
        let mut got_piece = false;
        for _ in 0..8 {
            let Some(frame) = next_frame(&mut frame_rx).await else {
                break;
            };
            match frame.evt {
                PeerEvent::Have { .. }
                | PeerEvent::CapsUpdate { .. }
                | PeerEvent::Unchoke
                | PeerEvent::Choke => {}
                PeerEvent::Piece { index, .. } => {
                    assert_eq!(index, assigned, "只应供给已分配片");
                    got_piece = true;
                    break;
                }
                other => panic!("意外帧: {other:?}"),
            }
        }
        assert!(got_piece, "已分配片应得到数据");

        let other_piece = (assigned + 1) % 4;
        let bad_block = BlockRequest {
            index: other_piece,
            begin: 0,
            length: 16 * 1024,
        };
        cmd_tx
            .send(PeerCmd::SendRequests(vec![bad_block]))
            .await
            .unwrap();
        let mut leaked_piece = false;
        for _ in 0..10 {
            match tokio::time::timeout(std::time::Duration::from_millis(300), frame_rx.recv()).await
            {
                Ok(Some(frame)) => match frame.evt {
                    PeerEvent::Piece { index, .. } if index == other_piece => {
                        leaked_piece = true;
                    }
                    _ => {}
                },
                _ => break,
            }
        }
        assert!(
            !leaked_piece,
            "未分配片的请求必须被拒（super-seeding 独占分配）"
        );

        cmd_tx.send(PeerCmd::SendHave(assigned)).await.unwrap();
        let mut next_assigned: Option<u32> = None;
        for _ in 0..8 {
            let Some(frame) = next_frame(&mut frame_rx).await else {
                break;
            };
            match frame.evt {
                PeerEvent::Have { index } if index != assigned => {
                    next_assigned = Some(index);
                    break;
                }
                PeerEvent::Piece { index, .. } => {
                    assert_eq!(index, assigned, "独占拒绝下不得出现其他片数据");
                }
                _ => {}
            }
        }
        let next = next_assigned.expect("peer 报 Have 后种子应再分配下一片");
        assert_ne!(next, assigned);
        let _ = cmd_tx.send(PeerCmd::Disconnect).await;
        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn full_download_loopback_super_seeding_variant() {
        let piece_len = 16 * 1024u32;
        let content: Vec<u8> = (0..piece_len as usize * 4)
            .map(|i| (i % 251) as u8)
            .collect();
        let meta = build_torrent(content.len() as u64, piece_len, &content);
        let root = std::env::temp_dir().join("lt-e2e-superseeding");
        let seed_dir = root.join("seed");
        let leech_dir = root.join("leech");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&seed_dir).unwrap();
        std::fs::create_dir_all(&leech_dir).unwrap();
        write_content(&seed_dir.join("pack.bin"), &content);

        let seed_session = start_session(SessionConfig::default(), mpsc::channel(64).0)
            .await
            .unwrap();
        let leech_session = start_session(SessionConfig::default(), mpsc::channel(64).0)
            .await
            .unwrap();

        let mut seed_params =
            TorrentParams::from_meta(meta.clone(), seed_dir.to_string_lossy().into_owned());
        seed_params.recheck_all = true;
        seed_params.super_seeding = true;
        seed_params.tunables.max_connections = 2;
        seed_params.tunables.upload_slots = 2;
        let seed_handle = add_torrent(&seed_session, seed_params, mpsc::channel(64).0);
        assert!(
            wait_until_seeding(&seed_handle, 10).await,
            "种子端校验后应做种"
        );

        let mut leech_params =
            TorrentParams::from_meta(meta.clone(), leech_dir.to_string_lossy().into_owned());
        leech_params.tunables.max_connections = 2;
        leech_params.tunables.upload_slots = 2;
        leech_params.tunables.request_timeout = std::time::Duration::from_secs(10);
        let leech_handle = add_torrent(&leech_session, leech_params, mpsc::channel(64).0);
        leech_handle
            .cmd(crate::torrent::TorrentCmd::SeedPeers(vec![
                crate::tracker::PeerAddr {
                    ip: std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
                    port: seed_session.listen_port,
                },
            ]))
            .await;

        assert!(
            wait_until_seeding(&leech_handle, 30).await,
            "super-seeding 下逐 have 分配仍应完成全部下载"
        );
        let status = leech_handle.status().await.unwrap();
        assert_eq!(status.done_pieces.len(), 4);
        assert_eq!(status.downloaded, content.len() as u64);
        let on_disk = std::fs::read(leech_dir.join("pack.bin")).unwrap();
        assert_eq!(on_disk, content, "super-seeding 下载内容与种子一致");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn bad_piece_gets_peer_banned_from_session() {
        use crate::peer::{PeerCmd, PeerContext, PeerEvent, PeerTask};
        use crate::peerwire::ExtensionCaps;

        let piece_len = 16 * 1024u32;
        let content: Vec<u8> = (0..piece_len as usize).map(|i| (i % 97) as u8).collect();
        let meta = build_torrent(content.len() as u64, piece_len, &content);
        let root = std::env::temp_dir().join("lt-e2e-badpiece");
        let leech_dir = root.join("leech");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&leech_dir).unwrap();

        let filter = std::sync::Arc::new(crate::ip_filter::IpFilter::new());
        let leech_session = start_session(
            SessionConfig {
                ip_filter: Some(filter),
                ..Default::default()
            },
            mpsc::channel(64).0,
        )
        .await
        .unwrap();
        let mut leech_params =
            TorrentParams::from_meta(meta.clone(), leech_dir.to_string_lossy().into_owned());
        leech_params.tunables.max_connections = 2;
        leech_params.tunables.upload_slots = 2;
        leech_params.tunables.request_timeout = std::time::Duration::from_secs(10);
        let (tor_alert_tx, mut alert_rx) = mpsc::channel::<Alert>(64);
        let leech_handle = add_torrent(&leech_session, leech_params, tor_alert_tx);

        let ctx = PeerContext {
            infohash: meta.infohash,
            peer_id: crate::peer_id::make_peer_id(),
            caps: ExtensionCaps::default(),
        };
        let leech_addr = std::net::SocketAddr::new(
            std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
            leech_session.listen_port,
        );
        let task = PeerTask::dial(leech_addr, ctx, std::time::Duration::from_secs(5))
            .await
            .unwrap();
        let (cmd_tx, cmd_rx) = mpsc::channel::<PeerCmd>(64);
        let (frame_tx, mut frame_rx) = mpsc::channel::<crate::peer::PeerFrame>(256);
        let driver = tokio::spawn(async move {
            task.run(cmd_rx, frame_tx, std::time::Duration::from_secs(30))
                .await;
        });
        cmd_tx
            .send(PeerCmd::SendBitfield(vec![0x80]))
            .await
            .unwrap();

        let mut banned = false;
        let mut served_garbage = false;
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(20);
        while tokio::time::Instant::now() < deadline && !banned {
            let frame =
                tokio::time::timeout(std::time::Duration::from_secs(2), frame_rx.recv()).await;
            match frame.ok().flatten() {
                Some(f) => match f.evt {
                    PeerEvent::Connected { .. } | PeerEvent::CapsUpdate { .. } => {}
                    PeerEvent::Interested => {
                        let _ = cmd_tx.send(PeerCmd::SendUnchoke).await;
                    }
                    PeerEvent::Request { block } => {
                        served_garbage = true;
                        let garbage = vec![0xEEu8; block.length as usize];
                        let _ = cmd_tx
                            .send(PeerCmd::SendPiece {
                                index: block.index,
                                begin: block.begin,
                                data: garbage.into(),
                            })
                            .await;
                    }
                    PeerEvent::Disconnected { .. } => {}
                    _ => {}
                },
                None => break,
            }
            while let Ok(alert) = alert_rx.try_recv() {
                if let Alert::PeerBanned { addr, reason, .. } = &alert {
                    assert_eq!(reason, "bad_piece");
                    assert!(addr.starts_with("127.0.0.1"), "封禁地址应是假种子: {addr}");
                    banned = true;
                }
            }
            if banned {
                break;
            }
        }
        let drain_deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(3);
        while tokio::time::Instant::now() < drain_deadline && !banned {
            match tokio::time::timeout(std::time::Duration::from_millis(100), alert_rx.recv()).await
            {
                Ok(Some(Alert::PeerBanned { addr, reason, .. })) => {
                    assert_eq!(reason, "bad_piece");
                    assert!(addr.starts_with("127.0.0.1"), "封禁地址应是假种子: {addr}");
                    banned = true;
                }
                Ok(Some(_)) => {}
                Ok(None) | Err(_) => {
                    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                }
            }
        }
        assert!(served_garbage, "假种子应已响应过块请求");
        assert!(banned, "坏片对端必须被封禁并发出 PeerBanned 告警");

        assert!(
            leech_session
                .services()
                .ip_filter
                .as_ref()
                .is_some_and(|f| f.blocked(leech_addr.ip())),
            "封禁必须落到会话级 ip_filter"
        );
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
        while tokio::time::Instant::now() < deadline {
            if leech_handle.status().await.unwrap().num_peers == 0 {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        assert_eq!(
            leech_handle.status().await.unwrap().num_peers,
            0,
            "封禁后连接必须被断开"
        );
        let _ = cmd_tx.send(PeerCmd::Disconnect).await;
        let _ = driver.await;
        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn ip_filter_blocks_seed_peer_from_connecting() {
        let piece_len = 16 * 1024u32;
        let content: Vec<u8> = (0..piece_len as usize).map(|i| (i % 199) as u8).collect();
        let meta = build_torrent(content.len() as u64, piece_len, &content);
        let root = std::env::temp_dir().join("lt-e2e-filter");
        let seed_dir = root.join("seed");
        let leech_dir = root.join("leech");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&seed_dir).unwrap();
        std::fs::create_dir_all(&leech_dir).unwrap();
        std::fs::write(seed_dir.join("pack.bin"), &content).unwrap();

        let seed_session = start_session(SessionConfig::default(), mpsc::channel(64).0)
            .await
            .unwrap();
        let filter = std::sync::Arc::new(crate::ip_filter::IpFilter::new());
        filter.add_cidr_str("127.0.0.0/8", crate::ip_filter::BLOCKED);
        let filtered = SessionConfig {
            ip_filter: Some(filter),
            ..Default::default()
        };
        let leech_session = start_session(filtered, mpsc::channel(64).0).await.unwrap();

        let mut seed_params =
            TorrentParams::from_meta(meta.clone(), seed_dir.to_string_lossy().into_owned());
        seed_params.recheck_all = true;
        seed_params.tunables.max_connections = 2;
        let _seed_handle = add_torrent(&seed_session, seed_params, mpsc::channel(64).0);

        let mut leech_params =
            TorrentParams::from_meta(meta.clone(), leech_dir.to_string_lossy().into_owned());
        leech_params.tunables.max_connections = 2;
        let leech_handle = add_torrent(&leech_session, leech_params, mpsc::channel(64).0);
        leech_handle
            .cmd(crate::torrent::TorrentCmd::SeedPeers(vec![
                crate::tracker::PeerAddr {
                    ip: std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
                    port: seed_session.listen_port,
                },
            ]))
            .await;

        tokio::time::sleep(std::time::Duration::from_secs(3)).await;
        let status = leech_handle.status().await.unwrap();
        assert_eq!(
            status.num_peers, 0,
            "过滤网段内的种子地址不得建立连接（FR-PORT-08 反吸血）"
        );
        assert_eq!(status.downloaded, 0);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn magnet_metadata_via_in_process_dht() {
        let piece_len = 16 * 1024u32;
        let content: Vec<u8> = (0..piece_len as usize).map(|i| (i % 199) as u8).collect();
        let meta = build_torrent(content.len() as u64, piece_len, &content);
        let infohash = meta.infohash;
        let (dht_node, dht_port) = DhtNode::start().await.unwrap();
        let (fixture_listener, fixture_port) = spawn_metadata_fixture(&meta).await;
        let _ = fixture_listener;
        dht_node.store_peer(
            infohash,
            crate::tracker::PeerAddr {
                ip: std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
                port: fixture_port,
            },
        );
        let root = std::env::temp_dir().join("lt-e2e-magnet");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let (alert_tx, mut alert_rx) = mpsc::channel::<Alert>(64);
        let session = start_session(SessionConfig::default(), mpsc::channel(64).0)
            .await
            .unwrap();
        let mut params =
            TorrentParams::from_meta(meta.clone(), root.to_string_lossy().into_owned());
        params.meta = None;
        params.infohash = infohash;
        params.tunables.dht_routers = vec![format!("127.0.0.1:{dht_port}")];
        params.tunables.use_dht = true;
        params.tunables.max_connections = 2;
        let handle = add_torrent(&session, params, alert_tx);
        let got_meta = tokio::time::timeout(std::time::Duration::from_secs(30), async {
            loop {
                if let Ok(Alert::MetadataReceived { meta, .. }) = alert_rx.try_recv() {
                    break meta;
                }
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            }
        })
        .await
        .expect("30 秒内应经 DHT + BEP-9 取得元数据");
        assert_eq!(got_meta.infohash, infohash);
        let status = handle.status().await.unwrap();
        assert_eq!(status.name, "pack.bin");
        dht_node.stop();
        let _ = std::fs::remove_dir_all(&root);
    }

    async fn spawn_metadata_fixture(meta: &TorrentMeta) -> (std::net::SocketAddr, u16) {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let info = meta.info_bytes.clone();
        let infohash = meta.infohash;
        let handle = tokio::task::spawn_blocking(move || {
            let (mut sock, _) = listener.accept().unwrap();
            let mut hs = [0u8; HANDSHAKE_LEN];
            sock.read_exact(&mut hs).unwrap();
            if crate::peerwire::parse_handshake(&hs).map(|h| h.infohash) != Some(infohash) {
                return;
            }
            let our_id = crate::peer_id::make_peer_id();
            let reply = crate::peerwire::encode_handshake(
                &infohash,
                &our_id,
                crate::peerwire::ReservedBits::NONE
                    .with_extension()
                    .with_dht(),
            );
            sock.write_all(&reply).unwrap();
            let caps = crate::peerwire::ExtensionCaps {
                ut_metadata: Some(1),
                metadata_size: Some(info.len()),
                client: Some("libtorrent/2.1.3.0".into()),
                ..Default::default()
            };
            sock.write_all(&crate::peerwire::encode_ext_handshake(&caps))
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
                    if id == 20 && payload.first() == Some(&1) {
                        if let Some(crate::peerwire::UtMetadata::Request { piece }) =
                            crate::peerwire::parse_ut_metadata(&payload[1..])
                        {
                            let start = piece as usize * crate::tracker::METADATA_PIECE_LEN;
                            if start >= info.len() {
                                continue;
                            }
                            let end = (start + crate::tracker::METADATA_PIECE_LEN).min(info.len());
                            let data = info[start..end].to_vec();
                            let frame = crate::peerwire::encode_ut_metadata_data(
                                1,
                                piece,
                                info.len(),
                                &data,
                            );
                            sock.write_all(&frame).unwrap();
                        }
                    }
                }
            }
        });
        tokio::spawn(async move {
            let _ = handle.await;
        });
        (addr, addr.port())
    }
}
