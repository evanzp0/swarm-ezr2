use proptest::prelude::*;

use super::*;

const MB: u64 = 1 << 20;

fn check_invariants(p: &Planner) {
    let mut expect = 0;
    let mut workers = std::collections::HashSet::new();
    for s in p.segments() {
        assert_eq!(s.start, expect, "segments contiguous: {:?}", p.segments());
        assert!(
            s.start <= s.cursor && s.cursor <= s.reserved && s.reserved <= s.end,
            "{s:?}"
        );
        assert!(s.start < s.end, "no empty segments: {s:?}");
        assert_eq!(
            s.start % p.min_split,
            0,
            "段起点 = min_split 倍数（D101，split 是唯一段内边界创建点）"
        );
        if let Some(w) = s.worker {
            assert!(workers.insert(w), "worker {w} holds two segments");
        }
        expect = s.end;
    }
    assert_eq!(expect, p.size());
}

#[test]
fn first_worker_gets_whole_file_second_splits_in_half() {
    let mut p = Planner::new(100 * MB, MB);
    assert_eq!(
        p.assign(0, None),
        Some(Assignment {
            from: 0,
            to: 100 * MB,
            written: 0,
            preempted: None
        })
    );
    assert_eq!(
        p.assign(1, None),
        Some(Assignment {
            from: 50 * MB,
            to: 100 * MB,
            written: 0,
            preempted: None
        })
    );
    assert_eq!(p.segments()[0].end, 50 * MB);
    check_invariants(&p);
}

#[test]
fn reassigned_segment_reports_the_bytes_already_written() {
    let mut p = Planner::new(10 * MB, MB);
    p.assign(0, None).unwrap();
    assert_eq!(p.claim(0, 0, 3 * MB), Claim::Granted(3 * MB));
    assert_eq!(p.commit(0, 3 * MB), None);
    p.release(0);
    let a = p.assign(0, None).unwrap();
    assert_eq!(
        (a.from, a.written),
        (3 * MB, 3 * MB),
        "resume point and data before it"
    );
    check_invariants(&p);
}

#[test]
fn ramp_up_always_halves_the_largest() {
    let mut p = Planner::new(64 * MB, MB);
    for w in 0..8 {
        p.assign(w, None).unwrap();
        check_invariants(&p);
    }
    let starts: Vec<u64> = p.segments().iter().map(|s| s.start / MB).collect();
    assert_eq!(starts, vec![0, 8, 16, 24, 32, 40, 48, 56]);
}

#[test]
fn finished_worker_takes_over_next_segment_not_yet_receiving() {
    let mut p = Planner::new(10 * MB, MB);
    p.assign(0, None).unwrap();
    let a1 = p.assign(1, None).unwrap();
    assert_eq!(p.claim(0, 0, 5 * MB), Claim::Granted(5 * MB));
    assert_eq!(
        p.commit(0, 5 * MB),
        Some(5 * MB),
        "worker 0 reached the boundary"
    );

    let a = p.assign(0, Some(5 * MB)).unwrap();
    assert_eq!(
        a,
        Assignment {
            from: a1.from,
            to: a1.to,
            written: 0,
            preempted: Some(1)
        }
    );
    assert_eq!(
        p.claim(1, a1.from, 1),
        Claim::Lost,
        "preempted worker must re-ask"
    );
    check_invariants(&p);
}

#[test]
fn a_request_still_on_its_way_is_not_taken_over() {
    let grace = Duration::from_millis(60);
    fn setup() -> Planner {
        let mut p = Planner::new(10 * MB, MB);
        p.set_preempt_after(Duration::from_millis(60));
        p.assign(0, None).unwrap();
        p.assign(1, None).unwrap();
        assert_eq!(p.claim(0, 0, 5 * MB), Claim::Granted(5 * MB));
        assert_eq!(p.commit(0, 5 * MB), Some(5 * MB));
        p
    }
    let mut p = setup();
    let a = p.assign(0, Some(5 * MB)).unwrap();
    assert_eq!(a.preempted, None, "worker 1 only just got its segment");
    check_invariants(&p);
    let mut p = setup();
    std::thread::sleep(grace + Duration::from_millis(10));
    let a = p.assign(0, Some(5 * MB)).unwrap();
    assert_eq!(a.preempted, Some(1));
    check_invariants(&p);
}

#[test]
fn finished_worker_splits_largest_when_next_already_receiving() {
    let mut p = Planner::new(10 * MB, MB);
    p.assign(0, None).unwrap();
    p.assign(1, None).unwrap();
    assert_eq!(p.claim(1, 5 * MB, 1024), Claim::Granted(1024));
    p.claim(0, 0, 5 * MB);
    p.commit(0, 5 * MB);

    let a = p.assign(0, Some(5 * MB)).unwrap();
    assert_eq!(a.preempted, None);
    assert!(
        a.from > 5 * MB + 1024 && a.to == 10 * MB,
        "split worker 1's remainder: {a:?}"
    );
    check_invariants(&p);
}

#[test]
fn no_split_below_min_split() {
    let mut p = Planner::new(MB, MB);
    assert!(p.assign(0, None).is_some());
    assert_eq!(p.assign(1, None), None, "halves would be < min_split");
}

#[test]
fn split_shortens_the_owner_who_then_finishes_early() {
    let mut p = Planner::new(8 * MB, MB);
    p.assign(0, None).unwrap();
    assert_eq!(p.claim(0, 0, MB), Claim::Granted(MB));
    let a = p.assign(1, None).unwrap();
    assert_eq!(
        a.from,
        4 * MB,
        "半分点 4.5 MB 向下对齐到 min_split 倍数（D101，4096 对齐退役）"
    );
    p.commit(0, MB);
    assert_eq!(p.claim(0, MB, 100 * MB), Claim::Granted(a.from - MB));
    assert_eq!(p.commit(0, a.from), Some(a.from));
    check_invariants(&p);
}

#[test]
fn split_aligns_up_when_down_align_cuts_front_below_min_split() {
    let mut p = Planner::new(3 * MB, MB);
    p.assign(0, None).unwrap();
    assert_eq!(p.claim(0, 0, 900_000), Claim::Granted(900_000));
    let a = p.assign(1, None).unwrap();
    assert_eq!(
        a.from,
        2 * MB,
        "下对齐点 1 MB 使前半未认领 0.1 MB < min_split → 上对齐一档 2 MB（后半恰 1 MB，D101）"
    );
    check_invariants(&p);
}

#[test]
fn no_split_when_up_align_breaks_back_min_split() {
    let mut p = Planner::new(2_900_000, 1_000_000);
    p.assign(0, None).unwrap();
    assert_eq!(p.claim(0, 0, 900_000), Claim::Granted(900_000));
    assert_eq!(
        p.assign(1, None),
        None,
        "下对齐前半不足且上对齐后半不足 → 不切分（worker 收尾退出，D101）"
    );
    check_invariants(&p);
}

#[test]
fn segment_starts_stay_min_split_multiples() {
    let mut p = Planner::new(10 * MB, MB);
    p.assign(0, None).unwrap();
    p.assign(1, None).unwrap();
    assert_eq!(p.claim(0, 0, 3 * MB), Claim::Granted(3 * MB));
    p.commit(0, 2 * MB);
    p.assign(2, None).unwrap();
    p.release(1);
    for s in p.segments() {
        assert_eq!(s.start % MB, 0, "段起点 = min_split 倍数（D101 不变量）");
    }
    check_invariants(&p);
}

#[test]
fn release_drops_uncommitted_claims() {
    let mut p = Planner::new(4 * MB, MB);
    p.assign(0, None).unwrap();
    p.claim(0, 0, 3000);
    p.commit(0, 1000);
    p.release(0);
    assert_eq!(p.segments()[0].reserved, 1000);
    assert_eq!(
        p.assign(7, None).unwrap().from,
        1000,
        "resumes from the committed cursor"
    );
}

#[test]
fn save_resume_round_trip() {
    let mut p = Planner::new(16 * MB, MB);
    p.assign(0, None).unwrap();
    p.assign(1, None).unwrap();
    p.claim(0, 0, 3 * MB);
    p.commit(0, 2 * MB);
    let saved = p.save();
    let mut r = Planner::resume(16 * MB, MB, &saved).unwrap();
    assert_eq!(r.downloaded(), 2 * MB);
    assert_eq!(r.active_workers(), 0);
    assert_eq!(r.assign(5, None).unwrap().from, 2 * MB);
    check_invariants(&r);
}

#[test]
fn resume_rejects_bad_state() {
    let s = |start, cursor, end| SavedSegment { start, cursor, end };
    assert!(Planner::resume(10, 1, &[s(0, 0, 5)]).is_err(), "short");
    assert!(
        Planner::resume(10, 1, &[s(0, 0, 5), s(6, 6, 10)]).is_err(),
        "gap"
    );
    assert!(
        Planner::resume(10, 1, &[s(0, 6, 5), s(5, 5, 10)]).is_err(),
        "cursor past end"
    );
    assert!(Planner::resume(10, 1, &[s(0, 0, 10)]).is_ok());
    assert!(Planner::resume(0, 1, &[]).is_ok());
}

#[test]
fn make_single_returns_the_file_to_the_first_connection() {
    let mut p = Planner::new(8 * MB, MB);
    p.assign(0, None).unwrap();
    p.assign(1, None).unwrap();
    p.claim(0, 0, MB);
    assert!(p.make_single(0));
    assert_eq!(p.segments().len(), 1);
    assert_eq!(p.segments()[0].end, 8 * MB);
    assert_eq!(p.claim(1, 4 * MB, 1), Claim::Lost);
    assert_eq!(p.assign(2, None), None, "no more splitting");
    assert_eq!(p.claim(0, MB, 7 * MB), Claim::Granted(7 * MB));
    check_invariants(&p);
}

#[test]
fn make_single_refuses_when_others_have_data() {
    let mut p = Planner::new(8 * MB, MB);
    p.assign(0, None).unwrap();
    p.assign(1, None).unwrap();
    p.claim(1, 4 * MB, 10);
    p.commit(1, 4 * MB + 10);
    assert!(!p.make_single(0));
    assert!(!p.make_single(1), "worker 1 doesn't own byte 0");
}

#[test]
fn the_probe_takes_over_the_split_off_segments_nothing_arrived_for() {
    let mut p = Planner::new(8 * MB, MB);
    p.assign(0, None).unwrap();
    p.assign(1, None).unwrap();
    p.assign(2, None).unwrap();
    p.release(1);
    p.release(2);
    assert!(p.holds(0) && !p.holds(1));
    let end0 = p.segments()[0].end;
    assert_eq!(p.claim(0, 0, end0), Claim::Granted(end0));
    assert_eq!(p.room(0, end0), Some(0));
    while p.absorb_next(0) {
        check_invariants(&p);
    }
    assert_eq!(p.segments().len(), 1);
    assert_eq!(p.room(0, end0), Some(8 * MB - end0));
    assert_eq!(p.claim(0, end0, 8 * MB), Claim::Granted(8 * MB - end0));
    assert_eq!(p.commit(0, 8 * MB), Some(8 * MB));
    assert!(p.is_complete());
}

#[test]
fn a_segment_with_data_is_not_taken_over() {
    let mut p = Planner::new(8 * MB, MB);
    p.assign(0, None).unwrap();
    p.assign(1, None).unwrap();
    assert_eq!(p.claim(1, 4 * MB, 10), Claim::Granted(10));
    assert!(!p.absorb_next(0), "connection 1 is receiving it");
    assert_eq!(p.claim(1, 4 * MB + 10, 10), Claim::Granted(10));
    assert!(!p.absorb_next(1), "the last segment has nothing after it");
    assert!(!p.absorb_next(7), "no segment");
    check_invariants(&p);
}

#[test]
fn room_shrinks_when_split() {
    let mut p = Planner::new(8 * MB, MB);
    p.assign(0, None).unwrap();
    assert_eq!(p.room(0, MB), Some(7 * MB));
    let a = p.assign(1, None).unwrap();
    assert_eq!(p.room(0, MB), Some(a.from - MB));
    assert_eq!(p.room(0, a.from + 5), Some(0));
    assert_eq!(p.room(9, 0), None);
}

#[test]
fn empty_file_is_complete() {
    let mut p = Planner::new(0, 1);
    assert!(p.is_complete());
    assert_eq!(p.assign(0, None), None);
}

#[test]
fn ramp_starts_one_connection_per_initial_piece() {
    assert_eq!(initial_connections(0, 8), 1);
    assert_eq!(initial_connections(64 * 1024, 8), 1);
    assert_eq!(initial_connections(64 * 1024 + 1, 8), 2);
    assert_eq!(initial_connections(8 * 1024 * 1024, 8), 8);
    assert_eq!(initial_connections(u64::from(u32::MAX), 8), 8);
    assert_eq!(initial_connections(8 * 1024 * 1024, 0), 1);
}

#[test]
fn ramp_preempt_after_doubles_ttfb_with_floor() {
    assert_eq!(ramp_preempt_after(Duration::from_millis(5)), PREEMPT_MIN);
    assert_eq!(
        ramp_preempt_after(Duration::from_millis(15)),
        Duration::from_millis(30)
    );
    assert_eq!(ramp_preempt_after(Duration::ZERO), PREEMPT_MIN);
}

#[test]
fn can_grow_mirrors_assign_appetite() {
    let mut p = Planner::new(100 * MB, MB);
    assert!(p.can_grow(), "无主整段可领");
    p.assign(1, None).unwrap();
    assert!(p.can_grow(), "整段在手仍可对半切");
    p.claim(1, 0, u64::from(u32::MAX));
    p.commit(1, 100 * MB);
    assert!(!p.can_grow(), "全部提交后无可派工作");
    assert_eq!(p.assign(2, None), None, "与 can_grow 同步收口");

    let mut q = Planner::new(3 * MB, MB);
    q.assign(1, None).unwrap();
    assert!(q.assign(2, None).is_some());
    assert!(q.assign(3, None).is_some());
    assert_eq!(q.assign(4, None), None, "每半不足 min_split 后拒绝切分");
    assert!(!q.can_grow(), "满持且不可切 = 不可增员");
    check_invariants(&q);

    let mut s = Planner::new(100 * MB, MB);
    s.assign(1, None).unwrap();
    assert!(s.make_single(1));
    assert!(!s.can_grow(), "单流模式禁切禁增员");

    let saved = vec![
        SavedSegment {
            start: 0,
            cursor: MB,
            end: 50 * MB,
        },
        SavedSegment {
            start: 50 * MB,
            cursor: 50 * MB,
            end: 100 * MB,
        },
    ];
    let r = Planner::resume(100 * MB, MB, &saved).unwrap();
    assert!(r.can_grow(), "恢复后的无主段可领");
}

#[derive(Clone, Debug)]
enum Op {
    Assign(u32),
    Claim(u32, u64),
    Commit(u32),
    Release(u32),
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        (0..8u32).prop_map(Op::Assign),
        (0..8u32, 1..5000u64).prop_map(|(w, n)| Op::Claim(w, n)),
        (0..8u32).prop_map(Op::Commit),
        (0..8u32).prop_map(Op::Release),
    ]
}

#[derive(Default, Clone)]
struct Sim {
    pos: Option<u64>,
    pending: Option<(u64, u64)>,
    after: Option<u64>,
}

struct World {
    p: Planner,
    written: Vec<bool>,
    w: Vec<Sim>,
}

impl World {
    fn write(&mut self, from: u64, n: u64) {
        for b in from..from + n {
            assert!(!self.written[b as usize], "byte {b} written twice");
            self.written[b as usize] = true;
        }
    }

    fn commit(&mut self, w: u32) {
        let s = &mut self.w[w as usize];
        if let Some((pos, n)) = s.pending.take() {
            s.pos = Some(pos + n);
            if let Some(end) = self.p.commit(w, pos + n) {
                s.after = Some(end);
                s.pos = None;
            }
        }
    }

    fn apply(&mut self, op: &Op) {
        match *op {
            Op::Assign(w) => {
                self.commit(w);
                let after = self.w[w as usize].after.take();
                self.w[w as usize].pos = self.p.assign(w, after).map(|a| a.from);
            }
            Op::Claim(w, n) => {
                let s = self.w[w as usize].clone();
                if let (Some(pos), None) = (s.pos, s.pending) {
                    match self.p.claim(w, pos, n) {
                        Claim::Granted(k) => {
                            self.write(pos, k);
                            self.w[w as usize].pending = Some((pos, k));
                        }
                        Claim::Lost => self.w[w as usize].pos = None,
                    }
                }
            }
            Op::Commit(w) => self.commit(w),
            Op::Release(w) => {
                if let Some((pos, n)) = self.w[w as usize].pending.take() {
                    for b in pos..pos + n {
                        self.written[b as usize] = false;
                    }
                }
                self.p.release(w);
                self.w[w as usize] = Sim::default();
            }
        }
        check_invariants(&self.p);
    }

    fn finish(&mut self) {
        for _ in 0..100_000 {
            if self.p.is_complete() {
                break;
            }
            for w in 0..8u32 {
                self.commit(w);
                if self.w[w as usize].pos.is_none() {
                    self.apply(&Op::Assign(w));
                }
                self.apply(&Op::Claim(w, 4096));
                self.commit(w);
            }
        }
        assert!(self.p.is_complete(), "stuck: {:?}", self.p.segments());
        assert!(self.written.iter().all(|b| *b), "every byte written");
        assert_eq!(self.p.downloaded(), self.p.size());
    }
}

proptest! {
    #[test]
    fn random_workers_write_every_byte_exactly_once(
        size in 1..60_000u64,
        min_split in 1..3000u64,
        ops in prop::collection::vec(op(), 0..300),
        resume_at in prop::option::of(0..300usize),
    ) {
        let mut world = World {
            p: Planner::new(size, min_split),
            written: vec![false; size as usize],
            w: vec![Sim::default(); 8],
        };
        for (i, op) in ops.iter().enumerate() {
            if resume_at == Some(i) {
                for w in 0..8 {
                    if let Some((pos, n)) = world.w[w].pending.take() {
                        for b in pos..pos + n {
                            world.written[b as usize] = false;
                        }
                    }
                }
                world.p = Planner::resume(size, min_split, &world.p.save()).unwrap();
                world.w = vec![Sim::default(); 8];
            }
            world.apply(op);
        }
        world.finish();
    }
}

use std::time::Duration;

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
    let d = ramp_preempt_after(Duration::from_millis(5));
    assert_eq!(d, Duration::from_millis(20));
    let d = ramp_preempt_after(Duration::from_millis(50));
    assert_eq!(d, Duration::from_millis(100));
}
#[test]
fn initial_connections_bounds_and_monotone() {
    assert_eq!(initial_connections(0, 8), 1);
    assert_eq!(initial_connections(64 * 1024, 8), 1);
    assert_eq!(initial_connections(640 * 1024, 8), 8);
    assert_eq!(initial_connections(640 * 1024, 2), 2);
    assert_eq!(initial_connections(u64::MAX, 8), 8);
}
