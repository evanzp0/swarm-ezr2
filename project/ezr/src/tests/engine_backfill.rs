use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::time::Duration;

use crate::app::App;
use crate::model::config::Config;
use crate::model::{Connection, Protocol, Task, TaskState};

fn fill(buf: &mut [u8], start: u64) {
    for (i, b) in buf.iter_mut().enumerate() {
        *b = ((start as usize + i) % 251) as u8;
    }
}

fn mock_server(total: u64, slow: bool) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            std::thread::spawn(move || {
                let mut w = conn.try_clone().unwrap();
                let mut r = BufReader::new(conn);
                let mut line = String::new();
                if r.read_line(&mut line).is_err() || line.is_empty() {
                    return;
                }
                let mut range_header = None;
                loop {
                    let mut h = String::new();
                    if r.read_line(&mut h).is_err() || h.trim().is_empty() {
                        break;
                    }
                    if let Some((k, v)) = h.split_once(':') {
                        if k.trim().eq_ignore_ascii_case("range") {
                            range_header = Some(v.trim().to_string());
                        }
                    }
                }
                let (start, end, status) = match range_header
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
                        (s, e, 206)
                    }
                    _ => (0, total - 1, 200),
                };
                let len = end - start + 1;
                let _ = write!(
                w,
                "HTTP/1.1 {status} OK\r\nAccept-Ranges: bytes\r\nETag: \"mock-{total}\"\r\nLast-Modified: Mon, 09 Feb 2026 08:00:00 GMT\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n"
            );
                let mut buf = vec![0u8; 8192];
                let mut pos = start;
                while pos <= end {
                    let n = (end - pos + 1).min(8192) as usize;
                    fill(&mut buf[..n], pos);
                    if w.write_all(&buf[..n]).is_err() {
                        break;
                    }
                    if slow {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    pos += n as u64;
                }
            });
        }
    });
    format!("http://{addr}/f.bin")
}

fn queued_task(id: u32, url: &str, dir: &str, conns: usize) -> Task {
    Task::new_queued(
        id,
        "f.bin".to_string(),
        Protocol::Http,
        url.to_string(),
        dir.to_string(),
        conns,
        3,
        None,
        crate::model::config::ProxyChoice::Direct,
        crate::model::unix_now(),
    )
}

const TOTAL: u64 = 2 * 1024 * 1024;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn engine_conn_ledger_kills() {
    let url = mock_server(TOTAL, true);
    let dir = crate::model::testenv::uniq_tmp_dir("ezr-h118-eng");
    let reg = dir.join("registry.json").to_string_lossy().into_owned();
    let mut a = App::new(Config::default(), reg);
    a.tasks
        .push(queued_task(1, &url, &dir.to_string_lossy(), 1));

    let mut guard = 0;
    loop {
        a.tick().await;
        if a.conn_cum_of(1, 1) > 0 && a.conn_speed_of(1, 1) > 0.0 {
            break;
        }
        if guard % 5 == 0 {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        guard += 1;
        assert!(guard < 60_000, "下载未在预算内产生连接展示速度");
    }

    assert!(
        a.conn_speed_of(1, 1) > 0.0,
        "速度 EMA 已立起（窗口速率经每秒采样）"
    );
    let mid_rows = crate::ui::testfx::row_strings(&crate::ui::testfx::render_full(&mut a, 100, 24));
    let speed_visible = mid_rows[16..=18].iter().any(|r| r.contains("B/s"));
    assert!(
        speed_visible,
        "下载中并发明细数据行速度列应显数值（mutant 恒 '-'）：{:?}",
        &mid_rows[15..=21]
    );
    let mut probe = queued_task(1, "probe", "probe", 1);
    probe.state = TaskState::Downloading;
    probe.connections = vec![
        Connection {
            id: 1,
            start: 0,
            end: 100,
            done: 0,
        },
        Connection {
            id: 3,
            start: 0,
            end: 0,
            done: 0,
        },
        Connection {
            id: 2,
            start: 0,
            end: 100,
            done: 0,
        },
    ];
    assert_eq!(
        a.active_conn_count(&probe),
        2,
        "持块即活跃（Connected+Connecting）+ cap=0 不计（mutant count-all/filter 丢失 → 3/1）"
    );
    let mut probe_b = queued_task(1, "probeb", "probeb", 1);
    probe_b.state = TaskState::Downloading;
    probe_b.connections = vec![Connection {
        id: 1,
        start: 0,
        end: 0,
        done: 0,
    }];
    assert_eq!(
        a.active_conn_count(&probe_b),
        0,
        "cap=0 连接不计（cap 权威；mutant 忽 cap 判 cum → 1）"
    );
    let mut idle = queued_task(2, "idle", "idle", 1);
    idle.state = TaskState::Queued;
    assert_eq!(
        a.active_conn_count(&idle),
        0,
        "非明细态恒 0（靶 416:12 delete !）"
    );

    let cum1_before = a.conn_cum_of(1, 1);
    assert!(cum1_before > 0);
    a.clear_conn_stats(999);
    assert_eq!(
        a.conn_cum_of(1, 1),
        cum1_before,
        "清除他者 id 应保留累计账本（cum-retain mutant 清空）"
    );
    assert!(
        a.conn_speed_of(1, 1) > 0.0,
        "清除他者 id 应保留速度账本（speed-retain mutant 429:51 清空）"
    );

    let done = queued_task(2, "done", "done", 2);
    a.tasks.push(done);
    a.tasks[1].state = TaskState::Completed;
    a.clear_completed();
    assert_eq!(a.tasks.len(), 1, "已完成任务被清理");
    assert_eq!(
        a.conn_cum_of(1, 1),
        cum1_before,
        "下载中任务账本必须保留（mutant 收集臂反转后误清）"
    );

    a.shutdown().await;
    std::fs::remove_dir_all(&dir).ok();
}

fn mock_server_streaming(total: u64, slow: bool) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            std::thread::spawn(move || {
                let mut w = conn.try_clone().unwrap();
                let mut r = BufReader::new(conn);
                let mut line = String::new();
                if r.read_line(&mut line).is_err() || line.is_empty() {
                    return;
                }
                loop {
                    let mut h = String::new();
                    if r.read_line(&mut h).is_err() || h.trim().is_empty() {
                        break;
                    }
                }
                let _ = write!(w, "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n");
                let mut buf = vec![0u8; 8192];
                let mut pos = 0;
                while pos < total {
                    let n = (total - pos).min(8192) as usize;
                    fill(&mut buf[..n], pos);
                    if w.write_all(&buf[..n]).is_err() {
                        break;
                    }
                    if slow {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    pos += n as u64;
                }
            });
        }
    });
    format!("http://{addr}/f.bin")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn streaming_single_thread_shows_in_conns_panel() {
    let url = mock_server_streaming(4 * 1024 * 1024, true);
    let dir = crate::model::testenv::uniq_tmp_dir("ezr-v134-stream");
    let reg = dir.join("registry.json").to_string_lossy().into_owned();
    let mut a = App::new(Config::default(), reg);
    a.tasks
        .push(queued_task(1, &url, &dir.to_string_lossy(), 4));

    let mut guard = 0;
    loop {
        a.tick().await;
        if a.conn_cum_of(1, 1) > 0 {
            break;
        }
        if guard % 5 == 0 {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        guard += 1;
        assert!(guard < 60_000, "流式下载未在预算内产生连接账本");
    }

    assert_eq!(a.active_conn_count(&a.tasks[0]), 1, "活跃并发 = 1");
    assert_eq!(a.conns_display_total(), 1, "头部并发计数 = 1");

    tokio::time::sleep(Duration::from_millis(1_100)).await;
    a.tick().await;
    assert!(
        a.conn_speed_of(1, 1) > 0.0,
        "流式单连接面板速度非零（旧实现恒 0）: {}",
        a.conn_speed_of(1, 1)
    );

    let rows = crate::ui::testfx::row_strings(&crate::ui::testfx::render_full(&mut a, 100, 24));
    assert!(
        rows.iter().any(|r| r.contains("1/1 项")),
        "徽标 1/1 项（原 0/4 项 = 恒空面板）: {rows:?}"
    );
    assert!(
        rows.iter()
            .any(|r| r.contains("   1 ") && !r.contains("序号")),
        "流式并发明细行 1 行（序号 1）: {rows:?}"
    );
}
