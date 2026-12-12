//! The cart: simulation stepping in `FixedUpdate`, render interpolation in `Update`, and the
//! low-poly tub with four spinning wheels. The visual roll is `φ` about the pivot rail; the tub
//! also sways a little with the weight shift `y` so the lean can be read (SPEC §9).

use bevy::prelude::*;
use minecart_gen::track::Frame;
use minecart_sim::{CartInput, CartState, Mode, SimParams, StepReport};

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

/// Headlight height above the rail plane, on the tub's front face.
pub const HEADLIGHT_Y: f32 = 0.62;

/// Wheel radius, metres. Axle height = radius; the tub bottom is at 0.15 m (SPEC §16).
pub const WHEEL_RADIUS: f32 = 0.22;
const WHEEL_X: f32 = GAUGE_HALF as f32;
const WHEEL_Z: f32 = 0.5;

/// Extra visual tub tilt at a full weight shift, degrees (SPEC §9 "a little extra visual sway").
pub const SWAY_DEG: f32 = 6.0;

/// Simulation state: previous and current fixed steps (for render interpolation) plus the last
/// step's diagnostics.
#[derive(Resource, Debug, Clone)]
pub struct CartSim {
    pub prev: CartState,
    pub cur: CartState,
    pub params: SimParams,
    pub report: StepReport,
    pub last_input: CartInput,
    /// Landing impacts (rad/s) since the camera last looked, so none is missed when several
    /// fixed steps run in one frame.
    pub pending_landings: Vec<f64>,
    /// Touchdowns from flights (normal impact speed, m/s) since the camera last looked.
    pub pending_impacts: Vec<f64>,
    /// Set when the cart derails; cleared by a restart.
    pub derailed_at: Option<f64>,
    /// Unpaused seconds since the last restart (keeps counting while derailed).
    pub run_time: f64,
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
            pending_landings: Vec::new(),
            pending_impacts: Vec::new(),
            derailed_at: None,
            run_time: 0.0,
        }
    }
}

impl CartSim {
    /// Arc length to draw the cart at, between the last two fixed steps.
    pub fn visual_s(&self, alpha: f64) -> f64 {
        self.prev.s + (self.cur.s - self.prev.s) * alpha
    }

    /// Interpolated roll and weight shift.
    pub fn visual_roll(&self, alpha: f64) -> (f64, f64) {
        // Don't interpolate across a pivot change (φ jumps to 0 on landing).
        let phi = if self.prev.pivot == self.cur.pivot {
            self.prev.phi + (self.cur.phi - self.prev.phi) * alpha
        } else {
            self.cur.phi
        };
        let y = self.prev.y + (self.cur.y - self.prev.y) * alpha;
        (phi, y)
    }

    /// Back to the start of the run, keeping the tuning values.
    pub fn reset(&mut self) {
        let params = self.params;
        *self = Self {
            params,
            ..Self::default()
        };
    }
}

#[derive(Component)]
pub struct CartBody;

#[derive(Component)]
pub struct Wheel;

/// The tub mesh, which sways with the weight shift.
#[derive(Component)]
pub struct Tub;

/// The cart's current rendered frame, for the camera and other followers.
#[derive(Resource, Debug, Clone, Copy)]
pub struct CartPose {
    pub s: f64,
    /// Track frame at `s` (the camera follows the track even while the cart flies).
    pub frame: Frame,
    /// Where the body is drawn (render space).
    pub body_pos: Vec3,
    pub airborne: bool,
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
    let dt = time.delta_secs_f64();
    let CartSim {
        cur,
        params,
        report,
        last_input,
        pending_landings,
        pending_impacts,
        derailed_at,
        run_time,
        ..
    } = &mut *sim;
    *run_time += dt;
    if derailed_at.is_some() {
        return;
    }
    *last_input = input.cart;
    // The planner's friction_scale(d) for the segment the cart is on (SPEC §5.3).
    params.friction_scale = track.info_at(cur.s).map_or(1.0, |i| i.friction_scale);
    *report = minecart_sim::step(cur, &input.cart, params, &track.track, dt);
    if let Some(omega) = report.landed {
        pending_landings.push(omega);
    }
    if report.lifted_off {
        info!(
            "lift-off at s = {:.1} m, v = {:.1} m/s ({}), run time {:.1} s",
            cur.s,
            cur.v,
            track
                .track
                .segment_at(cur.s)
                .map_or("-", |seg| seg.piece.name()),
            run_time
        );
    }
    if let Some(impact) = report.landed_air {
        pending_impacts.push(impact);
        info!(
            "landed at s = {:.1} m, impact {impact:.1} m/s, v = {:.1} m/s, roll {:.0}°",
            cur.s,
            cur.v,
            cur.phi.to_degrees()
        );
    }
    if let Some(cause) = report.derailed {
        *derailed_at = Some(*run_time);
        info!(
            "DERAILED ({cause:?}) at s = {:.1} m, v = {:.1} m/s, φ = {:.0}°, run time {:.1} s",
            cur.s,
            cur.v,
            cur.phi.to_degrees(),
            run_time
        );
    }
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
            p.spawn((Name::new("Tub"), Tub, Mesh3d(tub), MeshMaterial3d(tub_mat)));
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
                Name::new("Headlight housing"),
                Mesh3d(lantern),
                MeshMaterial3d(lantern_mat),
                Transform::from_xyz(0.0, HEADLIGHT_Y, -0.70),
            ));
        });
}

/// Rotation of a roll `φ` (clockwise seen from behind, lifting the left wheels) in the cart's
/// local frame (+X right, +Y up, −Z forward): a negative rotation about +Z.
pub fn roll_quat(phi: f64) -> Quat {
    Quat::from_rotation_z(-phi as f32)
}

type TubQuery<'w, 's> =
    Single<'w, 's, &'static mut Transform, (With<Tub>, Without<CartBody>, Without<Wheel>)>;

/// Place the cart at the interpolated arc length, roll it about the pivot rail, and spin its
/// wheels.
#[allow(clippy::too_many_arguments)]
fn interpolate_cart(
    sim: Res<CartSim>,
    track: Res<TrackState>,
    offset: Res<WorldOffset>,
    time: Res<Time<Fixed>>,
    mut commands: Commands,
    body: Single<&mut Transform, With<CartBody>>,
    mut wheels: Query<&mut Transform, (With<Wheel>, Without<CartBody>)>,
    tub: TubQuery,
) {
    let alpha = time.overstep_fraction_f64();
    let s = sim.visual_s(alpha);
    let Some(frame) = track.track.eval(s) else {
        return;
    };
    let (phi, y) = sim.visual_roll(alpha);
    let mut body = body.into_inner();
    // In flight (and after a crash landing) the body is the free point mass, rolled about its
    // own origin; on the rails it rolls about the pivot rail.
    let in_air = sim.cur.air.is_some() && matches!(sim.cur.mode, Mode::Airborne | Mode::Derailed);
    if let (true, Some(cur_air)) = (in_air, sim.cur.air) {
        let (pos, rot) = match sim.prev.air {
            Some(prev_air) if sim.prev.mode == Mode::Airborne && sim.cur.mode == Mode::Airborne => {
                (
                    prev_air.pos.lerp(cur_air.pos, alpha),
                    prev_air.rotation().slerp(cur_air.rotation(), alpha),
                )
            }
            _ => (cur_air.pos, cur_air.rotation()),
        };
        body.rotation = rot.as_quat() * roll_quat(phi);
        body.translation = offset.render(pos);
    } else {
        let pivot_x = sim.cur.pivot.x(sim.params.b).unwrap_or(0.0) as f32;
        let frame_rot = frame.rotation().as_quat();
        let rot = frame_rot * roll_quat(phi);
        // The pivot rail point stays fixed while the body rotates about it.
        let pivot_world = offset.render(frame.pos) + frame_rot * Vec3::new(pivot_x, 0.0, 0.0);
        body.rotation = rot;
        body.translation = pivot_world - rot * Vec3::new(pivot_x, 0.0, 0.0);
    }
    commands.insert_resource(CartPose {
        s,
        frame,
        body_pos: body.translation,
        airborne: in_air,
    });

    // Tub sway from the weight shift, about the tub floor.
    let sway = (y / sim.params.y_max) as f32 * SWAY_DEG.to_radians();
    let mut tub = tub.into_inner();
    let floor = Vec3::new(0.0, 0.15, 0.0);
    tub.rotation = roll_quat(sway as f64);
    tub.translation = floor - tub.rotation * floor;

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

/// Headlight: a flat emissive lamp face in a small housing, centred on the origin, facing −Z.
fn build_lantern() -> Mesh {
    let mut m = FlatMesh::new();
    let (w, h, d) = (0.16, 0.11, 0.08);
    let b = [
        Vec3::new(-w, -h, 0.0),
        Vec3::new(w, -h, 0.0),
        Vec3::new(w, -h, -d),
        Vec3::new(-w, -h, -d),
    ];
    let t = b.map(|p| p + Vec3::Y * 2.0 * h);
    m.hexahedron(b, t, Color::WHITE, false, false);
    m.build()
}
