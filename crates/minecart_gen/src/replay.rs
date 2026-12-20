//! Headless replay of a ride, and the standard probe of a spot on it (RETRO "review-r10"
//! item 1): the world the game held at an arc length of a play-test, rebuilt without a window
//! from the seed and the switch choices in that session's `game.log`.
//!
//! [`Replay`] plans, resolves switches, plugs cut stubs and drops track behind the way the game
//! streams it, so its density field is the rock the tester saw. [`read_spot`] reads a note (or
//! an automatic derail entry) of a session folder; [`probe`] prints what a pane asks first
//! about a spot: the piece, the hall placement, the ground under the rails, a cross-section of
//! the rock, rock that hangs in the air, and which track's carve opened the air. [`views`]
//! writes pictures of the rock from the spot. The `replay` example is the one command over all
//! of it; the realism checks of the app crate ride the same [`Replay`].
//!
//! A replay uses **today's** generation code. If the planner or the halls changed since the
//! session was played, the replayed track leaves the recorded one: [`Spot::check_frogs`] says
//! so (every switch the replay takes must sit where the log has it).

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use glam::DVec3;

use crate::density::{level_basis, segment_timbered, DensityField, DensityParams};
use crate::halls::{HallPlace, Opens};
use crate::mesh::{mesh_chunk_styled, ChunkCoord};
use crate::track::{PlanParams, Planner, Route, Segment, SegmentId, Track};

/// A ride replayed the way the game streams it: the plan kept 400 m ahead and capped at the
/// first open frog, each switch resolved at its frog with the recorded route, cut stubs
/// plugged, track dropped 120 m behind.
pub struct Replay {
    pub track: Track,
    pub planner: Planner,
    pub field: DensityField,
    known: HashMap<SegmentId, f64>,
    plugged: HashSet<SegmentId>,
    /// The chunks the game would hold a mesh of: every chunk a known segment has listed, until
    /// all of its touches are 120 m behind (value: the last arc length touching it). Filled
    /// only while [`Self::track_held`] is set.
    pub held: HashMap<ChunkCoord, f64>,
    pub track_held: bool,
    /// The frog of every switch taken so far.
    pub frogs: Vec<f64>,
    /// How far the ride has come.
    pub s: f64,
    /// Switches taken so far.
    pub taken: usize,
    /// Every segment the field ever carved, by id: "Fork left 1555-1615 m", for naming a carve
    /// whose track has since been dropped or cut.
    pub names: HashMap<SegmentId, String>,
}

impl Replay {
    pub fn new(seed: u64) -> Self {
        Self::with_params(seed, PlanParams::default())
    }

    /// [`Self::new`] with other planner constants (the test yard's, `PlanParams::yard`).
    pub fn with_params(seed: u64, params: PlanParams) -> Self {
        let planner = Planner::new(seed, params);
        let space = *planner.space();
        Replay {
            track: Track::new(),
            field: DensityField::with_space(seed, DensityParams::default(), space.params),
            planner,
            known: Default::default(),
            plugged: Default::default(),
            held: Default::default(),
            track_held: false,
            frogs: Vec::new(),
            s: 0.0,
            taken: 0,
            names: Default::default(),
        }
    }

    fn sync(&mut self) {
        let present: HashMap<_, _> = self.track.segments().map(|g| (g.id, g.s_end())).collect();
        let gone: Vec<_> = self
            .known
            .keys()
            .filter(|id| !present.contains_key(id))
            .copied()
            .collect();
        for id in gone {
            self.known.remove(&id);
            self.field.carve.discard_segment(id);
        }
        for (id, end) in &present {
            match self.known.get(id) {
                Some(k) if *end < k - 1e-6 => {
                    self.known.insert(*id, *end);
                    self.field.carve.truncate_segment(*id, *end);
                }
                Some(_) => {}
                None => {
                    self.known.insert(*id, *end);
                    let seg = self.track.segment_by_id(*id).unwrap();
                    self.field.add_segment(seg);
                }
            }
        }
        for seg in self.track.segments() {
            self.names.insert(seg.id, segment_words(seg));
        }
        let stubs: Vec<_> = self
            .track
            .segments()
            .filter(|g| g.stub && g.ends_dead() && !self.plugged.contains(&g.id))
            .map(|g| g.id)
            .collect();
        for id in stubs {
            self.plugged.insert(id);
            let seg = self.track.segment_by_id(id).unwrap();
            self.field.add_plug(seg);
        }
    }

    /// Ride to `stop`, taking `routes` at the switches: one letter per switch, `L` / `S` / `R`
    /// (the default route past the string's end). Panics if a switch lacks the route asked
    /// for ([`Self::try_ride`] says so instead).
    pub fn ride(&mut self, routes: &str, stop: f64) {
        if let Err(e) = self.try_ride(routes, stop) {
            panic!("{e}");
        }
    }

    /// [`Self::ride`], stopping with the reason at a switch that has no branch on the route
    /// asked for: the replayed track is not the one the route was recorded on.
    pub fn try_ride(&mut self, routes: &str, stop: f64) -> Result<(), String> {
        let routes: Vec<char> = routes.chars().collect();
        if self.s == 0.0 {
            self.s = self.planner.params.start_s;
        }
        while self.s < stop {
            self.planner.maintain(&mut self.track, self.s);
            self.planner.extend_ahead(&mut self.track, self.s + 400.0);
            self.sync();
            if let Some(sw) = self.track.next_switch().copied() {
                if self.s >= sw.frog_s {
                    let route = match routes.get(self.taken) {
                        Some('L') => Route::Left,
                        Some('R') => Route::Right,
                        Some('S') => Route::Straight,
                        _ => sw.default_route,
                    };
                    if sw.branch(route).is_none() {
                        return Err(format!(
                            "switch {} at {:.0} m has no {route:?} branch",
                            self.taken + 1,
                            sw.frog_s
                        ));
                    }
                    self.planner
                        .resolve_route(&mut self.track, sw.id, route, false);
                    self.frogs.push(sw.frog_s);
                    self.taken += 1;
                    self.sync();
                }
            }
            self.track.drop_before(self.s - 120.0);
            self.sync();
            if self.track_held {
                for id in self.known.keys() {
                    for (c, _, s_max) in self.field.chunks_of_segment(*id) {
                        let e = self.held.entry(c).or_insert(s_max);
                        *e = e.max(s_max);
                    }
                }
                let s = self.s;
                self.held.retain(|_, s_max| *s_max >= s - 120.0);
            }
            self.field.carve.forget_before(self.s - 1000.0);
            self.s += 2.0;
        }
        Ok(())
    }

    /// [`Self::ride`] to `stop`, tracking the chunks the game would hold over the last 300 m
    /// (what [`snapshot`] draws).
    pub fn ride_holding(&mut self, routes: &str, stop: f64) {
        self.ride(routes, stop - 300.0);
        self.track_held = true;
        self.ride(routes, stop);
    }
}

fn segment_words(seg: &Segment) -> String {
    format!(
        "{}{} {:.0}-{:.0} m",
        seg.piece.name(),
        if seg.stub { " (cut stub)" } else { "" },
        seg.s_start(),
        seg.s_end()
    )
}

// ---- a spot of a play-test session ------------------------------------------------------------

/// A note or an automatic derail entry of a session: where it was taken and how the tester got
/// there.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    /// "Note 4" or "Derail 2".
    pub what: String,
    /// What the tester wrote.
    pub text: String,
    pub seed: u64,
    /// Arc length of the cart, metres.
    pub s: f64,
    /// The switches of that run up to the spot: the frog's arc length as logged (whole
    /// metres) and the route taken, `L` / `S` / `R`.
    pub switches: Vec<(f64, char)>,
    /// The build the session was played on, if the log says (its first line since item 2 of
    /// the same retro).
    pub build: Option<String>,
}

impl Spot {
    /// The route string [`Replay::ride`] takes.
    pub fn route(&self) -> String {
        self.switches.iter().map(|(_, r)| *r).collect()
    }

    /// Whether the replay took every recorded switch where the log has it: `Ok` with the
    /// count, or the first difference. A difference means the generation code has changed
    /// since the session (or the log is not that run's), and the probe is of another track.
    pub fn check_frogs(&self, frogs: &[f64]) -> Result<usize, String> {
        for (i, (logged, route)) in self.switches.iter().enumerate() {
            match frogs.get(i) {
                Some(f) if (f - logged).abs() <= 1.5 => {}
                Some(f) => {
                    return Err(format!(
                    "switch {} is at {f:.0} m in the replay, {logged:.0} m ({route}) in the log",
                    i + 1
                ))
                }
                None => {
                    return Err(format!(
                        "the replay met {} switch(es), the log has {} (the next at {logged:.0} m)",
                        frogs.len(),
                        self.switches.len()
                    ))
                }
            }
        }
        if frogs.len() > self.switches.len() {
            return Err(format!(
                "the replay took a switch at {:.0} m that the log does not have before the spot",
                frogs[self.switches.len()]
            ));
        }
        Ok(self.switches.len())
    }
}

/// The number at the start of `text` (digits, a dot, a sign).
fn leading_number(text: &str) -> Option<f64> {
    let end = text
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+'))
        .unwrap_or(text.len());
    text[..end].parse().ok()
}

fn after<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.find(key).map(|i| &line[i + key.len()..])
}

/// [`read_spot`] over the two files' text.
pub fn parse_spot(notes_md: &str, game_log: &str, derail: bool, n: u32) -> Result<Spot, String> {
    let kind = if derail { "Derail" } else { "Note" };
    let what = format!("{kind} {n}");
    let heading = format!("## {what} ");
    let mut lines = notes_md.lines().skip_while(|l| !l.starts_with(&heading));
    if lines.next().is_none() {
        return Err(format!("notes.md has no \"{what}\" entry"));
    }
    let (mut text, mut seed, mut s) = (Vec::new(), None, None);
    for line in lines.take_while(|l| !l.starts_with("## ")) {
        if let Some(t) = line.strip_prefix("> ") {
            text.push(t);
        } else if line.starts_with("- here:") {
            s = after(line, ", s = ").and_then(leading_number);
        } else if let Some(rest) = line.strip_prefix("- seed ") {
            let end = rest
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(rest.len());
            seed = rest[..end].parse::<u64>().ok();
        }
    }
    let seed = seed.ok_or(format!("{what}: no \"- seed\" line"))?;
    let s = s.ok_or(format!("{what}: no \"s = ... m\" in its \"- here:\" line"))?;

    // The entry's own line in the log: a note is flagged (the cart's state is taken then) and
    // saved later; a discarded note gives its number back, so the flag that counts is the last
    // one before the save.
    let log: Vec<&str> = game_log.lines().collect();
    let flagged = if derail {
        format!("tester_notes: derail {n} recorded")
    } else {
        format!("tester_notes: note {n} flagged at ")
    };
    let saved = format!("tester_notes: note {n} saved");
    let limit = log
        .iter()
        .position(|l| !derail && l.contains(&saved))
        .unwrap_or(log.len());
    let at = log[..limit]
        .iter()
        .rposition(|l| l.contains(&flagged))
        .ok_or(format!("game.log has no line \"{flagged}\""))?;
    let mut switches = Vec::new();
    for line in log[..at].iter().rev() {
        if line.contains("plugins::run: restart:") {
            break;
        }
        let Some(rest) = after(line, "plugins::track: switch at s = ") else {
            continue;
        };
        let frog = leading_number(rest).ok_or(format!("unreadable switch line: {line}"))?;
        let route = after(rest, "): ").unwrap_or("");
        let route = if route.starts_with("left") {
            'L'
        } else if route.starts_with("right") {
            'R'
        } else if route.starts_with("straight") {
            'S'
        } else {
            return Err(format!("unreadable switch line: {line}"));
        };
        switches.push((frog, route));
    }
    switches.reverse();
    let build = log
        .first()
        .and_then(|l| after(l, "build: "))
        .map(str::to_string);
    Ok(Spot {
        what,
        text: text.join(" "),
        seed,
        s,
        switches,
        build,
    })
}

/// Note `n` (or, with `derail`, the automatic `Derail n` entry) of a session folder
/// (`notes/playtest/<launch time>/`): the seed and the arc length from `notes.md`, the switch
/// choices of that run from `game.log` (`switch at s = ... : left|right|straight branch`,
/// back to the run's start).
pub fn read_spot(session: &Path, derail: bool, n: u32) -> Result<Spot, String> {
    let read = |name: &str| {
        let path = session.join(name);
        std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    parse_spot(&read("notes.md")?, &read("game.log")?, derail, n)
}

// ---- the probe ----------------------------------------------------------------------------------

/// Lateral offsets of the ground probe, metres right of the track's centre: the bed's edges,
/// the rails, the centre.
pub const GROUND_OFFSETS: [f64; 5] = [-1.7, -0.75, 0.0, 0.75, 1.7];

/// Height of the rock surface straight under (or, with `up`, over) the point `x` metres right
/// of the rails' centre, measured from the rail plane along the level up; `None` when the ray
/// starts in rock or finds nothing within `reach`.
fn surface(
    field: &DensityField,
    pos: DVec3,
    right: DVec3,
    up: DVec3,
    x: f64,
    above: bool,
    reach: f64,
) -> Option<f64> {
    let base = pos + right * x;
    let dir = if above { up } else { -up };
    field
        .wall_hit(base + up * 0.5, dir, reach)
        .map(|hit| (hit - base).dot(up))
}

fn metres(v: Option<f64>) -> String {
    v.map_or("  none".to_string(), |v| format!("{v:+6.1}"))
}

/// Rock that hangs in the air: solid cells in a box about `centre` that are not connected
/// (face to face) to the box's boundary. Returns each island's cell count, centroid and
/// height span, largest first.
pub fn floating_rocks(
    field: &DensityField,
    centre: DVec3,
    half: DVec3,
    cell: f64,
) -> Vec<(usize, DVec3, f64, f64)> {
    let n = [
        (2.0 * half.x / cell) as usize + 1,
        (2.0 * half.y / cell) as usize + 1,
        (2.0 * half.z / cell) as usize + 1,
    ];
    let at = |i: usize, j: usize, k: usize| {
        centre - half + DVec3::new(i as f64, j as f64, k as f64) * cell
    };
    let idx = |i: usize, j: usize, k: usize| (i * n[1] + j) * n[2] + k;
    let mut solid = vec![false; n[0] * n[1] * n[2]];
    for i in 0..n[0] {
        for j in 0..n[1] {
            for k in 0..n[2] {
                solid[idx(i, j, k)] = field.density(at(i, j, k)) > 0.0;
            }
        }
    }
    let mut seen = vec![false; solid.len()];
    let mut stack = Vec::new();
    let flood = |stack: &mut Vec<(usize, usize, usize)>, seen: &mut Vec<bool>| {
        let mut cells = Vec::new();
        while let Some((i, j, k)) = stack.pop() {
            cells.push((i, j, k));
            let mut go = |a: usize, b: usize, c: usize| {
                let q = idx(a, b, c);
                if solid[q] && !seen[q] {
                    seen[q] = true;
                    stack.push((a, b, c));
                }
            };
            if i > 0 {
                go(i - 1, j, k)
            }
            if j > 0 {
                go(i, j - 1, k)
            }
            if k > 0 {
                go(i, j, k - 1)
            }
            if i + 1 < n[0] {
                go(i + 1, j, k)
            }
            if j + 1 < n[1] {
                go(i, j + 1, k)
            }
            if k + 1 < n[2] {
                go(i, j, k + 1)
            }
        }
        cells
    };
    for i in 0..n[0] {
        for j in 0..n[1] {
            for k in 0..n[2] {
                let edge =
                    i == 0 || j == 0 || k == 0 || i + 1 == n[0] || j + 1 == n[1] || k + 1 == n[2];
                let q = idx(i, j, k);
                if edge && solid[q] && !seen[q] {
                    seen[q] = true;
                    stack.push((i, j, k));
                }
            }
        }
    }
    flood(&mut stack, &mut seen);
    let mut out = Vec::new();
    for i in 0..n[0] {
        for j in 0..n[1] {
            for k in 0..n[2] {
                let q = idx(i, j, k);
                if solid[q] && !seen[q] {
                    seen[q] = true;
                    stack.push((i, j, k));
                    let cells = flood(&mut stack, &mut seen);
                    let mut c = DVec3::ZERO;
                    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
                    for (a, b, d) in &cells {
                        let p = at(*a, *b, *d);
                        c += p;
                        lo = lo.min(p.y);
                        hi = hi.max(p.y);
                    }
                    out.push((cells.len(), c / cells.len() as f64, lo, hi));
                }
            }
        }
    }
    out.sort_by_key(|a| std::cmp::Reverse(a.0));
    out
}

fn place_words(r: &Replay, seg: &Segment, s: f64, pos: DVec3) -> String {
    let halls = &r.field.carve.halls;
    match halls.place(seg.id, s, pos, 0.0) {
        HallPlace::Owner { hall, t } => format!("owns hall {hall} (blend {t:.2})"),
        HallPlace::Inside { hall, t } => {
            format!("inside hall {hall} of another track (blend {t:.2})")
        }
        HallPlace::Near => "near a hall, not in it (a tunnel of its own)".to_string(),
        HallPlace::Clear => "clear of every hall".to_string(),
    }
}

/// The segments whose carve holds `p`, as words: the piece the rails are on first.
fn carver_words(r: &Replay, p: DVec3, own: Option<SegmentId>) -> String {
    let carvers = r.field.carvers_at(p);
    if carvers.is_empty() {
        return "no track's carve (rock, or roughness only)".to_string();
    }
    let mut words: Vec<String> = Vec::new();
    for (id, sd, hall) in carvers {
        let name = r
            .names
            .get(&id)
            .cloned()
            .unwrap_or_else(|| "a piece dropped before the replay's field".to_string());
        let state = if Some(id) == own {
            ", THIS PIECE"
        } else if r.track.segment_by_id(id).is_none() {
            ", no longer in the track"
        } else {
            ""
        };
        words.push(format!(
            "seg {} {name}{state} ({}{:.1} m deep)",
            id.0,
            if hall { "its hall, " } else { "" },
            -sd
        ));
    }
    words.join("; ")
}

/// One line per `step` metres from `s0` to `s1`: the piece, the hall placement, the ground and
/// the roof over the centre line, the walls left and right at 1 m over the rails, and how many
/// other tracks' carves hold the air there. For finding where along a stretch something is
/// wrong before probing the spot.
pub fn scan(r: &Replay, s0: f64, s1: f64, step: f64) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "       s  piece            place    ground    roof    left   right  other carves  notes"
    );
    let mut s = s0;
    while s <= s1 + 1e-9 {
        let (Some(f), Some(seg)) = (r.track.eval(s), r.track.segment_at(s)) else {
            let _ = writeln!(
                out,
                "{s:8.0}  (no track here: dropped behind, past an open switch, or past a dead end)"
            );
            s += step;
            continue;
        };
        let (right, up) = level_basis(f.tangent);
        let place = match r.field.carve.halls.place(seg.id, s, f.pos, 0.0) {
            HallPlace::Owner { hall, .. } => format!("own {hall}"),
            HallPlace::Inside { hall, .. } => format!("in {hall}"),
            HallPlace::Near => "near".to_string(),
            HallPlace::Clear => "-".to_string(),
        };
        let at = f.pos + up;
        let wall = |dir: DVec3| r.field.wall_hit(at, dir, 60.0).map(|h| h.distance(at));
        let others = r
            .field
            .carvers_at(at)
            .iter()
            .filter(|(id, _, _)| *id != seg.id)
            .count();
        let mut notes = Vec::new();
        if r.field.density(f.pos + up * 0.6) > 0.0 {
            notes.push("ROCK IN THE CART'S WAY".to_string());
        }
        for h in seg.hazards.iter().filter(|h| h.contains(s)) {
            notes.push(h.name().to_string());
        }
        if seg.stub {
            notes.push("stub".to_string());
        }
        let _ = writeln!(
            out,
            "{s:8.0}  {:<15}  {place:<7}  {}  {}  {}  {}  {others:>12}  {}",
            seg.piece.name(),
            metres(surface(&r.field, f.pos, right, up, 0.0, false, 40.0)),
            metres(surface(&r.field, f.pos, right, up, 0.0, true, 60.0)),
            metres(wall(-right)),
            metres(wall(right)),
            notes.join(", ")
        );
        s += step;
    }
    let _ = writeln!(
        out,
        "(metres from the rail plane or from the centre line; none = no rock within 40 m down, 60 m up or sideways)"
    );
    out
}

/// The standard probe of the spot at arc length `s` of a replay that has ridden there: the
/// piece, the hall placement, the ground under the rails at five offsets, a cross-section of
/// the rock, rock hanging in the air nearby (`islands`: the flood fill takes a few seconds),
/// and which track's carve opened the air.
pub fn probe(r: &Replay, s: f64, islands: bool) -> String {
    let mut out = String::new();
    let (Some(f), Some(seg)) = (r.track.eval(s), r.track.segment_at(s)) else {
        let _ = writeln!(
            out,
            "no track at s = {s:.1} m: the replay has ridden to {:.0} m, keeps 120 m behind it, and its track ends at {:.0} m (a dead end, if that is short of the spot)",
            r.s,
            r.track.s_end().unwrap_or(0.0)
        );
        return out;
    };
    let (right, up) = level_basis(f.tangent);
    let field = &r.field;
    let halls = &field.carve.halls;
    let space = *r.planner.space();
    let opens = Opens::new(&space, Some(halls));

    // 1. The piece.
    let _ = writeln!(out, "== The piece at s = {s:.1} m ==");
    let _ = writeln!(
        out,
        "seg {} {}, {} branch, rho {:.1}; on {}{}{}",
        seg.id.0,
        segment_words(seg),
        seg.info.kind.name(),
        seg.info.rho,
        if segment_timbered(seg) {
            "timber"
        } else {
            "the gravel bed"
        },
        if seg.near_hall {
            ", near a hall (planner's flag)"
        } else {
            ""
        },
        if seg.info.forced {
            ", FORCED (the planner fell back to an unchecked piece)"
        } else {
            ""
        },
    );
    let pitch = f.tangent.y.asin().to_degrees();
    let bank = f.up.dot(right).asin().to_degrees();
    let _ = writeln!(
        out,
        "rails at ({:.1}, {:.1}, {:.1}), heading {:.0} deg, grade {pitch:+.1} deg, bank {bank:+.1} deg",
        f.pos.x,
        f.pos.y,
        f.pos.z,
        f.tangent.x.atan2(-f.tangent.z).to_degrees()
    );
    for h in seg
        .hazards
        .iter()
        .filter(|h| h.s1 > s - 40.0 && h.s0 < s + 40.0)
    {
        let _ = writeln!(
            out,
            "hazard: {} {:.0}-{:.0} m ({:+.0} m)",
            h.name(),
            h.s0,
            h.s1,
            h.s0 - s
        );
    }
    match r.track.next_switch() {
        Some(sw) => {
            let _ = writeln!(
                out,
                "next switch: frog at {:.0} m ({:+.0} m)",
                sw.frog_s,
                sw.frog_s - s
            );
        }
        None => {
            let _ = writeln!(out, "next switch: none planned yet");
        }
    }

    // 2. The hall placement.
    let _ = writeln!(out, "\n== Halls ==");
    let _ = writeln!(out, "the rails here: {}", place_words(r, seg, s, f.pos));
    let sec = opens.section(seg, s);
    let _ = writeln!(
        out,
        "section for the dressing: {} (blend {:.2}, half width {:.1} m, floor {:.1} m under the rails, crown {:.1} m over)",
        sec.kind.name(),
        sec.t,
        sec.half_width,
        sec.t * sec.depth,
        sec.height
    );
    if let Some(sp) = space.open_at(s) {
        let _ = writeln!(
            out,
            "the layout's open span here: {} {:.0}-{:.0} m",
            sp.kind.name(),
            sp.s0,
            sp.s1
        );
    }
    if let Some(hit) = halls.hit(f.pos) {
        let _ = writeln!(
            out,
            "nearest hall volume: hall {}, the rails {:.1} m right of and {:.1} m over its owner's rails, {:.1} m {} its surface{}",
            hit.hall,
            hit.x,
            hit.y,
            hit.sd.abs(),
            if hit.sd < 0.0 { "inside" } else { "outside" },
            if hit.z_out > 0.0 { format!(", {:.1} m past its end", hit.z_out) } else { String::new() }
        );
    }
    let mut any = false;
    for (k, h) in halls.halls.iter().enumerate() {
        if !h.near(f.pos, 150.0) {
            continue;
        }
        any = true;
        let owners: Vec<String> = h.owners.iter().map(|id| id.0.to_string()).collect();
        let _ = writeln!(
            out,
            "hall {k}: {} span {:.0}-{:.0} m of its owner (segs {}), box {:.0} x {:.0} x {:.0} m, {}",
            h.span.kind.name(),
            h.span.s0,
            h.span.s1,
            owners.join(", "),
            h.hi.x - h.lo.x,
            h.hi.y - h.lo.y,
            h.hi.z - h.lo.z,
            if h.owners.contains(&seg.id) { "owned by this piece" } else { "another piece's" }
        );
    }
    if !any {
        let _ = writeln!(out, "no hall within 150 m");
    }

    // 3. The ground under the rails.
    let _ = writeln!(out, "\n== Ground under the rails (m from the rail plane; the gravel bed's floor is cut at -0.6) ==");
    let _ = writeln!(
        out,
        "   s      x = -1.7   -0.75     0.0   +0.75    +1.7    roof over the centre"
    );
    for ds in [-10.0, -5.0, 0.0, 5.0, 10.0] {
        let Some(g) = r.track.eval(s + ds) else {
            continue;
        };
        let (rt, u) = level_basis(g.tangent);
        let cols: Vec<String> = GROUND_OFFSETS
            .iter()
            .map(|x| metres(surface(field, g.pos, rt, u, *x, false, 40.0)))
            .collect();
        let _ = writeln!(
            out,
            "{:6.0}{}    {}  {}",
            s + ds,
            if ds == 0.0 { " <" } else { "  " },
            cols.join("  "),
            metres(surface(field, g.pos, rt, u, 0.0, true, 60.0))
        );
    }

    // 4. A cross-section of the rock, looking along the direction of travel.
    let _ = writeln!(out, "\n== Cross-section at s = {s:.1} m, looking ahead (# rock, . air, = the rails, 0.5 m a column, 1 m a row) ==");
    for row in 0..=24 {
        let y = 14.0 - row as f64;
        let mut line = String::new();
        for col in 0..=80 {
            let x = -20.0 + col as f64 * 0.5;
            let rail = row == 14 && (x.abs() - 0.75).abs() < 0.26;
            line.push(if rail {
                '='
            } else if field.density(f.pos + right * x + up * y) > 0.0 {
                '#'
            } else {
                '.'
            });
        }
        let _ = writeln!(out, "{y:+5.0}  {line}");
    }
    let _ = writeln!(
        out,
        "       -20 m (left)                            0                                  +20 m (right)"
    );

    // 5. Whose carve opened the air.
    let _ = writeln!(out, "\n== Which track's carve opened the air ==");
    for (label, x, y) in [
        ("1 m over the rails", 0.0, 1.0),
        ("6 m left, 1 m up", -6.0, 1.0),
        ("6 m right, 1 m up", 6.0, 1.0),
        ("12 m left, 1 m up", -12.0, 1.0),
        ("12 m right, 1 m up", 12.0, 1.0),
        ("6 m over the rails", 0.0, 6.0),
        ("12 m over the rails", 0.0, 12.0),
        ("4 m under the rails", 0.0, -4.0),
    ] {
        let p = f.pos + right * x + up * y;
        let solid = field.density(p) > 0.0;
        let _ = writeln!(
            out,
            "{label:<20} {}: {}",
            if solid { "rock" } else { "air " },
            carver_words(r, p, Some(seg.id))
        );
    }

    // 6. Rock hanging in the air.
    if islands {
        let _ = writeln!(
            out,
            "\n== Rock hanging in the air within 40 m (1 m cells; islands of 4 cells or more) =="
        );
        let found = floating_rocks(
            field,
            f.pos + DVec3::Y * 8.0,
            DVec3::new(40.0, 22.0, 40.0),
            1.0,
        );
        let big: Vec<_> = found.iter().filter(|i| i.0 >= 4).collect();
        if big.is_empty() {
            let _ = writeln!(
                out,
                "none ({} speck(s) of 1 to 3 cells: the roughness)",
                found.len()
            );
        }
        for (cells, c, lo, hi) in big {
            let d = *c - f.pos;
            let along = d.dot(f.tangent);
            let _ = writeln!(
                out,
                "{cells} m3: {:.0} m {}, {:.0} m {}, from {:+.0} to {:+.0} m of the rails' height",
                along.abs(),
                if along >= 0.0 { "ahead" } else { "behind" },
                d.dot(right).abs(),
                if d.dot(right) >= 0.0 { "right" } else { "left" },
                lo - f.pos.y,
                hi - f.pos.y
            );
        }
    }
    out
}

// ---- pictures ---------------------------------------------------------------------------------

/// Size of a [`snapshot`], pixels.
pub const SNAP_SIZE: (usize, usize) = (400, 225);

/// A software camera over the chunks the game would hold ([`Replay::held`]): the picture from
/// `eye` looking along `forward`, row by row. Rock is grey (lit from the eye, fading with
/// distance), rock seen from behind (an open shell: a chunk is missing in front of it) red,
/// nothing at all magenta.
pub fn snapshot(r: &Replay, eye: DVec3, forward: DVec3) -> Vec<[u8; 3]> {
    snapshot_with(r, eye, forward, &[], SNAP_SIZE)
}

/// A coloured triangle drawn into a [`snapshot_with`] picture with the rock: rails, timber.
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    pub tri: [DVec3; 3],
    pub colour: [u8; 3],
}

/// A square-sawn beam from `a` to `b`, `w` wide and `h` tall about `up`, as [`Paint`].
pub fn paint_beam(a: DVec3, b: DVec3, up: DVec3, w: f64, h: f64, colour: [u8; 3]) -> Vec<Paint> {
    let axis = (b - a).normalize_or_zero();
    let mut side = axis.cross(up);
    if side.length_squared() < 1e-6 {
        side = axis.cross(DVec3::X);
    }
    let side = side.normalize() * (w * 0.5);
    let up = side.cross(axis).normalize() * (h * 0.5);
    let c = |k: usize| {
        (if k & 1 != 0 { b } else { a })
            + (if k & 2 != 0 { side } else { -side })
            + (if k & 4 != 0 { up } else { -up })
    };
    let mut out = Vec::with_capacity(12);
    for q in [
        [0, 1, 3, 2],
        [4, 6, 7, 5],
        [0, 4, 5, 1],
        [2, 3, 7, 6],
        [0, 2, 6, 4],
        [1, 5, 7, 3],
    ] {
        for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
            out.push(Paint {
                tri: t.map(c),
                colour,
            });
        }
    }
    out
}

/// Timber beams ([`crate::timber`]) as [`Paint`], in the ties' wood with a little variation
/// from beam to beam.
pub fn paint_timber(beams: &[crate::timber::Beam]) -> Vec<Paint> {
    let mut out = Vec::with_capacity(beams.len() * 12);
    for b in beams {
        if b.is_empty() {
            continue;
        }
        let (k0, k1, k2) = b.key;
        let j = (crate::rng::hash3(k0, k1, k2) >> 40) as f64 / (1u64 << 24) as f64;
        let base = 0.38 + 0.09 * (2.0 * j - 1.0);
        let colour = if k2 == crate::timber::STEEL_KEY {
            [150, 150, 160]
        } else {
            [base, base * 0.72, base * 0.5].map(|c| (c.sqrt() * 255.0) as u8)
        };
        out.extend(paint_beam(b.a, b.b, b.up, b.w, b.h, colour));
    }
    out
}

/// Where the ray from `eye` along `dir` meets the triangle: the distance and how the triangle
/// faces the ray (the dot of its normal with `dir`).
#[inline]
fn ray_tri(eye: DVec3, dir: DVec3, tri: &[DVec3; 3]) -> Option<(f64, f64)> {
    let (e1, e2) = (tri[1] - tri[0], tri[2] - tri[0]);
    let hh = dir.cross(e2);
    let a = e1.dot(hh);
    if a.abs() < 1e-9 {
        return None;
    }
    let sv = eye - tri[0];
    let uu = sv.dot(hh) / a;
    if !(0.0..=1.0).contains(&uu) {
        return None;
    }
    let q = sv.cross(e1);
    let vv = dir.dot(q) / a;
    if vv < 0.0 || uu + vv > 1.0 {
        return None;
    }
    let t = e2.dot(q) / a;
    (t > 0.2).then(|| (t, e1.cross(e2).normalize().dot(dir)))
}

/// [`snapshot`] at another size, with `paint` drawn among the rock (lit like it, in its own
/// colours).
pub fn snapshot_with(
    r: &Replay,
    eye: DVec3,
    forward: DVec3,
    paint: &[Paint],
    (w, h): (usize, usize),
) -> Vec<[u8; 3]> {
    let cell = r.field.params.cell_size;
    // The paint in groups with a bounding sphere each, like the chunks.
    let groups: Vec<(DVec3, f64, &[Paint])> = paint
        .chunks(48)
        .map(|g| {
            let n = (g.len() * 3) as f64;
            let centre = g.iter().flat_map(|p| p.tri).sum::<DVec3>() / n;
            let radius = g
                .iter()
                .flat_map(|p| p.tri)
                .map(|p| p.distance(centre))
                .fold(0.0, f64::max);
            (centre, radius, g)
        })
        .collect();
    let chunks: Vec<(DVec3, f64, Vec<DVec3>)> = r
        .held
        .keys()
        .filter_map(|c| {
            let m = mesh_chunk_styled(
                &r.field.chunk_field(*c),
                *c,
                cell,
                r.field.params.mesh_style,
            );
            if m.is_empty() {
                return None;
            }
            let o = c.origin(cell);
            let tris: Vec<DVec3> = m
                .positions
                .iter()
                .map(|p| {
                    r.field
                        .to_world(o + DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64))
                })
                .collect();
            let centre = tris.iter().copied().sum::<DVec3>() / tris.len() as f64;
            let radius = tris.iter().map(|p| p.distance(centre)).fold(0.0, f64::max);
            (centre.distance(eye) < 260.0).then_some((centre, radius, tris))
        })
        .collect();
    let forward = forward.normalize();
    let right = forward.cross(DVec3::Y).normalize();
    let up = right.cross(forward);
    let tan = (40.0f64).to_radians().tan();
    let mut out = Vec::with_capacity(w * h);
    for j in 0..h {
        for i in 0..w {
            let u = (2.0 * (i as f64 + 0.5) / w as f64 - 1.0) * tan * w as f64 / h as f64;
            let v = (1.0 - 2.0 * (j as f64 + 0.5) / h as f64) * tan;
            let dir = (forward + right * u + up * v).normalize();
            let mut best: Option<(f64, f64)> = None;
            for (centre, radius, tris) in &chunks {
                let to = *centre - eye;
                let t = to.dot(dir);
                if t < -radius || (to - dir * t).length() > *radius {
                    continue;
                }
                for tri in tris.as_chunks::<3>().0 {
                    if let Some((t, facing)) = ray_tri(eye, dir, tri) {
                        if best.is_none_or(|b| t < b.0) {
                            best = Some((t, facing));
                        }
                    }
                }
            }
            let mut painted: Option<[u8; 3]> = None;
            for (centre, radius, group) in &groups {
                let to = *centre - eye;
                let t = to.dot(dir);
                if t < -radius || (to - dir * t).length() > *radius {
                    continue;
                }
                for p in *group {
                    if let Some((t, facing)) = ray_tri(eye, dir, &p.tri) {
                        if best.is_none_or(|b| t < b.0) {
                            best = Some((t, facing));
                            let fade = (1.0 - t / 220.0).clamp(0.15, 1.0);
                            let lit = (0.45 + 0.55 * facing.abs()) * fade;
                            painted = Some(p.colour.map(|c| (c as f64 * lit) as u8));
                        }
                    }
                }
            }
            if let Some(c) = painted {
                out.push(c);
                continue;
            }
            out.push(match best {
                None => [255, 0, 255],
                Some((t, facing)) => {
                    let fade = (1.0 - t / 220.0).clamp(0.15, 1.0);
                    let lit = (0.35 + 0.65 * facing.abs()) * fade;
                    let g = (lit * 235.0) as u8;
                    // The mesher winds its triangles so the normal points into the air.
                    if facing > 0.0 {
                        [g.max(90), 0, 0]
                    } else {
                        [g, g, g]
                    }
                }
            });
        }
    }
    out
}

/// Eight [`snapshot`]s from 2.2 m over the rails at `s` into `dir`, as PNG files a pane can
/// read: ahead, back, the sides, and back to the left, right, up and down. The replay must
/// have ridden there with [`Replay::ride_holding`]. Returns the files written.
pub fn views(r: &Replay, s: f64, dir: &Path) -> Result<Vec<PathBuf>, String> {
    let f = r.track.eval(s).ok_or(format!("no track at s = {s:.1} m"))?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let (right, up) = level_basis(f.tangent);
    let eye = f.pos + up * 2.2;
    let mut files = Vec::new();
    for (name, look) in [
        ("ahead", f.tangent),
        ("back", -f.tangent),
        ("back_left", -f.tangent - right * 0.8),
        ("back_right", -f.tangent + right * 0.8),
        ("back_up", -f.tangent + up * 0.6),
        ("back_down", -f.tangent - up * 0.6),
        ("left", -right),
        ("right", right),
    ] {
        let path = dir.join(format!("{name}.png"));
        let pixels = snapshot(r, eye, look);
        std::fs::write(&path, png(&pixels, SNAP_SIZE.0, SNAP_SIZE.1))
            .map_err(|e| format!("{}: {e}", path.display()))?;
        files.push(path);
    }
    Ok(files)
}

/// An RGB picture (`pixels` row by row, `w` by `h`) as a PNG file's bytes: stored
/// (uncompressed) deflate blocks, so the crate needs no image library. For this module's
/// pictures and any other headless tool's (a map of a seed).
pub fn png(pixels: &[[u8; 3]], w: usize, h: usize) -> Vec<u8> {
    let mut raw = Vec::with_capacity((w * 3 + 1) * h);
    for y in 0..h {
        raw.push(0u8);
        for x in 0..w {
            raw.extend_from_slice(&pixels[y * w + x]);
        }
    }
    let mut z = vec![0x78u8, 0x01];
    let mut i = 0;
    while i < raw.len() {
        let n = (raw.len() - i).min(65535);
        let last = i + n == raw.len();
        z.push(u8::from(last));
        z.extend_from_slice(&(n as u16).to_le_bytes());
        z.extend_from_slice(&(!(n as u16)).to_le_bytes());
        z.extend_from_slice(&raw[i..i + n]);
        i += n;
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in &raw {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    fn crc32(data: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for &b in data {
            crc ^= b as u32;
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut chunk = |kind: &[u8; 4], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut c = Vec::with_capacity(4 + data.len());
        c.extend_from_slice(kind);
        c.extend_from_slice(data);
        out.extend_from_slice(&c);
        out.extend_from_slice(&crc32(&c).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(b"IHDR", &ihdr);
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    out
}

/// The longer edge of a small copy, in pixels (see [`write_png`]).
pub const SMALL_EDGE: usize = 800;

/// A picture shrunk by a whole factor, each pixel the mean of a block, until its longer edge
/// is at most `max_edge`. A picture already that small comes back as it is.
pub fn shrink(
    pixels: &[[u8; 3]],
    w: usize,
    h: usize,
    max_edge: usize,
) -> (Vec<[u8; 3]>, usize, usize) {
    let k = w.max(h).div_ceil(max_edge.max(1)).max(1);
    if k == 1 {
        return (pixels.to_vec(), w, h);
    }
    let (sw, sh) = (w.div_ceil(k), h.div_ceil(k));
    let mut out = Vec::with_capacity(sw * sh);
    for sy in 0..sh {
        for sx in 0..sw {
            let (mut sum, mut n) = ([0u32; 3], 0u32);
            for y in sy * k..((sy + 1) * k).min(h) {
                for x in sx * k..((sx + 1) * k).min(w) {
                    let p = pixels[y * w + x];
                    for c in 0..3 {
                        sum[c] += p[c] as u32;
                    }
                    n += 1;
                }
            }
            out.push([(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8]);
        }
    }
    (out, sw, sh)
}

/// Writes a picture to `path` and a small copy beside it, `<name>-small.png` (longer edge at
/// most [`SMALL_EDGE`]), and returns the small copy's path. A pane reads the small one: a
/// picture costs context by its pixels, and the full one is for a person's eyes (RETRO
/// "impl-r10-5" item 4).
pub fn write_png(path: &Path, pixels: &[[u8; 3]], w: usize, h: usize) -> std::io::Result<PathBuf> {
    std::fs::write(path, png(pixels, w, h))?;
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let small = path.with_file_name(format!("{stem}-small.png"));
    let (px, sw, sh) = shrink(pixels, w, h, SMALL_EDGE);
    std::fs::write(&small, png(&px, sw, sh))?;
    Ok(small)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTES: &str = "# Play-test notes, 2026-12-18 19:18:25\n\nMinecart 0.2.0 on windows.\n\n\
## Derail 1 · 19:18:25 · hit the end of the rail\n\n> (automatic entry)\n\n\
- here: Straight [Fast branch, rho 0.5] (1730–1816 m), s = 1784.0 m, 1764 m into the run\n\
- seed 11, run time 106.2 s\n\n\
## Note 1 · 19:23:18 · Note\n\n> there's some kind of overlap here\n> second line\n\n\
- screenshot: note-01-small.png (full size: note-01.png)\n\
- here: Straight [Safe branch, rho 0.3] (1338–1388 m), s = 1344.7 m, 1325 m into the run\n\
- last lock: \"LOCKED\" at run 91.2 s (4.1 s ago), 2 switch(es) taken\n\
- seed 2770036832998779474, run time 95.4 s\n";

    const LOG: &str = "19:16:38.848 INFO  minecart: build: abc1234 (2026-12-18 19:00 UTC)\n\
19:17:03.462 INFO  minecart::plugins::track: switch at s = 264 m (decided at 264.0 m, run time 23.7 s): left branch (Rich) with lean -0.12; 6 segment(s) dropped\n\
19:18:25.966 INFO  minecart::plugins::tester_notes: derail 1 recorded → X\n\
19:21:19.561 INFO  minecart::plugins::run: new seed 2770036832998779474\n\
19:21:19.562 INFO  minecart::plugins::run: restart: run time 151.1 s, s = 2752 m, seed 2770036832998779474\n\
19:21:42.318 INFO  minecart::plugins::track: switch at s = 252 m (decided at 251.9 m, run time 22.7 s): left branch (Safe) with lean -0.47; 4 segment(s) dropped\n\
19:22:10.894 INFO  minecart::plugins::track: switch at s = 674 m (decided at 674.3 m, run time 51.3 s): straight branch (Safe) by default with lean -0.00\n\
19:22:40.000 INFO  minecart::plugins::tester_notes: note 1 flagged at run 80.0 s, s = 1100 m → X\n\
19:22:41.000 INFO  minecart::plugins::tester_notes: note 1 discarded (0 character(s) typed)\n\
19:22:50.812 INFO  minecart::plugins::track: switch at s = 1278 m (decided at 1278.4 m, run time 91.2 s): right branch (Safe) by default with lean +0.00\n\
19:22:55.526 INFO  minecart::plugins::tester_notes: note 1 flagged at run 95.4 s, s = 1345 m → X\n\
19:23:18.032 INFO  minecart::plugins::tester_notes: note 1 saved → X\n\
19:24:15.684 INFO  minecart::plugins::track: switch at s = 2012 m (decided at 2012.4 m, run time 126.2 s): straight branch (Safe) by default\n";

    #[test]
    fn a_note_gives_its_seed_place_and_the_runs_switches() {
        let spot = parse_spot(NOTES, LOG, false, 1).unwrap();
        assert_eq!(spot.what, "Note 1");
        assert_eq!(spot.text, "there's some kind of overlap here second line");
        assert_eq!(spot.seed, 2770036832998779474);
        assert_eq!(spot.s, 1344.7);
        // Only this run's switches (after the restart), up to the flag that was saved: the
        // one after the discarded flag counts, the one after the note does not.
        assert_eq!(
            spot.switches,
            vec![(252.0, 'L'), (674.0, 'S'), (1278.0, 'R')]
        );
        assert_eq!(spot.route(), "LSR");
        assert_eq!(
            spot.build.as_deref(),
            Some("abc1234 (2026-12-18 19:00 UTC)")
        );
    }

    #[test]
    fn a_derail_entry_reads_the_first_run() {
        let spot = parse_spot(NOTES, LOG, true, 1).unwrap();
        assert_eq!((spot.seed, spot.s), (11, 1784.0));
        assert_eq!(spot.switches, vec![(264.0, 'L')]);
        assert!(parse_spot(NOTES, LOG, false, 9).is_err());
        assert!(parse_spot(NOTES, LOG, true, 2).is_err());
    }

    #[test]
    fn the_frog_check_catches_a_replay_that_left_the_route() {
        let spot = parse_spot(NOTES, LOG, false, 1).unwrap();
        assert_eq!(spot.check_frogs(&[251.9, 674.3, 1278.4]), Ok(3));
        assert!(spot.check_frogs(&[251.9, 700.0, 1278.4]).is_err());
        assert!(spot.check_frogs(&[251.9, 674.3]).is_err());
        assert!(spot.check_frogs(&[251.9, 674.3, 1278.4, 1300.0]).is_err());
    }

    #[test]
    fn a_ride_is_the_same_twice_and_the_probe_reads_it() {
        let ride = || {
            let mut r = Replay::new(4);
            r.ride("", 250.0);
            r
        };
        let (a, b) = (ride(), ride());
        assert_eq!(a.frogs, b.frogs);
        let s = 240.0;
        assert_eq!(a.track.eval(s).unwrap().pos, b.track.eval(s).unwrap().pos);
        let text = probe(&a, s, false);
        for part in [
            "== The piece",
            "== Halls",
            "== Ground under the rails",
            "== Cross-section",
            "== Which track's carve",
        ] {
            assert!(text.contains(part), "the probe lacks {part}:\n{text}");
        }
        // The cart's own piece carved the air it rides in, and there is ground under it.
        assert!(text.contains("THIS PIECE"), "{text}");
        let f = a.track.eval(s).unwrap();
        let (right, up) = level_basis(f.tangent);
        assert!(surface(&a.field, f.pos, right, up, 0.0, false, 40.0).is_some_and(|g| g < 0.0));
        assert!(scan(&a, s - 60.0, s, 20.0).lines().count() >= 5);
        // Past what the replay holds: said, not a panic.
        assert!(probe(&a, 60.0, false).starts_with("no track"));
        // A route the track does not have is an error, not a panic.
        // (Seed 4's first switch, at 244 m, goes left or straight.)
        let err = Replay::new(4).try_ride("R", 400.0).unwrap_err();
        assert!(err.contains("switch 1 at 244 m has no Right"), "{err}");
    }

    #[test]
    fn a_png_is_a_png() {
        let bytes = png(&[[255, 0, 0], [0, 255, 0], [0, 0, 255], [9, 9, 9]], 2, 2);
        assert_eq!(
            &bytes[..8],
            &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]
        );
        assert_eq!(&bytes[12..16], b"IHDR");
        assert_eq!(&bytes[bytes.len() - 8..bytes.len() - 4], b"IEND");
    }

    #[test]
    fn a_small_copy_is_the_mean_of_its_blocks() {
        // 5 by 3 down to at most 2 on the longer edge: blocks of 3, the last column 2 wide.
        let mut px = vec![[0u8, 0, 0]; 15];
        for (i, p) in px.iter_mut().enumerate() {
            *p = [(i % 5) as u8 * 10, 90, 0];
        }
        let (small, w, h) = shrink(&px, 5, 3, 2);
        assert_eq!((w, h), (2, 1));
        assert_eq!(small, vec![[10, 90, 0], [35, 90, 0]]);
        // Already small enough: untouched.
        assert_eq!(shrink(&px, 5, 3, 5), (px.clone(), 5, 3));

        let dir = std::env::temp_dir().join(format!("minecart-small-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let big = vec![[7u8, 8, 9]; 1600 * 1000];
        let small = write_png(&dir.join("top.png"), &big, 1600, 1000).unwrap();
        assert_eq!(small, dir.join("top-small.png"));
        let bytes = std::fs::read(&small).unwrap();
        assert_eq!(&bytes[16..24], &[0, 0, 3, 32, 0, 0, 1, 244], "800 by 500");
        assert!(dir.join("top.png").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
