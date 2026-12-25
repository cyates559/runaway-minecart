//! Rocks that fell on one rail (round `obstacles`; the user, 2026-12-24: "it should look like
//! rocks fell on the track one way or another"): a slide from the wall, loose ones from the
//! roof, or a slab that came down flat. Which rocks there are, how large, and where each one
//! lies, for whoever draws them; the lumps themselves are [`crate::rocks`].
//!
//! What a rider meets is the hazard's box (`HazardKind::SideObstacle`), so what is drawn has
//! to agree with it: in the way of a cart on four wheels all along the box, clear of one on
//! two wheels, and nothing in the way before or after it.

use std::sync::Arc;

use glam::DVec3;

use crate::rng::hash3;
use crate::rocks::{kept, made, unit_signed, Lump, Spec};
use crate::track::Fallen;

/// One fall of rock on one rail: from `s0` to `s1`, on the `side` (−1 left, +1 right), its
/// inner face `inner` from the track's middle and its top `y_hi` over the rails.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    pub kind: Fallen,
    pub seed: u64,
    pub s0: f64,
    pub s1: f64,
    pub side: f64,
    pub inner: f64,
    pub y_hi: f64,
}

/// One rock of those that fell on a rail: its lump, where its middle lies (arc length, and
/// metres from the track's middle to the hazard's side), and its lowest point under the
/// floor there (or, for `on_bed`, under the rails).
#[derive(Clone, Copy, Debug)]
pub struct Rock {
    spec: Spec,
    pub s: f64,
    out: f64,
    sunk: f64,
    on_bed: bool,
}

/// A rock where it lies: the middle of its lump along and across the track, its lowest point
/// over the rails, and the floor there, for the shade at its foot.
pub struct Set {
    pub lump: Arc<Lump>,
    pub s: f64,
    pub x: f64,
    pub bottom: f64,
    pub floor: f64,
}

impl Fall {
    /// Its rocks (the sketches the user picked from, `fallen_rocks` in
    /// `scripts/obstacle-sketch.py`). Only the low ones over the rail are in the cart's way;
    /// what lies further out tells where they came from. Each rock is the top of a lump whose
    /// lower half is in the ground, so nothing overhangs.
    pub fn rocks(&self) -> Vec<Rock> {
        let Fall {
            kind,
            seed,
            s0,
            s1,
            inner,
            y_hi,
            ..
        } = *self;
        let mut rocks = Vec::new();
        let r = |a: u64, b: u64| unit_signed(hash3(seed, a, b));
        let half = std::f64::consts::PI;
        if kind == Fallen::Slab {
            // Slabs that came down flat and lie across the rail, end to end.
            let n = ((s1 - s0) / 2.9).ceil().max(1.0);
            let long = ((s1 - s0) / n + 0.3).max(1.6);
            for k in 0..n as u64 {
                rocks.push(Rock {
                    spec: Spec {
                        seed: seed ^ (0x51AB + k),
                        across: 1.7,
                        tall: y_hi.min(0.28) - 0.02 + 0.9,
                        long,
                        cell: 0.4,
                        tumble: 0.16,
                    },
                    s: s0 + (s1 - s0) * (k as f64 + 0.5) / n,
                    out: inner + 0.85 - 0.04,
                    sunk: 0.9,
                    on_bed: true,
                });
            }
            return rocks;
        }
        // On the rail: low lumps one after the other, their tops just under the hazard's.
        let mut s = s0;
        let mut k = 0u64;
        while s < s1 - 0.25 {
            let long = (0.75 + 0.15 * r(1, k)).min(s1 - s + 0.1);
            let across = 0.54 + 0.08 * r(2, k);
            let top = (y_hi - 0.03 - 0.04 * r(3, k).abs()).max(0.12);
            rocks.push(Rock {
                spec: Spec {
                    seed: seed ^ (0x10_0000 + k),
                    across,
                    tall: top + 0.6,
                    long,
                    cell: 0.3,
                    tumble: half,
                },
                s: s + long * 0.5,
                out: inner + across * 0.5,
                sunk: 0.6,
                on_bed: true,
            });
            s += long + 0.12 + 0.1 * r(4, k).abs();
            k += 1;
        }
        // Beside it: knee-high ones. They stand clear of the cart on two wheels.
        let (every, out, across, top) = match kind {
            Fallen::Slide => (2.3, 1.25, 0.95, 0.46),
            _ => (1.9, 1.08, 0.80, 0.44),
        };
        let mut s = s0 + 0.5 + 0.4 * r(5, 0).abs();
        let mut k = 0u64;
        while s < s1 + 0.2 {
            rocks.push(Rock {
                spec: Spec {
                    seed: seed ^ (0x20_0000 + k),
                    across: across + 0.06 * r(6, k),
                    tall: top + 0.04 * r(7, k) + 0.5,
                    long: across * (1.15 + 0.2 * r(8, k)),
                    cell: 0.35,
                    tumble: half,
                },
                s,
                out: out + 0.05 * r(9, k),
                sunk: 0.5,
                on_bed: false,
            });
            s += every * (1.0 + 0.2 * r(10, k));
            k += 1;
        }
        if kind == Fallen::Slide {
            // At the back, from the wall: the big ones.
            let mut s = s0 - 0.4;
            let mut k = 0u64;
            while s < s1 + 0.6 {
                let across = 1.6 + 0.3 * r(11, k);
                rocks.push(Rock {
                    spec: Spec {
                        seed: seed ^ (0x30_0000 + k),
                        across,
                        tall: 0.95 + 0.25 * r(12, k) + 1.15,
                        long: across * (1.25 + 0.15 * r(13, k)),
                        cell: 0.5,
                        tumble: half,
                    },
                    s,
                    out: 2.2 + 0.15 * r(14, k),
                    sunk: 1.15,
                    on_bed: false,
                });
                s += 2.1 * (1.0 + 0.15 * r(15, k));
                k += 1;
            }
        }
        rocks
    }

    /// Makes the rocks that lie on the rail, most of the work of a fall, before they are drawn
    /// (on another thread, as soon as the track is planned): a slab takes 3 ms and at the worst
    /// 12, and [`Rock::set_down`] then only fetches it. The others wait for the ground.
    pub fn make_ahead(&self) {
        for rock in self.rocks().iter().filter(|r| r.on_bed) {
            rock.on_rail(self.side);
        }
    }

    /// Whether [`Self::make_ahead`] is done (and its rocks still kept).
    pub fn is_made(&self) -> bool {
        self.rocks()
            .iter()
            .filter(|r| r.on_bed)
            .all(|r| made(&r.spec, r.more(self.side)).is_some())
    }
}

impl Rock {
    /// The lump of a rock on a rail that lies on this `side`: kept, so that whoever asked for it
    /// first has the work.
    fn on_rail(&self, side: f64) -> Arc<Lump> {
        let over = self.sunk + SEEN_OVER;
        kept(&self.spec, self.more(side), || {
            as_long_over(self.spec, over, side)
        })
    }

    /// What the lump of a rock on a rail depends on besides its spec.
    fn more(&self, side: f64) -> u64 {
        self.sunk.to_bits() ^ (1 + (side > 0.0) as u64)
    }

    /// Sets it down on a floor that is `ground(s, x)` over the rails (negative: under them).
    pub fn set_down(&self, fall: &Fall, ground: &dyn Fn(f64, f64) -> f64) -> Set {
        let x = fall.side * self.out;
        let floor = ground(self.s, x);
        if !self.on_bed {
            // Its top stays where the layout put it over the rails, whatever the floor.
            let bottom = floor - self.sunk;
            let tall = (self.spec.tall - self.sunk - bottom).max(0.5);
            return Set {
                lump: Spec { tall, ..self.spec }.kept_lump(),
                s: self.s,
                x,
                bottom,
                floor,
            };
        }
        // On the bed: placed by the part that is seen over the rails. Lower down a lump is
        // wider and longer, but that is in the bed and in nobody's way: placed by the whole,
        // some slabs did not reach the rail at all.
        let over = self.sunk + SEEN_OVER;
        let lump = self.on_rail(fall.side);
        let (mut s, mut at) = (self.s, x);
        if let (Some((x0, x1)), Some((z0, z1))) = (lump.reach_over(over), lump.span_over(over)) {
            at = fall.side * fall.inner - if fall.side > 0.0 { x0 } else { x1 };
            s -= (z0 + z1) * 0.5;
        }
        Set {
            lump,
            s,
            x: at,
            bottom: -self.sunk,
            // (It stands in the bed; its floor for the shade is the ties.)
            floor: floor.max(-0.2),
        }
    }
}

/// A rock on a rail is placed by the part of it that stands this far over the rails, metres:
/// lower down it is wider, but that part is in the bed and in nobody's way.
const SEEN_OVER: f64 = 0.06;

/// How far a rock on a rail may reach past its seen part where it is lower than that, metres:
/// toward the far rail, whose wheels stay down, and along the track. What reaches further, at
/// the height of the rails and in the bed, is cut off.
const SHELF: (f64, f64) = (0.3, 0.35);

/// The longest stretch of a rock on a rail that may have nothing where the cart runs, metres.
const BARE: f64 = 0.7;

/// The longest stretch of a lump's length `z` with nothing over `y0` in the strip the cart
/// runs through: the first 20 cm from its inner side.
fn bare(lump: &Lump, y0: f64, side: f64, x: (f64, f64), z: (f64, f64)) -> f64 {
    const N: usize = 32;
    const FINE: usize = 6;
    let mut rock = [false; N];
    for f in &lump.faces {
        for i in 0..=FINE {
            for j in 0..=FINE - i {
                let (a, b) = (i as f64 / FINE as f64, j as f64 / FINE as f64);
                let p = f.p[0] * a + f.p[1] * b + f.p[2] * (1.0 - a - b);
                let deep = if side > 0.0 { p.x - x.0 } else { x.1 - p.x };
                if p.y >= y0 && deep <= 0.2 {
                    let at = (p.z - z.0) / (z.1 - z.0).max(1e-6) * N as f64;
                    rock[(at.max(0.0) as usize).min(N - 1)] = true;
                }
            }
        }
    }
    let longest = rock.split(|r| *r).map(<[bool]>::len).max().unwrap_or(0);
    longest as f64 / N as f64 * (z.1 - z.0)
}

/// The lump of `spec` for a rock on a rail, lying on the `side`; `y0` is over its lowest
/// point. It is drawn out along the track by what it lacks, to be as long over `y0` as the
/// whole was to be. A seed can give a lump that is a mere knob over `y0`, or that comes to the
/// cart with one corner: nothing to hit where the hazard is. Such a one is made again from the
/// next seed.
fn as_long_over(spec: Spec, y0: f64, side: f64) -> Lump {
    let mut best: Option<(f64, Lump, f64)> = None;
    for again in 0..8u64 {
        let seed = spec.seed ^ (again << 40);
        let lump = Spec { seed, ..spec }.lump();
        let (Some(x), Some(z)) = (lump.reach_over(y0), lump.span_over(y0)) else {
            continue;
        };
        let k = (spec.long / (z.1 - z.0).max(0.1)).max(1.0);
        // 1 or less: as it should be.
        let fault = (k / 1.6).max(bare(&lump, y0, side, x, z) * k / BARE);
        if best.as_ref().is_none_or(|b| fault < b.0) {
            best = Some((fault, lump, k.min(1.8)));
        }
        if fault <= 1.0 {
            break;
        }
    }
    let Some((_, mut lump, k)) = best else {
        return spec.lump();
    };
    let (Some(x), Some(z)) = (lump.reach_over(y0), lump.span_over(y0)) else {
        return lump;
    };
    for f in &mut lump.faces {
        for p in &mut f.p {
            p.z = (p.z * k).clamp(z.0 * k - SHELF.1, z.1 * k + SHELF.1);
            p.x = if side > 0.0 {
                p.x.max(x.0 - SHELF.0)
            } else {
                p.x.min(x.1 + SHELF.0)
            };
        }
        f.normal = (f.p[1] - f.p[0]).cross(f.p[2] - f.p[0]).normalize_or_zero();
    }
    // (What the cut pressed flat.)
    lump.faces.retain(|f| f.normal != DVec3::ZERO);
    lump
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timber::GAUGE_HALF;
    use crate::track::{
        cart_polygons, obstacle_inner, polygons_overlap, CART_LENGTH, OBSTACLE_PHI_SLACK,
    };

    const DODGE: f64 = 25.0;

    /// Over many seeds, on a straight track: clear of the cart on two wheels at any roll a
    /// rider may hold, in the way of one on four all along the hazard with no bare stretch as
    /// long as the cart, and never as much as half a cart before or after it.
    fn look_at(kind: Fallen, seeds: u64) {
        let phi = DODGE.to_radians();
        let inner = |side: f64| {
            obstacle_inner(
                side,
                GAUGE_HALF,
                phi,
                OBSTACLE_PHI_SLACK,
                0.0,
                0.28,
                0.1,
                0.15,
            )
            .unwrap()
        };
        let rolled =
            |side: f64, deg: f64| cart_polygons(-side * deg.to_radians(), -side * GAUGE_HALF);
        {
            let (mut bare, mut past, mut took) = (0.0f64, 0.0f64, Vec::new());
            for seed in 0..seeds {
                let side = if seed % 2 == 0 { -1.0 } else { 1.0 };
                let long = 5.0 + (seed % 7) as f64;
                let fall = Fall {
                    kind,
                    seed: hash3(seed, 1, 2),
                    s0: 0.0,
                    s1: long,
                    side,
                    inner: inner(side),
                    y_hi: 0.28,
                };
                let up: Vec<_> = (0..=6)
                    .map(|k| {
                        rolled(
                            side,
                            DODGE + OBSTACLE_PHI_SLACK.to_degrees() * k as f64 / 6.0,
                        )
                    })
                    .collect();
                let rest = rolled(side, 0.0);
                let mut met = Vec::new();
                for rock in fall.rocks() {
                    let t = std::time::Instant::now();
                    let set = rock.set_down(&fall, &|_, _| -0.6);
                    took.push(t.elapsed().as_secs_f64() * 1e3);
                    for f in &set.lump.faces {
                        let shape = f.p.map(|p| (p.x + set.x, p.y + set.bottom));
                        // (Deep in the bed or far out: in nobody's way, not worth asking.)
                        if shape.iter().all(|p| p.1 < -0.4) || shape.iter().all(|p| p.0.abs() > 2.0)
                        {
                            continue;
                        }
                        let hits = |c: &[Vec<(f64, f64)>; 2]| {
                            c.iter().any(|p| polygons_overlap(p, &shape))
                        };
                        assert!(!up.iter().any(hits), "{kind:?} {seed}: {shape:.2?}");
                        if hits(&rest) {
                            let z = f.p.map(|p| p.z + set.s);
                            met.push((z[0].min(z[1]).min(z[2]), z[0].max(z[1]).max(z[2])));
                        }
                    }
                }
                met.sort_by(|a, b| a.0.total_cmp(&b.0));
                let mut to = 0.0f64;
                for (lo, hi) in met.into_iter().chain([(long, long)]) {
                    past = past.max(-lo).max(hi - long);
                    bare = bare.max(lo - to);
                    to = to.max(hi);
                }
            }
            println!(
                "{kind:?}: nothing in the way for at most {bare:.2} m, {past:.2} m past the ends"
            );
            took.sort_by(f64::total_cmp);
            let of = |q: f64| took[(took.len() as f64 * q) as usize];
            println!(
                "{kind:?}: a rock takes {:.2} ms, one in ten {:.2} ms, one in a hundred {:.2} ms",
                of(0.5),
                of(0.9),
                of(0.99)
            );
            assert!(bare < CART_LENGTH, "{kind:?}: {bare:.2}");
            assert!(past < CART_LENGTH * 0.5, "{kind:?}: {past:.2}");
        }
    }

    /// What is made ahead is what is set down.
    #[test]
    fn a_rock_made_ahead_is_fetched() {
        for side in [-1.0, 1.0] {
            let fall = Fall {
                kind: Fallen::Slab,
                seed: 0xA4EAD,
                s0: 0.0,
                s1: 6.0,
                side,
                inner: 0.3,
                y_hi: 0.28,
            };
            assert!(!fall.is_made());
            fall.make_ahead();
            assert!(fall.is_made());
            for rock in fall.rocks() {
                let ahead = rock.on_rail(side);
                assert!(Arc::ptr_eq(
                    &ahead,
                    &rock.set_down(&fall, &|_, _| -0.6).lump
                ));
            }
        }
    }

    #[test]
    fn a_slide_is_where_the_hazard_is() {
        look_at(Fallen::Slide, 40);
    }

    #[test]
    fn loose_rocks_are_where_the_hazard_is() {
        look_at(Fallen::Loose, 40);
    }

    #[test]
    fn a_slab_is_where_the_hazard_is() {
        look_at(Fallen::Slab, 150);
    }
}
