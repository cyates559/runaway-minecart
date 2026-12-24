//! Small drops and humps (round `mine-1`; the user rode them on `--lap hops`, 2026-12-24):
//! ordinary bits of a line, laid in the straights that no switch and no highlight needs. Each
//! begins and ends on the straight it takes the place of, so nothing else of the line moves.
//! Their bends are as sharp as those ridden, for the speed there; the wheels stay on.

use glam::DVec3;

use crate::track::{Piece, Turtle, TurtleState, CREST_APEX_EASE, EASE_LEN};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Small {
    /// The track dips away and eases back.
    Drop,
    /// A small rise.
    Hump,
}

/// What a bend takes off the weight at a lip or a top, puts on at a hump's foot and at a
/// drop's, times the weight.
const LIGHT: f64 = 0.72;
const HUMP_FOOT: f64 = 0.6;
const DROP_FOOT: f64 = 0.85;
/// The angles looked at, degrees, the largest that fits is taken: up to those ridden.
const HUMPS: [f64; 6] = [9.0, 8.0, 7.0, 6.0, 5.0, 4.5];
const DROPS: [f64; 7] = [12.0, 11.0, 10.0, 9.0, 8.0, 7.0, 6.0];

#[derive(Clone, Debug)]
pub struct Hop {
    pub what: Small,
    pub pieces: Vec<Piece>,
    pub len: f64,
    /// How much of the straight it takes up; it is a little longer itself.
    pub on: f64,
}

/// Where these end that begin on a straight: how far along it, and how far over it.
fn end(pieces: &[Piece]) -> (f64, f64) {
    let start = TurtleState::new(DVec3::ZERO, 0.0, 0.0);
    let e = pieces.iter().fold(start, Turtle::end).pos;
    (-e.z, e.y)
}

fn hop(what: Small, pieces: Vec<Piece>) -> Hop {
    Hop {
        what,
        len: pieces.iter().map(Piece::len).sum(),
        on: end(&pieces).0,
        pieces,
    }
}

/// The largest that fits in `room` metres of straight that falls at `slope` degrees, for a
/// cart at `v`.
pub fn fitting(what: Small, v: f64, slope: f64, room: f64) -> Option<Hop> {
    let k = v * v / 9.81;
    let sizes: &[f64] = match what {
        Small::Hump => &HUMPS,
        Small::Drop => &DROPS,
    };
    sizes.iter().find_map(|deg| {
        let a = deg.to_radians();
        let pieces = match what {
            Small::Hump => vec![Piece::Crest {
                angle: a,
                up_len: EASE_LEN + a * k / HUMP_FOOT,
                over_len: CREST_APEX_EASE + 2.0 * a * k / LIGHT,
                runout_len: 0.0,
            }],
            Small::Drop => drop(a, k, slope.to_radians())?,
        };
        Some(hop(what, pieces)).filter(|h| h.on <= room)
    })
}

/// Steeper by `a`, then flatter than the straight (level at the most) until it is back on it.
fn drop(a: f64, k: f64, slope: f64) -> Option<Vec<Piece>> {
    let back = (0.6 * a).min(slope);
    let with = |hold: f64| {
        let grade = |len: f64, pitch_delta: f64| Piece::Grade { len, pitch_delta };
        vec![
            grade(EASE_LEN + a * k / LIGHT, -a),
            grade(EASE_LEN + (a + back) * k / DROP_FOOT, a + back),
            Piece::Straight { len: hold },
            grade(EASE_LEN + back * k / LIGHT, -back),
        ]
    };
    let (mut lo, mut hi) = (0.01, 120.0);
    if end(&with(lo)).1 > 0.0 || end(&with(hi)).1 < 0.0 {
        return None;
    }
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if end(&with(mid)).1 < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(with(hi))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each comes back to its straight, heading along it, and fits.
    #[test]
    fn a_small_hop_ends_on_its_straight() {
        for v in [15.0, 19.2, 23.0] {
            for what in [Small::Drop, Small::Hump] {
                for room in [35.0, 45.0, 60.0, 90.0] {
                    let Some(h) = fitting(what, v, 6.0, room) else {
                        continue;
                    };
                    let (on, over) = end(&h.pieces);
                    assert!(
                        on <= room && over.abs() < 1e-6,
                        "{what:?} {v} {room}: {over}"
                    );
                    assert!(h.len > on && h.len < on + 1.5);
                    println!("{what:?} at {v} m/s in {room} m: {:.0} m", h.on);
                }
                assert!(fitting(what, v, 6.0, 120.0).is_some());
            }
        }
    }
}
