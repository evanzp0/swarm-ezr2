use super::{App, Dialog, DialogKind};

pub(crate) fn make_app_in(prefix: &str, tag: &str) -> App {
    let dir = crate::model::testenv::uniq_tmp_dir(&format!("{prefix}-{tag}"));
    let reg = dir.join("registry.json").to_string_lossy().into_owned();
    let cfg = crate::model::config::Config {
        bt_use_dht: false,
        bt_use_lsd: false,
        ..crate::model::config::Config::default()
    };
    App::new(cfg, reg)
}

pub(crate) fn uniq_home_dir(tag: &str) -> Option<std::path::PathBuf> {
    let home = crate::model::config::home_dir()?;
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let dir = home.join(format!(".ezr-{tag}-{}-{ms}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    Some(dir)
}

pub(crate) fn dl_task(id: u32, name: &str) -> crate::model::Task {
    let mut t = crate::model::sample_task();
    t.id = id;
    t.name = name.to_string();
    t.state = crate::model::TaskState::Downloading;
    t.probed = true;
    t.total = 5_000_000;
    t
}

pub(crate) fn dl_task_mb(id: u32, name: &str) -> crate::model::Task {
    dl_task(id, name)
}

pub(crate) fn seed_queued(app: &mut App, n: usize) {
    for _ in 0..n {
        let mut t = dl_task(1, "t.bin");
        t.state = crate::model::TaskState::Queued;
        app.tasks.push(t);
    }
}

pub(crate) fn dialog(kind: DialogKind, focus: usize) -> Dialog {
    Dialog {
        kind,
        focus,
        ck_type: 4,
        ck_sel: 4,
        ..Dialog::blank()
    }
}

pub(crate) fn preset_resume_sidecar(dir: &std::path::Path) {
    preset_sidecar_named(dir, "r.bin");
}

pub(crate) fn preset_sidecar_named(dir: &std::path::Path, name: &str) {
    let sc = crate::model::sidecar::Sidecar::build(
        crate::model::sidecar::SidecarValidators::default(),
        1000,
        &[(0, 0, 1000)],
        None,
        None,
        crate::model::sidecar::SidecarTask {
            id: 99,
            added_at: 0,
            save_dir: dir.to_string_lossy().into_owned(),
            concurrency: 4,
            protocol: crate::model::Protocol::Http,
        },
    );
    let ext = crate::model::namegen::SIDECAR_EXT;
    sc.save(&dir.join(format!("{name}{ext}")).to_string_lossy())
        .ok();
}

pub(crate) fn task_with_conns(
    id: u32,
    name: &str,
    state: crate::model::TaskState,
    n: usize,
) -> crate::model::Task {
    let mut t = crate::model::sample_task();
    t.id = id;
    t.name = name.to_string();
    t.state = state;
    t.connections = (1..=n)
        .map(|i| crate::model::Connection {
            id: i,
            start: (i as u64 - 1) * 1000,
            end: i as u64 * 1000,
            done: 100,
        })
        .collect();
    t
}

pub(crate) fn bt_conn_row(id: usize, addr: &str) -> crate::app::BtConnRow {
    crate::app::BtConnRow {
        id,
        addr: addr.to_string(),
        protocol: "TCP".into(),
        down_speed: 0.0,
        cum_down: 0,
        up_speed: 0.0,
        cum_up: 0,
        client: "QB".to_string(),
        seeder: false,
        flags: "-".to_string(),
        relevance: 0.0,
    }
}

pub(crate) fn bt_task(id: u32, state: crate::model::TaskState) -> crate::model::Task {
    let mut t = crate::model::sample_task();
    t.id = id;
    t.protocol = crate::model::Protocol::Bt;
    t.name = "tor".to_string();
    t.url = "/tmp/tor.torrent".to_string();
    t.state = state;
    t.probed = true;
    t.total = 12;
    t.bt = Some(crate::model::BtTaskData {
        source: "/tmp/tor.torrent".to_string(),
        trackers: vec!["udp://seed/ann".to_string()],
        piece_length: 4,
        files: vec![crate::model::BtFile {
            path: "tor".to_string(),
            size: 12,
            selected: true,
        }],
        upload_paused: false,
        sequential: false,
        super_seeding: false,
        magnet: None,
        btih_hex: None,
        info_bytes_b64: None,
        seed_peers: Vec::new(),
        private: false,
    });
    t
}

pub(crate) fn seed_bt_conn_speeds(app: &mut App, task_id: u32, conn_id: usize, down: f64, up: f64) {
    use crate::app::BtConnSpeedStat;
    let mut st = BtConnSpeedStat::default();
    for _ in 0..60 {
        st.down_ema.push(down);
        st.up_ema.push(up);
    }
    app.bt_conn_stats.insert((task_id, conn_id), st);
}

pub(crate) async fn recv_cmd(
    rx: &mut tokio::sync::mpsc::Receiver<crate::engine::Cmd>,
) -> crate::engine::Cmd {
    tokio::time::timeout(std::time::Duration::from_secs(2), rx.recv())
        .await
        .expect("引擎命令应在超时前到达")
        .expect("发送端存活，命令应为 Some")
}

pub(crate) async fn assert_no_cmd(rx: &mut tokio::sync::mpsc::Receiver<crate::engine::Cmd>) {
    let got = tokio::time::timeout(std::time::Duration::from_millis(120), rx.recv()).await;
    assert!(
        got.is_err(),
        "不应向引擎发送命令，实际收到: {:?}",
        got.ok().flatten()
    );
}
