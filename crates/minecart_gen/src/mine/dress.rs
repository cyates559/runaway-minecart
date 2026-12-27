//! What stands along the lines of a place beside their rails (round `mine-2`): the supports
//! that hold them, the two beams under the rails, cribs or gravel where a line lies on the
//! ground, the timber sets of its drifts, and lamps, along strangers' lines too. Worked out
//! from the rock alone, as beams and spots, for whoever draws it: the game, or a picture.
//!
//! The sizes are those of today's game (`minecart::plugins::{frames, track, ballast}`).

use glam::DVec3;

use super::lines::End;
use super::rock::{Rock, Stretches, Way, SETS};
use crate::choose::{By, Held};
use crate::density::{level_basis, BED_CLEAR_TOP};
use crate::rng::mix64;
use crate::supports::{meeting, Kind, Rock as _, Run, BEARING, SET_CAP_Y};
use crate::timber::{
    bent, stringers, Beam, CAP_HALF, FOOT_SINK, GAUGE_HALF, STRINGER_W, TIE_UNDERSIDE, TIMBER,
};
use crate::track::Frame;

/// A set's posts are this far to each side, farther where the track leans. (Where the sets
/// stand: [`super::rock::Passage::sets`].)
pub(super) const POST_X: f64 = 1.9;
/// The beam from set to set at the top of the posts, the brace under each end of the cap.
const GIRT: f64 = 0.2;
const BRACE: (f64, f64, f64, f64) = (0.6, 0.2, 0.15, 0.1);
/// Cribs under the beams of a line on the ground, every so many metres, and the tallest.
const CRIBS: f64 = 2.4;
const CRIB_MAX: f64 = 1.5;
/// The shortest stretch of gravel, and how far the beams reach into it at either end.
const GRAVEL: f64 = 6.0;
const TAPER: f64 = 1.5;
/// A beam under the rails is laid in shorter lengths where the track leaves its straight line
/// by more than this.
const BOW: f64 = 0.05;
/// How far past a beam bridge's end a stack of blocks would stand in its beams: as far as they
/// reach onto the ground, and half a block.
const SEAT: f64 = BEARING + 0.6;
/// Until a line is this far from the one it leaves, that one's timber carries both.
const CARRIED: f64 = 0.95;
/// A lamp every so many metres, how high over the rails, how deep its housing is, and how far
/// in front of it its light is on a wall and on a post.
const LAMPS: f64 = 14.0;
const LAMP_UP: f64 = 2.1;
pub const LAMP_DEEP: f64 = 0.22;
/// How far from the rails' middle a lamp's own post may stand.
const OWN_POST: [f64; 4] = [1.9, 2.2, 2.6, 3.0];
const LIGHT_IN: (f64, f64) = (1.2, 0.6);

/// A lamp: the middle of its housing's back, the way the housing is turned, and its light.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub s: f64,
    pub base: DVec3,
    pub along: DVec3,
    pub up: DVec3,
    /// Out of the wall or the post, towards the track.
    pub inward: DVec3,
    pub light: DVec3,
    /// Whether it stands in the open, on a post of its own, not in a drift or on a wall.
    pub open: bool,
}

/// What stands along one line; `f64`s are metres along it.
#[derive(Clone, Debug, Default)]
pub struct Dress {
    pub beams: Vec<(f64, Beam)>,
    /// Stacks of blocking under the beams, one under each rail: how high the ground is there
    /// over the rail plane (below 0).
    pub cribs: Vec<(f64, [f64; 2])>,
    /// The stretches on gravel.
    pub gravel: Stretches,
    /// The timber sets of its passages: where each stands, and half its width.
    pub sets: Vec<(f64, f64)>,
    pub lamps: Vec<Lamp>,
}

/// Whether a line lies on the rock itself there: on the ground, or on a ledge's shelf, with
/// or without a kerb.
fn on_rock(by: By) -> bool {
    use Kind::{LedgeBare, LedgeKerb, LedgePosts};
    matches!(
        by,
        By::Ground | By::Support(LedgeBare | LedgeKerb | LedgePosts)
    )
}

/// A timber set that stands.
struct Set {
    s: f64,
    f: Frame,
    /// How far its posts stand to each side.
    post_x: f64,
    /// Under each post, over the rail plane.
    feet: [f64; 2],
}

/// How far to the right of a line at `s` the one lies that it has just left or is about to
/// join, in metres; `None` once there is none beside it.
fn aside(rock: &Rock, line: usize, s: f64) -> Option<f64> {
    let w = &rock.ways[line];
    let f = w.at(s);
    let on = |e: End, by: f64| {
        let End::On(m, at) = e else { return None };
        let o = &rock.ways[m];
        let t = at + by;
        let v = (t >= 0.0 && t <= o.len()).then(|| o.at(t).pos - f.pos)?;
        Some(v.length() * v.dot(level_basis(f.tangent).0).signum())
    };
    let both = [on(w.from, s), on(w.to, s - w.len())];
    let near = both.into_iter().flatten();
    near.min_by(|a, b| a.abs().total_cmp(&b.abs()))
}

/// So far under the plane beside the rails the ground is another: metres.
const LOWER: f64 = 0.45;

/// Whether gravel finds its ground across all its width, or anywhere in it: another line that
/// runs lower close by may have taken it away. (User, 2026-12-26: "floating gravel".)
fn bears_gravel(rock: &Rock, line: usize, s: f64) -> bool {
    let f = rock.ways[line].at(s);
    let (right, up) = level_basis(f.tangent);
    [0.0, -1.0, 1.0].iter().any(|x| {
        let from = f.pos + right * *x + up * 0.4;
        rock.hit(from, -up, 0.4 - BED_CLEAR_TOP + LOWER).is_some()
    })
}

/// How high the ground is over the rail plane, `x` metres to the right: the plane beside the
/// rails, or what is under it where a banked track has cut deeper, or whatever rock there is.
fn ground(rock: &Rock, line: usize, s: f64, x: f64) -> Option<f64> {
    let f = rock.ways[line].at(s);
    let (right, up) = level_basis(f.tangent);
    let base = f.pos + right * x;
    let hit = (rock.hit(base + up * 0.4, -up, 3.4)).map(|h| (h - base).dot(up));
    match (rock.floor(line, s), hit) {
        (Some(p), Some(h)) if h < p - LOWER => Some(h),
        (Some(p), _) => Some(p),
        (None, h) => h,
    }
}

/// A stretch of a line: its number, and from which metre to which.
#[derive(Clone, Copy)]
struct On {
    line: usize,
    a: f64,
    b: f64,
}

impl On {
    fn has(&self, s: f64) -> bool {
        s >= self.a && s <= self.b
    }
}

fn set_key(s: f64) -> u64 {
    (s * 4.0) as u64
}

/// The timber of a set: two posts, a brace at the head of each, and the cap. `feet`: the ground
/// under each post, over the rail plane.
pub(super) fn set_beams(w: &Way, line: usize, s: f64, post_x: f64, feet: [f64; 2]) -> Vec<Beam> {
    let f = w.at(s);
    let (right, up) = level_basis(f.tangent);
    let stick = |a: DVec3, b: DVec3, up: DVec3, (w, h): (f64, f64), part: u64| Beam {
        a,
        b,
        up,
        w,
        h,
        key: (line as u64, set_key(s), part),
    };
    let cap_bottom = SET_CAP_Y - TIMBER * 0.5;
    let mut parts = Vec::new();
    for (j, side) in [-1.0f64, 1.0].into_iter().enumerate() {
        let x = side * post_x;
        parts.push(stick(
            f.pos + right * x + up * cap_bottom,
            f.pos + right * x + up * (feet[j] - FOOT_SINK * 0.5),
            right,
            (TIMBER, TIMBER),
            40 + j as u64,
        ));
        let (leg, deep, wide, bury) = BRACE;
        let face = x - side * TIMBER * 0.5;
        let p = f.pos + right * face + up * (cap_bottom - leg);
        let q = f.pos + right * (face - side * leg) + up * cap_bottom;
        let d = (q - p).normalize();
        parts.push(stick(
            p - d * bury,
            q + d * bury,
            f.tangent,
            (deep, wide),
            46 + j as u64,
        ));
    }
    let half = right * (post_x + TIMBER * 0.5);
    let cap = f.pos + up * SET_CAP_Y;
    parts.push(stick(cap - half, cap + half, up, (TIMBER, TIMBER), 42));
    parts
}

impl Dress {
    /// What stands along a line from metre `a` to metre `b`.
    pub fn of(rock: &Rock, line: usize, (a, b): (f64, f64)) -> Self {
        let b = b.min(rock.ways[line].len());
        let on = On { line, a, b };
        let mut out = Self::default();
        if b - a < 2.0 * CRIBS {
            return out;
        }
        let mut joints = out.supports(rock, on);
        out.bed(rock, on, &mut joints);
        out.rails_beams(rock, on, joints);
        let sets = out.stand_sets(rock, on);
        out.lamps(rock, on, &sets);
        out.beams.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }

    /// The timber of every support; where its frames stand.
    fn supports(&mut self, rock: &Rock, on: On) -> Vec<f64> {
        let line = on.line;
        let w = &rock.ways[line];
        let eval = |s: f64| w.at(s);
        let own = |s: f64| aside(rock, line, s).is_none_or(|x| x.abs() >= CARRIED);
        let mut joints = Vec::new();
        // The support that ended where the next one begins: its kind, that metre, and where in
        // `beams` its last frame starts.
        let mut last: Option<(Kind, f64, usize)> = None;
        for (i, h) in rock.held[line].iter().enumerate() {
            let (By::Support(kind) | By::Span(kind)) = h.by else {
                continue;
            };
            let met = last.filter(|l| (l.1 - h.s0).abs() < 0.05);
            let run = Run {
                kind,
                s0: h.s0,
                s1: h.s1,
                eval: &eval,
                rock,
                key: (line * 4096 + i) as u64,
            };
            let (pitch, n) = run.pitch();
            for k in 0..=n {
                let s = h.s0 + k as f64 * pitch;
                if !on_rock(h.by) {
                    joints.push(s);
                }
                let from = self.beams.len();
                if on.has(s) && own(s) {
                    let frame = run.frame(k).beams;
                    let was = met.filter(|_| k == 0).map(|(was, _, i)| (was, i));
                    match was {
                        // One frame where two supports meet: both used to build theirs, one in
                        // the other (fault hunt, 2026-12-25).
                        Some((was, i)) => {
                            let had = self.beams.split_off(i).into_iter().map(|b| b.1);
                            let one = meeting((was, had.collect()), (kind, frame));
                            self.beams.extend(one.into_iter().map(|b| (s, b)));
                        }
                        None => self.beams.extend(frame.into_iter().map(|b| (s, b))),
                    }
                }
                if k == n {
                    last = Some((kind, s, from));
                }
                let mid = s + 0.5 * pitch;
                if k < n && on.has(mid) && own(mid) {
                    let bay = run.bay(k).beams;
                    self.beams.extend(bay.into_iter().map(|b| (mid, b)));
                }
            }
        }
        joints
    }

    /// Where the line lies on the ground: gravel, or cribs under the two beams.
    fn bed(&mut self, rock: &Rock, on: On, joints: &mut Vec<f64>) {
        const STEP: f64 = 0.5;
        let line = on.line;
        let w = &rock.ways[line];
        let n = ((on.b - on.a) / STEP) as usize;
        let held = |s: f64| {
            (rock.held[line].iter())
                .find(|h| s >= h.s0 && s <= h.s1)
                .is_none_or(|h| on_rock(h.by))
        };
        // 2: on gravel, 1: on the ground otherwise, 0: on a support, or no rails.
        let kind: Vec<u8> = (0..=n)
            .map(|i| {
                let s = on.a + i as f64 * STEP;
                let even = rock.floor(line, s) == Some(BED_CLEAR_TOP) && !w.timbered(s);
                match held(s) && !w.is_bare(s) {
                    true if even && bears_gravel(rock, line, s) => 2,
                    true => 1,
                    false => 0,
                }
            })
            .collect();
        let mut runs: Vec<(u8, f64, f64)> = Vec::new();
        for (i, &k) in kind.iter().enumerate() {
            let s = on.a + i as f64 * STEP;
            match runs.last_mut() {
                Some(r) if r.0 == k => r.2 = s,
                _ => runs.push((k, s, s)),
            }
        }
        let count = runs.len();
        for (i, r) in runs.iter_mut().enumerate() {
            // Up to where the next begins.
            r.2 = if i + 1 == count { on.b } else { r.2 + STEP };
            if r.0 == 2 && r.2 - r.1 < GRAVEL {
                r.0 = 1;
            }
        }
        for (k, a, b) in runs {
            match k {
                2 => self.gravel.push((a, b)),
                1 => {
                    let n = ((b - a) / CRIBS).ceil().max(1.0);
                    for i in 0..n as usize {
                        let s = a + (b - a) * (i as f64 + 0.5) / n;
                        joints.push(s);
                        if aside(rock, line, s).is_none_or(|x| x.abs() >= CARRIED) {
                            self.crib(rock, line, s);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Blocking under both rails, or a bent where the ground is too far down for it.
    fn crib(&mut self, rock: &Rock, line: usize, s: f64) {
        // Not where a bridge's beams lie on the ground past its end: they carry the rails there,
        // and the blocks stood in them (fault hunt, 2026-12-25).
        let seat = |h: &Held| {
            let (By::Support(kind) | By::Span(kind)) = h.by else {
                return false;
            };
            let under_the_rails = matches!(
                kind,
                Kind::Beams | Kind::Strutted | Kind::PierRough | Kind::PierSquared
            );
            under_the_rails && s > h.s0 - SEAT && s < h.s1 + SEAT
        };
        if rock.held[line].iter().any(seat) {
            return;
        }
        let at = |x: f64| ground(rock, line, s, x);
        let (Some(l), Some(r)) = (at(-GAUGE_HALF), at(GAUGE_HALF)) else {
            return;
        };
        if TIE_UNDERSIDE - TIMBER - l.min(r) <= CRIB_MAX {
            self.cribs.push((s, [l, r]));
            return;
        }
        let f = rock.ways[line].at(s);
        let key = (line as u64, 100_000 + (s * 10.0) as u64);
        let (beams, _) = bent(&f, &|x| at(x).unwrap_or(l.min(r)), key);
        self.beams.extend(beams.into_iter().map(|b| (s, b)));
    }

    /// The two beams under the rails, from joint to joint, everywhere but on gravel.
    fn rails_beams(&mut self, rock: &Rock, on: On, mut joints: Vec<f64>) {
        let w = &rock.ways[on.line];
        let mut runs: Stretches = Vec::new();
        let mut from = on.a;
        for &(a, b) in &self.gravel {
            runs.push((from, a + if a > on.a { TAPER } else { 0.0 }));
            from = b - if b < on.b { TAPER } else { 0.0 };
        }
        runs.push((from, on.b));
        joints.sort_by(f64::total_cmp);
        for (a, b) in runs {
            let inside = joints
                .iter()
                .copied()
                .filter(|&s| s > a + 0.3 && s < b - 0.3);
            let mut ends = vec![a];
            ends.extend(inside);
            ends.push(b);
            ends.dedup_by(|x, y| (*x - *y).abs() < 0.3);
            for p in ends.windows(2).filter(|p| p[1] - p[0] > 0.05) {
                // (No rails, no beams: a jump.)
                if !w.is_bare(0.5 * (p[0] + p[1])) {
                    self.bay(rock, on.line, (p[0], p[1]));
                }
            }
        }
    }

    /// The beams of one bay, in as many lengths as the track's bend asks for.
    fn bay(&mut self, rock: &Rock, line: usize, (a, b): (f64, f64)) {
        let w = &rock.ways[line];
        let mid = 0.5 * (a + b);
        let (fa, fb, f) = (w.at(a), w.at(b), w.at(mid));
        let bow = [-GAUGE_HALF, GAUGE_HALF].map(|x| {
            let under = |f: &Frame| f.pos + f.right * x + f.up * TIE_UNDERSIDE;
            (under(&f) - (under(&fa) + under(&fb)) * 0.5).length()
        });
        if bow[0].max(bow[1]) > BOW && b - a > 1.0 {
            self.bay(rock, line, (a, mid));
            self.bay(rock, line, (mid, b));
            return;
        }
        // Not where one would lie in a beam of the line this one has just left.
        let beside = aside(rock, line, mid);
        let taken = |side: f64| {
            beside.is_some_and(|x| {
                [-GAUGE_HALF, GAUGE_HALF]
                    .into_iter()
                    .any(|r| (x + r - side * GAUGE_HALF).abs() < STRINGER_W)
            })
        };
        let key = (line as u64, 200_000 + (mid * 10.0) as u64);
        let two = stringers(&fa, &fb, key);
        for (side, beam) in [-1.0, 1.0].into_iter().zip(two) {
            if !taken(side) {
                self.beams.push((mid, beam));
            }
        }
    }

    /// The sets of a line's flat passages, with the beams from one to the next.
    fn stand_sets(&mut self, rock: &Rock, on: On) -> Vec<Set> {
        let line = on.line;
        let mut out = Vec::new();
        for p in rock.passages[line].iter().filter(|p| p.flat) {
            let mut last: Option<Set> = None;
            // (Not in the doorway at either end of what is shown.)
            let shown = |s: &f64| *s > on.a + 1.0 && *s < on.b - 1.0;
            for s in p.sets().filter(shown) {
                let set = self.set(rock, line, s, p.half);
                if let (Some(a), Some(b)) = (&last, &set) {
                    self.girts(&rock.ways[line], line, a, b);
                }
                out.extend(last.take());
                last = set;
            }
            out.extend(last);
        }
        out
    }

    /// The beams from the head of a set's posts to the next one's.
    fn girts(&mut self, w: &Way, line: usize, a: &Set, b: &Set) {
        let y = SET_CAP_Y - TIMBER * 0.5 - GIRT * 0.5;
        for (j, x) in [-a.post_x, a.post_x].into_iter().enumerate() {
            let head = |f: &Frame, x: f64| {
                let (right, up) = level_basis(f.tangent);
                f.pos + right * x + up * y
            };
            // In a bend the straight beam would run into the wall on the inner side: it lies
            // that much further in on the posts.
            let mid = w.at(0.5 * (a.s + b.s));
            let straight = 0.5 * (head(&a.f, x) + head(&b.f, x));
            let into = (straight - head(&mid, x)).dot(level_basis(mid.tangent).0) * x.signum();
            let x = x - x.signum() * into.clamp(0.0, 0.5 * TIMBER);
            let at = |f: &Frame, out: f64| head(f, x) + f.tangent * out;
            self.beams.push((
                0.5 * (a.s + b.s),
                Beam {
                    a: at(&a.f, 0.5 * TIMBER),
                    b: at(&b.f, -0.5 * TIMBER),
                    up: level_basis(a.f.tangent).1,
                    w: GIRT,
                    h: GIRT,
                    key: (line as u64, set_key(a.s), 44 + j as u64),
                },
            ));
        }
    }

    /// One set, if the rock lies on it (a piece of rock that hung in the air is gone) and
    /// there is room for it.
    fn set(&mut self, rock: &Rock, line: usize, s: f64, half: f64) -> Option<Set> {
        let post_x = half - 0.5 * TIMBER;
        let w = &rock.ways[line];
        let f = w.at(s);
        let (right, up) = level_basis(f.tangent);
        // Its own posts' ground: the plane beside the rails, or the rock under them.
        let foot = |x: f64| {
            let solid = |y: f64| rock.solid(f.pos + right * x + up * y);
            // (Not a thin lip of rock with air under it.)
            let ground =
                |y: &f64| !solid(y + 0.1) && [0.0, 0.15, 0.3, 0.5].iter().all(|d| solid(y - d));
            let down = (0..36).map(|k| 1.0 - 0.1 * k as f64);
            { down }.find(ground).or(rock.floor(line, s))
        };
        let feet = [foot(-post_x)?, foot(post_x)?];
        let parts = set_beams(w, line, s, post_x, feet);
        if !rock.rests_on_a_set(line, s) || !parts.iter().all(|b| rock.free(b, line, (s, s))) {
            return None;
        }
        self.beams.extend(parts.into_iter().map(|b| (s, b)));
        self.sets.push((s, half));
        Some(Set { s, f, post_x, feet })
    }

    /// The lamps: on a set's post, on a wall close by, on the end of a support's beam, or on
    /// a post of their own in the ground.
    fn lamps(&mut self, rock: &Rock, on: On, sets: &[Set]) {
        let line = on.line;
        let w = &rock.ways[line];
        let mut k = 0;
        loop {
            let s = 0.5 * LAMPS + LAMPS * k as f64;
            k += 1;
            if s > on.b - 1.0 {
                return;
            }
            if s < on.a + 1.0 {
                continue;
            }
            // The line it has just left lights both.
            if w.is_bare(s) || aside(rock, line, s).is_some_and(|x| x.abs() < 3.0) {
                continue;
            }
            // Turn about, and strangers' lines not all alike.
            let first = mix64(rock.seed ^ line as u64) & 1 == 0;
            let side = if (k % 2 == 0) == first { 1.0 } else { -1.0 };
            let one = |side: f64| self.lamp(rock, line, s, side, sets);
            if let Some((lamp, post)) = one(side).or_else(|| one(-side)) {
                self.lamps.push(lamp);
                self.beams.extend(post.map(|b| (lamp.s, b)));
            }
        }
    }

    fn lamp(
        &self,
        rock: &Rock,
        line: usize,
        s: f64,
        side: f64,
        sets: &[Set],
    ) -> Option<(Lamp, Option<Beam>)> {
        let w = &rock.ways[line];
        let hung = |s: f64, base: DVec3, along: DVec3, up: DVec3, inward: DVec3, on: f64| Lamp {
            s,
            base,
            along,
            up,
            inward,
            light: base + inward * (LAMP_DEEP + on),
            open: false,
        };
        let near = sets.iter().filter(|t| (t.s - s).abs() <= 0.5 * SETS + 0.1);
        if let Some(t) = near.min_by(|a, b| (a.s - s).abs().total_cmp(&(b.s - s).abs())) {
            let (right, up) = level_basis(t.f.tangent);
            let x = side * (t.post_x - TIMBER * 0.5);
            let base = t.f.pos + right * x + up * LAMP_UP;
            let high = LAMP_UP - t.feet[usize::from(side > 0.0)];
            debug_assert!(high > 1.0);
            return Some((
                hung(t.s, base, t.f.tangent, up, -right * side, LIGHT_IN.1),
                None,
            ));
        }
        let f = w.at(s);
        let (right, up) = level_basis(f.tangent);
        // A wall: as flat as today's lamps ask for, behind the housing's corners too.
        let eye = f.pos + up * LAMP_UP;
        let toward = right * side;
        if let Some(hit) = rock.hit(eye, toward, 3.6) {
            let far = (hit - eye).dot(toward);
            let uneven = [(0.13, 0.16), (0.13, -0.16), (-0.13, 0.16), (-0.13, -0.16)]
                .into_iter()
                .map(|(a, b)| {
                    let from = eye + f.tangent * a + up * b;
                    (rock.hit(from, toward, 4.6)).map_or(1.0, |h| (h - from).dot(toward) - far)
                })
                .fold(0.0, |m: f64, v| m.max(v.abs()));
            if uneven < 0.3 && far > 1.4 {
                let base = hit - toward * 0.03;
                return Some((hung(s, base, f.tangent, up, -toward, LIGHT_IN.0), None));
            }
        }
        // A beam of a support across under the ties, from one side of the track to the other.
        let on = (self.beams.iter()).filter(|(t, _)| (t - s).abs() < 3.0);
        let on = on.filter_map(|(t, b)| {
            let f = w.at(*t);
            let at = |p: DVec3| {
                let d = p - f.pos;
                (d.dot(f.right), d.dot(f.up), d.dot(f.tangent))
            };
            let (p, q) = (at(b.a), at(b.b));
            let (l, r) = if p.0 < q.0 { (p, q) } else { (q, p) };
            let top = |p: (f64, f64, f64)| (p.1 + b.h * 0.5 - TIE_UNDERSIDE).abs() < 0.05;
            let across = l.0 < -1.0 && r.0 > 1.0 && top(l) && top(r) && (l.2 - r.2).abs() < 0.2;
            across.then_some((*t + 0.5 * (l.2 + r.2), l.0, r.0))
        });
        let beam = on.min_by(|a, b| (a.0 - s).abs().total_cmp(&(b.0 - s).abs()));
        if let Some((t, l, r)) = beam {
            let f = w.at(t);
            let x = if side > 0.0 {
                r.min(CAP_HALF) - 0.1
            } else {
                l.max(-CAP_HALF) + 0.1
            };
            let foot = f.pos + f.right * x + f.up * (TIE_UNDERSIDE - 0.12);
            // Leaning with the bank it stands on.
            let lean = (f.up.dot(up), f.up.dot(right));
            if let Some(lamp) = self.posted(rock, line, t, side, foot, lean) {
                return Some(lamp);
            }
        }
        if crate::supports::tried().lamps {
            if let Some(lamp) = self.on_cap(rock, line, s, side) {
                return Some(lamp);
            }
        }
        // In the ground, as near as the line leaves room.
        OWN_POST.iter().find_map(|x| {
            let from = f.pos + right * (side * x) + up * 0.5;
            let hit = rock.hit(from, -DVec3::Y, 2.5)?;
            // (Not on a thin lip of rock with air under it, as for a set's post.)
            if ![0.15, 0.3, 0.5, 0.8]
                .iter()
                .all(|d| rock.solid(hit - DVec3::Y * d))
            {
                return None;
            }
            let foot = hit - DVec3::Y * 0.5;
            self.posted(rock, line, s, side, foot, (1.0, 0.0))
        })
    }

    /// (Round `rock-support`.) A lamp's post on the nearest timber that lies across under the
    /// track: bolted to its end, or standing on it where it goes on. (Inside the end of a
    /// trestle's cap, as above, it is 8 cm too near the cart.)
    fn on_cap(&self, rock: &Rock, line: usize, s: f64, side: f64) -> Option<(Lamp, Option<Beam>)> {
        const OUT: f64 = CAP_HALF + 0.09;
        let w = &rock.ways[line];
        let near = (self.beams.iter()).filter(|(t, _)| (t - s).abs() < 5.0);
        let mut ends: Vec<(f64, f64, f64)> = near
            .filter_map(|(t, b)| {
                let f = w.at(*t);
                let at = |p: DVec3| {
                    let d = p - f.pos;
                    [d.dot(f.right), d.dot(f.up), d.dot(f.tangent)]
                };
                let (p, q) = (at(b.a), at(b.b));
                let (far, near) = if (p[0] - q[0]) * side > 0.0 {
                    (p, q)
                } else {
                    (q, p)
                };
                let under = TIE_UNDERSIDE - (far[1] + b.h * 0.5);
                let across = near[0] * side < -1.0
                    && far[0] * side > CAP_HALF - 0.05
                    && (-0.05..0.9).contains(&under)
                    && (p[1] - q[1]).abs() < 0.1
                    && (p[2] - q[2]).abs() < 0.2;
                let on = far[0] * side > OUT + 0.12;
                let foot = if on { b.h * 0.5 - 0.02 } else { -0.12 };
                across.then_some((*t + far[2], far[1] + foot, (*t - s).abs()))
            })
            .collect();
        ends.sort_by(|a, b| a.2.total_cmp(&b.2).then(b.1.total_cmp(&a.1)));
        ends.into_iter().find_map(|(t, y, _)| {
            let f = w.at(t);
            let (right, up) = level_basis(f.tangent);
            let foot = f.pos + f.right * (side * OUT) + f.up * y;
            // Plumb; only where that is too near the cart, leaning a little with the bank.
            let bank = (f.up.dot(up), f.up.dot(right));
            (self.posted(rock, line, t, side, foot, (1.0, 0.0))).or_else(|| {
                let post = || self.posted(rock, line, t, side, foot, bank);
                (bank.1.abs() < 0.2).then(post).flatten()
            })
        })
    }

    /// A lamp on a post of its own, if there is room for it: its foot, and how far it leans
    /// (cosine and sine).
    fn posted(
        &self,
        rock: &Rock,
        line: usize,
        s: f64,
        side: f64,
        foot: DVec3,
        (cos, sin): (f64, f64),
    ) -> Option<(Lamp, Option<Beam>)> {
        let f = rock.ways[line].at(s);
        let (right, _) = level_basis(f.tangent);
        let flat = DVec3::Y.cross(right).normalize();
        let (out, high) = (right * cos - DVec3::Y * sin, DVec3::Y * cos + right * sin);
        let tall = LAMP_UP - (foot - f.pos).dot(high);
        let post = Beam {
            a: foot + high * (tall + 0.25),
            b: foot,
            up: out,
            w: 0.16,
            h: 0.16,
            key: (line as u64, 9000 + (s * 10.0) as u64, 50),
        };
        let base = foot + high * tall - out * (side * 0.08);
        if !rock.well_clear(&post) || rock.solid(base - out * (side * 0.8)) {
            return None;
        }
        let inward = -out * side;
        let lamp = Lamp {
            s,
            base,
            along: -flat,
            up: high,
            inward,
            light: base + inward * (LAMP_DEEP + LIGHT_IN.1),
            open: true,
        };
        Some((lamp, Some(post)))
    }
}
