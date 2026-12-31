//! The planner of the test yard and its laps (SPEC §5.3): a tree of live **leaves** (one per open
//! end, more where switches stand open) extended only at **segment-entry events** to a horizon
//! `H = max(horizon_min, horizon_time · v_hi)` past the end of the segment just entered. What it
//! lays is given ([`crate::yard`]: pieces, sheets of tracks side by side, switches, crossings);
//! the only live inputs are the entry events and the choices, so the same choices give the same
//! track regardless of frame timing. The endless mine lays its own track ([`crate::mine`]).
//!
//! Each piece is integrated with the turtle and given a predicted speed band; an airtime piece
//! also gets its flight, a [`Piece::Jump`] the **full gap** the flight clears.
//!
//! At a frog [`Planner::resolve`] records the choice (lean past the deadzone, else the switch's
//! default), cuts the unchosen branch to its `stub_len` stub, drops the discarded leaves and
//! then plans for the newly entered branch.

use std::collections::VecDeque;
use std::sync::Arc;

use glam::DVec3;

use super::flight::{first_lift_off, simulate_flight};
use super::graph::{
    Band, Branch, Crossed, Cut, FlightTop, Hazard, HazardKind, Node, NodeId, NodeKind, Route,
    Segment, SegmentId, SegmentInfo, Show, Side, Switch, Track,
};
use super::los::{level_up, visible_through_tube};
use super::piece::Piece;
use super::sheet::{switch_kind, InWay, Leg, Sheet, Stop};
use super::speed::SpeedModel;
use super::turtle::{frame_at, Sample, Turtle, TurtleState};
use crate::rng::{child_id, fnv1a, hash3};

/// Planner constants (SPEC §16). Changing them mid-run would change the mine, so the app applies
/// edits at the next restart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanParams {
    /// Where the cart starts along the track (the energy profile starts at `v_start` there).
    pub start_s: f64,
    /// Push-off speed at the start, m/s; the predicted band starts here too. 0 after the R4
    /// check-in: the user preferred a standing start into an opening drop over a push.
    pub v_start: f64,
    /// Length of the first piece, always a straight (the cart starts `start_s` into it).
    pub first_straight: f64,
    /// The opening drop right after the first straight (user, R4: "start slow but accelerate
    /// down a hill right at the beginning"): a `Drop` of this angle, ramp and hold length.
    /// Zero angle = no opening drop.
    pub opening_drop_angle: f64,
    pub opening_drop_ramp: f64,
    pub opening_drop_hold: f64,
    pub horizon_min: f64,
    pub horizon_time: f64,
    pub t_react_start: f64,
    pub t_react_end: f64,
    pub difficulty_scale: f64,
    pub friction_slope: f64,
    /// The global descent bias: the base descent at the start, and how it steepens with the
    /// distance run, `pitch_base_start − pitch_base_gain · ln(1 + dist / pitch_base_dist)`
    /// (user, 2026-12-18: "I do want the tracks to get steeper as the game progresses ...
    /// like a log function", "make the log curve cover the whole game": −4° at the start,
    /// −6.1° at 3 km, −6.9° at 9 km, −8.0° at 36 km, −8.5° at 72 km, without end; until then
    /// −4° to −7° with the difficulty, which levels off by 9 km).
    pub pitch_base_start: f64,
    pub pitch_base_gain: f64,
    pub pitch_base_dist: f64,
    /// Greybox tube for the line-of-sight test.
    pub tube_radius: f64,
    pub tube_axis_height: f64,
    /// The chase camera's eye, relative to the cart: behind along the track and above the rails.
    pub eye_back: f64,
    pub eye_up: f64,
    /// An airtime piece must land at least this far before its end.
    pub landing_margin: f64,
    /// `stub_len`: how much of the unchosen branch stays, ending in a closed wall. SPEC §16
    /// says ≈ 60 m; 120 m since the R5 play-test, because the sight line down the fork's 120 m
    /// curve is ≈ 80 m and a wall inside it read as the world being cut off (user: "an
    /// overoptimization"). Beyond the bend and in the fog the end is out of sight.
    pub stub_len: f64,
    /// Lean past balance (`minecart_sim::choice_signal`, ± of `y_max`, read from the stick)
    /// beyond this takes a branch at the frog; inside it the switch's default route is taken.
    /// 0.12 since the R6 play-test (user: "basically any lean at all should change routes").
    pub switch_deadzone: f64,
    /// The un-braked `v_lo` flight must land at least this many gap lengths past the lip
    /// (SPEC §7.2: "≥ 20 % margin").
    pub jump_margin: f64,
    /// The fog's visibility range: no tell counts beyond it (SPEC §7.1 "fog counts").
    pub tell_max_dist: f64,
    /// Where the yard opens up (R10): its caverns and its timbered stretch along the ridden arc
    /// length.
    pub space: crate::space::SpaceParams,
    /// The test yard (`crate::yard`, W1b). Off in the endless mine, which lays its own track.
    pub yard: bool,
}

impl Default for PlanParams {
    fn default() -> Self {
        let deg = f64::to_radians;
        Self {
            start_s: 20.0,
            v_start: 0.0,
            first_straight: 26.0,
            opening_drop_angle: deg(15.0),
            opening_drop_ramp: 8.0,
            opening_drop_hold: 25.0,
            horizon_min: 250.0,
            horizon_time: 8.0,
            t_react_start: 3.0,
            t_react_end: 1.2,
            difficulty_scale: 3000.0,
            friction_slope: 0.3,
            pitch_base_start: deg(-4.0),
            pitch_base_gain: deg(0.8),
            pitch_base_dist: 250.0,
            tube_radius: 3.5,
            tube_axis_height: 0.8,
            eye_back: 6.5,
            eye_up: 2.4,
            landing_margin: 4.0,
            stub_len: 120.0,
            switch_deadzone: 0.12,
            jump_margin: 1.2,
            tell_max_dist: 150.0,
            space: crate::space::SpaceParams::default(),
            yard: false,
        }
    }
}

impl PlanParams {
    /// The test yard (`crate::yard`): its fixed lap and hollows, a rolling start, no opening
    /// drop.
    pub fn yard() -> Self {
        let d = Self::default();
        Self {
            yard: true,
            first_straight: crate::yard::FIRST_STRAIGHT,
            opening_drop_angle: 0.0,
            v_start: crate::yard::YARD_SPEED,
            space: crate::space::SpaceParams {
                yard: true,
                ..d.space
            },
            ..d
        }
    }

    /// The yard's lap chosen by name (`crate::yard::use_lap`, to be called first), begun at
    /// the speed its entry in the list names.
    pub fn lap() -> Self {
        Self {
            v_start: crate::yard::chosen().v_start,
            ..Self::yard()
        }
    }

    /// The test yard's curves to feel (`crate::yard::use_curves`, to be called first): the
    /// yard begun at the speed a cart coasts at on a deep line's grade.
    pub fn curves() -> Self {
        Self {
            v_start: crate::yard::CURVES_SPEED,
            ..Self::yard()
        }
    }

    /// `d(dist) = 1 − exp(−dist / D)` (SPEC §7.5).
    pub fn difficulty(&self, dist: f64) -> f64 {
        1.0 - (-dist.max(0.0) / self.difficulty_scale).exp()
    }

    pub fn friction_scale(&self, d: f64) -> f64 {
        1.0 - self.friction_slope * d
    }

    pub fn t_react(&self, d: f64) -> f64 {
        self.t_react_start + (self.t_react_end - self.t_react_start) * d
    }

    /// The base descent `dist` metres into the run (negative: downhill).
    pub fn pitch_base(&self, dist: f64) -> f64 {
        let dist = dist.max(0.0) / self.pitch_base_dist.max(1.0);
        self.pitch_base_start - self.pitch_base_gain * dist.ln_1p()
    }

    /// `H = max(horizon_min, horizon_time · v_hi)`.
    pub fn horizon(&self, v_hi: f64) -> f64 {
        self.horizon_min.max(self.horizon_time * v_hi)
    }
}

/// Counts of what was laid and chosen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanStats {
    pub segments: u64,
    pub switches: u64,
    /// Switches resolved, and how many of those took the default (no lean past the deadzone).
    pub choices: u64,
    pub defaults: u64,
}

/// A piece integrated from a leaf, before it is laid.
struct Eval {
    samples: Vec<Sample>,
    end: TurtleState,
    bands: Vec<Band>,
    flight: Option<(f64, f64)>,
    flight_top: Option<FlightTop>,
    /// Hazards the piece carries (a `Jump`'s full gap, what stands on a sheet's track).
    hazards: Vec<Hazard>,
}

/// What [`Planner::flown`] finds: lift-off and landing, the highest flight, a gap.
type Flown = (Option<(f64, f64)>, Option<FlightTop>, Option<Hazard>);

/// What a piece is laid under.
#[derive(Clone, Copy, Debug)]
struct Ctx {
    d: f64,
    friction_scale: f64,
    band: Band,
}

/// The branch roots (first segment of each switch branch) a path has taken from the run start.
type Lineage = Arc<Vec<SegmentId>>;

/// One open end of the plan: the state the next piece on that path continues from.
#[derive(Clone, Debug)]
struct Leaf {
    /// Id of the last committed segment on this path; the next id is `child_id(id, 0)`.
    id: u64,
    cursor: TurtleState,
    band: Band,
    index: u64,
    /// Recently planned samples (a few hundred metres), for the line-of-sight test.
    recent: VecDeque<Sample>,
    lineage: Lineage,
    /// Unresolved switches between the cart and this leaf.
    open: u32,
    /// Not the open end of the drawn track but of the cart's ways over a sheet.
    walk: Option<Walk>,
    /// On a yard lap: the last switch passed, with the index of its first piece, and the way out.
    turn: Option<(u64, &'static crate::yard::Switch, Route)>,
}

/// Where a leaf stands that lays the cart's ways over a sheet ([`Sheet`]).
#[derive(Clone, Debug)]
struct Walk {
    sheet: &'static Sheet,
    /// The pose the sheet was laid from.
    base: TurtleState,
    /// The ways on from here, by route.
    ways: Vec<(Route, Leg)>,
}

/// With this many open choices behind it a way over a sheet waits at the next one, or the open
/// ends would double at every change of lane.
const WALK_OPEN_MAX: u32 = 2;

/// What closes a stretch of one track of a sheet laid from `base_s` and what lies on it, as
/// hazards.
fn lane_stops(
    sheet: &Sheet,
    base_s: f64,
    strand: usize,
    z0: f64,
    z1: f64,
) -> impl Iterator<Item = Hazard> + '_ {
    let closed = sheet.closed_on(strand, z0, z1).flat_map(Stop::hazards);
    let passed = sheet.in_way_on(strand, z0, z1).filter_map(InWay::hazard);
    let mut all: Vec<Hazard> = closed
        .chain(passed)
        .map(|h| Hazard {
            see_from_s: base_s,
            ..h.moved(base_s)
        })
        .collect();
    all.sort_by(|a, b| a.s0.total_cmp(&b.s0));
    all.into_iter()
}

impl Leaf {
    /// Waiting at a choice until an earlier one is made.
    fn held(&self) -> bool {
        self.open >= WALK_OPEN_MAX
            && (self.walk.as_ref().is_some_and(|w| w.ways.len() > 1)
                || (self.turn.is_some()
                    && crate::yard::switch(self.index.saturating_sub(1)).is_some()))
    }
}

/// What [`Planner::resolve`] did.
#[derive(Clone, Debug, PartialEq)]
pub struct Resolution {
    pub switch: NodeId,
    pub route: Route,
    /// The lean did not pick a branch, so the switch's default route was taken.
    pub by_default: bool,
    pub cut: Cut,
    /// Segments planned for the newly entered branch.
    pub added: Vec<SegmentId>,
}

#[derive(Clone, Debug)]
pub struct Planner {
    seed: u64,
    pub params: PlanParams,
    pub model: SpeedModel,
    leaves: Vec<Leaf>,
    last_entered: Option<SegmentId>,
    pub stats: PlanStats,
    /// The open-span layout (R10), a function of `params.space` alone.
    space: crate::space::SpaceLayout,
}

/// How much planned track the line-of-sight test can look back over, metres.
const RECENT_LEN: f64 = 400.0;
/// The effective gravity's tilt may swing at most this much (radians) from 8 m before a
/// one-sided gap to 4 m after it, at either end of the band.
const GAP_TILT_SWING: f64 = 6.0 * std::f64::consts::PI / 180.0;
const PURPOSE_ROOT: u64 = fnv1a("root");
const PURPOSE_NODE: u64 = fnv1a("node");
/// A side obstacle must also be holdable this much steeper than its `phi` (the player's room
/// above the dodge angle; below it the beam is hit anyway).
pub const OBSTACLE_PHI_SLACK: f64 = 15.0 * std::f64::consts::PI / 180.0;
/// A curve for the hazard-side rule: lateral curvature tighter than this radius anywhere
/// across a two-wheel hazard's lead-in and run puts the beam on the outer wall only and takes
/// the outer rail of a one-sided gap (user, 2026-12-17: "the obstacles should never force you
/// to lean the opposite way you'd lean through a turn"; the 2026-12-16 rule had it on the
/// inner side, which made the lean away from the turn).
pub const OBSTACLE_CURVE_RADIUS: f64 = 400.0;

/// The inner side of the curve over `samples[from..to]` for the hazard-side rule:
/// `Some(None)` on a straight (no lateral curvature tighter than [`OBSTACLE_CURVE_RADIUS`]),
/// `Some(Some(side))` when every tight bend turns the same way, `None` when they differ.
fn curve_inner_side(samples: &[Sample], from: usize, to: usize) -> Option<Option<Side>> {
    let mut inner: Option<Side> = None;
    for smp in &samples[from.min(to)..to] {
        let k = smp.frame.curvature.dot(smp.frame.right);
        if k.abs() * OBSTACLE_CURVE_RADIUS < 1.0 {
            continue;
        }
        let side = if k > 0.0 { Side::Right } else { Side::Left };
        match inner {
            None => inner = Some(side),
            Some(prev) if prev != side => return None,
            _ => {}
        }
    }
    Some(inner)
}

/// The side a two-wheel hazard may take over `samples[from..to]`: the **outer** side of the
/// curve (lifting the outer wheels leans further into the turn, the way the player already
/// leans), `Some(None)` on a straight (either side), `None` when the bends differ.
pub fn curve_outer_side(samples: &[Sample], from: usize, to: usize) -> Option<Option<Side>> {
    curve_inner_side(samples, from, to).map(|inner| inner.map(|side| side.other()))
}

/// Whether the effective gravity swings by no more than a two-wheel pose can follow over these
/// samples, at either end of the band.
pub fn tilt_steady(
    model: &SpeedModel,
    samples: &[Sample],
    bands: &[Band],
    window: std::ops::Range<usize>,
) -> bool {
    [0usize, 1].iter().all(|which| {
        let (mut lo_t, mut hi_t) = (f64::INFINITY, f64::NEG_INFINITY);
        for i in window.clone() {
            let b = bands[i];
            let v = if *which == 0 { b.lo } else { b.hi };
            let (f_r, f_u) = model.specific_force(&samples[i].frame, v);
            let t = crate::maths::atan2(f_r, -f_u);
            lo_t = lo_t.min(t);
            hi_t = hi_t.max(t);
        }
        hi_t - lo_t <= GAP_TILT_SWING
    })
}

/// Whether the wheels on `side` can be lifted to each of these rolls (degrees) and held there
/// over these samples, at either end of the band.
pub fn holds_on_two(
    model: &SpeedModel,
    samples: &[Sample],
    bands: &[Band],
    mut window: std::ops::Range<usize>,
    side: Side,
    degrees: &[f64],
) -> bool {
    window.all(|i| {
        let (f, b) = (&samples[i].frame, bands[i]);
        degrees.iter().all(|deg| {
            let phi = deg.to_radians();
            model.pose_holdable(f, b.lo, side.x_sign(), phi)
                && model.pose_holdable(f, b.hi, side.x_sign(), phi)
        })
    })
}

/// Child index of the next piece on a chain; a fork's is `Route::child_index` (1 / 2 / 3).
const CHILD_NEXT: u64 = 0;
/// The cart's next leg over a sheet, and the sheet's own tracks after its main one.
const CHILD_WALK: u64 = 10;
/// The other line of a level crossing.
const CHILD_CROSSING: u64 = 0x6372_6f73;
const CHILD_STRAND: u64 = 100;

impl Planner {
    pub fn new(seed: u64, params: PlanParams) -> Self {
        Self::with_model(seed, params, SpeedModel::default())
    }

    pub fn with_model(seed: u64, params: PlanParams, model: SpeedModel) -> Self {
        let pitch0 = params.pitch_base(0.0);
        let root = Leaf {
            id: hash3(seed, 0, PURPOSE_ROOT),
            cursor: TurtleState::new(DVec3::ZERO, 0.0, pitch0),
            band: Band {
                lo: params.v_start,
                hi: params.v_start,
            },
            index: 0,
            recent: VecDeque::new(),
            lineage: Arc::new(Vec::new()),
            open: 0,
            walk: None,
            turn: None,
        };
        Self {
            seed,
            params,
            model,
            leaves: vec![root],
            last_entered: None,
            stats: PlanStats::default(),
            space: crate::space::SpaceLayout::new(params.space),
        }
    }

    /// The open-span layout of this planner's track.
    pub fn space(&self) -> &crate::space::SpaceLayout {
        &self.space
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Arc length at which the next segment starts on the shortest open path.
    pub fn cursor_s(&self) -> f64 {
        self.leaves
            .iter()
            .map(|l| l.cursor.s)
            .fold(f64::INFINITY, f64::min)
    }

    /// Open ends of the plan (1 without switches ahead, up to 4 with two unresolved).
    pub fn open_leaves(&self) -> usize {
        self.leaves.len()
    }

    /// The segment-entry rule (SPEC §5.3 "When it runs"). Call every step with the cart's arc
    /// length: plants the first segment on an empty track, and whenever the cart is on a
    /// segment it has not been on before, extends every open leaf to `H` past that segment's
    /// end. Returns the ids added, in order.
    pub fn maintain(&mut self, track: &mut Track, s_cart: f64) -> Vec<SegmentId> {
        let mut added = Vec::new();
        if track.is_empty() {
            for seg in self.opening() {
                added.push(seg.id);
                track.push(seg);
            }
            self.last_entered = None;
        }
        let Some(cur) = track.segment_at(s_cart) else {
            return added;
        };
        if self.last_entered == Some(cur.id) {
            return added;
        }
        self.last_entered = Some(cur.id);
        let goal = cur.s_end() + self.params.horizon(cur.info.band_end.hi);
        self.extend_all(track, goal, &mut added);
        added
    }

    /// Extend every open leaf until it reaches `goal` (the shortest first, ties by id).
    fn extend_all(&mut self, track: &mut Track, goal: f64, added: &mut Vec<SegmentId>) {
        loop {
            let Some(idx) = self
                .leaves
                .iter()
                .enumerate()
                .filter(|(_, l)| !l.held() && l.cursor.s < goal)
                .min_by(|a, b| {
                    a.1.cursor
                        .s
                        .total_cmp(&b.1.cursor.s)
                        .then(a.1.id.cmp(&b.1.id))
                })
                .map(|(i, _)| i)
            else {
                return;
            };
            self.extend(idx, track, added);
        }
    }

    /// One extension of a leaf: the next piece of the yard's fixed lap, never rejected.
    fn extend(&mut self, idx: usize, track: &mut Track, added: &mut Vec<SegmentId>) {
        if self.leaves[idx].walk.is_some() {
            self.extend_walk(idx, track, added);
            return;
        }
        let leaf = &self.leaves[idx];
        let k = leaf.index.saturating_sub(1);
        if let Some(sheet) = crate::yard::sheet(k) {
            self.lay_sheet(idx, sheet, track, added);
            return;
        }
        if let Some(ways) = crate::yard::switch(k) {
            self.lay_yard_switch(idx, k, ways, track, added);
            return;
        }
        let piece = crate::yard::piece_on(k, leaf.turn);
        let leaf_before = leaf.clone();
        let id = child_id(leaf.id, CHILD_NEXT);
        let ctx = self.ctx(leaf);
        let ev = self.evaluate_laid(leaf, &piece, &ctx);
        let base = leaf_before;
        let mut seg = self.commit(idx, id, piece, ev, None);
        added.push(seg.id);
        let crossing = crate::yard::crossing(k);
        if let Some(c) = crossing {
            seg.crossed = Some(self.crossed(&base, c, base.cursor.s + c.at));
        }
        track.push(seg);
        if let Some(c) = crossing {
            let end = base.cursor.s + c.at + c.after;
            self.lay_other_line(&base, c, end, Vec::new(), track, added);
        }
    }

    /// Lay a sheet at the open end of a plan with a single one, whatever the yard's lap says
    /// (tests: the lap is chosen once in a process).
    pub fn lay_sheet_here(&mut self, track: &mut Track, sheet: &'static Sheet) {
        let main = self.leaves.iter().position(|l| l.walk.is_none());
        self.lay_sheet(main.expect("an open end"), sheet, track, &mut Vec::new());
    }

    /// Lay these pieces and then a switch at the open end of a plan with a single one, both ways
    /// to their ends (tests, as [`Planner::lay_sheet_here`]).
    pub fn lay_switch_here(
        &mut self,
        track: &mut Track,
        run_up: &[Piece],
        ways: &'static crate::yard::Switch,
    ) {
        self.lay_run(track, run_up);
        self.lay_yard_switch(0, 1, ways, track, &mut Vec::new());
        if ways.crossing.is_some() {
            return;
        }
        for (at, (_, pieces)) in ways.ways.iter().enumerate() {
            for piece in &pieces[1..] {
                self.lay_here(at, piece, track);
            }
        }
    }

    /// Lay these pieces at the open end of a plan with a single one (tests, as
    /// [`Planner::lay_sheet_here`]).
    pub fn lay_run(&mut self, track: &mut Track, pieces: &[Piece]) {
        assert_eq!(self.leaves.len(), 1);
        for piece in pieces {
            self.lay_here(0, piece, track);
        }
    }

    /// One piece after a leaf, never rejected.
    fn lay_here(&mut self, idx: usize, piece: &Piece, track: &mut Track) -> SegmentId {
        let ctx = self.ctx(&self.leaves[idx]);
        let ev = self.evaluate_laid(&self.leaves[idx], piece, &ctx);
        let id = child_id(self.leaves[idx].id, CHILD_NEXT);
        let seg = self.commit(idx, id, *piece, ev, None);
        track.push(seg);
        SegmentId(id)
    }

    /// Lay a sheet from leaf `idx`: all its tracks at once, drawn only. The leaf goes on from
    /// the end of the main one; a second leaf lays the cart's ways over the sheet, which all
    /// end there too.
    fn lay_sheet(
        &mut self,
        idx: usize,
        sheet: &'static Sheet,
        track: &mut Track,
        added: &mut Vec<SegmentId>,
    ) {
        let base = self.leaves[idx].clone();
        let ids: Vec<u64> = (0..sheet.strands.len() as u64)
            .map(|i| child_id(base.id, if i == 0 { CHILD_NEXT } else { CHILD_STRAND + i }))
            .collect();
        for (i, st) in sheet.strands.iter().enumerate() {
            // The main track is laid by the leaf itself, the others from a copy of it.
            let at = if i == 0 {
                idx
            } else {
                let mut leaf = base.clone();
                leaf.cursor = base.cursor.beside(st.z0, st.x0);
                self.leaves.push(leaf);
                self.leaves.len() - 1
            };
            let piece = sheet.strand_piece(i);
            let ctx = self.ctx(&self.leaves[at]);
            let mut ev = self.evaluate_unchecked(&self.leaves[at], &piece, &ctx);
            ev.hazards
                .extend(lane_stops(sheet, base.cursor.s, i, st.z0, st.z1));
            let mut seg = self.commit(at, ids[i], piece, ev, None);
            seg.show = Show::Drawn;
            if i == 0 {
                seg.sets = sheet.wide_sets(base.cursor.s);
            }
            if i > 0 {
                self.leaves.pop();
                seg.parent = sheet.before(i).map(|j| SegmentId(ids[j]));
                if (1..sheet.strands.len()).all(|j| sheet.before(j) != Some(i)) {
                    seg.end_node.kind = NodeKind::Merge;
                }
            }
            added.push(seg.id);
            track.push(seg);
        }
        self.leaves.push(Leaf {
            walk: Some(Walk {
                sheet,
                base: base.cursor,
                ways: vec![(Route::Straight, sheet.first())],
            }),
            ..base
        });
    }

    /// A switch of a yard lap: the first piece of each of its ways, in place of the leaf that
    /// came to it.
    fn lay_yard_switch(
        &mut self,
        idx: usize,
        k: u64,
        ways: &'static crate::yard::Switch,
        track: &mut Track,
        added: &mut Vec<SegmentId>,
    ) {
        let base = self.leaves.remove(idx);
        let frog_s = base.cursor.s;
        let node = NodeId(child_id(base.id, PURPOSE_NODE));
        let id_of = |route: Route| SegmentId(child_id(base.id, route.child_index()));
        let routes: Vec<Route> = ways.ways.iter().map(|(r, _)| *r).collect();
        let mut branches = [None; 3];
        for (route, pieces) in &ways.ways {
            let id = id_of(*route);
            let mut leaf = base.clone();
            let mut lineage = (*base.lineage).clone();
            lineage.push(id);
            leaf.lineage = Arc::new(lineage);
            leaf.open += 1;
            leaf.turn = Some((k, ways, *route));
            self.leaves.push(leaf);
            let at = self.leaves.len() - 1;
            let ctx = self.ctx(&self.leaves[at]);
            let ev = self.evaluate_unchecked(&self.leaves[at], &pieces[0], &ctx);
            let mut others = routes.iter().filter(|r| *r != route).map(|r| id_of(*r));
            let branch = Branch {
                switch: node,
                route: *route,
                siblings: [others.next(), others.next()],
                default: *route == ways.default,
            };
            let seg = self.commit(at, id.0, pieces[0], ev, Some(branch));
            branches[Route::ALL.iter().position(|r| r == route).unwrap()] = Some(id);
            added.push(id);
            track.push(seg);
        }
        if let Some(seg) = track.segment_by_id_mut(SegmentId(base.id)) {
            seg.end_node.kind = NodeKind::Switch;
        }
        track.add_switch(Switch {
            id: node,
            frog_s,
            trunk: SegmentId(base.id),
            branches,
            kind: switch_kind(&routes),
            default_route: ways.default,
        });
        self.stats.switches += 1;
        // A crossing is laid whole with its switch: the lines on it draw each other's rails.
        let Some(crossing) = &ways.crossing else {
            return;
        };
        let at = base.cursor.s + crossing.at;
        let end = base.cursor.s + ways.joined_at();
        let own = self.crossed(&base, crossing, end - crossing.after);
        let mut joins = Vec::new();
        for (route, pieces) in &ways.ways {
            let first = id_of(*route).0;
            let leaf = self.leaves.iter().position(|l| l.id == first);
            let leaf = leaf.expect("the way's leaf");
            for (i, piece) in pieces.iter().enumerate().skip(1) {
                let id = self.lay_here(leaf, piece, track);
                added.push(id);
                if *route == Route::Straight {
                    if let Some(seg) = track.segment_by_id_mut(id).filter(|g| g.contains(at)) {
                        seg.crossed = Some(own);
                    }
                } else if i + 1 < pieces.len() && i + 3 >= pieces.len() {
                    joins.push(id);
                }
            }
        }
        self.lay_other_line(&base, crossing, end, joins, track, added);
    }

    /// A level crossing as the cart's own line has it; `other_s` is the other line's arc length
    /// there.
    fn crossed(&self, base: &Leaf, crossing: &crate::yard::Crossing, other_s: f64) -> Crossed {
        let own = base.cursor.heading(crossing.at, 0.0, 0.0);
        let other = base.cursor.heading(crossing.at, 0.0, crossing.angle);
        let way = |t: &TurtleState| frame_at(t.pos, t.yaw, t.pitch, t.bank, 0.0, 0.0).tangent;
        Crossed {
            s: base.cursor.s + crossing.at,
            other_s,
            angle: crossing.angle,
            main: true,
            ties: Crossed::ties_run(self.seed, own.pos, way(&own), way(&other)),
        }
    }

    /// The line that crosses a piece begun at `base`: drawn only, straight, its last metre
    /// counted `end`. `joins` are the pieces of the curve that runs into it.
    fn lay_other_line(
        &mut self,
        base: &Leaf,
        crossing: &crate::yard::Crossing,
        end: f64,
        joins: Vec<SegmentId>,
        track: &mut Track,
        added: &mut Vec<SegmentId>,
    ) {
        let len = crossing.before + crossing.after;
        let mut leaf = base.clone();
        let (sin, cos) = crossing.angle.sin_cos();
        let along = crossing.at - crossing.before * cos;
        let across = -crossing.before * sin;
        leaf.cursor = base.cursor.heading(along, across, crossing.angle);
        leaf.cursor.s = end - len;
        self.leaves.push(leaf);
        let at = self.leaves.len() - 1;
        let piece = Piece::Straight { len };
        let ctx = self.ctx(&self.leaves[at]);
        let ev = self.evaluate_unchecked(&self.leaves[at], &piece, &ctx);
        let id = child_id(base.id, CHILD_CROSSING);
        let mut seg = self.commit(at, id, piece, ev, None);
        self.leaves.pop();
        seg.show = Show::Drawn;
        seg.parent = None;
        let own = self.crossed(base, crossing, end - crossing.after);
        seg.crossed = Some(Crossed {
            s: own.other_s,
            other_s: own.s,
            angle: -own.angle,
            main: !own.main,
            ties: !own.ties,
        });
        if !joins.is_empty() {
            seg.end_node.kind = NodeKind::Merge;
        }
        for id in &joins {
            if let Some(curve) = track.segment_by_id_mut(*id) {
                curve.joins.push(seg.id);
            }
        }
        seg.joins = joins;
        added.push(seg.id);
        track.push(seg);
    }

    /// The next leg of the cart's ways over a sheet: on where there is one way, a switch where
    /// there are more, and nothing once the sheet is crossed.
    fn extend_walk(&mut self, idx: usize, track: &mut Track, added: &mut Vec<SegmentId>) {
        let base = self.leaves.remove(idx);
        let Some(walk) = base.walk.clone() else {
            return;
        };
        let frog_s = base.cursor.s;
        let trunk = SegmentId(base.id);
        let routes: Vec<Route> = walk.ways.iter().map(|(r, _)| *r).collect();
        let choice = routes.len() > 1;
        let default_route = if routes.contains(&Route::Straight) {
            Route::Straight
        } else {
            routes[0]
        };
        let id_of = |route: Route| {
            SegmentId(if choice {
                child_id(base.id, route.child_index())
            } else {
                child_id(base.id, CHILD_WALK)
            })
        };
        let node = NodeId(child_id(base.id, PURPOSE_NODE));
        let mut branches = [None; 3];
        for (route, leg) in &walk.ways {
            let id = id_of(*route);
            let mut leaf = base.clone();
            leaf.cursor = walk.sheet.pose(&walk.base, leg);
            if choice {
                let mut lineage = (*base.lineage).clone();
                lineage.push(id);
                leaf.lineage = Arc::new(lineage);
                leaf.open += 1;
            }
            let ways = walk.sheet.ways(leg);
            let done = ways.is_empty();
            leaf.walk = Some(Walk {
                ways,
                ..walk.clone()
            });
            self.leaves.push(leaf);
            let at = self.leaves.len() - 1;
            let piece = walk.sheet.piece(leg);
            let ctx = self.ctx(&self.leaves[at]);
            let mut ev = self.evaluate_unchecked(&self.leaves[at], &piece, &ctx);
            ev.hazards.extend(lane_stops(
                walk.sheet,
                walk.base.s,
                leg.strand,
                leg.z0,
                leg.z1,
            ));
            // To the last digit where the sheet's tracks have it, whatever the legs add up to.
            let s_end = walk.base.s + leg.z1;
            ev.end.s = s_end;
            if let Some(last) = ev.samples.last_mut() {
                last.s = s_end;
            }
            let branch = choice.then(|| {
                let mut others = routes.iter().filter(|r| *r != route).map(|r| id_of(*r));
                Branch {
                    switch: node,
                    route: *route,
                    siblings: [others.next(), others.next()],
                    default: *route == default_route,
                }
            });
            let mut seg = self.commit(at, id.0, piece, ev, branch);
            seg.show = Show::Ridden;
            branches[Route::ALL.iter().position(|r| r == route).unwrap()] = Some(id);
            added.push(id);
            track.push(seg);
            if done {
                self.leaves.pop();
            }
        }
        if choice {
            if let Some(seg) = track.segment_by_id_mut(trunk) {
                seg.end_node.kind = NodeKind::Switch;
            }
            track.add_switch(Switch {
                id: node,
                frog_s,
                trunk,
                branches,
                kind: switch_kind(&routes),
                default_route,
            });
            self.stats.switches += 1;
        }
    }

    /// Extend every open leaf until it reaches `s_goal`, resolving nothing (R8: the terrain is
    /// meshed once at run start, so the app plans further ahead than the horizon before it
    /// builds the field; the segment-entry rule then finds its goals already met until the
    /// cart catches up). Generation is hashed by segment id, so the geometry is the same as
    /// the horizon rule would have produced later.
    pub fn extend_to(&mut self, track: &mut Track, s_goal: f64) -> Vec<SegmentId> {
        let mut added = Vec::new();
        if track.is_empty() {
            for seg in self.opening() {
                added.push(seg.id);
                track.push(seg);
            }
            self.last_entered = None;
        }
        self.extend_all(track, s_goal, &mut added);
        added
    }

    /// R9 (`plugins/terrain.rs`): keep the plan extended to `s_goal` ahead of the cart every
    /// step so the rock can be meshed that far, without changing the track: the goal is capped
    /// at what the horizon rule would have produced by the time the cart reaches the first
    /// unresolved frog (its trunk's end plus the horizon, which is what entering the trunk
    /// extends every leaf to).
    pub fn extend_ahead(&mut self, track: &mut Track, s_goal: f64) -> Vec<SegmentId> {
        let cap = track
            .next_switch()
            .and_then(|sw| track.segment_by_id(sw.trunk))
            .map(|trunk| trunk.s_end() + self.params.horizon(trunk.info.band_end.hi));
        let goal = cap.map_or(s_goal, |c| s_goal.min(c));
        self.extend_to(track, goal)
    }

    /// Walk the plan to `s_goal` as a cart that never leans would: every switch is resolved to its
    /// default route.
    pub fn plan_to(&mut self, track: &mut Track, s_goal: f64) -> Vec<SegmentId> {
        self.plan_to_with(track, s_goal, |_, _| 0.0)
    }

    /// [`Self::plan_to`] with a lean policy: `lean(switch, track)` is the lean past balance the
    /// cart arrives at the frog with.
    pub fn plan_to_with(
        &mut self,
        track: &mut Track,
        s_goal: f64,
        mut lean: impl FnMut(&Switch, &Track) -> f64,
    ) -> Vec<SegmentId> {
        let mut added = Vec::new();
        // Continue a walk that already started from the segment last entered.
        let mut s = self
            .last_entered
            .and_then(|id| track.segment_by_id(id))
            .map_or(self.params.start_s, |e| e.s_start() + 1e-6);
        loop {
            added.extend(self.maintain(track, s));
            let Some(cur) = track.segment_at(s) else {
                break;
            };
            let (cur_id, cur_end) = (cur.id, cur.s_end());
            if cur_end >= s_goal {
                break;
            }
            if let Some(sw) = track.next_switch().filter(|sw| sw.trunk == cur_id).copied() {
                let l = lean(&sw, track);
                let res = self.resolve(track, sw.id, l);
                added.extend(res.added);
            }
            s = cur_end + 1e-6;
        }
        added
    }

    /// The choice rule of SPEC §5.4 for the switch `switch`: `lean` is the lean past balance
    /// (`minecart_sim::choice_signal`). Returns the side and whether the lean decided it (else
    /// the switch's default route).
    pub fn choose(&self, track: &Track, switch: NodeId, lean: f64) -> Option<(Route, bool)> {
        track
            .switch(switch)
            .map(|sw| sw.choose(lean, self.params.switch_deadzone))
    }

    /// Resolve a switch at its frog (SPEC §5.3 "Determinism", §5.4): record the choice, cut the
    /// unchosen branch to its stub and drop the rest from the graph and the leaves,
    /// then run the planner for the newly entered branch.
    pub fn resolve(&mut self, track: &mut Track, switch: NodeId, lean: f64) -> Resolution {
        let Some((route, by_lean)) = self.choose(track, switch, lean) else {
            return Resolution {
                switch,
                route: Route::Straight,
                by_default: true,
                cut: Cut::default(),
                added: Vec::new(),
            };
        };
        self.resolve_route(track, switch, route, !by_lean)
    }

    /// [`Self::resolve`] with the route already decided (replaying a recorded choice sequence).
    pub fn resolve_route(
        &mut self,
        track: &mut Track,
        switch: NodeId,
        route: Route,
        by_default: bool,
    ) -> Resolution {
        let cut = track.resolve(switch, route, self.params.stub_len);
        let mut res = Resolution {
            switch,
            route,
            by_default,
            cut: cut.clone(),
            added: Vec::new(),
        };
        let Some(chosen) = cut.chosen else {
            return res;
        };
        let unchosen = cut.unchosen.clone();
        self.stats.choices += 1;
        if by_default {
            self.stats.defaults += 1;
        }
        self.leaves
            .retain(|l| !l.lineage.iter().any(|id| unchosen.contains(id)));
        for leaf in &mut self.leaves {
            if leaf.lineage.contains(&chosen) {
                leaf.open = leaf.open.saturating_sub(1);
            }
        }
        let Some(entered) = track.segment_by_id(chosen) else {
            return res;
        };
        self.last_entered = Some(chosen);
        let goal = entered.s_end() + self.params.horizon(entered.info.band_end.hi);
        self.extend_all(track, goal, &mut res.added);
        res
    }

    /// The fixed opening every seed shares: a short lead-in straight (the cart starts
    /// `start_s` into it) and, when `opening_drop_angle > 0`, a drop that brings a standing start
    /// up to speed. Fixed pieces are evaluated for their bands but never rejected.
    fn opening(&mut self) -> Vec<Segment> {
        let mut pieces = vec![Piece::Straight {
            len: self.params.first_straight,
        }];
        if self.params.opening_drop_angle > 0.0 {
            pieces.push(Piece::Drop {
                drop_angle: self.params.opening_drop_angle,
                ramp_len: self.params.opening_drop_ramp,
                hold_len: self.params.opening_drop_hold,
            });
        }
        pieces
            .into_iter()
            .map(|piece| {
                let ctx = self.ctx(&self.leaves[0]);
                let ev = self.evaluate_laid(&self.leaves[0], &piece, &ctx);
                let id = child_id(self.leaves[0].id, CHILD_NEXT);
                self.commit(0, id, piece, ev, None)
            })
            .collect()
    }

    fn ctx(&self, leaf: &Leaf) -> Ctx {
        let dist = (leaf.cursor.s - self.params.start_s).max(0.0);
        let d = self.params.difficulty(dist);
        Ctx {
            d,
            friction_scale: self.params.friction_scale(d),
            band: leaf.band,
        }
    }

    /// Commit an evaluated piece as the next segment of leaf `idx` with the given id.
    fn commit(
        &mut self,
        idx: usize,
        id: u64,
        piece: Piece,
        ev: Eval,
        branch: Option<Branch>,
    ) -> Segment {
        let ctx = self.ctx(&self.leaves[idx]);
        let leaf = &mut self.leaves[idx];
        let id = SegmentId(id);
        let start_node = Node {
            id: NodeId(child_id(leaf.id, PURPOSE_NODE)),
            kind: if branch.is_some() {
                NodeKind::Switch
            } else {
                NodeKind::Continue
            },
        };
        let end_node = Node {
            id: NodeId(child_id(id.0, PURPOSE_NODE)),
            kind: NodeKind::Continue,
        };
        let info = SegmentInfo {
            index: leaf.index,
            d: ctx.d,
            friction_scale: ctx.friction_scale,
            band_start: ev.bands[0],
            band_end: *ev.bands.last().unwrap(),
            flight: ev.flight,
            flight_top: ev.flight_top,
        };
        let parent = (leaf.index > 0 || !leaf.recent.is_empty()).then_some(SegmentId(leaf.id));
        let mut seg = Segment {
            id,
            piece,
            samples: ev.samples,
            start_node,
            end_node,
            info,
            parent,
            branch,
            stub: false,
            show: Show::Both,
            sets: None,
            crossed: None,
            joins: Vec::new(),
            timbered_before_cut: None,
            near_hall: false,
            hazards: ev.hazards,
        };
        seg.near_hall = crate::density::near_hall(&self.space, seg.s_start(), seg.s_end());
        for smp in &seg.samples {
            leaf.recent.push_back(*smp);
        }
        while leaf
            .recent
            .front()
            .is_some_and(|f| f.s < ev.end.s - RECENT_LEN)
        {
            leaf.recent.pop_front();
        }
        leaf.cursor = ev.end;
        leaf.band = info.band_end;
        leaf.id = id.0;
        leaf.index += 1;
        self.stats.segments += 1;
        seg
    }

    /// A piece integrated from a leaf. Where the cart flies, the rails left out and the room over
    /// it come from the flight; a piece it cannot fly over has neither.
    fn evaluate_laid(&self, leaf: &Leaf, piece: &Piece, ctx: &Ctx) -> Eval {
        let mut ev = self.evaluate_unchecked(leaf, piece, ctx);
        if piece.is_airtime() {
            if let Some((flight, top, gap)) = self.flown(leaf, piece, ctx, &ev) {
                (ev.flight, ev.flight_top) = (flight, top);
                ev.hazards.extend(gap);
            }
        }
        ev
    }

    /// A piece without what a flight over it brings.
    fn evaluate_unchecked(&self, leaf: &Leaf, piece: &Piece, ctx: &Ctx) -> Eval {
        let (samples, end) = Turtle::integrate(leaf.cursor, piece);
        let bands = self.model.integrate(&samples, ctx.band, ctx.friction_scale);
        Eval {
            samples,
            end,
            bands,
            flight: None,
            flight_top: None,
            hazards: Vec::new(),
        }
    }

    /// The flight over an airtime piece (R6): where the fastest cart leaves the rails and lands,
    /// the highest it may go, and the gap of a `Jump`, which launches the cart at its lip
    /// whatever its speed. None where some cart would land past the piece's end or in the gap,
    /// or would not see the lip in time.
    fn flown(&self, leaf: &Leaf, piece: &Piece, ctx: &Ctx, ev: &Eval) -> Option<Flown> {
        let p = &self.params;
        let g = self.model.gravity;
        let (samples, bands) = (&ev.samples, &ev.bands);
        let s_end = samples.last()?.s;
        let s_piece = samples[0].s;
        let (mut flight, mut flight_top) = (None, None);
        let gap = piece.gap_span().map(|(a, b)| (s_piece + a, s_piece + b));
        let gap_idx = gap.map(|(a, _)| samples.partition_point(|smp| smp.s < a - 1e-9));
        for (t, scale) in [(0.0, 1.0), (0.5, 1.0), (1.0, 1.0), (1.0, 1.1)] {
            let v_at = |i: usize| (bands[i].lo + (bands[i].hi - bands[i].lo) * t) * scale;
            let lift = first_lift_off(&self.model, samples, v_at);
            let lift = match (lift, gap_idx) {
                (Some(i), Some(j)) => Some(i.min(j)),
                (None, Some(j)) => Some(j),
                (i, None) => i,
            };
            let Some(i) = lift else {
                continue;
            };
            let out = simulate_flight(g, samples, i, v_at(i))?;
            if out.s_land > s_end - p.landing_margin {
                return None;
            }
            if let Some((s0, s1)) = gap {
                let slowest = t == 0.0 && scale == 1.0;
                if out.s_land < s1 + 0.5 || slowest && out.s_land - s0 < p.jump_margin * (s1 - s0) {
                    return None;
                }
            }
            if t == 1.0 && scale == 1.0 {
                flight = Some((out.s_lift, out.s_land));
            }
            if t == 1.0 && scale > 1.0 {
                flight_top = Some(FlightTop {
                    s_lift: out.s_lift,
                    v: v_at(i),
                    gravity: g,
                });
            }
        }
        let mut hazard = None;
        if let (Some((s0, s1)), Some(j)) = (gap, gap_idx) {
            // The tell (the lip where the rails end) must be in sight T_react before it.
            let t_react = p.t_react(ctx.d);
            let v_hi = bands[j.min(bands.len() - 1)].hi;
            let see_from = s0 - t_react * v_hi;
            if t_react * v_hi > p.tell_max_dist || !self.visible_from(leaf, samples, j, see_from) {
                return None;
            }
            hazard = Some(Hazard {
                kind: HazardKind::FullGap,
                s0,
                s1,
                tell_s: s_piece,
                see_from_s: see_from,
                t_react,
                v_hi,
                look: 0,
            });
        }
        Some((flight, flight_top, hazard))
    }

    /// Is `samples[target]` (a point on a candidate) visible from the chase camera's eye at arc
    /// length `eye_s` (less the camera's arm) on the leaf's path? The tube between the two is
    /// the leaf's recent samples plus the candidate's own up to the target. Early in a run the
    /// look-back is clipped to the planned track.
    fn visible_from(&self, leaf: &Leaf, samples: &[Sample], target: usize, eye_s: f64) -> bool {
        let p = &self.params;
        let s_eye = eye_s - p.eye_back;
        let Some(first) = leaf.recent.front() else {
            return true;
        };
        let s_eye = s_eye.max(first.s);
        let i0 = leaf.recent.partition_point(|smp| smp.s < s_eye);
        let mut path: Vec<Sample> = leaf.recent.range(i0..).copied().collect();
        let last_s = path.last().map_or(f64::NEG_INFINITY, |l| l.s);
        path.extend(samples[..=target].iter().filter(|smp| smp.s > last_s));
        if path.len() < 2 {
            return true;
        }
        let eye_frame = path[0].frame;
        let eye = eye_frame.pos + level_up(eye_frame.tangent) * p.eye_up;
        let t = &samples[target];
        let target_pos = t.frame.pos + level_up(t.frame.tangent) * 1.0;
        visible_through_tube(
            &path,
            eye,
            target_pos,
            p.tube_radius,
            p.tube_axis_height,
            0.3,
        )
    }
}
