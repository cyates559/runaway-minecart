//! What lies in the way on the lines of a place (round `mine-obstacles`): the user's picked
//! obstacles, laid last, on lines that stay as they are. By the seed and the place alone.
//!
//! - **On a highway's closed lane**, in place of some of the buffer stops: a boulder behind a
//!   stop, or a boulder with nothing before it.
//! - **In place of some bare boulders and plain stops**, on a closed lane or at a dead end choice:
//!   a cart full of TNT ([`tnt`], round `tnt-cart`). Nothing ever warns of it.
//! - **On single track**: a rail missing, or rocks fallen on one rail, to be passed on two wheels.
//!
//! The rules are the released game's (`track::planner`, `place_gap`) and the user's: seen in time
//! to lean; in a bend only on its outer side, so that one leans the way the bend asks for; from
//! the side nothing but where the track runs through rock; clear of switches.

use glam::DVec3;

use super::highlights::Highlight;
use super::lines::{speed_at, Dug, End};
use super::places::{draws, Kind};
use super::rock::Rock;
use crate::maths::{atan2, len2};
use crate::rng::Rng;
use crate::supports::Rock as _;
use crate::tnt::TntCart;
use crate::track::{
    curve_outer_side, eval_samples_alike, holds_on_two, tilt_steady, Band, Boulder, Closed, Fallen,
    Frame, Hazard, InWay, Mangled, RailEnd, Sample, Side, SpeedModel, Stop, Thing, Turtle,
    TurtleState,
};
use crate::yard::lanes::STOPS_AT;

/// One thing on a line, its metres those of the line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    /// It closes the line; the metre is that of [`Dug::stops`].
    Closed(Stop),
    /// One gets past it on two wheels.
    Passed(InWay),
}

impl What {
    /// The metre by which it belongs to a stretch of the line.
    pub fn at(&self) -> f64 {
        match self {
            What::Closed(s) => s.z,
            What::Passed(w) => w.z0,
        }
    }
    /// As the cart meets it, metres along the line.
    pub fn hazards(&self) -> Vec<Hazard> {
        match self {
            What::Closed(s) => s.hazards().collect(),
            What::Passed(w) => w.hazard().into_iter().collect(),
        }
    }
}

/// How often and how hard, from the top to deep down (1,200 m and more).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Often {
    /// Of a highway's closed lanes: the share with a boulder behind the stop, and with a bare one.
    pub warned: (f64, f64),
    pub bare: (f64, f64),
    /// Of the bare boulders, and of the plain stops, the share that is a cart full of TNT
    /// instead, however deep; and the share of those carts that was knocked off the rails.
    pub tnt: (f64, f64),
    pub off: f64,
    /// Metres of single track from one thing to the next, where there is room for one.
    pub every: (f64, f64),
}

impl Default for Often {
    fn default() -> Self {
        Self {
            warned: (0.3, 0.3),
            bare: (0.3, 0.4),
            tnt: (0.4, 0.3),
            off: 0.25,
            every: (200.0, 110.0),
        }
    }
}

/// Seconds a thing is seen before the lean for it has to begin, and those the lean takes.
const SEEN: (f64, f64) = (3.0, 1.2);
const LEAN: f64 = 0.8;
/// Seconds of track without a choice before a thing on two wheels, for whoever has just come
/// out of a switch, and after it, to come down again before the next one.
const AFTER_SWITCH: f64 = 2.0;
const BEFORE_SWITCH: f64 = 2.0;
/// Seconds before rocks in which the wheels come up, and after anything in which they come down.
const UP: f64 = 1.0;
const DOWN: f64 = 1.2;
/// The most the track may pull to a side in the latter, degrees.
const PULL: f64 = 30.0;
/// Seconds to its line's end: where it runs onto another one, and to a door (behind which the
/// next line is straight at first).
const ONTO: f64 = 1.0;
const TO_DOOR_AFTER: f64 = 0.3;
/// The tube through which it has to be seen: a passage's, about its middle.
pub(super) const TUBE: (f64, f64) = (2.9, 1.7);
/// Rocks and boulders lie on rock at most this far under the rails, metres.
const GROUND: f64 = 1.6;
/// A cart full of TNT has its spill on the ground: that is nearer, all round it, from so many
/// metres before its near end to so many past it. One that is off the rails stands in the bed.
const TNT_GROUND: f64 = 0.9;
const TNT_BED: f64 = 0.6;
const TNT_ROUND: (f64, f64) = (1.2, 2.0);
/// A boulder and its rails reach so far past the metre at which its lane is closed.
pub(super) const BOULDER: f64 = 9.0;
/// Metres of track behind the buffer stop of a dead end choice.
pub(super) const BEHIND_STOP: f64 = 3.0;
/// How long: a missing rail from the top to deep down, and a fall of rock.
const GAP: (f64, f64) = (6.0, 10.0);
const ROCKS: f64 = 6.0;
/// How far on room for rocks is looked for before a rail is missing instead, metres.
const ROCKS_LOOK: f64 = 250.0;
/// No line joins so few metres before rocks: its last bend pushes the cart about while it is
/// being tilted, and whoever came that way hardly got past them.
const JOINED: f64 = 30.0;
/// Two things on two wheels are this far apart at the least, metres.
const APART: f64 = 80.0;
/// How near another line may be: to a missing rail, to rocks (a slide reaches 3.25 m).
const NEAR: (f64, f64) = (4.0, 6.0);
/// Slowest and fastest one comes to a line, over the usual speed there.
const COMES: (f64, f64) = (0.85, 1.12);

/// How deep it is for the difficulty: 0 at 200 m and above, 1 at 1,200 m and below.
pub fn deep(depth: f64) -> f64 {
    ((depth - 200.0) / 1000.0).clamp(0.0, 1.0)
}

fn between(of: (f64, f64), d: f64) -> f64 {
    of.0 + (of.1 - of.0) * d
}

/// Metres of straight track known before a door, of the line that comes to it from the place
/// behind ([`super::lines`]: no line bends nearer to its door).
const TO_DOOR: f64 = 12.0;

/// The rails of all lines of a place.
pub struct Rails<'a> {
    dug: &'a Dug,
    samples: Vec<Vec<Sample>>,
}

impl<'a> Rails<'a> {
    pub fn of(dug: &'a Dug) -> Self {
        let laid = |l: &super::lines::Line| {
            let mut at = TurtleState { s: 0.0, ..l.start };
            let mut samples: Vec<Sample> = Vec::new();
            for p in &l.pieces {
                let (s, end) = Turtle::integrate(at, p);
                samples.extend(s.into_iter().skip(usize::from(!samples.is_empty())));
                at = end;
            }
            samples
        };
        let samples = dug.lines.iter().map(laid).collect();
        Self { dug, samples }
    }

    /// Every way there is to a metre of a line, back over this many metres: spots of the rail
    /// plane a metre apart, the nearest first. A way that begins in a door before that ends
    /// there, [`TO_DOOR`] behind it.
    fn back(&self, line: usize, s: f64, far: f64) -> Vec<Vec<DVec3>> {
        let mut done = Vec::new();
        let mut open = vec![(line, s, Vec::new())];
        while let Some((n, s, mut way)) = open.pop() {
            let mut at = s;
            loop {
                if way.len() as f64 > far {
                    done.push(way);
                    break;
                }
                // Whoever joins here comes this way too.
                for (k, l) in self.dug.lines.iter().enumerate().filter(|x| x.0 != n) {
                    if matches!(l.to, End::On(m, x) if m == n && x <= at && x > at - 1.0) {
                        open.push((k, l.len, way.clone()));
                    }
                }
                let rail = &self.samples[n];
                if at < 0.0 {
                    match self.dug.lines[n].from {
                        End::On(m, x) => open.push((m, x + at, way)),
                        _ => {
                            let f = rail[0].frame;
                            way.extend(
                                (0..TO_DOOR as usize).map(|k| f.pos + f.tangent * (at - k as f64)),
                            );
                            done.push(way);
                        }
                    }
                    break;
                }
                way.push(eval_samples_alike(rail, at).pos);
                at -= 1.0;
            }
        }
        done
    }

    /// Where whoever comes to a metre of a line is `far` metres before it, on every way there is
    /// (none for a way that is not known so far back).
    pub fn before(&self, line: usize, s: f64, far: f64) -> Vec<DVec3> {
        let ways = self.back(line, s, far);
        ways.iter()
            .filter_map(|w| w.get(far as usize).copied())
            .collect()
    }

    /// Whether what lies at a metre of a line is seen from `far` metres before it on every way
    /// one comes there: along the passage, or through the open of a hollow.
    pub fn seen(&self, line: usize, s: f64, far: f64) -> bool {
        self.back(line, s, far).iter().all(|way| {
            let n = far as usize;
            if way.len() <= n {
                return false;
            }
            let (it, eye) = (way[0] + DVec3::Y * 0.3, way[n] + DVec3::Y * 2.0);
            (1..n).all(|k| {
                let p = eye.lerp(it, k as f64 / n as f64);
                let near = |a: &DVec3| (*a + DVec3::Y * TUBE.1).distance(p) < TUBE.0;
                (self.dug.kind != Kind::Tunnels && self.dug.heart.holds(p))
                    || way[..=n].iter().any(near)
            })
        })
    }
}

/// A line as it is asked for room.
pub struct Track<'a> {
    rails: &'a Rails<'a>,
    dug: &'a Dug,
    line: usize,
    samples: &'a [Sample],
    bands: Vec<Band>,
    /// Where others leave it, and where they join it.
    leave: Vec<f64>,
    join: Vec<f64>,
}

/// Room for one thing: which sides it may be on, and whether rocks may lie there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    /// Either side (`None`) or this one.
    pub side: Option<Side>,
    pub rocks: bool,
    /// Whether a slide may, which reaches far to the side.
    pub slide: bool,
}

impl<'a> Track<'a> {
    pub fn of(rails: &'a Rails<'a>, line: usize) -> Self {
        let (dug, samples) = (rails.dug, &rails.samples[line][..]);
        let u = speed_at(-dug.lines[line].start.pos.y);
        let start = Band {
            lo: COMES.0 * u,
            hi: COMES.1 * u,
        };
        let bands = SpeedModel::default().integrate(samples, start, 1.0);
        let on = |e: End| match e {
            End::On(m, s) if m == line => Some(s),
            _ => None,
        };
        Self {
            rails,
            dug,
            line,
            samples,
            bands,
            // (Where a dead end choice ends likewise: nothing to lean for by it.)
            leave: (dug.lines.iter().filter_map(|x| on(x.from)))
                .chain(
                    dug.dead
                        .iter()
                        .filter(|x| x.line == line)
                        .filter_map(|_| dug.stops.iter().find(|s| s.0 == line).map(|s| s.1)),
                )
                .collect(),
            join: dug.lines.iter().filter_map(|x| on(x.to)).collect(),
        }
    }

    fn i(&self, s: f64) -> usize {
        (self.samples.partition_point(|x| x.s < s)).min(self.samples.len() - 1)
    }
    pub fn depth(&self, s: f64) -> f64 {
        -self.samples[self.i(s)].frame.pos.y
    }

    /// From how many metres before it something at `s` has to be seen: a missing rail, or rocks,
    /// for which one leans further.
    pub fn seen_from(&self, s: f64, rocks: bool) -> f64 {
        let lean = if rocks { LEAN } else { 0.0 };
        (between(SEEN, deep(self.depth(s))) + lean) * self.bands[self.i(s)].hi
    }

    /// Whether there is room for something from `s0` to `s1`.
    pub fn room(&self, s0: f64, s1: f64) -> Option<Room> {
        let (room, against) = self.asked(s0, s1, true);
        room.filter(|_| against == 0)
    }

    /// The room there would be, and every rule against it, a bit each ([`RULES`]); with `first`
    /// no more is asked once one is.
    pub fn asked(&self, s0: f64, s1: f64, first: bool) -> (Option<Room>, u32) {
        let l = &self.dug.lines[self.line];
        let (i0, i1) = (self.i(s0), self.i(s1));
        let v = self.bands[i0].hi;
        let mut against = 0;
        let mut rule = |bit: u32, broken: bool| {
            against |= u32::from(broken) << bit;
            broken && first
        };
        let after = match l.to {
            End::On(..) => ONTO,
            _ => TO_DOOR_AFTER,
        };
        // (Out of a switch one comes from a choice, through a door from track nobody knows here.)
        let before = match l.from {
            End::On(..) => AFTER_SWITCH,
            _ => 0.5,
        };
        if rule(0, s0 < before * v || s1 + after * v > l.len) {
            return (None, against);
        }
        let split = |x: &f64| *x > s0 - AFTER_SWITCH * v && *x < s1 + BEFORE_SWITCH * v;
        if rule(1, self.leave.iter().any(split)) {
            return (None, against);
        }
        // Not in a flight, nor where one lands or is about to leave the rails.
        let taken = |a: f64, b: f64| b > s0 - 1.6 * v && a < s1 + 1.0 * v;
        let mut own = self.dug.lanes.iter().filter(|x| x.line == self.line);
        let flies = |h| {
            matches!(
                h,
                Highlight::Jump | Highlight::Hump | Highlight::Plunge | Highlight::Corkscrew
            )
        };
        let busy = l.highlight.is_some_and(|(h, a, b)| flies(h) && taken(a, b))
            || l.small
                .iter()
                .any(|(_, a, b)| *b > s0 - 0.5 * v && *a < s1 + 0.3 * v)
            || own.any(|x| x.to > s0 - AFTER_SWITCH * v && x.from < s1 + BEFORE_SWITCH * v);
        if rule(2, busy) {
            return (None, against);
        }
        // Steady under it, from where the wheels come up to where they are down again.
        let from = self.i(s0 - UP * v).min(i0.saturating_sub(32));
        let to = (i1 + 16).min(self.samples.len());
        let model = SpeedModel::default();
        let steady = |from: usize| tilt_steady(&model, self.samples, &self.bands, from..to);
        // (Nor may it pull hard to a side while the wheels come down: that throws the cart over.)
        let down = self.i(s1 + DOWN * v);
        let pulls = |i: usize| {
            let (r, u) = model.specific_force(&self.samples[i].frame, self.bands[i].hi);
            atan2(r, -u).abs() > PULL.to_radians()
        };
        if rule(3, !steady(i0.saturating_sub(32)) || (i1..=down).any(pulls)) {
            return (None, against);
        }
        let bend = curve_outer_side(self.samples, i0.saturating_sub(32), down);
        if rule(4, bend.is_none()) {
            return (None, against);
        }
        let side = bend.flatten();
        let sides = side.map_or(vec![Side::Left, Side::Right], |s| vec![s]);
        let holds = |deg: &[f64]| {
            let on = i0.saturating_sub(8)..to;
            let one =
                |s: &Side| holds_on_two(&model, self.samples, &self.bands, on.clone(), *s, deg);
            sides.iter().all(one)
        };
        if rule(5, !holds(&[7.0, 15.0, 30.0])) {
            return (None, against);
        }
        // Another line beside it: its ties, or its cart, would be in what lies here.
        let own: Vec<DVec3> = (self.samples[i0..=i1].iter().step_by(4))
            .map(|x| x.frame.pos)
            .collect();
        let off = |w: &super::lines::Laid| {
            let level = own.iter().filter(|p| (w.at.y - p.y).abs() < 4.0);
            level
                .map(|p| len2(w.at.x - p.x, w.at.z - p.z))
                .fold(f64::INFINITY, f64::min)
        };
        let others = self.dug.lines.iter().enumerate();
        let beside = others
            .filter(|(n, _)| *n != self.line)
            .flat_map(|(_, l)| &l.way)
            .map(off)
            .fold(f64::INFINITY, f64::min);
        if rule(6, beside < NEAR.0) {
            return (None, against);
        }
        // (The dearest question last.)
        if rule(
            7,
            !self.rails.seen(self.line, s0, self.seen_from(s0, false)),
        ) {
            return (None, against);
        }
        // Rocks fall from a wall or a roof that is near: in a passage, not in a hollow.
        let walled = self.dug.kind == Kind::Tunnels
            || [i0, (i0 + i1) / 2, i1]
                .iter()
                .all(|&i| !self.dug.heart.holds(self.samples[i].frame.pos));
        let joined = |x: &f64| *x > s0 - JOINED && *x < s1;
        let rocks = walled
            && !self.join.iter().any(joined)
            && curve_outer_side(self.samples, from, to)
                .is_some_and(|s| s == side || side.is_some() && s.is_none())
            && steady(from)
            && holds(&[25.0, 40.0])
            && self.rails.seen(self.line, s0, self.seen_from(s0, true));
        let slide = rocks && beside >= NEAR.1;
        (Some(Room { side, rocks, slide }), against)
    }
}

/// The rules of [`Track::asked`], in the order of their bits.
pub const RULES: [&str; 8] = [
    "ends of the line",
    "a switch",
    "a flight, a hop, a highway",
    "the tilt changes",
    "bends both ways",
    "no holding it on two wheels",
    "another line beside it",
    "not seen",
];

/// What of all that is laid stays now that the rock is dug. [`laid`] knows only where the lines
/// run and a hollow is meant to be; how the rock comes out, and what bears a track, is known
/// after it:
///
/// - what rock hides until it is too late to lean goes;
/// - where rocks were laid on a bridge a rail is missing instead (nothing comes from the side
///   there), and a boulder there, or one that is hidden, is a plain buffer stop with its lantern;
///   so is a cart full of TNT, and one with no bed to stand in is on its rails.
pub fn fair(dug: &Dug, rock: &Rock) -> Vec<(usize, What)> {
    if dug.in_way.is_empty() {
        return Vec::new();
    }
    let rails = Rails::of(dug);
    let one = |&(line, what): &(usize, What)| {
        let seen = |s: f64, far: f64| {
            let it = rock.ways[line].at(s).pos + DVec3::Y * 0.3;
            rails.before(line, s, far).iter().all(|p| {
                let eye = *p + DVec3::Y * 2.0;
                let far = eye.distance(it) - 0.5;
                far <= 0.0 || rock.hit(eye, (it - eye).normalize(), far).is_none()
            })
        };
        let what = match what {
            What::Closed(s) => {
                let choice = dug.dead.iter().find(|x| x.line == line);
                let far = choice.map_or(STOPS_AT, |x| x.seen);
                let round = |deep: f64| {
                    let (a, b) = ((s.z - TNT_ROUND.0).max(0.0), s.z + TNT_ROUND.1);
                    grounded(rock, line, (a, b), 1.0, deep)
                };
                let (s, lies) = match s.what {
                    Closed::Tnt(cart) => {
                        let off = cart.off && round(TNT_BED);
                        let what = Closed::Tnt(TntCart { off, ..cart });
                        (Stop { what, ..s }, round(TNT_GROUND))
                    }
                    Closed::Boulder { .. } => {
                        (s, grounded(rock, line, (s.z, s.z + BOULDER), 0.7, GROUND))
                    }
                    Closed::Stop | Closed::RailsEnd(_) => (s, true),
                };
                let good = lies && seen(s.z, far);
                What::Closed(if good { s } else { Stop::at(s.z, 0.0) })
            }
            What::Passed(w) => {
                let track = Track::of(&rails, line);
                let (rocks, w) = match w.thing {
                    Thing::Rocks { side, .. }
                        if !grounded(rock, line, (w.z0, w.z1), 0.7, GROUND) =>
                    {
                        let thing = Thing::Gap {
                            side,
                            ends: None,
                            timber: None,
                        };
                        (false, InWay { thing, ..w })
                    }
                    Thing::Rocks { .. } => (true, w),
                    Thing::Gap { .. } => (false, w),
                };
                if !seen(w.z0, track.seen_from(w.z0, rocks)) {
                    return None;
                }
                What::Passed(w)
            }
        };
        Some((line, what))
    };
    dug.in_way.iter().filter_map(one).collect()
}

/// Whether there is rock under a track all along, at most `deep` under the rails, from metre to
/// metre and so far to both sides.
fn grounded(rock: &Rock, line: usize, (a, b): (f64, f64), wide: f64, deep: f64) -> bool {
    let way = &rock.ways[line];
    let n = ((b - a) / 0.5).ceil() as usize;
    let spots = (0..=n).map(|k| way.at((a + 0.5 * k as f64).min(way.len())));
    let under = |f: Frame| {
        let solid = |x: f64, y: f64| rock.solid(f.pos + f.right * x - f.up * y);
        [-wide, 0.0, wide]
            .iter()
            .all(|x| (3..=(deep * 10.0).round() as usize).any(|k| solid(*x, 0.1 * k as f64)))
    };
    spots.into_iter().all(under)
}

/// What lies on the lines of a place.
pub fn laid(seed: u64, dug: &Dug, often: &Often) -> Vec<(usize, What)> {
    let mut out = Vec::new();
    let mut r = draws(seed, dug.id, 90);
    let d = deep(-dug.heart.c.y);
    for &(line, z) in &dug.stops {
        // (Drawn whether it is used or not: what one lane gets hangs on no other.)
        let (luck, big, rails) = (r.range(0.0, 1.0), r.chance(0.5), r.below(3) as usize);
        let (warned, bare) = (between(often.warned, d), between(often.bare, d));
        // A boulder falls from a roof onto a bed, not onto a bridge over a hollow.
        // (What a dead end choice ends at was said when it was laid.)
        if let Some(what) = dug.dead.iter().find(|x| x.line == line).map(|x| x.what) {
            if what != Closed::Stop {
                out.push((line, What::Closed(Stop { z, x: 0.0, what })));
            }
            continue;
        }
        if dug.kind != Kind::Tunnels || luck >= warned + bare {
            continue;
        }
        let boulder = Boulder {
            across_cm: if big { Boulder::BIG } else { Boulder::SMALL },
            rails: Mangled::ALL[rails],
        };
        let what = Closed::Boulder {
            boulder,
            warned: luck < warned,
        };
        out.push((line, What::Closed(Stop { z, x: 0.0, what })));
    }
    let rails = Rails::of(dug);
    for line in (0..dug.lines.len()).filter(|&n| !dug.lines[n].change) {
        let mut r = Rng::from_key(crate::rng::child_id(
            draws(seed, dug.id, 91).next_u64(),
            line as u64,
        ));
        passed(&mut r, &rails, line, often, &mut out);
    }
    tnt(seed, dug, often, &mut out);
    out
}

/// Puts carts full of TNT where a bare boulder or a plain stop closes a line. Chosen last and by
/// numbers of their own, so that everything else lies where it lay without them.
fn tnt(seed: u64, dug: &Dug, often: &Often, out: &mut Vec<(usize, What)>) {
    let mut r = draws(seed, dug.id, 94);
    for &(line, z) in &dug.stops {
        // (Drawn whether it is used or not, as above.)
        let (luck, off, seed) = (r.unit(), r.chance(often.off), r.next_u64());
        let shut =
            |x: &&mut (usize, What)| x.0 == line && matches!(x.1, What::Closed(s) if s.z == z);
        let own = out.iter_mut().find(shut);
        let share = match own.as_ref().map(|x| x.1) {
            None => often.tnt.1,
            Some(What::Closed(s)) if s.boulder().is_some() && s.stop_face().is_none() => {
                often.tnt.0
            }
            Some(_) => continue,
        };
        if luck >= share {
            continue;
        }
        let what = Closed::Tnt(TntCart { seed, off });
        let what = What::Closed(Stop { z, x: 0.0, what });
        match own {
            Some(own) => own.1 = what,
            None => out.push((line, what)),
        }
    }
}

/// What is passed on two wheels on one line.
fn passed(r: &mut Rng, rails: &Rails, line: usize, often: &Often, out: &mut Vec<(usize, What)>) {
    let track = Track::of(rails, line);
    let dug = rails.dug;
    let len = dug.lines[line].len;
    let every = |s: f64| between(often.every, deep(track.depth(s)));
    let mut s = r.range(0.0, 1.0) * every(0.0);
    while s < len {
        let gap = between(GAP, deep(track.depth(s)) * r.range(0.0, 1.0));
        // (There is far less room for rocks: half the time it is looked for first.)
        let first = |long: f64, rocks: bool, to: f64| {
            let spots = (0..).map(|k| s + 2.0 * k as f64).take_while(|z| *z < to);
            let all = spots.filter_map(|z| Some((z, track.room(z, z + long)?)));
            let mut fit = all.filter(|x| x.1.rocks || !rocks);
            fit.next()
        };
        let wants = r.chance(0.5);
        let found = (wants
            .then(|| first(ROCKS, true, len.min(s + ROCKS_LOOK)))
            .flatten())
        .map(|x| (x, true))
        .or_else(|| Some((first(gap, false, len)?, false)));
        let Some(((z0, room), rocks)) = found else {
            return;
        };
        let either = if r.chance(0.5) {
            Side::Left
        } else {
            Side::Right
        };
        let side = room.side.unwrap_or(either);
        let ends = if r.chance(0.5) {
            RailEnd::Curled
        } else {
            RailEnd::Broken
        };
        let kinds = [Fallen::Loose, Fallen::Slab, Fallen::Slide];
        let fallen = kinds[r.below(if room.slide { 3 } else { 2 }) as usize];
        let (long, thing) = if rocks {
            (
                ROCKS,
                Thing::Rocks {
                    side,
                    fallen: Some(fallen),
                },
            )
        } else {
            (
                gap,
                Thing::Gap {
                    side,
                    ends: Some(ends),
                    timber: None,
                },
            )
        };
        let z1 = z0 + long;
        out.push((
            line,
            What::Passed(InWay {
                z0,
                z1,
                x: 0.0,
                thing,
            }),
        ));
        s = z1 + (r.range(0.6, 1.4) * every(z1)).max(APART);
    }
}
