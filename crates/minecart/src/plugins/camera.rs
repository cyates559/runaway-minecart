//! Spring-arm chase camera (SPEC §10): rides a few metres behind the cart, looks ahead along
//! the track, widens its field of view with speed, stays out of the rock (R9: the density
//! field sampled along the arm; the greybox tube where there is no field), rolls with the
//! cart at ≈ 30 % (damped) and shakes when lifted wheels land. After a crash it detaches and
//! orbits the ragdoll slowly (R4), still out of the rock.

use bevy::ecs::system::SystemParam;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use leafwing_input_manager::prelude::*;

use super::input::Action;
use glam::DVec3;

use super::cart::{CartPose, CartSim, CartVisualSet};
use super::derail::Crash;
use super::place::Place;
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

/// The showroom's orbit input besides `Action::Look`: the pad's right stick read directly
/// (the note box owns the keyboard) and a right-button mouse drag.
#[derive(SystemParam)]
pub struct OrbitInput<'w, 's> {
    pads: Query<'w, 's, &'static Gamepad>,
    mouse: Res<'w, AccumulatedMouseMotion>,
    buttons: Res<'w, ButtonInput<MouseButton>>,
}

impl OrbitInput<'_, '_> {
    fn pad_right_stick(&self) -> Vec2 {
        self.pads
            .iter()
            .map(|p| p.right_stick())
            .find(|v| v.length() > 0.15)
            .unwrap_or(Vec2::ZERO)
    }
}

/// `Update` set that moves the camera; things projected to the screen run after it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CameraSet;

/// F5 (L1 dev tool): freeze the sim and put the camera on an orbit close around the cart,
/// driven by the right stick / I J K L or a right-button mouse drag (user, 2026-12-12: no
/// automatic spinning). `[` / `]` zoom. `--showroom` sets `spin` so scripted screenshots
/// still sweep round. The F8 note box opens the same orbit (R10 fix, user 2026-12-17: "Any
/// reason F5 and F8 can't be the same tool?"); Start / Esc leave either and the chase camera
/// resumes exactly where it was.
#[derive(Resource, Debug, Clone, Copy)]
pub struct Showroom {
    pub on: bool,
    pub radius: f32,
    pub spin: bool,
    /// Orbit angle; taken from the camera's current bearing when the showroom opens.
    pub yaw: Option<f32>,
    pub pitch: f32,
    /// Opened by the note box: the box owns the keyboard, so only the pad's right stick and
    /// the mouse turn the orbit, and the box closes it.
    pub note: bool,
    /// A tester note's second frame is being taken: the camera stands over the cart and looks
    /// back along the track ([`look_back_view`]) until this clears, then returns to where it
    /// was. Set and cleared by `tester_notes`, between the forward shot and the note box.
    pub look_back: bool,
    /// The view the look-back took over from.
    back_saved: Option<SavedView>,
    /// The chase camera's view when the showroom took over, put back when it ends.
    saved: Option<SavedView>,
    /// Real time the showroom was left, for the menu-key swallow.
    closed_at: f64,
}

/// Where the chase camera stood (render space) before the showroom took over.
#[derive(Debug, Clone, Copy)]
struct SavedView {
    eye: Vec3,
    look_at: Vec3,
    roll: f32,
}

impl Default for Showroom {
    fn default() -> Self {
        Self {
            on: false,
            radius: SHOWROOM_RADIUS,
            spin: false,
            yaw: None,
            pitch: SHOWROOM_PITCH,
            note: false,
            look_back: false,
            back_saved: None,
            saved: None,
            closed_at: f64::NEG_INFINITY,
        }
    }
}

impl Showroom {
    /// Start the orbit from the camera's current bearing; `note` when the note box opens it.
    pub fn open(&mut self, note: bool) {
        self.on = true;
        self.note = note;
        self.yaw = None;
        self.spin = false;
    }

    /// Leave the orbit; the chase camera is restored on the next camera update.
    pub fn close(&mut self, real_now: f64) {
        self.on = false;
        self.note = false;
        self.closed_at = real_now;
    }

    /// True while the menus must ignore Esc / Start: the showroom is up (they leave it), or
    /// was just left.
    pub fn blocks_menus(&self, real_now: f64) -> bool {
        self.on || real_now - self.closed_at < SHOWROOM_SWALLOW_SECS
    }
}

/// The eye and the point looked at for a note's look-back frame (RETRO "review-r10" item 2: a
/// note that says "behind me" had only a frame looking ahead): from over the cart, back along
/// the track and a little down, so the rails just ridden and the rock around them fill the
/// frame and the cart's rear edge sits at the bottom. `tangent` is the direction of travel.
pub fn look_back_view(body: Vec3, tangent: Vec3) -> (Vec3, Vec3) {
    let t = tangent.normalize_or_zero();
    let eye = body + Vec3::Y * 1.7 + t * 0.4;
    (eye, body + Vec3::Y * 0.9 - t * 14.0)
}

const SHOWROOM_RADIUS: f32 = 3.0;
const SHOWROOM_RATE: f32 = 0.4;
const SHOWROOM_PITCH: f32 = 0.35;
/// Orbit speed on a full stick deflection, rad/s.
const SHOWROOM_LOOK_RATE: f32 = 1.6;
/// Mouse orbit in the showroom: radians per pixel of a right-button drag (user, 2026-12-17:
/// "the right stick or mouse orbits the cart").
const SHOWROOM_MOUSE_RATE: f32 = 0.005;
/// Esc / Start leaving the showroom is swallowed by the menus for this long after.
const SHOWROOM_SWALLOW_SECS: f64 = 0.3;
/// Free look in play: swing on a full deflection (rad) and how fast it follows the stick.
const FREE_LOOK_YAW: f32 = 2.1;
const FREE_LOOK_PITCH: f32 = 0.9;
const FREE_LOOK_RATE: f32 = 10.0;

fn toggle_showroom(
    keys: Res<ButtonInput<KeyCode>>,
    actions: Single<&ActionState<Action>>,
    real: Res<Time<Real>>,
    note: Res<super::tester_notes::NoteBox>,
    mut showroom: ResMut<Showroom>,
    menu: Res<super::menus::ActiveMenu>,
    mut reset: super::run::RunReset,
) {
    // The note box (F8) opens and closes its own orbit and owns the keys meanwhile.
    if note.phase != super::tester_notes::NotePhase::Closed || showroom.note {
        return;
    }
    let now = real.elapsed_secs_f64();
    if keys.just_pressed(KeyCode::F5) && *menu == super::menus::ActiveMenu::None {
        if showroom.on {
            showroom.close(now);
            reset.set_paused(false);
        } else {
            showroom.open(false);
            reset.set_paused(true);
        }
        info!("showroom {}", if showroom.on { "on" } else { "off" });
    } else if showroom.on && actions.just_pressed(&Action::Pause) {
        // Start / Esc leaves the showroom and resumes play (user, 2026-12-17: "the game
        // should resume normally, no camera issues") instead of pausing over it.
        showroom.close(now);
        reset.set_paused(false);
        info!("showroom off (Start / Esc)");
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
/// Wall clamp smoothing (R9, after the user's jitter report of 2026-12-15): how far ahead
/// along the track the arm is tested for rock, as a time at the cart's speed with bounds in
/// metres, how many samples cover that distance, how fast the reach may shorten for rock
/// that is only ahead (m/s along the arm; rock in the way now pulls it in at once) and the
/// rate it eases back out (1/s).
const CLAMP_AHEAD_SECS: f64 = 0.5;
const CLAMP_AHEAD_MIN: f64 = 2.0;
const CLAMP_AHEAD_MAX: f64 = 10.0;
const CLAMP_AHEAD_SAMPLES: usize = 6;
const CLAMP_SNAP_RATE: f32 = 8.0;
const CLAMP_RELEASE_RATE: f32 = 2.5;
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
    /// The smoothed eye before the wall clamp (render space): the spring arm's own state, so
    /// the clamp never feeds back into the smoothing.
    eye: Vec3,
    /// How far the rock safety net pulls the eye in along the arm, metres (R9): at once for
    /// rock in the way now, at a bounded rate ahead of rock the arm is about to meet, and
    /// eased back out to zero, so a hit never pops and a clear arm is never held short.
    pull: f32,
}

impl ChaseCamera {
    /// The render origin moved (R9 floating origin): the smoothed look target is in render
    /// space (the eye is the entity's `Transform`, shifted with every other `Rebase` entity).
    pub fn shift(&mut self, delta: Vec3) {
        self.look_at -= delta;
        self.eye -= delta;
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
            eye: Vec3::ZERO,
            pull: 0.0,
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
    /// The same for a place of the new mine, which has its own rock.
    Place {
        place: &'a Place,
        margin: f64,
    },
    Tube {
        extra: f32,
    },
}

/// Keep `point` out of the walls: with a field, march from `anchor` (a point in air near the
/// cart) toward it and stop where the rock comes within the margin; with the tube, the R1
/// clamp.
fn clamp_eye(
    point: Vec3,
    anchor: Vec3,
    frame: &minecart_gen::track::Frame,
    offset: &WorldOffset,
    walls: &Walls,
) -> Vec3 {
    match walls {
        Walls::Tube { extra } => clamp_in_tube(point, frame, offset, *extra),
        Walls::Rock { .. } | Walls::Place { .. } => {
            match wall_reach(point, anchor, offset, walls) {
                Some(t) => {
                    let arm = point - anchor;
                    anchor + arm * (t / arm.length().max(1e-4))
                }
                None => point,
            }
        }
    }
}

/// An orbit eye (the crash orbit, the showroom and the note camera) kept out of the rock and
/// out of the cart: marched from the tunnel axis over the cart, which is air in any tunnel,
/// rather than from the focus (the cart may sit nearer a wall than the margin, and marching from
/// it put the eye inside the tub: R10 item 21 and the user's "my camera keeps getting stuck
/// inside the cart when I go to make a note"); an eye left nearer the focus than
/// `ORBIT_MIN_DIST` slides along the track, where the tunnel is open.
fn clamp_orbit(
    point: Vec3,
    focus: Vec3,
    frame: &minecart_gen::track::Frame,
    offset: &WorldOffset,
    walls: &Walls,
) -> Vec3 {
    if let Walls::Place { place, margin } = walls {
        return clamp_orbit_in_place(point, focus, frame, offset, (place, *margin), walls);
    }
    let axis = offset.render(frame.pos + level_up(frame.tangent) * TUBE_AXIS_HEIGHT);
    let mut p = clamp_eye(point, axis, frame, offset, walls);
    let d = p.distance(focus);
    if d < ORBIT_MIN_DIST {
        let t = frame.tangent.as_vec3();
        let side = if (p - focus).dot(t) >= 0.0 { 1.0 } else { -1.0 };
        p += t * side * (ORBIT_MIN_DIST - d);
    }
    p
}

/// The same in a place of the new mine, where a wreck may lie at the foot of a cave, far from
/// the track it left: marched from the open right over it, and where a wall leaves no room on
/// this side of it, looked at from above.
fn clamp_orbit_in_place(
    point: Vec3,
    focus: Vec3,
    frame: &minecart_gen::track::Frame,
    offset: &WorldOffset,
    (place, margin): (&Place, f64),
    walls: &Walls,
) -> Vec3 {
    let open = |p: &Vec3| place.depth(offset.0 + p.as_dvec3()) < -margin;
    let over = [1.0, 1.6, 2.4, 0.6].map(|h| focus + Vec3::Y * h);
    let Some(from) = over.into_iter().find(open) else {
        let axis = offset.render(frame.pos + level_up(frame.tangent) * TUBE_AXIS_HEIGHT);
        return clamp_eye(point, axis, frame, offset, walls);
    };
    let p = clamp_eye(point, from, frame, offset, walls);
    let short = 1.0 - ((p - focus).length() / ORBIT_MIN_DIST).min(1.0);
    if short <= 0.0 {
        return p;
    }
    let above = clamp_eye(from + Vec3::Y * ORBIT_RADIUS, from, frame, offset, walls);
    p.lerp(above, short.sqrt())
}

/// How far along the arm from `anchor` toward `point` the eye may go before the rock comes
/// within the margin, metres; `None` when the whole arm is clear. Marched in steps no longer
/// than the margin (rock within the margin spans at least twice that along any line, so no
/// step can skip it), bisected, then refined with the density's slope, so the result moves
/// continuously as the arm swings instead of in bisection quanta.
fn wall_reach(point: Vec3, anchor: Vec3, offset: &WorldOffset, walls: &Walls) -> Option<f32> {
    let margin = match walls {
        Walls::Rock { margin, .. } | Walls::Place { margin, .. } => *margin,
        Walls::Tube { .. } => return None,
    };
    let a = offset.0 + anchor.as_dvec3();
    let b = offset.0 + point.as_dvec3();
    let len = a.distance(b);
    if len < 1e-3 {
        return None;
    }
    let dir = (b - a) / len;
    let level = -margin;
    let sd: Box<dyn Fn(f64) -> f64> = match walls {
        Walls::Rock { field, .. } => {
            let idx = field.carve.candidates(a.min(b), a.max(b));
            Box::new(move |t| field.density_among_opts(&idx, a + dir * t, false))
        }
        Walls::Place { place, .. } => Box::new(move |t| place.depth(a + dir * t)),
        Walls::Tube { .. } => return None,
    };
    let step = margin.min(0.5);
    let mut ok = 0.0;
    let mut d_ok = sd(0.0);
    if d_ok > level {
        return Some(0.0);
    }
    let mut t = 0.0;
    let mut hit = None;
    while t < len {
        t = (t + step).min(len);
        let d = sd(t);
        if d <= level {
            ok = t;
            d_ok = d;
        } else {
            hit = Some((t, d));
            break;
        }
    }
    let (mut bad, mut d_bad) = hit?;
    for _ in 0..4 {
        let m = (ok + bad) * 0.5;
        let d = sd(m);
        if d <= level {
            ok = m;
            d_ok = d;
        } else {
            bad = m;
            d_bad = d;
        }
    }
    // Secant step inside the bracket: the density is close to a signed distance there.
    let span = d_bad - d_ok;
    let f = if span > 1e-9 {
        ((level - d_ok) / span).clamp(0.0, 1.0)
    } else {
        0.0
    };
    Some((ok + (bad - ok) * f) as f32)
}

/// The spring arm the tuning asks for at track distance `s` (render space): the look target
/// over the cart and the eye behind it as seen from the upcoming track, swung by the free
/// look. Shared by the frame's own arm and the wall clamp's look ahead along the track.
#[allow(clippy::too_many_arguments)]
fn chase_arm(
    track: &minecart_gen::track::Track,
    frame: &minecart_gen::track::Frame,
    s: f64,
    v: f64,
    tune: &CameraTuning,
    look_yaw: f32,
    look_pitch: f32,
    offset: &WorldOffset,
) -> (Vec3, Vec3) {
    let up = level_up(frame.tangent);
    let cart = frame.pos + up * 0.8;
    let look = (tune.look_base + tune.look_per_mps * v).min(tune.look_max);
    let look_frame = track.eval(s + look).unwrap_or(*frame);
    let mut dir = look_frame.pos - cart;
    dir -= up * dir.dot(up);
    let dir = dir.try_normalize().unwrap_or(frame.tangent);
    let desired_eye = cart - dir * tune.arm_back + up * tune.arm_up;
    let anchor = offset.render(cart);
    let arm = Quat::from_rotation_y(-look_yaw) * (offset.render(desired_eye) - anchor);
    let right = Vec3::Y.cross(arm).normalize_or_zero();
    let arm = Quat::from_axis_angle(right, -look_pitch) * arm;
    (anchor, anchor + arm)
}

/// The rock safety net of the chase eye (user, 2026-12-15, option 1): `eye` (already clamped
/// to the tube, which is the camera's real limit) pulled in along the arm from `anchor` by a
/// smoothed reach wherever the rock itself comes within the margin, which the tube does not
/// describe (plugs, dead ends, the odd deep bulge). The arm is tested where it is now and
/// where `arm_ahead` puts it over the next half second of track, so rock ahead shortens the
/// reach before it arrives, at a bounded rate; rock in the way now shortens it at once; the
/// reach eases back out. Without a field, `eye` as it is.
#[allow(clippy::too_many_arguments)]
fn settle_eye(
    cam: &mut ChaseCamera,
    eye: Vec3,
    anchor: Vec3,
    v: f64,
    dt: f32,
    offset: &WorldOffset,
    walls: &Walls,
    arm_ahead: impl Fn(f64) -> Option<(Vec3, Vec3)>,
) -> Vec3 {
    let arm = eye - anchor;
    let len = arm.length();
    if !matches!(walls, Walls::Rock { .. }) || len < 1e-4 {
        cam.pull = 0.0;
        return eye;
    }
    let now = wall_reach(eye, anchor, offset, walls).unwrap_or(len);
    let ahead = (v * CLAMP_AHEAD_SECS).clamp(CLAMP_AHEAD_MIN, CLAMP_AHEAD_MAX);
    let mut soon = len;
    for i in 1..=CLAMP_AHEAD_SAMPLES {
        let d = ahead * i as f64 / CLAMP_AHEAD_SAMPLES as f64;
        let Some((a, e)) = arm_ahead(d) else { break };
        if let Some(t) = wall_reach(e, a, offset, walls) {
            soon = soon.min(t);
        }
    }
    let k = 1.0 - (-CLAMP_RELEASE_RATE * dt).exp();
    let target = (len - now.min(soon)).max(0.0);
    if target > cam.pull {
        cam.pull = (cam.pull + CLAMP_SNAP_RATE * dt).min(target);
    } else {
        cam.pull += (target - cam.pull) * k;
    }
    // Never in the rock now, whatever the rate limit says.
    cam.pull = cam.pull.max(len - now).min(len);
    anchor + arm * ((len - cam.pull) / len)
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
    orbit: OrbitInput,
    camera: Single<(&mut Transform, &mut Projection, &mut ChaseCamera)>,
    terrain_settings: Res<super::terrain::TerrainSettings>,
    terrain: Res<super::terrain::TerrainState>,
    place: Option<Res<Place>>,
) {
    let Some(pose) = pose else { return };
    let (mut transform, mut projection, mut cam) = camera.into_inner();
    // The crash orbit and the showroom keep clear of the rock itself (the density field, with
    // the full lattice allowance) where there is one, the greybox tube otherwise. The chase
    // camera is clamped to the tube pulled in by the R8 allowance (`tube_extra`: a fixed limit
    // along the tunnel, so the eye never bobs with the ceiling), with the rock as a safety net
    // at the bare wall margin (`net`); user, 2026-12-15.
    let d = &terrain_settings.density;
    let lattice = d.mesh_style == minecart_gen::mesh::MeshStyle::Lattice;
    let (facet, half_cell) = if lattice {
        (0.5 * d.cell_size * 3f64.sqrt(), 0.5 * d.cell_size)
    } else {
        (0.0, 0.0)
    };
    let allowance = (d.wall_noise + d.radius_wobble + half_cell) as f32;
    let field = (terrain.field.as_deref()).filter(|_| terrain_settings.enabled);
    let (walls, tube_extra, net) = match (place.as_deref(), field) {
        (Some(place), _) => {
            let rock = |margin| Walls::Place { place, margin };
            let (far, near) = (rock(WALL_MARGIN + facet), rock(WALL_MARGIN));
            (far, allowance, Some(near))
        }
        (None, Some(field)) => {
            let rock = |margin| Walls::Rock { field, margin };
            let (far, near) = (rock(WALL_MARGIN + facet), rock(WALL_MARGIN));
            (far, allowance, Some(near))
        }
        _ => (Walls::Tube { extra: 0.0 }, 0.0, None),
    };
    let stick = actions.axis_pair(&Action::Look);
    if showroom.look_back && cam.initialised {
        if showroom.back_saved.is_none() {
            showroom.back_saved = Some(SavedView {
                eye: transform.translation,
                look_at: cam.look_at,
                roll: cam.roll,
            });
        }
        let (eye, target) = look_back_view(pose.body_pos, pose.frame.tangent.as_vec3());
        transform.translation = eye;
        transform.look_at(target, Vec3::Y);
        cam.eye = eye;
        cam.look_at = target;
        cam.roll = 0.0;
        cam.pull = 0.0;
        return;
    }
    if let Some(v) = showroom.back_saved.take() {
        // The look-back frame is taken: back to the view it interrupted (the note box's orbit
        // starts from there, as before).
        if cam.initialised {
            transform.translation = v.eye;
            cam.eye = v.eye;
            cam.look_at = v.look_at;
            cam.roll = v.roll;
            transform.look_at(v.look_at, Vec3::Y);
        }
    }
    if showroom.on && cam.initialised {
        if showroom.saved.is_none() {
            showroom.saved = Some(SavedView {
                eye: transform.translation,
                look_at: cam.look_at,
                roll: cam.roll,
            });
        }
        let focus = pose.body_pos + Vec3::Y * 0.5;
        let rdt = real.delta_secs();
        let spin = if showroom.spin { SHOWROOM_RATE } else { 0.0 };
        // Under the note box the keyboard types (I J K L would also orbit), so only the pad's
        // right stick turns the orbit there; a right-button mouse drag always does.
        let turn = if showroom.note {
            orbit.pad_right_stick()
        } else {
            stick
        };
        let mut turn = turn * SHOWROOM_LOOK_RATE * rdt;
        if orbit.buttons.pressed(MouseButton::Right) {
            turn += orbit.mouse.delta * SHOWROOM_MOUSE_RATE;
        }
        let d = transform.translation - focus;
        let yaw = showroom.yaw.get_or_insert(d.z.atan2(d.x));
        *yaw += turn.x + spin * rdt;
        let angle = *yaw;
        showroom.pitch = (showroom.pitch + turn.y).clamp(-0.25, 1.35);
        let (sp, cp) = showroom.pitch.sin_cos();
        let r = showroom.radius;
        let desired = focus + Vec3::new(angle.cos() * cp * r, 0.1 + sp * r, angle.sin() * cp * r);
        let k = 1.0 - (-3.0 * rdt).exp();
        transform.translation = clamp_orbit(
            transform.translation.lerp(desired, k),
            focus,
            &pose.frame,
            &offset,
            &walls,
        );
        cam.look_at = cam.look_at.lerp(focus, k);
        cam.roll = 0.0;
        transform.look_at(cam.look_at, Vec3::Y);
        cam.eye = transform.translation;
        cam.pull = 0.0;
        return;
    }
    if let Some(v) = showroom.saved.take() {
        // The showroom ended: the chase camera resumes exactly where it was (user,
        // 2026-12-17), unless the run restarted or crashed meanwhile.
        if cam.initialised && !crash.active() {
            transform.translation = v.eye;
            cam.eye = v.eye;
            cam.look_at = v.look_at;
            cam.roll = v.roll;
            transform.look_at(v.look_at, Vec3::Y);
        }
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
        cam.eye = transform.translation;
        cam.pull = 0.0;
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
    let eye_frame = track
        .track
        .eval(pose.s - tune.arm_back)
        .unwrap_or(pose.frame);
    let kl = 1.0 - (-FREE_LOOK_RATE * dt).exp();
    cam.look_yaw += (stick.x * FREE_LOOK_YAW - cam.look_yaw) * kl;
    cam.look_pitch += (stick.y * FREE_LOOK_PITCH - cam.look_pitch) * kl;
    let (desired_look_r, desired_eye_r) = chase_arm(
        &track.track,
        &pose.frame,
        pose.s,
        v,
        &tune,
        cam.look_yaw,
        cam.look_pitch,
        &offset,
    );
    let fov_target =
        FOV_BASE_DEG + (FOV_MAX_DEG - FOV_BASE_DEG) * ((v / FOV_SPEED).min(1.0) as f32);

    let roll_target = ROLL_FOLLOW * phi as f32;
    if !cam.initialised {
        cam.eye = desired_eye_r;
        cam.pull = 0.0;
        cam.look_at = desired_look_r;
        cam.fov_deg = fov_target;
        cam.roll = roll_target;
        cam.shake_amp = 0.0;
        cam.initialised = true;
    } else {
        let k = |rate: f32| 1.0 - (-rate * dt).exp();
        cam.eye = cam.eye.lerp(desired_eye_r, k(tune.pos_rate));
        cam.look_at = cam.look_at.lerp(desired_look_r, k(LOOK_RATE));
        cam.fov_deg += (fov_target - cam.fov_deg) * k(FOV_RATE);
        cam.roll += (roll_target - cam.roll) * k(ROLL_RATE);
        cam.shake_amp *= (-SHAKE_DECAY * dt).exp();
        cam.shake_phase += SHAKE_HZ * dt;
    }

    // Keep the eye inside the tube (R8's limit), then out of any rock the tube does not know.
    let in_tube = clamp_in_tube(cam.eye, &eye_frame, &offset, tube_extra);
    transform.translation = match &net {
        None => in_tube,
        Some(net) => {
            let (yaw, pitch) = (cam.look_yaw, cam.look_pitch);
            settle_eye(
                &mut cam,
                in_tube,
                desired_look_r,
                v,
                dt,
                &offset,
                net,
                |d| {
                    let f = track.track.eval(pose.s + d)?;
                    let (a, e) =
                        chase_arm(&track.track, &f, pose.s + d, v, &tune, yaw, pitch, &offset);
                    let ef = track.track.eval(pose.s + d - tune.arm_back).unwrap_or(f);
                    Some((a, clamp_in_tube(e, &ef, &offset, tube_extra)))
                },
            )
        }
    };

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
        transform.translation = clamp_orbit(transform.translation, focus, &frame, offset, walls);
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A note's second frame looks back along the track from over the cart, whatever the
    /// heading and the grade.
    #[test]
    fn the_look_back_view_looks_back_from_over_the_cart() {
        for tangent in [
            Vec3::NEG_Z,
            Vec3::X,
            Vec3::new(0.6, -0.3, 0.7),
            Vec3::new(-1.0, 0.4, 0.2),
        ] {
            let body = Vec3::new(10.0, -40.0, 7.0);
            let (eye, target) = look_back_view(body, tangent);
            let look = (target - eye).normalize();
            assert!(look.dot(tangent.normalize()) < -0.95, "{tangent}: {look}");
            assert!(eye.y > body.y + 1.5 && (eye - body).length() < 2.5, "{eye}");
        }
    }
    use minecart_gen::density::{DensityField, DensityParams};
    use minecart_gen::track::{PlanParams, Planner, Track};

    /// Rides the default chase eye (2.8 m above the rails) along a seeded tunnel at speed, clamped
    /// to the tube with the R8 allowance either alone or with the rock safety net on top, and
    /// reports the worst per-frame move of the eye relative to the cart (jitter, metres), the
    /// worst intrusion past the net's margin (metres, 0 when none), the total acceleration
    /// (metres, a shake measure) and how many frames each clamp actually moved the eye.
    fn ride(with_net: bool) -> (f32, f64, f32, usize, usize) {
        let net_margin = WALL_MARGIN;
        let mut track = Track::new();
        Planner::new(3, PlanParams::default()).plan_to(&mut track, 400.0);
        let params = DensityParams::default();
        let field = DensityField::new(&track, 3, params);
        let net = Walls::Rock {
            field: &field,
            margin: net_margin,
        };
        let tube_extra = (params.wall_noise + params.radius_wobble + 0.5 * params.cell_size) as f32;
        let offset = WorldOffset::default();
        let tune = CameraTuning::default();
        let mut cam = ChaseCamera {
            look_at: Vec3::ZERO,
            fov_deg: 0.0,
            roll: 0.0,
            shake_amp: 0.0,
            shake_phase: 0.0,
            initialised: false,
            orbit_start: None,
            look_yaw: 0.0,
            look_pitch: 0.0,
            eye: Vec3::ZERO,
            pull: 0.0,
        };
        let dt = 1.0 / 144.0;
        let v = 13.0;
        let mut s = 30.0;
        let mut last_rel: Option<Vec3> = None;
        let mut last_step: Option<Vec3> = None;
        let mut worst_step = 0.0f32;
        let mut worst_in = 0.0f64;
        let mut accel = 0.0f32;
        let mut tube_frames = 0usize;
        let mut net_frames = 0usize;
        let t0 = std::time::Instant::now();
        for _ in 0..1200 {
            s += v * dt as f64;
            let frame = track.eval(s).expect("on the track");
            let (anchor, desired) = chase_arm(&track, &frame, s, v, &tune, 0.0, 0.0, &offset);
            let k = 1.0 - (-tune.pos_rate * dt).exp();
            if !cam.initialised {
                cam.eye = desired;
                cam.initialised = true;
            }
            cam.eye = cam.eye.lerp(desired, k);
            let eye_frame = track.eval(s - tune.arm_back).unwrap_or(frame);
            let in_tube = clamp_in_tube(cam.eye, &eye_frame, &offset, tube_extra);
            if (in_tube - cam.eye).length() > 0.01 {
                tube_frames += 1;
            }
            let pos = if with_net {
                settle_eye(&mut cam, in_tube, anchor, v, dt, &offset, &net, |d| {
                    let f = track.eval(s + d)?;
                    let (a, e) = chase_arm(&track, &f, s + d, v, &tune, 0.0, 0.0, &offset);
                    let ef = track.eval(s + d - tune.arm_back).unwrap_or(f);
                    Some((a, clamp_in_tube(e, &ef, &offset, tube_extra)))
                })
            } else {
                in_tube
            };
            if (pos - in_tube).length() > 0.01 {
                net_frames += 1;
            }
            let rel = pos - anchor;
            if let Some(prev) = last_rel {
                let step = rel - prev;
                worst_step = worst_step.max(step.length());
                if let Some(ps) = last_step {
                    accel += (step - ps).length();
                }
                last_step = Some(step);
            }
            let d = field.density_smooth(offset.0 + pos.as_dvec3());
            worst_in = worst_in.max(d + net_margin);
            last_rel = Some(rel);
        }
        eprintln!(
            "net {with_net} at {net_margin}: worst step {worst_step:.3} m/frame, total acceleration {accel:.2} m, intrusion {worst_in:.3} m, tube moved the eye on {tube_frames} frames, the net on {net_frames}, {:.1} us per frame",
            t0.elapsed().as_secs_f64() * 1e6 / 1200.0
        );
        (worst_step, worst_in, accel, tube_frames, net_frames)
    }

    /// Over the plunges (round yard-1), ridden with the cart's own step: the eye never looks
    /// straight down, where the picture would flip over, it stays out of the rock and behind
    /// the cart, and the track 1 s ahead is in the picture (run with `--nocapture`).
    #[test]
    fn the_camera_rides_down_the_plunges() {
        use minecart_gen::track::{RepeatingSource, TurtleState};
        use minecart_gen::yard::plunges;
        let lap = plunges::build();
        let mut track = Track::new();
        RepeatingSource::new(
            lap.pieces.clone(),
            TurtleState::new(DVec3::ZERO, 0.0, lap.pitch_deg.to_radians()),
        )
        .extend_to(&mut track, lap.len);
        let params = DensityParams::default();
        let field = DensityField::new(&track, 1, params);
        let net = Walls::Rock {
            field: &field,
            margin: WALL_MARGIN + 0.5 * params.cell_size * 3f64.sqrt(),
        };
        let tube_extra = (params.wall_noise + params.radius_wobble + 0.5 * params.cell_size) as f32;
        let offset = WorldOffset::default();
        let tune = CameraTuning::default();
        let mut cam = ChaseCamera {
            look_at: Vec3::ZERO,
            fov_deg: FOV_BASE_DEG,
            roll: 0.0,
            shake_amp: 0.0,
            shake_phase: 0.0,
            initialised: false,
            orbit_start: None,
            look_yaw: 0.0,
            look_pitch: 0.0,
            eye: Vec3::ZERO,
            pull: 0.0,
        };
        let dt = 1.0 / 120.0;
        let sim = super::super::cart::player_params();
        let mut st = minecart_sim::CartState::at_speed(12.0, plunges::SPEED);
        for mark in &lap.marks {
            let (mut down, mut at, mut near, mut far) = (0.0f32, 0.0, f32::INFINITY, 0.0f32);
            let (mut rock, mut unseen) = (f64::NEG_INFINITY, f32::NEG_INFINITY);
            while st.s < mark.s1 + 30.0 {
                assert!(st.v > 5.0, "the cart stands at {:.0} m", st.s);
                minecart_sim::step(&mut st, &Default::default(), &sim, &track, dt as f64);
                let (s, v) = (st.s, st.v);
                let frame = track.eval(s).unwrap();
                let (anchor, desired) = chase_arm(&track, &frame, s, v, &tune, 0.0, 0.0, &offset);
                if !cam.initialised {
                    (cam.eye, cam.look_at, cam.initialised) = (desired, anchor, true);
                }
                let k = |rate: f32| 1.0 - (-rate * dt).exp();
                cam.eye = cam.eye.lerp(desired, k(tune.pos_rate));
                cam.look_at = cam.look_at.lerp(anchor, k(LOOK_RATE));
                let fov =
                    FOV_BASE_DEG + (FOV_MAX_DEG - FOV_BASE_DEG) * ((v / FOV_SPEED).min(1.0) as f32);
                cam.fov_deg += (fov - cam.fov_deg) * k(FOV_RATE);
                let ef = track.eval(s - tune.arm_back).unwrap_or(frame);
                let in_tube = clamp_in_tube(cam.eye, &ef, &offset, tube_extra);
                let eye = settle_eye(&mut cam, in_tube, anchor, v, dt, &offset, &net, |d| {
                    let f = track.eval(s + d)?;
                    let (a, e) = chase_arm(&track, &f, s + d, v, &tune, 0.0, 0.0, &offset);
                    let ef = track.eval(s + d - tune.arm_back).unwrap_or(f);
                    Some((a, clamp_in_tube(e, &ef, &offset, tube_extra)))
                });
                if s < mark.s0 {
                    continue;
                }
                let look = (cam.look_at - eye).normalize();
                let ahead = Vec3::new(frame.tangent.x as f32, 0.0, frame.tangent.z as f32);
                assert!(look.dot(ahead) > 0.0, "the picture flips over at {s:.0} m");
                let angle = (-look.y).asin().to_degrees();
                if angle > down {
                    (down, at) = (angle, s - mark.s0);
                }
                near = near.min(eye.distance(anchor));
                far = far.max(eye.distance(anchor));
                rock = rock.max(field.density_smooth(eye.as_dvec3()));
                let to = (track.eval(s + v).unwrap().pos.as_vec3() - eye).normalize();
                unseen = unseen.max(to.angle_between(look).to_degrees() - 0.5 * cam.fov_deg);
            }
            eprintln!(
                "{}: looks down {down:.0} degrees at the most ({at:.0} m in), the eye {near:.1} to {far:.1} m from the cart, {:.2} m clear of rock, the track 1 s ahead {:.0} degrees inside the picture's edge",
                mark.words, -rock, -unseen
            );
            assert!(down < 85.0, "{}: looks down {down:.0} degrees", mark.words);
            assert!(near > 2.0 && far < 12.0 && rock < 0.0, "{}", mark.words);
        }
    }

    /// R10 item 21 and the user's "my camera keeps getting stuck inside the cart when I go to
    /// make a note": through tunnels, timbered stretches, a sky cut and a hall of seed
    /// 13466426571386268339, the showroom orbit started from the chase eye never comes within
    /// 1.6 m of the cart (clear of the tub), on its first frame or after settling, and ends in air.
    #[test]
    fn the_note_camera_stays_out_of_the_cart() {
        let seed = 13466426571386268339u64;
        let mut track = Track::new();
        let mut planner = Planner::new(seed, PlanParams::default());
        planner.plan_to(&mut track, 2_100.0);
        let space = *planner.space();
        let d = DensityParams::default();
        let field = DensityField::new_with_space(&track, seed, d, space.params);
        let facet = 0.5 * d.cell_size * 3f64.sqrt();
        let walls = Walls::Rock {
            field: &field,
            margin: WALL_MARGIN + facet,
        };
        let offset = WorldOffset::default();
        let mut checked = 0;
        let mut s = 60.0;
        while s < 2_000.0 {
            let frame = track.eval(s).unwrap();
            let up = level_up(frame.tangent).as_vec3();
            let focus = offset.render(frame.pos) + up * 0.9;
            // The chase eye: behind the cart, up the arm.
            let mut eye = offset.render(track.eval(s - 5.8).unwrap_or(frame).pos) + up * 2.0;
            for (step, yaw0) in [(0usize, None), (1, Some(0.0f32))] {
                let _ = step;
                let mut yaw = yaw0;
                for frame_i in 0..400 {
                    let dd = eye - focus;
                    let a = *yaw.get_or_insert(dd.z.atan2(dd.x)) + 0.004;
                    yaw = Some(a);
                    let (sp, cp) = SHOWROOM_PITCH.sin_cos();
                    let r = SHOWROOM_RADIUS;
                    let desired =
                        focus + Vec3::new(a.cos() * cp * r, 0.1 + sp * r, a.sin() * cp * r);
                    let k = 1.0 - (-3.0f32 / 144.0).exp();
                    eye = clamp_orbit(eye.lerp(desired, k), focus, &frame, &offset, &walls);
                    let dist = eye.distance(focus);
                    assert!(
                        dist > 1.6,
                        "s = {s:.0}, frame {frame_i}: the eye is {dist:.2} m from the cart"
                    );
                }
                let dens = field.density_smooth(eye.as_dvec3());
                assert!(dens < 0.0, "s = {s:.0}: the eye ends in rock ({dens:.2})");
                checked += 1;
            }
            s += 37.0;
        }
        assert!(checked > 80, "{checked}");
    }

    /// How far the lattice mesh bulges into the air past the smooth (dither-free) surface the
    /// camera clamp reads: the worst and the 99.9th-percentile vertex over the first 400 m of
    /// a seeded tunnel. The camera's facet allowance must cover it.
    #[test]
    fn lattice_mesh_stays_within_the_camera_allowance() {
        use minecart_gen::density::leaf_ends;
        use minecart_gen::mesh::mesh_chunk_styled;
        let mut track = Track::new();
        Planner::new(3, PlanParams::default()).plan_to(&mut track, 400.0);
        let params = DensityParams::default();
        let field = DensityField::new(&track, 3, params);
        let facet = 0.5 * params.cell_size * 3f64.sqrt();
        let mut bulge = Vec::new();
        for c in field.chunks(&leaf_ends(&track)) {
            let chunk = mesh_chunk_styled(
                &field.chunk_field(c),
                c,
                params.cell_size,
                params.mesh_style,
            );
            for p in &chunk.positions {
                let w = field
                    .to_world(chunk.origin + DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
                let b = -field.density_smooth(w);
                // R10: inside a cavern or a sky cut the field is no longer a distance (the
                // slow roughness steepens it) and the walls are 10 m and more from the
                // camera; the allowance is about the tunnel, so only vertices within the
                // tube's reach of the track count.
                if b > facet
                    && track
                        .segments()
                        .flat_map(|sg| sg.samples.iter())
                        .all(|smp| smp.frame.pos.distance_squared(w) > 36.0)
                {
                    continue;
                }
                bulge.push(b);
            }
        }
        bulge.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let n = bulge.len();
        let pct = |q: f64| bulge[((n as f64 * q) as usize).min(n - 1)];
        eprintln!(
            "{n} vertices: bulge into air p50 {:.3} p99 {:.3} p99.9 {:.3} max {:.3} m",
            pct(0.5),
            pct(0.99),
            pct(0.999),
            bulge[n - 1]
        );
        assert!(
            pct(0.999) <= facet + 0.1,
            "p99.9 bulge {:.3} m past the facet allowance {facet:.3} m",
            pct(0.999)
        );
        assert!(
            bulge[n - 1] <= facet + WALL_MARGIN - 0.1,
            "worst bulge {:.3} m would come within 10 cm of the eye",
            bulge[n - 1]
        );
    }

    /// The user's report of 2026-12-15 (extreme jitter under the ceiling, then a visible bob):
    /// the chase eye is clamped to the tube's fixed limit as in R8, which the default arm sits
    /// just under, and the rock is only a safety net. The net must add no shake and the eye
    /// must stay out of the rock.
    #[test]
    fn chase_eye_rides_the_tube_and_the_rock_net_adds_no_shake() {
        let (raw_step, _, raw_accel, tube_frames, _) = ride(false);
        let (step, intrusion, accel, _, net_frames) = ride(true);
        assert!(
            intrusion < 0.05,
            "eye came {intrusion:.3} m past the wall margin"
        );
        assert!(
            accel <= raw_accel + 0.05 && step <= raw_step + 0.01,
            "the net added shake: {accel:.2} vs {raw_accel:.2} m of acceleration, worst step {step:.3} vs {raw_step:.3}"
        );
        // The tuned arm rides free of both clamps nearly all the way (the R8 feel).
        assert!(
            tube_frames < 120,
            "the tube held the eye on {tube_frames} of 1200 frames"
        );
        assert!(
            net_frames < 120,
            "the rock net held the eye on {net_frames} of 1200 frames"
        );
    }
}
