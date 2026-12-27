//! The fairness bot (SPEC §14, R6): a look-ahead driver for the headless tests and the app's
//! `--bot`. It leans like the R2 four-wheel bot (the effective-gravity line between the rails),
//! and on top of that reads the planner's hazard records on the committed path: before a
//! **one-sided gap** it lifts the wheels on the gap's side `lift_lead` seconds early and holds the
//! shallow pose with the [`balance_controller`] (or the kinematic lean mapping) until the rail
//! has resumed; it never brakes, so a **full gap** is simply flown; in the air it levels the
//! roll; and at a switch whose default route is a **Trap** it leans toward a non-Trap route.
//! The tests assert that acting this late is always early enough (the tell was in sight), which
//! is what the fairness rule promises a player.

use minecart_gen::track::{
    BlockKind, BranchKind, HazardKind, Route, SegmentId, Side, Switch, Track,
};

use crate::{
    balance_controller, CartInput, CartState, Mode, Pivot, RollMode, SimParams, StepReport,
};

/// How far past the pivot rail the effective-gravity line is put to start a lift, metres: a
/// little for a gap's shallow pose, a little more for a dodge's steeper one. An inverted
/// pendulum gains roll rate fast; a lift started with a full lean reached 40° before the hold
/// could catch it and tipped over in a curve (seed 34), so a dodge starts earlier instead.
const LIFT_MARGIN: f64 = 0.12;
const DODGE_LIFT_MARGIN: f64 = 0.16;
/// Roll target (radians, through the rail plane) used to bring lifted wheels down for good.
const LAND_THROUGH: f64 = 6.0 * std::f64::consts::PI / 180.0;
/// Above this roll the landing lean is simply full toward the rail, radians.
const LAND_FULL_ABOVE: f64 = 5.0 * std::f64::consts::PI / 180.0;

/// The bot's own constants.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BotParams {
    /// Seconds before a one-sided gap at which the lift starts.
    pub lift_lead: f64,
    /// The two-wheel roll held over a one-sided gap (the planner demands `gap_phi` = 15°).
    pub phi_gap: f64,
    /// Metres past the gap's end before the wheels are let down.
    pub settle: f64,
    /// Seconds before a side obstacle at which the dodge lift starts (R7), and how much steeper
    /// than the obstacle's demanded roll the dodge is held.
    pub dodge_lead: f64,
    pub dodge_extra: f64,
    /// Metres before a frog at which a Trap default is leaned away from.
    pub switch_lead: f64,
    /// Whether a default that runs into a closed lane's stops is leaned away from like a Trap (the
    /// game's `--bot`, so that a hidden ride goes on; the tests ride into closed lanes on purpose).
    pub shun_stops: bool,
    /// The switch deadzone (`PlanParams::switch_deadzone`), so the lean counts.
    pub deadzone: f64,
}

impl Default for BotParams {
    fn default() -> Self {
        Self {
            lift_lead: 0.9,
            phi_gap: 15.0_f64.to_radians(),
            settle: 1.5,
            dodge_lead: 1.6,
            dodge_extra: 7.0_f64.to_radians(),
            switch_lead: 40.0,
            shun_stops: false,
            deadzone: 0.12,
        }
    }
}

/// What the bot decided this step (for logs and the tests' bookkeeping).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BotAction {
    /// Four wheels, balancing the curve.
    Cruise,
    /// Leaning to lift the wheels on this side before a gap or a side obstacle there.
    Lift(Side),
    /// Holding the two-wheel pose over the gap, or past the obstacle, on this side.
    Hold(Side),
    /// Levelling the roll in the air.
    Air,
    /// Bringing the lifted wheels back down after a gap (or any lift).
    Land,
    /// Leaning toward a route at the next frog (the default is a Trap).
    Choose(Route),
}

/// The ideal four-wheel lean: the effective-gravity line passes between the rails
/// (`x_eff → 0`), clamped to the lean range.
pub fn four_wheel_lean(params: &SimParams, rep: &StepReport) -> f64 {
    if rep.f_u >= -1e-6 {
        return 0.0;
    }
    (params.h * rep.f_r / rep.f_u / params.y_max).clamp(-1.0, 1.0)
}

/// The lean that holds roll `phi` (unsigned) on `pivot` in the current mode.
fn hold_lean(
    params: &SimParams,
    state: &CartState,
    rep: &StepReport,
    pivot: Pivot,
    phi: f64,
) -> f64 {
    let sign = pivot.sign();
    if params.roll_mode == RollMode::Kinematic {
        // Invert the kinematic mapping: x_eff for the target roll, then the y that gives it.
        // The roll a lean can ask for ends at `kin_phi_max`; a target past it saturates the
        // lean, and a bank ramping in under a saturated lean then rolls the cart on to
        // `phi_fail` (seed 51, R7), so the target is capped a little under the maximum.
        let phi = phi.min(0.93 * params.kin_phi_max);
        let span = (params.y_max - params.kin_deadband).max(1e-3);
        let x_t = sign * (params.kin_deadband + span * phi / params.kin_phi_max);
        let shift = if rep.f_u < -1e-6 {
            params.h * rep.f_r / rep.f_u
        } else {
            0.0
        };
        ((x_t + shift) / params.y_max).clamp(-1.0, 1.0)
    } else {
        balance_controller(params, state, sign * phi, rep.f_r, rep.f_u)
    }
}

/// Whether every known way on from the start of `id` ends at buffer stops: a closed lane of the
/// new mine, whose branches are all of kind Trunk. (Where the known track ends, no.)
fn leads_into_a_stop(track: &Track, id: SegmentId) -> bool {
    let Some(seg) = track.segment_by_id(id) else {
        return false;
    };
    let stop = HazardKind::Block {
        kind: BlockKind::BufferStop,
    };
    if seg.hazards.iter().any(|h| h.kind == stop) {
        return true;
    }
    let mut next = track.segments().filter(|x| x.parent == Some(id)).peekable();
    next.peek().is_some() && next.all(|x| leads_into_a_stop(track, x.id))
}

/// The lean a cautious cart takes at `sw`: zero unless the default route is a Trap or, with
/// `shun_stops`, runs into a closed lane, then
/// `lean_mag` toward the best non-Trap route (Safe first). Mirrors `Planner::safe_lean`.
pub fn safe_lean(
    track: &Track,
    sw: &Switch,
    lean_mag: f64,
    shun_stops: bool,
) -> Option<(Route, f64)> {
    let kind_of = |id| {
        track
            .segment_by_id(id)
            .and_then(|seg| seg.branch)
            .map(|b| b.kind)
    };
    let ends = |id| shun_stops && leads_into_a_stop(track, id);
    let trap = sw.branch(sw.default_route).and_then(kind_of) == Some(BranchKind::Trap);
    if !trap && !sw.branch(sw.default_route).is_some_and(ends) {
        return None;
    }
    let rank = |k: Option<BranchKind>| match k {
        Some(BranchKind::Safe) => 0,
        Some(BranchKind::Trunk) | Some(BranchKind::Fast) => 1,
        Some(BranchKind::Rich) => 2,
        Some(BranchKind::Trap) | None => 9,
    };
    let (route, _) = sw
        .routes()
        .filter(|(r, id)| *r != sw.default_route && (trap || !ends(*id)))
        .min_by_key(|(_, id)| rank(kind_of(*id)))?;
    let lean = match route {
        Route::Left => -lean_mag,
        Route::Right => lean_mag,
        Route::Straight => return None,
    };
    Some((route, lean))
}

/// One step of the bot: the input to apply and what it is doing.
pub fn drive(
    track: &Track,
    state: &CartState,
    rep: &StepReport,
    params: &SimParams,
    bp: &BotParams,
) -> (CartInput, BotAction) {
    let input = |lean: f64| CartInput { lean, brake: 0.0 };
    if state.mode == Mode::Airborne {
        // Level out before the landing (the kinematic roll follows the lean, so zero it).
        let lean = if params.roll_mode == RollMode::Kinematic {
            0.0
        } else {
            (-2.0 * state.phi - 0.6 * state.phi_dot).clamp(-1.0, 1.0)
        };
        return (input(lean), BotAction::Air);
    }
    let v = state.v.max(1.0);
    for (_, hz) in track.hazards_ahead(state.s) {
        // A one-sided gap wants a shallow pose on the far rail; a side obstacle (R7) a roll
        // past its dodge angle on the far rail, started earlier and with a full lean.
        let (side, phi_hold, lead, margin) = match hz.kind {
            HazardKind::OneSidedGap { side } => (side, bp.phi_gap, bp.lift_lead, LIFT_MARGIN),
            HazardKind::SideObstacle { side, phi, .. } => {
                (side, phi + bp.dodge_extra, bp.dodge_lead, DODGE_LIFT_MARGIN)
            }
            _ => continue,
        };
        if state.s < hz.s0 - lead * v {
            break;
        }
        if state.s > hz.s1 + bp.settle {
            continue;
        }
        // Lift the wheels on the hazard's side: pivot on the other rail.
        let want = match side {
            Side::Left => Pivot::Right,
            Side::Right => Pivot::Left,
        };
        return if state.pivot == want {
            (
                input(hold_lean(params, state, rep, want, phi_hold)),
                BotAction::Hold(side),
            )
        } else if state.pivot == Pivot::Both {
            // Start the lift with the effective-gravity line a little past the pivot rail,
            // not a full lean: in a curve that already tilts toward the lift a full lean
            // throws the cart over before the hold can catch it.
            let shift = if rep.f_u < -1e-6 {
                params.h * rep.f_r / rep.f_u
            } else {
                0.0
            };
            let y = want.sign() * (params.b + margin) + shift;
            (
                input((y / params.y_max).clamp(-1.0, 1.0)),
                BotAction::Lift(side),
            )
        } else {
            // On the wrong rail (the other half of a chained pair, SPEC §7.3): bring the
            // wheels down fast, a full lean toward the rail, and lift again next.
            (input(-state.pivot.sign()), BotAction::Land)
        };
    }
    // The next frog, when it is close: a Trap default is leaned away from; otherwise the bot
    // makes sure it arrives on four wheels, so an incidental two-wheel pose (the pivot side is
    // the choice signal there) cannot pick a Trap by accident.
    // (The app decides a few metres past the frog node, where the rails part, so the switch
    // stays "near" until it is resolved and gone.)
    let frog_near = track
        .next_switch()
        .filter(|sw| sw.frog_s - state.s < bp.switch_lead);
    // Well past the deadzone (the lean that balanced the curve before the frog lags its easing
    // by a fraction of a second, and the choice must win against that), but short of the lift
    // threshold `b`: a lean held exactly at `b` for a few seconds is the unstable equilibrium
    // and tips the cart over on a straight.
    let lean_mag = (bp.deadzone + 0.5).min((params.b - 0.05) / params.y_max);
    let choice = frog_near.and_then(|sw| safe_lean(track, sw, lean_mag, bp.shun_stops));
    let cruise = four_wheel_lean(params, rep);
    if state.pivot != Pivot::Both {
        // On two wheels the choice signal is the pivot side: flip to the route's side if the
        // cart is up on the wrong rail, else keep the choosing lean (the easy mode lifts at
        // exactly the deadzone, so letting the wheels down here would undo the choice).
        if let Some((route, lean)) = choice {
            let want = if lean > 0.0 {
                Pivot::Right
            } else {
                Pivot::Left
            };
            if state.pivot != want {
                return (input(lean.signum()), BotAction::Choose(route));
            }
            return (
                input((cruise + lean).clamp(-1.0, 1.0)),
                BotAction::Choose(route),
            );
        }
        // Still on two wheels with nothing to hold for: bring the wheels down. In a curve the
        // four-wheel lean (`x_eff → 0`) is not enough for that once the cart is up on the
        // outer rail, so this is the balance controller aimed a little *past* the rail (a
        // target of exactly zero would hover with the wheels just above it).
        // Far from the rail a full lean toward it brings the wheels down fastest; the last
        // degrees are steered so the landing is not a slam.
        let lean = if state.phi.abs() > LAND_FULL_ABOVE {
            -state.pivot.sign()
        } else {
            hold_lean(params, state, rep, state.pivot, -LAND_THROUGH)
        };
        return (input(lean), BotAction::Land);
    }
    if let Some((route, lean)) = choice {
        // The choice signal is the lean *past balance* (`choice_signal`), so the route's lean
        // goes on top of the lean that balances the curve.
        return (
            input((cruise + lean).clamp(-1.0, 1.0)),
            BotAction::Choose(route),
        );
    }
    (input(cruise), BotAction::Cruise)
}
