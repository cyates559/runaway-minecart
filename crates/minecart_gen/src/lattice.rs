//! The network as a warped lattice (round W2, the rethink of 2026-12-21,
//! `notes/rounds/W2-rethink.md`): a second way for [`Roam::web`] to lay out nodes and links,
//! in which **two tracks can only meet at a node, by construction**.
//!
//! **The lattice.** Layers of nodes lie one under another, a link's fall apart. In a layer
//! the nodes stand on a square grid of side two quadrants; the next layer's nodes stand
//! under the middles of those squares, the layer after under the corners again. A node has
//! four nodes under it, one across each quadrant round it, and four over it. A link runs
//! from a node to one of the four under it and has that quadrant, between the two layers,
//! to itself: its **box**. Two links are joined at a node, or in different boxes, or two
//! layers apart in height.
//!
//! **Which links exist** is asked of a smooth field of headings: a node sends its first line
//! to the node under it nearest its heading, always, and a second line to the next nearest
//! by a chance, if that node has room. A node no first line reaches is sent a second line
//! whatever the chance says. All of it is known from a node's neighbours two layers up and
//! one down, so nothing waits on anything else and any box of the world gives the same web.
//!
//! **Not a grid to the eye:** the whole lattice is bent by a smooth displacement, every node
//! is nudged by its own draw (towards a hollow, if asked), and the headings turn through
//! every direction over a few kilometres.
//!
//! **A link's track** is a bend, a straight and a bend from the link solver
//! ([`crate::link`]), kept inside its box; a link too short for its fall bows out to one
//! side to lengthen itself before it would go round a loop.
//!
//! **A long link** (off unless [`LatticeParams::long`] is set) runs from a node straight
//! down to the node two layers under it, where the first has one line out and the second
//! one line in, so that no node has more than two lines either way. It has two gaps' fall
//! to lose over no distance at all, so it goes round: a spiral, a switchback or an oval,
//! within a zone of its column that no track it is not joined to can reach. It is where a
//! track passes over itself.
//!
//! **A flyover** (off unless [`LatticeParams::fly`] is set) is a node with two lines each
//! way whose lines each run straight through, as at a level crossing, but one over the
//! other and not joined: each link ends over or under the node's place by half of
//! [`LatticeParams::over`]. The line along one diagonal of the lattice is always the one
//! over, so a link between two flyovers never has to climb from an under line to an over.
//!
//! Bevy-free (SPEC §14). `examples/roam.rs` and `examples/grown.rs` draw and measure it
//! with `--tune lattice=1` (in `grown` its dials are `quad len lsecond llong lspiral lswitch
//! lback lfly lcross lover swing swingscale swingdeep jitter warp warpscale heave nudge seek
//! lradius lzone margin sweep lroam`); nothing in the game reads it. What it was found to
//! do: `notes/rounds/W2-lattice.md`.

use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use glam::DVec3;

use crate::hollows::Kind;
use crate::link::{self, Dials, How, Link, Miss, Pen};
use crate::noise::gradient_noise;
use crate::rng::{fnv1a, Rng};
use crate::roam::{cell_key, grade_at, Cell, Node, Roam, Web};
use crate::track::Piece;

const P_HEAD: u64 = fnv1a("lattice heading");
const P_JIT: u64 = fnv1a("lattice jitter");
const P_WANT: u64 = fnv1a("lattice want");
const P_ORDER: u64 = fnv1a("lattice order");
const P_NUDGE: u64 = fnv1a("lattice nudge");
const P_WARP_X: u64 = fnv1a("lattice warp x");
const P_WARP_Y: u64 = fnv1a("lattice warp y");
const P_WARP_Z: u64 = fnv1a("lattice warp z");
const P_LINK: u64 = fnv1a("lattice link");
const P_BACK: u64 = fnv1a("lattice back");
const P_LONG: u64 = fnv1a("lattice long");

/// The four ways down from a node (and up), as steps in x and z: their headings are 45,
/// 135, 225 and 315 degrees as the nodes count yaw.
const DIRS: [(i64, i64); 4] = [(1, 1), (-1, 1), (-1, -1), (1, -1)];

/// With [`LatticeParams::hold`]: two nodes a quadrant apart each way keep at least this
/// share of a quadrant's diagonal between them seen from above, and two that are linked at
/// most this share.
const HOLD_LEAST: f64 = 0.65;
const HOLD_MOST: f64 = 1.4;
/// A node at either end of a long link that its column asks for keeps within this of its
/// bent grid point, metres, so that the nodes round it know where the column is.
const LONG_STAY: f64 = 8.0;
/// Holding a node to its ground never moves it further than this beyond its nudge, metres.
const HOLD_PUSH: f64 = 25.0;
/// Of the height its links ask of a node, the share it takes, and the most, metres.
const SETTLE: f64 = 0.7;
const SETTLE_MOST: f64 = 5.0;
/// A link laid as short as it can be is at most this much longer than [`Lattice::guess`]
/// has it with tight bends, metres (measured: 15 m at 99 links in 100).
const SETTLE_OVER: f64 = 15.0;
/// The straight at each end of a link in [`Lattice::guess`], metres, and the most a link
/// with wide bends is taken to be longer than one with tight bends.
const GUESS_LEAD: f64 = 25.0;
const GUESS_WIDE: f64 = 30.0;

/// One edge of the ground a node is kept to, seen from above.
#[derive(Clone, Copy, Debug)]
enum Rule {
    /// At least this far from `m` along `e`.
    Side(DVec3, DVec3, f64),
    /// Within this of `m`.
    Within(DVec3, f64),
    /// At least this far from `m`.
    Outside(DVec3, f64),
}

fn dir_angle(i: usize) -> f64 {
    FRAC_PI_4 + i as f64 * FRAC_PI_2
}

/// An angle brought into -pi..pi.
pub fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LatticeParams {
    /// A quadrant's side, metres: a node's four lower neighbours are one quadrant off in x
    /// and one in z, so a link's straight line is about 1.4 quadrants.
    pub quad: f64,
    /// The track of a middling link, metres: the gap between layers is its fall at the
    /// depth's own slope, so that a middling link sits in the middle of its slope band.
    pub len: f64,
    /// The chance that a node asks for a second line out.
    pub second: f64,
    /// The chance that a node takes a way that turns back under a line it may have come by
    /// (0: such a way is always left out).
    pub back: f64,
    /// The chance that a node with one line out sends a second straight down, to the node
    /// two layers under it, if that node has one line in: a **long link**.
    pub long: f64,
    /// Of the long links, the share that are spirals and the share that are switchbacks;
    /// the rest are ovals.
    pub long_mix: (f64, f64),
    /// A long link keeps within this of its two nodes, seen from above, metres, or within
    /// the room its column has if that is less ([`Lattice::long_room`]).
    pub long_zone: f64,
    /// Of the nodes with two lines each way and no long link, the share that are
    /// **flyovers** (the two lines pass one over the other, `over` apart, not joined) and
    /// the share that are level crossings; the rest are a merge and a split at once.
    pub fly: f64,
    pub cross: f64,
    /// How far apart in height the two lines of a flyover pass at their node, metres.
    pub over: f64,
    /// The field of headings: it swings this many turns either side, over about this many
    /// metres sideways and this many in depth.
    pub swing: f64,
    pub swing_scale: f64,
    pub swing_deep: f64,
    /// Each node's own heading is off the field's by up to this, radians.
    pub jitter: f64,
    /// The lattice is bent sideways by up to this, metres, over about `warp_scale` metres,
    /// and up and down by up to `heave`.
    pub warp: f64,
    pub warp_scale: f64,
    pub heave: f64,
    /// Each node is nudged by up to this sideways and `nudge_y` in height, metres.
    pub nudge: f64,
    pub nudge_y: f64,
    /// A node is kept to the ground its links allow, and stands as high as its links'
    /// lengths ask ([`Lattice::flat`], [`Lattice::settle`]); off, it stands where its own
    /// draw puts it, on its layer.
    pub hold: bool,
    /// Places tried within the nudge for a spot of hollow (0: the node's own draw alone).
    pub seek: u32,
    /// The bends a link tries first, metres; tighter ones only where these do not fit.
    pub radius: f64,
    /// Within this of its nodes a link may be anywhere; elsewhere it keeps `margin` inside
    /// its box's edges, metres.
    pub zone: f64,
    pub margin: f64,
    /// A link bows out to one side by up to this, radians, for variety (0: only links too
    /// short for their fall do).
    pub sweep: f64,
    /// A link first tries roaming for air inside its box, as the cell network's links do.
    pub roam: bool,
}

impl Default for LatticeParams {
    fn default() -> Self {
        crate::roam::RoamParams::calm().lat
    }
}

/// How many layers lie above a depth, as a real number: the layers are a link's fall apart
/// at the slope of their own depth, so this is the integral of 1 / (len · tan(slope)) from
/// the top. A fixed sum of 64 steps whatever the depth.
pub fn layers_above(depth: f64, len: f64) -> f64 {
    const S: f64 = 28.5;
    let u1 = (1.0 + depth.max(0.0) / S).ln();
    // With depth = S·(e^u - 1) the slope is a straight line in u and the sum is even.
    let f = |u: f64| S * u.exp() / grade_at(S * (u.exp() - 1.0)).to_radians().tan();
    let n = 64;
    let h = u1 / n as f64;
    let mut sum = f(0.0) + f(u1);
    for i in 1..n {
        sum += f(i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    sum * h / 3.0 / len
}

/// The depth of layer `k` (0 is the top of the world), metres: [`layers_above`] turned
/// round. The steps come up on the answer from above it and never pass it.
pub fn layer_depth(k: i64, len: f64) -> f64 {
    let k = k.max(0) as f64;
    let mut d = k * len * grade_at(0.0).to_radians().tan();
    for _ in 0..60 {
        let step = (k - layers_above(d, len)) * len * grade_at(d).to_radians().tan();
        d += step;
        if step.abs() < 1e-9 * (1.0 + d) {
            break;
        }
    }
    d
}

/// The lattice of a [`Roam`], with the depths of the layers it is asked about worked out.
pub struct Lattice<'a> {
    pub roam: &'a Roam,
    pub q: LatticeParams,
    k0: i64,
    depths: Vec<f64>,
}

impl<'a> Lattice<'a> {
    /// For layers `k_lo..=k_hi` and a few either side.
    pub fn new(roam: &'a Roam, k_lo: i64, k_hi: i64) -> Self {
        let q = roam.params.lat;
        let k0 = (k_lo - 4).max(0);
        let depths = (k0..=k_hi.max(k0) + 4)
            .map(|k| layer_depth(k, q.len))
            .collect();
        Self {
            roam,
            q,
            k0,
            depths,
        }
    }

    /// For the layers a box of the world can touch.
    pub fn around(roam: &'a Roam, lo: DVec3, hi: DVec3) -> Self {
        let q = roam.params.lat;
        let pad = q.heave + q.nudge_y + 1.0 + if q.hold { SETTLE_MOST } else { 0.0 };
        let k_lo = layers_above(-hi.y - pad, q.len).floor() as i64 - 1;
        let k_hi = layers_above(-lo.y + pad, q.len).ceil() as i64 + 1;
        Self::new(roam, k_lo, k_hi)
    }

    pub fn depth(&self, k: i64) -> f64 {
        match self.depths.get((k - self.k0).max(0) as usize) {
            Some(d) if k >= self.k0 => *d,
            _ => layer_depth(k, self.q.len),
        }
    }

    /// The layer of a cell, counted down from the top.
    pub fn layer(c: Cell) -> i64 {
        -c[1]
    }

    /// Is this cell a place of the lattice: at or under the top, and on its layer's grid.
    pub fn valid(c: Cell) -> bool {
        let k = Self::layer(c);
        k >= 0 && (c[0] - k).rem_euclid(2) == 0 && (c[2] - k).rem_euclid(2) == 0
    }

    pub fn under(c: Cell, i: usize) -> Cell {
        [c[0] + DIRS[i].0, c[1] - 1, c[2] + DIRS[i].1]
    }

    pub fn above(c: Cell, i: usize) -> Cell {
        [c[0] + DIRS[i].0, c[1] + 1, c[2] + DIRS[i].1]
    }

    /// Where a cell stands in the lattice before any bending.
    fn grid(&self, c: Cell) -> DVec3 {
        DVec3::new(
            c[0] as f64 * self.q.quad,
            -self.depth(Self::layer(c)),
            c[2] as f64 * self.q.quad,
        )
    }

    /// The lattice bent: a smooth displacement of the place.
    fn bent(&self, p: DVec3) -> DVec3 {
        let q = &self.q;
        let s = DVec3::new(p.x, 2.0 * p.y, p.z) / q.warp_scale + DVec3::new(0.37, 0.61, 0.13);
        let seed = self.roam.seed;
        p + DVec3::new(
            q.warp * gradient_noise(seed ^ P_WARP_X, s),
            q.heave * gradient_noise(seed ^ P_WARP_Y, s * 0.5),
            q.warp * gradient_noise(seed ^ P_WARP_Z, s),
        )
    }

    /// A corner of a box that is no node: the bent grid point at `x`, `z` (in quadrants),
    /// halfway between layers `k` and `k + 1`. Boxes side by side share it.
    pub fn corner(&self, x: i64, z: i64, k: i64) -> DVec3 {
        self.bent(DVec3::new(
            x as f64 * self.q.quad,
            -0.5 * (self.depth(k) + self.depth(k + 1)),
            z as f64 * self.q.quad,
        ))
    }

    /// The heading of the field at a node, with the node's own jitter: what its lines are
    /// chosen by. From the node's place in the unbent lattice, so that which links exist
    /// hangs on nothing else.
    pub fn theta(&self, c: Cell) -> f64 {
        let q = &self.q;
        let g = self.grid(c);
        let s = DVec3::new(g.x / q.swing_scale, g.y / q.swing_deep, g.z / q.swing_scale)
            + DVec3::new(0.41, 0.23, 0.67);
        let jit = 2.0 * Rng::new(self.roam.seed, cell_key(c), P_JIT).unit() - 1.0;
        TAU * q.swing * gradient_noise(self.roam.seed ^ P_HEAD, s) + q.jitter * jit
    }

    /// How far off a node's heading the way `i` is, radians.
    fn off(&self, c: Cell, i: usize) -> f64 {
        wrap(dir_angle(i) - self.theta(c)).abs()
    }

    /// The ways down a node sends lines: its first, and the second it would ask for. Only
    /// the two ways nearest its heading (within a quarter turn of it) are ever taken, the
    /// nearer first; and of those a way is left out if the node above on that side may
    /// itself send a line here, so that no line turns back under the line it came by.
    pub fn choices(&self, c: Cell) -> (usize, Option<usize>) {
        let offs = [0, 1, 2, 3].map(|i| self.off(c, i));
        let mut order = [0usize, 1, 2, 3];
        order.sort_by(|a, b| offs[*a].total_cmp(&offs[*b]).then(a.cmp(b)));
        let top = Self::layer(c) == 0;
        let back = |i: usize| !top && self.off(Self::above(c, i), (i + 2) % 4) < FRAC_PI_2;
        let open = || Rng::new(self.roam.seed, cell_key(c), P_BACK).chance(self.q.back);
        match (back(order[0]), back(order[1])) {
            (false, false) => (order[0], Some(order[1])),
            (false, true) => (order[0], open().then_some(order[1])),
            (true, false) if open() => (order[0], Some(order[1])),
            (true, false) => (order[1], None),
            // Both ways turn back: the nearer is taken alone.
            (true, true) => (order[0], None),
        }
    }

    fn wants(&self, c: Cell) -> bool {
        Rng::new(self.roam.seed, cell_key(c), P_WANT).chance(self.q.second)
    }

    /// The nodes that send a line to `c`, and whether the last of them was made to (no
    /// line would have reached `c` otherwise: 1 a second line whatever its chance, 2 a line
    /// outside the sender's two choices).
    pub fn ins_how(&self, c: Cell) -> (Vec<Cell>, u8) {
        if Self::layer(c) <= 0 {
            return (Vec::new(), 0);
        }
        let mut v = Vec::new();
        let mut seconds: Vec<(u64, Cell)> = Vec::new();
        for i in 0..4 {
            let u = Self::above(c, i);
            let back = (i + 2) % 4;
            let (first, second) = self.choices(u);
            if first == back {
                v.push(u);
            } else if second == Some(back) {
                seconds.push((Rng::new(self.roam.seed, cell_key(u), P_ORDER).next_u64(), u));
            }
        }
        seconds.sort_unstable();
        for (_, u) in &seconds {
            if v.len() < 2 && self.wants(*u) {
                v.push(*u);
            }
        }
        if !v.is_empty() {
            return (v, 0);
        }
        if let Some((_, u)) = seconds.first() {
            return (vec![*u], 1);
        }
        let i = (0..4)
            .min_by(|a, b| {
                let off = |i: usize| self.off(Self::above(c, i), (i + 2) % 4);
                off(*a).total_cmp(&off(*b))
            })
            .unwrap();
        (vec![Self::above(c, i)], 2)
    }

    /// The nodes of the layer under `c` that it sends a line to.
    fn outs_near(&self, c: Cell) -> Vec<Cell> {
        (0..4)
            .map(|i| Self::under(c, i))
            .filter(|m| self.ins_how(*m).0.contains(&c))
            .collect()
    }

    /// The node two layers under `c` that it sends a **long link** to, if it does: by its
    /// own draw, where it has one line out to the layer under it and that node one line in
    /// from the layer over it, so that neither has more than two, and where its column has
    /// the room ([`Self::long_room`]). Whether one exists hangs on the other links and on
    /// where the nodes round it stand, never on another long link.
    pub fn long(&self, c: Cell) -> Option<Cell> {
        if self.q.long <= 0.0 || !Self::valid(c) {
            return None;
        }
        let l = [c[0], c[1] - 2, c[2]];
        (self.long_asked(c) && self.long_room(c) >= LONG_NEED).then_some(l)
    }

    /// Does the column under `c` ask for a long link: all of [`Self::long`] but the room,
    /// so it hangs on no node's place.
    fn long_asked(&self, c: Cell) -> bool {
        let l = [c[0], c[1] - 2, c[2]];
        self.q.long > 0.0
            && Self::valid(c)
            && Rng::new(self.roam.seed, cell_key(c), P_LONG).chance(self.q.long)
            && self.outs_near(c).len() == 1
            && self.ins_how(l).0.len() == 1
    }

    /// What a node is whose two lines in come from the layer over it and whose two lines
    /// out go to the layer under it, by its own draw: a flyover, a level crossing, or a
    /// merge and a split at once. (The draw's tenths are the cell network's, so that with
    /// no flyovers the level crossings are where they were.)
    pub fn pass(&self, c: Cell) -> crate::roam::NodeKind {
        use crate::roam::NodeKind;
        let key = cell_key(c);
        let u = ((key % 10) as f64 + ((key / 10) % 1000) as f64 / 1000.0) / 10.0;
        if u >= 1.0 - self.q.fly {
            NodeKind::Flyover
        } else if u < self.q.cross {
            NodeKind::Crossing
        } else {
            NodeKind::MergeSplit
        }
    }

    /// Is the link from `a` to `b` a long one.
    pub fn is_long(a: Cell, b: Cell) -> bool {
        a[1] - b[1] == 2
    }

    /// The nodes that send a line to `c`: those of the layer over it, then the node two
    /// layers over it if that sends a long link.
    pub fn ins(&self, c: Cell) -> Vec<Cell> {
        let mut v = self.ins_how(c).0;
        let a = [c[0], c[1] + 2, c[2]];
        if self.long(a) == Some(c) {
            v.push(a);
        }
        v
    }

    /// The nodes `c` sends a line to: those of the layer under it, then its long link's.
    pub fn outs(&self, c: Cell) -> Vec<Cell> {
        let mut v = self.outs_near(c);
        v.extend(self.long(c));
        v
    }

    /// Where a node stands, and whether in a hollow.
    pub fn place(&self, c: Cell) -> (DVec3, bool) {
        let p = self.stand(c);
        let reach = DVec3::splat(2.0);
        let region = self.roam.hollows.region(p - reach, p + reach);
        (p, region.sd(p).0 < -1.5)
    }

    /// Where a node stands, without asking whether it is in a hollow: [`Self::flat`], and
    /// with `hold` as high as its links ask ([`Self::settle`]).
    pub fn stand(&self, c: Cell) -> DVec3 {
        let p = self.flat(c);
        p + DVec3::Y * self.settle(c, p)
    }

    /// Where a node stands seen from above, at the height of its own layer there: its bent
    /// grid point nudged by its own draw (with `seek`, the best spot of hollow among that
    /// many draws) and, with `hold`, kept to the ground that its links and the long links
    /// round it allow ([`Self::rules`]). It hangs on no other node's place.
    pub fn flat(&self, c: Cell) -> DVec3 {
        let q = &self.q;
        let base = self.bent(self.grid(c));
        let rules = if q.hold {
            self.rules(c, base)
        } else {
            Vec::new()
        };
        let mut rng = Rng::new(self.roam.seed, cell_key(c), P_NUDGE);
        let mut draw = || {
            let (r, a) = (q.nudge * rng.unit().sqrt(), rng.range(0.0, TAU));
            let up = rng.range(-q.nudge_y, q.nudge_y);
            let p = base + DVec3::new(r * a.cos(), up, r * a.sin());
            Self::kept(&rules, base, p, q.nudge + HOLD_PUSH)
        };
        if q.seek <= 1 {
            return draw();
        }
        let reach = DVec3::splat(q.nudge + q.nudge_y + HOLD_PUSH + 2.0);
        let region = self.roam.hollows.region(base - reach, base + reach);
        let mut best: Option<(f64, DVec3)> = None;
        for _ in 0..q.seek {
            let p = draw();
            let (d, k) = region.sd(p);
            let score = if d < -1.5 {
                let kind = match k {
                    Kind::Sited => 5.0,
                    Kind::Cavern | Kind::Chasm => 3.0,
                    Kind::Cave => 2.0,
                };
                kind + (-d).min(6.0) / 6.0
            } else {
                -(d + 1.5).min(60.0) / 10.0
            };
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, p));
            }
        }
        best.unwrap().1
    }

    /// The ground a node is kept to, seen from above, as the edges it may not cross. From
    /// bent grid points and from which links there are, never from where another node
    /// stands, so that two nodes each inside their own ground hold what is between them.
    ///
    /// - **Not too near any node a quadrant off each way**, in the layer over or under:
    ///   each of the two keeps its side of the middle between their grid points, so their
    ///   links are never shorter seen from above than [`HOLD_LEAST`] of a diagonal.
    /// - **Not too far from a node it is linked to**: each keeps within half of
    ///   [`HOLD_MOST`] of a diagonal of that middle, so the link is never longer than its
    ///   fall can be made to carry.
    /// - **A column that asks for a long link keeps its room**: its two nodes keep within
    ///   [`LONG_STAY`] of their grid points, and the twelve nodes round it keep far enough
    ///   from those for [`LONG_NEED`] ([`Self::long_room`]).
    fn rules(&self, c: Cell, base: DVec3) -> Vec<Rule> {
        let q = &self.q;
        let flat = |v: DVec3| DVec3::new(v.x, 0.0, v.z);
        let diagonal = q.quad * std::f64::consts::SQRT_2;
        let mut rules = Vec::new();
        let outs = self.outs_near(c);
        let ins = self.ins_how(c).0;
        for i in 0..4 {
            let (under, above) = (Self::under(c, i), Self::above(c, i));
            for (n, linked) in [
                (under, outs.contains(&under)),
                (above, ins.contains(&above)),
            ] {
                if !Self::valid(n) {
                    continue;
                }
                let other = self.bent(self.grid(n));
                let m = flat(0.5 * (base + other));
                let e = flat(base - other).normalize_or_zero();
                rules.push(Rule::Side(m, e, 0.5 * HOLD_LEAST * diagonal));
                if linked {
                    rules.push(Rule::Within(m, 0.5 * HOLD_MOST * diagonal));
                }
            }
        }
        if q.long > 0.0 {
            // The columns this node stands round: a quadrant off each way, with their top
            // in the layer over this one (this node is of the layer between), under it
            // (this node may send the top a line) or three over it (the foot may send this
            // node a line).
            let ring = LONG_NEED + q.zone + LONG_CLEAR + LONG_STAY;
            for (dx, dz) in DIRS {
                for dy in [1, -1, 3] {
                    let top = [c[0] + dx, c[1] + dy, c[2] + dz];
                    if self.long_asked(top) {
                        for x in [top, [top[0], top[1] - 2, top[2]]] {
                            rules.push(Rule::Outside(flat(self.bent(self.grid(x))), ring));
                        }
                    }
                }
            }
            if self.long_asked(c) || self.long_asked([c[0], c[1] + 2, c[2]]) {
                rules.push(Rule::Within(flat(base), LONG_STAY));
            }
        }
        rules
    }

    /// `p` moved, seen from above, by as little as puts it inside every rule (each in turn,
    /// a few times round; a rule that cannot be met with the others is the one left), and
    /// never further than `reach` from `base`.
    fn kept(rules: &[Rule], base: DVec3, mut p: DVec3, reach: f64) -> DVec3 {
        if rules.is_empty() {
            return p;
        }
        for _ in 0..16 {
            let mut moved = false;
            for rule in rules {
                let at = DVec3::new(p.x, 0.0, p.z);
                let to = match *rule {
                    Rule::Side(m, e, least) => {
                        let v = (at - m).dot(e);
                        (v < least).then(|| at + e * (least - v + 0.01))
                    }
                    Rule::Within(m, r) => {
                        let d = at.distance(m);
                        (d > r).then(|| m + (at - m) * ((r - 0.01).max(0.0) / d))
                    }
                    Rule::Outside(m, r) => {
                        let d = at.distance(m);
                        let out = if d > 1e-6 { (at - m) / d } else { DVec3::X };
                        (d < r).then(|| m + out * (r + 0.01))
                    }
                };
                if let Some(to) = to {
                    (p.x, p.z) = (to.x, to.z);
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
        let off = DVec3::new(p.x - base.x, 0.0, p.z - base.z);
        if off.length() > reach {
            let back = off * (reach / off.length());
            (p.x, p.z) = (base.x + back.x, base.z + back.z);
        }
        p
    }

    /// How far above its layer a node stands, metres (under it: negative), with `hold`.
    /// From [`Self::flat`] of the nodes it is linked to in the layers over and under it,
    /// and of theirs.
    ///
    /// - **No link is left too long for its fall.** A link's fall on the layers, less the
    ///   least fall it can have (the shortest it can be laid, [`Self::guess`] with tight
    ///   bends and [`SETTLE_OVER`], at the gentle edge of the slope band), is its margin.
    ///   The node at its top may sink by half of it and the node at its foot rise by half,
    ///   no more; if the margin is less than nothing the top must rise and the foot sink by
    ///   half of what lacks. Each node keeping to that for all its links, every link has
    ///   its fall; where a node cannot (a line in and a line out both too long), it stands
    ///   midway.
    /// - **Within that, as its links ask**: each asks for the fall that its length with
    ///   wide bends would have at its depth's own slope, and the node takes [`SETTLE`] of
    ///   the mean of what they ask, [`SETTLE_MOST`] at most. So a link between two nodes
    ///   pushed together falls less and has less to bow for.
    pub fn settle(&self, c: Cell, p: DVec3) -> f64 {
        let q = &self.q;
        if !q.hold {
            return 0.0;
        }
        let k = Self::layer(c);
        let known = std::cell::RefCell::new(HashMap::from([(c, p)]));
        let flat = |x: Cell| -> DVec3 {
            let found = known.borrow().get(&x).copied();
            found.unwrap_or_else(|| {
                let at = self.flat(x);
                known.borrow_mut().insert(x, at);
                at
            })
        };
        let band = self.roam.params.band;
        let slopes = |upper: i64| {
            let g = grade_at(0.5 * (self.depth(upper) + self.depth(upper + 1)));
            (g.to_radians().tan(), (g - band).to_radians().tan())
        };
        let (ins, outs) = self.bearings(c, &flat);
        let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
        let mut asks = Vec::new();
        for (u, yaw) in ins {
            let pu = flat(u);
            let from = self
                .bearings(u, &flat)
                .1
                .iter()
                .find(|x| x.0 == c)
                .map_or(yaw, |x| x.1);
            let (least, wide) = Self::guess(pu, from, p, yaw, q.radius);
            let (fall, (own, gentle)) = (pu.y - p.y, slopes(k - 1));
            hi = hi.min(0.5 * (fall - least * gentle));
            asks.push(fall - wide * own);
        }
        for (m, yaw) in outs {
            let pm = flat(m);
            let to = self
                .bearings(m, &flat)
                .0
                .iter()
                .find(|x| x.0 == c)
                .map_or(yaw, |x| x.1);
            let (least, wide) = Self::guess(p, yaw, pm, to, q.radius);
            let (fall, (own, gentle)) = (p.y - pm.y, slopes(k));
            lo = lo.max(-0.5 * (fall - least * gentle));
            asks.push(wide * own - fall);
        }
        if asks.is_empty() {
            return 0.0;
        }
        let mean = asks.iter().sum::<f64>() / asks.len() as f64;
        let up = if lo > hi {
            0.5 * (lo + hi)
        } else {
            (SETTLE * mean).clamp(lo, hi)
        };
        up.clamp(-SETTLE_MOST, SETTLE_MOST)
    }

    /// A guess at the length of a link from its nodes' places and the headings it leaves
    /// and arrives on, seen from above, before anything is solved: straight on for
    /// [`GUESS_LEAD`] at each end, and between those a bend, a straight and a bend. The
    /// shortest it can be laid (bends of 12 m, and [`SETTLE_OVER`], which as measured
    /// covers what the solver's easing adds), and its length with bends of `radius`, which
    /// is never taken for more than [`GUESS_WIDE`] over the shortest.
    fn guess(a: DVec3, from: f64, b: DVec3, to: f64, radius: f64) -> (f64, f64) {
        let dir = |y: f64| DVec3::new(y.cos(), 0.0, y.sin());
        let (p0, p1) = (a + GUESS_LEAD * dir(from), b - GUESS_LEAD * dir(to));
        let way = |r: f64| 2.0 * GUESS_LEAD + crate::roam::way_home_by(p0, from, p1, to, r, None).0;
        let tight = way(12.0);
        (
            tight + SETTLE_OVER,
            way(radius).clamp(tight, tight + GUESS_WIDE),
        )
    }

    /// How far from its two nodes, seen from above, a long link from `c` may go and still
    /// be [`LONG_CLEAR`] from any track it is not joined to, metres. Such a track is a link
    /// of one of the nodes round the column (in the four columns across a quadrant: the
    /// layer between, the layer over the top and the layer under the foot; and the four
    /// beside each of the long link's own nodes). It keeps to its box, which is outside the
    /// ring of the four boxes round the column, or within `zone` of its node; or it is a
    /// long link itself, with this same room.
    pub fn long_room(&self, c: Cell) -> f64 {
        let q = &self.q;
        let k = Self::layer(c);
        let l = [c[0], c[1] - 2, c[2]];
        let ends = [self.flat(c), self.flat(l)];
        let flat = |p: DVec3| glam::DVec2::new(p.x, p.z);
        let from = |p: DVec3| {
            ends.map(|e| flat(e).distance(flat(p)))
                .into_iter()
                .fold(f64::INFINITY, f64::min)
        };
        // To the stretch from `u` to `v`.
        let from_edge = |u: DVec3, v: DVec3| {
            ends.map(|e| {
                let (e, u, v) = (flat(e), flat(u), flat(v));
                let t = ((e - u).dot(v - u) / (v - u).length_squared().max(1e-9)).clamp(0.0, 1.0);
                e.distance(u + t * (v - u))
            })
            .into_iter()
            .fold(f64::INFINITY, f64::min)
        };
        // From a node that is not its own: that node's ordinary links keep within `zone`
        // of it; a long link of that node's has this same rule, so the two share what is
        // between them.
        let by_node = |p: DVec3| (from(p) - q.zone - LONG_CLEAR).min(0.5 * (from(p) - LONG_CLEAR));
        let mut room = f64::INFINITY;
        for (i, (dx, dz)) in DIRS.into_iter().enumerate() {
            // The node of the layer between on this side, and the edges of the ring to it;
            // the nodes over and under it, which may send it a long link or be sent its.
            let mid = self.flat(Self::under(c, i));
            room = room.min(by_node(mid));
            for other in [Self::above(c, i), Self::under(l, i)] {
                if Self::valid(other) {
                    room = room.min(by_node(self.flat(other)));
                }
            }
            for gap in [k, k + 1] {
                for (x, z) in [(c[0] + dx, c[2]), (c[0], c[2] + dz)] {
                    room = room.min(from_edge(self.corner(x, z, gap), mid) - LONG_CLEAR);
                }
            }
            // The nodes beside the long link's own, two quadrants off, and the edge of
            // their boxes that runs out to them from the ring.
            let (sx, sz) = ((dx + dz) / 2, (dz - dx) / 2);
            for (gap, layer) in [(k, c[1]), (k + 1, l[1])] {
                let beside = self.flat([c[0] + 2 * sx, layer, c[2] + 2 * sz]);
                let edge = from_edge(self.corner(c[0] + sx, c[2] + sz, gap), beside);
                room = room.min(by_node(beside)).min(edge - LONG_CLEAR);
            }
        }
        room
    }

    /// A node's lines in and out in the order the web keeps them, and its heading: midway
    /// between the leftmost and the rightmost of its lines' directions, so that the line
    /// that turns most at the node turns as little as may be.
    /// Lines are in order of their direction from left to right; at a level crossing the
    /// heading is midway between the two lines, each of which runs straight over
    /// (the first in to the first out). A long link comes last and has no say in the
    /// heading: it lies right over or under the node and turns onto whatever heading it
    /// finds.
    pub fn lines(&self, c: Cell, place: &dyn Fn(Cell) -> DVec3) -> (Vec<Cell>, Vec<Cell>, f64) {
        let (ins, outs, yaw) = self.near(c, place);
        let mut ins: Vec<Cell> = ins.into_iter().map(|x| x.1).collect();
        let mut outs: Vec<Cell> = outs.into_iter().map(|x| x.1).collect();
        let over = [c[0], c[1] + 2, c[2]];
        if self.long(over) == Some(c) {
            ins.push(over);
        }
        outs.extend(self.long(c));
        (ins, outs, yaw)
    }

    /// [`Self::lines`] without the long links: a node's lines from the layer over it and
    /// to the layer under it, each with its direction seen from above, and its heading.
    #[allow(clippy::type_complexity)]
    fn near(
        &self,
        c: Cell,
        place: &dyn Fn(Cell) -> DVec3,
    ) -> (Vec<(DVec3, Cell)>, Vec<(DVec3, Cell)>, f64) {
        let p = place(c);
        let flat = |d: DVec3| DVec3::new(d.x, 0.0, d.z).normalize_or_zero();
        let mut ins: Vec<(DVec3, Cell)> = self
            .ins_how(c)
            .0
            .into_iter()
            .map(|u| (flat(p - place(u)), u))
            .collect();
        let mut outs: Vec<(DVec3, Cell)> = self
            .outs_near(c)
            .into_iter()
            .map(|m| (flat(place(m) - p), m))
            .collect();
        let sum: DVec3 = ins.iter().chain(&outs).map(|x| x.0).sum();
        let mut yaw = if sum.length() > 0.2 {
            sum.z.atan2(sum.x)
        } else {
            self.theta(c)
        };
        let mean = yaw;
        let side = |d: DVec3| wrap(d.z.atan2(d.x) - mean);
        ins.sort_by(|a, b| side(a.0).total_cmp(&side(b.0)).then(a.1.cmp(&b.1)));
        outs.sort_by(|a, b| side(a.0).total_cmp(&side(b.0)).then(a.1.cmp(&b.1)));
        let sides = ins.iter().chain(&outs).map(|x| side(x.0));
        let (left, right) = sides.fold((0.0_f64, 0.0_f64), |(l, r), s| (l.min(s), r.max(s)));
        yaw = wrap(mean + 0.5 * (left + right));
        let passes = self.pass(c) != crate::roam::NodeKind::MergeSplit;
        if ins.len() == 2 && outs.len() == 2 && passes {
            let through = flat(ins[0].0 + outs[0].0) + flat(ins[1].0 + outs[1].0);
            if through.length() > 0.2 {
                yaw = through.z.atan2(through.x);
            }
        }
        (ins, outs, yaw)
    }

    /// The heading each of a node's lines from the layer over it comes in on, and each of
    /// its lines to the layer under it goes out on: the node's own, or where each line
    /// runs straight through (a level crossing, a flyover) that line's.
    #[allow(clippy::type_complexity)]
    fn bearings(
        &self,
        c: Cell,
        place: &dyn Fn(Cell) -> DVec3,
    ) -> (Vec<(Cell, f64)>, Vec<(Cell, f64)>) {
        let (ins, outs, yaw) = self.near(c, place);
        let passes = self.pass(c) != crate::roam::NodeKind::MergeSplit;
        let through = ins.len() == 2 && outs.len() == 2 && passes;
        let of = |i: usize| {
            let t = if through {
                ins[i].0 + outs[i].0
            } else {
                DVec3::ZERO
            };
            if t.length() > 0.2 {
                t.z.atan2(t.x)
            } else {
                yaw
            }
        };
        (
            ins.iter().enumerate().map(|(i, x)| (x.1, of(i))).collect(),
            outs.iter().enumerate().map(|(i, x)| (x.1, of(i))).collect(),
        )
    }

    /// The node of a cell, whole: place and heading.
    pub fn node(&self, c: Cell) -> Option<Node> {
        if !Self::valid(c) {
            return None;
        }
        let (p, in_air) = self.place(c);
        let (_, _, yaw) = self.lines(c, &|x| if x == c { p } else { self.place(x).0 });
        Some(Node {
            cell: c,
            p,
            in_air,
            yaw,
        })
    }

    /// The nodes and links of a box of the world. Every node in the box has all its links,
    /// whatever the box: links hang on the place alone.
    pub fn web(roam: &Roam, lo: DVec3, hi: DVec3) -> Web {
        let lat = Lattice::around(roam, lo, hi);
        let q = &lat.q;
        let held = if q.hold { 1.0 } else { 0.0 };
        let pad = q.warp + q.nudge + 1.0 + held * HOLD_PUSH;
        let ix = |v: f64| (v / q.quad).floor() as i64;
        let (x0, x1) = (ix(lo.x - pad) - 1, ix(hi.x + pad) + 2);
        let (z0, z1) = (ix(lo.z - pad) - 1, ix(hi.z + pad) + 2);
        let pad_y = q.heave + q.nudge_y + 1.0 + held * SETTLE_MOST;
        let k0 = (layers_above(-hi.y - pad_y, q.len).floor() as i64 - 1).max(0);
        let k1 = layers_above(-lo.y + pad_y, q.len).ceil() as i64 + 1;
        let mut cells = Vec::new();
        for k in k0..=k1 {
            for x in x0..=x1 {
                for z in z0..=z1 {
                    let c = [x, -k, z];
                    if Self::valid(c) {
                        cells.push(c);
                    }
                }
            }
        }
        let placed = crate::camera::par_rows(cells.len(), |i| lat.place(cells[i]));
        let at: HashMap<Cell, (DVec3, bool)> = cells.iter().copied().zip(placed).collect();
        let place = |c: Cell| at.get(&c).map_or_else(|| lat.place(c).0, |x| x.0);
        let lines = crate::camera::par_rows(cells.len(), |i| lat.lines(cells[i], &place));
        let mut web = Web::default();
        for (c, (ins, outs, yaw)) in cells.iter().zip(lines) {
            let (p, in_air) = at[c];
            web.nodes.insert(
                *c,
                Node {
                    cell: *c,
                    p,
                    in_air,
                    yaw,
                },
            );
            // Only links whose other end is in the web too: those of the nodes at its rim
            // are left out.
            if ins.len() == 2 && outs.len() == 2 {
                let long = ins.iter().any(|u| Self::is_long(*u, *c))
                    || outs.iter().any(|m| Self::is_long(*c, *m));
                let kind = if long {
                    crate::roam::NodeKind::MergeSplit
                } else {
                    lat.pass(*c)
                };
                web.set.insert(*c, kind);
            }
            let ins: Vec<Cell> = ins.into_iter().filter(|u| at.contains_key(u)).collect();
            let outs: Vec<Cell> = outs.into_iter().filter(|m| at.contains_key(m)).collect();
            if !ins.is_empty() {
                web.ins.insert(*c, ins);
            }
            if !outs.is_empty() {
                web.outs.insert(*c, outs);
            }
        }
        web
    }

    /// The box of the link from `a` down to `b`: its two nodes and the two bent grid points
    /// beside them. A long link has no box: it keeps within the zone of its two nodes,
    /// which stand one over the other, where no track that is not joined to it can be.
    pub fn pen(&self, web: &Web, a: Cell, b: Cell) -> Pen {
        if Self::is_long(a, b) {
            let zone = self.q.long_zone.min(self.long_room(a));
            return Pen::zone_only(web.nodes[&a].p, web.nodes[&b].p, zone);
        }
        let k = Self::layer(a);
        Pen {
            quad: [
                web.nodes[&a].p,
                self.corner(b[0], a[2], k),
                web.nodes[&b].p,
                self.corner(a[0], b[2], k),
            ],
            zone: self.q.zone,
            margin: self.q.margin,
        }
    }

    /// One try at the link from `a` to `b`: a bend, a straight and a bend no tighter than
    /// `radius`, after `first` if any; and whether it keeps to its box.
    pub fn attempt(
        roam: &Roam,
        web: &Web,
        ab: (Cell, Cell),
        radius: f64,
        ways: (bool, bool),
        first: &[Piece],
    ) -> (Link, bool) {
        let turns = (None, (0.0, 0.0));
        Self::asked(roam, web, ab, (radius, ways), first, turns, Self::solved)
    }

    fn solved(ask: link::Ask, dials: &Dials, pen: &Pen) -> (Link, bool) {
        let l = link::solve(ask, dials);
        let kept = l.samples.iter().step_by(8).all(|s| pen.holds(s.frame.pos));
        (l, kept)
    }

    /// What the solver is asked for the link from `a` to `b`, handed to `f` with its dials
    /// and its box: bends no tighter than `radius`, `first` laid first, and of the way
    /// home the sides of its two bends and the whole turns they go round besides.
    fn asked<T>(
        roam: &Roam,
        web: &Web,
        (a, b): (Cell, Cell),
        (radius, (roaming, loops)): (f64, (bool, bool)),
        first: &[Piece],
        (sides, laps): (Option<(f64, f64)>, (f64, f64)),
        f: impl FnOnce(link::Ask, &Dials, &Pen) -> T,
    ) -> T {
        let (na, nb) = (&web.nodes[&a], &web.nodes[&b]);
        let k = Self::layer(a);
        let lat = Lattice::new(roam, k, k + 1);
        let pen = lat.pen(web, a, b);
        let q = &lat.q;
        let (lo, hi) = pen
            .quad
            .iter()
            .fold((na.p.min(nb.p), na.p.max(nb.p)), |(lo, hi), c| {
                (lo.min(*c), hi.max(*c))
            });
        let grow = DVec3::new(q.zone + 30.0, 30.0, q.zone + 30.0);
        let region = roam.hollows.region(lo - grow, hi + grow);
        let (from_end, to_end) = roam.ends(web, a, b);
        let dials = Dials {
            radius,
            band: roam.params.band,
            roam: roaming,
            loops,
            fine: true,
            ..Default::default()
        };
        let ask = link::Ask {
            from: na.p,
            from_yaw: na.yaw,
            from_end,
            to: nb.p,
            to_yaw: nb.yaw,
            to_end,
            region: &region,
            rng: Rng::new(roam.seed, cell_key(a) ^ cell_key(b).rotate_left(23), P_LINK),
            pen: Some(pen),
            first,
            sides,
            laps,
        };
        f(ask, &dials, &pen)
    }

    /// The link from `a` to `b` as real pieces, in its box: a bend, a straight and a bend
    /// with the widest bends that fit; bowed out to one side where it is too short for its
    /// fall (or by its own draw, with `sweep`); round a loop only if nothing else holds the
    /// slope band. With `roam` it first tries roaming for air inside its box.
    pub fn link(roam: &Roam, web: &Web, a: Cell, b: Cell) -> Link {
        if Self::is_long(a, b) {
            return Self::long_link(roam, web, a, b);
        }
        let (na, nb) = (&web.nodes[&a], &web.nodes[&b]);
        let q = &roam.params.lat;
        let key = cell_key(a) ^ cell_key(b).rotate_left(23);
        let v = 0.5 * (link::speed_at(-na.p.y) + link::speed_at(-nb.p.y));
        let mut radii = vec![q.radius];
        for r in [26.0, 22.0, 18.0, 15.0, 12.0, 10.0, 8.0] {
            if r < q.radius && r >= roam.params.radius.min(q.radius) {
                radii.push(r);
            }
        }
        if q.roam {
            let (l, kept) = Self::attempt(roam, web, (a, b), radii[0], (true, false), &[]);
            if l.miss.is_none() && kept {
                return l;
            }
        }
        // A bow to one side: one bend laid before the way home.
        let bow = |radius: f64, angle: f64| -> Option<Link> {
            let dials = Dials {
                radius,
                ..Default::default()
            };
            let first = [link::bend(angle, v, 0.0, &dials)?];
            let (l, kept) = Self::attempt(roam, web, (a, b), radius, (false, false), &first);
            (l.miss.is_none() && kept).then_some(l)
        };
        if q.sweep > 0.0 {
            let mut rng = Rng::new(roam.seed, key, P_LINK ^ 1);
            let angle = rng.range(0.3 * q.sweep, q.sweep) * rng.sign();
            if let Some(l) = radii.iter().find_map(|r| bow(*r, angle)) {
                return l;
            }
        }
        // The plain link with the widest bends that fit; one that is not as it should be is
        // kept in case nothing better comes.
        let mut spare: Option<(Link, bool)> = None;
        let mut steep = false;
        for r in &radii {
            let (l, kept) = Self::attempt(roam, web, (a, b), *r, (false, false), &[]);
            if l.miss.is_none() && kept {
                return l;
            }
            steep |= l.miss == Some(Miss::Steep);
            let better =
                |old: &(Link, bool)| (l.miss.is_none(), kept) > (old.0.miss.is_none(), old.1);
            if spare.as_ref().is_none_or(better) {
                spare = Some((l, kept));
            }
        }
        if steep {
            // Too short for its fall: it lengthens itself. A bow before a loop, and no bend
            // under 12 m unless nothing else fits.
            // Beside a long link it bows to its own side of the junction (a turtle's angle
            // is to the left, as a lead of +1 is), away from the long link's turns, if it
            // can.
            let lead = roam.ends(web, a, b).0.lead;
            let beside = web.outs[&a].iter().any(|m| Self::is_long(a, *m));
            let ways: &[&[f64]] = if beside && lead != 0.0 {
                &[&[lead], &[-lead]]
            } else {
                &[&[1.0, -1.0]]
            };
            let bows = |set: &[f64], degs: &[f64]| -> Option<Link> {
                for way in ways {
                    for deg in degs {
                        for r in set {
                            let best = way
                                .iter()
                                .filter_map(|s| bow(*r, s * deg.to_radians()))
                                .min_by(|x, y| x.turned.total_cmp(&y.turned));
                            if best.is_some() {
                                return best;
                            }
                        }
                    }
                }
                None
            };
            // The way home with its two bends on sides of its choosing: the long way round.
            let round = |set: &[f64]| -> Option<Link> {
                for r in set {
                    let best = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
                        .into_iter()
                        .filter_map(|sides| {
                            let turns = (Some(sides), (0.0, 0.0));
                            let ask = (*r, (false, false));
                            let (l, kept) =
                                Self::asked(roam, web, (a, b), ask, &[], turns, Self::solved);
                            (l.miss.is_none() && kept).then_some(l)
                        })
                        .min_by(|x, y| x.turned.total_cmp(&y.turned));
                    if best.is_some() {
                        return best;
                    }
                }
                None
            };
            // Round a loop, as the cell network's links do: the smallest that is allowed
            // first, since a loop is more track than most links are short of.
            let looped = |set: &[f64], in_box: bool| -> Option<Link> {
                set.iter().rev().find_map(|r| {
                    let (l, kept) = Self::attempt(roam, web, (a, b), *r, (false, true), &[]);
                    (l.miss.is_none() && (kept || !in_box)).then_some(l)
                })
            };
            let wide: Vec<f64> = radii.iter().copied().filter(|r| *r >= 12.0).collect();
            let tight: Vec<f64> = radii.iter().copied().filter(|r| *r < 12.0).collect();
            let small = [20.0_f64, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0];
            let large = [100.0_f64, 120.0, 140.0];
            for set in [&wide, &tight] {
                let found = bows(set, &small)
                    .or_else(|| bows(set, &large))
                    .or_else(|| round(set))
                    .or_else(|| looped(set, true));
                if let Some(l) = found {
                    return l;
                }
            }
            if let Some(l) = looped(&radii, false) {
                return l;
            }
        }
        spare.unwrap().0
    }

    /// A long link as real pieces: from `a` down to the node two layers under it, within
    /// [`LatticeParams::long_zone`] of the two, where no track that is not joined to it
    /// can be. It begins by going round away from its sister at `a`: a **spiral** (whole
    /// turns of a circle of 12 to 16 m), a **switchback** (a tight half turn, a long leg
    /// back past the node, a half turn, a leg out again under the first) or an **oval**
    /// (the same with wider turns and shorter legs). Which, by its own draw; the others if
    /// that one cannot be laid. Then the way home, whose last bend turns away from its
    /// sister at `b`, going round once more if that is what keeps it clear. It keeps
    /// [`APART`] from itself and from its sisters and holds its slope band.
    fn long_link(roam: &Roam, web: &Web, a: Cell, b: Cell) -> Link {
        let (na, nb) = (&web.nodes[&a], &web.nodes[&b]);
        let q = &roam.params.lat;
        let k = Self::layer(a);
        let zone = Lattice::new(roam, k, k + 2).pen(web, a, b).zone;
        let key = cell_key(a) ^ cell_key(b).rotate_left(23);
        let mut rng = Rng::new(roam.seed, key, P_LONG ^ 1);
        let v = 0.5 * (link::speed_at(-na.p.y) + link::speed_at(-nb.p.y));
        let g = 0.5 * (grade_at(-na.p.y) + grade_at(-nb.p.y));
        // The track that loses this fall at the slope of its depth.
        let want = (na.p.y - nb.p.y) / g.to_radians().tan();
        let (from_end, to_end) = roam.ends(web, a, b);
        // The sides its turns keep to (+1 right): away from its sister at each end (at
        // the rim of a web, where the sister is not in it, by its draw).
        let any = rng.sign();
        let side = |lead: f64| if lead == 0.0 { any } else { -lead };
        let (top, foot) = (side(from_end.lead), side(to_end.lead));
        // Its sisters: the other line out of `a` and the other line into `b`.
        let none: Vec<Cell> = Vec::new();
        let mut sisters: Vec<(DVec3, Vec<DVec3>)> = Vec::new();
        for m in web.outs.get(&a).unwrap_or(&none) {
            if *m != b {
                let l = Self::link(roam, web, a, *m);
                sisters.push((na.p, l.points(web.nodes[m].p)));
            }
        }
        for u in web.ins.get(&b).unwrap_or(&none) {
            if *u != a {
                let l = Self::link(roam, web, *u, b);
                sisters.push((nb.p, l.points(nb.p)));
            }
        }
        let bend = |r: f64, turns: f64| -> Option<Piece> {
            let dials = Dials {
                radius: r,
                ..Default::default()
            };
            // To the `top` side; the turtle's angles are to the left.
            link::bend(-top * TAU * turns, v, 0.0, &dials)
        };
        let pick = rng.unit();
        let order = if pick < q.long_mix.0 {
            [How::Spiral, How::Oval, How::Switchback]
        } else if pick < q.long_mix.0 + q.long_mix.1 {
            [How::Switchback, How::Oval, How::Spiral]
        } else {
            [How::Oval, How::Spiral, How::Switchback]
        };
        let turn = rng.below(4) as usize;
        let mut spare: Option<(u8, Link)> = None;
        // A second, wider pass where the first finds nothing clear: turns in eighths, and
        // a tighter way home.
        for wide in [false, true] {
            let parts = |home: f64| -> Vec<(f64, f64)> {
                let quarters = [0.0, 0.25, 0.5, 0.75];
                if wide {
                    let eighths = quarters.map(|p| p + 0.125);
                    let tight = quarters.iter().map(|p| (*p, 12.0));
                    let more = eighths.iter().flat_map(|p| [(*p, home), (*p, 12.0)]);
                    tight.chain(more).collect()
                } else {
                    quarters.map(|p| (p, home)).to_vec()
                }
            };
            for how in order {
                // What it goes round first, each with the radius of its way home and whether
                // the first bend of the way home may go round with it (a spiral's whole turns
                // are then one bend with the way home's own, about one middle).
                let mut firsts: Vec<(f64, Vec<Piece>, f64, bool)> = Vec::new();
                match how {
                    How::Spiral => {
                        let radii = [12.0, 13.5, 15.0, 16.5];
                        for i in 0..4 {
                            let r = radii[(i + turn) % 4];
                            if !wide {
                                firsts.push((i.min(1) as f64, Vec::new(), r, true));
                            }
                            for n in 1..=4 {
                                for (part, home) in parts(r.min(13.5)) {
                                    let rank = 0.1 + i.min(1) as f64 + 0.1 * part;
                                    firsts.extend(
                                        bend(r, n as f64 + part)
                                            .map(|b| (rank, vec![b], home, false)),
                                    );
                                }
                            }
                        }
                    }
                    _ => {
                        let (r, legs): (f64, [f64; 4]) = if how == How::Switchback {
                            (12.0, [70.0, 60.0, 50.0, 40.0])
                        } else {
                            (16.5, [35.0, 25.0, 15.0, 5.0])
                        };
                        for leg in legs {
                            for (part, home) in parts(r.min(13.5)) {
                                let (Some(half), Some(more)) =
                                    (bend(r, 0.5), bend(r, part.max(0.02)))
                                else {
                                    continue;
                                };
                                let leg = Piece::Straight { len: leg };
                                let mut first = vec![half, leg, half, leg];
                                if part > 0.0 {
                                    first.push(more);
                                }
                                firsts.push((0.1 * part, first, home, false));
                            }
                        }
                    }
                }
                // Every way of each, with the track it would make by the rough way home, so
                // that the ones nearest the slope of the depth are solved first: (rank, what
                // is laid first, the home's radius, its sides, the whole turns of its bends).
                type Try = (f64, usize, f64, (f64, f64), (f64, f64));
                let mut tries: Vec<Try> = Vec::new();
                for (i, (rank, first, home, round)) in firsts.iter().enumerate() {
                    let laid: f64 = first.iter().map(|p| p.len()).sum();
                    for (s0, s1) in [(top, foot), (-top, foot), (top, -foot), (-top, -foot)] {
                        // Its first turns are away from its sister: a spiral whose turns are
                        // the way home's own begins to that side.
                        if *round && s0 != top {
                            continue;
                        }
                        let ways = (*home, (false, false));
                        let turns = (Some((s0, s1)), (0.0, 0.0));
                        let rough =
                            Self::asked(roam, web, (a, b), ways, first, turns, |ask, d, _| {
                                link::rough_way(&ask, d)
                            });
                        // No way; or one with next to no straight between its bends, which
                        // bends with eases cannot make; or one that leaves its zone.
                        let out = rough.mids.iter().any(|m| {
                            let from = |n: DVec3| (m.x - n.x).hypot(m.z - n.z);
                            from(na.p).min(from(nb.p)) + rough.radius > zone + 3.0
                        });
                        if !rough.len.is_finite() || rough.straight < 8.0 || out {
                            continue;
                        }
                        for n0 in if *round { 1..=4 } else { 0..=0 } {
                            for n1 in 0..=1 {
                                let turns = (n0 as f64, n1 as f64);
                                let len = 60.0
                                    + laid
                                    + rough.len
                                    + (turns.0 + turns.1) * (TAU * home + 2.0);
                                let off = (len / want - 1.0).abs();
                                if off < 0.17 {
                                    // A last bend to its sister's side is the last resort.
                                    let rank = rank
                                        + off
                                        + if s1 == foot { 0.0 } else { 2.0 }
                                        + if s0 == top { 0.0 } else { 0.05 };
                                    tries.push((rank, i, *home, (s0, s1), turns));
                                }
                            }
                        }
                    }
                }
                // The best of those whose last bend turns away from the sister, then a few of
                // the others: now and then it is the sister that comes round the far side.
                tries.sort_by(|x, y| x.0.total_cmp(&y.0));
                let (mut fair, mut other) = (0, 0);
                tries.retain(|t| {
                    let n = if t.3 .1 == foot {
                        &mut fair
                    } else {
                        &mut other
                    };
                    *n += 1;
                    *n <= if t.3 .1 == foot { 18 } else { 8 } * if wide { 2 } else { 1 }
                });
                for (_, i, home, sides, turns) in tries {
                    let ways = (home, (false, false));
                    let turns = (Some(sides), turns);
                    let (mut l, kept) =
                        Self::asked(roam, web, (a, b), ways, &firsts[i].1, turns, Self::solved);
                    l.how = how;
                    let pts = l.points(nb.p);
                    let clear = l.miss.is_none()
                        && kept
                        && clear_of_itself(&pts)
                        && sisters.iter().all(|(node, s)| clear_of(&pts, s, *node));
                    let score = l.miss.is_none() as u8 * 4 + kept as u8 * 2 + clear as u8;
                    if score == 7 {
                        return l;
                    }
                    if spare.as_ref().is_none_or(|x| score > x.0) {
                        spare = Some((score, l));
                    }
                }
            }
        }
        match spare {
            Some((_, l)) => l,
            // Nothing could even be tried: the plain way down, whatever it is like.
            None => Self::attempt(roam, web, (a, b), q.radius.min(12.0), (false, true), &[]).0,
        }
    }
}

/// A long link keeps this far, seen from above, from where any track it is not joined to
/// may be, metres.
pub const LONG_CLEAR: f64 = 12.0;

/// The least room a long link is laid in, metres ([`Lattice::long_room`]): a column with
/// less has none.
pub const LONG_NEED: f64 = 55.0;

/// Two passes of track are apart if they are this far apart in height, or this far apart
/// seen from above, metres (the stacked trestle of W1 holds levels 4.5 m apart and more).
pub const APART: f64 = 5.0;

/// Within this of the node two tracks share they are one junction, metres.
pub const JUNCTION: f64 = 25.0;

fn near(p: DVec3, o: DVec3) -> bool {
    (p.x - o.x).hypot(p.z - o.z) < APART && (p.y - o.y).abs() < APART
}

/// Does a track (points [`crate::roam::STEP`] apart) keep [`APART`] from itself: wherever
/// two passes of it are within that seen from above, they are that far apart in height.
pub fn clear_of_itself(pts: &[DVec3]) -> bool {
    // Passes: points more than 36 m apart along the track.
    let skip = (36.0 / crate::roam::STEP).ceil() as usize;
    (0..pts.len()).all(|i| {
        pts[(i + skip).min(pts.len())..]
            .iter()
            .all(|o| !near(pts[i], *o))
    })
}

/// The least height between two passes of a track that are within 3.5 m of each other seen
/// from above, metres: infinite if it never passes over itself.
pub fn nearest_to_itself(pts: &[DVec3]) -> f64 {
    let skip = (36.0 / crate::roam::STEP).ceil() as usize;
    let mut least = f64::INFINITY;
    for i in 0..pts.len() {
        for o in &pts[(i + skip).min(pts.len())..] {
            if (pts[i].x - o.x).hypot(pts[i].z - o.z) < 3.5 {
                least = least.min((pts[i].y - o.y).abs());
            }
        }
    }
    least
}

/// Does a track keep [`APART`] from another that it shares `node` with, away from the
/// junction itself.
pub fn clear_of(pts: &[DVec3], other: &[DVec3], node: DVec3) -> bool {
    pts.iter().all(|p| {
        other
            .iter()
            .all(|o| (p.distance(node) < JUNCTION && o.distance(node) < JUNCTION) || !near(*p, *o))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hollows::{HollowParams, Hollows};
    use crate::link::How;
    use crate::roam::{RoamParams, STEP};

    fn roam(seed: u64) -> Roam {
        Roam::new(
            seed,
            RoamParams {
                lattice: true,
                real: true,
                radius: 8.0,
                ..RoamParams::default()
            },
            Hollows::new(seed, HollowParams::some()),
        )
    }

    /// With a share of the nodes that may send a long link sending one.
    fn roam_long(seed: u64, long: f64) -> Roam {
        let mut r = roam(seed);
        r.params.lat.long = long;
        r
    }

    /// Layers are a middling link's fall apart at their own depth's slope, at any depth,
    /// and a depth's layer is found without walking down to it.
    #[test]
    fn layers_follow_the_slope_of_their_depth() {
        let len = 170.0;
        assert_eq!(layer_depth(0, len), 0.0);
        for k in [1, 5, 40, 400, 4000, 40_000] {
            let (d0, d1) = (layer_depth(k, len), layer_depth(k + 1, len));
            let want = len * grade_at(0.5 * (d0 + d1)).to_radians().tan();
            assert!(
                ((d1 - d0) / want - 1.0).abs() < 0.002,
                "layer {k} at {d0:.1}: gap {:.3} for {want:.3}",
                d1 - d0
            );
            assert!((layers_above(d0, len) - k as f64).abs() < 1e-6);
            assert_eq!(d0, layer_depth(k, len));
        }
    }

    /// The web of a box is the same inside a larger box; a node asked for alone is the
    /// web's.
    #[test]
    fn the_web_of_a_box_is_the_same_inside_a_larger_box() {
        let r = roam_long(6, 0.7);
        let mid = DVec3::new(300.0, -600.0, -200.0);
        let half = DVec3::new(450.0, 60.0, 450.0);
        let m = r.margin();
        let grow = |extra: f64| DVec3::new(m + extra, 0.3 * m + extra, m + extra);
        let small = r.web(mid - half - grow(0.0), mid + half + grow(0.0));
        let large = r.web(mid - half - grow(400.0), mid + half + grow(400.0));
        let mut seen = 0;
        for (c, n) in &small.nodes {
            if n.p.cmpge(mid - half).all() && n.p.cmple(mid + half).all() {
                seen += 1;
                assert_eq!(large.nodes.get(c), Some(n));
                assert_eq!(small.outs.get(c), large.outs.get(c), "out of {c:?}");
                assert_eq!(small.ins.get(c), large.ins.get(c), "into {c:?}");
                assert_eq!(small.kind(*c), large.kind(*c), "the kind of {c:?}");
                if seen % 7 == 0 {
                    assert_eq!(r.node(*c), Some(*n));
                }
            }
        }
        assert!(seen > 60, "only {seen} nodes inside");
    }

    /// Every node has a line out, and a line in unless it is in the top layer; none has
    /// more than two either way; every link goes down one layer across one quadrant, or two
    /// layers in its own column (a long link); no line turns back under the line it came
    /// by; no line had to be sent outside its sender's two choices. With no long links, with
    /// every one there may be and with half of them.
    #[test]
    fn every_node_has_one_or_two_lines_each_way() {
        for (seed, share) in [(1, 0.0), (2, 1.0), (3, 0.5)] {
            let r = roam_long(seed, share);
            // No hollows are asked: the links hang on the lattice alone.
            let lat = Lattice::new(&r, 0, 60);
            let (mut nodes, mut two_out, mut two_in, mut made, mut long) = (0, 0, 0, 0, 0);
            for k in [0, 1, 2, 20, 21, 40, 41] {
                for x in -60..60 {
                    for z in -60..60 {
                        let c = [x, -k, z];
                        if !Lattice::valid(c) {
                            continue;
                        }
                        nodes += 1;
                        let (near, how) = lat.ins_how(c);
                        let (ins, outs) = (lat.ins(c), lat.outs(c));
                        assert!((1..=2).contains(&outs.len()), "{c:?} sends {outs:?}");
                        assert!(ins.len() <= 2, "{c:?} takes {ins:?}");
                        assert_eq!(ins.is_empty(), k == 0, "{c:?} takes {ins:?}");
                        assert!(!near.is_empty() || k == 0, "{c:?} begins a line");
                        assert!(how < 2, "{c:?} was sent a line outside the two choices");
                        made += (how == 1) as usize;
                        two_out += (outs.len() == 2) as usize;
                        two_in += (ins.len() == 2) as usize;
                        for m in &outs {
                            // What it sends, the other end takes.
                            assert!(lat.ins(*m).contains(&c), "{c:?} to {m:?}");
                            if Lattice::is_long(c, *m) {
                                long += 1;
                                assert_eq!(*m, [c[0], c[1] - 2, c[2]]);
                                assert_eq!(lat.long(c), Some(*m));
                                continue;
                            }
                            assert_eq!(m[1], c[1] - 1);
                            assert_eq!(((m[0] - c[0]).abs(), (m[2] - c[2]).abs()), (1, 1));
                            // Not back under a line in.
                            let back = [m[0], c[1] + 1, m[2]];
                            assert!(!ins.contains(&back), "{c:?} turns back to {m:?}");
                        }
                        for u in &ins {
                            assert!(lat.outs(*u).contains(&c), "{u:?} to {c:?}");
                        }
                    }
                }
            }
            assert!(nodes > 20_000);
            assert_eq!(long == 0, share == 0.0, "{long} long links");
            println!(
                "seed {seed}, long {share}: {nodes} nodes, two out {:.1} %, two in {:.1} %, sent a second line whatever its chance {:.2} %, a long link out {:.1} %",
                100.0 * two_out as f64 / nodes as f64,
                100.0 * two_in as f64 / nodes as f64,
                100.0 * made as f64 / nodes as f64,
                100.0 * long as f64 / nodes as f64
            );
        }
    }

    /// Every link's track ends on its node within its slope band and stays in its box, and
    /// no two tracks that share no node come within 20 m of each other.
    #[test]
    fn tracks_stay_in_their_boxes_and_clear_of_each_other() {
        tracks_hold(roam(4), 0);
    }

    /// The same with every long link there may be, in the fast weave by depth: a long
    /// link's track ends on its node within its slope band, keeps within its zone of its
    /// two nodes and between their heights, and keeps [`APART`] from itself and from the
    /// two lines it shares a node with.
    #[test]
    fn long_links_keep_to_their_column_and_clear_of_what_they_pass() {
        let mut r = roam_long(4, 1.0);
        r.params.lat.swing_deep = 150.0;
        tracks_hold(r, 20);
    }

    /// The claims of a box of links; at least `long` of them long ones.
    fn tracks_hold(r: Roam, long: usize) {
        let (lo, hi) = (
            DVec3::new(-330.0, -640.0, -330.0),
            DVec3::new(330.0, -520.0, 330.0),
        );
        let web = r.web(lo, hi);
        let mut pairs: Vec<(Cell, Cell)> = web
            .outs
            .iter()
            .flat_map(|(a, v)| v.iter().map(|b| (*a, *b)))
            .collect();
        pairs.sort_unstable();
        assert!(pairs.len() > 150, "{} links", pairs.len());
        let links = crate::camera::par_rows(pairs.len(), |i| r.link(&web, pairs[i].0, pairs[i].1));
        let (mut plain, mut out) = (0, 0.0_f64);
        let (mut longs, mut shapes) = (0, [0; 3]);
        for ((a, b), l) in pairs.iter().zip(&links) {
            assert_eq!(l.miss, None, "{a:?} to {b:?}");
            assert!(l.off < 0.02);
            plain += (l.how == How::Plain) as usize;
            let pen = Lattice::new(&r, -a[1], -a[1] + 1).pen(&web, *a, *b);
            let (top, bottom) = (web.nodes[a].p.y, web.nodes[b].p.y);
            if Lattice::is_long(*a, *b) {
                longs += 1;
                let kinds = [How::Spiral, How::Switchback, How::Oval];
                let kind = kinds.iter().position(|h| *h == l.how);
                shapes[kind.unwrap_or_else(|| panic!("{a:?} to {b:?} is {:?}", l.how))] += 1;
                let pts = l.points(web.nodes[b].p);
                assert!(clear_of_itself(&pts), "{a:?} to {b:?} comes near itself");
                assert!(nearest_to_itself(&pts) >= APART);
                for (i, (x, y)) in pairs.iter().enumerate() {
                    let node = if x == a { *a } else { *b };
                    if (x == a) != (y == b) {
                        let other = links[i].points(web.nodes[y].p);
                        assert!(
                            clear_of(&pts, &other, web.nodes[&node].p),
                            "{a:?} to {b:?} comes near {x:?} to {y:?}"
                        );
                    }
                }
            }
            for s in l.samples.iter().step_by(4) {
                let p = s.frame.pos;
                // Half a metre of grace: the link checks itself at every other of these.
                let grace = if Lattice::is_long(*a, *b) {
                    Pen {
                        zone: pen.zone + 0.5,
                        ..pen
                    }
                } else {
                    Pen {
                        margin: pen.margin - 0.5,
                        ..pen
                    }
                };
                assert!(grace.holds(p), "{a:?} to {b:?} leaves its box at {p:?}");
                assert!(
                    p.y <= top + 0.05 && p.y >= bottom - 0.05,
                    "{a:?} to {b:?}: {} outside {top} to {bottom}",
                    p.y
                );
                if !Lattice::is_long(*a, *b) && pen.inside(p) < 0.0 {
                    out = out.max(-pen.inside(p));
                }
            }
        }
        assert!(
            plain * 10 >= (pairs.len() - longs) * 9,
            "{plain} plain links"
        );
        assert!(longs >= long, "{longs} long links");
        assert!(long == 0 || shapes.iter().all(|n| *n > 0), "{shapes:?}");
        println!(
            "{} links, {plain} plain, {longs} long (spirals, switchbacks, ovals: {shapes:?}); the furthest outside its box near a node: {out:.1} m",
            pairs.len()
        );
        // The nearest two tracks that share no node.
        let pts: Vec<Vec<DVec3>> = links.iter().map(|l| l.points(DVec3::ZERO)).collect();
        let mut nearest = f64::INFINITY;
        for i in 0..pairs.len() {
            for j in i + 1..pairs.len() {
                let (x, y) = (pairs[i], pairs[j]);
                if x.0 == y.0 || x.0 == y.1 || x.1 == y.0 || x.1 == y.1 {
                    continue;
                }
                if web.nodes[&x.0].p.distance(web.nodes[&y.0].p) > 500.0 {
                    continue;
                }
                for p in &pts[i][..pts[i].len() - 1] {
                    for o in &pts[j][..pts[j].len() - 1] {
                        nearest = nearest.min(p.distance(*o));
                    }
                }
            }
        }
        println!(
            "the nearest two tracks that share no node: {nearest:.1} m (points {STEP} m apart)"
        );
        assert!(nearest > 20.0, "{nearest}");
    }

    /// At a flyover the two lines pass `over` apart at the node, one diagonal of the
    /// lattice always over the other, and nowhere are they within 4.5 m in height while
    /// within 3.5 m of each other seen from above. With half the two-by-two nodes
    /// flyovers the web is what it was but for their kind, and every link still ends
    /// where it should within its slope band.
    #[test]
    fn flyovers_pass_one_over_the_other() {
        use crate::roam::NodeKind;
        let mut plain = roam_long(4, 1.0);
        plain.params.lat.swing_deep = 150.0;
        let mut r = roam_long(4, 1.0);
        (r.params.lat.swing_deep, r.params.lat.fly) = (150.0, 0.5);
        let over = r.params.lat.over;
        let (lo, hi) = (
            DVec3::new(-330.0, -640.0, -330.0),
            DVec3::new(330.0, -520.0, 330.0),
        );
        let (was, web) = (plain.web(lo, hi), r.web(lo, hi));
        assert_eq!(was.outs, web.outs);
        assert_eq!(was.ins, web.ins);
        for (c, n) in &web.nodes {
            assert_eq!(was.nodes[c].p, n.p);
            let (old, new) = (was.kind(*c), web.kind(*c));
            assert!(
                new == old || (new == NodeKind::Flyover && old == NodeKind::MergeSplit),
                "{c:?} was {old:?} and is {new:?}"
            );
        }
        let mut pairs: Vec<(Cell, Cell)> = web
            .outs
            .iter()
            .flat_map(|(a, v)| v.iter().map(|b| (*a, *b)))
            .collect();
        pairs.sort_unstable();
        let links = crate::camera::par_rows(pairs.len(), |i| r.link(&web, pairs[i].0, pairs[i].1));
        let at: HashMap<(Cell, Cell), Vec<DVec3>> = pairs
            .iter()
            .zip(&links)
            .map(|(k, l)| (*k, l.points(web.nodes[&k.1].p)))
            .collect();
        let (mut missed, mut bowed) = (0, 0);
        for ((a, b), l) in pairs.iter().zip(&links) {
            missed += l.miss.is_some() as usize;
            bowed += (l.how == How::Swept) as usize;
            assert!(l.off < 0.02, "{a:?} to {b:?} ends {} m off", l.off);
            // A link between two flyovers passes both over, or both under.
            let (e0, e1) = r.ends(&web, *a, *b);
            assert!(e0.rise * e1.rise >= 0.0, "{a:?} to {b:?}: {e0:?}, {e1:?}");
        }
        let (mut flyovers, mut least) = (0, f64::INFINITY);
        for (c, n) in &web.nodes {
            if web.kind(*c) != NodeKind::Flyover {
                continue;
            }
            flyovers += 1;
            let (ins, outs) = (&web.ins[c], &web.outs[c]);
            // Each line: its link in and its link out, joined at its own height.
            let line = |i: usize| (&at[&(ins[i], *c)], &at[&(*c, outs[i])]);
            let height = |i: usize| {
                let (i_n, out) = line(i);
                let (end, start) = (*i_n.last().unwrap(), out[0]);
                assert!(
                    end.distance(start) < 0.05,
                    "{c:?}: line {i} is not one track"
                );
                assert!((end.x - n.p.x).hypot(end.z - n.p.z) < 0.05);
                end.y - n.p.y
            };
            let (h0, h1) = (height(0), height(1));
            assert!(((h0 - h1).abs() - over).abs() < 0.3, "{c:?}: {h0} and {h1}");
            assert!((h0 + h1).abs() < 0.3, "{c:?}: {h0} and {h1}");
            for p in line(0).0.iter().chain(line(0).1) {
                for o in line(1).0.iter().chain(line(1).1) {
                    if (p.x - o.x).hypot(p.z - o.z) < 3.5 {
                        least = least.min((p.y - o.y).abs());
                    }
                }
            }
        }
        println!(
            "{flyovers} flyovers of {} nodes; the least height between their two lines where one is over the other: {least:.1} m; {} links, {missed} off their band, {bowed} bowed",
            web.nodes.len(),
            pairs.len()
        );
        assert!(flyovers >= 10, "{flyovers} flyovers");
        assert!(least >= 4.5, "{least}");
        assert_eq!(missed, 0);
    }

    /// Where a track that is not joined to a long link may be (inside its box, or within
    /// its zone of its nodes) is [`LONG_CLEAR`] and more, seen from above, from where the
    /// long link may be, however far the nodes are pushed off the grid. A long link has no
    /// less than [`LONG_NEED`] of room.
    #[test]
    fn nothing_that_is_not_joined_to_a_long_link_can_reach_it() {
        let pushes = [
            (4, 10.0, 40.0, 600.0),
            (5, 25.0, 60.0, 500.0),
            (6, 45.0, 90.0, 400.0),
        ];
        for (seed, nudge, warp, scale) in pushes {
            let mut r = roam_long(seed, 1.0);
            let q = &mut r.params.lat;
            (q.swing_deep, q.nudge, q.warp, q.warp_scale) = (150.0, nudge, warp, scale);
            let (lo, hi) = (
                DVec3::new(-900.0, -640.0, -900.0),
                DVec3::new(900.0, -480.0, 900.0),
            );
            let web = r.web(lo, hi);
            let lat = Lattice::around(&r, lo, hi);
            for (c, n) in web.nodes.iter().take(40) {
                assert_eq!(lat.stand(*c), n.p);
            }
            let mut pairs: Vec<(Cell, Cell)> = web
                .outs
                .iter()
                .flat_map(|(a, v)| v.iter().map(|b| (*a, *b)))
                .collect();
            pairs.sort_unstable();
            let pens: Vec<Pen> = pairs.iter().map(|(a, b)| lat.pen(&web, *a, *b)).collect();
            let (mut longs, mut tight) = (0, f64::INFINITY);
            for (i, (a, b)) in pairs.iter().enumerate() {
                // Away from the rim of the web, where a node's links are not all there.
                let top = web.nodes[a].p;
                if !Lattice::is_long(*a, *b) || top.x.abs().max(top.z.abs()) > 500.0 {
                    continue;
                }
                longs += 1;
                let zone = pens[i].zone;
                tight = tight.min(zone);
                assert!(
                    zone >= LONG_NEED && zone <= r.params.lat.long_zone,
                    "{zone}"
                );
                let k = Lattice::layer(*a);
                // Whatever is not joined to it and shares some of its height.
                let others: Vec<usize> = (0..pairs.len())
                    .filter(|j| {
                        let (x, y) = pairs[*j];
                        let joined = x == *a || x == *b || y == *a || y == *b;
                        !joined && Lattice::layer(x) <= k + 1 && Lattice::layer(y) > k
                    })
                    .filter(|j| web.nodes[&pairs[*j].0].p.distance(top) < 600.0)
                    .collect();
                assert!(others.len() > 8);
                let reach = zone + LONG_CLEAR - 0.5;
                let n = (reach / 3.0).ceil() as i64;
                for node in [pens[i].quad[0], pens[i].quad[2]] {
                    for ix in -n..=n {
                        for iz in -n..=n {
                            let d = DVec3::new(ix as f64 * 3.0, 0.0, iz as f64 * 3.0);
                            if d.length() > reach {
                                continue;
                            }
                            for j in &others {
                                assert!(
                                    !pens[*j].holds(node + d),
                                    "{:?} may come within {:.0} m of a node of the long link from {a:?}",
                                    pairs[*j],
                                    d.length()
                                );
                            }
                        }
                    }
                }
            }
            println!("seed {seed}, nudge {nudge}: {longs} long links, the least zone {tight:.1} m");
            // Pushed far, few columns have the room; pushed furthest, next to none.
            let least = [30, 3, 0][nudge as usize / 20];
            assert!(longs >= least, "{longs} long links");
        }
    }

    /// A roam with the lattice's dials set from `LAT_TUNE` (`key=value,...`), for the probes.
    fn tuned(seed: u64) -> Roam {
        let mut r = roam(seed);
        for kv in std::env::var("LAT_TUNE").unwrap_or_default().split(',') {
            let Some((k, v)) = kv.split_once('=') else {
                continue;
            };
            let v: f64 = v.parse().unwrap();
            let q = &mut r.params.lat;
            match k {
                "swingdeep" => q.swing_deep = v,
                "lsecond" => q.second = v,
                "back" => q.back = v,
                "long" => q.long = v,
                "spiral" => q.long_mix.0 = v,
                "switch" => q.long_mix.1 = v,
                "jitter" => q.jitter = v,
                "nudge" => q.nudge = v,
                "hold" => q.hold = v > 0.5,
                "warp" => q.warp = v,
                "warpscale" => q.warp_scale = v,
                "fly" => q.fly = v,
                "sweep" => q.sweep = v,
                "len" => q.len = v,
                "zone" => q.zone = v,
                "quiet" => {}
                _ => panic!("no dial {k}"),
            }
        }
        r
    }

    /// What the links of a sample are like.
    #[test]
    #[ignore]
    fn probe_links() {
        let seed = std::env::var("LAT_SEED").map_or(4, |s| s.parse().unwrap());
        let r = tuned(seed);
        let quiet = std::env::var("LAT_TUNE").is_ok_and(|t| t.contains("quiet"));
        let (lo, hi) = (
            DVec3::new(-700.0, -700.0, -700.0),
            DVec3::new(700.0, -500.0, 700.0),
        );
        let web = r.web(lo, hi);
        let mut pairs: Vec<(Cell, Cell)> = web
            .outs
            .iter()
            .flat_map(|(a, v)| v.iter().map(|b| (*a, *b)))
            .collect();
        pairs.sort_unstable();
        let links = crate::camera::par_rows(pairs.len(), |i| r.link(&web, pairs[i].0, pairs[i].1));
        let mut lens: Vec<f64> = Vec::new();
        let mut offs: Vec<f64> = Vec::new();
        let mut hows: HashMap<(How, Option<Miss>), usize> = HashMap::new();
        let mut radii: HashMap<i64, usize> = HashMap::new();
        // By the straight line between a link's nodes seen from above, in steps of 10 m:
        // links, too gentle, bowed, round a loop, the worst a bend is off the straight line.
        let mut by_chord: std::collections::BTreeMap<i64, [usize; 4]> = Default::default();
        // What a plain link is longer than a rough guess of it (leads of `LEAD` straight
        // on, then a bend, a straight and a bend of radius `R`), by the guess's radius.
        let mut guess: Vec<(f64, f64, f64)> = Vec::new();
        for ((a, b), l) in pairs.iter().zip(&links) {
            let (na, nb) = (&web.nodes[a], &web.nodes[b]);
            if !Lattice::is_long(*a, *b) && l.how == How::Plain {
                let (e0, e1) = r.ends(&web, *a, *b);
                let (y0, y1) = (na.yaw + e0.turn, nb.yaw + e1.turn);
                let dir = |y: f64| DVec3::new(y.cos(), 0.0, y.sin());
                let est = |lead: f64, rad: f64| {
                    2.0 * lead
                        + crate::roam::way_home_by(
                            na.p + lead * dir(y0),
                            y0,
                            nb.p - lead * dir(y1),
                            y1,
                            rad,
                            None,
                        )
                        .0
                };
                let tight = Lattice::attempt(&r, &web, (*a, *b), 12.0, (false, false), &[]).0;
                let tighter = Lattice::attempt(&r, &web, (*a, *b), 8.0, (false, false), &[]).0;
                guess.push((
                    tight.len() - est(25.0, 12.0),
                    l.len() - est(25.0, 30.0),
                    tighter.len() - est(25.0, 12.0),
                ));
            }
            if !Lattice::is_long(*a, *b) {
                let flat = (nb.p - na.p) * DVec3::new(1.0, 0.0, 1.0);
                let e = by_chord.entry((flat.length() / 10.0) as i64).or_default();
                e[0] += 1;
                e[1] += usize::from(l.miss == Some(Miss::Gentle));
                e[2] += usize::from(l.how == How::Swept);
                e[3] += usize::from(l.how == How::Looped);
            }
            let g = 0.5 * (grade_at(-na.p.y) + grade_at(-nb.p.y));
            lens.push(l.len());
            offs.push(l.grade - g);
            *hows.entry((l.how, l.miss)).or_default() += 1;
            let pen = Lattice::new(&r, -a[1], -a[1] + 1).pen(&web, *a, *b);
            let out = l
                .samples
                .iter()
                .step_by(8)
                .filter(|s| !pen.holds(s.frame.pos))
                .count();
            for p in &l.pieces {
                if let Piece::Bend { radius, .. } = p {
                    *radii.entry(radius.round() as i64).or_default() += 1;
                }
            }
            if quiet {
                continue;
            }
            if l.miss == Some(Miss::NoWay) {
                for rad in [30.0, 22.0, 15.0, 10.0, 8.0] {
                    let (t, kept) = Lattice::attempt(&r, &web, (*a, *b), rad, (false, false), &[]);
                    println!("   r {rad}: {:?} len {:.0} off {:.2} grade {:.2} kept {kept} ends {:?} pieces {:?}", t.miss, t.len(), t.off, t.grade, r.ends(&web, *a, *b), t.pieces);
                }
            }
            if l.miss.is_some() || out > 0 {
                println!(
                    "{a:?}->{b:?} {:?} {:?} len {:.0} chord {:.0} fall {:.1} grade {:.2} for {g:.2}, out of box {out}, yaws {:.2} {:.2} chord yaw {:.2}",
                    l.how, l.miss, l.len(), na.p.distance(nb.p), na.p.y - nb.p.y, l.grade,
                    na.yaw, nb.yaw, (nb.p.z - na.p.z).atan2(nb.p.x - na.p.x)
                );
            }
        }
        lens.sort_by(f64::total_cmp);
        offs.sort_by(f64::total_cmp);
        let at = |v: &[f64], q: f64| v[((v.len() - 1) as f64 * q) as usize];
        println!(
            "{} links; length min {:.0}, 10% {:.0}, median {:.0}, 90% {:.0}, max {:.0}",
            lens.len(),
            lens[0],
            at(&lens, 0.1),
            at(&lens, 0.5),
            at(&lens, 0.9),
            at(&lens, 1.0)
        );
        println!(
            "grade off its depth's: min {:.2}, 10% {:.2}, median {:.2}, 90% {:.2}, max {:.2}",
            offs[0],
            at(&offs, 0.1),
            at(&offs, 0.5),
            at(&offs, 0.9),
            at(&offs, 1.0)
        );
        println!("{hows:?}");
        for (c, e) in &by_chord {
            println!(
                "chord {:>3} m: {:>4} links, too gentle {:>3}, bowed {:>3}, round a loop {:>3}",
                c * 10,
                e[0],
                e[1],
                e[2],
                e[3]
            );
        }
        for (name, f) in [
            ("laid at 12 m against lead 25 r 12", 0),
            ("as laid against lead 25 r 30", 1),
            ("laid at 8 m against lead 25 r 12", 2),
        ] {
            let mut v: Vec<f64> = guess.iter().map(|g| [g.0, g.1, g.2][f]).collect();
            v.sort_by(f64::total_cmp);
            println!(
                "GUESS {name}: a plain link is longer than the guess by: least {:.0}, 1 in 100 {:.0}, 1 in 10 {:.0}, median {:.0}, 9 in 10 {:.0}, 99 in 100 {:.0}, most {:.0}",
                v[0], at(&v, 0.01), at(&v, 0.1), at(&v, 0.5), at(&v, 0.9), at(&v, 0.99), at(&v, 1.0)
            );
        }
        // In short: links off their band, bowed, round a loop, long; the nearest two tracks
        // that share no node.
        let n = pairs.len() as f64 / 100.0;
        let count = |f: &dyn Fn(&Link) -> bool| links.iter().filter(|l| f(l)).count() as f64 / n;
        let pts: Vec<Vec<DVec3>> = pairs
            .iter()
            .zip(&links)
            .map(|((_, b), l)| l.points(web.nodes[b].p))
            .collect();
        let mut nearest = f64::INFINITY;
        for i in 0..pairs.len() {
            for j in i + 1..pairs.len() {
                let (x, y) = (pairs[i], pairs[j]);
                let joined = x.0 == y.0 || x.0 == y.1 || x.1 == y.0 || x.1 == y.1;
                if joined || web.nodes[&x.0].p.distance(web.nodes[&y.0].p) > 420.0 {
                    continue;
                }
                for p in &pts[i][..pts[i].len() - 1] {
                    for o in &pts[j][..pts[j].len() - 1] {
                        nearest = nearest.min(p.distance(*o));
                    }
                }
            }
        }
        let tight = radii.keys().copied().min().unwrap_or(0);
        println!(
            "IN SHORT: {} links; off their band {:.1} % (too steep {:.1}, too gentle {:.1}, not home {:.1}); bowed {:.1} %, round a loop {:.1} %, long {:.1} %; the tightest bend {tight} m; the nearest two tracks that share no node {nearest:.0} m; length {:.0} to {:.0}",
            pairs.len(),
            count(&|l| l.miss.is_some()),
            count(&|l| l.miss == Some(Miss::Steep)),
            count(&|l| l.miss == Some(Miss::Gentle)),
            count(&|l| l.miss == Some(Miss::NoWay)),
            count(&|l| l.how == How::Swept),
            count(&|l| l.how == How::Looped),
            count(&|l| matches!(l.how, How::Spiral | How::Switchback | How::Oval)),
            lens[0],
            at(&lens, 1.0)
        );
        let mut rr: Vec<_> = radii.into_iter().collect();
        rr.sort();
        let total: usize = rr.iter().map(|x| x.1).sum();
        let mut acc = 0;
        for (r, n) in &rr {
            acc += n;
            if [8, 10, 12, 15, 18, 22, 26, 29, 30, 40, 60, 100].contains(r) {
                println!(
                    "bends of {r} m or tighter: {:.1} %",
                    100.0 * acc as f64 / total as f64
                );
            }
        }
    }

    /// What the long links of a sample are like.
    #[test]
    #[ignore]
    fn probe_long() {
        let seed = std::env::var("LAT_SEED").map_or(4, |s| s.parse().unwrap());
        let r = tuned(seed);
        let (lo, hi) = (
            DVec3::new(-900.0, -760.0, -900.0),
            DVec3::new(900.0, -440.0, 900.0),
        );
        let web = r.web(lo, hi);
        let mut pairs: Vec<(Cell, Cell)> = web
            .outs
            .iter()
            .flat_map(|(a, v)| v.iter().map(|b| (*a, *b)))
            .filter(|(a, b)| Lattice::is_long(*a, *b))
            .collect();
        pairs.sort_unstable();
        let t = std::time::Instant::now();
        let links = crate::camera::par_rows(pairs.len(), |i| r.link(&web, pairs[i].0, pairs[i].1));
        let secs = t.elapsed().as_secs_f64();
        let mut hows: HashMap<(How, Option<Miss>, bool, bool, bool), usize> = HashMap::new();
        let mut lens: Vec<f64> = Vec::new();
        let mut turns: Vec<f64> = Vec::new();
        for ((a, b), l) in pairs.iter().zip(&links) {
            let pen = Lattice::new(&r, -a[1], -a[1] + 2).pen(&web, *a, *b);
            let kept = l.samples.iter().step_by(4).all(|s| pen.holds(s.frame.pos));
            let pts = l.points(web.nodes[b].p);
            let own = clear_of_itself(&pts);
            let mut sis = true;
            let mut clash = |o: &Link, home: DVec3, node: DVec3, which: &str| {
                let o_pts = o.points(home);
                if clear_of(&pts, &o_pts, node) {
                    return;
                }
                sis = false;
                for (i, p) in pts.iter().enumerate() {
                    for (j, q) in o_pts.iter().enumerate() {
                        if !(p.distance(node) < JUNCTION && q.distance(node) < JUNCTION)
                            && near(*p, *q)
                        {
                            println!(
                                "     near its sister {which} ({:?}): {:.0} m along it and {:.0} m along the sister, {:.0} and {:.0} m from the node, {:.1} m apart from above, {:.1} m in height",
                                o.how, i as f64 * STEP, j as f64 * STEP, p.distance(node), q.distance(node),
                                (p.x - q.x).hypot(p.z - q.z), p.y - q.y
                            );
                            return;
                        }
                    }
                }
            };
            for m in &web.outs[a] {
                if m != b {
                    clash(
                        &r.link(&web, *a, *m),
                        web.nodes[m].p,
                        web.nodes[a].p,
                        "out of the top",
                    );
                }
            }
            for u in &web.ins[b] {
                if u != a {
                    clash(
                        &r.link(&web, *u, *b),
                        web.nodes[b].p,
                        web.nodes[b].p,
                        "into the foot",
                    );
                }
            }
            *hows.entry((l.how, l.miss, kept, own, sis)).or_default() += 1;
            lens.push(l.len());
            turns.push(l.turned / TAU);
            if l.miss.is_some() || !kept || !own || !sis {
                let (na, nb) = (&web.nodes[a], &web.nodes[b]);
                println!(
                    "{a:?}->{b:?} {:?} {:?} kept {kept} own {own} sisters {sis}: len {:.0}, fall {:.1}, apart {:.1}, yaws {:.2} {:.2}, ends {:?}",
                    l.how, l.miss, l.len(), na.p.y - nb.p.y,
                    (na.p.x - nb.p.x).hypot(na.p.z - nb.p.z), na.yaw, nb.yaw, r.ends(&web, *a, *b)
                );
                let far = l
                    .samples
                    .iter()
                    .map(|s| pen.from_node(s.frame.pos))
                    .fold(0.0, f64::max);
                let ps: Vec<String> = l
                    .pieces
                    .iter()
                    .map(|p| match p {
                        Piece::Bend { radius, angle, .. } => format!(
                            "bend {:.0} deg r {radius:.1} ({:.0} m)",
                            angle.to_degrees(),
                            p.len()
                        ),
                        Piece::Straight { len } => format!("straight {len:.0}"),
                        _ => format!("{} {:.0}", p.name(), p.len()),
                    })
                    .collect();
                println!(
                    "     zone {:.1}, furthest from its nodes {far:.1}, off {:.2}, grade {:.2}: {}",
                    pen.zone,
                    l.off,
                    l.grade,
                    ps.join(", ")
                );
            }
        }
        // One of each shape to go and look at; how far they reach from their nodes; how
        // near the nearest node that is not theirs stands.
        let from = |p: DVec3, n: DVec3| (p.x - n.x).hypot(p.z - n.z);
        let (mut shown, mut far, mut next) = ([0; 3], Vec::new(), Vec::new());
        let mut zones: Vec<f64> = Vec::new();
        for ((a, b), l) in pairs.iter().zip(&links) {
            let (na, nb) = (web.nodes[a].p, web.nodes[b].p);
            let reach = |s: &crate::track::Sample| from(s.frame.pos, na).min(from(s.frame.pos, nb));
            far.push(l.samples.iter().map(reach).fold(0.0, f64::max));
            zones.push(Lattice::new(&r, -a[1], -a[1] + 2).pen(&web, *a, *b).zone);
            let mids = DIRS.map(|(dx, dz)| [a[0] + dx, a[1] - 1, a[2] + dz]);
            let near = mids
                .iter()
                .filter_map(|m| web.nodes.get(m))
                .map(|m| from(m.p, na).min(from(m.p, nb)));
            next.push(near.fold(f64::INFINITY, f64::min));
            let kind = [How::Spiral, How::Switchback, How::Oval]
                .iter()
                .position(|h| *h == l.how);
            if let Some(k) = kind.filter(|k| shown[*k] < 2 && na.length() < 700.0) {
                shown[k] += 1;
                println!(
                    "  a {:?}: {a:?} at ({:.0}, {:.0}, {:.0}) down to {b:?}, {:.0} m of track",
                    l.how,
                    na.x,
                    na.y,
                    na.z,
                    l.len()
                );
            }
        }
        far.sort_by(f64::total_cmp);
        next.sort_by(f64::total_cmp);
        zones.sort_by(f64::total_cmp);
        println!(
            "a long link's zone: least {:.1}, 1 in 10 under {:.1}, 1 in 4 under {:.1}, median {:.1} m",
            zones[0],
            zones[zones.len() / 10],
            zones[zones.len() / 4],
            zones[zones.len() / 2]
        );
        lens.sort_by(f64::total_cmp);
        turns.sort_by(f64::total_cmp);
        let at = |v: &[f64], q: f64| v[((v.len() - 1) as f64 * q) as usize];
        println!(
            "the furthest a long link goes from its nodes, seen from above: median {:.0}, 9 in 10 under {:.0}, most {:.1} m; the nearest node of the layer between: least {:.0}, 1 in 10 under {:.0}, 1 in 4 under {:.0}, median {:.0} m",
            at(&far, 0.5), at(&far, 0.9), at(&far, 1.0), next[0], at(&next, 0.1), at(&next, 0.25), at(&next, 0.5)
        );
        println!(
            "{} long links of {} nodes in {secs:.1} s; length min {:.0}, median {:.0}, max {:.0}; turns min {:.1}, median {:.1}, max {:.1}",
            pairs.len(), web.nodes.len(), lens[0], at(&lens, 0.5), at(&lens, 1.0),
            turns[0], at(&turns, 0.5), at(&turns, 1.0)
        );
        let mut hv: Vec<_> = hows.into_iter().collect();
        hv.sort_by_key(|x| std::cmp::Reverse(x.1));
        for (k, n) in hv {
            println!(
                "  {n:5}  {k:?}  (shape, miss, in its zone, clear of itself, clear of its sisters)"
            );
        }
    }

    /// How often a line would turn back, and how often there is room for a long link.
    #[test]
    #[ignore]
    fn probe_turn_backs() {
        for deep in [1500.0, 300.0, 150.0] {
            let mut r = tuned(1);
            r.params.lat.swing_deep = deep;
            let lat = Lattice::new(&r, 0, 60);
            let (mut n, mut v1, mut v2, mut both) = (0usize, 0usize, 0usize, 0usize);
            let (mut clean, mut clean_first, mut back2, mut room, mut room_x) =
                (0usize, 0usize, 0usize, 0usize, 0usize);
            let (mut one_out, mut one_in) = (0usize, 0usize);
            for k in [20, 21, 22, 23, 40, 41, 42, 43] {
                for x in -40..40 {
                    for z in -40..40 {
                        let c = [x, -k, z];
                        if !Lattice::valid(c) {
                            continue;
                        }
                        n += 1;
                        let offs = [0, 1, 2, 3].map(|i| lat.off(c, i));
                        let mut order = [0usize, 1, 2, 3];
                        order.sort_by(|a, b| offs[*a].total_cmp(&offs[*b]).then(a.cmp(b)));
                        let veto =
                            |i: usize| lat.off(Lattice::above(c, i), (i + 2) % 4) < FRAC_PI_2;
                        let (a, b) = (veto(order[0]), veto(order[1]));
                        v1 += a as usize;
                        v2 += b as usize;
                        both += (a && b) as usize;
                        let ins = lat.ins(c);
                        let outs = lat.outs(c);
                        one_out += (outs.len() == 1) as usize;
                        one_in += (ins.len() == 1) as usize;
                        for (rank, i) in order[..2].iter().enumerate() {
                            if veto(*i) && ins == vec![Lattice::above(c, *i)] && outs.len() == 1 {
                                clean += 1;
                                clean_first += (rank == 0) as usize;
                            }
                        }
                        // A line that does turn back as two links today.
                        for m in &outs {
                            back2 += ins.contains(&[m[0], c[1] + 1, m[2]]) as usize;
                        }
                        // Room for a line straight down two layers: one line out here, one
                        // line in there.
                        let l = [x, -k - 2, z];
                        if outs.len() == 1 && lat.ins(l).len() == 1 {
                            room += 1;
                            room_x +=
                                (!crate::roam::crosses(c) && !crate::roam::crosses(l)) as usize;
                        }
                    }
                }
            }
            let pc = |x: usize| 100.0 * x as f64 / n as f64;
            println!(
                "swing_deep {deep}: {n} nodes; nearest way barred {:.1} %, second {:.1} %, both {:.1} %; one line out {:.1} %, one in {:.1} %; a clean turn-back {:.2} % (of them by the nearest way {:.2} %); turns back as two links today {:.2} %; room for a line two layers straight down {:.1} % (neither end a crossing by its draw {:.1} %)",
                pc(v1), pc(v2), pc(both), pc(one_out), pc(one_in), pc(clean), pc(clean_first), pc(back2), pc(room), pc(room_x)
            );
        }
    }
}
