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

// The new mine's rock asks it: the same on every machine (clippy.toml).
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

pub mod astride;

use glam::DVec3;

use crate::density::{level_basis, DensityField};
use crate::timber::{
    bent_feet_along, plumb_basis, Beam, BRACE_H, BRACE_W, CAP_HALF, CRIB_TIMBER, FOOT_SINK,
    GAUGE_HALF, POST_X, RAIL_HEIGHT, STRINGER_W, TIE_THICKNESS, TIE_UNDERSIDE, TIMBER,
};
use crate::track::Frame;

/// The cart's space on a track that no timber may be in: metres either side of the rails' middle
/// and over the rails, across the rail plane as the track is banked, from the ties' top up. Any
/// track's: the cart and its rider, and the chase camera's eye 2.8 m over the rails
/// (`camera.rs`), with a little to spare at the sides.
pub const WAY: (f64, f64) = (1.25, 3.3);
/// The same for the track a support holds: the clearance envelope its timber is built round (a
/// set's cap and a braced bridge's top are over it).
pub const WAY_OWN: (f64, f64) = (
    crate::density::ENVELOPE_HALF_WIDTH,
    crate::density::ENVELOPE_ABOVE,
);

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
    /// (Round `rock-support`, a rough try.) A trestle whose legs step aside for a track that
    /// runs under it: [`astride`].
    Astride,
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
    /// Whether a timber stands out of every cart's way, as far as the rock knows the tracks in
    /// it (for a support that steps aside for them).
    fn clear(&self, _timber: &Beam) -> bool {
        true
    }
    /// What more holds a track in it than the supports of every mine.
    fn holding(&self) -> Holding {
        Holding::default()
    }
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
pub(crate) fn anchor(rock: &dyn Rock, from: DVec3, dir: DVec3, max: f64) -> Option<(DVec3, DVec3)> {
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
/// Under a track steeper than this a trestle's storeys are level from end to end, each frame
/// reaching up through as many of them as it is tall; under a gentler one they are counted
/// down from the cap and so run along with the track.
pub const LEVEL_FROM_DEG: f64 = 12.0;
/// The highest level cross timber stays this far under the cap.
const UNDER_CAP: f64 = 0.7;
/// The trestle's lean (user, 2026-12-20): the floor depth under the rails up to which the
/// legs are plumb, and from there the lean rising evenly, as it would to [`BATTER`] metres
/// outward per metre down over a floor [`LEAN_FULL`] under (the rate the user saw drawn).
pub const BATTER: f64 = 0.2;
pub const LEAN_FROM: f64 = 8.0;
pub const LEAN_FULL: f64 = 20.0;
/// The deepest floor a trestle stands on, stacked or not (user, 2026-12-20: "16 or so m is a
/// good limit for trestles... including the stacked one"); its legs lean 0.13 there.
pub const TRESTLE_MAX: f64 = 16.0;
/// What more holds a track in the new mine, where another runs under it above all (the user,
/// 2026-12-27: D goes into the game). The other mines have none of it ([`Rock::holding`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Holding {
    /// No leg of a trestle is longer than a trestle may be tall.
    pub legs: bool,
    /// Where no other support stands, a frame astride the lower track ([`Kind::Astride`]), and
    /// a tower for two bridges to meet on.
    pub astride: bool,
    /// Lamps' posts bolted to the ends of a trestle's caps, where they are clear of the cart.
    pub lamps: bool,
}
impl Holding {
    /// The new mine's: all three. To compare, `MINECART_HOLD` names those that are to be
    /// (`legs,lamps`), or `none`, as it was until 27 December 2026.
    pub fn mine() -> Self {
        static SAID: std::sync::OnceLock<Holding> = std::sync::OnceLock::new();
        *SAID.get_or_init(|| {
            Self::said(&std::env::var("MINECART_HOLD").unwrap_or_default())
                .expect("MINECART_HOLD: legs,astride,lamps or none")
        })
    }
    fn said(words: &str) -> Option<Self> {
        let mut out = Self::default();
        match words {
            "none" => return Some(out),
            "" => return Self::said("legs,astride,lamps"),
            _ => {}
        }
        for word in words.split(',') {
            match word {
                "legs" => out.legs = true,
                "astride" => out.astride = true,
                "lamps" => out.lamps = true,
                _ => return None,
            }
        }
        Some(out)
    }
}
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
/// A bridge's beams lie lower for a track that dips more than this between its seats; what
/// lies on them is packed up from them about this often, out to this far from the middle
/// (inside a trestle's legs).
const DIP: f64 = 0.04;
const PACKED: f64 = 2.0;
const PACK_REACH: f64 = 1.0;
/// Stacks of blocks beside each other stand this far apart, and one carries beams whose
/// middles are this far from the first to the last.
const STACK_WIDE: f64 = 1.22;
const STACK_CARRIES: f64 = 1.1;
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
/// And their bearings are under them this far beyond the run's ends.
const SEAT_PAST: f64 = BEARING - 0.6;

/// What was built: the beams, the points that must lie in rock (every foot and socket), and
/// whether every member found the rock it needs.
#[derive(Clone, Debug, Default)]
pub struct Built {
    pub beams: Vec<Beam>,
    pub feet: Vec<DVec3>,
    pub sound: bool,
}

impl Built {
    pub(crate) fn new() -> Self {
        Self {
            beams: Vec::new(),
            feet: Vec::new(),
            sound: true,
        }
    }

    pub(crate) fn add(&mut self, other: Built) {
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

/// What a bridge's end lies on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// The rock beyond it, on blocking.
    Rock,
    /// The head of the support beside it ([`crate::chain`]).
    Head,
}

/// A beam on a support's head ends this far past the head's middle.
pub const HEAD_PAST: f64 = 0.35;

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

pub(crate) fn beam(a: DVec3, b: DVec3, up: DVec3, w: f64, h: f64, key: (u64, u64, u64)) -> Beam {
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
pub(crate) fn cap(f: &Frame, half: f64, key: (u64, u64, u64)) -> Beam {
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

/// The ground under the lateral offset `x` at `f`: its height on the plumb line from the rail
/// plane (negative: below). The ray starts half a metre over the rail plane.
pub fn ground(rock: &dyn Rock, f: &Frame, x: f64) -> Option<f64> {
    let (right, up) = plumb_basis(f.tangent);
    let base = f.pos + right * x;
    rock.hit(base + up * 0.5, -up, FLOOR_REACH)
        .map(|hit| (hit - base).dot(up))
}

/// The ground under the lateral offset `x` at `f` that holds a load: its height as
/// [`ground`] gives it, and the height of a point in the rock under it (blocking is stacked
/// down to there, so its lowest course lies in the rock as meshed).
fn footing(rock: &dyn Rock, f: &Frame, x: f64) -> Option<(f64, f64)> {
    footing_along(rock, f, plumb_basis(f.tangent), x)
}

/// The same measured along another `up` than the plumb line: square to the track, for the
/// stacks of blocking that lie flush under a beam.
fn footing_along(
    rock: &dyn Rock,
    f: &Frame,
    (right, up): (DVec3, DVec3),
    x: f64,
) -> Option<(f64, f64)> {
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

    pub(crate) fn at(&self, k: u64) -> Frame {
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

    pub(crate) fn frame_unspliced(&self, k: u64) -> Built {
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
                | Kind::Astride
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
                let mut stands = false;
                for _ in 0..25 {
                    let g = |x: f64| {
                        found(x)
                            - if x == 0.0 {
                                0.0
                            } else {
                                lower[(x > 0.0) as usize]
                            }
                    };
                    let Some(feet) = bent_feet_along(&f, DVec3::Y, &g) else {
                        stands = true;
                        break;
                    };
                    let afloat: Vec<usize> =
                        (0..2).filter(|i| !self.rock.solid(feet[*i])).collect();
                    if afloat.is_empty() {
                        stands = true;
                        break;
                    }
                    for i in afloat {
                        lower[i] += 0.2;
                    }
                }
                // (A foot that missed the lip the other found went down to the bottom of a hall
                // once, 71 m.)
                if stands && self.rock.holding().legs {
                    let g = |x: f64| found(x);
                    let feet = bent_feet_along(&f, DVec3::Y, &g).into_iter().flatten();
                    let most = 2.0 * LOW_FLOOR + 1.0;
                    stands = feet.into_iter().all(|p| f.pos.y - p.y <= most);
                }
                // (A foot still in the air stands beside a lip: the kind's own frame, below.)
                if stands {
                    let g = |x: f64| {
                        found(x)
                            - if x == 0.0 {
                                0.0
                            } else {
                                lower[(x > 0.0) as usize]
                            }
                    };
                    let mut out = Built::new();
                    let (beams, _) = crate::timber::bent_along(&f, DVec3::Y, &g, key);
                    if beams.is_empty() {
                        out.beams.push(cap(&f, CAP_HALF, (self.key, k, 1)));
                    } else {
                        out.feet
                            .extend(bent_feet_along(&f, DVec3::Y, &g).into_iter().flatten());
                        out.beams = beams;
                    }
                    return out;
                }
            }
        }
        match self.kind {
            Kind::LedgeBare => Built::new(),
            Kind::LedgeKerb => ledge_post(&f, self.rock, key, false),
            Kind::LedgePosts => ledge_post(&f, self.rock, key, true),
            Kind::HalfShelf | Kind::Bracket => bracket(&f, self.rock, key),
            Kind::TimberShelf => bracket_under(&f, self.rock, key, DECK_DROP, CAP_HALF),
            Kind::CornerShelf => corner(&f, self.rock, key),
            Kind::Trestle => trestle(
                &f,
                self.rock,
                key,
                self.storeys(),
                true,
                None,
                &Stand::plain(),
            ),
            Kind::Astride => astride::frame(&f, self.rock, key),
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
                // A floor beam out to the frames; between the ends a post up each side, where the
                // bridge has beams along the top for them to carry (`truss_bay`: three bays).
                out.beams
                    .push(cap(&f, TRUSS_X + CHORD * 0.5 + 0.1, (self.key, k, 1)));
                if n > 2 && k > 0 && k < n {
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
        let mut out = self.bay_unspliced(k, [End::Rock; 2]);
        out.beams = spliced(out.beams);
        out
    }

    /// [`Self::bay`] of a bridge whose two ends lie on what `ends` says.
    pub(crate) fn bay_between(&self, k: u64, ends: [End; 2]) -> Built {
        let mut out = self.bay_unspliced(k, ends);
        out.beams = spliced(out.beams);
        out
    }

    pub(crate) fn bay_unspliced(&self, k: u64, ends: [End; 2]) -> Built {
        let n = self.pitch().1;
        let (f0, f1) = (self.at(k), self.at(k + 1));
        let mut out = Built::new();
        match self.kind {
            Kind::LedgeKerb | Kind::LedgePosts => {
                // The kerb: one timber along the shelf's edge, lying on the ground.
                if let (Some(a), Some(b)) = (kerb_point(&f0, self.rock), kerb_point(&f1, self.rock))
                {
                    let up = DVec3::Y;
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
            Kind::TimberShelf => out.add(self.deck(k)),
            Kind::Beams if k == 0 => {
                let (left, right) = self.bows();
                // A rail is over its own beam still while the track is this near the line
                // from seat to seat: a beam under each rail.
                let bend = left.max(right) >= 0.5 * LONG_BEAM.0 - 0.05;
                // The beams are straight and the track may dip between the seats: they lie as
                // much lower. (On a support's head they have a cap of their own, at its height.)
                let dip = self.dip();
                let drop = if dip > DIP && ends == [End::Rock; 2] {
                    dip
                } else {
                    0.0
                };
                if drop > 0.0 {
                    let reach = if bend { (left, right) } else { (0.0, 0.0) };
                    out.beams.extend(self.packing(drop, reach));
                }
                if !bend {
                    out.add(self.long_beams((0.0, 1.0), GAUGE_HALF, LONG_BEAM, drop, 50, ends));
                } else {
                    // On a bend the track leaves that line and the beams are straight: a
                    // deck of them, laid as chords are on a real curve, from under the one
                    // rail at the seats to under the other in the middle, so that the ties
                    // lie on beams all the way over (review-w2, item 14: the rails ran up to
                    // 0.47 m beside the two beams of a bridge on a bend).
                    let (lo, hi) = (-GAUGE_HALF - left, GAUGE_HALF + right);
                    let n = ((hi - lo) / DECK_STEP).ceil().max(1.0) as u64;
                    // (No wider than they lie apart: they stood 4 cm in each other.)
                    let wide = LONG_BEAM.0.min((hi - lo) / n as f64 - 0.01);
                    for j in 0..=n {
                        let x = lo + (hi - lo) * j as f64 / n as f64;
                        let size = (wide, LONG_BEAM.1);
                        out.beams
                            .push(self.long_beam((0.0, 1.0), x, size, drop, 50 + 4 * j, ends));
                    }
                    // Stacks side by side, each under all the beams that reach over it: one a
                    // beam stood in the next (the chasm, line 0 at 122 m, 2026-12-25).
                    let more = ((hi - lo - STACK_CARRIES) / STACK_WIDE).ceil().max(0.0);
                    for j in 0..=more as u64 {
                        let x = 0.5 * (lo + hi) + STACK_WIDE * (j as f64 - 0.5 * more);
                        let part = 50 + 4 * j;
                        // (A stack is level across and lies along the track: its top is under
                        // the lowest corner of what leans over it.)
                        let (fa, fb) = (self.frac(0.0), self.frac(1.0));
                        let line = (fb.pos - fa.pos).normalize_or(fa.tangent);
                        let leans = [fa, fb].map(|f| {
                            f.right.y.abs() * 0.45 + (line - f.tangent).dot(f.up).abs() * 0.6
                        });
                        let size = (LONG_BEAM.1, CRIB_TIMBER + leans[0].max(leans[1]));
                        out.add(self.bearings(x, size, drop, [part + 1, part + 2], ends));
                    }
                    // Between the beams and the stacks a sill, which leans with the track.
                    for far in [false, true] {
                        if ends[usize::from(far)] == End::Rock {
                            let (f, a) = self.under_end(far, lo, LONG_BEAM.1, drop);
                            let (_, b) = self.under_end(far, hi, LONG_BEAM.1, drop);
                            let over = (b - a).normalize_or(f.right) * (wide * 0.5);
                            let down = f.up * (CRIB_TIMBER * 0.5);
                            out.beams.push(beam(
                                a - over - down,
                                b + over - down,
                                f.up,
                                CRIB_TIMBER,
                                CRIB_TIMBER,
                                (self.key, 0, 28 + u64::from(far)),
                            ));
                        }
                    }
                }
            }
            Kind::Strutted if k == 0 => {
                // The straining beam under the middle of each stringer, between the heads
                // of the long struts.
                out.add(self.long_beams((0.28, 0.72), GAUGE_HALF, (0.26, TIMBER), 0.0, 50, ends));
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
            Kind::Trestle => out.beams.extend(trestle_bay(
                (&f0, &Stand::plain()),
                (&f1, &Stand::plain()),
                self.rock,
                (self.key, k),
                self.storeys().level,
            )),
            Kind::Astride => (out.beams).extend(astride::bay(&f0, &f1, self.rock, (self.key, k))),
            Kind::FramedPlain => out.add(self.truss_bay(k, n, ends)),
            Kind::Framed => {
                out.add(self.truss_bay(k, n, ends));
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

    /// The storeys of a trestle here: level ones where the track over it is steep anywhere
    /// ([`LEVEL_FROM_DEG`]).
    pub(crate) fn storeys(&self) -> Storeys {
        let steep = (0..=8).any(|i| {
            let t = self.frac(i as f64 / 8.0).tangent;
            t.y.abs() > crate::maths::sin(LEVEL_FROM_DEG.to_radians())
        });
        Storeys {
            high: STOREY,
            level: steep,
        }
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
        match footing_along(self.rock, &f, (right, up), x).filter(|(g, _)| *g > top - BEARING_DEPTH)
        {
            Some((_, deep)) => {
                let stack = blocking(&f, x, top, deep + 0.3, (self.key, part));
                out.beams.extend(standing_whole(self.rock, stack));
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
        (t0, t1): (f64, f64),
        x: f64,
        (w, h): (f64, f64),
        drop: f64,
        part: u64,
        ends: [End; 2],
    ) -> Built {
        let mut out = Built::new();
        for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
            let i = i as u64;
            if t0 <= 0.0 && t1 >= 1.0 {
                let parts = [part + 10 + i, part + 12 + i];
                out.add(self.bearings(side * x, (h, 0.0), drop, parts, ends));
            }
            let size = (w, h);
            out.beams
                .push(self.long_beam((t0, t1), side * x, size, drop, part + i, ends));
        }
        out
    }

    /// One such beam, `x` metres across from the rails' middle.
    fn long_beam(
        &self,
        (t0, t1): (f64, f64),
        x: f64,
        (w, h): (f64, f64),
        drop: f64,
        part: u64,
        ends: [End; 2],
    ) -> Beam {
        let (fa, fb) = (self.frac(t0), self.frac(t1));
        let y = TIE_UNDERSIDE - TIMBER - h * 0.5 - drop;
        let a = fa.pos + fa.right * x + fa.up * y;
        let b = fb.pos + fb.right * x + fb.up * y;
        // Past its seats the beam runs on along its own line.
        let dir = (b - a).normalize_or(fa.tangent);
        let past = |bears: bool, end: End| match (bears, end) {
            (false, _) => 0.0,
            (true, End::Head) => HEAD_PAST,
            (true, End::Rock) => BEARING,
        };
        beam(
            a - dir * past(t0 <= 0.0, ends[0]),
            b + dir * past(t1 >= 1.0, ends[1]),
            fa.up,
            w,
            h,
            (self.key, 0, part),
        )
    }

    /// What a beam (or a few beside each other) `h` high, `x` metres across from the rails'
    /// middle, bears on at each end that lies on rock, its top `low` under the beam.
    fn bearings(
        &self,
        x: f64,
        (h, low): (f64, f64),
        drop: f64,
        parts: [u64; 2],
        ends: [End; 2],
    ) -> Built {
        let mut out = Built::new();
        for (far, part) in [(false, parts[0]), (true, parts[1])] {
            if ends[usize::from(far)] == End::Rock {
                let (f, p) = self.under_end(far, x, h, drop);
                let (x, top) = ((p - f.pos).dot(f.right), (p - f.pos).dot(f.up));
                out.add(self.bearing(far, SEAT_PAST, x, top - low, part));
            }
        }
        out
    }

    /// The underside of such a beam over its bearing ([`SEAT_PAST`] beyond the run's end), and
    /// the frame there. The beam's own line is on a bend, or where the track dips, not the
    /// track's.
    fn under_end(&self, far: bool, x: f64, h: f64, drop: f64) -> (Frame, DVec3) {
        let (fa, fb) = (self.frac(0.0), self.frac(1.0));
        let under = TIE_UNDERSIDE - TIMBER - h - drop;
        let at = |f: &Frame| f.pos + f.right * x + f.up * under;
        let dir = (at(&fb) - at(&fa)).normalize_or(fa.tangent);
        let (mut f, by) = if far {
            (fb, SEAT_PAST)
        } else {
            (fa, -SEAT_PAST)
        };
        let p = at(&f) + dir * by;
        f.pos += f.tangent * by;
        (f, p)
    }

    /// How far the track (under either rail) lies below the straight line between the run's
    /// ends, at the fraction `t` of it: negative where it lies above.
    fn below_line(&self, t: f64) -> f64 {
        let (fa, fb, f) = (self.frac(0.0), self.frac(1.0), self.frac(t));
        let y = TIE_UNDERSIDE - TIMBER;
        let up = fa.up.lerp(fb.up, t).normalize_or(fa.up);
        let line = (fa.pos + fa.up * y).lerp(fb.pos + fb.up * y, t);
        [-GAUGE_HALF, GAUGE_HALF]
            .map(|x| (line - (f.pos + f.right * x + f.up * y)).dot(up))
            .into_iter()
            .fold(f64::NEG_INFINITY, f64::max)
    }

    /// The most the track dips under the line between the run's ends.
    fn dip(&self) -> f64 {
        (1..24)
            .map(|i| self.below_line(i as f64 / 24.0))
            .fold(0.0, f64::max)
    }

    /// Cross timbers between a bridge's beams, which lie `drop` lower for a track that dips,
    /// and what lies over them: under the cap at each end, and between where there is room.
    /// `(left, right)`: how far the deck reaches past the rails.
    fn packing(&self, drop: f64, (left, right): (f64, f64)) -> Vec<Beam> {
        let n = (((self.s1 - self.s0) / PACKED).round() as u64).max(2);
        let reach = |past: f64| (GAUGE_HALF + past + LONG_BEAM.0 * 0.5).min(PACK_REACH);
        (0..=n)
            .filter_map(|j| {
                let t = j as f64 / n as f64;
                let high = drop - self.below_line(t);
                let f = self.frac(t);
                let c = f.pos + f.up * (TIE_UNDERSIDE - TIMBER - high * 0.5);
                (high > DIP).then(|| {
                    beam(
                        c - f.right * reach(left),
                        c + f.right * reach(right),
                        f.up,
                        TIMBER,
                        high,
                        (self.key, 0, 30 + j),
                    )
                })
            })
            .collect()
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
            let up = DVec3::Y;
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
    fn truss_bay(&self, k: u64, n: u64, ends: [End; 2]) -> Built {
        let mut out = Built::new();
        let (f0, f1) = (self.at(k), self.at(k + 1));
        let lo = TIE_UNDERSIDE - TIMBER - CHORD * 0.5;
        for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
            let i = i as u64 * 10;
            let at = |f: &Frame, y: f64| f.pos + f.right * (side * TRUSS_X) + f.up * y;
            let (mut a, mut b) = (at(&f0, lo), at(&f1, lo));
            if k == 0 && ends[0] == End::Head {
                a -= f0.tangent * HEAD_PAST;
            } else if k == 0 {
                a -= f0.tangent * BEARING;
                out.add(self.bearing(
                    false,
                    BEARING - 0.6,
                    side * TRUSS_X,
                    lo - CHORD * 0.5,
                    94 + i,
                ));
            }
            if k + 1 == n && ends[1] == End::Head {
                b += f1.tangent * HEAD_PAST;
            } else if k + 1 == n {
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
                    match footing_along(self.rock, &fz, (right, up), x).filter(|(g, _)| *g > -4.0) {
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
    let (right, up) = plumb_basis(f.tangent);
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
    let (right, up) = plumb_basis(f.tangent);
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
    wall_side_at(f, rock, 0.0)
}

/// The same `drop` metres further under the ties.
fn wall_side_at(f: &Frame, rock: &dyn Rock, drop: f64) -> Option<(f64, f64)> {
    let from = f.pos + f.up * (TIE_UNDERSIDE - TIMBER * 0.5 - drop);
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
    bracket_under(f, rock, key, 0.0, CAP_HALF)
}

/// The same with its arm `drop` further under the ties (a bridge's beams lie on it) and
/// reaching `reach` past the track's middle.
pub(crate) fn bracket_under(
    f: &Frame,
    rock: &dyn Rock,
    key: (u64, u64),
    drop: f64,
    reach: f64,
) -> Built {
    let mut out = Built::new();
    let c = f.pos + f.up * (TIE_UNDERSIDE - TIMBER * 0.5 - drop);
    let Some((side, dist)) = wall_side_at(f, rock, drop) else {
        // No wall face either way: sound only where the rock itself is under the whole cap.
        out.sound = [-CAP_HALF, 0.0, CAP_HALF]
            .into_iter()
            .all(|x| rock.solid(c + f.right * x));
        out.beams.push(beam(
            c - f.right * reach,
            c + f.right * reach,
            f.up,
            TIMBER,
            TIMBER,
            (key.0, key.1, 1),
        ));
        return out;
    };
    let socket = sink(rock, c + f.right * (side * dist), f.right * side);
    out.beams.push(beam(
        socket,
        c - f.right * (side * reach),
        f.up,
        TIMBER,
        TIMBER,
        (key.0, key.1, 1),
    ));
    out.feet.push(socket);
    let (right, up) = plumb_basis(f.tangent);
    let (sin, cos) = crate::maths::sin_cos(BRACKET_STRUT_DEG.to_radians());
    let dir = (right * (side * cos) - up * sin).normalize();
    let head = c - f.right * (side * (reach - 0.3)) - f.up * (TIMBER * 0.45);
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

/// The one frame that stands where two supports of a line meet, from what each would build
/// there: of two that hang on the wall the one the other's timber fits (a floor's arm lies a
/// board lower, a corner shelf's strut goes on past the arm), of others both, but no timber
/// that lies in one of the other's.
pub fn meeting((a, one): (Kind, Vec<Beam>), (b, two): (Kind, Vec<Beam>)) -> Vec<Beam> {
    let rank = |k: Kind| match k {
        Kind::HalfShelf | Kind::Bracket => Some(1),
        Kind::TimberShelf => Some(2),
        Kind::CornerShelf => Some(3),
        _ => None,
    };
    if let (Some(x), Some(y)) = (rank(a), rank(b)) {
        return if x >= y { one } else { two };
    }
    let size = |b: &Beam| b.w * b.h * b.len();
    let lies_in = |b: &Beam, all: &[Beam]| {
        all.iter()
            .any(|o| size(o) >= size(b) && crate::chain::overlap(b, o) > 0.6 * size(b))
    };
    let two: Vec<Beam> = two.into_iter().filter(|b| !lies_in(b, &one)).collect();
    let mut out: Vec<Beam> = one.into_iter().filter(|b| !lies_in(b, &two)).collect();
    out.extend(two);
    out
}

/// The boards of a timber shelf's floor: how thick, how far their tops lie under the ties, and
/// so how far under the ties the arms are that they lie on.
const BOARD: f64 = 0.035;
const BOARD_UNDER: f64 = 0.01;
const DECK_DROP: f64 = BOARD + BOARD_UNDER;
/// The floor goes on to the wall where that is this near to the track's middle; else it is as
/// wide on the wall's side as on the open one, and the arms run on bare.
const DECK_WALL: f64 = 2.4;
/// A board is laid in shorter lengths where the track leaves its line by more than this, as the
/// beams under the rails are; under each joint between two arms lies a joist this thick.
const DECK_BOW: f64 = 0.05;
const JOIST: f64 = 0.12;

/// The boards of a timber shelf's floor side by side, `(middle, width)` to the right of the
/// track's middle, between `lo` and `hi`: all but where the two beams under the rails lie, whose
/// tops are part of the floor.
fn boards(lo: f64, hi: f64) -> Vec<(f64, f64)> {
    const GAP: f64 = 0.015;
    let (inner, outer) = (GAUGE_HALF - STRINGER_W * 0.5, GAUGE_HALF + STRINGER_W * 0.5);
    let mut out = Vec::new();
    for (a, b) in [(lo, -outer), (-inner, inner), (outer, hi)] {
        let n = ((b - a) / 0.3).round();
        if n < 1.0 {
            continue;
        }
        let step = (b - a) / n;
        out.extend((0..n as usize).map(|i| (a + step * (i as f64 + 0.5), step - GAP)));
    }
    out
}

impl Run<'_> {
    /// The floor of a timber shelf between two of its frames: boards along the track that lie on
    /// the arms, the ties on them (user, 2026-12-24: "the ties are going into the timber
    /// supports, clipping quite a bit").
    fn deck(&self, k: u64) -> Built {
        let mut out = Built::new();
        let (f0, f1) = (self.at(k), self.at(k + 1));
        let (Some((side, d0)), Some((side1, d1))) =
            (wall_side(&f0, self.rock), wall_side(&f1, self.rock))
        else {
            out.sound = false;
            return out;
        };
        let wall = if side == side1 && d0.max(d1) <= DECK_WALL {
            d0.min(d1)
        } else {
            CAP_HALF
        };
        let (lo, hi) = if side > 0.0 {
            (-CAP_HALF, wall)
        } else {
            (-wall, CAP_HALF)
        };
        // Where its lengths meet, in parts of the bay.
        let pitch = self.pitch().0;
        let on = |t: f64| (self.eval)(self.s0 + (k as f64 + t) * pitch);
        let mut parts = 1;
        while parts < 8 && pitch / parts as f64 > 1.0 {
            let bows = |i: usize| {
                let at = |t: f64| on((i as f64 + t) / parts as f64);
                let (a, m, b) = (at(0.0), at(0.5), at(1.0));
                [-GAUGE_HALF, GAUGE_HALF].into_iter().any(|x| {
                    let under = |f: &Frame| f.pos + f.right * x + f.up * TIE_UNDERSIDE;
                    (under(&m) - (under(&a) + under(&b)) * 0.5).length() > DECK_BOW
                })
            };
            if !(0..parts).any(bows) {
                break;
            }
            parts *= 2;
        }
        let ends: Vec<Frame> = (0..=parts).map(|i| on(i as f64 / parts as f64)).collect();
        for (i, two) in ends.windows(2).enumerate() {
            for (j, (x, w)) in boards(lo, hi).into_iter().enumerate() {
                let at = |f: &Frame| {
                    f.pos + f.right * x + f.up * (TIE_UNDERSIDE - BOARD_UNDER - BOARD * 0.5)
                };
                let part = 100 + (i * 40 + j) as u64;
                let key = (self.key, k, part);
                out.beams
                    .push(beam(at(&two[0]), at(&two[1]), two[0].up, w, BOARD, key));
            }
        }
        // Joists, let in between the beams under the rails and out from them on either side.
        let (inner, outer) = (GAUGE_HALF - STRINGER_W * 0.5, GAUGE_HALF + STRINGER_W * 0.5);
        for (i, f) in ends.iter().enumerate().take(parts).skip(1) {
            for (j, (a, b)) in [(lo, -outer), (-inner, inner), (outer, hi)]
                .into_iter()
                .enumerate()
                .filter(|(_, (a, b))| b - a > 0.15)
            {
                let at =
                    |x: f64| f.pos + f.right * x + f.up * (TIE_UNDERSIDE - DECK_DROP - JOIST * 0.5);
                let key = (self.key, k, 60 + (i * 3 + j) as u64);
                out.beams.push(beam(at(a), at(b), f.up, JOIST, JOIST, key));
            }
        }
        out
    }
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
    let (right, up) = plumb_basis(f.tangent);
    let (sin, cos) = crate::maths::sin_cos(CORNER_STRUT_DEG.to_radians());
    let rise = (-right * (side * sin) + up * cos).normalize();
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
        end(cross + rise * 0.5, rise, CORNER_ROOF / cos),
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
    let (right, up) = plumb_basis(f.tangent);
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
        let storeys = Storeys {
            high: st.gap() * 0.5,
            level: false,
        };
        trestle(
            &tf,
            rock,
            key,
            storeys,
            st.over,
            Some(lean),
            &Stand::plain(),
        )
    };
    if !out.sound {
        return trestle(f, rock, key, Storeys::DOWN, true, None, &Stand::plain());
    }
    let (right, up) = plumb_basis(f.tangent);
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
    let (_, up) = plumb_basis(f0.tangent);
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

/// How a trestle is divided into storeys.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Storeys {
    /// The height of one, metres.
    pub high: f64,
    /// At the same heights in every frame, multiples of `high`; else counted down from each
    /// frame's cap.
    pub level: bool,
}

impl Storeys {
    pub(crate) const DOWN: Storeys = Storeys {
        high: STOREY,
        level: false,
    };

    /// How far under a frame's leg tops (at the height `top`) its cross timbers lie, down to
    /// the bottom storey, which reaches `deep`.
    pub(crate) fn under(&self, top: f64, deep: f64) -> Vec<f64> {
        let mut d = if self.level {
            top - ((top - UNDER_CAP) / self.high).floor() * self.high
        } else {
            self.high
        };
        let mut out = Vec::new();
        while d < deep - STOREY_MIN {
            out.push(d);
            d += self.high;
        }
        out
    }
}

/// What a trestle's frame stands on and carries: its legs, by how far to the right of the
/// track's middle each has its top, and the cap over them.
#[derive(Clone, Debug, PartialEq)]
pub struct Stand {
    /// From left to right. The outermost two lean, any between them are plumb.
    pub legs: Vec<f64>,
    /// The cap's two ends, to the right of the track's middle.
    pub cap: (f64, f64),
    /// How far under the ties the cap lies: 0 right under them, more where the beams of a
    /// bridge lie on it.
    pub drop: f64,
}

impl Stand {
    /// Under one track.
    pub fn plain() -> Stand {
        Stand::under(0.0, 0.0)
    }

    /// Under every track from the one `x0` to the right of the frame's own to the one at `x1`:
    /// a leg outside the rails at either end, and more between them where those would stand
    /// further apart than [`LEGS_APART`].
    pub fn under(x0: f64, x1: f64) -> Stand {
        let (a, b) = (x0 - POST_X, x1 + POST_X);
        let n = ((b - a) / LEGS_APART).ceil().max(1.0) as usize;
        Stand {
            legs: (0..=n).map(|i| a + (b - a) * i as f64 / n as f64).collect(),
            cap: (x0 - CAP_HALF, x1 + CAP_HALF),
            drop: 0.0,
        }
    }

    /// The height of the cap's underside over the rail plane.
    fn cap_bottom(&self) -> f64 {
        TIE_UNDERSIDE - TIMBER - self.drop
    }
}

/// The legs of one frame stand no further apart than this at the cap, metres.
pub const LEGS_APART: f64 = 2.8;

/// A leg as it stands: its top under the cap, its line down, and how far under the cap's
/// underside it meets the ground (plumb).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Leg {
    pub top: DVec3,
    pub dir: DVec3,
    pub deep: f64,
    pub foot: DVec3,
}

impl Leg {
    /// The point of the leg `d` under its top, plumb.
    pub(crate) fn at(&self, d: f64) -> DVec3 {
        self.top + self.dir * (d / -self.dir.y)
    }
}

/// The lean of the outer legs at `f`, from the floor under the track.
pub(crate) fn lean_at(f: &Frame, rock: &dyn Rock) -> f64 {
    lean_for(footing(rock, f, 0.0).map_or(0.0, |(g, _)| -g))
}

/// The legs of `stand` at `f`; one that would begin in the rock is `None`. An error where a
/// leg finds no ground.
pub(crate) fn legs_of(
    f: &Frame,
    rock: &dyn Rock,
    stand: &Stand,
    lean: f64,
) -> Result<Vec<Option<Leg>>, ()> {
    let (right, up) = plumb_basis(f.tangent);
    let tops: Vec<DVec3> = stand
        .legs
        .iter()
        .map(|x| f.pos + f.right * *x + f.up * stand.cap_bottom())
        .collect();
    // Rock up to the cap on a side (a knob at a hollow's end): the others stand plumb.
    let lean = if tops.iter().any(|t| rock.solid(*t)) {
        0.0
    } else {
        lean
    };
    let last = tops.len() - 1;
    tops.iter()
        .enumerate()
        .map(|(i, &top)| {
            if rock.solid(top) {
                return Ok(None);
            }
            // A single leg stands under one end of an arm and does not lean.
            let out = match i {
                _ if last == 0 => 0.0,
                0 => -lean,
                _ if i == last => lean,
                _ => 0.0,
            };
            let dir = (right * out - up).normalize();
            let (hit, foot) = anchor(rock, top + dir * 0.1, dir, FLOOR_REACH).ok_or(())?;
            Ok(Some(Leg {
                top,
                dir,
                deep: (top - hit).y,
                foot,
            }))
        })
        .collect()
}

/// One frame of a trestle, every trestle (user, 2026-12-20: "stacked/lean/regular trestles all
/// are grouped into one formula"): the cap (when `with_cap`), its legs down into the ground,
/// a sill at their feet, a girt across at every storey and an X brace in each. The legs stand
/// plumb seen from the side however steep the track (user, 2026-12-18: "trestle posts should
/// probably go straight up"). The outer two lean outward by `lean` metres per metre down;
/// `None` takes the lean from the floor under this frame ([`lean_for`]), so the legs draw in
/// toward a hollow's ends. A floor past [`TRESTLE_MAX`] is out of a trestle's reach: not sound.
pub(crate) fn trestle(
    f: &Frame,
    rock: &dyn Rock,
    key: (u64, u64),
    storeys: Storeys,
    with_cap: bool,
    lean: Option<f64>,
    stand: &Stand,
) -> Built {
    let mut out = Built::new();
    let (right, up) = plumb_basis(f.tangent);
    let along = level_along(f);
    if with_cap {
        let c = f.pos + f.up * (stand.cap_bottom() + TIMBER * 0.5);
        out.beams.push(beam(
            c + f.right * stand.cap.0,
            c + f.right * stand.cap.1,
            f.up,
            TIMBER,
            TIMBER,
            (key.0, key.1, 1),
        ));
    }
    let height = footing(rock, f, 0.0).map(|(g, _)| -g);
    if height.is_some_and(|h| h > TRESTLE_MAX + TRESTLE_SLACK) {
        out.sound = false;
    }
    let lean = lean.unwrap_or_else(|| lean_for(height.unwrap_or(0.0)));
    let Ok(all) = legs_of(f, rock, stand, lean) else {
        out.sound = false;
        return out;
    };
    let long = |l: &Leg| l.deep > TRESTLE_MAX + TRESTLE_SLACK;
    if rock.holding().legs && all.iter().flatten().any(long) {
        out.sound = false;
    }
    for (i, leg) in all.iter().enumerate() {
        let Some(leg) = leg else { continue };
        out.beams.push(beam(
            // (Up into the cap along its own line: the braces are set on that line.)
            leg.top - leg.dir * (TIMBER * 0.5),
            leg.foot,
            right,
            TIMBER,
            TIMBER,
            (key.0, key.1, if i < 2 { 3 } else { 100 } + i as u64),
        ));
        out.feet.push(leg.foot);
    }
    if all.iter().any(Option::is_none) {
        return out;
    }
    let legs: Vec<Leg> = all.into_iter().flatten().collect();
    let across = |i: usize, j: usize, d: f64, part: u64| {
        beam(
            legs[i].at(d) - right * TIMBER,
            legs[j].at(d) + right * TIMBER,
            up,
            TIMBER,
            TIMBER * 0.8,
            (key.0, key.1, part),
        )
    };
    let last = legs.len() - 1;
    // A sill for every two legs, on the ground of the lower foot; one leg has its own.
    for (n, pair) in legs.windows(2).enumerate() {
        let deepest = pair[0].deep.max(pair[1].deep);
        let mut sill = across(n, n + 1, deepest - TIMBER * 0.5, 5 + n as u64 * 20);
        // (Two that meet at a leg end there.)
        if n > 0 {
            sill.a += right * TIMBER;
        }
        if n + 1 < last {
            sill.b -= right * TIMBER;
        }
        out.beams.push(sill);
    }
    if last == 0 {
        out.beams.push(across(0, 0, legs[0].deep - TIMBER * 0.5, 5));
        return out;
    }
    let deep = legs.iter().map(|l| l.deep).fold(f64::INFINITY, f64::min);
    // Storeys down from the cap; the bottom storey takes what is left.
    let top = legs.iter().map(|l| l.top.y).fold(f64::INFINITY, f64::min);
    let mut levels = vec![0.0];
    for d in storeys.under(top, deep) {
        out.beams
            .push(across(0, last, d, 200 + levels.len() as u64));
        levels.push(d);
    }
    levels.push(deep);
    for (s, w) in levels.windows(2).enumerate() {
        let (d_hi, d_lo) = (w[0] + 0.3, w[1] - 0.3);
        if d_lo - d_hi < 0.8 {
            continue;
        }
        for n in 0..last {
            for (i, dir) in [-1.0f64, 1.0].into_iter().enumerate() {
                let (a, b) = if dir < 0.0 { (n, n + 1) } else { (n + 1, n) };
                out.beams.push(beam(
                    legs[a].at(d_hi) - right * (0.05 * dir) + along * (0.18 * dir),
                    legs[b].at(d_lo) + right * (0.05 * dir) + along * (0.18 * dir),
                    along,
                    BRACE_W,
                    BRACE_H,
                    (key.0, key.1, 300 + (s * 2 + i + n * 40) as u64),
                ));
            }
        }
    }
    out
}

/// Level along the track at `f`.
pub(crate) fn level_along(f: &Frame) -> DVec3 {
    let (right, up) = plumb_basis(f.tangent);
    up.cross(right)
}

/// What ties one trestle frame to the next along the track: on each outer leg line a girt at
/// every storey both frames have, and a sway brace across each storey, leaning the other way in
/// every other bay so that they zigzag along the trestle. A frame with one leg is tied along
/// that leg's side. `level` as in [`Storeys`].
pub(crate) fn trestle_bay(
    (f0, stand0): (&Frame, &Stand),
    (f1, stand1): (&Frame, &Stand),
    rock: &dyn Rock,
    key: (u64, u64),
    level: bool,
) -> Vec<Beam> {
    let mut out = Vec::new();
    let sides = |f: &Frame, stand: &Stand| -> Option<[Option<Leg>; 2]> {
        let legs = legs_of(f, rock, stand, lean_at(f, rock)).ok()?;
        if legs.len() == 1 {
            let mut out = [None, None];
            out[usize::from(stand.legs[0] > 0.0)] = legs[0];
            return Some(out);
        }
        Some([legs[0], legs[legs.len() - 1]])
    };
    let (Some(l0), Some(l1)) = (sides(f0, stand0), sides(f1, stand1)) else {
        return out;
    };
    // Depths are counted from the caps, or with level storeys from one height over both.
    let top = |f: &Frame, stand: &Stand, l: &[Option<Leg>; 2]| {
        l.iter()
            .flatten()
            .map(|l| l.top.y)
            .fold(f64::INFINITY, f64::min)
            .min((f.pos + f.up * stand.cap_bottom()).y)
    };
    let (t0, t1) = (top(f0, stand0, &l0), top(f1, stand1, &l1));
    let (o0, o1) = if level {
        let datum = (t0.max(t1) / STOREY).ceil() * STOREY;
        (t0 - datum, t1 - datum)
    } else {
        (0.0, 0.0)
    };
    let least = |l: &[Option<Leg>; 2], o: f64| {
        l.iter()
            .flatten()
            .map(|l| l.deep - o)
            .fold(f64::INFINITY, f64::min)
    };
    let deep = least(&l0, o0).min(least(&l1, o1));
    if !deep.is_finite() {
        return out;
    }
    let mut levels = vec![0.0];
    if level {
        let first = UNDER_CAP - o0.min(o1);
        levels[0] = (first / STOREY).ceil() * STOREY;
        if levels[0] >= deep - STOREY_MIN {
            return out;
        }
    }
    while levels.last().unwrap() + STOREY < deep - STOREY_MIN {
        levels.push(levels.last().unwrap() + STOREY);
    }
    // The highest of the level ones is a girt too; under the caps the stringers do its work.
    let from = usize::from(!level);
    let (right, up) = plumb_basis(f0.tangent);
    for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
        let (Some(a), Some(b)) = (&l0[i], &l1[i]) else {
            continue;
        };
        // Outside the legs, clear of the frames' own timbers.
        let off = right * (side * (TIMBER * 0.5 + BRACE_H * 0.5));
        for (n, d) in levels.iter().enumerate().skip(from) {
            out.push(beam(
                a.at(o0 + d) + off,
                b.at(o1 + d) + off,
                up,
                BRACE_H,
                BRACE_W,
                (key.0, key.1, 600 + (n * 2 + i) as u64),
            ));
        }
        let ends: Vec<f64> = levels.iter().copied().chain([deep]).collect();
        for (s, w) in ends.windows(2).enumerate() {
            let (d_hi, d_lo) = (w[0] + 0.3, w[1] - 0.3);
            if d_lo - d_hi < 0.8 {
                continue;
            }
            let (p, q) = if (key.1 + s as u64).is_multiple_of(2) {
                (a.at(o0 + d_hi), b.at(o1 + d_lo))
            } else {
                (a.at(o0 + d_lo), b.at(o1 + d_hi))
            };
            out.push(beam(
                // (On the legs, between the girts: they stood 7 cm clear of both once.)
                p + off,
                q + off,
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

/// A stack of blocks at the edge of a rock face without the ones that come out through the face,
/// and without those that then stand on nothing (user, 2026-12-24: the ends of such blocks stuck
/// out of the wall like loose cubes), or that lie under a gap. A block bedded in the ground stays.
fn standing_whole(rock: &dyn Rock, stack: Vec<Beam>) -> Vec<Beam> {
    let points =
        |b: &Beam| -> Vec<DVec3> { (0..=12).map(|i| b.a.lerp(b.b, i as f64 / 12.0)).collect() };
    let whole = |b: &Beam| {
        let p = points(b);
        let inside = p.iter().any(|p| rock.solid(*p));
        let over_air = |p: &DVec3| !rock.solid(*p) && !rock.solid(*p - b.up * (b.h + 0.05));
        !(inside && p.iter().any(over_air))
    };
    let mut kept: Vec<Beam> = Vec::new();
    // From the lowest course up (the stack is made from the top).
    for b in stack.into_iter().rev().filter(whole) {
        let on_rock = (points(&b).iter()).any(|p| rock.solid(*p - b.up * (b.h * 0.5 + 0.1)));
        let course = b.key.2;
        if on_rock || kept.iter().any(|k| k.key.2 == course + 1) {
            kept.push(b);
        }
    }
    kept.reverse();
    // What lies under a gap carries nothing: a loose block on the ground.
    let courses: Vec<u64> = kept.iter().map(|b| b.key.2).collect();
    let mut last = courses.first().copied().unwrap_or(0);
    while courses.contains(&(last + 1)) {
        last += 1;
    }
    kept.retain(|b| b.key.2 <= last);
    kept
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

    /// The ties of a timber shelf lie on its floor and not in it, in a tight bend on a bank too;
    /// every board ends on an arm or a joist; and where the wall is far the floor stops short of
    /// it (user, 2026-12-24, in the shaft: "the ties are going into the timber supports,
    /// clipping quite a bit").
    #[test]
    fn the_ties_lie_on_a_shelfs_floor() {
        /// Rock from this far off the axis of a shaft on.
        struct Shaft(f64);
        impl Rock for Shaft {
            fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3> {
                (0..=(max / 0.02) as usize)
                    .map(|i| from + dir * (i as f64 * 0.02))
                    .find(|p| self.solid(*p))
            }
            fn solid(&self, p: DVec3) -> bool {
                DVec3::new(p.x, 0.0, p.z).length() > self.0
            }
        }
        let inside = |b: &Beam, p: DVec3| {
            let d = (b.b - b.a).normalize();
            let u = (b.up - d * b.up.dot(d)).normalize();
            let r = p - (b.a + b.b) * 0.5;
            r.dot(d).abs() < b.len() * 0.5 + 0.02
                && r.dot(u).abs() < b.h * 0.5
                && r.dot(d.cross(u)).abs() < b.w * 0.5
        };
        for (radius, bank, wall) in [
            (60.0f64, 0.0f64, 1.9),
            (12.0, 0.6, 1.9),
            (12.0, 0.6, 6.0),
            (7.0, 0.8, 3.0),
        ] {
            let eval = |s: f64| {
                let (sin, cos) = crate::maths::sin_cos(s / radius);
                let tangent = DVec3::new(-sin, -0.05, cos).normalize();
                let (right, up) = plumb_basis(tangent);
                // Leaning in toward the shaft's axis.
                let lean = bank * right.dot(DVec3::new(cos, 0.0, sin)).signum();
                let (sb, cb) = crate::maths::sin_cos(lean);
                Frame {
                    pos: DVec3::new(radius * cos, -0.05 * s, radius * sin),
                    tangent,
                    right: right * cb + up * sb,
                    up: up * cb - right * sb,
                    curvature: DVec3::ZERO,
                }
            };
            let rock = Shaft(radius + wall);
            let run = Run {
                kind: Kind::TimberShelf,
                s0: 0.0,
                s1: 16.0,
                eval: &eval,
                rock: &rock,
                key: 1,
            };
            let all = run.all().beams;
            let floor: Vec<&Beam> = all.iter().filter(|b| b.key.2 >= 100).collect();
            assert!(floor.len() > 20);
            let mut deepest = 0.0f64;
            for i in 0..26 {
                let f = eval(0.3 + 0.6 * i as f64);
                for x in -6..=6 {
                    for k in 1..=8 {
                        let up = 0.01 * k as f64;
                        let p = f.pos + f.right * (0.1 * x as f64) + f.up * (TIE_UNDERSIDE + up);
                        if floor.iter().any(|b| inside(b, p)) {
                            deepest = deepest.max(up);
                        }
                    }
                }
            }
            assert!(
                deepest < 0.03,
                "ties {deepest:.2} m in the floor: bend {radius}, bank {bank}"
            );
            for b in &floor {
                for end in [b.a, b.b] {
                    let under = end - b.up * (b.h * 0.5 + 0.03);
                    let held = all.iter().any(|o| o.key.2 < 100 && inside(o, under));
                    assert!(held, "a board ends on nothing: bend {radius}, wall {wall}");
                }
                let mid = (b.a + b.b) * 0.5;
                assert!(
                    DVec3::new(mid.x, 0.0, mid.z).length() < radius + DECK_WALL,
                    "a floor out to a wall {wall} m off"
                );
            }
        }
    }

    /// Where two supports of a line meet one frame stands: no timber of it lies in another, and
    /// what either support needs is there (the hunt over the new mine's places, 2026-12-25).
    #[test]
    fn one_frame_stands_where_two_supports_meet() {
        /// A floor 6 m down and a wall 2 m to the right.
        struct Corner;
        impl Rock for Corner {
            fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3> {
                (0..=(max / 0.02) as usize)
                    .map(|i| from + dir * (i as f64 * 0.02))
                    .find(|p| self.solid(*p))
            }
            fn solid(&self, p: DVec3) -> bool {
                p.y < -6.0 || p.x > 2.0
            }
        }
        let eval = |s: f64| Frame {
            pos: DVec3::Z * s,
            tangent: DVec3::Z,
            right: DVec3::X,
            up: DVec3::Y,
            curvature: DVec3::ZERO,
        };
        let frame = |kind: Kind| {
            let (s0, s1, key) = (0.0, 8.0, 1);
            let run = Run {
                kind,
                s0,
                s1,
                eval: &eval,
                rock: &Corner,
                key,
            };
            run.frame(0).beams
        };
        let kinds = [
            Kind::Bracket,
            Kind::TimberShelf,
            Kind::CornerShelf,
            Kind::Trestle,
        ];
        let doubled = |all: &[Beam]| {
            let size = |b: &Beam| b.w * b.h * b.len();
            let two = |i: usize| {
                (0..i).any(|k| {
                    crate::chain::overlap(&all[i], &all[k]) > 0.6 * size(&all[i]).min(size(&all[k]))
                })
            };
            (0..all.len()).any(two)
        };
        for a in kinds {
            for b in kinds {
                let (one, two) = (frame(a), frame(b));
                let both: Vec<Beam> = one.iter().chain(&two).copied().collect();
                assert!(
                    doubled(&both),
                    "{a:?} and {b:?} have no timber in common to begin with"
                );
                let met = meeting((a, one.clone()), (b, two));
                assert!(!doubled(&met), "{a:?} and {b:?}: timber in timber");
                assert!(met.len() >= one.len().min(3) - 1);
            }
        }
    }

    /// The cap over a framed bridge lies on the beams along the posts' heads. A bridge of two
    /// bays has no such beams, and so no posts and no cap: its one frame held nothing, and on a
    /// steep bank it stood on a corner like a diamond (fresh-eyes, mine two at 959 m,
    /// 2026-12-25; before that its cap hung 15 cm over the posts).
    #[test]
    fn a_framed_bridges_cap_lies_on_something() {
        struct Air;
        impl Rock for Air {
            fn hit(&self, _: DVec3, _: DVec3, _: f64) -> Option<DVec3> {
                None
            }
            fn solid(&self, _: DVec3) -> bool {
                false
            }
        }
        let eval = |s: f64| Frame {
            pos: DVec3::Z * s,
            tangent: DVec3::Z,
            right: DVec3::X,
            up: DVec3::Y,
            curvature: DVec3::ZERO,
        };
        let mut bays = Vec::new();
        for s1 in [5.0, 8.0, 12.0, 20.0] {
            let (kind, s0, key) = (Kind::Framed, 0.0, 1);
            let run = Run {
                kind,
                s0,
                s1,
                eval: &eval,
                rock: &Air,
                key,
            };
            let n = run.pitch().1;
            bays.push(n);
            let mut all: Vec<Beam> = (0..=n).flat_map(|k| run.frame(k).beams).collect();
            all.extend((0..n).flat_map(|k| run.bay(k).beams));
            let over = all.iter().filter(|b| b.a.y.max(b.b.y) > 0.5).count();
            assert_eq!(over > 0, n > 2, "{n} bays: {over} timbers over the rails");
            for cap in all.iter().filter(|b| b.key.2 == 2) {
                let under = SET_CAP_Y - TIMBER * 0.5;
                let bears = |b: &Beam| {
                    let level = (b.b - b.a).normalize().y.abs() < 0.1;
                    let half = if level { b.h * 0.5 } else { 0.0 };
                    let top = b.a.y.max(b.b.y) + half;
                    let (lo, hi) = (b.a.z.min(b.b.z) - 0.2, b.a.z.max(b.b.z) + 0.2);
                    (top - under).abs() < 0.02 && (lo..hi).contains(&cap.a.z)
                };
                assert!(
                    all.iter().any(bears),
                    "{n} bays: a cap on nothing at {:.1} m",
                    cap.a.z
                );
            }
        }
        assert!(bays.contains(&2), "no bridge of two bays among {bays:?}");
    }

    /// A track that turns on a circle of `turn` metres, banked by `bank`, and dips `sag` in the
    /// middle of `len`.
    fn dip(len: f64, sag: f64, turn: f64, bank: f64) -> impl Fn(f64) -> Frame {
        move |s: f64| {
            let (sin, cos) = crate::maths::sin_cos(s / turn);
            let u = 2.0 * s / len - 1.0;
            let ahead = DVec3::new(sin, 0.0, cos);
            let tangent = (ahead + DVec3::Y * (4.0 * sag * u / len)).normalize();
            let level = DVec3::new(cos, 0.0, -sin);
            let (sb, cb) = crate::maths::sin_cos(bank);
            let right = level * cb - tangent.cross(level) * sb;
            Frame {
                pos: DVec3::new(turn * (1.0 - cos), sag * (u * u - 1.0), turn * sin),
                tangent,
                right,
                up: tangent.cross(right),
                curvature: DVec3::ZERO,
            }
        }
    }

    /// A floor `0` metres under the rails' ends.
    struct Floor(f64);
    impl Rock for Floor {
        fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3> {
            let t = (-self.0 - from.y) / dir.y;
            (t > 0.0 && t < max).then(|| from + dir * t)
        }
        fn solid(&self, p: DVec3) -> bool {
            p.y < -self.0
        }
    }

    /// The main beams of a beam bridge run straight from seat to seat, the beams under the
    /// rails with the track: where the track dips between the seats they met (mine-roof's
    /// bridges in the cave and the chasm, 2026-12-25: a dip of 0.08 to 0.35 m in 19 of 68).
    /// They lie lower there, and what lies on them is packed up from them.
    #[test]
    fn a_beam_bridge_lies_under_a_track_that_dips() {
        use crate::chain::overlap;
        for (len, sag, turn) in [
            (8.0, 0.0, 1e6),
            (8.0, 0.2, 1e6),
            (12.0, 0.35, 1e6),
            (12.0, 0.27, 40.0),
        ] {
            let eval = dip(len, sag, turn, 0.0);
            let (kind, s0, s1, key) = (Kind::Beams, 0.0, len, 1);
            let run = Run {
                kind,
                s0,
                s1,
                eval: &eval,
                rock: &Floor(3.0),
                key,
            };
            let n = run.pitch().1;
            let all: Vec<Beam> = (0..n).flat_map(|k| run.bay(k).beams).collect();
            let at = format!("{len} m, dips {sag}, turns on {turn}");
            let steps = (len / 0.5) as usize;
            for i in 0..steps {
                let (a, b) = (eval(i as f64 * 0.5), eval((i + 1) as f64 * 0.5));
                for rail in crate::timber::stringers(&a, &b, (9, i as u64)) {
                    for m in &all {
                        let v = overlap(m, &rail);
                        assert!(
                            v < 0.004,
                            "{at}: {v:.3} m3 of part {} in a rail beam",
                            m.key.2
                        );
                    }
                }
            }
            // The caps at the ends lie on something still.
            for k in [0, n] {
                let c = run
                    .frame(k)
                    .beams
                    .into_iter()
                    .find(|b| b.key.2 == 1)
                    .unwrap();
                let under = (c.a + c.b) * 0.5
                    + eval(run.s0 + (s1 - s0) * (k / n) as f64).right * GAUGE_HALF
                    - c.up * (TIMBER * 0.5 + 0.03);
                let on = |b: &Beam| {
                    let mut probe = c;
                    probe.a = under - c.up * 0.01;
                    probe.b = under + c.up * 0.01;
                    probe.up = eval(0.0).tangent;
                    (probe.w, probe.h) = (0.02, 0.02);
                    overlap(b, &probe) > 0.0
                };
                assert!(
                    all.iter().any(on),
                    "{at}: the cap at {k} of {n} lies on nothing"
                );
            }
        }
    }

    /// On a bend a beam bridge is a deck of beams, closer than a stack of blocks is wide: the
    /// stacks at its seats stood in each other (the chasm, line 0 at 122 m: 42 findings).
    #[test]
    fn the_stacks_under_a_deck_of_beams_stand_apart() {
        use crate::chain::overlap;
        for (turn, bank, sag) in [
            (60.0, 0.0, 0.0),
            (40.0, 0.3, 0.0),
            (25.0, 0.4, 0.2),
            (16.0, 0.0, 0.0),
        ] {
            let eval = dip(8.0, sag, turn, bank);
            let (kind, s0, s1, key) = (Kind::Beams, 0.0, 8.0, 1);
            let run = Run {
                kind,
                s0,
                s1,
                eval: &eval,
                rock: &Floor(3.0),
                key,
            };
            let all: Vec<Beam> = (0..run.pitch().1).flat_map(|k| run.bay(k).beams).collect();
            let (blocks, beams): (Vec<&Beam>, Vec<&Beam>) =
                all.iter().partition(|b| b.w == CRIB_TIMBER);
            assert!(beams.len() > 2, "a bend of {turn} m asks for no deck");
            for (i, a) in blocks.iter().enumerate() {
                for b in &blocks[..i] {
                    let v = overlap(a, b);
                    assert!(
                        v < 0.02,
                        "turns on {turn}: blocks {:?} and {:?}, {v:.3} m3",
                        a.key,
                        b.key
                    );
                }
            }
            for m in &beams {
                for b in &blocks {
                    let v = overlap(m, b);
                    assert!(
                        v < 0.004,
                        "turns on {turn}: block {:?} in beam {:?}, {v:.3} m3",
                        b.key,
                        m.key
                    );
                }
            }
            // Every beam has a block under each of its ends.
            for m in beams.iter().filter(|b| b.h == LONG_BEAM.1) {
                let mid = (m.a + m.b) * 0.5;
                for end in [m.a, m.b] {
                    let inward = (mid - end).normalize();
                    let borne = (0..12).any(|i| {
                        let p = end + inward * (i as f64 * 0.1) - m.up * (m.h * 0.5 + 0.05);
                        [-0.15, 0.0, 0.15].iter().any(|x| {
                            let q = p + inward.cross(m.up) * *x;
                            let probe = beam(
                                q - m.up * 0.01,
                                q + m.up * 0.01,
                                inward,
                                0.02,
                                0.02,
                                (0, 0, 0),
                            );
                            blocks.iter().any(|b| overlap(b, &probe) > 0.0)
                        })
                    });
                    assert!(borne, "turns on {turn}: a beam's end on nothing");
                }
            }
        }
    }

    /// The low bent of a floor close by stands only where its feet find that floor: beside a
    /// thin lip a foot was let down 5 m into the air and left there (the shaft, line 10 at
    /// 89 m: 11 m over the rock; mine-passages, 2026-12-25).
    #[test]
    fn no_low_bent_stands_beside_a_lip() {
        /// A thin lip across the track under the frame's middle, over a floor 14 m further down.
        struct Lip(DVec3);
        impl Rock for Lip {
            fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3> {
                (0..=(max / 0.02) as usize)
                    .map(|i| from + dir * (i as f64 * 0.02))
                    .find(|p| self.solid(*p))
            }
            fn solid(&self, p: DVec3) -> bool {
                let p = p - self.0;
                (p.z.abs() < 0.08 && (-2.6..-1.7).contains(&p.y)) || p.y < -14.0
            }
        }
        // (On a grade a post's head, square under the rails, is a little further along.)
        for grade in [0.0, 0.3, 0.5] {
            let (sin, cos) = crate::maths::sin_cos(grade);
            let eval = |s: f64| Frame {
                pos: DVec3::new(0.0, sin, cos) * s,
                tangent: DVec3::new(0.0, sin, cos),
                right: DVec3::X,
                up: DVec3::new(0.0, cos, -sin),
                curvature: DVec3::ZERO,
            };
            let (kind, s0, s1, key) = (Kind::Trestle, 0.0, 8.0, 1);
            let pitch = Run {
                kind,
                s0,
                s1,
                eval: &eval,
                rock: &Floor(3.0),
                key,
            }
            .pitch()
            .0;
            let lip = Lip(eval(pitch).pos);
            let run = Run {
                kind,
                s0,
                s1,
                eval: &eval,
                rock: &lip,
                key,
            };
            let frame = run.frame(1);
            assert!(!frame.feet.is_empty());
            for foot in &frame.feet {
                assert!(
                    lip.solid(*foot),
                    "a grade of {grade}: a foot in the air at {foot:.2}"
                );
            }
        }
    }

    /// Where courses of a stack are left off, what lies under the gap goes too: it carries
    /// nothing (the hunt in the chasm, line 3 at 80.2 m: one block four courses down).
    #[test]
    fn no_block_lies_loose_under_a_gap_in_its_stack() {
        /// A wall behind x = 0 whose foot is cut away below y = 1.3, over a floor at 0.
        struct Undercut;
        impl Rock for Undercut {
            fn hit(&self, _: DVec3, _: DVec3, _: f64) -> Option<DVec3> {
                None
            }
            fn solid(&self, p: DVec3) -> bool {
                p.y < 0.0 || (p.x < 0.0 && p.y > 1.3)
            }
        }
        let f = Frame {
            pos: DVec3::ZERO,
            tangent: DVec3::Z,
            right: DVec3::X,
            up: DVec3::Y,
            curvature: DVec3::ZERO,
        };
        let kept = standing_whole(&Undercut, blocking(&f, 0.0, 6.0, 0.0, (1, 1)));
        let courses: std::collections::BTreeSet<u64> = kept.iter().map(|b| b.key.2).collect();
        let (first, last) = (courses.first().unwrap(), courses.last().unwrap());
        assert_eq!(
            (last - first + 1) as usize,
            courses.len(),
            "a gap in {courses:?}"
        );
    }

    /// Under a bridge's end a block that comes out through the rock face is left off, and what
    /// would then stand on nothing with it; one that shows whole on a ledge stays (user,
    /// 2026-12-24).
    #[test]
    fn no_block_comes_out_of_a_rock_face() {
        /// Rock below y = 0 and behind x = 0, up to `top` there.
        struct Face(f64);
        impl Rock for Face {
            fn hit(&self, _: DVec3, _: DVec3, _: f64) -> Option<DVec3> {
                None
            }
            fn solid(&self, p: DVec3) -> bool {
                p.y < 0.0 || (p.x < 0.0 && p.y < self.0)
            }
        }
        let f = Frame {
            pos: DVec3::ZERO,
            tangent: DVec3::Z,
            right: DVec3::X,
            up: DVec3::Y,
            curvature: DVec3::ZERO,
        };
        // Clear of the face, on the ground: all of it stays.
        let stack = blocking(&f, 2.0, 1.0, -0.3, (1, 1));
        assert!(stack.len() >= 6);
        let kept = standing_whole(&Face(9.0), stack.clone());
        assert_eq!(kept.len(), stack.len());
        // Across the face, high over the ground: nothing that sticks out of it is left.
        let stack = blocking(&f, 0.0, 6.0, 4.0, (1, 1));
        let kept = standing_whole(&Face(9.0), stack.clone());
        assert!(kept.len() < stack.len());
        for b in &kept {
            let (lo, hi) = (b.a.x.min(b.b.x), b.a.x.max(b.b.x));
            assert!(
                hi < 0.0 || lo >= 0.0,
                "a block from {lo} to {hi} across the face"
            );
        }
        // In the open: nothing under it, nothing stays.
        assert!(standing_whole(&Face(0.0), blocking(&f, 3.0, 6.0, 4.0, (1, 1))).is_empty());
    }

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
