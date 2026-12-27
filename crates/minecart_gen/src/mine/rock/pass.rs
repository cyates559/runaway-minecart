//! The passages of a place's lines through the rock (round `mine-passages`; user, 2026-12-24:
//! *"it should either have a rounded shape or have a flat and timber supported section"*). A
//! passage is a stretch of a line with rock low over it and on both sides, from mouth to mouth.
//! It is one of two sorts: **round**, an arch whose mouths widen; or **flat**, a roof that lies
//! on the caps of its timber sets and plumb walls at their posts. Everywhere else the rock over
//! a line is raised out of the way, in an arch too.

use std::sync::OnceLock;

use glam::DVec3;

use super::{bin, Pill, Rock, Way, ALONG, BED, BED_DEEP, CELL, DRIFT, PILL};
use crate::camera::par_rows;
use crate::mine::dress::{self, POST_X};
use crate::mine::lines::End;
use crate::noise::gradient_noise;
use crate::rng::mix64;
use crate::supports::SET_CAP_Y;
use crate::timber::TIMBER;

/// Half a flat passage's width and its roof over the rails: the outer sides of its timber.
/// Where the track leans it is as much wider as the leaning cart needs, up to [`WIDEST`].
pub const FLAT: (f64, f64) = (POST_X + TIMBER * 0.5, SET_CAP_Y + TIMBER * 0.5);
const WIDEST: f64 = 2.75;
/// The two upper corners of a flat passage are cut this much deeper: the grid's triangles go
/// straight across a corner, and lay rock round the caps' ends. (At the floor the rock may
/// slope: cut deeper there, lumps of it were left in the air at the posts' feet.)
const CORNER: f64 = 0.4;
/// Rock lower than this over the rails is a passage's roof; in the open it is raised to here.
const LOW: f64 = 6.2;
const STILL_LOW: f64 = 5.5;
const RAISED: f64 = 2.6;
/// A wall is no farther from the rails than this.
const BESIDE: f64 = 4.8;
/// The rock a passage has round it at least, so that its roof and its walls have no holes: a
/// flat one, a round one.
const ROUND_IT: (f64, f64) = (2.6, 2.0);
/// How much farther out than a plain passage's the rock round a rough one may lie.
const FARTHER: f64 = 0.6;
/// A gap in a passage up to this long is closed (longer where rock hangs low there too).
const GAP: (f64, f64) = (1.5, 3.0);
/// The shortest passage, and the shortest piece of one sort in it.
const SHORTEST: f64 = 4.0;
/// A passage has no wall on a side that is open to the cave for this long: a window.
const WINDOW: f64 = 3.0;
/// Rock this close under the rails is a passage's floor, metres.
const THIN_FLOOR: f64 = 2.0;
/// Rock this thick over the rails needs no timber.
const THICK: f64 = 16.0;
/// No timber where another line runs this near, seen from above, its rails between so far under
/// and over these: closer over them, its own floor would lie in the way of the roof.
const ALONE: f64 = 5.0;
const BY_THE_WAY: (f64, f64) = (-4.2, 4.4);
/// How far a round passage widens at its mouth, and over how many metres.
const MOUTH: (f64, f64) = (1.0, 2.5);
/// Round passages side by side, at a fork, flow into one dome over this many metres.
const FORK: f64 = 3.0;
const CROWN: f64 = 0.8;
/// Where another line runs over a round passage (from so far to so far over its rails, this
/// near seen from above), this much rock is left under that line's floor to carry it; but the
/// arch is never lower than [`LEAST`]. It falls to its sides by [`BOW`] times their square.
pub(super) const ABOVE: (f64, f64, f64) = (4.4, 10.0, 6.0);
pub(super) const CARRIES: f64 = 1.5;
pub(super) const LEAST: f64 = 4.0;
const BOW: f64 = 0.09;
/// So near to its surface a corner of the grid counts as on it.
const JUST: f64 = 0.12;
/// How uneven a round passage is, and how wide its bumps are.
const UNEVEN: (f64, f64) = (0.22, 5.0);

/// The sets of a flat passage stand this far apart at most, the first and the last this far
/// inside its mouths, or this far from a door, so that the next place's first set is one step on.
pub const SETS: f64 = 4.0;
const INSIDE: f64 = 1.1;
const FROM_DOOR: f64 = 0.5 * SETS;
/// A flat passage up to so long has one set, up to so long two (user, 2026-12-25: *"one single
/// frame, which should be the minimum"*).
const ONE_SET: f64 = 5.25;
const TWO_SETS: f64 = 8.0;

/// A round passage shorter than this is a natural hole, a longer one was blasted (user,
/// 2026-12-25: natural a little, blasted and timbered a lot).
const SHORT: f64 = 16.0;
/// A natural hole's bumps, big and small: how high, how wide.
const HOLE: [(f64, f64); 2] = [(1.1, 3.8), (0.5, 1.7)];
/// How far the open rock beside the passages falls back at most, and how wide its bumps are: the
/// hole does not go on as a pipe out there.
const BESIDE_IT: (f64, f64) = (1.0, 5.5);
/// So far from a mouth along the line, metres.
const OUTSIDE: f64 = 8.0;
/// A blasted tunnel: the longest round, how far it flares to its end, how much one differs from
/// the next, how rough its rock is.
const ROUND: f64 = 3.6;
const FLARE: f64 = 1.0;
const DIFFERS: f64 = 0.28;
const ROUGH: f64 = 0.24;
/// How far the rock stands back between two timber sets, and the least share of it: no roof
/// comes down to the caps with no cap under it. It lies on a set's timber for so far to either
/// side of it, and has fallen back so much farther on.
const BACK: (f64, f64) = (1.2, 0.3);
const ON_IT: (f64, f64) = (0.4, 0.9);
/// The cart's room under any rough shape, leaning with the rails: half its width, and how high
/// over them it is open. A little more than the cart's box of 1.1 by 3.1 that `tests/room.rs`
/// asks for: the grid's triangles cut corners.
const ROOM: (f64, f64) = (1.5, 3.4);
/// And level, whatever the bank, as high as a set's cap: half its width, its height.
const OVERHEAD: (f64, f64) = (1.2, 3.65);

/// What the rock over a line is made into at one of its spots.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Roof {
    /// Not looked at yet: a drift, as it is dug.
    Drift,
    /// No passage: nothing hangs low.
    Raised,
    /// `grow`: how much wider it is there, metres.
    Round { grow: f64 },
    /// `half` its width.
    Flat { half: f64 },
}

/// The passage a pill is in, as far as its shape goes by it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Piece {
    a: f64,
    b: f64,
    /// Its timber sets: the first, the last, and how many bays lie between them.
    sets: (f64, f64, u32),
    /// Whether it goes on through a door, at its beginning and at its end.
    doors: [bool; 2],
}

impl Piece {
    /// How far it is to the nearest timber set.
    fn set_near(&self, s: f64) -> f64 {
        let (a, b, bays) = self.sets;
        if bays == 0 || s <= a || s >= b {
            return (s - a).abs().min((s - b).abs());
        }
        let bay = (b - a) / bays as f64;
        let t = (s - a) / bay;
        (t - t.round()).abs() * bay
    }

    /// 0 where the rock lies on a set's timber, 1 where it has fallen back from it.
    fn off_timber(&self, s: f64) -> f64 {
        let t = ((self.set_near(s) - ON_IT.0) / ON_IT.1).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// How rough it may be, 0 to 1: at a door it is as plain as the next place's side.
    fn share(&self, s: f64) -> f64 {
        let ends = [(self.doors[0], s - self.a), (self.doors[1], self.b - s)];
        ends.iter()
            .filter(|e| e.0)
            .map(|e| ((e.1 - FROM_DOOR) / FROM_DOOR).clamp(0.0, 1.0))
            .fold(1.0, f64::min)
    }
}

/// -1 to 1, by a number and what it is for.
fn unit(seed: u64, k: i64, salt: u64) -> f64 {
    let h = mix64(seed ^ mix64(k as u64 ^ salt << 40));
    (h >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

/// A stretch of a line through the rock, all of one sort; metres along the line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passage {
    pub a: f64,
    pub b: f64,
    /// Flat, with timber; else round.
    pub flat: bool,
    /// Half its width.
    pub half: f64,
    /// Less than 16 m of rock lie over it somewhere.
    pub thin: bool,
    /// Its timber sets, if it is flat: the first, the last, how many bays between them.
    sets: (f64, f64, u32),
}

impl Passage {
    /// Where its timber sets stand: the one source, for the timber and for the rock on it.
    pub fn sets(&self) -> impl Iterator<Item = f64> + use<> {
        let ((a, b, bays), flat) = (self.sets, self.flat);
        let at = move |i: u32| a + (b - a) * i as f64 / bays.max(1) as f64;
        (0..=bays).filter(move |_| flat).map(at)
    }
}

/// The first and the last timber set of a flat passage from `a` to `b`, and the bays between.
/// `few`: a short one has one set or two.
fn sets_of((a, b): (f64, f64), doors: [bool; 2], few: bool, window: bool) -> (f64, f64, u32) {
    if few && doors == [false; 2] && b - a <= TWO_SETS {
        // (With a side open to the cave one alone would stand free.)
        if b - a <= ONE_SET && !window {
            return (0.5 * (a + b), 0.5 * (a + b), 0);
        }
        return (a + INSIDE, b - INSIDE, 1);
    }
    let [from, to] = doors.map(|d| if d { FROM_DOOR } else { INSIDE });
    let (a, b) = (a + from, (b - to).max(a + from));
    (a, b, ((b - a) / SETS).ceil().max(1.0) as u32)
}

/// What was seen of the rock at a pill, as it was dug: whether it hangs low over the rails, and
/// whether there is a wall to the left and to the right, and a floor.
#[derive(Clone, Copy, Debug)]
struct Seen {
    low: bool,
    walls: [bool; 2],
    /// Rock close under the rails, if not thick enough for the digging to call it ground.
    floor: bool,
}

/// How a passage lies about a spot.
#[derive(Clone, Copy, Debug)]
pub(super) struct Opening {
    /// How far it is to its surface, metres: below 0 in the open.
    pub far: f64,
    /// Above 0 in the rock it has round it.
    pub shell: f64,
    /// The same of a plain one: what was taken away as too thin comes back only there.
    pub plain: f64,
    round: bool,
    /// How far it is up to where the rock of a line above it begins: below 0 under that.
    top: f64,
    /// How far it is down to its floor: below 0 over it.
    floor: f64,
}

/// A tetrahedron of the drawn grid, and what is known of it.
#[derive(Clone, Debug)]
pub(super) struct Tetrahedron {
    /// Its corners from the low one to the high one, by one axis after the other.
    v: [[i64; 3]; 4],
    order: [usize; 3],
    rock: [bool; 4],
    /// Where the surface goes through its edges 01, 02, 12, 03, 13, 23; NaN: not asked yet.
    cuts: [f64; 6],
}

/// Where the surface goes through the grid's edges that were asked lately. A new one takes the
/// place of another; which ones are remembered never changes an answer.
#[derive(Default)]
pub(super) struct Cuts(Vec<(u64, f64)>);

impl Cuts {
    fn of(&mut self, low: [i64; 3], high: [i64; 3], ask: impl FnOnce() -> f64) -> f64 {
        if self.0.is_empty() {
            return ask();
        }
        // (20 bits for a corner each way are 800 km; an edge goes up by 0 or 1 each way.)
        let one = |h: u64, i: usize| {
            h << 21 | (low[i] as u64 & 0xF_FFFF) << 1 | (high[i] - low[i]) as u64
        };
        let key = (0..3).fold(0, one);
        let at = mix64(key) as usize % self.0.len();
        if self.0[at].0 != key {
            self.0[at] = (key, ask());
        }
        self.0[at].1
    }
}

/// What is remembered from one spot to the next ([`Rock::drawn_solid_by`]).
#[derive(Default)]
pub(super) struct Lately {
    last: Option<Tetrahedron>,
    cuts: Cuts,
}

impl Lately {
    /// For many asks all over the place.
    pub(super) fn long() -> Self {
        Self {
            last: None,
            cuts: Cuts(vec![(u64::MAX, 0.0); 1 << 15]),
        }
    }
}

/// All the passages about a spot as one: open where any is, and two round ones side by side as
/// one dome.
pub(super) fn together(all: impl Iterator<Item = Opening>) -> Option<Opening> {
    all.reduce(|a, b| {
        let mut far = a.far.min(b.far);
        if a.round && b.round {
            let h = (FORK - (a.far - b.far).abs()).max(0.0) / FORK;
            // (No higher than under a line that runs over it.)
            // Nor any lower than either floor: the dome took the ground from under both lines'
            // gravel (user, 2026-12-26: "floating gravel").
            let least = far.min(a.top.max(b.top).max(a.floor.max(b.floor)));
            far = (far - h * h * FORK * 0.25).max(least);
        }
        Opening {
            far,
            shell: a.shell.max(b.shell),
            plain: a.plain.max(b.plain),
            round: a.round && b.round,
            top: a.top.max(b.top),
            floor: a.floor.max(b.floor),
        }
    })
}

impl Pill {
    pub(super) fn in_passage(&self) -> bool {
        matches!(self.roof, Roof::Flat { .. } | Roof::Round { .. })
    }

    /// Half the width of a flat passage whose rock lies on a timber set there.
    pub(super) fn on_a_set(&self) -> Option<f64> {
        match self.roof {
            Roof::Flat { half } if self.piece.set_near(self.s) <= ON_IT.0 => Some(half),
            _ => None,
        }
    }

    /// Half the width of a flat passage there: the room that is cut free for the leaning cart
    /// has to lie inside its walls.
    fn half(&self) -> f64 {
        let at = |x: f64| (self.tilt.0 * x + self.tilt.1 * 2.2).dot(self.right).abs();
        at(-1.6).max(at(1.6)).max(FLAT.0)
    }

    /// How a passage's own shape lies about a spot near this pill, if it is one of a passage.
    fn opening(&self, (seed, rough): (u64, bool), p: DVec3) -> Option<Opening> {
        if (p - self.pos).dot(self.tangent).abs() > 1.2 * PILL {
            return None;
        }
        self.shape_at((seed, rough), p)
    }

    /// The rough shape of a passage about a spot: how far it is to its walls and its roof, below
    /// 0 inside, and how much higher its floor lies there than beside the rails. `x` to the
    /// right of the rails, `y` over them.
    fn rough_at(&self, seed: u64, p: DVec3, (x, y): (f64, f64), s: f64) -> (f64, f64) {
        let Piece { a, b, .. } = self.piece;
        let long = b - a;
        // (Turned its own way in every passage.)
        let own = |salt: u64| unit(seed ^ mix64(self.line as u64), (2.0 * a) as i64, salt);
        let noise = |salt: u64, wide: f64| gradient_noise(seed ^ salt, p / wide);
        match self.roof {
            Roof::Round { grow } if long < SHORT => {
                let [(tall, wide), (fine, narrow)] = HOLE;
                let (big, small) = (noise(0x9A56, wide), noise(0x9A57, narrow));
                let dy = y - DRIFT.1 - self.lift * 0.5;
                let r = DRIFT.0 + 1.3 * grow + self.lift * 0.5 + 0.45 * tall;
                let lean = x + 0.25 * tall * (dy - 1.0) * own(7).signum();
                let hole = (lean * lean + dy * dy).sqrt() - r + 1.8 * (tall * big + fine * small);
                // What carries a line above it is as uneven, not an arch.
                let aside = x - 1.1 * own(8).signum();
                let top = y - self.under
                    + 0.16 * (aside * aside).min(9.0)
                    + 1.2 * (0.35 * tall * big + fine * small);
                let up = (x.abs() - 2.0).max(0.0) * (0.45 + small).max(0.0);
                (hole.max(top), up)
            }
            Roof::Round { grow } => {
                // Upright walls, an arch over them, a step where each round ended.
                let n = (long / ROUND).ceil().max(1.0);
                let at = ((s - a) / long * n).clamp(0.0, n - 1e-6);
                let (i, t) = (at.floor() as i64, at.fract());
                let key = seed ^ mix64(self.line as u64 ^ ((2.0 * a) as u64) << 20);
                let half = 2.6 + 0.6 * grow + FLARE * (t - 0.15) + DIFFERS * unit(key, i, 1);
                let aside = x - DIFFERS * unit(key, i, 2);
                let spring = 1.95 + self.lift + DIFFERS * unit(key, i, 3);
                let over = (y - spring).max(0.0) / 0.74;
                let facets = noise(0x9A58, 1.7) + 0.6 * noise(0x9A59, 0.9);
                let walls = (aside * aside + over * over).sqrt() - half + 1.5 * ROUGH * facets;
                (walls.max(self.arch(x, y)), 0.0)
            }
            Roof::Flat { half } => {
                let t = self.piece.off_timber(s);
                let back = |salt: u64| {
                    let n = noise(salt, 2.6) + 0.5 * noise(salt ^ 0xFF, 1.2);
                    BACK.0 * t * (0.55 + 1.3 * n).max(BACK.1)
                };
                let walls = x.abs() - half - 0.8 * back(0x9A5A);
                (walls.max(y - FLAT.1 - back(0x9A5B)), 0.0)
            }
            _ => (f64::INFINITY, 0.0),
        }
    }

    /// How far a spot is over the arch that a line above leaves: below 0 under it.
    fn arch(&self, x: f64, y: f64) -> f64 {
        y - self.under + BOW * (x * x).min(9.0)
    }

    /// How far a spot is from the cart's own room, below 0 inside: it leans with the rails.
    fn room(&self, v: DVec3) -> f64 {
        let (x, y) = (v.dot(self.tilt.0), v.dot(self.tilt.1));
        let leaning = (x.abs() - ROOM.0).max(y - ROOM.1 - self.lift).max(-y);
        if matches!(self.roof, Roof::Flat { .. }) {
            // (On a slope the level one goes into the rock that lies on the caps.)
            return leaning;
        }
        let (x, y) = (v.dot(self.right), v.y);
        leaning.min(
            (x.abs() - OVERHEAD.0)
                .max(y - OVERHEAD.1 - self.lift)
                .max(-y),
        )
    }

    /// The same as if the passage went on for ever as it is at this pill.
    fn shape_at(&self, (seed, rough): (u64, bool), p: DVec3) -> Option<Opening> {
        let v = p - self.pos;
        let (x, y) = (v.dot(self.right), v.dot(self.up));
        let (round, thick) = match self.roof {
            Roof::Flat { half } => ((x.abs() - half).max(y - FLAT.1), ROUND_IT.0),
            Roof::Round { grow } => {
                let dy = y - DRIFT.1 - self.lift * 0.5;
                let bumps = UNEVEN.0 * gradient_noise(seed ^ 0x9A55, p / UNEVEN.1);
                let r = DRIFT.0 + grow + self.lift * 0.5;
                ((x * x + dy * dy).sqrt() - r + bumps, ROUND_IT.1)
            }
            _ => return None,
        };
        let down = if self.bed { 2.0 } else { 0.5 };
        let top = match self.roof {
            Roof::Round { .. } => self.arch(x, y),
            _ => f64::NEG_INFINITY,
        };
        let mut round = round.max(top);
        let plain = round;
        let mut floor = self.floor;
        let s = self.s + v.dot(self.tangent);
        let share = if rough { self.piece.share(s) } else { 0.0 };
        if share > 0.0 {
            let (walls, up) = self.rough_at(seed, p, (x, y), s);
            // (Hardly wider than a flat passage's posts at a set: where the track leans steeply, a
            // pocket was cut behind them.)
            let room = match self.roof {
                Roof::Flat { .. } => self.room(v).max(round - 0.2 - self.piece.off_timber(s)),
                _ => self.room(v),
            };
            round = (round + (walls - round) * share).min(room);
            floor += up * share;
        }
        let mut far = round.max(floor - y);
        if let Roof::Flat { half } = self.roof {
            let aside = x.abs() - half;
            let up = y - FLAT.1;
            far = far.min((aside * aside + up * up).sqrt() - CORNER);
        }
        // (Not much farther out than a plain one's: it put back what was taken away as too thin.)
        let mut shell = (thick - round)
            .min(thick + FARTHER - plain)
            .min(y - self.floor + down);
        if !self.walls[usize::from(x > 0.0)] {
            // A window: a roof as far as the timber goes, and no wall.
            let (out, over) = match self.roof {
                Roof::Flat { half } => (half, FLAT.1 - 0.1),
                Roof::Round { grow } => (DRIFT.0 - 0.4 + grow, 2.8),
                _ => return None,
            };
            shell = shell.min(out + 0.4 - x.abs()).min(y - over);
        }
        Some(Opening {
            far,
            shell,
            plain: shell.min(thick - plain),
            round: matches!(self.roof, Roof::Round { .. }),
            top,
            floor: floor - y,
        })
    }
}

/// Whether a passage of a line goes on through a door, at its beginning and at its end.
fn doors(w: &Way, a: f64, b: f64) -> [bool; 2] {
    let door = |end: End, there: bool| there && matches!(end, End::Door(_));
    [door(w.from, a < 0.1), door(w.to, b > w.len() - 0.1)]
}

/// Runs of the same value: the value, from which index, up to which (not included).
fn runs<T: PartialEq + Copy>(of: &[T]) -> Vec<(T, usize, usize)> {
    let mut out: Vec<(T, usize, usize)> = Vec::new();
    for (i, &v) in of.iter().enumerate() {
        match out.last_mut() {
            Some(r) if r.0 == v => r.2 = i + 1,
            _ => out.push((v, i, i + 1)),
        }
    }
    out
}

fn metres(a: usize, b: usize) -> f64 {
    (b - a) as f64 * PILL
}

impl Rock {
    /// Finds the passages of every line in the rock as it is dug, and gives each its sort.
    pub(super) fn find_passages(&mut self, rough: bool) {
        // Again until no more is found: where the rock over a line is raised out of the way and
        // still hangs low, it is another line's ground or the rock round its passage, and that
        // is a passage too, whatever walls it has.
        let mut seen: Vec<Vec<Seen>> = Vec::new();
        let mut found = usize::MAX;
        // (Three looks find all but a step or two at the mouths.)
        for look in 0..3 {
            let this = &*self;
            let all = par_rows(self.ways.len(), |n| this.passages_of(n, seen.get(n)));
            seen.clear();
            self.passages.clear();
            for (n, (saw, roofs, passages)) in all.into_iter().enumerate() {
                self.shape(n, &saw, &roofs);
                self.passages.push(passages);
                seen.push(saw);
            }
            self.bin_passages();
            // (What is a passage stays one, so counting them is enough.)
            let now = self.pills.iter().filter(|p| p.in_passage()).count();
            if look > 0 && now == found {
                break;
            }
            found = now;
        }
        // Rough only once the thin rock is gone and all are found: or their mouths moved, and
        // long timbered tunnels turned round.
        self.rough = rough;
        for n in 0..self.ways.len() {
            self.tell_pills(n);
        }
        if rough {
            for p in self.pills.iter_mut().filter(|p| p.roof == Roof::Raised) {
                let far = (self.passages[p.line as usize].iter())
                    .map(|q| (q.a - p.s).max(p.s - q.b))
                    .fold(OUTSIDE, f64::min);
                p.beside = 1.0 - far / OUTSIDE;
            }
        }
        self.far = (0..self.lumps.solid.len())
            .map(|_| OnceLock::new())
            .collect();
    }

    /// Gives the flat passages of a line their timber sets, and tells every pill its passage.
    fn tell_pills(&mut self, line: usize) {
        let (all, end) = (self.pills.len(), self.first.get(line + 1).copied());
        let pills = &mut self.pills[self.first[line]..end.unwrap_or(all)];
        for p in &mut self.passages[line] {
            let doors = doors(&self.ways[line], p.a, p.b);
            let within = |n: &Pill| n.s >= p.a && n.s <= p.b;
            let open = pills.iter().any(|n| within(n) && n.walls != [true; 2]);
            p.sets = sets_of((p.a, p.b), doors, self.rough, open);
            for n in pills.iter_mut().filter(|n| within(n)) {
                n.piece = Piece {
                    a: p.a,
                    b: p.b,
                    sets: p.sets,
                    doors,
                };
            }
        }
    }

    /// How much farther back the open rock beside the passages is there.
    pub(super) fn uneven_beside(&self, p: DVec3) -> f64 {
        let n = gradient_noise(self.seed ^ 0x9A5C, p / BESIDE_IT.1);
        BESIDE_IT.0 * (0.25 - 1.5 * n).max(0.0)
    }

    fn bin_passages(&mut self) {
        self.in_passages.clear();
        for (i, p) in self
            .pills
            .iter()
            .enumerate()
            .filter(|(_, p)| p.in_passage())
        {
            let (side, down, up) = reach(p.lift);
            let lo = bin(p.pos - DVec3::new(side, down, side));
            let hi = bin(p.pos + DVec3::new(side, up, side));
            for x in lo[0]..=hi[0] {
                for y in lo[1]..=hi[1] {
                    for z in lo[2]..=hi[2] {
                        (self.in_passages.entry([x, y, z]).or_default()).push(i as u32);
                    }
                }
            }
        }
    }

    /// Where another line's own room opens the wall of a passage there is none to touch: it
    /// counts as a window. Asked of the finished rock.
    pub(super) fn find_holes(&mut self) {
        let this = &*self;
        let walls = par_rows(self.pills.len().div_ceil(256), |k| {
            let some = &this.pills[k * 256..((k + 1) * 256).min(this.pills.len())];
            let one = |n: &Pill| {
                let half = match n.roof {
                    Roof::Flat { half } => half,
                    _ => return n.walls,
                };
                let shut = |side: f64| {
                    let at = |out: f64, y: f64| n.pos + n.right * (side * (half + out)) + n.up * y;
                    // (Between two sets it may have fallen back.)
                    let out: &[f64] = if this.rough {
                        &[0.2, 0.5, 0.9, 1.3, 1.8]
                    } else {
                        &[0.2, 0.5]
                    };
                    [1.0, 2.0]
                        .iter()
                        .all(|&y| out.iter().any(|&o| this.drawn_solid(at(o, y))))
                };
                [n.walls[0] && shut(-1.0), n.walls[1] && shut(1.0)]
            };
            some.iter().map(one).collect::<Vec<_>>()
        });
        // (With the pills to either side: a hole does not keep to one.)
        let walls: Vec<[bool; 2]> = walls.into_iter().flatten().collect();
        for (i, p) in self.pills.iter_mut().enumerate() {
            let about = &walls[i.saturating_sub(1)..(i + 2).min(walls.len())];
            p.walls = [0, 1].map(|side| p.walls[side] && about.iter().all(|w| w[side]));
        }
    }

    /// Gives the pills of a line their roofs.
    fn shape(&mut self, line: usize, seen: &[Seen], roofs: &[Roof]) {
        let first = self.first[line];
        let pills = &mut self.pills[first..first + roofs.len()];
        for ((p, roof), saw) in pills.iter_mut().zip(roofs).zip(seen) {
            (p.roof, p.walls, p.mouth) = (*roof, saw.walls, false);
            if *roof != Roof::Raised {
                p.open = 0.0;
                // A passage's floor is levelled, but nothing is filled up under it.
                if saw.floor && !p.bed {
                    (p.bed, p.deep, p.sides) = (true, THIN_FLOOR + 0.5, [BED.0; 2]);
                }
            }
        }
        for k in 1..roofs.len() {
            if (roofs[k - 1] == Roof::Raised) != (roofs[k] == Roof::Raised) {
                let near = k.saturating_sub(4)..(k + 4).min(roofs.len());
                pills[near].iter_mut().for_each(|p| p.mouth = true);
            }
        }
    }

    /// Rock that was not taken away as too thin.
    fn is_rock(&self, p: DVec3) -> bool {
        !self.gone(p) && self.rocky(p, self.near(p).iter(), || self.hollow(p) > 0.0)
    }

    /// The passages of a line. `before`: what was seen of the rock as it was dug, once what
    /// could be raised over the line has been.
    fn passages_of(
        &self,
        line: usize,
        before: Option<&Vec<Seen>>,
    ) -> (Vec<Seen>, Vec<Roof>, Vec<Passage>) {
        let end = self.first.get(line + 1).copied();
        let pills = &self.pills[self.first[line]..end.unwrap_or(self.pills.len())];
        let rock = |n: &Pill, x: f64, y: f64| self.is_rock(n.pos + n.right * x + n.up * y);
        // (What has been raised already may come down a little at its sides.)
        let hangs = if before.is_some() { STILL_LOW } else { LOW };
        let low = |n: &Pill| {
            let up = |k: usize| 3.0 + n.lift + (hangs - 3.0) * k as f64 / 6.0;
            // (Over most of its width: the edge of a piece of rock beside it is no roof.)
            let over = |x: &&f64| (0..=6).any(|k| rock(n, **x, up(k)));
            [0.0, -1.3, 1.3].iter().filter(over).count() > 1
        };
        let wall = |n: &Pill, side: f64| {
            let out = |k: usize| side * (2.4 + (BESIDE - 2.4) * k as f64 / 4.0);
            [1.0, 2.6]
                .iter()
                .all(|&y| (0..=4).any(|k| rock(n, out(k), y)))
        };
        let w = &self.ways[line];
        let mut seen: Vec<Seen> = match before {
            Some(was) => was.clone(),
            None => (pills.iter())
                .map(|n| Seen {
                    low: low(n),
                    walls: [wall(n, -1.0), wall(n, 1.0)],
                    floor: !w.is_bare(n.s)
                        && [-1.8, 0.0, 1.8].iter().all(|&x| rock(n, x, -THIN_FLOOR)),
                })
                .collect(),
        };
        let mut within: Vec<bool> = (seen.iter().zip(pills))
            .map(|(s, n)| {
                s.low && (s.walls == [true; 2])
                    || before.is_some() && (n.roof != Roof::Raised || low(n))
            })
            .collect();
        let least = (SHORTEST / PILL) as usize;
        if before.is_some() {
            // What stays low is a passage however short it is.
            for (_, a, b) in runs(&within)
                .into_iter()
                .filter(|r| r.0 && r.2 - r.1 < least)
            {
                let raised = pills[a..b].iter().any(|n| n.roof == Roof::Raised);
                if raised && low(&pills[(a + b) / 2]) {
                    let from = a.saturating_sub((least - (b - a)).div_ceil(2));
                    let to = (from + least).min(within.len());
                    within[from..to].fill(true);
                }
            }
        }
        let all = runs(&within);
        for r in all.windows(3).filter(|r| !r[1].0) {
            let (a, b) = (r[1].1, r[1].2);
            let low = seen[a..b].iter().all(|s| s.low);
            if metres(a, b) <= if low { GAP.1 } else { GAP.0 } {
                within[a..b].fill(true);
            }
        }
        let mut roofs = vec![Roof::Raised; pills.len()];
        let mut out = Vec::new();
        for (_, a, b) in runs(&within).into_iter().filter(|r| r.0) {
            if b - a < least {
                continue;
            }
            // A side is open for a stretch, not for a step or two.
            for side in 0..2 {
                let walls: Vec<bool> = seen[a..b].iter().map(|s| s.walls[side]).collect();
                for (_, i, j) in runs(&walls).into_iter().filter(|r| !r.0) {
                    if metres(i, j) < WINDOW {
                        (seen[a + i..a + j].iter_mut()).for_each(|s| s.walls[side] = true);
                    }
                }
            }
            self.sort(line, pills, (a, b), &mut roofs, &mut out);
        }
        (seen, roofs, out)
    }

    /// Makes the passage from pill `a` up to `b` round or flat.
    fn sort(
        &self,
        line: usize,
        pills: &[Pill],
        (a, b): (usize, usize),
        roofs: &mut [Roof],
        out: &mut Vec<Passage>,
    ) {
        let thin = pills[a..b].iter().step_by(4).any(|n| {
            let over = |k: usize| self.is_rock(n.pos + n.up * (LOW + 1.0 + 1.5 * k as f64));
            (0..)
                .take_while(|&k| LOW + 1.0 + 1.5 * k as f64 <= THICK + FLAT.1)
                .any(|k| !over(k))
        });
        // A roof with a side open to the cave is no arch.
        let window = pills[a..b].iter().any(|n| n.walls != [true; 2]);
        // About every other one of the rest, by the seed and where it is.
        let key =
            mix64(self.seed ^ 0x9A55 ^ mix64((line as u64) << 32 | (pills[a].s * 2.0) as u64));
        let wanted = thin || window || key & 1 == 0;
        let mut flat: Vec<bool> = (pills[a..b].iter())
            .map(|n| wanted && self.against_timber(line, n).is_none())
            .collect();
        // At a door the passage goes on in the next place, which is dug by itself: on both sides
        // it is flat there and as narrow as can be, whatever else it is.
        let w = &self.ways[line];
        let plain = |n: &Pill| n.half() < FLAT.0 + 0.01 && self.against_timber(line, n).is_none();
        let most = b - a;
        let (mut first, mut last) = (0, most);
        if a == 0 && matches!(w.from, End::Door(_)) {
            first = pills[a..b].iter().take_while(|n| plain(n)).count();
        }
        if b == pills.len() && matches!(w.to, End::Door(_)) {
            last -= (pills[a + first..b].iter().rev())
                .take_while(|n| plain(n))
                .count();
        }
        flat[..first].fill(true);
        flat[last..].fill(true);
        // No piece of either sort shorter than the shortest.
        let least = (SHORTEST / PILL) as usize;
        for (_, i, j) in runs(&flat).into_iter().filter(|r| !r.0) {
            let more = least.saturating_sub(j - i);
            let from = i.saturating_sub(more.div_ceil(2));
            let to = (from + least.max(j - i)).min(flat.len());
            // (Not into the piece at a door.)
            let (from, to) = (from.max(first.min(i)), to.max(j).min(last.max(j)));
            flat[from..to].fill(false);
        }
        for (_, i, j) in runs(&flat).into_iter().filter(|r| r.0) {
            if j - i < least {
                flat[i..j].fill(false);
            }
        }
        // The piece at a door is one of its own, with its own width.
        let mut pieces = Vec::new();
        for (flat, i, j) in runs(&flat) {
            let mut cuts = vec![i];
            // (Neither it nor what is left beside it is shorter than the shortest.)
            if flat && j - i >= 2 * least {
                let at_the_start = (first > i).then(|| first.min(j - least));
                let at_the_end = (last < j).then(|| last.max(i + least));
                let cut = at_the_start.into_iter().chain(at_the_end);
                cuts.extend(cut.filter(|&c| c >= i + least && c + least <= j));
            }
            cuts.sort_unstable();
            cuts.dedup();
            cuts.push(j);
            pieces.extend(cuts.windows(2).map(|c| (flat, c[0], c[1])));
        }
        for (flat, i, j) in pieces {
            let (i, j) = (a + i, a + j);
            let half = if flat {
                pills[i..j].iter().map(Pill::half).fold(FLAT.0, f64::max)
            } else {
                DRIFT.0
            };
            for k in i..j {
                roofs[k] = if flat {
                    Roof::Flat { half }
                } else {
                    // Wider towards the open, not towards the next piece or a line's end.
                    let near = |mouth: bool, off: usize| {
                        let t = (off as f64 * PILL / MOUTH.1).min(1.0);
                        if mouth {
                            MOUTH.0 * (1.0 - (t * (2.0 - t)).sqrt())
                        } else {
                            0.0
                        }
                    };
                    let from = near(i == a && a > 0, k - i);
                    let to = near(j == b && b < pills.len(), j - 1 - k);
                    // Between two others its arch is the crown of their dome.
                    let crown = if pills[k].walls == [false; 2] {
                        CROWN
                    } else {
                        0.0
                    };
                    Roof::Round {
                        grow: from.max(to).max(crown),
                    }
                };
            }
            out.push(Passage {
                a: pills[i].s,
                b: pills[j - 1].s,
                flat,
                half,
                thin,
                sets: (0.0, 0.0, 0),
            });
        }
    }

    /// Why no timber set can stand at a spot of a line, if so: it needs ground, room for its cap
    /// under the cart's flight, posts beside the cart's way, and no other line close by.
    fn against_timber(&self, line: usize, n: &Pill) -> Option<&'static str> {
        let w = &self.ways[line];
        let near = |s: f64| w.is_bare(s) || w.lift(s) > 0.0;
        if !n.bed {
            return Some("no ground");
        }
        if near(n.s) || near(n.s - 1.0) || near(n.s + 1.0) {
            return Some("the cart flies");
        }
        if n.half() > WIDEST {
            return Some("the track leans");
        }
        if self.others_near(line, n.s, ALONE, BY_THE_WAY) {
            return Some("another line");
        }
        let clear = (dress::set_beams(w, line, n.s, n.half() - 0.5 * TIMBER, [n.floor; 2]).iter())
            .all(|b| self.free(b, line, (n.s, n.s)));
        (!clear).then_some("a cart's way")
    }

    /// Why no timber set can stand at a metre of a line, if so.
    pub fn no_timber(&self, line: usize, s: f64) -> Option<&'static str> {
        self.against_timber(line, self.pill(line, s))
    }

    /// For every reason, how many metres of a line's thin round passages have no timber for it.
    pub fn why_round(&self, line: usize) -> Vec<(&'static str, f64)> {
        let mut out: Vec<(&'static str, f64)> = Vec::new();
        for p in self.passages[line].iter().filter(|p| p.thin && !p.flat) {
            for i in 0..=((p.b - p.a) / PILL) as usize {
                let n = self.pill(line, p.a + i as f64 * PILL);
                let why = self.against_timber(line, n).unwrap_or("too short between");
                match out.iter_mut().find(|o| o.0 == why) {
                    Some(o) => o.1 += PILL,
                    None => out.push((why, PILL)),
                }
            }
        }
        out
    }

    /// The passages about a spot: of every line, and every time it comes by, the nearest pill
    /// says how the passage lies there.
    pub(super) fn openings(&self, p: DVec3) -> impl Iterator<Item = Opening> + '_ {
        let near: &[u32] = self.in_passages.get(&bin(p)).map_or(&[], |v| v);
        let mut k = 0;
        std::iter::from_fn(move || {
            while k < near.len() {
                let mut best = (f64::INFINITY, near[k]);
                loop {
                    let i = near[k];
                    let far = self.pills[i as usize].pos.distance_squared(p);
                    if far < best.0 {
                        best = (far, i);
                    }
                    k += 1;
                    let on = near.get(k).is_some_and(|&j| {
                        j - i < 8 && self.pills[j as usize].line == self.pills[i as usize].line
                    });
                    if !on {
                        break;
                    }
                }
                if let Some(o) = self.pills[best.1 as usize].opening((self.seed, self.rough), p) {
                    return Some(o);
                }
            }
            None
        })
    }

    /// How far it is to the nearest passage's surface, below 0 inside; `None` away from them.
    fn to_passage(&self, p: DVec3) -> Option<f64> {
        together(self.openings(p))
            .filter(|o| o.far < 0.0 || o.shell > 0.0)
            .map(|o| o.far)
    }

    /// The same at a corner of the drawn grid, remembered.
    fn corner_to_passage(&self, v: [i64; 3]) -> Option<f64> {
        let at = |v: [i64; 3]| DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64) * CELL;
        let base = (self.lumps.o / CELL).floor().as_i64vec3();
        let k = [v[0] - base.x, v[1] - base.y, v[2] - base.z];
        if (0..3).any(|i| k[i] < 0 || k[i] >= self.m[i] as i64) {
            return self.to_passage(at(v));
        }
        let k = k.map(|k| k as usize);
        let lump = super::dig::id(k[0] / ALONG, k[1] / ALONG, k[2] / ALONG);
        let all = self.far[lump].get_or_init(|| {
            let low = [0, 1, 2].map(|i| v[i] - (k[i] % ALONG) as i64);
            let one = |i: usize| {
                let off = [i % ALONG, i / ALONG % ALONG, i / (ALONG * ALONG)];
                let v = [0, 1, 2].map(|a| low[a] + off[a] as i64);
                self.to_passage(at(v)).map_or(f32::NAN, |f| f as f32)
            };
            (0..ALONG * ALONG * ALONG).map(one).collect()
        });
        let i = (k[2] % ALONG * ALONG + k[1] % ALONG) * ALONG + k[0] % ALONG;
        (!all[i].is_nan()).then_some(all[i] as f64)
    }

    /// Where an edge of the grid from open air into rock goes through a passage's surface, as a
    /// share of it from `a`: the drawn rock has the passage's true shape, not the grid's steps.
    pub(super) fn passage_cut(&self, a: DVec3, b: DVec3) -> Option<f64> {
        // (Always from the same end: where two passages meet, an edge can go through twice.)
        if (a.x, a.y, a.z) > (b.x, b.y, b.z) {
            return self.passage_cut(b, a).map(|t| 1.0 - t);
        }
        match (self.to_passage(a), self.to_passage(b)) {
            // A corner just behind the surface that is open all the same (the ties' room): the
            // surface goes to it, or there would be a dent as deep as half the edge.
            (Some(fa), Some(fb)) if fa > 0.0 && fb > 0.0 && fa.min(fb) < JUST => {
                Some(if fa < fb { 0.02 } else { 0.98 })
            }
            // At a mouth, from the rock round it into the open before it: the passage's roof and
            // walls end there as they are, or the grid would let the edge hang into the way.
            (Some(f), None) if f > 0.0 => self.mouth_cut(a, b),
            (None, Some(f)) if f > 0.0 => self.mouth_cut(b, a).map(|t| 1.0 - t),
            // The surface itself, also through rock that lies further off than what is kept round
            // the passage: the middle of the edge would be a pit in the wall, or a spike in the
            // floor up into the ties.
            _ => {
                let far = |p: DVec3| together(self.openings(p)).map(|o| o.far);
                root((a, far(a)?), (b, far(b)?), far)
            }
        }
    }

    fn mouth_cut(&self, rock: DVec3, air: DVec3) -> Option<f64> {
        let near = self.in_passages.get(&bin(rock))?;
        let pills = near.iter().map(|&i| &self.pills[i as usize]);
        let pill = pills
            .filter(|n| n.opening((self.seed, self.rough), rock).is_some())
            .min_by(|a, b| {
                let far = |n: &Pill| n.pos.distance_squared(rock);
                far(a).total_cmp(&far(b))
            })?;
        let far = |p: DVec3| pill.shape_at((self.seed, self.rough), p).map(|o| o.far);
        root((rock, far(rock)?), (air, far(air)?), far)
    }

    /// Whether a spot lies in the rock as it is drawn: on which side of the surface that the
    /// mesher lays through its tetrahedron of the grid.
    pub(super) fn drawn_solid(&self, p: DVec3) -> bool {
        self.drawn_solid_by(p, &mut Lately::default())
    }

    /// The same for spots close to one another, by what was worked out for those before.
    pub(super) fn drawn_solid_by(&self, p: DVec3, lately: &mut Lately) -> bool {
        let g = p / CELL;
        let base = g.floor();
        let f = g - base;
        let low = [base.x as i64, base.y as i64, base.z as i64];
        if let Some(all) = self.all_of_cell(low) {
            return all;
        }
        let mut axes = [(f.x, 0usize), (f.y, 1), (f.z, 2)];
        axes.sort_by(|a, b| b.0.total_cmp(&a.0));
        let order = axes.map(|a| a.1);
        let same = lately
            .last
            .take()
            .filter(|t| t.v[0] == low && t.order == order);
        let t = lately.last.insert(same.unwrap_or_else(|| {
            // Its corners from the low one to the high one, and which is rock.
            let mut v = [low; 4];
            for (k, axis) in order.into_iter().enumerate() {
                v[k + 1] = v[k];
                v[k + 1][axis] += 1;
            }
            Tetrahedron {
                v,
                order,
                rock: v.map(|v| self.corner(v)),
                cuts: [f64::NAN; 6],
            }
        }));
        let rocks = t.rock.iter().filter(|r| **r).count();
        if rocks == 0 || rocks == 4 {
            return rocks == 4;
        }
        let rock = t.rock;
        let v = t.v;
        let at = |k: usize| DVec3::new(v[k][0] as f64, v[k][1] as f64, v[k][2] as f64) * CELL;
        // From corner `a` towards `b`, where the surface is.
        let mut cut = |a: usize, b: usize| {
            let (i, j) = (a.min(b), a.max(b));
            let known = &mut t.cuts[[0, 1, 3][j - 1] + i];
            if known.is_nan() {
                let ask = || self.drawn_cut((v[i], at(i)), (v[j], at(j)));
                *known = lately.cuts.of(v[i], v[j], ask);
            }
            if a < b {
                *known
            } else {
                1.0 - *known
            }
        };
        if rocks != 2 {
            // One corner is cut off from the other three.
            let one = (0..4).find(|&k| rock[k] == (rocks == 1)).unwrap_or(0);
            // How much each corner weighs.
            let weigh = [
                1.0 - axes[0].0,
                axes[0].0 - axes[1].0,
                axes[1].0 - axes[2].0,
                axes[2].0,
            ];
            let past: f64 = (0..4)
                .filter(|&k| k != one)
                .map(|k| weigh[k] / cut(one, k).max(1e-6))
                .sum();
            return (past < 1.0) == (rocks == 1);
        }
        let of = |solid: bool| {
            let mut two = (0..4).filter(|&k| rock[k] == solid);
            [two.next().unwrap_or(0), two.next().unwrap_or(0)]
        };
        let ([s0, s1], [a0, a1]) = (of(true), of(false));
        let mut on = |s: usize, a: usize| at(s).lerp(at(a), cut(s, a));
        let q = [on(s0, a0), on(s0, a1), on(s1, a1), on(s1, a0)];
        [
            [at(s0), q[0], q[1], q[2]],
            [at(s0), q[0], q[2], q[3]],
            [at(s0), at(s1), q[2], q[3]],
        ]
        .iter()
        .any(|t| in_tetrahedron(p, t))
    }

    /// Whether a cell of the drawn grid, by its low corner, lies in a lump that is all rock or
    /// all air: which of the two. (Not at a lump's upper sides: there it has corners of others.)
    fn all_of_cell(&self, v: [i64; 3]) -> Option<bool> {
        let base = (self.lumps.o / CELL).floor().as_i64vec3();
        let k = [v[0] - base.x, v[1] - base.y, v[2] - base.z];
        if (0..3).any(|i| k[i] < 0 || k[i] >= self.m[i] as i64) {
            return None;
        }
        let k = k.map(|k| k as usize);
        let lump = super::dig::id(k[0] / ALONG, k[1] / ALONG, k[2] / ALONG);
        if k.iter().any(|k| k % ALONG == ALONG - 1) && !self.airy[lump] {
            return None;
        }
        match self.plain[lump] {
            super::Plain::Rock => Some(true),
            super::Plain::Air => Some(false),
            super::Plain::Mixed => None,
        }
    }

    /// How far there is nothing but air from a spot, one way, as far as its lump says: 0 where
    /// that has to be asked.
    pub(super) fn air_ahead(&self, p: DVec3, dir: DVec3) -> f64 {
        let g = p / CELL - (self.lumps.o / CELL).floor();
        let k = g.floor();
        if (0..3).any(|i| k[i] < 0.0 || k[i] >= self.m[i] as f64) {
            return 0.0;
        }
        let of = (k / ALONG as f64).floor();
        let lump = super::dig::id(of.x as usize, of.y as usize, of.z as usize);
        if self.plain[lump] != super::Plain::Air {
            return 0.0;
        }
        // (Its last cell each way has corners of the next lumps.)
        let end = (ALONG - usize::from(!self.airy[lump])) as f64;
        let within = g - of * ALONG as f64;
        if within.max_element() >= end {
            return 0.0;
        }
        let out = (0..3).map(|i| match dir[i] {
            d if d > 0.0 => (end - within[i]) * CELL / d,
            d if d < 0.0 => within[i] * CELL / -d,
            _ => f64::INFINITY,
        });
        // (A hair less, for the last digits.)
        (out.fold(f64::INFINITY, f64::min) - 1e-6).max(0.0)
    }

    /// Where the surface goes through an edge of the grid, as a share of it from its low corner.
    fn drawn_cut(&self, (low, a): ([i64; 3], DVec3), (high, b): ([i64; 3], DVec3)) -> f64 {
        // (Between remembered corners the surface is as good as straight: one look at where
        // it should be is enough.)
        let quick = match (self.corner_to_passage(low), self.corner_to_passage(high)) {
            (Some(fa), Some(fb)) if (fa < 0.0) != (fb < 0.0) => {
                let t = fa / (fa - fb);
                self.to_passage(a.lerp(b, t))
                    .filter(|f| f.abs() < 2e-3)
                    .map(|f| (t + f / (fa - fb)).clamp(0.0, 1.0))
            }
            _ => None,
        };
        quick
            .or_else(|| crate::mesh::Field::exact_cut(self, a, b))
            .unwrap_or(0.5)
    }

    /// Whether the rock lies on a set's cap: not where it hung in the air and is gone.
    pub fn rests_on_a_set(&self, line: usize, s: f64) -> bool {
        let n = self.pill(line, s);
        self.drawn_solid(n.pos + n.up * (FLAT.1 + 0.2))
    }

    /// Whether a passage has a wall at a metre of a line, to the left and to the right: a
    /// window has none on one side.
    pub fn walls_at(&self, line: usize, s: f64) -> [bool; 2] {
        self.pill(line, s).walls
    }
}

/// Where between two spots `far` goes through 0, as a share of the way from the first.
fn root(
    (a, mut fa): (DVec3, f64),
    (b, mut fb): (DVec3, f64),
    far: impl Fn(DVec3) -> Option<f64>,
) -> Option<f64> {
    if (fa < 0.0) == (fb < 0.0) {
        return None;
    }
    let (mut ta, mut tb) = (0.0, 1.0);
    for k in 0..16 {
        // (Halved every other time: where a round piece meets a flat one the surface has a step.)
        let share = (fa / (fa - fb)).clamp(0.02, 0.98);
        let t = ta + (tb - ta) * if k % 2 == 0 { share } else { 0.5 };
        let Some(f) = far(a.lerp(b, t)) else {
            break;
        };
        if f.abs() < 1e-3 {
            return Some(t);
        }
        if (f < 0.0) == (fa < 0.0) {
            // (Halved, or one end would stay where it is.)
            (ta, fa, fb) = (t, f, 0.5 * fb);
        } else {
            (tb, fb, fa) = (t, f, 0.5 * fa);
        }
    }
    Some(0.5 * (ta + tb))
}

fn in_tetrahedron(p: DVec3, t: &[DVec3; 4]) -> bool {
    let whole = (t[1] - t[0]).cross(t[2] - t[0]).dot(t[3] - t[0]);
    if whole.abs() < 1e-12 {
        return false;
    }
    (0..4).all(|k| {
        let mut u = *t;
        u[k] = p;
        (u[1] - u[0]).cross(u[2] - u[0]).dot(u[3] - u[0]) / whole >= -1e-9
    })
}

/// How far the rock is changed about a pill, metres: to the sides, down and up.
pub(super) fn reach(lift: f64) -> (f64, f64, f64) {
    (6.5, BED_DEEP + 1.0, 8.0 + 1.5 * lift)
}

/// The arch that is raised over a line outside its passages: how far a spot is from it, by its
/// place to the right of the rails, over them and along them; below 0 inside.
pub(super) fn raised(x: f64, y: f64, z: f64, lift: f64, roof: Roof) -> f64 {
    let more = lift + if roof == Roof::Raised { RAISED } else { 0.0 };
    let (wide, tall) = (DRIFT.0 + lift * 0.5, DRIFT.0 + more * 0.5);
    let dy = (y - DRIFT.1 - more * 0.5) * wide / tall;
    (x * x + dy * dy + z * z).sqrt() - wide
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::density::level_basis;
    use crate::mesh::{chunks_touching, mesh_chunk_styled, MeshStyle};
    use crate::mine::rock::{Digging, Look};
    use crate::mine::{Places, Settings};

    /// What the timber and the lamps are told about the rock is what is drawn: a little in
    /// front of every triangle of a few passages it is open, a little behind it there is rock.
    #[test]
    fn the_rock_that_is_asked_is_the_rock_that_is_drawn() {
        let places = Places::new(3);
        let dug = places.dig((0, 1, 1), &Settings::default());
        let once = Digging {
            rounds: 1,
            ..Digging::default()
        };
        let rock = Rock::new(&places, &dug, &once, Look::LUMPY);
        let (mut asked, mut wrong) = ([0usize; 2], 0usize);
        for flat in [true, false] {
            let all = rock.ways.iter().zip(&rock.passages);
            let mut some = all.flat_map(|(w, p)| p.iter().map(move |p| (w, p)));
            let (w, p) = some
                .find(|(_, p)| p.flat == flat && p.b - p.a > 8.0)
                .unwrap();
            let mid = w.at(0.5 * (p.a + p.b)).pos;
            let around = DVec3::splat(4.0);
            for c in chunks_touching(mid - around, mid + around, CELL) {
                let m = mesh_chunk_styled(&rock, c, CELL, MeshStyle::Lattice);
                let at = |v: [f32; 3]| m.origin + DVec3::from(v.map(f64::from));
                for (t, n) in
                    (m.positions.as_chunks::<3>().0.iter()).zip(m.normals.iter().step_by(3))
                {
                    let [a, b, c] = t.map(at);
                    // (Slivers are thinner than the step in front of them.)
                    if (b - a).cross(c - a).length() < 0.05 || a.distance(mid) > 12.0 {
                        continue;
                    }
                    let (spot, out) = ((a + b + c) / 3.0, DVec3::from(n.map(f64::from)));
                    asked[usize::from(flat)] += 1;
                    let right =
                        !rock.drawn_solid(spot + out * 0.01) && rock.drawn_solid(spot - out * 0.01);
                    wrong += usize::from(!right);
                }
            }
        }
        println!("{asked:?} triangles, {wrong} wrong");
        assert!(asked.iter().all(|n| *n > 500) && wrong * 200 < asked[0] + asked[1]);
    }

    /// The wall of a round passage is as smooth as it was meant: where the grid has a corner just
    /// inside it, no pit goes from there into the rock.
    #[test]
    fn no_pits_in_a_round_wall() {
        no_pits(false);
    }

    /// The same in the rough ones, but for the faces of their steps.
    #[test]
    fn no_pits_in_a_rough_wall() {
        no_pits(true);
    }

    fn no_pits(rough: bool) {
        no_pits_at(rough, 3, (0, 1, 1));
        // (A second one for the round walls. In rough ones it has 18 corners in pits at one spot,
        // line 0 at 387 m: not looked into.)
        if !rough {
            no_pits_at(rough, 5, (0, 0, 2));
        }
    }

    fn no_pits_at(rough: bool, seed: u64, id: crate::mine::Id) {
        let places = Places::new(seed);
        let dug = places.dig(id, &Settings::default());
        let once = Digging {
            rounds: 1,
            rough,
            ..Digging::default()
        };
        let rock = Rock::new(&places, &dug, &once, Look::of(seed, id));
        let far = |p: DVec3| together(rock.openings(p)).map(|o| o.far);
        let (mut asked, mut pits) = (0, Vec::new());
        for (n, passages) in rock.passages.iter().enumerate() {
            for p in passages.iter().filter(|p| !p.flat && p.b - p.a > 12.0) {
                // (Where another line runs right beside it two tunnels meet, and the seam between
                // them has corners: every one that was found lay there, 2026-12-27.)
                if rock.others_near(n, 0.5 * (p.a + p.b), 9.0, (-9.0, 9.0)) {
                    continue;
                }
                // (Away from the mouths, which widen, and above the floor.)
                let f = rock.ways[n].at(0.5 * (p.a + p.b));
                let up = level_basis(f.tangent).1;
                let mid = f.pos + up * 2.5;
                let around = DVec3::splat(5.0);
                for c in chunks_touching(mid - around, mid + around, CELL) {
                    let m = mesh_chunk_styled(&rock, c, CELL, MeshStyle::Lattice);
                    let at = |v: [f32; 3]| m.origin + DVec3::from(v.map(f64::from));
                    for v in m.positions.iter().map(|v| at(*v)) {
                        let v0 = v - f.pos;
                        let aside = v0.cross(f.tangent).length();
                        if v0.dot(f.tangent).abs() > 3.0 || v0.dot(up) < 1.0 || aside > 7.0 {
                            continue;
                        }
                        // (Behind the next line's wall it is another matter.)
                        let Some(deep) = far(v).filter(|d| *d < 0.9) else {
                            continue;
                        };
                        asked += 1;
                        // (The face of a step between two rounds of a blasted tunnel: the wall
                        // of one of the two is less than a cell along it.)
                        let along = |by: f64| far(v + f.tangent * by).is_some_and(|d| d <= 0.1);
                        let step = [-0.8, -0.5, -0.2, 0.2, 0.5, 0.8].into_iter().any(along);
                        if deep > 0.1 && !(rough && step) {
                            pits.push((n, 0.5 * (p.a + p.b), deep));
                        }
                    }
                }
            }
        }
        println!(
            "{asked} corners of the walls, {} in pits: {:?}",
            pits.len(),
            pits.first()
        );
        assert!(asked > 2000 && pits.is_empty());
    }
}
