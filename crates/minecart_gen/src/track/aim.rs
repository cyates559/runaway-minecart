//! Aiming the track at the world's halls (R10.5, user 2026-12-18: "the world comes first").
//!
//! The halls are fixed places ([`crate::world`]); this module is what the planner knows about
//! them: which hall an open end of the track is heading for ([`pick_target`]), how well a
//! candidate piece serves that ([`aim_score`], [`steer`]), and whether a piece's samples meet
//! the halls the allowed way ([`check_halls`]): a proper pass through walls, or 12 m of rock
//! away. Pure functions of the world and the poses; no planner state.

use glam::DVec3;

use super::piece::Piece;
use super::turtle::{Sample, Turtle, TurtleState};
use crate::world::{Hall, HallKind, World};

/// A track passes a hall properly (this far inside or more) or keeps this far away.
pub const PASS_MIN: f64 = 40.0;
pub const KEEP: f64 = 12.0;
/// Inside a hall the rails are at least this far over the floor and (R10.5; 25 m from R10.7)
/// at most this far, and a mouth is at least this far under the roof or the rim.
pub const FLOOR_MIN: f64 = 2.0;
pub const TRESTLE_MAX: f64 = 15.0;
pub const UNDER_ROOF: f64 = 5.0;
/// A pass may spend this much track, in all, in the [`KEEP`] of rock around its hall (the two
/// mouths); more is skimming along a wall.
pub const BAND_MAX: f64 = 70.0;
/// A Trap's rails never end in or this close to a hall (user, 2026-12-18).
pub const DEAD_END_KEEP: f64 = 25.0;
/// The gentlest fall the planner holds through a hall, radians (user: "flatter, to about 2°").
pub const HALL_FALL_MIN: f64 = 2.0 * std::f64::consts::PI / 180.0;
/// How far out along the hall's axis the approach point lies, metres.
const APPROACH: f64 = 150.0;
/// The track winds: a level path is taken to be this many times the straight distance.
const WIND: f64 = 1.15;
/// The fall the track holds by itself, radians (about 120 m a kilometre): steeper for long
/// and the cart is too fast, so height is matched by the length of the path, not its slope.
const GLIDE: f64 = 6.8 * std::f64::consts::PI / 180.0;
/// A hall wanted about every this many metres of track (user: 500 to 900 m).
pub const RHYTHM: (f64, f64) = (500.0, 900.0);

/// The hall an open end is heading for: the mouth (a point on one of its end walls at the
/// entry height) and the level direction into the hall there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    pub cell: [i64; 3],
    pub mouth: DVec3,
    pub dir: DVec3,
    /// How far under the mouth point a track may still come in and finish its pass, metres.
    pub slack: f64,
    /// The room's length along `dir`, and the height of its floor.
    pub len: f64,
    pub floor: f64,
}

/// A pass under way: the hall, the metres of track inside it so far and in its band of rock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pass {
    pub cell: [i64; 3],
    pub inside: f64,
    pub band: f64,
}

/// Why a piece meets the halls badly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HallFault {
    /// Too close to a hall without passing it properly (or passing it too high, too low,
    /// through the floor or the roof).
    Clip,
    /// In the column of sky over an open hall.
    Sky,
}

fn level(v: DVec3) -> DVec3 {
    DVec3::new(v.x, 0.0, v.z)
}

/// The level heading of a yaw (0 faces -Z, positive = left).
pub fn heading(yaw: f64) -> DVec3 {
    DVec3::new(-yaw.sin(), 0.0, -yaw.cos())
}

/// The top of a hall's walls: its roof, or an open hall's rim.
fn top(h: &Hall) -> f64 {
    h.roof()
}

/// The heights over the floor a pass may run at: from [`FLOOR_MIN`] up to the trestle cap or
/// [`UNDER_ROOF`] under the top, whichever is lower.
pub fn pass_heights(h: &Hall) -> (f64, f64) {
    (FLOOR_MIN, TRESTLE_MAX.min(h.height - UNDER_ROOF))
}

/// The mouths a track can aim at: the middle of each end wall, at the middle of the heights
/// from which a pass along the whole room at the gentlest fall still leaves over the floor.
/// None when that window is under 2 m tall.
fn mouths(h: &Hall) -> Option<[Target; 2]> {
    let (a, _) = h.axes();
    let (lo, hi) = pass_heights(h);
    // (3 m more: the track comes in steeper and eases to that fall over its first 30 m.)
    let low = lo + 2.0 * h.half_len * HALL_FALL_MIN.tan() + 3.0;
    if hi - low < 2.0 {
        return None;
    }
    let y = DVec3::Y * (0.5 * (low + hi));
    let slack = 0.5 * (hi - low) - 0.5;
    Some([
        Target {
            cell: h.cell,
            mouth: h.centre - a * h.half_len + y,
            dir: a,
            slack,
            len: 2.0 * h.half_len,
            floor: h.floor(),
        },
        Target {
            cell: h.cell,
            mouth: h.centre + a * h.half_len + y,
            dir: -a,
            slack,
            len: 2.0 * h.half_len,
            floor: h.floor(),
        },
    ])
}

/// Within this distance of a mouth (seen from above) the planner tries to lay the exact
/// approach ([`approach`]) instead of drawn pieces.
pub const FINAL: f64 = 480.0;
/// A switch keeps this far from every hall, and this far (seen from above) before the mouth
/// its open end is heading for.
/// A run's first hall begins no sooner than this much track from the start (the rule is
/// 600 m; the mouth is reached 12 m before the hall's wall, and the estimate is the shortest
/// way there).
pub const FIRST_HALL: f64 = 640.0;
pub const SWITCH_KEEP: f64 = 45.0;
pub const SWITCH_BEFORE_MOUTH: f64 = 200.0;
/// The straight between the two turns of an exact approach is at most this long (a longer
/// one reads as a ruler line on the map and in the ride): further out the pieces are drawn.
const APPROACH_STRAIGHT: f64 = 420.0;

fn yaw_of(dir: DVec3) -> f64 {
    (-dir.x).atan2(-dir.z)
}

fn wrap(a: f64) -> f64 {
    let t = std::f64::consts::TAU;
    let a = a.rem_euclid(t);
    if a > std::f64::consts::PI {
        a - t
    } else {
        a
    }
}

/// `len` metres straight on from a pose, woven: pairs of opposite S-bends that come back to
/// the same line and heading, as wide as fit, and a straight for what is left. A straight of
/// hundreds of metres reads as a ruler line on the map and in the ride.
fn weave(from: TurtleState, len: f64, radius: f64) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut left = len;
    let h = heading(from.yaw);
    let mut side = 1.0;
    'fill: while left > 90.0 {
        for a in [34f64, 26.0, 19.0, 13.0] {
            let bend = |sign: f64| Piece::SBend {
                radius,
                angle: sign * a.to_radians(),
                straight_len: 12.0,
            };
            let pair = [bend(side), bend(-side)];
            let mid = Turtle::integrate(from, &pair[0]).1;
            let end = Turtle::integrate(mid, &pair[1]).1;
            let advance = level(end.pos - from.pos).dot(h);
            if advance <= left - 8.0 {
                out.extend(pair);
                left -= advance;
                side = -side;
                continue 'fill;
            }
        }
        break;
    }
    if left > 2.0 {
        out.push(Piece::Straight { len: left });
    }
    out
}

/// The exact approach from a pose to a target's mouth and on through the room: a spiral down
/// when there is far too much height, a grade onto the fall that fits, a turn, a straight, a
/// turn onto the room's axis, then a gentle grade and a straight out through the far wall.
/// Solved on the turtle itself, so the pieces arrive where they say: within half a metre of
/// the axis at the mouth, between the heights a pass may enter at. `radius` is the turns'.
/// None when no such run exists from here (too low, too close, the fall too steep). `woven`
/// bends the long straight into S-bends ([`weave`]).
pub fn approach(start: TurtleState, t: &Target, radius: f64, woven: bool) -> Option<Vec<Piece>> {
    let deg = f64::to_radians;
    let yaw_in = yaw_of(t.dir);
    let (y_lo, y_hi) = (t.mouth.y - t.slack, t.mouth.y + t.slack);
    let mut best: Option<(f64, Vec<Piece>)> = None;
    for (turns, side) in [(0u32, 1.0), (1, 1.0), (1, -1.0), (2, 1.0), (2, -1.0)] {
        let mut pieces: Vec<Piece> = Vec::new();
        let mut state = start;
        if turns > 0 {
            let helix = Piece::Helix {
                radius: (0.7 * radius).clamp(30.0, 60.0),
                angle: side * turns as f64 * std::f64::consts::TAU,
                pitch_delta: -deg(9.0) - start.pitch,
                bank: deg(25.0),
                ramp_len: 15.0,
            };
            state = Turtle::integrate(state, &helix).1;
            pieces.push(helix);
        }
        // The fall to hold: start from the straight line, then correct on the solved path.
        let away = level(t.mouth - state.pos).length();
        let mut theta = ((state.pos.y - t.mouth.y) / away.max(30.0)).atan();
        let mut solved: Option<(Vec<Piece>, f64)> = None;
        for _ in 0..6 {
            // (The path is longer than the straight line, so too steep a first guess may
            // still come out right: hold it to what the track can keep and solve.)
            theta = theta.clamp(deg(3.0), deg(11.0));
            let grade = Piece::Grade {
                len: 30.0,
                pitch_delta: -theta - state.pitch,
            };
            let after_grade = Turtle::integrate(state, &grade).1;
            // For a first turn `a1`: the second turn ends on the axis heading; how far off the
            // axis line the mouth then is (`cross`) and the straight between the turns.
            let eval = |a1: f64| -> (f64, f64, TurtleState, Vec<Piece>) {
                let mut ps = Vec::new();
                let mut st = after_grade;
                if a1.abs() > 0.03 {
                    let arc = Piece::Arc {
                        radius,
                        angle: a1,
                        bank_in: 0.0,
                    };
                    st = Turtle::integrate(st, &arc).1;
                    ps.push(arc);
                }
                let h1 = heading(st.yaw);
                let a2 = wrap(yaw_in - st.yaw);
                let mut st2 = st;
                let mut second = None;
                if a2.abs() > 0.03 {
                    let arc = Piece::Arc {
                        radius,
                        angle: a2,
                        bank_in: 0.0,
                    };
                    st2 = Turtle::integrate(st, &arc).1;
                    second = Some(arc);
                }
                let need = level(t.mouth - st.pos) - level(st2.pos - st.pos);
                let ls = need.dot(h1);
                let cross = h1.cross(need).y;
                if woven {
                    ps.extend(weave(st, ls, radius));
                } else if ls > 2.0 {
                    ps.push(Piece::Straight { len: ls });
                }
                ps.extend(second);
                (cross, ls, st, ps)
            };
            let step = deg(5.0);
            let mut found: Option<(f64, Vec<Piece>)> = None;
            let mut prev: Option<(f64, f64, f64)> = None;
            let mut a = -deg(170.0);
            while a <= deg(170.0) + 1e-9 {
                let (c, ls, _, _) = eval(a);
                if let Some((pa, pc, pls)) = prev {
                    if pc * c <= 0.0 && (pc - c).abs() < 60.0 && ls > 0.0 && pls > 0.0 {
                        let (mut lo, mut hi, mut clo) = (pa, a, pc);
                        for _ in 0..24 {
                            let mid = 0.5 * (lo + hi);
                            let cm = eval(mid).0;
                            if clo * cm <= 0.0 {
                                hi = mid;
                            } else {
                                lo = mid;
                                clo = cm;
                            }
                        }
                        let (c, ls, _, ps) = eval(0.5 * (lo + hi));
                        if c.abs() < 0.5 && (0.0..=APPROACH_STRAIGHT).contains(&ls) {
                            let total: f64 = ps.iter().map(|p| p.len()).sum();
                            if found.as_ref().is_none_or(|f| total < f.0) {
                                found = Some((total, ps));
                            }
                        }
                    }
                }
                prev = Some((a, c, ls));
                a += step;
            }
            let Some((_, ps)) = found else {
                solved = None;
                break;
            };
            let mut seq = vec![grade];
            seq.extend(ps);
            let mut st = state;
            for p in &seq {
                st = Turtle::integrate(st, p).1;
            }
            let total: f64 = seq.iter().map(|p| p.len()).sum();
            let y_want = st.pos.y.clamp(y_lo + 0.4, y_hi - 0.4);
            let err = st.pos.y - y_want;
            solved = Some((seq, st.pos.y));
            if err.abs() < 0.05 {
                break;
            }
            // Too high by `err`: steepen so the same path falls that much more.
            let next = (theta.sin() + err / (total - 15.0).max(20.0))
                .clamp(-1.0, 1.0)
                .asin()
                .clamp(deg(3.0), deg(11.0));
            if (next - theta).abs() < 1e-6 {
                break;
            }
            theta = next;
        }
        let Some((seq, y_in)) = solved else {
            continue;
        };
        if y_in < y_lo || y_in > y_hi {
            continue;
        }
        // Through the room: down to just over the lowest a pass may leave at, never steeper
        // than it came in.
        let room = y_in - (t.floor + FLOOR_MIN + 0.7);
        let run = t.len - 30.0 + KEEP + 2.0;
        let falls = |th: f64| 30.0 * (0.5 * (theta + th)).sin() + run * th.sin();
        if falls(HALL_FALL_MIN) > room {
            continue;
        }
        let (mut a, mut b) = (HALL_FALL_MIN, theta.max(HALL_FALL_MIN));
        for _ in 0..30 {
            let m = 0.5 * (a + b);
            if falls(m) > room {
                b = m;
            } else {
                a = m;
            }
        }
        let through = a;
        let total: f64 = seq.iter().map(|p| p.len()).sum();
        pieces.extend(seq);
        pieces.push(Piece::Grade {
            len: 30.0,
            pitch_delta: theta - through,
        });
        pieces.push(Piece::Straight { len: run });
        let cost = total + 200.0 * turns as f64;
        if best.as_ref().is_none_or(|b| cost < b.0) {
            best = Some((cost, pieces));
        }
        if turns == 0 && best.is_some() {
            break;
        }
    }
    best.map(|b| b.1)
}

/// The level path still to run from a pose to a target's mouth, estimated, and the level
/// vector to steer along. The pose chases a point on the hall's axis outside the mouth, half
/// as far out as the pose is from the mouth (at most [`APPROACH`]): far away it heads for the
/// axis, and the point slides into the mouth as it closes, so it arrives lined up.
fn remaining(t: &Target, pos: DVec3, yaw: f64) -> (f64, DVec3) {
    let to_mouth = level(t.mouth - pos);
    let lead = (0.5 * to_mouth.length()).min(APPROACH);
    let to = to_mouth - t.dir * lead;
    let dist = to.length();
    let h = heading(yaw);
    let phi = if dist > 1e-6 {
        h.dot(to / dist).clamp(-1.0, 1.0).acos()
    } else {
        0.0
    };
    (WIND * dist + lead + 40.0 * phi, to)
}

/// How well a pose serves its target: how far the path still to run is from the path its
/// height is good for at the natural fall ([`GLIDE`]). Too long a path (the pose is low) costs
/// three times as much as too short a one (it is high and can wind to lose height). Lower is
/// better.
pub fn aim_score(t: &Target, end: &TurtleState) -> f64 {
    let (rem, _) = remaining(t, end.pos, end.yaw);
    let fall = end.pos.y - t.mouth.y;
    // Ten metres in hand: the last stretch can steepen to lose height, never climb.
    let good_for = (fall - 10.0).max(0.0) / GLIDE.tan();
    // And the fall it should be holding: a track left level winds about slowly.
    let want = (fall / rem.max(20.0))
        .atan()
        .clamp(4f64.to_radians(), 9f64.to_radians());
    5.0 * (rem - good_for).max(0.0) + (good_for - rem).max(0.0) + 400.0 * (end.pitch + want).abs()
}

/// What the next piece should do for the target: the turn to prefer (+1 left, -1 right, 0 =
/// either) and the pitch to steer at, radians.
pub fn steer(t: &Target, pos: DVec3, yaw: f64) -> (f64, f64) {
    let (rem, to) = remaining(t, pos, yaw);
    let h = heading(yaw);
    let dist = to.length().max(1e-6);
    let sin = h.cross(to / dist).y;
    let cos = h.dot(to / dist);
    // `h × to` points up when the goal is to the left.
    let turn = if cos > 0.0 && sin.abs() < 0.2 {
        0.0
    } else {
        sin.signum()
    };
    let fall = pos.y - t.mouth.y;
    let pitch = -(fall / rem.max(20.0))
        .atan()
        .clamp(HALL_FALL_MIN, 9f64.to_radians());
    (turn, pitch)
}

/// Can a pose still reach its target? Not from below the glide, not from past it, not from
/// further than a gap between halls may be.
pub fn reachable(t: &Target, pos: DVec3, yaw: f64) -> bool {
    let (rem, _) = remaining(t, pos, yaw);
    let fall = pos.y - t.mouth.y;
    rem < 1300.0
        && fall + t.slack > rem.max(1.0) * 1.5f64.to_radians().tan() - 3.0
        && (rem > 150.0 || fall < 30.0 + t.slack)
}

/// The hall an open end should head for from a pose, `since` metres of track after its last
/// hall: the one whose estimated arrival falls best into the rhythm (a hall every 500 to
/// 900 m), on a fall the track can hold, never the hall it has just left nor the one the other
/// side of its last switch heads for (`not`).
pub fn pick_target(
    halls: &[Hall],
    pos: DVec3,
    yaw: f64,
    since: f64,
    not: [Option<[i64; 3]>; 2],
    earliest: f64,
) -> Option<Target> {
    let mut best: Option<(f64, u64, Target)> = None;
    for h in halls {
        if not.contains(&Some(h.cell)) {
            continue;
        }
        let Some(ends) = mouths(h) else {
            continue;
        };
        for t in ends {
            let (rem, _) = remaining(&t, pos, yaw);
            if rem < 120.0 {
                continue;
            }
            let fall = pos.y - t.mouth.y;
            // The track falls at about the glide whatever it does, so the height sets the
            // path: too little of it and the hall is out of reach, more and the track winds.
            let glide = (fall - 10.0) / GLIDE.tan();
            // (`earliest`: no hall before this much track since the last, by the shortest way.)
            if glide < rem || glide > 2.2 * rem + 150.0 || since + rem < earliest {
                continue;
            }
            let arrive = since + glide;
            let mid = 0.5 * (RHYTHM.0 + RHYTHM.1);
            let off = (RHYTHM.0 - arrive).max(arrive - RHYTHM.1).max(0.0);
            let cost = (arrive - mid).abs() + 4.0 * off + 0.5 * (glide - rem);
            if best.is_none_or(|b| (cost, h.id) < (b.0, b.1)) {
                best = Some((cost, h.id, t));
            }
        }
    }
    best.map(|b| b.2)
}

/// The box around a pose in which [`pick_target`] looks for halls.
pub fn target_box(pos: DVec3) -> (DVec3, DVec3) {
    (
        pos - DVec3::new(1000.0, 230.0, 1000.0),
        pos + DVec3::new(1000.0, -5.0, 1000.0),
    )
}

/// Check a piece's samples against the halls near it (every metre). `pass` is the pass under
/// way at the piece's start, the result the one at its end. A sample is fine when it is
/// [`KEEP`] or more from every hall, or part of a pass: in the hall, or in its band of rock at
/// a mouth, at a height a pass may run at. A pass that ends must have been [`PASS_MIN`] long
/// inside; `ending` says the track ends with this piece (a dead-end tail), so a pass under way
/// is a fault and so is ending within [`DEAD_END_KEEP`] of a hall.
pub fn check_halls(
    world: &World,
    halls: &[Hall],
    mut pass: Option<Pass>,
    samples: &[Sample],
    ending: bool,
) -> Result<Option<Pass>, HallFault> {
    let pr = &world.params;
    let step = (1.0 / crate::SAMPLE_SPACING).round().max(1.0) as usize;
    let close = |pass: &mut Option<Pass>| -> Result<(), HallFault> {
        match pass.take() {
            Some(p) if p.inside < PASS_MIN => Err(HallFault::Clip),
            _ => Ok(()),
        }
    };
    for smp in samples.iter().step_by(step) {
        let p = smp.frame.pos;
        let mut near: Option<(f64, &Hall)> = None;
        for h in halls {
            let q = h.local(p);
            if h.kind == HallKind::Open
                && q.x.abs() < h.half_len + KEEP
                && q.z.abs() < h.half_width + KEEP
                && q.y > h.height - UNDER_ROOF
                && q.y < pr.sky_column
            {
                return Err(HallFault::Sky);
            }
            // The room as a box up to its roof or rim.
            let dx = q.x.abs() - h.half_len;
            let dz = q.z.abs() - h.half_width;
            let dy = (q.y - h.height).max(-q.y);
            let out = DVec3::new(dx.max(0.0), dy.max(0.0), dz.max(0.0)).length();
            let d = out + dx.max(dy).max(dz).min(0.0);
            if d < KEEP && near.is_none_or(|n| d < n.0) {
                near = Some((d, h));
            }
        }
        let Some((d, h)) = near else {
            close(&mut pass)?;
            continue;
        };
        if pass.is_some_and(|ps| ps.cell != h.cell) {
            close(&mut pass)?;
        }
        let ps = pass.get_or_insert(Pass {
            cell: h.cell,
            inside: 0.0,
            band: 0.0,
        });
        let y = p.y - h.floor();
        let (lo, hi) = pass_heights(h);
        // In the band of rock at a mouth the track may still be a little high or low: it is
        // on its way down to the wall, or already out of it.
        let ease = if d < 0.0 { 0.0 } else { 2.0 };
        if y < lo - 0.5 * ease || y > hi + ease || top(h) - p.y < UNDER_ROOF - ease {
            return Err(HallFault::Clip);
        }
        if d < 0.0 {
            ps.inside += 1.0;
        } else {
            ps.band += 1.0;
            if ps.band > BAND_MAX {
                return Err(HallFault::Clip);
            }
        }
    }
    if ending {
        if pass.is_some() {
            return Err(HallFault::Clip);
        }
        if let Some(last) = samples.last() {
            if halls
                .iter()
                .any(|h| h.sd_box(last.frame.pos, pr.sky_column) < DEAD_END_KEEP)
            {
                return Err(HallFault::Clip);
            }
        }
    }
    Ok(pass)
}

/// Do these samples stay out of every hall's way: [`KEEP`] or more from each, and out of the
/// sky over the open ones? The rule for a drawn piece: only an exact approach, checked whole
/// before it is laid, may go through a hall. (A drawn piece that wandered into a hall's band
/// had to finish a pass from wherever it was, and could end where no piece was allowed.)
pub fn clear_of_halls(world: &World, halls: &[Hall], samples: &[Sample]) -> Result<(), HallFault> {
    match check_halls(world, halls, None, samples, false) {
        Err(e) => Err(e),
        Ok(Some(_)) => Err(HallFault::Clip),
        Ok(None) => {
            let sky = world.params.sky_column;
            let step = (1.0 / crate::SAMPLE_SPACING).round().max(1.0) as usize;
            if samples
                .iter()
                .step_by(step)
                .any(|smp| halls.iter().any(|h| h.sd_box(smp.frame.pos, sky) < KEEP))
            {
                Err(HallFault::Clip)
            } else {
                Ok(())
            }
        }
    }
}

/// With a pass under way at a piece's end: would the track, held straight and level-headed
/// from there at the gentlest fall, complete it? Inside (or about to be) for [`PASS_MIN`] in
/// all, and out through a wall no lower than [`FLOOR_MIN`]. A cheap look ahead, so the planner
/// does not commit a piece that leaves the next one no way to finish the pass.
pub fn pass_can_finish(h: &Hall, pass: &Pass, end: &TurtleState) -> bool {
    let q = h.local(end.pos);
    let (a, b) = h.axes();
    let dir = heading(end.yaw);
    let (dx, dz) = (dir.dot(a), dir.dot(b));
    // The ray's stretch inside the room's rectangle, seen from above.
    let (mut t0, mut t1) = (f64::NEG_INFINITY, f64::INFINITY);
    for (o, d, half) in [(q.x, dx, h.half_len), (q.z, dz, h.half_width)] {
        if d.abs() < 1e-9 {
            if o.abs() > half {
                return false;
            }
            continue;
        }
        let (u, v) = ((-half - o) / d, (half - o) / d);
        t0 = t0.max(u.min(v));
        t1 = t1.min(u.max(v));
    }
    if t1 <= t0.max(0.0) {
        // Heading away from the room: fine only if the pass is already long enough.
        return pass.inside >= PASS_MIN;
    }
    let ahead = t1 - t0.max(0.0);
    let (lo, _) = pass_heights(h);
    pass.inside + ahead >= PASS_MIN + 5.0 && q.y - t1 * HALL_FALL_MIN.tan() >= lo + 0.5
}

/// A line for the planner's debug trace: the path still to run and the fall to the mouth.
pub fn describe(t: &Target, pos: DVec3, yaw: f64) -> String {
    let (rem, _) = remaining(t, pos, yaw);
    let fall = pos.y - t.mouth.y;
    format!(
        "{rem:.0} m to run, {fall:.0} m to fall ({:.1} deg), {:.0} m away seen from above",
        (fall / rem.max(1.0)).atan().to_degrees(),
        level(t.mouth - pos).length()
    )
}
