pub const BT_CHUNK_SIZE: u64 = 256 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PieceState {
    Empty,
    Done,
    Partial,
    Active,
}

fn fmt_named_sizes(bytes: u64) -> Option<String> {
    const MB: u64 = 1024 * 1024;
    if bytes == MB {
        return Some("1 MB".to_string());
    }
    if bytes == BT_CHUNK_SIZE {
        return Some("256 KB".to_string());
    }
    None
}

fn fmt_multiple_unit(bytes: u64, unit: u64, suffix: &str) -> Option<String> {
    if bytes >= unit && bytes.is_multiple_of(unit) {
        Some(format!("{} {}", bytes / unit, suffix))
    } else {
        None
    }
}

#[must_use]
pub fn fmt_block_size(bytes: u64) -> String {
    if let Some(s) = fmt_named_sizes(bytes) {
        return s;
    }
    if let Some(s) = fmt_multiple_unit(bytes, 1024 * 1024, "MB") {
        return s;
    }
    if let Some(s) = fmt_multiple_unit(bytes, 1024, "KB") {
        return s;
    }
    format!("{bytes} B")
}

#[must_use]
pub fn fmt_min_split_label(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * 1024;
    const GIB: u64 = 1024 * 1024 * 1024;
    if bytes >= GIB {
        format!("{:.2} GiB", bytes as f64 / GIB as f64)
    } else if bytes >= MIB {
        format!("{:.2} MiB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{} KiB", bytes / KIB)
    } else {
        format!("{bytes} B")
    }
}

#[must_use]
pub fn chunk_total(total: u64, piece: u64) -> u32 {
    if total == 0 || piece == 0 {
        0
    } else {
        u32::try_from(total.div_ceil(piece)).unwrap_or(u32::MAX)
    }
}

fn http_committed_union(segs: &[(u64, u64, u64)]) -> Vec<(u64, u64)> {
    let mut parts: Vec<(u64, u64)> = segs
        .iter()
        .filter_map(|&(start, cursor, reserved)| {
            let cursor = cursor.clamp(start, reserved);
            (cursor > start).then_some((start, cursor))
        })
        .collect();
    parts.sort_unstable();
    let mut merged: Vec<(u64, u64)> = Vec::with_capacity(parts.len());
    for (lo, hi) in parts {
        match merged.last_mut() {
            Some(last) if last.1 >= lo => last.1 = last.1.max(hi),
            _ => merged.push((lo, hi)),
        }
    }
    merged
}

fn http_block_covered(merged: &[(u64, u64)], total: u64, k: u64, cb: u64) -> bool {
    let a = k * cb;
    let b = (a + cb).min(total);
    if b <= a {
        return false;
    }
    merged.iter().any(|&(lo, hi)| lo <= a && hi >= b)
}

fn chunk_bounds(total: u64, k: u64, cb: u64) -> Option<(u64, u64)> {
    let a = k * cb;
    let b = (a + cb).min(total);
    if b <= a {
        return None;
    }
    Some((a, b))
}

fn seg_progress(segs: &[(u64, u64, u64)], a: u64, b: u64, cb: u64, k: u64) -> (u64, bool) {
    let mut done = 0u64;
    let mut inflight = false;
    for &(start, cursor, reserved) in segs {
        let cursor = cursor.clamp(start, reserved);
        let dhi = cursor.min(b);
        let dlo = start.max(a);
        if dhi > dlo {
            done += dhi - dlo;
        }
        if !inflight && reserved > cursor && cursor / cb == k {
            inflight = true;
        }
    }
    (done, inflight)
}

#[must_use]
pub fn http_chunk_state(
    segs: &[(u64, u64, u64)],
    total: u64,
    downloading: bool,
    k: u64,
    cb: u64,
) -> PieceState {
    let Some((a, b)) = chunk_bounds(total, k, cb) else {
        return PieceState::Empty;
    };
    let (done, inflight) = seg_progress(segs, a, b, cb, k);
    if done >= b - a {
        PieceState::Done
    } else if inflight && downloading {
        PieceState::Active
    } else if done > 0 {
        PieceState::Partial
    } else {
        PieceState::Empty
    }
}

#[must_use]
pub fn http_chunk_done(segs: &[(u64, u64, u64)], total: u64, cb: u64) -> u64 {
    let merged = http_committed_union(segs);
    let y = u64::from(chunk_total(total, cb));
    (0..y)
        .filter(|&k| http_block_covered(&merged, total, k, cb))
        .count() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    const CB: u64 = 1_000_000;

    #[test]
    fn fmt_min_split_label_binary_shapes() {
        assert_eq!(fmt_min_split_label(1024 * 1024), "1.00 MiB", "D105②");
        assert_eq!(fmt_min_split_label(2 * 1024 * 1024), "2.00 MiB");
        assert_eq!(
            fmt_min_split_label(1536 * 1024),
            "1.50 MiB",
            "MiB 段两位小数"
        );
        assert_eq!(fmt_min_split_label(512 * 1024), "512 KiB", "KiB 段整数");
        assert_eq!(fmt_min_split_label(12 * 1024), "12 KiB");
        assert_eq!(fmt_min_split_label(1024 * 1024 * 1024), "1.00 GiB");
        assert_eq!(fmt_min_split_label(500), "500 B");
        assert_eq!(fmt_min_split_label(0), "0 B");
    }

    #[test]
    fn chunk_total_shapes() {
        assert_eq!(chunk_total(0, CB), 0);
        assert_eq!(chunk_total(1_000, 0), 0);
        assert_eq!(chunk_total(CB, CB), 1);
        assert_eq!(chunk_total(CB + 1, CB), 2, "末块零头收口 ⌈size/分块⌉");
        assert_eq!(chunk_total(2_500_000, CB), 3);
    }

    #[test]
    fn chunk_state_four_arms_and_frontier_anchor() {
        let total = 4 * CB;
        let segs = vec![
            (0, CB, CB),
            (CB, CB + 500_000, 2 * CB),
            (2 * CB, 2 * CB, 2 * CB),
        ];
        assert_eq!(
            http_chunk_state(&segs, total, true, 0, CB),
            PieceState::Done,
            "整块落盘 🟩"
        );
        assert_eq!(
            http_chunk_state(&segs, total, true, 1, CB),
            PieceState::Active,
            "前沿块在传 🟦（含落盘前缀，🟦 优先）"
        );
        assert_eq!(
            http_chunk_state(&segs, total, true, 2, CB),
            PieceState::Empty,
            "已收口段不亮 🟦"
        );
        assert_eq!(
            http_chunk_state(&segs, total, true, 3, CB),
            PieceState::Empty,
            "末块无覆盖 ⬜"
        );
        assert_eq!(
            http_chunk_state(&segs, total, false, 1, CB),
            PieceState::Partial,
            "非下载中在传不计 → 🟨"
        );
    }

    #[test]
    fn chunk_state_claim_straddle_lights_frontier_block_only() {
        let total = 4 * CB;
        let segs = vec![(0, CB - 1_000, CB + 200_000)];
        assert_eq!(
            http_chunk_state(&segs, total, true, 0, CB),
            PieceState::Active,
            "cursor 所在块 = 写前沿块 🟦"
        );
        assert_eq!(
            http_chunk_state(&segs, total, true, 1, CB),
            PieceState::Empty,
            "认领跨块尾不点亮下一块（每连接至多前沿 1 块，D106）"
        );
    }

    #[test]
    fn chunk_done_counts_covered_blocks_same_source() {
        let total = 4 * CB;
        assert_eq!(http_chunk_done(&[(0, total, total)], total, CB), 4);
        assert_eq!(http_chunk_done(&[(0, 0, 0)], total, CB), 0);
        let cross = vec![
            (0, CB + 600_000, CB + 600_000),
            (CB + 600_000, 2 * CB, 2 * CB),
        ];
        assert_eq!(
            http_chunk_done(&cross, total, CB),
            2,
            "跨段零头满块计入（Σ⌊…⌋ 逐段下取整判废，D107）"
        );
        assert_eq!(
            http_chunk_done(&[(0, 2 * CB + 500_000, 2 * CB + 500_000)], total, CB),
            2,
            "末块零头未收口不计"
        );
    }

    #[test]
    fn fmt_block_size_generic_mb_and_state_guard_beyond_total() {
        assert_eq!(fmt_block_size(3 << 20), "3 MB");
        assert_eq!(
            http_chunk_state(&[], 1024, true, 2, 512),
            PieceState::Empty,
            "k 超出总长 → Empty"
        );
    }

    #[test]
    fn fmt_block_size_zero_and_boundary_shapes() {
        assert_eq!(fmt_block_size(0), "0 B");
        assert_eq!(fmt_block_size(1280), "1280 B");
        assert_eq!(fmt_block_size(1536), "1536 B");
        assert_eq!(fmt_block_size(2048), "2 KB");
        assert_eq!(fmt_block_size(262_144), "256 KB");
        assert_eq!(fmt_block_size(1024 * 1024), "1 MB");
        assert_eq!(fmt_block_size(2 * 1024 * 1024), "2 MB");
    }

    #[test]
    fn http_chunk_done_disjoint_ranges_do_not_merge_across_gaps() {
        let cb = 1_000_000u64;
        let segs = vec![(0, 500_000, 500_000), (1_500_000, 2_000_000, 2_000_000)];
        assert_eq!(
            http_chunk_done(&segs, 2_000_000, cb),
            0,
            "两个互不相邻的半块不得借空隙并成整块"
        );
        let contiguous = vec![(0, 1_000_000, 1_000_000), (1_000_000, 2_000_000, 2_000_000)];
        assert_eq!(http_chunk_done(&contiguous, 2_000_000, cb), 2);
    }

    #[test]
    fn http_chunk_state_inflight_requires_unclaimed_tail() {
        let cb = 4u64;
        let fully_claimed = vec![(0, 4, 4)];
        assert_eq!(
            http_chunk_state(&fully_claimed, 8, true, 1, cb),
            PieceState::Empty,
            "reserved == cursor 的段不再在传"
        );
        let with_tail = vec![(0, 4, 6)];
        assert_eq!(
            http_chunk_state(&with_tail, 8, true, 1, cb),
            PieceState::Active
        );
    }
}
