//! The ballast bed under the ties (R8, reworked in R10 after the user's notes: "less uniform
//! and more noisy and gravely"; "the ballast comes up so high, like a mountain"). One mesh per
//! track chunk: a crushed-stone bed as narrow strips of jittered facets with loose stones along
//! the shoulders, plus the timber that takes over where the bed cannot carry the rails: cribs
//! under the high rail of a steep bank (the bed stays level there) and a bent with stringers
//! at a pit lip (the bed tapers into the floor before the ground drops away).
//!
//! Decisions (user, 2026-12-16, DECISIONS "R10 opening"): top 0.2 m past the tie ends,
//! shoulders at 1:1.5, the floor 0.6 m under the rails; up to 12° of bank the bed tilts with
//! the rails, by 20° it is level under the low rail and the high rail rides on cribs; at a full
//! gap the bed tapers out and the last metres of rail stand on a bent.

use bevy::prelude::*;
use glam::{DQuat, DVec3};
use minecart_gen::density::{gap_pit_depth, GAP_PIT_LEAD};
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
/// Cribs under the high rail of a steep bank, every so many metres.
pub const CRIB_SPACING: f64 = 2.4;
/// A crib is drawn once the high rail stands this far above the level bed.
pub const CRIB_MIN_GAP: f64 = 0.09;
/// Shoulder strip boundaries as fractions of the shoulder's drop: the upper half is what shows
/// above the floor, so it gets the narrow strips.
const SHOULDER_FRACS: [f64; 3] = [0.22, 0.45, 1.0];
/// Strips across the top.
const TOP_STRIPS: usize = 4;

/// The frame the bed is built in at one point of the track: tilted with the rails on a gentle
/// bank, eased back to level on a steep one, its origin on the bed's top plane under the rail
/// centre line (0.23 m under the low rail by `top_below_rail`).
#[derive(Clone, Copy, Debug)]
pub struct BedFrame {
    pub centre: DVec3,
    pub tangent: DVec3,
    pub right: DVec3,
    pub up: DVec3,
    /// The track's bank at this point, radians (positive raises the left rail).
    pub bank: f64,
    /// The bed's own tilt, radians (the tests read it).
    #[allow(dead_code)]
    pub tilt: f64,
}

/// The track's bank at a frame, radians, in the turtle's convention (positive: `up` tilts
/// toward `right`, so the left rail is the high one).
pub fn bank_of(f: &Frame) -> f64 {
    let (r, u) = level_basis(f.tangent);
    f.up.dot(r).atan2(f.up.dot(u))
}

pub fn bed_frame(f: &Frame, look: &BallastLook) -> BedFrame {
    let (r, u) = level_basis(f.tangent);
    let bank = bank_of(f);
    let full = look.bank_full_deg.to_radians();
    let level = look.bank_level_deg.to_radians().max(full + 1e-3);
    let w = ((bank.abs() - full) / (level - full)).clamp(0.0, 1.0);
    let tilt = bank * (1.0 - w);
    let q = DQuat::from_axis_angle(f.tangent, tilt);
    // The top plane keeps the same height under the low rail whatever the tilt: with the
    // full tilt the origin is the rail centre; level, it is the low rail's height.
    let c = GAUGE_HALF * (tilt.abs().sin() - bank.abs().sin());
    BedFrame {
        centre: f.pos + u * c,
        tangent: f.tangent,
        right: q * r,
        up: q * u,
        bank,
        tilt,
    }
}

/// The high rail's lateral offset and how far its tie undersides stand above the bed's top.
pub fn crib_gap(f: &Frame, bf: &BedFrame, look: &BallastLook) -> (f64, f64) {
    let x_hi = if bf.bank > 0.0 {
        -GAUGE_HALF
    } else {
        GAUGE_HALF
    };
    let t = f.pos + f.right * x_hi + f.up * timber::TIE_UNDERSIDE;
    ((x_hi), (t - bf.centre).dot(bf.up) + look.top_below_rail)
}

/// The bed near the full gaps of a segment: `None` over a pit (from `GAP_PIT_LEAD` before
/// the last rail to the same past the first rail after it), else the taper factor in
/// `(0, 1]`: 1 is the full profile, smaller sinks and narrows it on the way to the pit.
pub fn bed_factor(seg: &Segment, s: f64) -> Option<f64> {
    let mut t: f64 = 1.0;
    for h in seg.hazards.iter().filter(|h| h.kind == HazardKind::FullGap) {
        let a = h.s0 - GAP_PIT_LEAD;
        let b = h.s1 + GAP_PIT_LEAD;
        if s > a && s < b {
            return None;
        }
        let d = if s <= a { a - s } else { s - b };
        t = t.min((d / LIP_TAPER).clamp(0.0, 1.0));
    }
    Some(t)
}

/// One ring of the bed's profile at `s`, left foot to right foot, in world space (the bed
/// frame plus the per-vertex jitter). `None` where there is no bed.
fn profile(seg: &Segment, s: f64, look: &BallastLook, drop_extra: f64) -> Option<Vec<DVec3>> {
    let t = bed_factor(seg, s)?;
    let f = seg.eval(s);
    let bf = bed_frame(&f, look);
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
    ring_s.sort_by(f64::total_cmp);
    ring_s.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    // A non-default branch's bed sits 12 mm lower so the two never z-fight at the node.
    let drop_extra = if non_default { 0.012 } else { 0.0 };
    let base = Color::srgb(look.color[0], look.color[1], look.color[2]).to_linear();
    let mut prev: Option<(f64, Vec<DVec3>)> = None;
    for &s in &ring_s {
        let cur = profile(seg, s, look, drop_extra);
        if let (Some((s0, a)), Some(cur)) = (prev.as_ref(), cur.as_ref()) {
            let mid = (s0 + s) * 0.5;
            if bed_factor(seg, mid).is_some() {
                let f = seg.eval(mid);
                let bf = bed_frame(&f, look);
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
                if bed_factor(seg, mid).is_some_and(|t| t >= 1.0) {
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
            let bf = bed_frame(&f, look);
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

/// The timber that goes with the bed in one chunk: cribs under the high rail where the bank
/// is steep, and at every full gap a bent with stringers carrying the rails out over the pit
/// (both ends). Drawn with the ties' material.
#[allow(clippy::too_many_arguments)]
pub fn build_bed_timber(
    seg: &Segment,
    s_lo: f64,
    s_hi: f64,
    sibling: Option<&Siblings>,
    look: &BallastLook,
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
    // Cribs.
    let mut k = (s_lo / CRIB_SPACING).ceil() as i64;
    while (k as f64) * CRIB_SPACING < s_hi {
        let kk = k as u64;
        k += 1;
        let s = kk as f64 * CRIB_SPACING + 0.3 * jitter(seg.id.0, kk, 1) as f64;
        if !seg.contains(s) || shared(s) || bed_factor(seg, s).is_none_or(|t| t < 1.0) {
            continue;
        }
        let f = seg.eval(s);
        let bf = bed_frame(&f, look);
        let (x_hi, gap) = crib_gap(&f, &bf, look);
        if gap < CRIB_MIN_GAP {
            continue;
        }
        let layers = ((gap / timber::CRIB_TIMBER).ceil() as usize).max(1);
        timber::crib(&mut m, offset, &f, x_hi, bf.right, bf.up, layers, (seg.id.0, kk));
    }
    // Pit lips: a bent just back from the rail end, stringers from the bed's end to the lip.
    for (hi, h) in seg
        .hazards
        .iter()
        .filter(|h| h.kind == HazardKind::FullGap)
        .enumerate()
    {
        let key = 5000 + hi as u64 * 4;
        for (end, dir) in [(h.s0, -1.0f64), (h.s1, 1.0)] {
            let s_bent = end + dir * LIP_BENT_BACK;
            let far = end + dir * (GAP_PIT_LEAD + LIP_TAPER * 0.3);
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
    if m.is_empty() {
        return empty_mesh(seg, offset);
    }
    m.build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecart_gen::track::{Piece, PlanParams, Planner, Track};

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

    /// Up to 12° the bed tilts with the rails; by 20° it is level, its top under the low rail,
    /// and the high rail stands far enough above it for a crib (user, 2026-12-16).
    #[test]
    fn steep_banks_get_a_level_bed_and_a_crib() {
        let (track, i) = banked_segment();
        let seg = track.segments().nth(i).unwrap();
        let look = BallastLook::default();
        let mid = (seg.s_start() + seg.s_end()) * 0.5;
        let f = seg.eval(mid);
        let bf = bed_frame(&f, &look);
        assert!(bf.tilt.abs() < 1e-9, "tilt {}", bf.tilt);
        let (_, up) = level_basis(f.tangent);
        assert!((bf.up - up).length() < 1e-9);
        // The top under the low rail is `top_below_rail` under it.
        let x_lo = if bf.bank > 0.0 { GAUGE_HALF } else { -GAUGE_HALF };
        let low_rail = f.pos + f.right * x_lo;
        let under = (low_rail - bf.centre).dot(bf.up);
        assert!((under - 0.0).abs() < 0.03, "low rail {under} m above the bed origin");
        let (x_hi, gap) = crib_gap(&f, &bf, &look);
        assert_eq!(x_hi, -x_lo);
        let expect = 2.0 * GAUGE_HALF * bf.bank.abs().sin() + look.top_below_rail
            - (-timber::TIE_UNDERSIDE) * bf.bank.cos();
        assert!((gap - expect).abs() < 0.03, "gap {gap} vs {expect}");
        assert!(gap > CRIB_MIN_GAP);
        // On the bank's ease-in (under 12°) the bed tilts with the rails: the frame is the
        // track's own.
        let s_ease = seg.s_start() + 3.0;
        let fe = seg.eval(s_ease);
        let be = bed_frame(&fe, &look);
        if be.bank.abs() < look.bank_full_deg.to_radians() {
            assert!((be.up - fe.up).length() < 1e-9);
            assert!(be.centre.distance(fe.pos) < 1e-9);
            // The ties sit 4 cm over the tilted bed: no crib.
            let gap = crib_gap(&fe, &be, &look).1;
            assert!((gap - (look.top_below_rail + timber::TIE_UNDERSIDE)).abs() < 0.01);
            assert!(gap < CRIB_MIN_GAP);
        }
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
        assert_eq!(bed_factor(seg, h.s0 - 1.0), None);
        assert_eq!(bed_factor(seg, h.s1 + 1.0), None);
        assert_eq!(bed_factor(seg, h.s0 - GAP_PIT_LEAD - 0.01).map(|t| t < 0.05), Some(true));
        let t = bed_factor(seg, h.s0 - GAP_PIT_LEAD - LIP_TAPER * 0.5).unwrap();
        assert!((t - 0.5).abs() < 0.01);
        assert_eq!(bed_factor(seg, h.s0 - GAP_PIT_LEAD - LIP_TAPER - 1.0), Some(1.0));
        let p = profile(seg, h.s0 - GAP_PIT_LEAD - 0.05, &BallastLook::default(), 0.0).unwrap();
        let f = seg.eval(h.s0 - GAP_PIT_LEAD - 0.05);
        // The tapered top sits below the floor and is narrow.
        let top = &p[SHOULDER_FRACS.len()..SHOULDER_FRACS.len() + TOP_STRIPS + 1];
        let y = top.iter().map(|q| (*q - f.pos).dot(f.up)).sum::<f64>() / top.len() as f64;
        assert!(y < -0.6, "tapered top at {y}");
        let w = (top[top.len() - 1] - top[0]).length();
        assert!(w < 0.4, "tapered top {w} m wide");
    }
}
