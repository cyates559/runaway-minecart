//! The game's own bends as the search sees them.
//!
//! A [`Piece::Bend`] eases in and out, and its eases are the same whatever its angle. So,
//! seen from above, it ends exactly where a plain arc a little wider than its radius would
//! with a short straight before and after it. The search lays those, and the line it finds
//! *is* one of real pieces: nothing is swapped afterwards.

use std::f64::consts::{FRAC_PI_2, PI};

use glam::DVec3;

use super::maths::settled;
use crate::track::{bank_for, bend_spare, Piece, Turtle, TurtleState, EASE_LEN};

/// The tightest radii a bend is laid with, metres, and what it leaves to lean against,
/// degrees (`W-requirements.md`, 32: up to 46 is fine).
const RADII: [f64; 11] = [
    11.0, 13.0, 15.0, 18.0, 21.0, 25.0, 30.0, 37.0, 46.0, 60.0, 80.0,
];
const PULLS: [f64; 3] = [8.0, 22.0, 36.0];
/// The most bank, degrees, and the fastest it rolls in, degrees a second.
const BANK_MOST: f64 = 64.0;
const ROLL: f64 = 100.0;

/// One bend of the table: a radius and a bank, at any angle from `least` up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub radius: f64,
    bank: f64,
    pull: f64,
    ease: f64,
    /// The plain arc's radius, and the straight before and after it.
    pub wide: f64,
    pub lead: f64,
    /// Its length over `radius` times its angle.
    pub extra: f64,
    /// The smallest angle its eases fit in, radians.
    pub least: f64,
}

/// Where a piece laid level from the origin ends: metres on, and metres to its left.
fn end(piece: &Piece) -> (f64, f64) {
    let e = Turtle::integrate(TurtleState::new(DVec3::ZERO, 0.0, 0.0), piece).1;
    (-e.pos.z, -e.pos.x)
}

impl Shape {
    fn new(radius: f64, pull: f64, v: f64) -> Shape {
        let bank = bank_for(
            radius,
            v,
            pull.to_radians(),
            BANK_MOST.to_radians(),
            12.0_f64.to_radians(),
        );
        // What is left once the bank has been kept within its ends.
        let pull = settled((v * v / (radius * 9.81)).atan() - bank);
        let bank = settled(bank);
        let ease = settled(EASE_LEN.max(bank.abs() * v / ROLL.to_radians()));
        let mut s = Shape {
            radius,
            bank,
            pull,
            ease,
            wide: 0.0,
            lead: 0.0,
            extra: 0.0,
            least: 0.0,
        };
        let (mut lo, mut hi) = (1e-3, FRAC_PI_2);
        while hi - lo > 1e-5 {
            let mid = 0.5 * (lo + hi);
            if bend_spare(radius, mid, bank, pull, ease) < 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        s.least = settled(hi) + 1e-4;
        s.wide = settled(0.5 * end(&s.piece(PI)).1);
        s.lead = settled(end(&s.piece(FRAC_PI_2)).0 - s.wide);
        s.extra = settled(s.piece(PI).len() - PI * radius);
        s
    }

    /// The game's piece, `angle` to the left.
    pub fn piece(&self, angle: f64) -> Piece {
        Piece::Bend {
            radius: self.radius,
            angle,
            bank: self.bank,
            pull: self.pull,
            ease: self.ease,
            lead_len: 0.0,
            lead_radius: 0.0,
        }
    }
    pub fn len(&self, angle: f64) -> f64 {
        self.radius * angle.abs() + self.extra
    }
}

/// The bends that suit a speed, narrow to wide, and a switch's way out.
#[derive(Clone, Debug)]
pub struct Shapes {
    pub all: Vec<Shape>,
    pub fork: Fork,
}

/// The way out of a switch, or into a merge: flat and gentle while the ties are shared.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fork {
    pub radius: f64,
    pub angle: f64,
    pub len: f64,
    /// Where it ends, metres on and to its own side.
    pub on: f64,
    pub side: f64,
}

/// How long a switch's shared stretch is, metres, and what its flat curve may pull, degrees
/// (`link::Dials`, until `yard-1` has better ones).
pub const SEAT: f64 = 20.0;
const FORK_PULL: f64 = 30.0;

impl Fork {
    fn new(v: f64) -> Fork {
        let radius = settled(v * v / (9.81 * FORK_PULL.to_radians().tan()));
        let angle = (SEAT - EASE_LEN) / radius;
        let piece = Piece::Fork {
            side: 1.0,
            radius,
            angle,
        };
        let (on, side) = end(&piece);
        Fork {
            radius,
            angle,
            len: piece.len(),
            on: settled(on),
            side: settled(side),
        }
    }
    /// `side` +1 to the left.
    pub fn piece(&self, side: f64) -> Piece {
        Piece::Fork {
            side,
            radius: self.radius,
            angle: self.angle,
        }
    }
}

impl Shapes {
    pub fn new(v: f64) -> Shapes {
        let v = settled(v);
        let all = RADII
            .into_iter()
            .flat_map(|r| PULLS.into_iter().map(move |p| Shape::new(r, p, v)))
            .collect();
        Shapes {
            all,
            fork: Fork::new(v),
        }
    }
    /// The bends whose radius lies between two, as a slice of the table.
    pub fn between(&self, lo: f64, hi: f64) -> &[Shape] {
        let a = self.all.partition_point(|s| s.radius < lo);
        let b = self.all.partition_point(|s| s.radius <= hi);
        &self.all[a.min(b.saturating_sub(1))..b.max(a + 1).min(self.all.len())]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bend of any angle ends where its plain arc and two short straights do, to the
    /// millimetre, and is as long as the table says.
    #[test]
    fn a_bend_ends_where_its_plain_arc_does() {
        let mut most = 0.0f64;
        for v in [12.0, 18.7, 24.0] {
            for s in Shapes::new(v).all {
                for a in [s.least, 0.9, 1.7, 2.8, 4.4, 6.0, 9.0] {
                    if a < s.least {
                        continue;
                    }
                    let (on, left) = end(&s.piece(a));
                    let want_on = s.lead + s.wide * a.sin() + s.lead * a.cos();
                    let want_left = s.wide * (1.0 - a.cos()) + s.lead * a.sin();
                    most = most.max((on - want_on).hypot(left - want_left));
                    assert!((s.piece(a).len() - s.len(a)).abs() < 1e-3, "{s:?} {a}");
                }
            }
        }
        println!("furthest off {most:.5} m");
        assert!(most < 0.01, "{most}");
    }
}
