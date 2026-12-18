//! The ballast bed under the ties (R8, reworked in R10 after the user's notes: "less uniform
//! and more noisy and gravely"; "the ballast comes up so high, like a mountain"; the fix panes,
//! 2026-12-17: "replace more and more of the ballast with timber", then "just either or"). One
//! mesh per track chunk: a crushed-stone bed as narrow strips of jittered facets with loose
//! stones along the shoulders, plus the timber that takes over where the bed cannot carry the
//! rails: a whole piece whose steepest grade passes 4° or steepest bank 12° rides on two
//! stringers under the rails, the stringers on cribs every [`CRIB_SPACING`], about 0.4 m over
//! the dirt (the carve lowers the floor there, `density::TIMBER_FLOOR_DROP`); at a pit lip a
//! bent with stringers carries the last metres; over a cavern a trestle; at a piece joint
//! between a bedded and a timbered piece the bed tapers out and a short bent stands.
//!
//! Decisions (user, 2026-12-16 "R10 opening" and 2026-12-17 ×4): top 0.2 m past the tie ends;
//! the shoulders' feet on a fixed line 2.0 m from the track centre, on the probed floor ("the
//! desire is for it to take up the same width on the floor"); a dirt-coloured apron from the
//! foot a metre out, riding on the highest of the dirt's stair steps, with a lip down into the
//! dirt at its rim ("the ballast has a sawtooth look because of the stair steps of the dirt");
//! the floor 0.6 m under the rails; bed or timber per piece, never mixed; at a full gap the bed
//! tapers out and the last metres of rail stand on a bent.

use bevy::prelude::*;
use glam::DVec3;
use minecart_gen::density::{
    gap_pit_depth, segment_timbered, timber_carry, BedJoints, DensityField, DensityParams,
    GAP_PIT_LEAD, TIMBER_FLOOR_DROP,
};
use minecart_gen::space::{SpaceKind, SpaceLayout, Span};
use minecart_gen::track::{Frame, HazardKind, Sample, Segment};

use super::meshes::{jitter, FlatMesh};
use super::terrain::BallastLook;
use super::timber;
use super::track::{
    empty_mesh, level_basis, ring_indices, separation, Siblings, GAUGE_HALF, RAIL_SPLIT_SEP,
    RAIL_STEP,
};
use super::world::WorldOffset;

/// Over this distance before the pit lead (and before a piece joint against timber) the bed
/// sinks into the floor and narrows to nothing.
pub const LIP_TAPER: f64 = 1.5;
/// The lip bent stands this far back from the last rail.
pub const LIP_BENT_BACK: f64 = 0.7;
/// Cribs under the stringers of a timbered piece, every so many metres.
pub const CRIB_SPACING: f64 = 2.4;
/// Trestle bents under a cavern crossing, every this many metres (SPEC §6: "bents every
/// 4 m").
pub const BENT_SPACING: f64 = 4.0;
/// The ground beside the bed is probed every this many metres of arc length (world-fixed
/// multiples, so a chunk border changes nothing) and interpolated between.
pub const FOOT_PROBE_SPACING: f64 = 1.0;
/// The bed and its apron ride this far over the highest dirt step found within a probe
/// spacing, so no tread pokes up through them.
pub const APRON_RIDE: f64 = 0.04;
/// The apron's rim drops this far straight down into the dirt, so the dirt's steps meet a
/// dirt-coloured face wherever they are lower than the apron.
pub const APRON_LIP: f64 = 0.45;
/// How far the foot sits under the apron's surface (a hair, so the gravel's edge is seen).
pub const FOOT_SINK: f64 = 0.02;
/// Points of the apron on each side of a profile ring: the rim and the lip's bottom.
const APRON_PTS: usize = 2;
/// Shoulder strip boundaries as fractions of the shoulder's drop: the upper part is what shows
/// above the floor, so it gets the narrow strips.
const SHOULDER_FRACS: [f64; 3] = [0.22, 0.45, 1.0];
/// Strips across the top.
const TOP_STRIPS: usize = 4;

/// The frame the bed is built in at one point of the track: the track's own (the bed tilts
/// with the rails), its origin on the rail centre line, the top plane `top_below_rail` under
/// it.
#[derive(Clone, Copy, Debug)]
pub struct BedFrame {
    pub centre: DVec3,
    pub tangent: DVec3,
    pub right: DVec3,
    pub up: DVec3,
    /// The track's bank at this point, radians (positive raises the left rail; the tests read
    /// it).
    #[allow(dead_code)]
    pub bank: f64,
}

/// The track's bank at a frame, radians, in the turtle's convention (positive: `up` tilts
/// toward `right`, so the left rail is the high one).
pub fn bank_of(f: &Frame) -> f64 {
    let (r, u) = level_basis(f.tangent);
    f.up.dot(r).atan2(f.up.dot(u))
}

pub fn bed_frame(f: &Frame) -> BedFrame {
    BedFrame {
        centre: f.pos,
        tangent: f.tangent,
        right: f.right,
        up: f.up,
        bank: bank_of(f),
    }
}

/// The bed as the pits, caverns and piece joints leave it: `None` over a pit (from
/// `GAP_PIT_LEAD` before the last rail to the same past the first rail after it) and over a
/// cavern (the track crosses it on a trestle), else the taper factor in `(0, 1]` toward them
/// and toward a joint in `joints` (a bedded piece meeting a timbered one): 1 is the full
/// profile, smaller sinks and narrows it on the way.
pub fn bed_cut(seg: &Segment, s: f64, space: &SpaceLayout, joints: BedJoints) -> Option<f64> {
    let mut t: f64 = 1.0;
    let mut cut = |a: f64, b: f64| -> bool {
        if s > a && s < b {
            return true;
        }
        let d = if s <= a { a - s } else { s - b };
        t = t.min((d / LIP_TAPER).clamp(0.0, 1.0));
        false
    };
    for h in seg.hazards.iter().filter(|h| h.kind == HazardKind::FullGap) {
        if cut(h.s0 - GAP_PIT_LEAD, h.s1 + GAP_PIT_LEAD) {
            return None;
        }
    }
    for sp in space.open_spans(s - LIP_TAPER - 1.0, s + LIP_TAPER + 1.0) {
        if sp.kind == SpaceKind::Cavern && cut(sp.s0, sp.s1) {
            return None;
        }
    }
    if joints.start {
        t = t.min(((s - seg.s_start()) / LIP_TAPER).clamp(0.0, 1.0));
    }
    if joints.end {
        t = t.min(((seg.s_end() - s) / LIP_TAPER).clamp(0.0, 1.0));
    }
    Some(t)
}

/// The bed at `s`: [`bed_cut`], and nothing at all on a timbered piece (a grade over 4°, a
/// bank over 12°, whole pieces: `timber_carry`, user 2026-12-17); `None` where there is no bed.
pub fn bed_factor(seg: &Segment, s: f64, space: &SpaceLayout, joints: BedJoints) -> Option<f64> {
    let t = bed_cut(seg, s, space, joints)?;
    let t = t.min(1.0 - timber_carry(seg));
    (t > 1e-3).then_some(t)
}

/// The cavern spans the track crosses between `s_lo` and `s_hi` (R10).
pub fn caverns_between(space: &SpaceLayout, s_lo: f64, s_hi: f64) -> Vec<Span> {
    space
        .open_spans(s_lo, s_hi)
        .into_iter()
        .filter(|sp| sp.kind == SpaceKind::Cavern)
        .collect()
}

/// The trestle's bents across a cavern span: `n + 1` bents from `sp.s0` to `sp.s1` at this
/// pitch (near [`BENT_SPACING`]). The lamps stand on these (`track::build_lamps`).
pub fn bent_pitch(sp: &Span) -> (f64, u64) {
    let n = ((sp.s1 - sp.s0) / BENT_SPACING).ceil().max(1.0);
    ((sp.s1 - sp.s0) / n, n as u64)
}

/// Ground at arc length `s` (clamped to the segment, the rest along the end tangent) and
/// lateral offset `x` (+ right, in the level frame), metres along the level up from the rail
/// plane (negative: below the rails): the rock surface found by a ray straight down through
/// the density field, or the analytic floor where there is no field (the greybox) or the ray
/// finds nothing: the carved floor, lowered under a cavern and under a timbered piece.
pub fn ground_at(
    seg: &Segment,
    s: f64,
    x: f64,
    field: Option<&DensityField>,
    space: &SpaceLayout,
    floor: f64,
) -> f64 {
    let sc = s.clamp(seg.s_start(), seg.s_end());
    let f = seg.eval(sc);
    let (right, up) = level_basis(f.tangent);
    let base = f.pos + f.tangent * (s - sc) + right * x;
    let sec = space.section_at(sc);
    let mut drop = TIMBER_FLOOR_DROP * timber_carry(seg);
    if sec.kind == SpaceKind::Cavern {
        drop = drop.max(sec.t * sec.depth);
    }
    let analytic = floor - drop;
    let probe = field.and_then(|fd| {
        let max = -analytic + fd.params.cavern_noise + 6.5;
        fd.wall_hit(base + up * 0.5, -up, max)
            .map(|hit| (hit - base).dot(up))
    });
    probe.unwrap_or(analytic)
}

/// The ground line beside the bed through one chunk (R10 fix, user 2026-12-17: "the desire is
/// for it to take up the same width on the floor", then "the ballast has a sawtooth look
/// because of the stair steps of the dirt"): the dirt probed under the apron's middle (or at
/// the foot when there is no apron) on each side every [`FOOT_PROBE_SPACING`] metres, each
/// probe raised to the highest of its neighbours plus [`APRON_RIDE`] so the bed and the apron
/// ride over the lattice's treads, kept within the band the lattice floor can occupy, and
/// interpolated between probes. The foot sits [`FOOT_SINK`] under it; the shoulder's slope
/// follows from it.
pub struct FootLine {
    s0: f64,
    y: Vec<[f64; 2]>,
}

impl FootLine {
    pub fn probe(
        seg: &Segment,
        s_lo: f64,
        s_hi: f64,
        look: &BallastLook,
        field: Option<&DensityField>,
        space: &SpaceLayout,
        floor: f64,
    ) -> FootLine {
        let k0 = (s_lo / FOOT_PROBE_SPACING).floor() as i64 - 1;
        let k1 = ((s_hi / FOOT_PROBE_SPACING).ceil() as i64).max(k0 + 2) + 1;
        let (lo, hi) = (-look.foot_below_rail - 0.3, -look.top_below_rail - 0.25);
        let x = look.foot_half_width + look.apron_width.max(0.0) * 0.5;
        let raw: Vec<[f64; 2]> = (k0..=k1)
            .map(|k| {
                let s = k as f64 * FOOT_PROBE_SPACING;
                [-1.0f64, 1.0].map(|side| ground_at(seg, s, side * x, field, space, floor))
            })
            .collect();
        let y = (0..raw.len())
            .map(|i| {
                let (a, b) = (i.saturating_sub(1), (i + 1).min(raw.len() - 1));
                [0, 1].map(|side| {
                    let top = raw[a][side].max(raw[i][side]).max(raw[b][side]);
                    (top + APRON_RIDE).clamp(lo, hi)
                })
            })
            .collect();
        FootLine {
            s0: k0 as f64 * FOOT_PROBE_SPACING,
            y,
        }
    }

    /// A ground line with no probe: the fixed depth `foot_below_rail` on both sides (the tests).
    #[cfg(test)]
    pub fn flat(look: &BallastLook) -> FootLine {
        FootLine {
            s0: f64::NEG_INFINITY,
            y: vec![[-look.foot_below_rail; 2]],
        }
    }

    /// The apron surface's height below the rail plane at `s` on `side` (0 left, 1 right),
    /// metres along the level up (negative); the foot sits `FOOT_SINK` under it.
    pub fn at(&self, s: f64, side: usize) -> f64 {
        if self.y.len() == 1 {
            return self.y[0][side];
        }
        let u = ((s - self.s0) / FOOT_PROBE_SPACING).clamp(0.0, (self.y.len() - 1) as f64);
        let i = (u.floor() as usize).min(self.y.len() - 2);
        let t = u - i as f64;
        self.y[i][side] * (1.0 - t) + self.y[i + 1][side] * t
    }

    /// The shoulder's run per metre of drop at `s` on `side`, from the top's edge to the foot.
    fn slope(&self, s: f64, side: usize, look: &BallastLook) -> f64 {
        let drop = (-look.top_below_rail - self.at(s, side) + FOOT_SINK).max(0.05);
        (look.foot_half_width - look.top_half_width).max(0.05) / drop
    }
}

/// Points of the apron on each side of a ring: two (the rim and the lip's bottom) when the
/// look has an apron, none otherwise.
fn apron_pts(look: &BallastLook) -> usize {
    if look.apron_width > 0.0 {
        APRON_PTS
    } else {
        0
    }
}

/// One ring of the bed's profile at `s`, left to right, in world space (the bed frame plus
/// the per-vertex jitter): the apron's lip bottom and rim, the shoulder, the top, and the
/// same back out (the apron points only when the look has one, see [`apron_pts`]). `None`
/// where there is no bed.
fn profile(
    seg: &Segment,
    s: f64,
    look: &BallastLook,
    space: &SpaceLayout,
    joints: BedJoints,
    foot: &FootLine,
    drop_extra: f64,
) -> Option<Vec<DVec3>> {
    let t = bed_factor(seg, s, space, joints)?;
    let f = seg.eval(s);
    let bf = bed_frame(&f);
    let wt = (look.top_half_width * t).max(0.12);
    let y_top = -look.top_below_rail - (1.0 - t) * look.taper_drop - drop_extra;
    let r = (s * 2.0).round() as u64;
    let vj = look.vertex_jitter * t;
    let mut pts: Vec<(f64, f64, bool)> = Vec::with_capacity(15);
    let na = apron_pts(look);
    // A side's shoulder: from the top's edge out to the foot a hair under the apron's
    // surface, the foot drawn in toward the centre as the profile tapers; the apron from the
    // foot out `apron_width` (tapering too) on that surface, its rim dropping a lip.
    let shoulder = |side: usize| -> (f64, f64, f64, f64) {
        let x_foot = (look.foot_half_width * t).max(wt + 0.05);
        let y_apron = (foot.at(s, side) - drop_extra).min(y_top - 0.05 + FOOT_SINK);
        let y_foot = y_apron - FOOT_SINK;
        (
            x_foot - wt,
            y_top - y_foot,
            x_foot + look.apron_width * t,
            y_apron,
        )
    };
    let (run_l, drop_l, x_rim_l, y_apron_l) = shoulder(0);
    if na > 0 {
        pts.push((-x_rim_l, y_apron_l - APRON_LIP, true));
        pts.push((-x_rim_l, y_apron_l, true));
    }
    for &fr in SHOULDER_FRACS.iter().rev() {
        pts.push((-(wt + fr * run_l), y_top - fr * drop_l, fr >= 1.0));
    }
    for i in 0..=TOP_STRIPS {
        pts.push((-wt + 2.0 * wt * i as f64 / TOP_STRIPS as f64, y_top, false));
    }
    let (run_r, drop_r, x_rim_r, y_apron_r) = shoulder(1);
    for &fr in SHOULDER_FRACS.iter() {
        pts.push((wt + fr * run_r, y_top - fr * drop_r, fr >= 1.0));
    }
    if na > 0 {
        pts.push((x_rim_r, y_apron_r, true));
        pts.push((x_rim_r, y_apron_r - APRON_LIP, true));
    }
    Some(
        pts.iter()
            .enumerate()
            .map(|(k, &(x, y, foot))| {
                let (dx, dy) = if foot {
                    (0.0, 0.0)
                } else if (y - y_top).abs() < 1e-9 {
                    // The top: keep the stone under the tie undersides (2 cm of air).
                    (
                        vj * jitter(seg.id.0, r, 100 + k as u64) as f64,
                        0.6 * vj * jitter(seg.id.0, r, 120 + k as u64) as f64,
                    )
                } else {
                    (
                        1.2 * vj * jitter(seg.id.0, r, 100 + k as u64) as f64,
                        1.2 * vj * jitter(seg.id.0, r, 120 + k as u64) as f64,
                    )
                };
                bf.centre + bf.right * (x + dx) + bf.up * (y + dy)
            })
            .collect(),
    )
}

/// The bed of one chunk: strips of jittered facets, the dirt-coloured apron beside them, and
/// the loose stones on the shoulders. `density` gives the carved floor and the dirt colour.
#[allow(clippy::too_many_arguments)]
pub fn build_ballast(
    seg: &Segment,
    samples: &[Sample],
    sibling: Option<&Siblings>,
    look: &BallastLook,
    field: Option<&DensityField>,
    space: &SpaceLayout,
    density: &DensityParams,
    joints: BedJoints,
    offset: &WorldOffset,
) -> Mesh {
    let mut m = FlatMesh::new();
    let floor = density.floor;
    if !look.enabled || segment_timbered(seg) {
        return empty_mesh(seg, offset);
    }
    let mut idx = ring_indices(samples.len(), RAIL_STEP);
    let non_default = sibling.is_some_and(|sib| !sib.is_default);
    if let Some(def) = sibling
        .filter(|sib| !sib.is_default)
        .and_then(|sib| sib.default_sibling())
    {
        idx.retain(|&i| separation(def, seg, samples[i].s) >= RAIL_SPLIT_SEP);
    }
    if idx.len() < 2 {
        return empty_mesh(seg, offset);
    }
    let (s_lo, s_hi) = (samples[0].s, samples[samples.len() - 1].s);
    let foot = FootLine::probe(seg, s_lo, s_hi, look, field, space, floor);
    let mut ring_s: Vec<f64> = idx.iter().map(|&i| samples[i].s).collect();
    // Extra rings where the profile changes slope: the taper's ends and the pit's edges.
    for h in seg.hazards.iter().filter(|h| h.kind == HazardKind::FullGap) {
        for s in [
            h.s0 - GAP_PIT_LEAD - LIP_TAPER,
            h.s0 - GAP_PIT_LEAD,
            h.s1 + GAP_PIT_LEAD,
            h.s1 + GAP_PIT_LEAD + LIP_TAPER,
        ] {
            if s > s_lo + 1e-6 && s < s_hi - 1e-6 {
                ring_s.push(s);
            }
        }
    }
    for sp in caverns_between(space, s_lo - LIP_TAPER, s_hi + LIP_TAPER) {
        for s in [sp.s0 - LIP_TAPER, sp.s0, sp.s1, sp.s1 + LIP_TAPER] {
            if s > s_lo + 1e-6 && s < s_hi - 1e-6 {
                ring_s.push(s);
            }
        }
    }
    if joints.start {
        let s = seg.s_start() + LIP_TAPER;
        if s > s_lo + 1e-6 && s < s_hi - 1e-6 {
            ring_s.push(s);
        }
    }
    if joints.end {
        let s = seg.s_end() - LIP_TAPER;
        if s > s_lo + 1e-6 && s < s_hi - 1e-6 {
            ring_s.push(s);
        }
    }
    ring_s.sort_by(f64::total_cmp);
    ring_s.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    // A non-default branch's bed sits 12 mm lower so the two never z-fight at the node.
    let drop_extra = if non_default { 0.012 } else { 0.0 };
    let base = Color::srgb(look.color[0], look.color[1], look.color[2]).to_linear();
    let dirt = Color::srgb(density.dirt[0], density.dirt[1], density.dirt[2]).to_linear();
    let na = apron_pts(look);
    let mut prev: Option<(f64, Vec<DVec3>)> = None;
    for &s in &ring_s {
        let cur = profile(seg, s, look, space, joints, &foot, drop_extra);
        if let (Some((s0, a)), Some(cur)) = (prev.as_ref(), cur.as_ref()) {
            let mid = (s0 + s) * 0.5;
            if let Some(t_mid) = bed_factor(seg, mid, space, joints) {
                let f = seg.eval(mid);
                let bf = bed_frame(&f);
                let r = (s0 * 2.0).round() as u64;
                for k in 0..a.len() - 1 {
                    let apron = k < na || k + 1 + na >= a.len();
                    let j = (if apron { 0.5 } else { 1.0 })
                        * look.jitter
                        * jitter(seg.id.0, r, 40 + k as u64);
                    let c = (if apron { dirt } else { base }) * (1.0 + j);
                    let (p0, p1, p2, p3) = (
                        offset.render(a[k]),
                        offset.render(a[k + 1]),
                        offset.render(cur[k + 1]),
                        offset.render(cur[k]),
                    );
                    let toward = (p0 + p1 + p2 + p3) / 4.0 + bf.up.as_vec3() * 3.0;
                    m.quad(p0, p1, p2, p3, Color::from(c), toward);
                }
                if t_mid >= 1.0 {
                    stones(&mut m, seg, *s0, s, look, &foot, drop_extra, base, offset);
                }
            }
        }
        prev = cur.map(|c| (s, c));
    }
    if m.is_empty() {
        return empty_mesh(seg, offset);
    }
    m.build()
}

/// Loose stones along both shoulders of one ring interval: small tetrahedra on the shoulder
/// surface, hashed by the ring so a chunk boundary changes nothing.
#[allow(clippy::too_many_arguments)]
fn stones(
    m: &mut FlatMesh,
    seg: &Segment,
    s0: f64,
    s1: f64,
    look: &BallastLook,
    foot: &FootLine,
    drop_extra: f64,
    base: LinearRgba,
    offset: &WorldOffset,
) {
    let ds = s1 - s0;
    if ds <= 0.0 || look.stones_per_m <= 0.0 {
        return;
    }
    let r = (s0 * 2.0).round() as u64;
    let unit = |n: u64| (jitter(seg.id.0, r, n) as f64 + 1.0) * 0.5;
    for (si, side) in [-1.0f64, 1.0].into_iter().enumerate() {
        let want = look.stones_per_m * ds * 0.5;
        let n = want.floor() as usize + usize::from(unit(200 + si as u64) < want.fract());
        for k in 0..n {
            let key = 210 + (si * 16 + k) as u64 * 8;
            let s = s0 + ds * unit(key);
            let f = seg.eval(s);
            let bf = bed_frame(&f);
            let size = 0.05 + 0.09 * unit(key + 1);
            let out = 0.03 + 0.45 * unit(key + 2);
            let slope = foot.slope(s, si, look);
            let y = -look.top_below_rail - drop_extra - out / slope + size * 0.45;
            let y = y.max(foot.at(s, si) - drop_extra + size * 0.3);
            let c = bf.centre + bf.right * (side * (look.top_half_width + out)) + bf.up * y;
            let yaw = std::f64::consts::TAU * unit(key + 3);
            let (sy, cy) = yaw.sin_cos();
            let ax = bf.right * cy + bf.tangent * sy;
            let az = -bf.right * sy + bf.tangent * cy;
            let stretch = 0.7 + 0.6 * unit(key + 4);
            let pts = [
                c + ax * size + az * (0.3 * size),
                c - ax * (0.5 * size) + az * (0.85 * size * stretch),
                c - ax * (0.45 * size) - az * (0.7 * size * stretch),
                c + bf.up * (0.9 * size) + ax * (0.25 * size * (unit(key + 5) - 0.5)),
            ];
            let g = 1.0 + 0.25 * jitter(seg.id.0, r, key + 6);
            let color = Color::from(base * g);
            m.tetra(pts.map(|p| offset.render(p)), color);
        }
    }
}

/// The timber that goes with the bed in one chunk: stringers on cribs along a timbered piece,
/// at every full gap a bent with stringers carrying the rails out over the pit (both ends), a
/// trestle across a cavern, and at a piece joint against a differently carried piece the
/// bedded side's stringers over its bed's taper and a short bent at the joint. Drawn like the
/// ties.
#[allow(clippy::too_many_arguments)]
pub fn build_bed_timber(
    seg: &Segment,
    s_lo: f64,
    s_hi: f64,
    sibling: Option<&Siblings>,
    look: &BallastLook,
    field: Option<&DensityField>,
    space: &SpaceLayout,
    floor: f64,
    joints: BedJoints,
    offset: &WorldOffset,
) -> Mesh {
    let mut m = FlatMesh::new();
    if !look.enabled {
        return empty_mesh(seg, offset);
    }
    let default_sib = sibling
        .filter(|sib| !sib.is_default)
        .and_then(|sib| sib.default_sibling());
    let shared = |s: f64| default_sib.is_some_and(|def| separation(def, seg, s) < RAIL_SPLIT_SEP);
    let ground = |s: f64, x: f64| ground_at(seg, s, x, field, space, floor);
    let timbered = segment_timbered(seg);
    // R10 fix (user, 2026-12-17): a timbered piece rides on two stringers under the rails on
    // cribs every `CRIB_SPACING`, both rails, from joint to joint. Pits and caverns have their
    // own timber below; these stringers stop where that taper begins.
    let carried = |s: f64| -> bool {
        timbered
            && seg.contains(s)
            && !shared(s)
            && bed_cut(seg, s, space, BedJoints::NONE).is_some_and(|t| t >= 1.0)
    };
    let mut k = ((s_lo - CRIB_SPACING) / CRIB_SPACING).ceil() as i64;
    while (k as f64) * CRIB_SPACING < s_hi {
        let kk = k as u64;
        k += 1;
        let s = kk as f64 * CRIB_SPACING;
        // Stringers over the interval to the next crib, clipped to the chunk and the piece,
        // wherever the track is carried at either end or in the middle.
        let (a, b) = (
            s.max(s_lo).max(seg.s_start()),
            (s + CRIB_SPACING).min(s_hi).min(seg.s_end()),
        );
        if b - a > 0.05 && [a, (a + b) * 0.5, b].iter().any(|&q| carried(q)) {
            let fa = seg.eval(a);
            let fb = seg.eval(b);
            timber::stringers(&mut m, offset, &fa, &fb, (seg.id.0, 3000 + kk));
        }
        if s >= s_lo && s < s_hi && carried(s) {
            let f = seg.eval(s);
            for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
                let x = side * GAUGE_HALF;
                timber::crib_under(
                    &mut m,
                    offset,
                    &f,
                    x,
                    ground(s, x),
                    (seg.id.0, 3000 + kk * 2 + i as u64),
                );
            }
        }
    }
    // Piece joints (user, 2026-12-17: "the bed's last tie on a short bent"): on the bedded
    // side stringers over the bed's taper to the joint; at the joint a short bent on the
    // probed ground, drawn once (by the piece that starts there; of fork branches, the
    // default one).
    for (at_start, joint) in [(true, joints.start), (false, joints.end)] {
        if !joint {
            continue;
        }
        let s_joint = if at_start { seg.s_start() } else { seg.s_end() };
        if !timbered {
            let (a, b) = if at_start {
                (s_joint, s_joint + LIP_TAPER)
            } else {
                (s_joint - LIP_TAPER, s_joint)
            };
            let (a, b) = (a.max(s_lo).max(seg.s_start()), b.min(s_hi).min(seg.s_end()));
            if b - a > 0.05 && !shared((a + b) * 0.5) {
                let fa = seg.eval(a);
                let fb = seg.eval(b);
                timber::stringers(&mut m, offset, &fa, &fb, (seg.id.0, 7000 + at_start as u64));
            }
        }
        if at_start
            && s_joint >= s_lo
            && s_joint < s_hi
            && seg.branch.is_none_or(|b| b.default)
            && !shared(s_joint)
        {
            let f = seg.eval(s_joint);
            timber::bent(&mut m, offset, &f, ground(s_joint, 0.0), (seg.id.0, 7002));
        }
    }
    // Pit lips: a bent just back from the rail end, stringers from where the bed starts to
    // taper out to the lip.
    for (hi, h) in seg
        .hazards
        .iter()
        .filter(|h| h.kind == HazardKind::FullGap)
        .enumerate()
    {
        let key = 5000 + hi as u64 * 4;
        for (end, dir) in [(h.s0, -1.0f64), (h.s1, 1.0)] {
            let s_bent = end + dir * LIP_BENT_BACK;
            let far = end + dir * (GAP_PIT_LEAD + LIP_TAPER);
            let (a, b) = (end.min(far), end.max(far));
            let (a, b) = (a.max(s_lo).max(seg.s_start()), b.min(s_hi).min(seg.s_end()));
            if b - a > 0.05 {
                let fa = seg.eval(a);
                let fb = seg.eval(b);
                timber::stringers(&mut m, offset, &fa, &fb, (seg.id.0, key));
            }
            if s_bent >= s_lo && s_bent < s_hi && seg.contains(s_bent) {
                let f = seg.eval(s_bent);
                let ground = floor - gap_pit_depth(seg, s_bent);
                timber::bent(&mut m, offset, &f, ground, (seg.id.0, key + 1));
            }
        }
    }
    // R10 cavern trestles: a bent every `BENT_SPACING` from the mouth to the far mouth, on
    // the rock floor the field finds under the rails, stringers between the bents and out to
    // where the bed starts to taper at each mouth.
    for sp in caverns_between(space, s_lo - LIP_TAPER, s_hi + LIP_TAPER) {
        let key = 9000 + sp.index * 2;
        for (a, b) in [(sp.s0 - LIP_TAPER, sp.s0), (sp.s1, sp.s1 + LIP_TAPER)] {
            let (a, b) = (a.max(s_lo).max(seg.s_start()), b.min(s_hi).min(seg.s_end()));
            if b - a > 0.05 && !shared((a + b) * 0.5) {
                let fa = seg.eval(a);
                let fb = seg.eval(b);
                timber::stringers(&mut m, offset, &fa, &fb, (seg.id.0, key + 1));
            }
        }
        let (pitch, n) = bent_pitch(&sp);
        for k in 0..=n {
            let s = sp.s0 + k as f64 * pitch;
            if s >= s_lo && s < s_hi && seg.contains(s) && !shared(s) {
                let f = seg.eval(s);
                timber::bent(&mut m, offset, &f, ground(s, 0.0), (seg.id.0, key + k));
            }
            if k == 0 {
                continue;
            }
            let (a, b) = (
                (s - pitch).max(s_lo).max(seg.s_start()),
                s.min(s_hi).min(seg.s_end()),
            );
            if b - a > 0.05 && !shared((a + b) * 0.5) {
                let fa = seg.eval(a);
                let fb = seg.eval(b);
                timber::stringers(&mut m, offset, &fa, &fb, (seg.id.0, key + 1));
            }
        }
    }
    if m.is_empty() {
        return empty_mesh(seg, offset);
    }
    m.build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecart_gen::space::SpaceParams;
    use minecart_gen::track::{Piece, PlanParams, Planner, Track};

    /// A layout with no open spans.
    fn no_space() -> SpaceLayout {
        SpaceLayout::new(
            1,
            SpaceParams {
                enabled: false,
                ..SpaceParams::default()
            },
        )
    }

    const NO_JOINTS: BedJoints = BedJoints::NONE;

    /// R10: over a cavern there is no bed and the bed timber holds a trestle: bents at the
    /// span's pitch with stringers between, standing on the cavern floor.
    #[test]
    fn a_cavern_crossing_is_a_trestle_without_a_bed() {
        let seed = 5;
        let mut track = Track::new();
        let params = PlanParams::default();
        let mut planner = Planner::new(seed, params);
        planner.plan_to(&mut track, 200.0);
        planner.extend_to(&mut track, 3000.0);
        let space = *planner.space();
        let sp = space
            .open_spans(0.0, 3000.0)
            .into_iter()
            .find(|sp| sp.kind == SpaceKind::Cavern)
            .expect("a cavern within 3 km");
        let mid = (sp.s0 + sp.s1) * 0.5;
        let seg = track.segment_at(mid).unwrap();
        assert_eq!(bed_cut(seg, mid, &space, NO_JOINTS), None);
        assert_eq!(bed_factor(seg, mid, &space, NO_JOINTS), None);
        assert_eq!(
            bed_cut(seg, sp.s0 - LIP_TAPER - 1.0, &space, NO_JOINTS),
            Some(1.0)
        );
        assert!(bed_cut(seg, sp.s0 - LIP_TAPER * 0.5, &space, NO_JOINTS)
            .is_some_and(|t| (t - 0.5).abs() < 0.01));
        // The analytic ground in the middle of the span is the cavern floor.
        let sec = space.section_at(mid);
        let g = ground_at(seg, mid, 0.0, None, &space, -0.6);
        let drop = TIMBER_FLOOR_DROP * timber_carry(seg);
        assert!((g - (-0.6 - sec.depth.max(drop))).abs() < 1e-6);
        // A field finds a floor near it.
        let field = DensityField::new_with_space(&track, seed, Default::default(), space.params);
        let g2 = ground_at(seg, mid, 0.0, Some(&field), &space, -0.6);
        assert!((g2 - g).abs() < 5.0, "probed {g2}, analytic {g}");
        // The bed timber over the whole span holds bents and stringers; the bed is empty.
        let offset = WorldOffset(DVec3::ZERO);
        let lo = sp.s0.max(seg.s_start());
        let hi = sp.s1.min(seg.s_end());
        let m = build_bed_timber(
            seg,
            lo,
            hi,
            None,
            &BallastLook::default(),
            Some(&field),
            &space,
            -0.6,
            NO_JOINTS,
            &offset,
        );
        let tris = m.count_vertices() / 3;
        let bents = ((hi - lo) / BENT_SPACING).floor() as usize;
        assert!(tris >= bents * 36, "{tris} triangles for {bents} bents");
        let i0 = seg.samples.iter().position(|s| s.s >= lo + 2.0).unwrap();
        let i1 = seg
            .samples
            .iter()
            .position(|s| s.s >= hi - 2.0)
            .unwrap_or(seg.samples.len() - 1);
        let bed = build_ballast(
            seg,
            &seg.samples[i0..=i1],
            None,
            &BallastLook::default(),
            Some(&field),
            &space,
            &DensityParams::default(),
            NO_JOINTS,
            &offset,
        );
        assert!(bed.count_vertices() <= 3, "a bed over the cavern");
    }

    fn banked_segment() -> (Track, usize) {
        let mut track = Track::new();
        let mut planner = Planner::new(3, PlanParams::default());
        planner.plan_to(&mut track, 200.0);
        planner.extend_to(&mut track, 4000.0);
        let i = track
            .segments()
            .position(|s| matches!(s.piece, Piece::BankedSweeper { bank, .. } if bank.abs() > 20f64.to_radians()))
            .expect("seed 3 has a banked sweeper over 20° within 4 km");
        (track, i)
    }

    /// `bank_of` reads the turtle's bank back from a frame, sign included.
    #[test]
    fn bank_is_read_back_from_the_frame() {
        let (track, i) = banked_segment();
        let seg = track.segments().nth(i).unwrap();
        let Piece::BankedSweeper { bank, .. } = seg.piece else {
            unreachable!()
        };
        let mid = (seg.s_start() + seg.s_end()) * 0.5;
        let b = bank_of(&seg.eval(mid));
        assert!((b - bank).abs() < 1e-6, "bank {b} vs piece {bank}");
        assert!(bank_of(&seg.eval(seg.s_start())).abs() < 1e-9);
    }

    /// R10 fix (user, 2026-12-17: "just either or"): a piece whose bank passes 12° or grade 4°
    /// is timbered from joint to joint, its ease-in included: stringers and cribs, no bed at
    /// all; a level, straight piece is bedded throughout.
    #[test]
    fn steep_banks_and_grades_ride_on_timber_whole_pieces() {
        let (track, i) = banked_segment();
        let seg = track.segments().nth(i).unwrap();
        let look = BallastLook::default();
        let space = no_space();
        let offset = WorldOffset(DVec3::ZERO);
        assert!(segment_timbered(seg));
        assert_eq!(timber_carry(seg), 1.0);
        let mid = (seg.s_start() + seg.s_end()) * 0.5;
        assert_eq!(bed_factor(seg, mid, &space, NO_JOINTS), None);
        assert_eq!(bed_cut(seg, mid, &space, NO_JOINTS), Some(1.0));
        // The ease-in, where the bank is still gentle: no bed either (per piece).
        assert_eq!(
            bed_factor(seg, seg.s_start() + 1.0, &space, NO_JOINTS),
            None
        );
        // Stringers and cribs over ten metres around the middle; no bed.
        let (lo, hi) = (mid - 5.0, mid + 5.0);
        let m = build_bed_timber(
            seg, lo, hi, None, &look, None, &space, -0.6, NO_JOINTS, &offset,
        );
        let tris = m.count_vertices() / 3;
        // Four crib positions × two rails, each a shim and at least one course (two pieces),
        // plus the stringers.
        assert!(
            tris >= 4 * 2 * 3 * 12,
            "{tris} triangles of timber on the bank"
        );
        let i0 = seg.samples.iter().position(|s| s.s >= lo).unwrap();
        let i1 = seg.samples.iter().position(|s| s.s >= hi).unwrap();
        let bed = build_ballast(
            seg,
            &seg.samples[i0..=i1],
            None,
            &look,
            None,
            &space,
            &DensityParams::default(),
            NO_JOINTS,
            &offset,
        );
        assert!(bed.count_vertices() <= 3, "a bed on a 20° bank");
        // A grade: the piece with the steepest sample is timbered; a piece level throughout
        // (within 4°, no bank over 12°) is bedded.
        let steep = track
            .segments()
            .max_by(|a, b| {
                let p = |sg: &Segment| {
                    sg.samples
                        .iter()
                        .map(|smp| smp.frame.tangent.y.abs())
                        .fold(0.0, f64::max)
                };
                p(a).total_cmp(&p(b))
            })
            .unwrap();
        assert!(segment_timbered(steep));
        let flat = track
            .segments()
            .find(|sg| {
                sg.samples.iter().all(|smp| {
                    smp.frame.tangent.y.abs() < 3.9f64.to_radians().sin()
                        && bank_of(&smp.frame).abs() < 11f64.to_radians()
                })
            })
            .expect("a level piece");
        assert!(!segment_timbered(flat));
        assert_eq!(timber_carry(flat), 0.0);
    }

    /// Around a full gap the bed is absent from the pit lead and tapers in over 1.5 m before it.
    #[test]
    fn the_bed_tapers_out_before_a_pit() {
        let mut track = Track::new();
        let mut planner = Planner::new(18, PlanParams::default());
        planner.plan_to(&mut track, 200.0);
        planner.extend_to(&mut track, 1200.0);
        let seg = track
            .segments()
            .find(|s| s.hazards.iter().any(|h| h.kind == HazardKind::FullGap))
            .expect("seed 18 has a jump");
        let h = seg
            .hazards
            .iter()
            .find(|h| h.kind == HazardKind::FullGap)
            .unwrap();
        let sp = &no_space();
        assert_eq!(bed_cut(seg, h.s0 - 1.0, sp, NO_JOINTS), None);
        assert_eq!(bed_cut(seg, h.s1 + 1.0, sp, NO_JOINTS), None);
        assert_eq!(
            bed_cut(seg, h.s0 - GAP_PIT_LEAD - 0.01, sp, NO_JOINTS).map(|t| t < 0.05),
            Some(true)
        );
        let t = bed_cut(seg, h.s0 - GAP_PIT_LEAD - LIP_TAPER * 0.5, sp, NO_JOINTS).unwrap();
        assert!((t - 0.5).abs() < 0.01);
        assert_eq!(
            bed_cut(seg, h.s0 - GAP_PIT_LEAD - LIP_TAPER - 1.0, sp, NO_JOINTS),
            Some(1.0)
        );
        let s_probe = h.s0 - GAP_PIT_LEAD - 0.05;
        if !segment_timbered(seg) {
            let look = BallastLook::default();
            let foot = FootLine::flat(&look);
            let p = profile(seg, s_probe, &look, sp, NO_JOINTS, &foot, 0.0).unwrap();
            let f = seg.eval(s_probe);
            // The tapered top sits below the floor and is narrow.
            let na = apron_pts(&look);
            let top = &p[na + SHOULDER_FRACS.len()..na + SHOULDER_FRACS.len() + TOP_STRIPS + 1];
            let y = top.iter().map(|q| (*q - f.pos).dot(f.up)).sum::<f64>() / top.len() as f64;
            assert!(y < -0.6, "tapered top at {y}");
            let w = (top[top.len() - 1] - top[0]).length();
            assert!(w < 0.4, "tapered top {w} m wide");
        }
    }

    /// A planned track and one of its bedded pieces, with the joints its neighbours give it.
    fn bedded_piece(seed: u64) -> (Track, SpaceLayout) {
        let mut track = Track::new();
        let mut planner = Planner::new(seed, PlanParams::default());
        planner.plan_to(&mut track, 200.0);
        planner.extend_to(&mut track, 3000.0);
        (track, *planner.space())
    }

    /// R10 fix (user, 2026-12-17: the foot "the same width on the floor"; then the apron
    /// against "the stair steps of the dirt"): the shoulders' feet lie 2.0 m out from the
    /// centre line on both sides, a hair under the apron's surface, which rides just over the
    /// highest dirt step probed nearby; the apron runs a metre further out and drops a lip;
    /// the top is where it was.
    #[test]
    fn the_feet_lie_two_metres_out_on_the_ground() {
        let look = BallastLook::default();
        assert!((look.foot_half_width - 2.0).abs() < 1e-9);
        assert!((look.apron_width - 1.0).abs() < 1e-9);
        let na = apron_pts(&look);
        assert_eq!(na, APRON_PTS);
        let (track, space) = bedded_piece(18);
        let seg = track
            .segments()
            .find(|sg| !segment_timbered(sg) && sg.len() > 20.0 && sg.hazards.is_empty())
            .expect("a bedded piece");
        let joints = BedJoints::of(&track, seg);
        let s = (seg.s_start() + seg.s_end()) * 0.5;
        assert_eq!(bed_cut(seg, s, &space, joints), Some(1.0));
        let field = DensityField::new_with_space(&track, 18, Default::default(), space.params);
        let foot = FootLine::probe(seg, s - 3.0, s + 3.0, &look, Some(&field), &space, -0.6);
        let p = profile(seg, s, &look, &space, joints, &foot, 0.0).unwrap();
        let f = seg.eval(s);
        let x = |q: &DVec3| (*q - f.pos).dot(f.right);
        let y = |q: &DVec3| (*q - f.pos).dot(f.up);
        let (fl, fr) = (&p[na], &p[p.len() - 1 - na]);
        assert!((x(fl) + 2.0).abs() < 0.05, "left foot at {:.2}", x(fl));
        assert!((x(fr) - 2.0).abs() < 0.05);
        for (side, q) in [(0usize, fl), (1, fr)] {
            // The apron's surface: the highest step probed within a metre, plus the ride.
            let sx = [-2.5, 2.5][side];
            let g = (-1..=1)
                .map(|k| {
                    let sk = (s / FOOT_PROBE_SPACING).round() * FOOT_PROBE_SPACING
                        + k as f64 * FOOT_PROBE_SPACING;
                    ground_at(seg, sk, sx, Some(&field), &space, -0.6)
                })
                .fold(f64::NEG_INFINITY, f64::max);
            let want = (g + APRON_RIDE)
                .clamp(-look.foot_below_rail - 0.3, -look.top_below_rail - 0.25)
                - FOOT_SINK;
            assert!(
                (y(q) - want).abs() < 0.08,
                "foot at {:.2}, wanted {want:.2} (step top {g:.2})",
                y(q)
            );
        }
        // The apron: the rim a metre further out at the apron's surface, the lip under it.
        let (rim, lip) = (&p[na - 1], &p[0]);
        assert!((x(rim) + 3.0).abs() < 0.05, "rim at {:.2}", x(rim));
        assert!((x(lip) + 3.0).abs() < 0.05);
        assert!((y(rim) - y(fl) - FOOT_SINK).abs() < 1e-6);
        assert!((y(rim) - y(lip) - APRON_LIP).abs() < 1e-6);
        // The flat ground line puts the feet `FOOT_SINK` under `foot_below_rail`.
        let flat = FootLine::flat(&look);
        let p = profile(seg, s, &look, &space, joints, &flat, 0.0).unwrap();
        assert!((y(&p[na]) + look.foot_below_rail + FOOT_SINK).abs() < 1e-9);
        // Without an apron the ring starts at the foot.
        let bare = BallastLook {
            apron_width: 0.0,
            ..look
        };
        let p = profile(seg, s, &bare, &space, joints, &flat, 0.0).unwrap();
        assert!((x(&p[0]) + 2.0).abs() < 0.05);
    }

    /// R10 fix (user, 2026-12-17: "the change at a piece joint, the bed's last tie on a short
    /// bent"): at a joint between a bedded and a timbered piece the bedded side's bed tapers
    /// out over `LIP_TAPER`, and a bent stands at the joint.
    #[test]
    fn the_bed_ends_on_a_short_bent_at_a_piece_joint() {
        let (track, space) = bedded_piece(18);
        let look = BallastLook::default();
        let offset = WorldOffset(DVec3::ZERO);
        // A bedded piece whose child is timbered.
        let (bedded, child) = track
            .segments()
            .find_map(|sg| {
                if segment_timbered(sg) {
                    return None;
                }
                let child = track
                    .segments()
                    .find(|c| c.parent == Some(sg.id) && segment_timbered(c))?;
                Some((sg, child))
            })
            .expect("a bedded piece followed by a timbered one");
        let joints = BedJoints::of(&track, bedded);
        assert!(joints.end);
        let cj = BedJoints::of(&track, child);
        assert!(cj.start);
        let s_end = bedded.s_end();
        if bedded.hazards.is_empty() && bedded.len() > 2.0 * LIP_TAPER {
            assert_eq!(
                bed_cut(bedded, s_end - LIP_TAPER - 0.5, &space, joints),
                Some(1.0)
            );
            let t = bed_cut(bedded, s_end - LIP_TAPER * 0.5, &space, joints).unwrap();
            assert!((t - 0.5).abs() < 0.01, "taper {t}");
            assert!(bed_cut(bedded, s_end - 0.01, &space, joints).unwrap() < 0.02);
            // Stringers over the taper on the bedded side.
            let m = build_bed_timber(
                bedded,
                s_end - LIP_TAPER - 0.1,
                s_end,
                None,
                &look,
                None,
                &space,
                -0.6,
                joints,
                &offset,
            );
            assert!(m.count_vertices() / 3 >= 2 * 12, "stringers over the taper");
        }
        // The bent at the joint belongs to the child's first chunk.
        let m = build_bed_timber(
            child,
            child.s_start(),
            child.s_start() + 0.5,
            None,
            &look,
            None,
            &space,
            -0.6,
            cj,
            &offset,
        );
        assert!(m.count_vertices() / 3 >= 3 * 12, "a bent at the joint");
        // With no joint, no bent there.
        let m0 = build_bed_timber(
            child,
            child.s_start(),
            child.s_start() + 0.5,
            None,
            &look,
            None,
            &space,
            -0.6,
            NO_JOINTS,
            &offset,
        );
        assert!(m0.count_vertices() < m.count_vertices());
        // A joint between two pieces carried the same way is no joint.
        let same = track
            .segments()
            .find(|sg| {
                sg.parent.is_some_and(|pid| {
                    track.segment_by_id(pid).is_some_and(|p| {
                        segment_timbered(p) == segment_timbered(sg)
                            && !track
                                .segments()
                                .any(|c| c.parent == Some(pid) && c.id != sg.id)
                    })
                })
            })
            .expect("two like pieces in a row");
        assert!(!BedJoints::of(&track, same).start);
    }
}
