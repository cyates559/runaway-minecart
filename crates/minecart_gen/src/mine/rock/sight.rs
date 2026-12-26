//! What of a place is seen from its rails: looks are sent out every way from where the
//! player's eye goes, through the drawn grid, until they meet rock. What none of them comes
//! by need not be drawn while the cart is there, and a lamp that lights nothing they come by
//! need not burn. And how far off the rest may be drawn fine, for the triangles in view to
//! stay within a budget ([`Sights::detail`]). Several places may be looked through at once: a
//! look that comes to a door goes on in the rock of the next ([`look`]).

use std::collections::{BTreeSet, HashMap};
use std::sync::atomic::Ordering;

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
/// Behind the cart the eye is no farther than this from a spot of the rails, metres.
const USUAL: f64 = 3.6;
/// However much there is to see: sizes that change nearer than this would run into each other.
const COARSEST: f64 = 0.4;
/// How many details are tried between the highest and the least.
const STEPS: usize = 40;
/// The looks a lamp sends out.
const LAMP_LOOKS: usize = 1_500;
/// Rails lie on the rock and timber stands on it: a spot of either is looked at so far over it.
const OVER: f64 = 0.8;
/// What stands there is looked at spot by spot, but not at two nearer to each other than this,
/// metres: along the beams there are many, and looking at every one took most of the time.
const THIN: f64 = 1.0;
/// Coarser rock (`far.rs`) does not lie just where the finest does: a look that ends this near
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
    /// Where the eye may be when the rider looks round, zoomed out.
    swung: Vec<DVec3>,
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

/// How much may be drawn at once, and how.
pub struct Budget {
    pub triangles: usize,
    /// The distances of [`Cost::sizes`] are taken times a factor between these, its detail.
    pub detail: (f64, f64),
    /// One size gives way to the next over so many metres before and after the distance: both
    /// are drawn there.
    pub fade: f64,
    /// Nothing is drawn past this, metres.
    pub far: f64,
}

impl Budget {
    /// The triangles that are drawn of a thing from `off` metres away.
    fn drawn(&self, thing: &Cost, off: f64, detail: f64) -> usize {
        let mut out = 0;
        for (i, (from, triangles)) in thing.sizes.iter().enumerate() {
            let next = thing.sizes.get(i + 1);
            let to = next.map_or(self.far, |n| n.0 * detail + self.fade);
            if (i == 0 || off >= from * detail - self.fade) && off < to {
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
    fn add(&mut self, thing: u32) {
        self.0[thing as usize / 64] |= 1 << (thing % 64);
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

impl Rock {
    /// A look from `eye` along `dir` through the drawn grid: the two corners, open and rock,
    /// between which it ends, if it does within `reach` metres. `by` is told every lump of the
    /// box it comes through, the last one too.
    pub fn look(
        &self,
        eye: DVec3,
        dir: DVec3,
        reach: f64,
        by: &mut impl FnMut(usize),
    ) -> Option<[DVec3; 2]> {
        // In cells from the box's corner. Every corner of the grid stands for the cube about it.
        let base = (self.lumps.o / CELL).floor();
        let g = (eye / CELL - base + DVec3::splat(0.5)).to_array();
        let d = dir.to_array();
        let ahead = d.map(|d| d > 0.0);
        let each = d.map(|d| 1.0 / d.abs().max(1e-12));
        let along = ALONG as i64;
        let size = self.m.map(|m| m as i64);
        // How far on the look comes out of the cube, or of the lump, that begins at `low`.
        let out = |low: [i64; 3], wide: i64| -> [f64; 3] {
            std::array::from_fn(|i| {
                let side = low[i] + if ahead[i] { wide } else { 0 };
                (side as f64 - g[i]).abs() * each[i]
            })
        };
        let spot = |v: [i64; 3]| (DVec3::from(v.map(|v| v as f64)) + base) * CELL;
        let mut v = g.map(|g| g.floor() as i64);
        let mut was = v;
        let mut next = out(v, 1);
        let mut lump = usize::MAX;
        loop {
            let rock = if (0..3).all(|i| v[i] >= 0 && v[i] < size[i]) {
                let [x, y, z] = v.map(|v| v as usize);
                let l = dig::id(x / ALONG, y / ALONG, z / ALONG);
                if l != lump {
                    lump = l;
                    by(l);
                }
                if self.plain[l] == Plain::Air {
                    // Through all of it at a stroke.
                    let low = v.map(|v| v - v % along);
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
                    v[i] += if ahead[i] { 1 } else { -1 };
                    next = out(v, 1);
                    continue;
                }
                self.known[(y * self.m[2] + z) * self.m[0] + x].load(Ordering::Relaxed) == 1
            } else {
                self.corner(std::array::from_fn(|i| v[i] + base[i] as i64))
            };
            if rock {
                return Some([spot(was), spot(v)]);
            }
            let i = least(next);
            if next[i] * CELL > reach {
                return None;
            }
            was = v;
            v[i] += if ahead[i] { 1 } else { -1 };
            next[i] += each[i];
        }
    }
}

/// A look through the rock of several places as one, which is open wherever one of them is
/// ([`Rock::look`]; the lumps `by` is told are numbered one rock after the other). Their grids
/// are one and the same, so where one rock ends the look, it goes on in another that is open
/// at that very corner.
pub fn look(
    rocks: &[Rock],
    eye: DVec3,
    dir: DVec3,
    reach: f64,
    by: &mut impl FnMut(usize),
) -> Option<[DVec3; 2]> {
    let open = |p: DVec3| {
        let v = (p / CELL).round().as_i64vec3().to_array();
        rocks.iter().position(|r| !r.corner(v))
    };
    let mut on = open(eye).unwrap_or(0);
    let mut gone = 0.0;
    loop {
        let from = eye + dir * gone;
        let end = rocks[on].look(from, dir, reach - gone, &mut |l| by(on * EACH + l))?;
        let Some(next) = open(end[1]) else {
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

/// The places the eye may be in at a metre of a line: over the rails, and off to the sides.
fn eyes(rocks: &[Rock], way: &Way, s: f64) -> [DVec3; 3] {
    let f = way.at(s);
    let (right, _) = crate::density::level_basis(f.tangent);
    let mid = f.pos + DVec3::Y * EYE.0;
    let aside = |side: DVec3| {
        let wall = look(rocks, mid, side, EYE.1 + 1.0, &mut |_| {});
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
fn swung(rocks: &[Rock], at: DVec3) -> Vec<DVec3> {
    let cart = at + DVec3::Y * CART;
    let ways = HEIGHTS.iter().flat_map(|up| {
        (0..ROUND_ABOUT).map(move |i| {
            let (sin, cos) = sin_cos((360.0 * i as f64 / ROUND_ABOUT as f64).to_radians());
            let flat = (1.0 - up * up).sqrt();
            DVec3::new(flat * cos, *up, flat * sin)
        })
    });
    ways.flat_map(|way| {
        let wall = look(rocks, cart, way, SWUNG + 1.0, &mut |_| {});
        let room = wall.map_or(SWUNG, |w| w[0].distance(cart) - 0.5);
        [1.0, 0.6].map(|part| cart + way * (part * room.clamp(0.0, SWUNG)))
    })
    .collect()
}

impl Sights {
    /// From along the rails of the stretches `from` of the lines `ways_of`, as far as `far`
    /// metres. They lie in one place, or in several with doors into each other.
    pub fn new(
        rocks: &[Rock],
        ways_of: &[Way],
        from: &[(usize, f64, f64)],
        things: &[Thing],
        far: f64,
    ) -> Self {
        // (A spot near a door may lie in the box of both places.)
        let lumps = |p: DVec3| {
            rocks.iter().enumerate().filter_map(move |(n, r)| {
                let k = ((p - r.lumps.o) / super::LUMP).floor();
                let inside = k.min_element() >= 0.0 && k.x.max(k.z) < NX as f64 && k.y < NY as f64;
                inside.then(|| n * EACH + dig::id(k.x as usize, k.y as usize, k.z as usize))
            })
        };
        // What there is to see in a lump that a look comes through, in one that it ends in, and
        // in a chunk whose rock it meets.
        let mut stands: HashMap<usize, Vec<u32>> = HashMap::new();
        let mut on_rock: HashMap<usize, Vec<u32>> = HashMap::new();
        let mut in_chunk: HashMap<[i64; 3], u32> = HashMap::new();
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
        // A lamp lights the rock its own looks end on, and what stands where they go.
        let about = ways(LAMP_LOOKS);
        let lit = par_rows(things.len(), |n| {
            let Thing::Lamp(at, reach) = &things[n] else {
                return [Vec::new(), Vec::new()];
            };
            let mut marks = Marks::new(rocks.len());
            for dir in &about {
                look_through(rocks, *at, *dir, *reach, &mut marks);
            }
            let [through, ended] = marks.lumps;
            let own: Vec<usize> = lumps(*at).collect();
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
            let mut met: BTreeSet<[i64; 3]> = BTreeSet::new();
            let eyes = eyes(rocks, &ways_of[line], s);
            for eye in &eyes {
                for dir in &round {
                    let Some([a, b]) = look_through(rocks, *eye, *dir, far, &mut marks) else {
                        continue;
                    };
                    let mid = 0.5 * (a + b);
                    chunks(mid, OFF, |k| {
                        met.insert(k);
                    });
                }
            }
            for k in &met {
                in_chunk.get(k).iter().for_each(|n| seen.add(**n));
            }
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
                let shows = |eye: &DVec3, p: &DVec3| {
                    let to = *p + DVec3::Y * OVER - *eye;
                    let off = to.length();
                    let end = |to: DVec3| look(rocks, *eye, to, off - 1.0, &mut |_| {});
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
                swung: swung(rocks, f.pos),
                seen: seen.0,
            }
        });
        Self {
            spots,
            things: things.len(),
        }
    }

    /// Whether `eye` is as near to the rails as was looked from.
    pub fn covers(&self, eye: DVec3) -> bool {
        self.off(eye) <= reach()
    }

    /// What is seen from `eye`; none if it is farther out than the rider's camera goes, and
    /// anything may be seen.
    pub fn from(&self, eye: DVec3) -> Option<Seen> {
        let off = self.off(eye);
        let round = if off <= reach() { ROUND } else { WIDE };
        (off <= SWUNG + CART + APART).then(|| self.within(eye, round))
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

    /// Which of the first things (`costs`, in the order they were given in) a rider who looks
    /// ahead has in view at a spot, and how far off.
    fn in_view(&self, spot: &Spot, costs: &[Cost], far: f64) -> Vec<(usize, f64)> {
        let eye = spot.at + DVec3::Y * CHASE.1 - spot.ahead * CHASE.0;
        self.in_picture(eye, spot.ahead, costs, far)
    }

    /// The same for an eye anywhere that looks along `ahead`.
    fn in_picture(&self, eye: DVec3, ahead: DVec3, costs: &[Cost], far: f64) -> Vec<(usize, f64)> {
        self.picture_of(eye, ahead, costs, far, self.from(eye))
    }

    /// The same with what is seen given; `None`: all of it, hidden or not.
    fn picture_of(
        &self,
        eye: DVec3,
        ahead: DVec3,
        costs: &[Cost],
        far: f64,
        seen: Option<Seen>,
    ) -> Vec<(usize, f64)> {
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

    /// The detail of each of the first things (`costs`, in the order they were given in): as
    /// high as the budget lets it be at every spot of the rails that has it in view. So the
    /// rock of a narrow drift stays fine as far as it can be seen, and turns coarse nearer by
    /// in a big cave. And the most triangles that are in view at any spot then.
    pub fn detail(&self, costs: &[Cost], budget: &Budget) -> (Vec<f64>, usize) {
        let (least, most) = budget.detail;
        let views = par_rows(self.spots.len(), |i| {
            let view = self.in_view(&self.spots[i], costs, budget.far);
            let all = |k: f64| -> usize {
                let of = |v: &(usize, f64)| budget.drawn(&costs[v.0], v.1, k);
                view.iter().map(of).sum()
            };
            let mut tried = (0..STEPS).map(|i| most + (least - most) * i as f64 / STEPS as f64);
            let k = tried.find(|k| all(*k) <= budget.triangles);
            (k.unwrap_or(least), view)
        });
        let mut out = vec![most; costs.len()];
        for (k, view) in &views {
            for &(n, off) in view {
                // (What is in its last size whatever the detail has no say.)
                let last = costs[n].sizes.last().map_or(0.0, |s| s.0);
                if off < last * most + budget.fade {
                    out[n] = out[n].min(*k);
                }
            }
        }
        let all = |view: &Vec<(usize, f64)>| -> usize {
            let of = |v: &(usize, f64)| budget.drawn(&costs[v.0], v.1, out[v.0]);
            view.iter().map(of).sum()
        };
        let worst = views.iter().map(|v| all(&v.1)).max().unwrap_or(0);
        (out, worst)
    }

    /// When the rider looks round zoomed out, the eye up to [`SWUNG`] from the cart and looking
    /// back at it: what to take the details times there for the budget to hold (1 or less),
    /// and the most triangles in view then.
    pub fn coarser(&self, costs: &[Cost], detail: &[f64], budget: &Budget) -> (f64, usize) {
        let views = par_rows(self.spots.len(), |i| {
            let spot = &self.spots[i];
            let cart = spot.at + DVec3::Y * CART;
            let eyes = spot.swung.iter().filter(|e| e.distance(cart) > 1.0);
            let view = |e: &DVec3| self.in_picture(*e, (cart - *e).normalize(), costs, budget.far);
            eyes.map(view).collect::<Vec<_>>()
        });
        let views: Vec<_> = views.into_iter().flatten().collect();
        let most = |k: f64| {
            let all = par_rows(views.len(), |i| {
                let of = |v: &(usize, f64)| budget.drawn(&costs[v.0], v.1, detail[v.0] * k);
                views[i].iter().map(of).sum::<usize>()
            });
            all.into_iter().max().unwrap_or(0)
        };
        let mut k = 1.0;
        loop {
            let now = most(k);
            if now <= budget.triangles || k <= COARSEST {
                return (k, now);
            }
            k = (k - 0.02_f64).max(COARSEST);
        }
    }

    /// `detail-cost`: the triangles in view of every kind (`kind` of a thing), from every spot of
    /// the rails looking ahead, or with `swung` looking round zoomed out, all distances times
    /// `k`; with `hide` without what cannot be seen. A row a picture.
    #[allow(clippy::too_many_arguments)]
    pub fn count(
        &self,
        costs: &[Cost],
        detail: &[f64],
        budget: &Budget,
        kind: impl Fn(usize) -> usize + Sync,
        swung: Option<f64>,
        hide: bool,
    ) -> Vec<[usize; 2]> {
        let all = par_rows(self.spots.len(), |i| {
            let spot = &self.spots[i];
            let cart = spot.at + DVec3::Y * CART;
            let eyes: Vec<(DVec3, DVec3)> = match swung {
                None => vec![(
                    spot.at + DVec3::Y * CHASE.1 - spot.ahead * CHASE.0,
                    spot.ahead,
                )],
                Some(_) => (spot.swung.iter().filter(|e| e.distance(cart) > 1.0))
                    .map(|e| (*e, (cart - *e).normalize()))
                    .collect(),
            };
            let k = swung.unwrap_or(1.0);
            let count = |(eye, ahead): (DVec3, DVec3)| {
                let seen = hide.then(|| self.from(eye)).flatten();
                let mut out = [0; 2];
                for (n, off) in self.picture_of(eye, ahead, costs, budget.far, seen) {
                    out[kind(n)] += budget.drawn(&costs[n], off, detail[n] * k);
                }
                out
            };
            eyes.into_iter().map(count).collect::<Vec<_>>()
        });
        all.into_iter().flatten().collect()
    }

    /// How far out the eye is: 0 as far from the rails as it usually is, 1 from where on it is
    /// farther out than was looked from ([`Self::covers`]), and between the two by and by.
    pub fn out(&self, eye: DVec3) -> f64 {
        let t = ((self.off(eye) - USUAL) / (reach() - USUAL)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// How far the nearest spot of the rails is.
    fn off(&self, eye: DVec3) -> f64 {
        let near = self.spots.iter().map(|s| s.at.distance_squared(eye));
        near.fold(f64::INFINITY, f64::min).sqrt()
    }
}

/// One look, its lumps marked.
fn look_through(
    rocks: &[Rock],
    eye: DVec3,
    dir: DVec3,
    reach: f64,
    marks: &mut Marks,
) -> Option<[DVec3; 2]> {
    let mut last = None;
    let end = look(rocks, eye, dir, reach, &mut |l| {
        if let Some(l) = last.replace(l) {
            marks.mark(l, false);
        }
    });
    if let Some(l) = last {
        marks.mark(l, end.is_some());
    }
    end
}
