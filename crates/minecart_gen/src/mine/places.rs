//! The places of the mine and the doors between them (round `mine-1`, step 1).
//!
//! The rock is divided into irregular blocks, each the rock nearest to a centre drawn from
//! the seed. Two neighbours work out the door between them from the centres round them and
//! nothing else, so any place can be worked out alone and comes out the same: from another
//! window, in another order, on another machine.

use super::highlights::Highlight;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use glam::DVec3;

use crate::maths::{atan2, cos, dir, len2, ln, sin, tan};
use crate::rng::{mix64, Rng};

/// A place's box: east, north, and down from the top of the world.
pub type Id = (i64, i64, i64);

/// How wide a box is, metres.
pub const WIDE: f64 = 220.0;
/// A box is as tall as a track of this length falls at the usual slope of its depth, metres.
const RUN: f64 = 830.0;
/// How far a centre strays from the middle of its box, in boxes: sideways and in height.
const STRAY: (f64, f64) = (0.36, 0.2);
/// The height of a box in the measure "nearest" goes by, so that places are flat.
const TALL: f64 = 198.0;
/// A door lies at least this share of a box's height over the lower place's middle and under
/// the upper one's.
const DOOR_OFF: f64 = 14.0 / 90.0;
/// The first metres behind a door, on both sides, are its own.
pub const STUB: f64 = 30.0;
/// Two tracks closer than this seen from above need height between them, metres.
pub const NEAR: f64 = 4.4;
/// The height two tracks need over one another, metres.
pub const OVER: f64 = 5.5;
/// Lines a place sends down, and lines it makes sure of from above.
const WANTS: (usize, usize) = (3, 1);

/// The usual slope at a depth, degrees (as `roam::grade_at`).
pub fn grade_at(depth: f64) -> f64 {
    4.0 + 0.8 * ln(1.0 + depth.max(0.0) / 28.5)
}

fn key(seed: u64, parts: &[i64]) -> u64 {
    parts.iter().fold(mix64(seed ^ 0x6d69_6e65), |h, &v| {
        mix64(h ^ (v as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
    })
}
pub(super) fn draws(seed: u64, id: Id, purpose: i64) -> Rng {
    Rng::from_key(key(seed, &[id.0, id.1, id.2, purpose]))
}
fn pair_key(seed: u64, hi: Id, lo: Id, purpose: i64) -> u64 {
    key(seed, &[hi.0, hi.1, hi.2, lo.0, lo.1, lo.2, purpose])
}

/// What a place is like: what its lines do in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A big cave full of tangled track.
    Cavern,
    /// A long deep crack: lines along both walls, bridges across.
    Chasm,
    /// A tall round hole two lines wind down.
    Shaft,
    /// Man-made tunnels side by side, no big cave.
    Tunnels,
}

/// A door: a spot, a heading and a slope that two places agree on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Door {
    pub at: DVec3,
    /// Heading in the plane (x, z), radians, from the upper place into the lower.
    pub psi: f64,
    pub upper: Id,
    pub lower: Id,
    /// Its slope, degrees down: the usual one of its depth.
    pub slope: f64,
    /// Through a floor at a grazing angle: its first metres stay close to the wall.
    pub graze: bool,
    /// Through an opening two caves share.
    pub open: bool,
    /// Which of two doors in each other's way gives way: the higher.
    draw: u64,
}

impl Door {
    /// The spot `t` metres along the door's straight, seen from above.
    pub fn along(&self, t: f64) -> DVec3 {
        let d = dir(self.psi);
        self.at + DVec3::new(d[0], -tan(self.slope.to_radians()), d[1]) * t
    }

    /// Whether two doors run into each other within their first metres.
    fn clashes(&self, o: &Door) -> bool {
        let steps = 12;
        let spots = |d: &Door| -> Vec<DVec3> {
            (-steps..=steps)
                .map(|i| d.along(i as f64 * STUB / steps as f64))
                .collect()
        };
        let (a, b) = (spots(self), spots(o));
        a.iter().any(|p| {
            b.iter()
                .any(|q| len2(p.x - q.x, p.z - q.z) < NEAR + 1.2 && (p.y - q.y).abs() < OVER + 0.3)
        })
    }
}

/// A place: its centre and the centres round it.
#[derive(Clone, Debug)]
pub struct Cell {
    pub id: Id,
    pub c: DVec3,
    /// Height of its box, metres.
    pub tall: f64,
    round: Vec<(Id, DVec3)>,
    /// The wall to each of those, in the same order.
    walls: Vec<Wall>,
}

/// The wall between two centres, `a`'s and `b`'s: what of it does not hang on the spot asked
/// about, for a place's lines ask at millions of spots.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wall {
    /// From `a` to `b`, and halfway: x, z and the height "nearest" goes by.
    n: [f64; 3],
    mid: [f64; 3],
}

impl Wall {
    /// How far past the wall `p` lies, `b`'s side positive, in lengths of `n`; and that length
    /// squared. `wp` is `p`'s height as [`Layers::flat`] has it.
    fn past(&self, p: DVec3, (wp, k): (f64, f64)) -> (f64, f64) {
        let (n, m) = (self.n, self.mid);
        let g2 = n[0] * n[0] + n[1] * n[1] + n[2] * k * n[2] * k;
        let f = (p.x - m[0]) * n[0] + (p.z - m[1]) * n[1] + (wp - m[2]) * n[2];
        (f, g2)
    }
    /// How far `p` lies on `a`'s side, metres, and how much the way out through it points down.
    fn off(&self, p: DVec3, wp: (f64, f64)) -> (f64, f64) {
        let (f, g2) = self.past(p, wp);
        let g = g2.sqrt();
        (-f / g, -self.n[2] * wp.1 / g)
    }
}

/// No line asks for more room than this to a wall, with a metre to spare.
const FAR: f64 = 9.0;

/// The walls of a place that come within [`FAR`] of a few spots, and so all that need asking
/// about those.
#[derive(Default)]
pub(super) struct Nearby(Vec<Wall>);

type Doors = Rc<Vec<Door>>;

/// The layers of boxes, by the depth of the top of each: what the walls between places go by.
pub(super) struct Layers(Vec<f64>);

impl Layers {
    fn new() -> Self {
        let mut tops = vec![0.0];
        while tops.len() < 600 {
            let top: f64 = tops[tops.len() - 1];
            tops.push(top + RUN * tan(grade_at(top).to_radians()));
        }
        Self(tops)
    }
    fn at(&self, depth: f64) -> i64 {
        self.0.partition_point(|&t| t <= depth).max(1) as i64 - 1
    }
    fn tall(&self, layer: i64) -> f64 {
        let k = (layer.max(0) as usize).min(self.0.len() - 2);
        self.0[k + 1] - self.0[k]
    }
    /// A height in the measure "nearest" goes by, and how much of it a metre is there.
    fn flat(&self, y: f64) -> (f64, f64) {
        let k = self.at(-y);
        let h = self.tall(k);
        let top = self.0[(k as usize).min(self.0.len() - 2)];
        (-TALL * (k as f64 + (-y - top) / h), TALL / h)
    }
    fn between(&self, a: DVec3, b: DVec3) -> Wall {
        let (wa, wb) = (self.flat(a.y).0, self.flat(b.y).0);
        Wall {
            n: [b.x - a.x, b.z - a.z, wb - wa],
            mid: [0.5 * (a.x + b.x), 0.5 * (a.z + b.z), 0.5 * (wa + wb)],
        }
    }
    /// The room between `p` and the nearest wall of a place, less the rock that is left whole
    /// behind a hollow: 5 m at a side and under a roof, 10 m over a floor.
    pub(super) fn rock_room(&self, cell: &Cell, p: DVec3) -> f64 {
        let wp = self.flat(p.y);
        let walls = cell.walls.iter().map(|w| {
            let (d, down) = w.off(p, wp);
            d - 5.0 - 5.0 * down.max(0.0)
        });
        walls.fold(f64::INFINITY, f64::min)
    }
}

/// The mine's places. Remembers what it has worked out; the answers do not depend on it.
pub struct Places {
    pub seed: u64,
    pub(super) layers: Layers,
    cells: RefCell<HashMap<Id, Rc<Cell>>>,
    doors: RefCell<HashMap<(Id, Id), Option<Door>>>,
    wanted: RefCell<HashMap<Id, Doors>>,
    pub(super) special: RefCell<HashMap<Id, Option<Highlight>>>,
}

impl Places {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            layers: Layers::new(),
            cells: RefCell::default(),
            doors: RefCell::default(),
            wanted: RefCell::default(),
            special: RefCell::default(),
        }
    }

    /// The layer of boxes a depth lies in.
    pub fn layer(&self, depth: f64) -> i64 {
        self.layers.at(depth)
    }
    fn tall(&self, layer: i64) -> f64 {
        self.layers.tall(layer)
    }
    fn centre(&self, id: Id) -> Option<DVec3> {
        if id.2 < 0 {
            return None;
        }
        let mut r = draws(self.seed, id, 1);
        let shift = draws(self.seed, (id.0, id.1, 0), 2).unit();
        let mut stray = |i: i64| (i as f64 + 0.5 + r.range(-STRAY.0, STRAY.0)) * WIDE;
        let (x, z) = (stray(id.0), stray(id.1));
        let u = id.2 as f64 + 0.5 + shift + r.range(-STRAY.1, STRAY.1);
        let k = u.floor();
        let tops = &self.layers.0;
        let y = -(tops[(k as usize).min(tops.len() - 2)] + (u - k) * self.tall(k as i64));
        Some(DVec3::new(x, y, z))
    }

    pub fn cell(&self, id: Id) -> Rc<Cell> {
        if let Some(c) = self.cells.borrow().get(&id) {
            return c.clone();
        }
        let c = self.centre(id).expect("a place under the top of the world");
        let me = self.layers.flat(c.y).0;
        let mut round = Vec::new();
        for i in -2..=2 {
            for j in -2..=2 {
                for k in -4..=4 {
                    let o = (id.0 + i, id.1 + j, id.2 + k);
                    let Some(p) = self.centre(o).filter(|_| o != id) else {
                        continue;
                    };
                    let w = self.layers.flat(p.y).0 - me;
                    let d = ((p.x - c.x) * (p.x - c.x) + (p.z - c.z) * (p.z - c.z) + w * w).sqrt();
                    if d < 2.3 * WIDE {
                        round.push((d, o, p));
                    }
                }
            }
        }
        round.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let cell = Rc::new(Cell {
            id,
            c,
            tall: self.tall(self.layer(-c.y)),
            walls: round
                .iter()
                .map(|&(_, _, p)| self.layers.between(c, p))
                .collect(),
            round: round.into_iter().map(|(_, o, p)| (o, p)).collect(),
        });
        self.cells.borrow_mut().insert(id, cell.clone());
        cell
    }

    /// Finds the walls near the spots of a box from `lo` to `hi`.
    pub(super) fn nearby(&self, cell: &Cell, lo: DVec3, hi: DVec3, out: &mut Nearby) {
        let l = &self.layers;
        let (low, high) = (l.flat(lo.y).0, l.flat(hi.y).0);
        let k = (l.at(-hi.y)..=l.at(-lo.y))
            .map(|i| TALL / l.tall(i))
            .fold(0.0, f64::max);
        out.0.clear();
        out.0.extend(cell.walls.iter().filter(|w| {
            let (n, m) = (w.n, w.mid);
            let most = |lo: f64, hi: f64, i: usize| ((lo - m[i]) * n[i]).max((hi - m[i]) * n[i]);
            // How far past the wall the spot of the box nearest to it may lie.
            let past = most(lo.x, hi.x, 0) + most(lo.z, hi.z, 1) + most(low, high, 2);
            let g2 = n[0] * n[0] + n[1] * n[1] + n[2] * k * n[2] * k;
            past >= 0.0 || past * past <= FAR * FAR * g2
        }));
    }
    /// Whether `p` is more than `least` metres (0 or under) from every wall of its place.
    pub(super) fn inside(&self, near: &Nearby, p: DVec3, least: f64) -> bool {
        let wp = self.layers.flat(p.y);
        near.0.iter().all(|w| w.off(p, wp).0 > least)
    }
    /// The same, less what a line keeps from a wall: 3 m at a side, 8 m of rock over a floor,
    /// 6 m under a roof.
    pub(super) fn room(&self, near: &Nearby, p: DVec3, least: f64) -> bool {
        let wp = self.layers.flat(p.y);
        near.0.iter().all(|w| {
            let (d, down) = w.off(p, wp);
            let keep = 3.0 + if down > 0.0 { 5.0 * down } else { -3.0 * down };
            d - keep > least
        })
    }

    /// The opening two caves may share: its middle, half its width and half its height.
    fn opening(&self, a: &Cell, b: &Cell) -> Option<(DVec3, f64, f64)> {
        let (p, q) = if a.id < b.id { (a, b) } else { (b, a) };
        let mut r = Rng::from_key(pair_key(self.seed, p.id, q.id, 21));
        let (w, h) = (r.range(15.0, 27.0), r.range(11.0, 18.0));
        let apart = len2(a.c.x - b.c.x, a.c.z - b.c.z);
        if (a.c.y - b.c.y).abs() > 0.45 * apart || apart > 260.0 {
            return None;
        }
        let m = 0.5 * (a.c + b.c);
        let clear = |own: &Cell, other: Id| {
            let wp = self.layers.flat(m.y);
            own.round
                .iter()
                .zip(&own.walls)
                .filter(|((o, _), _)| *o != other)
                .all(|(_, wall)| wall.off(m, wp).0 >= w + 4.0)
        };
        (clear(a, b.id) && clear(b, a.id)).then_some((m, w, h))
    }

    /// Whether two places share enough wall for a door, at a height for one: a spot on it 5 m
    /// from every other wall of the upper place. (A door asks for 6 at least, so where there is
    /// no such spot none needs looking for: most neighbours only meet others in between.)
    fn share(&self, up: &Cell, lo: &Cell, (low, high): (f64, f64)) -> bool {
        const ASKED: f64 = 5.0;
        let l = &self.layers;
        // Seen with heights as "nearest" has them every wall is flat. What a metre of height
        // is there differs from layer to layer: the least it is where a door may be.
        let k = (l.at(-high)..=l.at(-low))
            .map(|i| TALL / l.tall(i))
            .fold(f64::INFINITY, f64::min);
        let wall = l.between(up.c, lo.c);
        // A big square of the shared wall, cut down by one wall after the other.
        let n = DVec3::from(wall.n).normalize();
        let a = n.any_orthogonal_vector().normalize();
        let b = n.cross(a);
        let mid = DVec3::from(wall.mid);
        let mut left: Vec<DVec3> = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .into_iter()
            .map(|(u, v)| mid + 2000.0 * (u * a + v * b))
            .collect();
        let mut was = Vec::new();
        // Leaves what lies under 0 of `f`, which is linear.
        let mut cut = |f: &dyn Fn(DVec3) -> f64| {
            std::mem::swap(&mut left, &mut was);
            left.clear();
            for (i, &q) in was.iter().enumerate() {
                let p = was[(i + was.len() - 1) % was.len()];
                let (fp, fq) = (f(p), f(q));
                if (fp <= 0.0) != (fq <= 0.0) {
                    left.push(p + (q - p) * (fp / (fp - fq)));
                }
                if fq <= 0.0 {
                    left.push(q);
                }
            }
            !left.is_empty()
        };
        let (low, high) = (l.flat(low).0 - 1.0, l.flat(high).0 + 1.0);
        cut(&|q| low - q.z)
            && cut(&|q| q.z - high)
            && up
                .round
                .iter()
                .zip(&up.walls)
                .filter(|(o, _)| o.0 != lo.id)
                .all(|(_, w)| {
                    let n = DVec3::from(w.n);
                    let g = (n.x * n.x + n.y * n.y + n.z * k * n.z * k).sqrt();
                    cut(&|q| (q - DVec3::from(w.mid)).dot(n) + ASKED * g)
                })
    }

    /// The one door there may be between two neighbours, whether or not it is used.
    fn door(&self, a: Id, b: Id) -> Option<Door> {
        let (ca, cb) = (self.cell(a), self.cell(b));
        let (up, lo) = if ca.c.y > cb.c.y { (ca, cb) } else { (cb, ca) };
        if let Some(d) = self.doors.borrow().get(&(up.id, lo.id)) {
            return *d;
        }
        let d = self.find_door(&up, &lo);
        self.doors.borrow_mut().insert((up.id, lo.id), d);
        d
    }

    fn find_door(&self, up: &Cell, lo: &Cell) -> Option<Door> {
        let (off_up, off_lo) = (DOOR_OFF * up.tall, DOOR_OFF * lo.tall);
        if up.c.y - lo.c.y < off_up + off_lo {
            return None;
        }
        let heights = (lo.c.y + off_lo, up.c.y - off_up);
        self.share(up, lo, heights)
            .then(|| self.try_doors(up, lo, heights))?
    }

    /// The first good spot for a door out of many, between two heights.
    fn try_doors(&self, up: &Cell, lo: &Cell, (low, high): (f64, f64)) -> Option<Door> {
        let mut r = Rng::from_key(pair_key(self.seed, up.id, lo.id, 3));
        let wall = self.layers.between(up.c, lo.c);
        let off = |p: DVec3| wall.off(p, self.layers.flat(p.y)).0;
        let toward = atan2(lo.c.z - up.c.z, lo.c.x - up.c.x);
        let open = self.opening(up, lo);
        let mid = 0.5 * (up.c + lo.c);
        // Spots to try: in the shared opening, roomy ones in the wall, any, and grazing ones.
        for t in 0..900 {
            let by_open = t < 150;
            let (graze, any) = (t >= 650, t >= 400);
            let p = match (by_open, open) {
                (true, None) => continue,
                (true, Some((m, w, h))) => {
                    let side = dir(toward + std::f64::consts::FRAC_PI_2);
                    let u = r.range(-0.55, 0.55) * w;
                    m + DVec3::new(u * side[0], r.range(-0.35, 0.3) * h, u * side[1])
                }
                _ => {
                    mid + DVec3::new(
                        r.range(-110.0, 110.0),
                        r.range(-0.55, 0.55) * up.tall,
                        r.range(-110.0, 110.0),
                    )
                }
            };
            let psi = toward + r.range(-0.9, 0.9);
            // Along its own heading onto the wall between the two.
            let slope = grade_at(-p.y);
            let d = dir(psi);
            let ahead = DVec3::new(d[0], -tan(slope.to_radians()), d[1]);
            let f0 = off(p);
            let through = f0 - off(p + ahead);
            if through
                < if graze {
                    0.03
                } else if any {
                    0.12
                } else {
                    0.35
                }
            {
                continue;
            }
            let at = p + ahead * (f0 / through);
            if (at - p).length() > 90.0 || off(at).abs() > 0.05 || at.y > high || at.y < low {
                continue;
            }
            let reach = if graze { 60.0 } else { 28.0 };
            let keep = if any { 6.0 } else { 10.0 };
            let roomy = [-1.0, -0.5, 0.0, 0.5, 1.0].into_iter().all(|k| {
                let e = at + ahead * (k * reach);
                let own = if k <= 0.0 { up } else { lo };
                let wp = self.layers.flat(e.y);
                own.round
                    .iter()
                    .zip(&own.walls)
                    .filter(|((o, _), _)| *o != up.id && *o != lo.id)
                    .all(|(_, w)| w.off(e, wp).0 >= keep)
            });
            if roomy {
                return Some(Door {
                    at,
                    psi,
                    upper: up.id,
                    lower: lo.id,
                    slope: grade_at(-at.y),
                    graze,
                    open: by_open,
                    draw: pair_key(self.seed, up.id, lo.id, 4),
                });
            }
        }
        None
    }

    /// The neighbours a place asks for a door by its own draws: `down` or up.
    fn asks(&self, me: &Cell, down: bool, n: usize) -> Vec<Id> {
        let mut v: Vec<(u64, Id)> = Vec::new();
        for &(o, p) in &me.round {
            if (p.y < me.c.y) != down {
                continue;
            }
            let Some(d) = self.door(me.id, o) else {
                continue;
            };
            let k = pair_key(self.seed, d.upper, d.lower, if down { 11 } else { 12 });
            v.push((if d.open { k >> 3 } else { k }, o));
        }
        v.sort_unstable();
        v.into_iter().take(n).map(|x| x.1).collect()
    }

    /// Every door a place or its neighbours ask for, before any gives way.
    fn wanted(&self, id: Id) -> Doors {
        if let Some(d) = self.wanted.borrow().get(&id) {
            return d.clone();
        }
        let me = self.cell(id);
        let mine = [
            self.asks(&me, true, WANTS.0),
            self.asks(&me, false, WANTS.1),
        ]
        .concat();
        let mut v = Vec::new();
        for &(o, p) in &me.round {
            let Some(d) = self.door(id, o) else { continue };
            let n = if p.y < me.c.y { WANTS.1 } else { WANTS.0 };
            if mine.contains(&o) || self.asks(&self.cell(o), p.y > me.c.y, n).contains(&id) {
                v.push(d);
            }
        }
        let v = Rc::new(v);
        self.wanted.borrow_mut().insert(id, v.clone());
        v
    }

    /// The doors of a place. A door gives way to any other its two places want that is in its
    /// way and drew lower, whether or not that one stands: so no place hangs on what is
    /// further off than its neighbours' wishes.
    pub fn doors_of(&self, id: Id) -> Vec<Door> {
        let stands = |d: &Door| {
            [d.upper, d.lower].into_iter().all(|p| {
                self.wanted(p).iter().all(|o| {
                    (o.upper, o.lower) == (d.upper, d.lower) || o.draw > d.draw || !d.clashes(o)
                })
            })
        };
        self.wanted(id).iter().copied().filter(stands).collect()
    }

    fn luck(&self, id: Id) -> u64 {
        key(self.seed, &[id.0, id.1, id.2, 31])
    }
    pub(super) fn beside(&self, id: Id) -> Vec<Id> {
        let v = self.wanted(id);
        v.iter()
            .map(|d| if d.upper == id { d.lower } else { d.upper })
            .collect()
    }
    /// What a place is. Tunnel grounds never lie next to each other: one is a place that drew
    /// lower than every place it has a door to, or, of those with no such neighbour, lower
    /// than every neighbour of the same sort.
    pub fn kind(&self, id: Id) -> Kind {
        let first = |p: Id| self.beside(p).iter().all(|&q| self.luck(p) < self.luck(q));
        let bare = |p: Id| !first(p) && !self.beside(p).iter().any(|&q| first(q));
        let second = |p: Id| {
            bare(p)
                && self
                    .beside(p)
                    .iter()
                    .all(|&q| !bare(q) || self.luck(p) < self.luck(q))
        };
        if first(id) || second(id) {
            return Kind::Tunnels;
        }
        match draws(self.seed, id, 32).below(8) {
            0..=4 => Kind::Cavern,
            5 | 6 => Kind::Chasm,
            _ => Kind::Shaft,
        }
    }

    /// The outline of a place's big cave, until there is rock.
    pub fn heart(&self, cell: &Cell, kind: Kind) -> Heart {
        let mut r = draws(self.seed, cell.id, 33);
        let (a, b, h) = match kind {
            Kind::Cavern => (
                r.range(62.0, 92.0),
                r.range(34.0, 46.0),
                r.range(27.0, 34.0),
            ),
            Kind::Chasm => (
                r.range(82.0, 108.0),
                r.range(16.0, 22.0),
                r.range(36.0, 44.0),
            ),
            Kind::Shaft => (
                r.range(31.0, 37.0),
                r.range(31.0, 37.0),
                r.range(42.0, 48.0),
            ),
            Kind::Tunnels => (
                r.range(80.0, 100.0),
                r.range(40.0, 55.0),
                r.range(24.0, 30.0),
            ),
        };
        Heart {
            c: cell.c,
            a,
            b,
            h: h * cell.tall / 90.0,
            psi: r.range(0.0, std::f64::consts::PI),
        }
    }
}

/// An outline: half its length, width and height, and where its length points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heart {
    pub c: DVec3,
    pub a: f64,
    pub b: f64,
    pub h: f64,
    pub psi: f64,
}

impl Heart {
    /// The spot `u` along its length and `v` across, metres.
    pub fn spot(&self, u: f64, v: f64) -> [f64; 2] {
        let (s, c) = (sin(self.psi), cos(self.psi));
        [self.c.x + u * c - v * s, self.c.z + u * s + v * c]
    }
    pub fn holds(&self, p: DVec3) -> bool {
        let (s, c) = (sin(self.psi), cos(self.psi));
        let (dx, dz) = (p.x - self.c.x, p.z - self.c.z);
        let (u, v) = (
            (dx * c + dz * s) / (self.a + 6.0),
            (dz * c - dx * s) / (self.b + 6.0),
        );
        let w = (p.y - self.c.y) / self.h;
        u * u + v * v + w * w <= 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where no door is looked for, none would be found: every door between two neighbours is
    /// in a wall they share.
    #[test]
    fn no_door_is_missed() {
        let (mut found, mut spared) = (0, 0);
        for (seed, id) in [(3, (1, 1, 3)), (5, (2, 0, 1)), (8, (0, 3, 9))] {
            let places = Places::new(seed);
            let me = places.cell(id);
            for &(o, _) in &me.round {
                let other = places.cell(o);
                let (up, lo) = if me.c.y > other.c.y {
                    (&me, &other)
                } else {
                    (&other, &me)
                };
                let heights = (lo.c.y + DOOR_OFF * lo.tall, up.c.y - DOOR_OFF * up.tall);
                if heights.0 > heights.1 {
                    continue;
                }
                let share = places.share(up, lo, heights);
                if let Some(d) = places.try_doors(up, lo, heights) {
                    assert!(share, "{d:?}");
                    found += 1;
                }
                spared += usize::from(!share);
            }
        }
        println!("{found} doors found, {spared} pairs spared");
        assert!(found > 20 && spared > 60);
    }
}
