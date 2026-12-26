//! The rock of a place as it is drawn: near the eye in the game's own cells, farther off in
//! cells twice and four times as wide, chunk by chunk ([`LEVELS`]). Two chunks of different
//! cells do not meet to the finger: every one of them has a skirt, a strip that goes on from
//! its edge into the rock, so that no light shows between them. It ends where the rock ends:
//! through a thin floor it came out on top and stood across the rails.

use std::collections::HashSet;
use std::sync::RwLock;

use glam::{DVec3, Vec3};

use super::{Rock, CELL};
use crate::camera::par_rows;
use crate::mesh::{
    chunks_touching, mesh_chunk_styled, sample_grid, BlockClass, ChunkCoord, ChunkMesh, Field,
    MeshStyle, CHUNK_CELLS, TETS,
};
use crate::rng::mix64;

/// The side of a chunk, metres.
pub const CHUNK: f64 = CELL * CHUNK_CELLS as f64;
/// The rock is drawn in cells of [`CELL`], of twice that and of four times that; each from
/// this far on, by the distance to the middle of a chunk, times the detail the budget leaves
/// it (`Sights::detail`).
pub const LEVELS: [f64; 3] = [0.0, 32.0, 64.0];

/// How the sizes are given out (`detail-cost`, a measurement: `--rock`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fineness {
    /// By how far off the eye is, every chunk in all of [`LEVELS`]: as on main.
    ByDistance,
    /// Every chunk in the finest cells, always.
    Fine,
    /// Each chunk in one size, settled when it is dug: the finest within the first so many
    /// metres of any rail, twice as wide within the second, four times beyond.
    Dug(f64, f64),
    /// As `Dug(8, all)`, and near the rails so many of a hundred blocks are in the wider cells
    /// too, by chance: none that the cart goes through, or that timber or a lamp stands on.
    Mix(u64),
}

impl Fineness {
    /// `main`, `fine`, `mix:20`, `dug:25` or `dug:25:60`; `+track` behind it: rails and timber in full
    /// however far off they are.
    pub fn choose(v: &str) -> bool {
        let (v, track) = v.strip_suffix("+track").map_or((v, false), |v| (v, true));
        let Some(f) = Self::parse(v) else {
            return false;
        };
        *FINENESS.write().unwrap() = (f, track);
        true
    }

    fn parse(v: &str) -> Option<Self> {
        let mut parts = v.split(':');
        let out = match parts.next()? {
            "main" => Self::ByDistance,
            "fine" => Self::Fine,
            "dug" => {
                let near = parts.next()?.parse().ok()?;
                let mid = parts
                    .next()
                    .map_or(Some(f64::INFINITY), |v| v.parse().ok())?;
                Self::Dug(near, mid)
            }
            "mix" => Self::Mix(parts.next()?.parse().ok()?),
            _ => return None,
        };
        parts.next().is_none().then_some(out)
    }

    /// The one size of a piece of rock `off` metres from the nearest rail.
    fn level(self, off: f64) -> usize {
        match self {
            Self::ByDistance | Self::Fine => 0,
            Self::Dug(near, _) if off <= near => 0,
            Self::Dug(_, mid) if off <= mid => 1,
            Self::Dug(..) => 2,
            Self::Mix(_) => usize::from(off > MIX_NEAR),
        }
    }

    /// The size of one block.
    fn of(self, key: [i64; 3], off: f64, kept: &HashSet<[i64; 3]>) -> usize {
        let Self::Mix(share) = self else {
            return self.level(off);
        };
        let draw = key.iter().fold(11, |h, k| mix64(h ^ *k as u64));
        let wide = draw % 100 < share && !kept.contains(&key);
        usize::from(off > MIX_NEAR || wide)
    }
}

static FINENESS: RwLock<(Fineness, bool)> = RwLock::new((Fineness::ByDistance, false));

pub fn fineness() -> Fineness {
    FINENESS.read().unwrap().0
}

/// Whether rails and timber are drawn in full however far off they are.
pub fn full_track() -> bool {
    FINENESS.read().unwrap().1
}

/// Rock is small this near to the rails in `Mix`, but for the blocks mixed in, metres.
const MIX_NEAR: f64 = 8.0;

/// The blocks that have one of some spots in them or no more than half a metre beside.
pub fn blocks_of(spots: &[DVec3]) -> HashSet<[i64; 3]> {
    let mut out = HashSet::new();
    for p in spots {
        let of = |p: DVec3| (p / UNIT).floor().as_i64vec3();
        let (a, b) = (of(*p - DVec3::splat(0.5)), of(*p + DVec3::splat(0.5)));
        for x in a.x..=b.x {
            for y in a.y..=b.y {
                out.extend((a.z..=b.z).map(|z| [x, y, z]));
            }
        }
    }
    out
}

/// The side of the pieces of rock that are given a size each, metres: eight of the finest cells.
const UNIT: f64 = CHUNK / 4.0;

/// How far the nearest rail is from a box, metres.
fn off_rails(lo: DVec3, side: f64, rails: &[DVec3]) -> f64 {
    let off = |p: &DVec3| p.distance_squared(p.clamp(lo, lo + DVec3::splat(side)));
    rails.iter().map(off).fold(f64::INFINITY, f64::min).sqrt()
}

/// Every chunk with each [`UNIT`] of it in its own size, all of them in the first level.
fn settled<F: Painted>(
    rock: &F,
    how: Fineness,
    (lo, hi): (DVec3, DVec3),
    rails: &[DVec3],
    kept: &HashSet<[i64; 3]>,
    trim: impl Fn(&mut ChunkMesh) + Sync,
) -> Vec<Drawn> {
    let levels = match how {
        Fineness::Dug(_, mid) if mid.is_finite() => 3,
        Fineness::Dug(..) | Fineness::Mix(_) => 2,
        _ => 1,
    };
    let mut todo = Vec::new();
    for level in 0..levels {
        let cell = CELL * (1 << level) as f64;
        todo.extend(chunks_touching(lo, hi, cell).map(|c| (level, c)));
    }
    let all = par_rows(todo.len(), |i| {
        let (level, coord) = todo[i];
        let cell = CELL * (1 << level) as f64;
        let side = cell * CHUNK_CELLS as f64;
        let low = DVec3::new(coord.0 as f64, coord.1 as f64, coord.2 as f64) * side;
        // The rails that have a say here, and whether any of it may be of this size.
        let reach = match how {
            Fineness::Dug(near, mid) => near.max(if mid.is_finite() { mid } else { 0.0 }),
            Fineness::Mix(_) => MIX_NEAR,
            _ => 0.0,
        };
        let near: Vec<DVec3> = (rails.iter().copied())
            .filter(|p| off_rails(low, side, &[*p]) <= reach + 2.0 * UNIT)
            .collect();
        let least = off_rails(low, side, &near);
        let (a, b) = (how.level(least), how.level(least + side * 3f64.sqrt()));
        let mixed = matches!(how, Fineness::Mix(_)) && level == 1;
        if !mixed && !(a..=b).contains(&level) {
            return Vec::new();
        }
        let mut known = std::collections::HashMap::new();
        let mut of = |k: [i64; 3]| {
            *known.entry(k).or_insert_with(|| {
                let low = DVec3::from(k.map(|k| k as f64)) * UNIT;
                how.of(k, off_rails(low, UNIT, &near), kept)
            })
        };
        if levels == 2 {
            let mut mesh = blocks(&In(rock, cell), coord, cell, level, &mut of);
            trim(&mut mesh);
            return by_chunk(&mesh);
        }
        let mut mesh = mesh_chunk_styled(&In(rock, cell), coord, cell, MeshStyle::Lattice);
        trim(&mut mesh);
        parts_of(&mesh, cell, rock, level, &mut of)
    });
    let mut out: std::collections::BTreeMap<[i64; 3], ChunkMesh> = Default::default();
    for (key, mesh) in all.into_iter().flatten() {
        match out.entry(key) {
            std::collections::btree_map::Entry::Vacant(e) => {
                e.insert(mesh);
            }
            std::collections::btree_map::Entry::Occupied(mut e) => {
                let to = e.get_mut();
                to.positions.extend(mesh.positions);
                to.normals.extend(mesh.normals);
                to.colors.extend(mesh.colors);
            }
        }
    }
    let chunk = |(_, mesh): (_, ChunkMesh)| Drawn {
        mid: mesh.origin,
        levels: [mesh, Default::default(), Default::default()],
    };
    out.into_iter().map(chunk).collect()
}

/// A mesh by the chunks of [`CHUNK`] metres its triangles lie in.
fn by_chunk(mesh: &ChunkMesh) -> Vec<([i64; 3], ChunkMesh)> {
    let mut out: std::collections::BTreeMap<[i64; 3], ChunkMesh> = Default::default();
    for (i, t) in mesh.positions.as_chunks::<3>().0.iter().enumerate() {
        let at = t.map(|v| mesh.origin + Vec3::from(v).as_dvec3());
        let key = ((at[0] + at[1] + at[2]) / 3.0 / CHUNK).floor();
        let mid = (key + DVec3::splat(0.5)) * CHUNK;
        let to = (out.entry(key.as_i64vec3().to_array())).or_insert_with(|| ChunkMesh {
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
    let (values, _) = sample_grid(rock, base, cell, true);
    let n = CHUNK_CELLS + 1;
    let value = |g: [i64; 3]| values[(g[0] as usize * n + g[1] as usize) * n + g[2] as usize] > 0.0;
    let solid_at = |p: DVec3| -> bool {
        let g = (p / cell).round();
        let q = g.as_i64vec3().to_array();
        let q = [0, 1, 2].map(|a| q[a] - base[a]);
        if q.iter().all(|q| (0..=CHUNK_CELLS as i64).contains(q)) {
            value(q)
        } else {
            rock.density(g * cell) > 0.0
        }
    };
    // From the lower corner on, whichever cube asks, so that all cut an edge alike.
    let cut = |a: DVec3, b: DVec3| {
        let low = (a.z, a.y, a.x) < (b.z, b.y, b.x);
        let (a, b) = if low { (a, b) } else { (b, a) };
        a + (b - a) * rock.exact_cut(a, b).unwrap_or(0.5)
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
    for b in mine {
        for i in 0..per * per * per {
            let c = [i / (per * per), i / per % per, i % per];
            let cube = [0, 1, 2].map(|a| b[a] * per + c[a]);
            let spot = |g: [i64; 3]| DVec3::from([0, 1, 2].map(|a| (base[a] + g[a]) as f64)) * cell;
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

/// The lines along which the rock's surface comes through the sides of a cube ([`cut_sides`]),
/// each closed: the edges it crosses one after the other, by the numbers of their ends. Seen
/// from the open they run against the clock.
fn rings(sides: &[Vec<[i64; 3]>], solid: &[bool; 27]) -> Vec<Vec<[usize; 2]>> {
    let mut on: std::collections::BTreeMap<[usize; 2], [usize; 2]> = Default::default();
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

/// Of a mesh the pieces that are drawn in its size, by the chunk they lie in, with a skirt only
/// where a piece of another size is next to them.
fn parts_of(
    mesh: &ChunkMesh,
    cell: f64,
    rock: &impl Field,
    level: usize,
    of: &mut impl FnMut([i64; 3]) -> usize,
) -> Vec<([i64; 3], ChunkMesh)> {
    let mut out: std::collections::BTreeMap<[i64; 3], ChunkMesh> = Default::default();
    for (i, t) in mesh.positions.as_chunks::<3>().0.iter().enumerate() {
        let at = t.map(|v| mesh.origin + Vec3::from(v).as_dvec3());
        let unit = ((at[0] + at[1] + at[2]) / 3.0 / UNIT).floor();
        let key = [unit.x as i64, unit.y as i64, unit.z as i64];
        if of(key) != level {
            continue;
        }
        let chunk = key.map(|k| k.div_euclid(4));
        let mid = (DVec3::from(chunk.map(|k| k as f64)) + DVec3::splat(0.5)) * CHUNK;
        let to = out.entry(chunk).or_insert_with(|| ChunkMesh {
            origin: mid,
            ..Default::default()
        });
        let n = Vec3::from(mesh.normals[3 * i]);
        let colour = mesh.colors[3 * i];
        let mut put = |t: [DVec3; 3]| {
            for p in t {
                to.positions.push((p - mid).as_vec3().to_array());
                to.normals.push(n.to_array());
                to.colors.push(colour);
            }
        };
        put(at);
        let down = -n.as_dvec3();
        for k in 0..3 {
            let (a, b) = (at[k], at[(k + 1) % 3]);
            for axis in 0..3 {
                for (plane, step) in [(key[axis], -1), (key[axis] + 1, 1)] {
                    let x = plane as f64 * UNIT;
                    if (a[axis] - x).abs() > 1e-3 || (b[axis] - x).abs() > 1e-3 {
                        continue;
                    }
                    let mut beside = key;
                    beside[axis] += step;
                    if of(beside) == level {
                        continue;
                    }
                    let mut way = DVec3::ZERO;
                    way[axis] = step as f64;
                    let deep = [a, (a + b) * 0.5, b]
                        .map(|p| in_rock(rock, p, down, cell))
                        .into_iter()
                        .fold(f64::INFINITY, f64::min);
                    let (c, d) = (b + down * deep, a + down * deep);
                    if (b - a).cross(c - a).dot(way) >= 0.0 {
                        put([a, b, c]);
                        put([a, c, d]);
                    } else {
                        put([a, c, b]);
                        put([a, d, c]);
                    }
                }
            }
        }
    }
    out.into_iter().collect()
}

/// Spots along some lines, 2 m apart.
pub fn along_rails(ways: &[super::Way]) -> Vec<DVec3> {
    let spots = |w: &super::Way| {
        let n = (w.len() / 2.0).ceil() as usize;
        (0..=n)
            .map(|i| w.at((2.0 * i as f64).min(w.len())).pos)
            .collect::<Vec<_>>()
    };
    ways.iter().flat_map(spots).collect()
}

/// One chunk of the rock, in every level (or in the one that [`fineness`] gives it).
pub struct Drawn {
    /// Its middle.
    pub mid: DVec3,
    /// Positions are from [`Self::mid`].
    pub levels: [ChunkMesh; LEVELS.len()],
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
        let rails = along_rails(&self.ways);
        drawn(self, self.reach(), &rails, &HashSet::new(), trim)
    }

    /// The low and the high corner of all there is to draw.
    pub fn reach(&self) -> (DVec3, DVec3) {
        let (mut lo, mut hi) = self.lumps.bounds();
        for s in self.ways.iter().flat_map(|w| &w.samples) {
            lo = lo.min(s.frame.pos - DVec3::splat(6.0));
            hi = hi.max(s.frame.pos + DVec3::splat(6.0));
        }
        (lo, hi)
    }
}

/// Every chunk of some rock between two corners that has a face to see, `trim`med. `rails`:
/// spots along them, for [`fineness`].
pub fn drawn<F: Painted>(
    rock: &F,
    (lo, hi): (DVec3, DVec3),
    rails: &[DVec3],
    kept: &HashSet<[i64; 3]>,
    trim: impl Fn(&mut ChunkMesh) + Sync,
) -> Vec<Drawn> {
    let how = fineness();
    if how != Fineness::ByDistance {
        return settled(rock, how, (lo, hi), rails, kept, trim);
    }
    // Whole blocks of the widest cells, so that no level begins in the middle of one.
    let wide = CELL * 4.0;
    let blocks: Vec<_> = chunks_touching(lo, hi, wide).collect();
    let all = par_rows(blocks.len() * 73, |i| {
        // The widest cells first, then the eight blocks of the middle ones, then the 64 of
        // the finest: each its own piece of work.
        let (block, k) = (blocks[i / 73], i % 73);
        let (level, n, k) = match k {
            0 => (2, 1, 0),
            1..=8 => (1, 2, k - 1),
            _ => (0, 4, k - 9),
        };
        let c = [block.0 * n, block.1 * n, block.2 * n];
        let k = k as i32;
        let coord = crate::mesh::ChunkCoord(c[0] + k % n, c[1] + k / n % n, c[2] + k / (n * n));
        let cell = CELL * (1 << level) as f64;
        let mut mesh = mesh_chunk_styled(&In(rock, cell), coord, cell, MeshStyle::Lattice);
        trim(&mut mesh);
        (level, split(&mesh, cell, rock))
    });
    let mut out: std::collections::BTreeMap<[i64; 3], Drawn> = Default::default();
    for (level, parts) in all {
        for (key, mesh) in parts {
            let mid = DVec3::new(
                key[0] as f64 + 0.5,
                key[1] as f64 + 0.5,
                key[2] as f64 + 0.5,
            );
            out.entry(key)
                .or_insert_with(|| Drawn {
                    mid: mid * CHUNK,
                    levels: Default::default(),
                })
                .levels[level] = mesh;
        }
    }
    out.into_values().collect()
}

/// A mesh cut into the chunks of [`CHUNK`] metres it covers, each with its skirt, from the
/// middle of the chunk.
fn split(mesh: &ChunkMesh, cell: f64, rock: &impl Field) -> Vec<([i64; 3], ChunkMesh)> {
    let mut out: std::collections::BTreeMap<[i64; 3], ChunkMesh> = Default::default();
    let half = CHUNK * 0.5;
    for (i, t) in mesh.positions.as_chunks::<3>().0.iter().enumerate() {
        let at = t.map(|v| mesh.origin + Vec3::from(v).as_dvec3());
        let key = ((at[0] + at[1] + at[2]) / 3.0 / CHUNK).floor();
        let mid = (key + DVec3::splat(0.5)) * CHUNK;
        let to =
            (out.entry([key.x as i64, key.y as i64, key.z as i64])).or_insert_with(|| ChunkMesh {
                origin: mid,
                ..Default::default()
            });
        let n = Vec3::from(mesh.normals[3 * i]);
        let colour = mesh.colors[3 * i];
        let v = at.map(|p| p - mid);
        let mut put = |t: [DVec3; 3]| {
            for p in t {
                to.positions.push(p.as_vec3().to_array());
                to.normals.push(n.to_array());
                to.colors.push(colour);
            }
        };
        put(v);
        // The skirt under every edge that lies in a side of the chunk.
        let down = -n.as_dvec3();
        for k in 0..3 {
            let (a, b) = (v[k], v[(k + 1) % 3]);
            for axis in 0..3 {
                let (x, y) = (a[axis], b[axis]);
                if (x.abs() - half).abs() > 1e-3 || (x - y).abs() > 1e-3 {
                    continue;
                }
                let mut out = DVec3::ZERO;
                out[axis] = x.signum();
                let deep = [a, (a + b) * 0.5, b]
                    .map(|p| in_rock(rock, mid + p, down, cell))
                    .into_iter()
                    .fold(f64::INFINITY, f64::min);
                let (c, d) = (b + down * deep, a + down * deep);
                // Seen from the next chunk.
                if (b - a).cross(c - a).dot(out) >= 0.0 {
                    put([a, b, c]);
                    put([a, c, d]);
                } else {
                    put([a, c, b]);
                    put([a, d, c]);
                }
            }
        }
    }
    out.into_iter().collect()
}

/// How far a skirt goes on from a spot of a face into the rock behind it: as far as skirts do,
/// or to where the rock ends. A face in wide cells lies up to one of them beside the rock
/// itself: where the way never comes into rock, the skirt is one cell long.
fn in_rock(rock: &impl Field, from: DVec3, down: DVec3, cell: f64) -> f64 {
    const STEP: f64 = 0.2;
    let most = 1.6 * cell + 0.4;
    let mut been = false;
    for k in 1..=(most / STEP) as usize {
        let t = STEP * k as f64;
        let solid = rock.density(from + down * t) > 0.0;
        if been && !solid {
            // (The rock is asked by the grid's corners; it may be cut up to half a cell sooner.)
            return (t - STEP - 0.5 * CELL).max(STEP);
        }
        been |= solid;
    }
    if been {
        most
    } else {
        cell
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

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

    /// Where big pieces meet small ones there is neither a hole nor a second face in the same
    /// spot: every edge of a face is the edge of exactly one other, which runs along it the
    /// other way.
    #[test]
    fn two_sizes_meet_edge_to_edge() {
        let box_ = (DVec3::splat(-20.0), DVec3::splat(20.0));
        for how in [Fineness::Mix(50), Fineness::Dug(8.0, f64::INFINITY)] {
            let rails = [DVec3::new(14.0, 0.0, 0.0), DVec3::new(0.0, 12.0, 3.0)];
            let drawn = settled(&Ball, how, box_, &rails, &HashSet::new(), |_| {});
            let mut edges: HashMap<[[i64; 3]; 2], i32> = HashMap::new();
            let (mut big, mut small) = (0, 0);
            for d in &drawn {
                for t in d.levels[0].positions.as_chunks::<3>().0 {
                    let t = t.map(|v| d.mid + Vec3::from(v).as_dvec3());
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
            }
            assert!(
                big > 100 && small > 100,
                "{how:?}: {big} big, {small} small"
            );
            let loose = edges.values().filter(|n| **n != 0).count();
            assert_eq!(loose, 0, "{how:?}: of {} edges", edges.len());
        }
    }
}
