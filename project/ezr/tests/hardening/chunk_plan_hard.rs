#![allow(missing_docs)]
#![allow(clippy::multiple_crate_versions)]
#![allow(clippy::pedantic)]
#![allow(clippy::nursery)]
#![allow(
    clippy::cognitive_complexity,
    clippy::too_many_lines,
    clippy::too_many_arguments
)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]
#![allow(dead_code)]
#![allow(clippy::duplicate_mod)]
#![allow(unused_imports)]
#[path = "../../src/model/chunk/plan.rs"]
mod plan;

use plan::{fmt_block_size, http_chunk_done, http_chunk_state, PieceState};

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
