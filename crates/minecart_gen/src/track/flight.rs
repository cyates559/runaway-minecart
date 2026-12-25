//! Ballistic flight over a run of samples (SPEC §4.5), used by the planner to make sure an
//! airtime piece lands inside itself (SPEC §5.3 "Airborne only on straights"). The sim's
//! Airborne mode uses the same [`ballistic_step`], so the planner's prediction and the cart's
//! flight agree.

// The new mine asks it too: the same on every machine (clippy.toml).
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

use glam::DVec3;

use super::graph::eval_samples_alike;
use super::speed::SpeedModel;
use super::turtle::Sample;

/// Fixed-step size the flight is integrated with (the sim's 120 Hz).
pub const FLIGHT_DT: f64 = 1.0 / 120.0;

/// Longest flight the check follows before giving up, seconds.
const MAX_AIR_TIME: f64 = 20.0;

/// One semi-implicit Euler step of a point mass: gravity into the velocity, velocity into the
/// position, and the along-track coordinate advanced by the velocity's component along the
/// track tangent at the *previous* `s`.
pub fn ballistic_step(
    pos: &mut DVec3,
    vel: &mut DVec3,
    s: &mut f64,
    tangent_at_s: DVec3,
    gravity: f64,
    dt: f64,
) {
    vel.y -= gravity * dt;
    *pos += *vel * dt;
    *s += vel.dot(tangent_at_s) * dt;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightOutcome {
    pub s_lift: f64,
    pub s_land: f64,
    pub air_time: f64,
    /// Normal speed into the track at landing, m/s (positive).
    pub impact: f64,
    /// Greatest height above the track during the flight, metres.
    pub max_height: f64,
    /// Lateral offset from the rails at landing, metres (zero on straights).
    pub lateral: f64,
}

/// First sample at which the cart would lift off (`f_u ≥ 0`) when travelling at `v_at(i)`.
pub fn first_lift_off(
    model: &SpeedModel,
    samples: &[Sample],
    v_at: impl Fn(usize) -> f64,
) -> Option<usize> {
    samples
        .iter()
        .enumerate()
        .find(|(i, smp)| model.specific_force(&smp.frame, v_at(*i)).1 >= 0.0)
        .map(|(i, _)| i)
}

/// Fly from sample `i_lift` at along-track speed `v` until the cart meets the track again.
/// `None` if it leaves the sampled run (the landing would be on whatever comes next, which the
/// planner cannot vouch for).
pub fn simulate_flight(
    gravity: f64,
    samples: &[Sample],
    i_lift: usize,
    v: f64,
) -> Option<FlightOutcome> {
    simulate_flight_path(gravity, samples, i_lift, v).map(|(out, _)| out)
}

/// [`simulate_flight`] with the path: the height of the rail-plane reference point above the
/// track at each flight step, `(s, height)` in `s` order, from the lift-off (0 m) to the
/// landing (0 m). The density field raises the tunnel over it (SPEC §6.1, user 2026-12-16:
/// the tub clipped the ceiling over a crest).
pub fn simulate_flight_path(
    gravity: f64,
    samples: &[Sample],
    i_lift: usize,
    v: f64,
) -> Option<(FlightOutcome, Vec<(f64, f64)>)> {
    let start = &samples[i_lift];
    let s_end = samples.last()?.s;
    let mut pos = start.frame.pos;
    let mut vel = start.frame.tangent * v;
    let mut s = start.s;
    let mut t = 0.0;
    let mut max_height = 0.0f64;
    let mut path = vec![(start.s, 0.0)];
    while t < MAX_AIR_TIME {
        let tangent = eval_samples_alike(samples, s).tangent;
        ballistic_step(&mut pos, &mut vel, &mut s, tangent, gravity, FLIGHT_DT);
        t += FLIGHT_DT;
        if s > s_end {
            return None;
        }
        let frame = eval_samples_alike(samples, s);
        let rel = pos - frame.pos;
        let height = rel.dot(frame.up);
        max_height = max_height.max(height);
        path.push((s, height.max(0.0)));
        let v_normal = vel.dot(frame.up);
        if height <= 0.0 && v_normal < 0.0 {
            let out = FlightOutcome {
                s_lift: start.s,
                s_land: s,
                air_time: t,
                impact: -v_normal,
                max_height,
                lateral: rel.dot(frame.right),
            };
            return Some((out, path));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::track::{Piece, Track, TurtleState};

    #[test]
    fn a_fast_crest_lifts_and_lands_in_its_runout_and_a_slow_one_does_not_lift() {
        let model = SpeedModel::default();
        let piece = Piece::Crest {
            angle: 10.0_f64.to_radians(),
            up_len: 25.0,
            over_len: 10.0,
            runout_len: 40.0,
        };
        let mut src = crate::track::RepeatingSource::new(
            vec![piece],
            TurtleState::new(DVec3::ZERO, 0.0, -3.0_f64.to_radians()),
        );
        let mut track = Track::new();
        src.extend_to(&mut track, 10.0);
        let seg = track.segments().next().unwrap();
        // Apex curvature 2·10° / 8 m = 0.0436 /m → lift-off above √(g/κ) ≈ 15 m/s.
        let v_fast = 22.0;
        let i = first_lift_off(&model, &seg.samples, |_| v_fast).expect("lifts off");
        let s_lift = seg.samples[i].s;
        assert!(
            s_lift > 25.0 && s_lift < 35.0,
            "lift-off at the apex: {s_lift}"
        );
        let out = simulate_flight(model.gravity, &seg.samples, i, v_fast).expect("lands");
        assert!(out.s_land > out.s_lift + 5.0, "{out:?}");
        assert!(out.s_land < seg.s_end(), "{out:?}");
        assert!(out.air_time > 0.4 && out.air_time < 2.0, "{out:?}");
        assert!(out.impact > 1.0, "{out:?}");
        assert!(out.lateral.abs() < 1e-6, "straight piece: no drift");
        // Below the lift-off speed the cart never leaves the rails.
        assert!(first_lift_off(&model, &seg.samples, |_| 10.0).is_none());
    }

    #[test]
    fn flight_leaving_the_run_is_reported() {
        let model = SpeedModel::default();
        let piece = Piece::Crest {
            angle: 12.0_f64.to_radians(),
            up_len: 25.0,
            over_len: 8.0,
            runout_len: 0.0,
        };
        let (samples, _) =
            crate::track::Turtle::integrate(TurtleState::new(DVec3::ZERO, 0.0, 0.0), &piece);
        let v = 30.0;
        let i = first_lift_off(&model, &samples, |_| v).unwrap();
        assert!(simulate_flight(model.gravity, &samples, i, v).is_none());
    }

    #[test]
    fn free_fall_matches_the_closed_form() {
        // A horizontal launch over a flat run far below: after t seconds the drop is ½gt².
        let g = 9.81;
        let mut pos = DVec3::ZERO;
        let mut vel = DVec3::new(0.0, 0.0, -10.0);
        let mut s = 0.0;
        let n = 120;
        for _ in 0..n {
            ballistic_step(&mut pos, &mut vel, &mut s, DVec3::NEG_Z, g, FLIGHT_DT);
        }
        let t = n as f64 * FLIGHT_DT;
        // Semi-implicit Euler overshoots ½gt² by ½g·t·dt.
        assert!((pos.y + 0.5 * g * t * t).abs() < 0.5 * g * t * FLIGHT_DT + 1e-9);
        assert!((s - 10.0).abs() < 1e-9);
    }
}
