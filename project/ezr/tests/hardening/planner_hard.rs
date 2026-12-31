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

#[path = "../../src/engine/planner/mod.rs"]
mod planner;

use std::time::Duration;

use planner::{Claim, Planner, SavedSegment};

#[test]
fn worker_counts_exact_across_assign_claim_release_states() {
    let mut p = Planner::new(8192, 1024);
    p.set_preempt_after(Duration::from_millis(20));
    assert_eq!(p.active_workers(), 0);
    assert_eq!(p.receiving_workers(), 0);

    let a = p
        .assign(1, None)
        .expect("fresh planner hands out the whole file");
    assert_eq!(a.from, 0);
    assert_eq!(a.to, 8192);
    assert_eq!(a.preempted, None);
    assert_eq!(p.active_workers(), 1);
    assert_eq!(p.receiving_workers(), 0);

    assert!(matches!(p.claim(1, 0, 512), Claim::Granted(512)));
    assert_eq!(p.receiving_workers(), 1);

    let b = p
        .assign(2, None)
        .expect("fully held planner splits the largest unclaimed span");
    assert_eq!(b.from, 4096);
    assert_eq!(b.to, 8192);
    assert_eq!(p.active_workers(), 2);
    assert_eq!(p.receiving_workers(), 1);

    assert!(matches!(p.claim(2, 4096, 1024), Claim::Granted(1024)));
    assert_eq!(p.receiving_workers(), 2);

    p.release(1);
    assert_eq!(p.active_workers(), 1);
    assert_eq!(p.receiving_workers(), 1);

    p.release(2);
    assert_eq!(p.active_workers(), 0);
    assert_eq!(p.receiving_workers(), 0);
}

#[test]
fn assign_prefers_segment_whose_start_matches_after() {
    let mut p = Planner::resume(
        8192,
        1024,
        &[
            SavedSegment {
                start: 0,
                cursor: 512,
                end: 2048,
            },
            SavedSegment {
                start: 2048,
                cursor: 2048,
                end: 8192,
            },
        ],
    )
    .expect("contiguous saved segments");
    let a = p
        .assign(7, Some(2048))
        .expect("resume-after must pick the segment starting at 2048");
    assert_eq!(a.from, 2048);
    assert_eq!(a.to, 8192);
    assert_eq!(a.preempted, None);
}

#[test]
fn assign_refuses_completed_segment_matched_by_after() {
    let mut p = Planner::new(4096, 1024);
    let a = p.assign(1, None).expect("whole file to first worker");
    assert_eq!(a.from, 0);
    assert!(matches!(p.claim(1, 0, 4096), Claim::Granted(4096)));
    assert_eq!(p.commit(1, 4096), Some(4096));
    assert!(p.is_complete());
    assert_eq!(p.assign(2, Some(0)), None);
}

#[test]
fn assign_splits_when_half_equals_min_split() {
    let mut p = Planner::new(2048, 1024);
    let whole = p.assign(1, None).expect("whole file to first worker");
    assert_eq!(whole.from, 0);
    let split = p
        .assign(2, None)
        .expect("half == min_split is a legal split");
    assert_eq!(split.from, 1024);
    assert_eq!(split.to, 2048);
    assert_eq!(p.segments().len(), 2);
}

#[test]
fn claim_zero_len_keeps_segment_not_receiving() {
    let mut p = Planner::new(4096, 1024);
    let a = p.assign(1, None).expect("whole file to first worker");
    assert_eq!(a.from, 0);
    assert!(matches!(p.claim(1, 0, 0), Claim::Granted(0)));
    assert_eq!(p.receiving_workers(), 0);
}

#[test]
fn claim_granted_at_reserved_pos_and_lost_otherwise() {
    let mut p = Planner::new(4096, 1024);
    let a = p.assign(1, None).expect("whole file to first worker");
    assert_eq!(a.from, 0);
    assert!(matches!(p.claim(1, 0, 1024), Claim::Granted(1024)));
    assert!(matches!(p.claim(1, 0, 0), Claim::Lost));
    assert!(matches!(p.claim(1, 512, 1024), Claim::Lost));
    assert!(matches!(p.claim(9, 0, 1024), Claim::Lost));
    assert!(matches!(p.claim(1, 1024, 1024), Claim::Granted(1024)));
}

#[test]
fn absorb_next_false_when_no_next_or_next_holds_reserved_data() {
    let mut p = Planner::resume(
        2048,
        1024,
        &[
            SavedSegment {
                start: 0,
                cursor: 0,
                end: 1024,
            },
            SavedSegment {
                start: 1024,
                cursor: 1024,
                end: 2048,
            },
        ],
    )
    .expect("contiguous saved segments");
    assert!(p.assign(1, Some(0)).is_some());
    assert!(p.absorb_next(1), "untouched adjacent next is absorbable");
    assert_eq!(p.segments().len(), 1);
    assert!(!p.absorb_next(1), "no next segment must report false");

    let mut q = Planner::resume(
        3072,
        1024,
        &[
            SavedSegment {
                start: 0,
                cursor: 0,
                end: 1024,
            },
            SavedSegment {
                start: 1024,
                cursor: 1024,
                end: 2048,
            },
            SavedSegment {
                start: 2048,
                cursor: 2048,
                end: 3072,
            },
        ],
    )
    .expect("contiguous saved segments");
    assert!(q.assign(1, Some(0)).is_some());
    assert!(q.assign(2, Some(1024)).is_some());
    assert!(matches!(q.claim(2, 1024, 512), Claim::Granted(512)));
    assert!(
        !q.absorb_next(1),
        "next segment holding reserved data must not be absorbed"
    );
    assert_eq!(q.segments().len(), 3);
}

#[test]
fn ramp_preempt_after_respects_two_times_ttfb_with_floor() {
    let d = planner::ramp_preempt_after(Duration::from_millis(5));
    assert_eq!(d, Duration::from_millis(20));
    let d = planner::ramp_preempt_after(Duration::from_millis(50));
    assert_eq!(d, Duration::from_millis(100));
}

#[test]
fn initial_connections_bounds_and_monotone() {
    assert_eq!(planner::initial_connections(0, 8), 1);
    assert_eq!(planner::initial_connections(64 * 1024, 8), 1);
    assert_eq!(planner::initial_connections(640 * 1024, 8), 8);
    assert_eq!(planner::initial_connections(640 * 1024, 2), 2);
    assert_eq!(planner::initial_connections(u64::MAX, 8), 8);
}

#[test]
fn planner_resume_rejects_zero_width_saved_segment() {
    assert!(
        Planner::resume(
            8192,
            1024,
            &[
                SavedSegment {
                    start: 0,
                    cursor: 0,
                    end: 0,
                },
                SavedSegment {
                    start: 0,
                    cursor: 0,
                    end: 8192,
                },
            ],
        )
        .is_err(),
        "zero-width segment (end == start) in saved sidecar must be rejected"
    );
}
