//! The support catalogue (round W1b): what holds the track where the gravel bed, the set, the
//! crib and the one-storey trestle cannot. Each support is built from the game's own timber
//! (`crate::timber`: the same stock, caps, posts and braces) and placed from what is around
//! the track: rays through the rock find the wall, the floor and the roof it stands on.
//!
//! Which supports exist and how each looks is the user's (DECISIONS 2026-12-19, grilled by
//! site-w1a; the sketches are `notes/rounds/w1a-sketches.html`, whose letters the kinds name).
//! **Every size in this file is the pane's placeholder** until the user has decided it on the
//! test yard (`crate::yard`).
//!
//! A support is built along a [`Run`] of track in frames a few metres apart, like the trestle's
//! bents: [`Run::frame`] is what stands at one of them, [`Run::bay`] what reaches from one to
//! the next (the track's stringers are the drawer's, as over a hall).
//!
//! Bevy-free (SPEC §14).

use glam::DVec3;

use crate::density::{level_basis, DensityField};
use crate::timber::{
    bent_feet, Beam, BRACE_H, BRACE_W, CAP_HALF, CRIB_TIMBER, FOOT_SINK, GAUGE_HALF, POST_X,
    RAIL_HEIGHT, TIE_THICKNESS, TIE_UNDERSIDE, TIMBER,
};
use crate::track::Frame;

/// The supports of the catalogue, by the sketches' letters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// 1A: a ledge, gravel on the bare shelf.
    LedgeBare,
    /// 1B: a ledge, gravel held by a timber kerb.
    LedgeKerb,
    /// 1C: half shelf, the inner side on rock, the outer on an arm and a strut.
    HalfShelf,
    /// 1D: a ledge cut deep under the rock, posts on the open edge up to the rock.
    LedgePosts,
    /// 1E: a plank deck on arms and struts.
    TimberShelf,
    /// 1F: an arm out of the wall, a long strut from the wall below past its end into the
    /// roof, a short brace between them.
    CornerShelf,
    /// The wall bracket of the Field Guide: an arm and a strut.
    Bracket,
    /// The trestle (2A and 2C of the sketches as one formula; user, 2026-12-20: "regular/
    /// leaning trestles are actually the same thing, the lean just allows it to be a bit
    /// taller"): storeys under a cap, the legs plumb while the floor is near and leaning out
    /// more the deeper it lies ([`lean_for`]).
    Trestle,
    /// 3C: a bridge of plain long beams.
    Beams,
    /// 3A: a bridge on struts from sockets in both walls.
    Strutted,
    /// 3B: a bridge of braced frames up both sides of the track, joined by a cap over each
    /// pair of posts; where both walls have rock below the track, a strut from a socket in
    /// each wall up under each frame (user, 2026-12-19: "struts where rock allows").
    Framed,
    /// 3B without the struts, as it is built where the walls have no rock for them.
    FramedPlain,
    /// The stacked trestle: the same trestle as a tower beside the tracks, an arm and a strut
    /// out to each of [`STACK_LEVELS`] tracks one above another; it may carry a track on its
    /// cap as well (user, 2026-12-20: "Both forms"). The same height limit and lean.
    Stacked(Stack),
    /// 4A: a natural column of rock, timber blocking on top.
    PierRough,
    /// 4B: a squared column with a timber cap.
    PierSquared,
}

/// How a stacked trestle stands to the ridden track.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Stack {
    /// The tower is on this side of the ridden track (−1 left, +1 right); riding the track
    /// along its top, the side the one-sided arms do not reach.
    pub side: i8,
    /// The level the cart rides, 0 the lowest; [`STACK_LEVELS`]: the track along the
    /// tower's top. The other tracks are laid to be looked at.
    pub level: u8,
    /// Arms and tracks on both sides of the tower.
    pub both: bool,
    /// A track along the tower's top, centred over its posts, one level over the highest
    /// arms (user, 2026-12-19: "we should be able to cross directly over the top").
    pub over: bool,
    /// Rail to rail from one level to the next, decimetres ([`STACK_GAP`] is 54).
    pub gap_dm: u8,
}

/// The rock, as the supports ask about it.
pub trait Rock {
    /// Where a ray from `from` (in the air) along `dir` enters rock within `max` metres.
    fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3>;
    /// Whether the point is rock.
    fn solid(&self, p: DVec3) -> bool;
}

/// A member's end in the rock: from where its line met the surface at `hit`, on along `dir`
/// until the rock holds it, [`FOOT_SINK`] deep at least (a surface met at a slant, or a step
/// of the rock's lattice, can leave the first half metre in the air).
fn sink(rock: &dyn Rock, hit: DVec3, dir: DVec3) -> DVec3 {
    let mut d = FOOT_SINK;
    while d < FOOT_SINK + 2.0 && !rock.solid(hit + dir * d) {
        d += 0.2;
    }
    hit + dir * d
}

/// Where a member that leaves `from` (in the air) along `dir` ends in the rock within `max`
/// metres: the surface its line meets and its sunk end ([`sink`]). A nub the line only
/// clips (the corner of one lattice cell, a knob of the rough face where a hollow opens) has
/// air behind it and holds nothing: the line goes on through it to the rock behind (W1b: a
/// spreading leg, a bracket's socket and a strut each ended in the air behind such a nub once
/// the yard's lap was turned into other rock).
fn anchor(rock: &dyn Rock, from: DVec3, dir: DVec3, max: f64) -> Option<(DVec3, DVec3)> {
    let (mut from, mut left) = (from, max);
    for _ in 0..8 {
        let hit = rock.hit(from, dir, left)?;
        // The last point tried is air: the line goes on from there.
        let mut d = FOOT_SINK;
        loop {
            if rock.solid(hit + dir * d) {
                return Some((hit, hit + dir * d));
            }
            if d >= FOOT_SINK + 1.0 {
                break;
            }
            d += 0.2;
        }
        left -= (hit - from).dot(dir) + d;
        from = hit + dir * d;
        if left <= 0.0 {
            return None;
        }
    }
    None
}

impl Rock for DensityField {
    fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3> {
        self.wall_hit(from, dir, max)
    }

    fn solid(&self, p: DVec3) -> bool {
        self.solid_at(p)
    }
}

/// Frames stand this far apart at most, metres (the trestle's bent spacing).
pub const FRAME_SPACING: f64 = 4.0;
/// A storey of a tall trestle, metres, and the least a bottom storey may be before it joins
/// the one above.
pub const STOREY: f64 = 3.2;
pub const STOREY_MIN: f64 = 1.5;
/// The trestle's lean (user, 2026-12-20): the floor depth under the rails up to which the
/// legs are plumb, and from there the lean rising evenly, as it would to [`BATTER`] metres
/// outward per metre down over a floor [`LEAN_FULL`] under (the rate the user saw drawn).
pub const BATTER: f64 = 0.2;
pub const LEAN_FROM: f64 = 8.0;
pub const LEAN_FULL: f64 = 20.0;
/// The deepest floor a trestle stands on, stacked or not (user, 2026-12-20: "16 or so m is a
/// good limit for trestles... including the stacked one"); its legs lean 0.13 there.
pub const TRESTLE_MAX: f64 = 16.0;
/// The rock's roughness may put a floor this much deeper than the hollow was meant before the
/// trestle counts as out of reach.
pub const TRESTLE_SLACK: f64 = 2.0;

/// The lean of a trestle whose floor lies `height` metres under its rails: none up to
/// [`LEAN_FROM`], rising evenly as to [`BATTER`] at [`LEAN_FULL`].
pub fn lean_for(height: f64) -> f64 {
    ((height - LEAN_FROM) / (LEAN_FULL - LEAN_FROM)).clamp(0.0, 1.0) * BATTER
}
/// How far the supports look for rock: under a trestle, beside a bracket, along a strut.
pub const FLOOR_REACH: f64 = 80.0;
/// A floor nearer than this under both posts is the game's one-storey bent's.
pub const LOW_FLOOR: f64 = 2.2;
pub const WALL_REACH: f64 = 9.0;
pub const STRUT_REACH: f64 = 18.0;
/// A bracket's strut, degrees under the level; a corner shelf's long strut, degrees off plumb.
pub const BRACKET_STRUT_DEG: f64 = 50.0;
pub const CORNER_STRUT_DEG: f64 = 36.0;
/// Where the corner shelf's long strut crosses the arm, metres out from the centre line on the
/// open side (the cart's clearance is 1.1 m), and how far past it the arm ends.
pub const CORNER_STRUT_X: f64 = 1.8;
pub const CORNER_ARM_PAST: f64 = 0.4;
/// A corner shelf's place is "along a wall with a roof close above" (DECISIONS, 2026-12-19):
/// its long strut has to meet the roof within this, metres over the arm. In a tall shaft it
/// found a roof 15 m up and its strut was 28 to 30 m long (review-w2, batch 2).
pub const CORNER_ROOF: f64 = 7.0;
/// Lighter stock for struts and braces.
pub const STRUT: f64 = 0.24;
/// A ledge's kerb and posts stand this far inside the shelf's edge.
pub const KERB_IN: f64 = 0.3;
/// A bridge's long beams (3C) and a framed bridge's chords: width, height.
pub const LONG_BEAM: (f64, f64) = (0.34, 0.46);
/// A beam bridge on a bend is a deck of long beams no further apart than this, as wide as
/// the rails wander off the line between its seats.
pub const DECK_STEP: f64 = 0.4;
pub const CHORD: f64 = 0.3;
/// A framed bridge's frames stand this far from the centre line (as a set's posts, and as the
/// Field Guide draws them), and its top chord this high
/// over the rail plane.
pub const TRUSS_X: f64 = 1.9;
pub const TRUSS_TOP: f64 = SET_CAP_Y - TIMBER * 0.5 - CHORD * 0.5;
/// The centre of a tunnel set's cap over the rail plane (the app's `frames::FRAME_CAP_Y`):
/// the chase camera passes under it. The braced bridge's caps sit there too (user,
/// 2026-12-19: "as a tunnel set").
pub const SET_CAP_Y: f64 = 3.45;
/// The stacked trestle: rail to rail from one level to the next, each track's centre line
/// out from the tower's (both as the Field Guide draws them; placeholders), and the levels.
pub const STACK_GAP: f64 = 5.4;
pub const STACK_OUT: f64 = 3.25;
pub const STACK_LEVELS: u8 = 3;
/// A stacked trestle's strut leaves the tower's post this far under the arm.
pub const STACK_STRUT_DROP: f64 = 2.6;
/// A beam's end finds its rock within this far under it, or the support is not sound (the
/// rough face at a hollow's mouth can stand back and leave the floor 4.3 m down: one station
/// in a thousand, seeds 1 to 12 over four laps).
pub const BEARING_DEPTH: f64 = 5.0;
/// A bridge's beams bear this far onto the rock at each end.
pub const BEARING: f64 = 1.2;

/// What was built: the beams, the points that must lie in rock (every foot and socket), and
/// whether every member found the rock it needs.
#[derive(Clone, Debug, Default)]
pub struct Built {
    pub beams: Vec<Beam>,
    pub feet: Vec<DVec3>,
    pub sound: bool,
}

impl Built {
    fn new() -> Self {
        Self {
            beams: Vec::new(),
            feet: Vec::new(),
            sound: true,
        }
    }

    fn add(&mut self, other: Built) {
        self.beams.extend(other.beams);
        self.feet.extend(other.feet);
        self.sound &= other.sound;
    }
}

/// No single timber is longer than this, metres; a longer member is spliced: sticks joined
/// end to end, a plate on either face across each joint (user, 2026-12-19: "Splice past
/// about 12 m").
pub const MAX_STICK: f64 = 12.0;
/// A splice plate: its length along the member and its thickness.
pub const SPLICE_PLATE: (f64, f64) = (1.2, 0.06);

/// The same timbers with every member over [`MAX_STICK`] cut into equal sticks and plated at
/// the joints. A rail nobody rides ([`crate::timber::STEEL_KEY`]) is left whole.
pub fn spliced(beams: Vec<Beam>) -> Vec<Beam> {
    let mut out = Vec::with_capacity(beams.len());
    for b in beams {
        let len = b.len();
        if len <= MAX_STICK || b.key.2 == crate::timber::STEEL_KEY {
            out.push(b);
            continue;
        }
        let n = (len / MAX_STICK).ceil() as u64;
        let dir = (b.b - b.a) / len;
        let u = (b.up - dir * b.up.dot(dir)).normalize_or_zero();
        let v = dir.cross(u);
        for i in 0..n {
            let (t0, t1) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
            out.push(Beam {
                a: b.a.lerp(b.b, t0),
                b: b.a.lerp(b.b, t1),
                key: (b.key.0, b.key.1, b.key.2 + 5000 * i),
                ..b
            });
            if i == 0 {
                continue;
            }
            let joint = b.a.lerp(b.b, t0);
            for (j, side) in [-1.0f64, 1.0].into_iter().enumerate() {
                let c = joint + v * (side * (b.w + SPLICE_PLATE.1) * 0.5);
                out.push(Beam {
                    a: c - dir * (SPLICE_PLATE.0 * 0.5),
                    b: c + dir * (SPLICE_PLATE.0 * 0.5),
                    up: u,
                    w: SPLICE_PLATE.1,
                    h: b.h * 0.8,
                    key: (b.key.0, b.key.1, b.key.2 + 5000 * i + 2500 + j as u64),
                });
            }
        }
    }
    out
}

/// A stretch of track one support holds, from `s0` to `s1`.
pub struct Run<'a> {
    pub kind: Kind,
    pub s0: f64,
    pub s1: f64,
    pub eval: &'a dyn Fn(f64) -> Frame,
    pub rock: &'a dyn Rock,
    /// The colour key's first part (the drawer's segment id).
    pub key: u64,
}

fn beam(a: DVec3, b: DVec3, up: DVec3, w: f64, h: f64, key: (u64, u64, u64)) -> Beam {
    Beam {
        a,
        b,
        up,
        w,
        h,
        key,
    }
}

/// The cap across under the ties at `f`, `half` long each way (as the trestle bent's).
fn cap(f: &Frame, half: f64, key: (u64, u64, u64)) -> Beam {
    let c = f.pos + f.up * (TIE_UNDERSIDE - TIMBER * 0.5);
    beam(
        c - f.right * half,
        c + f.right * half,
        f.up,
        TIMBER,
        TIMBER,
        key,
    )
}

/// The ground under the lateral offset `x` at `f`: its height along the level up from the rail
/// plane (negative: below). The ray starts half a metre over the rail plane.
pub fn ground(rock: &dyn Rock, f: &Frame, x: f64) -> Option<f64> {
    let (right, up) = level_basis(f.tangent);
    let base = f.pos + right * x;
    rock.hit(base + up * 0.5, -up, FLOOR_REACH)
        .map(|hit| (hit - base).dot(up))
}

/// The ground under the lateral offset `x` at `f` that holds a load: its height as
/// [`ground`] gives it, and the height of a point in the rock under it (blocking is stacked
/// down to there, so its lowest course lies in the rock as meshed).
fn footing(rock: &dyn Rock, f: &Frame, x: f64) -> Option<(f64, f64)> {
    let (right, up) = level_basis(f.tangent);
    let base = f.pos + right * x;
    anchor(rock, base + up * 0.5, -up, FLOOR_REACH)
        .map(|(hit, foot)| ((hit - base).dot(up), (foot - base).dot(up)))
}

impl Run<'_> {
    /// The spacing of the frames and how many bays there are (frames `0..=n`).
    pub fn pitch(&self) -> (f64, u64) {
        let n = ((self.s1 - self.s0) / FRAME_SPACING).ceil().max(1.0);
        ((self.s1 - self.s0) / n, n as u64)
    }

    fn at(&self, k: u64) -> Frame {
        (self.eval)(self.s0 + k as f64 * self.pitch().0)
    }

    /// The frame at a fraction of the run.
    fn frac(&self, t: f64) -> Frame {
        (self.eval)(self.s0 + t * (self.s1 - self.s0))
    }

    /// Everything, frame by frame and bay by bay.
    pub fn all(&self) -> Built {
        let mut out = Built::new();
        let n = self.pitch().1;
        for k in 0..=n {
            out.add(self.frame(k));
            if k < n {
                out.add(self.bay(k));
            }
        }
        out
    }

    /// What stands at frame `k`.
    pub fn frame(&self, k: u64) -> Built {
        let mut out = self.frame_unspliced(k);
        out.beams = spliced(out.beams);
        out
    }

    fn frame_unspliced(&self, k: u64) -> Built {
        let f = self.at(k);
        let n = self.pitch().1;
        let key = (self.key, k);
        // Where the floor is close under the track (the ends of a hall), the game's own bent
        // stands, as it does at a hall's mouth.
        let tall = matches!(
            self.kind,
            Kind::Bracket
                | Kind::TimberShelf
                | Kind::CornerShelf
                | Kind::Trestle
                | Kind::Stacked(_)
        );
        if tall {
            // The ground that holds a post: under a thin lip at a mouth the floor is the
            // hollow's, far below, and the bent is not the game's low one.
            let firm = |x: f64| footing(self.rock, &f, x).map(|(_, deep)| deep + FOOT_SINK);
            let close = |x: f64| firm(x).is_some_and(|g| g > -LOW_FLOOR);
            if close(-POST_X) && close(POST_X) {
                // The game's bent puts each foot [`FOOT_SINK`] under the ground the ray found;
                // on the lattice that point can lie in a neighbouring cell that is air (a
                // step of the floor at a mouth), so the ground under a foot is taken lower
                // until the rock as meshed holds it (a crack one cell wide under a post
                // went 2.2 m down once in 3,800 stations).
                let found = |x: f64| {
                    if x == 0.0 {
                        ground(self.rock, &f, x).unwrap_or(-LOW_FLOOR)
                    } else {
                        firm(x).unwrap_or(-LOW_FLOOR)
                    }
                };
                let mut lower = [0.0f64; 2];
                for _ in 0..25 {
                    let g = |x: f64| {
                        found(x)
                            - if x == 0.0 {
                                0.0
                            } else {
                                lower[(x > 0.0) as usize]
                            }
                    };
                    let Some(feet) = bent_feet(&f, &g) else {
                        break;
                    };
                    let afloat: Vec<usize> =
                        (0..2).filter(|i| !self.rock.solid(feet[*i])).collect();
                    if afloat.is_empty() {
                        break;
                    }
                    for i in afloat {
                        lower[i] += 0.2;
                    }
                }
                let g = |x: f64| {
                    found(x)
                        - if x == 0.0 {
                            0.0
                        } else {
                            lower[(x > 0.0) as usize]
                        }
                };
                let mut out = Built::new();
                let (beams, _) = crate::timber::bent(&f, &g, key);
                if beams.is_empty() {
                    out.beams.push(cap(&f, CAP_HALF, (self.key, k, 1)));
                } else {
                    out.feet.extend(bent_feet(&f, &g).into_iter().flatten());
                    out.beams = beams;
                }
                return out;
            }
        }
        match self.kind {
            Kind::LedgeBare => Built::new(),
            Kind::LedgeKerb => ledge_post(&f, self.rock, key, false),
            Kind::LedgePosts => ledge_post(&f, self.rock, key, true),
            Kind::HalfShelf | Kind::Bracket | Kind::TimberShelf => bracket(&f, self.rock, key),
            Kind::CornerShelf => corner(&f, self.rock, key),
            Kind::Trestle => trestle(&f, self.rock, key, STOREY, true, None),
            Kind::Stacked(st) => stacked(&f, self.rock, key, st, self.stack_lean(st)),
            Kind::Beams => {
                // Bearing caps on the rock at both ends, nothing between.
                let mut out = Built::new();
                if k == 0 || k == n {
                    out.beams.push(cap(&f, CAP_HALF, (self.key, k, 1)));
                }
                out
            }
            Kind::Strutted | Kind::PierRough | Kind::PierSquared => {
                let mut out = Built::new();
                out.beams.push(cap(&f, CAP_HALF, (self.key, k, 1)));
                if k == 0 || k == n {
                    for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
                        out.add(self.bearing(
                            k == n,
                            0.5,
                            side * GAUGE_HALF,
                            TIE_UNDERSIDE - TIMBER,
                            90 + i as u64,
                        ));
                    }
                }
                out
            }
            Kind::Framed | Kind::FramedPlain => {
                let mut out = Built::new();
                // A floor beam out to the frames; between the ends a post up each side.
                out.beams
                    .push(cap(&f, TRUSS_X + CHORD * 0.5 + 0.1, (self.key, k, 1)));
                if k > 0 && k < n {
                    for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
                        let base = f.pos + f.right * (side * TRUSS_X);
                        out.beams.push(beam(
                            base + f.up * (TIE_UNDERSIDE - TIMBER),
                            base + f.up * TRUSS_TOP,
                            f.right,
                            STRUT,
                            STRUT,
                            (self.key, k, 30 + i as u64),
                        ));
                    }
                    // The cap across the track on the two top beams, where a set's cap is.
                    let c = f.pos + f.up * SET_CAP_Y;
                    let half = TRUSS_X + CHORD * 0.5 + 0.1;
                    out.beams.push(beam(
                        c - f.right * half,
                        c + f.right * half,
                        f.up,
                        TIMBER,
                        TIMBER,
                        (self.key, k, 2),
                    ));
                }
                out
            }
        }
    }

    /// What reaches from frame `k` to frame `k + 1`.
    pub fn bay(&self, k: u64) -> Built {
        let mut out = self.bay_unspliced(k);
        out.beams = spliced(out.beams);
        out
    }

    fn bay_unspliced(&self, k: u64) -> Built {
        let n = self.pitch().1;
        let (f0, f1) = (self.at(k), self.at(k + 1));
        let mut out = Built::new();
        match self.kind {
            Kind::LedgeKerb | Kind::LedgePosts => {
                // The kerb: one timber along the shelf's edge, lying on the ground.
                if let (Some(a), Some(b)) = (kerb_point(&f0, self.rock), kerb_point(&f1, self.rock))
                {
                    let up = level_basis(f0.tangent).1;
                    out.beams.push(beam(
                        a + up * 0.12,
                        b + up * 0.12,
                        up,
                        0.26,
                        TIMBER,
                        (self.key, k, 40),
                    ));
                }
            }
            Kind::TimberShelf => out.add(deck(&f0, &f1, self.rock, (self.key, k))),
            Kind::Beams if k == 0 => {
                let (left, right) = self.bows();
                // A rail is over its own beam still while the track is this near the line
                // from seat to seat: a beam under each rail.
                if left.max(right) < 0.5 * LONG_BEAM.0 - 0.05 {
                    out.add(self.long_beams(0.0, 1.0, GAUGE_HALF, LONG_BEAM, 0.0, 50));
                } else {
                    // On a bend the track leaves that line and the beams are straight: a
                    // deck of them, laid as chords are on a real curve, from under the one
                    // rail at the seats to under the other in the middle, so that the ties
                    // lie on beams all the way over (review-w2, item 14: the rails ran up to
                    // 0.47 m beside the two beams of a bridge on a bend).
                    let (lo, hi) = (-GAUGE_HALF - left, GAUGE_HALF + right);
                    let n = ((hi - lo) / DECK_STEP).ceil().max(1.0) as u64;
                    for j in 0..=n {
                        let part = 50 + 4 * j;
                        out.add(self.long_beam(
                            (0.0, 1.0),
                            lo + (hi - lo) * j as f64 / n as f64,
                            LONG_BEAM,
                            0.0,
                            [part, part + 1, part + 2],
                        ));
                    }
                }
            }
            Kind::Strutted if k == 0 => {
                // The straining beam under the middle of each stringer, between the heads
                // of the long struts.
                out.add(self.long_beams(0.28, 0.72, GAUGE_HALF, (0.26, TIMBER), 0.0, 50));
                out.add(self.wall_struts(0.28, 55));
                out.add(self.wall_struts(0.1, 60));
            }
            Kind::Stacked(st) => {
                out.beams.extend(stacked_bay(
                    &f0,
                    &f1,
                    (self.key, k),
                    st,
                    self.stack_lean(st),
                ));
            }
            Kind::Trestle => out
                .beams
                .extend(trestle_bay(&f0, &f1, self.rock, (self.key, k))),
            Kind::FramedPlain => out.add(self.truss_bay(k, n)),
            Kind::Framed => {
                out.add(self.truss_bay(k, n));
                if k == 0 && n >= 4 {
                    // Under the second post from each end, so the strut meets the bottom
                    // beam where a post stands on it.
                    // (and at most 8.5 m from the wall, so a long bridge's strut still finds
                    // its rock: user, 2026-12-20, "20 should have the bottom struts like 18
                    // and 19").
                    let post = (n as f64 * 0.28)
                        .round()
                        .min((8.5 / self.pitch().0).floor())
                        .max(1.0);
                    let struts = self.struts_to(
                        post / n as f64,
                        TRUSS_X,
                        TIE_UNDERSIDE - TIMBER - CHORD - 0.05,
                        80,
                    );
                    // Only where all four find their rock; plain where they do not.
                    if struts.sound {
                        out.add(struts);
                    }
                }
            }
            Kind::PierRough | Kind::PierSquared if k == 0 => {
                out.add(self.wall_struts(0.12, 55));
                out.add(self.pier(self.kind == Kind::PierSquared));
            }
            _ => {}
        }
        out
    }

    /// The lean of a stacked trestle's legs, one for the whole run so that its side tracks
    /// stay straight: from the tower's height over the floor under the middle of the run.
    fn stack_lean(&self, st: Stack) -> f64 {
        let f = self.frac(0.5);
        match footing(self.rock, &f, 0.0) {
            Some((g, _)) => lean_for(st.level_y(st.top()) - g),
            None => 0.0,
        }
    }

    /// What a beam's end bears on: blocking on the rock under it, `past` metres beyond the
    /// run's end (the far end when `far`), at the lateral offset `x`, up to `top` over the rail
    /// plane. The floor at a hollow's mouth lies lower than the tunnel's (the hall's clear
    /// zone), so a beam run onto it would hang in the air (user's notes 3 and 4, 2026-12-19:
    /// "the timbers aren't touching the end of the rock").
    fn bearing(&self, far: bool, past: f64, x: f64, top: f64, part: u64) -> Built {
        let mut out = Built::new();
        let mut f = self.frac(if far { 1.0 } else { 0.0 });
        f.pos += f.tangent * if far { past } else { -past };
        let (right, up) = level_basis(f.tangent);
        match footing(self.rock, &f, x).filter(|(g, _)| *g > top - BEARING_DEPTH) {
            Some((_, deep)) => {
                out.beams
                    .extend(blocking(&f, x, top, deep + 0.3, (self.key, part)));
                out.feet.push(f.pos + right * x + up * deep);
            }
            None => out.sound = false,
        }
        out
    }

    /// Whether a bridge of this kind finds rock to bear on at the run's start (`far`: at its
    /// end): under both long beams of a beam bridge, under both bottom chords of a truss,
    /// which lie [`TRUSS_X`] to each side of the rails. A bridge between two supports rests
    /// on their timber; an end that lies on the ground needs this (`choose::open_part`;
    /// review-w2, 23 December: bridges from the search ended up to 2.5 m short of a bank
    /// that runs askew).
    pub fn seated(&self, far: bool) -> bool {
        let past = BEARING - 0.6;
        let (x, top) = match self.kind {
            Kind::Beams => (GAUGE_HALF, TIE_UNDERSIDE - TIMBER - LONG_BEAM.1),
            Kind::Framed | Kind::FramedPlain => (TRUSS_X, TIE_UNDERSIDE - TIMBER - CHORD),
            _ => return true,
        };
        [-1.0f64, 1.0]
            .into_iter()
            .all(|side| self.bearing(far, past, side * x, top, 0).sound)
    }

    /// Beams along the track under each rail from the fraction `t0` to `t1` of the run, their
    /// tops under the stringers; at the run's ends they bear on the rock.
    fn long_beams(
        &self,
        t0: f64,
        t1: f64,
        x: f64,
        (w, h): (f64, f64),
        drop: f64,
        part: u64,
    ) -> Built {
        let mut out = Built::new();
        for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
            let i = i as u64;
            out.add(self.long_beam(
                (t0, t1),
                side * x,
                (w, h),
                drop,
                [part + i, part + 10 + i, part + 12 + i],
            ));
        }
        out
    }

    /// One such beam, `x` metres across from the rails' middle. `parts`: its own key's last
    /// number, and its two bearings'.
    fn long_beam(
        &self,
        (t0, t1): (f64, f64),
        x: f64,
        (w, h): (f64, f64),
        drop: f64,
        parts: [u64; 3],
    ) -> Built {
        let mut out = Built::new();
        let (fa, fb) = (self.frac(t0), self.frac(t1));
        let y = TIE_UNDERSIDE - TIMBER - h * 0.5 - drop;
        let mut a = fa.pos + fa.right * x + fa.up * y;
        let mut b = fb.pos + fb.right * x + fb.up * y;
        // Past its seats the beam runs on along its own line, which on a bend is not the
        // track's: its bearing is under it there.
        let dir = (b - a).normalize_or(fa.tangent);
        let past = BEARING - 0.6;
        if t0 <= 0.0 {
            a -= dir * BEARING;
            let x = x - past * dir.dot(fa.right);
            out.add(self.bearing(false, past, x, y - h * 0.5, parts[1]));
        }
        if t1 >= 1.0 {
            b += dir * BEARING;
            let x = x + past * dir.dot(fb.right);
            out.add(self.bearing(true, past, x, y - h * 0.5, parts[2]));
        }
        out.beams
            .push(beam(a, b, fa.up, w, h, (self.key, 0, parts[0])));
        out
    }

    /// How far the track's middle leaves the straight line between the run's ends, seen from
    /// above: the most to its left and the most to its right.
    fn bows(&self) -> (f64, f64) {
        let (fa, fb) = (self.frac(0.0), self.frac(1.0));
        let (right, _) = level_basis(fb.pos - fa.pos);
        (1..8)
            .map(|i| (self.frac(i as f64 / 8.0).pos - fa.pos).dot(right))
            .fold((0.0, 0.0), |(l, r), x| (f64::max(l, -x), f64::max(r, x)))
    }

    /// Struts from sockets in both walls up to the stringers, their heads at the fraction `t`
    /// of the run from each end, 45 degrees under the level.
    fn wall_struts(&self, t: f64, part: u64) -> Built {
        self.struts_to(t, GAUGE_HALF, TIE_UNDERSIDE - TIMBER - 0.05, part)
    }

    /// The same struts with their heads `x` to either side of the centre line and `y` above
    /// the rail plane.
    fn struts_to(&self, t: f64, x: f64, y: f64, part: u64) -> Built {
        let mut out = Built::new();
        let mut i = 0;
        for (t, toward) in [(t, -1.0f64), (1.0 - t, 1.0)] {
            let f = self.frac(t);
            let (_, up) = level_basis(f.tangent);
            let along = (f.tangent - up * f.tangent.dot(up)).normalize_or_zero();
            let dir = (along * toward - up).normalize();
            for side in [-1.0f64, 1.0] {
                let head = f.pos + f.right * (side * x) + f.up * y;
                i += 1;
                match anchor(self.rock, head + dir * 0.4, dir, STRUT_REACH) {
                    Some((_, foot)) => {
                        out.beams.push(beam(
                            head,
                            foot,
                            f.right,
                            STRUT,
                            STRUT,
                            (self.key, 0, part + i),
                        ));
                        out.feet.push(foot);
                    }
                    None => out.sound = false,
                }
            }
        }
        out
    }

    /// One bay of the braced frames (3B) on both sides: the bottom chord, the top chord over
    /// the inner bays, the leaning end post in the first and last bay, a diagonal rising
    /// toward the middle in the others.
    fn truss_bay(&self, k: u64, n: u64) -> Built {
        let mut out = Built::new();
        let (f0, f1) = (self.at(k), self.at(k + 1));
        let lo = TIE_UNDERSIDE - TIMBER - CHORD * 0.5;
        for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
            let i = i as u64 * 10;
            let at = |f: &Frame, y: f64| f.pos + f.right * (side * TRUSS_X) + f.up * y;
            let (mut a, mut b) = (at(&f0, lo), at(&f1, lo));
            if k == 0 {
                a -= f0.tangent * BEARING;
                out.add(self.bearing(
                    false,
                    BEARING - 0.6,
                    side * TRUSS_X,
                    lo - CHORD * 0.5,
                    94 + i,
                ));
            }
            if k + 1 == n {
                b += f1.tangent * BEARING;
                out.add(self.bearing(
                    true,
                    BEARING - 0.6,
                    side * TRUSS_X,
                    lo - CHORD * 0.5,
                    96 + i,
                ));
            }
            out.beams
                .push(beam(a, b, f0.up, CHORD, CHORD, (self.key, k, 50 + i)));
            let (a_lo, b_lo) = (at(&f0, lo + CHORD * 0.5), at(&f1, lo + CHORD * 0.5));
            let (a_hi, b_hi) = (at(&f0, TRUSS_TOP), at(&f1, TRUSS_TOP));
            if n < 3 {
                continue;
            }
            let diagonal = if k == 0 {
                Some((a_lo, b_hi, TIMBER))
            } else if k + 1 == n {
                Some((a_hi, b_lo, TIMBER))
            } else {
                out.beams
                    .push(beam(a_hi, b_hi, f0.up, CHORD, CHORD, (self.key, k, 51 + i)));
                if 2 * k + 1 == n {
                    None
                } else if 2 * k + 1 < n {
                    Some((a_lo, b_hi, BRACE_W))
                } else {
                    Some((a_hi, b_lo, BRACE_W))
                }
            };
            if let Some((p, q, w)) = diagonal {
                out.beams
                    .push(beam(p, q, f0.right, w, w, (self.key, k, 52 + i)));
            }
        }
        out
    }

    /// On the column of rock under the middle of the run: blocking under each rail (4A), or a
    /// timber cap along the track with struts fanning out of the column's sides (4B).
    fn pier(&self, squared: bool) -> Built {
        let mut out = Built::new();
        let f = self.frac(0.5);
        let (right, up) = level_basis(f.tangent);
        let along = (f.tangent - up * f.tangent.dot(up)).normalize_or_zero();
        if !squared {
            let mut k = 0;
            for dz in [-1.0f64, 1.0] {
                let fz = (self.eval)((self.s0 + self.s1) * 0.5 + dz);
                for side in [-1.0f64, 1.0] {
                    k += 1;
                    let x = side * GAUGE_HALF;
                    match footing(self.rock, &fz, x).filter(|(g, _)| *g > -4.0) {
                        Some((_, deep)) => {
                            out.beams
                                .extend(crib(&fz, x, deep + 0.3, (self.key, 70 + k)));
                            out.feet.push(fz.pos + right * x + up * deep);
                        }
                        None => out.sound = false,
                    }
                }
            }
            return out;
        }
        // The cap: a timber along the track under each stringer, on the column's top.
        let half = 1.5;
        let y = TIE_UNDERSIDE - TIMBER - TIMBER * 0.5;
        for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
            let c = f.pos + f.right * (side * GAUGE_HALF) + f.up * y;
            out.beams.push(beam(
                c - f.tangent * (half + 0.3),
                c + f.tangent * (half + 0.3),
                f.up,
                TIMBER,
                TIMBER,
                (self.key, 0, 70 + i as u64),
            ));
            out.feet.push(c - f.up * (TIMBER * 0.5 + 0.9));
            // Struts from the column's faces up to the stringers either way.
            for (j, toward) in [-1.0f64, 1.0].into_iter().enumerate() {
                let head = c + along * (toward * 5.0) + f.up * (TIMBER * 0.45);
                let dir = (-along * toward - up * 0.75).normalize();
                match anchor(self.rock, head + dir * 0.4, dir, STRUT_REACH) {
                    Some((_, foot)) => {
                        out.beams.push(beam(
                            head,
                            foot,
                            f.right,
                            STRUT,
                            STRUT,
                            (self.key, 0, 74 + (i * 2 + j) as u64),
                        ));
                        out.feet.push(foot);
                    }
                    None => out.sound = false,
                }
            }
        }
        out
    }
}

/// Where a ledge's kerb lies at `f`: on the shelf, [`KERB_IN`] inside its edge on the side
/// where the ground drops away (the shelf's surface there). `None` where no edge is found
/// within 4.5 m of the centre line.
pub fn kerb_point(f: &Frame, rock: &dyn Rock) -> Option<DVec3> {
    let (right, up) = level_basis(f.tangent);
    for side in [1.0f64, -1.0] {
        let mut last: Option<(f64, f64)> = None;
        let mut x = 1.3;
        while x <= 4.5 {
            // No ground at all under a point is rock over it (the tunnel's own wall).
            let Some(g) = ground(rock, f, side * x) else {
                break;
            };
            // Rock at the ray's own start is not a shelf: a nub of the wall or of the rough
            // face where the hollow opens (it gave a kerb in the air beside the nub).
            if g > 0.3 {
                break;
            }
            if g < -2.0 {
                let (x_in, g_in) = last?;
                let x_k = (x_in - KERB_IN).max(1.3);
                // The shelf under the kerb itself, where it is found.
                let g_k = ground(rock, f, side * x_k)
                    .filter(|g| (-2.0..=0.3).contains(g))
                    .unwrap_or(g_in);
                return Some(f.pos + right * (side * x_k) + up * g_k);
            }
            last = Some((x, g));
            x += 0.2;
        }
    }
    None
}

/// At a ledge's frame: a short stake holding the kerb (1B), or a post from the shelf up to the
/// rock overhead (1D).
fn ledge_post(f: &Frame, rock: &dyn Rock, key: (u64, u64), to_roof: bool) -> Built {
    let mut out = Built::new();
    let (right, up) = level_basis(f.tangent);
    // No edge here (the shelf's ends, where the hollow beside it has not opened): nothing.
    let Some(base) = kerb_point(f, rock) else {
        return out;
    };
    // No rock under the kerb after all: no shelf here.
    let Some((_, foot)) = anchor(rock, base + up * 0.4, -up, 3.0) else {
        return out;
    };
    out.feet.push(foot);
    if !to_roof {
        out.beams.push(beam(
            base + up * 0.5,
            foot,
            right,
            CRIB_TIMBER,
            CRIB_TIMBER,
            (key.0, key.1, 41),
        ));
        return out;
    }
    match anchor(rock, base + up * 0.6, up, STRUT_REACH) {
        Some((_, top)) => {
            out.beams
                .push(beam(top, foot, right, TIMBER, TIMBER, (key.0, key.1, 42)));
            out.feet.push(top);
        }
        // No rock overhead within reach: the kerb's stake stands in for the post.
        None => out.beams.push(beam(
            base + up * 0.5,
            foot,
            right,
            CRIB_TIMBER,
            CRIB_TIMBER,
            (key.0, key.1, 41),
        )),
    }
    out
}

/// The side the wall is on at `f` (−1 left, +1 right) and how far it is from the centre line
/// at the arm's height, if one is within [`WALL_REACH`].
pub fn wall_side(f: &Frame, rock: &dyn Rock) -> Option<(f64, f64)> {
    let from = f.pos + f.up * (TIE_UNDERSIDE - TIMBER * 0.5);
    // The rock already stands under the centre line at the arm's height (a half shelf, whose
    // floor rises and falls by a lattice cell): the wall's face is then met from the open
    // side, looking in from where the arm's far end would be, and lies short of the centre
    // line (a negative distance).
    let mut start = 0.0;
    if rock.solid(from) {
        let inward = [-1.0f64, 1.0]
            .into_iter()
            .filter_map(|side| {
                let dir = f.right * side;
                let outer = from - dir * CAP_HALF;
                anchor(rock, outer, dir, CAP_HALF + 1.0)
                    .map(|(hit, _)| (side, (hit - from).dot(dir)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if inward.is_some() {
            return inward;
        }
        // Only a knob under the rails, too thin to hold an arm: the wall is looked for from
        // beside it.
        start = CAP_HALF;
    }
    [-1.0f64, 1.0]
        .into_iter()
        .filter_map(|side| {
            let dir = f.right * side;
            anchor(rock, from + dir * start, dir, WALL_REACH - start)
                .map(|(hit, _)| (side, (hit - from).dot(dir)))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// A wall bracket at `f`: an arm from a socket in the wall out under the ties to the far
/// cap end, and a strut from under its outer part down to the wall.
fn bracket(f: &Frame, rock: &dyn Rock, key: (u64, u64)) -> Built {
    let mut out = Built::new();
    let c = f.pos + f.up * (TIE_UNDERSIDE - TIMBER * 0.5);
    let Some((side, dist)) = wall_side(f, rock) else {
        // No wall face either way: sound only where the rock itself is under the whole cap.
        out.sound = [-CAP_HALF, 0.0, CAP_HALF]
            .into_iter()
            .all(|x| rock.solid(c + f.right * x));
        out.beams.push(cap(f, CAP_HALF, (key.0, key.1, 1)));
        return out;
    };
    let socket = sink(rock, c + f.right * (side * dist), f.right * side);
    out.beams.push(beam(
        socket,
        c - f.right * (side * CAP_HALF),
        f.up,
        TIMBER,
        TIMBER,
        (key.0, key.1, 1),
    ));
    out.feet.push(socket);
    let (right, up) = level_basis(f.tangent);
    let a = BRACKET_STRUT_DEG.to_radians();
    let dir = (right * (side * a.cos()) - up * a.sin()).normalize();
    let head = c - f.right * (side * (POST_X - 0.15)) - f.up * (TIMBER * 0.45);
    // Rock already under the arm's outer part (a half shelf's floor risen): no strut.
    if rock.solid(head + dir * 0.4) {
        return out;
    }
    match anchor(rock, head + dir * 0.4, dir, STRUT_REACH) {
        Some((_, foot)) => {
            out.beams
                .push(beam(head, foot, f.tangent, STRUT, STRUT, (key.0, key.1, 3)));
            out.feet.push(foot);
        }
        None => out.sound = false,
    }
    out
}

/// The plank deck of a timber shelf between two frames: planks along the track from the wall
/// out to the arms' ends, lying on the arms.
fn deck(f0: &Frame, f1: &Frame, rock: &dyn Rock, key: (u64, u64)) -> Built {
    let mut out = Built::new();
    let (Some((side, d0)), Some((_, d1))) = (wall_side(f0, rock), wall_side(f1, rock)) else {
        out.sound = false;
        return out;
    };
    let (w, t) = (0.28, 0.06);
    let width = d0.min(d1) + CAP_HALF;
    let n = (width / (w + 0.02)).floor().max(1.0) as u64;
    for i in 0..n {
        // From the open end in toward the wall.
        let x = -side * (CAP_HALF - w * 0.5 - i as f64 * (w + 0.02));
        let y = TIE_UNDERSIDE + t * 0.5;
        out.beams.push(beam(
            f0.pos + f0.right * x + f0.up * y,
            f1.pos + f1.right * x + f1.up * y,
            f0.up,
            w,
            t,
            (key.0, key.1, 100 + i),
        ));
    }
    out
}

/// A corner shelf's frame at `f` (1F): an arm from a socket in the wall out past the track,
/// one long strut from the wall below, past the arm's end, up into the roof, and a short
/// brace from under the arm down to the strut.
fn corner(f: &Frame, rock: &dyn Rock, key: (u64, u64)) -> Built {
    let mut out = Built::new();
    let Some((side, dist)) = wall_side(f, rock) else {
        out.sound = false;
        out.beams.push(cap(f, CAP_HALF, (key.0, key.1, 1)));
        return out;
    };
    let c = f.pos + f.up * (TIE_UNDERSIDE - TIMBER * 0.5);
    let socket = sink(rock, c + f.right * (side * dist), f.right * side);
    out.beams.push(beam(
        socket,
        c - f.right * (side * (CORNER_STRUT_X + CORNER_ARM_PAST)),
        f.up,
        TIMBER,
        TIMBER,
        (key.0, key.1, 1),
    ));
    out.feet.push(socket);
    // The long strut lies against the arm's face (a lapped joint), leaning away from the wall
    // as it rises.
    let (right, up) = level_basis(f.tangent);
    let a = CORNER_STRUT_DEG.to_radians();
    let rise = (-right * (side * a.sin()) + up * a.cos()).normalize();
    let cross = c - f.right * (side * CORNER_STRUT_X) + f.tangent * TIMBER;
    // An end that starts in the rock (the floor close under the arm at a mouth) is held there.
    let end = |from: DVec3, dir: DVec3, reach: f64| {
        if rock.solid(from) {
            Some(from)
        } else {
            anchor(rock, from, dir, reach).map(|(_, foot)| foot)
        }
    };
    match (
        end(cross + rise * 0.5, rise, CORNER_ROOF / a.cos()),
        end(cross - rise * 0.5, -rise, STRUT_REACH),
    ) {
        (Some(top), Some(bottom)) => {
            out.beams.push(beam(
                top,
                bottom,
                f.tangent,
                TIMBER,
                TIMBER,
                (key.0, key.1, 3),
            ));
            out.feet.extend([top, bottom]);
        }
        _ => out.sound = false,
    }
    // The short brace, from under the arm near the wall down to the strut.
    let from = c + f.right * (side * (dist * 0.55)) - f.up * (TIMBER * 0.4) + f.tangent * TIMBER;
    let to = cross - rise * (dist * 0.55 + CORNER_STRUT_X) * 0.62;
    out.beams.push(beam(
        from,
        to,
        f.tangent,
        CRIB_TIMBER,
        CRIB_TIMBER,
        (key.0, key.1, 5),
    ));
    out
}

impl Stack {
    /// The highest level the tower reaches: the track along its top, or the top arms.
    fn top(&self) -> u8 {
        if self.over {
            STACK_LEVELS
        } else {
            STACK_LEVELS - 1
        }
    }

    /// A leg's centre line at level `j`, out from the tower's: the legs lean by `lean`.
    fn leg_out(&self, lean: f64, j: u8) -> f64 {
        POST_X + lean * (self.level_y(self.top()) - self.level_y(j))
    }

    /// A side track's centre line at level `j`, out from the tower's: as far outside the leg
    /// at its own level as [`STACK_OUT`] is outside a plumb post, so a lower track lies
    /// further out than a higher one once the legs lean.
    fn track_out(&self, lean: f64, j: u8) -> f64 {
        self.leg_out(lean, j) + STACK_OUT - POST_X
    }

    /// The tower's centre line, to the right of the ridden track's.
    fn tower_x(&self, lean: f64) -> f64 {
        if self.level >= STACK_LEVELS {
            0.0
        } else {
            self.side as f64 * self.track_out(lean, self.level)
        }
    }

    /// Level `j`'s rail plane over the ridden one (level [`STACK_LEVELS`]: the track along
    /// the tower's top).
    fn level_y(&self, j: u8) -> f64 {
        (j as f64 - self.level as f64) * self.gap()
    }

    /// Rail to rail from one level to the next, metres.
    pub fn gap(&self) -> f64 {
        self.gap_dm as f64 * 0.1
    }

    /// The tracks: each one's height over the ridden rail plane, its centre line's offset to
    /// the right of the ridden one, and whether it is the ridden one.
    fn tracks(&self, lean: f64) -> Vec<(f64, f64, bool)> {
        let (s, tx) = (self.side as f64, self.tower_x(lean));
        let mut out = Vec::new();
        for j in 0..STACK_LEVELS {
            let x = self.track_out(lean, j);
            out.push((self.level_y(j), tx - s * x, j == self.level));
            if self.both {
                out.push((self.level_y(j), tx + s * x, false));
            }
        }
        if self.over {
            out.push((self.level_y(STACK_LEVELS), tx, self.level == STACK_LEVELS));
        }
        out
    }
}

/// A frame moved `x` to the level right and `y` up the plumb line.
fn moved(f: &Frame, x: f64, y: f64) -> Frame {
    let (right, up) = level_basis(f.tangent);
    let mut g = *f;
    g.pos += right * x + up * y;
    g
}

/// One frame of a stacked trestle: the tower (a trestle in storeys of half a level, standing
/// on the floor beside the tracks, its legs leaning by `lean`; with a track along its top it
/// rises one level more and carries a cap), and at each level an arm across it out under each
/// track with a strut from the tower's leg up to the arm's outer part.
fn stacked(f: &Frame, rock: &dyn Rock, key: (u64, u64), st: Stack, lean: f64) -> Built {
    let s = st.side as f64;
    let tx = st.tower_x(lean);
    let tf = moved(f, tx, st.level_y(st.top()));
    // Toward the hall's ends its roof comes down and the tower's top would be in the rock: a
    // trestle under the ridden track there, the other tracks run into the wall.
    let in_rock = [-1.0f64, 1.0]
        .iter()
        .any(|d| rock.solid(tf.pos + tf.right * (d * POST_X) + tf.up * (TIE_UNDERSIDE - TIMBER)));
    let mut out = if in_rock {
        Built {
            sound: false,
            ..Built::new()
        }
    } else {
        trestle(&tf, rock, key, st.gap() * 0.5, st.over, Some(lean))
    };
    if !out.sound {
        return trestle(f, rock, key, STOREY, true, None);
    }
    let (right, up) = level_basis(f.tangent);
    for j in 0..STACK_LEVELS {
        let (leg, track) = (st.leg_out(lean, j), st.track_out(lean, j));
        let far = if st.both {
            track + CAP_HALF
        } else {
            leg + TIMBER * 0.5
        };
        let c = f.pos + right * tx + up * (st.level_y(j) + TIE_UNDERSIDE - TIMBER * 0.5);
        out.beams.push(beam(
            c - right * (s * (track + CAP_HALF)),
            c + right * (s * far),
            up,
            TIMBER,
            TIMBER,
            (key.0, key.1, 400 + j as u64),
        ));
        // A strut each way the arm reaches a track, from lower down the leg.
        let dirs: &[f64] = if st.both { &[-1.0, 1.0] } else { &[-1.0] };
        for (i, d) in dirs.iter().enumerate() {
            let post = c + right * (s * d * (leg + lean * STACK_STRUT_DROP));
            let head = c + right * (s * d * (track + GAUGE_HALF)) - up * (TIMBER * 0.45);
            out.beams.push(beam(
                post - up * STACK_STRUT_DROP,
                head,
                f.tangent,
                STRUT,
                STRUT,
                (key.0, key.1, 410 + j as u64 * 2 + i as u64),
            ));
        }
    }
    out
}

/// What a stacked trestle carries from one frame to the next: a girt along each of the
/// tower's leg lines at every level, and every track but the ridden one (stringers, ties,
/// rails), laid to be looked at.
fn stacked_bay(f0: &Frame, f1: &Frame, key: (u64, u64), st: Stack, lean: f64) -> Vec<Beam> {
    let s = st.side as f64;
    let tx = st.tower_x(lean);
    let mut out = Vec::new();
    let (_, up) = level_basis(f0.tangent);
    for j in 0..STACK_LEVELS {
        for (i, d) in [-1.0f64, 1.0].into_iter().enumerate() {
            let x = tx + s * d * (st.leg_out(lean, j) + lean * (TIMBER + 0.25));
            let y = st.level_y(j) + TIE_UNDERSIDE - TIMBER - 0.25;
            out.push(beam(
                moved(f0, x, y).pos,
                moved(f1, x, y).pos,
                up,
                CRIB_TIMBER,
                CRIB_TIMBER,
                (key.0, key.1, 430 + j as u64 * 2 + i as u64),
            ));
        }
    }
    for (t, (dy, x, ridden)) in st.tracks(lean).into_iter().enumerate() {
        if ridden {
            continue;
        }
        let t = t as u64;
        let (g0, g1) = (moved(f0, x, dy), moved(f1, x, dy));
        out.extend(crate::timber::stringers(&g0, &g1, (key.0, key.1 * 16 + t)));
        let len = g0.pos.distance(g1.pos);
        let n = (len / 0.6).round().max(1.0) as u64;
        for i in 0..n {
            let p = g0.pos.lerp(g1.pos, (i as f64 + 0.5) / n as f64);
            let c = p + g0.up * (TIE_UNDERSIDE + TIE_THICKNESS * 0.5);
            out.push(beam(
                c - g0.right * 0.65,
                c + g0.right * 0.65,
                g0.up,
                0.2,
                TIE_THICKNESS,
                (key.0, key.1 * 64 + i, 450 + t),
            ));
        }
        for r in [-1.0f64, 1.0] {
            let at = |g: &Frame| g.pos + g.right * (r * GAUGE_HALF) - g.up * (RAIL_HEIGHT * 0.5);
            out.push(beam(
                at(&g0),
                at(&g1),
                g0.up,
                0.07,
                RAIL_HEIGHT,
                (key.0, key.1 * 16 + t, crate::timber::STEEL_KEY),
            ));
        }
    }
    out
}

/// One frame of a trestle, every trestle (user, 2026-12-20: "stacked/lean/regular trestles all
/// are grouped into one formula"): the cap (when `with_cap`), two legs down into the ground,
/// a sill at their feet, a girt across at every storey of `storey` and an X brace in each.
/// The legs lean outward by `lean` metres per metre down; `None` takes the lean from the floor
/// under this frame ([`lean_for`]), so the legs draw in toward a hollow's ends. A floor past
/// [`TRESTLE_MAX`] is out of a trestle's reach: not sound.
fn trestle(
    f: &Frame,
    rock: &dyn Rock,
    key: (u64, u64),
    storey: f64,
    with_cap: bool,
    lean: Option<f64>,
) -> Built {
    let mut out = Built::new();
    if with_cap {
        out.beams.push(cap(f, CAP_HALF, (key.0, key.1, 1)));
    }
    let (right, up) = level_basis(f.tangent);
    let cap_bottom = TIE_UNDERSIDE - TIMBER;
    let height = footing(rock, f, 0.0).map(|(g, _)| -g);
    if height.is_some_and(|h| h > TRESTLE_MAX + TRESTLE_SLACK) {
        out.sound = false;
    }
    let lean = lean.unwrap_or_else(|| lean_for(height.unwrap_or(0.0)));
    // Each leg: its top under the cap, its line, how far down it meets the ground.
    let mut legs = [(DVec3::ZERO, DVec3::ZERO, 0.0); 2];
    let tops = [-1.0f64, 1.0].map(|side| f.pos + f.right * (side * POST_X) + f.up * cap_bottom);
    if tops.iter().any(|&t| rock.solid(t)) {
        // Rock comes up to the cap on a side (a knob at a hollow's end): the cap lies on it
        // there, and a plumb post alone stands under its other end.
        for (i, &top) in tops.iter().enumerate() {
            if rock.solid(top) {
                continue;
            }
            match anchor(rock, top - up * 0.1, -up, FLOOR_REACH) {
                Some((_, foot)) => {
                    out.beams.push(beam(
                        top + f.up * (TIMBER * 0.3),
                        foot,
                        right,
                        TIMBER,
                        TIMBER,
                        (key.0, key.1, 3 + i as u64),
                    ));
                    out.feet.push(foot);
                }
                None => out.sound = false,
            }
        }
        return out;
    }
    for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
        let top = tops[i];
        let dir = (right * (side * lean) - up).normalize();
        let Some((hit, foot)) = anchor(rock, top + dir * 0.1, dir, FLOOR_REACH) else {
            out.sound = false;
            return out;
        };
        out.beams.push(beam(
            top + f.up * (TIMBER * 0.3),
            foot,
            right,
            TIMBER,
            TIMBER,
            (key.0, key.1, 3 + i as u64),
        ));
        out.feet.push(foot);
        legs[i] = (top, dir, (top - hit).dot(up));
    }
    // The point of leg `i` at the depth `d` under the cap's underside.
    let on_leg = |i: usize, d: f64| legs[i].0 + legs[i].1 * (d / -legs[i].1.dot(up));
    let across = |d: f64, part: u64| {
        beam(
            on_leg(0, d) - right * TIMBER,
            on_leg(1, d) + right * TIMBER,
            up,
            TIMBER,
            TIMBER * 0.8,
            (key.0, key.1, part),
        )
    };
    // The sill, on the ground of the lower foot.
    let (deep, deepest) = (legs[0].2.min(legs[1].2), legs[0].2.max(legs[1].2));
    out.beams.push(across(deepest - TIMBER * 0.5, 5));
    // Storeys down from the cap; the bottom storey takes what is left.
    let mut levels = vec![0.0];
    while levels.last().unwrap() + storey < deep - STOREY_MIN {
        let d = levels.last().unwrap() + storey;
        out.beams.push(across(d, 200 + levels.len() as u64));
        levels.push(d);
    }
    levels.push(deep);
    for (s, w) in levels.windows(2).enumerate() {
        let (d_hi, d_lo) = (w[0] + 0.3, w[1] - 0.3);
        if d_lo - d_hi < 0.8 {
            continue;
        }
        for (i, dir) in [-1.0f64, 1.0].into_iter().enumerate() {
            let (a, b) = if dir < 0.0 { (0, 1) } else { (1, 0) };
            out.beams.push(beam(
                on_leg(a, d_hi) - right * (0.05 * dir) + f.tangent * (0.18 * dir),
                on_leg(b, d_lo) + right * (0.05 * dir) + f.tangent * (0.18 * dir),
                f.tangent,
                BRACE_W,
                BRACE_H,
                (key.0, key.1, 300 + (s * 2 + i) as u64),
            ));
        }
    }
    out
}

/// A trestle's two leg lines at the frame `f`, as [`trestle`] stands them with the lean taken
/// from the floor: each leg's top, its direction, and how far under the cap it meets ground.
fn trestle_legs(f: &Frame, rock: &dyn Rock) -> Option<[(DVec3, DVec3, f64); 2]> {
    let (right, up) = level_basis(f.tangent);
    let lean = lean_for(footing(rock, f, 0.0).map_or(0.0, |(g, _)| -g));
    let mut legs = [(DVec3::ZERO, DVec3::ZERO, 0.0); 2];
    for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
        let top = f.pos + f.right * (side * POST_X) + f.up * (TIE_UNDERSIDE - TIMBER);
        let dir = (right * (side * lean) - up).normalize();
        let (hit, _) = anchor(rock, top + dir * 0.1, dir, FLOOR_REACH)?;
        legs[i] = (top, dir, (top - hit).dot(up));
    }
    Some(legs)
}

/// What ties one trestle frame to the next along the track: on each leg line a girt at every
/// storey both frames have, and a sway brace across each storey, leaning the other way in
/// every other bay so that they zigzag along the trestle.
fn trestle_bay(f0: &Frame, f1: &Frame, rock: &dyn Rock, key: (u64, u64)) -> Vec<Beam> {
    let mut out = Vec::new();
    let (Some(l0), Some(l1)) = (trestle_legs(f0, rock), trestle_legs(f1, rock)) else {
        return out;
    };
    let (right, up) = level_basis(f0.tangent);
    let at =
        |l: &[(DVec3, DVec3, f64); 2], i: usize, d: f64| l[i].0 + l[i].1 * (d / -l[i].1.dot(up));
    for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
        // Outside the legs, clear of the frames' own timbers.
        let off = right * (side * (TIMBER * 0.5 + BRACE_H * 0.5));
        let deep = l0[i].2.min(l1[i].2).min(l0[1 - i].2).min(l1[1 - i].2);
        let mut levels = vec![0.0];
        while levels.last().unwrap() + STOREY < deep - STOREY_MIN {
            let d = levels.last().unwrap() + STOREY;
            out.push(beam(
                at(&l0, i, d) + off,
                at(&l1, i, d) + off,
                up,
                BRACE_H,
                BRACE_W,
                (key.0, key.1, 600 + (levels.len() * 2 + i) as u64),
            ));
            levels.push(d);
        }
        levels.push(deep);
        for (s, w) in levels.windows(2).enumerate() {
            let (d_hi, d_lo) = (w[0] + 0.3, w[1] - 0.3);
            if d_lo - d_hi < 0.8 {
                continue;
            }
            let (a, b) = if (key.1 + s as u64).is_multiple_of(2) {
                (at(&l0, i, d_hi), at(&l1, i, d_lo))
            } else {
                (at(&l0, i, d_lo), at(&l1, i, d_hi))
            };
            out.push(beam(
                a + off * 1.9,
                b + off * 1.9,
                right,
                BRACE_W,
                BRACE_H,
                (key.0, key.1, 650 + (s * 2 + i) as u64),
            ));
        }
    }
    out
}

/// A crib of stacked blocking under the rail at the lateral offset `x_rail`, from the
/// stringer's underside down to the ground at `ground` (metres along the level up from the
/// rail plane) and a little past: level courses of [`CRIB_TIMBER`] stock, alternating along
/// and across the track, as the game's cribs.
pub fn crib(f: &Frame, x_rail: f64, ground: f64, key: (u64, u64)) -> Vec<Beam> {
    blocking(f, x_rail, TIE_UNDERSIDE - TIMBER, ground, key)
}

/// The same stack with its top `y_top` over the rail plane.
pub fn blocking(f: &Frame, x_rail: f64, y_top: f64, ground: f64, key: (u64, u64)) -> Vec<Beam> {
    let (right, up) = level_basis(f.tangent);
    let along = (f.tangent - up * f.tangent.dot(up)).normalize_or_zero();
    let top = (f.right * x_rail + f.up * y_top).dot(up);
    let foot = f.pos + right * (f.right * x_rail).dot(right);
    let layers = (((top - ground + 0.3) / CRIB_TIMBER).ceil() as usize).max(1);
    let mut out = Vec::new();
    for layer in 0..layers {
        let centre = foot + up * (top - CRIB_TIMBER * (layer as f64 + 0.5));
        let (run, across) = if layer % 2 == 0 {
            (along, right)
        } else {
            (right, along)
        };
        for side in [-1.0f64, 1.0] {
            let c = centre + across * (side * 0.32);
            out.push(beam(
                c - run * 0.6,
                c + run * 0.6,
                up,
                CRIB_TIMBER,
                CRIB_TIMBER,
                (key.0, key.1, 20 + layer as u64),
            ));
        }
    }
    out
}

/// The lowest point of a beam's clearance from the cart's space at the frame `f`: negative
/// when the beam passes through the box the cart, its rider and the ties above the stringers
/// take up (`density::ENVELOPE_HALF_WIDTH` either side, from the ties' top to
/// `density::ENVELOPE_ABOVE`), `len` metres along the track either way.
pub fn clearance(b: &Beam, f: &Frame, len: f64) -> f64 {
    use crate::density::{ENVELOPE_ABOVE, ENVELOPE_HALF_WIDTH};
    // The beam's half extents across the track, up and along it.
    let dir = (b.b - b.a).normalize_or_zero();
    let u = (b.up - dir * b.up.dot(dir)).normalize_or_zero();
    let v = dir.cross(u);
    let ext = |n: DVec3| 0.5 * (b.h * u.dot(n).abs() + b.w * v.dot(n).abs());
    let (ex, ey, ez) = (ext(f.right), ext(f.up), ext(f.tangent));
    let steps = (b.len() / 0.1).ceil().max(1.0) as usize;
    let mut worst = f64::INFINITY;
    for i in 0..=steps {
        let rel = b.a.lerp(b.b, i as f64 / steps as f64) - f.pos;
        let (x, y, z) = (rel.dot(f.right), rel.dot(f.up), rel.dot(f.tangent));
        let d = (x.abs() - ex - ENVELOPE_HALF_WIDTH)
            .max(-0.1 - (y + ey))
            .max(y - ey - ENVELOPE_ABOVE)
            .max(z.abs() - ez - len);
        worst = worst.min(d);
    }
    worst
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::density::DensityParams;
    use crate::track::{PlanParams, Planner, Track};
    use crate::yard;

    /// Every support of the catalogue, built on its station of the yard from the rock alone:
    /// every member finds its rock, every foot is in it, nothing is in the cart's way. Checked
    /// in several rocks: the roughness of more than one seed, and more than one lap (a later
    /// lap lies lower and elsewhere, so its stations stand in other rock). One rock passed
    /// partly by luck of where the roughness fell (W1b: with the lap turned, a foot in thirty
    /// was in the air).
    #[test]
    fn every_support_stands_on_its_station() {
        // `YARD_FIRST=<n>` with this test run alone checks the lap begun at station n (the
        // lap is built once in a process, so the other tests must not run beside it);
        // `YARD_SEEDS` and `YARD_LAPS` widen the search; `YARD_REACHES=1` checks the ladder
        // of sizes in place of the yard.
        let var = |name: &str| {
            std::env::var(name)
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
        };
        if let Some(no) = var("YARD_FIRST") {
            yard::start_at_station(no);
        }
        if var("YARD_REACHES").is_some() {
            yard::use_reaches();
        }
        let (seeds, laps) = (
            var("YARD_SEEDS").unwrap_or(3),
            var("YARD_LAPS").unwrap_or(2),
        );
        let lap = yard::lap();
        let mut bad = Vec::new();
        for seed in 1..=seeds as u64 {
            let mut planner = Planner::new(seed, PlanParams::yard());
            let mut track = Track::new();
            planner.plan_to(&mut track, yard::LAP_START + lap.len * laps as f64 + 50.0);
            let field = DensityField::new_with_space(
                &track,
                seed,
                DensityParams::default(),
                planner.space().params,
            );
            for (lap_no, st) in (0..laps).flat_map(|l| lap.stations.iter().map(move |st| (l, st))) {
                let Some(kind) = st.kind() else {
                    continue;
                };
                let base = yard::LAP_START + lap.len * lap_no as f64;
                let (s0, s1) = (base + st.s0, base + st.s1);
                let eval = |s: f64| track.eval(s).unwrap();
                let run = Run {
                    kind,
                    s0,
                    s1,
                    eval: &eval,
                    rock: &field,
                    key: 1,
                };
                let built = run.all();
                let afloat = built
                    .feet
                    .iter()
                    .filter(|p| !field.solid_at(**p))
                    .inspect(|p| {
                        let r = **p - eval((s0 + s1) * 0.5).pos;
                        println!(
                            "   afloat at {:6.1} along, {:5.1} right, {:6.1} up",
                            r.dot(eval(s0).tangent),
                            r.dot(eval(s0).right),
                            r.y
                        );
                    })
                    .count();
                let mid = eval((s0 + s1) * 0.5);
                let tight = built
                    .beams
                    .iter()
                    .map(|b| clearance(b, &mid, (s1 - s0) * 0.5 + 10.0))
                    .fold(f64::INFINITY, f64::min);
                let longest = built.beams.iter().map(Beam::len).fold(0.0, f64::max);
                println!(
                    "seed {seed} lap {lap_no} {:28} {:4} beams, {:3} feet ({afloat} not in rock), sound {}, clearance {tight:5.2} m, longest {longest:5.1} m",
                    st.name,
                    built.beams.len(),
                    built.feet.len(),
                    built.sound
                );
                if !built.sound || afloat > 0 || tight < 0.03 {
                    bad.push((seed, lap_no, st.name));
                }
                if kind != Kind::LedgeBare {
                    assert!(!built.beams.is_empty(), "{}: nothing built", st.name);
                }
            }
        }
        assert!(bad.is_empty(), "not standing (seed, lap, station): {bad:?}");
    }
}
