use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct SuperSeedState {
    assignments: HashMap<u64, u32>,
    num_pieces: u32,
    cursor: u32,
}

impl SuperSeedState {
    #[must_use]
    pub fn new(num_pieces: u32) -> SuperSeedState {
        SuperSeedState {
            assignments: HashMap::new(),
            num_pieces,
            cursor: 0,
        }
    }

    /// 为 peer 选下一个 piece：从轮转游标起找第一个未被其他在线 peer 占用的 piece。
    /// prev 为该 peer 上一分配（None = 首连），选片时跳过它避免重复宣布同一片。
    /// 返回 None 表示当前无可分配（piece 极少且全部被占用）。
    pub fn assign(&mut self, conn: u64, prev: Option<u32>) -> Option<u32> {
        if self.num_pieces == 0 {
            return None;
        }
        if let Some(old) = prev {
            self.release_piece(conn, old);
        }
        let n = self.num_pieces;
        for i in 0..n {
            let piece = (self.cursor + i) % n;
            if prev == Some(piece) {
                continue;
            }
            if !self.assignments.values().any(|&p| p == piece) {
                self.cursor = (piece + 1) % n;
                self.assignments.insert(conn, piece);
                return Some(piece);
            }
        }
        None
    }

    fn release_piece(&mut self, conn: u64, piece: u32) {
        if self.assignments.get(&conn) == Some(&piece) {
            self.assignments.remove(&conn);
        }
    }

    #[must_use]
    pub fn assigned_of(&self, conn: u64) -> Option<u32> {
        self.assignments.get(&conn).copied()
    }

    pub fn release(&mut self, conn: u64) {
        self.assignments.remove(&conn);
    }

    #[must_use]
    pub fn allowed(&self, conn: u64, piece: u32) -> bool {
        self.assignments.get(&conn) == Some(&piece)
    }

    #[must_use]
    pub fn active_count(&self) -> usize {
        self.assignments.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assign_distributes_distinct_pieces() {
        let mut ss = SuperSeedState::new(4);
        let a = ss.assign(1, None).unwrap();
        let b = ss.assign(2, None).unwrap();
        let c = ss.assign(3, None).unwrap();
        let d = ss.assign(4, None).unwrap();
        let all = [a, b, c, d];
        assert_eq!(
            all.len(),
            all.iter().collect::<std::collections::HashSet<_>>().len(),
            "四个 peer 必须拿到互不相同的 piece"
        );
        assert!(all.iter().all(|&p| p < 4));
    }

    #[test]
    fn proof_advance_releases_old_piece() {
        let mut ss = SuperSeedState::new(4);
        let first = ss.assign(1, None).unwrap();
        assert_eq!(ss.assigned_of(1), Some(first));
        let second = ss.assign(1, Some(first)).unwrap();
        assert_ne!(first, second);
        assert_eq!(ss.assigned_of(1), Some(second));
        assert!(
            !ss.assignments.values().any(|&p| p == first),
            "旧 piece 必须释放（其他 peer 可被分配）"
        );
    }

    #[test]
    fn allowed_only_assigned_piece() {
        let mut ss = SuperSeedState::new(4);
        let p = ss.assign(7, None).unwrap();
        assert!(ss.allowed(7, p));
        assert!(!ss.allowed(7, (p + 1) % 4), "未分配 piece 拒绝服务");
        assert!(!ss.allowed(8, p), "其他 peer 的分配不通用");
    }

    #[test]
    fn release_on_disconnect_frees_piece() {
        let mut ss = SuperSeedState::new(1);
        let p = ss.assign(1, None).unwrap();
        assert!(ss.assign(2, None).is_none(), "唯一 piece 被占用");
        ss.release(1);
        let p2 = ss.assign(2, None).unwrap();
        assert_eq!(p, p2);
    }

    #[test]
    fn assign_skips_currently_assigned_pieces() {
        let mut ss = SuperSeedState::new(2);
        let _a = ss.assign(1, None).unwrap();
        let _b = ss.assign(2, None).unwrap();
        assert!(ss.assign(3, None).is_none(), "2 piece 全占用时无分配");
        let old = ss.assigned_of(1).unwrap();
        let c = ss.assign(3, None);
        assert!(c.is_none(), "无法接管他人占用");
        let _ = old;
    }

    #[test]
    fn zero_piece_torrent_assigns_none() {
        let mut ss = SuperSeedState::new(0);
        assert!(ss.assign(1, None).is_none());
        assert_eq!(ss.active_count(), 0);
    }

    #[test]
    fn reassign_to_same_peer_advances_cursor() {
        let mut ss = SuperSeedState::new(8);
        let p1 = ss.assign(1, None).unwrap();
        let p2 = ss.assign(1, Some(p1)).unwrap();
        let p3 = ss.assign(1, Some(p2)).unwrap();
        assert_ne!(p1, p2);
        assert_ne!(p2, p3);
        assert_eq!(ss.active_count(), 1, "同 peer 只保留最新分配");
    }
}
