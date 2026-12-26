//! The ballast bed under the ties (R8, reworked in R10 after the user's notes: "less uniform
//! and more noisy and gravely"; "the ballast comes up so high, like a mountain"; the fix panes,
//! 2026-12-17: "replace more and more of the ballast with timber", then "just either or"). One
//! mesh per track chunk: a crushed-stone bed as narrow strips of jittered facets with loose
//! stones along the shoulders, plus the timber that takes over where the bed cannot carry the
//! rails: a whole piece whose steepest grade passes 8° or steepest bank 12°, or that comes within
//! 20 m of a hall, rides on two
//! stringers under the rails, the stringers on cribs every [`CRIB_SPACING`], about 0.4 m over
//! the dirt (the carve lowers the floor there, `density::TIMBER_FLOOR_DROP`); at a pit lip a
//! bent with stringers carries the last metres; over a cavern a trestle; at a piece joint
//! between a bedded and a timbered piece the bed tapers out and a crib stands.
//!
//! Decisions (user, 2026-12-16 "R10 opening" and 2026-12-17 ×4): top 0.2 m past the tie ends;
//! gravel to about 1.7 m either side of the centre, the same width everywhere, and no dirt
//! touching the ties ("I want to see gravel ~1.7m away from the track and not dirt"; on
//! 2026-12-18 "a bit shorter/less wide at the bottom"): the top flat to 0.85 m, a shoulder
//! to a foot 1.31 m out buried under the dirt, and the rock kept
//! out of a clear zone beside and under the bed (`density::BED_CLEAR_HALF_WIDTH`); the floor
//! 0.52 m under the rails elsewhere; bed or timber per piece, never mixed; at a full gap the bed
//! tapers out and the last metres of rail stand on a bent.

use bevy::prelude::*;
use glam::DVec3;
use minecart_gen::bite::{bitten, Bite};
use minecart_gen::chain::{sets_beside, Chain, Look};
use minecart_gen::density::{
    gap_pit_depth, BedJoints, DensityField, DensityParams, GAP_PIT_LEAD, TIMBER_FLOOR_DROP,
};
use minecart_gen::ground::Ground;
use minecart_gen::halls::Opens;
use minecart_gen::space::{SpaceKind, Span};
use minecart_gen::supports::Run;
use minecart_gen::timber::bent_over;
use minecart_gen::track::{Frame, HazardKind, Piece, Sample, Segment};

use super::bed_edge::{Edge, Plane, Shoulder};
use super::meshes::{jitter, FlatMesh};
use super::terrain::BallastLook;
use super::timber;
use super::track::{empty_mesh, level_basis, ring_indices, Siblings, GAUGE_HALF, RAIL_STEP};
use super::world::WorldOffset;

/// Over this distance before the pit lead (and before a piece joint against timber) the bed
/// sinks into the floor and narrows to nothing.
pub const LIP_TAPER: f64 = 1.5;
/// The bed ends this far before a hall's first bent and starts this far after its last (the
/// stringers reach over it): a hall's end is round, so its floor is already gone from under
/// the last metres of tunnel (R10 review, 2026-12-18: a full bed 2.6 m before a hall with air
/// under it).
pub const MOUTH_BACK: f64 = 2.5;
/// No crib of its own at a piece joint where one of the timbered piece's regular cribs
/// stands this close.
pub const JOINT_CRIB_NEAR: f64 = 1.0;
/// The lip bent stands this far back from the last rail.
pub const LIP_BENT_BACK: f64 = 0.7;
/// A cavern's own frame this near to a gap's lip bent, metres, stands for it.
const LIP_BENT_NEAR: f64 = 0.6;
/// Cribs under the stringers of a timbered piece, every so many metres.
pub const CRIB_SPACING: f64 = 2.4;
pub use minecart_gen::halls::bent_pitch;
#[cfg(test)]
use minecart_gen::halls::BENT_SPACING;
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
pub fn bed_cut(seg: &Segment, s: f64, space: &Opens, joints: BedJoints) -> Option<f64> {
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
    let reach = MOUTH_BACK + LIP_TAPER + 1.0;
    for sp in space.caverns(seg, s - reach, s + reach) {
        if cut(sp.s0 - MOUTH_BACK, sp.s1 + MOUTH_BACK) {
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

/// The bed at `s`: [`bed_cut`], and nothing at all on a timbered piece (a grade over 8°, a
/// bank over 12°, whole pieces: `timber_carry`, user 2026-12-17); `None` where there is no bed.
pub fn bed_factor(seg: &Segment, s: f64, space: &Opens, joints: BedJoints) -> Option<f64> {
    if space.timbered(seg) {
        return None;
    }
    let t = bed_cut(seg, s, space, joints)?;
    (t > 1e-3).then_some(t)
}

/// The cavern stretches `seg` crosses between `s_lo` and `s_hi` (R10): the world halls it owns
/// or runs inside (item 16), or the layout's caverns by arc length without a field.
pub fn caverns_between(seg: &Segment, space: &Opens, s_lo: f64, s_hi: f64) -> Vec<Span> {
    space.caverns(seg, s_lo, s_hi)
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
    space: &Opens,
    floor: f64,
) -> f64 {
    ground(seg, s, x, field, space, floor, false)
}

/// [`ground_at`] for what stands plumb, a bent's posts: the ray comes straight down the line a
/// post's head has under the cap. Square to a steep track it found the ground metres along
/// from where the post comes down, and the foot hung over a stepped floor or sank into it
/// (fault hunt, 2026-12-24). Under a floor that runs with the track the two agree.
pub fn ground_plumb(
    seg: &Segment,
    s: f64,
    x: f64,
    field: Option<&DensityField>,
    space: &Opens,
    floor: f64,
) -> f64 {
    ground(seg, s, x, field, space, floor, true)
}

fn ground(
    seg: &Segment,
    s: f64,
    x: f64,
    field: Option<&DensityField>,
    space: &Opens,
    floor: f64,
    plumb: bool,
) -> f64 {
    let sc = s.clamp(seg.s_start(), seg.s_end());
    let f = seg.eval(sc);
    let (right, up) = level_basis(f.tangent);
    let base = f.pos + f.tangent * (s - sc) + right * x;
    let sec = space.section(seg, sc);
    let mut drop = if space.timbered(seg) {
        TIMBER_FLOOR_DROP
    } else {
        0.0
    };
    if sec.kind == SpaceKind::Cavern {
        drop = drop.max(sec.t * sec.depth);
    }
    let analytic = floor - drop;
    let probe = field.and_then(|fd| {
        let max = -analytic + fd.params.cavern_noise + 6.5;
        let (from, down, max) = if plumb {
            // (The cap leans with a bank: its underside at this offset is where the post's head
            // is, and on a grade a head lower down stands further along.)
            let under = timber::TIE_UNDERSIDE - timber::TIMBER;
            let along_cap = (x - under * f.up.dot(right)) / f.right.dot(right).max(0.3);
            let head = base - right * x + f.right * along_cap + f.up * under;
            (head + DVec3::Y, -DVec3::Y, max / up.y.max(0.5))
        } else {
            (base + up * 0.5, -up, max)
        };
        // Where the rock is not where the section says (at a cavern's mouth the floor falls
        // away at once, while the section still blends from the tunnel's), the ray goes on
        // down to the rock there is: a post cut to the section's floor hung in the air
        // (fault hunt, 2026-12-24; the user, 2026-12-17: posts "that aren't touching the
        // ground").
        let look = |from: DVec3| {
            fd.wall_hit(from, down, max)
                .or_else(|| fd.wall_hit(from, down, GROUND_FAR))
        };
        let mut hit = look(from);
        // A post's foot is set into the rock: where that is a lip too thin to hold it (the edge
        // of a mouth) the foot came out under it into the air, so the look goes on below.
        for _ in 0..if plumb { 4 } else { 0 } {
            let Some(h) = hit else { break };
            // (The post is cut that deep square to the track: on a grade a little more, plumb.)
            let foot = h + down * (timber::FOOT_SINK / up.y.max(0.5));
            if fd.solid_at(foot) {
                break;
            }
            hit = look(foot).or(hit);
        }
        hit.map(|hit| (hit - base).dot(up))
    });
    probe.unwrap_or(analytic)
}

/// How far down [`ground_at`] looks for rock before it takes the section's floor on trust.
const GROUND_FAR: f64 = 30.0;

/// The ground line beside the bed: where the shoulder's foot and the apron (if any) lie. A
/// fixed depth (see [`FootLine::flat`]); the R10 fix pane 2 probed the dirt along the track
/// instead (Part A), which the bed's clear zone replaced.
pub struct FootLine {
    y: f64,
}

impl FootLine {
    /// The ground line at the fixed depth `foot_below_rail` on both sides: just under the bed's
    /// clear zone, whose floor is an exact plane, so the shoulder meets the dirt at the same
    /// distance from the track everywhere (user, 2026-12-17: "spread away from the tracks an
    /// equal amount").
    pub fn flat(look: &BallastLook) -> FootLine {
        FootLine {
            y: -look.foot_below_rail,
        }
    }

    /// The apron surface's height below the rail plane at `s` on `side` (0 left, 1 right),
    /// metres along the level up (negative); the foot sits `FOOT_SINK` under it.
    /// The same at every `s` and on both sides today; the arguments say where a probed line
    /// would be asked.
    pub fn at(&self, _s: f64, _side: usize) -> f64 {
        self.y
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
#[allow(clippy::too_many_arguments)]
fn profile(
    seg: &Segment,
    s: f64,
    look: &BallastLook,
    space: &Opens,
    joints: BedJoints,
    foot: &FootLine,
    drop_extra: f64,
    edge: Option<&Edge>,
) -> Option<Vec<DVec3>> {
    let t = bed_factor(seg, s, space, joints)?;
    let f = seg.eval(s);
    let bf = bed_frame(&f);
    // The feet (and the apron) lie on the level floor plane of the clear zone, so they are
    // placed in the level frame; the rest tilts with the rails.
    let (lr, lu) = level_basis(f.tangent);
    let wide = |side: f64| edge.map_or(t, |e| e.narrow(s, side, t));
    let wts = [-1.0, 1.0].map(|side| (look.top_half_width * wide(side)).max(0.12));
    let y_top = -look.top_below_rail - (1.0 - t) * look.taper_drop - drop_extra;
    let r = (s * 2.0).round() as u64;
    let vj = look.vertex_jitter * t;
    let mut pts: Vec<(f64, f64, bool)> = Vec::with_capacity(15);
    let na = apron_pts(look);
    // A side's shoulder: from the top's edge out to the foot a hair under the apron's
    // surface, the foot drawn in toward the centre as the profile tapers; the apron from the
    // foot out `apron_width` (tapering too) on that surface, its rim dropping a lip.
    let shoulder = |side: usize| -> (f64, f64, f64, f64) {
        let wt = wts[side];
        let x_foot = (look.foot_half_width * t).max(wt + 0.05);
        let y_apron = (foot.at(s, side) - drop_extra).min(y_top - 0.05 + FOOT_SINK);
        let y_foot = y_apron - FOOT_SINK;
        if let Some(edge) = edge {
            let (x, y) = edge.foot(s, [-1.0, 1.0][side], t);
            let (x, y) = (x.max(wt + 0.05), y.min(y_top - 0.05));
            return (x - wt, y_top - y, x, y);
        }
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
        pts.push((-(wts[0] + fr * run_l), y_top - fr * drop_l, fr >= 1.0));
    }
    for i in 0..=TOP_STRIPS {
        let x = -wts[0] + (wts[0] + wts[1]) * i as f64 / TOP_STRIPS as f64;
        pts.push((x, y_top, false));
    }
    let (run_r, drop_r, x_rim_r, y_apron_r) = shoulder(1);
    for &fr in SHOULDER_FRACS.iter() {
        pts.push((wts[1] + fr * run_r, y_top - fr * drop_r, fr >= 1.0));
    }
    if na > 0 {
        pts.push((x_rim_r, y_apron_r, true));
        pts.push((x_rim_r, y_apron_r - APRON_LIP, true));
    }
    Some(
        pts.iter()
            .enumerate()
            .map(|(k, &(x, y, foot))| {
                if foot {
                    return bf.centre + lr * x + lu * y;
                }
                let (dx, dy) = if (y - y_top).abs() < 1e-9 {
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
                let mut y = y + dy;
                if let Some(edge) = edge.filter(|_| t < 1.0) {
                    let rough = edge.rough(bf.centre + lr * x, t);
                    y = (y + rough).min(-look.top_below_rail - drop_extra);
                }
                bf.centre + bf.right * (x + dx) + bf.up * y
            })
            .collect(),
    )
}

/// [`build_ballast_on`] where nothing is known of the ground.
#[allow(clippy::too_many_arguments)]
#[cfg_attr(not(test), allow(dead_code))]
pub fn build_ballast(
    seg: &Segment,
    samples: &[Sample],
    sibling: Option<&Siblings>,
    look: &BallastLook,
    space: &Opens,
    density: &DensityParams,
    joints: BedJoints,
    offset: &WorldOffset,
) -> Mesh {
    let ground = Plane(density.dirt);
    build_ballast_on(
        seg, samples, sibling, look, space, density, joints, &ground, offset,
    )
}

/// The bed of one chunk: strips of jittered facets, the dirt-coloured apron beside them, the
/// loose stones on the shoulders, and how it ends beyond them (`bed_edge`). `density` gives the
/// carved floor and the dirt colour, `ground` the rock as it is drawn.
#[allow(clippy::too_many_arguments)]
pub fn build_ballast_on(
    seg: &Segment,
    samples: &[Sample],
    sibling: Option<&Siblings>,
    look: &BallastLook,
    space: &Opens,
    density: &DensityParams,
    joints: BedJoints,
    ground: &dyn Ground,
    offset: &WorldOffset,
) -> Mesh {
    let mut m = FlatMesh::new();
    if !look.enabled || space.timbered(seg) {
        return empty_mesh(seg, offset);
    }
    let mut idx = ring_indices(samples.len(), RAIL_STEP);
    let non_default = sibling.is_some_and(|sib| !sib.is_default);
    if let Some(sib) = sibling {
        idx.retain(|&i| !sib.shares_bed(seg, samples[i].s));
    }
    if idx.len() < 2 {
        return empty_mesh(seg, offset);
    }
    let (s_lo, s_hi) = (samples[0].s, samples[samples.len() - 1].s);
    let foot = FootLine::flat(look);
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
    let lead = MOUTH_BACK + LIP_TAPER;
    for sp in caverns_between(seg, space, s_lo - lead, s_hi + lead) {
        for s in [
            sp.s0 - lead,
            sp.s0 - MOUTH_BACK,
            sp.s1 + MOUTH_BACK,
            sp.s1 + lead,
        ] {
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
    // A non-default branch's bed sits 12 mm lower so the two never z-fight at the node, and
    // one of two changes of lane that cross lower again.
    // The same between the two lines of a level crossing.
    let gives_way = seg.crossed.is_some_and(|c| !c.main);
    let drop_extra = match seg.piece {
        _ if gives_way => 0.012,
        _ if !non_default => 0.0,
        Piece::Shift { across, .. } if across < 0.0 => 0.024,
        _ => 0.012,
    };
    let base = Color::srgb(look.color[0], look.color[1], look.color[2]).to_linear();
    let dirt = Color::srgb(density.dirt[0], density.dirt[1], density.dirt[2]).to_linear();
    let na = apron_pts(look);
    let edge = Edge {
        seg,
        look,
        siblings: sibling,
        ground,
        drop: drop_extra,
        offset,
    };
    let edge = (!look.edge.is_today()).then_some(&edge);
    // The two shoulders of a ring, for what lies beyond them.
    let shoulders = |s: f64, ring: &[DVec3]| -> [Shoulder; 2] {
        let f = seg.eval(s);
        let right = level_basis(f.tangent).0;
        let (n, deep) = (ring.len(), SHOULDER_FRACS.len());
        [(na, na + deep), (n - 1 - na, n - 1 - na - deep)].map(|(foot, top)| Shoulder {
            top: ring[top],
            foot: ring[foot],
            out: (ring[foot] - f.pos).dot(right).abs(),
            wide: (ring[top] - f.pos).dot(right).abs(),
        })
    };
    if edge.is_some() {
        // Where the bed runs out its rings lie nearer each other.
        let less = |s: f64| bed_factor(seg, s, space, joints).is_none_or(|t| t < 1.0);
        let more: Vec<f64> = (ring_s.windows(2))
            .filter(|w| w[1] - w[0] > 0.3 && (less(w[0]) || less(w[1])))
            .map(|w| (w[0] + w[1]) * 0.5)
            .collect();
        ring_s.extend(more);
        ring_s.sort_by(f64::total_cmp);
    }
    let mut prev: Option<(f64, Vec<DVec3>)> = None;
    for &s in &ring_s {
        let cur = profile(seg, s, look, space, joints, &foot, drop_extra, edge);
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
                    // How far down the shoulder this strip is (1 the lowest).
                    let strips = a.len() - 1 - 2 * na;
                    let from_foot = (k - na.min(k)).min((strips - 1).saturating_sub(k - na.min(k)));
                    if let Some(edge) = edge.filter(|_| from_foot < SHOULDER_FRACS.len()) {
                        let down = 1.0 - from_foot as f64 / SHOULDER_FRACS.len() as f64;
                        for (n, t) in [[p0, p1, p2], [p0, p2, p3]].into_iter().enumerate() {
                            let c = edge.shoulder(c, dirt, down, (r, (k * 2 + n) as u64));
                            m.tri(t[0], t[1], t[2], Color::from(c), toward);
                        }
                        continue;
                    }
                    if let Some(edge) = edge.filter(|_| t_mid < 1.0) {
                        for (n, t) in [[p0, p1, p2], [p0, p2, p3]].into_iter().enumerate() {
                            let no = ((s0 * 8.0).round() as u64, (k * 2 + n) as u64);
                            let c = edge.top(c, dirt, t_mid, no);
                            m.tri(t[0], t[1], t[2], Color::from(c), toward);
                        }
                        continue;
                    }
                    m.quad(p0, p1, p2, p3, Color::from(c), toward);
                }
                if let Some(edge) = edge {
                    let ring = |s: f64, pts: &[DVec3]| {
                        let t = bed_factor(seg, s, space, joints).unwrap_or(0.0);
                        (s, t, shoulders(s, pts))
                    };
                    edge.lay(&mut m, ring(*s0, a), ring(s, cur));
                }
                if t_mid >= 1.0 && edge.is_none() {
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

/// No loose stones this near the middle of a level crossing, metres.
const CROSSING_STONES: f64 = 2.4;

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
            // None on the other line's bed at a level crossing.
            if super::track::at_crossing(seg, s, CROSSING_STONES) {
                continue;
            }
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

/// A crib is a short stack: taller than this (metres from the ground to the stringer's
/// underside, under either rail) and a trestle bent is built instead (user, 2026-12-18: the
/// review found stacks of 2 to 9 m where the floor drops toward a hall).
pub const CRIB_MAX: f64 = 1.5;

/// Tracks nearer to each other than this stand on one row of cribs, and on one row of bents:
/// their own would stand in each other's.
pub const CRIB_LINK: f64 = 2.2;
pub const BENT_LINK: f64 = 2.75;
/// Tracks as near as this lie on each other: one track's own crib holds them.
const ONE_TRACK: f64 = 0.02;
/// The stacks under a cap over several tracks stand this far apart at least, metres, and the
/// cap reaches this far past the outermost.
const STACKS_APART: f64 = 1.3;
const CAP_PAST: f64 = 0.35;

/// Where the stacks stand under one cap that carries every track from `x0` to `x1` (to the
/// right of the track's own middle): under the outermost rails, and evenly between them.
fn wide_crib_xs(x0: f64, x1: f64) -> Vec<f64> {
    let (mut a, mut b) = (x0 - GAUGE_HALF, x1 + GAUGE_HALF);
    let short = (STACKS_APART - (b - a)).max(0.0) * 0.5;
    a -= short;
    b += short;
    let n = ((b - a) / STACKS_APART + 1e-9).floor().max(1.0) as usize;
    (0..=n).map(|i| a + (b - a) * i as f64 / n as f64).collect()
}

/// The cap over those stacks, the stringers let into it as into a bent's.
fn wide_cap(f: &Frame, xs: &[f64], key: (u64, u64, u64)) -> minecart_gen::timber::Beam {
    let c = f.pos + f.up * (timber::TIE_UNDERSIDE - timber::TIMBER * 0.5);
    minecart_gen::timber::Beam {
        a: c + f.right * (xs[0] - CAP_PAST),
        b: c + f.right * (xs[xs.len() - 1] + CAP_PAST),
        up: f.up,
        w: timber::TIMBER,
        h: timber::TIMBER,
        key,
    }
}

/// The part of `(a, b)` over which the bed is whole ([`bed_cut`] is 1): all of it, or up to
/// where a taper toward a pit or a cavern's mouth begins at one end or both. Empty (`a` twice)
/// where none of it is.
fn whole_bed(seg: &Segment, space: &Opens, (a, b): (f64, f64)) -> (f64, f64) {
    let whole = |q: f64| bed_cut(seg, q, space, BedJoints::NONE).is_some_and(|t| t >= 1.0);
    // The edge between a place where the bed is cut and one where it is whole.
    let edge = |mut cut: f64, mut full: f64| {
        for _ in 0..14 {
            let mid = (cut + full) * 0.5;
            if whole(mid) {
                full = mid;
            } else {
                cut = mid;
            }
        }
        full
    };
    let at = [a, (a + b) * 0.5, b];
    let Some(first) = at.iter().position(|q| whole(*q)) else {
        return (a, a);
    };
    let last = at.iter().rposition(|q| whole(*q)).unwrap_or(first);
    (
        if first == 0 {
            a
        } else {
            edge(at[first - 1], at[first])
        },
        if last == 2 {
            b
        } else {
            edge(at[last + 1], at[last])
        },
    )
}

/// The missing rails of a segment that have timber under them.
pub fn bites(seg: &Segment, space: &Opens) -> Vec<Bite> {
    let mut all = Bite::all(seg);
    let on_piece = space.timbered(seg);
    all.retain(|b| {
        let mid = (b.s0 + b.s1) * 0.5;
        on_piece
            || caverns_between(seg, space, b.s0, b.s1)
                .iter()
                .any(|sp| mid > sp.s0 && mid < sp.s1)
    });
    all
}

/// Draws the timber under one segment, damaged where a rail over it is missing.
struct Wood<'a> {
    seg: &'a Segment,
    offset: &'a WorldOffset,
    bites: Vec<Bite>,
}

impl Wood<'_> {
    fn lay(&self, m: &mut FlatMesh, beams: &[minecart_gen::timber::Beam]) {
        if self.bites.is_empty() {
            return timber::draw_beams(m, self.offset, beams);
        }
        let left = bitten(&|s| self.seg.eval(s), &self.bites, beams);
        timber::draw_beams(m, self.offset, &left.beams);
        timber::draw_broken(m, self.offset, &left.ends);
    }

    fn bent(&self, m: &mut FlatMesh, f: &Frame, ground: &dyn Fn(f64) -> f64, key: (u64, u64)) {
        self.lay(m, &minecart_gen::timber::bent(f, ground, key).0);
    }

    fn stringers(&self, m: &mut FlatMesh, f0: &Frame, f1: &Frame, key: (u64, u64)) {
        self.lay(m, &minecart_gen::timber::stringers(f0, f1, key));
    }

    /// The two stringers of one bay, each left out where it would lie in a neighbour's.
    fn long_beams(
        &self,
        m: &mut FlatMesh,
        bay: (f64, f64),
        sibling: Option<&Siblings>,
        key: (u64, u64),
    ) {
        self.lay(m, &stringers_laid(self.seg, bay, sibling, key));
    }
}

/// A bay's stringers are laid in two lengths where the track bows further than this up or down
/// from the straight line between its ends, metres: a straight beam had the ties sunk in it in
/// a sharp dip and stood off them on a crest (fault hunt, 2026-12-24).
const STRINGER_BOW: f64 = 0.05;

/// Those beams.
fn stringers_laid(
    seg: &Segment,
    (a, b): (f64, f64),
    sibling: Option<&Siblings>,
    key: (u64, u64),
) -> Vec<minecart_gen::timber::Beam> {
    use minecart_gen::timber::stringers;
    let (fa, fb, middle) = (seg.eval(a), seg.eval(b), seg.eval((a + b) * 0.5));
    // (Under each rail: on a bank the two bow by different amounts.)
    let bow = [-GAUGE_HALF, GAUGE_HALF].map(|x| {
        let under = |f: &Frame| f.pos + f.right * x + f.up * timber::TIE_UNDERSIDE;
        ((under(&middle) - (under(&fa) + under(&fb)) * 0.5).dot(middle.up)).abs()
    });
    if bow[0].max(bow[1]) > STRINGER_BOW && b - a > 1.0 {
        let m = (a + b) * 0.5;
        let mut out = stringers_laid(seg, (a, m), sibling, key);
        out.extend(stringers_laid(seg, (m, b), sibling, key));
        return out;
    }
    let whole = stringers(&fa, &fb, key);
    let Some(sib) = sibling else {
        return whole.to_vec();
    };
    let steps = ((b - a) / 0.1).ceil().max(1.0) as usize;
    let at = |i: usize| a + (b - a) * i as f64 / steps as f64;
    let mut out = Vec::new();
    for (n, side) in [-1.0f64, 1.0].into_iter().enumerate() {
        let free: Vec<bool> = (0..=steps)
            .map(|i| !sib.stringer_taken(seg, at(i), side))
            .collect();
        if free.iter().all(|f| *f) {
            out.push(whole[n]);
            continue;
        }
        let mut from = None;
        for i in 0..=steps + 1 {
            match (from, free.get(i).is_some_and(|f| *f)) {
                (None, true) => from = Some(i),
                (Some(k), false) => {
                    if i - 1 > k {
                        out.push(stringers(&seg.eval(at(k)), &seg.eval(at(i - 1)), key)[n]);
                    }
                    from = None;
                }
                _ => {}
            }
        }
    }
    out
}

/// Whether ground this far from the rails is too deep for a crib.
fn crib_too_tall_at(ground: f64) -> bool {
    timber::TIE_UNDERSIDE - timber::TIMBER - ground > CRIB_MAX
}

/// Whether the cribs under both rails at a spot would be taller than [`CRIB_MAX`].
/// `ground(x)` is the ground height at the lateral offset `x` (negative: below the rails).
pub fn crib_too_tall(ground: &dyn Fn(f64) -> f64) -> bool {
    [-GAUGE_HALF, GAUGE_HALF]
        .into_iter()
        .any(|x| timber::TIE_UNDERSIDE - timber::TIMBER - ground(x) > CRIB_MAX)
}

/// The timber that goes with the bed in one chunk: stringers on cribs along a timbered piece,
/// at every full gap a bent with stringers carrying the rails out over the pit (both ends), a
/// trestle across a cavern, and at a piece joint against a differently carried piece the
/// bedded side's stringers over its bed's taper and a crib at the joint. Drawn like the
/// ties.
#[allow(clippy::too_many_arguments)]
pub fn build_bed_timber(
    seg: &Segment,
    s_lo: f64,
    s_hi: f64,
    sibling: Option<&Siblings>,
    look: &BallastLook,
    field: Option<&DensityField>,
    space: &Opens,
    floor: f64,
    joints: BedJoints,
    offset: &WorldOffset,
) -> Mesh {
    let mut m = FlatMesh::new();
    if !look.enabled {
        return empty_mesh(seg, offset);
    }
    let wood = Wood {
        seg,
        offset,
        bites: bites(seg, space),
    };
    let shared = |s: f64| sibling.is_some_and(|sib| sib.shares_bed(seg, s));
    let ground = |s: f64, x: f64| ground_at(seg, s, x, field, space, floor);
    let plumb = |s: f64, x: f64| ground_plumb(seg, s, x, field, space, floor);
    let under = |s: f64, link: f64| match sibling {
        Some(sib) => sib.stands_under(seg, s, link),
        None => Some((0.0, 0.0)),
    };
    let timbered = space.timbered(seg);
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
            // Only as far as the bed is whole: where it tapers toward a pit or a cavern's
            // mouth the lip's own stringers begin, and a whole length here lay inside them
            // (fault hunt, 2026-12-24: "timber drawn twice").
            let (a, b) = whole_bed(seg, space, (a, b));
            if b - a > 0.05 {
                wood.long_beams(&mut m, (a, b), sibling, (seg.id.0, 3000 + kk));
            }
        }
        if s >= s_lo && s < s_hi && carried(s) {
            // One frame under every track that is near, as at a switch until its ways part.
            let Some((x0, x1)) = under(s, CRIB_LINK) else {
                continue;
            };
            let f = seg.eval(s);
            if x1 - x0 > ONE_TRACK {
                let xs = wide_crib_xs(x0, x1);
                if xs.iter().any(|x| crib_too_tall_at(ground(s, *x))) {
                    let key = (seg.id.0, 3000 + kk * 2);
                    let beams = bent_over(&f, (x0, x1), &|x| plumb(s, x), key);
                    wood.lay(&mut m, &beams);
                    continue;
                }
                let cap = wide_cap(&f, &xs, (seg.id.0, 3000 + kk * 2, 1));
                wood.lay(&mut m, &[cap]);
                for (i, x) in xs.into_iter().enumerate() {
                    timber::crib_under(
                        &mut m,
                        offset,
                        &f,
                        x,
                        ground(s, x),
                        (seg.id.0, 3000 + kk * 8 + i as u64),
                    );
                }
                continue;
            }
            // Where the ground has dropped away (the last metres before a hall's mouth) a
            // bent stands in for the two crib stacks (user, 2026-12-18).
            if crib_too_tall(&|x| ground(s, x)) {
                wood.bent(&mut m, &f, &|x| plumb(s, x), (seg.id.0, 3000 + kk * 2));
                continue;
            }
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
    // Piece joints (user, 2026-12-18: a timber stack like the timbered piece's others, not a
    // short bent, which made the pieces show): on the bedded side stringers over the bed's
    // taper to the joint; at the joint a crib under each rail on the probed ground, drawn
    // once (by the piece that starts there; of fork branches, the default one).
    let lead = MOUTH_BACK + LIP_TAPER;
    let caverns = caverns_between(seg, space, s_lo - lead, s_hi + lead);
    for (at_start, joint) in [(true, joints.start), (false, joints.end)] {
        if !joint {
            continue;
        }
        let s_joint = if at_start { seg.s_start() } else { seg.s_end() };
        // (Over a cavern there is no bed to join: the trestle carries both pieces, and a
        // joint's frame stood in one of its own; fault hunt, 2026-12-24.)
        if (caverns.iter())
            .any(|sp| s_joint > sp.s0 - JOINT_CRIB_NEAR && s_joint < sp.s1 + JOINT_CRIB_NEAR)
        {
            continue;
        }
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
                wood.stringers(&mut m, &fa, &fb, (seg.id.0, 7000 + at_start as u64));
            }
        }
        if at_start
            && s_joint >= s_lo
            && s_joint < s_hi
            && seg.branch.is_none_or(|b| b.default)
            && !shared(s_joint)
        {
            // A regular crib of the timbered piece within a metre serves as the joint's.
            // The regular cribs stand on the timbered side only: ahead when this piece is the
            // timbered one, behind otherwise.
            let k = s_joint / CRIB_SPACING;
            let k = if timbered { k.ceil() } else { k.floor() } * CRIB_SPACING;
            let near = (k - s_joint).abs() < JOINT_CRIB_NEAR;
            let f = seg.eval(s_joint);
            if crib_too_tall(&|x| ground(s_joint, x)) {
                wood.bent(&mut m, &f, &|x| plumb(s_joint, x), (seg.id.0, 7002));
            } else if !near {
                for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
                    let x = side * GAUGE_HALF;
                    timber::crib_under(
                        &mut m,
                        offset,
                        &f,
                        x,
                        ground(s_joint, x),
                        (seg.id.0, 7002 + i as u64),
                    );
                }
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
            let (mut a, mut b) = (a.max(s_lo).max(seg.s_start()), b.min(s_hi).min(seg.s_end()));
            // (A gap over a cavern, or beside one: the trestle lays its own stringers from a
            // lead before the mouth to a lead past the far one, and the lip's lay in them;
            // fault hunt, 2026-12-24.)
            for sp in &caverns {
                let (c, d) = (sp.s0 - lead, sp.s1 + lead);
                if c <= a && d > a {
                    a = d.min(b);
                } else if c < b && d >= b {
                    b = c.max(a);
                }
            }
            if b - a > 0.05 {
                let fa = seg.eval(a);
                let fb = seg.eval(b);
                wood.stringers(&mut m, &fa, &fb, (seg.id.0, key));
            }
            if s_bent >= s_lo && s_bent < s_hi && seg.contains(s_bent) {
                let f = seg.eval(s_bent);
                let pit = floor - gap_pit_depth(seg, s_bent);
                // (Over a cavern the floor is the cavern's, not the pit's: the posts ended
                // 11 m over it.)
                let over = (caverns.iter()).find(|sp| s_bent > sp.s0 && s_bent < sp.s1);
                // (One of the trestle's own frames this near is the lip's.)
                let stands = over.is_some_and(|sp| {
                    let pitch = bent_pitch(sp).0;
                    let near = sp.s0 + ((s_bent - sp.s0) / pitch).round() * pitch;
                    (near - s_bent).abs() < LIP_BENT_NEAR
                        && seg.contains(near)
                        && under(near, BENT_LINK).is_some()
                });
                if stands {
                    continue;
                }
                let ground = |x: f64| {
                    // (Asked of the rock, over the pit too: cut to the pit's depth as it is
                    // reckoned, a post ended up to 0.2 m over the floor as it is drawn.)
                    if over.is_some() || field.is_some() {
                        plumb(s_bent, x)
                    } else {
                        pit
                    }
                };
                wood.bent(&mut m, &f, &ground, (seg.id.0, key + 1));
            }
        }
    }
    // R10 cavern trestles: a bent every `BENT_SPACING` from the mouth to the far mouth, on
    // the rock floor the field finds under the rails, stringers between the bents and out to
    // where the bed starts to taper at each mouth.
    for (i, sp) in caverns.iter().enumerate() {
        let key = 9000 + sp.index * 2;
        // (Two caverns nearer to each other than two leads share the way between them, half
        // each: both used to lay the whole of it, one in the other.)
        let before = i.checked_sub(1).map(|k| (caverns[k].s1 + sp.s0) * 0.5);
        let after = caverns.get(i + 1).map(|next| (sp.s1 + next.s0) * 0.5);
        let from = before.map_or(sp.s0 - lead, |m| m.max(sp.s0 - lead));
        let to = after.map_or(sp.s1 + lead, |m| m.min(sp.s1 + lead));
        for (a, b) in [(from, sp.s0), (sp.s1, to)] {
            let (a, b) = (a.max(s_lo).max(seg.s_start()), b.min(s_hi).min(seg.s_end()));
            if b - a > 0.05 && !shared((a + b) * 0.5) {
                wood.long_beams(&mut m, (a, b), sibling, (seg.id.0, key + 1));
            }
        }
        let (pitch, n) = bent_pitch(sp);
        // On the test yard a station of the catalogue has its own support in place of the
        // bents (`minecart_gen::supports`, W1b), frame by frame at the bents' places; or
        // several supports in one hollow, one handing over to the next.
        let eval = |q: f64| seg.eval(q.clamp(seg.s_start(), seg.s_end()));
        let run = yard_run(seg, sp, field, space, &eval);
        let row = yard_row(seg, sp, sibling, field, space, &mut |chain| {
            for slot in chain.slots() {
                if slot.s >= s_lo && slot.s < s_hi && seg.contains(slot.s) {
                    wood.lay(&mut m, &chain.build(slot.what).beams);
                }
            }
        });
        for k in 0..=n {
            let s = sp.s0 + k as f64 * pitch;
            if k > 0 {
                let (a, b) = (
                    (s - pitch).max(s_lo).max(seg.s_start()),
                    s.min(s_hi).min(seg.s_end()),
                );
                if b - a > 0.05 && !shared((a + b) * 0.5) {
                    wood.long_beams(&mut m, (a, b), sibling, (seg.id.0, key + 1));
                }
            }
            if !row && s >= s_lo && s < s_hi && seg.contains(s) && !shared(s) {
                match &run {
                    Some(run) => {
                        wood.lay(&mut m, &run.frame(k).beams);
                        if k < n {
                            wood.lay(&mut m, &run.bay(k).beams);
                        }
                    }
                    None => {
                        let f = seg.eval(s);
                        let Some((x0, x1)) = under(s, BENT_LINK) else {
                            continue;
                        };
                        if x1 - x0 > ONE_TRACK {
                            let key = (seg.id.0, key + k);
                            let beams = bent_over(&f, (x0, x1), &|x| plumb(s, x), key);
                            wood.lay(&mut m, &beams);
                            continue;
                        }
                        wood.bent(&mut m, &f, &|x| plumb(s, x), (seg.id.0, key + k));
                    }
                }
            }
        }
    }
    // The test yard's ledges: the bed is the tunnel's own; the kerb and the posts stand on
    // the shelf's edge.
    if let (true, Some(rock)) = (space.params.yard, field) {
        for (_, st, a, b) in minecart_gen::yard::stations_between(s_lo, s_hi) {
            let (Some(kind), None) = (st.kind(), st.hollow) else {
                continue;
            };
            if !seg.contains((a + b) * 0.5) {
                continue;
            }
            let eval = |q: f64| seg.eval(q.clamp(seg.s_start(), seg.s_end()));
            let run = Run {
                kind,
                s0: a,
                s1: b,
                eval: &eval,
                rock,
                key: seg.id.0,
            };
            let (pitch, n) = run.pitch();
            for k in 0..=n {
                let s = a + k as f64 * pitch;
                if s >= s_lo && s < s_hi {
                    wood.lay(&mut m, &run.frame(k).beams);
                    if k < n {
                        wood.lay(&mut m, &run.bay(k).beams);
                    }
                }
            }
        }
    }
    if m.is_empty() {
        return empty_mesh(seg, offset);
    }
    m.build()
}

/// The catalogue support that stands over the cavern stretch `sp` on the test yard.
fn yard_run<'a>(
    seg: &Segment,
    sp: &Span,
    field: Option<&'a DensityField>,
    space: &Opens,
    eval: &'a dyn Fn(f64) -> Frame,
) -> Option<Run<'a>> {
    let kind = yard_kind(space, (sp.s0 + sp.s1) * 0.5)?;
    Some(Run {
        kind,
        s0: sp.s0,
        s1: sp.s1,
        eval,
        rock: field?,
        key: seg.id.0,
    })
}

/// Hands `to` the supports that stand one after another over the cavern stretch `sp` on the
/// test yard, if this is the track that carries them (several tracks side by side stand on one
/// row of frames, in the middle one's place). Says whether there are such supports at all.
fn yard_row(
    seg: &Segment,
    sp: &Span,
    sibling: Option<&Siblings>,
    field: Option<&DensityField>,
    space: &Opens,
    to: &mut dyn FnMut(&Chain),
) -> bool {
    let mid = (sp.s0 + sp.s1) * 0.5;
    let Some(minecart_gen::yard::Hold::Chain(parts, look)) =
        yard_station(space, mid).map(|st| st.hold)
    else {
        return false;
    };
    let mine = match sibling {
        Some(sib) => sib.stands_under(seg, mid, BENT_LINK),
        None => Some((0.0, 0.0)),
    };
    if let (Some(tracks), Some(rock)) = (mine, field) {
        // (Past the piece's ends, where the tunnel's last set stands, straight on.)
        let on = |q: f64| {
            let at = q.clamp(seg.s_start(), seg.s_end());
            let mut f = seg.eval(at);
            f.pos += f.tangent * (q - at);
            f
        };
        to(&Chain {
            parts: parts.iter().map(|p| p.moved(sp.s0)).collect(),
            eval: &on,
            rock,
            key: seg.id.0,
            look: drawn_look(look),
            tracks,
            sets: sets_beside(sp.s0, sp.s1, &|s| {
                super::frames::frame_at_any(seg, s, sibling, space)
            }),
        });
    }
    true
}

/// A beam across under the ties: where along the track it lies, and how far to the left (under
/// zero) and to the right of the track's middle it reaches.
pub struct CrossBeam {
    pub s: f64,
    pub reach: (f64, f64),
}

/// The cross beams of the test yard's own support over the cavern stretch `sp`, in order, for
/// what stands on them (a lamp post: the user, 2026-12-24, "move each along to the nearest
/// cross beam"). `None` where the game's own trestle stands, which has one on every frame.
pub fn cross_beams(
    seg: &Segment,
    sp: &Span,
    sibling: Option<&Siblings>,
    field: Option<&DensityField>,
    space: &Opens,
) -> Option<Vec<CrossBeam>> {
    let eval = |q: f64| seg.eval(q.clamp(seg.s_start(), seg.s_end()));
    let mut out: Vec<CrossBeam> = Vec::new();
    let mut take = |s: f64, beams: &[minecart_gen::timber::Beam]| {
        if !seg.contains(s) {
            return;
        }
        let f = seg.eval(s);
        for b in beams {
            let at = |p: DVec3| {
                let d = p - f.pos;
                (d.dot(f.right), d.dot(f.up), d.dot(f.tangent))
            };
            let (a, b, h) = (at(b.a), at(b.b), b.h);
            let (l, r) = if a.0 < b.0 { (a, b) } else { (b, a) };
            // Level across under the ties, from one side of the track to the other.
            let top = |p: (f64, f64, f64)| (p.1 + h * 0.5 - timber::TIE_UNDERSIDE).abs() < 0.05;
            if l.0 < -1.0 && r.0 > 1.0 && top(l) && top(r) && (l.2 - r.2).abs() < 0.2 {
                out.push(CrossBeam {
                    s: s + (l.2 + r.2) * 0.5,
                    reach: (l.0, r.0),
                });
            }
        }
    };
    if let Some(run) = yard_run(seg, sp, field, space, &eval) {
        let (pitch, n) = run.pitch();
        for k in 0..=n {
            take(sp.s0 + k as f64 * pitch, &run.frame(k).beams);
        }
    } else if !yard_row(seg, sp, sibling, field, space, &mut |chain| {
        for slot in chain.slots() {
            take(slot.s, &chain.build(slot.what).beams);
        }
    }) {
        return None;
    }
    out.sort_by(|a, b| a.s.total_cmp(&b.s));
    Some(out)
}

/// The look a change of support is drawn in: the station's own. (A picture may ask for
/// another, to lay the ways side by side.)
fn drawn_look(look: Look) -> Look {
    #[cfg(test)]
    match std::env::var("MINECART_LOOK").as_deref() {
        Ok("pair") => return Look::Pair,
        Ok("corbel") => return Look::Corbel,
        _ => {}
    }
    look
}

/// The test yard's station at `s`, if the yard is on.
fn yard_station(space: &Opens, s: f64) -> Option<&'static minecart_gen::yard::Station> {
    if !space.params.yard {
        return None;
    }
    minecart_gen::yard::station_at(s).map(|(st, _, _)| st)
}

/// The catalogue support of the test yard's station at `s`, if the yard is on and the station
/// has one.
fn yard_kind(space: &Opens, s: f64) -> Option<minecart_gen::supports::Kind> {
    yard_station(space, s).and_then(|st| st.kind())
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecart_gen::density::{segment_timbered, timber_carry};
    use minecart_gen::space::SpaceLayout;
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
        assert_eq!(bed_cut(seg, mid, &Opens::plain(&space), NO_JOINTS), None);
        assert_eq!(bed_factor(seg, mid, &Opens::plain(&space), NO_JOINTS), None);
        assert_eq!(
            bed_cut(
                seg,
                sp.s0 - MOUTH_BACK - LIP_TAPER - 1.0,
                &Opens::plain(&space),
                NO_JOINTS
            ),
            Some(1.0)
        );
        assert!(bed_cut(
            seg,
            sp.s0 - MOUTH_BACK - LIP_TAPER * 0.5,
            &Opens::plain(&space),
            NO_JOINTS
        )
        .is_some_and(|t| (t - 0.5).abs() < 0.01));
        // The analytic ground in the middle of the span is the cavern floor.
        let sec = space.section_at(mid);
        let g = ground_at(seg, mid, 0.0, None, &Opens::plain(&space), -0.6);
        let drop = TIMBER_FLOOR_DROP * timber_carry(seg);
        assert!((g - (-0.6 - sec.depth.max(drop))).abs() < 1e-6);
        // A field finds a floor near it.
        let field = DensityField::new_with_space(&track, seed, Default::default(), space.params);
        let g2 = ground_at(seg, mid, 0.0, Some(&field), &Opens::plain(&space), -0.6);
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
            &Opens::plain(&space),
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
            &Opens::plain(&space),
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

    /// R10 fix (user, 2026-12-17: "just either or"): a piece whose bank passes 12° or grade 8°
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
        assert_eq!(bed_factor(seg, mid, &Opens::plain(&space), NO_JOINTS), None);
        assert_eq!(
            bed_cut(seg, mid, &Opens::plain(&space), NO_JOINTS),
            Some(1.0)
        );
        // The ease-in, where the bank is still gentle: no bed either (per piece).
        assert_eq!(
            bed_factor(seg, seg.s_start() + 1.0, &Opens::plain(&space), NO_JOINTS),
            None
        );
        // Stringers and cribs over ten metres around the middle; no bed.
        let (lo, hi) = (mid - 5.0, mid + 5.0);
        let m = build_bed_timber(
            seg,
            lo,
            hi,
            None,
            &look,
            None,
            &Opens::plain(&space),
            -0.6,
            NO_JOINTS,
            &offset,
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
            &Opens::plain(&space),
            &DensityParams::default(),
            NO_JOINTS,
            &offset,
        );
        assert!(bed.count_vertices() <= 3, "a bed on a 20° bank");
        // A grade: the piece with the steepest sample is timbered; a piece level throughout
        // (within 8°, no bank over 12°, no hall near) is bedded.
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
        // Gentle pieces away from a hall (within 8°, the limit since 2026-12-18; a piece near
        // a hall rides on timber whatever its grade), over the opening of a few seeds.
        let mut level = 0;
        for seed in 1..=12 {
            let (track, _) = bedded_piece(seed);
            for flat in track.segments().filter(|sg| {
                !sg.near_hall
                    && sg.samples.iter().all(|smp| {
                        smp.frame.tangent.y.abs() < 7.9f64.to_radians().sin()
                            && bank_of(&smp.frame).abs() < 11f64.to_radians()
                    })
            }) {
                level += 1;
                assert!(!segment_timbered(flat));
                assert_eq!(timber_carry(flat), 0.0);
            }
        }
        assert!(level > 0, "no level piece in twelve seeds");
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
        let layout = no_space();
        let sp = &Opens::plain(&layout);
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
            let p = profile(seg, s_probe, &look, sp, NO_JOINTS, &foot, 0.0, None).unwrap();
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

    /// R10 fix (user, 2026-12-17: "The gravel should still be sloped towards the ground";
    /// then the edge "doesn't meet the actual gravel"): the top to 0.85 m at the tie
    /// undersides, the shoulder sloping down to a foot 1.31 m out (level frame) just under the
    /// clear zone's flat floor (cut exactly, `density::bed_plane_cut`), so the gravel's edge is
    /// at 1.31 m everywhere; no apron by default.
    #[test]
    fn the_shoulders_slope_to_a_buried_foot() {
        let look = BallastLook::default();
        assert!((look.foot_half_width - 1.31).abs() < 1e-9);
        assert!((look.top_half_width - 0.85).abs() < 1e-9);
        assert_eq!(look.apron_width, 0.0);
        assert_eq!(apron_pts(&look), 0);
        // The foot lies a few centimetres under the zone's flat floor.
        let plane = minecart_gen::density::BED_CLEAR_TOP;
        // The base stands this high over the dirt beside it (the user's pick, 2026-12-26).
        assert!((-look.top_below_rail - plane - 0.22).abs() < 1e-9);
        let foot_y = -look.foot_below_rail - FOOT_SINK;
        assert!(foot_y < plane && foot_y > plane - 0.1, "foot at {foot_y}");
        let (track, space) = bedded_piece(18);
        let seg = track
            .segments()
            .find(|sg| !segment_timbered(sg) && sg.len() > 20.0 && sg.hazards.is_empty())
            .expect("a bedded piece");
        let joints = BedJoints::of(&track, seg);
        let s = (seg.s_start() + seg.s_end()) * 0.5;
        assert_eq!(bed_cut(seg, s, &Opens::plain(&space), joints), Some(1.0));
        let foot = FootLine::flat(&look);
        let p = profile(
            seg,
            s,
            &look,
            &Opens::plain(&space),
            joints,
            &foot,
            0.0,
            None,
        )
        .unwrap();
        let f = seg.eval(s);
        let (lr, lu) = level_basis(f.tangent);
        let x = |q: &DVec3| (*q - f.pos).dot(lr);
        let y = |q: &DVec3| (*q - f.pos).dot(lu);
        let (fl, fr) = (&p[0], &p[p.len() - 1]);
        assert!((x(fl) + 1.31).abs() < 1e-9, "left foot at {:.2}", x(fl));
        assert!((x(fr) - 1.31).abs() < 1e-9);
        assert!((y(fl) - foot_y).abs() < 1e-9);
        // The shoulder slopes: its middle point lies between the top and the foot, out and down.
        let mid = &p[1];
        assert!(x(mid) < -0.9 && x(mid) > -1.31 && y(mid) < -0.3 && y(mid) > y(fl));
        // With an apron the ring starts at its lip.
        let aproned = BallastLook {
            apron_width: 1.0,
            ..look
        };
        let p = profile(
            seg,
            s,
            &aproned,
            &Opens::plain(&space),
            joints,
            &foot,
            0.0,
            None,
        )
        .unwrap();
        assert!((x(&p[0]) + 2.31).abs() < 1e-9);
        assert!((y(&p[1]) - y(&p[0]) - APRON_LIP).abs() < 1e-6);
    }

    /// At a joint between a bedded and a timbered piece the bedded side's bed tapers out over
    /// `LIP_TAPER`, and a crib stands at the joint (user, 2026-12-18; a short bent before).
    #[test]
    fn the_bed_ends_on_a_crib_at_a_piece_joint() {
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
                bed_cut(
                    bedded,
                    s_end - LIP_TAPER - 0.5,
                    &Opens::plain(&space),
                    joints
                ),
                Some(1.0)
            );
            let t = bed_cut(
                bedded,
                s_end - LIP_TAPER * 0.5,
                &Opens::plain(&space),
                joints,
            )
            .unwrap();
            assert!((t - 0.5).abs() < 0.01, "taper {t}");
            assert!(bed_cut(bedded, s_end - 0.01, &Opens::plain(&space), joints).unwrap() < 0.02);
            // Stringers over the taper on the bedded side.
            let m = build_bed_timber(
                bedded,
                s_end - LIP_TAPER - 0.1,
                s_end,
                None,
                &look,
                None,
                &Opens::plain(&space),
                -0.6,
                joints,
                &offset,
            );
            assert!(m.count_vertices() / 3 >= 2 * 12, "stringers over the taper");
        }
        // The crib at the joint belongs to the child's first chunk.
        let m = build_bed_timber(
            child,
            child.s_start(),
            child.s_start() + 0.5,
            None,
            &look,
            None,
            &Opens::plain(&space),
            -0.6,
            cj,
            &offset,
        );
        // With no joint, no crib there; nor where one of the child's own cribs stands close.
        let own = (child.s_start() / CRIB_SPACING).ceil() * CRIB_SPACING;
        let near = own - child.s_start() < JOINT_CRIB_NEAR;
        let m0 = build_bed_timber(
            child,
            child.s_start(),
            child.s_start() + 0.5,
            None,
            &look,
            None,
            &Opens::plain(&space),
            -0.6,
            NO_JOINTS,
            &offset,
        );
        if near {
            assert_eq!(m0.count_vertices(), m.count_vertices());
        } else {
            assert!(
                m0.count_vertices() < m.count_vertices(),
                "a crib at the joint"
            );
        }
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

    /// At every switch of the switches lap, banked and steep: until its ways have parted each
    /// crib place has one frame, one way's, that reaches under the rails of both; its stacks
    /// stand clear of each other and of the other way's later ones; and no stringer of one way
    /// lies in one of the other's.
    #[test]
    fn one_frame_under_both_ways_of_a_switch() {
        use minecart_gen::chain::overlap;
        use minecart_gen::yard::switches::{Tilted, SWITCHES};
        let (mut shared_frames, mut drawn) = (0, 0);
        for (no, sw) in SWITCHES.iter().enumerate() {
            let (into, switch) = sw.lay(Tilted::low(no), 19.2);
            let mut track = Track::new();
            let mut planner = Planner::new(1, PlanParams::yard());
            planner.extend_to(&mut track, 1.0);
            planner.lay_switch_here(&mut track, &into, Box::leak(Box::new(switch)));
            let space = *planner.space();
            let field =
                DensityField::new_with_space(&track, 1, DensityParams::default(), space.params);
            let opens = Opens::plain(&space);
            let ways: Vec<&Segment> = track.segments().filter(|g| g.branch.is_some()).collect();
            assert_eq!(ways.len(), 2);
            let sibs: Vec<_> = ways
                .iter()
                .map(|g| Siblings::of(&track, g).unwrap())
                .collect();
            let (a, b) = (
                ways[0].s_start(),
                ways[0].s_end().min(ways[1].s_end()) - 0.01,
            );
            let mut k = (a / CRIB_SPACING).ceil();
            while k * CRIB_SPACING < b {
                let s = k * CRIB_SPACING;
                k += 1.0;
                let mut stacks: Vec<DVec3> = Vec::new();
                let mut frames = 0;
                let mut carried = [false; 2];
                for (i, g) in ways.iter().enumerate() {
                    let Some((x0, x1)) = sibs[i].stands_under(g, s, CRIB_LINK) else {
                        continue;
                    };
                    frames += 1;
                    let f = g.eval(s);
                    let xs = if x1 - x0 > ONE_TRACK {
                        shared_frames += 1;
                        let xs = wide_crib_xs(x0, x1);
                        // And the game draws it.
                        let offset = WorldOffset(DVec3::ZERO);
                        let mesh = build_bed_timber(
                            g,
                            s - 0.01,
                            s + 0.01,
                            Some(&sibs[i]),
                            &BallastLook::default(),
                            Some(&field),
                            &opens,
                            field.params.floor,
                            BedJoints::of(&track, g),
                            &offset,
                        );
                        let mesh = timber::corners(&mesh);
                        let kk = (s / CRIB_SPACING).round() as u64;
                        let key = (g.id.0, 3000 + kk * 2);
                        let ground =
                            |x| ground_at(g, s, x, Some(&field), &opens, field.params.floor);
                        // (A frame's posts stand plumb, and find the ground plumb.)
                        let plumb =
                            |x| ground_plumb(g, s, x, Some(&field), &opens, field.params.floor);
                        let want = if xs.iter().any(|x| crib_too_tall_at(ground(*x))) {
                            bent_over(&f, (x0, x1), &plumb, key)
                        } else {
                            vec![wide_cap(&f, &xs, (key.0, key.1, 1))]
                        };
                        // (Gravel carries the ways where the track is level enough.)
                        if bed_factor(g, s, &opens, BedJoints::of(&track, g)).is_none() {
                            assert!(!want.is_empty());
                            for b in &want {
                                let shown = timber::is_drawn(&mesh, &offset, b);
                                assert!(shown, "switch {no} at {s:.1}: {b:?}");
                            }
                            drawn += 1;
                        }
                        xs
                    } else {
                        vec![-GAUGE_HALF, GAUGE_HALF]
                    };
                    for (j, o) in ways.iter().enumerate() {
                        let x = (o.eval(s).pos - f.pos).dot(f.right);
                        carried[j] |= x - GAUGE_HALF > xs[0] - CAP_PAST
                            && x + GAUGE_HALF < xs[xs.len() - 1] + CAP_PAST;
                    }
                    if x1 - x0 > ONE_TRACK {
                        let near = xs.windows(2).map(|w| w[1] - w[0]);
                        assert!(near.clone().all(|d| d > STACKS_APART - 1e-6), "{no} {s}");
                    }
                    // (The outer two: the inner ones stand between them.)
                    stacks.extend([xs[0], xs[xs.len() - 1]].map(|x| f.pos + f.right * x));
                }
                assert!(frames >= 1 && carried == [true; 2], "switch {no} at {s:.1}");
                if let [a0, a1, b0, b1] = stacks[..] {
                    for (p, q) in [(a0, b0), (a0, b1), (a1, b0), (a1, b1)] {
                        assert!(p.distance(q) > 1.2, "switch {no} at {s:.1}: stacks clash");
                    }
                }
                let beams: Vec<Vec<_>> = (0..2)
                    .map(|i| {
                        if sibs[i].shares_bed(ways[i], s + 0.5 * CRIB_SPACING) {
                            return Vec::new();
                        }
                        let bay = (s, (s + CRIB_SPACING).min(b));
                        stringers_laid(ways[i], bay, Some(&sibs[i]), (i as u64, 0))
                    })
                    .collect();
                for p in &beams[0] {
                    for q in &beams[1] {
                        let d = overlap(p, q);
                        assert!(d == 0.0, "switch {no} at {s:.1}: {d:.4} m3 in each other");
                    }
                }
            }
        }
        assert!(
            shared_frames > 60 && drawn > 60,
            "{shared_frames}, {drawn} on timber"
        );
    }
}
