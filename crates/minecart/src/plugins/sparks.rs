//! Sparks (user, R5 play-test): the cart's friction penalties made visible. Sparks fly from
//! the wheel flanges once the lean is past the balance point by the switch deadzone (the
//! switch's choice signal, so sparks mean exactly "this lean counts"), from the pivot wheels
//! while on two wheels (flange scrub), and from all four wheels under the brake. A deliberately plain
//! CPU particle system: one mesh of camera-facing streaks rebuilt every frame; R16 polishes.

use bevy::prelude::*;

use super::camera::ChaseCamera;
use super::cart::{CartBody, CartSim, CartVisualSet};
use super::cart_model::CartStyle;
use super::track::TrackState;
use super::world::Paused;
use minecart_sim::{choice_signal, Pivot};

pub struct SparksPlugin;

impl Plugin for SparksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Sparks>()
            .add_systems(Startup, setup_sparks)
            .add_systems(Update, update_sparks.after(CartVisualSet));
    }
}

/// Emission rates in sparks per second at 20 m/s (scaled by speed): per unit of lean past the
/// deadzone, per m/s² of scrub, on two wheels, and at full brake.
const RATE_LEAN: f32 = 90.0;
const RATE_SCRUB: f32 = 400.0;
const RATE_TWO_WHEELS: f32 = 50.0;
const RATE_BRAKE: f32 = 320.0;
const MAX_SPARKS: usize = 600;
const GRAVITY: f32 = 9.8;

struct Spark {
    pos: Vec3,
    vel: Vec3,
    life: f32,
    max_life: f32,
}

#[derive(Resource, Default)]
pub struct Sparks {
    particles: Vec<Spark>,
    mesh: Option<Handle<Mesh>>,
    /// Fractional sparks owed from the last frame (so low rates still emit).
    owed: f32,
    rng: u64,
}

fn setup_sparks(
    mut commands: Commands,
    mut sparks: ResMut<Sparks>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // A mesh with no vertices makes Bevy's allocator warn every frame (the R6 Gaia log flood;
    // 0.1 mm slivers are rounded away too), so the idle mesh is a 1 cm black sliver.
    let handle = meshes.add(sliver());
    sparks.mesh = Some(handle.clone());
    sparks.rng = 0x9E37_79B9_7F4A_7C15;
    commands.spawn((
        Name::new("Sparks"),
        Mesh3d(handle),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::WHITE,
            emissive: LinearRgba::rgb(1.0, 0.55, 0.2),
            unlit: true,
            ..default()
        })),
        Transform::IDENTITY,
        bevy::light::NotShadowCaster,
    ));
}

impl Sparks {
    /// The render origin moved (R9 floating origin): the particles are in render space.
    pub fn shift(&mut self, delta: Vec3) {
        for p in &mut self.particles {
            p.pos -= delta;
        }
    }

    fn unit(&mut self) -> f32 {
        self.rng = self.rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f32 / (1u64 << 53) as f32
    }

    fn sym(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
}

#[allow(clippy::too_many_arguments)]
fn update_sparks(
    mut sparks: ResMut<Sparks>,
    sim: Res<CartSim>,
    style: Res<CartStyle>,
    track: Res<TrackState>,
    paused: Res<Paused>,
    time: Res<Time>,
    cart: Query<&Transform, With<CartBody>>,
    camera: Query<&Transform, With<ChaseCamera>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let dt = time.delta_secs();
    let Some(handle) = sparks.mesh.clone() else {
        return;
    };
    let Ok(cart_tf) = cart.single() else { return };
    let cam = camera.single().map(|t| t.translation).unwrap_or(Vec3::ZERO);

    // ---- Emit ----
    let st = &sim.cur;
    let rep = &sim.report;
    let v = st.v.abs() as f32;
    let on_rails = st.mode == minecart_sim::Mode::OnRail && sim.derailed_at.is_none();
    if on_rails && !paused.0 && v > 0.5 {
        let speed = (v / 20.0).clamp(0.2, 2.0);
        let lean = choice_signal(st, rep, &sim.params, sim.last_input.lean) as f32;
        let dz = track.planner.params.switch_deadzone as f32;
        // Scrub sparks start exactly where the lean starts to count for a switch (user, R5:
        // sparks below the switch threshold made it look like the lean already counted), then
        // grow with how far past balance it is and with the actual scrub.
        let past = (lean.abs() - dz).max(0.0);
        let counts = lean.abs() > dz;
        let scrub_rate = if counts {
            (RATE_LEAN * (0.5 + past * 2.0) + RATE_SCRUB * rep.scrub as f32) * speed
        } else {
            0.0
        };
        let brake_rate = RATE_BRAKE * sim.last_input.brake as f32 * speed;
        let two_rate = if st.pivot != Pivot::Both {
            RATE_TWO_WHEELS * speed
        } else {
            0.0
        };
        // Which wheels: the side the lean pushes against (flanges on that rail), the pivot
        // side on two wheels, all four under the brake.
        let wheels = style.wheel_offsets();
        let lean_side = if lean > 0.0 { 1.0 } else { -1.0 };
        let pivot_side = match st.pivot {
            Pivot::Right => 1.0,
            Pivot::Left => -1.0,
            Pivot::Both => 0.0,
        };
        let emit = |sparks: &mut Sparks, rate: f32, side: f32, strength: f32| {
            sparks.owed += rate * dt;
            while sparks.owed >= 1.0 && sparks.particles.len() < MAX_SPARKS {
                sparks.owed -= 1.0;
                let k = (sparks.unit() * 4.0) as usize % 4;
                let w = wheels[k];
                if side != 0.0 && (w.x > 0.0) != (side > 0.0) {
                    continue;
                }
                // Rail contact under the wheel, in the cart's frame; sparks fly back, out
                // and up.
                let local = Vec3::new(w.x + 0.03 * side, 0.0, w.z);
                let pos = cart_tf.transform_point(local);
                let back = cart_tf.rotation * Vec3::Z;
                let out = cart_tf.rotation * Vec3::X * (if w.x > 0.0 { 1.0 } else { -1.0 });
                let up = cart_tf.rotation * Vec3::Y;
                let vel = back * (v * 0.35 + 1.0 + sparks.unit() * 1.5)
                    + out * (0.5 + sparks.unit() * 2.0) * strength
                    + up * (0.3 + sparks.unit() * 1.6)
                    + Vec3::new(sparks.sym(), sparks.sym(), sparks.sym()) * 0.4;
                let max_life = 0.2 + sparks.unit() * 0.35;
                sparks.particles.push(Spark {
                    pos,
                    vel,
                    life: max_life,
                    max_life,
                });
            }
        };
        if scrub_rate > 0.0 {
            emit(&mut sparks, scrub_rate, lean_side, 1.0);
        }
        if two_rate > 0.0 {
            emit(&mut sparks, two_rate, pivot_side, 0.6);
        }
        if brake_rate > 0.0 {
            emit(&mut sparks, brake_rate, 0.0, 1.4);
        }
    } else {
        sparks.owed = 0.0;
    }

    // ---- Integrate ----
    if !paused.0 {
        for p in &mut sparks.particles {
            p.vel.y -= GRAVITY * dt;
            p.pos += p.vel * dt;
            p.life -= dt;
        }
        sparks.particles.retain(|p| p.life > 0.0);
    }

    // ---- Draw: one camera-facing streak per spark ----
    let mut m = super::meshes::FlatMesh::new();
    for p in &sparks.particles {
        let t = (p.life / p.max_life).clamp(0.0, 1.0);
        let dir = p.vel.try_normalize().unwrap_or(Vec3::Y);
        let len = (p.vel.length() * 0.025).clamp(0.03, 0.18) * (0.4 + 0.6 * t);
        let to_cam = (cam - p.pos).try_normalize().unwrap_or(Vec3::Y);
        let side = dir.cross(to_cam).try_normalize().unwrap_or(Vec3::X) * (0.012 + 0.01 * t);
        let a = p.pos - dir * len;
        let b = p.pos;
        // Hot white-yellow when fresh, orange-red as it dies.
        let color = Color::srgb(1.0, 0.45 + 0.5 * t, 0.1 + 0.6 * t * t);
        m.quad(a - side, a + side, b + side, b - side, color, cam);
    }
    let built = if m.is_empty() { sliver() } else { m.build() };
    let _ = meshes.insert(&handle, built);
}

/// A valid, practically invisible mesh for frames with no sparks.
fn sliver() -> Mesh {
    let mut m = super::meshes::FlatMesh::new();
    m.tri(
        Vec3::ZERO,
        Vec3::X * 1e-2,
        Vec3::Y * 1e-2,
        Color::BLACK,
        Vec3::Z,
    );
    m.build()
}
