//! Rock that fell on a track (round `obstacles`): a lump of the mine's own rock, different for
//! every seed, cut into the same facets as the walls (the lattice style of [`crate::mesh`]: only
//! whether a grid point is rock counts, every cube is six tetrahedra and the surface cuts their
//! edges in the middle). It has tumbled, so its grid lies at any angle.
//!
//! The user, 2026-12-24: "A boulder, which is randomized based on the seed, and made to look
//! just like the rocks and caves in the game". Loose rocks drawn as boxes were taken out on
//! 2026-12-18 ("square blocks ... they don't fit with the world"); these are the answer to that.
//!
//! Bevy-free (SPEC §14). `scripts/obstacle-sketch.py` drew the first ones the same way.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use glam::{DQuat, DVec3};

use crate::rng::{hash3, mix64};

/// One flat face of a lump: its corners counter-clockwise seen from outside, its outward
/// normal, and how much lighter or darker than its neighbours it is (−1 to 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub p: [DVec3; 3],
    pub normal: DVec3,
    pub tone: f32,
}

/// What a lump is asked to be. Sizes in metres; the lump comes out exactly this large.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spec {
    pub seed: u64,
    /// Across the track, from its lowest point to its highest, and along the track.
    pub across: f64,
    pub tall: f64,
    pub long: f64,
    /// The side of a grid cube. The walls' is [`WALL_CELL`]. A lump too small for it gets
    /// cubes small enough to have a shape ([`CELLS_ACROSS`]).
    pub cell: f64,
    /// How far the grid may be turned from upright, radians. A boulder that tumbled: half a
    /// turn. A slab that came down flat: a few degrees.
    pub tumble: f64,
}

/// The side of the cubes the mine's walls are cut from, metres.
pub const WALL_CELL: f64 = 0.8;
/// A lump's smallest size is at least this many cubes.
pub const CELLS_ACROSS: f64 = 2.6;

/// A lump of rock in its own frame: `x` across from −`across`/2, `y` up from 0 to `tall`, `z`
/// along from −`long`/2. One piece, closed all round.
#[derive(Clone, Debug, PartialEq)]
pub struct Lump {
    pub faces: Vec<Face>,
    pub spec: Spec,
}

pub(crate) fn unit_signed(h: u64) -> f64 {
    (h >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

const PURPOSE: u64 = crate::rng::fnv1a("rocks");

/// −1 to 1 from the seed and a few numbers.
fn jit(seed: u64, key: &[i64]) -> f64 {
    let mut h = hash3(seed, PURPOSE, key.len() as u64);
    for &k in key {
        h = mix64(h ^ (k as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    }
    unit_signed(h)
}

/// Smooth noise in −1 to 1, one value a unit cube.
fn value_noise(seed: u64, p: DVec3) -> f64 {
    let f = p.floor();
    let (i, j, k) = (f.x as i64, f.y as i64, f.z as i64);
    let d = p - f;
    let s = |t: f64| t * t * (3.0 - 2.0 * t);
    let (u, v, w) = (s(d.x), s(d.y), s(d.z));
    let at = |a: i64, b: i64, c: i64| jit(seed, &[i + a, j + b, k + c]);
    let lerp = |a: f64, b: f64, t: f64| a + (b - a) * t;
    lerp(
        lerp(
            lerp(at(0, 0, 0), at(1, 0, 0), u),
            lerp(at(0, 1, 0), at(1, 1, 0), u),
            v,
        ),
        lerp(
            lerp(at(0, 0, 1), at(1, 0, 1), u),
            lerp(at(0, 1, 1), at(1, 1, 1), u),
            v,
        ),
        w,
    )
}

/// How far the surface of a lump is moved in and out, as parts of its radius: by large
/// lumps, by small ones, and from grid point to grid point. Their sum is the most.
const LUMP: [f64; 3] = [0.13, 0.07, 0.05];
const LUMPS: f64 = LUMP[0] + LUMP[1] + LUMP[2];

/// The six tetrahedra of a cube that share its diagonal, as corner numbers (bit 0 is +x, bit
/// 1 +y, bit 2 +z): the split [`crate::mesh`] cuts the walls with.
const TETS: [[usize; 4]; 6] = [
    [0, 1, 3, 7],
    [0, 1, 5, 7],
    [0, 2, 3, 7],
    [0, 2, 6, 7],
    [0, 4, 5, 7],
    [0, 4, 6, 7],
];

/// A box of grid points, each rock or not: from `-n` to `n` on each axis.
struct Grid {
    n: [i64; 3],
    rock: Vec<bool>,
}

impl Grid {
    fn new(n: [i64; 3]) -> Grid {
        let points: i64 = n.iter().map(|n| 2 * n + 1).product();
        Grid {
            n,
            rock: vec![false; points as usize],
        }
    }

    fn index(&self, g: [i64; 3]) -> Option<usize> {
        let n = self.n;
        if g.iter().zip(n).any(|(v, n)| *v < -n || *v > n) {
            return None;
        }
        let (y, z) = (2 * n[1] + 1, 2 * n[2] + 1);
        Some((((g[0] + n[0]) * y + g[1] + n[1]) * z + g[2] + n[2]) as usize)
    }

    fn at(&self, g: [i64; 3]) -> bool {
        self.index(g).is_some_and(|i| self.rock[i])
    }

    /// Only the rock that hangs together with the rock nearest the middle.
    fn one_piece(&self) -> Grid {
        let n = self.n;
        let mut start: Option<([i64; 3], i64)> = None;
        for i in -n[0]..=n[0] {
            for j in -n[1]..=n[1] {
                for k in -n[2]..=n[2] {
                    let d = i * i + j * j + k * k;
                    if self.at([i, j, k]) && start.is_none_or(|(_, best)| d < best) {
                        start = Some(([i, j, k], d));
                    }
                }
            }
        }
        let mut whole = Grid::new(n);
        let mut todo: Vec<[i64; 3]> = start.into_iter().map(|(g, _)| g).collect();
        while let Some(g) = todo.pop() {
            let Some(i) = whole.index(g) else { continue };
            if whole.rock[i] || !self.rock[i] {
                continue;
            }
            whole.rock[i] = true;
            for (axis, step) in [(0, 1), (0, -1), (1, 1), (1, -1), (2, 1), (2, -1)] {
                let mut q = g;
                q[axis] += step;
                todo.push(q);
            }
        }
        whole
    }

    /// The surface, in grid units: three corners and the outward normal of each face.
    fn surface(&self) -> Vec<([DVec3; 3], DVec3)> {
        let n = self.n;
        let mut faces = Vec::new();
        let v = |g: [i64; 3]| DVec3::new(g[0] as f64, g[1] as f64, g[2] as f64);
        // From a cube's first corner to its others, as steps through `rock`.
        let (dz, dy) = (1usize, (2 * n[2] + 1) as usize);
        let dx = dy * (2 * n[1] + 1) as usize;
        for i in -n[0]..n[0] {
            for j in -n[1]..n[1] {
                for k in -n[2]..n[2] {
                    let first = self.index([i, j, k]).expect("in the grid");
                    let ins: [bool; 8] = std::array::from_fn(|b| {
                        self.rock[first + (b & 1) * dx + ((b >> 1) & 1) * dy + (b >> 2) * dz]
                    });
                    if ins.iter().all(|x| *x) || !ins.iter().any(|x| *x) {
                        continue;
                    }
                    let corner: [[i64; 3]; 8] = std::array::from_fn(|b| {
                        [
                            i + (b & 1) as i64,
                            j + ((b >> 1) & 1) as i64,
                            k + ((b >> 2) & 1) as i64,
                        ]
                    });
                    for tet in TETS {
                        // The rock's corners and the air's (no lists: this runs for every
                        // cube of the surface, at every try at the lump's size).
                        let (mut a, mut na) = ([DVec3::ZERO; 4], 0);
                        let (mut o, mut no) = ([DVec3::ZERO; 4], 0);
                        for t in tet {
                            let p = v(corner[t]);
                            if ins[t] {
                                a[na] = p;
                                na += 1;
                            } else {
                                o[no] = p;
                                no += 1;
                            }
                        }
                        let (a, o) = (&a[..na], &o[..no]);
                        if a.is_empty() || o.is_empty() {
                            continue;
                        }
                        let mid = |p: DVec3, q: DVec3| (p + q) * 0.5;
                        let mut ring = [DVec3::ZERO; 4];
                        let ring = if a.len() == 1 || o.len() == 1 {
                            let (one, three) = if a.len() == 1 { (a[0], o) } else { (o[0], a) };
                            for (r, q) in ring.iter_mut().zip(three) {
                                *r = mid(one, *q);
                            }
                            &ring[..3]
                        } else {
                            ring = [
                                mid(a[0], o[0]),
                                mid(a[0], o[1]),
                                mid(a[1], o[1]),
                                mid(a[1], o[0]),
                            ];
                            &ring[..]
                        };
                        let inside = a.iter().sum::<DVec3>() / a.len() as f64;
                        let centre = ring.iter().sum::<DVec3>() / ring.len() as f64;
                        let mut normal = (ring[1] - ring[0]).cross(ring[2] - ring[0]);
                        if normal.dot(inside - centre) > 0.0 {
                            normal = -normal;
                        }
                        let normal = normal.normalize_or_zero();
                        for t in 1..ring.len() - 1 {
                            let mut p = [ring[0], ring[t], ring[t + 1]];
                            if (p[1] - p[0]).cross(p[2] - p[0]).dot(normal) < 0.0 {
                                p.swap(1, 2);
                            }
                            faces.push((p, normal));
                        }
                    }
                }
            }
        }
        faces
    }
}

/// How far the surface is moved at each grid point (the lumps, the dither), kept from one try
/// at a lump's size to the next: only the size differs between them.
#[derive(Default)]
struct Moved {
    n: [i64; 3],
    by: Vec<Option<(f64, f64)>>,
}

impl Moved {
    fn index(n: [i64; 3], g: [i64; 3]) -> usize {
        let (y, z) = (2 * n[1] + 1, 2 * n[2] + 1);
        (((g[0] + n[0]) * y + g[1] + n[1]) * z + g[2] + n[2]) as usize
    }

    /// Room for the points from `-n` to `n`; what is known already is kept.
    fn make_room(&mut self, n: [i64; 3]) {
        if !self.by.is_empty() && n.iter().zip(self.n).all(|(n, have)| *n <= have) {
            return;
        }
        let have = self.n;
        let n: [i64; 3] = std::array::from_fn(|a| n[a].max(have[a]) + 1);
        let mut by = vec![None; n.iter().map(|n| (2 * n + 1) as usize).product()];
        if !self.by.is_empty() {
            for i in -have[0]..=have[0] {
                for j in -have[1]..=have[1] {
                    for k in -have[2]..=have[2] {
                        let g = [i, j, k];
                        by[Self::index(n, g)] = self.by[Self::index(have, g)];
                    }
                }
            }
        }
        (self.n, self.by) = (n, by);
    }

    fn at(&mut self, g: [i64; 3], ask: impl FnOnce() -> (f64, f64)) -> (f64, f64) {
        *self.by[Self::index(self.n, g)].get_or_insert_with(ask)
    }
}

/// The lowest and highest corner of faces.
fn extent(faces: &[([DVec3; 3], DVec3)]) -> (DVec3, DVec3) {
    let mut lo = DVec3::splat(f64::INFINITY);
    let mut hi = DVec3::splat(f64::NEG_INFINITY);
    for (p, _) in faces {
        for q in p {
            lo = lo.min(*q);
            hi = hi.max(*q);
        }
    }
    (lo, hi)
}

impl Spec {
    /// A boulder that tumbled onto a track: `across` wide, `tall` from its lowest point, as
    /// long as wide give or take a fifth, in facets the size of the walls'.
    pub fn boulder(seed: u64, across: f64, tall: f64) -> Spec {
        Spec {
            seed,
            across,
            tall,
            long: across * (1.0 + 0.2 * jit(seed, &[10])),
            cell: WALL_CELL,
            tumble: std::f64::consts::PI,
        }
    }

    /// The side of the cubes it is cut from.
    pub fn cube(&self) -> f64 {
        self.cell
            .min(self.across.min(self.tall).min(self.long) / CELLS_ACROSS)
    }

    pub fn lump(&self) -> Lump {
        let want = DVec3::new(self.across, self.tall, self.long);
        let seed = self.seed;
        let cell = self.cube();
        let axis = DVec3::new(jit(seed, &[1]), jit(seed, &[2]), jit(seed, &[3]));
        let axis = if axis.length() > 1e-6 {
            axis.normalize()
        } else {
            DVec3::Y
        };
        let rot = DQuat::from_axis_angle(axis, self.tumble * jit(seed, &[4]));
        let off = DVec3::new(jit(seed, &[5]), jit(seed, &[6]), jit(seed, &[7])) * (0.5 * cell);
        // A point of the grid, in metres about the lump's middle.
        let place = |g: DVec3| rot * (g * cell + off);
        let mut r = want * 0.5;
        let mut kept: Vec<([DVec3; 3], DVec3)> = Vec::new();
        let mut moved = Moved::default();
        for _ in 0..9 {
            // As far along each axis of the (turned) grid as rock can be, and a point more.
            let n = [DVec3::X, DVec3::Y, DVec3::Z].map(|axis| {
                let far = ((rot * axis) * r).length() * (1.0 + LUMPS) + 0.5 * cell;
                (far / cell).ceil() as i64 + 1
            });
            let mut grid = Grid::new(n);
            moved.make_room(n);
            for i in -n[0]..=n[0] {
                for j in -n[1]..=n[1] {
                    for k in -n[2]..=n[2] {
                        let p = place(DVec3::new(i as f64, j as f64, k as f64));
                        let d = (p / r).length();
                        let at = grid.index([i, j, k]).expect("in the grid");
                        // The lumps and the dither move the surface by a quarter at most:
                        // well inside is rock and well outside is not, without asking.
                        if (d - 1.0).abs() > LUMPS + 1e-9 {
                            grid.rock[at] = d < 1.0;
                            continue;
                        }
                        let (lump, dither) = moved.at([i, j, k], || {
                            let a = 0.8 * self.across;
                            let b = 0.35 * self.across;
                            let lump = LUMP[0]
                                * value_noise(seed, p / a + DVec3::new(0.0, 7.3, 0.0))
                                + LUMP[1]
                                    * value_noise(seed ^ 0x2B, p / b + DVec3::new(0.0, 0.0, 3.1));
                            (lump, LUMP[2] * jit(seed, &[8, i, j, k]))
                        });
                        grid.rock[at] = d < 1.0 + lump + dither;
                    }
                }
            }
            let faces: Vec<([DVec3; 3], DVec3)> = grid
                .one_piece()
                .surface()
                .into_iter()
                .map(|(p, nrm)| (p.map(|q| rot * (q * cell + off)), rot * nrm))
                .collect();
            if faces.is_empty() {
                r *= 1.3;
                continue;
            }
            let (lo, hi) = extent(&faces);
            let got = hi - lo;
            kept = faces;
            if (got - want).abs().cmple(want * 0.06).all() {
                break;
            }
            r *= DVec3::ONE + 0.7 * (want / got - DVec3::ONE);
        }
        // Set it down, and make the last few per cent of its size exact.
        let (lo, hi) = extent(&kept);
        let k = want / (hi - lo).max(DVec3::splat(1e-9));
        let mid = (lo + hi) * 0.5;
        let down =
            |q: DVec3| DVec3::new((q.x - mid.x) * k.x, (q.y - lo.y) * k.y, (q.z - mid.z) * k.z);
        let faces = kept
            .iter()
            .enumerate()
            .map(|(i, (p, _))| {
                let p = p.map(down);
                // The stretch turns a face's normal a little: take it from the corners.
                let normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
                Face {
                    p,
                    normal,
                    tone: jit(seed, &[9, i as i64]) as f32,
                }
            })
            .collect();
        Lump { faces, spec: *self }
    }
}

/// The lumps made last, by what was asked for: the same rocks are asked for again when a cart
/// crashes among them, in the middle of the crash.
static KEPT: Mutex<VecDeque<(Asked, Arc<Lump>)>> = Mutex::new(VecDeque::new());
/// How many are kept. (A fall of rock is up to about twenty.)
const KEEP: usize = 256;

/// What a kept lump was asked to be: its [`Spec`], and what else its maker went by.
type Asked = ([u64; 6], u64);

/// The lump `make` gives for this spec and `more` (whatever else it depends on), made only if it
/// is not among those made last.
pub(crate) fn kept(spec: &Spec, more: u64, make: impl FnOnce() -> Lump) -> Arc<Lump> {
    if let Some(lump) = made(spec, more) {
        return lump;
    }
    // (Not made while the others wait.)
    let lump = Arc::new(make());
    let mut all = held();
    if all.len() >= KEEP {
        all.pop_front();
    }
    all.push_back((asked(spec, more), lump.clone()));
    lump
}

/// The lump of this spec and `more`, if it is among those made last.
pub(crate) fn made(spec: &Spec, more: u64) -> Option<Arc<Lump>> {
    let asked = asked(spec, more);
    let all = held();
    let (_, lump) = all.iter().find(|(k, _)| *k == asked)?;
    Some(lump.clone())
}

fn asked(spec: &Spec, more: u64) -> Asked {
    let sizes = [spec.across, spec.tall, spec.long, spec.cell, spec.tumble].map(f64::to_bits);
    let [a, b, c, d, e] = sizes;
    ([spec.seed, a, b, c, d, e], more)
}

fn held() -> std::sync::MutexGuard<'static, VecDeque<(Asked, Arc<Lump>)>> {
    KEPT.lock().unwrap_or_else(|e| e.into_inner())
}

impl Spec {
    /// [`Self::lump`], kept for the next one who asks.
    pub fn kept_lump(&self) -> Arc<Lump> {
        kept(self, 0, || self.lump())
    }
}

impl Lump {
    /// How far to either side of its middle it reaches at heights from `y0` up (in its own
    /// frame): the lowest and the highest `x` of what is over `y0`.
    pub fn reach_over(&self, y0: f64) -> Option<(f64, f64)> {
        let mut out: Option<(f64, f64)> = None;
        for f in &self.faces {
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let (p, q) = (f.p[a], f.p[b]);
                if p.y.max(q.y) < y0 {
                    continue;
                }
                // The part of this edge that is over `y0`.
                let cut = |p: DVec3, q: DVec3| {
                    if p.y >= y0 {
                        p.x
                    } else {
                        p.x + (q.x - p.x) * (y0 - p.y) / (q.y - p.y)
                    }
                };
                for x in [cut(p, q), cut(q, p)] {
                    out = Some(out.map_or((x, x), |(lo, hi)| (lo.min(x), hi.max(x))));
                }
            }
        }
        out
    }

    /// Its lowest and highest `z` at heights from `y0` up.
    pub fn span_over(&self, y0: f64) -> Option<(f64, f64)> {
        let mut out: Option<(f64, f64)> = None;
        for f in &self.faces {
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let (p, q) = (f.p[a], f.p[b]);
                if p.y.max(q.y) < y0 {
                    continue;
                }
                let cut = |p: DVec3, q: DVec3| {
                    if p.y >= y0 {
                        p.z
                    } else {
                        p.z + (q.z - p.z) * (y0 - p.y) / (q.y - p.y)
                    }
                };
                for z in [cut(p, q), cut(q, p)] {
                    out = Some(out.map_or((z, z), |(lo, hi)| (lo.min(z), hi.max(z))));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::HashMap;

    fn specs() -> Vec<Spec> {
        let mut out = Vec::new();
        for seed in 1..=12u64 {
            out.push(Spec::boulder(seed, 1.5, 1.9));
            out.push(Spec::boulder(seed, 2.1, 2.5));
            out.push(Spec {
                cell: 0.5,
                ..Spec::boulder(seed, 1.8, 2.2)
            });
            // What falls on one rail: small lumps, and a slab that came down flat.
            out.push(Spec {
                seed,
                across: 0.6,
                tall: 0.86,
                long: 0.9,
                cell: 0.3,
                tumble: std::f64::consts::PI,
            });
            out.push(Spec {
                seed,
                across: 1.7,
                tall: 1.16,
                long: 3.2,
                cell: 0.4,
                tumble: 0.16,
            });
        }
        out
    }

    /// A lump is exactly as large as asked, whatever its seed, its size and its grid.
    #[test]
    fn a_lump_has_the_size_it_was_asked_for() {
        for spec in specs() {
            let lump = spec.lump();
            assert!(lump.faces.len() >= 8, "{spec:?}");
            let mut lo = DVec3::splat(f64::INFINITY);
            let mut hi = DVec3::splat(f64::NEG_INFINITY);
            for q in lump.faces.iter().flat_map(|f| f.p) {
                lo = lo.min(q);
                hi = hi.max(q);
            }
            let want_lo = DVec3::new(-spec.across / 2.0, 0.0, -spec.long / 2.0);
            let want_hi = DVec3::new(spec.across / 2.0, spec.tall, spec.long / 2.0);
            assert!((lo - want_lo).abs().max_element() < 1e-9, "{spec:?} {lo}");
            assert!((hi - want_hi).abs().max_element() < 1e-9, "{spec:?} {hi}");
        }
    }

    /// Every edge is shared by exactly two faces that run along it in opposite directions (it
    /// is closed, with no hole and no flap), it is one piece (nothing floats beside it), and
    /// its faces look outward (its volume, summed from them, is positive and of a lump's size).
    #[test]
    fn a_lump_is_one_closed_piece_facing_outward() {
        for spec in specs() {
            let lump = spec.lump();
            let key = |p: DVec3| {
                let q = |v: f64| (v * 1e6).round() as i64;
                [q(p.x), q(p.y), q(p.z)]
            };
            let mut edges: HashMap<([i64; 3], [i64; 3]), i32> = HashMap::new();
            let mut volume = 0.0;
            for f in &lump.faces {
                assert!(
                    (f.p[1] - f.p[0]).cross(f.p[2] - f.p[0]).dot(f.normal) > 0.0,
                    "a face is wound against its normal: {spec:?}"
                );
                volume += f.p[0].dot(f.p[1].cross(f.p[2])) / 6.0;
                for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                    *edges.entry((key(f.p[a]), key(f.p[b]))).or_default() += 1;
                }
            }
            for ((a, b), n) in &edges {
                assert_eq!(*n, 1, "an edge runs twice the same way: {spec:?}");
                assert_eq!(edges.get(&(*b, *a)), Some(&1), "an open edge: {spec:?}");
            }
            let full = spec.across * spec.tall * spec.long;
            // (A ball fills 0.52 of its box; a lump of few cubes with its corners cut, less.)
            assert!(
                volume > 0.12 * full && volume < 0.75 * full,
                "{spec:?} {volume}"
            );
            let tris: Vec<[DVec3; 3]> = lump.faces.iter().map(|f| f.p).collect();
            assert_eq!(pieces(&tris), 1, "more than one piece: {spec:?}");
        }
    }

    /// How many pieces a surface is in: corners reached from one another over shared edges.
    fn pieces(tris: &[[DVec3; 3]]) -> usize {
        let key = |p: DVec3| {
            let q = |v: f64| (v * 1e6).round() as i64;
            [q(p.x), q(p.y), q(p.z)]
        };
        let mut next: HashMap<[i64; 3], Vec<[i64; 3]>> = HashMap::new();
        for t in tris {
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                next.entry(key(t[a])).or_default().push(key(t[b]));
            }
        }
        let mut seen = std::collections::HashSet::new();
        let mut n = 0;
        for start in next.keys() {
            if !seen.insert(*start) {
                continue;
            }
            n += 1;
            let mut todo = vec![*start];
            while let Some(p) = todo.pop() {
                for q in &next[&p] {
                    if seen.insert(*q) {
                        todo.push(*q);
                    }
                }
            }
        }
        n
    }

    /// Rock that does not hang together with the rock in the middle is left out: two lumps
    /// in one grid come out as one, the nearer to the middle.
    #[test]
    fn only_the_piece_in_the_middle_is_kept() {
        let mut grid = Grid::new([5; 3]);
        for g in [[0, 0, 0], [1, 0, 0], [0, 1, 0], [4, 4, 4], [4, 4, 3]] {
            let at = grid.index(g).unwrap();
            grid.rock[at] = true;
        }
        let tris = |g: &Grid| g.surface().into_iter().map(|(p, _)| p).collect::<Vec<_>>();
        assert_eq!(pieces(&tris(&grid)), 2);
        let whole = grid.one_piece();
        assert_eq!(pieces(&tris(&whole)), 1);
        assert!(whole.at([1, 0, 0]) && whole.at([0, 1, 0]) && !whole.at([4, 4, 4]));
    }

    /// How long a lump takes to make (it is made while the game runs): printed, about 2 ms
    /// on its own. The limit is far above that, and the best of three passes counts, because
    /// the other tests run beside this one.
    #[test]
    fn a_lump_is_quick_to_make() {
        let specs = specs();
        let mut best = f64::INFINITY;
        let mut faces = 0;
        for _ in 0..3 {
            let t = std::time::Instant::now();
            faces = specs.iter().map(|s| s.lump().faces.len()).sum::<usize>();
            best = best.min(t.elapsed().as_secs_f64() * 1e3 / specs.len() as f64);
        }
        println!("{} lumps, {faces} faces, {best:.2} ms each", specs.len());
        assert!(best < 20.0, "{best:.2} ms a lump");
    }

    /// A lump asked for again is the one made before; one that differs in anything is not.
    #[test]
    fn a_kept_lump_is_the_one_that_was_asked_for() {
        let spec = Spec::boulder(0x5EED, 1.5, 1.9);
        let first = spec.kept_lump();
        assert_eq!(*first, spec.lump());
        assert!(Arc::ptr_eq(&first, &spec.kept_lump()));
        let taller = Spec { tall: 2.0, ..spec };
        assert_eq!(*taller.kept_lump(), taller.lump());
        let other = kept(&spec, 1, || taller.lump());
        assert_eq!(*other, taller.lump());
        assert_eq!(*spec.kept_lump(), *first);
        // However many are asked for, only the last ones are held.
        for n in 0..KEEP as u64 + 8 {
            kept(&Spec { seed: n, ..spec }, 2, || Lump {
                faces: vec![],
                spec,
            });
        }
        assert!(KEPT.lock().unwrap().len() <= KEEP);
        assert_eq!(*spec.kept_lump(), *first);
    }

    /// The same seed gives the same lump, another seed another one.
    #[test]
    fn a_lump_is_its_seed() {
        let a = Spec::boulder(7, 2.1, 2.5);
        assert_eq!(a.lump(), a.lump());
        assert_ne!(a.lump().faces, Spec::boulder(8, 2.1, 2.5).lump().faces);
    }

    /// What is over a height is found by cutting the faces there, not by their corners.
    #[test]
    fn reach_is_cut_at_the_height_asked() {
        let lump = Spec::boulder(3, 2.1, 2.5).lump();
        let (lo, hi) = lump.reach_over(0.0).unwrap();
        assert!((lo + 1.05).abs() < 1e-9 && (hi - 1.05).abs() < 1e-9);
        let (lo2, hi2) = lump.reach_over(2.2).unwrap();
        assert!(lo2 >= lo && hi2 <= hi && hi2 - lo2 < hi - lo, "{lo2} {hi2}");
        assert!(lump.reach_over(2.6).is_none());
        let (z0, z1) = lump.span_over(0.0).unwrap();
        assert!((z1 - z0 - lump.spec.long).abs() < 1e-9);
    }
}
