//! Cart simulation (SPEC §4). R1 scope: the along-track sim of §4.4 with gravity, rolling
//! resistance, drag and brake. No roll yet (`φ ≡ 0`, `y ≡ 0`, `pivot = Both`) and lift-off is
//! ignored (`f_u` is clamped to the track). Bevy-free, f64.

use glam::DVec3;
use minecart_gen::track::{Frame, Track};

/// Physics constants from SPEC §16, per unit mass. All live-editable from R2 on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimParams {
    pub gravity: f64,
    /// Rolling resistance `c_rr`.
    pub c_rr: f64,
    /// Air drag `c_drag`.
    pub c_drag: f64,
    /// Brake shoe `μ_brake`.
    pub mu_brake: f64,
}

impl Default for SimParams {
    fn default() -> Self {
        Self {
            gravity: 9.81,
            c_rr: 0.012,
            c_drag: 0.0025,
            mu_brake: 0.35,
        }
    }
}

impl SimParams {
    pub fn gravity_vec(&self) -> DVec3 {
        DVec3::new(0.0, -self.gravity, 0.0)
    }
}

/// Player input for one step.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct CartInput {
    /// Lean `u ∈ [-1, 1]`. Read and displayed in R1, acts from R2.
    pub lean: f64,
    /// Brake `β ∈ [0, 1]`.
    pub brake: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    OnRail,
    Airborne,
    Derailed,
}

/// Cart state. Roll state (`y`, `φ`, `pivot`) arrives in R2.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CartState {
    pub mode: Mode,
    /// Arc length along the chosen path, metres.
    pub s: f64,
    /// Along-track speed, m/s. Negative means rolling backward.
    pub v: f64,
    /// Furthest `s` reached (SPEC §11 distance score).
    pub s_max: f64,
}

impl CartState {
    pub fn at_rest(s: f64) -> Self {
        Self {
            mode: Mode::OnRail,
            s,
            v: 0.0,
            s_max: s,
        }
    }
}

/// Diagnostics from one step, for the HUD and debug gizmos.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct StepReport {
    /// Specific force along `n_up` (negative = pressed into the track).
    pub f_u: f64,
    /// Specific force along `r`.
    pub f_r: f64,
    /// Normal load `N = |f_u|` used for friction.
    pub normal: f64,
    /// Acceleration along the track this step, m/s².
    pub accel: f64,
    /// True when the track had no frame at the cart's `s` (the chain was not extended far enough).
    pub off_track: bool,
}

/// Advance the cart by `dt` seconds on `track`.
pub fn step(
    state: &mut CartState,
    input: &CartInput,
    params: &SimParams,
    track: &Track,
    dt: f64,
) -> StepReport {
    if state.mode != Mode::OnRail {
        return StepReport::default();
    }
    let Some(frame) = track.eval(state.s) else {
        return StepReport {
            off_track: true,
            ..StepReport::default()
        };
    };
    let report = step_on_frame(state, input, params, &frame, dt);
    // Keep s on the live chain if the end was overrun this step.
    if let Some(end) = track.s_end() {
        if state.s > end {
            state.s = end;
        }
    }
    report
}

/// The §4.4 integration against a single track frame (useful for tests and for stepping with
/// an analytic track).
pub fn step_on_frame(
    state: &mut CartState,
    input: &CartInput,
    params: &SimParams,
    frame: &Frame,
    dt: f64,
) -> StepReport {
    let g = params.gravity_vec();
    let v = state.v;
    // Specific force f = g − a, a = (dv/dt)·t + v²κ. The tangential part has no component on
    // n_up or r, so f_u and f_r don't need dv/dt.
    let centripetal = v * v * frame.curvature;
    let f_u = g.dot(frame.up) - centripetal.dot(frame.up);
    let f_r = g.dot(frame.right) - centripetal.dot(frame.right);
    // R1: lift-off ignored, clamp so the cart stays pressed onto the track.
    let normal = (-f_u).max(0.0);

    let brake = input.brake.clamp(0.0, 1.0);
    let along = g.dot(frame.tangent);
    let drag = -params.c_drag * v * v.abs();
    // Dissipative terms that act against motion and may never reverse it within a step.
    let friction = (params.c_rr + params.mu_brake * brake) * normal;

    let v1 = v + (along + drag) * dt;
    let fric_dv = friction * dt;
    let v2 = if v1.abs() <= fric_dv {
        0.0
    } else {
        v1 - v1.signum() * fric_dv
    };
    state.v = v2;
    state.s += v2 * dt;
    if state.s > state.s_max {
        state.s_max = state.s;
    }
    StepReport {
        f_u,
        f_r,
        normal,
        accel: (v2 - v) / dt,
        off_track: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecart_gen::track::{Piece, RepeatingSource, TurtleState};

    const DT: f64 = 1.0 / 120.0;

    fn straight(pitch_deg: f64, len: f64) -> Track {
        let mut src = RepeatingSource::new(
            vec![Piece::Straight { len }],
            TurtleState::new(DVec3::ZERO, 0.0, pitch_deg.to_radians()),
        );
        let mut track = Track::new();
        src.extend_to(&mut track, len);
        track
    }

    #[test]
    fn rolls_down_a_slope_toward_terminal_speed() {
        let track = straight(-3.0, 5000.0);
        let params = SimParams::default();
        let mut st = CartState::at_rest(0.0);
        let input = CartInput::default();
        let mut last_v = 0.0;
        for _ in 0..(240.0 / DT) as usize {
            step(&mut st, &input, &params, &track, DT);
            last_v = st.v;
        }
        // Analytic terminal speed on a 3° slope: g sin3° − c_rr g cos3° = c_drag v².
        let g = 9.81;
        let th = 3.0f64.to_radians();
        let v_term = ((g * th.sin() - 0.012 * g * th.cos()) / 0.0025).sqrt();
        assert!(
            (last_v - v_term).abs() < 0.05,
            "v={last_v} vs terminal {v_term}"
        );
        assert!(st.s > 500.0);
        assert_eq!(st.s_max, st.s);
    }

    #[test]
    fn brake_stops_the_cart_and_never_reverses_it() {
        let track = straight(0.0, 1000.0);
        let params = SimParams::default();
        let mut st = CartState {
            mode: Mode::OnRail,
            s: 10.0,
            v: 10.0,
            s_max: 10.0,
        };
        let input = CartInput {
            lean: 0.0,
            brake: 1.0,
        };
        let mut steps = 0;
        while st.v > 0.0 && steps < 10_000 {
            step(&mut st, &input, &params, &track, DT);
            steps += 1;
        }
        assert_eq!(st.v, 0.0, "came to rest");
        // Deceleration on a flat: (c_rr + μ)·g ≈ 3.55 m/s² → 10 m/s stops in ≈ 2.8 s.
        let t = steps as f64 * DT;
        assert!(
            (t - 10.0 / ((0.012 + 0.35) * 9.81)).abs() < 0.1,
            "stop time {t}"
        );
        // And stays at rest on a flat.
        for _ in 0..240 {
            step(&mut st, &input, &params, &track, DT);
        }
        assert_eq!(st.v, 0.0);
    }

    #[test]
    fn rolls_backward_up_a_climb() {
        // A climb (positive pitch), cart launched up it slowly: it slows, stops and rolls back.
        let track = straight(10.0, 1000.0);
        let params = SimParams::default();
        let mut st = CartState {
            mode: Mode::OnRail,
            s: 100.0,
            v: 3.0,
            s_max: 100.0,
        };
        let input = CartInput::default();
        for _ in 0..(5.0 / DT) as usize {
            step(&mut st, &input, &params, &track, DT);
        }
        assert!(st.v < -1.0, "rolling back, v={}", st.v);
        assert!(
            st.s_max > 100.0 && st.s < st.s_max,
            "furthest point is kept"
        );
    }

    #[test]
    fn curves_add_centripetal_load() {
        let mut src = RepeatingSource::new(
            vec![Piece::Arc {
                radius: 20.0,
                angle: 3.0,
                bank_in: 0.0,
            }],
            TurtleState::new(DVec3::ZERO, 0.0, 0.0),
        );
        let mut track = Track::new();
        src.extend_to(&mut track, 10.0);
        let params = SimParams::default();
        // Mid-arc, flat track: f_u = −g (curvature is horizontal) and f_r = −v²/R toward the
        // outside (right, for a left turn).
        let s_mid = track.s_end().unwrap() / 2.0;
        let mut st = CartState {
            mode: Mode::OnRail,
            s: s_mid,
            v: 10.0,
            s_max: s_mid,
        };
        let rep = step(&mut st, &CartInput::default(), &params, &track, DT);
        assert!((rep.f_u + 9.81).abs() < 1e-6, "f_u={}", rep.f_u);
        assert!((rep.f_r - 100.0 / 20.0).abs() < 1e-6, "f_r={}", rep.f_r);
    }

    #[test]
    fn off_track_is_reported_not_panicked() {
        let track = Track::new();
        let mut st = CartState::at_rest(0.0);
        let rep = step(
            &mut st,
            &CartInput::default(),
            &SimParams::default(),
            &track,
            DT,
        );
        assert!(rep.off_track);
    }
}
