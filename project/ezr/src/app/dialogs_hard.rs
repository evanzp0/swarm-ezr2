use super::testutil::make_app_in;
use super::{App, Dialog, DialogKind};
use crate::model::checksum::checksum_dropdown;
use crate::model::namegen::{DOWNLOADING_EXT, SIDECAR_EXT};
use crate::textfield::TextInput;

fn app(tag: &str) -> App {
    make_app_in("ezr-dlgshard", tag)
}

fn add_dialog(url: &str) -> Dialog {
    Dialog {
        kind: DialogKind::Add,
        url: TextInput::with_value(url),
        ..Dialog::blank()
    }
}

fn spawn_task(a: &mut App, tag: &str) {
    a.dialog = Some(add_dialog(&format!("http://example.com/{tag}.bin")));
    a.dlg_add_only();
}

#[tokio::test]
async fn checksum_out_of_range_ck_type_keeps_dialog_and_toasts_empty() {
    let mut a = app("ck-oob");
    let n = checksum_dropdown().len();
    let mut d = add_dialog("http://example.com/ck.bin");
    d.ck_type = n;
    a.dialog = Some(d);
    a.dlg_add_only();
    assert!(a.tasks.is_empty(), "越界 ck_type 不得注册任务");
    let toast = a.toast.unwrap_or_default();
    assert!(
        toast.contains("校验码不可为空"),
        "越界 ck_type 折返末位算法且 ck_raw 为空应报空校验码 toast，实际: {toast}"
    );
}

#[tokio::test]
async fn prefill_dialog_down_limit_prefills_fmt_cfg_value() {
    let mut a = app("prefill-dl");
    a.cfg.task_max_download_speed = 2048;
    let d = a.prefill_dialog(4);
    assert_eq!(d.down_limit.value, "2 KiB/s");
}

#[tokio::test]
async fn prefill_dialog_up_limit_prefills_fmt_cfg_value() {
    let mut a = app("prefill-ul");
    a.cfg.task_max_upload_speed = 4096;
    let d = a.prefill_dialog(4);
    assert_eq!(d.up_limit.value, "4 KiB/s");
}

#[tokio::test]
async fn prefill_dialog_down_prefill_carries_cfg_value() {
    let mut a = app("prefill-dp");
    a.cfg.task_max_download_speed = 2048;
    let d = a.prefill_dialog(4);
    assert_eq!(d.down_prefill, 2048);
}

#[tokio::test]
async fn prefill_dialog_up_prefill_carries_cfg_value() {
    let mut a = app("prefill-up");
    a.cfg.task_max_upload_speed = 4096;
    let d = a.prefill_dialog(4);
    assert_eq!(d.up_prefill, 4096);
}

#[tokio::test]
async fn prefill_dialog_proxy_sel_uses_default_proxy_sel() {
    let mut a = app("prefill-proxy");
    a.default_proxy_sel = 1;
    let d = a.prefill_dialog(4);
    assert_eq!(d.proxy_sel, 1);
}

#[tokio::test]
async fn finish_add_clamped_proxy_sel_registers_task() {
    let mut a = app("proxy-clamp");
    let mut d = add_dialog("http://example.com/px.bin");
    d.proxy_sel = a.proxy_options.len();
    a.dialog = Some(d);
    a.dlg_add_only();
    assert_eq!(a.tasks.len(), 1, "越界 proxy_sel 被钳制后任务正常注册");
}

#[tokio::test]
async fn activate_delete_btn0_removes_task_with_keep_files_toast() {
    let mut a = app("del-btn0");
    spawn_task(&mut a, "del");
    assert_eq!(a.tasks.len(), 1);
    a.dlg_activate_delete(0);
    assert!(a.tasks.is_empty(), "btn 0 应移除任务（保留文件）");
    let toast = a.toast.unwrap_or_default();
    assert!(
        toast.contains("保留文件"),
        "btn 0 的 toast 应含「保留文件」，实际: {toast}"
    );
}

#[tokio::test]
async fn remove_task_evicts_only_target_id_from_seed_resume() {
    let mut a = app("seed-resume");
    spawn_task(&mut a, "sr");
    let id = a.tasks[0].id;
    let other = id + 1;
    a.pending_seed_resume = vec![id, other];
    a.remove_task(0, id, false);
    assert_eq!(
        a.pending_seed_resume,
        vec![other],
        "remove_task 只逐出目标 id，保留其他 id"
    );
}

#[tokio::test]
async fn delete_task_files_removes_main_file_and_sidecars() {
    let dir = crate::model::testenv::uniq_tmp_dir("ezr-dlg-dtf");
    let name = "asset.bin";
    let main = dir.join(name);
    std::fs::write(&main, b"payload").unwrap();
    let dl = dir.join(format!("{name}{DOWNLOADING_EXT}"));
    std::fs::write(&dl, b"part").unwrap();
    let sc = dir.join(format!("{name}{SIDECAR_EXT}"));
    std::fs::write(&sc, b"state").unwrap();
    App::delete_task_files(&dir.to_string_lossy(), name);
    assert!(!main.exists(), "主文件应被删除");
    assert!(!dl.exists(), "下载中 sidecar 应被删除");
    assert!(!sc.exists(), "状态 sidecar 应被删除");
    let _ = std::fs::remove_dir_all(&dir);
}
