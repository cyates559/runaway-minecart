//! The level crossings to ride (round `yard-1`, third ride): two one-way lines square across each
//! other at the same height, and with a **connecting curve** (the user's drawing, 2026-12-23) a
//! way to leave one before the crossing and join the other past it, the way that one runs.
//!
//! Both lines fall alike, so the plane they share is tilted a little to the side the other line
//! runs to: that is all the bank there is, and the curve lies in the same plane.

use super::switches::coast;
use super::{plunges::SPEED, Crossing, Lap, Switch};
use crate::track::{Piece, Route, Turtle, TurtleState, EASE_LEN};

/// The slope of both lines, degrees: the curve's middle is 1.4 times as steep, and still lies on
/// the bed and not on timber.
const PITCH_DEG: f64 = -5.5;
/// The curve's radius, metres: the switches' own.
const RADIUS: f64 = 71.0;
/// From the points until the ties have parted, and the stretch over which the curve runs into
/// the other line, metres.
const LEAD: f64 = 22.0;
const JOIN: f64 = 20.0;
/// How much of the other line is laid before the crossing, and past it where nothing joins.
const BEFORE: f64 = 70.0;
const AFTER: f64 = 70.0;

/// The bank of the plane in which a line square to this one falls alike, radians.
fn tilt(side: f64) -> f64 {
    side * PITCH_DEG.to_radians().abs().tan().asin()
}

/// Into that plane, and out of it at the end of a way that came round by `turned` of a right
/// angle.
fn roll(len: f64, from: f64, to: f64) -> Piece {
    let slope = PITCH_DEG.to_radians();
    Piece::Roll {
        len,
        slope: (slope, slope),
        bank: (from, to),
        bend: (0.0, 0.0),
    }
}

/// Straight over the other line, which runs to `side`; no choice.
fn plain(lap: &mut Lap, side: f64) {
    let bank = tilt(side);
    let own = [Piece::Straight { len: 80.0 }, roll(30.0, bank, 0.0)];
    let run_up = [roll(30.0, 0.0, bank)];
    let crossing = Crossing {
        at: 60.0,
        side,
        before: BEFORE,
        after: AFTER,
    };
    lap.crossings
        .push((lap.pieces.len() + run_up.len(), crossing));
    lap.mark("straight over another line".to_string(), &run_up, &own);
}

/// The switch of a crossing whose connecting curve leads onto the other line.
pub fn with_curve(side: f64) -> (Piece, Switch) {
    let bank = tilt(side);
    let k = -side / RADIUS;
    let quarter = std::f64::consts::FRAC_PI_2 * RADIUS;
    let lens = [LEAD, quarter - LEAD - JOIN, JOIN, EASE_LEN];
    let bends = [(0.0, k), (k, k), (k, k), (k, 0.0)];
    let mut curve: Vec<Piece> = lens
        .iter()
        .zip(bends)
        .map(|(&len, (from, to))| Piece::Plane { len, from, to })
        .collect();
    // Where the curve ends, seen flat from the points: as far on as the other line crosses.
    let flat = TurtleState::new(glam::DVec3::ZERO, 0.0, 0.0);
    let end = curve.iter().fold(flat, |at, p| Turtle::integrate(at, p).1);
    let mut over: Vec<Piece> = lens.iter().map(|&len| Piece::Straight { len }).collect();
    over.push(roll(40.0, bank, 0.0));
    curve.push(roll(40.0, -bank, 0.0));
    let to = if side > 0.0 {
        Route::Right
    } else {
        Route::Left
    };
    let switch = Switch {
        ways: vec![(Route::Straight, over), (to, curve)],
        default: Route::Straight,
        crossing: Some(Crossing {
            at: -end.pos.z,
            side,
            before: BEFORE,
            after: end.pos.x * side,
        }),
    };
    (roll(30.0, 0.0, bank), switch)
}

/// The lap: a crossing without a choice, then one with a curve to each side.
pub fn build() -> Lap {
    let mut lap = Lap::new(PITCH_DEG);
    lap.noun = "crossing";
    lap.push(Piece::Straight { len: 60.0 });
    plain(&mut lap, 1.0);
    lap.push(Piece::Straight { len: 90.0 });
    for (side, name) in [(1.0, "right"), (-1.0, "left")] {
        let (into, switch) = with_curve(side);
        let words = format!("straight over, or by the curve onto the line to the {name}");
        lap.switch(words, &[into], switch);
        lap.push(Piece::Straight { len: 90.0 });
    }
    debug_assert!({
        let level = TurtleState::new(glam::DVec3::ZERO, 0.0, PITCH_DEG.to_radians());
        coast(level, SPEED, &lap.pieces).1 > 12.0
    });
    lap
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both ways out end on lines that fall alike, and the curve ends on the other line facing
    /// the way it runs.
    #[test]
    fn the_curve_ends_on_the_other_line() {
        for side in [1.0, -1.0] {
            let (into, switch) = with_curve(side);
            let c = switch.crossing.unwrap();
            let start =
                TurtleState::new(glam::DVec3::new(4.0, 9.0, 2.0), 0.6, PITCH_DEG.to_radians());
            let points = Turtle::integrate(start, &into).1;
            let to = switch.ways[1].0;
            let way = switch.way(to);
            let end = way[..4]
                .iter()
                .fold(points, |at, p| Turtle::integrate(at, p).1);
            let other = points.square(c.at, side * c.after, side);
            assert!(
                (end.pos - other.pos).length() < 1e-3,
                "{:?}",
                end.pos - other.pos
            );
            assert!((end.yaw - other.yaw).abs() < 1e-3);
            assert!((end.pitch - other.pitch).abs() < 1e-3 && (end.bank - other.bank).abs() < 1e-3);
            assert!((end.pitch - PITCH_DEG.to_radians()).abs() < 1e-3);
            let out = Turtle::integrate(end, &way[4]).1;
            assert!(out.bank.abs() < 1e-3 && (out.pitch - PITCH_DEG.to_radians()).abs() < 1e-3);
            // The crossing is on one piece, clear of its ends.
            assert!(c.at > LEAD + 5.0 && c.at < way[..2].iter().map(Piece::len).sum::<f64>() - 5.0);
        }
    }
}
