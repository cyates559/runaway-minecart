//! Spring-arm chase camera (SPEC §10): rides the tube a few metres behind the cart, looks ahead
//! along the track, widens its field of view with speed, and stays inside the greybox tube.

use bevy::prelude::*;
use glam::DVec3;

use super::cart::{CartPose, CartSim, CartVisualSet};
use super::track::{TrackState, TUBE_AXIS_HEIGHT, TUBE_FLOOR, TUBE_RADIUS};
use super::world::WorldOffset;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_camera)
            .add_systems(Update, follow_cart.after(CartVisualSet));
    }
}

/// Distance behind the cart along the track, metres.
const ARM_BACK: f64 = 6.5;
/// Height above the rail plane, metres.
const ARM_UP: f64 = 2.4;
/// Lookahead `s + lookahead(v)`: base plus a speed term, clamped.
const LOOK_BASE: f64 = 6.0;
const LOOK_PER_MPS: f64 = 0.6;
const LOOK_MAX: f64 = 28.0;
/// Field of view: base at rest, widening to the max at `FOV_SPEED` m/s.
const FOV_BASE_DEG: f32 = 62.0;
const FOV_MAX_DEG: f32 = 84.0;
const FOV_SPEED: f64 = 30.0;
/// Smoothing rates (per second) for position, look target and FOV.
const POS_RATE: f32 = 12.0;
const LOOK_RATE: f32 = 9.0;
const FOV_RATE: f32 = 3.0;
/// Keep the camera this far from the tube wall and floor.
const WALL_MARGIN: f64 = 0.45;

#[derive(Component)]
pub struct ChaseCamera {
    look_at: Vec3,
    fov_deg: f32,
    initialised: bool,
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Name::new("Chase camera"),
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: FOV_BASE_DEG.to_radians(),
            near: 0.05,
            ..default()
        }),
        Transform::from_xyz(0.0, 3.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
        ChaseCamera {
            look_at: Vec3::ZERO,
            fov_deg: FOV_BASE_DEG,
            initialised: false,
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

fn follow_cart(
    pose: Option<Res<CartPose>>,
    sim: Res<CartSim>,
    track: Res<TrackState>,
    offset: Res<WorldOffset>,
    time: Res<Time>,
    camera: Single<(&mut Transform, &mut Projection, &mut ChaseCamera)>,
) {
    let Some(pose) = pose else { return };
    let (mut transform, mut projection, mut cam) = camera.into_inner();
    let dt = time.delta_secs();
    let v = sim.cur.v.abs();

    // Desired eye: on the tube axis line behind the cart, raised above the rails.
    let s_eye = pose.s - ARM_BACK;
    let eye_frame = track.track.eval(s_eye).unwrap_or(pose.frame);
    let up_eye = level_up(eye_frame.tangent);
    let desired_eye = eye_frame.pos + up_eye * ARM_UP;

    // Look target ahead along the track.
    let look = (LOOK_BASE + LOOK_PER_MPS * v).min(LOOK_MAX);
    let look_frame = track.track.eval(pose.s + look).unwrap_or(pose.frame);
    let desired_look = look_frame.pos + level_up(look_frame.tangent) * 1.0;

    let desired_eye_r = offset.render(desired_eye);
    let desired_look_r = offset.render(desired_look);
    let fov_target =
        FOV_BASE_DEG + (FOV_MAX_DEG - FOV_BASE_DEG) * ((v / FOV_SPEED).min(1.0) as f32);

    if !cam.initialised {
        transform.translation = desired_eye_r;
        cam.look_at = desired_look_r;
        cam.fov_deg = fov_target;
        cam.initialised = true;
    } else {
        let k = |rate: f32| 1.0 - (-rate * dt).exp();
        transform.translation = transform.translation.lerp(desired_eye_r, k(POS_RATE));
        cam.look_at = cam.look_at.lerp(desired_look_r, k(LOOK_RATE));
        cam.fov_deg += (fov_target - cam.fov_deg) * k(FOV_RATE);
    }

    // Clamp inside the tube around the eye's track frame.
    let axis = offset.render(eye_frame.pos + up_eye * TUBE_AXIS_HEIGHT);
    let t = eye_frame.tangent.as_vec3();
    let mut rel = transform.translation - axis;
    rel -= t * rel.dot(t);
    let r_max = (TUBE_RADIUS - WALL_MARGIN) as f32;
    if rel.length() > r_max {
        rel = rel.normalize() * r_max;
    }
    let up = up_eye.as_vec3();
    let floor_min = (TUBE_FLOOR - TUBE_AXIS_HEIGHT + WALL_MARGIN) as f32;
    let h = rel.dot(up);
    if h < floor_min {
        rel += up * (floor_min - h);
    }
    let along = (transform.translation - axis).dot(t);
    transform.translation = axis + rel + t * along;

    transform.look_at(cam.look_at, Vec3::Y);
    if let Projection::Perspective(p) = &mut *projection {
        p.fov = cam.fov_deg.to_radians();
    }
}
