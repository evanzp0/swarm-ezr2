use crate::bitfield::Bitfield;

pub const MAX_BLOCK_SIZE: u64 = 16 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PieceBlock {
    pub piece: u32,
    pub block: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BlockState {
    None,
    Requested,
    Finished,
}

#[derive(Clone, Debug)]
struct PartialPiece {
    piece: u32,
    blocks: Vec<BlockState>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PiecePriority {
    Ignored = 0,
    Low = 1,
    Default = 4,
    High = 7,
}

#[derive(Clone, Debug)]
pub struct PiecePicker {
    num_pieces: u32,
    piece_length: u32,
    total_size: u64,
    have: Bitfield,
    availability: Vec<u16>,
    priorities: Vec<PiecePriority>,
    partials: Vec<PartialPiece>,
    max_concurrent_pieces: usize,
    end_game: bool,
    sequential: bool,
}

impl PiecePicker {
    pub fn new(total_size: u64, piece_length: u32, num_pieces: u32) -> PiecePicker {
        PiecePicker {
            num_pieces,
            piece_length,
            total_size,
            have: Bitfield::new(num_pieces as usize),
            availability: vec![0; num_pieces as usize],
            priorities: vec![PiecePriority::Default; num_pieces as usize],
            partials: Vec::new(),
            max_concurrent_pieces: 4,
            end_game: false,
            sequential: false,
        }
    }

    pub fn num_pieces(&self) -> u32 {
        self.num_pieces
    }

    pub fn have(&self) -> &Bitfield {
        &self.have
    }

    pub fn num_have(&self) -> u32 {
        self.have.count_ones() as u32
    }

    pub fn set_sequential(&mut self, on: bool) {
        self.sequential = on;
    }

    pub fn is_sequential(&self) -> bool {
        self.sequential
    }

    pub fn in_end_game(&self) -> bool {
        self.end_game
    }

    pub fn blocks_in_piece(&self, piece: u32) -> u32 {
        if piece >= self.num_pieces {
            return 0;
        }
        let size = self.piece_size(piece);
        u32::try_from(size.div_ceil(MAX_BLOCK_SIZE)).unwrap_or(0)
    }

    pub fn block_size(&self, block: PieceBlock) -> u64 {
        if block.piece >= self.num_pieces {
            return 0;
        }
        let piece_size = self.piece_size(block.piece);
        let blocks = self.blocks_in_piece(block.piece);
        if block.block + 1 == blocks {
            piece_size - u64::from(block.block) * MAX_BLOCK_SIZE
        } else if block.block < blocks {
            MAX_BLOCK_SIZE
        } else {
            0
        }
    }

    pub fn piece_size(&self, piece: u32) -> u64 {
        if piece + 1 == self.num_pieces {
            self.total_size - u64::from(piece) * u64::from(self.piece_length)
        } else {
            u64::from(self.piece_length)
        }
    }

    pub fn piece_priority(&self, piece: u32) -> PiecePriority {
        self.priorities
            .get(piece as usize)
            .copied()
            .unwrap_or(PiecePriority::Default)
    }

    pub fn set_piece_priority(&mut self, piece: u32, priority: PiecePriority) {
        if let Some(slot) = self.priorities.get_mut(piece as usize) {
            *slot = priority;
        }
    }

    pub fn set_file_priorities(&mut self, covered: &[(u32, PiecePriority)]) {
        for &(piece, priority) in covered {
            self.set_piece_priority(piece, priority);
        }
    }

    pub fn priority_pieces(&self) -> impl Iterator<Item = u32> + '_ {
        (0..self.num_pieces).filter(|&p| self.piece_priority(p) != PiecePriority::Ignored)
    }

    pub fn inc_refcount(&mut self, peer_have: &Bitfield) {
        for piece in peer_have.ones() {
            if let Some(slot) = self.availability.get_mut(piece) {
                *slot = slot.saturating_add(1);
            }
        }
    }

    pub fn dec_refcount(&mut self, peer_have: &Bitfield) {
        for piece in peer_have.ones() {
            if let Some(slot) = self.availability.get_mut(piece) {
                *slot = slot.saturating_sub(1);
            }
        }
    }

    fn wanted_by_peer(&self, peer_have: &Bitfield, piece: u32) -> bool {
        peer_have.has(piece as usize)
            && !self.have.has(piece as usize)
            && self.piece_priority(piece) != PiecePriority::Ignored
    }

    fn candidate_pieces(&self, peer_have: &Bitfield) -> Vec<u32> {
        let mut candidates: Vec<u32> = (0..self.num_pieces)
            .filter(|&p| self.wanted_by_peer(peer_have, p))
            .collect();
        if self.sequential {
            candidates.sort_unstable();
        } else {
            candidates.sort_by_key(|&p| (self.availability[p as usize], p));
        }
        candidates
    }

    fn partial_entry(&self, piece: u32) -> Option<usize> {
        self.partials.iter().position(|pp| pp.piece == piece)
    }

    pub fn pick_blocks(&mut self, num_wanted: u32, peer_have: &Bitfield) -> Vec<PieceBlock> {
        let mut picked = Vec::new();
        if num_wanted == 0 {
            return picked;
        }
        let partials_order: Vec<usize> = (0..self.partials.len()).collect();
        for idx in partials_order {
            let pp = &self.partials[idx];
            if !self.wanted_by_peer(peer_have, pp.piece) {
                continue;
            }
            for (block, state) in pp.blocks.iter().enumerate() {
                if picked.len() >= num_wanted as usize {
                    break;
                }
                let reissue = self.end_game && *state == BlockState::Requested;
                if *state == BlockState::None || reissue {
                    picked.push(PieceBlock {
                        piece: pp.piece,
                        block: block as u32,
                    });
                }
            }
            if picked.len() >= num_wanted as usize {
                break;
            }
        }
        if picked.len() < num_wanted as usize {
            for piece in self.candidate_pieces(peer_have) {
                if picked.len() >= num_wanted as usize {
                    break;
                }
                if self.partial_entry(piece).is_some() {
                    continue;
                }
                if self.partials.len() >= self.max_concurrent_pieces && picked.is_empty() {
                    continue;
                }
                if self.partials.len() >= self.max_concurrent_pieces {
                    break;
                }
                let blocks = self.blocks_in_piece(piece);
                self.partials.push(PartialPiece {
                    piece,
                    blocks: vec![BlockState::None; blocks as usize],
                });
                for block in 0..blocks {
                    if picked.len() >= num_wanted as usize {
                        break;
                    }
                    picked.push(PieceBlock { piece, block });
                }
            }
        }
        for pb in &picked {
            self.mark_downloading(*pb);
        }
        picked
    }

    fn mark_downloading(&mut self, pb: PieceBlock) {
        match self.partial_entry(pb.piece) {
            Some(idx) => {
                self.partials[idx].blocks[pb.block as usize] = BlockState::Requested;
            }
            None => {
                let blocks = self.blocks_in_piece(pb.piece);
                self.partials.push(PartialPiece {
                    piece: pb.piece,
                    blocks: vec![BlockState::None; blocks as usize],
                });
                let idx = self.partials.len() - 1;
                self.partials[idx].blocks[pb.block as usize] = BlockState::Requested;
            }
        }
        if self.all_blocks_accounted() {
            self.end_game = true;
        }
    }

    fn all_blocks_accounted(&self) -> bool {
        self.priority_pieces().all(|p| {
            if self.have.has(p as usize) {
                return true;
            }
            match self.partial_entry(p) {
                Some(idx) => self.partials[idx]
                    .blocks
                    .iter()
                    .all(|s| *s != BlockState::None),
                None => false,
            }
        })
    }

    pub fn mark_as_finished(&mut self, pb: PieceBlock) -> bool {
        let Some(idx) = self.partial_entry(pb.piece) else {
            return false;
        };
        let slot = &mut self.partials[idx].blocks[pb.block as usize];
        *slot = BlockState::Finished;
        let complete = self.partials[idx]
            .blocks
            .iter()
            .all(|s| *s == BlockState::Finished);
        complete
    }

    pub fn mark_as_aborted(&mut self, pb: PieceBlock) {
        if let Some(idx) = self.partial_entry(pb.piece) {
            if self.partials[idx].blocks[pb.block as usize] == BlockState::Requested {
                self.partials[idx].blocks[pb.block as usize] = BlockState::None;
                self.end_game = false;
            }
        }
    }

    pub fn peer_has_block(&self, pb: PieceBlock) -> bool {
        let Some(idx) = self.partial_entry(pb.piece) else {
            return false;
        };
        matches!(
            self.partials[idx].blocks[pb.block as usize],
            BlockState::Requested | BlockState::Finished
        )
    }

    pub fn piece_passed(&mut self, piece: u32) {
        if let Some(idx) = self.partial_entry(piece) {
            self.partials.remove(idx);
        }
        self.have.set(piece as usize);
    }

    pub fn piece_failed(&mut self, piece: u32) {
        self.have.unset(piece as usize);
        if let Some(idx) = self.partial_entry(piece) {
            for state in &mut self.partials[idx].blocks {
                *state = BlockState::None;
            }
        }
        self.end_game = false;
    }

    pub fn we_have(&mut self, piece: u32) {
        if let Some(idx) = self.partial_entry(piece) {
            self.partials.remove(idx);
        }
        self.have.set(piece as usize);
    }

    pub fn restore_have(&mut self, pieces: impl IntoIterator<Item = u32>) {
        for piece in pieces {
            self.have.set(piece as usize);
        }
    }

    pub fn partial_pieces(&self) -> Vec<(u32, Vec<u32>)> {
        self.partials
            .iter()
            .map(|pp| {
                (
                    pp.piece,
                    pp.blocks
                        .iter()
                        .enumerate()
                        .filter(|(_, s)| **s == BlockState::Requested)
                        .map(|(i, _)| i as u32)
                        .collect(),
                )
            })
            .collect()
    }

    pub fn done_pieces(&self) -> Vec<u32> {
        self.have.ones().map(|i| i as u32).collect()
    }

    pub fn is_seed(&self) -> bool {
        self.have.count_ones() as u32 == self.num_pieces
    }

    pub fn is_interesting(&self, peer_have: &Bitfield) -> bool {
        (0..self.num_pieces as usize).any(|p| peer_have.has(p) && !self.have.has(p))
    }

    pub fn missing_pieces_from(&self, peer_have: &Bitfield) -> usize {
        self.have.missing_from(peer_have).count()
    }

    pub fn blocks_partial_counts(&self) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
        let mut done = Vec::new();
        let mut partial = Vec::new();
        let mut active = Vec::new();
        for pp in &self.partials {
            let mut d = 0;
            let mut r = 0;
            for state in &pp.blocks {
                match state {
                    BlockState::Finished => d += 1,
                    BlockState::Requested => r += 1,
                    BlockState::None => {}
                }
            }
            if r > 0 {
                active.push(pp.piece);
            }
            if d > 0 && r > 0 {
                partial.push(pp.piece);
            }
        }
        for piece in self.have.ones() {
            done.push(piece as u32);
        }
        (done, partial, active)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PIECE: u32 = 64 * 1024;

    fn picker(pieces: u32) -> PiecePicker {
        let total = u64::from(pieces) * u64::from(PIECE);
        PiecePicker::new(total, PIECE, pieces)
    }

    fn full_have(pieces: u32) -> Bitfield {
        let mut bf = Bitfield::new(pieces as usize);
        for i in 0..pieces {
            bf.set(i as usize);
        }
        bf
    }

    #[test]
    fn block_math_with_tail_piece() {
        let p = PiecePicker::new(5000, 2048, 3);
        assert_eq!(p.blocks_in_piece(0), 1);
        assert_eq!(p.blocks_in_piece(2), 1);
        assert_eq!(p.block_size(PieceBlock { piece: 2, block: 0 }), 904);
        let p2 = PiecePicker::new(5 * 64 * 1024 + 100, PIECE, 6);
        assert_eq!(p2.blocks_in_piece(4), 4);
        assert_eq!(p2.blocks_in_piece(5), 1);
        assert_eq!(p2.block_size(PieceBlock { piece: 5, block: 0 }), 100);
        assert_eq!(p2.block_size(PieceBlock { piece: 4, block: 3 }), 16 * 1024);
    }

    #[test]
    fn pick_respects_num_wanted_and_marks_requested() {
        let mut p = picker(10);
        let picked = p.pick_blocks(3, &full_have(10));
        assert_eq!(picked.len(), 3);
        assert!(picked.iter().all(|pb| pb.piece == 0));
        assert!(p.peer_has_block(picked[0]));
        let partials = p.partial_pieces();
        assert_eq!(partials[0].1, vec![0, 1, 2]);
    }

    #[test]
    fn rarest_first_prefers_least_available() {
        let mut p = picker(6);
        let mut many = full_have(6);
        many.unset(2);
        for _ in 0..5 {
            p.inc_refcount(&many);
        }
        let picked = p.pick_blocks(1, &full_have(6));
        assert_eq!(picked[0].piece, 2, "持有数最少的 piece 优先");
    }

    #[test]
    fn sequential_mode_picks_in_order() {
        let mut p = picker(6);
        p.set_sequential(true);
        p.we_have(3);
        let picked = p.pick_blocks(1, &full_have(6));
        assert_eq!(picked[0].piece, 0);
        assert!(p.is_sequential());
    }

    #[test]
    fn priority_filter_excludes_ignored_pieces() {
        let mut p = picker(6);
        p.set_piece_priority(0, PiecePriority::Ignored);
        p.set_piece_priority(1, PiecePriority::Ignored);
        let picked = p.pick_blocks(2, &full_have(6));
        assert_eq!(picked[0].piece, 2);
        assert!(!p.is_interesting(&Bitfield::new(0)));
    }

    #[test]
    fn no_duplicate_requests_without_end_game() {
        let mut p = picker(4);
        let first = p.pick_blocks(4, &full_have(4));
        let second = p.pick_blocks(4, &full_have(4));
        assert_eq!(first.len(), 4);
        assert!(
            second.iter().all(|pb| !first.contains(pb)),
            "非 end-game 下同一块不重复下发"
        );
    }

    #[test]
    fn end_game_allows_duplicate_when_all_accounted() {
        let mut p = picker(2);
        let _ = p.pick_blocks(8, &full_have(2));
        assert!(p.in_end_game(), "全块已申领进入 end-game");
        let _ = p.mark_as_finished(PieceBlock { piece: 0, block: 1 });
        let again = p.pick_blocks(8, &full_have(2));
        assert!(
            again.contains(&PieceBlock { piece: 0, block: 0 }),
            "已申领块可重复下发"
        );
        assert!(
            !again.contains(&PieceBlock { piece: 0, block: 1 }),
            "已落块不重发"
        );
    }

    #[test]
    fn abort_reenables_block_and_exits_end_game() {
        let mut p = picker(2);
        let _ = p.pick_blocks(8, &full_have(2));
        let pb = PieceBlock { piece: 0, block: 0 };
        p.mark_as_aborted(pb);
        assert!(!p.peer_has_block(pb));
        assert!(!p.in_end_game());
        let again = p.pick_blocks(1, &full_have(2));
        assert_eq!(again, vec![pb], "撤销后同块可重新申领");
    }

    #[test]
    fn piece_completion_cycle() {
        let mut p = picker(3);
        let _ = p.pick_blocks(4, &full_have(3));
        assert!(!p.mark_as_finished(PieceBlock { piece: 0, block: 0 }));
        let _ = p.mark_as_finished(PieceBlock { piece: 0, block: 1 });
        let _ = p.mark_as_finished(PieceBlock { piece: 0, block: 2 });
        assert!(
            p.mark_as_finished(PieceBlock { piece: 0, block: 3 }),
            "块全落 → piece 完成待哈希"
        );
        p.piece_passed(0);
        assert_eq!(p.num_have(), 1);
        assert!(p.done_pieces().contains(&0));
    }

    #[test]
    fn piece_failed_resets_blocks() {
        let mut p = picker(3);
        let _ = p.pick_blocks(4, &full_have(3));
        p.mark_as_finished(PieceBlock { piece: 0, block: 0 });
        p.piece_failed(0);
        assert!(!p.have.has(0));
        let repick = p.pick_blocks(1, &full_have(3));
        assert_eq!(repick[0].piece, 0, "哈希失败后 piece 重新可申领");
    }

    #[test]
    fn availability_refcounts_round_trip() {
        let mut p = picker(4);
        let mut bf = Bitfield::new(4);
        bf.set(1);
        p.inc_refcount(&bf);
        p.inc_refcount(&bf);
        let many = full_have(4);
        for _ in 0..3 {
            p.inc_refcount(&many);
        }
        let picked = p.pick_blocks(1, &full_have(4));
        assert_eq!(picked[0].piece, 0, "同级可用度取序号最小");
        p.dec_refcount(&bf);
        assert_eq!(p.availability[1], 4);
    }

    #[test]
    fn restore_have_and_seed_detection() {
        let mut p = picker(4);
        p.restore_have([0, 1]);
        assert_eq!(p.num_have(), 2);
        assert!(!p.is_seed());
        p.restore_have([2, 3]);
        assert!(p.is_seed());
        assert!(!p.is_interesting(&full_have(4)));
        assert_eq!(p.missing_pieces_from(&full_have(4)), 0);
    }

    #[test]
    fn partial_counts_reflect_block_states() {
        let mut p = picker(3);
        let _ = p.pick_blocks(2, &full_have(3));
        let _ = p.mark_as_finished(PieceBlock { piece: 0, block: 0 });
        let (done, partial, active) = p.blocks_partial_counts();
        assert!(done.is_empty());
        assert_eq!(partial, vec![0]);
        assert_eq!(active, vec![0]);
        p.piece_passed(0);
        let (done, _, _) = p.blocks_partial_counts();
        assert_eq!(done, vec![0]);
    }
}
