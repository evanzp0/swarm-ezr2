use super::App;
use crate::model::registry::Registry;
use crate::model::sidecar::Sidecar;
use crate::model::{Task, TaskState};

impl App {
    pub(super) fn restore(path: &str) -> Vec<Task> {
        let Some(reg) = Registry::load(path) else {
            return Vec::new();
        };
        let mut tasks = reg.restore_tasks();
        for t in &mut tasks {
            if t.protocol.is_bt() {
                if let Some(bt) = t.bt.clone() {
                    if t.state == TaskState::Seeding {
                        // 十轮 BugF：做种任务完成时 sidecar 已删，重启后 piece
                        // 显示集直接合成 covered 全集——修改任务窗口文件进度、
                        // 分块窗口立即 100%（引擎重启校验后保持同口径）。
                        let covered = bt.covered_pieces();
                        t.downloaded = t.downloaded.max(bt.selected_bytes_of_pieces(&covered));
                        t.done_blocks = covered;
                        t.partial_blocks.clear();
                    } else {
                        let bt_path = crate::model::namegen::sidecar_path_of(&t.save_dir, &t.name);
                        if let Some(sc) = crate::model::BtSidecar::load_full(&bt_path) {
                            let pieces: Vec<u32> = sc
                                .done_pieces
                                .into_iter()
                                .filter(|p| {
                                    u64::from(*p) * u64::from(bt.piece_length.max(1))
                                        < bt.files.iter().map(|f| f.size).sum::<u64>()
                                })
                                .collect();
                            t.downloaded = t.downloaded.max(bt.selected_bytes_of_pieces(&pieces));
                            t.done_blocks = pieces;
                            let covered = bt.covered_pieces();
                            t.partial_blocks = sc
                                .partial_pieces
                                .iter()
                                .filter(|pp| covered.binary_search(&pp.piece).is_ok())
                                .map(|pp| pp.piece)
                                .collect();
                        }
                    }
                }
                continue;
            }
            let sc = Sidecar::load(&t.sidecar_path());
            if let Some(sc) = sc {
                t.downloaded = t.downloaded.max(sc.downloaded);
                t.total = if t.total > 0 { t.total } else { sc.size };
                t.dynamic = true;
                // HTTP 动态段还原（D98/D99⑤）：平铺段 (start,cursor,end) 直入
                // segments（reserved=cursor，暂停态无在写）。
                if t.segments.is_empty() && !sc.segments.is_empty() {
                    t.segments = sc.segments.iter().map(|&(s, c, _)| (s, c, c)).collect();
                }
            }
        }
        tasks
    }
}

#[cfg(test)]
mod hardening_restore {
    use super::App;
    use crate::model::registry::Registry;
    use crate::model::sidecar::Sidecar;
    use crate::model::TaskState;

    fn http_task(id: u32, name: &str, save_dir: &str) -> crate::model::Task {
        let mut t = crate::model::sample_task();
        t.id = id;
        t.protocol = crate::model::Protocol::Http;
        t.name = name.to_string();
        t.save_dir = save_dir.to_string();
        t.state = TaskState::Paused;
        t.total = 2_000;
        t
    }

    fn write_registry(dir: &std::path::Path, tasks: &[crate::model::Task]) -> std::path::PathBuf {
        let reg = Registry::from_tasks(tasks);
        let reg_path = dir.join("registry.json");
        reg.save(reg_path.to_str().unwrap()).unwrap();
        reg_path
    }

    fn http_sidecar_flat(dir: &str, id: u32, name: &str, size: u64, segs: &[(u64, u64, u64)]) {
        let task = crate::model::sidecar::SidecarTask {
            id,
            added_at: 0,
            save_dir: dir.to_string(),
            concurrency: 4,
            protocol: crate::model::Protocol::Http,
        };
        let sc = Sidecar::build(
            crate::model::sidecar::SidecarValidators::default(),
            size,
            segs,
            None,
            None,
            task,
        );
        let mut t = crate::model::sample_task();
        t.id = id;
        t.name = name.to_string();
        t.save_dir = dir.to_string();
        sc.save(&t.sidecar_path()).unwrap();
    }

    #[test]
    fn restore_flat_sidecar_feeds_segments() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-rh-flat");
        let sd = dir.to_string_lossy().into_owned();
        let t = http_task(13, "z.bin", &sd);
        let reg_path = write_registry(&dir, &[t]);
        http_sidecar_flat(
            &sd,
            13,
            "z.bin",
            2_000,
            &[(0, 1_000, 1_000), (1_000, 1_400, 2_000)],
        );
        let tasks = App::restore(reg_path.to_str().unwrap());
        assert_eq!(
            tasks[0].segments,
            vec![(0, 1_000, 1_000), (1_000, 1_400, 1_400)],
            "平铺段入 segments（reserved=cursor）"
        );
        assert_eq!(tasks[0].downloaded, 1_400, "downloaded = Σ(cursor-start)");
        assert!(tasks[0].dynamic, "恢复态标记动态口径");
        let mut t = tasks.into_iter().next().unwrap();
        t.block_size = 1_000;
        let pieces = t.pieces();
        assert_eq!(
            pieces,
            vec![
                crate::model::PieceState::Done,
                crate::model::PieceState::Partial
            ],
            "固定分块四态（D103）：完成块 🟩、零头块 🟨（暂停态无在写）"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn restore_bt_filters_piece_offset_exactly_at_total() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-rh-btb");
        let sd = dir.to_string_lossy().into_owned();
        let mut t = crate::model::sample_task();
        t.id = 14;
        t.protocol = crate::model::Protocol::Bt;
        t.name = "b.bin".to_string();
        t.url = "/tmp/b.bin.torrent".to_string();
        t.save_dir = sd.clone();
        t.state = TaskState::Queued;
        t.total = 200;
        t.bt = Some(crate::model::BtTaskData {
            source: "/tmp/b.bin.torrent".to_string(),
            trackers: vec!["udp://t/ann".to_string()],
            piece_length: 100,
            files: vec![crate::model::BtFile {
                path: "b.bin".to_string(),
                size: 200,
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
        let reg_path = write_registry(&dir, &[t]);
        let _ = crate::model::BtSidecar::build([0, 1, 2])
            .save(&crate::model::namegen::sidecar_path_of(&sd, "b.bin"));
        let tasks = App::restore(reg_path.to_str().unwrap());
        assert_eq!(
            tasks[0].done_blocks,
            vec![0, 1],
            "piece 2 起始偏移恰等于 total（200）→ 越界陈旧片被过滤"
        );
        assert_eq!(tasks[0].downloaded, 200);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
