//! The lines of one place (round `mine-1`, steps 2 and 3): strangers' lines from a way in to
//! a way out, then the links between them, which are the choices.
//!
//! A line is searched as straights and the bends of [`super::shapes`], so the way found is a
//! way of real pieces. It holds one slope between its ends, chosen by its length for the
//! speed it gives, and ends on its door or its switch to the millimetre.
//!
//! Here: what a line is, and the order a place is dug in ([`Places::dig`]). The parts:
//! `find` (one line), `links` (from line to line: the choices), `road` (lanes), `hops` (small
//! drops and humps), `dead` (dead end choices); and what they all stand on: `moves` (a way from above), `clear` (whether
//! it is free) and `lay` (a way becomes track).

use std::f64::consts::{PI, TAU};

use glam::DVec3;

use super::highlights::Highlight;
use super::in_way::{Often, What};
use super::places::{
    draws, grade_at, Cell, Door, Heart, Id, Kind, Nearby, Places, NEAR, OVER, STUB,
};
use super::shapes::{usual, Fall, Shape, Shapes, SEAT};
use super::small::{fitting, Hop, Small};
use super::vary::{Character, Figure, Lean, Vary};
use crate::maths::{asin, atan2, cos, dir, len2, sin, tan};
use crate::rng::Rng;
use crate::track::{
    first_lift_off, simulate_flight, Band, Closed, Piece, Sample, SpeedModel, Turtle, TurtleState,
};

mod apart;
mod clear;
mod dead;
mod find;
mod hops;
mod lay;
mod links;
mod moves;
mod road;
use clear::Net;
use lay::laid;
use moves::{plunges, Gate, Way};
pub use road::Lane;

/// Metres between the spots a line is checked at.
const STEP: f64 = 2.5;
/// Metres of track the slope changes over.
const EASE: f64 = 10.0;
/// How far from its switch a line may be near the one it leaves, metres.
const PARTING: f64 = 38.0;
const FAST: f64 = 1.12;
/// Metres of a line kept even before a switch and after a merge, for whoever steers there, and
/// behind a door.
const CALM: f64 = 24.0;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// Ways tried for a line, and good ones to choose from.
    pub tries: usize,
    pub keep: usize,
    /// Times a place is begun again when a way in gets no way on, and as often once more with
    /// the middle of the hole given up.
    pub rounds: u64,
    /// Metres of track laid for one split.
    pub split_every: f64,
    /// Metres of one line without a split from which a link leaves there before anywhere else.
    pub bare: f64,
    /// Metres on one line from a merge to the next split, between two whose shared ties
    /// would meet, and between two splits.
    pub apart: (f64, f64, f64),
    /// How far a line's average speed may be off the usual, as a share.
    pub off: f64,
    /// Straights tried for the lanes of a place.
    pub roads: usize,
    /// More kinds of curve.
    pub vary: Vary,
    /// How often something lies in the way; `None`: only the buffer stops of closed lanes.
    pub in_way: Option<Often>,
    /// Whether there are dead end choices, and whether they end at more than a buffer stop after a
    /// lean.
    pub dead_ends: bool,
    pub other_ends: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            tries: 12_000,
            keep: 40,
            rounds: 4,
            split_every: 250.0,
            bare: 170.0,
            apart: (24.0, 42.0, 60.0),
            off: 0.07,
            roads: 60,
            vary: Vary::default(),
            in_way: Some(Often::default()),
            dead_ends: true,
            other_ends: true,
        }
    }
}

impl Settings {
    /// For the rides that have a name: they stay as they were ridden, without dead end choices.
    pub fn named() -> Self {
        Self {
            dead_ends: false,
            ..Self::default()
        }
    }
}

/// A place with a way in that has no track behind it after all its rounds (1 in 800) is dug
/// again, up to so many times more: the cart would ride into rock there. Every second time its
/// lines may bend as soon as they have their slope: such a door points at a wall or at the first
/// metres of another door, and the way out between them is a tight bend at once.
const AGAIN: u64 = 40;
/// And where all of that found nothing, so many times more with a line that may wind down a ring
/// as in a shaft. (Mine 261's first place: tall and narrow, its one way out 80 m down. Of the
/// tens of thousands of ways drawn at random for it none stays inside.)
const WOUND: u64 = 24;

/// Where a line begins or ends: a door of the place, or a line and the metres along it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    Door(usize),
    On(usize, f64),
    /// Metres along the lanes: only while a place is dug.
    Lane(f64),
    /// The track ends there, right behind what closes it ([`Dug::stops`]): a dead end choice.
    Nowhere,
}

/// A spot of a laid line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Laid {
    pub at: DVec3,
    pub psi: f64,
    /// Metres along the line.
    pub s: f64,
    /// Metres of dead straight, even track before and after it.
    pub before: f64,
    pub after: f64,
    /// The speed of a cart that leans right, over the usual one here.
    pub fast: f64,
    /// Its slope, degrees down.
    pub slope: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub from: End,
    pub to: End,
    pub pieces: Vec<Piece>,
    pub start: TurtleState,
    pub way: Vec<Laid>,
    pub len: f64,
    /// Its slope between its ends, degrees down.
    pub slope: f64,
    /// Degrees it turns a km.
    pub winds: f64,
    /// Average speed over the usual one: a cart that never leans, and one that leans right.
    pub speed: (f64, f64),
    /// Speed at its end, begun at the usual one, m/s, likewise.
    pub ends: (f64, f64),
    /// The highlight on it, and the metres from which to which.
    pub highlight: Option<(Highlight, f64, f64)>,
    /// Its small drops and humps, likewise.
    pub small: Vec<(Small, f64, f64)>,
    /// Whether it is a change from one lane to the next.
    pub change: bool,
}

/// A way out of a switch that ends at once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeadEnd {
    /// The line it is on.
    pub line: usize,
    pub what: Closed,
    /// From how many metres before the end it is seen: some way before the switch.
    pub seen: f64,
}

/// A place with its lines.
#[derive(Clone, Debug)]
pub struct Dug {
    pub id: Id,
    pub kind: Kind,
    pub heart: Heart,
    /// The kind of highlight its lines have where one fits.
    pub highlight: Option<Highlight>,
    /// How far from the middle a shaft's lines wind, metres.
    pub ring: f64,
    pub doors: Vec<Door>,
    pub lines: Vec<Line>,
    /// The lines that run side by side, and the lanes closed: a line and the metre along it.
    pub lanes: Vec<Lane>,
    pub stops: Vec<(usize, f64)>,
    /// The dead end choices, each with one of the `stops`.
    pub dead: Vec<DeadEnd>,
    /// What lies in the way on its lines, laid last: a boulder where a lane is closed ([`Dug::stops`]
    /// has the spot too), and what is passed on two wheels.
    pub in_way: Vec<(usize, What)>,
    /// Doors that got no line.
    pub unserved: Vec<usize>,
    /// The crew that dug it (round `mine-7`).
    pub crew: u64,
    pub rounds: u64,
}

impl Dug {
    pub fn is_in(&self, door: usize) -> bool {
        self.doors[door].lower == self.id
    }
}

/// How the lines of a kind of place go: degrees a km aimed at, radii of their bends.
fn habit(kind: Kind, depth: f64) -> (f64, (f64, f64)) {
    // A bit twistier deeper down: a tenth more by 500 m, a fifth by 1,500.
    let deep = 1.0 + 0.2 * depth / (depth + 500.0);
    match kind {
        Kind::Cavern => (1600.0 * deep, (11.0, 30.0)),
        Kind::Chasm => (900.0 * deep, (15.0, 46.0)),
        Kind::Shaft => (1700.0 * deep, (15.0, 37.0)),
        Kind::Tunnels => (500.0 * deep, (21.0, 60.0)),
    }
}

#[derive(Clone, Copy, Debug)]
enum Move {
    Run(f64),
    /// A bend of the table through an angle, positive the way headings grow.
    Turn(Shape, f64),
    Fork(f64),
    /// The slope changes from the end's to the line's own, or back.
    Slope,
    /// One of the table's plunges, its big hump or its jump.
    Fall(usize),
    /// One of the place's own figures, to the right (+1) or mirrored.
    Figure(usize, f64),
}

/// Where a line is to leave or arrive.
#[derive(Clone, Copy, Debug)]
struct Pose {
    p: DVec3,
    psi: f64,
    slope: f64,
    end: End,
}

/// A way found, not yet laid.
#[derive(Clone, Debug)]
struct Rough {
    moves: Vec<Move>,
    from: Pose,
    to: Pose,
    len: f64,
    winds: f64,
    bit: Option<(Highlight, f64, f64)>,
}

/// A spot on the plan and the heading there.
type Flat = ([f64; 2], f64);

/// A spot a line makes for: where, which way, what it does there (a lap, a highlight), how far
/// straight on after that, and the bend it comes there by, if one is wanted.
#[derive(Clone, Debug)]
struct Stop {
    at: [f64; 2],
    psi: f64,
    run: f64,
    does: Vec<Move>,
    bit: Option<Highlight>,
    bend: Option<Shape>,
}

struct Spot {
    p: DVec3,
    s: f64,
}

struct Work<'a> {
    places: &'a Places,
    cell: &'a Cell,
    set: &'a Settings,
    kind: Kind,
    heart: Heart,
    doors: &'a [Door],
    shapes: Shapes,
    /// What its bends lean to, and its own chains of them, if there is to be more variety.
    character: Option<Character>,
    figures: Vec<Figure>,
    /// The usual slope here, degrees, and its cosine: how much shorter track is from above.
    slope: f64,
    flat: f64,
    /// The sines of the steepest and the gentlest slope a line may have on the whole.
    steep: (f64, f64),
    /// The ring a shaft's lines wind in: which way about, and the bend they do it with.
    ring: (f64, Shape),
    lines: Vec<Line>,
    net: Net,
    /// Whether the middle of a shaft or a chasm is kept free.
    strict: bool,
    lanes: Vec<Lane>,
    stops: Vec<(usize, f64)>,
    dead: Vec<DeadEnd>,
    /// Metres from a door in which a line does not bend.
    at_door: f64,
    /// The stretch lanes are being laid on, and the one they were laid on.
    bed: Option<road::Bed>,
    laned: Option<road::Bed>,
}

pub(super) fn speed_at(depth: f64) -> f64 {
    let m = SpeedModel::default();
    let g = grade_at(depth).to_radians();
    ((m.gravity * sin(g) - m.c_rr * m.gravity * cos(g)) / m.c_drag)
        .max(1.0)
        .sqrt()
}

impl Work<'_> {
    /// See [`habit`]; a place with a character of its own has its own.
    fn habit(&self, kind: Kind) -> (f64, (f64, f64)) {
        let usual = habit(kind, -self.cell.c.y);
        match &self.character {
            Some(c) => (usual.0 * c.winds, c.radii),
            None => usual,
        }
    }
    /// Its small bends, for a lap or a corner.
    fn small_radii(&self) -> (f64, f64) {
        match &self.character {
            Some(c) => (c.radii.0, 1.7 * c.radii.0),
            None => (13.0, 21.0),
        }
    }

    fn door_pose(&self, i: usize) -> Pose {
        let d = &self.doors[i];
        Pose {
            p: d.at,
            psi: d.psi,
            slope: d.slope,
            end: End::Door(i),
        }
    }

    fn add(&mut self, line: Line) {
        self.net.add(self.lines.len(), &line.way);
        self.lines.push(line);
    }
}

impl Places {
    /// A place with its lines, worked out from the seed and the place alone.
    pub fn dig(&self, id: Id, set: &Settings) -> Dug {
        let doors = self.doors_of(id);
        let mut first: Vec<usize> = Vec::new();
        let mut best: Option<Dug> = None;
        // A way on matters more than a free middle: where none is found, lines may cross it.
        for round in 0..2 * set.rounds + AGAIN + WOUND {
            let dug = self.dig_once(id, &doors, &first, set, round);
            let stuck: Vec<usize> = dug
                .unserved
                .iter()
                .copied()
                .filter(|&d| dug.is_in(d))
                .collect();
            let better = best.as_ref().is_none_or(|b| {
                let ins = b.unserved.iter().filter(|&&d| b.is_in(d)).count();
                (stuck.len(), dug.unserved.len()) < (ins, b.unserved.len())
            });
            let done = stuck.is_empty();
            for d in stuck.into_iter().rev() {
                first.retain(|&x| x != d);
                first.insert(0, d);
            }
            if better {
                best = Some(dug);
            }
            if done {
                break;
            }
        }
        let mut best = best.expect("at least one round");
        if let Some(often) = &set.in_way {
            best.in_way = super::in_way::laid(self.seed, &best, often);
        }
        best
    }

    fn dig_once(&self, id: Id, doors: &[Door], first: &[usize], set: &Settings, round: u64) -> Dug {
        let cell = self.cell(id);
        let kind = self.kind(id);
        let heart = self.heart(&cell, kind);
        let depth = -cell.c.y;
        let slope = grade_at(depth);
        let highlight = self.highlight(id);
        // (The rounds past the usual ones draw from numbers of their own.)
        let again = if round < 2 * set.rounds { 0 } else { 1000 };
        let mut r = draws(self.seed, id, 50 + again + round as i64);
        let vary = set.vary;
        let v = speed_at(depth);
        let own = Character::of(self.seed, id, kind);
        let character = vary.sizes.then_some(own);
        let bends = Character::bends(character.as_ref(), vary, self.seed, id, kind, &usual());
        let shapes = Shapes::of(v, slope, depth, &bends);
        let figures = if vary.figures {
            let lean = character.map_or(Lean::Mixed, |c| c.lean);
            let mut r = draws(self.seed, id, 82);
            Figure::drawn(lean, kind, (v, slope), vary.slopes, &mut r)
        } else {
            Vec::new()
        };
        let mut work = Work {
            places: self,
            cell: &cell,
            set,
            kind,
            heart,
            doors,
            ring: find::ring(self, id, &shapes, (vary.sizes || vary.slopes).then_some(v)),
            shapes,
            character,
            figures,
            slope,
            flat: cos(slope.to_radians()),
            steep: (
                sin((slope + 1.9).to_radians()),
                sin((slope - 0.4).to_radians()),
            ),
            lines: Vec::new(),
            net: Net::new(cell.c),
            strict: round < set.rounds,
            lanes: Vec::new(),
            stops: Vec::new(),
            dead: Vec::new(),
            at_door: if again > 0 && (round - 2 * set.rounds).is_multiple_of(2) {
                EASE
            } else {
                moves::AT_DOOR
            },
            bed: None,
            laned: None,
        };
        if round < set.rounds {
            work.road(&mut r);
        }
        let served = |d: usize| {
            let on = |l: &Line| l.from == End::Door(d) || l.to == End::Door(d);
            work.lines.iter().any(on)
        };
        let open: Vec<usize> = (0..doors.len()).filter(|&d| !served(d)).collect();
        let shuffled = |v: Vec<usize>, r: &mut Rng| {
            let mut v: Vec<(u64, usize)> = v.into_iter().map(|d| (r.next_u64(), d)).collect();
            v.sort_unstable();
            v.into_iter().map(|x| x.1).collect::<Vec<_>>()
        };
        let ins = shuffled(
            open.iter()
                .copied()
                .filter(|&d| doors[d].lower == id)
                .collect(),
            &mut r,
        );
        let mut ins: Vec<usize> = ins.into_iter().filter(|d| !first.contains(d)).collect();
        if kind == Kind::Shaft {
            ins.sort_by(|a, b| doors[*b].at.y.total_cmp(&doors[*a].at.y));
        }
        ins.splice(0..0, first.iter().copied().filter(|d| open.contains(d)));
        let mut outs = shuffled(
            open.iter()
                .copied()
                .filter(|&d| doors[d].upper == id)
                .collect(),
            &mut r,
        );
        let mut left: Vec<usize> = Vec::new();
        for d in ins {
            let from = work.door_pose(d);
            // The ways out there is height enough to reach; the nearest in height for tunnels.
            let can = |o: usize| {
                let q = &doors[o].at;
                let fall = from.p.y - q.y;
                let far = len2(from.p.x - q.x, from.p.z - q.z);
                fall > 0.0 && fall / tan(slope.to_radians()) > far + 20.0
            };
            let mut open: Vec<usize> = outs.iter().copied().filter(|&o| can(o)).collect();
            if kind == Kind::Shaft {
                open.sort_by(|a, b| doors[*a].at.y.total_cmp(&doors[*b].at.y));
            }
            if kind == Kind::Tunnels {
                open.sort_by(|a, b| doors[*b].at.y.total_cmp(&doors[*a].at.y));
            }
            // Two wind down a shaft; whoever comes after finds a way round them. And where the
            // kind's own way does not fit, any way will do.
            let own = if kind == Kind::Shaft && work.lines.len() >= 2 {
                Kind::Tunnels
            } else {
                kind
            };
            // With the place's highlight if it fits, else without.
            let near = if own == Kind::Cavern { 2 } else { 5 };
            let special = highlight.filter(|_| kind != Kind::Shaft);
            let wound = round >= 2 * set.rounds + AGAIN;
            let ways = [
                (own, special.map(|_| 3)),
                (own, None),
                (Kind::Cavern, None),
                (Kind::Shaft, wound.then_some(4)),
            ];
            let line = ways
                .into_iter()
                .enumerate()
                .filter(|(i, (_, n))| matches!(i, 1 | 2) || n.is_some())
                .find_map(|(i, (k, _))| {
                    let (n, want) = [(3, special), (near, None), (4, None), (4, None)][i];
                    open.iter().take(n).find_map(|&o| {
                        let to = work.door_pose(o);
                        Some((o, work.through(&from, &to, k, want, &mut r)?))
                    })
                });
            match line {
                Some((o, l)) => {
                    outs.retain(|&x| x != o);
                    work.add(l);
                }
                None => left.push(d),
            }
        }
        // Doors left over: a line in joins one that goes through, a line out leaves one.
        let mut unserved = Vec::new();
        for (d, is_in) in left
            .into_iter()
            .map(|d| (d, true))
            .chain(outs.into_iter().map(|d| (d, false)))
        {
            let pose = [work.door_pose(d)];
            let line = (0..3).find_map(|_| {
                if is_in {
                    work.join(&pose, &work.seats(false), &mut r)
                } else {
                    work.join(&work.seats(true), &pose, &mut r)
                }
            });
            match line {
                Some(l) => work.add(l),
                None => unserved.push(d),
            }
        }
        // One link has the highlight as well: a fork that leads to it.
        if let Some(h) = highlight.filter(|_| kind != Kind::Shaft) {
            if let Some(l) = work.detour(h, &mut r) {
                work.add(l);
            }
        }
        // The links between the lines: first out of the longest stretches without a choice,
        // where riders miss one most, then anywhere.
        let mut spent: Vec<(usize, f64)> = Vec::new();
        while work.lines.len() < 60 {
            let (from, to) = (work.seats(true), work.seats(false));
            let Some((stretch, from)) = work.barest(&from, &spent) else {
                break;
            };
            match work.join(&from, &to, &mut r) {
                Some(l) => work.add(l),
                None => spent.push(stretch),
            }
        }
        let mut dry = 0;
        while dry < 8 && work.lines.len() < 60 {
            let laid: f64 = work.lines.iter().map(|l| l.len).sum();
            let splits = work
                .lines
                .iter()
                .filter(|l| matches!(l.from, End::On(..)) && !l.change)
                .count();
            if laid < set.split_every * (splits as f64 + 0.5) {
                break;
            }
            match work.join(&work.seats(true), &work.seats(false), &mut r) {
                Some(l) => {
                    work.add(l);
                    dry = 0;
                }
                None => dry += 1,
            }
        }
        work.small(&mut draws(self.seed, id, 70 + 2 * again + round as i64));
        // (Last, by numbers of their own: every other line is what it would be without them.)
        if set.dead_ends {
            work.dead_ends(&mut draws(self.seed, id, 92), &mut draws(self.seed, id, 93));
        }
        let ring = work.ring.1.wide * work.flat;
        Dug {
            id,
            kind,
            heart: work.heart,
            highlight,
            ring,
            doors: doors.to_vec(),
            lines: work.lines,
            lanes: work.lanes,
            stops: work.stops,
            dead: work.dead,
            in_way: Vec::new(),
            unserved,
            crew: draws(self.seed, id, 60).next_u64(),
            rounds: round + 1,
        }
    }
}
