//! What of a place is seen from its rails: looks are sent out every way from where the
//! player's eye goes, through the drawn grid, until they meet rock. What none of them comes
//! by need not be drawn while the cart is there, and a lamp that lights nothing they come by
//! need not burn. Several places may be looked through at once: a look that comes to a door
//! goes on in the rock of the next ([`look`]).

use std::borrow::Borrow;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use glam::DVec3;

use super::dig::{self, NX, NY};
use super::far::CHUNK;
use super::{Plain, Rock, Way, ALONG, CELL};
use crate::camera::par_rows;
use crate::maths::sin_cos;

/// The spots along the rails that are looked from, metres apart, and how many looks from each
/// of the places the eye may be in there.
const APART: f64 = 4.0;
const LOOKS: usize = 8_000;
/// Those places: so far over the rails, and so far to either side as rock leaves room.
const EYE: (f64, f64) = (2.6, 4.0);
/// What is seen from a spot of the rails is what the looks came by from it and from every
/// other spot no more than this much farther from the eye than the nearest, metres.
const ROUND: f64 = 8.0;
/// The same for an eye farther from the rails than was looked from, zoomed out: it sees round
/// more corners, but next to nothing that is not seen from any rails this near.
const WIDE: f64 = 60.0;
/// Where the game's camera follows the cart: so far behind and so far over the rails; and how
/// far from the middle of the picture its sides, and its top and foot, lie at riding speed,
/// degrees.
const CHASE: (f64, f64) = (7.6, 2.8);
const PICTURE: (f64, f64) = (54.0, 38.0);
/// A rider who looks round and zooms out has the eye up to so far from the cart, any way that
/// rock leaves room (the game's `ride_cam::FARTHEST`); and the cart is so far over the rails.
const SWUNG: f64 = 12.0;
const CART: f64 = 0.8;
/// The ways out that are counted: so many round about, at each of these heights (the sine).
const ROUND_ABOUT: usize = 8;
const HEIGHTS: [f64; 3] = [0.0, 0.5, 0.87];
/// The looks a lamp sends out.
const LAMP_LOOKS: usize = 1_500;
/// Rails lie on the rock and timber stands on it: a spot of either is looked at so far over it.
const OVER: f64 = 0.8;
/// What stands there is looked at spot by spot, but not at two nearer to each other than this,
/// metres: along the beams there are many, and looking at every one took most of the time.
const THIN: f64 = 1.0;
/// Big pieces of rock (`far.rs`) do not lie just where small ones do: a look that ends this near
/// to the side of a chunk, metres, sees the chunk beside it too.
const OFF: f64 = 1.6;

/// The lumps of a rock; those of several are numbered one rock after the other.
const EACH: usize = NX * NY * NX;

/// Something of a place that is seen or not.
pub enum Thing {
    /// The rock of a chunk, by its middle.
    Rock(DVec3),
    /// What stands in the open, by spots of it a couple of metres apart.
    Stands(Vec<DVec3>),
    /// A lamp and how far it lights, metres: seen where anything it lights is.
    Lamp(DVec3, f64),
}

/// Which of a list of things are seen from along the rails.
pub struct Sights {
    spots: Vec<Spot>,
    things: usize,
}

/// A spot on the rails.
struct Spot {
    at: DVec3,
    /// The way the rider goes.
    ahead: DVec3,
    /// A bit for every thing.
    seen: Vec<u64>,
}

/// What it costs to draw a thing.
pub struct Cost {
    pub mid: DVec3,
    /// How far it reaches from its middle, metres.
    pub round: f64,
    /// The sizes it is drawn in, finest first: from how far off on, metres, and its triangles.
    pub sizes: Vec<(f64, usize)>,
}

impl Cost {
    /// The triangles that are drawn of it from `off` metres away. One size gives way to the
    /// next over `fade` metres before and after its distance: both are drawn there.
    fn drawn(&self, off: f64, fade: f64) -> usize {
        let mut out = 0;
        for (i, (from, triangles)) in self.sizes.iter().enumerate() {
            let next = self.sizes.get(i + 1);
            if (i == 0 || off >= from - fade) && next.is_none_or(|n| off < n.0 + fade) {
                out += triangles;
            }
        }
        out
    }
}

/// Of the things of [`Sights`]: a bit for each.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen(Vec<u64>);

impl Seen {
    /// Every one of so many things.
    pub fn all(things: usize) -> Self {
        let mut out = Self(vec![0; things.div_ceil(64)]);
        (0..things as u32).for_each(|n| out.add(n));
        out
    }
    fn add(&mut self, thing: u32) {
        self.0[thing as usize / 64] |= 1 << (thing % 64);
    }
    /// What is seen from here is seen too.
    pub fn join(&mut self, more: &Seen) {
        self.0.resize(self.0.len().max(more.0.len()), 0);
        self.0.iter_mut().zip(&more.0).for_each(|(a, b)| *a |= b);
    }
    /// The things in which two of them differ.
    pub fn changed(&self, was: &Seen) -> Vec<usize> {
        let n = self.0.len().max(was.0.len());
        let word = |s: &Seen, i: usize| s.0.get(i).copied().unwrap_or(0);
        let mut out = Vec::new();
        for i in 0..n {
            let mut bits = word(self, i) ^ word(was, i);
            while bits != 0 {
                out.push(64 * i + bits.trailing_zeros() as usize);
                bits &= bits - 1;
            }
        }
        out
    }
    pub fn hide(&mut self, thing: usize) {
        if let Some(w) = self.0.get_mut(thing / 64) {
            *w &= !(1 << (thing % 64));
        }
    }
    pub fn has(&self, thing: usize) -> bool {
        self.0
            .get(thing / 64)
            .is_some_and(|w| w >> (thing % 64) & 1 == 1)
    }
}

/// The lumps that looks came through, and those they ended in.
struct Marks {
    through: Vec<bool>,
    ended: Vec<bool>,
    /// The same as lists.
    lumps: [Vec<usize>; 2],
}

impl Marks {
    fn new(rocks: usize) -> Self {
        let n = rocks * EACH;
        Self {
            through: vec![false; n],
            ended: vec![false; n],
            lumps: Default::default(),
        }
    }
    fn mark(&mut self, lump: usize, end: bool) {
        let (on, k) = if end {
            (&mut self.ended, 1)
        } else {
            (&mut self.through, 0)
        };
        if !std::mem::replace(&mut on[lump], true) {
            self.lumps[k].push(lump);
        }
    }
}

/// `n` ways to look, spread evenly.
fn ways(n: usize) -> Vec<DVec3> {
    // By the golden angle.
    let turn = 2.399_963_229_728_653;
    (0..n)
        .map(|i| {
            let y = 1.0 - 2.0 * (i as f64 + 0.5) / n as f64;
            let r = (1.0 - y * y).sqrt();
            let (sin, cos) = sin_cos(turn * i as f64);
            DVec3::new(r * cos, y, r * sin)
        })
        .collect()
}

fn least(t: [f64; 3]) -> usize {
    match (t[0] < t[1], t[0] < t[2], t[1] < t[2]) {
        (true, true, _) => 0,
        (false, _, true) => 1,
        _ => 2,
    }
}

/// The drawn grid of a rock for many looks: a bit for every corner that is rock, lump by lump,
/// so that a look through a lump reads memory once.
pub struct Grid<'a> {
    rock: &'a Rock,
    /// The box's corner, in cells.
    base: DVec3,
    solid: Vec<u128>,
}

impl<'a> Grid<'a> {
    pub fn of(rock: &'a Rock) -> Self {
        let base = (rock.lumps.o / CELL).floor();
        let low = base.as_i64vec3().to_array();
        let one = |l: usize| match rock.plain[l] {
            Plain::Air => 0,
            Plain::Rock => u128::MAX,
            Plain::Mixed => {
                let (x, y, z) = dig::at(l);
                let from = [x, y, z].map(|k| (k * ALONG) as i64);
                (0..ALONG * ALONG * ALONG).fold(0, |bits, k| {
                    let c = [k % ALONG, k / (ALONG * ALONG), k / ALONG % ALONG];
                    let v = std::array::from_fn(|i| low[i] + from[i] + c[i] as i64);
                    bits | u128::from(rock.corner(v)) << k
                })
            }
        };
        let layers = par_rows(NY, |y| {
            let row = (0..NX * NX).map(|k| one(dig::id(k % NX, y, k / NX)));
            row.collect::<Vec<_>>()
        });
        let mut solid = vec![0; EACH];
        for (y, layer) in layers.into_iter().enumerate() {
            for (k, bits) in layer.into_iter().enumerate() {
                solid[dig::id(k % NX, y, k / NX)] = bits;
            }
        }
        Self { rock, base, solid }
    }

    /// A look from `eye` along `dir`: the two corners, open and rock, between which it ends, if
    /// it does within `reach` metres. `by` is told every lump of the box it comes through, the
    /// last one too.
    fn look(
        &self,
        eye: DVec3,
        dir: DVec3,
        reach: f64,
        by: &mut impl FnMut(usize),
    ) -> Option<[DVec3; 2]> {
        // In cells from the box's corner. Every corner of the grid stands for the cube about it.
        let g = (eye / CELL - self.base + DVec3::splat(0.5)).to_array();
        let d = dir.to_array();
        let ahead = d.map(|d| d > 0.0);
        let step = ahead.map(|a| if a { 1 } else { -1 });
        let each = d.map(|d| 1.0 / d.abs().max(1e-12));
        let along = ALONG as i64;
        let size = self.rock.m.map(|m| m as i64);
        // How far on the look comes out of the cube, or of the lump, that begins at `low`.
        let out = |low: [i64; 3], wide: i64| -> [f64; 3] {
            std::array::from_fn(|i| {
                let side = low[i] + if ahead[i] { wide } else { 0 };
                (side as f64 - g[i]).abs() * each[i]
            })
        };
        let spot = |v: [i64; 3]| (DVec3::from(v.map(|v| v as f64)) + self.base) * CELL;
        let mut v = g.map(|g| g.floor() as i64);
        let mut was = v;
        let mut next = out(v, 1);
        let mut lump = usize::MAX;
        loop {
            if !(0..3).all(|i| v[i] >= 0 && v[i] < size[i]) {
                let at = std::array::from_fn(|i| v[i] + self.base[i] as i64);
                if self.rock.corner(at) {
                    return Some([spot(was), spot(v)]);
                }
                let i = least(next);
                if next[i] * CELL > reach {
                    return None;
                }
                was = v;
                v[i] += step[i];
                next[i] += each[i];
                continue;
            }
            let [x, y, z] = v.map(|v| v as usize / ALONG);
            let l = dig::id(x, y, z);
            if l != lump {
                lump = l;
                by(l);
            }
            let low = [x, y, z].map(|k| (k * ALONG) as i64);
            if self.rock.plain[l] == Plain::Air {
                // Through all of it at a stroke.
                let sides = out(low, along);
                let i = least(sides);
                if sides[i] * CELL > reach {
                    return None;
                }
                was = std::array::from_fn(|k| {
                    let at = (g[k] + d[k] * sides[i]).floor() as i64;
                    at.clamp(low[k], low[k] + along - 1)
                });
                was[i] = if ahead[i] { low[i] + along - 1 } else { low[i] };
                v = was;
                v[i] += step[i];
                next = out(v, 1);
                continue;
            }
            // Cell by cell, until it comes out of the lump.
            let bits = self.solid[l];
            let mut c = [0, 1, 2].map(|i| v[i] - low[i]);
            loop {
                if bits >> ((c[1] * along + c[2]) * along + c[0]) & 1 == 1 {
                    let v = [0, 1, 2].map(|i| low[i] + c[i]);
                    return Some([spot(was), spot(v)]);
                }
                let i = least(next);
                if next[i] * CELL > reach {
                    return None;
                }
                was = [0, 1, 2].map(|i| low[i] + c[i]);
                c[i] += step[i];
                next[i] += each[i];
                if c[i] < 0 || c[i] >= along {
                    v = [0, 1, 2].map(|i| low[i] + c[i]);
                    break;
                }
            }
        }
    }
}

/// A look through the rock of several places as one, which is open wherever one of them is
/// ([`Grid::look`]; the lumps `by` is told are numbered one rock after the other). Their grids
/// are one and the same, so where one rock ends the look, it goes on in another that is open
/// at that very corner.
/// `on`: a rock that is open at the eye ([`open_at`]).
fn look_on(
    rocks: &[Grid],
    (eye, mut on): (DVec3, usize),
    dir: DVec3,
    reach: f64,
    by: &mut impl FnMut(usize),
) -> Option<[DVec3; 2]> {
    let mut gone = 0.0;
    loop {
        let from = eye + dir * gone;
        let end = rocks[on].look(from, dir, reach - gone, &mut |l| by(on * EACH + l))?;
        let Some(next) = open_at(rocks, end[1], Some(on)) else {
            return Some(end);
        };
        // Where the look comes into that corner's cube, and always a little on.
        let near = end[1] - dir.signum() * (0.5 * CELL);
        let into = (0..3)
            .filter(|&i| dir[i].abs() > 1e-9)
            .map(|i| (near[i] - eye[i]) / dir[i])
            .fold(gone, f64::max);
        gone = into + 1e-6;
        if gone > reach {
            return None;
        }
        on = next;
    }
}

/// A look from anywhere ([`look_on`]).
pub fn look(
    rocks: &[Grid],
    eye: DVec3,
    dir: DVec3,
    reach: f64,
    by: &mut impl FnMut(usize),
) -> Option<[DVec3; 2]> {
    let on = open_at(rocks, eye, None).unwrap_or(0);
    look_on(rocks, (eye, on), dir, reach, by)
}

/// A rock that is open at the corner a spot goes by, but for one that is known not to be.
fn open_at(rocks: &[Grid], p: DVec3, but: Option<usize>) -> Option<usize> {
    let v = (p / CELL).round().as_i64vec3().to_array();
    (0..rocks.len()).find(|&n| but != Some(n) && !rocks[n].rock.corner(v))
}

/// The places the eye may be in at a metre of a line: over the rails, and off to the sides.
fn eyes(rocks: &[Grid], way: &Way, s: f64) -> [DVec3; 3] {
    let f = way.at(s);
    let (right, _) = crate::density::level_basis(f.tangent);
    let mid = f.pos + DVec3::Y * EYE.0;
    let from = (mid, open_at(rocks, mid, None).unwrap_or(0));
    let aside = |side: DVec3| {
        let wall = look_on(rocks, from, side, EYE.1 + 1.0, &mut |_| {});
        let room = wall.map_or(EYE.1, |w| w[0].distance(mid) - 1.0);
        mid + side * room.clamp(0.0, EYE.1)
    };
    [mid, aside(right), aside(-right)]
}

/// The chunks that a spot lies in or no more than `off` metres beside.
fn chunks(p: DVec3, off: f64, mut put: impl FnMut([i64; 3])) {
    let of = |p: DVec3| (p / CHUNK).floor().as_i64vec3();
    let (a, b) = (of(p - DVec3::splat(off)), of(p + DVec3::splat(off)));
    for x in a.x..=b.x {
        for y in a.y..=b.y {
            for z in a.z..=b.z {
                put([x, y, z]);
            }
        }
    }
}

/// The chunks that have a thing in them, in a box round all of them.
struct Chunks {
    low: [i64; 3],
    size: [i64; 3],
    things: Vec<Option<u32>>,
}

impl Chunks {
    fn of(all: &BTreeMap<[i64; 3], u32>) -> Self {
        let of = |pick: fn(i64, i64) -> i64| {
            let all = all.keys().copied();
            all.reduce(|a, b| std::array::from_fn(|i| pick(a[i], b[i])))
        };
        let (low, high) = of(i64::min).zip(of(i64::max)).unwrap_or(([0; 3], [-1; 3]));
        let size: [i64; 3] = std::array::from_fn(|i| high[i] - low[i] + 1);
        let mut out = Self {
            low,
            size,
            things: vec![None; size.iter().product::<i64>() as usize],
        };
        for (k, n) in all {
            let i = out.at(*k).expect("in the box round all");
            out.things[i] = Some(*n);
        }
        out
    }
    fn at(&self, k: [i64; 3]) -> Option<usize> {
        let [x, y, z]: [i64; 3] = std::array::from_fn(|i| k[i] - self.low[i]);
        let inside = [x, y, z]
            .iter()
            .zip(self.size)
            .all(|(v, n)| *v >= 0 && *v < n);
        inside.then(|| ((x * self.size[1] + y) * self.size[2] + z) as usize)
    }
}

/// The spots of a thing that are looked at one by one: of those nearer than [`THIN`] to each
/// other the first.
fn looked_at(thing: &Thing) -> Vec<DVec3> {
    let mut out: Vec<DVec3> = Vec::new();
    if let Thing::Stands(spots) = thing {
        for p in spots {
            if out.iter().all(|q| q.distance(*p) >= THIN) {
                out.push(*p);
            }
        }
    }
    out
}

/// How near a spot of the rails everything is that was looked from.
fn reach() -> f64 {
    (EYE.0 * EYE.0 + EYE.1 * EYE.1 + 0.25 * APART * APART).sqrt()
}

/// Where the eye may be when the rider looks round, zoomed out, with the cart at `at`.
fn swung(rocks: &[Grid], at: DVec3) -> Vec<DVec3> {
    let cart = at + DVec3::Y * CART;
    let from = (cart, open_at(rocks, cart, None).unwrap_or(0));
    let ways = HEIGHTS.iter().flat_map(|up| {
        (0..ROUND_ABOUT).map(move |i| {
            let (sin, cos) = sin_cos((360.0 * i as f64 / ROUND_ABOUT as f64).to_radians());
            let flat = (1.0 - up * up).sqrt();
            DVec3::new(flat * cos, *up, flat * sin)
        })
    });
    ways.flat_map(|way| {
        let wall = look_on(rocks, from, way, SWUNG + 1.0, &mut |_| {});
        let room = wall.map_or(SWUNG, |w| w[0].distance(cart) - 0.5);
        [1.0, 0.6].map(|part| cart + way * (part * room.clamp(0.0, SWUNG)))
    })
    .collect()
}

impl Sights {
    /// From an eye farther than this from all rails anything may be seen ([`Sights::from`]).
    pub const REACHES: f64 = SWUNG + CART + APART;

    /// What it holds in memory, bytes.
    pub fn weighs(&self) -> usize {
        let spot = |s: &Spot| std::mem::size_of::<Spot>() + 8 * s.seen.len();
        self.spots.iter().map(spot).sum()
    }

    /// From along the rails of the stretches `from` of the lines `ways_of`, as far as `far`
    /// metres. They lie in one place, or in several with doors into each other.
    pub fn new(
        rocks: &[impl Borrow<Rock> + Sync],
        ways_of: &[Way],
        from: &[(usize, f64, f64)],
        things: &[Thing],
        far: f64,
    ) -> Self {
        let rocks: Vec<&Rock> = rocks.iter().map(|r| r.borrow()).collect();
        let grids: Vec<Grid> = rocks.iter().map(|r| Grid::of(r)).collect();
        let grids = &grids[..];
        // (A spot near a door may lie in the box of both places.)
        let of = &rocks;
        let lumps = |p: DVec3| {
            of.iter().enumerate().filter_map(move |(n, r)| {
                let k = ((p - r.lumps.o) / super::LUMP).floor();
                let inside = k.min_element() >= 0.0 && k.x.max(k.z) < NX as f64 && k.y < NY as f64;
                inside.then(|| n * EACH + dig::id(k.x as usize, k.y as usize, k.z as usize))
            })
        };
        // What there is to see in a lump that a look comes through, in one that it ends in, and
        // in a chunk whose rock it meets.
        let mut stands: HashMap<usize, Vec<u32>> = HashMap::new();
        let mut on_rock: HashMap<usize, Vec<u32>> = HashMap::new();
        let mut in_chunk: BTreeMap<[i64; 3], u32> = BTreeMap::new();
        for (n, t) in things.iter().enumerate() {
            match t {
                Thing::Rock(mid) => chunks(*mid, 0.0, |k| {
                    in_chunk.insert(k, n as u32);
                }),
                Thing::Stands(spots) => {
                    let held: BTreeSet<usize> = spots.iter().flat_map(|p| lumps(*p)).collect();
                    for l in held {
                        stands.entry(l).or_default().push(n as u32);
                    }
                }
                Thing::Lamp(..) => {}
            }
        }
        let in_chunk = Chunks::of(&in_chunk);
        // A lamp lights the rock its own looks end on, and what stands where they go.
        let about = ways(LAMP_LOOKS);
        let lit = par_rows(things.len(), |n| {
            let Thing::Lamp(at, reach) = &things[n] else {
                return [Vec::new(), Vec::new()];
            };
            let mut marks = Marks::new(rocks.len());
            let at = (*at, open_at(grids, *at, None).unwrap_or(0));
            for dir in &about {
                look_through(grids, at, *dir, *reach, &mut marks);
            }
            let [through, ended] = marks.lumps;
            let own: Vec<usize> = lumps(at.0).collect();
            let there = |l: &usize| stands.contains_key(l) || own.contains(l);
            [through.into_iter().filter(there).collect(), ended]
        });
        for (n, [through, ended]) in lit.into_iter().enumerate() {
            for l in through {
                stands.entry(l).or_default().push(n as u32);
            }
            for l in ended {
                on_rock.entry(l).or_default().push(n as u32);
            }
        }

        let mut todo: Vec<(usize, f64)> = Vec::new();
        for &(line, a, b) in from {
            let b = b.min(ways_of[line].len());
            let n = ((b - a) / APART).ceil().max(1.0) as usize;
            todo.extend((0..=n).map(|i| (line, a + (b - a) * i as f64 / n as f64)));
        }
        let round = ways(LOOKS);
        let alone: Vec<Vec<DVec3>> = things.iter().map(looked_at).collect();
        let spots = par_rows(todo.len(), |i| {
            let (line, s) = todo[i];
            let mut seen = Seen(vec![0u64; things.len().div_ceil(64)]);
            let mut marks = Marks::new(rocks.len());
            let mut met = vec![false; in_chunk.things.len()];
            let eyes = eyes(grids, &ways_of[line], s);
            let eyes = eyes.map(|e| (e, open_at(grids, e, None).unwrap_or(0)));
            for eye in &eyes {
                for dir in &round {
                    let Some([a, b]) = look_through(grids, *eye, *dir, far, &mut marks) else {
                        continue;
                    };
                    let mid = 0.5 * (a + b);
                    chunks(mid, OFF, |k| {
                        if let Some(i) = in_chunk.at(k) {
                            met[i] = true;
                        }
                    });
                }
            }
            let met = in_chunk.things.iter().zip(met).filter(|m| m.1);
            met.filter_map(|m| *m.0).for_each(|n| seen.add(n));
            let [through, ended] = &marks.lumps;
            for l in through.iter().chain(ended) {
                stands
                    .get(l)
                    .into_iter()
                    .flatten()
                    .for_each(|n| seen.add(*n));
            }
            for l in ended {
                on_rock
                    .get(l)
                    .into_iter()
                    .flatten()
                    .for_each(|n| seen.add(*n));
            }
            // Far off those looks lie metres apart, and a narrow gap may still show some rails:
            // what stands there is looked at itself.
            for (n, t) in things.iter().enumerate() {
                if seen.has(n) {
                    continue;
                }
                let Thing::Stands(_) = t else { continue };
                let shows = |eye: &(DVec3, usize), p: &DVec3| {
                    let to = *p + DVec3::Y * OVER - eye.0;
                    let off = to.length();
                    let end = |to: DVec3| look_on(grids, *eye, to, off - 1.0, &mut |_| {});
                    off < far && end(to / off).is_none()
                };
                if (eyes.iter()).any(|e| alone[n].iter().any(|p| shows(e, p))) {
                    seen.add(n as u32);
                }
            }
            let f = ways_of[line].at(s);
            Spot {
                at: f.pos,
                ahead: f.tangent,
                seen: seen.0,
            }
        });
        Self {
            spots,
            things: things.len(),
        }
    }

    /// A number over all that is seen from everywhere, to tell whether two are the same.
    pub fn mark(&self) -> u64 {
        let all = self.spots.iter().flat_map(|s| &s.seen);
        all.fold(self.things as u64, |h, v| crate::rng::mix64(h ^ v))
    }

    /// Whether `eye` is as near to the rails as was looked from.
    pub fn covers(&self, eye: DVec3) -> bool {
        self.off(eye) <= reach()
    }

    /// Every one of the things.
    pub fn all(&self) -> Seen {
        Seen::all(self.things)
    }

    /// What is seen from `eye`; none if it is farther out than the rider's camera goes, and
    /// anything may be seen.
    pub fn from(&self, eye: DVec3) -> Option<Seen> {
        let off = self.off(eye);
        let round = if off <= reach() { ROUND } else { WIDE };
        (off <= Self::REACHES).then(|| self.within(eye, round))
    }

    /// What is seen from the spots of the rails no more than `round` metres farther from the
    /// eye than the nearest.
    fn within(&self, eye: DVec3, round: f64) -> Seen {
        let far = |s: &Spot| s.at.distance(eye);
        let near = self.spots.iter().map(far).fold(f64::INFINITY, f64::min);
        let mut out = vec![0u64; self.things.div_ceil(64)];
        for spot in self.spots.iter().filter(|s| far(s) <= near + round) {
            out.iter_mut().zip(&spot.seen).for_each(|(o, s)| *o |= s);
        }
        Seen(out)
    }

    /// Which of the first things (`costs`, in the order they were given in) an eye that looks
    /// along `ahead` has in the picture, and how far off.
    fn in_picture(&self, eye: DVec3, ahead: DVec3, costs: &[Cost], far: f64) -> Vec<(usize, f64)> {
        let right = ahead.cross(DVec3::Y).normalize();
        let up = right.cross(ahead);
        // The way out of each side of the picture.
        let side = |to: DVec3, wide: f64| {
            let (sin, cos) = sin_cos(wide.to_radians());
            to * cos - ahead * sin
        };
        let sides = [
            side(right, PICTURE.0),
            side(-right, PICTURE.0),
            side(up, PICTURE.1),
            side(-up, PICTURE.1),
        ];
        let seen = self.from(eye);
        let there = |n: usize| seen.as_ref().is_none_or(|s| s.has(n));
        let mut out = Vec::new();
        for (n, c) in costs.iter().enumerate().filter(|(n, _)| there(*n)) {
            let to = c.mid - eye;
            let off = to.length();
            if off < far && sides.iter().all(|s| to.dot(*s) < c.round) {
                out.push((n, off));
            }
        }
        out
    }

    /// The most triangles of the first things (`costs`, in the order they were given in) in one
    /// picture, from anywhere along the rails and no farther than `far` metres off: as the
    /// rider looks ahead, and as they look round zoomed out, the eye up to [`SWUNG`] from the
    /// cart and looking back at it. `fade`: see [`Cost::drawn`].
    pub fn most(
        &self,
        rocks: &[impl Borrow<Rock>],
        costs: &[Cost],
        fade: f64,
        far: f64,
    ) -> [usize; 2] {
        let count = |eye: DVec3, ahead: DVec3| -> usize {
            let all = self.in_picture(eye, ahead, costs, far);
            all.iter().map(|(n, off)| costs[*n].drawn(*off, fade)).sum()
        };
        let grids: Vec<Grid> = rocks.iter().map(|r| Grid::of(r.borrow())).collect();
        let all = par_rows(self.spots.len(), |i| {
            let Spot { at, ahead, .. } = self.spots[i];
            let usual = count(at + DVec3::Y * CHASE.1 - ahead * CHASE.0, ahead);
            let cart = at + DVec3::Y * CART;
            let eyes = swung(&grids, at).into_iter();
            let eyes = eyes.filter(|e| e.distance(cart) > 1.0);
            let round = eyes.map(|e| count(e, (cart - e).normalize()));
            [usual, round.max().unwrap_or(0)]
        });
        let most = |k: usize| all.iter().map(|v| v[k]).max().unwrap_or(0);
        [most(0), most(1)]
    }

    /// How far the nearest spot of the rails is.
    fn off(&self, eye: DVec3) -> f64 {
        let near = self.spots.iter().map(|s| s.at.distance_squared(eye));
        near.fold(f64::INFINITY, f64::min).sqrt()
    }
}

/// One look, its lumps marked.
fn look_through(
    rocks: &[Grid],
    eye: (DVec3, usize),
    dir: DVec3,
    reach: f64,
    marks: &mut Marks,
) -> Option<[DVec3; 2]> {
    let mut last = None;
    let end = look_on(rocks, eye, dir, reach, &mut |l| {
        if let Some(l) = last.replace(l) {
            marks.mark(l, false);
        }
    });
    if let Some(l) = last {
        marks.mark(l, end.is_some());
    }
    end
}
