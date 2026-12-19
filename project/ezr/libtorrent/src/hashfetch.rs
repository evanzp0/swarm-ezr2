use crate::merkle::{MerkleFile, V2_BLOCK_LEN};
use crate::BtError;

pub const MAX_HASHES_PER_REQUEST: u32 = 512;

pub const STALL_TRIES: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeedError {
    BadBase,
    BadPayload,
    OutOfRange,
}

#[must_use]
/// 块层之上的层数偏移（libtorrent hash_request base 同语义：
/// level_size = num_leafs >> base；0 = 块/叶层本身）。
pub fn piece_granule(piece_len: u32) -> u32 {
    let blocks = (piece_len / V2_BLOCK_LEN).max(1);
    blocks.trailing_zeros()
}

fn next_pow2_u32(n: u32) -> u32 {
    n.max(1).next_power_of_two()
}

#[must_use]
pub fn plan(layer_count: u32) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let mut i = 0u32;
    while i < layer_count {
        let len = next_pow2_u32(layer_count - i).clamp(2, MAX_HASHES_PER_REQUEST);
        out.push((i, len));
        i = i.saturating_add(len);
    }
    out
}

#[derive(Debug)]
pub struct LayerSink {
    root: [u8; 32],
    file_len: u64,
    piece_len: u32,
    layer_count: u32,
    buf: Vec<u8>,
    have: Vec<bool>,
    plan: Vec<(u32, u32)>,
    tries: std::collections::BTreeMap<u32, u32>,
}

impl LayerSink {
    pub fn new(root: [u8; 32], file_len: u64, piece_len: u32) -> Result<LayerSink, BtError> {
        if !piece_len.is_power_of_two() || piece_len < V2_BLOCK_LEN {
            return Err(BtError::Meta(
                "piece length 必须为 16KiB 及以上的 2 的幂".into(),
            ));
        }
        let layer_count = file_len.div_ceil(u64::from(piece_len)) as u32;
        if layer_count < 2 {
            return Err(BtError::Meta("单 piece 文件无需网络取哈希层".into()));
        }
        Ok(LayerSink {
            root,
            file_len,
            piece_len,
            layer_count,
            buf: vec![0u8; layer_count as usize * 32],
            have: vec![false; layer_count as usize],
            plan: plan(layer_count),
            tries: std::collections::BTreeMap::new(),
        })
    }

    #[must_use]
    pub fn root(&self) -> [u8; 32] {
        self.root
    }

    #[must_use]
    pub fn granule(&self) -> u32 {
        piece_granule(self.piece_len)
    }

    #[must_use]
    pub fn layer_count(&self) -> u32 {
        self.layer_count
    }

    #[must_use]
    pub fn next_chunk(&self) -> Option<(u32, u32)> {
        let first_gap = self.have.iter().position(|&h| !h)? as u32;
        self.plan
            .iter()
            .copied()
            .find(|(start, _)| first_gap >= *start)
    }

    pub fn note_issued(&mut self, index: u32) {
        *self.tries.entry(index).or_insert(0) += 1;
    }

    #[must_use]
    pub fn stalled(&self) -> bool {
        self.next_chunk()
            .is_some_and(|(start, _)| self.tries.get(&start).copied().unwrap_or(0) >= STALL_TRIES)
    }

    pub fn feed(&mut self, base: u32, index: u32, hashes: &[u8]) -> Result<(), FeedError> {
        if base != self.granule() {
            return Err(FeedError::BadBase);
        }
        if hashes.is_empty() || hashes.len() % 32 != 0 {
            return Err(FeedError::BadPayload);
        }
        let off = index as usize * 32;
        let end = off + hashes.len();
        if end > self.buf.len() {
            return Err(FeedError::OutOfRange);
        }
        self.buf[off..end].copy_from_slice(hashes);
        for h in &mut self.have[index as usize..(off + hashes.len()) / 32] {
            *h = true;
        }
        Ok(())
    }

    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.have.iter().all(|&h| h)
    }

    pub fn into_layer(self) -> Result<Vec<u8>, BtError> {
        MerkleFile::from_parts(self.root, &self.buf, self.file_len, self.piece_len)?;
        Ok(self.buf)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::merkle::build_layer;

    fn sink_of(file_len: u64, piece_len: u32) -> LayerSink {
        let d: Vec<u8> = (0..file_len as usize).map(|i| i as u8).collect();
        let (root, _layer) = build_layer(&d, piece_len);
        LayerSink::new(root, file_len, piece_len).unwrap()
    }

    #[test]
    fn granule_matches_piece_len_blocks() {
        assert_eq!(piece_granule(16 * 1024), 0);
        assert_eq!(piece_granule(64 * 1024), 2);
        assert_eq!(piece_granule(128 * 1024), 3);
    }

    #[test]
    fn plan_tiles_layer_with_pow2_chunks_capped_512() {
        assert_eq!(plan(2), vec![(0, 2)]);
        assert_eq!(plan(3), vec![(0, 4)]);
        assert_eq!(plan(4), vec![(0, 4)]);
        assert_eq!(plan(5), vec![(0, 8)]);
        assert_eq!(plan(700), vec![(0, 512), (512, 256)]);
        let p = plan(1025);
        assert_eq!(p, vec![(0, 512), (512, 512), (1024, 2)]);
        for (i, len) in plan(1000) {
            assert!(len.is_power_of_two() && (2..=512).contains(&len));
            assert_eq!(i % len, 0, "index {i} 必须为 length {len} 的倍数");
        }
    }

    #[test]
    fn single_piece_file_rejected() {
        let d = vec![7u8; 100];
        let (root, _) = build_layer(&d, 16 * 1024);
        assert!(LayerSink::new(root, 100, 16 * 1024).is_err());
        assert!(LayerSink::new(root, 0, 16 * 1024).is_err());
        assert!(LayerSink::new(root, 100, 20000).is_err());
    }

    #[test]
    fn feed_splice_and_completion() {
        let d: Vec<u8> = (0..50_000usize).map(|i| i as u8).collect();
        let (root, layer) = build_layer(&d, 16 * 1024);
        let mut sink = LayerSink::new(root, 50_000, 16 * 1024).unwrap();
        assert_eq!(sink.layer_count(), 4, "50000/16384 上取整");
        assert_eq!(sink.granule(), 0);
        assert!(!sink.is_complete());
        let (idx, len) = sink.next_chunk().unwrap();
        assert_eq!((idx, len), (0, 4));
        sink.note_issued(idx);
        sink.feed(0, 0, &layer).unwrap();
        assert!(sink.is_complete());
        let got = sink.into_layer().unwrap();
        assert_eq!(got, layer);
    }

    #[test]
    fn feed_partial_then_gap_chunk_reissue() {
        let d: Vec<u8> = (0..100_000usize).map(|i| i as u8).collect();
        let (root, layer) = build_layer(&d, 16 * 1024);
        let mut sink = LayerSink::new(root, 100_000, 16 * 1024).unwrap();
        assert_eq!(sink.layer_count(), 7);
        assert_eq!(sink.next_chunk(), Some((0, 8)));
        sink.feed(0, 0, &layer[..3 * 32]).unwrap();
        assert_eq!(sink.next_chunk(), Some((0, 8)), "块内缺口整块重发");
        sink.feed(0, 3, &layer[3 * 32..]).unwrap();
        assert!(sink.is_complete());
        assert!(sink.into_layer().is_ok());
    }

    #[test]
    fn feed_error_arms() {
        let d: Vec<u8> = (0..200_000usize).map(|i| i as u8).collect();
        let (root, layer) = build_layer(&d, 64 * 1024);
        let mut sink = LayerSink::new(root, 200_000, 64 * 1024).unwrap();
        assert_eq!(sink.granule(), 2);
        assert_eq!(sink.layer_count(), 4);
        assert_eq!(sink.feed(1, 0, &layer), Err(FeedError::BadBase));
        assert_eq!(sink.feed(2, 0, &[0u8; 31]), Err(FeedError::BadPayload));
        assert_eq!(sink.feed(2, 0, &[]), Err(FeedError::BadPayload));
        assert_eq!(sink.feed(2, 3, &layer), Err(FeedError::OutOfRange));
        sink.feed(2, 0, &layer).unwrap();
        assert!(sink.is_complete());
        assert_eq!(sink.next_chunk(), None);
        assert!(sink.into_layer().is_ok());
    }

    #[test]
    fn stalled_after_three_tries_on_same_chunk() {
        let mut sink = sink_of(100_000, 16 * 1024);
        let (idx, _) = sink.next_chunk().unwrap();
        sink.note_issued(idx);
        assert!(!sink.stalled());
        sink.note_issued(idx);
        sink.note_issued(idx);
        assert!(sink.stalled(), "同一块三发未获响应应判停滞");
    }

    #[test]
    fn wrong_root_layer_fails_validation() {
        let d: Vec<u8> = (0..50_000usize).map(|i| i as u8).collect();
        let (root, layer) = build_layer(&d, 16 * 1024);
        let mut other_root = root;
        other_root[0] ^= 1;
        let mut sink = LayerSink::new(other_root, 50_000, 16 * 1024).unwrap();
        sink.feed(0, 0, &layer).unwrap();
        assert!(sink.into_layer().is_err(), "伪造层必须被根重建校验拒绝");
    }
}
