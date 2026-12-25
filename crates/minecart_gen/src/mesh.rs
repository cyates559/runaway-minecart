//! Marching tetrahedra (SPEC §6.2): a 32³-cell chunk of a density field becomes a flat-shaded
//! triangle list. Each cube is split into the six Kuhn tetrahedra that share its main diagonal,
//! so there is no cubic grain; every triangle has its own three vertices, its face normal and
//! one colour from the field. Grid points are addressed by global integer indices, so two
//! chunks compute bitwise-identical densities and edge vertices on their shared face and the
//! surface has no cracks. Bevy-free, f64 inside, f32 buffers out.

// The new mine's rock asks it: the same on every machine (clippy.toml).
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

use glam::DVec3;

use crate::rng::mix64;

/// Cells per chunk edge (SPEC §6.2: 32³).
pub const CHUNK_CELLS: usize = 32;

/// What a field knows about a whole block of space (R9 hierarchical sampling): every point
/// within the block's bounding sphere is solid, or air, or the field cannot say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockClass {
    Solid,
    Air,
    Mixed,
}

/// A density field the mesher can sample: `density > 0` is solid; `shade` gives a face's sRGB
/// colour from its centroid and outward normal.
pub trait Field: Sync {
    fn density(&self, p: DVec3) -> f64;
    fn shade(&self, centroid: DVec3, normal: DVec3) -> [f32; 3];
    /// Whether every point within `half_diag` of `centre` is solid, or air, or unknown. The
    /// coarse-first sampler asks this of blocks of 16, 8 and 4 cells before sampling a block
    /// point by point (SPEC R9: deep rock and deep air are skipped). A field that answers
    /// `Solid` or `Air` must be right for *every* point of the sphere; the default knows
    /// nothing, so every point is sampled.
    fn classify(&self, _centre: DVec3, _half_diag: f64) -> BlockClass {
        BlockClass::Mixed
    }
    /// [`Field::shade`] with an occlusion probe supplied by the mesher: `solid(p)` tells
    /// whether the grid point nearest `p` is rock, read from the chunk's own samples where it
    /// has them (R9: the seven ambient-occlusion probes per face were most of a chunk's cost
    /// when each re-evaluated the field). The default ignores the probe.
    fn shade_probed(
        &self,
        centroid: DVec3,
        normal: DVec3,
        _solid: &dyn Fn(DVec3) -> bool,
    ) -> [f32; 3] {
        self.shade(centroid, normal)
    }
    /// Where the surface crosses the grid edge from `a` to `b` (grid space, `a` before `b` in
    /// corner order), as a fraction of the way from `a`, when the field knows it exactly (a
    /// plane it carves); `None` leaves the style's own cut (the lattice's midpoint). Must
    /// depend on the two points only, so chunks sharing the edge cut it alike.
    fn exact_cut(&self, _a: DVec3, _b: DVec3) -> Option<f64> {
        None
    }
}

impl<F: Field> Field for &F {
    fn density(&self, p: DVec3) -> f64 {
        (**self).density(p)
    }
    fn shade(&self, centroid: DVec3, normal: DVec3) -> [f32; 3] {
        (**self).shade(centroid, normal)
    }
    fn classify(&self, centre: DVec3, half_diag: f64) -> BlockClass {
        (**self).classify(centre, half_diag)
    }
    fn shade_probed(
        &self,
        centroid: DVec3,
        normal: DVec3,
        solid: &dyn Fn(DVec3) -> bool,
    ) -> [f32; 3] {
        (**self).shade_probed(centroid, normal, solid)
    }
    fn exact_cut(&self, a: DVec3, b: DVec3) -> Option<f64> {
        (**self).exact_cut(a, b)
    }
}

/// Smallest block the coarse-first sampler classifies, in cells; a `Mixed` block of this size
/// is sampled point by point.
pub const SAMPLE_BLOCK_MIN: usize = 4;

/// Sample a chunk's `(CHUNK_CELLS + 1)³` grid points of `field` (grid space, `base` the index
/// of the chunk's corner). `coarse_first` asks the field to classify blocks of 16, 8 and 4
/// cells and gives every point of a deep-rock block +1 and of a deep-air block −1 without
/// sampling it; the signs are exact, the magnitudes are not, so only the sign-based styles
/// use it (the smooth style interpolates along edges and samples everything). Returns the
/// values and how many points were sampled.
pub fn sample_grid<F: Field>(
    field: &F,
    base: [i64; 3],
    cell: f64,
    coarse_first: bool,
) -> (Vec<f64>, usize) {
    let n = CHUNK_CELLS + 1;
    let at = |i: usize, j: usize, k: usize| (i * n + j) * n + k;
    let point = |i: usize, j: usize, k: usize| -> DVec3 {
        DVec3::new(
            (base[0] + i as i64) as f64 * cell,
            (base[1] + j as i64) as f64 * cell,
            (base[2] + k as i64) as f64 * cell,
        )
    };
    let mut values = vec![f64::NAN; n * n * n];
    let mut sampled = 0usize;
    if !coarse_first {
        for i in 0..n {
            for j in 0..n {
                for k in 0..n {
                    values[at(i, j, k)] = field.density(point(i, j, k));
                }
            }
        }
        return (values, n * n * n);
    }
    // Blocks are `[i0, i0 + size]` per axis in grid points (so neighbouring blocks share a
    // face of points, which whichever block comes first fills).
    #[allow(clippy::too_many_arguments)]
    fn fill<F: Field>(
        field: &F,
        values: &mut [f64],
        sampled: &mut usize,
        at: &dyn Fn(usize, usize, usize) -> usize,
        point: &dyn Fn(usize, usize, usize) -> DVec3,
        cell: f64,
        o: [usize; 3],
        size: usize,
    ) {
        let half = size as f64 * 0.5;
        let centre = point(o[0], o[1], o[2]) + DVec3::splat(half * cell);
        let half_diag = half * cell * 3f64.sqrt();
        let class = field.classify(centre, half_diag);
        match class {
            BlockClass::Solid | BlockClass::Air => {
                let v = if class == BlockClass::Solid {
                    1.0
                } else {
                    -1.0
                };
                for i in o[0]..=o[0] + size {
                    for j in o[1]..=o[1] + size {
                        for k in o[2]..=o[2] + size {
                            let idx = at(i, j, k);
                            if values[idx].is_nan() {
                                values[idx] = v;
                            }
                        }
                    }
                }
            }
            BlockClass::Mixed if size > SAMPLE_BLOCK_MIN => {
                let h = size / 2;
                for c in 0..8usize {
                    let so = [
                        o[0] + if c & 1 != 0 { h } else { 0 },
                        o[1] + if c & 2 != 0 { h } else { 0 },
                        o[2] + if c & 4 != 0 { h } else { 0 },
                    ];
                    fill(field, values, sampled, at, point, cell, so, h);
                }
            }
            BlockClass::Mixed => {
                for i in o[0]..=o[0] + size {
                    for j in o[1]..=o[1] + size {
                        for k in o[2]..=o[2] + size {
                            let idx = at(i, j, k);
                            if values[idx].is_nan() {
                                values[idx] = field.density(point(i, j, k));
                                *sampled += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    fill(
        field,
        &mut values,
        &mut sampled,
        &at,
        &point,
        cell,
        [0, 0, 0],
        CHUNK_CELLS,
    );
    debug_assert!(values.iter().all(|v| !v.is_nan()));
    (values, sampled)
}

/// Chunk coordinates: the chunk covers `[coord · 32 · cell, (coord + 1) · 32 · cell)` per axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ChunkCoord(pub i32, pub i32, pub i32);

impl ChunkCoord {
    pub fn of_point(p: DVec3, cell: f64) -> Self {
        let size = CHUNK_CELLS as f64 * cell;
        Self(
            (p.x / size).floor() as i32,
            (p.y / size).floor() as i32,
            (p.z / size).floor() as i32,
        )
    }

    /// The chunk's minimum corner in world space.
    pub fn origin(self, cell: f64) -> DVec3 {
        let n = CHUNK_CELLS as f64 * cell;
        DVec3::new(self.0 as f64 * n, self.1 as f64 * n, self.2 as f64 * n)
    }

    pub fn size(cell: f64) -> f64 {
        CHUNK_CELLS as f64 * cell
    }

    pub fn centre(self, cell: f64) -> DVec3 {
        self.origin(cell) + DVec3::splat(Self::size(cell) * 0.5)
    }
}

/// Every chunk a world-space box touches.
pub fn chunks_touching(min: DVec3, max: DVec3, cell: f64) -> impl Iterator<Item = ChunkCoord> {
    let lo = ChunkCoord::of_point(min, cell);
    let hi = ChunkCoord::of_point(max, cell);
    (lo.0..=hi.0).flat_map(move |x| {
        (lo.1..=hi.1).flat_map(move |y| (lo.2..=hi.2).map(move |z| ChunkCoord(x, y, z)))
    })
}

/// One chunk's surface: flat-shaded triangles with positions relative to the chunk origin.
#[derive(Clone, Debug, Default)]
pub struct ChunkMesh {
    pub coord: Option<ChunkCoord>,
    /// World position of the chunk's minimum corner; vertex positions are relative to it.
    pub origin: DVec3,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// sRGB.
    pub colors: Vec<[f32; 3]>,
    /// A hash of the quantised geometry and colours (SPEC §14 chunk-hash determinism).
    pub hash: u64,
}

impl ChunkMesh {
    pub fn triangles(&self) -> usize {
        self.positions.len() / 3
    }

    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }
}

/// The six tetrahedra of the Kuhn split, as local cube-corner indices (bit 0 = +x, bit 1 = +y,
/// bit 2 = +z). All share the diagonal 0 → 7; each is one monotone path along the cube's
/// edges, so the six tile the cube and neighbouring cubes' faces are split the same way.
pub(crate) const TETS: [[usize; 4]; 6] = [
    [0, 1, 3, 7],
    [0, 1, 5, 7],
    [0, 2, 3, 7],
    [0, 2, 6, 7],
    [0, 4, 5, 7],
    [0, 4, 6, 7],
];

/// Mesh the chunk at `coord` of `field` with cells of `cell` metres.
/// How a chunk's surface is placed on the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MeshStyle {
    /// Marching tetrahedra: every crossing interpolated along its edge, so the surface follows
    /// the field smoothly (R8 as built).
    #[default]
    Smooth,
    /// Tetrahedral lattice voxels: only the sign of the field at the grid vertices counts and
    /// every crossing sits at the edge midpoint, so each tetrahedron is empty, full, a corner
    /// cut off or a wedge: a blocky world with triangular faces (the R8 follow-up experiment).
    Lattice,
    /// The tetrahedral-octahedral honeycomb: the grid's even corners are the vertices, each
    /// cube holds one regular tetrahedron (its four even corners) and each odd corner is the
    /// centre of a regular octahedron; every cell is solid or air by the field at its centre
    /// and every exposed face is an equilateral triangle of side `cell * sqrt(2)`.
    Honeycomb,
    /// Whole wedge cells: each of the cube's six tetrahedra is solid or air by the field at its
    /// centre and the surface is made of complete tetrahedron faces (half cube faces, 45°
    /// diagonals and the long diagonal plane): the cube-split cousin of the honeycomb.
    Wedges,
    /// Six square pyramids per cube, apex at the cube centre, base on each face: whole cells,
    /// fully symmetric (no diagonal bias), faces are squares and 45° triangles.
    Pyramids,
    /// The body-centred tetrahedral lattice: every pyramid of [`MeshStyle::Pyramids`] split
    /// into four tetrahedra with the facing pyramid of the next cube (corners: two cube centres
    /// and one cube edge), twelve per cube, every face a triangle, the same symmetry.
    Bcc,
    /// The lattice style on the body-centred points: solid/air at the cube corners *and* the
    /// cube centres, the twelve body-centred tetrahedra per cube cut at their edge midpoints.
    /// No cube diagonal is special, so the lattice's faint grain is gone.
    BccLattice,
}

pub fn mesh_chunk<F: Field>(field: &F, coord: ChunkCoord, cell: f64) -> ChunkMesh {
    mesh_chunk_styled(field, coord, cell, MeshStyle::Smooth)
}

pub fn mesh_chunk_styled<F: Field>(
    field: &F,
    coord: ChunkCoord,
    cell: f64,
    style: MeshStyle,
) -> ChunkMesh {
    if style == MeshStyle::Honeycomb {
        return mesh_chunk_honeycomb(field, coord, cell);
    }
    if style == MeshStyle::Wedges {
        return mesh_chunk_wedges(field, coord, cell);
    }
    if matches!(style, MeshStyle::Pyramids | MeshStyle::Bcc) {
        return mesh_chunk_cells(field, coord, cell, style);
    }
    if style == MeshStyle::BccLattice {
        return mesh_chunk_bcc_lattice(field, coord, cell);
    }
    let n = CHUNK_CELLS + 1;
    let base = [
        coord.0 as i64 * CHUNK_CELLS as i64,
        coord.1 as i64 * CHUNK_CELLS as i64,
        coord.2 as i64 * CHUNK_CELLS as i64,
    ];
    let point = |gi: i64, gj: i64, gk: i64| -> DVec3 {
        DVec3::new(gi as f64 * cell, gj as f64 * cell, gk as f64 * cell)
    };
    // Sample the 33³ grid once: coarse-first for the lattice (signs only), every point for the
    // smooth style (it interpolates the magnitudes).
    let (values, _sampled) = sample_grid(field, base, cell, style == MeshStyle::Lattice);
    let at = |i: usize, j: usize, k: usize| (i * n + j) * n + k;
    // The occlusion probe: the sign of the field at the grid point nearest `p`, from the
    // sampled grid inside the chunk (exact, or certified by the block classifier), evaluated
    // at that same grid point outside it, so a face by the chunk's border shades as its
    // neighbour would shade it.
    let solid_at = |p: DVec3| -> bool {
        let g = (p / cell).round();
        let (i, j, k) = (
            g.x as i64 - base[0],
            g.y as i64 - base[1],
            g.z as i64 - base[2],
        );
        let lim = CHUNK_CELLS as i64;
        if (0..=lim).contains(&i) && (0..=lim).contains(&j) && (0..=lim).contains(&k) {
            values[at(i as usize, j as usize, k as usize)] > 0.0
        } else {
            field.density(g * cell) > 0.0
        }
    };
    let origin = coord.origin(cell);
    let mut out = ChunkMesh {
        coord: Some(coord),
        origin,
        ..Default::default()
    };
    let mut hash = 0x6D45_u64;
    let mut emit = |a: DVec3, b: DVec3, c: DVec3, toward: DVec3| {
        let mut nrm = (b - a).cross(c - a);
        if nrm.length_squared() < 1e-20 {
            return;
        }
        let (b, c) = if nrm.dot(toward) < 0.0 {
            nrm = -nrm;
            (c, b)
        } else {
            (b, c)
        };
        let nrm = nrm.normalize();
        let centroid = (a + b + c) / 3.0;
        let color = field.shade_probed(centroid, nrm, &solid_at);
        let nf = [nrm.x as f32, nrm.y as f32, nrm.z as f32];
        for p in [a, b, c] {
            let rel = p - origin;
            out.positions
                .push([rel.x as f32, rel.y as f32, rel.z as f32]);
            out.normals.push(nf);
            out.colors.push(color);
            for v in [rel.x, rel.y, rel.z] {
                hash = mix64(hash ^ ((v * 1e4).round() as i64 as u64));
            }
        }
        for v in color {
            hash = mix64(hash ^ ((v * 1e3).round() as i64 as u64));
        }
    };
    let corner_pos = |i: usize, j: usize, k: usize, c: usize| -> DVec3 {
        point(
            base[0] + (i + (c & 1)) as i64,
            base[1] + (j + ((c >> 1) & 1)) as i64,
            base[2] + (k + ((c >> 2) & 1)) as i64,
        )
    };
    for i in 0..CHUNK_CELLS {
        for j in 0..CHUNK_CELLS {
            for k in 0..CHUNK_CELLS {
                let mut d = [0.0f64; 8];
                let mut any_solid = false;
                let mut any_air = false;
                for (c, v) in d.iter_mut().enumerate() {
                    *v = values[at(i + (c & 1), j + ((c >> 1) & 1), k + ((c >> 2) & 1))];
                    if *v > 0.0 {
                        any_solid = true;
                    } else {
                        any_air = true;
                    }
                }
                if !(any_solid && any_air) {
                    continue;
                }
                let p = |c: usize| corner_pos(i, j, k, c);
                // The crossing on the edge between two corners, computed from the lower corner
                // index first so both chunks sharing a face get the same point.
                let cross = |a: usize, b: usize| -> DVec3 {
                    let (a, b) = if a < b { (a, b) } else { (b, a) };
                    let (da, db) = (d[a], d[b]);
                    let (pa, pb) = (p(a), p(b));
                    let t = if let Some(t) = field.exact_cut(pa, pb) {
                        t
                    } else if style == MeshStyle::Lattice || (da - db).abs() < 1e-12 {
                        0.5
                    } else {
                        (da / (da - db)).clamp(0.0, 1.0)
                    };
                    pa + (pb - pa) * t
                };
                for tet in &TETS {
                    let (mut solid, mut ns) = ([0usize; 4], 0usize);
                    let (mut air, mut na) = ([0usize; 4], 0usize);
                    for &c in tet {
                        if d[c] > 0.0 {
                            solid[ns] = c;
                            ns += 1;
                        } else {
                            air[na] = c;
                            na += 1;
                        }
                    }
                    if ns == 0 || na == 0 {
                        continue;
                    }
                    let (solid, air) = (&solid[..ns], &air[..na]);
                    let mean = |cs: &[usize]| -> DVec3 {
                        cs.iter().map(|&c| p(c)).sum::<DVec3>() / cs.len() as f64
                    };
                    // Outward: from the solid corners toward the air corners.
                    let toward = mean(air) - mean(solid);
                    match (ns, na) {
                        (1, 3) => {
                            let s = solid[0];
                            emit(cross(s, air[0]), cross(s, air[1]), cross(s, air[2]), toward);
                        }
                        (3, 1) => {
                            let a = air[0];
                            emit(
                                cross(a, solid[0]),
                                cross(a, solid[1]),
                                cross(a, solid[2]),
                                toward,
                            );
                        }
                        (2, 2) => {
                            let (s0, s1) = (solid[0], solid[1]);
                            let (a0, a1) = (air[0], air[1]);
                            // The quad's loop: s0a0, s0a1, s1a1, s1a0 (consecutive edges share a
                            // corner), as two triangles.
                            let q0 = cross(s0, a0);
                            let q1 = cross(s0, a1);
                            let q2 = cross(s1, a1);
                            let q3 = cross(s1, a0);
                            emit(q0, q1, q2, toward);
                            emit(q0, q2, q3, toward);
                        }
                        _ => unreachable!(),
                    }
                }
            }
        }
    }
    out.hash = hash;
    out
}

/// See [`MeshStyle::Honeycomb`]. Every tetrahedron face borders exactly one octahedron (the
/// one centred at the cube corner opposite the face), so walking the cubes and their four faces
/// visits every face of the honeycomb once; a face is emitted when the cells on its two sides
/// differ, wound toward the air side. Cells are sampled at their centres on the global grid, so
/// neighbouring chunks agree on the octahedra centred on their shared plane.
fn mesh_chunk_honeycomb<F: Field>(field: &F, coord: ChunkCoord, cell: f64) -> ChunkMesh {
    let n = CHUNK_CELLS;
    let base = [
        coord.0 as i64 * n as i64,
        coord.1 as i64 * n as i64,
        coord.2 as i64 * n as i64,
    ];
    let point =
        |g: [i64; 3]| DVec3::new(g[0] as f64 * cell, g[1] as f64 * cell, g[2] as f64 * cell);
    // Tetrahedra: one per cube, solid by the cube centre.
    let mut tet = vec![false; n * n * n];
    let at = |i: usize, j: usize, k: usize| (i * n + j) * n + k;
    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                let c = point([base[0] + i as i64, base[1] + j as i64, base[2] + k as i64])
                    + DVec3::splat(0.5 * cell);
                tet[at(i, j, k)] = field.density(c) > 0.0;
            }
        }
    }
    // Octahedra: one per odd corner of the 33³ corner grid, solid by the corner point.
    let m = n + 1;
    let oat = |i: usize, j: usize, k: usize| (i * m + j) * m + k;
    let mut oct = vec![false; m * m * m];
    for i in 0..m {
        for j in 0..m {
            for k in 0..m {
                let g = [base[0] + i as i64, base[1] + j as i64, base[2] + k as i64];
                if (g[0] + g[1] + g[2]).rem_euclid(2) == 1 {
                    oct[oat(i, j, k)] = field.density(point(g)) > 0.0;
                }
            }
        }
    }
    let origin = coord.origin(cell);
    let mut out = ChunkMesh {
        coord: Some(coord),
        origin,
        ..Default::default()
    };
    let mut hash = 0x7E7A_u64;
    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                let solid_tet = tet[at(i, j, k)];
                let g0 = [base[0] + i as i64, base[1] + j as i64, base[2] + k as i64];
                // The cube's even corners (the tetrahedron) and, opposite each, its odd corner
                // (the centre of the octahedron across that face).
                for c in 0..8usize {
                    let d = [(c & 1) as i64, ((c >> 1) & 1) as i64, ((c >> 2) & 1) as i64];
                    let g = [g0[0] + d[0], g0[1] + d[1], g0[2] + d[2]];
                    if (g[0] + g[1] + g[2]).rem_euclid(2) != 0 {
                        continue;
                    }
                    let od = [1 - d[0], 1 - d[1], 1 - d[2]];
                    let solid_oct =
                        oct[oat(i + od[0] as usize, j + od[1] as usize, k + od[2] as usize)];
                    if solid_tet == solid_oct {
                        continue;
                    }
                    // The face: the other three even corners of the cube.
                    let mut tri = [DVec3::ZERO; 3];
                    let mut t = 0;
                    for c2 in 0..8usize {
                        if c2 == c {
                            continue;
                        }
                        let d2 = [
                            (c2 & 1) as i64,
                            ((c2 >> 1) & 1) as i64,
                            ((c2 >> 2) & 1) as i64,
                        ];
                        let g2 = [g0[0] + d2[0], g0[1] + d2[1], g0[2] + d2[2]];
                        if (g2[0] + g2[1] + g2[2]).rem_euclid(2) == 0 {
                            tri[t] = point(g2);
                            t += 1;
                        }
                    }
                    let v = point(g);
                    let oc = point([g0[0] + od[0], g0[1] + od[1], g0[2] + od[2]]);
                    // Outward: from the solid cell's centre toward the air cell's.
                    let toward = if solid_tet { oc - v } else { v - oc };
                    let mut nrm = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
                    let (b, cc) = if nrm.dot(toward) < 0.0 {
                        nrm = -nrm;
                        (tri[2], tri[1])
                    } else {
                        (tri[1], tri[2])
                    };
                    let nrm = nrm.normalize();
                    let centroid = (tri[0] + b + cc) / 3.0;
                    let color = field.shade(centroid, nrm);
                    let nf = [nrm.x as f32, nrm.y as f32, nrm.z as f32];
                    for p in [tri[0], b, cc] {
                        let rel = p - origin;
                        out.positions
                            .push([rel.x as f32, rel.y as f32, rel.z as f32]);
                        out.normals.push(nf);
                        out.colors.push(color);
                        for val in [rel.x, rel.y, rel.z] {
                            hash = mix64(hash ^ ((val * 1e4).round() as i64 as u64));
                        }
                    }
                    for val in color {
                        hash = mix64(hash ^ ((val * 1e3).round() as i64 as u64));
                    }
                }
            }
        }
    }
    out.hash = hash;
    out
}

/// Which of [`TETS`] contains a point with these fractional cube coordinates: the one whose
/// corner path adds the axes in descending order of the coordinates.
fn tet_index(f: DVec3) -> usize {
    let (x, y, z) = (f.x, f.y, f.z);
    if x >= y && y >= z {
        0
    } else if x >= z && z >= y {
        1
    } else if y >= x && x >= z {
        2
    } else if y >= z && z >= x {
        3
    } else if z >= x && x >= y {
        4
    } else {
        5
    }
}

/// See [`MeshStyle::Wedges`]. A solid tetrahedron emits each of its faces whose neighbour
/// (found by probing just across the face) is air, so every face is emitted once, by its solid
/// side, whichever chunk that side lies in.
fn mesh_chunk_wedges<F: Field>(field: &F, coord: ChunkCoord, cell: f64) -> ChunkMesh {
    let n = CHUNK_CELLS;
    let base = [
        coord.0 as i64 * n as i64,
        coord.1 as i64 * n as i64,
        coord.2 as i64 * n as i64,
    ];
    let corner = |g: [i64; 3], c: usize| {
        DVec3::new(
            (g[0] + (c & 1) as i64) as f64 * cell,
            (g[1] + ((c >> 1) & 1) as i64) as f64 * cell,
            (g[2] + ((c >> 2) & 1) as i64) as f64 * cell,
        )
    };
    let centroid =
        |g: [i64; 3], t: usize| TETS[t].iter().map(|&c| corner(g, c)).sum::<DVec3>() / 4.0;
    let solid_at = |g: [i64; 3], t: usize| field.density(centroid(g, t)) > 0.0;
    let at = |i: usize, j: usize, k: usize| ((i * n + j) * n + k) * 6;
    let mut flags = vec![false; n * n * n * 6];
    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                let g = [base[0] + i as i64, base[1] + j as i64, base[2] + k as i64];
                for t in 0..6 {
                    flags[at(i, j, k) + t] = solid_at(g, t);
                }
            }
        }
    }
    let solid = |g: [i64; 3], t: usize| -> bool {
        let l = [g[0] - base[0], g[1] - base[1], g[2] - base[2]];
        if l.iter().all(|v| (0..n as i64).contains(v)) {
            flags[at(l[0] as usize, l[1] as usize, l[2] as usize) + t]
        } else {
            solid_at(g, t)
        }
    };
    let origin = coord.origin(cell);
    let mut out = ChunkMesh {
        coord: Some(coord),
        origin,
        ..Default::default()
    };
    let mut hash = 0x3ED6_u64;
    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                let g = [base[0] + i as i64, base[1] + j as i64, base[2] + k as i64];
                for t in 0..6 {
                    if !flags[at(i, j, k) + t] {
                        continue;
                    }
                    for (omit, &apex_corner) in TETS[t].iter().enumerate() {
                        let face: Vec<DVec3> = (0..4)
                            .filter(|&q| q != omit)
                            .map(|q| corner(g, TETS[t][q]))
                            .collect();
                        let apex = corner(g, apex_corner);
                        let fc = (face[0] + face[1] + face[2]) / 3.0;
                        let outward = (fc - apex).normalize();
                        // The cell just across the face.
                        let probe = fc + outward * (cell * 0.05);
                        let pg = [
                            (probe.x / cell).floor() as i64,
                            (probe.y / cell).floor() as i64,
                            (probe.z / cell).floor() as i64,
                        ];
                        let frac = DVec3::new(
                            probe.x / cell - pg[0] as f64,
                            probe.y / cell - pg[1] as f64,
                            probe.z / cell - pg[2] as f64,
                        );
                        if solid(pg, tet_index(frac)) {
                            continue;
                        }
                        let mut nrm = (face[1] - face[0]).cross(face[2] - face[0]);
                        let (b, c) = if nrm.dot(outward) < 0.0 {
                            nrm = -nrm;
                            (face[2], face[1])
                        } else {
                            (face[1], face[2])
                        };
                        let nrm = nrm.normalize();
                        let color = field.shade(fc, nrm);
                        let nf = [nrm.x as f32, nrm.y as f32, nrm.z as f32];
                        for p in [face[0], b, c] {
                            let rel = p - origin;
                            out.positions
                                .push([rel.x as f32, rel.y as f32, rel.z as f32]);
                            out.normals.push(nf);
                            out.colors.push(color);
                            for val in [rel.x, rel.y, rel.z] {
                                hash = mix64(hash ^ ((val * 1e4).round() as i64 as u64));
                            }
                        }
                        for val in color {
                            hash = mix64(hash ^ ((val * 1e3).round() as i64 as u64));
                        }
                    }
                }
            }
        }
    }
    out.hash = hash;
    out
}

/// A cell of the pyramid or body-centred schemes: its home cube and a kind within it.
/// Pyramids: kind = 2·axis + (positive side). Bcc: kind = 4·axis + 2·(edge along the second
/// in-plane axis) + (edge on the positive side); the home cube is the one on the negative side
/// of the face the cell's octahedron sits on.
type CellId = ([i64; 3], u8);

fn axes_other(i: usize) -> (usize, usize) {
    ((i + 1) % 3, (i + 2) % 3)
}

fn unit(i: usize) -> DVec3 {
    match i {
        0 => DVec3::X,
        1 => DVec3::Y,
        _ => DVec3::Z,
    }
}

/// The cell's faces (as polygons) and its centroid.
fn cell_geometry(id: CellId, cell: f64, style: MeshStyle) -> (Vec<Vec<DVec3>>, DVec3) {
    let (g, kind) = id;
    let a = cell;
    let centre = DVec3::new(g[0] as f64 + 0.5, g[1] as f64 + 0.5, g[2] as f64 + 0.5) * a;
    match style {
        MeshStyle::Pyramids => {
            let i = (kind / 2) as usize;
            let s = if kind % 2 == 1 { 1.0 } else { -1.0 };
            let (j, k) = axes_other(i);
            let n = unit(i) * s;
            let m = centre + n * (0.5 * a);
            let (ej, ek) = (unit(j) * (0.5 * a), unit(k) * (0.5 * a));
            let q = [m - ej - ek, m + ej - ek, m + ej + ek, m - ej + ek];
            let mut faces = vec![q.to_vec()];
            for e in 0..4 {
                faces.push(vec![centre, q[e], q[(e + 1) % 4]]);
            }
            (faces, centre + n * (0.375 * a))
        }
        _ => {
            let i = (kind / 4) as usize;
            let (j, k) = axes_other(i);
            let (edge_axis, perp) = if (kind / 2) % 2 == 0 { (j, k) } else { (k, j) };
            let s = if kind % 2 == 1 { 1.0 } else { -1.0 };
            let c2 = centre + unit(i) * a;
            let m = centre + unit(i) * (0.5 * a);
            let e1 = m + unit(edge_axis) * (s * 0.5 * a) - unit(perp) * (0.5 * a);
            let e2 = m + unit(edge_axis) * (s * 0.5 * a) + unit(perp) * (0.5 * a);
            let v = [centre, c2, e1, e2];
            let faces = vec![
                vec![v[0], v[2], v[3]],
                vec![v[1], v[2], v[3]],
                vec![v[0], v[1], v[2]],
                vec![v[0], v[1], v[3]],
            ];
            (faces, (v[0] + v[1] + v[2] + v[3]) / 4.0)
        }
    }
}

/// Which cell contains `p`.
fn locate_cell(p: DVec3, cell: f64, style: MeshStyle) -> CellId {
    let q = p / cell;
    let g = [q.x.floor() as i64, q.y.floor() as i64, q.z.floor() as i64];
    let u = [
        q.x - g[0] as f64 - 0.5,
        q.y - g[1] as f64 - 0.5,
        q.z - g[2] as f64 - 0.5,
    ];
    let mut i = 0;
    for ax in 1..3 {
        if u[ax].abs() > u[i].abs() {
            i = ax;
        }
    }
    let pos = u[i] >= 0.0;
    match style {
        MeshStyle::Pyramids => (g, (2 * i + usize::from(pos)) as u8),
        _ => {
            let (j, k) = axes_other(i);
            let (sel, ax) = if u[j].abs() >= u[k].abs() {
                (0, j)
            } else {
                (1, k)
            };
            let s = usize::from(u[ax] >= 0.0);
            let mut home = g;
            if !pos {
                home[i] -= 1;
            }
            (home, (4 * i + 2 * sel + s) as u8)
        }
    }
}

/// Whole-cell meshing for the pyramid and body-centred schemes: a solid cell emits each face
/// whose neighbour (found by probing just across it) is air, wound outward.
fn mesh_chunk_cells<F: Field>(
    field: &F,
    coord: ChunkCoord,
    cell: f64,
    style: MeshStyle,
) -> ChunkMesh {
    use std::collections::HashMap;
    let n = CHUNK_CELLS;
    let base = [
        coord.0 as i64 * n as i64,
        coord.1 as i64 * n as i64,
        coord.2 as i64 * n as i64,
    ];
    let kinds: u8 = if style == MeshStyle::Pyramids { 6 } else { 12 };
    let kn = kinds as usize;
    let solid_of = |id: CellId| field.density(cell_geometry(id, cell, style).1) > 0.0;
    let at = |l: [i64; 3], kind: u8| {
        (((l[0] as usize) * n + l[1] as usize) * n + l[2] as usize) * kn + kind as usize
    };
    let mut flags = vec![false; n * n * n * kn];
    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                let g = [base[0] + i as i64, base[1] + j as i64, base[2] + k as i64];
                for kind in 0..kinds {
                    flags[at([i as i64, j as i64, k as i64], kind)] = solid_of((g, kind));
                }
            }
        }
    }
    let mut outside: HashMap<CellId, bool> = HashMap::new();
    let mut solid = |id: CellId| -> bool {
        let l = [id.0[0] - base[0], id.0[1] - base[1], id.0[2] - base[2]];
        if l.iter().all(|v| (0..n as i64).contains(v)) {
            flags[at(l, id.1)]
        } else {
            *outside.entry(id).or_insert_with(|| solid_of(id))
        }
    };
    let origin = coord.origin(cell);
    let mut out = ChunkMesh {
        coord: Some(coord),
        origin,
        ..Default::default()
    };
    let mut hash = 0xCE11_u64;
    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                let g = [base[0] + i as i64, base[1] + j as i64, base[2] + k as i64];
                for kind in 0..kinds {
                    if !flags[at([i as i64, j as i64, k as i64], kind)] {
                        continue;
                    }
                    let (faces, centroid) = cell_geometry((g, kind), cell, style);
                    for poly in faces {
                        let fc = poly.iter().copied().sum::<DVec3>() / poly.len() as f64;
                        let mut nrm = (poly[1] - poly[0]).cross(poly[2] - poly[0]);
                        if nrm.dot(fc - centroid) < 0.0 {
                            nrm = -nrm;
                        }
                        let nrm = nrm.normalize();
                        let probe = fc + nrm * (cell * 0.05);
                        if solid(locate_cell(probe, cell, style)) {
                            continue;
                        }
                        // One colour for the whole polygon, so a square reads as one face.
                        let color = field.shade(fc, nrm);
                        let nf = [nrm.x as f32, nrm.y as f32, nrm.z as f32];
                        let ordered: Vec<DVec3> =
                            if (poly[1] - poly[0]).cross(poly[2] - poly[0]).dot(nrm) < 0.0 {
                                poly.iter().rev().copied().collect()
                            } else {
                                poly.clone()
                            };
                        for t in 1..ordered.len() - 1 {
                            for p in [ordered[0], ordered[t], ordered[t + 1]] {
                                let rel = p - origin;
                                out.positions
                                    .push([rel.x as f32, rel.y as f32, rel.z as f32]);
                                out.normals.push(nf);
                                out.colors.push(color);
                                for val in [rel.x, rel.y, rel.z] {
                                    hash = mix64(hash ^ ((val * 1e4).round() as i64 as u64));
                                }
                            }
                        }
                        for val in color {
                            hash = mix64(hash ^ ((val * 1e3).round() as i64 as u64));
                        }
                    }
                }
            }
        }
    }
    out.hash = hash;
    out
}

/// See [`MeshStyle::BccLattice`]: marching tetrahedra with midpoint cuts on the body-centred
/// lattice. Each cube owns the three octahedra on its positive faces (two cube centres and a
/// face), each split into four tetrahedra around the face's edges.
fn mesh_chunk_bcc_lattice<F: Field>(field: &F, coord: ChunkCoord, cell: f64) -> ChunkMesh {
    let n = CHUNK_CELLS;
    let m = n + 1;
    let base = [
        coord.0 as i64 * n as i64,
        coord.1 as i64 * n as i64,
        coord.2 as i64 * n as i64,
    ];
    let corner_pt = |l: [usize; 3]| {
        DVec3::new(
            (base[0] + l[0] as i64) as f64,
            (base[1] + l[1] as i64) as f64,
            (base[2] + l[2] as i64) as f64,
        ) * cell
    };
    let centre_pt = |l: [usize; 3]| corner_pt(l) + DVec3::splat(0.5 * cell);
    let idx = |l: [usize; 3]| (l[0] * m + l[1]) * m + l[2];
    let mut corner = vec![false; m * m * m];
    let mut centre = vec![false; m * m * m];
    for i in 0..m {
        for j in 0..m {
            for k in 0..m {
                corner[idx([i, j, k])] = field.density(corner_pt([i, j, k])) > 0.0;
                centre[idx([i, j, k])] = field.density(centre_pt([i, j, k])) > 0.0;
            }
        }
    }
    let origin = coord.origin(cell);
    let mut out = ChunkMesh {
        coord: Some(coord),
        origin,
        ..Default::default()
    };
    let mut hash = 0xBCC1_u64;
    let mut emit = |a: DVec3, b: DVec3, c: DVec3, toward: DVec3| {
        let mut nrm = (b - a).cross(c - a);
        if nrm.length_squared() < 1e-20 {
            return;
        }
        let (b, c) = if nrm.dot(toward) < 0.0 {
            nrm = -nrm;
            (c, b)
        } else {
            (b, c)
        };
        let nrm = nrm.normalize();
        let color = field.shade((a + b + c) / 3.0, nrm);
        let nf = [nrm.x as f32, nrm.y as f32, nrm.z as f32];
        for p in [a, b, c] {
            let rel = p - origin;
            out.positions
                .push([rel.x as f32, rel.y as f32, rel.z as f32]);
            out.normals.push(nf);
            out.colors.push(color);
            for v in [rel.x, rel.y, rel.z] {
                hash = mix64(hash ^ ((v * 1e4).round() as i64 as u64));
            }
        }
        for v in color {
            hash = mix64(hash ^ ((v * 1e3).round() as i64 as u64));
        }
    };
    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                let l0 = [i, j, k];
                for axis in 0..3 {
                    let mut l1 = l0;
                    l1[axis] += 1;
                    let (ja, ka) = axes_other(axis);
                    let apex = [
                        (centre_pt(l0), centre[idx(l0)]),
                        (centre_pt(l1), centre[idx(l1)]),
                    ];
                    // The four edges of the face at +axis: two along `ka` (fixed `ja`), two
                    // along `ja` (fixed `ka`).
                    for (fixed, along) in [(ja, ka), (ka, ja)] {
                        for s in 0..2usize {
                            let mut e1 = l1;
                            e1[fixed] += s;
                            let mut e2 = e1;
                            e2[along] += 1;
                            let verts = [apex[0].0, apex[1].0, corner_pt(e1), corner_pt(e2)];
                            let bits = [apex[0].1, apex[1].1, corner[idx(e1)], corner[idx(e2)]];
                            let solid: Vec<usize> = (0..4).filter(|&q| bits[q]).collect();
                            let air: Vec<usize> = (0..4).filter(|&q| !bits[q]).collect();
                            if solid.is_empty() || air.is_empty() {
                                continue;
                            }
                            let mid = |a: usize, b: usize| (verts[a] + verts[b]) * 0.5;
                            let mean = |cs: &[usize]| -> DVec3 {
                                cs.iter().map(|&c| verts[c]).sum::<DVec3>() / cs.len() as f64
                            };
                            let toward = mean(&air) - mean(&solid);
                            match (solid.len(), air.len()) {
                                (1, 3) => {
                                    let s0 = solid[0];
                                    emit(mid(s0, air[0]), mid(s0, air[1]), mid(s0, air[2]), toward);
                                }
                                (3, 1) => {
                                    let a0 = air[0];
                                    emit(
                                        mid(a0, solid[0]),
                                        mid(a0, solid[1]),
                                        mid(a0, solid[2]),
                                        toward,
                                    );
                                }
                                (2, 2) => {
                                    let (s0, s1) = (solid[0], solid[1]);
                                    let (a0, a1) = (air[0], air[1]);
                                    let q0 = mid(s0, a0);
                                    let q1 = mid(s0, a1);
                                    let q2 = mid(s1, a1);
                                    let q3 = mid(s1, a0);
                                    emit(q0, q1, q2, toward);
                                    emit(q0, q2, q3, toward);
                                }
                                _ => unreachable!(),
                            }
                        }
                    }
                }
            }
        }
    }
    out.hash = hash;
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// A solid ball: `density = r − |p − c|`.
    struct Ball {
        centre: DVec3,
        radius: f64,
    }

    impl Field for Ball {
        fn density(&self, p: DVec3) -> f64 {
            self.radius - (p - self.centre).length()
        }
        fn shade(&self, _c: DVec3, _n: DVec3) -> [f32; 3] {
            [0.5, 0.5, 0.5]
        }
    }

    fn vertex_key(p: [f32; 3]) -> [i64; 3] {
        [
            (p[0] * 1e4).round() as i64,
            (p[1] * 1e4).round() as i64,
            (p[2] * 1e4).round() as i64,
        ]
    }

    /// SPEC R8 test: a sphere meshes closed (every edge is shared by exactly two triangles,
    /// with opposite directions), its normals point out of the rock, and the enclosed volume
    /// (divergence theorem) is the ball's to a few per cent at this cell size.
    #[test]
    fn a_sphere_meshes_closed_outward_and_with_the_right_volume() {
        let cell = 0.8;
        let ball = Ball {
            centre: DVec3::new(12.3, 11.9, 13.1),
            radius: 7.0,
        };
        let mesh = mesh_chunk(&ball, ChunkCoord(0, 0, 0), cell);
        assert!(mesh.triangles() > 500, "{} triangles", mesh.triangles());
        let mut edges: HashMap<([i64; 3], [i64; 3]), i32> = HashMap::new();
        let mut volume = 0.0f64;
        let mut outward = 0usize;
        for t in 0..mesh.triangles() {
            let v: Vec<DVec3> = (0..3)
                .map(|k| {
                    let p = mesh.positions[t * 3 + k];
                    DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64) + mesh.origin
                })
                .collect();
            let n = (v[1] - v[0]).cross(v[2] - v[0]);
            let centroid = (v[0] + v[1] + v[2]) / 3.0;
            if n.dot(centroid - ball.centre) > 0.0 {
                outward += 1;
            }
            let stored = mesh.normals[t * 3];
            let stored = DVec3::new(stored[0] as f64, stored[1] as f64, stored[2] as f64);
            assert!(
                stored.dot(n) > 0.0,
                "stored normal disagrees with the winding"
            );
            // Signed volume of the tetrahedron from the origin.
            volume += v[0].dot(v[1].cross(v[2])) / 6.0;
            for k in 0..3 {
                let a = vertex_key(mesh.positions[t * 3 + k]);
                let b = vertex_key(mesh.positions[t * 3 + (k + 1) % 3]);
                *edges.entry((a, b)).or_default() += 1;
                *edges.entry((b, a)).or_default() -= 1;
            }
        }
        assert_eq!(
            outward,
            mesh.triangles(),
            "every face points out of the ball"
        );
        // Closed and consistently wound: every directed edge is cancelled by its reverse.
        let open: Vec<_> = edges.iter().filter(|(_, c)| **c != 0).collect();
        assert!(open.is_empty(), "{} unmatched edges", open.len());
        let expect = 4.0 / 3.0 * std::f64::consts::PI * ball.radius.powi(3);
        let err = (volume - expect).abs() / expect;
        assert!(
            err < 0.04,
            "volume {volume:.1} vs {expect:.1} ({:.1} %)",
            err * 100.0
        );
    }

    /// Two chunks sharing a face produce identical vertices on it (no cracks), and the same
    /// chunk meshes to the same hash every time.
    #[test]
    fn neighbouring_chunks_share_their_face_exactly_and_hash_deterministically() {
        let cell = 0.8;
        let ball = Ball {
            centre: DVec3::new(25.6, 10.0, 10.0),
            radius: 6.0,
        };
        let a = mesh_chunk(&ball, ChunkCoord(0, 0, 0), cell);
        let b = mesh_chunk(&ball, ChunkCoord(1, 0, 0), cell);
        assert_eq!(a.hash, mesh_chunk(&ball, ChunkCoord(0, 0, 0), cell).hash);
        assert_ne!(a.hash, b.hash);
        let on_face = |m: &ChunkMesh, x: f32| -> Vec<[i64; 3]> {
            let mut v: Vec<[i64; 3]> = m
                .positions
                .iter()
                .filter(|p| (p[0] - x).abs() < 1e-5)
                .map(|p| {
                    let w = [
                        p[0] as f64 + m.origin.x,
                        p[1] as f64 + m.origin.y,
                        p[2] as f64 + m.origin.z,
                    ];
                    [
                        (w[0] * 1e3).round() as i64,
                        (w[1] * 1e3).round() as i64,
                        (w[2] * 1e3).round() as i64,
                    ]
                })
                .collect();
            v.sort();
            v.dedup();
            v
        };
        let fa = on_face(&a, 25.6);
        let fb = on_face(&b, 0.0);
        assert!(fa.len() > 10, "{} shared vertices", fa.len());
        assert_eq!(fa, fb);
    }
}
