//! Caves grown round the tracks (round W2, the rethink of 2026-12-21; DECISIONS, "the last
//! four open points of the requirements; the first thing to try").
//!
//! The world on paper is three layers, each from the seed and the place alone and each
//! knowing only the layers before it:
//!
//! 1. the hollows ([`crate::hollows`]), which know nothing of the track;
//! 2. the tracks ([`crate::roam`], [`crate::link`]), which may look at the hollows;
//! 3. this module: the rock near each track shaped for it. A track that passes a hollow gets
//!    a cave of its own that widens towards the hollow and tapers away from it; in zones of
//!    cavey rock it has one anyway; where two tracks pass near each other a chamber may join
//!    them, so that each is in the other's view. Everywhere else the track runs in the cut
//!    people made for it: a mined drift.
//!
//! How much of a ride is in the open is therefore a choice of dials ([`GrowParams`]), not a
//! thing the track has to find.
//!
//! [`Grown::sd`] is the field of all three layers; [`Strand::made`] says what a point of a
//! track is in and [`Grown::holds`] what holds it up there, by the supports' reaches.
//!
//! Bevy-free (SPEC §14).

use std::collections::HashMap;

use glam::{DVec2, DVec3};

use crate::choose::{self, Held, BRACED_REACH, ON_GROUND, WALL_FIT};
use crate::density::level_basis;
use crate::hollows::{Kind, Region};
use crate::noise::gradient_noise;
use crate::rng::{fnv1a, hash3};
use crate::roam::{Cell, STEP};
use crate::supports::{Built, Rock, FRAME_SPACING, TRESTLE_MAX};
use crate::timber::{Beam, CRIB_TIMBER, GAUGE_HALF, TIE_UNDERSIDE, TIMBER};
use crate::track::Frame;

const P_ZONE: u64 = fnv1a("grown-zone");
const P_SIZE: u64 = fnv1a("grown-size");
const P_TALL: u64 = fnv1a("grown-tall");
const P_FLOOR: u64 = fnv1a("grown-floor");
const P_SIDE: u64 = fnv1a("grown-side");
const P_ROUGH: u64 = fnv1a("grown-rough");
const P_VIEW: u64 = fnv1a("grown-view");
const P_WIDE: u64 = fnv1a("grown-wide");
const P_KIND: u64 = fnv1a("grown-kind");
const P_BAND: u64 = fnv1a("grown-band");
const P_WAVE: u64 = fnv1a("grown-wave");
const P_PILLAR: u64 = fnv1a("grown-pillar");

/// The side of a cell of the field's index, metres.
const GRID: f64 = 16.0;
/// Past a shape's own surface it is still asked this far out, so that the field has no step
/// where the mesher reads it.
const SKIN: f64 = 2.5;
/// A cave is open this far from the middle of the cart's room, a bore is not.
const ROOMY: f64 = 4.6;
/// Gradient noise is about normal with this spread (measured: `the_zone_dial_is_a_share`).
const NOISE_SPREAD: f64 = 0.26;
/// A spread cave's long side wanders in and out by this share of itself at the most.
const EDGE_PLAY: f64 = 1.3;
/// A well's wall is this much as rough as a cave's (the ledge round it is narrow).
const WELL_ROUGH: f64 = 0.35;

/// The dials of the third layer. Lengths in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GrowParams {
    /// A hollow's wall this near (through rock, any way) still gives the track a cave of
    /// its own, the wider the nearer.
    pub near: f64,
    /// Where a track is in or near a hollow, the hollow's own walls move out by up to this
    /// much round it (less under the rails, so the floor stays about where it was), fading
    /// to nothing `swell_reach` from the track.
    pub swell: f64,
    pub swell_reach: f64,
    /// Inside a system of hollows (the first layer's own gate, by region) a track has a
    /// cave of its own with no hollow near: how open it is at the least (0 to 1; 0 none),
    /// and how much deeper in the system than its edge the caves begin (0 at the edge; the
    /// gate's noise is in about -0.6 to 0.6). More open in places `zone_wave` across.
    pub system: f64,
    pub system_in: f64,
    /// Zones of cavey rock besides, with no regard to the systems: how far across they are
    /// and the share of the rock they take.
    pub zone_wave: f64,
    pub zone_share: f64,
    /// How open a cave in such a zone is (0 to 1).
    pub zone_open: f64,
    /// A cave's radius where it is a tube: a natural bore's, and the widest.
    pub bore: f64,
    pub most: f64,
    /// Where a cave spreads it is a cavern (lying flat: floor to roof and wall to wall at
    /// the most) or a chasm (on edge: wall to wall and top to bottom at the most), as the
    /// ribbons of the first layer are.
    pub cavern: (f64, f64),
    pub chasm: (f64, f64),
    /// How much of the caves' length is spread, and how much of that lies flat.
    pub spread_share: f64,
    pub flat_share: f64,
    /// The spacing of the rock pillars left standing in a wide cavern, about.
    pub pillars: f64,
    /// The room every track has, mined or not: its radius, and how far over the rails its
    /// middle is.
    pub cut: f64,
    pub cut_up: f64,
    /// The rock kept under every track: this far to either side of the rails' middle line,
    /// from `foot_down` under the rails (rounded there) straight down for `foot_deep`: the
    /// ground, a bank or a buttress, never a bar with air under it (user, 2026-12-22: rock
    /// is no bridge). Other tracks' caves, chambers and the swell of a hollow do not take
    /// it; the track's own cave, a well and the hollows as they were are not held back by
    /// it. Nor is the cave of a track that passes `over` metres or more under this one
    /// (by degrees, from a metre less to a metre more): over that cave this track is in
    /// the air, and timber carries it.
    pub foot: f64,
    pub foot_down: f64,
    pub foot_deep: f64,
    pub over: f64,
    /// Less open than this, a stretch is a mined drift.
    pub drift_under: f64,
    /// The length of track over which a cave goes from its widest to nothing.
    pub taper: f64,
    /// A junction in open rock is a room: where three lines or more meet and any of them
    /// has a cave, every one of them is at least this open there (0 to 1; 0 none), less
    /// along each line to nothing `room_reach` from the junction. It keeps the lines that
    /// meet in each other's sight.
    pub room: f64,
    pub room_reach: f64,
    /// In such a room the rock between two lines that leave the junction, or two that come
    /// into it, is open for as long as both are in the room and no further apart than this,
    /// metres (0: each line keeps a cave of its own), so the line not taken stays in sight.
    pub between: f64,
    /// Two tracks that pass this near each other (and are not joined at a node) may get a
    /// chamber between them; the chance of it.
    pub view: f64,
    pub view_chance: f64,
    /// How rough a cave's wall is, as a share of its radius.
    pub rough: f64,
    /// How tall a cave is against its radius, least and most.
    pub tall: (f64, f64),
    /// A track that goes round and comes back over itself (a spiral, a lap) goes round a
    /// **well**: the ground it circles is open from over its highest pass to under its
    /// lowest, so that every pass sees the others across it. At its lowest pass the wall
    /// is this far inside the rails' middle line: the track is on a ledge there, half in
    /// the open. The track has no cave of its own there. Negative: no wells.
    pub well: f64,
    /// No rock is kept under a track in a well, and its wall is not cut for each pass:
    /// rock carries one level, the others are on timber (user, 2026-12-22). The wall is
    /// plumb, and wanders in and out by `well_play`. Where the passes lie one over the
    /// other (one radius) the lowest is on the ledge and the wall stands back from every
    /// pass over it: from `well_rise` metres over the lowest pass it steps out, to
    /// `well_off` from the rails (within a bracket's reach; not a slope, which would put a
    /// half shelf over the ledge). Where the track tightens as it goes down, its highest
    /// pass is on the ledge and every pass under it stands off the wall by itself: the
    /// wall is never nearer than the highest pass asks.
    pub well_rise: f64,
    pub well_off: f64,
    pub well_play: f64,
    /// A lap that tightens (a hairpin, a leg, a tighter hairpin, a leg:
    /// `lattice::LAP_TIGHT`) comes back to the inside of its first stretch, not under it.
    /// It still goes round a well where the later pass runs within this far of the first,
    /// seen from above ([`Well::tightened`]): the first lap rides the rim on its ledge and
    /// what follows is inside, on timber and the floor. 0: off (only a track that comes
    /// back over itself goes round a well).
    pub tight: f64,
    /// A junction (three or more lines at one place) lies on its cave's floor: within this
    /// far of it along each line the line's own cave has its floor at the rails, and over
    /// as far again it goes back to its own. No switch stands in the air of a cave made
    /// for it. 0: off.
    pub node_floor: f64,
    /// A bridge may take the place of supports that stand, where the chain of supports
    /// along the track then needs less timber ([`choose::Chain`]): trusses from one trestle
    /// tower to the next. Off until the user has seen both ("bridge or trestle").
    pub bridge_over: bool,
    /// No bridge where a trestle stands ([`choose::Chain::trestle_first`]): the other rule
    /// offered for "bridge or trestle". Off.
    pub trestle_first: bool,
    /// Rock carries a track as a bank, a ledge or a half shelf, never as a bridge (user,
    /// 2026-12-22). Where the rock under the rails is thinner than this over 2 m or more
    /// of air and open to a side at its own height (a bar across a cave, the lip of a
    /// shelf), it is cut away and timber carries the track. Not where a junction's landing
    /// stands, which is rock on purpose. 0: off.
    pub roof: f64,
    /// A well keeps its wall: this much rock outside it, as high as the well is, that no
    /// room, no chamber, no track's cave and no swelling of a hollow opens. A track's own
    /// cut goes through it, and a hollow of the first layer that crosses the well was there
    /// first. The wall is what the laps' timber takes hold of. 0: off.
    pub well_shell: f64,
    /// A junction stands on a **landing**: where two lines of a junction run side by side,
    /// nearer than this, both lie on rock, [`LANDING_SIDE`] to each side of each and
    /// straight down, less as they part (none 5 m further apart) and none past
    /// [`LANDING_REACH`] from the junction. Nothing in the catalogue of supports carries
    /// two lines, so until the round on junctions' timber (W2j) rock does. No well, no
    /// room, no chamber, no track's cave (the line's own neither) and no swelling of a
    /// hollow opens it. A track that passes [`LANDING_OVER`] or more under it tunnels
    /// through; where one passes nearer under, the landing draws back from over it. It is
    /// added rock: a hollow of the first layer does not open it either ([`LANDING_DEEP`]).
    /// So it stands only at the junctions that need one ([`Strand::lands`],
    /// [`Grown::wants_landing`]): at the others the supports that stand are the junction's,
    /// and its hollow stays as it was. 0: off.
    pub landing: f64,
}

impl Default for GrowParams {
    fn default() -> Self {
        Self {
            near: 6.0,
            swell: 6.0,
            swell_reach: 22.0,
            system: 0.5,
            system_in: 0.25,
            zone_wave: 240.0,
            zone_share: 0.0,
            zone_open: 0.55,
            bore: 3.4,
            most: 7.5,
            cavern: (16.0, 70.0),
            chasm: (11.0, 60.0),
            spread_share: 0.45,
            flat_share: 0.6,
            pillars: 30.0,
            cut: 2.4,
            cut_up: 1.3,
            foot: 1.8,
            foot_down: 2.0,
            foot_deep: 40.0,
            over: 3.0,
            drift_under: 0.1,
            taper: 20.0,
            room: 0.85,
            room_reach: 55.0,
            between: 70.0,
            view: 40.0,
            view_chance: 0.03,
            rough: 0.22,
            tall: (0.6, 1.25),
            well: 0.6,
            well_rise: 2.0,
            well_off: 4.5,
            well_play: 1.5,
            tight: 0.0,
            node_floor: 15.0,
            bridge_over: false,
            trestle_first: false,
            roof: 6.0,
            well_shell: 4.0,
            landing: 7.0,
        }
    }
}

impl GrowParams {
    /// The furthest a cave reaches from its middle line, before its roughness.
    fn widest(&self) -> f64 {
        (0.5 * self.cavern.1)
            .max(0.5 * self.chasm.1)
            .max(self.most * self.tall.1.max(1.0))
    }

    /// Nothing grown: every track in its cut, as before this layer.
    pub fn none() -> Self {
        Self {
            near: 0.0,
            swell: 0.0,
            system: 0.0,
            zone_share: 0.0,
            view_chance: 0.0,
            well: -1.0,
            ..Self::default()
        }
    }

    /// How far from a point anything of a track can change the field there: a link that
    /// comes no nearer than this to a box need not be given to [`Grown::new`] for it. (A
    /// cave's width hangs on what is open within a taper along the track, and that on the
    /// chambers of the lines joined there, a taper further.)
    pub fn far(&self) -> f64 {
        (self.widest() * EDGE_PLAY * (1.0 + self.rough)).max(self.swell_reach)
            + 2.0 * self.taper
            + self.room_reach
            + self.view
            + 70.0
    }
}

/// What a point of a track is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Made {
    /// A mined drift through solid rock: the cut and nothing more.
    Drift,
    /// A natural bore: a cave of the track's own, little wider than the cut.
    Bore,
    /// A cave grown round the track, wider than a bore.
    Cave,
    /// A hollow of the first layer.
    Hollow(Kind),
}

impl Made {
    pub fn natural(self) -> bool {
        self != Made::Drift
    }
}

/// What holds the track up at a point, by the reaches of the supports (W1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hold {
    /// The floor of the cut, in a drift.
    Cut,
    /// The ground under the rails (a bed of gravel, a crib).
    Ground,
    /// A trestle: a floor within its reach.
    Trestle,
    /// A wall within reach beside the rails (a bracket, a shelf, a ledge).
    Wall,
    /// A bridge: nothing in reach for no longer than a braced bridge spans.
    Bridge,
    /// Nothing in reach for longer than a bridge: rock piers would have to come with the
    /// track.
    Pier,
}

/// What made the air at a point of the field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Air {
    Hollow(Kind),
    /// A cave grown round a track, or a chamber between two.
    Grown,
    /// The room cut for a track.
    Cut,
}

/// One link's track with the cave grown round it. Every list has an entry a point.
#[derive(Clone, Debug)]
pub struct Strand {
    pub key: (Cell, Cell),
    /// The rails' centre line, a point every [`STEP`] metres.
    pub pts: Vec<DVec3>,
    /// How open the rock is from the hollows near and the zone the point is in, before the
    /// other tracks and the taper: from the seed and the point alone.
    raw: Vec<f64>,
    /// How open the rock is round each point: 0 a mined drift, 1 the widest cave.
    pub open: Vec<f64>,
    /// The cave at each point: half its width across the track and half its height (both 0
    /// in a drift), its middle, and the level way to the right of the rails.
    pub across: Vec<f64>,
    pub up: Vec<f64>,
    pub centre: Vec<DVec3>,
    pub lat: Vec<DVec3>,
    /// What each point is in by the strand's own cave alone; [`Grown::made`] reads it from
    /// the field as it is, other tracks' caves and the swollen hollows with it.
    pub made: Vec<Made>,
    /// The stretches of it that go round a well ([`Well::round`]), first point and last.
    /// No rock is kept under them in the well.
    pub round: Vec<(usize, usize)>,
    /// The rail plane's up at every point, where the track's bank is known
    /// ([`Strand::banked`]); empty: level across.
    pub ups: Vec<DVec3>,
    /// How far the rock kept under each point is drawn in, metres: 0 where it stands, more
    /// than its width where a track passes under the point, its own lower lap too (set by
    /// [`Grown::new`], which knows the other tracks). Kept rock over another track would
    /// hang as a block between the two: there timber carries the upper one.
    pub unkept: Vec<f64>,
    /// How far under the rails the rock is cut away at each point; 0: not at all. A thin
    /// roof of rock left under a track over a cave, open to a side, is no bridge
    /// ([`GrowParams::roof`]; set by [`Grown::new`], from the field as it is).
    pub slot: Vec<f64>,
    /// How far to the left and to the right of the rails that cut reaches: the track's own
    /// room where a wall stands beside the rails, [`SLOT_SIDE`] where the roof goes on.
    pub slot_side: Vec<[f64; 2]>,
    /// How much of a junction's landing each point has, 0 to 1 ([`GrowParams::landing`]; set
    /// by [`Grown::new`], which knows the other lines of the junction).
    pub landing: Vec<f64>,
    /// How much of its junction's **standing** each point has, 0 to 1: the landing's place,
    /// at every junction whether it has a landing or not. There the rock under the rails is
    /// kept from every well, room and cave that is not of one of the junction's own lines,
    /// straight down for [`Strand::stand_deep`]. It fills no hollow of the first layer and
    /// does not hold back the junction's own caves: those the supports answer for, and a
    /// landing where they cannot ([`Grown::wants_landing`]). Without it another track's
    /// cave took the ground from under a junction, and nothing in the catalogue carries
    /// two lines side by side. Set by [`Grown::new`].
    pub stand: Vec<f64>,
    /// Which end's junction that standing is: its first point's (`true`) or its last's.
    pub stand_from: Vec<bool>,
    /// How far down a standing at either of its ends goes: [`STAND_SHARE`] of the way to
    /// the junction under its own, which in the lattice is two layers on, twice what a link
    /// falls in a layer. As deep as a landing (70 m) it was a wall through that lower
    /// junction's own rooms and hid a quarter of the pairs of lines near the top from each
    /// other, and it held no more track (review-w2, batch 5).
    pub stand_deep: f64,
    /// How far to each side a whole landing reaches there: [`LANDING_SIDE`], or as much
    /// more or less as keeps its edge off a track that runs along under it
    /// ([`LANDING_PAST`]).
    pub landing_side: Vec<f64>,
    /// Whether the junction at its first and at its last point may stand on a landing
    /// ([`GrowParams::landing`]). Whoever makes the strands says so, the same on every
    /// line of a junction, by what [`Grown::wants_landing`] answers for it
    /// ([`Strand::landed`]). As made: both, so a junction made by hand has its landing.
    pub lands: [bool; 2],
}

/// A chamber between two tracks that pass near each other, or a piece of a junction's room
/// between two of its lines.
#[derive(Clone, Copy, Debug)]
pub struct Chamber {
    pub a: DVec3,
    pub b: DVec3,
    pub radius: f64,
    pub tall: f64,
    /// How far apart the two tracks are where they pass.
    pub apart: f64,
    /// The two links it joins, and their places in [`Grown::strands`].
    pub between: ((Cell, Cell), (Cell, Cell)),
    /// A piece of a junction's room ([`GrowParams::between`]): its two links share a node.
    pub room: bool,
    strands: (u32, u32),
}

/// The open ground a track goes round where it comes back over itself
/// ([`GrowParams::well`]): the well down a spiral, the pit inside a lap. Upright.
#[derive(Clone, Copy, Debug)]
pub struct Well {
    /// Its middle line from above (one point for a round well), at its middle height.
    pub a: DVec3,
    pub b: DVec3,
    /// From that line to its wall at the height of its lowest pass, `low`, where the wall
    /// is nearest the rails ([`Well::wall`] for any height), and from its middle height to
    /// its roof and floor.
    pub radius: f64,
    pub low: f64,
    pub half: f64,
    /// Over the lowest lap's ledge the wall is no nearer its middle line than this: what
    /// the highest pass asks (more than `radius` where the track tightens as it goes
    /// down, or comes in wide).
    pub least: f64,
    /// The link that goes round it, and the points of it that do, first and last.
    pub key: (Cell, Cell),
    pub round: (usize, usize),
    /// The points of its lowest lap, first and last. The ledge under that lap follows it,
    /// down and in and out: the wall is reckoned from the lowest lap's rails where they
    /// pass nearest ([`Grown::well_low`]), which no real lap keeps to a circle. (Of a lap
    /// that tightens, [`Well::tightened`], it is the first lap: the rim.)
    pub lowest: (usize, usize),
    /// The farthest the lowest lap is from the middle line.
    pub far: f64,
    /// The ledge lap's end is joined to its start by a wall: the rim of a lap that
    /// tightens does not come back to where it began, and its well does not open behind
    /// its start, where the line into its junction runs.
    pub closed: bool,
}

/// A later pass of a track counts as over or under an earlier one when it is this near it
/// seen from above: the same line (a spiral of one circle, a lap), or, for a track that
/// never comes back over its own line, the next turn of a spiral that tightens as it goes
/// down.
const LAP_SAME: f64 = 1.5;
const LAP_NEAR: f64 = 5.0;
/// A track is under another where its rails are this far below the other's or more: two
/// lines side by side at a junction are not.
const UNDER_LEAST: f64 = 2.0;
/// Where a thin roof under a track is cut away ([`GrowParams::roof`]): this far to a side
/// of the rails where the roof goes on there, so that no fin of it is left beside them.
pub const SLOT_SIDE: f64 = 4.5;
/// A junction's landing ([`GrowParams::landing`]) reaches this far to each side of a line.
pub const LANDING_SIDE: f64 = 7.0;
/// No landing further than this along a line from its junction; it lessens over the last
/// 15 m.
pub const LANDING_REACH: f64 = 60.0;
/// To know whether a junction needs a landing, each of its lines is read this far from it
/// ([`Grown::wants_landing`]): the landing's reach and a support's hand-over more.
pub const LANDING_READ: f64 = 100.0;
/// A landing stands over a track that passes this far under its rails or further: the
/// lower track's cut then has sound rock over it ([`GrowParams::roof`]).
pub const LANDING_OVER: f64 = 10.0;
/// A track this little under a landing's rails cuts a groove in it and leaves no roof:
/// from here to [`LANDING_OVER`] under them it would leave a thin one.
const LANDING_UNDER: f64 = 4.0;
/// A landing's edge is not over a track that runs along under it, nor a thin wall beside
/// it: it is carried this far past that track's cut, as far as [`LANDING_MOST`] to a side,
/// or it ends short of the cut (review-w2, item 12: of the track right under landings a
/// third ran under their edges, with under 3 m of rock on one side of its cut or none).
const LANDING_PAST: f64 = 3.0;
pub const LANDING_MOST: f64 = 12.5;
/// A landing is added rock: it stands this far down at the least, through a hollow of the
/// first layer too, so that a junction in a cavern stands on a column from its floor and
/// no thin roof is left under one (review-w2, item 12; the user, 2026-12-21: "we can cut
/// into (or add) rock", "the track could also come with rock piers").
pub const LANDING_DEEP: f64 = 70.0;
/// A junction's standing goes this share of the way down to the junction under it
/// ([`Strand::stand_deep`]), and no less and no more than this, metres (the rock kept under
/// a track is 40 m deep itself).
pub const STAND_SHARE: f64 = 2.0 / 3.0;
pub const STAND_DEEP: (f64, f64) = (20.0, 40.0);
/// Past a room or a chamber a line's own cave goes back to its own floor over this far
/// along the track ([`Grown::new`], "in a room").
const ROOM_PAST: f64 = 15.0;
/// In a chasm the wall carries the track: the nearer wall is no further from the rails'
/// middle line than this, as the cave is made. Its roughness and the slot's wave add up to
/// half its half width, 2.6 m of an 11 m chasm, and a bracket fits a wall read 7.5 m off
/// at its furthest (`choose::WALL_FIT`).
const CHASM_WALL: f64 = 4.5;
/// Where a cave's floor is this far under the rails it is still a trestle's to reach, and
/// from twice that it is a wall's alone: between them the chasm's rule comes in by degrees.
const TRESTLE_FLOOR: f64 = 6.0;
/// A hollow of the first layer this near a track (through rock, with what it swells by)
/// may have taken the wall beside it: no chasm of the track's own there, and by degrees
/// over the next 6 m.
const HOLLOW_NEAR: f64 = 14.0;
/// A bracket's arm lies in the ties' plane and finds a wall 9 m along it at the most: banked
/// 50 degrees that is under 6 m to the side. From the first of these banks to the second,
/// degrees, a track's own cave stops being a chasm under it.
const BANK_WALL: (f64, f64) = (20.0, 35.0);

/// The tracks' points, binned from above, to ask what passes under a point.
struct Under {
    cell: f64,
    bins: HashMap<[i32; 2], Vec<(u32, u32)>>,
}

impl Under {
    /// `reach`: the furthest, seen from above, that [`Under::nearest`] is asked about.
    fn new(strands: &[Strand], reach: f64) -> Self {
        let mut bins: HashMap<[i32; 2], Vec<(u32, u32)>> = HashMap::new();
        for (si, s) in strands.iter().enumerate() {
            for (i, p) in s.pts.iter().enumerate() {
                let at = [(p.x / reach).floor() as i32, (p.z / reach).floor() as i32];
                bins.entry(at).or_default().push((si as u32, i as u32));
            }
        }
        Self { cell: reach, bins }
    }

    /// Seen from above, how near any track's point comes to point `i` of strand `si`,
    /// of those between `lo` and `hi` metres under it; infinite if none within the reach.
    /// Along its own line a track is not under itself: a lap is 36 m at the least.
    fn nearest(&self, strands: &[Strand], si: usize, i: usize, (lo, hi): (f64, f64)) -> f64 {
        let own = (30.0 / STEP) as usize;
        let p = strands[si].pts[i];
        let c = [
            (p.x / self.cell).floor() as i32,
            (p.z / self.cell).floor() as i32,
        ];
        let mut least = f64::INFINITY;
        for dx in -1..=1 {
            for dz in -1..=1 {
                let Some(bin) = self.bins.get(&[c[0] + dx, c[1] + dz]) else {
                    continue;
                };
                for &(ti, j) in bin {
                    let (ti, j) = (ti as usize, j as usize);
                    if ti == si && i.abs_diff(j) <= own {
                        continue;
                    }
                    let o = strands[ti].pts[j];
                    let under = p.y - o.y;
                    if under >= lo && under <= hi {
                        least = least.min((p.x - o.x).hypot(p.z - o.z));
                    }
                }
            }
        }
        least
    }

    /// The tracks that pass under point `i` of strand `si` where a section across it there
    /// meets them (within a step along it), `lo` to `hi` metres under it: how far to the
    /// side each is, seen from above. As in [`Under::nearest`], not its own line near by.
    fn section(&self, strands: &[Strand], si: usize, i: usize, (lo, hi): (f64, f64)) -> Vec<f64> {
        let own = (30.0 / STEP) as usize;
        let s = &strands[si];
        let p = s.pts[i];
        let (before, after) = (
            s.pts[i.saturating_sub(1)],
            s.pts[(i + 1).min(s.pts.len() - 1)],
        );
        let way = DVec2::new(after.x - before.x, after.z - before.z).normalize_or_zero();
        let c = [
            (p.x / self.cell).floor() as i32,
            (p.z / self.cell).floor() as i32,
        ];
        let mut out = Vec::new();
        for dx in -1..=1 {
            for dz in -1..=1 {
                let Some(bin) = self.bins.get(&[c[0] + dx, c[1] + dz]) else {
                    continue;
                };
                for &(ti, j) in bin {
                    let (ti, j) = (ti as usize, j as usize);
                    if ti == si && i.abs_diff(j) <= own {
                        continue;
                    }
                    let o = strands[ti].pts[j];
                    let under = p.y - o.y;
                    let to = DVec2::new(o.x - p.x, o.z - p.z);
                    if under >= lo && under <= hi && to.dot(way).abs() <= STEP {
                        out.push(to.perp_dot(way).abs());
                    }
                }
            }
        }
        out
    }
}

/// Where a track comes back over or under itself going the same way, having gone once
/// round: each such stretch as its first point, the point a lap after its last, and one
/// whole lap from its middle (first and last point). `near`: how near a later pass has to
/// come, seen from above.
fn laps(pts: &[DVec3], near: f64) -> Vec<[usize; 4]> {
    let n = pts.len();
    let (least, most) = ((36.0 / STEP) as usize, (330.0 / STEP) as usize);
    let flat = |p: DVec3| DVec2::new(p.x, p.z);
    // Each point's lap: the first point after it that is over or under it, going its way.
    let lap: Vec<Option<usize>> = (0..n)
        .map(|i| {
            if i + 1 >= n {
                return None;
            }
            let a = flat(pts[i]);
            let way = (flat(pts[i + 1]) - a).normalize_or_zero();
            // How far the piece of track after point `j` is from this point seen from
            // above, if it goes this point's way at another height.
            let gap = |j: usize| {
                let (b, c) = (flat(pts[j]), flat(pts[j + 1]));
                let bc = c - b;
                let t = ((a - b).dot(bc) / bc.length_squared().max(1e-9)).clamp(0.0, 1.0);
                // (Within 25 degrees: a way out that crosses under a coil is no lap of it.)
                (bc.normalize_or_zero().dot(way) > 0.9 && (pts[i].y - pts[j].y).abs() > 3.0)
                    .then(|| (b + bc * t).distance(a))
            };
            let last = (i + most).min(n - 1);
            let mut j = (i + least..last).find(|&j| gap(j).is_some_and(|d| d < near))?;
            // On to where it is nearest.
            while j + 1 < last && gap(j + 1).zip(gap(j)).is_some_and(|(next, now)| next < now) {
                j += 1;
            }
            Some(j)
        })
        .collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        let Some(j) = lap[i] else {
            i += 1;
            continue;
        };
        // As far as the lap stays the same length, about.
        let (first, mut last, mut last_lap) = (i, i, j);
        while let Some(Some(k)) = lap.get(last + 1) {
            if (*k as i64 - last as i64 - 1 - (last_lap as i64 - last as i64)).abs() > 4 {
                break;
            }
            last += 1;
            last_lap = *k;
        }
        // Over itself for a good way, or it is a crossing and no going round: 15 m on the
        // same line, 36 m beside it.
        let run = if near <= LAP_SAME { 6 } else { 12 };
        if last - first + 1 >= run {
            let mid = (first + last) / 2;
            out.push([first, last_lap, mid, lap[mid].unwrap_or(j)]);
        }
        i = last + 1;
    }
    out
}

impl Well {
    /// The wells of one link's track (`pts` as [`Strand::pts`]): one for every stretch of
    /// it that goes round and comes back over itself. From the track alone.
    pub fn round(key: (Cell, Cell), pts: &[DVec3], q: &GrowParams) -> Vec<Well> {
        if q.well < 0.0 {
            return Vec::new();
        }
        let mut found = laps(pts, LAP_SAME);
        if found.is_empty() {
            found = laps(pts, LAP_NEAR);
        }
        let mut wells: Vec<Well> = found
            .into_iter()
            .filter_map(|[first, end, from, to]| {
                let (a, b) = Self::of(&pts[from..=to])?;
                // How far out the track is on its first lap and on its last, on the whole.
                let lap = to - from;
                let out = |ps: &[DVec3]| {
                    ps.iter()
                        .map(|p| from_line(DVec2::new(p.x, p.z), a, b))
                        .sum::<f64>()
                        / ps.len() as f64
                };
                let highest = out(&pts[first..=(first + lap).min(end)]);
                let lowest = out(&pts[end.saturating_sub(lap).max(first)..=end]);
                // From over its highest pass to under its lowest.
                let (top, floor) = (pts[first].y + 4.5, pts[end].y - 1.5);
                let mid = 0.5 * (top + floor);
                Some(Well {
                    a: DVec3::new(a.x, mid, a.y),
                    b: DVec3::new(b.x, mid, b.y),
                    radius: lowest - q.well,
                    low: pts[end].y,
                    half: 0.5 * (top - floor),
                    least: highest - q.well,
                    key,
                    round: (first, end),
                    lowest: (end.saturating_sub(lap).max(first), end),
                    far: pts[end.saturating_sub(lap).max(first)..=end]
                        .iter()
                        .map(|p| from_line(DVec2::new(p.x, p.z), a, b))
                        .fold(0.0, f64::max),
                    closed: false,
                })
            })
            .collect();
        // A lap that tightens ([`GrowParams::tight`]): one that goes round nothing found
        // above.
        if q.tight > LAP_NEAR {
            for lap in laps(pts, q.tight) {
                if wells
                    .iter()
                    .all(|w| lap[1] < w.round.0 || lap[0] > w.round.1)
                {
                    wells.extend(Self::tightened(key, pts, lap, q));
                }
            }
        }
        wells
    }

    /// The well of a lap whose later pass runs to the inside of its first
    /// ([`GrowParams::tight`]; `lap` as [`laps`] gives it): a hairpin, a leg, a tighter
    /// hairpin and a leg, as `lattice::LAP_TIGHT` lays them. Its middle line lies midway
    /// between the later pass and the far leg, so it is inside the track all the way round.
    /// The ledge is under the first lap (the rim), wherever it runs; what comes after is
    /// inside the well, on timber and then on its floor. Rock carries one level: the
    /// highest.
    fn tightened(
        key: (Cell, Cell),
        pts: &[DVec3],
        [first, end, from, to]: [usize; 4],
        q: &GrowParams,
    ) -> Option<Well> {
        let flat = |p: &DVec3| DVec2::new(p.x, p.z);
        let ring = &pts[from..=to];
        // Its long way: the way its two passes head where they run side by side (the
        // spread of a lap with hairpins of two sizes lies askew of its legs).
        let way = |i: usize| (flat(&pts[i + 1]) - flat(&pts[i])).normalize_or_zero();
        let legs = (way(from) + way(to)).normalize_or_zero();
        let u = if legs == DVec2::ZERO {
            long_way(ring).1
        } else {
            legs
        };
        // Across the lap, from its first pass towards the later one beside it.
        let side = (flat(&pts[to]) - flat(&pts[from])).dot(u.perp());
        let v = u.perp() * side.signum();
        let across = |p: &DVec3| (flat(p) - flat(&pts[from])).dot(v);
        let (inner, outer) = (
            across(&pts[to]),
            ring.iter().map(across).fold(0.0, f64::max),
        );
        // Half the room between the later pass and the far leg: the tighter hairpin.
        let slot = 0.5 * (outer - inner);
        let mid = flat(&pts[from]) + v * (0.5 * (inner + outer));
        let along = |p: &DVec3| (flat(p) - mid).dot(u);
        let (lo, hi) = ring
            .iter()
            .map(along)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), s| {
                (l.min(s), h.max(s))
            });
        let reach = (0.5 * (hi - lo) - slot).max(0.0);
        let centre = mid + u * (0.5 * (lo + hi));
        let (a, b) = (centre - u * reach, centre + u * reach);
        // The rim: the first lap, as far as the later pass comes beside its start.
        let rim = (first, (first + (to - from)).min(end));
        let outs: Vec<f64> = pts[rim.0..=rim.1]
            .iter()
            .map(|p| from_line(flat(p), a, b))
            .collect();
        let far = outs.iter().copied().fold(0.0, f64::max);
        if !(inner > LAP_SAME && slot >= 5.0 && far <= 34.0) {
            return None;
        }
        let mean = outs.iter().sum::<f64>() / outs.len() as f64;
        let (top, floor) = (pts[first].y + 4.5, pts[end].y - 1.5);
        let y = 0.5 * (top + floor);
        Some(Well {
            a: DVec3::new(a.x, y, a.y),
            b: DVec3::new(b.x, y, b.y),
            radius: mean - q.well,
            low: pts[end].y,
            half: 0.5 * (top - floor),
            least: mean - q.well,
            key,
            round: (first, end),
            lowest: rim,
            far,
            closed: true,
        })
    }

    /// How far the wall is from the well's middle line at the height `y`, before the
    /// rock's own play, on the side where the lowest lap's rails are at the height `low`
    /// and `out` from the middle line: at that lap's ledge, and stepped back over it
    /// ([`GrowParams::well_rise`]) a bracket's reach from that lap's rails or as far as the
    /// highest pass asks, whichever is further.
    pub fn wall(&self, y: f64, (low, out): (f64, f64), q: &GrowParams) -> f64 {
        let ledge = out - q.well;
        let back = (q.well_off + q.well).max(0.0).max(self.least - ledge);
        let rise = smooth(low + q.well_rise, low + q.well_rise + 2.5, y);
        // Rock carries one level. Where the track tightens as it goes down, its highest
        // pass rides the rim's rock, so its lowest lap has no ledge: the wall stands back
        // from it all the way down and it comes down on timber, onto the floor.
        let rim = smooth(1.5, 3.5, self.least - self.radius);
        ledge + back * (rise + (1.0 - rise) * rim)
    }

    /// The middle line of the well a track goes round over the lap `ring` (closed or
    /// nearly, seen from above), if that is a simple one: a circle, or two half turns with
    /// straights between.
    fn of(ring: &[DVec3]) -> Option<(DVec2, DVec2)> {
        let flat = |p: &DVec3| DVec2::new(p.x, p.z);
        let (m, u) = long_way(ring);
        let v = u.perp();
        let reach = |w: DVec2| {
            ring.iter()
                .map(|p| (flat(p) - m).dot(w).abs())
                .fold(0.0, f64::max)
        };
        let half = (reach(u) - reach(v)).max(0.0);
        let (a, b) = (m - u * half, m + u * half);
        let from = |p: &DVec3| from_line(flat(p), a, b);
        let near = ring.iter().map(from).fold(f64::INFINITY, f64::min);
        let far = ring.iter().map(from).fold(0.0, f64::max);
        (near >= 5.0 && far <= 34.0 && far - near <= 6.5).then_some((a, b))
    }
}

/// The middle of some points seen from above, and their long way by their spread.
fn long_way(ring: &[DVec3]) -> (DVec2, DVec2) {
    let flat = |p: &DVec3| DVec2::new(p.x, p.z);
    let m = ring.iter().map(flat).sum::<DVec2>() / ring.len() as f64;
    let (mut sxx, mut sxz, mut szz) = (0.0, 0.0, 0.0);
    for p in ring {
        let d = flat(p) - m;
        sxx += d.x * d.x;
        sxz += d.x * d.y;
        szz += d.y * d.y;
    }
    let turn = 0.5 * (2.0 * sxz).atan2(sxx - szz);
    (m, DVec2::new(turn.cos(), turn.sin()))
}

/// How far `p` is from the line from `a` to `b`, all seen from above.
fn from_line(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
    (a + ab * t).distance(p)
}

/// The tracks' layer at a point: the nearest air of the cuts and of the grown caves and
/// chambers (metres, positive in rock; the caves already held back by kept rock), the
/// nearest rock kept under a track (negative inside it), and how far the hollows' walls
/// move out.
struct Near {
    cut: f64,
    grown: f64,
    foot: f64,
    swell: f64,
    /// The nearest landing's rock alone (negative inside it): added rock, which a hollow
    /// of the first layer does not open either ([`LANDING_DEEP`]).
    land: f64,
}

/// The most strands told apart at one point; any more share the last one's place.
const NEAR_MOST: usize = 16;

/// The most junctions whose standing is told apart at one point ([`Strand::stand`]).
const STAND_MOST: usize = 4;

/// The nearest standing among those near a point that is not `own` (negative inside it).
fn stood(stands: &[(f64, Cell)], own: impl Fn(Cell) -> bool) -> f64 {
    stands
        .iter()
        .filter(|s| !own(s.1))
        .fold(f64::INFINITY, |m, s| m.min(s.0))
}

/// One strand near a point of the field: its cave there, the rock kept under it (under all
/// of it, and under what of it does not go round a well), and how high its rails are where
/// it is nearest.
#[derive(Clone, Copy)]
struct Kept {
    strand: u32,
    cave: f64,
    foot: f64,
    lead: f64,
    near: f64,
    rails: f64,
}

impl Kept {
    const NONE: Kept = Kept {
        strand: u32::MAX,
        cave: f64::INFINITY,
        foot: f64::INFINITY,
        lead: f64::INFINITY,
        near: f64::INFINITY,
        rails: 0.0,
    };
}

#[derive(Clone, Copy)]
enum Ref {
    Seg(u32, u32),
    Chamber(u32),
    Well(u32),
}

/// Why a stretch of a link's track is held as it is, for a tool to print ([`Grown::why`]).
pub struct Why {
    pub site: choose::Site,
    /// Every kind the site admits: whether it stands in the rock, whether it is clear of
    /// every cart's space.
    pub kinds: Vec<(crate::supports::Kind, bool, bool)>,
    /// Each of those kinds, and a bridge of beams and a plain truss, as one run over the
    /// whole stretch: the cart's space its timber would be in, if any.
    pub spans: Vec<(crate::supports::Kind, Option<InWay>)>,
}

/// The cart's space a beam is in: the link, the point of it, and whether that is the stretch
/// the beam's own support holds.
pub type InWay = ((Cell, Cell), usize, bool);

/// How far the rock kept under a track draws back out of a cave it passes `higher` metres
/// over: not at all a metre short of [`GrowParams::over`], wholly a metre past it (the
/// rock carries one level, timber the next), and in between by degrees, so that the kept
/// rock tapers away along two tracks that part in height and does not end in a cliff.
fn passes_over(higher: f64, q: &GrowParams) -> f64 {
    12.0 * smooth(q.over - 1.0, q.over + 1.0, higher)
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn cell_hash(c: Cell) -> u64 {
    hash3(c[0] as u64, c[1] as u64, c[2] as u64)
}

fn pair_hash(seed: u64, a: (Cell, Cell), b: (Cell, Cell)) -> u64 {
    let (ka, kb) = (
        hash3(cell_hash(a.0), cell_hash(a.1), 1),
        hash3(cell_hash(b.0), cell_hash(b.1), 1),
    );
    hash3(seed, ka.min(kb) ^ ka.max(kb).rotate_left(29), P_VIEW)
}

/// The value gradient noise is over for `share` of the world (a normal's quantile, by
/// Acklam's fit; good to a few thousandths).
fn noise_over(share: f64) -> f64 {
    let p = (1.0 - share).clamp(1e-6, 1.0 - 1e-6);
    let q = p - 0.5;
    let z = if q.abs() <= 0.425 {
        let r = q * q;
        q * (((-25.445_87 * r + 41.391_663) * r - 18.615_43) * r + 2.506_628)
            / ((((3.130_347 * r - 21.062_244) * r + 23.083_368) * r - 8.473_511) * r + 1.0)
    } else {
        let r = if q < 0.0 { p } else { 1.0 - p };
        let r = (-r.ln()).ln();
        let x = 0.337_475 + r * (0.976_169 + r * (0.160_798 + r * (0.027_644 + r * 0.003_841)));
        if q < 0.0 {
            -x
        } else {
            x
        }
    };
    z * NOISE_SPREAD
}

/// The ways a point looks for a hollow near it: the six axes and the eight diagonals.
fn ways() -> [DVec3; 14] {
    let d = 1.0 / 3f64.sqrt();
    [
        DVec3::X,
        -DVec3::X,
        DVec3::Y,
        -DVec3::Y,
        DVec3::Z,
        -DVec3::Z,
        DVec3::new(d, d, d),
        DVec3::new(d, d, -d),
        DVec3::new(d, -d, d),
        DVec3::new(d, -d, -d),
        DVec3::new(-d, d, d),
        DVec3::new(-d, d, -d),
        DVec3::new(-d, -d, d),
        DVec3::new(-d, -d, -d),
    ]
}

impl Strand {
    /// A link's track and how open the rock is along it from the first layer alone. `pts`
    /// are its rails every [`STEP`] metres ([`crate::link::Link::points`]); `region` must
    /// cover them and [`GrowParams::near`] round them.
    pub fn new(
        seed: u64,
        q: &GrowParams,
        region: &Region,
        key: (Cell, Cell),
        pts: Vec<DVec3>,
    ) -> Self {
        let over = noise_over(q.zone_share);
        let zone_key = hash3(seed, 0, P_ZONE);
        let raw: Vec<f64> = pts
            .iter()
            .map(|&p| {
                let at = p + DVec3::Y * q.cut_up;
                let mut open: f64 = 0.0;
                // A hollow near, the nearer the more open.
                if q.near > 0.0 {
                    let d = region.sd(at).0;
                    if d < 0.0 {
                        open = 1.0;
                    } else if d < 2.0 * q.near {
                        'look: for k in 1..=4 {
                            let r = q.near * k as f64 / 4.0;
                            for w in ways() {
                                if region.sd(at + w * r).0 < 0.0 {
                                    open = 1.0 - (r - 0.125 * q.near) / q.near;
                                    break 'look;
                                }
                            }
                        }
                    }
                }
                // Inside a system of hollows: a cave of the track's own, more open in places.
                if q.system > 0.0 {
                    let inside = region.hollows.system_at(at, q.system_in);
                    if inside > 0.0 {
                        let more = (0.5
                            + 0.5 * gradient_noise(zone_key ^ 0x5EED, at / q.zone_wave) / 0.6)
                            .clamp(0.0, 1.0);
                        open = open.max(inside * (q.system + (1.0 - q.system) * more));
                    }
                }
                // Cavey rock besides.
                if q.zone_share > 0.0 {
                    let z = gradient_noise(zone_key, at / q.zone_wave);
                    open = open.max(q.zone_open * smooth(over - 0.03, over + 0.05, z));
                }
                open
            })
            .collect();
        let n = pts.len();
        let layers = (key.0[1] - key.1[1]).abs().max(1) as f64;
        let fall = match (pts.first(), pts.last()) {
            (Some(a), Some(b)) => (a.y - b.y).abs(),
            _ => 0.0,
        };
        let stand_deep = (STAND_SHARE * 2.0 * fall / layers).clamp(STAND_DEEP.0, STAND_DEEP.1);
        let mut s = Self {
            key,
            pts,
            open: raw.clone(),
            raw,
            across: vec![0.0; n],
            up: vec![0.0; n],
            centre: vec![DVec3::ZERO; n],
            lat: vec![DVec3::X; n],
            made: vec![Made::Drift; n],
            round: Vec::new(),
            ups: Vec::new(),
            unkept: vec![0.0; n],
            slot: vec![0.0; n],
            slot_side: vec![[0.0; 2]; n],
            landing: vec![0.0; n],
            stand: vec![0.0; n],
            stand_from: vec![true; n],
            stand_deep,
            landing_side: vec![LANDING_SIDE; n],
            lands: [true; 2],
        };
        s.lat = (0..n).map(|i| s.right(i)).collect();
        s
    }

    /// The same strand, with whether the junctions at its first and at its last point may
    /// stand on a landing ([`Strand::lands`]).
    pub fn landed(mut self, ends: [bool; 2]) -> Self {
        self.lands = ends;
        self
    }

    /// The same strand with its track's bank: the rail plane's up at every point (a link's
    /// frames). Without it the track is taken to be level across.
    pub fn banked(mut self, ups: Vec<DVec3>) -> Self {
        if ups.len() == self.pts.len() {
            self.ups = ups;
        }
        self
    }

    /// The rail plane across the track on the segment from point `i`, `t` of the way to
    /// the next: to the right and up, banked as the track is.
    pub fn across_at(&self, i: usize, t: f64) -> (DVec3, DVec3) {
        let tangent = (self.pts[i + 1] - self.pts[i]).normalize_or(DVec3::X);
        let (right, up) = level_basis(tangent);
        if self.ups.is_empty() {
            return (right, up);
        }
        let lean = self.ups[i].lerp(self.ups[i + 1], t);
        let up = (lean - tangent * lean.dot(tangent)).normalize_or(up);
        (tangent.cross(up), up)
    }

    /// The level way to the right of the rails at point `i`.
    pub fn right(&self, i: usize) -> DVec3 {
        let (a, b) = (
            self.pts[i.saturating_sub(1)],
            self.pts[(i + 1).min(self.pts.len() - 1)],
        );
        let t = b - a;
        DVec3::new(-t.z, 0.0, t.x).normalize_or(DVec3::X)
    }

    /// The track's length: its points are [`STEP`] apart along it, the last one nearer.
    pub fn length(&self) -> f64 {
        let n = self.pts.len();
        if n < 2 {
            return 0.0;
        }
        (n - 2) as f64 * STEP + self.pts[n - 2].distance(self.pts[n - 1])
    }

    /// The bed `s` metres along the track, as a level frame: what holds the track is built
    /// level (W1: over 12 degrees the bed stays level and the high rail rides on cribs),
    /// so this is the frame the supports are asked with. Under banked track it lies lower
    /// than the rails' middle by as much as the low side of the cart's space dips, so that
    /// no timber of the bed is in that space.
    pub fn frame(&self, s: f64) -> Frame {
        let (i, t, f) = self.rails(s);
        if self.ups.is_empty() {
            return f;
        }
        let dip = self.across_at(i, t).1.dot(f.right).abs();
        Frame {
            pos: f.pos - f.up * (crate::density::ENVELOPE_HALF_WIDTH * dip),
            ..f
        }
    }

    /// The rails `s` metres along the track, banked as the track is.
    pub fn frame_banked(&self, s: f64) -> Frame {
        let (i, t, f) = self.rails(s);
        if self.ups.is_empty() {
            return f;
        }
        let lean = self.across_at(i, t).1;
        let up = (lean - f.tangent * lean.dot(f.tangent)).normalize_or(f.up);
        Frame {
            up,
            right: f.tangent.cross(up),
            ..f
        }
    }

    /// The rails' middle and heading `s` metres along the track, level across, with the
    /// segment it is on and how far along that.
    fn rails(&self, s: f64) -> (usize, f64, Frame) {
        let n = self.pts.len();
        let i = ((s / STEP).floor().max(0.0) as usize).min(n.saturating_sub(2));
        let len = if i + 2 == n {
            self.pts[i].distance(self.pts[i + 1]).max(1e-6)
        } else {
            STEP
        };
        let t = ((s - i as f64 * STEP) / len).clamp(0.0, 1.0);
        // A curve through the points, bent as its neighbours ask.
        let at = |k: isize| self.pts[(i as isize + k).clamp(0, n as isize - 1) as usize];
        let (p0, p1, p2, p3) = (at(-1), at(0), at(1), at(2));
        let (m1, m2) = ((p2 - p0) * 0.5, (p3 - p1) * 0.5);
        let (t2, t3) = (t * t, t * t * t);
        let pos = p1 * (2.0 * t3 - 3.0 * t2 + 1.0)
            + m1 * (t3 - 2.0 * t2 + t)
            + p2 * (3.0 * t2 - 2.0 * t3)
            + m2 * (t3 - t2);
        let tangent = (p1 * (6.0 * t2 - 6.0 * t)
            + m1 * (3.0 * t2 - 4.0 * t + 1.0)
            + p2 * (6.0 * t - 6.0 * t2)
            + m2 * (3.0 * t2 - 2.0 * t))
            .normalize_or((p2 - p1).normalize_or(DVec3::X));
        let (right, up) = level_basis(tangent);
        (
            i,
            t,
            Frame {
                pos,
                tangent,
                up,
                right,
                curvature: DVec3::ZERO,
            },
        )
    }

    /// Spreads `open` along the track: a cave narrows to nothing over [`GrowParams::taper`].
    fn spread(open: &mut [f64], taper: f64) {
        let fall = STEP / taper.max(STEP);
        for i in 1..open.len() {
            open[i] = open[i].max(open[i - 1] - fall);
        }
        for i in (0..open.len().saturating_sub(1)).rev() {
            open[i] = open[i].max(open[i + 1] - fall);
        }
    }
}

/// The field of the three layers round some links.
pub struct Grown {
    pub seed: u64,
    pub params: GrowParams,
    pub region: Region,
    pub strands: Vec<Strand>,
    pub chambers: Vec<Chamber>,
    pub wells: Vec<Well>,
    by_key: HashMap<(Cell, Cell), usize>,
    grid: HashMap<[i32; 3], Vec<Ref>>,
    /// The strands at each node, each with whether it starts there, in the order of their
    /// keys.
    lines_at: HashMap<Cell, Vec<(u32, bool)>>,
}

/// Two ends of strands this near are the same place (the lines are joined there; at a
/// flyover the two lines' ends are metres apart).
const JOIN_NEAR: f64 = 0.3;

fn grid_of(p: DVec3) -> [i32; 3] {
    [
        (p.x / GRID).floor() as i32,
        (p.y / GRID).floor() as i32,
        (p.z / GRID).floor() as i32,
    ]
}

/// The nearest point of the segment `a`-`b` to `p`, as its share of the way from `a`.
fn along(p: DVec3, a: DVec3, b: DVec3) -> f64 {
    let ab = b - a;
    let l2 = ab.length_squared();
    if l2 < 1e-12 {
        0.0
    } else {
        ((p - a).dot(ab) / l2).clamp(0.0, 1.0)
    }
}

impl Grown {
    /// The field round `strands`: every link that comes within [`GrowParams::far`] of where
    /// the field will be asked must be among them (more do no harm, and change nothing
    /// there). `region` must cover the places asked.
    pub fn new(seed: u64, params: GrowParams, region: Region, mut strands: Vec<Strand>) -> Self {
        let q = &params;
        strands.sort_by_key(|s| s.key);
        strands.dedup_by_key(|s| s.key);
        for s in &mut strands {
            s.open = s.raw.clone();
        }
        let by_key: HashMap<(Cell, Cell), usize> = strands
            .iter()
            .enumerate()
            .map(|(i, s)| (s.key, i))
            .collect();

        // Wells: what a track goes round where it comes back over itself, and the stretch
        // of it that goes round (which has no cave of its own).
        let mut wells: Vec<Well> = Vec::new();
        let mut round: Vec<Vec<(usize, usize)>> = vec![Vec::new(); strands.len()];
        for (si, s) in strands.iter_mut().enumerate() {
            for w in Well::round(s.key, &s.pts, q) {
                round[si].push(w.round);
                wells.push(w);
            }
            s.round = round[si].clone();
        }

        // The rock kept under a track stands only where no track passes under it (its own
        // lower lap, the line under a flyover): there the lower track's cut would leave a
        // block of it hanging between the two. Seen from above, a lower track nearer than
        // its cut and the kept rock's width together takes all of it away, and it comes
        // back over the next 4 m.
        let under = Under::new(&strands, q.cut + LANDING_MOST + 4.0);
        {
            let reach = q.cut + q.foot + 4.0;
            let unkept: Vec<Vec<f64>> = (0..strands.len())
                .map(|si| {
                    (0..strands[si].pts.len())
                        .map(|i| {
                            let least = under.nearest(&strands, si, i, (UNDER_LEAST, q.foot_deep));
                            let gone = 1.0 - smooth(q.cut + q.foot, reach, least);
                            gone * (q.foot + 2.0)
                        })
                        .collect()
                })
                .collect();
            for (s, u) in strands.iter_mut().zip(unkept) {
                s.unkept = u;
            }
        }

        // Chambers: where two tracks that share no node pass near each other.
        let mut chambers = Vec::new();
        if q.view_chance > 0.0 && q.view > 0.0 {
            let cell = q.view;
            let of = |p: DVec3| {
                [
                    (p.x / cell).floor() as i32,
                    (p.y / cell).floor() as i32,
                    (p.z / cell).floor() as i32,
                ]
            };
            let mut bins: HashMap<[i32; 3], Vec<(u32, u32)>> = HashMap::new();
            for (si, s) in strands.iter().enumerate() {
                for (i, p) in s.pts.iter().enumerate() {
                    bins.entry(of(*p)).or_default().push((si as u32, i as u32));
                }
            }
            // The nearest pass of each pair.
            let mut nearest: HashMap<(u32, u32), (f64, u32, u32)> = HashMap::new();
            for (si, s) in strands.iter().enumerate() {
                for (i, p) in s.pts.iter().enumerate() {
                    let c = of(*p);
                    for dx in -1..=1 {
                        for dy in -1..=1 {
                            for dz in -1..=1 {
                                let Some(bin) = bins.get(&[c[0] + dx, c[1] + dy, c[2] + dz]) else {
                                    continue;
                                };
                                for &(sj, j) in bin {
                                    if sj as usize <= si {
                                        continue;
                                    }
                                    let d = p.distance(strands[sj as usize].pts[j as usize]);
                                    if d >= q.view {
                                        continue;
                                    }
                                    let e = nearest.entry((si as u32, sj)).or_insert((
                                        f64::INFINITY,
                                        0,
                                        0,
                                    ));
                                    // Ties by the points' places in their strands, so that
                                    // the order of the bins does not matter.
                                    if (d, i as u32, j) < (e.0, e.1, e.2) {
                                        *e = (d, i as u32, j);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            let mut passes: Vec<_> = nearest.into_iter().collect();
            passes.sort_by_key(|x| x.0);
            for ((sa, sb), (d, ia, ib)) in passes {
                let (ka, kb) = (strands[sa as usize].key, strands[sb as usize].key);
                let shared = ka.0 == kb.0 || ka.0 == kb.1 || ka.1 == kb.0 || ka.1 == kb.1;
                // Nearer than two cuts they run into each other: not this layer's to mend.
                if shared || d < 3.0 * q.cut {
                    continue;
                }
                let chance = (pair_hash(seed, ka, kb) >> 11) as f64 / (1u64 << 53) as f64;
                if chance >= q.view_chance {
                    continue;
                }
                // Also where one passes steeply over the other, a shaft from the upper down
                // onto the lower: in the lattice every pair that passes in sight does, one
                // two layers under the other, and a rule against it left the world without
                // a view between two lines (review-w2, 2026-12-23). What holds the upper
                // one over such a shaft is the supports' to find.
                let radius = (0.28 * d + 4.5).clamp(6.0, 13.0);
                let tall = 0.75;
                // Its floor a little under the rails where it lies level.
                let up = DVec3::Y * (tall * radius - 1.5);
                chambers.push(Chamber {
                    a: strands[sa as usize].pts[ia as usize] + up,
                    b: strands[sb as usize].pts[ib as usize] + up,
                    radius,
                    tall,
                    apart: d,
                    between: (ka, kb),
                    room: false,
                    strands: (sa, sb),
                });
                for (s, at) in [(sa, ia), (sb, ib)] {
                    let open = &mut strands[s as usize].open;
                    for (j, o) in open.iter_mut().enumerate() {
                        let far = (j as f64 - at as f64).abs() * STEP;
                        *o = o.max(0.8 * (1.0 - far / 30.0));
                    }
                }
            }
        }

        // The taper along each track, and through the nodes: every line at a node is as open
        // there as the most open of them.
        let mut tapered: Vec<Vec<f64>> = strands
            .iter()
            .map(|s| {
                let mut o = s.open.clone();
                Strand::spread(&mut o, q.taper);
                o
            })
            .collect();
        let mut at_node: HashMap<Cell, (f64, usize)> = HashMap::new();
        let mut heights: HashMap<Cell, (f64, f64)> = HashMap::new();
        for (s, o) in strands.iter().zip(&tapered) {
            if o.is_empty() {
                continue;
            }
            let last = o.len() - 1;
            for (cell, v, y) in [
                (s.key.0, o[0], s.pts[0].y),
                (s.key.1, o[last], s.pts[last].y),
            ] {
                let e = at_node.entry(cell).or_insert((0.0, 0));
                e.0 = e.0.max(v);
                e.1 += 1;
                let h = heights.entry(cell).or_insert((y, y));
                *h = (h.0.min(y), h.1.max(y));
            }
        }
        // Where lines pass one over the other at a node (a flyover) the rock is open
        // whatever it is, so that each is in the other's sight.
        if q.room > 0.0 {
            for (cell, (low, high)) in &heights {
                if high - low > 3.0 {
                    let e = at_node.get_mut(cell).unwrap();
                    e.0 = e.0.max(q.room);
                }
            }
        }
        for (s, o) in strands.iter().zip(&mut tapered) {
            if o.is_empty() {
                continue;
            }
            let last = o.len() - 1;
            for (cell, from_start) in [(s.key.0, true), (s.key.1, false)] {
                let (open, lines) = at_node[&cell];
                let at = if from_start { 0 } else { last };
                o[at] = o[at].max(open);
                // A junction in open rock is a room.
                if q.room > 0.0 && lines >= 3 && open >= q.drift_under {
                    let reach = (q.room_reach / STEP).ceil() as usize;
                    for k in 0..=reach.min(last) {
                        let j = if from_start { k } else { last - k };
                        let v = q.room * (1.0 - k as f64 * STEP / q.room_reach);
                        o[j] = o[j].max(v);
                    }
                }
            }
            Strand::spread(o, q.taper);
        }
        // Round a well the track is on its ledge: no cave of its own there, and one that
        // tapers to nothing towards it.
        for (o, round) in tapered.iter_mut().zip(&round) {
            for &(first, end) in round {
                for (k, v) in o.iter_mut().enumerate() {
                    let away = first.saturating_sub(k).max(k.saturating_sub(end));
                    *v = v.min(away as f64 * STEP / q.taper.max(STEP));
                }
            }
        }

        // A junction's room reaches between its lines: where two lines leave a junction in
        // open rock, or two come into it, the rock between them is open for as long as both
        // are still open and no further apart than `between`. Pieces every 6 m along the two,
        // each from one line to the other at the same distance from the junction, so the
        // room's floor falls (or rises) with both.
        let mut lines_at: HashMap<Cell, Vec<(u32, bool)>> = HashMap::new();
        for (si, s) in strands.iter().enumerate() {
            if s.pts.len() >= 2 {
                lines_at.entry(s.key.0).or_default().push((si as u32, true));
                lines_at
                    .entry(s.key.1)
                    .or_default()
                    .push((si as u32, false));
            }
        }
        for there in lines_at.values_mut() {
            there.sort_unstable_by_key(|(si, from)| (strands[*si as usize].key, *from));
        }
        // Which ends are at a junction: three or more lines at one place.
        let end_of = |si: u32, from: bool| {
            let pts = &strands[si as usize].pts;
            if from {
                pts[0]
            } else {
                pts[pts.len() - 1]
            }
        };
        let junction: Vec<[bool; 2]> = strands
            .iter()
            .enumerate()
            .map(|(si, s)| {
                [(s.key.0, true), (s.key.1, false)].map(|(cell, from)| {
                    s.pts.len() >= 2
                        && lines_at[&cell]
                            .iter()
                            .filter(|(o, f)| {
                                end_of(*o, *f).distance(end_of(si as u32, from)) < JOIN_NEAR
                            })
                            .count()
                            >= 3
                })
            })
            .collect();

        // A junction's standing and its landing ([`Strand::stand`], [`GrowParams::landing`]):
        // how much of each every point has, by how near the other lines of its junction run.
        // The standing at every junction, the landing where its lines say so
        // ([`Strand::lands`]).
        if q.landing > 0.0 && q.foot > 0.0 {
            let reach = (LANDING_REACH / STEP) as usize;
            let mut landing: Vec<Vec<f64>> =
                strands.iter().map(|s| vec![0.0; s.pts.len()]).collect();
            let mut stand = landing.clone();
            let mut stand_from: Vec<Vec<bool>> =
                strands.iter().map(|s| vec![true; s.pts.len()]).collect();
            for (si, s) in strands.iter().enumerate() {
                let last = s.pts.len().saturating_sub(1);
                for (e, (cell, from)) in [(s.key.0, true), (s.key.1, false)].into_iter().enumerate()
                {
                    if !junction[si][e] {
                        continue;
                    }
                    let here = end_of(si as u32, from);
                    for k in 0..=reach.min(last) {
                        let i = if from { k } else { last - k };
                        let p = s.pts[i];
                        // The nearest of the other lines joined there, each as far along
                        // as a landing reaches and a little more.
                        let mut gap = f64::INFINITY;
                        for &(o, of) in &lines_at[&cell] {
                            let other = &strands[o as usize].pts;
                            if (o as usize == si && of == from)
                                || end_of(o, of).distance(here) >= JOIN_NEAR
                            {
                                continue;
                            }
                            let n = other.len() - 1;
                            for j in 0..(reach + 4).min(n) {
                                let (a, b) = if of {
                                    (other[j], other[j + 1])
                                } else {
                                    (other[n - j], other[n - j - 1])
                                };
                                gap = gap.min(p.distance(a + (b - a) * along(p, a, b)));
                            }
                        }
                        let beside = 1.0 - smooth(q.landing, q.landing + 5.0, gap);
                        let far =
                            1.0 - smooth(LANDING_REACH - 15.0, LANDING_REACH, k as f64 * STEP);
                        // No wider than leaves a track that passes near under it clear of
                        // it: over that track a landing would be a thin roof.
                        let low = under.nearest(&strands, si, i, (LANDING_UNDER, LANDING_OVER));
                        let clear =
                            ((low - q.cut - q.foot) / (LANDING_SIDE - q.foot)).clamp(0.0, 1.0);
                        let w = (beside * far).min(clear);
                        if w > stand[si][i] {
                            stand[si][i] = w;
                            stand_from[si][i] = from;
                        }
                        if s.lands[e] {
                            landing[si][i] = landing[si][i].max(beside * far).min(clear);
                        }
                    }
                }
            }
            // How far to each side: its edge off every track that runs along under it and
            // through its rock ([`LANDING_PAST`]).
            let sides: Vec<Vec<f64>> = (0..strands.len())
                .map(|si| {
                    (0..strands[si].pts.len())
                        .map(|i| {
                            if stand[si][i] <= 0.0 {
                                return LANDING_SIDE;
                            }
                            let lower =
                                under.section(&strands, si, i, (LANDING_OVER, LANDING_DEEP));
                            // The tracks an edge there would be over, or a thin wall beside.
                            let over = |edge: f64| {
                                lower.iter().copied().filter(move |&d| {
                                    edge > d - q.cut && edge < d + q.cut + LANDING_PAST
                                })
                            };
                            // Carried past them all, where that is not too wide.
                            let mut edge = LANDING_SIDE;
                            while let Some(d) = over(edge).reduce(f64::max) {
                                edge = d + q.cut + LANDING_PAST;
                            }
                            if edge <= LANDING_MOST {
                                return edge;
                            }
                            // Or ended short of the nearest of them.
                            let mut edge = LANDING_SIDE;
                            while let Some(d) = over(edge).reduce(f64::min) {
                                edge = d - q.cut;
                            }
                            edge.max(q.foot)
                        })
                        .collect()
                })
                .collect();
            let weights = landing.into_iter().zip(stand).zip(stand_from).zip(sides);
            for (s, (((l, st), from), side)) in strands.iter_mut().zip(weights) {
                s.landing = l;
                s.stand = st;
                s.stand_from = from;
                s.landing_side = side;
            }
        }
        if q.room > 0.0 && q.between > 0.0 {
            let mut cells: Vec<Cell> = lines_at.keys().copied().collect();
            cells.sort_unstable();
            for cell in cells {
                let (open, lines) = at_node[&cell];
                if lines < 3 || open < q.drift_under {
                    continue;
                }
                let mut there = lines_at[&cell].clone();
                there.sort_unstable_by_key(|(si, _)| strands[*si as usize].key);
                for (x, &(sa, from_a)) in there.iter().enumerate() {
                    for &(sb, from_b) in &there[x + 1..] {
                        if from_a != from_b {
                            continue;
                        }
                        let (a, b) = (&strands[sa as usize], &strands[sb as usize]);
                        let (oa, ob) = (&tapered[sa as usize], &tapered[sb as usize]);
                        let (na, nb) = (a.pts.len() - 1, b.pts.len() - 1);
                        let mut k = 2;
                        while k <= na.min(nb) {
                            let (ia, ib) = if from_a { (k, k) } else { (na - k, nb - k) };
                            let (pa, pb) = (a.pts[ia], b.pts[ib]);
                            let apart = pa.distance(pb);
                            if apart > q.between || oa[ia] < q.drift_under || ob[ib] < q.drift_under
                            {
                                break;
                            }
                            let radius = (5.5 + 0.09 * apart).min(11.0);
                            let tall = 0.8;
                            // Its floor a little under the rails.
                            let up = DVec3::Y * (tall * radius - 1.5);
                            chambers.push(Chamber {
                                a: pa + up,
                                b: pb + up,
                                radius,
                                tall,
                                apart,
                                between: (a.key, b.key),
                                room: true,
                                strands: (sa, sb),
                            });
                            k += 2;
                        }
                    }
                }
            }
        }

        // In a room: how much each point of a line is in a piece of its junction's room or in
        // a chamber between two tracks (1 inside it, less past it, nothing [`ROOM_PAST`]
        // further). A room takes the wall from beside the rails, so there the line's own
        // cave is no chasm under it: its floor stays where a trestle reaches.
        let mut roomy: Vec<Vec<f64>> = strands.iter().map(|s| vec![0.0; s.pts.len()]).collect();
        for c in &chambers {
            let reach = c.radius * (1.0 + q.rough) + 2.0;
            for si in [c.strands.0 as usize, c.strands.1 as usize] {
                for (i, p) in strands[si].pts.iter().enumerate() {
                    let at = *p + DVec3::Y * q.cut_up;
                    let d = at.distance(c.a + (c.b - c.a) * along(at, c.a, c.b));
                    let w = 1.0 - smooth(reach, reach + ROOM_PAST, d);
                    if w > roomy[si][i] {
                        roomy[si][i] = w;
                    }
                }
            }
        }

        // The cave at every point.
        let key = |purpose: u64| hash3(seed, 0, purpose);
        for (si, (s, open)) in strands.iter_mut().zip(tapered).enumerate() {
            let last = s.pts.len().saturating_sub(1);
            for i in 0..s.pts.len() {
                let p = s.pts[i];
                let o = open[i];
                let at = p + DVec3::Y * q.cut_up;
                let hollow = region.sd(at);
                if o < q.drift_under {
                    s.across[i] = 0.0;
                    s.up[i] = 0.0;
                    s.centre[i] = at;
                    s.made[i] = if hollow.0 < 0.0 {
                        Made::Hollow(hollow.1)
                    } else {
                        Made::Drift
                    };
                    continue;
                }
                let u = (o - q.drift_under) / (1.0 - q.drift_under);
                let unit = |purpose: u64, wave: f64| {
                    (0.5 + 0.5 * gradient_noise(key(purpose), p / wave) / 0.6).clamp(0.0, 1.0)
                };
                // The tube: a bore where the rock is barely open, wider where it is more.
                let big = q.bore + (q.most - q.bore) * (0.4 + 0.6 * unit(P_SIZE, 55.0));
                let r = q.bore + (big - q.bore) * smooth(0.15, 1.0, u);
                let t01 = unit(P_TALL, 70.0);
                let tall = q.tall.0 + (q.tall.1 - q.tall.0) * t01;
                // Where it spreads, and which way: flat (a cavern) or on edge (a chasm). Near
                // the line between the two kinds it stays a tube, so one turns into the
                // other through a cave.
                let kind = gradient_noise(key(P_KIND), p / 300.0);
                let flat_over = noise_over(q.flat_share);
                let w = 0.5 + gradient_noise(key(P_WIDE), p / 240.0);
                let wide = smooth(1.0 - q.spread_share - 0.15, 1.0 - q.spread_share + 0.2, w)
                    * smooth(0.0, 0.05, (kind - flat_over).abs())
                    * smooth(0.4, 1.0, u);
                let flat = kind > flat_over;
                let (thin_most, band_most) = if flat { q.cavern } else { q.chasm };
                let grow = |from: f64, to: f64, by: f64| from + (to - from).max(0.0) * by;
                let (across, up) = if flat {
                    (
                        grow(r, 0.5 * band_most, wide * wide),
                        grow(r * tall, 0.5 * thin_most, t01 * wide),
                    )
                } else {
                    (
                        grow(r, 0.5 * thin_most, t01 * wide),
                        grow(r * tall, 0.5 * band_most, wide * wide),
                    )
                };
                // The floor: mostly near the rails, now and then well under them.
                let f01 = unit(P_FLOOR, 45.0);
                let floor = ((0.08 + 0.6 * f01 * f01) * up).min(6.0);
                // A junction lies on the floor, and its lines come down to it.
                let to_node = [(junction[si][0], i), (junction[si][1], last - i)]
                    .into_iter()
                    .filter(|(at, _)| *at)
                    .map(|(_, k)| k as f64 * STEP)
                    .fold(f64::INFINITY, f64::min);
                let own = if q.node_floor > 0.0 {
                    smooth(q.node_floor, 2.0 * q.node_floor, to_node)
                } else {
                    1.0
                };
                let least = (0.08 * up).min(1.0);
                let floor = least + (floor - least).max(0.0) * own;
                // Beside: the track anywhere between the cave's walls; in a chasm along
                // one wall or the other, and at any height in it. A chasm's wall is what
                // carries the track, so there is none under a line where it has no wall to
                // count on: in a room; near a hollow of the first layer, which opens the
                // wall beside it; on a bend banked past what a bracket's arm reaches a wall
                // at (the arm lies in the ties' plane). There the floor stays a trestle's.
                let side = (gradient_noise(key(P_SIDE), p / 60.0) / 0.6).clamp(-1.0, 1.0);
                let by_hollow = 1.0 - smooth(HOLLOW_NEAR, HOLLOW_NEAR + 6.0, hollow.0);
                let bank = s
                    .ups
                    .get(i)
                    .map_or(0.0, |u| u.y.clamp(-1.0, 1.0).acos().to_degrees());
                let on_bend = smooth(BANK_WALL.0, BANK_WALL.1, bank);
                let chasm = if flat {
                    0.0
                } else {
                    wide * own * (1.0 - roomy[si][i]) * (1.0 - by_hollow) * (1.0 - on_bend)
                };
                let beside = 0.75 * side + (side * 3.0).clamp(-1.0, 1.0) * 0.25 * chasm;
                let high = (2.0 * unit(P_WAVE, 110.0) - 1.0) * 0.9 * (up - q.cut - 0.6).max(0.0);
                let lift = (up - floor) * (1.0 - chasm) + (q.cut_up + high) * chasm;
                // Where the floor is past a trestle's reach it is a wall that carries the
                // track: the cave is no wider there than leaves the nearer wall within
                // [`CHASM_WALL`] of the rails, wherever between its walls the track is.
                let deep = up - lift;
                let b = beside.abs().min(0.999);
                let fit = (CHASM_WALL - (q.cut + 0.4) * b) / (1.0 - b);
                let wall = smooth(TRESTLE_FLOOR, 2.0 * TRESTLE_FLOOR, deep);
                let across = across - (across - fit).max(0.0) * wall;
                let room = (across - q.cut - 0.4).max(0.0);
                s.across[i] = across;
                s.up[i] = up;
                s.centre[i] = p + DVec3::Y * lift + s.lat[i] * (beside * room);
                s.made[i] = if hollow.0 < 0.0 {
                    Made::Hollow(hollow.1)
                } else if across.min(up) < q.bore + 1.2 && across.max(up) < q.bore + 2.4 {
                    Made::Bore
                } else {
                    Made::Cave
                };
            }
            s.open = open;
        }

        // The index.
        let mut grid: HashMap<[i32; 3], Vec<Ref>> = HashMap::new();
        let mut put = |lo: DVec3, hi: DVec3, r: Ref| {
            let (a, b) = (grid_of(lo), grid_of(hi));
            for x in a[0]..=b[0] {
                for y in a[1]..=b[1] {
                    for z in a[2]..=b[2] {
                        grid.entry([x, y, z]).or_default().push(r);
                    }
                }
            }
        };
        let swell = 1.0 + q.rough;
        for (si, s) in strands.iter().enumerate() {
            for i in 0..s.pts.len().saturating_sub(1) {
                let up = DVec3::Y * q.cut_up;
                let (a, b) = (s.pts[i] + up, s.pts[i + 1] + up);
                let reach = if q.swell > 0.0 && (s.open[i] > 0.0 || s.open[i + 1] > 0.0) {
                    q.swell_reach.max(q.cut + SKIN)
                } else {
                    q.cut + SKIN
                };
                // Room for a thin roof cut away under it, and for a landing.
                let reach = if q.roof > 0.0 {
                    reach.max(SLOT_SIDE + SKIN)
                } else {
                    reach
                };
                let landed = s.stand[i] > 0.0 || s.stand[i + 1] > 0.0;
                let reach = if landed {
                    reach.max(s.landing_side[i].max(s.landing_side[i + 1]) + SKIN)
                } else {
                    reach
                };
                let mut lo = a.min(b) - DVec3::splat(reach);
                let mut hi = a.max(b) + DVec3::splat(reach);
                if q.foot > 0.0 {
                    let deep = if s.landing[i] > 0.0 || s.landing[i + 1] > 0.0 {
                        q.foot_deep.max(LANDING_DEEP)
                    } else if landed {
                        q.foot_deep.max(s.stand_deep)
                    } else {
                        q.foot_deep
                    };
                    lo.y = lo.y.min(a.y.min(b.y) - q.cut_up - deep - SKIN);
                }
                for j in [i, i + 1] {
                    if s.across[j] > 0.0 {
                        let play = EDGE_PLAY * swell;
                        let (w, h) = (s.across[j] * play + SKIN, s.up[j] * play + SKIN);
                        let e = DVec3::new(w, h, w);
                        lo = lo.min(s.centre[j] - e);
                        hi = hi.max(s.centre[j] + e);
                    }
                }
                put(lo, hi, Ref::Seg(si as u32, i as u32));
            }
        }
        for (ci, c) in chambers.iter().enumerate() {
            let r = c.radius * swell + SKIN;
            let e = DVec3::new(r, r * c.tall.max(1.0), r);
            put(c.a.min(c.b) - e, c.a.max(c.b) + e, Ref::Chamber(ci as u32));
        }
        for (wi, w) in wells.iter().enumerate() {
            let widest = w.wall(w.a.y + w.half, (w.low, w.far), q) + q.well_play.abs();
            let r = widest * (1.0 + WELL_ROUGH * q.rough) + q.well_shell.max(0.0) + SKIN;
            let e = DVec3::new(r, w.half + SKIN, r);
            put(w.a.min(w.b) - e, w.a.max(w.b) + e, Ref::Well(wi as u32));
        }

        let mut g = Self {
            seed,
            params,
            region,
            strands,
            chambers,
            wells,
            by_key,
            grid,
            lines_at,
        };
        g.cut_roofs();
        g
    }

    /// Sets every strand's [`Strand::slot`] and [`Strand::slot_side`] from the field as it
    /// stands without them.
    fn cut_roofs(&mut self) {
        let q = self.params;
        if q.roof <= 0.0 {
            return;
        }
        let me = &*self;
        let slots: Vec<(Vec<f64>, Vec<[f64; 2]>)> = me
            .strands
            .iter()
            .map(|s| {
                let n = s.pts.len();
                // A link's ends are not spared: a flyover's upper line lay on a slab
                // 0.75 m thick over 4.8 m of air (review-w2, 22 December).
                let cuts: Vec<(f64, [f64; 2])> = (0..n)
                    .map(|i| {
                        if s.landing[i] > 0.0 {
                            (0.0, [0.0; 2])
                        } else {
                            me.thin_roof(s, i)
                        }
                    })
                    .collect();
                // A point beside one that is cut is cut as deep, and as wide if it was not
                // cut itself: a segment is cut only where both its ends are.
                let beside = |i: usize| &cuts[i.saturating_sub(1)..(i + 2).min(n)];
                let deep = (0..n)
                    .map(|i| beside(i).iter().fold(0.0, |m: f64, c| m.max(c.0)))
                    .collect();
                let wide = (0..n)
                    .map(|i| {
                        if cuts[i].0 > 0.0 {
                            return cuts[i].1;
                        }
                        beside(i).iter().fold([0.0; 2], |m: [f64; 2], c| {
                            [m[0].max(c.1[0]), m[1].max(c.1[1])]
                        })
                    })
                    .collect();
                (deep, wide)
            })
            .collect();
        for (s, (deep, wide)) in self.strands.iter_mut().zip(slots) {
            s.slot = deep;
            s.slot_side = wide;
        }
    }

    /// How far under the rails at point `i` of `s` a thin roof has to be cut away
    /// ([`GrowParams::roof`]), and how far to the left and to the right of the rails; 0:
    /// the rock under the rails stands, or there is none.
    fn thin_roof(&self, s: &Strand, i: usize) -> (f64, [f64; 2]) {
        const STANDS: (f64, [f64; 2]) = (0.0, [0.0; 2]);
        let (p, q) = (s.pts[i], &self.params);
        let solid = |y: f64| self.sd(DVec3::new(p.x, y, p.z)).0 > 0.0;
        // The rock the track lies on, if it does.
        let mut y = p.y - 0.4;
        while !solid(y) && p.y - y < ON_GROUND {
            y -= 0.2;
        }
        let (mut thick, mut air) = (0.0, 0.0);
        while thick < q.roof && solid(y) {
            y -= 0.25;
            thick += 0.25;
        }
        let under = p.y - y;
        while thick < q.roof && air < 2.0 && !solid(y) {
            y -= 0.25;
            air += 0.25;
        }
        if thick <= 0.0 || thick >= q.roof || air < 2.0 {
            return STANDS;
        }
        // Open to a side at its own height: a bar, or the lip of a shelf.
        let mid = p - DVec3::Y * (under - 0.5 * thick);
        let right = s.right(i);
        if self.sd(mid + right * SLOT_SIDE).0 > 0.0 && self.sd(mid - right * SLOT_SIDE).0 > 0.0 {
            return STANDS;
        }
        // As wide as the track's own room, and wider on a side where what is beside the
        // rails is more of the same roof, with air over it. A wall beside the rails stays
        // whole: cut under, it would hang over the cut as a lip.
        let reach = |side: f64| {
            let beside = p + right * (side * 0.5 * (q.cut + SLOT_SIDE)) + DVec3::Y;
            if self.sd(beside).0 > 0.0 {
                q.cut.min(SLOT_SIDE)
            } else {
                SLOT_SIDE
            }
        };
        (under + 0.5, [reach(-1.0), reach(1.0)])
    }

    pub fn strand(&self, key: (Cell, Cell)) -> Option<&Strand> {
        self.by_key.get(&key).map(|i| &self.strands[*i])
    }

    /// How rough the rock is at `p`, about -1 to 1.
    fn rough_at(&self, p: DVec3) -> f64 {
        let k = hash3(self.seed, 0, P_ROUGH);
        0.65 * gradient_noise(k, p / 11.0) + 0.35 * gradient_noise(k ^ 0x9E37, p / 4.5)
    }

    /// The rock's play at `p`, each about -1 to 1: how rough it is, how far a spread cave's
    /// long side wanders, and how its slot waves.
    fn play_at(&self, p: DVec3) -> [f64; 3] {
        let key = |purpose: u64| hash3(self.seed, 0, purpose);
        [
            self.rough_at(p),
            (gradient_noise(key(P_BAND), p / 60.0) / 0.6).clamp(-1.0, 1.0),
            (gradient_noise(key(P_WAVE), p / 35.0) / 0.6).clamp(-1.0, 1.0),
        ]
    }

    /// What the tracks' layer does at `p`. `None` where no track is near.
    fn near(&self, p: DVec3) -> Option<Near> {
        let refs = self.grid.get(&grid_of(p))?;
        let q = &self.params;
        let mut cut = f64::INFINITY;
        let mut swell: f64 = 0.0;
        // The rock's own play at `p`, asked once and only if a cave is near.
        let mut play: Option<[f64; 3]> = None;
        let mut pillar: Option<f64> = None;
        // Every strand near: its cave and the rock kept under it. A cell's strands come one
        // after another, each with its segments together.
        let mut by = [Kept::NONE; NEAR_MOST];
        let mut n = 0usize;
        // The chambers' air, the wells' own, and the rock kept outside the wells' walls
        // (negative in it).
        let (mut rooms, mut wells, mut shell) = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
        // The junctions' landings (negative in one): rock that nothing grown opens.
        let mut landing = f64::INFINITY;
        // The junctions' standings near, each with its junction (negative in one): rock that
        // only its own junction's lines open ([`Strand::stand`]).
        let mut stands = [(f64::INFINITY, [0i64; 3]); STAND_MOST];
        let mut ns = 0usize;
        let down = DVec3::Y * (q.cut_up + q.foot_down);
        for r in refs {
            match *r {
                Ref::Seg(si, i) => {
                    let s = &self.strands[si as usize];
                    let i = i as usize;
                    let up = DVec3::Y * q.cut_up;
                    let (a, b) = (s.pts[i] + up, s.pts[i + 1] + up);
                    let t = along(p, a, b);
                    let c = a + (b - a) * t;
                    let dist = (p - c).length();
                    cut = cut.min(dist - q.cut);
                    let open = s.open[i] + (s.open[i + 1] - s.open[i]) * t;
                    if open > 0.0 && dist < q.swell_reach {
                        let u = dist / q.swell_reach;
                        let fade = (1.0 - u * u) * (1.0 - u * u);
                        let under = 0.3 + 0.7 * smooth(-6.0, -1.5, p.y - (c.y - q.cut_up));
                        swell = swell.max(q.swell * open * fade * under);
                    }
                    if n == 0 || (by[n - 1].strand != si && n < NEAR_MOST) {
                        by[n].strand = si;
                        n += 1;
                    }
                    // A thin roof cut away under it ([`Strand::slot`]): from the rails down.
                    let deep = s.slot[i].min(s.slot[i + 1]);
                    if deep > 0.0 {
                        let rails = c.y - q.cut_up;
                        let k = usize::from((p - c).dot(s.lat[i]) > 0.0);
                        let wide = s.slot_side[i][k].min(s.slot_side[i + 1][k]);
                        let aside = (p.x - c.x).hypot(p.z - c.z) - wide;
                        cut = cut.min(aside.max(p.y - rails).max(rails - deep - p.y));
                    }
                    let mine = &mut by[n - 1];
                    if dist < mine.near {
                        mine.near = dist;
                        mine.rails = c.y - q.cut_up;
                    }
                    if q.foot > 0.0 {
                        let (fa, fb) = (a - down, b - down);
                        let t = along(p, fa, fb);
                        let top = fa + (fb - fa) * t;
                        // Rounded on top, straight down under it, and flat between its
                        // rounds where it is a junction's landing ([`Strand::landing`]).
                        let land = s.landing[i] + (s.landing[i + 1] - s.landing[i]) * t;
                        let side =
                            s.landing_side[i] + (s.landing_side[i + 1] - s.landing_side[i]) * t;
                        let wide = q.foot + (side - q.foot) * land;
                        let aside = ((p.x - top.x).hypot(p.z - top.z) - (wide - q.foot)).max(0.0);
                        // A landing stands deeper than the rock kept under a track does.
                        let deep = q.foot_deep + (LANDING_DEEP - q.foot_deep).max(0.0) * land;
                        let d = if p.y >= top.y {
                            aside.hypot(p.y - top.y) - q.foot
                        } else {
                            (aside - q.foot).max(top.y - deep - p.y)
                        };
                        // None of it where a track passes under ([`Strand::unkept`]), but a
                        // landing stands.
                        let gone = s.unkept[i] + (s.unkept[i + 1] - s.unkept[i]) * t;
                        let kept = d + gone * (1.0 - land);
                        mine.foot = mine.foot.min(kept);
                        let round = s.round.iter().any(|&(first, end)| i >= first && i < end);
                        if !round {
                            mine.lead = mine.lead.min(kept);
                        }
                        // The landing alone: all of it at 1, none of it at 0.
                        if land > 0.0 {
                            landing = landing.min(d + (1.0 - land) * (wide + 2.0));
                        }
                        // The standing alone, the same shape by its own weight and to
                        // its own depth.
                        let stand = s.stand[i] + (s.stand[i + 1] - s.stand[i]) * t;
                        if stand > 0.0 {
                            let wide = q.foot + (side - q.foot) * stand;
                            let aside =
                                ((p.x - top.x).hypot(p.z - top.z) - (wide - q.foot)).max(0.0);
                            let deep = s.stand_deep;
                            let d = if p.y >= top.y {
                                aside.hypot(p.y - top.y) - q.foot
                            } else {
                                (aside - q.foot).max(top.y - deep - p.y)
                            } + (1.0 - stand) * (wide + 2.0);
                            let cell = if s.stand_from[i] { s.key.0 } else { s.key.1 };
                            match stands[..ns].iter_mut().find(|e| e.1 == cell) {
                                Some(e) => e.0 = e.0.min(d),
                                None if ns < STAND_MOST => {
                                    stands[ns] = (d, cell);
                                    ns += 1;
                                }
                                None => {}
                            }
                        }
                    }
                    let (wa, wb) = (s.across[i], s.across[i + 1]);
                    if wa > 0.0 || wb > 0.0 {
                        // The cave's section there: a rounded slot, `across` to each side
                        // and `up` above and below its middle, its thin way fully round.
                        let (ca, cb) = (s.centre[i], s.centre[i + 1]);
                        let t = along(p, ca, cb);
                        let v = p - (ca + (cb - ca) * t);
                        let across = wa + (wb - wa) * t;
                        let up = s.up[i] + (s.up[i + 1] - s.up[i]) * t;
                        let lat = (s.lat[i] + (s.lat[i + 1] - s.lat[i]) * t).normalize_or(s.lat[i]);
                        let (x, y, z) = (v.dot(lat), v.y, v.dot(DVec3::Y.cross(lat)));
                        let [nr, nb, nw] = *play.get_or_insert_with(|| self.play_at(p));
                        let r = across.min(up);
                        // The long way wanders in and out and the slot waves, the more the
                        // more it is spread.
                        let spread = (across.max(up) / r.max(1e-6) - 1.0).clamp(0.0, 1.0);
                        let wander = 1.0 + (EDGE_PLAY - 1.0) * nb * spread;
                        let wave = 0.25 * r * nw * spread;
                        let (dx, dy) = if across >= up {
                            ((x.abs() - (across * wander - r)).max(0.0), (y - wave).abs())
                        } else {
                            ((x - wave).abs(), (y.abs() - (up * wander - r)).max(0.0))
                        };
                        let mut d = (dx * dx + dy * dy + z * z).sqrt() - r * (1.0 + q.rough * nr);
                        // Pillars of rock left standing where a cavern is spread wide.
                        if d < 0.0 && across > 2.0 * up && q.pillars > 0.0 {
                            let pil = *pillar.get_or_insert_with(|| {
                                gradient_noise(
                                    hash3(self.seed, 0, P_PILLAR),
                                    DVec3::new(p.x, p.y * 0.25, p.z) / q.pillars,
                                )
                            });
                            d = d.max((pil - 0.46) * q.pillars * 0.6);
                        }
                        mine.cave = mine.cave.min(d);
                    }
                }
                Ref::Chamber(ci) => {
                    let c = &self.chambers[ci as usize];
                    let t = along(p, c.a, c.b);
                    // A blob: `radius` across, `tall` times that up and down.
                    let mid = c.a + (c.b - c.a) * t;
                    let v = p - mid;
                    let nr = play.get_or_insert_with(|| self.play_at(p))[0];
                    let w = DVec3::new(v.x, v.y / c.tall, v.z);
                    let d = (w.length() - c.radius * (1.0 + q.rough * nr)) * c.tall.min(1.0);
                    // Held back by the rock kept under every track but its own two and
                    // those that pass over it.
                    let foot = by[..n]
                        .iter()
                        .filter(|s| s.strand != c.strands.0 && s.strand != c.strands.1)
                        .fold(f64::INFINITY, |m, s| {
                            m.min(s.foot + passes_over(s.rails - mid.y, q))
                        });
                    // And by every junction's standing, but for a piece of that junction's
                    // own room (both its tracks are lines of it).
                    let (k0, k1) = (
                        self.strands[c.strands.0 as usize].key,
                        self.strands[c.strands.1 as usize].key,
                    );
                    let stand = stood(&stands[..ns], |cell| {
                        (k0.0 == cell || k0.1 == cell) && (k1.0 == cell || k1.1 == cell)
                    });
                    rooms = rooms.min(d.max(-foot).max(-landing).max(-stand));
                }
                Ref::Well(wi) => {
                    let w = &self.wells[wi as usize];
                    let t = along(DVec3::new(p.x, w.a.y, p.z), w.a, w.b);
                    let m = w.a + (w.b - w.a) * t;
                    let [nr, _, nw] = *play.get_or_insert_with(|| self.play_at(p));
                    // Upright, its wall stepped back over the lowest lap's ledge and
                    // wandering in and out, its roof and floor meeting its wall in a round.
                    let low = self.well_low(w, p);
                    let out = (w.wall(p.y, low, q) + q.well_play * nw)
                        * (1.0 + WELL_ROUGH * q.rough * nr);
                    let wall = (p.x - m.x).hypot(p.z - m.z) - out;
                    let ends = (p.y - m.y).abs() - w.half;
                    let r = 3.0f64.min(0.5 * w.radius);
                    let (ex, ey) = (wall + r, ends + r);
                    let d = ex.max(0.0).hypot(ey.max(0.0)) + ex.max(ey).min(0.0) - r;
                    // Held back by the rock kept under its own track's way in and way out,
                    // but not under a stretch that goes round a well: what the wall and
                    // the floor give that stretch is what holds it, and timber where they
                    // give nothing. Nor under another track that crosses it: kept rock
                    // there would be a wall across the well, rock as a bridge (the user,
                    // 22 December: "can rocks be a bridge ... no").
                    let foot = by[..n]
                        .iter()
                        .filter(|s| self.strands[s.strand as usize].key == w.key)
                        .fold(f64::INFINITY, |m, s| m.min(s.lead));
                    // But by the standing of every junction that is not at an end of its
                    // own track.
                    let stand = stood(&stands[..ns], |cell| w.key.0 == cell || w.key.1 == cell);
                    wells = wells.min(d.max(-foot).max(-landing).max(-stand));
                    // Its wall kept: so much rock outside it, as high as the well is.
                    if q.well_shell > 0.0 {
                        shell = shell.min((wall - q.well_shell).max(-wall).max(ends));
                    }
                }
            }
        }
        // A well keeps its wall ([`GrowParams::well_shell`]): no room, no chamber and no
        // track's cave opens it, only the tracks' own cuts, and the hollows that were
        // there before any track.
        let chambers = wells.min(rooms.max(-shell));
        // A cave is held back by the rock kept under every track but its own and those
        // that pass over it.
        let mut grown = chambers;
        let mut foot = f64::INFINITY;
        for (k, s) in by[..n].iter().enumerate() {
            foot = foot.min(s.foot);
            let others = by[..n]
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != k)
                .fold(f64::INFINITY, |m, (_, o)| {
                    m.min(o.foot + passes_over(o.rails - s.rails, q))
                });
            // And by the standing of every junction its track is not a line of.
            let key = self.strands[s.strand as usize].key;
            let stand = stood(&stands[..ns], |cell| key.0 == cell || key.1 == cell);
            grown = grown.min(s.cave.max(-others).max(-shell).max(-landing).max(-stand));
        }
        Some(Near {
            cut,
            grown,
            // No hollow swells into a standing either.
            foot: foot
                .min(shell)
                .min(landing)
                .min(stood(&stands[..ns], |_| false)),
            swell,
            land: landing,
        })
    }

    /// A well's lowest lap where it passes nearest `p`, seen from above: its rails' height
    /// there and how far it is from the well's middle line. Its ledge is under it.
    pub fn well_low(&self, w: &Well, p: DVec3) -> (f64, f64) {
        let Some(&si) = self.by_key.get(&w.key) else {
            return (w.low, w.radius + self.params.well);
        };
        let pts = &self.strands[si].pts;
        let (a, b) = (w.lowest.0, w.lowest.1.min(pts.len() - 1));
        let at = DVec2::new(p.x, p.z);
        let line = (DVec2::new(w.a.x, w.a.z), DVec2::new(w.b.x, w.b.z));
        let mut best = (f64::INFINITY, (w.low, w.radius + self.params.well));
        // Its pieces, and the wall from its end back to its start where it is closed: that
        // one is plumb to the roof (no pass is under it to step back over) and stands
        // further in than the wall wanders, so that nothing opens behind it.
        let pieces = pts[a..=b]
            .windows(2)
            .map(|pair| (pair[0], pair[1], false))
            .chain(w.closed.then(|| (pts[b], pts[a], true)));
        for (from, to, closing) in pieces {
            let (u, v) = (DVec2::new(from.x, from.z), DVec2::new(to.x, to.z));
            let uv = v - u;
            let t = ((at - u).dot(uv) / uv.length_squared().max(1e-9)).clamp(0.0, 1.0);
            let foot = u + uv * t;
            let d = foot.distance_squared(at);
            if d < best.0 {
                let out = from_line(foot, line.0, line.1);
                best = if closing {
                    let inset = 1.0 + self.params.well_play.abs();
                    (d, (w.a.y + w.half + 10.0, out - inset))
                } else {
                    (d, (from.y + (to.y - from.y) * t, out))
                };
            }
        }
        best.1
    }

    /// Metres to the nearest air (positive, in rock) or into it (negative), roughly, and
    /// what made that air.
    pub fn sd(&self, p: DVec3) -> (f64, Air) {
        let (d, kind) = self.region.sd(p);
        let Some(n) = self.near(p) else {
            return (d, Air::Hollow(kind));
        };
        // The hollow as it was, but for a landing's rock standing in it, and swollen where
        // no track's kept rock is.
        let d = d.max(-n.land);
        let swollen = d.min((d - n.swell).max(-n.foot));
        if n.cut <= n.grown && n.cut < swollen {
            (n.cut, Air::Cut)
        } else if n.grown < swollen {
            (n.grown, Air::Grown)
        } else if d < 0.0 || swollen >= 0.0 {
            (swollen, Air::Hollow(kind))
        } else {
            (swollen, Air::Grown)
        }
    }

    /// What every point of a strand is in, by the room round it in the field as it is: in a
    /// hollow; in a cave (three ways of five beside and over the cart are open past a
    /// bore's width, whoever opened them; or two, one of them for 12 m: a ledge on the wall
    /// of a big room); in a bore of its own; or in its cut.
    pub fn made(&self, s: &Strand) -> Vec<Made> {
        (0..s.pts.len())
            .map(|i| {
                let at = s.pts[i] + DVec3::Y * self.params.cut_up;
                let (d, kind) = self.region.sd(at);
                if d < 0.0 {
                    return Made::Hollow(kind);
                }
                let right = s.right(i);
                let ways = [
                    right,
                    -right,
                    DVec3::Y,
                    (right + DVec3::Y).normalize(),
                    (DVec3::Y - right).normalize(),
                ];
                let roomy: Vec<DVec3> = ways
                    .into_iter()
                    .filter(|w| self.sd(at + *w * ROOMY).0 < 0.0)
                    .collect();
                // On a ledge: two ways open, one of them into a big room.
                let ledge =
                    roomy.len() == 2 && roomy.iter().any(|w| self.sd(at + *w * 12.0).0 < 0.0);
                if roomy.len() >= 3 || ledge {
                    Made::Cave
                } else if s.across[i] > 0.0 {
                    Made::Bore
                } else {
                    Made::Drift
                }
            })
            .collect()
    }

    /// For a tool: what has air at `p`, each with about how far inside it `p` is: the first
    /// layer's hollow, the rooms and chambers, the wells, and the caves of the strands near
    /// (by their plain section, without the rock's play). What holds any of them back
    /// there is not reckoned: [`Grown::sd`] says whether `p` is air.
    pub fn whose(&self, p: DVec3) -> Vec<String> {
        let mut out = Vec::new();
        let (d, kind) = self.region.sd(p);
        if d < 0.0 {
            out.push(format!("hollow {kind:?} {:.1}", -d));
        }
        let Some(refs) = self.grid.get(&grid_of(p)) else {
            return out;
        };
        let mut named: Vec<(String, f64)> = Vec::new();
        let mut name = |what: String, d: f64| {
            if d < 0.0 {
                match named.iter_mut().find(|n| n.0 == what) {
                    Some(n) => n.1 = n.1.min(d),
                    None => named.push((what, d)),
                }
            }
        };
        for r in refs {
            match *r {
                Ref::Seg(si, i) => {
                    let (s, i) = (&self.strands[si as usize], i as usize);
                    let (wa, wb) = (s.across[i], s.across[i + 1]);
                    if wa <= 0.0 && wb <= 0.0 {
                        continue;
                    }
                    let (ca, cb) = (s.centre[i], s.centre[i + 1]);
                    let t = along(p, ca, cb);
                    let v = p - (ca + (cb - ca) * t);
                    let across = wa + (wb - wa) * t;
                    let up = s.up[i] + (s.up[i + 1] - s.up[i]) * t;
                    let lat = (s.lat[i] + (s.lat[i + 1] - s.lat[i]) * t).normalize_or(s.lat[i]);
                    let (x, y, z) = (v.dot(lat), v.y, v.dot(DVec3::Y.cross(lat)));
                    let r = across.min(up);
                    let (dx, dy) = if across >= up {
                        ((x.abs() - (across - r)).max(0.0), y.abs())
                    } else {
                        (x.abs(), (y.abs() - (up - r)).max(0.0))
                    };
                    name(
                        format!("cave of {:?}", s.key),
                        (dx * dx + dy * dy + z * z).sqrt() - r,
                    );
                }
                Ref::Chamber(ci) => {
                    let c = &self.chambers[ci as usize];
                    let v = p - (c.a + (c.b - c.a) * along(p, c.a, c.b));
                    let d = DVec3::new(v.x, v.y / c.tall, v.z).length() - c.radius;
                    let what = if c.room { "room" } else { "chamber" };
                    name(format!("{what} of {:?}", c.between), d);
                }
                Ref::Well(wi) => {
                    let w = &self.wells[wi as usize];
                    let t = along(DVec3::new(p.x, w.a.y, p.z), w.a, w.b);
                    let m = w.a + (w.b - w.a) * t;
                    let wall = (p.x - m.x).hypot(p.z - m.z)
                        - w.wall(p.y, self.well_low(w, p), &self.params);
                    let ends = (p.y - m.y).abs() - w.half;
                    name(format!("well of {:?}", w.key), wall.max(ends));
                }
            }
        }
        out.extend(
            named
                .into_iter()
                .map(|(what, d)| format!("{what} {:.1}", -d)),
        );
        out
    }

    /// Whether nothing of any track is within `r` of `centre` (so the field there is the
    /// first layer's alone).
    pub fn no_track_within(&self, centre: DVec3, r: f64) -> bool {
        let (a, b) = (
            grid_of(centre - DVec3::splat(r)),
            grid_of(centre + DVec3::splat(r)),
        );
        for x in a[0]..=b[0] {
            for y in a[1]..=b[1] {
                for z in a[2]..=b[2] {
                    if self.grid.contains_key(&[x, y, z]) {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// How far it is from `from` along `dir` (a unit vector) to the first rock, if there is
    /// any within `reach`.
    pub fn free(&self, from: DVec3, dir: DVec3, reach: f64) -> Option<f64> {
        let mut t = 0.0;
        while t <= reach {
            let d = self.sd(from + dir * t).0;
            if d >= 0.0 {
                return Some(t);
            }
            t += (-0.6 * d).clamp(0.3, 3.0);
        }
        None
    }

    /// Whether the straight line from `a` to `b` is clear of rock.
    pub fn clear(&self, a: DVec3, b: DVec3) -> bool {
        let len = a.distance(b);
        len < 1e-6 || self.free(a, (b - a) / len, len).is_none()
    }

    /// What holds the track at every point of a strand, a floor within `trestle` metres
    /// being a trestle's. `made` is [`Self::made`] of the strand.
    pub fn holds(&self, s: &Strand, made: &[Made], trestle: f64) -> Vec<Hold> {
        let mut out: Vec<Option<Hold>> = (0..s.pts.len())
            .map(|i| {
                let p = s.pts[i];
                let eye = p + DVec3::Y * 0.5;
                match self.free(eye, -DVec3::Y, trestle + 2.5).map(|d| d - 0.5) {
                    Some(f) if f <= ON_GROUND => Some(if made[i] == Made::Drift {
                        Hold::Cut
                    } else {
                        Hold::Ground
                    }),
                    Some(f) if f <= trestle => Some(Hold::Trestle),
                    _ => {
                        // No floor in a trestle's reach: a wall, at the rails or a little
                        // under them.
                        let right = s.right(i);
                        let low = p - DVec3::Y * 2.5;
                        [eye, low]
                            .iter()
                            .any(|from| {
                                [right, -right]
                                    .iter()
                                    .any(|way| self.free(*from, *way, WALL_FIT).is_some())
                            })
                            .then_some(Hold::Wall)
                    }
                }
            })
            .collect();
        // A stretch with nothing in reach: a bridge if it is short enough, piers if not.
        let mut i = 0;
        while i < out.len() {
            if out[i].is_some() {
                i += 1;
                continue;
            }
            let mut j = i;
            while j < out.len() && out[j].is_none() {
                j += 1;
            }
            let hold = if (j - i) as f64 * STEP <= BRACED_REACH {
                Hold::Bridge
            } else {
                Hold::Pier
            };
            for o in &mut out[i..j] {
                *o = Some(hold);
            }
            i = j;
        }
        out.into_iter().map(|h| h.unwrap()).collect()
    }

    /// Whether a beam, with its thickness, is clear of the cart's space on every track: a
    /// box across each track's rail plane as that track is banked ([`WAY`]: its half width,
    /// and how high over the rails). Along the points `from..=to` of a strand in `own` (the
    /// stretch the beam's own support holds) the box is the one W1's supports are built
    /// round ([`WAY_OWN`]); nothing is let off.
    pub fn beam_clear(&self, b: &Beam, own: &[(usize, usize, usize)]) -> bool {
        self.in_way_of(b, own).is_none()
    }

    /// The cart's space a beam is in, if any ([`Grown::beam_clear`]): the strand, the point
    /// of it, and whether that is the stretch the beam's own support holds.
    pub fn in_way_of(
        &self,
        b: &Beam,
        own: &[(usize, usize, usize)],
    ) -> Option<(usize, usize, bool)> {
        // The beam's half extent along any way across it.
        let dir = (b.b - b.a).normalize_or_zero();
        let u = (b.up - dir * b.up.dot(dir)).normalize_or_zero();
        let v = dir.cross(u);
        let ext = |n: DVec3| 0.5 * (b.h * u.dot(n).abs() + b.w * v.dot(n).abs());
        let steps = (b.len() / 0.25).ceil().max(1.0) as usize;
        for k in 0..=steps {
            let p = b.a.lerp(b.b, k as f64 / steps as f64);
            let Some(refs) = self.grid.get(&grid_of(p)) else {
                continue;
            };
            for r in refs {
                let Ref::Seg(si, i) = *r else {
                    continue;
                };
                let (si, i) = (si as usize, i as usize);
                let s = &self.strands[si];
                let (a, c) = (s.pts[i], s.pts[i + 1]);
                let t = along(p, a, c);
                let rel = p - a.lerp(c, t);
                if rel.length_squared() > 36.0 {
                    continue;
                }
                // Past the segment's end it is the next segment's to judge (a little is
                // shared, so that the outside of a bend is not missed).
                let tangent = (c - a).normalize_or(DVec3::X);
                if rel.dot(tangent).abs() > 0.3 + ext(tangent) {
                    continue;
                }
                let (right, up) = s.across_at(i, t);
                let (x, y) = (rel.dot(right), rel.dot(up));
                let mine = own
                    .iter()
                    .any(|&(o, from, to)| si == o && i + 1 >= from && i <= to);
                let (half, high) = if mine { WAY_OWN } else { WAY };
                if x.abs() < half + ext(right) && y > -0.1 - ext(up) && y < high + ext(up) {
                    // So far the timber's size was read along the cart's own two ways only,
                    // which takes a strut that passes a corner of the cart's space aslant
                    // to be in it. The timber's own two ways across are tried as well: clear
                    // along either, it is clear (review-w2, 22 December: without this the
                    // heavier supports of a family were the ones let through).
                    let tan = right.cross(up);
                    let mid = a.lerp(c, t) + up * (0.5 * (high - 0.1));
                    let apart = [u, v].iter().any(|n| {
                        let cart = half * right.dot(*n).abs()
                            + 0.5 * (high + 0.1) * up.dot(*n).abs()
                            + 0.4 * tan.dot(*n).abs();
                        (p - mid).dot(*n).abs() > cart + ext(*n)
                    });
                    if !apart {
                        return Some((si, i, mine));
                    }
                }
                // The camera's way, level whatever the bank ([`CAMERA_WAY`]).
                let (level, plumb) = level_basis(tangent);
                let (x, y) = (rel.dot(level), rel.dot(plumb));
                let (half, low, high) = CAMERA_WAY;
                if x.abs() < half + ext(level) && y > low - ext(plumb) && y < high + ext(plumb) {
                    return Some((si, i, mine));
                }
            }
        }
        None
    }

    /// The other strands that end at the place strand `si` ends at (`start`: starts at),
    /// each with whether it starts there.
    fn joined(&self, si: usize, start: bool) -> Vec<(usize, bool)> {
        let end = |s: &Strand, from: bool| {
            if from {
                s.pts[0]
            } else {
                s.pts[s.pts.len() - 1]
            }
        };
        let s = &self.strands[si];
        if s.pts.len() < 2 {
            return Vec::new();
        }
        let (cell, at) = (if start { s.key.0 } else { s.key.1 }, end(s, start));
        let Some(there) = self.lines_at.get(&cell) else {
            return Vec::new();
        };
        there
            .iter()
            .map(|&(o, from)| (o as usize, from))
            .filter(|&(o, from)| {
                (o, from) != (si, start) && end(&self.strands[o], from).distance(at) < JOIN_NEAR
            })
            .collect()
    }

    /// The strand that carries strand `si`'s line on past its end (`start`: that it carries
    /// on, before its start): the one other line there, at a plain node or through a
    /// flyover. `None` at a junction and at a line's end.
    fn through(&self, si: usize, start: bool) -> Option<usize> {
        match self.joined(si, start)[..] {
            [(o, from)] if from != start => Some(o),
            _ => None,
        }
    }

    /// The points of a strand within [`HELD_NEAR`] of the metres `a..b` along it, for
    /// [`Grown::in_way`].
    fn own(si: usize, a: f64, b: f64) -> (usize, usize, usize) {
        (
            si,
            ((a - HELD_NEAR) / STEP).floor().max(0.0) as usize,
            ((b + HELD_NEAR) / STEP).ceil().max(0.0) as usize,
        )
    }

    /// What holds the track through the node where strand `a` ends and strand `b` carries
    /// it on, if it is off the ground there: stretches by metres from the node (before it
    /// negative), from the last ground on `a` to the first on `b`, read as one track so
    /// that a bridge can cross from one to the other. The same whichever of the two asks.
    /// Empty where the node is on the ground.
    fn through_part(&self, a: usize, b: usize) -> Vec<Held> {
        let (sa, sb) = (&self.strands[a], &self.strands[b]);
        let (la, lb) = (sa.length(), sb.length());
        let eval = |t: f64| {
            if t < 0.0 {
                sa.frame(la + t)
            } else {
                sb.frame(t)
            }
        };
        let off = |t: f64| choose::off_ground(self, &eval(t));
        if !off(0.0) {
            return Vec::new();
        }
        let (lo, hi) = (-la.min(THROUGH_FAR).floor(), lb.min(THROUGH_FAR).floor());
        let (mut r0, mut r1) = (0.0, 0.0);
        while r0 > lo && off(r0) {
            r0 -= 1.0;
        }
        while r1 < hi && off(r1) {
            r1 += 1.0;
        }
        // The ground it may be read with, a few metres either side.
        let (mut g0, mut g1) = (r0, r1);
        while g0 > lo.max(r0 - 6.0) && !off(g0 - 1.0) {
            g0 -= 1.0;
        }
        while g1 < hi.min(r1 + 6.0) && !off(g1 + 1.0) {
            g1 += 1.0;
        }
        let clear = |built: &Built, t0: f64, t1: f64| {
            let own = [Self::own(a, la + t0, la + t1), Self::own(b, t0, t1)];
            built.beams.iter().all(|beam| self.beam_clear(beam, &own))
        };
        let seed = hash3(self.seed, fnv1a_key((sa.key.1, sb.key.1)), P_HELD + 2);
        let chain = choose::Chain {
            bridge_over: self.params.bridge_over,
            trestle_first: self.params.trestle_first,
            ..Default::default()
        };
        choose::open_part(self, &eval, (g0, g1), (r0, r1), seed, &clear, chain)
    }

    /// A strand's level frame by metres along it ([`Strand::frame`]), carried on into the
    /// lines `before` and `after` it where it is asked before its start or past its end.
    fn frame_at(&self, si: usize, around: (Option<usize>, Option<usize>), at: f64) -> Frame {
        let (s, at) = self.strand_at(si, around, at);
        s.frame(at)
    }

    /// The strand that has the metre `at` of strand `si`'s line (itself, or the line before
    /// or after it), and the metre along that one.
    fn strand_at(
        &self,
        si: usize,
        around: (Option<usize>, Option<usize>),
        at: f64,
    ) -> (&Strand, f64) {
        let s = &self.strands[si];
        match around {
            (Some(p), _) if at < 0.0 => {
                let t = &self.strands[p];
                (t, t.length() + at)
            }
            (_, Some(n)) if at > s.length() => (&self.strands[n], at - s.length()),
            _ => (s, at),
        }
    }

    /// What holds every stretch of a link's track, by the supports themselves: each built
    /// in the rock as it is ([`choose::along`]), the least timber, one handing over to the
    /// next, none with timber in any track's way (its own other passes too). Metres along
    /// the strand ([`Strand::frame`]). Where the line carries on through a plain node or a
    /// flyover off the ground, the stretch that crosses the node is in both links' answers,
    /// the same in each: it begins before 0 in the one and ends past its length in the
    /// other. Empty for a link that is not in the field.
    pub fn held(&self, key: (Cell, Cell)) -> Vec<Held> {
        let Some(&si) = self.by_key.get(&key) else {
            return Vec::new();
        };
        let len = self.strands[si].length();
        let around = (self.through(si, true), self.through(si, false));
        // The parts through the nodes at its two ends, in its own metres.
        let before: Vec<Held> = around
            .0
            .map_or(Vec::new(), |p| self.through_part(p, si))
            .into_iter()
            .filter(|h| h.s1 > 0.0)
            .collect();
        let after: Vec<Held> = around
            .1
            .map_or(Vec::new(), |n| self.through_part(si, n))
            .into_iter()
            .map(|h| Held {
                s0: h.s0 + len,
                s1: h.s1 + len,
                ..h
            })
            .filter(|h| h.s0 < len)
            .collect();
        let from = before.last().map_or(0.0, |h| h.s1.clamp(0.0, len));
        let to = after.first().map_or(len, |h| h.s0.clamp(from, len));
        let mut out = before;
        if to - from > 1e-6 {
            out.extend(self.held_between(si, from, to));
        }
        out.extend(after);
        out
    }

    /// What holds the metres `from` to `to` of a strand's own track ([`Grown::held`], which
    /// adds the parts through the nodes at its ends).
    fn held_between(&self, si: usize, from: f64, to: f64) -> Vec<Held> {
        let around = (self.through(si, true), self.through(si, false));
        let eval = |at: f64| self.frame_at(si, around, at);
        // No timber in any cart's space: its own track's, another pass of its own, a line
        // joined to it at a node, any other track's.
        let clear = |built: &Built, a: f64, b: f64| {
            let own = [Self::own(si, a, b)];
            built.beams.iter().all(|beam| self.beam_clear(beam, &own))
        };
        let seed = hash3(self.seed, fnv1a_key(self.strands[si].key), P_HELD);
        let chain = choose::Chain {
            bridge_over: self.params.bridge_over,
            trestle_first: self.params.trestle_first,
            ..Default::default()
        };
        choose::along(self, &eval, from, to, seed, &clear, chain)
    }

    /// Whether the junction at `cell` needs a landing ([`GrowParams::landing`]). Asked of
    /// a field grown round that junction's own lines **without** landings: does nothing
    /// hold some stretch of one of them within [`LANDING_REACH`] of the junction? Each line
    /// is read for [`LANDING_READ`] from the junction, so that a support may hand over
    /// past the landing's end. Where every line is held, by the ground or by its own
    /// supports, the junction keeps them and its hollow stays open (review-w2, 22
    /// December: 10 of 184 junctions need one, and one at every junction filled 5 to 7 %
    /// of the natural hollows about them and took a quarter of the timber away). The
    /// answer is the junction's alone, whatever box is being built: its lines, the first
    /// layer and the seed.
    pub fn wants_landing(&self, cell: Cell) -> bool {
        let Some(lines) = self.lines_at.get(&cell) else {
            return false;
        };
        let end_of = |si: u32, from: bool| {
            let pts = &self.strands[si as usize].pts;
            if from {
                pts[0]
            } else {
                pts[pts.len() - 1]
            }
        };
        lines.iter().any(|&(si, from)| {
            let here = end_of(si, from);
            let joined = lines
                .iter()
                .filter(|(o, f)| end_of(*o, *f).distance(here) < JOIN_NEAR)
                .count();
            if joined < 3 {
                return false;
            }
            let si = si as usize;
            let s = &self.strands[si];
            let len = s.length();
            let read = LANDING_READ.min(len);
            let (a, b) = if from { (0.0, read) } else { (len - read, len) };
            // How far from the junction a metre of the line is.
            let out = |at: f64| if from { at } else { len - at };
            // On the ground all the way: nothing to hold.
            let n = (LANDING_REACH.min(len) / STEP).ceil() as usize;
            let off = (0..=n).any(|i| {
                let at = LANDING_REACH.min(len) * i as f64 / n.max(1) as f64;
                let at = if from { at } else { len - at };
                choose::off_ground(self, &s.frame(at))
            });
            off && self
                .held_between(si, a, b)
                .iter()
                .any(|h| h.by == choose::By::Nothing && out(h.s0).min(out(h.s1)) < LANDING_REACH)
        })
    }

    /// Of the stretches [`Grown::held`] gave for a link, which are bridges with a loose
    /// end: one that rests on no support's timber and finds no rock under it
    /// ([`crate::supports::Run::seated`]). That is an end on a bank that steps back
    /// further than a bridge is seated back, and an end at the link's own end with nothing
    /// under the junction there, which the chooser calls held whatever lies under it. For a
    /// tool to count as not held, so that either shows (review-w2, 23 December: without
    /// the standing 58 line ends near the top stopped at 23 junctions over open air).
    pub fn loose(&self, key: (Cell, Cell), held: &[Held]) -> Vec<bool> {
        use crate::supports::Run;
        let Some(&si) = self.by_key.get(&key) else {
            return vec![false; held.len()];
        };
        let around = (self.through(si, true), self.through(si, false));
        let eval = |at: f64| self.frame_at(si, around, at);
        let len = self.strands[si].length();
        // A bridge that crosses the node at an end of the link has its other end in the
        // next link, and what is beside that end is not in this link's answer: the whole
        // of the open part across the node says ([`Grown::through_part`]), in this
        // link's metres.
        let bridge = |h: &Held| matches!(h.by, choose::By::Span(_));
        let mut across: Vec<Held> = Vec::new();
        if held.iter().any(|h| bridge(h) && h.s0 < -1e-6) {
            across.extend(around.0.map_or(Vec::new(), |p| self.through_part(p, si)));
        }
        if held.iter().any(|h| bridge(h) && h.s1 > len + 1e-6) {
            let after = around.1.map_or(Vec::new(), |n| self.through_part(si, n));
            across.extend(after.into_iter().map(|h| Held {
                s0: h.s0 + len,
                s1: h.s1 + len,
                ..h
            }));
        }
        // The stretch beside an end carries it: a support that is no ledge (a ledge is
        // the ground), or another bridge, ending where this one begins.
        let carried = |at: f64, after: bool| {
            held.iter().chain(&across).any(|h| {
                let timber = match h.by {
                    choose::By::Support(kind) => {
                        choose::Family::of(kind) != Some(choose::Family::Ledge)
                    }
                    choose::By::Span(_) => true,
                    choose::By::Ground | choose::By::Nothing => false,
                };
                timber && (if after { h.s0 } else { h.s1 } - at).abs() < 1e-6
            })
        };
        held.iter()
            .map(|h| {
                let choose::By::Span(kind) = h.by else {
                    return false;
                };
                let run = Run {
                    kind,
                    s0: h.s0,
                    s1: h.s1,
                    eval: &eval,
                    rock: self,
                    key: 0,
                };
                (!carried(h.s0, false) && !run.seated(false))
                    || (!carried(h.s1, true) && !run.seated(true))
            })
            .collect()
    }

    /// For a tool to print why a stretch of a link's track is held as it is: the site as
    /// the chooser reads it, and of every kind it admits there whether it stands in the
    /// rock and whether it is clear of every cart's space ([`choose::why`]).
    pub fn why(&self, key: (Cell, Cell), s0: f64, s1: f64) -> Option<Why> {
        use crate::supports::{Kind, Run};
        let &si = self.by_key.get(&key)?;
        let around = (self.through(si, true), self.through(si, false));
        let eval = |at: f64| self.frame_at(si, around, at);
        let own = [Self::own(si, s0, s1)];
        let clear = |built: &Built, a: f64, b: f64| {
            let own = [Self::own(si, a, b)];
            built.beams.iter().all(|beam| self.beam_clear(beam, &own))
        };
        let (site, kinds) = choose::why(self, &eval, s0, s1, &clear);
        // Of every kind the site admits, and of the two bridges: whose way it is in.
        let mut asked: Vec<Kind> = kinds.iter().map(|k| k.0).collect();
        for kind in [Kind::Beams, Kind::FramedPlain] {
            if !asked.contains(&kind) {
                asked.push(kind);
            }
        }
        let spans = asked
            .into_iter()
            .map(|kind| {
                let built = Run {
                    kind,
                    s0,
                    s1,
                    eval: &eval,
                    rock: self,
                    key: 0,
                }
                .all();
                let hit = built
                    .beams
                    .iter()
                    .find_map(|beam| self.in_way_of(beam, &own))
                    .map(|(o, i, mine)| (self.strands[o].key, i, mine));
                (kind, hit)
            })
            .collect();
        Some(Why { site, kinds, spans })
    }

    /// The timber of a link's track as [`Grown::held`] gave it: every support and span as
    /// built, and the stringers under the rails wherever the track is off the ground. A
    /// stretch that begins before the link does is the link's before it, and is left to
    /// that one.
    pub fn timber(&self, key: (Cell, Cell), held: &[Held]) -> Vec<Beam> {
        let Some(&si) = self.by_key.get(&key) else {
            return Vec::new();
        };
        let s = &self.strands[si];
        let around = (self.through(si, true), self.through(si, false));
        let eval = |at: f64| self.frame_at(si, around, at);
        let id = fnv1a_key(s.key);
        let mut out = Vec::new();
        for (n, h) in held.iter().enumerate() {
            if h.s0 < 0.0 {
                continue;
            }
            let n = n as u64;
            out.extend(choose::timber_of(self, &eval, h, hash3(id, n, P_HELD)));
            let in_air = match h.by {
                choose::By::Support(kind) => {
                    choose::Family::of(kind) != Some(choose::Family::Ledge)
                }
                choose::By::Span(_) | choose::By::Nothing => true,
                choose::By::Ground => false,
            };
            if !in_air {
                continue;
            }
            // The stringers under the rails as the track is banked, and under them blocking
            // down to the level bed where the bank lifts them off it.
            let banked = |at: f64| {
                let (s, at) = self.strand_at(si, around, at);
                s.frame_banked(at)
            };
            // A bay is a frame long, its ends on the support's frames.
            let bays = ((h.s1 - h.s0) / FRAME_SPACING).ceil().max(1.0) as usize;
            let at = |k: usize| h.s0 + (h.s1 - h.s0) * k as f64 / bays as f64;
            let key = hash3(id, n, P_HELD + 1);
            // Each bay's two stringers as they are laid on a bend ([`chord`]).
            let laid: Vec<[(f64, f64); 2]> = (0..bays)
                .map(|k| {
                    let (f0, f1) = (banked(at(k)), banked(at(k + 1)));
                    let mid = banked(0.5 * (at(k) + at(k + 1)));
                    [-GAUGE_HALF, GAUGE_HALF].map(|x| chord(&f0, &mid, &f1, x))
                })
                .collect();
            for k in 0..=bays {
                let (rails, bed) = (banked(at(k)), eval(at(k)));
                if k < bays {
                    let next = banked(at(k + 1));
                    let stringers = crate::timber::stringers(&rails, &next, (key, k as u64));
                    for (j, mut beam) in stringers.into_iter().enumerate() {
                        let (aside, down) = laid[k][j];
                        beam.a += rails.right * aside - rails.up * down;
                        beam.b += next.right * aside - next.up * down;
                        // Shims under the ties at its ends, where it lies lower than they.
                        if down > SHIM_LEAST {
                            let dir = (beam.b - beam.a).normalize_or(rails.tangent);
                            let ends = [(beam.a, rails.up, 1.0), (beam.b, next.up, -1.0)];
                            for (e, (end, up, way)) in ends.into_iter().enumerate() {
                                let from = end + up * (0.5 * TIMBER + 0.46 * down);
                                out.push(Beam {
                                    a: from + dir * (way * 0.05),
                                    b: from + dir * (way * SHIM_LONG),
                                    up,
                                    w: crate::timber::STRINGER_W,
                                    h: 0.92 * down,
                                    key: (key, k as u64, 40 + 2 * j as u64 + e as u64),
                                });
                            }
                        }
                        out.push(beam);
                    }
                }
                for (j, side) in [-1.0f64, 1.0].into_iter().enumerate() {
                    // The stringers that meet at this frame: the lower of them is blocked up.
                    let here = [k.checked_sub(1), (k < bays).then_some(k)]
                        .into_iter()
                        .flatten()
                        .map(|bay| laid[bay][j]);
                    let down = here.clone().map(|l| l.1).fold(0.0, f64::max);
                    let aside = here.map(|l| l.0).next().unwrap_or(0.0);
                    let top = rails.pos
                        + rails.right * (side * GAUGE_HALF + aside)
                        + rails.up * (TIE_UNDERSIDE - TIMBER - down);
                    let x = (top - bed.pos).dot(bed.right);
                    let foot = bed.pos + bed.right * x + bed.up * TIE_UNDERSIDE;
                    if (top - foot).dot(bed.up) > 0.15 {
                        out.push(Beam {
                            a: foot,
                            b: top,
                            up: bed.tangent,
                            w: CRIB_TIMBER,
                            h: CRIB_TIMBER,
                            key: (key, k as u64, 30 + j as u64),
                        });
                    }
                }
            }
        }
        out
    }
}

/// The cart's space on a track that no timber may be in ([`Grown::beam_clear`]): metres
/// either side of the rails' middle and over the rails, across the rail plane as the track
/// is banked, from the ties' top up. Any track's: the cart and its rider, and the chase
/// camera's eye 2.8 m over the rails (`camera.rs`), with a little to spare at the sides.
pub const WAY: (f64, f64) = (1.25, 3.3);
/// The same for the track a support holds: the clearance envelope its timber is built
/// round (W1: `density::ENVELOPE_HALF_WIDTH`, `ENVELOPE_ABOVE`; a set's cap and a braced
/// bridge's top are over it).
pub const WAY_OWN: (f64, f64) = (
    crate::density::ENVELOPE_HALF_WIDTH,
    crate::density::ENVELOPE_ABOVE,
);
/// The chase camera's way over any track: it rides level over the rails' middle whatever
/// the bank (`camera.rs`, `chase_arm`: 2.8 m up by the level up), so this is a level box:
/// its half width, and from how high to how high over the rails' middle. Under banked
/// track a support's level bed lies lower, and a cap across the track that clears the
/// camera on level track comes down into its way (review-w2, item 14: a truss on a bank
/// of 63 degrees).
pub const CAMERA_WAY: (f64, f64, f64) = (0.6, 1.5, 2.95);
/// A stringer lower than the ties by more than this at its ends has shims there, this long.
const SHIM_LEAST: f64 = 0.03;
const SHIM_LONG: f64 = 0.45;

/// How a stringer is laid on a bend, `x` metres across from the rails' middle, between the
/// rails' frames at its two ends and in its middle. It is straight and the ties follow the
/// bend: with its ends up under the ties, a stringer on a banked bend would come up through
/// them in mid bay (review-w2, item 14: 0.17 m on a 12 m turn). So it is laid as a chord
/// is on a real curve: moved across the track by the first number (half its bow, so that the
/// rail stays over it as nearly as may be) and lowered by the second, until its middle only
/// touches the ties; at its ends the ties lie on shims.
pub fn chord(f0: &Frame, mid: &Frame, f1: &Frame, x: f64) -> (f64, f64) {
    let under = |f: &Frame| f.pos + f.right * x + f.up * TIE_UNDERSIDE;
    let off = under(mid) - 0.5 * (under(f0) + under(f1));
    (0.5 * off.dot(mid.right), (-off.dot(mid.up)).max(0.0))
}
/// A support's own track is its own for this far either side of the stretch it holds.
const HELD_NEAR: f64 = 12.0;
/// Through a node the track is read this far to either side of it for the ground.
const THROUGH_FAR: f64 = 80.0;
const P_HELD: u64 = fnv1a("grown-held");

/// A link's key as one number.
fn fnv1a_key(key: (Cell, Cell)) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for v in key.0.iter().chain(key.1.iter()) {
        h = (h ^ *v as u64).wrapping_mul(0x0100_0000_01b3);
    }
    h
}

impl Rock for Grown {
    fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3> {
        let (mut t, mut last) = (0.0, 0.0);
        while t <= max {
            let d = self.sd(from + dir * t).0;
            if d >= 0.0 {
                // The surface lies between the last point in the air and this one.
                let (mut a, mut b) = (last, t);
                for _ in 0..6 {
                    let m = 0.5 * (a + b);
                    if self.sd(from + dir * m).0 >= 0.0 {
                        b = m;
                    } else {
                        a = m;
                    }
                }
                return Some(from + dir * b);
            }
            last = t;
            t += (-0.6 * d).clamp(0.3, 3.0);
        }
        None
    }

    fn solid(&self, p: DVec3) -> bool {
        self.sd(p).0 >= 0.0
    }
}

/// A trestle's reach as built (W1).
pub const TRESTLE: f64 = TRESTLE_MAX;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choose::{By, Family};
    use crate::hollows::{HollowParams, Hollows};
    use crate::rng::Rng;

    /// Rock with no hollows at all.
    fn solid(seed: u64) -> Hollows {
        Hollows::new(
            seed,
            HollowParams {
                amount: 0.0,
                amount_spread: 0.0,
                site_fill: 0.0,
                // A ribbon of no thickness is no air at all.
                thin_least: 0.0,
                tall: 0.0,
                wide: 0.0,
                spread: 0.0,
                ..HollowParams::some()
            },
        )
    }

    /// A straight track falling 6 degrees from `from` along `dir` (level, unit).
    fn line(from: DVec3, dir: DVec3, len: f64) -> Vec<DVec3> {
        let n = (len / STEP) as usize;
        (0..=n)
            .map(|i| {
                let s = i as f64 * STEP;
                from + dir * (s * 0.9945) - DVec3::Y * (s * 0.1045)
            })
            .collect()
    }

    fn region(h: &Hollows) -> Region {
        h.region(DVec3::splat(-600.0), DVec3::splat(600.0))
    }

    /// A track that falls 1 in 10 from `from`, heading along +X at first: each piece is
    /// metres of track and the radius it turns to the right at (0: straight).
    fn turtle(from: DVec3, pieces: &[(f64, f64)]) -> Vec<DVec3> {
        let (mut p, mut heading) = (from, 0.0f64);
        let mut out = vec![p];
        for &(len, radius) in pieces {
            // Whole steps, each a little under STEP, so that a piece is as long as asked.
            let n = (len / STEP).ceil();
            let (level, fall) = (0.995 * len / n, 0.0995 * len / n);
            for _ in 0..n as usize {
                let turn = if radius > 0.0 { level / radius } else { 0.0 };
                heading += 0.5 * turn;
                p += DVec3::new(heading.cos(), 0.0, heading.sin()) * level - DVec3::Y * fall;
                heading += 0.5 * turn;
                out.push(p);
            }
        }
        out
    }

    /// The field of one track in rock with no hollows and no caves but a well's.
    fn alone(seed: u64, pts: Vec<DVec3>) -> (Grown, (Cell, Cell)) {
        let h = solid(seed);
        let q = GrowParams {
            zone_share: 0.0,
            system: 0.0,
            view_chance: 0.0,
            ..GrowParams::default()
        };
        let key = ([0, 0, 0], [0, -2, 0]);
        let s = Strand::new(seed, &q, &region(&h), key, pts);
        (Grown::new(seed, q, region(&h), vec![s]), key)
    }

    #[test]
    fn a_spiral_goes_round_a_well_and_every_coil_sees_the_next() {
        // 30 m in, three and a half turns of 12 m to the right, 30 m out.
        let coil = std::f64::consts::TAU * 12.0 / 0.995;
        let from = DVec3::new(0.0, -300.0, 0.0);
        let (g, key) = alone(
            31,
            turtle(from, &[(30.0, 0.0), (3.5 * coil, 12.0), (30.0, 0.0)]),
        );
        let s = g.strand(key).unwrap();
        assert_eq!(g.wells.len(), 1, "{:?}", g.wells);
        let w = g.wells[0];
        let middle = DVec3::new(30.0, w.a.y, 12.0);
        assert!(
            w.a.distance(w.b) < 1.5 && w.a.distance(middle) < 1.0,
            "{w:?}"
        );
        assert!((w.radius - 11.4).abs() < 0.5, "{w:?}");
        // The wall is nearest the rails at the lowest lap's ledge and steps back above it,
        // within a bracket's reach.
        let q = g.params;
        let lap = (w.low, w.radius + q.well);
        assert!(
            (w.wall(w.low, lap, &q) - w.radius).abs() < 0.2,
            "{} {w:?}",
            w.wall(w.low, lap, &q)
        );
        assert!(w.wall(w.low + 9.0, lap, &q) > w.radius + 1.5);
        assert!(w.wall(w.low + 60.0, lap, &q) <= w.radius + q.well_off + q.well + 1e-9);
        // The ledge follows the lowest lap, down and in and out: half a turn before its
        // end the lap is half a coil's fall higher, and so is the ledge on that side of
        // the well, as far from the middle as the rails are.
        let (l0, l1) = w.lowest;
        let half_way = s.pts[(l0 + l1) / 2];
        let (low_there, out_there) = g.well_low(&w, half_way);
        assert!(
            (low_there - half_way.y).abs() < 0.2,
            "{low_there} {half_way}"
        );
        assert!(low_there > w.low + 2.5, "{low_there} {}", w.low);
        assert!((out_there - 12.0).abs() < 0.5, "{out_there}");
        // The well is open inside the track all the way down, and the rock stands outside.
        let (first, last) = (10, 10 + (3.5 * coil / STEP) as usize);
        for (i, p) in s.pts.iter().enumerate() {
            if i > first && i < last {
                assert!(
                    g.sd(*p - s.right(i) * 9.5 + DVec3::Y * 1.3).0 > 0.0,
                    "the wall outside at {i}"
                );
                assert!(g.sd(*p + s.right(i) * 5.0 + DVec3::Y * 1.3).0 < 0.0);
            }
        }
        // From the second coil: the track half a coil on and half a coil back, across the
        // well, and the coil after that under it.
        let (k, half) = (first + (coil / STEP) as usize, (0.5 * coil / STEP) as usize);
        let eye = s.pts[k] + DVec3::Y * 1.7;
        for to in [k + half, k - half, k + 3 * half] {
            assert!(g.clear(eye, s.pts[to] + DVec3::Y * 0.5), "from {k} to {to}");
        }
        // It counts as out of a drift there.
        assert_eq!(g.made(s)[k], Made::Cave);
        // No rock is kept under a pass: one coil over another is not shelf over shelf. Under
        // the top coil there is air down to the coil below.
        let top = s.pts[first + half];
        assert!(g.sd(top - DVec3::Y * 2.5).0 < 0.0, "air under the top coil");
        // What holds it: the ground in the drift, then timber from the wall down the well
        // (a trestle would stand on the coil below), the ground again at the bottom.
        // Nothing is unheld, and no timber is in the way of a coil.
        let held = g.held(key);
        for h in &held {
            println!(
                "{:6.1} to {:6.1}: {:?}, {:.0} m",
                h.s0, h.s1, h.by, h.timber
            );
        }
        assert!(held.iter().all(|h| h.by != By::Nothing), "a stretch unheld");
        assert_eq!(held[0].by, By::Ground);
        let family = |h: &Held| match h.by {
            By::Support(k) => Family::of(k),
            _ => None,
        };
        let on_wall: f64 = held
            .iter()
            .filter(|h| matches!(family(h), Some(Family::Wall | Family::HalfShelf)))
            .map(|h| h.s1 - h.s0)
            .sum();
        assert!(on_wall > 1.5 * coil, "{on_wall:.0} m held from the wall");
        // Under the top coils nothing stands on the floor.
        let at = |m: f64| held.iter().find(|h| h.s0 <= m && m < h.s1).unwrap();
        assert_ne!(family(at(30.0 + 0.5 * coil)), Some(Family::Trestle));
        // More than one kind of support down the well.
        let mut kinds: Vec<String> = held
            .iter()
            .filter(|h| h.s0 > 30.0)
            .map(|h| format!("{:?}", h.by))
            .collect();
        kinds.sort();
        kinds.dedup();
        assert!(kinds.len() >= 2, "{kinds:?}");
    }

    /// Rock carries one level of track, timber the next (user, 2026-12-22), in a shaft
    /// with laps of one size and in one whose track tightens as it goes down, each with
    /// its way in: no block of rock hangs over or under a track (upright through every
    /// point of the tracks, what rock there is stands on the shaft's floor, reaches its
    /// roof, or is as thick as sound rock: the wall over the mouth of the way out), and
    /// where the track tightens the rim carries the first lap and nothing but timber the
    /// laps under it, down to the floor.
    #[test]
    fn no_rock_hangs_in_a_shaft_and_rock_carries_one_level_of_it() {
        let from = DVec3::new(0.0, -300.0, 0.0);
        let coil = std::f64::consts::TAU * 12.0 / 0.995;
        let even = turtle(from, &[(30.0, 0.0), (3.5 * coil, 12.0), (60.0, 0.0)]);
        // Two and a half turns from 16.5 m, 3.3 m tighter each, a quarter turn at a time.
        let mut pieces = vec![(30.0, 0.0)];
        pieces.extend((0..10).map(|k| {
            let r = 16.5 - 0.825 * (k as f64 + 0.5);
            (std::f64::consts::FRAC_PI_2 * r / 0.995, r)
        }));
        let turns: f64 = pieces[1..].iter().map(|p| p.0).sum();
        pieces.push((60.0, 0.0));
        let tighter = turtle(from, &pieces);
        let thin = GrowParams::default().roof;
        // The last: the shaft of laps of one size without the rule that cuts a thin roof
        // away, where the ledge under the lowest lap is a thin roof over the way out.
        for (what, link, roof) in [
            ("laps of one size", even.clone(), thin),
            ("laps that tighten", tighter, thin),
            ("laps of one size, thin roofs left", even, 0.0),
        ] {
            let h = solid(31);
            // The wall plain, so that what is found is the rule and not the rock's play.
            let q = GrowParams {
                zone_share: 0.0,
                system: 0.0,
                view_chance: 0.0,
                rough: 0.0,
                well_play: 0.0,
                roof,
                ..GrowParams::default()
            };
            let way_in: Vec<DVec3> = (0..=30)
                .rev()
                .map(|i| {
                    let s = i as f64 * STEP;
                    from - DVec3::X * (s * 0.995) + DVec3::Y * (s * 0.0995)
                })
                .collect();
            let (up, here, down) = ([0, 1, 0], [0, 0, 0], [0, -2, 0]);
            let strands = vec![
                Strand::new(31, &q, &region(&h), (up, here), way_in),
                Strand::new(31, &q, &region(&h), (here, down), link),
            ];
            let g = Grown::new(31, q, region(&h), strands);
            assert_eq!(g.wells.len(), 1, "{what}: {:?}", g.wells);
            let w = g.wells[0];
            let (floor, top) = (w.a.y - w.half, w.a.y + w.half);
            let mut hangs = Vec::new();
            for s in &g.strands {
                for (i, p) in s.pts.iter().enumerate() {
                    let out = (p.x - w.a.x).hypot(p.z - w.a.z);
                    if out > w.least + q.well_off + 8.0 {
                        continue;
                    }
                    // Upright through the point, from over the floor to under the roof.
                    let n = ((top - floor - 1.0) / 0.25) as usize;
                    let rock: Vec<bool> = (0..=n)
                        .map(|k| g.sd(DVec3::new(p.x, floor + 0.5 + 0.25 * k as f64, p.z)).0 > 0.0)
                        .collect();
                    let mut k = 0;
                    while k <= n {
                        if !rock[k] {
                            k += 1;
                            continue;
                        }
                        let a = k;
                        while k <= n && rock[k] {
                            k += 1;
                        }
                        if a > 0 && k <= n && 0.25 * ((k - a) as f64) < thin {
                            // With the whole column from the floor up, for whoever reads
                            // the failure: what each stretch of it is.
                            let what_at = |j: usize| {
                                let at = DVec3::new(p.x, floor + 0.5 + 0.25 * j as f64, p.z);
                                match g.sd(at) {
                                    (d, _) if d > 0.0 => "rock",
                                    (_, Air::Cut) => "cut",
                                    (_, Air::Grown) => "grown",
                                    (_, Air::Hollow(_)) => "hollow",
                                }
                            };
                            let mut column = String::new();
                            let mut from = 0;
                            for j in 1..=n + 1 {
                                if j > n || what_at(j) != what_at(from) {
                                    column += &format!(
                                        " {} to {:.1},",
                                        what_at(from),
                                        0.5 + 0.25 * j as f64
                                    );
                                    from = j;
                                }
                            }
                            hangs.push(format!(
                                "{:?} point {i}, {out:.1} m from the middle, rails {:.1} m over the floor: rock from {:.1} to {:.1} m over the floor; the column from 0.5 m up:{column}",
                                s.key,
                                p.y - floor,
                                0.5 + 0.25 * a as f64,
                                0.5 + 0.25 * k as f64,
                            ));
                        }
                    }
                }
            }
            if roof == 0.0 {
                assert!(!hangs.is_empty(), "{what}: this test finds no thin roof");
                continue;
            }
            assert!(hangs.is_empty(), "{what}: {hangs:#?}");
            if what == "laps that tighten" {
                // From a lap and a half down to 3 m over the floor: no rock under the rails.
                let s = g.strand((here, down)).unwrap();
                let (a, b) = (
                    ((30.0 + 0.6 * turns) / STEP) as usize,
                    ((30.0 + turns) / STEP) as usize,
                );
                let on_rock: Vec<usize> = (a..b)
                    .filter(|&i| s.pts[i].y > floor + 3.0)
                    .filter(|&i| {
                        [0.6, 1.2, 1.8]
                            .iter()
                            .any(|d| g.sd(s.pts[i] - DVec3::Y * *d).0 > 0.0)
                    })
                    .collect();
                assert!(on_rock.is_empty(), "on rock at {on_rock:?}");
                // And its first lap starts on the rim's rock.
                let first = s.pts[(40.0 / STEP) as usize];
                assert!(
                    g.sd(first - DVec3::Y * 1.2).0 > 0.0,
                    "the rim under the first lap"
                );
            }
        }
    }

    /// A stringer on a banked bend lies under the ties from end to end: laid as a chord, its
    /// middle touches them and nowhere does it come up through them (review-w2, item 14:
    /// with its ends up under the ties it stood 0.17 m into them on a 12 m turn).
    #[test]
    fn a_stringer_on_a_banked_bend_stays_under_the_ties() {
        // A 12 m turn to the right, banked 60 degrees, falling 1 in 10.
        let (r, bank) = (12.0f64, 60.0f64.to_radians());
        let frame = |s: f64| {
            let a = s / r;
            let tangent = DVec3::new(a.cos(), -0.1, a.sin()).normalize();
            let (right, up) = level_basis(tangent);
            let up = up * bank.cos() + right * bank.sin();
            Frame {
                pos: DVec3::new(r * a.sin(), -0.1 * s, r * (1.0 - a.cos())),
                tangent,
                up,
                right: tangent.cross(up),
                curvature: DVec3::ZERO,
            }
        };
        let (f0, mid, f1) = (frame(0.0), frame(2.0), frame(4.0));
        for x in [-GAUGE_HALF, GAUGE_HALF] {
            let (aside, down) = chord(&f0, &mid, &f1, x);
            // As laid with its ends under the ties it would stand this far into them.
            assert!(down > 0.1 && down < 0.2, "{down}");
            assert!(aside.abs() > 0.03 && aside.abs() < 0.12, "{aside}");
            // The top of the stringer as laid, along its length, against the ties' undersides.
            let top = |f: &Frame| f.pos + f.right * (x + aside) + f.up * (TIE_UNDERSIDE - down);
            let (a, b) = (top(&f0), top(&f1));
            let mut least = f64::INFINITY;
            for i in 0..=20 {
                let t = i as f64 / 20.0;
                let here = frame(4.0 * t);
                let over = (a.lerp(b, t) - (here.pos + here.up * TIE_UNDERSIDE)).dot(here.up);
                assert!(over < 0.005, "{over} over the ties' undersides at {t}");
                least = least.min(-over);
            }
            assert!(least < 0.01, "its middle {least} under the ties");
        }
        // On straight track it is laid as it was.
        let straight = |s: f64| Frame {
            pos: DVec3::X * s,
            tangent: DVec3::X,
            up: DVec3::Y,
            right: DVec3::X.cross(DVec3::Y),
            curvature: DVec3::ZERO,
        };
        let laid = chord(&straight(0.0), &straight(2.0), &straight(4.0), GAUGE_HALF);
        assert!(laid.0.abs() < 1e-9 && laid.1.abs() < 1e-9, "{laid:?}");
    }

    /// A junction over its own lap's pit stands on a landing: rock under both lines while
    /// they run side by side, and the lower pass in a tunnel through it with sound rock
    /// over it. Without the rule the junction hangs over the pit.
    #[test]
    fn a_junction_over_a_pit_stands_on_a_landing() {
        let from = DVec3::new(0.0, -300.0, 0.0);
        let half = std::f64::consts::PI * 12.0 / 0.995;
        // An oval that begins its round at the node: 30 m out, back 60 m beside itself, and
        // on under its way in, its node and its own first 30 m, a lap lower.
        let lap = turtle(
            from,
            &[
                (30.0, 0.0),
                (half, 12.0),
                (60.0, 0.0),
                (half, 12.0),
                (120.0, 0.0),
            ],
        );
        // The sister leaves beside it and bears off to the left.
        let sister: Vec<DVec3> = turtle(from, &[(12.0, 0.0), (60.0, 40.0)])
            .into_iter()
            .map(|p| DVec3::new(p.x, p.y, -p.z))
            .collect();
        let way_in: Vec<DVec3> = (0..=30)
            .rev()
            .map(|i| {
                let s = i as f64 * STEP;
                from - DVec3::X * (s * 0.995) + DVec3::Y * (s * 0.0995)
            })
            .collect();
        let (up, here, down, aside) = ([0, 1, 0], [0, 0, 0], [0, -2, 0], [1, -1, 1]);
        let build = |landing: f64| {
            let h = solid(37);
            let q = GrowParams {
                zone_share: 0.0,
                system: 0.0,
                view_chance: 0.0,
                rough: 0.0,
                well_play: 0.0,
                landing,
                ..GrowParams::default()
            };
            let strands = vec![
                Strand::new(37, &q, &region(&h), (up, here), way_in.clone()),
                Strand::new(37, &q, &region(&h), (here, down), lap.clone()),
                Strand::new(37, &q, &region(&h), (here, aside), sister.clone()),
            ];
            Grown::new(37, q, region(&h), strands)
        };
        // Rock under the rails, under the track's own cut.
        let on_rock = |g: &Grown, p: DVec3| g.sd(p - DVec3::Y * 1.5).0 > 0.0;
        let g = build(GrowParams::default().landing);
        assert_eq!(g.wells.len(), 1, "{:?}", g.wells);
        // Side by side for the first 30 m: both on rock.
        for key in [(here, down), (here, aside)] {
            let s = g.strand(key).unwrap();
            for (i, p) in s.pts.iter().enumerate().take(11) {
                assert!(on_rock(&g, *p), "{key:?} point {i} is not on rock");
            }
        }
        // The lower pass under them: in its own cut, and rock from over it to the junction.
        let s = g.strand((here, down)).unwrap();
        let under: Vec<DVec3> = s
            .pts
            .iter()
            .copied()
            .filter(|p| p.y < from.y - 10.0 && p.z.abs() < 1.0 && (0.0..=24.0).contains(&p.x))
            .collect();
        assert!(
            under.len() >= 6,
            "the lower pass under the junction: {under:?}"
        );
        for p in under {
            assert!(
                matches!(g.sd(p + DVec3::Y * 1.3), (d, Air::Cut) if d < 0.0),
                "the lower pass is not in its cut at x {:.0}",
                p.x
            );
            let mut y = p.y + 4.2;
            while y <= from.y - 0.1 * p.x - 1.5 {
                assert!(
                    g.sd(DVec3::new(p.x, y, p.z)).0 > 0.0,
                    "air {:.1} m over the lower pass at x {:.0}",
                    y - p.y,
                    p.x
                );
                y += 0.5;
            }
        }
        // Beside the landing the pit is as open as it was: the junction looks into it.
        let beside = DVec3::new(15.0, from.y - 4.0, 12.0);
        assert!(g.sd(beside).0 < 0.0, "the pit is shut beside the junction");
        // Without the rule the junction hangs over its pit.
        let bare = build(0.0);
        let s = bare.strand((here, down)).unwrap();
        assert!(
            (3..=9).any(|i| !on_rock(&bare, s.pts[i])),
            "this test finds no junction over a pit"
        );
        // Brackets off the pit's wall hold it even so: it is not one that needs a landing.
        assert!(!bare.wants_landing(here), "{:?}", bare.held((here, down)));
    }

    /// A landing stands only where a junction needs one: where, grown without, nothing
    /// holds one of its lines near it. A fork in solid rock needs none, and has none where
    /// its lines say so.
    #[test]
    fn a_landing_only_where_a_junction_needs_one() {
        let h = solid(43);
        let from = DVec3::new(0.0, -300.0, 0.0);
        let (up, here, on_to, aside) = ([0, 1, 0], [0, 0, 0], [1, -1, 0], [1, -1, 1]);
        let build = |landing: f64, lands: bool| {
            let q = GrowParams {
                zone_share: 0.0,
                system: 0.0,
                view_chance: 0.0,
                rough: 0.0,
                landing,
                ..GrowParams::default()
            };
            let [way_in, on, off] = fork(from);
            let strands = [
                ((up, here), way_in),
                ((here, on_to), on),
                ((here, aside), off),
            ]
            .into_iter()
            .map(|(key, pts)| Strand::new(43, &q, &region(&h), key, pts).landed([lands; 2]))
            .collect();
            Grown::new(43, q, region(&h), strands)
        };
        let bare = build(0.0, true);
        assert!(!bare.wants_landing(here), "a fork in solid rock");
        // The end of a line is no junction, and nowhere is none.
        assert!(!bare.wants_landing(up) && !bare.wants_landing([9, 9, 9]));
        let most = |g: &Grown| {
            let s = g.strand((here, on_to)).unwrap();
            s.landing.iter().copied().fold(0.0, f64::max)
        };
        let landing = GrowParams::default().landing;
        assert_eq!(most(&build(landing, false)), 0.0);
        assert!(most(&build(landing, true)) > 0.9);

        // A junction at the rim of a shaft 50 m across, and its line in comes over the
        // shaft: no wall in reach, the floor too far under a trestle, the far rim further
        // than a truss spans.
        let coil = std::f64::consts::TAU * 25.0 / 0.995;
        let spiral = turtle(from, &[(3.0 * coil, 25.0), (60.0, 0.0)]);
        let quarter = std::f64::consts::FRAC_PI_2 * 10.0 / 0.995;
        let over: Vec<DVec3> = turtle(from, &[(quarter, 10.0), (90.0, 0.0)])
            .into_iter()
            .rev()
            .map(|p| DVec3::new(-p.x, 2.0 * from.y - p.y, p.z))
            .collect();
        let [_, _, off] = fork(from);
        let q = GrowParams {
            zone_share: 0.0,
            system: 0.0,
            view_chance: 0.0,
            rough: 0.0,
            landing: 0.0,
            ..GrowParams::default()
        };
        let strands = [
            ((up, here), over),
            ((here, on_to), spiral),
            ((here, aside), off),
        ]
        .into_iter()
        .map(|(key, pts)| Strand::new(43, &q, &region(&h), key, pts))
        .collect();
        let bare = Grown::new(43, q, region(&h), strands);
        assert_eq!(bare.wells.len(), 1, "{:?}", bare.wells);
        assert!(bare.wants_landing(here), "{:?}", bare.held((up, here)));
    }

    /// A junction stands whatever another track opens under it: the shaft of a spiral that
    /// is no line of the junction's leaves the rock under the junction's lines where they
    /// run side by side, and is as open as ever beside them. Without the standing the
    /// junction hangs in the shaft (seed 1 of the network, 22 December: six stretches at
    /// five junctions over other tracks' caves, held by nothing).
    #[test]
    fn a_junction_keeps_its_rock_over_another_tracks_shaft() {
        let h = solid(43);
        let from = DVec3::new(0.0, -300.0, 0.0);
        let (up, here, on_to, aside) = ([0, 1, 0], [0, 0, 0], [1, -1, 0], [1, -1, 1]);
        // Three coils of 25 m round a middle 10 m past the junction, between whose passes
        // the junction's lines go 6 m clear.
        let coil = std::f64::consts::TAU * 25.0 / 0.995;
        let top = DVec3::new(10.0, -277.5, -25.0);
        let spiral = turtle(top, &[(3.0 * coil, 25.0), (60.0, 0.0)]);
        let build = |landing: f64| {
            let q = GrowParams {
                zone_share: 0.0,
                system: 0.0,
                view_chance: 0.0,
                rough: 0.0,
                landing,
                ..GrowParams::default()
            };
            let [way_in, on, off] = fork(from);
            let strands = [
                ((up, here), way_in),
                ((here, on_to), on),
                ((here, aside), off),
                (([5, 5, 5], [5, 3, 5]), spiral.clone()),
            ]
            .into_iter()
            .map(|(key, pts)| Strand::new(43, &q, &region(&h), key, pts).landed([false; 2]))
            .collect();
            Grown::new(43, q, region(&h), strands)
        };
        let (bare, g) = (build(0.0), build(GrowParams::default().landing));
        assert_eq!(g.wells.len(), 1, "{:?}", g.wells);
        // No landing anywhere, a standing at the junction.
        let s = g.strand((here, on_to)).unwrap();
        assert!(s.landing.iter().all(|&l| l == 0.0));
        assert!(s.stand[2] > 0.9, "no standing: {}", s.stand[2]);
        // Under the line out, 9 m from the junction and 12 m down: the shaft without the
        // standing, rock with it; 16 m to the side the shaft is open either way.
        let under = from + DVec3::X * 9.0 - DVec3::Y * 12.0;
        assert!(bare.sd(under).0 < -1.0, "{:?}", bare.sd(under));
        assert!(g.sd(under).0 > 0.5, "{:?}", g.sd(under));
        let beside = under + DVec3::Z * 16.0;
        assert!(g.sd(beside).0 < -1.0, "{:?}", g.sd(beside));
        // It goes down two thirds of the way to the junction under it and no further (here
        // the least, 20 m, from 2 m under the rails): a metre under its foot the shaft is
        // open again.
        assert!(
            (s.stand_deep - STAND_DEEP.0).abs() < 1e-9,
            "{}",
            s.stand_deep
        );
        let foot = from + DVec3::X * 9.0 - DVec3::Y * (0.9 + g.params.foot_down + s.stand_deep);
        assert!(g.sd(foot + DVec3::Y * 2.0).0 > 0.5);
        assert!(g.sd(foot - DVec3::Y).0 < 0.0, "{:?}", g.sd(foot - DVec3::Y));
        // And the line lies on it: the ground holds its first 20 m.
        let held = g.held((here, on_to));
        assert!(
            held.iter()
                .filter(|h| h.s0 < 20.0)
                .all(|h| h.by == choose::By::Ground),
            "{held:?}"
        );
        // The spiral's own junctions are not this one: its shaft is not the junction's own.
        assert!(!bare.wants_landing([5, 5, 5]));
    }

    /// A junction's two lines out, side by side, with the line in: the one runs straight
    /// on along +X, the other bears off to its left.
    fn fork(from: DVec3) -> [Vec<DVec3>; 3] {
        let on = turtle(from, &[(120.0, 0.0)]);
        let off: Vec<DVec3> = turtle(from, &[(12.0, 0.0), (60.0, 40.0)])
            .into_iter()
            .map(|p| DVec3::new(p.x, p.y, 2.0 * from.z - p.z))
            .collect();
        let way_in: Vec<DVec3> = (0..=30)
            .rev()
            .map(|i| {
                let s = i as f64 * STEP;
                from - DVec3::X * (s * 0.995) + DVec3::Y * (s * 0.0995)
            })
            .collect();
        [way_in, on, off]
    }

    /// A landing's edge is not over a track that runs along under it, nor a thin wall
    /// beside it: it is carried 3 m past that track's cut, or where that is too wide it
    /// ends short of the cut (review-w2, item 12).
    #[test]
    fn a_landing_keeps_its_edge_off_a_track_that_runs_under_it() {
        let from = DVec3::new(0.0, -300.0, 0.0);
        let [way_in, on, off] = fork(from);
        let (up, here, down, aside) = ([0, 1, 0], [0, 0, 0], [0, -2, 0], [1, -1, 1]);
        // A track `beside` metres to the right of the line straight on, 12 m under it.
        let side = |beside: f64| {
            let h = solid(41);
            let q = GrowParams {
                zone_share: 0.0,
                system: 0.0,
                view_chance: 0.0,
                ..GrowParams::default()
            };
            let lower = line(from + DVec3::new(-40.0, -8.0, beside), DVec3::X, 160.0);
            let strands = vec![
                Strand::new(41, &q, &region(&h), (up, here), way_in.clone()),
                Strand::new(41, &q, &region(&h), (here, down), on.clone()),
                Strand::new(41, &q, &region(&h), (here, aside), off.clone()),
                Strand::new(41, &q, &region(&h), ([5, -1, 5], [6, -2, 5]), lower),
            ];
            let g = Grown::new(41, q, region(&h), strands);
            let s = g.strand((here, down)).unwrap();
            assert!(s.landing[4] > 0.9, "no landing: {}", s.landing[4]);
            (s.landing_side[4], q.cut)
        };
        // Under the edge: carried 3 m past its cut.
        let (wide, cut) = side(6.0);
        assert!((wide - (6.0 + cut + 3.0)).abs() < 0.2, "{wide}");
        // Too far out for that: ended short of its cut.
        let (wide, cut) = side(9.0);
        assert!((wide - (9.0 - cut)).abs() < 0.2, "{wide}");
        // Well inside the landing, or well outside it: as wide as it was.
        assert_eq!(side(0.5).0, LANDING_SIDE);
        assert_eq!(side(16.0).0, LANDING_SIDE);
    }

    /// A landing is added rock: a junction over a hollow of the first layer stands on a
    /// column from the hollow's floor, where without the landing it hangs over the hollow
    /// (review-w2, item 12; the user: "we can cut into (or add) rock").
    #[test]
    fn a_junction_over_a_hollow_stands_on_added_rock() {
        let seed = 5;
        let h = Hollows::new(seed, HollowParams::some());
        let r = region(&h);
        // The place deepest inside a hollow, of a grid of places.
        let mut best = (0.0, DVec3::ZERO);
        for x in (-300..=300).step_by(15) {
            for y in (-450..=-150).step_by(10) {
                for z in (-300..=300).step_by(15) {
                    let p = DVec3::new(x as f64, y as f64, z as f64);
                    let d = r.sd(p).0;
                    if d < best.0 {
                        best = (d, p);
                    }
                }
            }
        }
        let (inside, hollow) = best;
        assert!(inside < -3.0, "no hollow in this rock: {inside}");
        // The junction 6 m over that place and 6 m before it.
        let from = hollow + DVec3::new(-6.0, 6.0, 0.0);
        let [way_in, on, off] = fork(from);
        let (up, here, down, aside) = ([0, 1, 0], [0, 0, 0], [0, -2, 0], [1, -1, 1]);
        let build = |landing: f64| {
            let q = GrowParams {
                zone_share: 0.0,
                system: 0.0,
                view_chance: 0.0,
                landing,
                ..GrowParams::default()
            };
            let strands = vec![
                Strand::new(seed, &q, &r, (up, here), way_in.clone()),
                Strand::new(seed, &q, &r, (here, down), on.clone()),
                Strand::new(seed, &q, &r, (here, aside), off.clone()),
            ];
            Grown::new(seed, q, region(&h), strands)
        };
        let bare = build(0.0);
        assert!(
            bare.sd(hollow).0 < 0.0,
            "the hollow is shut without a landing"
        );
        let g = build(GrowParams::default().landing);
        let s = g.strand((here, down)).unwrap();
        assert!(s.landing[2] > 0.9, "no landing: {}", s.landing[2]);
        // Rock under the junction where the hollow was, and to both sides of the line.
        for z in [-4.0, 0.0, 4.0] {
            let p = hollow + DVec3::Z * z;
            assert!(g.sd(p).0 > 0.0, "air under the junction, {z} m aside");
        }
        // The track's own cut is open over it.
        assert!(matches!(g.sd(s.pts[2] + DVec3::Y * 1.3), (d, _) if d < 0.0));
    }

    #[test]
    fn a_lap_goes_round_a_pit_and_sees_its_far_side() {
        // 30 m in, a half turn, 60 m back, a half turn, 60 m out under the way in, and on.
        let half = std::f64::consts::PI * 12.0 / 0.995;
        let from = DVec3::new(0.0, -300.0, 0.0);
        let pieces = [
            (30.0, 0.0),
            (half, 12.0),
            (60.0, 0.0),
            (half, 12.0),
            (100.0, 0.0),
        ];
        let (g, key) = alone(32, turtle(from, &pieces));
        let s = g.strand(key).unwrap();
        assert_eq!(g.wells.len(), 1, "{:?}", g.wells);
        let w = g.wells[0];
        let (lo, hi) = if w.a.x < w.b.x {
            (w.a, w.b)
        } else {
            (w.b, w.a)
        };
        assert!(
            (lo.x + 30.0).abs() < 2.0 && (hi.x - 30.0).abs() < 2.0,
            "{w:?}"
        );
        assert!(
            (lo.z - 12.0).abs() < 1.0 && (hi.z - 12.0).abs() < 1.0,
            "{w:?}"
        );
        assert!((w.radius - 11.4).abs() < 0.6, "{w:?}");
        // What holds it round the pit: nothing is unheld; the way in, which has the way out
        // under it, is in the air and not on a trestle (that would stand on the way out);
        // at the pit's floor the track is on the ground again.
        let held = g.held(key);
        for h in &held {
            println!(
                "{:6.1} to {:6.1}: {:?}, {:.0} m",
                h.s0, h.s1, h.by, h.timber
            );
        }
        assert!(held.iter().all(|h| h.by != By::Nothing), "a stretch unheld");
        let at = |m: f64| held.iter().find(|h| h.s0 <= m && m < h.s1).unwrap();
        assert!(
            matches!(at(15.0).by, By::Support(k) if Family::of(k) != Some(Family::Trestle)),
            "{:?}",
            at(15.0)
        );
        assert_eq!(held.last().unwrap().by, By::Ground);
        // From the way in, the far leg across the pit; from the far leg, the way out
        // under the way in.
        let near = |x: f64, z: f64, from: usize| {
            (from..s.pts.len())
                .find(|i| (s.pts[*i].x - x).abs() < 1.6 && (s.pts[*i].z - z).abs() < 1.6)
                .unwrap()
        };
        let (way_in, far, out) = (near(15.0, 0.0, 0), near(15.0, 24.0, 0), near(15.0, 0.0, 30));
        assert!(s.pts[way_in].y - s.pts[out].y > 15.0);
        let eye = DVec3::Y * 1.7;
        assert!(g.clear(s.pts[way_in] + eye, s.pts[far] + DVec3::Y * 0.5));
        assert!(g.clear(s.pts[far] + eye, s.pts[out] + DVec3::Y * 0.5));
        assert!(g.clear(s.pts[far] + eye, s.pts[way_in] + DVec3::Y * 0.5));
    }

    /// A lap that tightens (`lattice::LAP_TIGHT`: a hairpin of 16.5 m, a leg, one of 10 m,
    /// a leg) comes back 13 m to the inside of its first stretch, not under it. With
    /// [`GrowParams::tight`] it goes round a well all the same: the first lap rides the
    /// rim on rock, the leg after it comes down inside on timber, and the well does not
    /// open behind the lap's start, where the line into its junction runs.
    #[test]
    fn a_lap_that_tightens_rides_its_rim_and_comes_down_inside() {
        let half = |r: f64| std::f64::consts::PI * r / 0.995;
        let from = DVec3::new(0.0, -300.0, 0.0);
        let pieces = [
            (36.0, 0.0),
            (half(16.5), 16.5),
            (40.0, 0.0),
            (half(10.0), 10.0),
            (130.0, 0.0),
        ];
        let pts = turtle(from, &pieces);
        // Without the dial it goes round nothing.
        assert!(alone(34, pts.clone()).0.wells.is_empty());
        let h = solid(34);
        let q = GrowParams {
            zone_share: 0.0,
            system: 0.0,
            view_chance: 0.0,
            tight: 21.0,
            ..GrowParams::default()
        };
        let key = ([0, 0, 0], [0, -2, 0]);
        let strand = Strand::new(34, &q, &region(&h), key, pts);
        let g = Grown::new(34, q, region(&h), vec![strand]);
        let s = g.strand(key).unwrap();
        assert_eq!(g.wells.len(), 1, "{:?}", g.wells);
        let w = g.wells[0];
        // Its middle line: midway between the far leg (33 m to the right of the first
        // stretch) and the leg that comes back (13 m), from the one hairpin to the other.
        let (lo, hi) = if w.a.x < w.b.x {
            (w.a, w.b)
        } else {
            (w.b, w.a)
        };
        assert!(
            (lo.z - 23.0).abs() < 1.0 && (hi.z - 23.0).abs() < 1.0,
            "{w:?}"
        );
        assert!(
            (lo.x + 4.0).abs() < 2.5 && (hi.x - 42.5).abs() < 2.5,
            "{w:?}"
        );
        // The ledge is under the first lap, and its end is walled back to its start.
        assert!(
            w.closed && w.lowest.0 == w.round.0 && w.lowest.1 < w.round.1,
            "{w:?}"
        );
        let held = g.held(key);
        for h in &held {
            println!(
                "{:6.1} to {:6.1}: {:?}, {:.0} m",
                h.s0, h.s1, h.by, h.timber
            );
        }
        assert!(held.iter().all(|h| h.by != By::Nothing), "a stretch unheld");
        let at = |m: f64| held.iter().find(|h| h.s0 <= m && m < h.s1).unwrap();
        // The first stretch, the wide hairpin and the far leg are on the rim's rock.
        for m in [10.0, 60.0, 110.0] {
            let on_rock = match at(m).by {
                By::Ground => true,
                By::Support(k) => {
                    matches!(Family::of(k), Some(Family::Ledge | Family::HalfShelf))
                }
                _ => false,
            };
            assert!(on_rock, "at {m} m: {:?}", at(m));
        }
        // The leg that comes back is inside the well: on timber over its floor, then on it.
        assert!(
            matches!(at(188.0).by, By::Support(_) | By::Span(_)),
            "{:?}",
            at(188.0)
        );
        assert_eq!(held.last().unwrap().by, By::Ground);
        // The well is open between the first stretch and the leg that comes back, the rock
        // stands under the first stretch, and nothing opens behind the lap's start.
        assert!(g.sd(DVec3::new(22.0, -310.0, 7.0)).0 < 0.0);
        assert!(g.sd(DVec3::new(22.0, -310.0, -0.8)).0 > 0.0);
        // (From 8 m to that side on, the air over the leg that comes back, on its ledge.)
        for x in [-3.0, -6.0, -10.0] {
            for z in [1.5, 3.0, 5.0] {
                for y in [-303.0, -310.0, -318.0] {
                    let p = DVec3::new(x, y, z);
                    assert!(g.sd(p).0 > 0.0, "air behind the lap's start at {p}");
                }
            }
        }
        // From the first stretch, the far leg across the well; from the far leg, the
        // first stretch and the leg that comes back, 16 m under the first.
        let near = |x: f64, z: f64| {
            (0..s.pts.len())
                .find(|i| (s.pts[*i].x - x).abs() < 1.6 && (s.pts[*i].z - z).abs() < 1.6)
                .unwrap()
        };
        let (first, far, lower) = (near(21.0, 0.0), near(21.0, 33.0), near(24.0, 13.0));
        assert!(s.pts[first].y - s.pts[lower].y > 12.0);
        let eye = DVec3::Y * 1.7;
        assert!(g.clear(s.pts[first] + eye, s.pts[far] + DVec3::Y * 0.5));
        assert!(g.clear(s.pts[far] + eye, s.pts[first] + DVec3::Y * 0.5));
        assert!(g.clear(s.pts[far] + eye, s.pts[lower] + DVec3::Y * 0.5));
    }

    #[test]
    fn the_zone_dial_is_a_share() {
        // The spread of gradient noise, and the share of the world over the dial's value.
        let mut rng = Rng::new(3, 3, 3);
        let n = 60_000;
        let v: Vec<f64> = (0..n)
            .map(|_| {
                let p = DVec3::new(
                    rng.range(-900.0, 900.0),
                    rng.range(-900.0, 900.0),
                    rng.range(-900.0, 900.0),
                );
                gradient_noise(77, p)
            })
            .collect();
        let sd = (v.iter().map(|x| x * x).sum::<f64>() / n as f64).sqrt();
        assert!((sd - NOISE_SPREAD).abs() < 0.02, "spread {sd:.3}");
        for share in [0.1, 0.2, 0.4] {
            let over = noise_over(share);
            let got = v.iter().filter(|x| **x > over).count() as f64 / n as f64;
            assert!((got - share).abs() < 0.035, "asked {share}, got {got:.3}");
        }
    }

    #[test]
    fn in_solid_rock_a_track_is_a_drift_and_its_cut_is_air() {
        let h = solid(5);
        let q = GrowParams {
            zone_share: 0.0,
            system: 0.0,
            ..GrowParams::default()
        };
        let pts = line(DVec3::new(0.0, -300.0, 0.0), DVec3::X, 240.0);
        let key = ([0, 0, 0], [1, 0, 0]);
        let g = Grown::new(
            5,
            q,
            region(&h),
            vec![Strand::new(5, &q, &region(&h), key, pts)],
        );
        let s = g.strand(key).unwrap();
        let made = g.made(s);
        assert!(made.iter().all(|m| *m == Made::Drift));
        assert!(g.holds(s, &made, TRESTLE).iter().all(|x| *x == Hold::Cut));
        for (i, p) in s.pts.iter().enumerate() {
            assert!(g.sd(*p + DVec3::Y * q.cut_up).0 < -2.0, "the cut at {i}");
            assert!(
                g.sd(*p + DVec3::Y * 9.0).0 > 0.0,
                "rock over the cut at {i}"
            );
            // The floor of the cut is the ground.
            let floor = g.free(*p + DVec3::Y * 0.5, -DVec3::Y, 8.0).unwrap() - 0.5;
            assert!(floor < ON_GROUND, "floor {floor:.2} at {i}");
        }
    }

    #[test]
    fn in_cavey_rock_a_track_has_a_cave_that_holds_it() {
        let h = solid(6);
        let q = GrowParams {
            zone_share: 1.0,
            system: 0.0,
            zone_open: 1.0,
            ..GrowParams::default()
        };
        let pts = line(DVec3::new(0.0, -300.0, 0.0), DVec3::X, 300.0);
        let key = ([0, 0, 0], [1, 0, 0]);
        let g = Grown::new(
            6,
            q,
            region(&h),
            vec![Strand::new(6, &q, &region(&h), key, pts)],
        );
        let s = g.strand(key).unwrap();
        let made = g.made(s);
        assert!(made.iter().all(|m| *m == Made::Cave || *m == Made::Bore));
        assert!(made.iter().filter(|m| **m == Made::Cave).count() > s.pts.len() / 2);
        let holds = g.holds(s, &made, TRESTLE);
        // A cave of the track's own never leaves it out of reach.
        assert!(
            holds
                .iter()
                .all(|x| matches!(x, Hold::Ground | Hold::Trestle | Hold::Wall)),
            "{holds:?}"
        );
        for p in &s.pts {
            assert!(g.sd(*p + DVec3::Y * q.cut_up).0 < 0.0);
        }
    }

    /// Where a track's own cave is a chasm, its floor past a trestle's reach, the track is
    /// within a bracket's reach of one of its walls wherever between them it runs: the
    /// chasm is narrower where the track crosses from one wall to the other. (Seed 1 of the
    /// network, 23 December: 36 m of a link in the middle of a chasm of its own 13.6 m wide
    /// and 32 to 40 m deep under it, held by nothing.)
    #[test]
    fn in_a_chasm_of_its_own_a_track_keeps_a_wall_in_reach() {
        let h = solid(6);
        let q = GrowParams {
            zone_share: 1.0,
            system: 0.0,
            zone_open: 1.0,
            view_chance: 0.0,
            ..GrowParams::default()
        };
        let r = region(&h);
        let (mut deep, mut between) = (0, 0);
        for k in 0..12i64 {
            let from = DVec3::new(-250.0, -100.0 - 40.0 * k as f64, -220.0 + 40.0 * k as f64);
            let key = ([k, 0, 0], [k, -1, 0]);
            let s = Strand::new(6, &q, &r, key, line(from, DVec3::X, 480.0));
            let g = Grown::new(6, q, r.clone(), vec![s]);
            let s = g.strand(key).unwrap();
            for i in 0..s.pts.len() {
                let off = s.centre[i] - s.pts[i];
                if s.up[i] - off.y < 2.0 * TRESTLE_FLOOR {
                    continue;
                }
                deep += 1;
                let aside = off.dot(s.lat[i]).abs();
                between += usize::from(aside < 1.0);
                assert!(
                    s.across[i] - aside <= CHASM_WALL + 1e-6,
                    "line {k}, point {i}: {} to a wall, the track {aside} from its middle",
                    s.across[i]
                );
            }
        }
        // Not for nothing: there are chasms, and places in them where the track is between
        // the walls.
        assert!(deep > 100 && between > 0, "{deep} deep, {between} between");
    }

    /// In its junction's room a line has no chasm under it: the room takes the wall from
    /// beside the rails, so the line's own floor stays where a trestle stands; past the
    /// room it has chasms as anywhere. (Seed 1 of the network, 23 December: 24 m of a line
    /// 17 to 41 m before its junction over 17 m of its own chasm, the nearest wall 8 m
    /// off across the room.)
    #[test]
    fn in_a_room_no_chasm_opens_under_a_line() {
        let h = solid(9);
        let r = region(&h);
        let q = GrowParams {
            zone_share: 1.0,
            system: 0.0,
            zone_open: 1.0,
            view_chance: 0.0,
            ..GrowParams::default()
        };
        let floor = |s: &Strand, i: usize| s.up[i] - (s.centre[i].y - s.pts[i].y);
        let (mut inside, mut chasms) = (0, 0);
        for k in 0..8i64 {
            let node = DVec3::new(
                -260.0 + 20.0 * k as f64,
                -120.0 - 50.0 * k as f64,
                30.0 * k as f64 - 100.0,
            );
            let (top, mid, left, right): (Cell, Cell, Cell, Cell) =
                ([k, 1, 0], [k, 0, 0], [k, -1, 0], [k, -1, 1]);
            let on = turtle(node, &[(300.0, 0.0)]);
            let off: Vec<DVec3> = turtle(node, &[(12.0, 0.0), (60.0, 40.0), (230.0, 0.0)])
                .into_iter()
                .map(|p| DVec3::new(p.x, p.y, 2.0 * node.z - p.z))
                .collect();
            let [way_in, _, _] = fork(node);
            let strands = [((top, mid), way_in), ((mid, left), on), ((mid, right), off)]
                .into_iter()
                .map(|(key, pts)| Strand::new(9, &q, &r, key, pts))
                .collect();
            let g = Grown::new(9, q, r.clone(), strands);
            assert!(!g.chambers.is_empty());
            for key in [(mid, left), (mid, right)] {
                let s = g.strand(key).unwrap();
                for i in 0..s.pts.len() {
                    let at = s.pts[i] + DVec3::Y * q.cut_up;
                    // How far outside the nearest piece of the room this point is.
                    let out = g
                        .chambers
                        .iter()
                        .map(|c| {
                            at.distance(c.a + (c.b - c.a) * along(at, c.a, c.b))
                                - (c.radius * (1.0 + q.rough) + 2.0)
                        })
                        .fold(f64::INFINITY, f64::min);
                    if out <= 0.0 {
                        inside += 1;
                        assert!(
                            floor(s, i) <= TRESTLE_FLOOR + 1e-9,
                            "fork {k}, {key:?}, point {i}: its floor {} m under it",
                            floor(s, i)
                        );
                    } else if out > ROOM_PAST && floor(s, i) > 2.0 * TRESTLE_FLOOR {
                        chasms += 1;
                    }
                }
            }
        }
        assert!(
            inside > 200 && chasms > 20,
            "{inside} in rooms, {chasms} over chasms past them"
        );
    }

    /// Nor does a chasm open under a track near a hollow of the first layer, which takes
    /// the wall from beside it, nor on a bend banked past what a bracket's arm reaches a
    /// wall at. (Seed 1 of the network, 23 December: 28 m of a link over 33 m of its own
    /// chasm, a hollow open on its right and the track banked 30 to 50 degrees.)
    #[test]
    fn near_a_hollow_and_on_a_banked_bend_no_chasm_opens_under_a_track() {
        let q = GrowParams {
            zone_share: 1.0,
            system: 0.0,
            zone_open: 1.0,
            view_chance: 0.0,
            ..GrowParams::default()
        };
        let floor = |s: &Strand, i: usize| s.up[i] - (s.centre[i].y - s.pts[i].y);
        // The real rock, caves everywhere.
        let h = Hollows::new(11, HollowParams::some());
        let r = region(&h);
        let (mut near, mut chasms) = (0, 0);
        for k in 0..10i64 {
            let from = DVec3::new(-400.0, -150.0 - 40.0 * k as f64, -300.0 + 60.0 * k as f64);
            let key = ([k, 0, 0], [k, -1, 0]);
            let s = Strand::new(11, &q, &r, key, line(from, DVec3::X, 780.0));
            let g = Grown::new(11, q, r.clone(), vec![s]);
            let s = g.strand(key).unwrap();
            for i in (0..s.pts.len()).filter(|&i| s.across[i] > 0.0) {
                let d = r.sd(s.pts[i] + DVec3::Y * q.cut_up).0;
                if d < HOLLOW_NEAR {
                    near += 1;
                    assert!(
                        floor(s, i) <= TRESTLE_FLOOR + 1e-9,
                        "line {k}, point {i}, {d} m from a hollow: its floor {} m under it",
                        floor(s, i)
                    );
                } else if d > HOLLOW_NEAR + 6.0 && floor(s, i) > 2.0 * TRESTLE_FLOOR {
                    chasms += 1;
                }
            }
        }
        assert!(
            near > 50 && chasms > 20,
            "{near} near hollows, {chasms} over chasms"
        );
        // Rock with no hollows: the same lines level, with chasms under them, and banked
        // 40 degrees all along, with none.
        let h = solid(6);
        let r = region(&h);
        let tilted = DVec3::new(0.0, 40.0f64.to_radians().cos(), 40.0f64.to_radians().sin());
        let mut level = 0;
        for k in 0..12i64 {
            let from = DVec3::new(-250.0, -100.0 - 40.0 * k as f64, -220.0 + 40.0 * k as f64);
            let key = ([k, 0, 0], [k, -1, 0]);
            let pts = line(from, DVec3::X, 480.0);
            let flat = Strand::new(6, &q, &r, key, pts.clone());
            let banked = Strand::new(6, &q, &r, key, pts.clone()).banked(vec![tilted; pts.len()]);
            let g = Grown::new(6, q, r.clone(), vec![flat]);
            let s = g.strand(key).unwrap();
            level += (0..s.pts.len())
                .filter(|&i| floor(s, i) > 2.0 * TRESTLE_FLOOR)
                .count();
            let g = Grown::new(6, q, r.clone(), vec![banked]);
            let s = g.strand(key).unwrap();
            for i in 0..s.pts.len() {
                assert!(
                    floor(s, i) <= TRESTLE_FLOOR + 1e-9,
                    "line {k}, point {i}, banked: its floor {} m under it",
                    floor(s, i)
                );
            }
        }
        assert!(level > 100, "{level} over chasms when level");
    }

    #[test]
    fn a_cave_tapers_along_the_track() {
        // Cavey rock by zones: openness never jumps along the track.
        let h = solid(7);
        let q = GrowParams {
            zone_share: 0.5,
            system: 0.0,
            zone_wave: 60.0,
            ..GrowParams::default()
        };
        let pts = line(DVec3::new(0.0, -300.0, 0.0), DVec3::Z, 480.0);
        let key = ([0, 0, 0], [1, 0, 0]);
        let g = Grown::new(
            7,
            q,
            region(&h),
            vec![Strand::new(7, &q, &region(&h), key, pts)],
        );
        let s = g.strand(key).unwrap();
        let fall = STEP / q.taper;
        let (mut drift, mut natural) = (0, 0);
        for w in s.open.windows(2) {
            assert!((w[0] - w[1]).abs() <= fall + 1e-9);
        }
        for m in &g.made(s) {
            if *m == Made::Drift {
                drift += 1;
            } else {
                natural += 1;
            }
        }
        assert!(drift > 0 && natural > 0, "{drift} drift, {natural} natural");
    }

    #[test]
    fn a_hollow_swells_round_a_track_that_passes_beside_it() {
        // The real rock: a place a few metres into rock beside a hollow, a level track
        // through it, and the rock between the two is gone.
        let h = Hollows::new(11, HollowParams::some());
        let r = h.region(
            DVec3::new(-500.0, -700.0, -500.0),
            DVec3::new(500.0, -100.0, 500.0),
        );
        let q = GrowParams {
            zone_share: 0.0,
            system: 0.0,
            view_chance: 0.0,
            ..GrowParams::default()
        };
        let mut rng = Rng::new(5, 5, 5);
        let mut tried = 0;
        let mut opened = 0;
        while tried < 12 {
            let p = DVec3::new(
                rng.range(-300.0, 300.0),
                rng.range(-600.0, -200.0),
                rng.range(-300.0, 300.0),
            );
            let d = r.sd(p + DVec3::Y * q.cut_up).0;
            if !(3.0..5.0).contains(&d) {
                continue;
            }
            tried += 1;
            let pts: Vec<DVec3> = (-20..=20)
                .map(|i| p + DVec3::X * (i as f64 * STEP))
                .collect();
            let key = ([0, 0, 0], [1, 0, 0]);
            let with = Grown::new(
                11,
                q,
                r.clone(),
                vec![Strand::new(11, &q, &r, key, pts.clone())],
            );
            let without = Grown::new(
                11,
                GrowParams { swell: 0.0, ..q },
                r.clone(),
                vec![Strand::new(11, &q, &r, key, pts)],
            );
            // Rock that neither the cave of the track's own nor the hollow as it was takes.
            let mut n = 0;
            for _ in 0..4000 {
                let x = p + DVec3::new(
                    rng.range(-15.0, 15.0),
                    rng.range(-2.0, 15.0),
                    rng.range(-15.0, 15.0),
                );
                let (a, b) = (with.sd(x), without.sd(x));
                assert!(a.0 <= b.0 + 1e-9, "the swell only ever takes rock");
                n += (a.0 < 0.0 && b.0 >= 0.0) as usize;
            }
            opened += (n > 40) as usize;
        }
        assert!(opened >= 9, "{opened} of {tried}");
    }

    #[test]
    fn a_track_keeps_the_ground_under_it_where_a_cave_passes_at_its_level() {
        // A drift runs 4 m beside a track that has a wide cave and lies 1.5 m lower: with
        // rock kept the drift has its ground, and that ground goes straight down (a bank,
        // not a bar with air under it); without, its floor is gone in places.
        let h = solid(12);
        let r = region(&h);
        let q = GrowParams {
            zone_share: 0.0,
            system: 0.0,
            view_chance: 0.0,
            ..GrowParams::default()
        };
        let (ka, kb) = (([0, 0, 0], [1, 0, 0]), ([5, 0, 0], [6, 0, 0]));
        let level = |from: DVec3, dir: DVec3| -> Vec<DVec3> {
            (0..=60).map(|i| from + dir * (i as f64 * STEP)).collect()
        };
        let build = |foot: f64| {
            let q = GrowParams { foot, ..q };
            let beside = Strand::new(
                12,
                &q,
                &r,
                ka,
                level(DVec3::new(-90.0, -300.0, 0.0), DVec3::X),
            );
            let mut caved = Strand::new(
                12,
                &q,
                &r,
                kb,
                level(DVec3::new(-90.0, -301.5, 4.0), DVec3::X),
            );
            caved.raw.iter_mut().for_each(|o| *o = 1.0);
            Grown::new(12, q, r.clone(), vec![beside, caved])
        };
        let (kept, bare) = (build(1.8), build(0.0));
        let s = kept.strand(ka).unwrap();
        // Where the cave takes the drift's floor when no rock is kept.
        let gone: Vec<DVec3> = s
            .pts
            .iter()
            .copied()
            .filter(|p| bare.sd(*p - DVec3::Y * 1.5).0 < 0.0)
            .collect();
        assert!(gone.len() >= 5, "{} places", gone.len());
        for p in &gone {
            assert!(kept.sd(*p + DVec3::Y * 1.3).0 < 0.0, "the cart's room");
            for under in [1.5, 3.0, 5.0, 8.0, 12.0] {
                assert!(
                    kept.sd(*p - DVec3::Y * under).0 > 0.0,
                    "rock {under} m under the rails at x {:.0}",
                    p.x
                );
            }
        }
        let holds = kept.holds(s, &kept.made(s), TRESTLE);
        assert!(
            holds.iter().all(|x| matches!(x, Hold::Cut | Hold::Ground)),
            "{holds:?}"
        );
        // On the ground all the way: its bed alone, or a ledge where the cave is beside it.
        let on_ground = |h: &Held| match h.by {
            By::Ground => true,
            By::Support(kind) => Family::of(kind) == Some(Family::Ledge),
            _ => false,
        };
        assert!(kept.held(ka).iter().all(on_ground), "{:?}", kept.held(ka));
        // The track with the cave is not held back by its own kept rock.
        let u = kept.strand(kb).unwrap();
        assert!(u.across.iter().all(|r| *r > 3.0));
    }

    #[test]
    fn a_track_that_passes_over_another_in_open_rock_is_carried_by_timber() {
        // Two tracks cross at right angles, one 6 m over the other, each with a cave of its
        // own (a flyover in open rock). Rock is no bridge (user, 2026-12-22): the one above
        // keeps none in the lower one's cave, it is in the air there and timber carries it,
        // with none of that timber in the lower track's way; the one below is on its
        // ground.
        let h = solid(21);
        let r = region(&h);
        let q = GrowParams {
            zone_share: 0.0,
            system: 0.0,
            view_chance: 0.0,
            ..GrowParams::default()
        };
        let (ka, kb) = (([0, 0, 0], [1, 0, 0]), ([5, 0, 0], [6, 0, 0]));
        let level = |from: DVec3, dir: DVec3| -> Vec<DVec3> {
            (0..=60).map(|i| from + dir * (i as f64 * STEP)).collect()
        };
        let mut over = Strand::new(
            21,
            &q,
            &r,
            ka,
            level(DVec3::new(-90.0, -300.0, 0.0), DVec3::X),
        );
        let mut under = Strand::new(
            21,
            &q,
            &r,
            kb,
            level(DVec3::new(0.0, -306.0, -90.0), DVec3::Z),
        );
        over.raw.iter_mut().for_each(|o| *o = 0.85);
        under.raw.iter_mut().for_each(|o| *o = 0.85);
        let g = Grown::new(21, q, r.clone(), vec![over, under]);
        let (so, su) = (g.strand(ka).unwrap(), g.strand(kb).unwrap());
        let (top, low) = (DVec3::new(0.0, -300.0, 0.0), DVec3::new(0.0, -306.0, 0.0));
        // Both carts' rooms are open where they cross.
        assert!(g.sd(top + DVec3::Y * q.cut_up).0 < 0.0);
        assert!(g.sd(low + DVec3::Y * q.cut_up).0 < 0.0);
        // No rock between the two where they cross: air from the upper rails down to the
        // lower cart's room.
        let rock = (0..55)
            .map(|k| top - DVec3::Y * (0.1 * k as f64 + 0.05))
            .filter(|p| g.sd(*p).0 > 0.0)
            .count();
        assert_eq!(
            rock,
            0,
            "{:.1} m of rock under the upper rails",
            0.1 * rock as f64
        );
        // What carries the upper track over the crossing: timber, and nowhere nothing.
        let held = g.held(ka);
        for h in &held {
            println!(
                "{:6.1} to {:6.1}: {:?}, {:.0} m",
                h.s0, h.s1, h.by, h.timber
            );
        }
        assert!(held.iter().all(|h| h.by != By::Nothing), "a stretch unheld");
        let over_it = held.iter().find(|h| h.s0 <= 90.0 && 90.0 < h.s1).unwrap();
        assert!(
            matches!(over_it.by, By::Support(_) | By::Span(_)),
            "{over_it:?}"
        );
        // None of its timber is in the lower cart's space: no beam comes into the box
        // over the lower rails, the cart's and the camera's.
        let beams = g.timber(ka, &held);
        assert!(!beams.is_empty());
        let upper = [(g.by_key[&ka], 0, usize::MAX)];
        for b in &beams {
            assert!(g.beam_clear(b, &upper), "{b:?}");
            for k in 0..=20 {
                let p = b.a.lerp(b.b, k as f64 / 20.0) - low;
                assert!(
                    p.x.abs() > WAY.0 || p.y < -0.1 || p.y > WAY.1,
                    "a beam at {p:.2} from the lower rails"
                );
            }
        }
        // The lower track is held all the way (by what its own cave leaves it), and its
        // cave is open under the upper track on both sides of it.
        assert!(g.held(kb).iter().all(|h| h.by != By::Nothing));
        for side in [-5.0, 5.0] {
            assert!(
                g.sd(low + DVec3::new(side, 2.0, 0.0)).0 < 0.0,
                "side {side}"
            );
        }
        assert!(su.across.iter().all(|r| *r > 3.0));
        // From under it the lower cart sees the upper track's timber, not a roof of rock.
        assert!(g.clear(low - DVec3::Z * 6.0 + DVec3::Y * 1.5, top - DVec3::Y * 0.6));
        let _ = so;
    }

    #[test]
    fn at_a_flyover_each_line_sees_the_other_on_its_way_in_whatever_the_rock() {
        // The same crossing as a node of the web: two lines in and two out, the two that
        // run over 6 m above the two that run under. It is a room, in solid rock too.
        let h = solid(22);
        let r = region(&h);
        let q = GrowParams {
            zone_share: 0.0,
            system: 0.0,
            view_chance: 0.0,
            ..GrowParams::default()
        };
        let node = [9, 0, 9];
        let level = |from: DVec3, dir: DVec3| -> Vec<DVec3> {
            (0..=30).map(|i| from + dir * (i as f64 * STEP)).collect()
        };
        let (top, low) = (DVec3::new(0.0, -300.0, 0.0), DVec3::new(0.0, -306.0, 0.0));
        let ends = [
            ([0, 0, 0], node, level(top - DVec3::X * 90.0, DVec3::X)),
            (node, [1, 0, 0], level(top, DVec3::X)),
            ([2, 0, 0], node, level(low - DVec3::Z * 90.0, DVec3::Z)),
            (node, [3, 0, 0], level(low, DVec3::Z)),
        ];
        let strands = ends
            .into_iter()
            .map(|(a, b, pts)| Strand::new(22, &q, &r, (a, b), pts))
            .collect();
        let g = Grown::new(22, q, r.clone(), strands);
        let eye = DVec3::Y * 1.5;
        // 24 m before the crossing each cart sees the other track 12 m before it crosses.
        assert!(g.clear(
            top - DVec3::X * 24.0 + eye,
            low - DVec3::Z * 12.0 + DVec3::Y * 0.5
        ));
        assert!(g.clear(
            low - DVec3::Z * 24.0 + eye,
            top - DVec3::X * 12.0 + DVec3::Y * 0.5
        ));
        // What holds the two upper lines over the room: timber where they are in the air,
        // nowhere nothing; and the two lower lines are on the room's floor.
        for key in [([0, 0, 0], node), (node, [1, 0, 0])] {
            let held = g.held(key);
            for h in &held {
                println!(
                    "{:6.1} to {:6.1}: {:?}, {:.0} m",
                    h.s0, h.s1, h.by, h.timber
                );
            }
            assert!(held.iter().all(|h| h.by != By::Nothing), "{key:?} unheld");
            assert!(
                held.iter()
                    .any(|h| matches!(h.by, By::Support(_) | By::Span(_))),
                "{key:?} is on the ground all the way"
            );
        }
        for key in [([2, 0, 0], node), (node, [3, 0, 0])] {
            assert!(
                g.held(key).iter().all(|h| h.by != By::Nothing),
                "{key:?}: {:?}",
                g.held(key)
            );
        }
        // The stretch that crosses the node is the same in the two links it is in.
        let (a, b) = (g.held(([0, 0, 0], node)), g.held((node, [1, 0, 0])));
        let len = g.strand(([0, 0, 0], node)).unwrap().length();
        let (last, first) = (a.last().unwrap(), b.first().unwrap());
        assert!(last.s1 > len && first.s0 < 0.0, "{last:?} {first:?}");
        assert_eq!(last.by, first.by);
        assert!((last.s0 - len - first.s0).abs() < 1e-9 && (last.s1 - len - first.s1).abs() < 1e-9);
    }

    #[test]
    fn a_junction_in_open_rock_is_a_room_and_a_plain_node_is_not() {
        // Three lines meet at a node, each with a narrow cave: at the node they are as
        // open as the room dial says, and a room's reach along each line they are back to
        // their own. Two lines that only pass through a node keep their own all the way.
        let h = solid(9);
        let r = region(&h);
        let q = GrowParams {
            zone_share: 0.0,
            system: 0.0,
            view_chance: 0.0,
            ..GrowParams::default()
        };
        let node = DVec3::new(0.0, -300.0, 0.0);
        let (top, left, right): (Cell, Cell, Cell) = ([0, 0, 0], [1, 0, 0], [2, 0, 0]);
        let mid: Cell = [3, 0, 0];
        let arm = |key: (Cell, Cell), from: DVec3, dir: DVec3, backwards: bool| {
            let mut pts = line(from, dir, 150.0);
            if backwards {
                pts.reverse();
            }
            let mut s = Strand::new(9, &q, &r, key, pts);
            s.raw.iter_mut().for_each(|o| *o = 0.3);
            s
        };
        let build = |arms: Vec<Strand>| Grown::new(9, q, r.clone(), arms);
        let ahead = DVec3::new(0.6, 0.0, 0.8);
        let aside = DVec3::new(-0.6, 0.0, 0.8);
        // A line in from behind (its last point the node) and two out ahead.
        let behind = node - DVec3::Z * (150.0 * 0.9945) + DVec3::Y * (150.0 * 0.1045);
        let junction = build(vec![
            arm((top, mid), behind, DVec3::Z, false),
            arm((mid, left), node, aside, false),
            arm((mid, right), node, ahead, false),
        ]);
        let reach = (q.room_reach / STEP).ceil() as usize + 1;
        for key in [(mid, left), (mid, right)] {
            let s = junction.strand(key).unwrap();
            assert!((s.open[0] - q.room).abs() < 1e-9, "{}", s.open[0]);
            assert!(
                (s.open[reach + 8] - 0.3).abs() < 1e-9,
                "{}",
                s.open[reach + 8]
            );
            assert!(s.across[0] > s.across[reach + 8]);
        }
        let s = junction.strand((top, mid)).unwrap();
        let last = s.open.len() - 1;
        assert!((s.open[last] - q.room).abs() < 1e-9);
        // The room reaches between the two lines out: 30 m on, halfway between them is air
        // and each sees the other. With that dial at nothing each keeps a cave of its own.
        let across = |g: &Grown| {
            let (a, b) = (
                g.strand((mid, left)).unwrap(),
                g.strand((mid, right)).unwrap(),
            );
            (a.pts[10] + DVec3::Y * 1.5, b.pts[10] + DVec3::Y * 1.5)
        };
        let (pa, pb) = across(&junction);
        assert!(pa.distance(pb) > 30.0, "{}", pa.distance(pb));
        assert!(junction.sd((pa + pb) * 0.5).0 < 0.0);
        assert!(junction.clear(pa, pb));
        assert!(junction.chambers.iter().all(|c| c.room));
        let each_its_own = Grown::new(
            9,
            GrowParams { between: 0.0, ..q },
            r.clone(),
            vec![
                arm((top, mid), behind, DVec3::Z, false),
                arm((mid, left), node, aside, false),
                arm((mid, right), node, ahead, false),
            ],
        );
        let (pa, pb) = across(&each_its_own);
        assert!(each_its_own.sd((pa + pb) * 0.5).0 > 0.0);
        assert!(!each_its_own.clear(pa, pb));
        assert!(each_its_own.chambers.is_empty());
        // Only two lines at the node: no room.
        let plain = build(vec![
            arm((top, mid), behind, DVec3::Z, false),
            arm((mid, right), node, ahead, false),
        ]);
        let s = plain.strand((mid, right)).unwrap();
        assert!((s.open[0] - 0.3).abs() < 1e-9, "{}", s.open[0]);
    }

    #[test]
    fn two_tracks_that_pass_near_get_a_chamber_and_see_each_other() {
        let h = solid(8);
        let q = GrowParams {
            zone_share: 0.0,
            system: 0.0,
            view_chance: 1.0,
            ..GrowParams::default()
        };
        // One along x; the other bends past it, 24 m to its side and 20 m under it where
        // they are nearest: in from above on the one hand, on down on the other.
        let a = line(DVec3::new(-120.0, -300.0, 0.0), DVec3::X, 240.0);
        let nearest = DVec3::new(0.0, -332.6, 24.0);
        let away = turtle(nearest, &[(90.0, 40.0)]);
        let b: Vec<DVec3> = away[1..]
            .iter()
            .rev()
            .map(|p| DVec3::new(-p.x, 2.0 * nearest.y - p.y, p.z))
            .chain(away.iter().copied())
            .collect();
        let (ka, kb) = (([0, 0, 0], [1, 0, 0]), ([5, 0, 0], [6, 0, 0]));
        let r = region(&h);
        let g = Grown::new(
            8,
            q,
            r.clone(),
            vec![
                Strand::new(8, &q, &r, ka, a.clone()),
                Strand::new(8, &q, &r, kb, b),
            ],
        );
        assert_eq!(g.chambers.len(), 1);
        let c = g.chambers[0];
        assert!(c.apart > 20.0 && c.apart < 40.0, "{}", c.apart);
        let (sa, sb) = (g.strand(ka).unwrap(), g.strand(kb).unwrap());
        // From some point of each the other is in sight.
        let eye = |p: DVec3| p + DVec3::Y * 1.5;
        let seen = sa
            .pts
            .iter()
            .any(|p| sb.pts.iter().any(|o| g.clear(eye(*p), eye(*o))));
        assert!(seen);
        // Both are held all the way, the upper one through the chamber: its floor slopes
        // off to the lower one no faster than a trestle follows.
        for key in [ka, kb] {
            let held = g.held(key);
            assert!(held.iter().all(|h| h.by != By::Nothing), "{held:?}");
        }
        // One that crosses 30 m right under the other gets one too, a shaft from the upper
        // down onto the lower (in the lattice every pair that passes in sight is such a
        // pair), and each sees the other.
        let under = line(DVec3::new(0.0, -330.0, -120.0), DVec3::Z, 240.0);
        let steep = Grown::new(
            8,
            q,
            r.clone(),
            vec![
                Strand::new(8, &q, &r, ka, a),
                Strand::new(8, &q, &r, kb, under),
            ],
        );
        assert_eq!(steep.chambers.len(), 1);
        let (sa, sb) = (steep.strand(ka).unwrap(), steep.strand(kb).unwrap());
        assert!(sa
            .pts
            .iter()
            .any(|p| sb.pts.iter().any(|o| steep.clear(eye(*p), eye(*o)))));
        for key in [ka, kb] {
            let held = steep.held(key);
            assert!(held.iter().all(|h| h.by != By::Nothing), "{held:?}");
        }
        // With no chance of a chamber they are two drifts and blind to each other.
        let blind = Grown::new(
            8,
            GrowParams {
                view_chance: 0.0,
                ..q
            },
            r.clone(),
            g.strands.clone(),
        );
        assert!(blind.chambers.is_empty());
        let (sa, sb) = (blind.strand(ka).unwrap(), blind.strand(kb).unwrap());
        assert!(!sa
            .pts
            .iter()
            .any(|p| sb.pts.iter().any(|o| blind.clear(eye(*p), eye(*o)))));
    }

    #[test]
    fn the_field_near_a_track_is_the_same_whatever_else_is_given() {
        // The real rock, three tracks near each other and one far off: the field near the
        // first is the same with and without the far one, and whatever the order.
        let h = Hollows::new(9, HollowParams::some());
        let q = GrowParams {
            view_chance: 1.0,
            ..GrowParams::default()
        };
        let r = h.region(
            DVec3::new(-800.0, -700.0, -800.0),
            DVec3::new(2600.0, 0.0, 800.0),
        );
        let mk = |key, from: DVec3, dir: DVec3| Strand::new(9, &q, &r, key, line(from, dir, 300.0));
        let a = mk(
            ([0, 0, 0], [1, 0, 0]),
            DVec3::new(-150.0, -300.0, 0.0),
            DVec3::X,
        );
        let b = mk(
            ([2, 0, 0], [3, 0, 0]),
            DVec3::new(0.0, -325.0, -150.0),
            DVec3::Z,
        );
        let c = mk(
            ([4, 0, 0], [5, 0, 0]),
            DVec3::new(-150.0, -290.0, 25.0),
            DVec3::X,
        );
        let far = mk(
            ([6, 0, 0], [7, 0, 0]),
            DVec3::new(2000.0, -300.0, 0.0),
            DVec3::X,
        );
        let near = Grown::new(9, q, r.clone(), vec![a.clone(), b.clone(), c.clone()]);
        let all = Grown::new(9, q, r.clone(), vec![far, c, b, a.clone()]);
        let mut rng = Rng::new(4, 4, 4);
        let mut in_air = 0;
        for _ in 0..4000 {
            let p = a.pts[rng.below(a.pts.len() as u64) as usize]
                + DVec3::new(
                    rng.range(-30.0, 30.0),
                    rng.range(-30.0, 30.0),
                    rng.range(-30.0, 30.0),
                );
            let (x, y) = (near.sd(p), all.sd(p));
            assert_eq!(x, y, "at {p:?}");
            in_air += (x.0 < 0.0) as usize;
        }
        assert!(in_air > 100);
        assert_eq!(
            near.made(near.strand(a.key).unwrap()),
            all.made(all.strand(a.key).unwrap())
        );
    }
}
