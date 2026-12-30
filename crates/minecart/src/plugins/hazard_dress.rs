//! Hazard dressing shared by the track renderer and the crash colliders (R6, SPEC §7.2 tells):
//! the pit under a full gap, the sag of a Trap's rails and the state of each tie (missing,
//! broken, tilted), the side obstacles and the buffer stop. No loose rocks since 2026-12-18
//! (user: "remove all the square blocks ... from rubble from all obstacles and traps... they
//! don't fit with the world"): a Trap's dead end and its rockfall are closed by the rock
//! itself (`minecart_gen::density::scree_start`). Everything is a deterministic function of the segment,
//! so the drawn geometry and the colliders agree.

use glam::DVec3;
use minecart_gen::bite::{Bite, LEAST_GAP};
use minecart_gen::fallen::Fall;
use minecart_gen::rocks::{Lump, Spec};
use minecart_gen::track::{
    look_of, BlockKind, Boulder, BranchKind, Fallen, HazardKind, Mangled, RailEnd, Segment, Show,
    Side, CART_LENGTH,
};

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
    if let Some((_, z, _)) = rails_end(seg).find(|e| s > e.1 - 2.5) {
        // The last ones knocked about, the very last snapped, and none past the end.
        let dist = z + ENDS_TIED - s;
        return match dist {
            d if d < 0.0 => TieState::Missing,
            d if d < super::track::TIE_SPACING => TieState::Half(if rnd(seg, k, 81) > 0.0 {
                Side::Left
            } else {
                Side::Right
            }),
            d => TieState::Askew {
                yaw: 0.16 * (1.0 - d / 3.5).max(0.0) * rnd(seg, k, 82),
                sink: 0.03,
            },
        };
    }
    for lying in boulders(seg) {
        // Gone under the rock, knocked about beside it, the last one before it snapped.
        let after = if lying.boulder.rails == Mangled::Torn {
            0.3
        } else {
            1.4
        };
        if s < lying.near - 2.1 || s > lying.far + after {
            continue;
        }
        if s > lying.near - 0.1 && s < lying.far + 0.1 {
            return TieState::Missing;
        }
        if s > lying.near - 0.1 - super::track::TIE_SPACING && s < lying.near {
            return TieState::Half(if rnd(seg, k, 81) > 0.0 {
                Side::Left
            } else {
                Side::Right
            });
        }
        let dist = (lying.near - s).max(s - lying.far);
        let close = (1.0 - dist / 2.0).max(0.0);
        return TieState::Askew {
            yaw: 0.14 * close * rnd(seg, k, 82),
            sink: 0.03 * close,
        };
    }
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
                BlockKind::Rockfall | BlockKind::Boulder(_) => Ending::Rockfall,
                BlockKind::RailsEnd(_) | BlockKind::Tnt(_) => Ending::Collapse,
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
pub const OBSTACLE_ROCK_BELOW: f64 = minecart_gen::track::ROCKS_BELOW;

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
const STEEL: (f32, f32, f32) = (0.26, 0.26, 0.28);

/// The high side obstacles of a chunk (SPEC §7.2, R7): a timber beam from the wall
/// with a strut below it. (The low ones are fallen rocks, [`fallen_rocks`].) Each box is drawn
/// once, by the chunk its centre falls in. The boxes contain the hazard's rectangle (what kills) and only ever exceed it outward, into the wall, or by
/// less than the planner's margin.
pub fn obstacle_props(seg: &Segment, s_lo: f64, s_hi: f64) -> Vec<Prop> {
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
        if y_lo < OBSTACLE_ROCK_BELOW {
            // Rocks that fell, of the mine's own stuff: [`fallen_rocks`].
            continue;
        }
        for k in 0..pieces {
            let sa = hz.s0 + step * k as f64;
            let sb = sa + step;
            let mid = (sa + sb) * 0.5;
            if mid < s_lo || mid >= s_hi {
                continue;
            }
            let key = 700 + n as u64 * 50 + k as u64;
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
        // A strut from under the beam down to the wall, every few metres.
        let mid = (hz.s0 + hz.s1) * 0.5;
        if mid < s_lo || mid >= s_hi {
            continue;
        }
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
    let mut props = obstacle_props(seg, s_lo, s_hi);
    props.extend(buffer_stop_props(seg, s_lo, s_hi, ground));
    props
}

// ---- Round `obstacles`: a boulder on both rails, rails bent out of line, rocks on one rail ----

/// A flat face of fallen rock, in the world: its corners, its outward normal, how much
/// lighter or darker than its neighbours it is (−1 to 1), and how far over the ground it is
/// (0 on it, 1 half a metre up and more: the foot of a rock lies in its own shade).
#[derive(Clone, Copy, Debug)]
pub struct RockFace {
    pub p: [DVec3; 3],
    pub normal: DVec3,
    pub tone: f32,
    pub lift: f32,
}

/// A boulder lying on a segment's rails: where the rails leave their line, the rock's near
/// and far face (arc lengths), and the seed of its shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lying {
    pub boulder: Boulder,
    pub from: f64,
    pub near: f64,
    pub far: f64,
    pub seed: u64,
}

/// −1 to 1 from a seed and two numbers.
fn seeded(seed: u64, a: u64, b: u64) -> f64 {
    jitter(seed, a, b) as f64
}

/// The boulders on a segment.
pub fn boulders(seg: &Segment) -> impl Iterator<Item = Lying> + '_ {
    seg.hazards.iter().filter_map(|h| {
        let boulder = h.boulder()?;
        let from = h.s0 + CART_LENGTH * 0.5;
        let near = from + boulder.rails.reach();
        let seed = seg.place_seed(near);
        let long = Spec::boulder(seed, boulder.across(), 1.0).long;
        Some(Lying {
            boulder,
            from,
            near,
            far: near + long,
            seed,
        })
    })
}

/// How far a boulder goes into the floor, metres, and how deep under the rails its lowest
/// point may lie at the most and at the least (it stands in the bed even where the floor
/// under the track is far down).
const BOULDER_SUNK: f64 = 0.3;
const BOULDER_BOTTOM: (f64, f64) = (-1.6, -0.5);

/// A lump set down on a segment: its middle at arc length `s` and `x` to the right, its
/// lowest point `bottom` over the rails. Faces wholly under `floor` are left out.
fn set_down(seg: &Segment, lump: &Lump, s: f64, x: f64, bottom: f64, floor: f64) -> Vec<RockFace> {
    let sc = s.clamp(seg.s_start(), seg.s_end());
    let f = seg.eval(sc);
    let origin = f.pos + f.tangent * (s - sc) + f.right * x + f.up * bottom;
    let world = |q: DVec3| origin + f.right * q.x + f.up * q.y + f.tangent * q.z;
    lump.faces
        .iter()
        .filter(|face| face.p.iter().any(|q| bottom + q.y > floor - 0.05))
        .map(|face| {
            let n = face.normal;
            let mid = (face.p[0].y + face.p[1].y + face.p[2].y) / 3.0 + bottom;
            RockFace {
                p: face.p.map(world),
                normal: f.right * n.x + f.up * n.y + f.tangent * n.z,
                tone: face.tone,
                lift: ((mid - floor) / 0.5).clamp(0.0, 1.0) as f32,
            }
        })
        .collect()
}

/// The faces of the boulders whose middle lies in `s_lo..s_hi`.
pub fn boulder_faces(
    seg: &Segment,
    s_lo: f64,
    s_hi: f64,
    ground: &dyn Fn(f64, f64) -> f64,
) -> Vec<RockFace> {
    let mut faces = Vec::new();
    for lying in boulders(seg) {
        let mid = (lying.near + lying.far) * 0.5;
        if mid < s_lo || mid >= s_hi {
            continue;
        }
        let half = lying.boulder.across() * 0.5;
        let floor = [-half, 0.0, half]
            .iter()
            .map(|x| ground(mid, *x))
            .fold(f64::INFINITY, f64::min);
        let bottom = (floor - BOULDER_SUNK).clamp(BOULDER_BOTTOM.0, BOULDER_BOTTOM.1);
        let spec = Spec {
            tall: lying.boulder.high() - bottom,
            ..Spec::boulder(lying.seed, lying.boulder.across(), 1.0)
        };
        faces.extend(set_down(
            seg,
            &spec.kept_lump(),
            mid,
            0.0,
            bottom,
            floor.max(bottom),
        ));
    }
    faces
}

/// A length of rail bent out of its line: the middle of its head's top along it, each point
/// as metres to the right of the track's middle, metres up from the rails, and arc length.
#[derive(Clone, Debug, PartialEq)]
pub struct Bent {
    pub line: Vec<DVec3>,
    /// Whether its last point is a torn end (rusty); else it runs into the ground or the rock.
    pub torn: bool,
    /// For the shade of its steel.
    pub key: u64,
}

/// A line drawn on from a point, in the track's own coordinates (right, up, along).
struct Pen {
    pts: Vec<DVec3>,
    heading: DVec3,
}

impl Pen {
    fn at(x: f64, y: f64, s: f64, forward: bool) -> Pen {
        Pen {
            pts: vec![DVec3::new(x, y, s)],
            heading: DVec3::Z * if forward { 1.0 } else { -1.0 },
        }
    }

    /// The axis a turn about which, by a positive angle, takes the heading downward.
    fn down(&self) -> DVec3 {
        DVec3::Y
            .cross(DVec3::new(self.heading.x, 0.0, self.heading.z))
            .normalize_or_zero()
    }

    /// An arc of `deg` degrees about `axis` with this radius, in `n` straight pieces.
    fn arc(&mut self, axis: DVec3, radius: f64, deg: f64, n: usize) -> &mut Pen {
        let step = deg.abs().to_radians() * radius / n as f64;
        let turn = glam::DQuat::from_axis_angle(axis, deg.to_radians() / n as f64);
        let mut p = *self.pts.last().unwrap();
        for _ in 0..n {
            self.heading = (turn * self.heading).normalize();
            p += self.heading * step;
            self.pts.push(p);
        }
        self
    }

    /// Down by `deg` (up if negative).
    fn dip(&mut self, radius: f64, deg: f64, n: usize) -> &mut Pen {
        let axis = self.down();
        self.arc(axis, radius, deg, n)
    }

    /// To the right by `deg` (left if negative), flat.
    fn swing(&mut self, radius: f64, deg: f64, n: usize) -> &mut Pen {
        self.arc(DVec3::Y, radius, deg, n)
    }

    fn on(&mut self, len: f64) -> &mut Pen {
        let p = *self.pts.last().unwrap() + self.heading * len;
        self.pts.push(p);
        self
    }

    fn done(&mut self, torn: bool, key: u64) -> Bent {
        Bent {
            line: std::mem::take(&mut self.pts),
            torn,
            key,
        }
    }
}

/// What a boulder did to the rail on `side` (−1 left, +1 right): the stretch where the rail
/// is out of its line, and the bent lengths that lie there instead (the sketches the user
/// picked from, `scripts/obstacle-sketch.py`, `boulder_track`).
fn boulder_rail(lying: &Lying, side: f64) -> ((f64, f64), Vec<Bent>) {
    let (za, zc) = (lying.near, lying.far);
    let x = side * super::track::GAUGE_HALF;
    let si = (side > 0.0) as u64;
    let j = seeded(lying.seed, 60, si);
    // Which rail got the worse of it is the seed's.
    let first = (seeded(lying.seed, 61, 0) > 0.0) == (side < 0.0);
    let key = lying.seed ^ si;
    match lying.boulder.rails {
        Mangled::Pressed => {
            // Driven down into the bed, both ways out from under the rock.
            let bent = [(za - 1.1, true), (zc + 1.1, false)]
                .into_iter()
                .map(|(s, forward)| {
                    Pen::at(x, 0.0, s, forward)
                        .dip(3.0, 9.0 + 2.0 * j, 6)
                        .on(1.3)
                        .done(false, key)
                })
                .collect();
            ((za - 1.1, zc + 1.1), bent)
        }
        Mangled::Snapped => {
            // Broken short of the rock, the ends sprung up and a little outward.
            let near = za - if first { 0.45 } else { 0.95 } - 0.2 * j.abs();
            let before = Pen::at(x, 0.0, near - 1.5, true)
                .dip(1.5, -(22.0 + 8.0 * j), 4)
                .swing(1.2, side * (14.0 + 6.0 * j), 3)
                .dip(0.9, -(20.0 - 6.0 * j), 4)
                .done(true, key);
            let far = zc + if first { 0.7 } else { 0.4 };
            let after = Pen::at(x, 0.0, far + 1.2, false)
                .dip(1.6, -(18.0 - 6.0 * j), 4)
                .swing(1.0, -side * 10.0, 2)
                .done(true, key + 2);
            ((near - 1.5, far + 1.2), vec![before, after])
        }
        Mangled::Torn if first => {
            // Ripped off its ties and thrown aside.
            let bent = Pen::at(x, 0.0, za - 3.6, true)
                .swing(4.0, side * 20.0, 5)
                .dip(6.0, 5.0, 3)
                .on(1.6)
                .done(true, key);
            ((za - 3.6, zc + 0.5), vec![bent])
        }
        Mangled::Torn => {
            // Humped up, and down under the rock.
            let bent = Pen::at(x, 0.0, za - 2.4, true)
                .dip(2.4, -15.0, 4)
                .dip(0.9, 42.0, 6)
                .on(1.5)
                .done(false, key);
            ((za - 2.4, zc + 0.5), vec![bent])
        }
    }
}

/// Metres of ties past where rails that just end leave their line.
const ENDS_TIED: f64 = 0.9;

/// Where a segment's rails just end: how they look, where they leave their line, and a seed.
fn rails_end(seg: &Segment) -> impl Iterator<Item = (Mangled, f64, u64)> + '_ {
    seg.hazards.iter().filter_map(|h| {
        let z = h.s0 + CART_LENGTH * 0.5;
        Some((h.rails_end()?, z, seg.place_seed(z)))
    })
}

/// The last of the rail on `side` where the rails just end: the bends of [`boulder_rail`], with no
/// rock behind them.
fn last_rail(mangled: Mangled, z: f64, seed: u64, side: f64) -> Bent {
    let x = side * super::track::GAUGE_HALF;
    let si = (side > 0.0) as u64;
    let j = seeded(seed, 60, si);
    let first = (seeded(seed, 61, 0) > 0.0) == (side < 0.0);
    let mut pen = Pen::at(x, 0.0, z, true);
    match mangled {
        // Both hang down.
        Mangled::Pressed => pen
            .dip(3.0, 16.0 + 6.0 * j, 6)
            .on(if first { 1.3 } else { 0.6 }),
        // One is thrown aside.
        Mangled::Torn if first => pen.swing(4.0, side * 20.0, 5).dip(6.0, 5.0, 3).on(1.6),
        // Sprung up and a little outward.
        _ => pen
            .on(if first { 0.7 } else { 0.1 })
            .dip(1.5, -(22.0 + 8.0 * j), 4)
            .swing(1.2, side * (14.0 + 6.0 * j), 3)
            .dip(0.9, -(20.0 - 6.0 * j), 4),
    }
    .done(true, seed ^ si)
}

/// Where a boulder has taken the rail on `side` out of its line, or it just ends.
pub fn rail_cuts(seg: &Segment, side: f64) -> Vec<(f64, f64)> {
    let ends = rails_end(seg).map(|(_, z, _)| (z, f64::INFINITY));
    (boulders(seg).map(|l| boulder_rail(&l, side).0))
        .chain(ends)
        .collect()
}

/// The bent lengths of rail on `side` that begin in `s_lo..s_hi`: under and before a
/// boulder, and at both ends of a missing rail, where they lie inside the gap (the rail is
/// true up to the gap, so the wheels that ride it are carried right to its end). Under those
/// in `bites` there is timber and no gravel bed for a broken length to lie on.
pub fn bent_rails(seg: &Segment, side: f64, s_lo: f64, s_hi: f64, bites: &[Bite]) -> Vec<Bent> {
    let mut out: Vec<Bent> = boulders(seg)
        .flat_map(|l| boulder_rail(&l, side).1)
        .chain(rails_end(seg).map(|(m, z, seed)| last_rail(m, z, seed, side)))
        .collect();
    let x = side * super::track::GAUGE_HALF;
    for hz in &seg.hazards {
        let HazardKind::OneSidedGap { side: gs } = hz.kind else {
            continue;
        };
        if (gs == Side::Left) != (side < 0.0) || hz.s1 - hz.s0 < LEAST_GAP {
            continue;
        }
        let key = seg.place_seed(hz.s0);
        let ends = [(hz.s0, true, 1.0), (hz.s1, false, -1.0)];
        match hz.rail_end(key) {
            RailEnd::Curled => {
                // Curled off to the outside and a little down, flat.
                for (s, forward, sgn) in ends {
                    out.push(
                        Pen::at(x, 0.0, s, forward)
                            .swing(1.4, sgn * side * 58.0, 7)
                            .dip(2.0, 9.0, 2)
                            .on(0.25)
                            .done(true, key + forward as u64),
                    );
                }
            }
            RailEnd::Broken => {
                // Snapped off: a short kinked stub at each end, and the broken length lying
                // beside the track.
                for (s, forward, sgn) in ends {
                    out.push(
                        Pen::at(x, 0.0, s, forward)
                            .swing(0.7, sgn * side * 26.0, 3)
                            .dip(0.8, 14.0, 2)
                            .done(true, key + forward as u64),
                    );
                }
                let on_timber = bites.iter().any(|b| b.s0 == hz.s0);
                if !on_timber && hz.s1 - hz.s0 > 5.6 {
                    let y = -0.07;
                    out.push(Bent {
                        line: vec![
                            DVec3::new(side * 0.98, y, hz.s0 + 1.6),
                            DVec3::new(side * 0.80, y, hz.s0 + 3.0),
                            DVec3::new(side * 0.84, y, hz.s0 + 4.6),
                        ],
                        torn: true,
                        key: key + 3,
                    });
                }
            }
        }
    }
    out.retain(|b| b.line[0].z >= s_lo && b.line[0].z < s_hi);
    out
}

/// The story of the rocks that fell at a low side obstacle ([`Fallen`]): the hazard's own
/// look, or one by the place.
pub fn fallen(seg: &Segment, hz: &minecart_gen::track::Hazard) -> Fallen {
    match look_of(hz.look, 3, seg.place_seed(hz.s0), hz.s0) {
        0 => Fallen::Slide,
        1 => Fallen::Loose,
        _ => Fallen::Slab,
    }
}

/// The falls of rock on one rail of a segment.
pub fn falls(seg: &Segment) -> impl Iterator<Item = Fall> + '_ {
    let low = seg.hazards.iter().filter(|h| h.is_fallen_rocks());
    low.filter_map(|hz| {
        let HazardKind::SideObstacle {
            side, inner, y_hi, ..
        } = hz.kind
        else {
            return None;
        };
        Some(Fall {
            kind: fallen(seg, hz),
            seed: seg.place_seed(hz.s0),
            s0: hz.s0,
            s1: hz.s1,
            side: side.x_sign(),
            inner,
            y_hi,
        })
    })
}

/// The faces of the rocks that fell on one rail (every low side obstacle of the segment),
/// each rock drawn by the chunk its middle lies in.
pub fn fallen_rocks(
    seg: &Segment,
    s_lo: f64,
    s_hi: f64,
    ground: &dyn Fn(f64, f64) -> f64,
) -> Vec<RockFace> {
    let mut faces = Vec::new();
    for fall in falls(seg) {
        for rock in fall.rocks() {
            if rock.s >= s_lo && rock.s < s_hi {
                let r = rock.set_down(&fall, ground);
                faces.extend(set_down(seg, &r.lump, r.s, r.x, r.bottom, r.floor));
            }
        }
    }
    faces
}

/// All fallen rock of a chunk: the boulders and what fell on one rail.
pub fn rock_faces(
    seg: &Segment,
    s_lo: f64,
    s_hi: f64,
    ground: &dyn Fn(f64, f64) -> f64,
) -> Vec<RockFace> {
    let mut faces = boulder_faces(seg, s_lo, s_hi, ground);
    faces.extend(fallen_rocks(seg, s_lo, s_hi, ground));
    faces
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecart_gen::track::{
        cart_polygons, polygons_overlap, Hazard, PlanParams, Planner, Track, CART_LENGTH,
        OBSTACLE_PHI_SLACK,
    };
    use minecart_gen::yard::lanes::APART;

    /// The floor beside the rails, everywhere.
    const FLOOR: f64 = -0.6;
    /// The game's rolls, degrees: at a missing rail, over something on one side, and the most
    /// a rider wobbles past that.
    const GAP_ROLL: f64 = 15.0;
    const DODGE_ROLL: f64 = 25.0;

    /// Pieces of track of several mines, their own hazards taken off.
    fn pieces() -> Vec<Segment> {
        let mut out = Vec::new();
        for seed in 1..=6 {
            let mut track = Track::new();
            let mut planner = Planner::new(seed, PlanParams::default());
            planner.maintain(&mut track, 1.0);
            planner.extend_ahead(&mut track, 600.0);
            for seg in track.segments().filter(|g| g.s_end() - g.s_start() > 24.0) {
                let mut seg = seg.clone();
                seg.hazards.clear();
                out.push(seg);
            }
        }
        assert!(out.len() >= 20, "{} pieces", out.len());
        out
    }

    fn hazard(kind: HazardKind, s0: f64, s1: f64, look: u8) -> Hazard {
        Hazard {
            kind,
            s0,
            s1,
            tell_s: s0,
            see_from_s: s0,
            t_react: 0.0,
            v_hi: 0.0,
            look,
        }
    }

    type Shape = Vec<(f64, f64)>;

    /// The cart with the wheels on `side` lifted by `deg`, on a track `x` to the right.
    fn cart(side: f64, deg: f64, x: f64) -> Vec<Shape> {
        cart_polygons(
            -side * deg.to_radians(),
            -side * crate::plugins::track::GAUGE_HALF,
        )
        .into_iter()
        .map(|p| p.into_iter().map(|(a, b)| (a + x, b)).collect())
        .collect()
    }

    fn rolls(side: f64, from: f64, x: f64) -> Vec<Vec<Shape>> {
        (0..=6)
            .map(|k| {
                let slack = OBSTACLE_PHI_SLACK.to_degrees();
                cart(side, from + slack * k as f64 / 6.0, x)
            })
            .collect()
    }

    /// A face in the section at its place, and from where to where it lies along the track.
    fn section(seg: &Segment, near: f64, face: &RockFace) -> (Shape, (f64, f64)) {
        let at = face.p.map(|p| {
            let mut s = near;
            for _ in 0..5 {
                let f = seg.eval(s);
                s += (p - f.pos).dot(f.tangent);
            }
            let f = seg.eval(s);
            ((p - f.pos).dot(f.right), (p - f.pos).dot(f.up), s)
        });
        let s = at.map(|p| p.2);
        (
            at.iter().map(|p| (p.0, p.1)).collect(),
            (
                s.iter().copied().fold(f64::INFINITY, f64::min),
                s.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            ),
        )
    }

    fn hits(cart: &[Shape], shape: &[(f64, f64)]) -> bool {
        cart.iter().any(|p| polygons_overlap(p, shape))
    }

    /// Rocks that fell on one rail: whoever lifts those wheels passes over every face that is
    /// drawn, at any roll a rider may hold; for whoever does not there is rock in the way all
    /// along, with no bare stretch as long as the cart; and nothing of them is in the way of a
    /// cart that is not there yet.
    #[test]
    fn fallen_rocks_are_passed_on_two_wheels_and_met_on_four() {
        let phi = DODGE_ROLL.to_radians();
        let mut worst = [0.0f64; 3];
        for (n, piece) in pieces().into_iter().enumerate() {
            for look in 1..=3u8 {
                let side = if (n + look as usize).is_multiple_of(2) {
                    Side::Left
                } else {
                    Side::Right
                };
                let sign = side.x_sign();
                let inner = minecart_gen::track::obstacle_inner(
                    sign,
                    crate::plugins::track::GAUGE_HALF,
                    phi,
                    OBSTACLE_PHI_SLACK,
                    0.0,
                    0.28,
                    0.1,
                    0.15,
                )
                .unwrap();
                let mut seg = piece.clone();
                let s0 = seg.s_start() + 8.0;
                let (s0, s1) = (s0, s0 + 6.0);
                let kind = HazardKind::SideObstacle {
                    side,
                    inner,
                    y_lo: 0.0,
                    y_hi: 0.28,
                    phi,
                };
                seg.hazards = vec![hazard(kind, s0, s1, look)];
                assert!(seg.hazards[0].is_fallen_rocks());
                let faces = fallen_rocks(&seg, f64::NEG_INFINITY, f64::INFINITY, &|_, _| FLOOR);
                assert!(faces.len() > 50);
                let (rest, up) = (cart(sign, 0.0, 0.0), rolls(sign, DODGE_ROLL, 0.0));
                let mut met = Vec::new();
                for face in &faces {
                    let (shape, (lo, hi)) = section(&seg, (s0 + s1) * 0.5, face);
                    for c in &up {
                        assert!(!hits(c, &shape), "piece {n}, look {look}: {shape:?}");
                    }
                    if hits(&rest, &shape) {
                        assert!(
                            lo > s0 - CART_LENGTH * 0.5 && hi < s1 + CART_LENGTH * 0.5,
                            "piece {n}, look {look}: {lo:.2} to {hi:.2} of {s0:.2} to {s1:.2}"
                        );
                        met.push((lo - s0, hi - s0));
                    }
                }
                // The longest stretch with nothing in the way of a cart on four wheels.
                met.sort_by(|a, b| a.0.total_cmp(&b.0));
                let (mut to, mut bare) = (0.0f64, 0.0f64);
                for (lo, hi) in met.into_iter().chain([(s1 - s0, s1 - s0)]) {
                    bare = bare.max(lo - to);
                    to = to.max(hi);
                }
                worst[look as usize - 1] = worst[look as usize - 1].max(bare);
            }
        }
        println!("nothing in the way for at most {worst:.2?} m (slide, loose, slab)");
        assert!(worst.iter().all(|b| *b < CART_LENGTH), "{worst:.2?}");
    }

    /// The steel of a missing rail's two ends is out of the way of the lifted wheels from the
    /// least roll the gap asks for, it goes off to the outside (the user picked it so), and
    /// the kept rail's side is untouched.
    #[test]
    fn bent_rail_ends_are_clear_of_the_lifted_wheels() {
        // (What this looks for can be found: steel that stands up where the rail was is met.)
        let rail = crate::plugins::track::GAUGE_HALF;
        let up = [(0.41, 0.0), (0.49, 0.0), (0.49, 0.3), (0.41, 0.3)];
        assert!(rolls(1.0, GAP_ROLL, 0.0).iter().any(|c| hits(c, &up)));
        let mut faults = [(0, 0); 2];
        for (n, mut seg) in pieces().into_iter().enumerate() {
            for (ends, faults) in [RailEnd::Curled, RailEnd::Broken]
                .into_iter()
                .zip(&mut faults)
            {
                let sign = if n % 2 == 0 { -1.0 } else { 1.0 };
                let side = if n % 2 == 0 { Side::Left } else { Side::Right };
                let s0 = seg.s_start() + 6.0;
                let look = Hazard::gap_look(Some(ends), None);
                seg.hazards = vec![hazard(HazardKind::OneSidedGap { side }, s0, s0 + 9.0, look)];
                let bent = bent_rails(&seg, sign, f64::NEG_INFINITY, f64::INFINITY, &[]);
                assert!(bent.len() >= 2);
                assert!(bent_rails(&seg, -sign, f64::NEG_INFINITY, f64::INFINITY, &[]).is_empty());
                for b in &bent {
                    for p in &b.line {
                        assert!(p.z > s0 - 1e-6 && p.z < s0 + 9.0 + 1e-6);
                        let steel = [(-0.04, -0.12), (0.04, -0.12), (0.04, 0.0), (-0.04, 0.0)]
                            .map(|(x, y)| (p.x + x, p.y + y));
                        let met = rolls(sign, GAP_ROLL, 0.0).iter().any(|c| hits(c, &steel));
                        faults.0 += met as usize;
                        faults.1 += (p.x * sign < rail - 0.01) as usize;
                    }
                }
            }
        }
        println!("in the wheels' way, on the inside (curled, broken): {faults:?}");
        assert_eq!(faults, [(0, 0); 2]);
    }

    /// Where a mine leaves the look open, the place chooses it: every look comes up, and a look
    /// does not change with the number of the piece of track.
    #[test]
    fn the_place_chooses_the_look() {
        let mut seen = std::collections::HashSet::new();
        for mut seg in pieces() {
            let s0 = seg.s_start() + 6.0;
            let gap = HazardKind::OneSidedGap { side: Side::Left };
            let rocks = HazardKind::SideObstacle {
                side: Side::Right,
                inner: 0.3,
                y_lo: 0.0,
                y_hi: 0.28,
                phi: DODGE_ROLL.to_radians(),
            };
            seg.hazards = vec![
                hazard(gap, s0, s0 + 8.0, 0),
                hazard(rocks, s0 + 9.0, s0 + 14.0, 0),
            ];
            let looks = |seg: &Segment| {
                let place = seg.place_seed(s0);
                [
                    format!("{:?}", seg.hazards[0].rail_end(place)),
                    format!("{:?}", seg.hazards[0].damage(place)),
                    format!("{:?}", fallen(seg, &seg.hazards[1])),
                ]
            };
            let here = looks(&seg);
            let steel =
                |seg: &Segment| bent_rails(seg, -1.0, f64::NEG_INFINITY, f64::INFINITY, &[]);
            let before = steel(&seg);
            seg.id.0 += 1000;
            assert_eq!(here, looks(&seg));
            assert_eq!(before, steel(&seg));
            seen.extend(here);
        }
        // Two rail ends, three damages, three stories of fallen rock.
        assert_eq!(seen.len(), 8, "{seen:?}");
    }

    /// A boulder and the rails it mangled leave the next lane free, for a cart that rides
    /// there on four wheels and for one that leans toward the boulder as far as it can.
    #[test]
    fn a_boulder_leaves_the_next_lane_free() {
        for (n, mut seg) in pieces().into_iter().enumerate() {
            for across_cm in [Boulder::SMALL, Boulder::BIG] {
                let rails = Mangled::ALL[n % 3];
                let boulder = Boulder { across_cm, rails };
                let s0 = seg.s_start() + 6.0;
                let kind = HazardKind::Block {
                    kind: minecart_gen::track::BlockKind::Boulder(boulder),
                };
                seg.hazards = vec![hazard(kind, s0, s0 + 1.0, 0)];
                let lying: Vec<Lying> = boulders(&seg).collect();
                assert_eq!(lying.len(), 1);
                let mid = (lying[0].near + lying[0].far) * 0.5;
                let faces = boulder_faces(&seg, f64::NEG_INFINITY, f64::INFINITY, &|_, _| FLOOR);
                assert!(!faces.is_empty());
                let mut shapes: Vec<Shape> =
                    faces.iter().map(|f| section(&seg, mid, f).0).collect();
                for side in [-1.0, 1.0] {
                    for b in bent_rails(&seg, side, f64::NEG_INFINITY, f64::INFINITY, &[]) {
                        shapes.extend(b.line.iter().map(|p| {
                            [(-0.04, -0.12), (0.04, -0.12), (0.04, 0.0), (-0.04, 0.0)]
                                .map(|(x, y)| (p.x + x, p.y + y))
                                .to_vec()
                        }));
                    }
                }
                for lane in [-1.0, 1.0] {
                    // (A lane to the left leans right: its left wheels are up.)
                    let mut carts = rolls(lane, DODGE_ROLL, lane * APART);
                    carts.push(cart(lane, 0.0, lane * APART));
                    for c in &carts {
                        for shape in &shapes {
                            assert!(!hits(c, shape), "piece {n}, {boulder:?}: {shape:?}");
                        }
                    }
                }
            }
        }
    }
}
