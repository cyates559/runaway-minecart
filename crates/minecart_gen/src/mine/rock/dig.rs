//! The hollows of a place, dug last (round `mine-2`): rock in lumps of 4 m, taken away from
//! the middle of the tangle outwards, each only if every track keeps something to stand on,
//! the rock round it hangs together and no string or spike is left. After the test mine's
//! `dig.rs` (`notes/rounds/places`).

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering};

use glam::DVec3;

use super::shape::Shape;
use super::Way;
use crate::camera::par_rows;
use crate::maths::len2;
use crate::mine::{Cell, Dug, End, Places};

/// A lump's side, metres, and how many lie across and up.
pub const LUMP: f64 = 4.0;
pub const NX: usize = 74;
pub const NY: usize = 46;
const NN: usize = NX * NX * NY;
/// Lumps of rock between a passage and the track over it.
const CROWN: usize = 2;
/// The tracks are read this often, metres.
pub const EVERY: f64 = 2.5;

/// Stretches of a line, metres along it.
pub type Stretches = Vec<(f64, f64)>;

/// What digging goes by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Digging {
    /// The deepest floor a trestle stands on, metres under the rails.
    pub tall: f64,
    /// Rock this close under the rails is ground: a bed is built up on it.
    pub bed: f64,
    /// Rock that carries a track goes on down below it this far.
    pub foot: f64,
    /// The farthest wall that holds a track.
    pub wall: f64,
    /// The longest gap on a straight and in a bend that a bridge crosses.
    pub gap: (f64, f64),
    /// How far out a cavern and tunnel ground are dug: 60 is the place's outline, and the rest
    /// grows round the tangle. At 110 a cavern looks big from the cart for nearly half of a
    /// ride, at 62 for some 28 percent of its track.
    pub out: f64,
    /// The same for a shaft and a chasm. Their walls are what tells them from a cavern: at 110
    /// over half of what was dug lay outside their outline, and the user could no longer tell
    /// one from the other from the cart (2026-12-24).
    pub walled: f64,
    /// The middle of a shaft or a chasm is dug out first, up to here (1 is the outline): what
    /// a track needs of it stays as a pillar from the floor up.
    pub core: f64,
    /// How far a side crack goes along with a line that leaves a chasm, metres.
    pub along: f64,
    /// How far a shaft and a chasm go on past their own height, up and down, closing in: no
    /// flat floor and no roof to be seen.
    pub tail: f64,
    /// How far behind a shaft's winding tracks its wall stands, metres: within reach of the
    /// brackets. At 8 the ground had to stay under them, 16 m deep, in front of lower tracks.
    pub behind: f64,
    /// Rock over a track is this thick, metres, or there is none: thinner rock that carries
    /// nothing is taken away. 0: nobody looks.
    pub roof: f64,
    /// The same once the lumps are made into a surface, metres.
    pub trim: f64,
    /// The most rock face, square metres.
    pub face: f64,
    /// How often it is dug at most, each time with the ground left where nothing held.
    pub rounds: usize,
    /// The passages are rough: natural holes, blasted tunnels, rock that falls back between the
    /// timber sets (round `tunnel-shapes`). Else the plain pipes and boxes, to compare with.
    pub rough: bool,
    /// (Round `rock-support`, to look at only.) As if no track needed any rock: the place's own
    /// floor and walls.
    pub bare: bool,
    /// Timber on rock ([`super::bank`]; the user, 2026-12-27): the place's own floor and walls,
    /// and rock for a track only as the next three say, not dug round what the tracks need.
    /// Below 0: dug round that, as it was until then.
    /// Such rock stands at most so high over the place's own floor, metres,
    pub bank: f64,
    /// ends so far under the rails (0: they lie on it; else timber stands on it),
    pub top: f64,
    /// and goes out so far for every metre down.
    pub slope: f64,
    /// Where another track runs under the middle, rock comes up beside that one too.
    pub feet: bool,
    /// How much the seed has to say in the three above, 0 to 1 ([`super::bank`]).
    pub vary: f64,
}

impl Default for Digging {
    /// What the game digs by. (To compare: as `MINECART_ROCK_RULE` says, `vary=0`, or `old` for
    /// the rule until 27 December 2026.)
    fn default() -> Self {
        static RULE: std::sync::OnceLock<Digging> = std::sync::OnceLock::new();
        *RULE.get_or_init(|| {
            let words = std::env::var("MINECART_ROCK_RULE").unwrap_or_default();
            Self::changed(Self::timber_on_rock(), &words).expect("MINECART_ROCK_RULE: old,vary=0")
        })
    }
}

impl Digging {
    /// Rock up to 10 m under the rails, higher and lower, steeper and flatter by the seed, and
    /// timber on it (round `rock-support`).
    fn timber_on_rock() -> Self {
        Self {
            // (Higher than any hall.)
            bank: 199.0,
            top: 10.0,
            slope: 0.5,
            feet: true,
            vary: 1.0,
            // (One for each step of `bank::MORE`.)
            rounds: 8,
            ..Self::round_the_tracks()
        }
    }
    /// The rule until 27 December 2026: the hall is dug as far as every track keeps something to
    /// stand on, and rock up to the rails stays where nothing else held.
    fn round_the_tracks() -> Self {
        Self {
            tall: 16.0,
            bed: 4.2,
            foot: 16.0,
            wall: 6.5,
            gap: (36.0, 13.0),
            out: 110.0,
            walled: 66.0,
            core: 0.85,
            along: 110.0,
            tail: 24.0,
            behind: 3.5,
            roof: 16.0,
            trim: 16.0,
            face: 200_000.0,
            rounds: 6,
            rough: true,
            bare: false,
            bank: -1.0,
            top: 0.0,
            slope: 1.0,
            feet: false,
            vary: 0.0,
        }
    }
}

impl Digging {
    /// As by default but for what `words` say: `out=62,tail=0`; `old` first for the rule until
    /// 27 December 2026. For the tools.
    pub fn but(words: &str) -> Option<Self> {
        Self::changed(Self::default(), words)
    }
    fn changed(mut d: Self, words: &str) -> Option<Self> {
        for word in words.split(',').filter(|w| !w.is_empty()) {
            if word == "old" {
                d = Self::round_the_tracks();
                continue;
            }
            let (name, v) = word.split_once('=')?;
            let v: f64 = v.parse().ok()?;
            let one = match name {
                "tall" => &mut d.tall,
                "bed" => &mut d.bed,
                "foot" => &mut d.foot,
                "wall" => &mut d.wall,
                "out" => &mut d.out,
                "walled" => &mut d.walled,
                "core" => &mut d.core,
                "along" => &mut d.along,
                "tail" => &mut d.tail,
                "behind" => &mut d.behind,
                "roof" => &mut d.roof,
                "trim" => &mut d.trim,
                "face" => &mut d.face,
                "bank" => &mut d.bank,
                "top" => &mut d.top,
                "slope" => &mut d.slope,
                "vary" => &mut d.vary,
                "feet" => {
                    d.feet = v > 0.0;
                    continue;
                }
                "rounds" => {
                    d.rounds = v as usize;
                    continue;
                }
                _ => return None,
            };
            *one = v;
        }
        Some(d)
    }
}

/// What a spot of track stands on, by the lumps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    Ground,
    Wall,
    Trestle,
    /// Nothing under it: a bridge, if the gap is short enough.
    Gap,
}

/// A spot of a line as the digging reads it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    pub(super) p: DVec3,
    /// Its right, level.
    pub(super) r: [f64; 2],
    bends: bool,
    /// There are no rails here: a jump's gap.
    pub(super) bare: bool,
    /// The supports found nothing to stand on here: the ground stays.
    pub(super) kept: bool,
    /// They found nothing again: a pier of rock stays.
    pub(super) pier: bool,
    /// How many rounds they found nothing.
    pub(super) failed: usize,
}

#[derive(Clone)]
pub struct Lumps {
    /// The low corner.
    pub o: DVec3,
    pub solid: Vec<bool>,
    /// A line's own drift.
    pub cut: Vec<bool>,
    /// The hollow, with the drifts it has reached.
    open: Vec<bool>,
    pub held: Vec<Vec<Hold>>,
    /// Whether a spot stands on a pier of rock left for it.
    pub piers: Vec<Vec<bool>>,
    /// Square metres of rock face, and spots that nothing holds.
    pub face: f64,
    pub unheld: usize,
    /// (Round `rock-support`.) Why the rock right under a spot that lies on ground was left:
    /// see [`Stays`].
    pub stays: Vec<Vec<Stays>>,
}

/// Why the first lump of rock under a spot was not dug (round `rock-support`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stays {
    /// It does not lie on ground, or no rock is close under it.
    No,
    /// It lies outside what may be dug.
    Outside,
    /// A pier put there because the supports found nothing.
    Pier,
    /// The digging stopped at the most rock face.
    Face,
    /// The rock beside it would come apart.
    Joined,
    /// A spot keeps its ground because the supports found nothing.
    Kept,
    /// A track over it would be held by nothing.
    Falls,
    /// Nothing stands against it.
    Nothing,
}

pub(super) fn id(x: usize, y: usize, z: usize) -> usize {
    (y * NX + z) * NX + x
}
pub(super) fn at(i: usize) -> (usize, usize, usize) {
    (i % NX, i / (NX * NX), (i / NX) % NX)
}

/// The lump a spot lies in, of a box whose low corner is `o`.
pub(super) fn find_in(o: DVec3, p: DVec3) -> Option<usize> {
    let q = ((p - o) / LUMP).floor();
    let inside = q.min_element() >= 0.0 && q.x < NX as f64 && q.z < NX as f64 && q.y < NY as f64;
    inside.then(|| id(q.x as usize, q.y as usize, q.z as usize))
}

impl Lumps {
    /// The box the lumps fill.
    pub fn bounds(&self) -> (DVec3, DVec3) {
        let size = DVec3::new(NX as f64, NY as f64, NX as f64) * LUMP;
        (self.o, self.o + size)
    }
    fn find(&self, p: DVec3) -> Option<usize> {
        find_in(self.o, p)
    }
    /// A lump's middle.
    pub fn mid(&self, i: usize) -> DVec3 {
        let (x, y, z) = at(i);
        self.o + DVec3::new(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5) * LUMP
    }
    /// The six lumps beside one, as far as the box goes.
    pub(super) fn beside(i: usize) -> impl Iterator<Item = usize> {
        let (x, y, z) = at(i);
        [
            (x > 0).then(|| i - 1),
            (x + 1 < NX).then(|| i + 1),
            (z > 0).then(|| i - NX),
            (z + 1 < NX).then(|| i + NX),
            (y > 0).then(|| i - NX * NX),
            (y + 1 < NY).then(|| i + NX * NX),
        ]
        .into_iter()
        .flatten()
    }
    /// Whether a lump is part of the hollow.
    pub(super) fn hollow(&self, i: usize) -> bool {
        self.open[i]
    }
    /// What is hollow, once all is dug. A line's own drift is only where the hollow has reached
    /// it: open on two sides, or with rock over it that is thinner than `roof` (a drift with
    /// the open cave right over it came out as a slab one lump thick over the track).
    pub(super) fn open_up(&mut self, roof: f64) {
        let dug = |i: usize| !self.solid[i] && !self.cut[i];
        let thin = |i: usize| {
            let over = (1..NY - at(i).1).map(|k| i + k * NX * NX);
            let rock = |i: &usize| self.solid[*i] || self.cut[*i];
            let mut over = over.take((roof / LUMP) as usize);
            over.any(|i| !rock(&i))
        };
        self.open = (0..NN)
            .map(|i| {
                dug(i)
                    || !self.solid[i]
                        && (Self::beside(i).filter(|&j| dug(j)).count() >= 2 || thin(i))
            })
            .collect();
    }
    /// Whether there is any hollow within two lumps of one.
    pub(super) fn hollow_near(&self, i: usize) -> bool {
        let (x, y, z) = at(i);
        let about = |v: usize, n: usize| v.saturating_sub(2)..(v + 3).min(n);
        about(y, NY).any(|y| about(z, NX).any(|z| about(x, NX).any(|x| self.hollow(id(x, y, z)))))
    }
    /// (Round `rock-support`.) Lumps of rock that hang down into the hollow with a flat cut-off
    /// underside: small, dug under for 8 m and more, and dug round for the most part. Not those
    /// that a track lies on.
    pub fn hanging(&self) -> Vec<Vec<usize>> {
        const MOST: usize = 16;
        let level = NX * NX;
        let dug = |i: usize| !self.solid[i];
        let under = |i: usize| {
            let (x, y, z) = at(i);
            let edge = |v: usize| v == 0 || v + 1 == NX;
            y >= 2 && !edge(x) && !edge(z) && self.solid[i] && dug(i - level) && dug(i - 2 * level)
        };
        let mut seen = vec![false; NN];
        let mut out = Vec::new();
        for i in (0..NN).filter(|&i| under(i)) {
            if seen[i] {
                continue;
            }
            seen[i] = true;
            let (mut all, mut k) = (vec![i], 0);
            let (mut free, mut joined) = (0, 0);
            while k < all.len() {
                let i = all[k];
                k += 1;
                for j in [i - 1, i + 1, i - NX, i + NX] {
                    if under(j) {
                        if !seen[j] {
                            seen[j] = true;
                            all.push(j);
                        }
                    } else if self.solid[j] {
                        joined += 1;
                    } else {
                        free += 1;
                    }
                }
            }
            let track = |i: &usize| (1..5).any(|k| self.cut.get(i + k * level) == Some(&true));
            if all.len() <= MOST && free >= 2 * joined && !all.iter().any(track) {
                out.push(all);
            }
        }
        out
    }
    fn open_beside(&self, i: usize) -> usize {
        Self::beside(i).filter(|&j| !self.solid[j]).count()
    }
    /// Whether the rock beside a lump stays joined round it when it goes, within the 27 about.
    fn hangs_together(&self, i: usize) -> bool {
        let (x, y, z) = at(i);
        let mut s = [true; 27];
        for (k, s) in s.iter_mut().enumerate() {
            let (a, b, c) = (x + k % 3, y + k / 9, z + (k / 3) % 3);
            if (1..=NX).contains(&a) && (1..=NY).contains(&b) && (1..=NX).contains(&c) {
                *s = self.solid[id(a - 1, b - 1, c - 1)];
            }
        }
        s[13] = false;
        let six = [12usize, 14, 10, 16, 4, 22];
        let Some(&first) = six.iter().find(|&&k| s[k]) else {
            return true;
        };
        let mut seen = [false; 27];
        let mut todo = vec![first];
        seen[first] = true;
        while let Some(k) = todo.pop() {
            let steps = [
                (!k.is_multiple_of(3)).then(|| k - 1),
                (k % 3 < 2).then(|| k + 1),
                ((k / 3) % 3 > 0).then(|| k - 3),
                ((k / 3) % 3 < 2).then(|| k + 3),
                (k >= 9).then(|| k - 9),
                (k < 18).then(|| k + 9),
            ];
            for j in steps.into_iter().flatten() {
                if s[j] && !seen[j] {
                    seen[j] = true;
                    todo.push(j);
                }
            }
        }
        six.iter().all(|&k| !s[k] || seen[k])
    }
    /// What was left standing of a place's middle (`core`): a piece that is joined to nothing
    /// outside it goes on down to the floor, as a pillar.
    fn stand_pillars(&mut self, core: &[usize], taken: &mut [bool]) {
        let inside: BTreeSet<usize> = core.iter().copied().collect();
        let mut seen = vec![false; NN];
        for &i in core {
            if !self.solid[i] || seen[i] {
                continue;
            }
            let (mut piece, mut joined) = (vec![i], false);
            seen[i] = true;
            let mut k = 0;
            while k < piece.len() {
                for j in Self::beside(piece[k]).filter(|&j| self.solid[j]) {
                    if !inside.contains(&j) {
                        joined = true;
                    } else if !seen[j] {
                        seen[j] = true;
                        piece.push(j);
                    }
                }
                k += 1;
            }
            if joined {
                continue;
            }
            for mut i in piece {
                while i >= NX * NX {
                    i -= NX * NX;
                    if self.solid[i] && !inside.contains(&i) {
                        break;
                    }
                    // (A line that passes below runs through it in its own drift.)
                    if !self.cut[i] {
                        self.solid[i] = true;
                        taken[i] = false;
                    }
                }
            }
        }
    }
    /// The lumps of the first rock over a spot of track, `aside` metres to its right, that is
    /// thinner than `roof`; empty where it is open or thick. Another line's own drift through
    /// it is no end of it, if there is a lump of rock between the two. `from`: how far up to
    /// begin, in lumps.
    fn thin_over(&self, s: &Spot, aside: f64, from: usize, roof: f64) -> Vec<usize> {
        let p = s.p + DVec3::new(aside * s.r[0], 4.0, aside * s.r[1]);
        let Some(i) = self.find(p) else {
            return Vec::new();
        };
        let up = |k: usize| i + k * NX * NX;
        let end = NY - at(i).1;
        let Some(first) = (from..end).find(|&k| self.solid[up(k)]) else {
            return Vec::new();
        };
        let passage = |j: usize| self.cut[j] && self.open_beside(j) <= 2;
        // Inside a mass of rock two lumps are enough of a crown under what runs above.
        let dug = |j: usize| !self.solid[j] && !self.cut[j];
        let shut = |j: usize| !Self::beside(j).any(dug);
        if shut(i) {
            let over = (first..end).find(|&k| !self.solid[up(k)]);
            if over.is_some_and(|k| self.cut[up(k)] && k - first >= CROWN) {
                return Vec::new();
            }
        }
        let top = (first..end).find(|&k| !self.solid[up(k)] && !passage(up(k)));
        match top {
            Some(top) if ((top - first) as f64) * LUMP < roof => {
                (first..top).map(up).filter(|&j| self.solid[j]).collect()
            }
            _ => Vec::new(),
        }
    }
    /// Whether a lump is part of rock two lumps thick every way.
    fn stout(&self, i: usize) -> bool {
        let (x, y, z) = at(i);
        (0..8).any(|k| {
            let (a, b, c) = (x + (k & 1), y + ((k >> 1) & 1), z + (k >> 2));
            if a == 0 || b == 0 || c == 0 || a >= NX || b >= NY || c >= NX {
                return true;
            }
            (0..8).all(|j| self.solid[id(a - (j & 1), b - ((j >> 1) & 1), c - (j >> 2))])
        })
    }

    /// The lumps that are looked at for what holds a spot ([`Lumps::hold`]).
    pub(super) fn looks(&self, s: &Spot, d: &Digging) -> Looks {
        let at = |across: f64, down: f64| {
            let p = s.p + DVec3::new(across * s.r[0], -down, across * s.r[1]);
            self.find(p).map_or(OUTSIDE, |i| i as u32)
        };
        let deepest = (d.tall + 1.5 + STAND.max(d.foot)) as usize + 2;
        let mut walls = Vec::new();
        for side in [1.0, -1.0] {
            for w in [4.0, d.wall] {
                for w in [w, w + LUMP] {
                    walls.extend(WALL.map(|down| (at(side * w, down), down)));
                }
            }
        }
        Looks {
            under: [0.0, 4.0, -4.0].map(|x| (0..=deepest).map(|k| at(x, k as f64)).collect()),
            walls,
            legs: [1.0, -1.0].map(|side| {
                let one = |k: usize| {
                    let t = 0.5 * k as f64;
                    at(side * (0.9 + 0.16 * t), 0.7 + t)
                };
                (0..=(2.0 * d.tall + 4.0) as usize).map(one).collect()
            }),
        }
    }

    /// What holds a spot; `below`: how far under it another line runs in its legs' way (0: none).
    pub(super) fn hold(&self, s: &Spot, looks: &Looks, below: f64, d: &Digging) -> Hold {
        if s.bare {
            return Hold::Ground;
        }
        let rock = |i: u32, down: f64| {
            let j = i as usize;
            // A line's own drift well under a track is no hole in what carries it.
            i == OUTSIDE || self.solid[j] || (self.cut[j] && down > 4.0 && self.open_beside(j) <= 2)
        };
        let under = |x: usize, k: usize| rock(looks.under[x][k], k as f64);
        let floor = (1..=(d.tall + 1.5) as usize).find(|&k| under(0, k));
        // (From a whole metre on, every other one.)
        let down = |x: usize, from: usize, to: f64| {
            let n = ((to - from as f64) / 2.0).ceil().max(0.0) as usize;
            (0..n).all(|k| under(x, from + 2 * k))
        };
        if let Some(floor) = floor.filter(|&f| (f as f64) < d.bed) {
            let beside = |x: usize| down(x, floor.max(2), d.foot);
            if down(0, floor, d.foot) && (beside(1) || beside(2)) {
                return Hold::Ground;
            }
        }
        // (A wall is thick: all that is looked at of it is rock.)
        let mut walls = looks.walls.chunks(2 * WALL.len());
        if walls.any(|w| w.iter().all(|&(i, down)| rock(i, down))) {
            return Hold::Wall;
        }
        let Some(floor) = floor else {
            return Hold::Gap;
        };
        let leg = |side: usize| {
            let found = looks.legs[side]
                .iter()
                .enumerate()
                .skip(1)
                .find(|(_, &i)| i == OUTSIDE || self.solid[i as usize]);
            found.map_or(f64::INFINITY, |(k, _)| 0.5 * k as f64 + 0.7)
        };
        let deep = leg(0).max(leg(1));
        let ground = floor as f64;
        let free = below <= 0.0 || below >= ground.max(deep) + 2.0;
        if ground <= d.tall && deep <= d.tall + 2.0 && down(0, floor, ground + STAND) && free {
            return Hold::Trestle;
        }
        Hold::Gap
    }

    /// Every lump that has a say in what holds a spot.
    fn asked(&self, s: &Spot, d: &Digging) -> Vec<usize> {
        let mut out: Vec<usize> = Vec::new();
        let mut add = |across: f64, down: f64| {
            let p = s.p + DVec3::new(across * s.r[0], -down, across * s.r[1]);
            let Some(i) = self.find(p) else { return };
            if !out.contains(&i) {
                out.push(i);
            }
            if self.cut[i] {
                out.extend(Self::beside(i));
            }
        };
        for k in 1..=(d.tall + 8.5) as usize {
            add(0.0, k as f64);
        }
        for side in [1.0, -1.0] {
            for k in 1..=(2.0 * d.tall + 4.0) as usize {
                let t = 0.5 * k as f64;
                add(side * (0.9 + 0.16 * t), 0.7 + t);
            }
            for k in 1..=(d.foot + 4.0) as usize {
                add(side * 4.0, k as f64);
            }
            for w in [4.0, d.wall, 8.0, d.wall + 4.0] {
                for k in WALL {
                    add(side * w, k);
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// The lumps that say what holds a spot, [`OUTSIDE`] for none.
pub(super) struct Looks {
    /// Under its middle and 4 m to its right and left, a metre each.
    under: [Vec<u32>; 3],
    /// Of its four walls, one after the other, and how far under it.
    walls: Vec<(u32, f64)>,
    /// Where its right and its left leg pass, half a metre each.
    legs: [Vec<u32>; 2],
}

/// Where a wall that carries a track is looked at, metres under the rails.
const WALL: [f64; 3] = [0.5, 4.5, 8.5];
/// How far down the rock under a trestle's foot goes, metres.
const STAND: f64 = 7.0;

/// Outside the box it is rock.
const OUTSIDE: u32 = u32::MAX;

/// Whether a stretch nothing stands under is short enough for a bridge.
fn crossed(line: &[Spot], held: &[Hold], i: usize, d: &Digging) -> bool {
    let (mut a, mut b) = (i, i);
    while a > 0 && held[a - 1] == Hold::Gap {
        a -= 1;
    }
    while b + 1 < held.len() && held[b + 1] == Hold::Gap {
        b += 1;
    }
    let len = (b - a + 2) as f64 * EVERY;
    len <= if line[a..=b].iter().any(|s| s.bends) {
        d.gap.1
    } else {
        d.gap.0
    }
}

/// How far under every spot another line runs in the way of its legs (0: none).
pub(super) fn below(lines: &[Vec<Spot>], ways: &[Way]) -> Vec<Vec<f64>> {
    let joined = |n: usize, i: usize, m: usize, j: usize| {
        let near = |e: End, line: usize, at: usize| matches!(e, End::On(x, s) if x == line && ((s / EVERY) as i64 - at as i64).abs() < 11);
        let ends = |n: usize, i: usize, m: usize, j: usize| {
            (near(ways[n].from, m, j) && i < 11)
                || (near(ways[n].to, m, j) && i + 11 > lines[n].len())
        };
        ends(n, i, m, j) || ends(m, j, n, i)
    };
    let one = |n: usize, i: usize| {
        let s = &lines[n][i];
        let mut least = 0.0f64;
        for (m, o) in lines.iter().enumerate() {
            for (j, o) in o.iter().enumerate() {
                let v = s.p - o.p;
                if v.y <= 0.4 || v.y >= 40.0 || v.x.abs() > 8.0 || v.z.abs() > 8.0 {
                    continue;
                }
                let across = (v.x * s.r[0] + v.z * s.r[1]).abs();
                let along = (v.x * s.r[1] - v.z * s.r[0]).abs();
                let own = m == n && i.abs_diff(j) < 10;
                if along < 2.9
                    && across < 2.9 + 0.16 * v.y.min(20.0)
                    && (least == 0.0 || v.y < least)
                    && !own
                    && !joined(n, i, m, j)
                {
                    least = v.y;
                }
            }
        }
        least
    };
    (0..lines.len())
        .map(|n| (0..lines[n].len()).map(|i| one(n, i)).collect())
        .collect()
}

/// The spots of every line. `kept`: the stretches of each line that stay on the ground, metres
/// along it; `piers`: those that get a pier of rock.
fn spots(ways: &[Way], kept: &[Stretches], piers: &[Stretches]) -> Vec<Vec<Spot>> {
    let one = |(n, w): (usize, &Way)| {
        let spot = |i: usize| {
            let s = i as f64 * EVERY;
            let f = w.at(s);
            let l = len2(f.tangent.x, f.tangent.z).max(1e-9);
            let on = |g: &[(f64, f64)]| g.iter().any(|g| s > g.0 && s < g.1);
            Spot {
                p: f.pos,
                r: [-f.tangent.z / l, f.tangent.x / l],
                bends: f.curvature.length() > 1e-6,
                bare: on(&w.gaps),
                kept: kept.get(n).is_some_and(|k| on(k)),
                pier: piers.get(n).is_some_and(|k| on(k)),
                failed: (kept.get(n))
                    .map_or(0, |k| k.iter().filter(|g| s > g.0 && s < g.1).count()),
            }
        };
        (0..=(w.len() / EVERY) as usize).map(spot).collect()
    };
    ways.iter().enumerate().map(one).collect()
}

/// Solid rock with every line in its own drift.
fn drifts(cell: &Cell, lines: &[Vec<Spot>]) -> Lumps {
    let snap = |v: f64, n: usize| ((v / LUMP).floor() - n as f64 * 0.5) * LUMP;
    let mut rock = Lumps {
        o: DVec3::new(snap(cell.c.x, NX), snap(cell.c.y, NY), snap(cell.c.z, NX)),
        solid: vec![true; NN],
        cut: vec![false; NN],
        open: Vec::new(),
        held: Vec::new(),
        piers: Vec::new(),
        face: 0.0,
        unheld: 0,
        stays: Vec::new(),
    };
    // Every line in its own drift.
    for s in lines.iter().flatten() {
        for up in [1.5, 4.0] {
            if let Some(i) = rock.find(s.p + DVec3::Y * up) {
                rock.solid[i] = false;
                rock.cut[i] = true;
            }
        }
    }
    rock
}

/// The lumps a place may be dug from, in the order they are taken: first the middle of a shaft
/// or a chasm, then the rest from the middle outwards. The same however often it is dug.
pub struct Order {
    core: Vec<usize>,
    rest: Vec<usize>,
    /// (Round `rock-support`.) The hall alone, dug once for all rounds.
    pub(super) alone: std::sync::OnceLock<Lumps>,
    /// How much farther a bank reaches at each lump ([`super::bank`]), once it was asked: the
    /// banks of a track lie over each other, and every round asks again.
    reach: Vec<AtomicU64>,
}
/// In [`Order::reach`]: nobody asked yet. (No number is it: it stands for none.)
const UNASKED: u64 = u64::MAX;

impl Order {
    pub fn of(places: &Places, dug: &Dug, ways: &[Way], d: &Digging) -> Self {
        let (cell, layers) = (&*places.cell(dug.id), &places.layers);
        let lines = spots(ways, &[], &[]);
        let rock = drifts(cell, &lines);
        let shape = Shape::of(dug, ways, &lines, d, places.seed);
        let out = if shape.walled { d.walled } else { d.out };
        let mids: Vec<(DVec3, usize, usize)> = lines
            .iter()
            .enumerate()
            .flat_map(|(n, l)| {
                let up = DVec3::Y * 1.5;
                l.iter()
                    .enumerate()
                    .step_by(2)
                    .map(move |(i, s)| (s.p + up, n, i))
            })
            .collect();
        // Whether a lump may go, whether it lies in the middle, and when it is its turn.
        let one = |i: usize| -> Option<(bool, f64)> {
            let q = rock.mid(i);
            // (Towards the next place a shape only closes in, so most lumps need not ask.)
            if shape.deep(q, f64::INFINITY) > 1.8 {
                return None;
            }
            let room = layers.rock_room(cell, q);
            let deep = shape.deep(q, room);
            if deep > 1.8 || room < 0.0 {
                return None;
            }
            let far = |s: DVec3| {
                let v = s - q;
                (v.x * v.x + v.z * v.z + v.y * v.y * 1.5625).sqrt()
            };
            let mut d1 = (f64::INFINITY, 0, 0);
            for &(s, n, j) in &mids {
                let v = far(s);
                if v < d1.0 {
                    d1 = (v, n, j);
                }
            }
            if d1.0 > 45.0 {
                return None;
            }
            // Where another line, or this one farther on, runs close by, it is dug the sooner.
            let mut d2 = 60.0f64;
            for &(s, n, j) in mids.iter().filter(|_| !shape.walled) {
                let own = n == d1.1;
                if own && (j as f64 - d1.2 as f64).abs() * EVERY < 70.0 {
                    continue;
                }
                d2 = d2.min(far(s) * if own { 1.15 } else { 1.0 });
            }
            let crowd = if shape.walled { 0.0 } else { 0.25 * d2 };
            let r = 60.0 * shape.strayed(deep, q, d1.0) + crowd;
            let core = shape.in_core(q, room);
            (core || r < out || (shape.walled && deep < d.core)).then_some((core, r))
        };
        let layers = par_rows(NY, |y| {
            (y * NX * NX..(y + 1) * NX * NX)
                .filter(|&i| rock.solid[i])
                .filter_map(|i| one(i).map(|(core, r)| (core, r, i)))
                .collect::<Vec<_>>()
        });
        let mut all: Vec<(bool, f64, usize)> = layers.into_iter().flatten().collect();
        all.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.2.cmp(&b.2)));
        let of = |core: bool| all.iter().filter(|l| l.0 == core).map(|l| l.2).collect();
        Self {
            core: of(true),
            alone: std::sync::OnceLock::new(),
            rest: of(false),
            reach: (0..NN).map(|_| AtomicU64::new(UNASKED)).collect(),
        }
    }

    pub(super) fn reach(&self, lump: usize, ask: impl FnOnce() -> f64) -> f64 {
        let own = &self.reach[lump];
        match own.load(Ordering::Relaxed) {
            UNASKED => {
                let v = ask();
                own.store(v.to_bits(), Ordering::Relaxed);
                v
            }
            v => f64::from_bits(v),
        }
    }
}

/// The hollows of a place round its lines. `kept`, `piers`: see [`spots`].
pub fn dig(
    places: &Places,
    dug: &Dug,
    ways: &[Way],
    order: &Order,
    (kept, piers): (&[Stretches], &[Stretches]),
    d: &Digging,
) -> Lumps {
    let lines = spots(ways, kept, piers);
    if d.bank >= 0.0 && !d.bare {
        return super::bank::banked(places, dug, ways, order, &lines, d);
    }
    let mut rock = drifts(&places.cell(dug.id), &lines);
    // Where the supports found nothing, a pier of rock stays under the rails; a line that
    // passes below runs through it in its own drift.
    rock.piers = lines
        .iter()
        .map(|l| l.iter().map(|s| s.pier).collect())
        .collect();
    let mut pier = vec![false; NN];
    for s in lines.iter().flatten().filter(|s| s.pier) {
        for across in [-4.0, 0.0, 4.0] {
            for down in 1..=d.foot as usize {
                let v = DVec3::new(across * s.r[0], -(down as f64), across * s.r[1]);
                if let Some(i) = rock.find(s.p + v) {
                    pier[i] = true;
                }
            }
        }
    }
    let mut taken = vec![false; NN];
    let mut asks: Vec<Vec<(u16, u16)>> = vec![Vec::new(); NN];
    for (n, l) in lines.iter().enumerate().filter(|_| !d.bare) {
        for (i, s) in l.iter().enumerate() {
            for v in rock.asked(s, d) {
                asks[v].push((n as u16, i as u16));
            }
        }
    }
    let below = below(&lines, ways);
    let look = |l: &Vec<Spot>| l.iter().map(|s| rock.looks(s, d)).collect::<Vec<_>>();
    let looks: Vec<Vec<Looks>> = lines.iter().map(look).collect();
    let hold =
        |rock: &Lumps, n: usize, j: usize| rock.hold(&lines[n][j], &looks[n][j], below[n][j], d);
    let hold_all = |rock: &Lumps| -> Vec<Vec<Hold>> {
        let one = |n: usize| (0..lines[n].len()).map(|j| hold(rock, n, j)).collect();
        (0..lines.len()).map(one).collect()
    };
    rock.held = hold_all(&rock);

    // Takes a lump if every track it has a say in stays held; puts it back if not.
    let take = |rock: &mut Lumps, i: usize| -> bool {
        if pier[i] {
            return false;
        }
        rock.solid[i] = false;
        let mut was: Vec<(usize, usize, Hold)> = Vec::new();
        let mut lost = false;
        for &(n, j) in &asks[i] {
            let (n, j) = (n as usize, j as usize);
            let h = hold(rock, n, j);
            lost |= lines[n][j].kept && h != Hold::Ground && rock.held[n][j] == Hold::Ground;
            if h != rock.held[n][j] {
                was.push((n, j, rock.held[n][j]));
                rock.held[n][j] = h;
            }
        }
        let falls = lost
            || was.iter().any(|&(n, j, _)| {
                rock.held[n][j] == Hold::Gap && !crossed(&lines[n], &rock.held[n], j, d)
            });
        if falls {
            for (n, j, h) in was {
                rock.held[n][j] = h;
            }
            rock.solid[i] = true;
        }
        !falls
    };
    let side = LUMP * LUMP * 2.0 / 3.0;
    let faces = |rock: &Lumps, taken: &[bool], i: usize| -> f64 {
        let open = Lumps::beside(i).filter(|&j| !rock.solid[j] && taken[j]);
        let open = open.count() as f64;
        (6.0 - 2.0 * open) * side
    };
    let mut left = order.rest.clone();
    if !order.core.is_empty() {
        for &i in &order.core {
            taken[i] = take(&mut rock, i);
        }
        rock.stand_pillars(&order.core, &mut taken);
        rock.face = (0..NN).filter(|&i| taken[i]).fold(0.0, |f, i| {
            f + side * Lumps::beside(i).filter(|&j| rock.solid[j]).count() as f64
        });
    }
    for round in 0..3 {
        for _ in 0..8 {
            let before = left.len();
            left.retain(|&i| {
                if rock.open_beside(i) == 0 || !rock.hangs_together(i) {
                    return true;
                }
                let more = faces(&rock, &taken, i);
                if rock.face + more > d.face || !take(&mut rock, i) {
                    return true;
                }
                rock.face += more;
                taken[i] = true;
                false
            });
            if left.len() == before {
                break;
            }
        }
        // Thin rock over a track goes where it carries nothing, and what then lies over that.
        if d.roof > 0.0 {
            for s in lines.iter().flatten() {
                for aside in [0.0, -3.0, 3.0] {
                    for _ in 0..4 {
                        let thin = rock.thin_over(s, aside, 0, d.roof);
                        let mut any = false;
                        for i in thin {
                            if take(&mut rock, i) {
                                rock.face += faces(&rock, &taken, i);
                                taken[i] = true;
                                any = true;
                            }
                        }
                        if !any {
                            break;
                        }
                    }
                }
            }
        }
        if round == 2 {
            break;
        }
        // Strings and spikes that carry nothing.
        for _ in 0..4 {
            let mut any = false;
            for i in 0..NN {
                let (x, y, z) = at(i);
                let edge = x == 0 || y == 0 || z == 0 || x + 1 == NX || y + 1 == NY || z + 1 == NX;
                if edge || !rock.solid[i] || rock.open_beside(i) < 1 || rock.stout(i) {
                    continue;
                }
                if rock.hangs_together(i) && take(&mut rock, i) {
                    rock.face += faces(&rock, &taken, i);
                    taken[i] = true;
                    any = true;
                }
            }
            if !any {
                break;
            }
        }
    }
    if !d.bare {
        let held = hold_all(&rock);
        let may: BTreeSet<usize> = order.core.iter().chain(&order.rest).copied().collect();
        let mut why = |s: &Spot, h: Hold| {
            let under = (1..=5).filter_map(|k| rock.find(s.p - DVec3::Y * k as f64));
            let Some(i) = under.into_iter().find(|&i| rock.solid[i]) else {
                return Stays::No;
            };
            if h != Hold::Ground {
                Stays::No
            } else if !may.contains(&i) {
                Stays::Outside
            } else if pier[i] {
                Stays::Pier
            } else if !rock.hangs_together(i) {
                Stays::Joined
            } else if rock.face + faces(&rock, &taken, i) > d.face {
                Stays::Face
            } else {
                let kept = asks[i]
                    .iter()
                    .any(|&(n, j)| lines[n as usize][j as usize].kept);
                let was = rock.held.clone();
                if take(&mut rock, i) {
                    rock.solid[i] = true;
                    rock.held = was;
                    Stays::Nothing
                } else if kept {
                    Stays::Kept
                } else {
                    Stays::Falls
                }
            }
        };
        let stays = (lines.iter().zip(&held))
            .map(|(l, h)| l.iter().zip(h).map(|(s, &h)| why(s, h)).collect())
            .collect();
        rock.stays = stays;
    }
    // Rock cut off from the rest falls away.
    let mut seen = vec![false; NN];
    let mut todo: Vec<usize> = (0..NX * NX).filter(|&i| rock.solid[i]).collect();
    todo.iter().for_each(|&i| seen[i] = true);
    while let Some(i) = todo.pop() {
        for j in Lumps::beside(i) {
            if rock.solid[j] && !seen[j] {
                seen[j] = true;
                todo.push(j);
            }
        }
    }
    for (s, seen) in rock.solid.iter_mut().zip(seen) {
        *s &= seen;
    }
    rock.open_up(d.roof);
    rock.held = hold_all(&rock);
    rock.unheld = lines
        .iter()
        .zip(&rock.held)
        .map(|(l, h)| {
            (0..h.len())
                .filter(|&i| h[i] == Hold::Gap && !crossed(l, h, i, d))
                .count()
        })
        .sum();
    rock
}
