//! The rock of a place (round `mine-2`): one source that answers the mesher
//! ([`crate::mesh::Field`]) and the supports ([`crate::supports::Rock`]). The hollows are dug
//! round the finished lines in lumps ([`dig`]) and made into natural rock here; every line
//! keeps its own drift through what is left, and a bed of rock where rock is close under it.
//!
//! What stands where is worked out with [`crate::maths`] and plain sums only, so the rock is
//! the same on every machine, as the lines are.

mod again;
mod bank;
mod dig;
mod far;
mod kept;
mod over;
mod pass;
mod shape;
mod sight;

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, OnceLock};

use glam::DVec3;

use again::{Answers, Before, Told};

pub use dig::{Digging, Hold, Lumps, Stretches, EVERY, LUMP};
pub use far::{
    chunk_of, drawn, drawn_by, drawn_in, small_blocks, Blocks, Drawn, Key, Painted, CHUNK,
};
use kept::{Corner, Kept};
pub use over::{Lies, Over, THICK};
pub use pass::{Passage, FLAT, SETS};
use pass::{Piece, Roof};
pub use sight::{look, Cost, Grid, Seen, Sights, Thing};

use super::in_way::What;
use super::lines::{Dug, End};
use super::places::{grade_at, Id, Places};
use crate::choose::{self, By, Held};
use crate::density::{
    level_basis, DensityField, DensityParams, BED_CLEAR_TOP, BED_PLANE_HALF_WIDTH,
    ENVELOPE_HALF_WIDTH, TIMBER_BANK_DEG, TIMBER_FLOOR_DROP, TIMBER_GRADE_DEG,
};
use crate::hands::by_parts;
use crate::maths::{cos, floor3, round3, sin, tan};
use crate::mesh::{BlockClass, Field};
use crate::noise::{fbm, gradient_noise};
use crate::rng::mix64;
use crate::supports::{Built, Holding, Rock as Around};
use crate::timber::Beam;
use crate::track::{
    eval_samples_alike, first_lift_off, simulate_flight_path, Frame, Sample, SpeedModel, Turtle,
};

/// A line's rails, read every quarter of a metre.
#[derive(Clone, Debug)]
pub struct Way {
    /// (Shared: places are put together again and again while a ride is on.)
    pub samples: Arc<Vec<Sample>>,
    pub from: End,
    pub to: End,
    /// Where it has no rails, metres along it.
    pub gaps: Vec<(f64, f64)>,
    /// How high over the rails a cart flies: metres along the line, height.
    pub flown: Vec<(f64, f64)>,
    /// Where a closed lane's buffer stops stand on it, metres along it.
    pub stops: Vec<f64>,
    /// What lies in the way on it: what of [`super::Dug::in_way`] is fair in this rock
    /// ([`super::in_way::fair`]). Nothing of the rock hangs on it.
    pub in_way: Vec<What>,
    /// Whether each piece rides on timber (else on gravel), by where it ends.
    timbered: Vec<(f64, bool)>,
}

impl Way {
    fn of(line: &super::lines::Line) -> Self {
        let mut out = Self {
            samples: Arc::default(),
            from: line.from,
            to: line.to,
            gaps: Vec::new(),
            flown: Vec::new(),
            stops: Vec::new(),
            in_way: Vec::new(),
            timbered: Vec::new(),
        };
        let mut at = line.start;
        let mut all = Vec::new();
        for p in &line.pieces {
            let (samples, end) = Turtle::integrate(at, p);
            let gap = p.gap_span().map(|(a, b)| (at.s + a, at.s + b));
            if p.is_airtime() {
                out.fly(&samples, gap.map(|g| g.0));
            }
            out.gaps.extend(gap);
            // `density::segment_timbered`, without the system's own arcs.
            let (steep, leans) = (
                sin((TIMBER_GRADE_DEG + 0.01).to_radians()),
                tan((TIMBER_BANK_DEG + 0.01).to_radians()),
            );
            let steep = samples.iter().any(|s| {
                let (right, up) = level_basis(s.frame.tangent);
                let (over, tall) = (s.frame.up.dot(right).abs(), s.frame.up.dot(up));
                s.frame.tangent.y.abs() > steep || over > leans * tall
            });
            out.timbered.push((end.s, steep));
            let skip = usize::from(!all.is_empty());
            all.extend(samples.into_iter().skip(skip));
            at = end;
        }
        out.samples = Arc::new(all);
        out
    }
    /// The flight over a hump or a jump, at the usual speed of its depth.
    fn fly(&mut self, samples: &[Sample], lip: Option<f64>) {
        let m = SpeedModel::default();
        let g = grade_at(-samples[0].frame.pos.y).to_radians();
        let v = ((m.gravity * sin(g) - m.c_rr * m.gravity * cos(g)) / m.c_drag).sqrt();
        let lip = lip.map(|a| samples.partition_point(|s| s.s < a));
        let from = first_lift_off(&m, samples, |_| v).into_iter().chain(lip);
        if let Some((_, path)) =
            (from.min()).and_then(|i| simulate_flight_path(m.gravity, samples, i, v))
        {
            self.flown.extend(path);
        }
    }
    pub fn len(&self) -> f64 {
        self.samples.last().map_or(0.0, |s| s.s)
    }
    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }
    pub fn at(&self, s: f64) -> Frame {
        // (A line is several pieces, each with a shorter last step: the two samples are looked
        // up, not counted off.)
        let i = self.samples.partition_point(|x| x.s <= s);
        let i = i.clamp(1, self.samples.len() - 1);
        eval_samples_alike(&self.samples[i - 1..=i], s)
    }
    /// The line from `a` to `b` in even steps, `by` added to its metres: what the game draws
    /// track from.
    pub fn even(&self, a: f64, b: f64, by: f64) -> Vec<Sample> {
        let n = ((b - a) / crate::SAMPLE_SPACING - 1e-6).floor().max(0.0) as usize;
        let steps = (0..=n).map(|i| a + i as f64 * crate::SAMPLE_SPACING);
        (steps.chain([b]))
            .map(|s| Sample {
                s: s + by,
                frame: self.at(s),
            })
            .collect()
    }
    fn lift(&self, s: f64) -> f64 {
        let near = self.flown.iter().filter(|f| (f.0 - s).abs() < 0.6);
        near.map(|f| f.1).fold(0.0, f64::max)
    }
    pub fn timbered(&self, s: f64) -> bool {
        let i = self.timbered.partition_point(|t| t.0 < s);
        self.timbered.get(i).is_some_and(|t| t.1)
    }
    pub fn is_bare(&self, s: f64) -> bool {
        self.gaps.iter().any(|g| s > g.0 && s < g.1)
    }
}

/// How the rock of the hollows looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The big shapes: how far they push the wall in and out, metres, and how wide they are.
    pub big: (f64, f64),
    /// The small ones.
    pub small: (f64, f64),
    /// Ledges: how far each layer of rock steps in or out of the one under it, metres, and how
    /// high a layer is.
    pub layers: (f64, f64),
    /// Blocks: the wall breaks along flat faces, each block out or in by so much, metres,
    /// and so wide.
    pub blocks: (f64, f64),
}

impl Look {
    /// Smooth and lumpy, as the halls of today's game.
    pub const LUMPY: Self = Self {
        big: (2.0, 24.0),
        small: (0.35, 6.0),
        layers: (0.0, 5.0),
        blocks: (0.0, 7.0),
    };
    /// Level layers, each standing out or back from the next: ledges all the way up.
    pub const LAYERED: Self = Self {
        big: (1.2, 24.0),
        small: (0.25, 6.0),
        layers: (1.6, 4.5),
        blocks: (0.0, 7.0),
    };
    /// Broken along flat faces, sharp edges, as if blasted out.
    pub const BROKEN: Self = Self {
        big: (0.8, 24.0),
        small: (0.0, 6.0),
        layers: (0.0, 5.0),
        blocks: (2.4, 8.0),
    };
    pub const ALL: [Self; 3] = [Self::LUMPY, Self::LAYERED, Self::BROKEN];

    /// The kind of rock a place lies in: stretches of the mine, several places on end, share
    /// one (user, 2026-12-24). Every place goes with the nearest of the spots strewn through
    /// the mine, one to every [`STRETCH`] places each way, and the spot has drawn the kind.
    pub fn of(seed: u64, id: Id) -> Self {
        let mix = |c: [i64; 3], salt: u64| {
            c.iter().fold(mix64(seed ^ salt), |h, &v| {
                mix64(h ^ (v as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
            })
        };
        let p = [id.0, id.1, id.2];
        let home = p.map(|v| v.div_euclid(STRETCH));
        let mut near = (i64::MAX, 0);
        for k in 0..27 {
            let c = [
                home[0] + k % 3 - 1,
                home[1] + k / 3 % 3 - 1,
                home[2] + k / 9 - 1,
            ];
            // In sixteenths of a place, so that nothing hangs on a last digit.
            let h = mix(c, 0x57E7);
            let far: i64 = (0..3)
                .map(|i| {
                    let off = (h >> (16 * i)) as i64 & 0xFFFF;
                    let v = 16 * (c[i] * STRETCH - p[i]) + off % (16 * STRETCH);
                    v * v
                })
                .sum();
            near = near.min((far, mix(c, 0x10C4) % 3));
        }
        Self::ALL[near.1 as usize]
    }
}

/// How far apart the spots lie that give the rock round them its kind, in places.
const STRETCH: i64 = 5;

impl Default for Look {
    /// The halls of today's game (`DensityParams::cavern_noise`, `wall_noise`), its big
    /// shapes held down until it is known what the supports can take.
    fn default() -> Self {
        Self::LUMPY
    }
}

/// The share of the picture from the cart that is far off where a place looks big.
pub const LOOKS_BIG: f64 = 0.26;
/// The side of a cell of the rock's grid as it is drawn, metres (`DensityParams::cell_size`).
pub const CELL: f64 = 0.8;
/// The drift: its circle's radius and how high its middle is, its floor under the rails
/// (`DensityParams`): under gravel the plane its shoulders end in, under timber lower, for the
/// cribs.
const DRIFT: (f64, f64) = (3.25, 0.8);
const FLOOR: f64 = -BED_CLEAR_TOP;
/// Timber on rock put up for it: that much lower than gravel, so that the rock as it is drawn
/// stays out of the ties.
const PIER_DROP: f64 = 0.08;
/// The rock keeps this far clear of the track: to the side in a hollow, below where it lies on
/// none, and above. As it is drawn the lowest rock then hangs 3.5 m over the rails, a little
/// higher than a set's cap; at 2.6 in a drift, another line's bed reached down into the way, and
/// at 3.9 one hung 3.3 m over a track that leans.
const CLEAR: (f64, f64, f64) = (3.0, 1.5, 4.2);
/// Half a bed's top, and how much further out it stands a metre down: rock put up from the
/// ground close under a track.
const BED: (f64, f64) = (2.6, 0.45);
/// How deep a bed goes to find its ground.
const BED_DEEP: f64 = 7.0;
/// Rock that stands by itself is this wide at least, metres: two lumps, less what the
/// roughness takes.
const STOUT: f64 = 6.4;
/// In `known`: rock that was taken away ([`Rock::trim`]).
const GONE: u8 = 4;
/// A sheet of rock that hangs in the open beside a passage: so many corners of the grid thick
/// at most, and so many tall at least.
const CURTAIN: usize = 2;
const CURTAIN_TALL: usize = 3;
/// Beside a passage: so far from its rails at most, seen from above, and so high over them.
const CURTAIN_BESIDE: (f64, f64) = (4.5, 5.0);
/// So far down under the bed of a track over the passage it stays, metres.
const CURTAIN_BED: f64 = 4.0;
/// The most that a face by a passage is darkened by the rock before it: two of the seven spots
/// that are asked.
const DARKEST: f64 = 2.0 / 7.0;
/// The hollows' grid, metres.
const FINE: f64 = 2.0;
/// Corners of the drawn grid along a lump.
const ALONG: usize = (LUMP / CELL + 0.5) as usize;

/// What all the corners of the drawn grid in a lump are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plain {
    Rock,
    Air,
    Mixed,
}

/// A spot of a line as the rock reads it, every half metre.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pill {
    line: u32,
    s: f64,
    pos: DVec3,
    tangent: DVec3,
    right: DVec3,
    up: DVec3,
    /// The rails' own right and up.
    tilt: (DVec3, DVec3),
    lift: f64,
    floor: f64,
    /// On ground: a bed under it, and how deep that goes to find its ground.
    bed: bool,
    deep: f64,
    /// How far out to its left and right the bed stands, metres: as far as there is rock under
    /// it ([`Rock::bears`]).
    sides: [f64; 2],
    /// How high over the rails it may be open: another line's ground lies over that.
    under: f64,
    /// How far it is out of the solid rock, 0 to 1: the room it keeps.
    open: f64,
    /// What is made of the rock over it, and whether a passage begins or ends close by.
    roof: Roof,
    mouth: bool,
    /// The passage it is in.
    piece: Piece,
    /// Near the mouth of one, 0 to 1: the open rock is uneven there.
    beside: f64,
    /// Whether a passage has a wall there, to the left and to the right.
    walls: [bool; 2],
}

/// How a spot lies to a pill.
struct About {
    /// How far past the end of it, along the line; to its right; over its rails.
    z: f64,
    x: f64,
    y: f64,
    /// Beside the rails the floor is a plane ([`Field::exact_cut`]).
    plane: bool,
    /// How far from the room that is kept clear.
    room: f64,
    /// How far inside the bed's sides.
    bed: f64,
    /// How far under the floor, which is the bed's top.
    down: f64,
}

impl About {
    fn drift(&self, round: f64, rough: f64) -> f64 {
        let uneven = if self.plane { 0.0 } else { 0.2 * rough };
        (round + rough).max(self.down + uneven)
    }
}

/// More than the roughness of a drift or a bed ever is ([`Rock::rough`], [`Rock::crumble`]): a
/// corner's part in the noise is its slope, √2, times how far off it is, √3 at the most.
const MOST_ROUGH: f64 = 0.35 * 2.5;
const MOST_CRUMBLE: f64 = 0.25 * 2.5;

/// How far along the line from its ends a pill reaches, metres.
const ALONG_IT: f64 = 1.5;

impl Pill {
    fn about(&self, p: DVec3) -> Option<About> {
        let v = p - self.pos;
        let z = (v.dot(self.tangent).abs() - PILL * 0.55).max(0.0);
        if z > ALONG_IT {
            return None;
        }
        let (x, y) = (v.dot(self.right), v.dot(self.up));
        let below = if self.bed {
            -self.floor - 0.05
        } else {
            CLEAR.1
        };
        let wide = ENVELOPE_HALF_WIDTH + 0.5 + (CLEAR.0 - ENVELOPE_HALF_WIDTH - 0.5) * self.open;
        let room = (x.abs() - wide)
            .max(y - CLEAR.2 - self.lift)
            .max(-below - y);
        // The cart and the ties lean with the rails. Under them it is open no wider than
        // the ties and no deeper than the floor: in a steep bend the ground went from under
        // their low ends (too deep for the supports, 2 m at a time), and on level track a
        // groove was cut under the gravel.
        let (tx, ty) = (v.dot(self.tilt.0), v.dot(self.tilt.1));
        let deep = -self.floor - 0.05;
        let half = 1.6 + 0.55 * (ty / deep).clamp(-1.0, 0.0);
        let lean = (tx.abs() - half).max(ty - 2.2).max(-deep - ty);
        // (A passage is wide enough for the cart by its own shape: only the ties' room.)
        let own = if self.in_passage() {
            lean.max(y - 0.3)
        } else {
            room.min(lean)
        };
        let down = self.floor - y;
        let bed = if self.bed {
            let wide = (BED.0 + BED.1 * down.max(0.0)).min(self.sides[(x > 0.0) as usize]);
            let side = wide - x.abs();
            side.min(self.deep - down) - z
        } else {
            f64::NEG_INFINITY
        };
        Some(About {
            z,
            x,
            y,
            plane: self.bed && x.abs() < BED_PLANE_HALF_WIDTH,
            room: own.max(z),
            bed,
            down,
        })
    }

    /// Whether it has a say in what is rock within `round` metres of a spot. (Beyond that a
    /// spot is out of the room kept clear, out of the bed and its crumbs, and out of the drift
    /// at its roughest: 1.27 times as far from its middle as the arch of [`pass::raised`].)
    fn reaches(&self, p: DVec3, round: f64) -> bool {
        // (A hair more, for the last digits.)
        let (v, round) = (p - self.pos, round + 1e-6);
        v.dot(self.tangent).abs() <= PILL * 0.55 + ALONG_IT + round
            && v.dot(self.right).abs() <= 6.5 + self.lift + round
            && v.dot(self.up).abs() <= 9.0 + 1.5 * self.lift + round
    }

    /// How far a spot is from the drift round the line, its floor and its roughness aside.
    /// `uneven`: [`Rock::uneven_beside`] there.
    fn drift(&self, o: &About, uneven: impl FnOnce() -> f64) -> f64 {
        if self.in_passage() || (self.mouth && o.z > 0.25) {
            f64::INFINITY
        } else {
            // (It leaves the ground of a line that runs over it.)
            let round = pass::raised(o.x, o.y, o.z, self.lift, self.roof);
            // (Its walls, not its roof: or thin rock was left over it.)
            let more = if self.beside > 0.0 && o.y < 5.0 {
                uneven() * self.beside * (0.5 * (5.0 - o.y)).min(1.0)
            } else {
                0.0
            };
            (round - more).max(o.y - self.under)
        }
    }
}

const PILL: f64 = 0.5;
const BIN: f64 = 8.0;
const BY_TIMBER: f64 = 5.0;

pub struct Rock {
    pub seed: u64,
    pub ways: Vec<Way>,
    pub lumps: Lumps,
    pub look: Look,
    /// What holds every line, from start to end, by the game's own supports.
    pub held: Vec<Vec<Held>>,
    /// 1 rock, 0 open, over cells of [`FINE`] metres.
    fine: Vec<f32>,
    n: [usize; 3],
    pills: Vec<Pill>,
    /// Where they are, the same in every round.
    lie: Arc<Lie>,
    /// The drawn grid's corners once asked: 0 not yet, 1 rock, 2 air.
    known: Vec<AtomicU8>,
    /// The same once the rock is dug: `known` is let go then.
    kept: Kept,
    m: [usize; 3],
    /// The drawn grid's first corner, in cells.
    low: [i64; 3],
    /// Whether the hollows leave rock there ([`Rock::hollow_leaves`]), in the same numbers;
    /// empty once the rock is done.
    left: Vec<AtomicU8>,
    /// The same as `known` lump by lump, and whether there is no hollow near the box's top and bottom.
    plain: Vec<Plain>,
    /// Air, and so are the next lumps on its upper sides: no cell of it has a corner in rock.
    airy: Vec<bool>,
    sealed: bool,
    /// The first pill of each line.
    first: Vec<usize>,
    /// The corners of all there is to draw, once asked.
    corners: OnceLock<(DVec3, DVec3)>,
    /// Rock over a track thinner than this goes ([`Rock::trim`]), metres.
    trimmed: f64,
    /// Whether the passages are rough ([`Digging::rough`]): once they are found.
    rough: bool,
    /// The passages of each line through the rock, in order.
    pub passages: Vec<Vec<Passage>>,
    /// The pills of passages alone, as `bins`.
    in_passages: HashMap<[i32; 3], Vec<u32>>,
    /// How far the drawn grid's corners are from a passage's surface, lump by lump once asked;
    /// NaN away from them.
    far: Vec<OnceLock<Box<[f32]>>>,
    /// Today's rock, for its colours alone.
    paint: DensityField,
}

/// Where the pills of all lines are.
#[derive(Default)]
struct Lie {
    /// To go through many of them quickly.
    spots: Vec<DVec3>,
    bins: HashMap<[i32; 3], Vec<u32>>,
    /// Those within [`BY_TIMBER`] metres of a lump-sized bin: for a timber in their way.
    by_timber: HashMap<[i32; 3], Vec<u32>>,
}

impl Lie {
    fn of(pills: &[Pill]) -> Self {
        fn put(
            bins: &mut HashMap<[i32; 3], Vec<u32>>,
            i: usize,
            [x, y, z]: [std::ops::RangeInclusive<i32>; 3],
        ) {
            for x in x {
                for y in y.clone() {
                    for z in z.clone() {
                        bins.entry([x, y, z]).or_default().push(i as u32);
                    }
                }
            }
        }
        let to = |lo: [i32; 3], hi: [i32; 3]| [0, 1, 2].map(|a| lo[a]..=hi[a]);
        let mut lie = Self::default();
        for (i, p) in pills.iter().enumerate() {
            lie.spots.push(p.pos);
            let near = to(timber_bin(p.pos - BY_TIMBER), timber_bin(p.pos + BY_TIMBER));
            put(&mut lie.by_timber, i, near);
            let (side, down, up) = pass::reach(p.lift);
            let lo = bin(p.pos - DVec3::new(side, down, side));
            let hi = bin(p.pos + DVec3::new(side, up, side));
            put(&mut lie.bins, i, to(lo, hi));
        }
        lie
    }
}

/// What is joined to the edge of the box ([`Rock::settle`]): a lump that is all rock, or a corner.
#[derive(Clone, Copy)]
enum Joined {
    Lump(usize),
    Corner(usize),
}
/// So many of them are one thread's share.
const SHARE: usize = 256;

/// Numbers for the columns of the drawn grid, any number of them for each.
struct ByColumn<T> {
    /// Where those of each column begin, and where the last ones end.
    first: Vec<u32>,
    all: Vec<T>,
}

impl<T: Copy + Default> ByColumn<T> {
    fn of(columns: usize, put: &[(usize, T)]) -> Self {
        let mut first = vec![0u32; columns + 1];
        put.iter().for_each(|(c, _)| first[c + 1] += 1);
        (0..columns).for_each(|c| first[c + 1] += first[c]);
        let (mut next, mut all) = (first.clone(), vec![T::default(); put.len()]);
        for (c, v) in put {
            all[next[*c] as usize] = *v;
            next[*c] += 1;
        }
        Self { first, all }
    }
    fn at(&self, c: usize) -> &[T] {
        &self.all[self.first[c] as usize..self.first[c + 1] as usize]
    }
}

/// One level of the drawn grid, a bit for every corner that is rock, row by row along x. There is
/// a margin of rock at both ends of a row, and rows past the first and the last are all rock:
/// what meets the edge of the box goes on behind it.
struct Layer {
    bits: Vec<u64>,
    size: [usize; 2],
    margin: usize,
    /// Words in a row.
    long: usize,
}

impl Layer {
    fn of([nx, nz]: [usize; 2], margin: usize, rock: impl Fn(usize) -> bool) -> Self {
        let long = (nx + 2 * margin).div_ceil(64);
        let mut bits = vec![u64::MAX; nz * long];
        for (z, row) in bits.chunks_mut(long).enumerate() {
            for x in (0..nx).filter(|x| !rock(z * nx + x)) {
                row[(x + margin) / 64] &= !(1 << ((x + margin) % 64));
            }
        }
        Self {
            bits,
            size: [nx, nz],
            margin,
            long,
        }
    }

    fn open(&mut self, c: usize) {
        let [nx, _] = self.size;
        let x = c % nx + self.margin;
        self.bits[c / nx * self.long + x / 64] &= !(1 << (x % 64));
    }

    /// The corners whose run of rock along x is at least `n` long.
    fn along_x(&self, n: usize) -> Vec<u64> {
        let mut out = self.bits.clone();
        for row in out.chunks_mut(self.long) {
            // Those that `n` begin at, then all of those `n`.
            for _ in 1..n {
                for k in 0..row.len() {
                    let next = row.get(k + 1).map_or(1, |w| w & 1);
                    row[k] &= row[k] >> 1 | next << 63;
                }
            }
            for _ in 1..n {
                for k in (0..row.len()).rev() {
                    let before = if k > 0 { row[k - 1] >> 63 } else { 1 };
                    row[k] |= row[k] << 1 | before;
                }
            }
        }
        out
    }

    /// The same along z.
    fn along_z(&self, n: usize) -> Vec<u64> {
        let (long, nz) = (self.long, self.size[1]);
        // `begin[z + n - 1]`: whether rows `z` up to `z + n` are all rock.
        let row = |z: usize, k: usize| self.bits.get(z * long + k).copied();
        let mut begin = vec![u64::MAX; (nz + n - 1) * long];
        for (i, w) in begin.iter_mut().enumerate() {
            let (z, k) = (i / long, i % long);
            for z in (z + 1).saturating_sub(n)..=z {
                *w &= row(z, k).unwrap_or(u64::MAX);
            }
        }
        let any = |i: usize| (0..n).fold(0, |all, j| all | begin[i + j * long]);
        (0..nz * long).map(any).collect()
    }

    /// The corners in rock that is less than `stout` long both ways, or less than `fin` one way.
    fn thin(&self, stout: usize, fin: usize) -> Vec<usize> {
        let (long, [nx, _]) = (self.long, self.size);
        let of = |n: usize| (self.along_x(n), self.along_z(n));
        let ((ax, az), (bx, bz)) = (of(stout), of(fin));
        let mut out = Vec::new();
        for (i, &rock) in self.bits.iter().enumerate() {
            let mut thin = rock & !((ax[i] | az[i]) & bx[i] & bz[i]);
            while thin != 0 {
                let x = i % long * 64 + thin.trailing_zeros() as usize;
                thin &= thin - 1;
                if (self.margin..self.margin + nx).contains(&x) {
                    out.push(i / long * nx + x - self.margin);
                }
            }
        }
        out
    }
}

/// The corners of a lump in a drawn grid of `m`.
fn corners_of([nx, _, nz]: [usize; 3], lump: usize) -> impl Iterator<Item = usize> {
    let (x, y, z) = dig::at(lump);
    let first = ((y * nz + z) * nx + x) * ALONG;
    (0..ALONG * ALONG * ALONG).map(move |k| {
        let (a, b, c) = (k % ALONG, k / (ALONG * ALONG), k / ALONG % ALONG);
        first + (b * nz + c) * nx + a
    })
}

fn timber_bin(p: DVec3) -> [i32; 3] {
    let q = floor3(p / LUMP);
    [q.x as i32, q.y as i32, q.z as i32]
}

fn bin(p: DVec3) -> [i32; 3] {
    let q = floor3(p / BIN);
    [q.x as i32, q.y as i32, q.z as i32]
}

impl Rock {
    /// What it holds in memory, by its parts, in bytes.
    pub fn weighs(&self) -> Vec<(&'static str, usize)> {
        fn of<T>(v: &[T]) -> usize {
            std::mem::size_of_val(v)
        }
        let bins = |b: &HashMap<[i32; 3], Vec<u32>>| {
            b.values().map(|v| of(v) + 40).sum::<usize>() + 40 * (b.capacity() - b.len())
        };
        let far = self.far.iter().filter_map(OnceLock::get);
        vec![
            ("samples", self.ways.iter().map(|w| of(&w.samples)).sum()),
            ("held", self.held.iter().map(|h| of(h)).sum()),
            ("fine", of(&self.fine)),
            ("pills", of(&self.pills) + of(&self.lie.spots)),
            (
                "bins",
                bins(&self.lie.bins) + bins(&self.in_passages) + bins(&self.lie.by_timber),
            ),
            ("known", of(&self.known) + self.kept.weighs()),
            ("left", of(&self.left)),
            ("far", of(&self.far) + far.map(|f| of(f)).sum::<usize>()),
            (
                "passages",
                self.passages.iter().map(|p| of(p)).sum::<usize>(),
            ),
        ]
    }

    pub fn new(places: &Places, dug: &Dug, digging: &Digging, look: Look) -> Self {
        let mut ways: Vec<Way> = dug.lines.iter().map(Way::of).collect();
        for &(line, at) in &dug.stops {
            ways[line].stops.push(at);
        }
        let mut kept: Vec<Stretches> = vec![Vec::new(); ways.len()];
        let mut piers = kept.clone();
        let mut best: Option<(f64, Self)> = None;
        let order = dig::Order::of(places, dug, &ways, digging);
        // Dug as if every track could be held; then the supports are asked, the ground is
        // left where they find nothing, and a pier of rock where that was not enough, and the
        // place is dug again.
        let mut before = None;
        let mut told = Told::default();
        for _ in 1..=digging.rounds {
            let lumps = dig::dig(places, dug, &ways, &order, (&kept, &piers), digging);
            let ways = ways.clone();
            let (mut rock, this) = Self::of(places.seed, ways, lumps, look, digging, before);
            before = Some(this);
            rock.held = told.held(&rock);
            let mut nothing = 0.0;
            let banks = digging.bank >= 0.0;
            for (n, ((kept, piers), held)) in
                (kept.iter_mut().zip(&mut piers).zip(&rock.held)).enumerate()
            {
                if banks {
                    // (Each metre once a round: how often it was found is what counts.)
                    let mut last: Option<(f64, f64)> = None;
                    // (Not a jump's gap.)
                    let gap = |h: &Held| rock.ways[n].is_bare(0.5 * (h.s0 + h.s1));
                    let hold = |h: &&Held| h.by == By::Nothing && !(digging.feet && gap(h));
                    for h in held.iter().filter(hold) {
                        nothing += h.s1 - h.s0;
                        let (a, b) = (h.s0 - 4.0, h.s1 + 4.0);
                        last = match last {
                            Some((from, to)) if a <= to => Some((from, b)),
                            was => {
                                kept.extend(was);
                                Some((a, b))
                            }
                        };
                    }
                    kept.extend(last);
                    continue;
                }
                for h in held.iter().filter(|h| h.by == By::Nothing) {
                    nothing += h.s1 - h.s0;
                    if kept.iter().any(|k| k.0 < h.s1 && k.1 > h.s0) {
                        piers.push((h.s0 - 4.0, h.s1 + 4.0));
                    }
                    kept.push((h.s0 - 4.0, h.s1 + 4.0));
                }
            }
            // (A round that gains nothing is no reason to stop: it is often a later one, with the
            // rock nearer, that helps. Until round `track-rules` it stopped at the third.)
            if best.as_ref().is_none_or(|b| nothing < b.0) {
                best = Some((nothing, rock));
            }
            if nothing == 0.0 {
                break;
            }
        }
        let mut rock = best.expect("at least one round").1;
        rock.kept = Kept::of(rock.m, &std::mem::take(&mut rock.known));
        for (line, what) in super::in_way::fair(dug, &rock) {
            rock.ways[line].in_way.push(what);
        }
        rock
    }

    /// A corner of the drawn grid, so many along each side of it.
    fn known_at(&self, [x, y, z]: [usize; 3]) -> Corner<'_> {
        if self.kept.is_empty() {
            (&self.known[(y * self.m[2] + z) * self.m[0] + x]).into()
        } else {
            self.kept.at([x, y, z])
        }
    }

    /// The rock that is left when the lumps are dug. `before`: the round before,
    /// of the same lines in the same look.
    fn of(
        seed: u64,
        ways: Vec<Way>,
        lumps: Lumps,
        look: Look,
        digging: &Digging,
        before: Option<Before>,
    ) -> (Self, Before) {
        let half = (LUMP / FINE) as usize;
        let n = [dig::NX * half, dig::NY * half, dig::NX * half];
        let mut fine = vec![0.0f32; n[0] * n[1] * n[2]];
        let layer = n[0] * n[2];
        by_parts(&mut fine, layer, |y, part| {
            for (i, v) in part.iter_mut().enumerate() {
                let (x, z) = (i % n[0], i / n[0]);
                let j = (y / half * dig::NX + z / half) * dig::NX + x / half;
                *v = if lumps.hollow(j) { 0.0 } else { 1.0 };
            }
        });
        for _ in 0..2 {
            for (step, len) in [(1, n[0]), (n[0], n[2]), (n[0] * n[2], n[1])] {
                let was = fine.clone();
                by_parts(&mut fine, layer, |y, part| {
                    for (k, v) in part.iter_mut().enumerate() {
                        let i = y * layer + k;
                        let c = (i / step) % len;
                        let a = if c > 0 { was[i - step] } else { was[i] };
                        let b = if c + 1 < len { was[i + step] } else { was[i] };
                        *v = 0.25 * a + 0.5 * was[i] + 0.25 * b;
                    }
                });
            }
        }
        let m = [dig::NX * ALONG, dig::NY * ALONG, dig::NX * ALONG];
        let (left, [first, second], lie) = match before {
            Some(b) => {
                let left = Self::still_left((&b.fine, b.left), lumps.o, &fine, n, m);
                (left, b.asked.map(Some), b.lie)
            }
            None => {
                let left = (0..m[0] * m[1] * m[2]).map(|_| AtomicU8::new(0));
                (left.collect(), [None, None], Arc::default())
            }
        };
        let low = (lumps.o / CELL).floor().as_i64vec3().to_array();
        let mut out = Self {
            seed,
            ways,
            lumps,
            look,
            held: Vec::new(),
            fine,
            n,
            pills: Vec::new(),
            lie,
            known: (0..m[0] * m[1] * m[2]).map(|_| AtomicU8::new(0)).collect(),
            kept: Kept::default(),
            m,
            low,
            left,
            plain: Vec::new(),
            airy: Vec::new(),
            sealed: false,
            first: Vec::new(),
            corners: OnceLock::new(),
            trimmed: digging.trim,
            rough: false,
            passages: Vec::new(),
            in_passages: HashMap::new(),
            far: Vec::new(),
            paint: DensityField::empty(seed, DensityParams::default()),
        };
        out.lay();
        // The thin rock goes first, or it would be found to be a passage's.
        let (mut plain, first) = out.ask(first.as_ref());
        out.trim(&mut plain);
        out.settle(plain);
        by_parts(&mut out.known, m[0] * m[2], |_, part| {
            for k in part.iter_mut().map(|k| k.get_mut()) {
                *k = if *k == 2 { GONE } else { *k };
            }
        });
        out.find_passages(digging.rough);
        // (In the first round it is what the passages have not changed.)
        let (plain, second) = out.ask(second.as_ref().or(Some(&first)));
        out.settle(plain);
        out.take_curtains();
        out.find_holes();
        let before = Before {
            fine: out.fine.clone(),
            lie: out.lie.clone(),
            left: std::mem::take(&mut out.left),
            asked: [first, second],
        };
        (out, before)
    }

    /// The lumps so far from every hollow's surface and from every track that they are all rock
    /// or all air whatever the roughness does: two lumps of the same on every side (a corner
    /// reads the hollows' grid 6 m about it, 1.8 m further up or down in layered rock).
    fn far_from_it_all(&self) -> Vec<Plain> {
        debug_assert!(0.4 * self.look.layers.1 <= FINE);
        let (nx, ny) = (dig::NX, dig::NY);
        let l = &self.lumps;
        let mut most: Vec<bool> = (0..l.solid.len()).map(|i| l.hollow(i)).collect();
        let mut least = most.clone();
        // Along each axis in turn: whether any, and whether all, of the five about it.
        for (step, len) in [(1, nx), (nx, nx), (nx * nx, ny)] {
            let (any, all) = (most.clone(), least.clone());
            for i in 0..any.len() {
                let c = (i / step) % len;
                let near = c.saturating_sub(2)..(c + 3).min(len);
                let edge = c < 2 || c + 2 >= len;
                let first = i - c * step;
                most[i] = near.clone().any(|c| any[first + c * step]);
                least[i] = !edge && near.clone().all(|c| all[first + c * step]);
            }
        }
        (0..most.len())
            .map(|i| match (most[i], least[i]) {
                _ if self.lie.bins.contains_key(&bin(l.mid(i))) => Plain::Mixed,
                (false, _) => Plain::Rock,
                (_, true) => Plain::Air,
                _ => Plain::Mixed,
            })
            .collect()
    }

    /// The corners of a lump, in `known`.
    fn corners(&self, lump: usize) -> impl Iterator<Item = usize> + use<> {
        corners_of(self.m, lump)
    }

    /// Takes away the thin sheets over the tracks: rock with air under it and over it, less
    /// than `trimmed` metres thick, that carries no track's bed. A sheet goes as a whole, back
    /// to where the rock is thick, so no slot is cut through it. (The lumps' own rule cannot
    /// see these: they come of making the lumps into a natural surface.)
    fn trim(&mut self, plain: &mut [Plain]) {
        let [nx, ny, nz] = self.m;
        let most = (self.trimmed / CELL) as usize;
        if most == 0 {
            return;
        }
        let base = (self.lumps.o / CELL).floor();
        let column = |p: DVec3, reach: f64| {
            let q = p / CELL - base;
            let span = move |v: f64, n: usize| {
                let (a, b) = ((v - reach / CELL).ceil().max(0.0), v + reach / CELL);
                a as usize..((b.floor().max(-1.0) + 1.0) as usize).min(n)
            };
            span(q.z, nz).flat_map(move |z| span(q.x, nx).map(move |x| z * nx + x))
        };
        // Of every column: the lowest track in it, and the heights of the beds.
        let mut low = vec![f64::INFINITY; nx * nz];
        let mut beds: Vec<Vec<f32>> = vec![Vec::new(); nx * nz];
        for p in &self.pills {
            for c in column(p.pos, 1.7) {
                low[c] = low[c].min(p.pos.y / CELL - base.y);
            }
            if p.bed {
                for c in column(p.pos, BED.0 + 0.8) {
                    beds[c].push(((p.pos.y + p.floor) / CELL - base.y) as f32);
                }
            }
        }
        self.shave(&beds, plain);
        // The thin runs, a column at a time.
        let this = &*self;
        let rock = |c: usize, y: usize| {
            let i = (y * nz + c / nx) * nx + c % nx;
            this.known[i].load(Ordering::Relaxed) == 1
        };
        // (A lump at a time where it is all the same.)
        let all_same = &*plain;
        let is = |c: usize, y: usize, all: Plain| {
            let l = dig::id(c % nx / ALONG, y / ALONG, c / nx / ALONG);
            y.is_multiple_of(ALONG) && all_same[l] == all
        };
        let rows = crate::camera::par_rows(nz, |z| {
            let mut out: Vec<(usize, usize, usize)> = Vec::new();
            for (c, beds) in beds.iter().enumerate().skip(z * nx).take(nx) {
                let mut y = 0;
                while y < ny {
                    if is(c, y, Plain::Air) {
                        y += ALONG;
                        continue;
                    }
                    if !rock(c, y) {
                        y += 1;
                        continue;
                    }
                    let a = y;
                    while y < ny {
                        if is(c, y, Plain::Rock) {
                            y += ALONG;
                        } else if rock(c, y) {
                            y += 1;
                        } else {
                            break;
                        }
                    }
                    let bears = |f: &f32| *f > a as f32 && (*f - y as f32).abs() < 2.5;
                    if a > 0 && y < ny && y - a < most && !beds.iter().any(bears) {
                        out.push((c, a, y));
                    }
                }
            }
            out
        });
        let runs: Vec<(usize, usize, usize)> = rows.into_iter().flatten().collect();
        let runs = &runs;
        let of = |c: usize| {
            let from = runs.partition_point(|r| r.0 < c);
            (from..runs.len()).take_while(move |&k| runs[k].0 == c)
        };
        // Those over a track, and every thin run that touches one of them.
        let mut gone = vec![false; runs.len()];
        let mut todo: Vec<usize> = (0..runs.len())
            .filter(|&k| low[runs[k].0] < runs[k].1 as f64)
            .collect();
        todo.iter().for_each(|&k| gone[k] = true);
        while let Some(k) = todo.pop() {
            let (c, a, b) = runs[k];
            let (x, z) = (c % nx, c / nx);
            let beside = [
                (x > 0).then(|| c - 1),
                (x + 1 < nx).then(|| c + 1),
                (z > 0).then(|| c - nx),
                (z + 1 < nz).then(|| c + nx),
            ];
            for c in beside.into_iter().flatten() {
                for j in of(c) {
                    if !gone[j] && runs[j].1 < b && runs[j].2 > a {
                        gone[j] = true;
                        todo.push(j);
                    }
                }
            }
        }
        for (&(c, a, b), _) in runs.iter().zip(&gone).filter(|(_, gone)| **gone) {
            (a..b).for_each(|y| self.open(y * nz * nx + c, plain));
        }
    }

    /// A corner of the drawn grid is air from now on.
    fn open(&self, i: usize, plain: &mut [Plain]) {
        let [nx, _, nz] = self.m;
        self.known[i].store(GONE, Ordering::Relaxed);
        let (x, y, z) = (i % nx, i / (nx * nz), i / nx % nz);
        let l = dig::id(x / ALONG, y / ALONG, z / ALONG);
        if plain[l] == Plain::Rock {
            plain[l] = Plain::Mixed;
        }
    }

    /// Takes away columns and stubs less than [`STOUT`] across both ways, and fins less than
    /// half that, but for the rock that a track's bed stands on. `beds`: of every column of
    /// the grid, the heights of the beds in it.
    fn shave(&mut self, beds: &[Vec<f32>], plain: &mut [Plain]) {
        let [nx, ny, nz] = self.m;
        let (stout, fin) = ((STOUT / CELL) as usize, (0.5 * STOUT / CELL) as usize);
        let deep = (THICK / CELL) as f32;
        let this = &*self;
        let mut layers = crate::camera::par_rows(ny, |y| {
            let first = y * nz * nx;
            let rock = |c: usize| this.known[first + c].load(Ordering::Relaxed) == 1;
            Layer::of([nx, nz], stout, rock)
        });
        for _ in 0..2 {
            let thin = crate::camera::par_rows(ny, |y| {
                let bears = |f: &f32| (-1.5..deep).contains(&(*f - y as f32));
                let mut thin = layers[y].thin(stout, fin);
                thin.retain(|&c| !beds[c].iter().any(bears));
                thin
            });
            for (y, thin) in thin.into_iter().enumerate() {
                for c in thin {
                    layers[y].open(c);
                    self.open(y * nz * nx + c, plain);
                }
            }
        }
    }

    /// Takes away the curtains that the passages leave: sheets of rock at most [`CURTAIN`]
    /// corners thick that hang over open air, where a passage and the room of another line
    /// come close to each other. (What was thin before went before the passages were dug.) One
    /// goes as a whole, up to where the rock is thick, but for what a track's bed stands on:
    /// over a passage that is the roof, elsewhere all the rock under it. What lies on the cap of
    /// a timber set stays: between two sets the rock falls back, and leaves a rib over each.
    fn take_curtains(&mut self) {
        let [nx, ny, nz] = self.m;
        let base = (self.lumps.o / CELL).floor();
        // Of every column: the beds in it, and from where to where a passage runs beside it.
        let mut beds: Vec<(usize, f32)> = Vec::new();
        let mut beside: Vec<(usize, (f32, f32))> = Vec::new();
        // The corners right over the caps.
        let mut on_caps: HashSet<usize> = HashSet::new();
        for p in &self.pills {
            let q = p.pos / CELL - base;
            let columns = |reach: f64| {
                let span = move |v: f64, n: usize| {
                    let (a, b) = ((v - reach / CELL).ceil().max(0.0), v + reach / CELL);
                    a as usize..((b.floor().max(-1.0) + 1.0) as usize).min(n)
                };
                span(q.z, nz).flat_map(move |z| span(q.x, nx).map(move |x| z * nx + x))
            };
            if p.bed {
                let floor = (q.y + p.floor / CELL) as f32;
                beds.extend(columns(BED.0 + 0.8).map(|c| (c, floor)));
            }
            if matches!(p.roof, Roof::Flat { .. } | Roof::Round { .. }) {
                let runs = (q.y as f32, (q.y + CURTAIN_BESIDE.1 / CELL) as f32);
                beside.extend(columns(CURTAIN_BESIDE.0).map(|c| (c, runs)));
            }
            if let Some(half) = p.on_a_set() {
                for c in columns(half) {
                    let low = q.y + FLAT.1 / CELL;
                    let ys = low.ceil().max(0.0) as usize..((low + 1.0).ceil() as usize).min(ny);
                    let at = DVec3::new((c % nx) as f64, q.y, (c / nx) as f64);
                    if (at - q).dot(p.tangent).abs() * CELL < CELL {
                        on_caps.extend(ys.map(|y| (y * nz + c / nx) * nx + c % nx));
                    }
                }
            }
        }
        let beds = ByColumn::of(nx * nz, &beds);
        let beside = ByColumn::of(nx * nz, &beside);
        let by_a_passage = |c: usize, y: usize| {
            beside
                .at(c)
                .iter()
                .any(|r| (r.0..r.1).contains(&(y as f32)))
        };
        let bears = |c: usize, y: usize| {
            let deep = if by_a_passage(c, y) {
                CURTAIN_BED
            } else {
                THICK
            };
            let on = -1.5..(deep / CELL) as f32;
            beds.at(c).iter().any(|f| on.contains(&(f - y as f32)))
        };
        let this = &*self;
        let rock = |i: usize| this.known[i].load(Ordering::Relaxed) == 1;
        // How many corners of rock lie in a row about one, no more than matter.
        let row = |i: usize, c: usize, n: usize, step: usize| {
            let down = (1..=c.min(CURTAIN)).take_while(|k| rock(i - k * step));
            let up = (1..=(n - 1 - c).min(CURTAIN)).take_while(|k| rock(i + k * step));
            1 + down.count() + up.count()
        };
        const { assert!(CURTAIN < ALONG) };
        let lumps = &self.plain;
        // The thin corners of every column that hang over open air, from the lowest up.
        let hangs = crate::camera::par_rows(nz, |z| {
            let mut out: Vec<(usize, usize)> = Vec::new();
            for x in 0..nx {
                let mut from = None;
                for y in 1..ny {
                    // (A lump that is all rock is thicker than that, and one of air has none.)
                    if lumps[dig::id(x / ALONG, y / ALONG, z / ALONG)] != Plain::Mixed {
                        from = None;
                        continue;
                    }
                    let i = (y * nz + z) * nx + x;
                    let here = rock(i)
                        && (from.is_some() || !rock(i - nx * nz))
                        && (row(i, x, nx, 1).min(row(i, z, nz, nx)) <= CURTAIN)
                        && !bears(z * nx + x, y);
                    from = if here { from.or(Some(y)) } else { None };
                    if let Some(a) = from {
                        out.push((i, y - a + 1));
                    }
                }
            }
            out
        });
        let hangs: Vec<(usize, usize)> = hangs.into_iter().flatten().collect();
        let mut high: HashMap<usize, usize> = hangs.iter().copied().collect();
        let mut gone: Vec<usize> = Vec::new();
        for (i, _) in hangs {
            let Some(mut tall) = high.remove(&i) else {
                continue;
            };
            // All that hangs together.
            let mut sheet = vec![i];
            let mut k = 0;
            while k < sheet.len() {
                let i = sheet[k];
                k += 1;
                for step in [1, nx, nx * nz] {
                    for j in [i.wrapping_sub(step), i + step] {
                        if let Some(h) = high.remove(&j) {
                            tall = tall.max(h);
                            sheet.push(j);
                        }
                    }
                }
            }
            // (One corner wide it is a rib of the wall.)
            if tall >= CURTAIN_TALL
                && sheet.len() >= 2 * tall
                && !sheet.iter().any(|i| on_caps.contains(i))
                && sheet
                    .iter()
                    .any(|&i| by_a_passage(i % (nx * nz), i / (nx * nz)))
            {
                gone.extend(sheet);
            }
        }
        if gone.is_empty() {
            return;
        }
        let mut plain = std::mem::take(&mut self.plain);
        for i in gone {
            *self.known[i].get_mut() = 2;
            let (x, y, z) = (i % nx, i / (nx * nz), i / nx % nz);
            plain[dig::id(x / ALONG, y / ALONG, z / ALONG)] = Plain::Mixed;
        }
        self.settle(plain);
    }

    /// Whether a spot's rock was taken away as too thin.
    fn gone(&self, p: DVec3) -> bool {
        let v = round3(p / CELL);
        let k = [0, 1, 2].map(|a| v[a] - self.low[a]);
        let inside = (0..3).all(|a| (0..self.m[a] as i64).contains(&k[a]));
        inside && self.known_at(k.map(|k| k as usize)).is() == GONE
    }

    /// Asks every corner of the drawn grid; what is known already is forgotten, but for what
    /// was taken away. `before`: the same in the round before; where nothing about a corner has
    /// changed since, it is what it was.
    fn ask(&mut self, before: Option<&Answers>) -> (Vec<Plain>, Answers) {
        let other: HashSet<[i32; 3]> = before.map_or_else(HashSet::new, |b| {
            let one = |(a, b): (&Pill, &Pill)| a != b;
            let other: Vec<bool> = self.pills.iter().zip(&b.pills).map(one).collect();
            let bins = self.lie.bins.iter();
            bins.filter(|(_, l)| l.iter().any(|&i| other[i as usize]))
                .map(|(k, _)| *k)
                .collect()
        });
        let was_known: &[u8] = before.map_or(&[], |b| &b.known);
        let [nx, _, nz] = self.m;
        by_parts(&mut self.known, nx * nz, |_, part| {
            for k in part.iter_mut().map(|k| k.get_mut()) {
                *k = if *k == GONE { GONE } else { 0 };
            }
        });
        let plain = self.far_from_it_all();
        let place = |i: usize| (i % nx, i / (nx * nz), (i / nx) % nz);
        let base = (self.lumps.o / CELL).floor().as_i64vec3();
        let (this, was) = (&*self, &plain);
        let row = dig::NX * dig::NX;
        let asked = crate::camera::par_rows(dig::NY, |y| {
            let gone = |i: usize| this.known[i].load(Ordering::Relaxed) == GONE;
            let ask = |l: usize| match was[l] {
                all if all == Plain::Mixed || this.corners(l).any(gone) => {
                    let near = this.near_lump(l, &other);
                    if near.iter().all(|n| n.same) {
                        if let Some(all) = this.lump_as_before(l, was_known) {
                            return all;
                        }
                    }
                    let (mut rock, mut air) = (false, false);
                    for i in this.corners(l) {
                        let (x, y, z) = place(i);
                        let v = [base.x + x as i64, base.y + y as i64, base.z + z as i64];
                        let p = v.map(|v| v as f64 * CELL).into();
                        let of = bin(p);
                        let near = near.iter().find(|n| n.bin == of);
                        let known = was_known.get(i).copied();
                        let known = known.filter(|_| near.is_none_or(|n| n.same));
                        let solid = this.as_before(i, p, known).unwrap_or_else(|| {
                            this.corner_by(v, |_| near.map_or(&[], |n| this.reaching(l, n)))
                        });
                        rock |= solid;
                        air |= !solid;
                    }
                    match (rock, air) {
                        (true, false) => Plain::Rock,
                        (false, true) => Plain::Air,
                        _ => Plain::Mixed,
                    }
                }
                all => {
                    let v = if all == Plain::Rock { 1 } else { 2 };
                    this.corners(l)
                        .for_each(|i| this.known[i].store(v, Ordering::Relaxed));
                    all
                }
            };
            (y * row..(y + 1) * row).map(ask).collect::<Vec<Plain>>()
        });
        let ends = (0..row).chain(row * (dig::NY - 1)..row * dig::NY);
        self.sealed = ends
            .into_iter()
            .all(|l| was[l] == Plain::Rock || !self.lumps.hollow_near(l));
        let mut answers = Answers {
            pills: self.pills.clone(),
            known: vec![0; self.known.len()],
        };
        // (Nobody asked what the hollows leave in a lump far from it all, so nobody would see
        // that it changes.)
        let this = &*self;
        let layer = ALONG * nx * nz;
        by_parts(&mut answers.known, layer, |y, part| {
            for l in (y * row..(y + 1) * row).filter(|&l| plain[l] == Plain::Mixed) {
                corners_of(this.m, l).for_each(|i| {
                    part[i - y * layer] = this.known[i].load(Ordering::Relaxed);
                });
            }
        });
        (asked.into_iter().flatten().collect(), answers)
    }

    /// Takes away the rock that hangs in the air: what is not joined to the edge of the box,
    /// corner by corner.
    fn settle(&mut self, plain: Vec<Plain>) {
        let [nx, ny, nz] = self.m;
        let place = |i: usize| (i % nx, i / (nx * nz), (i / nx) % nz);
        // What is joined to the edge: lump by lump where they are all rock, else corner by
        // corner (3). (Whoever comes to one first goes on from it: which of the threads that is
        // changes nothing in what is joined.)
        let (this, was) = (&*self, &plain);
        let lump = |i: usize| {
            let (x, y, z) = place(i);
            dig::id(x / ALONG, y / ALONG, z / ALONG)
        };
        let joined: Vec<AtomicBool> = plain.iter().map(|_| AtomicBool::new(false)).collect();
        let is = |i: usize, v: u8| this.known[i].load(Ordering::Relaxed) == v;
        let join = |l: usize| !joined[l].swap(true, Ordering::Relaxed);
        let mark = |i: usize| {
            let own = &this.known[i];
            is(i, 1) && (own.compare_exchange(1, 3, Ordering::Relaxed, Ordering::Relaxed)).is_ok()
        };
        let mut todo: Vec<Joined> = Vec::new();
        for l in (0..plain.len()).filter(|&l| Lumps::beside(l).count() < 6) {
            match plain[l] {
                Plain::Rock => {
                    join(l);
                    todo.push(Joined::Lump(l));
                }
                Plain::Air => {}
                Plain::Mixed => todo.extend(
                    (self.corners(l))
                        .filter(|&i| {
                            let (x, y, z) = place(i);
                            let edge = x == 0 || y == 0 || z == 0;
                            (edge || x + 1 == nx || y + 1 == ny || z + 1 == nz) && mark(i)
                        })
                        .map(Joined::Corner),
                ),
            }
        }
        // From one that is joined to those beside it.
        let on = |from: Joined, todo: &mut Vec<Joined>| match from {
            Joined::Lump(l) => {
                for next in Lumps::beside(l) {
                    if was[next] == Plain::Rock {
                        if join(next) {
                            todo.push(Joined::Lump(next));
                        }
                    } else if was[next] == Plain::Mixed {
                        // The corners on the side it has in common with the lump.
                        let ((x, y, z), (a, b, c)) = (dig::at(l), dig::at(next));
                        let last = ALONG - 1;
                        let beside = |own: usize, on: usize, i: usize| match on.cmp(&own) {
                            std::cmp::Ordering::Equal => true,
                            std::cmp::Ordering::Less => i % ALONG == last,
                            std::cmp::Ordering::Greater => i.is_multiple_of(ALONG),
                        };
                        for i in this.corners(next) {
                            let (i0, i1, i2) = place(i);
                            let near = beside(x, a, i0) && beside(y, b, i1) && beside(z, c, i2);
                            if near && mark(i) {
                                todo.push(Joined::Corner(i));
                            }
                        }
                    }
                }
            }
            Joined::Corner(i) => {
                let (x, y, z) = place(i);
                let steps = [
                    (x > 0).then(|| i - 1),
                    (x + 1 < nx).then(|| i + 1),
                    (z > 0).then(|| i - nx),
                    (z + 1 < nz).then(|| i + nx),
                    (y > 0).then(|| i - nx * nz),
                    (y + 1 < ny).then(|| i + nx * nz),
                ];
                for j in steps.into_iter().flatten().filter(|&j| is(j, 1)) {
                    let l = lump(j);
                    if was[l] == Plain::Mixed {
                        if mark(j) {
                            todo.push(Joined::Corner(j));
                        }
                    } else if join(l) {
                        todo.push(Joined::Lump(l));
                    }
                }
            }
        };
        // (Each thread goes on from its share for a while; what it has not come to is shared out
        // again.)
        while !todo.is_empty() {
            let left = crate::camera::par_rows(todo.len().div_ceil(SHARE), |k| {
                let share = &todo[k * SHARE..((k + 1) * SHARE).min(todo.len())];
                let mut todo = share.to_vec();
                for _ in 0..64 * SHARE {
                    let Some(from) = todo.pop() else { break };
                    on(from, &mut todo);
                }
                todo
            });
            todo = left.into_iter().flatten().collect();
        }
        let row = dig::NX * dig::NX;
        let plain = crate::camera::par_rows(dig::NY, |y| {
            let one = |l: usize| {
                let set = |i: usize, v: u8| this.known[i].store(v, Ordering::Relaxed);
                match was[l] {
                    Plain::Rock if !joined[l].load(Ordering::Relaxed) => {
                        this.corners(l).for_each(|i| set(i, 2));
                        return Plain::Air;
                    }
                    Plain::Mixed => {
                        (this.corners(l)).for_each(|i| set(i, if is(i, 3) { 1 } else { 2 }));
                    }
                    _ => {}
                }
                was[l]
            };
            (y * row..(y + 1) * row).map(one).collect::<Vec<Plain>>()
        });
        let plain: Vec<Plain> = plain.into_iter().flatten().collect();
        let air = |l: usize| {
            let (x, y, z) = dig::at(l);
            let inside = x + 1 < dig::NX && y + 1 < dig::NY && z + 1 < dig::NX;
            inside
                && (0..8).all(|k| {
                    plain[dig::id(x + (k & 1), y + (k >> 1 & 1), z + (k >> 2))] == Plain::Air
                })
        };
        self.airy = (0..plain.len()).map(air).collect();
        self.plain = plain;
    }

    /// Whether everything within `reach` of a spot is rock, or air.
    fn all_about(&self, p: DVec3, reach: f64) -> BlockClass {
        // (Half a cell more: a spot goes by the corner nearest to it.)
        let r = DVec3::splat(reach + 0.5 * CELL + 1e-6);
        let lump = |p: DVec3| ((p - self.lumps.o) / LUMP).floor().as_i64vec3();
        let (a, b) = (lump(p - r), lump(p + r));
        let mut met = None;
        for y in a.y..=b.y {
            for z in a.z..=b.z {
                for x in a.x..=b.x {
                    let size = [dig::NX as i64, dig::NY as i64, dig::NX as i64];
                    let inside = [x, y, z].iter().zip(size).all(|(v, n)| *v >= 0 && *v < n);
                    let here = if inside {
                        self.plain[dig::id(x as usize, y as usize, z as usize)]
                    } else {
                        // Outside the box it is rock but for a line that sticks out of it.
                        // (Straight over and under it the layers' shift reads the box's own.)
                        let mid = DVec3::new(x as f64, y as f64, z as f64) + 0.5;
                        let track = self.lie.bins.contains_key(&bin(self.lumps.o + mid * LUMP));
                        let over = (y < 0 || y >= size[1]) && !self.sealed;
                        if !track && !over {
                            Plain::Rock
                        } else {
                            Plain::Mixed
                        }
                    };
                    if here == Plain::Mixed || met.is_some_and(|m| m != here) {
                        return BlockClass::Mixed;
                    }
                    met = Some(here);
                }
            }
        }
        match met {
            Some(Plain::Rock) => BlockClass::Solid,
            Some(Plain::Air) => BlockClass::Air,
            _ => BlockClass::Mixed,
        }
    }

    /// One pill of a line, by what is dug alone.
    fn laid(&self, n: usize, i: usize) -> Pill {
        let w = &self.ways[n];
        let s = (i as f64 * PILL).min(w.len());
        let f = w.at(s);
        let (right, up) = level_basis(f.tangent);
        let held = &self.lumps.held[n];
        let spot = ((s / EVERY).round() as usize).min(held.len() - 1);
        let pier = self.lumps.piers[n][spot];
        let ground = held[spot] == Hold::Ground || pier;
        let bare = w.gaps.iter().any(|g| s > g.0 - 0.5 && s < g.1 + 0.5);
        // How open it is: the hollow's own rock beside and over the track.
        let round = [
            right * 4.5 + up * 1.5,
            right * -4.5 + up * 1.5,
            up * 5.5,
            up * 1.5,
        ];
        let rock = round.iter().map(|&o| self.share(f.pos + o)).sum::<f64>() / 4.0;
        Pill {
            line: n as u32,
            s,
            pos: f.pos,
            tangent: f.tangent,
            right,
            up,
            tilt: (f.right, f.up),
            lift: w.lift(s),
            floor: -FLOOR
                - match w.timbered(s) {
                    true if pier => PIER_DROP,
                    true => TIMBER_FLOOR_DROP,
                    false => 0.0,
                },
            bed: ground && !bare,
            deep: BED_DEEP,
            sides: if ground && !bare {
                [-1.0, 1.0].map(|x| self.bears(f.pos, right * x))
            } else {
                [0.0; 2]
            },
            under: self.under(n, f.pos).max(pass::LEAST + w.lift(s)),
            open: ((0.95 - rock) / 0.3).clamp(0.0, 1.0),
            roof: Roof::Drift,
            mouth: false,
            piece: Piece::default(),
            beside: 0.0,
            walls: [true; 2],
        }
    }

    /// The pills of every line.
    fn lay(&mut self) {
        let mut todo: Vec<(usize, usize)> = Vec::new();
        for (n, w) in self.ways.iter().enumerate() {
            self.first.push(todo.len());
            let count = (w.len() / PILL).ceil() as usize;
            todo.extend((0..=count).map(|i| (n, i)));
        }
        let some: Vec<&[(usize, usize)]> = todo.chunks(64).collect();
        let this = &*self;
        let pills = crate::camera::par_rows(some.len(), |k| {
            let some = some[k].iter();
            some.map(|&(n, i)| this.laid(n, i)).collect::<Vec<Pill>>()
        });
        self.pills = pills.into_iter().flatten().collect();
        // (The tracks stay where they are from round to round.)
        if self.lie.spots.is_empty() {
            self.lie = Arc::new(Lie::of(&self.pills));
        }
    }

    /// How far out to one side of a track there is rock for its bed to stand on, metres: past
    /// that the bed would hang in the air.
    fn bears(&self, p: DVec3, side: DVec3) -> f64 {
        let deep = |x: f64| {
            let down = (1..=(BED_DEEP + 1.0) as usize).map(|k| k as f64);
            (down.clone()).any(|k| self.share(p + side * x - DVec3::Y * k) > 0.5)
        };
        let out = (0..=6).map(|k| BED.0 + 0.5 * k as f64);
        out.take_while(|&x| deep(x)).last().unwrap_or(BED.0 - 0.6)
    }

    /// How much of the hollows' grid is rock at a point, 0 to 1.
    fn share(&self, p: DVec3) -> f64 {
        let q = (p - self.lumps.o) / FINE - DVec3::splat(0.5);
        let f = floor3(q);
        if f.min_element() < 0.0 {
            return 1.0;
        }
        let (x, y, z) = (f.x as usize, f.y as usize, f.z as usize);
        if x + 1 >= self.n[0] || y + 1 >= self.n[1] || z + 1 >= self.n[2] {
            return 1.0;
        }
        let t = q - f;
        let g = |a: usize, b: usize, c: usize| {
            self.fine[((y + b) * self.n[2] + z + c) * self.n[0] + x + a] as f64
        };
        let mix = |a: f64, b: f64, t: f64| a + (b - a) * t;
        let row = |b: usize, c: usize| mix(g(0, b, c), g(1, b, c), t.x);
        mix(
            mix(row(0, 0), row(0, 1), t.z),
            mix(row(1, 0), row(1, 1), t.z),
            t.y,
        )
    }

    /// Whether a spot lies in the box that is dug.
    pub fn inside(&self, p: DVec3) -> bool {
        let (lo, hi) = self.lumps.bounds();
        p.cmpge(lo).all() && p.cmplt(hi).all()
    }

    /// The hollows' own surface, metres into the rock, roughly.
    pub fn hollow(&self, p: DVec3) -> f64 {
        let mut q = p;
        let (step, high) = self.look.layers;
        let mut out = 0.0;
        if step > 0.0 {
            // Layers: each stands out or back as one, its edges waved a little.
            let wave = 0.35 * high * gradient_noise(self.seed ^ 0x57A8, q / 31.0);
            let layer = ((q.y + wave) / high).floor();
            let h = mix64(self.seed ^ (layer as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let a = (h >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0;
            let spot = DVec3::new(q.x, layer * 71.0, q.z) / 19.0;
            out += step * (0.5 * a + gradient_noise(self.seed ^ 0x57A9, spot));
            // Within a layer the wall stands plumb.
            q.y = (layer + 0.5) * high - wave;
            q.y = p.y + (q.y - p.y) * 0.8;
        }
        let share = self.share(q);
        out += (share - 0.5) * 2.5 * FINE;
        if share < 1e-3 || share > 1.0 - 1e-3 {
            // Far from the surface the shapes neither fill a hollow nor open the rock.
            return if share > 0.5 {
                out.max(0.5)
            } else {
                out.min(-0.5)
            };
        }
        let (a, wide) = self.look.big;
        if a > 0.0 {
            out += a * fbm(self.seed ^ 0xCA7E, p, wide, 2, 0.5);
        }
        let (a, wide) = self.look.blocks;
        if a > 0.0 {
            out += a * self.block(p / wide);
        }
        let (a, wide) = self.look.small;
        if a > 0.0 {
            out += a * fbm(self.seed, p, wide, 3, 0.5);
        }
        out
    }

    /// Blocks of rock a unit wide: how far the one at `p` stands out, about -1 to 1, its face
    /// leaning a little its own way.
    fn block(&self, p: DVec3) -> f64 {
        let base = floor3(p);
        let (mut near, mut out) = (f64::INFINITY, 0.0);
        for i in 0..27 {
            let c =
                base + DVec3::new((i % 3) as f64, (i / 3 % 3) as f64, (i / 9) as f64) - DVec3::ONE;
            let mut h = self.seed ^ 0xB10C;
            for v in [c.x, c.y, c.z] {
                h = mix64(h ^ (v as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            }
            let mut unit = || {
                h = mix64(h.wrapping_add(0x9E37_79B9_7F4A_7C15));
                (h >> 11) as f64 / (1u64 << 53) as f64
            };
            let v = p - c - DVec3::new(unit(), unit(), unit());
            let d = v.length_squared();
            if d < near {
                let lean = DVec3::new(unit(), unit(), unit()) * 2.0 - DVec3::ONE;
                near = d;
                out = unit() * 1.4 - 0.7 + v.dot(lean) * 0.9;
            }
        }
        out
    }

    /// Above 0: rock.
    pub fn density(&self, p: DVec3) -> f64 {
        let hollow = self.hollow(p);
        let Some(near) = self.lie.bins.get(&bin(p)) else {
            return hollow;
        };
        let far = f64::INFINITY;
        let (mut drift, mut bed, mut clear) = (far, -far, far);
        // A passage has rock round it, and nothing but its own shape is open in it.
        let (shell, passage) =
            pass::together(self.openings(p)).map_or((-far, far), |o| (o.shell, o.far));
        // The drift's walls are as rough as the game's; its floor is nearly even, or the
        // roughness stands up beside the track as crumbs, a cell at a time.
        // The same goes for a bed: rough at its sides, even on top.
        let mut rough = None;
        let mut crumble = None;
        let mut uneven = None;
        for &i in near {
            let n = &self.pills[i as usize];
            let Some(o) = n.about(p) else {
                continue;
            };
            let round = n.drift(&o, || *uneven.get_or_insert_with(|| self.uneven_beside(p)));
            if round < 3.0 {
                let rough = *rough.get_or_insert_with(|| self.rough(p));
                drift = drift.min(o.drift(round, rough));
            }
            clear = clear.min(o.room);
            if o.bed > -1.0 && o.down > -1.0 {
                let crumble = *crumble.get_or_insert_with(|| self.crumble(p));
                bed = bed.max((o.bed + crumble).min(o.down - o.z));
            }
        }
        let mut out = hollow;
        if shell > 0.0 {
            out = out.max(shell);
        }
        // (After it: or the rock round one passage would hang low over the next line, that
        // would be a passage too, and so on through the cave.)
        out = out.min(drift);
        out = out.max(bed);
        out.min(passage).min(clear - 0.05)
    }

    fn rough(&self, p: DVec3) -> f64 {
        0.35 * fbm(self.seed, p, 6.0, 3, 0.5)
    }

    fn crumble(&self, p: DVec3) -> f64 {
        0.25 * gradient_noise(self.seed ^ 0xBED, p / 3.0)
    }

    /// Whether a spot is rock: what [`Rock::density`] says, without how far it is. The noise
    /// is asked only where it decides. `near`: the pills about the spot; `hollow`: whether the
    /// hollows leave rock there.
    fn rocky<'a>(
        &self,
        p: DVec3,
        near: impl Iterator<Item = &'a u32>,
        hollow: impl FnOnce() -> bool,
    ) -> bool {
        let (mut bed, mut open) = (false, false);
        let (mut rough, mut crumble, mut uneven) = (None, None, None);
        for &i in near {
            let n = &self.pills[i as usize];
            if !n.reaches(p, 0.0) {
                continue;
            }
            let Some(o) = n.about(p) else {
                continue;
            };
            if o.room - 0.05 <= 0.0 {
                return false;
            }
            if bed {
                continue;
            }
            if o.bed > -MOST_CRUMBLE && o.down - o.z > 0.0 {
                bed = o.bed > MOST_CRUMBLE
                    || o.bed + *crumble.get_or_insert_with(|| self.crumble(p)) > 0.0;
            }
            if !open && o.down <= MOST_ROUGH {
                let round = n.drift(&o, || *uneven.get_or_insert_with(|| self.uneven_beside(p)));
                if round <= MOST_ROUGH {
                    let rough = *rough.get_or_insert_with(|| self.rough(p));
                    open = o.drift(round, rough) <= 0.0;
                }
            }
        }
        if open && !bed {
            return false;
        }
        let (shell, passage) = pass::together(self.openings(p))
            .map_or((f64::NEG_INFINITY, f64::INFINITY), |o| (o.shell, o.far));
        passage > 0.0 && (bed || shell > 0.0 || hollow())
    }

    /// The pills about a spot.
    fn near(&self, p: DVec3) -> &[u32] {
        self.lie.bins.get(&bin(p)).map_or(&[], |v| v)
    }

    fn corner(&self, v: [i64; 3]) -> bool {
        self.corner_by(v, |p| self.near(p))
    }

    /// `near`: the pills about a spot, but for any that do not reach it ([`Pill::about`]).
    fn corner_by<'a>(&'a self, v: [i64; 3], near: impl FnOnce(DVec3) -> &'a [u32]) -> bool {
        let p = DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64) * CELL;
        let k = [0, 1, 2].map(|a| v[a] - self.low[a]);
        if (0..3).any(|i| k[i] < 0 || k[i] >= self.m[i] as i64) {
            return self.rocky(p, near(p).iter(), || self.hollow(p) > 0.0);
        }
        let i = (k[1] as usize * self.m[2] + k[2] as usize) * self.m[0] + k[0] as usize;
        let known = self.known_at(k.map(|k| k as usize));
        match known.is() {
            0 => {
                let rock = self.rocky(p, near(p).iter(), || self.hollow_leaves(i, p));
                known.learn(2 - rock as u8);
                rock
            }
            // Only what a passage has round it stands there again.
            GONE => {
                let round = pass::together(self.openings(p)).is_some_and(|o| o.plain > 0.0);
                let rock = round && self.rocky(p, near(p).iter(), || self.hollow_leaves(i, p));
                if rock {
                    known.learn(1);
                }
                rock
            }
            k => k == 1,
        }
    }

    fn pill(&self, line: usize, s: f64) -> &Pill {
        let first = self.first[line];
        let end = self.first.get(line + 1).copied();
        let last = end.unwrap_or(self.pills.len()) - 1;
        &self.pills[(first + (s.max(0.0) / PILL).round() as usize).min(last)]
    }

    /// The even floor under a line where it lies on the ground: how high it is over the rails
    /// (below 0), square to the track. `None` where rock is not close under them.
    pub fn floor(&self, line: usize, s: f64) -> Option<f64> {
        let p = self.pill(line, s);
        p.bed.then_some(p.floor)
    }

    /// How high over a spot of a line the rock that carries the lines above begins: that much
    /// of it, [`pass::CARRIES`], is left under their floor.
    fn under(&self, line: usize, p: DVec3) -> f64 {
        let others = self.ways.iter().enumerate().filter(|(n, _)| *n != line);
        others
            .flat_map(|(_, o)| o.samples.iter().step_by(4))
            .map(|q| q.frame.pos - p)
            .filter(|v| {
                v.y > pass::ABOVE.0
                    && v.y < pass::ABOVE.1
                    && v.x * v.x + v.z * v.z < pass::ABOVE.2 * pass::ABOVE.2
            })
            .fold(f64::INFINITY, |m, v| m.min(v.y - FLOOR - pass::CARRIES))
    }

    /// Whether another line runs within `reach` metres of a spot of this one, seen from above,
    /// and between `low` and `high` over it. One that this line only goes on from, or runs on
    /// into, end to end, does not count.
    pub fn others_near(&self, line: usize, s: f64, reach: f64, (low, high): (f64, f64)) -> bool {
        let p = self.ways[line].at(s).pos;
        let runs_on = |a: usize, b: usize| {
            let (a, b, len) = (&self.ways[a], b, self.ways[b].len());
            matches!(a.to, End::On(m, t) if m == b && t < 0.5)
                || matches!(a.from, End::On(m, t) if m == b && t > len - 0.5)
        };
        (self.ways.iter().enumerate())
            .filter(|(n, _)| *n != line && !runs_on(*n, line) && !runs_on(line, *n))
            .any(|(_, o)| {
                o.samples.iter().step_by(4).any(|q| {
                    let v = q.frame.pos - p;
                    v.y > low && v.y < high && v.x * v.x + v.z * v.z < reach * reach
                })
            })
    }

    /// How much of the picture from the cart is further off than 20 m, at a metre of a line:
    /// over [`LOOKS_BIG`] the place looks big (the rider critic's rule, fitted to its eye on 72
    /// pictures, `notes/rounds/places/critics/rider.md`).
    pub fn far_off(&self, line: usize, s: f64) -> f64 {
        let f = self.ways[line].at(s);
        let ahead = f.tangent;
        let right = ahead.cross(DVec3::Y).normalize();
        let up = right.cross(ahead);
        let eye = f.pos + DVec3::Y * 2.4;
        let (w, h) = (24, 14);
        let wide = tan(40f64.to_radians());
        let far = (0..w * h).filter(|i| {
            let u = (2.0 * ((i % w) as f64 + 0.5) / w as f64 - 1.0) * wide * 16.0 / 9.0;
            let v = (1.0 - 2.0 * ((i / w) as f64 + 0.5) / h as f64) * wide;
            let dir = (ahead + right * u + up * v).normalize();
            (1..=27).all(|k| !self.solid(eye + dir * (0.75 * k as f64)))
        });
        far.count() as f64 / (w * h) as f64
    }

    /// How much rock stands before a face, 0 to 1, of a face of `cell` metres.
    fn dark(&self, p: DVec3, normal: DVec3, solid: &dyn Fn(DVec3) -> bool, cell: f64) -> f64 {
        // A face of wide cells asks as many cells far as a small one does: nearer by, the next
        // of its corners is often the rock it lies on, and an open face came out black.
        let wide = cell / CELL;
        let asked = |q: DVec3| solid(p + (q - p) * wide);
        let dark = self.paint.occlusion(p, normal, &asked);
        // By a passage only so dark: its walls do not follow the grid, whose corners say "rock"
        // before open steps, and so far out every niche ends in rock. Both came out black
        // (`ride-check`, 2026-12-26). (To ask the rock as it is drawn is right more often, but
        // drawing took nearly three times as long.)
        if dark > DARKEST && self.openings(p).next().is_some() {
            return DARKEST;
        }
        dark
    }

    /// The colour of the rock at a face: today's strata and floor dirt. The dirt lies by how
    /// the rock slopes over two cells about the face, not by the face alone: on an even slope
    /// the grid makes single steps, and their tops and sides would stand out as a chequer.
    fn colour(
        &self,
        p: DVec3,
        normal: DVec3,
        solid: &dyn Fn(DVec3) -> bool,
        cell: f64,
    ) -> [f32; 3] {
        let dark = self.dark(p, normal, solid, cell);
        let mut out = DVec3::ZERO;
        for i in (0..27).filter(|i| *i != 13) {
            let to = DVec3::new((i % 3) as f64, (i / 3 % 3) as f64, (i / 9) as f64) - DVec3::ONE;
            if !solid(p + to * cell) {
                out += to / to.length();
            }
        }
        let slope = (out.normalize_or(normal) * 3.0 + normal).normalize_or(normal);
        self.paint.shade_at(p, slope, dark, None)
    }

    /// Whether a timber stands clear of every cart's way. The track it holds (`own`, over
    /// `a..b`), and one that runs into or out of it there, are kept clear of as narrowly as
    /// the supports are built.
    pub fn free(&self, m: &Beam, own: usize, (a, b): (f64, f64)) -> bool {
        self.clear_of(m, &|n| {
            if n.line as usize == own {
                n.s > a - 12.0 && n.s < b + 12.0
            } else {
                self.shares(n, own)
            }
        })
    }

    /// Whether a timber that holds no track stands clear of every line, with room for the
    /// player's eye over the rails too.
    pub fn well_clear(&self, m: &Beam) -> bool {
        self.clear_of(m, &|_| false)
    }

    fn clear_of(&self, m: &Beam, mine: &dyn Fn(&Pill) -> bool) -> bool {
        let dir = (m.b - m.a).normalize_or_zero();
        let u = (m.up - dir * m.up.dot(dir)).normalize_or_zero();
        let v = dir.cross(u);
        let ext = |n: DVec3| 0.5 * (m.h * u.dot(n).abs() + m.w * v.dot(n).abs());
        let len = m.len();
        let steps = (len / 0.3).ceil().max(1.0) as usize;
        // No spot of a line farther off than this has it in its way, whichever way it leans.
        let ways = [crate::supports::WAY, crate::supports::WAY_OWN];
        let most = |of: fn((f64, f64)) -> f64| ways.map(of).into_iter().fold(0.1, f64::max);
        let out = 0.5 * (m.h + m.w);
        let (half, high) = (most(|w| w.0) + out, most(|w| w.1) + out);
        let reach = (half * half + high * high + (0.3 + out) * (0.3 + out)).sqrt() + 1e-6;
        // The pills near it, about the bin that the timber goes through just now.
        let (mut of, mut near) = (None, Vec::new());
        // (Every timber there is has its pills in the small bins.)
        let small = reach <= BY_TIMBER;
        let bin = |p: DVec3| if small { timber_bin(p) } else { bin(p) };
        let bins = if small {
            &self.lie.by_timber
        } else {
            &self.lie.bins
        };
        (0..=steps).all(|k| {
            let p = m.a.lerp(m.b, k as f64 / steps as f64);
            if of != Some(bin(p)) {
                of = Some(bin(p));
                let close = |i: &&u32| {
                    let spot = self.lie.spots[**i as usize];
                    let t = (spot - m.a).dot(dir).clamp(0.0, len);
                    (m.a + dir * t).distance_squared(spot) <= reach * reach
                };
                let there = bins.get(&bin(p)).into_iter().flatten().filter(close);
                near = there.map(|&i| &self.pills[i as usize]).collect();
            }
            near.iter().all(|n| {
                let rel = p - n.pos;
                if rel.dot(n.tangent).abs() > 0.3 + ext(n.tangent) {
                    return true;
                }
                let (half, high) = if mine(n) {
                    crate::supports::WAY_OWN
                } else {
                    crate::supports::WAY
                };
                let (x, y) = (rel.dot(n.tilt.0), rel.dot(n.tilt.1));
                x.abs() >= half + ext(n.tilt.0)
                    || y <= -0.1 - ext(n.tilt.1)
                    || y >= high + ext(n.tilt.1)
            })
        })
    }

    /// Whether a spot of another line lies on the rails of `own`: just before they part or
    /// just after they join.
    fn shares(&self, n: &Pill, own: usize) -> bool {
        let (w, line) = (&self.ways[own], n.line as usize);
        let o = &self.ways[line];
        let near = |e: End, line: usize, s: &dyn Fn() -> f64| matches!(e, End::On(m, t) if m == line && (t - s()).abs() < 45.0);
        // (Looked up only where the lines do meet: it goes through all of `own`.)
        let on_own = || near_s(w, n.pos);
        n.s < 45.0 && near(o.from, own, &on_own)
            || n.s > o.len() - 45.0 && near(o.to, own, &on_own)
            || near(w.from, line, &|| n.s)
            || near(w.to, line, &|| n.s)
    }
}

/// The metre of a line nearest to a point, within a metre or two.
fn near_s(w: &Way, p: DVec3) -> f64 {
    let s = w.samples.iter().step_by(4);
    s.min_by(|a, b| {
        let d = |x: &Sample| x.frame.pos.distance_squared(p);
        d(a).total_cmp(&d(b))
    })
    .map_or(0.0, |s| s.s)
}

impl Around for Rock {
    fn solid(&self, p: DVec3) -> bool {
        self.drawn_solid(p)
    }
    fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3> {
        self.hit_by(from, dir, max, &mut pass::Lately::default())
    }
    fn clear(&self, timber: &Beam) -> bool {
        self.well_clear(timber)
    }
    fn holding(&self) -> Holding {
        Holding::mine()
    }
}

impl Rock {
    fn hit_by(
        &self,
        from: DVec3,
        dir: DVec3,
        max: f64,
        lately: &mut pass::Lately,
    ) -> Option<DVec3> {
        let mut solid = |p: DVec3| self.drawn_solid_by(p, lately);
        if solid(from) {
            return None;
        }
        let step = 0.2;
        let (mut last, mut t) = (0.0, step);
        // Up to where there is nothing but air for certain.
        let mut air = 0.0;
        while t <= max {
            if t >= air {
                air = t + self.air_ahead(from + dir * t, dir);
            }
            if t < air {
                last = t;
                t += step;
                continue;
            }
            if solid(from + dir * t) {
                let (mut a, mut b) = (last, t);
                for _ in 0..8 {
                    let m = (a + b) * 0.5;
                    if solid(from + dir * m) {
                        b = m;
                    } else {
                        a = m;
                    }
                }
                return Some(from + dir * ((a + b) * 0.5));
            }
            last = t;
            t += step;
        }
        None
    }
}

impl Field for Rock {
    fn classify(&self, centre: DVec3, half_diag: f64) -> BlockClass {
        self.all_about(centre, half_diag)
    }
    fn density(&self, p: DVec3) -> f64 {
        if self.corner(round3(p / CELL)) {
            1.0
        } else {
            -1.0
        }
    }
    /// A passage is cut to its own shape, and the floor beside the rails to its plane, not to
    /// the middle of the grid's edges (as `DensityField::bed_plane_cut` in today's tunnels).
    /// Of several cuts, where lines meet or pass another's passage, the one that leaves the
    /// least rock: the others stood in a line's ties (2026-12-26).
    fn exact_cut(&self, a: DVec3, b: DVec3) -> Option<f64> {
        let shape = self.passage_cut(a, b);
        let Some(near) = self.lie.bins.get(&bin((a + b) * 0.5)) else {
            return shape;
        };
        // A line's own: which line, how central, the cut, whether `a` is the end in the air.
        let mut own: [Option<(u32, f64, f64, bool)>; 4] = [None; 4];
        for &i in near {
            let n = &self.pills[i as usize];
            let (va, vb) = (a - n.pos, b - n.pos);
            let z = ((va + vb) * 0.5).dot(n.tangent).abs();
            // (In a bend the pills stand farther apart on the outside. A line inside a passage
            // has the passage's floor.)
            if !n.bed || z > PILL * 0.8 || (shape.is_some() && n.in_passage()) {
                continue;
            }
            let across = va.dot(n.right).abs().max(vb.dot(n.right).abs());
            let (ya, yb) = (va.dot(n.up) - n.floor, vb.dot(n.up) - n.floor);
            if across < BED_PLANE_HALF_WIDTH && (ya > 0.0) != (yb > 0.0) && (ya - yb).abs() > 1e-9 {
                let slot = own.iter_mut().find(|o| o.is_none_or(|o| o.0 == n.line));
                if let Some(slot) = slot.filter(|o| o.is_none_or(|o| z < o.1)) {
                    *slot = Some((n.line, z, (ya / (ya - yb)).clamp(0.0, 1.0), ya > 0.0));
                }
            }
        }
        let own = own.into_iter().flatten();
        own.fold(shape, |cut, (_, _, t, from_air)| match cut {
            Some(cut) if from_air => Some(cut.max(t)),
            Some(cut) => Some(cut.min(t)),
            None => Some(t),
        })
    }
    fn shade(&self, p: DVec3, normal: DVec3) -> [f32; 3] {
        self.colour(p, normal, &|q| Field::density(self, q) > 0.0, CELL)
    }
    fn shade_probed(&self, p: DVec3, n: DVec3, solid: &dyn Fn(DVec3) -> bool) -> [f32; 3] {
        self.colour(p, n, solid, CELL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where nobody asks the rock corner by corner, asking would have said the same: in the
    /// lumps settled as a whole, and in the blocks that the mesher skips. (Layered rock reads
    /// the farthest up and down; the lines out of this chasm leave the box.)
    #[test]
    fn what_is_skipped_is_all_rock_or_all_air() {
        let places = Places::new(8);
        let dug = places.dig((2, 2, 1), &crate::mine::Settings::default());
        let once = Digging {
            rounds: 1,
            ..Digging::default()
        };
        let rock = Rock::new(&places, &dug, &once, Look::LAYERED);
        let plain = rock.far_from_it_all();
        let wrong = crate::camera::par_rows(plain.len(), |l| {
            if plain[l] == Plain::Mixed {
                return 0;
            }
            let [nx, _, nz] = rock.m;
            let wrong = rock.corners(l).filter(|i| {
                let at = DVec3::new(
                    (i % nx) as f64,
                    (i / (nx * nz)) as f64,
                    (i / nx % nz) as f64,
                );
                let there = rock.density(rock.lumps.o + at * CELL) > 0.0;
                there != (plain[l] == Plain::Rock)
            });
            wrong.count()
        });
        let of = |k: Plain| plain.iter().filter(|p| **p == k).count();
        let (stone, air, all) = (of(Plain::Rock), of(Plain::Air), plain.len());
        println!("of {all} lumps {stone} plainly rock and {air} plainly air");
        assert_eq!(wrong.iter().sum::<usize>(), 0);
        assert!(stone > all / 2 && air > 100);

        let (lo, hi) = rock.lumps.bounds();
        let blocks = crate::camera::par_rows(20_000, |i| {
            let mut r = crate::rng::Rng::from_key(mix64(i as u64));
            let mut around =
                |lo: DVec3, hi: DVec3| lo + (hi - lo) * DVec3::new(r.unit(), r.unit(), r.unit());
            let out = DVec3::splat(20.0);
            let mid = around(lo - out, hi + out);
            let reach = [2.8, 5.6, 11.2][i % 3];
            let what = Field::classify(&rock, mid, reach);
            let off = (0..40).any(|_| {
                let p = around(mid - DVec3::splat(reach), mid + DVec3::splat(reach));
                let stone = Field::density(&rock, p) > 0.0;
                p.distance(mid) <= reach && stone == (what == BlockClass::Air)
            });
            (what != BlockClass::Mixed, what != BlockClass::Mixed && off)
        });
        let skipped = blocks.iter().filter(|b| b.0).count();
        let off = blocks.iter().filter(|b| b.1).count();
        println!("of {} blocks {skipped} skipped", blocks.len());
        assert_eq!(off, 0);
        assert!(skipped > blocks.len() / 2);
    }

    /// What is too thin is found by bits, 64 corners at a time: the same as by the length of
    /// every run of rock, one corner after the other.
    #[test]
    fn thin_rock_is_found_as_by_counting() {
        let (nx, nz) = (150, 90);
        let mut met = 0;
        for (seed, share) in [(1, 0.55), (2, 0.8), (3, 0.93), (4, 0.98)] {
            let mut r = crate::rng::Rng::from_key(seed);
            let rock: Vec<bool> = (0..nx * nz).map(|_| r.unit() < share).collect();
            let run = |c: usize, step: usize, at: usize, len: usize| {
                let first = c - at * step;
                let solid = |k: &usize| rock[first + k * step];
                let up = (at..len).take_while(solid).count();
                let down = (0..at).rev().take_while(solid).count();
                if at + up == len || down == at {
                    usize::MAX
                } else {
                    up + down
                }
            };
            for (stout, fin) in [(8, 4), (7, 3), (5, 1)] {
                let thin = |&c: &usize| {
                    let (a, b) = (run(c, 1, c % nx, nx), run(c, nx, c / nx, nz));
                    rock[c] && (a.max(b) < stout || a.min(b) < fin)
                };
                let counted: Vec<usize> = (0..nx * nz).filter(thin).collect();
                assert_eq!(
                    Layer::of([nx, nz], stout, |c| rock[c]).thin(stout, fin),
                    counted
                );
                met += counted.len();
            }
        }
        println!("{met} thin");
        assert!(met > 5000);
    }

    /// All three kinds of rock come up about as often.
    /// A slab hung in the air beside the shaft's upper line at 576 m, all that was left of the
    /// rock between its passage and the next line (`ride-check`, 2026-12-25). (Dug by the rule of
    /// then, round the curves of then: by today's another passage opens there.)
    #[test]
    fn no_sheet_of_rock_hangs_beside_a_passage() {
        use crate::mine::joined::{Joined, Lines};
        let shaft = crate::mine::NAMED.iter().find(|n| n.name == "shaft");
        let shaft = shaft.expect("the shaft that is ridden");
        let set = crate::mine::Settings {
            vary: crate::mine::vary::Vary::NONE,
            ..Default::default()
        };
        let lines = Lines::lay(shaft.seed, &[shaft.id], &set);
        let (lines, _) = lines.expect("a place").ride(shaft.over).expect("a ride");
        let old = Digging::but("old").expect("the rule until 27 December");
        let rock = &Joined::dig(shaft.seed, &lines, &old).parts[0];
        let f = rock.ways[0].at(576.0);
        let (right, up) = level_basis(f.tangent);
        let at = |x: f64, y: f64| f.pos + right * x + up * y;
        let there = |y: f64| (0..=8).any(|k| rock.drawn_solid(at(2.0 + 0.2 * k as f64, y)));
        assert!(!there(2.4) && !there(3.2), "the slab hangs there");
        // The roof it hung from is still there, and carries the line above.
        assert!(there(5.5));
        assert!(rock.held.iter().flatten().all(|h| h.by != By::Nothing));
    }

    /// The niches and steps of a blasted wall came out almost black, in small pieces of rock and
    /// where they meet big ones (`ride-check`, 2026-12-26: cave 537 m, shaft 538 m).
    #[test]
    fn no_black_faces_by_a_passage() {
        use crate::mine::joined::{Joined, Lines};
        let cave = crate::mine::NAMED.iter().find(|n| n.name == "cave");
        let cave = cave.expect("the cave that is ridden");
        let lines = Lines::lay(cave.seed, &[cave.id], &crate::mine::Settings::default());
        let (lines, _) = lines.expect("a place").ride(cave.over).expect("a ride");
        let rock = &Joined::dig(cave.seed, &lines, &Digging::default()).parts[0];
        // As dark as a face may be, of the darker of what it can be made of, rock or dirt. (Each
        // face is a little lighter or darker by chance, and its middle is known to a hair only.)
        let paint = DensityParams::default();
        let chance = (1.0 - paint.color_jitter) / (1.0 + paint.color_jitter);
        let least = ((1.0 - paint.ao_strength * DARKEST) * chance) as f32 - 0.01;
        let (mut looked, mut black) = (0, 0);
        for d in rock.drawn(|_| ()) {
            let colours = d.mesh.colors.iter().step_by(3);
            for (t, colour) in d.faces().zip(colours) {
                let p = (t[0] + t[1] + t[2]) / 3.0;
                if rock.openings(p).next().is_none() {
                    continue;
                }
                let bare = [DVec3::X, DVec3::Y].map(|n| rock.paint.shade_at(p, n, 0.0, None));
                let light = |c: [f32; 3]| c.iter().sum::<f32>();
                looked += 1;
                black += usize::from(light(*colour) < least * light(bare[0]).min(light(bare[1])));
            }
        }
        println!("{black} black of {looked}");
        assert!(looked > 100_000);
        assert_eq!(black, 0);
    }

    #[test]
    fn every_kind_of_rock_comes_up() {
        let mut met = [0usize; 3];
        for i in 0..16_384i64 {
            let kind = Look::of(i as u64 / 64, (i % 4 * 5, i / 4 % 4 * 5, i / 16 % 4 * 5));
            met[Look::ALL.iter().position(|l| *l == kind).unwrap()] += 1;
        }
        let share = met.map(|m| 100 * m / 16_384);
        println!("shares {share:?}");
        assert!(share.iter().all(|s| (22..=45).contains(s)), "{share:?}");
    }

    /// Along a ride several places on end share one kind of rock.
    #[test]
    fn the_kind_of_rock_holds_for_a_stretch_of_the_mine() {
        let places = Places::new(3);
        let (mut met, mut stretches) = (0usize, 0usize);
        for ride in 0..18i64 {
            let mut id: Id = (ride % 5 * 3, ride / 5 * 3, 0);
            let mut last = None;
            for step in 0..12u64 {
                let kind = Look::of(places.seed, id);
                met += 1;
                stretches += usize::from(last != Some(kind));
                last = Some(kind);
                let doors = places.doors_of(id);
                let down: Vec<Id> = (doors.iter().filter(|d| d.upper == id))
                    .map(|d| d.lower)
                    .collect();
                id = down[mix64((ride as u64) << 8 ^ step) as usize % down.len()];
            }
        }
        let on_end = met as f64 / stretches as f64;
        println!("{on_end:.1} places on end");
        assert!((3.0..=8.0).contains(&on_end), "{on_end} places on end");
    }
}
