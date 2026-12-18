use std::sync::Arc;

use tokio::sync::mpsc;

use super::error::EngineFailure;
use super::{Evt, TaskCmd};
use crate::model::config::ProxyEndpoint;
use crate::model::sidecar::Sidecar;
use crate::model::{checksum, namegen, Protocol};

mod disk;
mod download;
mod sparse;

use download::download;
#[cfg(test)]
pub(crate) use download::{cookie_header_value, parse_content_range};

pub(crate) fn supervisor_max_redirects() -> usize {
    super::fault::MAX_REDIRECTS
}

#[derive(Clone, Debug)]
pub struct TaskSpec {
    pub id: u32,
    pub url: String,
    pub save_dir: String,
    pub name: String,
    pub concurrency: usize,
    pub min_split: u64,
    pub protocol: Protocol,
    pub expected_algo: Option<&'static str>,
    pub expected_value: Option<String>,
    pub sidecar: Option<Sidecar>,
    pub sidecar_path: Option<String>,
    pub keep_name: bool,
    pub resume_orphan: bool,
    pub added_at: u64,
    pub proxy_endpoint: Option<ProxyEndpoint>,
    pub cookies: String,
    pub progress_tick_ms: u64,
    pub sidecar_flush_secs: u64,
    pub task_max_download_speed: u64,
}

#[derive(Clone, Debug)]
pub struct BtTunables {
    pub peer_pipeline: usize,
    pub upload_slots: usize,
    pub idle_eviction_secs: u64,
    pub connect_timeout_secs: u64,
    pub handshake_timeout_secs: u64,
    pub request_timeout_secs: u64,
    pub requests_per_piece: usize,
    pub rechoke_interval_secs: u64,
    pub optimistic_interval_secs: u64,
    pub progress_emit_min_interval_ms: u64,
    pub tracker_numwant: u32,
    pub peer_retry_base_secs: u64,
    pub peer_retry_cap_secs: u64,
    pub tracker_backoff_start_secs: u64,
    pub tracker_backoff_cap_secs: u64,
    pub udp_base_timeout_secs: u64,
    pub udp_retries: u32,
    pub transports: crate::model::bt::PeerTransports,
    pub use_dht: bool,
    pub use_pex: bool,
    pub use_lsd: bool,
}

impl Default for BtTunables {
    fn default() -> Self {
        use crate::model::config as c;
        Self {
            peer_pipeline: c::DEFAULT_PEER_PIPELINE,
            upload_slots: c::DEFAULT_UPLOAD_SLOTS,
            idle_eviction_secs: c::DEFAULT_IDLE_EVICTION_SECS,
            connect_timeout_secs: c::DEFAULT_CONNECT_TIMEOUT_SECS,
            handshake_timeout_secs: c::DEFAULT_HANDSHAKE_TIMEOUT_SECS,
            request_timeout_secs: c::DEFAULT_REQUEST_TIMEOUT_SECS,
            requests_per_piece: c::DEFAULT_REQUESTS_PER_PIECE,
            rechoke_interval_secs: c::DEFAULT_RECHOKE_INTERVAL_SECS,
            optimistic_interval_secs: c::DEFAULT_OPTIMISTIC_INTERVAL_SECS,
            progress_emit_min_interval_ms: c::DEFAULT_PROGRESS_EMIT_MIN_INTERVAL_MS,
            tracker_numwant: c::DEFAULT_TRACKER_NUMWANT,
            peer_retry_base_secs: c::DEFAULT_PEER_RETRY_BASE_SECS,
            peer_retry_cap_secs: c::DEFAULT_PEER_RETRY_CAP_SECS,
            tracker_backoff_start_secs: c::DEFAULT_TRACKER_BACKOFF_START_SECS,
            tracker_backoff_cap_secs: c::DEFAULT_TRACKER_BACKOFF_CAP_SECS,
            udp_base_timeout_secs: c::DEFAULT_UDP_BASE_TIMEOUT_SECS,
            udp_retries: c::DEFAULT_UDP_RETRIES,
            transports: crate::model::bt::PeerTransports::default(),
            use_dht: true,
            use_pex: true,
            use_lsd: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct BtSpec {
    pub id: u32,
    #[allow(dead_code)]
    pub source: String,
    pub meta: crate::bt::metainfo::TorrentMeta,
    pub save_dir: String,
    pub name: String,
    pub files: Vec<crate::model::BtFile>,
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
    pub super_seeding: bool,
    pub max_download_speed: u64,
    pub max_upload_speed: u64,
    pub tunables: BtTunables,
}

#[derive(Clone, Debug)]
pub struct VerifySpec {
    pub id: u32,
    pub path: String,
    pub final_path: String,
    pub sidecar_path: String,
    pub algo: &'static str,
    pub expected: String,
}

pub(crate) async fn run(
    spec: TaskSpec,
    shared: Arc<super::EngineShared>,
    cmd_rx: mpsc::Receiver<TaskCmd>,
    evt_tx: mpsc::Sender<Evt>,
) {
    match download(&spec, &shared, cmd_rx, &evt_tx).await {
        Flow::Completed => {}
        Flow::Paused(state) => {
            if state.sidecar.is_none() {
                let _ = Sidecar::remove(&state.sidecar_path);
            }
            let segments = state
                .sidecar
                .as_ref()
                .map(paused_segments)
                .unwrap_or_default();
            let _ = evt_tx
                .send(Evt::PausedDone {
                    id: spec.id,
                    downloaded: state.downloaded,
                    segments,
                })
                .await;
        }
        Flow::Cancelled => {
            let _ = evt_tx.send(Evt::Cancelled { id: spec.id }).await;
        }
        Flow::Failed(f, made_progress, sidecar) => {
            let (downloaded, segments) = match &sidecar {
                Some((sc, _)) => (sc.downloaded, paused_segments(sc)),
                None => (0, Vec::new()),
            };
            let _ = evt_tx
                .send(Evt::Failed {
                    id: spec.id,
                    kind: f.kind,
                    reason: f.reason,
                    retry_after: f.retry_after,
                    made_progress,
                    downloaded,
                    segments,
                })
                .await;
        }
        Flow::Invalidated => {
            if let Some(p) = &spec.sidecar_path {
                let _ = Sidecar::remove(p);
            }
            let _ = evt_tx.send(Evt::Invalidated { id: spec.id }).await;
        }
        Flow::OrphanRedirect => {
            let _ = evt_tx.send(Evt::OrphanRedirect { id: spec.id }).await;
        }
    }
}

fn paused_segments(sc: &Sidecar) -> Vec<(u64, u64, u64)> {
    sc.segments.iter().map(|&(s, c, _)| (s, c, c)).collect()
}

fn sidecar_path(save_dir: &str, name: &str) -> String {
    namegen::sidecar_path_of(save_dir, name)
}

enum Flow {
    Completed,
    Paused(PausedState),
    Cancelled,
    Failed(EngineFailure, bool, Option<(Sidecar, String)>),
    Invalidated,
    OrphanRedirect,
}

struct PausedState {
    downloaded: u64,
    sidecar: Option<Sidecar>,
    sidecar_path: String,
}

async fn emit(evt: &mpsc::Sender<Evt>, e: Evt) -> bool {
    evt.send(e).await.is_ok()
}

pub(crate) async fn verify(spec: VerifySpec, evt_tx: mpsc::Sender<Evt>) {
    let path = spec.path.clone();
    let algo_idx = checksum::algo_index_exact_or_default(spec.algo);
    let computed = tokio::task::spawn_blocking(move || checksum::digest_file(&path, algo_idx))
        .await
        .unwrap_or_else(|e| Err(format!("校验任务失败（{e}）")));
    match computed {
        Ok(hex) => {
            let ok = hex.eq_ignore_ascii_case(&spec.expected);
            if ok {
                let _ = tokio::fs::rename(&spec.path, &spec.final_path).await;
                let _ = Sidecar::remove(&spec.sidecar_path);
            }
            let _ = evt_tx
                .send(Evt::VerifyDone {
                    id: spec.id,
                    ok,
                    computed: hex,
                    expected: spec.expected,
                })
                .await;
        }
        Err(e) => {
            let _ = evt_tx
                .send(Evt::VerifyDone {
                    id: spec.id,
                    ok: false,
                    computed: e,
                    expected: spec.expected,
                })
                .await;
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::io::{BufReader, Write};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;
    use crate::engine::ConnActivity;
    use crate::model::sidecar::SidecarTask;
    use crate::model::FailKind;
    use crate::tests::support::{read_mock_request, serve_mock_body, stub_serve};

    pub(super) fn fill(buf: &mut [u8], start: u64) {
        for (i, b) in buf.iter_mut().enumerate() {
            *b = ((start as usize + i) % 251) as u8;
        }
    }

    fn assert_file_filled(dir: &std::path::Path, total: u64, msg: &str) {
        let data = std::fs::read(dir.join("f.bin")).unwrap();
        let mut expect = vec![0u8; total as usize];
        fill(&mut expect, 0);
        assert_eq!(data, expect, "{msg}");
    }

    pub(super) fn mock_server(total: u64, opts: Vec<(String, String)>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let conn_seq = Arc::new(AtomicU32::new(0));
        let opts = Arc::new(opts);
        let started = std::time::Instant::now();
        std::thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                let seq = conn_seq.fetch_add(1, Ordering::Relaxed);
                let opts = Arc::clone(&opts);
                std::thread::spawn(move || {
                    let mut w = conn.try_clone().unwrap();
                    let mut r = BufReader::new(conn);
                    let Some(range_header) = read_mock_request(&mut r) else {
                        return;
                    };
                    let want_status = opts
                        .iter()
                        .find(|(k, _)| k == "status")
                        .and_then(|(_, v)| v.parse::<u16>().ok());
                    if let Some(code) = want_status {
                        let _ = write!(w, "HTTP/1.1 {code} Injected\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                        return;
                    }
                    if opts
                        .iter()
                        .find(|(k, _)| k == "dropseq")
                        .and_then(|(_, v)| v.parse::<u32>().ok())
                        .is_some_and(|n| seq == n)
                    {
                        return;
                    }
                    if let Some(n) = opts
                        .iter()
                        .find(|(k, _)| k == "dropfirst")
                        .and_then(|(_, v)| v.parse::<u32>().ok())
                    {
                        if seq < n {
                            // 序号 < n 的连接 accept 后直接断（无响应）：构造
                            // 「连接反复失败且无进展」的重试耗尽场景
                            return;
                        }
                    }
                    if let Some((a, b)) = opts
                        .iter()
                        .find(|(k, _)| k == "429seq")
                        .and_then(|(_, v)| v.split_once('-'))
                        .and_then(|(a, b)| Some((a.parse::<u32>().ok()?, b.parse::<u32>().ok()?)))
                    {
                        if seq >= a && seq <= b {
                            // 序号落在 [a,b] 的连接回 429：构造 refused 学习 →
                            // capped 主动退出的链路（worker 全体 Ok 退出）
                            let _ = write!(
                                w,
                                "HTTP/1.1 429 Too Many Requests\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                            );
                            return;
                        }
                    }
                    let norange = opts.iter().any(|(k, _)| k == "norange");
                    let noclen = opts.iter().any(|(k, _)| k == "noclen");
                    let drophalf = opts.iter().any(|(k, _)| k == "drophalf");
                    let droponce = opts.iter().any(|(k, _)| k == "droponce");
                    if let Some(ms) = opts
                        .iter()
                        .find(|(k, _)| k == "dropuntil_ms")
                        .and_then(|(_, v)| v.parse::<u64>().ok())
                    {
                        if range_header.is_some()
                            && started.elapsed() < std::time::Duration::from_millis(ms)
                        {
                            return;
                        }
                    }
                    let (start, end, status) = match range_header
                        .as_deref()
                        .and_then(|v| v.strip_prefix("bytes="))
                    {
                        Some(rv) if !norange => {
                            let (a, b) = rv.split_once('-').unwrap();
                            let s = a.parse::<u64>().unwrap_or(0);
                            let e = if b.is_empty() {
                                total - 1
                            } else {
                                b.parse::<u64>().unwrap_or(total - 1).min(total - 1)
                            };
                            (s, e, 206)
                        }
                        _ => (0, total - 1, 200),
                    };
                    let len = end - start + 1;
                    let cl = if noclen {
                        String::new()
                    } else {
                        format!("Content-Length: {len}\r\n")
                    };
                    let cr = if status == 206 && !noclen {
                        format!("Content-Range: bytes {start}-{end}/{total}\r\n")
                    } else {
                        String::new()
                    };
                    let accept_ranges = if opts.iter().any(|(k, _)| k == "norange") {
                        ""
                    } else {
                        "Accept-Ranges: bytes\r\n"
                    };
                    let _ = write!(
                    w,
                    "HTTP/1.1 {status} OK\r\n{accept_ranges}ETag: \"mock-{total}\"\r\nLast-Modified: Mon, 09 Feb 2026 08:00:00 GMT\r\n{cl}{cr}Connection: close\r\n\r\n"
                );
                    let slow = opts.iter().any(|(k, _)| k == "slow");
                    let hold = opts.iter().any(|(k, _)| k == "hold");
                    if hold {
                        let mut sink = [0u8; 1];
                        let _ = std::io::Read::read(&mut r, &mut sink);
                        return;
                    }
                    let cut = drophalf || (droponce && seq == 0);
                    let limit = if cut { start + len / 2 } else { end + 1 };
                    serve_mock_body(&mut w, start, limit, slow.then_some(15), fill);
                });
            }
        });
        format!("http://{addr}/f.bin")
    }

    fn redirect_server(target: String, hits: Arc<AtomicU32>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        std::thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                let mut w = conn.try_clone().unwrap();
                let mut r = BufReader::new(conn);
                if read_mock_request(&mut r).is_none() {
                    return;
                }
                hits.fetch_add(1, Ordering::Relaxed);
                let _ = write!(
                    w,
                    "HTTP/1.1 302 Found\r\nLocation: {target}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
            }
        });
        format!("http://{addr}/f.bin")
    }

    async fn pump_until_done(rx: &mut mpsc::Receiver<Evt>, deadline: std::time::Instant) {
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::DownloadDone { .. })) => return,
                Ok(Some(Evt::Invalidated { .. })) => panic!("重定向链路不应失效"),
                Ok(Some(Evt::Failed { reason, .. })) => panic!("重定向链路不应失败: {reason}"),
                Err(_) => panic!("超时"),
                _ => {}
            }
        }
        panic!("超时");
    }

    fn spec_for(
        id: u32,
        url: &str,
        dir: &str,
        conc: usize,
        expected: Option<(&'static str, String)>,
    ) -> TaskSpec {
        TaskSpec {
            id,
            url: url.to_string(),
            save_dir: dir.to_string(),
            name: "f.bin".to_string(),
            concurrency: conc,
            min_split: 12 * 1024,
            protocol: Protocol::Http,
            expected_algo: expected.as_ref().map(|(a, _)| *a),
            expected_value: expected.as_ref().map(|(_, v)| v.clone()),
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

    fn test_shared_with_dl_rate(rate: u64) -> Arc<super::super::EngineShared> {
        Arc::new(super::super::EngineShared {
            client: reqwest::Client::builder().no_proxy().build().unwrap(),
            clients: std::sync::Mutex::new(std::collections::HashMap::new()),
            throttle_dl: Arc::new(super::super::throttle::Throttle::new(rate)),
            throttle_ul: Arc::new(super::super::throttle::Throttle::new(0)),
            http_dl: Arc::new(super::super::limiter::Limiter::new(
                (rate > 0).then_some(rate),
            )),
            host_limits: Arc::new(super::super::hosts::HostLimits::default()),
            blacklist: std::sync::Mutex::new(std::collections::HashSet::new()),
            blacklist_file: None,
            bt_ip_filter: std::sync::Arc::new(libtorrent::ip_filter::IpFilter::new()),
            upload_read_permits: Arc::new(tokio::sync::Semaphore::new(
                crate::model::config::DEFAULT_UPLOAD_READ_CONCURRENCY,
            )),
            bt_listener_std: std::net::TcpListener::bind("127.0.0.1:0").unwrap(),
            bt_listener: std::sync::OnceLock::new(),
            dht: None,
            lsd: None,
        })
    }

    fn throttle_free() -> Arc<super::super::EngineShared> {
        test_shared_with_dl_rate(0)
    }

    fn flat_sidecar(
        dir: &std::path::Path,
        id: u32,
        total: u64,
        committed: &[(u64, u64)],
    ) -> Sidecar {
        let mut tiles: Vec<(u64, u64, u64)> = Vec::new();
        let mut pos = 0u64;
        for (s, c) in committed {
            if *s > pos {
                tiles.push((pos, pos, *s));
            }
            let region_end = committed
                .iter()
                .map(|(n, _)| *n)
                .find(|n| *n > *s)
                .unwrap_or(total)
                .max(*c);
            tiles.push((*s, *c, region_end));
            pos = region_end;
        }
        if pos < total {
            tiles.push((pos, pos, total));
        }
        Sidecar::build(
            crate::model::sidecar::SidecarValidators {
                etag: Some(format!("\"mock-{total}\"")),
                etag_host: None,
                last_modified: Some("Mon, 09 Feb 2026 08:00:00 GMT".to_string()),
                digests: Vec::new(),
                by_digest: false,
            },
            total,
            &tiles,
            None,
            None,
            SidecarTask {
                id,
                added_at: 0,
                save_dir: dir.to_string_lossy().into_owned(),
                concurrency: 4,
                protocol: Protocol::Http,
            },
        )
    }

    fn seed_dynamic_sidecar(
        dir: &std::path::Path,
        total: u64,
        committed: &[(u64, u64)],
    ) -> Sidecar {
        let sc = flat_sidecar(dir, 1, total, committed);
        sc.save(dir.join("f.bin.ezr").to_str().unwrap()).unwrap();
        sc
    }

    fn sidecar_spec(id: u32, url: &str, dir: &std::path::Path, conc: usize) -> TaskSpec {
        let mut spec = spec_for(id, url, dir.to_str().unwrap(), conc, None);
        spec.sidecar = Some(Sidecar::load(dir.join("f.bin.ezr").to_str().unwrap()).unwrap());
        spec.sidecar_path = Some(dir.join("f.bin.ezr").to_str().unwrap().to_string());
        spec
    }
    fn launch_spec(
        spec: TaskSpec,
    ) -> (
        mpsc::Sender<TaskCmd>,
        mpsc::Receiver<Evt>,
        std::time::Instant,
    ) {
        launch_spec_with(spec, throttle_free(), 10)
    }
    fn launch_spec_with(
        spec: TaskSpec,
        shared: Arc<super::super::EngineShared>,
        deadline_secs: u64,
    ) -> (
        mpsc::Sender<TaskCmd>,
        mpsc::Receiver<Evt>,
        std::time::Instant,
    ) {
        let (tx, rx) = mpsc::channel::<Evt>(64);
        let (cmd_tx, cmd_rx) = mpsc::channel::<TaskCmd>(4);
        tokio::spawn(run(spec, shared, cmd_rx, tx));
        (
            cmd_tx,
            rx,
            std::time::Instant::now() + std::time::Duration::from_secs(deadline_secs),
        )
    }

    fn throttle_global_dl(rate: u64) -> Arc<super::super::EngineShared> {
        test_shared_with_dl_rate(rate)
    }

    async fn wait_download_done(
        rx: &mut mpsc::Receiver<Evt>,
        deadline: std::time::Instant,
    ) -> bool {
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::DownloadDone { .. })) => return true,
                Ok(Some(Evt::Failed { reason, .. })) => panic!("下载失败: {reason}"),
                _ => {}
            }
        }
        false
    }

    async fn timed_download(rx: &mut mpsc::Receiver<Evt>, deadline: std::time::Instant) -> f64 {
        let start = std::time::Instant::now();
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_secs(30), rx.recv()).await {
                Ok(Some(Evt::DownloadDone { .. })) => return start.elapsed().as_secs_f64(),
                Ok(Some(Evt::Invalidated { .. })) => panic!("限速链路不应失效"),
                Ok(Some(Evt::Failed { reason, .. })) => panic!("限速链路不应失败: {reason}"),
                Ok(None) => panic!("限速下载链路中断"),
                Err(_) => panic!("限速下载超时（已等 {:.1}s）", start.elapsed().as_secs_f64()),
                _ => {}
            }
        }
        panic!("限速下载超时");
    }

    #[tokio::test]
    async fn reconfigure_hot_adjusts_concurrency_and_completes() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-hot");
        let total: u64 = 2 * 1024 * 1024;
        let url = mock_server(total, vec![("slow".into(), String::new())]);
        let spec = spec_for(1, &url, dir.to_str().unwrap(), 1, None);
        let (cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 40);
        let mut hot = false;
        let mut max_conns = 0usize;
        let mut done = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Probed { .. })) => {
                    cmd_tx
                        .send(TaskCmd::Reconfigure {
                            concurrency: 4,
                            endpoint: None,
                            max_download_speed: 0,
                        })
                        .await
                        .unwrap();
                    hot = true;
                }
                Ok(Some(Evt::Progress { conns, .. })) => {
                    max_conns = max_conns.max(conns.len());
                }
                Ok(Some(Evt::DownloadDone { .. })) => {
                    done = true;
                    break;
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("下载失败: {reason}"),
                _ => {}
            }
        }
        assert!(hot, "Reconfigure 应在探测完成后发出");
        assert!(done, "热调后任务应完成");
        assert!(max_conns >= 2, "上调后活跃连接数应上升（峰值 {max_conns}）");
        let f = dir.join("f.bin");
        let meta = std::fs::metadata(&f).expect("目标文件在位");
        assert_eq!(meta.len(), total);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn reconfigure_scale_down_interrupts_inflight_immediately() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-scaledown");
        let total: u64 = 2 * 1024 * 1024;
        let url = mock_server(total, vec![("slow".into(), String::new())]);
        let spec = spec_for(3, &url, dir.to_str().unwrap(), 2, None);
        let (cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 40);
        let mut downgraded_at: Option<std::time::Instant> = None;
        let mut max_conns_after = 0usize;
        let mut last_downloaded: u64 = 0;
        let mut done = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Probed { .. })) => {
                    cmd_tx
                        .send(TaskCmd::Reconfigure {
                            concurrency: 1,
                            endpoint: None,
                            max_download_speed: 0,
                        })
                        .await
                        .unwrap();
                    downgraded_at = Some(std::time::Instant::now());
                }
                Ok(Some(Evt::Progress {
                    downloaded, conns, ..
                })) => {
                    assert!(
                        downloaded >= last_downloaded,
                        "已下载字节单调不减: {last_downloaded} -> {downloaded}"
                    );
                    last_downloaded = downloaded;
                    if let Some(t0) = downgraded_at {
                        if t0.elapsed() >= std::time::Duration::from_millis(600) {
                            max_conns_after = max_conns_after.max(conns.len());
                        }
                    }
                }
                Ok(Some(Evt::DownloadDone { .. })) => {
                    done = true;
                    break;
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("下载失败: {reason}"),
                _ => {}
            }
        }
        assert!(downgraded_at.is_some(), "下调命令应已发出");
        assert!(done, "下调后任务应完成");
        assert!(
            max_conns_after <= 1,
            "下调 600ms 后活跃连接数应 ≤ 1（got {max_conns_after}）"
        );
        let data = std::fs::read(dir.join("f.bin")).unwrap();
        let mut expect = vec![0u8; total as usize];
        fill(&mut expect, 0);
        assert_eq!(data, expect, "被中断段的数据应保留（文件逐字节一致）");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn task_speed_limit_throttles_single_conn() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-tl1");
        let total: u64 = 512 * 1024;
        let url = mock_server(total, vec![]);
        let mut spec = spec_for(1, &url, dir.to_str().unwrap(), 1, None);
        spec.task_max_download_speed = 100_000;
        let (_cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 40);
        let took = timed_download(&mut rx, deadline).await;
        assert!(
            took >= 4.0,
            "任务级限速 100KB/s 下载 512KiB 应 ≥4.0s（FR-05-05 burst 1.0s），实际 {took:.2}s"
        );
        assert_eq!(std::fs::metadata(dir.join("f.bin")).unwrap().len(), total);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn task_speed_limit_throttles_multi_conn_aggregate() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-tl4");
        let total: u64 = 512 * 1024;
        let url = mock_server(total, vec![]);
        let mut spec = spec_for(1, &url, dir.to_str().unwrap(), 4, None);
        spec.task_max_download_speed = 100_000;
        let (_cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 40);
        let took = timed_download(&mut rx, deadline).await;
        assert!(
            took >= 4.0,
            "4 连接聚合仍受任务级限速 100KB/s 约束，应 ≥4.0s（FR-05-05 burst 1.0s），实际 {took:.2}s"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn global_speed_limit_throttles_download() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-gtl");
        let total: u64 = 512 * 1024;
        let url = mock_server(total, vec![]);
        let spec = spec_for(1, &url, dir.to_str().unwrap(), 4, None);
        let (_cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_global_dl(100_000), 40);
        let took = timed_download(&mut rx, deadline).await;
        assert!(
            took >= 4.0,
            "全局限速 100KB/s（任务级 0）下载 512KiB 应 ≥4.0s（FR-05-05），实际 {took:.2}s"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn progress_task_bytes_live_within_block() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-live");
        let total: u64 = 1024 * 1024;
        let url = mock_server(total, vec![("slow".into(), String::new())]);
        let spec = spec_for(1, &url, dir.to_str().unwrap(), 1, None);
        let (_cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 40);
        let mut in_block_samples: Vec<u64> = Vec::new();
        let mut done = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Progress { downloaded, .. })) => {
                    if downloaded > 0 && downloaded < total {
                        in_block_samples.push(downloaded);
                    }
                }
                Ok(Some(Evt::DownloadDone { total: t, .. })) => {
                    assert_eq!(t, total);
                    done = true;
                    break;
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("下载失败: {reason}"),
                _ => {}
            }
        }
        assert!(done, "任务应完成");
        assert!(
            in_block_samples.len() >= 3,
            "块内应出现多个非零实时读数（got {}）",
            in_block_samples.len()
        );
        assert!(
            in_block_samples.windows(2).all(|w| w[0] < w[1]),
            "块内读数应严格递增: {in_block_samples:?}"
        );
        let data = std::fs::read(dir.join("f.bin")).unwrap();
        assert_eq!(data.len() as u64, total);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn ramp_limits_initial_connections_by_file_size() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-ramp");
        let total: u64 = 128 * 1024;
        let url = mock_server(total, vec![("slow".into(), String::new())]);
        let spec = spec_for(2, &url, dir.to_str().unwrap(), 8, None);
        let (_cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 40);
        let mut max_conns = 0usize;
        let mut done = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Progress { conns, .. })) => {
                    max_conns = max_conns.max(conns.len());
                }
                Ok(Some(Evt::DownloadDone { .. })) => {
                    done = true;
                    break;
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("下载失败: {reason}"),
                _ => {}
            }
        }
        assert!(done, "坡道下任务应完成");
        assert!(
            max_conns <= 2,
            "128KiB 文件坡道 = ceil(128KiB/64KiB) = 2 连接（got {max_conns}）"
        );
        let data = std::fs::read(dir.join("f.bin")).unwrap();
        let mut expect = vec![0u8; total as usize];
        fill(&mut expect, 0);
        assert_eq!(data, expect, "坡道路径文件内容应逐字节一致");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn end_to_end_resumable_download_completes() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-e2e");
        let total: u64 = 3 * 4096 + 1111;
        let url = mock_server(total, vec![]);
        let (_cmd_tx, mut rx, deadline) =
            launch_spec(spec_for(1, &url, dir.to_str().unwrap(), 4, None));
        let mut done = false;
        let mut probed = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::DownloadDone { total: t, .. })) => {
                    assert_eq!(t, total);
                    done = true;
                    break;
                }
                Ok(Some(Evt::Probed {
                    total: t,
                    resumable: true,
                    ..
                })) => {
                    assert_eq!(t, total);
                    probed = true;
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("下载失败: {reason}"),
                Ok(Some(_)) => {}
                _ => {}
            }
        }
        assert!(probed, "未收到探测事件");
        assert!(done, "未收到完成事件");
        let path = dir.join("f.bin");
        let data = std::fs::read(&path).unwrap();
        assert_eq!(data.len() as u64, total);
        let mut expect = vec![0u8; total as usize];
        fill(&mut expect, 0);
        assert_eq!(data, expect, "文件内容应逐字节一致");
        assert!(!dir.join("f.bin.ezr").exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn cancel_emits_cancelled_and_no_ghost_progress() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-e2e-cancel");
        let total: u64 = 3 * 4096 + 1111;
        let url = mock_server(total, vec![("hold".into(), String::new())]);
        let (tx, mut rx) = mpsc::channel::<Evt>(64);
        let shared = throttle_free();
        let (cmd_tx, cmd_rx) = mpsc::channel::<TaskCmd>(4);
        let spec = spec_for(9, &url, dir.to_str().unwrap(), 4, None);
        cmd_tx.send(TaskCmd::Cancel).await.unwrap();
        tokio::spawn(run(spec, shared, cmd_rx, tx));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let mut probed = false;
        let mut cancelled = false;
        let mut ghost = false;
        let mut done = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Probed { .. })) => probed = true,
                Ok(Some(Evt::Cancelled { .. })) => {
                    cancelled = true;
                    break;
                }
                Ok(Some(Evt::Progress { .. })) => ghost = true,
                Ok(Some(Evt::DownloadDone { .. })) => {
                    done = true;
                    break;
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("下载失败: {reason}"),
                Ok(Some(_)) => {}
                _ => {}
            }
        }
        assert!(!done, "取消后不应完成下载");
        assert!(!ghost, "取消后不应再有进度事件");
        let _ = probed;
        assert!(cancelled, "未收到取消确认事件（Evt::Cancelled）");
        assert!(!dir.join("f.bin").exists(), "取消不应产出最终文件");
        assert!(!dir.join("f.bin.ezr").exists(), "取消路径不应写 sidecar");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn norange_server_falls_back_single_stream() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-e2e2");
        let total: u64 = 512 * 1024;
        let url = mock_server(total, vec![("norange".to_string(), "1".to_string())]);
        let (_cmd_tx, mut rx, deadline) = launch_spec_with(
            spec_for(2, &url, dir.to_str().unwrap(), 4, None),
            throttle_free(),
            40,
        );
        let mut done = false;
        let mut non_resumable = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::DownloadDone { total: t, .. })) => {
                    assert_eq!(t, total);
                    done = true;
                    break;
                }
                Ok(Some(Evt::Probed { resumable, .. })) => {
                    if !resumable {
                        non_resumable = true;
                    }
                }
                Ok(Some(Evt::Toast(t))) => {
                    assert!(t.contains("单线程"), "降级提示应说明单线程: {t}");
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("下载失败: {reason}"),
                _ => {}
            }
        }
        assert!(non_resumable, "应学习到不支持续传并补发 Probed");
        assert!(done, "探测流收口/单流应完成");
        let data = std::fs::read(dir.join("f.bin")).unwrap();
        let mut expect = vec![0u8; total as usize];
        fill(&mut expect, 0);
        assert_eq!(data, expect);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn keep_name_restart_skips_dedupe() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-e2e4");
        let total: u64 = 9000;
        let url = mock_server(total, vec![]);
        std::fs::write(dir.join("f.bin.downloading"), b"stale").unwrap();

        let mut spec = spec_for(4, &url, dir.to_str().unwrap(), 2, None);
        spec.keep_name = true;
        let (cmd_tx, mut rx, deadline) = launch_spec(spec);
        let done = wait_download_done(&mut rx, deadline).await;
        assert!(done, "keep_name 重启应完成");
        assert!(
            dir.join("f.bin").exists(),
            "keep_name 重启应写回原名目标文件"
        );
        assert!(
            !dir.join("f.bin.1").exists() && !dir.join("f.bin.1.downloading").exists(),
            "keep_name 重启不得去重改名"
        );
        drop(cmd_tx);
        std::fs::remove_dir_all(&dir).ok();

        let dir2 = crate::model::testenv::uniq_tmp_dir("ezr-e2e7");
        std::fs::write(dir2.join("f.bin.downloading"), b"stale").unwrap();
        let (_cmd_tx, mut rx, deadline) =
            launch_spec(spec_for(5, &url, dir2.to_str().unwrap(), 2, None));
        let done = wait_download_done(&mut rx, deadline).await;
        assert!(done, "首次启动应完成");
        assert!(
            dir2.join("f.bin.1").exists(),
            "首次启动遇残留文件应去重到 f.bin.1"
        );
        std::fs::remove_dir_all(&dir2).ok();
    }

    #[tokio::test]
    async fn status_503_fails_transient() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-e2e3");
        let url = mock_server(1000, vec![("status".to_string(), "503".to_string())]);
        let (_cmd_tx, mut rx, deadline) = launch_spec_with(
            spec_for(3, &url, dir.to_str().unwrap(), 2, None),
            throttle_free(),
            40,
        );
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Failed { kind, reason, .. })) => {
                    assert_eq!(kind, FailKind::Transient, "503 应为可自动重试类: {reason}");
                    return;
                }
                Ok(Some(Evt::Toast(_))) => {}
                _ => {}
            }
        }
        panic!("503 应产生失败事件");
    }

    /// 外网实测死寂缺陷回归：服务器持续 429（refused 学习 → capped 退出链），
    /// worker 反复进出后任务必须在有界时间内终结（Done 或 Failed 皆可），
    /// 不得因兜底重连的身份自增超过并发配额而挂死（无连接无进展直到超时）。
    /// resume 路径（无探测流），429 覆盖 seq 1-30 之后恢复正常应答。
    /// 身份回收复用（外网死寂缺陷修复的核心决策点）：优先复用 ≤ 配额的已退出
    /// 身份，其次新额度，都不可得返回 None（不得给出 > 配额的身份——worker 的
    /// id>配额 自检会立即自毁，兜底重连空转）。
    #[test]
    fn take_id_reuses_exited_ids_within_quota() {
        let mut free = vec![5, 3, 9];
        let mut next = 10;
        assert_eq!(super::download::take_id(&mut free, &mut next, 8), Some(5));
        assert_eq!(free, vec![3, 9], "复用后应从回收集中移除");
        assert_eq!(super::download::take_id(&mut free, &mut next, 12), Some(3));
        assert_eq!(
            super::download::take_id(&mut free, &mut next, 12),
            Some(9),
            "回收身份 9 ≤ 配额 12 应优先复用"
        );
        assert_eq!(
            super::download::take_id(&mut free, &mut next, 12),
            Some(10),
            "回收集空后才用新额度"
        );
        assert_eq!(next, 11, "新额度应递增");
        assert_eq!(super::download::take_id(&mut free, &mut next, 12), Some(11));
        assert_eq!(
            super::download::take_id(&mut free, &mut next, 8),
            None,
            "新额度 12 超配额 8 且回收集空"
        );
    }

    #[tokio::test]
    async fn exhausted_workers_terminate_without_hang() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-reuse");
        let total: u64 = 512 * 1024;
        let url = mock_server(total, vec![("429seq".to_string(), "1-30".to_string())]);
        let mut content = vec![0u8; total as usize];
        fill(&mut content, 0);
        std::fs::write(dir.join("f.bin.downloading"), &content).unwrap();
        seed_dynamic_sidecar(&dir, total, &[]);
        let spec = sidecar_spec(1, &url, &dir, 8);
        let (_cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        let mut done = false;
        let mut failed = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_secs(2), rx.recv()).await {
                Ok(Some(Evt::DownloadDone { total: t, .. })) => {
                    assert_eq!(t, total);
                    done = true;
                    break;
                }
                Ok(Some(Evt::Failed { .. })) => {
                    failed = true;
                    break;
                }
                _ => {}
            }
        }
        assert!(
            done || failed,
            "任务必须在 60s 内终结：worker 反复退出后兜底重连不得挂死"
        );
        if done {
            assert_eq!(std::fs::metadata(dir.join("f.bin")).unwrap().len(), total);
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn verify_computes_matching_digest() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-e2e8");
        let total: u64 = 2 * 4096;
        let url = mock_server(total, vec![]);
        let (_cmd_tx, mut rx, deadline) =
            launch_spec(spec_for(4, &url, dir.to_str().unwrap(), 2, None));
        loop {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::DownloadDone { .. })) => break,
                Ok(Some(Evt::Failed { reason, .. })) => panic!("下载失败: {reason}"),
                Err(_) => panic!("超时"),
                _ => {}
            }
            if std::time::Instant::now() > deadline {
                panic!("超时");
            }
        }
        let final_path = dir.join("f.bin");
        let dl = dir.join("f.bin.downloading");
        std::fs::rename(&final_path, &dl).unwrap();
        let digest = checksum::digest_file(dl.to_str().unwrap(), 3).unwrap();
        let vspec = VerifySpec {
            id: 4,
            path: dl.to_str().unwrap().to_string(),
            final_path: final_path.to_str().unwrap().to_string(),
            sidecar_path: dir.join("f.bin.ezr").to_str().unwrap().to_string(),
            algo: "SHA-256",
            expected: digest.clone(),
        };
        let (tx2, mut rx2) = mpsc::channel::<Evt>(8);
        verify(vspec, tx2).await;
        match rx2.recv().await {
            Some(Evt::VerifyDone {
                ok: true, computed, ..
            }) => assert_eq!(computed, digest),
            other => panic!("校验应通过: {other:?}"),
        }
        assert!(final_path.exists(), "通过后应 rename 到最终名");
        assert!(!dl.exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn sidecar_resume_continues_from_breakpoint() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-e2e5");
        let total: u64 = 4 * 4096;
        let url = mock_server(total, vec![("slow".into(), String::new())]);
        let mut content = vec![0u8; total as usize];
        fill(&mut content, 0);
        std::fs::write(dir.join("f.bin.downloading"), &content).unwrap();
        seed_dynamic_sidecar(&dir, total, &[(0, 6000)]);
        // v1.66：16KB 断点续传在全速 loopback 下微秒级完成，100ms 进度 tick
        // 可能一次都不触发（select 竞速）——slow 桩（~530KB/s）+ 10ms 进度 tick
        // 使下载跨越 ≥3 个 tick，断点续传的 Progress 观察确定化
        let mut spec5 = sidecar_spec(5, &url, &dir, 2);
        spec5.progress_tick_ms = 10;
        let (_cmd_tx, mut rx, deadline) = launch_spec_with(spec5, throttle_free(), 40);
        let mut resumed_progress = None;
        loop {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Progress { downloaded, .. })) => {
                    resumed_progress.get_or_insert(downloaded);
                }
                Ok(Some(Evt::DownloadDone { total: t, .. })) => {
                    assert_eq!(t, total);
                    break;
                }
                Ok(Some(Evt::Invalidated { .. })) => panic!("一致快照不应失效"),
                Ok(Some(Evt::Failed { reason, .. })) => panic!("下载失败: {reason}"),
                Err(_) => panic!("超时"),
                _ => {}
            }
            if std::time::Instant::now() > deadline {
                panic!("超时");
            }
        }
        assert!(
            resumed_progress.unwrap_or(0) >= 6000,
            "应从断点续传: {resumed_progress:?}"
        );
        let data = std::fs::read(dir.join("f.bin")).unwrap();
        let mut expect = vec![0u8; total as usize];
        fill(&mut expect, 0);
        assert_eq!(data, expect);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn full_sidecar_no_checksum_finalizes_without_transfer() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-e2e-full-sc");
        let total: u64 = 4 * 4096;
        let url = mock_server(total, vec![("hold".into(), String::new())]);
        std::fs::write(dir.join("f.bin.downloading"), vec![0xAB; total as usize]).unwrap();
        seed_dynamic_sidecar(&dir, total, &[(0, total)]);
        let (_cmd_tx, mut rx, deadline) = launch_spec(sidecar_spec(6, &url, &dir, 2));
        loop {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::DownloadDone { total: t, .. })) => {
                    assert_eq!(t, total);
                    break;
                }
                Ok(Some(Evt::Invalidated { .. })) => panic!("一致快照不应失效"),
                Ok(Some(Evt::Failed { reason, .. })) => panic!("下载失败: {reason}"),
                Err(_) => panic!("超时"),
                _ => {}
            }
            if std::time::Instant::now() > deadline {
                panic!("超时");
            }
        }
        let data = std::fs::read(dir.join("f.bin")).unwrap();
        assert_eq!(
            data,
            vec![0xAB; total as usize],
            "预写内容必须原样保留（误重传会被 fill 模式覆盖）"
        );
        assert!(!dir.join("f.bin.downloading").exists());
        assert!(!dir.join("f.bin.ezr").exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn changed_etag_invalidates_sidecar() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-e2e6");
        let total: u64 = 2 * 4096;
        let url = mock_server(total, vec![]);
        let mut sc = flat_sidecar(&dir, 6, total, &[(0, 100)]);
        sc.validators.etag = Some("\"stale\"".to_string());
        sc.validators.last_modified = None;
        sc.save(dir.join("f.bin.ezr").to_str().unwrap()).unwrap();
        let (_cmd_tx, mut rx, deadline) = launch_spec(sidecar_spec(6, &url, &dir, 1));
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Invalidated { .. })) => return,
                Ok(Some(Evt::Failed { reason, .. })) => panic!("不应失败: {reason}"),
                _ => {}
            }
        }
        panic!("应回报一致性失效");
    }

    #[tokio::test]
    async fn orphan_sidecar_mismatch_redirects_and_preserves_orphan() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-orphan-redirect");
        let total: u64 = 2 * 4096;
        let url = mock_server(total, vec![]);
        let mut sc = flat_sidecar(&dir, 99, total, &[(0, 100)]);
        sc.validators.etag = Some("\"stale\"".to_string());
        sc.validators.last_modified = None;
        sc.save(dir.join("f.bin.ezr").to_str().unwrap()).unwrap();
        let mut spec = sidecar_spec(7, &url, &dir, 1);
        spec.resume_orphan = true;
        let (_cmd_tx, mut rx, deadline) = launch_spec(spec);
        let mut redirected = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::OrphanRedirect { .. })) => {
                    redirected = true;
                    break;
                }
                Ok(Some(Evt::Invalidated { .. })) => {
                    panic!("孤儿臂探测不符必须改道而非原地作废（v1.46）")
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("不应失败: {reason}"),
                _ => {}
            }
        }
        assert!(redirected, "应回报孤儿改道");
        assert!(
            dir.join("f.bin.ezr").exists(),
            "孤儿 sidecar 原样保留、系统不自动删除（v1.46 操作者裁定）"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn orphan_sidecar_match_resumes_and_adopts() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-orphan-adopt");
        let total: u64 = 4 * 4096;
        let url = mock_server(total, vec![("slow".into(), String::new())]);
        let mut content = vec![0u8; total as usize];
        fill(&mut content, 0);
        std::fs::write(dir.join("f.bin.downloading"), &content).unwrap();
        seed_dynamic_sidecar(&dir, total, &[(0, 6000)]);
        // v1.66：同 sidecar_resume_continues 断点观察确定化（slow 桩 + 10ms tick）
        let mut spec = sidecar_spec(7, &url, &dir, 2);
        spec.resume_orphan = true;
        spec.progress_tick_ms = 10;
        let (_cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 40);
        let mut resumed_progress = None;
        loop {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::OrphanRedirect { .. })) => {
                    panic!("探测相符不得改道（01-resume-sidecar-13 口径）")
                }
                Ok(Some(Evt::Invalidated { .. })) => panic!("一致快照不应失效"),
                Ok(Some(Evt::Progress { downloaded, .. })) => {
                    resumed_progress.get_or_insert(downloaded);
                }
                Ok(Some(Evt::DownloadDone { total: t, .. })) => {
                    assert_eq!(t, total);
                    break;
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("下载失败: {reason}"),
                Err(_) => {}
                _ => {}
            }
            if std::time::Instant::now() > deadline {
                panic!("超时");
            }
        }
        assert!(
            resumed_progress.unwrap_or(0) >= 6000,
            "孤儿相符应从断点原地接续: {resumed_progress:?}"
        );
        let data = std::fs::read(dir.join("f.bin")).unwrap();
        let mut expect = vec![0u8; total as usize];
        fill(&mut expect, 0);
        assert_eq!(data, expect);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn engine_start_replaces_live_supervisor() {
        let total: u64 = 3 * 1024 * 1024;
        let url = mock_server(total, vec![("slow".into(), String::new())]);
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-replace");
        let shared = throttle_free();
        let mut tasks: std::collections::HashMap<u32, mpsc::Sender<TaskCmd>> =
            std::collections::HashMap::new();
        let (evt_tx, mut evt_rx) = mpsc::channel::<Evt>(256);
        let mut spec = spec_for(7, &url, dir.to_str().unwrap(), 1, None);
        spec.keep_name = true;
        crate::engine::start_task(&mut tasks, spec.clone(), &shared, &evt_tx);
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        crate::engine::start_task(&mut tasks, spec, &shared, &evt_tx);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let mut cancelled = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), evt_rx.recv()).await {
                Ok(Some(Evt::Cancelled { id: 7 })) => {
                    cancelled = true;
                    break;
                }
                Ok(Some(_)) => {}
                _ => break,
            }
        }
        assert!(
            cancelled,
            "同任务 id 重复 Start：存活旧 supervisor 必须被替换取消"
        );
        let done_deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let mut done_count = 0usize;
        while std::time::Instant::now() < done_deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), evt_rx.recv()).await {
                Ok(Some(Evt::DownloadDone { id: 7, .. })) => done_count += 1,
                Ok(Some(Evt::Failed { reason, .. })) => panic!("替换后不应失败: {reason}"),
                Ok(Some(_)) => {}
                Ok(None) => break,
                Err(_) => {}
            }
        }
        assert_eq!(
            done_count, 1,
            "替换后恰好一个 supervisor 完成（无双开双完成）"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    fn slow_first_fail_server(total: u64, delay_ms: u64) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        std::thread::spawn(move || {
            let mut first = true;
            for conn in listener.incoming().flatten() {
                let mut w = conn.try_clone().unwrap();
                let mut r = BufReader::new(conn);
                let Some(range_header) = read_mock_request(&mut r) else {
                    return;
                };
                if first {
                    first = false;
                    std::thread::sleep(std::time::Duration::from_millis(delay_ms));
                    let _ = write!(
                        w,
                        "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    );
                    continue;
                }
                let (start, end) = match range_header
                    .as_deref()
                    .and_then(|v| v.strip_prefix("bytes="))
                {
                    Some(rv) => {
                        let (a, b) = rv.split_once('-').unwrap();
                        let s = a.parse::<u64>().unwrap_or(0);
                        let e = if b.is_empty() {
                            total - 1
                        } else {
                            b.parse::<u64>().unwrap_or(total - 1).min(total - 1)
                        };
                        (s, e)
                    }
                    _ => (0, total - 1),
                };
                let len = end - start + 1;
                let _ = write!(
                    w,
                    "HTTP/1.1 206 Partial Content\r\nAccept-Ranges: bytes\r\nETag: \"mock-{total}\"\r\nLast-Modified: Mon, 09 Feb 2026 08:00:00 GMT\r\nContent-Length: {len}\r\nContent-Range: bytes {start}-{end}/{total}\r\nConnection: close\r\n\r\n"
                );
                let mut buf = vec![0u8; 8192];
                let mut pos = start;
                while pos <= end {
                    let n = (end - pos + 1).min(8192) as usize;
                    fill(&mut buf[..n], pos);
                    if w.write_all(&buf[..n]).is_err() {
                        break;
                    }
                    pos += n as u64;
                }
            }
        });
        format!("http://{addr}/f.bin")
    }

    #[tokio::test]
    async fn probe_phase_replace_never_yields_late_failed() {
        let total: u64 = 256 * 1024;
        let url = slow_first_fail_server(total, 2_000);
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-probe-replace");
        let shared = throttle_free();
        let mut tasks: std::collections::HashMap<u32, mpsc::Sender<TaskCmd>> =
            std::collections::HashMap::new();
        let (evt_tx, mut evt_rx) = mpsc::channel::<Evt>(256);
        let mut spec = spec_for(9, &url, dir.to_str().unwrap(), 1, None);
        spec.keep_name = true;
        crate::engine::start_task(&mut tasks, spec.clone(), &shared, &evt_tx);
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        crate::engine::start_task(&mut tasks, spec, &shared, &evt_tx);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
        let (mut cancelled, mut done) = (false, false);
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), evt_rx.recv()).await {
                Ok(Some(Evt::Cancelled { id: 9 })) => cancelled = true,
                Ok(Some(Evt::DownloadDone { id: 9, .. })) => {
                    done = true;
                    break;
                }
                Ok(Some(Evt::Failed { id: 9, reason, .. })) => {
                    panic!("替换后的存活旧 supervisor 不得补发迟到 Failed: {reason}")
                }
                Ok(Some(_)) => {}
                Ok(None) => break,
                Err(_) => {}
            }
        }
        assert!(done, "替换后的新 supervisor 应完成下载");
        assert!(
            cancelled,
            "探测期替换必须即时取消旧 supervisor（Cancelled 事件）"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn paused_segments_project_committed_regions() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-sup-sd");
        let sc = flat_sidecar(&dir, 1, 3 * 4096, &[(0, 4096), (4096, 4096 + 1904)]);
        let segs = paused_segments(&sc);
        assert_eq!(
            segs,
            vec![(0, 4096, 4096), (4096, 4096 + 1904, 4096 + 1904)],
            "暂停投影 = (start, cursor, cursor)，尾段吸收到文件尾"
        );
    }

    #[tokio::test]
    async fn workers_refollow_redirects_from_original_url() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-v128-redir-multi");
        let total: u64 = 4 * 1024 * 1024;
        let file_url = mock_server(total, vec![]);
        let hits = Arc::new(AtomicU32::new(0));
        let origin = redirect_server(file_url.clone(), hits.clone());
        let spec = spec_for(9, &origin, dir.to_str().unwrap(), 2, None);
        let (_cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        pump_until_done(&mut rx, deadline).await;
        assert_file_filled(&dir, total, "经重定向链路下载内容完整");
        assert!(
            hits.load(Ordering::Relaxed) >= 2,
            "每个数据请求都从原始 URL 独立跟跳转（探测 1 + 数据请求 ≥1，got {}）",
            hits.load(Ordering::Relaxed)
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn single_stream_resume_refollows_from_original_url() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-v128-redir-resume");
        let total: u64 = 4096;
        let file_url = mock_server(total, vec![]);
        let hits = Arc::new(AtomicU32::new(0));
        let origin = redirect_server(file_url.clone(), hits.clone());
        let mut content = vec![0u8; total as usize];
        fill(&mut content, 0);
        std::fs::write(dir.join("f.bin.downloading"), &content).unwrap();
        seed_dynamic_sidecar(&dir, total, &[(0, 1904)]);
        let spec = sidecar_spec(10, &origin, &dir, 1);
        let (_cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        pump_until_done(&mut rx, deadline).await;
        assert_file_filled(&dir, total, "续传后文件字节完整");
        assert_eq!(
            hits.load(Ordering::Relaxed),
            2,
            "重定向命中 = 续传探测 1 + 数据请求 1（续传同样从原始 URL 独立跟跳转，v1.28）"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn pause_folds_progress_into_ledger() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-ss-pause");
        let total: u64 = 1024 * 1024;
        let url = mock_server(total, vec![("slow".into(), String::new())]);
        let spec = spec_for(1, &url, dir.to_str().unwrap(), 1, None);
        let (cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 40);
        let mut paused_at = 0u64;
        let mut pause_sent = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Progress { downloaded, .. }))
                    if !pause_sent && downloaded >= 64 * 1024 =>
                {
                    let _ = cmd_tx.send(TaskCmd::Pause).await;
                    pause_sent = true;
                }
                Ok(Some(Evt::PausedDone { downloaded, .. })) => {
                    paused_at = downloaded;
                    break;
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("慢速流不应失败: {reason}"),
                _ => {}
            }
        }
        assert!(
            paused_at > 0 && paused_at < total,
            "暂停应折叠真实进度（{paused_at}/{total}）"
        );
        let sc = Sidecar::load(dir.join("f.bin.ezr").to_str().unwrap()).expect("暂停台账落盘");
        assert_eq!(sc.version, crate::model::sidecar::SIDECAR_VERSION);
        assert_eq!(sc.downloaded, paused_at, "台账字节 = PausedDone 字节");
        let spec2 = sidecar_spec(1, &url, &dir, 1);
        let (_tx2, mut rx2, deadline2) = launch_spec_with(spec2, throttle_free(), 40);
        let mut done = false;
        let mut first = true;
        while std::time::Instant::now() < deadline2 {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx2.recv()).await {
                Ok(Some(Evt::Progress { downloaded, .. })) => {
                    if first {
                        assert!(downloaded >= paused_at, "恢复进度不得回退");
                        first = false;
                    }
                }
                Ok(Some(Evt::DownloadDone { .. })) => {
                    done = true;
                    break;
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("恢复不应失败: {reason}"),
                _ => {}
            }
        }
        assert!(done, "暂停恢复应完成");
        assert_file_filled(&dir, total, "恢复后文件字节完整");
        std::fs::remove_dir_all(&dir).ok();
    }

    fn logging_mock_server(
        total: u64,
        norange: bool,
        noclen: bool,
        slow_ms: Option<u64>,
        log: Arc<std::sync::Mutex<Vec<Option<String>>>>,
    ) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        std::thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                let log = Arc::clone(&log);
                std::thread::spawn(move || {
                    let mut w = conn.try_clone().unwrap();
                    let mut r = BufReader::new(conn);
                    let Some(range_header) = read_mock_request(&mut r) else {
                        return;
                    };
                    log.lock().unwrap().push(range_header.clone());
                    let (start, end, status) = match range_header
                        .as_deref()
                        .and_then(|v| v.strip_prefix("bytes="))
                    {
                        Some(rv) if !norange => {
                            let (a, b) = rv.split_once('-').unwrap();
                            let s = a.parse::<u64>().unwrap_or(0);
                            let e = if b.is_empty() {
                                total - 1
                            } else {
                                b.parse::<u64>().unwrap_or(total - 1).min(total - 1)
                            };
                            (s, e, 206)
                        }
                        _ => (0, total - 1, 200),
                    };
                    let len = end - start + 1;
                    let cl = if noclen {
                        String::new()
                    } else {
                        format!("Content-Length: {len}\r\n")
                    };
                    let cr = if status == 206 && !noclen {
                        format!("Content-Range: bytes {start}-{end}/{total}\r\n")
                    } else {
                        String::new()
                    };
                    let accept = if norange {
                        ""
                    } else {
                        "Accept-Ranges: bytes\r\n"
                    };
                    let _ = write!(
                        w,
                        "HTTP/1.1 {status} OK\r\n{accept}ETag: \"mock-{total}\"\r\nLast-Modified: Mon, 09 Feb 2026 08:00:00 GMT\r\n{cl}{cr}Connection: close\r\n\r\n"
                    );
                    serve_mock_body(&mut w, start, end + 1, slow_ms, fill);
                });
            }
        });
        format!("http://{addr}/f.bin")
    }

    type HitLog = Arc<std::sync::Mutex<Vec<Option<String>>>>;

    fn single_source(tag: &str, total: u64) -> (std::path::PathBuf, String, HitLog) {
        let dir = crate::model::testenv::uniq_tmp_dir(tag);
        let hits = Arc::new(std::sync::Mutex::new(Vec::new()));
        let url = logging_mock_server(total, false, true, Some(15), Arc::clone(&hits));
        (dir, url, hits)
    }

    fn switch_endpoint_cmd(proxy_url: &str) -> TaskCmd {
        TaskCmd::Reconfigure {
            concurrency: 4,
            endpoint: Some(ProxyEndpoint {
                url: proxy_url.to_string(),
                kind: crate::model::config::ProxyKind::Http,
                username: None,
                password: None,
            }),
            max_download_speed: 0,
        }
    }

    async fn pump_hot_switch(
        rx: &mut mpsc::Receiver<Evt>,
        cmd_tx: &mpsc::Sender<TaskCmd>,
        deadline: std::time::Instant,
        proxy_url: &str,
        switch_at: u64,
    ) -> bool {
        let mut last = 0u64;
        let mut switched = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Progress { downloaded, .. })) => {
                    assert!(
                        downloaded >= last,
                        "进度单调不减（D108）: {last} → {downloaded}"
                    );
                    last = downloaded;
                    if !switched && downloaded >= switch_at {
                        let _ = cmd_tx.send(switch_endpoint_cmd(proxy_url)).await;
                        switched = true;
                    }
                }
                Ok(Some(Evt::DownloadDone { .. })) => return switched,
                Ok(Some(Evt::Failed { reason, .. })) => panic!("端点热切不应失败: {reason}"),
                _ => {}
            }
        }
        panic!("deadline 内未完成（switched={switched}, last={last}）");
    }

    #[tokio::test]
    async fn noclen_hot_switch_reissues_full_get_via_new_endpoint() {
        // D108 无长度臂：单流运行中端点热切确定 → 在传体弃置 + 新端点完整 GET
        // + 跳过已落盘前缀续写（进度单调不减、字节完整）
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-d108-noclen");
        let total: u64 = 2 * 1024 * 1024;
        let hits_a = Arc::new(std::sync::Mutex::new(Vec::new()));
        let url = logging_mock_server(total, false, true, Some(15), Arc::clone(&hits_a));
        let hits_b = Arc::new(std::sync::Mutex::new(Vec::new()));
        let proxy_url = proxy_mock_server(total, Arc::clone(&hits_b));
        let spec = spec_for(1, &url, dir.to_str().unwrap(), 4, None);
        let (cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        let switched = pump_hot_switch(&mut rx, &cmd_tx, deadline, &proxy_url, 384 * 1024).await;
        assert!(switched, "应已触发端点热切");
        assert_file_filled(&dir, total, "热切后文件字节完整");
        let b = hits_b.lock().unwrap().clone();
        assert_eq!(b.len(), 1, "新端点恰收 1 条完整 GET: {b:?}");
        assert!(b[0].is_none(), "重发形态 = 无 Range 完整 GET: {:?}", b[0]);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn norange_hot_switch_fallback_preserves_progress() {
        // D108 NoRanges 收口臂：norange 探测流吸收运行中端点热切 → ep 弃置级联
        // NoRanges 回退 → 回退探测以新端点完整 GET + 跳过已落盘前缀（进度单调不减）
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-d108-norange");
        let total: u64 = 2 * 1024 * 1024;
        let hits_a = Arc::new(std::sync::Mutex::new(Vec::new()));
        let url = logging_mock_server(total, true, false, Some(15), Arc::clone(&hits_a));
        let hits_b = Arc::new(std::sync::Mutex::new(Vec::new()));
        let proxy_url = proxy_mock_server_slow(total, Arc::clone(&hits_b), Some(15));
        let spec = spec_for(1, &url, dir.to_str().unwrap(), 4, None);
        let (cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        let switched = pump_hot_switch(&mut rx, &cmd_tx, deadline, &proxy_url, 256 * 1024).await;
        assert!(switched, "应已触发端点热切");
        assert_file_filled(&dir, total, "热切回退后文件字节完整");
        let b = hits_b.lock().unwrap().clone();
        assert_eq!(
            b.len(),
            1,
            "新端点恰收 1 条完整 GET（无 Range 重发）: {b:?}"
        );
        assert!(b[0].is_none(), "重发形态 = 无 Range 完整 GET: {:?}", b[0]);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn single_stream_reconfigure_same_endpoint_keeps_stream() {
        // 端点值比较门：同值 Reconfigure 不重发（连接数守恒）
        let total: u64 = 1024 * 1024;
        let (dir, url, hits_a) = single_source("ezr-d108-same-ep", total);
        let spec = spec_for(1, &url, dir.to_str().unwrap(), 4, None);
        let (cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        let mut last = 0u64;
        let mut switched = false;
        let mut done = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Progress { downloaded, .. })) => {
                    assert!(downloaded >= last, "进度单调不减: {last} → {downloaded}");
                    last = downloaded;
                    if last > 0 && !switched {
                        let _ = cmd_tx
                            .send(TaskCmd::Reconfigure {
                                concurrency: 2,
                                endpoint: None,
                                max_download_speed: 0,
                            })
                            .await;
                        switched = true;
                    }
                }
                Ok(Some(Evt::DownloadDone { .. })) => {
                    done = true;
                    break;
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("同值热调不应失败: {reason}"),
                _ => {}
            }
        }
        assert!(done, "deadline 内未完成");
        let a = hits_a.lock().unwrap().clone();
        assert_eq!(a.len(), 1, "同值 Reconfigure 不应重发连接: {a:?}");
        assert_file_filled(&dir, total, "同值热调后文件字节完整");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn single_stream_reissue_failure_fails_task() {
        // D108 重发失败 = 任务级失败（auto_retry 应用层接管）
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-d108-dead-ep");
        let total: u64 = 1024 * 1024;
        let hits_a = Arc::new(std::sync::Mutex::new(Vec::new()));
        let url = logging_mock_server(total, false, true, Some(15), Arc::clone(&hits_a));
        let dead = TcpListener::bind("127.0.0.1:0").unwrap();
        let dead_addr = dead.local_addr().unwrap().to_string();
        drop(dead);
        let spec = spec_for(1, &url, dir.to_str().unwrap(), 4, None);
        let (cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        let mut failed = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Progress { downloaded, .. })) if downloaded > 0 => {
                    let _ = cmd_tx
                        .send(switch_endpoint_cmd(&format!("http://{dead_addr}")))
                        .await;
                }
                Ok(Some(Evt::Failed { .. })) => {
                    failed = true;
                    break;
                }
                _ => {}
            }
        }
        assert!(failed, "重发失败应升级任务级失败");
        assert!(
            dir.join("f.bin.downloading").exists() || dir.join("f.bin").exists(),
            "失败后已写字节保留"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    fn proxy_mock_server(total: u64, log: Arc<std::sync::Mutex<Vec<Option<String>>>>) -> String {
        proxy_mock_server_slow(total, log, None)
    }

    fn proxy_mock_server_slow(
        total: u64,
        log: Arc<std::sync::Mutex<Vec<Option<String>>>>,
        slow_ms: Option<u64>,
    ) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        std::thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                let log = Arc::clone(&log);
                std::thread::spawn(move || {
                    let mut w = conn.try_clone().unwrap();
                    let mut r = BufReader::new(conn);
                    let Some(range_header) = read_mock_request(&mut r) else {
                        return;
                    };
                    log.lock().unwrap().push(range_header);
                    let _ = write!(
                        w,
                        "HTTP/1.1 200 OK\r\nETag: \"mock-{total}\"\r\nLast-Modified: Mon, 09 Feb 2026 08:00:00 GMT\r\nContent-Length: {total}\r\nConnection: close\r\n\r\n"
                    );
                    serve_mock_body(&mut w, 0, total, slow_ms, fill);
                });
            }
        });
        format!("http://{addr}")
    }

    #[tokio::test]
    async fn norange_resume_takes_fresh_path_and_completes() {
        // norange 服务器上的台账恢复：resume 探测（bytes=0-0）回 200 = 无 Range
        // 证据（§3 NO 学习）→ NoRanges 不可保臂（FR-05-12）删台账走 fresh 单流
        // ——否则恢复走 Range 通道在 norange 服务器上 200→RangesUnavailable
        // 无限循环永不完成（DE-03 实录）。
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-ss-norange-resume");
        let total: u64 = 512 * 1024;
        let url = mock_server(
            total,
            vec![
                ("norange".into(), String::new()),
                ("slow".into(), String::new()),
            ],
        );
        let spec = spec_for(1, &url, dir.to_str().unwrap(), 1, None);
        let (cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 40);
        let mut pause_sent = false;
        let mut paused = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Progress { downloaded, .. }))
                    if !pause_sent && downloaded >= 64 * 1024 =>
                {
                    let _ = cmd_tx.send(TaskCmd::Pause).await;
                    pause_sent = true;
                }
                Ok(Some(Evt::PausedDone { .. })) => {
                    paused = true;
                    break;
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("单流暂停前不应失败: {reason}"),
                _ => {}
            }
        }
        assert!(paused, "norange 单流应可暂停");
        assert!(
            Sidecar::load(dir.join("f.bin.ezr").to_str().unwrap()).is_some(),
            "暂停台账应落盘（批次 5 语义；norange 不可续性由恢复探测裁决）"
        );
        drop(cmd_tx);
        let mut spec2 = spec_for(1, &url, dir.to_str().unwrap(), 1, None);
        spec2.keep_name = true;
        let (_tx2, mut rx2, deadline2) = launch_spec_with(spec2, throttle_free(), 40);
        let done = wait_download_done(&mut rx2, deadline2).await;
        assert!(done, "norange 恢复应经 fresh 单流完成（不 200 循环）");
        assert_file_filled(&dir, total, "恢复后文件字节完整");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn inplace_retry_absorbs_single_midstream_drop() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-ss-resume");
        let total: u64 = 512 * 1024;
        let url = mock_server(total, vec![("droponce".into(), String::new())]);
        let spec1 = spec_for(1, &url, dir.to_str().unwrap(), 4, None);
        let (_tx, mut rx, deadline) = launch_spec_with(spec1, throttle_free(), 40);
        pump_until_done(&mut rx, deadline).await;
        let data = std::fs::read(dir.join("f.bin")).expect("完成文件在位");
        assert_eq!(
            data.len() as u64,
            total,
            "单次半途断连应被原地重试吸收（FR-05-03）"
        );
        let mut expect = vec![0u8; total as usize];
        fill(&mut expect, 0);
        assert_eq!(data, expect, "吸收重试后字节完整");
        std::fs::remove_dir_all(&dir).ok();
    }

    /// 探测流先送半截即断、其后所有数据请求一律 503（无 Retry-After）：
    /// 连接级重试耗尽（无进展重置）→ 任务级 Transient 失败，台账携带已落盘字节。
    fn half_probe_then_503(total: u64) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        std::thread::spawn(move || {
            let mut first = true;
            for conn in listener.incoming().flatten() {
                let mut w = conn.try_clone().unwrap();
                let mut r = BufReader::new(conn);
                if read_mock_request(&mut r).is_none() {
                    return;
                }
                if first {
                    first = false;
                    let _ = write!(
                        w,
                        "HTTP/1.1 200 OK\r\nAccept-Ranges: bytes\r\nETag: \"mock-{total}\"\r\nLast-Modified: Mon, 09 Feb 2026 08:00:00 GMT\r\nContent-Length: {total}\r\nConnection: close\r\n\r\n"
                    );
                    let half = total / 2;
                    let mut buf = vec![0u8; 8192];
                    let mut pos = 0;
                    while pos < half {
                        let n = (half - pos).min(8192) as usize;
                        fill(&mut buf[..n], pos);
                        if w.write_all(&buf[..n]).is_err() {
                            break;
                        }
                        pos += n as u64;
                    }
                    continue;
                }
                let _ = write!(
                    w,
                    "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
            }
        });
        format!("http://{addr}/f.bin")
    }

    #[tokio::test]
    async fn persistent_drop_escalates_then_retry_resumes_without_restart() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-ss-escalate");
        let total: u64 = 512 * 1024;
        let url_bad = half_probe_then_503(total);
        let spec1 = spec_for(1, &url_bad, dir.to_str().unwrap(), 1, None);
        let (_tx, mut rx, deadline) = launch_spec_with(spec1, throttle_free(), 60);
        let mut resumed_at = 0u64;
        while std::time::Instant::now() < deadline {
            if let Ok(Some(Evt::Failed { downloaded, .. })) =
                tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await
            {
                resumed_at = downloaded;
                break;
            }
        }
        assert!(
            resumed_at > 0 && resumed_at < total,
            "持续拒绝应升级任务级失败（{resumed_at}/{total}）"
        );
        let sc = Sidecar::load(dir.join("f.bin.ezr").to_str().unwrap()).expect("断点台账应落盘");
        assert_eq!(sc.downloaded, resumed_at, "台账字节 = 失败事件字节");
        let url_good = mock_server(total, vec![]);
        let spec2 = sidecar_spec(1, &url_good, &dir, 4);
        let (_tx2, mut rx2, deadline2) = launch_spec_with(spec2, throttle_free(), 60);
        let mut done = false;
        let mut first_progress = true;
        while std::time::Instant::now() < deadline2 {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx2.recv()).await {
                Ok(Some(Evt::Progress { downloaded, .. })) => {
                    if first_progress {
                        assert!(
                            downloaded >= resumed_at,
                            "续传首个进度不得回退（{downloaded} < {resumed_at}）"
                        );
                        first_progress = false;
                    }
                }
                Ok(Some(Evt::DownloadDone { .. })) => {
                    done = true;
                    break;
                }
                Ok(Some(Evt::Invalidated { .. })) => panic!("一致台账不应作废"),
                Ok(Some(Evt::Failed { reason, .. })) => panic!("续传不应失败: {reason}"),
                _ => {}
            }
        }
        assert!(done, "断点续传应完成");
        let data = std::fs::read(dir.join("f.bin")).expect("完成文件在位");
        assert_eq!(data.len() as u64, total);
        let mut expect = vec![0u8; total as usize];
        fill(&mut expect, 0);
        assert_eq!(data, expect, "续传后文件字节完整（不重不漏）");
        assert!(!dir.join("f.bin.ezr").exists(), "完成后台账删除");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn resume_entry_norange_falls_back_single_stream_and_completes() {
        // v1.66 同步（FR-05-12 NoRanges 收口臂对恢复路径同适用，D87②/D93 v1.63
        // 口径退役）：norange 服务器上带台账恢复——恢复段请求 200 → NO →
        // NoRanges → 探测流可保单流完成（原文件不截断、字节完整）；不再
        // RangesUnavailable 梯耗尽 → 应用级自动重试无限循环（DE-03 实录）。
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-ss-norange");
        let total: u64 = 2 * 1024 * 1024;
        let url = mock_server(total, vec![("norange".into(), String::new())]);
        seed_dynamic_sidecar(&dir, total, &[(0, 1024 * 1024 + 200_000)]);
        std::fs::write(dir.join("f.bin.downloading"), vec![0u8; total as usize]).unwrap();
        let spec = sidecar_spec(1, &url, &dir, 4);
        let (_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        let done = wait_download_done(&mut rx, deadline).await;
        assert!(done, "norange 恢复应经单流收口完成（不无限重试）");
        assert!(
            !dir.join("f.bin.ezr").exists(),
            "完成后台账删除（单流无台账）"
        );
        assert!(
            !dir.join("f.bin.downloading").exists(),
            "完成后 .downloading 应改名"
        );
        let data = std::fs::read(dir.join("f.bin")).expect("完成文件在位");
        assert_eq!(
            data.len() as u64,
            total,
            "单流收口后文件大小完整（原地补齐不截断）"
        );
        let mut expect = vec![0u8; total as usize];
        fill(&mut expect, 0);
        assert_eq!(data, expect, "单流收口后字节完整");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn resume_probe_without_content_length_keeps_sidecar() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-ss-noclen");
        let total: u64 = 1024 * 1024;
        let url = mock_server(total, vec![("noclen".into(), String::new())]);
        seed_dynamic_sidecar(&dir, total, &[(0, 400_000)]);
        let spec = sidecar_spec(1, &url, &dir, 4);
        let (_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        let mut failed = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Failed { .. })) => {
                    failed = true;
                    break;
                }
                Ok(Some(Evt::Invalidated { .. })) => {
                    panic!("缺 Content-Length 的降级探测不得作废断点（旧实现删 .ezr）");
                }
                _ => {}
            }
        }
        assert!(failed, "缺 Content-Length 探测应按暂态失败保留断点");
        assert!(dir.join("f.bin.ezr").exists(), "台账保留");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn probe_conn_error_reports_persisted_breakpoint() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-probe-conn");
        let total: u64 = 3 * 1024 * 1024;
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        drop(l);
        let url = format!("http://{addr}/f.bin");
        seed_dynamic_sidecar(&dir, total, &[(0, 1_048_576 + 1_048_576 + 200_000)]);
        let spec = sidecar_spec(1, &url, &dir, 4);
        let (_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        let got = wait_failed_downloaded(&mut rx, deadline, "无响应探测不得作废断点").await;
        assert_eq!(
            got,
            Some(1_048_576 + 1_048_576 + 200_000),
            "失败事件应携带台账持久化状态（旧实现上报 0 → 详情分块清零）"
        );
        assert!(dir.join("f.bin.ezr").exists(), "台账保留");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn probe_http_error_reports_persisted_breakpoint() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-probe-http");
        let total: u64 = 3 * 1024 * 1024;
        let url = mock_server(total, vec![("status".into(), "503".into())]);
        seed_dynamic_sidecar(&dir, total, &[(0, 1_048_576 + 1_048_576 + 200_000)]);
        let spec = sidecar_spec(1, &url, &dir, 4);
        let (_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        let got = wait_failed_downloaded(&mut rx, deadline, "状态错误探测不得作废断点").await;
        assert_eq!(
            got,
            Some(1_048_576 + 1_048_576 + 200_000),
            "失败事件应携带台账持久化状态（旧实现上报 0）"
        );
        assert!(dir.join("f.bin.ezr").exists(), "台账保留");
        std::fs::remove_dir_all(&dir).ok();
    }

    /// 数据请求一律 503（探测 0-0 成功）：续传连接级重试耗尽 → 暂态失败携带台账字节。
    #[tokio::test]
    async fn resume_request_error_keeps_ledger() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-ss-resume-err");
        let total: u64 = 512 * 1024;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        std::thread::spawn(move || {
            let mut first = true;
            for conn in listener.incoming().flatten() {
                let mut w = conn.try_clone().unwrap();
                let mut r = BufReader::new(conn);
                if read_mock_request(&mut r).is_none() {
                    return;
                }
                if first {
                    first = false;
                    let _ = write!(
                        w,
                        "HTTP/1.1 206 Partial Content\r\nAccept-Ranges: bytes\r\nETag: \"mock-{total}\"\r\nLast-Modified: Mon, 09 Feb 2026 08:00:00 GMT\r\nContent-Range: bytes 0-0/{total}\r\nContent-Length: 1\r\nConnection: close\r\n\r\n0"
                    );
                    continue;
                }
                let _ = write!(
                    w,
                    "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
            }
        });
        let url = format!("http://{addr}/f.bin");
        seed_dynamic_sidecar(&dir, total, &[(0, 200_000)]);
        let spec = sidecar_spec(1, &url, &dir, 4);
        let (_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        let got = wait_failed_downloaded(&mut rx, deadline, "一致台账不得作废").await;
        assert_eq!(
            got,
            Some(200_000),
            "续传请求失败应携带台账字节（旧实现上报 0 → 已下载清零观感）"
        );
        assert!(dir.join("f.bin.ezr").exists(), "台账保留");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn full_ledger_resume_finalizes_without_retransfer() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-ss-full");
        let total: u64 = 512 * 1024;
        let url = mock_server(total, vec![("hold".into(), String::new())]);
        seed_dynamic_sidecar(&dir, total, &[(0, total)]);
        std::fs::write(dir.join("f.bin.downloading"), vec![7u8; total as usize]).unwrap();
        let spec = sidecar_spec(1, &url, &dir, 4);
        let (_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        let mut done = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::DownloadDone { total: t, .. })) => {
                    assert_eq!(t, total);
                    done = true;
                    break;
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("全段台账应直判收尾: {reason}"),
                _ => {}
            }
        }
        assert!(
            done,
            "全段完成台账恢复应直接收尾（旧实现截断后阻塞在 hold 体上）"
        );
        assert!(!dir.join("f.bin.ezr").exists(), "收尾后台账删除");
        std::fs::remove_dir_all(&dir).ok();
    }

    fn proxy_ep(url: &str, user: Option<&str>, pass: Option<&str>) -> ProxyEndpoint {
        ProxyEndpoint {
            url: url.to_string(),
            kind: crate::model::config::ProxyKind::Socks5,
            username: user.map(str::to_string),
            password: pass.map(str::to_string),
        }
    }

    async fn wait_failed_downloaded(
        rx: &mut mpsc::Receiver<Evt>,
        deadline: std::time::Instant,
        invalidated_msg: &str,
    ) -> Option<u64> {
        let mut got: Option<u64> = None;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Failed { downloaded, .. })) => {
                    got = Some(downloaded);
                    break;
                }
                Ok(Some(Evt::Invalidated { .. })) => panic!("{invalidated_msg}"),
                _ => {}
            }
        }
        got
    }

    async fn wait_conns(
        rx: &mut mpsc::Receiver<Evt>,
        deadline: std::time::Instant,
        want: impl Fn(usize) -> bool,
    ) -> Option<(u64, usize)> {
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Progress {
                    downloaded, conns, ..
                })) => {
                    if want(conns.len()) {
                        return Some((downloaded, conns.len()));
                    }
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("不应失败: {reason}"),
                Err(_) => panic!("等待连接数超时"),
                _ => {}
            }
        }
        None
    }

    #[tokio::test]
    async fn reconfigure_reincrease_after_downgrade_spawns_again() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-hot-reinc");
        let total: u64 = 64 * 1024 * 1024;
        let url = mock_server(total, vec![("slow".into(), String::new())]);
        let spec = spec_for(1, &url, dir.to_str().unwrap(), 8, None);
        let (cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        wait_conns(&mut rx, deadline, |n| n == 8)
            .await
            .expect("初始 8 并发应全部到位");
        cmd_tx
            .send(TaskCmd::Reconfigure {
                concurrency: 2,
                endpoint: None,
                max_download_speed: 0,
            })
            .await
            .unwrap();
        wait_conns(&mut rx, deadline, |n| n <= 2)
            .await
            .expect("下调应即时收缩到 ≤2");
        cmd_tx
            .send(TaskCmd::Reconfigure {
                concurrency: 8,
                endpoint: None,
                max_download_speed: 0,
            })
            .await
            .unwrap();
        let peak = wait_conns(&mut rx, deadline, |n| n >= 5)
            .await
            .map(|(_, n)| n)
            .expect("调低再调回 8 后连接数必须重新上升（高水位不再残留）");
        assert!(peak >= 5, "再升级后应出现 ≥5 连接（实测 {peak}）");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn regrow_converges_after_late_worker_exits() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-hot-regrow");
        let total: u64 = 300 * 1024 * 1024;
        let url = mock_server(
            total,
            vec![
                ("slow".into(), String::new()),
                ("dropuntil_ms".into(), "16500".into()),
            ],
        );
        let spec = spec_for(1, &url, dir.to_str().unwrap(), 2, None);
        let (cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 90);
        wait_conns(&mut rx, deadline, |n| n == 2)
            .await
            .expect("初始 2 并发应到位");
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        cmd_tx
            .send(TaskCmd::Reconfigure {
                concurrency: 8,
                endpoint: None,
                max_download_speed: 0,
            })
            .await
            .unwrap();
        let grew = wait_conns(&mut rx, deadline, |n| n >= 8).await;
        assert!(grew.is_some(), "上调 8 后连接行应随补 spawn 全部出现");
        tokio::time::sleep(std::time::Duration::from_millis(16_500)).await;
        let recovered = wait_conns(&mut rx, deadline, |n| n >= 8).await;
        assert!(
            recovered.is_some(),
            "窗内拨号失败的 worker 梯耗尽晚退场（≈15s）后，回池身份必须被回补 spawn 收敛到 8（赤字不得搁浅）"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn reconfigure_task_limit_slows_within_burst_window() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-hot-limit");
        let total: u64 = 24 * 1024 * 1024;
        let url = mock_server(total, vec![]);
        let mut spec = spec_for(1, &url, dir.to_str().unwrap(), 2, None);
        spec.task_max_download_speed = 0;
        let (cmd_tx, mut rx, _deadline) = launch_spec_with(spec, throttle_free(), 40);
        let mut base: u64 = 0;
        while base < 1024 * 1024 {
            match tokio::time::timeout(std::time::Duration::from_secs(5), rx.recv()).await {
                Ok(Some(Evt::Progress { downloaded, .. })) => base = downloaded,
                Ok(Some(Evt::Failed { reason, .. })) => panic!("不应失败: {reason}"),
                Err(_) => panic!("等待不限速下载进度超时"),
                _ => {}
            }
        }
        cmd_tx
            .send(TaskCmd::Reconfigure {
                concurrency: 2,
                endpoint: None,
                max_download_speed: 100_000,
            })
            .await
            .unwrap();
        let mut grew: u64 = 0;
        let mut last = base;
        let window = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while std::time::Instant::now() < window {
            if let Ok(Some(Evt::Progress { downloaded, .. })) =
                tokio::time::timeout(std::time::Duration::from_millis(400), rx.recv()).await
            {
                grew = grew.max(downloaded.saturating_sub(last));
                last = last.max(downloaded);
            }
        }
        assert!(
            grew <= 600 * 1024,
            "限速 100KB/s 下 3s 窗口增量应 ≤600KB（含 1s 桶容量），实测 {grew} B"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    async fn socks5_handle_conn(
        mut s: tokio::net::TcpStream,
        user: &str,
        pass: &str,
        targets: &StubTargets,
    ) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let mut hdr = [0u8; 2];
        if s.read_exact(&mut hdr).await.is_err() {
            return;
        }
        let mut methods = vec![0u8; hdr[1] as usize];
        if s.read_exact(&mut methods).await.is_err() {
            return;
        }
        if s.write_all(&[5, 2]).await.is_err() {
            return;
        }
        let mut uh = [0u8; 2];
        if s.read_exact(&mut uh).await.is_err() {
            return;
        }
        let mut uname = vec![0u8; uh[1] as usize];
        let mut plen = [0u8; 1];
        if s.read_exact(&mut uname).await.is_err() || s.read_exact(&mut plen).await.is_err() {
            return;
        }
        let mut pw = vec![0u8; plen[0] as usize];
        if s.read_exact(&mut pw).await.is_err() {
            return;
        }
        if uname != user.as_bytes() || pw != pass.as_bytes() {
            let _ = s.write_all(&[1, 1]).await;
            return;
        }
        let _ = s.write_all(&[1, 0]).await;
        let mut creq = [0u8; 4];
        if s.read_exact(&mut creq).await.is_err() {
            return;
        }
        let host = match creq[3] {
            1 => {
                let mut a = [0u8; 4];
                if s.read_exact(&mut a).await.is_err() {
                    return;
                }
                format!("{}.{}.{}.{}", a[0], a[1], a[2], a[3])
            }
            3 => {
                let mut l = [0u8; 1];
                if s.read_exact(&mut l).await.is_err() {
                    return;
                }
                let mut d = vec![0u8; l[0] as usize];
                if s.read_exact(&mut d).await.is_err() {
                    return;
                }
                String::from_utf8_lossy(&d).into_owned()
            }
            _ => return,
        };
        let mut p = [0u8; 2];
        if s.read_exact(&mut p).await.is_err() {
            return;
        }
        let port = u16::from_be_bytes(p);
        targets
            .lock()
            .expect("targets 锁")
            .push(format!("{host}:{port}"));
        if s.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]).await.is_err() {
            return;
        }
        let Ok(mut out) = tokio::net::TcpStream::connect((host.as_str(), port)).await else {
            return;
        };
        let _ = tokio::io::copy_bidirectional(&mut s, &mut out).await;
    }

    type StubTargets = std::sync::Arc<std::sync::Mutex<Vec<String>>>;

    fn socks5_stub(user: &str, pass: &str) -> (u16, StubTargets, tokio::task::JoinHandle<()>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let targets = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let worker_targets = std::sync::Arc::clone(&targets);
        let (user, pass) = (user.to_string(), pass.to_string());
        listener
            .set_nonblocking(true)
            .expect("stub listener nonblocking");
        let handle = tokio::spawn(async move {
            let listener = tokio::net::TcpListener::from_std(listener).unwrap();
            while let Ok((s, _)) = listener.accept().await {
                let targets = Arc::clone(&worker_targets);
                let user = user.clone();
                let pass = pass.clone();
                tokio::spawn(async move {
                    socks5_handle_conn(s, &user, &pass, &targets).await;
                });
            }
        });
        (port, targets, handle)
    }

    fn url_port(url: &str) -> String {
        url.split("127.0.0.1:")
            .nth(1)
            .and_then(|rest| rest.split('/').next())
            .expect("fixture 端口")
            .to_string()
    }

    #[tokio::test]
    async fn reconfigure_dead_proxy_stalls_in_place_without_churn() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-hot-deadpx");
        let total: u64 = 32 * 1024 * 1024;
        let url = mock_server(total, vec![("slow".into(), String::new())]);
        let spec = spec_for(1, &url, dir.to_str().unwrap(), 4, None);
        let (cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        wait_conns(&mut rx, deadline, |n| n == 4)
            .await
            .expect("初始 4 并发");
        cmd_tx
            .send(TaskCmd::Reconfigure {
                concurrency: 4,
                endpoint: Some(proxy_ep("socks5://127.0.0.1:9", Some("u"), Some("p"))),
                max_download_speed: 0,
            })
            .await
            .unwrap();
        let mut stall_from: Option<u64> = None;
        let mut window_end = std::time::Instant::now() + std::time::Duration::from_secs(8);
        let mut min_conns = usize::MAX;
        while std::time::Instant::now() < window_end {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Progress {
                    downloaded, conns, ..
                })) => {
                    min_conns = min_conns.min(conns.len());
                    if stall_from.is_none()
                        && std::time::Instant::now()
                            < window_end - std::time::Duration::from_secs(7)
                    {
                        continue;
                    }
                    let sf = *stall_from.get_or_insert(downloaded);
                    assert!(
                        downloaded <= sf + 500 * 1024,
                        "死代理后字节应停滞（基线 {sf} → {downloaded}）"
                    );
                    assert_eq!(conns.len(), 4, "死代理期间连接数不得增减");
                }
                Ok(Some(Evt::Failed { reason, .. })) => {
                    panic!("观测窗内任务不应失败（重试梯应维持连接）: {reason}")
                }
                Ok(Some(Evt::DownloadDone { .. })) => panic!("死代理下不得完成"),
                Err(_) => {}
                _ => {}
            }
        }
        let stalled = stall_from.is_some();
        assert!(stalled, "切换后应观测到停滞窗");
        assert_eq!(min_conns, 4, "全程连接数恒 4");
        cmd_tx
            .send(TaskCmd::Reconfigure {
                concurrency: 4,
                endpoint: None,
                max_download_speed: 0,
            })
            .await
            .unwrap();
        window_end = deadline;
        let mut done = false;
        while std::time::Instant::now() < window_end {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::DownloadDone { .. })) => {
                    done = true;
                    break;
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("切回直连后应恢复下载: {reason}"),
                _ => {}
            }
        }
        assert!(done, "切回直连后任务应完成");
        assert_file_filled(&dir, total, "代理往返后内容守恒");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn reconfigure_socks5_proxy_reroutes_existing_connections() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-hot-s5px");
        let total: u64 = 32 * 1024 * 1024;
        let url = mock_server(total, vec![("slow".into(), String::new())]);
        let fx_port = url_port(&url);
        let (px_port, targets, _px) = socks5_stub("u", "p");
        let spec = spec_for(1, &url, dir.to_str().unwrap(), 4, None);
        let (cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        wait_conns(&mut rx, deadline, |n| n == 4)
            .await
            .expect("初始 4 并发");
        cmd_tx
            .send(TaskCmd::Reconfigure {
                concurrency: 4,
                endpoint: Some(proxy_ep(
                    &format!("socks5://127.0.0.1:{px_port}"),
                    Some("u"),
                    Some("p"),
                )),
                max_download_speed: 0,
            })
            .await
            .unwrap();
        let saw_tunnel = wait_conns(&mut rx, deadline, |n| n >= 3).await.is_some() && {
            let t0 = std::time::Instant::now();
            while t0.elapsed() < std::time::Duration::from_secs(5) {
                if !targets.lock().expect("targets 锁").is_empty() {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }
            !targets.lock().expect("targets 锁").is_empty()
        };
        assert!(
            saw_tunnel,
            "切换代理 5s 内应有存量连接经 socks5 重新请求（targets={:?}）",
            targets.lock().expect("targets 锁")
        );
        let want = format!("127.0.0.1:{fx_port}");
        assert!(
            targets
                .lock()
                .expect("targets 锁")
                .iter()
                .any(|t| t.contains(&want)),
            "socks5 CONNECT 目标应为 fixture（{want}）: {:?}",
            targets.lock().expect("targets 锁")
        );
        let mut done = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::DownloadDone { .. })) => {
                    done = true;
                    break;
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("经代理应完成下载: {reason}"),
                _ => {}
            }
        }
        assert!(done, "热切 socks5 后任务应经代理完成");
        assert_file_filled(&dir, total, "经 socks5 的内容守恒");
        _px.abort();
        std::fs::remove_dir_all(&dir).ok();
    }

    fn gapk_serve_range(
        w: &mut std::net::TcpStream,
        total: u64,
        start: u64,
        end: u64,
        first_delay_ms: u64,
        pace_ms: u64,
    ) {
        let len = end.saturating_sub(start) + 1;
        let _ = write!(
            w,
            "HTTP/1.1 206 Partial Content\r\nAccept-Ranges: bytes\r\nETag: \"mock-{total}\"\r\nLast-Modified: Mon, 09 Feb 2026 08:00:00 GMT\r\nContent-Length: {len}\r\nContent-Range: bytes {start}-{end}/{total}\r\nConnection: close\r\n\r\n"
        );
        if first_delay_ms > 0 {
            std::thread::sleep(std::time::Duration::from_millis(first_delay_ms));
        }
        let mut sbuf = vec![0u8; 8192];
        let mut spos = start;
        while spos <= end {
            let sn = (end + 1 - spos).min(8192) as usize;
            fill(&mut sbuf[..sn], spos);
            if w.write_all(&sbuf[..sn]).is_err() {
                break;
            }
            spos += sn as u64;
            if pace_ms > 0 {
                std::thread::sleep(std::time::Duration::from_millis(pace_ms));
            }
        }
    }

    async fn gapk_wait_done(
        rx: &mut mpsc::Receiver<Evt>,
        deadline: std::time::Instant,
        total: u64,
        fail_msg: &str,
    ) -> bool {
        let mut done = false;
        while std::time::Instant::now() < deadline && !done {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::DownloadDone { total: t, .. })) => {
                    assert_eq!(t, total);
                    done = true;
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("{fail_msg}: {reason}"),
                Err(_) => {}
                _ => {}
            }
        }
        done
    }

    fn gapk_seed_resume(
        dir: &std::path::Path,
        total: u64,
        committed: &[(u64, u64)],
        digests: &[String],
    ) {
        let mut content = vec![0u8; total as usize];
        for (region_start, region_end) in committed {
            fill(
                &mut content[*region_start as usize..*region_end as usize],
                *region_start,
            );
        }
        std::fs::write(dir.join("f.bin.downloading"), &content).unwrap();
        let mut tiles: Vec<(u64, u64, u64)> = Vec::new();
        let mut pos = 0u64;
        for (s, c) in committed {
            if *s > pos {
                tiles.push((pos, pos, *s));
            }
            let region_end = committed
                .iter()
                .map(|n| n.1)
                .find(|n| *n > *s)
                .unwrap_or(total)
                .max(*c);
            tiles.push((*s, *c, region_end));
            pos = region_end;
        }
        if pos < total {
            tiles.push((pos, pos, total));
        }
        let sc = Sidecar::build(
            crate::model::sidecar::SidecarValidators {
                etag: Some(format!("\"mock-{total}\"")),
                etag_host: None,
                last_modified: Some("Mon, 09 Feb 2026 08:00:00 GMT".to_string()),
                digests: digests.to_vec(),
                by_digest: false,
            },
            total,
            &tiles,
            None,
            None,
            SidecarTask {
                id: 1,
                added_at: 0,
                save_dir: dir.to_string_lossy().into_owned(),
                concurrency: 2,
                protocol: Protocol::Http,
            },
        );
        sc.save(dir.join("f.bin.ezr").to_str().unwrap()).unwrap();
    }

    fn gapk_http_server(total: u64, mode: &str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let seq_counter = Arc::new(AtomicU32::new(0));
        let mode = mode.to_string();
        std::thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                let seq = seq_counter.fetch_add(1, Ordering::Relaxed);
                let mode = mode.clone();
                std::thread::spawn(move || {
                    let Ok(w0) = conn.try_clone() else {
                        return;
                    };
                    let mut w = w0;
                    let mut r = BufReader::new(conn);
                    let Some(range) = read_mock_request(&mut r) else {
                        return;
                    };
                    if seq == 0 {
                        let _ = write!(
                            w,
                            "HTTP/1.1 206 Partial Content\r\nAccept-Ranges: bytes\r\nETag: \"mock-{total}\"\r\nLast-Modified: Mon, 09 Feb 2026 08:00:00 GMT\r\nContent-Length: 1\r\nContent-Range: bytes 0-0/{total}\r\nConnection: close\r\n\r\n0"
                        );
                        return;
                    }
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
                    let len = end.saturating_sub(start) + 1;
                    match mode.as_str() {
                        "429" => {
                            let _ = write!(
                                w,
                                "HTTP/1.1 429 Too Many Requests\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                            );
                        }
                        "filechanged" => {
                            std::thread::sleep(std::time::Duration::from_millis(
                                30 + u64::from(seq) * 70,
                            ));
                            let _ = write!(
                                w,
                                "HTTP/1.1 206 Partial Content\r\nAccept-Ranges: bytes\r\nETag: \"mock-{total}\"\r\nLast-Modified: Mon, 09 Feb 2026 08:00:00 GMT\r\nx-oss-hash-crc64ecma: 999\r\nContent-Length: {len}\r\nContent-Range: bytes {start}-{end}/{total}\r\nConnection: close\r\n\r\n"
                            );
                        }
                        "pxslow" => {
                            gapk_serve_range(&mut w, total, start, end, 200, 0);
                        }
                        _ => {
                            if mode == "recover" && seq == 1 {
                                std::thread::sleep(std::time::Duration::from_millis(1500));
                            }
                            gapk_serve_range(&mut w, total, start, end, 0, 15);
                        }
                    }
                });
            }
        });
        format!("http://{addr}/f.bin")
    }

    #[tokio::test]
    async fn gapk_refused_cap_exit_shrinks_conns_while_others_work() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-gapk-cap");
        let total: u64 = 4 * 1024 * 1024;
        let mb = 1024 * 1024u64;
        gapk_seed_resume(&dir, total, &[(0, mb), (2 * mb, 3 * mb)], &[]);
        let url = gapk_http_server(total, "429");
        let spec = sidecar_spec(1, &url, &dir, 2);
        let (cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 30);
        let t0 = std::time::Instant::now();
        let mut saw_one = false;
        while std::time::Instant::now() < deadline && !saw_one {
            match tokio::time::timeout(std::time::Duration::from_millis(200), rx.recv()).await {
                Ok(Some(Evt::Progress { conns, .. })) => {
                    if conns.len() == 1 && t0.elapsed() < std::time::Duration::from_secs(3) {
                        saw_one = true;
                    }
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("观测窗内不应失败: {reason}"),
                Err(_) => {}
                _ => {}
            }
        }
        assert!(
            saw_one,
            "429 cap 学习后应有 worker 在他人仍在场时主动退出（3s 内连接数收缩到 1）"
        );
        let _ = cmd_tx.send(TaskCmd::Cancel).await;
        let mut ended = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_secs(2), rx.recv()).await {
                Ok(Some(Evt::Cancelled { .. })) => {
                    ended = true;
                    break;
                }
                Ok(Some(Evt::Failed { .. })) => {
                    ended = true;
                    break;
                }
                Err(_) => panic!("取消后任务未终结"),
                _ => {}
            }
        }
        assert!(ended, "取消后应收到终结事件");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn gapk_fatal_fault_marks_conn_retrying_with_reason() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-gapk-fc");
        let total: u64 = 4 * 1024 * 1024;
        let mb = 1024 * 1024u64;
        gapk_seed_resume(
            &dir,
            total,
            &[(0, mb), (2 * mb, 3 * mb)],
            &["x-oss-hash-crc64ecma=123".to_string()],
        );
        let url = gapk_http_server(total, "filechanged");
        let mut spec = sidecar_spec(1, &url, &dir, 2);
        spec.progress_tick_ms = 1;
        let (_cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 20);
        let mut saw_retry_mark = false;
        let mut failed = false;
        let mut done = false;
        while std::time::Instant::now() < deadline && !failed && !done {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Progress { conns, .. })) => {
                    saw_retry_mark |= conns.iter().any(|c| {
                        matches!(&c.activity, ConnActivity::Retrying(r) if !r.contains("已取消"))
                    });
                }
                Ok(Some(Evt::Failed { .. })) => failed = true,
                Ok(Some(Evt::DownloadDone { .. })) => done = true,
                Err(_) => {}
                _ => {}
            }
        }
        assert!(
            failed || done,
            "FileChanged/NoRanges 任务应终结（Fatal 退场或 NoRanges 收口回退完成）"
        );
        assert!(
            saw_retry_mark,
            "致命错误（非取消）必须把连接行标为 Retrying(原因) 后再退场"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn gapk_worker_exit_mid_download_recovers_to_cap() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-gapk-recov");
        let total: u64 = 8 * 1024 * 1024;
        let url = mock_server(total, vec![("slow".into(), String::new())]);
        let spec = spec_for(1, &url, dir.to_str().unwrap(), 2, None);
        let (cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 40);
        let mut saw_full = false;
        let mut downgraded = false;
        let mut saw_low = false;
        let mut reup = false;
        let mut up_at: Option<std::time::Instant> = None;
        let mut recovered = false;
        let mut done = false;
        while std::time::Instant::now() < deadline && !done && !recovered {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Progress { conns, .. })) => {
                    let n = conns.len();
                    if n >= 2 {
                        saw_full = true;
                    }
                    if saw_full && !downgraded {
                        downgraded = true;
                        let _ = cmd_tx
                            .send(TaskCmd::Reconfigure {
                                concurrency: 1,
                                endpoint: None,
                                max_download_speed: 0,
                            })
                            .await;
                    }
                    if downgraded && n < 2 {
                        saw_low = true;
                    }
                    if saw_low && !reup {
                        reup = true;
                        let _ = cmd_tx
                            .send(TaskCmd::Reconfigure {
                                concurrency: 2,
                                endpoint: None,
                                max_download_speed: 0,
                            })
                            .await;
                        up_at = Some(std::time::Instant::now());
                    }
                    if let Some(t) = up_at {
                        if n >= 2 {
                            recovered = true;
                        } else if t.elapsed() > std::time::Duration::from_secs(3) {
                            panic!("升回 2 并发后 3s 内连接数未回补到 cap（收敛门回补失效）");
                        }
                    }
                }
                Ok(Some(Evt::DownloadDone { .. })) => done = true,
                Ok(Some(Evt::Failed { reason, .. })) => panic!("降升配额场景不应失败: {reason}"),
                Err(_) => {
                    if let Some(t) = up_at {
                        if t.elapsed() > std::time::Duration::from_secs(3) {
                            panic!("升回 2 并发后 3s 内未观察到连接数回补");
                        }
                    }
                }
                _ => {}
            }
        }
        assert!(
            recovered,
            "升回配额后必须经收敛门回补 spawn（连接数回到 cap）"
        );
        if !done {
            done = gapk_wait_done(&mut rx, deadline, total, "恢复后不应失败").await;
        }
        assert!(done, "恢复后任务应完成");
        assert_file_filled(&dir, total, "恢复面内容守恒");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn gapk_proxy_configured_workers_use_ep_snapshot() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-gapk-px");
        let total: u64 = 4 * 1024 * 1024;
        let mb = 1024 * 1024u64;
        gapk_seed_resume(&dir, total, &[(0, mb), (2 * mb, 3 * mb)], &[]);
        let url = gapk_http_server(total, "pxslow");
        let (px_port, targets, px) = socks5_stub("u", "p");
        let mut spec = sidecar_spec(1, &url, &dir, 2);
        spec.proxy_endpoint = Some(proxy_ep(
            &format!("socks5://127.0.0.1:{px_port}"),
            Some("u"),
            Some("p"),
        ));
        let (_cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        let done = gapk_wait_done(&mut rx, deadline, total, "经代理应完成下载").await;
        assert!(
            done,
            "代理配置下任务应完成（worker 侧 ep_snapshot 必须携带当前端点）"
        );
        assert!(
            !targets.lock().expect("targets 锁").is_empty(),
            "应有流量经 socks5 stub"
        );
        assert_file_filled(&dir, total, "经代理内容守恒");
        px.abort();
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn probe_cookies_header_download_completes() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-cookie-probe");
        let total: u64 = 1_000_000;
        let url = mock_server(total, vec![("slow".into(), String::new())]);
        let mut spec = spec_for(1, &url, dir.to_str().unwrap(), 4, None);
        spec.cookies = "k1=v1; k2=v2".to_string();
        spec.min_split = 1024 * 1024;
        let (_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 30);
        let done = wait_download_done(&mut rx, deadline).await;
        assert!(done, "带 Cookie 头下载应完成");
        assert_file_filled(&dir, total, "带 Cookie 头字节完整");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn single_stream_cancel_command_is_cancelled() {
        let total: u64 = 2 * 1024 * 1024;
        let (dir, url, _hits_a) = single_source("ezr-d108-cancel", total);
        let spec = spec_for(1, &url, dir.to_str().unwrap(), 4, None);
        let (cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
        let mut cancelled = false;
        let mut sent = false;
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                Ok(Some(Evt::Progress { downloaded, .. })) if !sent && downloaded > 0 => {
                    let _ = cmd_tx.send(TaskCmd::Cancel).await;
                    sent = true;
                }
                Ok(Some(Evt::Cancelled { id: 1 })) => {
                    cancelled = true;
                    break;
                }
                Ok(Some(Evt::Failed { reason, .. })) => panic!("Cancel 不应失败: {reason}"),
                Ok(Some(_)) => {}
                _ => {}
            }
        }
        assert!(cancelled, "Cancel 应以 Cancelled 收口");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn single_stream_reissue_rejections_fail_task() {
        let total: u64 = 2 * 1024 * 1024;
        let rejections: [(&str, &str); 4] = [
            (
                "web-page",
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 5\r\nConnection: close\r\n\r\n<html>",
            ),
            (
                "throttled",
                "HTTP/1.1 503 Service Unavailable\r\nRetry-After: 3\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            ),
            (
                "status",
                "HTTP/1.1 418 I'm a teapot\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            ),
            (
                "file-changed",
                "HTTP/1.1 200 OK\r\nETag: \"changed\"\r\nContent-Length: 2097152\r\nConnection: close\r\n\r\n",
            ),
        ];
        for (name, canned) in rejections {
            let (dir, url, _hits_a) = single_source(&format!("ezr-d108-reject-{name}"), total);
            let proxy_addr = stub_serve(|c, _head| {
                use std::io::Write;
                let _ = c.write_all(canned.as_bytes());
            });
            let proxy_url = format!("http://{proxy_addr}");
            let spec = spec_for(1, &url, dir.to_str().unwrap(), 4, None);
            let (cmd_tx, mut rx, deadline) = launch_spec_with(spec, throttle_free(), 60);
            let mut switched = false;
            let mut failed = false;
            while std::time::Instant::now() < deadline {
                match tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await {
                    Ok(Some(Evt::Progress { downloaded, .. })) if !switched && downloaded > 0 => {
                        let _ = cmd_tx.send(switch_endpoint_cmd(&proxy_url)).await;
                        switched = true;
                    }
                    Ok(Some(Evt::Failed { .. })) => {
                        failed = true;
                        break;
                    }
                    Ok(Some(Evt::DownloadDone { .. })) => {
                        panic!("{name}: 拒绝应答不应完成下载")
                    }
                    Ok(Some(_)) => {}
                    _ => {}
                }
            }
            assert!(failed, "{name}: 重发拒绝应升级任务级失败");
            std::fs::remove_dir_all(&dir).ok();
        }
    }
}
