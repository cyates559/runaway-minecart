//! The frame astride a lower track (round `rock-support`, the night of 26 December; a rough try,
//! the look is the user's to design): a trestle whose legs step aside where another track runs
//! under the rails, each as little as it must, with a second beam and knee braces under a cap
//! that has grown long. Where nothing is in its legs' way it is the plain trestle.

use glam::DVec3;

use super::{
    anchor, beam, lean_at, level_along, trestle, Beam, Built, Frame, Leg, Rock, Stand, Storeys,
    BRACE_H, BRACE_W, FLOOR_REACH, LEGS_APART, POST_X, STOREY_MIN, TIE_UNDERSIDE, TIMBER,
    TRESTLE_MAX, TRESTLE_SLACK,
};
use crate::grown::WAY;
use crate::timber::plumb_basis;

/// How far from the track's middle a leg may stand, metres, the nearest first.
const OUT: [f64; 10] = [POST_X, 1.8, 2.4, 3.0, 3.7, 4.4, 5.2, 6.0, 7.0, 8.0];
/// No frame is wider from leg to leg.
const WIDEST: f64 = 14.0;
/// A leg is tried plumb, and spreading this much a metre.
const SPREAD: [f64; 5] = [0.0, 0.1, 0.2, 0.32, 0.45];
/// A knee brace meets the leg this far under the cap, and the cap as far in.
const KNEE: f64 = 1.5;

/// What carries one end of the cap.
#[derive(Clone, Copy, Debug)]
enum Side {
    /// A leg, how far out it stands.
    Leg(Leg, f64),
    /// The rock itself, so far out.
    Rock(f64),
}

impl Side {
    fn out(&self) -> f64 {
        match *self {
            Side::Leg(_, x) | Side::Rock(x) => x,
        }
    }
    fn leg(&self) -> Option<&Leg> {
        match self {
            Side::Leg(l, _) => Some(l),
            Side::Rock(_) => None,
        }
    }
}

fn post(leg: &Leg, right: DVec3, key: (u64, u64, u64)) -> Beam {
    let a = leg.top - leg.dir * (TIMBER * 0.5);
    beam(a, leg.foot, right, TIMBER, TIMBER, key)
}

/// The left and the right end of the frame at `f`, if there is room and rock for both.
fn sides(f: &Frame, rock: &dyn Rock) -> Option<[Side; 2]> {
    let (right, up) = plumb_basis(f.tangent);
    let lean = lean_at(f, rock);
    let one = |side: f64| {
        OUT.iter().find_map(|&x| {
            let top = f.pos + f.right * (side * x) + f.up * (TIE_UNDERSIDE - TIMBER);
            if rock.solid(top) {
                let deep = [0.3, 0.6].map(|d| rock.solid(top + f.right * (side * d)));
                return deep.iter().all(|s| *s).then_some(Side::Rock(x));
            }
            // (What a plain trestle's leg would do comes first.)
            let first = (x == POST_X).then_some(lean);
            first.into_iter().chain(SPREAD).find_map(|out| {
                let dir = (right * (out * side) - up).normalize();
                let (hit, foot) = anchor(rock, top + dir * 0.1, dir, FLOOR_REACH)?;
                let deep = (top - hit).y;
                let leg = Leg {
                    top,
                    dir,
                    deep,
                    foot,
                };
                // (Its own length: one that spreads is longer than it goes down.)
                let short = top.distance(hit) <= TRESTLE_MAX + TRESTLE_SLACK;
                (short && rock.clear(&post(&leg, right, (0, 0, 0)))).then_some(Side::Leg(leg, x))
            })
        })
    };
    let both = [one(-1.0)?, one(1.0)?];
    (both[0].out() + both[1].out() <= WIDEST).then_some(both)
}

/// Whether a frame could stand at `f` as far as the track under it goes (`below`: spots of it at
/// most `apart` metres from one to the next): a leg on either side that gets down past it, and the
/// cap from one to the other, all out of its carts' way. Of the rock nothing is asked: this is for
/// whoever lays the track, before there is any.
pub(crate) fn has_room(f: &Frame, below: &[Frame], apart: f64) -> bool {
    let (right, up) = plumb_basis(f.tangent);
    let t = 0.5 * TIMBER;
    let hit = |p: DVec3| {
        below.iter().any(|g| {
            let v = p - g.pos;
            let (x, y) = (v.dot(g.right), v.dot(g.up));
            v.dot(g.tangent).abs() < 0.5 * apart + 0.3 + t
                && x.abs() < WAY.0 + t
                && (-0.1 - t..WAY.1 + t).contains(&y)
        })
    };
    let low = below.iter().map(|g| g.pos.y).fold(f64::INFINITY, f64::min);
    let deep = (f.pos.y - low + 1.0).min(TRESTLE_MAX);
    let leg = |side: f64| {
        OUT.into_iter().find(|x| {
            let top = f.pos + f.right * (side * x) + f.up * (TIE_UNDERSIDE - TIMBER);
            SPREAD.iter().any(|out| {
                let dir = (right * (out * side) - up).normalize();
                (0..=(deep / 0.4) as usize).all(|k| !hit(top + dir * (0.4 * k as f64)))
            })
        })
    };
    let (Some(l), Some(r)) = (leg(-1.0), leg(1.0)) else {
        return false;
    };
    let wide = if l + r > LEGS_APART + 0.3 { 2 } else { 1 };
    let steps = ((l + r) / 0.4) as usize;
    l + r <= WIDEST
        && (0..wide).all(|k| {
            let y = TIE_UNDERSIDE - TIMBER * (0.5 + k as f64);
            (0..=steps).all(|i| {
                let x = -l + (l + r) * i as f64 / steps as f64;
                !hit(f.pos + f.up * y + f.right * x)
            })
        })
}

/// Down a leg, where the storeys part.
fn storeys(deep: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut d = Storeys::DOWN.high;
    while d < deep - STOREY_MIN {
        out.push(d);
        d += Storeys::DOWN.high;
    }
    out
}

/// One frame.
pub(crate) fn frame(f: &Frame, rock: &dyn Rock, key: (u64, u64)) -> Built {
    let plain = trestle(f, rock, key, Storeys::DOWN, true, None, &Stand::plain());
    if plain.sound && plain.beams.iter().all(|b| rock.clear(b)) {
        return plain;
    }
    let mut out = Built::new();
    let Some(both) = sides(f, rock) else {
        out.sound = false;
        return out;
    };
    let (right, up) = plumb_basis(f.tangent);
    let along = level_along(f);
    let [l, r] = both.map(|s| s.out());
    let past = both.map(|s| if s.leg().is_some() { 0.3 } else { 0.7 });
    let cap = |y: f64, a: f64, b: f64, part: u64| {
        let c = f.pos + f.up * y;
        let (p, q) = (c + f.right * a, c + f.right * b);
        beam(p, q, f.up, TIMBER, TIMBER, (key.0, key.1, part))
    };
    let y = TIE_UNDERSIDE - TIMBER * 0.5;
    out.beams.push(cap(y, -l - past[0], r + past[1], 1));
    let wide = l + r > LEGS_APART + 0.3;
    if wide {
        // A second timber under the cap, from leg to leg.
        out.beams.push(cap(y - TIMBER, -l + 0.15, r - 0.15, 2));
    }
    for (i, side) in both.iter().enumerate() {
        let Some(leg) = side.leg() else { continue };
        let dir = if i == 0 { -1.0 } else { 1.0 };
        out.beams
            .push(post(leg, right, (key.0, key.1, 3 + i as u64)));
        out.feet.push(leg.foot);
        let foot = leg.at(leg.deep - TIMBER * 0.5);
        out.beams.push(beam(
            foot - right * 0.6,
            foot + right * 0.6,
            up,
            TIMBER,
            TIMBER * 0.8,
            (key.0, key.1, 5 + i as u64),
        ));
        if wide && leg.deep > KNEE + 0.6 {
            let head = leg.top - f.right * (dir * KNEE) - f.up * TIMBER;
            let knee = beam(
                leg.at(KNEE),
                head,
                along,
                BRACE_W,
                BRACE_W,
                (key.0, key.1, 10 + i as u64),
            );
            if rock.clear(&knee) {
                out.beams.push(knee);
            }
        }
    }
    // From leg to leg a beam at every storey and a cross in it, where no track is in between.
    if let [Some(a), Some(b)] = [both[0].leg(), both[1].leg()] {
        let deep = a.deep.min(b.deep);
        let mut levels = vec![0.0];
        for (n, d) in storeys(deep).into_iter().enumerate() {
            let (p, q) = (a.at(d) - right * TIMBER, b.at(d) + right * TIMBER);
            let girt = beam(
                p,
                q,
                up,
                TIMBER,
                TIMBER * 0.8,
                (key.0, key.1, 200 + n as u64),
            );
            if rock.clear(&girt) {
                out.beams.push(girt);
            }
            levels.push(d);
        }
        levels.push(deep);
        for (s, w) in levels.windows(2).enumerate() {
            let (hi, lo) = (w[0] + 0.3, w[1] - 0.3);
            if lo - hi < 0.8 || (s == 0 && wide) {
                continue;
            }
            let cross = [(a, b, -1.0f64), (b, a, 1.0)].map(|(p, q, dir)| {
                beam(
                    p.at(hi) + along * (0.18 * dir),
                    q.at(lo) + along * (0.18 * dir),
                    along,
                    BRACE_W,
                    BRACE_H,
                    (key.0, key.1, 300 + 2 * s as u64 + u64::from(dir > 0.0)),
                )
            });
            if cross.iter().all(|m| rock.clear(m)) {
                out.beams.extend(cross);
            }
        }
    }
    out
}

/// What ties one frame to the next: along the legs of either side a beam at every storey and a
/// brace in it, where no track is in between.
pub(crate) fn bay(f0: &Frame, f1: &Frame, rock: &dyn Rock, key: (u64, u64)) -> Vec<Beam> {
    let mut out = Vec::new();
    let (Some(a), Some(b)) = (sides(f0, rock), sides(f1, rock)) else {
        return out;
    };
    let (right, up) = plumb_basis(f0.tangent);
    for i in 0..2 {
        let (Some(p), Some(q)) = (a[i].leg(), b[i].leg()) else {
            continue;
        };
        let off = right * ((i as f64 * 2.0 - 1.0) * (TIMBER + BRACE_H) * 0.5);
        let deep = p.deep.min(q.deep);
        let mut levels = vec![0.0];
        for (n, d) in storeys(deep).into_iter().enumerate() {
            let part = (key.0, key.1, 600 + (n * 2 + i) as u64);
            let girt = beam(p.at(d) + off, q.at(d) + off, up, BRACE_H, BRACE_W, part);
            if rock.clear(&girt) {
                out.push(girt);
            }
            levels.push(d);
        }
        levels.push(deep);
        for (s, w) in levels.windows(2).enumerate() {
            let (hi, lo) = (w[0] + 0.3, w[1] - 0.3);
            if lo - hi < 0.8 {
                continue;
            }
            let (from, to) = if (key.1 + s as u64).is_multiple_of(2) {
                (hi, lo)
            } else {
                (lo, hi)
            };
            let part = (key.0, key.1, 650 + (s * 2 + i) as u64);
            let sway = beam(
                p.at(from) + off,
                q.at(to) + off,
                right,
                BRACE_W,
                BRACE_H,
                part,
            );
            if rock.clear(&sway) {
                out.push(sway);
            }
        }
    }
    out
}

/// For a tool to say why no frame stands at `f`: for its worse side, the best any leg came to.
pub fn why(f: &Frame, rock: &dyn Rock) -> &'static str {
    let (right, up) = plumb_basis(f.tangent);
    let one = |side: f64| {
        let mut best = 0;
        for x in OUT {
            let top = f.pos + f.right * (side * x) + f.up * (TIE_UNDERSIDE - TIMBER);
            if rock.solid(top) {
                let deep = [0.3, 0.6].map(|d| rock.solid(top + f.right * (side * d)));
                return if deep.iter().all(|s| *s) { 9 } else { 1 };
            }
            for out in SPREAD {
                let dir = (right * (out * side) - up).normalize();
                let Some((hit, foot)) = anchor(rock, top + dir * 0.1, dir, FLOOR_REACH) else {
                    best = best.max(2);
                    continue;
                };
                let deep = (top - hit).y;
                let leg = Leg {
                    top,
                    dir,
                    deep,
                    foot,
                };
                let free = rock.clear(&post(&leg, right, (0, 0, 0)));
                let near = deep <= TRESTLE_MAX + TRESTLE_SLACK;
                best = best.max(match (near, free) {
                    (true, true) => 9,
                    (true, false) => 5,
                    (false, true) if deep < 26.0 => 4,
                    (false, true) => 3,
                    (false, false) => 2,
                });
            }
        }
        best
    };
    match one(-1.0).min(one(1.0)) {
        9 if frame(f, rock, (0, 0)).sound => "a frame stands (a beam in a cart's way, or too few)",
        9 => "too wide",
        5 => "a track in every leg's way",
        4 => "floor 18 to 26 m under a leg",
        3 => "floor over 26 m under a leg",
        1 => "a knob of rock at the cap",
        _ => "floor deep and a track in the way",
    }
}
