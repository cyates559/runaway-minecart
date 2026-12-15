//! R8 terrain (SPEC §6, §18 R8 `terrain_stream`, first version): at run start the planner is
//! extended `terrain_ahead` metres, a density field is built from everything it produced
//! (`minecart_gen::density`), the chunks the carve touches are meshed by marching tetrahedra
//! (`minecart_gen::mesh`) on the `AsyncComputeTaskPool`, nearest first, and uploaded with a
//! per-frame budget. The greybox tube is hidden chunk by chunk once the rock around it is up
//! (F6 shows it again); its crash colliders stay until R9. Nothing streams or frees yet: past
//! the pre-meshed region the run continues in the tube.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::Instant;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::PrimitiveTopology;
use bevy::tasks::{block_on, poll_once, AsyncComputeTaskPool, Task};
use minecart_gen::density::{leaf_ends, DensityField, DensityParams};
use minecart_gen::mesh::{mesh_chunk_styled, ChunkCoord, ChunkMesh};

use super::meshes::flat_material;
use super::track::{TrackSet, TrackState};
use super::world::WorldOffset;
use crate::RunSeed;

pub struct TerrainPlugin;

impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TerrainSettings>()
            .init_resource::<TerrainState>()
            .add_systems(Startup, (setup_material, apply_cli))
            .add_systems(
                FixedUpdate,
                (begin_terrain, uncover_new_segments)
                    .chain()
                    .in_set(TerrainSet)
                    .after(TrackSet),
            )
            .add_systems(Update, (poll_chunks, hide_covered_tubes, toggle_tube_key));
    }
}

/// Runs after the track is maintained in `FixedUpdate`, before the tube chunks are built in
/// `Update`, so a tube chunk can be told which rock it waits for.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TerrainSet;

/// Live terrain settings (F2 "Terrain"; `--no-terrain`, `--show-tube`, `--terrain-ahead`).
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct TerrainSettings {
    /// Build terrain at all (off: the R7 greybox).
    pub enabled: bool,
    /// Draw the greybox tube inside the rock too (F6).
    pub show_tube: bool,
    /// Metres of track the planner is extended to at run start before the field is built
    /// (0: only what the horizon rule produced). Applies on restart.
    pub terrain_ahead: f64,
    /// Upload budget: chunks per frame and milliseconds per frame, whichever comes first.
    pub chunks_per_frame: usize,
    pub upload_budget_ms: f64,
    /// Mesh tasks in flight at once (more than the pool's threads, so none idles).
    pub max_in_flight: usize,
    /// Terrain chunks cast the headlight's shadow (as the tube did).
    pub cast_shadows: bool,
    pub density: DensityParams,
    /// The ballast bed under the ties (applies to chunks built after the change: restart).
    pub ballast: BallastLook,
}

/// The graded bed of crushed stone the ties sit in: a trapezoid strip extruded along the track,
/// its top just under the ties and its shoulders sloping down into the floor. A colour of its
/// own so the ties read against it (user, 2026-12-14: ties and floor dirt were one colour and
/// hid the Trap's askew-tie tell).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BallastLook {
    pub enabled: bool,
    /// sRGB.
    pub color: [f32; 3],
    /// Half-width of the flat top, metres (the ties are 0.65 + overhang).
    pub top_half_width: f64,
    /// Height of the top below the rail plane (the tie undersides are at −0.20), metres.
    pub top_below_rail: f64,
    /// Height of the shoulders' foot below the rail plane, metres: past the lowest the lattice
    /// floor can sit (floor −1.2 ± 0.4 of cell quantisation), so the shoulders always enter rock.
    pub foot_below_rail: f64,
    /// Horizontal run of each shoulder, metres.
    pub shoulder: f64,
    /// Per-face brightness jitter (crushed stone).
    pub jitter: f32,
}

impl Default for BallastLook {
    fn default() -> Self {
        Self {
            enabled: true,
            color: [0.36, 0.38, 0.43],
            top_half_width: 1.25,
            top_below_rail: 0.22,
            foot_below_rail: 1.7,
            shoulder: 1.1,
            jitter: 0.1,
        }
    }
}

impl Default for TerrainSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            show_tube: false,
            terrain_ahead: 800.0,
            chunks_per_frame: 3,
            upload_budget_ms: 3.0,
            max_in_flight: 24,
            cast_shadows: true,
            density: DensityParams::default(),
            ballast: BallastLook::default(),
        }
    }
}

/// Progress and cost of the current terrain build, for the log and the F2 panel.
#[derive(Debug, Clone, Copy, Default)]
pub struct TerrainStats {
    pub chunks_total: usize,
    pub chunks_done: usize,
    pub chunks_empty: usize,
    pub triangles: usize,
    /// Summed task time (all threads) and main-thread upload time, milliseconds.
    pub mesh_ms: f64,
    pub upload_ms: f64,
    pub plan_ms: f64,
    pub field_ms: f64,
    pub pills: usize,
    pub started_at: Option<Instant>,
    pub wall_secs: Option<f64>,
}

#[derive(Resource, Default)]
pub struct TerrainState {
    pub field: Option<Arc<DensityField>>,
    /// `(seed, settings hash)` the field was built for; a restart on the same seed keeps it.
    built_for: Option<(u64, u64)>,
    /// Set once the current run's terrain has been started (cleared by a restart or a rebuild).
    started: bool,
    pub chunks: HashMap<ChunkCoord, Entity>,
    /// Chunks whose meshes are on screen.
    pub uploaded: HashSet<ChunkCoord>,
    /// Every chunk this field will mesh.
    pub planned: HashSet<ChunkCoord>,
    /// Segments the field was built from (or that were checked against it since).
    known: HashSet<minecart_gen::track::SegmentId>,
    pub uncovered: usize,
    queued: VecDeque<ChunkCoord>,
    pending: Vec<(ChunkCoord, Task<(ChunkMesh, f64)>)>,
    pub stats: TerrainStats,
}

impl TerrainState {
    /// A restart: the track is rebuilt, so the terrain is started again (and kept, when the
    /// seed and the settings are the same).
    pub fn on_restart(&mut self) {
        self.started = false;
    }

    /// Throw the field away: the next fixed step rebuilds it from the current track.
    pub fn rebuild(&mut self) {
        self.started = false;
        self.built_for = None;
    }

    pub fn is_building(&self) -> bool {
        !self.queued.is_empty() || !self.pending.is_empty()
    }

    /// Chunks a tube chunk over these track points waits for before it hides: those its rock
    /// could touch, if the field exists (`None`: the tube stays).
    pub fn chunks_needed(
        &self,
        points: impl IntoIterator<Item = glam::DVec3>,
    ) -> Option<Vec<ChunkCoord>> {
        let field = self.field.as_ref()?;
        if !self.started {
            return None;
        }
        Some(field.chunks_near(points))
    }

    fn clear(&mut self, commands: &mut Commands) {
        for (_, e) in self.chunks.drain() {
            commands.entity(e).despawn();
        }
        self.uploaded.clear();
        self.planned.clear();
        self.known.clear();
        self.uncovered = 0;
        self.queued.clear();
        // Dropping a task cancels it.
        self.pending.clear();
        self.field = None;
        self.built_for = None;
        self.stats = TerrainStats::default();
    }
}

/// Marker on a terrain chunk entity.
#[derive(Component)]
pub struct TerrainChunk(#[allow(dead_code)] pub ChunkCoord);

/// Marker on a greybox tube mesh: the terrain chunks it waits for before hiding (`None`: it
/// never hides).
#[derive(Component)]
pub struct TubeMesh {
    pub needs: Option<Vec<ChunkCoord>>,
}

#[derive(Resource)]
struct TerrainMaterial(Handle<StandardMaterial>);

fn setup_material(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.insert_resource(TerrainMaterial(materials.add(flat_material(0.0, 1.0))));
}

fn apply_cli(cli: Res<crate::CliOptions>, mut settings: ResMut<TerrainSettings>) {
    if cli.no_terrain {
        settings.enabled = false;
    }
    if cli.show_tube {
        settings.show_tube = true;
    }
    if let Some(m) = cli.terrain_ahead {
        settings.terrain_ahead = m;
    }
}

/// Start the run's terrain once the track exists: pre-extend the plan, build the field, queue
/// the chunks nearest the start first. A restart on the same seed with the same settings keeps
/// the chunks that are up.
fn begin_terrain(
    settings: Res<TerrainSettings>,
    mut state: ResMut<TerrainState>,
    mut track: ResMut<TrackState>,
    seed: Res<RunSeed>,
    mut commands: Commands,
) {
    if state.started || !settings.enabled || track.track.is_empty() {
        return;
    }
    // Plan further than the horizon so the static terrain covers a good stretch (SPEC R8: "≥ H
    // past the first segment"; the knob makes it more). Hashed by segment id, so the mine the
    // cart later rides is the one the horizon rule would have produced (tested in the gen crate).
    if settings.terrain_ahead > 0.0 {
        let goal = track.track.s_start().unwrap_or(0.0) + settings.terrain_ahead;
        let t0 = Instant::now();
        let TrackState {
            track: tr, planner, ..
        } = &mut *track;
        let added = planner.extend_to(tr, goal);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        state.stats.plan_ms = ms;
        track.queue_segments(&added);
        info!(
            "terrain: planned {} segment(s) to {goal:.0} m in {ms:.0} ms ({} live, {} leaves)",
            added.len(),
            track.track.len(),
            track.planner.open_leaves()
        );
    }
    state.started = true;
    let key = (seed.0, settings.density.hash());
    if state.built_for == Some(key) && state.field.is_some() {
        info!(
            "terrain: kept {} chunk(s) from the previous run of seed {}",
            state.chunks.len(),
            seed.0
        );
        return;
    }
    state.clear(&mut commands);
    state.started = true;
    let t0 = Instant::now();
    let field = Arc::new(DensityField::new(&track.track, seed.0, settings.density));
    let ends = leaf_ends(&track.track);
    let chunks = field.chunks(&ends);
    let field_ms = t0.elapsed().as_secs_f64() * 1e3;
    state.planned = chunks.iter().copied().collect();
    state.known = track.track.segments().map(|s| s.id).collect();
    state.stats.chunks_total = chunks.len();
    state.stats.pills = field.carve.samples.len();
    state.stats.field_ms = field_ms;
    state.stats.started_at = Some(Instant::now());
    state.queued = chunks.into();
    info!(
        "terrain: field of {} pills over {} segment(s) ({} open leaf ends) in {field_ms:.0} ms; {} chunks of {} cells at {} m queued",
        state.stats.pills,
        track.track.len(),
        ends.len(),
        state.stats.chunks_total,
        minecart_gen::mesh::CHUNK_CELLS,
        settings.density.cell_size
    );
    state.field = Some(field);
    state.built_for = Some(key);
}

/// A segment planned after the field was built (the cart has reached the pre-meshed region's
/// end, or a continuation curled back) runs in the greybox tube: every chunk its carve could
/// touch is dropped, so no meshed rock ever crosses new track. Nothing is remeshed (R9 streams).
fn uncover_new_segments(
    mut state: ResMut<TerrainState>,
    track: Res<TrackState>,
    mut commands: Commands,
) {
    let Some(field) = state.field.clone() else {
        return;
    };
    let mut hit: Vec<ChunkCoord> = Vec::new();
    let mut fresh = Vec::new();
    for seg in track.track.segments() {
        if state.known.contains(&seg.id) {
            continue;
        }
        fresh.push(seg.id);
        hit.extend(field.chunks_near(seg.samples.iter().step_by(4).map(|s| s.frame.pos)));
    }
    if fresh.is_empty() {
        return;
    }
    state.known.extend(fresh.iter().copied());
    hit.sort();
    hit.dedup();
    let mut dropped = 0;
    for c in hit {
        if !state.planned.remove(&c) {
            continue;
        }
        dropped += 1;
        state.uploaded.remove(&c);
        state.queued.retain(|q| *q != c);
        state.pending.retain(|(q, _)| *q != c);
        if let Some(e) = state.chunks.remove(&c) {
            commands.entity(e).despawn();
        }
    }
    if dropped > 0 {
        state.uncovered += dropped;
        info!(
            "terrain: {} new segment(s) reach into the static region; {dropped} chunk(s) dropped (tube shows there)",
            fresh.len()
        );
    }
}

/// Keep the task pool fed, upload finished chunks within the frame's budget, and log the
/// summary when the build completes.
#[allow(clippy::too_many_arguments)]
fn poll_chunks(
    settings: Res<TerrainSettings>,
    mut state: ResMut<TerrainState>,
    material: Res<TerrainMaterial>,
    offset: Res<WorldOffset>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    let Some(field) = state.field.clone() else {
        return;
    };
    let cell = field.params.cell_size;
    while state.pending.len() < settings.max_in_flight.max(1) {
        let Some(coord) = state.queued.pop_front() else {
            break;
        };
        let f = Arc::clone(&field);
        let task = AsyncComputeTaskPool::get().spawn(async move {
            let t0 = Instant::now();
            let m = mesh_chunk_styled(&f.chunk_field(coord), coord, cell, f.params.mesh_style);
            (m, t0.elapsed().as_secs_f64() * 1e3)
        });
        state.pending.push((coord, task));
    }
    let frame_start = Instant::now();
    let mut uploaded = 0usize;
    let mut i = 0;
    while i < state.pending.len() {
        if uploaded >= settings.chunks_per_frame.max(1)
            || frame_start.elapsed().as_secs_f64() * 1e3 > settings.upload_budget_ms
        {
            break;
        }
        let Some((chunk, ms)) = block_on(poll_once(&mut state.pending[i].1)) else {
            i += 1;
            continue;
        };
        let (coord, _) = state.pending.swap_remove(i);
        let t0 = Instant::now();
        state.stats.chunks_done += 1;
        state.stats.mesh_ms += ms;
        state.stats.triangles += chunk.triangles();
        state.uploaded.insert(coord);
        if chunk.is_empty() {
            state.stats.chunks_empty += 1;
            continue;
        }
        let mesh = to_bevy_mesh(&chunk);
        let mut e = commands.spawn((
            Name::new(format!("Terrain {:?}", coord)),
            TerrainChunk(coord),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.0.clone()),
            Transform {
                translation: offset.render(field.to_world(chunk.origin)),
                rotation: field.grid_rotation().as_quat(),
                ..default()
            },
        ));
        if !settings.cast_shadows {
            e.insert(bevy::light::NotShadowCaster);
        }
        let id = e.id();
        state.chunks.insert(coord, id);
        state.stats.upload_ms += t0.elapsed().as_secs_f64() * 1e3;
        uploaded += 1;
    }
    if !state.is_building() && state.stats.wall_secs.is_none() && state.stats.chunks_total > 0 {
        let secs = state
            .stats
            .started_at
            .map_or(0.0, |t| t.elapsed().as_secs_f64());
        state.stats.wall_secs = Some(secs);
        let s = state.stats;
        info!(
            "terrain: {} chunks ({} empty) with {} triangles up in {secs:.2} s wall; {:.0} ms of meshing over the task pool ({:.1} ms per chunk), {:.0} ms of uploads on the main thread",
            s.chunks_done,
            s.chunks_empty,
            s.triangles,
            s.mesh_ms,
            s.mesh_ms / s.chunks_done.max(1) as f64,
            s.upload_ms
        );
    }
}

/// A chunk's flat-shaded buffers as a Bevy mesh (colours sRGB → linear).
pub fn to_bevy_mesh(chunk: &ChunkMesh) -> Mesh {
    let colors: Vec<[f32; 4]> = chunk
        .colors
        .iter()
        .map(|c| Color::srgb(c[0], c[1], c[2]).to_linear().to_f32_array())
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, chunk.positions.clone())
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, chunk.normals.clone())
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

/// Hide each tube chunk once every terrain chunk it waits for is up; show it again on F6 or
/// when the terrain is off.
fn hide_covered_tubes(
    settings: Res<TerrainSettings>,
    state: Res<TerrainState>,
    mut tubes: Query<(&TubeMesh, &mut Visibility)>,
) {
    for (tube, mut vis) in &mut tubes {
        let hide = settings.enabled
            && !settings.show_tube
            && tube
                .needs
                .as_ref()
                .is_some_and(|needs| needs.iter().all(|c| state.uploaded.contains(c)));
        let want = if hide {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        if *vis != want {
            *vis = want;
        }
    }
}

/// F6: the greybox tube on or off inside the rock (dev; SPEC R8 named F4, which L1 took for
/// the cart presets).
fn toggle_tube_key(keys: Res<ButtonInput<KeyCode>>, mut settings: ResMut<TerrainSettings>) {
    if keys.just_pressed(KeyCode::F6) {
        settings.show_tube = !settings.show_tube;
        info!(
            "greybox tube {}",
            if settings.show_tube {
                "shown"
            } else {
                "hidden where rock is up"
            }
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::mesh::VertexAttributeValues;
    use minecart_gen::track::{PlanParams, Planner, Track};

    /// The first chunk of seed 1 converts to a finite Bevy mesh with matching attribute counts.
    #[test]
    fn first_chunk_becomes_a_valid_mesh() {
        let mut track = Track::new();
        Planner::new(1, PlanParams::default()).plan_to(&mut track, 300.0);
        let field = DensityField::new(&track, 1, DensityParams::default());
        let chunks = field.chunks(&leaf_ends(&track));
        let c = chunks[0];
        let chunk = mesh_chunk_styled(
            &field.chunk_field(c),
            c,
            field.params.cell_size,
            field.params.mesh_style,
        );
        assert!(chunk.triangles() > 100);
        let mesh = to_bevy_mesh(&chunk);
        let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        let Some(VertexAttributeValues::Float32x4(col)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("no colours");
        };
        assert_eq!(pos.len(), col.len());
        assert!(pos
            .iter()
            .all(|p| p.iter().all(|v| v.is_finite() && v.abs() <= 26.0)));
        assert!(col
            .iter()
            .all(|c| c.iter().all(|v| (0.0..=1.0).contains(v))));
    }
}
