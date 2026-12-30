//! Track graph types (SPEC §5.1) and the `Track`: the live segments the cart can still ride.
//!
//! R1–R3 only needed a linear chain. Since R5 the track is a small tree ahead of the cart: at a
//! `Switch` node two branch segments start at the same arc length (the frog) and separate; both
//! are planned to the horizon, and once the cart chooses one the other is cut to a fixed
//! **stub** that stays in the graph (and in the renderer) but is never ridden. Arc length `s` is
//! always measured along the path from the run start, so the two branches of a switch share the
//! same `s` range; `segment_at` / `eval` only answer for the path the cart is committed to and
//! fall back to the **default route** past an unresolved frog (the camera's look-ahead target
//! before a choice; the mean of the branches until the user's 2026-12-15 decision: the cart
//! never rides an average).

use glam::DVec3;

use super::piece::Piece;
use super::turtle::{Frame, Sample};
use crate::tnt::TntCart;

/// Predicted speed band at a point of the plan (SPEC §5.3): `lo` is an un-braked cart on four
/// wheels with no lean, `hi` a cart on two wheels with zero scrub.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Band {
    pub lo: f64,
    pub hi: f64,
}

/// Branch kinds (SPEC §5.4). `Trunk` is any segment that is not inside a branch's run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum BranchKind {
    #[default]
    Trunk,
    /// Calm, few gems.
    Safe,
    /// Many gems, more hazards.
    Rich,
    /// Steep, tight.
    Fast,
    /// Dead end or collapsed track (the dead end itself arrives in R6; until then it rides like
    /// `Fast`).
    Trap,
}

impl BranchKind {
    pub fn name(self) -> &'static str {
        match self {
            BranchKind::Trunk => "trunk",
            BranchKind::Safe => "Safe",
            BranchKind::Rich => "Rich",
            BranchKind::Fast => "Fast",
            BranchKind::Trap => "Trap",
        }
    }
}

/// Which branch of a switch (seen from the cart: left = positive yaw).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    /// Yaw sign of the branch (+1 left, −1 right), the `side` of its [`Piece::Fork`].
    pub fn sign(self) -> f64 {
        match self {
            Side::Left => 1.0,
            Side::Right => -1.0,
        }
    }

    pub fn other(self) -> Side {
        match self {
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        }
    }

    /// Lateral sign in the track frame (+1 right, −1 left), the opposite of [`Self::sign`].
    pub fn x_sign(self) -> f64 {
        -self.sign()
    }

    pub fn name(self) -> &'static str {
        match self {
            Side::Left => "left",
            Side::Right => "right",
        }
    }
}

/// What the planner knows about a segment (SPEC §5.3), for the HUD, the gizmos and the tests.
/// Default (all zero / `None`) for hand-built tracks.
/// The tallest flight the planner checked on an airtime piece (`v_hi` with the 10 % margin):
/// where it lifts off, at what speed and under what gravity, so the density field can replay
/// it with [`crate::track::simulate_flight_path`] and raise the tunnel over it.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct FlightTop {
    pub s_lift: f64,
    pub v: f64,
    pub gravity: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct SegmentInfo {
    /// Running index along the path from the run start (0 = first segment). The two branches of
    /// a switch share an index.
    pub index: u64,
    /// Difficulty `d(dist)` at the segment start.
    pub d: f64,
    /// `friction_scale(d)` the sim applies on this segment.
    pub friction_scale: f64,
    pub band_start: Band,
    pub band_end: Band,
    /// Survivable speed window `[v_min, v_max]` at the tightest point of a turning piece
    /// (the sample with the largest curvature, at arc length `window_s`, where the predicted
    /// band is `window_band`).
    pub window: Option<(f64, f64)>,
    pub window_s: f64,
    pub window_band: Band,
    /// Predicted lift-off and landing arc lengths at `v_hi` on an airtime piece.
    pub flight: Option<(f64, f64)>,
    /// The tallest predicted flight, for the carve (see [`FlightTop`]).
    pub flight_top: Option<FlightTop>,
    /// True when the planner had to fall back to an unchecked piece (should never happen).
    pub forced: bool,
    /// The branch kind whose parameter ranges this segment was drawn with (SPEC §5.4).
    pub kind: BranchKind,
    /// Richness `ρ ∈ [0, 1]` (SPEC §7.4): gem and hazard density, from R6 / R13 on.
    pub rho: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SegmentId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Continue,
    /// 1 → 2 (R5). The frog: the two branch segments start here.
    Switch,
    /// 2 → 1: the track ends on another that runs on (a change of lane on a [`super::Sheet`]).
    Merge,
    /// Rails end: the closed end of a stub (R5) or a Trap dead end (R6).
    DeadEnd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Node {
    pub id: NodeId,
    pub kind: NodeKind,
}

/// A route out of a switch: every switch offers a subset of these (SPEC §5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Route {
    Left,
    Straight,
    Right,
}

impl Route {
    pub const ALL: [Route; 3] = [Route::Left, Route::Straight, Route::Right];

    /// Yaw sign of the route's fork piece (+1 left, −1 right, 0 straight).
    pub fn sign(self) -> f64 {
        match self {
            Route::Left => 1.0,
            Route::Straight => 0.0,
            Route::Right => -1.0,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Route::Left => "left",
            Route::Straight => "straight",
            Route::Right => "right",
        }
    }

    /// The route a lean to `side` asks for.
    pub fn of(side: Side) -> Route {
        match side {
            Side::Left => Route::Left,
            Side::Right => Route::Right,
        }
    }

    /// Stable child index of a route's first segment (`child_id(trunk, index)`).
    pub fn child_index(self) -> u64 {
        match self {
            Route::Left => 1,
            Route::Right => 2,
            Route::Straight => 3,
        }
    }
}

/// The first segment of a switch branch carries this (SPEC §5.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Branch {
    /// The switch node (the frog) this branch starts at.
    pub switch: NodeId,
    pub route: Route,
    /// The other branches' first segments (one for a two-way switch, two for a three-way).
    pub siblings: [Option<SegmentId>; 2],
    pub kind: BranchKind,
    /// The route taken with no lean: readable from the track (continuous rails, lamps).
    pub default: bool,
}

impl Branch {
    pub fn siblings(&self) -> impl Iterator<Item = SegmentId> + '_ {
        self.siblings.iter().flatten().copied()
    }
}

/// The shape of a switch (user, 2026-12-12: "as much variety as possible").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchKind {
    /// Both branches curve away from the trunk's heading (symmetric Y); the default side is
    /// drawn by hash and readable from the track dressing.
    Wye,
    /// The main line runs straight through the frog and one branch diverges; straight is the
    /// default.
    Turnout { diverging: Side },
    /// Straight through plus a branch to each side; straight is the default.
    ThreeWay,
}

impl SwitchKind {
    /// The routes this shape offers.
    pub fn routes(self) -> Vec<Route> {
        match self {
            SwitchKind::Wye => vec![Route::Left, Route::Right],
            SwitchKind::Turnout { diverging } => vec![Route::Straight, Route::of(diverging)],
            SwitchKind::ThreeWay => vec![Route::Left, Route::Straight, Route::Right],
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            SwitchKind::Wye => "wye",
            SwitchKind::Turnout { .. } => "turnout",
            SwitchKind::ThreeWay => "three-way",
        }
    }
}

/// A hazard placed on a segment (SPEC §7.2, R6). `s0..s1` is the span the hazard occupies
/// along the path; `tell_s` is where its tell begins (missing ties before a gap, the frog for a
/// dead end); `see_from_s` is the arc length from which the planner verified the tell is in line
/// of sight, `t_react(d)` before the point where the player must act at the predicted `v_hi`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hazard {
    pub kind: HazardKind,
    pub s0: f64,
    pub s1: f64,
    pub tell_s: f64,
    pub see_from_s: f64,
    /// `T_react(d)` the fairness rule used, seconds, and the predicted `v_hi` at the action point.
    pub t_react: f64,
    pub v_hi: f64,
    /// Which of its looks it wears, counted from 1 ([`RailEnd`] at a missing rail, [`Fallen`]
    /// where rocks lie on one side); 0 leaves it to the seed and the place. A look changes
    /// nothing about where the cart may be.
    pub look: u8,
}

/// How a rail ends where it is missing (round `obstacles`; the user, 2026-12-24: "mangled bits
/// of rail (maybe bent and/or broken off to the side"). Not bent down into the ground: "the
/// rails just disappear into the ground".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RailEnd {
    /// Curled off to the outside, flat.
    Curled,
    /// Snapped off: a short kinked stub, and the broken length lying beside the track.
    Broken,
}

/// The story of rocks lying on one side of a track (the user, 2026-12-24: "it should look
/// like rocks fell on the track one way or another").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fallen {
    /// A tongue of rubble from the wall: big at the back, small and low over the rail.
    Slide,
    /// A handful from the roof on and beside the one rail.
    Loose,
    /// One slab that came down flat and lies across the rail.
    Slab,
}

/// How the timber under a missing rail is damaged, where the track rides on timber (the
/// user, 2026-12-24: "make those timbers (like a trestle) look damaged along with the rail").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Damage {
    /// The long beam under the missing rail is gone with it.
    Stringer,
    /// The frames under the gap have lost their side too.
    Bent,
    /// The same, and the broken edge of the ties runs in round bites.
    Bite,
}

/// One of `n` looks for a hazard at `s0` on segment `id`: its own ([`Hazard::look`]) or, when
/// that is 0, one by the seed and the place.
pub fn look_of(look: u8, n: u64, id: u64, s0: f64) -> u64 {
    if look > 0 {
        return (look as u64 - 1) % n;
    }
    crate::rng::hash3(
        id,
        (s0 * 10.0).round() as i64 as u64,
        crate::rng::fnv1a("look"),
    ) % n
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HazardKind {
    /// One rail is missing over `s0..s1`; cross it on two wheels on the other rail (the wheels
    /// on `side` lifted). The tell is the ties going missing from `tell_s`.
    OneSidedGap { side: Side },
    /// Both rails are missing over `s0..s1` (a [`Piece::Jump`]): the cart flies from the lip at
    /// `s0` and lands past `s1`; braking hard beforehand drops it into the gap.
    FullGap,
    /// A Trap branch's collapsed end: the rails stop at `s1` under a rubble pile. The tell is
    /// the broken track from the frog (`tell_s = s0`, the branch start) onward.
    DeadEnd,
    /// A beam or rock spur on `side`'s wall over `s0..s1` (R7, SPEC §7.2): the rectangle from
    /// `inner` (unsigned distance from the centre line to its inner face) out to the wall,
    /// between `y_lo` and `y_hi` above the rail plane. The resting cart hits it; rolled by at
    /// least `phi` about the far rail (the wheels on `side` lifted) it clears it. The tell is
    /// the obstacle itself (`tell_s = s0`).
    SideObstacle {
        side: Side,
        inner: f64,
        y_lo: f64,
        y_hi: f64,
        phi: f64,
    },
    /// Something across the rails at `s0` (= `s1`) that stops the cart dead (R7): a Trap
    /// branch's buffer stop or rockfall, a few metres before its collapsed end. The tell is the
    /// Trap's broken track from the frog.
    Block { kind: BlockKind },
}

/// A side obstacle that begins below this height over the rails is rock on the rail's side,
/// above it a beam on the wall.
pub const ROCKS_BELOW: f64 = 0.4;

/// What blocks the rails at a [`HazardKind::Block`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    /// A timber-and-steel buffer stop where the rails end.
    BufferStop,
    /// Boulders spilled across the track from the collapse behind.
    Rockfall,
    /// One boulder that fell on both rails and mangled them. The hazard is where the rails
    /// leave their line; the rock's near face is [`Mangled::reach`] further on.
    Boulder(Boulder),
    /// The rails just end there, mangled, and the cart flies off (round `mine-obstacles`).
    RailsEnd(Mangled),
    /// A cart full of TNT, its near end where the hazard is (round `tnt-cart`).
    Tnt(TntCart),
}

/// A boulder on a track (round `obstacles`; the user, 2026-12-24: "it lies in the middle of
/// the track ... it tells a story of a large boulder falling hard right on the two rails,
/// would be great if it was enough to mangle those two rails").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Boulder {
    /// How wide it is, centimetres: from [`Boulder::SMALL`] (about the cart's size) to
    /// [`Boulder::BIG`] (half as big again). Larger was "a bit too large".
    pub across_cm: u16,
    pub rails: Mangled,
}

/// What the boulder did to the two rails. All three stay (the user: "creates a lot of
/// variation and options").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mangled {
    /// Driven down into the bed, both ways out from under the rock.
    Pressed,
    /// Broken short of the rock, the ends sprung up.
    Snapped,
    /// One rail ripped off its ties and thrown aside, the other humped.
    Torn,
}

impl Mangled {
    pub const ALL: [Mangled; 3] = [Mangled::Pressed, Mangled::Snapped, Mangled::Torn];

    /// How far before the rock's near face the first rail leaves its line, metres.
    pub fn reach(self) -> f64 {
        match self {
            Mangled::Pressed => 1.1,
            Mangled::Snapped => 2.65,
            Mangled::Torn => 3.6,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Mangled::Pressed => "rails driven into the bed",
            Mangled::Snapped => "rails snapped and sprung up",
            Mangled::Torn => "one rail torn off and thrown aside",
        }
    }
}

impl Boulder {
    pub const SMALL: u16 = 150;
    pub const BIG: u16 = 210;

    /// Across the track, metres.
    pub fn across(self) -> f64 {
        self.across_cm as f64 * 0.01
    }

    /// Its top over the rails, metres: 1.0 m at the smallest, 1.6 m at the largest.
    pub fn high(self) -> f64 {
        self.across() - 0.5
    }
}

impl BlockKind {
    pub fn name(self) -> &'static str {
        match self {
            BlockKind::BufferStop => "buffer stop",
            BlockKind::Rockfall => "rockfall",
            BlockKind::Boulder(_) => "boulder",
            BlockKind::RailsEnd(_) => "broken rails",
            BlockKind::Tnt(_) => "TNT cart",
        }
    }
}

impl Hazard {
    /// Something from `s0` to `s1` whose tell begins at `tell_s`, seen from there, with nothing
    /// said about how fast one comes to it.
    pub fn bare(kind: HazardKind, (s0, s1): (f64, f64), tell_s: f64, look: u8) -> Self {
        Self {
            kind,
            s0,
            s1,
            tell_s,
            see_from_s: tell_s,
            t_react: 0.0,
            v_hi: 0.0,
            look,
        }
    }

    /// The same so many metres further on.
    pub fn moved(self, by: f64) -> Self {
        Self {
            s0: self.s0 + by,
            s1: self.s1 + by,
            tell_s: self.tell_s + by,
            see_from_s: self.see_from_s + by,
            ..self
        }
    }

    /// [`Hazard::look`] for a missing rail: how its ends look and how the timber under it is
    /// damaged, each by the place if `None`.
    pub fn gap_look(ends: Option<RailEnd>, timber: Option<Damage>) -> u8 {
        if ends.is_none() && timber.is_none() {
            return 0;
        }
        1 + ends.map_or(0, |e| e as u8 + 1) + 3 * timber.map_or(0, |t| t as u8 + 1)
    }

    /// How the two ends of a missing rail look: its own look, or one by the place
    /// ([`Segment::place_seed`]).
    pub fn rail_end(&self, place: u64) -> RailEnd {
        let own = self.look.saturating_sub(1) % 3;
        match look_of(own, 2, place, self.s0) {
            0 => RailEnd::Curled,
            _ => RailEnd::Broken,
        }
    }

    /// How the timber under a missing rail is damaged, where there is any.
    pub fn damage(&self, place: u64) -> Damage {
        let own = self.look.saturating_sub(1) / 3;
        match look_of(own, 3, place ^ crate::rng::fnv1a("timber"), self.s0) {
            0 => Damage::Stringer,
            1 => Damage::Bent,
            _ => Damage::Bite,
        }
    }

    pub fn name(&self) -> &'static str {
        match self.kind {
            HazardKind::OneSidedGap { side: Side::Left } => "gap left",
            HazardKind::OneSidedGap { side: Side::Right } => "gap right",
            HazardKind::FullGap => "full gap",
            HazardKind::DeadEnd => "dead end",
            HazardKind::SideObstacle {
                side: Side::Left, ..
            } => "beam left",
            HazardKind::SideObstacle {
                side: Side::Right, ..
            } => "beam right",
            HazardKind::Block {
                kind: BlockKind::BufferStop,
            } => "buffer stop",
            HazardKind::Block {
                kind: BlockKind::Rockfall,
            } => "rockfall",
            HazardKind::Block {
                kind: BlockKind::Boulder(_),
            } => "boulder",
            HazardKind::Block {
                kind: BlockKind::RailsEnd(_),
            } => "broken rails",
            HazardKind::Block {
                kind: BlockKind::Tnt(_),
            } => "TNT cart",
        }
    }

    /// The obstacle rectangle of a side obstacle in the cross-section (SPEC §7.2), `None` for
    /// every other kind. It reaches `outer` metres from the centre line, into the wall.
    pub fn obstacle_rect(&self, outer: f64) -> Option<super::section::Rect> {
        match self.kind {
            HazardKind::SideObstacle {
                side,
                inner,
                y_lo,
                y_hi,
                ..
            } => Some(super::section::obstacle_rect(
                side.x_sign(),
                inner,
                outer,
                y_lo,
                y_hi,
            )),
            _ => None,
        }
    }

    /// Whether this is rock fallen on one rail (a side obstacle low enough for the lifted
    /// wheels to pass over), not a beam on the wall.
    pub fn is_fallen_rocks(&self) -> bool {
        matches!(self.kind, HazardKind::SideObstacle { y_lo, .. } if y_lo < ROCKS_BELOW)
    }

    /// The boulder here, if this is one.
    pub fn boulder(&self) -> Option<Boulder> {
        match self.kind {
            HazardKind::Block {
                kind: BlockKind::Boulder(b),
            } => Some(b),
            _ => None,
        }
    }

    /// The cart full of TNT here, if this is one.
    pub fn tnt(&self) -> Option<TntCart> {
        match self.kind {
            HazardKind::Block {
                kind: BlockKind::Tnt(t),
            } => Some(t),
            _ => None,
        }
    }

    /// How the rails look that just end here, if they do.
    pub fn rails_end(&self) -> Option<Mangled> {
        match self.kind {
            HazardKind::Block {
                kind: BlockKind::RailsEnd(m),
            } => Some(m),
            _ => None,
        }
    }

    /// The side a one-sided gap or side obstacle is on (`None` for the others).
    pub fn side(&self) -> Option<Side> {
        match self.kind {
            HazardKind::OneSidedGap { side } | HazardKind::SideObstacle { side, .. } => Some(side),
            _ => None,
        }
    }

    /// Is `s` within the span where a side obstacle or a block can touch the cart (the span
    /// plus half a cart length each way)?
    pub fn touches(&self, s: f64) -> bool {
        let half = super::section::CART_LENGTH * 0.5;
        s >= self.s0 - half && s <= self.s1 + half
    }

    /// Where the player must have acted: the start of the gap, or the frog for a dead end.
    pub fn act_s(&self) -> f64 {
        self.s0
    }

    /// How far before the action point the tell was in view, metres.
    pub fn tell_dist(&self) -> f64 {
        self.act_s() - self.see_from_s
    }

    pub fn contains(&self, s: f64) -> bool {
        s >= self.s0 && s < self.s1
    }
}

/// Which rails exist at a point of the track (R6). Both are present everywhere there is no gap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RailsAt {
    pub left: bool,
    pub right: bool,
}

impl RailsAt {
    pub const BOTH: RailsAt = RailsAt {
        left: true,
        right: true,
    };
    pub const NONE: RailsAt = RailsAt {
        left: false,
        right: false,
    };
}

/// Whether a segment is drawn (and carved), ridden, or both as nearly all are. Where tracks run
/// side by side ([`super::Sheet`]) the two are laid apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Show {
    #[default]
    Both,
    /// A track of a sheet: drawn and carved, never under the cart.
    Drawn,
    /// The way of the cart over a sheet: never drawn or carved. When a choice goes another
    /// way it is dropped whole, since the track it lay on stays.
    Ridden,
}

/// Timber sets that each stand over all the tracks of a sheet: where along the track, and how
/// far to the right the leftmost and the rightmost of the tracks lie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WideSets {
    pub s0: f64,
    pub s1: f64,
    pub x0: f64,
    pub x1: f64,
}

/// One piece of track: a sampled run of frames between two nodes.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub id: SegmentId,
    pub piece: Piece,
    /// Samples from `s_start()` to `s_end()`, spaced [`crate::SAMPLE_SPACING`] apart except for a
    /// possibly shorter final interval.
    pub samples: Vec<Sample>,
    pub start_node: Node,
    pub end_node: Node,
    pub info: SegmentInfo,
    /// The segment this one continues from (`None` for the first segment of a run).
    pub parent: Option<SegmentId>,
    /// Set on the first segment of each switch branch.
    pub branch: Option<Branch>,
    /// A cut-off unchosen branch: rendered, kept in the clearance hash, never ridden.
    pub stub: bool,
    pub show: Show,
    /// The wide timber sets this track of a sheet carries for all of them.
    pub sets: Option<WideSets>,
    /// The level crossing on this segment.
    pub crossed: Option<Crossed>,
    /// The segments that run together with this one without a switch the cart could take: a
    /// connecting curve and the line it joins, counted alike where they meet.
    pub joins: Vec<SegmentId>,
    /// Hazards on this segment (SPEC §7.2, R6), in `s0` order.
    pub hazards: Vec<Hazard>,
    /// Whether the piece rode on timber (not the ballast bed) before it was cut short: set by
    /// [`Self::truncate_at`], so a stub keeps the carry its rock was carved with even when the
    /// cut removed its steep or banked part (`density::segment_timbered` reads it).
    pub timbered_before_cut: Option<bool>,
    /// The piece touches a hall of the layout or ends within
    /// [`crate::density::HALL_TIMBER_REACH`] of one by arc length (set by the planner): it
    /// rides on timber whatever its grade.
    pub near_hall: bool,
}

/// Where another line runs across this one at the same height (a level crossing).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossed {
    /// This line's arc length in the middle of the crossing.
    pub s: f64,
    /// The other line's there.
    pub other_s: f64,
    /// How far to the right the other line heads from this one, radians (negative: left).
    pub angle: f64,
    /// Whether it is this line's rails that run on; the other's end against them. Exactly one
    /// of the two lines has it, and draws what they share.
    pub main: bool,
    /// Whether it is this line's ties that run on, and the other's that stop beside them. Again
    /// exactly one of the two has it, see [`Self::ties_run`].
    pub ties: bool,
}

impl Crossed {
    /// Whether the ties of a line heading `own` run on where it crosses one heading `other` at
    /// `pos`: by the seed and the place, never by which of the two the cart is on or which way
    /// it rides (user, 2026-12-23: "one direction or the other based on the seed/location").
    pub fn ties_run(seed: u64, pos: DVec3, own: DVec3, other: DVec3) -> bool {
        // The two as lines on the map, without a front or a back.
        let axis = |t: DVec3| t.x.atan2(t.z).rem_euclid(std::f64::consts::PI);
        let place = [pos.x, pos.y, pos.z].iter().fold(0x7469_6573, |h, v| {
            crate::rng::hash3(seed, h, v.round() as i64 as u64)
        });
        (place & 1 == 0) == (axis(own) < axis(other))
    }
}

impl Segment {
    /// A hash of the geometry (piece and quantised sample positions), for the determinism tests
    /// (SPEC §14) and the golden seed list.
    pub fn geometry_hash(&self) -> u64 {
        let mut h = crate::rng::fnv1a(self.piece.name());
        let mut mix = |x: f64| {
            let q = (x * 1e5).round() as i64;
            h = crate::rng::mix64(h ^ q as u64);
        };
        for smp in &self.samples {
            mix(smp.s);
            mix(smp.frame.pos.x);
            mix(smp.frame.pos.y);
            mix(smp.frame.pos.z);
            mix(smp.frame.up.x);
            mix(smp.frame.up.y);
            mix(smp.frame.up.z);
        }
        for hz in &self.hazards {
            mix(crate::rng::fnv1a(hz.name()) as f64 / 1e9);
            mix(hz.s0);
            mix(hz.s1);
            if let HazardKind::SideObstacle {
                inner,
                y_lo,
                y_hi,
                phi,
                ..
            } = hz.kind
            {
                mix(inner);
                mix(y_lo);
                mix(y_hi);
                mix(phi);
            }
        }
        h
    }

    /// Which rails exist at `s` on this segment (R6 gaps). Past a `DeadEnd` end there are none.
    pub fn rails_at(&self, s: f64) -> RailsAt {
        let mut rails = RailsAt::BOTH;
        for hz in &self.hazards {
            if !hz.contains(s) {
                continue;
            }
            match hz.kind {
                HazardKind::OneSidedGap { side: Side::Left } => rails.left = false,
                HazardKind::OneSidedGap { side: Side::Right } => rails.right = false,
                HazardKind::FullGap => rails = RailsAt::NONE,
                HazardKind::DeadEnd
                | HazardKind::SideObstacle { .. }
                | HazardKind::Block { .. } => {}
            }
        }
        rails
    }

    /// The rails stop at this segment's end (a Trap's collapsed end, or a cut stub).
    pub fn ends_dead(&self) -> bool {
        self.end_node.kind == NodeKind::DeadEnd
    }

    pub fn s_start(&self) -> f64 {
        self.samples[0].s
    }

    pub fn s_end(&self) -> f64 {
        self.samples[self.samples.len() - 1].s
    }

    pub fn len(&self) -> f64 {
        self.s_end() - self.s_start()
    }

    pub fn contains(&self, s: f64) -> bool {
        s >= self.s_start() && s <= self.s_end()
    }

    /// Frame at global arc length `s` (clamped to the segment). Hermite position, slerp rotation,
    /// linear curvature between the two bracketing samples.
    pub fn eval(&self, s: f64) -> Frame {
        eval_samples(&self.samples, s)
    }

    /// A seed for what lies at `s`, from the place in the world alone: the track a sheet draws
    /// and the one the cart rides there are two segments, and both must find the same thing.
    pub fn place_seed(&self, s: f64) -> u64 {
        let p = self.eval(s.clamp(self.s_start(), self.s_end())).pos;
        let q = |v: f64| (v * 2.0).round() as i64 as u64;
        crate::rng::hash3(q(p.x), q(p.y), q(p.z))
    }

    /// This segment with only its samples round `lo..hi` (two at least): what a neighbour's
    /// builder asks of it there, without the rest of a long lane.
    pub fn between(&self, lo: f64, hi: f64) -> Segment {
        let last = self.samples.len() - 1;
        let a = self
            .samples
            .partition_point(|x| x.s <= lo)
            .saturating_sub(1);
        let b = self.samples.partition_point(|x| x.s < hi).min(last);
        let a = a.min(b.saturating_sub(1));
        let b = b.max((a + 1).min(last));
        Segment {
            id: self.id,
            piece: self.piece,
            samples: self.samples[a..=b].to_vec(),
            start_node: self.start_node,
            end_node: self.end_node,
            info: self.info,
            parent: self.parent,
            branch: self.branch,
            stub: self.stub,
            show: self.show,
            sets: self.sets,
            crossed: self.crossed,
            joins: self.joins.clone(),
            hazards: self.hazards.clone(),
            timbered_before_cut: self.timbered_before_cut,
            near_hall: self.near_hall,
        }
    }

    /// Cut the samples at the first one at or past `s_cut` (keeping at least two). Returns true
    /// if anything was removed.
    pub fn truncate_at(&mut self, s_cut: f64) -> bool {
        let keep = self
            .samples
            .iter()
            .position(|smp| smp.s >= s_cut - 1e-9)
            .map_or(self.samples.len(), |i| i + 1)
            .max(2)
            .min(self.samples.len());
        let changed = keep < self.samples.len();
        if changed && self.timbered_before_cut.is_none() {
            self.timbered_before_cut = Some(crate::density::segment_timbered(self));
        }
        self.samples.truncate(keep);
        if changed {
            let end = self.s_end();
            self.hazards.retain(|h| h.s0 < end);
            for h in &mut self.hazards {
                h.s1 = h.s1.min(end);
            }
        }
        changed
    }
}

/// Frame at arc length `s` on a run of samples spaced [`crate::SAMPLE_SPACING`] apart (except a
/// possibly shorter last interval), clamped to the run. Hermite position, slerp rotation, linear
/// curvature between the two bracketing samples.
pub fn eval_samples(samples: &[Sample], s: f64) -> Frame {
    let Some((a, b, ds, t)) = bracket(samples, s) else {
        return samples[0].frame;
    };
    interpolate(a, b, ds, t)
}

/// [`eval_samples`] in plain sums, the same to the last digit on every machine: the turn
/// between two samples is blended and made unit again, where `slerp` calls the system's sine.
/// Over a quarter of a metre the two differ by less than a millionth of a degree. For what
/// stands where in the new mine (`crate::mine`).
pub fn eval_samples_alike(samples: &[Sample], s: f64) -> Frame {
    let Some((a, b, ds, t)) = bracket(samples, s) else {
        return samples[0].frame;
    };
    let (qa, qb) = (a.rotation(), b.rotation());
    let qb = if qa.dot(qb) < 0.0 { -qb } else { qb };
    let rot = (qa * (1.0 - t) + qb * t).normalize();
    Frame::from_rotation(hermite(a, b, ds, t), rot, a.curvature.lerp(b.curvature, t))
}

/// The two samples `s` lies between, how far apart they are, and how far on it is from the
/// first to the second; `None` for a run of one.
fn bracket(samples: &[Sample], s: f64) -> Option<(&Frame, &Frame, f64, f64)> {
    let n = samples.len();
    if n == 1 {
        return None;
    }
    let s0 = samples[0].s;
    let len = samples[n - 1].s - s0;
    let local = (s - s0).clamp(0.0, len);
    let mut i = (local / crate::SAMPLE_SPACING).floor() as usize;
    i = i.min(n - 2);
    // The last interval may be shorter than SAMPLE_SPACING; the index math above can only
    // land one too high in that case, which the min() fixes.
    while i > 0 && samples[i].s > s {
        i -= 1;
    }
    let a = &samples[i];
    let b = &samples[i + 1];
    let ds = b.s - a.s;
    let t = if ds > 0.0 {
        ((s - a.s) / ds).clamp(0.0, 1.0)
    } else {
        0.0
    };
    Some((&a.frame, &b.frame, ds, t))
}

/// The point between two frames on the cubic that leaves and arrives along their tangents.
fn hermite(a: &Frame, b: &Frame, ds: f64, t: f64) -> DVec3 {
    let t2 = t * t;
    let t3 = t2 * t;
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;
    h00 * a.pos + h10 * ds * a.tangent + h01 * b.pos + h11 * ds * b.tangent
}

/// Cubic Hermite position (tangents are unit, scaled by the interval length) and slerp frame.
pub fn interpolate(a: &Frame, b: &Frame, ds: f64, t: f64) -> Frame {
    let rot = a.rotation().slerp(b.rotation(), t);
    let curvature = a.curvature.lerp(b.curvature, t);
    Frame::from_rotation(hermite(a, b, ds, t), rot, curvature)
}

/// An unresolved switch ahead of the cart (SPEC §5.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Switch {
    pub id: NodeId,
    /// Arc length of the frog (the trunk's end, every branch's start).
    pub frog_s: f64,
    pub trunk: SegmentId,
    /// The branches' first segments by route (indexed like [`Route::ALL`]).
    pub branches: [Option<SegmentId>; 3],
    pub kind: SwitchKind,
    /// The route taken with no lean past the deadzone.
    pub default_route: Route,
}

impl Switch {
    pub fn branch(&self, route: Route) -> Option<SegmentId> {
        self.branches[Route::ALL.iter().position(|r| *r == route).unwrap()]
    }

    /// The routes offered, with their first segments.
    pub fn routes(&self) -> impl Iterator<Item = (Route, SegmentId)> + '_ {
        Route::ALL
            .iter()
            .zip(self.branches.iter())
            .filter_map(|(r, b)| b.map(|id| (*r, id)))
    }

    /// The choice rule (SPEC §5.4, as rebuilt 2026-12-12): `lean` is the lean past balance
    /// (+ right), see `minecart_sim::choice_signal`. A lean beyond `deadzone` toward a route
    /// the switch offers takes it; otherwise the default. Returns the route and whether the
    /// lean decided it.
    pub fn choose(&self, lean: f64, deadzone: f64) -> (Route, bool) {
        let toward = if lean > deadzone {
            Some(Route::Right)
        } else if lean < -deadzone {
            Some(Route::Left)
        } else {
            None
        };
        match toward {
            Some(route) if self.branch(route).is_some() && route != self.default_route => {
                (route, true)
            }
            _ => (self.default_route, false),
        }
    }
}

/// What a `Track::resolve` did, so the planner can update its hash and leaves and the renderer
/// its meshes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cut {
    pub chosen: Option<SegmentId>,
    /// The first segments of the branches not taken (one or two).
    pub unchosen: Vec<SegmentId>,
    /// Discarded segments (dropped entirely).
    pub removed: Vec<SegmentId>,
    /// Segments whose samples were shortened to end the stub.
    pub truncated: Vec<SegmentId>,
}

/// What lies ahead of a point on the path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ahead<'a> {
    /// The next segment on the committed path.
    Segment(&'a Segment),
    /// An unresolved switch: the path forks here.
    Fork(&'a Switch),
    /// Nothing planned past this point.
    End,
}

/// The live segments: extended ahead of the cart (a tree past unresolved switches), dropped
/// behind it. Kept sorted by `s_start`.
#[derive(Clone, Debug, Default)]
pub struct Track {
    segments: Vec<Segment>,
    switches: Vec<Switch>,
}

impl Track {
    pub fn new() -> Self {
        Self::default()
    }

    /// Every live segment, stubs included, in `s_start` order.
    pub fn segments(&self) -> impl Iterator<Item = &Segment> {
        self.segments.iter()
    }

    /// Every segment that is to be seen: all but the ridden halves of a sheet.
    pub fn drawn_segments(&self) -> impl Iterator<Item = &Segment> {
        self.segments.iter().filter(|s| s.show != Show::Ridden)
    }

    /// Segments the cart can ride (no stubs, nothing only drawn): the committed path plus
    /// every open branch.
    pub fn live_segments(&self) -> impl Iterator<Item = &Segment> {
        self.segments
            .iter()
            .filter(|s| !s.stub && s.show != Show::Drawn)
    }

    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }

    /// Global arc length where live track begins (`None` when empty).
    pub fn s_start(&self) -> Option<f64> {
        self.segments.first().map(Segment::s_start)
    }

    /// Global arc length where the ridable track ends (`None` when empty): the furthest end of
    /// any open leaf.
    pub fn s_end(&self) -> Option<f64> {
        self.live_segments()
            .map(Segment::s_end)
            .fold(None, |acc: Option<f64>, e| {
                Some(acc.map_or(e, |a| a.max(e)))
            })
    }

    /// Add a segment. Its start must coincide with its parent's end (branches start at the frog).
    pub fn push(&mut self, segment: Segment) {
        if let Some(parent) = segment.parent.and_then(|p| self.segment_by_id(p)) {
            debug_assert!(
                (segment.s_start() - parent.s_end()).abs() < 1e-9,
                "segment does not continue its parent"
            );
        }
        let at = self
            .segments
            .partition_point(|s| s.s_start() <= segment.s_start());
        self.segments.insert(at, segment);
    }

    pub fn add_switch(&mut self, switch: Switch) {
        self.switches.push(switch);
        self.switches
            .sort_by(|a, b| a.frog_s.total_cmp(&b.frog_s).then(a.id.cmp(&b.id)));
    }

    /// Unresolved switches ahead, nearest frog first.
    pub fn switches(&self) -> &[Switch] {
        &self.switches
    }

    /// The nearest unresolved switch (the next choice on the path).
    pub fn next_switch(&self) -> Option<&Switch> {
        self.switches.first()
    }

    pub fn switch(&self, id: NodeId) -> Option<&Switch> {
        self.switches.iter().find(|s| s.id == id)
    }

    /// Remove every segment that ends before `s_min` (stubs too), except the one that ends
    /// furthest ahead (the sim always needs a frame). Returns the removed ids.
    pub fn drop_before(&mut self, s_min: f64) -> Vec<SegmentId> {
        let mut removed = Vec::new();
        let last = self
            .segments
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.s_end().total_cmp(&b.1.s_end()))
            .map(|(i, _)| i);
        let drained = std::mem::take(&mut self.segments);
        for (i, seg) in drained.into_iter().enumerate() {
            if seg.s_end() < s_min && Some(i) != last {
                removed.push(seg.id);
            } else {
                self.segments.push(seg);
            }
        }
        removed
    }

    pub fn segment_by_id(&self, id: SegmentId) -> Option<&Segment> {
        self.segments.iter().find(|s| s.id == id)
    }

    pub fn segment_by_id_mut(&mut self, id: SegmentId) -> Option<&mut Segment> {
        self.segments.iter_mut().find(|s| s.id == id)
    }

    pub fn len(&self) -> usize {
        self.segments.len()
    }

    /// The ridable segment under `s`, when it is unambiguous. At a piece join the later segment
    /// wins; at an unresolved frog the trunk wins (the choice is not made yet); just past an
    /// unresolved frog there is no single answer and `None` is returned. (Further on the later
    /// piece wins there too, whichever way it is of: ask `eval` for the way nobody has to lean
    /// for.)
    pub fn segment_at(&self, s: f64) -> Option<&Segment> {
        let mut best: Option<&Segment> = None;
        let mut ambiguous_at = f64::NEG_INFINITY;
        for seg in self.live_segments() {
            if !seg.contains(s) {
                continue;
            }
            match best {
                None => best = Some(seg),
                Some(b) if seg.s_start() > b.s_start() => best = Some(seg),
                Some(b) if seg.s_start() == b.s_start() => ambiguous_at = seg.s_start(),
                _ => {}
            }
        }
        let best = best?;
        if best.s_start() == ambiguous_at {
            // Two branches start here: fall back to the trunk ending at this s, if any.
            return self
                .live_segments()
                .find(|seg| seg.contains(s) && seg.s_start() < ambiguous_at);
        }
        Some(best)
    }

    /// Frame at global arc length `s`, or `None` outside the live track. Past an unresolved
    /// frog the frame is the **default route's** (the branch every switch on the way takes
    /// with no lean), which is what the camera looks at until the choice is made (user,
    /// 2026-12-15: no averaged path); where that way is not laid as far as `s`, the frame of the
    /// one that leaves it last.
    pub fn eval(&self, s: f64) -> Option<Frame> {
        // (The ways past an open frog are cut into pieces of their own, so the one that begins
        // last, `segment_at`'s answer, need not be the one the cart will be on.)
        let seg = if self.next_switch().is_some_and(|sw| s > sw.frog_s + 1e-9) {
            self.default_way_at(s)
        } else {
            self.segment_at(s).or_else(|| self.default_way_at(s))
        };
        seg.map(|seg| seg.eval(s))
    }

    /// The segment under `s` that a cart comes to when nobody leans. Where that way is not laid
    /// as far as `s`, the one that leaves it last.
    fn default_way_at(&self, s: f64) -> Option<&Segment> {
        let there = self.live_segments().filter(|seg| seg.contains(s));
        // (By the first switch at which it takes another way; the first of equals.)
        there
            .fold(None, |best: Option<(Vec<bool>, &Segment)>, seg| {
                let way = self.defaults_to(seg);
                match best {
                    Some(b) if b.0 >= way => Some(b),
                    _ => Some((way, seg)),
                }
            })
            .map(|(_, seg)| seg)
    }

    /// Whether each switch on the way to a segment is taken by its default route, from the first
    /// open one on.
    fn defaults_to(&self, seg: &Segment) -> Vec<bool> {
        let open = self.next_switch().map_or(f64::INFINITY, |sw| sw.frog_s);
        let up = |x: &&Segment| x.parent.and_then(|p| self.segment_by_id(p));
        let way = std::iter::successors(Some(seg), up);
        // (What begins before the first open frog is the committed path.)
        let way = way.take_while(|x| x.s_start() >= open - 1e-9);
        let mut way: Vec<bool> = way.filter_map(|x| Some(x.branch?.default)).collect();
        way.reverse();
        way
    }

    /// Which rails exist under `s` on the committed path (R6). `None` when there is no track
    /// there: past the collapsed end of a dead-end branch, or off the planned track.
    pub fn rails_at(&self, s: f64) -> Option<RailsAt> {
        if let Some(seg) = self.segment_at(s) {
            return Some(seg.rails_at(s));
        }
        // Past an unresolved frog there is track (two of them); past a dead end there is none.
        if self.live_segments().any(|seg| seg.contains(s)) {
            return Some(RailsAt::BOTH);
        }
        None
    }

    /// The hazards on the committed path from `s` on (the current segment's and every
    /// following segment's up to the next unresolved frog), nearest first, with the segment
    /// they sit on.
    pub fn hazards_ahead(&self, s: f64) -> Vec<(&Segment, Hazard)> {
        let mut out = Vec::new();
        let mut cur = self.segment_at(s);
        while let Some(seg) = cur {
            for hz in &seg.hazards {
                if hz.s1 >= s {
                    out.push((seg, *hz));
                }
            }
            cur = match self.ahead_of(seg.s_start() + 1e-6) {
                Ahead::Segment(next) => Some(next),
                _ => None,
            };
        }
        out
    }

    /// What follows the segment under `s` on the path: the next segment, a fork, or the end.
    pub fn ahead_of(&self, s: f64) -> Ahead<'_> {
        let Some(cur) = self.segment_at(s) else {
            return Ahead::End;
        };
        if let Some(sw) = self
            .switches
            .iter()
            .find(|sw| sw.trunk == cur.id || (sw.frog_s - cur.s_end()).abs() < 1e-9)
        {
            return Ahead::Fork(sw);
        }
        // A ride over a sheet ends where the track after it begins, whose parent is the drawn
        // main track.
        let follows = |seg: &&Segment| {
            seg.parent == Some(cur.id)
                || (cur.show == Show::Ridden
                    && seg.show == Show::Both
                    && (seg.s_start() - cur.s_end()).abs() < 1e-6)
        };
        match self.live_segments().find(follows) {
            Some(seg) => Ahead::Segment(seg),
            None => Ahead::End,
        }
    }

    /// `root` and every segment that descends from it (stubs included), in `s_start` order.
    pub fn descendants_of(&self, root: SegmentId) -> Vec<SegmentId> {
        let mut out = vec![root];
        for seg in &self.segments {
            if let Some(p) = seg.parent {
                if out.contains(&p) && !out.contains(&seg.id) {
                    out.push(seg.id);
                }
            }
        }
        out
    }

    /// Resolve a switch (SPEC §5.4): every branch not taken is cut to a stub `stub_len` past
    /// the frog that ends in a `DeadEnd`; everything beyond it (and every descendant) is
    /// dropped. Switches inside a discarded subtree are dropped too; a nested switch inside the
    /// stub ends the stub at its frog. A way that is only ridden leaves nothing behind: the
    /// track it lay on is a sheet's, and stays open.
    pub fn resolve(&mut self, switch: NodeId, route: Route, stub_len: f64) -> Cut {
        let Some(pos) = self.switches.iter().position(|s| s.id == switch) else {
            return Cut::default();
        };
        let sw = self.switches.remove(pos);
        let Some(chosen) = sw.branch(route) else {
            return Cut::default();
        };
        let mut cut = Cut {
            chosen: Some(chosen),
            ..Cut::default()
        };
        for (r, root) in sw.routes() {
            if r == route {
                continue;
            }
            cut.unchosen.push(root);
            let desc = self.descendants_of(root);
            let nested_frog = desc
                .iter()
                .filter(|id| **id != root)
                .filter_map(|id| self.segment_by_id(*id))
                .filter(|seg| seg.branch.is_some())
                .map(|seg| seg.s_start())
                .fold(f64::INFINITY, f64::min);
            let only_ridden = self
                .segment_by_id(root)
                .is_some_and(|seg| seg.show == Show::Ridden);
            let stub_len = if only_ridden { 0.0 } else { stub_len };
            let stub_end = (sw.frog_s + stub_len).min(nested_frog);
            for id in &desc {
                let Some(seg) = self.segment_by_id_mut(*id) else {
                    continue;
                };
                if seg.s_start() >= stub_end - 1e-9 {
                    cut.removed.push(*id);
                } else {
                    seg.stub = true;
                    if seg.s_end() > stub_end + 1e-9 {
                        seg.truncate_at(stub_end);
                        seg.end_node.kind = NodeKind::DeadEnd;
                        cut.truncated.push(*id);
                    } else if (seg.s_end() - stub_end).abs() <= 1e-9 {
                        seg.end_node.kind = NodeKind::DeadEnd;
                    }
                }
            }
            self.segments.retain(|s| !cut.removed.contains(&s.id));
            self.switches.retain(|s| !desc.contains(&s.trunk));
            // The last kept stub segment closes the tunnel even when nothing had to be
            // truncated.
            if let Some(last) = desc
                .iter()
                .filter(|id| !cut.removed.contains(id))
                .filter_map(|id| self.segment_by_id(*id))
                .max_by(|a, b| a.s_end().total_cmp(&b.s_end()))
                .map(|s| s.id)
            {
                if let Some(seg) = self.segment_by_id_mut(last) {
                    seg.end_node.kind = NodeKind::DeadEnd;
                }
            }
        }
        cut
    }
}

#[cfg(test)]
mod tests {
    use super::super::turtle::{Turtle, TurtleState};
    use super::*;
    use std::f64::consts::PI;

    fn chain(pieces: &[Piece]) -> Track {
        let mut track = Track::new();
        let mut state = TurtleState::new(DVec3::ZERO, 0.0, 0.0);
        for (i, p) in pieces.iter().enumerate() {
            let (samples, end) = Turtle::integrate(state, p);
            let node = |k: u64| Node {
                id: NodeId(k),
                kind: NodeKind::Continue,
            };
            track.push(Segment {
                id: SegmentId(i as u64),
                piece: *p,
                samples,
                start_node: node(i as u64),
                end_node: node(i as u64 + 1),
                info: SegmentInfo::default(),
                parent: (i > 0).then(|| SegmentId(i as u64 - 1)),
                branch: None,
                stub: false,
                show: Show::Both,
                sets: None,
                crossed: None,
                joins: Vec::new(),
                timbered_before_cut: None,
                near_hall: false,
                hazards: Vec::new(),
            });
            state = end;
        }
        track
    }

    /// Whose ties run on at a crossing: one line's, the same one whichever line asks and
    /// whichever way either is ridden, now this one's and now that one's.
    #[test]
    fn a_crossings_ties_go_by_seed_and_place() {
        let (a, b) = (DVec3::new(0.3, -0.1, 0.9), DVec3::new(0.8, -0.1, -0.5));
        let mut own = 0;
        for i in 0..400 {
            let pos = DVec3::new(37.0 * i as f64, -3.0 * i as f64, 11.0);
            let run = Crossed::ties_run(1, pos, a, b);
            assert_ne!(run, Crossed::ties_run(1, pos, b, a));
            assert_eq!(run, Crossed::ties_run(1, pos, -a, b));
            assert_eq!(run, Crossed::ties_run(1, pos, a, -b));
            own += usize::from(run);
        }
        assert!((150..=250).contains(&own), "{own} of 400");
    }

    #[test]
    fn eval_interpolates_between_samples_on_an_arc() {
        let track = chain(&[Piece::Arc {
            radius: 10.0,
            angle: PI,
            bank_in: 0.0,
        }]);
        let seg = track.segments().next().unwrap();
        // At sample points eval reproduces the sample exactly.
        for smp in seg.samples.iter().step_by(17) {
            let f = seg.eval(smp.s);
            assert!(f.pos.abs_diff_eq(smp.frame.pos, 1e-9));
            assert!(f.tangent.abs_diff_eq(smp.frame.tangent, 1e-9));
        }
        // Between samples the position stays on the circle (within Hermite error) and the
        // tangent stays unit.
        let s_mid = seg.s_start() + seg.len() / 2.0 + 0.1;
        let f = seg.eval(s_mid);
        assert!((f.tangent.length() - 1.0).abs() < 1e-9);
        let a = seg.eval(s_mid - 0.1);
        let b = seg.eval(s_mid + 0.1);
        assert!(((b.pos - a.pos).length() - 0.2).abs() < 1e-4);
        // Last interval (shorter) is reachable.
        let f_end = seg.eval(seg.s_end());
        assert!(f_end
            .pos
            .abs_diff_eq(seg.samples.last().unwrap().frame.pos, 1e-9));
    }

    #[test]
    fn track_eval_crosses_segments_and_drops_behind() {
        let mut track = chain(&[
            Piece::Straight { len: 10.0 },
            Piece::Arc {
                radius: 20.0,
                angle: 0.5,
                bank_in: 0.0,
            },
            Piece::Straight { len: 10.0 },
        ]);
        assert_eq!(track.s_start(), Some(0.0));
        let end = track.s_end().unwrap();
        assert!(track.eval(-0.1).is_none());
        assert!(track.eval(end + 0.1).is_none());
        let f = track.eval(10.0).unwrap();
        assert!(f.pos.abs_diff_eq(DVec3::new(0.0, 0.0, -10.0), 1e-9));
        // At a join the later segment wins.
        assert_eq!(track.segment_at(10.0).unwrap().id, SegmentId(1));
        let f = track.eval(end).unwrap();
        assert!((f.tangent.length() - 1.0).abs() < 1e-9);
        match track.ahead_of(5.0) {
            Ahead::Segment(seg) => assert_eq!(seg.id, SegmentId(1)),
            other => panic!("{other:?}"),
        }
        assert_eq!(track.ahead_of(end - 1.0), Ahead::End);

        let removed = track.drop_before(12.0);
        assert_eq!(removed, vec![SegmentId(0)]);
        assert!(track.eval(5.0).is_none());
        assert!(track.eval(15.0).is_some());
        // Never drops the last segment.
        let removed = track.drop_before(1e9);
        assert_eq!(removed, vec![SegmentId(1)]);
        assert_eq!(track.segments().count(), 1);
    }

    /// Past a switch that is still open the frame is the default way's, however the two ways are
    /// cut into pieces, and not of the way whose piece happens to begin last.
    #[test]
    fn past_an_open_switch_the_default_way_answers() {
        let mut track = chain(&[Piece::Straight { len: 50.0 }]);
        let at = TurtleState {
            s: 50.0,
            ..TurtleState::new(DVec3::new(0.0, 0.0, -50.0), 0.0, 0.0)
        };
        let like = track.segments().next().unwrap().clone();
        let straight = |len: f64| Piece::Straight { len };
        let off = Piece::Fork {
            side: -1.0,
            radius: 120.0,
            angle: 0.35,
        };
        for (first, route, pieces) in [
            (
                10,
                Route::Straight,
                [straight(20.0), straight(30.0), straight(50.0)],
            ),
            (20, Route::Right, [off, straight(6.0), straight(50.0)]),
        ] {
            let (mut state, mut parent) = (at, 0);
            for (k, piece) in pieces.into_iter().enumerate() {
                let (samples, end) = Turtle::integrate(state, &piece);
                let id = first + k as u64;
                track.push(Segment {
                    id: SegmentId(id),
                    piece,
                    samples,
                    parent: Some(SegmentId(parent)),
                    branch: (k == 0).then_some(Branch {
                        switch: NodeId(0),
                        route,
                        siblings: [Some(SegmentId(30 - first)), None],
                        kind: BranchKind::Trunk,
                        default: route == Route::Straight,
                    }),
                    ..like.clone()
                });
                (state, parent) = (end, id);
            }
        }
        track.add_switch(Switch {
            id: NodeId(0),
            frog_s: 50.0,
            trunk: SegmentId(0),
            branches: [None, Some(SegmentId(10)), Some(SegmentId(20))],
            kind: SwitchKind::Turnout {
                diverging: Side::Right,
            },
            default_route: Route::Straight,
        });
        for s in [51.0, 65.0, 75.0, 95.0, 120.0] {
            assert!(track.eval(s).unwrap().pos.x.abs() < 1e-9, "at {s}");
        }
        assert_eq!(track.segment_at(50.0).unwrap().id, SegmentId(0));
    }

    /// A hand-built switch: trunk, two forks, a follow-on piece on each; resolving it cuts the
    /// unchosen side to the stub and leaves the chosen side intact.
    #[test]
    fn switch_resolution_cuts_the_stub() {
        let mut track = chain(&[Piece::Straight { len: 50.0 }]);
        let trunk = track.segments().next().unwrap().clone();
        let end = TurtleState {
            pos: trunk.samples.last().unwrap().frame.pos,
            yaw: 0.0,
            pitch: 0.0,
            bank: 0.0,
            s: 50.0,
        };
        let node = |k: u64, kind: NodeKind| Node {
            id: NodeId(k),
            kind,
        };
        let mut make = |id: u64, parent: u64, piece: Piece, start: TurtleState, branch| {
            let (samples, e) = Turtle::integrate(start, &piece);
            track.push(Segment {
                id: SegmentId(id),
                piece,
                samples,
                start_node: node(parent, NodeKind::Continue),
                end_node: node(id, NodeKind::Continue),
                info: SegmentInfo::default(),
                parent: Some(SegmentId(parent)),
                branch,
                stub: false,
                show: Show::Both,
                sets: None,
                crossed: None,
                joins: Vec::new(),
                timbered_before_cut: None,
                near_hall: false,
                hazards: Vec::new(),
            });
            e
        };
        let fork = |side: f64| Piece::Fork {
            side,
            radius: 120.0,
            angle: 0.35,
        };
        let br = |route, sibling| {
            Some(Branch {
                switch: NodeId(0),
                route,
                siblings: [Some(SegmentId(sibling)), None],
                kind: BranchKind::Safe,
                default: route == Route::Left,
            })
        };
        let el = make(10, 0, fork(1.0), end, br(Route::Left, 20));
        let er = make(20, 0, fork(-1.0), end, br(Route::Right, 10));
        make(11, 10, Piece::Straight { len: 100.0 }, el, None);
        make(21, 20, Piece::Straight { len: 100.0 }, er, None);
        track.add_switch(Switch {
            id: NodeId(0),
            frog_s: 50.0,
            trunk: SegmentId(0),
            branches: [Some(SegmentId(10)), None, Some(SegmentId(20))],
            kind: SwitchKind::Wye,
            default_route: Route::Left,
        });
        let sw = *track.next_switch().unwrap();
        assert_eq!(sw.choose(0.0, 0.25), (Route::Left, false));
        assert_eq!(sw.choose(0.5, 0.25), (Route::Right, true));
        assert_eq!(sw.choose(-0.5, 0.25), (Route::Left, false));
        // A turnout only diverges toward its diverging side; a three-way answers both leans.
        let turnout = Switch {
            kind: SwitchKind::Turnout {
                diverging: Side::Right,
            },
            branches: [None, Some(SegmentId(10)), Some(SegmentId(20))],
            default_route: Route::Straight,
            ..sw
        };
        assert_eq!(turnout.choose(0.0, 0.25), (Route::Straight, false));
        assert_eq!(turnout.choose(-0.9, 0.25), (Route::Straight, false));
        assert_eq!(turnout.choose(0.3, 0.25), (Route::Right, true));
        let three = Switch {
            kind: SwitchKind::ThreeWay,
            branches: [
                Some(SegmentId(10)),
                Some(SegmentId(30)),
                Some(SegmentId(20)),
            ],
            default_route: Route::Straight,
            ..sw
        };
        assert_eq!(three.choose(0.0, 0.25), (Route::Straight, false));
        assert_eq!(three.choose(-0.9, 0.25), (Route::Left, true));
        assert_eq!(three.choose(0.3, 0.25), (Route::Right, true));
        assert_eq!(three.routes().count(), 3);
        // Before the choice: the trunk is unique, past the frog the frame is the default
        // route's (the left branch here), not the mean of the two.
        assert_eq!(track.segment_at(50.0).unwrap().id, SegmentId(0));
        assert!(track.segment_at(60.0).is_none());
        let ahead = track.eval(60.0).unwrap();
        let left = track.segment_by_id(SegmentId(10)).unwrap().eval(60.0);
        assert!(
            ahead.pos.distance(left.pos) < 1e-9,
            "the default route's frame"
        );
        assert!(
            left.pos.x.abs() > 0.1,
            "the branches have parted by 10 m past the frog"
        );
        assert!(matches!(track.ahead_of(40.0), Ahead::Fork(_)));
        let fork_len = track.segment_by_id(SegmentId(10)).unwrap().len();
        assert!(fork_len > 40.0 && fork_len < 60.0);

        let cut = track.resolve(NodeId(0), Route::Right, 60.0);
        assert_eq!(cut.chosen, Some(SegmentId(20)));
        assert_eq!(cut.unchosen, vec![SegmentId(10)]);
        assert_eq!(cut.truncated, vec![SegmentId(11)]);
        assert!(cut.removed.is_empty());
        assert!(track.next_switch().is_none());
        let stub_fork = track.segment_by_id(SegmentId(10)).unwrap();
        let stub_tail = track.segment_by_id(SegmentId(11)).unwrap();
        assert!(stub_fork.stub && stub_tail.stub);
        assert!((stub_tail.s_end() - 110.0).abs() < 0.3);
        assert_eq!(stub_tail.end_node.kind, NodeKind::DeadEnd);
        assert_eq!(stub_fork.end_node.kind, NodeKind::Continue);
        // The chosen side is now the unique path.
        assert_eq!(track.segment_at(60.0).unwrap().id, SegmentId(20));
        assert_eq!(track.segment_at(120.0).unwrap().id, SegmentId(21));
        assert!(
            track.eval(60.0).unwrap().pos.x > 0.0,
            "right branch bends to +X"
        );
        assert!((track.s_end().unwrap() - (50.0 + fork_len + 100.0)).abs() < 1e-6);
        // Stubs are dropped behind like everything else.
        let removed = track.drop_before(130.0);
        assert!(removed.contains(&SegmentId(10)) && removed.contains(&SegmentId(11)));
    }
}
