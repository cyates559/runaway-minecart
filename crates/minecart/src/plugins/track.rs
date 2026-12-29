//! Track state and rendering: runs the seeded planner at segment-entry events (SPEC §5.3),
//! resolves switches from the lean at the frog (SPEC §5.4, R5), drops the track behind the
//! cart, and spawns one entity (rails, ties, greybox tube, lamps, dressing) per segment. At a
//! fork the branches' tubes are merged into one widening cave. Hazards (R6) are drawn from the
//! planner's records: a one-sided gap is a rail that stops (ties going missing before it, only
//! the kept rail's half-ties inside it), a full gap is a lip where both rails end over a pit in
//! the floor, and a Trap branch has sagging rails, ties askew, loose rocks, no lamps and a
//! rubble pile closing its end.

use bevy::prelude::*;
use glam::DVec3;
use minecart_gen::track::{
    NodeKind, Piece, PlanParams, Planner, Resolution, Route, Sample, Segment, SegmentId,
    SegmentInfo, Show, Switch, Track,
};
use std::collections::{HashMap, VecDeque};

use super::cart::CartSim;
use super::hazard_dress::{
    chunk_props, is_trap, pit_depth, tie_state, trap_rail_offset, wall_s, TieState,
};
use super::input::InputSet;
use super::lighting::{LAMP_COLOR, LAMP_HEIGHT, LAMP_INTENSITY, LAMP_RANGE, LAMP_SPACING};
use super::meshes::{flat_material, jitter, jittered_grey, FlatMesh};
use super::terrain::{TerrainState, TubeMesh};
use super::world::{Rebase, WorldOffset};
use crate::RunSeed;
use minecart_gen::density::{BedJoints, DensityField};
use minecart_gen::halls::Opens;
use minecart_gen::track::{HazardKind, Side};

pub struct TrackPlugin;

impl Plugin for TrackPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlanSettings>()
            .init_resource::<SwitchFlash>()
            .init_resource::<BuildStats>()
            .add_systems(Startup, (setup_materials, init_track))
            .add_systems(FixedUpdate, maintain_track.in_set(TrackSet).after(InputSet))
            // (A place of the new mine draws its own track.)
            .add_systems(
                Update,
                build_pending_chunks.run_if(not(resource_exists::<super::place::Place>)),
            );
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
pub(super) struct Chunk {
    seg: SegmentId,
    pub(super) first: usize,
    pub(super) last: usize,
    pub(super) index: usize,
}

pub(super) fn chunks_of(seg: &Segment) -> Vec<Chunk> {
    if seg.show == Show::Ridden {
        return Vec::new();
    }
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
/// Odd, so a ring point sits exactly on top: the two tubes of a fork share it where they
/// coincide at the frog (see `merge_ring`).
const TUBE_ARC_POINTS: usize = 13;
/// A switch's **inner** rails (a rail with a sibling route on its side) start once their
/// centrelines are this far apart (before that they would sit inside the sibling's rail): the
/// gap at the points, the same for the default route as for the others (user, 2026-12-15: the
/// rails do not tell the default). The outer rails run through the node unbroken, so the
/// gauge visibly widens from the node. The default route's ties reach across to the other
/// branches' rails while they are closer than `TIE_SHARE_SEP` (switch timbers).
/// As wide as the thickest flange of the F2 panel needs (`wheels_tests`).
pub const RAIL_SPLIT_SEP: f64 = 0.145;
const TIE_SHARE_SEP: f64 = 1.6;
/// Tracks of a sheet nearer to each other than this lie on one long tie: any nearer and their
/// own would touch.
const SHEET_TIE_LINK: f64 = 2.0 * TIE_HALF_WIDTH + 0.05;
const CHOICE_REACH_STEPS: f64 = 3.0;
const CHOICE_REACH_MIN: f64 = 0.5;
/// Where the choice at `sw` is made: the switch node itself, the moment the gauge starts to
/// widen (user, 2026-12-15: "as soon as the gauge is starting to widen we follow the outer
/// rail represented by our choice or lack thereof"; the outer rails run through the node
/// unbroken, so that is where the routes visibly part). R6 had put it 5–8 m on, where the
/// rails were drawn parting; the window before it rode the mean of the branches, which the
/// user felt as the cart "going with the turn" and hitching back.
pub fn decision_s(_track: &Track, sw: &Switch) -> f64 {
    sw.frog_s
}
/// How long the HUD shows which branch was taken, seconds of run time.
pub const FLASH_SECS: f64 = 2.5;
/// Track meshes are only built this far ahead of the cart (the fog hides 180 m; the planner
/// keeps ≥ 250 m per open branch, which with four open leaves is a lot of geometry to light and
/// shadow for nothing). `--mesh-ahead` overrides.
pub const MESH_AHEAD: f64 = 260.0;

/// Cart gauge half-width `b` (SPEC §16).
pub const GAUGE_HALF: f64 = minecart_gen::timber::GAUGE_HALF;
const RAIL_HALF_WIDTH: f64 = 0.035;
pub const RAIL_HEIGHT: f64 = minecart_gen::timber::RAIL_HEIGHT;
pub const RAIL_STEP: usize = 2; // samples per extrusion ring = 0.5 m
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
pub const RAIL_WOBBLE_X: f64 = 0.004;
const RAIL_NICK_CHANCE: f32 = 0.05;
const RAIL_NICK_DEPTH: f64 = 0.012;
const STEEL_JITTER: f32 = 0.05;
/// Rail I-profile (metres from the rail centre line): head width / height, web width, foot
/// width / height. Total height is `RAIL_HEIGHT`; the head top is the rail plane.
pub const RAIL_HEAD_W: f64 = 0.066;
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
pub const TIE_THICKNESS: f64 = minecart_gen::timber::TIE_THICKNESS;

/// Mesh-build cost since the last fps window (dev diagnostics): chunks built and their total
/// wall time, plus what is currently spawned.
#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct BuildStats {
    pub chunks: u32,
    pub ms: f64,
    pub segments_spawned: usize,
    pub pending: usize,
}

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
    /// Switches resolved this run (indexes `--choose`).
    pub switches_taken: usize,
    /// R10 item 16: the hall map version the dressing was last checked against, and each
    /// spawned segment's cavern stretches (hashed) when it was built: a hall placed later over
    /// built track rebuilds its dressing (bed, trestle, lamps).
    hall_version: u64,
    hall_sig: HashMap<SegmentId, u64>,
    /// The gravel that is being laid on other threads.
    beds: super::bed_edge::Beds,
}

/// A piece's last chunk is held back this close to the cart at most (the fog hides 180 m).
const END_JOINT_WAIT: f64 = 200.0;

/// Can `chunk` be built with the right bed joints ([`BedJoints::of`])? The joint at a piece's
/// end depends on the pieces after it (a bed tapers out where the next piece rides on timber),
/// and the planner only keeps 250 m planned where meshes reach [`MESH_AHEAD`] (260 m): a last
/// chunk built before its piece had a child kept a blunt bed end for good (R10 review). So a
/// piece's last chunk waits for a child, a dead end, or the cart within [`END_JOINT_WAIT`].
fn end_joint_known(track: &Track, chunk: &Chunk, cart_s: f64) -> bool {
    let Some(seg) = track.segment_by_id(chunk.seg) else {
        return true;
    };
    chunk.last + 1 < seg.samples.len()
        || matches!(seg.end_node.kind, NodeKind::DeadEnd | NodeKind::Merge)
        || seg.s_end() <= cart_s + END_JOINT_WAIT
        || track.segments().any(|c| c.parent == Some(seg.id))
}

/// A segment's cavern stretches, hashed (see `TrackState::hall_sig`).
fn hall_signature(seg: &Segment, space: &Opens) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for sp in space.caverns(seg, seg.s_start(), seg.s_end()) {
        for v in [sp.s0.to_bits(), sp.s1.to_bits(), sp.index] {
            h = (h ^ v).wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}

/// Whether `seg`'s rails come within the box `lo..hi` (grown by the tunnel's reach).
fn segment_meets_box(seg: &Segment, lo: DVec3, hi: DVec3) -> bool {
    let m = DVec3::splat(6.0);
    let (lo, hi) = (lo - m, hi + m);
    seg.samples
        .iter()
        .step_by(4)
        .any(|smp| smp.frame.pos.cmpge(lo).all() && smp.frame.pos.cmple(hi).all())
}

/// The last switch choice, for the HUD: "LOCKED <<< LEFT branch, by lean" (SPEC R5).
#[derive(Resource, Debug, Clone, Default)]
pub struct SwitchFlash {
    pub text: String,
    /// Run time until which it shows.
    pub until: f64,
    /// The visual snap the lock caused (the midpoint the cart rode before it minus the chosen
    /// branch, world metres) and the run time of the lock: the cart's drawn position blends
    /// this away over `SNAP_BLEND` seconds instead of jumping sideways (user, R6: "the camera
    /// sort of hitches at the decision point").
    pub snap: DVec3,
    pub snap_at: f64,
    /// The last 60 fixed steps (0.5 s) of (stick / key lean `u`, lean past balance `L`,
    /// roll φ in degrees), newest last: the lock logs them so a "I chose the other way" can
    /// be diagnosed from the terminal (user, R6 play-test).
    pub trace: VecDeque<(f64, f64, f64)>,
}

/// Steps of lean history kept for the lock diagnostic and the choice latch (0.5 s).
const TRACE_STEPS: usize = 60;

/// The lean the switch reads (user, 2026-12-16, grilled): the most recent choice signal past
/// the deadzone within the last `TRACE_STEPS` fixed steps (half a second), newest first, so a
/// lean that made sparks and eased just before the node still counts; with none in the
/// window, the signal as it is now (inside the deadzone: the default route).
pub fn latched_lean(trace: &VecDeque<(f64, f64, f64)>, now: f64, deadzone: f64) -> f64 {
    trace
        .iter()
        .rev()
        .map(|&(_, lean, _)| lean)
        .find(|lean| lean.abs() > deadzone)
        .unwrap_or(now)
}

/// Seconds over which the lock's sideways snap is blended out of the cart's drawn position.
pub const SNAP_BLEND: f64 = 0.35;

impl SwitchFlash {
    /// The remaining visual offset at `run_time`.
    pub fn snap_offset(&self, run_time: f64) -> DVec3 {
        let t = run_time - self.snap_at;
        if t < 0.0 || t > SNAP_BLEND {
            return DVec3::ZERO;
        }
        // Smoothstep from the full snap at the lock to zero.
        let u = 1.0 - t / SNAP_BLEND;
        self.snap * (u * u * (3.0 - 2.0 * u))
    }
}

impl TrackState {
    pub fn new(seed: u64, params: PlanParams) -> Self {
        Self {
            track: Track::new(),
            planner: Planner::new(seed, params),
            spawned: HashMap::new(),
            pending: VecDeque::new(),
            switches_taken: 0,
            hall_version: 0,
            hall_sig: HashMap::new(),
            beds: Default::default(),
        }
    }

    /// Despawn every segment and start the same seed over (restart after DERAILED).
    pub fn reset(&mut self, commands: &mut Commands, seed: u64, params: PlanParams) {
        for (_, e) in self.spawned.drain() {
            commands.entity(e).despawn();
        }
        self.pending.clear();
        self.hall_version = 0;
        self.hall_sig.clear();
        self.beds.clear();
        self.track = Track::new();
        self.planner = Planner::new(seed, params);
        self.switches_taken = 0;
    }

    /// Planner metadata for the segment under `s`.
    pub fn info_at(&self, s: f64) -> Option<&SegmentInfo> {
        self.track.segment_at(s).map(|seg| &seg.info)
    }

    /// Queue the mesh chunks of segments planned outside `maintain_track` (R8's pre-extension).
    pub fn queue_segments(&mut self, ids: &[SegmentId]) {
        for id in ids {
            if let Some(seg) = self.track.segment_by_id(*id) {
                self.pending.extend(chunks_of(seg));
            }
        }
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
    lantern: Handle<StandardMaterial>,
    rock: Handle<StandardMaterial>,
    ballast: Handle<StandardMaterial>,
}

/// Marker on each segment's root entity. The root sits at the segment's anchor (its first
/// sample) in render space and carries [`Rebase`]; every mesh under it is built relative to
/// the anchor, so a chunk built after the origin moved still lines up (R9 floating origin).
#[derive(Component)]
#[allow(dead_code)]
pub struct TrackSegment(pub SegmentId);

/// The point a segment's meshes are built relative to.
pub fn segment_anchor(seg: &Segment) -> DVec3 {
    seg.samples[0].frame.pos
}

/// The red lantern on the buffer stop of a closed lane (user, 2026-12-23): every other lamp is
/// warm white, so red always means closed.
pub(super) const LANTERN_COLOR: Color = Color::srgb(1.0, 0.1, 0.05);
pub(super) const LANTERN_INTENSITY: f32 = 40_000.0;
pub(super) const LANTERN_RANGE: f32 = 9.0;

pub(super) fn lantern_glass() -> StandardMaterial {
    StandardMaterial {
        base_color: LANTERN_COLOR,
        emissive: LinearRgba::rgb(12.0, 0.5, 0.25),
        ..default()
    }
}

fn setup_materials(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.insert_resource(TrackMaterials {
        tube: materials.add(flat_material(0.0, 1.0)),
        rail: materials.add(flat_material(0.75, 0.45)),
        tie: materials.add(flat_material(0.0, 0.95)),
        ballast: materials.add(flat_material(0.0, 1.0)),
        lamp: materials.add(StandardMaterial {
            base_color: LAMP_COLOR,
            emissive: LinearRgba::rgb(9.0, 6.5, 3.5),
            ..default()
        }),
        lantern: materials.add(lantern_glass()),
        rock: materials.add(flat_material(0.0, 1.0)),
    });
}

/// Resolve the next switch once the cart is within a few steps of its frog (SPEC §5.4: the lean
/// `L = y / y_max` past the deadzone picks the side, else the seeded coin), then run the
/// planner's segment-entry rule (fixed step, deterministic) and drop the track behind the cart;
/// the meshes are built by [`build_pending_chunks`] in `Update`.
#[allow(clippy::too_many_arguments)]
fn maintain_track(
    mut state: ResMut<TrackState>,
    cart: Res<CartSim>,
    cli: Res<crate::CliOptions>,
    input: Res<super::input::PlayerInput>,
    mut flash: ResMut<SwitchFlash>,
    time: Res<Time<Fixed>>,
    mut costs: ResMut<super::devtools::FrameCosts>,
    // (Where every switch of a place works, its lines are laid on in place of the plan.)
    mut choices: Option<ResMut<super::place::Choices>>,
    mut commands: Commands,
) {
    let _cost = super::devtools::CostTimer::new(&mut costs.plan_ms);
    let s_cart = cart.cur.s;
    if cart.derailed_at.is_none() {
        let signal =
            minecart_sim::choice_signal(&cart.cur, &cart.report, &cart.params, input.cart.lean);
        flash
            .trace
            .push_back((input.cart.lean, signal, cart.cur.phi.to_degrees()));
        while flash.trace.len() > TRACE_STEPS {
            flash.trace.pop_front();
        }
    }
    let TrackState {
        track,
        planner,
        spawned,
        pending,
        switches_taken,
        ..
    } = &mut *state;
    if cart.derailed_at.is_none() {
        if let Some(sw) = track.next_switch().copied() {
            let reach = (CHOICE_REACH_STEPS * cart.cur.v.abs() * time.delta_secs_f64())
                .max(CHOICE_REACH_MIN);
            let decide = decision_s(track, &sw);
            if s_cart + reach >= decide && s_cart <= decide + 1e-6 {
                // `--choose LRC...` scripts the k-th choice (L / R lean, C neutral = default).
                let lean = match cli.choose.get(*switches_taken) {
                    Some('L') | Some('l') => -1.0,
                    Some('R') | Some('r') => 1.0,
                    Some(_) => 0.0,
                    None => latched_lean(
                        &flash.trace,
                        minecart_sim::choice_signal(
                            &cart.cur,
                            &cart.report,
                            &cart.params,
                            input.cart.lean,
                        ),
                        planner.params.switch_deadzone,
                    ),
                };
                let before = track.eval(s_cart);
                let t0 = std::time::Instant::now();
                let deadzone = planner.params.switch_deadzone;
                let ways = choices.as_deref_mut();
                let chosen = ways.map(|c| c.choose(track, sw.id, lean, deadzone));
                let res = match chosen.flatten() {
                    Some(c) => Resolution {
                        switch: sw.id,
                        route: c.route,
                        by_default: !c.by_lean,
                        cut: c.cut,
                        added: Vec::new(),
                    },
                    None => planner.resolve(track, sw.id, lean),
                };
                let resolve_ms = t0.elapsed().as_secs_f64() * 1000.0;
                if resolve_ms > 5.0 {
                    warn!(
                        "resolve took {resolve_ms:.1} ms ({} segment(s) planned)",
                        res.added.len()
                    );
                }
                // The drawn cart blends from the midpoint it rode onto the chosen branch.
                if let (Some(b), Some(a)) = (before, track.eval(s_cart)) {
                    flash.snap = b.pos - a.pos;
                    flash.snap_at = cart.run_time;
                }
                *switches_taken += 1;
                for id in res.cut.removed.iter().chain(res.cut.truncated.iter()) {
                    if let Some(e) = spawned.remove(id) {
                        commands.entity(e).despawn();
                    }
                    pending.retain(|c| c.seg != *id);
                }
                for id in res.cut.truncated.iter().chain(res.added.iter()) {
                    if let Some(seg) = track.segment_by_id(*id) {
                        pending.extend(chunks_of(seg));
                    }
                }
                let kind = sw
                    .branch(res.route)
                    .and_then(|id| track.segment_by_id(id))
                    .and_then(|seg| seg.branch)
                    .map_or("", |b| b.kind.name());
                let arrow = match res.route {
                    Route::Left => "<<< ",
                    Route::Straight => "^^^ ",
                    Route::Right => ">>> ",
                };
                flash.text = if res.by_default {
                    format!(
                        "LOCKED {arrow}{} , the default route ({kind})",
                        res.route.name().to_uppercase()
                    )
                } else {
                    format!(
                        "LOCKED {arrow}{} by lean ({kind})",
                        res.route.name().to_uppercase()
                    )
                };
                flash.until = cart.run_time + FLASH_SECS;
                // The lock diagnostic: what the stick and the lean past balance were doing
                // over the last half second, oldest first (every 6th step = 50 ms).
                let hist: Vec<String> = flash
                    .trace
                    .iter()
                    .step_by(6)
                    .map(|(u, l, phi)| format!("u{u:+.2}/L{l:+.2}/phi{phi:+.0}"))
                    .collect();
                info!(
                    "lock diagnostic: stick {:+.2}, lean past balance {lean:+.2}, phi {:+.1} deg, pivot {:?}, tilt {:+.1} deg, {} mode; last 0.5 s (u/L/phi): {}",
                    input.cart.lean,
                    cart.cur.phi.to_degrees(),
                    cart.cur.pivot,
                    cart.report.f_r.atan2(-cart.report.f_u).to_degrees(),
                    cart.params.roll_mode.name(),
                    hist.join(" ")
                );
                info!(
                    "switch at s = {:.0} m (decided at {decide:.1} m, run time {:.1} s): {} branch ({kind}){} with lean {lean:+.2}; {} segment(s) dropped, {} cut, {} planned",
                    sw.frog_s,
                    cart.run_time,
                    res.route.name(),
                    if res.by_default { " by default" } else { "" },
                    res.cut.removed.len(),
                    res.cut.truncated.len(),
                    res.added.len()
                );
            }
        }
    }
    let t0 = std::time::Instant::now();
    let added = match choices.as_deref_mut() {
        Some(c) => c.maintain(track, s_cart, planner.params.v_start),
        None => planner.maintain(track, s_cart),
    };
    if !added.is_empty() {
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        if ms > 5.0 {
            warn!("planner took {ms:.1} ms for {} segment(s)", added.len());
        }
        for id in added {
            if let Some(seg) = track.segment_by_id(id) {
                pending.extend(chunks_of(seg));
                // Fallen rocks are made while nobody waits for them; the chunk fetches them.
                let falls: Vec<_> = super::hazard_dress::falls(seg).collect();
                let pool = bevy::tasks::AsyncComputeTaskPool::try_get();
                if let Some(pool) = pool.filter(|_| !falls.is_empty() && seg.show != Show::Ridden) {
                    pool.spawn(async move { falls.iter().for_each(|f| f.make_ahead()) })
                        .detach();
                }
            }
        }
    }
    let gone = match choices {
        Some(mut c) => c.drop_before(track, s_cart - KEEP_BEHIND),
        None => track.drop_before(s_cart - KEEP_BEHIND),
    };
    for id in gone {
        if let Some(e) = spawned.remove(&id) {
            commands.entity(e).despawn();
        }
        pending.retain(|c| c.seg != id);
    }
}

/// A chunk nearer than this does not wait for its fallen rocks, metres.
const ROCKS_WAIT: f64 = 150.0;

/// Whether the rocks that fell on this chunk's rails are made (another thread does it as soon as
/// the track is planned): a chunk far ahead waits for them, a near one makes them itself.
fn fallen_rocks_made(track: &Track, c: &Chunk, s_cart: f64) -> bool {
    track.segment_by_id(c.seg).is_none_or(|seg| {
        let (lo, hi) = (seg.samples[c.first].s, seg.samples[c.last].s);
        lo < s_cart + ROCKS_WAIT
            || super::hazard_dress::falls(seg)
                .filter(|f| f.s1 + 1.0 > lo && f.s0 - 1.0 < hi)
                .all(|f| f.is_made())
    })
}

/// Build at most `SPAWN_PER_FRAME` pending chunks per rendered frame (all of them on the first
/// frame, so the run starts with track).
#[allow(clippy::too_many_arguments)]
fn build_pending_chunks(
    mut state: ResMut<TrackState>,
    cart: Res<CartSim>,
    cli: Res<crate::CliOptions>,
    graphics: Res<super::lighting::GraphicsSettings>,
    offset: Res<WorldOffset>,
    mats: Res<TrackMaterials>,
    terrain: Res<TerrainState>,
    terrain_settings: Res<super::terrain::TerrainSettings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut build_stats: ResMut<BuildStats>,
    mut costs: ResMut<super::devtools::FrameCosts>,
    mut commands: Commands,
) {
    let costs = &mut *costs;
    let mut chunks_built = 0u32;
    let _cost = super::devtools::CostTimer::new(&mut costs.track_ms);
    let TrackState {
        track,
        planner,
        spawned,
        pending,
        hall_version,
        hall_sig,
        beds,
        ..
    } = &mut *state;
    let space = *planner.space();
    // R10 item 16: the dressing follows the world halls of the field the rock is meshed from.
    let halls = terrain
        .field
        .as_deref()
        .filter(|_| terrain_settings.enabled)
        .map(|f| &f.carve.halls);
    let space = Opens::new(&space, halls);
    if let Some(halls) = halls.filter(|h| h.version != *hall_version) {
        // A hall placed or grown since: rebuild the built segments whose stretches changed.
        let boxes = halls.changed_since(*hall_version);
        let ids: Vec<SegmentId> = spawned.keys().copied().collect();
        for id in ids {
            let Some(seg) = track.segment_by_id(id) else {
                continue;
            };
            if boxes
                .as_ref()
                .is_some_and(|bx| !bx.iter().any(|(lo, hi)| segment_meets_box(seg, *lo, *hi)))
            {
                continue;
            }
            let sig = hall_signature(seg, &space);
            if hall_sig.get(&id).is_some_and(|old| *old != sig) {
                if let Some(e) = spawned.remove(&id) {
                    commands.entity(e).despawn();
                }
                pending.retain(|c| c.seg != id);
                pending.extend(chunks_of(seg));
                hall_sig.insert(id, sig);
            }
        }
        *hall_version = halls.version;
        hall_sig.retain(|id, _| spawned.contains_key(id));
    }
    build_stats.segments_spawned = spawned.len();
    build_stats.pending = pending.len();
    let budget = if spawned.is_empty() {
        pending.len()
    } else {
        SPAWN_PER_FRAME
    };
    let ahead = cli.mesh_ahead.unwrap_or(MESH_AHEAD);
    let s_limit = cart.cur.s + ahead;
    for _ in 0..budget {
        // The nearest pending chunk that is within reach; farther ones wait.
        let Some(at) = pending
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                track
                    .segment_by_id(c.seg)
                    .is_some_and(|seg| seg.samples[c.first].s <= s_limit)
                    // Not before the field has placed the segment among the halls.
                    && halls.is_none_or(|h| h.has_seen(c.seg))
                    && end_joint_known(track, c, cart.cur.s)
                    && fallen_rocks_made(track, c, cart.cur.s)
            })
            .min_by(|a, b| {
                let sa = track
                    .segment_by_id(a.1.seg)
                    .map_or(0.0, |s| s.samples[a.1.first].s);
                let sb = track
                    .segment_by_id(b.1.seg)
                    .map_or(0.0, |s| s.samples[b.1.first].s);
                sa.total_cmp(&sb)
            })
            .map(|(i, _)| i)
        else {
            break;
        };
        let Some(chunk) = pending.remove(at) else {
            break;
        };
        let Some(seg) = track.segment_by_id(chunk.seg) else {
            continue;
        };
        let t0 = std::time::Instant::now();
        let root = spawned.get(&chunk.seg).copied();
        let ends = [chunk.first, chunk.last].map(|i| seg.samples[i].s);
        let sibling = Siblings::around(track, seg, ends[0], ends[1]);
        let joints = BedJoints::of(track, seg);
        let root = spawn_chunk(
            seg,
            chunk,
            sibling.as_ref(),
            root,
            !cli.no_lamps,
            graphics.tube_casts_shadow,
            &offset,
            &mats,
            &terrain,
            &terrain_settings,
            &space,
            joints,
            beds,
            &mut meshes,
            &mut commands,
        );
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        build_stats.chunks += 1;
        chunks_built += 1;
        build_stats.ms += ms;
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
        hall_sig
            .entry(chunk.seg)
            .or_insert_with(|| hall_signature(seg, &space));
    }
    costs.track_chunks += chunks_built;
    // Never in a frame that has a chunk to build.
    if chunks_built == 0 {
        beds.step(&mut meshes, |c| {
            let seg = track.segment_by_id(c.seg)?;
            let ends = [c.first, c.last].map(|i| seg.samples.get(i).map(|x| x.s));
            let [Some(lo), Some(hi)] = ends else {
                return None;
            };
            Some(super::bed_edge::Order::new(
                seg,
                (c.first, c.last),
                Siblings::around(track, seg, lo, hi).as_ref(),
                terrain.field.as_deref(),
                space.space,
                &terrain_settings.ballast,
                &terrain_settings.density,
                BedJoints::of(track, seg),
                &WorldOffset(segment_anchor(seg)),
            ))
        });
    }
}

/// Build one chunk's meshes (tube, rails, ties, lamps) as children of the segment's root entity,
/// creating the root for the first chunk. Returns the root.
/// The other branches of the switch a fork segment starts (one or two), for the chunk builders.
pub struct Siblings<'a> {
    pub segs: Vec<&'a Segment>,
    /// This segment's own yaw sign (+1 = the left branch, which bends toward −right, 0 =
    /// straight), used only where the axes coincide.
    pub side: f64,
    /// Is this segment the switch's default route? The default's ties reach across under the
    /// other branches' rails and its lamps run on through the fork; the other branches have no
    /// lamps on their fork piece (user, R5: the default reads from the track; since
    /// 2026-12-15 the rails no longer tell it, only the lamps and the HUD do).
    pub is_default: bool,
    /// Between the tracks of a sheet ([`Show::Drawn`]) the neighbours may part, meet and cross
    /// anywhere along the segment: where its left and its right rail are missing for them,
    /// worked out once. `None` at a switch's branches, which part at the segment's start.
    pub sheet_voids: Option<[Vec<(f64, f64)>; 2]>,
    /// All the tracks of the sheet beside this one, near or not (they may share a long tie).
    pub sheet: Vec<&'a Segment>,
}

/// One sibling's tube axis and tangent at arc length `s` (all branches share `s` from the
/// frog), while it covers that `s`.
fn axis_at(sib: &Segment, s: f64) -> Option<(DVec3, DVec3)> {
    if !sib.contains(s) {
        return None;
    }
    let f = sib.eval(s);
    let (_, up) = level_basis(f.tangent);
    Some((f.pos + up * TUBE_AXIS_HEIGHT, f.tangent))
}

/// Distance between two centrelines at `s`.
pub fn separation(a: &Segment, b: &Segment, s: f64) -> f64 {
    if !a.contains(s) || !b.contains(s) {
        return f64::INFINITY;
    }
    a.eval(s).pos.distance(b.eval(s).pos)
}

/// Is this track of a sheet a lane, not a change from one to another? (Where a connecting curve
/// runs into the other line, that line is the lane.)
fn is_lane(seg: &Segment) -> bool {
    !matches!(seg.piece, Piece::Shift { .. } | Piece::Plane { .. })
}

/// At a level crossing the rails of one line stop this far short of the other's, for the wheels'
/// flanges.
const FLANGE_GAP: f64 = 0.1;
/// Steel up to this far inside a rail's middle is clear of the flanges beside it.
const FLANGE_CLEAR: f64 = 0.035;
/// The numbers of the ties in the middle of a crossing start here (their colour and jitter).
const CROSSING_TIE_NO: u64 = 1 << 40;
/// Whether `s` is within `reach` of the other line at a level crossing on this segment, measured
/// square to that line.
pub fn at_crossing(seg: &Segment, s: f64, reach: f64) -> bool {
    seg.crossed
        .is_some_and(|c| ((s - c.s) * c.angle.sin()).abs() < reach)
}

/// Where this line's rail on `side` is missing at a level crossing: a flange's width inside each
/// of the other line's rails; the line that gives way also leaves out where that rail lies.
fn crossing_voids(seg: &Segment, side: f64) -> Vec<(f64, f64)> {
    let Some(c) = seg.crossed else {
        return Vec::new();
    };
    let (sin, cos) = c.angle.sin_cos();
    // How far along this rail the other's foot reaches on either side of the point where the
    // two cross, and how long the gap beside it is.
    let foot = RAIL_FOOT_W / 2.0 * (1.0 + cos.abs()) / sin.abs();
    let gap = FLANGE_GAP / sin.abs();
    // The rail that runs on ends inside the other's before the wheels' flanges there: no corner
    // of its head is further in than this.
    let head = (FLANGE_CLEAR - RAIL_HEAD_W / 2.0 * cos.abs()).max(0.0) / sin.abs();
    let mut voids: Vec<(f64, f64)> = [-1.0, 1.0]
        .into_iter()
        .map(|rail| {
            let at = c.s + GAUGE_HALF * (side * cos - rail) / sin;
            let inward = rail * sin.signum();
            let from = at + inward * if c.main { head } else { -foot };
            let to = at + inward * (foot + gap);
            (from.min(to), from.max(to))
        })
        .collect();
    voids.sort_by(|a, b| a.0.total_cmp(&b.0));
    voids
}

/// A tie of the line whose ties run on, near the middle of a level crossing: metres past the
/// middle, and how far it reaches past an ordinary tie, left and right.
#[derive(Clone, Copy, Debug)]
struct CrossingTie {
    along: f64,
    left: f64,
    right: f64,
}

/// Those ties. One line's ties run on through the crossing (user, 2026-12-23, after an X of two
/// timbers clipped: "maybe your original idea"), whichever line that is ([`Crossed::ties_run`]
/// in the plan), and where the other line runs out from among them at a slant they reach under
/// its rails, as at a switch, until its own ties have room. `angle` is the other line's, as this
/// one sees it.
fn crossing_ties(angle: f64) -> Vec<CrossingTie> {
    let (sin, cos) = angle.sin_cos();
    // How far along the other line its own ties would lie on this one's.
    let wide = TIE_HALF_WIDTH + TIE_WIDTH_JITTER;
    let held = (wide * (1.0 + cos.abs()) + 0.05) / sin.abs() + 0.15;
    let reach = |along: f64| {
        let mut over = (0.0f64, 0.0f64);
        for rail in [-1.0, 1.0] {
            // (Nearly square, its rails lie along the ties.)
            if cos.abs() < 0.2 {
                continue;
            }
            let x = (rail * GAUGE_HALF + along * sin) / cos;
            if (along * cos + x * sin).abs() < held + 0.1 {
                let more = (x.abs() + 0.2 - TIE_HALF_WIDTH).max(0.0);
                if x < 0.0 {
                    over.0 = over.0.max(more);
                } else {
                    over.1 = over.1.max(more);
                }
            }
        }
        over
    };
    let mut at = vec![0.0];
    let mut along = GAUGE_HALF;
    while along < held * cos.abs() + 0.5 + TIE_SPACING {
        at.extend([along, -along]);
        along += TIE_SPACING;
    }
    at.sort_by(f64::total_cmp);
    at.into_iter()
        .map(|along| {
            let (left, right) = reach(along);
            CrossingTie { along, left, right }
        })
        .collect()
}

/// Whether an ordinary tie of this segment at `s` gives way at a level crossing: to those above
/// on the line whose ties run on, to that line's ties on the other.
fn tie_gives_way(seg: &Segment, s: f64) -> bool {
    let Some(c) = seg.crossed else {
        return false;
    };
    let along = s - c.s;
    if along.abs() > 8.0 {
        return false;
    }
    if c.ties {
        let last = crossing_ties(c.angle).last().map_or(0.0, |t| t.along);
        return along.abs() < last + 0.4;
    }
    // Two rectangles, as the other line sees them: along it and to its right.
    let (sin, cos) = (-c.angle).sin_cos();
    let wide = TIE_HALF_WIDTH + TIE_WIDTH_JITTER;
    let deep = TIE_HALF_LEN + 0.04;
    let mid = (along * cos, along * sin);
    crossing_ties(-c.angle).iter().any(|t| {
        let (lo, hi) = (-wide - t.left, wide + t.right);
        let d = (mid.0 - t.along, mid.1 - (lo + hi) * 0.5);
        let half = (hi - lo) * 0.5;
        // Apart along any side of either.
        let apart = d.0.abs() > deep + deep * cos.abs() + wide * sin.abs()
            || d.1.abs() > half + deep * sin.abs() + wide * cos.abs()
            || (d.0 * cos + d.1 * sin).abs() > deep + deep * cos.abs() + half * sin.abs()
            || (d.1 * cos - d.0 * sin).abs() > wide + deep * sin.abs() + half * cos.abs();
        !apart
    })
}

/// Where an ordinary tie due at `s` lies: `None` where it gives way at a level crossing, and the
/// first one beside those moves halfway into what room is left, so that no wide gap stays.
fn tie_place(seg: &Segment, s: f64) -> Option<f64> {
    if tie_gives_way(seg, s) {
        return None;
    }
    let toward = seg.crossed.map_or(0.0, |c| (c.s - s).signum());
    if toward == 0.0 || !tie_gives_way(seg, s + toward * TIE_SPACING) {
        return Some(s);
    }
    let step = TIE_SPACING / 12.0;
    let room = (1..12)
        .map(|i| i as f64 * step)
        .take_while(|d| !tie_gives_way(seg, s + toward * d))
        .last();
    Some(s + toward * room.unwrap_or(0.0) * 0.5)
}

/// Two tracks of a sheet near each other by less than this, metres a metre.
const SHEET_CLOSING: f64 = 0.5;

/// How far to the right of `seg` a neighbour lies at `s`, while it covers that `s`.
fn beside(sib: &Segment, seg: &Segment, s: f64) -> Option<f64> {
    if !sib.contains(s) || !seg.contains(s) {
        return None;
    }
    let f = seg.eval(s);
    Some((sib.eval(s).pos - f.pos).dot(f.right))
}

/// The arc lengths at which `seg`'s rail on `side` is missing for one neighbour on a sheet:
/// where the neighbour lies on that side with its own rail inside `seg`'s (they part or
/// meet there), and just short of where the neighbour's facing rail crosses it (the frog).
/// The same gaps as at a switch ([`Siblings::inner_rail_voids`]), read in either direction.
fn sheet_rail_voids(sib: &Segment, seg: &Segment, side: f64) -> Vec<(f64, f64)> {
    let (a, b) = (
        sib.s_start().max(seg.s_start()),
        sib.s_end().min(seg.s_end()),
    );
    let gauge = 2.0 * GAUGE_HALF;
    let (split, frog) = ((0.0, RAIL_SPLIT_SEP), (gauge - RAIL_SPLIT_SEP, gauge));
    let is_missing = |x: f64| (x > 1e-9 && x < split.1) || (x > frog.0 && x < frog.1);
    let missing = |s: f64| beside(sib, seg, s).is_some_and(|x| is_missing(x * side));
    // The edge between `lo` and `hi`, on which the rail is missing on one side only.
    let edge = |mut lo: f64, mut hi: f64| {
        let at_lo = missing(lo);
        for _ in 0..14 {
            let mid = (lo + hi) * 0.5;
            if missing(mid) == at_lo {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo + hi) * 0.5
    };
    let mut voids: Vec<(f64, f64)> = Vec::new();
    let mut from = None;
    let mut last = a;
    let mut s = a;
    loop {
        let x = beside(sib, seg, s).map(|x| x * side);
        match (from, x.is_some_and(is_missing)) {
            (None, true) => from = Some(if s == a { a } else { edge(last, s) }),
            (Some(f), false) => {
                voids.push((f, edge(last, s)));
                from = None;
            }
            _ => {}
        }
        if s >= b {
            break;
        }
        last = s;
        // Tracks of a sheet close in on each other by less than half a metre a metre: far
        // from both gaps there is nothing to look at for a while.
        let off = |x: f64| {
            [split, frog]
                .map(|(lo, hi)| (lo - x).max(x - hi).max(0.0))
                .into_iter()
                .fold(f64::INFINITY, f64::min)
        };
        let stride = x.map_or(0.0, |x| off(x) / SHEET_CLOSING);
        s = (s + stride.max(minecart_gen::SAMPLE_SPACING)).min(b);
    }
    if let Some(f) = from {
        voids.push((f, b));
    }
    // Where the two lie exactly on each other the gap is there from the first metre on.
    for v in &mut voids {
        if v.0 - a < 0.1 {
            v.0 = a;
        }
        if b - v.1 < 0.1 {
            v.1 = b;
        }
    }
    voids
}

/// How far a tie under these tracks reaches past its own track's, left and right.
fn reach_of(on: &[(f64, &Segment)]) -> (f64, f64) {
    on.iter()
        .fold((0.0, 0.0), |(l, r), (x, _)| (l.max(-x), r.max(*x)))
}

impl<'a> Siblings<'a> {
    /// What a drawn segment shares its ties and its bed with: the other branches at a switch,
    /// on a sheet every track that comes closer than a shared tie.
    #[cfg(test)]
    pub fn of(track: &'a Track, seg: &Segment) -> Option<Siblings<'a>> {
        Siblings::around(track, seg, seg.s_start(), seg.s_end())
    }

    /// The same for the stretch `s0..s1` of the segment alone: a lane is as long as its sheet
    /// and has dozens of neighbours, a chunk of it a few.
    pub fn around(track: &'a Track, seg: &Segment, s0: f64, s1: f64) -> Option<Siblings<'a>> {
        if !seg.joins.is_empty() {
            let others = seg.joins.iter().filter_map(|id| track.segment_by_id(*id));
            let others = others.filter(|o| o.s_end() > s0 - 1.0 && o.s_start() < s1 + 1.0);
            let others: Vec<&Segment> = others.collect();
            return (!others.is_empty()).then(|| Siblings::on_sheet(seg, others));
        }
        if seg.show != Show::Drawn {
            return seg.branch.map(|b| Siblings {
                segs: b
                    .siblings()
                    .filter_map(|id| track.segment_by_id(id))
                    .collect(),
                side: b.route.sign(),
                is_default: b.default,
                sheet_voids: None,
                sheet: Vec::new(),
            });
        }
        let sheet: Vec<&Segment> = track
            .segments()
            .filter(|o| {
                o.id != seg.id
                    && o.show == Show::Drawn
                    && o.s_end().min(seg.s_end()) - o.s_start().max(seg.s_start()) > 1e-3
                    && o.s_end() > s0 - 1.0
                    && o.s_start() < s1 + 1.0
            })
            .collect();
        (!sheet.is_empty()).then(|| Siblings::on_sheet(seg, sheet))
    }

    /// The neighbours of a track on a sheet, among all the tracks beside it. A lane is the one
    /// its neighbours' rails lie on: its ties reach across under a change of lane, which draws
    /// none there.
    pub(super) fn on_sheet(seg: &Segment, sheet: Vec<&'a Segment>) -> Siblings<'a> {
        let near = |o: &&Segment| {
            let (a, b) = (o.s_start().max(seg.s_start()), o.s_end().min(seg.s_end()));
            // Two lanes are as far apart everywhere as at the start.
            let lanes = is_lane(o) && is_lane(seg);
            let n = if lanes {
                1
            } else {
                ((b - a) * 0.5).max(1.0).ceil() as usize
            };
            (0..=n).any(|i| separation(o, seg, a + (b - a) * i as f64 / n as f64) < TIE_SHARE_SEP)
        };
        let segs: Vec<&Segment> = sheet.iter().copied().filter(near).collect();
        let voids = [-1.0, 1.0].map(|side| {
            let mut v: Vec<(f64, f64)> = segs
                .iter()
                .flat_map(|sib| sheet_rail_voids(sib, seg, side))
                .collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            v
        });
        Siblings {
            segs,
            side: 0.0,
            is_default: is_lane(seg),
            sheet_voids: Some(voids),
            sheet,
        }
    }

    /// Whether this segment lies in the bed of a neighbour that owns it at `s`: the default
    /// branch's, the lane's.
    pub fn shares_bed(&self, seg: &Segment, s: f64) -> bool {
        !self.is_default
            && self.segs.iter().any(|sib| {
                (sib.branch.is_some_and(|b| b.default)
                    || (self.sheet_voids.is_some() && is_lane(sib)))
                    && separation(sib, seg, s) < RAIL_SPLIT_SEP
            })
    }

    /// The other tracks that lie on this segment's tie at `s`, each with how far to the right
    /// it is; `None` where this segment lies on another's. At a switch the default way carries
    /// the others while they are close. On a sheet the tracks whose ties would touch share one,
    /// from the first to the last of them as under a real crossover, and the longest lane
    /// among them has it.
    fn on_tie(&self, seg: &Segment, s: f64) -> Option<Vec<(f64, &'a Segment)>> {
        if self.sheet_voids.is_none() {
            if !self.is_default {
                return (self.min_separation(seg, s) >= TIE_SHARE_SEP).then(Vec::new);
            }
            let close = |sib: &&'a Segment| {
                let sep = separation(sib, seg, s);
                (sep < TIE_SHARE_SEP).then(|| (sep * self.dir_sign(sib, seg, s), *sib))
            };
            return Some(self.segs.iter().filter_map(close).collect());
        }
        let mut all: Vec<(f64, &'a Segment)> = self
            .sheet
            .iter()
            .filter_map(|o| beside(o, seg, s).map(|x| (x, *o)))
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Outward from this track on either side, as far as each lies near the one before.
        let mut on = Vec::new();
        let right = all.partition_point(|(x, _)| *x < 0.0);
        for (side, tracks) in [
            (-1.0, all[..right].iter().rev().collect::<Vec<_>>()),
            (1.0, all[right..].iter().collect()),
        ] {
            let mut last = 0.0;
            for (x, o) in tracks {
                if x * side - last >= SHEET_TIE_LINK {
                    break;
                }
                last = x * side;
                on.push((*x, *o));
            }
        }
        let rank = |g: &Segment| (is_lane(g), g.s_end() - g.s_start(), g.id.0);
        on.iter().all(|(_, o)| rank(seg) > rank(o)).then_some(on)
    }

    /// How far this segment's tie at `s` reaches past its own rails under its neighbours', left
    /// and right; `None` where it lies on a neighbour's.
    #[cfg(test)]
    fn tie_reach(&self, seg: &Segment, s: f64) -> Option<(f64, f64)> {
        self.on_tie(seg, s).map(|on| reach_of(&on))
    }

    /// The smallest centreline separation to any sibling at `s`.
    pub fn min_separation(&self, seg: &Segment, s: f64) -> f64 {
        self.segs
            .iter()
            .map(|sib| separation(sib, seg, s))
            .fold(f64::INFINITY, f64::min)
    }

    /// One frame under every track that lies within `link` of the next at `s`: how far to the
    /// right of `seg` the leftmost and the rightmost of them are (0 for itself); `None` where
    /// the frame there is another track's (user's plan for `yard-2`: "one frame under both").
    pub fn stands_under(&self, seg: &Segment, s: f64, link: f64) -> Option<(f64, f64)> {
        let sheet = self.sheet_voids.is_some();
        let near = if sheet { &self.sheet } else { &self.segs };
        let mut all: Vec<(f64, &Segment)> = near
            .iter()
            .filter_map(|o| beside(o, seg, s).map(|x| (x, *o)))
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let rank = |g: &Segment| {
            let first = g.branch.is_some_and(|b| b.default) || (sheet && is_lane(g));
            (first, g.s_end() - g.s_start(), g.id.0)
        };
        let right = all.partition_point(|(x, _)| *x < 0.0);
        let (mut x0, mut x1) = (0.0, 0.0);
        for (x, o) in all[..right].iter().rev() {
            if x0 - x >= link {
                break;
            }
            if rank(o) > rank(seg) {
                return None;
            }
            x0 = *x;
        }
        for (x, o) in &all[right..] {
            if x - x1 >= link {
                break;
            }
            if rank(o) > rank(seg) {
                return None;
            }
            x1 = *x;
        }
        Some((x0, x1))
    }

    /// Whether this segment's stringer under the rail on `side` would lie in one of a neighbour
    /// that has it there: the ways of a switch until their rails are a stringer's width apart.
    pub fn stringer_taken(&self, seg: &Segment, s: f64, side: f64) -> bool {
        let sheet = self.sheet_voids.is_some();
        let near = if sheet { &self.sheet } else { &self.segs };
        let rank = |g: &Segment| {
            let first = g.branch.is_some_and(|b| b.default) || (sheet && is_lane(g));
            (first, g.s_end() - g.s_start(), g.id.0)
        };
        near.iter().filter(|o| rank(o) > rank(seg)).any(|o| {
            beside(o, seg, s).is_some_and(|x| {
                [-GAUGE_HALF, GAUGE_HALF]
                    .into_iter()
                    .any(|r| (x + r - side * GAUGE_HALF).abs() < minecart_gen::timber::STRINGER_W)
            })
        })
    }

    /// Which side of `seg` a sibling lies on at `s` (+1 = `right`), from the axes a few metres
    /// on (never from a sign convention).
    fn dir_sign(&self, sib: &Segment, seg: &Segment, s: f64) -> f64 {
        if self.sheet_voids.is_some() {
            // Where they lie on each other, the side the neighbour is on for the most part.
            let mid = (sib.s_start().max(seg.s_start()) + sib.s_end().min(seg.s_end())) * 0.5;
            return beside(sib, seg, s)
                .filter(|x| x.abs() > 1e-6)
                .or_else(|| beside(sib, seg, mid))
                .map_or(1.0, f64::signum);
        }
        let s2 = (s + 4.0).min(sib.s_end()).min(seg.s_end());
        let f = seg.eval(s2);
        let d = sib.eval(s2).pos - f.pos;
        if d.dot(f.right).abs() > 1e-6 {
            d.dot(f.right).signum()
        } else {
            -self.side
        }
    }

    /// Where this segment's rail on `side` (−1 left, +1 right) starts if it is an inner rail
    /// of the switch: the first arc length at which it is `RAIL_SPLIT_SEP` clear of every
    /// sibling on that side. `None` for an outer rail (no sibling on that side), which runs
    /// through the node unbroken.
    #[cfg(test)]
    fn inner_rail_start(&self, seg: &Segment, side: f64) -> Option<f64> {
        self.inner_rail_voids(seg, side).first().map(|v| v.1)
    }

    /// The arc-length ranges where this segment's rail on `side` is missing because of the
    /// switch, in order: the **node void** from the node to where the rail is
    /// `RAIL_SPLIT_SEP` clear of every sibling on that side, then a **frog void** before each
    /// crossing with a sibling's inner rail (user, 2026-12-15: "a small aesthetic only gap
    /// before the frog point on the rail just like at the beginning of the switch"): the rail
    /// stops where it comes within `RAIL_SPLIT_SEP` of the sibling's rail and starts again at
    /// the crossing, so the two rails rejoin there as the frog's point. Empty for an outer
    /// rail (no sibling on that side).
    fn inner_rail_voids(&self, seg: &Segment, side: f64) -> Vec<(f64, f64)> {
        if let Some([left, right]) = &self.sheet_voids {
            return if side < 0.0 { left } else { right }.clone();
        }
        let s0 = seg.s_start();
        let on_side: Vec<&Segment> = self
            .segs
            .iter()
            .copied()
            .filter(|sib| self.dir_sign(sib, seg, s0) * side > 0.0)
            .collect();
        if on_side.is_empty() {
            return Vec::new();
        }
        let step = minecart_gen::SAMPLE_SPACING;
        // First arc length past `from` at which `pred` holds, refined to a centimetre.
        let first = |from: f64, pred: &dyn Fn(f64) -> bool| -> f64 {
            let mut s = from;
            while s < seg.s_end() && !pred(s) {
                s += step;
            }
            if s >= seg.s_end() {
                return seg.s_end();
            }
            let (mut lo, mut hi) = ((s - step).max(from), s);
            for _ in 0..10 {
                let mid = (lo + hi) * 0.5;
                if pred(mid) {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            hi
        };
        let mut voids = vec![(
            s0,
            first(s0, &|s| {
                on_side
                    .iter()
                    .all(|sib| separation(sib, seg, s) >= RAIL_SPLIT_SEP)
            }),
        )];
        // A sibling's inner rail (the one facing this segment) is at a centreline separation
        // of one gauge from this rail; the void runs from `RAIL_SPLIT_SEP` short of it.
        let gauge = 2.0 * GAUGE_HALF;
        for sib in &on_side {
            let near = first(s0, &|s| separation(sib, seg, s) >= gauge - RAIL_SPLIT_SEP);
            let cross = first(near, &|s| separation(sib, seg, s) >= gauge);
            if cross > near && cross < seg.s_end() {
                voids.push((near, cross));
            }
        }
        voids.sort_by(|a, b| a.0.total_cmp(&b.0));
        voids
    }

    /// Is a world point inside any sibling's tube (cylinder test around its axis at `s`)?
    fn contains(&self, p: DVec3, s: f64) -> bool {
        self.segs.iter().any(|sib| {
            axis_at(sib, s).is_some_and(|(axis, t)| {
                let rel = p - axis;
                (rel - t * rel.dot(t)).length() < TUBE_RADIUS
            })
        })
    }
}

/// Everything a chunk of a segment shows but its tube: what [`spawn_chunk`] puts in the world, and
/// what the pictures without a window and the fault hunt look at, so that they see what the game
/// draws.
pub(super) struct ChunkMeshes {
    pub rails: Mesh,
    pub ties: Mesh,
    pub lamps: Mesh,
    pub lamp_posts: Mesh,
    /// Where the wall lamps' lights are (render space), and the red lanterns'.
    pub lamp_lights: Vec<Vec3>,
    pub lanterns: Option<Mesh>,
    pub lantern_lights: Vec<Vec3>,
    pub dressing: Mesh,
    pub ballast: Mesh,
    pub bed_timber: Mesh,
    pub frames: Mesh,
    /// How long the rails and the ties took.
    pub took: [std::time::Duration; 2],
}

/// Those meshes for the chunk of `samples`.
#[allow(clippy::too_many_arguments)]
pub(super) fn chunk_meshes(
    seg: &Segment,
    samples: &[Sample],
    sibling: Option<&Siblings>,
    field: Option<&DensityField>,
    space: &Opens,
    look: &super::terrain::BallastLook,
    density: &minecart_gen::density::DensityParams,
    joints: BedJoints,
    offset: &WorldOffset,
) -> ChunkMeshes {
    let s_lo = samples[0].s;
    let s_hi = samples[samples.len() - 1].s;
    // (The fault hunt lists every timber drawn, by the mesh it is in.)
    #[cfg(test)]
    use super::timber::drawn::part;
    #[cfg(not(test))]
    let part = |_: &str| {};
    let t = std::time::Instant::now();
    let bites = super::ballast::bites(seg, space);
    part("rails");
    let rails = build_rails(seg, samples, sibling, &bites, offset);
    let t_rails = t.elapsed();
    part("ties");
    let ties = build_ties(seg, s_lo, s_hi, sibling, &bites, offset);
    let t_ties = t.elapsed() - t_rails;
    part("lamp posts");
    let (lamps, lamp_posts, lamp_lights) =
        build_lamps(seg, s_lo, s_hi, sibling, field, space, offset);
    let (lanterns, lantern_lights) = build_lanterns(seg, s_lo, s_hi, offset);
    let floor = density.floor;
    part("dressing");
    let dressing = build_dressing(seg, s_lo, s_hi, sibling, field, space, density, offset);
    let ballast = super::bed_edge::bed(
        seg, samples, sibling, field, space, look, density, joints, offset,
    );
    part("bed timber");
    let bed_timber = super::ballast::build_bed_timber(
        seg, s_lo, s_hi, sibling, look, field, space, floor, joints, offset,
    );
    part("frames");
    let frames = super::frames::build_frames(seg, s_lo, s_hi, sibling, field, space, floor, offset);
    ChunkMeshes {
        rails,
        ties,
        lamps,
        lamp_posts,
        lamp_lights,
        lanterns,
        lantern_lights,
        dressing,
        ballast,
        bed_timber,
        frames,
        took: [t_rails, t_ties],
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_chunk(
    seg: &Segment,
    chunk: Chunk,
    sibling: Option<&Siblings>,
    root: Option<Entity>,
    lamp_lights_on: bool,
    tube_casts_shadow: bool,
    offset: &WorldOffset,
    mats: &TrackMaterials,
    terrain: &TerrainState,
    terrain_settings: &super::terrain::TerrainSettings,
    space: &Opens,
    joints: BedJoints,
    beds: &mut super::bed_edge::Beds,
    meshes: &mut Assets<Mesh>,
    commands: &mut Commands,
) -> Entity {
    let samples = &seg.samples[chunk.first..=chunk.last];
    let t = std::time::Instant::now();
    // Meshes are built relative to the segment's anchor; the root carries the render offset.
    let anchor = segment_anchor(seg);
    let root_translation = offset.render(anchor);
    let local = WorldOffset(anchor);
    let offset = &local;
    let tube_mesh = build_tube(seg, samples, sibling, offset);
    // R8: the terrain chunks this tube chunk waits for before it hides (its rings' axis points,
    // the dead-end wall included), and the field the lamps hang their housings on.
    let field = terrain.field.as_deref();
    let needs = terrain.chunks_needed(
        ring_indices(samples.len(), TUBE_RING_STEP)
            .into_iter()
            .map(|i| samples[i].frame.pos)
            .chain(
                (samples[samples.len() - 1].s >= seg.s_end() - 1e-9 && seg.ends_dead()).then(
                    || {
                        let f = seg.eval(seg.s_end());
                        f.pos + f.tangent * wall_s(seg)
                    },
                ),
            ),
    );
    let t_tube = t.elapsed();
    // The bed with its straight edge for now; the one that asks the ground comes from another
    // thread.
    let look = &terrain_settings.ballast;
    let plain = super::terrain::BallastLook {
        edge: super::bed_edge::BedEdge::TODAY,
        ..*look
    };
    let ChunkMeshes {
        rails: rails_mesh,
        ties: ties_mesh,
        lamps: lamp_mesh,
        lamp_posts: lamp_post_mesh,
        lamp_lights,
        lanterns: lantern_mesh,
        lantern_lights,
        dressing: dressing_mesh,
        ballast: ballast_mesh,
        bed_timber: bed_timber_mesh,
        frames: frames_mesh,
        took: [t_rails, t_ties],
    } = chunk_meshes(
        seg,
        samples,
        sibling,
        field,
        space,
        &plain,
        &terrain_settings.density,
        joints,
        offset,
    );
    let t_build = t.elapsed();
    let tube = meshes.add(tube_mesh);
    let rails = meshes.add(rails_mesh);
    let ties = meshes.add(ties_mesh);
    let lamps = meshes.add(lamp_mesh);
    let dressing = meshes.add(dressing_mesh);
    let lanterns = lantern_mesh.map(|m| meshes.add(m));
    let ballast_handle = meshes.add(ballast_mesh);
    if *look != plain && look.enabled && !space.timbered(seg) {
        beds.want(ballast_handle.id(), chunk);
    }
    let bed_timber = meshes.add(bed_timber_mesh);
    let frames = meshes.add(frames_mesh);
    let lamp_posts = meshes.add(lamp_post_mesh);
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
                Rebase,
                Transform::from_translation(root_translation),
                Visibility::default(),
            ))
            .id()
    });
    commands.entity(root).with_children(|p| {
        let mut tube_entity = p.spawn((
            Name::new(format!("Tube {}", chunk.index)),
            Mesh3d(tube),
            MeshMaterial3d(mats.tube.clone()),
            TubeMesh {
                needs,
                hidden_once: false,
            },
        ));
        if !tube_casts_shadow {
            tube_entity.insert(bevy::light::NotShadowCaster);
        }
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
        p.spawn((
            Name::new(format!("Dressing {}", chunk.index)),
            Mesh3d(dressing),
            MeshMaterial3d(mats.rock.clone()),
        ));
        p.spawn((
            Name::new(format!("Ballast {}", chunk.index)),
            Mesh3d(ballast_handle),
            MeshMaterial3d(mats.ballast.clone()),
        ));
        p.spawn((
            Name::new(format!("Bed timber {}", chunk.index)),
            Mesh3d(bed_timber),
            MeshMaterial3d(mats.tie.clone()),
        ));
        p.spawn((
            Name::new(format!("Frames {}", chunk.index)),
            Mesh3d(frames),
            MeshMaterial3d(mats.tie.clone()),
        ));
        p.spawn((
            Name::new(format!("Lamp posts {}", chunk.index)),
            Mesh3d(lamp_posts),
            MeshMaterial3d(mats.tie.clone()),
        ));
        if let Some(lanterns) = lanterns {
            p.spawn((
                Name::new(format!("Lanterns {}", chunk.index)),
                Mesh3d(lanterns),
                MeshMaterial3d(mats.lantern.clone()),
            ));
        }
        for pos in lantern_lights.into_iter().filter(|_| lamp_lights_on) {
            p.spawn((
                Name::new("Red lantern"),
                PointLight {
                    color: LANTERN_COLOR,
                    intensity: LANTERN_INTENSITY,
                    range: LANTERN_RANGE,
                    radius: LAMP_SOURCE_RADIUS,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(pos),
            ));
        }
        for pos in lamp_lights.into_iter().filter(|_| lamp_lights_on) {
            p.spawn((
                Name::new("Wall lamp"),
                PointLight {
                    color: LAMP_COLOR,
                    intensity: LAMP_INTENSITY,
                    range: LAMP_RANGE,
                    radius: LAMP_SOURCE_RADIUS,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(pos),
            ));
        }
    });
    root
}

/// The glass of the red lantern on each closed lane's buffer stop, on the middle of its head
/// beam, and where their lights are: a little towards the cart. (Its foot and lid are wood and
/// steel of the stop's own, `hazard_dress::buffer_stop_props`.)
pub(super) fn build_lanterns(
    seg: &Segment,
    s_lo: f64,
    s_hi: f64,
    offset: &WorldOffset,
) -> (Option<Mesh>, Vec<Vec3>) {
    use super::hazard_dress::{closed_lane_stops, LANTERN_HALF, LANTERN_Y};
    let mut m = FlatMesh::new();
    let mut lights = Vec::new();
    for face in closed_lane_stops(seg, s_lo, s_hi) {
        let f = seg.eval(face + super::hazard_dress::LANTERN_BACK);
        let mid = f.pos + f.up * (LANTERN_Y.0 + LANTERN_Y.1) * 0.5;
        m.obb(
            offset.render(mid),
            (f.right * LANTERN_HALF).as_vec3(),
            (f.up * (LANTERN_Y.1 - LANTERN_Y.0) * 0.5).as_vec3(),
            (f.tangent * LANTERN_HALF).as_vec3(),
            Color::WHITE,
        );
        lights.push(offset.render(mid - f.tangent * 0.6 + f.up * 0.2));
    }
    ((!m.is_empty()).then(|| m.build()), lights)
}

/// Half the width, half the height and the depth of a lamp's housing.
const LAMP_BOX: (f64, f64, f64) = (0.13, 0.16, 0.22);

/// Where a wall lamp hangs: on the wall that lies `toward` from `eye`, at the flattest place
/// within half a metre along the track (`along`) and a hand up or down, the nominal one if the
/// wall is flat enough there. The rock is stepped, and a ledge beside the lamp's middle covered
/// a corner of it or left it hanging off the wall (fault hunt, 2026-12-24).
fn lamp_wall(
    fd: &DensityField,
    eye: DVec3,
    toward: DVec3,
    along: DVec3,
    up: DVec3,
) -> Option<DVec3> {
    let reach = fd.carve.reach + 1.0;
    let mut best: Option<(f64, DVec3)> = None;
    for (da, du) in [
        (0.0, 0.0),
        (0.2, 0.0),
        (-0.2, 0.0),
        (0.0, 0.2),
        (0.0, -0.2),
        (0.4, 0.0),
        (-0.4, 0.0),
        (0.4, 0.2),
        (-0.4, 0.2),
        (0.4, -0.2),
        (-0.4, -0.2),
    ] {
        let Some(hit) = fd.wall_hit(eye + along * da + up * du, toward, reach) else {
            continue;
        };
        // How far the wall behind the housing's corners lies from the wall behind its middle.
        let out = 0.8;
        let uneven = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
            .into_iter()
            .map(|(u, v)| {
                let p = hit + along * (u * LAMP_BOX.0) + up * (v * LAMP_BOX.1) - toward * out;
                fd.wall_hit(p, toward, out * 2.0)
                    .map_or(out, |h| (h.distance(p) - out).abs())
            })
            .fold(0.0, f64::max);
        // (A nominal place that will do is not left for one a little flatter.)
        if best.is_none_or(|(b, _)| uneven < b - 0.02) {
            best = Some((uneven, hit));
        }
        if uneven < 0.12 {
            break;
        }
    }
    best.map(|(_, hit)| hit)
}

/// The frame a trestle's lamp post is built in (along, right, up): upright along the track, as
/// the trestle's posts under it are (user, 2026-12-24: on a drop it leaned downhill with the
/// track), and leaning with the bank, so the lamp stays on its post on a banked bend (R10, the
/// user's note 6).
fn lamp_post_frame(f: &minecart_gen::track::Frame) -> (DVec3, DVec3, DVec3) {
    let flat = DVec3::new(f.tangent.x, 0.0, f.tangent.z).normalize_or_zero();
    if flat == DVec3::ZERO {
        return (f.tangent, f.right, f.up);
    }
    let (right, up) = level_basis(f.tangent);
    let (cos, sin) = (f.up.dot(up), f.up.dot(right));
    (
        flat,
        right * cos - DVec3::Y * sin,
        DVec3::Y * cos + right * sin,
    )
}

/// Wall lamps every `LAMP_SPACING` metres, alternating sides, hung on the tube wall at
/// `LAMP_HEIGHT`, or on the rock where the terrain field has a wall there (R8: a ray from the
/// axis finds the carved surface), on a set's post in a timbered stretch, and in a hall on a
/// post standing on the cap end of every [`LAMP_BENT_EVERY`]-th trestle bent (R10 fix, user's
/// notes 4, 6, 7 and 11 of 2026-12-17: "lots of lanterns aren't connected to any other
/// timber"; no post stands between bents). Returns the housings, the lamp posts and the light
/// positions (render space).
fn build_lamps(
    seg: &Segment,
    s0: f64,
    s1: f64,
    sibling: Option<&Siblings>,
    field: Option<&DensityField>,
    space: &Opens,
    offset: &WorldOffset,
) -> (Mesh, Mesh, Vec<Vec3>) {
    use super::ballast::{bent_pitch, caverns_between, cross_beams, BENT_LINK};
    use super::frames::{frame_s_near, post_xs, set_stands};
    use super::timber::{beam, timber_color, CAP_HALF, TIE_UNDERSIDE, TIMBER};
    let mut m = FlatMesh::new();
    let mut posts = FlatMesh::new();
    let mut lights = Vec::new();
    // A lamp: where its housing's back sits, the frame the housing is built in (level on a
    // wall or a set's post, the track's own on a trestle post), and how far in its light is.
    struct Spot {
        base: DVec3,
        tangent: DVec3,
        inward: DVec3,
        up: DVec3,
        light_in: f64,
        s: f64,
        /// On the rock, not on a post.
        wall: bool,
    }
    let mut spots: Vec<Spot> = Vec::new();
    // Lamps whose nominal spot lies a set's half-pitch outside the chunk may snap into it.
    let mut k = ((s0 - super::frames::FRAME_SPACING) / LAMP_SPACING).ceil() as i64;
    // Lateral position of the wall at the lamp height (circle around the tube axis).
    let dy = LAMP_HEIGHT - TUBE_AXIS_HEIGHT;
    let wall_x = (TUBE_RADIUS * TUBE_RADIUS - dy * dy).sqrt();
    while (k as f64) * LAMP_SPACING < s1 + super::frames::FRAME_SPACING {
        let nominal = k as f64 * LAMP_SPACING;
        k += 1;
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        // Where this lamp hangs: a set's post or a wall; none in a sky cut, and a hall's lamps
        // stand on its bents (below).
        let open = space.open_kind(seg, nominal);
        let framed = frame_s_near(nominal, space);
        let s = framed.unwrap_or(nominal);
        if s < s0 || s >= s1 || !seg.contains(s) || open.is_some() {
            continue;
        }
        // Under one set for all the tracks of a sheet, the lamps are the set's.
        if seg.show == Show::Drawn && framed.is_some() && seg.sets.is_none() {
            continue;
        }
        let f = seg.eval(s);
        let (right, up) = level_basis(f.tangent);
        let mut light_in = LAMP_LIGHT_IN;
        let mut wall = false;
        let base = if framed.is_some() && set_stands(seg, s, sibling, field, space) {
            light_in = LAMP_LIGHT_IN_POST;
            let x = post_xs(seg, s)[usize::from(side > 0.0)];
            f.pos + up * LAMP_HEIGHT + right * (x - side * TIMBER * 0.5)
        } else if let Some(fd) = field {
            // On the rock the field has there; where it has none within reach (the tunnel has
            // opened into a hall that curls back over it) there is no wall to hang a lamp on.
            let eye = f.pos + up * LAMP_HEIGHT;
            let Some(hit) = lamp_wall(fd, eye, right * side, f.tangent, up) else {
                continue;
            };
            wall = true;
            hit - right * (side * 0.03)
        } else {
            f.pos + up * LAMP_HEIGHT + right * (side * (wall_x - 0.05))
        };
        spots.push(Spot {
            base,
            tangent: f.tangent,
            inward: -right * side,
            up,
            light_in,
            s,
            wall,
        });
    }
    // Halls: a lamp post on the cap end of every `LAMP_BENT_EVERY`-th bent, over the bent's
    // outer post, alternating sides, the housing built in the track's banked frame with it
    // (R10 fix, user's note 6: the housing floated off the post on a banked sweeper).
    for sp in caverns_between(seg, space, s0, s1) {
        let (pitch, n) = bent_pitch(&sp);
        // A support of the yard's has its beams where it needs them: there the post stands on
        // the nearest one, and one post to a beam.
        let beams = cross_beams(seg, &sp, sibling, field, space);
        // (No post on the side a frame has lost under a missing rail.)
        let bites = super::ballast::bites(seg, space);
        let mut last = f64::NEG_INFINITY;
        for kb in (0..=n).step_by(LAMP_BENT_EVERY) {
            let mut s = sp.s0 + kb as f64 * pitch;
            // How far to each side the beam it stands on reaches: over the game's own trestle
            // the frame's cap, which may carry other tracks beside this one.
            let reach = match &beams {
                Some(beams) => {
                    let near =
                        (beams.iter()).min_by(|a, b| (a.s - s).abs().total_cmp(&(b.s - s).abs()));
                    let Some(near) = near.filter(|b| b.s - last > 0.5) else {
                        continue;
                    };
                    (s, last) = (near.s, near.s);
                    near.reach
                }
                None => {
                    let over = match sibling {
                        Some(sib) => sib.stands_under(seg, s, BENT_LINK),
                        None => Some((0.0, 0.0)),
                    };
                    let Some((x0, x1)) = over else {
                        continue;
                    };
                    (x0 - CAP_HALF, x1 + CAP_HALF)
                }
            };
            if s < s0 || s >= s1 || !seg.contains(s) {
                continue;
            }
            let side = if (kb / LAMP_BENT_EVERY as u64).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            if bites.iter().any(|b| b.takes_frame(s) && b.side == side) {
                continue;
            }
            let f = seg.eval(s);
            // (A bracket's beam runs on into the wall: beside the track is far enough.)
            let tracks = match sibling {
                Some(sib) => sib.stands_under(seg, s, BENT_LINK).unwrap_or_default(),
                None => (0.0, 0.0),
            };
            let x = if side > 0.0 {
                reach.1.min(tracks.1 + CAP_HALF) - 0.1
            } else {
                reach.0.max(tracks.0 - CAP_HALF) + 0.1
            };
            let foot = f.pos + f.right * x + f.up * (TIE_UNDERSIDE - 0.12);
            // The post and its lamp: upright along the track, leaning only with the bank.
            let (post_tangent, post_right, post_up) = lamp_post_frame(&f);
            let under = TIE_UNDERSIDE - 0.12;
            let top = foot + post_up * (LAMP_HEIGHT + 0.25 - under);
            let base = foot + post_up * (LAMP_HEIGHT - under) - post_right * (side * 0.08);
            // No post on a fork piece's merged span or a Trap (as for the housing below).
            if is_trap(seg) || sibling.is_some_and(|sib| !sib.is_default || sib.contains(base, s)) {
                continue;
            }
            beam(
                &mut posts,
                offset,
                top,
                foot,
                post_right,
                0.16,
                0.16,
                timber_color(seg.id.0, 9000 + sp.index * 2 + kb, 50),
            );
            spots.push(Spot {
                base,
                tangent: post_tangent,
                inward: -post_right * side,
                up: post_up,
                light_in: LAMP_LIGHT_IN_POST,
                s,
                wall: false,
            });
        }
    }
    for spot in spots {
        let Spot {
            base,
            tangent,
            inward,
            up,
            light_in,
            s,
            wall,
        } = spot;
        // No lamp on a wall that the fork merged away (it would float inside the other tube),
        // none at all on the non-default branch's fork piece (the lit way is the default), and
        // none along a Trap branch (SPEC §5.4: the tell from the frog on, R6).
        // A wide set's posts stand outside all the tracks, whoever's tube they are in.
        let on_wide_set = seg.sets.is_some_and(|w| s >= w.s0 && s < w.s1);
        // Nor where the other line's tunnel opens at a level crossing.
        if is_trap(seg)
            || at_crossing(seg, s, TUBE_RADIUS + 0.5)
            || (!on_wide_set && sibling.is_some_and(|sib| !sib.is_default || sib.contains(base, s)))
        {
            continue;
        }
        // Housing: a small box sticking 0.22 m out of the wall.
        let (hw, hh, hd) = LAMP_BOX;
        // (The fault hunt lists a wall lamp's housing: is it on the rock as drawn?)
        #[cfg(test)]
        if wall {
            let (a, b) = (base, base + inward * hd);
            super::timber::drawn::note_as("lamps", a, b, up, 2.0 * hw, 2.0 * hh);
        }
        #[cfg(not(test))]
        let _ = wall;
        let corner =
            |a: f64, b: f64, c: f64| offset.render(base + tangent * a + up * b + inward * c);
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
        lights.push(offset.render(base + inward * (hd + light_in)));
    }
    if m.is_empty() {
        let p = offset.render(seg.samples[0].frame.pos);
        m.tri(
            p,
            p + Vec3::X * 1e-2,
            p + Vec3::Y * 1e-2,
            Color::BLACK,
            p + Vec3::Z,
        );
    }
    let posts = if posts.is_empty() {
        empty_mesh(seg, offset)
    } else {
        posts.build()
    };
    (m.build(), posts, lights)
}

/// In a hall a lamp stands on every this many-th trestle bent (16 m at the 4 m bent pitch).
pub const LAMP_BENT_EVERY: usize = 4;

/// How far a wall lamp's light sits in from its housing's face (R10 lamp fix), and from a
/// post's.
pub const LAMP_LIGHT_IN: f64 = 1.2;
pub const LAMP_LIGHT_IN_POST: f64 = 0.6;
/// The light's source radius: a soft source, not a point in the facets.
pub const LAMP_SOURCE_RADIUS: f32 = 0.15;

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
    tube_ring_pit(pos, tangent, 0.0)
}

/// [`tube_ring`] with the floor dropped by `pit` metres (the chasm under a full gap, R6): the
/// floor midpoint and the two floor-chord ends sink by the full depth, their neighbours by
/// half, so the pit reads as a trench the width of the floor.
pub fn tube_ring_pit(pos: DVec3, tangent: DVec3, pit: f64) -> Vec<DVec3> {
    let (right, up) = level_basis(tangent);
    let centre = pos + up * TUBE_AXIS_HEIGHT;
    let floor_dy = TUBE_FLOOR - TUBE_AXIS_HEIGHT; // relative to the axis, negative
    let theta_f = (floor_dy / TUBE_RADIUS).asin();
    let theta_l = std::f64::consts::PI - theta_f;
    let mut pts = Vec::with_capacity(TUBE_ARC_POINTS + 1);
    for i in 0..TUBE_ARC_POINTS {
        let t = i as f64 / (TUBE_ARC_POINTS - 1) as f64;
        let a = theta_f + (theta_l - theta_f) * t;
        let mut p = centre + (right * a.cos() + up * a.sin()) * TUBE_RADIUS;
        if pit > 0.0 {
            if i == 0 || i == TUBE_ARC_POINTS - 1 {
                p -= up * pit;
            } else if i == 1 || i == TUBE_ARC_POINTS - 2 {
                p -= up * (pit * 0.5);
            }
        }
        pts.push(p);
    }
    pts.push(centre + up * (floor_dy - pit));
    pts
}

/// Merge one ring of tube A with the sibling tube B at the same arc length (SPEC R5 "the fork
/// reads as one widening cave"): every ring point of A that lies inside B is snapped to the
/// nearer of the two points where the circles intersect (the pinch in the ceiling, and the one
/// below, clamped to the floor, which is the shared floor's midpoint), and flagged. Quads whose
/// four corners are all flagged are dropped (B draws that surface). Both tubes compute the same
/// intersection points from the same two axes, so their bridging quads meet. Where the tubes
/// coincide exactly (the frog ring) a point on B's boundary counts as inside when it is on the
/// sibling's side, so each tube keeps its own half and the shared top point.
fn merge_ring(
    ring: &mut [DVec3],
    pushed: &mut [bool],
    axis_a: DVec3,
    t_a: DVec3,
    axis_b: DVec3,
    t_b: DVec3,
    sibling_dir: DVec3,
) {
    let t_avg = (t_a + t_b).normalize_or_zero();
    let mut d = axis_b - axis_a;
    d -= t_avg * d.dot(t_avg);
    let sep = d.length();
    if sep >= 2.0 * TUBE_RADIUS {
        return;
    }
    let (_, up) = level_basis(t_avg);
    let mid = axis_a + d * 0.5;
    let half = sep * 0.5;
    let h = (TUBE_RADIUS * TUBE_RADIUS - half * half).max(0.0).sqrt();
    let floor_dy = TUBE_FLOOR - TUBE_AXIS_HEIGHT;
    let upper = mid + up * h;
    let lower = mid + up * (-h).max(floor_dy);
    let sib_dir = if sep > 1e-6 { d / sep } else { sibling_dir };
    for (q, flag) in ring.iter_mut().zip(pushed.iter_mut()) {
        let rel = *q - axis_b;
        let dist = (rel - t_b * rel.dot(t_b)).length();
        let inside = dist < TUBE_RADIUS - 1e-6
            || (dist < TUBE_RADIUS + 1e-6 && (*q - axis_a).dot(sib_dir) > 1e-6);
        if inside {
            *flag = true;
            *q = if q.distance_squared(upper) <= q.distance_squared(lower) {
                upper
            } else {
                lower
            };
        }
    }
}

/// One ring of a segment's tube in generation space: arc length, the points, the axis point
/// and, per point, whether a fork merge snapped it onto the sibling's outline.
pub struct TubeRing {
    /// Arc length of the ring (read by the ring dump in the tests).
    #[allow(dead_code)]
    pub s: f64,
    pub points: Vec<DVec3>,
    pub axis: DVec3,
    pub pushed: Vec<bool>,
}

/// The tube rings of a chunk, merged with the sibling tube at a fork and tapered toward a stub's
/// closing wall.
pub fn tube_rings(seg: &Segment, samples: &[Sample], sibling: Option<&Siblings>) -> Vec<TubeRing> {
    let idx = ring_indices(samples.len(), TUBE_RING_STEP);
    idx.iter()
        .map(|&i| {
            let smp = &samples[i];
            let f = &smp.frame;
            let mut ring = tube_ring_pit(f.pos, f.tangent, pit_depth(seg, smp.s));
            let (right, up) = level_basis(f.tangent);
            let axis = f.pos + up * TUBE_AXIS_HEIGHT;
            let mut pushed = vec![false; ring.len()];
            if let Some(sibs) = sibling {
                // Merge with every sibling tube, nearest axis first (a three-way's straight
                // sits between its two sides).
                let mut others: Vec<(f64, DVec3, DVec3, DVec3)> = sibs
                    .segs
                    .iter()
                    .filter_map(|sib| {
                        let (axis_b, t_b) = axis_at(sib, smp.s)?;
                        // Where the sibling goes, for the frog ring where the axes coincide:
                        // taken from the axes a few metres on (never from a sign convention;
                        // a wrong sign here fans a wall across the tunnel at the frog).
                        let ahead = smp.s + 4.0;
                        let dir = axis_at(sib, ahead)
                            .filter(|_| seg.contains(ahead))
                            .map(|(axis_b2, _)| {
                                let f2 = seg.eval(ahead);
                                let (_, up2) = level_basis(f2.tangent);
                                let d = axis_b2 - (f2.pos + up2 * TUBE_AXIS_HEIGHT);
                                (d - f.tangent * d.dot(f.tangent)).normalize_or_zero()
                            })
                            .filter(|d| d.length_squared() > 0.5)
                            .unwrap_or(right * sibs.dir_sign(sib, seg, smp.s));
                        Some((axis.distance(axis_b), axis_b, t_b, dir))
                    })
                    .collect();
                others.sort_by(|a, b| a.0.total_cmp(&b.0));
                for (_, axis_b, t_b, dir) in others {
                    merge_ring(&mut ring, &mut pushed, axis, f.tangent, axis_b, t_b, dir);
                }
            }
            TubeRing {
                s: smp.s,
                points: ring,
                axis,
                pushed,
            }
        })
        .collect()
}

fn build_tube(
    seg: &Segment,
    samples: &[Sample],
    sibling: Option<&Siblings>,
    offset: &WorldOffset,
) -> Mesh {
    // Side by side the tubes would stand in each other's way; there is only the rock.
    if seg.show == Show::Drawn {
        return empty_mesh(seg, offset);
    }
    let mut m = FlatMesh::new();
    let rings: Vec<(Vec<Vec3>, Vec3, Vec<bool>)> = tube_rings(seg, samples, sibling)
        .into_iter()
        .map(|r| {
            (
                r.points.into_iter().map(|p| offset.render(p)).collect(),
                offset.render(r.axis),
                r.pushed,
            )
        })
        .collect();
    let n = rings[0].0.len();
    for (r, w) in rings.windows(2).enumerate() {
        let (a, axis_a, pa) = &w[0];
        let (b, axis_b, pb) = &w[1];
        let toward = (*axis_a + *axis_b) * 0.5;
        for k in 0..n {
            let k2 = (k + 1) % n;
            if pa[k] && pa[k2] && pb[k] && pb[k2] {
                continue;
            }
            // A Trap's tunnel is darker and browner from the frog on: the collapse is
            // visible in the rock itself, not only in the track (R6 tell).
            let color = if is_trap(seg) {
                let g = (0.34 + 0.05 * jitter(seg.id.0, r as u64, k as u64)).clamp(0.0, 1.0);
                Color::srgb(g * 1.04, g * 0.96, g * 0.88)
            } else {
                jittered_grey(0.5, 0.06, seg.id.0, r as u64, k as u64)
            };
            m.quad(a[k], a[k2], b[k2], b[k], color, toward);
        }
    }
    // A stub simply ends: the tunnel runs on into the dark (user, R5: no need for a wall). A
    // Trap's collapsed end is closed by a dark wall (R6; the rock's scree slope with terrain).
    let is_end_chunk = samples[samples.len() - 1].s >= seg.s_end() - 1e-9;
    if is_end_chunk && seg.ends_dead() && seg.hazards.iter().any(|h| h.kind == HazardKind::DeadEnd)
    {
        let f = seg.eval(seg.s_end());
        let wall_s = wall_s(seg);
        let ring: Vec<Vec3> = tube_ring(f.pos + f.tangent * wall_s, f.tangent)
            .into_iter()
            .map(|p| offset.render(p))
            .collect();
        let last: Vec<Vec3> = rings[rings.len() - 1].0.clone();
        let (_, up) = level_basis(f.tangent);
        let axis_w = offset.render(f.pos + f.tangent * wall_s + up * TUBE_AXIS_HEIGHT);
        let toward = (rings[rings.len() - 1].1 + axis_w) * 0.5;
        let n = ring.len();
        for k in 0..n {
            let k2 = (k + 1) % n;
            let color = jittered_grey(0.42, 0.06, seg.id.0, 9000 + k as u64, 1);
            m.quad(last[k], last[k2], ring[k2], ring[k], color, toward);
        }
        let dark = jittered_grey(0.16, 0.04, seg.id.0, 9001, 2);
        m.polygon(&ring, dark, axis_w - f.tangent.as_vec3() * 10.0);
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

pub fn steel_shade(base: f32, a: u64, b: u64, c: u64) -> Color {
    let g = (base + STEEL_JITTER * jitter(a, b, c)).clamp(0.0, 1.0);
    Color::srgb(g, g, g * 1.06)
}

/// The I-profile of a rail as a closed loop of (lateral offset from the rail centre, height, shade
/// of the face that starts at this point). Winding is the same for both rails; `outward` for each
/// face is taken from the profile's own 2-D normal so the web and undersides face the right way
/// (the profile is concave, so "away from the centre" would be wrong).
fn rail_profile() -> [(f64, f64, f32); 12] {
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
    [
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
    ]
}

/// The bent lengths of a segment's rails alone ([`super::hazard_dress::bent_rails`]).
pub(super) fn draw_bent_rails(
    m: &mut FlatMesh,
    seg: &Segment,
    bites: &[minecart_gen::bite::Bite],
    offset: &WorldOffset,
) {
    let (profile, all) = (rail_profile(), (f64::NEG_INFINITY, f64::INFINITY));
    for side in [-1.0, 1.0] {
        for bent in super::hazard_dress::bent_rails(seg, side, all.0, all.1, bites) {
            sweep_bent_rail(m, seg, &bent, side, &profile, offset);
        }
    }
}

pub(super) fn build_rails(
    seg: &Segment,
    samples: &[Sample],
    sibling: Option<&Siblings>,
    bites: &[minecart_gen::bite::Bite],
    offset: &WorldOffset,
) -> Mesh {
    let mut m = FlatMesh::new();
    let idx = ring_indices(samples.len(), RAIL_STEP);
    if idx.len() < 2 {
        return empty_mesh(seg, offset);
    }
    let (s_lo, s_hi) = (samples[0].s, samples[samples.len() - 1].s);
    let profile = rail_profile();
    let n = profile.len();
    // 2-D outward normal of the face from point k to k+1 (loop is counter-clockwise in (x, y)).
    let normal2 = |k: usize| -> (f64, f64) {
        let (x0, y0, _) = profile[k];
        let (x1, y1, _) = profile[(k + 1) % n];
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len = (dx * dx + dy * dy).sqrt().max(1e-9);
        (dy / len, -dx / len)
    };
    let dead_end = seg.ends_dead() && seg.hazards.iter().any(|h| h.kind == HazardKind::DeadEnd);
    for (si, side) in [-1.0, 1.0].into_iter().enumerate() {
        let x0 = side * GAUGE_HALF;
        // Where this rail is missing (R6 gap hazards, and a switch's inner rail before it is
        // clear of its sibling's and before each frog, see `RAIL_SPLIT_SEP`): the ring arc
        // lengths, with every gap boundary inside the chunk inserted exactly, split into runs
        // where the rail exists. The node void starts a hair before the segment so the first
        // ring is never a cap.
        let gaps = rail_voids(seg, sibling, side);
        let mut ring_s: Vec<f64> = idx.iter().map(|&i| samples[i].s).collect();
        for &(a, b) in &gaps {
            for s in [a, b] {
                if s > s_lo + 1e-6 && s < s_hi - 1e-6 {
                    ring_s.push(s);
                }
            }
        }
        ring_s.sort_by(f64::total_cmp);
        ring_s.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        let present = |s: f64| !gaps.iter().any(|&(a, b)| s > a && s < b);
        let mut runs: Vec<Vec<f64>> = Vec::new();
        let mut cur: Vec<f64> = Vec::new();
        for w in ring_s.windows(2) {
            if present((w[0] + w[1]) * 0.5) {
                if cur.is_empty() {
                    cur.push(w[0]);
                }
                cur.push(w[1]);
            } else if cur.len() >= 2 {
                runs.push(std::mem::take(&mut cur));
            } else {
                cur.clear();
            }
        }
        if cur.len() >= 2 {
            runs.push(cur);
        }
        for run in runs {
            let rings: Vec<(Vec<Vec3>, Vec3, Vec3, u64)> = run
                .iter()
                .enumerate()
                .map(|(r, &s)| {
                    let f = seg.eval(s);
                    let (mut dx, mut dy) = rail_wobble(s, side);
                    let (kx, ky) = trap_rail_offset(seg, s, side);
                    dx += kx;
                    dy += ky;
                    let rr = (s * 2.0).round() as u64;
                    let nick = jitter(seg.id.0, rr, 11 + si as u64) > 1.0 - 2.0 * RAIL_NICK_CHANCE;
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
                    let color =
                        steel_shade(profile[k].2, seg.id.0, *r * 16 + k as u64, 3 + si as u64);
                    let (nx, ny) = normal2(k);
                    let outward = *right * nx as f32 + *up * ny as f32;
                    let face_c = (a[k] + a[k2] + b[k2] + b[k]) / 4.0;
                    m.quad(a[k], a[k2], b[k2], b[k], color, face_c + outward);
                }
            }
            // Cap the rail where it stops at a gap or at a dead end (a rusty cut face).
            let s_first = run[0];
            let s_last = run[run.len() - 1];
            let cap = |m: &mut FlatMesh, pts: &[Vec3], s: f64, forward: bool| {
                let f = seg.eval(s);
                let c = pts.iter().sum::<Vec3>() / pts.len() as f32;
                let dir = f.tangent.as_vec3() * if forward { 1.0 } else { -1.0 };
                m.polygon(
                    pts,
                    steel_shade(0.3, seg.id.0, (s * 4.0) as u64, 7),
                    c + dir,
                );
            };
            if gaps.iter().any(|&(_, b)| (s_first - b).abs() < 1e-6) {
                cap(&mut m, &rings[0].0, s_first, false);
            }
            if gaps.iter().any(|&(a, _)| (s_last - a).abs() < 1e-6)
                || (dead_end && (s_last - seg.s_end()).abs() < 1e-6)
            {
                cap(&mut m, &rings[rings.len() - 1].0, s_last, true);
            }
        }
        // Round `obstacles`: what a boulder made of this rail, and its bent ends where it
        // is missing.
        let (lo, hi) = whole_at_the_ends(seg, s_lo, s_hi);
        for bent in super::hazard_dress::bent_rails(seg, side, lo, hi, bites) {
            sweep_bent_rail(&mut m, seg, &bent, side, &profile, offset);
        }
    }
    if m.is_empty() {
        return empty_mesh(seg, offset);
    }
    m.build()
}

/// The ballast bed (`BallastLook`): a trapezoid strip extruded along the chunk at the rail
/// ring spacing, top and two shoulders (no underside), stopped where both rails stop (a full
/// gap) and peeled off the default route like the rails at a fork. A non-default branch's bed
/// sits a touch lower so the two tops never z-fight where they still overlap near the frog.
pub(super) fn build_ties(
    seg: &Segment,
    s0: f64,
    s1: f64,
    sibling: Option<&Siblings>,
    bites: &[minecart_gen::bite::Bite],
    offset: &WorldOffset,
) -> Mesh {
    let mut m = FlatMesh::new();
    // The neighbours as each of them sees this segment and the others, for their rails.
    let views: Vec<(SegmentId, Siblings)> = match sibling {
        Some(sibs) if sibs.sheet_voids.is_some() => {
            let here = |o: &&&Segment| o.s_end() > s0 - 1.0 && o.s_start() < s1 + 1.0;
            let tracks: Vec<&Segment> = sibs.sheet.iter().filter(here).copied().collect();
            tracks
                .iter()
                .map(|o| {
                    let others = tracks.iter().copied().filter(|x| x.id != o.id);
                    let others = others.chain(std::iter::once(seg)).collect();
                    (o.id, Siblings::on_sheet(o, others))
                })
                .collect()
        }
        Some(sibs) if sibs.is_default => sibs
            .segs
            .iter()
            .map(|sib| {
                let others = sibs.segs.iter().copied().filter(|o| o.id != sib.id);
                let view = Siblings {
                    segs: others.chain(std::iter::once(seg)).collect(),
                    side: sib.branch.map_or(0.0, |b| b.route.sign()),
                    is_default: sib.branch.is_some_and(|b| b.default),
                    sheet_voids: None,
                    sheet: Vec::new(),
                };
                (sib.id, view)
            })
            .collect(),
        _ => Vec::new(),
    };
    // Each tie's number, where it lies, and how far it reaches under the other line of a level
    // crossing.
    let mut ties: Vec<(u64, f64, (f64, f64))> = Vec::new();
    let mut k = (s0 / TIE_SPACING).ceil() as i64;
    while (k as f64) * TIE_SPACING < s1 {
        let kk = k as u64;
        k += 1;
        let s = kk as f64 * TIE_SPACING + TIE_S_JITTER * jitter(seg.id.0, kk, 1) as f64;
        if let Some(s) = tie_place(seg, s) {
            ties.push((kk, s.clamp(seg.s_start(), seg.s_end()), (0.0, 0.0)));
        }
    }
    if let Some(c) = seg.crossed.filter(|c| c.ties) {
        for (i, t) in crossing_ties(c.angle).into_iter().enumerate() {
            let s = c.s + t.along;
            if s >= s0 && s < s1 {
                ties.push((CROSSING_TIE_NO + i as u64, s, (t.left, t.right)));
            }
        }
    }
    for (kk, s, over) in ties {
        let rnd = |n: u64| jitter(seg.id.0, kk, n) as f64;
        // Hazard tells (R6): ties go missing before a one-sided gap, only the kept rail's half
        // remains inside it, and a Trap branch's ties are gone or askew.
        let mut state = tie_state(seg, s, kk);
        // Over timber a bite runs through the ties: each one snapped along its round edge.
        let bite = bites.iter().find(|b| s >= b.s0 - 0.3 && s < b.s1 + 0.3);
        let edge = bite.and_then(|b| b.tie_reach(s));
        if let (Some(b), Some(_)) = (bite, edge) {
            state = TieState::Half(if b.side < 0.0 {
                Side::Right
            } else {
                Side::Left
            });
        }
        if state == TieState::Missing {
            continue;
        }
        let (extra_yaw, extra_sink, half_only) = match state {
            TieState::Askew { yaw, sink } => (yaw, sink, None),
            TieState::Half(side) => (0.25 * rnd(77), 0.02, Some(side)),
            _ => (0.0, 0.0, None),
        };
        // Switch timbers: while the branches are close, the default route's ties reach
        // across under the other branches' rails and the other branches draw none.
        let mut on_tie = Vec::new();
        if let Some(sibs) = sibling {
            let Some(on) = sibs.on_tie(seg, s) else {
                continue;
            };
            on_tie = on;
        }
        let (reach_left, reach_right) = reach_of(&on_tie);
        let (reach_left, reach_right) = (reach_left.max(over.0), reach_right.max(over.1));
        let f = seg.eval(s);
        // Yaw the tie a little in the rail plane.
        let yaw = TIE_YAW_JITTER * rnd(2) + extra_yaw;
        let right = f.right * yaw.cos() + f.tangent * yaw.sin();
        let along = -f.right * yaw.sin() + f.tangent * yaw.cos();
        // The wood palette every timber shares since the R10 fix pane (`timber::timber_color`).
        let color = super::timber::timber_color(seg.id.0, kk, 7);
        // Each end of the tie has its own overhang; a broken tie keeps one half (a splintered
        // stub just past the centre line).
        let mut half_w_l = TIE_HALF_WIDTH + TIE_WIDTH_JITTER * rnd(3) + reach_left;
        let mut half_w_r = TIE_HALF_WIDTH + TIE_WIDTH_JITTER * rnd(9) + reach_right;
        match half_only {
            Some(Side::Left) => half_w_r = edge.unwrap_or(0.1 + 0.08 * rnd(78).abs()),
            Some(Side::Right) => half_w_l = edge.unwrap_or(0.1 + 0.08 * rnd(78).abs()),
            None => {}
        }
        let thick = TIE_THICKNESS + TIE_THICKNESS_JITTER * rnd(4);
        let sink = TIE_SINK * rnd(5).abs() + extra_sink;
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
        // Rough-hewn top and sides; the bottom flat, seen from under a track (user, 2026-12-27).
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
        m.quad(b[0], b[1], b[2], b[3], color, corner(0.0, -1e3, 0.0));
        if let (Some(_), Some(half)) = (bite, half_only) {
            // Splinters at its broken end.
            let (sign, reach) = match half {
                Side::Left => (1.0, half_w_r),
                Side::Right => (-1.0, half_w_l),
            };
            let end = minecart_gen::bite::BrokenEnd {
                at: f.pos + right * (sign * reach) + f.up * ((yt + yb) * 0.5),
                dir: right * sign,
                across: along * TIE_HALF_LEN,
                up: f.up * (thick * 0.5),
                long: 0.14,
                seed: seg.place_seed(s) ^ kk,
            };
            super::timber::draw_broken(&mut m, offset, &[end]);
        }
        // Spike plates with two spikes wherever a rail crosses this timber (user, 2026-12-15,
        // "no spikes on one side of the track"): the segment's own rails where they exist
        // (not before an inner rail starts at a switch, not inside a rail gap, not on a
        // missing half), and on a switch timber the other routes' rails over the reach.
        let mut crossings: Vec<(f64, u64)> = Vec::new();
        for (si, side) in [-1.0, 1.0].into_iter().enumerate() {
            if matches!(
                (half_only, side < 0.0),
                (Some(Side::Left), false) | (Some(Side::Right), true)
            ) || !rail_present(seg, sibling, s, side)
            {
                continue;
            }
            crossings.push((side * GAUGE_HALF, si as u64));
        }
        for (n, (_, sib)) in on_tie.iter().enumerate() {
            let sf = sib.eval(s);
            let view = views.iter().find(|(id, _)| *id == sib.id).map(|(_, v)| v);
            for (si, side) in [-1.0, 1.0].into_iter().enumerate() {
                if !rail_present(sib, view, s, side) {
                    continue;
                }
                let x = (sf.pos + sf.right * (side * GAUGE_HALF) - f.pos).dot(right);
                let on_timber = x > -half_w_l + PLATE_HALF_X && x < half_w_r - PLATE_HALF_X;
                let on_own = crossings
                    .iter()
                    .any(|(cx, _)| (cx - x).abs() < 2.0 * PLATE_HALF_X);
                if on_timber && !on_own {
                    crossings.push((x, 2 + (n * 2 + si) as u64));
                }
            }
        }
        if let Some(c) = seg.crossed.filter(|_| over.0 + over.1 > 0.0) {
            for (n, rail) in [-1.0, 1.0].into_iter().enumerate() {
                let x = (rail * GAUGE_HALF + (s - c.s) * c.angle.sin()) / c.angle.cos();
                let on_timber = x > -half_w_l + PLATE_HALF_X && x < half_w_r - PLATE_HALF_X;
                let near = |cx: f64| (cx - x).abs() < 2.0 * PLATE_HALF_X;
                if on_timber && !crossings.iter().any(|(cx, _)| near(*cx)) {
                    crossings.push((x, 10 + n as u64));
                }
            }
        }
        for (x0, si) in crossings {
            let si = si as usize;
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
    }
    if m.is_empty() {
        // A segment shorter than a tie spacing still needs a valid (empty) mesh.
        return empty_mesh(seg, offset);
    }
    m.build()
}

/// The arc-length ranges where `seg`'s rail on `side` (−1 left, +1 right) is missing: the
/// rail gap hazards on that side and, at a switch, the inner rail's node and frog voids
/// (`Siblings::inner_rail_voids`). The node void opens a hair before the segment start.
pub(super) fn rail_voids(seg: &Segment, sibling: Option<&Siblings>, side: f64) -> Vec<(f64, f64)> {
    let mut gaps: Vec<(f64, f64)> = seg
        .hazards
        .iter()
        .filter_map(|h| match h.kind {
            HazardKind::OneSidedGap { side: gs } if (gs == Side::Left) == (side < 0.0) => {
                Some((h.s0, h.s1))
            }
            HazardKind::FullGap => Some((h.s0, h.s1)),
            _ => None,
        })
        .collect();
    gaps.extend(super::hazard_dress::rail_cuts(seg, side));
    gaps.extend(crossing_voids(seg, side));
    if let Some(sibs) = sibling {
        for (a, b) in sibs.inner_rail_voids(seg, side) {
            // One that begins with the segment opens a hair before it.
            let from_start = a - seg.s_start() < 1e-6;
            gaps.push((if from_start { a - 1.0 } else { a }, b));
        }
    }
    gaps
}

/// Does `seg`'s rail on `side` (−1 left, +1 right) exist at `s` (not in a gap hazard, not in a
/// switch's node or frog void)?
fn rail_present(seg: &Segment, sibling: Option<&Siblings>, s: f64, side: f64) -> bool {
    !rail_voids(seg, sibling, side)
        .iter()
        .any(|&(a, b)| s > a + 1e-6 && s < b - 1e-6)
}

/// The switch stand's two long ties: half the gap between them along the track, and how far
/// they run past the stand's post.
const STAND_HEADBLOCK_HALF_GAP: f64 = 0.16;
const STAND_HEADBLOCK_PAST: f64 = 0.3;

/// A railway switch stand beside the points (R6, user: "hard to know where the frog is"): a
/// steel post with a round target plate on top, on two long ties on the default route's left
/// at the frog. Real
/// switch furniture, static: a landmark, not a game cue (the lamps and blades of R5 were
/// dropped for being one).
///
/// It stands on the left, or on the right of a track that leaves its lane to the left.
pub(super) fn build_switch_stand(
    m: &mut FlatMesh,
    seg: &Segment,
    on_right: bool,
    offset: &WorldOffset,
) {
    let f = seg.eval(seg.s_start());
    // Tilted with its track, whose ties it is bolted to.
    let (right, up) = (f.right, f.up);
    let right = if on_right { -right } else { right };
    // The stand is bolted to two long ties (headblocks), as on a real railway, so it never
    // needs ground of its own: at a hall's mouth the floor is metres down beside the rails
    // (user, 2026-12-18: "the floating switch"). Their tops are 1 cm over the ties' so the
    // overlap at the ties' ends does not flicker.
    let top = -RAIL_HEIGHT + 0.01;
    let (x_in, x_out) = (
        TIE_HALF_WIDTH - 0.05,
        TIE_HALF_WIDTH + 0.55 + STAND_HEADBLOCK_PAST,
    );
    for (k, along) in [-STAND_HEADBLOCK_HALF_GAP, STAND_HEADBLOCK_HALF_GAP]
        .into_iter()
        .enumerate()
    {
        m.obb(
            offset.render(
                f.pos - right * ((x_in + x_out) * 0.5)
                    + up * (top - TIE_THICKNESS * 0.5)
                    + f.tangent * along,
            ),
            right.as_vec3() * ((x_out - x_in) * 0.5) as f32,
            up.as_vec3() * (TIE_THICKNESS * 0.5) as f32,
            f.tangent.as_vec3() * 0.11,
            super::timber::timber_color(seg.id.0, 7002, k as u64),
        );
    }
    let base = f.pos - right * (TIE_HALF_WIDTH + 0.55) + up * top;
    let steel = steel_shade(0.38, seg.id.0, 7001, 1);
    let post_h = 1.35;
    m.obb(
        offset.render(base + up * (post_h * 0.5)),
        right.as_vec3() * 0.045,
        up.as_vec3() * (post_h as f32 * 0.5),
        f.tangent.as_vec3() * 0.045,
        steel,
    );
    // A square base plate and the round target: a 12-gon disc facing along the track.
    m.obb(
        offset.render(base + up * 0.03),
        right.as_vec3() * 0.18,
        up.as_vec3() * 0.03,
        f.tangent.as_vec3() * 0.18,
        steel,
    );
    let centre = base + up * (post_h + 0.22);
    m.prism(
        offset.render(centre),
        f.tangent.as_vec3(),
        0.22,
        0.015,
        12,
        steel,
        Color::srgb(0.85, 0.82, 0.74),
    );
}

/// The hazard dressing of a chunk: the switch stand at a switch's points, the side obstacles
/// and a Trap's buffer stop. The floor-sitting props stand on the ground the field finds.
#[allow(clippy::too_many_arguments)]
fn build_dressing(
    seg: &Segment,
    s_lo: f64,
    s_hi: f64,
    sibling: Option<&Siblings>,
    field: Option<&DensityField>,
    space: &Opens,
    density: &minecart_gen::density::DensityParams,
    offset: &WorldOffset,
) -> Mesh {
    let floor = density.floor;
    let mut m = FlatMesh::new();
    if s_lo <= seg.s_start() + 1e-9 {
        if seg.branch.is_some_and(|b| b.default) {
            build_switch_stand(&mut m, seg, false, offset);
        } else if let Piece::Shift { across, .. } = seg.piece {
            // A change of lane, where it leaves a lane that runs on.
            let leaves = |sib: &&Segment| {
                is_lane(sib)
                    && sib.s_end() > seg.s_start() + 1.0
                    && separation(sib, seg, seg.s_start()) < 1e-3
            };
            if sibling.is_some_and(|sibs| sibs.segs.iter().any(leaves)) {
                build_switch_stand(&mut m, seg, across < 0.0, offset);
            }
        }
    }
    let ground = |s: f64, x: f64| super::ballast::ground_at(seg, s, x, field, space, floor);
    // R7: side obstacles (beams and rock spurs on the wall) and a Trap's buffer stop, as
    // oriented boxes in world space (the same boxes become the crash colliders).
    for prop in chunk_props(seg, s_lo, s_hi, &ground) {
        let (r, g, b) = prop.color;
        m.obb(
            offset.render(prop.centre),
            prop.hx.as_vec3(),
            prop.hy.as_vec3(),
            prop.hz.as_vec3(),
            Color::srgb(r, g, b),
        );
    }
    // Round `obstacles`: the boulders and the rocks that fell on one rail, of the mine's own
    // rock in the walls' own facets.
    let (lo, hi) = whole_at_the_ends(seg, s_lo, s_hi);
    for face in super::hazard_dress::rock_faces(seg, lo, hi, &ground) {
        let p = face.p.map(|q| offset.render(q));
        let mid = (p[0] + p[1] + p[2]) / 3.0;
        m.tri(
            p[0],
            p[1],
            p[2],
            fallen_rock_color(density, &face),
            mid + face.normal.as_vec3(),
        );
    }
    if m.is_empty() {
        return empty_mesh(seg, offset);
    }
    m.build()
}

/// The colour of a face of fallen rock: the walls' rock, each face a little different like
/// theirs, and darker at the foot where it stands in its own shade (the walls darken in
/// their corners the same way). No dirt lies on it: it has only just come down.
pub(super) fn fallen_rock_color(
    density: &minecart_gen::density::DensityParams,
    face: &super::hazard_dress::RockFace,
) -> Color {
    let jitter = 1.0 + density.color_jitter as f32 * face.tone;
    let shade = 1.0 - density.ao_strength as f32 * 0.6 * (1.0 - face.lift);
    let c = density.rock.map(|v| (v * jitter * shade).clamp(0.0, 1.0));
    Color::srgb(c[0], c[1], c[2])
}

/// A chunk's stretch, open at the segment's two ends: what lies a little before a segment's
/// first chunk or past its last is drawn by that chunk.
fn whole_at_the_ends(seg: &Segment, s_lo: f64, s_hi: f64) -> (f64, f64) {
    (
        if s_lo <= seg.s_start() + 1e-9 {
            f64::NEG_INFINITY
        } else {
            s_lo
        },
        if s_hi >= seg.s_end() - 1e-9 {
            f64::INFINITY
        } else {
            s_hi
        },
    )
}

/// A length of rail bent out of its line (a boulder's, or the end of a missing rail): the
/// rails' own section carried along it.
fn sweep_bent_rail(
    m: &mut FlatMesh,
    seg: &Segment,
    bent: &super::hazard_dress::Bent,
    side: f64,
    profile: &[(f64, f64, f32); 12],
    offset: &WorldOffset,
) {
    if bent.line.len() < 2 {
        return;
    }
    let n = profile.len();
    // Each point in the world, with the track's right and up there.
    let at: Vec<(DVec3, DVec3, DVec3)> = bent
        .line
        .iter()
        .map(|q| {
            let sc = q.z.clamp(seg.s_start(), seg.s_end());
            let f = seg.eval(sc);
            (
                f.pos + f.tangent * (q.z - sc) + f.right * q.x + f.up * q.y,
                f.right,
                f.up,
            )
        })
        .collect();
    let last = at.len() - 1;
    // The section's own sideways and up at each point: square to the rail as it runs there.
    let rings: Vec<(Vec<Vec3>, Vec3, Vec3, Vec3)> = (0..=last)
        .map(|i| {
            let (p, right, up) = at[i];
            let t = (at[(i + 1).min(last)].0 - at[i.saturating_sub(1)].0).normalize_or_zero();
            let across = (right - t * right.dot(t)).normalize_or_zero() * side;
            let mut over = across.cross(t).normalize_or_zero();
            if over.dot(up) < 0.0 {
                over = -over;
            }
            let pts = profile
                .iter()
                .map(|&(px, py, _)| offset.render(p + across * px + over * py))
                .collect();
            (pts, across.as_vec3(), over.as_vec3(), t.as_vec3())
        })
        .collect();
    let normal2 = |k: usize| -> (f32, f32) {
        let (x0, y0, _) = profile[k];
        let (x1, y1, _) = profile[(k + 1) % n];
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len = (dx * dx + dy * dy).sqrt().max(1e-9);
        ((dy / len) as f32, (-dx / len) as f32)
    };
    for (i, w) in rings.windows(2).enumerate() {
        let (a, across, over, _) = &w[0];
        let (b, _, _, _) = &w[1];
        for k in 0..n {
            let k2 = (k + 1) % n;
            let color = steel_shade(profile[k].2, bent.key, (i * 16 + k) as u64, 3);
            let (nx, ny) = normal2(k);
            let face_c = (a[k] + a[k2] + b[k2] + b[k]) / 4.0;
            m.quad(
                a[k],
                a[k2],
                b[k2],
                b[k],
                color,
                face_c + *across * nx + *over * ny,
            );
        }
    }
    // Its two ends: where it tore, rust.
    let rust = Color::srgb(0.36, 0.22, 0.15);
    for (ring, forward, torn) in [(&rings[0], -1.0, false), (&rings[last], 1.0, bent.torn)] {
        let c = ring.0.iter().sum::<Vec3>() / n as f32;
        let color = if torn {
            rust
        } else {
            steel_shade(0.3, bent.key, 77, 7)
        };
        m.polygon(&ring.0, color, c + ring.3 * forward);
    }
}

/// A valid mesh with (almost) nothing in it, for chunks that draw no geometry: one centimetre
/// sliver (a 1 mm one rounded to a zero-area triangle in f32, which `FlatMesh::tri` drops,
/// leaving a mesh with no vertices that Bevy warns about every frame; seen on Gaia, R6).
pub fn empty_mesh(seg: &Segment, offset: &WorldOffset) -> Mesh {
    let mut m = FlatMesh::new();
    let p = offset.render(seg.samples[0].frame.pos);
    m.tri(
        p,
        p + Vec3::X * 1e-2,
        p + Vec3::Y * 1e-2,
        Color::BLACK,
        p + Vec3::Z,
    );
    m.build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::mesh::VertexAttributeValues;
    use minecart_gen::space::SpaceLayout;
    use minecart_gen::space::SpaceParams;
    use minecart_gen::track::NodeKind;

    /// A layout with no open spans (the tests below look at the tunnel pieces).
    fn no_space() -> SpaceLayout {
        SpaceLayout::new(
            1,
            SpaceParams {
                enabled: false,
                ..SpaceParams::default()
            },
        )
    }

    /// Switches are drawn as a turnout set to nothing in particular (user, 2026-12-15): every
    /// route's outer rail runs through the node, every inner rail starts 12 cm clear of its
    /// sibling, a few metres on, default or not; the choice locks at the node.
    #[test]
    fn the_switch_read_latches_the_last_lean_past_the_deadzone() {
        let dz = 0.12;
        let mut trace: VecDeque<(f64, f64, f64)> = VecDeque::new();
        // Nothing in the window: the signal as it is.
        assert_eq!(latched_lean(&trace, 0.05, dz), 0.05);
        assert_eq!(latched_lean(&trace, -0.5, dz), -0.5);
        // A full left lean 0.3 s ago, eased to nothing at the node: still left.
        for k in 0..TRACE_STEPS {
            let lean = if k < 24 { -1.0 } else { 0.0 };
            trace.push_back((0.0, lean, 0.0));
        }
        assert_eq!(latched_lean(&trace, 0.0, dz), -1.0);
        // A later lean the other way past the deadzone wins over the earlier one.
        trace.pop_front();
        trace.push_back((0.0, 0.3, 0.0));
        assert_eq!(latched_lean(&trace, 0.06, dz), 0.3);
        // Inside the deadzone throughout: the current signal, which the switch treats as the
        // default.
        let quiet: VecDeque<(f64, f64, f64)> = (0..TRACE_STEPS).map(|_| (0.0, 0.1, 0.0)).collect();
        assert_eq!(latched_lean(&quiet, 0.1, dz), 0.1);
    }

    #[test]
    fn switch_outer_rails_run_through_and_inner_rails_start_at_the_split() {
        let mut track = Track::new();
        let mut planner = Planner::new(1, PlanParams::default());
        planner.plan_to(&mut track, 200.0);
        planner.extend_to(&mut track, 1500.0);
        let sw = *track.next_switch().expect("an open switch within 1500 m");
        assert_eq!(decision_s(&track, &sw), sw.frog_s);
        let mut inner_total = 0;
        let routes: Vec<_> = sw.routes().collect();
        for (_, id) in &routes {
            let seg = track.segment_by_id(*id).unwrap();
            let b = seg.branch.unwrap();
            let sibs = Siblings {
                segs: b
                    .siblings()
                    .filter_map(|id| track.segment_by_id(id))
                    .collect(),
                side: b.route.sign(),
                is_default: b.default,
                sheet_voids: None,
                sheet: Vec::new(),
            };
            let starts = [-1.0, 1.0].map(|side| sibs.inner_rail_start(seg, side));
            for s in starts.iter().flatten() {
                assert!(
                    *s > sw.frog_s + 2.0 && *s < sw.frog_s + 12.0,
                    "inner rail of {:?} starts {:.1} m past the node",
                    b.route,
                    s - sw.frog_s
                );
                inner_total += 1;
            }
            // A route on the outside of the switch keeps one outer rail.
            if b.route != Route::Straight || routes.len() == 2 {
                assert!(
                    starts.iter().any(|s| s.is_none()),
                    "{:?} has an outer rail",
                    b.route
                );
            }
        }
        // Two inner rails per pair of neighbouring routes.
        assert_eq!(inner_total, 2 * (routes.len() - 1));
        // Plates follow the rails: none under an inner rail before it starts, always under an
        // outer rail (user, 2026-12-15: "no spikes on one side of the track").
        for (_, id) in &routes {
            let seg = track.segment_by_id(*id).unwrap();
            let b = seg.branch.unwrap();
            let sibs = Siblings {
                segs: b
                    .siblings()
                    .filter_map(|id| track.segment_by_id(id))
                    .collect(),
                side: b.route.sign(),
                is_default: b.default,
                sheet_voids: None,
                sheet: Vec::new(),
            };
            for side in [-1.0, 1.0] {
                let start = sibs.inner_rail_start(seg, side);
                assert_eq!(
                    rail_present(seg, Some(&sibs), sw.frog_s + 1.0, side),
                    start.is_none()
                );
                assert!(rail_present(seg, Some(&sibs), sw.frog_s + 20.0, side));
                // The frog void (user, 2026-12-15): an inner rail stops short of its crossing
                // with the sibling's inner rail and starts again at the crossing, which is
                // where the centrelines are one gauge apart. Its length is the same rule as
                // the node void (RAIL_SPLIT_SEP of lateral clearance), about a metre here.
                let voids = sibs.inner_rail_voids(seg, side);
                if start.is_none() {
                    assert!(voids.is_empty());
                    continue;
                }
                assert_eq!(voids.len(), 2, "node void and one frog void: {voids:?}");
                let (near, cross) = voids[1];
                let len = cross - near;
                assert!((0.3..2.0).contains(&len), "frog void {len} m");
                let sib = sibs.segs[0];
                assert!((separation(sib, seg, cross) - 2.0 * GAUGE_HALF).abs() < 0.02);
                assert!(!rail_present(seg, Some(&sibs), (near + cross) * 0.5, side));
                assert!(rail_present(seg, Some(&sibs), cross + 0.5, side));
                assert!(rail_present(seg, Some(&sibs), near - 0.5, side));
            }
        }
    }

    /// Consistency check (R10 review): in a hall every lamp stands on a trestle bent, every
    /// [`LAMP_BENT_EVERY`]-th one of the stretch, on the cap (never out on a wall), whether the
    /// track owns the hall or runs through another track's; the chunks of a piece agree on
    /// where the stretch's bents are.
    #[test]
    fn hall_lamps_stand_on_the_bents_whoever_owns_the_hall() {
        use super::super::ballast::bent_pitch;
        use super::super::timber::{CAP_HALF, TIE_UNDERSIDE};
        use minecart_gen::density::DensityParams;
        let offset = WorldOffset::default();
        let (mut in_owned, mut in_others) = (0, 0);
        for seed in [14519638718076575443u64, 1, 4] {
            let mut track = Track::new();
            let mut planner = Planner::new(seed, PlanParams::default());
            planner.plan_to(&mut track, 3_000.0);
            let space = *planner.space();
            let field =
                DensityField::new_with_space(&track, seed, DensityParams::default(), space.params);
            let halls = &field.carve.halls;
            let opens = Opens::new(&space, Some(halls));
            for seg in track.segments() {
                let stretches = opens.caverns(seg, seg.s_start(), seg.s_end());
                if stretches.is_empty() || is_trap(seg) {
                    continue;
                }
                let owns = halls.halls.iter().any(|h| h.owners.contains(&seg.id));
                for chunk in chunks_of(seg) {
                    let samples = &seg.samples[chunk.first..=chunk.last];
                    let (s_lo, s_hi) = (samples[0].s, samples[samples.len() - 1].s);
                    let lights =
                        build_lamps(seg, s_lo, s_hi, None, Some(&field), &opens, &offset).2;
                    for light in lights {
                        let p = light.as_dvec3();
                        let near = samples
                            .iter()
                            .min_by(|a, b| {
                                a.frame
                                    .pos
                                    .distance_squared(p)
                                    .total_cmp(&b.frame.pos.distance_squared(p))
                            })
                            .unwrap();
                        // The cap straight under the lamp, whose post is upright along the
                        // track; the cap lies square under the ties.
                        let mut s = near.s;
                        for _ in 0..4 {
                            let f = seg.eval(s.clamp(seg.s_start(), seg.s_end()));
                            let flat = DVec3::new(f.tangent.x, 0.0, f.tangent.z);
                            let cap = f.pos + f.up * (TIE_UNDERSIDE - 0.12);
                            s += (p - cap).dot(flat) / flat.length_squared();
                        }
                        let Some(sp) = stretches.iter().find(|sp| sp.contains(s)) else {
                            continue;
                        };
                        let x = (p - near.frame.pos).dot(near.frame.right).abs();
                        assert!(
                            x < CAP_HALF,
                            "seed {seed} s {s:.1}: a lamp {x:.2} m out in a hall"
                        );
                        let (pitch, _) = bent_pitch(sp);
                        let k = (s - sp.s0) / (pitch * LAMP_BENT_EVERY as f64);
                        assert!(
                            (k - k.round()).abs() * pitch * (LAMP_BENT_EVERY as f64) < 0.1,
                            "seed {seed} s {s:.2}: a lamp off the bents of {:.1}-{:.1} (pitch {pitch:.2})",
                            sp.s0,
                            sp.s1
                        );
                        if owns {
                            in_owned += 1;
                        } else {
                            in_others += 1;
                        }
                    }
                }
            }
        }
        assert!(in_owned > 10, "{in_owned} lamps in owned halls");
        assert!(in_others > 0, "no lamp on a track through another's hall");
    }

    /// A piece's last chunk waits for the piece after it (whose carry decides the bed's
    /// joint), but never closer than the fog.
    /// Tracks side by side: at both ends of a change of lane the outer rails run through and
    /// the inner ones stop as they do at a switch, the lane's ties carry both, and nothing is
    /// drawn for the cart's own way. With `MINECART_SHEET_OBJ` set the drawn sheet goes to
    /// that file, to be looked at from above.
    #[test]
    fn a_change_of_lane_is_drawn_from_end_to_end() {
        let mut track = Track::new();
        let mut planner = Planner::new(1, PlanParams::yard());
        planner.extend_to(&mut track, 1.0);
        for side in [1.0, -1.0] {
            let sheet = minecart_gen::yard::lanes::bare(side);
            assert_eq!(sheet.fault(), None);
            planner.lay_sheet_here(&mut track, Box::leak(Box::new(sheet)));
        }
        let gauge = 2.0 * GAUGE_HALF;
        let mut changes = 0;
        for seg in track.segments() {
            let Piece::Shift { across, .. } = seg.piece else {
                continue;
            };
            let Some(sibs) = (seg.show == Show::Drawn)
                .then(|| Siblings::of(&track, seg))
                .flatten()
            else {
                continue;
            };
            assert!(!sibs.is_default);
            for lane in &sibs.segs {
                assert!(is_lane(lane));
                let of_lane = Siblings::of(&track, lane).unwrap();
                assert!(of_lane.is_default);
                let leaves = separation(lane, seg, seg.s_start()) < 1e-6;
                let meets = separation(lane, seg, seg.s_end()) < 1e-6;
                assert!(leaves != meets);
                changes += 1;
                // Which side of the lane the other track is on.
                let on = if leaves { across } else { -across }.signum();
                let joint = if leaves { seg.s_start() } else { seg.s_end() };
                let near = |v: &(f64, f64)| (v.0 - joint).abs() < 20.0;
                let voids = |s: &Segment, sb: &Siblings, side: f64| -> Vec<(f64, f64)> {
                    rail_voids(s, Some(sb), side)
                        .into_iter()
                        .filter(near)
                        .collect()
                };
                // The outer rails: the lane's away from the change, the change's away from
                // the lane.
                assert!(voids(lane, &of_lane, -on).is_empty());
                assert!(voids(seg, &sibs, on).is_empty());
                for (sg, sb, side) in [(*lane, &of_lane, on), (seg, &sibs, -on)] {
                    let v = voids(sg, sb, side);
                    assert_eq!(v.len(), 2, "{v:?}");
                    let (point, frog) = if leaves { (v[0], v[1]) } else { (v[1], v[0]) };
                    let (from, to) = if leaves { point } else { (point.1, point.0) };
                    assert!((from - joint).abs() < 1.01, "{from} at the joint {joint}");
                    assert!((separation(lane, seg, to) - RAIL_SPLIT_SEP).abs() < 0.01);
                    let (a, b) = (separation(lane, seg, frog.0), separation(lane, seg, frog.1));
                    assert!((a.max(b) - gauge).abs() < 0.01);
                    assert!((a.min(b) - (gauge - RAIL_SPLIT_SEP)).abs() < 0.01);
                }
            }
        }
        // Two stretches, each with a change over (both ends) and a way back (its far end).
        assert_eq!(changes, 6);
        write_obj(&track, &planner);
    }

    /// With `MINECART_SHEET_OBJ` set, write every drawn track to that file.
    fn write_obj(track: &Track, planner: &Planner) {
        let offset = WorldOffset(DVec3::ZERO);
        if let Ok(path) = std::env::var("MINECART_SHEET_OBJ") {
            let mut out = String::new();
            let mut n = 0;
            let opens = Opens::plain(planner.space());
            for seg in track.drawn_segments() {
                let sibs = Siblings::of(track, seg);
                for chunk in chunks_of(seg) {
                    let samples = &seg.samples[chunk.first..=chunk.last];
                    let (lo, hi) = (samples[0].s, samples[samples.len() - 1].s);
                    let sb = sibs.as_ref();
                    let bed = super::super::ballast::build_ballast(
                        seg,
                        samples,
                        sb,
                        &Default::default(),
                        &opens,
                        &Default::default(),
                        BedJoints::of(track, seg),
                        &offset,
                    );
                    for (what, mesh) in [
                        ("bed", bed),
                        ("ties", build_ties(seg, lo, hi, sb, &[], &offset)),
                        ("rails", build_rails(seg, samples, sb, &[], &offset)),
                        (
                            "sets",
                            super::super::frames::build_frames(
                                seg, lo, hi, sb, None, &opens, -0.6, &offset,
                            ),
                        ),
                        (
                            "stops",
                            build_dressing(
                                seg,
                                lo,
                                hi,
                                sb,
                                None,
                                &opens,
                                &Default::default(),
                                &offset,
                            ),
                        ),
                    ] {
                        let Some(VertexAttributeValues::Float32x3(pos)) =
                            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                        else {
                            continue;
                        };
                        out += &format!("o {what}\n");
                        for p in pos {
                            out += &format!("v {} {} {}\n", p[0], p[1], p[2]);
                        }
                        n += pos.len();
                    }
                }
            }
            println!("{n} corners to {path}");
            std::fs::write(path, out).unwrap();
        }
    }

    /// Every switch of the switches lap: the two ways lie in one plane while they share their
    /// ties, there is a tie under each rail, and nowhere two on each other.
    #[test]
    fn a_tilted_switch_shares_its_ties() {
        use minecart_gen::yard::switches::{Tilted, SWITCHES};
        let pick = std::env::var("MINECART_SWITCH").ok();
        for (no, sw) in SWITCHES.iter().enumerate() {
            let (run_up, ways) = sw.lay(Tilted::low(no), 20.0);
            let mut track = Track::new();
            let mut planner = Planner::new(1, PlanParams::yard());
            planner.extend_to(&mut track, 1.0);
            planner.lay_switch_here(&mut track, &run_up, Box::leak(Box::new(ways)));
            let forks: Vec<&Segment> = track.segments().filter(|g| g.branch.is_some()).collect();
            let main = *forks.iter().find(|g| g.branch.unwrap().default).unwrap();
            let other = *forks.iter().find(|g| !g.branch.unwrap().default).unwrap();
            let sibs = Siblings::of(&track, main).unwrap();
            let theirs = Siblings::of(&track, other).unwrap();
            let mut s = main.s_start();
            let mut apart = 0.0;
            while s < main.s_end() {
                let (f, g) = (main.eval(s), other.eval(s));
                assert!((g.pos - f.pos).dot(f.up).abs() < 1e-6, "switch {}", no + 1);
                apart = (g.pos - f.pos).length();
                let shared = apart < TIE_SHARE_SEP;
                assert_eq!(theirs.tie_reach(other, s).is_none(), shared);
                let (left, right) = sibs.tie_reach(main, s).unwrap();
                let x = (g.pos - f.pos).dot(f.right);
                if shared {
                    let own = x.abs() < 1e-3;
                    assert!(own || (if x < 0.0 { left } else { right }) + 0.05 > x.abs());
                }
                s += 0.5;
            }
            assert!(apart > TIE_SHARE_SEP, "switch {}: {apart:.2} m", no + 1);
            if pick.as_deref() == Some(&(no + 1).to_string()) {
                write_obj(&track, &planner);
            }
        }
    }

    /// A level crossing with its connecting curve, at every angle of the lap: neither line's
    /// rails run through the other's, no tie of one lies on the other's, every rail has a tie
    /// under it within a metre, and the curve runs into the other line with shared ties.
    #[test]
    fn a_level_crossing_is_drawn_once() {
        use minecart_gen::yard::crossings::CURVED;
        // Several seeds, so that at every angle either line's ties run on.
        let mut seen = std::collections::HashSet::new();
        let all = CURVED
            .into_iter()
            .flat_map(|a| (1..=6).map(move |n| (a, n)));
        for (angle, seed) in all {
            let (into, ways) = minecart_gen::yard::crossings::with_curve(angle);
            let mut track = Track::new();
            let mut planner = Planner::new(seed, PlanParams::yard());
            planner.extend_to(&mut track, 1.0);
            planner.lay_switch_here(&mut track, &[into], Box::leak(Box::new(ways)));
            let lines: Vec<&Segment> = track.segments().filter(|g| g.crossed.is_some()).collect();
            assert_eq!(lines.len(), 2);
            let main = *lines.iter().find(|g| g.crossed.unwrap().main).unwrap();
            let other = *lines.iter().find(|g| !g.crossed.unwrap().main).unwrap();
            let (cm, co) = (main.crossed.unwrap(), other.crossed.unwrap());
            assert!(cm.ties != co.ties);
            if !seen.insert((angle.to_string(), cm.ties)) {
                continue;
            }
            assert!((cm.s - co.other_s).abs() < 1e-9 && (cm.other_s - co.s).abs() < 1e-9);
            // Every place of a rail near the middle, a centimetre apart, in the main line's eyes.
            let mid = main.eval(cm.s);
            let rails = |seg: &Segment, c: f64| -> Vec<(f64, f64)> {
                let mut out = Vec::new();
                for side in [-1.0, 1.0] {
                    for i in -400..=400 {
                        let s = c + i as f64 * 0.01;
                        if rail_present(seg, None, s, side) {
                            let f = seg.eval(s);
                            let d = f.pos + f.right * (side * GAUGE_HALF) - mid.pos;
                            out.push((d.dot(mid.tangent), d.dot(mid.right)));
                        }
                    }
                }
                out
            };
            let (mine, theirs) = (rails(main, cm.s), rails(other, co.s));
            for (z, x) in &theirs {
                for rail in [-1.0, 1.0] {
                    let hit = (x - rail * GAUGE_HALF).abs() < RAIL_FOOT_W * 0.5
                        && mine
                            .iter()
                            .any(|(mz, mx)| (mz - z).abs() < 0.02 && (mx - x).abs() < 0.06);
                    assert!(!hit, "{angle}: rails through each other at {z:.2}, {x:.2}");
                }
            }
            // Of each rail only the gaps are missing: two by the main line's, which begin at the
            // other's head, two with a rail's foot in them by the other's.
            assert!(
                mine.len() > 1450 && theirs.len() > 1400,
                "{} {}",
                mine.len(),
                theirs.len()
            );
            // The ties, as corners in the same eyes.
            type Corners = [(f64, f64); 4];
            let mut ties: Vec<(bool, Corners)> = Vec::new();
            for (seg, c) in [(main, cm), (other, co)] {
                let mut push = |along: f64, left: f64, right: f64| {
                    let f = seg.eval(c.s + along);
                    let at = |z: f64, x: f64| {
                        let d = f.pos + f.tangent * z + f.right * x - mid.pos;
                        (d.dot(mid.tangent), d.dot(mid.right))
                    };
                    let (h, l, r) = (TIE_HALF_LEN, -TIE_HALF_WIDTH - left, TIE_HALF_WIDTH + right);
                    ties.push((c.main, [at(-h, l), at(-h, r), at(h, r), at(h, l)]));
                };
                for k in ((c.s - 5.0) / TIE_SPACING) as i64..((c.s + 5.0) / TIE_SPACING) as i64 {
                    let s = k as f64 * TIE_SPACING;
                    // (Past its ends the ties are the next piece's.)
                    let on = s > seg.s_start() + 0.2 && s < seg.s_end() - 0.2;
                    if let Some(s) = tie_place(seg, s).filter(|_| on) {
                        push(s - c.s, 0.0, 0.0);
                    }
                }
                if c.ties {
                    for t in crossing_ties(c.angle) {
                        push(t.along, t.left, t.right);
                    }
                }
            }
            let inside = |q: &Corners, p: (f64, f64)| {
                let turn = |i: usize| {
                    let (a, b) = (q[i], q[(i + 1) % 4]);
                    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
                };
                (0..4).all(|i| turn(i) > 0.0) || (0..4).all(|i| turn(i) < 0.0)
            };
            for (i, (_, a)) in ties.iter().enumerate() {
                for (k, (_, b)) in ties.iter().enumerate() {
                    // Points all over one tie are never in another.
                    for n in 0..=40 {
                        let t = n as f64 / 40.0;
                        for (p, q) in [(a[0], a[1]), (a[3], a[2])] {
                            let at = (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
                            assert!(i == k || !inside(b, at), "{angle}: ties clip at {at:?}");
                        }
                    }
                }
            }
            let mut bare = 0.0f64;
            for p in mine.iter().chain(&theirs) {
                let to_tie = |q: &Corners| {
                    (0..4)
                        .map(|i| {
                            let (a, b) = (q[i], q[(i + 1) % 4]);
                            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                            let t = ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy);
                            let t = t.clamp(0.0, 1.0);
                            (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
                        })
                        .fold(f64::INFINITY, f64::min)
                };
                if !ties.iter().any(|(_, q)| inside(q, *p)) {
                    let near = ties.iter().map(|(_, q)| to_tie(q));
                    bare = bare.max(near.fold(f64::INFINITY, f64::min));
                }
            }
            println!(
                "{angle} degrees, own ties {}: a rail is {bare:.2} m from a tie at the most",
                cm.ties
            );
            assert!(bare < 0.6);
            // Where the curve runs in: a tie under every rail, no two on each other.
            assert_eq!(other.joins.len(), 2);
            let sibs = Siblings::of(&track, other).unwrap();
            assert!(sibs.is_default);
            for id in &other.joins {
                let curve = track.segment_by_id(*id).unwrap();
                let view = Siblings::of(&track, curve).unwrap();
                assert!(!view.is_default);
                let mut s = curve.s_start() + 0.1;
                while s < curve.s_end() - 0.1 {
                    let x = beside(curve, other, s).unwrap();
                    let (left, right) = sibs.tie_reach(other, s).unwrap();
                    let reach = TIE_HALF_WIDTH + if x < 0.0 { left } else { right };
                    match view.tie_reach(curve, s) {
                        Some((l, r)) => {
                            let near = x.abs() - TIE_HALF_WIDTH - if x < 0.0 { r } else { l };
                            assert!(near > reach - 0.1, "ties on each other at {s:.1}: {x:.2}");
                        }
                        None => assert!(x.abs() + GAUGE_HALF < reach, "no tie at {s:.1}"),
                    }
                    s += 0.5;
                }
            }
            if std::env::var("MINECART_CROSSING").as_deref() == Ok(&angle.to_string()) && !cm.ties {
                write_obj(&track, &planner);
            }
        }
        assert_eq!(seen.len(), 2 * CURVED.len());
    }

    /// Three lanes with crossovers both ways: under every rail there is a tie and nowhere two
    /// on each other, one track carries the wide sets, and every buffer stop is drawn once.
    #[test]
    fn three_lanes_are_drawn_once() {
        use minecart_gen::yard::lanes::{APART, EASY, HARD};
        let mut track = Track::new();
        let mut planner = Planner::new(1, PlanParams::yard());
        planner.extend_to(&mut track, 1.0);
        let mut stops = 0;
        for lanes in [EASY, HARD] {
            let sheet = lanes.sheet();
            stops += sheet.stops.len();
            planner.lay_sheet_here(&mut track, Box::leak(Box::new(sheet)));
        }
        let sheet: Vec<&Segment> = track.segments().filter(|g| g.show == Show::Drawn).collect();
        let views: Vec<Option<Siblings>> = sheet.iter().map(|g| Siblings::of(&track, g)).collect();
        let mains: Vec<&Segment> = sheet.iter().copied().filter(|g| g.sets.is_some()).collect();
        assert_eq!(mains.len(), 2);
        for main in &mains {
            let mut s = main.s_start() + 0.3;
            while s < main.s_end() {
                // The ties drawn here: where they lie across the main track, and whose.
                let mut ties: Vec<(f64, f64)> = Vec::new();
                for (seg, view) in sheet.iter().zip(&views) {
                    let Some(x) = beside(seg, main, s) else {
                        continue;
                    };
                    let reach = view
                        .as_ref()
                        .map_or(Some((0.0, 0.0)), |v| v.tie_reach(seg, s));
                    if let Some((left, right)) = reach {
                        ties.push((x - TIE_HALF_WIDTH - left, x + TIE_HALF_WIDTH + right));
                    }
                }
                ties.sort_by(|a, b| a.0.total_cmp(&b.0));
                for w in ties.windows(2) {
                    let over = w[0].1 - w[1].0;
                    assert!(
                        over < 0.1,
                        "ties {over:.2} m on each other at {s:.1}: {ties:?}"
                    );
                }
                for seg in &sheet {
                    let Some(x) = beside(seg, main, s) else {
                        continue;
                    };
                    for rail in [x - GAUGE_HALF, x + GAUGE_HALF] {
                        let held = ties.iter().any(|t| rail > t.0 && rail < t.1);
                        assert!(held, "no tie under the rail {rail:.2} at {s:.1}: {ties:?}");
                    }
                }
                s += 0.5;
            }
        }
        let opens = Opens::plain(planner.space());
        let mut drawn = 0;
        for seg in &sheet {
            let s = seg.s_start() + 100.0;
            if seg.sets.is_some() {
                assert!(super::super::frames::frame_at(seg, s, None, &opens));
                let [left, right] = super::super::frames::post_xs(seg, s);
                assert!((right - left - 2.0 * (APART + 1.9)).abs() < 1e-9);
            } else {
                assert!(!super::super::frames::frame_at(seg, s, None, &opens));
            }
            let props = chunk_props(seg, seg.s_start(), seg.s_end(), &|_, _| -0.6);
            assert_eq!(props.len() % 9, 0);
            drawn += props.len() / 9;
            let (glass, lights) =
                build_lanterns(seg, seg.s_start(), seg.s_end(), &WorldOffset(DVec3::ZERO));
            assert_eq!(lights.len(), props.len() / 9);
            assert_eq!(glass.is_some(), !lights.is_empty());
        }
        assert_eq!(drawn, stops);
        // A piece of a sheet is built while the cart rides, one a frame: its neighbours must
        // not make that slow (run with `--nocapture`).
        let (mut worst, mut all, mut n) = (0.0f64, 0.0, 0);
        for seg in &sheet {
            for chunk in chunks_of(seg) {
                let samples = &seg.samples[chunk.first..=chunk.last];
                let (lo, hi) = (samples[0].s, samples[samples.len() - 1].s);
                let t = std::time::Instant::now();
                let view = Siblings::around(&track, seg, lo, hi);
                let (v, o) = (view.as_ref(), WorldOffset(DVec3::ZERO));
                std::hint::black_box(build_ties(seg, lo, hi, v, &[], &o));
                std::hint::black_box(build_rails(seg, samples, v, &[], &o));
                let ms = t.elapsed().as_secs_f64() * 1e3;
                (worst, all, n) = (worst.max(ms), all + ms, n + 1);
            }
        }
        println!(
            "{n} chunks, {:.2} ms each, {worst:.2} at the worst",
            all / n as f64
        );
        write_obj(&track, &planner);
    }

    #[test]
    fn a_last_chunk_waits_for_the_next_piece() {
        let mut track = Track::new();
        Planner::new(1, PlanParams::default()).plan_to(&mut track, 600.0);
        let (mut leaves, mut inner) = (0, 0);
        for seg in track.segments() {
            let has_child = track.segments().any(|c| c.parent == Some(seg.id));
            let dead = seg.end_node.kind == NodeKind::DeadEnd;
            let chunks = chunks_of(seg);
            for c in &chunks[..chunks.len() - 1] {
                assert!(end_joint_known(&track, c, 0.0));
            }
            let last = chunks.last().unwrap();
            let far = seg.s_end() - END_JOINT_WAIT - 1.0;
            assert_eq!(end_joint_known(&track, last, far), has_child || dead);
            assert!(end_joint_known(&track, last, far + 2.0));
            if has_child {
                inner += 1;
            } else if !dead {
                leaves += 1;
            }
        }
        assert!(
            leaves > 0 && inner > 5,
            "{leaves} leaves, {inner} inner pieces"
        );
    }

    /// Realism check (R10 review; the user's "lamps off their spacing", lamps hanging on
    /// nothing): in a tunnel every lamp hangs at a multiple of [`LAMP_SPACING`] (snapped to the
    /// nearest set in a timbered stretch), and a wall lamp's housing has its back on the rock
    /// the mesh draws there, neither floating off the wall nor buried in it.
    #[test]
    fn wall_lamps_hang_on_rock_at_their_spacing() {
        use super::super::frames::{set_stands, FRAME_SPACING};
        use minecart_gen::density::DensityParams;
        let offset = WorldOffset::default();
        let (mut on_walls, mut on_posts, mut uneven) = (0, 0, 0);
        for seed in [13466426571386268339u64, 1, 4] {
            let mut track = Track::new();
            let mut planner = Planner::new(seed, PlanParams::default());
            planner.plan_to(&mut track, 2_500.0);
            let space = *planner.space();
            let field =
                DensityField::new_with_space(&track, seed, DensityParams::default(), space.params);
            let opens = Opens::new(&space, Some(&field.carve.halls));
            // Pieces clear of a fork's merged tubes (the lamp rules there need the siblings).
            for seg in track.segments().filter(|sg| {
                sg.branch.is_none() && !is_trap(sg) && sg.end_node.kind == NodeKind::Continue
            }) {
                let stretches = opens.caverns(seg, seg.s_start(), seg.s_end());
                for chunk in chunks_of(seg) {
                    let samples = &seg.samples[chunk.first..=chunk.last];
                    let (s_lo, s_hi) = (samples[0].s, samples[samples.len() - 1].s);
                    let lights =
                        build_lamps(seg, s_lo, s_hi, None, Some(&field), &opens, &offset).2;
                    for light in lights {
                        let p = light.as_dvec3();
                        let near = samples
                            .iter()
                            .min_by(|a, b| {
                                a.frame
                                    .pos
                                    .distance_squared(p)
                                    .total_cmp(&b.frame.pos.distance_squared(p))
                            })
                            .unwrap();
                        let s = near.s + (p - near.frame.pos).dot(near.frame.tangent);
                        // A hall's lamps stand on its bents (checked on their own); `s` is
                        // read off the nearest sample, so allow a metre at the stretch's ends,
                        // and on a slope as much more as an upright post's lamp lies up or down
                        // the track from its foot.
                        let slack = 1.0 + 3.0 * near.frame.tangent.y.abs();
                        if stretches
                            .iter()
                            .any(|sp| s > sp.s0 - slack && s < sp.s1 + slack)
                        {
                            continue;
                        }
                        let k = s / LAMP_SPACING;
                        assert!(
                            (k - k.round()).abs() * LAMP_SPACING < FRAME_SPACING * 0.5 + 0.1,
                            "seed {seed}: a lamp at s = {s:.1}, off the {LAMP_SPACING} m spacing"
                        );
                        let (right, _) = level_basis(near.frame.tangent);
                        let side = (p - near.frame.pos).dot(right).signum();
                        let snapped = (s / FRAME_SPACING).round() * FRAME_SPACING;
                        if set_stands(seg, snapped, None, Some(&field), &opens) {
                            on_posts += 1;
                            continue;
                        }
                        // The housing is 0.22 m deep and the light `LAMP_LIGHT_IN` in from it.
                        let back = 0.22 + LAMP_LIGHT_IN;
                        let hit = field
                            .wall_hit(p, right * side, back + 2.0)
                            .map(|h| h.distance(p));
                        on_walls += 1;
                        // Its corners too: the rock lies about as far behind each of them.
                        let (_, up) = level_basis(near.frame.tangent);
                        let far = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
                            .into_iter()
                            .map(|(u, v)| {
                                let corner = p
                                    + near.frame.tangent * (u * LAMP_BOX.0)
                                    + up * (v * LAMP_BOX.1);
                                (field.wall_hit(corner, right * side, back + 2.0))
                                    .map_or(2.0, |h| (h.distance(corner) - back).abs())
                            })
                            .fold(0.0, f64::max);
                        uneven += usize::from(far > 0.2);
                        assert!(
                            hit.is_some_and(|d| (d - back).abs() < 0.15),
                            "seed {seed} s {s:.1}: the wall is {hit:?} m from a lamp's light, its housing's back at {back:.2}"
                        );
                    }
                }
            }
        }
        assert!(
            on_walls > 100 && on_posts > 20,
            "{on_walls} wall lamps, {on_posts} on posts"
        );
        // (10 of 272; 93 with a lamp hung wherever the wall is, flat or not: `lamp_wall`.)
        assert!(
            uneven * 10 < on_walls,
            "{uneven} of {on_walls} wall lamps with a corner in the rock or off it"
        );
    }

    /// A trestle's lamp post stands upright on a drop, as the trestle's posts do (user,
    /// 2026-12-24), and leans with the bank on a banked bend (R10, the user's note 6).
    #[test]
    fn a_lamp_post_stands_upright_on_a_drop() {
        let frame = |tangent: DVec3, bank: f64| {
            let (right, up) = level_basis(tangent);
            let (sin, cos) = bank.sin_cos();
            minecart_gen::track::Frame {
                pos: DVec3::ZERO,
                tangent,
                right: right * cos - up * sin,
                up: up * cos + right * sin,
                curvature: DVec3::ZERO,
            }
        };
        let level = DVec3::new(0.6, 0.0, 0.8);
        let drop = DVec3::new(0.6 * 0.8, -0.6, 0.8 * 0.8);
        for bank in [0.0f64, 0.4, -0.4] {
            for tangent in [level, drop] {
                let f = frame(tangent, bank);
                let (along, right, up) = lamp_post_frame(&f);
                assert!(along.y.abs() < 1e-9 && up.dot(along).abs() < 1e-9);
                assert!((up.y - bank.cos()).abs() < 1e-9, "{up} at a bank of {bank}");
                assert!(
                    (up.dot(level_basis(tangent).0) - f.up.dot(level_basis(tangent).0)).abs()
                        < 1e-9
                );
                assert!(right.dot(up).abs() < 1e-9 && (right.length() - 1.0).abs() < 1e-9);
            }
        }
    }

    /// Measurement (R10 review, item 20's leftover: a track chunk costs 2-6 ms on the main
    /// thread): the mesh builders' time per chunk over 3 km of the play-test seed, by part.
    /// `cargo test -p minecart --bin minecart -- --ignored bench_track_chunk --nocapture`
    #[test]
    #[ignore]
    fn bench_track_chunk_builds() {
        use minecart_gen::density::DensityParams;
        use std::time::Instant;
        let seed = 13466426571386268339u64;
        let mut track = Track::new();
        let mut planner = Planner::new(seed, PlanParams::default());
        planner.plan_to(&mut track, 3_000.0);
        let space = *planner.space();
        let density = DensityParams::default();
        let field = DensityField::new_with_space(&track, seed, density, space.params);
        let opens = Opens::new(&space, Some(&field.carve.halls));
        let offset = WorldOffset::default();
        let look = crate::plugins::terrain::BallastLook::default();
        let names = [
            "tube",
            "rails",
            "ties",
            "lamps",
            "dressing",
            "ballast",
            "bed timber",
            "frames",
            "joints",
        ];
        let mut total = [0.0f64; 9];
        let mut worst = [0.0f64; 9];
        let (mut chunks, mut worst_chunk) = (0u32, 0.0f64);
        for _pass in 0..3 {
            total = [0.0; 9];
            worst = [0.0; 9];
            chunks = 0;
            worst_chunk = 0.0;
            for seg in track.segments() {
                for chunk in chunks_of(seg) {
                    let samples = &seg.samples[chunk.first..=chunk.last];
                    let (s_lo, s_hi) = (samples[0].s, samples[samples.len() - 1].s);
                    let f = Some(&field);
                    let mut ms = [0.0f64; 9];
                    let mut time = |k: usize, t0: Instant| ms[k] = t0.elapsed().as_secs_f64() * 1e3;
                    let t0 = Instant::now();
                    let joints = BedJoints::of(&track, seg);
                    time(8, t0);
                    let t0 = Instant::now();
                    std::hint::black_box(build_tube(seg, samples, None, &offset));
                    time(0, t0);
                    let t0 = Instant::now();
                    std::hint::black_box(build_rails(seg, samples, None, &[], &offset));
                    time(1, t0);
                    let t0 = Instant::now();
                    std::hint::black_box(build_ties(seg, s_lo, s_hi, None, &[], &offset));
                    time(2, t0);
                    let t0 = Instant::now();
                    std::hint::black_box(build_lamps(seg, s_lo, s_hi, None, f, &opens, &offset));
                    time(3, t0);
                    let t0 = Instant::now();
                    std::hint::black_box(build_dressing(
                        seg,
                        s_lo,
                        s_hi,
                        None,
                        f,
                        &opens,
                        &Default::default(),
                        &offset,
                    ));
                    time(4, t0);
                    let t0 = Instant::now();
                    std::hint::black_box(super::super::ballast::build_ballast(
                        seg, samples, None, &look, &opens, &density, joints, &offset,
                    ));
                    time(5, t0);
                    let t0 = Instant::now();
                    std::hint::black_box(super::super::ballast::build_bed_timber(
                        seg, s_lo, s_hi, None, &look, f, &opens, -0.6, joints, &offset,
                    ));
                    time(6, t0);
                    let t0 = Instant::now();
                    std::hint::black_box(super::super::frames::build_frames(
                        seg, s_lo, s_hi, None, f, &opens, -0.6, &offset,
                    ));
                    time(7, t0);
                    chunks += 1;
                    worst_chunk = worst_chunk.max(ms.iter().sum());
                    for k in 0..9 {
                        total[k] += ms[k];
                        worst[k] = worst[k].max(ms[k]);
                    }
                }
            }
        }
        println!(
            "{chunks} chunks: {:.2} ms a chunk on average, worst {worst_chunk:.2} ms",
            total.iter().sum::<f64>() / chunks as f64
        );
        for k in 0..9 {
            println!(
                "  {:<11} {:.3} ms average, worst {:.2} ms",
                names[k],
                total[k] / chunks as f64,
                worst[k]
            );
        }
    }

    /// No frame waits for a chunk's gravel: the bed that asks the ground (12 ms a chunk when it
    /// became the game's, 2026-12-25) is never laid on the thread the game runs on, and it is the
    /// very bed that thread would have laid.
    #[test]
    fn the_gravel_is_laid_beside_the_game() {
        use super::super::bed_edge::{bed, LAID_HERE};
        use super::super::terrain::{BallastLook, TerrainSettings};
        use bevy::ecs::system::RunSystemOnce;
        use minecart_gen::density::DensityParams;
        // (The second with a switch ahead: its ways lie in each other's beds.)
        let mut in_a_fork = 0;
        for (seed, open) in [(3, false), (1, true)] {
            let mut state = TrackState::new(seed, PlanParams::default());
            if open {
                state.planner.extend_to(&mut state.track, 900.0);
            } else {
                state.planner.plan_to(&mut state.track, 400.0);
            }
            let ids: Vec<_> = state.track.segments().map(|g| g.id).collect();
            state.queue_segments(&ids);
            let (space, density) = (*state.planner.space(), DensityParams::default());
            let field = DensityField::new_with_space(&state.track, seed, density, space.params);
            let mut terrain = TerrainState::default();
            terrain.field = Some(std::sync::Arc::new(field.clone()));
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                .init_asset::<Mesh>()
                .init_asset::<StandardMaterial>()
                .insert_resource(TerrainSettings::default())
                .insert_resource(terrain)
                .insert_resource(crate::CliOptions {
                    mesh_ahead: Some(900.0),
                    ..default()
                })
                .init_resource::<crate::plugins::lighting::GraphicsSettings>()
                .init_resource::<WorldOffset>()
                .init_resource::<CartSim>()
                .init_resource::<BuildStats>()
                .init_resource::<crate::plugins::devtools::FrameCosts>()
                .insert_resource(state);
            let world = app.world_mut();
            world.run_system_once(setup_materials).unwrap();
            LAID_HERE.set(0);
            let mut ordered = 0;
            for _ in 0..5000 {
                // (On this thread, as the game's own would run it.)
                world.run_system_once(build_pending_chunks).unwrap();
                let state = world.resource::<TrackState>();
                if state.beds.is_empty() && ordered > 0 {
                    break;
                }
                ordered += 1;
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            assert_eq!(LAID_HERE.get(), 0, "beds were laid while the game waited");
            assert!(world.resource::<TrackState>().beds.is_empty());

            let mut drawn = Vec::new();
            let mut all = world.query::<(&Name, &Mesh3d, &ChildOf)>();
            for (name, mesh, of) in all.iter(world) {
                if let Some(k) = name.strip_prefix("Ballast ") {
                    let seg = world.get::<TrackSegment>(of.parent()).unwrap().0;
                    drawn.push((seg, k.parse::<usize>().unwrap(), mesh.0.clone()));
                }
            }
            let (state, meshes) = (
                world.resource::<TrackState>(),
                world.resource::<Assets<Mesh>>(),
            );
            let opens = Opens::new(&space, Some(&field.carve.halls));
            let corners = |m: &Mesh| match m.attribute(Mesh::ATTRIBUTE_POSITION) {
                Some(VertexAttributeValues::Float32x3(p)) => p.clone(),
                _ => panic!("no positions"),
            };
            let (mut same, mut metres) = (0, 0.0);
            for (id, k, mesh) in drawn {
                let seg = state.track.segment_by_id(id).unwrap();
                let c = chunks_of(seg)[k];
                let samples = &seg.samples[c.first..=c.last];
                let (lo, hi) = (samples[0].s, samples[samples.len() - 1].s);
                let want = bed(
                    seg,
                    samples,
                    Siblings::around(&state.track, seg, lo, hi).as_ref(),
                    Some(&field),
                    &opens,
                    &BallastLook::default(),
                    &density,
                    BedJoints::of(&state.track, seg),
                    &WorldOffset(segment_anchor(seg)),
                );
                let is = corners(meshes.get(&mesh).unwrap());
                assert!(
                    is == corners(&want),
                    "chunk {k} of {} differs",
                    seg.info.index
                );
                if is.len() > 1000 {
                    same += 1;
                    metres += hi - lo;
                    in_a_fork += usize::from(seg.branch.is_some());
                }
            }
            println!("seed {seed}: {same} beds, {metres:.0} m, landed after {ordered} frames");
            assert!(same >= 5, "{same} beds");
        }
        assert!(in_a_fork > 0, "no bed beside another way's");
    }

    /// Every chunk mesh of seed 1's first 700 m is finite and sane in size (L1 chunking).
    #[test]
    fn chunk_meshes_are_finite_and_bounded() {
        let mut track = Track::new();
        let mut planner = Planner::new(1, PlanParams::default());
        planner.plan_to(&mut track, 700.0);
        let space = *planner.space();
        let offset = WorldOffset::default();
        let mut total = 0usize;
        for seg in track.segments() {
            let chunks = chunks_of(seg);
            assert!(!chunks.is_empty());
            for chunk in chunks {
                let samples = &seg.samples[chunk.first..=chunk.last];
                let (s_lo, s_hi) = (samples[0].s, samples[samples.len() - 1].s);
                let meshes = [
                    ("tube", build_tube(seg, samples, None, &offset)),
                    ("rails", build_rails(seg, samples, None, &[], &offset)),
                    ("ties", build_ties(seg, s_lo, s_hi, None, &[], &offset)),
                    (
                        "lamps",
                        build_lamps(seg, s_lo, s_hi, None, None, &Opens::plain(&space), &offset).0,
                    ),
                    (
                        "lamp posts",
                        build_lamps(seg, s_lo, s_hi, None, None, &Opens::plain(&space), &offset).1,
                    ),
                    (
                        "ballast",
                        super::super::ballast::build_ballast(
                            seg,
                            samples,
                            None,
                            &crate::plugins::terrain::BallastLook::default(),
                            &Opens::plain(&space),
                            &minecart_gen::density::DensityParams::default(),
                            BedJoints::of(&track, seg),
                            &offset,
                        ),
                    ),
                    (
                        "bed timber",
                        super::super::ballast::build_bed_timber(
                            seg,
                            s_lo,
                            s_hi,
                            None,
                            &crate::plugins::terrain::BallastLook::default(),
                            None,
                            &Opens::plain(&space),
                            -0.6,
                            BedJoints::of(&track, seg),
                            &offset,
                        ),
                    ),
                    (
                        "frames",
                        super::super::frames::build_frames(
                            seg,
                            s_lo,
                            s_hi,
                            None,
                            None,
                            &Opens::plain(&space),
                            -0.6,
                            &offset,
                        ),
                    ),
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

    /// The ballast bed sits just under the tie undersides along a plain piece and has no faces
    /// inside a full gap.
    #[test]
    fn ballast_sits_under_the_ties_and_stops_at_the_gap() {
        let mut track = Track::new();
        Planner::new(18, PlanParams::default()).plan_to(&mut track, 900.0);
        let space = no_space();
        let offset = WorldOffset::default();
        let look = crate::plugins::terrain::BallastLook::default();
        let mut gap_seen = false;
        for seg in track.segments() {
            let gaps: Vec<(f64, f64)> = seg
                .hazards
                .iter()
                .filter(|h| h.kind == HazardKind::FullGap)
                .map(|h| (h.s0, h.s1))
                .collect();
            for chunk in chunks_of(seg) {
                let samples = &seg.samples[chunk.first..=chunk.last];
                let mesh = super::super::ballast::build_ballast(
                    seg,
                    samples,
                    None,
                    &look,
                    &Opens::plain(&space),
                    &minecart_gen::density::DensityParams::default(),
                    BedJoints::of(&track, seg),
                    &offset,
                );
                let Some(VertexAttributeValues::Float32x3(pos)) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!("no positions");
                };
                // Every top vertex is `top_below_rail` under the rail plane of the nearest
                // sample (on a gentle bank, away from a pit lip's taper; the loose stones sit
                // outside the top), and no vertex lies strictly inside a full gap.
                for p in pos {
                    let p = DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64);
                    let near = samples
                        .iter()
                        .min_by(|a, b| {
                            (a.frame.pos - p)
                                .length_squared()
                                .total_cmp(&(b.frame.pos - p).length_squared())
                        })
                        .unwrap();
                    let rel = p - near.frame.pos;
                    let y = rel.dot(near.frame.up);
                    let x = rel.dot(near.frame.right).abs();
                    let full = super::super::ballast::bed_factor(
                        seg,
                        near.s,
                        &Opens::plain(&space),
                        BedJoints::of(&track, seg),
                    ) == Some(1.0);
                    if x < look.top_half_width - 0.1 && full {
                        assert!(
                            (y + look.top_below_rail).abs() < 0.08,
                            "top vertex {:.2} m under the rails at s {:.1} of segment {}",
                            -y,
                            near.s,
                            seg.info.index
                        );
                    }
                    for &(a, b) in &gaps {
                        gap_seen = true;
                        assert!(
                            !(near.s > a + 0.6 && near.s < b - 0.6),
                            "ballast inside the gap {a:.1}–{b:.1} at s {:.1}",
                            near.s
                        );
                    }
                }
            }
        }
        assert!(gap_seen, "seed 18 has a jump by 900 m");
    }

    /// R5: the two fork tubes share the frog ring, drop the walls that face each other, and
    /// together draw fewer quads than two whole tubes; a stub's closing wall is a real mesh.
    #[test]
    fn fork_tubes_merge_and_stubs_close() {
        let params = PlanParams {
            first_switch_s: 120.0,
            switch_chance: 1.0,
            ..PlanParams::default()
        };
        let mut planner = Planner::new(3, params);
        let mut track = Track::new();
        planner.plan_to(&mut track, 600.0);
        let fork = track
            .segments()
            .find(|seg| seg.branch.is_some() && !seg.stub)
            .expect("a fork on the path")
            .clone();
        let stub_fork = track
            .segment_by_id(fork.branch.unwrap().siblings().next().unwrap())
            .unwrap()
            .clone();
        assert!(stub_fork.stub);
        let offset = WorldOffset::default();
        let count = |mesh: &Mesh| match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(p)) => p.len(),
            _ => 0,
        };
        let whole = count(&build_tube(&fork, &fork.samples, None, &offset))
            + count(&build_tube(&stub_fork, &stub_fork.samples, None, &offset));
        let sib_l = Siblings {
            segs: vec![&stub_fork],
            side: fork.branch.unwrap().route.sign(),
            is_default: fork.branch.unwrap().default,
            sheet_voids: None,
            sheet: Vec::new(),
        };
        let sib_r = Siblings {
            segs: vec![&fork],
            side: stub_fork.branch.unwrap().route.sign(),
            is_default: stub_fork.branch.unwrap().default,
            sheet_voids: None,
            sheet: Vec::new(),
        };
        let merged_a = build_tube(&fork, &fork.samples, Some(&sib_l), &offset);
        let merged_b = build_tube(&stub_fork, &stub_fork.samples, Some(&sib_r), &offset);
        // MINECART_DUMP_RINGS=<path>: write both tubes' merged rings as text (one line per
        // ring: tube, s, right/up basis, then x y z pushed per point) for an offline plot.
        if let Ok(path) = std::env::var("MINECART_DUMP_RINGS") {
            let mut out = String::new();
            for (name, seg, sib) in [("A", &fork, &sib_l), ("B", &stub_fork, &sib_r)] {
                for r in tube_rings(seg, &seg.samples, Some(sib)) {
                    let f = seg.eval(r.s);
                    let (right, up) = level_basis(f.tangent);
                    out.push_str(&format!(
                        "{name} {:.3} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6}",
                        r.s, f.pos.x, f.pos.y, f.pos.z, right.x, right.y, right.z, up.x, up.y, up.z
                    ));
                    for (p, pushed) in r.points.iter().zip(&r.pushed) {
                        out.push_str(&format!(
                            " {:.4} {:.4} {:.4} {}",
                            p.x,
                            p.y,
                            p.z,
                            u8::from(*pushed)
                        ));
                    }
                    out.push('\n');
                }
            }
            std::fs::write(path, out).unwrap();
        }
        let merged = count(&merged_a) + count(&merged_b);
        assert!(merged < whole * 9 / 10, "merged {merged} vs whole {whole}");
        // At the frog ring (axes coincide) each tube snaps exactly the half that faces the
        // sibling, never its own half (that fanned a wall across the tunnel, user bug 2026-12-12).
        for (seg, sib) in [(&fork, &sib_l), (&stub_fork, &sib_r)] {
            let rings = tube_rings(seg, &seg.samples, Some(sib));
            let first = &rings[0];
            let s5 = first.s + 5.0;
            let toward = sib.segs[0].eval(s5).pos - seg.eval(s5).pos;
            let f0 = seg.eval(first.s);
            let (right, _) = level_basis(f0.tangent);
            let orig = tube_ring(f0.pos, f0.tangent);
            let n = orig.len();
            let mut pushed_toward = 0;
            let mut pushed_away = 0;
            for k in 0..n - 1 {
                let x = (orig[k] - f0.pos).dot(right) * toward.dot(right).signum();
                if first.pushed[k] && x > 0.05 {
                    pushed_toward += 1;
                } else if first.pushed[k] && x < -0.05 {
                    pushed_away += 1;
                }
            }
            assert!(
                pushed_toward >= 5 && pushed_away == 0,
                "{pushed_toward} / {pushed_away}"
            );
        }
        assert!(merged > whole / 2);
        for mesh in [&merged_a, &merged_b] {
            if let Some(VertexAttributeValues::Float32x3(pos)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            {
                assert!(pos.iter().all(|p| p.iter().all(|v| v.is_finite())));
            }
        }
        // Rails: both routes have one outer rail through the node and one inner rail from the
        // split (user, 2026-12-15: the rails do not tell the default). Ties and lamps of the
        // non-default branch start later / are fewer than the default route's.
        let (def, other) = if fork.branch.unwrap().default {
            (&fork, &stub_fork)
        } else {
            (&stub_fork, &fork)
        };
        let sib_of_def = Siblings {
            segs: vec![other],
            side: def.branch.unwrap().route.sign(),
            is_default: true,
            sheet_voids: None,
            sheet: Vec::new(),
        };
        let sib_of_other = Siblings {
            segs: vec![def],
            side: other.branch.unwrap().route.sign(),
            is_default: false,
            sheet_voids: None,
            sheet: Vec::new(),
        };
        let rails_o = count(&build_rails(
            other,
            &other.samples,
            Some(&sib_of_other),
            &[],
            &offset,
        ));
        let rails_d = count(&build_rails(
            def,
            &def.samples,
            Some(&sib_of_def),
            &[],
            &offset,
        ));
        assert_eq!(rails_o, rails_d, "the rails do not tell the default");
        let ties_o = count(&build_ties(
            other,
            other.s_start(),
            other.s_end(),
            Some(&sib_of_other),
            &[],
            &offset,
        ));
        let ties_d = count(&build_ties(
            def,
            def.s_start(),
            def.s_end(),
            Some(&sib_of_def),
            &[],
            &offset,
        ));
        assert!(ties_o < ties_d, "{ties_o} vs {ties_d}");
        let lamps_o = build_lamps(
            other,
            other.s_start(),
            other.s_end(),
            Some(&sib_of_other),
            None,
            &Opens::plain(&no_space()),
            &offset,
        )
        .2
        .len();
        assert_eq!(lamps_o, 0, "no lamps on the non-default fork piece");
        // A stub's last segment draws like any other (it runs off into the dark, no wall).
        let end = track
            .segments()
            .find(|seg| seg.stub && seg.end_node.kind == NodeKind::DeadEnd)
            .expect("a stub end");
        let stub_count = count(&build_tube(end, &end.samples, None, &offset));
        let mut open = end.clone();
        open.stub = false;
        assert_eq!(
            stub_count,
            count(&build_tube(&open, &open.samples, None, &offset))
        );
    }
}

#[cfg(test)]
mod hazard_tests {
    use super::*;
    use bevy::render::mesh::VertexAttributeValues;
    use minecart_gen::track::Piece;

    /// R6: a Jump's rails stop at the lip and resume past the gap in every chunk that covers
    /// it; nothing is drawn inside the gap, ties included.
    #[test]
    fn jump_rails_and_ties_stop_at_the_gap() {
        let mut track = Track::new();
        Planner::new(18, PlanParams::default()).plan_to(&mut track, 700.0);
        let seg = track
            .live_segments()
            .find(|s| matches!(s.piece, Piece::Jump { .. }))
            .expect("seed 18 has a jump on the path")
            .clone();
        let hz = seg
            .hazards
            .iter()
            .find(|h| h.kind == HazardKind::FullGap)
            .unwrap();
        let offset = WorldOffset::default();
        let positions = |mesh: &Mesh| -> Vec<Vec3> {
            match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                Some(VertexAttributeValues::Float32x3(p)) => {
                    p.iter().map(|v| Vec3::from(*v)).collect()
                }
                _ => Vec::new(),
            }
        };
        // Arc length of a world point: the nearest sample.
        let s_of = |p: Vec3| -> f64 {
            seg.samples
                .iter()
                .min_by(|a, b| {
                    a.frame
                        .pos
                        .as_vec3()
                        .distance_squared(p)
                        .total_cmp(&b.frame.pos.as_vec3().distance_squared(p))
                })
                .unwrap()
                .s
        };
        for (name, which) in [("rails", 0), ("ties", 1)] {
            let (mut before, mut inside, mut after) = (0, 0, 0);
            for chunk in chunks_of(&seg) {
                let samples = &seg.samples[chunk.first..=chunk.last];
                let (s_lo, s_hi) = (samples[0].s, samples[samples.len() - 1].s);
                let mesh = if which == 0 {
                    build_rails(&seg, samples, None, &[], &offset)
                } else {
                    build_ties(&seg, s_lo, s_hi, None, &[], &offset)
                };
                for p in positions(&mesh) {
                    let s = s_of(p);
                    if s < hz.s0 - 0.6 {
                        before += 1;
                    } else if s > hz.s1 + 0.6 {
                        after += 1;
                    } else if s > hz.s0 + 0.6 && s < hz.s1 - 0.6 {
                        inside += 1;
                    }
                }
            }
            assert!(
                before > 0 && after > 0,
                "{name} before {before} and after {after}"
            );
            assert_eq!(inside, 0, "{name}: {inside} vertices inside the gap");
        }
        // The pit is in the tube rings inside the gap and not outside it.
        let mid = (hz.s0 + hz.s1) * 0.5;
        let f = seg.eval(mid);
        let ring = tube_ring_pit(f.pos, f.tangent, pit_depth(&seg, mid));
        let plain = tube_ring(f.pos, f.tangent);
        assert!(ring[ring.len() - 1].y < plain[plain.len() - 1].y - 2.0);
        assert_eq!(pit_depth(&seg, hz.s0 - 5.0), 0.0);
    }
}
