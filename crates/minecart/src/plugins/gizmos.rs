//! Debug gizmos (SPEC §14), toggled with **F3**: track frame axes, the specific-force vector,
//! the centre of mass, the pivot rail, the `φ` arc and the `M_unbalanced` bar (R2); the
//! planner's survivable speed window and predicted band at every turning piece ahead, the
//! predicted lift-off / landing of airtime pieces, and the flight velocity (R3).

use bevy::color::palettes::css;
use bevy::prelude::*;

use super::cart::{CartPose, CartSim, CartVisualSet};
use super::track::TrackState;
use super::world::WorldOffset;

pub struct GizmoPlugin;

impl Plugin for GizmoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DebugGizmos>()
            .add_systems(Update, (toggle_gizmos, draw_gizmos.after(CartVisualSet)));
    }
}

#[derive(Resource, Default)]
pub struct DebugGizmos(pub bool);

fn toggle_gizmos(keys: Res<ButtonInput<KeyCode>>, mut on: ResMut<DebugGizmos>) {
    if keys.just_pressed(KeyCode::F3) {
        on.0 = !on.0;
    }
}

/// Metres of gizmo per m/s² of specific force.
const FORCE_SCALE: f32 = 0.08;

fn draw_gizmos(
    on: Res<DebugGizmos>,
    pose: Option<Res<CartPose>>,
    sim: Res<CartSim>,
    track: Res<TrackState>,
    offset: Res<WorldOffset>,
    mut gizmos: Gizmos,
) {
    if !on.0 {
        return;
    }
    let Some(pose) = pose else { return };
    let f = &pose.frame;
    let origin = offset.render(f.pos);
    let right = f.right.as_vec3();
    let up = f.up.as_vec3();
    let tangent = f.tangent.as_vec3();

    // Track frame at the cart and every 5 m ahead for 40 m.
    for k in 0..=8 {
        let s = pose.s + 5.0 * k as f64;
        let Some(fr) = track.track.eval(s) else { break };
        let o = offset.render(fr.pos);
        gizmos.line(o, o + fr.right.as_vec3() * 1.0, css::RED);
        gizmos.line(o, o + fr.up.as_vec3() * 1.0, css::LIME);
        gizmos.line(o, o + fr.tangent.as_vec3() * 2.0, css::DODGER_BLUE);
    }

    let rep = &sim.report;
    let st = &sim.cur;
    let b = sim.params.b as f32;

    // Planner (R3 checklist): at every turning piece ahead a speed ruler 2.2 m above the rails
    // at the piece start: white 0–45 m/s baseline, green = survivable window at the piece's
    // tightest point, yellow = predicted band there, tick = the cart's speed now (red when
    // outside the window). A magenta dot marks the tightest point itself. Airtime pieces show
    // the predicted lift-off (orange) and landing (green) points.
    const RULER_SCALE: f32 = 0.06;
    let v_now = st.v as f32;
    for seg in track.track.segments() {
        if seg.s_start() < pose.s - 30.0 || seg.s_start() > pose.s + 250.0 {
            continue;
        }
        let info = &seg.info;
        if let Some((lo, hi)) = info.window {
            let f0 = seg.samples[0].frame;
            let r = f0.right.as_vec3();
            let u = f0.up.as_vec3();
            let o = offset.render(f0.pos) + u * 2.2;
            gizmos.line(o, o + r * (45.0 * RULER_SCALE), css::WHITE.with_alpha(0.4));
            gizmos.line(
                o + r * (lo as f32 * RULER_SCALE) + u * 0.08,
                o + r * (hi as f32 * RULER_SCALE) + u * 0.08,
                css::LIME,
            );
            let band = info.window_band;
            gizmos.line(
                o + r * (band.lo as f32 * RULER_SCALE) - u * 0.08,
                o + r * (band.hi as f32 * RULER_SCALE) - u * 0.08,
                css::YELLOW,
            );
            let ft = seg.eval(info.window_s);
            gizmos.sphere(
                Isometry3d::from_translation(offset.render(ft.pos) + ft.up.as_vec3() * 2.2),
                0.15,
                css::MAGENTA,
            );
            let ok = v_now >= lo as f32 && v_now <= hi as f32;
            let tick = o + r * (v_now * RULER_SCALE);
            gizmos.line(
                tick - u * 0.25,
                tick + u * 0.25,
                if ok { css::WHITE } else { css::RED },
            );
        }
        if let Some((s_lift, s_land)) = info.flight {
            for (s, color) in [(s_lift, css::ORANGE), (s_land, css::LIME)] {
                let f = seg.eval(s);
                let p = offset.render(f.pos) + f.up.as_vec3() * 0.3;
                gizmos.sphere(Isometry3d::from_translation(p), 0.25, color);
            }
        }
    }
    if let (true, Some(air)) = (pose.airborne, st.air) {
        let p = pose.body_pos;
        gizmos.arrow(p, p + air.vel.as_vec3() * 0.15, css::DEEP_SKY_BLUE);
        return;
    }

    // Centre of mass (cross-section coordinates → world) and the specific force acting on it.
    let com = origin + right * rep.com.0 as f32 + up * rep.com.1 as f32;
    gizmos.sphere(Isometry3d::from_translation(com), 0.06, css::YELLOW);
    let force = right * rep.f_r as f32 + up * rep.f_u as f32;
    gizmos.arrow(com, com + force * FORCE_SCALE, css::ORANGE);
    // Where that line meets the rail plane (x_eff) and the rails themselves.
    let x_eff = origin + right * rep.x_eff as f32;
    gizmos.line(com, x_eff, css::ORANGE.with_alpha(0.4));
    gizmos.sphere(Isometry3d::from_translation(x_eff), 0.05, css::ORANGE);
    for side in [-1.0, 1.0] {
        let p = origin + right * (side * b);
        let color = if (side > 0.0 && st.pivot == minecart_sim::Pivot::Right)
            || (side < 0.0 && st.pivot == minecart_sim::Pivot::Left)
        {
            css::MAGENTA
        } else {
            css::WHITE.with_alpha(0.5)
        };
        gizmos.line(p - tangent * 0.8, p + tangent * 0.8, color);
    }

    // φ arc about the pivot rail, from the rail plane up to the rolled "up".
    if let Some(px) = st.pivot.x(sim.params.b) {
        let pivot = origin + right * px as f32;
        let n = 12;
        let r = 0.6;
        let mut prev = pivot + up * r;
        for i in 1..=n {
            let a = st.phi as f32 * i as f32 / n as f32;
            // Clockwise from behind: up rotates toward +right for positive φ.
            let dir = up * a.cos() + right * a.sin();
            let p = pivot + dir * r;
            gizmos.line(prev, p, css::MAGENTA);
            prev = p;
        }
        if let Some(bal) = rep.phi_balance {
            let a = bal as f32;
            let dir = up * a.cos() + right * a.sin();
            gizmos.line(pivot, pivot + dir * 0.9, css::AQUA);
        }
        if let Some(t) = rep.phi_target {
            let a = t as f32;
            let dir = up * a.cos() + right * a.sin();
            gizmos.line(pivot, pivot + dir * 0.9, css::GREEN);
        }
    }

    // M_unbalanced bar along the ties, below the rails: length ∝ moment, toward its side.
    if st.pivot == minecart_sim::Pivot::Both {
        let bar = origin - up * 0.1 - tangent * 0.9;
        let len = (rep.m_unbalanced / (sim.params.b * sim.params.gravity)) as f32;
        gizmos.line(bar, bar + right * len, css::ORANGE_RED);
        gizmos.line(bar - up * 0.05, bar + up * 0.05, css::WHITE);
    }
}
