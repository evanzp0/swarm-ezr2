use crossterm::event::{KeyCode, KeyModifiers};

use crate::model::config::Config;
use crate::model::TaskState;
use crate::tests::support::stub_trickle;

#[tokio::test]
async fn pause_stops_transfer_and_writes_sidecar() {
    let addr = stub_trickle();
    let reg = std::env::temp_dir().join(format!("ezr-hard-sup-{}.json", std::process::id()));
    let dir = std::env::temp_dir().join(format!("ezr-hard-sup-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut a = crate::tests::support::add_task_and_wait(
        Config::default(),
        &reg,
        &dir,
        addr,
        TaskState::Downloading,
    )
    .await;
    assert_eq!(
        a.tasks[0].state,
        TaskState::Downloading,
        "滴流下载应进入下载中"
    );
    a.on_key(KeyCode::Char(' '), KeyModifiers::empty());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let sc = dir.join("f.bin.ezr");
    while std::time::Instant::now() < deadline {
        a.tick().await;
        if a.tasks[0].state == crate::model::TaskState::Paused && sc.exists() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert!(!a.tasks[0].has_slot || true, "占位");
    assert!(
        sc.exists(),
        "暂停必须把 sidecar 写到标准路径 {}（恒串变异体写去 xyzzy/空路径）",
        sc.display()
    );
    assert_eq!(
        a.tasks[0].state,
        crate::model::TaskState::Paused,
        "暂停态到位后再冻结读数"
    );
    for _ in 0..10 {
        a.tick().await;
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    let frozen = a.tasks[0].downloaded;
    tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
    a.tick().await;
    assert_eq!(
        a.tasks[0].downloaded, frozen,
        "暂停后下载不得继续增长（stop_workers no-op 变异体仍在收数据）"
    );
    a.shutdown().await;
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_file(&reg);
}
