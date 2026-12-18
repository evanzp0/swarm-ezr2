use sha2::{Digest, Sha256};

pub const V2_BLOCK_LEN: u32 = 16 * 1024;
pub const ZERO_LEAF: [u8; 32] = [0u8; 32];

#[must_use]
pub fn leaf(block: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(block);
    h.finalize().into()
}

#[must_use]
pub fn combine(l: &[u8; 32], r: &[u8; 32]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(l);
    h.update(r);
    h.finalize().into()
}

#[must_use]
pub fn next_pow2(n: u64) -> u64 {
    n.max(1).next_power_of_two()
}

#[must_use]
pub fn tree_height(n_leaves: u64) -> u32 {
    next_pow2(n_leaves).trailing_zeros()
}

#[must_use]
pub fn zero_subtree(height: u32) -> [u8; 32] {
    let mut acc = ZERO_LEAF;
    for _ in 0..height {
        acc = combine(&acc, &acc);
    }
    acc
}

#[must_use]
pub fn fold_root(leaves: &[[u8; 32]]) -> [u8; 32] {
    let mut cur: Vec<[u8; 32]> = leaves.to_vec();
    let target = next_pow2(leaves.len().max(1) as u64) as usize;
    while cur.len() < target {
        cur.push(ZERO_LEAF);
    }
    while cur.len() > 1 {
        let mut next = Vec::with_capacity(cur.len() / 2);
        for pair in cur.chunks(2) {
            let l = &pair[0];
            let r = pair.get(1).copied().unwrap_or(ZERO_LEAF);
            next.push(combine(l, &r));
        }
        cur = next;
    }
    cur[0]
}

#[derive(Clone, Debug)]
pub struct MerkleFile {
    pub root: [u8; 32],
    pub layer: Vec<[u8; 32]>,
    pub file_len: u64,
    pub piece_len: u32,
}

impl MerkleFile {
    #[must_use]
    pub fn blocks_per_piece(&self) -> u32 {
        (self.piece_len / V2_BLOCK_LEN).max(1)
    }

    #[must_use]
    pub fn piece_granule(&self) -> u32 {
        self.blocks_per_piece().trailing_zeros()
    }

    #[must_use]
    pub fn layer_count(&self) -> u64 {
        let pl = u64::from(self.piece_len.max(1));
        self.file_len.div_ceil(pl)
    }

    pub fn from_parts(
        root: [u8; 32],
        layer_bytes: &[u8],
        file_len: u64,
        piece_len: u32,
    ) -> Result<MerkleFile, crate::BtError> {
        if !piece_len.is_power_of_two() || piece_len < V2_BLOCK_LEN {
            return Err(crate::BtError::Meta(
                "piece length 必须为 16KiB 及以上的 2 的幂".into(),
            ));
        }
        let layer = Self::split_layer(layer_bytes)?;
        let mf = MerkleFile {
            root,
            layer,
            file_len,
            piece_len,
        };
        if mf.layer.len() as u64 != mf.layer_count() {
            return Err(crate::BtError::Meta(
                "piece layers 条目数与文件 piece 数不一致".into(),
            ));
        }
        if mf.layer_count() > 0 {
            let rebuilt = mf.root_from_layer();
            if rebuilt != root {
                return Err(crate::BtError::Meta(
                    "piece layers 与文件 merkle 根不一致".into(),
                ));
            }
        }
        Ok(mf)
    }

    fn split_layer(layer_bytes: &[u8]) -> Result<Vec<[u8; 32]>, crate::BtError> {
        if layer_bytes.is_empty() || layer_bytes.len() % 32 != 0 {
            return Err(crate::BtError::Meta("piece layers 长度非 32 的倍数".into()));
        }
        Ok(layer_bytes
            .as_chunks::<32>()
            .0
            .iter()
            .map(|c| {
                let mut h = [0u8; 32];
                h.copy_from_slice(c);
                h
            })
            .collect())
    }

    fn root_from_layer(&self) -> [u8; 32] {
        let h = tree_height(self.n_blocks());
        let g = self.piece_granule();
        let mut cur = self.layer.clone();
        if h <= g {
            return fold_root(&cur);
        }
        let full_level = 1usize << (h - g);
        let m = self.layer_count() as usize;
        for _ in m..full_level {
            cur.push(zero_subtree(g));
        }
        while cur.len() > 1 {
            let mut next = Vec::with_capacity(cur.len() / 2);
            for pair in cur.chunks(2) {
                next.push(combine(&pair[0], &pair[1]));
            }
            cur = next;
        }
        cur[0]
    }

    #[must_use]
    pub fn n_blocks(&self) -> u64 {
        self.file_len.div_ceil(u64::from(V2_BLOCK_LEN))
    }

    pub fn verify_piece(&self, piece_index_in_file: u32, data: &[u8]) -> bool {
        if self.layer.is_empty() {
            return data.is_empty();
        }
        let n_blocks = self.n_blocks();
        let lo = u64::from(piece_index_in_file) * u64::from(self.blocks_per_piece());
        if lo >= n_blocks {
            return false;
        }
        let computed = self.piece_node_hash(piece_index_in_file, data);
        self.layer
            .get(piece_index_in_file as usize)
            .is_some_and(|expect| computed == *expect)
    }

    #[must_use]
    pub fn piece_node_hash(&self, _piece_index_in_file: u32, data: &[u8]) -> [u8; 32] {
        let real = data.len().div_ceil(V2_BLOCK_LEN as usize);
        let mut leaves: Vec<[u8; 32]> = Vec::with_capacity(real);
        for chunk in data.chunks(V2_BLOCK_LEN as usize) {
            leaves.push(leaf(chunk));
        }
        let h = tree_height(self.n_blocks());
        let g = self.piece_granule();
        if h <= g {
            return fold_root(&leaves);
        }
        let b_pow = self.blocks_per_piece() as usize;
        while leaves.len() < b_pow {
            leaves.push(ZERO_LEAF);
        }
        fold_root(&leaves)
    }

    #[must_use]
    pub fn file_piece_len(&self, piece_index_in_file: u32) -> u64 {
        let rel = u64::from(piece_index_in_file) * u64::from(self.piece_len);
        (self.file_len - rel.min(self.file_len)).min(u64::from(self.piece_len))
    }
}

#[must_use]
pub fn build_layer(file_data: &[u8], piece_len: u32) -> ([u8; 32], Vec<u8>) {
    let mut leaves: Vec<[u8; 32]> = Vec::new();
    for chunk in file_data.chunks(V2_BLOCK_LEN as usize) {
        leaves.push(leaf(chunk));
    }
    if leaves.is_empty() {
        leaves.push(ZERO_LEAF);
    }
    let n_blocks = leaves.len() as u64;
    let h = tree_height(n_blocks);
    let g = (piece_len / V2_BLOCK_LEN).max(1).trailing_zeros();
    let padded = next_pow2(n_blocks) as usize;
    while leaves.len() < padded {
        leaves.push(ZERO_LEAF);
    }
    let level_len = if h <= g { 1usize } else { 1usize << (h - g) };
    let level: Vec<[u8; 32]> = if h <= g {
        vec![fold_root(&leaves)]
    } else {
        let stride = 1usize << g;
        (0..level_len)
            .map(|i| fold_root(&leaves[i * stride..(i + 1) * stride]))
            .collect()
    };
    let m = if h <= g {
        1
    } else {
        (file_data.len() as u64).div_ceil(u64::from(piece_len)) as usize
    };
    let mut layer_bytes = Vec::with_capacity(m * 32);
    for node in level.iter().take(m) {
        layer_bytes.extend_from_slice(node);
    }
    let root = fold_root(&leaves);
    (root, layer_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data_of(len: usize, seed: u8) -> Vec<u8> {
        (0..len).map(|i| (i as u8).wrapping_add(seed)).collect()
    }

    #[test]
    fn single_block_file_root_is_leaf() {
        let d = data_of(100, 1);
        let l = leaf(&d);
        assert_eq!(fold_root(&[l]), l);
        assert_eq!(tree_height(1), 0);
    }

    #[test]
    fn fold_root_pads_with_zero_leaves() {
        let d = data_of(40000, 2);
        let leaves: Vec<[u8; 32]> = d.chunks(16384).map(leaf).collect();
        assert_eq!(leaves.len(), 3);
        let manual = combine(
            &combine(&leaves[0], &leaves[1]),
            &combine(&leaves[2], &ZERO_LEAF),
        );
        assert_eq!(fold_root(&leaves), manual);
    }

    #[test]
    fn zero_subtree_deterministic() {
        assert_eq!(zero_subtree(0), ZERO_LEAF);
        assert_eq!(zero_subtree(1), combine(&ZERO_LEAF, &ZERO_LEAF));
    }

    #[test]
    fn build_and_verify_16k_piece_round_trip() {
        let d = data_of(50000, 3);
        let (root, layer_bytes) = build_layer(&d, 16384);
        let mf = MerkleFile::from_parts(root, &layer_bytes, d.len() as u64, 16384).unwrap();
        for (p, chunk) in d.chunks(16384).enumerate() {
            assert!(mf.verify_piece(p as u32, chunk), "piece {p} 必须通过");
        }
        let mut bad = d.clone();
        bad[10] ^= 0xff;
        assert!(!mf.verify_piece(0, &bad[0..16384]));
        let mut bad2 = d.clone();
        bad2[20000] ^= 0xff;
        assert!(!mf.verify_piece(1, &bad2[16384..32768]));
        assert!(!mf.verify_piece(3, chunk_of(&d, 0)));
    }

    fn chunk_of(d: &[u8], p: usize) -> &[u8] {
        let lo = p * 16384;
        &d[lo..(lo + 16384).min(d.len())]
    }

    #[test]
    fn build_and_verify_128k_piece_round_trip() {
        let d = data_of(100000, 4);
        let (root, layer_bytes) = build_layer(&d, 128 * 1024);
        let mf = MerkleFile::from_parts(root, &layer_bytes, d.len() as u64, 128 * 1024).unwrap();
        assert_eq!(mf.layer.len(), 1, "100000B/128KiB = 1 piece");
        assert!(mf.verify_piece(0, &d));
        let mut bad = d.clone();
        bad[70000] ^= 1;
        assert!(!mf.verify_piece(0, &bad));
    }

    #[test]
    fn small_file_single_piece_layer_is_root() {
        let d = data_of(5, 5);
        let (root, layer_bytes) = build_layer(&d, 64 * 1024);
        let mf = MerkleFile::from_parts(root, &layer_bytes, d.len() as u64, 64 * 1024).unwrap();
        assert_eq!(layer_bytes.len(), 32);
        assert!(mf.verify_piece(0, &d));
        assert!(!mf.verify_piece(1, &d));
    }

    #[test]
    fn multi_piece_64k_with_zero_leaf_padding() {
        let d = data_of(100000, 6);
        let (root, layer_bytes) = build_layer(&d, 64 * 1024);
        let mf = MerkleFile::from_parts(root, &layer_bytes, d.len() as u64, 64 * 1024).unwrap();
        assert_eq!(mf.layer.len(), 2);
        for p in 0..2u32 {
            let lo = p as usize * 64 * 1024;
            let hi = ((p as usize + 1) * 64 * 1024).min(d.len());
            assert!(mf.verify_piece(p, &d[lo..hi]), "piece {p}");
        }
        assert!(!mf.verify_piece(2, &d[0..1024]));
        let mut bad = d.clone();
        bad[16390] ^= 1;
        assert!(!mf.verify_piece(0, &bad[0..64 * 1024]));
    }

    #[test]
    fn partial_last_piece_zero_leaf_padded() {
        let d = data_of(40000, 7);
        let (root, layer_bytes) = build_layer(&d, 64 * 1024);
        let mf = MerkleFile::from_parts(root, &layer_bytes, d.len() as u64, 64 * 1024).unwrap();
        assert!(mf.verify_piece(0, &d));
        assert_eq!(mf.file_piece_len(0), 40000);
    }

    #[test]
    fn layer_count_mismatch_rejected() {
        let d = data_of(100000, 8);
        let (root, layer_bytes) = build_layer(&d, 64 * 1024);
        assert!(
            MerkleFile::from_parts(root, &layer_bytes[..32], d.len() as u64, 64 * 1024).is_err()
        );
        assert!(MerkleFile::from_parts(root, &layer_bytes, 200000, 64 * 1024).is_err());
        let mut other_root = root;
        other_root[0] ^= 1;
        assert!(
            MerkleFile::from_parts(other_root, &layer_bytes, d.len() as u64, 64 * 1024).is_err()
        );
    }

    #[test]
    fn non_power_of_two_piece_len_rejected() {
        let d = data_of(10, 9);
        let (root, layer_bytes) = build_layer(&d, 16384);
        assert!(MerkleFile::from_parts(root, &layer_bytes, 10, 20000).is_err());
        assert!(MerkleFile::from_parts(root, &layer_bytes, 10, 8192).is_err());
    }

    #[test]
    fn boundary_block_edges() {
        let d = data_of(16384, 10);
        let (root, layer_bytes) = build_layer(&d, 16384);
        let mf = MerkleFile::from_parts(root, &layer_bytes, 16384, 16384).unwrap();
        assert!(mf.verify_piece(0, &d));
        let d2 = data_of(16385, 10);
        let (root2, layer2) = build_layer(&d2, 16384);
        let mf2 = MerkleFile::from_parts(root2, &layer2, 16385, 16384).unwrap();
        assert!(mf2.verify_piece(0, &d2[0..16384]));
        assert!(mf2.verify_piece(1, &d2[16384..]));
    }
}
