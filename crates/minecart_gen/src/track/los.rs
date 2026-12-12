//! Line of sight in the greybox (SPEC §7.1, R3 scope): a coarse ray from the eye to the target,
//! blocked wherever it leaves the tube that follows the track. The tube is the R1 greybox: a
//! cylinder of `tube_radius` around an axis `axis_height` above the rails in the *level* frame
//! (yaw and pitch only), which is how `track.rs` draws it. R9 replaces this with a ray against
//! the planned density.

use glam::DVec3;

use super::turtle::Sample;

/// Ray sampling step, metres.
const RAY_STEP: f64 = 1.0;
/// Only every n-th track sample is used as an axis point (0.5 m).
const AXIS_STRIDE: usize = 2;

/// Level (unbanked) up vector for a tangent.
pub fn level_up(tangent: DVec3) -> DVec3 {
    let right = tangent.cross(DVec3::Y).normalize_or_zero();
    let right = if right.length_squared() < 0.5 {
        DVec3::X
    } else {
        right
    };
    right.cross(tangent).normalize()
}

/// Is `target` visible from `eye` through the tube around `path` (samples in increasing `s`,
/// covering the stretch between the two)? The ray stays inside while every point along it is
/// within `tube_radius − margin` of the tube axis.
pub fn visible_through_tube(
    path: &[Sample],
    eye: DVec3,
    target: DVec3,
    tube_radius: f64,
    axis_height: f64,
    margin: f64,
) -> bool {
    if path.len() < 2 {
        return true;
    }
    let axis: Vec<DVec3> = path
        .iter()
        .step_by(AXIS_STRIDE)
        .map(|smp| smp.frame.pos + level_up(smp.frame.tangent) * axis_height)
        .collect();
    let limit2 = (tube_radius - margin).powi(2);
    let dist = eye.distance(target);
    let n = (dist / RAY_STEP).ceil().max(1.0) as usize;
    for k in 1..n {
        let p = eye.lerp(target, k as f64 / n as f64);
        let nearest2 = axis
            .iter()
            .map(|a| a.distance_squared(p))
            .fold(f64::INFINITY, f64::min);
        if nearest2 > limit2 {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::track::{Piece, Turtle, TurtleState};

    fn samples(pieces: &[Piece]) -> Vec<Sample> {
        let mut state = TurtleState::new(DVec3::ZERO, 0.0, 0.0);
        let mut all = Vec::new();
        for p in pieces {
            let (mut s, end) = Turtle::integrate(state, p);
            if !all.is_empty() {
                s.remove(0);
            }
            all.append(&mut s);
            state = end;
        }
        all
    }

    fn eye_and_target(path: &[Sample], s_eye: f64, s_target: f64) -> (DVec3, DVec3) {
        let at = |s: f64| crate::track::eval_samples(path, s);
        let e = at(s_eye);
        let t = at(s_target);
        (
            e.pos + level_up(e.tangent) * 2.4,
            t.pos + level_up(t.tangent) * 1.0,
        )
    }

    #[test]
    fn straights_are_visible_and_tight_curves_block() {
        let straight = samples(&[Piece::Straight { len: 200.0 }]);
        let (eye, target) = eye_and_target(&straight, 10.0, 190.0);
        assert!(visible_through_tube(&straight, eye, target, 3.5, 0.8, 0.3));

        // A 40 m radius curve: the far end of a 100 m arc is behind the wall.
        let curve = samples(&[Piece::Arc {
            radius: 40.0,
            angle: 2.5,
            bank_in: 0.0,
        }]);
        let (eye, target) = eye_and_target(&curve, 2.0, 100.0);
        assert!(!visible_through_tube(&curve, eye, target, 3.5, 0.8, 0.3));
        // The first 25 m of it are still in view (sight line ≈ 5.3·√R ≈ 33 m).
        let (eye, target) = eye_and_target(&curve, 2.0, 27.0);
        assert!(visible_through_tube(&curve, eye, target, 3.5, 0.8, 0.3));
    }
}
