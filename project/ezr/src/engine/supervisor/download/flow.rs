use std::collections::HashMap;
use std::pin::pin;
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use reqwest::header::{HeaderMap, ETAG, LAST_MODIFIED, RANGE};
use reqwest::Response;
use tokio::sync::{mpsc, watch, Notify};

use super::*;
use crate::engine::error::EngineFailure;
use crate::engine::fault::{self, Error as Fault};
use crate::engine::planner::{self, Planner, SavedSegment};
use crate::engine::supervisor::{emit, sidecar_path, Flow, PausedState};
use crate::engine::{Evt, TaskCmd, TaskSpec};
use crate::model::consistency::{self, Consistency, ServerStamp};
use crate::model::namegen::DOWNLOADING_EXT;
use crate::model::sidecar::Sidecar;

pub(super) struct Launch {
    pub(super) spec: TaskSpec,
    pub(super) shared: Arc<crate::engine::EngineShared>,
    pub(super) evt: mpsc::Sender<Evt>,
    pub(super) cmd_rx: mpsc::Receiver<TaskCmd>,
    pub(super) tuners: Tuners,
    pub(super) task_stop: StopTok,
    pub(super) net_stop: StopTok,
    pub(super) quota_rx: watch::Receiver<usize>,
    pub(super) ep_rx: watch::Receiver<SharedEndpoint>,
    pub(super) sc_path: String,
}

impl Launch {
    pub(super) fn sidecar_pair(&self) -> Option<(Sidecar, String)> {
        self.spec
            .sidecar
            .clone()
            .zip(self.spec.sidecar_path.clone())
    }

    pub(super) fn expected(&self) -> Option<crate::model::Checksum> {
        self.spec
            .expected_algo
            .zip(self.spec.expected_value.clone())
            .map(|(algo, value)| crate::model::Checksum { algo, value })
    }

    pub(super) fn sidecar_task(&self) -> crate::model::sidecar::SidecarTask {
        crate::model::sidecar::SidecarTask {
            id: self.spec.id,
            added_at: self.spec.added_at,
            save_dir: self.spec.save_dir.clone(),
            concurrency: self.spec.concurrency,
            protocol: self.spec.protocol,
        }
    }
}

pub(super) fn name_for(launch: &Launch, head: &Head, final_url: &str) -> String {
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
pub(super) fn build_hub(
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
        direct: direct_client(&launch.spec.url).unwrap_or_else(|| launch.shared.client_for(None)),
        cookies: launch.spec.cookies.clone(),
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
        rerouted_at: Mutex::new(None),
    })
}

pub(super) async fn probe_once(
    stop: StopTok,
    shared: Arc<crate::engine::EngineShared>,
    ep_rx: watch::Receiver<SharedEndpoint>,
    url: String,
    cookies: String,
    range: Option<String>,
) -> Result<((Response, SharedEndpoint), Duration), Fault> {
    let attempt = || {
        let mut ep_rx = ep_rx.clone();
        let ep = (*ep_rx.borrow_and_update()).clone();
        let client = match ep.as_ref() {
            Some(ep) => shared.client_for(Some(ep)),
            None => direct_client(&url).unwrap_or_else(|| shared.client_for(None)),
        };
        let mut req = identity_get(&client, &url, &cookies);
        if let Some(r) = &range {
            req = req.header(RANGE, r.clone());
        }
        async move { req.send().await.map_err(Fault::from).map(|resp| (resp, ep)) }
    };
    first_try(&stop, attempt).await
}

pub(super) fn stop_flow(
    stopped: Option<bool>,
    downloaded: u64,
    snapshot: Sidecar,
    sc_path: &str,
) -> Flow {
    match stopped {
        Some(true) | None => Flow::Cancelled,
        Some(false) => Flow::Paused(PausedState {
            downloaded,
            sidecar: Some(snapshot),
            sidecar_path: sc_path.to_owned(),
        }),
    }
}

pub(super) async fn finalize(hub: &Hub, total: u64) -> Flow {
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

fn single_progress_evt(hub: &Hub) -> Evt {
    Evt::Progress {
        id: hub.id,
        downloaded: hub.single_pos.load(Ordering::Relaxed),
        conns: hub.conns.lock().expect("conns 锁").clone(),
        segments: Vec::new(),
    }
}

pub(super) async fn seg_to_flow(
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
            let reroute_hot = hub.reroute_guard_hot();
            if reroute_hot {
                hub.single_pos.store(downloaded, Ordering::Relaxed);
                hub.conn(1, |c| {
                    c.start = 0;
                    c.end = hub.size;
                    c.done = downloaded;
                    c.activity = ConnActivity::Connecting;
                });
                let _ = emit(&hub.evt, single_progress_evt(&hub)).await;
            }
            *hub.planner.lock().expect("planner 锁") = None;
            hub.conns.lock().expect("conns 锁").clear();
            let _ = Sidecar::remove(&hub.sc_path);
            match probe_once(
                launch.task_stop.clone(),
                Arc::clone(&launch.shared),
                launch.ep_rx.clone(),
                launch.spec.url.clone(),
                launch.spec.cookies.clone(),
                None,
            )
            .await
            {
                Ok(((resp, _probe_ep), _)) => {
                    if reroute_hot && downloaded > 0 {
                        let head = resp.headers().clone();
                        let len = resp.content_length();
                        if single_reissue_changed(&hub, &head, len) {
                            return Flow::Failed(to_failure(&Fault::FileChanged), true, None);
                        }
                    }
                    run_single(launch, hub, resp).await
                }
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

pub(super) async fn fresh(launch: &mut Launch) -> Flow {
    let passthrough = launch.sidecar_pair();
    let (resp, probe_ep, ttfb, head) = match fresh_probe(launch).await {
        Ok(got) => got,
        Err(flow) => return flow,
    };
    let final_url = resp.url().to_string();
    let size = match fresh_size_of(&head, &resp, &passthrough) {
        Ok(got) => got,
        Err(flow) => return flow,
    };
    let advertised = probe_advertised(&head);
    let name = name_for(launch, &head, &final_url);
    let sc_path = sidecar_path(&launch.spec.save_dir, &name);
    launch.sc_path = sc_path.clone();
    let ranges = probe_ranges(head.status);
    if !emit_probed(launch, &name, size, advertised, &head).await {
        return Flow::Cancelled;
    }
    let dir = std::path::PathBuf::from(&launch.spec.save_dir);
    if let Err(flow) = fresh_dir_ready(&dir, size, &passthrough).await {
        return flow;
    }
    let std_file = match fresh_open_file(&dir, &name, size).await {
        Ok(f) => f,
        Err(flow) => return flow,
    };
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
        return run_single(launch, hub, resp).await;
    };
    {
        let mut p = Planner::new(size, launch.spec.min_split.max(1));
        p.set_preempt_after(planner::ramp_preempt_after(ttfb));
        *hub.planner.lock().expect("planner 锁") = Some(p);
    }
    let seg = run_segmented(hub.clone(), launch, Some((resp, probe_ep)), None).await;
    seg_to_flow(launch, hub, seg, size, true).await
}

type ProbeGot = (Response, SharedEndpoint, std::time::Duration, Head);

#[allow(clippy::result_large_err)]
async fn fresh_probe(launch: &mut Launch) -> Result<ProbeGot, Flow> {
    let fut = probe_once(
        launch.task_stop.clone(),
        Arc::clone(&launch.shared),
        launch.ep_rx.clone(),
        launch.spec.url.clone(),
        launch.spec.cookies.clone(),
        None,
    );
    match probe_with_cmds(fut, &mut launch.cmd_rx, &launch.tuners, &launch.task_stop).await {
        Ok(got) => {
            let ttfb = got.1;
            let resp = got.0 .0;
            let head = head_of(&resp);
            if fresh_webpage_blocked(&head) {
                return Err(Flow::Failed(
                    to_failure(&Fault::GotWebPage),
                    false,
                    launch.sidecar_pair(),
                ));
            }
            Ok((resp, got.0 .1, ttfb, head))
        }
        Err(ProbeGate::Interrupted) => Err(Flow::Cancelled),
        Err(ProbeGate::Failed(e)) => {
            Err(Flow::Failed(to_failure(&e), false, launch.sidecar_pair()))
        }
    }
}

fn probe_advertised(head: &Head) -> bool {
    head.status == 206 || head.accept_ranges
}

fn probe_ranges(status: u16) -> u8 {
    if status == 206 {
        fault::RANGES_YES
    } else {
        fault::RANGES_UNKNOWN
    }
}

async fn emit_probed(
    launch: &mut Launch,
    name: &str,
    size: Option<u64>,
    advertised: bool,
    head: &Head,
) -> bool {
    emit(
        &launch.evt,
        Evt::Probed {
            id: launch.spec.id,
            name: name.to_string(),
            total: size.unwrap_or(0),
            resumable: advertised && size.is_some(),
            etag: head.etag.clone(),
            last_modified: head.last_modified.clone(),
            dynamic: true,
        },
    )
    .await
}

fn fresh_webpage_blocked(head: &Head) -> bool {
    (head.status == 200 || head.status == 206) && mime_is_page(head.content_type.as_deref())
}

#[allow(clippy::result_large_err)]
fn fresh_size_of(
    head: &Head,
    resp: &Response,
    passthrough: &Option<(Sidecar, String)>,
) -> Result<Option<u64>, Flow> {
    match head.status {
        200 => Ok(head.len),
        206 => match parse_content_range(resp.headers()) {
            Ok((0, _, total)) => Ok(total),
            Ok((start, ..)) => Err(Flow::Failed(
                EngineFailure::network(format!("服务器发送了异常区间（probe started at {start}）")),
                false,
                passthrough.clone(),
            )),
            Err(_) => Err(Flow::Failed(
                EngineFailure::network("服务器发送了异常区间（探测应答缺少 Content-Range）"),
                false,
                passthrough.clone(),
            )),
        },
        s => Err(Flow::Failed(
            EngineFailure::http(s, head.retry_after.map(|d| d.as_secs_f64())),
            false,
            passthrough.clone(),
        )),
    }
}

#[allow(clippy::result_large_err)]
async fn fresh_dir_ready(
    dir: &std::path::Path,
    size: Option<u64>,
    passthrough: &Option<(Sidecar, String)>,
) -> Result<(), Flow> {
    if tokio::fs::create_dir_all(dir).await.is_err() {
        return Err(Flow::Failed(
            EngineFailure::fatal(format!("目标目录不可用（{}）", dir.display())),
            false,
            passthrough.clone(),
        ));
    }
    if let Some(sz) = size {
        if let Err(e) = crate::engine::supervisor::disk::preflight(dir, sz).await {
            return Err(Flow::Failed(to_failure(&e), false, passthrough.clone()));
        }
    }
    Ok(())
}

#[allow(clippy::result_large_err)]
async fn fresh_open_file(
    dir: &std::path::Path,
    name: &str,
    size: Option<u64>,
) -> Result<std::fs::File, Flow> {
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
            return Err(Flow::Failed(
                EngineFailure::fatal(format!("无法创建目标文件（{e}）")),
                false,
                None,
            ));
        }
    };
    if let Some(size) = size {
        if let Err(e) = crate::engine::supervisor::sparse::preallocate(&std_file, &dl_path, size) {
            return Err(Flow::Failed(
                EngineFailure::fatal(format!("无法预分配文件（{e}）")),
                false,
                None,
            ));
        }
    }
    Ok(std_file)
}

pub(super) async fn run_single(launch: &mut Launch, hub: Arc<Hub>, body: Response) -> Flow {
    let mut body_ep = hub.ep_snapshot();
    let skip0 = hub.single_pos.load(Ordering::Relaxed);
    let mut fut = pin!(single_stream(&hub, body, &launch.task_stop, skip0));
    let mut stop_cancel: Option<bool> = None;
    let end = loop {
        tokio::select! {
            r = &mut fut => break r,
            cmd = launch.cmd_rx.recv() => match cmd {
                Some(TaskCmd::Reconfigure { concurrency, endpoint, max_download_speed }) => {
                    launch.tuners.apply(concurrency, endpoint, max_download_speed);
                    if hub.ep_snapshot() != body_ep {
                        body_ep = hub.ep_snapshot();
                        match single_reissue(&hub, &launch.task_stop).await {
                            Ok(resp) => {
                                let skip = hub.single_pos.load(Ordering::Relaxed);
                                fut.set(single_stream(&hub, resp, &launch.task_stop, skip));
                            }
                            Err(e) => break reissue_end(&hub, &launch.task_stop, e),
                        }
                    }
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
    single_flow(&hub, end, stop_cancel).await
}

async fn single_flow(hub: &Hub, end: SingleEnd, stop_cancel: Option<bool>) -> Flow {
    match end {
        SingleEnd::Done(pos) => finalize(hub, pos).await,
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

fn reissue_end(hub: &Hub, task_stop: &StopTok, e: Fault) -> SingleEnd {
    if task_stop.stopped() {
        SingleEnd::Stopped(hub.single_pos.load(Ordering::Relaxed))
    } else {
        SingleEnd::Failed(e)
    }
}

async fn single_reissue(hub: &Hub, task_stop: &StopTok) -> Result<Response, Fault> {
    hub.conn(1, |c| c.activity = ConnActivity::Connecting);
    let _ = emit(&hub.evt, single_progress_evt(hub)).await;
    let client = hub.client();
    let req = identity_get(&client, &hub.url, &hub.cookies);
    let resp = cancellable(task_stop, req.send()).await??;
    match reissue_rejection(hub, &resp) {
        Some(fault) => Err(fault),
        None => Ok(resp),
    }
}

fn reissue_rejection(hub: &Hub, resp: &Response) -> Option<Fault> {
    let head = resp.headers();
    let status = resp.status();
    if status.is_success() && !hub.web_page_ok && is_web_page(head) {
        return Some(Fault::GotWebPage);
    }
    if let Some(fault) = status_fault(status, head) {
        return Some(fault);
    }
    if single_reissue_changed(hub, head, resp.content_length()) {
        return Some(Fault::FileChanged);
    }
    None
}

fn status_fault(status: reqwest::StatusCode, head: &HeaderMap) -> Option<Fault> {
    if status.is_success() {
        return None;
    }
    Some(match status.as_u16() {
        429 | 503 => Fault::Throttled(status, retry_after_of(head)),
        _ => Fault::Status(status),
    })
}

fn single_reissue_changed(hub: &Hub, h: &HeaderMap, len: Option<u64>) -> bool {
    if hub.size > 0 && len.is_some_and(|l| l != hub.size) {
        return true;
    }
    let v = hub.validators.lock().expect("validators 锁");
    let theirs = [
        header_str(h, ETAG).zip(v.etag.clone()),
        header_str(h, LAST_MODIFIED).zip(v.last_modified.clone()),
    ];
    theirs
        .into_iter()
        .any(|pair| pair.is_some_and(|(t, ours)| t != ours))
}

pub(super) async fn resume(launch: &mut Launch) -> Option<Flow> {
    let (sc, sc_path) = launch.sidecar_pair()?;
    launch.sc_path = sc_path.clone();
    let ledger = Some((sc.clone(), sc_path.clone()));
    let ((resp, _probe_ep), _ttfb) = {
        let fut = probe_once(
            launch.task_stop.clone(),
            Arc::clone(&launch.shared),
            launch.ep_rx.clone(),
            launch.spec.url.clone(),
            launch.spec.cookies.clone(),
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
        // → 应用级自动重试无限循环（DE-03）；UNKNOWN 下 200 → NO → NoRanges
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
    // 不再 200→RangesUnavailable 重试梯耗尽 → 应用级自动重试无限循环（DE-03）
    Some(seg_to_flow(launch, hub, seg, total, true).await)
}

pub(super) fn orphan_or_invalid(launch: &Launch) -> Flow {
    if launch.spec.resume_orphan {
        Flow::OrphanRedirect
    } else {
        Flow::Invalidated
    }
}
