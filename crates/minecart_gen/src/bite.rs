//! The timber under a missing rail, damaged with it (round `obstacles`; the user, 2026-12-24:
//! "make those timbers (like a trestle) look damaged along with the rail", and earlier "like a
//! big monster took a bite out of the whole track/frame assembly").
//!
//! Whatever builds a support hands its beams to [`bitten`], which gives back what is left of
//! them and where they are broken. It goes by where a beam lies, not by who built it, so the
//! game's own trestle, the catalogue's and a timbered piece's stringers are all treated alike:
//!
//! - the long beam under the missing rail is gone from a little before the gap to a little
//!   past it, always;
//! - with [`Damage::Bent`] and [`Damage::Bite`] each frame under the gap has lost that side
//!   too: its cap past the middle, the top of its post, and the braces that hung on it.
//!
//! What is left still stands: the other post holds the cap, and a frame that carries more than
//! this one track, or that has no post of its own on either side, is left whole.

use glam::DVec3;

use crate::rng::hash3;
use crate::rocks::unit_signed;
use crate::timber::{
    plumb_basis, Beam, BRACE_W, CAP_HALF, FOOT_SINK, GAUGE_HALF, POST_X, TIE_UNDERSIDE, TIMBER,
};
use crate::track::{Damage, Frame, HazardKind, Segment, Side};

/// A gap shorter than this keeps its clean ends and its timber, metres.
pub const LEAST_GAP: f64 = 5.0;
/// The long beam is broken off this far before the rail's end and past its other one: the
/// ties by the gap still lie on the other beam, and the broken end is seen under the rail.
pub const BEAM_BACK: f64 = 0.9;
/// The most a post loses from its top, metres: a storey's cross timber (3.2 m down) stays.
const MOST_LOST: f64 = 2.85;
/// A piece of beam shorter than this is not left hanging.
const SCRAP: f64 = 0.3;

/// The timber under one missing rail.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bite {
    pub s0: f64,
    pub s1: f64,
    /// −1: the left rail is missing, +1: the right one.
    pub side: f64,
    pub how: Damage,
    pub seed: u64,
}

/// The broken end of a timber: the middle of its section there, the way it pointed on, half
/// its width and half its height as vectors, and how long its splinters are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrokenEnd {
    pub at: DVec3,
    pub dir: DVec3,
    pub across: DVec3,
    pub up: DVec3,
    pub long: f64,
    pub seed: u64,
}

/// What is left of some beams.
#[derive(Clone, Debug, Default)]
pub struct Left {
    pub beams: Vec<Beam>,
    pub ends: Vec<BrokenEnd>,
}

impl Bite {
    /// The missing rails of a segment. (Whether there is timber under them is for the asker.)
    pub fn all(seg: &Segment) -> Vec<Bite> {
        seg.hazards
            .iter()
            .filter(|h| h.s1 - h.s0 >= LEAST_GAP)
            .filter_map(|h| {
                let HazardKind::OneSidedGap { side } = h.kind else {
                    return None;
                };
                let seed = seg.place_seed(h.s0);
                Some(Bite {
                    s0: h.s0,
                    s1: h.s1,
                    side: if side == Side::Left { -1.0 } else { 1.0 },
                    how: h.damage(seed),
                    seed,
                })
            })
            .collect()
    }

    /// Whether frames that stand at `s` have lost their side.
    pub fn takes_frame(&self, s: f64) -> bool {
        self.how != Damage::Stringer && s > self.s0 && s < self.s1
    }

    /// How far past the middle of the track a snapped tie at `s` still reaches toward the
    /// missing rail, where the broken edge runs in round bites (about 2 m each).
    pub fn tie_reach(&self, s: f64) -> Option<f64> {
        if self.how != Damage::Bite || s < self.s0 - 0.3 || s > self.s1 + 0.3 {
            return None;
        }
        let len = self.s1 - self.s0;
        let one = len / (len / 2.0).round().max(1.0);
        Some(0.30 - 0.42 * (std::f64::consts::PI * (s - self.s0) / one).sin().abs())
    }

    fn rnd(&self, a: u64, b: u64) -> f64 {
        unit_signed(hash3(self.seed, a, b))
    }
}

/// A point by the track: along it, to the right of its middle, over the rails.
#[derive(Clone, Copy, Debug)]
struct At {
    s: f64,
    x: f64,
    y: f64,
    /// The same to the right on the level, and how deep it lies under the end of a cap on
    /// that side: posts and braces hang plumb, however the track is banked.
    level_x: f64,
    deep: f64,
}

fn place(eval: &dyn Fn(f64) -> Frame, from: f64, p: DVec3) -> At {
    let mut s = from;
    for _ in 0..6 {
        let f = eval(s);
        s += (p - f.pos).dot(f.tangent);
    }
    let f = eval(s);
    let d = p - f.pos;
    let level_x = d.dot(plumb_basis(f.tangent).0);
    let cap_end = f.right * (POST_X * level_x.signum()) + f.up * CAP_BOTTOM;
    At {
        s,
        x: d.dot(f.right),
        y: d.dot(f.up),
        level_x,
        deep: cap_end.y - d.y,
    }
}

/// Cuts a beam at `t` of its length and leaves the part toward `a` (or toward `b`), its new
/// end broken.
fn broken_off(b: &Beam, t: f64, keep_a: bool, long: f64, seed: u64) -> (Beam, BrokenEnd) {
    let cut = b.a.lerp(b.b, t);
    let mut left = *b;
    let from = if keep_a {
        left.b = cut;
        b.a
    } else {
        left.a = cut;
        b.b
    };
    let dir = (cut - from).normalize_or_zero();
    let mut across = dir.cross(b.up);
    if across.length_squared() < 1e-6 {
        across = dir.cross(DVec3::X);
    }
    let across = across.normalize_or_zero();
    let end = BrokenEnd {
        at: cut,
        dir,
        across: across * (b.w * 0.5),
        up: across.cross(dir) * (b.h * 0.5),
        long,
        seed,
    };
    (left, end)
}

/// A frame that has lost a side: where it stands and how much of its post is gone.
struct Hurt {
    s: f64,
    bite: usize,
    lost: f64,
    cap: usize,
    post: usize,
}

/// The height of a cap's and a stringer's middle over the rails, and of a cap's underside.
const CAP_Y: f64 = TIE_UNDERSIDE - TIMBER * 0.5;
const CAP_BOTTOM: f64 = TIE_UNDERSIDE - TIMBER;

/// The frames among `beams` that lose a side.
fn hurt(ends: &[(At, At)], beams: &[Beam], bites: &[Bite]) -> Vec<Hurt> {
    let mut out = Vec::new();
    for (cap, (a, b)) in ends.iter().enumerate() {
        let level = |p: &At| (p.y - CAP_Y).abs() < 0.12;
        let own = |p: &At| p.x.abs() > 0.6 && p.x.abs() < CAP_HALF + 0.3;
        if beams[cap].w < TIMBER - 0.01
            || (a.s - b.s).abs() > 0.4
            || a.x * b.x > 0.0
            || ![a, b].into_iter().all(|p| level(p) && own(p))
        {
            continue;
        }
        let s = (a.s + b.s) * 0.5;
        let Some(bite) = bites.iter().position(|t| t.takes_frame(s)) else {
            continue;
        };
        let side = bites[bite].side;
        // Its post on this side of the track: upright, its head at the cap's end.
        let post = |side: f64| {
            (0..beams.len()).find(|&i| {
                let b = &beams[i];
                let dir = (b.b - b.a).normalize_or_zero();
                let head = if b.a.y > b.b.y {
                    &ends[i].0
                } else {
                    &ends[i].1
                };
                b.w > TIMBER - 0.01
                    && dir.y.abs() > 0.9
                    && (head.s - s).abs() < 0.6
                    && (head.x * side - POST_X).abs() < 0.5
                    && (head.y - CAP_BOTTOM).abs() < 0.6
            })
        };
        let (Some(lost_post), Some(_)) = (post(side), post(-side)) else {
            continue;
        };
        let high = (beams[lost_post].len() - FOOT_SINK).max(0.3);
        let stump = 1.1 + 0.7 * bites[bite].rnd(frame_no(s), 1).abs();
        out.push(Hurt {
            s,
            bite,
            lost: (high - stump)
                .clamp(0.4 * high, MOST_LOST.max(0.4 * high))
                .min(MOST_LOST),
            cap,
            post: lost_post,
        });
    }
    out
}

/// A number for the frame at `s`, the same whichever chunk asks.
fn frame_no(s: f64) -> u64 {
    (s * 2.0).round() as i64 as u64
}

/// What is left of `beams` (one support, or one frame or bay of it) where rails are missing
/// over them. `eval` is the track's frame at an arc length.
pub fn bitten(eval: &dyn Fn(f64) -> Frame, bites: &[Bite], beams: &[Beam]) -> Left {
    let mut out = Left::default();
    let near = |b: &Beam| {
        bites.iter().any(|t| {
            let f = eval((t.s0 + t.s1) * 0.5);
            let reach = (t.s1 - t.s0) * 0.5 + 4.0 + b.len();
            f.pos.distance((b.a + b.b) * 0.5) < reach + 20.0
        })
    };
    if bites.is_empty() || !beams.iter().any(near) {
        out.beams = beams.to_vec();
        return out;
    }
    let from = (bites[0].s0 + bites[0].s1) * 0.5;
    let ends: Vec<(At, At)> = beams
        .iter()
        .map(|b| (place(eval, from, b.a), place(eval, from, b.b)))
        .collect();
    let hurt = hurt(&ends, beams, bites);
    for (i, b) in beams.iter().enumerate() {
        let (a, z) = &ends[i];
        if let Some(h) = hurt.iter().find(|h| h.cap == i) {
            // The cap, broken off a little past the middle.
            let t = &bites[h.bite];
            let x = t.side * (0.05 + 0.25 * t.rnd(frame_no(h.s), 2).abs());
            let keep_a = a.x * t.side < 0.0;
            let at = (x - a.x) / (z.x - a.x);
            push(&mut out, broken_off(b, at, keep_a, 0.6, t.seed ^ i as u64));
            continue;
        }
        if let Some(h) = hurt.iter().find(|h| h.post == i) {
            // The post, snapped: a stump.
            let t = &bites[h.bite];
            let keep_a = b.a.y < b.b.y;
            let part = h.lost / b.len();
            let at = if keep_a { 1.0 - part } else { part };
            push(
                &mut out,
                broken_off(b, at, keep_a, 0.7, t.seed ^ (i as u64) << 8),
            );
            continue;
        }
        if b.w < BRACE_W + 0.01 && brace(&mut out, b, (a, z), bites, &hurt) {
            continue;
        }
        if long_beam(&mut out, b, (a, z), bites) {
            continue;
        }
        out.beams.push(*b);
    }
    out
}

fn push(out: &mut Left, (beam, end): (Beam, BrokenEnd)) {
    if beam.len() > SCRAP {
        out.beams.push(beam);
        out.ends.push(end);
    }
}

/// A brace that hung on the lost part of a post: broken off part of the way up from its other
/// end. False if this is none.
fn brace(out: &mut Left, b: &Beam, (a, z): (&At, &At), bites: &[Bite], hurt: &[Hurt]) -> bool {
    let gone = |p: &At| -> Option<usize> {
        if (a.s - z.s).abs() < 1.0 {
            // Across the frame.
            return (hurt.iter())
                .find(|h| {
                    (h.s - p.s).abs() < 0.6
                        && p.level_x * bites[h.bite].side > 0.6
                        && p.deep < h.lost
                })
                .map(|h| h.bite);
        }
        // Along the track, from one frame's post to the next one's.
        (bites.iter()).position(|t| {
            t.takes_frame(p.s) && (0.6..2.2).contains(&(p.level_x * t.side)) && p.deep < MOST_LOST
        })
    };
    let (keep_a, bite) = match (gone(a), gone(z)) {
        (None, None) => return false,
        (Some(_), Some(_)) => return true,
        (Some(t), None) => (false, t),
        (None, Some(t)) => (true, t),
    };
    let t = &bites[bite];
    // About half of it is left, less of a long one: what is left ends under the bite.
    let keep = (0.52 + 0.08 * t.rnd(b.key.1, b.key.2)).max(1.0 - MOST_LOST * 0.9 / b.len());
    let at = if keep_a { keep } else { 1.0 - keep };
    push(out, broken_off(b, at, keep_a, 0.4, t.seed ^ b.key.2));
    true
}

/// The long beam under the missing rail: what of it lies before and past the gap. False if
/// this is not that beam.
fn long_beam(out: &mut Left, b: &Beam, (a, z): (&At, &At), bites: &[Bite]) -> bool {
    if (z.s - a.s).abs() < 0.04 || [a, z].iter().any(|p| (p.y - CAP_Y).abs() > 0.15) {
        return false;
    }
    let under = |t: &Bite| {
        (a.x * t.side - GAUGE_HALF).abs() < 0.1 && (z.x * t.side - GAUGE_HALF).abs() < 0.1
    };
    let (lo, hi) = (a.s.min(z.s), a.s.max(z.s));
    let Some(t) = bites
        .iter()
        .find(|t| under(t) && t.s0 - BEAM_BACK < hi && t.s1 + BEAM_BACK > lo)
    else {
        return false;
    };
    let part = |s: f64| (s - a.s) / (z.s - a.s);
    let ahead = z.s > a.s;
    for (cut, before) in [(t.s0 - BEAM_BACK, true), (t.s1 + BEAM_BACK, false)] {
        let left = if before { cut - lo } else { hi - cut };
        if left > 0.02 {
            let (beam, end) =
                broken_off(b, part(cut), before == ahead, 0.7, t.seed ^ before as u64);
            // (Kept however short: the rest of it is in the next chunk's.)
            out.beams.push(beam);
            out.ends.push(end);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timber::{bent, stringers};

    /// A straight track down a slope of 3 degrees, on a bank of 4.
    fn eval(s: f64) -> Frame {
        let t = DVec3::new(
            0.0,
            -(3.0f64.to_radians()).sin(),
            -(3.0f64.to_radians()).cos(),
        );
        let level = t.cross(DVec3::Y).normalize();
        let up = level.cross(t);
        let (c, d) = (4.0f64.to_radians().cos(), 4.0f64.to_radians().sin());
        Frame {
            pos: DVec3::new(3.0, 40.0, 5.0) + t * s,
            tangent: t,
            right: level * c + up * d,
            up: up * c - level * d,
            curvature: DVec3::ZERO,
        }
    }

    fn bite(side: f64, how: Damage) -> Bite {
        Bite {
            s0: 21.0,
            s1: 30.0,
            side,
            how,
            seed: 5,
        }
    }

    /// A trestle from 0 to 48, a frame every 4 m, its floor `deep` under the rails.
    fn trestle(deep: f64) -> Vec<Beam> {
        let mut out = Vec::new();
        for k in 0..=12u64 {
            let f = eval(k as f64 * 4.0);
            out.extend(bent(&f, &|_| -deep, (1, k)).0);
            if k < 12 {
                out.extend(stringers(&f, &eval((k + 1) as f64 * 4.0), (1, 100 + k)));
            }
        }
        out
    }

    fn at(p: DVec3) -> At {
        place(&eval, 20.0, p)
    }

    /// Nothing of the long beam is left under the missing rail, the other one is whole, and
    /// the frames are touched only when they are to be, whichever side the rail is missing on.
    #[test]
    fn the_long_beam_goes_with_the_rail_and_the_frames_when_asked() {
        for side in [-1.0, 1.0] {
            for how in [Damage::Stringer, Damage::Bent, Damage::Bite] {
                let t = bite(side, how);
                let whole = trestle(6.0);
                let left = bitten(&eval, &[t], &whole);
                let under = |x: f64, s: f64| {
                    left.beams.iter().any(|b| {
                        let (p, q) = (at(b.a), at(b.b));
                        (q.s - p.s).abs() > 0.05
                            && (p.y - CAP_Y).abs() < 0.1
                            && (p.x - x).abs() < 0.05
                            && p.s.min(q.s) <= s
                            && p.s.max(q.s) >= s
                    })
                };
                for i in 0..=470 {
                    let s = 0.5 + i as f64 * 0.1;
                    assert!(under(-side * GAUGE_HALF, s), "the kept rail's beam at {s}");
                    let gone = s > t.s0 - BEAM_BACK + 0.01 && s < t.s1 + BEAM_BACK - 0.01;
                    let there = s < t.s0 - BEAM_BACK - 0.01 || s > t.s1 + BEAM_BACK + 0.01;
                    if gone || there {
                        assert_eq!(under(side * GAUGE_HALF, s), there, "at {s}");
                    }
                }
                // Frames at 24 and 28 stand under the gap.
                let caps = |b: &&Beam| b.key.2 == 1;
                let short = (left.beams.iter().filter(caps)).filter(|b| b.len() < 2.0);
                assert_eq!(short.count(), if how == Damage::Stringer { 0 } else { 2 });
                assert_eq!(left.beams.iter().filter(caps).count(), 13);
            }
        }
    }

    /// On a frame that lost a side nothing is left where the bite was, both feet still stand,
    /// and the other side is as it was; on a low one, a middling one and a tall one.
    #[test]
    fn a_hurt_frame_keeps_its_other_side_and_both_feet() {
        for deep in [1.6, 2.6, 4.4, 7.0, 15.0] {
            for side in [-1.0, 1.0] {
                let t = bite(side, Damage::Bent);
                let f = eval(24.0);
                let whole = bent(&f, &|_| -deep, (1, 6)).0;
                let left = bitten(&eval, &[t], &whole);
                let feet = |bs: &[Beam]| {
                    let posts = bs.iter().filter(|b| matches!(b.key.2, 3 | 4));
                    posts.map(|b| b.b).collect::<Vec<_>>()
                };
                assert_eq!(feet(&left.beams), feet(&whole));
                assert_eq!(feet(&whole).len(), 2);
                for b in &left.beams {
                    for i in 0..=20 {
                        let p = at(b.a.lerp(b.b, i as f64 / 20.0));
                        let gone = (0.3 * (deep - 0.5)).min(2.5);
                        assert!(
                            p.level_x * side < 0.45 || p.deep > gone,
                            "{deep}: {p:?} of {:?}",
                            b.key
                        );
                    }
                }
                let kept = |b: &&Beam| [b.a, b.b].iter().all(|p| at(*p).level_x * side < -0.6);
                let posts = |bs: &[Beam]| bs.iter().filter(kept).count();
                assert_eq!(posts(&left.beams), posts(&whole));
                assert!(!left.ends.is_empty());
            }
        }
    }

    /// A frame that carries other tracks too is left whole, and so is everything away from a
    /// gap, to the last bit.
    #[test]
    fn a_shared_frame_and_a_whole_track_are_left_alone() {
        let f = eval(24.0);
        let wide = crate::timber::bent_over(&f, (-2.7, 2.7), &|_| -6.0, (1, 6));
        let left = bitten(&eval, &[bite(1.0, Damage::Bite)], &wide);
        assert_eq!(left.beams, wide);
        assert!(left.ends.is_empty());
        let far = bent(&eval(40.0), &|_| -6.0, (1, 10)).0;
        assert_eq!(bitten(&eval, &[bite(1.0, Damage::Bent)], &far).beams, far);
        assert_eq!(bitten(&eval, &[], &wide).beams, wide);
    }
}
