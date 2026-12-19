use crate::metainfo::{MetaVersion, TorrentMeta};
use crate::model::BtFile;

fn pad_flags(files: &[BtFile], meta_flags: Option<&[bool]>) -> Vec<bool> {
    files
        .iter()
        .enumerate()
        .map(|(i, f)| {
            f.is_pad_file() || meta_flags.and_then(|m| m.get(i).copied()).unwrap_or(false)
        })
        .collect()
}

#[derive(Clone, Debug)]
pub struct PieceMap {
    pub piece_length: u32,
    pub files: Vec<BtFile>,
    file_offsets: Vec<u64>,
    covered: Vec<u32>,
    total_all: u64,
    v2: bool,
    pad: Vec<bool>,
}

impl PieceMap {
    #[must_use]
    pub fn new(files: &[BtFile], piece_length: u32) -> PieceMap {
        let mut file_offsets = Vec::with_capacity(files.len());
        let mut acc = 0u64;
        for f in files {
            file_offsets.push(acc);
            acc += f.size;
        }
        PieceMap {
            piece_length,
            files: files.to_vec(),
            file_offsets,
            covered: crate::model::covered_pieces_of(files, piece_length),
            total_all: acc,
            v2: false,
            pad: pad_flags(files, None),
        }
    }

    #[must_use]
    pub fn new_v2(files: &[BtFile], piece_length: u32) -> PieceMap {
        let pl = u64::from(piece_length).max(1);
        let mut file_offsets = Vec::with_capacity(files.len());
        let mut acc = 0u64;
        for f in files {
            file_offsets.push(acc);
            if f.size > 0 {
                acc = (acc + f.size).div_ceil(pl) * pl;
            }
        }
        PieceMap {
            piece_length,
            files: files.to_vec(),
            file_offsets,
            covered: crate::model::covered_pieces_of_v2(files, piece_length),
            total_all: acc,
            v2: true,
            pad: pad_flags(files, None),
        }
    }

    #[must_use]
    pub fn for_meta(files: &[BtFile], meta: &TorrentMeta) -> PieceMap {
        let pad = if files.len() == meta.files.len() {
            Some(
                files
                    .iter()
                    .zip(meta.files.iter())
                    .map(|(bf, mf)| bf.is_pad_file() || mf.is_pad_file())
                    .collect::<Vec<bool>>(),
            )
        } else {
            None
        };
        if meta.meta_version == MetaVersion::V2 {
            PieceMap::new_v2_with_pad(files, meta.piece_length, pad)
        } else {
            PieceMap::new_with_pad(files, meta.piece_length, pad)
        }
    }

    #[must_use]
    fn new_with_pad(files: &[BtFile], piece_length: u32, pad: Option<Vec<bool>>) -> PieceMap {
        let mut m = PieceMap::new(files, piece_length);
        if let Some(p) = pad {
            if p.len() == m.files.len() {
                m.pad = p;
            }
        }
        m
    }

    #[must_use]
    fn new_v2_with_pad(files: &[BtFile], piece_length: u32, pad: Option<Vec<bool>>) -> PieceMap {
        let mut m = PieceMap::new_v2(files, piece_length);
        if let Some(p) = pad {
            if p.len() == m.files.len() {
                m.pad = p;
            }
        }
        m
    }

    #[must_use]
    pub fn is_pad_file(&self, idx: usize) -> bool {
        self.pad.get(idx).copied().unwrap_or(false)
    }

    #[must_use]
    pub fn is_v2(&self) -> bool {
        self.v2
    }

    #[cfg(test)]
    #[must_use]
    pub fn file_offsets_abs(&self) -> &[u64] {
        &self.file_offsets
    }

    #[must_use]
    pub fn covered_pieces(&self) -> &[u32] {
        &self.covered
    }

    /// piece 是否在覆盖集内。covered 升序，二分查找：
    /// Bitfield/Have 高频路径禁止对 Vec 线性扫描（O(pieces²)）。
    #[must_use]
    pub fn covers(&self, piece: u32) -> bool {
        self.covered.binary_search(&piece).is_ok()
    }

    #[must_use]
    pub fn selected_total(&self) -> u64 {
        self.files
            .iter()
            .enumerate()
            .filter(|(i, f)| f.selected && !self.is_pad_file(*i))
            .map(|(_, f)| f.size)
            .sum()
    }

    #[cfg(test)]
    #[must_use]
    pub fn total_all(&self) -> u64 {
        self.total_all
    }

    #[must_use]
    pub fn num_pieces(&self) -> u32 {
        let pl = u64::from(self.piece_length).max(1);
        (self.total_all.div_ceil(pl).max(1)) as u32
    }

    #[must_use]
    pub fn piece_len(&self, piece: u32) -> u64 {
        let pl = u64::from(self.piece_length).max(1);
        let start = u64::from(piece) * pl;
        if self.v2 {
            let idx = self
                .file_offsets
                .partition_point(|&o| o <= start)
                .saturating_sub(1);
            if let Some(f) = self.files.get(idx) {
                if f.size > 0 {
                    let f_start = self.file_offsets[idx];
                    let f_end = f_start + f.size;
                    if start >= f_start && start < f_end {
                        return (f_end - start).min(pl);
                    }
                }
            }
            return 0;
        }
        (self.total_all - start).min(pl)
    }

    #[must_use]
    pub fn write_plan(&self, piece: u32) -> Vec<(usize, u64, u64, u64)> {
        let pl = u64::from(self.piece_length).max(1);
        let p_start = u64::from(piece) * pl;
        let p_end = p_start + self.piece_len(piece);
        let mut out = Vec::new();
        for (i, f) in self.files.iter().enumerate() {
            if !f.selected || f.size == 0 || self.is_pad_file(i) {
                continue;
            }
            let f_start = self.file_offsets[i];
            let f_end = f_start + f.size;
            let lo = p_start.max(f_start);
            let hi = p_end.min(f_end);
            if lo < hi {
                out.push((i, lo - f_start, lo - p_start, hi - lo));
            }
        }
        out
    }

    /// piece 内全部「非 pad 文件」段（piece 相对 (begin,len)，任意勾选态）。
    /// pad-only 块判定底座：块与所有 real 段都不相交 → 该块恒为零内容。
    #[must_use]
    pub fn real_file_spans(&self, piece: u32) -> Vec<(u64, u64)> {
        let pl = u64::from(self.piece_length).max(1);
        let p_start = u64::from(piece) * pl;
        let p_end = p_start + self.piece_len(piece);
        let mut out = Vec::new();
        for (i, f) in self.files.iter().enumerate() {
            if f.size == 0 || self.is_pad_file(i) {
                continue;
            }
            let f_start = self.file_offsets[i];
            let f_end = f_start + f.size;
            let lo = p_start.max(f_start);
            let hi = p_end.min(f_end);
            if lo < hi {
                out.push((lo - p_start, hi - lo));
            }
        }
        out
    }

    /// piece 的 pad-only 区间（piece 相对）：与全部 real 段都不相交的子区间。
    /// BEP-47：pad 区内容恒为零、不落盘、不申领不下载。
    #[must_use]
    pub fn pad_only_spans(&self, piece: u32) -> Vec<(u64, u64)> {
        let plen = self.piece_len(piece);
        let real = self.real_file_spans(piece);
        if real.is_empty() {
            return Vec::new();
        }
        let mut real = real;
        real.sort_by_key(|&(s, l)| (s, l));
        let mut out = Vec::new();
        let mut cursor = 0u64;
        for (s, l) in real {
            if s > cursor {
                out.push((cursor, s - cursor));
            }
            cursor = cursor.max(s + l);
        }
        if cursor < plen {
            out.push((cursor, plen - cursor));
        }
        out
    }

    /// piece 是否完全由 pad 区构成（v1/hybrid 布局）：恒为零内容、启动即预填
    /// done（verify_zero_piece 校验 v1 层哈希），不申领不落盘不上传读盘。
    #[must_use]
    pub fn is_pad_only(&self, piece: u32) -> bool {
        self.covers(piece) && self.real_file_spans(piece).is_empty()
    }

    /// 全部 pad-only piece（升序）。
    #[must_use]
    pub fn pad_only_pieces(&self) -> Vec<u32> {
        self.covered
            .iter()
            .copied()
            .filter(|&p| self.is_pad_only(p))
            .collect()
    }

    #[must_use]
    pub fn pieces_of_file(&self, file_idx: usize) -> (u32, u32) {
        let pl = u64::from(self.piece_length).max(1);
        let start = self.file_offsets.get(file_idx).copied().unwrap_or(0);
        let size = self.files.get(file_idx).map_or(0, |f| f.size);
        if size == 0 {
            return (0, 0);
        }
        let first = start / pl;
        let last = (start + size - 1) / pl;
        (first as u32, last as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bf(path: &str, size: u64, selected: bool) -> BtFile {
        BtFile {
            path: path.to_string(),
            size,
            selected,
        }
    }

    fn layout() -> Vec<BtFile> {
        vec![
            bf("t/f0", 100, true),
            bf("t/f1", 150, true),
            bf("t/f2", 50, false),
            bf("t/f3", 100, true),
        ]
    }

    #[test]
    fn covered_pieces_and_totals() {
        let m = PieceMap::new(&layout(), 100);
        assert_eq!(m.covered_pieces(), &[0, 1, 2, 3]);
        assert_eq!(m.selected_total(), 350);
        assert_eq!(m.total_all(), 400);
        assert_eq!(m.num_pieces(), 4);
    }

    #[test]
    fn unselected_middle_piece_excluded() {
        let files = vec![bf("a", 100, true), bf("b", 100, false), bf("c", 100, true)];
        let m = PieceMap::new(&files, 100);
        assert_eq!(m.covered_pieces(), &[0, 2]);
        assert!(m.write_plan(1).is_empty());
    }

    #[test]
    fn interleaved_metainfo_order_keeps_global_byte_layout() {
        let metainfo_order = [
            BtFile {
                path: "tor/a/x.txt".into(),
                size: 512,
                selected: true,
            },
            BtFile {
                path: "tor/b/y.bin".into(),
                size: 512,
                selected: true,
            },
            BtFile {
                path: "tor/a/z.txt".into(),
                size: 512,
                selected: true,
            },
        ];
        let m = PieceMap::new(&metainfo_order, 256);
        assert_eq!(
            m.num_pieces(),
            6,
            "交错目录布局下 3×512B/256B = 6 piece（树序重排会算出相同总数，但偏移不同）"
        );
        assert_eq!(m.write_plan(0), vec![(0, 0, 0, 256)]);
        assert_eq!(
            m.write_plan(2),
            vec![(1, 0, 0, 256)],
            "piece2 属于 metainfo 序第二个文件 b/y.bin（树序会把 a/z.txt 提前到该偏移）"
        );
        assert_eq!(
            m.write_plan(4),
            vec![(2, 0, 0, 256)],
            "piece4 属于 metainfo 序第三个文件 a/z.txt"
        );
        assert_eq!(m.pieces_of_file(0), (0, 1));
        assert_eq!(m.pieces_of_file(1), (2, 3));
        assert_eq!(m.pieces_of_file(2), (4, 5));
    }

    #[test]
    fn interleaved_partial_selection_matches_metainfo_layout() {
        let metainfo_order = [
            BtFile {
                path: "a/1.bin".into(),
                size: 300,
                selected: true,
            },
            BtFile {
                path: "b/2.bin".into(),
                size: 300,
                selected: false,
            },
            BtFile {
                path: "a/3.bin".into(),
                size: 300,
                selected: true,
            },
        ];
        let m = PieceMap::new(&metainfo_order, 128);
        let covered = m.covered_pieces();
        assert_eq!(
            covered,
            &[0, 1, 2, 4, 5, 6, 7],
            "未选 b/2.bin（字节区间 300..600）；piece2/4 因含已选文件边界段仍计入覆盖集"
        );
        assert_eq!(
            m.write_plan(2),
            vec![(0, 256, 0, 44)],
            "piece2 只写已选 a/1.bin 的 [256,300) 段"
        );
        assert_eq!(
            m.write_plan(4),
            vec![(2, 0, 88, 40)],
            "piece4 只写已选 a/3.bin 的 [600,640) 段"
        );
        assert_eq!(m.write_plan(3), Vec::new(), "piece3 全段属未选 b/2.bin");
    }

    #[test]
    fn write_plan_skips_unselected_bytes() {
        let m = PieceMap::new(&layout(), 100);
        let plan = m.write_plan(2);
        assert_eq!(plan, vec![(1, 100, 0, 50)], "未选文件不写入");
        assert_eq!(m.write_plan(3), vec![(3, 0, 0, 100)]);
    }

    #[test]
    fn last_piece_absorbs_remainder() {
        let m = PieceMap::new(&layout(), 100);
        assert_eq!(m.piece_len(3), 100);
        let files = vec![bf("a", 250, true)];
        let m2 = PieceMap::new(&files, 100);
        assert_eq!(m2.num_pieces(), 3);
        assert_eq!(m2.piece_len(2), 50);
    }

    #[test]
    fn selection_change_recompute() {
        let mut files = layout();
        let m = PieceMap::new(&files, 100);
        assert_eq!(m.covered_pieces(), &[0, 1, 2, 3]);
        files[1].selected = false;
        let m2 = PieceMap::new(&files, 100);
        assert_eq!(m2.covered_pieces(), &[0, 3]);
        assert_eq!(m2.selected_total(), 200);
    }

    #[test]
    fn pieces_of_file_range() {
        let m = PieceMap::new(&layout(), 100);
        assert_eq!(m.pieces_of_file(0), (0, 0));
        assert_eq!(m.pieces_of_file(1), (1, 2));
        assert_eq!(m.pieces_of_file(3), (3, 3));
    }

    fn vf(path: &str, size: u64, selected: bool) -> BtFile {
        bf(path, size, selected)
    }

    #[test]
    fn v2_layout_file_starts_aligned_gaps_excluded() {
        let files = vec![vf("t/a", 40000, true), vf("t/b", 300, true)];
        let m = PieceMap::new_v2(&files, 256);
        assert_eq!(
            m.num_pieces(),
            159,
            "a：0..=156（156 部分 64B）；b：157..=158（158 部分 44B）"
        );
        assert_eq!(
            m.file_offsets_abs(),
            &[0, 40192],
            "b 起点对齐到 157*256=40192"
        );
        assert_eq!(m.pieces_of_file(0), (0, 156));
        assert_eq!(m.pieces_of_file(1), (157, 158));
    }

    #[test]
    fn v2_gap_pieces_never_covered() {
        let files = vec![vf("t/a", 40000, true), vf("t/b", 300, false)];
        let m = PieceMap::new_v2(&files, 256);
        let covered = m.covered_pieces();
        assert!(
            !covered.contains(&157),
            "未选 b（piece 157）必须从覆盖集排除"
        );
        assert_eq!(covered.last().copied(), Some(156));
    }

    #[test]
    fn v2_piece_len_is_file_owned() {
        let files = vec![vf("t/a", 40000, true), vf("t/b", 300, true)];
        let m = PieceMap::new_v2(&files, 256);
        assert_eq!(m.piece_len(0), 256);
        assert_eq!(m.piece_len(156), 64, "文件尾 piece 部分（40000-39936）");
        assert_eq!(m.piece_len(157), 256);
        assert_eq!(m.piece_len(158), 44, "b 尾 piece 部分（300-256）");
        assert_eq!(m.piece_len(159), 0, "越界 piece 长度 0（不会被请求）");
    }

    #[test]
    fn v2_write_plan_targets_owning_file_only() {
        let files = vec![vf("t/a", 40000, true), vf("t/b", 300, true)];
        let m = PieceMap::new_v2(&files, 256);
        assert_eq!(m.write_plan(0), vec![(0, 0, 0, 256)]);
        assert_eq!(m.write_plan(156), vec![(0, 39936, 0, 64)]);
        assert_eq!(m.write_plan(157), vec![(1, 0, 0, 256)]);
        assert_eq!(m.write_plan(158), vec![(1, 256, 0, 44)]);
        assert_eq!(m.write_plan(159), Vec::new());
    }

    #[test]
    fn v2_partial_selection_excludes_unselected_ranges() {
        let files = vec![vf("t/a", 40000, true), vf("t/b", 300, false)];
        let m = PieceMap::new_v2(&files, 256);
        assert_eq!(m.covered_pieces().last().copied(), Some(156));
        assert_eq!(m.write_plan(157), Vec::new(), "未选文件 piece 无写入计划");
        assert_eq!(m.selected_total(), 40000);
    }

    #[test]
    fn v2_for_meta_dispatches_by_meta_version() {
        let files = vec![vf("t/a", 40000, true)];
        let (root, layer_bytes) = crate::merkle::build_layer(&[0u8; 40000], 16384);
        let fx = v2_test_meta(root, layer_bytes, 16384);
        let pm = PieceMap::for_meta(&files, &fx);
        assert!(pm.is_v2());
        let m1 = v1_test_meta();
        assert!(!PieceMap::for_meta(&files, &m1).is_v2());
    }

    fn v1_test_meta() -> crate::metainfo::TorrentMeta {
        use std::collections::BTreeMap;

        use crate::bencode::{encode, BValue};
        use crate::metainfo::TorrentMeta;
        let info = BValue::Dict(
            [
                ("length".to_string(), BValue::Int(1)),
                ("name".to_string(), BValue::Bytes(b"t".to_vec())),
                ("piece length".to_string(), BValue::Int(256)),
                ("pieces".to_string(), BValue::Bytes(vec![0u8; 20])),
            ]
            .into_iter()
            .map(|(k, v)| (k.into_bytes(), v))
            .collect(),
        );
        let root_d = BValue::Dict(
            [("info".to_string(), info)]
                .into_iter()
                .map(|(k, v)| (k.into_bytes(), v))
                .collect::<BTreeMap<Vec<u8>, BValue>>(),
        );
        TorrentMeta::parse(&encode(&root_d)).unwrap()
    }

    fn v2_test_meta(
        root: [u8; 32],
        layer_bytes: Vec<u8>,
        piece_len: u32,
    ) -> crate::metainfo::TorrentMeta {
        use std::collections::BTreeMap;

        use crate::bencode::{encode, BValue};
        use crate::metainfo::TorrentMeta;
        let mut inner = vec![
            ("length".to_string(), BValue::Int(40000)),
            ("pieces root".to_string(), BValue::Bytes(root.to_vec())),
        ];
        let file = BValue::Dict(inner.drain(..).map(|(k, v)| (k.into_bytes(), v)).collect());
        let leaf = BValue::Dict(vec![(Vec::new(), file)].into_iter().collect());
        let tree = BValue::Dict(vec![(b"a".to_vec(), leaf)].into_iter().collect());
        let info = BValue::Dict(
            [
                ("file tree".to_string(), tree),
                ("meta version".to_string(), BValue::Int(2)),
                ("name".to_string(), BValue::Bytes(b"t".to_vec())),
                (
                    "piece length".to_string(),
                    BValue::Int(i64::from(piece_len)),
                ),
            ]
            .into_iter()
            .map(|(k, v)| (k.into_bytes(), v))
            .collect(),
        );
        let mut layers = BTreeMap::new();
        layers.insert(root, layer_bytes);
        let layers_bv = BValue::Dict(
            layers
                .iter()
                .map(|(k, v)| (k.to_vec(), BValue::Bytes(v.clone())))
                .collect(),
        );
        let root_d = BValue::Dict(
            [
                ("info".to_string(), info),
                ("piece layers".to_string(), layers_bv),
            ]
            .into_iter()
            .map(|(k, v)| (k.into_bytes(), v))
            .collect(),
        );
        TorrentMeta::parse(&encode(&root_d)).unwrap()
    }
}
