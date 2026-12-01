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
#[path = "../src/multiline.rs"]
mod multiline;
#[path = "../src/textfield.rs"]
mod textfield;

use std::io::{Read, Write};
use std::time::Duration;

use engine::Throttle;

#[tokio::test]
async fn throttle_burst_cap_is_rate_times_burst_window() {
    let t = Throttle::new(10_000_000);
    tokio::time::sleep(Duration::from_millis(600)).await;
    let r = tokio::time::timeout(Duration::from_millis(50), t.acquire(11_000_000)).await;
    assert!(
        r.is_err(),
        "11MB > 10MB（rate×BURST_SECS=1.0s）桶容量应等待；立即完成说明 cap 被放大"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn throttle_drain_exits_immediately_at_zero_remaining() {
    let t = Throttle::new(100_000);
    let r = tokio::time::timeout(Duration::from_secs(2), t.acquire(10_000)).await;
    assert!(r.is_ok(), "预取 10KB 必须立即完成");
    let r = tokio::time::timeout(Duration::from_millis(80), t.acquire(40_000)).await;
    assert!(
        r.is_ok(),
        "40KB ≤ 剩余 40KB 必须立即完成（变异体在剩余 0 处死循环）"
    );
}

#[tokio::test]
async fn verify_command_spawns_verify_task() {
    let dir = std::env::temp_dir().join(format!("ezr-hard-verify-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("mkdir");
    let content = b"ezr hardening verify payload";
    let dl = dir.join("v.downloading");
    let fin = dir.join("v.bin");
    let side = dir.join("v.downloading.sidecar");
    std::fs::write(&dl, content).expect("write dl");
    std::fs::write(&side, "{}").expect("write sidecar");
    let idx = model::checksum::algo_index_by_name("SHA-256").expect("SHA-256 in CHECKSUM_ALGOS");
    let expected = model::checksum::digest_bytes(content, idx);

    let (evt_tx, mut evt_rx) = tokio::sync::mpsc::channel(16);
    let h = engine::EngineHandle::start(&model::config::Config::default(), evt_tx);
    h.send(engine::Cmd::Verify {
        spec: engine::VerifySpec {
            id: 7,
            path: dl.to_string_lossy().into_owned(),
            final_path: fin.to_string_lossy().into_owned(),
            sidecar_path: side.to_string_lossy().into_owned(),
            algo: "SHA-256",
            expected,
        },
    })
    .await;

    let evt = tokio::time::timeout(Duration::from_secs(5), evt_rx.recv())
        .await
        .expect("5s 内必须收到校验事件")
        .expect("通道未关闭");
    match evt {
        engine::Evt::VerifyDone {
            id, ok, computed, ..
        } => {
            assert_eq!(id, 7);
            assert!(ok, "摘要应匹配 computed={computed}");
        }
        other => panic!("首个事件应为 VerifyDone，got {other:?}"),
    }
    assert!(fin.exists(), "校验通过后必须改名到最终路径");
    assert!(!dl.exists(), "校验通过后 .downloading 必须消失");
    let _ = std::fs::remove_file(&side);
    let _ = std::fs::remove_dir_all(&dir);
}
