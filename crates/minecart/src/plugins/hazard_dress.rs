//! Hazard dressing shared by the track renderer and the crash colliders (R6, SPEC §7.2 tells):
//! the pit under a full gap, the rubble pile that closes a Trap's dead end, the rocks strewn
//! along a Trap branch and beside a one-sided gap, the sag of a Trap's rails and the state of
//! each tie (missing, broken, tilted). Everything is a deterministic function of the segment,
//! so the drawn geometry and the colliders agree.

use glam::DVec3;
use minecart_gen::track::{BlockKind, BranchKind, HazardKind, Segment, Side, SECTION_HALF_WIDTH};

use super::meshes::jitter;
/// The ground the dressing sits on, metres below the rail plane: the voxel floor
/// (`DensityParams::default().floor`, −0.6 since R10; the greybox tube's −1.2 m floor only
/// stands in when the terrain is off, and rocks placed for it sat buried in the rock floor).
pub const DRESS_FLOOR: f64 = -0.6;

/// The pit under a full gap and the rubble pile's place past a dead end live in the gen crate
/// since R8, so the voxel floor and the drawn tube agree.
pub use minecart_gen::density::{PILE_DEPTH, PILE_OFFSET};
/// Spacing of the loose rocks along a Trap branch, metres.
const TRAP_ROCK_SPACING: f64 = 4.0;
/// Loose rocks keep their nearest corner this far from the track centre line: outside the
/// rails and the cart's overhang (the tub is 0.5 m to the side, the ties 0.65 m).
const GAUGE_CLEAR: f64 = 0.8;

/// Depth of the pit under the tube floor at arc length `s` (zero outside full gaps).
pub fn pit_depth(seg: &Segment, s: f64) -> f64 {
    minecart_gen::density::gap_pit_depth(seg, s)
}

pub fn is_trap(seg: &Segment) -> bool {
    seg.info.kind == BranchKind::Trap
}

/// A rock in the track frame at arc length `s`: lateral offset `x` (+ right), height `y` of its
/// centre above the rail plane, half extents (`half.z` along the track), yaw about up.
#[derive(Clone, Copy, Debug)]
pub struct Rock {
    pub s: f64,
    pub x: f64,
    pub y: f64,
    pub half: DVec3,
    pub yaw: f64,
    /// Brightness jitter in `[-1, 1]`.
    pub shade: f32,
    /// Sits on the floor (`y` was measured from `DRESS_FLOOR`): the drawer and the colliders
    /// drop it to the ground the terrain field finds there (R10 fix, user's note 5,
    /// 2026-12-17: "floating bricks behind me").
    pub grounded: bool,
}

fn rnd(seg: &Segment, a: u64, b: u64) -> f64 {
    jitter(seg.id.0, a, b) as f64
}

/// The rubble pile that closes a dead end: rows of boulders across the tube, stacked from the
/// floor to well above the rails, starting `PILE_OFFSET` past the last rail. Positions use `s`
/// past the segment's end (the caller extrapolates along the end tangent).
pub fn dead_end_pile(seg: &Segment) -> Vec<Rock> {
    if ending(seg) != Some(Ending::Collapse) && ending(seg) != Some(Ending::Rockfall) {
        return Vec::new();
    }
    let mut rocks = Vec::new();
    let s_end = seg.s_end();
    let mut k = 0u64;
    // Four layers; each layer sits a little further back and is a little narrower.
    for layer in 0..4 {
        let y0 = DRESS_FLOOR + 0.35 + 0.62 * layer as f64;
        let width = 3.1 - 0.45 * layer as f64;
        let n = 7 - layer;
        for i in 0..n {
            k += 1;
            let t = (i as f64 + 0.5) / n as f64;
            let x = -width + 2.0 * width * t + 0.25 * rnd(seg, 300 + k, 1);
            let size = 0.42 + 0.2 * rnd(seg, 300 + k, 2).abs() - 0.04 * layer as f64;
            rocks.push(Rock {
                s: s_end + PILE_OFFSET + 0.9 * layer as f64 + 0.5 * rnd(seg, 300 + k, 3).abs(),
                x,
                y: y0 + 0.12 * rnd(seg, 300 + k, 4),
                half: DVec3::new(
                    size * (1.0 + 0.3 * rnd(seg, 300 + k, 5)),
                    size * (0.8 + 0.25 * rnd(seg, 300 + k, 6)),
                    size * (1.0 + 0.3 * rnd(seg, 300 + k, 7)),
                ),
                yaw: 0.7 * rnd(seg, 300 + k, 8),
                shade: rnd(seg, 300 + k, 9) as f32,
                grounded: true,
            });
        }
    }
    // A few boulders spilled forward onto the last metres of track.
    for i in 0..4u64 {
        k += 1;
        rocks.push(Rock {
            s: s_end - 0.6 - 2.2 * i as f64 * (0.6 + 0.4 * rnd(seg, 300 + k, 1).abs()),
            x: 1.4 * rnd(seg, 300 + k, 2),
            y: DRESS_FLOOR + 0.25 + 0.6 * (i == 0) as u8 as f64,
            half: DVec3::splat(0.22 + 0.14 * rnd(seg, 300 + k, 3).abs()),
            yaw: rnd(seg, 300 + k, 4),
            shade: rnd(seg, 300 + k, 5) as f32,
            grounded: true,
        });
    }
    rocks
}

/// Loose rocks on the floor along a Trap branch (the collapse spreading back from the end),
/// within `[s_lo, s_hi]`.
pub fn trap_rubble(seg: &Segment, s_lo: f64, s_hi: f64) -> Vec<Rock> {
    if !is_trap(seg) {
        return Vec::new();
    }
    let mut rocks = Vec::new();
    let mut k = (s_lo / TRAP_ROCK_SPACING).ceil() as i64;
    while (k as f64) * TRAP_ROCK_SPACING < s_hi {
        let kk = k as u64;
        k += 1;
        let s = kk as f64 * TRAP_ROCK_SPACING + 2.0 * rnd(seg, kk, 60);
        if s < seg.s_start() || s > seg.s_end() {
            continue;
        }
        // Beside the rails or between them; dense right past the frog (the tell the player
        // reads from the trunk) and again toward the end.
        let dead_end = seg
            .hazards
            .iter()
            .find(|h| h.kind == HazardKind::DeadEnd)
            .map(|h| h.s0)
            .unwrap_or(seg.s_start());
        let along = ((s - seg.s_start()) / (seg.len().max(1.0))).clamp(0.0, 1.0);
        let near_frog = s - dead_end < 30.0;
        if !near_frog && rnd(seg, kk, 61) > 0.3 + 0.5 * along {
            continue;
        }
        // Never where the cart passes: a rock the cart rolls through breaks the illusion more
        // than a rock beside the rails sells it (user, R6). R7's center blocks collide.
        let side = if rnd(seg, kk, 62) > 0.0 { 1.0 } else { -1.0 };
        let size = 0.14
            + 0.22 * rnd(seg, kk, 64).abs() * (0.6 + along)
            + if near_frog { 0.22 } else { 0.0 };
        let x = side * (GAUGE_CLEAR + size * 1.7 + 1.6 * rnd(seg, kk, 63).abs());
        let y = DRESS_FLOOR + size * 0.8;
        rocks.push(Rock {
            s,
            x,
            y,
            half: DVec3::new(size, size * 0.8, size * (1.0 + 0.4 * rnd(seg, kk, 65))),
            yaw: rnd(seg, kk, 66),
            shade: rnd(seg, kk, 67) as f32,
            grounded: true,
        });
    }
    rocks
}

/// Debris beside a one-sided gap: a few broken ties and stones on the missing rail's side
/// around its start, within `[s_lo, s_hi]`.
pub fn gap_debris(seg: &Segment, s_lo: f64, s_hi: f64) -> Vec<Rock> {
    let mut rocks = Vec::new();
    for (n, hz) in seg.hazards.iter().enumerate() {
        let HazardKind::OneSidedGap { side } = hz.kind else {
            continue;
        };
        let sign = -side.sign(); // Side::Left is −right
        for i in 0..5u64 {
            let key = 500 + n as u64 * 10 + i;
            let s = hz.s0 - 2.0 + (hz.s1 - hz.s0 + 4.0) * (0.1 + 0.8 * rnd(seg, key, 1).abs());
            if s < s_lo || s >= s_hi {
                continue;
            }
            let size = 0.12 + 0.12 * rnd(seg, key, 2).abs();
            rocks.push(Rock {
                s,
                x: sign * (GAUGE_CLEAR + size * 1.7 + 1.2 * rnd(seg, key, 3).abs()),
                y: DRESS_FLOOR + size * 0.7,
                half: DVec3::new(size, size * 0.6, size * 1.6),
                yaw: 1.2 * rnd(seg, key, 4),
                shade: rnd(seg, key, 5) as f32,
                grounded: true,
            });
        }
    }
    rocks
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
/// off into the rubble (R6), a buffer stop where they end, or boulders across them.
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

/// Where the dark wall closes the tunnel past the end of the rails: just behind a buffer stop,
/// behind the rubble pile otherwise.
pub fn wall_s(seg: &Segment) -> f64 {
    match ending(seg) {
        Some(Ending::BufferStop) => 2.5,
        _ => PILE_OFFSET + PILE_DEPTH + 1.0,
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

/// The buffer stop that closes a Trap tail (R7): two posts on the ties, a head beam across the
/// rails with a steel plate on its face, and two braces back to the floor. Its face is where
/// the cart's front stops (`BUFFER_STOP_BACK` before the end of the rails).
pub fn buffer_stop_props(
    seg: &Segment,
    s_lo: f64,
    s_hi: f64,
    ground: &dyn Fn(f64, f64) -> f64,
) -> Vec<Prop> {
    if ending(seg) != Some(Ending::BufferStop) {
        return Vec::new();
    }
    let face = seg.s_end() - minecart_gen::track::BUFFER_STOP_BACK;
    if face < s_lo || face >= s_hi {
        return Vec::new();
    }
    let mut props = Vec::new();
    let floor = ground(face + 0.1, 0.0) - 0.1;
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

/// The boulders of a Trap's rockfall ending (R7): across the rails from the block's face
/// (where the cart's front stops) back to the collapsed end, heaped higher toward it.
pub fn rockfall_rocks(seg: &Segment, s_lo: f64, s_hi: f64) -> Vec<Rock> {
    if ending(seg) != Some(Ending::Rockfall) {
        return Vec::new();
    }
    let Some(block) = seg
        .hazards
        .iter()
        .find(|h| matches!(h.kind, HazardKind::Block { .. }))
    else {
        return Vec::new();
    };
    let face = block.s0 + minecart_gen::track::CART_LENGTH * 0.5;
    let mut rocks = Vec::new();
    let mut k = 0u64;
    let mut s = face;
    while s < seg.s_end() + 0.5 {
        k += 1;
        let along = ((s - face) / (seg.s_end() - face).max(1.0)).clamp(0.0, 1.0);
        let size = 0.36 + 0.22 * rnd(seg, 900 + k, 1).abs() + 0.15 * along;
        let s_rock = s + size;
        if s_rock >= s_lo && s_rock < s_hi {
            rocks.push(Rock {
                s: s_rock,
                x: 0.55 * rnd(seg, 900 + k, 2),
                y: size * 0.75 - 0.08,
                half: DVec3::new(size * (1.0 + 0.25 * rnd(seg, 900 + k, 3)), size * 0.8, size),
                yaw: rnd(seg, 900 + k, 4),
                shade: rnd(seg, 900 + k, 5) as f32,
                grounded: false,
            });
            // A smaller stone on top every other boulder.
            if k.is_multiple_of(2) {
                let small = 0.18 + 0.1 * rnd(seg, 900 + k, 6).abs();
                rocks.push(Rock {
                    s: s_rock + 0.2 * rnd(seg, 900 + k, 7),
                    x: 0.4 * rnd(seg, 900 + k, 8),
                    y: size * 1.5 + small * 0.6,
                    half: DVec3::splat(small),
                    yaw: rnd(seg, 900 + k, 9),
                    shade: rnd(seg, 900 + k, 10) as f32,
                    grounded: false,
                });
            }
        }
        s += size * 1.7 + 0.1;
    }
    // Nothing of the rockfall reaches the cart's section before the block: the first boulder
    // starts at the face.
    debug_assert!(rocks
        .iter()
        .all(|r| r.s - r.half.z >= face - 1e-6 || r.y > SECTION_HALF_WIDTH * 2.0));
    rocks
}
