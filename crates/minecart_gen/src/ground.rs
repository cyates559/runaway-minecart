//! The ground as it is drawn: how high the rock's surface lies over a spot, and its colour
//! there. [`DensityField::wall_hit`](crate::density::DensityField::wall_hit) and `Rock::hit` ask
//! the grid alone and do not follow the plane the mesher cuts beside gravel
//! ([`Field::exact_cut`]), so they are up to 0.4 m off just where loose gravel lies. This cuts
//! the same triangles as [`crate::mesh`] does in its lattice style, in the few cells round the
//! spot.

use std::cell::RefCell;
use std::collections::HashMap;

use glam::DVec3;

use crate::mesh::{Field, TETS};

/// How far over and under the asked spot the ground is looked for, metres.
pub const LOOK: f64 = 0.7;

/// The drawn ground at a spot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// How far over the asked spot it lies, metres (negative: under it).
    pub over: f64,
    /// The way out of the rock there.
    pub normal: DVec3,
}

/// Something that knows the ground. World space.
pub trait Ground {
    /// The drawn ground nearest to `p` along `up`, no farther from it than [`LOOK`].
    fn at(&self, p: DVec3, up: DVec3) -> Option<Spot>;
    /// Its colour at a point of it, sRGB. (Asked for apart: it costs several times the height.)
    fn colour(&self, p: DVec3, normal: DVec3) -> [f32; 3];
}

/// A triangle of the rock's surface, in grid space, and the way out of the rock.
type Face = ([DVec3; 3], DVec3);

/// The ground of a [`Field`] meshed in the lattice style with cells of `cell` metres. Keeps
/// which grid points are rock and the triangles of the cells it has looked at, so it is made for
/// one stretch of track and thrown away.
pub struct Drawn<F: Field, T: Fn(DVec3) -> DVec3> {
    field: F,
    cell: f64,
    /// From the world into the mesher's grid space, a rotation.
    to_grid: T,
    rock: RefCell<HashMap<[i64; 3], bool>>,
    cells: RefCell<HashMap<[i64; 3], Vec<Face>>>,
}

impl<F: Field, T: Fn(DVec3) -> DVec3> Drawn<F, T> {
    pub fn new(field: F, cell: f64, to_grid: T) -> Self {
        Self {
            field,
            cell,
            to_grid,
            rock: Default::default(),
            cells: Default::default(),
        }
    }

    fn point(&self, v: [i64; 3]) -> DVec3 {
        DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64) * self.cell
    }

    fn solid(&self, v: [i64; 3]) -> bool {
        if let Some(known) = self.rock.borrow().get(&v) {
            return *known;
        }
        let is = self.field.density(self.point(v)) > 0.0;
        self.rock.borrow_mut().insert(v, is);
        is
    }

    /// The triangles the mesher makes of one cell.
    fn faces(&self, c: [i64; 3]) -> Vec<Face> {
        let mut out = Vec::new();
        self.cut(c, |[a, b, c], way| {
            let n = (b - a).cross(c - a);
            if n.length_squared() > 1e-18 {
                out.push(([a, b, c], n.normalize() * n.dot(way).signum()));
            }
        });
        out
    }

    fn cut(&self, c: [i64; 3], mut each: impl FnMut([DVec3; 3], DVec3)) {
        let corner = |k: usize| {
            [
                c[0] + (k & 1) as i64,
                c[1] + ((k >> 1) & 1) as i64,
                c[2] + ((k >> 2) & 1) as i64,
            ]
        };
        let rock: [bool; 8] = std::array::from_fn(|k| self.solid(corner(k)));
        if rock.iter().all(|r| *r) || rock.iter().all(|r| !*r) {
            return;
        }
        let at = |k: usize| self.point(corner(k));
        // (Neighbouring tetrahedra share their edges: each is cut once.)
        let mut known: [[Option<DVec3>; 8]; 8] = Default::default();
        let mut cross = |a: usize, b: usize| {
            let (a, b) = (a.min(b), a.max(b));
            *known[a][b].get_or_insert_with(|| {
                let t = self.field.exact_cut(at(a), at(b)).unwrap_or(0.5);
                at(a).lerp(at(b), t)
            })
        };
        for tet in &TETS {
            let r: Vec<usize> = tet.iter().copied().filter(|k| rock[*k]).collect();
            let a: Vec<usize> = tet.iter().copied().filter(|k| !rock[*k]).collect();
            let mean = |ks: &[usize]| ks.iter().map(|k| at(*k)).sum::<DVec3>() / ks.len() as f64;
            match (r.len(), a.len()) {
                (1, 3) => each([0, 1, 2].map(|i| cross(r[0], a[i])), mean(&a) - at(r[0])),
                (3, 1) => each([0, 1, 2].map(|i| cross(a[0], r[i])), at(a[0]) - mean(&r)),
                (2, 2) => {
                    let q = [
                        cross(r[0], a[0]),
                        cross(r[0], a[1]),
                        cross(r[1], a[1]),
                        cross(r[1], a[0]),
                    ];
                    let out = mean(&a) - mean(&r);
                    each([q[0], q[1], q[2]], out);
                    each([q[0], q[2], q[3]], out);
                }
                _ => {}
            }
        }
    }
}

impl<F: Field, T: Fn(DVec3) -> DVec3> Ground for Drawn<F, T> {
    fn at(&self, p: DVec3, up: DVec3) -> Option<Spot> {
        let (g, u) = ((self.to_grid)(p), (self.to_grid)(up));
        let mut best: Option<(f64, DVec3)> = None;
        const STEPS: i32 = 70;
        const STEP: f64 = LOOK / STEPS as f64;
        // From the asked spot outwards, down and up by turns, and no farther than the nearest
        // ground found: most spots lie close to it, and every cell looked at costs.
        let mut last = [None; 2];
        for i in 0..=2 * STEPS {
            let (way, far) = ((i % 2) as usize, ((i + 1) / 2) as f64 * STEP);
            if best.is_some_and(|b| b.0.abs() + STEP < far) {
                break;
            }
            let q = (g + u * if way == 0 { far } else { -far }) / self.cell;
            let c = [q.x, q.y, q.z].map(|v| v.floor() as i64);
            if last.contains(&Some(c)) {
                continue;
            }
            last[way] = Some(c);
            let mut cells = self.cells.borrow_mut();
            for ([a, b, c], n) in cells.entry(c).or_insert_with(|| self.faces(c)) {
                // Only what one can lie on, not a wall or a roof.
                let lean = n.dot(u);
                if lean < 0.2 {
                    continue;
                }
                let t = (*a - g).dot(*n) / lean;
                if t.abs() > LOOK || best.is_some_and(|b| b.0.abs() <= t.abs()) {
                    continue;
                }
                let h = g + u * t;
                let inside =
                    [(*a, *b), (*b, *c), (*c, *a)].map(|(p, q)| (q - p).cross(h - p).dot(*n));
                if inside.iter().all(|v| *v > -1e-9) || inside.iter().all(|v| *v < 1e-9) {
                    best = Some((t, *n));
                }
            }
        }
        let (over, normal) = best?;
        Some(Spot { over, normal })
    }

    fn colour(&self, p: DVec3, normal: DVec3) -> [f32; 3] {
        let solid = |p: DVec3| {
            let v = (p / self.cell).round();
            self.solid([v.x as i64, v.y as i64, v.z as i64])
        };
        self.field.shade_probed((self.to_grid)(p), normal, &solid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::density::{
        level_basis, segment_timbered, DensityField, DensityParams, BED_CLEAR_TOP,
    };
    use crate::mesh::{mesh_chunk_styled, ChunkCoord, CHUNK_CELLS};
    use crate::track::{PlanParams, Planner, Track};

    /// The probe answers with the very surface the chunk's mesh has, beside the gravel of
    /// three mines, where asking the grid alone was up to 0.4 m off.
    #[test]
    fn it_is_the_ground_that_is_drawn() {
        let (mut asked, mut off_plane) = (0, 0);
        for seed in [1u64, 7, 18] {
            let mut track = Track::new();
            let mut planner = Planner::new(seed, PlanParams::default());
            planner.plan_to(&mut track, 400.0);
            let params = DensityParams::default();
            let field = DensityField::new_with_space(&track, seed, params, planner.space().params);
            let cell = params.cell_size;
            let size = CHUNK_CELLS as f64 * cell;
            let mut meshes: HashMap<[i32; 3], crate::mesh::ChunkMesh> = HashMap::new();
            let pieces = track.segments().filter(|g| !segment_timbered(g));
            for seg in pieces.take(4) {
                let mut s = seg.s_start() + 2.0;
                while s < seg.s_end() - 2.0 {
                    let f = seg.eval(s);
                    let (right, up) = level_basis(f.tangent);
                    for x in [-2.0, -1.6, 1.5, 1.9] {
                        let p = f.pos + right * x + up * BED_CLEAR_TOP;
                        let ground =
                            Drawn::new(field.field_between(p, p), cell, |p| field.to_grid(p));
                        let Some(spot) = ground.at(p, up) else {
                            continue;
                        };
                        let g = field.to_grid(p + up * spot.over);
                        let key = (g / size).floor().as_ivec3().to_array();
                        let c = ChunkCoord(key[0], key[1], key[2]);
                        let m = meshes.entry(key).or_insert_with(|| {
                            mesh_chunk_styled(&field.chunk_field(c), c, cell, params.mesh_style)
                        });
                        // Some triangle of the mesh holds the spot.
                        let q = (g - m.origin).as_vec3();
                        let holds = m.positions.as_chunks::<3>().0.iter().any(|t| {
                            let [a, b, c] = t.map(glam::Vec3::from);
                            let n = (b - a).cross(c - a);
                            let area = n.length();
                            let n = n / area;
                            (q - a).dot(n).abs() < 2e-3
                                && [(a, b), (b, c), (c, a)]
                                    .iter()
                                    .all(|(p, r)| (r - p).cross(q - p).dot(n) > -2e-3)
                        });
                        assert!(holds, "seed {seed} at {s:.1}, {x} m out: {spot:?}");
                        asked += 1;
                        off_plane += u32::from(spot.over.abs() > 0.05);
                    }
                    s += 1.7;
                }
            }
        }
        println!("{asked} spots, {off_plane} off the plane beside the gravel");
        assert!(asked > 200, "{asked} spots");
    }
}
