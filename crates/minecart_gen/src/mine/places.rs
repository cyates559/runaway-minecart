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
}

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
    /// How far `p` lies on `a`'s side of the wall between two centres, metres, and how much
    /// the way out through it points down.
    fn wall(&self, a: DVec3, b: DVec3, p: DVec3) -> (f64, f64) {
        let ((wa, _), (wb, _), (wp, k)) = (self.flat(a.y), self.flat(b.y), self.flat(p.y));
        let n = [b.x - a.x, b.z - a.z, wb - wa];
        let g = (n[0] * n[0] + n[1] * n[1] + n[2] * k * n[2] * k).sqrt();
        let f = (p.x - 0.5 * (a.x + b.x)) * n[0]
            + (p.z - 0.5 * (a.z + b.z)) * n[1]
            + (wp - 0.5 * (wa + wb)) * n[2];
        (-f / g, -n[2] * k / g)
    }
    /// The room between `p` and the nearest wall of a place, less the rock that is left whole
    /// behind a hollow: 5 m at a side and under a roof, 10 m over a floor.
    pub(super) fn rock_room(&self, cell: &Cell, p: DVec3) -> f64 {
        let walls = cell.round.iter().map(|&(_, b)| {
            let (d, down) = self.wall(cell.c, b, p);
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
            round: round.into_iter().map(|(_, o, p)| (o, p)).collect(),
        });
        self.cells.borrow_mut().insert(id, cell.clone());
        cell
    }

    fn wall(&self, a: DVec3, b: DVec3, p: DVec3) -> (f64, f64) {
        self.layers.wall(a, b, p)
    }

    /// The room between `p` and the nearest wall of a place, metres.
    pub fn inside(&self, cell: &Cell, p: DVec3) -> f64 {
        cell.round
            .iter()
            .map(|&(_, b)| self.wall(cell.c, b, p).0)
            .fold(f64::INFINITY, f64::min)
    }
    /// The same, less what a line keeps from a wall: 3 m at a side, 8 m of rock over a floor,
    /// 6 m under a roof.
    pub fn room(&self, cell: &Cell, p: DVec3) -> f64 {
        let mut least = f64::INFINITY;
        for &(_, b) in &cell.round {
            let (d, down) = self.wall(cell.c, b, p);
            let keep = 3.0 + if down > 0.0 { 5.0 * down } else { -3.0 * down };
            least = least.min(d - keep);
        }
        least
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
            own.round
                .iter()
                .filter(|x| x.0 != other)
                .all(|&(_, c)| self.wall(own.c, c, m).0 >= w + 4.0)
        };
        (clear(a, b.id) && clear(b, a.id)).then_some((m, w, h))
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
        let mut r = Rng::from_key(pair_key(self.seed, up.id, lo.id, 3));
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
            let f0 = self.wall(up.c, lo.c, p).0;
            let through = f0 - self.wall(up.c, lo.c, p + ahead).0;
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
            if (at - p).length() > 90.0
                || self.wall(up.c, lo.c, at).0.abs() > 0.05
                || at.y > up.c.y - off_up
                || at.y < lo.c.y + off_lo
            {
                continue;
            }
            let reach = if graze { 60.0 } else { 28.0 };
            let keep = if any { 6.0 } else { 10.0 };
            let roomy = [-1.0, -0.5, 0.0, 0.5, 1.0].into_iter().all(|k| {
                let e = at + ahead * (k * reach);
                let own = if k <= 0.0 { up } else { lo };
                own.round
                    .iter()
                    .filter(|x| x.0 != up.id && x.0 != lo.id)
                    .all(|&(_, c)| self.wall(own.c, c, e).0 >= keep)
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
