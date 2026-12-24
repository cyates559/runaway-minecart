//! Hazard dressing shared by the track renderer and the crash colliders (R6, SPEC §7.2 tells):
//! the pit under a full gap, the sag of a Trap's rails and the state of each tie (missing,
//! broken, tilted), the side obstacles and the buffer stop. No loose rocks since 2026-12-18
//! (user: "remove all the square blocks ... from rubble from all obstacles and traps... they
//! don't fit with the world"): a Trap's dead end and its rockfall are closed by the rock
//! itself (`minecart_gen::density::scree_start`). Everything is a deterministic function of the segment,
//! so the drawn geometry and the colliders agree.

use glam::DVec3;
use minecart_gen::track::{BlockKind, BranchKind, HazardKind, Segment, Show, Side};

use super::meshes::jitter;
/// Depth of the pit under the tube floor at arc length `s` (zero outside full gaps).
pub fn pit_depth(seg: &Segment, s: f64) -> f64 {
    minecart_gen::density::gap_pit_depth(seg, s)
}

pub fn is_trap(seg: &Segment) -> bool {
    seg.info.kind == BranchKind::Trap
}

fn rnd(seg: &Segment, a: u64, b: u64) -> f64 {
    jitter(seg.id.0, a, b) as f64
}

/// How the cart sits on a Trap's ruined rails at `s`: lateral and vertical offset of the
/// rail-plane point between the wheels and the roll the two rails' sag difference gives
/// (radians, positive lifts the left side like the sim's φ). Zero off a Trap. The cart's
/// visual pose adds this so it rides the drawn rails instead of floating above the planned
/// centreline (user, R6: "it slowly starts to feel like it's not on the track anymore").
pub fn rail_ride_offset(seg: &Segment, s: f64, gauge_half: f64) -> (f64, f64, f64) {
    let (lx, ly) = trap_rail_offset(seg, s, -1.0);
    let (rx, ry) = trap_rail_offset(seg, s, 1.0);
    let roll = ((ry - ly) / (2.0 * gauge_half)).atan();
    ((lx + rx) * 0.5, (ly + ry) * 0.5, roll)
}

/// Vertical sag and lateral kink of a Trap branch's rail at `s` (zero elsewhere): the track
/// past the frog is visibly ruined.
pub fn trap_rail_offset(seg: &Segment, s: f64, side: f64) -> (f64, f64) {
    if !is_trap(seg) {
        return (0.0, 0.0);
    }
    use std::f64::consts::TAU;
    let dead_end = seg
        .hazards
        .iter()
        .find(|h| h.kind == HazardKind::DeadEnd)
        .map(|h| h.s0)
        .unwrap_or(seg.s_start());
    // Ramps in over the first 6 m past the frog so the rails still meet the trunk's.
    let fade = ((s - dead_end) / 6.0).clamp(0.0, 1.0);
    let sag = -0.055 * (1.0 - (s / 5.3 * TAU + side * 1.1).cos()) * 0.5
        - 0.035 * (1.0 - (s / 2.9 * TAU - side * 0.7).cos()) * 0.5;
    let kink = 0.03 * (s / 4.1 * TAU + side * 2.3).sin();
    (kink * fade, sag * fade)
}

/// What is left of the tie at `s` (tie index `k`): the one-sided gap's tell is the ties going
/// missing from `tell_s` on, and only the kept rail's half remains inside the gap; a Trap
/// branch loses a third of its ties and the rest lie askew.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TieState {
    Normal,
    Missing,
    /// Only the half on this side of the centre line remains.
    Half(Side),
    /// Shoved out of line: extra yaw (radians) and extra sink (metres).
    Askew {
        yaw: f64,
        sink: f64,
    },
}

pub fn tie_state(seg: &Segment, s: f64, k: u64) -> TieState {
    for hz in &seg.hazards {
        // Nothing spans a full gap; the lip itself is its tell.
        if hz.kind == HazardKind::FullGap && s >= hz.s0 - 0.3 && s < hz.s1 + 0.3 {
            return TieState::Missing;
        }
        let HazardKind::OneSidedGap { side } = hz.kind else {
            continue;
        };
        if s >= hz.s0 - 0.3 && s < hz.s1 + 0.3 {
            // Inside the gap: the kept rail's half only, and a few of those gone too.
            return if rnd(seg, k, 70) > 0.55 {
                TieState::Missing
            } else {
                TieState::Half(side.other())
            };
        }
        if s >= hz.tell_s && s < hz.s0 {
            // Decaying toward the gap: more missing and broken ties the closer it gets.
            let t = (s - hz.tell_s) / (hz.s0 - hz.tell_s).max(0.1);
            let r = rnd(seg, k, 71).abs();
            if r < 0.15 + 0.5 * t {
                return TieState::Missing;
            }
            if r < 0.4 + 0.5 * t {
                return TieState::Half(side.other());
            }
            return TieState::Askew {
                yaw: 0.12 * rnd(seg, k, 72) * (0.5 + t),
                sink: 0.03 * t,
            };
        }
    }
    if is_trap(seg) {
        let dead_end = seg
            .hazards
            .iter()
            .find(|h| h.kind == HazardKind::DeadEnd)
            .map(|h| h.s0)
            .unwrap_or(seg.s_start());
        if s > dead_end + 0.5 {
            let r = rnd(seg, k, 73).abs();
            if r < 0.4 {
                return TieState::Missing;
            }
            if r < 0.55 {
                return TieState::Half(if rnd(seg, k, 74) > 0.0 {
                    Side::Left
                } else {
                    Side::Right
                });
            }
            return TieState::Askew {
                yaw: 0.16 * rnd(seg, k, 75),
                sink: 0.02 * rnd(seg, k, 76).abs(),
            };
        }
    }
    TieState::Normal
}

// ---- R7: side obstacles, Trap endings (buffer stop, rockfall) ----

/// How a Trap's dead end is closed (R7, SPEC §7.2 "Center block / buffer stop"): the rails run
/// off into the rock (R6), a buffer stop where they end, or a rockfall across them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    Collapse,
    BufferStop,
    Rockfall,
}

/// The ending of a Trap tail, `None` for every other segment.
pub fn ending(seg: &Segment) -> Option<Ending> {
    if !seg.ends_dead() || !seg.hazards.iter().any(|h| h.kind == HazardKind::DeadEnd) {
        return None;
    }
    for h in &seg.hazards {
        if let HazardKind::Block { kind } = h.kind {
            return Some(match kind {
                BlockKind::BufferStop => Ending::BufferStop,
                BlockKind::Rockfall => Ending::Rockfall,
            });
        }
    }
    Some(Ending::Collapse)
}

/// Where the greybox tube's dark wall closes the tunnel past the end of the rails: just
/// behind a buffer stop, a metre past the rails otherwise (the rock's scree slope starts at
/// the rails' end or before it).
pub fn wall_s(seg: &Segment) -> f64 {
    match ending(seg) {
        Some(Ending::BufferStop) => 2.5,
        _ => 1.0,
    }
}

/// An oriented box in world space (centre and half-extent vectors) with a flat colour: the
/// drawn geometry and the crash collider of a beam, a rock spur or a buffer stop.
#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub centre: DVec3,
    pub hx: DVec3,
    pub hy: DVec3,
    pub hz: DVec3,
    pub color: (f32, f32, f32),
}

/// How far from the centre line a side obstacle is drawn: into the wall, past the voxel
/// rock's roughest excursion (R8; the tube wall is at 3.5 m, the rock at 3.5 ± 0.6), so the
/// outer end is always buried. The hazard rectangle (what kills) ends at 3.5 m regardless.
const OBSTACLE_DRAW_OUTER: f64 = 4.4;
/// A beam or rock is drawn in pieces this long, so it follows a curve.
const OBSTACLE_PIECE: f64 = 1.5;
/// Side obstacles below this height are rocks on the rail side, above it beams on the wall.
pub const OBSTACLE_ROCK_BELOW: f64 = 0.4;

/// A box in the track frame at `s_mid` (banked `right` / `up`, like the sim's cross-section),
/// spanning `x0..x1` right, `y0..y1` up and `sa..sb` along the track.
#[allow(clippy::too_many_arguments)]
fn frame_box(
    seg: &Segment,
    sa: f64,
    sb: f64,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    color: (f32, f32, f32),
) -> Prop {
    let s_mid = (sa + sb) * 0.5;
    let f = seg.eval(s_mid.clamp(seg.s_start(), seg.s_end()));
    let centre = f.pos
        + f.tangent * (s_mid - s_mid.clamp(seg.s_start(), seg.s_end()))
        + f.right * ((x0 + x1) * 0.5)
        + f.up * ((y0 + y1) * 0.5);
    Prop {
        centre,
        hx: f.right * ((x1 - x0) * 0.5),
        hy: f.up * ((y1 - y0) * 0.5),
        hz: f.tangent * ((sb - sa) * 0.5),
        color,
    }
}

/// A box along the line from `a` to `b` (world points) with the given half thickness.
fn bar(a: DVec3, b: DVec3, along: DVec3, half: f64, color: (f32, f32, f32)) -> Prop {
    let d = b - a;
    let len = d.length().max(1e-6);
    let dir = d / len;
    let n = dir.cross(along).normalize_or_zero();
    let n2 = n.cross(dir).normalize_or_zero();
    Prop {
        centre: (a + b) * 0.5,
        hx: dir * (len * 0.5),
        hy: n2 * half,
        hz: n * half,
        color,
    }
}

fn shade(base: (f32, f32, f32), seg: &Segment, a: u64, b: u64) -> (f32, f32, f32) {
    let j = 1.0 + 0.12 * jitter(seg.id.0, a, b);
    (
        (base.0 * j).clamp(0.0, 1.0),
        (base.1 * j).clamp(0.0, 1.0),
        (base.2 * j).clamp(0.0, 1.0),
    )
}

const TIMBER: (f32, f32, f32) = (0.36, 0.26, 0.16);
const TIMBER_END: (f32, f32, f32) = (0.55, 0.44, 0.30);
const STONE: (f32, f32, f32) = (0.30, 0.28, 0.25);
const STEEL: (f32, f32, f32) = (0.26, 0.26, 0.28);

/// The side obstacles of a chunk (SPEC §7.2, R7): a high one is a timber beam from the wall
/// with a broken inner end and a strut below it; a low one is a rock spur from the wall over
/// the rail side. Each box is drawn once, by the chunk its centre falls in. The boxes contain
/// the hazard's rectangle (what kills) and only ever exceed it outward, into the wall, or by
/// less than the planner's margin.
pub fn obstacle_props(
    seg: &Segment,
    s_lo: f64,
    s_hi: f64,
    ground: &dyn Fn(f64, f64) -> f64,
) -> Vec<Prop> {
    let mut props = Vec::new();
    for (n, hz) in seg.hazards.iter().enumerate() {
        let HazardKind::SideObstacle {
            side,
            inner,
            y_lo,
            y_hi,
            ..
        } = hz.kind
        else {
            continue;
        };
        let sign = side.x_sign();
        let (x_in, x_out) = (sign * inner, sign * OBSTACLE_DRAW_OUTER);
        let (x0, x1) = (x_in.min(x_out), x_in.max(x_out));
        let pieces = ((hz.s1 - hz.s0) / OBSTACLE_PIECE).ceil().max(1.0) as usize;
        let step = (hz.s1 - hz.s0) / pieces as f64;
        let rock = y_lo < OBSTACLE_ROCK_BELOW;
        for k in 0..pieces {
            let sa = hz.s0 + step * k as f64;
            let sb = sa + step;
            let mid = (sa + sb) * 0.5;
            if mid < s_lo || mid >= s_hi {
                continue;
            }
            let key = 700 + n as u64 * 50 + k as u64;
            if rock {
                // A spur of rock from the wall, sitting on the floor (sunk a little under the
                // ground the field finds, R10 fix), a little taller and wider toward the wall
                // so it reads as rock rather than a block.
                let bump = 0.05 * rnd(seg, key, 1).abs();
                let floor = ground(mid, (x0 + x1) * 0.5) - 0.15;
                props.push(frame_box(
                    seg,
                    sa,
                    sb,
                    x0,
                    x1,
                    floor,
                    y_hi + bump,
                    shade(STONE, seg, key, 2),
                ));
                let x_back = sign * (inner + 0.6 + 0.4 * rnd(seg, key, 3).abs());
                props.push(frame_box(
                    seg,
                    sa + 0.1,
                    sb - 0.1,
                    x_back.min(x_out),
                    x_back.max(x_out),
                    floor,
                    y_hi + 0.35 + 0.25 * rnd(seg, key, 4).abs(),
                    shade(STONE, seg, key, 5),
                ));
            } else {
                props.push(frame_box(
                    seg,
                    sa,
                    sb,
                    x0,
                    x1,
                    y_lo,
                    y_hi,
                    shade(TIMBER, seg, key, 2),
                ));
            }
        }
        if !rock {
            let mid = (hz.s0 + hz.s1) * 0.5;
            if mid >= s_lo && mid < s_hi {
                // The broken inner end (splintered: a lighter cap a hair proud of the beam).
                let cap = frame_box(
                    seg,
                    hz.s0 - 0.03,
                    hz.s1 + 0.03,
                    (x_in - sign * 0.14).min(x_in),
                    (x_in - sign * 0.14).max(x_in),
                    y_lo - 0.015,
                    y_hi + 0.015,
                    shade(TIMBER_END, seg, 790 + n as u64, 1),
                );
                let _ = cap; // (drawn as part of the beam below, flush with the rectangle)
                             // A strut from under the beam down to the wall, every few metres.
                let mut s = hz.s0 + 0.8;
                let mut k = 0u64;
                while s < hz.s1 - 0.3 {
                    let f = seg.eval(s);
                    let a = f.pos + f.right * (sign * (inner + 0.55)) + f.up * (y_lo - 0.02);
                    let b = f.pos + f.right * (sign * 4.0) + f.up * (y_lo - 2.0);
                    props.push(bar(
                        a,
                        b,
                        f.tangent,
                        0.07,
                        shade(TIMBER, seg, 795 + n as u64, k),
                    ));
                    s += 3.0;
                    k += 1;
                }
            }
        }
    }
    props
}

/// The buffer stops that close a Trap tail (R7) or a lane of several side by side: two posts on the ties, a head beam across the
/// rails with a steel plate on its face, and two braces back to the floor. Its face is where
/// the cart's front stops (on a Trap `BUFFER_STOP_BACK` before the end of the rails; a lane's
/// rails run on behind it).
pub fn buffer_stop_props(
    seg: &Segment,
    s_lo: f64,
    s_hi: f64,
    ground: &dyn Fn(f64, f64) -> f64,
) -> Vec<Prop> {
    stop_faces(seg, s_lo, s_hi)
        .flat_map(|face| buffer_stop(seg, face, ground))
        .collect()
}

/// Where the faces of a segment's buffer stops are.
fn stop_faces(seg: &Segment, s_lo: f64, s_hi: f64) -> impl Iterator<Item = f64> + '_ {
    let stop = HazardKind::Block {
        kind: BlockKind::BufferStop,
    };
    seg.hazards
        .iter()
        .filter(move |h| h.kind == stop)
        .map(|h| h.s0 + minecart_gen::track::CART_LENGTH * 0.5)
        .filter(move |face| *face >= s_lo && *face < s_hi)
}

/// The buffer stops that close a lane of several side by side: these carry a red lantern. A
/// Trap's has none, it is to be read from the track.
pub fn closed_lane_stops(seg: &Segment, s_lo: f64, s_hi: f64) -> impl Iterator<Item = f64> + '_ {
    stop_faces(seg, s_lo, s_hi).filter(|_| seg.show == Show::Drawn)
}

/// The red lantern's glass: half its width, from and to what height over the rails it stands,
/// and how far behind the stop's face its middle is. The head beam ends at 0.80 m.
pub const LANTERN_HALF: f64 = 0.13;
pub const LANTERN_Y: (f64, f64) = (0.84, 1.20);
pub const LANTERN_BACK: f64 = 0.09;

/// One buffer stop with its face at `face`.
fn buffer_stop(seg: &Segment, face: f64, ground: &dyn Fn(f64, f64) -> f64) -> Vec<Prop> {
    let mut props = Vec::new();
    let floor = ground(face + 0.1, 0.0) - 0.1;
    if seg.show == Show::Drawn {
        // The lantern's foot and lid, in steel, under and over its glass.
        for (k, (half, y0, y1)) in [
            (LANTERN_HALF + 0.02, 0.80, LANTERN_Y.0),
            (LANTERN_HALF + 0.04, LANTERN_Y.1, LANTERN_Y.1 + 0.06),
        ]
        .into_iter()
        .enumerate()
        {
            props.push(frame_box(
                seg,
                face + LANTERN_BACK - half,
                face + LANTERN_BACK + half,
                -half,
                half,
                y0,
                y1,
                shade(STEEL, seg, 806, k as u64),
            ));
        }
    }
    for side in [-1.0f64, 1.0] {
        let (x0, x1) = (side * 0.44, side * 0.60);
        props.push(frame_box(
            seg,
            face,
            face + 0.18,
            x0.min(x1),
            x0.max(x1),
            floor,
            1.0,
            shade(TIMBER, seg, 801, (side > 0.0) as u64 + 5),
        ));
        // Brace from the post top back down to the floor.
        let f_top = seg.eval(face + 0.18);
        let f_foot = seg.eval((face + 1.7).min(seg.s_end()));
        let a = f_top.pos + f_top.right * (side * 0.52) + f_top.up * 0.95;
        let b = f_foot.pos + f_foot.right * (side * 0.52) + f_foot.up * floor;
        props.push(bar(
            a,
            b,
            f_top.right,
            0.07,
            shade(TIMBER, seg, 802, (side > 0.0) as u64 + 5),
        ));
    }
    props.push(frame_box(
        seg,
        face - 0.02,
        face + 0.20,
        -0.68,
        0.68,
        0.45,
        0.80,
        shade(TIMBER, seg, 803, 1),
    ));
    props.push(frame_box(
        seg,
        face - 0.06,
        face - 0.02,
        -0.50,
        0.50,
        0.48,
        0.77,
        shade(STEEL, seg, 804, 1),
    ));
    // A sleeper across the rails at the foot, between the posts.
    props.push(frame_box(
        seg,
        face + 0.02,
        face + 0.16,
        -0.60,
        0.60,
        -0.2,
        0.0,
        shade(TIMBER, seg, 805, 1),
    ));
    props
}

/// Every prop of a chunk: side obstacles and a Trap's buffer stop. `ground(s, x)` is the floor
/// the terrain finds under a point (metres along the level up from the rail plane); the
/// drawer passes the field's probe and the colliders the same, so the two agree.
pub fn chunk_props(
    seg: &Segment,
    s_lo: f64,
    s_hi: f64,
    ground: &dyn Fn(f64, f64) -> f64,
) -> Vec<Prop> {
    let mut props = obstacle_props(seg, s_lo, s_hi, ground);
    props.extend(buffer_stop_props(seg, s_lo, s_hi, ground));
    props
}
