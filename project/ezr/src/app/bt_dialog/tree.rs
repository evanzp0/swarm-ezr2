use crate::app::Dialog;
use crate::model::{BtFile, Task};

impl Dialog {
    /// （仅 ModifyBt）文件树「下载进度」列数据（FR-02-03 v1.17/D109）：列值按**真实 done piece 分布**分摊——每文件取
    /// done_blocks 各 piece 与该文件全局字节范围的几何交集（与分块窗口 🟩
    /// 分布、引擎 recompute_downloaded 同源），替代旧的 downloaded 按文件序
    /// 顺序灌满（与 BT 乱序并行下载事实不符）。未选文件恒 0
    /// （FR-02-19 未选不落盘）；Σ 文件值 = 任务 downloaded；目录行聚合由渲染
    /// 层按路径前缀派生；任务不存在/无快照 → 空表（无列值）
    pub(crate) fn bt_progress_map(&self, tasks: &[Task]) -> Vec<(String, u64)> {
        let Some(id) = self.task_id else {
            return Vec::new();
        };
        let Some(t) = tasks.iter().find(|t| t.id == id) else {
            return Vec::new();
        };
        let Some(bt) = t.bt.as_ref() else {
            return Vec::new();
        };
        let exact =
            t.bt_file_bytes.len() == self.bt_prog_files.len() && !self.bt_prog_files.is_empty();
        if exact {
            return self
                .bt_prog_files
                .iter()
                .zip(t.bt_file_bytes.iter())
                .map(|(f, v)| (f.path.clone(), if f.selected { *v } else { 0 }))
                .collect();
        }
        let pl = u64::from(bt.piece_length).max(1);
        let mut done = t.done_blocks.clone();
        done.sort_unstable();
        done.dedup();
        let mut off = 0u64;
        self.bt_prog_files
            .iter()
            .map(|f| {
                let start = off;
                off += f.size;
                let end = off;
                let d = if f.selected && f.size > 0 {
                    let p0 = (start / pl) as u32;
                    let p1 = ((end - 1) / pl) as u32;
                    let lo = done.partition_point(|&p| p < p0);
                    let hi = done.partition_point(|&p| p <= p1);
                    done[lo..hi]
                        .iter()
                        .map(|&p| {
                            let ps = u64::from(p) * pl;
                            (ps + pl).min(end).saturating_sub(ps.max(start))
                        })
                        .sum()
                } else {
                    0
                };
                (f.path.clone(), d)
            })
            .collect()
    }

    /// 目录行聚合分母（仅 ModifyBt）：子树**选中**文件 size 合计（D109⑤ +
    /// qBittorrent content panel
    /// recalculateProgress 口径：Ignored（未选）子项 continue 剔除，不进分子
    /// 也不进分母（旧口径未选 size 计入分母 → 选中全满仍被稀释到 41.7%，
    /// 永远到不了 100%）。基准 = bt_prog_files 打开时快照勾选态（磁盘态）；
    /// 路径按目录前缀（`path/`）匹配；子树无选中文件 → 0（渲染层空分母臂 →
    /// 100%，qBt tSize==0 → progress 1.0）
    pub(crate) fn bt_dir_selected_size(&self, path: &str) -> u64 {
        let prefix = format!("{path}/");
        self.bt_prog_files
            .iter()
            .filter(|f| f.selected && f.path.starts_with(&prefix))
            .map(|f| f.size)
            .sum()
    }
}

#[must_use]
pub(super) fn bt_disk_selected_bytes(
    bt_file_bytes: &[u64],
    save_dir: &str,
    files: &[BtFile],
) -> u64 {
    let mut sum = 0u64;
    for (i, f) in files.iter().enumerate() {
        if !f.selected || f.size == 0 {
            continue;
        }
        let abs = format!("{save_dir}/{}", f.path);
        if std::path::Path::new(&abs).exists() {
            sum += bt_file_bytes[i].min(f.size);
        }
    }
    sum
}

#[must_use]
pub(super) fn files_in_metainfo_order(
    meta_files: &[libtorrent::metainfo::TorrentFile],
    tree_files: &[BtFile],
) -> Vec<BtFile> {
    let sel: std::collections::HashMap<&str, bool> = tree_files
        .iter()
        .map(|f| (f.path.as_str(), f.selected))
        .collect();
    meta_files
        .iter()
        .map(|f| BtFile {
            path: f.path.clone(),
            size: f.length,
            selected: if f.is_pad_file() {
                false
            } else {
                sel.get(f.path.as_str()).copied().unwrap_or(true)
            },
        })
        .collect()
}

pub(super) fn new_total_of(files: &[BtFile]) -> u64 {
    files
        .iter()
        .filter(|f| f.selected)
        .map(|f| f.size)
        .sum::<u64>()
        .max(1)
}
