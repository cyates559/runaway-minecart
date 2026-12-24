//! The first line of the new mine to ride (round `mine-1`, user 2026-12-23): 870 m that
//! nobody picked, in a plain tunnel, as a lap of the test yard. The test mine winds more than
//! twice as much as today's game; the user has seen that on film and not felt it, and this
//! ride answers whether it is too much, right or too little.
//!
//! The bends are the ones `notes/rounds/places/real-bends/first-ride.txt` lists, written out
//! by the test mine's program (seed 3, 250 m down, place (0, 1, 4), line 1): the first line of
//! 700 m or more that can be laid in the game's own pieces, winds as the mine does, and stays
//! 8 m or more from itself. They are kept as numbers so that the ride stays the same when the
//! generator changes.

use crate::track::Piece;
use crate::yard::Lap;

/// The slope of the line all the way down, degrees: the usual one 250 m down.
pub const PITCH_DEG: f64 = -6.32;
/// The speed a run and every new try begins at, m/s: about the mine's own at that depth. The
/// yard's 8 m/s would reach it only after some 300 m.
pub const SPEED: f64 = 20.0;
/// The length the yard's slope changes to the line's over, and back at the end, metres.
pub const GRADE_LEN: f64 = 30.0;
/// What every bend leaves the rider to lean against, radians (25 degrees).
const PULL: f64 = 0.436;

/// The line: metres of straight before a bend, then the bend's radius, its angle (radians,
/// positive left), its bank and the metres it eases in and out over.
/// All the digits are needed: the last bend is exactly as short as its eases allow.
const LINE: [(f64, f64, f64, f64, f64); 6] = [
    (
        16.097950071963638,
        23.336464541595312,
        4.30921291719762,
        0.5572612102854797,
        6.0,
    ),
    (
        83.3632078523431,
        40.04559190259283,
        4.572139259604826,
        0.2936362990359273,
        6.0,
    ),
    (
        26.42173107636903,
        35.767197650634586,
        -4.865914753598915,
        0.35001404605697956,
        6.0,
    ),
    (
        40.157188487701504,
        20.607092791426815,
        -3.45369564485717,
        0.6126346077696161,
        6.579131916516368,
    ),
    (
        36.13174152788587,
        25.61454653191076,
        -1.7022315698802544,
        0.5138988762362007,
        6.0,
    ),
    (
        31.808902282562926,
        21.72733446377606,
        -0.22661903785234605,
        0.5894520573748583,
        6.330172658789033,
    ),
];
/// The straight after the last bend, metres.
const LAST: f64 = 15.035227327842627;

/// The lap's pieces, from the yard's slope `yard_pitch_deg` and back to it.
pub fn pieces(yard_pitch_deg: f64) -> Vec<Piece> {
    let steeper = (PITCH_DEG - yard_pitch_deg).to_radians();
    let grade = |pitch_delta| Piece::Grade {
        len: GRADE_LEN,
        pitch_delta,
    };
    let mut out = vec![grade(steeper)];
    for (len, radius, angle, bank, ease) in LINE {
        out.push(Piece::Straight { len });
        out.push(Piece::Bend {
            radius,
            angle,
            bank,
            pull: PULL,
            ease,
            lead_len: 0.0,
            lead_radius: 0.0,
        });
    }
    out.push(Piece::Straight { len: LAST });
    out.push(grade(-steeper));
    out
}

/// The lap of the yard's list (`--lap mine1`): one thing to ride, the whole line.
pub(crate) fn lap() -> Lap {
    let mut lap = Lap::new(crate::yard::PITCH_DEG);
    lap.noun = "line";
    let all = pieces(crate::yard::PITCH_DEG);
    if let [first, line @ .., last] = all.as_slice() {
        lap.push(*first);
        lap.mark("a line of the new mine".to_string(), &[], line);
        lap.push(*last);
    }
    lap
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::track::{Band, Sample, SpeedModel, Turtle, TurtleState};
    use glam::DVec3;

    /// Two laps and a bit through the game's integrator, from the yard's slope.
    fn ridden(laps: usize) -> Vec<Sample> {
        let pitch = crate::yard::PITCH_DEG;
        let mut at = TurtleState::new(DVec3::ZERO, 0.0, pitch.to_radians());
        let mut out: Vec<Sample> = Vec::new();
        for _ in 0..laps {
            for piece in pieces(pitch) {
                let (samples, end) = Turtle::integrate(at, &piece);
                let skip = usize::from(!out.is_empty());
                out.extend(samples.into_iter().skip(skip));
                at = end;
            }
        }
        out
    }

    /// The line is as long and winds as much as the one that was chosen, a lap ends on the
    /// slope it began at, the line never comes near itself lap after lap, and a cart that
    /// begins at [`SPEED`] keeps about that speed and is never tipped by a bend.
    #[test]
    fn the_first_line_is_the_one_that_was_chosen() {
        let all = pieces(crate::yard::PITCH_DEG);
        let len: f64 = all.iter().map(Piece::len).sum();
        let line = len - 2.0 * GRADE_LEN;
        let turned: f64 = LINE.iter().map(|b| b.2.abs().to_degrees()).sum();
        let track = ridden(3);
        let one = track.iter().filter(|p| p.s <= len).count();
        let pitch_at = |i: usize| track[i].frame.tangent.y.asin().to_degrees();
        let mut nearest = f64::INFINITY;
        for a in (0..track.len()).step_by(8) {
            for b in (a..track.len()).step_by(8) {
                if track[b].s - track[a].s > 60.0 {
                    nearest = nearest.min((track[a].frame.pos - track[b].frame.pos).length());
                }
            }
        }
        let model = SpeedModel::default();
        let start = Band {
            lo: SPEED,
            hi: SPEED,
        };
        let bands = model.integrate(&track, start, 1.0);
        let (mut slow, mut fast, mut time, mut tilt) = (f64::INFINITY, 0.0f64, 0.0, 0.0f64);
        for i in 0..one {
            slow = slow.min(bands[i].lo);
            fast = fast.max(bands[i].hi);
            tilt = tilt.max(model.tilt(&track[i].frame, bands[i].hi).to_degrees());
            if i > 0 {
                time += (track[i].s - track[i - 1].s) / bands[i].lo;
            }
        }
        let falls = track[0].frame.pos.y - track[one - 1].frame.pos.y;
        println!(
            "line {line:.1} m, lap {len:.1} m, falls {falls:.1} m, turns {turned:.0} degrees \
             ({:.0} a km); nearest {nearest:.1} m; {time:.1} s without a lean, {slow:.1} to \
             {fast:.1} m/s; pull at most {tilt:.1} degrees; slope {:.2} at the start, {:.2} at \
             the end",
            turned / line * 1000.0,
            pitch_at(0),
            pitch_at(one - 1),
        );
        assert!((line - 870.0).abs() < 2.0);
        assert!((turned / line * 1000.0 - 1260.0).abs() < 10.0);
        assert!((pitch_at(one - 1) - crate::yard::PITCH_DEG).abs() < 0.2);
        assert!(nearest > 8.0);
        assert!(slow > 15.0 && fast < 25.0);
        assert!(tilt < 46.0);
    }
}
