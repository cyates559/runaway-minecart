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

use crate::choose::{BRACED_REACH, ON_GROUND, WALL_FIT};
use crate::hollows::{Kind, Region};
use crate::noise::gradient_noise;
use crate::rng::{fnv1a, hash3};
use crate::roam::{Cell, STEP};
use crate::supports::TRESTLE_MAX;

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
    /// The rock kept under every track: a bar of this radius, its middle `foot_down` under
    /// the rails. Other tracks' caves, chambers and the swell of a hollow do not take it,
    /// so a track that crosses them rides a ledge or a bridge of rock; the track's own
    /// cave and the hollows as they were are not held back by it.
    pub foot: f64,
    pub foot_down: f64,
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
    /// lowest, the wall this far inside the rails' middle line, so that the track is on a
    /// ledge half in the open and every pass sees the others across it. The track has no
    /// cave of its own there. Negative: no wells.
    pub well: f64,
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
    /// From that line to its wall, and from its middle height to its roof and floor.
    pub radius: f64,
    pub half: f64,
    /// The link that goes round it, and the points of it that do, first and last.
    pub key: (Cell, Cell),
    pub round: (usize, usize),
}

/// Where a track comes back over or under itself going the same way, having gone once
/// round: each such stretch as its first point, the point a lap after its last, and one
/// whole lap from its middle (first and last point).
fn laps(pts: &[DVec3]) -> Vec<[usize; 4]> {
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
            (i + least..(i + most).min(n - 1)).find(|&j| {
                let (b, c) = (flat(pts[j]), flat(pts[j + 1]));
                let bc = c - b;
                let t = ((a - b).dot(bc) / bc.length_squared().max(1e-9)).clamp(0.0, 1.0);
                (b + bc * t).distance(a) < 1.5
                    && bc.normalize_or_zero().dot(way) > 0.7
                    && (pts[i].y - pts[j].y).abs() > 3.0
            })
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
        let mid = (first + last) / 2;
        out.push([first, last_lap, mid, lap[mid].unwrap_or(j)]);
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
        laps(pts)
            .into_iter()
            .filter_map(|[first, end, from, to]| {
                let (a, b, radius) = Self::of(&pts[from..=to], q.well)?;
                // From over its highest pass to under its lowest.
                let (top, floor) = (pts[first].y + 4.5, pts[end].y - 1.5);
                let mid = 0.5 * (top + floor);
                Some(Well {
                    a: DVec3::new(a.x, mid, a.y),
                    b: DVec3::new(b.x, mid, b.y),
                    radius,
                    half: 0.5 * (top - floor),
                    key,
                    round: (first, end),
                })
            })
            .collect()
    }

    /// The well a track goes round over the lap `ring` (closed, seen from above), if that
    /// is a simple one: a circle, or two half turns with straights between.
    fn of(ring: &[DVec3], inset: f64) -> Option<(DVec2, DVec2, f64)> {
        let n = ring.len() as f64;
        let flat = |p: &DVec3| DVec2::new(p.x, p.z);
        let m = ring.iter().map(flat).sum::<DVec2>() / n;
        // Its long way, by the spread of its points.
        let (mut sxx, mut sxz, mut szz) = (0.0, 0.0, 0.0);
        for p in ring {
            let d = flat(p) - m;
            sxx += d.x * d.x;
            sxz += d.x * d.y;
            szz += d.y * d.y;
        }
        let turn = 0.5 * (2.0 * sxz).atan2(sxx - szz);
        let u = DVec2::new(turn.cos(), turn.sin());
        let v = u.perp();
        let reach = |w: DVec2| {
            ring.iter()
                .map(|p| (flat(p) - m).dot(w).abs())
                .fold(0.0, f64::max)
        };
        let half = (reach(u) - reach(v)).max(0.0);
        let (a, b) = (m - u * half, m + u * half);
        let from = |p: &DVec3| {
            let q = flat(p);
            let ab = b - a;
            let t = ((q - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
            (a + ab * t).distance(q)
        };
        let near = ring.iter().map(from).fold(f64::INFINITY, f64::min);
        let far = ring.iter().map(from).fold(0.0, f64::max);
        (near >= 7.0 && far <= 34.0 && far - near <= 5.0).then_some((a, b, near - inset))
    }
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
}

/// The most strands told apart at one point; any more share the last one's place.
const NEAR_MOST: usize = 16;

#[derive(Clone, Copy)]
enum Ref {
    Seg(u32, u32),
    Chamber(u32),
    Well(u32),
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
        };
        s.lat = (0..n).map(|i| s.right(i)).collect();
        s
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
}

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
        for (si, s) in strands.iter().enumerate() {
            for w in Well::round(s.key, &s.pts, q) {
                round[si].push(w.round);
                wells.push(w);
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
        if q.room > 0.0 && q.between > 0.0 {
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

        // The cave at every point.
        let key = |purpose: u64| hash3(seed, 0, purpose);
        for (s, open) in strands.iter_mut().zip(tapered) {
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
                // Beside: the track anywhere between the cave's walls; in a chasm along
                // one wall or the other, and at any height in it.
                let side = (gradient_noise(key(P_SIDE), p / 60.0) / 0.6).clamp(-1.0, 1.0);
                let room = (across - q.cut - 0.4).max(0.0);
                let chasm = if flat { 0.0 } else { wide };
                let beside = 0.75 * side + (side * 3.0).clamp(-1.0, 1.0) * 0.25 * chasm;
                let high = (2.0 * unit(P_WAVE, 110.0) - 1.0) * 0.9 * (up - q.cut - 0.6).max(0.0);
                let lift = (up - floor) * (1.0 - chasm) + (q.cut_up + high) * chasm;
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
                let mut lo = a.min(b) - DVec3::splat(reach);
                let mut hi = a.max(b) + DVec3::splat(reach);
                if q.foot > 0.0 {
                    lo.y =
                        lo.y.min(a.y.min(b.y) - q.cut_up - q.foot_down - q.foot - SKIN);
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
            let r = w.radius * (1.0 + WELL_ROUGH * q.rough) + SKIN;
            let e = DVec3::new(r, w.half + SKIN, r);
            put(w.a.min(w.b) - e, w.a.max(w.b) + e, Ref::Well(wi as u32));
        }

        Self {
            seed,
            params,
            region,
            strands,
            chambers,
            wells,
            by_key,
            grid,
        }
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
        let mut by: [(u32, f64, f64); NEAR_MOST] =
            [(u32::MAX, f64::INFINITY, f64::INFINITY); NEAR_MOST];
        let mut n = 0usize;
        let mut chambers = f64::INFINITY;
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
                    if n == 0 || (by[n - 1].0 != si && n < NEAR_MOST) {
                        by[n].0 = si;
                        n += 1;
                    }
                    let mine = &mut by[n - 1];
                    if q.foot > 0.0 {
                        let (fa, fb) = (a - down, b - down);
                        let t = along(p, fa, fb);
                        mine.2 = mine.2.min((p - (fa + (fb - fa) * t)).length() - q.foot);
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
                        mine.1 = mine.1.min(d);
                    }
                }
                Ref::Chamber(ci) => {
                    let c = &self.chambers[ci as usize];
                    let t = along(p, c.a, c.b);
                    // A blob: `radius` across, `tall` times that up and down.
                    let v = p - (c.a + (c.b - c.a) * t);
                    let nr = play.get_or_insert_with(|| self.play_at(p))[0];
                    let w = DVec3::new(v.x, v.y / c.tall, v.z);
                    let d = (w.length() - c.radius * (1.0 + q.rough * nr)) * c.tall.min(1.0);
                    // Held back by the rock kept under every track but its own two.
                    let foot = by[..n]
                        .iter()
                        .filter(|s| s.0 != c.strands.0 && s.0 != c.strands.1)
                        .fold(f64::INFINITY, |m, s| m.min(s.2));
                    chambers = chambers.min(d.max(-foot));
                }
                Ref::Well(wi) => {
                    let w = &self.wells[wi as usize];
                    let t = along(DVec3::new(p.x, w.a.y, p.z), w.a, w.b);
                    let m = w.a + (w.b - w.a) * t;
                    let nr = play.get_or_insert_with(|| self.play_at(p))[0];
                    // Upright, its roof and floor meeting its wall in a round.
                    let wall =
                        (p.x - m.x).hypot(p.z - m.z) - w.radius * (1.0 + WELL_ROUGH * q.rough * nr);
                    let ends = (p.y - m.y).abs() - w.half;
                    let r = 3.0f64.min(0.5 * w.radius);
                    let (ex, ey) = (wall + r, ends + r);
                    let d = ex.max(0.0).hypot(ey.max(0.0)) + ex.max(ey).min(0.0) - r;
                    // Held back by the rock kept under every track, its own too: the track
                    // goes round it on a ledge.
                    let foot = by[..n].iter().fold(f64::INFINITY, |m, s| m.min(s.2));
                    chambers = chambers.min(d.max(-foot));
                }
            }
        }
        // A cave is held back by the rock kept under every track but its own.
        let mut grown = chambers;
        let mut foot = f64::INFINITY;
        for (k, s) in by[..n].iter().enumerate() {
            foot = foot.min(s.2);
            let others = by[..n]
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != k)
                .fold(f64::INFINITY, |m, (_, o)| m.min(o.2));
            grown = grown.min(s.1.max(-others));
        }
        Some(Near {
            cut,
            grown,
            foot,
            swell,
        })
    }

    /// Metres to the nearest air (positive, in rock) or into it (negative), roughly, and
    /// what made that air.
    pub fn sd(&self, p: DVec3) -> (f64, Air) {
        let (d, kind) = self.region.sd(p);
        let Some(n) = self.near(p) else {
            return (d, Air::Hollow(kind));
        };
        // The hollow as it was, and swollen where no track's kept rock is.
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
}

/// A trestle's reach as built (W1).
pub const TRESTLE: f64 = TRESTLE_MAX;

#[cfg(test)]
mod tests {
    use super::*;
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
        // The rails have ground under them all the way, and the wall outside them stands.
        let (first, last) = (10, 10 + (3.5 * coil / STEP) as usize);
        for (i, p) in s.pts.iter().enumerate() {
            let floor = g.free(*p + DVec3::Y * 0.5, -DVec3::Y, 8.0).map(|d| d - 0.5);
            assert!(
                floor.is_some_and(|f| f < ON_GROUND),
                "floor {floor:?} at {i}"
            );
            if i > first && i < last {
                assert!(
                    g.sd(*p - s.right(i) * 5.0 + DVec3::Y * 1.3).0 > 0.0,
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
        // It counts as out of a drift there, and it is on the ground.
        let made = g.made(s);
        assert_eq!(made[k], Made::Cave);
        assert_eq!(g.holds(s, &made, TRESTLE)[k], Hold::Ground);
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
        for (i, p) in s.pts.iter().enumerate() {
            let floor = g.free(*p + DVec3::Y * 0.5, -DVec3::Y, 8.0).map(|d| d - 0.5);
            assert!(
                floor.is_some_and(|f| f < ON_GROUND),
                "floor {floor:?} at {i}"
            );
        }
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
    fn a_track_keeps_rock_under_it_where_another_tracks_cave_passes() {
        // A drift crosses 7 m over a track that has a wide cave: with rock kept it rides a
        // bridge of rock, without it the floor is gone.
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
            let over = Strand::new(
                12,
                &q,
                &r,
                ka,
                level(DVec3::new(-90.0, -300.0, 0.0), DVec3::X),
            );
            let mut under = Strand::new(
                12,
                &q,
                &r,
                kb,
                level(DVec3::new(0.0, -307.0, -90.0), DVec3::Z),
            );
            under.raw.iter_mut().for_each(|o| *o = 1.0);
            Grown::new(12, q, r.clone(), vec![over, under])
        };
        let (kept, bare) = (build(1.8), build(0.0));
        let mid = DVec3::new(0.0, -300.0, 0.0);
        // The cart's room is open either way, and the cave under it is there either way.
        for g in [&kept, &bare] {
            assert!(g.sd(mid + DVec3::Y * 1.3).0 < 0.0);
            assert!(
                g.sd(mid - DVec3::Y * 5.5 + DVec3::Z * 6.0).0 < 0.0,
                "the cave below"
            );
        }
        assert!(
            kept.sd(mid - DVec3::Y * 1.5).0 > 0.0,
            "rock under the rails"
        );
        assert!(
            bare.sd(mid - DVec3::Y * 1.5).0 < 0.0,
            "no rock under the rails"
        );
        let s = kept.strand(ka).unwrap();
        let holds = kept.holds(s, &kept.made(s), TRESTLE);
        assert!(
            holds.iter().all(|x| matches!(x, Hold::Cut | Hold::Ground)),
            "{holds:?}"
        );
        // The track with the cave is not held back by its own kept rock.
        let u = kept.strand(kb).unwrap();
        assert!(u.across.iter().all(|r| *r > 3.0));
    }

    #[test]
    fn a_track_that_passes_close_over_another_in_open_rock_rides_a_bridge_of_rock() {
        // Two tracks cross at right angles, one 6 m over the other, each with a cave of its
        // own (a flyover in open rock). The one above keeps rock under its rails all the
        // way over, the one below has its room clear under it, and each is in sight of the
        // other on the way in.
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
        // Under the upper rails there is rock all the way over the lower track's cave: at
        // least a metre of it at its thinnest, over the lower track's middle.
        for p in &so.pts {
            if p.x.abs() <= 12.0 {
                let floor = g.free(*p + DVec3::Y * 0.5, -DVec3::Y, 8.0).map(|d| d - 0.5);
                assert!(
                    floor.is_some_and(|f| f <= ON_GROUND),
                    "floor {floor:?} at x {:.0}",
                    p.x
                );
            }
        }
        let rock: f64 = (0..60)
            .map(|k| top - DVec3::Y * (0.1 * k as f64))
            .filter(|p| g.sd(*p).0 > 0.0)
            .count() as f64
            * 0.1;
        assert!(rock >= 1.0, "{rock:.1} m of rock under the upper rails");
        // Elsewhere its own cave may leave it on a trestle or a wall; over the crossing it
        // is on the ground.
        let made = g.made(so);
        let holds = g.holds(so, &made, TRESTLE);
        for (p, x) in so.pts.iter().zip(&holds) {
            assert!(
                p.x.abs() > 12.0 || *x == Hold::Ground,
                "{x:?} at x {:.0}",
                p.x
            );
        }
        // The lower track's cave is open under the bridge on both sides of it.
        for side in [-5.0, 5.0] {
            assert!(
                g.sd(low + DVec3::new(side, 2.0, 0.0)).0 < 0.0,
                "side {side}"
            );
        }
        assert!(su.across.iter().all(|r| *r > 3.0));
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
        // What the upper track stands on over the crossing: rock, or nothing within a
        // beam bridge's span of rock on both sides.
        let s = g.strand(([0, 0, 0], node)).unwrap();
        let made = g.made(s);
        let holds = g.holds(s, &made, TRESTLE);
        let gap = holds
            .iter()
            .rev()
            .take_while(|x| !matches!(x, Hold::Cut | Hold::Ground))
            .count() as f64
            * STEP;
        assert!(
            gap <= 13.0,
            "{gap:.0} m without ground before the crossing: {holds:?}"
        );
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
        // One along x, one along z, 30 m under it where they cross.
        let a = line(DVec3::new(-120.0, -300.0, 0.0), DVec3::X, 240.0);
        let b = line(DVec3::new(0.0, -330.0, -120.0), DVec3::Z, 240.0);
        let (ka, kb) = (([0, 0, 0], [1, 0, 0]), ([5, 0, 0], [6, 0, 0]));
        let r = region(&h);
        let g = Grown::new(
            8,
            q,
            r.clone(),
            vec![Strand::new(8, &q, &r, ka, a), Strand::new(8, &q, &r, kb, b)],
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
        // The upper one is held over the chamber: nothing asks for piers.
        for s in [sa, sb] {
            let holds = g.holds(s, &g.made(s), TRESTLE);
            assert!(!holds.contains(&Hold::Pier), "{holds:?}");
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
