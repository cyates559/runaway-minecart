//! The planner's predicted speed band (SPEC §5.3): energy conservation along the planned profile
//! with the §4.4 losses and no brake. `lo` is a cart on four wheels with no lean (full rolling
//! resistance plus the scrub of an un-leaned cart), `hi` a cart on two wheels (the §4.4 two-wheel losses, no moment scrub).
//! The constants mirror `minecart_sim::SimParams::default()` (a test in that crate asserts it);
//! the planner must use fixed constants, not the live-tuned ones, or the plan would depend on
//! the tuning panel and the same seed would give a different mine.

// The same seed, the same mine on every machine: clippy.toml has the list, `crate::maths` the way.
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

use glam::DVec3;

use super::graph::Band;
use super::turtle::{frame_at, Frame, Sample};
use crate::maths;

/// Per-unit-mass along-track constants (SPEC §16).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpeedModel {
    pub gravity: f64,
    pub c_rr: f64,
    pub k_2w: f64,
    pub c_scrub: f64,
    /// Two-wheel flange scrub per unit normal load (§4.4 `c_tilt`).
    pub c_tilt: f64,
    pub c_drag: f64,
    pub mu_brake: f64,
    /// Centre-of-mass height, for the un-leaned cart's scrub (`x_eff = −h·f_r/f_u`).
    pub h: f64,
    /// Gauge half-width `b` and max weight shift `y_max`, for the two-wheel holdability test
    /// the hazard placement needs (SPEC §7.2, R6).
    pub b: f64,
    pub y_max: f64,
}

impl Default for SpeedModel {
    fn default() -> Self {
        Self {
            gravity: 9.81,
            c_rr: 0.012,
            k_2w: 0.8,
            c_scrub: 0.05,
            c_tilt: 0.0024,
            c_drag: 0.0025,
            mu_brake: 0.45,
            h: 0.55,
            b: 0.45,
            y_max: 0.6,
        }
    }
}

/// Which cart the model is predicting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rider {
    /// Four wheels, no lean, no brake (`v_lo`).
    Lo,
    /// Two wheels (`k_2w` rolling resistance plus the `c_tilt` flange scrub, no moment scrub),
    /// no brake (`v_hi`).
    Hi,
    /// Four wheels, no lean, full brake (`v_brk`).
    Brake,
}

/// Time step for the model's time integrations (braking), seconds.
const BRAKE_DT: f64 = 0.02;

impl SpeedModel {
    pub fn gravity_vec(&self) -> DVec3 {
        DVec3::new(0.0, -self.gravity, 0.0)
    }

    /// Specific force components `(f_r, f_u)` at speed `v` on `frame` (SPEC §4.2).
    pub fn specific_force(&self, frame: &Frame, v: f64) -> (f64, f64) {
        let g = self.gravity_vec();
        let c = v * v * frame.curvature;
        (
            g.dot(frame.right) - c.dot(frame.right),
            g.dot(frame.up) - c.dot(frame.up),
        )
    }

    /// Tilt of the effective gravity in the track frame, radians, unsigned. `π/2` once the
    /// cart would lift off.
    pub fn tilt(&self, frame: &Frame, v: f64) -> f64 {
        let (f_r, f_u) = self.specific_force(frame, v);
        maths::atan2(f_r.abs(), (-f_u).max(0.0))
    }

    /// The weight shift that balances roll `phi` (unsigned, toward the lifted side) with the
    /// wheels on `lift_side` (+1 = the right wheels up, pivot on the left rail; −1 = the left
    /// wheels up, pivot on the right rail) at speed `v` on `frame` (SPEC §4.3: `y_bal = p −
    /// h·tan(φ + θ)`, signed). `None` when no lean within `±y_max` balances it.
    pub fn balance_lean(&self, frame: &Frame, v: f64, lift_side: f64, phi: f64) -> Option<f64> {
        let (f_r, f_u) = self.specific_force(frame, v);
        if f_u >= -1e-6 {
            return None;
        }
        // Pivot on the rail opposite the lifted wheels; φ is signed like the sim's (positive
        // lifts the left wheels, i.e. lift_side = −1).
        let pivot_x = -lift_side * self.b;
        let phi_signed = -lift_side * phi;
        let theta = maths::atan2(f_r, -f_u);
        let a = phi_signed + theta;
        if a.abs() >= std::f64::consts::FRAC_PI_2 {
            return None;
        }
        let y = pivot_x - self.h * maths::tan(a);
        (y.abs() <= self.y_max).then_some(y)
    }

    /// SPEC §7.2's startable-and-holdable test for lifting the wheels on `lift_side` to a roll
    /// of `phi` at speed `v`: the lift can be started (`|y_bal(0⁺)| ≤ 0.8·y_max`) and the pose
    /// held (`|y_bal(φ)| ≤ 0.8·y_max`).
    pub fn pose_holdable(&self, frame: &Frame, v: f64, lift_side: f64, phi: f64) -> bool {
        let limit = 0.8 * self.y_max;
        let ok = |y: Option<f64>| y.is_some_and(|y| y.abs() <= limit);
        ok(self.balance_lean(frame, v, lift_side, 0.0))
            && ok(self.balance_lean(frame, v, lift_side, phi))
    }

    /// Along-track acceleration for a forward-moving cart (m/s²), with the friction terms
    /// scaled by `friction_scale`.
    pub fn accel(&self, frame: &Frame, v: f64, friction_scale: f64, rider: Rider) -> f64 {
        let (f_r, f_u) = self.specific_force(frame, v);
        let n = (-f_u).max(0.0);
        let along = self.gravity_vec().dot(frame.tangent);
        let drag = -self.c_drag * v * v.abs();
        let scrub = if f_u < -1e-6 {
            self.c_scrub * (self.h * f_r / f_u).abs() * n
        } else {
            0.0
        };
        let friction = match rider {
            Rider::Lo => self.c_rr * n + scrub,
            Rider::Hi => (self.c_rr * self.k_2w + self.c_tilt) * n,
            Rider::Brake => (self.c_rr + self.mu_brake) * n + scrub,
        };
        along + drag - friction_scale * friction
    }

    /// Integrate the band along `samples` from `start` at the first sample. Returns one band
    /// per sample. Friction never reverses the cart: a stalled prediction stays at zero.
    pub fn integrate(&self, samples: &[Sample], start: Band, friction_scale: f64) -> Vec<Band> {
        let mut out = Vec::with_capacity(samples.len());
        let mut band = start;
        out.push(band);
        for w in samples.windows(2) {
            let ds = w[1].s - w[0].s;
            let frame = &w[0].frame;
            let advance = |v: f64, rider: Rider| -> f64 {
                let a = self.accel(frame, v, friction_scale, rider);
                let v2 = v * v + 2.0 * a * ds;
                if v2 <= 0.0 {
                    0.0
                } else {
                    v2.sqrt()
                }
            };
            band = Band {
                lo: advance(band.lo, Rider::Lo),
                hi: advance(band.hi, Rider::Hi),
            };
            out.push(band);
        }
        out
    }

    /// Speed after braking fully for `t` seconds from `v0` on a straight at `pitch` (SPEC §5.3
    /// `v_brk`).
    pub fn brake_from(&self, v0: f64, pitch: f64, t: f64, friction_scale: f64) -> f64 {
        let frame = frame_at(DVec3::ZERO, 0.0, pitch, 0.0, 0.0, 0.0);
        let mut v = v0;
        let mut elapsed = 0.0;
        while elapsed < t && v > 0.0 {
            let dt = BRAKE_DT.min(t - elapsed);
            v = (v + self.accel(&frame, v, friction_scale, Rider::Brake) * dt).max(0.0);
            elapsed += dt;
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::track::{Piece, Track, TurtleState};

    fn straight(pitch_deg: f64, len: f64) -> Track {
        let mut src = crate::track::RepeatingSource::new(
            vec![Piece::Straight { len }],
            TurtleState::new(DVec3::ZERO, 0.0, pitch_deg.to_radians()),
        );
        let mut track = Track::new();
        src.extend_to(&mut track, len);
        track
    }

    #[test]
    fn band_reaches_the_analytic_terminal_speed() {
        let m = SpeedModel::default();
        let track = straight(-3.0, 4000.0);
        let seg = track.segments().next().unwrap();
        let bands = m.integrate(&seg.samples, Band::default(), 1.0);
        let th = 3.0f64.to_radians();
        let g = m.gravity;
        let v_lo = ((g * th.sin() - m.c_rr * g * th.cos()) / m.c_drag).sqrt();
        let v_hi = ((g * th.sin() - (m.c_rr * m.k_2w + m.c_tilt) * g * th.cos()) / m.c_drag).sqrt();
        let last = bands.last().unwrap();
        assert!((last.lo - v_lo).abs() < 0.02, "lo {} vs {v_lo}", last.lo);
        assert!((last.hi - v_hi).abs() < 0.02, "hi {} vs {v_hi}", last.hi);
        // With the default c_tilt the two riders tie on a straight (no moment scrub there).
        assert!(last.hi >= last.lo - 1e-9);
        // From rest the speed grows monotonically on a constant slope.
        assert!(bands.windows(2).all(|w| w[1].lo >= w[0].lo - 1e-9));
    }

    #[test]
    fn a_climb_can_stall_the_prediction() {
        let m = SpeedModel::default();
        let track = straight(10.0, 200.0);
        let seg = track.segments().next().unwrap();
        let bands = m.integrate(&seg.samples, Band { lo: 5.0, hi: 5.0 }, 1.0);
        assert_eq!(bands.last().unwrap().lo, 0.0);
    }

    #[test]
    fn braking_matches_the_flat_stopping_time() {
        let m = SpeedModel::default();
        // On a flat, (c_rr + μ)·g ≈ 4.53 m/s²: 10 m/s stops in ≈ 2.2 s; after 1 s ≈ 5.5 m/s.
        let v = m.brake_from(10.0, 0.0, 1.0, 1.0);
        assert!((v - (10.0 - (0.012 + 0.45) * 9.81)).abs() < 0.3, "v={v}");
        assert_eq!(m.brake_from(10.0, 0.0, 5.0, 1.0), 0.0);
        // Reduced friction brakes less.
        assert!(m.brake_from(10.0, 0.0, 1.0, 0.7) > v);
    }

    /// In a left curve lifting the inner (left) wheels takes less lean than on a straight and
    /// lifting the outer wheels cannot be started once the tilt passes a few degrees (SPEC
    /// §4.3, review-4's note on the gap rail choice).
    #[test]
    fn holdability_prefers_the_inner_rail_in_curves() {
        let m = SpeedModel::default();
        let flat = frame_at(DVec3::ZERO, 0.0, 0.0, 0.0, 0.0, 0.0);
        let phi = 15.0_f64.to_radians();
        // Straight: both sides holdable; the start needs y = b = 0.45 ≤ 0.48.
        assert!(m.pose_holdable(&flat, 15.0, -1.0, phi));
        assert!(m.pose_holdable(&flat, 15.0, 1.0, phi));
        let y0 = m.balance_lean(&flat, 15.0, -1.0, 0.0).unwrap();
        assert!((y0 - m.b).abs() < 1e-9);
        let y1 = m.balance_lean(&flat, 15.0, -1.0, phi).unwrap();
        assert!((y1 - (m.b - m.h * phi.tan())).abs() < 1e-9);
        // Left turn (curvature toward −X) at a tilt of ≈ 25°.
        let v: f64 = 15.0;
        let radius = v * v / (9.81 * 25.0_f64.to_radians().tan());
        let left = frame_at(DVec3::ZERO, 0.0, 0.0, 0.0, 1.0 / radius, 0.0);
        assert!(
            m.pose_holdable(&left, v, -1.0, phi),
            "inner wheels lift easily"
        );
        assert!(
            !m.pose_holdable(&left, v, 1.0, phi),
            "outer wheels cannot be started"
        );
        let y_in = m.balance_lean(&left, v, -1.0, 0.0).unwrap();
        assert!(y_in < y0, "less lean than on the straight: {y_in} vs {y0}");
    }

    #[test]
    fn tilt_is_the_effective_gravity_angle() {
        let m = SpeedModel::default();
        let mut src = crate::track::RepeatingSource::new(
            vec![Piece::Arc {
                radius: 30.0,
                angle: 3.0,
                bank_in: 0.0,
            }],
            TurtleState::new(DVec3::ZERO, 0.0, 0.0),
        );
        let mut track = Track::new();
        src.extend_to(&mut track, 10.0);
        let frame = track.eval(track.s_end().unwrap() / 2.0).unwrap();
        let v: f64 = 15.0;
        let expect = (v * v / 30.0 / 9.81).atan();
        assert!((m.tilt(&frame, v) - expect).abs() < 1e-9);
        assert!(m.tilt(&frame, 0.0).abs() < 1e-12);
    }
}
