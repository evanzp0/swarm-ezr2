use std::collections::{HashMap, VecDeque};
use std::future::Future;
use std::io;
use std::pin::pin;
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use reqwest::header::{
    HeaderMap, ACCEPT_ENCODING, ACCEPT_RANGES, CONTENT_RANGE, ETAG, IF_RANGE, LAST_MODIFIED, RANGE,
    RETRY_AFTER,
};
use reqwest::Response;
use tokio::sync::{mpsc, watch, Notify};
use tokio::task::JoinSet;

use super::super::dns::BuiltinResolver;
use super::super::error::EngineFailure;
use super::super::fault::{self, Error as Fault};
use super::super::hosts::HostLimits;
use super::super::limiter::Limiter;
use super::super::{ConnActivity, ConnView, Evt, TaskCmd, TaskSpec};
use super::{emit, sidecar_path, Flow, PausedState};
use crate::engine::planner::{self, Claim, Planner, SavedSegment, WorkerId};
use crate::model::consistency::{self, Consistency, ServerStamp};
use crate::model::namegen::DOWNLOADING_EXT;
use crate::model::sidecar::{Sidecar, SidecarSegment, SidecarValidators};
use crate::model::ProxyEndpoint;

const SYNC_BYTES_MAX: u64 = 64 << 20;
const SYNC_BYTES_MIN: u64 = 1 << 20;
const SYNC_EVERY: Duration = Duration::from_secs(30);
const FIRST_SYNC_RATE: u64 = 150 << 20;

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

fn identity_get(client: &reqwest::Client, url: &str) -> reqwest::RequestBuilder {
    client
        .get(url)
        .header(ACCEPT_ENCODING, "identity")
        .header("User-Agent", USER_AGENT)
}

#[derive(Clone)]
struct StopTok {
    tx: Arc<watch::Sender<bool>>,
    rx: watch::Receiver<bool>,
}

impl StopTok {
    fn new() -> Self {
        let (tx, rx) = watch::channel(false);
        Self {
            tx: Arc::new(tx),
            rx,
        }
    }

    fn cancel(&self) {
        let _ = self.tx.send(true);
    }

    fn stopped(&self) -> bool {
        *self.rx.borrow()
    }
}

async fn stopped(tok: &StopTok) {
    let mut rx = tok.rx.clone();
    loop {
        if *rx.borrow() {
            return;
        }
        if rx.changed().await.is_err() {
            return;
        }
    }
}

async fn either_stop(a: &StopTok, b: &StopTok) {
    tokio::select! {
        _ = stopped(a) => {}
        _ = stopped(b) => {}
    }
}

async fn cancellable<F: Future>(tok: &StopTok, fut: F) -> Result<F::Output, Fault> {
    tokio::select! {
        _ = stopped(tok) => Err(Fault::Cancelled),
        out = fut => Ok(out),
    }
}

#[derive(Clone, Default)]
struct Validators {
    etag: Option<String>,
    etag_host: Option<String>,
    last_modified: Option<String>,
    digests: Vec<String>,
    by_digest: bool,
}

impl Validators {
    fn from_response(
        etag: Option<String>,
        last_modified: Option<String>,
        host: Option<&str>,
    ) -> Self {
        Validators {
            etag,
            etag_host: host.map(str::to_owned),
            last_modified,
            digests: Vec::new(),
            by_digest: false,
        }
    }

    fn if_range(&self, host: Option<&str>) -> Option<String> {
        if let Some(etag) = &self.etag {
            let strong = !etag.starts_with("W/");
            let same_host = self.etag_host.as_deref().is_none_or(|h| Some(h) == host);
            if strong && same_host {
                return Some(etag.clone());
            }
        }
        self.last_modified.clone()
    }

    fn same_digest(&self, theirs: &[String]) -> Option<bool> {
        let mut any = false;
        let mut same = false;
        for t in theirs {
            for o in &self.digests {
                if digest_kind(t) == digest_kind(o) {
                    any = true;
                    if t == o {
                        same = true;
                    }
                }
            }
        }
        any.then_some(same)
    }
}

fn digest_kind(d: &str) -> &str {
    d.split('=').next().unwrap_or(d)
}

fn header_str(h: &HeaderMap, name: reqwest::header::HeaderName) -> Option<String> {
    h.get(name).and_then(|v| v.to_str().ok()).map(str::to_owned)
}

fn parse_content_range(h: &HeaderMap) -> Result<(u64, u64, Option<u64>), Fault> {
    let raw = h
        .get(CONTENT_RANGE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let bad = || Fault::BadRange(raw.to_owned());
    let rest = raw.trim().strip_prefix("bytes ").ok_or_else(bad)?;
    let (range, total) = rest.split_once('/').ok_or_else(bad)?;
    let (a, b) = range.split_once('-').ok_or_else(bad)?;
    let a = a.trim().parse::<u64>().map_err(|_| bad())?;
    let b = b.trim().parse::<u64>().map_err(|_| bad())?;
    let total = match total.trim() {
        "*" => None,
        t => Some(t.parse::<u64>().map_err(|_| bad())?),
    };
    Ok((a, b, total))
}

fn content_range_total(h: &HeaderMap) -> Option<u64> {
    parse_content_range(h).ok().and_then(|(.., t)| t)
}

fn retry_after_of(h: &HeaderMap) -> Option<Duration> {
    let v = h.get(RETRY_AFTER)?.to_str().ok()?.trim();
    if let Ok(secs) = v.parse::<u64>() {
        return Some(Duration::from_secs(secs));
    }
    let when = httpdate::parse_http_date(v).ok()?;
    Some(
        when.duration_since(std::time::SystemTime::now())
            .unwrap_or_default(),
    )
}

fn is_web_page(h: &HeaderMap) -> bool {
    h.get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|ct| {
            let mime = ct.split(';').next().unwrap_or("").trim();
            mime.eq_ignore_ascii_case("text/html")
                || mime.eq_ignore_ascii_case("application/xhtml+xml")
        })
        .unwrap_or(false)
}

fn digests_of(h: &HeaderMap) -> Vec<String> {
    let mut found = Vec::new();
    for name in ["x-oss-hash-crc64ecma", "x-cos-hash-crc64ecma"] {
        let v = h.get(name).and_then(|v| v.to_str().ok()).map(str::trim);
        let usable = v.is_some_and(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()));
        if usable {
            found.push(format!("{name}={}", v.unwrap()));
        }
    }
    let linked = h
        .get("x-linked-etag")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.trim().trim_matches('"').to_ascii_lowercase())
        .filter(|v| v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit()));
    if let Some(v) = linked {
        found.push(format!("x-linked-etag={v}"));
    }
    for name in ["x-goog-hash", "repr-digest"] {
        for v in h.get_all(name).iter().filter_map(|v| v.to_str().ok()) {
            for part in v.split(',') {
                if let Some((algo, value)) = part.trim().split_once('=') {
                    let algo = algo.trim().to_ascii_lowercase();
                    let value = value.trim().trim_matches(':');
                    if !algo.is_empty() && !value.is_empty() {
                        found.push(format!("{name}:{algo}={value}"));
                    }
                }
            }
        }
    }
    found
}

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

fn to_failure(e: &Fault) -> EngineFailure {
    fn chain(h: &Arc<reqwest::Error>) -> String {
        let mut msg = h.to_string();
        let mut src = std::error::Error::source(h.as_ref());
        while let Some(s) = src {
            msg.push_str(&format!(": {s}"));
            src = s.source();
        }
        fault::strip_os_error_code(&msg)
    }
    match e {
        Fault::Http(h) => {
            if h.is_timeout() {
                EngineFailure::network("连接超时")
            } else if h.is_connect() {
                EngineFailure::network(format!("连接失败（{}）", chain(h)))
            } else if h.is_body() || h.is_decode() {
                EngineFailure::network(format!("传输中断（{}）", chain(h)))
            } else if h.is_redirect() {
                EngineFailure::fatal("重定向次数超限")
            } else {
                EngineFailure::network(format!("网络错误（{}）", chain(h)))
            }
        }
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
            Err(e) if e.transient() && failures < fault::MAX_RETRIES => {
                failures += 1;
                if let Some(delay) = fault::retry_wait(failures, &e) {
                    cancellable(stop, tokio::time::sleep(delay)).await?;
                }
            }
            Err(e) => return Err(e),
        }
    }
}

#[derive(Clone)]
struct Tuners {
    quota_tx: watch::Sender<usize>,
    ep_tx: watch::Sender<Arc<Option<ProxyEndpoint>>>,
    task_dl: Arc<Limiter>,
}

impl Tuners {
    fn apply(&self, concurrency: usize, endpoint: Option<ProxyEndpoint>) {
        let _ = self.quota_tx.send(concurrency.clamp(1, 128));
        let _ = self.ep_tx.send(Arc::new(endpoint));
    }
}

enum ProbeGate {
    Interrupted,
    Failed(Fault),
}

async fn probe_with_cmds(
    fut: impl Future<Output = Result<(Response, Duration), Fault>>,
    cmd_rx: &mut mpsc::Receiver<TaskCmd>,
    tuners: &Tuners,
    task_stop: &StopTok,
) -> Result<(Response, Duration), ProbeGate> {
    let mut fut = pin!(fut);
    loop {
        tokio::select! {
            r = &mut fut => return match r {
                Ok(got) => Ok(got),
                Err(e) => Err(ProbeGate::Failed(e)),
            },
            cmd = cmd_rx.recv() => match cmd {
                Some(TaskCmd::Reconfigure { concurrency, endpoint, .. }) => {
                    tuners.apply(concurrency, endpoint);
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
    first: Option<Response>,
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
                Some(TaskCmd::Reconfigure { concurrency, endpoint, .. }) => {
                    tuners.apply(concurrency, endpoint);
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
    first: Option<Response>,
    net_stop: StopTok,
    task_stop: StopTok,
) -> Result<(), Fault> {
    // 兜底重连的身份必须 ≤ 当前并发配额：worker 失败退出后其 id 回收复用，
    // 否则自增 id 触发 worker 的 id>配额 自检立即自毁，任务无限空转（外网
    // 断连/限流场景实测：全部连接退出后任务无连接无进展直到超时）。
    let mut set: JoinSet<(WorkerId, Result<(), Fault>)> = JoinSet::new();
    let mut free: Vec<WorkerId> = Vec::new();
    let mut next_id: WorkerId = 1;
    if let Some(body) = first {
        hub.with_planner(|p| {
            p.assign(1, None);
        });
        set.spawn(spawn_worker(
            hub.clone(),
            1,
            Some(body),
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
    let mut spawned_upto = max;
    let start_quota = hub.quota_now() as u32;
    let mut quota_rx = hub.quota.clone();
    let mut last_err = None;
    loop {
        let quota = hub.quota_now() as u32;
        let cap = hub.host_limits.cap(&host).map_or(quota, |c| c.min(quota));
        if cap > spawned_upto && quota > start_quota {
            while !task_stop.stopped() && !net_stop.stopped() {
                let Some(id) = take_id(&mut free, &mut next_id, cap as usize) else {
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
            spawned_upto = cap;
        }
        let joined = tokio::select! {
            j = set.join_next() => match j {
                Some(j) => j,
                None => break,
            },
            _ = quota_rx.changed() => {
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
                        _ = quota_rx.changed() => {}
                        _ = stopped(&task_stop) => return Err(Fault::Cancelled),
                    }
                }
            }
        }
    }
    Ok(())
}

/// 包一层把 worker 的身份带回来（退出身份回收复用，见 supervise 注释）。
async fn spawn_worker(
    hub: Arc<Hub>,
    id: WorkerId,
    first: Option<Response>,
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

fn request_end(hub: &Hub, id: WorkerId, from: u64) -> Option<u64> {
    let room = hub.with_planner(|p| p.room(id, from))?;
    Some(from + room)
}

async fn worker(
    hub: Arc<Hub>,
    id: WorkerId,
    mut first: Option<Response>,
    net_stop: StopTok,
    task_stop: StopTok,
) -> Result<(), Fault> {
    let mut after = None;
    let mut failures = 0u32;
    let mut at_last_failure = 0u64;
    loop {
        if task_stop.stopped() || net_stop.stopped() {
            hub.with_planner(|p| p.release(id));
            hub.drop_conn(id);
            return Err(Fault::Cancelled);
        }
        if id as usize > hub.quota_now() {
            hub.with_planner(|p| p.release(id));
            hub.drop_conn(id);
            return Ok(());
        }
        let Some(a) = hub.with_planner(|p| p.assign(id, after.take())) else {
            hub.drop_conn(id);
            return Ok(());
        };
        hub.conn_span.lock().expect("span 锁").insert(id, a.from);
        hub.conn(id, |c| {
            c.start = a.from;
            c.end = a.to;
            c.done = 0;
            c.activity = ConnActivity::Connecting;
        });
        if first.is_none() && hub.ranges.load(Ordering::SeqCst) == fault::RANGES_NO {
            hub.with_planner(|p| p.release(id));
            return if hub.with_planner(|p| p.holds(1)) {
                hub.drop_conn(id);
                Ok(())
            } else {
                Err(Fault::NoRanges)
            };
        }
        let whole = first.is_some();
        let overlap = if whole {
            0
        } else {
            a.written.min(VERIFY_OVERLAP)
        };
        let result = match first.take() {
            Some(body) if a.from == 0 => {
                let to = request_end(&hub, id, 0).unwrap_or(a.to);
                receive_all(&hub, id, Some(body), 0, to, 0, whole, &net_stop, &task_stop).await
            }
            Some(_) => Err(Fault::BadRange(
                "probe segment no longer starts at 0".into(),
            )),
            None => {
                let to = request_end(&hub, id, a.from).unwrap_or(a.to);
                receive_all(
                    &hub, id, None, a.from, to, overlap, whole, &net_stop, &task_stop,
                )
                .await
            }
        };
        match result {
            Ok(Some(end)) => {
                failures = 0;
                after = Some(end);
            }
            Ok(None) => {
                hub.with_planner(|p| p.release(id));
            }
            Err(Fault::NoRanges) => {
                hub.with_planner(|p| p.release(id));
                return if hub.with_planner(|p| p.make_single(1) || p.holds(1)) {
                    hub.drop_conn(id);
                    Ok(())
                } else {
                    Err(Fault::NoRanges)
                };
            }
            Err(e) => {
                hub.with_planner(|p| p.release(id));
                if e.is_fatal() {
                    if !matches!(e, Fault::Cancelled) {
                        let reason = to_failure(&e).reason;
                        hub.conn(id, |c| c.activity = ConnActivity::Retrying(reason));
                    }
                    return Err(e);
                }
                if matches!(e, Fault::SlowConnection) {
                    continue;
                }
                let (working, receiving) =
                    hub.with_planner(|p| (p.active_workers(), p.receiving_workers()));
                let others = working > 0;
                if e.refused() && others {
                    let host = hub.host.clone().unwrap_or_default();
                    let cap = hub.host_limits.refused(&host, receiving as u32);
                    let capped = matches!(cap, Some(cap) if working as u32 >= cap);
                    if capped {
                        hub.drop_conn(id);
                        return Ok(());
                    }
                }
                if e.link_dead() {
                    let reason = to_failure(&e).reason;
                    hub.conn(id, |c| c.activity = ConnActivity::Retrying(reason));
                    return if others { Ok(()) } else { Err(e) };
                }
                let received = hub.conn_bytes_of(id);
                if received > at_last_failure {
                    failures = 0;
                }
                at_last_failure = received;
                failures += 1;
                if failures > fault::MAX_RETRIES {
                    let others = hub.with_planner(|p| p.active_workers()) > 0;
                    let reason = to_failure(&e).reason;
                    hub.conn(id, |c| c.activity = ConnActivity::Retrying(reason));
                    return if others { Ok(()) } else { Err(e) };
                }
                let reason = to_failure(&e).reason;
                hub.conn(id, |c| c.activity = ConnActivity::Retrying(reason));
                if let Some(delay) = fault::retry_wait(failures, &e) {
                    cancellable(&task_stop, tokio::time::sleep(delay)).await?;
                }
            }
        }
    }
}

async fn receive_all(
    hub: &Hub,
    id: WorkerId,
    mut body: Option<Response>,
    from: u64,
    to: u64,
    overlap: u64,
    whole: bool,
    net_stop: &StopTok,
    task_stop: &StopTok,
) -> Result<Option<u64>, Fault> {
    let b = match body.take() {
        Some(b) => b,
        None => request(hub, from - overlap, to, task_stop).await?,
    };
    match receive(hub, id, b, from, to, overlap, whole, net_stop, task_stop).await? {
        Received::Complete(end) => Ok(Some(end)),
        Received::Lost => Ok(None),
    }
}

enum Received {
    Complete(u64),
    Lost,
}

async fn request(hub: &Hub, from: u64, to: u64, task_stop: &StopTok) -> Result<Response, Fault> {
    let sent = hub
        .validators
        .lock()
        .expect("validators 锁")
        .if_range(hub.host.as_deref());
    let client = hub.client();
    let mut req = identity_get(&client, &hub.url).header(RANGE, format!("bytes={from}-{}", to - 1));
    if let Some(v) = &sent {
        req = req.header(IF_RANGE, v.clone());
    }
    let resp = cancellable(task_stop, req.send()).await??;
    let status = resp.status();
    let head = resp.headers().clone();
    let len = resp.content_length();
    if status.is_success() && !hub.web_page_ok && is_web_page(&head) {
        return Err(Fault::GotWebPage);
    }
    if status.as_u16() == 200 && unproven_copy(hub, sent.as_ref(), &head, len) {
        await_digest(hub, task_stop).await?;
    }
    enum Verdict {
        Body(Response),
        Fail(Fault),
    }
    let verdict = match status.as_u16() {
        206 if !digest_agrees(hub, sent.is_some(), &head) => Verdict::Fail(Fault::FileChanged),
        206 => {
            hub.learn_ranges(true).await;
            Verdict::Body(resp)
        }
        200 if per_node_etag(hub, sent.as_ref(), &head, len) => {
            Verdict::Fail(Fault::RangesUnavailable)
        }
        200 if copy_by_digest(hub, sent.as_ref(), &head, len) => {
            Verdict::Fail(Fault::RangesUnavailable)
        }
        200 if hub.ranges.load(Ordering::SeqCst) == fault::RANGES_YES => {
            if same_file(hub, &head, len) {
                Verdict::Fail(Fault::RangesUnavailable)
            } else {
                Verdict::Fail(Fault::FileChanged)
            }
        }
        200 if other_version(hub, &head) => Verdict::Fail(Fault::FileChanged),
        200 => {
            hub.learn_ranges(false).await;
            Verdict::Fail(Fault::NoRanges)
        }
        429 | 503 => Verdict::Fail(Fault::Throttled(status, retry_after_of(&head))),
        _ => Verdict::Fail(Fault::Status(status)),
    };
    match verdict {
        Verdict::Fail(e) => Err(e),
        Verdict::Body(resp) => {
            let (start, _, total) = parse_content_range(&head)?;
            if start != from || total.is_some_and(|t| t != hub.size) {
                return Err(Fault::BadRange(format!(
                    "asked {from}-{}, got {start}..",
                    to - 1
                )));
            }
            Ok(resp)
        }
    }
}

fn same_file(hub: &Hub, h: &HeaderMap, len: Option<u64>) -> bool {
    let v = hub.validators.lock().expect("validators 锁");
    let theirs = match v.if_range(hub.host.as_deref()) {
        None => return len == Some(hub.size),
        Some(ours) => {
            if Some(&ours) == v.etag.as_ref() {
                header_str(h, ETAG)
            } else {
                header_str(h, LAST_MODIFIED)
            }
        }
    };
    len == Some(hub.size) && theirs.is_some() && theirs == v.if_range(hub.host.as_deref())
}

fn per_node_etag(hub: &Hub, sent: Option<&String>, h: &HeaderMap, len: Option<u64>) -> bool {
    let mut v = hub.validators.lock().expect("validators 锁");
    let sent_etag = sent.is_some_and(|s| s.starts_with('"'));
    let theirs = header_str(h, ETAG);
    let other_node =
        hub.advertised || (theirs.is_some() && theirs.as_deref() != sent.map(String::as_str));
    let same = sent_etag
        && other_node
        && len == Some(hub.size)
        && v.last_modified.is_some()
        && header_str(h, LAST_MODIFIED) == v.last_modified;
    if same {
        v.etag = None;
        v.etag_host = None;
    }
    same
}

fn copy_by_digest(hub: &Hub, sent: Option<&String>, h: &HeaderMap, len: Option<u64>) -> bool {
    if !refused_if_range(hub, sent, h, len) {
        return false;
    }
    let mut v = hub.validators.lock().expect("validators 锁");
    if v.same_digest(&digests_of(h)) != Some(true) {
        return false;
    }
    if !v.by_digest {
        v.etag = None;
        v.etag_host = None;
        v.last_modified = None;
        v.by_digest = true;
    }
    true
}

fn refused_if_range(hub: &Hub, sent: Option<&String>, h: &HeaderMap, len: Option<u64>) -> bool {
    let Some(sent) = sent else {
        return false;
    };
    let theirs = match sent.starts_with('"') {
        true => header_str(h, ETAG),
        false => header_str(h, LAST_MODIFIED),
    };
    theirs.as_deref() != Some(sent.as_str()) && len == Some(hub.size)
}

fn other_version(hub: &Hub, h: &HeaderMap) -> bool {
    let v = hub.validators.lock().expect("validators 锁");
    v.same_digest(&digests_of(h)) == Some(false)
}

fn unproven_copy(hub: &Hub, sent: Option<&String>, h: &HeaderMap, len: Option<u64>) -> bool {
    let v = hub.validators.lock().expect("validators 锁");
    v.digests.is_empty()
        && !v.by_digest
        && refused_if_range(hub, sent, h, len)
        && !digests_of(h).is_empty()
}

async fn await_digest(hub: &Hub, task_stop: &StopTok) -> Result<(), Fault> {
    let learned = hub.digest_learned.notified();
    tokio::pin!(learned);
    learned.as_mut().enable();
    if !hub
        .validators
        .lock()
        .expect("validators 锁")
        .digests
        .is_empty()
    {
        return Ok(());
    }
    let _ = cancellable(task_stop, async {
        let _ = tokio::time::timeout(DIGEST_WAIT, learned).await;
    })
    .await;
    Ok(())
}

fn digest_agrees(hub: &Hub, validated: bool, h: &HeaderMap) -> bool {
    let mut v = hub.validators.lock().expect("validators 锁");
    let theirs = digests_of(h);
    match v.same_digest(&theirs) {
        Some(same) => same,
        None if v.by_digest => false,
        None => {
            if validated && v.digests.is_empty() && !theirs.is_empty() {
                v.digests = theirs;
                hub.digest_learned.notify_waiters();
            }
            true
        }
    }
}

async fn receive(
    hub: &Hub,
    id: WorkerId,
    mut body: Response,
    from: u64,
    to: u64,
    mut verify: u64,
    whole: bool,
    net_stop: &StopTok,
    task_stop: &StopTok,
) -> Result<Received, Fault> {
    hub.conn(id, |c| c.activity = ConnActivity::Receiving);
    let mut out = Writer::new(hub, id, from);
    let mut pace = Pace::new();
    let mut checked = Instant::now();
    let mut quota_rx = hub.quota.clone();
    loop {
        enum Gate {
            Chunk(Result<Option<bytes::Bytes>, reqwest::Error>),
            Quota,
            Stop,
        }
        let gate = tokio::select! {
            _ = either_stop(net_stop, task_stop) => Gate::Stop,
            _ = quota_rx.changed() => {
                if id as usize > hub.quota_now() {
                    Gate::Quota
                } else {
                    continue;
                }
            }
            n = body.chunk() => Gate::Chunk(n),
        };
        let next = match gate {
            Gate::Quota => {
                drop(body);
                out.finish(&mut pace).await?;
                return Ok(Received::Lost);
            }
            Gate::Stop => {
                drop(body);
                out.finish(&mut pace).await?;
                return Err(Fault::Cancelled);
            }
            Gate::Chunk(n) => n,
        };
        let (ended, err, complete) = match next {
            Ok(Some(mut chunk)) => {
                if verify > 0 {
                    let k = verify.min(chunk.len() as u64);
                    let (file, at) = (hub.file.clone(), from - verify);
                    let disk = tokio::task::spawn_blocking(move || read_at(&file, at, k as usize))
                        .await
                        .expect("reader panicked")?;
                    if disk[..] != chunk[..k as usize] {
                        out.finish(&mut pace).await?;
                        return Err(Fault::FileChanged);
                    }
                    verify -= k;
                    chunk = chunk.slice(k as usize..);
                }
                let want = chunk.len() as u64;
                let paid = async {
                    hub.task_dl.acquire(want).await;
                    hub.global_dl.acquire(want).await;
                };
                enum Halt {
                    Stop,
                    Quota,
                }
                let halt = tokio::select! {
                    _ = either_stop(net_stop, task_stop) => Some(Halt::Stop),
                    _ = quota_rx.changed(), if id as usize > hub.quota_now() => Some(Halt::Quota),
                    _ = paid => None,
                };
                match halt {
                    Some(Halt::Quota) => {
                        drop(body);
                        out.finish(&mut pace).await?;
                        return Ok(Received::Lost);
                    }
                    Some(Halt::Stop) => {
                        drop(body);
                        out.finish(&mut pace).await?;
                        return Err(Fault::Cancelled);
                    }
                    None => {}
                }
                let at = out.next();
                let keep_reading = whole && hub.ranges.load(Ordering::SeqCst) != fault::RANGES_YES;
                let claimed = hub.with_planner(|p| {
                    let Claim::Granted(mut n) = p.claim(id, at, want) else {
                        return None;
                    };
                    while keep_reading && n < want && p.absorb_next(id) {
                        match p.claim(id, at + n, want - n) {
                            Claim::Granted(m) => n += m,
                            Claim::Lost => break,
                        }
                    }
                    let full =
                        p.room(id, at + n) == Some(0) && !(keep_reading && p.absorb_next(id));
                    Some((n, full))
                });
                let refund = |n: u64| {
                    hub.task_dl.refund(n);
                    hub.global_dl.refund(n);
                };
                let Some((n, full)) = claimed else {
                    refund(want);
                    out.finish(&mut pace).await?;
                    return Ok(Received::Lost);
                };
                if n < want {
                    refund(want - n);
                }
                if pace.received == 0 && n > 0 {
                    let now = hub.with_planner(|p| p.receiving_workers()) as u32;
                    hub.host_limits
                        .working(&hub.host.clone().unwrap_or_default(), now);
                }
                out.push(&chunk[..n as usize]);
                pace.received += n;
                hub.received.fetch_add(n, Ordering::Relaxed);
                if checked.elapsed() >= Duration::from_millis(500) {
                    checked = Instant::now();
                    note_best(hub, &pace);
                    if should_shed(hub, id, &pace, out.next()) {
                        out.finish(&mut pace).await?;
                        return Err(Fault::SlowConnection);
                    }
                }
                if full {
                    (false, None, None)
                } else {
                    match out.step(&mut pace).await? {
                        Some(end) => (false, None, Some(end)),
                        None => continue,
                    }
                }
            }
            Err(e) => (true, Some(Fault::from(e)), None),
            Ok(None) => (true, None, None),
        };
        let complete = match complete {
            Some(end) => Some(end),
            None => out.finish(&mut pace).await?,
        };
        match complete {
            Some(end) => {
                note_best(hub, &pace);
                if err.is_none() && out.pos >= to && !ended {
                    let _ = body.chunk().await;
                }
                return Ok(Received::Complete(end));
            }
            None if ended => return Err(err.unwrap_or(Fault::ShortBody)),
            None => {}
        }
    }
}

struct Writing {
    task: tokio::task::JoinHandle<io::Result<Vec<Vec<u8>>>>,
    bytes: u64,
    batches: usize,
}

struct Writer<'a> {
    hub: &'a Hub,
    id: WorkerId,
    pos: u64,
    writing: Option<Writing>,
    queue: VecDeque<Vec<u8>>,
    queued: u64,
    buf: Vec<u8>,
    spare: Vec<Vec<u8>>,
    closed_at: Instant,
}

impl Writer<'_> {
    fn new(hub: &Hub, id: WorkerId, from: u64) -> Writer<'_> {
        Writer {
            hub,
            id,
            pos: from,
            writing: None,
            queue: VecDeque::new(),
            queued: 0,
            buf: Vec::new(),
            spare: Vec::new(),
            closed_at: Instant::now(),
        }
    }

    fn pending(&self) -> u64 {
        self.writing.as_ref().map_or(0, |w| w.bytes) + self.queued + self.buf.len() as u64
    }

    fn in_memory(&self) -> u64 {
        ((self.writing.as_ref().map_or(0, |w| w.batches) + self.queue.len()) * BATCH
            + self.buf.capacity()) as u64
    }

    fn next(&self) -> u64 {
        self.pos + self.pending()
    }

    fn push(&mut self, mut data: &[u8]) {
        self.hub
            .held
            .fetch_add(data.len() as u64, Ordering::Relaxed);
        while !data.is_empty() {
            if self.buf.capacity() == 0 {
                self.buf = self
                    .spare
                    .pop()
                    .unwrap_or_else(|| Vec::with_capacity(BATCH));
            }
            let n = (BATCH - self.buf.len()).min(data.len());
            self.buf.extend_from_slice(&data[..n]);
            data = &data[n..];
            if self.buf.len() == BATCH {
                self.close();
            }
        }
    }

    async fn step(&mut self, pace: &mut Pace) -> Result<Option<u64>, Fault> {
        let write_done = matches!(self.writing.as_ref(), Some(w) if w.task.is_finished());
        if write_done {
            if let Some(end) = self.wait().await? {
                return Ok(Some(end));
            }
        }
        if self.closed_at.elapsed() >= FLUSH_EVERY {
            self.close();
        }
        if self.writing.is_some() && self.in_memory() >= hold_cap(self.hub) {
            let began = Instant::now();
            let done = self.wait().await;
            pace.waited(self.hub, began.elapsed());
            if let Some(end) = done? {
                return Ok(Some(end));
            }
        }
        if self.writing.is_none() {
            self.send();
        }
        Ok(None)
    }

    async fn finish(&mut self, pace: &mut Pace) -> Result<Option<u64>, Fault> {
        let began = Instant::now();
        self.close();
        let mut end = None;
        let done = loop {
            match self.wait().await {
                Ok(e) => end = e.or(end),
                Err(e) => break Err(e),
            }
            if self.queue.is_empty() {
                break Ok(end);
            }
            self.send();
        };
        pace.waited(self.hub, began.elapsed());
        done
    }

    fn close(&mut self) {
        self.closed_at = Instant::now();
        if !self.buf.is_empty() {
            let batch = std::mem::take(&mut self.buf);
            self.queued += batch.len() as u64;
            self.queue.push_back(batch);
        }
    }

    fn send(&mut self) {
        let mut batches = Vec::new();
        let mut n = 0usize;
        loop {
            let fits = match self.queue.front() {
                Some(next) => batches.is_empty() || n + next.len() <= WRITE_MAX,
                None => false,
            };
            if !fits {
                break;
            }
            let next = self.queue.pop_front().expect("front checked");
            n += next.len();
            batches.push(next);
        }
        if batches.is_empty() {
            return;
        }
        let n64 = n as u64;
        self.queued -= n64;
        let count = batches.len();
        let (file, at) = (self.hub.file.clone(), self.pos);
        let task = tokio::task::spawn_blocking(move || {
            write_batches(&file, at, &batches).map(|()| batches)
        });
        self.writing = Some(Writing {
            task,
            bytes: n64,
            batches: count,
        });
    }

    async fn wait(&mut self) -> Result<Option<u64>, Fault> {
        let Some(w) = self.writing.take() else {
            return Ok(None);
        };
        let written = w.task.await.expect("writer panicked");
        self.hub.held.fetch_sub(w.bytes, Ordering::Relaxed);
        for mut batch in written? {
            if self.spare.len() < SPARE_MAX {
                batch.clear();
                self.spare.push(batch);
            }
        }
        self.pos += w.bytes;
        {
            let mut bytes = self.hub.conn_bytes.lock().expect("bytes 锁");
            *bytes.entry(self.id).or_insert(0) += w.bytes;
        }
        let span_start = self
            .hub
            .conn_span
            .lock()
            .expect("span 锁")
            .get(&self.id)
            .copied()
            .unwrap_or(self.pos);
        let done = self.pos.saturating_sub(span_start);
        self.hub.conn(self.id, |c| c.done = done);
        Ok(self.hub.with_planner(|p| p.commit(self.id, self.pos)))
    }
}

impl Drop for Writer<'_> {
    fn drop(&mut self) {
        let left = self.pending();
        self.hub.held.fetch_sub(left, Ordering::Relaxed);
    }
}

fn hold_cap(hub: &Hub) -> u64 {
    HOLD_MAX / hub.quota_now().max(1) as u64
}

struct Pace {
    started: Instant,
    received: u64,
    on_disk: Duration,
}

impl Pace {
    fn new() -> Self {
        Pace {
            started: Instant::now(),
            received: 0,
            on_disk: Duration::ZERO,
        }
    }

    fn on_net(&self) -> Duration {
        self.started.elapsed().saturating_sub(self.on_disk)
    }

    fn net_speed(&self) -> u64 {
        rate(self.received, self.on_net())
    }

    fn waited(&mut self, hub: &Hub, d: Duration) {
        self.on_disk += d;
        if d >= DISK_HELD {
            *hub.disk_held.lock().expect("disk_held 锁") = Some(Instant::now());
        }
    }
}

fn rate(bytes: u64, d: Duration) -> u64 {
    let secs = d.as_secs_f64();
    if secs > 0.0 {
        (bytes as f64 / secs) as u64
    } else {
        u64::MAX
    }
}

fn note_best(hub: &Hub, pace: &Pace) {
    if let Some(speed) = yardstick(pace.received, pace.started.elapsed()) {
        hub.best_speed.fetch_max(speed, Ordering::Relaxed);
    }
    note_link(hub);
}

#[derive(Debug, Default)]
struct LinkMeter {
    since: Option<(Instant, u64)>,
    best: u64,
}

fn note_link(hub: &Hub) {
    let now = Instant::now();
    let total = hub.received.load(Ordering::Relaxed);
    let held = *hub.disk_held.lock().expect("disk_held 锁");
    let mut m = hub.link.lock().expect("link 锁");
    let Some((since, then)) = m.since else {
        m.since = Some((now, total));
        return;
    };
    let took = now.saturating_duration_since(since);
    if took < LINK_WINDOW {
        return;
    }
    let disk = held.is_some_and(|t| now.saturating_duration_since(t) < took + LINK_WINDOW);
    if !disk {
        m.best = m.best.max(rate(total.saturating_sub(then), took));
    }
    m.since = Some((now, total));
}

fn shed_bar(one: u64, link: u64, receiving: usize) -> u64 {
    if link == 0 {
        return one;
    }
    one.min(link.max(one) / receiving.max(1) as u64)
}

fn yardstick(received: u64, elapsed: Duration) -> Option<u64> {
    (received >= 256 * 1024 && elapsed >= BEST_AFTER).then(|| rate(received, elapsed))
}

fn should_shed(hub: &Hub, id: WorkerId, pace: &Pace, at: u64) -> bool {
    if hub.task_dl.get().is_some() || hub.global_dl.get().is_some() {
        return false;
    }
    let held = hub
        .disk_held
        .lock()
        .expect("disk_held 锁")
        .map(|t| t.elapsed());
    let one = hub.best_speed.load(Ordering::Relaxed);
    let link = hub.link.lock().expect("link 锁").best;
    let (left, receiving) =
        hub.with_planner(|p| (p.room(id, at).unwrap_or(0), p.receiving_workers()));
    too_slow(
        pace.net_speed(),
        pace.on_net(),
        shed_bar(one, link, receiving),
        left,
        held,
    )
}

fn too_slow(speed: u64, on_net: Duration, best: u64, left: u64, held: Option<Duration>) -> bool {
    if on_net < SHED_GRACE || held.is_some_and(|ago| ago < SHED_GRACE) {
        return false;
    }
    speed.saturating_mul(SHED_RATIO) < best
        && left as f64 / speed.max(1) as f64 > SHED_LEFT.as_secs_f64()
}

enum SingleEnd {
    Done(u64),
    Stopped(u64),
    Failed(Fault),
}

async fn single_stream(hub: &Hub, mut body: Response, task_stop: &StopTok) -> SingleEnd {
    hub.conn(1, |c| {
        c.start = 0;
        c.end = hub.size;
        c.done = 0;
        c.activity = ConnActivity::Receiving;
    });
    let expected = body.content_length();
    let mut pos = 0u64;
    let mut last_emit = Instant::now();
    loop {
        let next = tokio::select! {
            _ = stopped(task_stop) => return SingleEnd::Stopped(pos),
            n = body.chunk() => n,
        };
        let chunk = match next {
            Ok(Some(c)) => c,
            Ok(None) => break,
            Err(e) => return SingleEnd::Failed(Fault::from(e)),
        };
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

fn read_at(file: &std::fs::File, mut at: u64, len: usize) -> io::Result<Vec<u8>> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        let mut buf = vec![0u8; len];
        let mut got = 0usize;
        while got < len {
            let n = file.seek_read(&mut buf[got..], at)?;
            if n == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            got += n;
            at += n as u64;
        }
        Ok(buf)
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        let mut buf = vec![0u8; len];
        let mut got = 0usize;
        while got < len {
            let n = file.read_at(&mut buf[got..], at)?;
            if n == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            got += n;
            at += n as u64;
        }
        Ok(buf)
    }
}

fn write_batches(file: &std::fs::File, mut at: u64, batches: &[Vec<u8>]) -> io::Result<()> {
    for b in batches {
        write_all_at(file, at, b)?;
        at += b.len() as u64;
    }
    Ok(())
}

fn write_all_at(file: &std::fs::File, mut at: u64, mut data: &[u8]) -> io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        while !data.is_empty() {
            let n = file.seek_write(data, at)?;
            if n == 0 {
                return Err(io::ErrorKind::WriteZero.into());
            }
            at += n as u64;
            data = &data[n..];
        }
        Ok(())
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        while !data.is_empty() {
            let n = file.write_at(data, at)?;
            if n == 0 {
                return Err(io::ErrorKind::WriteZero.into());
            }
            at += n as u64;
            data = &data[n..];
        }
        Ok(())
    }
}

struct Head {
    status: u16,
    len: Option<u64>,
    etag: Option<String>,
    last_modified: Option<String>,
    cd_name: Option<String>,
    content_type: Option<String>,
    accept_ranges: bool,
    retry_after: Option<Duration>,
}

fn head_of(resp: &Response) -> Head {
    let h = resp.headers();
    Head {
        status: resp.status().as_u16(),
        len: resp.content_length(),
        etag: header_str(h, ETAG),
        last_modified: header_str(h, LAST_MODIFIED),
        cd_name: h
            .get(reqwest::header::CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok())
            .and_then(crate::model::namegen::from_content_disposition),
        content_type: h
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned),
        accept_ranges: h
            .get(ACCEPT_RANGES)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.split(',').any(|t| t.trim().eq_ignore_ascii_case("bytes"))),
        retry_after: retry_after_of(h),
    }
}

fn mime_is_page(ct: Option<&str>) -> bool {
    ct.is_some_and(|ct| {
        let mime = ct.split(';').next().unwrap_or("").trim();
        mime.eq_ignore_ascii_case("text/html") || mime.eq_ignore_ascii_case("application/xhtml+xml")
    })
}

struct Launch {
    spec: TaskSpec,
    shared: Arc<super::super::EngineShared>,
    evt: mpsc::Sender<Evt>,
    cmd_rx: mpsc::Receiver<TaskCmd>,
    tuners: Tuners,
    task_stop: StopTok,
    net_stop: StopTok,
    quota_rx: watch::Receiver<usize>,
    ep_rx: watch::Receiver<Arc<Option<ProxyEndpoint>>>,
    sc_path: String,
}

impl Launch {
    fn sidecar_pair(&self) -> Option<(Sidecar, String)> {
        self.spec
            .sidecar
            .clone()
            .zip(self.spec.sidecar_path.clone())
    }

    fn expected(&self) -> Option<crate::model::Checksum> {
        self.spec
            .expected_algo
            .zip(self.spec.expected_value.clone())
            .map(|(algo, value)| crate::model::Checksum { algo, value })
    }

    fn sidecar_task(&self) -> crate::model::sidecar::SidecarTask {
        crate::model::sidecar::SidecarTask {
            id: self.spec.id,
            added_at: self.spec.added_at,
            save_dir: self.spec.save_dir.clone(),
            concurrency: self.spec.concurrency,
            protocol: self.spec.protocol,
        }
    }
}

fn name_for(launch: &Launch, head: &Head, final_url: &str) -> String {
    if launch.spec.sidecar.is_some() || launch.spec.keep_name {
        launch.spec.name.clone()
    } else {
        let base = crate::model::namegen::derive_name(
            head.cd_name.as_deref(),
            Some(final_url),
            &launch.spec.url,
        );
        crate::model::namegen::dedupe(&base, |n| {
            crate::model::namegen::exists_on_disk(&launch.spec.save_dir, n)
        })
    }
}

#[allow(clippy::too_many_arguments)]
fn build_hub(
    launch: &Launch,
    name: String,
    sc_path: String,
    size: u64,
    file: std::fs::File,
    validators: Validators,
    advertised: bool,
    ranges: u8,
    web_page_ok: bool,
    probe_etag: Option<String>,
    probe_lm: Option<String>,
    content_type: Option<String>,
) -> Arc<Hub> {
    let parsed: Option<url::Url> = launch.spec.url.parse().ok();
    let host = parsed
        .as_ref()
        .and_then(|u| u.host_str().map(str::to_owned));
    Arc::new(Hub {
        id: launch.spec.id,
        url: launch.spec.url.clone(),
        name,
        host,
        sc_path,
        save_dir: launch.spec.save_dir.clone(),
        size,
        file: Arc::new(file),
        direct: direct_client(&launch.spec.url).unwrap_or_else(|| launch.shared.client.clone()),
        shared: Arc::clone(&launch.shared),
        planner: Mutex::new(None),
        validators: Mutex::new(validators),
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
        ranges: AtomicU8::new(ranges),
        advertised,
        web_page_ok,
        probe_etag,
        probe_lm,
        task_dl: Arc::clone(&launch.tuners.task_dl),
        global_dl: Arc::clone(launch.shared.http_dl()),
        host_limits: Arc::clone(launch.shared.host_limits()),
        ep: launch.ep_rx.clone(),
        quota: launch.quota_rx.clone(),
        evt: launch.evt.clone(),
        expected: launch.expected(),
        sidecar_task: launch.sidecar_task(),
        content_type,
    })
}

async fn probe_once(
    stop: StopTok,
    shared: Arc<super::super::EngineShared>,
    ep_rx: watch::Receiver<Arc<Option<ProxyEndpoint>>>,
    url: String,
    range: Option<String>,
) -> Result<(Response, Duration), Fault> {
    let attempt = || {
        let mut ep_rx = ep_rx.clone();
        let ep = (*ep_rx.borrow_and_update()).clone();
        let client = match ep.as_ref() {
            Some(ep) => shared.client_for(Some(ep)),
            None => direct_client(&url).unwrap_or_else(|| shared.client.clone()),
        };
        let mut req = identity_get(&client, &url);
        if let Some(r) = &range {
            req = req.header(RANGE, r.clone());
        }
        async move { req.send().await.map_err(Fault::from) }
    };
    first_try(&stop, attempt).await
}

pub(super) async fn download(
    spec: &TaskSpec,
    shared: &Arc<super::super::EngineShared>,
    cmd_rx: mpsc::Receiver<TaskCmd>,
    evt_tx: &mpsc::Sender<Evt>,
) -> Flow {
    let (quota_tx, quota_rx) = watch::channel(spec.concurrency.clamp(1, 128));
    let (ep_tx, ep_rx) = watch::channel(Arc::new(spec.proxy_endpoint.clone()));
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
    first: Option<Response>,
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

fn stop_flow(stopped: Option<bool>, downloaded: u64, snapshot: Sidecar, sc_path: &str) -> Flow {
    match stopped {
        Some(true) | None => Flow::Cancelled,
        Some(false) => Flow::Paused(PausedState {
            downloaded,
            sidecar: Some(snapshot),
            sidecar_path: sc_path.to_owned(),
        }),
    }
}

async fn finalize(hub: &Hub, total: u64) -> Flow {
    let _ = hub.file.set_len(total);
    let _ = hub.file.sync_all();
    let dl = std::path::Path::new(&hub.save_dir).join(format!("{}{DOWNLOADING_EXT}", hub.name));
    let final_path = std::path::Path::new(&hub.save_dir).join(&hub.name);
    if hub.expected.is_none() {
        let _ = tokio::fs::rename(&dl, &final_path).await;
        let _ = Sidecar::remove(&hub.sc_path);
    } else if hub.planner.lock().expect("planner 锁").is_some() {
        let sc = hub.sidecar_snapshot();
        let _ = save_sidecar(hub, &sc).await;
    } else {
        let _ = Sidecar::remove(&hub.sc_path);
    }
    let _ = emit(&hub.evt, Evt::DownloadDone { id: hub.id, total }).await;
    Flow::Completed
}

async fn seg_to_flow(
    launch: &mut Launch,
    hub: Arc<Hub>,
    seg: SegOut,
    total: u64,
    allow_fallback: bool,
) -> Flow {
    let downloaded = hub.with_planner(|p| p.downloaded());
    match (seg.result, seg.stopped) {
        (Ok(()), None) => finalize(&hub, total).await,
        (_, Some(stop)) => {
            let snapshot = hub.sidecar_snapshot();
            let _ = save_sidecar(&hub, &snapshot).await;
            stop_flow(Some(stop), downloaded, snapshot, &hub.sc_path)
        }
        (Err(Fault::NoRanges), None) if allow_fallback => {
            *hub.planner.lock().expect("planner 锁") = None;
            hub.conns.lock().expect("conns 锁").clear();
            let _ = Sidecar::remove(&hub.sc_path);
            match probe_once(
                launch.task_stop.clone(),
                Arc::clone(&launch.shared),
                launch.ep_rx.clone(),
                launch.spec.url.clone(),
                None,
            )
            .await
            {
                Ok((resp, _)) => run_single(launch, hub, resp, Some(total)).await,
                Err(e) => {
                    let snapshot = hub.sidecar_snapshot();
                    let _ = save_sidecar(&hub, &snapshot).await;
                    Flow::Failed(
                        to_failure(&e),
                        downloaded > 0,
                        Some((snapshot, hub.sc_path.clone())),
                    )
                }
            }
        }
        (Err(e), None) => {
            let snapshot = hub.sidecar_snapshot();
            let _ = save_sidecar(&hub, &snapshot).await;
            Flow::Failed(
                to_failure(&e),
                downloaded > 0,
                Some((snapshot, hub.sc_path.clone())),
            )
        }
    }
}

async fn fresh(launch: &mut Launch) -> Flow {
    let passthrough = launch.sidecar_pair();
    let (resp, ttfb) = {
        let fut = probe_once(
            launch.task_stop.clone(),
            Arc::clone(&launch.shared),
            launch.ep_rx.clone(),
            launch.spec.url.clone(),
            None,
        );
        match probe_with_cmds(fut, &mut launch.cmd_rx, &launch.tuners, &launch.task_stop).await {
            Ok(got) => got,
            Err(ProbeGate::Interrupted) => return Flow::Cancelled,
            Err(ProbeGate::Failed(e)) => {
                return Flow::Failed(to_failure(&e), false, passthrough);
            }
        }
    };
    let final_url = resp.url().to_string();
    let head = head_of(&resp);
    let size = match head.status {
        200 => head.len,
        206 => match parse_content_range(resp.headers()) {
            Ok((0, _, total)) => total,
            Ok((start, ..)) => {
                return Flow::Failed(
                    EngineFailure::network(format!(
                        "服务器发送了异常区间（probe started at {start}）"
                    )),
                    false,
                    passthrough,
                );
            }
            Err(_) => {
                return Flow::Failed(
                    EngineFailure::network("服务器发送了异常区间（探测应答缺少 Content-Range）"),
                    false,
                    passthrough,
                );
            }
        },
        s => {
            return Flow::Failed(
                EngineFailure::http(s, head.retry_after.map(|d| d.as_secs_f64())),
                false,
                passthrough,
            );
        }
    };
    let advertised = head.status == 206 || head.accept_ranges;
    let name = name_for(launch, &head, &final_url);
    let sc_path = sidecar_path(&launch.spec.save_dir, &name);
    launch.sc_path = sc_path.clone();
    let ranges = if head.status == 206 {
        fault::RANGES_YES
    } else {
        fault::RANGES_UNKNOWN
    };
    if !emit(
        &launch.evt,
        Evt::Probed {
            id: launch.spec.id,
            name: name.clone(),
            total: size.unwrap_or(0),
            resumable: advertised && size.is_some(),
            etag: head.etag.clone(),
            last_modified: head.last_modified.clone(),
            dynamic: true,
        },
    )
    .await
    {
        return Flow::Cancelled;
    }
    let dir = std::path::PathBuf::from(&launch.spec.save_dir);
    if tokio::fs::create_dir_all(&dir).await.is_err() {
        return Flow::Failed(
            EngineFailure::fatal(format!("目标目录不可用（{}）", dir.display())),
            false,
            passthrough,
        );
    }
    if let Some(sz) = size {
        if let Err(e) = super::disk::preflight(&dir, sz).await {
            return Flow::Failed(to_failure(&e), false, passthrough);
        }
    }
    let dl_path = dir.join(format!("{name}{DOWNLOADING_EXT}"));
    let std_file = match tokio::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(&dl_path)
        .await
    {
        Ok(f) => f.into_std().await,
        Err(e) => {
            return Flow::Failed(
                EngineFailure::fatal(format!("无法创建目标文件（{e}）")),
                false,
                None,
            );
        }
    };
    if let Some(size) = size {
        if let Err(e) = super::sparse::preallocate(&std_file, &dl_path, size) {
            return Flow::Failed(
                EngineFailure::fatal(format!("无法预分配文件（{e}）")),
                false,
                None,
            );
        }
    }
    let host_of_final = url::Url::parse(&final_url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_owned));
    let hub = build_hub(
        launch,
        name,
        sc_path,
        size.unwrap_or(0),
        std_file,
        Validators::from_response(
            head.etag.clone(),
            head.last_modified.clone(),
            host_of_final.as_deref(),
        ),
        advertised,
        ranges,
        mime_is_page(head.content_type.as_deref()),
        head.etag.clone(),
        head.last_modified.clone(),
        head.content_type.clone(),
    );
    let Some(size) = size else {
        return run_single(launch, hub, resp, None).await;
    };
    {
        let mut p = Planner::new(size, launch.spec.min_split.max(1));
        p.set_preempt_after(planner::ramp_preempt_after(ttfb));
        *hub.planner.lock().expect("planner 锁") = Some(p);
    }
    let seg = run_segmented(hub.clone(), launch, Some(resp), None).await;
    seg_to_flow(launch, hub, seg, size, true).await
}

async fn run_single(
    launch: &mut Launch,
    hub: Arc<Hub>,
    body: Response,
    _total: Option<u64>,
) -> Flow {
    let mut fut = pin!(single_stream(&hub, body, &launch.task_stop));
    let mut stop_cancel: Option<bool> = None;
    let end = loop {
        tokio::select! {
            r = &mut fut => break r,
            cmd = launch.cmd_rx.recv() => match cmd {
                Some(TaskCmd::Reconfigure { concurrency, endpoint, .. }) => {
                    launch.tuners.apply(concurrency, endpoint);
                }
                Some(TaskCmd::Pause) => {
                    stop_cancel = Some(false);
                    launch.task_stop.cancel();
                }
                Some(TaskCmd::Cancel) | None => {
                    stop_cancel = Some(true);
                    launch.task_stop.cancel();
                }
            },
        }
    };
    match end {
        SingleEnd::Done(pos) => finalize(&hub, pos).await,
        SingleEnd::Stopped(pos) => match stop_cancel {
            Some(true) | None => Flow::Cancelled,
            Some(false) => Flow::Paused(PausedState {
                downloaded: pos,
                sidecar: None,
                sidecar_path: hub.sc_path.clone(),
            }),
        },
        SingleEnd::Failed(e) => Flow::Failed(
            to_failure(&e),
            hub.single_pos.load(Ordering::Relaxed) > 0,
            None,
        ),
    }
}

async fn resume(launch: &mut Launch) -> Option<Flow> {
    let (sc, sc_path) = launch.sidecar_pair()?;
    launch.sc_path = sc_path.clone();
    let ledger = Some((sc.clone(), sc_path.clone()));
    let (resp, _ttfb) = {
        let fut = probe_once(
            launch.task_stop.clone(),
            Arc::clone(&launch.shared),
            launch.ep_rx.clone(),
            launch.spec.url.clone(),
            Some("bytes=0-0".to_string()),
        );
        match probe_with_cmds(fut, &mut launch.cmd_rx, &launch.tuners, &launch.task_stop).await {
            Ok(got) => got,
            Err(ProbeGate::Interrupted) => return Some(Flow::Cancelled),
            Err(ProbeGate::Failed(e)) => {
                return Some(Flow::Failed(to_failure(&e), false, ledger));
            }
        }
    };
    let head = head_of(&resp);
    let probed_total = match head.status {
        206 => content_range_total(resp.headers()).unwrap_or(0),
        200 => head.len.unwrap_or(0),
        s => {
            return Some(Flow::Failed(
                EngineFailure::http(s, head.retry_after.map(|d| d.as_secs_f64())),
                false,
                ledger,
            ));
        }
    };
    if probed_total == 0 && sc.size > 0 {
        return Some(Flow::Failed(
            EngineFailure::network("探测响应缺少 Content-Length，暂无法核验断点，保留断点稍后重试"),
            false,
            ledger,
        ));
    }

    let probed_stamp = ServerStamp {
        etag: head.etag.clone(),
        last_modified: head.last_modified.clone(),
        size: (probed_total > 0).then_some(probed_total),
    };
    match consistency::check(&sc.stamp(), &probed_stamp) {
        Consistency::Valid if sc.size != probed_total => {
            return Some(orphan_or_invalid(launch));
        }
        Consistency::Invalidated | Consistency::MissingStamp => {
            return Some(orphan_or_invalid(launch));
        }
        Consistency::Valid => {}
    }
    let name = launch.spec.name.clone();
    let tiles: Vec<SavedSegment> = sc
        .segments
        .iter()
        .map(|&(s, c, e)| SavedSegment {
            start: s,
            cursor: c,
            end: e,
        })
        .collect();
    let mut planner = match Planner::resume(sc.size, launch.spec.min_split.max(1), &tiles) {
        Ok(p) => p,
        Err(_) => return None,
    };
    planner.set_preempt_after(planner::ramp_preempt_after(Duration::ZERO));
    if !emit(
        &launch.evt,
        Evt::Probed {
            id: launch.spec.id,
            name: name.clone(),
            total: sc.size,
            resumable: true,
            etag: sc.validators.etag.clone(),
            last_modified: sc.validators.last_modified.clone(),
            dynamic: true,
        },
    )
    .await
    {
        return Some(Flow::Cancelled);
    }
    let dir = std::path::PathBuf::from(&launch.spec.save_dir);
    let _ = tokio::fs::create_dir_all(&dir).await;
    let dl_path = dir.join(format!("{name}{DOWNLOADING_EXT}"));
    let std_file = match tokio::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&dl_path)
        .await
    {
        Ok(f) => f.into_std().await,
        Err(e) => {
            return Some(Flow::Failed(
                EngineFailure::fatal(format!("无法打开断点文件（{e}）")),
                sc.downloaded > 0,
                ledger,
            ));
        }
    };
    if std_file
        .metadata()
        .map(|m| m.len() != sc.size)
        .unwrap_or(true)
    {
        return Some(Flow::Failed(
            EngineFailure::fatal("断点文件大小与台账不符"),
            sc.downloaded > 0,
            ledger,
        ));
    }
    let seed = sc.validators.clone();
    let hub = build_hub(
        launch,
        name,
        sc_path,
        sc.size,
        std_file,
        Validators {
            etag: seed.etag,
            etag_host: seed.etag_host,
            last_modified: seed.last_modified,
            digests: seed.digests,
            by_digest: seed.by_digest,
        },
        // v1.66（D95/MDM 对齐）：恢复路径的 Range 证据逐响应重学习（§3 三态
        // 学习）——台账证明的是采集时点，当前服务器状态不预设（原 YES/true 钉死
        // 使 norange 恢复 200 分类走 per_node/YES 臂 → RangesUnavailable 梯耗尽
        // → 应用级自动重试无限循环，DE-03 实录；UNKNOWN 下 200 → NO → NoRanges
        // → NoRanges 收口臂单流完成/重启）
        false,
        fault::RANGES_UNKNOWN,
        false,
        sc.validators.etag.clone(),
        sc.validators.last_modified.clone(),
        sc.content_type.clone(),
    );
    *hub.planner.lock().expect("planner 锁") = Some(planner);
    let total = sc.size;
    let seg = run_segmented(hub.clone(), launch, None, Some(sc)).await;
    // v1.66：NoRanges 收口臂（FR-05-12）对恢复路径同适用——norange 服务器上
    // 恢复段请求 200 → NO → NoRanges → 探测流可保单流完成/不可保单流重启，
    // 不再 200→RangesUnavailable 重试梯耗尽 → 应用级自动重试无限循环（DE-03 实录）
    Some(seg_to_flow(launch, hub, seg, total, true).await)
}

fn orphan_or_invalid(launch: &Launch) -> Flow {
    if launch.spec.resume_orphan {
        Flow::OrphanRedirect
    } else {
        Flow::Invalidated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn writer_memory_math_matches_mdm() {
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
        }
    }

    #[test]
    fn rate_zero_duration_is_max() {
        assert_eq!(rate(100, Duration::ZERO), u64::MAX);
        assert_eq!(rate(100, Duration::from_secs(1)), 100);
    }
}
