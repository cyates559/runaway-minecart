//! The hollows of a place, dug last (round `mine-2`): rock in lumps of 4 m, taken away from
//! the middle of the tangle outwards, each only if every track keeps something to stand on,
//! the rock round it hangs together and no string or spike is left. After the test mine's
//! `dig.rs` (`notes/rounds/places`).

use glam::DVec3;

use super::Way;
use crate::maths::{cos, len2, sin};
use crate::mine::{Dug, End, Kind, Places};
use crate::noise::gradient_noise;

/// A lump's side, metres, and how many lie across and up.
pub const LUMP: f64 = 4.0;
pub const NX: usize = 74;
pub const NY: usize = 46;
const NN: usize = NX * NX * NY;
/// The tracks are read this often, metres.
pub const EVERY: f64 = 2.5;

/// Stretches of a line, metres along it.
pub type Stretches = Vec<(f64, f64)>;

/// What digging goes by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Digging {
    /// The deepest floor a trestle stands on, metres under the rails.
    pub tall: f64,
    /// Rock this close under the rails is ground: a bed is built up on it.
    pub bed: f64,
    /// Rock that carries a track goes on down below it this far.
    pub foot: f64,
    /// The farthest wall that holds a track.
    pub wall: f64,
    /// The longest gap on a straight and in a bend that a bridge crosses.
    pub gap: (f64, f64),
    /// How far out it digs: 60 is the place's outline. At 110 a cavern looks big from the cart
    /// for about 60 percent of its track, a chasm or a shaft for some 28 (at 62: 28 and 15).
    pub out: f64,
    /// The most rock face, square metres.
    pub face: f64,
    /// How often it is dug at most, each time with the ground left where nothing held.
    pub rounds: usize,
}

impl Default for Digging {
    fn default() -> Self {
        Self {
            tall: 16.0,
            bed: 4.2,
            foot: 16.0,
            wall: 6.5,
            gap: (36.0, 13.0),
            out: 110.0,
            face: 200_000.0,
            rounds: 6,
        }
    }
}

/// What a spot of track stands on, by the lumps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    Ground,
    Wall,
    Trestle,
    /// Nothing under it: a bridge, if the gap is short enough.
    Gap,
}

/// A spot of a line as the digging reads it.
#[derive(Clone, Copy, Debug)]
struct Spot {
    p: DVec3,
    /// Its right, level.
    r: [f64; 2],
    bends: bool,
    /// There are no rails here: a jump's gap.
    bare: bool,
    /// The supports found nothing to stand on here: the ground stays.
    kept: bool,
    /// They found nothing again: a pier of rock stays.
    pier: bool,
}

pub struct Lumps {
    /// The low corner.
    pub o: DVec3,
    pub solid: Vec<bool>,
    /// A line's own drift.
    pub cut: Vec<bool>,
    pub held: Vec<Vec<Hold>>,
    /// Whether a spot stands on a pier of rock left for it.
    pub piers: Vec<Vec<bool>>,
    /// Square metres of rock face, and spots that nothing holds.
    pub face: f64,
    pub unheld: usize,
}

fn id(x: usize, y: usize, z: usize) -> usize {
    (y * NX + z) * NX + x
}
fn at(i: usize) -> (usize, usize, usize) {
    (i % NX, i / (NX * NX), (i / NX) % NX)
}

impl Lumps {
    /// The box the lumps fill.
    pub fn bounds(&self) -> (DVec3, DVec3) {
        let size = DVec3::new(NX as f64, NY as f64, NX as f64) * LUMP;
        (self.o, self.o + size)
    }
    fn find(&self, p: DVec3) -> Option<usize> {
        let q = ((p - self.o) / LUMP).floor();
        let inside =
            q.min_element() >= 0.0 && q.x < NX as f64 && q.z < NX as f64 && q.y < NY as f64;
        inside.then(|| id(q.x as usize, q.y as usize, q.z as usize))
    }
    fn mid(&self, i: usize) -> DVec3 {
        let (x, y, z) = at(i);
        self.o + DVec3::new(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5) * LUMP
    }
    /// The six lumps beside one, as far as the box goes.
    fn beside(i: usize) -> impl Iterator<Item = usize> {
        let (x, y, z) = at(i);
        [
            (x > 0).then(|| i - 1),
            (x + 1 < NX).then(|| i + 1),
            (z > 0).then(|| i - NX),
            (z + 1 < NX).then(|| i + NX),
            (y > 0).then(|| i - NX * NX),
            (y + 1 < NY).then(|| i + NX * NX),
        ]
        .into_iter()
        .flatten()
    }
    /// Whether the hollow has reached a line's own drift: open rock on two sides of it.
    pub(super) fn reached(&self, i: usize) -> bool {
        let open = Self::beside(i).filter(|&j| !self.solid[j] && !self.cut[j]);
        open.count() >= 2
    }
    fn open_beside(&self, i: usize) -> usize {
        Self::beside(i).filter(|&j| !self.solid[j]).count()
    }
    /// Whether the rock beside a lump stays joined round it when it goes, within the 27 about.
    fn hangs_together(&self, i: usize) -> bool {
        let (x, y, z) = at(i);
        let mut s = [true; 27];
        for (k, s) in s.iter_mut().enumerate() {
            let (a, b, c) = (x + k % 3, y + k / 9, z + (k / 3) % 3);
            if (1..=NX).contains(&a) && (1..=NY).contains(&b) && (1..=NX).contains(&c) {
                *s = self.solid[id(a - 1, b - 1, c - 1)];
            }
        }
        s[13] = false;
        let six = [12usize, 14, 10, 16, 4, 22];
        let Some(&first) = six.iter().find(|&&k| s[k]) else {
            return true;
        };
        let mut seen = [false; 27];
        let mut todo = vec![first];
        seen[first] = true;
        while let Some(k) = todo.pop() {
            let steps = [
                (!k.is_multiple_of(3)).then(|| k - 1),
                (k % 3 < 2).then(|| k + 1),
                ((k / 3) % 3 > 0).then(|| k - 3),
                ((k / 3) % 3 < 2).then(|| k + 3),
                (k >= 9).then(|| k - 9),
                (k < 18).then(|| k + 9),
            ];
            for j in steps.into_iter().flatten() {
                if s[j] && !seen[j] {
                    seen[j] = true;
                    todo.push(j);
                }
            }
        }
        six.iter().all(|&k| !s[k] || seen[k])
    }
    /// Whether a lump is part of rock two lumps thick every way.
    fn stout(&self, i: usize) -> bool {
        let (x, y, z) = at(i);
        (0..8).any(|k| {
            let (a, b, c) = (x + (k & 1), y + ((k >> 1) & 1), z + (k >> 2));
            if a == 0 || b == 0 || c == 0 || a >= NX || b >= NY || c >= NX {
                return true;
            }
            (0..8).all(|j| self.solid[id(a - (j & 1), b - ((j >> 1) & 1), c - (j >> 2))])
        })
    }

    /// What holds a spot; `below`: how far under it another line runs in its legs' way (0: none).
    fn hold(&self, s: &Spot, below: f64, d: &Digging) -> Hold {
        if s.bare {
            return Hold::Ground;
        }
        let rock = |across: f64, down: f64, legs: bool| {
            let p = s.p + DVec3::new(across * s.r[0], -down, across * s.r[1]);
            self.find(p).is_none_or(|i| {
                // A line's own drift well under a track is no hole in what carries it.
                self.solid[i] || (!legs && self.cut[i] && down > 4.0 && self.open_beside(i) <= 2)
            })
        };
        let floor = (1..=(d.tall + 1.5) as usize)
            .map(|k| k as f64)
            .find(|&k| rock(0.0, k, false))
            .unwrap_or(f64::INFINITY);
        let down = |across: f64, from: f64, to: f64| {
            let n = ((to - from) / 2.0).ceil().max(0.0) as usize;
            (0..n).all(|k| rock(across, from + 2.0 * k as f64, false))
        };
        if floor < d.bed
            && down(0.0, floor, d.foot)
            && (down(4.0, floor.max(2.0), d.foot) || down(-4.0, floor.max(2.0), d.foot))
        {
            return Hold::Ground;
        }
        for side in [1.0, -1.0] {
            let wall = |w: f64| [0.5, 4.5, 8.5].iter().all(|&k| rock(side * w, k, false));
            if [4.0, d.wall].into_iter().any(|w| wall(w) && wall(w + 4.0)) {
                return Hold::Wall;
            }
        }
        let leg = |side: f64| {
            (1..=(2.0 * d.tall + 4.0) as usize)
                .map(|k| 0.5 * k as f64)
                .find(|&t| rock(side * (0.9 + 0.16 * t), 0.7 + t, true))
                .map_or(f64::INFINITY, |t| t + 0.7)
        };
        let deep = leg(1.0).max(leg(-1.0));
        let free = below <= 0.0 || below >= floor.max(deep) + 2.0;
        if floor <= d.tall && deep <= d.tall + 2.0 && down(0.0, floor, floor + 7.0) && free {
            return Hold::Trestle;
        }
        Hold::Gap
    }

    /// Every lump that has a say in what holds a spot.
    fn asked(&self, s: &Spot, d: &Digging) -> Vec<usize> {
        let mut out: Vec<usize> = Vec::new();
        let mut add = |across: f64, down: f64| {
            let p = s.p + DVec3::new(across * s.r[0], -down, across * s.r[1]);
            let Some(i) = self.find(p) else { return };
            if !out.contains(&i) {
                out.push(i);
            }
            if self.cut[i] {
                out.extend(Self::beside(i));
            }
        };
        for k in 1..=(d.tall + 8.5) as usize {
            add(0.0, k as f64);
        }
        for side in [1.0, -1.0] {
            for k in 1..=(2.0 * d.tall + 4.0) as usize {
                let t = 0.5 * k as f64;
                add(side * (0.9 + 0.16 * t), 0.7 + t);
            }
            for k in 1..=(d.foot + 4.0) as usize {
                add(side * 4.0, k as f64);
            }
            for w in [4.0, d.wall, 8.0, d.wall + 4.0] {
                for k in [0.5, 4.5, 8.5] {
                    add(side * w, k);
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// Whether a stretch nothing stands under is short enough for a bridge.
fn crossed(line: &[Spot], held: &[Hold], i: usize, d: &Digging) -> bool {
    let (mut a, mut b) = (i, i);
    while a > 0 && held[a - 1] == Hold::Gap {
        a -= 1;
    }
    while b + 1 < held.len() && held[b + 1] == Hold::Gap {
        b += 1;
    }
    let len = (b - a + 2) as f64 * EVERY;
    len <= if line[a..=b].iter().any(|s| s.bends) {
        d.gap.1
    } else {
        d.gap.0
    }
}

/// One of the four outlines: 1 at its edge, less inside.
struct Outline {
    c: DVec3,
    a: f64,
    b: f64,
    h: f64,
    turn: (f64, f64),
    kind: Kind,
}

impl Outline {
    fn of(dug: &Dug) -> Self {
        let h = &dug.heart;
        let (a, b) = match dug.kind {
            Kind::Shaft => (dug.ring + 5.0, dug.ring + 5.0),
            Kind::Cavern => (h.a + 6.0, h.b + 6.0),
            _ => (h.a, h.b),
        };
        Self {
            c: h.c,
            a,
            b,
            h: h.h,
            turn: (sin(h.psi), cos(h.psi)),
            kind: dug.kind,
        }
    }
    fn deep(&self, p: DVec3) -> f64 {
        let (dx, dz) = (p.x - self.c.x, p.z - self.c.z);
        let (s, c) = self.turn;
        let u = (dx * c + dz * s) / self.a;
        let v = (dz * c - dx * s) / self.b;
        let w = (p.y - self.c.y) / self.h;
        match self.kind {
            Kind::Cavern => (u * u + v * v + w * w).sqrt(),
            Kind::Chasm => {
                let u3 = u * u * u;
                let narrows = (1.0 - 0.75 * u3 * u3).max(0.05).sqrt();
                (v.abs() / narrows).max(u.abs()).max(w.abs())
            }
            Kind::Shaft => (u * u + v * v).sqrt().max(w.abs()),
            Kind::Tunnels => f64::INFINITY,
        }
    }
}

/// How far under every spot another line runs in the way of its legs (0: none).
fn below(lines: &[Vec<Spot>], ways: &[Way]) -> Vec<Vec<f64>> {
    let joined = |n: usize, i: usize, m: usize, j: usize| {
        let near = |e: End, line: usize, at: usize| matches!(e, End::On(x, s) if x == line && ((s / EVERY) as i64 - at as i64).abs() < 11);
        let ends = |n: usize, i: usize, m: usize, j: usize| {
            (near(ways[n].from, m, j) && i < 11)
                || (near(ways[n].to, m, j) && i + 11 > lines[n].len())
        };
        ends(n, i, m, j) || ends(m, j, n, i)
    };
    let one = |n: usize, i: usize| {
        let s = &lines[n][i];
        let mut least = 0.0f64;
        for (m, o) in lines.iter().enumerate() {
            for (j, o) in o.iter().enumerate() {
                let v = s.p - o.p;
                if v.y <= 0.4 || v.y >= 40.0 || v.x.abs() > 8.0 || v.z.abs() > 8.0 {
                    continue;
                }
                let across = (v.x * s.r[0] + v.z * s.r[1]).abs();
                let along = (v.x * s.r[1] - v.z * s.r[0]).abs();
                let own = m == n && i.abs_diff(j) < 10;
                if along < 2.9
                    && across < 2.9 + 0.16 * v.y.min(20.0)
                    && (least == 0.0 || v.y < least)
                    && !own
                    && !joined(n, i, m, j)
                {
                    least = v.y;
                }
            }
        }
        least
    };
    (0..lines.len())
        .map(|n| (0..lines[n].len()).map(|i| one(n, i)).collect())
        .collect()
}

/// The hollows of a place round its lines.
/// `kept`: the stretches of each line that stay on the ground, metres along it; `piers`:
/// those that get a pier of rock.
pub fn dig(
    places: &Places,
    dug: &Dug,
    ways: &[Way],
    kept: &[Stretches],
    piers: &[Stretches],
    d: &Digging,
) -> Lumps {
    let cell = places.cell(dug.id);
    let snap = |v: f64, n: usize| ((v / LUMP).floor() - n as f64 * 0.5) * LUMP;
    let mut rock = Lumps {
        o: DVec3::new(snap(cell.c.x, NX), snap(cell.c.y, NY), snap(cell.c.z, NX)),
        solid: vec![true; NN],
        cut: vec![false; NN],
        held: Vec::new(),
        piers: Vec::new(),
        face: 0.0,
        unheld: 0,
    };
    let lines: Vec<Vec<Spot>> = ways
        .iter()
        .zip(kept.iter().zip(piers))
        .map(|(w, (kept, piers))| {
            let n = (w.len() / EVERY) as usize;
            (0..=n)
                .map(|i| {
                    let f = w.at(i as f64 * EVERY);
                    let l = len2(f.tangent.x, f.tangent.z).max(1e-9);
                    let s = i as f64 * EVERY;
                    let on = |g: &[(f64, f64)]| g.iter().any(|g| s > g.0 && s < g.1);
                    Spot {
                        p: f.pos,
                        r: [-f.tangent.z / l, f.tangent.x / l],
                        bends: f.curvature.length() > 1e-6,
                        bare: w.gaps.iter().any(|g| {
                            let s = i as f64 * EVERY;
                            s > g.0 && s < g.1
                        }),
                        kept: on(kept),
                        pier: on(piers),
                    }
                })
                .collect()
        })
        .collect();
    // Every line in its own drift.
    for s in lines.iter().flatten() {
        for up in [1.5, 4.0] {
            if let Some(i) = rock.find(s.p + DVec3::Y * up) {
                rock.solid[i] = false;
                rock.cut[i] = true;
            }
        }
    }
    // Where the supports found nothing, a pier of rock stays under the rails; a line that
    // passes below runs through it in its own drift.
    rock.piers = lines
        .iter()
        .map(|l| l.iter().map(|s| s.pier).collect())
        .collect();
    let mut pier = vec![false; NN];
    for s in lines.iter().flatten().filter(|s| s.pier) {
        for across in [-4.0, 0.0, 4.0] {
            for down in 1..=d.foot as usize {
                let v = DVec3::new(across * s.r[0], -(down as f64), across * s.r[1]);
                if let Some(i) = rock.find(s.p + v) {
                    pier[i] = true;
                }
            }
        }
    }
    let mut asks: Vec<Vec<(u16, u16)>> = vec![Vec::new(); NN];
    for (n, l) in lines.iter().enumerate() {
        for (i, s) in l.iter().enumerate() {
            for v in rock.asked(s, d) {
                asks[v].push((n as u16, i as u16));
            }
        }
    }
    let below = below(&lines, ways);
    rock.held = lines
        .iter()
        .zip(&below)
        .map(|(l, b)| l.iter().zip(b).map(|(s, &b)| rock.hold(s, b, d)).collect())
        .collect();

    // The lumps to take, from the middle outwards.
    let outline = Outline::of(dug);
    let mids: Vec<(DVec3, usize, usize)> = lines
        .iter()
        .enumerate()
        .flat_map(|(n, l)| {
            let up = DVec3::Y * 1.5;
            l.iter()
                .enumerate()
                .step_by(2)
                .map(move |(i, s)| (s.p + up, n, i))
        })
        .collect();
    let seed = places.seed;
    let mut order: Vec<(f64, usize)> = Vec::new();
    for i in (0..NN).filter(|&i| rock.solid[i]) {
        let q = rock.mid(i);
        let e = outline.deep(q);
        if e > 1.8 || places.rock_room(&cell, q) < 0.0 {
            continue;
        }
        let e = e
            + 0.5 * gradient_noise(seed ^ 0xD16, q / 38.0)
            + 0.25 * gradient_noise(seed ^ 0xD17, q / 16.0);
        let far = |s: DVec3| {
            let v = s - q;
            (v.x * v.x + v.z * v.z + v.y * v.y * 1.5625).sqrt()
        };
        let mut d1 = (f64::INFINITY, 0, 0);
        for &(s, n, j) in &mids {
            let v = far(s);
            if v < d1.0 {
                d1 = (v, n, j);
            }
        }
        if d1.0 > 45.0 {
            continue;
        }
        let mut d2 = 60.0f64;
        for &(s, n, j) in &mids {
            let own = n == d1.1;
            if own && (j as f64 - d1.2 as f64).abs() * EVERY < 70.0 {
                continue;
            }
            d2 = d2.min(far(s) * if own { 1.15 } else { 1.0 });
        }
        let r = 60.0 * e + 0.25 * d2;
        if r < d.out {
            order.push((r, i));
        }
    }
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));

    // Takes a lump if every track it has a say in stays held; puts it back if not.
    let take = |rock: &mut Lumps, i: usize| -> bool {
        if pier[i] {
            return false;
        }
        rock.solid[i] = false;
        let mut was: Vec<(usize, usize, Hold)> = Vec::new();
        let mut lost = false;
        for &(n, j) in &asks[i] {
            let (n, j) = (n as usize, j as usize);
            let h = rock.hold(&lines[n][j], below[n][j], d);
            lost |= lines[n][j].kept && h != Hold::Ground && rock.held[n][j] == Hold::Ground;
            if h != rock.held[n][j] {
                was.push((n, j, rock.held[n][j]));
                rock.held[n][j] = h;
            }
        }
        let falls = lost
            || was.iter().any(|&(n, j, _)| {
                rock.held[n][j] == Hold::Gap && !crossed(&lines[n], &rock.held[n], j, d)
            });
        if falls {
            for (n, j, h) in was {
                rock.held[n][j] = h;
            }
            rock.solid[i] = true;
        }
        !falls
    };
    let side = LUMP * LUMP * 2.0 / 3.0;
    let mut taken = vec![false; NN];
    let faces = |rock: &Lumps, taken: &[bool], i: usize| -> f64 {
        let open = Lumps::beside(i).filter(|&j| !rock.solid[j] && taken[j]);
        let open = open.count() as f64;
        (6.0 - 2.0 * open) * side
    };
    let mut left: Vec<usize> = order.into_iter().map(|x| x.1).collect();
    for round in 0..3 {
        for _ in 0..8 {
            let before = left.len();
            left.retain(|&i| {
                if rock.open_beside(i) == 0 || !rock.hangs_together(i) {
                    return true;
                }
                let more = faces(&rock, &taken, i);
                if rock.face + more > d.face || !take(&mut rock, i) {
                    return true;
                }
                rock.face += more;
                taken[i] = true;
                false
            });
            if left.len() == before {
                break;
            }
        }
        if round == 2 {
            break;
        }
        // Strings and spikes that carry nothing.
        for _ in 0..4 {
            let mut any = false;
            for i in 0..NN {
                let (x, y, z) = at(i);
                let edge = x == 0 || y == 0 || z == 0 || x + 1 == NX || y + 1 == NY || z + 1 == NX;
                if edge || !rock.solid[i] || rock.open_beside(i) < 1 || rock.stout(i) {
                    continue;
                }
                if rock.hangs_together(i) && take(&mut rock, i) {
                    rock.face += faces(&rock, &taken, i);
                    taken[i] = true;
                    any = true;
                }
            }
            if !any {
                break;
            }
        }
    }
    // Rock cut off from the rest falls away.
    let mut seen = vec![false; NN];
    let mut todo: Vec<usize> = (0..NX * NX).filter(|&i| rock.solid[i]).collect();
    todo.iter().for_each(|&i| seen[i] = true);
    while let Some(i) = todo.pop() {
        for j in Lumps::beside(i) {
            if rock.solid[j] && !seen[j] {
                seen[j] = true;
                todo.push(j);
            }
        }
    }
    for (s, seen) in rock.solid.iter_mut().zip(seen) {
        *s &= seen;
    }
    rock.held = lines
        .iter()
        .zip(&below)
        .map(|(l, b)| l.iter().zip(b).map(|(s, &b)| rock.hold(s, b, d)).collect())
        .collect();
    rock.unheld = lines
        .iter()
        .zip(&rock.held)
        .map(|(l, h)| {
            (0..h.len())
                .filter(|&i| h[i] == Hold::Gap && !crossed(l, h, i, d))
                .count()
        })
        .sum();
    rock
}
