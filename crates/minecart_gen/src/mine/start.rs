//! Where a ride without an end begins (user, 2026-12-26): "start stopped or almost stopped, but
//! on a hill so it starts up quickly", as in the released game. A way in is put before one of the
//! lines that come into the first place from above: a short stretch on which the cart stands,
//! then the released game's opening drop.
//!
//! The place such a line would come from is never dug: the cart only ever goes on from here.

use super::lines::{Dug, End};
use super::places::Id;
use super::ride::{led, Drift};
use super::shapes::Shape;
use crate::track::{Piece, PlanParams};

/// The place a ride begins in, a fresh one for every seed, unless it has no way in.
pub const FIRST: Id = (0, 0, 1);
/// Where a ride begins if this place has no way in: the next one beside it. So there is always
/// one to begin in, and it is the same one on every machine.
pub fn after((x, z, layer): Id) -> Id {
    (x + 1, z, layer)
}
/// The way in is to keep this far from every other track, metres; where none does, the one that
/// keeps farthest is taken.
const APART: f64 = 12.0;
/// Metres of the line one comes onto first that have nothing in the way.
const FREE: f64 = 100.0;
/// The bends tried between the drop and the line: radius, metres, and angle, degrees; none first.
const BENDS: [(f64, f64); 7] = [
    (0.0, 0.0),
    (46.0, 40.0),
    (46.0, -40.0),
    (46.0, 75.0),
    (46.0, -75.0),
    (38.0, 110.0),
    (38.0, -110.0),
];

/// The place with a way in put before one of its lines, as the last of them. (As it is where no
/// line comes into it: no ride can begin there.)
pub fn led_in(dug: Dug) -> Dug {
    let p = PlanParams::default();
    let level = p.pitch_base_start;
    let into = |k: usize| match dug.lines[k].from {
        End::Door(d) => dug.is_in(d),
        _ => false,
    };
    let mut best: Option<(f64, Drift)> = None;
    'all: for on in (0..dug.lines.len()).filter(|k| into(*k)) {
        let end = dug.lines[on].start;
        for (radius, angle) in BENDS {
            let grade = |len: f64, pitch_delta: f64| Piece::Grade { len, pitch_delta };
            let mut pieces = vec![
                Piece::Straight {
                    len: p.first_straight,
                },
                grade(p.opening_drop_ramp, -p.opening_drop_angle),
                Piece::Straight {
                    len: p.opening_drop_hold,
                },
                grade(
                    p.opening_drop_ramp,
                    end.pitch - level + p.opening_drop_angle,
                ),
            ];
            if angle != 0.0 {
                // (Slower there than anywhere else in the mine.)
                pieces.push(Shape::new(radius, 22.0, 14.0).piece(angle.to_radians()));
            }
            let way = Drift {
                start: led(&pieces, level, end),
                pieces,
                on,
                after: false,
            };
            let apart = way.apart(&dug.lines);
            if best.as_ref().is_none_or(|b| apart > b.0) {
                best = Some((apart, way));
            }
            if apart >= APART {
                break 'all;
            }
        }
    }
    let mut dug = dug;
    if let Some((_, way)) = best {
        dug.lines.push(way.line(&dug.lines));
        // Nobody comes through that door: the first metres are the drop's.
        (dug.in_way).retain(|(line, w)| *line != way.on || w.at() > FREE);
    }
    dug
}

/// The line of a place that is the way in.
pub fn way_in(dug: &Dug) -> Option<usize> {
    let open = |l: &super::Line| matches!(l.from, End::Lane(_));
    dug.lines.iter().position(open)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mine::{Places, Settings};

    /// Whatever the seed, a ride can begin: there is a way in, it runs down, and nothing else
    /// comes near it.
    #[test]
    fn every_mine_has_a_way_in() {
        let near = crate::camera::par_rows(60, |i| {
            let seed = 1 + i as u64;
            let dug = Places::new(seed).dig(FIRST, &Settings::default());
            let n = dug.lines.len();
            let dug = led_in(dug);
            assert_eq!(way_in(&dug), Some(n), "mine {seed}");
            let own = &dug.lines[n];
            let way = Drift {
                start: own.start,
                pieces: own.pieces.clone(),
                on: match own.to {
                    End::On(m, 0.0) => m,
                    other => panic!("mine {seed}: it leads to {other:?}"),
                },
                after: false,
            };
            let end = way.pieces.iter().fold(own.start, crate::track::Turtle::end);
            let to = dug.lines[way.on].start;
            assert!(end.pos.distance(to.pos) < 1e-6 && (end.pitch - to.pitch).abs() < 1e-9);
            assert!(own.start.pos.y - to.pos.y > 9.0, "mine {seed}: no hill");
            (way.apart(&dug.lines[..n]), seed)
        });
        let mut near = near;
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        println!("the nearest another track comes: {:.1?}", &near[..8]);
        assert!(near[0].0 > 5.0, "{:?}", near[0]);
    }
}
