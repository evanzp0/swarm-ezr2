use std::sync::{Arc, Mutex};

use crate::engine::{Cmd, EngineHandle, Evt, TaskSpec};

fn workspace(tag: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let dir = crate::model::testenv::uniq_tmp_dir("ezr-v172");
    let reg = dir.join(format!("{tag}-registry.json"));
    (dir, reg)
}

fn cleanup(dir: &std::path::Path, reg: &std::path::Path) {
    let _ = std::fs::remove_dir_all(dir);
    let _ = std::fs::remove_file(reg);
}

#[derive(Clone)]
struct Recorded {
    cookie: Option<String>,
    range: bool,
}

fn stub_recording() -> (std::net::SocketAddr, Arc<Mutex<Vec<Recorded>>>) {
    use std::io::Write;
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = listener.local_addr().unwrap();
    let log: Arc<Mutex<Vec<Recorded>>> = Arc::new(Mutex::new(Vec::new()));
    let log_clone = Arc::clone(&log);
    let total: u64 = 600_000;
    std::thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            let log_conn = Arc::clone(&log_clone);
            std::thread::spawn(move || {
                use std::io::{BufRead, BufReader};
                let mut c = conn;
                let mut reader = BufReader::new(c.try_clone().expect("try_clone"));
                let mut head = String::new();
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        return;
                    }
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                    head.push_str(&line);
                }
                let cookie = head
                    .lines()
                    .find(|l| l.to_ascii_lowercase().starts_with("cookie:"))
                    .map(|l| l.trim().to_string());
                let range_start = head
                    .lines()
                    .find(|l| l.to_ascii_lowercase().starts_with("range:"))
                    .and_then(|l| {
                        let raw = l.split_once(':')?.1.trim();
                        let seg = raw.strip_prefix("bytes=")?.split('-').next()?;
                        seg.parse::<u64>().ok()
                    });
                log_conn.lock().unwrap().push(Recorded {
                    cookie,
                    range: range_start.is_some(),
                });
                let data: Vec<u8> = (0..total as u32).map(|i| (i % 251) as u8).collect();
                match range_start {
                    Some(s) => {
                        let e = (s + total / 3).min(total);
                        let body = &data[s as usize..e as usize];
                        let resp = format!(
                            "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {}-{}/{}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                            body.len(),
                            s,
                            e - 1,
                            total
                        );
                        let _ = c.write_all(resp.as_bytes());
                        let _ = c.write_all(body);
                    }
                    None => {
                        let resp = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                            total
                        );
                        let _ = c.write_all(resp.as_bytes());
                        let _ = c.write_all(&data);
                    }
                }
                let _ = c.flush();
            });
        }
    });
    (addr, log)
}

fn spec_for(addr: std::net::SocketAddr, dir: &std::path::Path, cookies: &str) -> TaskSpec {
    TaskSpec {
        id: 1,
        url: format!("http://{addr}/f.bin"),
        save_dir: dir.to_string_lossy().into_owned(),
        name: "f.bin".to_string(),
        concurrency: 2,
        min_split: 256 * 1024,
        protocol: crate::model::Protocol::Http,
        expected_algo: None,
        expected_value: None,
        sidecar: None,
        sidecar_path: None,
        keep_name: true,
        resume_orphan: false,
        added_at: 0,
        proxy_endpoint: None,
        cookies: cookies.to_string(),
        progress_tick_ms: 100,
        sidecar_flush_secs: 2,
        task_max_download_speed: 0,
    }
}

async fn run_to_done(handle: &EngineHandle, erx: &mut tokio::sync::mpsc::Receiver<Evt>) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        assert!(
            std::time::Instant::now() < deadline,
            "30s 内必须收到 DownloadDone（引擎 Cookie 面不改变既有语义）"
        );
        match tokio::time::timeout(std::time::Duration::from_millis(500), erx.recv()).await {
            Ok(Some(Evt::DownloadDone { .. })) => break,
            Ok(Some(_)) => {}
            Ok(None) => panic!("事件通道提前关闭"),
            Err(_) => {}
        }
    }
    let _ = handle;
}

#[tokio::test]
async fn engine_requests_carry_task_cookie_header() {
    let (addr, log) = stub_recording();
    let (dir, reg) = workspace("ck-e2e");
    let cfg = crate::model::config::Config::default();
    let (etx, mut erx) = tokio::sync::mpsc::channel(1024);
    let handle = EngineHandle::start(&cfg, etx);
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;
    handle
        .send(Cmd::Start {
            spec: spec_for(addr, &dir, "sid=abc; theme=dark"),
        })
        .await;
    run_to_done(&handle, &mut erx).await;
    let dl = dir.join("f.bin");
    assert_eq!(
        std::fs::metadata(&dl).map(|m| m.len()).unwrap_or(0),
        600_000,
        "下载正常完成且文件正确"
    );
    let recs = log.lock().unwrap().clone();
    assert!(
        recs.iter().any(|r| !r.range),
        "记录中包含探测请求（首次完整 GET）"
    );
    for r in &recs {
        assert_eq!(
            r.cookie.as_deref(),
            Some("cookie: sid=abc; theme=dark"),
            "Cookies 非空 → 全部请求（探测 + 分段/重试重请求）携带 Cookie 头（D114）"
        );
    }
    handle.send(Cmd::Shutdown).await;
    cleanup(&dir, &reg);
}

#[tokio::test]
async fn engine_multiline_raw_cookies_join_on_wire() {
    let (addr, log) = stub_recording();
    let (dir, reg) = workspace("ck-e2e-ml");
    let cfg = crate::model::config::Config::default();
    let (etx, mut erx) = tokio::sync::mpsc::channel(1024);
    let handle = EngineHandle::start(&cfg, etx);
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;
    handle
        .send(Cmd::Start {
            spec: spec_for(addr, &dir, "sid=abc\ntheme=dark"),
        })
        .await;
    run_to_done(&handle, &mut erx).await;
    let recs = log.lock().unwrap().clone();
    assert!(!recs.is_empty(), "请求已发生");
    for r in &recs {
        assert_eq!(
            r.cookie.as_deref(),
            Some("cookie: sid=abc; theme=dark"),
            "多行原文 → 装配点归一为合法单头值（行 trim 去空 ; 连接）：{:?}",
            r.cookie
        );
    }
    handle.send(Cmd::Shutdown).await;
    cleanup(&dir, &reg);
}

#[tokio::test]
async fn engine_requests_without_cookies_send_no_header() {
    let (addr, log) = stub_recording();
    let (dir, reg) = workspace("nock-e2e");
    let cfg = crate::model::config::Config::default();
    let (etx, mut erx) = tokio::sync::mpsc::channel(1024);
    let handle = EngineHandle::start(&cfg, etx);
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;
    handle
        .send(Cmd::Start {
            spec: spec_for(addr, &dir, ""),
        })
        .await;
    run_to_done(&handle, &mut erx).await;
    let recs = log.lock().unwrap().clone();
    assert!(!recs.is_empty(), "请求已发生");
    for r in &recs {
        assert!(
            r.cookie.is_none(),
            "Cookies 为空 → 不发 Cookie 头（D114 空值臂）：{:?}",
            r.cookie
        );
    }
    handle.send(Cmd::Shutdown).await;
    cleanup(&dir, &reg);
}

#[tokio::test]
async fn modify_dialog_cookies_take_effect_after_restart() {
    let (addr, log) = stub_recording();
    let (dir, reg) = workspace("ck-restart");
    let cfg = crate::model::config::Config::default();
    let reg_s = reg.to_string_lossy().into_owned();
    let mut app = crate::app::App::new(cfg, reg_s);
    app.tasks.push(crate::model::Task::new_queued(
        1,
        "f.bin".to_string(),
        crate::model::Protocol::Http,
        format!("http://{addr}/f.bin"),
        dir.to_string_lossy().into_owned(),
        2,
        5,
        None,
        crate::model::config::ProxyChoice::Direct,
        0,
    ));
    app.tasks[0].cookies = "sid=abc; theme=dark".to_string();
    app.selected = 0;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while app.tasks[0].state != crate::model::TaskState::Completed {
        assert!(
            std::time::Instant::now() < deadline,
            "30s 内任务必须经 App 驱动完成（make_spec 携带 cookies 全链路）"
        );
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        app.tick().await;
    }
    let recs = log.lock().unwrap().clone();
    assert!(
        !recs.is_empty()
            && recs
                .iter()
                .all(|r| r.cookie.as_deref() == Some("cookie: sid=abc; theme=dark")),
        "重启面请求按存储 cookies 携带（D115，make_spec 全链路）"
    );
    app.shutdown().await;
    cleanup(&dir, &reg);
}
