//! Debug gizmos (SPEC §14), toggled with **F3**: track frame axes, the specific-force vector,
//! the centre of mass, the pivot rail, the `φ` arc and the `M_unbalanced` bar (R2); the
//! planner's survivable speed window and predicted band at every turning piece ahead, the
//! predicted lift-off / landing of airtime pieces, and the flight velocity (R3); the branch kind
//! and `ρ` floating over each branch start of the switches ahead (R5); every hazard ahead with
//! its reaction-time line: from where the planner verified its tell is in sight to the point
//! where the player must act (R6, SPEC §14 "hazard tells with reaction-time lines").

use bevy::color::palettes::css;
use bevy::prelude::*;
use minecart_gen::track::{BranchKind, HazardKind};

use super::cart::{CartPose, CartSim, CartVisualSet};
use super::track::TrackState;
use super::world::WorldOffset;

pub struct GizmoPlugin;

impl Plugin for GizmoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DebugGizmos>().add_systems(
            Update,
            (
                toggle_gizmos,
                draw_gizmos.after(CartVisualSet),
                branch_labels.after(super::camera::CameraSet),
            ),
        );
    }
}

/// Where a branch's marker floats: this far past the frog along the branch (the two have
/// parted by a few metres there) and this high above the rails.
const BRANCH_MARK_ALONG: f64 = 28.0;
const BRANCH_MARK_UP: f64 = 2.6;
const BRANCH_MARK_RANGE: f64 = 320.0;

fn kind_color(kind: BranchKind) -> Srgba {
    match kind {
        BranchKind::Trunk => css::WHITE,
        BranchKind::Safe => css::LIMEGREEN,
        BranchKind::Rich => css::GOLD,
        BranchKind::Fast => css::ORANGE_RED,
        BranchKind::Trap => css::MEDIUM_PURPLE,
    }
}

/// A screen-space label over a world point (one UI text node per branch start / hazard ahead).
#[derive(Component)]
struct BranchLabel(u64);

fn hazard_color(kind: HazardKind) -> Srgba {
    match kind {
        HazardKind::OneSidedGap { .. } => css::DEEP_SKY_BLUE,
        HazardKind::FullGap => css::ORANGE,
        HazardKind::DeadEnd => css::MEDIUM_PURPLE,
        HazardKind::SideObstacle { .. } => css::GOLD,
        HazardKind::Block { .. } => css::RED,
    }
}

/// Branch kind and `ρ` floating over each open branch start ahead (R5 debug gizmo): a sphere
/// and a `ρ` bar in the kind's colour, plus a projected text label.
#[allow(clippy::too_many_arguments)]
fn branch_labels(
    on: Res<DebugGizmos>,
    pose: Option<Res<CartPose>>,
    track: Res<TrackState>,
    offset: Res<WorldOffset>,
    camera: Single<(&Camera, &GlobalTransform), With<super::camera::ChaseCamera>>,
    mut labels: Query<(Entity, &BranchLabel, &mut Node, &mut Text, &mut TextColor)>,
    mut commands: Commands,
    mut gizmos: Gizmos,
) {
    let (camera, cam_transform) = camera.into_inner();
    let s_cart = pose.as_ref().map_or(0.0, |p| p.s);
    let mut wanted: Vec<(u64, Vec3, String, Srgba)> = Vec::new();
    if on.0 {
        // Hazards (R6): a line along the rails from where the tell is first in sight to the
        // action point (the reaction-time window), spheres at the hazard's ends, a bar where
        // the tell itself starts, and a label.
        for seg in track.track.live_segments() {
            for hz in &seg.hazards {
                if hz.s1 < s_cart - 20.0 || hz.s0 > s_cart + BRANCH_MARK_RANGE {
                    continue;
                }
                let color = hazard_color(hz.kind);
                let at = |s: f64, up: f64| {
                    let f = track
                        .track
                        .eval(s.clamp(seg.s_start(), seg.s_end()))
                        .unwrap_or_else(|| seg.eval(s));
                    offset.render(f.pos + f.up * up)
                };
                // The reaction window runs back onto earlier segments: evaluate along the path.
                let mut s = hz.see_from_s.max(s_cart - 20.0);
                let mut prev = track
                    .track
                    .eval(s)
                    .map(|f| offset.render(f.pos + f.up * 0.45));
                while s < hz.act_s() {
                    s = (s + 2.0).min(hz.act_s());
                    if let Some(f) = track.track.eval(s) {
                        let p = offset.render(f.pos + f.up * 0.45);
                        if let Some(q) = prev {
                            gizmos.line(q, p, color.with_alpha(0.7));
                        }
                        prev = Some(p);
                    }
                }
                let a = at(hz.s0, 0.4);
                let b = at(hz.s1.min(seg.s_end()), 0.4);
                gizmos.sphere(Isometry3d::from_translation(a), 0.35, color);
                gizmos.sphere(Isometry3d::from_translation(b), 0.25, color.with_alpha(0.6));
                gizmos.line(a + Vec3::Y * 0.4, b + Vec3::Y * 0.4, color.with_alpha(0.5));
                let tell = at(hz.tell_s, 0.3);
                gizmos.line(tell, tell + Vec3::Y * 1.2, css::WHITE.with_alpha(0.8));
                // A side obstacle's killing rectangle in the cross-section at both ends (R7).
                if let Some(rect) = hz.obstacle_rect(1.2) {
                    for s in [hz.s0, hz.s1.min(seg.s_end())] {
                        let f = seg.eval(s);
                        let corner = |x: f64, y: f64| offset.render(f.pos + f.right * x + f.up * y);
                        let c = [
                            corner(rect.x0, rect.y0),
                            corner(rect.x1, rect.y0),
                            corner(rect.x1, rect.y1),
                            corner(rect.x0, rect.y1),
                        ];
                        for k in 0..4 {
                            gizmos.line(c[k], c[(k + 1) % 4], color);
                        }
                    }
                }
                wanted.push((
                    seg.id.0 ^ (hz.s0.to_bits().rotate_left(7)),
                    a + Vec3::Y * 1.0,
                    format!(
                        "{} {:.0} m, tell {:.1} s ahead (T {:.1} s)",
                        hz.name(),
                        hz.s1 - hz.s0,
                        hz.tell_dist() / hz.v_hi.max(0.1),
                        hz.t_react
                    ),
                    color,
                ));
            }
        }
        for seg in track.track.live_segments() {
            let Some(b) = seg.branch else { continue };
            if seg.s_start() < s_cart - 20.0 || seg.s_start() > s_cart + BRANCH_MARK_RANGE {
                continue;
            }
            let s = (seg.s_start() + BRANCH_MARK_ALONG).min(seg.s_end());
            let f = seg.eval(s);
            let base = offset.render(f.pos + f.up * BRANCH_MARK_UP);
            let color = kind_color(b.kind);
            gizmos.sphere(Isometry3d::from_translation(base), 0.3, color);
            gizmos.line(base, base + Vec3::Y * (1.5 * seg.info.rho as f32), color);
            // A line down to the rails so the marker reads as "this branch".
            gizmos.line(
                base,
                offset.render(f.pos + f.up * 0.3),
                color.with_alpha(0.4),
            );
            wanted.push((
                seg.id.0,
                base + Vec3::Y * 0.5,
                format!(
                    "{} {} rho {:.1}{}",
                    b.route.name(),
                    b.kind.name(),
                    seg.info.rho,
                    if b.default { " (default)" } else { "" }
                ),
                color,
            ));
        }
    }
    // Reuse label nodes by segment id; spawn missing ones; hide the rest.
    let mut used = Vec::new();
    for (entity, label, mut node, mut text, mut color) in &mut labels {
        match wanted.iter().find(|(id, ..)| *id == label.0) {
            Some((_, world, txt, col)) => {
                used.push(label.0);
                match camera.world_to_viewport(cam_transform, *world) {
                    Ok(p) => {
                        node.display = Display::Flex;
                        node.left = px(p.x - 40.0);
                        node.top = px(p.y - 12.0);
                        if text.0 != *txt {
                            text.0 = txt.clone();
                        }
                        color.0 = Color::from(*col);
                    }
                    Err(_) => node.display = Display::None,
                }
            }
            None => {
                commands.entity(entity).despawn();
            }
        }
    }
    for (id, _, txt, col) in wanted.iter().filter(|(id, ..)| !used.contains(id)) {
        commands.spawn((
            Name::new("Branch label"),
            BranchLabel(*id),
            Text::new(txt.clone()),
            TextFont {
                font_size: FontSize::Px(16.0),
                ..default()
            },
            TextColor(Color::from(*col)),
            Node {
                position_type: PositionType::Absolute,
                display: Display::None,
                ..default()
            },
        ));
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
