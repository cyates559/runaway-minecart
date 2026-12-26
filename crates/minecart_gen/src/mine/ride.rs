//! One place of the mine as a lap to ride (round `mine-2`): over some of its lines one after
//! the other, and from the end of each through a drift of its own back to the start of the
//! next. The drift is dug twice, once where a line ends and once where the next begins, and
//! what is shown of the two meets in the middle of its bend ([`Seam`]), in a timber doorway:
//! there the rider goes from the place as it stood into the place as it stands for the next
//! line, turned and moved, and neither of them can be seen from there.

use glam::{DQuat, DVec3};

use super::dress::Dress;
use super::lines::{Dug, End, Line};
use super::places::{grade_at, Id};
use super::rock::Rock;
use super::shapes::Shape;
use crate::maths::{atan2, cos, sin, turn};
use crate::mesh::ChunkMesh;
use crate::timber::{Beam, TIMBER};
use crate::track::{Piece, SpeedModel, Track, Turtle, TurtleState};
use crate::yard::{self, Lap, LapEntry, LAP_START, ROOT_PITCH_DEG};

/// The change of slope at either end of a line, metres.
const GRADE: f64 = 12.0;
/// The bends tried for a drift between two lines: radius, metres, and angle, degrees.
const BENDS: [(f64, f64); 6] = [
    (30.0, 100.0),
    (30.0, -100.0),
    (38.0, 95.0),
    (38.0, -95.0),
    (46.0, 90.0),
    (46.0, -90.0),
];
/// The drift past the end of a line that the ride does not go to: how far it is seen.
const BEYOND: (f64, f64, f64) = (8.0, 30.0, 80.0);
/// Near a seam, everything this far from the drift's middle belongs to it.
const ROUND: f64 = 8.0;
/// The doorway at a seam: half its width, its height over the rails, and how far out and up
/// its boards go, into the rock.
const DOOR: (f64, f64, f64, f64) = (1.75, 3.3, 4.2, 5.2);

/// The next line's copy of the place stands from this far before the end of a line, the last
/// one's until this far past the doorway.
pub(super) const STANDS: (f64, f64) = (6.0, 46.0);

/// A place that can be ridden by name (the game's `--place <name>`).
pub struct Named {
    pub name: &'static str,
    pub about: &'static str,
    pub seed: u64,
    pub id: Id,
    /// The lines ridden, see [`Dug::routes`].
    pub over: &'static str,
}

pub const NAMED: &[Named] = &[
    Named {
        name: "cave",
        about: "a tangled cave: two tracks through it, then one over two switches",
        seed: 3,
        id: (0, 1, 1),
        over: "2,0,2-4-1",
    },
    Named {
        name: "chasm",
        about: "a chasm: two tracks along its walls and across it",
        seed: 8,
        id: (2, 2, 1),
        over: "0,1",
    },
    Named {
        name: "shaft",
        about: "a shaft: two tracks that wind down it, one above the other",
        seed: 8,
        id: (0, 3, 1),
        over: "0,1",
    },
];

/// A stretch of a line: which, and from which metre to which.
pub type Part = (usize, f64, f64);

/// One of the lines, or stretches of lines, that are ridden in one go.
#[derive(Clone, Debug)]
pub struct Leg {
    pub over: Vec<Part>,
    /// Where it begins, as the place lies.
    pub start: TurtleState,
    /// The slope it begins with, its own pieces, and the way on to the next one.
    pub into: Piece,
    pub pieces: Vec<Piece>,
    pub on: [Piece; 3],
    /// Its own length, and that of the way on up to the seam and past it.
    pub len: f64,
    pub to_seam: f64,
    pub past_seam: f64,
}

/// Where the shown part of a drift between two legs ends.
#[derive(Clone, Debug)]
pub struct Seam {
    pub line: usize,
    /// On the rails, and the way along them in which the drift is shown.
    pub at: DVec3,
    pub shown: DVec3,
    /// The spots of the part that is not shown.
    pub beyond: Vec<DVec3>,
}

#[derive(Clone, Debug)]
pub struct Ride {
    /// The place, with the drifts added to its lines.
    pub dug: Dug,
    pub legs: Vec<Leg>,
    /// What is shown of every line, metres along it.
    pub shown: Vec<(f64, f64)>,
    pub seams: Vec<Seam>,
    /// The nearest any of the added drifts comes to another line, metres.
    pub apart: f64,
    /// What else a rider can come to who may choose the way ([`super::choose`]).
    pub aside: Vec<Part>,
}

impl Dug {
    /// The way over some of its lines, each begun where the one before it branches off or runs
    /// in. `None` where two of them do not meet so.
    pub fn route(&self, lines: &[usize]) -> Option<Vec<Part>> {
        let mut out: Vec<Part> = Vec::new();
        for &n in lines {
            let line = self.lines.get(n)?;
            let mut from = 0.0;
            if let Some(last) = out.last_mut() {
                match (self.lines[last.0].to, line.from) {
                    (_, End::On(m, at)) if m == last.0 && at > last.1 => last.2 = at,
                    (End::On(m, at), _) if m == n => from = at,
                    // Through a door into the next place ([`super::joined`]).
                    (End::Door(d), End::Door(e)) if d == e => {}
                    _ => return None,
                }
            }
            out.push((n, from, line.len));
        }
        (!out.is_empty()).then_some(out)
    }

    /// The ways over its lines that a word like `2,0,2-4-1` names: line 2, then line 0, then
    /// from line 2 over a switch to line 4 and over another to line 1.
    pub fn routes(&self, over: &str) -> Result<Vec<Vec<Part>>, String> {
        let legs: Option<Vec<Vec<usize>>> = (over.split(','))
            .map(|leg| leg.split('-').map(|n| n.trim().parse().ok()).collect())
            .collect();
        let legs = legs.ok_or(format!("the lines to ride: \"{over}\" is not a list"))?;
        let routes: Option<Vec<_>> = legs.iter().map(|l| self.route(l)).collect();
        routes.ok_or(format!(
            "no way over the lines {over} (the place has {}, counted from 0)",
            self.lines.len()
        ))
    }
}

/// The pieces of a line between two spots of it. One in the middle of a piece must lie on a
/// straight.
fn cut(line: &Line, a: f64, b: f64) -> Option<Vec<Piece>> {
    let mut out = Vec::new();
    let mut s = 0.0;
    for p in &line.pieces {
        let (lo, hi) = (s, s + p.len());
        s = hi;
        let (from, to) = (lo.max(a), hi.min(b));
        if to - from < 1e-6 {
            continue;
        }
        if from - lo < 1e-6 && hi - to < 1e-6 {
            out.push(*p);
        } else if matches!(p, Piece::Straight { .. }) {
            out.push(Piece::Straight { len: to - from });
        } else {
            return None;
        }
    }
    Some(out)
}

fn run(start: TurtleState, pieces: &[Piece]) -> TurtleState {
    let start = TurtleState { s: 0.0, ..start };
    pieces.iter().fold(start, Turtle::end)
}

/// The spots of a run of pieces, every couple of metres.
fn spots(start: TurtleState, pieces: &[Piece]) -> Vec<(f64, DVec3)> {
    let mut at = TurtleState { s: 0.0, ..start };
    let mut out = Vec::new();
    for p in pieces {
        let (samples, end) = Turtle::integrate(at, p);
        out.extend(samples.iter().step_by(8).map(|s| (s.s, s.frame.pos)));
        at = end;
    }
    out.push((at.s, at.pos));
    out
}

/// Where a run of pieces that begins on `pitch` starts if it is to end at `end`.
pub(super) fn led(pieces: &[Piece], pitch: f64, end: TurtleState) -> TurtleState {
    let to = run(TurtleState::new(DVec3::ZERO, 0.0, pitch), pieces);
    let yaw = end.yaw - to.yaw;
    TurtleState::new(end.pos - turn(DVec3::Y, yaw) * to.pos, yaw, pitch)
}

/// A route as it is put together: the lines it begins and ends on, and its pieces.
struct Way {
    first: usize,
    last: usize,
    start: TurtleState,
    pieces: Vec<Piece>,
    end: TurtleState,
    len: f64,
}

/// A drift that is added to the place: its line but for the end it hangs on.
pub(super) struct Drift {
    pub(super) start: TurtleState,
    pub(super) pieces: Vec<Piece>,
    /// The line it hangs on, and whether it goes on from that line's end.
    pub(super) on: usize,
    pub(super) after: bool,
}

impl Drift {
    /// How near it comes to any other line, all this place's, near its joint not asked.
    pub(super) fn apart(&self, lines: &[Line]) -> f64 {
        debug_assert_eq!(self.start.s, 0.0);
        let own = spots(self.start, &self.pieces);
        let len = own.last().map_or(0.0, |s| s.0);
        let mut least = f64::INFINITY;
        for (n, l) in lines.iter().enumerate() {
            for (t, q) in spots(l.start, &l.pieces) {
                if n == self.on && if self.after { l.len - t } else { t } < 60.0 {
                    continue;
                }
                for &(s, p) in &own {
                    let far = if self.after { s } else { len - s };
                    // Close to the joint the line's own neighbours are its own affair.
                    if far > GRADE {
                        least = least.min(p.distance(q));
                    }
                }
            }
        }
        least
    }
    pub(super) fn line(&self, lines: &[Line]) -> Line {
        let end = run(self.start, &self.pieces);
        let joint = if self.after { lines[self.on].len } else { 0.0 };
        let (own, open) = (End::On(self.on, joint), End::Lane(0.0));
        Line {
            from: if self.after { own } else { open },
            to: if self.after { open } else { own },
            pieces: self.pieces.clone(),
            start: self.start,
            way: Vec::new(),
            len: end.s,
            highlight: None,
            small: Vec::new(),
            change: false,
            ..lines[self.on]
        }
    }
}

impl Ride {
    /// The lines `routes` name, one route after the other and round again. `None` where one
    /// cannot be ridden so, or no drift from one to the next finds room.
    pub fn new(dug: Dug, routes: &[Vec<Part>]) -> Option<Ride> {
        let between = ROOT_PITCH_DEG.to_radians();
        let straight = Piece::Straight { len: LAP_START };
        let grade = |pitch_delta: f64| Piece::Grade {
            len: GRADE,
            pitch_delta,
        };
        let v = {
            let m = SpeedModel::default();
            let g = grade_at(-dug.heart.c.y).to_radians();
            ((m.gravity * sin(g) - m.c_rr * m.gravity * cos(g)) / m.c_drag).sqrt()
        };
        let bend = |k: usize| {
            let (radius, angle) = BENDS[k];
            Shape::new(radius, 22.0, v).piece(angle.to_radians())
        };
        // The routes themselves.
        let mut ways = Vec::new();
        for route in routes {
            let mut pieces = Vec::new();
            for &(n, a, b) in route {
                pieces.extend(cut(dug.lines.get(n)?, a, b.min(dug.lines[n].len))?);
            }
            let (first, last) = (route.first()?, route.last()?);
            if first.1 != 0.0 || last.2 < dug.lines[last.0].len {
                return None;
            }
            let start = dug.lines[first.0].start;
            let end = run(start, &pieces);
            let len = end.s;
            ways.push(Way {
                first: first.0,
                last: last.0,
                start,
                pieces,
                end: TurtleState { s: 0.0, ..end },
                len,
            });
        }
        // A drift to every line that a route begins with, each with the bend that keeps it and
        // the ones that end in it farthest from everything.
        let mut lines = dug.lines.clone();
        let own = lines.len();
        let mut bends: Vec<Option<usize>> = vec![None; own];
        let mut apart = f64::INFINITY;
        let mut added: Vec<(usize, bool, usize)> = Vec::new();
        for i in 0..ways.len() {
            let to = ways[i].first;
            if bends[to].is_some() {
                continue;
            }
            let into = grade(ways[i].start.pitch - between);
            // The routes that come before one that begins with this line.
            let from: Vec<usize> = (0..ways.len())
                .filter(|&j| ways[(j + 1) % ways.len()].first == to)
                .collect();
            let tried = (0..BENDS.len()).map(|k| {
                let pieces = vec![bend(k), straight, into];
                let mut drifts = vec![Drift {
                    start: led(&pieces, between, ways[i].start),
                    pieces,
                    on: to,
                    after: false,
                }];
                drifts.extend(from.iter().map(|&j| {
                    let end = ways[j].end;
                    Drift {
                        start: end,
                        pieces: vec![grade(between - end.pitch), bend(k), straight],
                        on: ways[j].last,
                        after: true,
                    }
                }));
                let least = drifts.iter().map(|d| d.apart(&lines));
                (least.fold(f64::INFINITY, f64::min), k, drifts)
            });
            let (least, k, drifts) = tried.max_by(|a, b| a.0.total_cmp(&b.0))?;
            bends[to] = Some(k);
            apart = apart.min(least);
            for d in drifts {
                if let Some(&(_, _, was)) = added.iter().find(|a| (a.0, a.1) == (d.on, d.after)) {
                    // Two routes that end alike and go on to different lines.
                    if was != k {
                        return None;
                    }
                    continue;
                }
                added.push((d.on, d.after, k));
                lines.push(d.line(&lines));
            }
        }
        let mut shown: Vec<(f64, f64)> = lines.iter().map(|l| (0.0, l.len)).collect();
        let mut seams = Vec::new();
        for (n, &(_, after, k)) in added.iter().enumerate() {
            let l = &lines[own + n];
            let s = bend(k).len() * 0.5 + if after { GRADE } else { 0.0 };
            shown[own + n] = if after { (0.0, s) } else { (s, l.len) };
            let all = spots(l.start, &l.pieces);
            let near = |s: f64| all.partition_point(|x| x.0 < s).min(all.len() - 1);
            let (a, b) = (all[near(s - 1.0)], all[near(s + 1.0)]);
            let t = ((s - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
            let ahead = (b.1 - a.1).normalize();
            seams.push(Seam {
                line: own + n,
                at: a.1.lerp(b.1, t),
                shown: if after { -ahead } else { ahead },
                beyond: (all.iter())
                    .filter(|x| (x.0 > s) == after)
                    .map(|x| x.1)
                    .collect(),
            });
        }
        // The others' lines run on out of sight.
        for n in 0..own {
            for after in [false, true] {
                let door = if after { lines[n].to } else { lines[n].from };
                let on = |l: &Line| door == if after { l.from } else { l.to };
                if !matches!(door, End::Door(_))
                    || added.iter().any(|a| (a.0, a.1) == (n, after))
                    || lines[..own].iter().any(on)
                {
                    continue;
                }
                let end = run(lines[n].start, &lines[n].pieces);
                let end = TurtleState { s: 0.0, ..end };
                let tried = [1.0, -1.0].map(|side| {
                    let (len, radius, angle) = BEYOND;
                    let bend = Shape::new(radius, 22.0, v).piece((side * angle).to_radians());
                    let level = Piece::Straight { len };
                    let start = lines[n].start;
                    let (start, pieces) = if after {
                        (end, vec![level, bend])
                    } else {
                        let pieces = vec![bend, level];
                        (led(&pieces, start.pitch, start), pieces)
                    };
                    let d = Drift {
                        start,
                        pieces,
                        on: n,
                        after,
                    };
                    (d.apart(&lines), d)
                });
                let (_, d) = (tried.into_iter()).max_by(|a, b| a.0.total_cmp(&b.0))?;
                let line = d.line(&lines);
                shown.push((0.0, line.len));
                lines.push(line);
            }
        }
        let legs = (0..ways.len()).map(|i| {
            let w = &ways[i];
            let on = [
                grade(between - w.end.pitch),
                bend(bends[ways[(i + 1) % ways.len()].first].unwrap_or(0)),
                straight,
            ];
            Leg {
                over: routes[i].clone(),
                start: w.start,
                into: grade(w.start.pitch - between),
                pieces: w.pieces.clone(),
                on,
                len: w.len,
                to_seam: on[0].len() + 0.5 * on[1].len(),
                past_seam: 0.5 * on[1].len() + on[2].len() + GRADE,
            }
        });
        let legs = legs.collect();
        Some(Ride {
            dug: Dug { lines, ..dug },
            legs,
            shown,
            seams,
            apart,
            aside: Vec::new(),
        })
    }

    /// Where the rider goes: the stretches of the place's lines that are ridden, and the drifts
    /// between them, all of each.
    pub fn looked_from(&self) -> Vec<Part> {
        let drifts = self.seams.iter().map(|s| (s.line, 0.0, f64::INFINITY));
        let legs = self.legs.iter().flat_map(|l| l.over.iter().copied());
        legs.chain(self.aside.iter().copied())
            .chain(drifts)
            .collect()
    }

    /// The speed a run begins at: the usual one of the place's depth, m/s.
    pub fn speed(&self) -> f64 {
        let m = SpeedModel::default();
        let g = grade_at(-self.dug.heart.c.y).to_radians();
        ((m.gravity * sin(g) - m.c_rr * m.gravity * cos(g)) / m.c_drag).sqrt()
    }

    /// The lap: every leg a thing to ride, numbered as in `legs`.
    pub fn lap(&self) -> Lap {
        let mut lap = Lap::new(ROOT_PITCH_DEG);
        lap.noun = "line";
        for leg in &self.legs {
            let over: Vec<String> = leg.over.iter().map(|p| format!("{}", p.0 + 1)).collect();
            let door = |p: &[Part]| {
                let to = self.dug.lines[p[0].0].to;
                matches!(to, End::Door(_)) && to == self.dug.lines[p[1].0].from
            };
            let doors = leg.over.windows(2).filter(|p| door(p)).count();
            let words = match (over.len() - 1 - doors, doors) {
                (0, 0) => format!("{:.0} m through the place", leg.len),
                (n, 0) => format!("{:.0} m, over {n} switches", leg.len),
                (0, _) => format!("{:.0} m, from place to place", leg.len),
                (n, _) => format!("{:.0} m, from place to place over {n} switches", leg.len),
            };
            let all: Vec<Piece> = leg.pieces.iter().chain(&leg.on).copied().collect();
            lap.mark(words, &[leg.into], &all);
        }
        lap
    }

    /// Lays the lap for the game, in place of the test yard's. Before anything asks for a lap.
    pub fn lay(self) -> &'static Ride {
        static LAID: std::sync::OnceLock<Ride> = std::sync::OnceLock::new();
        let v_start = self.speed();
        let ride = LAID.get_or_init(|| self);
        yard::use_own(LapEntry {
            name: "place",
            about: "one place of the new mine",
            v_start,
            build: || LAID.get().expect("a ride was laid").lap(),
        });
        ride
    }

    /// The legs whose copy of the place is to be seen from `s` on the track of a run: the one
    /// the cart is on, and the one before or after it near the doorway between them. The
    /// number of each, which of `legs` it is, and where its line begins.
    fn legs_at(&self, lap: &Lap, s: f64) -> Vec<(u64, usize, f64)> {
        // (In the order they are ridden: a run may begin with any of them.)
        let mut marks: Vec<(f64, usize)> = lap.marks.iter().map(|m| (m.s0, m.no - 1)).collect();
        marks.sort_by(|a, b| a.0.total_cmp(&b.0));
        let n = marks.len() as u64;
        let at = |no: u64| {
            let (s0, of) = marks[(no % n) as usize];
            (of, LAP_START + (no / n) as f64 * lap.len + s0)
        };
        let end = |no: u64| at(no).1 + self.legs[at(no).0].len;
        let round = ((s - LAP_START) / lap.len).floor().max(0.0) as u64;
        let mut out = Vec::new();
        for no in (round * n).saturating_sub(1)..(round + 1) * n + 1 {
            let begun = no == 0 || s >= end(no - 1) - STANDS.0;
            let (of, s0) = at(no);
            if begun && s <= end(no) + self.legs[of].to_seam + STANDS.1 {
                out.push((no, of, s0));
            }
        }
        // (Never more than two: a line is longer than what is seen past a doorway.)
        let skip = out.len().saturating_sub(2);
        out.drain(..skip);
        out
    }

    /// How the place stands while the cart is at `s`: worked out from the track where that is
    /// laid, kept from before (`was`) where it has been taken away behind the cart.
    pub fn stands(&self, lap: &Lap, track: &Track, s: f64, was: &Stands) -> Stands {
        let mut out = [None; 2];
        for (no, of, s0) in self.legs_at(lap, s) {
            let slot = (no % 2) as usize;
            let now = track.eval(s0).map(|f| {
                let start = &self.legs[of].start;
                let turn = turn(DVec3::Y, atan2(-f.tangent.x, -f.tangent.z) - start.yaw);
                Standing {
                    leg: no,
                    turn,
                    shift: f.pos - turn * start.pos,
                }
            });
            out[slot] = now.or(was[slot].filter(|k| k.leg == no));
        }
        out
    }

    /// How deep in the rock a spot of the game's world lies, about metres; below 0 in the
    /// open, as everywhere before the place stands.
    pub fn depth(&self, rock: &Rock, stands: &Stands, p: DVec3) -> f64 {
        self.depth_in(|p| rock.density(p), stands, p)
    }

    /// The same for any rock: `deep` says how deep in it a spot of the place's own lies.
    pub fn depth_in(&self, deep: impl Fn(DVec3) -> f64, stands: &Stands, p: DVec3) -> f64 {
        let mut near: Vec<&Standing> = stands.iter().flatten().collect();
        near.sort_by_key(|s| s.leg);
        let shown = near.iter().find(|s| !self.hides(s.back(p)));
        (shown.or(near.first())).map_or(-1e3, |s| deep(s.back(p)))
    }

    /// What stands along every line, as far as it is shown, and a doorway in every seam.
    pub fn dress(&self, rock: &Rock) -> Vec<Dress> {
        self.dress_with(|n, shown| Dress::of(rock, n, shown))
    }

    /// The same, `one` being what stands along a stretch of a line.
    pub fn dress_with(&self, one: impl Fn(usize, (f64, f64)) -> Dress + Sync) -> Vec<Dress> {
        crate::camera::par_rows(self.shown.len(), |n| {
            let mut out = one(n, self.shown[n]);
            // One doorway for the two that meet there: the drift past it has it.
            let into = matches!(self.dug.lines[n].to, End::On(..));
            for seam in self.seams.iter().filter(|s| s.line == n && into) {
                let s = self.shown[n].0;
                out.beams.extend(seam.door().into_iter().map(|b| (s, b)));
            }
            out
        })
    }

    /// Whether a spot belongs to the part of a drift that is not shown.
    pub fn hides(&self, p: DVec3) -> bool {
        self.seams.iter().any(|s| s.hides(p))
    }

    /// Takes the rock off that is not shown: past every seam, cut clean along it.
    pub fn trim(&self, mesh: &mut ChunkMesh) {
        for seam in &self.seams {
            seam.trim(mesh);
        }
    }
}

/// How a copy of the place stands in the game's world: the place's own points turned about the
/// upright and moved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    /// Which leg of the run it stands for, counted on from the run's start.
    pub leg: u64,
    pub turn: DQuat,
    pub shift: DVec3,
}

/// The place stands twice: for the even legs of a run, and for the odd ones.
pub type Stands = [Option<Standing>; 2];

impl Standing {
    pub fn out(&self, p: DVec3) -> DVec3 {
        self.shift + self.turn * p
    }
    pub fn back(&self, p: DVec3) -> DVec3 {
        self.turn.inverse() * (p - self.shift)
    }
}

impl Seam {
    /// How far a spot lies on the shown side of the seam's plane.
    fn side(&self, p: DVec3) -> f64 {
        (p - self.at).dot(self.shown)
    }
    /// Whether a spot is of the drift past the seam: `None` where the seam's plane decides.
    fn past(&self, p: DVec3) -> Option<bool> {
        if p.distance(self.at) < ROUND {
            return None;
        }
        Some(self.beyond.iter().any(|q| q.distance(p) < ROUND))
    }
    pub fn hides(&self, p: DVec3) -> bool {
        self.past(p).unwrap_or_else(|| self.side(p) < 0.0)
    }
    fn trim(&self, mesh: &mut ChunkMesh) {
        let reach = 2.0 * ROUND + 60.0;
        let near = |p: DVec3| p.distance(self.at) < reach + 80.0;
        if mesh.is_empty() || !near(mesh.origin) {
            return;
        }
        let old = std::mem::take(mesh);
        mesh.coord = old.coord;
        mesh.origin = old.origin;
        mesh.hash = old.hash;
        for (i, t) in old.positions.as_chunks::<3>().0.iter().enumerate() {
            let at = t.map(|v| old.origin + DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64));
            let mid = (at[0] + at[1] + at[2]) / 3.0;
            let mut put = |t: [DVec3; 3]| {
                for v in t {
                    let v = (v - old.origin).as_vec3();
                    mesh.positions.push([v.x, v.y, v.z]);
                }
                mesh.normals.extend(&old.normals[3 * i..3 * i + 3]);
                mesh.colors.extend(&old.colors[3 * i..3 * i + 3]);
            };
            match self.past(mid) {
                Some(true) => {}
                Some(false) => put(at),
                None => {
                    // The part of the triangle on the shown side.
                    let mut kept: Vec<DVec3> = Vec::with_capacity(4);
                    for k in 0..3 {
                        let (a, b) = (at[k], at[(k + 1) % 3]);
                        let (da, db) = (self.side(a), self.side(b));
                        if da >= 0.0 {
                            kept.push(a);
                        }
                        if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
                            kept.push(a.lerp(b, da / (da - db)));
                        }
                    }
                    for k in 1..kept.len().saturating_sub(1) {
                        put([kept[0], kept[k], kept[k + 1]]);
                    }
                }
            }
        }
    }

    /// The doorway that stands in the seam: two posts and a cap, and boards from them into the
    /// rock all round.
    pub fn door(&self) -> Vec<Beam> {
        let (half, high, wide, tall) = DOOR;
        let flat = DVec3::new(self.shown.x, 0.0, self.shown.z).normalize();
        let (right, up) = (flat.cross(DVec3::Y), DVec3::Y);
        let key = |k: u64| (self.line as u64, 300_000, k);
        let stick = |a: DVec3, b: DVec3, over: DVec3, w: f64, h: f64, k: u64| Beam {
            a: self.at + a,
            b: self.at + b,
            up: over,
            w,
            h,
            key: key(k),
        };
        let mut out = Vec::new();
        let post = half + TIMBER * 0.5;
        for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
            let x = right * (side * post);
            out.push(stick(
                x - up * 1.4,
                x + up * high,
                flat,
                TIMBER,
                TIMBER,
                k as u64,
            ));
        }
        let cap = up * (high + TIMBER * 0.5);
        let across = right * (post + 0.5 * TIMBER);
        out.push(stick(cap - across, cap + across, up, TIMBER, TIMBER, 2));
        // The boards, upright, a finger's width apart, on the far side of the frame.
        const BOARD: f64 = 0.28;
        let n = (wide / (BOARD + 0.01)) as i64;
        for i in -n..=n {
            let x = i as f64 * (BOARD + 0.01);
            let low = if x.abs() < half + 0.5 * BOARD {
                high + 0.5 * TIMBER
            } else {
                -1.6
            };
            let at = right * x + flat * (0.5 * TIMBER + 0.03);
            out.push(stick(
                at + up * low,
                at + up * tall,
                flat,
                BOARD,
                0.05,
                10 + (i + n) as u64,
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mine::{Places, Settings};

    /// A ride comes back to where it began, on the slope it began with, and what is shown of a
    /// drift where one line ends and the next begins is the same drift.
    #[test]
    fn a_ride_closes_and_its_seams_meet() {
        let dug = Places::new(3).dig((0, 1, 1), &Settings::default());
        let routes = vec![vec![(2, 0.0, 1e9)], vec![(0, 0.0, 1e9)]];
        let ride = Ride::new(dug, &routes).expect("a ride over two lines");
        assert_eq!(ride.seams.len(), 4);
        for (i, leg) in ride.legs.iter().enumerate() {
            let next = &ride.legs[(i + 1) % ride.legs.len()];
            // Ridden on from the end of this leg.
            let end = run(leg.start, &leg.pieces);
            let ahead: Vec<Piece> = leg.on.iter().copied().chain([next.into]).collect();
            let there = run(end, &ahead);
            assert!((there.pitch - next.start.pitch).abs() < 1e-9);
            assert!((there.s - leg.to_seam - leg.past_seam).abs() < 1e-9);
            // The seam as the drift out of this leg has it, and as the drift into the next.
            let seam = |on: usize, after: bool| {
                let find = |s: &&Seam| {
                    let l = &ride.dug.lines[s.line];
                    let e = if after { l.from } else { l.to };
                    matches!(e, End::On(m, _) if m == on)
                };
                ride.seams.iter().find(find).expect("a seam")
            };
            let out = seam(leg.over[leg.over.len() - 1].0, true);
            let into = seam(next.over[0].0, false);
            let by = there.yaw - next.start.yaw;
            let moved = there.pos + turn(DVec3::Y, by) * (into.at - next.start.pos);
            assert!(moved.distance(out.at) < 0.02, "{moved} {}", out.at);
            assert!((turn(DVec3::Y, by) * into.shown + out.shown).length() < 1e-3);
        }
        let lap = ride.lap();
        let len: f64 = ride
            .legs
            .iter()
            .map(|l| l.len + l.to_seam + l.past_seam)
            .sum();
        assert!((lap.len - len).abs() < 1e-6);
    }
}
