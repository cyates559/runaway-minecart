//! Hazard dressing shared by the track renderer and the crash colliders (R6, SPEC §7.2 tells):
//! the pit under a full gap, the rubble pile that closes a Trap's dead end, the rocks strewn
//! along a Trap branch and beside a one-sided gap, the sag of a Trap's rails and the state of
//! each tie (missing, broken, tilted). Everything is a deterministic function of the segment,
//! so the drawn geometry and the colliders agree.

use glam::DVec3;
use minecart_gen::track::{BranchKind, HazardKind, Segment, Side};

use super::meshes::jitter;
use super::track::TUBE_FLOOR;

/// Depth of the pit under a full gap, metres below the tube floor, and the ramp at each end.
pub const GAP_PIT_DEPTH: f64 = 3.0;
pub const GAP_PIT_RAMP: f64 = 1.5;
/// How far past the last rail the rubble pile starts, and how deep it is.
pub const PILE_OFFSET: f64 = 1.2;
pub const PILE_DEPTH: f64 = 3.5;
/// Spacing of the loose rocks along a Trap branch, metres.
const TRAP_ROCK_SPACING: f64 = 4.0;
/// Loose rocks keep their nearest corner this far from the track centre line: outside the
/// rails and the cart's overhang (the tub is 0.5 m to the side, the ties 0.65 m).
const GAUGE_CLEAR: f64 = 0.8;

/// Depth of the pit under the tube floor at arc length `s` (zero outside full gaps).
pub fn pit_depth(seg: &Segment, s: f64) -> f64 {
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
}

fn rnd(seg: &Segment, a: u64, b: u64) -> f64 {
    jitter(seg.id.0, a, b) as f64
}

/// The rubble pile that closes a dead end: rows of boulders across the tube, stacked from the
/// floor to well above the rails, starting `PILE_OFFSET` past the last rail. Positions use `s`
/// past the segment's end (the caller extrapolates along the end tangent).
pub fn dead_end_pile(seg: &Segment) -> Vec<Rock> {
    if !seg.ends_dead() || !seg.hazards.iter().any(|h| h.kind == HazardKind::DeadEnd) {
        return Vec::new();
    }
    let mut rocks = Vec::new();
    let s_end = seg.s_end();
    let mut k = 0u64;
    // Four layers; each layer sits a little further back and is a little narrower.
    for layer in 0..4 {
        let y0 = TUBE_FLOOR + 0.35 + 0.62 * layer as f64;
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
            });
        }
    }
    // A few boulders spilled forward onto the last metres of track.
    for i in 0..4u64 {
        k += 1;
        rocks.push(Rock {
            s: s_end - 0.6 - 2.2 * i as f64 * (0.6 + 0.4 * rnd(seg, 300 + k, 1).abs()),
            x: 1.4 * rnd(seg, 300 + k, 2),
            y: TUBE_FLOOR + 0.25 + 0.6 * (i == 0) as u8 as f64,
            half: DVec3::splat(0.22 + 0.14 * rnd(seg, 300 + k, 3).abs()),
            yaw: rnd(seg, 300 + k, 4),
            shade: rnd(seg, 300 + k, 5) as f32,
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
        let size = 0.14 + 0.22 * rnd(seg, kk, 64).abs() * (0.6 + along) + if near_frog { 0.22 } else { 0.0 };
        let x = side * (GAUGE_CLEAR + size * 1.7 + 1.6 * rnd(seg, kk, 63).abs());
        let y = TUBE_FLOOR + size * 0.8;
        rocks.push(Rock {
            s,
            x,
            y,
            half: DVec3::new(size, size * 0.8, size * (1.0 + 0.4 * rnd(seg, kk, 65))),
            yaw: rnd(seg, kk, 66),
            shade: rnd(seg, kk, 67) as f32,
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
                y: TUBE_FLOOR + size * 0.7,
                half: DVec3::new(size, size * 0.6, size * 1.6),
                yaw: 1.2 * rnd(seg, key, 4),
                shade: rnd(seg, key, 5) as f32,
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
    Askew { yaw: f64, sink: f64 },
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
                return TieState::Half(if rnd(seg, k, 74) > 0.0 { Side::Left } else { Side::Right });
            }
            return TieState::Askew {
                yaw: 0.16 * rnd(seg, k, 75),
                sink: 0.02 * rnd(seg, k, 76).abs(),
            };
        }
    }
    TieState::Normal
}
