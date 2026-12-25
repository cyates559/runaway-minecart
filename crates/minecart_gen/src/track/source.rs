//! R1/R2 track source: a hard-coded repeating piece list, no seed, no planner (SPEC §18 R1, R2).
//! R3 replaces this with the seeded planner; the extend-ahead / drop-behind shape stays.

use glam::DVec3;

use super::graph::{
    Hazard, HazardKind, Node, NodeId, NodeKind, Segment, SegmentId, SegmentInfo, Track,
};
use super::piece::Piece;
use super::turtle::{Turtle, TurtleState};

/// Average start descent, SPEC §16: −3°.
pub const START_PITCH: f64 = -3.0_f64.to_radians();

/// Produces segments from a repeating piece list and keeps a [`Track`] extended ahead of a
/// position and trimmed behind it.
#[derive(Clone, Debug)]
pub struct RepeatingSource {
    pieces: Vec<Piece>,
    next_piece: usize,
    cursor: TurtleState,
    next_segment: u64,
    next_node: u64,
}

impl RepeatingSource {
    pub fn new(pieces: Vec<Piece>, start: TurtleState) -> Self {
        assert!(!pieces.is_empty());
        Self {
            pieces,
            next_piece: 0,
            cursor: start,
            next_segment: 0,
            next_node: 0,
        }
    }

    /// The R1 demo loop: straights, arcs both ways and two drops, descending at −3° in between.
    pub fn r1_demo() -> Self {
        let deg = f64::to_radians;
        let pieces = vec![
            Piece::Straight { len: 60.0 },
            Piece::Arc {
                radius: 40.0,
                angle: deg(60.0),
                bank_in: 0.0,
            },
            Piece::Straight { len: 30.0 },
            Piece::Drop {
                drop_angle: deg(20.0),
                ramp_len: 20.0,
                hold_len: 40.0,
            },
            Piece::Arc {
                radius: 30.0,
                angle: deg(-90.0),
                bank_in: 0.0,
            },
            Piece::Straight { len: 40.0 },
            Piece::Arc {
                radius: 60.0,
                angle: deg(45.0),
                bank_in: 0.0,
            },
            Piece::Drop {
                drop_angle: deg(12.0),
                ramp_len: 15.0,
                hold_len: 25.0,
            },
            Piece::Arc {
                radius: 25.0,
                angle: deg(-120.0),
                bank_in: 0.0,
            },
        ];
        Self::new(pieces, TurtleState::new(DVec3::ZERO, 0.0, START_PITCH))
    }

    /// The R2 demo loop (SPEC §18 R2): a long straight for two-wheeling, an S-bend, a drop into
    /// an under-banked fast curve (tips without an inward lean), a climb to slow down into an
    /// over-banked slow curve (tips inward without an outward lean), an adverse-bank curve, and
    /// a banked sweeper home. Arrival speeds are checked by `minecart_sim`'s demo audit test.
    pub fn r2_demo() -> Self {
        Self::new(
            Self::r2_demo_pieces(),
            TurtleState::new(DVec3::ZERO, 0.0, START_PITCH),
        )
    }

    pub fn r2_demo_pieces() -> Vec<Piece> {
        let deg = f64::to_radians;
        vec![
            // 0: two-wheeling straight (terminal speed ≈ 12.6 m/s on the −3° descent).
            Piece::Straight { len: 180.0 },
            // 1: gentle S-bend, just to show the frame swinging both ways.
            Piece::SBend {
                radius: 55.0,
                angle: deg(35.0),
                straight_len: 16.0,
            },
            // 2: drop → ≈ 22 m/s.
            Piece::Drop {
                drop_angle: deg(20.0),
                ramp_len: 20.0,
                hold_len: 45.0,
            },
            Piece::Straight { len: 25.0 },
            // 4: under-banked fast curve: θ ≈ 50° at 22 m/s. Tips without a lean (limit ≈ 39°),
            // survives with an inward lean (limit ≈ 62°).
            Piece::Arc {
                radius: 45.0,
                angle: deg(-90.0),
                bank_in: 0.0,
            },
            Piece::Straight { len: 30.0 },
            // 6: climb (a negative drop) to bleed speed down to ≈ 12 m/s.
            Piece::Drop {
                drop_angle: deg(-8.0),
                ramp_len: 18.0,
                hold_len: 35.0,
            },
            Piece::Straight { len: 20.0 },
            // 8: over-banked slow curve: 60° of bank at ≈ 12 m/s gives θ ≈ −46°: tips inward
            // without an outward lean (limit ≈ 39°), survives with one (limit ≈ 62°, which
            // also leaves room for a player who brakes: at 5 m/s θ ≈ −58°).
            Piece::BankedSweeper {
                radius: 60.0,
                angle: deg(80.0),
                bank: deg(60.0),
                bank_ease: 14.0,
            },
            Piece::Straight { len: 40.0 },
            // 10: adverse bank: 20° against the turn at ≈ 13 m/s → θ ≈ 43°; brake or lean in.
            Piece::AdverseBank {
                radius: 40.0,
                angle: deg(-75.0),
                bank_out: deg(20.0),
            },
            Piece::Straight { len: 30.0 },
            // 12: banked sweeper home: properly banked, four wheels, comfortable.
            Piece::BankedSweeper {
                radius: 60.0,
                angle: deg(110.0),
                bank: deg(28.0),
                bank_ease: 12.0,
            },
        ]
    }

    /// Arc length at which the next generated segment will start.
    pub fn cursor_s(&self) -> f64 {
        self.cursor.s
    }

    /// Generate the next segment in the list.
    pub fn next_segment(&mut self) -> Segment {
        let piece = self.pieces[self.next_piece];
        self.next_piece = (self.next_piece + 1) % self.pieces.len();
        let (samples, end) = Turtle::integrate(self.cursor, &piece);
        let s_piece = samples[0].s;
        let start_node = Node {
            id: NodeId(self.next_node),
            kind: NodeKind::Continue,
        };
        let end_node = Node {
            id: NodeId(self.next_node + 1),
            kind: NodeKind::Continue,
        };
        self.next_node += 1;
        let id = SegmentId(self.next_segment);
        self.next_segment += 1;
        self.cursor = end;
        Segment {
            id,
            piece,
            samples,
            start_node,
            end_node,
            info: SegmentInfo {
                index: id.0,
                friction_scale: 1.0,
                ..SegmentInfo::default()
            },
            parent: (id.0 > 0).then(|| SegmentId(id.0 - 1)),
            branch: None,
            stub: false,
            show: super::graph::Show::Both,
            sets: None,
            crossed: None,
            joins: Vec::new(),
            timbered_before_cut: None,
            near_hall: false,
            // A hand-built Jump carries its full-gap record (the sim reads the rails from it);
            // the fairness fields are nominal, nothing checks them on a demo track.
            hazards: piece
                .gap_span()
                .map(|(a, b)| Hazard {
                    kind: HazardKind::FullGap,
                    s0: s_piece + a,
                    s1: s_piece + b,
                    tell_s: s_piece,
                    see_from_s: s_piece - 60.0,
                    t_react: 3.0,
                    v_hi: 20.0,
                    look: 0,
                })
                .into_iter()
                .collect(),
        }
    }

    /// Extend `track` until it reaches at least `s_ahead`. Returns the ids added.
    pub fn extend_to(&mut self, track: &mut Track, s_ahead: f64) -> Vec<SegmentId> {
        let mut added = Vec::new();
        while track.s_end().unwrap_or(self.cursor.s) < s_ahead {
            let seg = self.next_segment();
            added.push(seg.id);
            track.push(seg);
        }
        added
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_loop_is_endless_and_continuous() {
        let mut src = RepeatingSource::r1_demo();
        let mut track = Track::new();
        let added = src.extend_to(&mut track, 3000.0);
        assert!(added.len() > 9, "more than one loop of pieces");
        assert!(track.s_end().unwrap() >= 3000.0);
        // Joins are continuous in position, tangent and curvature.
        let segs: Vec<_> = track.segments().collect();
        for w in segs.windows(2) {
            let a = w[0].samples.last().unwrap().frame;
            let b = w[1].samples[0].frame;
            assert!(a.pos.abs_diff_eq(b.pos, 1e-9));
            assert!(a.tangent.abs_diff_eq(b.tangent, 1e-9));
            assert!(a.up.abs_diff_eq(b.up, 1e-9));
            assert!(a.curvature.abs_diff_eq(b.curvature, 1e-9));
        }
        // It keeps descending.
        let y_start = track.eval(0.0).unwrap().pos.y;
        let y_end = track.eval(3000.0).unwrap().pos.y;
        assert!(y_end < y_start - 100.0);
        // Dropping behind keeps the chain evaluable ahead.
        let removed = track.drop_before(1000.0);
        assert!(!removed.is_empty());
        assert!(track.eval(1500.0).is_some());
        // Continue extending after a drop.
        let added = src.extend_to(&mut track, 4000.0);
        assert!(!added.is_empty());
        assert!(track.eval(3999.0).is_some());
    }

    #[test]
    fn r2_demo_loop_is_continuous_and_descends() {
        let mut src = RepeatingSource::r2_demo();
        let mut track = Track::new();
        src.extend_to(&mut track, 3000.0);
        let segs: Vec<_> = track.segments().collect();
        assert!(segs.len() > 13);
        for w in segs.windows(2) {
            let a = w[0].samples.last().unwrap().frame;
            let b = w[1].samples[0].frame;
            assert!(a.pos.abs_diff_eq(b.pos, 1e-9));
            assert!(a.tangent.abs_diff_eq(b.tangent, 1e-9));
            assert!(
                a.up.abs_diff_eq(b.up, 1e-9),
                "bank returns to zero at every join"
            );
            assert!(a.curvature.abs_diff_eq(b.curvature, 1e-9));
        }
        let y_start = track.eval(0.0).unwrap().pos.y;
        let y_end = track.eval(3000.0).unwrap().pos.y;
        assert!(y_end < y_start - 100.0);
    }

    #[test]
    fn demo_loops_never_come_close_to_themselves() {
        for src in [RepeatingSource::r1_demo(), RepeatingSource::r2_demo()] {
            demo_loop_never_comes_close_to_itself(src);
        }
    }

    fn demo_loop_never_comes_close_to_itself(mut src: RepeatingSource) {
        // The tube is 3.5 m; require every pair of samples further than 60 m apart along the
        // track to be more than 8 m apart in space.
        let mut track = Track::new();
        src.extend_to(&mut track, 2500.0);
        let samples: Vec<_> = track
            .segments()
            .flat_map(|s| s.samples.iter().step_by(8))
            .map(|s| (s.s, s.frame.pos))
            .collect();
        for (i, (sa, pa)) in samples.iter().enumerate() {
            for (sb, pb) in &samples[i + 1..] {
                if sb - sa > 60.0 {
                    let d = pa.distance(*pb);
                    assert!(
                        d > 8.0,
                        "track self-approach: {d:.1} m between s={sa:.0} and s={sb:.0}"
                    );
                }
            }
        }
    }
}
