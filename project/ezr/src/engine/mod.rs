mod dns;
mod error;
mod fault;
mod hosts;
mod limiter;
mod nat;
mod planner;
#[cfg(test)]
pub(crate) use planner::{initial_connections, Claim, Planner, WorkerId};
mod supervisor;
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Arc;

#[cfg(test)]
pub(crate) use dns::HostsFile;
#[cfg(test)]
pub use error::parse_retry_after_header;
pub(crate) use libtorrent::throttle;
#[cfg(test)]
pub(crate) use libtorrent::throttle::Throttle;
#[cfg(test)]
pub(crate) use supervisor::{cookie_header_value, parse_content_range};
pub use supervisor::{BtSpec, BtTunables, TaskSpec, VerifySpec};
#[cfg(test)]
pub use throttle::{bucket_step, BURST_SECS, SLEEP_MS};
use tokio::sync::mpsc;

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum Cmd {
    Start {
        spec: supervisor::TaskSpec,
    },
    Pause {
        id: u32,
    },
    Cancel {
        id: u32,
    },
    Verify {
        spec: supervisor::VerifySpec,
    },
    Reconfigure {
        id: u32,
        concurrency: usize,
        endpoint: Option<crate::model::ProxyEndpoint>,
        max_download_speed: u64,
    },
    StartBt {
        spec: Box<supervisor::BtSpec>,
    },
    ReconfigureBt {
        id: u32,
        concurrency: usize,
        files: Vec<crate::model::BtFile>,
        proxy_endpoint: Option<crate::model::ProxyEndpoint>,
        max_download_speed: u64,
        max_upload_speed: u64,
        sequential: bool,
    },
    BtUpdateTrackers {
        id: u32,
        trackers: Vec<String>,
    },
    BtSeedPeers {
        id: u32,
        peers: Vec<crate::bt::tracker::PeerAddr>,
    },
    PauseBt {
        id: u32,
    },
    CancelBt {
        id: u32,
    },
    StopSeed {
        id: u32,
    },
    BtDisconnect {
        id: u32,
        conn: usize,
    },
    ApplyGlobals {
        max_download_speed: u64,
        max_upload_speed: u64,
    },
    Shutdown,
}

#[derive(Debug)]
pub enum Evt {
    Probed {
        id: u32,
        name: String,
        total: u64,
        resumable: bool,
        etag: Option<String>,
        last_modified: Option<String>,
        dynamic: bool,
    },
    Progress {
        id: u32,
        downloaded: u64,
        conns: Vec<ConnView>,
        segments: Vec<(u64, u64, u64)>,
    },
    PausedDone {
        id: u32,
        downloaded: u64,
        segments: Vec<(u64, u64, u64)>,
    },
    Cancelled {
        id: u32,
    },
    Failed {
        id: u32,
        kind: crate::model::FailKind,
        reason: String,
        retry_after: Option<f64>,
        made_progress: bool,
        downloaded: u64,
        segments: Vec<(u64, u64, u64)>,
    },
    Invalidated {
        id: u32,
    },
    OrphanRedirect {
        id: u32,
    },
    DownloadDone {
        id: u32,
        total: u64,
    },
    VerifyDone {
        id: u32,
        ok: bool,
        computed: String,
        expected: String,
    },
    Toast(String),
    BtPeers {
        id: u32,
        complete: u32,
        incomplete: u32,
    },
    BtConns {
        id: u32,
        conns: Vec<BtConnView>,
        /// 种子健康度（FR-02-37：qBt Availability / libtorrent distributed_copies
        /// 同源）；与并发明细同帧产生，随 tick 同节拍刷新。
        availability: f64,
    },
    BtProgress {
        id: u32,
        downloaded: u64,
        done_blocks: Vec<u32>,
        partial_blocks: Vec<u32>,
        active_blocks: Vec<u32>,
        uploaded: u64,
        file_bytes: Vec<u64>,
    },
    BtDone {
        id: u32,
        total: u64,
    },
    BtTrackers {
        id: u32,
        url: String,
        working: bool,
        peers: Option<u32>,
        seeds: Option<u32>,
        next_in_secs: u64,
    },
    BtStopped {
        id: u32,
        downloaded: u64,
        done_pieces: Vec<u32>,
        partial_pieces: Vec<u32>,
        file_bytes: Vec<u64>,
    },
    BtFailed {
        id: u32,
        kind: crate::model::FailKind,
        reason: String,
    },
    /// 启动预填逐块 SHA-1 校验完成（十轮 BugC）：ok/total 为校验通过与覆盖
    /// 总数；seeding 为引擎降级判定后的最终形态（声明做种但校验不全时降级
    /// 下载补差）。app 据此把「校验中」翻转为做种/下载态。
    BtVerified {
        id: u32,
        ok: usize,
        total: usize,
        seeding: bool,
    },
}

pub use crate::model::conns::ConnActivity;

#[derive(Clone, Debug, PartialEq)]
pub struct ConnView {
    pub id: usize,
    pub block: u32,
    pub start: u64,
    pub end: u64,
    pub done: u64,
    pub activity: ConnActivity,
}

pub use libtorrent::engine::BtConnView;
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TaskCmd {
    Pause,
    Cancel,
    Reconfigure {
        concurrency: usize,
        endpoint: Option<crate::model::ProxyEndpoint>,
        max_download_speed: u64,
    },
}

pub(crate) struct EngineShared {
    pool: Arc<libtorrent::proxy::ClientPool>,
    http_dl: Arc<limiter::Limiter>,
    host_limits: Arc<hosts::HostLimits>,
    pub(crate) bt: Arc<libtorrent::engine::BtShared>,
    pub(crate) dht: Option<crate::bt::dht::DhtHandle>,
    pub(crate) lsd: Option<crate::bt::lsd::LsdHandle>,
}

impl EngineShared {
    pub(crate) fn http_dl(&self) -> &Arc<limiter::Limiter> {
        &self.http_dl
    }

    pub(crate) fn host_limits(&self) -> &Arc<hosts::HostLimits> {
        &self.host_limits
    }

    pub(crate) fn client_for(&self, ep: Option<&crate::model::ProxyEndpoint>) -> reqwest::Client {
        self.pool.client_for(ep)
    }

    #[cfg(test)]
    pub(crate) fn for_test() -> EngineShared {
        EngineShared {
            pool: Arc::new(libtorrent::proxy::ClientPool::new(|| {
                reqwest::Client::builder().no_proxy()
            })),
            http_dl: Arc::new(limiter::Limiter::new(None)),
            host_limits: Arc::new(hosts::HostLimits::default()),
            bt: bt_shared_for_tests(),
            dht: None,
            lsd: None,
        }
    }
}

pub(crate) fn tunables_from_config(
    cfg: &crate::model::config::Config,
) -> crate::engine::supervisor::BtTunables {
    use crate::model::bt::PeerTransport;
    let tcp = cfg
        .peer_connection_protocol
        .iter()
        .any(|s| PeerTransport::parse(s) == Some(PeerTransport::Tcp));
    let utp = cfg
        .peer_connection_protocol
        .iter()
        .any(|s| PeerTransport::parse(s) == Some(PeerTransport::Utp));
    let webrtc = cfg
        .peer_connection_protocol
        .iter()
        .any(|s| PeerTransport::parse(s) == Some(PeerTransport::WebRtc));
    crate::engine::supervisor::BtTunables {
        peer_pipeline: cfg.peer_pipeline,
        upload_slots: cfg.upload_slots,
        idle_eviction_secs: cfg.idle_eviction_secs,
        connect_timeout_secs: cfg.connect_timeout_secs,
        handshake_timeout_secs: cfg.handshake_timeout_secs,
        request_timeout_secs: cfg.request_timeout_secs,
        requests_per_piece: cfg.requests_per_piece,
        rechoke_interval_secs: cfg.rechoke_interval_secs,
        optimistic_interval_secs: cfg.optimistic_interval_secs,
        progress_emit_min_interval_ms: cfg.progress_emit_min_interval_ms,
        tracker_numwant: cfg.tracker_numwant,
        peer_retry_base_secs: cfg.peer_retry_base_secs,
        peer_retry_cap_secs: cfg.peer_retry_cap_secs,
        tracker_backoff_start_secs: cfg.tracker_backoff_start_secs,
        tracker_backoff_cap_secs: cfg.tracker_backoff_cap_secs,
        udp_base_timeout_secs: cfg.udp_base_timeout_secs,
        udp_retries: cfg.udp_retries,
        leech_ban_minutes: cfg.leech_ban_minutes,
        transports: crate::model::bt::PeerTransports { tcp, utp, webrtc },
        use_dht: cfg.bt_use_dht && !cfg.bt_anonymous_mode,
        use_pex: cfg.bt_use_pex && !cfg.bt_anonymous_mode,
        use_lsd: cfg.bt_use_lsd && !cfg.bt_anonymous_mode,
        super_seeding: cfg.bt_super_seeding,
        anonymous: cfg.bt_anonymous_mode,
        use_upnp: cfg.bt_upnp && !cfg.bt_anonymous_mode,
        use_natpmp: cfg.bt_natpmp && !cfg.bt_anonymous_mode,
    }
}

pub(crate) fn endpoint_valid(ep: &crate::model::ProxyEndpoint) -> bool {
    reqwest::Proxy::all(&ep.url).is_ok()
}

pub(crate) fn base_client_builder() -> reqwest::ClientBuilder {
    // MDM download.rs 对齐（D95 完全移植）：`.http1_only()`。当前 reqwest 未启用
    // http2 feature 时 ALPN 本就只提案 http/1.1，显式化锁定语义——将来 feature
    // 变更不会静默退化到 HTTP/2 多路复用（全部并发 Range 压进单条 TCP 连接，
    // 单拥塞窗口 + 服务器单连接限速桶，多连接吞吐优势消失）。
    let mut builder = reqwest::Client::builder()
        .http1_only()
        .redirect(reqwest::redirect::Policy::limited(
            supervisor::supervisor_max_redirects(),
        ))
        .no_proxy()
        .connect_timeout(std::time::Duration::from_secs(15))
        .read_timeout(std::time::Duration::from_secs(30));
    if let Ok(resolver) = dns::BuiltinResolver::try_system(0, None) {
        builder = builder.dns_resolver(Arc::new(resolver));
    }
    builder
}

#[derive(Clone)]
pub struct EngineHandle {
    cmd_tx: mpsc::Sender<Cmd>,
    shared: Option<Arc<EngineShared>>,
}

impl EngineHandle {
    pub fn start(cfg: &crate::model::config::Config, evt_tx: mpsc::Sender<Evt>) -> EngineHandle {
        let pool = Arc::new(libtorrent::proxy::ClientPool::new(base_client_builder));
        let (listener, listener6, mut startup_warnings) = bind_bt_listener(cfg.bt_listen_port);
        let actual_port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
        let (seed, mut blacklist_warnings) = load_blacklist_seed();
        startup_warnings.append(&mut blacklist_warnings);
        let bt_udp_std = bind_bt_udp(actual_port);
        let bt_udp6_std = libtorrent::utp_hub::bind_udp_v6_only(actual_port);
        let udp_gate = libtorrent::utp_hub::UtpGate::from_std_dual(bt_udp_std, bt_udp6_std);
        let (dht_fwd_tx, dht_fwd_rx) =
            std::sync::mpsc::channel::<(Vec<u8>, std::net::SocketAddr)>();
        let (dht, mut dht_warnings) = if cfg.bt_use_dht && !cfg.bt_anonymous_mode {
            match udp_gate.as_ref() {
                Some(gate) => {
                    let (dht_out, dht_local) = gate.relay_channel();
                    crate::bt::dht::DhtHandle::start_shared(
                        cfg.dht_entries.clone(),
                        actual_port,
                        dht_fwd_rx,
                        crate::bt::dht::UdpOut::Relay(dht_out.clone(), dht_local),
                        Some(crate::bt::dht::UdpOut::Relay(dht_out, dht_local)),
                    )
                }
                None => {
                    startup_warnings.push("uTP/DHT 共享 UDP 通道建立失败，DHT 独立绑定".into());
                    crate::bt::dht::DhtHandle::start(cfg.dht_entries.clone(), actual_port)
                }
            }
        } else {
            (None, Vec::new())
        };
        startup_warnings.append(&mut dht_warnings);
        let dht_probe_entries = cfg.dht_entries.clone();
        let probe_tx = evt_tx.clone();
        std::thread::spawn(move || {
            for w in crate::bt::dht::unresolvable_entry_warnings(&dht_probe_entries) {
                let _ = probe_tx.blocking_send(Evt::Toast(w));
            }
        });
        let lsd = if cfg.bt_use_lsd && !cfg.bt_anonymous_mode {
            crate::bt::lsd::LsdHandle::start(actual_port)
        } else {
            None
        };
        nat::spawn(cfg, actual_port, evt_tx.clone());
        let throttle_dl = Arc::new(throttle::Throttle::new(cfg.global_max_download_speed));
        let throttle_ul = Arc::new(throttle::Throttle::new(cfg.global_max_upload_speed));
        let upload_read_permits =
            Arc::new(tokio::sync::Semaphore::new(cfg.upload_read_concurrency));
        let ban_sink: Option<libtorrent::engine::BanSink> = crate::model::config::ezr_dir()
            .map(|d| d.join("blacklist.yaml"))
            .map(|path| {
                Arc::new(move |ip: IpAddr, reason: &str, expires_at: Option<u64>| {
                    crate::model::blacklist::record_with(&path, ip, reason, expires_at)
                }) as libtorrent::engine::BanSink
            });
        let bt = Arc::new(libtorrent::engine::BtShared::new(
            Arc::clone(&pool),
            throttle_dl,
            throttle_ul,
            seed,
            ban_sink,
            upload_read_permits,
            listener,
            listener6,
            udp_gate,
            Some(dht_fwd_tx),
            dht.clone(),
            lsd.clone(),
        ));
        let _ = bt.utp_hub(None);
        let shared = Arc::new(EngineShared {
            pool,
            http_dl: Arc::new(limiter::Limiter::new(
                (cfg.global_max_download_speed > 0).then_some(cfg.global_max_download_speed),
            )),
            host_limits: Arc::new(hosts::HostLimits::default()),
            bt,
            dht,
            lsd,
        });
        let handle_shared = Arc::clone(&shared);
        let (cmd_tx, cmd_rx) = mpsc::channel::<Cmd>(64);
        tokio::spawn(main_loop(shared, cmd_rx, evt_tx.clone()));
        if !startup_warnings.is_empty() {
            let msg = startup_warnings.join("；");
            tokio::spawn(async move {
                let _ = evt_tx.send(Evt::Toast(format!("⚠ {msg}"))).await;
            });
        }
        EngineHandle {
            cmd_tx,
            shared: Some(handle_shared),
        }
    }

    pub async fn send(&self, cmd: Cmd) {
        let _ = self.cmd_tx.send(cmd).await;
    }

    #[cfg(test)]
    pub(crate) fn from_sender(cmd_tx: mpsc::Sender<Cmd>) -> EngineHandle {
        EngineHandle {
            cmd_tx,
            shared: None,
        }
    }

    pub fn listen_port(&self) -> u16 {
        self.shared
            .as_ref()
            .map(|s| {
                s.bt.bt_listener()
                    .local_addr()
                    .map(|a| a.port())
                    .unwrap_or(0)
            })
            .unwrap_or(0)
    }

    pub(crate) fn dht(&self) -> Option<crate::bt::dht::DhtHandle> {
        self.shared.as_ref().and_then(|s| s.dht.clone())
    }

    pub(crate) fn lsd(&self) -> Option<crate::bt::lsd::LsdHandle> {
        self.shared.as_ref().and_then(|s| s.lsd.clone())
    }
}

/// uTP/DHT 共享 UDP socket：优先与 TCP 监听同端口（libtorrent 单口多路复用），
/// 失败回退随机口（入站 uTP 可达性退化为口不可广播，出站会话不受影响）。
fn bind_bt_udp(port: u16) -> std::net::UdpSocket {
    match std::net::UdpSocket::bind(("0.0.0.0", port)) {
        Ok(s) => s,
        Err(_) => match std::net::UdpSocket::bind(("0.0.0.0", 0)) {
            Ok(s) => s,
            Err(_) => std::net::UdpSocket::bind(("127.0.0.1", 0)).expect("uTP UDP socket 绑定失败"),
        },
    }
}

fn bind_bt_listener(
    port: u16,
) -> (
    std::net::TcpListener,
    Option<std::net::TcpListener>,
    Vec<String>,
) {
    let addr = format!("0.0.0.0:{port}");
    let (v4, warnings) = match std::net::TcpListener::bind(&addr) {
        Ok(l) => (l, Vec::new()),
        Err(_) if port == 0 => (
            std::net::TcpListener::bind("0.0.0.0:0").expect("BT 随机监听端口绑定失败"),
            Vec::new(),
        ),
        Err(_) => match std::net::TcpListener::bind("0.0.0.0:0") {
            Ok(l) => (
                l,
                vec![format!("BT 监听端口 {port} 被占用，已回退随机端口")],
            ),
            Err(e) => {
                panic!("BT 监听端口绑定失败：{e}")
            }
        },
    };
    let v6 = v4
        .local_addr()
        .ok()
        .and_then(|a| libtorrent::listen::bind_tcp_v6_only(a.port()));
    (v4, v6, warnings)
}

fn load_blacklist_seed() -> (
    std::collections::HashMap<IpAddr, Option<std::time::Instant>>,
    Vec<String>,
) {
    let Some(dir) = crate::model::config::ezr_dir() else {
        return (std::collections::HashMap::new(), Vec::new());
    };
    if !dir.exists() {
        let _ = std::fs::create_dir_all(&dir);
    }
    let path = dir.join("blacklist.yaml");
    let (entries, warn) = crate::model::blacklist::load(&path);
    let mut warnings = Vec::new();
    if let Some(w) = warn {
        warnings.push(w);
    }
    let now_unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let seed = entries
        .iter()
        .filter_map(|e| {
            let ip = e.ip.parse::<IpAddr>().ok()?;
            match e.expires_at {
                None => Some((ip, None)),
                Some(until_unix) => {
                    if until_unix <= now_unix {
                        return None;
                    }
                    let delta = until_unix.saturating_sub(now_unix);
                    Some((
                        ip,
                        Some(std::time::Instant::now() + std::time::Duration::from_secs(delta)),
                    ))
                }
            }
        })
        .collect();
    (seed, warnings)
}

async fn main_loop(
    shared: Arc<EngineShared>,
    mut cmd_rx: mpsc::Receiver<Cmd>,
    evt_tx: mpsc::Sender<Evt>,
) {
    let mut tasks: HashMap<u32, mpsc::Sender<TaskCmd>> = HashMap::new();
    let mut bt_tasks: HashMap<u32, mpsc::Sender<crate::bt::BtTaskCmd>> = HashMap::new();
    while let Some(cmd) = cmd_rx.recv().await {
        if handle_cmd(&mut tasks, &mut bt_tasks, cmd, &shared, &evt_tx).await {
            break;
        }
    }
}

async fn handle_cmd(
    tasks: &mut HashMap<u32, mpsc::Sender<TaskCmd>>,
    bt_tasks: &mut HashMap<u32, mpsc::Sender<crate::bt::BtTaskCmd>>,
    cmd: Cmd,
    shared: &Arc<EngineShared>,
    evt_tx: &mpsc::Sender<Evt>,
) -> bool {
    match cmd {
        Cmd::Start { spec } => {
            start_task(tasks, spec, shared, evt_tx);
            false
        }
        Cmd::Pause { id } => {
            pause_task(tasks, id).await;
            false
        }
        Cmd::Cancel { id } => {
            cancel_task(tasks, id, evt_tx).await;
            false
        }
        Cmd::Verify { spec } => {
            spawn_verify(spec, evt_tx);
            false
        }
        Cmd::Reconfigure {
            id,
            concurrency,
            endpoint,
            max_download_speed,
        } => {
            let endpoint = match &endpoint {
                Some(ep) if !endpoint_valid(ep) => {
                    let tx = evt_tx.clone();
                    let url = ep.url.clone();
                    tokio::spawn(async move {
                        let _ = tx
                            .send(Evt::Toast(format!(
                                "⚠ 配置的代理地址无效（{url}），已按直连处理"
                            )))
                            .await;
                    });
                    None
                }
                other => other.clone(),
            };
            reconfigure_task(tasks, id, concurrency, endpoint, max_download_speed).await;
            false
        }
        Cmd::StartBt { spec } => {
            start_bt_task(bt_tasks, *spec, shared.clone(), evt_tx.clone());
            false
        }
        Cmd::ReconfigureBt {
            id,
            concurrency,
            files,
            proxy_endpoint,
            max_download_speed,
            max_upload_speed,
            sequential,
        } => bt_send(
            bt_tasks,
            id,
            crate::bt::BtTaskCmd::Reconfigure {
                concurrency,
                files,
                proxy_endpoint,
                max_download_speed,
                max_upload_speed,
                sequential,
            },
        ),
        Cmd::PauseBt { id } => bt_send(bt_tasks, id, crate::bt::BtTaskCmd::Pause),
        Cmd::CancelBt { id } => bt_send(bt_tasks, id, crate::bt::BtTaskCmd::Cancel),
        Cmd::StopSeed { id } => bt_send(bt_tasks, id, crate::bt::BtTaskCmd::StopSeed),
        Cmd::BtUpdateTrackers { id, trackers } => {
            bt_send(bt_tasks, id, crate::bt::BtTaskCmd::UpdateTrackers(trackers));
            false
        }
        Cmd::BtSeedPeers { id, peers } => {
            bt_send(bt_tasks, id, crate::bt::BtTaskCmd::SeedPeers(peers));
            false
        }
        Cmd::BtDisconnect { id, conn } => {
            bt_send(bt_tasks, id, crate::bt::BtTaskCmd::Disconnect(conn));
            false
        }
        Cmd::ApplyGlobals {
            max_download_speed,
            max_upload_speed,
        } => {
            shared.bt.dl_throttle().set_rate(max_download_speed);
            shared.bt.ul_throttle().set_rate(max_upload_speed);
            shared
                .http_dl()
                .set((max_download_speed > 0).then_some(max_download_speed));
            false
        }
        Cmd::Shutdown => {
            shutdown_all(tasks).await;
            shutdown_all_bt(bt_tasks).await;
            true
        }
    }
}

fn join_panic_reason(payload: Box<dyn std::any::Any + Send>) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "引擎任务 panic".to_string())
}

fn start_bt_task(
    bt_tasks: &mut HashMap<u32, mpsc::Sender<crate::bt::BtTaskCmd>>,
    spec: supervisor::BtSpec,
    shared: Arc<EngineShared>,
    evt_tx: mpsc::Sender<Evt>,
) {
    let (tx, rx) = mpsc::channel::<crate::bt::BtTaskCmd>(8);
    let id = spec.id;
    bt_tasks.insert(id, tx);
    let fail_tx = evt_tx.clone();
    let (bt_evt_tx, bt_evt_rx) = mpsc::channel::<libtorrent::engine::BtEvt>(64);
    tokio::spawn(bt_evt_relay(bt_evt_rx, evt_tx));
    tokio::spawn(async move {
        let task = tokio::spawn(crate::bt::engine::run(
            spec,
            Arc::clone(&shared.bt),
            rx,
            bt_evt_tx,
        ));
        if let Err(join_err) = task.await {
            let reason = if join_err.is_panic() {
                format!("引擎内部错误：{}", join_panic_reason(join_err.into_panic()))
            } else {
                "引擎任务中止".to_string()
            };
            let _ = fail_tx
                .send(Evt::BtFailed {
                    id,
                    kind: crate::model::FailKind::Fatal,
                    reason,
                })
                .await;
        }
    });
}

/// BT 引擎事件桥：libtorrent::engine::BtEvt → 应用 Evt 的单点映射。
/// 引擎下沉协议库后不再感知应用事件词汇；映射保序（relay 单消费逐条转发）。
async fn bt_evt_relay(
    mut rx: mpsc::Receiver<libtorrent::engine::BtEvt>,
    evt_tx: mpsc::Sender<Evt>,
) {
    while let Some(e) = rx.recv().await {
        let _ = evt_tx.send(map_bt_evt(e)).await;
    }
}

fn map_bt_evt(e: libtorrent::engine::BtEvt) -> Evt {
    match e {
        libtorrent::engine::BtEvt::Toast(m) => Evt::Toast(m),
        libtorrent::engine::BtEvt::BtPeers {
            id,
            complete,
            incomplete,
        } => Evt::BtPeers {
            id,
            complete,
            incomplete,
        },
        libtorrent::engine::BtEvt::BtConns {
            id,
            conns,
            availability,
        } => Evt::BtConns {
            id,
            conns,
            availability,
        },
        libtorrent::engine::BtEvt::BtProgress {
            id,
            downloaded,
            done_blocks,
            partial_blocks,
            active_blocks,
            uploaded,
            file_bytes,
        } => Evt::BtProgress {
            id,
            downloaded,
            done_blocks,
            partial_blocks,
            active_blocks,
            uploaded,
            file_bytes,
        },
        libtorrent::engine::BtEvt::BtDone { id, total } => Evt::BtDone { id, total },
        libtorrent::engine::BtEvt::BtTrackers {
            id,
            url,
            working,
            peers,
            seeds,
            next_in_secs,
        } => Evt::BtTrackers {
            id,
            url,
            working,
            peers,
            seeds,
            next_in_secs,
        },
        libtorrent::engine::BtEvt::BtStopped {
            id,
            downloaded,
            done_pieces,
            partial_pieces,
            file_bytes,
        } => Evt::BtStopped {
            id,
            downloaded,
            done_pieces,
            partial_pieces,
            file_bytes,
        },
        libtorrent::engine::BtEvt::BtFailed { id, kind, reason } => {
            Evt::BtFailed { id, kind, reason }
        }
        libtorrent::engine::BtEvt::BtVerified {
            id,
            ok,
            total,
            seeding,
        } => Evt::BtVerified {
            id,
            ok,
            total,
            seeding,
        },
    }
}

fn bt_send(
    bt_tasks: &mut HashMap<u32, mpsc::Sender<crate::bt::BtTaskCmd>>,
    id: u32,
    cmd: crate::bt::BtTaskCmd,
) -> bool {
    if let Some(tx) = bt_tasks.get(&id) {
        let _ = tx.try_send(cmd);
    }
    false
}

fn start_task(
    tasks: &mut HashMap<u32, mpsc::Sender<TaskCmd>>,
    mut spec: supervisor::TaskSpec,
    shared: &Arc<EngineShared>,
    evt_tx: &mpsc::Sender<Evt>,
) {
    if spec
        .proxy_endpoint
        .as_ref()
        .is_some_and(|ep| !endpoint_valid(ep))
    {
        let url = spec
            .proxy_endpoint
            .as_ref()
            .map(|ep| ep.url.clone())
            .unwrap_or_default();
        spec.proxy_endpoint = None;
        let tx = evt_tx.clone();
        tokio::spawn(async move {
            let _ = tx
                .send(Evt::Toast(format!(
                    "⚠ 配置的代理地址无效（{url}），已按直连处理"
                )))
                .await;
        });
    }
    let (tx, rx) = mpsc::channel::<TaskCmd>(8);
    tasks.insert(spec.id, tx.clone());
    tokio::spawn(supervisor::run(spec, shared.clone(), rx, evt_tx.clone()));
}

async fn pause_task(tasks: &HashMap<u32, mpsc::Sender<TaskCmd>>, id: u32) {
    if let Some(h) = tasks.get(&id) {
        let _ = h.send(TaskCmd::Pause).await;
    }
}

async fn reconfigure_task(
    tasks: &HashMap<u32, mpsc::Sender<TaskCmd>>,
    id: u32,
    concurrency: usize,
    endpoint: Option<crate::model::ProxyEndpoint>,
    max_download_speed: u64,
) {
    if let Some(h) = tasks.get(&id) {
        let _ = h
            .send(TaskCmd::Reconfigure {
                concurrency,
                endpoint,
                max_download_speed,
            })
            .await;
    }
}

async fn cancel_task(
    tasks: &mut HashMap<u32, mpsc::Sender<TaskCmd>>,
    id: u32,
    evt_tx: &mpsc::Sender<Evt>,
) {
    match tasks.remove(&id) {
        Some(h) => {
            if h.send(TaskCmd::Cancel).await.is_err() {
                let _ = evt_tx.send(Evt::Cancelled { id }).await;
            }
        }
        None => {
            let _ = evt_tx.send(Evt::Cancelled { id }).await;
        }
    }
}

fn spawn_verify(spec: supervisor::VerifySpec, evt_tx: &mpsc::Sender<Evt>) {
    let tx = evt_tx.clone();
    tokio::spawn(async move {
        supervisor::verify(spec, tx).await;
    });
}

async fn shutdown_all(tasks: &mut HashMap<u32, mpsc::Sender<TaskCmd>>) {
    for (_, h) in tasks.drain() {
        let _ = h.send(TaskCmd::Cancel).await;
    }
}

async fn shutdown_all_bt(bt_tasks: &mut HashMap<u32, mpsc::Sender<crate::bt::BtTaskCmd>>) {
    for (_, h) in bt_tasks.drain() {
        let _ = h.send(crate::bt::BtTaskCmd::Cancel).await;
    }
}

#[cfg(test)]
pub(crate) fn engine_bt_shared_with_dl_rate(rate: u64) -> Arc<libtorrent::engine::BtShared> {
    Arc::new(libtorrent::engine::BtShared::new(
        Arc::new(libtorrent::proxy::ClientPool::new(|| {
            reqwest::Client::builder().no_proxy()
        })),
        Arc::new(throttle::Throttle::new(rate)),
        Arc::new(throttle::Throttle::new(0)),
        std::collections::HashMap::new(),
        None,
        Arc::new(tokio::sync::Semaphore::new(
            crate::model::config::DEFAULT_UPLOAD_READ_CONCURRENCY,
        )),
        test_listener(),
        None,
        libtorrent::utp_hub::UtpGate::from_std(
            std::net::UdpSocket::bind("127.0.0.1:0").expect("测试 UDP 绑定失败"),
        ),
        None,
        None,
        None,
    ))
}

#[cfg(test)]
pub(crate) fn bt_shared_for_tests() -> Arc<libtorrent::engine::BtShared> {
    Arc::new(libtorrent::engine::BtShared::new(
        Arc::new(libtorrent::proxy::ClientPool::new(|| {
            reqwest::Client::builder().no_proxy()
        })),
        Arc::new(throttle::Throttle::new(0)),
        Arc::new(throttle::Throttle::new(0)),
        std::collections::HashMap::new(),
        None,
        Arc::new(tokio::sync::Semaphore::new(
            crate::model::config::DEFAULT_UPLOAD_READ_CONCURRENCY,
        )),
        test_listener(),
        None,
        libtorrent::utp_hub::UtpGate::from_std(
            std::net::UdpSocket::bind("127.0.0.1:0").expect("测试 UDP 绑定失败"),
        ),
        None,
        None,
        None,
    ))
}

#[cfg(test)]
pub(crate) fn shared_for_tests() -> Arc<EngineShared> {
    let pool = Arc::new(libtorrent::proxy::ClientPool::new(base_client_builder));
    let v4_listener = test_listener();
    let v6_listener = v4_listener
        .local_addr()
        .ok()
        .and_then(|a| libtorrent::listen::bind_tcp_v6_only(a.port()));
    let bt = Arc::new(libtorrent::engine::BtShared::new(
        Arc::clone(&pool),
        Arc::new(throttle::Throttle::new(0)),
        Arc::new(throttle::Throttle::new(0)),
        std::collections::HashMap::new(),
        None,
        Arc::new(tokio::sync::Semaphore::new(
            crate::model::config::DEFAULT_UPLOAD_READ_CONCURRENCY,
        )),
        v4_listener,
        v6_listener,
        libtorrent::utp_hub::UtpGate::from_std(
            std::net::UdpSocket::bind("127.0.0.1:0").expect("测试 UDP 绑定失败"),
        ),
        None,
        None,
        None,
    ));
    Arc::new(EngineShared {
        pool,
        http_dl: Arc::new(limiter::Limiter::new(None)),
        host_limits: Arc::new(hosts::HostLimits::default()),
        bt,
        dht: None,
        lsd: None,
    })
}

#[cfg(test)]
fn test_listener() -> std::net::TcpListener {
    std::net::TcpListener::bind("127.0.0.1:0").expect("测试监听端口绑定失败")
}

#[cfg(test)]
mod listener_tests {
    use super::*;

    #[test]
    fn bind_bt_listener_random_when_unconfigured() {
        let (l, _v6, warns) = bind_bt_listener(0);
        assert!(warns.is_empty());
        assert_ne!(l.local_addr().unwrap().port(), 0, "随机绑定得实际端口");
    }

    #[test]
    fn bind_bt_listener_dual_stack_same_port() {
        let (v4, v6, warns) = bind_bt_listener(0);
        assert!(warns.is_empty());
        let p4 = v4.local_addr().expect("v4 本地").port();
        let v6 = v6.expect("双栈默认含 v6 TCP 监听");
        assert!(v6.local_addr().expect("v6 本地").is_ipv6());
        assert_eq!(v6.local_addr().expect("v6 本地").port(), p4);
    }

    #[test]
    fn bind_bt_listener_configured_port_binds() {
        let probe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        let (l, _, warns) = bind_bt_listener(port);
        assert!(warns.is_empty(), "可用端口直接绑定无警告");
        assert_eq!(l.local_addr().unwrap().port(), port);
    }

    #[test]
    fn bind_bt_listener_occupied_falls_back_with_warning() {
        let holder = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = holder.local_addr().unwrap().port();
        let (l, _, warns) = bind_bt_listener(port);
        assert_eq!(warns.len(), 1, "占用回退必须给启动警告");
        assert!(
            warns[0].contains(&port.to_string()),
            "警告含端口: {:?}",
            warns
        );
        assert_ne!(l.local_addr().unwrap().port(), port, "回退随机端口");
    }
}

#[cfg(test)]
mod main_loop_tests {
    use super::*;

    fn shared_free() -> EngineShared {
        EngineShared {
            pool: Arc::new(libtorrent::proxy::ClientPool::new(|| {
                reqwest::Client::builder().no_proxy()
            })),
            http_dl: Arc::new(limiter::Limiter::new(None)),
            host_limits: Arc::new(hosts::HostLimits::default()),
            bt: bt_shared_for_tests(),
            dht: None,
            lsd: None,
        }
    }

    fn spec_bogus(id: u32) -> supervisor::TaskSpec {
        supervisor::TaskSpec {
            id,
            url: "http://127.0.0.1:1/ezr-ml.bin".to_string(),
            save_dir: crate::model::testenv::uniq_tmp_dir("ezr-ml")
                .to_string_lossy()
                .into_owned(),
            name: format!("ezr-ml-{id}.bin"),
            concurrency: 2,
            min_split: 256 * 1024,
            protocol: crate::model::Protocol::Http,
            expected_algo: None,
            expected_value: None,
            sidecar: None,
            sidecar_path: None,
            keep_name: false,
            resume_orphan: false,
            added_at: 0,
            proxy_endpoint: None,
            cookies: String::new(),
            progress_tick_ms: 100,
            sidecar_flush_secs: 2,
            task_max_download_speed: 0,
        }
    }

    #[tokio::test]
    async fn reconfigure_unknown_id_is_noop() {
        let mut tasks: HashMap<u32, mpsc::Sender<TaskCmd>> = HashMap::new();
        let mut bt_tasks: HashMap<u32, mpsc::Sender<crate::bt::BtTaskCmd>> = HashMap::new();
        let shared = Arc::new(shared_free());
        let (tx, _rx) = mpsc::channel::<Evt>(8);
        let exited = handle_cmd(
            &mut tasks,
            &mut bt_tasks,
            Cmd::Reconfigure {
                id: 999,
                concurrency: 4,
                endpoint: None,
                max_download_speed: 0,
            },
            &shared,
            &tx,
        )
        .await;
        assert!(!exited, "Reconfigure 不退出主循环");
    }

    #[tokio::test]
    async fn reconfigure_invalid_endpoint_falls_back_to_direct() {
        let mut tasks: HashMap<u32, mpsc::Sender<TaskCmd>> = HashMap::new();
        let mut bt_tasks: HashMap<u32, mpsc::Sender<crate::bt::BtTaskCmd>> = HashMap::new();
        let shared = Arc::new(shared_free());
        let (tx, mut rx) = mpsc::channel::<Evt>(8);
        let (ttx, mut trx) = mpsc::channel::<TaskCmd>(8);
        tasks.insert(7u32, ttx);
        let exited = handle_cmd(
            &mut tasks,
            &mut bt_tasks,
            Cmd::Reconfigure {
                id: 7,
                concurrency: 2,
                endpoint: Some(crate::model::ProxyEndpoint {
                    url: ":://bad".to_string(),
                    kind: crate::model::config::ProxyKind::Http,
                    username: None,
                    password: None,
                }),
                max_download_speed: 0,
            },
            &shared,
            &tx,
        )
        .await;
        assert!(!exited);
        match trx.recv().await {
            Some(TaskCmd::Reconfigure {
                concurrency,
                endpoint,
                ..
            }) => {
                assert_eq!(concurrency, 2);
                assert!(endpoint.is_none(), "非法端点按直连转发");
            }
            other => panic!("应转发 Reconfigure：{other:?}"),
        }
        let mut warned = false;
        while let Ok(Some(ev)) =
            tokio::time::timeout(std::time::Duration::from_millis(100), rx.recv()).await
        {
            if let Evt::Toast(m) = ev {
                if m.contains("代理地址无效") {
                    warned = true;
                }
            }
        }
        assert!(warned, "应 toast 代理地址无效");
    }

    #[tokio::test]
    async fn cancel_unknown_id_reports_cancelled() {
        let (evt_tx, mut evt_rx) = mpsc::channel::<Evt>(8);
        let mut tasks = HashMap::new();
        cancel_task(&mut tasks, 7, &evt_tx).await;
        assert!(matches!(evt_rx.recv().await, Some(Evt::Cancelled { id }) if id == 7));
        assert!(tasks.is_empty());
    }

    #[tokio::test]
    async fn cancel_dead_handle_reports_cancelled() {
        let (evt_tx, mut evt_rx) = mpsc::channel::<Evt>(8);
        let mut tasks = HashMap::new();
        let (h, rx) = mpsc::channel::<TaskCmd>(1);
        tasks.insert(3u32, h);
        drop(rx);
        cancel_task(&mut tasks, 3, &evt_tx).await;
        assert!(matches!(evt_rx.recv().await, Some(Evt::Cancelled { id }) if id == 3));
    }

    #[tokio::test]
    async fn cancel_live_handle_forwards_without_event() {
        let (evt_tx, mut evt_rx) = mpsc::channel::<Evt>(8);
        let mut tasks = HashMap::new();
        let (h, mut rx) = mpsc::channel::<TaskCmd>(1);
        tasks.insert(5u32, h);
        cancel_task(&mut tasks, 5, &evt_tx).await;
        assert_eq!(rx.recv().await, Some(TaskCmd::Cancel));
        assert!(evt_rx.try_recv().is_err());
        assert!(tasks.is_empty());
    }

    #[tokio::test]
    async fn pause_forwards_only_to_live_handle() {
        let mut tasks = HashMap::new();
        let (h, mut rx) = mpsc::channel::<TaskCmd>(1);
        tasks.insert(9u32, h);
        pause_task(&tasks, 9).await;
        assert_eq!(rx.recv().await, Some(TaskCmd::Pause));
        pause_task(&tasks, 404).await;
        assert!(rx.try_recv().is_err());
    }

    #[tokio::test]
    async fn shutdown_all_drains_and_broadcasts_cancel() {
        let mut tasks = HashMap::new();
        let (h1, mut r1) = mpsc::channel::<TaskCmd>(1);
        let (h2, mut r2) = mpsc::channel::<TaskCmd>(1);
        tasks.insert(1u32, h1);
        tasks.insert(2u32, h2);
        shutdown_all(&mut tasks).await;
        assert_eq!(r1.recv().await, Some(TaskCmd::Cancel));
        assert_eq!(r2.recv().await, Some(TaskCmd::Cancel));
        assert!(tasks.is_empty());
    }

    #[tokio::test]
    async fn handle_cmd_dispatches_and_shutdown_reports_exit() {
        let shared = Arc::new(shared_free());
        let (evt_tx, mut evt_rx) = mpsc::channel::<Evt>(64);
        let mut tasks = HashMap::new();
        let mut bt_tasks: HashMap<u32, mpsc::Sender<crate::bt::BtTaskCmd>> = HashMap::new();

        assert!(
            !handle_cmd(
                &mut tasks,
                &mut bt_tasks,
                Cmd::Start {
                    spec: spec_bogus(11)
                },
                &shared,
                &evt_tx
            )
            .await
        );
        assert!(tasks.contains_key(&11));

        assert!(
            !handle_cmd(
                &mut tasks,
                &mut bt_tasks,
                Cmd::Pause { id: 11 },
                &shared,
                &evt_tx
            )
            .await
        );
        assert!(
            !handle_cmd(
                &mut tasks,
                &mut bt_tasks,
                Cmd::Cancel { id: 999 },
                &shared,
                &evt_tx
            )
            .await
        );
        assert!(matches!(evt_rx.recv().await, Some(Evt::Cancelled { id }) if id == 999));
        let vspec = supervisor::VerifySpec {
            id: 11,
            path: "/nonexistent/a.downloading".to_string(),
            final_path: "/nonexistent/a.bin".to_string(),
            sidecar_path: "/nonexistent/a.sidecar".to_string(),
            algo: "MD5",
            expected: "d41d8cd98f00b204e9800998ecf8427e".to_string(),
        };
        assert!(
            !handle_cmd(
                &mut tasks,
                &mut bt_tasks,
                Cmd::Verify { spec: vspec },
                &shared,
                &evt_tx
            )
            .await
        );

        assert!(handle_cmd(&mut tasks, &mut bt_tasks, Cmd::Shutdown, &shared, &evt_tx).await);
        assert!(tasks.is_empty());
    }
}

#[cfg(test)]
mod supervisor_tests {
    use super::*;

    #[test]
    fn join_panic_reason_extracts_str_string_and_fallback() {
        assert_eq!(
            join_panic_reason(Box::new("字面量 panic")),
            "字面量 panic",
            "&str 载荷原样提取"
        );
        assert_eq!(
            join_panic_reason(Box::new(String::from("拥有串 panic"))),
            "拥有串 panic",
            "String 载荷原样提取"
        );
        assert_eq!(
            join_panic_reason(Box::new(42u32)),
            "引擎任务 panic",
            "未知载荷回退口径文案"
        );
    }

    #[tokio::test]
    async fn start_bt_task_registers_sender_and_engine_stops_cleanly() {
        let shared = shared_for_tests();
        let (evt_tx, mut evt_rx) = tokio::sync::mpsc::channel::<Evt>(256);
        let mut bt_tasks: HashMap<u32, mpsc::Sender<crate::bt::BtTaskCmd>> = HashMap::new();
        let save_dir = crate::model::testenv::uniq_tmp_dir("ezr-sbt-clean");
        let data = vec![0u8; 64 * 1024];
        let meta = crate::bt::engine::make_meta(&data, 32 * 1024, "udp://127.0.0.1:1/announce");
        let spec = supervisor::BtSpec {
            id: 901,
            source: "t.torrent".into(),
            meta,
            save_dir: save_dir.to_string_lossy().into_owned(),
            name: "clean.bin".into(),
            files: vec![crate::model::BtFile {
                path: "clean.bin".into(),
                size: data.len() as u64,
                selected: true,
            }],
            trackers: vec!["udp://127.0.0.1:1/announce".into()],
            concurrency: 2,
            proxy_endpoint: None,
            seeding: false,
            recheck_all: false,
            trusted_done: Vec::new(),
            upload_paused: false,
            max_download_speed: 0,
            max_upload_speed: 0,
            tunables: Default::default(),
            sequential: false,
        };
        start_bt_task(&mut bt_tasks, spec, shared, evt_tx);
        assert!(bt_tasks.contains_key(&901), "start_bt_task 必须登记发送端");
        if let Some(tx) = bt_tasks.get(&901) {
            let _ = tx.send(crate::bt::BtTaskCmd::Cancel).await;
        }
        tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
        while let Ok(evt) = evt_rx.try_recv() {
            assert!(
                !matches!(evt, Evt::BtFailed { .. }),
                "干净退出不得报 BtFailed: {evt:?}"
            );
        }
    }
}

#[cfg(test)]
mod apply_globals_tests {
    use super::*;

    #[tokio::test]
    async fn apply_globals_retargets_rates() {
        let shared = Arc::new(EngineShared::for_test());
        let mut tasks = HashMap::new();
        let mut bt_tasks = HashMap::new();
        let (tx, _rx) = mpsc::channel(8);
        let again = handle_cmd(
            &mut tasks,
            &mut bt_tasks,
            Cmd::ApplyGlobals {
                max_download_speed: 1024,
                max_upload_speed: 512,
            },
            &shared,
            &tx,
        )
        .await;
        assert!(!again, "ApplyGlobals 不退出主循环");
        tokio::time::timeout(
            std::time::Duration::from_millis(150),
            shared.bt.dl_throttle().acquire(10_000_000),
        )
        .await
        .expect_err("限速 1024 B/s 生效（10MB 不应在 150ms 内取完）");
        shared.bt.dl_throttle().set_rate(0);
        let start = std::time::Instant::now();
        shared.bt.dl_throttle().acquire(10_000_000).await;
        assert!(
            start.elapsed().as_millis() < 100,
            "set_rate(0) 即时（不限速）"
        );
    }
}

#[cfg(test)]
mod http_version_tests {
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

    use super::*;

    /// 测试 TLS 服务器：内嵌自签证书（CN=localhost / SAN IP:127.0.0.1），
    /// ALPN 提案由调用方指定（h2-only / http/1.1-only 双形态）。
    fn test_tls_acceptor(alpn: &[u8]) -> tokio_rustls::TlsAcceptor {
        let cert =
            rustls::pki_types::CertificateDer::from(include_bytes!("certs/server.der").to_vec());
        let key = rustls::pki_types::PrivatePkcs8KeyDer::from(
            include_bytes!("certs/server-key.der").to_vec(),
        );
        let mut cfg = rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(vec![cert], key.into())
            .expect("测试证书非法");
        cfg.alpn_protocols = vec![alpn.to_vec()];
        tokio_rustls::TlsAcceptor::from(Arc::new(cfg))
    }

    fn alpn_test_client() -> reqwest::Client {
        // base_client_builder 本体：http 版本策略必须由它决定，测试侧只追加
        // 证书豁免（自签证书不在信任链内，与本测试断言的 ALPN 行为正交）。
        base_client_builder()
            .danger_accept_invalid_certs(true)
            .build()
            .expect("client 构建失败")
    }

    /// MDM download.rs `.http1_only()` 对齐（D95 完全移植漏项补齐）：
    /// HTTPS 上 reqwest 默认 ALPN 会协商出 HTTP/2，全部并发 Range 请求多路复用
    /// 进同一条 TCP 连接——单拥塞窗口 + 服务器单连接限速桶，多连接吞吐优势消失。
    /// 客户端必须只在 http/1.1 上说话：h2-only 服务器必须协商失败。
    #[tokio::test]
    async fn https_client_rejects_h2_only_server() {
        let acceptor = test_tls_acceptor(b"h2");
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .expect("bind");
        let port = listener.local_addr().expect("addr").port();

        let server = tokio::spawn(async move {
            let (sock, _) = listener.accept().await.expect("accept");
            acceptor.accept(sock).await.is_ok() // 握手成功 = 客户端接受了 h2 —— 违反 http1_only
        });

        let client = alpn_test_client();
        let attempt = tokio::time::timeout(
            std::time::Duration::from_secs(15),
            client.get(format!("https://127.0.0.1:{port}/")).send(),
        )
        .await;
        let shook = tokio::time::timeout(std::time::Duration::from_secs(15), server)
            .await
            .expect("server 任务不得挂起")
            .expect("server panic");
        assert!(
            !shook,
            "TLS 握手必须在 ALPN 层被拒（客户端不得提案/接受 h2）"
        );
        assert!(
            !matches!(attempt, Ok(Ok(_))),
            "h2-only 服务器上请求必须失败（attempt={attempt:?}）"
        );
    }

    /// 正向：h1-only 服务器上协商与请求必须完好（http1_only 不是禁 HTTPS）。
    #[tokio::test]
    async fn https_client_keeps_http1_with_h1_server() {
        let acceptor = test_tls_acceptor(b"http/1.1");
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .expect("bind");
        let port = listener.local_addr().expect("addr").port();

        let server = tokio::spawn(async move {
            let (sock, _) = listener.accept().await.expect("accept");
            let mut tls = acceptor.accept(sock).await.expect("h1 握手必须成功");
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            loop {
                let n = tls.read(&mut chunk).await.unwrap();
                buf.extend_from_slice(&chunk[..n]);
                if n == 0 || buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
            assert!(
                buf.starts_with(b"GET / HTTP/1.1"),
                "请求行必须是 HTTP/1.1（got={:?}）",
                String::from_utf8_lossy(&buf[..buf.len().min(64)])
            );
            tls.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok")
                .await
                .expect("write");
            let _ = tls.flush().await;
        });

        let client = alpn_test_client();
        let resp = tokio::time::timeout(
            std::time::Duration::from_secs(15),
            client.get(format!("https://127.0.0.1:{port}/")).send(),
        )
        .await
        .expect("h1 请求不得超时")
        .expect("h1-only 服务器必须协商成功");
        assert_eq!(resp.status(), 200);
        let body = resp.text().await.expect("body");
        assert_eq!(body, "ok");
        tokio::time::timeout(std::time::Duration::from_secs(5), server)
            .await
            .expect("server 任务不得挂起")
            .expect("server panic");
    }
}
