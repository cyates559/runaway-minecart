//! The camera (SPEC §10): during a ride it follows a few metres behind the cart, which is always
//! in the middle of the picture ([`super::ride_cam`]), widens its field of view with speed and
//! rolls with the cart at about 30 % (damped); it shakes when lifted wheels land. After a crash it
//! detaches and goes round the ragdoll slowly (R4), out of the rock. In F5 and under the note box
//! it flies ([`super::fly`]).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use leafwing_input_manager::prelude::*;

use super::input::Action;
use glam::DVec3;

use super::cart::{CartPose, CartSim, CartVisualSet};
use super::derail::Crash;
use super::fly::{Flight, FlyInput};
use super::place::Place;
use super::ride_cam::{self, zoom_ride, Follow, Look, RideEye, Tunnels, Ways, Zoom};
use super::track::{TrackState, TUBE_AXIS_HEIGHT, TUBE_FLOOR, TUBE_RADIUS};
use super::world::{Rebase, WorldOffset};
use minecart_gen::density::DensityField;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Showroom>()
            .init_resource::<CameraTuning>()
            .init_resource::<Zoom>()
            .init_resource::<Follow>()
            .add_systems(Startup, (ride_cam::load_zoom, ride_cam::load_follow))
            .add_systems(Startup, spawn_camera)
            .add_systems(
                Update,
                (toggle_showroom, zoom_ride, follow_cart.after(CartVisualSet))
                    .chain()
                    .in_set(CameraSet),
            );
    }
}

/// `Update` set that moves the camera; things projected to the screen run after it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CameraSet;

/// F5 (L1 dev tool) and the note box (F8) freeze the ride and let the camera fly ([`super::fly`]):
/// one tool (user, 2026-12-17: "Any reason F5 and F8 can't be the same tool?"), and since
/// 2026-12-25 it goes anywhere, through rock too, in place of an orbit round the cart that a
/// narrow cutting left no room for. Start / Esc leave either and the chase camera resumes
/// exactly where it was. `--showroom` sets `spin`: scripted screenshots go round the cart.
#[derive(Resource, Debug, Clone, Copy)]
pub struct Showroom {
    pub on: bool,
    /// Scripted only: the camera goes round the cart by itself, this far from it.
    pub spin: bool,
    pub radius: f32,
    /// The angle it is at; taken from the camera's bearing when it begins.
    yaw: Option<f32>,
    /// Where the camera has flown to; begun where the chase camera stood.
    pub flight: Option<Flight>,
    /// Opened by the note box: the box owns the keyboard, so only the pad and the mouse steer,
    /// and the box closes it.
    pub note: bool,
    /// Nothing steers the camera any more: the note's last picture is being taken.
    pub still: bool,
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
struct SavedView(Transform);

impl Default for Showroom {
    fn default() -> Self {
        Self {
            on: false,
            spin: false,
            radius: SHOWROOM_RADIUS,
            yaw: None,
            flight: None,
            note: false,
            still: false,
            look_back: false,
            back_saved: None,
            saved: None,
            closed_at: f64::NEG_INFINITY,
        }
    }
}

impl Showroom {
    /// Let the camera fly from where it is; `note` when the note box opens it.
    pub fn open(&mut self, note: bool) {
        self.on = true;
        self.note = note;
        self.yaw = None;
        self.spin = false;
        self.flight = None;
        self.still = false;
    }

    /// Leave it; the chase camera is restored on the next camera update.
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
    // The note box (F8) lets the camera fly by itself and owns the keys meanwhile.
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
/// Smoothing rate (per second) of the FOV (the eye's is `CameraTuning`).
const FOV_RATE: f32 = 3.0;
/// Keep the camera this far from the tube wall and floor.
pub const WALL_MARGIN: f64 = 0.45;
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

#[derive(Component, Default)]
pub struct ChaseCamera {
    /// What the camera looks at (render space).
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
    /// The eye's own state during a ride.
    ride: RideEye,
    /// Where the cart's body is, off its place on the rails.
    moved: Vec3,
}

impl ChaseCamera {
    /// The render origin moved (R9 floating origin): the point looked at is in render space
    /// (the eye is the entity's `Transform`, shifted with every other `Rebase` entity).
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
            fov_deg: FOV_BASE_DEG,
            ..default()
        },
        DistanceFog {
            color: super::lighting::FOG_COLOR,
            falloff: FogFalloff::from_visibility_squared(super::lighting::FOG_VIS_RANGE),
            ..default()
        },
    ));
}

pub(super) fn level_up(tangent: DVec3) -> DVec3 {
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
pub enum Walls<'a> {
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
pub(super) fn wall_reach(
    point: Vec3,
    anchor: Vec3,
    offset: &WorldOffset,
    walls: &Walls,
) -> Option<f32> {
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
    let step = margin.clamp(0.3, 0.5);
    // In a place the depth is about the distance to the rock: far from it the steps are longer.
    let (step, stride) = match walls {
        Walls::Place { .. } => (0.5, 0.6),
        _ => (step, 0.0),
    };
    let mut ok = 0.0;
    let mut d_ok = sd(0.0);
    if d_ok > level {
        return Some(0.0);
    }
    let mut t = 0.0;
    let mut hit = None;
    while t < len {
        t = (t + step.max(-d_ok * stride)).min(len);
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

/// Keep a point inside the greybox tube around a track frame (wall and floor margins), pulled
/// in by `extra` more where the voxel rock is rougher than the tube (R8).
pub(super) fn clamp_in_tube(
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

/// The rock there is: the game's, or a place's own.
#[derive(SystemParam)]
struct Around<'w> {
    terrain_settings: Res<'w, super::terrain::TerrainSettings>,
    terrain: Res<'w, super::terrain::TerrainState>,
    place: Option<Res<'w, Place>>,
    zoom: Res<'w, Zoom>,
    follow: Res<'w, Follow>,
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
    fly: FlyInput,
    cli: Res<crate::CliOptions>,
    camera: Single<(&mut Transform, &mut Projection, &mut ChaseCamera)>,
    around: Around,
) {
    let Around {
        terrain_settings,
        terrain,
        place,
        zoom,
        follow,
    } = around;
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
            // (During a ride only rock that is truly between the cart and the eye counts: the
            // place's rock comes within a hand of the rails here and there.)
            let rock = |margin| Walls::Place { place, margin };
            let (far, near) = (rock(WALL_MARGIN + facet), rock(0.0));
            (far, allowance, Some(near))
        }
        (None, Some(field)) => {
            let rock = |margin| Walls::Rock { field, margin };
            let (far, near) = (rock(WALL_MARGIN + facet), rock(WALL_MARGIN));
            (far, allowance, Some(near))
        }
        _ => (Walls::Tube { extra: 0.0 }, 0.0, None),
    };
    let stick = match cli.look {
        Some((x, y)) => Vec2::new(x, y),
        None => actions.axis_pair(&Action::Look),
    };
    if showroom.look_back && cam.initialised {
        if showroom.back_saved.is_none() {
            showroom.back_saved = Some(SavedView(*transform));
        }
        let (eye, target) = look_back_view(pose.body_pos, pose.frame.tangent.as_vec3());
        transform.translation = eye;
        transform.look_at(target, Vec3::Y);
        return;
    }
    if let Some(v) = showroom.back_saved.take() {
        // The look-back frame is taken: back to the view it interrupted (the note's flight
        // begins there).
        if cam.initialised {
            *transform = v.0;
        }
    }
    if showroom.on && cam.initialised {
        if showroom.saved.is_none() {
            showroom.saved = Some(SavedView(*transform));
        }
        let rdt = real.delta_secs();
        if showroom.spin {
            let focus = pose.body_pos + Vec3::Y * 0.5;
            let d = transform.translation - focus;
            let yaw = showroom.yaw.get_or_insert(d.z.atan2(d.x));
            *yaw += SHOWROOM_RATE * rdt;
            let (sin, cos) = yaw.sin_cos();
            let (sp, cp) = SHOWROOM_PITCH.sin_cos();
            let r = showroom.radius;
            let desired = focus + Vec3::new(cos * cp * r, 0.1 + sp * r, sin * cp * r);
            let k = 1.0 - (-3.0 * rdt).exp();
            transform.translation = clamp_orbit(
                transform.translation.lerp(desired, k),
                focus,
                &pose.frame,
                &offset,
                &walls,
            );
            transform.look_at(focus, Vec3::Y);
        } else {
            let mut flight = showroom
                .flight
                .unwrap_or_else(|| Flight::begin(&transform, cli.fly));
            if !showroom.still {
                flight.step(&fly.steer(showroom.note, rdt), rdt);
            }
            *transform = flight.transform();
            showroom.flight = Some(flight);
        }
        return;
    }
    showroom.flight = None;
    if let Some(v) = showroom.saved.take() {
        // The showroom ended: the chase camera (or the crash's) resumes exactly where it was
        // (user, 2026-12-17), unless the run restarted meanwhile.
        if cam.initialised {
            *transform = v.0;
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

    // Third-person camera (user, 2026-12-12): always aimed at the cart, which is in the middle
    // of the picture (2026-12-25). Free look swings the eye round the cart and springs back.
    let kl = 1.0 - (-FREE_LOOK_RATE * dt).exp();
    cam.look_yaw += (stick.x * FREE_LOOK_YAW - cam.look_yaw) * kl;
    cam.look_pitch += (stick.y * FREE_LOOK_PITCH - cam.look_pitch) * kl;
    let fov_target =
        FOV_BASE_DEG + (FOV_MAX_DEG - FOV_BASE_DEG) * ((v / FOV_SPEED).min(1.0) as f32);

    let roll_target = ROLL_FOLLOW * phi as f32;
    if !cam.initialised {
        cam.ride = RideEye::default();
        cam.moved = Vec3::ZERO;
        cam.fov_deg = fov_target;
        cam.roll = roll_target;
        cam.shake_amp = 0.0;
        cam.initialised = true;
    } else {
        let k = |rate: f32| 1.0 - (-rate * dt).exp();
        cam.fov_deg += (fov_target - cam.fov_deg) * k(FOV_RATE);
        cam.roll += (roll_target - cam.roll) * k(ROLL_RATE);
        cam.shake_amp *= (-SHAKE_DECAY * dt).exp();
        cam.shake_phase += SHAKE_HZ * dt;
    }

    let look = Look {
        yaw: cam.look_yaw,
        pitch: cam.look_pitch,
        zoom: zoom.now,
    };
    let ways = Ways {
        track: &track.track,
        offset: &offset,
        tune: &tune,
        tube_extra,
        rock: net,
        tunnels: (*follow == Follow::Rails).then(|| match place.as_deref() {
            Some(place) => Tunnels::Place(place),
            None => Tunnels::Space(track.planner.space()),
        }),
    };
    if let Some(eye) = ways.eye(&mut cam.ride, pose.s, v, &look, dt) {
        transform.translation = eye;
    }
    let rails = offset.render(pose.frame.pos);
    let over = level_up(pose.frame.tangent).as_vec3() * ride_cam::CART as f32;
    cam.look_at = ride_cam::middle(rails, pose.body_pos, &mut cam.moved, dt) + over;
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
}
