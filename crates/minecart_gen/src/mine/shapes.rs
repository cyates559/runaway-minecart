//! The game's own bends as the search sees them.
//!
//! A [`Piece::Bend`] eases in and out, and its eases are the same whatever its angle. So,
//! seen from above, it ends exactly where a plain arc a little wider than its radius would
//! with a short straight before and after it. The search lays those, and the line it finds
//! *is* one of real pieces: nothing is swapped afterwards.

use std::f64::consts::{FRAC_PI_2, PI};

use glam::DVec3;

use crate::maths::{atan, cos, settled, sin, tan};
use crate::track::{
    balanced, bank_for, bend_spare, sweep_spare, Piece, Turtle, TurtleState, CREST_APEX_EASE,
    EASE_LEN,
};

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
    /// How much steeper than the track before it it falls, radians (0 but with
    /// [`super::vary::Vary::slopes`]).
    dip: f64,
    /// How much sharper it bends at its end than on the whole, and wider at its beginning, as a
    /// share (less than nothing: the other way about).
    change: f64,
}

/// Where a piece laid level from the origin ends: metres on, and metres to its left.
fn end(piece: &Piece) -> (f64, f64) {
    let e = Turtle::end(TurtleState::new(DVec3::ZERO, 0.0, 0.0), piece);
    (-e.pos.z, -e.pos.x)
}

impl Shape {
    pub(super) fn new(radius: f64, pull: f64, v: f64) -> Shape {
        let bank = bank_for(
            radius,
            v,
            pull.to_radians(),
            BANK_MOST.to_radians(),
            12.0_f64.to_radians(),
        );
        // What is left once the bank has been kept within its ends.
        let pull = settled(balanced(radius, v) - bank);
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
            dip: 0.0,
            change: 0.0,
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

    /// A bend that falls `dip` degrees steeper than the track before it, which falls at `slope`.
    fn dipped(radius: f64, pull: f64, v: f64, dip: f64, slope: f64) -> Shape {
        // (Banked for the speed a cart gathers there, or loses.)
        let mut s = Shape::new(radius, pull, v * (1.0 + 0.014 * dip));
        if dip != 0.0 {
            // Seen from above a steeper bend is a little smaller.
            let less = cos((slope + dip).to_radians()) / cos(slope.to_radians());
            s.wide = settled(s.wide * less);
            s.lead = settled(s.lead * less);
            s.dip = settled(dip.to_radians());
        }
        s
    }
    /// The same bend, tightening by `much` or opening, as long as before: as it is if an angle
    /// of `angle` is too small for that, or it would get too tight. It does not end quite where
    /// the plain one does.
    pub fn changing(&self, angle: f64, much: f64) -> Shape {
        const TIGHTEST: f64 = 8.5;
        // (A whole lap would run into itself, or the ring of others.)
        let most = 1.0 - TIGHTEST / self.radius;
        if angle.abs() < 1.6 * self.least + 0.2 || angle.abs() > 5.2 || most < 0.1 {
            return *self;
        }
        let s = Shape {
            change: settled(much.clamp(-most.min(0.42), most.min(0.42))),
            ..*self
        };
        let (radii, banks, side) = s.ends();
        if sweep_spare(radii, angle, banks, side, s.ease) < 2.0 {
            return *self;
        }
        s
    }
    /// The radii and the banks at its two ends, and what the bank goes by (`Piece::Sweep`).
    fn ends(&self) -> ((f64, f64), (f64, f64), f64) {
        let side = self.radius * tan(self.bank + self.pull);
        let radii = (
            self.radius / (1.0 - self.change),
            self.radius / (1.0 + self.change),
        );
        let bank = |r: f64| (atan(side / r) - self.pull).min(BANK_MOST.to_radians());
        let banks = if self.change == 0.0 {
            (self.bank, self.bank)
        } else {
            (bank(radii.0), bank(radii.1))
        };
        (radii, banks, side)
    }

    /// How much steeper it gets, and over how many metres at each end: less in a short one.
    fn dips(&self, len: f64) -> (f64, f64) {
        let ramp = 8.0 + 1.6 * self.dip.abs().to_degrees();
        (
            self.dip * (len / (2.5 * ramp)).min(1.0),
            ramp.min(0.4 * len),
        )
    }
    /// How much flatter than the track before it a bend of `angle` gets, radians (0 or less).
    pub fn flattest(&self, angle: f64) -> f64 {
        self.dips(self.len(angle)).0.min(0.0)
    }
    /// How far deeper `s` metres into a bend of `angle` lies than the track before it would.
    pub fn deeper(&self, angle: f64, s: f64) -> f64 {
        if self.dip == 0.0 {
            return 0.0;
        }
        let len = self.len(angle);
        let (dip, ramp) = self.dips(len);
        let into = |x: f64| 0.5 * x * x / ramp;
        let s = s.clamp(0.0, len);
        dip * if s < ramp {
            into(s)
        } else if s < len - ramp {
            s - 0.5 * ramp
        } else {
            len - ramp - into(len - s)
        }
    }

    /// The game's piece, `angle` to the left.
    pub fn piece(&self, angle: f64) -> Piece {
        if self.dip != 0.0 || self.change != 0.0 {
            let (dip, ramp) = self.dips(self.len(angle));
            let (radii, banks, side) = self.ends();
            return Piece::Sweep {
                radii,
                angle,
                banks,
                side,
                ease: self.ease,
                dip,
                ramp,
            };
        }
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
        if self.change != 0.0 {
            let (radii, banks, side) = self.ends();
            return 2.0 * self.ease + sweep_spare(radii, angle, banks, side, self.ease);
        }
        self.radius * angle.abs() + self.extra
    }
}

/// What a [`Fall`] is made of.
#[derive(Clone, Copy, Debug)]
enum Make {
    /// How steep, radians, the speed at its lip, and its lip, straight and foot, metres.
    Plunge(f64, f64, [f64; 3]),
    /// A piece the cart flies off, the same on any slope.
    Flown(Piece),
}

/// A plunge, a big hump or a jump over missing track, met at a line's own speed and slope.
#[derive(Clone, Debug)]
pub struct Fall {
    make: Make,
    pub len: f64,
    /// How far on and how far down each metre of it lies, and its end.
    way: Vec<(f64, f64)>,
}

impl Fall {
    /// `steep` degrees, met at `v` on a slope of `slope` degrees. The lengths are those of
    /// 19.2 m/s; a faster cart needs them longer by the square of its speed.
    fn plunge(steep: f64, parts: [f64; 3], v: f64, slope: f64) -> Fall {
        let k = (v / 19.2) * (v / 19.2);
        let parts = parts.map(|l| settled(l * k));
        Fall::new(Make::Plunge(steep.to_radians(), v, parts), slope)
    }
    /// A hump the cart lifts off from three quarters of its usual speed on, as ridden
    /// (`crate::hops`): 14 degrees, longer for a faster cart.
    fn hump(v: f64, slope: f64) -> Fall {
        let (angle, k) = (14.0_f64.to_radians(), v * v / 9.81);
        let piece = Piece::Crest {
            angle,
            up_len: settled(EASE_LEN + angle * k / 0.64),
            over_len: settled(CREST_APEX_EASE + 2.0 * angle * k / 1.78),
            runout_len: settled(1.46 * k),
        };
        Fall::new(Make::Flown(piece), slope)
    }
    /// A jump over missing track. The user, 2026-12-24: "as you go deeper in the actual game,
    /// the jumps can cross longer gaps": the lip is steeper further down, and the gap is always
    /// the same share of how far a cart flies, that of the 7 m they rode (`crate::hops`).
    fn jump(v: f64, slope: f64, depth: f64) -> Fall {
        let lip_angle = (14.0 + 14.0 * depth / (depth + 900.0)).to_radians();
        let lip_len = settled(EASE_LEN + lip_angle * v * v / (9.81 * 1.37));
        let climb = lip_len * sin(0.5 * lip_angle - slope.to_radians());
        let k = v * v / 9.81 - 2.0 * climb;
        let gap_len = settled(0.64 * lip_angle * k);
        let piece = Piece::Jump {
            lip_angle,
            lip_len,
            gap_len,
            runout_len: settled(3.4 * lip_angle * k - gap_len + 15.0),
        };
        Fall::new(Make::Flown(piece), slope)
    }
    fn new(make: Make, slope: f64) -> Fall {
        let mut f = Fall {
            make,
            len: 0.0,
            way: Vec::new(),
        };
        let piece = f.piece(slope.to_radians());
        f.len = piece.len();
        let start = TurtleState::new(DVec3::ZERO, 0.0, -slope.to_radians());
        let (samples, end) = Turtle::integrate(start, &piece);
        let mut next = 0.0;
        for s in &samples {
            if s.s >= next - 1e-9 {
                f.way
                    .push((settled(-s.frame.pos.z), settled(-s.frame.pos.y)));
                next += 1.0;
            }
        }
        f.way.push((settled(-end.pos.z), settled(-end.pos.y)));
        f
    }
    /// The game's piece, from a slope and back to it (radians under the horizon).
    pub fn piece(&self, slope: f64) -> Piece {
        match self.make {
            Make::Plunge(steep, speed, [lip_len, hold_len, foot_len]) => Piece::Plunge {
                from: slope,
                steep,
                to: slope,
                speed,
                lip_len,
                hold_len,
                foot_len,
            },
            Make::Flown(piece) => piece,
        }
    }
    /// How far on what it is there for lies: the middle of a gap, or of a hump's top.
    pub fn middle(&self) -> f64 {
        match self.make {
            Make::Flown(Piece::Jump {
                lip_len, gap_len, ..
            }) => lip_len + 0.5 * gap_len,
            Make::Flown(Piece::Crest {
                up_len, over_len, ..
            }) => up_len + 0.5 * over_len,
            _ => 0.0,
        }
    }
    /// How far on from its beginning, and how far down.
    pub fn at(&self, s: f64) -> (f64, f64) {
        if s >= self.len {
            return self.end();
        }
        let i = (s.max(0.0) as usize).min(self.way.len() - 2);
        let from = i as f64;
        let to = (from + 1.0).min(self.len);
        let t = ((s - from) / (to - from).max(1e-9)).clamp(0.0, 1.0);
        let (a, b) = (self.way[i], self.way[i + 1]);
        (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
    }
    pub fn end(&self) -> (f64, f64) {
        self.way[self.way.len() - 1]
    }
}

/// The bends that suit a speed, narrow to wide, and a switch's way out.
#[derive(Clone, Debug)]
pub struct Shapes {
    pub all: Vec<Shape>,
    /// The plunges of 32 and of 45 degrees, a big hump and a jump over missing track.
    pub falls: [Fall; 4],
    /// The highlights' own bends, as the user rode them (`crate::twists`), wider where carts
    /// are faster: the slalom's, the zigzag's, the knot's and the corkscrew's.
    pub slalom: Shape,
    pub zigzag: Shape,
    pub knot: Shape,
    pub cork: Shape,
    /// Wide spirals.
    pub spirals: [Shape; 3],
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
        let radius = settled(v * v / (9.81 * tan(FORK_PULL.to_radians())));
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

/// The radii and pulls of the bends every place has, narrow to wide.
pub fn usual() -> Vec<(f64, f64)> {
    let of = |r: f64| PULLS.into_iter().map(move |p| (r, p));
    RADII.into_iter().flat_map(of).collect()
}

impl Shapes {
    /// For a speed, a slope (degrees) and a depth.
    pub fn new(v: f64, slope: f64, depth: f64) -> Shapes {
        let usual: Vec<_> = usual().into_iter().map(|(r, p)| (r, p, 0.0)).collect();
        Shapes::of(v, slope, depth, &usual)
    }
    /// With bends of these radii (narrow to wide), pulls and dips.
    pub fn of(v: f64, slope: f64, depth: f64, bends: &[(f64, f64, f64)]) -> Shapes {
        let bit = |radius: f64, pull: f64, v1: f64| Shape::new(radius * v / 19.0, pull, v1);
        let v = settled(v);
        let all = bends
            .iter()
            .map(|&(r, p, dip)| Shape::dipped(r, p, v, dip, slope))
            .collect();
        Shapes {
            all,
            slalom: bit(24.0, 24.0, v),
            zigzag: bit(13.0, 20.0, v),
            knot: bit(16.0, 20.0, v),
            // Straight out of a plunge, so faster.
            cork: bit(15.0, 15.0, 1.15 * v),
            spirals: [24.0, 28.0, 32.0].map(|r| bit(r, 15.0, v)),
            falls: [
                Fall::plunge(32.0, [35.0, 10.0, 17.0], v, slope),
                // A metre of straight: with none, rounding can put the foot before the lip's end.
                Fall::plunge(45.0, [49.0, 1.0, 25.0], v, slope),
                Fall::hump(v, slope),
                Fall::jump(v, slope, depth),
            ],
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
            for s in Shapes::new(v, 6.1, 350.0).all {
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
        // One that changes on the way or falls otherwise is as long as it says.
        let v = 18.7;
        for s in [(18.0, 22.0), (30.0, 8.0)].map(|(r, p)| Shape::dipped(r, p, v, 7.0, 6.1)) {
            for a in [1.2, 2.8, 4.4] {
                for much in [0.0, 0.3, -0.4] {
                    let s = s.changing(a, much);
                    assert!((s.change != 0.0) == (much != 0.0), "{s:?} {a}");
                    assert!((s.piece(a).len() - s.len(a)).abs() < 1e-6, "{s:?} {a}");
                }
            }
        }
        println!("furthest off {most:.5} m");
        assert!(most < 0.01, "{most}");
    }
}
