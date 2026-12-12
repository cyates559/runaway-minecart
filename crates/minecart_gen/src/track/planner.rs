//! The seeded planner (SPEC §5.3), R3 scope: one chain of pieces (switches arrive in R5), planned
//! only at **segment-entry events** to a horizon `H = max(horizon_min, horizon_time · v_hi)`
//! past the end of the segment just entered. Every random draw is `hash(seed, segment_id,
//! purpose)` and the only live input is the entry event, so the plan is a pure function of the
//! seed (and, from R5, the choice sequence): the same seed gives the same mine regardless of
//! frame timing.
//!
//! Each candidate piece is integrated with the turtle, given a predicted speed band, and then
//! has to pass every rejection rule of §5.3: the speed floor and ceiling, "airborne only on
//! straights" (airtime pieces land inside themselves, everything else stays pressed on at
//! `v_hi`), curve survivability with braking and line of sight, the helix rule and the clearance
//! hash. The first candidate that passes is committed.

use std::collections::VecDeque;

use glam::DVec3;

use super::clearance::ClearanceHash;
use super::flight::{first_lift_off, simulate_flight};
use super::graph::{Band, Node, NodeId, NodeKind, Segment, SegmentId, SegmentInfo, Track};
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
}

impl Reject {
    pub const ALL: [Reject; 8] = [
        Reject::Geometry,
        Reject::SpeedFloor,
        Reject::TooFast,
        Reject::LiftInTurn,
        Reject::FlightExits,
        Reject::Survivability,
        Reject::LineOfSight,
        Reject::Clearance,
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
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanStats {
    pub segments: u64,
    pub candidates: u64,
    /// Indexed like [`Reject::ALL`].
    pub rejections: [u64; 8],
    /// Pieces committed from the fallback list (all checks passed, but not a drawn candidate).
    pub fallbacks: u64,
    /// Pieces committed without passing the checks. Must stay zero; the tests assert it.
    pub forced: u64,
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
}

/// What a candidate is drawn against.
#[derive(Clone, Copy, Debug)]
struct Ctx {
    d: f64,
    friction_scale: f64,
    pitch: f64,
    band: Band,
    prev: Option<Piece>,
}

#[derive(Clone, Debug)]
pub struct Planner {
    seed: u64,
    pub params: PlanParams,
    pub model: SpeedModel,
    hash: ClearanceHash,
    cursor: TurtleState,
    /// Id of the last committed segment (the leaf); the next id is `child_id(leaf, 0)`.
    leaf_id: u64,
    leaf_band: Band,
    /// The speed floor applies once `v_lo` has first exceeded `v_min_plan` (the run starts at
    /// rest).
    floor_armed: bool,
    index: u64,
    prev_piece: Option<Piece>,
    /// Recently planned samples (a few hundred metres), for the line-of-sight test.
    recent: VecDeque<Sample>,
    last_entered: Option<SegmentId>,
    pub stats: PlanStats,
}

/// How much planned track the line-of-sight test can look back over, metres.
const RECENT_LEN: f64 = 400.0;
/// Samples kept in the clearance hash: every n-th (0.5 m).
const HASH_STRIDE: usize = 2;
/// Candidate purposes.
const PURPOSE_ROOT: u64 = fnv1a("root");
const PURPOSE_CANDIDATE: u64 = fnv1a("candidate");
const PURPOSE_NODE: u64 = fnv1a("node");

impl Planner {
    pub fn new(seed: u64, params: PlanParams) -> Self {
        Self::with_model(seed, params, SpeedModel::default())
    }

    pub fn with_model(seed: u64, params: PlanParams, model: SpeedModel) -> Self {
        let pitch0 = params.pitch_base(0.0);
        Self {
            seed,
            params,
            model,
            hash: ClearanceHash::new(params.clearance),
            cursor: TurtleState::new(DVec3::ZERO, 0.0, pitch0),
            leaf_id: hash3(seed, 0, PURPOSE_ROOT),
            leaf_band: Band {
                lo: params.v_start,
                hi: params.v_start,
            },
            floor_armed: false,
            index: 0,
            prev_piece: None,
            recent: VecDeque::new(),
            last_entered: None,
            stats: PlanStats::default(),
        }
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Arc length at which the next segment starts.
    pub fn cursor_s(&self) -> f64 {
        self.cursor.s
    }

    /// Predicted band at the end of the last planned segment.
    pub fn leaf_band(&self) -> Band {
        self.leaf_band
    }

    pub fn clearance_samples(&self) -> usize {
        self.hash.len()
    }

    /// The segment-entry rule (SPEC §5.3 "When it runs"). Call every step with the cart's arc
    /// length: plants the first segment on an empty track, and whenever the cart is on a
    /// segment it has not been on before, extends the track to `H` past that segment's end.
    /// Returns the ids added, in order.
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
        while self.cursor.s < goal {
            let seg = self.next_segment();
            added.push(seg.id);
            track.push(seg);
        }
        added
    }

    /// Plan straight to `s_goal` regardless of entry events (tests and the `plan` example).
    pub fn plan_to(&mut self, track: &mut Track, s_goal: f64) -> Vec<SegmentId> {
        let mut added = Vec::new();
        if track.is_empty() {
            for seg in self.opening() {
                added.push(seg.id);
                track.push(seg);
            }
        }
        while self.cursor.s < s_goal {
            let seg = self.next_segment();
            added.push(seg.id);
            track.push(seg);
        }
        added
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
                let ctx = self.ctx();
                let ev = self
                    .evaluate(&piece, &ctx)
                    .unwrap_or_else(|_| self.evaluate_unchecked(&piece, &ctx));
                self.commit(piece, ev, false, false)
            })
            .collect()
    }

    fn ctx(&self) -> Ctx {
        let dist = (self.cursor.s - self.params.start_s).max(0.0);
        let d = self.params.difficulty(dist);
        Ctx {
            d,
            friction_scale: self.params.friction_scale(d),
            pitch: self.cursor.pitch,
            band: self.leaf_band,
            prev: self.prev_piece,
        }
    }

    fn next_id(&self) -> u64 {
        child_id(self.leaf_id, 0)
    }

    /// Draw candidates until one passes; fall back to a fixed list, and as a last resort force
    /// a short straight (counted, never expected).
    fn next_segment(&mut self) -> Segment {
        let id = self.next_id();
        let ctx = self.ctx();
        for k in 0..self.params.max_candidates {
            let mut rng = Rng::new(self.seed, id, child_id(PURPOSE_CANDIDATE, k as u64));
            let piece = self.draw_candidate(&mut rng, &ctx, k);
            self.stats.candidates += 1;
            match self.evaluate(&piece, &ctx) {
                Ok(ev) => return self.commit(piece, ev, false, false),
                Err(r) => self.stats.rejections[r as usize] += 1,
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
            if let Ok(ev) = self.evaluate(&piece, &ctx) {
                self.stats.fallbacks += 1;
                return self.commit(piece, ev, true, false);
            }
        }
        let piece = Piece::Straight { len: 30.0 };
        let ev = self.evaluate_unchecked(&piece, &ctx);
        self.stats.forced += 1;
        self.commit(piece, ev, true, true)
    }

    fn commit(&mut self, piece: Piece, ev: Eval, fallback: bool, forced: bool) -> Segment {
        let id = SegmentId(self.next_id());
        let start_node = Node {
            id: NodeId(child_id(self.leaf_id, PURPOSE_NODE)),
            kind: NodeKind::Continue,
        };
        let end_node = Node {
            id: NodeId(child_id(id.0, PURPOSE_NODE)),
            kind: NodeKind::Continue,
        };
        let ctx = self.ctx();
        let info = SegmentInfo {
            index: self.index,
            d: ctx.d,
            friction_scale: ctx.friction_scale,
            band_start: ev.bands[0],
            band_end: *ev.bands.last().unwrap(),
            window: ev.window,
            window_s: ev.samples[ev.window_at].s,
            window_band: ev.bands[ev.window_at],
            flight: ev.flight,
            forced,
        };
        if fallback {
            self.stats.fallbacks += 0;
        }
        let seg = Segment {
            id,
            piece,
            samples: ev.samples,
            start_node,
            end_node,
            info,
        };
        self.hash.insert_segment(&seg, HASH_STRIDE);
        for smp in &seg.samples {
            self.recent.push_back(*smp);
        }
        while self
            .recent
            .front()
            .is_some_and(|f| f.s < ev.end.s - RECENT_LEN)
        {
            self.recent.pop_front();
        }
        self.cursor = ev.end;
        self.leaf_band = info.band_end;
        self.floor_armed = ev.floor_armed;
        self.prev_piece = Some(piece);
        self.leaf_id = id.0;
        self.index += 1;
        self.stats.segments += 1;
        seg
    }

    /// Integrate without checks (the first straight, the forced fallback).
    fn evaluate_unchecked(&self, piece: &Piece, ctx: &Ctx) -> Eval {
        let (samples, end) = Turtle::integrate(self.cursor, piece);
        let bands = self.model.integrate(&samples, ctx.band, ctx.friction_scale);
        let floor_armed = self.floor_armed || bands.iter().any(|b| b.lo >= self.params.v_min_plan);
        Eval {
            samples,
            end,
            bands,
            floor_armed,
            window: None,
            window_at: 0,
            flight: None,
        }
    }

    /// Every rejection rule of SPEC §5.3, cheapest first.
    fn evaluate(&self, piece: &Piece, ctx: &Ctx) -> Result<Eval, Reject> {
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

        let (samples, end) = Turtle::integrate(self.cursor, piece);
        let bands = self.model.integrate(&samples, ctx.band, ctx.friction_scale);

        // Speed floor (armed once v_lo has exceeded it) and ceiling.
        let mut floor_armed = self.floor_armed;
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
            if needs_brake && !self.start_visible(&samples[0], t_react * bands[0].hi) {
                return Err(Reject::LineOfSight);
            }
        }

        // Clearance against existing track, and against the piece itself (helices).
        for (i, smp) in samples.iter().enumerate().step_by(HASH_STRIDE) {
            if self
                .hash
                .conflict(smp.frame.pos, smp.s, p.clearance, p.clearance_path_skip)
                .is_some()
            {
                return Err(Reject::Clearance);
            }
            for other in samples[..i].iter().step_by(HASH_STRIDE) {
                if smp.s - other.s >= p.clearance_path_skip
                    && smp.frame.pos.distance(other.frame.pos) < p.clearance
                {
                    return Err(Reject::Clearance);
                }
            }
        }

        Ok(Eval {
            samples,
            end,
            bands,
            floor_armed,
            window,
            window_at,
            flight,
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

    /// Is the start of a candidate visible from `dist` metres back along the path (plus the
    /// camera's offset)? Early in a run the look-back is clipped to the planned track.
    fn start_visible(&self, start: &Sample, dist: f64) -> bool {
        let p = &self.params;
        let s_eye = start.s - dist - p.eye_back;
        let Some(first) = self.recent.front() else {
            return true;
        };
        let s_eye = s_eye.max(first.s);
        let i0 = self.recent.partition_point(|smp| smp.s < s_eye);
        let path: Vec<Sample> = self.recent.range(i0..).copied().collect();
        if path.len() < 2 {
            return true;
        }
        let eye_frame = path[0].frame;
        let eye = eye_frame.pos + level_up(eye_frame.tangent) * p.eye_up;
        let target = start.frame.pos + level_up(start.frame.tangent) * 1.0;
        visible_through_tube(&path, eye, target, p.tube_radius, p.tube_axis_height, 0.3)
    }

    /// Draw candidate `k` for the next segment. Weights and parameter ranges come from the
    /// difficulty and from what the plan needs (steer the pitch toward `pitch_base(d)`, slow
    /// down when near `v_max_plan`, speed up when near the floor).
    fn draw_candidate(&self, rng: &mut Rng, ctx: &Ctx, k: usize) -> Piece {
        let p = &self.params;
        let d = ctx.d;
        let deg = f64::to_radians;
        let lerp = |a: f64, b: f64| a + (b - a) * d;
        let pitch_err = p.pitch_base(d) - ctx.pitch;
        let too_fast = ctx.band.hi > 0.85 * p.v_max_plan;
        let slow = ctx.band.lo < p.v_climb_min.max(2.0 * p.v_min_plan);

        if pitch_err.abs() > deg(1.0) && (k == 0 || k % 3 == 2) {
            return Piece::Grade {
                len: rng.range(30.0, 60.0),
                pitch_delta: pitch_err.clamp(-deg(3.0), deg(3.0)) + rng.range(-deg(0.5), deg(0.5)),
            };
        }
        let same = |name: &str| ctx.prev.is_some_and(|pp| pp.name() == name);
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
                angle: rng.sign() * rng.range(deg(25.0), lerp(deg(90.0), deg(130.0))),
                bank_in: 0.0,
            },
            2 => Piece::SBend {
                radius: rng.range(lerp(50.0, 30.0), lerp(120.0, 70.0)),
                angle: rng.sign() * rng.range(deg(25.0), deg(50.0)),
                straight_len: rng.range(10.0, 30.0),
            },
            3 => {
                let radius = rng.range(lerp(60.0, 25.0), lerp(160.0, 70.0));
                let ideal = (ctx.band.lo * ctx.band.lo / radius / self.model.gravity).atan();
                Piece::BankedSweeper {
                    radius,
                    angle: rng.sign() * rng.range(deg(30.0), lerp(deg(100.0), deg(140.0))),
                    bank: (ideal * rng.range(0.6, 1.3)).clamp(deg(8.0), p.bank_max),
                    bank_ease: rng.range(10.0, 16.0),
                }
            }
            4 => Piece::AdverseBank {
                radius: rng.range(lerp(70.0, 35.0), lerp(150.0, 80.0)),
                angle: rng.sign() * rng.range(deg(30.0), deg(80.0)),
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
                    angle: rng.sign() * turns * std::f64::consts::TAU,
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

    fn hashes(track: &Track) -> Vec<u64> {
        track.segments().map(Segment::geometry_hash).collect()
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

    /// SPEC §14 track-continuity tests, over many seeds (TESTING.md §3).
    #[test]
    fn planned_tracks_satisfy_every_invariant() {
        let seeds: u64 = std::env::var("MINECART_SEEDS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(40);
        let params = PlanParams::default();
        let model = SpeedModel::default();
        let mut total_pieces = 0;
        let mut kinds = std::collections::BTreeMap::new();
        for seed in 1..=seeds {
            let (planner, track) = plan(seed, 4000.0);
            assert_eq!(
                planner.stats.forced, 0,
                "seed {seed}: forced pieces {:?}",
                planner.stats
            );
            let segs: Vec<_> = track.segments().collect();
            total_pieces += segs.len();
            for seg in &segs {
                *kinds.entry(seg.piece.name()).or_insert(0usize) += 1;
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
                    if let Some((s_lift, s_land)) = seg.info.flight {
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
                    assert!(seg.info.window_s >= seg.s_start() && seg.info.window_s <= seg.s_end());
                }
            }
            // Curvature continuity across the whole chain, and bank zero at the joins.
            let all: Vec<&Sample> = segs.iter().flat_map(|s| s.samples.iter()).collect();
            for w in all.windows(2) {
                let dk = (w[1].frame.curvature - w[0].frame.curvature).length();
                // 0.0125 per 0.25 m sample = 0.05 /m² of curvature rate. Joins are exact; the
                // steepest in-piece ramp is a high-difficulty crest apex (≈ 0.0101 on seed 28
                // with the R4 opening), which is a smooth trapezoid by construction.
                assert!(
                    dk < 0.0125,
                    "seed {seed}: curvature jump {dk} at s={}",
                    w[1].s
                );
            }
            for w in segs.windows(2) {
                let a = w[0].samples.last().unwrap().frame;
                let b = w[1].samples[0].frame;
                assert!(a.pos.abs_diff_eq(b.pos, 1e-9));
                assert!(a.up.abs_diff_eq(b.up, 1e-9));
            }
            // Clearance: any two samples ≥ path_skip apart along the path are ≥ clearance apart.
            let coarse: Vec<(f64, DVec3)> =
                all.iter().step_by(4).map(|s| (s.s, s.frame.pos)).collect();
            for (i, (sa, pa)) in coarse.iter().enumerate() {
                for (sb, pb) in &coarse[i + 1..] {
                    if sb - sa >= params.clearance_path_skip {
                        let dist = pa.distance(*pb);
                        assert!(
                            dist >= params.clearance - 1e-6,
                            "seed {seed}: {dist:.2} m between s={sa:.0} and s={sb:.0}"
                        );
                    }
                }
            }
            // It keeps going down.
            assert!(
                track.eval(3900.0).unwrap().pos.y < -150.0,
                "seed {seed} does not descend"
            );
        }
        eprintln!("{seeds} seeds, {total_pieces} pieces: {kinds:?}");
        // The catalog is actually used.
        for kind in [
            "Straight",
            "Arc",
            "S-bend",
            "Banked sweeper",
            "Drop",
            "Helix",
            "Crest",
        ] {
            assert!(
                kinds.contains_key(kind),
                "no {kind} in {seeds} seeds: {kinds:?}"
            );
        }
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
        let early: Vec<_> = track.segments().filter(|s| s.s_start() < 1500.0).collect();
        let late: Vec<_> = track.segments().filter(|s| s.s_start() > 6000.0).collect();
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
        // UPDATE_GOLDEN=1 when a planner change is intended.
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/golden/planner_seeds.txt");
        let mut lines = Vec::new();
        for seed in [1u64, 2, 3, 7, 42, 1234, 99991] {
            let (_, track) = plan(seed, 2000.0);
            let h = hashes(&track)
                .iter()
                .fold(0u64, |acc, x| crate::rng::mix64(acc ^ x));
            lines.push(format!("{seed} {h:016x} {}", track.segments().count()));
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
