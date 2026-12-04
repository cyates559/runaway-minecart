//! The cart: simulation stepping in `FixedUpdate`, render interpolation in `Update`, and the
//! low-poly tub with four spinning wheels.

use bevy::prelude::*;
use minecart_gen::track::Frame;
use minecart_sim::{CartInput, CartState, SimParams, StepReport};

use super::input::PlayerInput;
use super::meshes::{flat_material, FlatMesh};
use super::track::{TrackSet, TrackState, GAUGE_HALF};
use super::world::{Paused, WorldOffset};

pub struct CartPlugin;

impl Plugin for CartPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CartSim>()
            .add_systems(Startup, spawn_cart)
            .add_systems(FixedUpdate, step_cart.in_set(CartStepSet).after(TrackSet))
            .add_systems(Update, interpolate_cart.in_set(CartVisualSet));
    }
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CartStepSet;

/// `Update` set that places the cart's visuals; the camera runs after it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CartVisualSet;

/// Where the cart starts along the track: a little in, so the camera has tube behind it.
pub const START_S: f64 = 20.0;

/// Wheel radius, metres. Axle height = radius; the tub bottom is at 0.15 m (SPEC §16).
pub const WHEEL_RADIUS: f32 = 0.22;
const WHEEL_X: f32 = GAUGE_HALF as f32;
const WHEEL_Z: f32 = 0.5;

/// Simulation state: previous and current fixed steps (for render interpolation) plus the last
/// step's diagnostics.
#[derive(Resource, Debug, Clone, Copy)]
pub struct CartSim {
    pub prev: CartState,
    pub cur: CartState,
    pub params: SimParams,
    pub report: StepReport,
    pub last_input: CartInput,
}

impl Default for CartSim {
    fn default() -> Self {
        let st = CartState::at_rest(START_S);
        Self {
            prev: st,
            cur: st,
            params: SimParams::default(),
            report: StepReport::default(),
            last_input: CartInput::default(),
        }
    }
}

impl CartSim {
    /// Arc length to draw the cart at, between the last two fixed steps.
    pub fn visual_s(&self, alpha: f64) -> f64 {
        self.prev.s + (self.cur.s - self.prev.s) * alpha
    }
}

#[derive(Component)]
pub struct CartBody;

#[derive(Component)]
pub struct Wheel;

/// The cart's current rendered frame, for the camera and other followers.
#[derive(Resource, Debug, Clone, Copy)]
pub struct CartPose {
    pub s: f64,
    pub frame: Frame,
}

fn step_cart(
    mut sim: ResMut<CartSim>,
    input: Res<PlayerInput>,
    track: Res<TrackState>,
    paused: Res<Paused>,
    time: Res<Time<Fixed>>,
) {
    sim.prev = sim.cur;
    if paused.0 {
        return;
    }
    let CartSim {
        cur,
        params,
        report,
        last_input,
        ..
    } = &mut *sim;
    *last_input = input.cart;
    *report = minecart_sim::step(
        cur,
        &input.cart,
        params,
        &track.track,
        time.delta_secs_f64(),
    );
}

fn spawn_cart(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let tub = meshes.add(build_tub());
    let wheel = meshes.add(build_wheel());
    let lantern = meshes.add(build_lantern());
    let tub_mat = materials.add(flat_material(0.1, 0.8));
    let wheel_mat = materials.add(flat_material(0.6, 0.5));
    let lantern_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.85, 0.5),
        emissive: LinearRgba::rgb(12.0, 8.0, 3.0),
        ..default()
    });

    let wheels = [
        Vec3::new(-WHEEL_X, WHEEL_RADIUS, -WHEEL_Z),
        Vec3::new(WHEEL_X, WHEEL_RADIUS, -WHEEL_Z),
        Vec3::new(-WHEEL_X, WHEEL_RADIUS, WHEEL_Z),
        Vec3::new(WHEEL_X, WHEEL_RADIUS, WHEEL_Z),
    ];
    commands
        .spawn((
            Name::new("Cart"),
            CartBody,
            Transform::IDENTITY,
            Visibility::default(),
        ))
        .with_children(|p| {
            p.spawn((Name::new("Tub"), Mesh3d(tub), MeshMaterial3d(tub_mat)));
            for (i, pos) in wheels.into_iter().enumerate() {
                p.spawn((
                    Name::new(format!("Wheel {i}")),
                    Wheel,
                    Mesh3d(wheel.clone()),
                    MeshMaterial3d(wheel_mat.clone()),
                    Transform::from_translation(pos),
                ));
            }
            p.spawn((
                Name::new("Lantern"),
                Mesh3d(lantern),
                MeshMaterial3d(lantern_mat),
                Transform::from_xyz(0.0, 1.05, -0.75),
            ));
        });
}

/// Place the cart and spin its wheels at the interpolated arc length.
fn interpolate_cart(
    sim: Res<CartSim>,
    track: Res<TrackState>,
    offset: Res<WorldOffset>,
    time: Res<Time<Fixed>>,
    mut commands: Commands,
    body: Single<&mut Transform, With<CartBody>>,
    mut wheels: Query<&mut Transform, (With<Wheel>, Without<CartBody>)>,
) {
    let s = sim.visual_s(time.overstep_fraction_f64());
    let Some(frame) = track.track.eval(s) else {
        return;
    };
    let mut body = body.into_inner();
    body.translation = offset.render(frame.pos);
    body.rotation = frame.rotation().as_quat();
    commands.insert_resource(CartPose { s, frame });

    // Rolling forward (−Z) with the axle along +X turns the wheel about −X.
    let spin = Quat::from_rotation_x(-(s / WHEEL_RADIUS as f64) as f32);
    for mut w in &mut wheels {
        w.rotation = spin;
    }
}

/// Open-top tub: 0.9 m wide, bottom at 0.15 m, top at 0.9 m, 1.4 m long (SPEC §16), with a
/// slightly narrower floor so the sides flare.
fn build_tub() -> Mesh {
    let mut m = FlatMesh::new();
    let wood = Color::srgb(0.55, 0.3, 0.18);
    let wood_in = Color::srgb(0.42, 0.24, 0.14);
    let rim = Color::srgb(0.3, 0.3, 0.32);
    let (yb, yt) = (0.15, 0.9);
    let (wb, wt) = (0.36, 0.45);
    let (lb, lt) = (0.6, 0.7);
    let outer_b = [
        Vec3::new(-wb, yb, lb),
        Vec3::new(wb, yb, lb),
        Vec3::new(wb, yb, -lb),
        Vec3::new(-wb, yb, -lb),
    ];
    let outer_t = [
        Vec3::new(-wt, yt, lt),
        Vec3::new(wt, yt, lt),
        Vec3::new(wt, yt, -lt),
        Vec3::new(-wt, yt, -lt),
    ];
    m.hexahedron(outer_b, outer_t, wood, true, false);
    let t = 0.06;
    let inner_b = [
        Vec3::new(-wb + t, yb + t, lb - t),
        Vec3::new(wb - t, yb + t, lb - t),
        Vec3::new(wb - t, yb + t, -lb + t),
        Vec3::new(-wb + t, yb + t, -lb + t),
    ];
    let inner_t = [
        Vec3::new(-wt + t, yt, lt - t),
        Vec3::new(wt - t, yt, lt - t),
        Vec3::new(wt - t, yt, -lt + t),
        Vec3::new(-wt + t, yt, -lt + t),
    ];
    m.hexahedron(inner_b, inner_t, wood_in, true, true);
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.quad(
            outer_t[i],
            outer_t[j],
            inner_t[j],
            inner_t[i],
            rim,
            Vec3::new(0.0, 100.0, 0.0),
        );
    }
    // Lantern mount: a post at the front.
    let post_b = [
        Vec3::new(-0.04, yt, -0.72),
        Vec3::new(0.04, yt, -0.72),
        Vec3::new(0.04, yt, -0.78),
        Vec3::new(-0.04, yt, -0.78),
    ];
    let post_t = post_b.map(|p| p + Vec3::Y * 0.12);
    m.hexahedron(post_b, post_t, rim, false, false);
    m.build()
}

fn build_wheel() -> Mesh {
    let mut m = FlatMesh::new();
    m.prism(
        Vec3::ZERO,
        Vec3::X,
        WHEEL_RADIUS,
        0.04,
        10,
        Color::srgb(0.22, 0.22, 0.24),
        Color::srgb(0.32, 0.32, 0.35),
    );
    // Hub.
    m.prism(
        Vec3::ZERO,
        Vec3::X,
        0.07,
        0.07,
        6,
        Color::srgb(0.45, 0.45, 0.48),
        Color::srgb(0.5, 0.5, 0.52),
    );
    m.build()
}

fn build_lantern() -> Mesh {
    let mut m = FlatMesh::new();
    let h = 0.09;
    let b = [
        Vec3::new(-h, 0.0, h),
        Vec3::new(h, 0.0, h),
        Vec3::new(h, 0.0, -h),
        Vec3::new(-h, 0.0, -h),
    ];
    let t = b.map(|p| p + Vec3::Y * 0.2);
    m.hexahedron(b, t, Color::WHITE, false, false);
    m.build()
}
