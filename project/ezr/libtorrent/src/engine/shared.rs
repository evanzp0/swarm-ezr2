use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Instant;

use crate::model::BtFile;

/// 封禁持久化回执：(ip, reason, expires_at unix 秒)。expires_at None = 永久。
pub type BanSink = Arc<dyn Fn(IpAddr, &str, Option<u64>) + Send + Sync>;
use crate::proxy::{ClientPool, ProxyEndpoint};
use crate::throttle::Throttle;

#[derive(Clone, Debug)]
pub struct BtSpec {
    pub id: u32,
    #[allow(dead_code)]
    pub source: String,
    pub meta: crate::metainfo::TorrentMeta,
    pub save_dir: String,
    pub name: String,
    pub files: Vec<BtFile>,
    pub trackers: Vec<String>,
    pub concurrency: usize,
    pub proxy_endpoint: Option<ProxyEndpoint>,
    pub seeding: bool,
    /// 下载态重启且无 sidecar 但任务声称有进度：启动时对全部 covered piece
    /// 逐块 SHA-1 重校验并重建 sidecar（十轮 BugD，qBt recheck 同源策略）。
    pub recheck_all: bool,
    pub trusted_done: Vec<u32>,
    pub upload_paused: bool,
    pub sequential: bool,
    pub max_download_speed: u64,
    pub max_upload_speed: u64,
    pub tunables: crate::tunables::BtTunables,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BtTaskCmd {
    Pause,
    Cancel,
    StopSeed,
    Disconnect(usize),
    UpdateTrackers(Vec<String>),
    SeedPeers(Vec<crate::tracker::PeerAddr>),
    Reconfigure {
        concurrency: usize,
        files: Vec<BtFile>,
        proxy_endpoint: Option<ProxyEndpoint>,
        max_download_speed: u64,
        max_upload_speed: u64,
        sequential: bool,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct BtConnView {
    pub id: usize,
    pub addr: String,
    pub protocol: String,
    pub down_speed: f64,
    pub cum_down: u64,
    pub up_speed: f64,
    pub cum_up: u64,
    pub client: String,
    pub seeder: bool,
    pub flags: String,
    /// 相关度（FR-02-36：qBt PeerInfo::calcRelevance 同源）=
    /// （对端拥有 ∧ 本端缺失的 piece 数）÷（本端缺失 piece 总数）；
    /// 本端无缺失（做种/已完成下载）时恒 0。
    pub relevance: f64,
}

#[derive(Debug)]
pub enum BtEvt {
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
        kind: crate::error::FailKind,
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

pub struct BtShared {
    pool: Arc<ClientPool>,
    throttle_dl: Arc<Throttle>,
    throttle_ul: Arc<Throttle>,
    blacklist: std::sync::Mutex<HashMap<IpAddr, Option<Instant>>>,
    ban_sink: Option<BanSink>,
    v2_peers: std::sync::Mutex<HashSet<(IpAddr, u16)>>,
    upload_read_permits: Arc<tokio::sync::Semaphore>,
    bt_listener_std: std::net::TcpListener,
    bt_listener6_std: Option<std::net::TcpListener>,
    bt_listener: std::sync::OnceLock<Arc<tokio::net::TcpListener>>,
    bt_listener6: std::sync::OnceLock<Option<Arc<tokio::net::TcpListener>>>,
    udp_gate: std::sync::Mutex<Option<Arc<crate::utp_hub::UtpGate>>>,
    bt_hub: std::sync::OnceLock<Option<Arc<crate::utp_hub::UtpHub>>>,
    dht_fwd_tx: Option<std::sync::mpsc::Sender<(Vec<u8>, std::net::SocketAddr)>>,
    dht: Option<crate::dht::DhtHandle>,
    lsd: Option<crate::lsd::LsdHandle>,
}

impl BtShared {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        pool: Arc<ClientPool>,
        throttle_dl: Arc<Throttle>,
        throttle_ul: Arc<Throttle>,
        blacklist_seed: HashMap<IpAddr, Option<Instant>>,
        ban_sink: Option<BanSink>,
        upload_read_permits: Arc<tokio::sync::Semaphore>,
        bt_listener_std: std::net::TcpListener,
        bt_listener6_std: Option<std::net::TcpListener>,
        udp_gate: Option<Arc<crate::utp_hub::UtpGate>>,
        dht_fwd_tx: Option<std::sync::mpsc::Sender<(Vec<u8>, std::net::SocketAddr)>>,
        dht: Option<crate::dht::DhtHandle>,
        lsd: Option<crate::lsd::LsdHandle>,
    ) -> Self {
        BtShared {
            pool,
            throttle_dl,
            throttle_ul,
            blacklist: std::sync::Mutex::new(blacklist_seed),
            ban_sink,
            v2_peers: std::sync::Mutex::new(std::collections::HashSet::new()),
            upload_read_permits,
            bt_listener_std,
            bt_listener6_std,
            bt_listener: std::sync::OnceLock::new(),
            bt_listener6: std::sync::OnceLock::new(),
            udp_gate: std::sync::Mutex::new(udp_gate),
            bt_hub: std::sync::OnceLock::new(),
            dht_fwd_tx,
            dht,
            lsd,
        }
    }

    pub fn dl_throttle(&self) -> &Arc<Throttle> {
        &self.throttle_dl
    }

    pub fn ul_throttle(&self) -> &Arc<Throttle> {
        &self.throttle_ul
    }

    /// 进程级 uTP hub：uTP 与 DHT 共享 listen_port 的 UDP socket（libtorrent
    /// 单 socket 多路复用口径），hub 收包后按首字节形态分流——uTP 头形态进
    /// 会话表，其余（KRPC 'd' 等）转发 dht_fwd_tx。proxy 为 Some 时启用
    /// socks5 UDP ASSOCIATE 隧道（libtorrent udp_socket 同策略：uTP/DHT
    /// 无旗标全量透传；首个到达者定隧道，后续调用共享同一隧道）。
    pub fn utp_hub(
        &self,
        proxy: Option<crate::proxy::Socks5Endpoint>,
    ) -> Option<Arc<crate::utp_hub::UtpHub>> {
        self.bt_hub
            .get_or_init(|| {
                let gate = self.udp_gate.lock().ok()?.as_ref()?.clone();
                if let Some(px) = proxy {
                    gate.enable_tunnel(px);
                }
                Some(gate.attach_hub(self.dht_fwd_tx.clone()))
            })
            .clone()
    }

    /// 测试/观测用：uTP/DHT 共享 UDP socket 的实际绑定端口
    ///（生产与 TCP 监听同口；测试环境独立随机口）。
    #[cfg(test)]
    pub fn bt_udp_port(&self) -> u16 {
        self.udp_gate
            .lock()
            .ok()
            .and_then(|g| g.as_ref().and_then(|gate| gate.local_addr()))
            .map(|a| a.port())
            .unwrap_or(0)
    }

    pub fn bt_listener(&self) -> Arc<tokio::net::TcpListener> {
        self.bt_listener
            .get_or_init(|| {
                let std_listener = self
                    .bt_listener_std
                    .try_clone()
                    .expect("BT 监听 socket 克隆失败");
                std_listener
                    .set_nonblocking(true)
                    .expect("BT 监听 socket 设非阻塞失败");
                Arc::new(
                    tokio::net::TcpListener::from_std(std_listener)
                        .expect("BT 监听 socket 注册失败"),
                )
            })
            .clone()
    }

    pub fn bt_listener6(&self) -> Option<Arc<tokio::net::TcpListener>> {
        self.bt_listener6
            .get_or_init(|| {
                self.bt_listener6_std.as_ref().and_then(|std_listener| {
                    let std_listener = std_listener.try_clone().ok()?;
                    std_listener.set_nonblocking(true).ok()?;
                    tokio::net::TcpListener::from_std(std_listener)
                        .ok()
                        .map(Arc::new)
                })
            })
            .clone()
    }

    pub fn blacklist_add(&self, ip: IpAddr) {
        self.blacklist_add_with(ip, "manual");
    }

    pub fn blacklist_add_with(&self, ip: IpAddr, reason: &str) {
        self.blacklist_ban(ip, reason, None);
    }

    /// 限时封禁（反吸血语义）：到期后 is_blacklisted 自purge 解封。
    pub fn blacklist_add_until(&self, ip: IpAddr, reason: &str, until: Instant) {
        self.blacklist_ban(ip, reason, Some(until));
    }

    fn blacklist_ban(&self, ip: IpAddr, reason: &str, until: Option<Instant>) {
        self.blacklist
            .lock()
            .expect("BT 黑名单锁")
            .insert(ip, until);
        if let Some(sink) = &self.ban_sink {
            let expires_unix = until.map(|u| {
                let delta = u.saturating_duration_since(Instant::now());
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs().saturating_add(delta.as_secs()))
                    .unwrap_or(0)
            });
            sink(ip, reason, expires_unix);
        }
    }

    pub fn is_blacklisted(&self, ip: IpAddr) -> bool {
        let mut map = self.blacklist.lock().expect("BT 黑名单锁");
        match map.get(&ip) {
            Some(Some(until)) => {
                if Instant::now() >= *until {
                    map.remove(&ip);
                    false
                } else {
                    true
                }
            }
            Some(None) => true,
            None => false,
        }
    }

    /// BEP-52 升级路径（libtorrent peer_entry.protocol_v2 同源口径）：
    /// 连接层探测到对端声明/使用 v2（reserved[7]&0x10 或以 v2 截断 hash 握手）
    /// 记入 v2 对端集，混合任务对该端点的后续出连升级用 v2 截断 hash 拨号。
    pub fn note_peer_v2(&self, ip: IpAddr, port: u16) {
        self.v2_peers
            .lock()
            .expect("v2 对端集锁")
            .insert((ip, port));
    }

    pub fn peer_supports_v2(&self, ip: IpAddr, port: u16) -> bool {
        self.v2_peers
            .lock()
            .expect("v2 对端集锁")
            .contains(&(ip, port))
    }

    pub fn bt_tracker_client(&self, ep: Option<&ProxyEndpoint>) -> reqwest::Client {
        self.pool.client_for(ep)
    }

    pub fn upload_read_permits(&self) -> Arc<tokio::sync::Semaphore> {
        self.upload_read_permits.clone()
    }

    pub fn dht(&self) -> Option<crate::dht::DhtHandle> {
        self.dht.clone()
    }

    pub fn lsd(&self) -> Option<crate::lsd::LsdHandle> {
        self.lsd.clone()
    }

    #[cfg(test)]
    pub fn for_test() -> BtShared {
        BtShared::new(
            Arc::new(ClientPool::new(|| reqwest::Client::builder().no_proxy())),
            Arc::new(Throttle::new(0)),
            Arc::new(Throttle::new(0)),
            HashMap::new(),
            None,
            Arc::new(tokio::sync::Semaphore::new(128)),
            std::net::TcpListener::bind("127.0.0.1:0").unwrap(),
            None,
            crate::utp_hub::UtpGate::from_std(std::net::UdpSocket::bind("127.0.0.1:0").unwrap()),
            None,
            None,
            None,
        )
    }
}

#[cfg(test)]
pub(crate) fn shared_for_tests() -> Arc<BtShared> {
    let v4_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("测试监听端口绑定失败");
    let v6_listener = v4_listener
        .local_addr()
        .ok()
        .and_then(|a| crate::listen::bind_tcp_v6_only(a.port()));
    Arc::new(BtShared::new(
        Arc::new(ClientPool::new(|| reqwest::Client::builder().no_proxy())),
        Arc::new(Throttle::new(0)),
        Arc::new(Throttle::new(0)),
        HashMap::new(),
        None,
        Arc::new(tokio::sync::Semaphore::new(128)),
        v4_listener,
        v6_listener,
        crate::utp_hub::UtpGate::from_std(
            std::net::UdpSocket::bind("127.0.0.1:0").expect("测试 UDP 绑定失败"),
        ),
        None,
        None,
        None,
    ))
}

#[cfg(test)]
mod ban_expiry_tests {
    use super::*;

    fn ip(v: u8) -> IpAddr {
        std::net::IpAddr::V4(std::net::Ipv4Addr::new(192, 0, 2, v))
    }

    #[tokio::test]
    async fn temporary_ban_blocks_then_expires_and_purges() {
        let shared = BtShared::for_test();
        let a = ip(1);
        shared.blacklist_add_until(
            a,
            "leech",
            Instant::now() + std::time::Duration::from_secs(3600),
        );
        assert!(shared.is_blacklisted(a), "限时封禁窗口内拒绝");
        let b = ip(2);
        shared.blacklist_add_until(b, "leech", Instant::now());
        assert!(!shared.is_blacklisted(b), "已到期的限时封禁即解（自purge）");
        assert!(!shared.is_blacklisted(b), "解封后保持未封状态");
        assert!(shared.is_blacklisted(a), "未到期条目不受其他查询影响");
    }

    #[tokio::test]
    async fn permanent_ban_never_expires() {
        let shared = BtShared::for_test();
        let a = ip(3);
        shared.blacklist_add_with(a, "protocol");
        for _ in 0..3 {
            assert!(shared.is_blacklisted(a), "永久封禁不随查询过期");
        }
        let seed_map: HashMap<IpAddr, Option<Instant>> = [(
            ip(4),
            Some(Instant::now() - std::time::Duration::from_secs(60)),
        )]
        .into_iter()
        .collect();
        let shared2 = BtShared::new(
            Arc::new(ClientPool::new(|| reqwest::Client::builder().no_proxy())),
            Arc::new(Throttle::new(0)),
            Arc::new(Throttle::new(0)),
            seed_map,
            None,
            Arc::new(tokio::sync::Semaphore::new(128)),
            std::net::TcpListener::bind("127.0.0.1:0").unwrap(),
            None,
            crate::utp_hub::UtpGate::from_std(std::net::UdpSocket::bind("127.0.0.1:0").unwrap()),
            None,
            None,
            None,
        );
        assert!(
            !shared2.is_blacklisted(ip(4)),
            "种子载入已过期条目 = 未封禁"
        );
    }

    #[tokio::test]
    async fn ban_sink_receives_expiry_unix_timestamp() {
        let got: std::sync::Arc<std::sync::Mutex<Vec<(IpAddr, String, Option<u64>)>>> =
            std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink_clone = std::sync::Arc::clone(&got);
        let sink: BanSink = Arc::new(move |ip, reason, expires| {
            sink_clone
                .lock()
                .unwrap()
                .push((ip, reason.to_string(), expires));
        });
        let shared = BtShared::new(
            Arc::new(ClientPool::new(|| reqwest::Client::builder().no_proxy())),
            Arc::new(Throttle::new(0)),
            Arc::new(Throttle::new(0)),
            HashMap::new(),
            Some(sink),
            Arc::new(tokio::sync::Semaphore::new(128)),
            std::net::TcpListener::bind("127.0.0.1:0").unwrap(),
            None,
            crate::utp_hub::UtpGate::from_std(std::net::UdpSocket::bind("127.0.0.1:0").unwrap()),
            None,
            None,
            None,
        );
        let a = ip(5);
        shared.blacklist_add_until(
            a,
            "leech",
            Instant::now() + std::time::Duration::from_secs(600),
        );
        shared.blacklist_add_with(ip(6), "protocol");
        let calls = got.lock().unwrap();
        assert_eq!(calls.len(), 2, "两类封禁都经 sink 落盘");
        assert_eq!(calls[0].1, "leech");
        assert!(calls[0].2.is_some(), "限时封禁带过期 unix 时间戳");
        assert_eq!(calls[1].1, "protocol");
        assert_eq!(calls[1].2, None, "永久封禁无过期时间戳");
    }
}
