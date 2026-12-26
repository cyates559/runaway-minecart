//! R9 terrain streaming (SPEC §6, §18 R9 `terrain_stream`): the planner is kept extended
//! `plan_ahead` metres past the cart, every segment it produces is added to the density field
//! (`minecart_gen::density`) the moment it exists, and the chunks the carve touches are meshed
//! by the lattice mesher (`minecart_gen::mesh`) on the `AsyncComputeTaskPool` in the order the
//! cart will reach them, with chunks on an unresolved branch held past `branch_lead` beyond
//! the frog until the choice is made. A chunk a later segment touches, or a stub's rock plug
//! reaches, is remeshed in place (dirty, SPEC §6.1); chunks are freed `free_behind` metres
//! behind the cart; the pills of segments a kilometre behind are forgotten. The greybox tube
//! is hidden chunk by chunk once the rock around it is up (F6 shows it again) and stands in
//! wherever a chunk is late. Chunk meshes keep their positions for the crash colliders
//! (`derail.rs`). Everything is measured against a budget (`TerrainBudget`): live triangles,
//! chunk times, upload time, the meshed frontier ahead of the cart.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::Instant;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::VisibilityRange;
use bevy::prelude::*;
use bevy::render::mesh::PrimitiveTopology;
use bevy::tasks::{block_on, poll_once, AsyncComputeTaskPool, Task};
use glam::{DQuat, DVec3};
use minecart_gen::density::{leaf_ends, DensityField, DensityParams, LeafEnd};
use minecart_gen::mesh::{mesh_chunk_styled, ChunkCoord, ChunkMesh};
use minecart_gen::track::{SegmentId, Track};

use super::cart::CartSim;
use super::meshes::flat_material;
use super::track::{TrackSet, TrackState};
use super::world::{Rebase, WorldOffset};
use crate::RunSeed;

pub struct TerrainPlugin;

impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TerrainSettings>()
            .init_resource::<TerrainState>()
            .add_systems(Startup, (setup_material, apply_cli))
            .add_systems(
                FixedUpdate,
                stream_terrain.in_set(TerrainSet).after(TrackSet),
            )
            .add_systems(Update, (poll_chunks, hide_covered_tubes, toggle_tube_key));
    }
}

/// Runs after the track is maintained in `FixedUpdate`, before the tube chunks are built in
/// `Update`, so a tube chunk can be told which rock it waits for.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TerrainSet;

/// Live terrain settings (F2 "Terrain"; `--no-terrain`, `--show-tube`, `--terrain-ahead`,
/// `--cell`, `--cull-beyond`).
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct TerrainSettings {
    /// Build terrain at all (off: the R7 greybox).
    pub enabled: bool,
    /// Draw the greybox tube inside the rock too (F6).
    pub show_tube: bool,
    /// Metres of track the planner is kept extended past the cart, so the rock can be meshed
    /// that far ahead (the meshed frontier stops `LEAF_EXCLUDE_RADIUS` short of an open end).
    pub plan_ahead: f64,
    /// Chunks on an unresolved branch are meshed this far past its frog before the choice;
    /// the rest waits (chunk priority follows where the cart will be).
    pub branch_lead: f64,
    /// Chunks whose every touching segment is this far behind the cart are freed.
    pub free_behind: f64,
    /// Chunks farther than this from the camera are not drawn at all (the fog hides them;
    /// 0 = draw everything). Caps the GPU's triangle count whatever `plan_ahead` is.
    pub cull_beyond: f32,
    /// Upload budget: chunks per frame and milliseconds per frame, whichever comes first.
    pub chunks_per_frame: usize,
    pub upload_budget_ms: f64,
    /// Mesh tasks in flight at once (cores − 2, at most 16).
    pub max_in_flight: usize,
    /// Terrain chunks cast the headlight's shadow (as the tube did).
    pub cast_shadows: bool,
    pub budget: TerrainBudget,
    pub density: DensityParams,
    /// The ballast bed under the ties (applies to chunks built after the change: restart).
    pub ballast: BallastLook,
}

/// The budget the streaming is measured against (SPEC R9, user 2026-12-14: big rooms must
/// stream at speed on a much cheaper GPU). Breaches are logged (at most once per fps window)
/// and shown on F2.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerrainBudget {
    /// Triangles of terrain alive at once.
    pub live_tris_max: usize,
    /// The nearest unmeshed, needed chunk must stay at least this far ahead of the cart.
    pub frontier_min: f64,
    /// A chunk meshing longer than this (task time) is a breach.
    pub chunk_ms_max: f64,
    /// Main-thread upload time per frame.
    pub upload_ms_max: f64,
}

impl Default for TerrainBudget {
    fn default() -> Self {
        Self {
            live_tris_max: 500_000,
            frontier_min: 150.0,
            chunk_ms_max: 50.0,
            upload_ms_max: 4.0,
        }
    }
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
    /// Half-width of the flat top, metres (the ties are 0.65 + overhang; user 2026-12-16:
    /// 0.2 m past the tie ends).
    pub top_half_width: f64,
    /// Height of the top below the rail plane (the tie undersides are at −0.20), metres.
    pub top_below_rail: f64,
    /// Height of the shoulders' foot below the rail plane where no ground is probed (the
    /// greybox), and the deepest a probed foot goes, metres: past the lowest the lattice floor
    /// can sit (floor −0.46 ± 0.4 of cell quantisation), so the shoulders always enter rock.
    pub foot_below_rail: f64,
    /// Half-width of the bed's foot: a fixed line this far from the track centre on both
    /// sides, the foot on the probed ground there and the shoulder's slope following from its
    /// depth (user, 2026-12-17: "the same width on the floor"; 1.75 m until 2026-12-18, "less
    /// wide at the bottom"; 1.45 m until 2026-12-26).
    pub foot_half_width: f64,
    /// A dirt-coloured apron from the foot this far out, riding over the dirt's stair steps
    /// with a lip down into them at its rim (user, 2026-12-17: "the ballast has a sawtooth look
    /// because of the stair steps of the dirt"); 0 for none.
    pub apron_width: f64,
    /// Per-face brightness jitter (crushed stone).
    pub jitter: f32,
    /// Per-ring vertex displacement, metres, so the facets tilt and the silhouette breaks.
    pub vertex_jitter: f64,
    /// Loose stones per metre of track (both shoulders together).
    pub stones_per_m: f64,
    /// How far the top sinks over the taper into a pit lip, metres (past the floor).
    pub taper_drop: f64,
    /// How it ends on both sides (`--gravel`).
    pub edge: super::bed_edge::BedEdge,
}

impl Default for BallastLook {
    fn default() -> Self {
        Self {
            enabled: true,
            color: [0.36, 0.38, 0.43],
            top_half_width: 0.85,
            top_below_rail: 0.24,
            foot_below_rail: 0.48,
            foot_half_width: 1.31,
            apron_width: 0.0,
            jitter: 0.12,
            vertex_jitter: 0.03,
            stones_per_m: 2.0,
            taper_drop: 0.5,
            edge: super::bed_edge::chosen(),
        }
    }
}

impl Default for TerrainSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            show_tube: false,
            plan_ahead: 400.0,
            branch_lead: 200.0,
            free_behind: super::track::KEEP_BEHIND,
            cull_beyond: 210.0,
            chunks_per_frame: 3,
            // R10 item 20 (the user's brief hitches): 1.5 ms of uploads a frame, and no more
            // mesh tasks queued than the machine has cores to spare beside the main and render
            // threads.
            upload_budget_ms: 1.5,
            max_in_flight: std::thread::available_parallelism()
                .map_or(4, |n| n.get())
                .saturating_sub(2)
                .clamp(1, 16),
            cast_shadows: true,
            budget: TerrainBudget::default(),
            density: DensityParams::default(),
            ballast: BallastLook::default(),
        }
    }
}

/// Live numbers of the streaming, for the log, the F2 panel and the budget check. Window
/// counters reset every fps window (`devtools`).
#[derive(Debug, Clone, Default)]
pub struct TerrainStats {
    pub chunks_live: usize,
    pub tris_live: usize,
    pub in_flight: usize,
    pub waiting: usize,
    /// Live chunks waiting on an unresolved switch (past the branch lead) ...
    pub held: usize,
    /// ... and on an open leaf that could still carve them (far enough ahead to wait).
    pub unsettled: usize,
    pub pills: usize,
    pub plugs: usize,
    /// Arc length from the cart to the nearest chunk with no mesh up that is ready to mesh
    /// (∞ if none): the budget's frontier. A dirty chunk keeps its old mesh up and does not
    /// count.
    pub frontier: f64,
    /// Arc length from the cart to the nearest live chunk with no mesh up, ready, in flight or
    /// held (∞ if none): how far the rock is solid ahead, whatever the reason for a gap.
    pub solid_ahead: f64,
    /// Totals since the run started.
    pub meshed_total: usize,
    pub remeshed_total: usize,
    pub freed_total: usize,
    pub cached_total: usize,
    /// This window: chunks meshed, their task time, the worst task time, uploads on the main
    /// thread and the worst upload frame.
    pub win_meshed: usize,
    pub win_mesh_ms: f64,
    pub win_worst_ms: f64,
    pub win_upload_ms: f64,
    pub win_worst_upload_ms: f64,
    pub win_breaches: Vec<String>,
}

impl TerrainStats {
    pub fn reset_window(&mut self) {
        self.win_meshed = 0;
        self.win_mesh_ms = 0.0;
        self.win_worst_ms = 0.0;
        self.win_upload_ms = 0.0;
        self.win_worst_upload_ms = 0.0;
        self.win_breaches.clear();
    }

    pub fn mesh_ms_per_chunk(&self) -> f64 {
        self.win_mesh_ms / self.win_meshed.max(1) as f64
    }
}

/// One chunk the carve touches.
struct ChunkRec {
    /// `(segment, s_min, s_max, live)` of the pills touching it; `live` is false once the
    /// segment left the track (the pills still carve, the chunk stays until it is behind).
    touches: Vec<(SegmentId, f64, f64, bool)>,
    /// Has a mesh up (or is known to be empty).
    meshed: bool,
    in_flight: bool,
    /// Needs (re)meshing: never meshed, or the field changed under it since.
    needs_mesh: bool,
    entity: Option<Entity>,
    tris: usize,
    /// Flat-shaded vertex positions relative to the chunk origin (the crash colliders).
    positions: Option<Arc<Vec<[f32; 3]>>>,
}

impl ChunkRec {
    fn new() -> Self {
        Self {
            touches: Vec::new(),
            meshed: false,
            in_flight: false,
            needs_mesh: true,
            entity: None,
            tris: 0,
            positions: None,
        }
    }

    /// A mesh of the rock as it is now is started, or taken from the cache: only this clears
    /// the mark for another go.
    fn mesh_begun(&mut self) {
        self.needs_mesh = false;
    }

    /// A mesh is finished. If the rock has changed since it was begun (`stale`) the chunk
    /// goes again; a mark set in the meantime stays. (The wall of rock across the track, user
    /// 2026-12-21: the landing mesh wiped that mark, so the tunnel laid meanwhile was never
    /// opened.)
    fn mesh_landed(&mut self, stale: bool) {
        self.in_flight = false;
        self.needs_mesh |= stale;
    }

    /// The arc length at which the cart first needs this chunk, over the live touches that
    /// are reachable before an unresolved choice, if any.
    fn needed_s(&self, gate: &HashMap<SegmentId, f64>, branch_lead: f64) -> Option<f64> {
        self.touches
            .iter()
            .filter(|(seg, s_min, _, live)| {
                *live && *s_min <= gate.get(seg).copied().unwrap_or(f64::INFINITY) + branch_lead
            })
            .map(|(_, s_min, _, _)| *s_min)
            .fold(None, |acc: Option<f64>, s| {
                Some(acc.map_or(s, |a| a.min(s)))
            })
    }

    /// The first arc length of any live touch.
    fn first_live_s(&self) -> Option<f64> {
        self.touches
            .iter()
            .filter(|t| t.3)
            .map(|t| t.1)
            .fold(None, |acc: Option<f64>, s| {
                Some(acc.map_or(s, |a| a.min(s)))
            })
    }

    fn has_live_touch(&self) -> bool {
        self.touches.iter().any(|t| t.3)
    }

    fn last_s(&self) -> f64 {
        self.touches
            .iter()
            .map(|t| t.2)
            .fold(f64::NEG_INFINITY, f64::max)
    }
}

/// A meshed chunk kept after it was freed (or still up), keyed by its position and the hash
/// of the pills and plugs that shaped it, so a Retry on the same seed, or a remesh back to a
/// previous state, uploads without meshing.
struct CachedChunk {
    mesh: Option<Handle<Mesh>>,
    positions: Option<Arc<Vec<[f32; 3]>>>,
    tris: usize,
}

const MESH_CACHE_MAX: usize = 150;

/// A chunk being meshed: where, the cache key of the rock it was begun from, and the task,
/// which gives the mesh and the milliseconds it took.
type PendingMesh = (ChunkCoord, u64, Task<(ChunkMesh, f64)>);

#[derive(Resource, Default)]
pub struct TerrainState {
    pub field: Option<Arc<DensityField>>,
    /// `(seed, settings hash)` the field was built for.
    built_for: Option<(u64, u64)>,
    /// Set once the current run's terrain has been started (cleared by a restart or a rebuild).
    started: bool,
    recs: HashMap<ChunkCoord, ChunkRec>,
    /// Segments the field holds, with the arc length their rails ended at when last seen.
    known: HashMap<SegmentId, f64>,
    /// Stub segments plugged so far.
    plugged: HashSet<SegmentId>,
    /// Chunks that are up or known empty (the tube-hiding test); never shrinks within a run.
    uploaded: HashSet<ChunkCoord>,
    pending: Vec<PendingMesh>,
    /// The nearest unresolved frog on each live segment's ancestry (∞ if none), and the open
    /// leaf ends, refreshed every fixed step the track changed.
    gate: HashMap<SegmentId, f64>,
    leaves: Vec<LeafEnd>,
    cache: HashMap<(ChunkCoord, u64), CachedChunk>,
    cache_order: VecDeque<(ChunkCoord, u64)>,
    pub stats: TerrainStats,
    /// Breach kinds reported in the current fps window.
    breach_reported: HashSet<&'static str>,
}

impl TerrainState {
    /// A restart: the track is rebuilt, so the terrain is started again (the mesh cache
    /// keeps the start's chunks when the seed and the settings are the same).
    pub fn on_restart(&mut self) {
        self.started = false;
    }

    /// Throw the field away: the next fixed step rebuilds it from the current track.
    pub fn rebuild(&mut self) {
        self.started = false;
        self.built_for = None;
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

    /// The meshed rock around these track points for the crash colliders (`derail.rs`): each
    /// chunk's world origin, the grid rotation and its triangle positions relative to the
    /// origin; plus how many needed chunks there are not up yet (the tube stands in).
    pub fn rock_near(&self, points: impl IntoIterator<Item = DVec3>) -> (Vec<RockChunk>, usize) {
        let Some(field) = self.field.as_ref() else {
            return (Vec::new(), 0);
        };
        let mut out = Vec::new();
        let mut missing = 0;
        for c in field.chunks_near(points) {
            match self.recs.get(&c) {
                Some(rec) if rec.meshed => {
                    if let Some(p) = &rec.positions {
                        out.push((
                            field.to_world(c.origin(field.params.cell_size)),
                            field.grid_rotation(),
                            Arc::clone(p),
                        ));
                    }
                }
                Some(rec) if rec.touches.iter().any(|t| t.3) => missing += 1,
                _ => {}
            }
        }
        (out, missing)
    }

    fn clear(&mut self, commands: &mut Commands) {
        for (_, rec) in self.recs.drain() {
            if let Some(e) = rec.entity {
                commands.entity(e).despawn();
            }
        }
        self.known.clear();
        self.plugged.clear();
        self.uploaded.clear();
        // Dropping a task cancels it.
        self.pending.clear();
        self.gate.clear();
        self.leaves.clear();
        self.field = None;
        self.built_for = None;
        self.stats = TerrainStats::default();
        self.breach_reported.clear();
    }

    /// The field, mutable: copies it if mesh tasks still hold the previous version.
    fn field_mut(&mut self) -> Option<&mut DensityField> {
        self.field.as_mut().map(Arc::make_mut)
    }
}

fn cache_insert(
    cache: &mut HashMap<(ChunkCoord, u64), CachedChunk>,
    order: &mut VecDeque<(ChunkCoord, u64)>,
    key: (ChunkCoord, u64),
    entry: CachedChunk,
) {
    if cache.insert(key, entry).is_none() {
        order.push_back(key);
    }
    while order.len() > MESH_CACHE_MAX {
        if let Some(old) = order.pop_front() {
            cache.remove(&old);
        }
    }
}

/// A meshed chunk for the crash colliders: its world origin, the grid rotation and its
/// triangle positions relative to the origin.
pub type RockChunk = (DVec3, DQuat, Arc<Vec<[f32; 3]>>);

/// Marker on a terrain chunk entity.
#[derive(Component)]
pub struct TerrainChunk(#[allow(dead_code)] pub ChunkCoord);

/// Marker on a greybox tube mesh: the terrain chunks it waits for before hiding (`None`: it
/// never hides), and whether it has hidden once (it then stays hidden: the rock behind the
/// cart is freed before the tube is).
#[derive(Component)]
pub struct TubeMesh {
    pub needs: Option<Vec<ChunkCoord>>,
    pub hidden_once: bool,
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
        settings.plan_ahead = m;
    }
    if let Some(c) = cli.cell {
        settings.density.cell_size = c;
    }
    if let Some(m) = cli.cull_beyond {
        settings.cull_beyond = m as f32;
    }
}

/// Pills of segments whose rails end this far behind the cart are forgotten.
pub const FORGET_BEHIND: f64 = 1000.0;

/// The streaming step (fixed, after the track is maintained): keep the plan extended, add
/// new segments to the field, note truncations and discards, plug cut stubs, refresh the
/// gates and leaves, free what is behind, forget what is far behind.
fn stream_terrain(
    settings: Res<TerrainSettings>,
    mut state: ResMut<TerrainState>,
    mut track: ResMut<TrackState>,
    sim: Res<CartSim>,
    seed: Res<RunSeed>,
    mut costs: ResMut<super::devtools::FrameCosts>,
    mut commands: Commands,
) {
    let _cost = super::devtools::CostTimer::new(&mut costs.field_ms);
    if !settings.enabled || track.track.is_empty() {
        return;
    }
    let s_cart = sim.cur.s;
    if !state.started {
        state.started = true;
        let space = track.planner.space().params;
        let key = (
            seed.0,
            settings.density.hash() ^ space.hash().rotate_left(17),
        );
        let same = state.built_for == Some(key);
        state.clear(&mut commands);
        if !same {
            state.cache.clear();
            state.cache_order.clear();
        }
        state.field = Some(Arc::new(DensityField::with_space(
            seed.0,
            settings.density,
            space,
        )));
        state.built_for = Some(key);
        info!(
            "terrain: streaming from s = {s_cart:.0} m, plan {:.0} m ahead, branch lead {:.0} m, cells {} m, cull beyond {:.0} m{}",
            settings.plan_ahead,
            settings.branch_lead,
            settings.density.cell_size,
            settings.cull_beyond,
            if same && !state.cache.is_empty() {
                format!(", {} chunk(s) cached from the last run", state.cache.len())
            } else {
                String::new()
            }
        );
    }
    // Keep the plan extended (capped at the first open frog's horizon, so the mine is the one
    // the horizon rule would produce; tested in the gen crate).
    {
        let goal = s_cart + settings.plan_ahead;
        let t0 = Instant::now();
        let TrackState {
            track: tr, planner, ..
        } = &mut *track;
        let added = planner.extend_ahead(tr, goal);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        if ms > 5.0 {
            warn!(
                "terrain: extending the plan to {goal:.0} m took {ms:.1} ms ({} segment(s))",
                added.len()
            );
        }
        track.queue_segments(&added);
    }
    if state.field.is_none() {
        return;
    }
    // Segments: gone, truncated, new.
    let mut changed = false;
    let present: HashMap<SegmentId, f64> = track
        .track
        .drawn_segments()
        .map(|seg| (seg.id, seg.s_end()))
        .collect();
    let gone: Vec<SegmentId> = state
        .known
        .keys()
        .filter(|id| !present.contains_key(id))
        .copied()
        .collect();
    for id in gone {
        state.known.remove(&id);
        if let Some(f) = state.field_mut() {
            f.carve.discard_segment(id);
        }
        for rec in state.recs.values_mut() {
            for t in rec.touches.iter_mut().filter(|t| t.0 == id) {
                t.3 = false;
            }
        }
        changed = true;
    }
    let truncated: Vec<(SegmentId, f64)> = present
        .iter()
        .filter(|(id, end)| state.known.get(id).is_some_and(|k| **end < k - 1e-6))
        .map(|(id, end)| (*id, *end))
        .collect();
    for (id, end) in truncated {
        state.known.insert(id, end);
        if let Some(f) = state.field_mut() {
            f.carve.truncate_segment(id, end);
        }
        let mut dirtied = 0;
        for rec in state.recs.values_mut() {
            let mut cut = false;
            for t in rec.touches.iter_mut().filter(|t| t.0 == id) {
                if t.1 > end {
                    t.3 = false;
                    cut = true;
                } else if t.2 > end {
                    t.2 = end;
                    cut = true;
                }
            }
            // A meshed chunk the cut pills carved is remeshed if the cart can still reach
            // it; one nobody can reach keeps its mesh (a tunnel sealed inside the rock).
            if cut && (rec.meshed || rec.in_flight) && !rec.needs_mesh && rec.has_live_touch() {
                rec.needs_mesh = true;
                dirtied += 1;
            }
        }
        if dirtied > 0 {
            info!("terrain: segment truncated at s = {end:.0} m; {dirtied} chunk(s) remeshed");
        }
        changed = true;
    }
    let fresh: Vec<SegmentId> = track
        .track
        .drawn_segments()
        .filter(|seg| !state.known.contains_key(&seg.id))
        .map(|seg| seg.id)
        .collect();
    for id in fresh {
        let Some(seg) = track.track.segment_by_id(id) else {
            continue;
        };
        state.known.insert(id, seg.s_end());
        let touched = match state.field_mut() {
            Some(f) => f.add_segment(seg),
            None => Vec::new(),
        };
        let mut dirtied = 0;
        for (c, s_min, s_max) in touched {
            let rec = state.recs.entry(c).or_insert_with(ChunkRec::new);
            rec.touches.push((id, s_min, s_max, true));
            if (rec.meshed || rec.in_flight) && !rec.needs_mesh {
                rec.needs_mesh = true;
                dirtied += 1;
            }
        }
        if dirtied > 0 {
            info!(
                "terrain: segment {} ({}, {:.0}–{:.0} m) reaches {dirtied} meshed chunk(s): remeshing",
                seg.info.index,
                seg.piece.name(),
                seg.s_start(),
                seg.s_end()
            );
        }
        changed = true;
    }
    // Plugs for cut stubs (§6.1).
    let stubs: Vec<SegmentId> = track
        .track
        .segments()
        .filter(|seg| seg.stub && seg.ends_dead() && !state.plugged.contains(&seg.id))
        .map(|seg| seg.id)
        .collect();
    for id in stubs {
        state.plugged.insert(id);
        let Some(seg) = track.track.segment_by_id(id) else {
            continue;
        };
        let touched = match state.field_mut() {
            Some(f) => f.add_plug(seg),
            None => Vec::new(),
        };
        let mut dirtied = 0;
        for c in touched {
            let rec = state.recs.entry(c).or_insert_with(ChunkRec::new);
            // The plug's chunk is needed where the stub ends, whoever else touches it.
            if !rec.touches.iter().any(|t| t.0 == id) {
                rec.touches.push((id, seg.s_end(), seg.s_end(), true));
            }
            if (rec.meshed || rec.in_flight) && !rec.needs_mesh {
                rec.needs_mesh = true;
                dirtied += 1;
            }
        }
        info!(
            "terrain: stub {} plugged at s = {:.0} m; {dirtied} chunk(s) remeshed",
            seg.info.index,
            seg.s_end()
        );
        changed = true;
    }
    if changed || state.gate.is_empty() {
        state.gate = gates(&track.track);
        state.leaves = leaf_ends(&track.track);
    }

    // Free chunks wholly behind the cart.
    let limit = s_cart - settings.free_behind;
    let freed: Vec<ChunkCoord> = state
        .recs
        .iter()
        .filter(|(_, rec)| rec.last_s() < limit)
        .map(|(c, _)| *c)
        .collect();
    for c in freed {
        if let Some(rec) = state.recs.remove(&c) {
            if let Some(e) = rec.entity {
                commands.entity(e).despawn();
            }
            state.pending.retain(|(q, ..)| *q != c);
            state.stats.freed_total += 1;
        }
    }
    // Forget the pills of segments a kilometre behind (memory stays flat; nothing that far
    // back can be meshed again).
    // Asked read-only first: taking the field mutably copies it while mesh tasks hold it (R10
    // item 20: that copy, 3-4 ms, ran every fixed step while chunks were meshing).
    let forget = s_cart - FORGET_BEHIND;
    let due = state
        .field
        .as_ref()
        .is_some_and(|f| f.carve.has_before(forget));
    if due {
        if let Some(f) = state.field_mut() {
            let gone = f.carve.forget_before(forget);
            debug!("terrain: forgot the pills of {} segment(s)", gone.len());
        }
    }
    let counts = state
        .field
        .as_ref()
        .map(|f| (f.carve.pill_count(), f.carve.plugs.len()));
    if let Some((pills, plugs)) = counts {
        state.stats.pills = pills;
        state.stats.plugs = plugs;
    }
}

/// For every segment, the frog arc length of the nearest unresolved switch on its ancestry
/// (itself included), if any: its chunks past `branch_lead` beyond that frog wait.
fn gates(track: &Track) -> HashMap<SegmentId, f64> {
    let mut root_gate: HashMap<SegmentId, f64> = HashMap::new();
    for sw in track.switches() {
        for (_, id) in sw.routes() {
            root_gate.insert(id, sw.frog_s);
        }
    }
    let mut out = HashMap::new();
    for seg in track.segments() {
        let mut gate = f64::INFINITY;
        let mut cur = Some(seg.id);
        let mut hops = 0;
        while let Some(id) = cur {
            if let Some(g) = root_gate.get(&id) {
                gate = gate.min(*g);
            }
            cur = track.segment_by_id(id).and_then(|s| s.parent);
            hops += 1;
            if hops > 64 {
                break;
            }
        }
        out.insert(seg.id, gate);
    }
    out
}

/// Keep the task pool fed in need order, upload finished chunks within the frame's budget,
/// and keep the stats and the budget check.
#[allow(clippy::too_many_arguments)]
fn poll_chunks(
    settings: Res<TerrainSettings>,
    mut state: ResMut<TerrainState>,
    material: Res<TerrainMaterial>,
    offset: Res<WorldOffset>,
    sim: Res<CartSim>,
    track: Res<TrackState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut costs: ResMut<super::devtools::FrameCosts>,
    mut commands: Commands,
) {
    let costs = &mut *costs;
    let _cost = super::devtools::CostTimer::new(&mut costs.upload_ms);
    let Some(field) = state.field.clone() else {
        return;
    };
    let s_cart = sim.cur.s;
    let cart_pos = track.track.segment_at(s_cart).map(|sg| sg.eval(s_cart).pos);
    let cell = field.params.cell_size;
    let TerrainState {
        recs,
        gate,
        leaves,
        pending,
        stats,
        cache,
        cache_order,
        uploaded: uploaded_set,
        ..
    } = &mut *state;
    // Schedule: the needed chunks not yet meshed, nearest need first; unsettled ones (an open
    // leaf could still carve them) wait.
    let mut ready: Vec<(f64, ChunkCoord)> = Vec::new();
    let mut held = 0;
    let mut unsettled = 0;
    let mut frontier = f64::INFINITY;
    let mut solid = f64::INFINITY;
    for (c, rec) in recs.iter() {
        if !rec.meshed {
            if let Some(s) = rec.first_live_s() {
                solid = solid.min(s);
            }
        }
        if !rec.needs_mesh || rec.in_flight {
            continue;
        }
        // An unsettled chunk (an open leaf could still carve it) waits, unless the cart is
        // about to see it: then it is meshed now, and remeshed if the leaf grows into it
        // (R10 fix, user's note 6 of 2026-12-17: a hall's far wall sat near the end of a
        // branch the planner had not grown yet, and was held until the cart had passed).
        // "About to see it" is also plain distance: in a helix's hall the planned track ends
        // right under the cart, hundreds of metres ahead by arc length, and the rock around
        // the lower coils was held (user, 2026-12-18: "gray tube and possible hole in the
        // world?"; seed 5769921899003309763 at 3345 m: the leaf 71 m away, 42 chunks within
        // 150 m held).
        let near = |c: &ChunkCoord| {
            cart_pos
                .is_some_and(|p| field.chunk_centre(*c).distance(p) < settings.budget.frontier_min)
        };
        match rec.needed_s(gate, settings.branch_lead) {
            Some(s)
                if s - s_cart < settings.budget.frontier_min
                    || near(c)
                    || field.chunk_is_settled(*c, leaves) =>
            {
                if !rec.meshed {
                    frontier = frontier.min(s);
                }
                ready.push((s, *c));
            }
            Some(_) => unsettled += 1,
            // Rock only a discarded or cut branch carved is never needed by arc length, but
            // its tunnel can open into a hall the cart is in: the user's "hole in the floor"
            // notes of 2026-12-18 (seed 16451432316375423808 at 979 m: 12 such chunks 59 to
            // 84 m from the cart, the dead branch's tunnel mouth in the hall's wall showing
            // the void). Near the cart it is meshed like any other, after the track's own.
            None if near(c) => {
                let d = cart_pos.map_or(0.0, |p| field.chunk_centre(*c).distance(p));
                ready.push((s_cart + settings.budget.frontier_min + d, *c));
            }
            None if rec.has_live_touch() => held += 1,
            None => {}
        }
    }
    ready.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    stats.waiting = ready.len();
    stats.held = held;
    stats.unsettled = unsettled;
    stats.frontier = (frontier - s_cart).max(0.0);
    stats.solid_ahead = (solid - s_cart).max(0.0);
    let frame_start = Instant::now();
    let mut uploaded = 0usize;
    let mut i = 0;
    while pending.len() < settings.max_in_flight.max(1) && i < ready.len() {
        let coord = ready[i].1;
        i += 1;
        let rec = recs.get_mut(&coord).unwrap();
        // The cache: the same pills and plugs shaped this chunk before.
        let key = (coord, field.chunk_field(coord).candidate_key());
        if let Some(hit) = cache.get(&key) {
            if uploaded < settings.chunks_per_frame.max(1) {
                let t0 = Instant::now();
                rec.mesh_begun();
                place_chunk(
                    rec,
                    coord,
                    hit.mesh.clone(),
                    hit.positions.clone(),
                    hit.tris,
                    &field,
                    &offset,
                    &settings,
                    &material,
                    &mut commands,
                );
                uploaded_set.insert(coord);
                stats.cached_total += 1;
                stats.win_upload_ms += t0.elapsed().as_secs_f64() * 1e3;
                uploaded += 1;
            }
            continue;
        }
        rec.in_flight = true;
        rec.mesh_begun();
        let f = Arc::clone(&field);
        let task = AsyncComputeTaskPool::get().spawn(async move {
            let t0 = Instant::now();
            let m = mesh_chunk_styled(&f.chunk_field(coord), coord, cell, f.params.mesh_style);
            (m, t0.elapsed().as_secs_f64() * 1e3)
        });
        pending.push((coord, key.1, task));
    }
    // Uploads.
    let mut k = 0;
    while k < pending.len() {
        if uploaded >= settings.chunks_per_frame.max(1)
            || frame_start.elapsed().as_secs_f64() * 1e3 > settings.upload_budget_ms
        {
            break;
        }
        let Some((chunk, ms)) = block_on(poll_once(&mut pending[k].2)) else {
            k += 1;
            continue;
        };
        let (coord, begun_from, _) = pending.swap_remove(k);
        let t0 = Instant::now();
        stats.win_meshed += 1;
        stats.win_mesh_ms += ms;
        stats.win_worst_ms = stats.win_worst_ms.max(ms);
        let Some(rec) = recs.get_mut(&coord) else {
            // Freed while meshing.
            continue;
        };
        rec.mesh_landed(field.chunk_field(coord).candidate_key() != begun_from);
        if rec.meshed {
            stats.remeshed_total += 1;
        } else {
            stats.meshed_total += 1;
        }
        let tris = chunk.triangles();
        let (mesh, positions) = if chunk.is_empty() {
            (None, None)
        } else {
            (
                Some(meshes.add(to_bevy_mesh(&chunk))),
                Some(Arc::new(chunk.positions)),
            )
        };
        place_chunk(
            rec,
            coord,
            mesh.clone(),
            positions.clone(),
            tris,
            &field,
            &offset,
            &settings,
            &material,
            &mut commands,
        );
        uploaded_set.insert(coord);
        cache_insert(
            cache,
            cache_order,
            // Under the rock it shows, not the rock of now.
            (coord, begun_from),
            CachedChunk {
                mesh,
                positions,
                tris,
            },
        );
        let up_ms = t0.elapsed().as_secs_f64() * 1e3;
        stats.win_upload_ms += up_ms;
        stats.win_worst_upload_ms = stats.win_worst_upload_ms.max(up_ms);
        uploaded += 1;
    }
    stats.in_flight = pending.len();
    costs.terrain_chunks += uploaded as u32;
    stats.chunks_live = recs.values().filter(|r| r.entity.is_some()).count();
    stats.tris_live = recs
        .values()
        .filter(|r| r.entity.is_some())
        .map(|r| r.tris)
        .sum();
    check_budget(&settings, &mut state);
}

/// Put a chunk's mesh up (spawning the entity the first time, swapping the mesh on a remesh)
/// or note it empty.
#[allow(clippy::too_many_arguments)]
fn place_chunk(
    rec: &mut ChunkRec,
    coord: ChunkCoord,
    mesh: Option<Handle<Mesh>>,
    positions: Option<Arc<Vec<[f32; 3]>>>,
    tris: usize,
    field: &DensityField,
    offset: &WorldOffset,
    settings: &TerrainSettings,
    material: &TerrainMaterial,
    commands: &mut Commands,
) {
    rec.meshed = true;
    rec.tris = tris;
    rec.positions = positions;
    match (mesh, rec.entity) {
        (None, Some(e)) => {
            commands.entity(e).despawn();
            rec.entity = None;
        }
        (None, None) => {}
        (Some(h), Some(e)) => {
            commands.entity(e).insert(Mesh3d(h));
        }
        (Some(h), None) => {
            let cell = field.params.cell_size;
            let mut e = commands.spawn((
                Name::new(format!("Terrain {:?}", coord)),
                TerrainChunk(coord),
                Rebase,
                Mesh3d(h),
                MeshMaterial3d(material.0.clone()),
                Transform {
                    translation: offset.render(field.to_world(coord.origin(cell))),
                    rotation: field.grid_rotation().as_quat(),
                    ..default()
                },
            ));
            if !settings.cast_shadows {
                e.insert(bevy::light::NotShadowCaster);
            }
            if settings.cull_beyond > 0.0 {
                let far = settings.cull_beyond;
                e.insert(VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: far..far + 20.0,
                    use_aabb: true,
                });
            }
            rec.entity = Some(e.id());
        }
    }
}

/// Compare the live numbers to the budget; log a breach once per fps window.
fn check_budget(settings: &TerrainSettings, state: &mut TerrainState) {
    let b = settings.budget;
    let st = &state.stats;
    let mut breaches: Vec<(&'static str, String)> = Vec::new();
    if st.tris_live > b.live_tris_max {
        breaches.push((
            "tris",
            format!("{} live triangles > {}", st.tris_live, b.live_tris_max),
        ));
    }
    if st.frontier.is_finite() && st.frontier < b.frontier_min && st.waiting > 0 {
        breaches.push((
            "frontier",
            format!(
                "meshed frontier {:.0} m ahead < {:.0} m ({} waiting, {} in flight)",
                st.frontier, b.frontier_min, st.waiting, st.in_flight
            ),
        ));
    }
    if st.win_worst_ms > b.chunk_ms_max {
        breaches.push((
            "chunk",
            format!(
                "a chunk took {:.1} ms to mesh > {:.0} ms",
                st.win_worst_ms, b.chunk_ms_max
            ),
        ));
    }
    if st.win_worst_upload_ms > b.upload_ms_max {
        breaches.push((
            "upload",
            format!(
                "uploads took {:.1} ms in one frame > {:.0} ms",
                st.win_worst_upload_ms, b.upload_ms_max
            ),
        ));
    }
    for (key, text) in breaches {
        if state.breach_reported.insert(key) {
            warn!("terrain budget: {text}");
            state.stats.win_breaches.push(text);
        }
    }
}

/// Start of a new fps window (`devtools`): reset the window counters and the breach latch.
pub fn new_window(state: &mut TerrainState) {
    state.stats.reset_window();
    state.breach_reported.clear();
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

/// Hide each tube chunk once every terrain chunk it waits for is up (and keep it hidden);
/// show it again on F6 or when the terrain is off.
fn hide_covered_tubes(
    settings: Res<TerrainSettings>,
    state: Res<TerrainState>,
    mut tubes: Query<(&mut TubeMesh, &mut Visibility)>,
) {
    for (mut tube, mut vis) in &mut tubes {
        if !tube.hidden_once
            && tube
                .needs
                .as_ref()
                .is_some_and(|needs| needs.iter().all(|c| state.uploaded.contains(c)))
        {
            tube.hidden_once = true;
        }
        let hide = settings.enabled && !settings.show_tube && tube.hidden_once;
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

    /// Gates: segments past an unresolved frog are gated by it, the trunk is not.
    #[test]
    fn gates_follow_unresolved_switches() {
        let mut track = Track::new();
        let mut planner = Planner::new(1, PlanParams::default());
        planner.extend_to(&mut track, 900.0);
        let sw = *track
            .next_switch()
            .expect("seed 1 has a switch within 900 m");
        let g = gates(&track);
        let trunk = track.segment_by_id(sw.trunk).unwrap();
        assert_eq!(g[&trunk.id], f64::INFINITY);
        for (_, root) in sw.routes() {
            assert_eq!(g[&root], sw.frog_s);
            for seg in track.segments().filter(|s| s.parent == Some(root)) {
                assert!(g[&seg.id] <= sw.frog_s);
            }
        }
    }

    /// The wall of rock across the track (user, 2026-12-21): a chunk is being meshed when a
    /// new piece of track digs into it. The old mesh lands, and the chunk is meshed again with
    /// the new tunnel in it, not left as it was and not fetched back from the cache.
    #[test]
    fn track_laid_while_a_chunk_is_meshed_is_dug_out_of_it() {
        let mut whole = Track::new();
        Planner::new(1, PlanParams::default()).plan_to(&mut whole, 300.0);
        let segs: Vec<_> = whole.segments().collect();
        let (last, first) = segs.split_last().unwrap();
        let mut before = Track::new();
        for seg in first {
            before.push((*seg).clone());
        }
        let old = DensityField::new(&before, 1, DensityParams::default());
        let mut new = old.clone();
        let touched = new.add_segment(last);
        let mesh = |f: &DensityField, c| {
            mesh_chunk_styled(
                &f.chunk_field(c),
                c,
                f.params.cell_size,
                f.params.mesh_style,
            )
        };
        // A chunk both tracks dig into, so it shows rock before and other rock after.
        let (c, s_min, s_max) = *touched
            .iter()
            .find(|(c, ..)| {
                let (was, is) = (mesh(&old, *c).positions, mesh(&new, *c).positions);
                !was.is_empty() && !is.is_empty() && was != is
            })
            .expect("the last piece reaches a chunk of the one before");
        let (stale, want) = (mesh(&old, c), mesh(&new, c).positions);

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .insert_resource(TerrainSettings::default())
            .insert_resource(TerrainMaterial(Handle::default()))
            .init_resource::<WorldOffset>()
            .init_resource::<CartSim>()
            .init_resource::<super::super::devtools::FrameCosts>()
            .insert_resource(TrackState::new(1, PlanParams::default()))
            .add_systems(Update, poll_chunks);
        let mut state = TerrainState::default();
        let mut rec = ChunkRec::new();
        rec.touches.push((last.id, s_min, s_max, true));
        // The old mesh is under way, and the new piece has marked the chunk for another go.
        rec.in_flight = true;
        rec.needs_mesh = true;
        let begun_from = old.chunk_field(c).candidate_key();
        let task = AsyncComputeTaskPool::get().spawn(async move { (stale, 1.0) });
        state.recs.insert(c, rec);
        state.pending.push((c, begun_from, task));
        state.field = Some(Arc::new(new));
        app.insert_resource(state);

        let mut landed = 0;
        for _ in 0..2000 {
            app.update();
            let state = app.world().resource::<TerrainState>();
            let rec = &state.recs[&c];
            landed = state.stats.meshed_total + state.stats.remeshed_total;
            if landed > 0 && !rec.in_flight && !rec.needs_mesh {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let state = app.world().resource::<TerrainState>();
        assert_eq!(landed, 2, "the old mesh, then the new one");
        let up = state.recs[&c].positions.as_ref().unwrap();
        assert!(**up == want, "the chunk shows the rock of before");
    }

    /// A chunk record is needed at the first arc length of a reachable live touch; touches
    /// on an unresolved branch beyond the lead, and dead touches, do not count; the record
    /// is freeable once every touch, live or not, is behind.
    #[test]
    fn chunk_need_and_free_rules() {
        let a = SegmentId(1);
        let b = SegmentId(2);
        let mut gate = HashMap::new();
        gate.insert(a, f64::INFINITY);
        gate.insert(b, 300.0);
        let mut rec = ChunkRec::new();
        rec.touches.push((b, 560.0, 580.0, true));
        assert_eq!(
            rec.needed_s(&gate, 200.0),
            None,
            "held past the frog + lead"
        );
        rec.touches.push((a, 420.0, 440.0, true));
        assert_eq!(rec.needed_s(&gate, 200.0), Some(420.0));
        rec.touches[1].3 = false;
        assert_eq!(rec.needed_s(&gate, 200.0), None);
        assert_eq!(rec.last_s(), 580.0);
    }
}
