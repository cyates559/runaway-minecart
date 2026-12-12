//! Track graph types (SPEC §5.1) and the `Track`: the chain of live segments the cart rides.
//!
//! R1–R3 only need a linear chain (every node is `Continue`), but the segment and node types
//! carry the ids switches (R5) will build on.

use std::collections::VecDeque;

use glam::DVec3;

use super::piece::Piece;
use super::turtle::{Frame, Sample};

/// Predicted speed band at a point of the plan (SPEC §5.3): `lo` is an un-braked cart on four
/// wheels with no lean, `hi` a cart on two wheels with zero scrub.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Band {
    pub lo: f64,
    pub hi: f64,
}

/// What the planner knows about a segment (SPEC §5.3), for the HUD, the gizmos and the tests.
/// Default (all zero / `None`) for hand-built tracks.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct SegmentInfo {
    /// Running index along the path from the run start (0 = first segment).
    pub index: u64,
    /// Difficulty `d(dist)` at the segment start.
    pub d: f64,
    /// `friction_scale(d)` the sim applies on this segment.
    pub friction_scale: f64,
    pub band_start: Band,
    pub band_end: Band,
    /// Survivable speed window `[v_min, v_max]` at the tightest point of a turning piece
    /// (the sample with the largest curvature, at arc length `window_s`, where the predicted
    /// band is `window_band`).
    pub window: Option<(f64, f64)>,
    pub window_s: f64,
    pub window_band: Band,
    /// Predicted lift-off and landing arc lengths at `v_hi` on an airtime piece.
    pub flight: Option<(f64, f64)>,
    /// True when the planner had to fall back to an unchecked piece (should never happen).
    pub forced: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SegmentId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Continue,
    /// 1 → 2. Arrives in R5.
    Switch,
    /// 2 → 1. Arrives in R12 (phantom merge-ins).
    Merge,
    /// Rails end. Arrives in R6.
    DeadEnd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Node {
    pub id: NodeId,
    pub kind: NodeKind,
}

/// One piece of track: a sampled run of frames between two nodes.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub id: SegmentId,
    pub piece: Piece,
    /// Samples from `s_start()` to `s_end()`, spaced [`crate::SAMPLE_SPACING`] apart except for a
    /// possibly shorter final interval.
    pub samples: Vec<Sample>,
    pub start_node: Node,
    pub end_node: Node,
    pub info: SegmentInfo,
}

impl Segment {
    /// A hash of the geometry (piece and quantised sample positions), for the determinism tests
    /// (SPEC §14) and the golden seed list.
    pub fn geometry_hash(&self) -> u64 {
        let mut h = crate::rng::fnv1a(self.piece.name());
        let mut mix = |x: f64| {
            let q = (x * 1e5).round() as i64;
            h = crate::rng::mix64(h ^ q as u64);
        };
        for smp in &self.samples {
            mix(smp.s);
            mix(smp.frame.pos.x);
            mix(smp.frame.pos.y);
            mix(smp.frame.pos.z);
            mix(smp.frame.up.x);
            mix(smp.frame.up.y);
            mix(smp.frame.up.z);
        }
        h
    }

    pub fn s_start(&self) -> f64 {
        self.samples[0].s
    }

    pub fn s_end(&self) -> f64 {
        self.samples[self.samples.len() - 1].s
    }

    pub fn len(&self) -> f64 {
        self.s_end() - self.s_start()
    }

    pub fn contains(&self, s: f64) -> bool {
        s >= self.s_start() && s <= self.s_end()
    }

    /// Frame at global arc length `s` (clamped to the segment). Hermite position, slerp rotation,
    /// linear curvature between the two bracketing samples.
    pub fn eval(&self, s: f64) -> Frame {
        eval_samples(&self.samples, s)
    }
}

/// Frame at arc length `s` on a run of samples spaced [`crate::SAMPLE_SPACING`] apart (except a
/// possibly shorter last interval), clamped to the run. Hermite position, slerp rotation, linear
/// curvature between the two bracketing samples.
pub fn eval_samples(samples: &[Sample], s: f64) -> Frame {
    let n = samples.len();
    if n == 1 {
        return samples[0].frame;
    }
    let s0 = samples[0].s;
    let len = samples[n - 1].s - s0;
    let local = (s - s0).clamp(0.0, len);
    let mut i = (local / crate::SAMPLE_SPACING).floor() as usize;
    i = i.min(n - 2);
    // The last interval may be shorter than SAMPLE_SPACING; the index math above can only
    // land one too high in that case, which the min() fixes.
    while i > 0 && samples[i].s > s {
        i -= 1;
    }
    let a = &samples[i];
    let b = &samples[i + 1];
    let ds = b.s - a.s;
    let t = if ds > 0.0 {
        ((s - a.s) / ds).clamp(0.0, 1.0)
    } else {
        0.0
    };
    interpolate(&a.frame, &b.frame, ds, t)
}

/// Cubic Hermite position (tangents are unit, scaled by the interval length) and slerp frame.
pub fn interpolate(a: &Frame, b: &Frame, ds: f64, t: f64) -> Frame {
    let t2 = t * t;
    let t3 = t2 * t;
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;
    let pos: DVec3 = h00 * a.pos + h10 * ds * a.tangent + h01 * b.pos + h11 * ds * b.tangent;
    let rot = a.rotation().slerp(b.rotation(), t);
    let curvature = a.curvature.lerp(b.curvature, t);
    Frame::from_rotation(pos, rot, curvature)
}

/// The live chain of segments: extended ahead of the cart, dropped behind it.
#[derive(Clone, Debug, Default)]
pub struct Track {
    segments: VecDeque<Segment>,
}

impl Track {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn segments(&self) -> impl Iterator<Item = &Segment> {
        self.segments.iter()
    }

    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }

    /// Global arc length where live track begins (`None` when empty).
    pub fn s_start(&self) -> Option<f64> {
        self.segments.front().map(Segment::s_start)
    }

    /// Global arc length where live track ends (`None` when empty).
    pub fn s_end(&self) -> Option<f64> {
        self.segments.back().map(Segment::s_end)
    }

    /// Append a segment. It must start where the chain currently ends.
    pub fn push(&mut self, segment: Segment) {
        if let Some(end) = self.s_end() {
            debug_assert!(
                (segment.s_start() - end).abs() < 1e-9,
                "segment does not continue the chain"
            );
        }
        self.segments.push_back(segment);
    }

    /// Remove every segment that ends before `s_min`. Returns the removed ids, front first.
    pub fn drop_before(&mut self, s_min: f64) -> Vec<SegmentId> {
        let mut removed = Vec::new();
        while let Some(front) = self.segments.front() {
            if front.s_end() < s_min && self.segments.len() > 1 {
                removed.push(front.id);
                self.segments.pop_front();
            } else {
                break;
            }
        }
        removed
    }

    pub fn segment_by_id(&self, id: SegmentId) -> Option<&Segment> {
        self.segments.iter().find(|s| s.id == id)
    }

    pub fn len(&self) -> usize {
        self.segments.len()
    }

    pub fn segment_at(&self, s: f64) -> Option<&Segment> {
        // Segments are in increasing s order; a binary search on s_start finds the candidate.
        let idx = self.segments.partition_point(|seg| seg.s_start() <= s);
        if idx == 0 {
            return None;
        }
        let seg = &self.segments[idx - 1];
        seg.contains(s).then_some(seg)
    }

    /// Frame at global arc length `s`, or `None` outside the live chain.
    pub fn eval(&self, s: f64) -> Option<Frame> {
        self.segment_at(s).map(|seg| seg.eval(s))
    }
}

#[cfg(test)]
mod tests {
    use super::super::turtle::{Turtle, TurtleState};
    use super::*;
    use std::f64::consts::PI;

    fn chain(pieces: &[Piece]) -> Track {
        let mut track = Track::new();
        let mut state = TurtleState::new(DVec3::ZERO, 0.0, 0.0);
        for (i, p) in pieces.iter().enumerate() {
            let (samples, end) = Turtle::integrate(state, p);
            let node = |k: u64| Node {
                id: NodeId(k),
                kind: NodeKind::Continue,
            };
            track.push(Segment {
                id: SegmentId(i as u64),
                piece: *p,
                samples,
                start_node: node(i as u64),
                end_node: node(i as u64 + 1),
                info: SegmentInfo::default(),
            });
            state = end;
        }
        track
    }

    #[test]
    fn eval_interpolates_between_samples_on_an_arc() {
        let track = chain(&[Piece::Arc {
            radius: 10.0,
            angle: PI,
            bank_in: 0.0,
        }]);
        let seg = track.segments().next().unwrap();
        // At sample points eval reproduces the sample exactly.
        for smp in seg.samples.iter().step_by(17) {
            let f = seg.eval(smp.s);
            assert!(f.pos.abs_diff_eq(smp.frame.pos, 1e-9));
            assert!(f.tangent.abs_diff_eq(smp.frame.tangent, 1e-9));
        }
        // Between samples the position stays on the circle (within Hermite error) and the
        // tangent stays unit.
        let s_mid = seg.s_start() + seg.len() / 2.0 + 0.1;
        let f = seg.eval(s_mid);
        assert!((f.tangent.length() - 1.0).abs() < 1e-9);
        let a = seg.eval(s_mid - 0.1);
        let b = seg.eval(s_mid + 0.1);
        assert!(((b.pos - a.pos).length() - 0.2).abs() < 1e-4);
        // Last interval (shorter) is reachable.
        let f_end = seg.eval(seg.s_end());
        assert!(f_end
            .pos
            .abs_diff_eq(seg.samples.last().unwrap().frame.pos, 1e-9));
    }

    #[test]
    fn track_eval_crosses_segments_and_drops_behind() {
        let mut track = chain(&[
            Piece::Straight { len: 10.0 },
            Piece::Arc {
                radius: 20.0,
                angle: 0.5,
                bank_in: 0.0,
            },
            Piece::Straight { len: 10.0 },
        ]);
        assert_eq!(track.s_start(), Some(0.0));
        let end = track.s_end().unwrap();
        assert!(track.eval(-0.1).is_none());
        assert!(track.eval(end + 0.1).is_none());
        let f = track.eval(10.0).unwrap();
        assert!(f.pos.abs_diff_eq(DVec3::new(0.0, 0.0, -10.0), 1e-9));
        let f = track.eval(end).unwrap();
        assert!((f.tangent.length() - 1.0).abs() < 1e-9);

        let removed = track.drop_before(12.0);
        assert_eq!(removed, vec![SegmentId(0)]);
        assert!(track.eval(5.0).is_none());
        assert!(track.eval(15.0).is_some());
        // Never drops the last segment.
        let removed = track.drop_before(1e9);
        assert_eq!(removed, vec![SegmentId(1)]);
        assert_eq!(track.segments().count(), 1);
    }
}
