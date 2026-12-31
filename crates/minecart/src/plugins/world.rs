//! The f64 → f32 boundary and the floating origin (SPEC §6.4, R9). Generation and simulation
//! work in f64 world coordinates; everything rendered is expressed relative to
//! [`WorldOffset`]. When the cart is more than `rebase_at` metres from the render origin, the
//! origin moves to the cart: every entity marked [`Rebase`] (segment roots, terrain chunks,
//! the camera, the sparks) is shifted by the same exact vector in one fixed step, and
//! everything else recomputes its transform from f64 every frame anyway. Only while the cart
//! is on the rails: never in the air or during a crash (Avian bodies must not be teleported).

use bevy::prelude::*;
use glam::DVec3;

use super::cart::{CartSim, CartStepSet};
use super::derail::{Crash, DerailSet};

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldOffset>()
            .init_resource::<Paused>()
            .init_resource::<RebaseSettings>()
            .init_resource::<Pace>()
            .add_systems(Startup, (apply_cli, set_pace))
            .add_systems(
                FixedUpdate,
                rebase_origin
                    .in_set(RebaseSet)
                    .after(CartStepSet)
                    .before(DerailSet),
            );
    }
}

/// `FixedUpdate` set where the origin may move: after the cart step, before a crash of this
/// step spawns its ragdoll (which then uses the new offset).
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RebaseSet;

/// Render origin in generation coordinates (SPEC §6.4).
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct WorldOffset(pub DVec3);

impl WorldOffset {
    /// Convert a generation-space point to render space.
    pub fn render(&self, p: DVec3) -> Vec3 {
        (p - self.0).as_vec3()
    }
}

/// Marker: this entity's `Transform` is in render space and must shift when the origin moves.
/// Entities that recompute their transform from f64 every frame (the cart, the runaway's
/// drawn cart, the gizmos) do not need it; a crash's ragdoll never sees a rebase.
#[derive(Component)]
pub struct Rebase;

/// `rebase_at`: how far the cart may get from the render origin before it moves (SPEC §6.4:
/// 1 km; `--rebase-at` sets a short distance to watch it happen).
#[derive(Resource, Debug, Clone, Copy)]
pub struct RebaseSettings {
    pub rebase_at: f64,
    pub count: u64,
}

impl Default for RebaseSettings {
    fn default() -> Self {
        Self {
            rebase_at: 1000.0,
            count: 0,
        }
    }
}

fn apply_cli(cli: Res<crate::CliOptions>, mut settings: ResMut<RebaseSettings>) {
    if let Some(m) = cli.rebase_at {
        settings.rebase_at = m;
    }
}

/// How fast `Time<Virtual>` runs while nothing slows it down: 1, or less where there is to be
/// time to look (`--pace`; a place of the mine by itself is ridden at [`super::place::PACE`]). Only the
/// F2 panel changes it during a ride (user, 2026-12-29: "that would be something I'd only want to
/// access from developer tools, it's cheating imo").
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Pace(pub f32);

impl Default for Pace {
    fn default() -> Self {
        Self(1.0)
    }
}

/// Esc / Start freezes the simulation (the visuals keep drawing).
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct Paused(pub bool);

fn set_pace(pace: Res<Pace>, mut virt: ResMut<Time<Virtual>>) {
    virt.set_relative_speed(pace.0);
}

/// Move the render origin to the cart once it is `rebase_at` away, while on the rails and
/// with no crash live. The new origin is snapped to whole metres so the shift is exact in
/// f32 and nothing drifts.
#[allow(clippy::too_many_arguments)]
fn rebase_origin(
    mut offset: ResMut<WorldOffset>,
    mut settings: ResMut<RebaseSettings>,
    sim: Res<CartSim>,
    crash: Res<Crash>,
    track: Res<super::track::TrackState>,
    mut rebased: Query<&mut Transform, With<Rebase>>,
    mut camera: Query<&mut super::camera::ChaseCamera>,
    mut sparks: Option<ResMut<super::sparks::Sparks>>,
) {
    if settings.rebase_at <= 0.0
        || crash.active()
        || sim.derailed_at.is_some()
        || sim.cur.mode != minecart_sim::Mode::OnRail
    {
        return;
    }
    let Some(frame) = track.track.eval(sim.cur.s) else {
        return;
    };
    if frame.pos.distance(offset.0) < settings.rebase_at {
        return;
    }
    let new_origin = frame.pos.round();
    let delta = (new_origin - offset.0).as_vec3();
    offset.0 = new_origin;
    settings.count += 1;
    let mut n = 0;
    for mut t in &mut rebased {
        t.translation -= delta;
        n += 1;
    }
    for mut cam in &mut camera {
        cam.shift(delta);
    }
    if let Some(sparks) = sparks.as_mut() {
        sparks.shift(delta);
    }
    info!(
        "floating origin: rebase #{} to {:?} at s = {:.0} m ({n} entities shifted by {:.0} m)",
        settings.count,
        new_origin,
        sim.cur.s,
        delta.length()
    );
}
