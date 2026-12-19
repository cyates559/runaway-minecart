//! The clearance spatial hash (SPEC §5.3): every kept sample of every planned segment, bucketed
//! in cells of the clearance distance, so a candidate piece can ask "is any existing track
//! within `clearance` of this point?" in constant time. Samples closer than
//! `clearance_path_skip` along the path are exempt (a piece's own neighbours and the join to the
//! previous piece), and so are the two branches of a switch near their frog; the caller decides
//! both through the exemption closure, because only the planner knows which path a sample is on
//! (R5).

use std::collections::HashMap;

use glam::DVec3;

use super::graph::{Segment, SegmentId};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Entry {
    seg: SegmentId,
    /// Arc length from the run start along the path.
    s: f64,
    pos: DVec3,
}

/// A conflicting existing sample.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Conflict {
    pub seg: SegmentId,
    pub s: f64,
    pub dist: f64,
}

#[derive(Clone, Debug)]
pub struct ClearanceHash {
    cell: f64,
    cells: HashMap<(i64, i64, i64), Vec<Entry>>,
    count: usize,
}

impl ClearanceHash {
    /// `cell` must be at least the largest clearance that will be queried.
    pub fn new(cell: f64) -> Self {
        assert!(cell > 0.0);
        Self {
            cell,
            cells: HashMap::new(),
            count: 0,
        }
    }

    fn key(&self, p: DVec3) -> (i64, i64, i64) {
        (
            (p.x / self.cell).floor() as i64,
            (p.y / self.cell).floor() as i64,
            (p.z / self.cell).floor() as i64,
        )
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn insert(&mut self, seg: SegmentId, s: f64, pos: DVec3) {
        let key = self.key(pos);
        self.cells
            .entry(key)
            .or_default()
            .push(Entry { seg, s, pos });
        self.count += 1;
    }

    /// Insert every `stride`-th sample of a segment (plus its last).
    pub fn insert_segment(&mut self, seg: &Segment, stride: usize) {
        let n = seg.samples.len();
        for (i, smp) in seg.samples.iter().enumerate() {
            if i % stride.max(1) == 0 || i == n - 1 {
                self.insert(seg.id, smp.s, smp.frame.pos);
            }
        }
    }

    /// Drop every sample of a segment (a discarded branch, R5).
    pub fn remove_segment(&mut self, id: SegmentId) {
        let mut removed = 0;
        self.cells.retain(|_, v| {
            let before = v.len();
            v.retain(|e| e.seg != id);
            removed += before - v.len();
            !v.is_empty()
        });
        self.count -= removed;
    }

    /// The nearest existing sample within `min_dist` of `pos`, ignoring samples less than
    /// `path_skip` away along the path from `s` (the caller's `s`-difference rule for a single
    /// chain; see [`Self::conflict_with`] for the path-aware version).
    pub fn conflict(&self, pos: DVec3, s: f64, min_dist: f64, path_skip: f64) -> Option<Conflict> {
        self.conflict_with(pos, min_dist, |_, s_e| (s_e - s).abs() < path_skip)
    }

    /// Whether any sample the `exempt(segment, s)` closure does not exempt lies in the upright
    /// cylinder about `pos`: within `radius` of it level, from `below` under it to `above`
    /// over it. (Any radius: the cells around are scanned.)
    pub fn any_in_cylinder(
        &self,
        pos: DVec3,
        radius: f64,
        below: f64,
        above: f64,
        exempt: impl Fn(SegmentId, f64) -> bool,
    ) -> bool {
        let lo = self.key(pos - DVec3::new(radius, below, radius));
        let hi = self.key(pos + DVec3::new(radius, above, radius));
        for kx in lo.0..=hi.0 {
            for ky in lo.1..=hi.1 {
                for kz in lo.2..=hi.2 {
                    let Some(bucket) = self.cells.get(&(kx, ky, kz)) else {
                        continue;
                    };
                    for e in bucket {
                        let d = e.pos - pos;
                        if d.y > -below
                            && d.y < above
                            && d.x * d.x + d.z * d.z < radius * radius
                            && !exempt(e.seg, e.s)
                        {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    /// The nearest existing sample within `min_dist` of `pos` that the `exempt(segment, s)`
    /// closure does not exempt.
    pub fn conflict_with(
        &self,
        pos: DVec3,
        min_dist: f64,
        exempt: impl Fn(SegmentId, f64) -> bool,
    ) -> Option<Conflict> {
        debug_assert!(
            min_dist <= self.cell + 1e-9,
            "cell smaller than the query radius"
        );
        let (kx, ky, kz) = self.key(pos);
        let mut best: Option<Conflict> = None;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let Some(bucket) = self.cells.get(&(kx + dx, ky + dy, kz + dz)) else {
                        continue;
                    };
                    for e in bucket {
                        if exempt(e.seg, e.s) {
                            continue;
                        }
                        let d = e.pos.distance(pos);
                        if d < min_dist && best.is_none_or(|b| d < b.dist) {
                            best = Some(Conflict {
                                seg: e.seg,
                                s: e.s,
                                dist: d,
                            });
                        }
                    }
                }
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_near_samples_unless_they_are_path_neighbours() {
        let mut h = ClearanceHash::new(6.0);
        let a = SegmentId(1);
        for i in 0..100 {
            h.insert(a, i as f64, DVec3::new(i as f64, 0.0, 0.0));
        }
        assert_eq!(h.len(), 100);
        // A point 3 m beside s = 50: in conflict, unless we are within 40 m of it along the path.
        let p = DVec3::new(50.0, 3.0, 0.0);
        let c = h.conflict(p, 500.0, 6.0, 40.0).expect("conflict");
        assert_eq!(c.seg, a);
        assert!((c.s - 50.0).abs() < 1e-9 && (c.dist - 3.0).abs() < 1e-9);
        assert!(
            h.conflict(p, 60.0, 6.0, 40.0).is_none(),
            "path neighbours are exempt"
        );
        assert!(
            h.conflict(p, 95.0, 6.0, 40.0).is_some(),
            "s=95 is 45 m along from s=50"
        );
        // Far away: nothing.
        assert!(h
            .conflict(DVec3::new(50.0, 20.0, 0.0), 500.0, 6.0, 40.0)
            .is_none());
        // Removing the segment empties the hash.
        h.remove_segment(a);
        assert!(h.is_empty());
        assert!(h.conflict(p, 500.0, 6.0, 40.0).is_none());
    }
}
