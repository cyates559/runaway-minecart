//! Derailed (SPEC §4.6, R4): on any failure the kinematic cart is hidden and an Avian ragdoll
//! takes over from its exact pose and velocity (tub, four wheels, a few debris pieces), colliding
//! with the rock (R9: the terrain chunks around the crash as triangle meshes; the greybox tube
//! where the rock is not up or the terrain is off), the rails and ties. `Time<Virtual>`
//! runs at 0.25× for a moment and eases back; once the ragdoll settles (or a timeout passes) the
//! score card opens. Everything spawned here carries [`Ragdoll`] and is despawned by a restart.

use avian3d::prelude::*;
use bevy::prelude::*;
use minecart_gen::track::{Segment, Track};
use minecart_sim::DerailCause;

use super::cart::{BodyPose, CartBody, CartSim, CartStepSet};
use super::cart_model::{build_lantern, build_tub, build_wheel, CartStyle};
use super::hazard_dress::{pit_depth, tie_state, TieState};
use super::menus::ActiveMenu;
use super::meshes::{flat_material, jitter, FlatMesh};
use super::terrain::{TerrainSettings, TerrainState};
use super::track::{
    ring_indices, tube_ring_pit, TrackState, GAUGE_HALF, RAIL_HEIGHT, TIE_HALF_LEN, TIE_HALF_WIDTH,
    TIE_THICKNESS, TUBE_AXIS_HEIGHT, TUBE_RADIUS, TUBE_RING_STEP,
};
use super::world::{Pace, Paused, WorldOffset};
use minecart_gen::track::HazardKind;

pub struct DerailPlugin;

impl Plugin for DerailPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(PhysicsPlugins::default())
            .init_resource::<Crash>()
            .add_systems(Startup, setup_assets)
            .add_systems(
                FixedUpdate,
                (spawn_ragdoll_on_derail, gate_physics)
                    .chain()
                    .in_set(DerailSet)
                    .after(CartStepSet),
            )
            .add_systems(Update, (watch_ragdoll, slow_mo, refresh_assets).chain());
    }
}

/// `FixedUpdate` set that turns a derail into a ragdoll, right after the cart step.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DerailSet;

/// Slow-motion (SPEC §4.6): `Time<Virtual>` speed while the crash unfolds, how long it is held
/// (real seconds) and how long the ease back to 1× takes.
pub const SLOWMO_SPEED: f32 = 0.25;
pub const SLOWMO_HOLD: f64 = 1.5;
pub const SLOWMO_EASE: f64 = 1.0;

/// The ragdoll counts as settled when the tub moves slower than this (m/s, rad/s)
/// for `SETTLE_TIME` virtual seconds; `SETTLE_TIMEOUT` real seconds end the show regardless, and
/// the card never opens before `SETTLE_MIN` real seconds.
const SETTLE_LIN: f32 = 0.3;
const SETTLE_ANG: f32 = 0.6;
const SETTLE_TIME: f64 = 0.6;
const SETTLE_MIN: f64 = 2.5;
pub const SETTLE_TIMEOUT: f64 = 9.0;

/// Segments whose greybox gets colliders: from this far behind the crash point to this far ahead.
const ENV_BEHIND: f64 = 30.0;
const ENV_AHEAD: f64 = 110.0;
/// Rock chunks get colliders this far ahead of the crash (a tub slides tens of metres at most).
const ROCK_AHEAD: f64 = 80.0;

/// Rail capsule radius, and the rail / tie colliders' sample step (metres of track).
const RAIL_COLLIDER_RADIUS: f32 = 0.05;
const RAIL_COLLIDER_STEP: f64 = 1.0;
const TIE_COLLIDER_STEP: f64 = 0.6;

/// Free wheels and debris get damping (Avian has no rolling resistance), so the scene settles.
const WHEEL_LINEAR_DAMPING: f32 = 0.5;
const WHEEL_ANGULAR_DAMPING: f32 = 1.0;
const DEBRIS_DAMPING: f32 = 0.8;

/// Debris thrown out of the tub at the crash: ore rocks only. The R4 placeholder also threw
/// five loose planks, which read as parts of a cart that is visibly still whole (user, R5
/// play-test: "4 extra pieces of wood"); the one-piece break-up is parked until R8.
const PLANKS: usize = 0;
const ROCKS: usize = 7;
#[allow(clippy::absurd_extreme_comparisons)]
const fn is_plank(n: usize) -> bool {
    n < PLANKS
}
const PLANK_SIZE: Vec3 = Vec3::new(0.07, 0.04, 0.55);
const ROCK_SIZE: f32 = 0.22;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CrashPhase {
    #[default]
    None,
    /// The ragdoll is live; the camera orbits it.
    Ragdoll,
    /// The ragdoll has come to rest (or timed out); the score card is up.
    Settled,
}

/// The current crash, if any. The camera, slow-mo and menus read it; a restart clears it.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct Crash {
    pub phase: CrashPhase,
    /// Real seconds since the crash: the slow-mo curve and the crash camera run on the real clock.
    pub real_time: f64,
    /// Virtual (slowed) seconds since the crash.
    pub sim_time: f64,
    settled_for: f64,
    /// Render-space position of the tub, for the camera.
    pub focus: Vec3,
    pub cause: Option<DerailCause>,
    /// Crashes so far this session; salts the debris scatter.
    pub count: u64,
}

impl Crash {
    pub fn active(&self) -> bool {
        self.phase != CrashPhase::None
    }
}

/// Everything spawned for a crash (bodies and the static colliders).
#[derive(Component)]
pub struct Ragdoll;

/// The bodies whose rest decides "settled" (the tub; wheels and debris may still trickle).
#[derive(Component)]
pub struct RagdollBody;

/// The tub: what the crash camera looks at.
#[derive(Component)]
pub struct RagdollTub;

#[derive(Resource)]
pub struct RagdollAssets {
    tub: Handle<Mesh>,
    /// Left (flange toward +X) and right wheel meshes.
    wheels: [Handle<Mesh>; 2],
    lamp: Handle<Mesh>,
    plank: Handle<Mesh>,
    rock: Handle<Mesh>,
    tub_mat: Handle<StandardMaterial>,
    wheel_mat: Handle<StandardMaterial>,
    lamp_mat: Handle<StandardMaterial>,
    debris_mat: Handle<StandardMaterial>,
    /// The Christmas lights (December only): they stay on the tumbling tub, still lit.
    lights: Option<super::christmas::CartLights>,
}

fn setup_assets(
    mut commands: Commands,
    style: Res<CartStyle>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    lights: Option<Res<super::christmas::CartLights>>,
) {
    commands.insert_resource(RagdollAssets {
        tub: meshes.add(build_tub(&style)),
        wheels: [
            meshes.add(build_wheel(&style, 1.0)),
            meshes.add(build_wheel(&style, -1.0)),
        ],
        lamp: meshes.add(build_lantern()),
        plank: meshes.add(build_box(PLANK_SIZE, Color::srgb(0.5, 0.28, 0.16))),
        rock: meshes.add(build_box(
            Vec3::splat(ROCK_SIZE),
            Color::srgb(0.38, 0.38, 0.4),
        )),
        tub_mat: materials.add(flat_material(0.1, 0.8)),
        wheel_mat: materials.add(flat_material(0.6, 0.5)),
        lamp_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.85, 0.5),
            emissive: LinearRgba::rgb(4.0, 2.5, 1.0),
            ..default()
        }),
        debris_mat: materials.add(flat_material(0.0, 0.9)),
        lights: lights.map(|l| l.clone()),
    });
}

fn build_box(size: Vec3, color: Color) -> Mesh {
    let mut m = FlatMesh::new();
    let h = size * 0.5;
    let b = [
        Vec3::new(-h.x, -h.y, h.z),
        Vec3::new(h.x, -h.y, h.z),
        Vec3::new(h.x, -h.y, -h.z),
        Vec3::new(-h.x, -h.y, -h.z),
    ];
    let t = b.map(|p| p + Vec3::Y * size.y);
    m.hexahedron(b, t, color, false, false);
    m.build()
}

/// The ragdoll's tub and wheel meshes follow the live cart style.
fn refresh_assets(
    style: Res<CartStyle>,
    mut assets: ResMut<RagdollAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if style.is_changed() {
        assets.tub = meshes.add(build_tub(&style));
        assets.wheels = [
            meshes.add(build_wheel(&style, 1.0)),
            meshes.add(build_wheel(&style, -1.0)),
        ];
    }
}

/// The slow-mo curve: `SLOWMO_SPEED` for `SLOWMO_HOLD` real seconds, then a smooth ease back
/// to the ride's own `pace` (1×) over `SLOWMO_EASE`.
pub fn slowmo_speed(real_since_crash: f64, pace: f32) -> f32 {
    let slow = SLOWMO_SPEED.min(pace);
    if real_since_crash <= SLOWMO_HOLD {
        return slow;
    }
    let t = ((real_since_crash - SLOWMO_HOLD) / SLOWMO_EASE).clamp(0.0, 1.0);
    let smooth = t * t * (3.0 - 2.0 * t);
    slow + (pace - slow) * smooth as f32
}

/// Player-facing wording for the score card.
pub fn cause_phrase(cause: Option<DerailCause>) -> &'static str {
    cause.map_or("derailed", DerailCause::phrase)
}

/// The step the sim reports a derail, hand the cart over to Avian from its exact pose.
#[allow(clippy::too_many_arguments)]
fn spawn_ragdoll_on_derail(
    sim: Res<CartSim>,
    track: Res<TrackState>,
    terrain: Res<TerrainState>,
    terrain_settings: Res<TerrainSettings>,
    place: Option<Res<super::place::Place>>,
    offset: Res<WorldOffset>,
    assets: Res<RagdollAssets>,
    style: Res<CartStyle>,
    mut crash: ResMut<Crash>,
    mut virt: ResMut<Time<Virtual>>,
    cart: Single<Entity, With<CartBody>>,
    mut costs: ResMut<super::devtools::FrameCosts>,
    mut commands: Commands,
) {
    if crash.active() || sim.derailed_at.is_none() {
        return;
    }
    let _cost = super::devtools::CostTimer::new(&mut costs.collider_ms);
    let Some(frame) = track.track.eval(sim.cur.s) else {
        return;
    };
    let pose = BodyPose::of_state(&sim.cur, &sim.params, &frame);
    let count = crash.count + 1;
    *crash = Crash {
        phase: CrashPhase::Ragdoll,
        focus: offset.render(pose.pos),
        cause: sim.cur.derail_cause,
        count,
        ..default()
    };
    virt.set_relative_speed(SLOWMO_SPEED);
    commands.entity(*cart).insert(Visibility::Hidden);
    commands.insert_resource(Gravity(Vec3::NEG_Y * sim.params.gravity as f32));
    spawn_bodies(
        &mut commands,
        &pose,
        &offset,
        &style,
        Some(&assets),
        count,
        true,
    );
    let rock = match &place {
        // (A place brings its rock to the wreck itself, `place::rock_for_wreck`.)
        Some(_) => Some(RockColliders {
            chunks: Vec::new(),
            missing: 0,
            follows: true,
        }),
        None => (terrain_settings.enabled).then(|| rock_around(&terrain, &track.track, sim.cur.s)),
    };
    // The floor-sitting rocks and props stand where the drawn ones do (the field's ground).
    let field = terrain
        .field
        .as_deref()
        .filter(|_| terrain_settings.enabled);
    let space = *track.planner.space();
    let floor = terrain_settings.density.floor;
    let opens = minecart_gen::halls::Opens::new(&space, field.map(|f| &f.carve.halls));
    let ground =
        |seg: &Segment, s: f64, x: f64| super::ballast::ground_at(seg, s, x, field, &opens, floor);
    let colliders = spawn_environment(
        &mut commands,
        &track.track,
        sim.cur.s,
        &offset,
        rock.as_ref(),
        &ground,
    );
    info!(
        "ragdoll: {} at s = {:.1} m, |v| = {:.1} m/s, |ω| = {:.1} rad/s, {colliders} static collider(s){}",
        cause_phrase(crash.cause),
        sim.cur.s,
        pose.vel.length(),
        pose.omega.length(),
        match &rock {
            Some(r) if r.missing == 0 => format!(", rock from {} chunk(s)", r.chunks.len()),
            Some(r) => format!(
                ", rock from {} chunk(s) with {} missing: the tube stands in",
                r.chunks.len(),
                r.missing
            ),
            None => String::new(),
        }
    );
}

/// The meshed rock around a crash point: chunk origins, the grid rotation and their triangle
/// positions, plus how many needed chunks are not up (the tube colliders stand in then).
pub struct RockColliders {
    pub chunks: Vec<super::terrain::RockChunk>,
    pub missing: usize,
    /// None of them here, but there will be rock wherever the wreck goes.
    pub follows: bool,
}

/// The rock the ragdoll can reach: every chunk the track from `ENV_BEHIND` behind the crash
/// to `ROCK_AHEAD` ahead of it touches.
pub fn rock_around(terrain: &TerrainState, track: &Track, s_crash: f64) -> RockColliders {
    let mut points = Vec::new();
    let mut s = s_crash - ENV_BEHIND;
    while s <= s_crash + ROCK_AHEAD {
        if let Some(f) = track.eval(s) {
            points.push(f.pos);
        }
        s += 4.0;
    }
    let (chunks, missing) = terrain.rock_near(points);
    RockColliders {
        chunks,
        missing,
        follows: false,
    }
}

/// Rock for the ragdoll to hit.
pub fn rock_collider(
    commands: &mut Commands,
    offset: &WorldOffset,
    (origin, rot, positions): &super::terrain::RockChunk,
) {
    let vertices: Vec<Vec3> = positions.iter().map(|p| Vec3::from(*p)).collect();
    let indices: Vec<[u32; 3]> = (0..vertices.len() as u32 / 3)
        .map(|t| [3 * t, 3 * t + 1, 3 * t + 2])
        .collect();
    commands.spawn((
        Name::new("Crash collider: rock chunk"),
        Ragdoll,
        RigidBody::Static,
        Collider::trimesh(vertices, indices),
        CollisionMargin(0.02),
        Friction::new(0.7),
        Restitution::new(0.1),
        Transform::from_translation(offset.render(*origin)).with_rotation(rot.as_quat()),
    ));
}

/// Spawn the dynamic bodies: tub (with the headlight housing), four wheels kicked outward, and
/// debris. `assets` is `None` in headless tests, which spawn colliders only.
#[allow(clippy::too_many_arguments)]
pub fn spawn_bodies(
    commands: &mut Commands,
    pose: &BodyPose,
    offset: &WorldOffset,
    style: &CartStyle,
    assets: Option<&RagdollAssets>,
    salt: u64,
    is_player: bool,
) {
    let (tub_half_w, tub_bottom, tub_top, tub_half_l) = style.tub_box();
    let wheel_radius = style.wheel_radius;
    let rot = pose.rot.as_quat();
    let origin = offset.render(pose.pos);
    let vel = pose.vel.as_vec3();
    let omega = pose.omega.as_vec3();
    let world_of = |local: Vec3| origin + rot * local;
    let vel_of = |local: Vec3| vel + omega.cross(rot * local);
    let rnd = |i: u64, k: u64| jitter(salt, i, k);

    // Tub: the body origin sits at the box centre so Avian's mass properties are right; the mesh
    // is a child shifted back down to the rail plane.
    let centre = Vec3::new(0.0, (tub_bottom + tub_top) * 0.5, 0.0);
    let mut tub = commands.spawn((
        Name::new("Ragdoll tub"),
        Ragdoll,
        RagdollBody,
        RigidBody::Dynamic,
        Collider::cuboid(2.0 * tub_half_w, tub_top - tub_bottom, 2.0 * tub_half_l),
        ColliderDensity(1.0),
        Friction::new(0.6),
        Restitution::new(0.15),
        LinearVelocity(vel_of(centre)),
        AngularVelocity(omega),
        TransformInterpolation,
        Transform::from_translation(world_of(centre)).with_rotation(rot),
        Visibility::default(),
    ));
    // The camera and the settle watch follow the player's tub only (the runaway cart's
    // bodies are plain ragdoll bodies).
    if is_player {
        tub.insert(RagdollTub);
    }
    if let Some(a) = assets {
        tub.with_children(|p| {
            p.spawn((
                Mesh3d(a.tub.clone()),
                MeshMaterial3d(a.tub_mat.clone()),
                Transform::from_translation(-centre),
            ));
            p.spawn((
                Mesh3d(a.lamp.clone()),
                MeshMaterial3d(a.lamp_mat.clone()),
                Transform::from_translation(style.headlight_pos() - centre),
            ));
            if let Some(lights) = &a.lights {
                lights.spawn_on(p, -centre);
            }
        });
    }

    // Wheels: a cylinder collider's axis is Y; the wheel's axle is the cart's X. The body is as
    // wide as the drawn wheel, flange and all, so its middle lies inside the rail's.
    let (inside, half_width) = style.wheel_span();
    for (i, w) in style.wheel_offsets().into_iter().enumerate() {
        let i = i as u64;
        let on_rail = Vec3::X * (w.x.signum() * inside);
        let w = w - on_rail;
        let outward = w.x.signum() * (1.2 + 1.2 * rnd(i, 1).abs());
        let kick = rot * Vec3::new(outward, 0.6 + 0.8 * rnd(i, 2).abs(), 0.6 * rnd(i, 3));
        let spin = omega + rot * Vec3::new(-vel.length() / wheel_radius, 0.0, 0.0);
        // Damping stands in for rolling resistance: a free wheel on the flat floor would
        // otherwise roll for a very long time.
        let mut wheel = commands.spawn((
            Name::new(format!("Ragdoll wheel {i}")),
            Ragdoll,
            RigidBody::Dynamic,
            Collider::cylinder(wheel_radius, 2.0 * half_width),
            ColliderDensity(4.0),
            Friction::new(0.5),
            Restitution::new(0.2),
            LinearDamping(WHEEL_LINEAR_DAMPING),
            AngularDamping(WHEEL_ANGULAR_DAMPING),
            LinearVelocity(vel_of(w) + kick),
            AngularVelocity(spin),
            TransformInterpolation,
            Transform::from_translation(world_of(w))
                .with_rotation(rot * Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2)),
            Visibility::default(),
        ));
        if let Some(a) = assets {
            wheel.with_child((
                Mesh3d(a.wheels[(w.x > 0.0) as usize].clone()),
                MeshMaterial3d(a.wheel_mat.clone()),
                {
                    let upright = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
                    Transform::from_translation(upright * on_rail).with_rotation(upright)
                },
            ));
        }
    }

    // Debris: planks and rocks thrown out of the tub.
    for n in 0..(PLANKS + ROCKS) {
        let i = 10 + n as u64;
        let plank = is_plank(n);
        let local = Vec3::new(
            0.3 * rnd(i, 1),
            tub_bottom + 0.3 + 0.3 * rnd(i, 2).abs(),
            0.5 * rnd(i, 3),
        );
        let throw = rot
            * Vec3::new(
                2.5 * rnd(i, 4),
                1.5 + 2.0 * rnd(i, 5).abs(),
                2.0 * rnd(i, 6),
            );
        let tumble = Vec3::new(rnd(i, 7), rnd(i, 8), rnd(i, 9)) * 7.0;
        let collider = if plank {
            Collider::cuboid(PLANK_SIZE.x, PLANK_SIZE.y, PLANK_SIZE.z)
        } else {
            Collider::cuboid(ROCK_SIZE, ROCK_SIZE, ROCK_SIZE)
        };
        let mut piece = commands.spawn((
            Name::new(if plank { "Debris plank" } else { "Debris rock" }),
            Ragdoll,
            RigidBody::Dynamic,
            collider,
            ColliderDensity(if plank { 0.6 } else { 2.5 }),
            Friction::new(0.7),
            Restitution::new(0.1),
            LinearDamping(DEBRIS_DAMPING),
            AngularDamping(DEBRIS_DAMPING),
            LinearVelocity(vel_of(local) + throw),
            AngularVelocity(omega + tumble),
            TransformInterpolation,
            Transform::from_translation(world_of(local))
                .with_rotation(rot * Quat::from_rotation_y(rnd(i, 10) * 1.5)),
            Visibility::default(),
        ));
        if let Some(a) = assets {
            piece.with_child((
                Mesh3d(if plank {
                    a.plank.clone()
                } else {
                    a.rock.clone()
                }),
                MeshMaterial3d(a.debris_mat.clone()),
            ));
        }
    }
}

/// Static colliders around the crash: the rock chunks as triangle meshes (R9) where they are
/// up, else the greybox tube wall and floor; the rails as capsules and the ties as boxes (one
/// compound per segment). Returns the number of collider entities spawned.
pub fn spawn_environment(
    commands: &mut Commands,
    track: &Track,
    s_crash: f64,
    offset: &WorldOffset,
    rock: Option<&RockColliders>,
    ground: &dyn Fn(&Segment, f64, f64) -> f64,
) -> usize {
    let mut n = 0;
    let use_rock = rock.is_some_and(|r| !r.chunks.is_empty());
    let use_tube =
        !rock.is_some_and(|r| r.follows) && (!use_rock || rock.is_some_and(|r| r.missing > 0));
    if let Some(rock) = rock.filter(|_| use_rock) {
        for chunk in rock.chunks.iter().filter(|c| !c.2.is_empty()) {
            rock_collider(commands, offset, chunk);
            n += 1;
        }
    }
    for seg in track.drawn_segments() {
        if seg.s_end() < s_crash - ENV_BEHIND || seg.s_start() > s_crash + ENV_AHEAD {
            continue;
        }
        if use_tube {
            let (vertices, indices) = tube_trimesh(seg, offset);
            commands.spawn((
                Name::new(format!("Crash collider: tube {}", seg.info.index)),
                Ragdoll,
                RigidBody::Static,
                Collider::trimesh(vertices, indices),
                CollisionMargin(0.02),
                Friction::new(0.7),
                Restitution::new(0.1),
                Transform::IDENTITY,
            ));
            n += 1;
        }
        let shapes = rail_and_tie_shapes(seg, offset);
        if !shapes.is_empty() {
            commands.spawn((
                Name::new(format!("Crash collider: rails {}", seg.info.index)),
                Ragdoll,
                RigidBody::Static,
                Collider::compound(shapes),
                Friction::new(0.4),
                Restitution::new(0.2),
                Transform::IDENTITY,
            ));
            n += 1;
        }
        // Round `obstacles`: the boulders and the rocks fallen on one rail, face for face.
        let fallen =
            super::hazard_dress::rock_faces(seg, f64::NEG_INFINITY, f64::INFINITY, &|s, x| {
                ground(seg, s, x)
            });
        if !fallen.is_empty() {
            let vertices: Vec<Vec3> = fallen
                .iter()
                .flat_map(|face| face.p.map(|q| offset.render(q)))
                .collect();
            let indices: Vec<[u32; 3]> = (0..fallen.len() as u32)
                .map(|t| [3 * t, 3 * t + 1, 3 * t + 2])
                .collect();
            commands.spawn((
                Name::new(format!("Crash collider: fallen rock {}", seg.info.index)),
                Ragdoll,
                RigidBody::Static,
                Collider::trimesh(vertices, indices),
                CollisionMargin(0.02),
                Friction::new(0.8),
                Restitution::new(0.05),
                Transform::IDENTITY,
            ));
            n += 1;
        }
        // Hazard dressing: the side obstacles and the buffer stop, plus the wall that closes a
        // dead end where the tube stands in for the rock.
        let rocks = rock_shapes(seg, offset, use_tube, &|s, x| ground(seg, s, x));
        if !rocks.is_empty() {
            commands.spawn((
                Name::new(format!("Crash collider: rocks {}", seg.info.index)),
                Ragdoll,
                RigidBody::Static,
                Collider::compound(rocks),
                Friction::new(0.8),
                Restitution::new(0.05),
                Transform::IDENTITY,
            ));
            n += 1;
        }
    }
    // In a place the track is only ridden and the place draws it, the buffer stops too.
    if rock.is_some_and(|r| r.follows) {
        let near = |seg: &&Segment| {
            seg.s_end() >= s_crash - ENV_BEHIND && seg.s_start() <= s_crash + ENV_AHEAD
        };
        let stops: Vec<_> = (track.live_segments().filter(near))
            .flat_map(|seg| stop_shapes(seg, offset))
            .collect();
        if !stops.is_empty() {
            commands.spawn((
                Name::new("Crash collider: buffer stop"),
                Ragdoll,
                RigidBody::Static,
                Collider::compound(stops),
                Friction::new(0.8),
                Restitution::new(0.05),
                Transform::IDENTITY,
            ));
            n += 1;
        }
    }
    n
}

/// The buffer stops of a segment that a place draws, as oriented boxes.
fn stop_shapes(seg: &Segment, offset: &WorldOffset) -> Vec<(Vec3, Quat, Collider)> {
    let ground = |_: f64, _: f64| minecart_gen::timber::TIE_UNDERSIDE;
    let all = (
        seg.s_start(),
        seg.s_end() + minecart_gen::track::CART_LENGTH,
    );
    let props = super::hazard_dress::buffer_stop_props(seg, all.0, all.1, &ground);
    props.iter().map(|p| shape_of(p, offset)).collect()
}

/// The props of a whole segment and, at a dead end with the tube standing in, the closing wall
/// (the rock closes it otherwise), as oriented boxes.
fn rock_shapes(
    seg: &Segment,
    offset: &WorldOffset,
    wall: bool,
    ground: &dyn Fn(f64, f64) -> f64,
) -> Vec<(Vec3, Quat, Collider)> {
    let mut shapes = Vec::new();
    for prop in super::hazard_dress::chunk_props(seg, seg.s_start(), seg.s_end(), ground) {
        shapes.push(shape_of(&prop, offset));
    }
    if wall && seg.ends_dead() && seg.hazards.iter().any(|h| h.kind == HazardKind::DeadEnd) {
        let f = seg.eval(seg.s_end());
        let (_, up) = super::track::level_basis(f.tangent);
        let wall_s = super::hazard_dress::wall_s(seg);
        let centre = f.pos + f.tangent * (wall_s + 0.25) + up * TUBE_AXIS_HEIGHT;
        shapes.push((
            offset.render(centre),
            f.rotation().as_quat(),
            Collider::cuboid(2.0 * TUBE_RADIUS as f32, 2.0 * TUBE_RADIUS as f32, 0.5),
        ));
    }
    shapes
}

/// A prop as something solid.
fn shape_of(prop: &super::hazard_dress::Prop, offset: &WorldOffset) -> (Vec3, Quat, Collider) {
    let rot = glam::DQuat::from_mat3(&glam::DMat3::from_cols(
        prop.hx.normalize(),
        prop.hy.normalize(),
        prop.hz.normalize(),
    ))
    .normalize();
    let size = [prop.hx, prop.hy, prop.hz].map(|h| 2.0 * h.length() as f32);
    (
        offset.render(prop.centre),
        rot.as_quat(),
        Collider::cuboid(size[0], size[1], size[2]),
    )
}

/// The greybox tube of one segment as shared-vertex triangles (the same rings `track.rs` draws).
pub fn tube_trimesh(seg: &Segment, offset: &WorldOffset) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let idx = ring_indices(seg.samples.len(), TUBE_RING_STEP);
    let mut vertices = Vec::new();
    let mut n_ring = 0;
    for &i in &idx {
        let smp = &seg.samples[i];
        let f = &smp.frame;
        let ring = tube_ring_pit(f.pos, f.tangent, pit_depth(seg, smp.s));
        n_ring = ring.len();
        vertices.extend(ring.into_iter().map(|p| offset.render(p)));
    }
    let n = n_ring as u32;
    let mut indices = Vec::new();
    for r in 0..(idx.len() as u32).saturating_sub(1) {
        let a = r * n;
        let b = (r + 1) * n;
        for k in 0..n {
            let k2 = (k + 1) % n;
            indices.push([a + k, a + k2, b + k2]);
            indices.push([a + k, b + k2, b + k]);
        }
    }
    (vertices, indices)
}

/// Rail capsules (every metre, per rail) and tie boxes for one segment, in world space.
fn rail_and_tie_shapes(seg: &Segment, offset: &WorldOffset) -> Vec<(Vec3, Quat, Collider)> {
    let mut shapes = Vec::new();
    let s0 = seg.s_start();
    let s1 = seg.s_end();
    let rail_y = -(RAIL_COLLIDER_RADIUS as f64);
    let mut s = s0;
    while s < s1 - 1e-6 {
        let s_next = (s + RAIL_COLLIDER_STEP).min(s1);
        let fa = seg.eval(s);
        let fb = seg.eval(s_next);
        // No capsule where the rail is missing (R6 gaps).
        let rails = seg.rails_at((s + s_next) * 0.5);
        for side in [-1.0, 1.0] {
            if (side < 0.0 && !rails.left) || (side > 0.0 && !rails.right) {
                continue;
            }
            let a = offset.render(fa.pos + fa.right * (side * GAUGE_HALF) + fa.up * rail_y);
            let b = offset.render(fb.pos + fb.right * (side * GAUGE_HALF) + fb.up * rail_y);
            if a.distance_squared(b) > 1e-6 {
                shapes.push((
                    Vec3::ZERO,
                    Quat::IDENTITY,
                    Collider::capsule_endpoints(RAIL_COLLIDER_RADIUS, a, b),
                ));
            }
        }
        s = s_next;
    }
    let mut k = (s0 / TIE_COLLIDER_STEP).ceil() as i64;
    while (k as f64) * TIE_COLLIDER_STEP < s1 {
        let s_tie = k as f64 * TIE_COLLIDER_STEP;
        if tie_state(seg, s_tie, k as u64) == TieState::Missing {
            k += 1;
            continue;
        }
        let f = seg.eval(s_tie);
        let centre = f.pos + f.up * (-RAIL_HEIGHT - TIE_THICKNESS * 0.5);
        shapes.push((
            offset.render(centre),
            f.rotation().as_quat(),
            Collider::cuboid(
                (2.0 * TIE_HALF_WIDTH) as f32,
                TIE_THICKNESS as f32,
                (2.0 * TIE_HALF_LEN) as f32,
            ),
        ));
        k += 1;
    }
    shapes
}

/// Avian only has work while a crash is live; keep `Time<Physics>` paused otherwise so the
/// physics schedule costs nothing per fixed step (L1 found ≈ 4 ms per step with it running).
fn gate_physics(crash: Res<Crash>, mut physics: ResMut<Time<Physics>>) {
    let want_running = crash.active();
    if want_running == physics.is_paused() {
        if want_running {
            physics.unpause();
        } else {
            physics.pause();
        }
    }
}

/// Track the crash clocks and the tub, and decide when the ragdoll has settled.
fn watch_ragdoll(
    real: Res<Time<Real>>,
    virt: Res<Time<Virtual>>,
    paused: Res<Paused>,
    mut crash: ResMut<Crash>,
    mut menu: ResMut<ActiveMenu>,
    bodies: Query<(&LinearVelocity, &AngularVelocity), With<RagdollBody>>,
    tub: Query<&Transform, With<RagdollTub>>,
) {
    if !crash.active() || paused.0 {
        return;
    }
    crash.real_time += real.delta_secs_f64();
    crash.sim_time += virt.delta_secs_f64();
    if let Ok(t) = tub.single() {
        crash.focus = t.translation;
    }
    if crash.phase != CrashPhase::Ragdoll {
        return;
    }
    let moving = bodies
        .iter()
        .any(|(l, a)| l.length() > SETTLE_LIN || a.length() > SETTLE_ANG);
    if moving {
        crash.settled_for = 0.0;
    } else {
        crash.settled_for += virt.delta_secs_f64();
    }
    let settled = crash.settled_for >= SETTLE_TIME && crash.real_time >= SETTLE_MIN;
    if settled || crash.real_time >= SETTLE_TIMEOUT {
        crash.phase = CrashPhase::Settled;
        if *menu == ActiveMenu::None {
            *menu = ActiveMenu::ScoreCard;
        }
        info!(
            "ragdoll {} after {:.1} s real ({:.1} s sim)",
            if settled { "settled" } else { "timed out" },
            crash.real_time,
            crash.sim_time
        );
    }
}

/// Drive `Time<Virtual>` along the slow-mo curve while a crash is live.
fn slow_mo(
    crash: Res<Crash>,
    paused: Res<Paused>,
    pace: Res<Pace>,
    mut virt: ResMut<Time<Virtual>>,
) {
    if !crash.active() || paused.0 {
        return;
    }
    let speed = slowmo_speed(crash.real_time, pace.0);
    if (virt.relative_speed() - speed).abs() > 1e-4 {
        virt.set_relative_speed(speed);
    }
}

#[cfg(test)]
mod tests {
    use super::super::track::level_basis;
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use minecart_gen::track::{PlanParams, Planner};
    use minecart_sim::{CartState, Mode, Pivot, SimParams};
    use std::time::Duration;

    #[test]
    fn slowmo_holds_then_eases_back_to_full_speed() {
        assert_eq!(slowmo_speed(0.0, 1.0), SLOWMO_SPEED);
        assert_eq!(slowmo_speed(SLOWMO_HOLD, 1.0), SLOWMO_SPEED);
        let mid = slowmo_speed(SLOWMO_HOLD + SLOWMO_EASE * 0.5, 1.0);
        assert!(mid > SLOWMO_SPEED && mid < 1.0, "{mid}");
        assert!((slowmo_speed(SLOWMO_HOLD + SLOWMO_EASE, 1.0) - 1.0).abs() < 1e-6);
        assert_eq!(slowmo_speed(100.0, 1.0), 1.0);
        // A slow ride goes back to its own pace.
        assert_eq!(slowmo_speed(0.0, 0.6), SLOWMO_SPEED);
        assert_eq!(slowmo_speed(100.0, 0.6), 0.6);
        assert_eq!(slowmo_speed(0.0, 0.1), 0.1);
        let mut last = 0.0;
        for i in 0..=40 {
            let v = slowmo_speed(i as f64 * 0.1, 1.0);
            assert!(v >= last - 1e-6, "slow-mo speed is monotone");
            last = v;
        }
    }

    #[test]
    fn tube_trimesh_indices_are_in_range() {
        let mut track = Track::new();
        Planner::new(1, PlanParams::default()).plan_to(&mut track, 150.0);
        let offset = WorldOffset::default();
        for seg in track.segments() {
            let (v, idx) = tube_trimesh(seg, &offset);
            assert!(!idx.is_empty());
            for tri in &idx {
                for &i in tri {
                    assert!((i as usize) < v.len());
                }
                assert!(tri[0] != tri[1] && tri[1] != tri[2] && tri[0] != tri[2]);
            }
            let rings = ring_indices(seg.samples.len(), TUBE_RING_STEP).len();
            assert_eq!(idx.len(), 2 * (rings - 1) * (v.len() / rings));
        }
    }

    /// Drop a derailed cart at `s` on the track (with the rock colliders if given, else the
    /// greybox tube) and run eight seconds of physics; the tub's final transform and velocity.
    fn settle(track: &Track, s: f64, rock: Option<&RockColliders>) -> (Transform, LinearVelocity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, PhysicsPlugins::default()))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
                1.0 / 60.0,
            )))
            .insert_resource(Time::<Fixed>::from_hz(120.0));
        // `run()` would do these; Avian registers its diagnostics resources in `finish`.
        app.finish();
        app.cleanup();

        let frame = track.eval(s).unwrap();
        let mut state = CartState::at_rest(s);
        state.v = 15.0;
        state.phi = 0.8;
        state.phi_dot = 3.0;
        state.pivot = Pivot::Right;
        state.mode = Mode::Derailed;
        let pose = BodyPose::of_state(&state, &SimParams::default(), &frame);
        let offset = WorldOffset::default();
        {
            let world = app.world_mut();
            let mut commands = world.commands();
            spawn_bodies(
                &mut commands,
                &pose,
                &offset,
                &CartStyle::default(),
                None,
                1,
                true,
            );
            let n = spawn_environment(&mut commands, track, s, &offset, rock, &|_, _, _| -0.6);
            assert!(n >= 2, "walls and rails of at least one segment");
        }
        app.world_mut().flush();
        for _ in 0..(60 * 8) {
            app.update();
        }

        let world = app.world_mut();
        let mut q = world.query_filtered::<(&Transform, &LinearVelocity), With<RagdollTub>>();
        let (t, v) = q.single(world).expect("the tub exists");
        (*t, *v)
    }

    /// In a place the track is only ridden: its buffer stop is solid all the same, right before
    /// the cart that meets it.
    #[test]
    fn a_wreck_strikes_the_buffer_stop_of_a_place() {
        let mut track = Track::new();
        Planner::new(1, PlanParams::default()).plan_to(&mut track, 100.0);
        let mut seg = track.live_segments().next().unwrap().clone();
        seg.hazards.clear();
        let meets = 0.5 * (seg.s_start() + seg.s_end());
        seg.show = minecart_gen::track::Show::Ridden;
        let offset = WorldOffset::default();
        assert!(stop_shapes(&seg, &offset).is_empty());
        seg.hazards = vec![minecart_gen::track::Hazard {
            kind: HazardKind::Block {
                kind: minecart_gen::track::BlockKind::BufferStop,
            },
            s0: meets,
            s1: meets,
            tell_s: meets,
            see_from_s: 0.0,
            t_react: 1.0,
            v_hi: 20.0,
            look: 0,
        }];
        let front = seg.eval(meets + 0.5 * minecart_gen::track::CART_LENGTH);
        let hit = offset.render(front.pos + front.up * 0.6 + front.tangent * 0.1);
        let shapes = stop_shapes(&seg, &offset);
        let inside = |(at, rot, c): &(Vec3, Quat, Collider)| c.contains_point(*at, *rot, hit);
        assert!(
            shapes.iter().any(inside),
            "{} boxes, none there",
            shapes.len()
        );
    }

    /// Where the tub ended relative to the nearest track sample: `(height, sideways)`.
    fn tub_in_tunnel(track: &Track, t: &Transform) -> (f64, f64) {
        let mut best = (f64::MAX, None);
        for seg in track.segments() {
            for sample in &seg.samples {
                let d = sample.frame.pos.distance(t.translation.as_dvec3());
                if d < best.0 {
                    best = (d, Some(sample.frame));
                }
            }
        }
        let f = best.1.unwrap();
        let (right, up) = level_basis(f.tangent);
        let rel = t.translation.as_dvec3() - f.pos;
        (rel.dot(up), rel.dot(right))
    }

    /// A headless Avian run: a tipping cart at speed on seed 1's first straight must come to rest
    /// inside the greybox tube (not fall through the floor or the wall) within a few seconds.
    #[test]
    fn ragdoll_comes_to_rest_inside_the_tube() {
        let mut track = Track::new();
        Planner::new(1, PlanParams::default()).plan_to(&mut track, 300.0);
        let (t, v) = settle(&track, 60.0, None);
        assert!(v.length() < 0.5, "tub still moving at {:?}", v.0);
        let (h, x) = tub_in_tunnel(&track, &t);
        assert!(
            h > super::super::track::TUBE_FLOOR - 0.3,
            "fell through the floor: h = {h}"
        );
        assert!(
            h < super::super::track::TUBE_RADIUS * 2.0,
            "left the tube upward: h = {h}"
        );
        assert!(
            x.abs() < super::super::track::TUBE_RADIUS + 0.3,
            "left the tube sideways: x = {x}"
        );
    }

    /// R9: with the rock chunks around the crash as colliders (and no tube), the ragdoll still
    /// comes to rest on the tunnel floor, inside the carved tunnel.
    #[test]
    fn ragdoll_comes_to_rest_on_the_rock() {
        use minecart_gen::density::{DensityField, DensityParams};
        use minecart_gen::mesh::mesh_chunk_styled;
        let mut track = Track::new();
        Planner::new(1, PlanParams::default()).plan_to(&mut track, 300.0);
        let params = DensityParams::default();
        let field = DensityField::new(&track, 1, params);
        let s = 60.0;
        let points: Vec<_> = (0..40)
            .filter_map(|i| track.eval(s - ENV_BEHIND + i as f64 * 4.0))
            .map(|f| f.pos)
            .collect();
        let mut chunks = Vec::new();
        for c in field.chunks_near(points) {
            let m = mesh_chunk_styled(
                &field.chunk_field(c),
                c,
                params.cell_size,
                params.mesh_style,
            );
            if m.is_empty() {
                continue;
            }
            chunks.push((
                field.to_world(c.origin(params.cell_size)),
                field.grid_rotation(),
                std::sync::Arc::new(m.positions),
            ));
        }
        assert!(
            chunks.len() >= 6,
            "{} rock chunks around the crash",
            chunks.len()
        );
        let rock = RockColliders {
            chunks,
            missing: 0,
            follows: false,
        };
        let (t, v) = settle(&track, s, Some(&rock));
        assert!(v.length() < 0.5, "tub still moving at {:?}", v.0);
        let (h, x) = tub_in_tunnel(&track, &t);
        // The lattice floor sits at `floor` ± half a cell of quantisation.
        assert!(
            h > params.floor - 0.5 * params.cell_size - 0.3,
            "fell through the rock floor: h = {h}"
        );
        assert!(
            h < params.tunnel_radius * 2.0,
            "left the tunnel upward: h = {h}"
        );
        assert!(
            x.abs() < params.tunnel_radius + params.radius_wobble + 0.5,
            "left the tunnel sideways: x = {x}"
        );
        // And the tub's centre is in carved air, not inside a wall.
        let d = field.density(t.translation.as_dvec3());
        assert!(d < 0.0, "tub centre inside rock: density {d}");
    }
}
