use std::collections::HashMap;
use std::future::Future;
use std::pin::pin;
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use reqwest::Response;
use tokio::sync::{mpsc, watch, Notify};
use tokio::task::JoinSet;

use super::super::dns::BuiltinResolver;
use super::super::error::EngineFailure;
use super::super::fault::{self, Error as Fault};
use super::super::hosts::HostLimits;
use super::super::limiter::Limiter;
use super::super::{ConnActivity, ConnView, Evt, TaskCmd, TaskSpec};
use super::{emit, Flow};
use crate::engine::planner::{self, Planner, WorkerId};
use crate::model::sidecar::{Sidecar, SidecarSegment, SidecarValidators};
use crate::model::ProxyEndpoint;

mod flow;
mod headers;
mod pace;
mod stop;
mod validate;
mod worker;
mod writer;

use flow::*;
use headers::*;
#[cfg(test)]
pub(crate) use headers::{cookie_header_value, parse_content_range};
use pace::*;
use stop::*;
use validate::*;
use worker::*;
use writer::*;

const SYNC_BYTES_MAX: u64 = 64 << 20;
const SYNC_BYTES_MIN: u64 = 1 << 20;
const SYNC_EVERY: Duration = Duration::from_secs(30);
const FIRST_SYNC_RATE: u64 = 150 << 20;
const REROUTE_GUARD: Duration = Duration::from_secs(15);

type SharedEndpoint = Arc<Option<ProxyEndpoint>>;

const BATCH: usize = 256 * 1024;
const WRITE_MAX: usize = 4 << 20;
const SPARE_MAX: usize = WRITE_MAX / BATCH;
const FLUSH_EVERY: Duration = Duration::from_secs(1);
const HOLD_MAX: u64 = 256 << 20;
const VERIFY_OVERLAP: u64 = 64;
const DISK_HELD: Duration = Duration::from_millis(50);
const BEST_AFTER: Duration = Duration::from_millis(100);
const LINK_WINDOW: Duration = Duration::from_secs(1);
const SHED_GRACE: Duration = Duration::from_secs(2);
const SHED_RATIO: u64 = 4;
const SHED_LEFT: Duration = Duration::from_secs(2);
const DIGEST_WAIT: Duration = Duration::from_secs(10);
const POOL_IDLE: Duration = Duration::from_secs(15);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);

const USER_AGENT: &str = concat!("ezr/", env!("CARGO_PKG_VERSION"));

struct Hub {
    id: u32,
    url: String,
    name: String,
    host: Option<String>,
    sc_path: String,
    save_dir: String,
    size: u64,
    file: Arc<std::fs::File>,
    direct: reqwest::Client,
    cookies: String,
    shared: Arc<super::super::EngineShared>,
    planner: Mutex<Option<Planner>>,
    validators: Mutex<Validators>,
    conns: Mutex<Vec<ConnView>>,
    conn_span: Mutex<HashMap<WorkerId, u64>>,
    conn_bytes: Mutex<HashMap<WorkerId, u64>>,
    held: AtomicU64,
    received: AtomicU64,
    best_speed: AtomicU64,
    link: Mutex<LinkMeter>,
    disk_held: Mutex<Option<Instant>>,
    digest_learned: Notify,
    ranges: AtomicU8,
    advertised: bool,
    web_page_ok: bool,
    probe_etag: Option<String>,
    probe_lm: Option<String>,
    task_dl: Arc<Limiter>,
    global_dl: Arc<Limiter>,
    host_limits: Arc<HostLimits>,
    ep: watch::Receiver<Arc<Option<ProxyEndpoint>>>,
    quota: watch::Receiver<usize>,
    evt: mpsc::Sender<Evt>,
    expected: Option<crate::model::Checksum>,
    sidecar_task: crate::model::sidecar::SidecarTask,
    content_type: Option<String>,
    single_pos: AtomicU64,
    rerouted_at: Mutex<Option<Instant>>,
}

impl Hub {
    fn client(&self) -> reqwest::Client {
        let mut ep_rx = self.ep.clone();
        let ep = (*ep_rx.borrow_and_update()).clone();
        match ep.as_ref() {
            Some(ep) => self.shared.client_for(Some(ep)),
            None => self.direct.clone(),
        }
    }

    fn quota_now(&self) -> usize {
        let mut quota_rx = self.quota.clone();
        let q = *quota_rx.borrow_and_update();
        q.clamp(1, 128)
    }

    fn ep_snapshot(&self) -> SharedEndpoint {
        let mut ep_rx = self.ep.clone();
        let ep = (*ep_rx.borrow_and_update()).clone();
        ep
    }

    fn ep_wake_receiver(&self) -> watch::Receiver<SharedEndpoint> {
        let mut rx = self.ep.clone();
        rx.borrow_and_update();
        rx
    }

    fn mark_reroute(&self) {
        *self.rerouted_at.lock().expect("reroute 锁") = Some(Instant::now());
    }

    fn reroute_guard_hot(&self) -> bool {
        self.rerouted_at
            .lock()
            .expect("reroute 锁")
            .is_some_and(|t| t.elapsed() < REROUTE_GUARD)
    }

    fn with_planner<T>(&self, f: impl FnOnce(&mut Planner) -> T) -> T {
        f(self
            .planner
            .lock()
            .expect("planner 锁")
            .as_mut()
            .expect("planner 在连接运行期必须存在"))
    }

    fn conn(&self, id: WorkerId, f: impl FnOnce(&mut ConnView)) {
        let mut v = self.conns.lock().expect("conns 锁");
        let i = match v.iter().position(|c| c.id as u32 == id) {
            Some(i) => i,
            None => {
                v.push(ConnView {
                    id: id as usize,
                    block: 0,
                    start: 0,
                    end: 0,
                    done: 0,
                    activity: ConnActivity::Connecting,
                });
                v.len() - 1
            }
        };
        f(&mut v[i]);
    }

    fn drop_conn(&self, id: WorkerId) {
        self.conn_span.lock().expect("span 锁").remove(&id);
        self.conns
            .lock()
            .expect("conns 锁")
            .retain(|c| c.id as u32 != id);
    }

    fn conn_bytes_of(&self, id: WorkerId) -> u64 {
        self.conn_bytes
            .lock()
            .expect("bytes 锁")
            .get(&id)
            .copied()
            .unwrap_or(0)
    }

    async fn learn_ranges(&self, yes: bool) -> bool {
        let v = if yes {
            fault::RANGES_YES
        } else {
            fault::RANGES_NO
        };
        let learned = self
            .ranges
            .compare_exchange(fault::RANGES_UNKNOWN, v, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok();
        if learned && !yes {
            let _ = emit(
                &self.evt,
                Evt::Probed {
                    id: self.id,
                    name: self.name.clone(),
                    total: self.size,
                    resumable: false,
                    etag: self.probe_etag.clone(),
                    last_modified: self.probe_lm.clone(),
                    dynamic: true,
                },
            )
            .await;
            let _ = emit(
                &self.evt,
                Evt::Toast(format!("⚠ 服务器不支持断点续传，单线程下载: {}", self.name)),
            )
            .await;
        }
        learned
    }

    fn sidecar_snapshot(&self) -> Sidecar {
        let tiles = self
            .planner
            .lock()
            .expect("planner 锁")
            .as_ref()
            .map(Planner::save)
            .unwrap_or_default();
        let segments: Vec<SidecarSegment> =
            tiles.iter().map(|t| (t.start, t.cursor, t.end)).collect();
        let v = self.validators.lock().expect("validators 锁");
        Sidecar::build(
            SidecarValidators {
                etag: v.etag.clone(),
                etag_host: v.etag_host.clone(),
                last_modified: v.last_modified.clone(),
                digests: v.digests.clone(),
                by_digest: v.by_digest,
            },
            self.size,
            &segments,
            self.content_type.clone(),
            self.expected.as_ref(),
            self.sidecar_task.clone(),
        )
    }
}

fn error_chain(h: &Arc<reqwest::Error>) -> String {
    let mut msg = h.to_string();
    let mut src = std::error::Error::source(h.as_ref());
    while let Some(s) = src {
        msg.push_str(&format!(": {s}"));
        src = s.source();
    }
    fault::strip_os_error_code(&msg)
}

fn http_failure(h: &Arc<reqwest::Error>) -> EngineFailure {
    if h.is_timeout() {
        EngineFailure::network("连接超时")
    } else if h.is_connect() {
        EngineFailure::network(format!("连接失败（{}）", error_chain(h)))
    } else if h.is_body() || h.is_decode() {
        EngineFailure::network(format!("传输中断（{}）", error_chain(h)))
    } else if h.is_redirect() {
        EngineFailure::fatal("重定向次数超限")
    } else {
        EngineFailure::network(format!("网络错误（{}）", error_chain(h)))
    }
}

fn to_failure(e: &Fault) -> EngineFailure {
    match e {
        Fault::Http(h) => http_failure(h),
        Fault::Status(s) => EngineFailure::http(s.as_u16(), None),
        Fault::Throttled(s, after) => {
            EngineFailure::http(s.as_u16(), after.map(|d| d.as_secs_f64()))
        }
        Fault::FileChanged => EngineFailure::fatal("文件在服务器上已变化"),
        Fault::NoRanges => EngineFailure::fatal("服务器不支持断点续传"),
        Fault::BadRange(what) => EngineFailure::network(format!("服务器发送了异常区间（{what}）")),
        Fault::BadState(what) => EngineFailure::fatal(format!("无法续传：{what}")),
        Fault::ShortBody => EngineFailure::network("传输中断（连接在段完成前关闭）"),
        Fault::Io(e) => EngineFailure::fatal(format!("磁盘写入失败（{e}）")),
        Fault::DiskFull => EngineFailure::fatal("磁盘已满"),
        Fault::DriveGone => EngineFailure::fatal("目标盘已被移除"),
        Fault::DestinationUnavailable(p) => {
            EngineFailure::fatal(format!("目标目录不可用（{}）", p.display()))
        }
        Fault::NoSpace { needed, free } => {
            EngineFailure::fatal(format!("磁盘空间不足（需要 {needed} B，剩余 {free} B）"))
        }
        Fault::TooBigForDrive { size, file_system } => {
            EngineFailure::fatal(format!("{size} B 超出 {file_system} 文件系统单文件上限"))
        }
        Fault::Cancelled => EngineFailure::fatal("已取消"),
        Fault::GotWebPage => EngineFailure::fatal("服务器返回了网页而非文件（链接可能已失效）"),
        Fault::RangesUnavailable => EngineFailure::network("服务器未发送所请求的区间（Range）"),
        Fault::LinkExpired => EngineFailure::fatal("下载链接已失效"),
        Fault::BotCheck => EngineFailure::fatal("站点机器人检查拒绝下载"),
        Fault::ChecksumMismatch(algo) => EngineFailure::fatal(format!("校验失败（{algo}）")),
        Fault::Net { kind, cause } => match kind {
            fault::NetKind::Tls => EngineFailure::fatal(format!("HTTPS 证书校验失败（{cause}）")),
            fault::NetKind::Connect => EngineFailure::network(format!("连接失败（{cause}）")),
            fault::NetKind::Timeout => EngineFailure::network("连接超时"),
            fault::NetKind::Lost => EngineFailure::network(format!("传输中断（{cause}）")),
        },
        Fault::SlowConnection => EngineFailure::network("连接过慢，已剔除重连"),
    }
}

fn direct_client(url: &str) -> Option<reqwest::Client> {
    let parsed: url::Url = url.parse().ok()?;
    let port = parsed.port_or_known_default()?;
    let resolver = BuiltinResolver::try_system(port, Some(CONNECT_TIMEOUT)).ok()?;
    let builder = super::super::base_client_builder()
        .dns_resolver(Arc::new(resolver))
        .pool_idle_timeout(POOL_IDLE)
        .pool_max_idle_per_host(8);
    builder.build().ok()
}

async fn first_try<T, F, Fut>(stop: &StopTok, mut attempt: F) -> Result<(T, Duration), Fault>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, Fault>>,
{
    let mut failures = 0u32;
    loop {
        let asked = Instant::now();
        let out = match cancellable(stop, attempt()).await {
            Err(e) => return Err(e),
            Ok(out) => out,
        };
        match out {
            Ok(got) => return Ok((got, asked.elapsed())),
            Err(e) => {
                if !retryable(&e, failures) {
                    return Err(e);
                }
                failures += 1;
                retry_sleep(stop, failures, &e).await?;
            }
        }
    }
}

fn retryable(e: &Fault, failures: u32) -> bool {
    e.transient() && failures < fault::MAX_RETRIES
}

async fn retry_sleep(stop: &StopTok, failures: u32, e: &Fault) -> Result<(), Fault> {
    if let Some(delay) = fault::retry_wait(failures, e) {
        cancellable(stop, tokio::time::sleep(delay)).await?;
    }
    Ok(())
}

#[derive(Clone)]
struct Tuners {
    quota_tx: watch::Sender<usize>,
    ep_tx: watch::Sender<SharedEndpoint>,
    task_dl: Arc<Limiter>,
}

impl Tuners {
    fn apply(&self, concurrency: usize, endpoint: Option<ProxyEndpoint>, max_speed: u64) {
        let _ = self.quota_tx.send(concurrency.clamp(1, 128));
        let _ = self.ep_tx.send(Arc::new(endpoint));
        self.task_dl.set((max_speed > 0).then_some(max_speed));
    }
}

enum ProbeGate {
    Interrupted,
    Failed(Fault),
}

async fn probe_with_cmds(
    fut: impl Future<Output = Result<((Response, SharedEndpoint), Duration), Fault>>,
    cmd_rx: &mut mpsc::Receiver<TaskCmd>,
    tuners: &Tuners,
    task_stop: &StopTok,
) -> Result<((Response, SharedEndpoint), Duration), ProbeGate> {
    let mut fut = pin!(fut);
    loop {
        tokio::select! {
            r = &mut fut => return match r {
                Ok(got) => Ok(got),
                Err(e) => Err(ProbeGate::Failed(e)),
            },
            cmd = cmd_rx.recv() => match cmd {
                Some(TaskCmd::Reconfigure { concurrency, endpoint, max_download_speed }) => {
                    tuners.apply(concurrency, endpoint, max_download_speed);
                }
                _ => {
                    task_stop.cancel();
                    return Err(ProbeGate::Interrupted);
                }
            },
        }
    }
}

struct SegOut {
    result: Result<(), Fault>,
    stopped: Option<bool>,
}

fn sync_bytes(size: u64) -> u64 {
    (size / 16).clamp(SYNC_BYTES_MIN, SYNC_BYTES_MAX)
}

struct Synced {
    at: Instant,
    bytes: u64,
    took: Duration,
    covered: u64,
}

impl Synced {
    fn new(bytes: u64) -> Self {
        Synced {
            at: Instant::now(),
            bytes,
            took: Duration::ZERO,
            covered: 0,
        }
    }

    fn due(&self, bytes: u64, size: u64, room: u64) -> bool {
        let new = bytes.saturating_sub(self.bytes);
        (new >= sync_bytes(size) || self.at.elapsed() >= SYNC_EVERY) && self.fits(new, room)
    }

    fn fits(&self, new: u64, room: u64) -> bool {
        let lasts = room as f64 * self.at.elapsed().as_secs_f64() / new.max(1) as f64;
        room > 0 && self.expected(new).as_secs_f64() <= lasts * 0.75
    }

    fn expected(&self, new: u64) -> Duration {
        if self.took.is_zero() || self.covered == 0 {
            return self.took + Duration::from_secs_f64(new as f64 / FIRST_SYNC_RATE as f64);
        }
        self.took.mul_f64(new as f64 / self.covered as f64)
    }
}

async fn save_sidecar(hub: &Hub, sc: &Sidecar) -> std::io::Result<()> {
    let file = hub.file.clone();
    let path = hub.sc_path.clone();
    let sc = sc.clone();
    tokio::task::spawn_blocking(move || file.sync_data().and_then(|()| Sidecar::save(&sc, &path)))
        .await
        .expect("sidecar writer panicked")
}

async fn save_state(hub: &Hub, saved: &mut Option<Sidecar>, synced: &mut Synced, force: bool) {
    {
        let p = hub.planner.lock().expect("planner 锁");
        if p.is_none() {
            return;
        }
    }
    let sc = hub.sidecar_snapshot();
    let bytes: u64 = sc.downloaded;
    let room = HOLD_MAX.saturating_sub(hub.held.load(Ordering::Relaxed));
    let meta_changed = saved
        .as_ref()
        .is_none_or(|s| s.validators != sc.validators || s.content_type != sc.content_type);
    let due = force || synced.due(bytes, hub.size, room);
    if !due {
        if meta_changed {
            let _ = Sidecar::save(&sc, &hub.sc_path);
            *saved = Some(sc);
        }
        return;
    }
    let unchanged = saved.as_ref().is_some_and(|s| {
        s.segments == sc.segments && !meta_changed && std::path::Path::new(&hub.sc_path).exists()
    });
    if unchanged {
        *synced = Synced::new(bytes);
        return;
    }
    if bytes <= saved.as_ref().map_or(0, |s| s.downloaded) {
        let began = Instant::now();
        let _ = Sidecar::save(&sc, &hub.sc_path);
        *saved = Some(sc);
        if synced.covered == 0 {
            synced.took = synced.took.max(began.elapsed());
        }
        return;
    }
    let began = Instant::now();
    let written = save_sidecar(hub, &sc).await;
    if written.is_ok() {
        *saved = Some(sc);
    }
    *synced = Synced {
        at: Instant::now(),
        bytes,
        took: if force {
            Duration::ZERO
        } else {
            began.elapsed()
        },
        covered: bytes.saturating_sub(synced.bytes),
    };
}

async fn segmented(
    hub: Arc<Hub>,
    first: Option<(Response, SharedEndpoint)>,
    task_stop: StopTok,
    net_stop: StopTok,
    cmd_rx: &mut mpsc::Receiver<TaskCmd>,
    tuners: Tuners,
    progress_tick: Duration,
    save_interval: Duration,
    mut saved: Option<Sidecar>,
) -> SegOut {
    let mut supervise_fut = pin!(supervise(
        hub.clone(),
        first,
        net_stop.clone(),
        task_stop.clone(),
    ));
    let mut stopped: Option<bool> = None;
    let mut progress = tokio::time::interval(progress_tick.max(Duration::from_millis(1)));
    progress.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut synced = Synced::new(saved.as_ref().map_or(0, |s| s.downloaded));
    save_state(&hub, &mut saved, &mut synced, true).await;
    let mut save_at = Instant::now() + save_interval.max(Duration::from_secs(1));
    let result = loop {
        tokio::select! {
            r = &mut supervise_fut => break r,
            cmd = cmd_rx.recv() => match cmd {
                Some(TaskCmd::Reconfigure { concurrency, endpoint, max_download_speed }) => {
                    tuners.apply(concurrency, endpoint, max_download_speed);
                }
                Some(TaskCmd::Pause) => {
                    stopped = Some(false);
                    task_stop.cancel();
                }
                Some(TaskCmd::Cancel) | None => {
                    stopped = Some(true);
                    task_stop.cancel();
                }
            },
            _ = progress.tick() => {
                if !emit(&hub.evt, progress_evt(&hub)).await {
                    stopped = Some(true);
                    task_stop.cancel();
                }
                if Instant::now() >= save_at {
                    save_at = Instant::now() + save_interval.max(Duration::from_secs(1));
                    save_state(&hub, &mut saved, &mut synced, false).await;
                }
            }
        }
    };
    SegOut { result, stopped }
}

fn progress_evt(hub: &Hub) -> Evt {
    let (downloaded, segments) = {
        let p = hub.planner.lock().expect("planner 锁");
        match p.as_ref() {
            Some(p) => {
                let segs: Vec<(u64, u64, u64)> = p
                    .segments()
                    .iter()
                    .map(|s| (s.start, s.cursor, s.reserved.max(s.cursor)))
                    .collect();
                (p.downloaded() + hub.held.load(Ordering::Relaxed), segs)
            }
            None => (0, Vec::new()),
        }
    };
    let conns = hub.conns.lock().expect("conns 锁").clone();
    Evt::Progress {
        id: hub.id,
        downloaded,
        conns,
        segments,
    }
}

async fn supervise(
    hub: Arc<Hub>,
    first: Option<(Response, SharedEndpoint)>,
    net_stop: StopTok,
    task_stop: StopTok,
) -> Result<(), Fault> {
    // 兜底重连的身份必须 ≤ 当前并发配额：worker 失败退出后其 id 回收复用，
    // 否则自增 id 触发 worker 的 id>配额 自检立即自毁，任务无限空转（外网
    // 断连/限流场景实测：全部连接退出后任务无连接无进展直到超时）。
    let mut set: JoinSet<(WorkerId, Result<(), Fault>)> = JoinSet::new();
    let mut free: Vec<WorkerId> = Vec::new();
    let mut next_id: WorkerId = 1;
    if let Some((body, body_ep)) = first {
        hub.with_planner(|p| {
            p.assign(1, None);
        });
        set.spawn(spawn_worker(
            hub.clone(),
            1,
            Some((body, body_ep)),
            net_stop.clone(),
            task_stop.clone(),
        ));
        next_id = 2;
    }
    let host = hub.host.clone().unwrap_or_default();
    let wanted = hub.quota_now() as u32;
    let learned = hub.host_limits.cap(&host);
    let max = learned.map_or(wanted, |c| c.min(wanted));
    let size = hub.with_planner(|p| p.size());
    let max = planner::initial_connections(size, max);
    while next_id <= max && !task_stop.stopped() && !net_stop.stopped() {
        set.spawn(spawn_worker(
            hub.clone(),
            next_id,
            None,
            net_stop.clone(),
            task_stop.clone(),
        ));
        next_id += 1;
    }
    let mut quota_rx = hub.quota.clone();
    let mut last_err = None;
    let mut hot = false;
    loop {
        let quota = hub.quota_now() as u32;
        let learned_cap = hub.host_limits.cap(&host).map_or(quota, |c| c.min(quota));
        let cap = if hot {
            learned_cap
        } else {
            learned_cap.min(planner::initial_connections(size, learned_cap))
        };
        if set.len() < cap as usize && hub.with_planner(|p| p.can_grow()) {
            spawn_up_to(
                &mut set,
                hub.clone(),
                &mut free,
                &mut next_id,
                cap as usize,
                &net_stop,
                &task_stop,
            );
        }
        let joined = tokio::select! {
            j = set.join_next() => match j {
                Some(j) => j,
                None => break,
            },
            _ = quota_rx.changed() => {
                hot = true;
                continue;
            }
        };
        let (id, result) = joined.expect("worker panicked");
        match result {
            Err(e) if e.is_fatal() => {
                stop_connections(&hub, &net_stop, &mut set).await;
                return Err(e);
            }
            Err(e) => {
                free.push(id);
                last_err = Some(e);
            }
            Ok(()) => free.push(id),
        }
        if hub.with_planner(|p| p.is_complete()) {
            stop_connections(&hub, &net_stop, &mut set).await;
            break;
        }
        if set.is_empty() {
            if let Some(e) = last_err.take() {
                return Err(e);
            }
            let quota = hub.quota_now();
            match take_id(&mut free, &mut next_id, quota) {
                Some(id) => {
                    set.spawn(spawn_worker(
                        hub.clone(),
                        id,
                        None,
                        net_stop.clone(),
                        task_stop.clone(),
                    ));
                }
                None => {
                    // 全部已回收身份都超出当前配额且无新额度：等配额热调
                    // （并发提高）或任务停止，空转 spawn 只会立即自毁。
                    tokio::select! {
                        _ = quota_rx.changed() => {
                            hot = true;
                        }
                        _ = stopped(&task_stop) => return Err(Fault::Cancelled),
                    }
                }
            }
        }
    }
    Ok(())
}

/// 包一层把 worker 的身份带回来（退出身份回收复用，见 supervise 注释）。
fn spawn_up_to(
    set: &mut tokio::task::JoinSet<(WorkerId, Result<(), Fault>)>,
    hub: Arc<Hub>,
    free: &mut Vec<WorkerId>,
    next_id: &mut WorkerId,
    cap: usize,
    net_stop: &StopTok,
    task_stop: &StopTok,
) {
    while !task_stop.stopped() && !net_stop.stopped() && set.len() < cap {
        let Some(id) = take_id(free, next_id, cap) else {
            break;
        };
        set.spawn(spawn_worker(
            hub.clone(),
            id,
            None,
            net_stop.clone(),
            task_stop.clone(),
        ));
    }
}

async fn spawn_worker(
    hub: Arc<Hub>,
    id: WorkerId,
    first: Option<(Response, SharedEndpoint)>,
    net_stop: StopTok,
    task_stop: StopTok,
) -> (WorkerId, Result<(), Fault>) {
    let r = worker(hub, id, first, net_stop, task_stop).await;
    (id, r)
}

/// 取下一个 worker 身份：优先复用已退出 worker 的（≤ 配额），否则用新额度。
/// 都不可得（全部回收身份 > 配额且额度耗尽）返回 None。
pub(super) fn take_id(
    free: &mut Vec<WorkerId>,
    next_id: &mut WorkerId,
    quota: usize,
) -> Option<WorkerId> {
    if let Some(pos) = free.iter().position(|&i| (i as usize) <= quota) {
        Some(free.remove(pos))
    } else if (*next_id as usize) <= quota {
        let id = *next_id;
        *next_id += 1;
        Some(id)
    } else {
        None
    }
}

async fn stop_connections(
    hub: &Hub,
    net_stop: &StopTok,
    set: &mut JoinSet<(WorkerId, Result<(), Fault>)>,
) {
    net_stop.cancel();
    while set.join_next().await.is_some() {}
    hub.conns.lock().expect("conns 锁").clear();
    hub.conn_span.lock().expect("span 锁").clear();
}

enum SingleEnd {
    Done(u64),
    Stopped(u64),
    Failed(Fault),
}

async fn single_stream(hub: &Hub, mut body: Response, task_stop: &StopTok, skip: u64) -> SingleEnd {
    hub.conn(1, |c| {
        c.start = 0;
        c.end = hub.size;
        c.done = skip;
        c.activity = ConnActivity::Receiving;
    });
    let expected = body.content_length();
    let mut pos = skip;
    let mut to_skip = skip;
    let mut last_emit = Instant::now();
    loop {
        let next = tokio::select! {
            _ = stopped(task_stop) => return SingleEnd::Stopped(pos),
            n = body.chunk() => n,
        };
        let mut chunk = match next {
            Ok(Some(c)) => c,
            Ok(None) => break,
            Err(e) => return SingleEnd::Failed(Fault::from(e)),
        };
        if to_skip > 0 {
            let k = to_skip.min(chunk.len() as u64) as usize;
            chunk = chunk.slice(k..);
            to_skip -= k as u64;
            if chunk.is_empty() {
                continue;
            }
        }
        let paid = async {
            hub.task_dl.acquire(chunk.len() as u64).await;
            hub.global_dl.acquire(chunk.len() as u64).await;
        };
        tokio::select! {
            _ = stopped(task_stop) => return SingleEnd::Stopped(pos),
            _ = paid => {}
        }
        let (f, at) = (hub.file.clone(), pos);
        let n = chunk.len() as u64;
        if let Err(e) = tokio::task::spawn_blocking(move || write_all_at(&f, at, &chunk))
            .await
            .expect("writer panicked")
        {
            return SingleEnd::Failed(Fault::from(e));
        }
        pos += n;
        hub.single_pos.store(pos, Ordering::Relaxed);
        hub.conn(1, |c| c.done = pos);
        if last_emit.elapsed() >= Duration::from_millis(200) {
            last_emit = Instant::now();
            let conns = hub.conns.lock().expect("conns 锁").clone();
            let _ = emit(
                &hub.evt,
                Evt::Progress {
                    id: hub.id,
                    downloaded: pos,
                    conns,
                    segments: Vec::new(),
                },
            )
            .await;
        }
    }
    if expected.is_some_and(|e| e != pos) {
        return SingleEnd::Failed(Fault::ShortBody);
    }
    hub.drop_conn(1);
    SingleEnd::Done(pos)
}

pub(super) async fn download(
    spec: &TaskSpec,
    shared: &Arc<super::super::EngineShared>,
    cmd_rx: mpsc::Receiver<TaskCmd>,
    evt_tx: &mpsc::Sender<Evt>,
) -> Flow {
    let (quota_tx, quota_rx) = watch::channel(spec.concurrency.clamp(1, 128));
    let (ep_tx, ep_rx) = watch::channel(Arc::new(spec.proxy_endpoint.clone()) as SharedEndpoint);
    let task_dl = Arc::new(Limiter::new(
        (spec.task_max_download_speed > 0).then_some(spec.task_max_download_speed),
    ));
    let mut launch = Launch {
        spec: spec.clone(),
        shared: Arc::clone(shared),
        evt: evt_tx.clone(),
        cmd_rx,
        tuners: Tuners {
            quota_tx,
            ep_tx,
            task_dl,
        },
        task_stop: StopTok::new(),
        net_stop: StopTok::new(),
        quota_rx,
        ep_rx,
        sc_path: String::new(),
    };
    if launch.spec.sidecar.is_some() {
        if let Some(flow) = resume(&mut launch).await {
            return flow;
        }
    }
    fresh(&mut launch).await
}

async fn run_segmented(
    hub: Arc<Hub>,
    launch: &mut Launch,
    first: Option<(Response, SharedEndpoint)>,
    saved: Option<Sidecar>,
) -> SegOut {
    segmented(
        hub,
        first,
        launch.task_stop.clone(),
        launch.net_stop.clone(),
        &mut launch.cmd_rx,
        launch.tuners.clone(),
        Duration::from_millis(launch.spec.progress_tick_ms.max(1)),
        Duration::from_secs(launch.spec.sidecar_flush_secs.max(1)),
        saved,
    )
    .await
}

#[cfg(test)]
mod tests {
    use reqwest::header::{HeaderMap, CONTENT_RANGE, RETRY_AFTER};

    use super::*;
    use crate::engine::planner::SavedSegment;

    fn status(n: u16) -> Fault {
        Fault::Status(reqwest::StatusCode::from_u16(n).expect("status"))
    }

    #[test]
    fn flush_step_scales_with_the_file() {
        assert_eq!(sync_bytes(24 << 20), 3 << 19);
        assert_eq!(sync_bytes(100 << 10), 1 << 20);
        assert_eq!(sync_bytes(10 << 30), 64 << 20);
    }

    #[test]
    fn d100_mapping_families() {
        assert!(to_failure(&status(404)).kind == crate::model::FailKind::Fatal);
        assert!(to_failure(&status(503)).kind == crate::model::FailKind::Transient);
        assert_eq!(
            to_failure(&Fault::FileChanged).kind,
            crate::model::FailKind::Fatal
        );
        assert_eq!(
            to_failure(&Fault::NoRanges).kind,
            crate::model::FailKind::Fatal
        );
        assert_eq!(
            to_failure(&Fault::DiskFull).kind,
            crate::model::FailKind::Fatal
        );
        assert!(to_failure(&Fault::ShortBody).kind == crate::model::FailKind::Transient);
        assert!(to_failure(&Fault::RangesUnavailable).kind == crate::model::FailKind::Transient);
        assert!(to_failure(&Fault::RangesUnavailable)
            .reason
            .contains("Range"));
    }

    #[test]
    fn tiles_from_committed_covers_whole_file() {
        let size = 10_000u64;
        let tiles = vec![
            SavedSegment {
                start: 0,
                cursor: 2_000,
                end: 6_000,
            },
            SavedSegment {
                start: 6_000,
                cursor: 6_000,
                end: 10_000,
            },
        ];
        let mut expect = 0u64;
        for t in &tiles {
            assert_eq!(t.start, expect, "平铺衔接");
            assert!(t.cursor >= t.start && t.cursor <= t.end);
            expect = t.end;
        }
        assert_eq!(expect, size);
    }

    #[test]
    fn validators_if_range_prefers_strong_etag_from_same_host() {
        let v = Validators::from_response(
            Some("\"a\"".into()),
            Some("Mon, 09 Feb 2026 08:00:00 GMT".into()),
            Some("cdn.example"),
        );
        assert_eq!(v.if_range(Some("cdn.example")), Some("\"a\"".into()));
        assert_eq!(
            v.if_range(Some("other.example")),
            Some("Mon, 09 Feb 2026 08:00:00 GMT".into()),
            "他主机不带 etag（per-node 语义）"
        );
        let weak = Validators::from_response(Some("W/\"w\"".into()), Some("LM".into()), None);
        assert_eq!(
            weak.if_range(None),
            Some("LM".into()),
            "弱 etag 不作 If-Range"
        );
    }

    #[test]
    fn same_digest_matches_only_same_kind() {
        let v = Validators {
            digests: vec!["x-oss-hash-crc64ecma=123".into()],
            ..Validators::default()
        };
        assert_eq!(
            v.same_digest(&["x-oss-hash-crc64ecma=123".into()]),
            Some(true)
        );
        assert_eq!(
            v.same_digest(&["x-oss-hash-crc64ecma=999".into()]),
            Some(false)
        );
        assert_eq!(v.same_digest(&["x-goog-hash:crc32c=abc".into()]), None);
    }

    #[test]
    fn shed_bar_and_too_slow_match_mdm() {
        assert_eq!(shed_bar(0, 0, 3), 0);
        assert_eq!(shed_bar(1_000, 0, 3), 1_000, "无链路窗口时单连接最优即门槛");
        assert_eq!(
            shed_bar(1_000, 10_000, 4),
            1_000,
            "链路份额高于单连接最优取最优"
        );
        assert_eq!(shed_bar(1_000, 2_000, 4), 500, "链路份额收窄门槛");
        assert!(
            !too_slow(1_000, Duration::from_secs(1), 10_000, 1 << 20, None),
            "未满 SHED_GRACE 不剔除"
        );
        assert!(
            !too_slow(4_000, Duration::from_secs(5), 10_000, 1 << 20, None),
            "速度 ≥ best/4 不剔除"
        );
        assert!(
            too_slow(1_000, Duration::from_secs(5), 10_000, 1 << 20, None),
            "慢且剩余工作量大"
        );
        assert!(
            !too_slow(1_000, Duration::from_secs(5), 10_000, 1_000, None),
            "剩余工作量 ≤ 2s 不剔除"
        );
        assert!(
            !too_slow(
                1_000,
                Duration::from_secs(5),
                10_000,
                1 << 20,
                Some(Duration::from_millis(100))
            ),
            "盘背锅窗内不剔除"
        );
    }

    #[test]
    fn yardstick_requires_volume_and_time() {
        assert_eq!(yardstick(255 * 1024, Duration::from_secs(1)), None);
        assert_eq!(yardstick(256 * 1024, Duration::from_millis(50)), None);
        assert!(yardstick(256 * 1024, BEST_AFTER).is_some());
    }

    #[test]
    fn parse_content_range_variants() {
        let mut h = HeaderMap::new();
        h.insert(CONTENT_RANGE, "bytes 0-99/1234".parse().unwrap());
        assert_eq!(parse_content_range(&h).unwrap(), (0, 99, Some(1234)));
        h.insert(CONTENT_RANGE, "bytes 5-9/*".parse().unwrap());
        assert_eq!(parse_content_range(&h).unwrap(), (5, 9, None));
        h.insert(CONTENT_RANGE, "garbage".parse().unwrap());
        assert!(parse_content_range(&h).is_err());
    }

    #[test]
    fn retry_after_parses_seconds_only_without_header() {
        let mut h = HeaderMap::new();
        assert_eq!(retry_after_of(&h), None);
        h.insert(RETRY_AFTER, "120".parse().unwrap());
        assert_eq!(retry_after_of(&h), Some(Duration::from_secs(120)));
    }

    #[test]
    fn digests_of_parses_object_store_and_repr_digest_headers() {
        let mut h = HeaderMap::new();
        h.insert("x-oss-hash-crc64ecma", "1234567890".parse().unwrap());
        h.insert(
            "x-linked-etag",
            "\"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\""
                .parse()
                .unwrap(),
        );
        h.insert("x-goog-hash", "crc32c=abc,sha-256=def".parse().unwrap());
        h.insert("repr-digest", "sha-256=:deadbeef:".parse().unwrap());
        let d = digests_of(&h);
        assert!(d.contains(&"x-oss-hash-crc64ecma=1234567890".to_owned()));
        assert!(d
            .iter()
            .any(|s| s.starts_with("x-linked-etag=") && s.ends_with("0123456789abcdef")));
        assert!(d.contains(&"x-goog-hash:crc32c=abc".to_owned()));
        assert!(d.contains(&"x-goog-hash:sha-256=def".to_owned()));
        assert!(d.contains(&"repr-digest:sha-256=deadbeef".to_owned()));
        let mut no = HeaderMap::new();
        no.insert("content-md5", "xyz".parse().unwrap());
        assert!(digests_of(&no).is_empty(), "分片摘要不入 validators");
    }

    #[tokio::test]
    async fn writer_memory_math_matches_mdm() {
        let hub = test_hub();
        let mut w = Writer::new(&hub, 1, 0);
        assert_eq!(w.in_memory(), 0);
        w.buf = Vec::with_capacity(BATCH);
        assert_eq!(w.in_memory(), BATCH as u64);
        w.queue.push_back(vec![0u8; 10]);
        w.queue.push_back(vec![0u8; 20]);
        assert_eq!(w.in_memory(), (2 * BATCH + BATCH) as u64);
        assert_eq!(HOLD_MAX, 256 << 20);
        assert_eq!(WRITE_MAX, 4 << 20);
        assert_eq!(BATCH, 256 * 1024);
        assert_eq!(SPARE_MAX, WRITE_MAX / BATCH);
    }

    fn test_hub() -> Hub {
        Hub {
            id: 1,
            url: "http://127.0.0.1:1/f.bin".into(),
            name: "f.bin".into(),
            host: Some("127.0.0.1".into()),
            sc_path: "/tmp/f.bin.ezr".into(),
            save_dir: "/tmp".into(),
            size: 1024,
            file: Arc::new(std::fs::File::create("/tmp/ezr-wtest-f.bin").unwrap()),
            direct: reqwest::Client::new(),
            cookies: String::new(),
            shared: Arc::new(super::super::super::EngineShared::for_test()),
            planner: Mutex::new(Some(Planner::new(1024, 4096))),
            validators: Mutex::new(Validators::default()),
            conns: Mutex::new(Vec::new()),
            conn_span: Mutex::new(HashMap::new()),
            conn_bytes: Mutex::new(HashMap::new()),
            held: AtomicU64::new(0),
            received: AtomicU64::new(0),
            best_speed: AtomicU64::new(0),
            link: Mutex::new(LinkMeter::default()),
            disk_held: Mutex::new(None),
            digest_learned: Notify::new(),
            single_pos: AtomicU64::new(0),
            ranges: AtomicU8::new(fault::RANGES_UNKNOWN),
            advertised: false,
            web_page_ok: false,
            probe_etag: None,
            probe_lm: None,
            task_dl: Arc::new(Limiter::new(None)),
            global_dl: Arc::new(Limiter::new(None)),
            host_limits: Arc::new(HostLimits::default()),
            ep: watch::channel(Arc::new(None)).1,
            quota: watch::channel(4).1,
            evt: mpsc::channel(4).0,
            expected: None,
            sidecar_task: crate::model::sidecar::SidecarTask {
                id: 1,
                added_at: 0,
                save_dir: "/tmp".into(),
                concurrency: 4,
                protocol: crate::model::Protocol::Http,
            },
            content_type: None,
            rerouted_at: Mutex::new(None),
        }
    }

    #[test]
    fn rate_zero_duration_is_max() {
        assert_eq!(rate(100, Duration::ZERO), u64::MAX);
        assert_eq!(rate(100, Duration::from_secs(1)), 100);
    }

    #[tokio::test(start_paused = true)]
    async fn dkil_first_try_retries_transient_failures_up_to_the_ladder_bound() {
        let stop = StopTok::new();
        let attempts = std::sync::atomic::AtomicU32::new(0);
        let out = first_try(&stop, || {
            let n = attempts.fetch_add(1, Ordering::SeqCst);
            async move {
                if n < fault::MAX_RETRIES {
                    Err(status(500))
                } else {
                    Ok(n + 1)
                }
            }
        })
        .await;
        let (got, _) = out.expect("transient ladder must recover within the bound");
        assert_eq!(got, fault::MAX_RETRIES + 1);
        assert_eq!(attempts.load(Ordering::SeqCst), fault::MAX_RETRIES + 1);
    }

    #[tokio::test(start_paused = true)]
    async fn dkil_first_try_gives_up_right_after_the_ladder_bound() {
        let stop = StopTok::new();
        let attempts = std::sync::atomic::AtomicU32::new(0);
        let out = first_try(&stop, || {
            let n = attempts.fetch_add(1, Ordering::SeqCst);
            async move {
                if n <= fault::MAX_RETRIES {
                    Err(status(500))
                } else {
                    Ok(n + 1)
                }
            }
        })
        .await;
        assert!(
            out.is_err(),
            "one transient failure past the bound must give up"
        );
        assert_eq!(attempts.load(Ordering::SeqCst), fault::MAX_RETRIES + 1);
    }

    #[test]
    fn dkil_direct_client_builds_for_hostname_and_rejects_unparsable_url() {
        assert!(
            direct_client("http://localhost:9/x").is_some(),
            "hostname url must yield the BuiltinResolver direct client"
        );
        assert!(
            direct_client("").is_none(),
            "unparsable url must yield None so callers fall back to shared client"
        );
    }
    #[tokio::test]
    async fn same_file_validators_gate() {
        use reqwest::header::{HeaderMap, HeaderValue, ETAG, LAST_MODIFIED};

        let hub = test_hub();
        let empty = HeaderMap::new();
        assert!(
            validate::same_file(&hub, &empty, Some(hub.size)),
            "无校验器：纯长度门，长度相同即同文件"
        );
        assert!(
            !validate::same_file(&hub, &empty, Some(hub.size - 1)),
            "无校验器：长度不同即不同文件"
        );
        assert!(
            !validate::same_file(&hub, &empty, None),
            "长度未知不冒充同文件"
        );

        let hub = test_hub();
        {
            let mut v = hub.validators.lock().expect("validators 锁");
            v.etag = Some("\"strong-etag\"".into());
        }
        let mut h_etag = HeaderMap::new();
        h_etag.insert(
            ETAG,
            HeaderValue::from_str("\"strong-etag\"").expect("etag 值"),
        );
        assert!(
            validate::same_file(&hub, &h_etag, Some(hub.size)),
            "强 etag 匹配 + 长度相同 → 同文件"
        );
        assert!(
            !validate::same_file(&hub, &h_etag, Some(hub.size - 1)),
            "etag 匹配但长度不同 → 不同文件"
        );
        let mut h_lm = HeaderMap::new();
        h_lm.insert(
            LAST_MODIFIED,
            HeaderValue::from_str("yesterday").expect("lm 值"),
        );
        assert!(
            !validate::same_file(&hub, &h_lm, Some(hub.size)),
            "强 etag 在位时 if_range 走 etag，LM 头不参与"
        );
        let hub = test_hub();
        {
            let mut v = hub.validators.lock().expect("validators 锁");
            v.etag = Some("W/\"weak\"".into());
            v.last_modified = Some("yesterday".into());
        }
        assert!(
            validate::same_file(&hub, &h_lm, Some(hub.size)),
            "弱 etag → if_range 落 LM，LM 匹配即同文件"
        );
    }

    #[test]
    fn retry_after_of_parses_http_date() {
        let mut h = HeaderMap::new();
        let when = std::time::SystemTime::now() + Duration::from_secs(3600);
        h.insert(RETRY_AFTER, httpdate::fmt_http_date(when).parse().unwrap());
        let got = retry_after_of(&h).expect("HTTP-date 应解析为时长");
        assert!(got.as_secs() > 0, "未来时刻应为正时长");
    }

    #[tokio::test(start_paused = true)]
    async fn save_state_meta_only_change_persists_without_due() {
        let mut hub = test_hub();
        hub.sc_path = "/tmp/ezr-save-meta-test.ezr".into();
        let _ = std::fs::remove_file(&hub.sc_path);
        let mut saved: Option<Sidecar> = None;
        let mut synced = Synced::new(0);
        save_state(&hub, &mut saved, &mut synced, false).await;
        assert!(saved.is_some(), "首次调用 saved=None 必须落盘基线");
        let base = Sidecar::load(&hub.sc_path).expect("sidecar 基线文件已写");
        hub.validators.lock().expect("validators 锁").etag = Some("\"etag-v2\"".into());
        let sc2 = hub.sidecar_snapshot();
        assert_ne!(sc2.validators, base.validators, "快照必须反映新 etag");
        save_state(&hub, &mut saved, &mut synced, false).await;
        let after =
            Sidecar::load(&hub.sc_path).expect("非 due 的 validators 单字段变化必须即时持久化");
        assert_eq!(
            after.validators.etag.as_deref(),
            Some("\"etag-v2\""),
            "validators 变化未落盘（461:38/55 判据）"
        );
        hub.content_type = Some("application/x-bittorrent".into());
        let sc3 = hub.sidecar_snapshot();
        assert_ne!(
            sc3.content_type, after.content_type,
            "快照必须反映新 content_type"
        );
        save_state(&hub, &mut saved, &mut synced, false).await;
        let after2 =
            Sidecar::load(&hub.sc_path).expect("非 due 的 content_type 单字段变化必须即时持久化");
        assert_eq!(
            after2.content_type.as_deref(),
            Some("application/x-bittorrent"),
            "content_type 变化未落盘（461:73 判据）"
        );
        let _ = std::fs::remove_file(&hub.sc_path);
    }

    use std::io::Write;

    use super::super::tests::fill;

    fn wk_hub(dir: &std::path::Path, size: u64, min_split: u64) -> Hub {
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(dir.join("f.bin"))
            .expect("wk_hub 文件");
        Hub {
            id: 1,
            url: "http://127.0.0.1:1/f.bin".into(),
            name: "f.bin".into(),
            host: Some("127.0.0.1".into()),
            sc_path: dir.join("f.bin.ezr").to_string_lossy().into_owned(),
            save_dir: dir.to_string_lossy().into_owned(),
            size,
            file: Arc::new(file),
            direct: reqwest::Client::builder().no_proxy().build().unwrap(),
            cookies: String::new(),
            shared: Arc::new(super::super::super::EngineShared::for_test()),
            planner: Mutex::new(Some(Planner::new(size, min_split))),
            validators: Mutex::new(Validators::default()),
            conns: Mutex::new(Vec::new()),
            conn_span: Mutex::new(HashMap::new()),
            conn_bytes: Mutex::new(HashMap::new()),
            held: AtomicU64::new(0),
            received: AtomicU64::new(0),
            best_speed: AtomicU64::new(0),
            link: Mutex::new(LinkMeter::default()),
            disk_held: Mutex::new(None),
            digest_learned: Notify::new(),
            single_pos: AtomicU64::new(0),
            ranges: AtomicU8::new(fault::RANGES_UNKNOWN),
            advertised: false,
            web_page_ok: false,
            probe_etag: None,
            probe_lm: None,
            task_dl: Arc::new(Limiter::new(None)),
            global_dl: Arc::new(Limiter::new(None)),
            host_limits: Arc::new(HostLimits::default()),
            ep: watch::channel(Arc::new(None)).1,
            quota: watch::channel(4).1,
            evt: mpsc::channel(64).0,
            expected: None,
            sidecar_task: crate::model::sidecar::SidecarTask {
                id: 1,
                added_at: 0,
                save_dir: dir.to_string_lossy().into_owned(),
                concurrency: 4,
                protocol: crate::model::Protocol::Http,
            },
            content_type: None,
            rerouted_at: Mutex::new(None),
        }
    }

    fn wk_quota(hub: &mut Hub, n: usize) -> watch::Sender<usize> {
        let (tx, rx) = watch::channel(n);
        hub.quota = rx;
        tx
    }

    fn wk_ep(hub: &mut Hub) -> watch::Sender<SharedEndpoint> {
        let (tx, rx) = watch::channel(Arc::new(None) as SharedEndpoint);
        hub.ep = rx;
        tx
    }

    fn wk_seq_stream(
        w: &mut std::net::TcpStream,
        from: u64,
        to_incl: u64,
        chunk_cap: usize,
        pace_ms: u64,
    ) {
        let mut sbuf = vec![0u8; 8192];
        let mut pos = from;
        while pos <= to_incl {
            let n = (to_incl + 1 - pos).min(chunk_cap as u64) as usize;
            fill(&mut sbuf[..n], pos);
            if w.write_all(&sbuf[..n]).is_err() {
                break;
            }
            pos += n as u64;
            if pace_ms > 0 {
                std::thread::sleep(std::time::Duration::from_millis(pace_ms));
            }
        }
    }

    fn wk_seq_server(specs: &[&str], total: u64) -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let seq_counter = Arc::new(std::sync::atomic::AtomicU32::new(0));
        let specs: Vec<String> = specs.iter().map(|s| s.to_string()).collect();
        std::thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                let seq = seq_counter.fetch_add(1, Ordering::Relaxed) as usize;
                let spec = specs[seq.min(specs.len() - 1)].clone();
                std::thread::spawn(move || {
                    let mut w = conn.try_clone().unwrap();
                    let mut r = std::io::BufReader::new(conn);
                    let Some(range) = crate::tests::support::read_mock_request(&mut r) else {
                        return;
                    };
                    let (start, end) = match range
                        .as_deref()
                        .and_then(|v| v.strip_prefix("bytes="))
                        .and_then(|rv| rv.split_once('-'))
                    {
                        Some((a, b)) => {
                            let s = a.parse::<u64>().unwrap_or(0);
                            let e = b.parse::<u64>().unwrap_or(total - 1).min(total - 1);
                            (s, e)
                        }
                        _ => (0, total - 1),
                    };
                    match spec.as_str() {
                        "429" => {
                            let _ = write!(w, "HTTP/1.1 429 Too Many Requests\r\nRetry-After: 0\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                        }
                        "half" => {
                            let half = start + (end - start).div_ceil(2);
                            let len = half - start;
                            let _ = write!(w, "HTTP/1.1 206 Partial Content\r\nETag: \"mock-{total}\"\r\nLast-Modified: Mon, 09 Feb 2026 08:00:00 GMT\r\nContent-Length: {len}\r\nContent-Range: bytes {start}-{}/{total}\r\nConnection: close\r\n\r\n", half - 1);
                            wk_seq_stream(&mut w, start, half - 1, 8192, 0);
                        }
                        "paced" => {
                            let len = end - start + 1;
                            let _ = write!(w, "HTTP/1.1 206 Partial Content\r\nETag: \"mock-{total}\"\r\nLast-Modified: Mon, 09 Feb 2026 08:00:00 GMT\r\nContent-Length: {len}\r\nContent-Range: bytes {start}-{end}/{total}\r\nConnection: close\r\n\r\n");
                            wk_seq_stream(&mut w, start, end, 8192, 50);
                        }
                        "burstcrawl" => {
                            let len = end - start + 1;
                            let _ = write!(w, "HTTP/1.1 206 Partial Content\r\nETag: \"mock-{total}\"\r\nLast-Modified: Mon, 09 Feb 2026 08:00:00 GMT\r\nContent-Length: {len}\r\nContent-Range: bytes {start}-{end}/{total}\r\nConnection: close\r\n\r\n");
                            let burst_end = (start + 1024 * 1024).min(end + 1);
                            wk_seq_stream(&mut w, start, burst_end - 1, 8192, 0);
                            wk_seq_stream(&mut w, burst_end, end, 1024, 1000);
                        }
                        _ => {
                            let len = end - start + 1;
                            let _ = write!(w, "HTTP/1.1 206 Partial Content\r\nETag: \"mock-{total}\"\r\nLast-Modified: Mon, 09 Feb 2026 08:00:00 GMT\r\nContent-Length: {len}\r\nContent-Range: bytes {start}-{end}/{total}\r\nConnection: close\r\n\r\n");
                            wk_seq_stream(&mut w, start, end, 8192, 0);
                        }
                    }
                });
            }
        });
        format!("http://{addr}/f.bin")
    }

    async fn wk_body(url: &str, from: u64, to: u64) -> Response {
        reqwest::Client::builder()
            .no_proxy()
            .build()
            .unwrap()
            .get(url)
            .header(reqwest::header::RANGE, format!("bytes={from}-{}", to - 1))
            .send()
            .await
            .expect("wk_body 请求")
    }

    fn wk_save(planner: &Mutex<Option<Planner>>) -> Vec<planner::SavedSegment> {
        planner
            .lock()
            .expect("planner 锁")
            .as_ref()
            .expect("planner")
            .save()
    }

    #[tokio::test]
    async fn wk44_worker_net_stop_alone_cancels() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-ns");
        let mut hub = wk_hub(&dir, 1024, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        hub.url = wk_seq_server(&["429"], 1024);
        let net = StopTok::new();
        let task = StopTok::new();
        net.cancel();
        let got = worker(Arc::new(hub), 1, None, net, task).await;
        assert!(
            matches!(got, Err(Fault::Cancelled)),
            "仅 net_stop 取消也必须立即 Cancelled（41:32 ||→&& 判据）: {got:?}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_worker_quota_below_exits_without_work() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-qb");
        let mut hub = wk_hub(&dir, 1024, 4096);
        let _q = wk_quota(&mut hub, 1);
        let _e = wk_ep(&mut hub);
        hub.ranges.store(fault::RANGES_NO, Ordering::SeqCst);
        let got = worker(Arc::new(hub), 2, None, StopTok::new(), StopTok::new()).await;
        assert!(
            matches!(got, Ok(())),
            "id 超配额的空闲 worker 必须 Ok 退出（46:24 >→== 判据）: {got:?}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_worker_quota_equal_keeps_working() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-qe");
        let total: u64 = 1024 * 1024;
        let mut hub = wk_hub(&dir, total, 4096);
        let _q = wk_quota(&mut hub, 2);
        let _e = wk_ep(&mut hub);
        hub.url = wk_seq_server(&["full"], total);
        let id: WorkerId = 2;
        let got = worker(Arc::new(hub), id, None, StopTok::new(), StopTok::new()).await;
        assert!(
            matches!(got, Ok(())),
            "id == 配额边界必须继续干活（46:24 >→>= 判据）: {got:?}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_worker_probe_body_misassigned_range_retries_fresh() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-probe");
        let mut hub = wk_hub(&dir, 1024, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        {
            let mut p = hub.planner.lock().expect("planner 锁");
            *p = Some(
                Planner::resume(
                    1024,
                    4096,
                    &[planner::SavedSegment {
                        start: 0,
                        cursor: 100,
                        end: 1024,
                    }],
                )
                .expect("resume"),
            );
        }
        hub.with_planner(|p| {
            p.assign(1, None);
        });
        let probe_url = wk_seq_server(&["full"], 1024);
        let body = wk_body(&probe_url, 100, 1024).await;
        let hits = Arc::new(std::sync::atomic::AtomicU32::new(0));
        let fail_url = {
            let hits = Arc::clone(&hits);
            let addr = crate::tests::support::stub_serve(move |c, _head| {
                use std::io::Write;
                hits.fetch_add(1, Ordering::Relaxed);
                let _ = c.write_all(b"HTTP/1.1 429 Too Many Requests\r\nRetry-After: 0\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            });
            format!("http://{addr}/f.bin")
        };
        hub.url = fail_url;
        let got = worker(
            Arc::new(hub),
            1,
            Some((body, Arc::new(None))),
            StopTok::new(),
            StopTok::new(),
        )
        .await;
        assert!(
            got.is_err(),
            "探测体错位段必须先报 BadRange 再重试: {got:?}"
        );
        assert_eq!(
            hits.load(Ordering::Relaxed),
            5,
            "BadRange 计一次失败后恰好在 MAX_RETRIES 内退场（78:38 guard 判据）"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_worker_noranges_make_single_or_holds() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-nr");
        let mut hub = wk_hub(&dir, 1024, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        {
            let mut p = hub.planner.lock().expect("planner 锁");
            *p = Some(
                Planner::resume(
                    1024,
                    4096,
                    &[
                        planner::SavedSegment {
                            start: 0,
                            cursor: 0,
                            end: 256,
                        },
                        planner::SavedSegment {
                            start: 256,
                            cursor: 300,
                            end: 512,
                        },
                        planner::SavedSegment {
                            start: 512,
                            cursor: 512,
                            end: 1024,
                        },
                    ],
                )
                .expect("resume"),
            );
        }
        hub.with_planner(|p| {
            p.assign(1, None);
            p.assign(99, None);
        });
        hub.url = super::super::tests::mock_server(1024, vec![("norange".into(), String::new())]);
        let got = worker(Arc::new(hub), 2, None, StopTok::new(), StopTok::new()).await;
        assert!(
            matches!(got, Ok(())),
            "NoRanges 收口在 make_single(1)||holds(1) 成立时必须 Ok（124:65 判据）: {got:?}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_worker_refused_cap_skip_never_learns_host_limit() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-ref");
        let mut hub = wk_hub(&dir, 1024, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        hub.url = wk_seq_server(&["429"], 1024);
        let hub = Arc::new(hub);
        let got = worker(hub.clone(), 1, None, StopTok::new(), StopTok::new()).await;
        assert!(got.is_err(), "孤身 429 耗尽重试梯必须退场: {got:?}");
        assert!(
            hub.host_limits.learned().is_empty(),
            "无他人协同时不得进入 refused 学习面（145:38 >→>= 判据）"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_worker_max_retries_bound_is_exclusive() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-mr");
        let total: u64 = 1024 * 1024;
        let mut hub = wk_hub(&dir, total, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        hub.url = wk_seq_server(&["429", "429", "429", "429", "429", "full"], total);
        let got = worker(Arc::new(hub), 1, None, StopTok::new(), StopTok::new()).await;
        assert!(
            matches!(got, Ok(())),
            "第 5 次失败恰在界内必须继续重试并完成（164:29 >→==/>→>= 判据）: {got:?}"
        );
        let data = std::fs::read(dir.join("f.bin")).unwrap();
        let mut expect = vec![0u8; total as usize];
        fill(&mut expect, 0);
        assert_eq!(data, expect, "重试恢复后文件守恒");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_worker_retry_progress_resets_counter() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-pr");
        let total: u64 = 1024 * 1024;
        let mut hub = wk_hub(&dir, total, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        hub.url = wk_seq_server(&["429", "half", "429", "429", "429", "429", "full"], total);
        let got = worker(Arc::new(hub), 1, None, StopTok::new(), StopTok::new()).await;
        assert!(
            matches!(got, Ok(())),
            "失败间有落盘进展必须重置计数并在界内恢复（159:29 >→< 判据）: {got:?}"
        );
        let data = std::fs::read(dir.join("f.bin")).unwrap();
        let mut expect = vec![0u8; total as usize];
        fill(&mut expect, 0);
        assert_eq!(data, expect, "进展重置后文件守恒");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_worker_retire_reports_ok_when_others_active() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-ret");
        let mut hub = wk_hub(&dir, 1024, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        {
            let mut p = hub.planner.lock().expect("planner 锁");
            *p = Some(
                Planner::resume(
                    1024,
                    4096,
                    &[
                        planner::SavedSegment {
                            start: 0,
                            cursor: 0,
                            end: 256,
                        },
                        planner::SavedSegment {
                            start: 256,
                            cursor: 300,
                            end: 512,
                        },
                        planner::SavedSegment {
                            start: 512,
                            cursor: 512,
                            end: 1024,
                        },
                    ],
                )
                .expect("resume"),
            );
        }
        hub.with_planner(|p| {
            p.assign(1, None);
        });
        hub.url = wk_seq_server(&["429"], 1024);
        hub.host_limits.refused("127.0.0.1", 2);
        hub.host_limits.refused("127.0.0.1", 2);
        let got = worker(Arc::new(hub), 2, None, StopTok::new(), StopTok::new()).await;
        assert!(
            matches!(got, Ok(())),
            "他人仍在场时耗尽重试必须 Ok 收场（165:75 >→< 判据）: {got:?}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    async fn wk_request_canned(
        hub: &mut Hub,
        canned: &'static str,
    ) -> Result<(Response, SharedEndpoint), Fault> {
        let addr = crate::tests::support::stub_serve(move |c, _head| {
            use std::io::Write;
            let _ = c.write_all(canned.as_bytes());
        });
        hub.url = format!("http://{addr}/f.bin");
        request(hub, 0, 100, &StopTok::new()).await
    }

    fn wk_hub_std() -> (Hub, std::path::PathBuf) {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-req");
        let hub = wk_hub(&dir, 100, 4096);
        (hub, dir)
    }

    #[tokio::test]
    async fn wk44_request_web_page_guard_requires_ok_flag() {
        let (mut hub, dir) = wk_hub_std();
        let canned = "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 5\r\nConnection: close\r\n\r\n<html";
        let got = wk_request_canned(&mut hub, canned).await;
        assert!(
            matches!(got, Err(Fault::GotWebPage)),
            "非豁免面网页应答必须 GotWebPage（254:31 delete ! 判据）: {got:?}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_request_unproven_copy_awaits_only_on_200() {
        let (mut hub, dir) = wk_hub_std();
        let _e = wk_ep(&mut hub);
        hub.validators.lock().expect("validators 锁").etag = Some("\"e1\"".into());
        let canned = "HTTP/1.1 206 Partial Content\r\nETag: \"e2\"\r\nx-oss-hash-crc64ecma: 999\r\nContent-Length: 100\r\nContent-Range: bytes 0-99/100\r\nConnection: close\r\n\r\n";
        let began = std::time::Instant::now();
        let got = wk_request_canned(&mut hub, canned).await;
        assert!(
            got.is_ok(),
            "206 且摘要未证实不得等待 digest 学习（257:24 ==→!= 判据）: {got:?}"
        );
        assert!(
            began.elapsed() < std::time::Duration::from_secs(3),
            "206 直判不得引入 DIGEST_WAIT 停等"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_request_per_node_etag_routes_ranges_unavailable() {
        let (mut hub, dir) = wk_hub_std();
        let _e = wk_ep(&mut hub);
        {
            let mut v = hub.validators.lock().expect("validators 锁");
            v.etag = Some("\"e1\"".into());
            v.last_modified = Some("Mon, 09 Feb 2026 08:00:00 GMT".into());
        }
        let canned = "HTTP/1.1 200 OK\r\nETag: \"e2\"\r\nLast-Modified: Mon, 09 Feb 2026 08:00:00 GMT\r\nContent-Length: 100\r\nConnection: close\r\n\r\n";
        let got = wk_request_canned(&mut hub, canned).await;
        assert!(
            matches!(got, Err(Fault::RangesUnavailable)),
            "per-node etag 形态必须归 RangesUnavailable（270:16 判据）: {got:?}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_request_copy_by_digest_routes_ranges_unavailable() {
        let (mut hub, dir) = wk_hub_std();
        let _e = wk_ep(&mut hub);
        {
            let mut v = hub.validators.lock().expect("validators 锁");
            v.etag = Some("\"e1\"".into());
            v.digests = vec!["x-oss-hash-crc64ecma=123".into()];
        }
        let canned = "HTTP/1.1 200 OK\r\nETag: \"e2\"\r\nx-oss-hash-crc64ecma: 123\r\nContent-Length: 100\r\nConnection: close\r\n\r\n";
        let got = wk_request_canned(&mut hub, canned).await;
        assert!(
            matches!(got, Err(Fault::RangesUnavailable)),
            "摘要齐备同值形态必须归 RangesUnavailable（273:16 判据）: {got:?}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_request_ranges_yes_same_file_routes_ranges_unavailable() {
        let (mut hub, dir) = wk_hub_std();
        let _e = wk_ep(&mut hub);
        hub.ranges.store(fault::RANGES_YES, Ordering::SeqCst);
        hub.validators.lock().expect("validators 锁").etag = Some("\"e1\"".into());
        let canned =
            "HTTP/1.1 200 OK\r\nETag: \"e1\"\r\nContent-Length: 100\r\nConnection: close\r\n\r\n";
        let got = wk_request_canned(&mut hub, canned).await;
        assert!(
            matches!(got, Err(Fault::RangesUnavailable)),
            "ranges=YES + same_file 形态必须归 RangesUnavailable（276:16 判据）: {got:?}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_request_other_version_routes_file_changed() {
        let (mut hub, dir) = wk_hub_std();
        let _e = wk_ep(&mut hub);
        hub.validators.lock().expect("validators 锁").digests =
            vec!["x-oss-hash-crc64ecma=123".into()];
        let canned = "HTTP/1.1 200 OK\r\nx-oss-hash-crc64ecma: 999\r\nContent-Length: 100\r\nConnection: close\r\n\r\n";
        let got = wk_request_canned(&mut hub, canned).await;
        assert!(
            matches!(got, Err(Fault::FileChanged)),
            "他版本摘要形态必须归 FileChanged（283:16 判据）: {got:?}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_request_content_range_total_mismatch_is_bad_range() {
        let (mut hub, dir) = wk_hub_std();
        let _e = wk_ep(&mut hub);
        let canned = "HTTP/1.1 206 Partial Content\r\nContent-Length: 100\r\nContent-Range: bytes 0-99/50\r\nConnection: close\r\n\r\n";
        let got = wk_request_canned(&mut hub, canned).await;
        assert!(
            matches!(got, Err(Fault::BadRange(_))),
            "total 与任务尺寸不符必须 BadRange（295:30 ||→&& 判据）: {got:?}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    async fn wk_receive(
        hub: &Hub,
        body: Response,
        from: u64,
        to: u64,
        whole: bool,
    ) -> Result<Received, Fault> {
        receive(
            hub,
            1,
            body,
            Arc::new(None),
            from,
            to,
            0,
            whole,
            &StopTok::new(),
            &StopTok::new(),
        )
        .await
    }

    fn wk_assign(planner: &Mutex<Option<Planner>>, saved: &[(u64, u64, u64)], who: &[WorkerId]) {
        let mut p = planner.lock().expect("planner 锁");
        *p = Some(
            Planner::resume(
                saved.last().expect("非空").2,
                4096,
                &saved
                    .iter()
                    .map(|&(s, c, e)| planner::SavedSegment {
                        start: s,
                        cursor: c,
                        end: e,
                    })
                    .collect::<Vec<_>>(),
            )
            .expect("resume"),
        );
        for w in who {
            p.as_mut().expect("planner 在位").assign(*w, None);
        }
    }

    fn wk_206_server(
        header: &'static str,
        body: impl FnOnce(&mut std::net::TcpStream) + Send + 'static,
    ) -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/f.bin", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            use std::io::Write as _;
            let conn = listener.incoming().next().unwrap().unwrap();
            let mut w = conn.try_clone().unwrap();
            let mut r = std::io::BufReader::new(conn);
            let _ = crate::tests::support::read_mock_request(&mut r);
            let _ = w.write_all(header.as_bytes());
            body(&mut w);
        });
        url
    }

    #[tokio::test]
    async fn wk44_receive_claim_exact_fills_segment_without_absorb() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-rx1");
        let mut hub = wk_hub(&dir, 20, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        wk_assign(&hub.planner, &[(0, 0, 10), (10, 10, 20)], &[1]);
        let url = wk_seq_server(&["full"], 20);
        let body = wk_body(&url, 0, 10).await;
        let got = wk_receive(&hub, body, 0, 10, false).await;
        assert!(
            matches!(got, Ok(Received::Complete(10))),
            "恰满段不得吞并邻段（409:52 &&→|| 判据）"
        );
        assert_eq!(wk_save(&hub.planner).len(), 2, "段边界必须保持");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_receive_whole_absorbs_adjacent_while_reading() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-rx2");
        let mut hub = wk_hub(&dir, 20, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        wk_assign(&hub.planner, &[(0, 0, 10), (10, 10, 20)], &[1]);
        let url = wk_seq_server(&["full"], 20);
        let body = wk_body(&url, 0, 20).await;
        let got = wk_receive(&hub, body, 0, 10, true).await;
        assert!(
            matches!(got, Ok(Received::Complete(20))),
            "整文件面且 ranges≠YES 必须边读边吞并邻段（404:79 !=→== 判据）"
        );
        assert_eq!(wk_save(&hub.planner).len(), 1, "吞并后合为一段");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_receive_noranges_single_keeps_segments_split() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-rx3");
        let mut hub = wk_hub(&dir, 20, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        wk_assign(&hub.planner, &[(0, 0, 10), (10, 10, 20)], &[1]);
        let url = wk_seq_server(&["full"], 20);
        let body = wk_body(&url, 0, 20).await;
        let got = wk_receive(&hub, body, 0, 10, false).await;
        assert!(
            matches!(got, Ok(Received::Complete(10))),
            "分段面不得吞并邻段（404:42 &&→|| 判据）"
        );
        assert_eq!(wk_save(&hub.planner).len(), 2, "段边界必须保持");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_receive_absorb_accumulates_claimed_bytes() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-rx4");
        let mut hub = wk_hub(&dir, 20, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        wk_assign(&hub.planner, &[(0, 0, 10), (10, 10, 20)], &[1]);
        let url = wk_seq_server(&["full"], 20);
        let body = wk_body(&url, 0, 15).await;
        let got = wk_receive(&hub, body, 0, 20, true).await;
        assert!(
            matches!(got, Err(Fault::ShortBody)),
            "体短于吞并面必须 ShortBody（411:52 +=→-= 判据）"
        );
        let data = std::fs::read(dir.join("f.bin")).unwrap();
        let mut expect = [0u8; 20];
        fill(&mut expect[..15], 0);
        assert_eq!(&data[..15], &expect[..15], "累计领取量必须全额落盘");
        assert!(data[15..].iter().all(|&b| b == 0), "未领取区不得写盘");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_receive_refund_returns_unclaimed_capacity() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-rx5");
        let mut hub = wk_hub(&dir, 15, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        wk_assign(&hub.planner, &[(0, 0, 15)], &[1]);
        let url = wk_seq_server(&["full"], 20);
        let body = wk_body(&url, 0, 20).await;
        let got = wk_receive(&hub, body, 0, 15, false).await;
        assert!(
            matches!(got, Ok(Received::Complete(15))),
            "超量体按段界收口（428:22 判据）"
        );
        assert_eq!(hub.task_dl.taken(), 15, "未领取差量必须按 want-n 退款");
        assert_eq!(hub.global_dl.taken(), 15, "全局限速面同步退款");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_receive_absorb_boundary_spares_next_next() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-rx6");
        let mut hub = wk_hub(&dir, 30, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        wk_assign(
            &hub.planner,
            &[(0, 0, 10), (10, 10, 20), (20, 20, 30)],
            &[1],
        );
        let url = wk_seq_server(&["full"], 30);
        let body = wk_body(&url, 0, 10).await;
        let got = wk_receive(&hub, body, 0, 30, true).await;
        assert!(
            matches!(got, Err(Fault::ShortBody)),
            "恰满段只吞并紧邻段（409:45 <→<=/== 判据）"
        );
        let save = wk_save(&hub.planner);
        assert_eq!(save.len(), 2, "隔段不得被吸收: {save:?}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_receive_first_paid_chunk_reports_working_hosts() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-rx7");
        let mut hub = wk_hub(&dir, 512, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        wk_assign(&hub.planner, &[(0, 0, 256), (256, 300, 512)], &[1, 99]);
        hub.with_planner(|p| {
            p.claim(99, 300, 1);
        });
        hub.host_limits.refused("127.0.0.1", 1);
        hub.host_limits.refused("127.0.0.1", 1);
        let url = wk_seq_server(&["full"], 512);
        let body = wk_body(&url, 0, 10).await;
        let got = wk_receive(&hub, body, 0, 256, false).await;
        assert!(matches!(got, Err(Fault::ShortBody)), "体短于段界收口");
        assert_eq!(
            hub.host_limits.cap("127.0.0.1"),
            Some(2),
            "首付费块必须按 receiving_workers 上报在岗数（431:44 >→==/>→< 判据）"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_receive_receiving_workers_tracked_for_caps() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-rx8");
        let mut hub0 = wk_hub(&dir, 512, 4096);
        let _q = wk_quota(&mut hub0, 4);
        let _e = wk_ep(&mut hub0);
        wk_assign(&hub0.planner, &[(0, 0, 256), (256, 300, 512)], &[1, 99]);
        hub0.host_limits.refused("127.0.0.1", 1);
        hub0.host_limits.refused("127.0.0.1", 1);
        let url = wk_seq_server(&["paced"], 512);
        let body = wk_body(&url, 0, 80).await;
        let hub = Arc::new(hub0);
        {
            let hub = Arc::clone(&hub);
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(150)).await;
                hub.with_planner(|p| {
                    p.claim(99, 300, 1);
                });
            });
        }
        let got = wk_receive(&hub, body, 0, 256, false).await;
        assert!(matches!(got, Err(Fault::ShortBody)), "体短收口");
        assert_eq!(
            hub.host_limits.cap("127.0.0.1"),
            Some(1),
            "在岗数上报只许发生在首付费块（431:34/39/44>= 判据）"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_receive_pace_meter_feeds_best_speed() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-rx9");
        let total: u64 = 300 * 1024;
        let mut hub = wk_hub(&dir, total, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        wk_assign(&hub.planner, &[(0, 0, total)], &[1]);
        let url = wk_seq_server(&["paced"], total);
        let body = wk_body(&url, 0, total).await;
        let got = wk_receive(&hub, body, 0, total, false).await;
        assert!(
            matches!(got, Ok(Received::Complete(_))),
            "足量体应完整收口（437:31 +=→*= 判据）"
        );
        assert!(
            hub.best_speed.load(Ordering::Relaxed) > 0,
            "pace.received 累计必须喂出 best_speed 锚"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_receive_shed_window_detects_slow_tail() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-rx10");
        let total: u64 = 2 * 1024 * 1024;
        let mut hub = wk_hub(&dir, total, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        wk_assign(&hub.planner, &[(0, 0, total)], &[1]);
        let url = wk_seq_server(&["burstcrawl"], total);
        let body = wk_body(&url, 0, total).await;
        let got = wk_receive(&hub, body, 0, total, false).await;
        assert!(
            matches!(got, Err(Fault::SlowConnection)),
            "慢尾必须在检查窗内剔除（439:38 >=→< 判据）"
        );
        assert!(
            hub.best_speed.load(Ordering::Relaxed) > 0,
            "剔除前必须已建立 best_speed 锚"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_receive_later_batches_never_report_working() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-rx10");
        let mut hub = wk_hub(&dir, 24576, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        wk_assign(
            &hub.planner,
            &[(0, 0, 16384), (16384, 16384, 20480), (20480, 20480, 24576)],
            &[1, 99, 98],
        );
        hub.host_limits.refused("127.0.0.1", 2);
        hub.host_limits.refused("127.0.0.1", 2);
        let (tx, rx) = std::sync::mpsc::channel::<&'static str>();
        let url = wk_206_server(
            "HTTP/1.1 206 Partial Content\r\nContent-Length: 16384\r\nContent-Range: bytes 0-16383/24576\r\nConnection: close\r\n\r\n",
            move |w| {
                use std::io::Write as _;
                rx.recv().expect("go1");
                let mut buf = vec![0u8; 8192];
                fill(&mut buf, 0);
                let _ = w.write_all(&buf);
                rx.recv().expect("go2");
                fill(&mut buf, 8192);
                let _ = w.write_all(&buf);
            },
        );
        let body = wk_body(&url, 0, 16384).await;
        hub.with_planner(|p| {
            p.claim(99, 16384, 1);
        });
        let hub = Arc::new(hub);
        let task_hub = Arc::clone(&hub);
        let task = tokio::spawn(async move {
            receive(
                &task_hub,
                1,
                body,
                Arc::new(None),
                0,
                16384,
                0,
                false,
                &StopTok::new(),
                &StopTok::new(),
            )
            .await
        });
        tx.send("go1").expect("go1 发送");
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        hub.with_planner(|p| {
            p.claim(98, 20480, 1);
        });
        tx.send("go2").expect("go2 发送");
        let joined = tokio::time::timeout(std::time::Duration::from_secs(10), task)
            .await
            .expect("receive 收尾超时")
            .expect("任务 panic");
        assert!(
            matches!(joined, Ok(Received::Complete(_))),
            "双块满段必须完成"
        );
        assert_eq!(
            hub.host_limits.cap("127.0.0.1"),
            Some(2),
            "在岗数上报只许发生在首付费块（431:39 &&→|| 判据）"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wk44_receive_zero_want_batches_never_report_working() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wk44-rx11");
        let mut hub = wk_hub(&dir, 512, 4096);
        let _q = wk_quota(&mut hub, 4);
        let _e = wk_ep(&mut hub);
        wk_assign(
            &hub.planner,
            &[(0, 100, 200), (200, 200, 300), (300, 300, 400)],
            &[1, 99, 98],
        );
        hub.host_limits.refused("127.0.0.1", 1);
        hub.host_limits.refused("127.0.0.1", 1);
        hub.with_planner(|p| {
            p.claim(99, 200, 1);
            p.claim(98, 300, 1);
        });
        {
            use std::io::{Seek, Write as _};
            let mut f = std::fs::OpenOptions::new()
                .write(true)
                .open(dir.join("f.bin"))
                .expect("f.bin");
            let mut buf = vec![0u8; 60];
            fill(&mut buf, 36);
            f.seek(std::io::SeekFrom::Start(36)).expect("seek");
            f.write_all(&buf).expect("写入校验窗");
            f.set_len(400).expect("set_len");
        }
        let url = wk_206_server(
            "HTTP/1.1 206 Partial Content\r\nContent-Length: 60\r\nContent-Range: bytes 36-95/400\r\nConnection: close\r\n\r\n",
            |w| {
                use std::io::Write as _;
                let mut buf = vec![0u8; 60];
                fill(&mut buf, 36);
                let _ = w.write_all(&buf);
            },
        );
        let body = wk_body(&url, 36, 200).await;
        let got = receive(
            &hub,
            1,
            body,
            Arc::new(None),
            100,
            200,
            64,
            false,
            &StopTok::new(),
            &StopTok::new(),
        )
        .await;
        assert!(matches!(got, Err(Fault::ShortBody)), "校验窗未耗尽不得完成");
        assert_eq!(
            hub.host_limits.cap("127.0.0.1"),
            Some(1),
            "零领取批不得上报在岗数（431:44 >→>= / 431:39 &&→|| 判据）"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wr_pending_and_next_math() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wrhard-pn");
        let hub = wk_hub(&dir, 8 << 20, 4096);
        let mut w = Writer::new(&hub, 1, 100);
        w.queued = 50;
        w.buf = vec![7u8; 10];
        assert_eq!(w.pending(), 60, "在途 = queued + buf");
        assert_eq!(w.next(), 160, "next = pos + pending");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wr_push_batches_close_and_spare_reuse() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wrhard-push");
        let hub = wk_hub(&dir, 8 << 20, 4096);
        let mut w = Writer::new(&hub, 1, 0);
        let mut recycled = vec![0u8; BATCH];
        recycled.clear();
        w.spare.push(recycled);
        w.push(b"0123456789");
        assert_eq!(
            w.in_memory(),
            BATCH as u64,
            "小量推送复用 spare 批，容量记账保持 BATCH"
        );
        assert_eq!(w.buf.len(), 10);
        assert_eq!(w.queued, 0);
        w.push(&vec![0u8; BATCH - 10]);
        assert_eq!(w.queued, BATCH as u64, "buf 满 BATCH 自动 close 入队");
        assert_eq!(w.queue.len(), 1);
        assert!(w.buf.is_empty());
        w.push(b"abcdefghij");
        assert_eq!(w.buf.len(), 10, "close 后新 buf 收尾量");
        w.push(&vec![0u8; BATCH]);
        assert_eq!(w.queued, 2 * BATCH as u64, "第二次满批 close");
        assert_eq!(w.queue.len(), 2);
        assert_eq!(w.buf.len(), 10, "溢出余量转入新 buf");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wr_close_skips_empty_buffer() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wrhard-close");
        let hub = wk_hub(&dir, 8 << 20, 4096);
        let mut w = Writer::new(&hub, 1, 0);
        w.close();
        assert!(w.queue.is_empty(), "空 buf close 不入队");
        assert_eq!(w.queued, 0);
        w.push(b"0123456789");
        w.close();
        assert_eq!(w.queued, 10);
        assert_eq!(w.queue.len(), 1);
        assert!(w.buf.is_empty());
        w.close();
        assert_eq!(w.queued, 10, "第二次 close 空转");
        assert_eq!(w.queue.len(), 1);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wr_hold_cap_divides_hold_max_by_quota() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wrhard-cap");
        let mut hub = wk_hub(&dir, 8 << 20, 4096);
        assert_eq!(hold_cap(&hub), HOLD_MAX / 4);
        let _tx = wk_quota(&mut hub, 128);
        assert_eq!(hold_cap(&hub), HOLD_MAX / 128);
        let _tx0 = wk_quota(&mut hub, 0);
        assert_eq!(hold_cap(&hub), HOLD_MAX, "quota 0 钳到 1");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn wr_drop_settles_held_accounting() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wrhard-drop");
        let hub = wk_hub(&dir, 8 << 20, 4096);
        {
            let mut w = Writer::new(&hub, 1, 0);
            w.push(b"abcd");
            assert_eq!(hub.held.load(Ordering::Relaxed), 4);
        }
        assert_eq!(hub.held.load(Ordering::Relaxed), 0, "drop 释放 held 记账");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test(start_paused = true)]
    async fn wr_send_groups_and_wait_settles_pos() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wrhard-send");
        let hub = wk_hub(&dir, 8 << 20, 4096);
        let mut w = Writer::new(&hub, 1, 0);
        w.push(&vec![3u8; 2 * BATCH]);
        assert_eq!(w.queued, 2 * BATCH as u64);
        w.send();
        assert!(w.writing.is_some(), "send 派发写盘任务");
        assert_eq!(w.queued, 0);
        assert_eq!(w.in_memory(), 2 * BATCH as u64, "两批在写记账");
        let got = w.wait().await.expect("写盘成功");
        assert_eq!(got, None, "未指派 worker 无 commit 终点");
        assert_eq!(w.pos, 2 * BATCH as u64);
        assert!(w.writing.is_none());
        assert_eq!(w.spare.len(), 2, "写完批次回收进 spare");
        assert_eq!(
            hub.conn_bytes.lock().expect("bytes 锁").get(&1),
            Some(&(2 * BATCH as u64))
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test(start_paused = true)]
    async fn wr_spare_pool_cap_blocks_refill() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wrhard-spare");
        let hub = wk_hub(&dir, 8 << 20, 4096);
        let mut w = Writer::new(&hub, 1, 0);
        for _ in 0..SPARE_MAX {
            let mut b = vec![0u8; BATCH];
            b.clear();
            w.spare.push(b);
        }
        for _ in 0..2 {
            w.queue.push_back(vec![0u8; BATCH]);
        }
        w.queued = 2 * BATCH as u64;
        hub.held.store(2 * BATCH as u64, Ordering::Relaxed);
        w.send();
        w.wait().await.expect("写盘成功");
        assert_eq!(w.spare.len(), SPARE_MAX, "spare 池封顶不再回收");
        assert_eq!(w.pos, 2 * BATCH as u64);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test(start_paused = true)]
    async fn wr_finish_drains_queue_to_disk() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wrhard-finish");
        let hub = wk_hub(&dir, 8 << 20, 4096);
        let mut w = Writer::new(&hub, 1, 0);
        w.push(&vec![5u8; 2 * BATCH]);
        let mut pace = Pace::new();
        let got = w.finish(&mut pace).await.expect("finish 成功");
        assert_eq!(got, None);
        assert_eq!(w.pos, 2 * BATCH as u64, "finish 清空队列落盘");
        assert!(w.queue.is_empty());
        assert!(w.writing.is_none());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test(start_paused = true)]
    async fn wr_step_flushes_stale_and_sends() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wrhard-stepflush");
        let hub = wk_hub(&dir, 8 << 20, 4096);
        let mut w = Writer::new(&hub, 1, 0);
        w.closed_at = Instant::now()
            .checked_sub(Duration::from_secs(2))
            .expect("单调时钟支持 2s 回拨");
        w.push(b"0123456789");
        let mut pace = Pace::new();
        let got = w.step(&mut pace).await.expect("step 成功");
        assert_eq!(got, None);
        assert!(w.buf.is_empty(), "过期缓冲被 step 冲出");
        assert!(w.writing.is_some(), "冲出的批次派发写盘");
        assert_eq!(w.queued, 0);
        w.wait().await.expect("写盘成功");
        assert_eq!(w.pos, 10);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test(start_paused = true)]
    async fn wr_step_waits_finished_writing() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wrhard-stepwait");
        let hub = wk_hub(&dir, 8 << 20, 4096);
        let mut w = Writer::new(&hub, 1, 0);
        let task: tokio::task::JoinHandle<std::io::Result<Vec<Vec<u8>>>> =
            tokio::task::spawn(async move { Ok(vec![vec![0u8; BATCH]]) });
        let mut spins = 0;
        while !task.is_finished() && spins < 200 {
            tokio::task::yield_now().await;
            spins += 1;
        }
        assert!(task.is_finished(), "夹具任务就绪");
        w.writing = Some(Writing {
            task,
            bytes: BATCH as u64,
            batches: 1,
        });
        hub.held.store(BATCH as u64, Ordering::Relaxed);
        let mut pace = Pace::new();
        let got = w.step(&mut pace).await.expect("step 成功");
        assert_eq!(got, None);
        assert_eq!(w.pos, BATCH as u64, "已完成的写任务由 step 收账");
        assert!(w.writing.is_none());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test(start_paused = true)]
    async fn wr_step_backpressure_over_cap_drains_writing() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wrhard-bpcap");
        let mut hub = wk_hub(&dir, 8 << 20, 4096);
        let _tx = wk_quota(&mut hub, 128);
        let mut w = Writer::new(&hub, 1, 0);
        let task: tokio::task::JoinHandle<std::io::Result<Vec<Vec<u8>>>> =
            tokio::task::spawn(async move {
                tokio::time::sleep(Duration::from_secs(60)).await;
                Ok(vec![vec![0u8; BATCH]])
            });
        w.writing = Some(Writing {
            task,
            bytes: 8 * BATCH as u64,
            batches: 8,
        });
        hub.held.store(8 * BATCH as u64, Ordering::Relaxed);
        let mut pace = Pace::new();
        let got = w.step(&mut pace).await.expect("step 成功");
        assert_eq!(got, None);
        assert_eq!(w.pos, 8 * BATCH as u64, "越背压门先等写完再收账");
        assert!(w.writing.is_none());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test(start_paused = true)]
    async fn wr_step_backpressure_below_cap_skips_wait() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wrhard-bpskip");
        let mut hub = wk_hub(&dir, 8 << 20, 4096);
        let _tx = wk_quota(&mut hub, 128);
        let mut w = Writer::new(&hub, 1, 0);
        let task: tokio::task::JoinHandle<std::io::Result<Vec<Vec<u8>>>> =
            tokio::task::spawn(async move {
                tokio::time::sleep(Duration::from_secs(60)).await;
                Ok(vec![vec![0u8; BATCH]])
            });
        w.writing = Some(Writing {
            task,
            bytes: BATCH as u64,
            batches: 1,
        });
        let mut pace = Pace::new();
        let got = w.step(&mut pace).await.expect("step 成功");
        assert_eq!(got, None);
        assert_eq!(w.pos, 0, "低于背压门的 step 不等待写任务");
        assert!(w.writing.is_some(), "写任务仍在途");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test(start_paused = true)]
    async fn wr_step_backpressure_error_keeps_queue() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wrhard-bperr");
        let mut hub = wk_hub(&dir, 8 << 20, 4096);
        let _tx = wk_quota(&mut hub, 128);
        let ro = std::fs::File::open(dir.join("f.bin")).expect("只读句柄");
        let mut w = Writer::new(&hub, 1, 0);
        for _ in 0..7 {
            w.queue.push_back(vec![0u8; BATCH]);
        }
        w.queued = 7 * BATCH as u64;
        hub.held.store(BATCH as u64, Ordering::Relaxed);
        let task: tokio::task::JoinHandle<std::io::Result<Vec<Vec<u8>>>> =
            tokio::task::spawn_blocking(move || {
                std::thread::sleep(Duration::from_millis(50));
                write_batches(&ro, 0, &[vec![0u8; BATCH]]).map(|()| vec![vec![0u8; BATCH]])
            });
        w.writing = Some(Writing {
            task,
            bytes: BATCH as u64,
            batches: 1,
        });
        let mut pace = Pace::new();
        let got = w.step(&mut pace).await;
        assert!(got.is_err(), "写盘错误传播");
        assert_eq!(w.queue.len(), 7, "错误路径不得重发队列");
        assert!(w.writing.is_none());
        assert_eq!(w.pos, 0);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn wr_read_at_roundtrip_and_eof_bounds() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wrhard-read");
        let path = dir.join("f.bin");
        let mut f = std::fs::File::create(&path).expect("create");
        let mut pattern = vec![0u8; 8192];
        for (i, b) in pattern.iter_mut().enumerate() {
            *b = (i % 251) as u8;
        }
        std::io::Write::write_all(&mut f, &pattern).expect("seed file");
        drop(f);
        let f = std::fs::File::open(&path).expect("open");
        let got = read_at(&f, 1000, 8).expect("mid-file 读成功");
        assert_eq!(got, pattern[1000..1008], "read_at 精确窗口");
        assert!(read_at(&f, 8188, 8).is_err(), "尾界外窗口报 UnexpectedEof");
        let tiny = dir.join("tiny.bin");
        let mut t = std::fs::File::create(&tiny).expect("create tiny");
        std::io::Write::write_all(&mut t, b"abcde").expect("seed tiny");
        drop(t);
        let t = std::fs::File::open(&tiny).expect("open tiny");
        assert!(read_at(&t, 4, 8).is_err(), "小文件越界读报错");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn wr_write_all_at_and_write_batches_place_data() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wrhard-write");
        let path = dir.join("f.bin");
        let f = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)
            .expect("open");
        let b1 = vec![1u8; 100];
        let b2 = vec![2u8; 50];
        write_batches(&f, 0, &[b1, b2]).expect("write batches");
        let buf = std::fs::read(&path).expect("read back");
        assert_eq!(buf.len(), 150);
        assert!(buf[..100].iter().all(|&b| b == 1), "批 1 落头部");
        assert!(buf[100..].iter().all(|&b| b == 2), "批 2 顺位跟随");
        write_all_at(&f, 200, b"xyz").expect("write all at");
        let full = std::fs::read(&path).expect("read tail");
        assert_eq!(&full[200..], b"xyz");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test(start_paused = true)]
    async fn wr_send_caps_grouping_at_write_max() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-wrhard-sendcap");
        let hub = wk_hub(&dir, 64 << 20, 4096);
        let mut w = Writer::new(&hub, 1, 0);
        for _ in 0..20 {
            w.queue.push_back(vec![0u8; BATCH]);
        }
        w.queued = 20 * BATCH as u64;
        hub.held.store(20 * BATCH as u64, Ordering::Relaxed);
        w.send();
        assert!(w.writing.is_some());
        assert_eq!(
            w.queued,
            4 * BATCH as u64,
            "send 单次派发至多 WRITE_MAX，余量留队"
        );
        let (bytes, batches) = match &w.writing {
            Some(x) => (x.bytes, x.batches),
            None => (0, 0),
        };
        assert_eq!(bytes, 16 * BATCH as u64);
        assert_eq!(batches, 16);
        w.wait().await.expect("写盘成功");
        assert_eq!(w.pos, 16 * BATCH as u64);
        std::fs::remove_dir_all(&dir).ok();
    }
}
