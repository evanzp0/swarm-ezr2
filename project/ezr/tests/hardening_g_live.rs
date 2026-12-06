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

#[path = "../src/app/mod.rs"]
mod app;
#[path = "../src/bt/mod.rs"]
mod bt;
#[path = "../src/engine/mod.rs"]
mod engine;
#[path = "common/fixture.rs"]
mod fixture;
#[path = "../src/model/mod.rs"]
mod model;
#[path = "../src/multiline.rs"]
mod multiline;
#[path = "../src/scrollbar.rs"]
mod scrollbar;
#[path = "../src/textfield.rs"]
mod textfield;

#[path = "tests/mod.rs"]
mod tests;

use app::App;
use crossterm::event::{KeyCode, KeyModifiers};
use model::config::Config;
use model::sidecar::{Sidecar, SidecarTask, SidecarValidators, SIDECAR_VERSION};
use model::{unix_now, Checksum, FailKind, Protocol, Task, TaskState};

fn mkapp(tag: &str) -> App {
    let reg = std::env::temp_dir().join(format!("ezr-hard-eng-{}-{tag}.json", std::process::id()));
    App::new(Config::default(), reg.to_string_lossy().into_owned())
}

async fn pump(app: &mut App, secs: u64, done: impl Fn(&App) -> bool) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    while std::time::Instant::now() < deadline {
        app.tick().await;
        if done(app) {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
}

async fn shutdown(mut a: App) {
    a.shutdown().await;
}

#[tokio::test]
async fn failure_at_limit_toast_reports_exhausted_retries() {
    let root = crate::model::testenv::uniq_tmp_dir("ezr-hard-al-root");
    let save = crate::model::testenv::uniq_tmp_dir("ezr-hard-al-save");
    std::fs::write(root.join("f503.bin"), vec![0u8; 1024]).expect("写 fixture 文件");
    let (_fx, port) = fixture::spawn_serve(&root);

    let mut a = mkapp("at-limit-toast");
    let t = Task::new_queued(
        1,
        "f503.bin".into(),
        Protocol::Http,
        format!("http://127.0.0.1:{port}/f503.bin?status=503"),
        save.to_string_lossy().into_owned(),
        1,
        2,
        None,
        crate::model::config::ProxyChoice::Direct,
        unix_now(),
    );
    a.tasks.push(t);
    a.selected = 0;

    let toast1 = std::cell::RefCell::new(String::new());
    pump(&mut a, 10, |x| {
        if x.tasks[0].state == TaskState::Failed && x.tasks[0].retry_in.is_some() {
            *toast1.borrow_mut() = x.toast.clone().unwrap_or_default();
            return true;
        }
        false
    })
    .await;
    assert_eq!(
        a.tasks[0].state,
        TaskState::Failed,
        "503 → Transient：首次失败进入自动重试倒计时"
    );
    assert!(
        toast1.borrow().contains("自动重试"),
        "首次失败 toast = 自动重试口径: [{}]",
        toast1.borrow()
    );

    let toast2 = std::cell::RefCell::new(String::new());
    pump(&mut a, 25, |x| {
        if x.tasks[0].state == TaskState::Failed && x.tasks[0].retry_in.is_none() {
            *toast2.borrow_mut() = x.toast.clone().unwrap_or_default();
            return true;
        }
        false
    })
    .await;
    assert!(
        toast2.borrow().contains("已达最大重试次数") && toast2.borrow().contains("停止自动重试"),
        "达上限 toast = at_limit 臂口径（n/m + 停止自动重试）: [{}]",
        toast2.borrow()
    );
    assert!(
        toast2.borrow().contains("按 R 手动重试"),
        "达上限 toast 指引手动重试入口: [{}]",
        toast2.borrow()
    );
    assert!(
        a.tasks[0].retry_in.is_none() && !a.tasks[0].has_slot,
        "达上限：停等释放槽位"
    );
    a.shutdown().await;
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&save);
}

#[tokio::test]
async fn block_worker_completes_multi_block_download() {
    let root = crate::model::testenv::uniq_tmp_dir("ezr-hard-bw-root");
    let save = crate::model::testenv::uniq_tmp_dir("ezr-hard-bw-save");
    std::fs::write(root.join("f.bin"), vec![7u8; 3_000_000]).expect("写 fixture 文件");
    let (_fx, port) = fixture::spawn_serve(&root);
    let mut a = mkapp("block-complete");
    a.add_cli_task(
        format!("http://127.0.0.1:{port}/f.bin"),
        Some(save.to_string_lossy().into_owned()),
        Some(4),
        None,
    );
    pump(&mut a, 30, |x| x.tasks[0].state == TaskState::Completed).await;
    assert_eq!(
        a.tasks[0].state,
        TaskState::Completed,
        "多块下载必须整块完成（mark_done + 领块循环推进）"
    );
    assert_eq!(a.tasks[0].downloaded, 3_000_000, "多块路径字节守恒");
    a.shutdown().await;
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&save);
}

#[tokio::test]
async fn block_worker_pause_mid_download_preserves_partial_block() {
    let root = crate::model::testenv::uniq_tmp_dir("ezr-hard-bwp-root");
    let save = crate::model::testenv::uniq_tmp_dir("ezr-hard-bwp-save");
    std::fs::write(root.join("slow.bin"), vec![0u8; 3_000_000]).expect("写 fixture 文件");
    let (_fx, port) = fixture::spawn_serve(&root);
    let mut a = mkapp("block-pause-mid");
    a.add_cli_task(
        format!("http://127.0.0.1:{port}/slow.bin?speed=20000"),
        Some(save.to_string_lossy().into_owned()),
        Some(4),
        None,
    );
    pump(&mut a, 15, |x| {
        x.tasks[0].state == TaskState::Downloading && x.tasks[0].downloaded > 0
    })
    .await;
    assert_eq!(a.tasks[0].state, TaskState::Downloading, "慢速门控下在传");
    let before = a.tasks[0].downloaded;
    a.selected = 0;
    a.toggle_pause();
    pump(&mut a, 15, |x| x.tasks[0].state == TaskState::Paused).await;
    assert_eq!(a.tasks[0].state, TaskState::Paused, "暂停收尾");
    assert!(
        a.tasks[0].downloaded >= before,
        "块内已写字节保留（不回退）"
    );
    a.shutdown().await;
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&save);
}

#[tokio::test]
async fn clear_completed_spares_live_task_conn_ledger() {
    let root = crate::model::testenv::uniq_tmp_dir("ezr-hard-cc-root");
    let save = crate::model::testenv::uniq_tmp_dir("ezr-hard-cc-save");
    std::fs::write(root.join("slow.bin"), vec![0u8; 200_000]).expect("写 fixture 文件");
    let (_fx, port) = fixture::spawn_serve(&root);

    let mut a = mkapp("clear-completed-ledger");
    let mut done = crate::model::sample_task();
    done.id = 1;
    done.name = "done.bin".into();
    done.state = TaskState::Completed;
    let slow = Task::new_queued(
        2,
        "slow.bin".to_string(),
        Protocol::Http,
        format!("http://127.0.0.1:{port}/slow.bin?speed=20000"),
        save.to_string_lossy().into_owned(),
        1,
        3,
        None,
        crate::model::config::ProxyChoice::Direct,
        unix_now(),
    );
    a.tasks.push(done);
    a.tasks.push(slow);
    a.selected = 0;

    let mut populated = false;
    for _ in 0..100 {
        a.tick().await;
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        if a.conn_cum_of(2, 1) > 0 {
            populated = true;
            break;
        }
        assert_ne!(
            a.tasks[1].state,
            TaskState::Failed,
            "下载不应失败（fixture 可用）"
        );
    }
    assert!(populated, "连接级累计未填充（fixture/引擎异常）");
    assert_eq!(
        a.tasks[1].state,
        TaskState::Downloading,
        "慢速门控下仍在下载"
    );

    a.clear_completed();
    assert_eq!(a.tasks.len(), 1, "仅已完成任务被移出列表");
    assert_eq!(a.tasks[0].id, 2, "未完成任务保留");
    assert!(
        a.conn_cum_of(2, 1) > 0,
        "清理不得波及未完成任务的连接级累计账本"
    );
    shutdown(a).await;
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&save);
}
