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
//!
//! **Hazards (R6, SPEC §7):** a passing non-airtime piece may get a **one-sided gap** (one rail
//! removed where lifting that side's wheels is startable and holdable at both ends of the speed
//! band, so in a curve it is nearly always the inner rail), a [`Piece::Jump`] is a **full gap**
//! sized so the slowest un-braked cart clears it with a margin, and a Trap branch ends in a
//! **dead end** `trap_len` past its frog. Every hazard passes the fairness rule (§7.1): its tell
//! must be in line of sight from `T_react(d)·v_hi` before the point where the player must act.
//! Switches obey the same rule for their frog, so a branch's broken track can be read in time.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use glam::DVec3;

use super::aim::{self, Pass, Target};
use super::clearance::ClearanceHash;
use super::flight::{first_lift_off, simulate_flight};
use super::graph::{
    Band, BlockKind, Branch, BranchKind, Crossed, Cut, FlightTop, Hazard, HazardKind, Node, NodeId,
    NodeKind, Route, Segment, SegmentId, SegmentInfo, Show, Side, Switch, SwitchKind, Track,
};
use super::los::{level_up, visible_through_tube};
use super::piece::{Piece, CREST_APEX_EASE};
use super::sheet::{switch_kind, Leg, Sheet, Thing};
use super::speed::SpeedModel;
use super::turtle::{frame_at, Sample, Turtle, TurtleState};
use crate::rng::{child_id, fnv1a, hash3, Rng};
use crate::world::{Hall, HallKind, World};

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
    /// The global descent bias: the base descent at the start, and how it steepens with the
    /// distance run, `pitch_base_start − pitch_base_gain · ln(1 + dist / pitch_base_dist)`
    /// (user, 2026-12-18: "I do want the tracks to get steeper as the game progresses ...
    /// like a log function", "make the log curve cover the whole game": −4° at the start,
    /// −6.1° at 3 km, −6.9° at 9 km, −8.0° at 36 km, −8.5° at 72 km, without end; until then
    /// −4° to −7° with the difficulty, which levels off by 9 km).
    pub pitch_base_start: f64,
    pub pitch_base_gain: f64,
    pub pitch_base_dist: f64,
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
    /// Lean past balance (`minecart_sim::choice_signal`, ± of `y_max`, read from the stick)
    /// beyond this takes a branch at the frog; inside it the switch's default route is taken.
    /// 0.12 since the R6 play-test (user: "basically any lean at all should change routes").
    pub switch_deadzone: f64,
    /// How long a branch keeps its kind's parameter ranges before it becomes trunk again.
    pub branch_len_min: f64,
    pub branch_len_max: f64,
    // ---- Hazards (SPEC §7, R6) ----
    /// No hazard before this arc length (the opening and the first switch stay clean).
    pub first_hazard_s: f64,
    /// Minimum distance between hazard starts on one path, at `d = 0` and `d = 1` (SPEC §7.5
    /// "hazard spacing").
    pub hazard_spacing_start: f64,
    pub hazard_spacing_end: f64,
    /// Chance that an eligible piece gets a one-sided gap, scaled by `0.5 + ρ` (SPEC §7.4).
    pub gap_chance: f64,
    /// One-sided gap length: the minimum, and the maximum at `d = 0` and `d = 1` (SPEC §16
    /// `gap_len` 5 → 20 m).
    pub gap_len_min: f64,
    pub gap_len_start: f64,
    pub gap_len_end: f64,
    /// The shallow two-wheel roll a one-sided gap demands; the pose must be startable and
    /// holdable (`|y_bal| ≤ 0.8·y_max`) at both ends of the speed band over the whole gap.
    pub gap_phi: f64,
    /// Ties go missing this far before a one-sided gap: the tell (SPEC §7.2).
    pub gap_tell_lead: f64,
    /// Seconds of the same piece left after a one-sided gap (at `v_hi`), so the two-wheel pose
    /// can be ended before the track changes.
    pub gap_settle_time: f64,
    /// Candidate weight of a `Jump` (full gap) at `d = 0` (grows with `d`, scaled by `0.5 + ρ`).
    pub jump_weight: f64,
    /// The un-braked `v_lo` flight must land at least this many gap lengths past the lip
    /// (SPEC §7.2: "≥ 20 % margin").
    pub jump_margin: f64,
    /// Full-gap length bounds (the lip speed sets the length inside them).
    pub jump_gap_min: f64,
    pub jump_gap_max: f64,
    /// Slowest `v_lo` at which a `Jump` is drawn (a slow cart makes a tiny gap).
    pub jump_v_min: f64,
    /// `trap_len`: a Trap branch's rails end this far past the frog (drawn in the range, never
    /// under [`PlanParams::trap_floor`]). Up to `fork_len` the fork piece itself is cut short
    /// and ends dead; from `fork_len + 10` a tail piece follows it; lengths between snap down
    /// to `fork_len` (a tail under 10 m has no room for a buffer stop or a rockfall). 68 to
    /// 90 m until 2026-12-18, when the user set the shortest the F2 slider gave and asked "can
    /// we make them even shorter?".
    pub trap_len_min: f64,
    pub trap_len_max: f64,
    /// The fog's visibility range: no tell counts beyond it (SPEC §7.1 "fog counts").
    pub tell_max_dist: f64,
    /// A Trap is only allowed at a switch whose frog is in line of sight `T_react·v_hi` ahead,
    /// so its broken track can be read before the frog (R6; the user's R5 "see far enough
    /// ahead"). Other switches are placed regardless.
    pub frog_visible: bool,
    /// A frog comes no sooner than this after a hazard's end on the same path.
    pub hazard_switch_gap: f64,
    // ---- Side obstacles, blocks and chaining (SPEC §7.2, §7.3, R7) ----
    /// Chance that an eligible piece without a gap gets a side obstacle, scaled by `0.5 + ρ`.
    pub obstacle_chance: f64,
    /// Side obstacle length along the track: the minimum, and the maximum at `d = 0` / `d = 1`.
    pub obstacle_len_min: f64,
    pub obstacle_len_start: f64,
    pub obstacle_len_end: f64,
    /// `φ_dodge`: the roll about the far rail the dodge demands; lowered in 5° steps to
    /// `φ_dodge_min` where that pose is not holdable (SPEC §7.2). Keep it under the easy mode's
    /// `kin_phi_max` (30°) or a full lean cannot clear the beam there.
    pub phi_dodge: f64,
    pub phi_dodge_min: f64,
    /// `obstacle_margin`: the dodging cart clears the obstacle by this; `obstacle_min_depth`:
    /// the obstacle must reach this far into the resting cart or it is not placed.
    pub obstacle_margin: f64,
    pub obstacle_min_depth: f64,
    /// Heights (above the rail plane) between which an obstacle's band is drawn (a low band is
    /// a rock on the rail side that the lifted wheels fly over, a high one a beam the tub swings
    /// under), and the band's thickness range.
    pub obstacle_y_min: f64,
    pub obstacle_y_max: f64,
    pub obstacle_thickness_min: f64,
    pub obstacle_thickness_max: f64,
    /// A dodge is a steeper pose than a gap's and takes longer to set up: its tell must be in
    /// sight this much longer than `T_react(d)`.
    pub obstacle_extra_react: f64,
    /// Seconds before an obstacle (at `v_hi`) over which the player is already getting up
    /// onto two wheels: the tilt must be steady from there to past the obstacle (a bank ease
    /// under the approach rolled the bot over, seed 51).
    pub obstacle_approach: f64,
    /// Chaining (SPEC §7.3): from difficulty `chain_d_start` on, a placed gap or obstacle is
    /// followed, with a chance rising to `chain_chance_max` at `d = 1`, by another on the other
    /// side; the second starts `chain_flip_time(d)·v_hi` after the first ends (the time to come
    /// down and lift the other wheels), `chain_flip_start` → `chain_flip_end` seconds.
    pub chain_d_start: f64,
    pub chain_chance_max: f64,
    pub chain_flip_start: f64,
    pub chain_flip_end: f64,
    /// How a Trap's dead end is closed (R7): weights of a collapse (the rails run off into the
    /// rubble, R6), a buffer stop and a rockfall across the rails.
    pub ending_weights: [f64; 3],
    /// Where the mine opens up (R10): caverns, sky cuts and timbered stretches along the
    /// ridden arc length. The planner keeps switch nodes and side obstacles out of the open
    /// spans (user, 2026-12-16).
    pub space: crate::space::SpaceParams,
    /// The world's halls (R10.5), and whether the planner aims the track at them and keeps
    /// it clear of the others (then the caverns and sky cuts by arc length are off).
    pub world: crate::world::WorldParams,
    pub aim: bool,
    /// The test yard (`crate::yard`, W1b): the fixed lap of pieces instead of drawn ones, no
    /// switches, no hazards. Off in every seed's mine.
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
            pitch_base_gain: deg(0.8),
            pitch_base_dist: 250.0,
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
            switch_deadzone: 0.12,
            branch_len_min: 200.0,
            branch_len_max: 350.0,
            first_hazard_s: 300.0,
            hazard_spacing_start: 200.0,
            hazard_spacing_end: 90.0,
            gap_chance: 0.5,
            gap_len_min: 6.0,
            gap_len_start: 9.0,
            gap_len_end: 20.0,
            gap_phi: deg(15.0),
            gap_tell_lead: 8.0,
            gap_settle_time: 1.2,
            jump_weight: 0.09,
            jump_margin: 1.2,
            jump_gap_min: 4.0,
            jump_gap_max: 16.0,
            jump_v_min: 12.0,
            trap_len_min: 50.0,
            trap_len_max: 70.0,
            tell_max_dist: 150.0,
            frog_visible: true,
            hazard_switch_gap: 40.0,
            obstacle_chance: 0.45,
            obstacle_len_min: 3.0,
            obstacle_len_start: 6.0,
            obstacle_len_end: 10.0,
            phi_dodge: deg(25.0),
            phi_dodge_min: deg(10.0),
            obstacle_margin: 0.1,
            obstacle_min_depth: 0.15,
            obstacle_y_min: 0.08,
            obstacle_y_max: 1.25,
            obstacle_thickness_min: 0.16,
            obstacle_thickness_max: 0.34,
            obstacle_extra_react: 0.8,
            obstacle_approach: 1.5,
            chain_d_start: 0.25,
            chain_chance_max: 0.75,
            chain_flip_start: 1.8,
            chain_flip_end: 1.2,
            ending_weights: [0.4, 0.3, 0.3],
            space: crate::space::SpaceParams::default(),
            world: crate::world::WorldParams::default(),
            aim: false,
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

    /// The shortest a Trap may be: where the two branches of a switch have parted enough
    /// for the dead end to have a tunnel of its own. 10 m short of the fork piece's end the
    /// centrelines are 9.1 m apart at the least (37 switches of 40 seeds; 7.3 m at 15 m short,
    /// 12.8 m at the end), and two 3.25 m tunnels need 6.5 m plus a wall between them.
    pub fn trap_floor(&self) -> f64 {
        self.fork_len - 10.0
    }

    /// A Trap length as the planner can build it (see `trap_len_min`).
    pub fn trap_len_snapped(&self, len: f64) -> f64 {
        let len = len.max(self.trap_floor());
        if len < self.fork_len + 10.0 {
            len.min(self.fork_len)
        } else {
            len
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

    /// Minimum distance between hazard starts on a path at difficulty `d` (SPEC §7.5).
    pub fn hazard_spacing(&self, d: f64) -> f64 {
        self.hazard_spacing_start + (self.hazard_spacing_end - self.hazard_spacing_start) * d
    }

    /// Longest one-sided gap at difficulty `d` (SPEC §16 `gap_len`).
    pub fn obstacle_len_max(&self, d: f64) -> f64 {
        self.obstacle_len_start + (self.obstacle_len_end - self.obstacle_len_start) * d
    }

    /// Chance that a placed hazard is chained with a second one (SPEC §7.3): zero below
    /// `chain_d_start`, rising linearly to `chain_chance_max` at `d = 1`.
    pub fn chain_chance(&self, d: f64) -> f64 {
        if d <= self.chain_d_start {
            return 0.0;
        }
        self.chain_chance_max * (d - self.chain_d_start) / (1.0 - self.chain_d_start).max(1e-6)
    }

    /// Seconds between a chained pair: coming down from one pose and lifting the other wheels.
    pub fn chain_flip_time(&self, d: f64) -> f64 {
        self.chain_flip_start + (self.chain_flip_end - self.chain_flip_start) * d
    }

    pub fn gap_len_max(&self, d: f64) -> f64 {
        self.gap_len_start + (self.gap_len_end - self.gap_len_start) * d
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
    /// A full gap the slowest un-braked cart would not clear with the margin (or that a fast
    /// one lands inside).
    Gap,
    /// Too close to a hall without passing it properly (R10.5).
    HallClip,
    /// In the column of sky over an open hall (R10.5).
    Sky,
}

impl Reject {
    pub const ALL: [Reject; 12] = [
        Reject::Geometry,
        Reject::SpeedFloor,
        Reject::TooFast,
        Reject::LiftInTurn,
        Reject::FlightExits,
        Reject::Survivability,
        Reject::LineOfSight,
        Reject::Clearance,
        Reject::DeadEnd,
        Reject::Gap,
        Reject::HallClip,
        Reject::Sky,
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
            Reject::Gap => "full gap not clearable with the margin",
            Reject::HallClip => "clips a hall",
            Reject::Sky => "in the sky over an open hall",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanStats {
    pub segments: u64,
    pub candidates: u64,
    /// Indexed like [`Reject::ALL`].
    pub rejections: [u64; 12],
    /// Pieces committed from the fallback list (all checks passed, but not a drawn candidate).
    pub fallbacks: u64,
    /// Pieces committed without passing the checks. Must stay zero; the tests assert it.
    pub forced: u64,
    /// Pieces committed with the hall's keep-out waived ([`Planner::hall_swallows`]): every
    /// candidate and fallback was rejected with it, so the leaf had no other way on.
    pub hall_keep_waived: u64,
    /// Switches planned, and switch attempts that failed a check (no fork there).
    pub switches: u64,
    pub switch_rejects: u64,
    /// Switches resolved, and how many of those took the default (no lean past the deadzone).
    pub choices: u64,
    pub defaults: u64,
    /// Switches whose frog was not in sight `T_react` ahead, so no Trap was allowed there (R6).
    pub frog_hidden: u64,
    /// Hazards placed: one-sided gaps, full gaps (jumps) and dead ends; and one-sided gaps
    /// drawn but not placeable (no holdable side in sight).
    pub gaps: u64,
    pub jumps: u64,
    pub dead_ends: u64,
    pub gap_rejects: u64,
    /// Dead-end tails committed without passing every check (must stay zero, like `forced`).
    pub tail_forced: u64,
    /// Side obstacles placed, and drawn but not placeable (R7); chained pairs (SPEC §7.3) and
    /// chain requests that found no room; Trap endings that are a buffer stop / a rockfall.
    pub obstacles: u64,
    pub obstacle_rejects: u64,
    pub chains: u64,
    pub chain_misses: u64,
    pub buffer_stops: u64,
    pub rockfalls: u64,
    /// R10.5: proper passes through halls completed, targets picked and targets given up.
    pub hall_passes: u64,
    pub targets: u64,
    pub targets_dropped: u64,
    /// Exact approaches laid, and those a piece of which failed a check (the rest dropped).
    pub approaches: u64,
    pub approaches_broken: u64,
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
    flight_top: Option<FlightTop>,
    /// The escape probe from the end that was found clear (reserved after the commit).
    escape: Piece,
    /// Hazards the piece carries (a `Jump`'s full gap; a one-sided gap added after the checks).
    hazards: Vec<Hazard>,
    /// The pass through a hall under way at the piece's end (R10.5).
    pass: Option<Pass>,
}

/// What a candidate is drawn against.
#[derive(Clone, Copy, Debug)]
struct Ctx {
    d: f64,
    /// Metres into the run (the base descent follows it, not `d`).
    dist: f64,
    friction_scale: f64,
    pitch: f64,
    band: Band,
    prev: Option<Piece>,
    kind: BranchKind,
    rho: f64,
    /// Just past a frog the first turns bend away from the sibling branch (its yaw sign), so a
    /// branch never curls back into the other branch's stub. 0 = free.
    away: f64,
    /// May this piece carry a hazard (past `first_hazard_s`, the spacing since the last one,
    /// clear of the last frog, not on a Trap branch)?
    hazard_ok: bool,
    /// The same without the spacing rule: may a chained hazard (R7) go here?
    chain_ok: bool,
    /// R10.5 aiming: the turn the target wants (+1 left, -1 right, 0 free), the pitch to
    /// steer at instead of the base descent, and whether to keep to calm pieces (in a hall or
    /// on the last stretch before its mouth).
    aim_turn: f64,
    aim_pitch: Option<f64>,
    calm: bool,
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
    Diverged {
        frog_s: f64,
    },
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
    /// A Trap branch: the arc length where its rails end (`frog_s + trap_len`, R6), and its
    /// dead-end hazard record once the fork piece has been committed.
    trap_end: Option<f64>,
    trap_record: Option<Hazard>,
    /// Start and end of the last hazard on this path (spacing, and the switch gap).
    last_hazard_s: f64,
    last_hazard_end: f64,
    /// A chained hazard (SPEC §7.3) that did not fit on the piece of its partner: the next
    /// piece tries to place it (R7).
    chain: Option<ChainReq>,
    /// R10.5: the hall this end is heading for, the pass under way, where its last pass
    /// ended and through which hall.
    target: Option<Target>,
    pass: Option<Pass>,
    last_hall_s: f64,
    last_hall: Option<[i64; 3]>,
    /// The hall the other side of this leaf's last switch is heading for: two branches aimed
    /// at one mouth would run into each other, so a side branch picks another hall.
    shun: Option<[i64; 3]>,
    /// The exact approach to the target's mouth and through its room, the next piece first
    /// ([`aim::approach`]); empty while the pieces are drawn.
    route: Vec<Piece>,
    /// Where along the track `route`'s next piece starts: a switch laid meanwhile moves the
    /// open end on, and each of its branches solves its own approach.
    route_s: f64,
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
/// hazards: the cart's middle is half a cart short of a stop's face, or of where a boulder's
/// rails leave their line, when its front meets it.
fn lane_stops(
    sheet: &Sheet,
    base_s: f64,
    strand: usize,
    z0: f64,
    z1: f64,
) -> impl Iterator<Item = Hazard> + '_ {
    let half = super::section::CART_LENGTH * 0.5;
    let block = move |kind: BlockKind, z: f64| Hazard {
        kind: HazardKind::Block { kind },
        s0: base_s + z - half,
        s1: base_s + z - half,
        tell_s: base_s + z - half,
        see_from_s: base_s,
        t_react: 0.0,
        v_hi: 0.0,
        look: 0,
    };
    let closed = sheet.closed_on(strand, z0, z1).flat_map(move |stop| {
        let face = stop.stop_face().map(|z| block(BlockKind::BufferStop, z));
        let rock = stop
            .boulder()
            .map(|(boulder, z)| block(BlockKind::Boulder(boulder), z));
        face.into_iter().chain(rock)
    });
    let passed = sheet.in_way_on(strand, z0, z1).filter_map(move |w| {
        let (s0, s1) = (base_s + w.z0, base_s + w.z1);
        let (kind, tell_s, look) = match w.thing {
            Thing::Gap { side, ends, timber } => (
                HazardKind::OneSidedGap { side },
                s0 - LANE_GAP_TELL,
                Hazard::gap_look(ends, timber),
            ),
            Thing::Rocks { side, fallen } => {
                let phi = LANE_ROCKS_PHI.to_radians();
                let (y_lo, y_hi) = LANE_ROCKS_Y;
                let inner = super::section::obstacle_inner(
                    side.x_sign(),
                    crate::timber::GAUGE_HALF,
                    phi,
                    OBSTACLE_PHI_SLACK,
                    y_lo,
                    y_hi,
                    0.1,
                    0.15,
                )?;
                (
                    HazardKind::SideObstacle {
                        side,
                        inner,
                        y_lo,
                        y_hi,
                        phi,
                    },
                    s0,
                    fallen.map_or(0, |f| f as u8 + 1),
                )
            }
        };
        Some(Hazard {
            kind,
            s0,
            s1,
            tell_s,
            see_from_s: base_s,
            t_react: 0.0,
            v_hi: 0.0,
            look,
        })
    });
    let mut all: Vec<Hazard> = closed.chain(passed).collect();
    all.sort_by(|a, b| a.s0.total_cmp(&b.s0));
    all.into_iter()
}

/// On a lane of a sheet: how far before a missing rail its ties begin to go missing, the roll
/// rocks on one side ask for (degrees), and from and to what height over the rails they kill
/// (the planner's own are `gap_tell_lead`, `phi_dodge` and the low side obstacle's).
const LANE_GAP_TELL: f64 = 8.0;
const LANE_ROCKS_PHI: f64 = 25.0;
const LANE_ROCKS_Y: (f64, f64) = (0.0, 0.28);

impl Leaf {
    /// Waiting at a choice until an earlier one is made.
    fn held(&self) -> bool {
        self.open >= WALK_OPEN_MAX
            && (self.walk.as_ref().is_some_and(|w| w.ways.len() > 1)
                || (self.turn.is_some()
                    && crate::yard::switch(self.index.saturating_sub(1)).is_some()))
    }
}

/// The second half of a chained pair (SPEC §7.3, R7): what to place, on which side, and no
/// earlier than `s_min` (the first hazard's end plus the flip time).
#[derive(Clone, Copy, Debug, PartialEq)]
struct ChainReq {
    want: ChainWant,
    side: Side,
    s_min: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum ChainWant {
    Gap,
    Obstacle,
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
    /// The hall's keep-out is off for this evaluation (the second pass of `next_segment`).
    waive_hall_keep: bool,
    pub stats: PlanStats,
    /// The open-span layout (R10), a pure function of the seed and `params.space`.
    space: crate::space::SpaceLayout,
    /// The world's halls (R10.5) and those near the leaf being extended.
    world: World,
    near_halls: Vec<Hall>,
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
/// With a target hall, this many of a piece's first draws are tried best aim first (R10.5).
const AIM_DRAWS: usize = 10;

/// A hall keeps this far clear of track the cart may still be near when the hall is planned
/// (see [`Planner::hall_swallows`]): beside its wall, metres, and under its floor and over
/// its crown.
pub const HALL_KEEP: f64 = 12.0;
pub const HALL_KEEP_UPRIGHT: f64 = 8.0;
/// The track that counts: from this far before the hall's sample by arc length (the cart is
/// at most 550 m before a piece when it is planned and keeps 120 m of rock behind it) up to
/// this far before the hall's start (its own approach, 250 m or more ahead of the cart).
pub const HALL_KEEP_BEHIND: f64 = 700.0;
pub const HALL_KEEP_LEAD: f64 = 100.0;
/// A helix keeps this far, by arc length, from every sky cut (its mouths ease over 30 m).
pub const HELIX_SKY_KEEP: f64 = 60.0;
/// A one-sided gap's two-wheel pose must also be holdable this much shallower and steeper
/// than `gap_phi` (radians): the player's wobble room.
const GAP_PHI_SLACK_DOWN: f64 = 8.0 * std::f64::consts::PI / 180.0;
const GAP_PHI_SLACK_UP: f64 = 15.0 * std::f64::consts::PI / 180.0;
/// The effective gravity's tilt may swing at most this much (radians) from 8 m before a
/// one-sided gap to 4 m after it, at either end of the band.
const GAP_TILT_SWING: f64 = 6.0 * std::f64::consts::PI / 180.0;
/// Candidate purposes.
const PURPOSE_ROOT: u64 = fnv1a("root");
const PURPOSE_CANDIDATE: u64 = fnv1a("candidate");
const PURPOSE_NODE: u64 = fnv1a("node");
const PURPOSE_SWITCH: u64 = fnv1a("switch");
const PURPOSE_KIND: u64 = fnv1a("branch kind");
const PURPOSE_SHAPE: u64 = fnv1a("switch shape");
const PURPOSE_RESERVE: u64 = fnv1a("reserve");
const PURPOSE_HAZARD: u64 = fnv1a("hazard");
const PURPOSE_TRAP: u64 = fnv1a("trap");
const PURPOSE_ENDING: u64 = fnv1a("trap ending");
/// A side obstacle must also be holdable this much steeper than its `phi` (the player's room
/// above the dodge angle; below it the beam is hit anyway).
pub const OBSTACLE_PHI_SLACK: f64 = 15.0 * std::f64::consts::PI / 180.0;
/// Where a Trap's buffer stop's face sits before the end of its rails, and where a rockfall's
/// first boulder sits before the collapsed end, metres.
pub const BUFFER_STOP_BACK: f64 = 1.5;
/// Side obstacles are drawn low (a rock, below `OBSTACLE_LOW_TOP`) with this chance, else high
/// (a beam, above `OBSTACLE_HIGH_BOTTOM`).
const OBSTACLE_LOW_CHANCE: f64 = 0.35;
/// A curve for the hazard-side rule: lateral curvature tighter than this radius anywhere
/// across a two-wheel hazard's lead-in and run puts the beam on the outer wall only and takes
/// the outer rail of a one-sided gap (user, 2026-12-17: "the obstacles should never force you
/// to lean the opposite way you'd lean through a turn"; the 2026-12-16 rule had it on the
/// inner side, which made the lean away from the turn).
pub const OBSTACLE_CURVE_RADIUS: f64 = 400.0;

/// The inner side of the curve over `samples[from..to]` for the hazard-side rule:
/// `Some(None)` on a straight (no lateral curvature tighter than [`OBSTACLE_CURVE_RADIUS`]),
/// `Some(Some(side))` when every tight bend turns the same way, `None` when they differ.
pub fn curve_inner_side(samples: &[Sample], from: usize, to: usize) -> Option<Option<Side>> {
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
const OBSTACLE_LOW_TOP: f64 = 0.34;
const OBSTACLE_HIGH_BOTTOM: f64 = 0.78;
pub const ROCKFALL_BACK: f64 = 6.0;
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
            trap_end: None,
            trap_record: None,
            last_hazard_s: f64::NEG_INFINITY,
            last_hazard_end: f64::NEG_INFINITY,
            chain: None,
            target: None,
            pass: None,
            last_hall_s: 0.0,
            last_hall: None,
            shun: None,
            route: Vec::new(),
            route_s: 0.0,
            walk: None,
            turn: None,
        };
        let mut space = params.space;
        if params.aim {
            space.open = false;
        }
        Self {
            seed,
            params,
            model,
            hash: ClearanceHash::new(params.clearance),
            leaves: vec![root],
            paths: HashMap::new(),
            last_entered: None,
            waive_hall_keep: false,
            stats: PlanStats::default(),
            space: crate::space::SpaceLayout::new(seed, space),
            world: World::new(seed, params.world),
            near_halls: Vec::new(),
        }
    }

    /// The open-span layout this planner keeps its switches and side obstacles out of.
    pub fn space(&self) -> &crate::space::SpaceLayout {
        &self.space
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The world whose halls this planner aims at.
    pub fn world(&self) -> &World {
        &self.world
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
                .filter(|(_, l)| !l.dead && !l.held() && l.cursor.s < goal)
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
        if self.leaves[idx].walk.is_some() {
            self.extend_walk(idx, track, added);
            return;
        }
        if self.params.yard {
            // The test yard: the next piece of its fixed lap, never rejected.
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
            // (Where the cart flies, the rails left out and the room over it come from the
            // checks.)
            let flown = piece
                .is_airtime()
                .then(|| self.evaluate_full(leaf, &piece, &ctx, false, false));
            let ev = match flown {
                Some(Ok(ev)) => ev,
                _ => self.evaluate_unchecked(leaf, &piece, &ctx),
            };
            let base = leaf_before;
            let mut seg = self.commit(idx, id, piece, ev, false, None);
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
            return;
        }
        if self.params.aim {
            self.retarget(idx);
        }
        if let Some(end) = self.leaves[idx].trap_end {
            // A Trap branch (R6): the rails end `trap_len` past the frog. The fork piece is
            // followed by one tail piece cut from the leaf's clear escape probe, then the leaf
            // is dead and never extended again.
            if end - self.leaves[idx].cursor.s > 1.0 {
                let seg = self.dead_end_tail(idx, end);
                added.push(seg.id);
                track.push(seg);
            }
            self.leaves[idx].dead = true;
            return;
        }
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
        assert_eq!(self.leaves.len(), 1);
        for piece in run_up {
            self.lay_here(0, piece, track);
        }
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

    /// One piece after a leaf, unchecked.
    fn lay_here(&mut self, idx: usize, piece: &Piece, track: &mut Track) -> SegmentId {
        let ctx = self.ctx(&self.leaves[idx]);
        let ev = self.evaluate_unchecked(&self.leaves[idx], piece, &ctx);
        let id = child_id(self.leaves[idx].id, CHILD_NEXT);
        let seg = self.commit(idx, id, *piece, ev, false, None);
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
            let mut seg = self.commit(at, ids[i], piece, ev, false, None);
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
            lineage.push((id, frog_s));
            leaf.lineage = Arc::new(lineage);
            leaf.open += 1;
            leaf.last_frog_s = frog_s;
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
                kind: BranchKind::Trunk,
                default: *route == ways.default,
            };
            let seg = self.commit(at, id.0, pieces[0], ev, false, Some(branch));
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
        let mut seg = self.commit(at, id, piece, ev, false, None);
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
                lineage.push((id, frog_s));
                leaf.lineage = Arc::new(lineage);
                leaf.open += 1;
                leaf.last_frog_s = frog_s;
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
                    kind: BranchKind::Trunk,
                    default: *route == default_route,
                }
            });
            let mut seg = self.commit(at, id.0, piece, ev, false, branch);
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

    /// R10.5: list the halls near leaf `idx` for the checks of its next piece, give up a target
    /// it can no longer reach and pick one when it has none.
    fn retarget(&mut self, idx: usize) {
        let leaf = &self.leaves[idx];
        let (pos, yaw) = (leaf.cursor.pos, leaf.cursor.yaw);
        self.near_halls = self.world.halls_in(
            pos - DVec3::new(450.0, 250.0, 450.0),
            pos + DVec3::new(450.0, 120.0, 450.0),
        );
        if leaf.trap_end.is_some() || leaf.dead {
            return;
        }
        let mut target = leaf.target;
        if let Some(t) = target {
            if leaf.pass.is_none() && leaf.route.is_empty() && !aim::reachable(&t, pos, yaw) {
                if std::env::var("MINECART_DEBUG_AIM").is_ok() {
                    eprintln!(
                        "s {:.0}: gave up {:?}: {}",
                        leaf.cursor.s,
                        t.cell,
                        aim::describe(&t, pos, yaw)
                    );
                }
                target = None;
                self.stats.targets_dropped += 1;
            }
        }
        if target.is_none() && leaf.pass.is_none() {
            let (lo, hi) = aim::target_box(pos);
            let halls = self.world.halls_in(lo, hi);
            let since = leaf.cursor.s - leaf.last_hall_s;
            target = aim::pick_target(
                &halls,
                pos,
                yaw,
                since,
                [leaf.last_hall, leaf.shun],
                // The run starts as plain tunnel: no hall in its first 600 m (DECISIONS).
                if leaf.last_hall.is_none() {
                    aim::FIRST_HALL
                } else {
                    0.0
                },
            );
            if let Some(t) = target {
                self.stats.targets += 1;
                if std::env::var("MINECART_DEBUG_AIM").is_ok() {
                    eprintln!(
                        "s {:.0}: picked {:?}: {}",
                        leaf.cursor.s,
                        t.cell,
                        aim::describe(&t, pos, yaw)
                    );
                }
            }
        }
        self.leaves[idx].target = target;
    }

    /// R10.5, with aiming on: is every hall near the leaf being extended further than `dist`
    /// from `pos` (open halls only with `open_only`)?
    fn halls_beyond(&self, pos: DVec3, dist: f64, open_only: bool) -> bool {
        let sky = self.world.params.sky_column;
        self.near_halls
            .iter()
            .filter(|h| !open_only || h.kind == HallKind::Open)
            .all(|h| h.sd_box(pos, sky) > dist)
    }

    /// R10.5: does an exact approach keep the hall rules over its whole length? It passes its
    /// target hall and no other, and ends in rock with the pass done. Checked before its first
    /// piece is laid: a piece of it needs no way on of its own, so a run that broke at a later
    /// piece could leave the track where no piece is allowed.
    fn approach_clear(&self, start: TurtleState, route: &[Piece], t: &Target) -> bool {
        let mut runs = Vec::with_capacity(route.len());
        let mut state = start;
        let (mut lo, mut hi) = (start.pos, start.pos);
        for piece in route {
            let (samples, end) = Turtle::integrate(state, piece);
            for smp in samples.iter().step_by(8) {
                lo = lo.min(smp.frame.pos);
                hi = hi.max(smp.frame.pos);
            }
            lo = lo.min(end.pos);
            hi = hi.max(end.pos);
            runs.push(samples);
            state = end;
        }
        let sky = self.world.params.sky_column;
        let halls = self.world.halls_in(
            lo - DVec3::new(160.0, sky + 60.0, 160.0),
            hi + DVec3::new(160.0, 60.0, 160.0),
        );
        let mut pass = None;
        let mut passed = false;
        for samples in &runs {
            match aim::check_halls(&self.world, &halls, pass, samples, false) {
                Ok(next) => {
                    if next.is_some_and(|p: Pass| p.cell != t.cell) {
                        return false;
                    }
                    passed |= pass.is_some() && next.is_none();
                    pass = next;
                }
                Err(_) => return false,
            }
        }
        passed && pass.is_none()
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
            && leaf.trap_end.is_none()
            && leaf.open < p.max_open_switches
            && leaf.cursor.s >= p.first_switch_s
            && leaf.cursor.s - leaf.last_frog_s >= p.switch_spacing_min
            && leaf.cursor.s - leaf.last_hazard_end >= p.hazard_switch_gap
            && leaf.cursor.bank.abs() < 1e-9
            && self.space.allows_switch(leaf.cursor.s)
            && (!p.aim || self.switch_room(leaf))
    }

    /// R10.5: is there room for a switch at this open end? Its branches need rock to part in:
    /// no open hall over the stubs, no hall of any kind within [`aim::SWITCH_KEEP`], and the
    /// target's mouth still [`aim::SWITCH_BEFORE_MOUTH`] off (a side branch squeezed between
    /// its sibling and a hall has no legal piece).
    fn switch_room(&self, leaf: &Leaf) -> bool {
        let pos = leaf.cursor.pos;
        self.halls_beyond(pos, self.params.stub_len + 30.0, true)
            && self.halls_beyond(pos, aim::SWITCH_KEEP, false)
            && leaf.target.is_none_or(|t| {
                let to = t.mouth - pos;
                to.x.hypot(to.z) > aim::SWITCH_BEFORE_MOUTH
            })
    }

    /// The dead-end tail of a Trap branch (R6): the leaf's clear escape probe, shortened to
    /// end at `end`, checked like any piece except that it needs no escape of its own. It ends
    /// in a `DeadEnd` node and carries the branch's dead-end hazard record (the tell runs from
    /// the frog, where the fork piece carries the same record).
    fn dead_end_tail(&mut self, idx: usize, end: f64) -> Segment {
        let id = child_id(self.leaves[idx].id, CHILD_NEXT);
        let ctx = self.ctx(&self.leaves[idx]);
        let len = (end - self.leaves[idx].cursor.s).max(1.0);
        let shorten = |probe: Piece| match probe {
            Piece::Arc { radius, angle, .. } => Piece::Arc {
                radius,
                angle: angle.signum() * ((len - super::piece::EASE_LEN) / radius).max(0.02),
                bank_in: 0.0,
            },
            _ => Piece::Straight { len },
        };
        let deg = f64::to_radians;
        let candidates = [
            shorten(self.leaves[idx].escape),
            Piece::Straight { len },
            shorten(Piece::Arc {
                radius: PROBE_RADIUS,
                angle: deg(55.0),
                bank_in: 0.0,
            }),
            shorten(Piece::Arc {
                radius: PROBE_RADIUS,
                angle: -deg(55.0),
                bank_in: 0.0,
            }),
        ];
        let mut chosen = None;
        for piece in candidates {
            if let Ok(ev) = self.evaluate_with(&self.leaves[idx], &piece, &ctx, false) {
                chosen = Some((piece, ev));
                break;
            }
        }
        let (piece, mut ev) = chosen.unwrap_or_else(|| {
            self.stats.tail_forced += 1;
            let piece = Piece::Straight { len };
            (
                piece,
                self.evaluate_unchecked(&self.leaves[idx], &piece, &ctx),
            )
        });
        if let Some(hz) = self.leaves[idx].trap_hazard() {
            ev.hazards.push(hz);
            let (end_s, first_s) = (ev.end.s, ev.samples[0].s);
            if let Some(block) = self.ending_block(id, end_s, first_s, hz) {
                ev.hazards.push(block);
            }
        }
        let mut seg = self.commit(idx, id, piece, ev, false, None);
        seg.end_node.kind = NodeKind::DeadEnd;
        self.stats.dead_ends += 1;
        seg
    }

    /// How a dead end at `end_s` is closed (R7): a collapse (R6: the rails run off into the
    /// rubble; `None`), a buffer stop at the end of the rails, or a rockfall across them a few
    /// metres before. The block derails the cart where its front meets it. `id` seeds the
    /// draw; `hz` is the branch's dead-end record, whose tell the block shares.
    fn ending_block(&mut self, id: u64, end_s: f64, first_s: f64, hz: Hazard) -> Option<Hazard> {
        let mut erng = Rng::new(self.seed, id, PURPOSE_ENDING);
        let (kind, back) = match erng.pick_weighted(&self.params.ending_weights) {
            0 => return None,
            1 => (BlockKind::BufferStop, BUFFER_STOP_BACK),
            _ => (BlockKind::Rockfall, ROCKFALL_BACK),
        };
        let at = end_s - back - super::section::CART_LENGTH * 0.5;
        if at <= first_s + 1.0 {
            return None;
        }
        match kind {
            BlockKind::BufferStop => self.stats.buffer_stops += 1,
            BlockKind::Rockfall | BlockKind::Boulder(_) => self.stats.rockfalls += 1,
        }
        Some(Hazard {
            kind: HazardKind::Block { kind },
            s0: at,
            s1: at,
            tell_s: hz.tell_s,
            see_from_s: hz.see_from_s,
            t_react: hz.t_react,
            v_hi: hz.v_hi,
            look: 0,
        })
    }

    /// A short Trap (`trap_len` up to `fork_len`): the committed fork piece `seg` of leaf
    /// `idx` is cut at `end`, where the rails stop, and closes there like a dead-end tail;
    /// the leaf is dead.
    fn close_fork_piece(&mut self, idx: usize, seg: &mut Segment, end: f64) {
        if seg.truncate_at(end) {
            self.hash.remove_segment(seg.id);
            self.hash.insert_segment(seg, HASH_STRIDE);
        }
        seg.end_node.kind = NodeKind::DeadEnd;
        if let Some(hz) = self.leaves[idx].trap_hazard() {
            let (end_s, first_s) = (seg.s_end(), seg.s_start());
            let id = child_id(seg.id.0, CHILD_NEXT);
            if let Some(block) = self.ending_block(id, end_s, first_s, hz) {
                seg.hazards.push(block);
            }
        }
        self.stats.dead_ends += 1;
        self.leaves[idx].dead = true;
    }

    /// Plan straight to `s_goal` regardless of entry events, walking the path like a cart would:
    /// every segment entry plans to the horizon and every frog is resolved by a neutral lean
    /// (the switch's default route), except that a Trap default is leaned away from (a neutral
    /// cart would die there, R6; see [`Self::safe_lean`]). Tests and the `plan` example.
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
    /// step so the rock can be meshed that far, without changing the mine: the goal is capped
    /// at what the horizon rule would have produced by the time the cart reaches the first
    /// unresolved frog (its trunk's end plus the horizon, which is what entering the trunk
    /// extends every leaf to). Extending past that while the switch is still open would let
    /// the leaves draw their next switches under a different open count and spacing, and the
    /// mine would differ from the one a plain horizon walk produces (tested).
    pub fn extend_ahead(&mut self, track: &mut Track, s_goal: f64) -> Vec<SegmentId> {
        let cap = track
            .next_switch()
            .and_then(|sw| track.segment_by_id(sw.trunk))
            .map(|trunk| trunk.s_end() + self.params.horizon(trunk.info.band_end.hi));
        let goal = cap.map_or(s_goal, |c| s_goal.min(c));
        self.extend_to(track, goal)
    }

    pub fn plan_to(&mut self, track: &mut Track, s_goal: f64) -> Vec<SegmentId> {
        let dz = self.params.switch_deadzone;
        self.plan_to_with(track, s_goal, |sw, track| {
            Self::safe_lean_from(
                sw,
                |id| {
                    track
                        .segment_by_id(id)
                        .and_then(|seg| seg.branch)
                        .map(|b| b.kind)
                },
                dz,
            )
        })
    }

    /// The lean a cautious neutral cart arrives at a frog with: zero (the default route) unless
    /// the default is a Trap, in which case a lean past the deadzone toward the nearest
    /// non-Trap route (preferring Safe). `kind_of` gives a branch's kind by its first segment.
    pub fn safe_lean(&self, track: &Track, sw: &Switch) -> f64 {
        Self::safe_lean_from(
            sw,
            |id| {
                track
                    .segment_by_id(id)
                    .and_then(|seg| seg.branch)
                    .map(|b| b.kind)
            },
            self.params.switch_deadzone,
        )
    }

    fn safe_lean_from(
        sw: &Switch,
        kind_of: impl Fn(SegmentId) -> Option<BranchKind>,
        deadzone: f64,
    ) -> f64 {
        let default_kind = sw.branch(sw.default_route).and_then(&kind_of);
        if default_kind != Some(BranchKind::Trap) {
            return 0.0;
        }
        let rank = |k: Option<BranchKind>| match k {
            Some(BranchKind::Safe) => 0,
            Some(BranchKind::Trunk) | Some(BranchKind::Fast) => 1,
            Some(BranchKind::Rich) => 2,
            Some(BranchKind::Trap) | None => 9,
        };
        let best = sw
            .routes()
            .filter(|(r, _)| *r != sw.default_route)
            .min_by_key(|(_, id)| rank(kind_of(*id)))
            .map(|(r, _)| r);
        match best {
            // Lean past the deadzone toward the route (positive = right; `Route::sign` is +1
            // for left). A straight route cannot be leaned toward: it is never non-default
            // unless the switch is a three-way, where the straight is the default anyway.
            Some(Route::Left) => -(deadzone + 0.35),
            Some(Route::Right) => deadzone + 0.35,
            _ => 0.0,
        }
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
        let (mut aim_turn, mut aim_pitch, mut calm) = (0.0, None, false);
        if self.params.aim {
            if leaf.pass.is_some() {
                // Through a hall: calm pieces on a gentle fall; the height rules do the rest.
                aim_pitch = Some(-1.5 * aim::HALL_FALL_MIN);
                calm = true;
            } else if let Some(t) = leaf.target {
                let (turn, pitch) = aim::steer(&t, leaf.cursor.pos, leaf.cursor.yaw);
                aim_turn = turn;
                aim_pitch = Some(pitch);
            }
        }
        Ctx {
            d,
            dist,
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
            hazard_ok: leaf.trap_end.is_none()
                && leaf.cursor.s >= self.params.first_hazard_s
                && leaf.cursor.s - leaf.last_hazard_s >= self.params.hazard_spacing(d)
                && leaf.cursor.s - leaf.last_frog_s >= self.params.switch_sep_len + 10.0,
            chain_ok: leaf.trap_end.is_none()
                && leaf.cursor.s - leaf.last_frog_s >= self.params.switch_sep_len + 10.0,
            aim_turn,
            aim_pitch,
            calm,
        }
    }

    /// Draw candidates until one passes; fall back to a fixed list, and as a last resort force
    /// a short straight (counted, never expected). Where every candidate and fallback fails
    /// with the hall's keep-out, it is waived: a hall over recent track is better than a
    /// forced piece through rock or another tunnel.
    fn next_segment(&mut self, idx: usize) -> Segment {
        if let Some(seg) = self.next_checked(idx) {
            return seg;
        }
        self.waive_hall_keep = true;
        let waived = self.next_checked(idx);
        self.waive_hall_keep = false;
        if let Some(seg) = waived {
            self.stats.hall_keep_waived += 1;
            return seg;
        }
        self.next_forced(idx)
    }

    /// The first drawn candidate, else the first fallback, that passes every check.
    fn next_checked(&mut self, idx: usize) -> Option<Segment> {
        let id = child_id(self.leaves[idx].id, CHILD_NEXT);
        let ctx = self.ctx(&self.leaves[idx]);
        let debug = std::env::var("MINECART_DEBUG_FORCED").is_ok();
        let mut why: Vec<String> = Vec::new();
        // R10.5: the exact approach to the target's mouth, laid when one exists from here
        // and followed piece by piece while every piece passes the checks.
        if self.params.aim {
            if (self.leaves[idx].cursor.s - self.leaves[idx].route_s).abs() > 1e-6 {
                self.leaves[idx].route.clear();
            }
            let leaf = &self.leaves[idx];
            if let (true, Some(t), None) = (leaf.route.is_empty(), leaf.target, leaf.pass) {
                let to = t.mouth - leaf.cursor.pos;
                if to.x.hypot(to.z) < aim::FINAL && leaf.cursor.bank.abs() < 1e-9 {
                    let v = leaf.band.hi + 4.0;
                    let lean = (0.6 * self.params.theta_curve_max).tan();
                    let radius = (v * v / (self.model.gravity * lean)).clamp(45.0, 160.0);
                    let start = leaf.cursor;
                    let route = [true, false].into_iter().find_map(|woven| {
                        aim::approach(start, &t, radius, woven)
                            .filter(|route| self.approach_clear(start, route, &t))
                    });
                    if let Some(route) = route {
                        self.leaves[idx].route = route;
                        self.leaves[idx].route_s = start.s;
                        self.stats.approaches += 1;
                    }
                }
            }
            if let Some(piece) = self.leaves[idx].route.first().copied() {
                // The last piece of an approach needs a way on like any other.
                let last = self.leaves[idx].route.len() == 1;
                match self.evaluate_full(&self.leaves[idx], &piece, &ctx, last, false) {
                    Ok(ev) => {
                        self.leaves[idx].route.remove(0);
                        self.leaves[idx].route_s = ev.end.s;
                        return Some(self.commit(idx, id, piece, ev, false, None));
                    }
                    Err(r) => {
                        self.stats.rejections[r as usize] += 1;
                        self.stats.approaches_broken += 1;
                        if std::env::var("MINECART_DEBUG_AIM").is_ok() {
                            eprintln!(
                                "s {:.0}: approach broken at {:?}: {}",
                                self.leaves[idx].cursor.s,
                                piece,
                                r.name()
                            );
                        }
                        self.leaves[idx].route.clear();
                    }
                }
            }
        }
        // R10.5: with a target, the first few draws are tried best aim first.
        let mut order: Vec<usize> = (0..self.params.max_candidates).collect();
        if let Some(t) = self.leaves[idx].target.filter(|_| self.params.aim) {
            let n = AIM_DRAWS.min(order.len());
            let mut scored: Vec<(f64, usize)> = (0..n)
                .map(|k| {
                    let mut rng = Rng::new(self.seed, id, child_id(PURPOSE_CANDIDATE, k as u64));
                    let piece = self.draw_candidate(&mut rng, &ctx, k);
                    let (_, end) = Turtle::integrate(self.leaves[idx].cursor, &piece);
                    (aim::aim_score(&t, &end), k)
                })
                .collect();
            scored.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            for (slot, (_, k)) in scored.into_iter().enumerate() {
                order[slot] = k;
            }
        }
        for k in order {
            let mut rng = Rng::new(self.seed, id, child_id(PURPOSE_CANDIDATE, k as u64));
            let piece = self.draw_candidate(&mut rng, &ctx, k);
            self.stats.candidates += 1;
            match self.evaluate(&self.leaves[idx], &piece, &ctx) {
                Ok(mut ev) => {
                    let leaf = self.leaves[idx].clone();
                    let chain = self.try_hazards(&leaf, id, &piece, &mut ev, &ctx);
                    self.leaves[idx].chain = chain;
                    return Some(self.commit(idx, id, piece, ev, false, None));
                }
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
        // R10.5: beside a hall the fixed fallbacks may all clip it. The leaf's own escape
        // probe was found clear of the track and of the halls when its last piece was laid;
        // it and gentler turns come last.
        let beside_hall: Vec<Piece> = if self.params.aim {
            let arc = |radius: f64, angle: f64| Piece::Arc {
                radius,
                angle: deg(angle),
                bank_in: 0.0,
            };
            vec![
                self.leaves[idx].escape,
                arc(60.0, 30.0),
                arc(60.0, -30.0),
                arc(45.0, 45.0),
                arc(45.0, -45.0),
                Piece::Straight { len: 25.0 },
            ]
        } else {
            Vec::new()
        };
        for piece in fallbacks.into_iter().chain(beside_hall) {
            match self.evaluate(&self.leaves[idx], &piece, &ctx) {
                Ok(ev) => {
                    self.stats.fallbacks += 1;
                    return Some(self.commit(idx, id, piece, ev, false, None));
                }
                Err(r) => {
                    if debug {
                        why.push(format!("fallback {:?}: {}", piece, r.name()));
                    }
                }
            }
        }
        if debug {
            for w in &why {
                eprintln!("  {w}");
            }
        }
        None
    }

    /// The last resort: a short straight, unchecked.
    fn next_forced(&mut self, idx: usize) -> Segment {
        let id = child_id(self.leaves[idx].id, CHILD_NEXT);
        let ctx = self.ctx(&self.leaves[idx]);
        let piece = Piece::Straight { len: 30.0 };
        let ev = self.evaluate_unchecked(&self.leaves[idx], &piece, &ctx);
        if std::env::var("MINECART_DEBUG_FORCED").is_ok() {
            let leaf = &self.leaves[idx];
            if self.params.aim {
                let c = self.leaves[idx].cursor;
                eprintln!(
                    "  at {:.0?} yaw {:.0} pitch {:.1} pass {:?}",
                    c.pos,
                    c.yaw.to_degrees(),
                    c.pitch.to_degrees(),
                    self.leaves[idx].pass.map(|p| (p.cell, p.inside, p.band))
                );
                for h in &self.near_halls {
                    let q = h.local(c.pos);
                    if h.sd_box(c.pos, self.world.params.sky_column) < 120.0 {
                        eprintln!(
                            "  hall {:?} {:?} half {:.0}x{:.0} height {:.0}: local {:.0?}, sd {:.0}",
                            h.cell,
                            h.kind,
                            h.half_len,
                            h.half_width,
                            h.height,
                            q,
                            h.sd_box(c.pos, self.world.params.sky_column)
                        );
                    }
                }
            }
            eprintln!(
                "forced at s = {:.0} (kind {:?}, open {}, lineage depth {}): every candidate failed",
                leaf.cursor.s,
                ctx.kind,
                leaf.open,
                leaf.lineage.len()
            );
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
                if let Some(c) =
                    self.hash
                        .conflict_with(smp.frame.pos, self.params.clearance, exempt)
                {
                    let reserved = self
                        .leaves
                        .iter()
                        .position(|l| Self::reserve_id(l) == c.seg);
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
        // A Trap's tell is the broken track from the frog on (SPEC §5.4), so a Trap is only
        // allowed where the frog is in sight `T_react·v_hi` ahead (§7.1, R6). Other switches
        // are placed regardless: the choice there is not life or death.
        let t_react = p.t_react(ctx.d);
        let see_dist = t_react * ctx.band.hi;
        let frog_in_sight = !p.frog_visible || {
            let frog_sample = self.leaves[idx].recent.back().copied();
            see_dist <= p.tell_max_dist
                && frog_sample
                    .is_some_and(|fs| self.start_visible(&self.leaves[idx], &fs, see_dist))
        };
        if !frog_in_sight {
            self.stats.frog_hidden += 1;
        }
        // The shape and the default route (straight when there is one, drawn for a wye).
        let mut srng = Rng::new(self.seed, trunk_id, PURPOSE_SHAPE);
        let pick_side = |r: &mut Rng| {
            if r.chance(0.5) {
                Side::Left
            } else {
                Side::Right
            }
        };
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
        // Branch kinds (at most one Trap), richness and how long each kind lasts; a Trap's
        // rails end `trap_len` past the frog (R6).
        let mut rng = Rng::new(self.seed, trunk_id, PURPOSE_KIND);
        let mut trng = Rng::new(self.seed, trunk_id, PURPOSE_TRAP);
        let mut kinds = Vec::with_capacity(routes.len());
        // No Trap on the inside of the curve the trunk arrives on: the lean that balanced that
        // curve lags the easing by a fraction of a second (the weight-shift spring), so right
        // at the frog the lean past balance points briefly to the inside, and that must not
        // read as choosing a Trap (R6 fairness bot, seed 17: a curve's lag picked the Trap).
        let inside = self.leaves[idx].prev_piece.and_then(final_turn_sign);
        let mut trap_taken = !frog_in_sight;
        for route in &routes {
            let toward_inside = matches!(
                (inside, route),
                (Some(x), Route::Left) if x > 0.0
            ) || matches!((inside, route), (Some(x), Route::Right) if x < 0.0);
            let mut kind = draw_kind(&mut rng, ctx.d, !trap_taken && !toward_inside);
            let mut trap_len = p.trap_len_snapped(trng.range(p.trap_len_min, p.trap_len_max));
            // A Trap's rails never end in a hall (user, 2026-12-18): the drawn length, else
            // the shortest or the longest allowed, else the branch is drawn again without a
            // Trap (the switch stays).
            if kind == BranchKind::Trap {
                let lens = [
                    trap_len,
                    p.trap_len_snapped(p.trap_len_min),
                    p.trap_len_snapped(p.trap_len_max),
                ];
                match lens.into_iter().find(|l| {
                    self.space.allows_dead_end(frog_s + l)
                        && (!p.aim
                            || (self.leaves[idx].pass.is_none()
                                && self.halls_beyond(
                                    self.leaves[idx].cursor.pos,
                                    l + aim::DEAD_END_KEEP,
                                    false,
                                )))
                }) {
                    Some(l) => trap_len = l,
                    None => kind = draw_kind(&mut rng, ctx.d, false),
                }
            }
            trap_taken |= kind == BranchKind::Trap;
            let rho = rho_for(&mut rng, kind);
            let len = rng.range(p.branch_len_min, p.branch_len_max);
            kinds.push((kind, rho, len, trap_len));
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
        let make_leaf =
            |id: SegmentId, route: Route, kind: BranchKind, rho: f64, len: f64, trap_len: f64| {
                let mut lineage = (*base.lineage).clone();
                lineage.push((id, frog_s));
                let side = route != default_route;
                Leaf {
                    target: base.target.filter(|_| !side),
                    shun: if side {
                        base.target.map(|t| t.cell)
                    } else {
                        base.shun
                    },
                    route: Vec::new(),
                    lineage: Arc::new(lineage),
                    open: base.open + 1,
                    last_frog_s: frog_s,
                    side_sign: away_sign(route),
                    kind,
                    rho,
                    kind_until: frog_s + len,
                    trap_end: (kind == BranchKind::Trap).then_some(frog_s + trap_len),
                    chain: None,
                    ..base.clone()
                }
            };
        let mut leaf_idx = Vec::with_capacity(routes.len());
        for (k, route) in routes.iter().enumerate() {
            let (kind, rho, len, trap_len) = kinds[k];
            let leaf = make_leaf(ids[k], *route, kind, rho, len, trap_len);
            if k == 0 {
                self.leaves[idx] = leaf;
                leaf_idx.push(idx);
            } else {
                leaf_idx.push(self.leaves.len());
                self.leaves.push(leaf);
            }
        }
        let mut branches = [None; 3];
        for (k, (piece, mut ev)) in evals.into_iter().enumerate() {
            let route = routes[k];
            // A Trap's dead-end record sits on its fork piece too: the tell is the broken
            // track from the frog on, verified in sight `see_dist` before the frog.
            if let Some(hz) =
                self.leaves[leaf_idx[k]].trap_hazard_from(frog_s - see_dist, t_react, ctx.band.hi)
            {
                ev.hazards.push(hz);
            }
            let mut siblings = [None; 2];
            for (n, other) in ids
                .iter()
                .enumerate()
                .filter(|(n, _)| *n != k)
                .map(|(_, id)| id)
                .enumerate()
            {
                siblings[n] = Some(*other);
            }
            let branch = Branch {
                switch: switch_node,
                route,
                siblings,
                kind: kinds[k].0,
                default: route == default_route,
            };
            let mut seg = self.commit(leaf_idx[k], ids[k].0, piece, ev, false, Some(branch));
            // A short Trap: the fork piece itself is cut at the rails' end and closes there.
            let short = self.leaves[leaf_idx[k]]
                .trap_end
                .filter(|end| *end <= seg.s_end() + 1e-6);
            if let Some(end) = short {
                self.close_fork_piece(leaf_idx[k], &mut seg, end);
            }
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
            flight_top: ev.flight_top,
            forced,
            kind: ctx.kind,
            rho: ctx.rho,
        };
        let parent = (leaf.index > 0 || !leaf.recent.is_empty()).then_some(SegmentId(leaf.id));
        for hz in &ev.hazards {
            if hz.kind != HazardKind::DeadEnd {
                leaf.last_hazard_s = leaf.last_hazard_s.max(hz.s0);
                leaf.last_hazard_end = leaf.last_hazard_end.max(hz.s1);
            }
            if hz.kind == HazardKind::FullGap {
                self.stats.jumps += 1;
            }
        }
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
        if let Some(done) = leaf
            .pass
            .filter(|old| ev.pass.is_none_or(|new| new.cell != old.cell))
        {
            self.stats.hall_passes += 1;
            if std::env::var("MINECART_DEBUG_AIM").is_ok() {
                eprintln!(
                    "s {:.0}: passed {:?}, {:.0} m inside",
                    ev.end.s, done.cell, done.inside
                );
            }
            leaf.last_hall_s = ev.end.s;
            leaf.last_hall = Some(done.cell);
            leaf.target = None;
            leaf.route.clear();
        }
        leaf.pass = ev.pass;
        if std::env::var("MINECART_DEBUG_AIM").is_ok_and(|v| v == "2") {
            if let Some(t) = leaf.target {
                eprintln!(
                    "  s {:.0} +{:.0} {} pitch {:.1} v {:.0}-{:.0} pass {:?}: {}",
                    ev.end.s,
                    ev.end.s - leaf.cursor.s,
                    piece.name(),
                    ev.end.pitch.to_degrees(),
                    info.band_end.lo,
                    info.band_end.hi,
                    ev.pass.map(|p| (p.inside, p.band)),
                    aim::describe(&t, ev.end.pos, ev.end.yaw)
                );
            }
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
            flight_top: None,
            escape: Piece::Straight { len: PROBE_LEN },
            hazards: Vec::new(),
            pass: leaf.pass,
        }
    }

    /// Every rejection rule of SPEC §5.3, cheapest first.
    fn evaluate(&self, leaf: &Leaf, piece: &Piece, ctx: &Ctx) -> Result<Eval, Reject> {
        self.evaluate_with(leaf, piece, ctx, true)
    }

    /// [`Self::evaluate`]; `need_escape` is false for a dead-end tail, which needs no way on.
    fn evaluate_with(
        &self,
        leaf: &Leaf,
        piece: &Piece,
        ctx: &Ctx,
        need_escape: bool,
    ) -> Result<Eval, Reject> {
        self.evaluate_full(leaf, piece, ctx, need_escape, !need_escape)
    }

    /// [`Self::evaluate`]; `ending` says the track ends with this piece (a dead-end tail). A
    /// piece of an exact approach needs no escape either (the next piece of the approach is
    /// its way on) but does not end the track.
    fn evaluate_full(
        &self,
        leaf: &Leaf,
        piece: &Piece,
        ctx: &Ctx,
        need_escape: bool,
        ending: bool,
    ) -> Result<Eval, Reject> {
        let p = &self.params;
        let g = self.model.gravity;
        let mut hazards = Vec::new();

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

        // Airborne only on straights. A Jump's gap (R6) launches the cart at the lip whatever
        // its speed: the slowest un-braked cart must clear the gap with the margin and the
        // fastest must still land inside the piece.
        let mut flight = None;
        let mut flight_top = None;
        if piece.is_airtime() {
            let s_end = samples.last().unwrap().s;
            let s_piece = samples[0].s;
            let gap = piece.gap_span().map(|(a, b)| (s_piece + a, s_piece + b));
            let gap_idx = gap.map(|(a, _)| samples.partition_point(|smp| smp.s < a - 1e-9));
            for (t, scale) in [(0.0, 1.0), (0.5, 1.0), (1.0, 1.0), (1.0, 1.1)] {
                let v_at = |i: usize| (bands[i].lo + (bands[i].hi - bands[i].lo) * t) * scale;
                let lift = first_lift_off(&self.model, &samples, v_at);
                let lift = match (lift, gap_idx) {
                    (Some(i), Some(j)) => Some(i.min(j)),
                    (None, Some(j)) => Some(j),
                    (i, None) => i,
                };
                if let Some(i) = lift {
                    let out =
                        simulate_flight(g, &samples, i, v_at(i)).ok_or(Reject::FlightExits)?;
                    if out.s_land > s_end - p.landing_margin {
                        return Err(Reject::FlightExits);
                    }
                    if let Some((s0, s1)) = gap {
                        if out.s_land < s1 + 0.5 {
                            return Err(Reject::Gap);
                        }
                        if t == 0.0 && scale == 1.0 && out.s_land - s0 < p.jump_margin * (s1 - s0) {
                            return Err(Reject::Gap);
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
            }
            if let (Some((s0, s1)), Some(j)) = (gap, gap_idx) {
                // The tell (the lip where the rails end) must be in sight T_react before it.
                let t_react = p.t_react(ctx.d);
                let v_hi = bands[j.min(bands.len() - 1)].hi;
                let see_from = s0 - t_react * v_hi;
                if t_react * v_hi > p.tell_max_dist
                    || !self.visible_from(leaf, &samples, j, see_from)
                {
                    return Err(Reject::LineOfSight);
                }
                hazards.push(Hazard {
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

        // No helix in a sky cut (user, 2026-12-18: "do helixes just inherintly cause these type
        // of problems?"). An open span is carved around the rails of its stretch, tens of
        // metres wide and tall and tipped with the bank, and a helix's turns are as little as
        // `clearance` apart: it took the turns above and below and the piece leading in. A
        // cavern span on a helix places no hall at all (`HallMap::take`): the helix stays a
        // spiral tunnel. A sky cut is carved by arc length whatever the piece, so there the
        // helix gives way. A stop-gap until halls are places of the world the track is
        // planned through.
        if matches!(piece, Piece::Helix { .. }) {
            if let (Some(a), Some(b)) = (samples.first(), samples.last()) {
                if self
                    .space
                    .open_spans(a.s - HELIX_SKY_KEEP, b.s + HELIX_SKY_KEEP)
                    .iter()
                    .any(|sp| sp.kind == crate::space::SpaceKind::Sky)
                {
                    return Err(Reject::Clearance);
                }
            }
        }

        // R10.5: the halls. A proper pass or 12 m of rock away; no helix, jump or crest near
        // one; nothing in the sky over an open hall; a pass under way must still be finishable.
        let mut pass = leaf.pass;
        if p.aim {
            // Only an exact approach (or the rest of a pass it began) goes through a hall; a
            // drawn piece keeps clear of them all.
            if leaf.pass.is_none() && leaf.route.is_empty() {
                match aim::clear_of_halls(&self.world, &self.near_halls, &samples) {
                    Ok(()) => {}
                    Err(aim::HallFault::Clip) => return Err(Reject::HallClip),
                    Err(aim::HallFault::Sky) => return Err(Reject::Sky),
                }
            }
            pass = match aim::check_halls(
                &self.world,
                &self.near_halls,
                leaf.pass,
                &samples,
                ending,
            ) {
                Ok(ps) => ps,
                Err(aim::HallFault::Clip) => return Err(Reject::HallClip),
                Err(aim::HallFault::Sky) => return Err(Reject::Sky),
            };
            let wild = matches!(
                piece,
                Piece::Helix { .. } | Piece::Jump { .. } | Piece::Crest { .. }
            );
            if wild
                && (pass.is_some()
                    || leaf.pass.is_some()
                    || samples
                        .iter()
                        .step_by(8)
                        .any(|smp| !self.halls_beyond(smp.frame.pos, aim::KEEP, false)))
            {
                return Err(Reject::HallClip);
            }
            if let Some(ps) = pass.filter(|_| need_escape) {
                let hall = self.near_halls.iter().find(|h| h.cell == ps.cell);
                if hall.is_none_or(|h| !aim::pass_can_finish(h, &ps, &end)) {
                    return Err(Reject::HallClip);
                }
            }
        }

        // Clearance against existing track (with the path exemptions), and against the piece
        // itself (helices).
        let skip = p.clearance_path_skip;
        // (Every 2 m: the hall's keep-out is tens of metres across.)
        if !self.waive_hall_keep
            && !p.aim
            && !matches!(piece, Piece::Helix { .. })
            && samples
                .iter()
                .step_by(8)
                .any(|smp| self.hall_swallows(smp.frame.pos, smp.s))
        {
            return Err(Reject::Clearance);
        }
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
        let escape = if need_escape {
            self.escape_from(leaf, &end, pass).ok_or(Reject::DeadEnd)?
        } else {
            Piece::Straight { len: PROBE_LEN }
        };

        Ok(Eval {
            samples,
            end,
            bands,
            floor_armed,
            window,
            window_at,
            flight,
            flight_top,
            escape,
            hazards,
            pass,
        })
    }

    /// The hazards of a passing candidate (SPEC §7.2–7.3): a pending chained hazard from the
    /// previous piece first (R7), else a one-sided gap (R6) or a side obstacle (R7), and at
    /// higher difficulty a chained partner on the other side after the flip time. Returns the
    /// chain request to carry to the next piece when the partner did not fit on this one.
    fn try_hazards(
        &mut self,
        leaf: &Leaf,
        id: u64,
        piece: &Piece,
        ev: &mut Eval,
        ctx: &Ctx,
    ) -> Option<ChainReq> {
        let p = self.params;
        if piece.is_airtime() || piece.is_fork() || matches!(piece, Piece::Helix { .. }) {
            // A chain request does not survive an ineligible piece: the flip room is gone.
            if leaf.chain.is_some() {
                self.stats.chain_misses += 1;
            }
            return None;
        }
        let mut rng = Rng::new(self.seed, id, PURPOSE_HAZARD);
        // The second half of a chain from the previous piece.
        if let Some(req) = leaf.chain {
            if ctx.chain_ok {
                let placed = match req.want {
                    ChainWant::Gap => {
                        self.place_gap(leaf, &mut rng, ev, ctx, Some(req.side), Some(req.s_min))
                    }
                    ChainWant::Obstacle => self.place_obstacle(
                        leaf,
                        &mut rng,
                        ev,
                        ctx,
                        Some(req.side),
                        Some(req.s_min),
                    ),
                };
                if placed {
                    self.stats.chains += 1;
                } else {
                    self.stats.chain_misses += 1;
                }
            } else {
                self.stats.chain_misses += 1;
            }
            return None;
        }
        if !ctx.hazard_ok {
            return None;
        }
        // The primary hazard: a gap, else an obstacle.
        let primary = if rng.chance(p.gap_chance * (0.5 + ctx.rho)) {
            if self.place_gap(leaf, &mut rng, ev, ctx, None, None) {
                Some(ChainWant::Gap)
            } else {
                None
            }
        } else if rng.chance(p.obstacle_chance * (0.5 + ctx.rho)) {
            if self.place_obstacle(leaf, &mut rng, ev, ctx, None, None) {
                Some(ChainWant::Obstacle)
            } else {
                None
            }
        } else {
            None
        };
        let first = primary?;
        let hz = *ev.hazards.last()?;
        let first_side = match hz.kind {
            HazardKind::OneSidedGap { side } | HazardKind::SideObstacle { side, .. } => side,
            _ => return None,
        };
        // Chaining (SPEC §7.3): a second hazard on the other side, after the flip time.
        if !rng.chance(p.chain_chance(ctx.d)) {
            return None;
        }
        let i1 = ev
            .samples
            .partition_point(|smp| smp.s < hz.s1)
            .min(ev.bands.len() - 1);
        let flip = p.chain_flip_time(ctx.d) * ev.bands[i1].hi;
        let want = match (first, rng.chance(0.5)) {
            // After a gap: a beam (the lean flips) or another gap on the other rail.
            (ChainWant::Gap, true) => ChainWant::Obstacle,
            (ChainWant::Gap, false) => ChainWant::Gap,
            // After a beam: a gap on the other side (two beams in a row read as clutter).
            (ChainWant::Obstacle, _) => ChainWant::Gap,
        };
        let req = ChainReq {
            want,
            side: first_side.other(),
            s_min: hz.s1 + flip,
        };
        let placed = match want {
            ChainWant::Gap => {
                self.place_gap(leaf, &mut rng, ev, ctx, Some(req.side), Some(req.s_min))
            }
            ChainWant::Obstacle => {
                self.place_obstacle(leaf, &mut rng, ev, ctx, Some(req.side), Some(req.s_min))
            }
        };
        if placed {
            self.stats.chains += 1;
            return None;
        }
        // No room on this piece: the next piece tries, from its start.
        Some(req)
    }

    /// The span of a candidate where a hazard may start: `lead` into it, and `tail` metres (the
    /// settle time at `v_hi`) before its end, so the pose can be ended before the track
    /// changes. `s_min` (a chain's earliest start) narrows it.
    fn hazard_window(&self, ev: &Eval, lead: f64, s_min: Option<f64>) -> Option<(f64, f64)> {
        let p = self.params;
        let tail = p.gap_settle_time * ev.bands.last().map_or(0.0, |b| b.hi);
        let lo = (ev.samples[0].s + lead).max(s_min.unwrap_or(f64::NEG_INFINITY));
        let hi = ev.end.s - tail;
        (hi > lo).then_some((lo, hi))
    }

    /// Put a one-sided gap on a passing candidate (SPEC §7.2, R6): a rail is removed over
    /// `gap_len` only where lifting that side's wheels to `gap_phi` is startable and holdable at
    /// both ends of the predicted band along the whole gap, in a curve the outer rail only
    /// (`curve_outer_side`, user 2026-12-17), and the tell (ties missing from `gap_tell_lead` before the gap) is in
    /// line of sight `T_react·v_hi` before the gap starts. A chained gap (R7) has its side and
    /// earliest start given. Returns whether a gap was placed.
    fn place_gap(
        &mut self,
        leaf: &Leaf,
        rng: &mut Rng,
        ev: &mut Eval,
        ctx: &Ctx,
        side: Option<Side>,
        s_min: Option<f64>,
    ) -> bool {
        let p = self.params;
        let gap_len = rng.range(p.gap_len_min, p.gap_len_max(ctx.d).max(p.gap_len_min));
        let lead = p.gap_tell_lead + 4.0;
        let Some((lo, hi)) = self.hazard_window(ev, lead, s_min) else {
            return false;
        };
        let usable = hi - lo - gap_len;
        if usable <= 0.0 {
            return false;
        }
        let first_side = side.unwrap_or(if rng.chance(0.5) {
            Side::Left
        } else {
            Side::Right
        });
        let sides: &[Side] = if side.is_some() {
            std::slice::from_ref(&first_side)
        } else {
            &[Side::Left, Side::Right]
        };
        let t_react = p.t_react(ctx.d);
        for attempt in 0..3 {
            // A chained gap starts as early as it may (the flip room is the point); a free
            // one anywhere in the window.
            let f = if s_min.is_some() {
                rng.range(0.0, (10.0 / usable).min(1.0))
            } else {
                rng.range(0.15, 0.85)
            };
            let s0 = lo + f * usable;
            let s1 = s0 + gap_len;
            let i0 = ev.samples.partition_point(|smp| smp.s < s0 - 1e-9);
            let i1 = ev.samples.partition_point(|smp| smp.s < s1 + 1e-9);
            let i_tell = ev
                .samples
                .partition_point(|smp| smp.s < s0 - p.gap_tell_lead);
            let v_hi = ev.bands[i0.min(ev.bands.len() - 1)].hi;
            let see_from = s0 - t_react * v_hi;
            if t_react * v_hi > p.tell_max_dist
                || !self.visible_from(leaf, &ev.samples, i_tell, see_from)
            {
                if attempt == 2 {
                    self.stats.gap_rejects += 1;
                }
                continue;
            }
            if !self.tilt_steady(ev, i0.saturating_sub(32), i1) {
                if attempt == 2 {
                    self.stats.gap_rejects += 1;
                }
                continue;
            }
            // In a curve the missing rail is the outer one only, so lifting that side's
            // wheels leans further into the turn (user, 2026-12-17: "the obstacles should never
            // force you to lean the opposite way you'd lean through a turn"; the 2026-12-16
            // inner-rail rule was backwards); a lead-in that bends both ways takes no gap.
            let Some(outer) = curve_outer_side(
                &ev.samples,
                i0.saturating_sub(32),
                (i1 + 8).min(ev.samples.len()),
            ) else {
                if attempt == 2 {
                    self.stats.gap_rejects += 1;
                }
                continue;
            };
            let order = [first_side, first_side.other()];
            for side in order
                .iter()
                .filter(|s| sides.contains(s) && outer.is_none_or(|o| o == **s))
            {
                // Lifting the wheels on the gap's side: pivot on the other rail.
                let lift_side = side.x_sign();
                // Holdable with room on both sides of the demanded roll: a two-wheel pose
                // in a curve has a narrow window (the balance lean runs out at
                // `φ + θ ≈ 62°`), so the gap also needs the pose a dozen degrees steeper and
                // a few shallower to be holdable, or the player has no margin to wobble.
                let holdable = (i0.saturating_sub(8)..(i1 + 8).min(ev.samples.len())).all(|i| {
                    let fr = &ev.samples[i].frame;
                    let b = ev.bands[i];
                    [
                        p.gap_phi - GAP_PHI_SLACK_DOWN,
                        p.gap_phi,
                        p.gap_phi + GAP_PHI_SLACK_UP,
                    ]
                    .iter()
                    .all(|phi| {
                        self.model.pose_holdable(fr, b.lo, lift_side, *phi)
                            && self.model.pose_holdable(fr, b.hi, lift_side, *phi)
                    })
                });
                if holdable {
                    ev.hazards.push(Hazard {
                        kind: HazardKind::OneSidedGap { side: *side },
                        s0,
                        s1,
                        tell_s: s0 - p.gap_tell_lead,
                        see_from_s: see_from,
                        t_react,
                        v_hi,
                        look: 0,
                    });
                    self.stats.gaps += 1;
                    return true;
                }
            }
            if attempt == 2 {
                self.stats.gap_rejects += 1;
            }
        }
        false
    }

    /// Put a side obstacle on a passing candidate (SPEC §7.2, R7): a beam on one wall over
    /// `obstacle_len`, its rectangle inside the resting cart's section but clear of the cart
    /// rolled `φ_dodge` about the far rail (lowered in 5° steps to `φ_dodge_min` until that
    /// pose, and the pose `OBSTACLE_PHI_SLACK` steeper, are startable and holdable at both ends
    /// of the band along the obstacle), at least `obstacle_min_depth` deep, with the beam itself
    /// in line of sight `(T_react + obstacle_extra_react)·v_hi` before it. Dodging means lifting
    /// the wheels on the obstacle's side, so in a curve a beam goes on the outer wall.
    /// The tilt must be steady across a two-wheel hazard and its lead-in: a two-wheel pose
    /// cannot follow a bank or a curve ramping in under it (the bot lost a gap on a banked
    /// sweeper's bank ease, R6), so the effective gravity may swing at most `GAP_TILT_SWING`
    /// from 8 m before `i0` to 4 m past `i1` at either end of the band.
    fn tilt_steady(&self, ev: &Eval, i_from: usize, i1: usize) -> bool {
        let window = i_from..(i1 + 16).min(ev.samples.len());
        [0usize, 1].iter().all(|which| {
            let (mut lo_t, mut hi_t) = (f64::INFINITY, f64::NEG_INFINITY);
            for i in window.clone() {
                let b = ev.bands[i];
                let v = if *which == 0 { b.lo } else { b.hi };
                let (f_r, f_u) = self.model.specific_force(&ev.samples[i].frame, v);
                let t = f_r.atan2(-f_u);
                lo_t = lo_t.min(t);
                hi_t = hi_t.max(t);
            }
            hi_t - lo_t <= GAP_TILT_SWING
        })
    }

    fn place_obstacle(
        &mut self,
        leaf: &Leaf,
        rng: &mut Rng,
        ev: &mut Eval,
        ctx: &Ctx,
        side: Option<Side>,
        s_min: Option<f64>,
    ) -> bool {
        let p = self.params;
        let len = rng.range(
            p.obstacle_len_min,
            p.obstacle_len_max(ctx.d).max(p.obstacle_len_min),
        );
        let Some((lo, hi)) = self.hazard_window(ev, 6.0, s_min) else {
            return false;
        };
        let usable = hi - lo - len;
        if usable <= 0.0 {
            return false;
        }
        let first_side = side.unwrap_or(if rng.chance(0.5) {
            Side::Left
        } else {
            Side::Right
        });
        let sides: &[Side] = if side.is_some() {
            std::slice::from_ref(&first_side)
        } else {
            &[Side::Left, Side::Right]
        };
        let t_react = p.t_react(ctx.d) + p.obstacle_extra_react;
        let deg5 = 5.0_f64.to_radians();
        for attempt in 0..3 {
            let f = if s_min.is_some() {
                rng.range(0.0, (10.0 / usable).min(1.0))
            } else {
                rng.range(0.15, 0.85)
            };
            let s0 = lo + f * usable;
            let s1 = s0 + len;
            // No wall to hang from in a cavern or a sky cut (R10).
            let walled = !p.aim
                || [s0, 0.5 * (s0 + s1), s1].iter().all(|s| {
                    let at = super::graph::eval_samples(&ev.samples, *s).pos;
                    self.halls_beyond(at, aim::KEEP, false)
                });
            if !self.space.allows_side_obstacle(s0, s1) || !walled {
                if attempt == 2 {
                    self.stats.obstacle_rejects += 1;
                }
                continue;
            }
            // Low (a rock on the rail side the lifted wheels fly over) or high (a beam the tub
            // swings under); the tub's waist between them is too narrow to be hit by anything
            // the dodge clears.
            let thickness = rng.range(p.obstacle_thickness_min, p.obstacle_thickness_max);
            let y_lo = if rng.chance(OBSTACLE_LOW_CHANCE) {
                rng.range(
                    p.obstacle_y_min,
                    (OBSTACLE_LOW_TOP - thickness).max(p.obstacle_y_min),
                )
            } else {
                rng.range(
                    OBSTACLE_HIGH_BOTTOM,
                    (p.obstacle_y_max - thickness).max(OBSTACLE_HIGH_BOTTOM),
                )
            };
            let y_hi = y_lo + thickness;
            let i0 = ev.samples.partition_point(|smp| smp.s < s0 - 1e-9);
            let i1 = ev.samples.partition_point(|smp| smp.s < s1 + 1e-9);
            let v_hi = ev.bands[i0.min(ev.bands.len() - 1)].hi;
            let see_from = s0 - t_react * v_hi;
            let i_app = ev
                .samples
                .partition_point(|smp| smp.s < s0 - p.obstacle_approach * v_hi)
                .min(i0.saturating_sub(32));
            if t_react * v_hi > p.tell_max_dist
                || !self.visible_from(leaf, &ev.samples, i0.min(ev.samples.len() - 1), see_from)
                || !self.tilt_steady(ev, i_app, i1)
            {
                if attempt == 2 {
                    self.stats.obstacle_rejects += 1;
                }
                continue;
            }
            // In a curve the beam goes on the outer wall only, so the dodge (lifting the
            // wheels on the beam's side) leans further into the turn; a lead-in that bends both
            // ways takes no beam (user, 2026-12-17; the 2026-12-16 inner-wall rule was
            // backwards). Either wall on a straight.
            let Some(outer) = curve_outer_side(&ev.samples, i_app, (i1 + 8).min(ev.samples.len()))
            else {
                if attempt == 2 {
                    self.stats.obstacle_rejects += 1;
                }
                continue;
            };
            let order = [first_side, first_side.other()];
            for side in order
                .iter()
                .filter(|s| sides.contains(s) && outer.is_none_or(|o| o == **s))
            {
                let lift_side = side.x_sign();
                let span = i0.saturating_sub(8)..(i1 + 8).min(ev.samples.len());
                let holdable = |phi: f64| {
                    span.clone().all(|i| {
                        let fr = &ev.samples[i].frame;
                        let b = ev.bands[i];
                        [phi, phi + OBSTACLE_PHI_SLACK].iter().all(|phi| {
                            self.model.pose_holdable(fr, b.lo, lift_side, *phi)
                                && self.model.pose_holdable(fr, b.hi, lift_side, *phi)
                        })
                    })
                };
                let mut phi = p.phi_dodge;
                let mut chosen = None;
                while phi >= p.phi_dodge_min - 1e-9 {
                    if holdable(phi) {
                        chosen = Some(phi);
                        break;
                    }
                    phi -= deg5;
                }
                let Some(phi) = chosen else { continue };
                let Some(inner) = super::section::obstacle_inner(
                    side.x_sign(),
                    self.model.b,
                    phi,
                    OBSTACLE_PHI_SLACK,
                    y_lo,
                    y_hi,
                    p.obstacle_margin,
                    p.obstacle_min_depth,
                ) else {
                    continue;
                };
                ev.hazards.push(Hazard {
                    kind: HazardKind::SideObstacle {
                        side: *side,
                        inner,
                        y_lo,
                        y_hi,
                        phi,
                    },
                    s0,
                    s1,
                    tell_s: s0,
                    see_from_s: see_from,
                    t_react,
                    v_hi,
                    look: 0,
                });
                self.stats.obstacles += 1;
                return true;
            }
            if attempt == 2 {
                self.stats.obstacle_rejects += 1;
            }
        }
        false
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

    /// Would a hall at this point of a candidate open over track the cart may still be near
    /// when the piece is planned? A hall is carved when its piece is planned, 250 to 550 m
    /// ahead of the cart by arc length, and the track can curl back in less: the rock around
    /// the cart then changed in plain sight (user, 2026-12-18: "the cave regenerated around
    /// me"). So a hall keeps [`HALL_KEEP`] clear of every piece of track from the
    /// [`HALL_KEEP_BEHIND`] before it, whatever the branch, its own approach excepted. Track
    /// planned later may still pass through the hall (a world hall, user 2026-12-17).
    fn hall_swallows(&self, pos: DVec3, s_c: f64) -> bool {
        let sec = self.space.section_at(s_c);
        let Some(span) = sec
            .span
            .filter(|sp| sp.kind == crate::space::SpaceKind::Cavern)
        else {
            return false;
        };
        self.hash.any_in_cylinder(
            pos,
            sec.half_width + sec.x_off.abs() + HALL_KEEP,
            sec.depth + HALL_KEEP_UPRIGHT,
            sec.height + HALL_KEEP_UPRIGHT,
            |_, s_e| s_e >= span.s0 - HALL_KEEP_LEAD || s_e < s_c - HALL_KEEP_BEHIND,
        )
    }

    /// The first probe from `end` (a straight, or an arc either way) that stays clear of the
    /// existing track, other leaves' reservations included. Without this a leaf can be left
    /// heading at another branch with every candidate blocked (R5: nested switches whose live
    /// branches converge). The probe found is reserved after the commit, so the corridor stays
    /// clear until the leaf extends.
    fn escape_from(&self, leaf: &Leaf, end: &TurtleState, pass: Option<Pass>) -> Option<Piece> {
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
            let (samples, probe_end) = Turtle::integrate(start, probe);
            if samples
                .iter()
                .step_by(4)
                .any(|smp| self.blocked(leaf, smp.frame.pos, smp.s))
            {
                return false;
            }
            if !self.params.aim {
                return true;
            }
            // R10.5: the halls must allow the probe, and a second probe past it: between two
            // halls, or heading at a wall, one clear probe can end where no piece is allowed.
            if let Some(ps) = pass {
                // (In a pass: the probe must leave it finishable.)
                let Ok(after) =
                    aim::check_halls(&self.world, &self.near_halls, Some(ps), &samples, false)
                else {
                    return false;
                };
                return after.is_none_or(|ps| {
                    self.near_halls
                        .iter()
                        .find(|h| h.cell == ps.cell)
                        .is_some_and(|h| aim::pass_can_finish(h, &ps, &probe_end))
                });
            }
            aim::clear_of_halls(&self.world, &self.near_halls, &samples).is_ok()
                && probes.into_iter().any(|second| {
                    let (more, _) = Turtle::integrate(probe_end, &second);
                    aim::clear_of_halls(&self.world, &self.near_halls, &more).is_ok()
                })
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
        self.visible_from(leaf, std::slice::from_ref(start), 0, start.s - dist)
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

    /// Draw candidate `k` for the next segment. Weights and parameter ranges come from the
    /// difficulty, the branch kind (SPEC §5.4) and from what the plan needs (steer the pitch
    /// toward `pitch_base(dist)`, slow down when near `v_max_plan`, speed up when near the floor).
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
        let pitch_err = ctx.aim_pitch.unwrap_or(p.pitch_base(ctx.dist) + pitch_bias) - ctx.pitch;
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
        let turn = |rng: &mut Rng| {
            if ctx.away != 0.0 {
                ctx.away
            } else if ctx.aim_turn != 0.0 {
                ctx.aim_turn
            } else {
                rng.sign()
            }
        };
        // Straight, Arc, S-bend, Banked sweeper, Adverse bank, Drop, Climb, Helix, Crest,
        // Grade, Jump (full gap, R6).
        let jump_ok = ctx.hazard_ok && ctx.band.lo >= p.jump_v_min;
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
            if jump_ok {
                (p.jump_weight + 0.05 * d) * (0.5 + ctx.rho)
            } else {
                0.0
            },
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
        if same("Jump") {
            w[10] = 0.0;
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
        if ctx.calm {
            for k in [4, 5, 6, 7, 8, 10] {
                w[k] = 0.0;
            }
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
            9 => Piece::Grade {
                len: rng.range(30.0, 60.0),
                pitch_delta: (pitch_err + rng.range(-deg(1.5), deg(1.5)))
                    .clamp(-deg(3.0), deg(3.0)),
            },
            _ => {
                // A full gap: a lip of 16–26° (steeper later), and a gap the slowest cart
                // clears. Launched at angle `a` over a reference that curves back to the base
                // pitch, the cart stays above the track while `L ≤ a·v²/g` (small angles) and
                // lands at `(1 + √(1 − λ))·a·v²/g` for `L = λ·a·v²/g`; λ ≈ 0.7 leaves plenty of
                // margin, which `evaluate` then verifies with the real flight.
                let lip_angle = rng.range(deg(16.0), deg(26.0 + 3.0 * d));
                let lip_len = rng.range(12.0, 18.0);
                let v_lip = (ctx.band.lo * ctx.band.lo
                    - 2.0 * self.model.gravity * lip_len * (ctx.pitch + lip_angle / 2.0).sin())
                .max(16.0)
                .sqrt();
                let gap_len = (0.7 * lip_angle * v_lip * v_lip / self.model.gravity)
                    .clamp(p.jump_gap_min, p.jump_gap_max);
                let v_fast = 1.1 * ctx.band.hi;
                let land = 2.2 * lip_angle * v_fast * v_fast / self.model.gravity;
                Piece::Jump {
                    lip_angle,
                    lip_len,
                    gap_len,
                    runout_len: (land - gap_len + 12.0).clamp(25.0, 110.0),
                }
            }
        }
    }
}

impl Leaf {
    /// This leaf's dead-end hazard record, if it is a Trap branch whose fork piece already
    /// carries one (the tail copies it).
    fn trap_hazard(&self) -> Option<Hazard> {
        self.trap_record
    }

    /// Build (and remember) the dead-end record of a Trap branch from its frog.
    fn trap_hazard_from(&mut self, see_from: f64, t_react: f64, v_hi: f64) -> Option<Hazard> {
        let end = self.trap_end?;
        let frog = self.last_frog_s;
        let hz = Hazard {
            kind: HazardKind::DeadEnd,
            s0: frog,
            s1: end,
            tell_s: frog,
            see_from_s: see_from,
            t_react,
            v_hi,
            look: 0,
        };
        self.trap_record = Some(hz);
        Some(hz)
    }
}

/// The direction a piece turns at its end (+1 left, −1 right), `None` for straights.
fn final_turn_sign(piece: Piece) -> Option<f64> {
    match piece {
        Piece::Arc { angle, .. }
        | Piece::BankedSweeper { angle, .. }
        | Piece::AdverseBank { angle, .. }
        | Piece::Helix { angle, .. }
        | Piece::Bend { angle, .. } => Some(angle.signum()),
        // An S-bend ends with the opposite turn.
        Piece::SBend { angle, .. } => Some(-angle.signum()),
        Piece::Fork { side, .. } => Some(side.signum()),
        _ => None,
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
        track.live_segments().map(Segment::geometry_hash).collect()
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
        let right = track
            .segment_by_id(routes[routes.len() - 1].1)
            .unwrap()
            .clone();
        assert!(left.branch.unwrap().siblings().any(|id| id == right.id));
        assert_eq!(left.start_node.kind, NodeKind::Switch);
        assert_eq!(
            track.segment_by_id(sw.trunk).unwrap().end_node.kind,
            NodeKind::Switch
        );
        assert!(
            !(left.branch.unwrap().kind == BranchKind::Trap
                && right.branch.unwrap().kind == BranchKind::Trap)
        );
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
        assert!(
            apart(p.switch_sep_len) >= p.clearance,
            "{}",
            apart(p.switch_sep_len)
        );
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
            let kind = track.segment_by_id(root).unwrap().branch.unwrap().kind;
            if kind == BranchKind::Trap {
                // A Trap ends at its dead end instead (R6).
                let last = desc
                    .iter()
                    .map(|id| track.segment_by_id(*id).unwrap())
                    .max_by(|a, b| a.s_end().total_cmp(&b.s_end()))
                    .unwrap();
                assert!(last.ends_dead());
                assert!(
                    far >= sw.frog_s + p.trap_len_min - 1e-6
                        && far <= sw.frog_s + p.trap_len_max + 1e-6
                );
            } else {
                assert!(far >= goal - 1e-6, "branch planned to {far} < {goal}");
            }
        }
        // Branch cap: a three-way only opens when nothing else is open, so ≤ 6 live leaves.
        assert!(planner.open_leaves() <= 6);
        assert!(track.switches().len() <= 4);
        // Past the frog the track is ambiguous: segment_at is None and eval follows the
        // default route (user, 2026-12-15: never an average).
        assert!(track.segment_at(sw.frog_s + 10.0).is_none());
        let ahead = track.eval(sw.frog_s + 10.0).unwrap();
        let def = track
            .segment_by_id(sw.branch(sw.default_route).unwrap())
            .unwrap()
            .eval(sw.frog_s + 10.0);
        assert!(ahead.pos.abs_diff_eq(def.pos, 1e-9));

        // Resolve by leaning right: the right route when the switch has one, else the default.
        let samples_before = planner.clearance_samples();
        let (want, by_lean) = sw.choose(0.8, p.switch_deadzone);
        let res = planner.resolve(&mut track, sw.id, 0.8);
        assert_eq!(res.route, want);
        assert_eq!(res.by_default, !by_lean);
        assert_eq!(res.cut.chosen, sw.branch(want));
        assert_eq!(res.cut.unchosen.len(), routes.len() - 1);
        assert!(track.next_switch().is_none_or(|n| n.frog_s > sw.frog_s));
        assert!(
            planner.clearance_samples() < samples_before,
            "discarded samples left the hash"
        );
        // The stubs: every unchosen branch ends stub_len past the frog in a DeadEnd.
        let stub_root = res.cut.unchosen[0];
        let stub: Vec<&Segment> = track
            .descendants_of(stub_root)
            .iter()
            .map(|id| track.segment_by_id(*id).unwrap())
            .collect();
        assert!(!stub.is_empty() && stub.iter().all(|s| s.stub));
        let stub_end = stub.iter().map(|s| s.s_end()).fold(0.0, f64::max);
        assert!(
            (stub_end - (sw.frog_s + p.stub_len)).abs() < 0.3,
            "{stub_end}"
        );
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
        if chosen.branch.unwrap().kind == BranchKind::Trap {
            // A chosen Trap is planned to its dead end only (R6).
            assert!(track.live_segments().any(|seg| seg.ends_dead()));
            assert!(track.s_end().unwrap() <= sw.frog_s + p.trap_len_max + 1e-6);
        } else {
            assert!(track.s_end().unwrap() >= goal - 1e-6);
        }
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
            planner.plan_to_with(&mut track, 2500.0, |sw, _| {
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
        assert_ne!(
            taken_a, taken_c,
            "a different lean takes a different route somewhere"
        );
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
            // 64 since forks are allowed in halls (R10 item 16): 40 seeds no longer placed a side
            // obstacle in a curve.
            .unwrap_or(64);
        let params = PlanParams::default();
        let model = SpeedModel::default();
        let mut total_pieces = 0;
        let mut total_switches = 0;
        let mut kinds = std::collections::BTreeMap::new();
        let mut branch_kinds = std::collections::BTreeMap::new();
        let (mut total_gaps, mut total_jumps, mut total_dead_ends, mut early_hazards) =
            (0, 0, 0, 0);
        let (mut total_obstacles, mut total_blocks, mut total_chains) = (0, 0, 0);
        let mut curved_obstacles = 0;
        let mut curved_gaps = 0;
        for seed in 1..=seeds {
            let (planner, track) = plan(seed, 4000.0);
            assert_eq!(
                planner.stats.forced, 0,
                "seed {seed}: forced pieces {:?}",
                planner.stats
            );
            assert_eq!(
                planner.stats.tail_forced, 0,
                "seed {seed}: forced dead-end tail"
            );
            early_hazards += track
                .live_segments()
                .flat_map(|seg| seg.hazards.iter())
                .filter(|h| h.kind != HazardKind::DeadEnd && h.s0 < 1500.0)
                .count();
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
                // continuity at the join with its parent. A Jump's reference line across its
                // gap is exempt: it steps to a constant pitch-down at the lip (nobody rides it).
                let in_gap = |s: f64| {
                    seg.hazards.iter().any(|h| {
                        h.kind == HazardKind::FullGap
                            && s >= h.s0 - 1e-6
                            && s <= h.s1 + crate::SAMPLE_SPACING + 1e-6
                    })
                };
                for w in seg.samples.windows(2) {
                    if in_gap(w[1].s) {
                        continue;
                    }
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
                                seg.eval(s).pos.distance(sib.eval(s).pos)
                                    >= params.clearance - 1e-6
                            );
                        }
                        defaults += usize::from(sb.default);
                    }
                    assert_eq!(defaults, 1, "one default per switch");
                }
                // Hazards (R6): every tell was in sight T_react·v_hi before the action point
                // (and inside the fog); one-sided gaps are holdable on the kept rail at both
                // ends of the band over the whole gap; a full gap is cleared at v_lo with the
                // margin and the fastest flight lands inside; dead ends sit on Trap branches
                // within trap_len of their frog.
                // (A cut stub may have shortened its hazards; the live checks are for the path.)
                for hz in seg.hazards.iter().filter(|_| !seg.stub) {
                    assert!(
                        hz.tell_dist() >= hz.t_react * hz.v_hi - 1e-6,
                        "seed {seed}: {} at {:.0} m seen only {:.1} m ahead",
                        hz.name(),
                        hz.s0,
                        hz.tell_dist()
                    );
                    assert!(hz.tell_dist() <= params.tell_max_dist + 1e-6);
                    match hz.kind {
                        HazardKind::DeadEnd | HazardKind::Block { .. } => {}
                        HazardKind::SideObstacle { .. } => assert!(
                            (hz.t_react - params.t_react(seg.info.d) - params.obstacle_extra_react)
                                .abs()
                                < 1e-9
                        ),
                        _ => assert!((hz.t_react - params.t_react(seg.info.d)).abs() < 1e-9),
                    }
                    match hz.kind {
                        HazardKind::OneSidedGap { side } => {
                            total_gaps += 1;
                            // In a curve the missing rail is the outer one (user, 2026-12-17).
                            {
                                // The placement's window: 32 samples before, 8 after.
                                let i0 = seg.samples.partition_point(|smp| smp.s < hz.s0 - 1e-9);
                                let i1 = seg.samples.partition_point(|smp| smp.s < hz.s1 + 1e-9);
                                let outer = curve_outer_side(
                                    &seg.samples,
                                    i0.saturating_sub(32),
                                    (i1 + 8).min(seg.samples.len()),
                                );
                                assert!(
                                    outer.is_some_and(|o| o.is_none_or(|o| o == side)),
                                    "seed {seed}: gap at {:.0} m on the {side:?} rail of a curve whose outer side is {outer:?}",
                                    hz.s0
                                );
                                if outer.is_some_and(|o| o.is_some()) {
                                    curved_gaps += 1;
                                }
                            }
                            let len = hz.s1 - hz.s0;
                            assert!(
                                len >= params.gap_len_min - 1e-6
                                    && len <= params.gap_len_max(seg.info.d) + 1e-6
                            );
                            assert!(hz.s0 > seg.s_start() && hz.s1 < seg.s_end());
                            assert!(seg.rails_at(hz.s0 + 0.1) != crate::track::RailsAt::BOTH);
                            for v_sel in 0..2 {
                                let (mut lo_t, mut hi_t) = (f64::INFINITY, f64::NEG_INFINITY);
                                for (i, smp) in seg.samples.iter().enumerate() {
                                    if smp.s < hz.s0 - 8.0 || smp.s > hz.s1 + 4.0 {
                                        continue;
                                    }
                                    let v = if v_sel == 0 { bands[i].lo } else { bands[i].hi };
                                    let (f_r, f_u) = model.specific_force(&smp.frame, v);
                                    let t = f_r.atan2(-f_u);
                                    lo_t = lo_t.min(t);
                                    hi_t = hi_t.max(t);
                                }
                                assert!(
                                    hi_t - lo_t <= GAP_TILT_SWING + 1e-9,
                                    "seed {seed}: tilt swings {:.1}° across the gap at {:.0}",
                                    (hi_t - lo_t).to_degrees(),
                                    hz.s0
                                );
                            }
                            for (i, smp) in seg.samples.iter().enumerate() {
                                if smp.s < hz.s0 - 1.0 || smp.s > hz.s1 + 1.0 {
                                    continue;
                                }
                                for v in [bands[i].lo, bands[i].hi] {
                                    assert!(
                                        model.pose_holdable(
                                            &smp.frame,
                                            v,
                                            -side.sign(),
                                            params.gap_phi + GAP_PHI_SLACK_UP
                                        ) && model.pose_holdable(
                                            &smp.frame,
                                            v,
                                            -side.sign(),
                                            params.gap_phi - GAP_PHI_SLACK_DOWN
                                        ) && model.pose_holdable(
                                            &smp.frame,
                                            v,
                                            -side.sign(),
                                            params.gap_phi
                                        ),
                                        "seed {seed}: gap {} at {:.0} m not holdable at {v:.1} m/s",
                                        side.name(),
                                        hz.s0
                                    );
                                }
                            }
                        }
                        HazardKind::FullGap => {
                            total_jumps += 1;
                            assert!(matches!(seg.piece, Piece::Jump { .. }));
                            assert_eq!(seg.rails_at(hz.s0 + 0.1), crate::track::RailsAt::NONE);
                            let j = seg.samples.partition_point(|smp| smp.s < hz.s0 - 1e-9);
                            let out = crate::track::simulate_flight(
                                model.gravity,
                                &seg.samples,
                                j,
                                bands[j].lo,
                            )
                            .expect("v_lo flight lands in the piece");
                            assert!(
                                out.s_land - hz.s0 >= params.jump_margin * (hz.s1 - hz.s0) - 1e-6,
                                "seed {seed}: jump at {:.0} m lands {:.1} m past the lip for a {:.1} m gap",
                                hz.s0,
                                out.s_land - hz.s0,
                                hz.s1 - hz.s0
                            );
                            assert!(out.max_height > 0.0);
                            let fast = crate::track::simulate_flight(
                                model.gravity,
                                &seg.samples,
                                j,
                                1.1 * bands[j].hi,
                            )
                            .expect("fast flight lands in the piece");
                            assert!(fast.s_land <= seg.s_end() - params.landing_margin + 1e-6);
                        }
                        HazardKind::DeadEnd => {
                            assert_eq!(seg.info.kind, BranchKind::Trap);
                            let len = hz.s1 - hz.s0;
                            assert!(
                                len >= params.trap_len_min - 1e-6
                                    && len <= params.trap_len_max + 1e-6,
                                "{len}"
                            );
                            assert!(len >= params.trap_floor() - 1e-6);
                        }
                        HazardKind::SideObstacle {
                            side,
                            inner,
                            y_lo,
                            y_hi,
                            phi,
                        } => {
                            // R7: the resting cart hits the beam, the cart rolled `phi` (and
                            // `OBSTACLE_PHI_SLACK` steeper) about the far rail clears it by the
                            // margin, both poses are holdable at both ends of the band along it,
                            // it is deep enough, and it sits inside its piece with settle room.
                            total_obstacles += 1;
                            let len = hz.s1 - hz.s0;
                            assert!(
                                len >= params.obstacle_len_min - 1e-6
                                    && len <= params.obstacle_len_max(seg.info.d) + 1e-6
                            );
                            // The tilt is steady from the approach (the player is getting up
                            // onto two wheels) to past the obstacle, within this piece.
                            for v_sel in 0..2 {
                                let (mut lo_t, mut hi_t) = (f64::INFINITY, f64::NEG_INFINITY);
                                let from =
                                    (hz.s0 - params.obstacle_approach * hz.v_hi).min(hz.s0 - 8.0);
                                for (i, smp) in seg.samples.iter().enumerate() {
                                    if smp.s < from || smp.s > hz.s1 + 4.0 {
                                        continue;
                                    }
                                    let v = if v_sel == 0 { bands[i].lo } else { bands[i].hi };
                                    let (f_r, f_u) = model.specific_force(&smp.frame, v);
                                    let t = f_r.atan2(-f_u);
                                    lo_t = lo_t.min(t);
                                    hi_t = hi_t.max(t);
                                }
                                assert!(hi_t - lo_t <= GAP_TILT_SWING + 1e-9, "seed {seed}: tilt swings {:.1}° across the obstacle approach at {:.0}", (hi_t - lo_t).to_degrees(), hz.s0);
                            }
                            assert!(hz.s0 > seg.s_start() && hz.s1 < seg.s_end());
                            assert!(
                                phi >= params.phi_dodge_min - 1e-9
                                    && phi <= params.phi_dodge + 1e-9
                            );
                            // In a curve the beam is on the outer wall (user, 2026-12-17).
                            {
                                let from =
                                    (hz.s0 - params.obstacle_approach * hz.v_hi).min(hz.s0 - 8.0);
                                let i_from = seg.samples.partition_point(|smp| smp.s < from);
                                let i_to = seg
                                    .samples
                                    .partition_point(|smp| smp.s <= hz.s1 + 4.0)
                                    .min(seg.samples.len());
                                let outer = curve_outer_side(&seg.samples, i_from, i_to);
                                assert!(
                                    outer.is_some_and(|o| o.is_none_or(|o| o == side)),
                                    "seed {seed}: beam at {:.0} m on the {side:?} wall of a curve whose outer side is {outer:?}",
                                    hz.s0
                                );
                                if outer.is_some_and(|o| o.is_some()) {
                                    curved_obstacles += 1;
                                }
                            }
                            assert!(
                                y_lo >= params.obstacle_y_min - 1e-9
                                    && y_hi <= params.obstacle_y_max + 1e-9
                            );
                            assert!(
                                crate::track::SECTION_HALF_WIDTH - inner
                                    >= params.obstacle_min_depth - 1e-9,
                                "seed {seed}: shallow beam at {:.0}",
                                hz.s0
                            );
                            let rect = hz.obstacle_rect(3.5).unwrap();
                            let clear = hz
                                .obstacle_rect(3.5)
                                .map(|r| crate::track::Rect {
                                    x0: if side.x_sign() > 0.0 {
                                        r.x0 - params.obstacle_margin + 1e-6
                                    } else {
                                        r.x0
                                    },
                                    x1: if side.x_sign() > 0.0 {
                                        r.x1
                                    } else {
                                        r.x1 + params.obstacle_margin - 1e-6
                                    },
                                    ..r
                                })
                                .unwrap();
                            let pivot_x = -side.x_sign() * model.b;
                            assert!(
                                crate::track::cart_hits_rect(0.0, 0.0, &rect),
                                "seed {seed}: the resting cart misses the beam at {:.0}",
                                hz.s0
                            );
                            assert!(
                                !crate::track::cart_hits_rect(
                                    -side.x_sign() * phi,
                                    pivot_x,
                                    &clear
                                ),
                                "seed {seed}: the dodge hits the beam at {:.0}",
                                hz.s0
                            );
                            assert!(!crate::track::cart_hits_rect(
                                -side.x_sign() * (phi + OBSTACLE_PHI_SLACK),
                                pivot_x,
                                &clear
                            ));
                            for (i, smp) in seg.samples.iter().enumerate() {
                                if smp.s < hz.s0 - 1.0 || smp.s > hz.s1 + 1.0 {
                                    continue;
                                }
                                for v in [bands[i].lo, bands[i].hi] {
                                    assert!(
                                        model.pose_holdable(&smp.frame, v, side.x_sign(), phi)
                                            && model.pose_holdable(&smp.frame, v, side.x_sign(), phi + OBSTACLE_PHI_SLACK),
                                        "seed {seed}: beam {} at {:.0} m not holdable at {v:.1} m/s",
                                        side.name(),
                                        hz.s0
                                    );
                                }
                            }
                        }
                        HazardKind::Block { .. } => {
                            // R7: a Trap tail's buffer stop or rockfall, just before its collapsed end.
                            total_blocks += 1;
                            assert_eq!(seg.info.kind, BranchKind::Trap);
                            assert!(
                                seg.ends_dead(),
                                "seed {seed}: a block off a dead end at {:.0}",
                                hz.s0
                            );
                            assert_eq!(hz.s0, hz.s1);
                            assert!(
                                seg.s_end() - hz.s0
                                    <= ROCKFALL_BACK + crate::track::CART_LENGTH + 1e-6
                            );
                            assert!(hz.s0 > seg.s_start());
                        }
                    }
                }
                if seg.ends_dead() && seg.hazards.iter().any(|h| h.kind == HazardKind::DeadEnd) {
                    // A Trap's collapsed end (ridden, or cut to a stub with the rest of the branch).
                    total_dead_ends += 1;
                    assert_eq!(
                        seg.info.kind,
                        BranchKind::Trap,
                        "seed {seed}: a dead end off a Trap at {:.0}",
                        seg.s_end()
                    );
                    assert!(
                        seg.hazards.iter().all(|h| matches!(
                            h.kind,
                            HazardKind::DeadEnd | HazardKind::Block { .. }
                        )),
                        "no gaps on a Trap tail"
                    );
                    assert!(
                        !segs.iter().any(|o| o.parent == Some(seg.id)),
                        "nothing continues from a dead end"
                    );
                } else if seg.ends_dead() && !seg.stub {
                    panic!(
                        "seed {seed}: a live dead end that is not a Trap's at {:.0}",
                        seg.s_end()
                    );
                }
                if let Some(b) = seg.branch {
                    if b.kind == BranchKind::Trap {
                        // Every live Trap branch ends dead within trap_len.
                        let desc = track.descendants_of(seg.id);
                        let last = desc
                            .iter()
                            .map(|id| track.segment_by_id(*id).unwrap())
                            .max_by(|a, b| a.s_end().total_cmp(&b.s_end()))
                            .unwrap();
                        // (A Trap forked at the very end of the plan has no tail yet.)
                        assert!(
                            last.ends_dead() || last.s_end() >= 4000.0,
                            "seed {seed}: Trap at {:.0} m does not end",
                            seg.s_start()
                        );
                        assert!(last.s_end() - seg.s_start() <= params.trap_len_max + 1e-6);
                    }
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
            // Hazard spacing along each path (start to start, walking the parent chain).
            for seg in segs.iter().filter(|s| !s.stub) {
                for hz in seg
                    .hazards
                    .iter()
                    .filter(|h| !matches!(h.kind, HazardKind::DeadEnd | HazardKind::Block { .. }))
                {
                    assert!(
                        hz.s0 >= params.first_hazard_s,
                        "seed {seed}: early hazard at {:.0}",
                        hz.s0
                    );
                    let spacing = params.hazard_spacing(seg.info.d);
                    let latest = |a: Option<Hazard>, x: Hazard| {
                        Some(a.map_or(x, |a| if x.s0 > a.s0 { x } else { a }))
                    };
                    let mut prev: Option<Hazard> = seg
                        .hazards
                        .iter()
                        .filter(|o| {
                            !matches!(o.kind, HazardKind::DeadEnd | HazardKind::Block { .. })
                                && o.s0 < hz.s0
                        })
                        .copied()
                        .fold(None, latest);
                    let mut up = seg.parent.and_then(|p| track.segment_by_id(p));
                    while prev.is_none() {
                        let Some(anc) = up else { break };
                        prev = anc
                            .hazards
                            .iter()
                            .filter(|o| {
                                !matches!(o.kind, HazardKind::DeadEnd | HazardKind::Block { .. })
                            })
                            .copied()
                            .fold(None, latest);
                        up = anc.parent.and_then(|p| track.segment_by_id(p));
                    }
                    if let Some(prev) = prev {
                        // Spacing is measured from the piece start at planning time, so allow
                        // the hazard's offset into its piece. A chained pair (R7, SPEC §7.3)
                        // is closer: on opposite sides, with the flip time between them.
                        if seg.s_start() - prev.s0 < spacing - 1e-6 {
                            total_chains += 1;
                            let (side_a, side_b) = (prev.side(), hz.side());
                            assert!(
                                side_a.is_some() && side_b.is_some() && side_a != side_b,
                                "seed {seed}: a chain at {:.0} m not on opposite sides",
                                hz.s0
                            );
                            let flip =
                                params.chain_flip_time(seg.info.d) * prev.v_hi.min(hz.v_hi) * 0.9;
                            assert!(hz.s0 - prev.s1 >= flip - 1e-6, "seed {seed}: chained hazards at {:.0} and {:.0} m only {:.1} m apart (flip {flip:.1} m)", prev.s0, hz.s0, hz.s0 - prev.s1);
                        }
                    }
                }
            }
            // Switch spacing along each path (walk the parent chain to the previous frog) and
            // the branch cap.
            for seg in segs.iter().filter(|s| s.end_node.kind == NodeKind::Switch) {
                assert!(
                    seg.s_end() >= params.first_switch_s,
                    "seed {seed}: early switch"
                );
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
                .flat_map(|seg| {
                    seg.samples
                        .iter()
                        .step_by(4)
                        .map(|s| (seg.id, s.s, s.frame.pos))
                })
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
        eprintln!("{seeds} seeds, {total_pieces} pieces, {total_switches} switches, {total_gaps} gaps ({curved_gaps} in curves), {total_obstacles} side obstacles ({curved_obstacles} in curves), {total_jumps} jumps, {total_dead_ends} dead ends ({total_blocks} blocked), {total_chains} chained pairs ({early_hazards} gaps/jumps before 1.5 km): {kinds:?}; branches {branch_kinds:?}");
        // R7: side obstacles and blocked endings exist, and chains appear past the start.
        assert!(
            total_obstacles as u64 * 2 >= seeds,
            "{total_obstacles} side obstacles"
        );
        assert!(
            curved_obstacles > 0,
            "no obstacle in a curve exercised the inner-wall rule"
        );
        // (6 in 64 seeds since a Trap never ends in a hall, 2026-12-18; 8 before.)
        assert!(total_blocks as u64 * 12 >= seeds, "{total_blocks} blocks");
        assert!(total_chains >= 1, "no chained pair in {seeds} seeds");
        // Hazards exist, and are not starved early in the run (OPEN_QUESTIONS "greybox LOS budget").
        assert!(
            total_gaps as u64 * 2 >= seeds && total_jumps as u64 * 2 >= seeds,
            "{total_gaps} gaps, {total_jumps} jumps"
        );
        assert!(
            total_dead_ends as u64 * 4 >= seeds,
            "{total_dead_ends} dead ends"
        );
        assert!(
            early_hazards as u64 >= seeds,
            "{early_hazards} hazards before 1.5 km in {seeds} seeds"
        );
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
        assert!(
            total_switches as usize * 8 > seeds as usize,
            "too few switches"
        );
    }

    #[test]
    fn difficulty_drives_the_ranges() {
        let p = PlanParams::default();
        assert!((p.difficulty(0.0)).abs() < 1e-12);
        assert!((p.difficulty(3000.0) - (1.0 - (-1.0f64).exp())).abs() < 1e-12);
        assert!(p.t_react(0.0) > p.t_react(1.0));
        assert!(p.friction_scale(1.0) < p.friction_scale(0.0));
        // The base descent: a log curve that fits the old first 9 km and never levels off.
        let at = |dist: f64| -p.pitch_base(dist).to_degrees();
        assert!((at(0.0) - 4.0).abs() < 1e-9);
        assert!((at(3000.0) - 6.05).abs() < 0.1 && (at(9000.0) - 6.9).abs() < 0.1);
        assert!((at(36_000.0) - 8.0).abs() < 0.1 && at(144_000.0) > at(72_000.0) + 0.5);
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
        // A checkout with CRLF endings (GitHub's Windows runners) must compare equal.
        let expected = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
        assert_eq!(
            text, expected,
            "planner output changed; UPDATE_GOLDEN=1 if intended"
        );
    }

    /// R9: the app keeps the plan extended `plan_ahead` metres past the cart every step
    /// (`extend_ahead`) so the rock can be meshed ahead; the mine that produces, with the same
    /// leans at the frogs, is the one the horizon walk alone would have produced. The uncapped
    /// `extend_to` would not (it extends the leaves past open frogs further than the rule, and
    /// they draw their next switches differently).
    #[test]
    fn continuous_extension_matches_the_horizon_walk() {
        let p = switchy();
        let walk = |extend: Option<(f64, bool)>| {
            let mut planner = Planner::new(3, p);
            let mut track = Track::new();
            let mut s = p.start_s;
            let mut resolved = 0;
            while s < 2500.0 {
                planner.maintain(&mut track, s);
                if let Some((ahead, capped)) = extend {
                    if capped {
                        planner.extend_ahead(&mut track, s + ahead);
                    } else {
                        planner.extend_to(&mut track, s + ahead);
                    }
                }
                if let Some(sw) = track.next_switch().copied() {
                    if s >= sw.frog_s {
                        let lean = planner.safe_lean(&track, &sw);
                        planner.resolve(&mut track, sw.id, lean);
                        resolved += 1;
                    }
                }
                track.drop_before(s - 150.0);
                s += 5.0;
            }
            assert!(resolved >= 2, "the walk met {resolved} switch(es)");
            hashes(&track)
        };
        let plain = walk(None);
        let extended = walk(Some((400.0, true)));
        // (Fewer segments since R10 item 16: forks in halls cut more branches to stubs.)
        assert!(plain.len() > 5, "{} segments", plain.len());
        // The extended walk may hold a few more segments at the end (no open frog to cap it
        // where the R10 space layout forbids switches); everything the plain walk holds is
        // the same.
        assert!(extended.len() >= plain.len());
        assert_eq!(plain[..], extended[..plain.len()]);
        let uncapped = walk(Some((400.0, false)));
        assert_ne!(
            plain[..],
            uncapped[..plain.len().min(uncapped.len())],
            "the cap is what keeps the mine"
        );
    }
}

#[cfg(test)]
mod space_tests {
    use super::*;
    use crate::space::SpaceKind;

    /// "A gravel bed left standing in a void": no helix owns a hall (a hall carved around one
    /// turn took the turns above and below it) and none runs through a sky cut or within
    /// [`HELIX_SKY_KEEP`] of one by arc length; helixes are still planned as often as before.
    #[test]
    fn no_helix_owns_a_hall() {
        let (mut helixes, mut in_span) = (0, 0);
        for seed in 1..=24 {
            let mut track = Track::new();
            let mut planner = Planner::new(seed, PlanParams::default());
            planner.plan_to(&mut track, 200.0);
            planner.extend_to(&mut track, 6000.0);
            assert_eq!(planner.stats.forced, 0, "seed {seed}");
            let space = *planner.space();
            let dp = crate::density::DensityParams::default();
            let mut halls =
                crate::halls::HallMap::new(dp.tunnel_radius, dp.axis_height, dp.cavern_noise + 0.5);
            halls.observe(&track, &space);
            for g in track.segments() {
                if !matches!(g.piece, Piece::Helix { .. }) {
                    continue;
                }
                helixes += 1;
                assert!(
                    halls.halls.iter().all(|h| !h.owners.contains(&g.id)),
                    "seed {seed}: the helix at {:.0} m owns a hall",
                    g.s_start()
                );
                let spans =
                    space.open_spans(g.s_start() - HELIX_SKY_KEEP, g.s_end() + HELIX_SKY_KEEP);
                assert!(
                    spans
                        .iter()
                        .all(|sp| sp.kind != crate::space::SpaceKind::Sky),
                    "seed {seed}: the helix at {:.0} m meets a sky cut",
                    g.s_start()
                );
                in_span += usize::from(!space.open_spans(g.s_start(), g.s_end()).is_empty());
            }
        }
        assert!(helixes >= 60, "only {helixes} helixes in 24 seeds to 6 km");
        println!("{helixes} helixes in 24 seeds to 6 km, {in_span} across a cavern span");
    }

    /// User, 2026-12-18 ("something just happened. the cave regenerated around me", seed
    /// 17816902216333056244 at 19,182 m: a hall 400 m further along the track, which curled
    /// back, was planned with the cart in the tunnel beside it and took 900,000 m3 of rock
    /// away around the cart): no hall is placed over track the cart may still be near, the
    /// 700 m before it by arc length ([`HALL_KEEP_BEHIND`]), its own approach excepted.
    #[test]
    fn no_hall_opens_over_recent_track() {
        let seeds: u64 = std::env::var("MINECART_SEEDS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(24);
        let mut halls = 0;
        let mut waived = 0;
        let mut over = Vec::new();
        for seed in 1..=seeds {
            let mut track = Track::new();
            let mut planner = Planner::new(seed, PlanParams::default());
            let mut planned = planner.plan_to(&mut track, 200.0);
            planned.extend(planner.extend_to(&mut track, 6000.0));
            let space = *planner.space();
            waived += planner.stats.hall_keep_waived;
            // (Only track planned before the hall's piece. A tunnel planned later beside a
            // hall is 250 m or more ahead of the cart.)
            let order: std::collections::HashMap<SegmentId, usize> =
                planned.iter().enumerate().map(|(k, id)| (*id, k)).collect();
            let at = |id: SegmentId| order.get(&id).copied().unwrap_or(0);
            let all: Vec<(usize, f64, DVec3)> = track
                .segments()
                .flat_map(|g| {
                    let k = at(g.id);
                    g.samples
                        .iter()
                        .step_by(4)
                        .map(move |m| (k, m.s, m.frame.pos))
                })
                .collect();
            let mut seen = std::collections::HashSet::new();
            for seg in track.segments() {
                // (A helix places no hall: `HallMap::take`.)
                if matches!(seg.piece, Piece::Helix { .. }) {
                    continue;
                }
                for smp in seg.samples.iter().step_by(8) {
                    let sec = space.section_at(smp.s);
                    let Some(span) = sec.span.filter(|sp| sp.kind == SpaceKind::Cavern) else {
                        continue;
                    };
                    if seen.insert((seg.id, span.index)) {
                        halls += 1;
                    }
                    let radius = sec.half_width + sec.x_off.abs() + HALL_KEEP;
                    for (k, s_e, pos) in &all {
                        if *k >= at(seg.id)
                            || *s_e >= span.s0 - HALL_KEEP_LEAD
                            || *s_e < smp.s - HALL_KEEP_BEHIND
                        {
                            continue;
                        }
                        let d = *pos - smp.frame.pos;
                        if d.x.hypot(d.z) < radius
                            && d.y > -sec.depth - HALL_KEEP_UPRIGHT
                            && d.y < sec.height + HALL_KEEP_UPRIGHT
                        {
                            over.push((seed, smp.s.round(), s_e.round()));
                            break;
                        }
                    }
                }
            }
        }
        assert!(
            halls >= seeds as usize,
            "{halls} hall stretches in {seeds} seeds"
        );
        over.dedup_by_key(|o| (o.0, (o.1 / 200.0) as i64));
        // (10 before the rule, in 24 seeds to 6 km with every branch kept.)
        println!(
            "{} hall(s) over recent track, the keep-out waived {waived} times",
            over.len()
        );
        assert!(
            over.len() as u64 <= waived,
            "{} hall(s) of {halls} open over track from the 700 m before, {waived} of them with no other way on: {:?}",
            over.len(),
            &over[..over.len().min(8)]
        );
        assert!(waived <= 6, "the keep-out was waived {waived} times");
    }

    /// R10: no switch node from `switch_lead` before an open span to its end, so every stub
    /// and Trap dead end stays in rock; no side obstacle anywhere an open span has no wall;
    /// gaps are free to sit on a bridge.
    #[test]
    fn switch_nodes_and_side_obstacles_stay_out_of_open_spans() {
        let mut caverns_crossed = 0;
        let mut gaps_in_spans = 0;
        for seed in 1..=24u64 {
            let mut track = Track::new();
            let mut planner = Planner::new(seed, PlanParams::default());
            planner.plan_to(&mut track, 200.0);
            planner.extend_to(&mut track, 4500.0);
            let space = *planner.space();
            let lead = space.params.switch_lead;
            for sw in track.switches() {
                assert!(
                    space.allows_switch(sw.frog_s),
                    "seed {seed}: a switch node at {:.0} m sits within {lead:.0} m of an open span",
                    sw.frog_s
                );
            }
            for seg in track.segments() {
                for h in &seg.hazards {
                    match h.kind {
                        HazardKind::SideObstacle { .. } => assert!(
                            space.allows_side_obstacle(h.s0, h.s1),
                            "seed {seed}: a side obstacle at {:.0}–{:.0} m in an open span",
                            h.s0,
                            h.s1
                        ),
                        // User, 2026-12-18: no dead end in a hall.
                        HazardKind::DeadEnd => assert!(
                            space.allows_dead_end(h.s1),
                            "seed {seed}: a Trap's rails end at {:.0} m in a hall",
                            h.s1
                        ),
                        HazardKind::OneSidedGap { .. } | HazardKind::FullGap
                            if space.open_at((h.s0 + h.s1) * 0.5).is_some() =>
                        {
                            gaps_in_spans += 1;
                        }
                        _ => {}
                    }
                }
            }
            caverns_crossed += space
                .open_spans(0.0, track.s_end().unwrap_or(0.0))
                .iter()
                .filter(|sp| sp.kind == SpaceKind::Cavern)
                .count();
        }
        assert!(
            caverns_crossed >= 24,
            "{caverns_crossed} caverns over 24 seeds"
        );
        assert!(gaps_in_spans > 0, "no gap ever landed on a bridge");
    }
}
