//! The ballast bed under the ties (R8, reworked in R10 after the user's notes: "less uniform
//! and more noisy and gravely"; "the ballast comes up so high, like a mountain"; the fix pane,
//! 2026-12-17: "replace more and more of the ballast with timber"). One mesh per track chunk:
//! a crushed-stone bed as narrow strips of jittered facets with loose stones along the
//! shoulders, plus the timber that takes over where the bed cannot carry the rails: on every
//! grade over 4° and bank over 12° the ties ride on two stringers under the rails, the
//! stringers on cribs every [`CRIB_SPACING`], about 0.4 m over the dirt (the carve lowers the
//! floor there, `density::TIMBER_FLOOR_DROP`); at a pit lip a bent with stringers carries the
//! last metres; over a cavern a trestle.
//!
//! Decisions (user, 2026-12-16 "R10 opening" and 2026-12-17): top 0.2 m past the tie ends, the
//! shoulders laid back at 1:2.5 and run into the dirt ("wider only"), the floor 0.6 m under the
//! rails; the bed tilts with the rails up to 12° of bank and fades out past it and past 4° of
//! grade; at a full gap the bed tapers out and the last metres of rail stand on a bent.

use bevy::prelude::*;
use glam::DVec3;
use minecart_gen::density::{
    gap_pit_depth, timber_carry, DensityField, GAP_PIT_LEAD, TIMBER_FLOOR_DROP,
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

/// Over this distance before the pit lead the bed sinks into the floor and narrows to nothing.
pub const LIP_TAPER: f64 = 1.5;
/// The lip bent stands this far back from the last rail.
pub const LIP_BENT_BACK: f64 = 0.7;
/// Cribs under the stringers of a timbered grade or bank, every so many metres.
pub const CRIB_SPACING: f64 = 2.4;
/// Trestle bents under a cavern crossing, every this many metres (SPEC §6: "bents every
/// 4 m").
pub const BENT_SPACING: f64 = 4.0;
/// Shoulder strip boundaries as fractions of the shoulder's drop: the upper part is what shows
/// above the floor, so it gets the narrow strips.
const SHOULDER_FRACS: [f64; 3] = [0.22, 0.45, 1.0];
/// Strips across the top.
const TOP_STRIPS: usize = 4;

/// The frame the bed is built in at one point of the track: the track's own (the bed tilts
/// with the rails; where the bank is steep there is no bed), its origin on the rail centre
/// line, the top plane `top_below_rail` under it.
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

/// The bed as the pits and caverns leave it: `None` over a pit (from `GAP_PIT_LEAD` before the
/// last rail to the same past the first rail after it) and over a cavern (the track crosses it
/// on a trestle), else the taper factor in `(0, 1]` toward them: 1 is the full profile, smaller
/// sinks and narrows it on the way.
pub fn bed_cut(seg: &Segment, s: f64, space: &SpaceLayout) -> Option<f64> {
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
    Some(t)
}

/// The bed at `s`: [`bed_cut`], further faded out where timber carries the track (a grade over
/// 4°, a bank over 12°: `timber_carry`, user 2026-12-17); `None` where there is no bed at all.
pub fn bed_factor(seg: &Segment, s: f64, space: &SpaceLayout) -> Option<f64> {
    let t = bed_cut(seg, s, space)?;
    let t = t.min(1.0 - timber_carry(&seg.eval(s)));
    (t > 1e-3).then_some(t)
}

/// The cavern spans the track crosses between `s_lo` and `s_hi` (R10).
fn caverns_between(space: &SpaceLayout, s_lo: f64, s_hi: f64) -> Vec<Span> {
    space
        .open_spans(s_lo, s_hi)
        .into_iter()
        .filter(|sp| sp.kind == SpaceKind::Cavern)
        .collect()
}

/// Ground at arc length `s` (clamped to the segment, the rest along the end tangent) and
/// lateral offset `x` (+ right, in the level frame), metres along the level up from the rail
/// plane (negative: below the rails): the rock surface found by a ray straight down through
/// the density field, or the analytic floor where there is no field (the greybox) or the ray
/// finds nothing: the carved floor, lowered under a cavern and where timber carries the track.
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
    let mut drop = TIMBER_FLOOR_DROP * timber_carry(&f);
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

/// One ring of the bed's profile at `s`, left foot to right foot, in world space (the bed
/// frame plus the per-vertex jitter). `None` where there is no bed.
fn profile(
    seg: &Segment,
    s: f64,
    look: &BallastLook,
    space: &SpaceLayout,
    drop_extra: f64,
) -> Option<Vec<DVec3>> {
    let t = bed_factor(seg, s, space)?;
    let f = seg.eval(s);
    let bf = bed_frame(&f);
    let wt = (look.top_half_width * t).max(0.12);
    let y_top = -look.top_below_rail - (1.0 - t) * look.taper_drop - drop_extra;
    let y_foot = -look.foot_below_rail - drop_extra;
    let drop = (y_top - y_foot).max(0.05);
    let slope = look.shoulder_slope;
    let r = (s * 2.0).round() as u64;
    let vj = look.vertex_jitter * t;
    let mut pts: Vec<(f64, f64, bool)> = Vec::with_capacity(11);
    for &fr in SHOULDER_FRACS.iter().rev() {
        pts.push((-(wt + fr * drop * slope), y_top - fr * drop, fr >= 1.0));
    }
    for i in 0..=TOP_STRIPS {
        pts.push((-wt + 2.0 * wt * i as f64 / TOP_STRIPS as f64, y_top, false));
    }
    for &fr in SHOULDER_FRACS.iter() {
        pts.push((wt + fr * drop * slope, y_top - fr * drop, fr >= 1.0));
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

/// The bed of one chunk: strips of jittered facets and the loose stones on the shoulders.
pub fn build_ballast(
    seg: &Segment,
    samples: &[Sample],
    sibling: Option<&Siblings>,
    look: &BallastLook,
    space: &SpaceLayout,
    offset: &WorldOffset,
) -> Mesh {
    let mut m = FlatMesh::new();
    if !look.enabled {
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
    ring_s.sort_by(f64::total_cmp);
    ring_s.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    // A non-default branch's bed sits 12 mm lower so the two never z-fight at the node.
    let drop_extra = if non_default { 0.012 } else { 0.0 };
    let base = Color::srgb(look.color[0], look.color[1], look.color[2]).to_linear();
    let mut prev: Option<(f64, Vec<DVec3>)> = None;
    for &s in &ring_s {
        let cur = profile(seg, s, look, space, drop_extra);
        if let (Some((s0, a)), Some(cur)) = (prev.as_ref(), cur.as_ref()) {
            let mid = (s0 + s) * 0.5;
            if bed_factor(seg, mid, space).is_some() {
                let f = seg.eval(mid);
                let bf = bed_frame(&f);
                let r = (s0 * 2.0).round() as u64;
                for k in 0..a.len() - 1 {
                    let j = look.jitter * jitter(seg.id.0, r, 40 + k as u64);
                    let c = base * (1.0 + j);
                    let (p0, p1, p2, p3) = (
                        offset.render(a[k]),
                        offset.render(a[k + 1]),
                        offset.render(cur[k + 1]),
                        offset.render(cur[k]),
                    );
                    let toward = (p0 + p1 + p2 + p3) / 4.0 + bf.up.as_vec3() * 3.0;
                    m.quad(p0, p1, p2, p3, Color::from(c), toward);
                }
                if bed_factor(seg, mid, space).is_some_and(|t| t >= 1.0) {
                    stones(&mut m, seg, *s0, s, look, drop_extra, base, offset);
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
            let y = -look.top_below_rail - drop_extra - out / look.shoulder_slope + size * 0.45;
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

/// The timber that goes with the bed in one chunk: stringers on cribs where the grade or the
/// bank takes the bed away, at every full gap a bent with stringers carrying the rails out
/// over the pit (both ends), and a trestle across a cavern. Drawn like the ties.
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
    // R10 fix (user, 2026-12-17): where timber carries the track for grade or bank, two
    // stringers under the rails on cribs every `CRIB_SPACING`, both rails. Pits and caverns
    // have their own timber below; these stringers stop where that taper begins.
    let carried = |s: f64| -> bool {
        seg.contains(s)
            && !shared(s)
            && bed_cut(seg, s, space).is_some_and(|t| t >= 1.0)
            && timber_carry(&seg.eval(s)) > 0.0
    };
    let mut k = ((s_lo - CRIB_SPACING) / CRIB_SPACING).ceil() as i64;
    while (k as f64) * CRIB_SPACING < s_hi {
        let kk = k as u64;
        k += 1;
        let s = kk as f64 * CRIB_SPACING;
        // Stringers over the interval to the next crib, clipped to the chunk, wherever the
        // track is carried at either end or in the middle.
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
        let n = ((sp.s1 - sp.s0) / BENT_SPACING).ceil().max(1.0);
        let pitch = (sp.s1 - sp.s0) / n;
        for k in 0..=(n as u64) {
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
        assert_eq!(bed_cut(seg, mid, &space), None);
        assert_eq!(bed_factor(seg, mid, &space), None);
        assert_eq!(bed_cut(seg, sp.s0 - LIP_TAPER - 1.0, &space), Some(1.0));
        assert!(
            bed_cut(seg, sp.s0 - LIP_TAPER * 0.5, &space).is_some_and(|t| (t - 0.5).abs() < 0.01)
        );
        // The analytic ground in the middle of the span is the cavern floor.
        let f = seg.eval(mid);
        let sec = space.section_at(mid);
        let g = ground_at(seg, mid, 0.0, None, &space, -0.6);
        assert!((g - (-0.6 - sec.depth)).abs() < 1e-6);
        // A field finds a floor near it.
        let field = DensityField::new_with_space(&track, seed, Default::default(), space.params);
        let g2 = ground_at(seg, mid, 0.0, Some(&field), &space, -0.6);
        assert!((g2 - g).abs() < 5.0, "probed {g2}, analytic {g}");
        let _ = f;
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
            &space,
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

    /// R10 fix (user, 2026-12-17): over 12° of bank or 4° of grade the bed is gone and the
    /// track rides on stringers and cribs; on the gentle ease-in the bed is full and tilts with
    /// the rails.
    #[test]
    fn steep_banks_and_grades_ride_on_timber() {
        let (track, i) = banked_segment();
        let seg = track.segments().nth(i).unwrap();
        let look = BallastLook::default();
        let space = no_space();
        let offset = WorldOffset(DVec3::ZERO);
        let mid = (seg.s_start() + seg.s_end()) * 0.5;
        let f = seg.eval(mid);
        assert!(
            (timber_carry(&f) - 1.0).abs() < 1e-9,
            "carry {}",
            timber_carry(&f)
        );
        assert_eq!(bed_factor(seg, mid, &space), None);
        assert_eq!(bed_cut(seg, mid, &space), Some(1.0));
        // Stringers and cribs over ten metres around the middle; no bed.
        let (lo, hi) = (mid - 5.0, mid + 5.0);
        let m = build_bed_timber(seg, lo, hi, None, &look, None, &space, -0.6, &offset);
        let tris = m.count_vertices() / 3;
        // Four crib positions × two rails, each a shim and at least one course (two pieces),
        // plus the stringers.
        assert!(
            tris >= 4 * 2 * 3 * 12,
            "{tris} triangles of timber on the bank"
        );
        let i0 = seg.samples.iter().position(|s| s.s >= lo).unwrap();
        let i1 = seg.samples.iter().position(|s| s.s >= hi).unwrap();
        let bed = build_ballast(seg, &seg.samples[i0..=i1], None, &look, &space, &offset);
        assert!(bed.count_vertices() <= 3, "a bed on a 20° bank");
        // The ease-in, where the bank is still gentle and the grade shallow: the full bed in the
        // track's own frame.
        let s_ease = seg.s_start() + 2.0;
        let fe = seg.eval(s_ease);
        if timber_carry(&fe) == 0.0 {
            assert_eq!(bed_factor(seg, s_ease, &space), Some(1.0));
            let be = bed_frame(&fe);
            assert!((be.up - fe.up).length() < 1e-9);
            assert!(be.centre.distance(fe.pos) < 1e-9);
        }
        // A grade: the steepest sample of the track is carried, the flattest level one is not.
        let steep = track
            .segments()
            .flat_map(|sg| sg.samples.iter())
            .max_by(|a, b| a.frame.tangent.y.abs().total_cmp(&b.frame.tangent.y.abs()))
            .unwrap();
        assert!(steep.frame.tangent.y.abs() > 6f64.to_radians().sin());
        assert!((timber_carry(&steep.frame) - 1.0).abs() < 1e-9);
        let flat = track
            .segments()
            .flat_map(|sg| sg.samples.iter())
            .find(|smp| {
                smp.frame.tangent.y.abs() < 2f64.to_radians().sin()
                    && bank_of(&smp.frame).abs() < 5f64.to_radians()
            })
            .expect("a level sample");
        assert_eq!(timber_carry(&flat.frame), 0.0);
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
        assert_eq!(bed_cut(seg, h.s0 - 1.0, sp), None);
        assert_eq!(bed_cut(seg, h.s1 + 1.0, sp), None);
        assert_eq!(
            bed_cut(seg, h.s0 - GAP_PIT_LEAD - 0.01, sp).map(|t| t < 0.05),
            Some(true)
        );
        let t = bed_cut(seg, h.s0 - GAP_PIT_LEAD - LIP_TAPER * 0.5, sp).unwrap();
        assert!((t - 0.5).abs() < 0.01);
        assert_eq!(
            bed_cut(seg, h.s0 - GAP_PIT_LEAD - LIP_TAPER - 1.0, sp),
            Some(1.0)
        );
        let s_probe = h.s0 - GAP_PIT_LEAD - 0.05;
        if timber_carry(&seg.eval(s_probe)) < 0.9 {
            let p = profile(seg, s_probe, &BallastLook::default(), sp, 0.0).unwrap();
            let f = seg.eval(s_probe);
            // The tapered top sits below the floor and is narrow.
            let top = &p[SHOULDER_FRACS.len()..SHOULDER_FRACS.len() + TOP_STRIPS + 1];
            let y = top.iter().map(|q| (*q - f.pos).dot(f.up)).sum::<f64>() / top.len() as f64;
            assert!(y < -0.6, "tapered top at {y}");
            let w = (top[top.len() - 1] - top[0]).length();
            assert!(w < 0.4, "tapered top {w} m wide");
        }
    }

    /// R10 fix (user, 2026-12-17: "wider only"): the shoulders lie at 1:2.5 and reach into the
    /// dirt, about 2.6 m out from the centre line, with the top where it was.
    #[test]
    fn the_shoulders_are_wide_and_run_into_the_dirt() {
        let look = BallastLook::default();
        assert!((look.shoulder_slope - 2.5).abs() < 1e-9);
        let out = look.top_half_width
            + look.shoulder_slope * (look.foot_below_rail - look.top_below_rail);
        assert!(out > 2.4 && out < 3.0, "shoulder foot {out:.2} m out");
        assert!(
            look.foot_below_rail > 0.6 + 0.3,
            "the feet stop above the dirt's dips"
        );
        let mut track = Track::new();
        Planner::new(18, PlanParams::default()).plan_to(&mut track, 1500.0);
        let sp = &no_space();
        // A bedded point: level enough for no timber, clear of pits (the planner's base pitch
        // is near the 4° threshold, so most of the track is carried; the bed is the exception).
        let (seg, s) = track
            .segments()
            .flat_map(|seg| {
                (seg.s_start().ceil() as i64..seg.s_end().floor() as i64)
                    .map(move |v| (seg, v as f64))
            })
            .find(|&(seg, s)| timber_carry(&seg.eval(s)) == 0.0 && bed_cut(seg, s, sp) == Some(1.0))
            .expect("a bedded point");
        let p = profile(seg, s, &look, sp, 0.0).unwrap();
        let f = seg.eval(s);
        let x = |q: &DVec3| (*q - f.pos).dot(f.right);
        assert!(
            (x(&p[0]) + out).abs() < 0.05,
            "left foot at {:.2}",
            x(&p[0])
        );
        assert!((x(&p[p.len() - 1]) - out).abs() < 0.05);
    }
}
