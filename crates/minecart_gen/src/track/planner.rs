//! The seeded planner (SPEC §5.3, §5.4): a tree of live **leaves** (one per open branch, four
//! at most) extended only at **segment-entry events** to a horizon `H = max(horizon_min,
//! horizon_time · v_hi)` past the end of the segment just entered. Every random draw is
//! `hash(seed, segment_id, purpose)` and the only live inputs are the entry events and the
//! branch choices, so the plan is a pure function of `(seed, choice sequence)`: the same seed
//! and the same choices give the same mine regardless of frame timing.
//!
//! Each candidate piece is integrated with the turtle, given a predicted speed band, and then
//! has to pass every rejection rule of §5.3: the speed floor and ceiling, "airborne only on
//! straights" (airtime pieces land inside themselves, everything else stays pressed on at
//! `v_hi`), curve survivability with braking and line of sight, the helix rule and the clearance
//! hash. The first candidate that passes is committed.
//!
//! **Switches (R5):** when a leaf may fork (branch cap, spacing, a seeded chance) the planner
//! commits two [`Piece::Fork`] segments from the same cursor, one yawing left and one right, each
//! with a branch kind (Safe / Rich / Fast / Trap, at most one Trap) that colours the parameter
//! ranges of the pieces that follow it. The clearance hash exempts the two branches from each
//! other while both are within `clearance_path_skip` of the frog (§5.3 exemption ii); the fork
//! radius is chosen so they are already ≥ `clearance` apart when the check resumes. At the frog
//! [`Planner::resolve`] records the choice (lean past the deadzone, else a seeded coin flip), cuts
//! the unchosen branch to its `stub_len` stub, drops the discarded samples from the hash and the
//! discarded leaves from the tree, and then plans for the newly entered branch.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use glam::DVec3;

use super::clearance::ClearanceHash;
use super::flight::{first_lift_off, simulate_flight};
use super::graph::{
    Band, Branch, BranchKind, Cut, Node, NodeId, NodeKind, Route, Segment, SegmentId,
    SegmentInfo, Side, Switch, SwitchKind, Track,
};
use super::los::{level_up, visible_through_tube};
use super::piece::{Piece, CREST_APEX_EASE};
use super::speed::SpeedModel;
use super::turtle::{Sample, Turtle, TurtleState};
use crate::rng::{child_id, fnv1a, hash3, Rng};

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
    /// Minimum distance between any two track samples more than `clearance_path_skip` apart
    /// along the path. SPEC §16 says 6 m; the greybox tube is 3.5 m in radius, so R3 uses 8 m
    /// (two tubes 6 m apart would interpenetrate). Lower it when the voxel tunnels arrive.
    pub clearance: f64,
    pub clearance_path_skip: f64,
    pub r_min: f64,
    pub horizon_min: f64,
    pub horizon_time: f64,
    pub v_min_plan: f64,
    /// No climbs are drawn while `v_lo` is below this (L1 pace tuning, user: dips to ≈ 10 m/s
    /// felt slow; climbs were the main cause after the opening).
    pub v_climb_min: f64,
    /// Ceiling on `v_hi` (the spec expects 5–30 m/s; the planner inserts climbs above this).
    pub v_max_plan: f64,
    pub theta_curve_max: f64,
    pub lift_margin: f64,
    pub t_react_start: f64,
    pub t_react_end: f64,
    pub difficulty_scale: f64,
    pub friction_slope: f64,
    /// Base descent at `d = 0` and `d = 1` (the global descent bias).
    pub pitch_base_start: f64,
    pub pitch_base_end: f64,
    /// Largest bank the planner builds (a braked cart on a steeper bank falls inward).
    pub bank_max: f64,
    /// Greybox tube for the line-of-sight test.
    pub tube_radius: f64,
    pub tube_axis_height: f64,
    /// The chase camera's eye, relative to the cart: behind along the track and above the rails.
    pub eye_back: f64,
    pub eye_up: f64,
    pub max_candidates: usize,
    /// An airtime piece must land at least this far before its end.
    pub landing_margin: f64,
    // ---- Switches (SPEC §5.4, R5) ----
    /// Chance that a segment allowed to fork does so (per leaf extension).
    pub switch_chance: f64,
    /// No switch before this arc length (the opening stays calm).
    pub first_switch_s: f64,
    /// `switch_spacing_min`: consecutive frogs on one path are at least this far apart.
    pub switch_spacing_min: f64,
    /// `max_open_switches`: unresolved switches ahead of the cart on any path.
    pub max_open_switches: u32,
    /// `stub_len`: how much of the unchosen branch stays, ending in a closed wall. SPEC §16
    /// says ≈ 60 m; 120 m since the R5 play-test, because the sight line down the fork's 120 m
    /// curve is ≈ 80 m and a wall inside it read as the world being cut off (user: "an
    /// overoptimization"). Beyond the bend and in the fog the end is out of sight.
    pub stub_len: f64,
    /// The diverging fork piece: arc radius and length. With 120 m and 60 m a diverging branch
    /// is 13.5 m off the trunk line at its end (a wye's two branches 27 m apart); the tilt at
    /// `v_max_plan` is 41°. The straight branch of a turnout is a straight of the same length.
    pub fork_radius: f64,
    pub fork_len: f64,
    /// `switch_sep_len`: the two branches of a switch are exempt from the clearance check
    /// against each other while both are within this of the frog (= `fork_len`: the fork
    /// pieces end ≥ `clearance` apart).
    pub switch_sep_len: f64,
    /// Lean past balance (`minecart_sim::choice_signal`, ± of `y_max`) beyond this takes a
    /// branch at the frog; inside it the switch's default route is taken.
    pub switch_deadzone: f64,
    /// How long a branch keeps its kind's parameter ranges before it becomes trunk again.
    pub branch_len_min: f64,
    pub branch_len_max: f64,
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
            clearance: 8.0,
            clearance_path_skip: 40.0,
            r_min: 8.0,
            horizon_min: 250.0,
            horizon_time: 8.0,
            v_min_plan: 4.0,
            v_climb_min: 14.0,
            v_max_plan: 32.0,
            theta_curve_max: deg(50.0),
            lift_margin: 0.2,
            t_react_start: 3.0,
            t_react_end: 1.2,
            difficulty_scale: 3000.0,
            friction_slope: 0.3,
            pitch_base_start: deg(-4.0),
            pitch_base_end: deg(-7.0),
            bank_max: deg(40.0),
            tube_radius: 3.5,
            tube_axis_height: 0.8,
            eye_back: 6.5,
            eye_up: 2.4,
            max_candidates: 16,
            landing_margin: 4.0,
            switch_chance: 0.3,
            first_switch_s: 220.0,
            switch_spacing_min: 80.0,
            max_open_switches: 2,
            stub_len: 120.0,
            fork_radius: 120.0,
            fork_len: 60.0,
            switch_sep_len: 60.0,
            switch_deadzone: 0.25,
            branch_len_min: 200.0,
            branch_len_max: 350.0,
        }
    }
}

impl PlanParams {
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

    pub fn pitch_base(&self, d: f64) -> f64 {
        self.pitch_base_start + (self.pitch_base_end - self.pitch_base_start) * d
    }

    /// `H = max(horizon_min, horizon_time · v_hi)`.
    pub fn horizon(&self, v_hi: f64) -> f64 {
        self.horizon_min.max(self.horizon_time * v_hi)
    }

    /// The fork piece for one side of a switch.
    pub fn fork_piece(&self, side: Side) -> Piece {
        let ease = super::piece::EASE_LEN;
        Piece::Fork {
            side: side.sign(),
            radius: self.fork_radius,
            angle: ((self.fork_len - ease) / self.fork_radius).max(0.05),
        }
    }
}

/// Why a candidate piece was rejected (SPEC §5.3 rules; the stats count them).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reject {
    /// Radius below `R_min`, or a helix that descends less than `clearance` per turn.
    Geometry,
    /// `v_lo` would drop below `v_min_plan`.
    SpeedFloor,
    /// `v_hi` would exceed `v_max_plan`.
    TooFast,
    /// A non-airtime piece reaches `f_u > −lift_margin·g` at `v_hi`.
    LiftInTurn,
    /// An airtime piece's flight would land beyond the piece.
    FlightExits,
    /// The survivable speed window misses `v_lo` or `[v_brk, v_hi]`.
    Survivability,
    /// The bend needs braking but is not visible `T_react` ahead.
    LineOfSight,
    /// Within `clearance` of existing track.
    Clearance,
    /// The piece itself is clear, but no probe from its end (a straight or a gentle arc either
    /// way) is: committing it would box the leaf in (R5: two live branches converging).
    DeadEnd,
}

impl Reject {
    pub const ALL: [Reject; 9] = [
        Reject::Geometry,
        Reject::SpeedFloor,
        Reject::TooFast,
        Reject::LiftInTurn,
        Reject::FlightExits,
        Reject::Survivability,
        Reject::LineOfSight,
        Reject::Clearance,
        Reject::DeadEnd,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Reject::Geometry => "geometry",
            Reject::SpeedFloor => "speed floor",
            Reject::TooFast => "too fast",
            Reject::LiftInTurn => "lift-off outside an airtime piece",
            Reject::Survivability => "curve survivability",
            Reject::LineOfSight => "line of sight",
            Reject::FlightExits => "flight exits the piece",
            Reject::Clearance => "clearance",
            Reject::DeadEnd => "no escape past the piece",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanStats {
    pub segments: u64,
    pub candidates: u64,
    /// Indexed like [`Reject::ALL`].
    pub rejections: [u64; 9],
    /// Pieces committed from the fallback list (all checks passed, but not a drawn candidate).
    pub fallbacks: u64,
    /// Pieces committed without passing the checks. Must stay zero; the tests assert it.
    pub forced: u64,
    /// Switches planned, and switch attempts that failed a check (no fork there).
    pub switches: u64,
    pub switch_rejects: u64,
    /// Switches resolved, and how many of those took the default (no lean past the deadzone).
    pub choices: u64,
    pub defaults: u64,
}

/// The result of checking a candidate.
struct Eval {
    samples: Vec<Sample>,
    end: TurtleState,
    bands: Vec<Band>,
    floor_armed: bool,
    window: Option<(f64, f64)>,
    /// Sample index of the tightest point (where `window` is measured).
    window_at: usize,
    flight: Option<(f64, f64)>,
    /// The escape probe from the end that was found clear (reserved after the commit).
    escape: Piece,
}

/// What a candidate is drawn against.
#[derive(Clone, Copy, Debug)]
struct Ctx {
    d: f64,
    friction_scale: f64,
    pitch: f64,
    band: Band,
    prev: Option<Piece>,
    kind: BranchKind,
    rho: f64,
    /// Just past a frog the first turns bend away from the sibling branch (its yaw sign), so a
    /// branch never curls back into the other branch's stub. 0 = free.
    away: f64,
}

/// The branch roots (first segment of a switch branch, and the frog's arc length) a path has
/// taken from the run start. Two samples are on the same path when one lineage is a prefix of
/// the other; otherwise they diverged at the first differing entry's frog.
type Lineage = Arc<Vec<(SegmentId, f64)>>;

/// How two paths relate (for the clearance exemptions of SPEC §5.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathRelation {
    SamePath,
    /// Different branches of the switch whose frog is at this arc length.
    Diverged { frog_s: f64 },
}

fn relation(a: &[(SegmentId, f64)], b: &[(SegmentId, f64)]) -> PathRelation {
    for (x, y) in a.iter().zip(b.iter()) {
        if x.0 != y.0 {
            return PathRelation::Diverged { frog_s: x.1 };
        }
    }
    PathRelation::SamePath
}

/// One open end of the plan: the state the next piece on that path continues from.
#[derive(Clone, Debug)]
struct Leaf {
    /// Id of the last committed segment on this path; the next id is `child_id(id, 0)`.
    id: u64,
    cursor: TurtleState,
    band: Band,
    /// The speed floor applies once `v_lo` has first exceeded `v_min_plan` (the run starts at
    /// rest).
    floor_armed: bool,
    index: u64,
    prev_piece: Option<Piece>,
    /// Recently planned samples (a few hundred metres), for the line-of-sight test.
    recent: VecDeque<Sample>,
    lineage: Lineage,
    /// Unresolved switches between the cart and this leaf.
    open: u32,
    last_frog_s: f64,
    /// Yaw sign of the branch this leaf is on (+1 left, −1 right, 0 before any switch).
    side_sign: f64,
    kind: BranchKind,
    rho: f64,
    /// The branch kind lasts until this arc length, then the leaf is trunk again.
    kind_until: f64,
    /// `DeadEnd` leaves (Trap branches, R6) are never extended.
    dead: bool,
    /// The clear escape probe from the cursor, reserved in the hash until the leaf extends.
    escape: Piece,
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
    hash: ClearanceHash,
    leaves: Vec<Leaf>,
    /// Lineage of every segment whose samples are in the clearance hash.
    paths: HashMap<SegmentId, Lineage>,
    last_entered: Option<SegmentId>,
    pub stats: PlanStats,
}

/// How much planned track the line-of-sight test can look back over, metres.
const RECENT_LEN: f64 = 400.0;
/// Past a frog, turns keep bending away from the sibling branch for this long (metres of
/// path), so a tight branch never curls back into the sibling's stub.
const AWAY_LEN: f64 = 180.0;
/// Escape probes from a candidate's end: a straight of this length and arcs of this radius.
const PROBE_LEN: f64 = 45.0;
const PROBE_RADIUS: f64 = 60.0;
/// Samples kept in the clearance hash: every n-th (0.5 m).
const HASH_STRIDE: usize = 2;
/// Candidate purposes.
const PURPOSE_ROOT: u64 = fnv1a("root");
const PURPOSE_CANDIDATE: u64 = fnv1a("candidate");
const PURPOSE_NODE: u64 = fnv1a("node");
const PURPOSE_SWITCH: u64 = fnv1a("switch");
const PURPOSE_KIND: u64 = fnv1a("branch kind");
const PURPOSE_SHAPE: u64 = fnv1a("switch shape");
const PURPOSE_RESERVE: u64 = fnv1a("reserve");
/// Child index of the next piece on a chain; a fork's is `Route::child_index` (1 / 2 / 3).
const CHILD_NEXT: u64 = 0;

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
            floor_armed: false,
            index: 0,
            prev_piece: None,
            recent: VecDeque::new(),
            lineage: Arc::new(Vec::new()),
            open: 0,
            last_frog_s: f64::NEG_INFINITY,
            side_sign: 0.0,
            kind: BranchKind::Trunk,
            rho: 0.25,
            kind_until: f64::INFINITY,
            dead: false,
            escape: Piece::Straight { len: PROBE_LEN },
        };
        Self {
            seed,
            params,
            model,
            hash: ClearanceHash::new(params.clearance),
            leaves: vec![root],
            paths: HashMap::new(),
            last_entered: None,
            stats: PlanStats::default(),
        }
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

    /// Predicted band at the end of the shortest open path.
    pub fn leaf_band(&self) -> Band {
        self.leaves
            .iter()
            .min_by(|a, b| a.cursor.s.total_cmp(&b.cursor.s))
            .map_or(Band::default(), |l| l.band)
    }

    /// Open ends of the plan (1 without switches ahead, up to 4 with two unresolved).
    pub fn open_leaves(&self) -> usize {
        self.leaves.len()
    }

    pub fn clearance_samples(&self) -> usize {
        self.hash.len()
    }

    /// Path relation between two planned segments (tests and tools).
    pub fn path_relation(&self, a: SegmentId, b: SegmentId) -> Option<PathRelation> {
        Some(relation(self.paths.get(&a)?, self.paths.get(&b)?))
    }

    /// Is a pair of samples exempt from the clearance check (SPEC §5.3 exemptions i and ii)?
    pub fn clearance_exempt(&self, a: SegmentId, s_a: f64, b: SegmentId, s_b: f64) -> bool {
        let skip = self.params.clearance_path_skip;
        let sep = self.params.switch_sep_len;
        match self.path_relation(a, b) {
            None => false,
            Some(PathRelation::SamePath) => (s_a - s_b).abs() < skip,
            Some(PathRelation::Diverged { frog_s }) => s_a < frog_s + sep && s_b < frog_s + sep,
        }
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
                .filter(|(_, l)| !l.dead && l.cursor.s < goal)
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

    /// One extension of a leaf: a switch when allowed and drawn, otherwise the next piece. The
    /// leaf's escape reservation is lifted while its own candidates are checked and renewed
    /// from the new end.
    fn extend(&mut self, idx: usize, track: &mut Track, added: &mut Vec<SegmentId>) {
        self.unreserve(idx);
        if self.switch_allowed(&self.leaves[idx]) {
            let next_id = child_id(self.leaves[idx].id, CHILD_NEXT);
            let mut rng = Rng::new(self.seed, next_id, PURPOSE_SWITCH);
            if rng.chance(self.params.switch_chance) {
                if let Some(ids) = self.try_switch(idx, track) {
                    added.extend(ids);
                    return;
                }
                self.stats.switch_rejects += 1;
            }
        }
        let seg = self.next_segment(idx);
        added.push(seg.id);
        track.push(seg);
        self.reserve(idx);
    }

    fn reserve_id(leaf: &Leaf) -> SegmentId {
        SegmentId(child_id(leaf.id, PURPOSE_RESERVE))
    }

    /// Reserve the leaf's clear escape probe (found by [`Self::escape_from`] when its last piece
    /// was accepted) in the clearance hash, so no other live branch can plan into it and box
    /// this leaf in (R5: two branches of nested switches converging). Lifted again by
    /// [`Self::unreserve`] when the leaf extends.
    fn reserve(&mut self, idx: usize) {
        let leaf = &self.leaves[idx];
        if leaf.dead {
            return;
        }
        let id = Self::reserve_id(leaf);
        let start = TurtleState {
            bank: 0.0,
            ..leaf.cursor
        };
        let (samples, _) = Turtle::integrate(start, &leaf.escape);
        for smp in samples.iter().step_by(4) {
            self.hash.insert(id, smp.s, smp.frame.pos);
        }
        let lineage = leaf.lineage.clone();
        self.paths.insert(id, lineage);
    }

    fn unreserve(&mut self, idx: usize) {
        let id = Self::reserve_id(&self.leaves[idx]);
        if self.paths.remove(&id).is_some() {
            self.hash.remove_segment(id);
        }
    }

    fn switch_allowed(&self, leaf: &Leaf) -> bool {
        let p = &self.params;
        !leaf.dead
            && leaf.open < p.max_open_switches
            && leaf.cursor.s >= p.first_switch_s
            && leaf.cursor.s - leaf.last_frog_s >= p.switch_spacing_min
            && leaf.cursor.bank.abs() < 1e-9
    }

    /// Plan straight to `s_goal` regardless of entry events, walking the path like a cart would:
    /// every segment entry plans to the horizon and every frog is resolved by a neutral lean
    /// (the switch's default route). Tests and the `plan` example.
    pub fn plan_to(&mut self, track: &mut Track, s_goal: f64) -> Vec<SegmentId> {
        self.plan_to_with(track, s_goal, |_| 0.0)
    }

    /// [`Self::plan_to`] with a lean policy: `lean(switch)` is the `L = y / y_max` the cart
    /// arrives at the frog with.
    pub fn plan_to_with(
        &mut self,
        track: &mut Track,
        s_goal: f64,
        mut lean: impl FnMut(&Switch) -> f64,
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
            if let Some(sw) = track
                .next_switch()
                .filter(|sw| sw.trunk == cur_id)
                .copied()
            {
                let l = lean(&sw);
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
    /// unchosen branch to its stub and drop the rest from the graph, the hash and the leaves,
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
        for id in &cut.removed {
            self.hash.remove_segment(*id);
            self.paths.remove(id);
        }
        for id in &cut.truncated {
            self.hash.remove_segment(*id);
            if let Some(seg) = track.segment_by_id(*id) {
                self.hash.insert_segment(seg, HASH_STRIDE);
            }
        }
        for idx in 0..self.leaves.len() {
            if self.leaves[idx]
                .lineage
                .iter()
                .any(|(id, _)| unchosen.contains(id))
            {
                self.unreserve(idx);
            }
        }
        self.leaves
            .retain(|l| !l.lineage.iter().any(|(id, _)| unchosen.contains(id)));
        for leaf in &mut self.leaves {
            if leaf.lineage.iter().any(|(id, _)| *id == chosen) {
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
                let ev = self
                    .evaluate(&self.leaves[0], &piece, &ctx)
                    .unwrap_or_else(|_| self.evaluate_unchecked(&self.leaves[0], &piece, &ctx));
                let id = child_id(self.leaves[0].id, CHILD_NEXT);
                self.commit(0, id, piece, ev, false, None)
            })
            .collect()
    }

    fn ctx(&self, leaf: &Leaf) -> Ctx {
        let dist = (leaf.cursor.s - self.params.start_s).max(0.0);
        let d = self.params.difficulty(dist);
        let kind = if leaf.cursor.s >= leaf.kind_until {
            BranchKind::Trunk
        } else {
            leaf.kind
        };
        Ctx {
            d,
            friction_scale: self.params.friction_scale(d),
            pitch: leaf.cursor.pitch,
            band: leaf.band,
            prev: leaf.prev_piece,
            kind,
            rho: if kind == BranchKind::Trunk {
                0.25 + 0.25 * d
            } else {
                leaf.rho
            },
            away: if leaf.cursor.s < leaf.last_frog_s + AWAY_LEN {
                leaf.side_sign
            } else {
                0.0
            },
        }
    }

    /// Draw candidates until one passes; fall back to a fixed list, and as a last resort force
    /// a short straight (counted, never expected).
    fn next_segment(&mut self, idx: usize) -> Segment {
        let id = child_id(self.leaves[idx].id, CHILD_NEXT);
        let ctx = self.ctx(&self.leaves[idx]);
        let debug = std::env::var("MINECART_DEBUG_FORCED").is_ok();
        let mut why: Vec<String> = Vec::new();
        for k in 0..self.params.max_candidates {
            let mut rng = Rng::new(self.seed, id, child_id(PURPOSE_CANDIDATE, k as u64));
            let piece = self.draw_candidate(&mut rng, &ctx, k);
            self.stats.candidates += 1;
            match self.evaluate(&self.leaves[idx], &piece, &ctx) {
                Ok(ev) => return self.commit(idx, id, piece, ev, false, None),
                Err(r) => {
                    self.stats.rejections[r as usize] += 1;
                    if debug {
                        why.push(format!("{:?}: {}", piece, r.name()));
                    }
                }
            }
        }
        let deg = f64::to_radians;
        let fallbacks = [
            Piece::Straight { len: 40.0 },
            Piece::Drop {
                drop_angle: deg(-4.0),
                ramp_len: 15.0,
                hold_len: 20.0,
            },
            Piece::Arc {
                radius: 60.0,
                angle: deg(60.0),
                bank_in: 0.0,
            },
            Piece::Arc {
                radius: 60.0,
                angle: deg(-60.0),
                bank_in: 0.0,
            },
            Piece::Arc {
                radius: 30.0,
                angle: deg(90.0),
                bank_in: deg(20.0),
            },
            Piece::Arc {
                radius: 30.0,
                angle: deg(-90.0),
                bank_in: deg(20.0),
            },
            Piece::Straight { len: 15.0 },
        ];
        for piece in fallbacks {
            match self.evaluate(&self.leaves[idx], &piece, &ctx) {
                Ok(ev) => {
                    self.stats.fallbacks += 1;
                    return self.commit(idx, id, piece, ev, false, None);
                }
                Err(r) => {
                    if debug {
                        why.push(format!("fallback {:?}: {}", piece, r.name()));
                    }
                }
            }
        }
        let piece = Piece::Straight { len: 30.0 };
        let ev = self.evaluate_unchecked(&self.leaves[idx], &piece, &ctx);
        if std::env::var("MINECART_DEBUG_FORCED").is_ok() {
            let leaf = &self.leaves[idx];
            eprintln!(
                "forced at s = {:.0} (kind {:?}, open {}, lineage depth {}): every candidate failed",
                leaf.cursor.s,
                ctx.kind,
                leaf.open,
                leaf.lineage.len()
            );
            for w in &why {
                eprintln!("  {w}");
            }
            // What the shortest fallback collides with.
            let (probe, _) = Turtle::integrate(leaf.cursor, &Piece::Straight { len: 15.0 });
            let skip = self.params.clearance_path_skip;
            for smp in probe.iter().step_by(8) {
                let s_c = smp.s;
                let exempt = |seg: SegmentId, s_e: f64| -> bool {
                    match self.paths.get(&seg) {
                        None => false,
                        Some(le) => match relation(&leaf.lineage, le) {
                            PathRelation::SamePath => (s_e - s_c).abs() < skip,
                            PathRelation::Diverged { frog_s } => {
                                s_e < frog_s + skip && s_c < frog_s + skip
                            }
                        },
                    }
                };
                if let Some(c) = self.hash.conflict_with(smp.frame.pos, self.params.clearance, exempt) {
                    let reserved = self.leaves.iter().position(|l| Self::reserve_id(l) == c.seg);
                    eprintln!(
                        "  probe s = {:.1}: {:.1} m from {:?} at s = {:.1}; relation {:?}; reservation of leaf {:?}",
                        s_c,
                        c.dist,
                        c.seg,
                        c.s,
                        self.paths.get(&c.seg).map(|l| relation(&leaf.lineage, l)),
                        reserved
                    );
                }
            }
        }
        self.stats.forced += 1;
        self.commit(idx, id, piece, ev, true, None)
    }

    /// Try to fork leaf `idx` (SPEC §5.4): a wye, a turnout or (when no other switch is open on
    /// this path) a three-way. Every fork piece must pass every check against the existing
    /// track and against its siblings beyond the sibling exemption. On success the leaf is
    /// replaced by one per route and the segments are pushed to the track.
    fn try_switch(&mut self, idx: usize, track: &mut Track) -> Option<Vec<SegmentId>> {
        let p = self.params;
        let trunk_id = self.leaves[idx].id;
        let frog_s = self.leaves[idx].cursor.s;
        let ctx = self.ctx(&self.leaves[idx]);
        // The shape and the default route (straight when there is one, drawn for a wye).
        let mut srng = Rng::new(self.seed, trunk_id, PURPOSE_SHAPE);
        let pick_side = |r: &mut Rng| if r.chance(0.5) { Side::Left } else { Side::Right };
        let three_way_ok = self.leaves[idx].open == 0;
        let shape = match srng.below(3) {
            0 => SwitchKind::Wye,
            1 => SwitchKind::Turnout {
                diverging: pick_side(&mut srng),
            },
            _ if three_way_ok => SwitchKind::ThreeWay,
            _ => SwitchKind::Turnout {
                diverging: pick_side(&mut srng),
            },
        };
        let default_route = match shape {
            SwitchKind::Wye => Route::of(pick_side(&mut srng)),
            _ => Route::Straight,
        };
        let routes = shape.routes();
        let piece_for = |route: Route| match route {
            Route::Straight => Piece::Straight { len: p.fork_len },
            Route::Left => p.fork_piece(Side::Left),
            Route::Right => p.fork_piece(Side::Right),
        };
        let mut evals = Vec::with_capacity(routes.len());
        for route in &routes {
            let piece = piece_for(*route);
            let ev = self.evaluate(&self.leaves[idx], &piece, &ctx).ok()?;
            evals.push((piece, ev));
        }
        // Sibling check: exempt while both are within switch_sep_len of the frog.
        for i in 0..evals.len() {
            for j in i + 1..evals.len() {
                for a in evals[i].1.samples.iter().step_by(HASH_STRIDE) {
                    for b in evals[j].1.samples.iter().step_by(HASH_STRIDE) {
                        let exempt =
                            a.s < frog_s + p.switch_sep_len && b.s < frog_s + p.switch_sep_len;
                        if !exempt && a.frame.pos.distance(b.frame.pos) < p.clearance {
                            return None;
                        }
                    }
                }
            }
        }
        // Branch kinds (at most one Trap), richness and how long each kind lasts.
        let mut rng = Rng::new(self.seed, trunk_id, PURPOSE_KIND);
        let mut kinds = Vec::with_capacity(routes.len());
        let mut trap_taken = false;
        for _ in &routes {
            let kind = draw_kind(&mut rng, ctx.d, !trap_taken);
            trap_taken |= kind == BranchKind::Trap;
            let rho = rho_for(&mut rng, kind);
            let len = rng.range(p.branch_len_min, p.branch_len_max);
            kinds.push((kind, rho, len));
        }
        let switch_node = NodeId(child_id(trunk_id, PURPOSE_NODE));
        let ids: Vec<SegmentId> = routes
            .iter()
            .map(|r| SegmentId(child_id(trunk_id, r.child_index())))
            .collect();
        if let Some(trunk) = track.segment_by_id_mut(SegmentId(trunk_id)) {
            trunk.end_node.kind = NodeKind::Switch;
        }
        // Split the leaf. A turnout's straight bends away from its diverging branch for
        // AWAY_LEN; a three-way's straight is free (its probes keep it clear).
        let base = self.leaves[idx].clone();
        let away_sign = |route: Route| match (shape, route) {
            (SwitchKind::Turnout { diverging }, Route::Straight) => -diverging.sign(),
            (_, r) => r.sign(),
        };
        let make_leaf = |id: SegmentId, route: Route, kind: BranchKind, rho: f64, len: f64| {
            let mut lineage = (*base.lineage).clone();
            lineage.push((id, frog_s));
            Leaf {
                lineage: Arc::new(lineage),
                open: base.open + 1,
                last_frog_s: frog_s,
                side_sign: away_sign(route),
                kind,
                rho,
                kind_until: frog_s + len,
                ..base.clone()
            }
        };
        let mut leaf_idx = Vec::with_capacity(routes.len());
        for (k, route) in routes.iter().enumerate() {
            let (kind, rho, len) = kinds[k];
            let leaf = make_leaf(ids[k], *route, kind, rho, len);
            if k == 0 {
                self.leaves[idx] = leaf;
                leaf_idx.push(idx);
            } else {
                leaf_idx.push(self.leaves.len());
                self.leaves.push(leaf);
            }
        }
        let mut branches = [None; 3];
        for (k, (piece, ev)) in evals.into_iter().enumerate() {
            let route = routes[k];
            let mut siblings = [None; 2];
            for (n, other) in ids.iter().enumerate().filter(|(n, _)| *n != k).map(|(_, id)| id).enumerate() {
                siblings[n] = Some(*other);
            }
            let branch = Branch {
                switch: switch_node,
                route,
                siblings,
                kind: kinds[k].0,
                default: route == default_route,
            };
            let seg = self.commit(leaf_idx[k], ids[k].0, piece, ev, false, Some(branch));
            track.push(seg);
            branches[Route::ALL.iter().position(|r| *r == route).unwrap()] = Some(ids[k]);
        }
        track.add_switch(Switch {
            id: switch_node,
            frog_s,
            trunk: SegmentId(trunk_id),
            branches,
            kind: shape,
            default_route,
        });
        for i in &leaf_idx {
            self.reserve(*i);
        }
        self.stats.switches += 1;
        Some(ids)
    }

    /// Commit an evaluated piece as the next segment of leaf `idx` with the given id.
    fn commit(
        &mut self,
        idx: usize,
        id: u64,
        piece: Piece,
        ev: Eval,
        forced: bool,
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
            window: ev.window,
            window_s: ev.samples[ev.window_at].s,
            window_band: ev.bands[ev.window_at],
            flight: ev.flight,
            forced,
            kind: ctx.kind,
            rho: ctx.rho,
        };
        let parent = (leaf.index > 0 || !leaf.recent.is_empty()).then_some(SegmentId(leaf.id));
        let seg = Segment {
            id,
            piece,
            samples: ev.samples,
            start_node,
            end_node,
            info,
            parent,
            branch,
            stub: false,
        };
        self.hash.insert_segment(&seg, HASH_STRIDE);
        self.paths.insert(seg.id, leaf.lineage.clone());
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
        leaf.floor_armed = ev.floor_armed;
        leaf.prev_piece = Some(piece);
        leaf.escape = ev.escape;
        leaf.id = id.0;
        leaf.index += 1;
        if leaf.cursor.s >= leaf.kind_until {
            leaf.kind = BranchKind::Trunk;
            leaf.kind_until = f64::INFINITY;
        }
        self.stats.segments += 1;
        seg
    }

    /// Integrate without checks (the first straight, the forced fallback).
    fn evaluate_unchecked(&self, leaf: &Leaf, piece: &Piece, ctx: &Ctx) -> Eval {
        let (samples, end) = Turtle::integrate(leaf.cursor, piece);
        let bands = self.model.integrate(&samples, ctx.band, ctx.friction_scale);
        let floor_armed = leaf.floor_armed || bands.iter().any(|b| b.lo >= self.params.v_min_plan);
        Eval {
            samples,
            end,
            bands,
            floor_armed,
            window: None,
            window_at: 0,
            flight: None,
            escape: Piece::Straight { len: PROBE_LEN },
        }
    }

    /// Every rejection rule of SPEC §5.3, cheapest first.
    fn evaluate(&self, leaf: &Leaf, piece: &Piece, ctx: &Ctx) -> Result<Eval, Reject> {
        let p = &self.params;
        let g = self.model.gravity;

        // Geometry: R_min and the helix rule.
        if let Some(r) = piece.radius() {
            if r < p.r_min {
                return Err(Reject::Geometry);
            }
        }
        if let Piece::Helix {
            radius,
            pitch_delta,
            ..
        } = *piece
        {
            let pitch = ctx.pitch + pitch_delta;
            if pitch >= 0.0 {
                return Err(Reject::Geometry);
            }
            let drop_per_turn = std::f64::consts::TAU * radius * pitch.abs().tan();
            if drop_per_turn < p.clearance {
                return Err(Reject::Geometry);
            }
        }

        let (samples, end) = Turtle::integrate(leaf.cursor, piece);
        let bands = self.model.integrate(&samples, ctx.band, ctx.friction_scale);

        // Speed floor (armed once v_lo has exceeded it) and ceiling.
        let mut floor_armed = leaf.floor_armed;
        for b in &bands {
            if floor_armed && b.lo < p.v_min_plan {
                return Err(Reject::SpeedFloor);
            }
            if b.lo >= p.v_min_plan {
                floor_armed = true;
            }
            if b.hi > p.v_max_plan {
                return Err(Reject::TooFast);
            }
        }

        // Airborne only on straights.
        let mut flight = None;
        if piece.is_airtime() {
            let s_end = samples.last().unwrap().s;
            for (t, scale) in [(0.0, 1.0), (0.5, 1.0), (1.0, 1.0), (1.0, 1.1)] {
                let v_at = |i: usize| (bands[i].lo + (bands[i].hi - bands[i].lo) * t) * scale;
                if let Some(i) = first_lift_off(&self.model, &samples, v_at) {
                    let out =
                        simulate_flight(g, &samples, i, v_at(i)).ok_or(Reject::FlightExits)?;
                    if out.s_land > s_end - p.landing_margin {
                        return Err(Reject::FlightExits);
                    }
                    if t == 1.0 && scale == 1.0 {
                        flight = Some((out.s_lift, out.s_land));
                    }
                }
            }
        } else {
            for (i, smp) in samples.iter().enumerate() {
                let (_, f_u) = self.model.specific_force(&smp.frame, bands[i].hi);
                if f_u > -p.lift_margin * g {
                    return Err(Reject::LiftInTurn);
                }
            }
        }

        // Curve survivability, braking reach and line of sight.
        let mut window = None;
        let mut window_at = 0;
        if piece.turns() {
            let theta_max = p.theta_curve_max;
            let t_react = p.t_react(ctx.d);
            let mut needs_brake = false;
            let mut tightest = (0usize, 0.0f64);
            for (i, smp) in samples.iter().enumerate() {
                let fr = &smp.frame;
                if self.model.tilt(fr, bands[i].lo) > theta_max {
                    return Err(Reject::Survivability);
                }
                let v_hi = bands[i].hi;
                if self.model.tilt(fr, v_hi) > theta_max {
                    needs_brake = true;
                    let pitch = fr.tangent.y.clamp(-1.0, 1.0).asin();
                    let v_brk = self
                        .model
                        .brake_from(v_hi, pitch, t_react, ctx.friction_scale);
                    let reachable = (0..=12).any(|j| {
                        let v = v_brk + (v_hi - v_brk) * j as f64 / 12.0;
                        self.model.tilt(fr, v) <= theta_max
                    });
                    if !reachable {
                        return Err(Reject::Survivability);
                    }
                }
                let k = fr.curvature.length();
                if k > tightest.1 {
                    tightest = (i, k);
                }
            }
            window = Some(self.window_at(&samples[tightest.0].frame, bands[tightest.0].lo));
            window_at = tightest.0;
            if needs_brake && !self.start_visible(leaf, &samples[0], t_react * bands[0].hi) {
                return Err(Reject::LineOfSight);
            }
        }

        // Clearance against existing track (with the path exemptions), and against the piece
        // itself (helices).
        let skip = p.clearance_path_skip;
        for (i, smp) in samples.iter().enumerate().step_by(HASH_STRIDE) {
            if self.blocked(leaf, smp.frame.pos, smp.s) {
                return Err(Reject::Clearance);
            }
            for other in samples[..i].iter().step_by(HASH_STRIDE) {
                if smp.s - other.s >= skip && smp.frame.pos.distance(other.frame.pos) < p.clearance
                {
                    return Err(Reject::Clearance);
                }
            }
        }

        // The leaf must keep an escape: at least one probe from the end stays clear.
        let Some(escape) = self.escape_from(leaf, &end) else {
            return Err(Reject::DeadEnd);
        };

        Ok(Eval {
            samples,
            end,
            bands,
            floor_armed,
            window,
            window_at,
            flight,
            escape,
        })
    }

    /// Is a point of a candidate on `leaf` within `clearance` of existing track that the path
    /// exemptions of SPEC §5.3 do not cover? (i) Samples on the same path less than
    /// `clearance_path_skip` apart along it; (ii) samples on different branches of a switch
    /// while both are less than `clearance_path_skip` past its frog.
    fn blocked(&self, leaf: &Leaf, pos: DVec3, s_c: f64) -> bool {
        let skip = self.params.clearance_path_skip;
        let sep = self.params.switch_sep_len;
        let lineage = &leaf.lineage;
        let exempt = |seg: SegmentId, s_e: f64| -> bool {
            match self.paths.get(&seg) {
                None => false,
                Some(le) => match relation(lineage, le) {
                    PathRelation::SamePath => (s_e - s_c).abs() < skip,
                    PathRelation::Diverged { frog_s } => s_e < frog_s + sep && s_c < frog_s + sep,
                },
            }
        };
        self.hash
            .conflict_with(pos, self.params.clearance, exempt)
            .is_some()
    }

    /// The first probe from `end` (a straight, or an arc either way) that stays clear of the
    /// existing track, other leaves' reservations included. Without this a leaf can be left
    /// heading at another branch with every candidate blocked (R5: nested switches whose live
    /// branches converge). The probe found is reserved after the commit, so the corridor stays
    /// clear until the leaf extends.
    fn escape_from(&self, leaf: &Leaf, end: &TurtleState) -> Option<Piece> {
        let deg = f64::to_radians;
        let probes = [
            Piece::Straight { len: PROBE_LEN },
            Piece::Arc {
                radius: PROBE_RADIUS,
                angle: deg(55.0),
                bank_in: 0.0,
            },
            Piece::Arc {
                radius: PROBE_RADIUS,
                angle: -deg(55.0),
                bank_in: 0.0,
            },
        ];
        let start = TurtleState { bank: 0.0, ..*end };
        probes.into_iter().find(|probe| {
            let (samples, _) = Turtle::integrate(start, probe);
            !samples
                .iter()
                .step_by(4)
                .any(|smp| self.blocked(leaf, smp.frame.pos, smp.s))
        })
    }

    /// The survivable speed window around `v_lo` at a frame: the contiguous speeds whose tilt
    /// stays within `theta_curve_max`.
    fn window_at(&self, frame: &super::turtle::Frame, v_lo: f64) -> (f64, f64) {
        const STEP: f64 = 0.25;
        let ok = |v: f64| self.model.tilt(frame, v) <= self.params.theta_curve_max;
        let mut lo = v_lo;
        while lo - STEP >= 0.0 && ok(lo - STEP) {
            lo -= STEP;
        }
        if lo < STEP && ok(0.0) {
            lo = 0.0;
        }
        let mut hi = v_lo;
        while hi + STEP <= 60.0 && ok(hi + STEP) {
            hi += STEP;
        }
        (lo, hi)
    }

    /// Is the start of a candidate visible from `dist` metres back along the leaf's path (plus
    /// the camera's offset)? Early in a run the look-back is clipped to the planned track.
    fn start_visible(&self, leaf: &Leaf, start: &Sample, dist: f64) -> bool {
        let p = &self.params;
        let s_eye = start.s - dist - p.eye_back;
        let Some(first) = leaf.recent.front() else {
            return true;
        };
        let s_eye = s_eye.max(first.s);
        let i0 = leaf.recent.partition_point(|smp| smp.s < s_eye);
        let path: Vec<Sample> = leaf.recent.range(i0..).copied().collect();
        if path.len() < 2 {
            return true;
        }
        let eye_frame = path[0].frame;
        let eye = eye_frame.pos + level_up(eye_frame.tangent) * p.eye_up;
        let target = start.frame.pos + level_up(start.frame.tangent) * 1.0;
        visible_through_tube(&path, eye, target, p.tube_radius, p.tube_axis_height, 0.3)
    }

    /// Draw candidate `k` for the next segment. Weights and parameter ranges come from the
    /// difficulty, the branch kind (SPEC §5.4) and from what the plan needs (steer the pitch
    /// toward `pitch_base(d)`, slow down when near `v_max_plan`, speed up when near the floor).
    fn draw_candidate(&self, rng: &mut Rng, ctx: &Ctx, k: usize) -> Piece {
        let p = &self.params;
        let deg = f64::to_radians;
        // Branch kinds shift the effective difficulty the ranges are drawn with: Safe is calmer
        // than the trunk, Rich and Fast / Trap are harder (Fast also descends steeper).
        let (d, pitch_bias) = match ctx.kind {
            BranchKind::Trunk => (ctx.d, 0.0),
            BranchKind::Safe => (ctx.d * 0.6, deg(1.0)),
            BranchKind::Rich => ((ctx.d + 0.25).min(1.0), 0.0),
            BranchKind::Fast | BranchKind::Trap => ((ctx.d + 0.15).min(1.0), -deg(2.0)),
        };
        let lerp = |a: f64, b: f64| a + (b - a) * d;
        let pitch_err = p.pitch_base(ctx.d) + pitch_bias - ctx.pitch;
        let too_fast = ctx.band.hi > 0.85 * p.v_max_plan;
        let slow = ctx.band.lo < p.v_climb_min.max(2.0 * p.v_min_plan);

        if pitch_err.abs() > deg(1.0) && (k == 0 || k % 3 == 2) {
            return Piece::Grade {
                len: rng.range(30.0, 60.0),
                pitch_delta: pitch_err.clamp(-deg(3.0), deg(3.0)) + rng.range(-deg(0.5), deg(0.5)),
            };
        }
        let same = |name: &str| ctx.prev.is_some_and(|pp| pp.name() == name);
        // Turn direction: free, or away from the sibling branch just past a frog.
        let turn = |rng: &mut Rng| if ctx.away != 0.0 { ctx.away } else { rng.sign() };
        // Straight, Arc, S-bend, Banked sweeper, Adverse bank, Drop, Climb, Helix, Crest, Grade.
        let mut w = [
            0.22,
            0.28,
            0.10,
            0.10,
            0.02 + 0.08 * d,
            0.08,
            0.04,
            0.05,
            0.05 + 0.05 * d,
            0.06,
        ];
        match ctx.kind {
            BranchKind::Trunk => {}
            BranchKind::Safe => {
                w[0] *= 1.5;
                w[4] *= 0.3;
                w[5] *= 0.7;
                w[7] *= 0.5;
                w[8] *= 0.5;
            }
            BranchKind::Rich => {
                w[3] *= 1.5;
                w[4] *= 2.0;
                w[8] *= 1.5;
            }
            BranchKind::Fast | BranchKind::Trap => {
                w[0] *= 0.6;
                w[5] *= 2.5;
                w[6] = 0.0;
                w[7] *= 2.0;
            }
        }
        if same("Helix") {
            w[7] = 0.0;
        }
        if same("Crest") {
            w[8] = 0.0;
        }
        if same("Drop") {
            w[5] = 0.0;
        }
        if too_fast {
            w[5] = 0.0;
            w[7] = 0.0;
            w[8] = 0.0;
            w[6] *= 4.0;
        }
        if slow {
            w[6] = 0.0;
            w[5] *= 3.0;
        }
        match rng.pick_weighted(&w) {
            0 => Piece::Straight {
                len: rng.range(30.0, lerp(130.0, 70.0)),
            },
            1 => Piece::Arc {
                radius: rng.range(lerp(60.0, 25.0), lerp(160.0, 70.0)),
                angle: turn(rng) * rng.range(deg(25.0), lerp(deg(90.0), deg(130.0))),
                bank_in: 0.0,
            },
            2 => Piece::SBend {
                radius: rng.range(lerp(50.0, 30.0), lerp(120.0, 70.0)),
                angle: turn(rng) * rng.range(deg(25.0), deg(50.0)),
                straight_len: rng.range(10.0, 30.0),
            },
            3 => {
                let radius = rng.range(lerp(60.0, 25.0), lerp(160.0, 70.0));
                let ideal = (ctx.band.lo * ctx.band.lo / radius / self.model.gravity).atan();
                Piece::BankedSweeper {
                    radius,
                    angle: turn(rng) * rng.range(deg(30.0), lerp(deg(100.0), deg(140.0))),
                    bank: (ideal * rng.range(0.6, 1.3)).clamp(deg(8.0), p.bank_max),
                    bank_ease: rng.range(10.0, 16.0),
                }
            }
            4 => Piece::AdverseBank {
                radius: rng.range(lerp(70.0, 35.0), lerp(150.0, 80.0)),
                angle: turn(rng) * rng.range(deg(30.0), deg(80.0)),
                bank_out: rng.range(deg(4.0), deg(8.0 + 10.0 * d)),
            },
            5 => Piece::Drop {
                drop_angle: rng.range(deg(10.0), deg(18.0 + 8.0 * d)),
                ramp_len: rng.range(15.0, 25.0),
                hold_len: rng.range(25.0, 60.0),
            },
            6 => Piece::Drop {
                drop_angle: -rng.range(deg(3.0), deg(7.0)),
                ramp_len: rng.range(15.0, 22.0),
                hold_len: rng.range(20.0, 40.0),
            },
            7 => {
                let turns = rng.range(1.0, 2.25);
                let pitch_target = -rng.range(deg(7.0), deg(11.0));
                Piece::Helix {
                    radius: rng.range(lerp(30.0, 18.0), lerp(45.0, 30.0)),
                    angle: turn(rng) * turns * std::f64::consts::TAU,
                    pitch_delta: pitch_target - ctx.pitch,
                    bank: rng.range(deg(10.0), deg(25.0)),
                    ramp_len: 15.0,
                }
            }
            8 => {
                let angle = rng.range(deg(9.0), deg(15.0 + 5.0 * d));
                let up_len = rng.range(20.0, 35.0);
                // The up-ramp costs height, so size the apex for the speed the fastest cart
                // still has there, and make it lift at 62–85 % of that: a full-speed cart
                // visibly jumps (the track falls away at `angle` behind the apex), a braked
                // one rolls over it (bait, not a wall).
                let climb = up_len * (ctx.pitch + angle / 2.0).sin();
                let v_apex = (ctx.band.hi * ctx.band.hi - 2.0 * self.model.gravity * climb)
                    .max(36.0)
                    .sqrt();
                let v_lift = v_apex * rng.range(0.62, 0.85);
                let kappa = self.model.gravity * (ctx.pitch + angle).cos() / (v_lift * v_lift);
                Piece::Crest {
                    angle,
                    up_len,
                    over_len: (2.0 * angle / kappa + CREST_APEX_EASE).clamp(8.0, 45.0),
                    runout_len: (2.2 * v_apex + 10.0).clamp(20.0, 90.0),
                }
            }
            _ => Piece::Grade {
                len: rng.range(30.0, 60.0),
                pitch_delta: (pitch_err + rng.range(-deg(1.5), deg(1.5)))
                    .clamp(-deg(3.0), deg(3.0)),
            },
        }
    }
}

/// Branch kind weights by difficulty (SPEC §7.5: trap probability rises, the chance of a Safe
/// branch falls). `allow_trap` is false for the second branch when the first is a Trap.
fn draw_kind(rng: &mut Rng, d: f64, allow_trap: bool) -> BranchKind {
    let w = [
        0.40 - 0.25 * d,
        0.25 + 0.10 * d,
        0.25 + 0.05 * d,
        if allow_trap { 0.10 + 0.10 * d } else { 0.0 },
    ];
    match rng.pick_weighted(&w) {
        0 => BranchKind::Safe,
        1 => BranchKind::Rich,
        2 => BranchKind::Fast,
        _ => BranchKind::Trap,
    }
}

/// Richness `ρ` (SPEC §7.4) by branch kind: gems and hazards go together; a Trap is bait.
fn rho_for(rng: &mut Rng, kind: BranchKind) -> f64 {
    match kind {
        BranchKind::Trunk => rng.range(0.2, 0.5),
        BranchKind::Safe => rng.range(0.05, 0.3),
        BranchKind::Rich => rng.range(0.65, 1.0),
        BranchKind::Fast => rng.range(0.3, 0.6),
        BranchKind::Trap => rng.range(0.7, 1.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::track::eval_samples;

    fn plan(seed: u64, dist: f64) -> (Planner, Track) {
        let mut planner = Planner::new(seed, PlanParams::default());
        let mut track = Track::new();
        planner.plan_to(&mut track, dist);
        (planner, track)
    }

    /// Hashes of the path segments (no stubs), in order.
    fn hashes(track: &Track) -> Vec<u64> {
        track
            .live_segments()
            .map(Segment::geometry_hash)
            .collect()
    }

    #[test]
    fn same_seed_same_track_different_seed_different_track() {
        let (_, a) = plan(11, 3000.0);
        let (_, b) = plan(11, 3000.0);
        assert_eq!(hashes(&a), hashes(&b));
        assert!(a.segments().count() > 10);
        let (_, c) = plan(12, 3000.0);
        assert_ne!(hashes(&a), hashes(&c));
        // Ids are stable chains of hashes, not counters.
        let ids: Vec<_> = a.segments().map(|s| s.id).collect();
        assert_eq!(ids, b.segments().map(|s| s.id).collect::<Vec<_>>());
        assert_ne!(ids[0], ids[1]);
    }

    #[test]
    fn entry_events_plan_to_the_horizon_and_nothing_in_between() {
        let mut planner = Planner::new(5, PlanParams::default());
        let mut track = Track::new();
        let added = planner.maintain(&mut track, 20.0);
        assert!(!added.is_empty());
        let first_end = track.segments().next().unwrap().s_end();
        assert!(track.s_end().unwrap() >= first_end + 250.0);
        // Still on the first segment: nothing new.
        assert!(planner.maintain(&mut track, 25.0).is_empty());
        assert!(planner.maintain(&mut track, first_end - 1.0).is_empty());
        // Entering each of the next segments keeps the horizon past that segment's end (the
        // short opening drop may already be covered by a long segment, so not every entry
        // adds something, but some must).
        let mut grew = false;
        for k in 1..4 {
            let (start, end) = {
                let seg = track.segments().nth(k).unwrap();
                (seg.s_start(), seg.s_end())
            };
            let before = track.s_end().unwrap();
            let added = planner.maintain(&mut track, start + 1.0);
            grew |= !added.is_empty();
            assert!(track.s_end().unwrap() >= before);
            assert!(track.s_end().unwrap() >= end + 250.0);
            // Still on that segment: nothing new.
            assert!(planner.maintain(&mut track, end - 1.0).is_empty());
        }
        assert!(grew);
        // Dropping behind does not disturb planning.
        let fourth_start = track.segments().nth(3).unwrap().s_start();
        track.drop_before(first_end);
        assert!(planner.maintain(&mut track, fourth_start + 2.0).is_empty());
    }

    /// Parameters that fork early and often, for the switch tests.
    fn switchy() -> PlanParams {
        PlanParams {
            first_switch_s: 120.0,
            switch_chance: 1.0,
            ..PlanParams::default()
        }
    }

    /// SPEC §5.4 / R5: both branches are planned to the horizon, the branch cap holds, the
    /// choice cuts the unchosen branch to the stub (dropping its samples from the hash), the
    /// chosen branch is planned on, and the fork geometry separates the branches by `clearance`
    /// once the clearance check resumes.
    #[test]
    fn switches_fork_resolve_and_stub() {
        let p = switchy();
        let mut planner = Planner::new(3, p);
        let mut track = Track::new();
        // Walk until the first switch is ahead.
        let mut s = p.start_s;
        let sw = loop {
            planner.maintain(&mut track, s);
            if let Some(sw) = track.next_switch().copied() {
                break sw;
            }
            let cur = track.segment_at(s).unwrap();
            s = cur.s_end() + 1e-6;
            assert!(s < 2000.0, "no switch planned");
        };
        assert!(sw.frog_s >= p.first_switch_s);
        let routes: Vec<(Route, SegmentId)> = sw.routes().collect();
        assert!(routes.len() >= 2);
        let left = track.segment_by_id(routes[0].1).unwrap().clone();
        let right = track.segment_by_id(routes[routes.len() - 1].1).unwrap().clone();
        assert!(left.branch.unwrap().siblings().any(|id| id == right.id));
        assert_eq!(left.start_node.kind, NodeKind::Switch);
        assert_eq!(
            track.segment_by_id(sw.trunk).unwrap().end_node.kind,
            NodeKind::Switch
        );
        assert!(!(left.branch.unwrap().kind == BranchKind::Trap
            && right.branch.unwrap().kind == BranchKind::Trap));
        // Both branches start tangent at the frog and separate, ≥ clearance apart by the end
        // of the fork pieces (where the clearance check between them resumes), still diverging.
        let f0 = left.samples[0].frame;
        assert!(f0.pos.abs_diff_eq(right.samples[0].frame.pos, 1e-9));
        assert!(f0.tangent.abs_diff_eq(right.samples[0].frame.tangent, 1e-9));
        let apart = |ds: f64| {
            left.eval(sw.frog_s + ds)
                .pos
                .distance(right.eval(sw.frog_s + ds).pos)
        };
        assert!(apart(30.0) > 2.5 && apart(30.0) < 8.0, "{}", apart(30.0));
        assert!(apart(p.switch_sep_len) >= p.clearance, "{}", apart(p.switch_sep_len));
        assert!(apart(p.switch_sep_len) > apart(40.0), "still diverging");
        // Exactly one route is the default; a straight route is always the default.
        let defaults = routes
            .iter()
            .filter(|(_, id)| track.segment_by_id(*id).unwrap().branch.unwrap().default)
            .count();
        assert_eq!(defaults, 1);
        if let Some(straight) = sw.branch(Route::Straight) {
            let seg = track.segment_by_id(straight).unwrap();
            assert!(matches!(seg.piece, Piece::Straight { .. }));
            assert!(seg.branch.unwrap().default);
            assert_eq!(sw.default_route, Route::Straight);
        }
        // Entering the trunk plans every branch to the horizon past the trunk's end.
        planner.maintain(&mut track, sw.frog_s - 0.5);
        let trunk = track.segment_by_id(sw.trunk).unwrap();
        let goal = trunk.s_end() + p.horizon(trunk.info.band_end.hi);
        for (_, root) in sw.routes() {
            let desc = track.descendants_of(root);
            let far = desc
                .iter()
                .map(|id| track.segment_by_id(*id).unwrap().s_end())
                .fold(0.0, f64::max);
            assert!(far >= goal - 1e-6, "branch planned to {far} < {goal}");
        }
        // Branch cap: a three-way only opens when nothing else is open, so ≤ 6 live leaves.
        assert!(planner.open_leaves() <= 6);
        assert!(track.switches().len() <= 4);
        // Past the frog the track is ambiguous: eval averages, segment_at is None.
        assert!(track.segment_at(sw.frog_s + 10.0).is_none());
        let mid = track.eval(sw.frog_s + 10.0).unwrap();
        let mean = routes
            .iter()
            .map(|(_, id)| track.segment_by_id(*id).unwrap().eval(sw.frog_s + 10.0).pos)
            .sum::<DVec3>()
            / routes.len() as f64;
        assert!(mid.pos.abs_diff_eq(mean, 1e-6));

        // Resolve by leaning right: the right route when the switch has one, else the default.
        let samples_before = planner.clearance_samples();
        let (want, by_lean) = sw.choose(0.8, p.switch_deadzone);
        let res = planner.resolve(&mut track, sw.id, 0.8);
        assert_eq!(res.route, want);
        assert_eq!(res.by_default, !by_lean);
        assert_eq!(res.cut.chosen, sw.branch(want));
        assert_eq!(res.cut.unchosen.len(), routes.len() - 1);
        assert!(track.next_switch().is_none_or(|n| n.frog_s > sw.frog_s));
        assert!(planner.clearance_samples() < samples_before, "discarded samples left the hash");
        // The stubs: every unchosen branch ends stub_len past the frog in a DeadEnd.
        let stub_root = res.cut.unchosen[0];
        let stub: Vec<&Segment> = track
            .descendants_of(stub_root)
            .iter()
            .map(|id| track.segment_by_id(*id).unwrap())
            .collect();
        assert!(!stub.is_empty() && stub.iter().all(|s| s.stub));
        let stub_end = stub.iter().map(|s| s.s_end()).fold(0.0, f64::max);
        assert!((stub_end - (sw.frog_s + p.stub_len)).abs() < 0.3, "{stub_end}");
        let last = stub
            .iter()
            .max_by(|a, b| a.s_end().total_cmp(&b.s_end()))
            .unwrap();
        assert_eq!(last.end_node.kind, NodeKind::DeadEnd);
        // The chosen branch is the unique path now and is planned to its horizon.
        let chosen_id = sw.branch(want).unwrap();
        assert_eq!(track.segment_at(sw.frog_s + 10.0).unwrap().id, chosen_id);
        let chosen = track.segment_by_id(chosen_id).unwrap();
        let goal = chosen.s_end() + p.horizon(chosen.info.band_end.hi);
        assert!(track.s_end().unwrap() >= goal - 1e-6);
        assert!(planner.open_leaves() <= 6);
        assert_eq!(planner.stats.choices, 1);
        // Stub and path are different paths; the exemption covers only switch_sep_len.
        let stub_id = stub[0].id;
        assert_eq!(
            planner.path_relation(stub_id, chosen_id),
            Some(PathRelation::Diverged { frog_s: sw.frog_s })
        );
        assert!(planner.clearance_exempt(stub_id, sw.frog_s + 20.0, chosen_id, sw.frog_s + 30.0));
        assert!(!planner.clearance_exempt(stub_id, sw.frog_s + 20.0, chosen_id, sw.frog_s + 70.0));
        assert_eq!(
            planner.path_relation(sw.trunk, chosen_id),
            Some(PathRelation::SamePath)
        );
    }

    /// No lean past the deadzone takes the switch's default route; all three shapes and both
    /// wye default sides occur across seeds.
    #[test]
    fn no_lean_takes_the_default_route() {
        let p = switchy();
        let mut shapes = std::collections::HashSet::new();
        let mut defaults = std::collections::HashSet::new();
        for seed in 1..=24u64 {
            let mut planner = Planner::new(seed, p);
            let mut track = Track::new();
            let mut s = p.start_s;
            let sw = loop {
                planner.maintain(&mut track, s);
                if let Some(sw) = track.next_switch().copied() {
                    break sw;
                }
                s = track.segment_at(s).unwrap().s_end() + 1e-6;
            };
            shapes.insert(std::mem::discriminant(&sw.kind));
            if sw.kind == SwitchKind::Wye {
                defaults.insert(sw.default_route);
            }
            if sw.kind == SwitchKind::ThreeWay {
                assert_eq!(sw.routes().count(), 3);
                assert_eq!(sw.choose(-0.5, p.switch_deadzone), (Route::Left, true));
                assert_eq!(sw.choose(0.5, p.switch_deadzone), (Route::Right, true));
            }
            assert_eq!(
                planner.choose(&track, sw.id, 0.1),
                Some((sw.default_route, false))
            );
            let res = planner.resolve(&mut track, sw.id, -0.05);
            assert_eq!(res.route, sw.default_route);
            assert!(res.by_default);
            assert_eq!(planner.stats.defaults, 1);
            assert_eq!(res.cut.unchosen.len(), sw.kind.routes().len() - 1);
        }
        assert_eq!(shapes.len(), 3, "all three switch shapes");
        assert_eq!(defaults.len(), 2, "both wye default sides");
    }

    /// SPEC §14 / R5: the plan is a pure function of (seed, choice sequence). The same choices
    /// give the same track; a different choice gives a different track past that frog while
    /// everything before it (and the stub) is identical.
    #[test]
    fn determinism_extends_to_choice_sequences() {
        let p = switchy();
        let run = |choices: &[Side]| {
            let mut planner = Planner::new(21, p);
            let mut track = Track::new();
            let mut k = 0;
            let mut taken = Vec::new();
            planner.plan_to_with(&mut track, 2500.0, |sw| {
                let side = choices.get(k).copied().unwrap_or(Side::Left);
                k += 1;
                let lean = -side.sign(); // lean right for Right (positive = right)
                taken.push(sw.choose(lean, p.switch_deadzone).0);
                lean
            });
            let segs: Vec<(SegmentId, u64, bool)> = track
                .segments()
                .map(|s| (s.id, s.geometry_hash(), s.stub))
                .collect();
            (segs, taken, planner.stats.choices)
        };
        let (a, taken_a, n_a) = run(&[Side::Left, Side::Right, Side::Left, Side::Right]);
        let (b, taken_b, _) = run(&[Side::Left, Side::Right, Side::Left, Side::Right]);
        assert!(n_a >= 2, "only {n_a} switches in 2.5 km");
        assert_eq!(taken_a, taken_b);
        assert_eq!(a, b);
        let (c, taken_c, _) = run(&[Side::Right, Side::Right, Side::Left, Side::Right]);
        assert_ne!(taken_a, taken_c, "a different lean takes a different route somewhere");
        assert_ne!(a, c);
        // Everything up to and including the first frog is shared.
        let shared: Vec<_> = a.iter().filter(|x| c.contains(x)).collect();
        assert!(shared.len() >= 3, "{}", shared.len());
        // The first fork pieces themselves exist in both (one as a stub, one as the path).
        let fork_ids: Vec<SegmentId> = a
            .iter()
            .filter(|(_, _, stub)| *stub)
            .map(|(id, _, _)| *id)
            .collect();
        assert!(!fork_ids.is_empty());
    }

    /// SPEC §14 track-continuity tests, over many seeds (TESTING.md §3), now over a tree:
    /// every live segment and every stub.
    #[test]
    fn planned_tracks_satisfy_every_invariant() {
        let seeds: u64 = std::env::var("MINECART_SEEDS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(40);
        let params = PlanParams::default();
        let model = SpeedModel::default();
        let mut total_pieces = 0;
        let mut total_switches = 0;
        let mut kinds = std::collections::BTreeMap::new();
        let mut branch_kinds = std::collections::BTreeMap::new();
        for seed in 1..=seeds {
            let (planner, track) = plan(seed, 4000.0);
            assert_eq!(
                planner.stats.forced, 0,
                "seed {seed}: forced pieces {:?}",
                planner.stats
            );
            total_switches += planner.stats.switches;
            let segs: Vec<_> = track.segments().collect();
            total_pieces += segs.len();
            for seg in &segs {
                *kinds.entry(seg.piece.name()).or_insert(0usize) += 1;
                if let Some(b) = seg.branch {
                    *branch_kinds.entry(b.kind.name()).or_insert(0usize) += 1;
                }
                assert!(!seg.info.forced);
                // R_min and the helix rule.
                if let Some(r) = seg.piece.radius() {
                    assert!(r >= params.r_min);
                }
                if let Piece::Helix { radius, .. } = seg.piece {
                    let mid = &seg.samples[seg.samples.len() / 2].frame;
                    let pitch = mid.tangent.y.asin();
                    assert!(pitch < 0.0);
                    assert!(
                        std::f64::consts::TAU * radius * pitch.abs().tan()
                            >= params.clearance - 1e-9,
                        "seed {seed}: helix too flat"
                    );
                }
                // Airborne only on straights: airtime pieces have zero yaw and bank; every
                // other piece keeps the cart pressed on at v_hi.
                let bands =
                    model.integrate(&seg.samples, seg.info.band_start, seg.info.friction_scale);
                if seg.piece.is_airtime() {
                    assert!(!seg.piece.turns());
                    for smp in &seg.samples {
                        assert!(
                            smp.frame.up.cross(DVec3::Y).length() < 1e-9
                                || smp.frame.right.y.abs() < 1e-9
                        );
                    }
                    // (A truncated stub keeps the prediction of the piece it was cut from.)
                    if let Some((s_lift, s_land)) = seg.info.flight.filter(|_| !seg.stub) {
                        assert!(
                            s_lift >= seg.s_start()
                                && s_land <= seg.s_end() - params.landing_margin + 1e-9
                        );
                    }
                } else {
                    for (i, smp) in seg.samples.iter().enumerate() {
                        let (_, f_u) = model.specific_force(&smp.frame, bands[i].hi);
                        assert!(
                            f_u <= -params.lift_margin * model.gravity + 1e-9,
                            "seed {seed}: {} lifts at v_hi ({f_u})",
                            seg.piece.name()
                        );
                    }
                }
                // Speed floor (from the first time it is exceeded) and ceiling.
                let mut armed = seg.info.index > 1;
                for b in &bands {
                    if armed {
                        assert!(b.lo >= params.v_min_plan - 1e-9, "seed {seed}: floor");
                    }
                    if b.lo >= params.v_min_plan {
                        armed = true;
                    }
                    assert!(b.hi <= params.v_max_plan + 1e-9);
                }
                // Curve survivability at v_lo everywhere on turning pieces.
                if seg.piece.turns() {
                    for (i, smp) in seg.samples.iter().enumerate() {
                        assert!(
                            model.tilt(&smp.frame, bands[i].lo) <= params.theta_curve_max + 1e-9
                        );
                    }
                    let (lo, hi) = seg.info.window.expect("window");
                    let wb = seg.info.window_band;
                    assert!(
                        lo <= wb.lo + 1e-9 && wb.lo <= hi + 1e-9,
                        "window holds v_lo there"
                    );
                    assert!(
                        seg.stub
                            || (seg.info.window_s >= seg.s_start()
                                && seg.info.window_s <= seg.s_end())
                    );
                }
                // Curvature continuity inside the piece, and position / up / curvature
                // continuity at the join with its parent.
                for w in seg.samples.windows(2) {
                    let dk = (w[1].frame.curvature - w[0].frame.curvature).length();
                    // 0.0125 per 0.25 m sample = 0.05 /m² of curvature rate. Joins are exact;
                    // the steepest in-piece ramp is a high-difficulty crest apex (≈ 0.0101 on
                    // seed 28 with the R4 opening), which is a smooth trapezoid by construction.
                    assert!(
                        dk < 0.0125,
                        "seed {seed}: curvature jump {dk} at s={}",
                        w[1].s
                    );
                }
                if let Some(parent) = seg.parent.and_then(|p| track.segment_by_id(p)) {
                    let a = parent.samples.last().unwrap().frame;
                    let b = seg.samples[0].frame;
                    assert!(a.pos.abs_diff_eq(b.pos, 1e-9));
                    assert!(a.up.abs_diff_eq(b.up, 1e-9));
                    assert!((a.curvature - b.curvature).length() < 0.0125);
                }
                // Switch structure.
                if let Some(b) = seg.branch {
                    assert!(seg.piece.is_fork() || matches!(seg.piece, Piece::Straight { .. }));
                    let mut defaults = usize::from(b.default);
                    for sib_id in b.siblings() {
                        let sib = track.segment_by_id(sib_id).expect("sibling present");
                        let sb = sib.branch.unwrap();
                        assert!(sb.siblings().any(|id| id == seg.id));
                        assert_ne!(sb.route, b.route);
                        assert!(
                            !(b.kind == BranchKind::Trap && sb.kind == BranchKind::Trap),
                            "two Trap branches"
                        );
                        assert!(seg.samples[0]
                            .frame
                            .pos
                            .abs_diff_eq(sib.samples[0].frame.pos, 1e-9));
                        // Separated by clearance once the check resumes.
                        let s = seg.s_start() + params.switch_sep_len;
                        if s <= seg.s_end() && s <= sib.s_end() {
                            assert!(
                                seg.eval(s).pos.distance(sib.eval(s).pos) >= params.clearance - 1e-6
                            );
                        }
                        defaults += usize::from(sb.default);
                    }
                    assert_eq!(defaults, 1, "one default per switch");
                }
                if seg.stub {
                    // No switch inside a stub: a nested fork is cut away with the branch.
                    let parent_is_stub = seg
                        .parent
                        .and_then(|p| track.segment_by_id(p))
                        .is_some_and(|p| p.stub);
                    assert!(
                        !(seg.branch.is_some() && parent_is_stub),
                        "seed {seed}: a switch inside a stub at {}",
                        seg.s_start()
                    );
                }
            }
            // Switch spacing along each path (walk the parent chain to the previous frog) and
            // the branch cap.
            for seg in segs.iter().filter(|s| s.end_node.kind == NodeKind::Switch) {
                assert!(seg.s_end() >= params.first_switch_s, "seed {seed}: early switch");
                let mut up = seg.parent.and_then(|p| track.segment_by_id(p));
                while let Some(anc) = up {
                    if anc.end_node.kind == NodeKind::Switch {
                        assert!(
                            seg.s_end() - anc.s_end() >= params.switch_spacing_min - 1e-6,
                            "seed {seed}: frogs {} and {}",
                            anc.s_end(),
                            seg.s_end()
                        );
                        break;
                    }
                    up = anc.parent.and_then(|p| track.segment_by_id(p));
                }
            }
            assert!(track.switches().len() <= 4);
            // Clearance: any two samples not exempt by the path rules are ≥ clearance apart
            // (bucketed by clearance-sized cells so the sweep stays fast).
            let coarse: Vec<(SegmentId, f64, DVec3)> = segs
                .iter()
                .flat_map(|seg| seg.samples.iter().step_by(4).map(|s| (seg.id, s.s, s.frame.pos)))
                .collect();
            let cell = params.clearance;
            let key = |p: DVec3| {
                (
                    (p.x / cell).floor() as i64,
                    (p.y / cell).floor() as i64,
                    (p.z / cell).floor() as i64,
                )
            };
            let mut grid: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::new();
            for (i, (_, _, p)) in coarse.iter().enumerate() {
                grid.entry(key(*p)).or_default().push(i);
            }
            for (i, (ia, sa, pa)) in coarse.iter().enumerate() {
                let (kx, ky, kz) = key(*pa);
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        for dz in -1..=1 {
                            let Some(bucket) = grid.get(&(kx + dx, ky + dy, kz + dz)) else {
                                continue;
                            };
                            for &j in bucket {
                                if j <= i {
                                    continue;
                                }
                                let (ib, sb, pb) = &coarse[j];
                                if planner.clearance_exempt(*ia, *sa, *ib, *sb) {
                                    continue;
                                }
                                let dist = pa.distance(*pb);
                                assert!(
                                    dist >= params.clearance - 1e-6,
                                    "seed {seed}: {dist:.2} m between s={sa:.0} and s={sb:.0}"
                                );
                            }
                        }
                    }
                }
            }
            // It keeps going down.
            let far = track
                .live_segments()
                .max_by(|a, b| a.s_end().total_cmp(&b.s_end()))
                .unwrap();
            assert!(
                far.samples.last().unwrap().frame.pos.y < -150.0,
                "seed {seed} does not descend"
            );
        }
        eprintln!("{seeds} seeds, {total_pieces} pieces, {total_switches} switches: {kinds:?}; branches {branch_kinds:?}");
        // The catalog is actually used.
        for kind in [
            "Straight",
            "Arc",
            "S-bend",
            "Banked sweeper",
            "Drop",
            "Helix",
            "Crest",
            "Fork left",
            "Fork right",
        ] {
            assert!(
                kinds.contains_key(kind),
                "no {kind} in {seeds} seeds: {kinds:?}"
            );
        }
        for kind in ["Safe", "Rich", "Fast", "Trap"] {
            assert!(
                branch_kinds.contains_key(kind),
                "no {kind} branch in {seeds} seeds: {branch_kinds:?}"
            );
        }
        assert!(total_switches as usize * 8 > seeds as usize, "too few switches");
    }

    #[test]
    fn difficulty_drives_the_ranges() {
        let p = PlanParams::default();
        assert!((p.difficulty(0.0)).abs() < 1e-12);
        assert!((p.difficulty(3000.0) - (1.0 - (-1.0f64).exp())).abs() < 1e-12);
        assert!(p.t_react(0.0) > p.t_react(1.0));
        assert!(p.friction_scale(1.0) < p.friction_scale(0.0));
        assert!(p.pitch_base(1.0) < p.pitch_base(0.0));
        // Over a long plan the base pitch steepens and the speeds rise.
        let (_, track) = plan(3, 9000.0);
        let early: Vec<_> = track
            .live_segments()
            .filter(|s| s.s_start() < 1500.0)
            .collect();
        let late: Vec<_> = track
            .live_segments()
            .filter(|s| s.s_start() > 6000.0)
            .collect();
        let mean_hi =
            |v: &[&Segment]| v.iter().map(|s| s.info.band_end.hi).sum::<f64>() / v.len() as f64;
        assert!(
            mean_hi(&late) > mean_hi(&early) + 2.0,
            "{} vs {}",
            mean_hi(&late),
            mean_hi(&early)
        );
        assert!(late[0].info.d > 0.8 && early[0].info.d < 0.4);
    }

    #[test]
    fn eval_samples_matches_segment_eval() {
        let (_, track) = plan(2, 500.0);
        let seg = track.segments().nth(1).unwrap();
        let s = seg.s_start() + seg.len() * 0.37;
        let a = seg.eval(s);
        let b = eval_samples(&seg.samples, s);
        assert_eq!(a, b);
    }

    #[test]
    fn golden_seed_hashes() {
        // Regression guard for the planner (TESTING.md §5): update deliberately with
        // UPDATE_GOLDEN=1 when a planner change is intended. Switches are resolved by the
        // neutral coin flip; the hash covers the path and the stubs.
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/golden/planner_seeds.txt");
        let mut lines = Vec::new();
        for seed in [1u64, 2, 3, 7, 42, 1234, 99991] {
            let (planner, track) = plan(seed, 2000.0);
            let h = track
                .segments()
                .map(Segment::geometry_hash)
                .fold(0u64, |acc, x| crate::rng::mix64(acc ^ x));
            lines.push(format!(
                "{seed} {h:016x} {} {}",
                track.segments().count(),
                planner.stats.choices
            ));
        }
        let text = lines.join("\n") + "\n";
        if std::env::var("UPDATE_GOLDEN").is_ok() || !std::path::Path::new(path).exists() {
            std::fs::write(path, &text).unwrap();
        }
        let expected = std::fs::read_to_string(path).unwrap();
        assert_eq!(
            text, expected,
            "planner output changed; UPDATE_GOLDEN=1 if intended"
        );
    }
}
