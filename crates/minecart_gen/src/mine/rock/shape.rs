//! The shape a place is dug to (round `mine-2`), by which the four kinds are told apart from the
//! cart: a cavern grows round its tangle; a shaft's wall stands close behind the tracks that
//! wind down it; a chasm is a crack with a wall on each side, and a side crack goes along with
//! every line that leaves it.

use glam::DVec3;

use super::dig::{Digging, Spot, EVERY};
use super::Way;
use crate::maths::{cos, len2, sin};
use crate::mine::{Dug, End, Kind};
use crate::noise::gradient_noise;

/// The shape of a place's heart: what is inside comes out 0 to 1, its edge at 1.
struct Outline {
    kind: Kind,
    c: DVec3,
    a: f64,
    b: f64,
    h: f64,
    turn: (f64, f64),
    /// How far a shaft and a chasm go on past their own height ([`Digging::tail`]).
    tail: f64,
}

impl Outline {
    /// `behind`: how far behind a shaft's winding tracks its wall stands, metres.
    fn of(dug: &Dug, tail: f64, behind: f64) -> Self {
        let h = &dug.heart;
        let (a, b) = match dug.kind {
            Kind::Shaft => (dug.ring + behind, dug.ring + behind),
            Kind::Cavern => (h.a + 6.0, h.b + 6.0),
            _ => (h.a, h.b),
        };
        Self {
            kind: dug.kind,
            c: h.c,
            a,
            b,
            h: h.h,
            turn: (sin(h.psi), cos(h.psi)),
            tail,
        }
    }

    /// `room`: the rock left up to the next place, metres.
    fn deep(&self, p: DVec3, room: f64) -> f64 {
        let (dx, dz) = (p.x - self.c.x, p.z - self.c.z);
        let (s, c) = self.turn;
        let u = (dx * c + dz * s) / self.a;
        let v = (dz * c - dx * s) / self.b;
        let w = (p.y - self.c.y) / self.h;
        // With a tail there is no flat floor and no roof to be seen: past its own height it
        // closes in, and so it does towards the next place.
        let (high, left) = if self.tail > 0.0 {
            let past = ((p.y - self.c.y).abs() - self.h).max(0.0) / self.tail;
            let near = (0.3 + 0.7 * room / 18.0).clamp(0.3, 1.0);
            (past, (1.0 - 0.8 * past).max(0.05).min(near))
        } else {
            (w.abs(), 1.0)
        };
        match self.kind {
            Kind::Cavern => (u * u + v * v + w * w).sqrt(),
            Kind::Chasm => {
                let u3 = u * u * u;
                let narrows = (1.0 - 0.75 * u3 * u3).max(0.05).sqrt();
                (v.abs() / narrows / left).max(u.abs()).max(high)
            }
            Kind::Shaft => ((u * u + v * v).sqrt() / left).max(high),
            Kind::Tunnels => f64::INFINITY,
        }
    }
}

impl Dug {
    /// How far out a spot lies by the place's own outline: 1 at its edge, less inside. What is
    /// dug goes past it in a cavern and along the lines.
    pub fn outline(&self, p: DVec3) -> f64 {
        Outline::of(self, 0.0, 5.0).deep(p, f64::INFINITY)
    }
}

/// A spot of a side crack: its middle, and how far it goes to each side, up and down.
struct Crack {
    mid: DVec3,
    wide: f64,
    up: f64,
    down: f64,
}

impl Crack {
    fn deep(&self, p: DVec3) -> f64 {
        let v = p - self.mid;
        let high = if v.y > 0.0 {
            v.y / self.up
        } else {
            -v.y / self.down
        };
        (len2(v.x, v.z) / self.wide).max(high)
    }
}

/// The side cracks of a chasm: along a line that leaves it, narrower and lower the farther off,
/// to one side of the rails. Without them a ride through a chasm is a tunnel, a moment in the
/// open and a tunnel again: only about a fifth of it is in the crack itself.
fn side_cracks(
    outline: &Outline,
    ways: &[Way],
    lines: &[Vec<Spot>],
    long: f64,
    seed: u64,
) -> Vec<Crack> {
    let mut out = Vec::new();
    let through = |w: &Way| matches!((w.from, w.to), (End::Door(_), End::Door(_)));
    for (n, (_, l)) in (ways.iter().zip(lines).enumerate()).filter(|(_, (w, _))| through(w)) {
        let inside: Vec<bool> = (l.iter())
            .map(|s| outline.deep(s.p, f64::INFINITY) < 1.0)
            .collect();
        for (i, s) in l.iter().enumerate().filter(|(i, _)| !inside[*i]) {
            // Where the line was last in the chasm or next comes to it, whichever is nearer.
            let back = (0..i).rev().find(|&j| inside[j]).map(|j| (i - j, j));
            let on = (i + 1..l.len()).find(|&j| inside[j]).map(|j| (j - i, j));
            let Some((far, j)) = [back, on].into_iter().flatten().min() else {
                continue;
            };
            let t = far as f64 * EVERY / long;
            if t > 1.0 {
                continue;
            }
            // The side it is on holds from where the line leaves the chasm to the crack's end.
            let turn = gradient_noise(seed ^ 0x51DE, l[j].p / 7.0 + DVec3::splat(n as f64));
            let side = if turn < 0.0 { -1.0 } else { 1.0 };
            let ease = 1.0 - t * t;
            let off = side * (1.0 + 5.0 * ease);
            out.push(Crack {
                mid: s.p + DVec3::new(off * s.r[0], 0.0, off * s.r[1]),
                wide: 3.5 + 5.0 * ease,
                up: 5.0 + 27.0 * ease,
                down: 1.0 + 24.0 * ease,
            });
        }
    }
    out
}

/// The shape a place is dug to.
pub struct Shape {
    outline: Outline,
    cracks: Vec<Crack>,
    seed: u64,
    /// A shaft or a chasm: its walls are what tells it from a cavern, so it is not dug past
    /// them, and its middle is kept free.
    pub walled: bool,
    core: f64,
}

impl Shape {
    pub fn of(dug: &Dug, ways: &[Way], lines: &[Vec<Spot>], d: &Digging, seed: u64) -> Self {
        let outline = Outline::of(dug, d.tail, d.behind);
        let cracks = if dug.kind == Kind::Chasm && d.along > 0.0 {
            side_cracks(&outline, ways, lines, d.along, seed)
        } else {
            Vec::new()
        };
        Self {
            outline,
            cracks,
            seed,
            walled: matches!(dug.kind, Kind::Shaft | Kind::Chasm),
            core: d.core,
        }
    }

    /// How far out a spot lies: 1 at the shape's edge, less inside. `room`: the rock left up to
    /// the next place, metres.
    pub fn deep(&self, p: DVec3, room: f64) -> f64 {
        let own = self.outline.deep(p, room);
        self.cracks.iter().fold(own, |e, c| e.min(c.deep(p)))
    }

    /// Whether a spot lies in the middle of a shaft or a chasm, side cracks aside.
    pub fn in_core(&self, p: DVec3, room: f64) -> bool {
        self.walled && self.outline.deep(p, room) < self.core
    }

    /// `deep` with the walls straying as rock does. `near`: how far off the nearest track runs.
    pub fn strayed(&self, deep: f64, p: DVec3, near: f64) -> f64 {
        let big = gradient_noise(self.seed ^ 0xD16, p / 38.0);
        let small = gradient_noise(self.seed ^ 0xD17, p / 16.0);
        match self.outline.kind {
            // Its wall holds up the tracks that wind down it, so it strays only away from them.
            Kind::Shaft => {
                let off = ((near - 7.0) / 9.0).clamp(0.0, 1.0);
                1.1 * deep + off * (0.3 * big + 0.2 * small) - 0.1 * off
            }
            Kind::Chasm => deep + 0.3 * big + 0.2 * small,
            _ => deep + 0.5 * big + 0.25 * small,
        }
    }
}
