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
    chunks_touching, mesh_chunk_styled, BlockClass, ChunkMesh, Field, MeshStyle, CHUNK_CELLS,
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
        Fineness::Dug(..) => 3,
        Fineness::Mix(_) => 2,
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
        let mut mesh = mesh_chunk_styled(&In(rock, cell), coord, cell, MeshStyle::Lattice);
        trim(&mut mesh);
        let mut known = std::collections::HashMap::new();
        let mut of = |k: [i64; 3]| {
            *known.entry(k).or_insert_with(|| {
                let low = DVec3::from(k.map(|k| k as f64)) * UNIT;
                how.of(k, off_rails(low, UNIT, &near), kept)
            })
        };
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
