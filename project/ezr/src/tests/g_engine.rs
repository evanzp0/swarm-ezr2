use crossterm::event::{KeyCode, KeyModifiers};

use crate::app::App;
use crate::model::config::Config;
use crate::model::{unix_now, Checksum, FailKind, Protocol, Task, TaskState};
use crate::tests::support::{pump, stub_trickle};

fn mkapp(tag: &str) -> App {
    let reg = std::env::temp_dir().join(format!("ezr-hard-eng-{}-{tag}.json", std::process::id()));
    App::new(Config::default(), reg.to_string_lossy().into_owned())
}

fn queued(id: u32, name: &str, dir: &str) -> Task {
    Task::new_queued(
        id,
        name.into(),
        Protocol::Http,
        format!("http://example.com/{name}"),
        dir.into(),
        2,
        3,
        None,
        crate::model::config::ProxyChoice::Direct,
        unix_now(),
    )
}

fn legacy_sidecar_v1(dir: &std::path::Path, task_id: u64) {
    let legacy: serde_json::Value = serde_json::json!({
        "version": 1, "size": 1000, "etag": null, "last_modified": null,
        "block_size": 512, "block_count": 2, "blocks": [512, 488],
        "downloaded": 100, "non_resumable": false, "expected": null,
        "task": {"id": task_id, "added_at": 0, "save_dir": dir.to_string_lossy(),
                 "concurrency": 2, "protocol": "Http"}
    });
    std::fs::write(dir.join("f.bin.ezr"), legacy.to_string()).unwrap();
}

fn stub_with(extra_head: &str, len: u64, trickle: bool) -> std::net::SocketAddr {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = listener.local_addr().unwrap();
    let data: Vec<u8> = (0..len as u32).map(|i| (i % 251) as u8).collect();
    let head_extra = extra_head.to_string();
    std::thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            let data = data.clone();
            let head_extra = head_extra.clone();
            std::thread::spawn(move || {
                use std::io::Write;
                let mut c = conn;
                crate::tests::support::drain_request_head(&c);
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\n{head_extra}Connection: close\r\n\r\n",
                    data.len()
                );
                let _ = c.write_all(head.as_bytes());
                if trickle {
                    let _ = c.write_all(&data[..data.len().min(3000)]);
                    let _ = c.flush();
                    std::thread::sleep(std::time::Duration::from_secs(30));
                    return;
                }
                let _ = c.write_all(&data);
                let _ = c.flush();
            });
        }
    });
    addr
}

fn data_pattern(len: u64) -> Vec<u8> {
    (0..len as u32).map(|i| (i % 251) as u8).collect()
}

#[tokio::test]
async fn disk_precheck_fails_when_insufficient() {
    let mut a = mkapp("disk1");
    let dir = std::env::temp_dir().join(format!("ezr-hard-disk1-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut t = queued(1, "disk.bin", &dir.to_string_lossy());
    t.probed = true;
    t.total = u64::MAX / 2;
    a.tasks.push(t);
    a.tick().await;
    assert_eq!(
        a.tasks[0].state,
        TaskState::Failed,
        "空间不足必须 Failed（恒 true / skip / `>`、`==` 变异体放行）"
    );
    assert!(a.tasks[0]
        .error
        .as_deref()
        .is_some_and(|e| e.contains("磁盘空间不足")));
    a.shutdown().await;
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn disk_precheck_skips_unprobed() {
    let mut a = mkapp("disk2");
    let mut t = queued(1, "disk2.bin", "/tmp");
    t.probed = false;
    t.total = u64::MAX / 2;
    a.tasks.push(t);
    a.tick().await;
    assert_ne!(
        a.tasks[0].error.as_deref(),
        Some("磁盘空间不足（保存目录剩余空间小于待下载量）"),
        "未探测任务不得触发磁盘预检失败（&& 变异体在 need!=0 && !probed 时误判）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn retry_countdown_expires_to_queued() {
    let mut a = mkapp("countdown");
    let mut t = queued(1, "cd.bin", "/tmp");
    t.state = TaskState::Failed;
    t.fail_kind = Some(FailKind::Transient);
    t.retry_in = Some(0.05);
    t.has_slot = true;
    a.tasks.push(t);
    pump(&mut a, 5, |x| x.tasks[0].state == TaskState::Queued).await;
    assert_eq!(
        a.tasks[0].state,
        TaskState::Queued,
        "到点必须转 Queued（`>` 变异体永不到期）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn retry_start_clears_only_expired_target() {
    let mut a = mkapp("retry-target");
    let dir = "/tmp";
    let mut t1 = queued(1, "a.bin", dir);
    t1.state = TaskState::Failed;
    t1.fail_kind = Some(FailKind::Transient);
    t1.retry_in = Some(0.05);
    t1.has_slot = true;
    t1.made_progress = true;
    let mut t2 = queued(2, "b.bin", dir);
    t2.state = TaskState::Paused;
    t2.made_progress = true;
    a.tasks.push(t1);
    a.tasks.push(t2);
    pump(&mut a, 5, |x| !x.tasks[0].made_progress).await;
    assert!(
        !a.tasks[0].made_progress,
        "目标任务标记必须被清（`==→!=` 变异体清错对象）"
    );
    assert!(a.tasks[1].made_progress, "非目标任务不得被动");
    a.shutdown().await;
}

#[tokio::test]
async fn retry_filter_requires_all_conditions() {
    let mut a = mkapp("retry-filter");
    a.max_slots = 0;
    let dir = "/tmp";
    let mut t1 = queued(1, "f1.bin", dir);
    t1.state = TaskState::Paused;
    t1.has_slot = true;
    t1.probed = true;
    let mut t2 = queued(2, "f2.bin", dir);
    t2.probed = true;
    let mut t3 = queued(3, "f3.bin", dir);
    t3.has_slot = true;
    for t in [&mut t1, &mut t2, &mut t3] {
        t.made_progress = true;
    }
    a.tasks.push(t1);
    a.tasks.push(t2);
    a.tasks.push(t3);
    a.tick().await;
    for (i, why) in [(0usize, "state"), (1usize, "has_slot"), (2usize, "probed")] {
        assert!(
            a.tasks[i].made_progress,
            "任务{}（不满足 {why}）不得被补发重试（|| 变异体误纳入）",
            i + 1
        );
    }
    a.shutdown().await;
}

#[tokio::test]
async fn non_downloading_speed_zeroed() {
    let mut a = mkapp("speed-zero");
    let mut t = queued(1, "s.bin", "/tmp");
    t.state = TaskState::Paused;
    t.speed = 5.0;
    a.tasks.push(t);
    a.tick().await;
    assert_eq!(
        a.tasks[0].speed, 0.0,
        "非下载态速度必须归零（== 变异体只清下载态）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn speed_hist_samples_after_interval() {
    let mut a = mkapp("hist-tick");
    tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
    a.tick().await;
    assert_eq!(
        a.speed_hist.len(),
        91,
        "初始 90 点 + 1 次采样（`<` 变异体永不采样）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn registry_periodic_save_not_immediate() {
    let mut a = mkapp("save-tick");
    let path = std::env::temp_dir().join(format!(
        "ezr-hard-eng-{}-save-tick.json",
        std::process::id()
    ));
    a.tick().await;
    assert!(
        !path.exists(),
        "5s 兜底未到不得写注册表（`<` 变异体首帧即写）"
    );
    a.shutdown().await;
    let _ = std::fs::remove_file(&path);
}

#[tokio::test]
async fn session_bytes_zero_speed_noop() {
    let mut a = mkapp("sb-zero");
    let mut t = queued(1, "z.bin", "/tmp");
    t.state = TaskState::Downloading;
    t.speed = 0.0;
    a.tasks.push(t);
    a.session_bytes = 100;
    a.tick().await;
    assert_eq!(a.session_bytes, 100, "零速不得改变累计（*= 变异体清零）");
    a.shutdown().await;
}

#[tokio::test]
async fn session_bytes_accumulates() {
    let mut a = mkapp("sb-acc");
    let mut t = queued(1, "a2.bin", "/tmp");
    t.state = TaskState::Downloading;
    t.downloaded = 400;
    a.tasks.push(t);
    a.session_bytes = 100;
    a.tick().await;
    assert_eq!(
        a.session_bytes, 100,
        "首次观察仅建基线，不得计入既有（sidecar 恢复）进度（+=→*= 变异体放大）"
    );
    if let Some(t) = a.tasks.get_mut(0) {
        t.downloaded = 1500;
    }
    a.tick().await;
    assert_eq!(
        a.session_bytes, 1200,
        "累计必须按真实字节增量累加（-= 变异体递减/下溢、*→+ 变异体越界）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn tick_clamps_selection() {
    let mut a = mkapp("sel-clamp");
    for i in 1..=2 {
        a.tasks.push(queued(i, &format!("c{i}.bin"), "/tmp"));
    }
    a.selected = 5;
    a.tick().await;
    assert_eq!(
        a.selected, 1,
        "selected 必须钳到 flen-1（`<` 变异体不钳、`+`/`/` 变异体越界）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn tick_clamps_scroll_lower_bound() {
    let mut a = mkapp("scroll-lo");
    for i in 1..=20 {
        a.tasks.push(queued(i, &format!("s{i}.bin"), "/tmp"));
    }
    a.visible_rows = 6;
    a.selected = 1;
    a.scroll = 3;
    a.tick().await;
    assert_eq!(
        a.scroll, 1,
        "scroll 须收敛到 selected（`<`/`==` 变异体不动）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn tick_clamps_scroll_upper_bound() {
    let mut a = mkapp("scroll-hi");
    for i in 1..=20 {
        a.tasks.push(queued(i, &format!("u{i}.bin"), "/tmp"));
    }
    a.visible_rows = 6;
    a.selected = 8;
    a.scroll = 2;
    a.tick().await;
    assert_eq!(
        a.scroll, 3,
        "selected 8 出窗（≥ 2+6）→ scroll = 8+1-6 = 3（`+`/`-`/`*` 变异体不成立）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn probed_renames_and_transitions() {
    let addr = stub_with(
        "Content-Disposition: attachment; filename=\"b.bin\"\r\n",
        8_000_000,
        true,
    );
    let mut a = mkapp("probed-basic");
    let dir = std::env::temp_dir().join(format!("ezr-hard-pb-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(2),
        None,
    );
    pump(&mut a, 20, |x| x.tasks[0].probed).await;
    assert!(a.tasks[0].probed, "必须完成探测");
    assert!(
        a.tasks[0].name.starts_with("b.bin"),
        "CD 名必须回写（find/守卫/`&&→||`/apply 变异体保持 f.bin）: {}",
        a.tasks[0].name
    );
    assert_eq!(
        a.tasks[0].state,
        TaskState::Downloading,
        "探测后必须转下载中（`==→!=` 变异体不转）"
    );
    a.shutdown().await;
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn probed_no_rename_when_downloaded() {
    let addr = stub_with(
        "Content-Disposition: attachment; filename=\"b.bin\"\r\n",
        64_000,
        false,
    );
    let mut a = mkapp("probed-keep");
    let dir = std::env::temp_dir().join(format!("ezr-hard-pk-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(2),
        None,
    );
    a.tasks[0].downloaded = 100;
    pump(&mut a, 20, |x| x.tasks[0].probed).await;
    assert!(a.tasks[0].probed);
    assert_eq!(
        a.tasks[0].name, "f.bin",
        "downloaded>0 时必须保留原名（guard→true / || 变异体会改名）"
    );
    a.shutdown().await;
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn probed_rename_dedupes_task_conflict() {
    let addr = stub_with(
        "Content-Disposition: attachment; filename=\"b.bin\"\r\n",
        64_000,
        false,
    );
    let mut a = mkapp("probed-conflict");
    let dir = std::env::temp_dir().join(format!("ezr-hard-pc-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(2),
        None,
    );
    let mut t2 = queued(2, "b.bin", &dir.to_string_lossy());
    t2.state = TaskState::Paused;
    a.tasks.push(t2);
    pump(&mut a, 20, |x| x.tasks[0].probed).await;
    assert!(
        a.tasks[0].name.starts_with("b.bin.1"),
        "任务表已占用 b.bin → 去重为 b.bin.1 系（taken 闭包比较符变异体保持 b.bin/f.bin）"
    );
    a.shutdown().await;
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn probed_rename_dedupes_disk_conflict() {
    let addr = stub_with(
        "Content-Disposition: attachment; filename=\"b.bin\"\r\n",
        64_000,
        false,
    );
    let mut a = mkapp("probed-disk");
    let dir = std::env::temp_dir().join(format!("ezr-hard-pd-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("b.bin"), b"occupied").unwrap();
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(2),
        None,
    );
    pump(&mut a, 20, |x| x.tasks[0].probed).await;
    assert!(
        a.tasks[0].name.starts_with("b.bin.1"),
        "盘上占用必须去重（`||→&&` 变异体漏检盘上冲突）: {}",
        a.tasks[0].name
    );
    a.shutdown().await;
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn progress_updates_bytes_and_progress_flag() {
    let addr = stub_trickle();
    let mut a = mkapp("progress");
    let dir = std::env::temp_dir().join(format!("ezr-hard-pg-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(1),
        None,
    );
    pump(&mut a, 20, |x| {
        x.tasks[0].downloaded > 0 && x.tasks[0].made_progress
    })
    .await;
    assert!(
        a.tasks[0].downloaded > 0,
        "Progress 必须更新已下载字节（find `==→!=` 变异体不更新）"
    );
    assert!(
        a.tasks[0].made_progress,
        "downloaded>0 必须置进展标记（`<`/`==` 变异体不置）"
    );
    a.shutdown().await;
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn blocks_ledger_ignored_no_invalidation_toast() {
    let addr = stub_with("", 2000, false);
    let mut a = mkapp("blocks-ledger-ignored");
    let dir = std::env::temp_dir().join(format!("ezr-hard-inv2-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    legacy_sidecar_v1(&dir, 1);
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(2),
        None,
    );
    a.tasks[0].downloaded = 500;
    a.tasks[0].resume_orphan = false;
    pump(&mut a, 15, |x| {
        x.tasks[0].state == crate::model::TaskState::Completed
    })
    .await;
    assert_eq!(
        a.tasks[0].name, "f.bin",
        "v1 旧台账不接管：原名从头下载不改道（D90/D98）；实际 name={}",
        a.tasks[0].name
    );
    assert_eq!(
        a.tasks[0].state,
        crate::model::TaskState::Completed,
        "按无台账新任务处理直至完成（D90）；实际 state={:?} err={:?}",
        a.tasks[0].state,
        a.tasks[0].error
    );
    assert!(
        a.toast.is_none()
            || !a
                .toast
                .as_deref()
                .is_some_and(|t| t.contains("作废") || t.contains("从头")),
        "旧规则失效作废提示不适用（D90 无提示）: {:?}",
        a.toast
    );
    a.shutdown().await;
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn blocks_orphan_ledger_not_adopted_downloads_in_place() {
    let addr = stub_with("", 2000, false);
    let mut a = mkapp("blocks-orphan-not-adopted");
    let dir = std::env::temp_dir().join(format!("ezr-hard-orph-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    legacy_sidecar_v1(&dir, 99);
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(2),
        None,
    );
    assert!(
        !a.tasks[0].resume_orphan,
        "v1 旧台账非续传来源（D98）：无台账处理，孤儿候选标记不置位"
    );
    a.tasks[0].downloaded = 500;
    pump(&mut a, 15, |x| {
        x.tasks[0].state == crate::model::TaskState::Completed
    })
    .await;
    assert_eq!(
        a.tasks[0].name, "f.bin",
        "v1 旧台账不孤儿改道，原名从头下载（D90/D98）；实际 name={}",
        a.tasks[0].name
    );
    assert_eq!(
        a.tasks[0].state,
        crate::model::TaskState::Completed,
        "孤儿改道裁决不适用，按无台账处理直至完成（D90/D98）；实际 state={:?} err={:?}",
        a.tasks[0].state,
        a.tasks[0].error
    );
    assert!(
        a.toast.is_none()
            || !a
                .toast
                .as_deref()
                .is_some_and(|t| t.contains("作废") || t.contains("从头")),
        "改道/作废提示均不适用（D90 静默）: {:?}",
        a.toast
    );
    a.shutdown().await;
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn verify_done_completes_task() {
    let addr = stub_with("", 128_000, false);
    let data = data_pattern(128_000);
    let idx = crate::model::checksum::algo_index_by_name("SHA-256").unwrap();
    let good = crate::model::checksum::digest_bytes(&data, idx);
    let mut a = mkapp("verify-ok");
    let dir = std::env::temp_dir().join(format!("ezr-hard-vo-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(2),
        Some(Checksum {
            algo: "SHA-256",
            value: good,
        }),
    );
    pump(&mut a, 30, |x| x.tasks[0].state == TaskState::Completed).await;
    assert_eq!(
        a.tasks[0].state,
        TaskState::Completed,
        "校验通过必须完成（find `==→!=` 变异体停在校验中）"
    );
    assert_eq!(a.tasks[0].verify_ok, Some(true));
    a.shutdown().await;
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn transient_failure_auto_retries() {
    let mut a = mkapp("auto-retry");
    a.add_cli_task("http://127.0.0.1:1/none.bin".into(), None, Some(1), None);
    pump(&mut a, 40, |x| x.tasks[0].state == TaskState::Failed).await;
    assert_eq!(a.tasks[0].state, TaskState::Failed);
    assert!(
        a.tasks[0].retry_in.is_some(),
        "瞬时失败必须有自动重试倒计时（delete-arm 变异体落入停等臂）"
    );
    assert!(a.tasks[0].has_slot, "待自动重试必须继续占槽");
    assert!(
        a.toast.as_deref().is_some_and(|t| t.contains("自动重试")),
        "toast={:?}",
        a.toast
    );
    a.shutdown().await;
}

#[tokio::test]
async fn add_task_persists_registry() {
    let mut a = mkapp("persist");
    let dir = std::env::temp_dir().join(format!("ezr-hard-ps-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    a.add_cli_task(
        "http://example.com/p.bin".into(),
        Some(dir.to_string_lossy().into_owned()),
        None,
        None,
    );
    let reg =
        std::env::temp_dir().join(format!("ezr-hard-eng-{}-persist.json", std::process::id()));
    assert!(reg.exists(), "添加任务后注册表必须落盘（no-op 变异体不写）");
    a.shutdown().await;
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_file(&reg);
}

#[tokio::test]
async fn reverify_reads_companion_checksum() {
    let addr = stub_with("", 128_000, false);
    let data = data_pattern(128_000);
    let idx = crate::model::checksum::algo_index_by_name("SHA-256").unwrap();
    let good = crate::model::checksum::digest_bytes(&data, idx);
    let mut a = mkapp("reverify");
    let dir = std::env::temp_dir().join(format!("ezr-hard-rv-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(2),
        Some(Checksum {
            algo: "SHA-256",
            value: "0".repeat(64),
        }),
    );
    pump(&mut a, 30, |x| {
        x.tasks[0].state == TaskState::Failed && x.tasks[0].fail_kind == Some(FailKind::Verify)
    })
    .await;
    assert_eq!(
        a.tasks[0].fail_kind,
        Some(FailKind::Verify),
        "错误期望值必须以校验失败收场"
    );
    std::fs::write(dir.join("f.bin.sha256"), &good).unwrap();
    a.on_key(KeyCode::Char('r'), KeyModifiers::empty());
    pump(&mut a, 30, |x| x.tasks[0].state == TaskState::Completed).await;
    assert_eq!(
        a.tasks[0].state,
        TaskState::Completed,
        "R 读伴随纠正期望值后必须校验通过（resolve_checksum→None 变异体永远失败）"
    );
    a.shutdown().await;
    let _ = std::fs::remove_dir_all(&dir);
}
