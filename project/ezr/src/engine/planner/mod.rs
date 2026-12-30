use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

pub(crate) type WorkerId = u32;

pub(crate) const INITIAL_PIECE: u64 = 64 * 1024;
pub(crate) const PREEMPT_TTFB: u32 = 2;
pub(crate) const PREEMPT_MIN: Duration = Duration::from_millis(20);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Segment {
    pub(crate) start: u64,
    pub(crate) cursor: u64,
    pub(crate) reserved: u64,
    pub(crate) end: u64,
    pub(crate) worker: Option<WorkerId>,
    pub(crate) receiving: bool,
    pub(crate) given_at: Option<Instant>,
}

impl Segment {
    fn unclaimed(&self) -> u64 {
        self.end - self.reserved
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SavedSegment {
    pub(crate) start: u64,
    pub(crate) cursor: u64,
    pub(crate) end: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Assignment {
    pub(crate) from: u64,
    pub(crate) to: u64,
    pub(crate) written: u64,
    pub(crate) preempted: Option<WorkerId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Claim {
    Granted(u64),
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct InvalidState;

#[derive(Clone, Debug)]
pub(crate) struct Planner {
    size: u64,
    min_split: u64,
    preempt_after: Duration,
    segs: Vec<Segment>,
}

fn saved_segment_ok(s: &SavedSegment, expect: u64) -> bool {
    s.start == expect && s.cursor >= s.start && s.cursor <= s.end && s.end > s.start
}

impl Planner {
    pub(crate) fn new(size: u64, min_split: u64) -> Self {
        let segs = if size == 0 {
            Vec::new()
        } else {
            vec![fresh(0, size, None)]
        };
        Planner {
            size,
            min_split: min_split.max(1),
            preempt_after: Duration::ZERO,
            segs,
        }
    }

    fn validate_saved(saved: &[SavedSegment], size: u64) -> Result<(), InvalidState> {
        let mut expect = 0;
        for s in saved {
            if !saved_segment_ok(s, expect) {
                return Err(InvalidState);
            }
            expect = s.end;
        }
        if expect != size {
            return Err(InvalidState);
        }
        Ok(())
    }

    pub(crate) fn set_preempt_after(&mut self, d: Duration) {
        self.preempt_after = d;
    }

    pub(crate) fn resume(
        size: u64,
        min_split: u64,
        saved: &[SavedSegment],
    ) -> Result<Self, InvalidState> {
        Self::validate_saved(saved, size)?;
        let segs = saved
            .iter()
            .map(|s| Segment {
                start: s.start,
                cursor: s.cursor,
                reserved: s.cursor,
                end: s.end,
                worker: None,
                receiving: false,
                given_at: None,
            })
            .collect();
        Ok(Planner {
            size,
            min_split: min_split.max(1),
            preempt_after: Duration::ZERO,
            segs,
        })
    }

    pub(crate) fn save(&self) -> Vec<SavedSegment> {
        self.segs
            .iter()
            .map(|s| SavedSegment {
                start: s.start,
                cursor: s.cursor,
                end: s.end,
            })
            .collect()
    }

    pub(crate) fn size(&self) -> u64 {
        self.size
    }

    pub(crate) fn segments(&self) -> &[Segment] {
        &self.segs
    }

    pub(crate) fn downloaded(&self) -> u64 {
        self.segs.iter().map(|s| s.cursor - s.start).sum()
    }

    pub(crate) fn is_complete(&self) -> bool {
        self.segs.iter().all(|s| s.cursor == s.end)
    }

    pub(crate) fn active_workers(&self) -> usize {
        self.segs.iter().filter(|s| s.worker.is_some()).count()
    }

    pub(crate) fn can_grow(&self) -> bool {
        self.segs.iter().any(open_seg)
            || pick_fattest(&self.segs)
                .and_then(|(_, s)| split_point(s, self.min_split))
                .is_some()
    }

    pub(crate) fn receiving_workers(&self) -> usize {
        self.segs
            .iter()
            .filter(|s| s.worker.is_some() && s.receiving)
            .count()
    }

    pub(crate) fn assign(&mut self, w: WorkerId, after: Option<u64>) -> Option<Assignment> {
        self.release(w);

        let pick = self
            .segs
            .iter()
            .position(|s| open_seg(s) && Some(s.start) == after)
            .or_else(|| self.segs.iter().position(open_seg));
        if let Some(i) = pick {
            return Some(self.give(i, w, None));
        }

        if let Some(a) = after {
            let found = self.segs.iter().position(|s| {
                s.start == a
                    && s.worker.is_some()
                    && !s.receiving
                    && s.unclaimed() > 0
                    && s.given_at.is_none_or(|t| t.elapsed() >= self.preempt_after)
            });
            if let Some(i) = found {
                let pre = self.segs[i].worker;
                return Some(self.give(i, w, pre));
            }
        }

        let (i, seg) = pick_fattest(&self.segs)?;
        let mid = split_point(seg, self.min_split)?;
        let end = seg.end;
        self.segs[i].end = mid;
        self.segs.insert(i + 1, fresh(mid, end, Some(w)));
        Some(Assignment {
            from: mid,
            to: end,
            written: 0,
            preempted: None,
        })
    }

    pub(crate) fn room(&self, w: WorkerId, at: u64) -> Option<u64> {
        let s = self.segs.iter().find(|s| s.worker == Some(w))?;
        Some(s.end.saturating_sub(at))
    }

    pub(crate) fn claim(&mut self, w: WorkerId, pos: u64, len: u64) -> Claim {
        let Some(s) = self.segs.iter_mut().find(|s| s.worker == Some(w)) else {
            return Claim::Lost;
        };
        if pos != s.reserved {
            return Claim::Lost;
        }
        let n = len.min(s.unclaimed());
        s.reserved += n;
        if n > 0 {
            s.receiving = true;
        }
        Claim::Granted(n)
    }

    pub(crate) fn commit(&mut self, w: WorkerId, upto: u64) -> Option<u64> {
        let s = self.segs.iter_mut().find(|s| s.worker == Some(w))?;
        s.cursor = upto.clamp(s.cursor, s.reserved);
        if s.cursor == s.end {
            s.worker = None;
            s.receiving = false;
            return Some(s.end);
        }
        None
    }

    pub(crate) fn release(&mut self, w: WorkerId) {
        if let Some(s) = self.segs.iter_mut().find(|s| s.worker == Some(w)) {
            s.worker = None;
            s.reserved = s.cursor;
            s.receiving = false;
        }
    }

    pub(crate) fn holds(&self, w: WorkerId) -> bool {
        self.segs.iter().any(|s| s.worker == Some(w))
    }

    pub(crate) fn absorb_next(&mut self, w: WorkerId) -> bool {
        let Some(i) = self.segs.iter().position(|s| s.worker == Some(w)) else {
            return false;
        };
        let Some(next) = self.segs.get(i + 1).copied() else {
            return false;
        };
        if next.start != self.segs[i].end || next.reserved > next.start {
            return false;
        }
        self.segs[i].end = next.end;
        self.segs.remove(i + 1);
        true
    }

    pub(crate) fn make_single(&mut self, w: WorkerId) -> bool {
        let Some(first) = self.segs.first().copied() else {
            return false;
        };
        if first.worker != Some(w) || self.segs[1..].iter().any(|s| s.cursor > s.start) {
            return false;
        }
        self.segs = vec![Segment {
            end: self.size,
            ..first
        }];
        self.min_split = u64::MAX;
        true
    }

    fn give(&mut self, i: usize, w: WorkerId, preempted: Option<WorkerId>) -> Assignment {
        let s = &mut self.segs[i];
        s.worker = Some(w);
        s.receiving = false;
        s.given_at = Some(Instant::now());
        s.reserved = s.cursor;
        Assignment {
            from: s.cursor,
            to: s.end,
            written: s.cursor - s.start,
            preempted,
        }
    }
}

pub(crate) fn initial_connections(size: u64, max_connections: u32) -> u32 {
    let by_size = u32::try_from(size.div_ceil(INITIAL_PIECE)).unwrap_or(u32::MAX);
    max_connections.min(by_size.max(1)).max(1)
}

pub(crate) fn ramp_preempt_after(ttfb: Duration) -> Duration {
    (ttfb * PREEMPT_TTFB).max(PREEMPT_MIN)
}

fn fresh(start: u64, end: u64, worker: Option<WorkerId>) -> Segment {
    Segment {
        start,
        cursor: start,
        reserved: start,
        end,
        worker,
        receiving: false,
        given_at: worker.map(|_| Instant::now()),
    }
}

fn open_seg(s: &Segment) -> bool {
    s.worker.is_none() && s.unclaimed() > 0
}

fn pick_fattest(segs: &[Segment]) -> Option<(usize, &Segment)> {
    segs.iter()
        .enumerate()
        .max_by_key(|(i, s)| (s.unclaimed(), std::cmp::Reverse(*i)))
}

fn split_point(seg: &Segment, min_split: u64) -> Option<u64> {
    let half = seg.unclaimed() / 2;
    if half < min_split {
        return None;
    }
    let mid = seg.reserved + half;
    let mid_dn = mid - mid % min_split;
    if mid_dn >= seg.reserved + min_split {
        Some(mid_dn)
    } else {
        let mid_up = mid_dn + min_split;
        (mid_up + min_split <= seg.end).then_some(mid_up)
    }
}

#[cfg(test)]
mod tests;
