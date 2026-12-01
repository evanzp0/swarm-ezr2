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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PieceState {
    Empty,
    Done,
    Partial,
    Active,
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
    pub chunk_done: u32,
    pub done_blocks: Vec<u32>,
    pub partial_blocks: Vec<u32>,
    pub active_blocks: Vec<u32>,
    /// HTTP 动态段视图（D99⑤）：planner 段 (start, cursor, reserved) 快照，
    /// Progress 事件喂入；恢复场景由 sidecar 平铺段重建（reserved=cursor）。
    pub segments: Vec<(u64, u64, u64)>,
    pub concurrency: usize,
    pub proxy: ProxyChoice,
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
    #[allow(dead_code)]
    pub upload_speed: f64,
    #[allow(dead_code)]
    pub uploaded: u64,
    #[allow(dead_code)]
    pub seeders: usize,
    #[allow(dead_code)]
    pub peers: usize,
    #[allow(dead_code)]
    pub tracker_seeds: Option<usize>,
    #[allow(dead_code)]
    pub tracker_peers: Option<usize>,
    #[allow(dead_code)]
    pub seed_left: f64,
    #[allow(dead_code)]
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

impl Task {
    #[must_use]
    #[allow(clippy::too_many_arguments)]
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
            chunk_done: 0,
            done_blocks: Vec::new(),
            partial_blocks: Vec::new(),
            active_blocks: Vec::new(),
            segments: Vec::new(),
            concurrency,
            proxy,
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

    #[allow(dead_code)]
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
            let total_all: u64 = bt.files.iter().map(|f| f.size).sum();
            let y = total_all.div_ceil(pl).max(1);
            return (self.chunk_done.min(y as u32), y, pl);
        }
        let segs = self.pieces();
        let y = segs.len() as u64;
        let x = segs.iter().filter(|s| **s == PieceState::Done).count() as u32;
        (x, y, 0)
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
            let pl = u64::from(bt.piece_length).max(1);
            let total_all: u64 = bt.files.iter().map(|f| f.size).sum();
            let y = (total_all.div_ceil(pl).max(1)) as usize;
            let mut v = vec![PieceState::Empty; y];
            for &i in &self.done_blocks {
                if let Some(idx) = usize::try_from(i).ok().filter(|&idx| idx < y) {
                    v[idx] = PieceState::Done;
                }
            }
            if self.state == TaskState::Downloading {
                for &i in &self.active_blocks {
                    if let Some(idx) = usize::try_from(i).ok().filter(|&idx| idx < y) {
                        if v[idx] != PieceState::Done {
                            v[idx] = PieceState::Active;
                        }
                    }
                }
            }
            for &i in &self.partial_blocks {
                if let Some(idx) = usize::try_from(i).ok().filter(|&idx| idx < y) {
                    if v[idx] == PieceState::Empty {
                        v[idx] = PieceState::Partial;
                    }
                }
            }
            return v;
        }
        self.segments
            .iter()
            .map(|&(start, cursor, reserved)| {
                let seg_end = self
                    .segments
                    .iter()
                    .find(|(s, _, _)| *s > start)
                    .map_or(self.total, |(s, _, _)| *s);
                let done = cursor >= seg_end && seg_end > start;
                if reserved > cursor && self.state == TaskState::Downloading {
                    PieceState::Active
                } else if done {
                    PieceState::Done
                } else if cursor > start {
                    PieceState::Partial
                } else {
                    PieceState::Empty
                }
            })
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
    fn pieces_dynamic_segments_render_four_states() {
        let mut t = crate::model::sample_task();
        t.total = 10_000_000;
        t.probed = true;
        t.dynamic = true;
        t.segments = vec![
            (0, 2_000_000, 2_000_000),
            (2_000_000, 3_000_000, 4_000_000),
            (4_000_000, 4_000_000, 4_000_000),
        ];
        t.state = TaskState::Downloading;
        let v = t.pieces();
        assert_eq!(v.len(), 3);
        assert_eq!(v[0], PieceState::Done, "cursor==end 段 🟩");
        assert_eq!(
            v[1],
            PieceState::Active,
            "reserved>cursor 认领段 🟦（认领即算）"
        );
        assert_eq!(v[2], PieceState::Empty, "未认领段 ⬜");
    }

    #[test]
    fn pieces_active_wins_over_committed_head_in_same_segment() {
        let mut t = crate::model::sample_task();
        t.total = 10_000_000;
        t.probed = true;
        t.dynamic = true;
        t.segments = vec![(0, 3_000_000, 6_000_000)];
        t.state = TaskState::Downloading;
        let v = t.pieces();
        assert_eq!(
            v[0],
            PieceState::Active,
            "段内既有已落盘零头又在传 → 只显示 🟦（D99⑤）"
        );
        t.state = TaskState::Paused;
        let v = t.pieces();
        assert_eq!(v[0], PieceState::Partial, "暂停后按落盘零头转 🟨");
        t.segments = vec![(0, 0, 0)];
        assert_eq!(t.pieces()[0], PieceState::Empty, "无零头转 ⬜");
    }

    #[test]
    fn pieces_paused_segments_show_committed_only() {
        let mut t = crate::model::sample_task();
        t.total = 10_000_000;
        t.probed = true;
        t.dynamic = true;
        t.segments = vec![
            (0, 5_000_000, 5_000_000),
            (5_000_000, 5_000_000, 10_000_000),
        ];
        t.state = TaskState::Paused;
        let v = t.pieces();
        assert_eq!(v, vec![PieceState::Done, PieceState::Empty]);
        assert!(!v.contains(&PieceState::Active), "暂停态网格无 🟦");
    }

    #[test]
    fn pieces_partial_segment_without_reservation_shows_yellow() {
        let mut t = crate::model::sample_task();
        t.total = 10_000_000;
        t.probed = true;
        t.dynamic = true;
        t.segments = vec![(0, 2_500_000, 2_500_000)];
        t.state = TaskState::Downloading;
        let v = t.pieces();
        assert_eq!(
            v[0],
            PieceState::Partial,
            "下载中有零头但无在写认领 → 🟨（被抢占段）"
        );
    }

    #[test]
    fn pieces_completed_segments_all_done() {
        let mut t = crate::model::sample_task();
        t.total = 2_500_000;
        t.probed = true;
        t.dynamic = true;
        t.segments = vec![(0, 2_500_000, 2_500_000)];
        t.state = TaskState::Completed;
        let v = t.pieces();
        assert_eq!(v.len(), 1);
        assert!(v.iter().all(|s| *s == PieceState::Done));
        assert_eq!(
            t.chunk_info(),
            (1, 1, 0),
            "chunk_info = 段计数（HTTP 动态）"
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
    fn chunk_info_http_dynamic_counts_segments() {
        let mut t = crate::model::sample_task();
        t.total = 10_000_000;
        t.dynamic = true;
        t.segments = vec![
            (0, 5_000_000, 5_000_000),
            (5_000_000, 5_000_000, 10_000_000),
        ];
        let (x, y, plen) = t.chunk_info();
        assert_eq!(
            (x, y, plen),
            (1, 2, 0),
            "x=完成段数 y=段数 plen=0（块语义退役）"
        );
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
