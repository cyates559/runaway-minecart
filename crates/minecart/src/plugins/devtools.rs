//! Dev conveniences: F12 saves a screenshot, and the `--shot-at`, `--exit-at`, `--autobrake`,
//! `--autolean`, `--bot`, `--roll-mode`, `--crash-at` and `--restart-after` flags let a pane
//! smoke-test the build without a human at the keyboard.

use bevy::prelude::*;
use bevy::window::WindowOccluded;
use std::time::Instant;

use super::input::PlayerInput;
use super::shots;
use crate::CliOptions;

pub struct DevToolsPlugin;

impl Plugin for DevToolsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShotState>()
            .init_resource::<SimTiming>()
            .init_resource::<FrameStats>()
            .init_resource::<FrameCosts>()
            .init_resource::<MainStart>()
            .add_systems(First, main_start)
            .add_systems(Update, (hotkey_screenshot, scripted_run, log_occlusion))
            // After every streaming system of the frame, so the frame's costs are complete.
            .add_systems(Last, log_hitches)
            .add_systems(
                RunFixedMainLoop,
                (
                    sim_timing_start.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
                    sim_timing_end.in_set(RunFixedMainLoopSystems::AfterFixedMainLoop),
                ),
            )
            .add_systems(Startup, apply_cli_startup)
            .init_resource::<StepPhases>()
            .add_systems(FixedFirst, phase_first)
            .add_systems(FixedLast, phase_last)
            .add_systems(
                FixedUpdate,
                (
                    count_fixed_step,
                    scripted_input
                        .after(super::input::InputSet)
                        .before(super::track::TrackSet),
                    phase_after_update.after(super::derail::DerailSet),
                ),
            );
    }
}

fn apply_cli_startup(
    cli: Res<CliOptions>,
    mut sim: ResMut<super::cart::CartSim>,
    mut gizmos: ResMut<super::gizmos::DebugGizmos>,
    panel: Option<ResMut<super::tuning::TuningPanel>>,
    mut style: ResMut<super::cart_model::CartStyle>,
    mut camera: ResMut<super::camera::CameraTuning>,
) {
    // `--showroom` is applied by `scripted_run` once the track and the camera exist.
    if let Some(mode) = cli.roll_mode {
        sim.params.roll_mode = mode;
    }
    if let Some(b) = cli.cam_back {
        camera.arm_back = b;
    }
    if let Some(u) = cli.cam_up {
        camera.arm_up = u;
    }
    if let Some(want) = &cli.cart {
        use super::cart_model::CartStyle;
        let found = CartStyle::PRESETS
            .iter()
            .enumerate()
            .find(|(i, (name, _))| want == &i.to_string() || name.eq_ignore_ascii_case(want));
        match found {
            Some((_, (name, preset))) => {
                *style = *preset;
                info!("cart preset: {name}");
            }
            None => eprintln!("unknown cart preset: {want}"),
        }
    }
    gizmos.0 |= cli.gizmos;
    if let Some(mut panel) = panel {
        panel.open |= cli.panel;
    }
}

#[derive(Resource, Default)]
struct ShotState {
    next_scripted: usize,
    next_scripted_s: usize,
    counter: u32,
    showroom_applied: bool,
}

fn shot_path(dir: &str, counter: u32) -> String {
    std::fs::create_dir_all(dir).ok();
    format!("{dir}/shot-{counter:03}.png")
}

fn hotkey_screenshot(
    keys: Res<ButtonInput<KeyCode>>,
    cli: Res<CliOptions>,
    mut state: ResMut<ShotState>,
    mut commands: Commands,
) {
    if keys.just_pressed(KeyCode::F12) {
        state.counter += 1;
        let path = shot_path(&cli.shot_dir, state.counter);
        info!("screenshot → {path} (+ {})", shots::small_name(&path));
        shots::take_pair(&mut commands, std::path::Path::new(&path));
    }
}

/// `--shot-at` and `--exit-at` run on the real clock (seconds since launch), so they still fire
/// while the game is paused or in slow-mo. The sim-side flags (`--autolean`, `--crash-at`, ...)
/// use run time.
#[allow(clippy::too_many_arguments)]
fn scripted_run(
    time: Res<Time<Real>>,
    cli: Res<CliOptions>,
    mut state: ResMut<ShotState>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
    sim: Res<super::cart::CartSim>,
    mut showroom: ResMut<super::camera::Showroom>,
    mut paused: ResMut<super::world::Paused>,
    mut virt: ResMut<Time<Virtual>>,
) {
    let t = time.elapsed_secs_f64();
    // `--showroom`: freeze once the first fixed steps have built the track and placed the cart.
    if cli.showroom
        && !showroom.on
        && !state.showroom_applied
        && sim.run_time > 0.2
        && cli.showroom_s.is_none_or(|s| sim.cur.s >= s)
    {
        state.showroom_applied = true;
        showroom.on = true;
        showroom.spin = true;
        if let Some(r) = cli.showroom_radius {
            showroom.radius = r;
        }
        paused.0 = true;
        virt.pause();
    }
    if let Some(&at) = cli.shot_at.get(state.next_scripted) {
        if t >= at {
            state.next_scripted += 1;
            state.counter += 1;
            let path = shot_path(&cli.shot_dir, state.counter);
            info!(
                "scripted screenshot at {t:.1}s → {path} (+ {})",
                shots::small_name(&path)
            );
            shots::take_pair(&mut commands, std::path::Path::new(&path));
        }
    }
    // `--shot-s`: a screenshot as the cart passes an arc length (hazards sit at known `s`).
    if let Some(&at_s) = cli.shot_s.get(state.next_scripted_s) {
        if sim.cur.s >= at_s {
            state.next_scripted_s += 1;
            state.counter += 1;
            let path = shot_path(&cli.shot_dir, state.counter);
            info!(
                "scripted screenshot at s = {:.0} m (t = {t:.1} s) → {path} (+ {})",
                sim.cur.s,
                shots::small_name(&path)
            );
            shots::take_pair(&mut commands, std::path::Path::new(&path));
        }
    }
    if let Some(exit_at) = cli.exit_at {
        // Leave a little time for the last screenshot to be written.
        if t >= exit_at && state.next_scripted >= cli.shot_at.len() {
            exit.write(AppExit::Success);
        }
    }
}

/// Wall-clock time spent in the fixed-step loop (track maintenance + sim) this frame, and how
/// many fixed steps ran in it (a slow render frame makes the loop catch up with several).
#[derive(Resource, Default)]
pub struct SimTiming {
    start: Option<Instant>,
    pub last_ms: f64,
    pub steps: u32,
    steps_acc: u32,
}

fn sim_timing_start(mut t: ResMut<SimTiming>) {
    t.start = Some(Instant::now());
    t.steps_acc = 0;
}

fn sim_timing_end(mut t: ResMut<SimTiming>) {
    if let Some(s) = t.start.take() {
        t.last_ms = s.elapsed().as_secs_f64() * 1000.0;
        t.steps = t.steps_acc;
    }
}

fn count_fixed_step(mut t: ResMut<SimTiming>) {
    t.steps_acc += 1;
}

/// Per-step phase timing (dev diagnosis of slow fixed steps): wall time from `FixedFirst` to
/// the end of `FixedUpdate`, and from there to the end of `FixedLast` (Avian and friends).
#[derive(Resource, Default)]
pub struct StepPhases {
    t0: Option<Instant>,
    t1: Option<Instant>,
    pub worst_update_ms: f64,
    pub worst_post_ms: f64,
}

fn phase_first(mut p: ResMut<StepPhases>) {
    p.t0 = Some(Instant::now());
}

fn phase_after_update(mut p: ResMut<StepPhases>) {
    p.t1 = Some(Instant::now());
    if let Some(t0) = p.t0 {
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        if ms > p.worst_update_ms {
            p.worst_update_ms = ms;
        }
    }
}

fn phase_last(mut p: ResMut<StepPhases>) {
    if let Some(t1) = p.t1 {
        let ms = t1.elapsed().as_secs_f64() * 1e3;
        if ms > p.worst_post_ms {
            p.worst_post_ms = ms;
        }
    }
}

/// Main-thread cost of the streaming work in the current rendered frame, by part, milliseconds
/// (R10 item 20, the user's brief hitches: the fps window names the worst frame's split). The
/// fixed-step parts (the planner, the field) add up over the steps the frame ran.
#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct FrameCosts {
    /// `maintain_track`: the planner, cuts and the segment list.
    pub plan_ms: f64,
    /// `stream_terrain`: the density field's pills and the chunk records.
    pub field_ms: f64,
    /// `build_pending_chunks`: rails, ties, bed, timber, lamps, dressing.
    pub track_ms: f64,
    /// `poll_chunks`: scheduling and uploading terrain meshes.
    pub upload_ms: f64,
    /// The crash: bodies and static colliders.
    pub collider_ms: f64,
    /// The main world's whole update, `First` to `Last` (the rest of a long frame is the
    /// render thread or the wait for the display).
    pub main_ms: f64,
    /// Meshes handed to the renderer this frame (track chunk parts, terrain chunks): each is
    /// uploaded to the GPU by the render thread while the next frame runs.
    pub track_chunks: u32,
    pub terrain_chunks: u32,
}

impl FrameCosts {
    pub fn total(&self) -> f64 {
        self.plan_ms + self.field_ms + self.track_ms + self.upload_ms + self.collider_ms
    }
}

/// When this frame's main-world update began.
#[derive(Resource, Default)]
pub struct MainStart(Option<Instant>);

fn main_start(mut m: ResMut<MainStart>) {
    m.0 = Some(Instant::now());
}

/// Adds the wall time from its creation to its drop to one of the [`FrameCosts`] parts.
pub struct CostTimer<'a> {
    slot: &'a mut f64,
    t0: Instant,
}

impl<'a> CostTimer<'a> {
    pub fn new(slot: &'a mut f64) -> Self {
        Self {
            slot,
            t0: Instant::now(),
        }
    }
}

impl Drop for CostTimer<'_> {
    fn drop(&mut self) {
        *self.slot += self.t0.elapsed().as_secs_f64() * 1e3;
    }
}

/// Frames longer than this, and longer than [`SLOW_FRAME_FACTOR`] times the window's average
/// frame, are logged one by one with their split (a 144 Hz frame is 6.9 ms, a 60 Hz one 16.7:
/// with vsync at 60 Hz every frame is over 10 ms, and the log filled with them).
const SLOW_FRAME_MS: f64 = 10.0;
const SLOW_FRAME_FACTOR: f64 = 1.6;

/// The 1 % low of a window's frame times: the frame time at the 99th percentile, ms.
pub fn one_percent_low_ms(frames: &mut [f32]) -> f32 {
    if frames.is_empty() {
        return 0.0;
    }
    frames.sort_by(f32::total_cmp);
    let i = ((frames.len() as f64) * 0.99).floor() as usize;
    frames[i.min(frames.len() - 1)]
}

/// Occlusion state and frame statistics, so hitches can be told apart from macOS stalling a
/// hidden window (an occluded window gets ~1 s and later ~11 s frames from the OS; nothing the
/// game does).
#[derive(Resource, Default)]
pub struct FrameStats {
    occluded: bool,
    frames_visible: u32,
    worst_visible_ms: f64,
    worst_visible_at: f64,
    hitches_visible: u32,
    next_summary_at: f64,
    /// The first frame after un-occluding still carries the OS stall; skip it.
    grace: bool,
    /// Ten-second window: frames and their total time, for an average fps line.
    win_frames: u32,
    win_secs: f64,
    win_next_at: f64,
    /// The window's frame times (ms) for the 1 % low, and its worst frame with that frame's
    /// streaming costs.
    win_frame_ms: Vec<f32>,
    win_worst_ms: f64,
    win_worst_at: f64,
    win_worst_costs: FrameCosts,
    win_worst_before: FrameCosts,
    /// Over the whole run: frames over 30 ms after the first second (item 20's bar).
    pub over_30: u32,
}

fn log_occlusion(
    mut events: MessageReader<WindowOccluded>,
    mut focus: MessageReader<bevy::window::WindowFocused>,
    mut stats: ResMut<FrameStats>,
) {
    for e in events.read() {
        info!("window occluded: {}", e.occluded);
        stats.occluded = e.occluded;
        if !e.occluded {
            stats.grace = true;
        }
    }
    for e in focus.read() {
        info!("window focused: {}", e.focused);
    }
}

/// Logs any visible frame longer than 100 ms (SPEC R1: "runs for 5 minutes with no hitch") and a
/// one-line summary every 60 s. Frames while occluded are reported separately and not counted.
#[allow(clippy::too_many_arguments)]
fn log_hitches(
    real: Res<Time<Real>>,
    virt: Res<Time>,
    sim: Res<super::cart::CartSim>,
    timing: Res<SimTiming>,
    mut phases: ResMut<StepPhases>,
    mut stats: ResMut<FrameStats>,
    mut build: ResMut<super::track::BuildStats>,
    lights: Query<&PointLight>,
    meshes: Query<&Mesh3d>,
    mut terrain: ResMut<super::terrain::TerrainState>,
    mut costs: ResMut<FrameCosts>,
    main: Res<MainStart>,
    mut prev_costs: Local<FrameCosts>,
) {
    let dt = real.delta_secs_f64();
    if let Some(t0) = main.0 {
        costs.main_ms = t0.elapsed().as_secs_f64() * 1e3;
    }
    let t = virt.elapsed_secs_f64();
    // This frame's streaming costs (the system runs in `Last`); reset for the next frame on
    // every path.
    let frame_costs = std::mem::take(&mut *costs);
    // A long frame is often the one after the work: the render thread uploads the previous
    // frame's meshes while this one runs.
    let before = std::mem::replace(&mut *prev_costs, frame_costs);
    if t < 1.0 {
        return;
    }
    if stats.occluded {
        if dt > 0.5 {
            info!(
                "occluded-window stall: {:.0} ms at t = {t:.1} s (not a game hitch)",
                dt * 1000.0
            );
        }
    } else if stats.grace {
        stats.grace = false;
    } else {
        stats.frames_visible += 1;
        stats.win_frames += 1;
        stats.win_secs += dt;
        let ms = dt * 1000.0;
        stats.win_frame_ms.push(ms as f32);
        if ms > stats.win_worst_ms {
            stats.win_worst_ms = ms;
            stats.win_worst_at = t;
            stats.win_worst_costs = frame_costs;
            stats.win_worst_before = before;
        }
        if ms > 30.0 {
            stats.over_30 += 1;
        }
        let typical = if stats.win_frames > 10 {
            stats.win_secs * 1000.0 / stats.win_frames as f64
        } else {
            0.0
        };
        if ms > SLOW_FRAME_MS.max(typical * SLOW_FRAME_FACTOR) {
            info!(
                "slow frame {ms:.1} ms at t = {t:.2} s: main world {:.1} ms (plan {:.1}, field {:.1}, track {:.1}, terrain {:.1}), meshes added {} track, {} terrain; the frame before: main {:.1} ms, meshes {} track, {} terrain",
                frame_costs.main_ms,
                frame_costs.plan_ms,
                frame_costs.field_ms,
                frame_costs.track_ms,
                frame_costs.upload_ms,
                frame_costs.track_chunks,
                frame_costs.terrain_chunks,
                before.main_ms,
                before.track_chunks,
                before.terrain_chunks,
            );
        }
        if t >= stats.win_next_at {
            if stats.win_frames > 0 && stats.win_secs > 0.0 {
                let low = one_percent_low_ms(&mut stats.win_frame_ms);
                let ts = &terrain.stats;
                info!(
                    "fps window at t = {t:.0} s: {:.0} fps average, 1 % low {:.0} fps; worst frame {:.1} ms at t = {:.1} s (plan {:.1}, field {:.1}, track {:.1}, terrain upload {:.1}, colliders {:.1}, streaming total {:.1}, main world {:.1} ms; meshes added {} track, {} terrain; the frame before: main world {:.1} ms, meshes added {} track, {} terrain; {} frames over 30 ms so far), v = {:.1} m/s, s = {:.0} m; built {} chunks in {:.0} ms; {} segments spawned, {} pending; {} point lights, {} meshes; terrain {} chunks / {} tris live, solid {} m ahead, {} meshed at {:.1} ms (worst {:.1}), uploads {:.1} ms (worst frame {:.1}), {} in flight, {} waiting, {} held, {} unsettled, {} remeshed total{}",
                    stats.win_frames as f64 / stats.win_secs,
                    1000.0 / low.max(0.001),
                    stats.win_worst_ms,
                    stats.win_worst_at,
                    stats.win_worst_costs.plan_ms,
                    stats.win_worst_costs.field_ms,
                    stats.win_worst_costs.track_ms,
                    stats.win_worst_costs.upload_ms,
                    stats.win_worst_costs.collider_ms,
                    stats.win_worst_costs.total(),
                    stats.win_worst_costs.main_ms,
                    stats.win_worst_costs.track_chunks,
                    stats.win_worst_costs.terrain_chunks,
                    stats.win_worst_before.main_ms,
                    stats.win_worst_before.track_chunks,
                    stats.win_worst_before.terrain_chunks,
                    stats.over_30,
                    sim.cur.v,
                    sim.cur.s,
                    build.chunks,
                    build.ms,
                    build.segments_spawned,
                    build.pending,
                    lights.iter().count(),
                    meshes.iter().count(),
                    ts.chunks_live,
                    ts.tris_live,
                    if ts.solid_ahead.is_finite() {
                        format!("{:.0}", ts.solid_ahead)
                    } else {
                        "inf".into()
                    },
                    ts.win_meshed,
                    ts.mesh_ms_per_chunk(),
                    ts.win_worst_ms,
                    ts.win_upload_ms,
                    ts.win_worst_upload_ms,
                    ts.in_flight,
                    ts.waiting,
                    ts.held,
                    ts.unsettled,
                    ts.remeshed_total,
                    if ts.win_breaches.is_empty() {
                        String::new()
                    } else {
                        format!("; budget breached: {}", ts.win_breaches.join(" | "))
                    }
                );
                super::terrain::new_window(&mut terrain);
            }
            build.chunks = 0;
            build.ms = 0.0;
            stats.win_frames = 0;
            stats.win_secs = 0.0;
            stats.win_frame_ms.clear();
            stats.win_worst_ms = 0.0;
            stats.win_worst_costs = FrameCosts::default();
            stats.win_next_at = t + 10.0;
        }
        if dt * 1000.0 > stats.worst_visible_ms {
            stats.worst_visible_ms = dt * 1000.0;
            stats.worst_visible_at = t;
        }
        if dt > 0.1 {
            stats.hitches_visible += 1;
            warn!(
                "frame hitch: {:.0} ms (fixed loop {:.1} ms over {} steps; worst step: update {:.1} ms, post {:.1} ms) at t = {t:.1} s, s = {:.0} m",
                dt * 1000.0,
                timing.last_ms,
                timing.steps,
                phases.worst_update_ms,
                phases.worst_post_ms,
                sim.cur.s
            );
        }
    }
    phases.worst_update_ms = 0.0;
    phases.worst_post_ms = 0.0;
    if t >= stats.next_summary_at {
        stats.next_summary_at = t + 60.0;
        if stats.frames_visible > 0 {
            info!(
                "frame summary at t = {t:.0} s: {} visible frames, {} hitches > 100 ms, worst {:.0} ms at t = {:.1} s, s = {:.0} m",
                stats.frames_visible,
                stats.hitches_visible,
                stats.worst_visible_ms,
                stats.worst_visible_at,
                sim.cur.s
            );
        }
    }
}

/// `--autobrake a-b`: hold the brake fully between `a` and `b` seconds of run time;
/// `--autolean a-b:u`: hold lean `u` in that window; `--bot`: the fairness bot (R6,
/// `minecart_sim::bot`) drives whenever no `--autolean` window is active: it balances curves,
/// lifts for one-sided gaps, flies full gaps and leans away from Trap defaults.
fn scripted_input(
    time: Res<Time>,
    cli: Res<CliOptions>,
    track: Res<super::track::TrackState>,
    mut sim: ResMut<super::cart::CartSim>,
    mut input: ResMut<PlayerInput>,
) {
    let t = time.elapsed_secs_f64();
    // `--crash-at`: a forced tip-over (mid-roll, so the ragdoll has something to do).
    if let Some(at) = cli.crash_at {
        if sim.run_time >= at && sim.derailed_at.is_none() {
            use minecart_sim::{DerailCause, Mode, Pivot};
            let run_time = sim.run_time;
            let cur = &mut sim.cur;
            cur.mode = Mode::Derailed;
            cur.derail_cause = Some(DerailCause::TipOver);
            cur.pivot = Pivot::Right;
            cur.phi = 0.5;
            cur.phi_dot = 3.0;
            sim.derailed_at = Some(run_time);
            info!("forced derail (--crash-at) at run time {run_time:.1} s");
        }
    }
    if let Some((a, b)) = cli.autobrake {
        if t >= a && t < b {
            input.cart.brake = 1.0;
        }
    }
    let mut leaned = false;
    for &(a, b, u) in &cli.autolean {
        if t >= a && t < b {
            input.cart.lean = u.clamp(-1.0, 1.0);
            leaned = true;
        }
    }
    if cli.bot && !leaned {
        let bp = minecart_sim::bot::BotParams {
            deadzone: track.planner.params.switch_deadzone,
            shun_stops: true,
            ..Default::default()
        };
        let (bot_input, _) =
            minecart_sim::bot::drive(&track.track, &sim.cur, &sim.report, &sim.params, &bp);
        input.cart.lean = bot_input.lean;
    }
}
