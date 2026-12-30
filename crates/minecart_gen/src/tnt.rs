//! The cart full of TNT that closes a track (round `tnt-cart`): how it stands, what is heaped in
//! it and what fell out of it, by its seed alone. The cart itself is the player's
//! (`cart_model.rs` in the game), so everything here is sized by a [`Tub`].
//!
//! The user, 2026-12-28 and 29: "a minecart just filled to the brim with TNT", "the brim
//! overflowing and spilling on the ground", "a mixture of individual sticks and bundles ...
//! random with the seed", "0 to 4 (even chance) for a number of wheels to be broken". The look is that of `scripts/obstacle-sketch-2.py` (`thrown('over')`,
//! `spilled`, `tnt_cart(off=True)`).
//!
//! Metres everywhere: `x` to the right, `y` up from the top of the rails, `z` ahead along the
//! track. Bevy-free (SPEC §14).

use glam::{DQuat, DVec3};

use crate::maths::{atan2, cos, len2, sin, turn};
use crate::rng::{child_id, Rng};
use crate::timber::GAUGE_HALF;

/// A cart full of TNT on a track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TntCart {
    /// Its heap, its spill and how it stands are drawn from this.
    pub seed: u64,
    /// Knocked off the rails; else it stands on them.
    pub off: bool,
}

/// The cart it is built on, as far as the TNT has to know it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tub {
    /// Half its width and half its length at the brim, inside the planks.
    pub half_w: f64,
    pub half_l: f64,
    /// Its floor and its brim.
    pub y: (f64, f64),
    /// How far planks and steel stand out from there.
    pub skin: f64,
    /// Its wheels: how far they reach from their axle, half the distance between the axles, and
    /// half how thick they are.
    pub wheel: f64,
    pub axles: f64,
    pub thick: f64,
}

impl Default for Tub {
    /// The approved cart ("Tuned").
    fn default() -> Self {
        Self {
            half_w: 0.43,
            half_l: 0.65,
            y: (0.355, 1.01),
            skin: 0.07,
            wheel: 0.225,
            axles: 0.385,
            thick: 0.05,
        }
    }
}

/// How a cart stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    /// Its middle, at the height of the rails: `z` from where it closes the track.
    pub at: DVec3,
    /// How it is turned, in the game's own axes (`z` backwards).
    pub rot: DQuat,
}

/// One of its wheels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wheel {
    Whole,
    /// Come off: it lies on the ground beside the cart ([`TntCart::loose`]).
    Off,
    /// Nowhere to be seen.
    Gone,
}

/// A wheel that came off, lying flat: its middle, `z` from where the cart closes the track.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loose {
    /// The corner it was at ([`TntCart::wheels`]).
    pub corner: usize,
    pub mid: DVec3,
    /// Straight up from it, one metre long.
    pub up: DVec3,
    /// Whether the side that was the outer one is up, and how it is turned, radians.
    pub outside_up: bool,
    pub spin: f64,
}

/// How thick an axle is, half: a corner without its wheel rests on it.
const AXLE: f64 = 0.03;
/// How far a wheel's flange reaches past its tread.
const FLANGE: f64 = 0.03;
/// How far from the middle of the track a wheel lies that came off.
const LOOSE: (f64, f64) = (0.80, 1.10);
/// Off the rails and without a wheel it leans this much less for having been knocked off: the
/// next lane stays free.
const SAGS: f64 = 0.4;

impl Stand {
    /// The way it leans down, level and one metre long: `x` to the right, `z` ahead. Nothing if
    /// it stands level.
    pub fn low(&self) -> DVec3 {
        let up = self.rot * DVec3::Y;
        let far = len2(up.x, up.z);
        if far < 0.02 {
            return DVec3::ZERO;
        }
        DVec3::new(up.x, 0.0, -up.z) / far
    }
}

/// How deep the wheels of a cart that was knocked off lie under the top of the rails.
pub const SUNK: f64 = 0.24;
/// Such a cart, from the least to the most: turned and leaning (degrees), its near end down
/// (degrees), and aside. The most is what the user saw, or as good as: that one was measured to
/// leave the next lane free.
const TURNED: (f64, f64) = (14.0, 24.0);
const LEANS: (f64, f64) = (5.0, 9.0);
const NOSED: (f64, f64) = (2.0, 5.0);
const ASIDE: (f64, f64) = (0.04, 0.12);

impl TntCart {
    /// A stream of numbers for one part of it.
    fn draws(&self, part: u64) -> Rng {
        Rng::from_key(child_id(self.seed, part))
    }

    /// Its spot and turn, so that its near end is where it closes the track.
    pub fn stand(&self, tub: &Tub) -> Stand {
        let wheels = self.wheels();
        let (mut rot, mut at) = (self.sag(tub, &wheels), DVec3::ZERO);
        if !self.off {
            at.y = -lowest(tub, rot, &wheels, tub.wheel - FLANGE);
        } else {
            let whole = wheels.iter().all(|w| *w == Wheel::Whole);
            let less = if whole { 1.0 } else { SAGS };
            let mut r = self.draws(1);
            let side = r.sign();
            let mut of = |x: (f64, f64)| r.range(x.0, x.1).to_radians();
            let (turned, leans, nosed) = (of(TURNED), less * of(LEANS), less * of(NOSED));
            // It leans to the side its far end is turned to.
            rot = turn(DVec3::Y, -side * turned)
                * turn(DVec3::X, nosed)
                * turn(DVec3::Z, -side * leans)
                * rot;
            at.x = side * r.range(ASIDE.0, ASIDE.1);
            at.y = -SUNK - lowest(tub, rot, &wheels, tub.wheel);
        }
        let near = tub.corners().map(|c| (rot * c).z);
        at.z = near.into_iter().fold(f64::NEG_INFINITY, f64::max);
        Stand { at, rot }
    }

    /// Its wheels: ahead left, ahead right, behind left, behind right. None to all four of them
    /// are broken, each number as often as the others.
    pub fn wheels(&self) -> [Wheel; 4] {
        let mut r = self.draws(4);
        let mut left = r.below(5);
        // (Every corner alike: so many of those that are still to come.)
        std::array::from_fn(|i| {
            let (breaks, off) = (r.below(4 - i as u64) < left, r.chance(0.5));
            left -= u64::from(breaks);
            match (breaks, off) {
                (false, _) => Wheel::Whole,
                (true, true) => Wheel::Off,
                (true, false) => Wheel::Gone,
            }
        })
    }

    /// How it is tilted on level rails: a corner without its wheel goes down until its axle
    /// rests where the wheel stood. Four corners of one cart: what the two on one diagonal come
    /// to together, the two on the other do as well.
    fn sag(&self, tub: &Tub, wheels: &[Wheel; 4]) -> DQuat {
        if wheels.iter().all(|w| *w == Wheel::Whole) {
            return DQuat::IDENTITY;
        }
        let down = wheels.map(|w| match w {
            Wheel::Whole => 0.0,
            _ => tub.axle() - AXLE,
        });
        let sum = |(a, b): (usize, usize)| down[a] + down[b];
        let (mut rests, mut rocks) = ((0, 3), (1, 2));
        if sum(rests) > sum(rocks) {
            std::mem::swap(&mut rests, &mut rocks);
        }
        // It lies on one diagonal and tips over to the deeper corner of the other.
        let (mut a, mut b) = rocks;
        if down[b] > down[a] || down[a] == down[b] && self.draws(5).chance(0.5) {
            std::mem::swap(&mut a, &mut b);
        }
        let mut y = [0.0; 4];
        y[rests.0] = -down[rests.0];
        y[rests.1] = -down[rests.1];
        y[a] = -down[a];
        y[b] = y[rests.0] + y[rests.1] + down[a];
        let across = (y[1] + y[3] - y[0] - y[2]) / (4.0 * GAUGE_HALF);
        let along = (y[2] + y[3] - y[0] - y[1]) / (4.0 * tub.axles);
        let tilt = len2(across, along);
        if tilt < 1e-9 {
            return DQuat::IDENTITY;
        }
        turn(DVec3::new(-along, 0.0, across) / tilt, atan2(tilt, 1.0))
    }

    /// The wheels that came off, where they lie: each beside the corner it was at. `floor` as
    /// for [`TntCart::spill`].
    pub fn loose(&self, floor: &dyn Fn(f64, f64) -> f64) -> Vec<Loose> {
        let (mut r, tub) = (self.draws(6), Tub::default());
        let stand = self.stand(&tub);
        let mut out: Vec<Loose> = Vec::new();
        for (corner, _) in (self.wheels().iter().enumerate()).filter(|w| *w.1 == Wheel::Off) {
            let own = stand.rot * tub.hubs()[corner];
            let side = if corner % 2 == 0 { -1.0 } else { 1.0 };
            // (Further and further from its corner until there is room.)
            let spot = (0..TRIES).find_map(|n| {
                let far = 0.25 + 0.02 * n as f64;
                let z = stand.at.z - own.z + r.range(-far, far);
                let mid = DVec3::new(side * r.range(LOOSE.0, LOOSE.1), 0.0, z);
                let lone = |o: &Loose| len2(o.mid.x - mid.x, o.mid.z - z) > 2.0 * tub.wheel + 0.02;
                let free = z > BEFORE && clear(&stand, mid, tub.wheel);
                (free && out.iter().all(lone)).then_some(mid)
            });
            let (outside_up, spin) = (r.chance(0.5), r.range(0.0, std::f64::consts::TAU));
            let Some(mid) = spot else { continue };
            out.push(Loose::laid(corner, mid, &tub, floor, (outside_up, spin)));
        }
        out
    }

    /// The heap: bundles thrown in any way, in layers, each smaller than the one under it. A
    /// larger tub gets more bundles, not larger ones. In the cart's own frame.
    pub fn heap(&self, tub: &Tub) -> Vec<Tnt> {
        let mut r = self.draws(2);
        let mut out = Vec::new();
        for lay in 0..4_i32 {
            let up = f64::from(lay);
            let less = f64::from((lay - 1).max(0));
            let mut hx = tub.half_w - BUNDLE - 0.13 * less;
            let mut hz = tub.half_l - HALF - 0.16 * less;
            if lay == 0 {
                // (Clear of the tub's sloping sides.)
                (hx, hz) = (hx - 0.05, hz - 0.06);
            }
            let count = |half: f64, step: f64| ((2.0 * half / step).round() as i32 + 1).max(1);
            let spot = |i: i32, n: i32, half: f64| match n {
                1 => 0.0,
                n => (2.0 * f64::from(i) / f64::from(n - 1) - 1.0) * half,
            };
            let (nx, nz) = (count(hx, 0.28), count(hz, 0.40));
            for (i, k) in (0..nx).flat_map(|i| (0..nz).map(move |k| (i, k))) {
                let mut jit = |most: f64| most * r.range(-1.0, 1.0);
                let (head, steep) = match lay {
                    0 => (jit(9.0), jit(5.0)),
                    _ => (45.0 + jit(80.0), jit(17.0)),
                };
                let (px, py, pz) = (jit(0.04), jit(0.03), jit(0.05));
                let (px, pz) = if lay == 0 { (0.0, 0.0) } else { (px, pz) };
                let settled = if lay > 2 { 0.07 } else { 0.0 };
                let mid = DVec3::new(
                    spot(i, nx, hx) + px,
                    tub.y.1 - 0.075 + 0.17 * up - settled + py,
                    spot(k, nz, hz) + pz,
                );
                out.push(Tnt {
                    mid,
                    along: heading(head, steep),
                    bundle: true,
                    shade: jit(1.0),
                });
            }
        }
        out
    }

    /// What fell out of it: bundles and single sticks on the ties and the bed, none on a rail's
    /// head, none in the way of the wheels and axles that come by, none in another. `z` from
    /// where the cart closes the track. `floor` says how high the ground is, `z` along and `x`
    /// to the right.
    pub fn spill(&self, floor: &dyn Fn(f64, f64) -> f64) -> Vec<Tnt> {
        let mut r = self.draws(3);
        let (tub, stand) = (Tub::default(), self.stand(&Tub::default()));
        let (wheels, low) = (self.loose(floor), stand.low());
        let bundles = 2 + r.below(2) as usize;
        let singles = 4 + r.below(3) as usize;
        let mut out: Vec<Tnt> = Vec::new();
        for n in 0..bundles + singles {
            let bundle = n < bundles;
            // The first bundle always lies between the rails before the cart, the second beside
            // the track: with these the heap reads as spilled from ahead.
            let between = match n {
                0 => true,
                1 => false,
                _ => r.chance(0.3),
            };
            // (The side comes first: a wheel that came off takes much of the room there.)
            let to_side = if low.x.abs() < 0.3 {
                0.0
            } else {
                LEANT * low.x.signum()
            };
            let right = r.chance(0.5 + to_side);
            for n in 0..3 * TRIES {
                // (Where there is no room left between the rails it lies beside them.)
                let between = between && n < TRIES;
                let (x, z) = if between {
                    (r.range(-0.25, 0.25), r.range(BEFORE, -0.1))
                } else {
                    let side = if right == (n < 2 * TRIES) { 1.0 } else { -1.0 };
                    let from = BEFORE + (LOW_END * low.z).max(0.0);
                    let to = PAST + (LOW_END * low.z).min(0.0);
                    (side * r.range(INNER, OUTER), r.range(from, to))
                };
                let one = Tnt {
                    mid: DVec3::new(x, 0.0, z),
                    along: heading(r.range(0.0, 180.0), 0.0),
                    bundle,
                    shade: r.range(-1.0, 1.0),
                };
                let spots = one.spots();
                let clear = spots.iter().all(|p| clear(&stand, *p, one.round()));
                let on_wheel = |w: &Loose| {
                    let far = tub.wheel + one.round() + 0.01;
                    let near = |p: &DVec3| len2(p.x - w.mid.x, p.z - w.mid.z) < far;
                    spots.iter().any(near)
                };
                let taken = out.iter().any(|o| one.meets(o)) || wheels.iter().any(on_wheel);
                if one.fits(between) && clear && !taken {
                    out.push(one.laid(floor, between));
                    break;
                }
            }
        }
        out
    }
}

/// From where to where a spill lies, before and past where the cart closes the track.
const BEFORE: f64 = -1.0;
const PAST: f64 = 1.4;
/// Between the rails nothing lies further out than the flanges that come by; beside them nothing
/// nearer than the wheels, nor further than the next lane allows.
const FLANGES: f64 = 0.35;
const INNER: f64 = GAUGE_HALF + 0.08;
const OUTER: f64 = 1.05;
/// More falls out where the cart leans to (the user, 2026-12-29: "a slight bias"): on that side
/// this share over the half of it (it comes to about 2 in 3: there is less room where a wheel
/// lies), and so many metres of the other end are left out.
const LEANT: f64 = 0.3;
const LOW_END: f64 = 0.6;
/// Spots tried for each.
const TRIES: usize = 60;

/// A stick in a bundle, a single one, and half of how long both are.
const STICK: f64 = 0.045;
const SINGLE: f64 = 0.05;
const HALF: f64 = 0.21;
/// A bundle is three sticks across; so far its middle is over what it lies on.
const BUNDLE: f64 = 3.0 * STICK;
const BUNDLE_LIES: f64 = 2.732_050_8 * STICK;
/// Its band: how far from the middle, and half how wide.
const BAND: (f64, f64) = (3.12 * STICK, 0.035);

/// The direction of a stick: degrees to the right of ahead, and degrees up.
fn heading(head: f64, steep: f64) -> DVec3 {
    let (h, s) = (head.to_radians(), steep.to_radians());
    DVec3::new(sin(h) * cos(s), sin(s), cos(h) * cos(s))
}

/// The lowest spot over its middle of what a cart that is turned so stands on: its wheels, so far
/// round, and the axle where one is broken.
fn lowest(tub: &Tub, rot: DQuat, wheels: &[Wheel; 4], round: f64) -> f64 {
    let tilt = (rot * DVec3::X).y;
    let flat = (1.0 - tilt * tilt).max(0.0).sqrt();
    let one = |(hub, wheel): (DVec3, &Wheel)| {
        let round = if *wheel == Wheel::Whole { round } else { AXLE };
        (rot * hub).y - round * flat - tub.thick * tilt.abs()
    };
    (tub.hubs().into_iter().zip(wheels).map(one)).fold(f64::INFINITY, f64::min)
}

/// Whether something that reaches so far round a spot on the ground lies beside the wheels of the
/// cart that stands there, and clear of a tub that leans down to it.
fn clear(stand: &Stand, spot: DVec3, round: f64) -> bool {
    let own = Tub::default();
    let level = stand.rot == DQuat::IDENTITY;
    let more = if level { 0.02 } else { 0.12 };
    let w = GAUGE_HALF + own.thick + more + round;
    let l = own.half_l + own.skin + round;
    let d = spot - stand.at;
    let q = stand.rot.inverse() * DVec3::new(d.x, 0.0, -d.z);
    q.x.abs() > w || q.z.abs() > l
}

impl Loose {
    /// Set down flat: tilted the way its two sides lie on something of another height.
    fn laid(
        corner: usize,
        mid: DVec3,
        tub: &Tub,
        floor: &dyn Fn(f64, f64) -> f64,
        (outside_up, spin): (bool, f64),
    ) -> Loose {
        let ways: [DVec3; 8] = std::array::from_fn(|i| {
            let a = i as f64 * std::f64::consts::FRAC_PI_4;
            DVec3::new(sin(a), 0.0, cos(a)) * tub.wheel
        });
        let under = |d: DVec3| floor(mid.z + d.z, mid.x + d.x);
        // The two spots across from each other that bear it, and how it is tilted between them.
        let mut bears = (under(DVec3::ZERO), DVec3::ZERO);
        for d in &ways[..4] {
            let (f, g) = (under(*d), under(-*d));
            if 0.5 * (f + g) > bears.0 {
                bears = (
                    0.5 * (f + g),
                    *d * (0.5 * (f - g) / (tub.wheel * tub.wheel)),
                );
            }
        }
        let (y, tilt) = bears;
        let over = ways.map(|d| under(d) - y - tilt.dot(d));
        let y = y + over.into_iter().fold(0.0, f64::max);
        let up = DVec3::new(-tilt.x, 1.0, -tilt.z).normalize();
        Loose {
            corner,
            mid: DVec3::new(mid.x, y + tub.thick / up.y, mid.z),
            up,
            outside_up,
            spin,
        }
    }

    /// It for a wreck to hit, in triangles.
    pub fn hull(&self, tub: &Tub) -> Vec<[DVec3; 3]> {
        let u = self.up.cross(DVec3::X).normalize();
        let v = self.up.cross(u);
        let ring = |h: f64| -> [DVec3; 8] {
            std::array::from_fn(|i| {
                let a = i as f64 * std::f64::consts::FRAC_PI_4;
                self.mid + self.up * h + (u * cos(a) + v * sin(a)) * tub.wheel
            })
        };
        let (a, b) = (ring(-tub.thick), ring(tub.thick));
        let mut out = Vec::new();
        for i in 0..8 {
            let j = (i + 1) % 8;
            out.extend([[a[i], a[j], b[j]], [a[i], b[j], b[i]]]);
        }
        for r in [a, b] {
            out.extend((1..7).map(|i| [r[0], r[i], r[i + 1]]));
        }
        out
    }
}

impl Tub {
    /// How high its axles are.
    pub fn axle(&self) -> f64 {
        self.wheel - FLANGE
    }

    /// The middles of its wheels, in the game's axes, in the order of [`TntCart::wheels`].
    pub fn hubs(&self) -> [DVec3; 4] {
        [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
            .map(|(x, z)| DVec3::new(x * GAUGE_HALF, self.axle(), z * self.axles))
    }

    /// The corners of the box round it, in the game's axes, the four at the floor first.
    pub fn corners(&self) -> [DVec3; 8] {
        let (w, l) = (self.half_w + self.skin, self.half_l + self.skin);
        std::array::from_fn(|i| {
            let (x, z) = [(-w, l), (w, l), (w, -l), (-w, -l)][i % 4];
            DVec3::new(x, if i < 4 { self.y.0 } else { self.y.1 }, z)
        })
    }

    /// That box for a wreck to hit, in triangles.
    pub fn hull(&self) -> Vec<[DVec3; 3]> {
        let c = self.corners();
        let mut out = vec![
            [c[0], c[1], c[2]],
            [c[0], c[2], c[3]],
            [c[4], c[5], c[6]],
            [c[4], c[6], c[7]],
        ];
        for i in 0..4 {
            let j = (i + 1) % 4;
            out.extend([[c[i], c[j], c[j + 4]], [c[i], c[j + 4], c[i + 4]]]);
        }
        out
    }
}

/// One stick, or seven tied together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tnt {
    pub mid: DVec3,
    /// The way it points, one metre long; its fuse is at that end.
    pub along: DVec3,
    pub bundle: bool,
    /// Lighter or darker than others, −1 to 1.
    pub shade: f64,
}

/// What a face of it is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Of {
    Paper,
    /// A stick's ends, paler.
    End,
    Band,
    Fuse,
}

/// A flat face, its corners in order, and a spot straight out from it.
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub p: Vec<DVec3>,
    pub out: DVec3,
    pub of: Of,
    /// Lighter or darker, −1 to 1.
    pub shade: f64,
}

impl Tnt {
    /// How far it reaches from its middle line.
    pub fn round(&self) -> f64 {
        if self.bundle {
            BUNDLE
        } else {
            SINGLE
        }
    }

    /// Both its ends.
    pub fn ends(&self) -> [DVec3; 2] {
        [self.mid - self.along * HALF, self.mid + self.along * HALF]
    }

    /// How far it reaches to a side of the track: the nearest to its middle, and the farthest.
    fn across(&self) -> (f64, f64) {
        let [a, b] = self.ends().map(|p| p.x);
        let near = if a * b <= 0.0 {
            0.0
        } else {
            a.abs().min(b.abs())
        };
        (near - self.round(), a.abs().max(b.abs()) + self.round())
    }

    /// Whether it leaves the rails and whoever rides on them alone.
    fn fits(&self, between: bool) -> bool {
        let (near, far) = self.across();
        let [a, b] = self.ends().map(|p| p.z);
        let along = a.min(b) - self.round() > BEFORE - 0.2;
        along
            && if between {
                far < FLANGES
            } else {
                near > INNER && far < OUTER
            }
    }

    /// Spots along it, from end to end.
    fn spots(&self) -> [DVec3; 9] {
        let [a, b] = self.ends();
        std::array::from_fn(|i| a.lerp(b, i as f64 / 8.0))
    }

    /// Whether two lie in each other, seen from above.
    fn meets(&self, other: &Tnt) -> bool {
        let far = self.round() + other.round() + 0.01;
        let all = other.spots();
        let near = |p: &DVec3| all.iter().any(|q| len2(p.x - q.x, p.z - q.z) < far);
        self.spots().iter().any(near)
    }

    /// Set down: between the rails flat on the ties, elsewhere on whatever is under it, tilted
    /// where its two ends lie on something of another height.
    fn laid(mut self, floor: &dyn Fn(f64, f64) -> f64, flat: bool) -> Tnt {
        let lies = if self.bundle { BUNDLE_LIES } else { SINGLE };
        let under = self.spots().map(|p| floor(p.z, p.x));
        let t = |i: usize| i as f64 / 4.0 - 1.0;
        if flat {
            self.mid.y = under.iter().copied().fold(f64::NEG_INFINITY, f64::max) + lies;
            return self;
        }
        // The two spots, one to each side of its middle, that bear it.
        let mut bears = (under[4], 0.0);
        for (i, j) in (0..4).flat_map(|i| (5..9).map(move |j| (i, j))) {
            let tilt = (under[j] - under[i]) / (t(j) - t(i));
            let y = under[i] - tilt * t(i);
            if y > bears.0 {
                bears = (y, tilt);
            }
        }
        let (y, tilt) = bears;
        let long = len2(HALF, tilt);
        self.along = DVec3::new(self.along.x * HALF, tilt, self.along.z * HALF) / long;
        // (Its side lies on the slope: that much more over it, straight up.)
        self.mid.y = y + lies * long / HALF;
        self
    }

    /// Two directions across it, the first of them level.
    fn sides(&self) -> (DVec3, DVec3) {
        let u = if self.along.y.abs() < 0.95 {
            DVec3::Y.cross(self.along).normalize()
        } else {
            DVec3::X
        };
        (u, self.along.cross(u))
    }

    /// Its faces.
    pub fn faces(&self) -> Vec<Face> {
        let (u, v) = self.sides();
        let mut out = Vec::new();
        if !self.bundle {
            self.stick(DVec3::ZERO, SINGLE, 8, self.shade, true, &mut out);
            return out;
        }
        for k in 0..7 {
            let a = f64::from(k) * std::f64::consts::FRAC_PI_3;
            let off = match k {
                0 => DVec3::ZERO,
                _ => (u * cos(a) + v * sin(a)) * (2.0 * STICK),
            };
            // Each a little another shade.
            let shade = (self.shade * (1.0 + 1.7 * f64::from(k))) % 1.0;
            self.stick(off, STICK, 6, shade, k == 0, &mut out);
        }
        self.tube(DVec3::ZERO, BAND, (6, 0.0), (Of::Band, None), 0.0, &mut out);
        out
    }

    /// One stick, `off` from the middle line.
    fn stick(&self, off: DVec3, r: f64, sides: usize, shade: f64, fuse: bool, out: &mut Vec<Face>) {
        let turned = std::f64::consts::PI / sides as f64;
        let of = (Of::Paper, Some(Of::End));
        self.tube(off, (r, HALF), (sides, turned), of, shade, out);
        if !fuse {
            return;
        }
        // Bent up a little, to one side by its shade.
        let (u, _) = self.sides();
        let from = self.mid + off + self.along * HALF;
        let to = from + self.along * 0.07 + DVec3::Y * 0.03 + u * (0.03 * shade);
        let wick = Tnt {
            mid: (from + to) * 0.5,
            along: (to - from).normalize(),
            ..*self
        };
        let size = (0.0065, 0.5 * from.distance(to));
        let of = (Of::Fuse, Some(Of::Fuse));
        wick.tube(DVec3::ZERO, size, (4, 0.0), of, 0.0, out);
    }

    /// A tube along it: how far round and half how long, of so many sides, turned by so much;
    /// what its side is of, and its ends if it has any.
    fn tube(
        &self,
        off: DVec3,
        (r, half): (f64, f64),
        (sides, turned): (usize, f64),
        (side, ends): (Of, Option<Of>),
        shade: f64,
        out: &mut Vec<Face>,
    ) {
        let (u, v) = self.sides();
        let mid = self.mid + off;
        let ring = |z: f64| -> Vec<DVec3> {
            let at = |i: usize| turned + i as f64 * std::f64::consts::TAU / sides as f64;
            let one = |i| mid + self.along * z + (u * cos(at(i)) + v * sin(at(i))) * r;
            (0..sides).map(one).collect()
        };
        let (a, b) = (ring(-half), ring(half));
        for i in 0..sides {
            let j = (i + 1) % sides;
            let p = vec![a[i], a[j], b[j], b[i]];
            let c = (a[i] + a[j] + b[i] + b[j]) * 0.25;
            out.push(Face {
                p,
                out: mid + (c - mid) * 100.0,
                of: side,
                shade,
            });
        }
        let Some(of) = ends else { return };
        for (p, way) in [(a, -100.0), (b, 100.0)] {
            out.push(Face {
                p,
                out: mid + self.along * way,
                of,
                shade,
            });
        }
    }

    /// It for a wreck to hit, in triangles: a bundle as one.
    pub fn hull(&self) -> Vec<[DVec3; 3]> {
        let mut faces = Vec::new();
        let size = (self.round(), HALF);
        let of = (Of::Paper, Some(Of::End));
        self.tube(DVec3::ZERO, size, (6, 0.0), of, 0.0, &mut faces);
        let fan = |f: &Face| -> Vec<[DVec3; 3]> {
            (1..f.p.len() - 1)
                .map(|i| [f.p[0], f.p[i], f.p[i + 1]])
                .collect()
        };
        faces.iter().flat_map(fan).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timber::RAIL_HEIGHT;

    fn some(off: bool) -> impl Iterator<Item = TntCart> {
        (0..300).map(move |seed| TntCart { seed, off })
    }

    /// A bed: ties every 0.6 m, gravel between and beside them.
    fn bed(z: f64, x: f64) -> f64 {
        let on_tie = (z / 0.6 - (z / 0.6).round()).abs() * 0.6 < 0.1 && x.abs() < 0.65;
        if on_tie {
            -RAIL_HEIGHT
        } else {
            -0.24
        }
    }

    #[test]
    fn the_heap_is_the_one_the_user_chose() {
        for cart in some(false) {
            let heap = cart.heap(&Tub::default());
            assert_eq!(heap.len(), 24);
            assert!(heap.iter().all(|t| t.bundle));
            let top = (heap.iter().flat_map(Tnt::faces))
                .filter(|f| f.of != Of::Fuse)
                .flat_map(|f| f.p)
                .map(|p| p.y)
                .fold(0.0, f64::max);
            assert!((1.4..1.7).contains(&top), "{}: {top:.2} m", cart.seed);
        }
        // A larger tub gets more of them.
        let large = Tub {
            half_w: 0.65,
            half_l: 0.98,
            ..Tub::default()
        };
        let cart = TntCart {
            seed: 1,
            off: false,
        };
        assert!(cart.heap(&large).len() > 40);
    }

    #[test]
    fn every_cart_spills_both_and_each_its_own_way() {
        for off in [false, true] {
            let all: Vec<Vec<Tnt>> = some(off).map(|c| c.spill(&bed)).collect();
            for (seed, spill) in all.iter().enumerate() {
                let bundles = spill.iter().filter(|t| t.bundle).count();
                let singles = spill.len() - bundles;
                assert!(bundles >= 1 && singles >= 3, "{seed}: {bundles}, {singles}");
            }
            let same = all.windows(2).filter(|w| w[0] == w[1]).count();
            assert_eq!(same, 0);
            let again: Vec<Vec<Tnt>> = some(off).map(|c| c.spill(&bed)).collect();
            assert!(all == again);
        }
    }

    /// More of the spill lies where the cart leans to, but never all of it.
    #[test]
    fn the_spill_goes_the_way_the_cart_leans() {
        let (mut toward, mut away, mut level) = (0, 0, [0; 2]);
        let all = (0..4000).flat_map(|seed| [false, true].map(|off| TntCart { seed, off }));
        for cart in all {
            let low = cart.stand(&Tub::default()).low();
            for t in cart.spill(&bed).iter().filter(|t| t.mid.x.abs() > INNER) {
                match t.mid.x * low.x {
                    // (Straight on or level: neither side.)
                    _ if low.x.abs() < 0.3 => level[usize::from(t.mid.x > 0.0)] += 1,
                    x if x > 0.0 => toward += 1,
                    _ => away += 1,
                }
            }
        }
        let share = f64::from(toward) / f64::from(toward + away);
        println!("{share:.2} of the spill to the side it leans to; level: {level:?}");
        assert!((0.63..0.75).contains(&share), "{share:.2}");
        let half = f64::from(level[0]) / f64::from(level[0] + level[1]);
        assert!((0.44..0.56).contains(&half), "{level:?}");
    }

    /// What lies before the cart is ridden over: nothing of it is on a rail's head, as high as
    /// the axles, or in the way of the wheels.
    #[test]
    fn the_spill_is_ridden_over_and_past() {
        for cart in some(false).chain(some(true)) {
            for t in cart.spill(&bed) {
                for p in t
                    .faces()
                    .iter()
                    .filter(|f| f.of != Of::Fuse)
                    .flat_map(|f| &f.p)
                {
                    let x = p.x.abs();
                    let here = format!("{cart:?}: {p:.2}");
                    assert!(!(0.36..0.51).contains(&x) && x < 1.1, "{here}");
                    let most = if x < 0.36 { 0.16 } else { 0.3 };
                    assert!(p.y < most && p.y > -0.27, "{here}");
                    assert!(p.z > -1.3 && p.z < 1.8, "{here}");
                }
            }
        }
    }

    #[test]
    fn its_near_end_closes_the_track_and_it_stands_in_the_bed() {
        let (tub, mut most) = (Tub::default(), 0.0_f64);
        for cart in some(false).chain(some(true)) {
            let s = cart.stand(&tub);
            let at = |c: DVec3| {
                let q = s.rot * c;
                DVec3::new(s.at.x + q.x, s.at.y + q.y, s.at.z - q.z)
            };
            let near = (tub.corners().map(at).iter()).fold(f64::INFINITY, |a, p| a.min(p.z));
            assert!(near.abs() < 1e-9);
            // The track is closed for a cart on both rails, and the next lane is free.
            let wide = tub.corners().map(at).map(|p| p.x);
            assert!(wide.iter().any(|x| *x < -0.4) && wide.iter().any(|x| *x > 0.4));
            let heap = cart.heap(&tub);
            let (all, mut far) = (heap.iter().flat_map(Tnt::hull).flatten(), 0.0_f64);
            for p in all.map(|p| DVec3::new(p.x, p.y, -p.z)).chain(tub.corners()) {
                far = far.max(at(p).x.abs());
            }
            most = most.max(far);
            assert!(far < 1.15, "{cart:?} reaches {far:.2} m");
            let low = |round: f64| s.at.y + lowest(&tub, s.rot, &cart.wheels(), round);
            if cart.off {
                assert!((low(tub.wheel) + SUNK).abs() < 1e-9);
            } else {
                assert!(low(tub.axle()).abs() < 1e-9);
            }
            if !cart.off && cart.wheels() == [Wheel::Whole; 4] {
                assert!(s.at == DVec3::new(0.0, 0.0, 0.72) && s.rot == DQuat::IDENTITY);
            }
        }
        println!("the furthest reaches {most:.2} m to a side");
    }

    #[test]
    fn none_to_four_wheels_are_broken_each_as_often() {
        let (mut n, mut at, mut gone) = ([0; 5], [0; 4], 0);
        for seed in 0..10_000 {
            let wheels = TntCart { seed, off: false }.wheels();
            let broken = wheels.map(|w| w != Wheel::Whole);
            n[broken.iter().filter(|b| **b).count()] += 1;
            (0..4).for_each(|i| at[i] += i32::from(broken[i]));
            gone += wheels.iter().filter(|w| **w == Wheel::Gone).count();
        }
        assert!(n.iter().all(|n| (1850..2150).contains(n)), "{n:?}");
        assert!(at.iter().all(|n| (4800..5200).contains(n)), "{at:?}");
        assert!((9500..10_500).contains(&gone), "{gone}");
    }

    /// Every wheel on the rails stands on them or over them, a bare axle likewise, and three
    /// corners at least bear the cart.
    #[test]
    fn it_sags_where_a_wheel_is_broken() {
        let tub = Tub::default();
        for cart in some(false) {
            let (s, wheels) = (cart.stand(&tub), cart.wheels());
            let feet = (0..4).map(|i| {
                let round = if wheels[i] == Wheel::Whole {
                    tub.axle()
                } else {
                    AXLE
                };
                let tilt = (s.rot * DVec3::X).y;
                let hub = (s.rot * tub.hubs()[i]).y + s.at.y;
                hub - round * (1.0 - tilt * tilt).sqrt() - tub.thick * tilt.abs()
            });
            let feet: Vec<f64> = feet.collect();
            assert!(feet.iter().all(|y| *y > -1e-9), "{wheels:?}: {feet:.3?}");
            let bear = feet.iter().filter(|y| **y < 0.03).count();
            assert!(bear >= 3, "{wheels:?}: {feet:.3?}");
        }
    }

    #[test]
    fn a_wheel_that_came_off_lies_beside_the_cart() {
        for cart in some(false).chain(some(true)) {
            let off = cart.wheels().iter().filter(|w| **w == Wheel::Off).count();
            let loose = cart.loose(&bed);
            assert_eq!(loose.len(), off, "{cart:?}");
            for w in &loose {
                assert!(w.up.y > 0.8 && w.mid.x.abs() > 0.7 && w.mid.z > BEFORE);
                assert!(w.mid.y > -0.25 && w.mid.y < 0.05, "{cart:?}: {w:?}");
                assert_eq!(w.mid.x > 0.0, w.corner % 2 == 1);
            }
        }
    }
}
