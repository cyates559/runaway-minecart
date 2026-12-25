//! The rock of a place as it is drawn: near the eye in the game's own cells, farther off in
//! cells twice and four times as wide, chunk by chunk ([`LEVELS`]). Two chunks of different
//! cells do not meet to the finger: every one of them has a skirt, a strip that goes on from
//! its edge into the rock, so that no light shows between them. It ends where the rock ends:
//! through a thin floor it came out on top and stood across the rails.

use glam::{DVec3, Vec3};

use super::{Rock, CELL};
use crate::camera::par_rows;
use crate::mesh::{
    chunks_touching, mesh_chunk_styled, BlockClass, ChunkMesh, Field, MeshStyle, CHUNK_CELLS,
};

/// The side of a chunk, metres.
pub const CHUNK: f64 = CELL * CHUNK_CELLS as f64;
/// The rock is drawn in cells of [`CELL`], of twice that and of four times that; each from
/// this far on, by the distance to the middle of a chunk, times the detail the budget leaves
/// it (`Sights::detail`).
pub const LEVELS: [f64; 3] = [0.0, 32.0, 64.0];

/// One chunk of the rock, in every level.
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
        drawn(self, self.reach(), trim)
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

/// Every chunk of some rock between two corners that has a face to see, `trim`med.
pub fn drawn<F: Painted>(
    rock: &F,
    (lo, hi): (DVec3, DVec3),
    trim: impl Fn(&mut ChunkMesh) + Sync,
) -> Vec<Drawn> {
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
