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

use glam::DVec3;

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

/// The side of a cell of the field's index, metres.
const GRID: f64 = 16.0;
/// Past a shape's own surface it is still asked this far out, so that the field has no step
/// where the mesher reads it.
const SKIN: f64 = 2.5;
/// A cave is open this far from the middle of the cart's room, a bore is not.
const ROOMY: f64 = 4.6;
/// Gradient noise is about normal with this spread (measured: `the_zone_dial_is_a_share`).
const NOISE_SPREAD: f64 = 0.26;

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
    /// Zones of cavey rock, where a track has a cave of its own with no hollow near: how
    /// far across they are and the share of the rock they take.
    pub zone_wave: f64,
    pub zone_share: f64,
    /// How open a cave in such a zone is (0 to 1).
    pub zone_open: f64,
    /// A cave's radius seen from above: a natural bore's, and the widest.
    pub bore: f64,
    pub most: f64,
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
    /// Two tracks that pass this near each other (and are not joined at a node) may get a
    /// chamber between them; the chance of it.
    pub view: f64,
    pub view_chance: f64,
    /// How rough a cave's wall is, as a share of its radius.
    pub rough: f64,
    /// How tall a cave is against its radius, least and most.
    pub tall: (f64, f64),
}

impl Default for GrowParams {
    fn default() -> Self {
        Self {
            near: 6.0,
            swell: 6.0,
            swell_reach: 22.0,
            zone_wave: 240.0,
            zone_share: 0.05,
            zone_open: 0.55,
            bore: 3.4,
            most: 11.0,
            cut: 2.4,
            cut_up: 1.3,
            foot: 1.8,
            foot_down: 2.0,
            drift_under: 0.1,
            taper: 20.0,
            view: 40.0,
            view_chance: 0.03,
            rough: 0.22,
            tall: (0.6, 1.25),
        }
    }
}

impl GrowParams {
    /// Nothing grown: every track in its cut, as before this layer.
    pub fn none() -> Self {
        Self {
            near: 0.0,
            swell: 0.0,
            zone_share: 0.0,
            view_chance: 0.0,
            ..Self::default()
        }
    }

    /// How far from a point anything of a track can change the field there: a link that
    /// comes no nearer than this to a box need not be given to [`Grown::new`] for it. (A
    /// cave's width hangs on what is open within a taper along the track, and that on the
    /// chambers of the lines joined there, a taper further.)
    pub fn far(&self) -> f64 {
        (self.most * self.tall.1.max(1.0) * (1.0 + self.rough)).max(self.swell_reach)
            + 2.0 * self.taper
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
    /// The cave at each point: its radius seen from above (0 in a drift), its middle, and
    /// how tall it is against that radius.
    pub radius: Vec<f64>,
    pub centre: Vec<DVec3>,
    pub tall: Vec<f64>,
    /// What each point is in by the strand's own cave alone; [`Grown::made`] reads it from
    /// the field as it is, other tracks' caves and the swollen hollows with it.
    pub made: Vec<Made>,
}

/// A chamber between two tracks that pass near each other.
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
    strands: (u32, u32),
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
                // Cavey rock.
                if q.zone_share > 0.0 {
                    let z = gradient_noise(zone_key, at / q.zone_wave);
                    open = open.max(q.zone_open * smooth(over - 0.03, over + 0.05, z));
                }
                open
            })
            .collect();
        let n = pts.len();
        Self {
            key,
            pts,
            open: raw.clone(),
            raw,
            radius: vec![0.0; n],
            centre: vec![DVec3::ZERO; n],
            tall: vec![1.0; n],
            made: vec![Made::Drift; n],
        }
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
        let mut at_node: HashMap<Cell, f64> = HashMap::new();
        for (s, o) in strands.iter().zip(&tapered) {
            if o.is_empty() {
                continue;
            }
            for (cell, v) in [(s.key.0, o[0]), (s.key.1, o[o.len() - 1])] {
                let e = at_node.entry(cell).or_insert(0.0);
                *e = e.max(v);
            }
        }
        for (s, o) in strands.iter().zip(&mut tapered) {
            if o.is_empty() {
                continue;
            }
            let last = o.len() - 1;
            o[0] = o[0].max(at_node[&s.key.0]);
            o[last] = o[last].max(at_node[&s.key.1]);
            Strand::spread(o, q.taper);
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
                    s.radius[i] = 0.0;
                    s.centre[i] = at;
                    s.tall[i] = 1.0;
                    s.made[i] = if hollow.0 < 0.0 {
                        Made::Hollow(hollow.1)
                    } else {
                        Made::Drift
                    };
                    continue;
                }
                let u = (o - q.drift_under) / (1.0 - q.drift_under);
                let size = 0.5 + 0.5 * gradient_noise(key(P_SIZE), p / 55.0) / 0.6;
                let big = q.bore + (q.most - q.bore) * (0.4 + 0.6 * size.clamp(0.0, 1.0));
                let r = q.bore + (big - q.bore) * smooth(0.15, 1.0, u);
                let t01 = (0.5 + 0.5 * gradient_noise(key(P_TALL), p / 70.0) / 0.6).clamp(0.0, 1.0);
                let tall = q.tall.0 + (q.tall.1 - q.tall.0) * t01;
                // The floor: mostly near the rails, now and then well under them.
                let f01 =
                    (0.5 + 0.5 * gradient_noise(key(P_FLOOR), p / 45.0) / 0.6).clamp(0.0, 1.0);
                let half = r * tall;
                let floor = (0.08 + 0.6 * f01 * f01) * half;
                // Beside: the track anywhere between the cave's walls.
                let side = gradient_noise(key(P_SIDE), p / 60.0) / 0.6;
                let room = (r - q.cut - 0.3).max(0.0);
                let right = s.right(i);
                s.radius[i] = r;
                s.tall[i] = tall;
                s.centre[i] =
                    p + DVec3::Y * (half - floor) + right * (0.75 * side.clamp(-1.0, 1.0) * room);
                s.made[i] = if hollow.0 < 0.0 {
                    Made::Hollow(hollow.1)
                } else if r < q.bore + 1.2 {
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
                    if s.radius[j] > 0.0 {
                        let r = s.radius[j] * swell + SKIN;
                        let e = DVec3::new(r, r * s.tall[j].max(1.0), r);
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

        Self {
            seed,
            params,
            region,
            strands,
            chambers,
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

    /// What the tracks' layer does at `p`. `None` where no track is near.
    fn near(&self, p: DVec3) -> Option<Near> {
        let refs = self.grid.get(&grid_of(p))?;
        let q = &self.params;
        let mut cut = f64::INFINITY;
        let mut swell: f64 = 0.0;
        let mut rough: Option<f64> = None;
        // A blob: `v` from its middle, `r` across, `tall` times that up and down.
        let mut blob = |v: DVec3, r: f64, tall: f64| -> f64 {
            let n = *rough.get_or_insert_with(|| self.rough_at(p));
            let w = DVec3::new(v.x, v.y / tall, v.z);
            (w.length() - r * (1.0 + q.rough * n)) * tall.min(1.0)
        };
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
                    let (ra, rb) = (s.radius[i], s.radius[i + 1]);
                    if ra > 0.0 || rb > 0.0 {
                        let (ca, cb) = (s.centre[i], s.centre[i + 1]);
                        let t = along(p, ca, cb);
                        let d = blob(
                            p - (ca + (cb - ca) * t),
                            ra + (rb - ra) * t,
                            s.tall[i] + (s.tall[i + 1] - s.tall[i]) * t,
                        );
                        mine.1 = mine.1.min(d);
                    }
                }
                Ref::Chamber(ci) => {
                    let c = &self.chambers[ci as usize];
                    let t = along(p, c.a, c.b);
                    let d = blob(p - (c.a + (c.b - c.a) * t), c.radius, c.tall);
                    // Held back by the rock kept under every track but its own two.
                    let foot = by[..n]
                        .iter()
                        .filter(|s| s.0 != c.strands.0 && s.0 != c.strands.1)
                        .fold(f64::INFINITY, |m, s| m.min(s.2));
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
    /// bore's width, whoever opened them); in a bore of its own; or in its cut.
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
                let roomy = ways
                    .iter()
                    .filter(|w| self.sd(at + **w * ROOMY).0 < 0.0)
                    .count();
                if roomy >= 3 {
                    Made::Cave
                } else if s.radius[i] > 0.0 {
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
        assert!(u.radius.iter().all(|r| *r > 3.0));
    }

    #[test]
    fn two_tracks_that_pass_near_get_a_chamber_and_see_each_other() {
        let h = solid(8);
        let q = GrowParams {
            zone_share: 0.0,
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
