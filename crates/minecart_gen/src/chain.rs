//! Supports that hand over to one another (round `yard-2`; user, 2026-12-20: the supports
//! "should all be able to transition to/from one another to create a more natural feel of just
//! grabbing onto whatever is available"). A [`Chain`] is one hollow's supports in a row, each
//! over its own stretch of track, and builds what stands where two of them meet:
//!
//! - **One frame at each change, never two.** It belongs to both supports, so the row of cross
//!   timbers under the track runs on at the same spacing and nothing marks the place.
//! - **Out of a wall onto legs:** the arm still has its inner end in the wall, and its outer end
//!   already stands on a leg ([`Chain::half_frame`]).
//! - **Onto a bridge:** its beams lie on a second cap under the first. A braced bridge is wider
//!   than a trestle, so the trestle's legs widen toward it over its last two bays.
//! - **Off a ledge:** the sleepers on the shelf become the arms; the kerb ends on the first.
//!
//! Every look here is the pane's proposal until the user has picked ([`Look`] draws the others).
//! Bevy-free (SPEC §14).

use crate::supports::{
    self, beam, bracket_under, cap, kerb_point, lean_at, legs_of, level_along, trestle,
    trestle_bay, wall_side, Built, End, Kind, Rock, Run, Stand, Storeys, CHORD, LONG_BEAM,
    SET_CAP_Y, STRUT, TRUSS_TOP, TRUSS_X,
};
use crate::timber::{
    plumb_basis, Beam, CAP_HALF, CRIB_TIMBER, GAUGE_HALF, POST_X, TIE_UNDERSIDE, TIMBER,
};
use crate::track::Frame;

/// One support of a chain, over `s0..s1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub kind: Kind,
    pub s0: f64,
    pub s1: f64,
}

impl Part {
    /// The same `by` metres further along.
    pub fn moved(self, by: f64) -> Part {
        Part {
            s0: self.s0 + by,
            s1: self.s1 + by,
            ..self
        }
    }
}

/// The ways a change is drawn, for the user to pick from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    /// One frame that belongs to both.
    #[default]
    Shared,
    /// Each support ends on a frame of its own, the two close together.
    Pair,
    /// At a bridge: the trestle keeps its width and carries the bridge on a long cap with a
    /// knee brace under either end. Elsewhere as [`Look::Shared`].
    Corbel,
    /// On a slope the cross timbers of a trestle lie along the track, each frame's counted down
    /// from its own cap, not level from frame to frame. Elsewhere as [`Look::Shared`].
    Along,
}

impl Look {
    fn shares(self) -> bool {
        matches!(self, Look::Shared | Look::Along)
    }
}

/// The girts from a tunnel's last set to a braced bridge that begins at its mouth.
const GIRT: f64 = 0.2;
/// The frame after the shared one keeps its arm in the wall while the wall is this near.
const STILL_WALL: f64 = 4.6;
/// A single leg is held off the wall at every storey while the wall is this near.
const SHORE: f64 = 7.0;
/// The kerb of a ledge is this wide.
const KERB_W: f64 = 0.26;
/// The blocks under a sleeper on a shelf lie this far to either side.
const PACK_X: f64 = 0.95;
/// In [`Look::Pair`] the two frames stand this far to either side of the change.
const PAIR_APART: f64 = 0.4;
/// The same at a bridge, whose beams reach [`HEAD_PAST`] past their head.
const HEAD_BACK: f64 = 0.9;

/// The supports of one hollow, end to end in the order they are ridden.
pub struct Chain<'a> {
    pub parts: Vec<Part>,
    pub eval: &'a dyn Fn(f64) -> Frame,
    pub rock: &'a dyn Rock,
    /// The colour key's first part.
    pub key: u64,
    pub look: Look,
    /// The arc length of the last timber set before the chain and of the first after it, where
    /// the tunnel is timbered there.
    pub sets: [Option<f64>; 2],
    /// The leftmost and the rightmost track the frames stand under, to the right of this one's
    /// middle: (0, 0) under this track alone.
    pub tracks: (f64, f64),
}

/// Something a chain builds, and the arc length it belongs to (a drawer that draws a track in
/// stretches draws each once).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub s: f64,
    pub what: What,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// Where part `.0 - 1` ends and part `.0` begins (the chain's own two ends too).
    Change(usize),
    /// Frame `.1` inside part `.0`.
    Frame(usize, u64),
    /// From frame `.1` of part `.0` to the next.
    Bay(usize, u64),
}

/// How a support holds the track, as far as its neighbour minds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// The track lies on a shelf.
    Shelf,
    /// Arms out of a wall.
    Wall,
    Legs,
    /// A bridge on long beams, and one on braced frames.
    Beams,
    Braced,
}

fn way(kind: Kind) -> Way {
    match kind {
        Kind::LedgeBare | Kind::LedgeKerb | Kind::LedgePosts => Way::Shelf,
        Kind::HalfShelf | Kind::Bracket | Kind::TimberShelf | Kind::CornerShelf => Way::Wall,
        Kind::Beams | Kind::Strutted | Kind::PierRough | Kind::PierSquared => Way::Beams,
        Kind::Framed | Kind::FramedPlain => Way::Braced,
        Kind::Trestle | Kind::Astride | Kind::Stacked(_) => Way::Legs,
    }
}

impl Way {
    fn spans(self) -> bool {
        matches!(self, Way::Beams | Way::Braced)
    }

    /// How far under the ties the cap lies that this bridge's beams rest on.
    fn seat(self) -> f64 {
        match self {
            Way::Beams => TIMBER + LONG_BEAM.1,
            Way::Braced => TIMBER + CHORD,
            _ => 0.0,
        }
    }
}

/// The arc length of the tunnel's timber sets nearest before `s0` and nearest after `s1`, where
/// `stands` says one stands: the next one or the one beyond it.
pub fn sets_beside(s0: f64, s1: f64, stands: &dyn Fn(f64) -> bool) -> [Option<f64>; 2] {
    let every = supports::FRAME_SPACING;
    let first = [(s0 / every).floor() * every, (s1 / every).ceil() * every];
    [(first[0], -every), (first[1], every)]
        .map(|(first, step)| [first, first + step].into_iter().find(|&s| stands(s)))
}

/// Whether a bridge of this kind that begins at the mouth of a timbered tunnel has a frame like
/// the tunnel's sets there.
pub fn has_portal(kind: Kind, look: Look) -> bool {
    look != Look::Pair && way(kind) == Way::Braced
}

impl Chain<'_> {
    /// Everything it builds, in order.
    pub fn slots(&self) -> Vec<Slot> {
        let mut out = Vec::new();
        for (i, part) in self.parts.iter().enumerate() {
            let (pitch, n) = self.run(i).pitch();
            let at = |k: u64| part.s0 + k as f64 * pitch;
            for k in 0..n {
                out.push(Slot {
                    s: at(k),
                    what: if k == 0 {
                        What::Change(i)
                    } else {
                        What::Frame(i, k)
                    },
                });
                out.push(Slot {
                    s: at(k),
                    what: What::Bay(i, k),
                });
            }
        }
        if let Some(last) = self.parts.last() {
            out.push(Slot {
                s: last.s1,
                what: What::Change(self.parts.len()),
            });
        }
        out
    }

    /// The timber of one slot.
    pub fn build(&self, what: What) -> Built {
        let mut out = match what {
            What::Change(j) => self.change(j),
            What::Frame(i, k) => self.frame(i, k),
            What::Bay(i, k) => self.bay(i, k),
        };
        out.beams = supports::spliced(out.beams);
        out
    }

    /// All of it.
    pub fn all(&self) -> Built {
        let mut out = Built::new();
        for slot in self.slots() {
            out.add(self.build(slot.what));
        }
        out
    }

    fn run(&self, i: usize) -> Run<'_> {
        let part = self.parts[i];
        Run {
            kind: part.kind,
            s0: part.s0,
            s1: part.s1,
            eval: self.eval,
            rock: self.rock,
            // Apart from the other parts' own: a drawer gives one number a track.
            key: self.key.wrapping_mul(64).wrapping_add(i as u64),
        }
    }

    /// The ways on either side of change `j`.
    fn sides(&self, j: usize) -> [Option<Way>; 2] {
        let at = |i: Option<usize>| i.and_then(|i| self.parts.get(i)).map(|p| way(p.kind));
        [at(j.checked_sub(1)), at(Some(j))]
    }

    fn key(&self, j: usize) -> (u64, u64) {
        (self.key.wrapping_mul(64).wrapping_add(63), j as u64)
    }

    /// The bridge at change `j`, if one ends there on something other than rock.
    fn bridge_at(&self, j: usize) -> Option<Way> {
        let sides = self.sides(j);
        if sides.iter().any(Option::is_none) {
            return None;
        }
        // (The lower seat, should two bridges meet.)
        sides
            .into_iter()
            .flatten()
            .filter(|w| w.spans())
            .max_by(|a, b| a.seat().total_cmp(&b.seat()))
    }

    /// What a trestle's frame at change `j` stands on.
    fn stand_at(&self, j: usize) -> Stand {
        match self.bridge_at(j) {
            Some(Way::Braced) if self.look.shares() => Stand {
                legs: vec![-TRUSS_X, TRUSS_X],
                cap: (-TRUSS_X - 0.3, TRUSS_X + 0.3),
                drop: Way::Braced.seat(),
            },
            Some(Way::Braced) => Stand {
                cap: (-TRUSS_X - 0.3, TRUSS_X + 0.3),
                drop: Way::Braced.seat(),
                ..Stand::plain()
            },
            Some(bridge) => Stand {
                drop: bridge.seat(),
                ..Stand::plain()
            },
            None => self.plain(),
        }
    }

    /// The side the wall is on at change `j`, where one support is on arms and the other on
    /// legs and the wall is in reach.
    fn half_at(&self, j: usize) -> Option<f64> {
        let sides = self.sides(j);
        let meets = sides.contains(&Some(Way::Legs)) && sides.contains(&Some(Way::Wall));
        if !meets || self.look == Look::Pair {
            return None;
        }
        let s = self.parts[j].s0;
        wall_side(&(self.eval)(s), self.rock).map(|(side, _)| side)
    }

    /// What stands at frame `k` of the trestle `i` (its two ends too): its legs, and the side
    /// its arm goes into the wall on.
    fn stand(&self, i: usize, k: u64) -> (Stand, Option<f64>) {
        let (pitch, n) = self.run(i).pitch();
        let half = |side: f64| Stand {
            legs: vec![-side * POST_X],
            ..Stand::plain()
        };
        for (j, from) in [(i, k), (i + 1, n - k)] {
            if from == 0 {
                return match self.half_at(j) {
                    Some(side) => (half(side), Some(side)),
                    None => (self.stand_at(j), None),
                };
            }
            if from != 1 || n < 3 || !self.look.shares() {
                continue;
            }
            if let Some(side) = self.half_at(j) {
                let f = (self.eval)(self.parts[i].s0 + k as f64 * pitch);
                if wall_side(&f, self.rock).is_some_and(|(s, d)| s == side && d < STILL_WALL) {
                    return (half(side), Some(side));
                }
            }
            if self.bridge_at(j) == Some(Way::Braced) {
                let x = (POST_X + TRUSS_X) * 0.5;
                return (
                    Stand {
                        legs: vec![-x, x],
                        cap: (-x - TIMBER * 0.5, x + TIMBER * 0.5),
                        drop: 0.0,
                    },
                    None,
                );
            }
        }
        (self.plain(), None)
    }

    /// What its trestles' ordinary frames stand on.
    fn plain(&self) -> Stand {
        Stand::under(self.tracks.0, self.tracks.1)
    }

    fn storeys(&self, i: usize) -> Storeys {
        if self.look == Look::Along {
            Storeys::DOWN
        } else {
            self.run(i).storeys()
        }
    }

    /// One frame of the trestle `i`.
    fn legs(&self, i: usize, k: u64, key: (u64, u64)) -> Built {
        let run = self.run(i);
        let f = run.at(k);
        match self.stand(i, k) {
            (stand, Some(side)) => self.half_frame(&f, side, &stand, self.storeys(i), key),
            (stand, None) if stand == Stand::plain() && self.look != Look::Along => {
                run.frame_unspliced(k)
            }
            (stand, None) => trestle(&f, self.rock, key, self.storeys(i), true, None, &stand),
        }
    }

    /// Half out of the wall, half on a leg: the arm of a bracket whose outer end stands on a
    /// leg down to the floor in place of the strut, a knee between the two, and at every storey
    /// a timber from the leg to the wall.
    fn half_frame(
        &self,
        f: &Frame,
        side: f64,
        stand: &Stand,
        storeys: Storeys,
        key: (u64, u64),
    ) -> Built {
        let mut out = bracket_under(f, self.rock, key, 0.0, CAP_HALF);
        // (The arm alone: the strut's work is the leg's.)
        out.beams.truncate(1);
        out.feet.truncate(1);
        out.sound = true;
        out.add(trestle(f, self.rock, key, storeys, false, None, stand));
        let Ok(legs) = legs_of(f, self.rock, stand, lean_at(f, self.rock)) else {
            return out;
        };
        let Some(Some(leg)) = legs.first() else {
            return out;
        };
        let (right, up) = plumb_basis(f.tangent);
        let along = level_along(f);
        if leg.deep > 2.0 {
            let knee = 1.0;
            out.beams.push(beam(
                leg.at(knee),
                leg.top + f.right * (side * knee) + f.up * 0.1,
                along,
                CRIB_TIMBER,
                CRIB_TIMBER,
                (key.0, key.1, 8),
            ));
        }
        for (n, d) in storeys.under(leg.top.y, leg.deep).into_iter().enumerate() {
            let from = leg.at(d);
            if let Some((_, foot)) = supports::anchor(self.rock, from, right * side, SHORE) {
                out.beams.push(beam(
                    from - right * (side * TIMBER),
                    foot,
                    up,
                    STRUT,
                    STRUT,
                    (key.0, key.1, 200 + n as u64),
                ));
                out.feet.push(foot);
            }
        }
        out
    }

    /// Frame `k` inside part `i`.
    fn frame(&self, i: usize, k: u64) -> Built {
        let run = self.run(i);
        match way(run.kind) {
            Way::Legs => self.legs(i, k, (run.key, k)),
            Way::Shelf => {
                // (A kerb laid on the sleepers' ends needs no stakes.)
                let edge = if run.kind == Kind::LedgeKerb && self.look != Look::Pair {
                    Built::new()
                } else {
                    run.frame_unspliced(k)
                };
                self.sleeper(&run.at(k), (run.key, k), edge)
            }
            _ => run.frame_unspliced(k),
        }
    }

    /// The side the ledge `i` drops off on: where most of its frames find an edge.
    fn open_side(&self, i: usize) -> Option<f64> {
        let run = self.run(i);
        let sum: f64 = (0..=run.pitch().1)
            .filter_map(|k| {
                let f = run.at(k);
                kerb_point(&f, self.rock).map(|p| (p - f.pos).dot(f.right).signum())
            })
            .sum();
        (sum != 0.0).then(|| sum.signum())
    }

    /// On a shelf in a hollow: a sleeper across under the ties, and what the ledge's kind has
    /// at its edge.
    fn sleeper(&self, f: &Frame, key: (u64, u64), edge: Built) -> Built {
        let mut out = edge;
        out.beams.push(cap(f, CAP_HALF, (key.0, key.1, 1)));
        // Packed up with blocks where the shelf lies lower.
        let top = TIE_UNDERSIDE - TIMBER;
        // (A kerb that lies on the rock is as near as 1.2 m.)
        let x = if self.look == Look::Pair { 0.6 } else { PACK_X };
        for x in [-x, x] {
            if let Some(g) = supports::ground(self.rock, f, x).filter(|g| *g < top - 0.05) {
                if g > -supports::LOW_FLOOR {
                    out.beams.extend(supports::blocking(f, x, top, g, key));
                }
            }
        }
        out
    }

    /// What stands where part `j - 1` ends and part `j` begins.
    fn change(&self, j: usize) -> Built {
        let key = self.key(j);
        let (i, k) = if j == self.parts.len() {
            (j - 1, self.run(j - 1).pitch().1)
        } else {
            (j, 0)
        };
        let f = self.run(i).at(k);
        let sides = self.sides(j);
        let [Some(a), Some(b)] = sides else {
            // The chain's own end, on rock.
            let run = self.run(i);
            let mut out = self.frame(i, k);
            if way(run.kind) == Way::Braced && self.runs_out(usize::from(j > 0)) {
                out.add(self.portal(&f, usize::from(j > 0), key));
            }
            return out;
        };
        if let Some(bridge) = self.bridge_at(j) {
            // The bridge's own cross timber on its beams, and the beams on the support's head.
            let mut out = Built::new();
            let half = match bridge {
                Way::Braced => TRUSS_X + CHORD * 0.5 + 0.1,
                // (No wider than its two beams carry.)
                _ => GAUGE_HALF + LONG_BEAM.0 * 0.5 + 0.3,
            };
            out.beams.push(cap(&f, half, (key.0, key.1, 9)));
            let other = if a.spans() { b } else { a };
            if self.look == Look::Pair && !other.spans() {
                // The other support's own last frame as well, a little back from the bridge's.
                let (i, by) = if a.spans() {
                    (j, HEAD_BACK)
                } else {
                    (j - 1, -HEAD_BACK)
                };
                let near = |s: f64| (self.eval)(s + by);
                let own = Run {
                    eval: &near,
                    ..self.run(i)
                };
                out.add(own.frame_unspliced(if i == j { 0 } else { own.pitch().1 }));
            }
            if other == Way::Wall {
                let reach = match bridge {
                    Way::Braced => TRUSS_X + 0.3,
                    _ => CAP_HALF,
                };
                out.add(bracket_under(&f, self.rock, key, bridge.seat(), reach));
                return out;
            }
            let stand = self.stand_at(j);
            let storeys = self.storeys(i);
            out.add(trestle(&f, self.rock, key, storeys, true, None, &stand));
            if self.look == Look::Corbel && bridge == Way::Braced {
                out.add(self.knees(&f, &stand, key));
            }
            return out;
        }
        if self.look == Look::Pair && a != b {
            // Each its own, close together.
            let mut out = Built::new();
            for (i, by) in [(j - 1, -PAIR_APART), (j, PAIR_APART)] {
                let run = self.run(i);
                let near = |s: f64| (self.eval)(s + by);
                let own = Run {
                    eval: &near,
                    ..self.run(i)
                };
                let k = if i == j { 0 } else { run.pitch().1 };
                let mut built = own.frame_unspliced(k);
                if way(run.kind) == Way::Shelf {
                    built = self.sleeper(&own.at(k), (run.key, k), built);
                }
                out.add(built);
            }
            return out;
        }
        match (a, b) {
            (Way::Legs, _) => self.legs(j - 1, self.run(j - 1).pitch().1, key),
            (_, Way::Legs) => self.legs(j, 0, key),
            // The sleeper that is the first arm: with no room for a strut under it, it still lies
            // on the shelf's end.
            (Way::Shelf, Way::Wall) | (Way::Wall, Way::Shelf) => {
                let (run, k) = if a == Way::Shelf {
                    (self.run(j), 0)
                } else {
                    let run = self.run(j - 1);
                    let n = run.pitch().1;
                    (run, n)
                };
                let arm = run.frame_unspliced(k);
                if arm.beams.len() > 1 {
                    arm
                } else {
                    self.sleeper(&f, key, Built::new())
                }
            }
            _ => {
                // Two kinds out of one wall: the frame of the one that stands here.
                let own = self.run(j).frame_unspliced(0);
                if own.sound {
                    own
                } else {
                    let run = self.run(j - 1);
                    run.frame_unspliced(run.pitch().1)
                }
            }
        }
    }

    /// The knee braces of [`Look::Corbel`]: from each leg out under the cap's end.
    fn knees(&self, f: &Frame, stand: &Stand, key: (u64, u64)) -> Built {
        let mut out = Built::new();
        let Ok(legs) = legs_of(f, self.rock, stand, lean_at(f, self.rock)) else {
            return out;
        };
        for (i, (side, leg)) in [-1.0f64, 1.0].into_iter().zip(legs).enumerate() {
            let Some(leg) = leg.filter(|l| l.deep > 1.5) else {
                continue;
            };
            out.beams.push(beam(
                leg.at(1.0),
                leg.top + f.right * (side * (TRUSS_X - POST_X)) + f.up * 0.1,
                level_along(f),
                CRIB_TIMBER,
                CRIB_TIMBER,
                (key.0, key.1, 70 + i as u64),
            ));
        }
        out
    }

    /// Whether the tunnel's sets run out on to a bridge at this end of the chain.
    fn runs_out(&self, end: usize) -> bool {
        self.look != Look::Pair && self.sets[end].is_some()
    }

    /// Where a timbered drift opens onto a braced bridge: the bridge's first frame is a set
    /// like the tunnel's, and the tunnel's girts run on to it.
    fn portal(&self, f: &Frame, end: usize, key: (u64, u64)) -> Built {
        let mut out = Built::new();
        let set = self.sets[end].map(self.eval);
        for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
            let i = i as u64;
            let base = f.pos + f.right * (side * TRUSS_X);
            out.beams.push(beam(
                base + f.up * (TIE_UNDERSIDE - TIMBER),
                base + f.up * (SET_CAP_Y - TIMBER * 0.5),
                f.right,
                TIMBER,
                TIMBER,
                (key.0, key.1, 30 + i),
            ));
            if let Some(set) = &set {
                let (right, up) = crate::density::level_basis(set.tangent);
                let y = SET_CAP_Y - TIMBER * 0.5 - GIRT * 0.5;
                let (a, b) = (set.pos + right * (side * TRUSS_X) + up * y, base + f.up * y);
                let dir = (b - a).normalize_or_zero();
                out.beams.push(beam(
                    a + dir * (TIMBER * 0.5),
                    b - dir * (TIMBER * 0.5),
                    f.up,
                    GIRT,
                    GIRT,
                    (key.0, key.1, 32 + i),
                ));
            }
        }
        let c = f.pos + f.up * SET_CAP_Y;
        let half = TRUSS_X + TIMBER * 0.5;
        out.beams.push(beam(
            c - f.right * half,
            c + f.right * half,
            f.up,
            TIMBER,
            TIMBER,
            (key.0, key.1, 2),
        ));
        out
    }

    /// From frame `k` to the next of part `i`.
    fn bay(&self, i: usize, k: u64) -> Built {
        let run = self.run(i);
        let n = run.pitch().1;
        let (f0, f1) = (run.at(k), run.at(k + 1));
        match way(run.kind) {
            Way::Legs if run.kind == Kind::Trestle => {
                let (a, b) = (self.stand(i, k).0, self.stand(i, k + 1).0);
                let mut out = Built::new();
                out.beams = trestle_bay(
                    (&f0, &a),
                    (&f1, &b),
                    self.rock,
                    (run.key, k),
                    self.storeys(i).level,
                );
                out
            }
            Way::Beams | Way::Braced => {
                let ends = [i, i + 1].map(|j| {
                    if self.bridge_at(j).is_some() {
                        End::Head
                    } else {
                        End::Rock
                    }
                });
                let mut out = run.bay_between(k, ends);
                if way(run.kind) == Way::Braced {
                    // Out of a timbered drift the top beams begin at its last set.
                    for (end, at) in [(0, 0), (1, n - 1)] {
                        let outer = if end == 0 {
                            i == 0
                        } else {
                            i + 1 == self.parts.len()
                        };
                        if k == at && outer && self.runs_out(end) && n >= 3 {
                            out.beams.extend([-1.0f64, 1.0].map(|side| {
                                let top = |f: &Frame| {
                                    f.pos + f.right * (side * TRUSS_X) + f.up * TRUSS_TOP
                                };
                                beam(
                                    top(&f0),
                                    top(&f1),
                                    f0.up,
                                    CHORD,
                                    CHORD,
                                    (run.key, k, 58 + (side > 0.0) as u64),
                                )
                            }));
                        }
                    }
                }
                out
            }
            Way::Shelf if self.look == Look::Pair => run.bay_unspliced(k, [End::Rock; 2]),
            Way::Shelf => {
                let mut out = Built::new();
                if run.kind == Kind::LedgeBare {
                    return out;
                }
                // The kerb: straight along the open side, lying on the sleepers' ends and on that
                // of the first arm, which is in line with them.
                let Some(open) = self.open_side(i) else {
                    return out;
                };
                let at = |f: &Frame, past: f64| {
                    f.pos
                        + f.up * (TIE_UNDERSIDE + TIMBER * 0.5)
                        + f.right * (open * CAP_HALF)
                        + f.tangent * past
                };
                let past = |j: usize, end: bool| {
                    let to_arm = self.sides(j).contains(&Some(Way::Wall));
                    if end && to_arm {
                        TIMBER * 0.5
                    } else {
                        0.0
                    }
                };
                out.beams.push(beam(
                    at(&f0, -past(i, k == 0)),
                    at(&f1, past(i + 1, k + 1 == n)),
                    f0.up,
                    KERB_W,
                    TIMBER,
                    (run.key, k, 40),
                ));
                out
            }
            _ => run.bay_unspliced(k, [End::Rock; 2]),
        }
    }
}

/// How much of the smaller of two timbers lies more than [`TOUCH`] inside the other, cubic
/// metres (for the tests: timber through timber, at whatever angle the two cross).
pub fn overlap(a: &Beam, b: &Beam) -> f64 {
    let size = |q: &Beam| q.w * q.h * q.len();
    let (small, big) = if size(a) <= size(b) { (a, b) } else { (b, a) };
    let axes = |q: &Beam| {
        let d = (q.b - q.a).normalize_or_zero();
        let u = (q.up - d * q.up.dot(d)).normalize_or_zero();
        [d, u, d.cross(u)]
    };
    let half = |q: &Beam| [q.len() * 0.5, q.h * 0.5, q.w * 0.5];
    let (sa, ba) = (axes(small), axes(big));
    let (sh, bh) = (half(small), half(big));
    let from = (small.a + small.b) * 0.5 - (big.a + big.b) * 0.5;
    // Apart along one of the big one's sides.
    for k in 0..3 {
        let reach: f64 = (0..3).map(|j| sh[j] * sa[j].dot(ba[k]).abs()).sum();
        if from.dot(ba[k]).abs() > reach + bh[k] - TOUCH {
            return 0.0;
        }
    }
    const ACROSS: usize = 6;
    let along = (small.len() / 0.05).ceil().max(1.0) as usize;
    let at = |i: usize, n: usize, h: f64| ((i as f64 + 0.5) / n as f64 * 2.0 - 1.0) * h;
    let mut inside = 0usize;
    for i in 0..along {
        let c = from + sa[0] * at(i, along, sh[0]);
        for j in 0..ACROSS {
            for k in 0..ACROSS {
                let r = c + sa[1] * at(j, ACROSS, sh[1]) + sa[2] * at(k, ACROSS, sh[2]);
                inside += usize::from((0..3).all(|m| r.dot(ba[m]).abs() < bh[m] - TOUCH));
            }
        }
    }
    size(small) * inside as f64 / (along * ACROSS * ACROSS) as f64
}
/// Timbers that lie against each other may sink this far into each other, metres.
pub const TOUCH: f64 = 0.02;

#[cfg(test)]
mod tests {
    use super::*;
    use glam::DVec3;

    /// Two timbers through each other are seen at every angle, and two that lie on each other
    /// are not.
    #[test]
    fn timber_through_timber_is_seen_at_every_angle() {
        let stick = |angle: f64, at: DVec3| {
            let d = DVec3::new(angle.cos(), 0.0, angle.sin()) * 2.0;
            beam(at - d, at + d, DVec3::Y, 0.3, 0.3, (0, 0, 0))
        };
        let one = stick(0.0, DVec3::ZERO);
        for deg in [0.0, 5.0, 10.0, 30.0, 60.0, 90.0] {
            let v = overlap(&one, &stick(f64::to_radians(deg), DVec3::ZERO));
            assert!(v > 0.015, "crossing at {deg} degrees: {v:.3}");
            let v = overlap(&one, &stick(f64::to_radians(deg), DVec3::Y * 0.15));
            assert!(v > 0.008, "half into each other at {deg} degrees: {v:.3}");
            let v = overlap(&one, &stick(f64::to_radians(deg), DVec3::Y * 0.29));
            assert!(v == 0.0, "one on the other at {deg} degrees: {v:.3}");
        }
        let post = beam(DVec3::Y * -1.0, DVec3::Y, DVec3::X, 0.3, 0.3, (0, 0, 0));
        assert!(overlap(&one, &post) > 0.015);
    }
}
