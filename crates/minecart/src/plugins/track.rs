//! Track state and rendering: runs the seeded planner at segment-entry events (SPEC §5.3),
//! drops the chain behind the cart, and spawns one entity (rails, ties, greybox tube, lamps)
//! per segment.

use bevy::prelude::*;
use glam::DVec3;
use minecart_gen::track::{PlanParams, Planner, Segment, SegmentId, SegmentInfo, Track};
use std::collections::{HashMap, VecDeque};

use super::cart::CartSim;
use super::input::InputSet;
use super::lighting::{LAMP_COLOR, LAMP_HEIGHT, LAMP_INTENSITY, LAMP_RANGE, LAMP_SPACING};
use super::meshes::{flat_material, jitter, jittered_grey, FlatMesh};
use super::world::WorldOffset;
use crate::RunSeed;

pub struct TrackPlugin;

impl Plugin for TrackPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlanSettings>()
            .add_systems(Startup, (setup_materials, init_track))
            .add_systems(FixedUpdate, maintain_track.in_set(TrackSet).after(InputSet));
    }
}

/// Runs after input and before the cart step in `FixedUpdate`, so the sim always finds track.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TrackSet;

/// `keep_behind` (SPEC §16): track is dropped once this far behind the cart.
pub const KEEP_BEHIND: f64 = 120.0;
/// Segments whose meshes are built per fixed step once the run is going (the planner keeps
/// ≥ 250 m ahead, so there is no hurry; building several in one frame would hitch).
const SPAWN_PER_STEP: usize = 1;

/// Greybox tube (SPEC §16): radius 3.5 m, floor 1.2 m below the rails.
pub const TUBE_RADIUS: f64 = 3.5;
pub const TUBE_FLOOR: f64 = -1.2;
/// Height of the tube axis above the rail plane.
pub const TUBE_AXIS_HEIGHT: f64 = 0.8;
/// Rings along the tube, metres.
pub const TUBE_RING_STEP: usize = 4; // samples per ring = 1 m
const TUBE_ARC_POINTS: usize = 12;

/// Cart gauge half-width `b` (SPEC §16).
pub const GAUGE_HALF: f64 = 0.45;
const RAIL_HALF_WIDTH: f64 = 0.035;
pub const RAIL_HEIGHT: f64 = 0.12;
const RAIL_STEP: usize = 2; // samples per extrusion ring = 0.5 m
/// Tie spacing (SPEC §16).
pub const TIE_SPACING: f64 = 0.6;
pub const TIE_HALF_WIDTH: f64 = 0.65;
pub const TIE_HALF_LEN: f64 = 0.1;
pub const TIE_THICKNESS: f64 = 0.08;

/// Planner constants, editable on the F2 panel; a change applies at the next restart (changing
/// them mid-run would change the mine under the cart).
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct PlanSettings(pub PlanParams);

#[derive(Resource)]
pub struct TrackState {
    pub track: Track,
    pub planner: Planner,
    spawned: HashMap<SegmentId, Entity>,
    /// Planned segments whose meshes are not built yet.
    pending: VecDeque<SegmentId>,
}

impl TrackState {
    pub fn new(seed: u64, params: PlanParams) -> Self {
        Self {
            track: Track::new(),
            planner: Planner::new(seed, params),
            spawned: HashMap::new(),
            pending: VecDeque::new(),
        }
    }

    /// Despawn every segment and start the same seed over (restart after DERAILED).
    pub fn reset(&mut self, commands: &mut Commands, seed: u64, params: PlanParams) {
        for (_, e) in self.spawned.drain() {
            commands.entity(e).despawn();
        }
        self.pending.clear();
        self.track = Track::new();
        self.planner = Planner::new(seed, params);
    }

    /// Planner metadata for the segment under `s`.
    pub fn info_at(&self, s: f64) -> Option<&SegmentInfo> {
        self.track.segment_at(s).map(|seg| &seg.info)
    }
}

fn init_track(mut commands: Commands, seed: Res<RunSeed>, settings: Res<PlanSettings>) {
    commands.insert_resource(TrackState::new(seed.0, settings.0));
}

#[derive(Resource)]
struct TrackMaterials {
    tube: Handle<StandardMaterial>,
    rail: Handle<StandardMaterial>,
    tie: Handle<StandardMaterial>,
    lamp: Handle<StandardMaterial>,
}

/// Marker on each segment's root entity. R5 (fork culling) and R9 (floating origin) look
/// segments up by id.
#[derive(Component)]
#[allow(dead_code)]
pub struct TrackSegment(pub SegmentId);

fn setup_materials(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.insert_resource(TrackMaterials {
        tube: materials.add(flat_material(0.0, 1.0)),
        rail: materials.add(flat_material(0.75, 0.45)),
        tie: materials.add(flat_material(0.0, 0.95)),
        lamp: materials.add(StandardMaterial {
            base_color: LAMP_COLOR,
            emissive: LinearRgba::rgb(9.0, 6.5, 3.5),
            ..default()
        }),
    });
}

/// Run the planner's segment-entry rule, drop behind the cart, and keep the spawned meshes in
/// sync (at most one new segment mesh per step once the run is going).
fn maintain_track(
    mut state: ResMut<TrackState>,
    cart: Res<CartSim>,
    offset: Res<WorldOffset>,
    mats: Res<TrackMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    let s_cart = cart.cur.s;
    let TrackState {
        track,
        planner,
        spawned,
        pending,
    } = &mut *state;
    let t0 = std::time::Instant::now();
    let added = planner.maintain(track, s_cart);
    if !added.is_empty() {
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        if ms > 5.0 {
            warn!("planner took {ms:.1} ms for {} segment(s)", added.len());
        }
        pending.extend(added);
    }
    let budget = if spawned.is_empty() {
        pending.len()
    } else {
        SPAWN_PER_STEP
    };
    for _ in 0..budget {
        let Some(id) = pending.pop_front() else { break };
        let Some(seg) = track.segment_by_id(id) else {
            continue;
        };
        let t0 = std::time::Instant::now();
        let entity = spawn_segment(seg, &offset, &mats, &mut meshes, &mut commands);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        if ms > 10.0 {
            warn!(
                "segment {} ({}, {:.0} m) took {ms:.1} ms to build",
                seg.info.index,
                seg.piece.name(),
                seg.len()
            );
        }
        spawned.insert(id, entity);
    }
    for id in track.drop_before(s_cart - KEEP_BEHIND) {
        if let Some(e) = spawned.remove(&id) {
            commands.entity(e).despawn();
        }
        pending.retain(|p| *p != id);
    }
}

fn spawn_segment(
    seg: &Segment,
    offset: &WorldOffset,
    mats: &TrackMaterials,
    meshes: &mut Assets<Mesh>,
    commands: &mut Commands,
) -> Entity {
    let tube = meshes.add(build_tube(seg, offset));
    let rails = meshes.add(build_rails(seg, offset));
    let ties = meshes.add(build_ties(seg, offset));
    let (lamp_mesh, lamp_lights) = build_lamps(seg, offset);
    let lamps = meshes.add(lamp_mesh);
    let mut root = commands.spawn((
        Name::new(format!("Segment {} {}", seg.info.index, seg.piece.name())),
        TrackSegment(seg.id),
        Transform::IDENTITY,
        Visibility::default(),
        children![
            (
                Name::new("Tube"),
                Mesh3d(tube),
                MeshMaterial3d(mats.tube.clone())
            ),
            (
                Name::new("Rails"),
                Mesh3d(rails),
                MeshMaterial3d(mats.rail.clone())
            ),
            (
                Name::new("Ties"),
                Mesh3d(ties),
                MeshMaterial3d(mats.tie.clone())
            ),
            (
                Name::new("Lamps"),
                Mesh3d(lamps),
                MeshMaterial3d(mats.lamp.clone())
            ),
        ],
    ));
    root.with_children(|p| {
        for pos in lamp_lights {
            p.spawn((
                Name::new("Wall lamp"),
                PointLight {
                    color: LAMP_COLOR,
                    intensity: LAMP_INTENSITY,
                    range: LAMP_RANGE,
                    radius: 0.08,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(pos),
            ));
        }
    });
    root.id()
}

/// Wall lamps every `LAMP_SPACING` metres, alternating sides, hung on the tube wall at
/// `LAMP_HEIGHT`. Returns the merged housing mesh and one light position per lamp (the light sits
/// just inside the housing so the wall around it is lit).
fn build_lamps(seg: &Segment, offset: &WorldOffset) -> (Mesh, Vec<Vec3>) {
    let mut m = FlatMesh::new();
    let mut lights = Vec::new();
    let s0 = seg.s_start();
    let s1 = seg.s_end();
    let mut k = (s0 / LAMP_SPACING).ceil() as i64;
    // Lateral position of the wall at the lamp height (circle around the tube axis).
    let dy = LAMP_HEIGHT - TUBE_AXIS_HEIGHT;
    let wall_x = (TUBE_RADIUS * TUBE_RADIUS - dy * dy).sqrt();
    while (k as f64) * LAMP_SPACING < s1 {
        let s = k as f64 * LAMP_SPACING;
        let f = seg.eval(s);
        let (right, up) = level_basis(f.tangent);
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let inward = -right * side; // from the wall toward the axis
        let base = f.pos + up * LAMP_HEIGHT + right * (side * (wall_x - 0.05));
        // Housing: a small box sticking 0.22 m out of the wall.
        let (hw, hh, hd) = (0.13, 0.16, 0.22);
        let corner =
            |a: f64, b: f64, c: f64| offset.render(base + f.tangent * a + up * b + inward * c);
        let b = [
            corner(-hw, -hh, 0.0),
            corner(hw, -hh, 0.0),
            corner(hw, -hh, hd),
            corner(-hw, -hh, hd),
        ];
        let t = [
            corner(-hw, hh, 0.0),
            corner(hw, hh, 0.0),
            corner(hw, hh, hd),
            corner(-hw, hh, hd),
        ];
        m.hexahedron(b, t, Color::WHITE, false, false);
        lights.push(offset.render(base + inward * (hd + 0.15)));
        k += 1;
    }
    if m.is_empty() {
        let p = offset.render(seg.samples[0].frame.pos);
        m.tri(
            p,
            p + Vec3::X * 1e-3,
            p + Vec3::Y * 1e-3,
            Color::BLACK,
            p + Vec3::Z,
        );
    }
    (m.build(), lights)
}

/// Indices of the samples used for a ring every `step` samples, always including the last.
pub fn ring_indices(n: usize, step: usize) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..n).step_by(step).collect();
    if *idx.last().unwrap() != n - 1 {
        idx.push(n - 1);
    }
    idx
}

/// Level (unbanked) basis at a sample: the tube follows yaw and pitch only, so its floor stays
/// level through banked curves (impl-r1 pick, see notes/rounds/R1.md).
pub fn level_basis(tangent: DVec3) -> (DVec3, DVec3) {
    let right = tangent.cross(DVec3::Y).normalize_or_zero();
    let right = if right.length_squared() < 0.5 {
        DVec3::X
    } else {
        right
    };
    let up = right.cross(tangent).normalize();
    (right, up)
}

/// Ring of tube points around a sample: an arc above the floor line plus the floor midpoint, so
/// the loop closes with two flat floor quads.
pub fn tube_ring(pos: DVec3, tangent: DVec3) -> Vec<DVec3> {
    let (right, up) = level_basis(tangent);
    let centre = pos + up * TUBE_AXIS_HEIGHT;
    let floor_dy = TUBE_FLOOR - TUBE_AXIS_HEIGHT; // relative to the axis, negative
    let theta_f = (floor_dy / TUBE_RADIUS).asin();
    let theta_l = std::f64::consts::PI - theta_f;
    let mut pts = Vec::with_capacity(TUBE_ARC_POINTS + 1);
    for i in 0..TUBE_ARC_POINTS {
        let t = i as f64 / (TUBE_ARC_POINTS - 1) as f64;
        let a = theta_f + (theta_l - theta_f) * t;
        pts.push(centre + (right * a.cos() + up * a.sin()) * TUBE_RADIUS);
    }
    pts.push(centre + up * floor_dy);
    pts
}

fn build_tube(seg: &Segment, offset: &WorldOffset) -> Mesh {
    let mut m = FlatMesh::new();
    let idx = ring_indices(seg.samples.len(), TUBE_RING_STEP);
    let rings: Vec<(Vec<Vec3>, Vec3)> = idx
        .iter()
        .map(|&i| {
            let f = &seg.samples[i].frame;
            let ring = tube_ring(f.pos, f.tangent);
            let (_, up) = level_basis(f.tangent);
            let axis = offset.render(f.pos + up * TUBE_AXIS_HEIGHT);
            (ring.into_iter().map(|p| offset.render(p)).collect(), axis)
        })
        .collect();
    let n = rings[0].0.len();
    for (r, w) in rings.windows(2).enumerate() {
        let (a, axis_a) = &w[0];
        let (b, axis_b) = &w[1];
        let toward = (*axis_a + *axis_b) * 0.5;
        for k in 0..n {
            let k2 = (k + 1) % n;
            let color = jittered_grey(0.5, 0.06, seg.id.0, r as u64, k as u64);
            m.quad(a[k], a[k2], b[k2], b[k], color, toward);
        }
    }
    m.build()
}

fn build_rails(seg: &Segment, offset: &WorldOffset) -> Mesh {
    let mut m = FlatMesh::new();
    let idx = ring_indices(seg.samples.len(), RAIL_STEP);
    let steel = Color::srgb(0.42, 0.43, 0.46);
    let steel_top = Color::srgb(0.7, 0.7, 0.72);
    let steel_dark = Color::srgb(0.3, 0.3, 0.33);
    for side in [-1.0, 1.0] {
        let x0 = side * GAUGE_HALF;
        let profile: [(f64, f64, Color); 4] = [
            (x0 - RAIL_HALF_WIDTH, -RAIL_HEIGHT, steel_dark),
            (x0 + RAIL_HALF_WIDTH, -RAIL_HEIGHT, steel),
            (x0 + RAIL_HALF_WIDTH, 0.0, steel_top),
            (x0 - RAIL_HALF_WIDTH, 0.0, steel),
        ];
        let rings: Vec<(Vec<Vec3>, Vec3)> = idx
            .iter()
            .map(|&i| {
                let f = &seg.samples[i].frame;
                let pts = profile
                    .iter()
                    .map(|&(x, y, _)| offset.render(f.pos + f.right * x + f.up * y))
                    .collect();
                let centre = offset.render(f.pos + f.right * x0 + f.up * (-RAIL_HEIGHT / 2.0));
                (pts, centre)
            })
            .collect();
        for w in rings.windows(2) {
            let (a, ca) = &w[0];
            let (b, cb) = &w[1];
            let centre = (*ca + *cb) * 0.5;
            // Face k runs from profile point k to k+1; it faces away from the rail centre.
            for k in 0..4 {
                let k2 = (k + 1) % 4;
                let color = profile[k2].2;
                let face_c = (a[k] + a[k2] + b[k2] + b[k]) / 4.0;
                let toward = centre + (face_c - centre) * 1e3;
                m.quad(a[k], a[k2], b[k2], b[k], color, toward);
            }
        }
    }
    m.build()
}

fn build_ties(seg: &Segment, offset: &WorldOffset) -> Mesh {
    let mut m = FlatMesh::new();
    let s0 = seg.s_start();
    let s1 = seg.s_end();
    let mut k = (s0 / TIE_SPACING).ceil() as i64;
    while (k as f64) * TIE_SPACING < s1 {
        let s = k as f64 * TIE_SPACING;
        let f = seg.eval(s);
        let j = jitter(seg.id.0, k as u64, 7);
        let base = 0.36 + 0.04 * j;
        let color = Color::srgb(base, base * 0.72, base * 0.5);
        let corner =
            |x: f64, y: f64, z: f64| offset.render(f.pos + f.right * x + f.up * y - f.tangent * z);
        let yb = -RAIL_HEIGHT - TIE_THICKNESS;
        let yt = -RAIL_HEIGHT;
        let b = [
            corner(-TIE_HALF_WIDTH, yb, -TIE_HALF_LEN),
            corner(TIE_HALF_WIDTH, yb, -TIE_HALF_LEN),
            corner(TIE_HALF_WIDTH, yb, TIE_HALF_LEN),
            corner(-TIE_HALF_WIDTH, yb, TIE_HALF_LEN),
        ];
        let t = [
            corner(-TIE_HALF_WIDTH, yt, -TIE_HALF_LEN),
            corner(TIE_HALF_WIDTH, yt, -TIE_HALF_LEN),
            corner(TIE_HALF_WIDTH, yt, TIE_HALF_LEN),
            corner(-TIE_HALF_WIDTH, yt, TIE_HALF_LEN),
        ];
        m.hexahedron(b, t, color, false, false);
        k += 1;
    }
    if m.is_empty() {
        // A segment shorter than a tie spacing still needs a valid (empty) mesh.
        let f = seg.samples[0].frame;
        let p = offset.render(f.pos);
        m.tri(
            p,
            p + Vec3::X * 1e-3,
            p + Vec3::Y * 1e-3,
            Color::BLACK,
            p + Vec3::Z,
        );
    }
    m.build()
}
