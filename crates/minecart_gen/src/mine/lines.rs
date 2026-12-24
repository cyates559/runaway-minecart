//! The lines of one place (round `mine-1`, steps 2 and 3): strangers' lines from a way in to
//! a way out, then the links between them, which are the choices.
//!
//! A line is searched as straights and the bends of [`super::shapes`], so the way found is a
//! way of real pieces. It holds one slope between its ends, chosen by its length for the
//! speed it gives, and ends on its door or its switch to the millimetre.

use std::f64::consts::{PI, TAU};

use glam::DVec3;

use super::highlights::Highlight;
use super::places::{draws, grade_at, Cell, Door, Heart, Id, Kind, Places, NEAR, OVER, STUB};
use super::shapes::{Fall, Shape, Shapes, SEAT};
use super::small::{fitting, Hop, Small};
use crate::maths::{asin, atan2, cos, dir, len2, sin, tan};
use crate::rng::Rng;
use crate::track::{
    first_lift_off, simulate_flight, Band, Piece, Sample, SpeedModel, Turtle, TurtleState,
};

mod road;
pub use road::Lane;

/// Metres between the spots a line is checked at.
const STEP: f64 = 2.5;
/// Metres of track the slope changes over.
const EASE: f64 = 10.0;
/// Straight behind a door before the first bend, metres.
const AT_DOOR: f64 = 16.0;
/// How far from its switch a line may be near the one it leaves, metres.
const PARTING: f64 = 38.0;

/// What a line with a plunge may pull, degrees, and press, times the weight; and how fast over
/// the usual speed a line may end, or be where a way out leaves it.
const PULL_MOST: f64 = 46.0;
const PRESS_MOST: f64 = 4.6;
const FAST: f64 = 1.12;
/// Metres of a line kept even before a switch and after a merge, for whoever steers there, and
/// behind a door.
const CALM: f64 = 24.0;
/// How far inside a shaft's ring a line may come, metres.
const SHY: f64 = 5.0;
/// How wide the strip along a chasm's wall is that track may run in, metres.
const SHELF: f64 = 10.0;
/// How much of a line's heading may point along the chasm where it goes over (a cosine), and
/// how much must where it runs by the wall.
const OVER_IT: f64 = 0.5;
const BY_WALL: f64 = 0.9;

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
        }
    }
}

/// Where a line begins or ends: a door of the place, or a line and the metres along it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    Door(usize),
    On(usize, f64),
    /// Metres along the lanes: only while a place is dug.
    Lane(f64),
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

fn turned(a: f64) -> f64 {
    let a = a.rem_euclid(TAU);
    if a > TAU - 1e-7 {
        0.0
    } else {
        a
    }
}

/// A bend, a straight and a bend from one pose to another, seen from above: the angles and
/// the straight between the pieces.
fn way(
    (p0, h0): ([f64; 2], f64),
    (a, sa): (&Shape, f64),
    (p1, h1): ([f64; 2], f64),
    (b, sb): (&Shape, f64),
    flat: f64,
) -> Option<(f64, f64, f64)> {
    let (ra, rb, la, lb) = (a.wide * flat, b.wide * flat, a.lead * flat, b.lead * flat);
    let (d0, d1) = (dir(h0), dir(h1));
    let c0 = [
        p0[0] + la * d0[0] - sa * ra * d0[1],
        p0[1] + la * d0[1] + sa * ra * d0[0],
    ];
    let c1 = [
        p1[0] - lb * d1[0] - sb * rb * d1[1],
        p1[1] - lb * d1[1] + sb * rb * d1[0],
    ];
    let d = [c1[0] - c0[0], c1[1] - c0[1]];
    let far = len2(d[0], d[1]);
    let q = sb * rb - sa * ra;
    if far <= q.abs() + la + lb {
        return None;
    }
    let run = (far * far - q * q).sqrt() - la - lb;
    if run < 0.0 {
        return None;
    }
    let th = atan2(d[1], d[0]) - asin(q / far);
    let (t0, t1) = (turned(sa * (th - h0)), turned(sb * (h1 - th)));
    (t0 >= a.least && t1 >= b.least && t0 < 5.2 && t1 < 5.2).then_some((t0, run / flat, t1))
}

/// The lines laid so far, found by where they are seen from above.
struct Net {
    o: [f64; 2],
    grid: Vec<Vec<(u16, u32)>>,
}
const CELLS: usize = 96;
const CELL: f64 = 6.0;

impl Net {
    fn new(c: DVec3) -> Self {
        let half = 0.5 * CELLS as f64 * CELL;
        Net {
            o: [c.x - half, c.z - half],
            grid: vec![Vec::new(); CELLS * CELLS],
        }
    }
    fn cell(&self, p: DVec3) -> Option<(usize, usize)> {
        let (a, b) = ((p.x - self.o[0]) / CELL, (p.z - self.o[1]) / CELL);
        let ok = |v: f64| v >= 1.0 && v < CELLS as f64 - 1.0;
        (ok(a) && ok(b)).then_some((a as usize, b as usize))
    }
    fn add(&mut self, line: usize, way: &[Laid]) {
        for (i, w) in way.iter().enumerate() {
            if let Some((a, b)) = self.cell(w.at) {
                self.grid[b * CELLS + a].push((line as u16, i as u32));
            }
        }
    }
    /// Whether anything laid near `p` satisfies `f`.
    fn any(&self, p: DVec3, mut f: impl FnMut(usize, usize) -> bool) -> bool {
        let Some((a, b)) = self.cell(p) else {
            return false;
        };
        (b - 1..=b + 1).any(|b| {
            (a - 1..=a + 1).any(|a| {
                self.grid[b * CELLS + a]
                    .iter()
                    .any(|&(l, i)| f(l as usize, i as usize))
            })
        })
    }
}

struct Work<'a> {
    places: &'a Places,
    cell: &'a Cell,
    set: &'a Settings,
    kind: Kind,
    heart: Heart,
    doors: &'a [Door],
    shapes: Shapes,
    /// The usual slope here, degrees, and its cosine: how much shorter track is from above.
    slope: f64,
    flat: f64,
    lines: Vec<Line>,
    net: Net,
    /// Whether the middle of a shaft or a chasm is kept free.
    strict: bool,
    lanes: Vec<Lane>,
    stops: Vec<(usize, f64)>,
    /// The stretch lanes are being laid on.
    bed: Option<road::Bed>,
}

fn speed_at(depth: f64) -> f64 {
    let m = SpeedModel::default();
    let g = grade_at(depth).to_radians();
    ((m.gravity * sin(g) - m.c_rr * m.gravity * cos(g)) / m.c_drag)
        .max(1.0)
        .sqrt()
}

/// Whether a plunge is among these: a cart comes out of it faster than usual.
fn plunges(moves: &[Move]) -> bool {
    moves.iter().any(|m| matches!(m, Move::Fall(0 | 1)))
}

/// The spots of a line, every [`STEP`] metres.
fn laid(samples: &[Sample], bands: &[Band], u: f64) -> Vec<Laid> {
    let bent = |s: &Sample| s.frame.curvature.length_squared() > 1e-12;
    let every = (STEP / crate::SAMPLE_SPACING) as usize;
    let mut way: Vec<Laid> = Vec::new();
    let mut last_bent = 0.0;
    for (i, s) in samples.iter().enumerate() {
        if bent(s) {
            last_bent = s.s;
        }
        if i % every == 0 {
            let t = s.frame.tangent;
            way.push(Laid {
                at: s.frame.pos,
                psi: atan2(t.z, t.x),
                s: s.s,
                before: s.s - last_bent,
                after: 0.0,
                fast: bands[i].hi / u,
                slope: -asin(t.y).to_degrees(),
            });
        }
    }
    let (mut next_bent, mut j) = (samples.last().map_or(0.0, |s| s.s), way.len());
    for (i, s) in samples.iter().enumerate().rev() {
        if bent(s) {
            next_bent = s.s;
        }
        if i % every == 0 {
            j -= 1;
            way[j].after = next_bent - s.s;
        }
    }
    way
}

/// Whether every piece the cart flies off is cleared by one a tenth slower than the slowest
/// that never brakes, and lands one an eighth faster than the fastest before the piece ends.
fn flights_fit(pieces: &[Piece], samples: &[Sample], bands: &[Band]) -> bool {
    let model = SpeedModel::default();
    let mut s0 = 0.0;
    pieces.iter().all(|p| {
        let from = s0;
        s0 += p.len();
        if !p.is_airtime() {
            return true;
        }
        let i0 = samples.partition_point(|s| s.s < from - 1e-6);
        let i1 = samples.partition_point(|s| s.s <= s0 + 1e-6);
        let (own, bands) = (&samples[i0..i1], &bands[i0..i1]);
        let gap = p.gap_span().map(|(a, b)| (from + a, from + b));
        let lip = gap.map(|(a, _)| own.partition_point(|s| s.s < a - 1e-9));
        let flies = |v: &dyn Fn(usize) -> f64| {
            let i = match (first_lift_off(&model, own, v), lip) {
                (Some(i), Some(j)) => i.min(j),
                (i, j) => i.or(j)?,
            };
            Some(simulate_flight(model.gravity, own, i, v(i)).map_or(f64::INFINITY, |f| f.s_land))
        };
        let slow = flies(&|i| 0.9 * bands[i].lo);
        let fast = flies(&|i| FAST * bands[i].hi);
        gap.is_none_or(|(_, b)| slow.is_some_and(|s| s > b + 0.5))
            && fast.is_some_and(|s| s < s0 - 4.0)
    })
}

impl Work<'_> {
    fn door_pose(&self, i: usize) -> Pose {
        let d = &self.doors[i];
        Pose {
            p: d.at,
            psi: d.psi,
            slope: d.slope,
            end: End::Door(i),
        }
    }

    /// The first and last moves of a line and the poses between them.
    fn ends(
        &self,
        from: &Pose,
        to: &Pose,
        sides: (f64, f64),
    ) -> (Vec<Move>, Vec<Move>, Flat, Flat) {
        let f = &self.shapes.fork;
        let (mut p0, mut h0) = ([from.p.x, from.p.z], from.psi);
        let mut head = Vec::new();
        let mut on = EASE;
        if let End::On(..) = from.end {
            let (d, s) = (dir(h0), sides.0);
            let (x, y) = (f.on * self.flat, s * f.side * self.flat);
            p0 = [p0[0] + x * d[0] - y * d[1], p0[1] + x * d[1] + y * d[0]];
            h0 += s * f.angle;
            head.extend([Move::Fork(s), Move::Slope]);
        } else {
            head.extend([Move::Slope, Move::Run(AT_DOOR - EASE)]);
            on = AT_DOOR;
        }
        let d = dir(h0);
        p0 = [p0[0] + on * self.flat * d[0], p0[1] + on * self.flat * d[1]];
        let (mut p1, mut h1) = ([to.p.x, to.p.z], to.psi);
        let mut tail = Vec::new();
        let mut back = EASE;
        if let End::On(..) = to.end {
            let s = sides.1;
            h1 -= s * f.angle;
            let d = dir(h1);
            let (x, y) = (f.on * self.flat, s * f.side * self.flat);
            p1 = [p1[0] - x * d[0] + y * d[1], p1[1] - x * d[1] - y * d[0]];
            tail.extend([Move::Slope, Move::Fork(s)]);
        } else {
            tail.extend([Move::Run(AT_DOOR - EASE), Move::Slope]);
            back = AT_DOOR;
        }
        let d = dir(h1);
        p1 = [
            p1[0] - back * self.flat * d[0],
            p1[1] - back * self.flat * d[1],
        ];
        (head, tail, (p0, h0), (p1, h1))
    }

    fn len_of(&self, moves: &[Move]) -> f64 {
        moves
            .iter()
            .map(|m| match m {
                Move::Run(l) => *l,
                Move::Turn(s, a) => s.len(*a),
                Move::Fork(_) => self.shapes.fork.len,
                Move::Slope => EASE,
                Move::Fall(i) => self.shapes.falls[*i].len,
            })
            .sum()
    }
    fn winds_of(moves: &[Move], len: f64) -> f64 {
        let t: f64 = moves
            .iter()
            .map(|m| {
                if let Move::Turn(_, a) = m {
                    a.abs()
                } else {
                    0.0
                }
            })
            .sum();
        t.to_degrees() / len * 1000.0
    }

    /// The lengths a line may have for its fall: its slope a little gentler than usual to a
    /// good deal steeper, because bends cost speed.
    fn lens(&self, fall: f64) -> (f64, f64) {
        (
            fall / sin((self.slope + 1.9).to_radians()),
            fall / sin((self.slope - 0.4).to_radians()),
        )
    }

    /// The way from above and in height, every [`STEP`] metres.
    fn trace(&self, r: &Rough) -> Vec<Spot> {
        let mut out = Vec::new();
        let (mut p, mut h) = ([r.from.p.x, r.from.p.z], r.from.psi);
        let (mut s, mut next) = (0.0, 0.0);
        let (drop, dropped) = self.dropped(&r.moves);
        let fall = (r.from.p.y - r.to.p.y - drop) / (r.len - dropped);
        // How far down the plunges behind have come beyond the line's own slope.
        let mut deeper = 0.0;
        // An arc or a straight of `len` metres of track, `plan` metres from above.
        let mut go =
            |k: f64, plan: f64, len: f64, p: &mut [f64; 2], h: &mut f64, f: Option<&Fall>| {
                let at = |t: f64| {
                    if k == 0.0 {
                        let d = dir(*h);
                        ([p[0] + t * d[0], p[1] + t * d[1]], *h)
                    } else {
                        let h1 = *h + k * t;
                        let (a, b) = (dir(*h), dir(h1));
                        ([p[0] + (b[1] - a[1]) / k, p[1] - (b[0] - a[0]) / k], h1)
                    }
                };
                if let Some(f) = f {
                    let d = dir(*h);
                    while next <= s + len {
                        let (on, down) = f.at(next - s);
                        out.push(Spot {
                            p: DVec3::new(
                                p[0] + on * d[0],
                                r.from.p.y - fall * s - deeper - down,
                                p[1] + on * d[1],
                            ),
                            s: next,
                        });
                        next += STEP;
                    }
                    deeper += f.end().1 - fall * len;
                }
                while next <= s + len {
                    let q = at((next - s) / len.max(1e-9) * plan).0;
                    out.push(Spot {
                        p: DVec3::new(q[0], r.from.p.y - fall * next - deeper, q[1]),
                        s: next,
                    });
                    next += STEP;
                }
                s += len;
                (*p, *h) = at(plan);
            };
        for m in &r.moves {
            match *m {
                Move::Run(l) => go(0.0, l * self.flat, l, &mut p, &mut h, None),
                Move::Slope => go(0.0, EASE * self.flat, EASE, &mut p, &mut h, None),
                Move::Fall(i) => {
                    let f = &self.shapes.falls[i];
                    go(0.0, f.end().0, f.len, &mut p, &mut h, Some(f));
                }
                Move::Fork(side) => {
                    let f = &self.shapes.fork;
                    let k = side * f.angle / (f.len * self.flat);
                    go(k, f.len * self.flat, f.len, &mut p, &mut h, None);
                }
                Move::Turn(sh, a) => {
                    let (r, l) = (sh.wide * self.flat, sh.lead * self.flat);
                    let whole = 2.0 * l + r * a.abs();
                    let part = sh.len(a) / whole;
                    go(0.0, l, l * part, &mut p, &mut h, None);
                    go(
                        a.signum() / r,
                        r * a.abs(),
                        r * a.abs() * part,
                        &mut p,
                        &mut h,
                        None,
                    );
                    go(0.0, l, l * part, &mut p, &mut h, None);
                }
            }
        }
        out
    }

    /// Whether a spot of a line of this length keeps inside the place, nearer to its wall by the
    /// line's own doors.
    fn within(&self, w: &Spot, len: f64, from: End, to: End, ease: f64) -> bool {
        let near_wall = |end: End, along: f64| match end {
            End::Door(d) => along < if self.doors[d].graze { 140.0 } else { 60.0 },
            _ => false,
        };
        if near_wall(from, w.s) || near_wall(to, len - w.s) {
            self.places.inside(self.cell, w.p) > -0.8
        } else {
            self.places.room(self.cell, w.p) > -ease
        }
    }

    /// Whether a way keeps inside the place and clear of itself, of the doors' own metres and
    /// of every line laid. `ease` is taken off what it must keep.
    fn clear(&self, spots: &[Spot], len: f64, from: &Pose, to: &Pose, ease: f64) -> bool {
        if self.strict && !self.open_middle(spots) {
            return false;
        }
        if !spots
            .iter()
            .all(|w| self.within(w, len, from.end, to.end, ease))
        {
            return false;
        }
        // Itself: over or under with room.
        let skip = (25.0 / STEP) as usize;
        let near = NEAR - ease;
        for i in 0..spots.len() {
            let mut j = i + skip;
            while j < spots.len() {
                let d = len2(spots[i].p.x - spots[j].p.x, spots[i].p.z - spots[j].p.z);
                if d < near {
                    if spots[i].p.y - spots[j].p.y < OVER - ease {
                        return false;
                    }
                    j += 1;
                } else {
                    j += (((d - near) / STEP) as usize).max(1);
                }
            }
        }
        let own = |end: &Pose, l: usize, s: f64| matches!(end.end, End::On(m, t) if m == l && (t - s).abs() < PARTING);
        for w in spots {
            let near = self.bed.map_or(near, |b| b.near(w.p, near));
            let hit = self.net.any(w.p, |l, i| {
                let o = &self.lines[l].way[i];
                len2(w.p.x - o.at.x, w.p.z - o.at.z) < near
                    && (w.p.y - o.at.y).abs() < OVER - ease
                    && !(w.s < PARTING && own(from, l, o.s))
                    && !(len - w.s < PARTING && own(to, l, o.s))
            });
            if hit {
                return false;
            }
        }
        // The first metres behind the other doors.
        for (i, d) in self.doors.iter().enumerate() {
            if from.end == End::Door(i) || to.end == End::Door(i) {
                continue;
            }
            let side = if d.lower == self.cell.id { 1.0 } else { -1.0 };
            let (a, b) = (d.at, d.along(side * STUB));
            let ab = [b.x - a.x, b.z - a.z];
            let l2 = ab[0] * ab[0] + ab[1] * ab[1];
            for w in spots {
                let t = (((w.p.x - a.x) * ab[0] + (w.p.z - a.z) * ab[1]) / l2).clamp(0.0, 1.0);
                let q = a + (b - a) * t;
                if len2(w.p.x - q.x, w.p.z - q.z) < near && (w.p.y - q.y).abs() < OVER - ease {
                    return false;
                }
            }
        }
        true
    }

    /// Whether a way leaves the middle of the hole free, which is what makes it a shaft or a
    /// chasm to look at: everything in a shaft winds along its wall; in a chasm a line runs
    /// along one of the walls, or straight over from one to the other.
    fn open_middle(&self, spots: &[Spot]) -> bool {
        let h = &self.heart;
        let (d, ring) = (dir(h.psi), self.ring().1.wide * self.flat);
        spots.windows(2).all(|w| {
            let (p, q) = (w[0].p, w[1].p);
            if (p.y - h.c.y).abs() > h.h {
                return true;
            }
            let (x, z) = (p.x - h.c.x, p.z - h.c.z);
            match self.kind {
                Kind::Shaft => len2(x, z) > ring - SHY,
                Kind::Chasm => {
                    let (u, v) = (x * d[0] + z * d[1], (z * d[0] - x * d[1]).abs());
                    if u.abs() > h.a || v > h.b {
                        return true;
                    }
                    let (x, z) = (q.x - p.x, q.z - p.z);
                    let along = (x * d[0] + z * d[1]).abs() / len2(x, z).max(1e-9);
                    along < OVER_IT || (v > h.b - SHELF && along > BY_WALL)
                }
                _ => true,
            }
        })
    }

    /// The moves as the game's own pieces, at a slope.
    fn pieces(&self, r: &Rough, moves: &[Move], pitch: f64) -> Vec<Piece> {
        let mut pieces: Vec<Piece> = Vec::new();
        let mut slopes = [
            pitch + r.from.slope.to_radians(),
            -r.to.slope.to_radians() - pitch,
        ]
        .into_iter();
        for m in moves {
            match *m {
                Move::Run(l) => match pieces.last_mut() {
                    Some(Piece::Straight { len }) => *len += l,
                    _ if l > 1e-6 => pieces.push(Piece::Straight { len: l }),
                    _ => {}
                },
                Move::Turn(s, a) => pieces.push(s.piece(-a)),
                Move::Fork(s) => pieces.push(self.shapes.fork.piece(-s)),
                Move::Fall(i) => pieces.push(self.shapes.falls[i].piece(-pitch)),
                Move::Slope => pieces.push(Piece::Grade {
                    len: EASE,
                    pitch_delta: slopes.next().unwrap_or(0.0),
                }),
            }
        }
        pieces
    }

    /// The way in the game's own pieces, ending where it should: its slope and two of its
    /// measures take up what the search left over (two straights that do not run the same
    /// way, or a straight and how far the first bend turns, which the last makes good).
    fn lay(&self, r: &Rough) -> Option<Line> {
        #[derive(Clone, Copy)]
        enum Give {
            Run(usize),
            Swing(usize, usize),
        }
        let start = TurtleState::new(
            r.from.p,
            -std::f64::consts::FRAC_PI_2 - r.from.psi,
            -r.from.slope.to_radians(),
        );
        let mut runs: Vec<(usize, f64)> = Vec::new();
        let mut turns: Vec<usize> = Vec::new();
        let mut h = r.from.psi;
        for (i, m) in r.moves.iter().enumerate() {
            match m {
                Move::Run(l) if *l > 1.5 => runs.push((i, h)),
                Move::Turn(_, a) => {
                    h += a;
                    turns.push(i);
                }
                Move::Fork(s) => h += s * self.shapes.fork.angle,
                _ => {}
            }
        }
        let mut pair = (0.0, 0, 0);
        for a in 0..runs.len() {
            for b in a + 1..runs.len() {
                let s = sin(runs[a].1 - runs[b].1).abs();
                if s > pair.0 {
                    pair = (s, runs[a].0, runs[b].0);
                }
            }
        }
        let gives = if pair.0 > 0.25 {
            [Give::Run(pair.1), Give::Run(pair.2)]
        } else {
            let (first, last) = (*turns.first()?, *turns.last()?);
            let run = runs.iter().find(|x| first < x.0 && x.0 < last)?;
            [Give::Run(run.0), Give::Swing(first, last)]
        };
        let give = |moves: &mut [Move], g: Give, d: f64| match g {
            Give::Run(i) => {
                if let Move::Run(l) = &mut moves[i] {
                    *l += d;
                }
            }
            Give::Swing(i, j) => {
                for (k, d) in [(i, d), (j, -d)] {
                    if let Move::Turn(_, a) = &mut moves[k] {
                        *a += d;
                    }
                }
            }
        };
        let fair = |moves: &[Move]| {
            moves.iter().all(|m| match m {
                Move::Run(l) => *l >= 0.0,
                Move::Turn(s, a) => a.abs() >= s.least,
                _ => true,
            })
        };
        let run = |pieces: &[Piece]| pieces.iter().fold(start, Turtle::end);
        let mut moves = r.moves.clone();
        let (drop, dropped) = self.dropped(&r.moves);
        let mut pitch = -asin((r.from.p.y - r.to.p.y - drop) / (r.len - dropped));
        for _ in 0..10 {
            let pieces = self.pieces(r, &moves, pitch);
            let end = run(&pieces);
            let off = r.to.p - end.pos;
            if off.length() < 0.003 {
                let mut samples: Vec<Sample> = Vec::new();
                let mut at = start;
                for p in &pieces {
                    let (s, e) = Turtle::integrate(at, p);
                    samples.extend(s.into_iter().skip(usize::from(!samples.is_empty())));
                    at = e;
                }
                let bit = r.bit.map(|(b, x, y)| {
                    let now = |s: f64| self.moved(s, &r.moves, &moves);
                    (b, now(x), now(y))
                });
                return self.judge(&Rough { bit, ..r.clone() }, pieces, start, samples, pitch);
            }
            // How the end moves with each of the two, by trying.
            let mut cols = [[0.0; 2]; 2];
            for (col, g) in cols.iter_mut().zip(gives) {
                let step = if let Give::Run(_) = g { 0.05 } else { 1e-3 };
                let mut m = moves.clone();
                give(&mut m, g, step);
                if !fair(&m) {
                    return None;
                }
                let e = run(&self.pieces(r, &m, pitch)).pos - end.pos;
                *col = [e.x / step, e.z / step];
            }
            pitch += off.y / end.s;
            let [a, b] = cols;
            let det = a[0] * b[1] - a[1] * b[0];
            if det.abs() < 1e-3 {
                return None;
            }
            give(&mut moves, gives[0], (off.x * b[1] - off.z * b[0]) / det);
            give(&mut moves, gives[1], (a[0] * off.z - a[1] * off.x) / det);
            if !fair(&moves) {
                return None;
            }
        }
        None
    }

    /// Where a spot `s` metres along these moves lies once they have been stretched.
    fn moved(&self, s: f64, old: &[Move], new: &[Move]) -> f64 {
        let (mut a, mut b) = (0.0, 0.0);
        for (x, y) in old.iter().zip(new) {
            let len = self.len_of(std::slice::from_ref(x));
            if a + len > s + 1e-6 {
                break;
            }
            a += len;
            b += self.len_of(std::slice::from_ref(y));
        }
        b + s - a
    }

    /// The laid line, if it is clear as laid and the speed on it is near the usual.
    fn judge(
        &self,
        r: &Rough,
        pieces: Vec<Piece>,
        start: TurtleState,
        samples: Vec<Sample>,
        pitch: f64,
    ) -> Option<Line> {
        let len = samples.last()?.s;
        let u = 0.5 * (speed_at(-r.from.p.y) + speed_at(-r.to.p.y));
        let v0 = speed_at(-r.from.p.y);
        let bands = SpeedModel::default().integrate(&samples, Band { lo: v0, hi: v0 }, 1.0);
        let (mut slow, mut fast) = (0.0, 0.0);
        for (w, b) in samples.windows(2).zip(&bands) {
            let d = w[1].s - w[0].s;
            slow += d / b.lo.max(0.5);
            fast += d / b.hi.max(0.5);
        }
        let speed = (len / slow / u, len / fast / u);
        if !flights_fit(&pieces, &samples, &bands) {
            return None;
        }
        // A short link has no time to go wrong.
        let mut off = self.set.off * if len < 250.0 { 1.6 } else { 1.0 };
        let end = bands.last()?;
        if plunges(&r.moves) {
            // A plunge may raise its minute by 15 percent; but nobody is thrown out of the
            // bends after it, and the next place gets a cart at about its usual speed.
            off = off.max(0.14);
            let model = SpeedModel::default();
            let rough = samples.iter().zip(&bands).step_by(4).any(|(s, b)| {
                model.tilt(&s.frame, b.hi).to_degrees() > PULL_MOST
                    || -model.specific_force(&s.frame, b.hi).1 > PRESS_MOST * model.gravity
            });
            if rough || end.hi > FAST * speed_at(-r.to.p.y) {
                return None;
            }
        }
        if speed.0 < 1.0 - off || speed.1 > 1.0 + off {
            return None;
        }
        let way = laid(&samples, &bands, u);
        let spots: Vec<Spot> = way.iter().map(|w| Spot { p: w.at, s: w.s }).collect();
        if !self.clear(&spots, len, &r.from, &r.to, 0.4) {
            return None;
        }
        Some(Line {
            from: r.from.end,
            to: r.to.end,
            pieces,
            start,
            way,
            len,
            slope: -pitch.to_degrees(),
            winds: Self::winds_of(&r.moves, r.len),
            speed,
            ends: (end.lo, end.hi),
            highlight: r.bit,
            small: Vec::new(),
            change: false,
        })
    }

    /// The spots a line of this kind of place makes for.
    fn stops(&self, kind: Kind, from: &Pose, to: &Pose, r: &mut Rng) -> Vec<Stop> {
        let h = &self.heart;
        let mut out = Vec::new();
        let stop = |at: [f64; 2], psi: f64, run: f64| Stop {
            at,
            psi,
            run,
            does: Vec::new(),
            bit: None,
            bend: None,
        };
        match kind {
            Kind::Cavern => {
                for _ in 0..1 + r.below(5) {
                    let (u, v) = loop {
                        let (u, v) = (r.range(-1.0, 1.0), r.range(-1.0, 1.0));
                        if u * u + v * v < 1.0 {
                            break (u * h.a, v * h.b);
                        }
                    };
                    let run = if r.chance(0.8) {
                        r.range(26.0, 60.0)
                    } else {
                        r.range(4.0, 26.0)
                    };
                    let mut does = Vec::new();
                    if r.chance(0.12) {
                        let s = *self.pick(r, 13.0, 21.0);
                        does.push(Move::Turn(s, r.sign() * r.range(0.8, 2.1) * TAU));
                    }
                    out.push(Stop {
                        does,
                        ..stop(h.spot(u, v), r.range(0.0, TAU), run)
                    });
                }
            }
            Kind::Chasm => {
                // Up and down the crack, along one wall or the other, and now and then straight
                // over it on a bridge.
                let mut way = r.sign();
                for _ in 0..1 + r.below(4) {
                    if r.chance(0.25) {
                        let side = r.sign();
                        let u = r.range(-0.6, 0.6) * h.a;
                        let psi = h.psi + side * 0.5 * PI + r.range(-0.3, 0.3);
                        let over = 2.0 * h.b + 8.0;
                        out.push(stop(h.spot(u, -side * (h.b + 4.0)), psi, over));
                        continue;
                    }
                    let run = r.range(0.9, 1.8) * h.a;
                    let u = -way * r.range(0.45, 0.55) * run;
                    let v = r.sign() * (h.b - r.range(3.5, 7.0));
                    let psi = h.psi + if way > 0.0 { 0.0 } else { PI };
                    out.push(stop(h.spot(u, v), psi, run));
                    if r.chance(0.8) {
                        way = -way;
                    }
                }
            }
            Kind::Shaft => {
                // Everyone winds round the same hole, the same way about, at the same width,
                // for as long as the height lasts that the ways there and back leave.
                let (hand, shape) = self.ring();
                let on = shape.wide * self.flat;
                let off = |p: &Pose| len2(p.p.x - h.c.x, p.p.z - h.c.z);
                let spare =
                    (from.p.y - to.p.y) / sin(self.slope.to_radians()) - off(from) - off(to);
                let laps = r.range(0.6, 1.25) * (spare / (TAU * shape.radius)).clamp(0.6, 5.0);
                let a = r.range(0.0, TAU);
                let (c, psi) = (dir(a), a + hand * 0.5 * PI);
                let (d, back) = (dir(psi), shape.lead * self.flat);
                let at = [
                    h.c.x + on * c[0] - back * d[0],
                    h.c.z + on * c[1] - back * d[1],
                ];
                out.push(Stop {
                    does: vec![Move::Turn(shape, hand * laps * TAU)],
                    bit: (laps > 1.4).then_some(Highlight::Spiral),
                    ..stop(at, psi, r.range(0.0, 34.0))
                });
            }
            Kind::Tunnels => {
                // Long runs on one axis, out and back: two square corners join one to the
                // next, so a run lies as far over as its corners are wide.
                let mut way = r.sign();
                let mut over = r.range(-1.0, 1.0) * h.b;
                for _ in 0..1 + r.below(3) {
                    let run = r.range(80.0, 150.0);
                    let bend = *self.pick(r, 13.0, 21.0);
                    let mut at = h.spot(-way * r.range(0.3, 0.5) * run, over);
                    let psi = h.psi + if way > 0.0 { 0.0 } else { PI };
                    // Beside a straight of a line laid before, if there is one to follow.
                    if !self.lines.is_empty() && r.chance(0.5) {
                        let l = &self.lines[r.below(self.lines.len() as u64) as usize];
                        let w = l.way[r.below(l.way.len() as u64) as usize];
                        let (d, e) = (dir(w.psi), r.sign() * r.range(4.9, 7.0));
                        if w.after > 45.0 && cos(w.psi - psi) > 0.99 {
                            at = [w.at.x - e * d[1], w.at.z + e * d[0]];
                        }
                    }
                    out.push(Stop {
                        bend: Some(bend),
                        ..stop(at, psi, run)
                    });
                    way = -way;
                    let next = 2.0 * (bend.wide + bend.lead) + r.range(1.0, 14.0);
                    over += if over > 0.0 { -next } else { next };
                }
            }
        }
        out
    }

    /// How far down the plunges among these moves come, and how long they are.
    fn dropped(&self, moves: &[Move]) -> (f64, f64) {
        moves.iter().fold((0.0, 0.0), |a, m| match m {
            Move::Fall(i) => {
                let f = &self.shapes.falls[*i];
                (a.0 + f.end().1, a.1 + f.len)
            }
            _ => a,
        })
    }

    /// Where one is after some moves, seen from above.
    fn after(&self, (mut p, mut h): Flat, moves: &[Move]) -> Flat {
        for m in moves {
            let (on, side, turn) = match m {
                Move::Run(l) => (l * self.flat, 0.0, 0.0),
                Move::Slope => (EASE * self.flat, 0.0, 0.0),
                Move::Fall(i) => (self.shapes.falls[*i].end().0, 0.0, 0.0),
                Move::Fork(s) => {
                    let f = &self.shapes.fork;
                    (f.on * self.flat, s * f.side * self.flat, s * f.angle)
                }
                Move::Turn(s, a) => {
                    let (w, l, t) = (s.wide * self.flat, s.lead * self.flat, a.abs());
                    (
                        l + w * sin(t) + l * cos(t),
                        a.signum() * (w * (1.0 - cos(t)) + l * sin(t)),
                        *a,
                    )
                }
            };
            let d = dir(h);
            p = [
                p[0] + on * d[0] - side * d[1],
                p[1] + on * d[1] + side * d[0],
            ];
            h += turn;
        }
        (p, h)
    }

    /// The stop at which a line does a highlight, with its middle somewhere in the cave. The
    /// sizes are those the user rode (`crate::twists`), wider where carts are faster.
    fn special(&self, b: Highlight, r: &mut Rng) -> Option<Stop> {
        let k = speed_at(-self.cell.c.y) / 19.0;
        let hand = r.sign();
        let turn = |s: Shape, deg: f64| Move::Turn(s, hand * deg.to_radians());
        let does = match b {
            Highlight::Slalom => {
                // It weaves along a gentle curve, and has three to five of its bends: ridden
                // straight and whole it is as long as a cave.
                let (s, n) = (self.shapes.slalom, 3 + r.below(3) as usize);
                let round = r.range(8.0, 20.0);
                let side = |i: usize| if i.is_multiple_of(2) { 1.0 } else { -1.0 };
                let mut m = vec![turn(s, 35.0)];
                m.extend((1..=n).map(|i| turn(s, 70.0 * side(i) - round)));
                m.push(turn(s, 35.0 * side(n + 1)));
                m
            }
            Highlight::Zigzag => {
                let s = self.shapes.zigzag;
                let mut m = Vec::new();
                let n = 3 + r.below(2);
                for i in 0..n {
                    m.push(turn(s, if i % 2 == 0 { 180.0 } else { -180.0 }));
                    if i + 1 < n {
                        m.push(Move::Run(20.0));
                    }
                }
                m
            }
            Highlight::Knot => {
                let s = self.shapes.knot;
                vec![
                    Move::Run(28.0 * k),
                    turn(s, 270.0),
                    Move::Run(56.0 * k),
                    turn(s, -270.0),
                    Move::Run(28.0 * k),
                ]
            }
            Highlight::Spiral => {
                let s = self.shapes.spirals[r.below(3) as usize];
                vec![turn(s, r.range(1.6, 2.2) * 360.0)]
            }
            Highlight::Plunge => vec![Move::Fall(r.below(2) as usize), Move::Run(12.0)],
            Highlight::Corkscrew => {
                vec![Move::Fall(0), turn(self.shapes.cork, 720.0)]
            }
            Highlight::Hump => vec![Move::Fall(2)],
            Highlight::Jump => vec![Move::Fall(3)],
        };
        let fits = |m: &Move| !matches!(m, Move::Turn(s, a) if a.abs() < s.least);
        if !does.iter().all(fits) {
            return None;
        }
        // A straight before it and one after, where a switch has room.
        let does: Vec<Move> = [Move::Run(SEAT + 8.0)].into_iter().chain(does).collect();
        // Across a chasm, from rock to rock; a zigzag's straights along the cave, the rest any
        // way.
        let h = &self.heart;
        let along = h.psi + if r.chance(0.5) { PI } else { 0.0 };
        let psi = match (self.kind, b) {
            (Kind::Chasm, _) => along + 0.5 * PI + r.range(-0.4, 0.4),
            (_, Highlight::Zigzag) => along,
            _ => r.range(0.0, TAU),
        };
        // The long slalom needs the middle, and so does what crosses a chasm.
        let (long, wide) = match (self.kind, b) {
            (Kind::Chasm, _) => (0.5, 0.2),
            (_, Highlight::Slalom) => (0.2, 0.3),
            _ => (0.5, 0.5),
        };
        let want = h.spot(r.range(-long, long) * h.a, r.range(-wide, wide) * h.b);
        let mut half = self
            .after(([0.0; 2], psi), &does[..does.len().div_ceil(2)])
            .0;
        if let Some(Move::Fall(i)) = does.last() {
            let (on, d) = (self.shapes.falls[*i].middle() * self.flat, dir(psi));
            half = [half[0] + on * d[0], half[1] + on * d[1]];
        }
        Some(Stop {
            at: [want[0] - half[0], want[1] - half[1]],
            psi,
            run: r.range(SEAT, SEAT + 20.0),
            does,
            bit: Some(b),
            bend: None,
        })
    }

    fn pick(&self, r: &mut Rng, lo: f64, hi: f64) -> &Shape {
        let v = self.shapes.between(lo, hi);
        &v[r.below(v.len() as u64) as usize]
    }

    /// One try at a line from a way in to a way out, by way of the kind's stops.
    fn wander(
        &self,
        from: &Pose,
        to: &Pose,
        kind: Kind,
        want: Option<Highlight>,
        r: &mut Rng,
    ) -> Option<Rough> {
        let mut stops = self.stops(kind, from, to, r);
        if let Some(b) = want {
            // It takes the place of some of the winding, and comes first: further along,
            // most riders have turned off before it; and a cart out of a plunge has the rest of
            // the line to come back to its usual speed.
            stops.truncate(r.below(3) as usize);
            stops.insert(0, self.special(b, r)?);
        }
        let (drop, dropped) = stops.iter().fold((0.0, 0.0), |a, s| {
            let b = self.dropped(&s.does);
            (a.0 + b.0, a.1 + b.1)
        });
        let fall = from.p.y - to.p.y - drop;
        if fall <= 0.0 {
            return None;
        }
        let (least, mut most) = self.lens(fall);
        if stops.iter().any(|s| plunges(&s.does)) {
            // What a plunge took of the height, the rest may be flatter by.
            most = fall / sin((self.slope - 1.4).to_radians());
        }
        let (least, most) = (least + dropped, most + dropped);
        let radii = habit(kind, -self.cell.c.y).1;
        // From and to a switch there is a side to choose.
        let mut side = |end: End| match end {
            End::On(..) => r.sign(),
            _ => 0.0,
        };
        let sides = (side(from.end), side(to.end));
        let (head, tail, mut at, goal) = self.ends(from, to, sides);
        let mut len = self.len_of(&head) + self.len_of(&tail);
        // Too long already as the crow flies.
        if want.is_some() {
            let (mut p, mut crow) = (at.0, len);
            for s in &stops {
                let end = self.after((s.at, s.psi), &s.does).0;
                crow += len2(s.at[0] - p[0], s.at[1] - p[1]) + self.len_of(&s.does);
                p = end;
            }
            if crow + len2(goal.0[0] - p[0], goal.0[1] - p[1]) > most {
                return None;
            }
        }
        let mut moves = head;
        let mut bit = None;
        let mut fast = false;
        for i in 0..=stops.len() {
            let (q, run) = match stops.get(i) {
                Some(s) => ((s.at, s.psi), s.run),
                None => (goal, 0.0),
            };
            // Wide bends for a cart that comes out of a plunge.
            let radii = if fast {
                (radii.0.max(25.0), radii.1.max(46.0))
            } else {
                radii
            };
            // The bend asked for joins two stops; to and from the doors any will do.
            let asked = stops.get(i).filter(|_| i > 0).and_then(|s| s.bend);
            let (a, b) = (
                asked.unwrap_or(*self.pick(r, radii.0, radii.1)),
                asked.unwrap_or(*self.pick(r, radii.0, radii.1)),
            );
            let mut ways = [None; 4];
            for (k, (sa, sb)) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
                .into_iter()
                .enumerate()
            {
                ways[k] = way(at, (&a, sa), q, (&b, sb), self.flat).map(|w| {
                    (
                        a.len(w.0) + w.1 + b.len(w.2),
                        [
                            Move::Turn(a, sa * w.0),
                            Move::Run(w.1),
                            Move::Turn(b, sb * w.2),
                        ],
                    )
                });
            }
            let mut found: Vec<_> = ways.into_iter().flatten().collect();
            if found.is_empty() {
                return None;
            }
            found.sort_by(|x, y| x.0.total_cmp(&y.0));
            let k = if r.chance(0.65) {
                0
            } else {
                r.below(found.len() as u64) as usize
            };
            len += found[k].0;
            moves.extend(found[k].1);
            at = q;
            if let Some(s) = stops.get(i).filter(|s| !s.does.is_empty()) {
                let long = self.len_of(&s.does);
                // A special one begins with the straight for a switch.
                let lead = match (want, s.does[0]) {
                    (Some(_), Move::Run(l)) => l,
                    _ => 0.0,
                };
                // (The line's last moves are in its length already.)
                let here = len - self.len_of(&tail);
                bit = bit.or(s.bit.map(|b| (b, here + lead, here + long)));
                fast |= plunges(&s.does);
                len += long;
                at = self.after(at, &s.does);
                moves.extend(&s.does);
            }
            if run > 0.0 {
                moves.push(Move::Run(run / self.flat));
                len += run / self.flat;
                let d = dir(at.1);
                at.0 = [at.0[0] + run * d[0], at.0[1] + run * d[1]];
            }
            if len > most {
                return None;
            }
        }
        moves.extend(tail);
        (len >= least).then(|| Rough {
            winds: Self::winds_of(&moves, len),
            moves,
            from: *from,
            to: *to,
            len,
            bit,
        })
    }

    /// The ring a shaft's lines wind in: which way about, and the bend they do it with.
    fn ring(&self) -> (f64, Shape) {
        let mut p = draws(self.places.seed, self.cell.id, 34);
        let (hand, wide) = (p.sign(), p.range(21.0, 30.0));
        let shape = self.shapes.between(wide, wide + 4.0).last();
        (hand, *shape.unwrap_or(&self.shapes.all[0]))
    }

    /// How much of a way follows the pattern of its kind of place, 0 to 1: along the one axis
    /// of a tunnel ground; along a chasm and between its walls; round a shaft's ring; inside a
    /// cavern.
    fn grain(&self, spots: &[Spot]) -> f64 {
        let h = &self.heart;
        let (d, ring) = (dir(h.psi), self.ring().1.wide * self.flat);
        let fits = spots.windows(2).filter(|w| {
            let (p, q) = (w[0].p, w[1].p);
            let (x, z) = (q.x - p.x, q.z - p.z);
            let along = (x * d[1] - z * d[0]).abs() < 0.2 * len2(x, z);
            let (dx, dz) = (p.x - h.c.x, p.z - h.c.z);
            match self.kind {
                Kind::Tunnels => along,
                // In the crack itself, by a wall or over it, not beside it in the rock.
                Kind::Chasm => {
                    (dx * d[0] + dz * d[1]).abs() < h.a
                        && (dz * d[0] - dx * d[1]).abs() < h.b
                        && (p.y - h.c.y).abs() < h.h
                }
                Kind::Shaft => (len2(dx, dz) - ring).abs() < 6.0,
                Kind::Cavern => h.holds(p),
            }
        });
        fits.count() as f64 / spots.len().max(2) as f64
    }

    /// How good a stranger's line is to ride and to build on.
    fn worth(&self, r: &Rough, spots: &[Spot]) -> f64 {
        let aim = habit(self.kind, -self.cell.c.y).0;
        let mut score = -(r.winds - aim).abs() / 350.0;
        let pattern = match self.kind {
            Kind::Cavern => 1.0,
            Kind::Chasm => 14.0,
            _ => 6.0,
        };
        score += pattern * self.grain(spots);
        // A long stay in the cave, and no long stretch out of it.
        let (mut stay, mut out, mut best, mut worst) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for w in spots {
            if self.heart.holds(w.p) {
                stay += STEP;
                out = 0.0;
            } else {
                out += STEP;
                stay = 0.0;
            }
            best = best.max(stay);
            worst = worst.max(out);
        }
        if self.kind != Kind::Tunnels {
            score += (best / 160.0).min(1.0) * 1.2 - ((worst - 240.0) / 100.0).max(0.0);
        }
        // Straights a switch can stand on.
        let seats = r
            .moves
            .iter()
            .map(|m| {
                if let Move::Run(l) = m {
                    (l / 24.0).floor().min(3.0)
                } else {
                    0.0
                }
            })
            .sum::<f64>();
        score += 0.3 * seats.min(9.0);
        // A highlight is there to be seen: in the open, not in the rock beside it.
        if let Some((_, a, b)) = r.bit {
            let on = |w: &&Spot| w.s >= a && w.s <= b;
            let open = |w: &&Spot| self.heart.holds(w.p);
            let (all, seen) = (
                spots.iter().filter(on).count(),
                spots.iter().filter(on).filter(open).count(),
            );
            score += 3.0 * seen as f64 / all.max(1) as f64;
        }
        if self.kind == Kind::Shaft {
            // Half a turn from whoever winds down already.
            let here = |p: DVec3| len2(p.x - self.heart.c.x, p.z - self.heart.c.z) < 40.0;
            for l in &self.lines {
                let mut gaps: Vec<f64> = Vec::new();
                for w in spots.iter().filter(|w| here(w.p)).step_by(4) {
                    let near = l
                        .way
                        .iter()
                        .filter(|o| len2(o.at.x - w.p.x, o.at.z - w.p.z) < 5.0)
                        .map(|o| (o.at.y - w.p.y).abs())
                        .fold(f64::INFINITY, f64::min);
                    if near.is_finite() {
                        gaps.push(near);
                    }
                }
                score += (gaps.len() as f64 / 12.0).min(1.5);
            }
        }
        score
    }

    fn through(
        &self,
        from: &Pose,
        to: &Pose,
        kind: Kind,
        want: Option<Highlight>,
        r: &mut Rng,
    ) -> Option<Line> {
        let mut good: Vec<(f64, Rough)> = Vec::new();
        // Few ways round a ring come out at the right length, so a shaft looks at more, and
        // only at those near the usual slope: steeper ones ride too fast to be kept.
        let ring = kind == Kind::Shaft;
        let picky = matches!(self.kind, Kind::Shaft | Kind::Chasm);
        let steepest = sin((self.slope + 0.8).to_radians());
        for _ in 0..self.set.tries * if picky && want.is_none() { 5 } else { 1 } {
            let Some(w) = self.wander(from, to, kind, want, r) else {
                continue;
            };
            if ring && (from.p.y - to.p.y) / w.len > steepest {
                continue;
            }
            let spots = self.trace(&w);
            if self.clear(&spots, w.len, from, to, 0.0) {
                good.push((self.worth(&w, &spots), w));
                if good.len() >= self.set.keep * if kind == Kind::Chasm { 4 } else { 1 } {
                    break;
                }
            }
        }
        good.sort_by(|a, b| b.0.total_cmp(&a.0));
        good.iter().find_map(|(_, w)| self.lay(w))
    }

    /// The spots of the lines where a switch can stand: to leave a line, or to join one.
    fn seats(&self, leave: bool) -> Vec<Pose> {
        let mut out = Vec::new();
        for (l, line) in self.lines.iter().enumerate() {
            let taken = self.switches(l);
            let abreast = |s: f64| {
                self.lanes
                    .iter()
                    .any(|x| x.line == l && s > x.from - 10.0 && s < x.to + 10.0)
            };
            for w in line.way.iter().step_by(2) {
                let room = if leave { w.after } else { w.before };
                let edge = 32.0;
                if room < SEAT
                    || line.change
                    || abreast(w.s)
                    || (leave && w.fast > FAST)
                    || line.highlight.is_some_and(|(_, a, b)| w.s > a && w.s < b)
                    || w.s < edge
                    || w.s > line.len - edge
                    || taken.iter().any(|&(t, split)| {
                        let (merge, ties, splits) = self.set.apart;
                        let need = match (leave, split) {
                            (true, true) => splits,
                            (true, false) if w.s > t => merge,
                            (false, true) if w.s < t => merge,
                            _ => ties,
                        };
                        (t - w.s).abs() < need
                    })
                {
                    continue;
                }
                out.push(Pose {
                    p: w.at,
                    psi: w.psi,
                    slope: w.slope,
                    end: End::On(l, w.s),
                });
            }
        }
        out
    }

    /// Those of `seats` that stand in the longest stretch of a line without a split, if it is
    /// longer than `bare`, and not near its ends: a rider there has gone longest without a
    /// choice. `spent` are stretches (their line and beginning) where no link was found.
    fn barest(&self, seats: &[Pose], spent: &[(usize, f64)]) -> Option<((usize, f64), Vec<Pose>)> {
        let mut gaps: Vec<(f64, usize, f64)> = Vec::new();
        for (l, line) in self.lines.iter().enumerate() {
            let mut at: Vec<f64> = self
                .switches(l)
                .into_iter()
                .filter(|x| x.1)
                .map(|x| x.0)
                .collect();
            at.extend([0.0, line.len]);
            at.sort_by(f64::total_cmp);
            gaps.extend(at.windows(2).map(|w| (w[1] - w[0], l, w[0])));
        }
        gaps.retain(|g| g.0 > self.set.bare && !spent.contains(&(g.1, g.2)));
        gaps.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        gaps.into_iter().find_map(|(long, l, from)| {
            let here: Vec<Pose> = seats
                .iter()
                .copied()
                .filter(|p| {
                    let edge = 0.2 * long;
                    matches!(p.end, End::On(m, s)
                        if m == l && s > from + edge && s < from + long - edge)
                })
                .collect();
            (!here.is_empty()).then_some(((l, from), here))
        })
    }

    /// Where the switches of a line stand, metres along it, and whether each is a split.
    fn switches(&self, l: usize) -> Vec<(f64, bool)> {
        self.lines
            .iter()
            .flat_map(|x| [(x.from, true), (x.to, false)])
            .filter_map(|(e, split)| match e {
                End::On(m, s) if m == l => Some((s, split)),
                _ => None,
            })
            .collect()
    }

    /// The best line from one of these poses to one of those: every pair is looked at, by a
    /// bend, a straight and a bend, with a lap if there is height to lose.
    /// A line with the place's highlight from one line to another.
    fn detour(&self, want: Highlight, r: &mut Rng) -> Option<Line> {
        let (from, to) = (self.seats(true), self.seats(false));
        if from.is_empty() || to.is_empty() {
            return None;
        }
        let mut good: Vec<(f64, Rough)> = Vec::new();
        for _ in 0..self.set.tries {
            let f = &from[r.below(from.len() as u64) as usize];
            let t = &to[r.below(to.len() as u64) as usize];
            // Less height than this is too short a line, more one that takes the place over.
            if !(18.0..=70.0).contains(&(f.p.y - t.p.y)) {
                continue;
            }
            let Some(w) = self.wander(f, t, self.kind, Some(want), r) else {
                continue;
            };
            let spots = self.trace(&w);
            if self.clear(&spots, w.len, f, t, 0.0) {
                good.push((self.worth(&w, &spots), w));
                if good.len() >= 8 {
                    break;
                }
            }
        }
        good.sort_by(|a, b| b.0.total_cmp(&a.0));
        good.iter().find_map(|(_, w)| self.lay(w))
    }

    fn join(&self, from: &[Pose], to: &[Pose], r: &mut Rng) -> Option<Line> {
        let (aim, radii) = habit(self.kind, -self.cell.c.y);
        // (The ways to and from the lanes have little room.)
        let least = if self.bed.is_some() { 0.0 } else { radii.0 };
        let radii = (least.max(13.0), radii.1);
        let mut fits: Vec<(u64, Rough)> = Vec::new();
        let linking = from.len().min(to.len()) > 1;
        // How much of a link must follow the pattern of the place. None of it round a shaft or
        // beside a chasm: what goes there is in the rock, and asking for it left a rider in a
        // shaft without a single choice. (Their middles stay free by `open_middle`.)
        let least = match self.kind {
            Kind::Chasm | Kind::Shaft => 0.0,
            _ => 0.2,
        };
        // Whole laps suit a tangle or a shaft, not straight tunnels.
        let laps = if matches!(self.kind, Kind::Cavern | Kind::Shaft) || self.bed.is_some() {
            2
        } else {
            1
        };
        // More tries for each pair where there are few pairs.
        let turns = (12_000 / (from.len() * to.len()).max(1)).clamp(3, 40);
        for f in from {
            for t in to {
                let fall = f.p.y - t.p.y;
                if !(3.2..=48.0).contains(&fall) {
                    continue;
                }
                if let (End::On(a, s), End::On(b, u)) = (f.end, t.end) {
                    if a == b && u < s + 60.0 {
                        continue;
                    }
                }
                let (least, most) = self.lens(fall);
                if len2(f.p.x - t.p.x, f.p.z - t.p.z) > most {
                    continue;
                }
                for _ in 0..turns {
                    let (head, tail, p0, p1) = self.ends(f, t, (r.sign(), r.sign()));
                    let fixed = self.len_of(&head) + self.len_of(&tail);
                    let (a, b) = (
                        *self.pick(r, radii.0, radii.1),
                        *self.pick(r, radii.0, radii.1),
                    );
                    for (sa, sb) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                        let Some(w) = way(p0, (&a, sa), p1, (&b, sb), self.flat) else {
                            continue;
                        };
                        let once = fixed + a.len(w.0) + w.1 + b.len(w.2);
                        for lap in [0.0, TAU].into_iter().take(laps) {
                            let len = once + a.radius * lap;
                            if len < least || len > most {
                                continue;
                            }
                            let mut moves = head.clone();
                            moves.extend([
                                Move::Turn(a, sa * (w.0 + lap)),
                                Move::Run(w.1),
                                Move::Turn(b, sb * w.2),
                            ]);
                            moves.extend(&tail);
                            fits.push((
                                r.next_u64(),
                                Rough {
                                    winds: Self::winds_of(&moves, len),
                                    moves,
                                    from: *f,
                                    to: *t,
                                    len,
                                    bit: None,
                                },
                            ));
                        }
                    }
                }
            }
        }
        fits.sort_unstable_by_key(|x| x.0);
        let mut good: Vec<(f64, &Rough)> = Vec::new();
        for (_, w) in fits.iter().take(1500) {
            let spots = self.trace(w);
            let grain = self.grain(&spots);
            // A choice is worth more than the pattern, but not a line right across it.
            if (grain < least && linking) || !self.clear(&spots, w.len, &w.from, &w.to, 0.0) {
                continue;
            }
            let other = !matches!((w.from.end, w.to.end), (End::On(a, _), End::On(b, _)) if a == b);
            let seat = w
                .moves
                .iter()
                .any(|m| matches!(m, Move::Run(l) if *l > 24.0));
            good.push((
                -(w.winds - aim).abs() / 600.0
                    + if other { 1.0 } else { 0.0 }
                    + if seat { 0.6 } else { 0.0 }
                    + 4.0 * grain,
                w,
            ));
            if good.len() >= 16 {
                break;
            }
        }
        good.sort_by(|a, b| b.0.total_cmp(&a.0));
        good.iter().find_map(|(_, w)| self.lay(w))
    }

    fn add(&mut self, line: Line) {
        self.net.add(self.lines.len(), &line.way);
        self.lines.push(line);
    }

    /// Small drops and humps in the straights that are left, once every line is laid: a switch
    /// goes before them.
    fn small(&mut self, r: &mut Rng) {
        for l in 0..self.lines.len() {
            let mut done = 0.0;
            while let Some((k, a, b)) = self.spare(l, done) {
                done = b;
                let line = &self.lines[l];
                let u = 0.5
                    * (speed_at(-line.way[0].at.y) + speed_at(-line.way[line.way.len() - 1].at.y));
                let near = line.way[(a / STEP) as usize + 1];
                let (v, slope) = (u * near.fast, near.slope);
                // A drop needs more room, so it comes first where there is enough.
                for what in [Small::Drop, Small::Hump] {
                    let Some(hop) = fitting(what, v, slope, b - a) else {
                        continue;
                    };
                    let at = a + r.range(0.0, 1.0) * (b - a - hop.on).min(12.0);
                    if let Some(new) = self.hopped(l, k, at, &hop, u) {
                        let more = hop.len - hop.on;
                        done = at + hop.len + 12.0;
                        self.lines[l] = new;
                        for x in self.lines.iter_mut() {
                            for e in [&mut x.from, &mut x.to] {
                                if let End::On(m, s) = e {
                                    if *m == l && *s > at {
                                        *s += more;
                                    }
                                }
                            }
                        }
                        for x in self.lanes.iter_mut().filter(|x| x.line == l && x.from > at) {
                            x.from += more;
                            x.to += more;
                        }
                        for x in self.stops.iter_mut().filter(|x| x.0 == l && x.1 > at) {
                            x.1 += more;
                        }
                        self.net = Net::new(self.cell.c);
                        for (i, x) in self.lines.iter().enumerate() {
                            self.net.add(i, &x.way);
                        }
                        break;
                    }
                }
            }
        }
    }

    /// The first stretch of straight from `done` on that nothing else on the line needs, and
    /// the piece it is on.
    fn spare(&self, l: usize, done: f64) -> Option<(usize, f64, f64)> {
        let line = &self.lines[l];
        let end = |e: End| match e {
            End::On(..) => PARTING,
            _ => CALM,
        };
        let mut taken = vec![
            (0.0, done.max(end(line.from))),
            (line.len - end(line.to), line.len),
        ];
        // Beside a switch the two tracks are still near one another.
        taken.extend(self.switches(l).into_iter().map(|(s, split)| {
            if split {
                (s - CALM, s + PARTING)
            } else {
                (s - PARTING, s + CALM)
            }
        }));
        taken.extend(line.highlight.map(|(_, a, b)| (a, b + 10.0)));
        let own = self.lanes.iter().filter(|x| x.line == l);
        taken.extend(own.map(|x| (x.from - PARTING, x.to + PARTING)));
        taken.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut s0 = 0.0;
        for (k, p) in line.pieces.iter().enumerate() {
            let s1 = s0 + p.len();
            if let Piece::Straight { .. } = p {
                let mut a = s0 + 1.0;
                for &(x, y) in taken.iter().chain([&(s1 - 1.0, s1)]) {
                    if x.min(s1 - 1.0) - a >= 30.0 {
                        return Some((k, a, x.min(s1 - 1.0)));
                    }
                    a = a.max(y);
                }
            }
            s0 = s1;
        }
        None
    }

    /// A line with a small drop or hump at `at` in its piece `k`, if that is clear and keeps
    /// the wheels on.
    fn hopped(&self, l: usize, k: usize, at: f64, hop: &Hop, u: f64) -> Option<Line> {
        let old = &self.lines[l];
        let s0: f64 = old.pieces[..k].iter().map(Piece::len).sum();
        let (before, after) = (at - s0, s0 + old.pieces[k].len() - at - hop.on);
        let mut pieces = old.pieces[..k].to_vec();
        pieces.push(Piece::Straight { len: before });
        pieces.extend(&hop.pieces);
        pieces.push(Piece::Straight { len: after });
        pieces.extend(&old.pieces[k + 1..]);
        let mut samples: Vec<Sample> = Vec::new();
        let mut turtle = old.start;
        for p in &pieces {
            let (s, e) = Turtle::integrate(turtle, p);
            samples.extend(s.into_iter().skip(usize::from(!samples.is_empty())));
            turtle = e;
        }
        let len = samples.last()?.s;
        let v0 = speed_at(-old.start.pos.y);
        let model = SpeedModel::default();
        let bands = model.integrate(&samples, Band { lo: v0, hi: v0 }, 1.0);
        let on = |s: f64| s >= at && s <= at + hop.len;
        let lifts = samples.iter().zip(&bands).any(|(s, b)| {
            on(s.s) && model.specific_force(&s.frame, FAST * b.hi).1 > -0.05 * model.gravity
        });
        let way = laid(&samples, &bands, u);
        let clear = way.iter().filter(|w| on(w.s)).all(|w| {
            let spot = Spot { p: w.at, s: w.s };
            self.within(&spot, len, old.from, old.to, 0.4)
                && !self.net.any(w.at, |m, i| {
                    let o = &self.lines[m].way[i];
                    len2(w.at.x - o.at.x, w.at.z - o.at.z) < NEAR - 0.4
                        && (w.at.y - o.at.y).abs() < OVER - 0.4
                        && (m != l || (o.s - w.s).abs() > 25.0)
                })
        });
        if lifts || !clear {
            return None;
        }
        let more = hop.len - hop.on;
        let moved = |(h, a, b): (Highlight, f64, f64)| {
            let d = if a > at { more } else { 0.0 };
            (h, a + d, b + d)
        };
        let mut small = old.small.clone();
        small.push((hop.what, at, at + hop.len));
        Some(Line {
            pieces,
            way,
            len,
            highlight: old.highlight.map(moved),
            small,
            ..old.clone()
        })
    }
}

impl Places {
    /// A place with its lines, worked out from the seed and the place alone.
    pub fn dig(&self, id: Id, set: &Settings) -> Dug {
        let doors = self.doors_of(id);
        let mut first: Vec<usize> = Vec::new();
        let mut best: Option<Dug> = None;
        // A way on matters more than a free middle: where none is found, lines may cross it.
        for round in 0..2 * set.rounds {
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
        best.expect("at least one round")
    }

    fn dig_once(&self, id: Id, doors: &[Door], first: &[usize], set: &Settings, round: u64) -> Dug {
        let cell = self.cell(id);
        let kind = self.kind(id);
        let heart = self.heart(&cell, kind);
        let depth = -cell.c.y;
        let slope = grade_at(depth);
        let highlight = self.highlight(id);
        let mut r = draws(self.seed, id, 50 + round as i64);
        let mut work = Work {
            places: self,
            cell: &cell,
            set,
            kind,
            heart,
            doors,
            shapes: Shapes::new(speed_at(depth), slope, depth),
            slope,
            flat: cos(slope.to_radians()),
            lines: Vec::new(),
            net: Net::new(cell.c),
            strict: round < set.rounds,
            lanes: Vec::new(),
            stops: Vec::new(),
            bed: None,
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
            let line = [(own, special.map(|_| 3)), (own, None), (Kind::Cavern, None)]
                .into_iter()
                .enumerate()
                .filter(|(i, (_, n))| *i > 0 || n.is_some())
                .find_map(|(i, (k, _))| {
                    let (n, want) = [(3, special), (near, None), (4, None)][i];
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
        work.small(&mut draws(self.seed, id, 70 + round as i64));
        let ring = work.ring().1.wide * work.flat;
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
            unserved,
            crew: draws(self.seed, id, 60).next_u64(),
            rounds: round + 1,
        }
    }
}
