pub use libtorrent::model::{
    covered_pieces_of, delete_deselected_files, BtFile, BtSidecar, PeerTransport, PeerTransports,
    TrackerUrl,
};
#[cfg(test)]
pub use libtorrent::model::{udp_host_port, BtPartialBlock};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct BtTaskData {
    pub source: String,
    pub trackers: Vec<String>,
    pub piece_length: u32,
    pub files: Vec<BtFile>,
    #[serde(default)]
    pub upload_paused: bool,
    #[serde(default)]
    pub sequential: bool,
    #[serde(default)]
    pub magnet: Option<String>,
    #[serde(default)]
    pub btih_hex: Option<String>,
    #[serde(default)]
    pub info_bytes_b64: Option<String>,
    #[serde(default)]
    pub private: bool,
    #[serde(default)]
    pub seed_peers: Vec<String>,
}

impl BtTaskData {
    #[must_use]
    pub fn covered_pieces(&self) -> Vec<u32> {
        covered_pieces_of(&self.files, self.piece_length)
    }

    #[must_use]
    fn span_sum_over_selected_files(
        files: &[BtFile],
        offsets: &[u64],
        start: u64,
        end: u64,
    ) -> u64 {
        let mut sum = 0u64;
        for (i, f) in files.iter().enumerate() {
            if !f.selected || f.size == 0 {
                continue;
            }
            let f_start = offsets[i];
            let f_end = f_start + f.size;
            let lo = start.max(f_start);
            let hi = end.min(f_end);
            if lo < hi {
                sum += hi - lo;
            }
        }
        sum
    }

    pub fn selected_bytes_of_pieces(&self, pieces: &[u32]) -> u64 {
        let pl = u64::from(self.piece_length).max(1);
        let mut offsets = Vec::with_capacity(self.files.len());
        let mut acc = 0u64;
        for f in &self.files {
            offsets.push(acc);
            acc += f.size;
        }
        let total = acc;
        let mut sum = 0u64;
        for &p in pieces {
            let start = u64::from(p) * pl;
            if start >= total {
                continue;
            }
            let end = (start + pl).min(total);
            sum += Self::span_sum_over_selected_files(&self.files, &offsets, start, end);
        }
        sum
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(files: Vec<BtFile>, piece_length: u32) -> BtTaskData {
        BtTaskData {
            source: "/tmp/tor.torrent".into(),
            trackers: vec!["udp://t/ann".into()],
            piece_length,
            files,
            upload_paused: false,
            sequential: false,
            magnet: None,
            btih_hex: None,
            info_bytes_b64: None,
            private: false,
            seed_peers: Vec::new(),
        }
    }

    #[test]
    fn selected_bytes_counts_only_selected_overlap() {
        let d = data(
            vec![
                BtFile {
                    path: "a".into(),
                    size: 100,
                    selected: true,
                },
                BtFile {
                    path: "b".into(),
                    size: 100,
                    selected: false,
                },
                BtFile {
                    path: "c".into(),
                    size: 100,
                    selected: true,
                },
            ],
            100,
        );
        assert_eq!(d.selected_bytes_of_pieces(&[0]), 100);
        assert_eq!(
            d.selected_bytes_of_pieces(&[1]),
            0,
            "未选文件所在 piece 计 0"
        );
        assert_eq!(d.selected_bytes_of_pieces(&[2]), 100);
        assert_eq!(d.selected_bytes_of_pieces(&[0, 1, 2]), 200);
        assert_eq!(d.selected_bytes_of_pieces(&[9]), 0, "越界 piece 不计");
    }

    #[test]
    fn selected_bytes_partial_piece_overlap() {
        let d = data(
            vec![BtFile {
                path: "a".into(),
                size: 250,
                selected: true,
            }],
            100,
        );
        assert_eq!(d.selected_bytes_of_pieces(&[2]), 50, "末块吸收余数");
        assert_eq!(d.selected_bytes_of_pieces(&[0, 1, 2]), 250);
    }

    #[test]
    fn covered_pieces_follow_selection_with_straddle() {
        let d = data(
            vec![
                BtFile {
                    path: "a".into(),
                    size: 150,
                    selected: true,
                },
                BtFile {
                    path: "b".into(),
                    size: 200,
                    selected: false,
                },
                BtFile {
                    path: "c".into(),
                    size: 50,
                    selected: true,
                },
            ],
            100,
        );
        assert_eq!(
            d.covered_pieces(),
            vec![0, 1, 3],
            "覆盖集 = 选中文件的 piece（跨界 piece 1 因 a 尾部入选；b 独占的 piece 2 排除）"
        );
        let all = data(
            vec![
                BtFile {
                    path: "a".into(),
                    size: 150,
                    selected: true,
                },
                BtFile {
                    path: "b".into(),
                    size: 200,
                    selected: true,
                },
                BtFile {
                    path: "c".into(),
                    size: 50,
                    selected: true,
                },
            ],
            100,
        );
        assert_eq!(all.covered_pieces(), vec![0, 1, 2, 3], "全选 = 全片 piece");
        let none = data(
            vec![BtFile {
                path: "a".into(),
                size: 150,
                selected: false,
            }],
            100,
        );
        assert!(
            none.covered_pieces().is_empty(),
            "全不选覆盖集为空（显示 0/0 而非伪造全片）"
        );
    }

    #[test]
    fn zero_size_selected_files_do_not_panic_and_do_not_cover() {
        let d = data(
            vec![
                bf("empty0", 0, true),
                bf("a", 100, true),
                bf("empty1", 0, true),
                bf("b", 50, true),
            ],
            100,
        );
        assert_eq!(
            d.covered_pieces(),
            vec![0, 1],
            "零尺寸选中文件不得进入 piece 界计算（size-1 在 acc=0 处 u64 下溢）也不产生覆盖"
        );
    }

    #[test]
    fn bt_task_data_has_no_progress_field() {
        let d = data(
            vec![BtFile {
                path: "a".into(),
                size: 1,
                selected: true,
            }],
            16,
        );
        let raw = serde_json::to_string(&d).unwrap();
        assert!(
            !raw.contains("done_pieces"),
            "任务定义数据不得携带进度字段（进度唯一归属 .ezr）: {raw}"
        );
    }

    fn bf(path: &str, size: u64, selected: bool) -> BtFile {
        BtFile {
            path: path.into(),
            size,
            selected,
        }
    }

    #[test]
    fn delete_deselected_only_touches_previously_selected() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-bt-delwas");
        std::fs::create_dir_all(dir.join("tor")).unwrap();
        std::fs::write(dir.join("tor/x.bin"), b"x").unwrap();
        let old = vec![bf("tor/x.bin", 1, false)];
        let new = vec![bf("tor/x.bin", 1, false)];
        let n = super::delete_deselected_files(dir.to_str().unwrap(), &old, &new);
        assert_eq!(n, 0, "此前未选中的文件无落盘数据，不算取消选中");
        assert!(dir.join("tor/x.bin").exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn upload_paused_field_serde_default_roundtrip() {
        let legacy = serde_json::from_str::<BtTaskData>(
            r#"{"source":"s","trackers":[],"piece_length":16,"files":[]}"#,
        )
        .expect("旧档无 upload_paused 键按 false 加载");
        assert!(!legacy.upload_paused);
        let d = BtTaskData {
            upload_paused: true,
            ..BtTaskData::default()
        };
        let raw = serde_json::to_string(&d).unwrap();
        let back: BtTaskData = serde_json::from_str(&raw).unwrap();
        assert!(back.upload_paused, "标志随序列化往返保留");
    }

    #[test]
    fn delete_deselected_removes_previously_selected_file() {
        let root = crate::model::testenv::uniq_tmp_dir("ezr-hard-del-sel");
        let victim = root.join("victim.bin");
        std::fs::write(&victim, b"x").unwrap();
        let old = vec![BtFile {
            path: "victim.bin".to_string(),
            size: 1,
            selected: true,
        }];
        let new = vec![BtFile {
            path: "victim.bin".to_string(),
            size: 1,
            selected: false,
        }];
        let deleted = delete_deselected_files(root.to_str().unwrap(), &old, &new);
        assert_eq!(deleted, 1);
        assert!(!victim.exists());
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn delete_deselected_spares_file_that_was_never_selected() {
        let root = crate::model::testenv::uniq_tmp_dir("ezr-hard-del-keep");
        let survivor = root.join("survivor.bin");
        let spare = root.join("spare.bin");
        std::fs::write(&survivor, b"a").unwrap();
        std::fs::write(&spare, b"b").unwrap();
        let old = vec![
            BtFile {
                path: "survivor.bin".to_string(),
                size: 1,
                selected: true,
            },
            BtFile {
                path: "spare.bin".to_string(),
                size: 1,
                selected: false,
            },
        ];
        let new = vec![
            BtFile {
                path: "survivor.bin".to_string(),
                size: 1,
                selected: true,
            },
            BtFile {
                path: "spare.bin".to_string(),
                size: 1,
                selected: false,
            },
        ];
        let deleted = delete_deselected_files(root.to_str().unwrap(), &old, &new);
        assert_eq!(deleted, 0);
        assert!(survivor.exists());
        assert!(spare.exists());
        std::fs::remove_dir_all(&root).ok();
    }
}
