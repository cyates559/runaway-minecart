//! Tester notes (user, after the R6 approval): **F8** or the pad's **Back / View** button flags a
//! moment. The game freezes, a screenshot of the frozen frame is taken and a second one
//! looking back along the track (`note-NN-back.png`; RETRO "review-r10" item 2), the camera flies
//! ([`super::fly`]; user, 2026-12-25) and a note box opens along the bottom of the screen; the
//! tester types what felt wrong (or nothing at all) and presses Enter, Esc or Start (pad: A) to
//! save and resume with the chase camera where it was, B to discard. If the camera has flown,
//! saving takes one more picture from where it stopped (`note-NN-flown.png`), with the box out
//! of it. No key reaches the game while the box is up. Every note goes into one
//! `notes.md` per session, with the screenshot beside it and the whole game log in
//! `game.log`, so a pane reads a round's notes in one file after the play-test and can
//! reproduce each moment from the seed, the distance and the last three seconds of input.
//!
//! The flow and most of the gotchas were copied from the HP2 workbench's note feature (its
//! manager pane, 2026-12-13): snapshot the state at the key press, pause, let the frame settle,
//! shoot, and only then draw the box, so it is never in the picture; an empty note still saves
//! (the screenshot and the state are useful alone); a cancelled note deletes its screenshot;
//! unpause only if the note did the pausing; swallow menu keys for a moment after the box
//! closes. What HP2 lacked and this adds: the input ring buffer and the log tail.
//!
//! Since RETRO "impl-r9" item 4 every derail writes the same block by itself, as a `Derail N`
//! entry with a 1280-wide screenshot (`derail-NN-small.png`), so a death the tester describes
//! afterwards has a record even when F8 was never pressed. Bot runs (`--bot`) write none.

use std::collections::VecDeque;
use std::fmt::Write as _;
use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use bevy::log::tracing_subscriber::layer::Context;
use bevy::log::tracing_subscriber::Layer;
use bevy::log::{tracing, BoxedLayer};
use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};
use leafwing_input_manager::prelude::*;
use minecart_gen::track::{Ahead, BranchKind, HazardKind, Side};

use super::camera::Showroom;
use super::cart::{CartSim, CartStepSet, START_S};
use super::derail::{cause_phrase, Crash};
use super::endless;
use super::fly::Whereabouts;
use super::input::{Action, PlayerInput};
use super::menus::ActiveMenu;
use super::place::Choices;
use super::shots;
use super::track::{decision_s, SwitchFlash, TrackState};
use super::world::Paused;
use crate::RunSeed;

pub struct TesterNotesPlugin;

impl Plugin for TesterNotesPlugin {
    fn build(&self, app: &mut App) {
        let no_egui = app
            .world()
            .get_resource::<crate::CliOptions>()
            .is_some_and(|c| c.no_egui);
        app.init_resource::<NoteBox>()
            .init_resource::<InputHistory>()
            .init_resource::<DerailLog>()
            .add_systems(FixedUpdate, record_input_history.after(CartStepSet))
            .add_systems(
                Update,
                (
                    flag_moment,
                    settle_and_shoot,
                    shoot_flown,
                    tidy_cancelled,
                    record_derail,
                )
                    .chain(),
            );
        if !no_egui {
            app.add_plugins(EguiPlugin::default())
                .add_systems(EguiPrimaryContextPass, draw_note_box);
        } else {
            // Without egui there is no box: the flag saves at once with an empty note.
            app.add_systems(Update, save_without_box.after(shoot_flown));
        }
    }
}

/// Seconds the frame settles after the freeze before the screenshot (HP2: a shot at the key
/// press showed an earlier pose than the frozen one).
const SETTLE_SECS: f64 = 0.15;
const SETTLE_FRAMES: u32 = 3;
/// Menu keys are swallowed this long after the box closes (Esc closed the box; the same press
/// must not open the pause menu).
const SWALLOW_SECS: f64 = 0.3;
/// How long "Note saved" shows.
const STATUS_SECS: f64 = 2.5;
/// Fixed steps of input kept (3 s at 120 Hz).
const HISTORY_STEPS: usize = 360;
/// Log lines kept in memory before a session file exists.
const LOG_LINES_KEPT: usize = 4000;
/// Log lines written into each note.
const LOG_TAIL: usize = 25;
/// Real seconds between a derail and its automatic screenshot: under 0.25× slow-mo the ragdoll
/// has just left the rails and the crash camera has swung in.
const DERAIL_SHOT_SECS: f64 = 0.5;

/// What the look-back does on each frame after the forward shot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackStep {
    /// Nothing: a frame's margin, so each shot captures the view meant for it whatever order
    /// the camera and the note systems run in.
    Wait,
    /// The camera turns to look back.
    Turn,
    /// The look-back frame is shot.
    Shoot,
    /// The camera returns and the note box opens.
    Done,
}

/// The look-back's timetable, by frames since the forward shot: the forward frame is left
/// alone for two frames, the camera looks back for six with the shot in the middle. About
/// eight frames in all (55 ms at 144 fps) before the box opens.
pub fn back_step(frames: u32) -> BackStep {
    match frames {
        2 => BackStep::Turn,
        5 => BackStep::Shoot,
        f if f >= 8 => BackStep::Done,
        _ => BackStep::Wait,
    }
}

/// `note-04.png` -> `note-04-back.png`: the frame looking back along the track.
pub fn back_name(shot_name: &str) -> String {
    match shot_name.rsplit_once('.') {
        Some((stem, ext)) => format!("{stem}-back.{ext}"),
        None => format!("{shot_name}-back"),
    }
}

/// `note-04.png` -> `note-04-flown.png`: the picture from where the camera stopped.
pub fn flown_name(shot_name: &str) -> String {
    back_name(shot_name).replace("-back", "-flown")
}

/// The timetable of that picture, by frames since the note was saved: the box has left the
/// screen, the picture is taken, the chase camera takes over.
const FLOWN_SHOOT: u32 = 3;
const FLOWN_DONE: u32 = 6;

/// Tags the tester cycles with Tab or the D-pad; the first is the default.
pub const TAGS: [&str; 5] = ["Note", "Unfair", "Felt wrong", "Bug", "Love this"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NotePhase {
    #[default]
    Closed,
    /// Frozen; waiting for the frame to settle before the screenshot.
    Settling,
    /// The forward frame is taken; the camera turns to look back along the track for the
    /// second frame ([`back_step`]), then returns.
    LookingBack,
    /// The box is up.
    Open,
    /// Saved, the box is gone: the picture from where the camera stopped is taken.
    Leaving,
}

#[derive(Resource, Debug, Default)]
pub struct NoteBox {
    pub phase: NotePhase,
    pub text: String,
    pub tag: usize,
    /// Notes taken this session (the next note's number is `count + 1`).
    pub count: u32,
    /// This note did the pausing, so saving or cancelling unpauses.
    we_paused: bool,
    /// The state at the key press, already formatted.
    snapshot: String,
    shot_name: String,
    settle_frames: u32,
    settle_since: f64,
    /// Frames since the forward shot, while [`NotePhase::LookingBack`]; since the note was
    /// saved, while [`NotePhase::Leaving`].
    back_frames: u32,
    /// Where the camera had flown to when the note was saved, in words.
    flown: Option<String>,
    /// Real time the box closed, for the menu-key swallow.
    closed_at: f64,
    /// "Note 3 saved" and the real time it stops showing.
    status: Option<(String, f64)>,
    /// Session directory, created at the first flag.
    dir: Option<PathBuf>,
    /// Screenshots of cancelled notes still to delete (the write is asynchronous).
    cancelled: Vec<(PathBuf, f64)>,
    /// `--note-at` flags fired so far; a scripted note saves itself a second after the box opens.
    scripted_fired: usize,
    scripted: bool,
    opened_at: f64,
}

impl NoteBox {
    /// True while the menus must ignore Esc / Enter / A / B: the box is up, or just closed.
    pub fn blocks_menus(&self, real_now: f64) -> bool {
        self.phase != NotePhase::Closed || real_now - self.closed_at < SWALLOW_SECS
    }

    /// True while the box is closed (a run condition: its keys, Z and X among them, are for its
    /// text while it is up).
    pub fn is_closed(&self) -> bool {
        self.phase == NotePhase::Closed
    }

    pub fn status_text(&self, real_now: f64) -> Option<&str> {
        self.status
            .as_ref()
            .filter(|(_, until)| real_now < *until)
            .map(|(s, _)| s.as_str())
    }
}

/// The automatic derail entries (RETRO "impl-r9" item 4).
#[derive(Resource, Debug, Default)]
pub struct DerailLog {
    /// Derails recorded this session (the next entry is `count + 1`).
    pub count: u32,
    /// The current derail is recorded; cleared when a retry puts the cart back on the rails.
    recorded: bool,
    /// A recorded derail waiting for its screenshot: the small copy's path and the real time
    /// of the derail.
    pending: Option<(PathBuf, f64)>,
}

/// The last [`HISTORY_STEPS`] fixed steps of (run time, stick / key lean, brake, lean past
/// balance, roll in degrees), newest last.
#[derive(Resource, Debug, Default)]
pub struct InputHistory(pub VecDeque<(f64, f64, f64, f64, f64)>);

fn record_input_history(sim: Res<CartSim>, mut hist: ResMut<InputHistory>) {
    if sim.derailed_at.is_some() {
        return;
    }
    let signal =
        minecart_sim::choice_signal(&sim.cur, &sim.report, &sim.params, sim.last_input.lean);
    hist.0.push_back((
        sim.run_time,
        sim.last_input.lean,
        sim.last_input.brake,
        signal,
        sim.cur.phi.to_degrees(),
    ));
    while hist.0.len() > HISTORY_STEPS {
        hist.0.pop_front();
    }
}

fn rails_words(r: minecart_sim::Rails) -> &'static str {
    match (r.left, r.right) {
        (true, true) => "both rails",
        (true, false) => "left rail only",
        (false, true) => "right rail only",
        (false, false) => "no rails",
    }
}

/// Everything a note describes, gathered at the key press.
#[allow(clippy::too_many_arguments)]
fn snapshot(
    sim: &CartSim,
    input: &PlayerInput,
    seed: u64,
    track: &TrackState,
    flash: &SwitchFlash,
    crash: &Crash,
    menu: ActiveMenu,
    hist: &InputHistory,
    mine: Option<&Choices>,
) -> String {
    let st = &sim.cur;
    let rep = &sim.report;
    let distance = (st.s_max - START_S).max(0.0);
    let mut out = String::new();
    let signal = minecart_sim::choice_signal(st, rep, &sim.params, input.cart.lean);
    let _ = writeln!(
        out,
        "- cart: {:.1} m/s, {:?}, roll {:+.1}°, pivot {:?}, {}; stick {:+.2}, brake {:.2}, lean past balance {signal:+.2}; {} mode",
        st.v,
        st.mode,
        st.phi.to_degrees(),
        st.pivot,
        rails_words(rep.rails),
        input.cart.lean,
        input.cart.brake,
        sim.params.roll_mode.label()
    );
    let _ = writeln!(
        out,
        "- derailed: {}",
        match sim.derailed_at {
            Some(t) => format!(
                "yes, at run {t:.1} s ({}), {:?} phase",
                cause_phrase(crash.cause),
                crash.phase
            ),
            None => "no".to_string(),
        }
    );
    let here = track
        .track
        .segment_at(st.s)
        .map(|seg| match seg.info.kind {
            BranchKind::Trunk => format!(
                "{} ({:.0}–{:.0} m)",
                seg.piece.name(),
                seg.s_start(),
                seg.s_end()
            ),
            kind => format!(
                "{} [{} branch, rho {:.1}] ({:.0}–{:.0} m)",
                seg.piece.name(),
                kind.name(),
                seg.info.rho,
                seg.s_start(),
                seg.s_end()
            ),
        })
        .unwrap_or_else(|| "at the points".to_string());
    let _ = writeln!(
        out,
        "- here: {here}, s = {:.1} m, {distance:.0} m into the run",
        st.s
    );
    if let Some(at) = mine.and_then(|m| endless::whereabouts(m, &track.track, st.s)) {
        let _ = writeln!(out, "- in the mine: {at}, `--seed {seed}`");
    }
    match track.track.ahead_of(st.s) {
        Ahead::Segment(seg) => {
            let _ = writeln!(
                out,
                "- next: {} in {:.0} m",
                seg.piece.name(),
                seg.s_start() - st.s
            );
        }
        Ahead::Fork(sw) => {
            let routes: Vec<String> = sw
                .routes()
                .map(|(route, id)| {
                    let seg = track.track.segment_by_id(id);
                    let kind = seg
                        .and_then(|seg| seg.branch)
                        .map_or("?", |b| b.kind.name());
                    let rho = seg.map_or(0.0, |s| s.info.rho);
                    let default = seg.and_then(|s| s.branch).is_some_and(|b| b.default);
                    format!(
                        "{} {kind} rho {rho:.1}{}",
                        route.name(),
                        if default { " [default]" } else { "" }
                    )
                })
                .collect();
            let dz = track.planner.params.switch_deadzone;
            let (route, by_lean) = sw.choose(signal, dz);
            let decide = decision_s(&track.track, sw);
            let _ = writeln!(
                out,
                "- next: {} switch, frog at {:.0} m, decides at {decide:.0} m ({:.0} m ahead): {}; currently {} {} (deadzone {dz:.2})",
                sw.kind.name(),
                sw.frog_s,
                decide - st.s,
                routes.join(" | "),
                if by_lean { "choosing" } else { "defaulting to" },
                route.name().to_uppercase()
            );
        }
        Ahead::End => {
            let _ = writeln!(out, "- next: the track ends (dead end)");
        }
    }
    let hazards: Vec<String> = track
        .track
        // From a little behind the cart: a derail at a gap's far end ("hit the end of the rail")
        // has just passed the gap that caused it.
        .hazards_ahead(st.s - HAZARDS_BEHIND)
        .into_iter()
        .map(|(_, h)| {
            let what = match h.kind {
                HazardKind::OneSidedGap { side: Side::Left } => "one-sided gap, left rail missing",
                HazardKind::OneSidedGap { side: Side::Right } => {
                    "one-sided gap, right rail missing"
                }
                HazardKind::FullGap => "full gap (jump)",
                HazardKind::DeadEnd => "dead end (Trap)",
                HazardKind::SideObstacle {
                    side: Side::Left, ..
                } => "side obstacle on the left wall",
                HazardKind::SideObstacle {
                    side: Side::Right, ..
                } => "side obstacle on the right wall",
                HazardKind::Block {
                    kind: minecart_gen::track::BlockKind::BufferStop,
                } => "buffer stop (Trap or closed lane)",
                HazardKind::Block {
                    kind: minecart_gen::track::BlockKind::Rockfall,
                } => "rockfall (Trap)",
                HazardKind::Block {
                    kind: minecart_gen::track::BlockKind::Boulder(_),
                } => "boulder on both rails (closed lane)",
                HazardKind::Block {
                    kind: minecart_gen::track::BlockKind::RailsEnd(_),
                } => "rails that just end",
                HazardKind::Block {
                    kind: minecart_gen::track::BlockKind::Tnt(_),
                } => "cart full of TNT (closed track)",
            };
            format!(
                "{what} {:.0}–{:.0} m ({:+.0} m), tell from {:.0} m, in sight from {:.0} m",
                h.s0,
                h.s1,
                h.s0 - st.s,
                h.tell_s,
                h.see_from_s
            )
        })
        .collect();
    let _ = writeln!(
        out,
        "- hazards ahead (and up to 40 m behind): {}",
        if hazards.is_empty() {
            "none planned yet".to_string()
        } else {
            hazards.join("; ")
        }
    );
    if !flash.text.is_empty() {
        let _ = writeln!(
            out,
            "- last lock: \"{}\" at run {:.1} s ({:.1} s ago), {} switch(es) taken",
            flash.text,
            flash.snap_at,
            sim.run_time - flash.snap_at,
            track.switches_taken
        );
    }
    let _ = writeln!(
        out,
        "- menu: {}; pad: {}",
        match menu {
            ActiveMenu::None => "none",
            ActiveMenu::Pause => "pause menu",
            ActiveMenu::ScoreCard => "score card",
        },
        if input.gamepad_connected {
            input.gamepad_name.as_str()
        } else {
            "none"
        }
    );
    // Every 12th step = 100 ms, oldest first.
    let n = hist.0.len();
    let rows: Vec<String> = hist
        .0
        .iter()
        .enumerate()
        .filter(|(i, _)| (n - 1 - i).is_multiple_of(12))
        .map(|(_, (t, u, b, l, phi))| {
            format!(
                "{:+.1}s u{u:+.2} b{b:.1} L{l:+.2} φ{phi:+.0}",
                t - sim.run_time
            )
        })
        .collect();
    let _ = writeln!(
        out,
        "- input, last {:.1} s (every 0.1 s; u = stick/keys, b = brake, L = lean past balance, φ = roll°):",
        n as f64 / 120.0
    );
    for chunk in rows.chunks(5) {
        let _ = writeln!(out, "  {}", chunk.join("   "));
    }
    let _ = writeln!(out, "- log tail:");
    let _ = writeln!(out, "  ```");
    for line in log_tail(LOG_TAIL) {
        let _ = writeln!(out, "  {line}");
    }
    let _ = writeln!(out, "  ```");
    let _ = writeln!(out, "- seed {seed}, run time {:.1} s", sim.run_time);
    out
}

/// The note lists the hazards from this far behind the cart on.
const HAZARDS_BEHIND: f64 = 40.0;

/// F8 / Back: snapshot, freeze, start the settle.
#[allow(clippy::too_many_arguments)]
fn flag_moment(
    actions: Single<&ActionState<Action>>,
    real: Res<Time<Real>>,
    cli: Res<crate::CliOptions>,
    sim: Res<CartSim>,
    input: Res<PlayerInput>,
    seed: Res<RunSeed>,
    track: Res<TrackState>,
    flash: Res<SwitchFlash>,
    crash: Res<Crash>,
    menu: Res<ActiveMenu>,
    (hist, mine): (Res<InputHistory>, Option<Res<Choices>>),
    mut note: ResMut<NoteBox>,
    mut paused: ResMut<Paused>,
    mut virt: ResMut<Time<Virtual>>,
) {
    if note.phase != NotePhase::Closed {
        return;
    }
    let now = real.elapsed_secs_f64();
    let scripted = cli
        .note_at
        .get(note.scripted_fired)
        .is_some_and(|&at| now >= at);
    if !scripted && !actions.just_pressed(&Action::Flag) {
        return;
    }
    if scripted {
        note.scripted_fired += 1;
    }
    note.scripted = scripted;
    let Some(dir) = ensure_session_dir(&mut note, &cli, seed.0, &sim) else {
        return;
    };
    note.count += 1;
    note.snapshot = snapshot(
        &sim,
        &input,
        seed.0,
        &track,
        &flash,
        &crash,
        *menu,
        &hist,
        mine.as_deref(),
    );
    note.shot_name = format!("note-{:02}.png", note.count);
    note.text.clear();
    note.tag = 0;
    note.flown = None;
    note.we_paused = !paused.0;
    if note.we_paused {
        paused.0 = true;
        virt.pause();
    }
    note.phase = NotePhase::Settling;
    note.settle_frames = 0;
    note.settle_since = now;
    info!(
        "note {} flagged at run {:.1} s, s = {:.0} m → {}",
        note.count,
        sim.run_time,
        sim.cur.s,
        dir.join(&note.shot_name).display()
    );
}

/// The session directory, created (with `game.log` attached and the `notes.md` header written)
/// at the first note or derail of the session.
fn ensure_session_dir(
    note: &mut NoteBox,
    cli: &crate::CliOptions,
    seed: u64,
    sim: &CartSim,
) -> Option<PathBuf> {
    if let Some(d) = note.dir.clone() {
        return Some(d);
    }
    let d = session_dir(cli);
    if let Err(e) = std::fs::create_dir_all(&d) {
        error!("tester notes: cannot create {}: {e}", d.display());
        return None;
    }
    attach_log_file(&d.join("game.log"));
    write_header(&d.join("notes.md"), cli, seed, sim.params.roll_mode.label());
    info!("tester notes → {}", d.display());
    note.dir = Some(d.clone());
    Some(d)
}

/// Every derail writes its own entry: the snapshot at once (the cause is known the step the cart
/// leaves the rails), the small screenshot [`DERAIL_SHOT_SECS`] later. Not during bot runs.
#[allow(clippy::too_many_arguments)]
fn record_derail(
    real: Res<Time<Real>>,
    cli: Res<crate::CliOptions>,
    sim: Res<CartSim>,
    input: Res<PlayerInput>,
    seed: Res<RunSeed>,
    track: Res<TrackState>,
    flash: Res<SwitchFlash>,
    crash: Res<Crash>,
    menu: Res<ActiveMenu>,
    (hist, mine): (Res<InputHistory>, Option<Res<Choices>>),
    mut note: ResMut<NoteBox>,
    mut log: ResMut<DerailLog>,
    mut commands: Commands,
) {
    let now = real.elapsed_secs_f64();
    if let Some((path, since)) = &log.pending {
        if now - since >= DERAIL_SHOT_SECS {
            shots::take(&mut commands, None, Some(path.clone()));
            log.pending = None;
        }
    }
    if sim.derailed_at.is_none() {
        log.recorded = false;
        return;
    }
    if log.recorded || cli.bot {
        return;
    }
    log.recorded = true;
    let Some(dir) = ensure_session_dir(&mut note, &cli, seed.0, &sim) else {
        return;
    };
    log.count += 1;
    let shot_name = format!("derail-{:02}-small.png", log.count);
    let snap = snapshot(
        &sim,
        &input,
        seed.0,
        &track,
        &flash,
        &crash,
        *menu,
        &hist,
        mine.as_deref(),
    );
    let entry = format_derail_entry(
        log.count,
        &local_stamp("%H:%M:%S"),
        cause_phrase(crash.cause),
        &shot_name,
        &snap,
    );
    let path = dir.join("notes.md");
    match OpenOptions::new().create(true).append(true).open(&path) {
        Ok(mut f) => {
            if let Err(e) = f.write_all(entry.as_bytes()) {
                error!("tester notes: write {}: {e}", path.display());
            } else {
                info!(
                    "derail {} recorded → {} ({shot_name} follows)",
                    log.count,
                    path.display()
                );
            }
        }
        Err(e) => error!("tester notes: open {}: {e}", path.display()),
    }
    log.pending = Some((dir.join(&shot_name), now));
}

/// After the settle: screenshot of the frozen frame, then one looking back along the track,
/// then the box opens.
fn settle_and_shoot(
    real: Res<Time<Real>>,
    mut note: ResMut<NoteBox>,
    mut showroom: ResMut<Showroom>,
    mut commands: Commands,
) {
    if note.phase == NotePhase::LookingBack {
        note.back_frames += 1;
        match back_step(note.back_frames) {
            BackStep::Wait => {}
            BackStep::Turn => showroom.look_back = true,
            BackStep::Shoot => {
                if let Some(dir) = &note.dir {
                    shots::take_pair(&mut commands, &dir.join(back_name(&note.shot_name)));
                }
            }
            BackStep::Done => {
                showroom.look_back = false;
                note.phase = NotePhase::Open;
                note.opened_at = real.elapsed_secs_f64();
                // The shots are taken; from here the camera flies as in F5.
                showroom.open(true);
            }
        }
        return;
    }
    if note.phase != NotePhase::Settling {
        return;
    }
    note.settle_frames += 1;
    let now = real.elapsed_secs_f64();
    if note.settle_frames < SETTLE_FRAMES || now - note.settle_since < SETTLE_SECS {
        return;
    }
    if let Some(dir) = &note.dir {
        // The full frame and the 1280-wide copy the pane reads (`shots`).
        shots::take_pair(&mut commands, &dir.join(&note.shot_name));
    }
    // The shot is of the chase view; the look-back frame follows, then the box.
    note.phase = NotePhase::LookingBack;
    note.back_frames = 0;
}

/// The note is saved: at once, or, if the camera has flown, after one more picture from where it
/// stopped, for which the box goes first.
fn leave(
    note: &mut NoteBox,
    paused: &mut Paused,
    virt: &mut Time<Virtual>,
    showroom: &mut Showroom,
    whereabouts: &Whereabouts,
    now: f64,
) {
    match showroom.flight.filter(|f| f.steered) {
        Some(flight) => {
            note.flown = Some(whereabouts.words(&flight));
            note.phase = NotePhase::Leaving;
            note.back_frames = 0;
            showroom.still = true;
        }
        None => save_and_close(note, paused, virt, showroom, now),
    }
}

fn save_and_close(
    note: &mut NoteBox,
    paused: &mut Paused,
    virt: &mut Time<Virtual>,
    showroom: &mut Showroom,
    now: f64,
) {
    let saved = save_note(note);
    note.status = Some((saved, now + STATUS_SECS));
    close(note, paused, virt, showroom, now);
}

fn shoot_flown(
    real: Res<Time<Real>>,
    mut note: ResMut<NoteBox>,
    mut paused: ResMut<Paused>,
    mut virt: ResMut<Time<Virtual>>,
    mut showroom: ResMut<Showroom>,
    mut commands: Commands,
) {
    if note.phase != NotePhase::Leaving {
        return;
    }
    note.back_frames += 1;
    if note.back_frames == FLOWN_SHOOT {
        if let Some(dir) = &note.dir {
            shots::take_pair(&mut commands, &dir.join(flown_name(&note.shot_name)));
        }
    } else if note.back_frames >= FLOWN_DONE {
        let now = real.elapsed_secs_f64();
        save_and_close(&mut note, &mut paused, &mut virt, &mut showroom, now);
    }
}

/// Run condition: the note box is closed.
pub fn note_box_closed(note: Res<NoteBox>) -> bool {
    note.is_closed()
}

/// The box: a bottom strip with the tag, the text field and the hints. Enter, Esc or Start
/// saves and resumes (Shift+Enter is a newline; user, 2026-12-17: "the game should resume
/// normally"), Tab cycles the tag; on the pad A saves, B discards, D-pad / stick up and down
/// cycle the tag; B or Back discards.
#[allow(clippy::too_many_arguments)]
fn draw_note_box(
    mut contexts: EguiContexts,
    actions: Single<&ActionState<Action>>,
    gamepads: Query<&Gamepad>,
    real: Res<Time<Real>>,
    mut note: ResMut<NoteBox>,
    mut paused: ResMut<Paused>,
    mut virt: ResMut<Time<Virtual>>,
    mut showroom: ResMut<Showroom>,
    whereabouts: Whereabouts,
) {
    let now = real.elapsed_secs_f64();
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    if note.phase != NotePhase::Open {
        if let Some(status) = note.status_text(now) {
            egui::Area::new(egui::Id::new("note-status"))
                .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -40.0))
                .show(ctx, |ui| {
                    ui.label(
                        egui::RichText::new(status)
                            .size(18.0)
                            .color(egui::Color32::from_rgb(255, 220, 120)),
                    );
                });
        }
        return;
    }
    // Keys the box owns are consumed before the text field sees them.
    let (save_key, esc_key, tab_key) = ctx.input_mut(|i| {
        (
            i.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
            i.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
            i.consume_key(egui::Modifiers::NONE, egui::Key::Tab),
        )
    });
    // (The D-pad alone: the left stick flies the camera.)
    let nav_up = (gamepads.iter()).any(|pad| pad.just_pressed(GamepadButton::DPadUp));
    let nav_down = (gamepads.iter()).any(|pad| pad.just_pressed(GamepadButton::DPadDown));
    if tab_key || nav_down {
        note.tag = (note.tag + 1) % TAGS.len();
    } else if nav_up {
        note.tag = (note.tag + TAGS.len() - 1) % TAGS.len();
    }
    // A scripted flag (`--note-at`) types for the tester and saves a second after opening.
    if note.scripted && note.text.is_empty() {
        note.text = "(scripted smoke test)".to_string();
    }
    let save = save_key
        || esc_key
        || actions.just_pressed(&Action::MenuConfirm)
        || actions.just_pressed(&Action::Pause)
        || (note.scripted && now - note.opened_at >= 1.0);
    // B discards, and so does the pad's Back button that opened the box (user, 2026-12-18:
    // "pressing back again on the controller should cancel the note"; asked, they kept B too).
    // The keyboard's F8 does not: it is next to keys a typing tester uses.
    let cancel = actions.just_pressed(&Action::MenuBack)
        || gamepads
            .iter()
            .any(|pad| pad.just_pressed(GamepadButton::Select));

    let tag = note.tag;
    let width = ctx.content_rect().width();
    egui::Area::new(egui::Id::new("tester-note"))
        .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(0.0, 0.0))
        .interactable(true)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(egui::Color32::from_rgba_unmultiplied(12, 12, 16, 235))
                .inner_margin(egui::Margin {
                    left: 18,
                    right: 18,
                    top: 12,
                    bottom: 12,
                })
                .show(ui, |ui| {
            ui.set_width(width - 36.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("Note {}", note.count))
                        .size(20.0)
                        .color(egui::Color32::from_rgb(255, 220, 120)),
                );
                ui.add_space(12.0);
                for (i, t) in TAGS.iter().enumerate() {
                    let text = egui::RichText::new(*t).size(15.0);
                    if i == tag {
                        ui.label(
                            text.color(egui::Color32::BLACK)
                                .background_color(egui::Color32::from_rgb(255, 200, 80)),
                        );
                    } else {
                        ui.label(text.color(egui::Color32::GRAY));
                    }
                }
            });
            let field = egui::TextEdit::multiline(&mut note.text)
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .font(egui::TextStyle::Heading)
                .hint_text("What happened? (empty is fine: the screenshot and the state are saved anyway)");
            let response = ui.add(field);
            response.request_focus();
            ui.label(
                egui::RichText::new(
                    "Game frozen.   Enter / Esc / Start / A: save and resume    B / Back: discard    Tab / D-pad: tag    Shift+Enter: new line\n\
                     Fly to what you mean, through rock too; saving takes a picture from there.   Pad: left stick flies, right stick looks, RT up, LT down, hold RB: faster    \
                     Mouse: wheel flies ahead and back, right-drag looks, middle-drag slides",
                )
                .size(13.0)
                .color(egui::Color32::from_gray(150)),
            );
                });
        });

    if save {
        leave(
            &mut note,
            &mut paused,
            &mut virt,
            &mut showroom,
            &whereabouts,
            now,
        );
    } else if cancel {
        if let Some(dir) = note.dir.clone() {
            for name in [note.shot_name.clone(), back_name(&note.shot_name)] {
                let path = dir.join(name);
                note.cancelled.push((shots::small_path(&path), now));
                note.cancelled.push((path, now));
            }
        }
        // Logged, so a note that was typed and then lost can at least be seen to have been
        // discarded (2026-12-18: one was, with nothing in the log).
        info!(
            "note {} discarded ({} character(s) typed)",
            note.count,
            note.text.chars().count()
        );
        note.count -= 1;
        note.status = Some(("Note discarded".to_string(), now + STATUS_SECS));
        close(&mut note, &mut paused, &mut virt, &mut showroom, now);
    }
}

/// `--no-egui`: no box, the note saves as soon as the screenshot is taken.
fn save_without_box(
    real: Res<Time<Real>>,
    mut note: ResMut<NoteBox>,
    mut paused: ResMut<Paused>,
    mut virt: ResMut<Time<Virtual>>,
    mut showroom: ResMut<Showroom>,
    whereabouts: Whereabouts,
) {
    // (A frame for a scripted flight to begin.)
    if note.phase != NotePhase::Open || showroom.flight.is_none() {
        return;
    }
    let now = real.elapsed_secs_f64();
    leave(
        &mut note,
        &mut paused,
        &mut virt,
        &mut showroom,
        &whereabouts,
        now,
    );
}

fn close(
    note: &mut NoteBox,
    paused: &mut Paused,
    virt: &mut Time<Virtual>,
    showroom: &mut Showroom,
    now: f64,
) {
    if note.we_paused {
        paused.0 = false;
        virt.unpause();
    }
    if showroom.note {
        showroom.close(now);
    }
    note.we_paused = false;
    note.phase = NotePhase::Closed;
    note.closed_at = now;
}

/// Append the note to `notes.md`; returns the status line.
fn save_note(note: &mut NoteBox) -> String {
    let Some(dir) = note.dir.clone() else {
        return "Note not saved (no session directory)".to_string();
    };
    let entry = format_entry(
        note.count,
        &local_stamp("%H:%M:%S"),
        TAGS[note.tag],
        note.text.trim(),
        &note.shot_name,
        note.flown.as_deref(),
        &note.snapshot,
    );
    let path = dir.join("notes.md");
    match OpenOptions::new().create(true).append(true).open(&path) {
        Ok(mut f) => {
            if let Err(e) = f.write_all(entry.as_bytes()) {
                error!("tester notes: write {}: {e}", path.display());
                return "Note not saved (write failed, see log)".to_string();
            }
            info!("note {} saved → {}", note.count, path.display());
            format!("Note {} saved", note.count)
        }
        Err(e) => {
            error!("tester notes: open {}: {e}", path.display());
            "Note not saved (cannot open notes.md)".to_string()
        }
    }
}

/// One note as Markdown: a heading with the facts a pane greps for, the text, then the snapshot.
pub fn format_entry(
    number: u32,
    clock: &str,
    tag: &str,
    text: &str,
    shot_name: &str,
    flown: Option<&str>,
    snapshot: &str,
) -> String {
    let mut out = format!("\n## Note {number} · {clock} · {tag}\n\n");
    if text.is_empty() {
        out.push_str("> (no text)\n\n");
    } else {
        for line in text.lines() {
            let _ = writeln!(out, "> {line}");
        }
        out.push('\n');
    }
    let _ = writeln!(
        out,
        "- screenshot: {} (full size: {shot_name})",
        shots::small_name(shot_name)
    );
    let back = back_name(shot_name);
    let _ = writeln!(
        out,
        "- looking back along the track: {} (full size: {back})",
        shots::small_name(&back)
    );
    if let Some(words) = flown {
        let name = flown_name(shot_name);
        let _ = writeln!(
            out,
            "- **what the tester flew to and means:** {} (full size: {name})",
            shots::small_name(&name)
        );
        out.push_str(words);
    }
    out.push_str(snapshot);
    out
}

/// One automatic derail entry: the same shape as a note, headed by the cause.
pub fn format_derail_entry(
    number: u32,
    clock: &str,
    cause: &str,
    shot_name: &str,
    snapshot: &str,
) -> String {
    let mut out = format!("\n## Derail {number} · {clock} · {cause}\n\n");
    out.push_str("> (automatic entry: every derail is recorded, F8 or not)\n\n");
    let _ = writeln!(
        out,
        "- screenshot: {shot_name} (1280 wide, no full-size copy)"
    );
    out.push_str(snapshot);
    out
}

fn write_header(path: &Path, cli: &crate::CliOptions, seed: u64, mode: &str) {
    if path.exists() {
        return;
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let header = header_text(
        &local_stamp("%Y-%m-%d %H:%M:%S"),
        &crate::build_info::words(),
        &args,
        seed,
        mode,
    );
    if let Err(e) = std::fs::write(path, header) {
        error!("tester notes: write {}: {e}", path.display());
    }
    let _ = cli;
}

/// The top of `notes.md`: when, which build (`build`: the version, the commit and the build
/// time, [`crate::build_info::words`]), how it was launched, and how to read the entries.
pub fn header_text(stamp: &str, build: &str, args: &[String], seed: u64, mode: &str) -> String {
    format!(
        "# Play-test notes, {stamp}\n\n\
         Minecart {build}, on {} ({}). Launched with: `{}`. First seed {seed}, {mode} mode.\n\
         F8 or the pad's Back button flags a moment: the game freezes, `note-NN-small.png` is the frozen frame at 1280 wide (`note-NN.png` is the full frame), `note-NN-back-small.png` is the same moment looking back along the track, `note-NN-flown-small.png` (if there is one) is the picture from where the tester flew the camera, which shows what they mean, and the note below them has the state, the last 3 s of input and the log tail. `game.log` is the whole session's log; its first line names the build. Every derail writes a `Derail N` entry of its own with `derail-NN-small.png`.\n\
         Deadzone {:.2}.\n",
        std::env::consts::OS,
        std::env::consts::ARCH,
        if args.is_empty() { "(no arguments)".to_string() } else { args.join(" ") },
        minecart_gen::track::PlanParams::default().switch_deadzone,
    )
}

fn session_dir(cli: &crate::CliOptions) -> PathBuf {
    let root = cli
        .notes_dir
        .clone()
        .unwrap_or_else(|| crate::paths::notes_root().to_string_lossy().into_owned());
    Path::new(&root).join(local_stamp("%Y-%m-%d_%H-%M-%S"))
}

fn local_stamp(fmt: &str) -> String {
    chrono::Local::now().format(fmt).to_string()
}

/// Delete the screenshots of cancelled notes once they exist (the write is asynchronous); give
/// up after a few seconds.
fn tidy_cancelled(real: Res<Time<Real>>, mut note: ResMut<NoteBox>) {
    if note.cancelled.is_empty() {
        return;
    }
    let now = real.elapsed_secs_f64();
    note.cancelled.retain(|(path, since)| {
        if path.exists() {
            if let Err(e) = std::fs::remove_file(path) {
                warn!("tester notes: cannot delete {}: {e}", path.display());
            }
            return false;
        }
        now - since < 5.0
    });
}

// ---- the log store ---------------------------------------------------------------------------

struct LogStore {
    lines: VecDeque<String>,
    file: Option<File>,
}

static LOG: Mutex<LogStore> = Mutex::new(LogStore {
    lines: VecDeque::new(),
    file: None,
});

fn push_log_line(line: String) {
    let Ok(mut store) = LOG.lock() else {
        return;
    };
    if let Some(f) = store.file.as_mut() {
        let _ = writeln!(f, "{line}");
    }
    store.lines.push_back(line);
    while store.lines.len() > LOG_LINES_KEPT {
        store.lines.pop_front();
    }
}

/// Open `game.log`, write everything logged so far, and stream every later line into it.
fn attach_log_file(path: &Path) {
    let Ok(mut store) = LOG.lock() else {
        return;
    };
    let new = !path.exists();
    match OpenOptions::new().create(true).append(true).open(path) {
        Ok(mut f) => {
            if new {
                let _ = writeln!(
                    f,
                    "{}",
                    build_log_line(&local_stamp("%H:%M:%S%.3f"), &crate::build_info::words())
                );
            }
            for line in &store.lines {
                let _ = writeln!(f, "{line}");
            }
            store.file = Some(f);
        }
        Err(e) => eprintln!("tester notes: cannot open {}: {e}", path.display()),
    }
}

/// The first line of `game.log`: which build wrote it, in the shape of every other line (the
/// replay tool reads what follows "build: ").
pub fn build_log_line(stamp: &str, build: &str) -> String {
    format!("{stamp} INFO  minecart: build: {build}")
}

/// The last `n` distinct log lines; a run of identical messages (ignoring the timestamp) is one
/// line with a count, so a per-frame warning cannot push everything else out.
fn log_tail(n: usize) -> Vec<String> {
    let Ok(store) = LOG.lock() else {
        return Vec::new();
    };
    let mut out: Vec<(String, usize)> = Vec::new();
    for line in store.lines.iter().rev() {
        let body = line.get(13..).unwrap_or(line);
        match out.last_mut() {
            Some((last, count)) if last.get(13..).unwrap_or(last) == body => *count += 1,
            _ => {
                if out.len() == n {
                    break;
                }
                out.push((line.clone(), 1));
            }
        }
    }
    out.into_iter()
        .rev()
        .map(|(line, count)| {
            if count > 1 {
                format!("{line}  (× {count})")
            } else {
                line
            }
        })
        .collect()
}

struct LogLayer;

struct MessageVisitor(String);

impl tracing::field::Visit for MessageVisitor {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        // The `log` bridge adds `log.target`, `log.file`, ... to every line: noise here.
        if field.name() == "message" {
            self.0 = format!("{value:?}");
        } else if !field.name().starts_with("log.") {
            let _ = write!(self.0, " {}={value:?}", field.name());
        }
    }
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        if field.name() == "message" {
            self.0 = value.to_string();
        } else if !field.name().starts_with("log.") {
            let _ = write!(self.0, " {}={value}", field.name());
        }
    }
}

impl<S: tracing::Subscriber> Layer<S> for LogLayer {
    fn on_event(&self, event: &tracing::Event<'_>, _ctx: Context<'_, S>) {
        let mut v = MessageVisitor(String::new());
        event.record(&mut v);
        let meta = event.metadata();
        push_log_line(format!(
            "{} {:5} {}: {}",
            local_stamp("%H:%M:%S%.3f"),
            meta.level(),
            meta.target(),
            v.0
        ));
    }
}

/// For `LogPlugin::custom_layer`: every log line also lands in the session's `game.log`.
pub fn log_layer(_app: &mut App) -> Option<BoxedLayer> {
    Some(Box::new(LogLayer))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_has_heading_text_and_snapshot() {
        let e = format_entry(
            3,
            "21:14:07",
            "Unfair",
            "chose left\nwent right",
            "note-03.png",
            None,
            "- seed 4\n",
        );
        assert!(e.starts_with("\n## Note 3 · 21:14:07 · Unfair\n"));
        assert!(e.contains("> chose left\n> went right\n"));
        assert!(e.contains(
            "- screenshot: note-03-small.png (full size: note-03.png)\n\
             - looking back along the track: note-03-back-small.png (full size: note-03-back.png)\n\
             - seed 4\n"
        ));
        assert!(!e.contains("flown"));
        let empty = format_entry(1, "0", "Note", "", "note-01.png", None, "");
        assert!(empty.contains("> (no text)"));
        let flown = format_entry(2, "0", "Bug", "", "note-02.png", Some("- there\n"), "- s\n");
        assert!(flown
            .contains("note-02-flown-small.png (full size: note-02-flown.png)\n- there\n- s\n"));
    }

    #[test]
    fn derail_entry_is_headed_by_the_cause() {
        let e = format_derail_entry(
            2,
            "21:30:00",
            "tipped over",
            "derail-02-small.png",
            "- seed 7\n",
        );
        assert!(e.starts_with("\n## Derail 2 · 21:30:00 · tipped over\n"));
        assert!(e.contains("- screenshot: derail-02-small.png"));
        assert!(e.ends_with("- seed 7\n"));
    }

    #[test]
    fn the_header_and_the_logs_first_line_name_the_build() {
        let build = crate::build_info::words();
        let h = header_text("2026-12-18 22:00:00", &build, &[], 7, "Kinematic (easy)");
        assert!(h.starts_with("# Play-test notes, 2026-12-18 22:00:00\n\nMinecart "));
        assert!(
            h.contains(&format!("commit {}", crate::build_info::COMMIT)),
            "{h}"
        );
        assert!(h.contains("Launched with: `(no arguments)`. First seed 7, Kinematic (easy) mode."));
        assert!(h.contains("note-NN-back-small.png"));
        let line = build_log_line("22:00:00.000", &build);
        assert_eq!(line.split("build: ").nth(1), Some(build.as_str()));
        // The same shape as every other line: a 12-character clock, then the level.
        assert_eq!(&line[13..17], "INFO");
    }

    #[test]
    fn the_look_back_turns_shoots_and_returns_in_that_order() {
        let steps: Vec<BackStep> = (1..=8).map(back_step).collect();
        let at = |want| steps.iter().position(|s| *s == want).unwrap();
        // At least two frames between the forward shot and the turn, between the turn and the
        // back shot, and between the back shot and the return.
        assert!(at(BackStep::Turn) >= 1);
        assert!(at(BackStep::Shoot) >= at(BackStep::Turn) + 2);
        assert!(at(BackStep::Done) >= at(BackStep::Shoot) + 2);
        assert_eq!(steps.iter().filter(|s| **s != BackStep::Wait).count(), 3);
        assert_eq!(back_step(40), BackStep::Done);
        assert_eq!(back_name("note-04.png"), "note-04-back.png");
        assert_eq!(
            shots::small_name(&back_name("note-04.png")),
            "note-04-back-small.png"
        );
    }

    #[test]
    fn log_tail_collapses_repeats() {
        for i in 0..5 {
            push_log_line(format!("00:00:00.00{i} INFO  t: line {i}"));
        }
        for i in 0..40 {
            push_log_line(format!("00:00:01.0{i:02} WARN  t: same warning"));
        }
        push_log_line("00:00:02.000 INFO  t: after".to_string());
        let tail = log_tail(3);
        assert_eq!(tail.len(), 3);
        assert!(tail[0].ends_with("line 4"), "{tail:?}");
        assert!(tail[1].ends_with("same warning  (× 40)"), "{tail:?}");
        assert!(tail[2].ends_with("after"), "{tail:?}");
    }
}
