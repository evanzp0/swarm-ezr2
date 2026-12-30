use super::chunk::{chunk_total, http_chunk_done, http_chunk_state};
use super::config::ProxyChoice;
use super::namegen::{sidecar_path_of, DOWNLOADING_EXT};
use super::timefmt::fmt_created;
use super::{namegen, Checksum, FailKind, Protocol, TaskState};

#[derive(Clone, Debug, PartialEq)]
pub struct Connection {
    pub id: usize,
    pub start: u64,
    pub end: u64,
    pub done: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConnPhase {
    Connecting,
    Connected,
    Closed,
}

pub use super::chunk::PieceState;

impl ConnPhase {
    #[must_use]
    pub fn is_active(self) -> bool {
        matches!(self, ConnPhase::Connecting | ConnPhase::Connected)
    }
}

impl Connection {
    #[must_use]
    pub fn cap(&self) -> u64 {
        self.end.saturating_sub(self.start)
    }

    #[must_use]
    pub fn conn_phase(&self, cum_down: u64) -> ConnPhase {
        if self.cap() == 0 {
            if self.done > 0 {
                ConnPhase::Connected
            } else {
                ConnPhase::Closed
            }
        } else if cum_down > 0 {
            ConnPhase::Connected
        } else {
            ConnPhase::Connecting
        }
    }
}

#[must_use]
pub(crate) fn conn_transferring(cap: u64, done: u64) -> bool {
    if cap == 0 {
        done > 0
    } else {
        done < cap
    }
}

#[derive(Clone, Debug)]
pub struct Task {
    pub id: u32,
    pub name: String,
    pub protocol: Protocol,
    pub url: String,
    pub name_locked: bool,
    pub save_dir: String,
    pub total: u64,
    pub downloaded: u64,
    pub speed: f64,
    pub state: TaskState,
    pub resumable: bool,
    pub dynamic: bool,
    pub probed: bool,
    pub connections: Vec<Connection>,
    pub done_blocks: Vec<u32>,
    pub partial_blocks: Vec<u32>,
    pub active_blocks: Vec<u32>,
    pub bt_file_bytes: Vec<u64>,
    /// HTTP 动态段视图（D99⑤/v1.6）：planner 段 (start, cursor, reserved) 真值快照，
    /// Progress 事件喂入；恢复场景由 sidecar 平铺段重建（reserved=cursor）。
    pub segments: Vec<(u64, u64, u64)>,
    /// pieces 分块显示单位字节（B 类快照烘焙值，D104：任务启动时自
    /// cfg.http.min_split_kib 烘焙；0 = 未烘焙，网格空）。
    pub block_size: u64,
    pub concurrency: usize,
    pub proxy: ProxyChoice,
    pub cookies: String,
    pub retries: u32,
    pub max_retries: u32,
    pub made_progress: bool,
    pub retry_in: Option<f64>,
    pub fail_kind: Option<FailKind>,
    pub error: Option<String>,
    pub invalidation_streak: u32,
    pub checksum: Option<Checksum>,
    pub verify_ok: Option<bool>,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub has_slot: bool,
    pub upload_speed: f64,
    pub uploaded: u64,
    pub seeders: usize,
    pub peers: usize,
    pub tracker_seeds: Option<usize>,
    pub tracker_peers: Option<usize>,
    pub seed_left: f64,
    pub seed_elapsed: f64,
    /// 种子健康度（FR-02-37：qBt Availability 同源，3 位小数显示）；
    /// 随 BtConns 事件同帧刷新，非活跃/未知时保持 0（UI 按状态臂渲染 dash）。
    pub availability: f64,
    pub max_download_speed: u64,
    pub max_upload_speed: u64,
    pub resume_orphan: bool,
    pub created: String,
    pub added_at: u64,
    pub bt: Option<super::bt::BtTaskData>,
}

fn mark_cells(
    v: &mut [PieceState],
    idxs: &[u32],
    covered: &[u32],
    allowed: impl Fn(PieceState) -> bool,
    val: PieceState,
) {
    for &i in idxs {
        if let Ok(k) = covered.binary_search(&i) {
            if allowed(v[k]) {
                v[k] = val;
            }
        }
    }
}

fn bt_pieces(
    covered: &[u32],
    done: &[u32],
    active: &[u32],
    partial: &[u32],
    downloading: bool,
) -> Vec<PieceState> {
    let mut v = vec![PieceState::Empty; covered.len()];
    mark_cells(&mut v, done, covered, |_| true, PieceState::Done);
    if downloading {
        mark_cells(
            &mut v,
            active,
            covered,
            |s| s != PieceState::Done,
            PieceState::Active,
        );
    }
    mark_cells(
        &mut v,
        partial,
        covered,
        |s| s == PieceState::Empty,
        PieceState::Partial,
    );
    v
}

impl Task {
    #[must_use]
    pub fn new_queued(
        id: u32,
        name: String,
        protocol: Protocol,
        url: String,
        save_dir: String,
        concurrency: usize,
        max_retries: u32,
        checksum: Option<Checksum>,
        proxy: ProxyChoice,
        added_at: u64,
    ) -> Task {
        Task {
            id,
            name,
            protocol,
            url,
            name_locked: false,
            save_dir,
            total: 0,
            downloaded: 0,
            speed: 0.0,
            state: TaskState::Queued,
            resumable: true,
            dynamic: false,
            probed: false,
            connections: vec![],
            done_blocks: Vec::new(),
            partial_blocks: Vec::new(),
            active_blocks: Vec::new(),
            bt_file_bytes: Vec::new(),
            segments: Vec::new(),
            block_size: 0,
            concurrency,
            proxy,
            cookies: String::new(),
            retries: 0,
            max_retries,
            made_progress: false,
            retry_in: None,
            fail_kind: None,
            error: None,
            invalidation_streak: 0,
            checksum,
            verify_ok: None,
            etag: None,
            last_modified: None,
            has_slot: false,
            upload_speed: 0.0,
            uploaded: 0,
            seeders: 0,
            peers: 0,
            tracker_seeds: None,
            tracker_peers: None,
            seed_left: 0.0,
            seed_elapsed: 0.0,
            availability: 0.0,
            max_download_speed: 0,
            max_upload_speed: 0,
            resume_orphan: false,
            created: fmt_created(added_at),
            added_at,
            bt: None,
        }
    }

    #[must_use]
    pub fn progress(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            (self.downloaded as f64 / self.total as f64).clamp(0.0, 1.0)
        }
    }

    #[must_use]
    pub fn size_known(&self) -> bool {
        if self.protocol.is_bt() {
            return true;
        }
        if !matches!(self.protocol, Protocol::Http | Protocol::Https) {
            return true;
        }
        if self.resumable {
            return true;
        }
        matches!(
            self.state,
            TaskState::Verifying | TaskState::PostProcessing | TaskState::Completed
        )
    }

    #[must_use]
    pub fn eta_secs(&self) -> Option<u64> {
        if !self.size_known() {
            return None;
        }
        if self.speed <= 0.0 || self.state != TaskState::Downloading {
            return None;
        }
        let remain = self.total.saturating_sub(self.downloaded) as f64;
        Some((remain / self.speed) as u64)
    }

    #[must_use]
    pub fn share_ratio_value(&self) -> f64 {
        let up = self.uploaded as f64;
        let total = self.total as f64;
        let dl = if total > 0.0 && (self.downloaded as f64) < total * 0.01 {
            total
        } else {
            self.downloaded as f64
        };
        if dl == 0.0 {
            if up == 0.0 {
                0.0
            } else {
                f64::INFINITY
            }
        } else {
            up / dl
        }
    }

    #[cfg(test)]
    #[must_use]
    pub fn thread_count(&self) -> usize {
        if self.state == TaskState::Downloading {
            self.connections
                .iter()
                .filter(|c| c.cap() > 0 && c.done < c.cap())
                .count()
        } else {
            self.connections.iter().filter(|c| c.cap() > 0).count()
        }
    }

    #[must_use]
    pub fn chunk_info(&self) -> (u32, u64, u64) {
        if let Some(bt) = &self.bt {
            let pl = u64::from(bt.piece_length).max(1);
            let covered = bt.covered_pieces();
            let x = self
                .done_blocks
                .iter()
                .filter(|p| covered.binary_search(p).is_ok())
                .count() as u32;
            return (x, covered.len() as u64, pl);
        }
        let cb = self.block_size;
        let y = u64::from(chunk_total(self.total, cb));
        let x = http_chunk_done(&self.segments, self.total, cb)
            .min(y)
            .min(u32::MAX as u64) as u32;
        (x, y, cb)
    }

    #[must_use]
    pub fn supports_pieces(&self) -> bool {
        if self.protocol.is_bt() {
            return true;
        }
        self.resumable
    }

    #[must_use]
    pub fn pieces(&self) -> Vec<PieceState> {
        if let Some(bt) = &self.bt {
            return bt_pieces(
                &bt.covered_pieces(),
                &self.done_blocks,
                &self.active_blocks,
                &self.partial_blocks,
                self.state == TaskState::Downloading,
            );
        }
        let cb = self.block_size;
        let n = chunk_total(self.total, cb);
        let dl = self.state == TaskState::Downloading;
        (0..n)
            .map(|k| http_chunk_state(&self.segments, self.total, dl, u64::from(k), cb))
            .collect()
    }

    #[must_use]
    pub fn target_path(&self) -> String {
        namegen::join_path(&self.save_dir, &self.name)
    }

    #[must_use]
    pub fn downloading_path(&self) -> String {
        format!("{}{DOWNLOADING_EXT}", self.target_path())
    }

    #[must_use]
    pub fn sidecar_path(&self) -> String {
        sidecar_path_of(&self.save_dir, &self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn piece_state_covers_four_states() {
        let states = [
            PieceState::Empty,
            PieceState::Done,
            PieceState::Partial,
            PieceState::Active,
        ];
        for (i, a) in states.iter().enumerate() {
            for (j, b) in states.iter().enumerate() {
                assert_eq!(a == b, i == j, "四态互异：{a:?} vs {b:?}");
            }
        }
    }

    #[test]
    fn supports_pieces_bt_always_http_needs_resume() {
        let mut t = crate::model::sample_task();
        t.protocol = Protocol::Bt;
        t.resumable = false;
        assert!(t.supports_pieces(), "BT 恒支持（resumable 与门槛无关）");
        t.protocol = Protocol::Http;
        assert!(!t.supports_pieces(), "HTTP 不可续传 → 不支持分块");
        t.resumable = true;
        assert!(t.supports_pieces(), "HTTP 可续传 → 支持");
        t.protocol = Protocol::Https;
        assert!(t.supports_pieces(), "HTTPS 可续传 → 支持");
    }

    #[test]
    fn pieces_empty_file_returns_empty_vec() {
        let mut t = crate::model::sample_task();
        t.total = 0;
        t.probed = true;
        t.state = TaskState::Downloading;
        assert!(t.pieces().is_empty(), "total=0 无分块");
    }

    #[test]
    fn pieces_fixed_blocks_render_four_states() {
        let mut t = crate::model::sample_task();
        let cb = 1_048_576;
        t.block_size = cb;
        t.total = 6 * cb;
        t.probed = true;
        t.dynamic = true;
        t.state = TaskState::Downloading;
        t.segments = vec![
            (0, cb, cb),
            (cb, cb + cb / 2, 2 * cb),
            (3 * cb, 3 * cb + 4096, 4 * cb),
            (4 * cb, 4 * cb, 4 * cb),
        ];
        let v = t.pieces();
        assert_eq!(v.len(), 6, "网格 = 分块数 ⌈total/分块⌉（D103/D104）");
        assert_eq!(v[0], PieceState::Done, "整块落盘 🟩");
        assert_eq!(
            v[1],
            PieceState::Active,
            "块内在传 🟦（含落盘前缀同呈 🟦，🟦 优先于 🟨）"
        );
        assert_eq!(
            v[2],
            PieceState::Empty,
            "认领窗口止于前沿块尾：块2 无字节无在传 ⬜（整段在传判废，D106）"
        );
        assert_eq!(v[3], PieceState::Active, "零头落盘块 🟦（写前沿所在块）");
        assert_eq!(
            v[4],
            PieceState::Empty,
            "未领段无在传 ⬜（认领未发生不亮 🟦，D106）"
        );
        assert_eq!(v[5], PieceState::Empty, "无段覆盖块 ⬜（末块）");
        let (x, y, plen) = t.chunk_info();
        assert_eq!(
            (x, y, plen),
            (1, 6, cb),
            "chunk_info = (整块完成数, 总块数, 块字节)（D104/D107）"
        );
        t.state = TaskState::Paused;
        let v = t.pieces();
        assert_eq!(v[0], PieceState::Done, "暂停不回退 🟩");
        assert_eq!(v[1], PieceState::Partial, "暂停后在传块按落盘前缀 🟨");
        assert_eq!(v[2], PieceState::Empty, "暂停后无落盘字节块 ⬜（在传不计）");
        assert_eq!(v[3], PieceState::Partial, "暂停后零头落盘块 🟨");
        assert_eq!(v[4], PieceState::Empty, "暂停后未领未落盘块 ⬜");
        assert_eq!(v[5], PieceState::Empty, "无覆盖块 ⬜");
    }

    #[test]
    fn pieces_active_wins_over_committed_head_in_same_block() {
        let mut t = crate::model::sample_task();
        let cb = 1_000_000;
        t.block_size = cb;
        t.total = 3 * cb;
        t.probed = true;
        t.dynamic = true;
        t.state = TaskState::Downloading;
        t.segments = vec![(0, 3 * cb / 4, cb)];
        let v = t.pieces();
        assert_eq!(v.len(), 3);
        assert_eq!(
            v[0],
            PieceState::Active,
            "块内既有已落盘前缀又在传 → 只显示 🟦（D103 优先）"
        );
        assert_eq!(v[1], PieceState::Empty, "前沿块之外不亮 🟦（D106）");
        t.state = TaskState::Paused;
        let v = t.pieces();
        assert_eq!(v[0], PieceState::Partial, "暂停后按落盘前缀转 🟨");
        assert_eq!(v[1], PieceState::Empty, "无落盘转 ⬜");
        t.segments = vec![(0, 0, 0)];
        assert_eq!(t.pieces()[0], PieceState::Empty, "无零头转 ⬜");
    }

    #[test]
    fn pieces_paused_segments_show_committed_only() {
        let mut t = crate::model::sample_task();
        let cb = 1_000_000;
        t.block_size = cb;
        t.total = 2 * cb;
        t.probed = true;
        t.dynamic = true;
        t.segments = vec![(0, cb, cb), (cb, cb, 2 * cb)];
        t.state = TaskState::Paused;
        let v = t.pieces();
        assert_eq!(v, vec![PieceState::Done, PieceState::Empty]);
        assert!(!v.contains(&PieceState::Active), "暂停态网格无 🟦");
        t.state = TaskState::Downloading;
        assert_eq!(
            t.pieces(),
            vec![PieceState::Done, PieceState::Active],
            "下载中认领段亮 🟦（写前沿所在块）"
        );
    }

    #[test]
    fn pieces_committed_prefix_without_claims_shows_yellow() {
        let mut t = crate::model::sample_task();
        let cb = 1_000_000;
        t.block_size = cb;
        t.total = 2_500_000;
        t.probed = true;
        t.dynamic = true;
        t.segments = vec![(0, 1_500_000, 1_500_000)];
        t.state = TaskState::Downloading;
        let v = t.pieces();
        assert_eq!(v.len(), 3, "⌈2.5M/1M⌉ = 3 块");
        assert_eq!(v[0], PieceState::Done, "整块收口 🟩");
        assert_eq!(
            v[1],
            PieceState::Partial,
            "块内零头落盘无在写认领 → 🟨（被抢占段）"
        );
        assert_eq!(v[2], PieceState::Empty, "无落盘 ⬜");
        assert_eq!(
            t.chunk_info(),
            (1, 3, cb),
            "x = 1（零头块不计，与网格 🟩 同源，D107）"
        );
    }

    #[test]
    fn pieces_completed_snapshot_all_done_and_x_equals_y() {
        let mut t = crate::model::sample_task();
        let cb = 1_000_000;
        t.block_size = cb;
        t.total = 2_500_000;
        t.probed = true;
        t.dynamic = true;
        t.segments = vec![(0, 2_500_000, 2_500_000)];
        t.state = TaskState::Completed;
        let v = t.pieces();
        assert_eq!(v.len(), 3, "⌈2.5M/1M⌉ = 3 块（末块零头收口）");
        assert!(v.iter().all(|s| *s == PieceState::Done), "完成态全 🟩");
        assert_eq!(
            t.chunk_info(),
            (3, 3, cb),
            "完成态 x = y = ⌈size/分块⌉（D107 末块零头收口）"
        );
    }

    #[test]
    fn pieces_active_count_equals_claiming_segments_and_capped_by_conns() {
        let mut t = crate::model::sample_task();
        let cb = 1_000_000;
        t.block_size = cb;
        t.total = 8 * cb;
        t.probed = true;
        t.dynamic = true;
        t.state = TaskState::Downloading;
        t.concurrency = 4;
        t.segments = vec![
            (0, 0, 0),
            (cb, cb + 100, 2 * cb),
            (2 * cb, 2 * cb, 2 * cb),
            (3 * cb, 3 * cb + 5, 4 * cb),
            (4 * cb, 4 * cb + 7, 5 * cb),
            (5 * cb, 5 * cb + 3, 6 * cb),
            (6 * cb, 6 * cb, 6 * cb),
            (7 * cb, 7 * cb, 7 * cb),
        ];
        let v = t.pieces();
        let active = v.iter().filter(|s| **s == PieceState::Active).count();
        assert_eq!(
            active, 4,
            "🟦 块数 = 持有在传认领的段数（各亮写前沿所在块，D106）"
        );
        assert!(active <= t.concurrency, "🟦 ≤ 并发（D106）");
        assert_eq!(v[0], PieceState::Empty, "未领段不亮 🟦");
        assert_eq!(v[2], PieceState::Empty, "已收口段不亮 🟦");
        assert_eq!(v[6], PieceState::Empty, "已收口段不亮 🟦");
        assert_eq!(v[7], PieceState::Empty, "已收口段不亮 🟦");
    }

    #[test]
    fn pieces_claim_span_straddle_lights_frontier_block_only() {
        let mut t = crate::model::sample_task();
        let cb = 1_000_000;
        t.block_size = cb;
        t.total = 4 * cb;
        t.probed = true;
        t.dynamic = true;
        t.state = TaskState::Downloading;
        t.segments = vec![(0, cb - 1_000, cb + 200_000)];
        let v = t.pieces();
        assert_eq!(v[0], PieceState::Active, "写前沿所在块 🟦");
        assert_eq!(
            v[1],
            PieceState::Empty,
            "认领跨块尾的在飞字节不点亮下一块（每连接至多前沿 1 块，D106）"
        );
    }

    #[test]
    fn pieces_empty_segments_returns_empty_vec() {
        let mut t = crate::model::sample_task();
        t.total = 0;
        t.probed = true;
        t.state = TaskState::Downloading;
        assert!(t.pieces().is_empty(), "无段视图 → 空网格");
    }

    #[test]
    fn chunk_info_http_counts_fixed_blocks() {
        let mut t = crate::model::sample_task();
        let cb = 1_000_000;
        t.block_size = cb;
        t.total = 2 * cb;
        t.dynamic = true;
        t.segments = vec![(0, cb, cb), (cb, cb, 2 * cb)];
        let (x, y, plen) = t.chunk_info();
        assert_eq!(
            (x, y, plen),
            (1, 2, cb),
            "x = 整块完成数 y = ⌈total/块⌉ plen = 块字节（D104）"
        );
    }

    #[test]
    fn chunk_info_completion_closes_last_block_remainder() {
        let mut t = crate::model::sample_task();
        let cb = 1_000_000;
        t.block_size = cb;
        t.total = 3 * cb + 500_000;
        t.probed = true;
        t.dynamic = true;
        t.segments = vec![(0, t.total, t.total)];
        t.state = TaskState::Downloading;
        assert_eq!(
            t.chunk_info(),
            (4, 4, cb),
            "完成态 x = y = ⌈3.5M/1M⌉ = 4（Σ⌊…⌋ 逐段下取整漏计判废，D107）"
        );
    }

    #[test]
    fn chunk_info_resume_cross_segment_zero_head_counts_full_block() {
        let mut t = crate::model::sample_task();
        let cb = 1_000_000;
        t.block_size = cb;
        t.total = 4 * cb;
        t.probed = true;
        t.dynamic = true;
        t.state = TaskState::Downloading;
        t.segments = vec![
            (0, cb + 600_000, cb + 600_000),
            (cb + 600_000, 2 * cb, 2 * cb),
            (2 * cb, 2 * cb, 3 * cb),
        ];
        let v = t.pieces();
        assert_eq!(v[0], PieceState::Done, "块0 整块落盘 🟩");
        assert_eq!(
            v[1],
            PieceState::Done,
            "块1 = seg0 尾零头 + seg1 段内已提交并集覆盖 → 🟩"
        );
        assert_eq!(v[2], PieceState::Active, "seg2 认领在写 → 前沿块 🟦");
        assert_eq!(v[3], PieceState::Empty, "块3 无落盘无在传 ⬜");
        assert_eq!(
            t.chunk_info(),
            (2, 4, cb),
            "x = 2（续传跨段零头满块计入，与网格 🟩 同源，D107）"
        );
    }

    #[test]
    fn chunk_info_x_matches_grid_done_multimorph() {
        let cb = 1_000_000;
        let total = 5 * cb;
        let sets: Vec<Vec<(u64, u64, u64)>> = vec![
            vec![(0, total, total)],
            vec![(0, 2 * cb, 2 * cb), (2 * cb, 2 * cb, 5 * cb)],
            vec![
                (0, cb + 400_000, cb + 400_000),
                (cb + 400_000, 2 * cb, 2 * cb),
                (2 * cb, 2 * cb, 2 * cb),
            ],
            vec![],
        ];
        for segs in sets {
            let mut t = crate::model::sample_task();
            t.block_size = cb;
            t.total = total;
            t.probed = true;
            t.dynamic = true;
            t.state = TaskState::Downloading;
            t.segments = segs;
            let v = t.pieces();
            let x = t.chunk_info().0 as usize;
            assert_eq!(
                x,
                v.iter().filter(|s| **s == PieceState::Done).count(),
                "x 与网格 🟩 计数同源（D107）：{:?}",
                t.segments
            );
        }
    }

    fn bt_pieces_task(state: TaskState) -> Task {
        use super::super::bt::{BtFile, BtTaskData};
        let mut t = crate::model::sample_task();
        t.protocol = Protocol::Bt;
        t.state = state;
        t.probed = true;
        t.total = 1_000;
        t.bt = Some(BtTaskData {
            source: "/tmp/a.torrent".to_string(),
            trackers: vec![],
            piece_length: 100,
            files: vec![BtFile {
                path: "a.bin".to_string(),
                size: 1_000,
                selected: true,
            }],
            upload_paused: false,
            sequential: false,
            magnet: None,
            btih_hex: None,
            info_bytes_b64: None,
            seed_peers: Vec::new(),
            private: false,
        });
        t
    }

    #[test]
    fn bt_pieces_real_sets_scattered_not_contiguous() {
        let mut t = bt_pieces_task(TaskState::Downloading);
        t.done_blocks = vec![0, 5, 9];
        t.active_blocks = vec![2, 7];
        t.partial_blocks = vec![4];
        let v = t.pieces();
        let expect = [
            PieceState::Done,
            PieceState::Empty,
            PieceState::Active,
            PieceState::Empty,
            PieceState::Partial,
            PieceState::Done,
            PieceState::Empty,
            PieceState::Active,
            PieceState::Empty,
            PieceState::Done,
        ];
        assert_eq!(
            v, expect,
            "BT 分块 = 引擎真实 done/active/partial 三集合，离散分布不连片"
        );
        t.connections = vec![Connection {
            id: 1,
            start: 300,
            end: 1_000,
            done: 0,
        }];
        assert_eq!(
            t.pieces(),
            expect,
            "HTTP lease 不得参与 BT 上色（在途块不得连成一片）"
        );
    }

    #[test]
    fn bt_pieces_active_only_while_downloading() {
        let mut t = bt_pieces_task(TaskState::Paused);
        t.done_blocks = vec![0];
        t.active_blocks = vec![2];
        t.partial_blocks = vec![4];
        let v = t.pieces();
        assert_eq!(
            v,
            vec![
                PieceState::Done,
                PieceState::Empty,
                PieceState::Empty,
                PieceState::Empty,
                PieceState::Partial,
                PieceState::Empty,
                PieceState::Empty,
                PieceState::Empty,
                PieceState::Empty,
                PieceState::Empty,
            ],
            "暂停态不画在途蓝块，部分块保持黄"
        );
    }

    #[test]
    fn bt_chunk_info_and_pieces_follow_file_selection() {
        use super::super::bt::{BtFile, BtTaskData};
        let mut t = crate::model::sample_task();
        t.protocol = Protocol::Bt;
        t.state = TaskState::Paused;
        t.probed = true;
        t.total = 400;
        t.bt = Some(BtTaskData {
            source: "/tmp/a.torrent".to_string(),
            trackers: vec![],
            piece_length: 100,
            files: vec![
                BtFile {
                    path: "a.bin".into(),
                    size: 150,
                    selected: true,
                },
                BtFile {
                    path: "b.bin".into(),
                    size: 200,
                    selected: false,
                },
                BtFile {
                    path: "c.bin".into(),
                    size: 50,
                    selected: true,
                },
            ],
            upload_paused: false,
            sequential: false,
            magnet: None,
            btih_hex: None,
            info_bytes_b64: None,
            seed_peers: Vec::new(),
            private: false,
        });
        t.done_blocks = vec![0, 1, 3];
        assert_eq!(
            t.chunk_info(),
            (3, 3, 100),
            "取消勾选后 y = 选中文件覆盖 piece 数（跨界 piece 计入）、x = 覆盖集内已完成数"
        );
        let v = t.pieces();
        assert_eq!(
            v,
            vec![PieceState::Done, PieceState::Done, PieceState::Done],
            "网格仅含覆盖 piece（b 独占的 piece 2 不占格）"
        );
        if let Some(bt) = t.bt.as_mut() {
            bt.files[1].selected = true;
        }
        assert_eq!(t.chunk_info(), (3, 4, 100), "勾回后 y 回到全片 piece 数");
        assert_eq!(t.pieces().len(), 4, "网格随勾回扩回全片");
    }

    fn conn(id: usize, start: u64, end: u64, done: u64) -> Connection {
        Connection {
            id,
            start,
            end,
            done,
        }
    }

    #[test]
    fn conn_phase_standby_is_closed() {
        let c = conn(1, 0, 0, 0);
        assert_eq!(c.conn_phase(0), ConnPhase::Closed);
        assert!(!c.conn_phase(0).is_active());
        assert_eq!(c.conn_phase(100), ConnPhase::Closed);
    }

    #[test]
    fn conn_phase_streaming_single_thread_is_connected() {
        let c = conn(1, 0, 0, 4096);
        assert_eq!(c.conn_phase(0), ConnPhase::Connected);
        assert_eq!(c.conn_phase(4096), ConnPhase::Connected);
        assert!(c.conn_phase(4096).is_active());
        assert_eq!(conn(1, 0, 0, 0).conn_phase(4096), ConnPhase::Closed);
        assert_eq!(
            conn(2, 0, 1_000_000, 0).conn_phase(0),
            ConnPhase::Connecting
        );
    }

    #[test]
    fn conn_phase_holding_block_without_bytes_is_connecting() {
        let c = conn(2, 0, 1_000_000, 0);
        assert_eq!(c.conn_phase(0), ConnPhase::Connecting);
        let r = conn(3, 0, 1_000_000, 400_000);
        assert_eq!(r.conn_phase(0), ConnPhase::Connecting);
        assert!(r.conn_phase(0).is_active());
    }

    #[test]
    fn conn_phase_with_bytes_is_connected_and_stable() {
        let c = conn(4, 0, 1_000_000, 100);
        assert_eq!(c.conn_phase(1), ConnPhase::Connected);
        assert!(c.conn_phase(1).is_active());
        assert_eq!(c.conn_phase(1_000_000), ConnPhase::Connected);
    }

    #[test]
    fn conn_phase_is_active_exhaustive() {
        assert!(ConnPhase::Connecting.is_active());
        assert!(ConnPhase::Connected.is_active());
        assert!(!ConnPhase::Closed.is_active());
    }

    #[test]
    fn conn_transferring_gate_all_arms() {
        assert!(conn_transferring(0, 1));
        assert!(conn_transferring(0, 4096));
        assert!(!conn_transferring(0, 0));
        assert!(conn_transferring(1_000_000, 0));
        assert!(conn_transferring(1_000_000, 400_000));
        assert!(!conn_transferring(1_000_000, 1_000_000));
        assert!(!conn_transferring(1_000_000, 1_500_000));
        assert!(!conn_transferring(0, 0));
    }

    #[test]
    fn size_known_streaming_http_unknown_until_stream_ends() {
        let mut t = crate::model::sample_task();
        t.protocol = Protocol::Http;
        t.resumable = false;
        t.state = TaskState::Downloading;
        assert!(!t.size_known(), "流式下载期间大小未知");
        t.state = TaskState::Queued;
        assert!(!t.size_known(), "排队（重探窗口）同样未知");
        t.state = TaskState::Paused;
        assert!(!t.size_known(), "暂停未知");
        t.state = TaskState::Failed;
        assert!(!t.size_known(), "失败未知");
        for st in [
            TaskState::Verifying,
            TaskState::PostProcessing,
            TaskState::Completed,
        ] {
            t.state = st;
            assert!(t.size_known(), "流结束态 {st:?} 大小已知");
        }
    }

    #[test]
    fn size_known_resumable_and_bt_always_known_and_eta_gated() {
        let mut t = crate::model::sample_task();
        t.protocol = Protocol::Http;
        t.resumable = true;
        t.state = TaskState::Downloading;
        assert!(t.size_known());
        t.protocol = Protocol::Bt;
        t.resumable = false;
        assert!(t.size_known(), "BT 恒已知");
        t.protocol = Protocol::Http;
        t.resumable = true;
        t.state = TaskState::Downloading;
        t.total = 3_000_000;
        t.downloaded = 1_000_000;
        t.speed = 1_000_000.0;
        assert!(t.eta_secs().is_some(), "已知大小时 ETA 正常");
        t.resumable = false;
        assert!(t.eta_secs().is_none(), "未知大小时 ETA 无从估计");
    }
}
