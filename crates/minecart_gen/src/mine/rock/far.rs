//! The rock of a place as it is drawn, in pieces of two sizes that never change: small ones, the
//! game's own cells, where the cart goes through and where timber or a lamp stands on the rock;
//! cells twice as wide everywhere else, beside the track too. Which a piece gets is settled block
//! by block ([`UNIT`]) when the rock is dug, whatever the eye does later (the user, 2026-12-25:
//! rock that changes in front of them breaks the world; and big pieces make it "bigger and
//! scarier"). Where the two sizes meet the wide cubes are cut as the small ones are, so that
//! there is neither a gap nor a face twice ([`blocks`]).

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use glam::{DVec3, I64Vec3, Vec3};

use super::{Rock, Way, CELL};
use crate::camera::par_rows;
use crate::maths::round3;
use crate::mesh::{
    chunks_touching, BlockClass, ChunkCoord, ChunkMesh, Field, CHUNK_CELLS, SAMPLE_BLOCK_MIN, TETS,
};
use crate::mine::dress::Dress;

/// The side of a chunk, metres.
pub const CHUNK: f64 = CELL * CHUNK_CELLS as f64;
/// The side of the blocks of rock that are given a size each, metres: eight of the finest cells.
const UNIT: f64 = CHUNK / 4.0;
/// No block farther than this from the rails is drawn in small pieces, metres.
const NEAR: f64 = 8.0;
/// The room of a cart that stays in small pieces, from the rails' middle: to the sides, and up.
const ROOM: ([f64; 3], [f64; 3]) = ([-1.3, 0.0, 1.3], [-0.6, 1.0, 2.6]);
/// So near to a spot that is touched a block is small too, metres.
const BESIDE: f64 = 0.5;

/// Blocks of rock ([`UNIT`]), by where they lie in the grid of them.
pub type Blocks = HashSet<[i64; 3]>;

/// The blocks that are drawn in small pieces: what the carts of some lines go through, and what
/// the timber and the lamps along them (`dress` of a line) stand on.
pub fn small_blocks(ways: &[Way], dress: impl Fn(usize) -> Dress + Sync) -> Blocks {
    let of_line = par_rows(ways.len(), |n| {
        let w = &ways[n];
        let mut out = Vec::new();
        for i in 0..=w.len() as usize {
            let f = w.at(i as f64);
            for x in ROOM.0 {
                out.extend(ROOM.1.map(|y| f.pos + f.right * x + f.up * y));
            }
        }
        let dress = dress(n);
        for (_, b) in &dress.beams {
            let k = b.a.distance(b.b).ceil().max(1.0) as usize;
            out.extend((0..=k).map(|i| b.a.lerp(b.b, i as f64 / k as f64)));
        }
        out.extend(dress.lamps.iter().map(|l| l.base));
        for (s, ground) in &dress.cribs {
            let f = w.at(*s);
            out.extend(ground.map(|y| f.pos + f.up * y));
        }
        blocks_of(&out)
    });
    let touched: Blocks = of_line.into_iter().flatten().collect();
    let touched: Vec<[i64; 3]> = touched.into_iter().collect();
    let rails = along_rails(ways);
    let near = par_rows(touched.len(), |i| {
        off_rails(DVec3::from(touched[i].map(|k| k as f64)) * UNIT, &rails) <= NEAR
    });
    let all = touched.into_iter().zip(near);
    all.filter(|b| b.1).map(|b| b.0).collect()
}

/// The blocks that have one of some spots in them or next to them ([`BESIDE`]).
fn blocks_of(spots: &[DVec3]) -> Blocks {
    let mut out = HashSet::new();
    for p in spots {
        let of = |p: DVec3| (p / UNIT).floor().as_i64vec3();
        let (a, b) = (of(*p - DVec3::splat(BESIDE)), of(*p + DVec3::splat(BESIDE)));
        for x in a.x..=b.x {
            for y in a.y..=b.y {
                out.extend((a.z..=b.z).map(|z| [x, y, z]));
            }
        }
    }
    out
}

/// Spots along some lines, 2 m apart.
fn along_rails(ways: &[Way]) -> Vec<DVec3> {
    let spots = |w: &Way| {
        let n = (w.len() / 2.0).ceil() as usize;
        (0..=n)
            .map(|i| w.at((2.0 * i as f64).min(w.len())).pos)
            .collect::<Vec<_>>()
    };
    ways.iter().flat_map(spots).collect()
}

/// How far the nearest rail is from the block that begins at `lo`, metres.
fn off_rails(lo: DVec3, rails: &[DVec3]) -> f64 {
    let off = |p: &DVec3| p.distance_squared(p.clamp(lo, lo + DVec3::splat(UNIT)));
    rails.iter().map(off).fold(f64::INFINITY, f64::min).sqrt()
}

/// A mesh of the chunks from one to another by the one of them its triangles lie in. (One on
/// their border is theirs too, not the next one's: that may be drawn without them.)
fn by_chunk(mesh: &ChunkMesh, (first, last): (I64Vec3, I64Vec3)) -> Vec<(Key, ChunkMesh)> {
    let mut out: BTreeMap<[i64; 3], ChunkMesh> = Default::default();
    for (i, t) in mesh.positions.as_chunks::<3>().0.iter().enumerate() {
        let at = t.map(|v| mesh.origin + Vec3::from(v).as_dvec3());
        let key = ((at[0] + at[1] + at[2]) / 3.0 / CHUNK).floor().as_i64vec3();
        let key = key.clamp(first, last);
        let mid = (key.as_dvec3() + DVec3::splat(0.5)) * CHUNK;
        let to = (out.entry(key.to_array())).or_insert_with(|| ChunkMesh {
            origin: mid,
            ..Default::default()
        });
        to.positions
            .extend(at.map(|p| (p - mid).as_vec3().to_array()));
        to.normals.extend(&mesh.normals[3 * i..3 * i + 3]);
        to.colors.extend(&mesh.colors[3 * i..3 * i + 3]);
    }
    out.into_iter().collect()
}

/// The blocks ([`UNIT`]) of one chunk that are drawn in its size, 0 or 1 (`of` a block: its
/// size), as [`MeshStyle::Lattice`] draws them. Where a wide cube touches a small block it is
/// cut up so that its sides there are the small cubes' own: both sizes then ask the rock at the
/// same spots along the seam, and the two surfaces meet edge to edge.
fn blocks<F: Field>(
    rock: &F,
    coord: ChunkCoord,
    cell: f64,
    level: usize,
    of: &mut impl FnMut([i64; 3]) -> usize,
) -> ChunkMesh {
    let per = (UNIT / cell).round() as i64;
    let count = CHUNK_CELLS as i64 / per;
    let base = [coord.0, coord.1, coord.2].map(|c| c as i64 * CHUNK_CELLS as i64);
    let mut out = ChunkMesh {
        coord: Some(coord),
        origin: coord.origin(cell),
        ..Default::default()
    };
    let mine: Vec<[i64; 3]> = (0..count * count * count)
        .map(|n| [n / (count * count), n / count % count, n % count])
        .filter(|b| of([0, 1, 2].map(|a| base[a].div_euclid(per) + b[a])) == level)
        .collect();
    if mine.is_empty() {
        return out;
    }
    // (A face asks 33 times for its shade, and the faces beside it ask for the same corners: they
    // are remembered, as far about the chunk as a shade reaches. 0: nobody asked.)
    const ABOUT: i64 = 8;
    const WIDE: i64 = CHUNK_CELLS as i64 + 2 * ABOUT;
    let lately: OnceCell<Vec<Cell<u8>>> = OnceCell::new();
    let solid_at = |p: DVec3| {
        let g = round3(p / cell);
        let ask = || rock.density(DVec3::from(g.map(|g| g as f64)) * cell) > 0.0;
        let k = [0, 1, 2].map(|a| g[a] - base[a] + ABOUT);
        if k.iter().any(|k| !(0..WIDE).contains(k)) {
            return ask();
        }
        let lately = lately.get_or_init(|| vec![Cell::new(0); (WIDE * WIDE * WIDE) as usize]);
        let own = &lately[((k[0] * WIDE + k[1]) * WIDE + k[2]) as usize];
        if own.get() == 0 {
            own.set(1 + u8::from(ask()));
        }
        own.get() == 2
    };
    // From the lower corner on, whichever cube asks, so that all cut an edge alike. (Five or so
    // ask for the same, and the rock takes long to say: it is remembered.)
    let known: RefCell<HashMap<[u64; 6], DVec3>> = RefCell::default();
    let cut = |a: DVec3, b: DVec3| {
        let low = (a.z, a.y, a.x) < (b.z, b.y, b.x);
        let (a, b) = if low { (a, b) } else { (b, a) };
        let edge = [a.x, a.y, a.z, b.x, b.y, b.z].map(f64::to_bits);
        let mut known = known.borrow_mut();
        *(known.entry(edge)).or_insert_with(|| a + (b - a) * rock.exact_cut(a, b).unwrap_or(0.5))
    };
    // A face, and a way out of the rock. Along a seam (no way out given: the face's corners say
    // it) the surface follows the small cubes, and so its shade asks the rock at their corners:
    // the nearest wide one is often the rock it lies on.
    let small_at = |p: DVec3| rock.density(p) > 0.0;
    let mut put = |[a, b, c]: [DVec3; 3], toward: DVec3| {
        let normal = (b - a).cross(c - a);
        if normal.length_squared() < 1e-20 {
            return;
        }
        let (t, normal) = if normal.dot(toward) < 0.0 {
            ([a, c, b], -normal.normalize())
        } else {
            ([a, b, c], normal.normalize())
        };
        let asked: &dyn Fn(DVec3) -> bool = if toward == DVec3::ZERO {
            &small_at
        } else {
            &solid_at
        };
        let colour = rock.shade_probed((a + b + c) / 3.0, normal, asked);
        for p in t {
            out.positions.push((p - out.origin).as_vec3().to_array());
            out.normals.push(normal.as_vec3().to_array());
            out.colors.push(colour);
        }
    };
    // One tetrahedron: its corners, and which of them are rock.
    let tet = |at: [DVec3; 4], solid: [bool; 4], put: &mut dyn FnMut([DVec3; 3], DVec3)| {
        let rocky: Vec<DVec3> = (0..4).filter(|&k| solid[k]).map(|k| at[k]).collect();
        let open: Vec<DVec3> = (0..4).filter(|&k| !solid[k]).map(|k| at[k]).collect();
        let mean = |v: &[DVec3]| v.iter().sum::<DVec3>() / v.len() as f64;
        match (&rocky[..], &open[..]) {
            ([s], [a, b, c]) | ([a, b, c], [s]) => {
                let t = [cut(*s, *a), cut(*s, *b), cut(*s, *c)];
                put(t, mean(&open) - mean(&rocky));
            }
            ([s, t], [a, b]) => {
                let q = [cut(*s, *a), cut(*s, *b), cut(*t, *b), cut(*t, *a)];
                put([q[0], q[1], q[2]], mean(&open) - mean(&rocky));
                put([q[0], q[2], q[3]], mean(&open) - mean(&rocky));
            }
            _ => {}
        }
    };
    let spot = |g: [i64; 3]| DVec3::from([0, 1, 2].map(|a| (base[a] + g[a]) as f64)) * cell;
    for b in mine {
        let low = b.map(|b| b * per);
        let (values, settled) =
            corners(rock, |c| spot([0, 1, 2].map(|a| low[a] + c[a])), per, cell);
        // (Beside a small block the spots half-way between them count too.)
        if (settled || level == 0) && values.iter().all(|v| *v == values[0]) {
            continue;
        }
        let n = per + 1;
        let value = |g: [i64; 3]| {
            let c = [0, 1, 2].map(|a| g[a] - low[a]);
            values[((c[0] * n + c[1]) * n + c[2]) as usize]
        };
        for i in 0..per * per * per {
            let c = [i / (per * per), i / per % per, i % per];
            let cube = [0, 1, 2].map(|a| low[a] + c[a]);
            let mut small = [false; 27];
            if level == 1 && c.iter().any(|&c| c == 0 || c == per - 1) {
                for (k, small) in small.iter_mut().enumerate() {
                    let by = beside(k).map(|d| d - 1);
                    let key = [0, 1, 2].map(|a| (base[a] + cube[a] + by[a]).div_euclid(per));
                    *small = of(key) < level;
                }
            }
            if !small.contains(&true) {
                let corner = |k: usize| [0, 1, 2].map(|a| cube[a] + (k as i64 >> a & 1));
                let solid: [bool; 8] = std::array::from_fn(|k| value(corner(k)));
                if solid.contains(&true) && solid.contains(&false) {
                    for t in &TETS {
                        tet(t.map(|k| spot(corner(k))), t.map(|k| solid[k]), &mut put);
                    }
                }
                continue;
            }
            let half = 0.5 * cell;
            let mid = spot(cube) + DVec3::splat(half);
            if rock.classify(mid, half * 3f64.sqrt()) != BlockClass::Mixed {
                continue;
            }
            // The cube's corners and the spots half-way between them.
            let at = |g: [i64; 3]| spot(cube) + DVec3::from(g.map(|g| g as f64)) * half;
            let solid: [bool; 27] = std::array::from_fn(|k| {
                let g = beside(k);
                if g.contains(&1) {
                    rock.density(at(g)) > 0.0
                } else {
                    value([0, 1, 2].map(|a| cube[a] + g[a] / 2))
                }
            });
            if solid.iter().all(|s| *s == solid[0]) {
                continue;
            }
            for ring in rings(&cut_sides(&small), &solid) {
                let ring: Vec<DVec3> = (ring.iter())
                    .map(|[a, b]| cut(at(beside(*a)), at(beside(*b))))
                    .collect();
                let (low, high) = (at([0; 3]), at([2; 3]));
                for t in spanned(&ring, low, high) {
                    put(t, DVec3::ZERO);
                }
            }
        }
    }
    out
}

/// Which corners of a block are rock, `per` cells to a side (`at`: where a corner lies), and
/// whether the rock could tell of all of it without looking at any. Asked by parts of a few cells, most of which the rock knows
/// as a whole.
fn corners<F: Field>(
    rock: &F,
    at: impl Fn([i64; 3]) -> DVec3,
    per: i64,
    cell: f64,
) -> (Vec<bool>, bool) {
    let n = per + 1;
    let part = per.min(SAMPLE_BLOCK_MIN as i64);
    let count = per / part;
    let half = 0.5 * part as f64 * cell;
    let mut out = vec![false; (n * n * n) as usize];
    let mut settled = true;
    for k in 0..count * count * count {
        let from = [k / (count * count), k / count % count, k % count].map(|k| k * part);
        let class = rock.classify(at(from) + DVec3::splat(half), half * 3f64.sqrt());
        settled &= class != BlockClass::Mixed;
        if class == BlockClass::Air {
            continue;
        }
        for x in from[0]..=from[0] + part {
            for y in from[1]..=from[1] + part {
                for z in from[2]..=from[2] + part {
                    let to = &mut out[((x * n + y) * n + z) as usize];
                    *to = *to || class == BlockClass::Solid || rock.density(at([x, y, z])) > 0.0;
                }
            }
        }
    }
    (out, settled)
}

/// The lines along which the rock's surface comes through the sides of a cube ([`cut_sides`]),
/// each closed: the edges it crosses one after the other, by the numbers of their ends. Seen
/// from the open they run against the clock.
fn rings(sides: &[Vec<[i64; 3]>], solid: &[bool; 27]) -> Vec<Vec<[usize; 2]>> {
    let mut on: BTreeMap<[usize; 2], [usize; 2]> = Default::default();
    for side in sides {
        // Where the surface crosses the outline: into the rock, or out of it.
        let k: Vec<usize> = side.iter().map(|g| number(*g)).collect();
        let mut over: Vec<([usize; 2], bool)> = (0..k.len())
            .map(|i| (k[i], k[(i + 1) % k.len()]))
            .filter(|(a, b)| solid[*a] != solid[*b])
            .map(|(a, b)| ([a.min(b), a.max(b)], solid[b]))
            .collect();
        // From where it goes in to where it comes out next; or, if the middle of the side is
        // rock, to where it came out before: then it is the open that is cut off.
        let middle = [0, 1, 2].map(|x| (0..k.len()).map(|i| side[i][x]).sum::<i64>());
        let middle = number(middle.map(|m| m / k.len() as i64));
        if over.len() > 2 && solid[middle] {
            over.reverse();
        }
        let n = over.len();
        for i in (0..n).filter(|&i| over[i].1) {
            on.insert(over[i].0, over[(i + 1) % n].0);
        }
    }
    let mut out = Vec::new();
    while let Some((first, mut next)) = on.pop_first() {
        let mut ring = vec![first];
        while next != first {
            ring.push(next);
            next = on.remove(&next).expect("a ring is closed");
        }
        out.push(ring);
    }
    out
}

/// Faces between the corners of a ring on the sides of a cube, as little of them as can be, so
/// that they lie as flat as the ring does. None lies in a side: the next cube might have it too.
fn spanned(ring: &[DVec3], low: DVec3, high: DVec3) -> Vec<[DVec3; 3]> {
    const NEVER: f64 = 1e3;
    let n = ring.len();
    let cost = |i: usize, j: usize, k: usize| {
        let t = [ring[i], ring[j], ring[k]];
        let area = (t[1] - t[0]).cross(t[2] - t[0]).length();
        let flat = |x: usize, v: f64| t.iter().all(|p| (p[x] - v).abs() < 1e-6);
        let side = (0..3).any(|x| flat(x, low[x]) || flat(x, high[x]));
        area + if side || area < 1e-6 { NEVER } else { 0.0 }
    };
    // The best way to fill the ring from corner i to corner j, and the corner between them.
    let mut best = vec![vec![(0.0, 0); n]; n];
    for wide in 2..n {
        for i in 0..n - wide {
            let j = i + wide;
            best[i][j] = (i + 1..j)
                .map(|k| (best[i][k].0 + best[k][j].0 + cost(i, k, j), k))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .expect("a corner between");
        }
    }
    if n < 3 || best[0][n - 1].0 >= NEVER {
        let mid = ring.iter().sum::<DVec3>() / n as f64;
        return (0..n).map(|i| [ring[i], ring[(i + 1) % n], mid]).collect();
    }
    let (mut out, mut todo) = (Vec::new(), vec![(0, n - 1)]);
    while let Some((i, j)) = todo.pop() {
        if j - i > 1 {
            let k = best[i][j].1;
            out.push([ring[i], ring[k], ring[j]]);
            todo.extend([(i, k), (k, j)]);
        }
    }
    out
}

/// The 27 cubes round a cube and itself, or the 27 spots of its own corners and half-ways, by
/// number: 0, 1 or 2 along each side; the middle is 13.
fn beside(k: usize) -> [i64; 3] {
    [k / 9, k / 3 % 3, k % 3].map(|k| k as i64)
}

fn number(g: [i64; 3]) -> usize {
    (g[0] * 9 + g[1] * 3 + g[2]) as usize
}

/// The sides of a wide cube in pieces: the corners of each as in [`beside`], against the clock
/// as seen from outside. `small`: which of the cubes round it are drawn small. A side to a small
/// one is cut as the four small cubes behind it are; a side between two wide ones is cut as
/// ever, but stays whole, with the middles of its edges among its corners, where a small cube
/// touches one of them: the same from both.
fn cut_sides(small: &[bool; 27]) -> Vec<Vec<[i64; 3]>> {
    let mut out = Vec::new();
    for axis in 0..3 {
        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
        for side in [0, 2] {
            let on = |(a, b): (i64, i64)| {
                let mut g = [0; 3];
                (g[axis], g[u], g[v]) = (side, a, b);
                g
            };
            let mut put = |piece: &[(i64, i64)]| {
                let mut piece: Vec<[i64; 3]> = piece.iter().map(|p| on(*p)).collect();
                if side == 0 {
                    piece.reverse();
                }
                out.push(piece);
            };
            // Each square from its lowest corner to its highest, as in `TETS`.
            let mut square = |a: i64, b: i64, w: i64| {
                put(&[(a, b), (a + w, b), (a + w, b + w)]);
                put(&[(a, b), (a + w, b + w), (a, b + w)]);
            };
            if small[number(on((1, 1)))] {
                for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    square(a, b, 1);
                }
                continue;
            }
            // The middle of an edge is a corner if a small cube touches it.
            let halved = |p: (i64, i64)| {
                let g = on(p);
                (0..27).any(|k| {
                    let c = beside(k);
                    small[k] && (0..3).all(|x| c[x] == 1 || c[x] == g[x])
                })
            };
            let round = [
                (0, 0),
                (1, 0),
                (2, 0),
                (2, 1),
                (2, 2),
                (1, 2),
                (0, 2),
                (0, 1),
            ];
            let piece: Vec<_> = (round.into_iter())
                .filter(|p| (p.0 != 1 && p.1 != 1) || halved(*p))
                .collect();
            if piece.len() == 4 {
                square(0, 0, 2);
            } else {
                put(&piece);
            }
        }
    }
    out
}

/// One chunk of the rock.
pub struct Drawn {
    /// Its middle, from which its positions are.
    pub mid: DVec3,
    pub mesh: ChunkMesh,
}

impl Drawn {
    /// Its faces where they lie in the place, corner by corner.
    pub fn faces(&self) -> impl Iterator<Item = [DVec3; 3]> + '_ {
        let all = self.mesh.positions.as_chunks::<3>().0.iter();
        all.map(|t| t.map(|v| self.mid + Vec3::from(v).as_dvec3()))
    }
}

/// Rock that can be painted by its slope over two cells of any size.
pub trait Painted: Field {
    fn painted(
        &self,
        p: DVec3,
        normal: DVec3,
        solid: &dyn Fn(DVec3) -> bool,
        cell: f64,
    ) -> [f32; 3];
}

impl Painted for Rock {
    fn painted(
        &self,
        p: DVec3,
        normal: DVec3,
        solid: &dyn Fn(DVec3) -> bool,
        cell: f64,
    ) -> [f32; 3] {
        self.colour(p, normal, solid, cell)
    }
}

/// The rock in cells of another size: the same rock, painted by its slope over two of them.
struct In<'a, F>(&'a F, f64);

impl<F: Painted> Field for In<'_, F> {
    fn density(&self, p: DVec3) -> f64 {
        Field::density(self.0, p)
    }
    fn exact_cut(&self, a: DVec3, b: DVec3) -> Option<f64> {
        self.0.exact_cut(a, b)
    }
    fn classify(&self, centre: DVec3, half_diag: f64) -> BlockClass {
        self.0.classify(centre, half_diag)
    }
    fn shade(&self, p: DVec3, normal: DVec3) -> [f32; 3] {
        self.shade_probed(p, normal, &|q| Field::density(self.0, q) > 0.0)
    }
    fn shade_probed(&self, p: DVec3, n: DVec3, solid: &dyn Fn(DVec3) -> bool) -> [f32; 3] {
        self.0.painted(p, n, solid, self.1)
    }
}

impl Rock {
    /// Every chunk of the place that has rock to see, `trim`med. On every core.
    pub fn drawn(&self, trim: impl Fn(&mut ChunkMesh) + Sync) -> Vec<Drawn> {
        let small = small_blocks(&self.ways, |n| {
            Dress::of(self, n, (0.0, self.ways[n].len()))
        });
        drawn(self, self.reach(), &small, trim)
    }

    /// The low and the high corner of all there is to draw.
    pub fn reach(&self) -> (DVec3, DVec3) {
        *self.corners.get_or_init(|| {
            let (mut lo, mut hi) = self.lumps.bounds();
            for s in self.ways.iter().flat_map(|w| w.samples.iter()) {
                lo = lo.min(s.frame.pos - DVec3::splat(6.0));
                hi = hi.max(s.frame.pos + DVec3::splat(6.0));
            }
            (lo, hi)
        })
    }
}

/// A chunk of rock, by where it lies in the grid of them ([`CHUNK`]): the same for every place.
pub type Key = [i64; 3];

/// The chunk a spot lies in.
pub fn chunk_of(p: DVec3) -> Key {
    (p / CHUNK).floor().as_i64vec3().to_array()
}

/// How far about a chunk rock has to be of one place alone for that place to draw it alone,
/// metres: what a face, its colour and the cut of its cubes ask.
const ABOUT: f64 = 4.0;

impl Rock {
    /// The chunks in which this place has a say: all others are solid rock as far as it goes.
    /// Where two places have one in the same chunk, at a door, it has to be drawn of both.
    pub fn touched(&self, small: &Blocks) -> BTreeSet<Key> {
        let (lo, hi) = self.reach();
        let (lo, hi) = ((lo - ABOUT) / UNIT, (hi + ABOUT) / UNIT);
        let (lo, hi) = (lo.floor().as_i64vec3(), hi.floor().as_i64vec3());
        let round = 0.5 * UNIT * 3f64.sqrt() + ABOUT;
        let of = |block: [i64; 3]| block.map(|k| k.div_euclid(4));
        let rows = par_rows((hi.y - lo.y + 1) as usize, |y| {
            let y = lo.y + y as i64;
            let mut out: BTreeSet<Key> = BTreeSet::new();
            for x in lo.x..=hi.x {
                for z in lo.z..=hi.z {
                    let mid = (DVec3::new(x as f64, y as f64, z as f64) + 0.5) * UNIT;
                    if !out.contains(&of([x, y, z]))
                        && self.classify(mid, round) != BlockClass::Solid
                    {
                        out.insert(of([x, y, z]));
                    }
                }
            }
            out
        });
        // (And where it has small blocks, or the chunk beside has one at their side.)
        let beside = small.iter().flat_map(|b| {
            let d = |k: usize| [k % 3, k / 3 % 3, k / 9].map(|v| v as i64 - 1);
            (0..27).map(move |k| of(std::array::from_fn(|i| b[i] + d(k)[i])))
        });
        rows.into_iter().flatten().chain(beside).collect()
    }
}

/// Some chunks of a rock, those that have a face to see, just as [`drawn`] has them.
pub fn drawn_in<F: Painted>(rock: &F, keys: &BTreeSet<Key>, small: &Blocks) -> Vec<Drawn> {
    drawn_by(rock, keys, small, |d| d)
}

/// The same with something made of each chunk at once, and only that kept: the faces of a whole
/// place together are a gigabyte.
pub fn drawn_by<F: Painted, T: Send>(
    rock: &F,
    keys: &BTreeSet<Key>,
    small: &Blocks,
    make: impl Fn(Drawn) -> T + Sync,
) -> Vec<T> {
    // (The grid of the wide cells has eight chunks in one: those are drawn together.)
    let mut wide: BTreeMap<Key, BTreeSet<Key>> = BTreeMap::new();
    for key in keys {
        let of = wide.entry(key.map(|k| k.div_euclid(2))).or_default();
        of.insert(*key);
    }
    let wide: Vec<BTreeSet<Key>> = wide.into_values().collect();
    let some = par_rows(wide.len(), |i| {
        let of = some_drawn(rock, &wide[i], small).into_iter();
        let made = of.map(|d| (chunk_of(d.mid), make(d)));
        made.collect::<Vec<_>>()
    });
    let mut all: Vec<(Key, T)> = some.into_iter().flatten().collect();
    all.sort_by_key(|d| d.0);
    all.into_iter().map(|d| d.1).collect()
}

/// Some chunks that lie together, drawn by one thread.
fn some_drawn<F: Painted>(rock: &F, keys: &BTreeSet<Key>, small: &Blocks) -> Vec<Drawn> {
    let mut todo: HashSet<(usize, ChunkCoord)> = HashSet::new();
    for key in keys {
        let lo = DVec3::from(key.map(|k| k as f64)) * CHUNK;
        for level in 0..2 {
            let cell = CELL * (1 << level) as f64;
            let all = chunks_touching(lo + 0.01, lo + CHUNK - 0.01, cell);
            todo.extend(all.map(|c| (level, c)));
        }
    }
    let mut todo: Vec<_> = todo.into_iter().collect();
    todo.sort_by_key(|(level, c)| (*level, c.0, c.1, c.2));
    let all = todo.into_iter();
    let mut out = joined(all.flat_map(|c| one_drawn(rock, c, small, &|_| {})));
    out.retain(|d| keys.contains(&chunk_of(d.mid)));
    out
}

/// Every chunk of some rock between two corners that has a face to see, `trim`med: the blocks
/// of `small` in small pieces, all others in big ones.
pub fn drawn<F: Painted>(
    rock: &F,
    (lo, hi): (DVec3, DVec3),
    small: &Blocks,
    trim: impl Fn(&mut ChunkMesh) + Sync,
) -> Vec<Drawn> {
    let mut todo = Vec::new();
    for level in 0..2 {
        let cell = CELL * (1 << level) as f64;
        todo.extend(chunks_touching(lo, hi, cell).map(|c| (level, c)));
    }
    drawn_of(rock, todo, small, &trim)
}

fn drawn_of<F: Painted>(
    rock: &F,
    todo: Vec<(usize, ChunkCoord)>,
    small: &Blocks,
    trim: &(impl Fn(&mut ChunkMesh) + Sync),
) -> Vec<Drawn> {
    let all = par_rows(todo.len(), |i| one_drawn(rock, todo[i], small, trim));
    joined(all.into_iter().flatten())
}

/// What one chunk of the grid of a size has, by the chunks its faces lie in.
fn one_drawn<F: Painted>(
    rock: &F,
    (level, coord): (usize, ChunkCoord),
    small: &Blocks,
    trim: &(impl Fn(&mut ChunkMesh) + Sync),
) -> Vec<(Key, ChunkMesh)> {
    let cell = CELL * (1 << level) as f64;
    let mut size = |k: [i64; 3]| usize::from(!small.contains(&k));
    let mut mesh = blocks(&In(rock, cell), coord, cell, level, &mut size);
    trim(&mut mesh);
    let first = I64Vec3::new(coord.0.into(), coord.1.into(), coord.2.into()) * (1 << level);
    by_chunk(&mesh, (first, first + ((1 << level) - 1)))
}

fn joined(all: impl Iterator<Item = (Key, ChunkMesh)>) -> Vec<Drawn> {
    let mut out: BTreeMap<Key, ChunkMesh> = BTreeMap::new();
    for (key, mesh) in all {
        let to = out.entry(key).or_insert_with(|| ChunkMesh {
            origin: mesh.origin,
            ..Default::default()
        });
        to.positions.extend(mesh.positions);
        to.normals.extend(mesh.normals);
        to.colors.extend(mesh.colors);
    }
    let chunk = |mesh: ChunkMesh| Drawn {
        mid: mesh.origin,
        mesh,
    };
    out.into_values().map(chunk).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::rng::mix64;

    /// A lumpy ball of rock, all of it inside the box that is drawn.
    struct Ball;

    impl Field for Ball {
        fn density(&self, p: DVec3) -> f64 {
            let q = (p / CELL).round() * CELL;
            let lumps = (q.x * 0.9).sin() + (q.y * 1.1).sin() + (q.z * 0.7).sin();
            14.0 + 1.5 * lumps - q.length()
        }
        fn shade(&self, _: DVec3, _: DVec3) -> [f32; 3] {
            [0.5; 3]
        }
    }

    impl Painted for Ball {
        fn painted(&self, _: DVec3, _: DVec3, _: &dyn Fn(DVec3) -> bool, _: f64) -> [f32; 3] {
            [0.5; 3]
        }
    }

    /// Every third block by chance, small beside big every way there is.
    fn some_small() -> Blocks {
        let all = (0..1000i64).map(|n| [n / 100 - 5, n / 10 % 10 - 5, n % 10 - 5]);
        let draw = |k: &[i64; 3]| k.iter().fold(11, |h, k| mix64(h ^ *k as u64));
        all.filter(|k| draw(k) % 3 == 0).collect()
    }

    /// Drawn chunk by chunk the rock is the same, corner by corner.
    #[test]
    fn some_chunks_are_drawn_as_in_the_whole() {
        let small = some_small();
        let all = drawn(
            &Ball,
            (DVec3::splat(-30.0), DVec3::splat(30.0)),
            &small,
            |_| {},
        );
        let keys: BTreeSet<Key> = all.iter().map(|d| chunk_of(d.mid)).collect();
        assert!(keys.len() > 4);
        for pick in [0, 1] {
            let some: BTreeSet<Key> = keys.iter().copied().skip(pick).step_by(2).collect();
            let own = drawn_in(&Ball, &some, &small);
            assert_eq!(own.len(), some.len());
            for d in &own {
                let whole = all.iter().find(|w| w.mid == d.mid).unwrap();
                assert_eq!(whole.mesh.positions, d.mesh.positions);
                assert_eq!(whole.mesh.colors, d.mesh.colors);
            }
        }
    }

    /// Where big pieces meet small ones there is neither a hole nor a second face in the same
    /// spot: every edge of a face is the edge of exactly one other, which runs along it the
    /// other way.
    #[test]
    fn two_sizes_meet_edge_to_edge() {
        let box_ = (DVec3::splat(-20.0), DVec3::splat(20.0));
        let drawn = drawn(&Ball, box_, &some_small(), |_| {});
        let mut edges: HashMap<[[i64; 3]; 2], i32> = HashMap::new();
        let (mut big, mut small) = (0, 0);
        for t in drawn.iter().flat_map(Drawn::faces) {
            let longest = (0..3).map(|k| t[k].distance(t[(k + 1) % 3]));
            if longest.fold(0.0, f64::max) > 1.2 {
                big += 1;
            } else {
                small += 1;
            }
            let t = t.map(|p| (p * 1e3).round().as_i64vec3().to_array());
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                *edges.entry([a, b]).or_default() += 1;
                *edges.entry([b, a]).or_default() -= 1;
            }
        }
        assert!(big > 100 && small > 100, "{big} big, {small} small");
        let loose = edges.values().filter(|n| **n != 0).count();
        assert_eq!(loose, 0, "of {} edges", edges.len());
    }
}
