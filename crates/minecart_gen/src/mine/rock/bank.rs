//! Timber on rock (round `rock-support`; the user, 2026-12-27): the place's own hall, with rock
//! put up under a track only as far as its timber needs it, in place of what digging leaves. Rock rises from the floor to a trestle's foot and gets wider downwards; where
//! another track runs under the middle, it rises beside that one, where the legs of a frame
//! astride it come down.

use glam::DVec3;

use super::dig::{self, below, dig, find_in, Digging, Hold, Lumps, Order, Spot, Stays, LUMP, NX};
use super::Way;
use crate::maths::len2;
use crate::mine::{Dug, Places};
use crate::noise::gradient_noise;

/// How far out a bank reaches at its top, metres.
const WIDE: f64 = 5.0;
/// Beside a lower track: how far out from the middle of the upper one a leg may come down, and
/// how much rock about that point.
const FEET: (i64, i64) = (3, 9);
const FOOT_WIDE: f64 = 5.0;
/// Where the supports found nothing so many times the rock comes so much nearer to the rails and
/// goes so much wider, metres.
const MORE: [(f64, f64); 8] = [
    (0.0, 0.0),
    (0.0, 4.0),
    (2.5, 4.0),
    (4.5, 6.0),
    (7.5, 6.0),
    (6.0, 10.0),
    (3.0, 14.0),
    (9.0, 14.0),
];

/// Under its top a bank gets wider for so many metres and no more.
const WIDENS: f64 = 40.0;

/// The seed's part in a bank ([`Digging::vary`]): how much higher or lower its top lies, how
/// much steeper it is, how much farther it reaches, each over tens of metres.
struct Vary {
    seed: u64,
    much: f64,
}

impl Vary {
    /// A slow draw, -1 to 1, alike for spots near each other.
    fn draw(&self, what: u64, p: DVec3, scale: f64) -> f64 {
        if self.much == 0.0 {
            return 0.0;
        }
        (self.much * 1.8 * gradient_noise(self.seed ^ (0xba2c + what), p / scale)).clamp(-1.0, 1.0)
    }
    /// How far under the rails the rock ends: 5 to 14 m about 10.
    fn top(&self, p: DVec3) -> f64 {
        let v = self.draw(1, p, 38.0);
        v * if v < 0.0 { 5.0 } else { 4.0 }
    }
    /// Times the slope: a third to near three times.
    fn slope(&self, p: DVec3) -> f64 {
        let v = 1.7 * self.draw(2, p, 55.0);
        if v < 0.0 {
            1.0 / (1.0 - v)
        } else {
            1.0 + v
        }
    }
    /// Metres more or less of reach at one lump of the bank's side.
    fn reach(&self, p: DVec3) -> f64 {
        5.0 * self.draw(3, p, 17.0)
    }
}

pub(super) fn banked(
    places: &Places,
    dug: &Dug,
    ways: &[Way],
    order: &Order,
    lines: &[Vec<Spot>],
    d: &Digging,
) -> Lumps {
    let alone = Digging { bare: true, ..*d };
    let hall = || dig(places, dug, ways, order, (&[], &[]), &alone);
    let mut rock = order.alone.get_or_init(hall).clone();
    let own = rock.solid.clone();
    let level = NX * NX;
    // How many lumps under one, with only air between, another track's drift lies.
    let track = |i: usize| {
        let down = (0..=dig::at(i).1).take_while(|&k| !own[i - k * level]);
        down.into_iter().find(|&k| rock.cut[i - k * level])
    };
    // Whether rock up to a lump would be a bridge over a track: it is not as thick there as rock
    // that carries a track has to be (requirement 39).
    // (As it was ridden on 26 December, without `feet`: none at all.)
    let thick = if d.feet {
        (d.foot / LUMP).ceil() as usize
    } else {
        dig::NY
    };
    let over = |i: usize| track(i).is_some_and(|k| k <= thick);
    // How far the place's own floor lies under a point, metres.
    let floor = |p: DVec3| {
        let i = find_in(rock.o, p)?;
        let Some(k) = (0..=dig::at(i).1).find(|&k| own[i - k * level]) else {
            // (The hall goes on down past the box, and under the box all is rock.)
            return d.feet.then_some(p.y - rock.o.y);
        };
        Some(p.y - (rock.mid(i - k * level).y + 0.5 * LUMP))
    };
    let vary = Vary {
        seed: places.seed,
        much: d.vary,
    };
    // (A bank as tall as a deep hall would fill it.)
    let widens = if d.feet { WIDENS } else { f64::INFINITY };
    let (mut put, mut gone) = (Vec::new(), Vec::new());
    // A bank about `p` (its height is the rails'), its top `top` under them, `wide` there.
    let mut bank = |p: DVec3, top: f64, wide: f64, slope: f64| {
        let Some(height) = floor(p - DVec3::Y * 0.5).map(|h| h + 0.5) else {
            return;
        };
        if height > d.bank || d.bank <= 0.0 {
            return;
        }
        let first = rock.o.y + ((p.y - top.max(0.5) - rock.o.y) / LUMP).floor() * LUMP;
        let mut y = first - if top > 0.0 { 0.5 * LUMP } else { -0.5 * LUMP };
        let high = y;
        // (Down to the floor under it, and to a floor a little lower beside it.)
        let low = p.y - height - 2.0 * LUMP;
        while y > rock.o.y.max(low) {
            let out = wide + slope * (high - y).min(widens);
            let most = out + 5.0 * d.vary;
            let n = (most / LUMP).ceil() as i64;
            for a in -n..=n {
                for b in -n..=n {
                    let q = DVec3::new(p.x, y, p.z) + DVec3::new(a as f64, 0.0, b as f64) * LUMP;
                    let Some(j) = find_in(rock.o, q) else {
                        continue;
                    };
                    let m = rock.mid(j);
                    // (Two lumps at the top: a narrower one would be taken for a string.)
                    let more = if high - y < LUMP {
                        0.0
                    } else {
                        order.reach(j, || vary.reach(m))
                    };
                    let r = (out + more).max(wide);
                    if len2(m.x - p.x, m.z - p.z) <= r && !own[j] {
                        put.push(j);
                    }
                }
            }
            y -= LUMP;
        }
    };
    for s in lines.iter().flatten().filter(|s| !s.bare) {
        let (nearer, more) = MORE[s.failed.min(MORE.len() - 1)];
        let top = (d.top + vary.top(s.p) - nearer).max(2.5);
        let (wide, slope) = (WIDE + more, d.slope * vary.slope(s.p));
        bank(s.p, top, wide, slope);
        // Where the first rock under it would lie over another track: beside that one.
        let at = |x: f64| s.p + DVec3::new(x * s.r[0], 0.0, x * s.r[1]);
        let shut = |x: f64| {
            let p = at(x) - DVec3::Y * (top + 0.5 * LUMP);
            find_in(rock.o, p).is_none_or(&over)
        };
        if d.feet && shut(0.0) {
            for side in [-1.0, 1.0] {
                let free = (FEET.0..=FEET.1).map(|x| side * x as f64);
                if let Some(x) = free.into_iter().find(|&x| !shut(x)) {
                    bank(at(x + side), top, FOOT_WIDE + 0.5 * more, slope);
                }
            }
        }
    }
    put.sort_unstable();
    put.dedup();
    put.retain(|&j| !rock.cut[j]);
    for &j in &put {
        rock.solid[j] = true;
    }
    // What came to lie over a track and is no thicker than that goes again.
    for &j in &put {
        let Some(k) = track(j) else { continue };
        let first = j - (k - 1) * level;
        let up = (0..dig::NY - dig::at(first).1).map(|k| first + k * level);
        if up.take_while(|&i| rock.solid[i] && !own[i]).count() < thick {
            gone.push(j);
        }
    }
    for j in gone {
        rock.solid[j] = false;
    }
    // What hangs from the roof with nothing under it goes, a layer at a time.
    if d.feet {
        for _ in 0..8 {
            let hanging = rock.hanging();
            if hanging.is_empty() {
                break;
            }
            for i in hanging.into_iter().flatten() {
                rock.solid[i] = false;
            }
        }
    }
    rock.open_up(d.roof);
    let below = below(lines, ways);
    rock.held = (lines.iter().zip(&below))
        .map(|(l, b)| {
            (l.iter().zip(b))
                .map(|(s, &b)| rock.hold(s, &rock.looks(s, d), b, d))
                .collect::<Vec<Hold>>()
        })
        .collect();
    let piers = |l: &Vec<Spot>| l.iter().map(|s| s.pier).collect();
    rock.piers = lines.iter().map(piers).collect();
    rock.stays = lines.iter().map(|l| vec![Stays::No; l.len()]).collect();
    rock
}
