//! The network of track through the hollows (round W2, second look, page 1: the rough
//! layout). Junctions from the seed and the place alone, each linked to neighbours below it,
//! links as plain curves at a steady fall. No solver, no supports, no real track pieces:
//! `examples/graph.rs` draws and measures it for the user to pick a layout from.
//!
//! **The shape.** Junctions stand in rows on sloping **levels** (sheets that fall at the ride's
//! grade along one heading drawn from the seed), the levels stacked [`NetParams::level_gap`]
//! apart. Along a level the rows alternate: a row of splits, a row of merges. A **side split**
//! sends its two links to the two merges ahead of it, left and right, so neighbouring lines of
//! a level braid; a **drop split** sends one link on along its level and one down to the level
//! below (a link with more fall than its length allows gets a spiral). Every junction is then
//! either one line in and two out or two in and one out, whatever the jitter: no line
//! dead-ends, none starts from nothing, and the number of lines stays steady going down
//! (DECISIONS 2026-12-20, "as many merges into my lane as branches").
//!
//! **Seeking.** A junction is moved, within [`NetParams::node_reach`], to the best spot of
//! hollow near it (a sited cavern first); a link bends, within [`NetParams::link_reach`],
//! through the most air it can find. Both are drawn from the junction's own place in the
//! lattice, so a junction and a link are the same whatever region they are asked through.
//!
//! Bevy-free (SPEC §14). Nothing in the game reads this.

use glam::DVec3;

use crate::hollows::{Hollows, Kind};
use crate::rng::{fnv1a, mix64, Rng};

const P_HEADING: u64 = fnv1a("network heading");
const P_JITTER: u64 = fnv1a("network jitter");
const P_SEEK: u64 = fnv1a("network seek");
const P_LINK: u64 = fnv1a("network link");

/// How far each level is shifted sideways from the one above, as a share of
/// [`NetParams::side`], so the lines of two levels do not lie over one another.
const LEVEL_PHASE: f64 = 0.381_966;

/// A junction's place in the lattice: its row along the level, its place across it in half
/// steps of [`NetParams::side`], and its level (higher is up).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId {
    pub row: i64,
    pub half: i64,
    pub level: i64,
}

impl NodeId {
    pub fn key(self) -> u64 {
        let mut h = 0x7E77_0A1Du64;
        for v in [self.row, self.half, self.level] {
            h = mix64(h ^ (v as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        }
        h
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    /// One line in, two out: left and right along the level.
    SideSplit,
    /// One line in, two out: on along the level, and down to the level below.
    DropSplit,
    /// Two lines in, one out.
    Merge,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NetParams {
    /// The ride's average fall, degrees (today's game: 7.5).
    pub grade: f64,
    /// The length of a link, about, metres: a junction every this far along a ride.
    pub link: f64,
    /// Lines side by side on one level are this far apart, metres.
    pub side: f64,
    /// Levels are this far apart, up and down, metres.
    pub level_gap: f64,
    /// One split in this many leads down a level; 0 for none (the levels never join).
    pub drop_every: i64,
    /// How far a junction strays from its place in the lattice before it seeks, 0 to 1.
    pub jitter: f64,
    /// Seeking: how far a junction moves to sit in a hollow, metres seen from above.
    pub node_reach: f64,
    /// Seeking: how far the middle of a link bends aside to pass through a hollow, metres.
    pub link_reach: f64,
    /// Seeking: how many places are tried for each.
    pub tries: u32,
    /// Seeking: a link **follows** the hollows instead of bending once: its way is picked
    /// step by step through the most air, within `link_reach` of the straight line, and its
    /// fall may change along it between `gentlest` and `steepest` to stay in a tilted hollow.
    pub follow: bool,
    /// The least fall of a following link, degrees.
    pub gentlest: f64,
    /// A link steeper than this gets a spiral, which brings it to `spiral_grade`; degrees.
    pub steepest: f64,
    pub spiral_grade: f64,
    /// The largest radius of a spiral's turn, metres.
    pub spiral_radius: f64,
}

impl Default for NetParams {
    fn default() -> Self {
        Self {
            grade: 7.5,
            link: 135.0,
            side: 130.0,
            level_gap: 70.0,
            drop_every: 3,
            jitter: 1.0,
            node_reach: 0.0,
            link_reach: 0.0,
            tries: 0,
            follow: false,
            gentlest: 3.0,
            steepest: 12.0,
            spiral_grade: 9.5,
            spiral_radius: 20.0,
        }
    }
}

impl NetParams {
    /// A layout that does not look at the hollows at all.
    pub fn blind() -> Self {
        Self::default()
    }

    /// The same lattice, seeking the hollows within these reaches.
    pub fn seeking(node_reach: f64, link_reach: f64, tries: u32) -> Self {
        Self {
            node_reach,
            link_reach,
            tries,
            ..Self::default()
        }
    }
}

/// A link's track: points a metre apart along it, falling steadily from one junction to the
/// next.
#[derive(Clone, Debug, PartialEq)]
pub struct LinkPath {
    pub from: NodeId,
    pub to: NodeId,
    pub pts: Vec<DVec3>,
    /// Metres of track.
    pub len: f64,
    /// The fall over the length, degrees.
    pub grade: f64,
    /// Turns of spiral put in to lose the height (0 for most links).
    pub turns: f64,
}

/// The network of a seed over its hollows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Network {
    pub seed: u64,
    pub params: NetParams,
    pub hollows: Hollows,
    /// The way the levels fall, and across it, both level unit vectors.
    pub along: DVec3,
    pub across: DVec3,
}

impl Network {
    pub fn new(seed: u64, params: NetParams, hollows: Hollows) -> Self {
        let yaw = Rng::new(seed, 0, P_HEADING).range(0.0, std::f64::consts::TAU);
        let (s, c) = yaw.sin_cos();
        Self {
            seed,
            params,
            hollows,
            along: DVec3::new(c, 0.0, s),
            across: DVec3::new(-s, 0.0, c),
        }
    }

    /// Splits are the even rows; one in `drop_every` of them is a drop split.
    pub fn kind(&self, row: i64) -> NodeKind {
        if row.rem_euclid(2) == 1 {
            return NodeKind::Merge;
        }
        let d = self.params.drop_every;
        if d > 0 && row.div_euclid(2).rem_euclid(d) == d - 1 {
            NodeKind::DropSplit
        } else {
            NodeKind::SideSplit
        }
    }

    /// Side splits in the rows before `row` (negative before row 0).
    fn side_splits_before(&self, row: i64) -> i64 {
        let splits = (row + 1).div_euclid(2);
        let d = self.params.drop_every;
        splits - if d > 0 { splits.div_euclid(d) } else { 0 }
    }

    /// The gap along the level after a row of side splits, and after any other row: a side
    /// split's links run aslant, so its rows are closer.
    fn gaps(&self) -> (f64, f64) {
        let p = &self.params;
        let straight = 0.95 * p.link;
        let half = (0.5 * p.side).min(0.9 * straight);
        ((straight * straight - half * half).sqrt(), straight)
    }

    /// The fall from one row to the next, metres.
    pub fn row_fall(&self) -> f64 {
        self.params.link * self.params.grade.to_radians().tan()
    }

    /// How far along the level a row is, metres.
    pub fn row_along(&self, row: i64) -> f64 {
        let (aslant, straight) = self.gaps();
        row as f64 * straight + self.side_splits_before(row) as f64 * (aslant - straight)
    }

    /// The mean fall of a level, metres down for a metre along.
    pub fn level_slope(&self) -> f64 {
        let d = self.params.drop_every.max(0);
        let cycle = if d > 0 { 2 * d } else { 2 };
        self.row_fall() * cycle as f64 / (self.row_along(cycle) - self.row_along(0))
    }

    /// `p` in the lattice's frame: along the levels, up, across them.
    pub fn local(&self, p: DVec3) -> DVec3 {
        DVec3::new(p.dot(self.along), p.y, p.dot(self.across))
    }

    pub fn world(&self, q: DVec3) -> DVec3 {
        self.along * q.x + self.across * q.z + DVec3::Y * q.y
    }

    /// Whether the lattice has a junction at this place (the rows are staggered).
    pub fn exists(&self, id: NodeId) -> bool {
        (id.half - self.side_splits_before(id.row)).rem_euclid(2) == 0
    }

    /// A junction's place in the lattice, before jitter and seeking.
    pub fn base(&self, id: NodeId) -> DVec3 {
        let p = &self.params;
        self.world(DVec3::new(
            self.row_along(id.row),
            -(id.row as f64) * self.row_fall() + id.level as f64 * p.level_gap,
            (0.5 * id.half as f64 + LEVEL_PHASE * id.level as f64) * p.side,
        ))
    }

    /// How far a junction can be from its base, seen from above and up or down.
    fn stray(&self) -> (f64, f64) {
        let p = &self.params;
        let flat = p.jitter * 0.2 * p.link.min(p.side) * std::f64::consts::SQRT_2 + p.node_reach;
        (flat, 2.0 * p.jitter + 3.0)
    }

    /// Where the junction is: its base, jittered, then moved to the best hollow in reach.
    pub fn node(&self, id: NodeId) -> DVec3 {
        let p = &self.params;
        let mut rng = Rng::new(self.seed, id.key(), P_JITTER);
        let j = 0.2 * p.jitter * p.link.min(p.side);
        let at = self.base(id)
            + self.along * rng.range(-j, j)
            + self.across * rng.range(-j, j)
            + DVec3::Y * rng.range(-2.0, 2.0) * p.jitter;
        if p.node_reach <= 0.0 || p.tries == 0 {
            return at;
        }
        let r = p.node_reach;
        let region = self
            .hollows
            .region(at - DVec3::splat(r + 4.0), at + DVec3::splat(r + 4.0));
        let mut rng = Rng::new(self.seed, id.key(), P_SEEK);
        let score = |q: DVec3| {
            let (d, k) = region.sd(q);
            let far = (q - at).length() / r;
            if d < -1.5 {
                let kind = match k {
                    Kind::Sited => 5.0,
                    Kind::Cavern | Kind::Chasm => 3.0,
                    Kind::Cave => 2.0,
                };
                kind + (-d).min(6.0) / 6.0 - 0.5 * far
            } else {
                // Not in a hollow: the nearer to one the better (a window onto it).
                -(d + 1.5).min(40.0) / 10.0 - 0.5 * far
            }
        };
        let mut best = (score(at), at);
        for _ in 0..p.tries {
            let a = rng.range(0.0, std::f64::consts::TAU);
            let d = r * rng.unit().sqrt();
            // Up and down only a little: a link's fall must stay near the ride's grade.
            let q = at + DVec3::new(a.cos() * d, rng.range(-3.0, 3.0), a.sin() * d);
            let s = score(q);
            if s > best.0 {
                best = (s, q);
            }
        }
        best.1
    }

    /// The junctions a junction's lines run on to: two for a split, one for a merge.
    pub fn outs(&self, id: NodeId) -> Vec<NodeId> {
        let next = |half: i64, level: i64| NodeId {
            row: id.row + 1,
            half,
            level,
        };
        match self.kind(id.row) {
            NodeKind::SideSplit => vec![next(id.half - 1, id.level), next(id.half + 1, id.level)],
            NodeKind::DropSplit => vec![next(id.half, id.level), next(id.half, id.level - 1)],
            NodeKind::Merge => vec![next(id.half, id.level)],
        }
    }

    /// The junctions whose lines run into this one: one for a split, two for a merge.
    pub fn ins(&self, id: NodeId) -> Vec<NodeId> {
        let prev = |half: i64, level: i64| NodeId {
            row: id.row - 1,
            half,
            level,
        };
        match self.kind(id.row - 1) {
            NodeKind::SideSplit => vec![prev(id.half - 1, id.level), prev(id.half + 1, id.level)],
            NodeKind::DropSplit => vec![prev(id.half, id.level), prev(id.half, id.level + 1)],
            NodeKind::Merge => vec![prev(id.half, id.level)],
        }
    }

    /// Every junction that stands in the box, in lattice order.
    pub fn nodes_in(&self, lo: DVec3, hi: DVec3) -> Vec<NodeId> {
        let p = &self.params;
        let (flat, tall) = self.stray();
        // The box in the lattice's frame.
        let mut a = DVec3::splat(f64::INFINITY);
        let mut b = DVec3::splat(f64::NEG_INFINITY);
        for i in 0..8 {
            let c = DVec3::new(
                if i & 1 == 0 { lo.x } else { hi.x },
                if i & 2 == 0 { lo.y } else { hi.y },
                if i & 4 == 0 { lo.z } else { hi.z },
            );
            let q = self.local(c);
            a = a.min(q);
            b = b.max(q);
        }
        let (aslant, straight) = self.gaps();
        let row0 = ((a.x - flat) / straight).floor() as i64 - 1;
        let row1 = ((b.x + flat) / aslant).ceil() as i64 + 1;
        let (row0, row1) = (row0.min(row1), row0.max(row1));
        let mut out = Vec::new();
        for row in row0..=row1 {
            let x = self.row_along(row);
            if x < a.x - flat || x > b.x + flat {
                continue;
            }
            let y = -(row as f64) * self.row_fall();
            let l0 = ((a.y - tall - y) / p.level_gap).ceil() as i64;
            let l1 = ((b.y + tall - y) / p.level_gap).floor() as i64;
            for level in l0..=l1 {
                let shift = LEVEL_PHASE * level as f64 * p.side;
                let h0 = ((a.z - flat - shift) / (0.5 * p.side)).ceil() as i64;
                let h1 = ((b.z + flat - shift) / (0.5 * p.side)).floor() as i64;
                for half in h0..=h1 {
                    let id = NodeId { row, half, level };
                    if !self.exists(id) {
                        continue;
                    }
                    let at = self.node(id);
                    if at.cmpge(lo).all() && at.cmple(hi).all() {
                        out.push(id);
                    }
                }
            }
        }
        out
    }

    /// The track of the link from `from` to `to`: a plain curve at a steady fall, bent through
    /// the most air in reach, with a spiral where the fall is too much for its length.
    pub fn link(&self, from: NodeId, to: NodeId) -> LinkPath {
        self.link_between(from, to, self.node(from), self.node(to))
    }

    /// The same when the caller already knows where the two junctions are.
    pub fn link_between(&self, from: NodeId, to: NodeId, a: DVec3, b: DVec3) -> LinkPath {
        let p = &self.params;
        let flat = |v: DVec3| DVec3::new(v.x, 0.0, v.z);
        let chord = flat(b - a);
        let span = chord.length().max(1.0);
        let dir = chord / span;
        let side = DVec3::new(-dir.z, 0.0, dir.x);
        let mid = flat(a) + chord * 0.5;
        let mut rng = Rng::new(
            self.seed,
            mix64(from.key() ^ to.key().rotate_left(21)),
            P_LINK,
        );
        // The curve through `via` at its middle, seen from above, as points 3 m apart or less.
        let curve = |via: DVec3| -> Vec<DVec3> {
            let ctrl = via * 2.0 - mid;
            let n =
                (span / 3.0).ceil().max(8.0) as usize + (flat(via - mid).length() / 2.0) as usize;
            (0..=n)
                .map(|i| {
                    let t = i as f64 / n as f64;
                    flat(a) * (1.0 - t) * (1.0 - t) + ctrl * 2.0 * t * (1.0 - t) + flat(b) * t * t
                })
                .collect()
        };
        let length = |c: &[DVec3]| c.windows(2).map(|w| (w[1] - w[0]).length()).sum::<f64>();
        // Every link has a bend of its own, so a ride is not a row of straight lines.
        let first = mid + side * rng.range(-0.12, 0.12) * span;
        let fall = a.y - b.y;
        // A link with too much fall for its length loses the rest in a spiral at its middle;
        // the way either side of the spiral falls at the spiral's grade at most.
        let steep = fall > span * 1.04 * p.steepest.to_radians().tan();
        let mut best: Vec<DVec3> = Vec::new();
        if p.follow && p.link_reach > 0.0 {
            let plain = if steep {
                span * 1.04 * p.spiral_grade.to_radians().tan()
            } else {
                fall
            };
            best = self
                .follow(a, DVec3::new(b.x, a.y - plain, b.z))
                .unwrap_or_default();
        }
        if best.is_empty() {
            let mut flat_best = curve(first);
            if p.link_reach > 0.0 && p.tries > 0 && !p.follow {
                let r = p.link_reach;
                let grow = DVec3::splat(r + 8.0);
                let region = self.hollows.region(
                    a.min(b) - grow - DVec3::Y * 8.0,
                    a.max(b) + grow + DVec3::Y * 8.0,
                );
                // Metres of the curve in air, less a little for every metre out of its way.
                let score = |c: &[DVec3]| {
                    let len = length(c);
                    let mut s = 0.0;
                    let mut air = 0.0;
                    for w in c.windows(2) {
                        let step = (w[1] - w[0]).length();
                        s += step;
                        let q = w[1] + DVec3::Y * (a.y + (b.y - a.y) * s / len);
                        if region.sd(q).0 < 0.0 {
                            air += step;
                        }
                    }
                    air - 0.25 * (len - span)
                };
                let mut top = score(&flat_best);
                for _ in 0..p.tries {
                    let via = mid + side * rng.range(-r, r) + dir * rng.range(-0.2, 0.2) * span;
                    let c = curve(via);
                    let s = score(&c);
                    if s > top {
                        top = s;
                        flat_best = c;
                    }
                }
            }
            // A steady fall, less what a spiral will take.
            let run = length(&flat_best);
            let plain = if fall > run * p.steepest.to_radians().tan() {
                run * p.spiral_grade.to_radians().tan()
            } else {
                fall
            };
            let mut s = 0.0;
            best.push(a);
            for w in flat_best.windows(2) {
                s += (w[1] - w[0]).length();
                best.push(DVec3::new(w[1].x, a.y - plain * s / run, w[1].z));
            }
        }
        // The spiral: whole turns at the middle that lose the height the way itself does not.
        let mut turns = 0.0;
        let left = fall - (a.y - best.last().unwrap().y);
        if left > 0.01 {
            let want = left / p.spiral_grade.to_radians().tan();
            let whole = (want / (std::f64::consts::TAU * p.spiral_radius))
                .ceil()
                .max(1.0);
            // Never tighter than a turn a cart can take: a short spiral gets a wider turn
            // than it needs and comes out gentler.
            let radius = (want / (std::f64::consts::TAU * whole)).max(0.7 * p.spiral_radius);
            let ring_len = std::f64::consts::TAU * whole * radius;
            turns = whole;
            let i = best.len() / 2;
            let tangent = flat(best[i + 1] - best[i - 1]).normalize_or_zero();
            let hand = rng.sign();
            let out = DVec3::new(-tangent.z, 0.0, tangent.x) * hand;
            let centre = best[i] + out * radius;
            let n = (ring_len / 2.0).ceil() as usize;
            let ring: Vec<DVec3> = (1..n)
                .map(|k| {
                    let t = k as f64 / n as f64;
                    let (s, c) = (std::f64::consts::TAU * whole * t).sin_cos();
                    centre - out * radius * c + tangent * radius * s - DVec3::Y * left * t
                })
                .collect();
            let mut tail = best.split_off(i + 1);
            for q in &mut tail {
                q.y -= left;
            }
            best.extend(ring);
            best.extend(tail);
        }
        *best.last_mut().unwrap() = b;
        // Points a metre apart.
        let len = length(&best);
        let n = len.ceil().max(1.0) as usize;
        let mut pts = Vec::with_capacity(n + 1);
        let (mut seg, mut done) = (0usize, 0.0);
        for k in 0..=n {
            let s = len * k as f64 / n as f64;
            while seg + 2 < best.len() && done + (best[seg + 1] - best[seg]).length() < s {
                done += (best[seg + 1] - best[seg]).length();
                seg += 1;
            }
            let step = (best[seg + 1] - best[seg]).length().max(1e-9);
            pts.push(best[seg] + (best[seg + 1] - best[seg]) * ((s - done) / step).clamp(0.0, 1.0));
        }
        LinkPath {
            from,
            to,
            pts,
            len,
            grade: (fall / len).atan().to_degrees(),
            turns,
        }
    }

    /// A way from `a` down to `b` picked step by step through the most air: stations every
    /// 8 m along the straight line, at each a place up to `link_reach` aside and a height up
    /// to 7 m off the steady fall, each step falling between `gentlest` and `steepest`.
    /// `None` when the fall cannot be had within those grades.
    fn follow(&self, a: DVec3, b: DVec3) -> Option<Vec<DVec3>> {
        let p = &self.params;
        let chord = DVec3::new(b.x - a.x, 0.0, b.z - a.z);
        let span = chord.length();
        if span < 24.0 {
            return None;
        }
        let dir = chord / span;
        let side = DVec3::new(-dir.z, 0.0, dir.x);
        let n = (span / 8.0).round().max(3.0) as usize;
        let ds = span / n as f64;
        let (aside, up) = (6.0, 0.5);
        let m = (p.link_reach / aside).floor().max(1.0) as i64;
        let hm = 14i64;
        let fall = a.y - b.y;
        let (lo_g, hi_g) = (p.gentlest.to_radians().tan(), p.steepest.to_radians().tan());
        let (wo, wh) = ((2 * m + 1) as usize, (2 * hm + 1) as usize);
        let at = |i: usize, o: i64, h: i64| {
            a + dir * (ds * i as f64)
                + side * (aside * o as f64)
                + DVec3::Y * (-fall * i as f64 / n as f64 + up * h as f64)
        };
        let region = self.hollows.region(
            a.min(b) - DVec3::splat(p.link_reach + 8.0),
            a.max(b) + DVec3::splat(p.link_reach + 8.0),
        );
        // Whether each place is in air, asked once and only where a way can pass.
        let mut air: Vec<i8> = vec![-1; (n + 1) * wo * wh];
        let mut in_air = |i: usize, o: i64, h: i64| -> f64 {
            let k = (i * wo + (o + m) as usize) * wh + (h + hm) as usize;
            if air[k] < 0 {
                air[k] = (region.sd(at(i, o, h)).0 < -0.5) as i8;
            }
            air[k] as f64
        };
        // The best score of a way from `a` to each state: place aside, height, last step aside.
        let states = wo * wh * 3;
        let idx = |o: i64, h: i64, t: i64| {
            ((o + m) as usize * wh + (h + hm) as usize) * 3 + (t + 1) as usize
        };
        const NONE: f64 = f64::NEG_INFINITY;
        let mut score = vec![NONE; states];
        let mut back: Vec<Vec<u32>> = Vec::with_capacity(n);
        score[idx(0, 0, 0)] = 0.0;
        for i in 0..n {
            let mut next = vec![NONE; states];
            let mut from = vec![u32::MAX; states];
            let left = (n - i - 1) as i64;
            for o in -m..=m {
                for h in -hm..=hm {
                    for t in -1..=1i64 {
                        let s = score[idx(o, h, t)];
                        if s == NONE {
                            continue;
                        }
                        for t2 in -1..=1i64 {
                            let o2 = o + t2;
                            // It must still be able to come back to the line by the end.
                            if o2.abs() > m.min(left) {
                                continue;
                            }
                            let step = ds.hypot(aside * t2 as f64);
                            for dh in -1..=1i64 {
                                let h2 = h + dh;
                                if h2.abs() > hm.min(left) {
                                    continue;
                                }
                                let drop = fall / n as f64 - up * dh as f64;
                                if drop < step * lo_g || drop > step * hi_g {
                                    continue;
                                }
                                // Metres in air, less a little for going aside, for turning
                                // and for leaving the steady fall.
                                let gain = step * in_air(i + 1, o2, h2)
                                    - 0.25 * (step - ds)
                                    - 1.2 * (t2 - t).abs() as f64
                                    - 0.15 * dh.abs() as f64;
                                let k = idx(o2, h2, t2);
                                if s + gain > next[k] {
                                    next[k] = s + gain;
                                    from[k] = idx(o, h, t) as u32;
                                }
                            }
                        }
                    }
                }
            }
            score = next;
            back.push(from);
        }
        let mut k = (-1..=1i64)
            .map(|t| idx(0, 0, t))
            .max_by(|x, y| score[*x].total_cmp(&score[*y]))?;
        if score[k] == NONE {
            return None;
        }
        let mut way = vec![b];
        for i in (0..n).rev() {
            k = back[i][k] as usize;
            let (oh, _) = (k / 3, k % 3);
            let (o, h) = ((oh / wh) as i64 - m, (oh % wh) as i64 - hm);
            way.push(at(i, o, h));
        }
        way.reverse();
        // Round the corners off (three times), the ends held.
        for _ in 0..3 {
            let mut smooth = vec![way[0]];
            for w in way.windows(2) {
                smooth.push(w[0] * 0.75 + w[1] * 0.25);
                smooth.push(w[0] * 0.25 + w[1] * 0.75);
            }
            smooth.push(*way.last().unwrap());
            way = smooth;
        }
        Some(way)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hollows::HollowParams;

    fn net(seed: u64) -> Network {
        Network::new(
            seed,
            NetParams::seeking(35.0, 45.0, 12),
            Hollows::new(seed, HollowParams::some()),
        )
    }

    /// A region's junctions never depend on the order of asking: a small box inside a large
    /// one holds the same junctions at the same places, and a link is the same from either.
    #[test]
    fn junctions_come_from_the_seed_and_the_place_alone() {
        let n = net(4);
        let (lo, hi) = (
            DVec3::new(-700.0, -900.0, -700.0),
            DVec3::new(700.0, -300.0, 700.0),
        );
        let all = n.nodes_in(lo, hi);
        assert!(all.len() > 200, "only {} junctions", all.len());
        let (slo, shi) = (
            DVec3::new(-150.0, -700.0, 40.0),
            DVec3::new(260.0, -480.0, 390.0),
        );
        let part = n.nodes_in(slo, shi);
        assert!(
            part.len() > 8,
            "only {} junctions in the small box",
            part.len()
        );
        let inside: Vec<NodeId> = all
            .iter()
            .copied()
            .filter(|id| {
                let p = n.node(*id);
                p.cmpge(slo).all() && p.cmple(shi).all()
            })
            .collect();
        assert_eq!(part, inside);
        // The same from a network made afresh, asked last junction first.
        let again = net(4);
        for id in all.iter().rev().take(60) {
            assert_eq!(n.node(*id), again.node(*id));
            let to = n.outs(*id)[0];
            assert_eq!(n.link(*id, to), again.link(*id, to));
        }
        assert_ne!(n.node(all[0]), net(5).node(all[0]));
    }

    /// Every junction is one line in and two out or two in and one out, and both ends of a
    /// link agree that it is there: nothing dead-ends and nothing starts from nowhere.
    #[test]
    fn every_junction_is_a_split_or_a_merge() {
        for drop_every in [0, 1, 3] {
            let mut n = net(2);
            n.params.drop_every = drop_every;
            let ids = n.nodes_in(
                DVec3::new(-500.0, -700.0, -500.0),
                DVec3::new(500.0, -300.0, 500.0),
            );
            assert!(ids.len() > 50);
            let (mut splits, mut merges) = (0, 0);
            for id in ids {
                assert!(n.exists(id));
                let (ins, outs) = (n.ins(id), n.outs(id));
                match n.kind(id.row) {
                    NodeKind::Merge => {
                        merges += 1;
                        assert_eq!((ins.len(), outs.len()), (2, 1));
                    }
                    _ => {
                        splits += 1;
                        assert_eq!((ins.len(), outs.len()), (1, 2));
                    }
                }
                for to in outs {
                    assert!(n.exists(to), "{id:?} runs on to nothing");
                    assert!(n.ins(to).contains(&id));
                    assert!(n.node(to).y < n.node(id).y, "{id:?} to {to:?} climbs");
                }
                for from in ins {
                    assert!(n.exists(from), "nothing runs into {id:?}");
                    assert!(n.outs(from).contains(&id));
                }
            }
            let share = splits as f64 / (splits + merges) as f64;
            assert!(
                (share - 0.5).abs() < 0.1,
                "splits are {share:.2} of the junctions"
            );
        }
    }

    /// A link joins its two junctions and falls all the way, bent once or following the
    /// hollows, and a link down a level is brought under the steepest grade by its spiral.
    #[test]
    fn a_link_falls_steadily_from_one_junction_to_the_next() {
        for follow in [false, true] {
            let mut n = net(3);
            n.params.follow = follow;
            links_fall(&n);
        }
    }

    fn links_fall(n: &Network) {
        let ids = n.nodes_in(
            DVec3::new(-400.0, -600.0, -400.0),
            DVec3::new(400.0, -400.0, 400.0),
        );
        let (mut spirals, mut links) = (0, 0);
        for id in ids {
            for to in n.outs(id) {
                let l = n.link(id, to);
                links += 1;
                assert!((l.pts[0] - n.node(id)).length() < 1e-6);
                assert!((*l.pts.last().unwrap() - n.node(to)).length() < 1e-6);
                for w in l.pts.windows(2) {
                    assert!(w[1].y < w[0].y);
                    let step = (w[1] - w[0]).length();
                    assert!(step > 0.5 && step < 1.6, "a step of {step}");
                }
                assert!(
                    l.grade > 1.0 && l.grade <= n.params.steepest + 0.5,
                    "{}",
                    l.grade
                );
                if l.turns > 0.0 {
                    spirals += 1;
                }
            }
        }
        assert!(
            links > 100 && spirals > 0,
            "{links} links, {spirals} spirals"
        );
    }
}
