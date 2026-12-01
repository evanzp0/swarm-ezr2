#![allow(missing_docs)]
#![allow(clippy::multiple_crate_versions)]
#![allow(clippy::pedantic)]
#![allow(clippy::nursery)]
#![allow(
    clippy::cognitive_complexity,
    clippy::too_many_lines,
    clippy::too_many_arguments
)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]
#![allow(dead_code)]
#![allow(clippy::duplicate_mod)]
#![allow(unused_imports)]

#[path = "../src/bt/mod.rs"]
mod bt;
#[path = "../src/engine/mod.rs"]
mod engine;
#[path = "../src/model/mod.rs"]
mod model;

use crossterm::event::{KeyCode, KeyModifiers};
use model::config::Config;
use model::TaskState;

#[path = "../src/app/mod.rs"]
mod app;
#[path = "../src/multiline.rs"]
mod multiline;
#[path = "../src/scrollbar.rs"]
mod scrollbar;
#[path = "../src/textfield.rs"]
mod textfield;

use app::App;

fn workspace(tag: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!(
        "ezr-hard-v147-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .subsec_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let reg = std::env::temp_dir().join(format!("ezr-hard-v147-{tag}-{}.json", std::process::id()));
    (dir, reg)
}

fn cleanup(dir: &std::path::Path, reg: &std::path::Path) {
    let _ = std::fs::remove_dir_all(dir);
    let _ = std::fs::remove_file(reg);
}

fn sidecar_downloaded_bytes(raw: &str) -> u64 {
    raw.split("\"downloaded\":")
        .nth(1)
        .and_then(|rest| rest.split(',').next())
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(0)
}

fn stub_status(code: u16, reason: &str) -> std::net::SocketAddr {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let head =
        format!("HTTP/1.1 {code} {reason}\r\nContent-Length: 5\r\nConnection: close\r\n\r\noops\n");
    std::thread::spawn(move || {
        for mut c in listener.incoming().flatten() {
            {
                let mut reader = BufReader::new(&c);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        break;
                    }
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                }
            }
            let _ = c.write_all(head.as_bytes());
            let _ = c.flush();
        }
    });
    addr
}

fn stub_206_progressive_cut() -> std::net::SocketAddr {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for mut c in listener.incoming().flatten() {
            let mut head = String::new();
            {
                let mut reader = BufReader::new(&c);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        break;
                    }
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                    head.push_str(&line);
                }
            }
            let total = 3_000_000u64;
            let start = head
                .to_ascii_lowercase()
                .lines()
                .find(|l| l.starts_with("range: bytes="))
                .and_then(|l| {
                    l["range: bytes=".len()..]
                        .split('-')
                        .next()
                        .and_then(|v| v.trim().parse::<u64>().ok())
                })
                .unwrap_or(0);
            let _ = c.write_all(
                format!(
                    "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {start}-{}/{}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                    total - start,
                    total - 1,
                    total
                )
                .as_bytes(),
            );
            let _ = c.flush();
            let mut sent = start;
            for _ in 0..5 {
                if sent >= total {
                    break;
                }
                if c.write_all(&[6u8; 512]).is_err() {
                    break;
                }
                let _ = c.flush();
                sent += 512;
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            drop(c);
        }
    });
    addr
}

fn stub_206_chunked_cut() -> std::net::SocketAddr {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let head = "HTTP/1.1 206 Partial Content\r\nContent-Length: 3000000\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n";
    std::thread::spawn(move || {
        for mut c in listener.incoming().flatten() {
            {
                let mut reader = BufReader::new(&c);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        break;
                    }
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                }
            }
            let _ = c.write_all(head.as_bytes());
            let _ = c.flush();
        }
    });
    addr
}

fn stub_206_then_403() -> std::net::SocketAddr {
    use std::io::{BufRead, BufReader, Write};
    use std::sync::atomic::{AtomicUsize, Ordering};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let n = std::sync::Arc::new(AtomicUsize::new(0));
    std::thread::spawn(move || {
        for mut c in listener.incoming().flatten() {
            {
                let mut reader = BufReader::new(&c);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        break;
                    }
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                }
            }
            if n.fetch_add(1, Ordering::Relaxed) == 0 {
                let _ = c.write_all(
                    b"HTTP/1.1 206 Partial Content\r\nContent-Length: 3000000\r\nContent-Range: bytes 0-2999999/3000000\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                );
                let _ = c.flush();
                for _ in 0..3 {
                    if c.write_all(&[7u8; 256]).is_err() {
                        break;
                    }
                    let _ = c.flush();
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
            } else {
                let _ = c.write_all(
                    b"HTTP/1.1 403 Forbidden\r\nContent-Length: 5\r\nConnection: close\r\n\r\noops\n",
                );
                let _ = c.flush();
            }
        }
    });
    addr
}

fn stub_206_cut() -> std::net::SocketAddr {
    stub_status(206, "Partial Content")
}

fn stub_206_trickle() -> std::net::SocketAddr {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for c in listener.incoming().flatten() {
            let mut c = c;
            // 先读完请求头再响应：早先版本 accept 后立即写响应，loopback 下
            // 调度抖动时 hyper 会在请求发送中途收到响应 → "received unexpected
            // message from connection" → 探测秒败 → 任务 Transient Failed、
            // 无连接行（遗留受限项 quota flake「left:0」家族的真实根因）。
            let mut head = String::new();
            {
                let mut reader = BufReader::new(&c);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        break;
                    }
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                    head.push_str(&line);
                }
            }
            let total = 3_000_000u64;
            let start = head
                .to_ascii_lowercase()
                .lines()
                .find(|l| l.starts_with("range: bytes="))
                .and_then(|l| {
                    l["range: bytes=".len()..]
                        .split('-')
                        .next()
                        .and_then(|v| v.trim().parse::<u64>().ok())
                })
                .unwrap_or(0);
            let _ = c.write_all(
                format!(
                    "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {start}-{}/{}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                    total - start,
                    total - 1,
                    total
                )
                .as_bytes(),
            );
            let _ = c.flush();
            let mut sent = start;
            for _ in 0..50 {
                if sent >= total {
                    break;
                }
                let n = 200usize.min((total - sent) as usize);
                if c.write_all(&[9u8; 200][..n]).is_err() {
                    break;
                }
                let _ = c.flush();
                sent += n as u64;
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            drop(c);
        }
    });
    addr
}

fn stub_200_norange_slow() -> std::net::SocketAddr {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for c in listener.incoming().flatten() {
            let mut c = c;
            // 同 stub_206_trickle：先读请求头再响应（write-before-read 竞态根因同源）
            {
                let mut reader = BufReader::new(&c);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        break;
                    }
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                }
            }
            let _ = c.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 1000000\r\nConnection: close\r\n\r\n",
            );
            let _ = c.flush();
            for _ in 0..80 {
                if c.write_all(&[3u8; 256]).is_err() {
                    break;
                }
                let _ = c.flush();
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            drop(c);
        }
    });
    addr
}

async fn wait_state(a: &mut App, idx: usize, target: TaskState, secs: u64) -> bool {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    while std::time::Instant::now() < deadline {
        a.tick().await;
        if a.tasks[idx].state == target {
            return true;
        }
        tokio::time::sleep(std::time::Duration::from_millis(40)).await;
    }
    a.tasks[idx].state == target
}

#[tokio::test]
async fn worker_block_403_link_dead_no_retry_fails_fatal() {
    let addr = stub_206_then_403();
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    let (dir, reg) = workspace("h403");
    let cfg = Config {
        auto_retry: false,
        ..Config::default()
    };
    let mut a = App::new(cfg, reg.to_string_lossy().into_owned());
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(1),
        None,
    );
    let began = std::time::Instant::now();
    let hit = wait_state(&mut a, 0, TaskState::Failed, 30).await;
    assert!(
        hit,
        "403 link_dead 不重试：唯一连接退场即任务级失败；实际 state={:?}",
        a.tasks[0].state
    );
    let elapsed = began.elapsed();
    assert!(
        elapsed < std::time::Duration::from_secs(10),
        "403 属 link_dead 不进重试梯（D93 原地重试已退役，FR-05-04）；实际耗时 {elapsed:?}"
    );
    assert_eq!(
        a.tasks[0].fail_kind,
        Some(model::FailKind::Fatal),
        "403 属 URL 失效族 → 任务级 Fatal 停等（D100）；实际 kind={:?} err={:?}",
        a.tasks[0].fail_kind,
        a.tasks[0].error
    );
    assert!(
        a.tasks[0]
            .error
            .as_deref()
            .is_some_and(|e| e.contains("403")),
        "失败文案携带 403 状态（EngineFailure::http）；实际 err={:?}",
        a.tasks[0].error
    );
    a.shutdown().await;
    cleanup(&dir, &reg);
}

#[tokio::test]
async fn zero_written_chunk_failure_counts_continuous_retry() {
    let addr = stub_206_chunked_cut();
    let (dir, reg) = workspace("r0");
    let cfg = Config {
        auto_retry: false,
        ..Config::default()
    };
    let mut a = App::new(cfg, reg.to_string_lossy().into_owned());
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(1),
        None,
    );
    let hit = wait_state(&mut a, 0, TaskState::Failed, 20).await;
    assert!(hit, "立即断连必须失败；实际 {:?}", a.tasks[0].state);
    assert_eq!(
        a.tasks[0].retries, 1,
        "首次失败 retries=0+1（made_progress=false）"
    );
    a.on_key(KeyCode::Char('r'), KeyModifiers::empty());
    let hit2 = wait_state(&mut a, 0, TaskState::Failed, 20).await;
    assert!(hit2, "重试后必须再次失败");
    assert_eq!(
        a.tasks[0].retries, 2,
        "0 进度失败必须按连续失败累计（made_progress=false → retries=1+1=2）；\
         73:47 突变体（> → ==）把 0 进度误判有进展 → 重置为 1"
    );
    a.shutdown().await;
    cleanup(&dir, &reg);
}

#[tokio::test]
async fn progressive_range_cut_keeps_downloading_with_reset() {
    let addr = stub_206_progressive_cut();
    let (dir, reg) = workspace("lg");
    let mut a = App::new(Config::default(), reg.to_string_lossy().into_owned());
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(1),
        None,
    );
    let hit = wait_until(&mut a, 20, |a| a.tasks[0].downloaded > 0).await;
    assert!(
        hit,
        "切连前应有进度；实际 dl={} state={:?}",
        a.tasks[0].downloaded, a.tasks[0].state
    );
    let mut ever_failed = false;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while std::time::Instant::now() < deadline {
        a.tick().await;
        if a.tasks[0].state == TaskState::Failed {
            ever_failed = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert!(
        !ever_failed,
        "每次断连均有新进展 → 计数清零（有进展重置，MDM at_last_failure 语义），任务不失败；\
         实际 state={:?} err={:?}",
        a.tasks[0].state, a.tasks[0].error
    );
    assert!(
        a.tasks[0].downloaded >= 20 * 2560,
        "10s 观察窗内跨多次断连持续增长（重置失效则 5 连败 Failed）；实际 dl={}",
        a.tasks[0].downloaded
    );
    a.shutdown().await;
    cleanup(&dir, &reg);
}

#[tokio::test]
async fn single_stream_downgrade_emits_toast() {
    let addr = stub_200_norange_slow();
    let (dir, reg) = workspace("tst");
    let mut a = App::new(Config::default(), reg.to_string_lossy().into_owned());
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(2),
        None,
    );
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let mut found = false;
    while std::time::Instant::now() < deadline {
        a.tick().await;
        if let Some(t) = &a.toast {
            if t.contains("单线程") {
                found = true;
                break;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(40)).await;
    }
    assert!(
        found,
        "首个区间请求得 200 → learn_ranges(NO) 必须发降级 Toast（FR-05-02 新触发点；\
         并发 ≥2 才有区间请求面；81:8 旧守卫突变体已随 single.rs 删除）"
    );
    a.shutdown().await;
    cleanup(&dir, &reg);
}

fn stub_206_burst_trickle() -> std::net::SocketAddr {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for mut c in listener.incoming().flatten() {
            let mut head = String::new();
            {
                let mut reader = BufReader::new(&c);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        break;
                    }
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                    head.push_str(&line);
                }
            }
            let total = 8_388_608u64;
            let start = head
                .to_ascii_lowercase()
                .lines()
                .find(|l| l.starts_with("range: bytes="))
                .and_then(|l| {
                    l["range: bytes=".len()..]
                        .split('-')
                        .next()
                        .and_then(|v| v.trim().parse::<u64>().ok())
                })
                .unwrap_or(0);
            let burst = 600 * 1024u64.min(total - start);
            let _ = c.write_all(
                format!(
                    "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {start}-{}/{}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                    total - start,
                    total - 1,
                    total
                )
                .as_bytes(),
            );
            let _ = c.flush();
            let mut sent = start;
            while sent < start + burst {
                let k = 8192usize.min((start + burst - sent) as usize);
                if c.write_all(&[4u8; 8192][..k]).is_err() {
                    break;
                }
                let _ = c.flush();
                sent += k as u64;
            }
            for _ in 0..2000 {
                if c.write_all(&[4u8; 200]).is_err() {
                    break;
                }
                let _ = c.flush();
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
    });
    addr
}

#[tokio::test]
async fn periodic_flush_writes_sidecar_mid_download() {
    let addr = stub_206_burst_trickle();
    let (dir, reg) = workspace("fl");
    let mut a = App::new(Config::default(), reg.to_string_lossy().into_owned());
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(1),
        None,
    );
    let dl = wait_state(&mut a, 0, TaskState::Downloading, 20).await;
    assert!(dl, "应进入下载中");
    // MDM Synced 保存语义（FR-05-09）：新增 ≥ clamp(size/16, 1MiB, 64MiB) 且 fits 门控
    // 才落盘（save tick = sidecar_flush_secs）。桩 burst 600KiB ≥ sync_bytes(8MiB)=512KiB，
    // 轮询至首个 due 落盘（上限 20s ≈ 10 倍 save 周期）。判据 = 台账 downloaded 增长到
    // burst 量级——首存（claimed-nothing）恒 downloaded:0，保存链缺席则 JSON 恒 0。
    let sc = dir.join("f.bin.ezr");
    let mut flushed = false;
    for _ in 0..100 {
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        if let Ok(c) = std::fs::read_to_string(&sc) {
            if sidecar_downloaded_bytes(&c) >= 512 * 1024 {
                flushed = true;
                break;
            }
        }
    }
    assert!(
        flushed,
        "新增字节达 sync_bytes 门槛必须在 save tick 落盘台账（periodic save_state 缺席则 \
         JSON 恒为首存的 0，save→() 突变体同杀伤）；sc={}",
        sc.display()
    );
    a.on_key(KeyCode::Char(' '), KeyModifiers::empty());
    a.tick().await;
    a.shutdown().await;
    cleanup(&dir, &reg);
}

fn stub_nocl_trickle() -> std::net::SocketAddr {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for mut c in listener.incoming().flatten() {
            {
                let mut reader = BufReader::new(&c);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        break;
                    }
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                }
            }
            let _ = c.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n");
            let _ = c.flush();
            for _ in 0..60 {
                if c.write_all(&[5u8; 128]).is_err() {
                    break;
                }
                let _ = c.flush();
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
    });
    addr
}

fn stub_range_recorder(log: std::sync::Arc<std::sync::Mutex<Vec<String>>>) -> std::net::SocketAddr {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for mut c in listener.incoming().flatten() {
            let mut head = String::new();
            {
                let mut reader = BufReader::new(&c);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        break;
                    }
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                    head.push_str(&line);
                }
            }
            log.lock().unwrap().push(head.clone());
            let total = 6_291_456u64;
            let range_start = head
                .to_ascii_lowercase()
                .lines()
                .find(|l| l.starts_with("range: bytes="))
                .and_then(|l| {
                    l["range: bytes=".len()..]
                        .split('-')
                        .next()
                        .and_then(|v| v.trim().parse::<u64>().ok())
                })
                .unwrap_or(0);
            let body_head = if range_start == 0 {
                "HTTP/1.1 200 OK\r\nContent-Length: 6291456\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n".to_string()
            } else {
                format!(
                    "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {range_start}-{}/{}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                    total - range_start,
                    total - 1,
                    total
                )
            };
            let _ = c.write_all(body_head.as_bytes());
            let _ = c.flush();
            let mut sent = range_start;
            for _ in 0..40 {
                if sent >= total {
                    break;
                }
                let n = 512usize.min((total - sent) as usize);
                if c.write_all(&[6u8; 512][..n]).is_err() {
                    break;
                }
                let _ = c.flush();
                sent += n as u64;
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
    });
    addr
}

fn stub_two_phase_cl() -> std::net::SocketAddr {
    use std::io::{BufRead, BufReader, Write};
    use std::sync::atomic::{AtomicUsize, Ordering};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let n = std::sync::Arc::new(AtomicUsize::new(0));
    std::thread::spawn(move || {
        for mut c in listener.incoming().flatten() {
            {
                let mut reader = BufReader::new(&c);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        break;
                    }
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                }
            }
            let cl = if n.fetch_add(1, Ordering::Relaxed) < 2 {
                2621440u64
            } else {
                3040870u64
            };
            let _ = c.write_all(
                format!(
                    "HTTP/1.1 206 Partial Content\r\nContent-Length: {cl}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n"
                )
                .as_bytes(),
            );
            let _ = c.flush();
            for _ in 0..30 {
                if c.write_all(&[7u8; 4096]).is_err() {
                    break;
                }
                let _ = c.flush();
                std::thread::sleep(std::time::Duration::from_millis(40));
            }
        }
    });
    addr
}

fn stub_200_empty() -> std::net::SocketAddr {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for mut c in listener.incoming().flatten() {
            {
                let mut reader = BufReader::new(&c);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        break;
                    }
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                }
            }
            let _ =
                c.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            let _ = c.flush();
        }
    });
    addr
}

async fn wait_until(a: &mut App, secs: u64, mut pred: impl FnMut(&App) -> bool) -> bool {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    while std::time::Instant::now() < deadline {
        a.tick().await;
        if pred(a) {
            return true;
        }
        tokio::time::sleep(std::time::Duration::from_millis(40)).await;
    }
    pred(a)
}

#[tokio::test]
async fn blocks_unknown_size_ledger_downloads_fresh_to_completion() {
    let addr = stub_nocl_trickle();
    let (dir, reg) = workspace("u0");
    let sc = model::sidecar::Sidecar {
        version: 1,
        size: 0,
        validators: model::sidecar::SidecarValidators::default(),
        segments: Vec::new(),
        downloaded: 0,
        content_type: None,
        expected: None,
        task: model::sidecar::SidecarTask {
            id: 999,
            added_at: 0,
            save_dir: dir.to_string_lossy().into_owned(),
            concurrency: 1,
            protocol: model::Protocol::Http,
        },
    };
    sc.save(&dir.join("f.bin.ezr").to_string_lossy()).unwrap();
    let cfg = Config {
        auto_retry: false,
        ..Config::default()
    };
    let mut a = App::new(cfg, reg.to_string_lossy().into_owned());
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(1),
        None,
    );
    let _ = wait_until(&mut a, 20, |a| a.tasks[0].state == TaskState::Completed).await;
    assert_eq!(
        a.tasks[0].state,
        TaskState::Completed,
        "v1 旧台账按无台账处理：滴流全量完成（D90/D98）；\
         实际 name={} state={:?} err={:?}",
        a.tasks[0].name,
        a.tasks[0].state,
        a.tasks[0].error
    );
    assert_eq!(
        a.tasks[0].name, "f.bin",
        "不孤儿改道，原名下载（D90）；实际 name={}",
        a.tasks[0].name
    );
    a.shutdown().await;
    cleanup(&dir, &reg);
}

#[tokio::test]
async fn trickle_disconnect_with_progress_keeps_downloading() {
    let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let addr = stub_range_recorder(log.clone());
    let (dir, reg) = workspace("sc");
    let cfg = Config {
        auto_retry: false,
        ..Config::default()
    };
    let mut a = App::new(cfg, reg.to_string_lossy().into_owned());
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(1),
        None,
    );
    let hit = wait_until(&mut a, 20, |a| a.tasks[0].downloaded > 0).await;
    assert!(
        hit,
        "断连前应有进度；实际 dl={} state={:?}",
        a.tasks[0].downloaded, a.tasks[0].state
    );
    let mut ever_failed = false;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while std::time::Instant::now() < deadline {
        a.tick().await;
        if a.tasks[0].state == TaskState::Failed {
            ever_failed = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert!(
        !ever_failed,
        "滴流断连原地重试不失败（D93）；实际 state={:?} err={:?}",
        a.tasks[0].state, a.tasks[0].error
    );
    assert_eq!(
        a.tasks[0].state,
        TaskState::Downloading,
        "观察窗结束仍处下载中（D93）"
    );
    assert!(a.tasks[0].downloaded > 0, "进展保持（D93）");
    a.shutdown().await;
    cleanup(&dir, &reg);
}

#[tokio::test]
async fn blocks_inconsistent_ledger_downloads_in_place() {
    let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let addr = stub_range_recorder(log.clone());
    let (dir, reg) = workspace("bc");
    let sc = model::sidecar::Sidecar {
        version: 1,
        size: 3_000_000,
        validators: model::sidecar::SidecarValidators::default(),
        segments: Vec::new(),
        downloaded: 20_480,
        content_type: None,
        expected: None,
        task: model::sidecar::SidecarTask {
            id: 999,
            added_at: 0,
            save_dir: dir.to_string_lossy().into_owned(),
            concurrency: 1,
            protocol: model::Protocol::Http,
        },
    };
    sc.save(&dir.join("f.bin.ezr").to_string_lossy()).unwrap();
    let cfg = Config {
        auto_retry: false,
        ..Config::default()
    };
    let mut a = App::new(cfg, reg.to_string_lossy().into_owned());
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(1),
        None,
    );
    let _ = wait_until(&mut a, 12, |a| a.tasks[0].downloaded > 0).await;
    assert!(
        a.tasks[0].downloaded > 0,
        "v1 旧台账不校验：按无台账新任务从头下载有进展（D90/D98）；\
         实际 dl={} state={:?} err={:?}",
        a.tasks[0].downloaded,
        a.tasks[0].state,
        a.tasks[0].error
    );
    assert_eq!(
        a.tasks[0].name, "f.bin",
        "不孤儿改道，原名下载（D90）；实际 name={}",
        a.tasks[0].name
    );
    assert_ne!(
        a.tasks[0].state,
        TaskState::Failed,
        "旧规则失效臂不适用，不失败（D90）"
    );
    a.shutdown().await;
    cleanup(&dir, &reg);
}

#[tokio::test]
async fn zero_length_file_completes_cleanly() {
    let addr = stub_200_empty();
    let (dir, reg) = workspace("z0");
    let mut a = App::new(Config::default(), reg.to_string_lossy().into_owned());
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(1),
        None,
    );
    let done = wait_until(&mut a, 20, |a| a.tasks[0].state == TaskState::Completed).await;
    assert!(
        done,
        "0 字节文件必须干净完成（planner 空段立即收口；实际 {:?} err={:?}）",
        a.tasks[0].state, a.tasks[0].error
    );
    let fin = dir.join("f.bin");
    assert!(
        fin.exists(),
        "完成态最终文件应就位（rename 自 .downloading）"
    );
    assert_eq!(
        std::fs::metadata(&fin).map(|m| m.len()).unwrap_or(1),
        0,
        "0 字节文件长度恒 0"
    );
    assert!(
        !dir.join("f.bin.ezr").exists(),
        "完成后台账应移除（expected=None 收口）"
    );
    a.shutdown().await;
    cleanup(&dir, &reg);
}

fn stub_probe_then_403_then_trickle() -> std::net::SocketAddr {
    use std::io::{BufRead, BufReader, Write};
    use std::sync::atomic::{AtomicUsize, Ordering};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let n = std::sync::Arc::new(AtomicUsize::new(0));
    std::thread::spawn(move || {
        for mut c in listener.incoming().flatten() {
            {
                let mut reader = BufReader::new(&c);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        break;
                    }
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                }
            }
            let k = n.fetch_add(1, Ordering::Relaxed);
            if k == 0 {
                let _ = c.write_all(
                    b"HTTP/1.1 206 Partial Content\r\nContent-Length: 3000000\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                );
            } else if k == 1 {
                let _ = c.write_all(
                    b"HTTP/1.1 403 Forbidden\r\nContent-Length: 5\r\nConnection: close\r\n\r\noops\n",
                );
            } else {
                let _ = c.write_all(
                    b"HTTP/1.1 206 Partial Content\r\nContent-Length: 3000000\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                );
                let _ = c.flush();
                loop {
                    if c.write_all(&[8u8; 4096]).is_err() {
                        break;
                    }
                    let _ = c.flush();
                    std::thread::sleep(std::time::Duration::from_millis(40));
                }
            }
            let _ = c.flush();
        }
    });
    addr
}

fn stub_probe_then_trickle_then_403() -> std::net::SocketAddr {
    use std::io::{BufRead, BufReader, Write};
    use std::sync::atomic::{AtomicUsize, Ordering};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let n = std::sync::Arc::new(AtomicUsize::new(0));
    std::thread::spawn(move || {
        for mut c in listener.incoming().flatten() {
            {
                let mut reader = BufReader::new(&c);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        break;
                    }
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                }
            }
            let k = n.fetch_add(1, Ordering::Relaxed);
            if k == 0 {
                let _ = c.write_all(
                    b"HTTP/1.1 206 Partial Content\r\nContent-Length: 3000000\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                );
            } else if k == 1 {
                let _ = c.write_all(
                    b"HTTP/1.1 206 Partial Content\r\nContent-Length: 3000000\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                );
                let _ = c.flush();
                loop {
                    if c.write_all(&[8u8; 4096]).is_err() {
                        break;
                    }
                    let _ = c.flush();
                    std::thread::sleep(std::time::Duration::from_millis(40));
                }
            } else {
                let _ = c.write_all(
                    b"HTTP/1.1 403 Forbidden\r\nContent-Length: 5\r\nConnection: close\r\n\r\noops\n",
                );
            }
            let _ = c.flush();
        }
    });
    addr
}

fn stub_206_burst_2m() -> std::net::SocketAddr {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for mut c in listener.incoming().flatten() {
            let mut head = String::new();
            {
                let mut reader = BufReader::new(&c);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        break;
                    }
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                    head.push_str(&line);
                }
            }
            let mut start = 0u64;
            let mut end = 2_097_151u64;
            for line in head.lines() {
                let lower = line.to_ascii_lowercase();
                if let Some(rest) = lower.strip_prefix("range:") {
                    let rest = rest.trim().strip_prefix("bytes=").unwrap_or(rest.trim());
                    let mut it = rest.split('-');
                    if let Some(s) = it.next().and_then(|v| v.parse::<u64>().ok()) {
                        start = s;
                    }
                    if let Some(e) = it.next().and_then(|v| v.parse::<u64>().ok()) {
                        end = e;
                    }
                }
            }
            let len = end - start + 1;
            let _ = c.write_all(
                format!(
                    "HTTP/1.1 206 Partial Content\r\nContent-Length: {len}\r\nContent-Range: bytes {start}-{end}/{}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                    end + 1
                )
                .as_bytes(),
            );
            let _ = c.flush();
            let mut sent = 0u64;
            let chunk = [0xA5u8; 65536];
            while sent < len {
                let n = chunk.len().min((len - sent) as usize);
                if c.write_all(&chunk[..n]).is_err() {
                    break;
                }
                sent += n as u64;
            }
        }
    });
    addr
}

#[tokio::test]
async fn failure_freezes_all_worker_progress() {
    let addr = stub_probe_then_trickle_then_403();
    let (dir, reg) = workspace("stp");
    let cfg = Config {
        auto_retry: false,
        ..Config::default()
    };
    let mut a = App::new(cfg, reg.to_string_lossy().into_owned());
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(2),
        None,
    );
    let hit = wait_state(&mut a, 0, TaskState::Failed, 30).await;
    assert!(
        hit,
        "403 块请求面按 D93 原地重试，全部重试仍 403 → 原地重试耗尽任务失败"
    );
    let frozen = a.tasks[0].downloaded;
    tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
    a.tick().await;
    assert_eq!(
        a.tasks[0].downloaded, frozen,
        "失败收口必须冻结全部 worker 进度（stop_workers no-op 突变体下 \
         滴流 worker 继续收数据）"
    );
    a.shutdown().await;
    cleanup(&dir, &reg);
}

#[tokio::test]
async fn conns_match_quota_with_unique_ids() {
    let addr = stub_206_trickle();
    let (dir, reg) = workspace("cn");
    let mut a = App::new(Config::default(), reg.to_string_lossy().into_owned());
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(3),
        None,
    );
    let dl = wait_until(&mut a, 20, |a| {
        a.tasks[0].state == TaskState::Downloading && a.tasks[0].connections.len() == 3
    })
    .await;
    assert!(
        dl,
        "并发 3 必须恰好 3 条连接行（51:25 突变体多填 1 → 4 行）；实际 {} 行 state={:?}",
        a.tasks[0].connections.len(),
        a.tasks[0].state
    );
    let mut ids: Vec<usize> = a.tasks[0].connections.iter().map(|c| c.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(
        ids.len(),
        3,
        "连接序号必须互异（57:14 突变体 next 恒等 → 重复 id）；实际 {:?}",
        a.tasks[0]
            .connections
            .iter()
            .map(|c| c.id)
            .collect::<Vec<_>>()
    );
    a.on_key(
        crossterm::event::KeyCode::Char(' '),
        crossterm::event::KeyModifiers::empty(),
    );
    a.tick().await;
    a.shutdown().await;
    cleanup(&dir, &reg);
}

#[tokio::test]
async fn two_block_burst_download_completes() {
    let addr = stub_206_burst_2m();
    let (dir, reg) = workspace("fin");
    let cfg = Config {
        auto_retry: false,
        ..Config::default()
    };
    let mut a = App::new(cfg, reg.to_string_lossy().into_owned());
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(1),
        None,
    );
    let done = wait_until(&mut a, 15, |a| a.tasks[0].state == TaskState::Completed).await;
    assert!(
        done,
        "2 块 burst 必须正常完成；152:24（领块翻转）会卡死在重写已完成块，\
         168:25（越界扫描）会以幽灵块请求失败；实际 {:?} err={:?} dl={}",
        a.tasks[0].state, a.tasks[0].error, a.tasks[0].downloaded
    );
    a.shutdown().await;
    cleanup(&dir, &reg);
}

#[tokio::test]
async fn sidecar_first_save_present_and_claims_nothing() {
    let addr = stub_206_trickle();
    let (dir, reg) = workspace("fdl");
    let mut a = App::new(Config::default(), reg.to_string_lossy().into_owned());
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(1),
        None,
    );
    let dl = wait_until(&mut a, 20, |a| {
        a.tasks[0].state == TaskState::Downloading && a.tasks[0].downloaded > 0
    })
    .await;
    assert!(dl, "滴流分块应进入下载并有已提交字节");
    let sc = dir.join("f.bin.ezr");
    assert!(
        sc.exists(),
        "连接启动即强制首存（MDM Synced 起始保存，claimed-nothing）——台账应已存在"
    );
    let raw = std::fs::read_to_string(&sc).unwrap_or_default();
    assert_eq!(
        sidecar_downloaded_bytes(&raw),
        0,
        "首存后未达 sync_bytes（1MiB）门槛不得再次落盘——台账恒不声称未提交字节（\
         snapshot→flush→write 纪律）；实际 raw={raw}"
    );
    tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
    a.tick().await;
    let raw2 = std::fs::read_to_string(&sc).unwrap_or_default();
    assert_eq!(
        sidecar_downloaded_bytes(&raw2),
        0,
        "滴流新增 << 1MiB 门槛，周期保存不得虚增声称字节；实际 raw2={raw2}"
    );
    a.on_key(
        crossterm::event::KeyCode::Char(' '),
        crossterm::event::KeyModifiers::empty(),
    );
    a.tick().await;
    a.shutdown().await;
    cleanup(&dir, &reg);
}

#[tokio::test]
async fn engine_progress_freezes_after_failure_event() {
    let addr = stub_probe_then_403_then_trickle();
    let (dir, reg) = workspace("e1");
    let cfg = Config {
        auto_retry: false,
        ..Config::default()
    };
    let (etx, mut erx) = tokio::sync::mpsc::channel(1024);
    let handle = engine::EngineHandle::start(&cfg, etx);
    let spec = engine::TaskSpec {
        min_split: 256 * 1024,
        id: 1,
        url: format!("http://{addr}/f.bin"),
        save_dir: dir.to_string_lossy().into_owned(),
        name: "f.bin".to_string(),
        concurrency: 2,
        protocol: model::Protocol::Http,
        expected_algo: None,
        expected_value: None,
        sidecar: None,
        sidecar_path: None,
        keep_name: false,
        resume_orphan: false,
        added_at: 0,
        proxy_endpoint: None,
        progress_tick_ms: 100,
        sidecar_flush_secs: 2,
        task_max_download_speed: 0,
    };
    handle.send(engine::Cmd::Start { spec }).await;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let mut failed_dl: Option<u64> = None;
    while std::time::Instant::now() < deadline {
        match tokio::time::timeout(std::time::Duration::from_millis(500), erx.recv()).await {
            Ok(Some(engine::Evt::Failed { downloaded, .. })) => {
                failed_dl = Some(downloaded);
                break;
            }
            Ok(Some(_)) => {}
            _ => {}
        }
    }
    let at_fail = failed_dl.expect("必须收到 Failed 事件");
    let dl_file = dir.join("f.bin.downloading");
    let size_at_fail = std::fs::metadata(&dl_file).map(|m| m.len()).unwrap_or(0);
    tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
    let size_after = std::fs::metadata(&dl_file).map(|m| m.len()).unwrap_or(0);
    assert_eq!(
        size_at_fail, size_after,
        "失败后盘上下载文件必须冻结（27:5 突变体 stop_workers→() 让 \
         滴流 worker 继续写盘）；失败时 {at_fail}/{size_at_fail} 之后 \
         文件涨到 {size_after}"
    );
    handle.send(engine::Cmd::Shutdown).await;
    cleanup(&dir, &reg);
}

#[tokio::test]
async fn engine_conns_quota_exact_and_unique_ids() {
    let addr = stub_206_trickle();
    let (dir, reg) = workspace("e2");
    let cfg = Config::default();
    let (etx, mut erx) = tokio::sync::mpsc::channel(1024);
    let handle = engine::EngineHandle::start(&cfg, etx);
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;
    let spec = engine::TaskSpec {
        min_split: 256 * 1024,
        id: 1,
        url: format!("http://{addr}/f.bin"),
        save_dir: dir.to_string_lossy().into_owned(),
        name: "f.bin".to_string(),
        concurrency: 3,
        protocol: model::Protocol::Http,
        expected_algo: None,
        expected_value: None,
        sidecar: None,
        sidecar_path: None,
        keep_name: false,
        resume_orphan: false,
        added_at: 0,
        proxy_endpoint: None,
        progress_tick_ms: 100,
        sidecar_flush_secs: 2,
        task_max_download_speed: 0,
    };
    handle.send(engine::Cmd::Start { spec }).await;
    // 起步等待 150→300ms：2 核负载下引擎冷启动抖动，起步过早只会空转采样窗
    // （遗留受限项 quota flake 家族的测试侧加固，断言语义不变）
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(25);
    let mut max_len = 0usize;
    let mut seen_ids: Vec<usize> = Vec::new();
    while std::time::Instant::now() < deadline {
        // 单事件窗 400→800ms：2 核调度下事件到达抖动，采样容差加宽不改收集语义
        // （25s deadline 上限不变，max_len==3 与序号互异断言原样）
        match tokio::time::timeout(std::time::Duration::from_millis(800), erx.recv()).await {
            Ok(Some(engine::Evt::Progress { conns, .. })) => {
                max_len = max_len.max(conns.len());
                if conns.len() >= 3 {
                    seen_ids = conns.iter().map(|c| c.id).collect();
                    break;
                }
            }
            Ok(Some(_ev)) => {}
            _ => {}
        }
    }
    assert_eq!(
        max_len, 3,
        "并发 3 的连接视图必须恰好 3 行（51:25 突变体 fill `<=` 多填 1 → 4 行）"
    );
    let mut ids = seen_ids.clone();
    ids.sort();
    ids.dedup();
    assert_eq!(
        ids.len(),
        3,
        "连接序号必须互异（57:14 突变体 next 恒等 → 重复 id）；实际 {seen_ids:?}"
    );
    handle.send(engine::Cmd::Shutdown).await;
    cleanup(&dir, &reg);
}
