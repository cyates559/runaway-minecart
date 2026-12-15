//! The density field (SPEC §6.1): `density(p) > 0` is solid rock. Base solid, carved by a
//! swept pill around every track segment (the greybox tube's cross-section: a circle about an
//! axis above the rails, cut flat by a floor below them; a trench under a full gap; a pocket
//! past a dead end for its rubble), the clearance envelope kept empty, fbm roughness on the
//! walls, a near-flat floor so the dressing sits on it. Everything is a function of the world
//! position, the seed and the carve list alone, so a chunk meshes the same whenever it is built
//! (SPEC §14 chunk-hash determinism). f64, Bevy-free.

use std::collections::HashMap;

use glam::{DQuat, DVec3};

use crate::mesh::{ChunkCoord, Field, MeshStyle, CHUNK_CELLS};
use crate::noise::{fbm, gradient_noise};
use crate::rng::mix64;
use crate::track::{BlockKind, BranchKind, HazardKind, Segment, SegmentId, Track};

/// Depth of the pit under a full gap, metres below the tunnel floor, and the ramp at each end
/// (R6; the greybox tube and the voxel floor both read these).
pub const GAP_PIT_DEPTH: f64 = 3.0;
pub const GAP_PIT_RAMP: f64 = 1.5;
/// How far past the last rail a dead end's rubble pile starts, and how deep it is (R6).
pub const PILE_OFFSET: f64 = 1.2;
pub const PILE_DEPTH: f64 = 3.5;
/// The carve runs this far behind the first sample of a run, then closes: the cart starts in a
/// tunnel, not against a wall.
pub const START_CARVE_BACK: f64 = 10.0;
/// Every n-th track sample becomes a carve sample (0.5 m at `Δs` = 0.25 m).
const CARVE_STEP: usize = 2;
/// Chunks within this distance of an open leaf end that are not wholly behind its end plane are
/// left unmeshed: the continuation will carve there. Farther away the chunks are meshed and the
/// app un-meshes any a later segment touches (R8 `terrain::uncover_new_segments`).
pub const LEAF_EXCLUDE_RADIUS: f64 = 60.0;
/// The clearance envelope (SPEC §6.1): the cart's cross-section swept over every roll angle up
/// to `φ_fail`, plus the ties. Nothing solid may enter it.
pub const ENVELOPE_HALF_WIDTH: f64 = 1.1;
pub const ENVELOPE_BELOW: f64 = 0.3;
pub const ENVELOPE_ABOVE: f64 = 1.3;

/// Depth of the pit under the tunnel floor at arc length `s` (zero outside full gaps).
pub fn gap_pit_depth(seg: &Segment, s: f64) -> f64 {
    seg.hazards
        .iter()
        .filter(|h| h.kind == HazardKind::FullGap)
        .map(|h| {
            let a = (s - (h.s0 - 0.3)) / GAP_PIT_RAMP;
            let b = ((h.s1 + 0.3) - s) / GAP_PIT_RAMP;
            let t = a.min(b).clamp(0.0, 1.0);
            GAP_PIT_DEPTH * t * t * (3.0 - 2.0 * t)
        })
        .fold(0.0, f64::max)
}

/// How far past a segment's last sample its carve continues at full section before the rock
/// closes it: a dead end's pocket holds its rubble pile or buffer stop (the hemisphere of the
/// last pill then closes behind); a cut stub gets a short pocket (the §6.1 rock plug); an open
/// leaf is continued by the next segment and gets none.
pub fn end_extension(seg: &Segment) -> f64 {
    if !seg.ends_dead() {
        return 0.0;
    }
    let trap_end = seg.hazards.iter().any(|h| h.kind == HazardKind::DeadEnd);
    if !trap_end {
        return 1.0;
    }
    let buffer = seg.hazards.iter().any(|h| {
        matches!(
            h.kind,
            HazardKind::Block {
                kind: BlockKind::BufferStop
            }
        )
    });
    if buffer {
        3.0
    } else {
        PILE_OFFSET + PILE_DEPTH + 1.0
    }
}

/// Level (unbanked) basis for a tangent: `(right, up)`. The tunnel follows yaw and pitch only,
/// so its floor stays level through banked curves (the same rule as the greybox tube, R1).
pub fn level_basis(tangent: DVec3) -> (DVec3, DVec3) {
    let right = tangent.cross(DVec3::Y).normalize_or_zero();
    let right = if right.length_squared() < 0.5 {
        DVec3::X
    } else {
        right
    };
    let up = right.cross(tangent).normalize();
    (right, up)
}

/// The field's knobs (SPEC §16 "Chunk cell size" and friends; F2 "Terrain", applied by a rebuild).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DensityParams {
    /// How the surface is placed on the grid (the user's pick after R8: the lattice).
    pub mesh_style: MeshStyle,
    /// Tunnel radius about the axis, metres (the greybox tube's 3.5 m, so R1–R7's dressing fits).
    pub tunnel_radius: f64,
    /// Height of the tunnel axis above the rail plane.
    pub axis_height: f64,
    /// Floor height relative to the rail plane (negative: below the rails).
    pub floor: f64,
    /// Half-width of the trench under a full gap.
    pub pit_half_width: f64,
    /// fbm roughness amplitude on walls and ceiling, metres (positive moves rock inward).
    pub wall_noise: f64,
    /// Base wavelength of the roughness, metres; each octave halves it.
    pub noise_scale: f64,
    pub noise_octaves: u32,
    pub noise_gain: f64,
    /// Roughness amplitude on the floor (small: rocks and posts sit on it).
    pub floor_noise: f64,
    /// Slow variation of the tunnel radius along the track, metres, and its wavelength.
    pub radius_wobble: f64,
    pub radius_wobble_len: f64,
    /// Roughness fades to nothing within this distance of the clearance envelope.
    pub envelope_margin: f64,
    /// Marching-tetrahedra cell size, metres (32³ cells per chunk).
    pub cell_size: f64,
    /// Shading: ambient-occlusion strength (0 = none) and probe reach, metres.
    pub ao_strength: f64,
    pub ao_reach: f64,
    /// Per-face brightness jitter (fraction).
    pub color_jitter: f64,
    /// Strata: band height, metres, and brightness contrast between bands (fraction).
    pub strata_height: f64,
    pub strata_contrast: f64,
    /// The lattice grid's rotation relative to the world, degrees: a straight along a world axis
    /// then never lines up with the grid, so its facets do not repeat slice after slice.
    pub grid_yaw_deg: f64,
    pub grid_pitch_deg: f64,
    /// Add a per-seed yaw of up to ±`grid_yaw_seeded_deg` to `grid_yaw_deg`, so runs differ in
    /// how the grid meets the track (pitch stays as set: any pitch terraces level floors).
    pub grid_yaw_seeded_deg: f64,
    /// A per-sample-point hash offset of the density, metres, that breaks exact periodicity.
    pub dither: f64,
    /// Rock and floor-dirt colours, sRGB.
    pub rock: [f32; 3],
    pub dirt: [f32; 3],
}

impl Default for DensityParams {
    fn default() -> Self {
        Self {
            mesh_style: MeshStyle::Lattice,
            tunnel_radius: 3.25,
            axis_height: 0.8,
            floor: -1.2,
            pit_half_width: 2.2,
            wall_noise: 0.35,
            noise_scale: 6.0,
            noise_octaves: 3,
            noise_gain: 0.5,
            floor_noise: 0.05,
            radius_wobble: 0.25,
            radius_wobble_len: 35.0,
            envelope_margin: 0.6,
            cell_size: 0.8,
            ao_strength: 0.55,
            ao_reach: 1.2,
            color_jitter: 0.06,
            strata_height: 2.6,
            strata_contrast: 0.12,
            grid_yaw_deg: 0.0,
            grid_pitch_deg: 0.0,
            grid_yaw_seeded_deg: 20.0,
            dither: 0.25,
            rock: [0.46, 0.44, 0.41],
            dirt: [0.42, 0.35, 0.27],
        }
    }
}

impl DensityParams {
    /// A hash of every value, so a settings change is noticed (the terrain rebuilds).
    pub fn hash(&self) -> u64 {
        let mut h = 0x5EED_u64;
        let mut mix = |x: f64| {
            h = mix64(h ^ (x * 1e6).round() as i64 as u64);
        };
        for v in [
            self.tunnel_radius,
            self.axis_height,
            self.floor,
            self.pit_half_width,
            self.wall_noise,
            self.noise_scale,
            self.noise_octaves as f64,
            self.noise_gain,
            self.floor_noise,
            self.radius_wobble,
            self.radius_wobble_len,
            self.envelope_margin,
            self.cell_size,
            self.ao_strength,
            self.ao_reach,
            self.color_jitter,
            self.strata_height,
            self.strata_contrast,
            self.mesh_style as u8 as f64,
            self.grid_yaw_deg,
            self.grid_pitch_deg,
            self.grid_yaw_seeded_deg,
            self.dither,
        ] {
            mix(v);
        }
        for c in self.rock.iter().chain(self.dirt.iter()) {
            mix(*c as f64);
        }
        h
    }

    /// How far from a carve sample's position rock can still be affected by it.
    /// How far from a pill's rail point its carve can reach: the top of the section (the axis
    /// height plus the radius) or the bottom of the deepest pocket (the rubble pile's floor),
    /// whichever is farther, plus the wobble, the roughness and a margin. A point farther than
    /// this from every pill is solid without looking (so the figure must cover every carved
    /// point, else the surface snaps to the grid there).
    pub fn reach(&self) -> f64 {
        let top = self.axis_height + self.tunnel_radius;
        let bottom = -(self.floor - PILE_DEPTH.max(GAP_PIT_DEPTH));
        top.max(bottom) + self.radius_wobble + self.wall_noise + 0.6
    }
}

/// One pill of the carve: the track frame at a point, the tunnel radius and floor there.
#[derive(Clone, Copy, Debug)]
pub struct CarveSample {
    /// The rail-plane centre line point.
    pub pos: DVec3,
    pub tangent: DVec3,
    /// Level basis (see [`level_basis`]).
    pub right: DVec3,
    pub up: DVec3,
    pub radius: f64,
    /// Floor height relative to the rail plane, the pit under a full gap included.
    pub floor: f64,
    /// Half the spacing to the neighbouring pills: the straight part of this one.
    pub half_len: f64,
    /// A Trap branch: the rock is darker and browner (the R6 tell carried into the terrain).
    pub trap: bool,
    pub s: f64,
    pub seg: SegmentId,
}

/// The carve list: every pill of every segment (stubs and discarded branches included, §6.1),
/// bucketed in a uniform grid for the nearest-pill search.
pub struct TrackCarve {
    pub samples: Vec<CarveSample>,
    grid: HashMap<(i32, i32, i32), Vec<u32>>,
    cell: f64,
    /// Distance from a pill's `pos` beyond which it cannot affect the density.
    pub reach: f64,
    pub min: DVec3,
    pub max: DVec3,
}

impl TrackCarve {
    pub fn from_track(track: &Track, seed: u64, params: &DensityParams) -> Self {
        let reach = params.reach();
        let mut samples = Vec::new();
        let step = CARVE_STEP as f64 * crate::SAMPLE_SPACING;
        let radius_at = |s: f64| -> f64 {
            params.tunnel_radius
                + params.radius_wobble
                    * gradient_noise(
                        seed ^ 0x7E55,
                        DVec3::new(s / params.radius_wobble_len.max(1.0), 0.37, 0.61),
                    )
        };
        for seg in track.segments() {
            let trap = seg.info.kind == BranchKind::Trap;
            let n = seg.samples.len();
            let mut push = |pos: DVec3, tangent: DVec3, s: f64, pit: f64| {
                let (right, up) = level_basis(tangent);
                samples.push(CarveSample {
                    pos,
                    tangent,
                    right,
                    up,
                    radius: radius_at(s),
                    floor: params.floor - pit,
                    half_len: step * 0.5,
                    trap,
                    s,
                    seg: seg.id,
                });
            };
            // Behind the first sample of the run: a short tunnel that then closes.
            if seg.parent.is_none() {
                let f = &seg.samples[0].frame;
                let s0 = seg.s_start();
                let mut back = step;
                while back <= START_CARVE_BACK {
                    push(f.pos - f.tangent * back, f.tangent, s0 - back, 0.0);
                    back += step;
                }
            }
            let mut i = 0;
            while i < n {
                let smp = &seg.samples[i];
                push(
                    smp.frame.pos,
                    smp.frame.tangent,
                    smp.s,
                    gap_pit_depth(seg, smp.s),
                );
                if i == n - 1 {
                    break;
                }
                i = (i + CARVE_STEP).min(n - 1);
            }
            // The pocket past a dead end, along the end tangent.
            let ext = end_extension(seg);
            if ext > 0.0 {
                let f = &seg.samples[n - 1].frame;
                let s_end = seg.s_end();
                let mut d = step;
                while d <= ext {
                    push(f.pos + f.tangent * d, f.tangent, s_end + d, 0.0);
                    d += step;
                }
            }
        }
        let cell = reach.max(1.0);
        let mut grid: HashMap<(i32, i32, i32), Vec<u32>> = HashMap::new();
        let mut min = DVec3::splat(f64::INFINITY);
        let mut max = DVec3::splat(f64::NEG_INFINITY);
        for (i, smp) in samples.iter().enumerate() {
            grid.entry(Self::key(smp.pos, cell))
                .or_default()
                .push(i as u32);
            min = min.min(smp.pos - DVec3::splat(reach));
            max = max.max(smp.pos + DVec3::splat(reach));
        }
        Self {
            samples,
            grid,
            cell,
            reach,
            min,
            max,
        }
    }

    fn key(p: DVec3, cell: f64) -> (i32, i32, i32) {
        (
            (p.x / cell).floor() as i32,
            (p.y / cell).floor() as i32,
            (p.z / cell).floor() as i32,
        )
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// Indices of every pill that can affect a point inside `[min, max]`.
    pub fn candidates(&self, min: DVec3, max: DVec3) -> Vec<u32> {
        let lo = Self::key(min - DVec3::splat(self.reach), self.cell);
        let hi = Self::key(max + DVec3::splat(self.reach), self.cell);
        let mut out = Vec::new();
        for x in lo.0..=hi.0 {
            for y in lo.1..=hi.1 {
                for z in lo.2..=hi.2 {
                    if let Some(v) = self.grid.get(&(x, y, z)) {
                        out.extend_from_slice(v);
                    }
                }
            }
        }
        out.sort_unstable();
        out
    }
}

/// Local coordinates of a point relative to its nearest pill.
#[derive(Clone, Copy, Debug)]
pub struct Local {
    /// Lateral (+ right) and height above the rail plane, in the pill's level frame.
    pub x: f64,
    pub y: f64,
    /// How far the point lies beyond the pill's straight part along the track (zero inside a
    /// tunnel, positive only past a chain's end, where the hemisphere closes it).
    pub z_pen: f64,
    pub floor: f64,
    pub trap: bool,
    pub s: f64,
}

/// The density field of one run: the carve list plus the seed and knobs.
pub struct DensityField {
    pub params: DensityParams,
    pub seed: u64,
    pub carve: TrackCarve,
    /// Grid space → world space (the grid's rotation).
    rot: DQuat,
}

impl DensityField {
    pub fn new(track: &Track, seed: u64, params: DensityParams) -> Self {
        let seeded = params.grid_yaw_seeded_deg * unit_signed(mix64(seed ^ 0x9A4D_7A77));
        let rot = DQuat::from_rotation_y((params.grid_yaw_deg + seeded).to_radians())
            * DQuat::from_rotation_x(params.grid_pitch_deg.to_radians());
        Self {
            carve: TrackCarve::from_track(track, seed, &params),
            params,
            seed,
            rot,
        }
    }

    /// The grid's rotation (grid space → world space). Chunk meshes are in grid space,
    /// relative to their grid-space origin.
    pub fn grid_rotation(&self) -> DQuat {
        self.rot
    }

    pub fn to_world(&self, grid: DVec3) -> DVec3 {
        self.rot * grid
    }

    pub fn to_grid(&self, world: DVec3) -> DVec3 {
        self.rot.inverse() * world
    }

    /// Density at `p` (positive = solid), searching the whole carve.
    pub fn density(&self, p: DVec3) -> f64 {
        let idx = self.carve.candidates(p, p);
        self.density_among(&idx, p)
    }

    /// The carve's signed distance at `p` (positive outside the tunnels = solid, before any
    /// roughness) and the local coordinates relative to the nearest pill, over the given pills.
    pub fn carve_sd(&self, idx: &[u32], p: DVec3) -> (f64, Option<Local>) {
        let reach2 = self.carve.reach * self.carve.reach;
        let mut best = self.carve.reach;
        let mut local = None;
        let w_pit = self.params.pit_half_width;
        let h = self.params.axis_height;
        for &i in idx {
            let n = &self.carve.samples[i as usize];
            let rel = p - n.pos;
            if rel.length_squared() > reach2 {
                continue;
            }
            let z = rel.dot(n.tangent);
            let x = rel.dot(n.right);
            let y = rel.dot(n.up);
            let z_pen = (z.abs() - n.half_len).max(0.0);
            // The section: a circle about the axis, plus a trench down to a lowered floor.
            let dy = y - h;
            let mut shape = (x * x + dy * dy + z_pen * z_pen).sqrt() - n.radius;
            if n.floor < self.params.floor - 1e-6 {
                let slot = (x.abs() - w_pit).max(dy);
                let slot = (slot.max(0.0).powi(2) + z_pen * z_pen).sqrt() + slot.min(0.0);
                shape = shape.min(slot);
            }
            let sd = shape.max(n.floor - y);
            if sd < best {
                best = sd;
                local = Some(Local {
                    x,
                    y,
                    z_pen,
                    floor: n.floor,
                    trap: n.trap,
                    s: n.s,
                });
            }
        }
        (best, local)
    }

    /// Density at `p` over the given pills (a chunk's candidates), roughness included.
    pub fn density_among(&self, idx: &[u32], p: DVec3) -> f64 {
        let (sd, local) = self.carve_sd(idx, p);
        let Some(l) = local else {
            return sd;
        };
        // The clearance envelope is air, whatever the knobs say.
        // (Past a chain's end the envelope ends too, else the clamp would punch a box-shaped
        // hole through the closing wall.)
        let env = (l.x.abs() - ENVELOPE_HALF_WIDTH)
            .max((-ENVELOPE_BELOW - l.y).max(l.y - ENVELOPE_ABOVE))
            .max(l.z_pen);
        if env < 0.1 {
            return sd.min(-0.05);
        }
        let w_env = smoothstep((env - 0.1) / self.params.envelope_margin.max(1e-3));
        // Walls and ceiling are rough; the floor nearly flat.
        let t_floor = (l.y - l.floor).clamp(0.0, 1.0);
        let amp =
            self.params.floor_noise + (self.params.wall_noise - self.params.floor_noise) * t_floor;
        let n = fbm(
            self.seed,
            p,
            self.params.noise_scale,
            self.params.noise_octaves,
            self.params.noise_gain,
        );
        let d = if self.params.dither > 0.0 {
            let q = |v: f64| (v * 100.0).round() as i64 as u64;
            self.params.dither
                * unit_signed(mix64(
                    self.seed
                        ^ 0xD17E
                        ^ q(p.x).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                        ^ q(p.y).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
                        ^ q(p.z).wrapping_mul(0x1656_67B1_9E37_79F9),
                ))
        } else {
            0.0
        };
        // The dither follows the roughness profile, so the floor stays nearly clean.
        let d_weight = amp / self.params.wall_noise.max(1e-6);
        sd + amp * w_env * n + w_env * d_weight * d
    }

    /// The nearest pill's local coordinates at `p`, if within reach.
    pub fn local_at(&self, p: DVec3) -> Option<Local> {
        let idx = self.carve.candidates(p, p);
        self.carve_sd(&idx, p).1
    }

    /// March a ray from `from` along `dir` until it enters rock, up to `max_dist`; the surface
    /// point, refined by bisection. For hanging lamps and props on the real wall.
    pub fn wall_hit(&self, from: DVec3, dir: DVec3, max_dist: f64) -> Option<DVec3> {
        let dir = dir.normalize_or_zero();
        if dir == DVec3::ZERO {
            return None;
        }
        let to = from + dir * max_dist;
        let idx = self.carve.candidates(from.min(to), from.max(to));
        // In the lattice style the surface is the boundary between the grid vertices' cells
        // (solid or air by the vertex), so sample the nearest vertex instead of the point.
        let cell = self.params.cell_size;
        let solid = |p: DVec3| {
            let q = if self.params.mesh_style == MeshStyle::Lattice {
                self.to_world((self.to_grid(p) / cell).round() * cell)
            } else {
                p
            };
            self.density_among(&idx, q) > 0.0
        };
        // Starting inside rock (or outside the carve, past the planned region): no surface.
        if solid(from) {
            return None;
        }
        let step = 0.1;
        let mut t0 = 0.0;
        let mut t = step;
        while t <= max_dist {
            if solid(from + dir * t) {
                let (mut a, mut b) = (t0, t);
                for _ in 0..8 {
                    let m = (a + b) * 0.5;
                    if solid(from + dir * m) {
                        b = m;
                    } else {
                        a = m;
                    }
                }
                return Some(from + dir * ((a + b) * 0.5));
            }
            t0 = t;
            t += step;
        }
        None
    }

    /// A chunk-local view of the field: the pills that can affect the chunk (and the shading
    /// probes around it), so a chunk's 33³ samples never search the grid.
    pub fn chunk_field(&self, coord: ChunkCoord) -> ChunkField<'_> {
        let cell = self.params.cell_size;
        let origin = coord.origin(cell);
        let size = CHUNK_CELLS as f64 * cell;
        let pad = DVec3::splat(self.params.ao_reach + 1.0);
        let (mut lo, mut hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
        for k in 0..8 {
            let c = self.to_world(
                origin
                    + DVec3::new(
                        if k & 1 != 0 { size } else { 0.0 },
                        if k & 2 != 0 { size } else { 0.0 },
                        if k & 4 != 0 { size } else { 0.0 },
                    ),
            );
            lo = lo.min(c);
            hi = hi.max(c);
        }
        let idx = self.carve.candidates(lo - pad, hi + pad);
        ChunkField { field: self, idx }
    }

    /// The chunks the carve touches, nearest to the start of the run first, minus those a
    /// continuation of an open leaf could still carve (every chunk with a corner less than
    /// `reach` behind a leaf end's plane; see `notes/rounds/R8.md`).
    pub fn chunks(&self, leaf_ends: &[LeafEnd]) -> Vec<ChunkCoord> {
        let cell = self.params.cell_size;
        let reach = self.carve.reach;
        let mut first_s: HashMap<ChunkCoord, f64> = HashMap::new();
        for smp in &self.carve.samples {
            let g = self.to_grid(smp.pos);
            for c in
                crate::mesh::chunks_touching(g - DVec3::splat(reach), g + DVec3::splat(reach), cell)
            {
                let e = first_s.entry(c).or_insert(f64::INFINITY);
                *e = e.min(smp.s);
            }
        }
        let mut out: Vec<(f64, ChunkCoord)> = first_s
            .into_iter()
            .filter(|(c, _)| self.chunk_is_settled(*c, leaf_ends))
            .map(|(c, s)| (s, c))
            .collect();
        out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        out.into_iter().map(|(_, c)| c).collect()
    }

    /// Could a continuation of an open leaf carve this chunk soon? Not when the chunk is farther
    /// than [`LEAF_EXCLUDE_RADIUS`] from the leaf end, or wholly at least `reach` behind the
    /// end's plane (the next piece starts forward of it).
    pub fn chunk_is_settled(&self, coord: ChunkCoord, leaf_ends: &[LeafEnd]) -> bool {
        let cell = self.params.cell_size;
        let o = coord.origin(cell);
        let size = CHUNK_CELLS as f64 * cell;
        let centre = self.to_world(o + DVec3::splat(size * 0.5));
        let half_diag = size * 0.5 * 3f64.sqrt();
        leaf_ends.iter().all(|leaf| {
            if centre.distance(leaf.pos) > LEAF_EXCLUDE_RADIUS + half_diag {
                return true;
            }
            (0..8).all(|k| {
                let c = self.to_world(
                    o + DVec3::new(
                        if k & 1 != 0 { size } else { 0.0 },
                        if k & 2 != 0 { size } else { 0.0 },
                        if k & 4 != 0 { size } else { 0.0 },
                    ),
                );
                leaf.tangent.dot(c - leaf.pos) <= -self.carve.reach
            })
        })
    }

    /// Every chunk whose rock could be within `reach` of these track points (the chunks a tube
    /// chunk needs before it can be hidden).
    pub fn chunks_near(&self, points: impl IntoIterator<Item = DVec3>) -> Vec<ChunkCoord> {
        let cell = self.params.cell_size;
        let reach = self.carve.reach;
        let mut out: Vec<ChunkCoord> = points
            .into_iter()
            .flat_map(|p| {
                let g = self.to_grid(p);
                crate::mesh::chunks_touching(g - DVec3::splat(reach), g + DVec3::splat(reach), cell)
            })
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// Face colour (sRGB) at a surface point with the given outward normal and occlusion in
    /// `[0, 1]`: rock strata by height with a per-band tint, floor dirt where the face points
    /// up, the Trap's darker brown, a per-face jitter, and the occlusion darkening.
    pub fn shade_at(
        &self,
        p: DVec3,
        normal: DVec3,
        occlusion: f64,
        local: Option<Local>,
    ) -> [f32; 3] {
        let pr = &self.params;
        // Strata: bands of `strata_height`, each with its own brightness and warmth, with the
        // band boundaries wavy so they do not read as a ruler.
        let wave =
            0.6 * gradient_noise(self.seed ^ 0x57A7, DVec3::new(p.x * 0.05, 0.3, p.z * 0.05));
        let band = ((p.y + wave) / pr.strata_height.max(0.1)).floor() as i64;
        let bh = mix64(self.seed ^ (band as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xB4D5);
        let bright = 1.0 + pr.strata_contrast * unit_signed(bh);
        let warm = unit_signed(mix64(bh ^ 0x77));
        let mut c = [
            pr.rock[0] as f64 * bright * (1.0 + 0.06 * warm),
            pr.rock[1] as f64 * bright * (1.0 + 0.02 * warm),
            pr.rock[2] as f64 * bright * (1.0 - 0.06 * warm),
        ];
        // Floor dirt where the face points up.
        let upness = ((normal.dot(DVec3::Y) - 0.55) / 0.3).clamp(0.0, 1.0);
        for (k, v) in c.iter_mut().enumerate() {
            *v = *v * (1.0 - upness) + pr.dirt[k] as f64 * upness;
        }
        if local.is_some_and(|l| l.trap) {
            c = [c[0] * 0.78 * 1.04, c[1] * 0.78 * 0.96, c[2] * 0.78 * 0.88];
        }
        // Per-face jitter from the quantised centroid (the same face shades the same in any
        // chunk order).
        let q = |v: f64| (v * 100.0).round() as i64 as u64;
        let j = unit_signed(mix64(
            self.seed
                ^ q(p.x).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                ^ q(p.y).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
                ^ q(p.z).wrapping_mul(0x1656_67B1_9E37_79F9),
        ));
        let f = 1.0 + pr.color_jitter * j;
        let ao = 1.0 - pr.ao_strength * occlusion.clamp(0.0, 1.0);
        [
            (c[0] * f * ao).clamp(0.0, 1.0) as f32,
            (c[1] * f * ao).clamp(0.0, 1.0) as f32,
            (c[2] * f * ao).clamp(0.0, 1.0) as f32,
        ]
    }
}

/// `[-1, 1]` from a hash.
fn unit_signed(h: u64) -> f64 {
    (h >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

fn smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// An open end of the planned tree: the next segment will continue from here, so the rock
/// ahead of it is not settled yet.
#[derive(Clone, Copy, Debug)]
pub struct LeafEnd {
    pub pos: DVec3,
    pub tangent: DVec3,
}

/// The open leaf ends of a track: live segments with no child whose rails do not end.
pub fn leaf_ends(track: &Track) -> Vec<LeafEnd> {
    track
        .segments()
        .filter(|seg| !seg.ends_dead() && !track.segments().any(|c| c.parent == Some(seg.id)))
        .map(|seg| {
            let f = &seg.samples[seg.samples.len() - 1].frame;
            LeafEnd {
                pos: f.pos,
                tangent: f.tangent,
            }
        })
        .collect()
}

/// A chunk's view of a [`DensityField`]: a fixed candidate list.
pub struct ChunkField<'a> {
    field: &'a DensityField,
    idx: Vec<u32>,
}

impl ChunkField<'_> {
    pub fn candidates(&self) -> usize {
        self.idx.len()
    }
}

impl Field for ChunkField<'_> {
    /// `p` is in grid space (the mesher's frame).
    fn density(&self, p: DVec3) -> f64 {
        self.field.density_among(&self.idx, self.field.to_world(p))
    }

    fn shade(&self, centroid: DVec3, normal: DVec3) -> [f32; 3] {
        // Cheap ambient occlusion: how many probes a short way out along (and around) the
        // normal are inside rock. A crevice or a floor-wall corner darkens; an open wall does not.
        let reach = self.field.params.ao_reach;
        let occlusion = if self.field.params.ao_strength > 0.0 {
            let u = normal.any_orthonormal_vector();
            let v = normal.cross(u);
            let probes = [
                normal * (0.35 * reach),
                normal * (0.7 * reach),
                normal * (1.4 * reach),
                (normal * 0.6 + u * 0.8).normalize() * (0.8 * reach),
                (normal * 0.6 - u * 0.8).normalize() * (0.8 * reach),
                (normal * 0.6 + v * 0.8).normalize() * (0.8 * reach),
                (normal * 0.6 - v * 0.8).normalize() * (0.8 * reach),
            ];
            let solid = probes
                .iter()
                .filter(|d| {
                    self.field
                        .density_among(&self.idx, self.field.to_world(centroid + **d))
                        > 0.0
                })
                .count();
            solid as f64 / probes.len() as f64
        } else {
            0.0
        };
        let centroid_w = self.field.to_world(centroid);
        let normal_w = self.field.rot * normal;
        let local = self.field.carve_sd(&self.idx, centroid_w).1;
        self.field.shade_at(centroid_w, normal_w, occlusion, local)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::track::{PlanParams, Planner, Track};

    fn seed_track(seed: u64, dist: f64) -> Track {
        let mut track = Track::new();
        Planner::new(seed, PlanParams::default()).plan_to(&mut track, dist);
        track
    }

    /// The rails and the whole clearance envelope are air along every segment; the floor is
    /// below the ties (SPEC §6.1, R8 checklist "no rock ever intersects the rails or the cart").
    #[test]
    fn track_and_envelope_are_always_air() {
        for seed in [1u64, 4, 9] {
            let track = seed_track(seed, 900.0);
            let field = DensityField::new(&track, seed, DensityParams::default());
            let mut checked = 0;
            for seg in track.segments() {
                for smp in seg.samples.iter().step_by(3) {
                    let f = &smp.frame;
                    let (right, up) = level_basis(f.tangent);
                    for (x, y) in [
                        (0.0, 0.0),
                        (0.45, 0.0),
                        (-0.45, 0.0),
                        (1.1, -0.3),
                        (-1.1, -0.3),
                        (1.1, 1.3),
                        (-1.1, 1.3),
                        (0.0, 1.3),
                        (0.0, -0.3),
                        (0.65, -0.3),
                    ] {
                        let p = f.pos + right * x + up * y;
                        let d = field.density(p);
                        assert!(
                            d < 0.0,
                            "seed {seed} s = {:.1}: ({x}, {y}) has density {d}",
                            smp.s
                        );
                        checked += 1;
                    }
                }
            }
            assert!(checked > 1000);
        }
    }

    /// The floor is flat where dressing sits, pits open under full gaps, dead ends get a
    /// pocket and then close, the run starts in a tunnel that closes behind it.
    #[test]
    fn floor_pits_and_dead_end_pockets() {
        let track = seed_track(18, 700.0);
        let field = DensityField::new(&track, 18, DensityParams::default());
        let jump = track
            .live_segments()
            .find(|s| s.hazards.iter().any(|h| h.kind == HazardKind::FullGap))
            .expect("seed 18 has a jump");
        let hz = jump
            .hazards
            .iter()
            .find(|h| h.kind == HazardKind::FullGap)
            .unwrap();
        let mid = (hz.s0 + hz.s1) * 0.5;
        let f = jump.eval(mid);
        let (_, up) = level_basis(f.tangent);
        // Under the gap the floor is gone: 2.5 m below the normal floor is still air.
        assert!(field.density(f.pos + up * (-1.2 - 2.5)) < 0.0);
        // Away from the gap, 0.3 m below the floor is rock and 0.3 m above it is air.
        let f2 = jump.eval(hz.s0 - 12.0);
        let (_, up2) = level_basis(f2.tangent);
        assert!(field.density(f2.pos + up2 * (-1.2 - 0.3)) > 0.0);
        assert!(field.density(f2.pos + up2 * (-1.2 + 0.3)) < 0.0);
        // A dead end: the axis is air 3 m past the last rail and rock 12 m past it.
        let track = seed_track(9, 900.0);
        let field = DensityField::new(&track, 9, DensityParams::default());
        let end = track
            .segments()
            .find(|s| s.ends_dead() && s.hazards.iter().any(|h| h.kind == HazardKind::DeadEnd))
            .expect("seed 9 has a Trap dead end within 900 m");
        let f = end.eval(end.s_end());
        let (_, up) = level_basis(f.tangent);
        let axis = f.pos + up * 0.8;
        assert!(field.density(axis + f.tangent * 3.0) < 0.0);
        assert!(field.density(axis + f.tangent * 12.0) > 0.0);
        // Behind the start of the run: air 5 m back, rock 20 m back.
        let first = track.segments().next().unwrap();
        let f0 = &first.samples[0].frame;
        let (_, up0) = level_basis(f0.tangent);
        assert!(field.density(f0.pos + up0 * 0.8 - f0.tangent * 5.0) < 0.0);
        assert!(field.density(f0.pos + up0 * 0.8 - f0.tangent * 20.0) > 0.0);
    }

    /// `wall_hit` finds the rock from the axis within the tunnel radius plus the roughness.
    #[test]
    fn wall_hit_lands_on_the_surface() {
        let track = seed_track(1, 400.0);
        let params = DensityParams {
            mesh_style: MeshStyle::Smooth,
            dither: 0.0,
            ..DensityParams::default()
        };
        let field = DensityField::new(&track, 1, params);
        let seg = track.segments().nth(2).unwrap();
        let f = seg.eval(seg.s_start() + 10.0);
        let (right, up) = level_basis(f.tangent);
        let from = f.pos + up * 2.1;
        let hit = field
            .wall_hit(from, right, 6.0)
            .expect("a wall to the right");
        let dist = (hit - from).length();
        assert!((2.6..=4.3).contains(&dist), "wall at {dist} m");
        assert!(field.density(hit + right * 0.05) > 0.0 && field.density(hit - right * 0.05) < 0.0);
        assert!(field.wall_hit(from, f.tangent, 3.0).is_none());
        // Outside the carve (far behind the start) there is no surface to hang anything on.
        let far =
            track.segments().next().unwrap().samples[0].frame.pos - DVec3::new(0.0, 0.0, 200.0);
        assert!(field.wall_hit(far, right, 6.0).is_none());
    }
}
