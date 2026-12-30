//! Cart simulation (SPEC §4). The along-track sim of §4.4 (gravity, rolling resistance with the
//! two-wheel multiplier, scrub from the unbalanced roll moment, drag, brake, all friction scaled
//! by the planner's `friction_scale`), the §4.3 cross-section roll body (weight shift
//! spring-damper, four-wheel → two-wheel transition, one-sided rail constraints with
//! low-restitution landing, rail catch over gaps, tip-over at `φ_fail`, the [`RollMode`]s), and
//! since R3 the §4.5 **Airborne** mode: lift-off when `f_u ≥ 0`, ballistic flight with free roll
//! that the lean can still steer, and landing back onto the rails (or a `BadLanding` derail).
//! Bevy-free, f64.
//!
//! # Cross-section conventions
//!
//! Everything in the cross-section is in the track frame: `x` along `right`, `y` along `up`,
//! origin on the rail plane between the rails. Roll `φ > 0` lifts the **left** wheels (the cart
//! pivots on the right rail at `x = +b`); `φ < 0` is the mirror. A positive `φ` is therefore a
//! **clockwise** rotation seen from behind the cart (`+x` right, `+y` up), which is the opposite
//! sign from the usual counter-clockwise rotation matrix. The torque formula below is written in
//! that convention (the spec's `cross2` has the other sign, see `notes/OPEN_QUESTIONS.md`):
//! on a straight, `y > b` gives `φ̇ > 0`.

use glam::{DQuat, DVec3};
use minecart_gen::track::{
    ballistic_step, cart_hits_rect, BlockKind, Frame, HazardKind, RailsAt, Track,
};

pub mod bot;
pub mod runaway;

pub use runaway::{Runaway, RunawayEvent, RunawayParams, RunawayPhase};

/// How far from the centre line a side obstacle's rectangle reaches (into the tunnel wall).
pub const OBSTACLE_OUTER: f64 = 3.5;

/// How two-wheeling is controlled (SPEC §4.3 "Roll mode"). The user settled the structure on
/// 2026-12-04: `Kinematic` is the easy mode, `Physical` the hard mode, and `Assisted` stays in
/// the code as a dev experiment (a player cannot pick it). The numbers behind each
/// mode are provisional and tuned in play through R8.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RollMode {
    /// Raw inverted pendulum: the player balances by modulating the weight shift. **Hard.**
    #[default]
    Physical,
    /// The pendulum plus a torque `−k_assist·(φ − φ_balance)` that slows the fall-over.
    /// Dev only (the user found it "too muted"); kept because `k_assist` is also the spec's
    /// fallback knob for `Physical`.
    Assisted,
    /// Lean drives `φ` directly: `φ_target` is a smoothed function of how far the effective
    /// gravity line falls outside the rails; tip-over, landings and gap outcomes stay physical.
    /// **Easy.**
    Kinematic,
}

impl RollMode {
    /// From the hardest to the easiest.
    pub const ALL: [RollMode; 3] = [RollMode::Physical, RollMode::Assisted, RollMode::Kinematic];
    /// The modes a player can pick (easy and hard, on the pause screen).
    pub const PLAYER: [RollMode; 2] = [RollMode::Kinematic, RollMode::Physical];

    /// The next player-facing mode; from the dev-only `Assisted` it goes to `Physical`.
    pub fn next(self) -> Self {
        match self {
            RollMode::Kinematic => RollMode::Physical,
            RollMode::Physical | RollMode::Assisted => RollMode::Kinematic,
        }
    }

    /// The easier one of the two.
    pub fn easier(self, other: Self) -> Self {
        // `ALL` goes from the hardest to the easiest.
        let ease = |mode| Self::ALL.iter().position(|m| *m == mode);
        if ease(other) > ease(self) {
            other
        } else {
            self
        }
    }

    /// Name plus the difficulty it stands for, for the HUD and the panel.
    pub fn label(self) -> &'static str {
        match self {
            RollMode::Physical => "Physical (hard)",
            RollMode::Assisted => "Assisted (dev only)",
            RollMode::Kinematic => "Kinematic (easy)",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            RollMode::Physical => "Physical",
            RollMode::Assisted => "Assisted",
            RollMode::Kinematic => "Kinematic",
        }
    }
}

/// Physics constants from SPEC §16, per unit mass. All live-editable from the tuning panel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimParams {
    pub gravity: f64,
    /// Rolling resistance `c_rr`.
    pub c_rr: f64,
    /// Two-wheel rolling-resistance multiplier `k_2w` (< 1: two wheels roll easier).
    pub k_2w: f64,
    /// Scrub `c_scrub` per unit of unbalanced moment.
    pub c_scrub: f64,
    /// Two-wheel flange scrub `c_tilt` per unit normal load: the tilted pair grinds its flanges
    /// along the rail. Default `c_rr · (1 − k_2w)`, so two wheels roll exactly as fast as a
    /// balanced four-wheel cart (user, 2026-12-12: no speed boost from two-wheeling).
    pub c_tilt: f64,
    /// Air drag `c_drag`.
    pub c_drag: f64,
    /// Brake shoe `μ_brake`.
    pub mu_brake: f64,

    /// Gauge half-width `b`.
    pub b: f64,
    /// Centre-of-mass height `h` above the rail plane.
    pub h: f64,
    /// Roll radius of gyration `r_g` about the centre of mass.
    pub r_g: f64,
    /// Roll damping `c_roll`.
    pub c_roll: f64,
    /// Balance assist `k_assist` (used in [`RollMode::Assisted`] only).
    pub k_assist: f64,
    /// Max weight shift `y_max` (must exceed `b`).
    pub y_max: f64,
    /// Weight-shift spring `k_w` and damping `c_w`.
    pub k_w: f64,
    pub c_w: f64,
    /// Tip-over angle `φ_fail`, radians.
    pub phi_fail: f64,
    /// Landing restitution `e_land`.
    pub e_land: f64,
    /// Rail catch depth `rail_catch` (≈ flange height).
    pub rail_catch: f64,
    /// Max roll at which an airborne cart may land, radians (SPEC §16 `φ_land`).
    pub phi_land: f64,
    /// Landing tolerance `land_tol` (SPEC §4.5; was `lateral_tol`): how far beside, or below,
    /// the rails the cart may come down and still reattach.
    pub land_tol: f64,
    /// Airborne roll authority: roll acceleration at full lean, rad/s² (R3 default; the spec
    /// only says "the weight shift keeps working so the player can fix φ before landing").
    pub k_air: f64,
    /// `friction_scale(d)` from the planner (SPEC §5.3); the app sets it from the segment the
    /// cart is on. 1 on hand-built tracks.
    pub friction_scale: f64,

    pub roll_mode: RollMode,
    /// Kinematic: roll at `|x_eff| = y_max`, radians.
    pub kin_phi_max: f64,
    /// Kinematic: `|x_eff|` below which the cart stays on four wheels, metres.
    pub kin_deadband: f64,
    /// Kinematic: first-order smoothing rate toward `φ_target`, per second.
    pub kin_rate: f64,
    /// `Kinematic` only: the roll a full lean reaches **in the air**, radians. Kept under
    /// `phi_land` so a held lean lands on one rail instead of crashing (user, R4 check-in).
    pub kin_air_phi_max: f64,
}

impl Default for SimParams {
    fn default() -> Self {
        Self {
            gravity: 9.81,
            c_rr: 0.012,
            k_2w: 0.8,
            c_scrub: 0.05,
            c_tilt: 0.0024,
            c_drag: 0.0025,
            mu_brake: 0.45,
            b: 0.45,
            h: 0.55,
            r_g: 0.6,
            c_roll: 1.5,
            k_assist: 5.0,
            y_max: 0.6,
            k_w: 40.0,
            c_w: 9.0,
            phi_fail: 45.0_f64.to_radians(),
            e_land: 0.1,
            rail_catch: 0.05,
            phi_land: 25.0_f64.to_radians(),
            land_tol: 0.3,
            k_air: 1.0,
            friction_scale: 1.0,
            roll_mode: RollMode::Physical,
            kin_phi_max: 30.0_f64.to_radians(),
            kin_deadband: 0.15,
            kin_rate: 8.0,
            kin_air_phi_max: 18.0_f64.to_radians(),
        }
    }
}

impl SimParams {
    pub fn gravity_vec(&self) -> DVec3 {
        DVec3::new(0.0, -self.gravity, 0.0)
    }

    /// Weight shift that balances roll `φ` on `pivot` under the specific force `(f_r, f_u)`
    /// (SPEC §4.3: `y_bal = p − h·tan(φ + θ)` with `θ = atan2(f_r, −f_u)`). Returns `None` when
    /// no lean within `±y_max` balances, i.e. the pose is not holdable.
    pub fn balance_lean(&self, phi: f64, pivot: Pivot, f_r: f64, f_u: f64) -> Option<f64> {
        let p = pivot.x(self.b)?;
        let theta = f_r.atan2(-f_u);
        let a = phi + theta;
        if a.abs() >= std::f64::consts::FRAC_PI_2 {
            return None;
        }
        let y = p - self.h * a.tan();
        (y.abs() <= self.y_max).then_some(y)
    }

    /// Roll angle at which the centre of mass sits over the pivot along the effective gravity,
    /// for the current weight shift. Negative (for a right pivot) means "already past balance".
    pub fn balance_angle(&self, y: f64, pivot_x: f64, f_r: f64, f_u: f64) -> f64 {
        // Angles are clockwise from +y (see the module docs).
        let dir = (-f_r).atan2(-f_u);
        dir - (y - pivot_x).atan2(self.h)
    }

    /// Centre of mass relative to the pivot, rotated by `φ` (clockwise-positive).
    pub fn com(&self, y: f64, pivot_x: f64, phi: f64) -> (f64, f64) {
        let dx = y - pivot_x;
        let (s, c) = phi.sin_cos();
        (dx * c + self.h * s, -dx * s + self.h * c)
    }
}

/// Player input for one step.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct CartInput {
    /// Lean `u ∈ [-1, 1]`: the target weight shift is `u · y_max`.
    pub lean: f64,
    /// Brake `β ∈ [0, 1]`.
    pub brake: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    OnRail,
    Airborne,
    Derailed,
}

/// Which rail(s) the cart rests on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Pivot {
    #[default]
    Both,
    /// Pivoting on the left rail (`x = −b`): the right wheels are up, `φ < 0`.
    Left,
    /// Pivoting on the right rail (`x = +b`): the left wheels are up, `φ > 0`.
    Right,
}

impl Pivot {
    /// Pivot x position, `None` on four wheels.
    pub fn x(self, b: f64) -> Option<f64> {
        match self {
            Pivot::Both => None,
            Pivot::Left => Some(-b),
            Pivot::Right => Some(b),
        }
    }

    /// Sign of `φ` while on this pivot (+1 right, −1 left, 0 both).
    pub fn sign(self) -> f64 {
        match self {
            Pivot::Both => 0.0,
            Pivot::Left => -1.0,
            Pivot::Right => 1.0,
        }
    }
}

/// Which rails exist at the cart's `s` (R6 gaps remove one or both).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rails {
    pub left: bool,
    pub right: bool,
}

impl From<RailsAt> for Rails {
    fn from(r: RailsAt) -> Self {
        Rails {
            left: r.left,
            right: r.right,
        }
    }
}

impl Rails {
    pub const BOTH: Rails = Rails {
        left: true,
        right: true,
    };
    pub const NONE: Rails = Rails {
        left: false,
        right: false,
    };

    /// Is the rail the cart pivots on present?
    fn pivot_side(self, pivot: Pivot) -> bool {
        match pivot {
            Pivot::Right => self.right,
            Pivot::Left => self.left,
            Pivot::Both => self.left && self.right,
        }
    }

    /// Is the rail on the side the lifted wheels would land on present?
    fn landing_side(self, pivot: Pivot) -> bool {
        match pivot {
            Pivot::Right => self.left,
            Pivot::Left => self.right,
            Pivot::Both => true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DerailCause {
    /// `|φ| > φ_fail` with the wheels above the rail plane.
    TipOver,
    /// Rotated into a one-sided gap past `φ_fail`.
    FellInGap,
    /// A gap's rail resumed with the wheels more than `rail_catch` below it.
    RailEnd,
    /// Came down from a flight beside the rails, too far below them, or rolled past `φ_land`.
    BadLanding,
    /// Came down inside a full gap (too slow to clear it, SPEC §7.2).
    MissedGap,
    /// Ran off the end of the rails at a dead end (SPEC §4.5, §5.4: a Trap's collapsed end).
    RanOffEnd,
    /// The cart's section met a side obstacle (SPEC §7.2, R7): not dodged, or not far enough.
    HitObstacle,
    /// Ran into a Trap's buffer stop (R7).
    HitBufferStop,
    /// Ran into a Trap's rockfall across the rails (R7).
    HitRockfall,
    /// Ran onto the rails a boulder mangled, and into it (round `obstacles`).
    HitBoulder,
    /// Ran into a cart full of TNT that closes the track (round `tnt-cart`).
    HitTntCart,
    /// The wheels met rocks fallen on one rail: not lifted over them (round `obstacles`).
    HitRocks,
    /// A runaway cart caught up from behind (SPEC §7.6, R7).
    Rammed,
}

impl DerailCause {
    /// Player-facing wording.
    pub fn phrase(self) -> &'static str {
        match self {
            DerailCause::TipOver => "tipped over",
            DerailCause::FellInGap => "fell into the gap",
            DerailCause::RailEnd => "hit the end of the rail",
            DerailCause::BadLanding => "crashed on landing",
            DerailCause::MissedGap => "fell short of the far rails",
            DerailCause::RanOffEnd => "ran off the end of the track",
            DerailCause::HitObstacle => "hit the beam",
            DerailCause::HitBufferStop => "hit the buffer stop",
            DerailCause::HitRockfall => "ran into the rockfall",
            DerailCause::HitBoulder => "ran into the boulder",
            DerailCause::HitTntCart => "ran into the TNT cart",
            DerailCause::HitRocks => "hit the fallen rocks",
            DerailCause::Rammed => "rammed by a runaway cart",
        }
    }
}

/// The cart's state while [`Mode::Airborne`] (SPEC §4.5): a point mass (the rail-plane point
/// between the wheels) plus the body's orientation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirState {
    /// World position of the rail-plane reference point.
    pub pos: DVec3,
    pub vel: DVec3,
    /// Orientation of the unrolled body at lift-off (track frame there).
    pub rot0: DQuat,
    /// Pitch rate carried over from the track's vertical curvature at lift-off, rad/s
    /// (negative = nose down). The body keeps rotating at it: angular momentum is conserved.
    pub pitch_rate: f64,
    /// Seconds in the air.
    pub time: f64,
    /// Height of the reference point above the track at the cart's `s`, last step.
    pub height: f64,
}

impl AirState {
    /// Orientation of the unrolled body now.
    pub fn rotation(&self) -> DQuat {
        self.rot0 * DQuat::from_rotation_x(self.pitch_rate * self.time)
    }
}

/// Cart state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CartState {
    pub mode: Mode,
    /// Arc length along the chosen path, metres.
    pub s: f64,
    /// Along-track speed, m/s. Negative means rolling backward.
    pub v: f64,
    /// Furthest `s` reached (SPEC §11 distance score).
    pub s_max: f64,
    /// Lateral weight shift `y` and its rate, metres (+ right).
    pub y: f64,
    pub y_dot: f64,
    /// Roll `φ` (clockwise from behind, + lifts the left wheels) and its rate.
    pub phi: f64,
    pub phi_dot: f64,
    pub pivot: Pivot,
    /// Why the cart derailed, once it has.
    pub derail_cause: Option<DerailCause>,
    /// Flight state while airborne (kept after a `BadLanding` so the crash site is known).
    pub air: Option<AirState>,
    /// Set by a landing, cleared by the next on-rail step: the hysteresis of SPEC §4.5 (a
    /// cart never re-enters Airborne in the step it landed).
    pub just_landed: bool,
}

impl CartState {
    /// On the rails at `s`, rolling at `v` (the run's push-off start).
    pub fn at_speed(s: f64, v: f64) -> Self {
        Self {
            v,
            ..Self::at_rest(s)
        }
    }

    pub fn at_rest(s: f64) -> Self {
        Self {
            mode: Mode::OnRail,
            s,
            v: 0.0,
            s_max: s,
            y: 0.0,
            y_dot: 0.0,
            phi: 0.0,
            phi_dot: 0.0,
            pivot: Pivot::Both,
            derail_cause: None,
            air: None,
            just_landed: false,
        }
    }

    pub fn on_two_wheels(&self) -> bool {
        self.pivot != Pivot::Both
    }

    pub fn airborne(&self) -> bool {
        self.mode == Mode::Airborne
    }
}

/// Diagnostics from one step, for the HUD, camera and debug gizmos.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepReport {
    /// Specific force along `n_up` (negative = pressed into the track).
    pub f_u: f64,
    /// Specific force along `r`.
    pub f_r: f64,
    /// Normal load `N = max(0, −f_u)` used for friction.
    pub normal: f64,
    /// Acceleration along the track this step, m/s².
    pub accel: f64,
    /// Where the effective-gravity line through the centre of mass meets the rail plane.
    pub x_eff: f64,
    /// Unbalanced moment carried by the rails on four wheels (0 on two).
    pub m_unbalanced: f64,
    /// Scrub deceleration this step, m/s².
    pub scrub: f64,
    /// Centre of mass in the cross-section (track frame, origin between the rails).
    pub com: (f64, f64),
    /// The balance angle for the current lean, when on two wheels.
    pub phi_balance: Option<f64>,
    /// Kinematic mode's current roll target.
    pub phi_target: Option<f64>,
    /// Wheels lifted this step.
    pub lifted: Option<Pivot>,
    /// Lifted wheels came down this step, with the impact angular speed (rad/s).
    pub landed: Option<f64>,
    /// The cart left the rails this step.
    pub derailed: Option<DerailCause>,
    /// True when the track had no frame at the cart's `s` (the chain was not extended far enough).
    pub off_track: bool,
    /// The cart lifted off this step (SPEC §4.5).
    pub lifted_off: bool,
    /// The cart came down from a flight this step, with the normal impact speed (m/s).
    pub landed_air: Option<f64>,
    /// Height above the track while airborne, metres.
    pub height: f64,
    /// The rails under the cart this step (R6 gaps).
    pub rails: Rails,
}

impl Default for StepReport {
    fn default() -> Self {
        Self {
            f_u: 0.0,
            f_r: 0.0,
            normal: 0.0,
            accel: 0.0,
            x_eff: 0.0,
            m_unbalanced: 0.0,
            scrub: 0.0,
            com: (0.0, 0.0),
            phi_balance: None,
            phi_target: None,
            lifted: None,
            landed: None,
            derailed: None,
            off_track: false,
            lifted_off: false,
            landed_air: None,
            height: 0.0,
            rails: Rails::BOTH,
        }
    }
}

/// The lean that chooses a branch at a switch (SPEC §5.4 as rebuilt 2026-12-12, re-based on
/// the input in R6): the lean **past the balance point**, positive = right, as a fraction of
/// `y_max`, read from the player's input `u` rather than from the weight shift. On four wheels
/// it is where the effective-gravity line *would* meet the rail plane once the weight shift
/// has followed the stick (`u·y_max − h·f_r/f_u`): on a straight that is the stick itself, in
/// a curve it is zero for a lean that exactly balances the curve. Reading the input instead of
/// `x_eff` removes the weight-shift spring's ≈ 0.2 s lag, which made a lean held out of a curve
/// read as a choice toward the inside and a late lean not register at all (R6 play-test). On
/// two wheels it is the pivot side (±1): lifting wheels is as committed as a lean gets. The
/// same quantity drives the scrub sparks, so "sparks fly" and "this lean counts" coincide.
pub fn choice_signal(state: &CartState, report: &StepReport, params: &SimParams, u: f64) -> f64 {
    match state.pivot {
        Pivot::Right => 1.0,
        Pivot::Left => -1.0,
        Pivot::Both => {
            let shift = if report.f_u < -1e-6 {
                params.h * report.f_r / report.f_u
            } else {
                0.0
            };
            ((u.clamp(-1.0, 1.0) * params.y_max - shift) / params.y_max).clamp(-1.5, 1.5)
        }
    }
}

/// Advance the cart by `dt` seconds on `track`.
pub fn step(
    state: &mut CartState,
    input: &CartInput,
    params: &SimParams,
    track: &Track,
    dt: f64,
) -> StepReport {
    let prev_s_max = state.s_max;
    let mut rails = Rails::BOTH;
    let mut report = match state.mode {
        Mode::Derailed => return StepReport::default(),
        Mode::Airborne => step_airborne(state, input, params, track, dt),
        Mode::OnRail => {
            let Some(frame) = track.eval(state.s) else {
                return StepReport {
                    off_track: true,
                    ..StepReport::default()
                };
            };
            // The rails under the cart (R6 gaps), and where they end if this segment is a
            // dead end (SPEC §4.5: running off the end goes straight to Derailed).
            rails = track.rails_at(state.s).map_or(Rails::BOTH, Rails::from);
            let dead_end = track
                .segment_at(state.s)
                .filter(|seg| seg.ends_dead() && !seg.stub)
                .map(|seg| seg.s_end());
            let mut rep = step_on_frame(state, input, params, &frame, rails, dt);
            if let Some(end) = dead_end {
                if state.mode == Mode::OnRail && state.s >= end - 1e-9 && state.v > 0.0 {
                    state.s = end;
                    state.s_max = state.s_max.max(end);
                    derail(state, &mut rep, DerailCause::RanOffEnd);
                    return rep;
                }
            }
            // Side obstacles and blocks (SPEC §7.2, R7): the cart's section, rolled as it is,
            // against every obstacle rectangle within reach; a block stops the cart where its
            // front meets it.
            if state.mode == Mode::OnRail {
                if let Some(seg) = track.segment_at(state.s) {
                    for hz in &seg.hazards {
                        if !hz.touches(state.s) {
                            continue;
                        }
                        match hz.kind {
                            HazardKind::SideObstacle { .. } => {
                                let rect = hz.obstacle_rect(OBSTACLE_OUTER).unwrap();
                                let pivot_x = state.pivot.x(params.b).unwrap_or(0.0);
                                if cart_hits_rect(state.phi, pivot_x, &rect) {
                                    let cause = if hz.is_fallen_rocks() {
                                        DerailCause::HitRocks
                                    } else {
                                        DerailCause::HitObstacle
                                    };
                                    derail(state, &mut rep, cause);
                                    break;
                                }
                            }
                            HazardKind::Block { kind } if state.s >= hz.s0 && state.v > 0.0 => {
                                state.s = hz.s0;
                                let cause = match kind {
                                    BlockKind::BufferStop => DerailCause::HitBufferStop,
                                    BlockKind::Rockfall => DerailCause::HitRockfall,
                                    BlockKind::Boulder(_) => DerailCause::HitBoulder,
                                    BlockKind::RailsEnd(_) => DerailCause::RanOffEnd,
                                    BlockKind::Tnt(_) => DerailCause::HitTntCart,
                                };
                                derail(state, &mut rep, cause);
                                break;
                            }
                            _ => {}
                        }
                    }
                }
            }
            rep
        }
    };
    // Keep s on the live chain if the end was overrun this step.
    if let Some(end) = track.s_end() {
        if state.s > end {
            state.s = end;
        }
    }
    // (The invariants see the rails the step used: a cart that has just rolled onto a gap on
    // four wheels lifts or pivots on the next step.)
    report.rails = rails;
    check_invariants(state, params, rails, prev_s_max);
    report
}

/// Invariants that must hold after every step (`notes/TESTING.md` §4). Debug-only, so every
/// dev-build play-test doubles as a fuzz run; they never fire in release builds.
fn check_invariants(state: &CartState, params: &SimParams, rails: Rails, prev_s_max: f64) {
    debug_assert!(state.s_max >= prev_s_max, "s_max went backwards");
    debug_assert!(
        state.s.is_finite() && state.v.is_finite() && state.y.is_finite() && state.phi.is_finite(),
        "non-finite state {state:?}"
    );
    debug_assert!(
        state.y.abs() <= 1.5 * params.y_max,
        "weight shift ran away: y = {}",
        state.y
    );
    if state.mode == Mode::OnRail {
        debug_assert!(
            state.phi.abs() <= params.phi_fail + 1e-9,
            "on the rails past φ_fail: {}°",
            state.phi.to_degrees()
        );
        if state.pivot == Pivot::Both {
            debug_assert!(state.phi == 0.0, "four wheels down with φ = {}", state.phi);
            debug_assert!(
                rails.left && rails.right || state.v == 0.0,
                "resting on a missing rail"
            );
        }
    }
    debug_assert!(
        (state.mode == Mode::Airborne) == state.air.is_some() || state.mode == Mode::Derailed,
        "air state does not match the mode"
    );
}

/// Weight shift (§4.3): spring-damper toward `u·y_max`, semi-implicit Euler. Runs on the rails
/// and in the air alike.
fn step_weight_shift(state: &mut CartState, input: &CartInput, params: &SimParams, dt: f64) {
    let u = input.lean.clamp(-1.0, 1.0);
    let y_target = u * params.y_max;
    state.y_dot += (params.k_w * (y_target - state.y) - params.c_w * state.y_dot) * dt;
    state.y += state.y_dot * dt;
}

/// Leave the rails with the track velocity (SPEC §4.5 "Entering").
fn lift_off(state: &mut CartState, frame: &Frame, report: &mut StepReport) {
    let v = state.v;
    // Pitch rate about the body's right axis = v·(κ·up): negative on a convex crest (nose down).
    let pitch_rate = v * frame.curvature.dot(frame.up);
    state.mode = Mode::Airborne;
    state.air = Some(AirState {
        pos: frame.pos,
        vel: frame.tangent * v,
        rot0: frame.rotation(),
        pitch_rate,
        time: 0.0,
        height: 0.0,
    });
    // Roll continues freely about the body; no rail is a pivot any more.
    state.pivot = Pivot::Both;
    report.lifted_off = true;
}

/// Roll below which a landing is flat (four wheels at once), radians.
const LAND_FLAT: f64 = 3.0 * std::f64::consts::PI / 180.0;

/// One airborne step (SPEC §4.5): weight shift and free roll keep running, the point mass
/// flies, `s` advances by the along-track velocity, and the cart reattaches (or derails) when
/// its height above the track at that `s` drops through zero.
fn step_airborne(
    state: &mut CartState,
    input: &CartInput,
    params: &SimParams,
    track: &Track,
    dt: f64,
) -> StepReport {
    let Some(mut air) = state.air else {
        // Inconsistent state; put the cart back on the rails where it is.
        state.mode = Mode::OnRail;
        return StepReport::default();
    };
    let Some(frame_prev) = track.eval(state.s) else {
        return StepReport {
            off_track: true,
            ..StepReport::default()
        };
    };
    step_weight_shift(state, input, params, dt);

    // Free roll: no rail torque; the lean rolls the body (a rider throwing their weight),
    // damped by c_roll. Kinematic mode keeps "lean drives φ" with x_eff = y (f_u = 0).
    // In the air the easy mode's target is capped under φ_land (user decision, R4): a held
    // lean lands on one rail and the pendulum takes over instead of a guaranteed crash.
    let kin_target =
        kinematic_target(params, state.y).clamp(-params.kin_air_phi_max, params.kin_air_phi_max);
    if params.roll_mode == RollMode::Kinematic {
        let k = 1.0 - (-params.kin_rate * dt).exp();
        let new_phi = state.phi + (kin_target - state.phi) * k;
        state.phi_dot = (new_phi - state.phi) / dt;
        state.phi = new_phi;
    } else {
        let torque = params.k_air * (state.y / params.y_max) - params.c_roll * state.phi_dot;
        state.phi_dot += torque / (params.r_g * params.r_g) * dt;
        state.phi += state.phi_dot * dt;
    }

    ballistic_step(
        &mut air.pos,
        &mut air.vel,
        &mut state.s,
        frame_prev.tangent,
        params.gravity,
        dt,
    );
    air.time += dt;
    if state.s > state.s_max {
        state.s_max = state.s;
    }
    let Some(frame) = track.eval(state.s) else {
        state.air = Some(air);
        return StepReport {
            off_track: true,
            ..StepReport::default()
        };
    };
    let rel = air.pos - frame.pos;
    let height = rel.dot(frame.up);
    let lateral = rel.dot(frame.right);
    let v_normal = air.vel.dot(frame.up);
    state.v = air.vel.dot(frame.tangent);
    air.height = height;
    let mut report = StepReport {
        x_eff: state.y,
        com: (state.y, params.h),
        height,
        phi_target: (params.roll_mode == RollMode::Kinematic).then_some(kin_target),
        ..StepReport::default()
    };

    if height <= 0.0 && v_normal < 0.0 {
        // Rails must exist at the landing `s` (SPEC §4.5): inside a full gap the cart keeps
        // falling until it is below the rail plane by more than `land_tol`.
        let rails = track.rails_at(state.s).map_or(Rails::BOTH, Rails::from);
        if rails == Rails::NONE {
            if height < -params.land_tol {
                state.air = Some(air);
                derail(state, &mut report, DerailCause::MissedGap);
                return report;
            }
            state.air = Some(air);
            return report;
        }
        let bad = lateral.abs() > params.land_tol
            || height < -params.land_tol
            || state.phi.abs() >= params.phi_land;
        if bad {
            state.air = Some(air);
            derail(state, &mut report, DerailCause::BadLanding);
            return report;
        }
        // Reattach: normal velocity lost, tangential kept (SPEC §4.5).
        state.mode = Mode::OnRail;
        state.air = None;
        state.just_landed = true;
        report.landed_air = Some(-v_normal);
        if state.phi.abs() < LAND_FLAT {
            state.phi = 0.0;
            state.phi_dot = 0.0;
            state.pivot = Pivot::Both;
        } else {
            // The low side's wheels touch first; the pendulum takes it from there.
            state.pivot = if state.phi > 0.0 {
                Pivot::Right
            } else {
                Pivot::Left
            };
        }
        return report;
    }
    state.air = Some(air);
    report
}

/// The §4.3 + §4.4 integration against a single track frame (useful for tests and for stepping
/// with an analytic track).
pub fn step_on_frame(
    state: &mut CartState,
    input: &CartInput,
    params: &SimParams,
    frame: &Frame,
    rails: Rails,
    dt: f64,
) -> StepReport {
    let g = params.gravity_vec();
    let v = state.v;
    // Specific force f = g − a, a = (dv/dt)·t + v²κ. The tangential part has no component on
    // n_up or r, so f_u and f_r don't need dv/dt.
    let centripetal = v * v * frame.curvature;
    let f_u = g.dot(frame.up) - centripetal.dot(frame.up);
    let f_r = g.dot(frame.right) - centripetal.dot(frame.right);
    let normal = (-f_u).max(0.0);

    let mut report = StepReport {
        f_u,
        f_r,
        normal,
        ..StepReport::default()
    };

    // --- Lift-off (§4.2, §4.5): nothing presses the cart into the track, or there is no track
    // under the wheels at all (a full gap, R6): the cart leaves with its track velocity.
    let no_rails = !rails.left && !rails.right;
    if (f_u >= 0.0 || no_rails) && !state.just_landed {
        step_weight_shift(state, input, params, dt);
        lift_off(state, frame, &mut report);
        return report;
    }
    state.just_landed = false;

    step_weight_shift(state, input, params, dt);

    // --- Roll body.
    // Effective-gravity line through the centre of mass meets the rail plane at x_eff. With no
    // normal load there is no moment either way.
    let x_eff = if f_u < -1e-6 {
        state.y - params.h * f_r / f_u
    } else {
        state.y
    };
    report.x_eff = x_eff;
    let kin_target = kinematic_target(params, x_eff);
    if params.roll_mode == RollMode::Kinematic {
        report.phi_target = Some(kin_target);
    }

    if state.pivot != Pivot::Both && !rails.pivot_side(state.pivot) {
        // On two wheels with the pivot rail gone (a gap on the side the cart rests on): the
        // cart drops straight into it.
        derail(state, &mut report, DerailCause::FellInGap);
    } else if state.pivot == Pivot::Both {
        // A missing rail under resting wheels: the present rail becomes the pivot at once.
        let lift = if !rails.left {
            Some(Pivot::Right)
        } else if !rails.right {
            Some(Pivot::Left)
        } else if params.roll_mode == RollMode::Kinematic {
            if kin_target > 0.0 {
                Some(Pivot::Right)
            } else if kin_target < 0.0 {
                Some(Pivot::Left)
            } else {
                None
            }
        } else if x_eff > params.b {
            Some(Pivot::Right)
        } else if x_eff < -params.b {
            Some(Pivot::Left)
        } else {
            None
        };
        if let Some(p) = lift {
            state.pivot = p;
            state.phi = 0.0;
            state.phi_dot = 0.0;
            report.lifted = Some(p);
        }
    }

    if state.pivot != Pivot::Both {
        step_two_wheels(state, params, f_r, f_u, kin_target, rails, dt, &mut report);
    }

    let pivot_x = state.pivot.x(params.b).unwrap_or(0.0);
    let (cx, cy) = params.com(state.y, pivot_x, state.phi);
    report.com = (pivot_x + cx, cy);

    // --- Along-track speed (§4.4).
    let two_wheels = state.pivot != Pivot::Both;
    let m_unbalanced = if two_wheels { 0.0 } else { x_eff * normal };
    report.m_unbalanced = m_unbalanced;
    let brake = input.brake.clamp(0.0, 1.0);
    let along = g.dot(frame.tangent);
    let drag = -params.c_drag * v * v.abs();
    let k_rr = if two_wheels { params.k_2w } else { 1.0 };
    let scrub = if two_wheels {
        params.c_tilt * normal
    } else {
        params.c_scrub * m_unbalanced.abs()
    };
    report.scrub = scrub;
    // Dissipative terms that act against motion and may never reverse it within a step. All
    // of them scale with the planner's friction_scale(d) (§5.3).
    let friction =
        params.friction_scale * ((params.c_rr * k_rr + params.mu_brake * brake) * normal + scrub);

    let v1 = v + (along + drag) * dt;
    let fric_dv = friction * dt;
    let v2 = if v1.abs() <= fric_dv {
        0.0
    } else {
        v1 - v1.signum() * fric_dv
    };
    state.v = v2;
    state.s += v2 * dt;
    if state.s > state.s_max {
        state.s_max = state.s;
    }
    report.accel = (v2 - v) / dt;
    report
}

/// Kinematic roll target: proportional to how far `x_eff` falls outside `kin_deadband`, reaching
/// `kin_phi_max` at `y_max` and growing past it (so tip-over still happens in fast curves).
fn kinematic_target(params: &SimParams, x_eff: f64) -> f64 {
    let excess = x_eff.abs() - params.kin_deadband;
    if excess <= 0.0 {
        return 0.0;
    }
    let span = (params.y_max - params.kin_deadband).max(1e-3);
    x_eff.signum() * params.kin_phi_max * excess / span
}

#[allow(clippy::too_many_arguments)]
fn step_two_wheels(
    state: &mut CartState,
    params: &SimParams,
    f_r: f64,
    f_u: f64,
    kin_target: f64,
    rails: Rails,
    dt: f64,
    report: &mut StepReport,
) {
    let pivot = state.pivot;
    let sign = pivot.sign();
    let pivot_x = pivot.x(params.b).unwrap_or(0.0);
    let phi_bal = params.balance_angle(state.y, pivot_x, f_r, f_u);
    report.phi_balance = Some(phi_bal);

    // In the gap (wheels below the rail plane, or at the plane with no rail to rest on) the
    // physics always decides, whatever the mode.
    let landing_rail = rails.landing_side(pivot);
    let in_gap = state.phi * sign < 0.0
        || (!landing_rail && state.phi * sign <= 0.0 && kin_target * sign <= 0.0);
    let kinematic = params.roll_mode == RollMode::Kinematic && !in_gap;

    let phi_before = state.phi;
    if kinematic {
        // First-order lag toward the target. A target on the other side of zero is treated as
        // zero here; landing below switches pivots next step.
        let target = if kin_target * sign > 0.0 {
            kin_target
        } else {
            0.0
        };
        let k = 1.0 - (-params.kin_rate * dt).exp();
        let mut new_phi = state.phi + (target - state.phi) * k;
        // The lag never reaches zero on its own: snap the last fraction of a degree so the
        // wheels actually land.
        if target == 0.0 && new_phi * sign < 0.5_f64.to_radians() {
            new_phi = 0.0;
        }
        state.phi_dot = (new_phi - state.phi) / dt;
        state.phi = new_phi;
    } else {
        let (cx, cy) = params.com(state.y, pivot_x, state.phi);
        // Clockwise-positive torque of the specific force about the pivot (see module docs).
        let torque_grav = cy * f_r - cx * f_u;
        let assist = if params.roll_mode == RollMode::Assisted {
            // Only pull toward balance points that exist on this pivot.
            let target = if phi_bal * sign > 0.0 { phi_bal } else { 0.0 };
            -params.k_assist * (state.phi - target)
        } else {
            0.0
        };
        let inertia = params.r_g * params.r_g + cx * cx + cy * cy;
        let phi_ddot = (torque_grav - params.c_roll * state.phi_dot + assist) / inertia;
        state.phi_dot += phi_ddot * dt;
        state.phi += state.phi_dot * dt;
    }

    // --- Rail constraints.
    let crossed_down = phi_before * sign > 0.0 && state.phi * sign <= 0.0;
    if crossed_down && landing_rail {
        // The lifted wheels meet the rail: land with low restitution.
        land(state, params, report, state.phi_dot.abs());
        return;
    }
    if state.phi * sign < 0.0 && landing_rail {
        // The wheels were in a gap and the rail has resumed: catch it or hit its end.
        let depth = 2.0 * params.b * (state.phi * sign).abs().sin();
        if depth <= params.rail_catch {
            land(state, params, report, state.phi_dot.abs());
        } else {
            derail(state, report, DerailCause::RailEnd);
        }
        return;
    }
    if state.phi.abs() > params.phi_fail {
        let cause = if state.phi * sign < 0.0 {
            DerailCause::FellInGap
        } else {
            DerailCause::TipOver
        };
        derail(state, report, cause);
    }
}

/// Settle the lifted wheels onto the rail. A small bounce (`e_land`) stays on the pivot;
/// otherwise the cart is back on four wheels.
fn land(state: &mut CartState, params: &SimParams, report: &mut StepReport, omega_hit: f64) {
    const OMEGA_SETTLE: f64 = 0.15;
    state.phi = 0.0;
    let bounce = params.e_land * omega_hit;
    if bounce > OMEGA_SETTLE && params.roll_mode != RollMode::Kinematic {
        state.phi_dot = state.pivot.sign() * bounce;
    } else {
        state.phi_dot = 0.0;
        state.pivot = Pivot::Both;
    }
    report.landed = Some(omega_hit);
}

fn derail(state: &mut CartState, report: &mut StepReport, cause: DerailCause) {
    state.mode = Mode::Derailed;
    state.derail_cause = Some(cause);
    report.derailed = Some(cause);
}

/// Derail the cart from outside the step (the runaway's contact, SPEC §7.6).
pub fn derail_now(state: &mut CartState, cause: DerailCause) {
    state.mode = Mode::Derailed;
    state.derail_cause = Some(cause);
}

/// A lean controller that holds a two-wheel pose: `u` such that the weight shift sits at the
/// balance point for `phi_target`, corrected by a PD term on the roll error. Used by tests (and
/// later by the R6 fairness bot); it is also what a human is doing by feel.
pub fn balance_controller(
    params: &SimParams,
    state: &CartState,
    phi_target: f64,
    f_r: f64,
    f_u: f64,
) -> f64 {
    let Some(pivot_x) = state.pivot.x(params.b) else {
        return 0.0;
    };
    let pivot = state.pivot;
    let sign = pivot.sign();
    let theta = f_r.atan2(-f_u);
    let a = phi_target + theta;
    let y_bal = pivot_x - params.h * a.tan();
    // Too far over (φ past the target) → less lean toward the pivot side brings it back. The
    // gains follow the balance curve's local slope `dy_bal/dφ = −h·sec²(φ + θ)`: in a curve
    // the pose is far steeper than on a straight (R6: a gap on the inner rail of a 36° tilt
    // ran away from fixed gains), so the proportional gain must stay above that slope.
    // Gains are the R2 ones up to the slope of a 25° pose on a straight (so the R2 golden run
    // is untouched) and grow with the slope beyond it, the damping fastest.
    let slope = params.h / a.cos().powi(2).max(0.05);
    let r = (slope / 0.67).max(1.0);
    let (kp, kd) = (1.2 * r, 0.35 * r * r);
    let err = (state.phi - phi_target) * sign;
    let y = y_bal - sign * (kp * err + kd * state.phi_dot * sign);
    (y / params.y_max).clamp(-1.0, 1.0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_player_picks_between_easy_and_hard_only() {
        assert_eq!(RollMode::Kinematic.next(), RollMode::Physical);
        assert_eq!(RollMode::Physical.next(), RollMode::Kinematic);
        assert_eq!(RollMode::Assisted.next(), RollMode::Kinematic);
        assert!(!RollMode::PLAYER.contains(&RollMode::Assisted));
        let (hard, easy) = (RollMode::Physical, RollMode::Kinematic);
        assert_eq!((hard.easier(easy), easy.easier(hard)), (easy, easy));
        assert_eq!(hard.easier(hard), hard);
    }

    use super::*;
    use minecart_gen::track::{Piece, RepeatingSource, TurtleState};

    const DT: f64 = 1.0 / 120.0;

    fn straight(pitch_deg: f64, len: f64) -> Track {
        let mut src = RepeatingSource::new(
            vec![Piece::Straight { len }],
            TurtleState::new(DVec3::ZERO, 0.0, pitch_deg.to_radians()),
        );
        let mut track = Track::new();
        src.extend_to(&mut track, len);
        track
    }

    fn flat_frame() -> Frame {
        straight(0.0, 10.0).eval(5.0).unwrap()
    }

    fn moving(s: f64, v: f64) -> CartState {
        CartState {
            v,
            ..CartState::at_rest(s)
        }
    }

    fn run_frame(
        st: &mut CartState,
        params: &SimParams,
        frame: &Frame,
        rails: Rails,
        secs: f64,
        mut input: impl FnMut(&CartState, &StepReport) -> CartInput,
    ) -> StepReport {
        let mut rep = StepReport::default();
        for _ in 0..(secs / DT).round() as usize {
            let inp = input(st, &rep);
            rep = step_on_frame(st, &inp, params, frame, rails, DT);
            if st.mode != Mode::OnRail {
                break;
            }
        }
        rep
    }

    #[test]
    fn rolls_down_a_slope_toward_terminal_speed() {
        let track = straight(-3.0, 5000.0);
        let params = SimParams::default();
        let mut st = CartState::at_rest(0.0);
        let input = CartInput::default();
        let mut last_v = 0.0;
        for _ in 0..(240.0 / DT) as usize {
            step(&mut st, &input, &params, &track, DT);
            last_v = st.v;
        }
        // Analytic terminal speed on a 3° slope: g sin3° − c_rr g cos3° = c_drag v².
        let g = 9.81;
        let th = 3.0f64.to_radians();
        let v_term = ((g * th.sin() - 0.012 * g * th.cos()) / 0.0025).sqrt();
        assert!(
            (last_v - v_term).abs() < 0.05,
            "v={last_v} vs terminal {v_term}"
        );
        assert!(st.s > 500.0);
        assert_eq!(st.s_max, st.s);
        assert_eq!(st.pivot, Pivot::Both);
    }

    #[test]
    fn brake_stops_the_cart_and_never_reverses_it() {
        let track = straight(0.0, 1000.0);
        let params = SimParams::default();
        let mut st = moving(10.0, 10.0);
        let input = CartInput {
            lean: 0.0,
            brake: 1.0,
        };
        let mut steps = 0;
        while st.v > 0.0 && steps < 10_000 {
            step(&mut st, &input, &params, &track, DT);
            steps += 1;
        }
        assert_eq!(st.v, 0.0, "came to rest");
        // Deceleration on a flat: (c_rr + μ)·g ≈ 4.5 m/s² → 10 m/s stops in ≈ 2.2 s.
        let t = steps as f64 * DT;
        assert!(
            (t - 10.0 / ((0.012 + 0.45) * 9.81)).abs() < 0.1,
            "stop time {t}"
        );
        for _ in 0..240 {
            step(&mut st, &input, &params, &track, DT);
        }
        assert_eq!(st.v, 0.0);
    }

    #[test]
    fn rolls_backward_up_a_climb() {
        let track = straight(10.0, 1000.0);
        let params = SimParams::default();
        let mut st = moving(100.0, 3.0);
        let input = CartInput::default();
        for _ in 0..(5.0 / DT) as usize {
            step(&mut st, &input, &params, &track, DT);
        }
        assert!(st.v < -1.0, "rolling back, v={}", st.v);
        assert!(st.s_max > 100.0 && st.s < st.s_max);
    }

    #[test]
    fn curves_add_centripetal_load() {
        let mut src = RepeatingSource::new(
            vec![Piece::Arc {
                radius: 20.0,
                angle: 3.0,
                bank_in: 0.0,
            }],
            TurtleState::new(DVec3::ZERO, 0.0, 0.0),
        );
        let mut track = Track::new();
        src.extend_to(&mut track, 10.0);
        let params = SimParams::default();
        let s_mid = track.s_end().unwrap() / 2.0;
        let mut st = moving(s_mid, 10.0);
        let rep = step(&mut st, &CartInput::default(), &params, &track, DT);
        assert!((rep.f_u + 9.81).abs() < 1e-6, "f_u={}", rep.f_u);
        assert!((rep.f_r - 100.0 / 20.0).abs() < 1e-6, "f_r={}", rep.f_r);
    }

    #[test]
    fn off_track_is_reported_not_panicked() {
        let track = Track::new();
        let mut st = CartState::at_rest(0.0);
        let rep = step(
            &mut st,
            &CartInput::default(),
            &SimParams::default(),
            &track,
            DT,
        );
        assert!(rep.off_track);
    }

    // ---- §4.3 roll ----

    #[test]
    fn weight_shift_has_momentum_and_overshoot() {
        let params = SimParams::default();
        let frame = flat_frame();
        let mut st = CartState::at_rest(0.0);
        let mut peak = 0.0f64;
        for _ in 0..240 {
            step_on_frame(
                &mut st,
                &CartInput {
                    lean: 0.5,
                    brake: 0.0,
                },
                &params,
                &frame,
                Rails::BOTH,
                DT,
            );
            peak = peak.max(st.y);
        }
        let target = 0.5 * params.y_max;
        // ζ = c_w / (2√k_w) ≈ 0.71 → ≈ 4 % overshoot.
        assert!(peak > target * 1.02, "overshoots: peak {peak} vs {target}");
        assert!((st.y - target).abs() < 1e-3, "settles: {}", st.y);
    }

    /// The parked sign question: on a straight, `y > b` must lift the **left** wheels (`φ̇ > 0`,
    /// pivot on the right rail) and, held, tip the cart over to the right.
    #[test]
    fn full_lean_on_a_straight_lifts_the_left_wheels_and_tips() {
        let params = SimParams::default();
        let frame = flat_frame();
        let mut st = CartState::at_rest(0.0);
        let full = |_: &CartState, _: &StepReport| CartInput {
            lean: 1.0,
            brake: 0.0,
        };
        let rep = run_frame(&mut st, &params, &frame, Rails::BOTH, 0.6, full);
        assert_eq!(st.pivot, Pivot::Right, "{rep:?}");
        assert!(
            st.phi > 0.0 && st.phi_dot > 0.0,
            "φ={} φ̇={}",
            st.phi,
            st.phi_dot
        );
        assert!(rep.m_unbalanced == 0.0);
        run_frame(&mut st, &params, &frame, Rails::BOTH, 3.0, full);
        assert_eq!(st.mode, Mode::Derailed);
        assert_eq!(st.derail_cause, Some(DerailCause::TipOver));
        assert!(st.phi > params.phi_fail);
    }

    #[test]
    fn partial_lean_on_a_straight_stays_on_four_wheels_and_scrubs() {
        let params = SimParams::default();
        let frame = flat_frame();
        let mut st = moving(0.0, 10.0);
        let rep = run_frame(&mut st, &params, &frame, Rails::BOTH, 2.0, |_, _| {
            CartInput {
                lean: 0.6,
                brake: 0.0,
            }
        });
        assert_eq!(st.pivot, Pivot::Both);
        // x_eff = y = 0.36 < b, M = x_eff·g, scrub = c_scrub·|M|.
        assert!((rep.x_eff - 0.36).abs() < 1e-3, "x_eff={}", rep.x_eff);
        assert!((rep.scrub - 0.05 * 0.36 * 9.81).abs() < 1e-2);
        // Compared with no lean, the cart is slower.
        let mut st0 = moving(0.0, 10.0);
        run_frame(&mut st0, &params, &frame, Rails::BOTH, 2.0, |_, _| {
            CartInput::default()
        });
        assert!(st.v < st0.v - 0.2, "lean {} vs neutral {}", st.v, st0.v);
    }

    /// SPEC §14: the tip threshold on a flat curve matches `v²κ·h > g·(b ∓ y)`.
    #[test]
    fn tip_threshold_on_a_flat_curve_is_analytic() {
        let params = SimParams::default();
        let radius = 30.0;
        let mut src = RepeatingSource::new(
            vec![Piece::Arc {
                radius,
                angle: 3.0,
                bank_in: 0.0,
            }],
            TurtleState::new(DVec3::ZERO, 0.0, 0.0),
        );
        let mut track = Track::new();
        src.extend_to(&mut track, 10.0);
        let frame = track.eval(track.s_end().unwrap() / 2.0).unwrap();
        for lean in [0.0, -0.5, 0.5] {
            // Settle the weight shift first at rest.
            let y = lean * params.y_max;
            let v_crit = (params.gravity * (params.b - y) * radius / params.h).sqrt();
            for (v, lifts) in [(v_crit * 0.97, false), (v_crit * 1.03, true)] {
                let mut st = moving(0.0, v);
                st.y = y;
                let rep = step_on_frame(
                    &mut st,
                    &CartInput { lean, brake: 0.0 },
                    &params,
                    &frame,
                    Rails::BOTH,
                    DT,
                );
                assert_eq!(
                    st.pivot != Pivot::Both,
                    lifts,
                    "lean {lean} v {v:.2} (crit {v_crit:.2}): {rep:?}"
                );
                if lifts {
                    // Left turn: the inner (left) wheels lift, pivot on the right rail.
                    assert_eq!(st.pivot, Pivot::Right);
                }
            }
        }
    }

    /// The balance point `y = b − h·tan φ` is an equilibrium of the raw pendulum.
    #[test]
    fn balance_point_is_an_equilibrium() {
        let params = SimParams::default();
        let frame = flat_frame();
        let phi = 25.0_f64.to_radians();
        let y = params.balance_lean(phi, Pivot::Right, 0.0, -9.81).unwrap();
        assert!((y - (params.b - params.h * phi.tan())).abs() < 1e-12);
        let mut st = CartState::at_rest(0.0);
        st.pivot = Pivot::Right;
        st.phi = phi;
        st.y = y;
        let lean = y / params.y_max;
        run_frame(&mut st, &params, &frame, Rails::BOTH, 1.0, |_, _| {
            CartInput { lean, brake: 0.0 }
        });
        assert_eq!(st.mode, Mode::OnRail);
        assert!((st.phi - phi).abs() < 1e-3, "drifted to {}", st.phi);
        assert!((params.balance_angle(y, params.b, 0.0, -9.81) - phi).abs() < 1e-12);
    }

    /// Holding ≈ 25° on a straight with the PD controller works in every mode, and dropping the
    /// lean lands the wheels with a reported impact.
    #[test]
    fn two_wheel_pose_is_holdable_with_a_controller_then_lands() {
        let frame = flat_frame();
        for mode in RollMode::ALL {
            let params = SimParams {
                roll_mode: mode,
                ..SimParams::default()
            };
            let mut st = moving(0.0, 10.0);
            let target = 25.0_f64.to_radians();
            // Lift first with a full lean, then hand over to the controller.
            run_frame(&mut st, &params, &frame, Rails::BOTH, 0.5, |_, _| {
                CartInput {
                    lean: 1.0,
                    brake: 0.0,
                }
            });
            assert_eq!(st.pivot, Pivot::Right, "{mode:?}");
            let mut lean = 1.0;
            run_frame(&mut st, &params, &frame, Rails::BOTH, 4.0, |st, rep| {
                lean = if mode == RollMode::Kinematic {
                    // Kinematic: x_eff = y on a straight; invert the mapping.
                    let span = params.y_max - params.kin_deadband;
                    (params.kin_deadband + span * target / params.kin_phi_max) / params.y_max
                } else {
                    balance_controller(&params, st, target, rep.f_r, rep.f_u)
                };
                CartInput { lean, brake: 0.0 }
            });
            assert_eq!(st.mode, Mode::OnRail, "{mode:?} tipped");
            assert_eq!(st.pivot, Pivot::Right, "{mode:?}");
            assert!(
                (st.phi - target).abs() < 2.0_f64.to_radians(),
                "{mode:?} holds {:.1}°",
                st.phi.to_degrees()
            );
            // Two wheels: k_2w on rolling resistance plus the c_tilt flange scrub (net equal).
            // Now drop the lean: the wheels land and the sim reports the clatter.
            let mut landed = None;
            run_frame(&mut st, &params, &frame, Rails::BOTH, 2.0, |_, rep| {
                if rep.landed.is_some() && landed.is_none() {
                    landed = rep.landed;
                }
                CartInput::default()
            });
            assert!(landed.is_some(), "{mode:?} never landed");
            assert_eq!(st.pivot, Pivot::Both, "{mode:?}");
            assert_eq!(st.phi, 0.0);
        }
    }

    #[test]
    fn two_wheels_roll_as_fast_as_four() {
        let params = SimParams::default();
        let track = straight(-3.0, 3000.0);
        // Four wheels, neutral lean.
        let mut four = moving(0.0, 12.0);
        for _ in 0..(10.0 / DT) as usize {
            step(&mut four, &CartInput::default(), &params, &track, DT);
        }
        // Two wheels, held at 20° by the controller.
        let mut two = moving(0.0, 12.0);
        two.pivot = Pivot::Right;
        two.phi = 20.0_f64.to_radians();
        two.y = params
            .balance_lean(two.phi, Pivot::Right, 0.0, -9.81)
            .unwrap();
        let mut inp = CartInput {
            lean: two.y / params.y_max,
            brake: 0.0,
        };
        for _ in 0..(10.0 / DT) as usize {
            let rep = step(&mut two, &inp, &params, &track, DT);
            inp.lean = balance_controller(&params, &two, 20.0_f64.to_radians(), rep.f_r, rep.f_u);
        }
        assert_eq!(two.mode, Mode::OnRail);
        assert_eq!(two.pivot, Pivot::Right);
        // c_tilt = c_rr·(1 − k_2w) by default: no boost, no penalty.
        assert!(
            (two.v - four.v).abs() < 0.05,
            "two {} vs four {}",
            two.v,
            four.v
        );
    }

    /// SPEC §14: removing one rail with a neutral lean makes the cart fall.
    #[test]
    fn missing_rail_drops_the_cart_into_the_gap() {
        let params = SimParams::default();
        let frame = flat_frame();
        let mut st = moving(0.0, 10.0);
        let gap = Rails {
            left: false,
            right: true,
        };
        let rep = run_frame(&mut st, &params, &frame, gap, 3.0, |_, _| {
            CartInput::default()
        });
        assert_eq!(st.mode, Mode::Derailed, "{rep:?}");
        assert_eq!(st.derail_cause, Some(DerailCause::FellInGap));
        assert_eq!(st.pivot, Pivot::Right);
        assert!(st.phi < -params.phi_fail);
    }

    /// Over a one-sided gap the two-wheel pose clears it; dropping back a little early catches
    /// the rail, dropping deep hits the rail end.
    #[test]
    fn one_sided_gap_outcomes() {
        let params = SimParams::default();
        let frame = flat_frame();
        let gap = Rails {
            left: false,
            right: true,
        };
        let target = 20.0_f64.to_radians();
        let lift = |st: &mut CartState| {
            st.pivot = Pivot::Right;
            st.phi = target;
            st.y = params
                .balance_lean(target, Pivot::Right, 0.0, -9.81)
                .unwrap();
        };
        // Hold the pose over the gap for 3 s: fine.
        let mut st = moving(0.0, 10.0);
        lift(&mut st);
        run_frame(&mut st, &params, &frame, gap, 3.0, |st, rep| CartInput {
            lean: balance_controller(&params, st, target, rep.f_r, rep.f_u),
            brake: 0.0,
        });
        assert_eq!(st.mode, Mode::OnRail);
        assert_eq!(st.pivot, Pivot::Right);
        // Drop the lean over the gap: the wheels sink below the rail plane and keep going.
        let mut steps = 0;
        while st.phi > -0.03 && steps < 600 {
            step_on_frame(&mut st, &CartInput::default(), &params, &frame, gap, DT);
            steps += 1;
        }
        assert_eq!(st.mode, Mode::OnRail);
        assert_eq!(st.pivot, Pivot::Right);
        assert!(st.phi < 0.0, "wheels in the gap: φ={}", st.phi);
        // Rail resumes while they are shallow: caught.
        let mut shallow = st;
        shallow.phi = -(params.rail_catch * 0.5 / (2.0 * params.b)).asin();
        let rep = step_on_frame(
            &mut shallow,
            &CartInput::default(),
            &params,
            &frame,
            Rails::BOTH,
            DT,
        );
        assert!(rep.landed.is_some(), "{rep:?}");
        assert_eq!(shallow.mode, Mode::OnRail);
        // Rail resumes with the wheels deep: rail end.
        let mut deep = st;
        deep.phi = -(params.rail_catch * 3.0 / (2.0 * params.b)).asin();
        step_on_frame(
            &mut deep,
            &CartInput::default(),
            &params,
            &frame,
            Rails::BOTH,
            DT,
        );
        assert_eq!(deep.mode, Mode::Derailed);
        assert_eq!(deep.derail_cause, Some(DerailCause::RailEnd));
    }

    #[test]
    fn kinematic_full_lean_is_stable_at_the_max_angle() {
        let params = SimParams {
            roll_mode: RollMode::Kinematic,
            ..SimParams::default()
        };
        let frame = flat_frame();
        let mut st = moving(0.0, 10.0);
        run_frame(&mut st, &params, &frame, Rails::BOTH, 5.0, |_, _| {
            CartInput {
                lean: 1.0,
                brake: 0.0,
            }
        });
        assert_eq!(st.mode, Mode::OnRail);
        assert_eq!(st.pivot, Pivot::Right);
        assert!(
            (st.phi - params.kin_phi_max).abs() < 0.5_f64.to_radians(),
            "φ={:.1}°",
            st.phi.to_degrees()
        );
        // Flip the lean: lands, then lifts the other side.
        run_frame(&mut st, &params, &frame, Rails::BOTH, 3.0, |_, _| {
            CartInput {
                lean: -1.0,
                brake: 0.0,
            }
        });
        assert_eq!(st.pivot, Pivot::Left);
        assert!((st.phi + params.kin_phi_max).abs() < 0.5_f64.to_radians());
    }

    #[test]
    fn assisted_mode_falls_more_slowly_than_physical() {
        let frame = flat_frame();
        let time_to_tip = |mode: RollMode| {
            let params = SimParams {
                roll_mode: mode,
                ..SimParams::default()
            };
            let mut st = moving(0.0, 10.0);
            let mut t = 0.0;
            while st.mode == Mode::OnRail && t < 20.0 {
                step_on_frame(
                    &mut st,
                    &CartInput {
                        lean: 1.0,
                        brake: 0.0,
                    },
                    &params,
                    &frame,
                    Rails::BOTH,
                    DT,
                );
                t += DT;
            }
            t
        };
        let physical = time_to_tip(RollMode::Physical);
        let assisted = time_to_tip(RollMode::Assisted);
        assert!(physical < 20.0 && assisted < 20.0, "both tip eventually");
        assert!(
            assisted > physical * 1.2,
            "assisted {assisted} vs physical {physical}"
        );
    }

    // ---- R2 demo audit: the hand-built loop does what its comments claim ----

    fn demo_track() -> Track {
        let mut src = RepeatingSource::r2_demo();
        let mut track = Track::new();
        src.extend_to(&mut track, 2000.0);
        track
    }

    /// Lean so the effective gravity line passes between the rails (x_eff → 0): the ideal
    /// four-wheel driver. Returns the lean that would make `x_eff = 0`, clamped.
    fn four_wheel_bot(params: &SimParams, rep: &StepReport) -> f64 {
        crate::bot::four_wheel_lean(params, rep)
    }

    #[test]
    fn demo_loop_survivable_with_the_right_lean_and_lethal_without() {
        let track = demo_track();
        let params = SimParams::default();
        let segs: Vec<_> = track
            .segments()
            .map(|s| (s.s_start(), s.s_end(), s.piece))
            .collect();
        let piece_at = |s: f64| {
            segs.iter()
                .find(|(a, b, _)| s >= *a && s <= *b)
                .map(|x| x.2)
        };

        // (a) A perfect four-wheel leaner survives two full loops.
        let mut st = CartState::at_rest(20.0);
        let mut inp = CartInput::default();
        let mut speeds = Vec::new();
        let mut t = 0.0;
        while st.s < 1900.0 && st.mode == Mode::OnRail && t < 600.0 {
            let rep = step(&mut st, &inp, &params, &track, DT);
            inp.lean = four_wheel_bot(&params, &rep);
            speeds.push((st.s, st.v));
            t += DT;
        }
        assert_eq!(
            st.mode,
            Mode::OnRail,
            "leaner derailed at s={:.0} in {:?}: {:?}",
            st.s,
            piece_at(st.s),
            st.derail_cause
        );
        assert!(st.s >= 1900.0, "stalled at s={:.0}", st.s);

        // Arrival speeds at the three hazard curves, for the round notes.
        let arrival = |name: &str| -> f64 {
            let (a, _, _) = segs
                .iter()
                .find(|(_, _, p)| p.name() == name)
                .expect("piece in demo");
            speeds
                .iter()
                .find(|(s, _)| *s >= *a)
                .map(|(_, v)| *v)
                .unwrap()
        };
        let v_fast = arrival("Arc");
        let v_slow = arrival("Banked sweeper");
        let v_adverse = arrival("Adverse bank");
        eprintln!("arrival speeds: under-banked {v_fast:.1}, over-banked {v_slow:.1}, adverse {v_adverse:.1} m/s");
        assert!(
            (19.0..26.0).contains(&v_fast),
            "under-banked arrival {v_fast}"
        );
        assert!(
            (9.0..16.0).contains(&v_slow),
            "over-banked arrival {v_slow}"
        );
        assert!(
            (10.0..16.0).contains(&v_adverse),
            "adverse arrival {v_adverse}"
        );

        // (b) No lean at all: tips over in the under-banked fast curve, the first hazard.
        let mut st = CartState::at_rest(20.0);
        let mut t = 0.0;
        while st.mode == Mode::OnRail && t < 600.0 {
            step(&mut st, &CartInput::default(), &params, &track, DT);
            t += DT;
        }
        assert_eq!(st.mode, Mode::Derailed);
        assert_eq!(st.derail_cause, Some(DerailCause::TipOver));
        assert_eq!(
            piece_at(st.s).map(|p| p.name()),
            Some("Arc"),
            "s={:.0}",
            st.s
        );
        // A right turn tips outward (left): the inner right wheels lift, pivot on the left rail.
        assert_eq!(st.pivot, Pivot::Left);

        // (c) The over-banked slow curve (left turn) tips inward, i.e. left, without an outward
        // lean; the adverse bank (right turn) tips outward, also left, without an inward lean.
        // Start each at its arrival speed with no lean.
        for (name, v, pivot) in [
            ("Banked sweeper", v_slow, Pivot::Left),
            ("Adverse bank", v_adverse, Pivot::Left),
        ] {
            let (a, b, _) = *segs.iter().find(|(_, _, p)| p.name() == name).unwrap();
            let mut st = moving(a, v);
            let mut t = 0.0;
            while st.mode == Mode::OnRail && st.s < b && t < 60.0 {
                step(&mut st, &CartInput::default(), &params, &track, DT);
                t += DT;
            }
            assert_eq!(st.mode, Mode::Derailed, "{name} did not tip without a lean");
            assert_eq!(st.pivot, pivot, "{name} tipped the wrong way");
            // And with the ideal lean it is survivable.
            let mut st = moving(a, v);
            let mut inp = CartInput::default();
            let mut t = 0.0;
            while st.mode == Mode::OnRail && st.s < b && t < 60.0 {
                let rep = step(&mut st, &inp, &params, &track, DT);
                inp.lean = four_wheel_bot(&params, &rep);
                t += DT;
            }
            assert_eq!(st.mode, Mode::OnRail, "{name} not survivable with a lean");
        }
    }

    /// Every roll mode gets through the demo with the four-wheel bot (kinematic lifts a little
    /// in curves but must not tip).
    #[test]
    fn demo_loop_is_playable_in_every_roll_mode() {
        let track = demo_track();
        for mode in RollMode::ALL {
            let params = SimParams {
                roll_mode: mode,
                ..SimParams::default()
            };
            let mut st = CartState::at_rest(20.0);
            let mut inp = CartInput::default();
            let mut t = 0.0;
            while st.s < 1900.0 && st.mode == Mode::OnRail && t < 600.0 {
                let rep = step(&mut st, &inp, &params, &track, DT);
                inp.lean = four_wheel_bot(&params, &rep);
                t += DT;
            }
            assert_eq!(st.mode, Mode::OnRail, "{mode:?} derailed at s={:.0}", st.s);
        }
    }

    // ---- R3: airborne (§4.5) ----

    use minecart_gen::track::{PlanParams, Planner, SpeedModel};

    /// A straight into a crest into a straight, at the given start pitch.
    fn crest_track(pitch_deg: f64) -> Track {
        let mut src = RepeatingSource::new(
            vec![
                Piece::Straight { len: 40.0 },
                Piece::Crest {
                    angle: 10.0_f64.to_radians(),
                    up_len: 25.0,
                    over_len: 10.0,
                    runout_len: 60.0,
                },
                Piece::Straight { len: 300.0 },
            ],
            TurtleState::new(DVec3::ZERO, 0.0, pitch_deg.to_radians()),
        );
        let mut track = Track::new();
        src.extend_to(&mut track, 400.0);
        track
    }

    /// Run until a predicate holds or `secs` pass; returns the last report.
    fn run_until(
        st: &mut CartState,
        params: &SimParams,
        track: &Track,
        secs: f64,
        mut input: impl FnMut(&CartState, &StepReport) -> CartInput,
        mut done: impl FnMut(&CartState, &StepReport) -> bool,
    ) -> StepReport {
        let mut rep = StepReport::default();
        for _ in 0..(secs / DT).round() as usize {
            let inp = input(st, &rep);
            rep = step(st, &inp, params, track, DT);
            if done(st, &rep) || st.mode == Mode::Derailed {
                break;
            }
        }
        rep
    }

    #[test]
    fn fast_crest_lifts_off_flies_and_reattaches_where_the_planner_predicts() {
        let track = crest_track(-3.0);
        let params = SimParams::default();
        let v0 = 22.0;
        let mut st = moving(10.0, v0);
        let rep = run_until(
            &mut st,
            &params,
            &track,
            10.0,
            |_, _| CartInput::default(),
            |_, rep| rep.lifted_off,
        );
        assert!(rep.lifted_off, "never lifted: {rep:?}");
        assert_eq!(st.mode, Mode::Airborne);
        let s_lift = st.s;
        assert!(s_lift > 60.0 && s_lift < 80.0, "apex region, got {s_lift}");
        let v_lift = st.v;
        // Fly: the height grows, then the cart comes down and reattaches.
        let mut max_h = 0.0f64;
        let mut air_time = 0.0;
        let rep = run_until(
            &mut st,
            &params,
            &track,
            10.0,
            |_, _| CartInput::default(),
            |st, rep| {
                max_h = max_h.max(rep.height);
                air_time += DT;
                rep.landed_air.is_some() || st.mode != Mode::Airborne
            },
        );
        let impact = rep.landed_air.expect("landed");
        assert_eq!(st.mode, Mode::OnRail);
        assert_eq!(st.pivot, Pivot::Both);
        assert!(st.air.is_none());
        assert!(max_h > 0.3, "visible airtime: max height {max_h}");
        assert!(air_time > 0.4 && air_time < 2.0, "air time {air_time}");
        assert!(impact > 1.0, "impact {impact}");
        // Tangential speed kept (minus nothing: no friction in the air), normal lost.
        assert!(
            (st.v - v_lift).abs() < 0.08 * v_lift,
            "v {} vs {v_lift}",
            st.v
        );
        // The planner's flight check lands at the same place.
        let seg = track.segment_at(s_lift).unwrap();
        let model = SpeedModel::default();
        let i = minecart_gen::track::first_lift_off(&model, &seg.samples, |_| v_lift).unwrap();
        let out = minecart_gen::track::simulate_flight(9.81, &seg.samples, i, v_lift).unwrap();
        assert!(
            (out.s_land - st.s).abs() < 1.0,
            "planner {} vs sim {}",
            out.s_land,
            st.s
        );
        // No second lift-off right after landing: the next step is a normal on-rail step.
        let rep = step(&mut st, &CartInput::default(), &params, &track, DT);
        assert!(!rep.lifted_off && st.mode == Mode::OnRail);
        // Slow over the same crest: never leaves the rails.
        let mut slow = moving(10.0, 10.0);
        let rep = run_until(
            &mut slow,
            &params,
            &track,
            8.0,
            |_, _| CartInput::default(),
            |_, rep| rep.lifted_off,
        );
        assert!(!rep.lifted_off);
        assert_eq!(slow.mode, Mode::OnRail);
    }

    #[test]
    fn landing_with_too_much_roll_derails_and_a_little_roll_lands_on_one_side() {
        let track = crest_track(-3.0);
        let params = SimParams::default();
        for (phi_deg, expect_derail) in [(30.0_f64, true), (10.0, false)] {
            let mut st = moving(10.0, 22.0);
            run_until(
                &mut st,
                &params,
                &track,
                10.0,
                |_, _| CartInput::default(),
                |_, rep| rep.lifted_off,
            );
            assert_eq!(st.mode, Mode::Airborne);
            // Roll the flying cart (as if it lifted off on two wheels).
            st.phi = phi_deg.to_radians();
            st.phi_dot = 0.0;
            let rep = run_until(
                &mut st,
                &params,
                &track,
                10.0,
                |_, _| CartInput::default(),
                |st, rep| rep.landed_air.is_some() || st.mode != Mode::Airborne,
            );
            if expect_derail {
                assert_eq!(st.mode, Mode::Derailed, "{rep:?}");
                assert_eq!(st.derail_cause, Some(DerailCause::BadLanding));
                assert!(st.air.is_some(), "crash site kept");
            } else {
                assert_eq!(st.mode, Mode::OnRail);
                assert_eq!(st.pivot, Pivot::Right, "left wheels still up");
                assert!(st.phi > 0.0);
                // And with a neutral lean the pendulum brings the wheels down with a clatter.
                let rep = run_until(
                    &mut st,
                    &params,
                    &track,
                    3.0,
                    |_, _| CartInput::default(),
                    |_, rep| rep.landed.is_some(),
                );
                assert!(rep.landed.is_some());
                assert_eq!(st.mode, Mode::OnRail);
            }
        }
    }

    #[test]
    fn lean_rolls_the_cart_in_the_air_in_every_mode() {
        let track = crest_track(-3.0);
        for mode in RollMode::ALL {
            let params = SimParams {
                roll_mode: mode,
                ..SimParams::default()
            };
            let mut st = moving(10.0, 22.0);
            run_until(
                &mut st,
                &params,
                &track,
                10.0,
                |_, _| CartInput::default(),
                |_, rep| rep.lifted_off,
            );
            assert_eq!(st.mode, Mode::Airborne, "{mode:?}");
            // Lean right for half a second: φ grows positive (left wheels up) while still in
            // the air, by a few degrees but not past φ_land.
            run_until(
                &mut st,
                &params,
                &track,
                0.5,
                |_, _| CartInput {
                    lean: 1.0,
                    brake: 0.0,
                },
                |_, _| false,
            );
            assert_eq!(st.mode, Mode::Airborne, "{mode:?}");
            assert!(
                st.phi > 3.0_f64.to_radians(),
                "{mode:?}: φ = {:.1}°",
                st.phi.to_degrees()
            );
            assert!(
                st.phi < params.phi_land,
                "{mode:?}: lean authority too strong"
            );
        }
    }

    #[test]
    fn friction_scale_raises_the_terminal_speed() {
        let track = straight(-3.0, 5000.0);
        let run = |fs: f64| {
            let params = SimParams {
                friction_scale: fs,
                ..SimParams::default()
            };
            let mut st = CartState::at_rest(0.0);
            for _ in 0..(120.0 / DT) as usize {
                step(&mut st, &CartInput::default(), &params, &track, DT);
            }
            st.v
        };
        let g = 9.81;
        let th = 3.0f64.to_radians();
        let v_expected = ((g * th.sin() - 0.7 * 0.012 * g * th.cos()) / 0.0025).sqrt();
        assert!((run(0.7) - v_expected).abs() < 0.05);
        assert!(run(0.7) > run(1.0) + 0.5);
    }

    /// The planner's speed model is the sim's along-track model with the same constants.
    #[test]
    fn speed_model_matches_sim_params_and_the_un_leaned_cart() {
        let p = SimParams::default();
        let m = SpeedModel::default();
        assert_eq!(m.gravity, p.gravity);
        assert_eq!(m.c_rr, p.c_rr);
        assert_eq!(m.k_2w, p.k_2w);
        assert_eq!(m.c_scrub, p.c_scrub);
        assert_eq!(m.c_tilt, p.c_tilt);
        assert_eq!(m.c_drag, p.c_drag);
        assert_eq!(m.mu_brake, p.mu_brake);
        assert_eq!(m.h, p.h);
        // Drive the real cart with no lean over a straight, a gentle S-bend and a drop, and
        // compare the speed at each segment end with the model's v_lo.
        let mut src = RepeatingSource::new(
            vec![
                Piece::Straight { len: 160.0 },
                Piece::SBend {
                    radius: 60.0,
                    angle: 0.5,
                    straight_len: 15.0,
                },
                Piece::Drop {
                    drop_angle: 0.3,
                    ramp_len: 20.0,
                    hold_len: 40.0,
                },
                Piece::Straight { len: 60.0 },
            ],
            TurtleState::new(DVec3::ZERO, 0.0, -3.0_f64.to_radians()),
        );
        let mut track = Track::new();
        src.extend_to(&mut track, 100.0);
        let segs: Vec<_> = track.segments().take(4).collect();
        let mut st = CartState::at_rest(0.0);
        let mut band = minecart_gen::track::Band::default();
        for seg in segs {
            let bands = m.integrate(&seg.samples, band, 1.0);
            band = *bands.last().unwrap();
            while st.s < seg.s_end() && st.mode == Mode::OnRail {
                step(&mut st, &CartInput::default(), &p, &track, DT);
            }
            assert_eq!(st.mode, Mode::OnRail);
            assert!(
                (st.v - band.lo).abs() < 0.02 * band.lo.max(1.0),
                "{}: sim {} vs model lo {}",
                seg.piece.name(),
                st.v,
                band.lo
            );
            assert!(band.hi >= band.lo);
        }
    }

    /// Drives the sim on a planner-generated track exactly like the app does: the planner runs
    /// at segment-entry events, a switch is resolved from the lean just before the frog (R5),
    /// and the friction scale comes from the segment the cart is on.
    struct Run {
        planner: Planner,
        track: Track,
        st: CartState,
        params: SimParams,
        t: f64,
        /// Choices taken so far (route, by default), and an optional script to replay instead
        /// of reading the lean.
        choices: Vec<(minecart_gen::track::Route, bool)>,
        replay: Option<Vec<(minecart_gen::track::Route, bool)>>,
        last: StepReport,
        last_input: CartInput,
        /// The stall timer and runaway cart (R7), stepped alongside; every event it raised.
        runaway: Runaway,
        runaway_events: Vec<RunawayEvent>,
    }

    impl Run {
        fn new(seed: u64, start_s: f64, mode: RollMode) -> Self {
            let plan = PlanParams::default();
            let mut planner = Planner::new(seed, plan);
            let mut track = Track::new();
            planner.maintain(&mut track, start_s);
            Self {
                planner,
                track,
                st: CartState::at_speed(start_s, plan.v_start),
                params: SimParams {
                    roll_mode: mode,
                    ..SimParams::default()
                },
                t: 0.0,
                choices: Vec::new(),
                replay: None,
                last: StepReport::default(),
                last_input: CartInput::default(),
                runaway: Runaway::default(),
                runaway_events: Vec::new(),
            }
        }

        /// The app's glue (`track.rs`): resolve the next switch once the cart is within a step
        /// or so of its frog, from the lean past balance (`choice_signal`).
        fn resolve_switches(&mut self) {
            let reach = (3.0 * self.st.v.abs() * DT).max(0.5);
            if let Some(sw) = self.track.next_switch().copied() {
                if self.st.s + reach >= sw.frog_s && self.st.s <= sw.frog_s + 1e-6 {
                    let k = self.choices.len();
                    let res = match self.replay.as_ref().and_then(|r| r.get(k)).copied() {
                        Some((route, by_default)) => {
                            self.planner
                                .resolve_route(&mut self.track, sw.id, route, by_default)
                        }
                        None => {
                            let lean = choice_signal(
                                &self.st,
                                &self.last,
                                &self.params,
                                self.last_input.lean,
                            );
                            self.planner.resolve(&mut self.track, sw.id, lean)
                        }
                    };
                    self.choices.push((res.route, res.by_default));
                }
            }
        }

        fn step(&mut self, input: &CartInput) -> StepReport {
            self.resolve_switches();
            self.planner.maintain(&mut self.track, self.st.s);
            self.track.drop_before(self.st.s - 120.0);
            if let Some(seg) = self.track.segment_at(self.st.s) {
                self.params.friction_scale = seg.info.friction_scale;
            }
            self.t += DT;
            let rep = step(&mut self.st, input, &self.params, &self.track, DT);
            let ev = self
                .runaway
                .step(&mut self.st, &self.track, &RunawayParams::default(), DT);
            if ev != RunawayEvent::None {
                self.runaway_events.push(ev);
            }
            self.last = rep;
            self.last_input = *input;
            rep
        }

        /// One step driven by the fairness bot (R6): returns what it did.
        fn step_bot(&mut self, bp: &crate::bot::BotParams) -> (StepReport, crate::bot::BotAction) {
            let (input, action) =
                crate::bot::drive(&self.track, &self.st, &self.last, &self.params, bp);
            (self.step(&input), action)
        }
    }

    /// SPEC §14 determinism across fixed-step phases and choice sequences (R5): the cart starts
    /// a little further along, so segment entries and frog crossings happen at different
    /// sub-step positions; with the same branch choices the planned geometry (every segment the
    /// run ever saw, stubs included) must be identical.
    #[test]
    fn planned_track_is_identical_across_step_phases() {
        let mut hashes = Vec::new();
        let mut script: Option<Vec<(minecart_gen::track::Route, bool)>> = None;
        for offset in [0.0, 0.05, 0.1] {
            let mut run = Run::new(77, 20.0 + offset, RollMode::Physical);
            run.replay = script.clone();
            let mut seen: Vec<(minecart_gen::track::SegmentId, u64)> = Vec::new();
            let bp = crate::bot::BotParams::default();
            while run.st.s < 2500.0 && run.st.mode != Mode::Derailed && run.t < 600.0 {
                run.step_bot(&bp);
                for seg in run.track.segments() {
                    // The final geometry: a stub is recorded once it is cut.
                    if let Some(e) = seen.iter_mut().find(|(id, _)| *id == seg.id) {
                        if seg.stub {
                            e.1 = seg.geometry_hash();
                        }
                    } else {
                        seen.push((seg.id, seg.geometry_hash()));
                    }
                }
            }
            assert_eq!(
                run.st.mode,
                Mode::OnRail,
                "offset {offset}: derailed at {}",
                run.st.s
            );
            assert!(
                run.choices.len() >= 2,
                "only {} switches",
                run.choices.len()
            );
            if script.is_none() {
                script = Some(run.choices.clone());
            } else {
                assert_eq!(Some(&run.choices), script.as_ref());
            }
            hashes.push(seen);
        }
        assert!(hashes[0].len() > 10);
        assert_eq!(hashes[0], hashes[1]);
        assert_eq!(hashes[0], hashes[2]);
    }

    /// R5: the lean past balance at the frog decides the branch (deadzone 0.25), no lean takes
    /// the switch's default route, the cart rides the chosen branch and the other becomes a
    /// stub. Checked for a held left lean, a held right lean and no lean on the first switch.
    #[test]
    fn lean_at_the_frog_picks_the_branch() {
        for lean in [-0.6, 0.6, 0.0] {
            let mut run = Run::new(3, 20.0, RollMode::Kinematic);
            let bp = crate::bot::BotParams::default();
            let mut inp = CartInput::default();
            let sw = loop {
                let (rep, _) = run.step_bot(&bp);
                inp.lean = four_wheel_bot(&run.params, &rep);
                if let Some(sw) = run.track.next_switch() {
                    break *sw;
                }
                assert!(run.st.s < 3000.0 && run.st.mode == Mode::OnRail);
            };
            // (The approach below is driven by hand so the lean is exactly the test's.)
            let frog = sw.frog_s;
            let dz = run.planner.params.switch_deadzone;
            let (want, by_lean) = sw.choose(lean, dz);
            // Hold the lean for the last 25 m before the frog (the bot balances before that).
            while run.st.s < frog + 5.0 && run.st.mode == Mode::OnRail {
                let rep = run.step(&inp);
                inp.lean = if run.st.s > frog - 25.0 {
                    lean
                } else {
                    four_wheel_bot(&run.params, &rep)
                };
            }
            assert_eq!(run.st.mode, Mode::OnRail, "derailed holding the lean");
            assert_eq!(run.choices.len(), 1);
            assert_eq!(
                run.choices[0],
                (want, !by_lean),
                "lean {lean} on {:?}",
                sw.kind
            );
            let seg = run
                .track
                .segment_at(run.st.s)
                .expect("on the chosen branch");
            assert_eq!(seg.branch.map(|b| b.route), Some(want));
            assert!(
                run.track.segments().any(|s| s.stub),
                "the other branch is a stub"
            );
            assert!(run.track.next_switch().is_none_or(|n| n.frog_s > frog));
            if lean == 0.0 {
                assert_eq!(want, sw.default_route);
            }
        }
    }

    /// The fairness bot (SPEC §14, R6): a driver that reads every hazard's tell no earlier than
    /// the planner promised it is visible, lifts for one-sided gaps `lift_lead` before them,
    /// flies full gaps un-braked and leans away from Trap defaults must get through every seed
    /// in both player modes with zero deaths; every death would be an unfair one. The planner
    /// plans survivability against `Physical` (DECISIONS 2026-12-04), so `Kinematic` must pass
    /// too. Also checks that the bot had at least 0.4 s between the tell coming into view and
    /// the moment it had to start its lift, and that gaps and jumps were actually met.
    #[test]
    fn fairness_bot_survives_planned_tracks_with_zero_unfair_deaths() {
        use crate::bot::{BotAction, BotParams};
        use minecart_gen::track::HazardKind;
        let seeds: u64 = std::env::var("MINECART_SEEDS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(20);
        let bp = BotParams::default();
        let (mut holds, mut flights, mut gaps_crossed, mut traps_avoided, mut dodges) =
            (0, 0, 0, 0, 0);
        for seed in 1..=seeds {
            for mode in RollMode::PLAYER {
                let mut run = Run::new(seed, 20.0, mode);
                let mut last_action = BotAction::Cruise;
                let mut lifting_for: Option<f64> = None;
                while (run.st.s < 3000.0 || run.st.mode == Mode::Airborne)
                    && run.st.mode != Mode::Derailed
                    && run.t < 600.0
                {
                    let (rep, action) = run.step_bot(&bp);
                    if rep.lifted_off {
                        flights += 1;
                    }
                    match action {
                        BotAction::Lift(side) if !matches!(last_action, BotAction::Lift(_)) => {
                            // The lift starts: the tell must already have been in view for a
                            // human reaction's worth of travel.
                            let v = run.st.v.max(1.0);
                            let hz = run
                                .track
                                .hazards_ahead(run.st.s)
                                .into_iter()
                                .map(|(_, h)| h)
                                .find(|h| h.side() == Some(side) && h.s1 + bp.settle >= run.st.s)
                                .expect("the gap or beam the bot lifts for");
                            assert!(
                                run.st.s - hz.see_from_s >= 0.4 * v,
                                "seed {seed} {mode:?}: {} at {:.0} m seen from {:.0} m, lift at {:.0} m ({:.1} m/s)",
                                hz.name(),
                                hz.s0,
                                hz.see_from_s,
                                run.st.s,
                                v
                            );
                            if matches!(hz.kind, HazardKind::SideObstacle { .. }) {
                                dodges += 1;
                            }
                            lifting_for = Some(hz.s0);
                        }
                        BotAction::Hold(_) => holds += 1,
                        BotAction::Choose(_) => traps_avoided += 1,
                        _ => {}
                    }
                    if let (Some(s0), BotAction::Cruise | BotAction::Land) = (lifting_for, action) {
                        if run.st.s > s0 {
                            gaps_crossed += 1;
                            lifting_for = None;
                        }
                    }
                    last_action = action;
                }
                assert_eq!(
                    run.st.mode,
                    Mode::OnRail,
                    "seed {seed} {mode:?}: UNFAIR DEATH {:?} at s = {:.0} on {:?} (choices {:?})",
                    run.st.derail_cause,
                    run.st.s,
                    run.track.segment_at(run.st.s).map(|s| s.piece),
                    run.choices
                );
                assert!(
                    run.st.s >= 3000.0,
                    "seed {seed} {mode:?} stalled at {}",
                    run.st.s
                );
                // An un-braked cart never stalls on a planned track (the speed floor, SPEC
                // §5.3), so the runaway cart (§7.6) never appears for it.
                assert!(
                    run.runaway_events.is_empty(),
                    "seed {seed} {mode:?}: runaway events {:?}",
                    run.runaway_events
                );
            }
        }
        eprintln!("{seeds} seeds × 2 modes: {gaps_crossed} one-sided gaps and beams passed ({holds} hold steps, {dodges} dodges), {flights} flights, {traps_avoided} steps leaning away from a Trap default");
        assert!(
            gaps_crossed >= seeds as usize,
            "{gaps_crossed} gaps crossed"
        );
        assert!(dodges >= seeds as usize / 4, "{dodges} dodges");
        assert!(flights > 0);
    }

    /// R6: a full gap on a hand-built track. At speed the cart leaves at the lip, flies and
    /// reattaches past the far rails; crawling into it (as after heavy braking) it comes down
    /// inside the gap and derails there.
    #[test]
    fn full_gap_is_flown_at_speed_and_missed_when_slow() {
        // λ = L·g/(a·v²) ≈ 0.65 at the lip speed: the far rails are cleared by a few metres.
        let jump = Piece::Jump {
            lip_angle: 16.0_f64.to_radians(),
            lip_len: 14.0,
            gap_len: 6.0,
            runout_len: 60.0,
        };
        let mut src = RepeatingSource::new(
            vec![
                Piece::Straight { len: 60.0 },
                jump,
                Piece::Straight { len: 300.0 },
            ],
            TurtleState::new(DVec3::ZERO, 0.0, -4.0_f64.to_radians()),
        );
        let mut track = Track::new();
        src.extend_to(&mut track, 400.0);
        let (s0, s1) = (60.0 + 14.0, 60.0 + 20.0);
        assert_eq!(
            track.rails_at(s0 + 1.0),
            Some(minecart_gen::track::RailsAt::NONE)
        );
        assert_eq!(
            track.rails_at(s0 - 1.0),
            Some(minecart_gen::track::RailsAt::BOTH)
        );
        let params = SimParams::default();
        // Fast: launched at the lip (not before), lands on rails past the gap.
        let mut st = moving(10.0, 18.0);
        let rep = run_until(
            &mut st,
            &params,
            &track,
            10.0,
            |_, _| CartInput::default(),
            |_, rep| rep.lifted_off,
        );
        assert!(rep.lifted_off);
        assert!((st.s - s0).abs() < 0.3, "launched at the lip: {}", st.s);
        let rep = run_until(
            &mut st,
            &params,
            &track,
            10.0,
            |_, _| CartInput::default(),
            |st, rep| rep.landed_air.is_some() || st.mode != Mode::Airborne,
        );
        assert!(rep.landed_air.is_some(), "{:?}", st.derail_cause);
        assert_eq!(st.mode, Mode::OnRail);
        assert!(st.s > s1 + 1.0, "landed past the far rails: {}", st.s);
        assert!(st.s - s0 < 40.0, "but not absurdly far: {}", st.s - s0);
        // Slow: drops into the gap.
        let mut st = moving(s0 - 5.0, 5.0);
        let rep = run_until(
            &mut st,
            &params,
            &track,
            10.0,
            |_, _| CartInput::default(),
            |st, _| st.mode != Mode::OnRail && st.mode != Mode::Airborne,
        );
        assert_eq!(st.mode, Mode::Derailed, "{rep:?}");
        assert_eq!(st.derail_cause, Some(DerailCause::MissedGap));
        assert!(st.s > s0 && st.s < s1, "fell inside the gap at {}", st.s);
        assert!(st.air.is_some(), "crash site kept");
    }

    /// R6: a Trap branch ends at its rubble pile. Riding onto it (replaying the Trap route at
    /// the frog) the cart runs off the end of the rails and derails exactly there; the four
    /// wheel bot alone dies in the first one-sided gap it meets.
    #[test]
    fn dead_ends_derail_and_gaps_kill_a_four_wheel_cart() {
        use minecart_gen::track::HazardKind;
        // Find a seed whose first switch has a Trap route, drive the bot to the frog, then
        // replay that route.
        let mut found = false;
        for seed in 1..=40u64 {
            let mut probe = Run::new(seed, 20.0, RollMode::Physical);
            let bp = crate::bot::BotParams::default();
            let sw = loop {
                probe.step_bot(&bp);
                if let Some(sw) = probe.track.next_switch() {
                    break Some(*sw);
                }
                if probe.st.s > 3000.0 || probe.st.mode != Mode::OnRail {
                    break None;
                }
            };
            let Some(sw) = sw else { continue };
            let Some(trap_route) = sw.routes().find_map(|(r, id)| {
                probe
                    .track
                    .segment_by_id(id)
                    .and_then(|seg| seg.branch)
                    .filter(|b| b.kind == minecart_gen::track::BranchKind::Trap)
                    .map(|_| r)
            }) else {
                continue;
            };
            found = true;
            let mut run = Run::new(seed, 20.0, RollMode::Physical);
            run.replay = Some(vec![(trap_route, false)]);
            let mut end = None;
            while run.st.mode != Mode::Derailed && run.t < 300.0 {
                run.step_bot(&bp);
                if end.is_none() {
                    if let Some(seg) = run.track.segment_at(run.st.s) {
                        if seg.ends_dead() {
                            end = Some(seg.s_end());
                            let hz = seg
                                .hazards
                                .iter()
                                .find(|h| h.kind == HazardKind::DeadEnd)
                                .unwrap();
                            assert!((hz.s1 - seg.s_end()).abs() < 1e-6);
                            assert!((hz.s0 - sw.frog_s).abs() < 1e-6, "tell from the frog");
                        }
                    }
                }
            }
            assert_eq!(
                run.st.mode,
                Mode::Derailed,
                "seed {seed}: rode past the dead end?"
            );
            assert_eq!(
                run.st.derail_cause,
                Some(DerailCause::RanOffEnd),
                "seed {seed}"
            );
            let end = end.expect("was on the dead-end segment");
            assert!(
                (run.st.s - end).abs() < 1e-6,
                "derailed at {} not at the end {end}",
                run.st.s
            );
            // The shortest Trap ends 50 m past the frog (`PlanParams::trap_floor`).
            assert!(run.st.s > sw.frog_s + 49.0);
            break;
        }
        assert!(found, "no Trap in the first switch of 40 seeds");

        // A four-wheel cart that never lifts dies at the first one-sided gap.
        let mut died = false;
        for seed in 1..=40u64 {
            let mut run = Run::new(seed, 20.0, RollMode::Physical);
            let mut inp = CartInput::default();
            let mut gap_ahead = None;
            while run.st.mode != Mode::Derailed && run.st.s < 3000.0 && run.t < 400.0 {
                let rep = run.step(&inp);
                inp.lean = four_wheel_bot(&run.params, &rep);
                if gap_ahead.is_none() {
                    gap_ahead = run
                        .track
                        .hazards_ahead(run.st.s)
                        .into_iter()
                        .find(|(_, h)| matches!(h.kind, HazardKind::OneSidedGap { .. }))
                        .map(|(_, h)| h);
                }
            }
            if let (Some(hz), Mode::Derailed) = (gap_ahead, run.st.mode) {
                if run.st.s >= hz.s0 - 0.5 && run.st.s <= hz.s1 + 0.5 {
                    assert!(
                        matches!(
                            run.st.derail_cause,
                            Some(DerailCause::FellInGap | DerailCause::RailEnd)
                        ),
                        "{:?}",
                        run.st.derail_cause
                    );
                    died = true;
                    break;
                }
            }
        }
        assert!(
            died,
            "no four-wheel cart died in a one-sided gap over 40 seeds"
        );
    }

    /// Put a hazard record on the first segment of a hand-built track.
    fn with_hazard(track: &mut Track, hz: minecart_gen::track::Hazard) {
        let id = track.segments().next().unwrap().id;
        track.segment_by_id_mut(id).unwrap().hazards.push(hz);
    }

    /// R7, SPEC §7.2 side obstacle: a beam high on the right wall kills a cart on four
    /// wheels, and one that lifts the wrong (left) wheels; the bot's dodge (right wheels up,
    /// past the beam's angle) clears it in both player modes.
    #[test]
    fn side_obstacle_hits_a_flat_cart_and_is_dodged_on_two_wheels() {
        use minecart_gen::track::{obstacle_inner, Hazard, HazardKind, Side};
        let phi = 25.0_f64.to_radians();
        let slack = 15.0_f64.to_radians();
        let (y_lo, y_hi) = (0.9, 1.1);
        let inner = obstacle_inner(1.0, 0.45, phi, slack, y_lo, y_hi, 0.1, 0.15).unwrap();
        let hz = Hazard {
            kind: HazardKind::SideObstacle {
                side: Side::Right,
                inner,
                y_lo,
                y_hi,
                phi,
            },
            s0: 150.0,
            s1: 156.0,
            tell_s: 150.0,
            see_from_s: 100.0,
            t_react: 3.0,
            v_hi: 15.0,
            look: 0,
        };
        let make = || {
            let mut t = straight(-3.0, 300.0);
            with_hazard(&mut t, hz);
            t
        };
        type Driver = Box<dyn FnMut(&CartState, &StepReport) -> CartInput>;
        let drive_until =
            |st: &mut CartState, params: &SimParams, track: &Track, mut input: Driver| {
                let mut rep = StepReport::default();
                let mut max_roll: f64 = 0.0;
                while st.s < 175.0 && st.mode == Mode::OnRail {
                    let inp = input(st, &rep);
                    rep = step(st, &inp, params, track, DT);
                    if st.s >= 150.0 - 0.65 && st.s <= 156.0 + 0.65 {
                        max_roll = max_roll.max(st.phi.abs());
                    }
                }
                max_roll
            };
        // Four wheels: the section meets the beam as the cart's front reaches it.
        let track = make();
        let params = SimParams::default();
        let mut st = moving(100.0, 15.0);
        drive_until(
            &mut st,
            &params,
            &track,
            Box::new(|_, _| CartInput::default()),
        );
        assert_eq!(st.derail_cause, Some(DerailCause::HitObstacle));
        assert!((st.s - (150.0 - 0.65)).abs() < 0.3, "hit at {}", st.s);
        // The wrong wheels up (left wheels, the cart leaning over the right rail) still hits.
        let mut st = moving(100.0, 15.0);
        drive_until(
            &mut st,
            &params,
            &track,
            Box::new(|st, _| CartInput {
                lean: if st.s > 135.0 { 1.0 } else { 0.0 },
                brake: 0.0,
            }),
        );
        assert_eq!(st.derail_cause, Some(DerailCause::HitObstacle));
        // The bot dodges: right wheels up past 25°, in both modes.
        for mode in RollMode::PLAYER {
            let params = SimParams {
                roll_mode: mode,
                ..SimParams::default()
            };
            let bp = crate::bot::BotParams::default();
            let mut st = moving(100.0, 15.0);
            let track2 = make();
            let max_roll = drive_until(
                &mut st,
                &params,
                &track,
                Box::new(move |st, rep| crate::bot::drive(&track2, st, rep, &params, &bp).0),
            );
            assert_eq!(
                st.mode,
                Mode::OnRail,
                "{mode:?}: {:?} at {:.1}",
                st.derail_cause,
                st.s
            );
            assert!(
                max_roll >= phi - 1e-6,
                "{mode:?}: dodged with only {:.1}°",
                max_roll.to_degrees()
            );
        }
    }

    /// R7: a Trap's buffer stop or rockfall stops the cart dead where its front meets it.
    #[test]
    fn a_block_stops_the_cart_where_its_front_meets_it() {
        use minecart_gen::track::{BlockKind, Hazard, HazardKind};
        for (kind, cause) in [
            (BlockKind::BufferStop, DerailCause::HitBufferStop),
            (BlockKind::Rockfall, DerailCause::HitRockfall),
        ] {
            let mut track = straight(-3.0, 300.0);
            with_hazard(
                &mut track,
                Hazard {
                    kind: HazardKind::Block { kind },
                    s0: 200.0,
                    s1: 200.0,
                    tell_s: 100.0,
                    see_from_s: 50.0,
                    t_react: 3.0,
                    v_hi: 15.0,
                    look: 0,
                },
            );
            let params = SimParams::default();
            let mut st = moving(150.0, 12.0);
            while st.s < 250.0 && st.mode == Mode::OnRail {
                step(&mut st, &CartInput::default(), &params, &track, DT);
            }
            assert_eq!(st.derail_cause, Some(cause));
            assert!((st.s - 200.0).abs() < 1e-6, "stopped at {}", st.s);
        }
    }

    /// SPEC §7.6 (R7): braking to a stop on a flat, or stalling on a climb and rolling back,
    /// brings a runaway cart from 40 m behind after `T_back` (0 s: the moment the cart stops),
    /// and it rams the player; a cart that
    /// keeps rolling never sees one, and the standing start does not arm the timer.
    #[test]
    fn runaway_cart_rams_a_stalled_cart() {
        let rp = RunawayParams::default();
        let params = SimParams::default();
        // Flat, braked to a stop at 100 m.
        let track = straight(0.0, 400.0);
        let mut st = moving(100.0, 10.0);
        let mut runaway = Runaway::default();
        let mut t = 0.0;
        let mut spawned_at = None;
        let mut spawned_t = None;
        let mut hit_t = None;
        while t < 30.0 && st.mode != Mode::Derailed {
            let inp = CartInput {
                lean: 0.0,
                brake: 1.0,
            };
            step(&mut st, &inp, &params, &track, DT);
            match runaway.step(&mut st, &track, &rp, DT) {
                RunawayEvent::Spawned { s } => {
                    spawned_at = Some(s);
                    spawned_t = Some(t);
                }
                RunawayEvent::Hit { .. } => hit_t = Some(t),
                _ => {}
            }
            t += DT;
        }
        let stop_t = 10.0 / (params.mu_brake * params.gravity);
        let spawned_t = spawned_t.expect("a runaway appeared");
        assert!(
            (spawned_t - (stop_t + rp.t_back)).abs() < 0.3,
            "spawned at {spawned_t:.1} s, stopped at {stop_t:.1} s"
        );
        let s_stop = st.s;
        assert!((spawned_at.unwrap() - (s_stop - rp.spawn_behind)).abs() < 0.5);
        assert_eq!(st.derail_cause, Some(DerailCause::Rammed));
        let chase = (rp.spawn_behind - rp.cart_len) / rp.v_runaway;
        assert!(
            (hit_t.unwrap() - spawned_t - chase).abs() < 0.2,
            "hit at {:.1}",
            hit_t.unwrap()
        );
        // A climb: the cart stalls, rolls back and is rammed on the way down.
        let track = straight(8.0, 400.0);
        let mut st = moving(100.0, 6.0);
        let mut runaway = Runaway::default();
        let mut t = 0.0;
        let mut rolled_back = false;
        while t < 40.0 && st.mode != Mode::Derailed {
            step(&mut st, &CartInput::default(), &params, &track, DT);
            runaway.step(&mut st, &track, &rp, DT);
            rolled_back |= st.v < -1.0;
            t += DT;
        }
        assert!(rolled_back, "never rolled back");
        assert_eq!(st.derail_cause, Some(DerailCause::Rammed));
        // With `T_back` 0 the runaway spawns as the cart stalls near its peak (≈ 113 m) and
        // meets it on the way back down.
        assert!(st.s < 113.0, "rammed at {:.1} m, on the way down", st.s);
        // A rolling cart: no runaway in 30 s; a standing start does not arm the timer.
        let track = straight(-5.0, 600.0);
        let mut st = CartState::at_rest(20.0);
        let mut runaway = Runaway::default();
        let mut t = 0.0;
        let mut events = 0;
        while t < 30.0 && st.mode == Mode::OnRail && st.s < 580.0 {
            step(&mut st, &CartInput::default(), &params, &track, DT);
            if runaway.step(&mut st, &track, &rp, DT) != RunawayEvent::None {
                events += 1;
            }
            t += DT;
        }
        assert_eq!(events, 0);
        let mut st = CartState::at_rest(20.0);
        let mut runaway = Runaway::default();
        for _ in 0..(10.0 / DT) as usize {
            assert_eq!(runaway.step(&mut st, &track, &rp, DT), RunawayEvent::None);
        }
        assert!(!runaway.armed);
    }

    #[test]
    #[ignore]
    fn debug_bot_run() {
        let bp = crate::bot::BotParams::default();
        let seed: u64 = std::env::var("DBG_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(2);
        let mode = if std::env::var("DBG_KIN").is_ok() {
            RollMode::Kinematic
        } else {
            RollMode::Physical
        };
        let mut run = Run::new(seed, 20.0, mode);
        let mut log: std::collections::VecDeque<String> = std::collections::VecDeque::new();
        while run.st.mode != Mode::Derailed && run.st.s < 3000.0 && run.t < 600.0 {
            let (rep, action) = run.step_bot(&bp);
            log.push_back(format!(
                "t {:.2} s {:.1} v {:.1} phi {:.1} pivot {:?} y {:+.2} xeff {:+.2} rails {:?} {:?}",
                run.t,
                run.st.s,
                run.st.v,
                run.st.phi.to_degrees(),
                run.st.pivot,
                run.st.y,
                rep.x_eff,
                rep.rails,
                action
            ));
            if log.len() > 1500 {
                log.pop_front();
            }
        }
        for l in &log {
            eprintln!("{l}");
        }
        eprintln!("{:?} at {}", run.st.derail_cause, run.st.s);
        for (seg, hz) in run.track.hazards_ahead(run.st.s - 150.0) {
            eprintln!("hazard {:?} on {}", hz, seg.piece.name());
        }
    }

    // ---- Golden runs (notes/TESTING.md §5) ----

    fn golden_compare(name: &str, lines: Vec<String>) {
        let path = format!("{}/golden/{name}.txt", env!("CARGO_MANIFEST_DIR"));
        let text = lines.join("\n") + "\n";
        if std::env::var("UPDATE_GOLDEN").is_ok() || !std::path::Path::new(&path).exists() {
            std::fs::write(&path, &text).unwrap();
        }
        let expected = std::fs::read_to_string(&path).unwrap();
        let parse = |t: &str| -> Vec<Vec<f64>> {
            t.lines()
                .filter(|l| !l.starts_with('#'))
                .map(|l| l.split_whitespace().map(|x| x.parse().unwrap()).collect())
                .collect()
        };
        let (a, b) = (parse(&text), parse(&expected));
        assert_eq!(
            a.len(),
            b.len(),
            "{name}: trace length changed; UPDATE_GOLDEN=1 if intended"
        );
        for (x, y) in a.iter().zip(&b) {
            // t, s, v, φ, mode: a tuning change moves these by far more than float noise.
            assert!(
                (x[1] - y[1]).abs() < 0.02 && (x[2] - y[2]).abs() < 0.02 && (x[3] - y[3]).abs() < 0.01 && x[4] == y[4],
                "{name}: trace changed at t = {}: {x:?} vs golden {y:?}; UPDATE_GOLDEN=1 if intended",
                x[0]
            );
        }
    }

    fn trace_line(t: f64, st: &CartState) -> String {
        let mode = match st.mode {
            Mode::OnRail => 0,
            Mode::Airborne => 1,
            Mode::Derailed => 2,
        };
        format!("{t:.1} {:.4} {:.4} {:.5} {mode}", st.s, st.v, st.phi)
    }

    /// The feel the user approved in R2: the demo loop with a scripted two-wheel window, then
    /// the bot. Any change to the roll or along-track numbers shows up here.
    #[test]
    fn golden_run_r2_demo_loop() {
        let track = demo_track();
        let params = SimParams::default();
        let mut st = CartState::at_rest(20.0);
        let mut lines = vec![
            "# t s v phi mode (R2 demo loop, lean 1.0 at 8-8.5 s, 25° hold to 14 s, bot from 16 s)"
                .to_string(),
        ];
        let mut rep = StepReport::default();
        let steps = (60.0 / DT).round() as usize;
        for k in 0..=steps {
            let t = k as f64 * DT;
            if k % 60 == 0 {
                lines.push(trace_line(t, &st));
            }
            if k == steps {
                break;
            }
            let lean = if t < 8.0 {
                0.0
            } else if t < 8.5 {
                1.0
            } else if t < 14.0 {
                balance_controller(&params, &st, 25.0_f64.to_radians(), rep.f_r, rep.f_u)
            } else if t < 16.0 {
                0.0
            } else {
                four_wheel_bot(&params, &rep)
            };
            rep = step(
                &mut st,
                &CartInput { lean, brake: 0.0 },
                &params,
                &track,
                DT,
            );
        }
        assert_eq!(st.mode, Mode::OnRail, "{:?} at {}", st.derail_cause, st.s);
        golden_compare("r2_demo_loop", lines);
    }

    /// Planner + sim on seed 1 with the bot: guards the planner's output and the airborne
    /// physics together.
    #[test]
    fn golden_run_seed_1() {
        let mut run = Run::new(1, 20.0, RollMode::Physical);
        let mut lines = vec!["# t s v phi mode (seed 1, fairness bot)".to_string()];
        let bp = crate::bot::BotParams::default();
        let steps = (90.0 / DT).round() as usize;
        for k in 0..=steps {
            if k % 60 == 0 {
                lines.push(trace_line(run.t, &run.st));
            }
            if k == steps {
                break;
            }
            run.step_bot(&bp);
        }
        assert_eq!(
            run.st.mode,
            Mode::OnRail,
            "{:?} at {}",
            run.st.derail_cause,
            run.st.s
        );
        golden_compare("seed_1_bot", lines);
    }
}
