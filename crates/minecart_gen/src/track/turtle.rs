//! The turtle integrator (SPEC §5.1). Yaw and pitch are integrated in closed form from the piece
//! profiles; position is integrated numerically with sub-steps.

// The same seed, the same mine on every machine: clippy.toml has the list, `crate::maths` the way.
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

use std::f64::consts::{PI, TAU};

use glam::{DMat3, DQuat, DVec3};

use super::piece::{Piece, PieceProfiles};
use crate::{maths, SAMPLE_SPACING};

/// Position sub-steps per sample interval.
const SUBSTEPS: usize = 4;

/// An orthonormal track frame at some arc length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub pos: DVec3,
    /// Direction of travel (unit).
    pub tangent: DVec3,
    /// Track "up" including bank (unit). `n_up` in the spec.
    pub up: DVec3,
    /// `tangent × up` (unit): the cart's right.
    pub right: DVec3,
    /// Curvature vector `κ = dt/ds`, pointing toward the centre of curvature.
    pub curvature: DVec3,
}

impl Frame {
    /// Rotation taking local axes (+X right, +Y up, −Z forward, Bevy's convention) to world.
    pub fn rotation(&self) -> DQuat {
        DQuat::from_mat3(&DMat3::from_cols(self.right, self.up, -self.tangent)).normalize()
    }

    pub fn from_rotation(pos: DVec3, rot: DQuat, curvature: DVec3) -> Self {
        let right = rot * DVec3::X;
        let up = rot * DVec3::Y;
        let tangent = rot * DVec3::NEG_Z;
        Self {
            pos,
            tangent,
            up,
            right,
            curvature,
        }
    }
}

/// One stored track sample: a frame plus its arc length along the run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// Global arc length, metres from the start of the run.
    pub s: f64,
    pub frame: Frame,
}

/// Turtle pose at a piece boundary: everything the next piece needs to continue seamlessly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TurtleState {
    pub pos: DVec3,
    /// Heading about +Y, radians, positive = left. `0` faces −Z.
    pub yaw: f64,
    /// Radians, positive = nose up.
    pub pitch: f64,
    /// Geometric bank about the tangent, radians (see [`Piece`]). Zero at piece boundaries.
    pub bank: f64,
    /// Global arc length at this pose.
    pub s: f64,
}

impl TurtleState {
    pub fn new(pos: DVec3, yaw: f64, pitch: f64) -> Self {
        Self {
            pos,
            yaw,
            pitch,
            bank: 0.0,
            s: 0.0,
        }
    }

    /// The pose `along` metres on and `across` metres to the right, in the track's own plane
    /// (its bank included), facing the same way.
    pub fn beside(&self, along: f64, across: f64) -> TurtleState {
        let f = frame_at(self.pos, self.yaw, self.pitch, self.bank, 0.0, 0.0);
        TurtleState {
            pos: self.pos + f.tangent * along + f.right * across,
            s: self.s + along,
            ..*self
        }
    }
}

impl TurtleState {
    /// The pose in this one's own plane at `pos`, facing `tangent` (which lies in it), `along`
    /// metres later.
    fn turned(&self, pos: DVec3, tangent: DVec3, along: f64) -> TurtleState {
        let up = frame_at(self.pos, self.yaw, self.pitch, self.bank, 0.0, 0.0).up;
        let (yaw, pitch) = (maths::atan2(-tangent.x, -tangent.z), maths::asin(tangent.y));
        let (_, level_right, level_up) = level_basis(maths::sin_cos(yaw), maths::sin_cos(pitch));
        TurtleState {
            pos,
            yaw: self.yaw + (yaw - self.yaw + PI).rem_euclid(TAU) - PI,
            pitch,
            bank: maths::atan2(up.dot(level_right), up.dot(level_up)),
            s: self.s + along,
        }
    }

    /// The pose `along` metres on and `across` to the right, facing `angle` radians further to
    /// the right in this one's plane.
    pub fn heading(&self, along: f64, across: f64, angle: f64) -> TurtleState {
        let f = frame_at(self.pos, self.yaw, self.pitch, self.bank, 0.0, 0.0);
        let pos = self.pos + f.tangent * along + f.right * across;
        self.turned(
            pos,
            f.tangent * maths::cos(angle) + f.right * maths::sin(angle),
            along,
        )
    }
}

/// How far a turn in the plane has come round at `x`, radians to the left, and its bend there.
fn plane_at(x: f64, len: f64, from: f64, to: f64) -> (f64, f64) {
    let ease = super::piece::EASE_LEN.min(len);
    let t = (x / ease).min(1.0);
    let bend = from + (to - from) * t;
    let eased = x.min(ease);
    ((from + bend) * 0.5 * eased + to * (x - eased), bend)
}

/// How far over a change of lane is at `t` (0 to 1) of its length, 0 to 1, with its first and
/// second derivative: a curve whose bend is nil at both ends and in the middle.
fn shift_at(t: f64) -> (f64, f64, f64) {
    let t = t.clamp(0.0, 1.0);
    (
        t * t * t * (10.0 - 15.0 * t + 6.0 * t * t),
        30.0 * t * t * (1.0 - t) * (1.0 - t),
        60.0 * t * (1.0 - t) * (1.0 - 2.0 * t),
    )
}

/// Level (unbanked) basis for a heading, by the sine and cosine of its yaw and of its pitch:
/// `(tangent, level_right, level_up)`.
fn level_basis((sy, cy): (f64, f64), (sp, cp): (f64, f64)) -> (DVec3, DVec3, DVec3) {
    let tangent = DVec3::new(-sy * cp, sp, -cy * cp);
    let level_right = DVec3::new(cy, 0.0, -sy);
    let level_up = level_right.cross(tangent);
    (tangent, level_right, level_up)
}

/// Full frame at a turtle pose, given the instantaneous yaw and pitch rates (rad/m).
pub fn frame_at(
    pos: DVec3,
    yaw: f64,
    pitch: f64,
    bank: f64,
    yaw_rate: f64,
    pitch_rate: f64,
) -> Frame {
    let tilt = maths::sin_cos(pitch);
    let (tangent, level_right, level_up) = level_basis(maths::sin_cos(yaw), tilt);
    // ∂t/∂yaw = −cos(pitch)·level_right,  ∂t/∂pitch = level_up.
    let curvature = yaw_rate * (-tilt.1) * level_right + pitch_rate * level_up;
    let up = maths::turn(tangent, bank) * level_up;
    let right = tangent.cross(up);
    Frame {
        pos,
        tangent,
        up,
        right,
        curvature,
    }
}

/// Integrates pieces into samples.
pub struct Turtle;

impl Turtle {
    /// Integrate `piece` starting at `start`. Returns the samples (first at `start.s`, last at
    /// `start.s + piece.len()`, spaced [`SAMPLE_SPACING`] apart except for a possibly shorter last
    /// interval) and the end pose.
    pub fn integrate(start: TurtleState, piece: &Piece) -> (Vec<Sample>, TurtleState) {
        let prof = piece.profiles();
        let len = prof.len();
        let n_full = (len / SAMPLE_SPACING).floor() as usize;
        let rem = len - n_full as f64 * SAMPLE_SPACING;
        let has_partial = rem > 1e-9;
        let n_intervals = n_full + usize::from(has_partial);

        let yaw_at = |x: f64| start.yaw + prof.yaw_rate.integral(x);
        let pitch_at = |x: f64| start.pitch + prof.pitch_rate.integral(x);
        let bank_at = |x: f64| start.bank + prof.bank.value(x);
        let sample_at = |x: f64, pos: DVec3| Sample {
            s: start.s + x,
            frame: frame_at(
                pos,
                yaw_at(x),
                pitch_at(x),
                bank_at(x),
                prof.yaw_rate.value(x),
                prof.pitch_rate.value(x),
            ),
        };

        if let Piece::Shift { len, across } = *piece {
            // Counted by how far along it has come (see `Piece::Shift`), in the start's plane.
            let f0 = frame_at(start.pos, start.yaw, start.pitch, start.bank, 0.0, 0.0);
            let sample = |x: f64| {
                let (q, dq, ddq) = shift_at(x / len);
                let (over, slope, bend) = (across * q, across * dq / len, across * ddq / len / len);
                let run = 1.0 + slope * slope;
                let tangent = (f0.tangent + f0.right * slope) / run.sqrt();
                Sample {
                    s: start.s + x,
                    frame: Frame {
                        pos: start.pos + f0.tangent * x + f0.right * over,
                        tangent,
                        up: f0.up,
                        right: tangent.cross(f0.up),
                        curvature: (f0.right - f0.tangent * slope) * (bend / (run * run)),
                    },
                }
            };
            let samples = (0..=n_full)
                .map(|i| i as f64 * SAMPLE_SPACING)
                .chain(has_partial.then_some(len))
                .map(sample)
                .collect();
            return (samples, start.beside(len, across));
        }

        if let Piece::Plane { len, from, to } = *piece {
            // In the start's plane, about its upright.
            let f0 = frame_at(start.pos, start.yaw, start.pitch, start.bank, 0.0, 0.0);
            let facing = |x: f64| {
                let (sin, cos) = maths::sin_cos(plane_at(x, len, from, to).0);
                f0.tangent * cos - f0.right * sin
            };
            let sample = |x: f64, pos: DVec3| {
                let tangent = facing(x);
                let right = tangent.cross(f0.up);
                Sample {
                    s: start.s + x,
                    frame: Frame {
                        pos,
                        tangent,
                        up: f0.up,
                        right,
                        curvature: -right * plane_at(x, len, from, to).1,
                    },
                }
            };
            let (mut pos, mut x) = (start.pos, 0.0);
            let mut samples = vec![sample(0.0, pos)];
            for i in 0..n_intervals {
                let step = if i < n_full { SAMPLE_SPACING } else { rem };
                let h = step / SUBSTEPS as f64;
                for k in 0..SUBSTEPS {
                    pos += h * facing(x + (k as f64 + 0.5) * h);
                }
                x += step;
                samples.push(sample(x, pos));
            }
            return (samples, start.turned(pos, facing(len), len));
        }

        let mut samples = Vec::with_capacity(n_intervals + 1);
        samples.push(sample_at(0.0, start.pos));
        let end = Self::walk(start, &prof, |x, pos| samples.push(sample_at(x, pos)));
        (samples, end)
    }

    /// Where `piece` ends when it begins at `start`: the end [`Self::integrate`] gives, to the
    /// last bit, without the samples along it (what a solver asks thousands of times).
    pub fn end(start: TurtleState, piece: &Piece) -> TurtleState {
        if matches!(piece, Piece::Shift { .. } | Piece::Plane { .. }) {
            return Self::integrate(start, piece).1;
        }
        Self::walk(start, &piece.profiles(), |_, _| ())
    }

    /// The walk along a piece's rates from `start`: `each` is told every sample's arc length
    /// from there and its place, the first left out.
    fn walk(
        start: TurtleState,
        prof: &PieceProfiles,
        mut each: impl FnMut(f64, DVec3),
    ) -> TurtleState {
        let len = prof.len();
        let n_full = (len / SAMPLE_SPACING).floor() as usize;
        let rem = len - n_full as f64 * SAMPLE_SPACING;
        let n_intervals = n_full + usize::from(rem > 1e-9);
        let yaw_at = |x: f64| start.yaw + prof.yaw_rate.integral(x);
        let pitch_at = |x: f64| start.pitch + prof.pitch_rate.integral(x);
        // (Nothing that stays what it was is worked out again: the heading of a straight, the
        // slope of a level bend.)
        let mut last = (start.yaw, start.pitch);
        let (mut turn, mut tilt) = (maths::sin_cos(last.0), maths::sin_cos(last.1));
        let mut tangent = level_basis(turn, tilt).0;
        let mut pos = start.pos;
        let mut x = 0.0;
        for i in 0..n_intervals {
            let step = if i < n_full { SAMPLE_SPACING } else { rem };
            let h = step / SUBSTEPS as f64;
            for k in 0..SUBSTEPS {
                // Midpoint rule on the exact tangent.
                let xm = x + (k as f64 + 0.5) * h;
                let now = (yaw_at(xm), pitch_at(xm));
                if now != last {
                    if now.0 != last.0 {
                        turn = maths::sin_cos(now.0);
                    }
                    if now.1 != last.1 {
                        tilt = maths::sin_cos(now.1);
                    }
                    last = now;
                    tangent = level_basis(turn, tilt).0;
                }
                pos += h * tangent;
            }
            x += step;
            each(x, pos);
        }
        TurtleState {
            pos,
            yaw: yaw_at(len),
            pitch: pitch_at(len),
            bank: start.bank + prof.bank.value(len),
            s: start.s + len,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    #[test]
    fn frame_conventions() {
        let f = frame_at(DVec3::ZERO, 0.0, 0.0, 0.0, 0.0, 0.0);
        assert!(f.tangent.abs_diff_eq(DVec3::NEG_Z, 1e-12));
        assert!(f.up.abs_diff_eq(DVec3::Y, 1e-12));
        assert!(f.right.abs_diff_eq(DVec3::X, 1e-12));
        // Positive yaw turns left (toward −X when facing −Z).
        let f = frame_at(DVec3::ZERO, FRAC_PI_2, 0.0, 0.0, 0.0, 0.0);
        assert!(f.tangent.abs_diff_eq(DVec3::NEG_X, 1e-12));
        // Positive pitch is nose up.
        let f = frame_at(DVec3::ZERO, 0.0, 0.3, 0.0, 0.0, 0.0);
        assert!(f.tangent.y > 0.0);
        // Positive bank raises the left rail: up tilts toward +X (right).
        let f = frame_at(DVec3::ZERO, 0.0, 0.0, 0.2, 0.0, 0.0);
        assert!(f.up.x > 0.0 && f.up.y > 0.9);
        // Left turn curvature points left.
        let f = frame_at(DVec3::ZERO, 0.0, 0.0, 0.0, 0.1, 0.0);
        assert!(f.curvature.abs_diff_eq(DVec3::new(-0.1, 0.0, 0.0), 1e-12));
        // Pitching up curves upward.
        let f = frame_at(DVec3::ZERO, 0.0, 0.0, 0.0, 0.0, 0.1);
        assert!(f.curvature.abs_diff_eq(DVec3::new(0.0, 0.1, 0.0), 1e-12));
        // The frame rotation reproduces the basis.
        let f = frame_at(DVec3::ZERO, 0.7, -0.2, 0.3, 0.0, 0.0);
        let g = Frame::from_rotation(DVec3::ZERO, f.rotation(), f.curvature);
        assert!(f.tangent.abs_diff_eq(g.tangent, 1e-9));
        assert!(f.up.abs_diff_eq(g.up, 1e-9));
        assert!(f.right.abs_diff_eq(g.right, 1e-9));
    }

    #[test]
    fn straight_integrates_to_its_length() {
        let start = TurtleState::new(DVec3::ZERO, 0.0, 0.0);
        let (samples, end) = Turtle::integrate(start, &Piece::Straight { len: 10.0 });
        assert_eq!(samples.len(), 41);
        assert!(end.pos.abs_diff_eq(DVec3::new(0.0, 0.0, -10.0), 1e-9));
        assert_eq!(end.s, 10.0);
        assert_eq!(samples.last().unwrap().s, 10.0);
    }

    #[test]
    fn partial_last_interval() {
        let start = TurtleState::new(DVec3::ZERO, 0.0, 0.0);
        let (samples, end) = Turtle::integrate(start, &Piece::Straight { len: 10.1 });
        assert_eq!(samples.len(), 42);
        assert!((end.s - 10.1).abs() < 1e-12);
        assert!((samples[41].s - 10.1).abs() < 1e-12);
        assert!(end.pos.abs_diff_eq(DVec3::new(0.0, 0.0, -10.1), 1e-9));
    }

    #[test]
    fn arc_ends_at_the_right_heading_and_sample_spacing_is_arc_length() {
        let start = TurtleState::new(DVec3::ZERO, 0.0, 0.0);
        let piece = Piece::Arc {
            radius: 20.0,
            angle: PI,
            bank_in: 0.0,
        };
        let (samples, end) = Turtle::integrate(start, &piece);
        assert!((end.yaw - PI).abs() < 1e-12);
        assert!(end.tangent_facing_pos_z(), "a 180° left turn faces +Z");
        for w in samples.windows(2) {
            let d = (w[1].frame.pos - w[0].frame.pos).length();
            let ds = w[1].s - w[0].s;
            assert!((d - ds).abs() < 1e-4 * ds.max(1e-3), "chord {d} vs ds {ds}");
        }
        // The steady part has radius 20: two points 180° apart on it are 40 m apart... but the
        // easing shifts the centre, so check curvature instead.
        let mid = samples[samples.len() / 2].frame;
        assert!((mid.curvature.length() - 1.0 / 20.0).abs() < 1e-9);
    }

    impl TurtleState {
        fn tangent_facing_pos_z(&self) -> bool {
            level_basis(maths::sin_cos(self.yaw), maths::sin_cos(self.pitch))
                .0
                .abs_diff_eq(DVec3::Z, 1e-9)
        }
    }

    #[test]
    fn a_change_of_lane_ends_beside_where_it_began() {
        let start = TurtleState {
            bank: 0.2,
            ..TurtleState::new(DVec3::new(3.0, 5.0, -7.0), 0.7, -0.1)
        };
        let (len, across) = (36.0, 3.0);
        let (samples, end) = Turtle::integrate(start, &Piece::Shift { len, across });
        assert_eq!(end, start.beside(len, across));
        let (first, last) = (samples[0].frame, samples[samples.len() - 1].frame);
        assert!(last.pos.abs_diff_eq(end.pos, 1e-9));
        assert!(last.rotation().abs_diff_eq(first.rotation(), 1e-9));
        assert!(((last.pos - first.pos).dot(first.right) - across).abs() < 1e-9);
        // Straight at both ends, flat in its own plane, and its bend is what its path has.
        assert!(first.curvature.length() < 1e-9 && last.curvature.length() < 1e-9);
        for w in samples.windows(3) {
            let (a, f, b) = (&w[0].frame, &w[1].frame, &w[2].frame);
            assert!((f.pos - first.pos).dot(first.up).abs() < 1e-9);
            assert!((f.up - first.up).length() < 1e-12);
            assert!((f.right.length() - 1.0).abs() < 1e-9);
            let way = (b.pos - a.pos).length();
            assert!((way / (w[2].s - w[0].s) - 1.0).abs() < 0.013);
            let bend = (b.tangent - a.tangent) / way;
            assert!((bend - f.curvature).length() < 1e-4);
        }
    }

    /// Into a tilted plane, two ways out of it, and back to a level track: the two lie in one
    /// plane, nothing jumps from piece to piece, and the bend is what the path has.
    #[test]
    fn a_tilted_switch_lies_in_one_plane() {
        for (slope, bank, before) in [(-0.35, 0.0, 0.0), (-0.11, 0.35, 0.0), (-0.11, -0.5, 0.01)] {
            let start = TurtleState::new(DVec3::new(3.0, 5.0, -7.0), 3.0, -0.1);
            let into = Piece::Roll {
                len: 30.0,
                slope: (-0.1, slope),
                bank: (0.0, bank),
                bend: (0.0, before),
            };
            let (first, at) = Turtle::integrate(start, &into);
            assert!((at.pitch - slope).abs() < 1e-9 && (at.bank - bank).abs() < 1e-9);
            let plane = first.last().unwrap().frame;
            for to in [0.0, 1.0 / 71.0, -1.0 / 71.0] {
                let way = Piece::Plane {
                    len: 20.0,
                    from: before,
                    to,
                };
                let (second, out) = Turtle::integrate(at, &way);
                for smp in &second {
                    assert!((smp.frame.pos - plane.pos).dot(plane.up).abs() < 1e-9);
                    assert!((smp.frame.up - plane.up).length() < 1e-9);
                }
                let level = Piece::Roll {
                    len: 40.0,
                    slope: (out.pitch, -0.1),
                    bank: (out.bank, 0.0),
                    bend: (to, 0.0),
                };
                let (third, end) = Turtle::integrate(out, &level);
                assert!((end.pitch + 0.1).abs() < 1e-9 && end.bank.abs() < 1e-9);
                let mut all = first.clone();
                for part in [&second, &third] {
                    let (a, b) = (all.last().unwrap().frame, part[0].frame);
                    assert!(a.pos.abs_diff_eq(b.pos, 1e-9));
                    assert!(a.rotation().dot(b.rotation()).abs() > 1.0 - 1e-9);
                    assert!((a.curvature - b.curvature).length() < 1e-3);
                    all.extend_from_slice(&part[1..]);
                }
                for w in all.windows(3) {
                    let ds = w[2].s - w[0].s;
                    let bend = (w[2].frame.tangent - w[0].frame.tangent) / ds;
                    assert!((bend - w[1].frame.curvature).length() < 6e-4);
                    let way = (w[2].frame.pos - w[0].frame.pos).length();
                    assert!((way / ds - 1.0).abs() < 1e-3);
                }
            }
        }
    }

    #[test]
    fn drop_descends_and_restores_pitch() {
        let start = TurtleState::new(DVec3::ZERO, 0.0, -0.05);
        let piece = Piece::Drop {
            drop_angle: 0.35,
            ramp_len: 20.0,
            hold_len: 40.0,
        };
        let (samples, end) = Turtle::integrate(start, &piece);
        assert!((end.pitch + 0.05).abs() < 1e-12);
        let mid = samples[samples.len() / 2].frame;
        assert!((mid.tangent.y - (-0.4f64).sin()).abs() < 1e-9);
        assert!(end.pos.y < -0.4 * 40.0f64.sin() * 0.9);
    }

    /// The end asked for alone is the end the samples lead to, to the last bit: what the solvers
    /// find by it is the track the game lays.
    #[test]
    fn the_end_alone_is_the_end_of_the_samples() {
        let start = TurtleState::new(DVec3::new(3.0, -700.0, 41.0), 0.7, -0.11);
        for len in [0.01, 0.25, 10.0, 33.3] {
            for piece in [
                Piece::Straight { len },
                Piece::Grade {
                    len,
                    pitch_delta: -0.1,
                },
                Piece::Shift { len, across: 1.2 },
                Piece::Drop {
                    drop_angle: 0.3,
                    ramp_len: 15.0,
                    hold_len: len,
                },
                Piece::Arc {
                    radius: 20.0 + len,
                    angle: -2.0,
                    bank_in: 0.3,
                },
                Piece::Bend {
                    radius: 18.0,
                    angle: 3.0,
                    bank: 0.9,
                    pull: 0.17,
                    ease: 12.0,
                    lead_len: 0.0,
                    lead_radius: 0.0,
                },
            ] {
                let (samples, end) = Turtle::integrate(start, &piece);
                assert_eq!(Turtle::end(start, &piece), end, "{piece:?}");
                assert_eq!(samples.last().unwrap().frame.pos, end.pos, "{piece:?}");
            }
        }
    }

    #[test]
    fn curvature_is_continuous_across_joins_and_within_pieces() {
        let mut state = TurtleState::new(DVec3::ZERO, 0.0, -0.05);
        let pieces = [
            Piece::Straight { len: 20.0 },
            Piece::Arc {
                radius: 30.0,
                angle: 1.2,
                bank_in: 0.0,
            },
            Piece::Drop {
                drop_angle: 0.3,
                ramp_len: 15.0,
                hold_len: 20.0,
            },
            Piece::Arc {
                radius: 25.0,
                angle: -2.0,
                bank_in: 0.0,
            },
        ];
        let mut all = Vec::new();
        for p in &pieces {
            let (mut s, end) = Turtle::integrate(state, p);
            if !all.is_empty() {
                s.remove(0);
            }
            all.append(&mut s);
            state = end;
        }
        for w in all.windows(2) {
            let dk = (w[1].frame.curvature - w[0].frame.curvature).length();
            // Linear ramps over 6 m to at most 1/25 per metre: ≤ 0.0017 per 0.25 m sample.
            assert!(dk < 0.002, "curvature jump {dk} at s={}", w[1].s);
        }
    }
}
