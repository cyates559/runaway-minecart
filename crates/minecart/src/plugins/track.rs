//! Track state and rendering: runs the seeded planner at segment-entry events (SPEC §5.3),
//! drops the chain behind the cart, and spawns one entity (rails, ties, greybox tube, lamps)
//! per segment.

use bevy::prelude::*;
use glam::DVec3;
use minecart_gen::track::{PlanParams, Planner, Sample, Segment, SegmentId, SegmentInfo, Track};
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
            .add_systems(FixedUpdate, maintain_track.in_set(TrackSet).after(InputSet))
            .add_systems(Update, build_pending_chunks);
    }
}

/// Runs after input and before the cart step in `FixedUpdate`, so the sim always finds track.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TrackSet;

/// `keep_behind` (SPEC §16): track is dropped once this far behind the cart.
pub const KEEP_BEHIND: f64 = 120.0;
/// Mesh chunks built per rendered frame once the run is going (the planner keeps ≥ 250 m
/// ahead, so there is no hurry). Building runs in `Update`, not in the fixed loop: a slow frame
/// must not run several chunk builds while catching up on fixed steps (L1 found that spiral).
const SPAWN_PER_FRAME: usize = 1;
/// A segment's meshes are built in chunks of this many samples (30 m at `Δs` = 0.25 m), one
/// chunk per fixed step, so a 480 m helix with plated ties never lands in one frame (L1).
const CHUNK_SAMPLES: usize = 120;

/// One mesh chunk of a segment: the sample range `[first, last]` (chunks share their boundary
/// sample so rings join) and the chunk's index within the segment.
#[derive(Debug, Clone, Copy)]
struct Chunk {
    seg: SegmentId,
    first: usize,
    last: usize,
    index: usize,
}

fn chunks_of(seg: &Segment) -> Vec<Chunk> {
    let n = seg.samples.len();
    let count = (n - 1).div_ceil(CHUNK_SAMPLES);
    (0..count.max(1))
        .map(|i| Chunk {
            seg: seg.id,
            first: i * CHUNK_SAMPLES,
            last: ((i + 1) * CHUNK_SAMPLES).min(n - 1),
            index: i,
        })
        .collect()
}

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
/// L1 imperfections (no textures, SPEC pillar 5): ties are nudged along the track, yawed,
/// vary in width and thickness and sink a little; rails wobble by a few millimetres on two
/// wavelengths (continuous in `s`, so joins stay seamless) and carry an occasional nick; every
/// steel face gets a brightness jitter. All deterministic from segment ids.
const TIE_S_JITTER: f64 = 0.05;
const TIE_YAW_JITTER: f64 = 0.045;
const TIE_WIDTH_JITTER: f64 = 0.06;
const TIE_THICKNESS_JITTER: f64 = 0.012;
const TIE_SINK: f64 = 0.012;
/// Hewn relief of the tie tops and sides (facets sunk into the wood), metres.
const TIE_RELIEF: f32 = 0.012;
const RAIL_WOBBLE_Y: f64 = 0.006;
const RAIL_WOBBLE_X: f64 = 0.004;
const RAIL_NICK_CHANCE: f32 = 0.05;
const RAIL_NICK_DEPTH: f64 = 0.012;
const STEEL_JITTER: f32 = 0.05;
/// Rail I-profile (metres from the rail centre line): head width / height, web width, foot
/// width / height. Total height is `RAIL_HEIGHT`; the head top is the rail plane.
const RAIL_HEAD_W: f64 = 0.066;
const RAIL_HEAD_H: f64 = 0.036;
const RAIL_WEB_W: f64 = 0.018;
const RAIL_FOOT_W: f64 = 0.11;
const RAIL_FOOT_H: f64 = 0.014;
/// Spike plates on every tie under each rail: plate size and the two spikes.
const PLATE_HALF_X: f64 = 0.09;
const PLATE_HALF_Z: f64 = 0.06;
const PLATE_THICKNESS: f64 = 0.012;
const SPIKE_RADIUS: f32 = 0.012;
const SPIKE_HALF_LEN: f32 = 0.02;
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
    /// Mesh chunks of planned segments that are not built yet.
    pending: VecDeque<Chunk>,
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

/// Run the planner's segment-entry rule (fixed step, deterministic) and drop the chain behind
/// the cart; the meshes are built by [`build_pending_chunks`] in `Update`.
fn maintain_track(mut state: ResMut<TrackState>, cart: Res<CartSim>, mut commands: Commands) {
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
        for id in added {
            if let Some(seg) = track.segment_by_id(id) {
                pending.extend(chunks_of(seg));
            }
        }
    }
    for id in track.drop_before(s_cart - KEEP_BEHIND) {
        if let Some(e) = spawned.remove(&id) {
            commands.entity(e).despawn();
        }
        pending.retain(|c| c.seg != id);
    }
}

/// Build at most `SPAWN_PER_FRAME` pending chunks per rendered frame (all of them on the first
/// frame, so the run starts with track).
fn build_pending_chunks(
    mut state: ResMut<TrackState>,
    offset: Res<WorldOffset>,
    mats: Res<TrackMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    let TrackState {
        track,
        spawned,
        pending,
        ..
    } = &mut *state;
    let budget = if spawned.is_empty() {
        pending.len()
    } else {
        SPAWN_PER_FRAME
    };
    for _ in 0..budget {
        let Some(chunk) = pending.pop_front() else {
            break;
        };
        let Some(seg) = track.segment_by_id(chunk.seg) else {
            continue;
        };
        let t0 = std::time::Instant::now();
        let root = spawned.get(&chunk.seg).copied();
        let root = spawn_chunk(seg, chunk, root, &offset, &mats, &mut meshes, &mut commands);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        if ms > 10.0 {
            warn!(
                "segment {} ({}, {:.0} m) chunk {} took {ms:.1} ms to build",
                seg.info.index,
                seg.piece.name(),
                seg.len(),
                chunk.index
            );
        }
        spawned.insert(chunk.seg, root);
    }
}

/// Build one chunk's meshes (tube, rails, ties, lamps) as children of the segment's root entity,
/// creating the root for the first chunk. Returns the root.
#[allow(clippy::too_many_arguments)]
fn spawn_chunk(
    seg: &Segment,
    chunk: Chunk,
    root: Option<Entity>,
    offset: &WorldOffset,
    mats: &TrackMaterials,
    meshes: &mut Assets<Mesh>,
    commands: &mut Commands,
) -> Entity {
    let samples = &seg.samples[chunk.first..=chunk.last];
    let s_lo = samples[0].s;
    let s_hi = samples[samples.len() - 1].s;
    let t = std::time::Instant::now();
    let tube_mesh = build_tube(seg, samples, offset);
    let t_tube = t.elapsed();
    let rails_mesh = build_rails(seg, samples, offset);
    let t_rails = t.elapsed() - t_tube;
    let ties_mesh = build_ties(seg, s_lo, s_hi, offset);
    let t_ties = t.elapsed() - t_tube - t_rails;
    let (lamp_mesh, lamp_lights) = build_lamps(seg, s_lo, s_hi, offset);
    let t_build = t.elapsed();
    let tube = meshes.add(tube_mesh);
    let rails = meshes.add(rails_mesh);
    let ties = meshes.add(ties_mesh);
    let lamps = meshes.add(lamp_mesh);
    if t.elapsed().as_secs_f64() > 0.010 {
        warn!(
            "chunk timing: tube {:.1} rails {:.1} ties {:.1} total {:.1} ms ({} samples)",
            t_tube.as_secs_f64() * 1e3,
            t_rails.as_secs_f64() * 1e3,
            t_ties.as_secs_f64() * 1e3,
            t_build.as_secs_f64() * 1e3,
            samples.len()
        );
    }
    let root = root.unwrap_or_else(|| {
        commands
            .spawn((
                Name::new(format!("Segment {} {}", seg.info.index, seg.piece.name())),
                TrackSegment(seg.id),
                Transform::IDENTITY,
                Visibility::default(),
            ))
            .id()
    });
    commands.entity(root).with_children(|p| {
        p.spawn((
            Name::new(format!("Tube {}", chunk.index)),
            Mesh3d(tube),
            MeshMaterial3d(mats.tube.clone()),
        ));
        p.spawn((
            Name::new(format!("Rails {}", chunk.index)),
            Mesh3d(rails),
            MeshMaterial3d(mats.rail.clone()),
        ));
        p.spawn((
            Name::new(format!("Ties {}", chunk.index)),
            Mesh3d(ties),
            MeshMaterial3d(mats.tie.clone()),
        ));
        p.spawn((
            Name::new(format!("Lamps {}", chunk.index)),
            Mesh3d(lamps),
            MeshMaterial3d(mats.lamp.clone()),
        ));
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
    root
}

/// Wall lamps every `LAMP_SPACING` metres, alternating sides, hung on the tube wall at
/// `LAMP_HEIGHT`. Returns the merged housing mesh and one light position per lamp (the light sits
/// just inside the housing so the wall around it is lit).
fn build_lamps(seg: &Segment, s0: f64, s1: f64, offset: &WorldOffset) -> (Mesh, Vec<Vec3>) {
    let mut m = FlatMesh::new();
    let mut lights = Vec::new();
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

fn build_tube(seg: &Segment, samples: &[Sample], offset: &WorldOffset) -> Mesh {
    let mut m = FlatMesh::new();
    let idx = ring_indices(samples.len(), TUBE_RING_STEP);
    let rings: Vec<(Vec<Vec3>, Vec3)> = idx
        .iter()
        .map(|&i| {
            let f = &samples[i].frame;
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

/// Rail wobble (metres, lateral and vertical) at arc length `s` for one rail: two incommensurate
/// wavelengths, continuous across segments because it only depends on the global `s`.
fn rail_wobble(s: f64, side: f64) -> (f64, f64) {
    use std::f64::consts::TAU;
    let dy = RAIL_WOBBLE_Y * (s / 2.3 * TAU + side * 0.8).sin()
        + RAIL_WOBBLE_Y * 0.6 * (s / 5.7 * TAU + 1.3 - side * 0.5).sin();
    let dx = RAIL_WOBBLE_X * (s / 3.1 * TAU + side * 2.0).sin();
    (dx, dy)
}

fn steel_shade(base: f32, a: u64, b: u64, c: u64) -> Color {
    let g = (base + STEEL_JITTER * jitter(a, b, c)).clamp(0.0, 1.0);
    Color::srgb(g, g, g * 1.06)
}

fn build_rails(seg: &Segment, samples: &[Sample], offset: &WorldOffset) -> Mesh {
    let mut m = FlatMesh::new();
    let idx = ring_indices(samples.len(), RAIL_STEP);
    // The I-profile as a closed loop of (lateral offset from the rail centre, height, shade of
    // the face that starts at this point). Winding is the same for both rails; `outward` for
    // each face is taken from the profile's own 2-D normal so the web and undersides face the
    // right way (the profile is concave, so "away from the centre" would be wrong).
    let (hw, hh, ww, fw, fh) = (
        RAIL_HEAD_W / 2.0,
        RAIL_HEAD_H,
        RAIL_WEB_W / 2.0,
        RAIL_FOOT_W / 2.0,
        RAIL_FOOT_H,
    );
    let y_foot = -RAIL_HEIGHT;
    let y_web0 = y_foot + fh;
    let y_head0 = -hh;
    let profile: [(f64, f64, f32); 12] = [
        (-fw, y_foot, 0.28),
        (fw, y_foot, 0.36),
        (fw, y_web0, 0.42),
        (ww, y_web0, 0.38),
        (ww, y_head0, 0.34),
        (hw, y_head0, 0.5),
        (hw, 0.0, 0.72),
        (-hw, 0.0, 0.5),
        (-hw, y_head0, 0.34),
        (-ww, y_head0, 0.38),
        (-ww, y_web0, 0.42),
        (-fw, y_web0, 0.36),
    ];
    let n = profile.len();
    // 2-D outward normal of the face from point k to k+1 (loop is counter-clockwise in (x, y)).
    let normal2 = |k: usize| -> (f64, f64) {
        let (x0, y0, _) = profile[k];
        let (x1, y1, _) = profile[(k + 1) % n];
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len = (dx * dx + dy * dy).sqrt().max(1e-9);
        (dy / len, -dx / len)
    };
    for (si, side) in [-1.0, 1.0].into_iter().enumerate() {
        let x0 = side * GAUGE_HALF;
        // Mirror the profile's x for the left rail so "outer" stays away from the track centre.
        let rings: Vec<(Vec<Vec3>, Vec3, Vec3, u64)> = idx
            .iter()
            .enumerate()
            .map(|(r, &i)| {
                let smp = &samples[i];
                let f = &smp.frame;
                let (dx, dy) = rail_wobble(smp.s, side);
                let nick =
                    jitter(seg.id.0, r as u64, 11 + si as u64) > 1.0 - 2.0 * RAIL_NICK_CHANCE;
                let pts = profile
                    .iter()
                    .enumerate()
                    .map(|(k, &(px, py, _))| {
                        let (mut x, mut y) = (x0 + side * px, py);
                        // A nick pushes the head's top outer corner down and in.
                        if nick && k == 6 {
                            y -= RAIL_NICK_DEPTH;
                            x -= side * RAIL_NICK_DEPTH * 0.6;
                        }
                        offset.render(f.pos + f.right * (x + dx) + f.up * (y + dy))
                    })
                    .collect();
                (
                    pts,
                    f.right.as_vec3() * side as f32,
                    f.up.as_vec3(),
                    r as u64,
                )
            })
            .collect();
        for w in rings.windows(2) {
            let (a, right, up, r) = &w[0];
            let (b, _, _, _) = &w[1];
            for k in 0..n {
                let k2 = (k + 1) % n;
                let color = steel_shade(profile[k].2, seg.id.0, *r * 16 + k as u64, 3 + si as u64);
                let (nx, ny) = normal2(k);
                let outward = *right * nx as f32 + *up * ny as f32;
                let face_c = (a[k] + a[k2] + b[k2] + b[k]) / 4.0;
                m.quad(a[k], a[k2], b[k2], b[k], color, face_c + outward);
            }
        }
    }
    m.build()
}

fn build_ties(seg: &Segment, s0: f64, s1: f64, offset: &WorldOffset) -> Mesh {
    let mut m = FlatMesh::new();
    let mut k = (s0 / TIE_SPACING).ceil() as i64;
    while (k as f64) * TIE_SPACING < s1 {
        let kk = k as u64;
        let rnd = |n: u64| jitter(seg.id.0, kk, n) as f64;
        let s = (k as f64 * TIE_SPACING + TIE_S_JITTER * rnd(1)).clamp(seg.s_start(), seg.s_end());
        let f = seg.eval(s);
        // Yaw the tie a little in the rail plane.
        let yaw = TIE_YAW_JITTER * rnd(2);
        let right = f.right * yaw.cos() + f.tangent * yaw.sin();
        let along = -f.right * yaw.sin() + f.tangent * yaw.cos();
        let j = jitter(seg.id.0, kk, 7);
        let base = 0.38 + 0.09 * j;
        let warm = (0.72 + 0.06 * rnd(8)) as f32;
        let color = Color::srgb(base, base * warm, base * 0.5);
        // Each end of the tie has its own overhang.
        let half_w_l = TIE_HALF_WIDTH + TIE_WIDTH_JITTER * rnd(3);
        let half_w_r = TIE_HALF_WIDTH + TIE_WIDTH_JITTER * rnd(9);
        let thick = TIE_THICKNESS + TIE_THICKNESS_JITTER * rnd(4);
        let sink = TIE_SINK * rnd(5).abs();
        let corner =
            |x: f64, y: f64, z: f64| offset.render(f.pos + right * x + f.up * y - along * z);
        let yt = -RAIL_HEIGHT - sink;
        let yb = yt - thick;
        let b = [
            corner(-half_w_l, yb, -TIE_HALF_LEN),
            corner(half_w_r, yb, -TIE_HALF_LEN),
            corner(half_w_r, yb, TIE_HALF_LEN),
            corner(-half_w_l, yb, TIE_HALF_LEN),
        ];
        // Rough-hewn top and sides; the bottom is never seen.
        m.hewn_slab(
            [b[0], b[1], b[3], b[2]],
            f.up.as_vec3(),
            thick as f32,
            TIE_RELIEF,
            2,
            6,
            color,
            0.04,
            (seg.id.0, kk),
        );
        // Spike plates under each rail, with two spikes.
        for (si, side) in [-1.0, 1.0].into_iter().enumerate() {
            let x0 = side * GAUGE_HALF;
            let plate = steel_shade(0.3, seg.id.0, kk, 20 + si as u64);
            let pb = [
                corner(x0 - PLATE_HALF_X, yt, -PLATE_HALF_Z),
                corner(x0 + PLATE_HALF_X, yt, -PLATE_HALF_Z),
                corner(x0 + PLATE_HALF_X, yt, PLATE_HALF_Z),
                corner(x0 - PLATE_HALF_X, yt, PLATE_HALF_Z),
            ];
            let pt = [
                corner(x0 - PLATE_HALF_X, yt + PLATE_THICKNESS, -PLATE_HALF_Z),
                corner(x0 + PLATE_HALF_X, yt + PLATE_THICKNESS, -PLATE_HALF_Z),
                corner(x0 + PLATE_HALF_X, yt + PLATE_THICKNESS, PLATE_HALF_Z),
                corner(x0 - PLATE_HALF_X, yt + PLATE_THICKNESS, PLATE_HALF_Z),
            ];
            m.hexahedron(pb, pt, plate, false, false);
            for (ni, sx) in [-1.0, 1.0].into_iter().enumerate() {
                let x = x0 + sx * (RAIL_HALF_WIDTH + 0.03) + 0.004 * rnd(30 + (si * 2 + ni) as u64);
                let centre = corner(x, yt + PLATE_THICKNESS + SPIKE_HALF_LEN as f64 * 0.9, 0.0);
                let up = f.up.as_vec3();
                m.prism(
                    centre,
                    up,
                    SPIKE_RADIUS,
                    SPIKE_HALF_LEN,
                    4,
                    steel_shade(0.28, seg.id.0, kk, 40 + (si * 2 + ni) as u64),
                    steel_shade(0.4, seg.id.0, kk, 44 + (si * 2 + ni) as u64),
                );
            }
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::mesh::VertexAttributeValues;

    /// Every chunk mesh of seed 1's first 700 m is finite and sane in size (L1 chunking).
    #[test]
    fn chunk_meshes_are_finite_and_bounded() {
        let mut track = Track::new();
        Planner::new(1, PlanParams::default()).plan_to(&mut track, 700.0);
        let offset = WorldOffset::default();
        let mut total = 0usize;
        for seg in track.segments() {
            let chunks = chunks_of(seg);
            assert!(!chunks.is_empty());
            for chunk in chunks {
                let samples = &seg.samples[chunk.first..=chunk.last];
                let (s_lo, s_hi) = (samples[0].s, samples[samples.len() - 1].s);
                let meshes = [
                    ("tube", build_tube(seg, samples, &offset)),
                    ("rails", build_rails(seg, samples, &offset)),
                    ("ties", build_ties(seg, s_lo, s_hi, &offset)),
                    ("lamps", build_lamps(seg, s_lo, s_hi, &offset).0),
                ];
                for (name, mesh) in meshes {
                    let Some(VertexAttributeValues::Float32x3(pos)) =
                        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                    else {
                        panic!("{name}: no positions");
                    };
                    assert!(pos.len() < 400_000, "{name}: {} vertices", pos.len());
                    for p in pos {
                        assert!(
                            p.iter().all(|v| v.is_finite() && v.abs() < 1.0e4),
                            "{name} chunk {} of segment {}: bad vertex {p:?}",
                            chunk.index,
                            seg.info.index
                        );
                    }
                    total += pos.len();
                }
            }
        }
        println!("{total} vertices over 700 m");
        assert!(total > 0);
    }
}
