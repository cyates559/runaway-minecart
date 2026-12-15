//! Spring-arm chase camera (SPEC §10): rides a few metres behind the cart, looks ahead along
//! the track, widens its field of view with speed, stays out of the rock (R9: the density
//! field sampled along the arm; the greybox tube where there is no field), rolls with the
//! cart at ≈ 30 % (damped) and shakes when lifted wheels land. After a crash it detaches and
//! orbits the ragdoll slowly (R4), still out of the rock.

use bevy::prelude::*;
use leafwing_input_manager::prelude::*;

use super::input::Action;
use glam::DVec3;

use super::cart::{CartPose, CartSim, CartVisualSet};
use super::derail::Crash;
use super::track::{TrackState, TUBE_AXIS_HEIGHT, TUBE_FLOOR, TUBE_RADIUS};
use super::world::{Rebase, WorldOffset};
use minecart_gen::density::DensityField;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Showroom>()
            .init_resource::<CameraTuning>()
            .add_systems(Startup, spawn_camera)
            .add_systems(
                Update,
                (toggle_showroom, follow_cart.after(CartVisualSet))
                    .chain()
                    .in_set(CameraSet),
            );
    }
}

/// `Update` set that moves the camera; things projected to the screen run after it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CameraSet;

/// F5 (L1 dev tool): freeze the sim and put the camera on an orbit close around the cart,
/// driven by the right stick / I J K L (user, 2026-12-12: no automatic spinning). `[` / `]`
/// zoom. `--showroom` sets `spin` so scripted screenshots still sweep round.
#[derive(Resource, Debug, Clone, Copy)]
pub struct Showroom {
    pub on: bool,
    pub radius: f32,
    pub spin: bool,
    /// Orbit angle; taken from the camera's current bearing when the showroom opens.
    pub yaw: Option<f32>,
    pub pitch: f32,
}

impl Default for Showroom {
    fn default() -> Self {
        Self {
            on: false,
            radius: SHOWROOM_RADIUS,
            spin: false,
            yaw: None,
            pitch: SHOWROOM_PITCH,
        }
    }
}

const SHOWROOM_RADIUS: f32 = 3.0;
const SHOWROOM_RATE: f32 = 0.4;
const SHOWROOM_PITCH: f32 = 0.35;
/// Orbit speed on a full stick deflection, rad/s.
const SHOWROOM_LOOK_RATE: f32 = 1.6;
/// Free look in play: swing on a full deflection (rad) and how fast it follows the stick.
const FREE_LOOK_YAW: f32 = 2.1;
const FREE_LOOK_PITCH: f32 = 0.9;
const FREE_LOOK_RATE: f32 = 10.0;

fn toggle_showroom(
    keys: Res<ButtonInput<KeyCode>>,
    mut showroom: ResMut<Showroom>,
    menu: Res<super::menus::ActiveMenu>,
    mut reset: super::run::RunReset,
) {
    if keys.just_pressed(KeyCode::F5) && *menu == super::menus::ActiveMenu::None {
        showroom.on = !showroom.on;
        showroom.yaw = None;
        showroom.spin = false;
        reset.set_paused(showroom.on);
        info!("showroom {}", if showroom.on { "on" } else { "off" });
    }
    if showroom.on {
        if keys.just_pressed(KeyCode::BracketLeft) {
            showroom.radius = (showroom.radius * 0.8).max(1.0);
        }
        if keys.just_pressed(KeyCode::BracketRight) {
            showroom.radius = (showroom.radius * 1.25).min(8.0);
        }
    }
}

/// Live camera numbers (F2 "Camera"): the spring arm and the look-ahead that sets its angle.
/// User, R5: the camera swung ahead of bends and through junctions, so the look-ahead is now
/// short and does not grow with speed; the camera sits behind the cart along its own heading.
#[derive(Resource, Debug, Clone, Copy)]
pub struct CameraTuning {
    /// Distance behind the cart along the track, metres.
    pub arm_back: f64,
    /// Height above the rail plane, metres.
    pub arm_up: f64,
    /// Lookahead `s + look_base + look_per_mps · v`, clamped to `look_max`, decides the angle
    /// the camera sits at behind the cart (it always aims at the cart).
    pub look_base: f64,
    pub look_per_mps: f64,
    pub look_max: f64,
    /// Smoothing rate of the eye position, per second.
    pub pos_rate: f32,
    /// Scale of the shake when lifted wheels land or a flight touches down (0 = none; the user
    /// wants to feel the game without it, R6; the crash camera is separate).
    pub landing_shake: f32,
}

impl Default for CameraTuning {
    fn default() -> Self {
        Self {
            arm_back: 5.8,
            arm_up: 2.0,
            look_base: 3.0,
            look_per_mps: 0.0,
            look_max: 28.0,
            pos_rate: 12.0,
            landing_shake: 0.0,
        }
    }
}
/// Field of view: base at rest, widening to the max at `FOV_SPEED` m/s.
const FOV_BASE_DEG: f32 = 62.0;
const FOV_MAX_DEG: f32 = 84.0;
const FOV_SPEED: f64 = 30.0;
/// Smoothing rates (per second) for the look target and FOV (the eye's is `CameraTuning`).
const LOOK_RATE: f32 = 9.0;
const FOV_RATE: f32 = 3.0;
/// Keep the camera this far from the tube wall and floor.
const WALL_MARGIN: f64 = 0.45;
/// Fraction of the cart's roll the camera follows (SPEC §10 ≈ 30 %), and its smoothing rate.
pub const ROLL_FOLLOW: f32 = 0.3;
const ROLL_RATE: f32 = 6.0;
/// Shake: metres of amplitude per rad/s of landing impact, its cap, and the decay rate.
const SHAKE_PER_OMEGA: f32 = 0.035;
/// Shake per m/s of normal impact when a flight ends (SPEC §4.5 "the impact is reported to
/// SFX and camera").
const SHAKE_PER_IMPACT: f32 = 0.03;
const SHAKE_MAX: f32 = 0.12;
const SHAKE_DECAY: f32 = 7.0;
const SHAKE_HZ: f32 = 9.0;
/// Crash camera (SPEC §10): orbit radius and height around the tub, the orbit rate (real
/// seconds, so it keeps moving in slow-mo), and how fast the camera eases onto the orbit.
const ORBIT_RADIUS: f32 = 4.5;
const ORBIT_UP: f32 = 2.0;
const ORBIT_RATE: f32 = 0.35;
const ORBIT_POS_RATE: f32 = 2.5;
const ORBIT_LOOK_RATE: f32 = 4.0;
/// A tub resting against the wall would put the clamped orbit on top of it; the camera keeps
/// at least this far away by sliding along the tunnel.
const ORBIT_MIN_DIST: f32 = 2.6;

#[derive(Component)]
pub struct ChaseCamera {
    look_at: Vec3,
    fov_deg: f32,
    roll: f32,
    shake_amp: f32,
    shake_phase: f32,
    pub initialised: bool,
    /// Orbit angle at the moment of the crash, so the orbit starts where the camera already is.
    orbit_start: Option<f32>,
    /// Free-look swing in play (rad), springing back to zero.
    look_yaw: f32,
    look_pitch: f32,
}

impl ChaseCamera {
    /// The render origin moved (R9 floating origin): the smoothed look target is in render
    /// space (the eye is the entity's `Transform`, shifted with every other `Rebase` entity).
    pub fn shift(&mut self, delta: Vec3) {
        self.look_at -= delta;
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Name::new("Chase camera"),
        Rebase,
        Camera3d::default(),
        // Set from `GraphicsSettings` by `lighting::apply_graphics`.
        Msaa::Sample4,
        Projection::Perspective(PerspectiveProjection {
            fov: FOV_BASE_DEG.to_radians(),
            near: 0.05,
            ..default()
        }),
        Transform::from_xyz(0.0, 3.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
        ChaseCamera {
            look_at: Vec3::ZERO,
            fov_deg: FOV_BASE_DEG,
            roll: 0.0,
            shake_amp: 0.0,
            shake_phase: 0.0,
            initialised: false,
            orbit_start: None,
            look_yaw: 0.0,
            look_pitch: 0.0,
        },
        DistanceFog {
            color: super::lighting::FOG_COLOR,
            falloff: FogFalloff::from_visibility_squared(super::lighting::FOG_VIS_RANGE),
            ..default()
        },
    ));
}

fn level_up(tangent: DVec3) -> DVec3 {
    let right = tangent.cross(DVec3::Y).normalize_or_zero();
    let right = if right.length_squared() < 0.5 {
        DVec3::X
    } else {
        right
    };
    right.cross(tangent).normalize()
}

/// How the camera stays out of the walls: the density field, marched along the arm (R9), or
/// the greybox tube around a track frame where there is no field.
enum Walls<'a> {
    Rock {
        field: &'a DensityField,
        /// Clearance kept from the field's zero level, metres: the wall margin plus how far
        /// a lattice facet can sit inside the smooth surface (half the cube diagonal).
        margin: f64,
    },
    Tube {
        extra: f32,
    },
}

/// Keep `point` out of the walls: with a field, march from `anchor` (a point in air near the
/// cart) toward it and stop where the rock comes within the margin (bisected to a few
/// centimetres, so the clamp moves smoothly as the arm swings); with the tube, the R1 clamp.
fn clamp_eye(
    point: Vec3,
    anchor: Vec3,
    frame: &minecart_gen::track::Frame,
    offset: &WorldOffset,
    walls: &Walls,
) -> Vec3 {
    match walls {
        Walls::Tube { extra } => clamp_in_tube(point, frame, offset, *extra),
        Walls::Rock { field, margin } => {
            let a = offset.0 + anchor.as_dvec3();
            let b = offset.0 + point.as_dvec3();
            let len = a.distance(b);
            if len < 1e-3 {
                return point;
            }
            let dir = (b - a) / len;
            let clear = |t: f64| field.density(a + dir * t) <= -margin;
            let step = 0.25;
            let mut ok = 0.0;
            let mut t = 0.0;
            let mut hit = None;
            while t < len {
                t = (t + step).min(len);
                if clear(t) {
                    ok = t;
                } else {
                    hit = Some(t);
                    break;
                }
            }
            let Some(mut bad) = hit else {
                return point;
            };
            for _ in 0..4 {
                let m = (ok + bad) * 0.5;
                if clear(m) {
                    ok = m;
                } else {
                    bad = m;
                }
            }
            offset.render(a + dir * ok)
        }
    }
}

/// Keep a point inside the greybox tube around a track frame (wall and floor margins), pulled
/// in by `extra` more where the voxel rock is rougher than the tube (R8).
fn clamp_in_tube(
    point: Vec3,
    frame: &minecart_gen::track::Frame,
    offset: &WorldOffset,
    extra: f32,
) -> Vec3 {
    let up_eye = level_up(frame.tangent);
    let axis = offset.render(frame.pos + up_eye * TUBE_AXIS_HEIGHT);
    let t = frame.tangent.as_vec3();
    let mut rel = point - axis;
    rel -= t * rel.dot(t);
    let r_max = (TUBE_RADIUS - WALL_MARGIN) as f32 - extra;
    if rel.length() > r_max {
        rel = rel.normalize() * r_max;
    }
    let up = up_eye.as_vec3();
    let floor_min = (TUBE_FLOOR - TUBE_AXIS_HEIGHT + WALL_MARGIN) as f32 + extra * 0.3;
    let h = rel.dot(up);
    if h < floor_min {
        rel += up * (floor_min - h);
    }
    let along = (point - axis).dot(t);
    axis + rel + t * along
}

#[allow(clippy::too_many_arguments)]
fn follow_cart(
    pose: Option<Res<CartPose>>,
    mut sim: ResMut<CartSim>,
    track: Res<TrackState>,
    offset: Res<WorldOffset>,
    crash: Res<Crash>,
    tune: Res<CameraTuning>,
    mut showroom: ResMut<Showroom>,
    time: Res<Time>,
    real: Res<Time<Real>>,
    fixed: Res<Time<Fixed>>,
    actions: Single<&ActionState<Action>>,
    camera: Single<(&mut Transform, &mut Projection, &mut ChaseCamera)>,
    terrain_settings: Res<super::terrain::TerrainSettings>,
    terrain: Res<super::terrain::TerrainState>,
) {
    let Some(pose) = pose else { return };
    let (mut transform, mut projection, mut cam) = camera.into_inner();
    // R9: the walls are the density field where there is one (the rock itself, so bends and
    // bulges count), the greybox tube otherwise.
    let walls = match terrain.field.as_deref() {
        Some(field) if terrain_settings.enabled => {
            let d = &terrain_settings.density;
            let facet = if d.mesh_style == minecart_gen::mesh::MeshStyle::Lattice {
                0.5 * d.cell_size * 3f64.sqrt()
            } else {
                0.0
            };
            Walls::Rock {
                field,
                margin: WALL_MARGIN + facet,
            }
        }
        _ => Walls::Tube { extra: 0.0 },
    };
    let stick = actions.axis_pair(&Action::Look);
    if showroom.on && cam.initialised {
        let focus = pose.body_pos + Vec3::Y * 0.5;
        let rdt = real.delta_secs();
        let spin = if showroom.spin { SHOWROOM_RATE } else { 0.0 };
        let d = transform.translation - focus;
        let yaw = showroom.yaw.get_or_insert(d.z.atan2(d.x));
        *yaw += (stick.x * SHOWROOM_LOOK_RATE + spin) * rdt;
        let angle = *yaw;
        showroom.pitch = (showroom.pitch + stick.y * SHOWROOM_LOOK_RATE * rdt).clamp(-0.25, 1.35);
        let (sp, cp) = showroom.pitch.sin_cos();
        let r = showroom.radius;
        let desired = focus + Vec3::new(angle.cos() * cp * r, 0.1 + sp * r, angle.sin() * cp * r);
        let k = 1.0 - (-3.0 * rdt).exp();
        transform.translation = clamp_eye(
            transform.translation.lerp(desired, k),
            focus,
            &pose.frame,
            &offset,
            &walls,
        );
        cam.look_at = cam.look_at.lerp(focus, k);
        cam.roll = 0.0;
        transform.look_at(cam.look_at, Vec3::Y);
        return;
    }
    if crash.active() && cam.initialised {
        orbit_crash(
            &mut transform,
            &mut projection,
            &mut cam,
            &crash,
            &sim,
            &track,
            &offset,
            real.delta_secs(),
            &walls,
        );
        return;
    }
    cam.orbit_start = None;
    let dt = time.delta_secs();
    let v = sim.cur.v.abs();
    for omega in sim.pending_landings.drain(..) {
        cam.shake_amp =
            (cam.shake_amp + tune.landing_shake * SHAKE_PER_OMEGA * omega as f32).min(SHAKE_MAX);
    }
    for impact in sim.pending_impacts.drain(..) {
        cam.shake_amp =
            (cam.shake_amp + tune.landing_shake * SHAKE_PER_IMPACT * impact as f32).min(SHAKE_MAX);
    }
    let (phi, _) = sim.visual_roll(fixed.overstep_fraction_f64());

    // Third-person camera (user, 2026-12-12): always aimed at the cart. The look-ahead point
    // decides the angle the camera sits at (behind the cart as seen from the upcoming track), so
    // in a bend the camera swings round the cart instead of turning its aim away from it. Free
    // look orbits the eye round the cart the same way and springs back.
    let up = level_up(pose.frame.tangent);
    let cart = pose.frame.pos + up * 0.8;
    let look = (tune.look_base + tune.look_per_mps * v).min(tune.look_max);
    let look_frame = track.track.eval(pose.s + look).unwrap_or(pose.frame);
    let mut dir = look_frame.pos - cart;
    dir -= up * dir.dot(up);
    let dir = dir.try_normalize().unwrap_or(pose.frame.tangent);
    let desired_eye = cart - dir * tune.arm_back + up * tune.arm_up;
    let eye_frame = track
        .track
        .eval(pose.s - tune.arm_back)
        .unwrap_or(pose.frame);

    let desired_look_r = offset.render(cart);
    let kl = 1.0 - (-FREE_LOOK_RATE * dt).exp();
    cam.look_yaw += (stick.x * FREE_LOOK_YAW - cam.look_yaw) * kl;
    cam.look_pitch += (stick.y * FREE_LOOK_PITCH - cam.look_pitch) * kl;
    let arm = Quat::from_rotation_y(-cam.look_yaw) * (offset.render(desired_eye) - desired_look_r);
    let right = Vec3::Y.cross(arm).normalize_or_zero();
    let arm = Quat::from_axis_angle(right, -cam.look_pitch) * arm;
    let desired_eye_r = desired_look_r + arm;
    let fov_target =
        FOV_BASE_DEG + (FOV_MAX_DEG - FOV_BASE_DEG) * ((v / FOV_SPEED).min(1.0) as f32);

    let roll_target = ROLL_FOLLOW * phi as f32;
    if !cam.initialised {
        transform.translation = desired_eye_r;
        cam.look_at = desired_look_r;
        cam.fov_deg = fov_target;
        cam.roll = roll_target;
        cam.shake_amp = 0.0;
        cam.initialised = true;
    } else {
        let k = |rate: f32| 1.0 - (-rate * dt).exp();
        transform.translation = transform.translation.lerp(desired_eye_r, k(tune.pos_rate));
        cam.look_at = cam.look_at.lerp(desired_look_r, k(LOOK_RATE));
        cam.fov_deg += (fov_target - cam.fov_deg) * k(FOV_RATE);
        cam.roll += (roll_target - cam.roll) * k(ROLL_RATE);
        cam.shake_amp *= (-SHAKE_DECAY * dt).exp();
        cam.shake_phase += SHAKE_HZ * dt;
    }

    // Keep the eye out of the rock, sliding toward the cart along the arm.
    transform.translation = clamp_eye(
        transform.translation,
        desired_look_r,
        &eye_frame,
        &offset,
        &walls,
    );

    transform.look_at(cam.look_at, Vec3::Y);
    // Roll with the cart (clockwise from behind = negative about the local forward axis).
    transform.rotate_local_z(-cam.roll);
    if cam.shake_amp > 1e-4 {
        let p = cam.shake_phase * std::f32::consts::TAU;
        let jolt = Vec3::new((p).sin() * 0.6, (p * 1.37 + 1.0).sin(), 0.0) * cam.shake_amp;
        let local = transform.rotation * jolt;
        transform.translation += local;
    }
    if let Projection::Perspective(p) = &mut *projection {
        p.fov = cam.fov_deg.to_radians();
    }
}

/// Crash camera: detach from the track and orbit the tub slowly, easing in from wherever the
/// chase camera was, with the roll and the field of view settling back to neutral.
#[allow(clippy::too_many_arguments)]
fn orbit_crash(
    transform: &mut Transform,
    projection: &mut Projection,
    cam: &mut ChaseCamera,
    crash: &Crash,
    sim: &CartSim,
    track: &TrackState,
    offset: &WorldOffset,
    dt: f32,
    walls: &Walls,
) {
    let focus = crash.focus;
    let start = *cam.orbit_start.get_or_insert_with(|| {
        let d = transform.translation - focus;
        d.z.atan2(d.x)
    });
    let angle = start + ORBIT_RATE * crash.real_time as f32;
    let desired = focus
        + Vec3::new(
            angle.cos() * ORBIT_RADIUS,
            ORBIT_UP,
            angle.sin() * ORBIT_RADIUS,
        );
    let k = |rate: f32| 1.0 - (-rate * dt).exp();
    transform.translation = transform.translation.lerp(desired, k(ORBIT_POS_RATE));
    if let Some(frame) = track.track.eval(sim.cur.s) {
        // Marched from the tunnel axis (always air; the tub itself may rest against a wall).
        let axis = offset.render(frame.pos + level_up(frame.tangent) * TUBE_AXIS_HEIGHT);
        let mut p = clamp_eye(transform.translation, axis, &frame, offset, walls);
        let d = p.distance(focus);
        if d < ORBIT_MIN_DIST {
            let t = frame.tangent.as_vec3();
            let side = if (p - focus).dot(t) >= 0.0 { 1.0 } else { -1.0 };
            p += t * side * (ORBIT_MIN_DIST - d);
        }
        transform.translation = p;
    }
    cam.look_at = cam.look_at.lerp(focus + Vec3::Y * 0.4, k(ORBIT_LOOK_RATE));
    cam.roll += (0.0 - cam.roll) * k(ROLL_RATE);
    cam.fov_deg += (FOV_BASE_DEG - cam.fov_deg) * k(FOV_RATE);
    cam.shake_amp *= (-SHAKE_DECAY * dt).exp();
    transform.look_at(cam.look_at, Vec3::Y);
    transform.rotate_local_z(-cam.roll);
    if let Projection::Perspective(p) = &mut *projection {
        p.fov = cam.fov_deg.to_radians();
    }
}
