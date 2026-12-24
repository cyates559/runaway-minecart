//! The level crossings to ride (round `yard-1`, third ride): two one-way lines across each other
//! at the same height, at any angle (the user, 2026-12-23: "I'd like all kinds of level crossings
//! at different angles"), and with a **connecting curve** (their drawing) a way to leave one
//! before the crossing and join the other past it, the way that one runs.
//!
//! Both lines fall alike, so the plane they share is tilted to the side the other line heads to,
//! more the wider the angle: that is all the bank there is, and the curve lies in that plane.

use super::{Crossing, Lap, Switch};
use crate::track::{Piece, Route, Turtle, TurtleState, EASE_LEN};

/// The slope of both lines, degrees: the middle of a curve through a right angle is 1.4 times as
/// steep, and still lies on the bed and not on timber.
const PITCH_DEG: f64 = -5.5;
/// The curve's radius, metres: a bit tighter than the switches' 71 (the user: "a tad tighter").
const RADIUS: f64 = 60.0;
/// From the points until the ties have parted, and the stretch over which the curve runs into
/// the other line (with its last ease), metres.
const LEAD: f64 = 20.0;
const JOIN: f64 = 14.0;
/// How much of the other line is laid before the crossing, and past it where nothing joins.
const BEFORE: f64 = 70.0;
const AFTER: f64 = 70.0;

/// The bank of the plane in which a line heading `angle` off this one falls alike, radians.
fn tilt(angle: f64) -> f64 {
    (PITCH_DEG.to_radians().abs().tan() * (angle * 0.5).tan()).asin()
}

/// Into that plane, and out of it.
fn roll(len: f64, from: f64, to: f64) -> Piece {
    let slope = PITCH_DEG.to_radians();
    Piece::Roll {
        len,
        slope: (slope, slope),
        bank: (from, to),
        bend: (0.0, 0.0),
    }
}

/// Straight over the other line, which heads `angle` degrees to the right; no choice.
fn plain(lap: &mut Lap, angle: f64) {
    let words = format!("straight over another line, at {:.0} degrees", angle.abs());
    let angle = angle.to_radians();
    let bank = tilt(angle);
    let own = [Piece::Straight { len: 60.0 }, roll(30.0, bank, 0.0)];
    let run_up = [roll(30.0, 0.0, bank)];
    let crossing = Crossing {
        at: 40.0,
        angle,
        before: BEFORE,
        after: AFTER,
    };
    lap.crossings
        .push((lap.pieces.len() + run_up.len(), crossing));
    lap.mark(words, &run_up, &own);
}

/// The piece that leads to a crossing with a connecting curve onto the other line, and its
/// switch. The other line heads `angle` degrees to the right (negative: left); under 40 the
/// curve has no room, over 90 it is long and steep enough to need timber.
pub fn with_curve(angle: f64) -> (Piece, Switch) {
    assert!((40.0..=90.0).contains(&angle.abs()));
    let (side, angle) = (angle.signum(), angle.to_radians());
    let bank = tilt(angle);
    let k = -side / RADIUS;
    let round = angle.abs() * RADIUS;
    let curve = [
        (LEAD, 0.0, k),
        (round - LEAD - JOIN, k, k),
        (JOIN, k, k),
        (EASE_LEN, k, 0.0),
    ];
    let mut curve: Vec<Piece> = curve
        .into_iter()
        .map(|(len, from, to)| Piece::Plane { len, from, to })
        .collect();
    // Where the curve ends, seen flat from the points, and from there back to the crossing.
    let flat = TurtleState::new(glam::DVec3::ZERO, 0.0, 0.0);
    let end = curve.iter().fold(flat, |at, p| Turtle::integrate(at, p).1);
    let after = end.pos.x / angle.sin();
    let at = -end.pos.z - after * angle.cos();
    // Straight over in as many pieces and as many metres; the crossing lies on the second.
    let len = round + EASE_LEN;
    let mut over: Vec<Piece> = [LEAD, len - LEAD - 2.0, 1.0, 1.0]
        .into_iter()
        .map(|len| Piece::Straight { len })
        .collect();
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
            at,
            angle,
            before: BEFORE,
            after,
        }),
    };
    (roll(30.0, 0.0, bank), switch)
}

/// The angles on the lap, degrees to the right: without a choice, and with a curve.
pub const PLAIN: [f64; 3] = [90.0, 35.0, -125.0];
pub const CURVED: [f64; 5] = [50.0, -70.0, 90.0, -40.0, 60.0];

pub fn build() -> Lap {
    let mut lap = Lap::new(PITCH_DEG);
    lap.noun = "crossing";
    lap.push(Piece::Straight { len: 60.0 });
    for angle in PLAIN {
        plain(&mut lap, angle);
        lap.push(Piece::Straight { len: 70.0 });
    }
    for angle in CURVED {
        let (into, switch) = with_curve(angle);
        let words = format!(
            "straight over, or by the curve onto the line to the {}, at {:.0} degrees",
            if angle > 0.0 { "right" } else { "left" },
            angle.abs()
        );
        lap.switch(words, &[into], switch);
        lap.push(Piece::Straight { len: 80.0 });
    }
    lap
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both ways out end on lines that fall alike, and the curve ends on the other line facing
    /// the way it runs.
    #[test]
    fn the_curve_ends_on_the_other_line() {
        for angle in CURVED {
            let (into, switch) = with_curve(angle);
            let c = switch.crossing.unwrap();
            let start =
                TurtleState::new(glam::DVec3::new(4.0, 9.0, 2.0), 0.6, PITCH_DEG.to_radians());
            let points = Turtle::integrate(start, &into).1;
            let to = switch.ways[1].0;
            let way = switch.way(to);
            let end = way[..4]
                .iter()
                .fold(points, |at, p| Turtle::integrate(at, p).1);
            let other = points.heading(
                c.at + c.after * c.angle.cos(),
                c.after * c.angle.sin(),
                c.angle,
            );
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
            assert!(
                c.at > LEAD + 3.5 && c.at < switch.joined_at() - 5.5,
                "{:.1}",
                c.at
            );
        }
    }
}
