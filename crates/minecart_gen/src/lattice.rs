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
use std::sync::RwLock;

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
const P_TURN: u64 = fnv1a("lattice turn");
const P_SLIP: u64 = fnv1a("lattice slip");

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
/// The nodes round a column that asks for a long link are held this much further off than
/// the least room a long link is laid in, metres: with the least alone, 3 long links of 377
/// found no way clear of the other line at their foot; with 6 m more, 1; with this, none.
const HOLD_ROOM: f64 = 12.0;
/// Holding a node to its ground never moves it further than this beyond its nudge, metres.
const HOLD_PUSH: f64 = 25.0;
/// Of the height its links ask of a node, the share it takes, and the most, metres.
const SETTLE: f64 = 0.7;
const SETTLE_MOST: f64 = 5.0;
/// How many links down a node looks for a link that lacks fall ([`Lattice::rise`]).
const SETTLE_DEEP: u32 = 4;
/// A link laid as short as it can be is at most this much longer than [`Lattice::guess`]
/// has it with tight bends, metres (measured: 15 m at 99 links in 100).
const SETTLE_OVER: f64 = 15.0;
/// Of a link, what lies at the depth's own slope whatever the slope of its middle, metres:
/// its two changes of slope, and each lead.
const SETTLE_ENDS: (f64, f64) = (10.0, 20.0);
/// The straight at each end of a link in [`Lattice::guess`], metres, and the most a link
/// with wide bends is taken to be longer than one with tight bends.
const GUESS_LEAD: f64 = 25.0;
const GUESS_WIDE: f64 = 30.0;

/// The second number of the made-up cell of a side curve's node is this and more; a place
/// of the lattice has nought or less there.
const SLIP_Y: i64 = 1 << 40;
/// A side curve keeps within this of its flyover beyond its own two nodes, metres seen
/// from above.
const SLIP_MARGIN: f64 = 6.0;
/// A side curve is not tried where what it leaves of a link would have to bow for more
/// than this much more track, metres (a bow in half a link's ground gives about that; past
/// it the solver has only the way round a loop); and a flyover goes without once this many
/// places of one of its two new nodes, or of the two together, have failed.
const SLIP_BOW: f64 = 10.0;
const SLIP_TRIES: usize = 3;
/// A plain way this much longer than the way with the tightest bends goes round a loop.
const SLIP_LOOP: f64 = 30.0;
/// A side curve keeps this far from the two links of its flyover that it does not touch,
/// metres.
const SLIP_CLEAR: f64 = 10.0;

/// The nodes of a web before their links are joined up ([`Lattice::laid`]): those that have
/// lines, where each node stands and whether in a hollow (the ring round them too), and
/// the lines of each of the first: in, out, and its heading.
struct Laid {
    cells: Vec<Cell>,
    at: HashMap<Cell, (DVec3, bool)>,
    lines: Vec<(Vec<Cell>, Vec<Cell>, f64)>,
}

/// One value a row, on every thread; on this one alone if `serial` (a web that is made
/// while another is).
fn rows<T: Send>(serial: bool, n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    if serial {
        (0..n).map(f).collect()
    } else {
        crate::camera::par_rows(n, f)
    }
}

/// A flyover's side curve ([`Lattice::slip`]): the two nodes it brings, and the nodes the
/// two lines it joins come from and go to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slip {
    /// The split on the lower line before the crossing, and the merge on the upper line
    /// after it. Neither is a place of the lattice: their cells are made up
    /// ([`Lattice::slip_of`]).
    pub split: Node,
    pub merge: Node,
    /// The node the lower line comes from and the node the upper line goes to.
    pub from: Cell,
    pub to: Cell,
    /// The flyover, the node its lower line goes on to and the node its upper line comes
    /// from.
    pub at: Cell,
    pub down: Cell,
    pub up: Cell,
}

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
    /// The two hairpins of a switchback's lap and of an oval's, metres of radius: the
    /// first, then the second. Of one size (12 and 12, 16.5 and 16.5: as they stand) the
    /// lap's lower leg comes back right under the link's first stretch and its node. With
    /// the second the tighter ([`LAP_TIGHT`]) it comes back to the inside of the first,
    /// and the link then takes a way that passes under neither its own start nor a line
    /// into its node, where it has one ([`passes_under`]).
    pub lap_switchback: (f64, f64),
    pub lap_oval: (f64, f64),
    /// Of the nodes with two lines each way and no long link, the share that are
    /// **flyovers** (the two lines pass one over the other, `over` apart, not joined) and
    /// the share that are level crossings; the rest are a merge and a split at once.
    pub fly: f64,
    pub cross: f64,
    /// How far apart in height the two lines of a flyover pass at their node, metres.
    pub over: f64,
    /// Of the flyovers, the share with a **side curve** ([`Lattice::slip`]): from the lower
    /// line before the crossing to the upper line after it, so the place is a split for
    /// whoever rides the lower line and a merge for whoever rides the upper.
    pub slip: f64,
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
    /// An ordinary link keeps to its own side of a node where it has a sister, and ahead
    /// of or behind a node whose two lines run straight through ([`Keep`]). On; off, two
    /// lines of one node can run through each other near it.
    pub sides: bool,
    /// A node's heading is turned off the middle of its lines by its own draw, by up to
    /// this either way, degrees, and by less where a link of its would be left short of
    /// fall ([`Lattice::turn`]). Not where its two lines run straight through (a level
    /// crossing, a flyover). Meant with `hold`, which fits the nodes' heights to the
    /// lengths their links then have. 0: every heading midway between its lines, which
    /// on this grid is along one of its two axes.
    pub turn: f64,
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
    /// What has been asked so far and is asked again by every node round about: the lines
    /// into a node ([`Self::ins_how`]) and, with `hold`, where a node stands on its layer
    /// ([`Self::flat`]), what a link has to spare ([`Self::margin`]) and a node's first
    /// height ([`Self::rough`]). Each hangs on the place alone, so keeping it changes
    /// nothing but the time.
    hows: RwLock<HashMap<Cell, (Vec<Cell>, u8)>>,
    flats: RwLock<HashMap<Cell, DVec3>>,
    margins: RwLock<HashMap<(Cell, Cell), (f64, f64)>>,
    turns: RwLock<HashMap<Cell, f64>>,
    roughs: RwLock<HashMap<Cell, f64>>,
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
            hows: RwLock::default(),
            flats: RwLock::default(),
            margins: RwLock::default(),
            turns: RwLock::default(),
            roughs: RwLock::default(),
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

    /// The made-up cell of a side curve's node: of the flyover `f`, on its line to or from
    /// the node on side `i` of it, the split before the crossing or the merge after it. It
    /// lies two quadrants off the flyover on that side, so that seen from either end of the
    /// line it is on the line's own diagonal, as the flyover's rule of which line is over
    /// asks; its second number tells the flyover's layer, the side and which of the two.
    pub fn slip_cell(f: Cell, i: usize, merge: bool) -> Cell {
        let code = i as i64 + if merge { 4 } else { 0 };
        [
            f[0] + 2 * DIRS[i].0,
            SLIP_Y + 8 * Self::layer(f) + code,
            f[2] + 2 * DIRS[i].1,
        ]
    }

    /// Of a made-up cell ([`Self::slip_cell`]): its flyover, the side, and whether it is the
    /// merge. `None` for a place of the lattice.
    pub fn slip_of(c: Cell) -> Option<(Cell, usize, bool)> {
        if c[1] < SLIP_Y {
            return None;
        }
        let (k, code) = ((c[1] - SLIP_Y) / 8, ((c[1] - SLIP_Y) % 8) as usize);
        let i = code % 4;
        Some((
            [c[0] - 2 * DIRS[i].0, -k, c[2] - 2 * DIRS[i].1],
            i,
            code >= 4,
        ))
    }

    /// The layer of a cell, or of its flyover if it is a side curve's node.
    pub fn level(c: Cell) -> i64 {
        Self::slip_of(c).map_or(Self::layer(c), |x| Self::layer(x.0))
    }

    /// The layer over the gap that the link from `a` to `b` lies in: a side curve and what
    /// is over its flyover count to the gap over the flyover, what is under to the gap
    /// under it.
    fn gap(a: Cell, b: Cell) -> i64 {
        match (Self::slip_of(a), Self::slip_of(b)) {
            (None, None) => Self::layer(a),
            (Some((f, _, true)), _) | (None, Some((f, _, true))) => Self::layer(f),
            (Some((f, _, false)), _) | (None, Some((f, _, false))) => Self::layer(f) - 1,
        }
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
        if let Some(v) = self.hows.read().unwrap().get(&c) {
            return v.clone();
        }
        let v = self.ins_anew(c);
        self.hows.write().unwrap().insert(c, v.clone());
        v
    }

    fn ins_anew(&self, c: Cell) -> (Vec<Cell>, u8) {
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
    /// no flyovers the level crossings are where they were.) Its lines run straight through
    /// only where each can keep its diagonal: a node that sends a line back down the side
    /// one came in by (1 in 400 of such nodes where the headings turn fast with depth: a
    /// line was made to come to it) is a merge and a split whatever its draw.
    pub fn pass(&self, c: Cell) -> crate::roam::NodeKind {
        use crate::roam::NodeKind;
        let key = cell_key(c);
        let u = ((key % 10) as f64 + ((key / 10) % 1000) as f64 / 1000.0) / 10.0;
        let kind = if u >= 1.0 - self.q.fly {
            NodeKind::Flyover
        } else if u < self.q.cross {
            NodeKind::Crossing
        } else {
            return NodeKind::MergeSplit;
        };
        let side = |x: Cell| (x[0] - c[0], x[2] - c[2]);
        let ins = self.ins_how(c).0;
        let back = |m: Cell| ins.iter().any(|u| side(*u) == side(m));
        if self.outs_near(c).into_iter().any(back) {
            NodeKind::MergeSplit
        } else {
            kind
        }
    }

    /// How far over its node `at` the link from `a` to `b` passes it, metres (under it:
    /// negative): half of [`LatticeParams::over`] at a flyover, where the line along one
    /// diagonal of the lattice passes over the line along the other
    /// ([`crate::roam::Roam::ends`]), and nothing at any other node.
    fn flies(&self, at: Cell, a: Cell, b: Cell) -> f64 {
        use crate::roam::NodeKind;
        let two = self.ins_how(at).0.len() == 2 && self.outs_near(at).len() == 2;
        if !two || self.pass(at) != NodeKind::Flyover {
            0.0
        } else if (b[0] - a[0]) * (b[2] - a[2]) > 0 {
            0.5 * self.q.over
        } else {
            -0.5 * self.q.over
        }
    }

    /// Is this node asked for a side curve: a flyover, and its own draw says so
    /// ([`LatticeParams::slip`]).
    fn slip_asked(&self, f: Cell) -> bool {
        use crate::roam::NodeKind;
        self.q.slip > 0.0
            && Self::valid(f)
            && self.ins_how(f).0.len() == 2
            && self.outs_near(f).len() == 2
            && self.pass(f) == NodeKind::Flyover
            && Rng::new(self.roam.seed, cell_key(f), P_SLIP).chance(self.q.slip)
    }

    /// The **side curve** of a flyover, if it has one ([`LatticeParams::slip`], by its own
    /// draw, and where one holds): a curve from the lower line, before the crossing, to the
    /// upper line, after it. It cuts the corner between the two, so it is shorter than the
    /// way through the crossing by about what the lower line is under the upper, and holds
    /// its slope.
    ///
    /// It brings two nodes: a **split** on the lower line and a **merge** on the upper,
    /// each 60 to 90 m from the crossing on the straight line through it. So the two links
    /// it touches are each two: what is left of the link,
    /// and a straight stretch between the new node and the crossing. Those three pieces
    /// share one fall, and what is left of a link has to lose its part of it in a little
    /// over half the link's ground: it is the piece that fails.
    ///
    /// So a side curve is **proved** before it is: the flyover and its four nodes are put
    /// in a web of their own, the sets of places that might do ([`Self::slip_plans`]) are
    /// taken in turn, and the first by which the five new links are solved as
    /// [`Self::link`] solves them first (plain, then bowed a little), each on its nodes,
    /// within its slope band and inside its ground, with the curve [`SLIP_CLEAR`] from the
    /// flyover's two other links, is the side curve.
    ///
    /// Nothing else in the lattice hangs on a side curve: both lines pass the crossing
    /// headed as they would without one, a line's end at a node looks past a new node to
    /// the node the line had ([`crate::roam::Roam::ends`]), and there is none where a long
    /// link is laid beside a link that would be cut. And the five hang on no other side
    /// curve: of flyovers next to each other that are both asked, only the one with the
    /// least key is tried. From the lattice round the flyover alone, whatever the box that
    /// is asked.
    pub fn slip(&self, f: Cell) -> Option<Slip> {
        if !self.slip_asked(f) {
            return None;
        }
        if !self.slip_first(f) {
            return None;
        }
        let plans = self.slip_plans(f);
        let first = plans.first()?;
        // The flyover and its four nodes with their lines, and the nodes those lines go to.
        let five = vec![f, first.from, first.to, first.up, first.down];
        let mut ring: Vec<Cell> = five
            .iter()
            .flat_map(|c| self.ins(*c).into_iter().chain(self.outs(*c)))
            .filter(|c| !five.contains(c))
            .collect();
        ring.sort_unstable();
        ring.dedup();
        let laid = self.laid(five, &ring, true);
        let roam = self.roam;
        // What is known of a place of the split, of a place of the merge.
        let mut lows: Vec<(DVec3, bool)> = Vec::new();
        let mut highs: Vec<(DVec3, bool)> = Vec::new();
        let known = |v: &[(DVec3, bool)], p: DVec3| v.iter().find(|x| x.0 == p).map(|x| x.1);
        let failed = |v: &[(DVec3, bool)]| v.iter().filter(|x| !x.1).count() >= SLIP_TRIES;
        let mut misses = 0;
        for s in plans {
            let (was_low, was_high) = (known(&lows, s.split.p), known(&highs, s.merge.p));
            if was_low == Some(false) || was_high == Some(false) {
                continue;
            }
            let web = self.woven(&laid, &HashMap::from([(f, s)]));
            let ok = |a: Cell, b: Cell| Self::link_by(roam, &web, a, b, true).1;
            let (a, b) = (s.split.cell, s.merge.cell);
            let low = || ok(s.from, a) && ok(a, f);
            let high = || ok(f, b) && ok(b, s.to);
            if was_low.is_none() {
                let good = low();
                lows.push((s.split.p, good));
                if !good {
                    if failed(&lows) {
                        return None;
                    }
                    continue;
                }
            }
            if was_high.is_none() {
                let good = high();
                highs.push((s.merge.p, good));
                if !good {
                    if failed(&highs) {
                        return None;
                    }
                    continue;
                }
            }
            // All five in this very web (a line proved beside another place of the other
            // node is solved again here), and the curve clear of the flyover's two links
            // that are as they were.
            let all = (was_low.is_none() || low()) && (was_high.is_none() || high()) && {
                let (curve, good) = Self::link_by(roam, &web, a, b, true);
                let pts = curve.points(s.merge.p);
                let clear = |x: Cell, y: Cell| {
                    let other = Self::link(roam, &web, x, y).points(web.nodes[&y].p);
                    let near = |p: &DVec3| other.iter().any(|o| o.distance(*p) < SLIP_CLEAR);
                    !pts.iter().any(near)
                };
                good && clear(f, s.down) && clear(s.up, f)
            };
            if all {
                return Some(s);
            }
            misses += 1;
            if misses == SLIP_TRIES {
                return None;
            }
        }
        None
    }

    /// Of the flyovers next to this one that are asked for a side curve, has none a lesser
    /// key.
    fn slip_first(&self, f: Cell) -> bool {
        let mine = (cell_key(f), f);
        let mut beside = self.ins_how(f).0;
        beside.extend(self.outs_near(f));
        !beside
            .into_iter()
            .any(|c| (cell_key(c), c) < mine && self.slip_asked(c))
    }

    /// The side curves a flyover might have, the likeliest first, by the places of the
    /// flyover and its four nodes alone: of the distances of the two new nodes from the
    /// crossing and of the stretches' slopes within the band, the sets by which the curve
    /// would hold its slope band and neither of the two links that are left would be too
    /// long for its fall or have more than [`SLIP_BOW`] to bow for; those with least to bow
    /// for first.
    fn slip_plans(&self, f: Cell) -> Vec<Slip> {
        use crate::roam::NodeKind;
        let q = &self.q;
        let (ins, outs) = (self.ins_how(f).0, self.outs_near(f));
        // The upper line lies along the diagonal on which the two numbers of a step from
        // the flyover have one sign.
        let arm = |x: Cell| (x[0] - f[0]) * (x[2] - f[2]);
        let pick = |v: &[Cell], over: bool| v.iter().copied().find(|x| (arm(*x) > 0) == over);
        let (Some(from), Some(down), Some(up), Some(to)) = (
            pick(&ins, false),
            pick(&outs, false),
            pick(&ins, true),
            pick(&outs, true),
        ) else {
            return Vec::new();
        };
        let stand = |c: Cell| self.stand(c);
        let (pf, pa, pb) = (stand(f), stand(from), stand(to));
        let flat = |d: DVec3| DVec3::new(d.x, 0.0, d.z).normalize_or_zero();
        // Both lines pass the crossing headed as they would with no side curve: along the
        // mean of the way in and the way out.
        let low = flat(flat(pf - pa) + flat(stand(down) - pf));
        let high = flat(flat(pf - stand(up)) + flat(pb - pf));
        // A long link out of the node the lower line comes from, or into the node the
        // upper line goes to, is laid beside the very link that would be cut, and near
        // where the curve begins or ends: no side curve there.
        if self.long(from).is_some() || self.ins(to).len() > self.ins_how(to).0.len() {
            return Vec::new();
        }
        let yaw = |d: DVec3| d.z.atan2(d.x);
        let leaves = self.bearings(from, &stand).1;
        let arrives = self.bearings(to, &stand).0;
        let (Some(leaves), Some(arrives)) = (
            leaves.iter().find(|e| e.0 == f).map(|e| e.1),
            arrives.iter().find(|e| e.0 == f).map(|e| e.1),
        ) else {
            return Vec::new();
        };
        let (Some(i), Some(j)) = (
            (0..4).find(|i| Self::above(f, *i) == from),
            (0..4).find(|j| Self::under(f, *j) == to),
        ) else {
            return Vec::new();
        };
        // What a line does at its other node: it runs straight through a flyover or a
        // level crossing (under the one, if it is the lower line here, and over if the
        // upper), and parts or joins by a lead anywhere else that has two lines that way.
        let kind = |c: Cell| {
            let two = self.ins_how(c).0.len() == 2 && self.outs_near(c).len() == 2;
            if two {
                self.pass(c)
            } else {
                NodeKind::MergeSplit
            }
        };
        let half = 0.5 * q.over;
        let flies = |c: Cell| {
            if kind(c) == NodeKind::Flyover {
                half
            } else {
                0.0
            }
        };
        let top = pa - DVec3::Y * flies(from);
        let foot = pb + DVec3::Y * flies(to);
        let lead = |c: Cell, lines: usize| {
            if kind(c) == NodeKind::MergeSplit && lines == 2 {
                20.0
            } else {
                0.0
            }
        };
        let ends_low = 10.0 + lead(from, self.outs(from).len());
        let ends_high = 10.0 + lead(to, self.ins(to).len());
        let (g, band) = (grade_at(-pf.y), self.roam.params.band);
        let tan = |deg: f64| deg.to_radians().tan();
        // The slope of the middle of a link, degrees: its two ends (`ends` metres in all:
        // a lead of 20 m, a change of slope of 10 m) lie at the depth's own slope, so a link
        // that is gentle on the whole is gentler still in its middle.
        let middle = |fall: f64, len: f64, ends: f64| {
            ((fall - ends * tan(g)) / (len - ends).max(1.0))
                .atan()
                .to_degrees()
        };
        // What is left of a link, from its plain ways with each of the bends the solver
        // tries (the way round a loop, much longer than the tightest way, is none of them):
        // nothing if it is too gentle even at its shortest; else how much more track than
        // the longest of them it needs to come under the band's steep end, and for one
        // that fits as it is, how far its slope is off the depth's own.
        let lack = |fall: f64, from: (DVec3, f64), to: (DVec3, f64), ends: f64| -> Option<f64> {
            let way = |r: f64| Self::ways(from.0, from.1, to.0, to.1, r).1;
            let tight = way(12.0);
            if !tight.is_finite() || middle(fall, tight, ends) < g - band + 0.1 {
                return None;
            }
            let short: Vec<f64> = [q.radius, 22.0, 18.0, 15.0, 12.0]
                .into_iter()
                .map(way)
                .filter(|l| *l <= tight + SLIP_LOOP)
                .collect();
            let off = |l: &f64| (middle(fall, *l, ends) - g).abs();
            let best = short.iter().map(off).fold(f64::INFINITY, f64::min);
            if best <= band - 0.2 {
                return Some(0.1 * best);
            }
            let need = (fall - ends * tan(g)) / tan(g + band - 0.1) + ends;
            let lack = need - short.iter().copied().fold(tight, f64::max);
            (lack <= SLIP_BOW).then_some(1.0 + lack.max(0.0))
        };
        // A stretch between a new node and the crossing: straight, its middle this much
        // steeper than the depth's own slope.
        let fall = |d: f64, s: f64| 10.0 * tan(g) + (d - 10.0) * tan(g + s);
        let grid = || {
            [60.0, 65.0, 70.0, 75.0, 80.0, 90.0]
                .into_iter()
                .flat_map(|d| [0.7, 1.4, 0.0].map(|s| (d, s)))
        };
        let lows: Vec<(f64, DVec3)> = grid()
            .filter_map(|(d, s)| {
                let a = pf - d * low + DVec3::Y * (fall(d, s) - half);
                let cost = lack(top.y - a.y, (top, leaves), (a, yaw(low)), ends_low)?;
                Some((cost + 0.001 * d, a))
            })
            .collect();
        let highs: Vec<(f64, DVec3)> = grid()
            .filter_map(|(d, s)| {
                let b = pf + d * high + DVec3::Y * (half - fall(d, s));
                let cost = lack(b.y - foot.y, (b, yaw(high)), (foot, arrives), ends_high)?;
                Some((cost + 0.001 * d, b))
            })
            .collect();
        let mut plans: Vec<(f64, DVec3, DVec3)> = Vec::new();
        for (cost_a, a) in &lows {
            for (cost_b, b) in &highs {
                let curve = Self::guess(*a, yaw(low), *b, yaw(high), q.radius).1;
                let slope = middle(a.y - b.y, curve, 50.0);
                if curve.is_finite() && (slope - g).abs() <= band - 0.3 {
                    plans.push((cost_a + cost_b + 0.1 * (slope - g).abs(), *a, *b));
                }
            }
        }
        plans.sort_by(|x, y| x.0.total_cmp(&y.0));
        let node = |cell: Cell, p: DVec3, d: DVec3| Node {
            cell,
            p,
            in_air: self.in_air(p),
            yaw: yaw(d),
        };
        plans
            .into_iter()
            .map(|(_, a, b)| Slip {
                split: node(Self::slip_cell(f, i, false), a, low),
                merge: node(Self::slip_cell(f, j, true), b, high),
                from,
                to,
                at: f,
                down,
                up,
            })
            .collect()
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
        (p, self.in_air(p))
    }

    fn in_air(&self, p: DVec3) -> bool {
        let reach = DVec3::splat(2.0);
        let region = self.roam.hollows.region(p - reach, p + reach);
        region.sd(p).0 < -1.5
    }

    /// Where a node stands, without asking whether it is in a hollow: [`Self::flat`], and
    /// with `hold` as high as its links ask ([`Self::settle`]).
    pub fn stand(&self, c: Cell) -> DVec3 {
        self.flat(c) + DVec3::Y * self.settle(c)
    }

    /// Where a node stands seen from above, at the height of its own layer there: its bent
    /// grid point nudged by its own draw (with `seek`, the best spot of hollow among that
    /// many draws) and, with `hold`, kept to the ground that its links and the long links
    /// round it allow ([`Self::rules`]). It hangs on no other node's place.
    pub fn flat(&self, c: Cell) -> DVec3 {
        if !self.q.hold {
            return self.flat_anew(c);
        }
        if let Some(p) = self.flats.read().unwrap().get(&c) {
            return *p;
        }
        let p = self.flat_anew(c);
        self.flats.write().unwrap().insert(c, p);
        p
    }

    fn flat_anew(&self, c: Cell) -> DVec3 {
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
    ///   from those for [`LONG_NEED`] and [`HOLD_ROOM`] more ([`Self::long_room`]).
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
            let ring = LONG_NEED + HOLD_ROOM + q.zone + LONG_CLEAR + LONG_STAY;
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

    /// How far above its layer a node stands, metres (under it: negative), with `hold`:
    /// its first height ([`Self::rough`]) and what it rises over that so that no link
    /// under it is left too long for its fall ([`Self::rise`]). From [`Self::flat`] of the
    /// nodes within two links of it and of those up to [`SETTLE_DEEP`] links under it.
    pub fn settle(&self, c: Cell) -> f64 {
        if !self.q.hold {
            return 0.0;
        }
        (self.rough(c) + self.rise(c, SETTLE_DEEP)).clamp(-SETTLE_MOST, SETTLE_MOST)
    }

    /// With `hold`, of the link from `a` to `b` of the layer under it: what it has to
    /// spare on the layers, metres of fall (less than nothing: what it lacks), and how much
    /// more fall it asks for than it has there.
    ///
    /// - **To spare:** its fall less the least fall it can have: the shortest it can be
    ///   laid ([`Self::guess`] with tight bends and [`SETTLE_OVER`]) at the gentle edge of
    ///   the slope band, but for its ends, which lie at the depth's own slope
    ///   ([`SETTLE_ENDS`]).
    /// - **Asked:** the fall that its length with wide bends has at the depth's own slope.
    ///
    /// Its fall is from where it leaves its top to where it comes to its foot: at a
    /// flyover that is half of [`LatticeParams::over`] above or below the node
    /// ([`Self::flies`]).
    fn margin(&self, a: Cell, b: Cell) -> (f64, f64) {
        if let Some(m) = self.margins.read().unwrap().get(&(a, b)) {
            return *m;
        }
        let flat = |x: Cell| self.flat(x);
        let heading = |v: Vec<(Cell, f64)>, x: Cell| v.iter().find(|y| y.0 == x).map(|y| y.1);
        let from = heading(self.bearings(a, &flat).1, b);
        let to = heading(self.bearings(b, &flat).0, a);
        let (Some(from), Some(to)) = (from, to) else {
            return (0.0, 0.0);
        };
        let m = self.spare(a, b, from, to);
        self.margins.write().unwrap().insert((a, b), m);
        m
    }

    /// [`Self::margin`] of a link that leaves `a` on the heading `from` and comes to `b` on
    /// the heading `to`.
    fn spare(&self, a: Cell, b: Cell, from: f64, to: f64) -> (f64, f64) {
        let (pa, pb) = (self.flat(a), self.flat(b));
        let (least, wide) = Self::guess(pa, from, pb, to, self.q.radius);
        let k = Self::layer(a);
        let g = grade_at(0.5 * (self.depth(k) + self.depth(k + 1)));
        let own = g.to_radians().tan();
        let gentle = (g - self.roam.params.band + 0.1).to_radians().tan();
        // A lead where its node has two lines that side.
        let leads = (self.outs(a).len() == 2) as u8 + (self.ins(b).len() == 2) as u8;
        let ends = SETTLE_ENDS.0 + SETTLE_ENDS.1 * f64::from(leads);
        let fall = pa.y + self.flies(a, a, b) - pb.y - self.flies(b, a, b);
        (
            fall - ends * own - (least - ends).max(0.0) * gentle,
            wide * own - fall,
        )
    }

    /// The turn a node's own draw asks of its heading, radians (to the right: a heading
    /// rises to the right): up to [`LatticeParams::turn`] either way, and none where its
    /// two lines run straight through.
    fn turn_asked(&self, c: Cell) -> f64 {
        if self.q.turn <= 0.0 {
            return 0.0;
        }
        let two = self.ins_how(c).0.len() == 2 && self.outs_near(c).len() == 2;
        if two && self.pass(c) != crate::roam::NodeKind::MergeSplit {
            return 0.0;
        }
        let mut rng = Rng::new(self.roam.seed, cell_key(c), P_TURN);
        rng.range(-1.0, 1.0) * self.q.turn.to_radians()
    }

    /// How far a node's heading is turned off the middle of its lines, radians: what its
    /// draw asks ([`Self::turn_asked`]), or the first of [`TURN_PARTS`] of that which
    /// leaves each of its links its fall, or nothing.
    ///
    /// A link is left its fall if it then has [`TURN_SPARE`] to spare on the layers
    /// ([`Self::spare`]: a line that leaves or arrives off its straight way is longer), or
    /// no less than with this node not turned. Each link is judged twice: with the node at
    /// its other end not turned, and turned as that node's own draw asks. So a node's turn
    /// hangs on no other node's.
    pub fn turn(&self, c: Cell) -> f64 {
        let asked = self.turn_asked(c);
        if asked == 0.0 {
            return 0.0;
        }
        if let Some(t) = self.turns.read().unwrap().get(&c) {
            return *t;
        }
        let flat = |x: Cell| self.flat(x);
        let heading = |v: Vec<(Cell, f64)>, x: Cell| v.iter().find(|y| y.0 == x).map(|y| y.1);
        let ins = self.ins_how(c).0.into_iter().map(|u| (u, c));
        let outs = self.outs_near(c).into_iter().map(|m| (c, m));
        // Each link with the heading it has at its other node, that node not turned and
        // turned as asked.
        let mut cases: Vec<((Cell, Cell), f64)> = Vec::new();
        for (a, b) in ins.chain(outs) {
            let other = if a == c { b } else { a };
            let theirs = self.turn_asked(other);
            for by in [0.0, theirs] {
                let (to_other, from_other) = self.bearings_by(other, by, &flat);
                let there = heading(if a == c { to_other } else { from_other }, c);
                cases.extend(there.map(|t| ((a, b), t)));
                if theirs == 0.0 {
                    break;
                }
            }
        }
        let here_at = |by: f64, (a, b): (Cell, Cell)| {
            let (to_here, from_here) = self.bearings_by(c, by, &flat);
            heading(
                if a == c { from_here } else { to_here },
                if a == c { b } else { a },
            )
        };
        let spare_at = |by: f64, link: (Cell, Cell), there: f64| {
            let (a, b) = link;
            let Some(here) = here_at(by, link) else {
                return f64::NEG_INFINITY;
            };
            let (from, to) = if a == c { (here, there) } else { (there, here) };
            self.spare(a, b, from, to).0
        };
        // How far off its straight line the link's heading is here.
        let off_at = |by: f64, link: (Cell, Cell)| {
            let d = flat(link.1) - flat(link.0);
            here_at(by, link).map_or(f64::INFINITY, |h| wrap(h - d.z.atan2(d.x)).abs())
        };
        let fits = |by: f64| {
            cases.iter().all(|(link, there)| {
                let spare = spare_at(by, *link, *there);
                let off = off_at(by, *link);
                (spare >= TURN_SPARE || spare >= spare_at(0.0, *link, *there))
                    && (off <= TURN_OFF || off <= off_at(0.0, *link))
            })
        };
        let found = TURN_PARTS
            .iter()
            .map(|part| part * asked)
            .find(|by| fits(*by))
            .unwrap_or(0.0);
        self.turns.write().unwrap().insert(c, found);
        found
    }

    /// A node's first height over its layer, from its own links alone ([`Self::margin`]).
    ///
    /// - **It leaves each link its fall.** Of what a link has to spare, the node at its top
    ///   may sink by half and the node at its foot rise by half, no more; where a link
    ///   lacks fall the top rises and the foot sinks, each by the whole of what lacks,
    ///   since the other may not be free to. Where a node cannot do both (a line in and a
    ///   line out both too long) it stands midway, and [`Self::rise`] mends what is left.
    /// - **Within that, as its links ask**: each asks for the fall that its length with
    ///   wide bends would have at its depth's own slope, and the node takes [`SETTLE`] of
    ///   the mean of what they ask, [`SETTLE_MOST`] at most. So a link between two nodes
    ///   pushed together falls less and has less to bow for.
    fn rough(&self, c: Cell) -> f64 {
        if let Some(up) = self.roughs.read().unwrap().get(&c) {
            return *up;
        }
        let spare = |margin: f64| if margin < 0.0 { margin } else { 0.5 * margin };
        let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
        let mut asks = Vec::new();
        for u in self.ins_how(c).0 {
            let (margin, ask) = self.margin(u, c);
            hi = hi.min(spare(margin));
            asks.push(-ask);
        }
        for m in self.outs_near(c) {
            let (margin, ask) = self.margin(c, m);
            lo = lo.max(-spare(margin));
            asks.push(ask);
        }
        let up = if asks.is_empty() {
            0.0
        } else if lo > hi {
            0.5 * (lo + hi)
        } else {
            (SETTLE * asks.iter().sum::<f64>() / asks.len() as f64).clamp(lo, hi)
        };
        let up = up.clamp(-SETTLE_MOST, SETTLE_MOST);
        self.roughs.write().unwrap().insert(c, up);
        up
    }

    /// How far a node rises over its first height so that no link under it lacks fall: by
    /// what its link lacks once both its nodes stand at their first heights, and by what
    /// the node at the link's foot rises in its turn for the links under that one. Followed
    /// `deep` links down: a link lacks fall after this only where what it lacks comes from
    /// further down than that, or its node would rise past [`SETTLE_MOST`].
    fn rise(&self, c: Cell, deep: u32) -> f64 {
        if deep == 0 {
            return 0.0;
        }
        let needs = self.outs_near(c).into_iter().map(|m| {
            let spare = self.margin(c, m).0 + self.rough(c) - self.rough(m);
            self.rise(m, deep - 1) - spare
        });
        needs.fold(0.0, f64::max)
    }

    /// A guess at the length of a link from its nodes' places and the headings it leaves
    /// and arrives on, seen from above, before anything is solved: straight on for
    /// [`GUESS_LEAD`] at each end, and between those a bend, a straight and a bend. The
    /// shortest it can be laid (bends of 12 m, and [`SETTLE_OVER`], which as measured
    /// covers what the solver's easing adds), and its length with bends of `radius`, which
    /// is never taken for more than [`GUESS_WIDE`] over the shortest.
    fn guess(a: DVec3, from: f64, b: DVec3, to: f64, radius: f64) -> (f64, f64) {
        let (tight, wide) = Self::ways(a, from, b, to, radius);
        (tight + SETTLE_OVER, wide.clamp(tight, tight + GUESS_WIDE))
    }

    /// The two lengths [`Self::guess`] is made from, as they come: with bends of 12 m and
    /// with bends of `radius` (infinite where no such way is).
    fn ways(a: DVec3, from: f64, b: DVec3, to: f64, radius: f64) -> (f64, f64) {
        let dir = |y: f64| DVec3::new(y.cos(), 0.0, y.sin());
        let (p0, p1) = (a + GUESS_LEAD * dir(from), b - GUESS_LEAD * dir(to));
        let way = |r: f64| 2.0 * GUESS_LEAD + crate::roam::way_home_by(p0, from, p1, to, r, None).0;
        (way(12.0), way(radius))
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
        self.near_by(c, self.turn(c), place)
    }

    /// [`Self::near`] with the node's heading turned by `turn` off the middle of its lines
    /// (not where its two lines run straight through).
    #[allow(clippy::type_complexity)]
    fn near_by(
        &self,
        c: Cell,
        turn: f64,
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
        let two = ins.len() == 2 && outs.len() == 2;
        if two && self.pass(c) != crate::roam::NodeKind::MergeSplit {
            let through = flat(ins[0].0 + outs[0].0) + flat(ins[1].0 + outs[1].0);
            if through.length() > 0.2 {
                yaw = through.z.atan2(through.x);
            }
        } else {
            yaw = wrap(yaw + turn);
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
        self.bearings_by(c, self.turn(c), place)
    }

    /// [`Self::bearings`] with the node's heading turned by `turn` ([`Self::near_by`]).
    #[allow(clippy::type_complexity)]
    fn bearings_by(
        &self,
        c: Cell,
        turn: f64,
        place: &dyn Fn(Cell) -> DVec3,
    ) -> (Vec<(Cell, f64)>, Vec<(Cell, f64)>) {
        let (ins, outs, yaw) = self.near_by(c, turn, place);
        let two = ins.len() == 2 && outs.len() == 2;
        let through = two && self.pass(c) != crate::roam::NodeKind::MergeSplit;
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
        if let Some((f, _, merge)) = Self::slip_of(c) {
            let s = self.slip(f)?;
            let n = if merge { s.merge } else { s.split };
            return (n.cell == c).then_some(n);
        }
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
        let laid = lat.laid(cells, &[], false);
        // The side curves of the flyovers in the web. (A link to a node outside it is left
        // out whether or not that node has one.)
        let slips: HashMap<Cell, Slip> = if q.slip <= 0.0 {
            HashMap::new()
        } else {
            let found = rows(false, laid.cells.len(), |i| lat.slip(laid.cells[i]));
            let found = laid.cells.iter().zip(found);
            found.filter_map(|(c, s)| Some((*c, s?))).collect()
        };
        lat.woven(&laid, &slips)
    }

    /// Where these nodes stand, and the lines of each. The nodes of `ring` are only
    /// placed: lines to them are kept, they have none of their own.
    fn laid(&self, cells: Vec<Cell>, ring: &[Cell], serial: bool) -> Laid {
        let all: Vec<Cell> = cells.iter().chain(ring).copied().collect();
        let placed = rows(serial, all.len(), |i| self.place(all[i]));
        let at: HashMap<Cell, (DVec3, bool)> = all.iter().copied().zip(placed).collect();
        let place = |c: Cell| at.get(&c).map_or_else(|| self.place(c).0, |x| x.0);
        let lines = rows(serial, cells.len(), |i| self.lines(cells[i], &place));
        Laid { cells, at, lines }
    }

    /// The web of nodes that are laid, with these side curves.
    fn woven(&self, laid: &Laid, slips: &HashMap<Cell, Slip>) -> Web {
        let at = &laid.at;
        let slip = |c: Cell| -> Option<Slip> { slips.get(&c).copied() };
        let mut web = Web::default();
        for (c, (ins, outs, yaw)) in laid.cells.iter().zip(&laid.lines) {
            let (p, in_air) = at[c];
            web.nodes.insert(
                *c,
                Node {
                    cell: *c,
                    p,
                    in_air,
                    yaw: *yaw,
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
                    self.pass(*c)
                };
                web.set.insert(*c, kind);
            }
            // A link that a side curve cuts goes to the curve's node on it: the lower line
            // of a flyover comes in from its split, the upper goes out to its merge.
            let arm = |a: Cell, b: Cell| (b[0] - a[0]) * (b[2] - a[2]);
            let foot = |a: Cell, b: Cell| match arm(a, b) {
                s if s > 0 => slip(a).map_or(b, |x| x.merge.cell),
                s if s < 0 => slip(b).map_or(b, |x| x.split.cell),
                _ => b,
            };
            let top = |a: Cell, b: Cell| match arm(a, b) {
                s if s > 0 => slip(a).map_or(a, |x| x.merge.cell),
                s if s < 0 => slip(b).map_or(a, |x| x.split.cell),
                _ => a,
            };
            let there = |x: &Cell| at.contains_key(&Self::slip_of(*x).map_or(*x, |s| s.0));
            let ins: Vec<Cell> = ins.iter().map(|u| top(*u, *c)).filter(there).collect();
            let outs: Vec<Cell> = outs.iter().map(|m| foot(*c, *m)).filter(there).collect();
            if !ins.is_empty() {
                web.ins.insert(*c, ins);
            }
            if !outs.is_empty() {
                web.outs.insert(*c, outs);
            }
        }
        // The nodes that are only placed (their heading is not asked for).
        for (c, (p, in_air)) in at {
            web.nodes.entry(*c).or_insert(Node {
                cell: *c,
                p: *p,
                in_air: *in_air,
                yaw: 0.0,
            });
        }
        // The side curves' own nodes, with their lines in order from left to right.
        for (f, s) in slips {
            let (a, b) = (s.split, s.merge);
            let side = |n: &Node, d: DVec3| wrap(d.z.atan2(d.x) - n.yaw);
            let across = b.p - a.p;
            let ordered = |n: &Node, other: Cell| {
                if side(n, across) < 0.0 {
                    vec![other, *f]
                } else {
                    vec![*f, other]
                }
            };
            web.outs.insert(a.cell, ordered(&a, b.cell));
            web.ins.insert(b.cell, ordered(&b, a.cell));
            if at.contains_key(&s.from) {
                web.ins.insert(a.cell, vec![s.from]);
            }
            if at.contains_key(&s.to) {
                web.outs.insert(b.cell, vec![s.to]);
            }
            web.nodes.insert(a.cell, a);
            web.nodes.insert(b.cell, b);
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
        // A side curve keeps within reach of its flyover; what it cuts off a link keeps to
        // that link's box.
        let at = |c: Cell| web.nodes.get(&c).map_or_else(|| self.stand(c), |n| n.p);
        let (a, b) = match (Self::slip_of(a), Self::slip_of(b)) {
            (Some((f, _, false)), Some(_)) => {
                let mid = at(f);
                let far = |c: Cell| (at(c).x - mid.x).hypot(at(c).z - mid.z);
                return Pen::zone_only(mid, mid, far(a).max(far(b)) + SLIP_MARGIN);
            }
            (Some((f, i, false)), _) | (_, Some((f, i, false))) => (Self::above(f, i), f),
            (Some((f, i, true)), _) | (_, Some((f, i, true))) => (f, Self::under(f, i)),
            (None, None) => (a, b),
        };
        let k = Self::layer(a);
        Pen {
            quad: [
                at(a),
                self.corner(b[0], a[2], k),
                at(b),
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

    /// Where the link from `a` to `b` may go ([`Keep`]).
    pub fn keep(roam: &Roam, web: &Web, a: Cell, b: Cell) -> Keep {
        let ask = (roam.params.lat.radius, (false, false));
        let turns = (None, (0.0, 0.0));
        Self::asked(roam, web, (a, b), ask, &[], turns, |_, _, keep| *keep)
    }

    fn solved(ask: link::Ask, dials: &Dials, keep: &Keep) -> (Link, bool) {
        let l = link::solve(ask, dials);
        let kept = keep.keeps(&l);
        (l, kept)
    }

    /// [`Self::solved`] without the own-side rule beside a long link ([`Keep::eased`]).
    fn solved_eased(ask: link::Ask, dials: &Dials, keep: &Keep) -> (Link, bool) {
        Self::solved(ask, dials, &keep.eased())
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
        f: impl FnOnce(link::Ask, &Dials, &Keep) -> T,
    ) -> T {
        let (na, nb) = (&web.nodes[&a], &web.nodes[&b]);
        let k = Self::gap(a, b);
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
        // An ordinary link keeps to its own side of a node where it has a sister
        // (`sides`): the side its lead takes it to (a lead of +1 curves left, and a heading
        // rises to the right), if its other node is on that side too; where the node's two
        // lines run straight through, the side its other node is on.
        let own = |c: Cell, n: &Node, end: &link::End, far: DVec3| {
            let off = n.yaw.cos() * (far.z - n.p.z) - n.yaw.sin() * (far.x - n.p.x);
            let side = if end.lead != 0.0 {
                -end.lead
            } else if web.passes(c) {
                off.signum()
            } else {
                0.0
            };
            (side != 0.0 && side * off > 0.0).then_some((n.p, n.yaw, side))
        };
        let plain = q.sides
            && !Self::is_long(a, b)
            && Self::slip_of(a).is_none()
            && Self::slip_of(b).is_none();
        // The ends at which the link's other line is a long link ([`Keep::eased`]).
        let none: Vec<Cell> = Vec::new();
        let lines = |of: Option<&Vec<Cell>>| of.unwrap_or(&none).clone();
        let beside = [
            lines(web.outs.get(&a)).iter().any(|m| Self::is_long(a, *m)),
            lines(web.ins.get(&b)).iter().any(|u| Self::is_long(*u, b)),
        ];
        // Where a node's two lines run straight through, a line out of it keeps ahead of
        // it and a line into it behind it as well (`Keep::ahead`): there a line in and
        // the other line's way out leave on one side, and near the top the line that
        // leaves over the node comes down to the height of the line that came in under it.
        let through =
            |c: Cell, n: &Node, way: f64| (plain && web.passes(c)).then_some((n.p, n.yaw, way));
        let keep = Keep {
            pen,
            sides: if plain {
                [own(a, na, &from_end, nb.p), own(b, nb, &to_end, na.p)]
            } else {
                [None, None]
            },
            ahead: [through(a, na, 1.0), through(b, nb, -1.0)],
            beside,
            every: if q.turn > 0.0 { 4 } else { 8 },
        };
        f(ask, &dials, &keep)
    }

    /// The link from `a` to `b` as real pieces, in its box: a bend, a straight and a bend
    /// with the widest bends that fit; bowed out to one side where it is too short for its
    /// fall (or by its own draw, with `sweep`); round a loop only if nothing else holds the
    /// slope band. With `roam` it first tries roaming for air inside its box.
    pub fn link(roam: &Roam, web: &Web, a: Cell, b: Cell) -> Link {
        Self::link_by(roam, web, a, b, false).0
    }

    /// [`Self::link`], and whether the link is known to be as it should: on its nodes,
    /// within its slope band and inside its box. With `quick` only the first of what
    /// `link` tries is tried (the plain link, then a few bows with bends of 12 m or
    /// wider): where that finds a link, `link` finds one too.
    ///
    /// Beside a long link (the other line out of `a`, or into `b`) the own-side rule
    /// ([`Keep`]) is asked of the plain link and of the bows only. A link that would have
    /// to go the long way round or round a loop to keep to its own side there is laid
    /// without the rule at that end instead ([`Keep::eased`]): such a loop stood over or
    /// under the long link's first stretch, and no way of the long link was clear of it.
    /// The long link keeps clear of its sisters by itself ([`Self::long_link`]).
    fn link_by(roam: &Roam, web: &Web, a: Cell, b: Cell, quick: bool) -> (Link, bool) {
        if Self::is_long(a, b) {
            let l = Self::long_link(roam, web, a, b);
            let good = l.miss.is_none();
            return (l, good);
        }
        let keep = Self::keep(roam, web, a, b);
        if (0..2).any(|i| keep.beside[i] && keep.sides[i].is_some()) {
            let (l, good) = Self::ordinary(roam, web, a, b, quick, Some(false));
            if good {
                return (l, true);
            }
            return Self::ordinary(roam, web, a, b, quick, Some(true));
        }
        Self::ordinary(roam, web, a, b, quick, None)
    }

    /// [`Self::link_by`] of an ordinary link. `beside` is `None` where no long link is
    /// beside it. Beside one: `Some(false)` asks the own-side rule at every end and tries
    /// the plain link and the bows only; `Some(true)` leaves the rule out beside the long
    /// link and tries everything.
    fn ordinary(
        roam: &Roam,
        web: &Web,
        a: Cell,
        b: Cell,
        quick: bool,
        beside: Option<bool>,
    ) -> (Link, bool) {
        let solve: fn(link::Ask, &Dials, &Keep) -> (Link, bool) = if beside == Some(true) {
            Self::solved_eased
        } else {
            Self::solved
        };
        let all = beside != Some(false);
        let attempt = |radius: f64, ways: (bool, bool), first: &[Piece]| {
            let turns = (None, (0.0, 0.0));
            Self::asked(roam, web, (a, b), (radius, ways), first, turns, solve)
        };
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
            let (l, kept) = attempt(radii[0], (true, false), &[]);
            if l.miss.is_none() && kept {
                return (l, true);
            }
        }
        // A bow to one side: one bend laid before the way home.
        let bow = |radius: f64, angle: f64| -> Option<Link> {
            let dials = Dials {
                radius,
                ..Default::default()
            };
            let first = [link::bend(angle, v, 0.0, &dials)?];
            let (l, kept) = attempt(radius, (false, false), &first);
            (l.miss.is_none() && kept).then_some(l)
        };
        if q.sweep > 0.0 {
            let mut rng = Rng::new(roam.seed, key, P_LINK ^ 1);
            let angle = rng.range(0.3 * q.sweep, q.sweep) * rng.sign();
            if let Some(l) = radii.iter().find_map(|r| bow(*r, angle)) {
                return (l, true);
            }
        }
        // The plain link with the widest bends that fit; one that is not as it should be is
        // kept in case nothing better comes.
        // Of those that miss their slope, the one that misses it by least.
        let own = crate::roam::grade_at(-0.5 * (na.p.y + nb.p.y));
        let worth = |l: &Link, kept: bool| {
            let off = match l.miss {
                None => 0.0,
                Some(Miss::NoWay) => f64::INFINITY,
                Some(_) => (l.grade - own).abs(),
            };
            (l.miss.is_none(), kept, -off)
        };
        let mut spare: Option<(Link, bool)> = None;
        let (mut steep, mut astray) = (false, false);
        for r in &radii {
            let (l, kept) = attempt(*r, (false, false), &[]);
            if l.miss.is_none() && kept {
                return (l, true);
            }
            steep |= l.miss == Some(Miss::Steep);
            astray |= l.miss.is_none() && !kept;
            if spare
                .as_ref()
                .is_none_or(|old| worth(&l, kept) > worth(&old.0, old.1))
            {
                spare = Some((l, kept));
            }
        }
        if steep || astray {
            // Too short for its fall: it lengthens itself. A bow before a loop, and no bend
            // under 12 m unless nothing else fits. One that holds its slope but leaves its
            // box (its two ends ask for a way home that swings wide: 4 links in 15,000
            // with the nodes pushed 45 m) tries the same other ways round.
            // Beside a long link it bows to its own side of the junction (a turtle's angle
            // is to the left, as a lead of +1 is), away from the long link's turns, if it
            // can.
            let lead = roam.ends(web, a, b).0.lead;
            let long_out = web.outs[&a].iter().any(|m| Self::is_long(a, *m));
            let ways: &[&[f64]] = if long_out && lead != 0.0 {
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
                            let (l, kept) = Self::asked(roam, web, (a, b), ask, &[], turns, solve);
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
                    let (l, kept) = attempt(*r, (false, true), &[]);
                    (l.miss.is_none() && (kept || !in_box)).then_some(l)
                })
            };
            let wide: Vec<f64> = radii.iter().copied().filter(|r| *r >= 12.0).collect();
            let tight: Vec<f64> = radii.iter().copied().filter(|r| *r < 12.0).collect();
            let small = [20.0_f64, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0];
            let large = [100.0_f64, 120.0, 140.0];
            let few: Vec<f64> = wide
                .iter()
                .copied()
                .filter(|r| *r == radii[0] || *r == 18.0 || *r == 12.0)
                .collect();
            // What a side curve leaves of a link is half a link with a whole link's
            // turning to do, and most are too short for their fall: one bow, its angle
            // sought between too steep and too gentle, with the widest bends that do it.
            if Self::slip_of(a).is_some() != Self::slip_of(b).is_some() {
                let sought = few.iter().filter(|r| **r <= 18.0).find_map(|r| {
                    let dials = Dials {
                        radius: *r,
                        ..Default::default()
                    };
                    let mut best: Option<Link> = None;
                    for sign in [1.0, -1.0] {
                        let (mut least, mut most) = (5.0_f64, 115.0_f64);
                        for _ in 0..6 {
                            let deg = 0.5 * (least + most);
                            let Some(first) = link::bend(sign * deg.to_radians(), v, 0.0, &dials)
                            else {
                                least = deg;
                                continue;
                            };
                            let ways = (false, false);
                            let (l, kept) = attempt(*r, ways, &[first]);
                            match (l.miss, kept) {
                                (None, true) => {
                                    if best.as_ref().is_none_or(|x| l.turned < x.turned) {
                                        best = Some(l);
                                    }
                                    break;
                                }
                                (Some(Miss::Steep), _) => least = deg,
                                _ => most = deg,
                            }
                        }
                    }
                    best
                });
                if let Some(l) = sought {
                    return (l, true);
                }
                if quick {
                    return (spare.unwrap().0, false);
                }
            }
            if quick {
                return match bows(&few, &[30.0, 50.0, 70.0]) {
                    Some(l) => (l, true),
                    None => (spare.unwrap().0, false),
                };
            }
            for set in [&wide, &tight] {
                let found = bows(set, &small).or_else(|| bows(set, &large));
                let found = match found {
                    None if all => round(set).or_else(|| looped(set, true)),
                    found => found,
                };
                if let Some(l) = found {
                    return (l, true);
                }
            }
            if steep && all {
                if let Some(l) = looped(&radii, false) {
                    return (l, false);
                }
            }
        }
        (spare.unwrap().0, false)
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
    ///
    /// A switchback's and an oval's lap is a hairpin, a leg, a hairpin and a leg. With
    /// hairpins of one size the second leg lies right under the link's first stretch and
    /// its node. With the second the tighter ([`LatticeParams::lap_switchback`],
    /// [`LatticeParams::lap_oval`]) it lies to the inside of them, and of the ways that
    /// are as they should be the link takes the first that passes under neither its own
    /// start nor a line into `a` ([`under_its_start`], [`passes_under`]), if there is one.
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
        // A lap's two hairpins, and whether the second is the tighter.
        let hairpins = |how: How| {
            if how == How::Switchback {
                q.lap_switchback
            } else {
                q.lap_oval
            }
        };
        let tightens = |how: How| how != How::Spiral && hairpins(how).1 < hairpins(how).0;
        // The last [`LAP_INTO`] metres of each line into `a`: what a lap that tightens
        // had better not pass under.
        let mut into: Vec<DVec3> = Vec::new();
        if tightens(How::Switchback) || tightens(How::Oval) {
            let last = (LAP_INTO / crate::roam::STEP).ceil() as usize + 1;
            for u in web.ins.get(&a).unwrap_or(&none) {
                let pts = Self::link(roam, web, *u, a).points(na.p);
                into.extend(&pts[pts.len().saturating_sub(last)..]);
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
                        // Two hairpins of one size bring the second leg back onto the
                        // first stretch's own line, one lap lower: right under the node.
                        // With the second the tighter, the leg comes back to the inside
                        // of that line.
                        let (wide, tight) = hairpins(how);
                        for leg in legs {
                            for (part, home) in parts(r.min(13.5)) {
                                let (Some(half), Some(back), Some(more)) =
                                    (bend(wide, 0.5), bend(tight, 0.5), bend(r, part.max(0.02)))
                                else {
                                    continue;
                                };
                                let leg = Piece::Straight { len: leg };
                                let mut first = vec![half, leg, back, leg];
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
                // Of a lap that tightens: the first way that is as it should be and passes
                // under neither its own start nor a line into its node; failing that, the
                // first that is as it should be.
                let mut under: Option<Link> = None;
                for (_, i, home, sides, turns) in tries {
                    let ways = (home, (false, false));
                    let turns = (Some(sides), turns);
                    let (mut l, kept) =
                        Self::asked(roam, web, (a, b), ways, &firsts[i].1, turns, Self::solved);
                    l.how = how;
                    let pts = l.points(nb.p);
                    let free = clear_of_itself(&pts)
                        && sisters.iter().all(|(node, s)| clear_of(&pts, s, *node));
                    // Of the ways that are not as they should be, the least harm: on its
                    // nodes and its slope; then clear of itself and of its sisters, though
                    // up to [`LONG_SLACK`] out of its room; then in its room.
                    let from = |p: DVec3, n: DVec3| (p.x - n.x).hypot(p.z - n.z);
                    let near_room = kept
                        || l.samples.iter().all(|s| {
                            let p = s.frame.pos;
                            from(p, na.p).min(from(p, nb.p)) <= zone + LONG_SLACK
                        });
                    let score = if l.miss.is_none() && kept && free {
                        7
                    } else {
                        l.miss.is_none() as u8 * 4 + (free && near_room) as u8 * 2 + kept as u8
                    };
                    if score == 7 {
                        let alone = !tightens(how)
                            || !(under_its_start(&pts)
                                || passes_under(&into, &pts, lap_deep(&pts)));
                        if alone {
                            return l;
                        }
                        under.get_or_insert(l);
                    } else if spare.as_ref().is_none_or(|x| score > x.0) {
                        spare = Some((score, l));
                    }
                }
                if let Some(l) = under {
                    return l;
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

/// Where a link may go: its box, and its own side of each node where it has a sister
/// ([`LatticeParams::sides`]).
///
/// Within [`LatticeParams::zone`] of a node a link's box lets it go anywhere, so it could
/// cross the line it had just parted from, or was about to join. Two cases were found.
/// With nodes pushed off the grid and held, a short link between two that stand near each
/// other takes a long way round to lose its fall and crossed its sister 50 to 60 m from
/// their node (1 pair of sisters in 20 to 30 near the top). And as the lattice stands, at
/// a flyover near the top, the line that leaves 2.75 m over the node goes a long way
/// round to lose that height and came back through the line under it 24 to 45 m from the
/// node (up to 5 pairs in 150). So from [`SIDE_FROM`] to [`SIDE_TO`] metres from such a
/// node, seen from above, a link keeps [`SIDE_KEEP`] or more to its own side of the
/// node's heading. Its sister keeps to the other side by the same rule, which hangs on
/// the link and its node alone; further out each is in its own box.
///
/// A third case is a line into a node and a line out of it, at a flyover: the two lines
/// run straight through, so a line in and the other line's way out are on one side, and
/// near the top the line that leaves over the node is soon as low as the line that came
/// in under it. With nodes pushed and held carts would have touched on 1 such pair in
/// 9,000 and on 2 in 3,400 with the headings turned (8 and 6 within [`APART`]). So at a
/// node whose two lines run straight through, over the same distances, a line out keeps
/// [`SIDE_KEEP`] or more ahead of the node along its heading and a line in as far behind
/// it ([`Self::ahead`]).
#[derive(Clone, Copy, Debug)]
pub struct Keep {
    pub pen: Pen,
    /// At each end where the link has a sister: the node's place and heading, and the side
    /// of that heading the link keeps to (+1: the right).
    pub sides: [Option<(DVec3, f64, f64)>; 2],
    /// At each end where the node's two lines run straight through it (a flyover, a level
    /// crossing): the node's place and heading, and whether the link keeps ahead of the
    /// node (+1: it leaves it) or behind it (-1: it comes to it).
    pub ahead: [Option<(DVec3, f64, f64)>; 2],
    /// At each end: is the link's other line there a long link ([`Self::eased`]).
    pub beside: [bool; 2],
    /// The link is checked at every so many of its samples: 8, and 4 where junction
    /// headings are turned ([`LatticeParams::turn`]), since a link that leaves its node far
    /// off its straight line comes back into its box late and can graze the box's edge
    /// between two checks (0.5 to 0.7 m outside on 4 links in 1,000).
    pub every: usize,
}

impl Keep {
    /// The same without the own-side rule at an end where the link's other line is a long
    /// link: what an ordinary link is held to there if neither the plain link nor a bow
    /// keeps to its own side ([`Lattice::link`]).
    pub fn eased(&self) -> Keep {
        let mut keep = *self;
        for i in 0..2 {
            if keep.beside[i] {
                keep.sides[i] = None;
            }
        }
        keep
    }

    /// Does a link keep to it, checked at every [`Self::every`] of its samples.
    pub fn keeps(&self, l: &Link) -> bool {
        l.samples
            .iter()
            .step_by(self.every)
            .all(|s| self.holds(s.frame.pos))
    }

    pub fn holds(&self, p: DVec3) -> bool {
        self.pen.holds(p)
            && self.sides.iter().flatten().all(|(n, yaw, side)| {
                let (dx, dz) = (p.x - n.x, p.z - n.z);
                !(SIDE_FROM..=SIDE_TO).contains(&dx.hypot(dz))
                    || side * (yaw.cos() * dz - yaw.sin() * dx) >= SIDE_KEEP
            })
            && self.ahead.iter().flatten().all(|(n, yaw, way)| {
                let (dx, dz) = (p.x - n.x, p.z - n.z);
                !(SIDE_FROM..=SIDE_TO).contains(&dx.hypot(dz))
                    || way * (yaw.cos() * dx + yaw.sin() * dz) >= SIDE_KEEP
            })
    }
}

pub const SIDE_FROM: f64 = 32.0;
pub const SIDE_TO: f64 = 62.0;
pub const SIDE_KEEP: f64 = 2.5;

/// With [`LatticeParams::turn`]: the parts of the turn its draw asks that a node tries, the
/// whole first, and the fall each of its links is to keep to spare on the layers, metres
/// ([`Lattice::turn`]).
pub const TURN_PARTS: [f64; 3] = [1.0, 0.6, 0.3];
pub const TURN_SPARE: f64 = 0.5;

/// With [`LatticeParams::turn`]: the furthest a turn may take a link's heading at its node
/// off the straight line to its other node, radians, unless it was further off unturned.
/// A link's box is a corner of about 90 degrees at its node, and only within
/// [`LatticeParams::zone`] of the node may the link be outside it. With the bare draw one
/// link in 2,000 found no way in its box (its heading 86 degrees off its straight line,
/// 51 unturned). At 55 degrees half the turns are cut to nothing; at 65 and at 75 no link
/// is amiss on two seeds and two depths, and at 75 nearly the whole of the draw is kept.
pub const TURN_OFF: f64 = 75.0 * std::f64::consts::PI / 180.0;

/// A long link keeps this far, seen from above, from where any track it is not joined to
/// may be, metres.
pub const LONG_CLEAR: f64 = 12.0;

/// A long link that finds no way in its room that is clear of the lines it shares a node
/// with takes one that is clear of them and up to this far out of its room, metres, rather
/// than one through its sister: nothing it is not joined to then comes within
/// [`LONG_CLEAR`] less this, seen from above. One long link in about 1,500 needs it (5 km
/// down, where bends ease in and out over 14 m and the middles of its turns stand nearer
/// than that: no way home on its own side had a straight left, and the next wider turn
/// was 1.8 m out of its room).
pub const LONG_SLACK: f64 = 3.0;

/// The hairpins of a lap that tightens, metres of radius: a switchback's two, an oval's
/// two ([`LatticeParams::lap_switchback`], [`LatticeParams::lap_oval`]). A switchback's
/// lower leg then runs about 20 m to the inside of its first stretch, an oval's 10.5 m.
pub const LAP_TIGHT: [(f64, f64); 2] = [(18.0, 8.0), (16.5, 10.0)];

/// What a lap that tightens had better not pass under ([`passes_under`]): its own first
/// [`LAP_OWN`] metres and the last [`LAP_INTO`] metres of a line into its node, within
/// [`LAP_CLEAR`] seen from above (the distance at which the caves take a track's rock away)
/// and from [`LAP_UNDER`]'s metres lower down to its share of the link's own fall
/// ([`lap_deep`]: the link's foot is under its top, so its last stretch is not counted;
/// its fall is 34 to 39 m near the top and about 43 m further down).
pub const LAP_CLEAR: f64 = 8.2;
pub const LAP_UNDER: (f64, f64) = (2.0, 0.8);
pub const LAP_OWN: f64 = 40.0;
pub const LAP_INTO: f64 = 50.0;

/// The least room a long link is laid in, metres ([`Lattice::long_room`]): a column with
/// less has none.
pub const LONG_NEED: f64 = 55.0;

/// Two passes of track are apart if they are this far apart in height, or this far apart
/// seen from above, metres (the stacked trestle of W1 holds levels 4.5 m apart and more).
pub const APART: f64 = 5.0;

/// Within this of the node two tracks share they are one junction, metres, where carts
/// are slow enough for two leads to have parted by then ([`junction_at`]).
pub const JUNCTION: f64 = 25.0;

/// Within this of a node at this depth two tracks that share it are one junction, metres:
/// [`JUNCTION`], or further where carts are fast. A lead is no tighter than a flat turn
/// may be at the depth's speed, so far down two lines that part by leads take longer to
/// stand [`APART`]: 25 m on, 4.2 to 4.7 m at 5 km down, and every way of a long link then
/// failed against its sister. This is where they have parted, and 4 m more.
pub fn junction_at(depth: f64) -> f64 {
    let d = Dials::default();
    let v = link::speed_at(depth);
    let radius = v * v / (9.81 * d.lead_pull.tan());
    // A lead turns by its length less its ease over its radius, and is half its length
    // on when it has; each of the two lines then gains that much to its side a metre.
    let parted = 0.5 * d.lead_len + 0.5 * APART * radius / (d.lead_len - crate::track::EASE_LEN);
    JUNCTION.max(parted + 4.0)
}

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

/// How far under a point a pass of this link's track still counts as under it, metres
/// ([`LAP_UNDER`]): a share of the link's own fall.
pub fn lap_deep(pts: &[DVec3]) -> f64 {
    LAP_UNDER.1 * (pts[0].y - pts[pts.len() - 1].y)
}

/// Does some point of `pts` lie under a point of `over`: from [`LAP_UNDER`]'s metres to
/// `deep` lower and within [`LAP_CLEAR`] of it seen from above. Whatever its heading: the
/// caves take a track's rock away from under it that near, lap or crossing.
pub fn passes_under(over: &[DVec3], pts: &[DVec3], deep: f64) -> bool {
    over.iter().any(|p| {
        pts.iter().any(|o| {
            (LAP_UNDER.0..=deep).contains(&(p.y - o.y)) && (p.x - o.x).hypot(p.z - o.z) < LAP_CLEAR
        })
    })
}

/// Does a track (points [`crate::roam::STEP`] apart) pass under its own first
/// [`LAP_OWN`] metres ([`passes_under`]) more than 36 m of track further on.
pub fn under_its_start(pts: &[DVec3]) -> bool {
    let skip = (36.0 / crate::roam::STEP).ceil() as usize;
    let first = (LAP_OWN / crate::roam::STEP) as usize;
    let deep = lap_deep(pts);
    (0..=first.min(pts.len() - 1))
        .any(|i| passes_under(&pts[i..=i], &pts[(i + skip).min(pts.len())..], deep))
}

/// Does a track keep [`APART`] from another that it shares `node` with, away from the
/// junction itself.
pub fn clear_of(pts: &[DVec3], other: &[DVec3], node: DVec3) -> bool {
    let junction = junction_at(-node.y);
    pts.iter().all(|p| {
        other
            .iter()
            .all(|o| (p.distance(node) < junction && o.distance(node) < junction) || !near(*p, *o))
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
        for hold in [false, true] {
            let mut r = roam_long(6, 0.7);
            if hold {
                (r.params.lat.nudge, r.params.lat.hold) = (45.0, true);
            }
            web_is_the_same_inside_a_larger_box(&r);
        }
    }

    fn web_is_the_same_inside_a_larger_box(r: &Roam) {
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
        tracks_hold(roam(4), 0, 0.9);
    }

    /// A lap whose second hairpin is tighter than its first ([`LAP_TIGHT`]) comes back
    /// beside its first stretch, not under it. With them every claim of a box of links
    /// still holds, and of the switchbacks and ovals in it:
    ///
    /// - each begins with the two hairpins asked for;
    /// - three in four have 60 m or more of track before the first place where a later
    ///   pass going the same way lies within 5 m under or over it (the growth layer's own
    ///   measure of a lap; 22 of 26 here), where with hairpins of one size none has 20 m;
    /// - under one in four passes under the last 50 m of a line into its node, where with
    ///   hairpins of one size over six in ten do.
    #[test]
    fn a_lap_that_tightens_comes_back_beside_its_start() {
        let made = |tight: bool| {
            let mut r = roam_long(4, 1.0);
            r.params.lat.swing_deep = 150.0;
            if tight {
                [r.params.lat.lap_switchback, r.params.lat.lap_oval] = LAP_TIGHT;
            }
            r
        };
        tracks_hold(made(true), 20, 0.85);
        let (lo, hi) = (
            DVec3::new(-330.0, -640.0, -330.0),
            DVec3::new(330.0, -520.0, 330.0),
        );
        for tight in [false, true] {
            let r = made(tight);
            let web = r.web(lo, hi);
            let mut pairs: Vec<(Cell, Cell)> = web
                .outs
                .iter()
                .flat_map(|(a, v)| v.iter().map(|b| (*a, *b)))
                .filter(|(a, b)| Lattice::is_long(*a, *b))
                .collect();
            pairs.sort_unstable();
            let links =
                crate::camera::par_rows(pairs.len(), |i| r.link(&web, pairs[i].0, pairs[i].1));
            let (mut laps, mut plain, mut under) = (0, 0, 0);
            for ((a, b), l) in pairs.iter().zip(&links) {
                let asked = match l.how {
                    How::Switchback => r.params.lat.lap_switchback,
                    How::Oval => r.params.lat.lap_oval,
                    _ => continue,
                };
                laps += 1;
                let halves: Vec<f64> = l
                    .pieces
                    .iter()
                    .filter_map(|p| match p {
                        Piece::Bend { radius, angle, .. }
                            if (angle.abs() - std::f64::consts::PI).abs() < 1e-6 =>
                        {
                            Some(*radius)
                        }
                        _ => None,
                    })
                    .collect();
                assert_eq!((halves[0], halves[1]), asked, "{a:?} to {b:?}");
                let pts = l.points(web.nodes[b].p);
                let before = first_over(&pts, 5.0);
                assert!(tight || before < 20.0, "{a:?} to {b:?}: {before}");
                plain += (before >= 60.0) as usize;
                let last = (LAP_INTO / STEP).ceil() as usize + 1;
                let mut into: Vec<DVec3> = Vec::new();
                for u in web.ins.get(a).into_iter().flatten() {
                    let o = r.link(&web, *u, *a).points(web.nodes[a].p);
                    into.extend(&o[o.len().saturating_sub(last)..]);
                }
                under += passes_under(&into, &pts, lap_deep(&pts)) as usize;
            }
            println!(
                "hairpins {:?} and {:?}: {laps} laps, {plain} with 60 m or more before they first lie over themselves, {under} under a line into their node",
                r.params.lat.lap_switchback, r.params.lat.lap_oval
            );
            assert!(laps >= 15, "{laps} laps");
            if tight {
                assert!(plain * 4 >= laps * 3, "{plain} of {laps}");
                assert!(under * 4 < laps, "{under} of {laps}");
            } else {
                assert!(under * 10 > laps * 6, "{under} of {laps}");
            }
        }
    }

    /// The same with every long link there may be, in the fast weave by depth: a long
    /// link's track ends on its node within its slope band, keeps within its zone of its
    /// two nodes and between their heights, and keeps [`APART`] from itself and from the
    /// two lines it shares a node with. Of the ordinary links 353 of 399 are a plain bend,
    /// straight and bend; nine in ten were before each kept to its own side of a node
    /// ([`Keep`]), which bows seven or more of them.
    #[test]
    fn long_links_keep_to_their_column_and_clear_of_what_they_pass() {
        let mut r = roam_long(4, 1.0);
        r.params.lat.swing_deep = 150.0;
        tracks_hold(r, 20, 0.85);
    }

    /// Long links that found no way clear of a line they share a node with are clear of
    /// it, 1.2 to 3 km down. Two causes, both found by `review-w2`.
    ///
    /// The first two ran through the ordinary line into their foot (1.7 m from it seen
    /// from above and 0.8 m in height; 1.3 and 1.1 m). Every way that would have been
    /// clear had come back from the solver as no way at all, 45 of 61 and 63 of 82 tries:
    /// a step had made the straight between the way home's two bends shorter than
    /// nothing, and the solver gave up there ([`crate::link`]: the straight is now kept
    /// over nothing between steps).
    ///
    /// The next three had an ordinary sister out of their top that went round a loop to
    /// reach its own side of the node ([`Keep`]), over or under the long link's first
    /// 35 m (2.4 to 3.5 m from it seen from above, 4.8 and 4.9 m in height; on the third
    /// 1.5 and 0.7 m). The own-side rule is for two ordinary lines and is no longer asked
    /// at an end whose other line is a long link.
    ///
    /// The last, 5 km down, has no way in its room at all that is clear of the line into
    /// its foot (0.5 m from it seen from above, 2.4 m in height). It takes one that is
    /// clear, up to [`LONG_SLACK`] out of its room (1.8 m), where it took one through
    /// that line. All six are on their nodes, within their slope band and clear of
    /// themselves.
    #[test]
    fn long_links_that_found_no_clear_way_are_clear_of_their_sisters() {
        for (seed, a) in [
            (2, [2, -92, -6]),
            (4, [0, -66, 6]),
            (4, [-6, -58, 8]),
            (3, [3, -133, -9]),
            (2, [-7, -65, 1]),
            (5, [-1, -209, 5]),
        ] {
            let mut r = roam_long(seed, 1.0);
            (r.params.lat.swing_deep, r.params.lat.fly) = (150.0, 0.3);
            let q = r.params.lat;
            let b = [a[0], a[1] - 2, a[2]];
            let (x, z) = (a[0] as f64 * q.quad, a[2] as f64 * q.quad);
            let (top, foot) = (layer_depth(-a[1] - 3, q.len), layer_depth(-b[1] + 3, q.len));
            let web = r.web(
                DVec3::new(x - 450.0, -foot, z - 450.0),
                DVec3::new(x + 450.0, -top, z + 450.0),
            );
            assert!(web.outs[&a].contains(&b), "{a:?} has a long link");
            let (na, nb) = (web.nodes[&a].p, web.nodes[&b].p);
            let l = r.link(&web, a, b);
            let pts = l.points(nb);
            assert!(l.miss.is_none(), "{a:?}: {:?}", l.miss);
            assert!(clear_of_itself(&pts), "{a:?} near itself");
            let pen = Lattice::new(&r, -a[1], -a[1] + 2).pen(&web, a, b);
            let far = l.samples.iter().map(|s| pen.from_node(s.frame.pos));
            let out = far.fold(0.0, f64::max) - pen.zone;
            if seed == 5 {
                assert!(
                    out > 0.0 && out <= LONG_SLACK,
                    "{a:?}: {out} out of its room"
                );
            } else {
                assert!(out <= 0.0, "{a:?}: {out} out of its room");
            }
            let mut sisters = 0;
            for u in web.ins[&b].iter().filter(|u| **u != a) {
                let o = r.link(&web, *u, b).points(nb);
                assert!(clear_of(&pts, &o, nb), "{a:?} and the line from {u:?}");
                sisters += 1;
            }
            for m in web.outs[&a].iter().filter(|m| **m != b) {
                let o = r.link(&web, a, *m).points(web.nodes[m].p);
                assert!(clear_of(&pts, &o, na), "{a:?} and the line to {m:?}");
                sisters += 1;
            }
            assert!(sisters >= 1, "{a:?} has a sister");
        }
    }

    /// The same with the nodes pushed up to 45 m off the grid and held
    /// ([`LatticeParams::hold`]: each kept to the ground its links allow, at the height its
    /// links ask, up to [`SETTLE_MOST`] off its layer). The nodes of a layer then no longer
    /// stand at one height, so what keeps links of different layers apart is measured:
    /// two that share no node are nowhere within 15 m of each other, and where one passes
    /// over the other they are 15 m or more apart in height, which is what the caves
    /// count on. At three depths, since the layers are nearer each other near the top (on
    /// three seeds 16.5 m at the least 60 to 260 m down, 28 m at 500 to 700 m), and with
    /// three in ten of the two-by-two nodes flyovers, whose lines pass 2.75 m over and
    /// under their node. Every link whose two nodes have all their lines in the web holds
    /// its slope band, every link keeps to its box, and no two lines out of one node or
    /// into one cross away from it ([`Keep`]: 1 pair in 20 to 30 did near the top); nor
    /// would carts touch on a line into a node and a line out of it.
    #[test]
    fn nodes_pushed_far_off_the_grid_are_held() {
        for (heights, long) in [
            ((-240.0, -120.0), 0),
            ((-640.0, -520.0), 20),
            ((-1260.0, -1140.0), 0),
        ] {
            let mut r = roam_long(4, 1.0);
            (r.params.lat.swing_deep, r.params.lat.nudge) = (150.0, 45.0);
            (r.params.lat.hold, r.params.lat.fly) = (true, 0.3);
            let (nearest, across, over) = tracks_in(r, heights, long, 0.75);
            assert!(nearest > 15.0, "{heights:?}: {nearest}");
            assert!(across > 15.0, "{heights:?}: {across}");
            assert!(over >= 15.0, "{heights:?}: {over}");
        }
    }

    /// The same again with each junction's heading turned by its own draw, up to 35 degrees
    /// ([`LatticeParams::turn`]), at two depths: every claim of
    /// [`nodes_pushed_far_off_the_grid_are_held`] holds. A node whose two lines run
    /// straight through it (a level crossing, a flyover) is not turned, no node is turned
    /// by more than is asked, and the turn is not cut back to nothing: one node in three
    /// is turned 5 degrees or more.
    #[test]
    fn junction_headings_turned_by_a_draw_hold() {
        for (heights, long) in [((-240.0, -120.0), 0), ((-640.0, -520.0), 20)] {
            let mut r = roam_long(4, 1.0);
            let q = &mut r.params.lat;
            (q.swing_deep, q.nudge, q.hold) = (150.0, 45.0, true);
            (q.fly, q.turn) = (0.3, 35.0);
            {
                let (lo, hi) = (
                    DVec3::new(-500.0, heights.0, -500.0),
                    DVec3::new(500.0, heights.1, 500.0),
                );
                let web = r.web(lo, hi);
                let lat = Lattice::around(&r, lo, hi);
                let (mut turned, mut all) = (0, 0);
                for c in web.nodes.keys() {
                    let t = lat.turn(*c);
                    assert!(t.abs() <= 35.0_f64.to_radians() + 1e-9, "{c:?}: {t}");
                    if web.passes(*c) {
                        assert_eq!(t, 0.0, "{c:?} runs straight through");
                    }
                    all += 1;
                    turned += usize::from(t.abs() >= 5.0_f64.to_radians());
                }
                assert!(
                    all > 100 && turned * 3 > all,
                    "{turned} of {all} nodes turned"
                );
            }
            let (nearest, across, over) = tracks_in(r, heights, long, 0.75);
            assert!(nearest > 15.0, "{heights:?}: {nearest}");
            assert!(across > 15.0, "{heights:?}: {across}");
            assert!(over >= 15.0, "{heights:?}: {over}");
        }
    }

    /// Two ordinary lines out of one node, or into one, keep [`APART`] from each other
    /// outside its junction, as the lattice stands (no `hold`), near the top and with three
    /// in ten of the two-by-two nodes flyovers. There the line that leaves 2.75 m over its
    /// node went a long way round to lose that height and came back through the line under
    /// it 24 to 45 m from the node: carts would have touched on 6 of 338 and 8 of 375 such
    /// pairs (seeds 1 and 3). With [`LatticeParams::sides`] off the fault is there, so the
    /// measure sees it. The same is asked of a line into a node and a line out of it
    /// ([`in_and_out_cross`]).
    #[test]
    fn two_lines_of_one_node_keep_clear_of_each_other() {
        for (seed, sides) in [(1, true), (3, true), (3, false)] {
            let mut r = roam_long(seed, 1.0);
            let q = &mut r.params.lat;
            (q.swing_deep, q.fly, q.sides) = (150.0, 0.3, sides);
            let (lo, hi) = (
                DVec3::new(-500.0, -200.0, -500.0),
                DVec3::new(500.0, -20.0, 500.0),
            );
            let web = r.web(lo, hi);
            // Only links whose two nodes have all their lines: a node at the web's rim is
            // not the kind it is.
            let lat = Lattice::new(&r, 0, 1);
            let lines = |m: &HashMap<Cell, Vec<Cell>>, c: &Cell| m.get(c).map_or(0, Vec::len);
            let whole = |c: &Cell| {
                (lines(&web.ins, c), lines(&web.outs, c)) == (lat.ins(*c).len(), lat.outs(*c).len())
            };
            let mut pairs: Vec<(Cell, Cell)> = web
                .outs
                .iter()
                .flat_map(|(a, v)| v.iter().map(|b| (*a, *b)))
                .filter(|(a, b)| !Lattice::is_long(*a, *b) && whole(a) && whole(b))
                .collect();
            pairs.sort_unstable();
            let links =
                crate::camera::par_rows(pairs.len(), |i| r.link(&web, pairs[i].0, pairs[i].1));
            let through = pairs.iter().filter(|(a, _)| web.passes(*a)).count();
            assert!(
                pairs.len() > 300 && through > 40,
                "{} links, {through} of them out of a node two lines run through",
                pairs.len()
            );
            let crossed = sisters_cross(&web, &pairs, &links);
            if sides {
                assert!(
                    crossed.is_empty(),
                    "seed {seed}: {} pairs of lines that share a node come near, the first {:?}",
                    crossed.len(),
                    crossed[0]
                );
                let through = in_and_out_cross(&web, &pairs, &links);
                assert!(
                    through.is_empty(),
                    "seed {seed}: {} pairs of a line in and a line out come near, the first {:?}",
                    through.len(),
                    through[0]
                );
            } else {
                assert!(
                    crossed.iter().any(|c| c.3),
                    "seed {seed}: without the rule no two lines touch, so the measure sees nothing"
                );
            }
        }
    }

    /// Two links that share a node: how near each other they come outside its junction,
    /// metres, and whether two carts would touch there.
    type Crossed = ((Cell, Cell), (Cell, Cell), f64, bool);

    /// Of every two ordinary links that leave one node, or come to one: those that come
    /// within [`APART`] of each other, seen from above and in height, outside the junction
    /// ([`junction_at`]: only the places where both are within it of the node are left
    /// out, as [`clear_of`] does). Marked where they come within 2.5 m seen from above and
    /// 3.3 m in height, which is where two carts would touch.
    fn sisters_cross(web: &Web, pairs: &[(Cell, Cell)], links: &[Link]) -> Vec<Crossed> {
        lines_cross(web, pairs, links, false)
    }

    /// The same of a line into a node and a line out of it ([`sisters_cross`]): a link
    /// and the link its cart goes on by, or one that crosses over to the other side.
    fn in_and_out_cross(web: &Web, pairs: &[(Cell, Cell)], links: &[Link]) -> Vec<Crossed> {
        lines_cross(web, pairs, links, true)
    }

    /// [`sisters_cross`], or with `through` [`in_and_out_cross`].
    fn lines_cross(
        web: &Web,
        pairs: &[(Cell, Cell)],
        links: &[Link],
        through: bool,
    ) -> Vec<Crossed> {
        let pts: Vec<Vec<DVec3>> = pairs
            .iter()
            .zip(links)
            .map(|((_, b), l)| l.points(web.nodes[b].p))
            .collect();
        let mut out = Vec::new();
        for i in 0..pairs.len() {
            for j in i + 1..pairs.len() {
                let (x, y) = (pairs[i], pairs[j]);
                if Lattice::is_long(x.0, x.1) || Lattice::is_long(y.0, y.1) {
                    continue;
                }
                let shared = match through {
                    false if x.0 == y.0 => x.0,
                    false if x.1 == y.1 => x.1,
                    true if x.1 == y.0 => x.1,
                    true if x.0 == y.1 => x.0,
                    _ => continue,
                };
                let home = web.nodes[&shared].p;
                let junction = junction_at(-home.y);
                let (mut least, mut touch) = (f64::INFINITY, false);
                for a in &pts[i] {
                    for b in &pts[j] {
                        let one = a.distance(home) < junction && b.distance(home) < junction;
                        if one || !near(*a, *b) {
                            continue;
                        }
                        least = least.min(a.distance(*b));
                        touch |= (a.x - b.x).hypot(a.z - b.z) < 2.5 && (a.y - b.y).abs() < 3.3;
                    }
                }
                if least.is_finite() {
                    out.push((x, y, least, touch));
                }
            }
        }
        out
    }

    /// How many links are too gentle for their depth in the worst box known: seed 3,
    /// 4,880 to 5,000 m down, where the field of headings turns across the box and one
    /// line into many a node comes in a quarter turn off its straight line. Such a link is
    /// 210 to 250 m of track at the least, and a layer's fall lets it be 213 m.
    ///
    /// As the lattice stands, with every node on its layer, 17 of the box's 286 ordinary
    /// links are too gentle (the test: one in 14 at the most; of all links down to 5 km
    /// one in 800 by `review-w2`'s count, 21 of its 29 in this box). With the nodes pushed
    /// and held, each at the height its links ask, 2 of 286 (the test: one in 100 at the
    /// most; one in 2,800 of all). None is too gentle by a degree, none is too steep and
    /// every one comes home. Such a link is the best of ways that all miss, and may leave
    /// its box (3 of the 17, by up to 7.7 m): none comes within 20 m of an ordinary link
    /// it shares no node with (36 m at the least). The other tests look no deeper than
    /// 1,260 m, where no link is off its slope.
    #[test]
    fn links_too_gentle_for_their_depth_are_counted_five_km_down() {
        for (hold, most) in [(false, 1.0 / 14.0), (true, 0.01)] {
            let mut r = roam_long(3, 1.0);
            let q = &mut r.params.lat;
            (q.swing_deep, q.fly, q.hold) = (150.0, 0.3, hold);
            if hold {
                q.nudge = 45.0;
            }
            let (lo, hi) = (
                DVec3::new(-500.0, -5000.0, -500.0),
                DVec3::new(500.0, -4880.0, 500.0),
            );
            let web = r.web(lo, hi);
            let lat = Lattice::new(&r, 0, 1);
            let lines = |m: &HashMap<Cell, Vec<Cell>>, c: &Cell| m.get(c).map_or(0, Vec::len);
            let whole = |c: &Cell| {
                (lines(&web.ins, c), lines(&web.outs, c)) == (lat.ins(*c).len(), lat.outs(*c).len())
            };
            let pairs: Vec<(Cell, Cell)> = web
                .outs
                .iter()
                .flat_map(|(a, v)| v.iter().map(|b| (*a, *b)))
                .filter(|(a, b)| whole(a) && whole(b) && !Lattice::is_long(*a, *b))
                .collect();
            let links =
                crate::camera::par_rows(pairs.len(), |i| r.link(&web, pairs[i].0, pairs[i].1));
            let mut gentle = 0;
            for ((a, b), l) in pairs.iter().zip(&links) {
                assert!(l.off < 0.02, "{a:?} to {b:?} is {} m off its node", l.off);
                match l.miss {
                    None => {}
                    Some(Miss::Gentle) => {
                        let own = grade_at(-0.5 * (web.nodes[a].p.y + web.nodes[b].p.y));
                        let under = own - r.params.band - l.grade;
                        assert!(under < 1.0, "{a:?} to {b:?}: {under} degrees too gentle");
                        gentle += 1;
                    }
                    miss => panic!("{a:?} to {b:?}: {miss:?}"),
                }
            }
            // A link with no way that fits may leave its box (3 of the 17 do, by up to
            // 7.7 m): how near it comes to an ordinary link it shares no node with.
            let pts: Vec<Vec<DVec3>> = links.iter().map(|l| l.points(DVec3::ZERO)).collect();
            let mut nearest = f64::INFINITY;
            for (i, x) in pairs.iter().enumerate() {
                if links[i].miss.is_none() {
                    continue;
                }
                for (j, y) in pairs.iter().enumerate() {
                    if x.0 == y.0 || x.0 == y.1 || x.1 == y.0 || x.1 == y.1 {
                        continue;
                    }
                    for p in &pts[i][..pts[i].len() - 1] {
                        for o in &pts[j][..pts[j].len() - 1] {
                            nearest = nearest.min(p.distance(*o));
                        }
                    }
                }
            }
            assert!(nearest > 20.0, "hold {hold}: {nearest} m from another link");
            assert!(pairs.len() > 150, "{} links", pairs.len());
            assert!(
                gentle as f64 <= most * pairs.len() as f64,
                "hold {hold}: {gentle} of {} links too gentle",
                pairs.len()
            );
        }
    }

    /// [`tracks_in`] in the box most of these tests use, 520 to 640 m down, where two tracks
    /// that share no node are nowhere within 20 m of each other. It gives the last two of
    /// what `tracks_in` gives.
    fn tracks_hold(r: Roam, long: usize, plain_share: f64) -> (f64, f64) {
        let (nearest, across, over) = tracks_in(r, (-640.0, -520.0), long, plain_share);
        assert!(nearest > 20.0, "{nearest}");
        (across, over)
    }

    /// The claims of a box of links between these heights; at least `long` of them long
    /// ones and this share of the others a plain bend, straight and bend. It gives the
    /// least that two links which share no node are apart; the same of two of different
    /// layers (long links left out); and the least height between two such where one
    /// passes within 5 m of the other seen from above.
    fn tracks_in(r: Roam, heights: (f64, f64), long: usize, plain_share: f64) -> (f64, f64, f64) {
        let (lo, hi) = (
            DVec3::new(-330.0, heights.0, -330.0),
            DVec3::new(330.0, heights.1, 330.0),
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
        // With `hold` a node's height is reckoned from the headings its links are laid on.
        // A node at the web's rim, with some of its lines left out, is not the kind it
        // is and its links are laid on other headings: those are not judged by their
        // slope.
        let lat = Lattice::new(&r, 0, 1);
        let all: Vec<Cell> = web.nodes.keys().copied().collect();
        let counts = crate::camera::par_rows(all.len(), |i| {
            (lat.ins(all[i]).len(), lat.outs(all[i]).len())
        });
        let counts: HashMap<Cell, (usize, usize)> = all.iter().copied().zip(counts).collect();
        let lines = |m: &HashMap<Cell, Vec<Cell>>, c: &Cell| m.get(c).map_or(0, Vec::len);
        let whole = |c: &Cell| (lines(&web.ins, c), lines(&web.outs, c)) == counts[c];
        let (mut plain, mut out, mut judged) = (0, 0.0_f64, 0);
        let (mut longs, mut shapes) = (0, [0; 3]);
        for ((a, b), l) in pairs.iter().zip(&links) {
            if !r.params.lat.hold || (whole(a) && whole(b)) {
                assert_eq!(l.miss, None, "{a:?} to {b:?}");
                judged += 1;
            }
            assert!(l.off < 0.02);
            plain += (l.how == How::Plain) as usize;
            let pen = Lattice::new(&r, -a[1], -a[1] + 1).pen(&web, *a, *b);
            // Where it leaves its top and comes to its foot: at a flyover over or under the
            // node.
            let (from, to) = r.ends(&web, *a, *b);
            let (top, bottom) = (web.nodes[a].p.y + from.rise, web.nodes[b].p.y + to.rise);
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
            plain as f64 >= plain_share * (pairs.len() - longs) as f64,
            "{plain} plain links of {}",
            pairs.len() - longs
        );
        assert!(longs >= long, "{longs} long links");
        assert!(long == 0 || shapes.iter().all(|n| *n > 0), "{shapes:?}");
        println!(
            "{} links ({judged} judged by their slope), {plain} plain, {longs} long (spirals, switchbacks, ovals: {shapes:?}); the furthest outside its box near a node: {out:.1} m",
            pairs.len()
        );
        assert!(
            judged * 2 > pairs.len(),
            "{judged} of {} links judged",
            pairs.len()
        );
        // Two lines out of one node, or into one, do not cross away from it.
        let crossed = sisters_cross(&web, &pairs, &links);
        assert!(
            crossed.is_empty(),
            "{} pairs of lines that share a node cross, the first {:?}",
            crossed.len(),
            crossed[0]
        );
        // Nor would carts touch on a line into a node and a line out of it.
        let through = in_and_out_cross(&web, &pairs, &links);
        assert!(
            through.iter().all(|c| !c.3),
            "a line into a node runs through a line out of it: {:?}",
            through.iter().find(|c| c.3)
        );
        // The nearest two tracks that share no node.
        let pts: Vec<Vec<DVec3>> = links.iter().map(|l| l.points(DVec3::ZERO)).collect();
        let (mut nearest, mut across, mut over) = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
        for i in 0..pairs.len() {
            for j in i + 1..pairs.len() {
                let (x, y) = (pairs[i], pairs[j]);
                if x.0 == y.0 || x.0 == y.1 || x.1 == y.0 || x.1 == y.1 {
                    continue;
                }
                if web.nodes[&x.0].p.distance(web.nodes[&y.0].p) > 500.0 {
                    continue;
                }
                let layers = !Lattice::is_long(x.0, x.1)
                    && !Lattice::is_long(y.0, y.1)
                    && Lattice::layer(x.0) != Lattice::layer(y.0);
                for p in &pts[i][..pts[i].len() - 1] {
                    for o in &pts[j][..pts[j].len() - 1] {
                        let gap = p.distance(*o);
                        nearest = nearest.min(gap);
                        if layers {
                            across = across.min(gap);
                            if (p.x - o.x).hypot(p.z - o.z) < 5.0 {
                                over = over.min((p.y - o.y).abs());
                            }
                        }
                    }
                }
            }
        }
        println!(
            "the nearest two tracks that share no node: {nearest:.1} m (points {STEP} m apart); of different layers {across:.1} m, and {over:.1} m in height where one passes over the other"
        );
        (nearest, across, over)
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
            (4, 10.0, 40.0, 600.0, false),
            (5, 25.0, 60.0, 500.0, false),
            (6, 45.0, 90.0, 400.0, false),
            (7, 45.0, 40.0, 600.0, true),
        ];
        for (seed, nudge, warp, scale, hold) in pushes {
            let mut r = roam_long(seed, 1.0);
            let q = &mut r.params.lat;
            (q.swing_deep, q.nudge, q.warp, q.warp_scale) = (150.0, nudge, warp, scale);
            q.hold = hold;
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
                "sides" => q.sides = v > 0.5,
                "turn" => q.turn = v,
                "warp" => q.warp = v,
                "warpscale" => q.warp_scale = v,
                "fly" => q.fly = v,
                "slip" => q.slip = v,
                "tight" => {
                    if v > 0.5 {
                        [q.lap_switchback, q.lap_oval] = LAP_TIGHT;
                    }
                }
                "sfirst" => q.lap_switchback.0 = v,
                "ssecond" => q.lap_switchback.1 = v,
                "ofirst" => q.lap_oval.0 = v,
                "osecond" => q.lap_oval.1 = v,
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

    /// Where two lines run straight through a node (a level crossing, a flyover) each keeps
    /// its diagonal of the lattice, so a flyover's line is over on both sides of the node or
    /// under on both; also where the headings turn fast with depth and a line is now and
    /// then made to come to a node that sends one back down the same side.
    #[test]
    fn a_line_through_a_node_keeps_its_diagonal() {
        use crate::roam::NodeKind;
        let mut r = roam_long(2, 1.0);
        (r.params.lat.swing_deep, r.params.lat.fly) = (150.0, 0.6);
        let (lo, hi) = (
            DVec3::new(-1500.0, -900.0, -1500.0),
            DVec3::new(1500.0, -500.0, 1500.0),
        );
        let web = r.web(lo, hi);
        let (mut through, mut back) = (0, 0);
        for (c, ins) in &web.ins {
            let Some(outs) = web.outs.get(c) else {
                continue;
            };
            let near = |v: &[Cell]| v.iter().all(|x| (x[1] - c[1]).abs() == 1);
            if ins.len() != 2 || outs.len() != 2 || !near(ins) || !near(outs) {
                continue;
            }
            let arm = |x: &Cell| (x[0] - c[0], x[2] - c[2]);
            let turns = outs.iter().any(|m| ins.iter().any(|u| arm(u) == arm(m)));
            back += usize::from(turns);
            if web.passes(*c) {
                through += 1;
                assert!(
                    !turns,
                    "{c:?} is a {:?} and turns a line back",
                    web.kind(*c)
                );
                for i in 0..2 {
                    let (x, y) = (arm(&ins[i]), arm(&outs[i]));
                    assert_eq!(x.0 * x.1, y.0 * y.1, "{c:?}: a line changes diagonal");
                }
            } else {
                assert_eq!(web.kind(*c), NodeKind::MergeSplit);
            }
        }
        println!("{through} nodes with lines straight through; {back} that turn a line back");
        assert!(through > 500 && back > 0, "{through} {back}");
    }

    /// How the four arms of a node with two lines each way lie: do its two lines in come
    /// from opposite sides, and does each line that runs through keep its diagonal.
    #[test]
    #[ignore]
    fn probe_arms() {
        let (mut nodes, mut opposite, mut turns) = (0, 0, 0);
        for seed in 1..=6 {
            let mut r = tuned(seed);
            r.params.lat.fly = 1.0;
            r.params.lat.cross = 0.0;
            let (lo, hi) = (
                DVec3::new(-1500.0, -900.0, -1500.0),
                DVec3::new(1500.0, -500.0, 1500.0),
            );
            let web = r.web(lo, hi);
            for (c, ins) in &web.ins {
                let Some(outs) = web.outs.get(c) else {
                    continue;
                };
                let near = |v: &[Cell]| v.iter().all(|x| (x[1] - c[1]).abs() == 1);
                if ins.len() != 2 || outs.len() != 2 || !near(ins) || !near(outs) {
                    continue;
                }
                nodes += 1;
                let arm = |x: &Cell| (x[0] - c[0], x[2] - c[2]);
                let (a, b) = (arm(&ins[0]), arm(&ins[1]));
                opposite += usize::from(a.0 + b.0 == 0 && a.1 + b.1 == 0);
                // Each line: the first in to the first out.
                for i in 0..2 {
                    let (x, y) = (arm(&ins[i]), arm(&outs[i]));
                    turns += usize::from(x.0 * x.1 != y.0 * y.1);
                }
            }
        }
        println!(
            "ARMS: {nodes} nodes with two lines each way; {opposite} have their lines in from opposite sides; {turns} lines through such a node change diagonal"
        );
    }

    /// A flyover's side curve ([`Lattice::slip`]). Its split is on the lower line before
    /// the crossing and its merge on the upper line after it; the stretches between them
    /// and the crossing are straight, the lower one ending under the upper one's start;
    /// the curve, the stretches and what is left of the two links are one track at the new
    /// nodes, and all seven links of the flyover are on their nodes, within their slope
    /// bands and inside their ground; the curve keeps clear of the two lines once it has
    /// left them, and of every other track. No flyover next to one that has a side curve
    /// has one. Nothing else in the web changes: every node stands as it did, and every
    /// link but the two that a side curve cuts has the ends and the box it had. A side
    /// curve's node asked for alone is the web's.
    #[test]
    fn a_side_curve_leaves_the_lower_line_and_joins_the_upper() {
        use crate::roam::NodeKind;
        let mut plain = roam_long(4, 1.0);
        (plain.params.lat.swing_deep, plain.params.lat.fly) = (150.0, 0.5);
        let mut r = plain;
        r.params.lat.slip = 1.0;
        let over = r.params.lat.over;
        let (lo, hi) = (
            DVec3::new(-450.0, -660.0, -450.0),
            DVec3::new(450.0, -520.0, 450.0),
        );
        let (was, web) = (plain.web(lo, hi), r.web(lo, hi));
        let lat = Lattice::new(&r, 0, 1);
        let new = |f: Cell, merge: bool| {
            (0..4)
                .map(|i| Lattice::slip_cell(f, i, merge))
                .find(|c| web.nodes.contains_key(c))
        };
        let mut curved: Vec<(Cell, Cell, Cell)> = was
            .nodes
            .keys()
            .filter_map(|f| Some((*f, new(*f, false)?, new(*f, true)?)))
            .collect();
        curved.sort_unstable();
        assert_eq!(web.nodes.len(), was.nodes.len() + 2 * curved.len());
        let has = |c: &Cell| curved.iter().any(|x| x.0 == *c);
        for (c, n) in &was.nodes {
            assert_eq!(web.nodes.get(c), Some(n));
            // (A flyover at the web's rim, whose lines in are not in the web, has its own
            // split for a line in.)
            if !has(c) {
                assert_eq!(was.kind(*c), web.kind(*c), "the kind of {c:?}");
            }
        }
        // Has this node all its lines in the web (those at its rim have not), and has this
        // flyover's side curve its four nodes so.
        let full = |c: &Cell| {
            let n = |m: &HashMap<Cell, Vec<Cell>>| m.get(c).map_or(0, Vec::len);
            n(&was.ins) == lat.ins(*c).len() && n(&was.outs) == lat.outs(*c).len()
        };
        let whole = |f: &Cell| lat.ins(*f).iter().chain(&lat.outs(*f)).all(full);
        let (mut same, mut cut) = (0, 0);
        for (a, v) in &was.outs {
            for b in v {
                // (A side curve at the web's rim has a node where the web has none.)
                if (has(a) && !whole(a)) || (has(b) && !whole(b)) {
                    continue;
                }
                if !web.outs[a].contains(b) {
                    // The lower line into a flyover, or the upper line out of one.
                    let arm = (b[0] - a[0]) * (b[2] - a[2]);
                    assert!(if arm < 0 { has(b) } else { has(a) }, "{a:?} to {b:?}");
                    cut += 1;
                    continue;
                }
                same += 1;
                assert_eq!(plain.ends(&was, *a, *b), r.ends(&web, *a, *b));
                assert_eq!(lat.pen(&was, *a, *b), lat.pen(&web, *a, *b));
            }
        }
        assert!(
            cut <= 2 * curved.len(),
            "{cut} links cut by {}",
            curved.len()
        );
        let mut pairs: Vec<(Cell, Cell)> = web
            .outs
            .iter()
            .flat_map(|(a, v)| v.iter().map(|b| (*a, *b)))
            .collect();
        pairs.sort_unstable();
        let links = crate::camera::par_rows(pairs.len(), |i| r.link(&web, pairs[i].0, pairs[i].1));
        let at: HashMap<(Cell, Cell), (&Link, Vec<DVec3>)> = pairs
            .iter()
            .zip(&links)
            .map(|(k, l)| (*k, (l, l.points(web.nodes[&k.1].p))))
            .collect();
        let (mut seen, mut beside, mut apart) = (0, f64::INFINITY, f64::INFINITY);
        for (f, a, b) in &curved {
            let (f, a, b) = (*f, *a, *b);
            let mut round = lat.ins(f);
            round.extend(lat.outs(f));
            assert!(!round.iter().any(has), "two side curves at {f:?}");
            if !whole(&f) {
                continue;
            }
            seen += 1;
            assert_eq!(web.kind(f), NodeKind::Flyover);
            assert_eq!(web.kind(a), NodeKind::Split, "{f:?}");
            assert_eq!(web.kind(b), NodeKind::Merge, "{f:?}");
            let (from, to) = (web.ins[&a][0], web.outs[&b][0]);
            let up = *web.ins[&f].iter().find(|c| **c != a).unwrap();
            let down = *web.outs[&f].iter().find(|c| **c != b).unwrap();
            for k in [
                (from, a),
                (a, f),
                (a, b),
                (f, b),
                (b, to),
                (f, down),
                (up, f),
            ] {
                let l = at[&k].0;
                assert!(l.miss.is_none(), "{k:?}: {:?} at {:.2}", l.miss, l.grade);
                assert!(l.off < 0.02, "{k:?} ends {} m off", l.off);
                let pen = lat.pen(&web, k.0, k.1);
                let kept = l.samples.iter().step_by(8).all(|s| pen.holds(s.frame.pos));
                assert!(kept, "{k:?} leaves its ground");
            }
            let ends = |k: (Cell, Cell)| (at[&k].1[0], *at[&k].1.last().unwrap());
            let joined = |p: DVec3, q: DVec3| assert!(p.distance(q) < 0.05, "{f:?}: {p} and {q}");
            joined(ends((from, a)).1, ends((a, f)).0);
            joined(ends((from, a)).1, ends((a, b)).0);
            joined(ends((a, b)).1, ends((b, to)).0);
            joined(ends((f, b)).1, ends((b, to)).0);
            let turned = at[&(a, f)].0.turned.max(at[&(f, b)].0.turned);
            assert!(turned < 0.02, "{f:?}: a stretch turns {turned}");
            let height = ends((f, b)).0.y - ends((a, f)).1.y;
            assert!((height - over).abs() < 0.3, "{f:?}: {height}");
            // The curve against every other track near it: one it shares a node with, more
            // than 40 m from that node, and one it does not.
            let here = web.nodes[&f].p;
            for (k, (_, other)) in &at {
                if *k == (a, b) || web.nodes[&k.0].p.distance(here) > 450.0 {
                    continue;
                }
                let shared: Vec<DVec3> = [k.0, k.1]
                    .iter()
                    .filter(|n| **n == a || **n == b)
                    .map(|n| web.nodes[n].p)
                    .collect();
                for p in &at[&(a, b)].1 {
                    let gap = other
                        .iter()
                        .fold(f64::INFINITY, |m, o| m.min(p.distance(*o)));
                    if shared.is_empty() {
                        apart = apart.min(gap);
                    } else if shared.iter().all(|n| p.distance(*n) > 40.0) {
                        beside = beside.min(gap);
                    }
                }
            }
            if seen == 1 {
                assert_eq!(r.node(a), Some(web.nodes[&a]));
                assert_eq!(r.node(b), Some(web.nodes[&b]));
            }
        }
        println!(
            "{} side curves, {seen} with all their lines in the web; the curve comes within {beside:.1} m of a line it has left 40 m behind and within {apart:.1} m of any other track; {same} links as they were",
            curved.len()
        );
        assert!(seen >= 3, "{seen} side curves");
        assert!(same > 200, "{same}");
        assert!(beside >= 4.5, "{beside}");
        assert!(apart >= 10.0, "{apart}");
    }

    /// The links of held nodes that miss their band: what their nodes did. Only links
    /// whose two nodes have all their lines in the web: at the web's rim a node is not the
    /// kind it is, and its links are laid on other headings than the lattice reckons with.
    #[test]
    #[ignore]
    fn probe_held() {
        let seeds = std::env::var("LAT_SEEDS").unwrap_or_else(|_| "4".into());
        for seed in seeds.split(',').map(|s| s.parse::<u64>().unwrap()) {
            // `LAT_TUNE` sets the dials (the usual: `swingdeep=150,long=1,nudge=45,hold=1`),
            // `LAT_Y` the heights the box lies between (`-700,-500`).
            let r = tuned(seed);
            let y = std::env::var("LAT_Y").unwrap_or_else(|_| "-700,-500".into());
            let y: Vec<f64> = y.split(',').map(|v| v.parse().unwrap()).collect();
            let (lo, hi) = (
                DVec3::new(-700.0, y[0], -700.0),
                DVec3::new(700.0, y[1], 700.0),
            );
            let t = std::time::Instant::now();
            let web = r.web(lo, hi);
            println!(
                "HELD seed {seed}: the web of {} nodes took {:.1} s",
                web.nodes.len(),
                t.elapsed().as_secs_f64()
            );
            let lat = Lattice::new(&r, 0, 1);
            let lines = |m: &HashMap<Cell, Vec<Cell>>, c: &Cell| m.get(c).map_or(0, Vec::len);
            let all: Vec<Cell> = web.nodes.keys().copied().collect();
            let counts = crate::camera::par_rows(all.len(), |i| {
                (lat.ins(all[i]).len(), lat.outs(all[i]).len())
            });
            let counts: HashMap<Cell, (usize, usize)> = all.iter().copied().zip(counts).collect();
            let whole = |c: &Cell| (lines(&web.ins, c), lines(&web.outs, c)) == counts[c];
            let mut pairs: Vec<(Cell, Cell)> = web
                .outs
                .iter()
                .flat_map(|(a, v)| v.iter().map(|b| (*a, *b)))
                .filter(|(a, b)| !Lattice::is_long(*a, *b) && whole(a) && whole(b))
                .collect();
            pairs.sort_unstable();
            let links =
                crate::camera::par_rows(pairs.len(), |i| r.link(&web, pairs[i].0, pairs[i].1));
            // Where each node stands on its own layer (slow: asked once, on every thread).
            let mut cells: Vec<Cell> = pairs.iter().flat_map(|(a, b)| [*a, *b]).collect();
            cells.sort_unstable();
            cells.dedup();
            let flats = crate::camera::par_rows(cells.len(), |i| lat.flat(cells[i]));
            let flats: HashMap<Cell, DVec3> = cells.iter().copied().zip(flats).collect();
            let (mut missed, mut chords, mut grid) = (0, Vec::new(), 0);
            let mut out = (0, 0.0_f64);
            for ((a, b), l) in pairs.iter().zip(&links) {
                let pen = Lattice::new(&r, -a[1], -a[1] + 1).pen(&web, *a, *b);
                let grace = Pen {
                    margin: pen.margin - 0.5,
                    ..pen
                };
                let far = l
                    .samples
                    .iter()
                    .step_by(4)
                    .filter(|s| !grace.holds(s.frame.pos))
                    .map(|s| -pen.inside(s.frame.pos))
                    .fold(0.0, f64::max);
                if far > 0.0 {
                    out = (out.0 + 1, out.1.max(far));
                    // How far each node's heading is off the straight line between the two,
                    // as it is and with no turn, and whether the link's own check passed.
                    let (na, nb) = (&web.nodes[a], &web.nodes[b]);
                    let chord = (nb.p.z - na.p.z).atan2(nb.p.x - na.p.x);
                    let off = |yaw: f64| wrap(yaw - chord).to_degrees();
                    let bare = |c: Cell| lat.near_by(c, 0.0, &|x| lat.flat(x)).2;
                    let keep = Lattice::keep(&r, &web, *a, *b);
                    let own = keep.keeps(l);
                    println!(
                        "HELD {a:?} to {b:?} ({:?}) leaves its box by {far:.1} m: {:.0} m of track on {:.0} m; headings off its straight line {:+.0} and {:+.0} degrees (with no turn {:+.0} and {:+.0}); its own check passed: {own}",
                        l.how,
                        l.len(),
                        (nb.p.x - na.p.x).hypot(nb.p.z - na.p.z),
                        off(na.yaw),
                        off(nb.yaw),
                        off(bare(*a)),
                        off(bare(*b)),
                    );
                }
            }
            println!(
                "HELD seed {seed}: {} links leave their box, the furthest by {:.1} m",
                out.0, out.1
            );
            // Links that are in their box but not on their own side of a node: beside a
            // long link, where the rule is left out for a link that cannot keep it by a
            // bow, and anywhere else.
            let (mut aside, mut eased) = (0, 0);
            for ((a, b), l) in pairs.iter().zip(&links) {
                let keep = Lattice::keep(&r, &web, *a, *b);
                let on = |k: &Keep| {
                    let ok = |p: DVec3| k.holds(p) || !k.pen.holds(p);
                    l.samples.iter().step_by(8).all(|s| ok(s.frame.pos))
                };
                if !on(&keep.eased()) {
                    aside += 1;
                } else if !on(&keep) {
                    eased += 1;
                }
            }
            println!(
                "HELD seed {seed}: {aside} of {} links are not on their own side of a node 32 to 62 m from it; {eased} more beside a long link, where the rule is left out",
                pairs.len()
            );
            // Two lines out of one node, or into one, that cross.
            let crossed = sisters_cross(&web, &pairs, &links);
            let splits = crossed.iter().filter(|c| c.0 .0 == c.1 .0).count();
            let all_splits = (0..pairs.len())
                .filter(|i| pairs[i + 1..].iter().any(|y| y.0 == pairs[*i].0))
                .count();
            let all_merges = (0..pairs.len())
                .filter(|i| pairs[i + 1..].iter().any(|y| y.1 == pairs[*i].1))
                .count();
            for c in crossed.iter().take(4) {
                let shared = if c.0 .0 == c.1 .0 { c.0 .0 } else { c.0 .1 };
                println!(
                    "HELD {:?} to {:?} and {:?} to {:?} come within {:.1} m (touch: {}) at a {:?}",
                    c.0 .0,
                    c.0 .1,
                    c.1 .0,
                    c.1 .1,
                    c.2,
                    c.3,
                    web.kind(shared)
                );
                // Where, and what each is like there.
                let n = &web.nodes[&shared];
                for (a, b) in [c.0, c.1] {
                    let l = r.link(&web, a, b);
                    let other = if a == shared { b } else { a };
                    let far = web.nodes[&other].p;
                    let off = n.yaw.cos() * (far.z - n.p.z) - n.yaw.sin() * (far.x - n.p.x);
                    let (e0, e1) = r.ends(&web, a, b);
                    let lead = if a == shared { e0.lead } else { e1.lead };
                    let lat = |p: DVec3| n.yaw.cos() * (p.z - n.p.z) - n.yaw.sin() * (p.x - n.p.x);
                    let band: Vec<String> = l
                        .points(web.nodes[&b].p)
                        .iter()
                        .filter(|p| (p.x - n.p.x).hypot(p.z - n.p.z) < 70.0)
                        .step_by(3)
                        .map(|p| format!("{:.0}:{:+.0}", (p.x - n.p.x).hypot(p.z - n.p.z), lat(*p)))
                        .collect();
                    println!(
                        "HELD    {a:?} to {b:?}: {:?} {:?}, {:.0} m; lead {lead:+.0} at the shared node, its other node {off:+.0} m to the right of that node's heading; from the node, to its right: {}",
                        l.how, l.miss, l.len(), band.join(" ")
                    );
                }
            }
            println!(
                "HELD seed {seed}: outside their junction two lines out of one node come within 5 m on {splits} of {all_splits} such pairs, two into one node on {} of {all_merges}; carts would touch on {} and {}",
                crossed.len() - splits,
                crossed.iter().filter(|c| c.3 && c.0 .0 == c.1 .0).count(),
                crossed.iter().filter(|c| c.3 && c.0 .0 != c.1 .0).count()
            );
            // A line into a node and a line out of it.
            let through = in_and_out_cross(&web, &pairs, &links);
            let all_through: usize = web
                .nodes
                .keys()
                .map(|c| {
                    let n = |m: &HashMap<Cell, Vec<Cell>>| {
                        let of = m.get(c).map_or(&[][..], |v| &v[..]);
                        let far = |o: &&Cell| {
                            let (a, b) = if std::ptr::eq(m, &web.ins) {
                                (**o, *c)
                            } else {
                                (*c, **o)
                            };
                            !Lattice::is_long(a, b) && pairs.contains(&(a, b))
                        };
                        of.iter().filter(far).count()
                    };
                    n(&web.ins) * n(&web.outs)
                })
                .sum();
            for c in through.iter().take(6) {
                let shared = if c.0 .1 == c.1 .0 { c.0 .1 } else { c.0 .0 };
                println!(
                    "HELD in and out: {:?} to {:?} and {:?} to {:?} come within {:.1} m (touch: {}) at a {:?}, {:.0} m down",
                    c.0 .0,
                    c.0 .1,
                    c.1 .0,
                    c.1 .1,
                    c.2,
                    c.3,
                    web.kind(shared),
                    -web.nodes[&shared].p.y
                );
            }
            println!(
                "HELD seed {seed}: outside their junction a line into a node and a line out of it come within 5 m on {} of {all_through} such pairs; carts would touch on {}; at a flyover {}",
                through.len(),
                through.iter().filter(|c| c.3).count(),
                through
                    .iter()
                    .filter(|c| {
                        let shared = if c.0 .1 == c.1 .0 { c.0 .1 } else { c.0 .0 };
                        web.kind(shared) == crate::roam::NodeKind::Flyover
                    })
                    .count()
            );
            // `LAT_CMP=sides`: how many links are not the link they are without the
            // own-side rule.
            if std::env::var("LAT_CMP").is_ok_and(|v| v == "sides") {
                let mut plain = tuned(seed);
                plain.params.lat.sides = false;
                let was = plain.web(lo, hi);
                let olds = crate::camera::par_rows(pairs.len(), |i| {
                    plain.link(&was, pairs[i].0, pairs[i].1)
                });
                let moved: Vec<(&Link, &Link)> = links
                    .iter()
                    .zip(&olds)
                    .filter(|(l, o)| (l.len() - o.len()).abs() > 0.5 || l.how != o.how)
                    .collect();
                let mut longer: Vec<f64> = moved.iter().map(|(l, o)| l.len() - o.len()).collect();
                longer.sort_by(f64::total_cmp);
                println!(
                    "HELD seed {seed}: {} of {} links are not the link they are without the own-side rule; plain, bowed, looped among them now {}, {}, {} and before {}, {}, {}; longer by {:?} m",
                    moved.len(),
                    links.len(),
                    moved.iter().filter(|m| m.0.how == How::Plain).count(),
                    moved.iter().filter(|m| m.0.how == How::Swept).count(),
                    moved.iter().filter(|m| m.0.how == How::Looped).count(),
                    moved.iter().filter(|m| m.1.how == How::Plain).count(),
                    moved.iter().filter(|m| m.1.how == How::Swept).count(),
                    moved.iter().filter(|m| m.1.how == How::Looped).count(),
                    longer.iter().map(|x| x.round()).collect::<Vec<_>>()
                );
            }
            // The web with no turn: how far the headings and the links differ from it.
            if r.params.lat.turn > 0.0 {
                let mut plain = tuned(seed);
                plain.params.lat.turn = 0.0;
                let was = plain.web(lo, hi);
                let mut off: Vec<f64> = cells
                    .iter()
                    .filter_map(|c| {
                        was.nodes
                            .get(c)
                            .map(|n| wrap(web.nodes[c].yaw - n.yaw).abs())
                    })
                    .map(f64::to_degrees)
                    .collect();
                off.sort_by(f64::total_cmp);
                let olds = crate::camera::par_rows(pairs.len(), |i| {
                    plain.link(&was, pairs[i].0, pairs[i].1)
                });
                let mut longer: Vec<f64> = links
                    .iter()
                    .zip(&olds)
                    .map(|(l, o)| l.len() - o.len())
                    .collect();
                longer.sort_by(f64::total_cmp);
                let at = |v: &[f64], f: f64| v[((v.len() - 1) as f64 * f) as usize];
                println!(
                    "HELD seed {seed}: a heading against the same node's with no turn: median {:.0}, 1 in 4 over {:.0}, most {:.0} degrees; a link against the same link: 1 in 10 over {:.0} m shorter, median {:+.0}, 1 in 10 over {:.0} m longer, most {:.0}",
                    at(&off, 0.5),
                    at(&off, 0.75),
                    at(&off, 1.0),
                    -at(&longer, 0.1),
                    at(&longer, 0.5),
                    at(&longer, 0.9),
                    at(&longer, 1.0)
                );
            }
            // The turn of the nodes' headings: how many are asked one, and get the whole
            // of it, a part, none.
            let turns = crate::camera::par_rows(cells.len(), |i| {
                (lat.turn_asked(cells[i]), lat.turn(cells[i]))
            });
            let asked = turns.iter().filter(|t| t.0 != 0.0).count();
            let whole_turn = turns.iter().filter(|t| t.0 != 0.0 && t.1 == t.0).count();
            let no_turn = turns.iter().filter(|t| t.0 != 0.0 && t.1 == 0.0).count();
            let mut by: Vec<f64> = turns.iter().map(|t| t.1.abs().to_degrees()).collect();
            by.sort_by(f64::total_cmp);
            // Of the track seen from above, the share that runs within 10 degrees of the
            // grid's two axes (any way at all: 22 %).
            let (mut along, mut metres) = (0.0, 0.0);
            let mut ways = [0.0_f64; 9];
            let mut diag = 0.0;
            let long_pairs: Vec<(Cell, Cell)> = web
                .outs
                .iter()
                .flat_map(|(a, v)| v.iter().map(|b| (*a, *b)))
                .filter(|(a, b)| Lattice::is_long(*a, *b) && whole(a) && whole(b))
                .collect();
            let long_links = crate::camera::par_rows(long_pairs.len(), |i| {
                r.link(&web, long_pairs[i].0, long_pairs[i].1)
            });
            // Each link's points end at its own node (`points` ends in the place it is
            // given). Of an ordinary link, the 30 m next to each of its nodes are counted
            // apart: that is where a junction's heading shows.
            let laid = pairs.iter().zip(&links).map(|(k, l)| (false, k, l)).chain(
                long_pairs
                    .iter()
                    .zip(&long_links)
                    .map(|(k, l)| (true, k, l)),
            );
            let (mut by_node, mut by_node_all) = (0.0, 0.0);
            for (long, (_, b), l) in laid {
                let p = l.points(web.nodes[b].p);
                let steps = p.len() - 1;
                for (i, w) in p.windows(2).enumerate() {
                    let d = w[1] - w[0];
                    let len = d.x.hypot(d.z);
                    let way = d.z.atan2(d.x).to_degrees().rem_euclid(90.0);
                    let axis = !(10.0..=80.0).contains(&way);
                    metres += len;
                    ways[((way / 10.0) as usize).min(8)] += len;
                    if axis {
                        along += len;
                    }
                    if (way - 45.0).abs() <= 10.0 {
                        diag += len;
                    }
                    if !long && (i < 10 || i + 10 >= steps) {
                        by_node_all += len;
                        if axis {
                            by_node += len;
                        }
                    }
                }
            }
            println!(
                "HELD seed {seed}: of the track, long links with it, within 10 degrees of x or z {:.1} %, within 10 degrees of a diagonal {:.1} % (any way at all: 22.2); of the 30 m next to each junction, within 10 degrees of x or z {:.1} %",
                100.0 * along / metres,
                100.0 * diag / metres,
                100.0 * by_node / by_node_all
            );
            let shares: Vec<String> = ways
                .iter()
                .map(|w| format!("{:.0}", 100.0 * w / metres))
                .collect();
            println!(
                "HELD seed {seed}: the track's heading from above, folded onto 0 to 90 degrees, % in each 10 degrees: {}",
                shares.join(" ")
            );
            let longs = web
                .outs
                .iter()
                .flat_map(|(a, v)| v.iter().map(|b| (*a, *b)))
                .filter(|(a, b)| Lattice::is_long(*a, *b) && whole(a) && whole(b))
                .count();
            println!(
                "HELD seed {seed}: of {} nodes {asked} are asked a turn: {whole_turn} get the whole of it, {} a part, {no_turn} none; a node's turn: median {:.0}, 1 in 4 over {:.0}, most {:.0} degrees; track within 10 degrees of an axis: {:.1} %; long links {longs}",
                cells.len(),
                asked - whole_turn - no_turn,
                by[by.len() / 2],
                by[by.len() * 3 / 4],
                by[by.len() - 1],
                100.0 * along / metres
            );
            let mut ups: Vec<f64> = cells
                .iter()
                .map(|c| (web.nodes[c].p.y - flats[c].y).abs())
                .collect();
            for ((a, b), l) in pairs.iter().zip(&links) {
                let (fa, fb) = (flats[a], flats[b]);
                let chord = ((fb - fa) * DVec3::new(1.0, 0.0, 1.0)).length();
                chords.push(chord);
                let way = (fb.z - fa.z).atan2(fb.x - fa.x).to_degrees();
                grid += ((way.rem_euclid(90.0) - 45.0).abs() <= 5.0) as usize;
                if l.miss.is_none() {
                    continue;
                }
                missed += 1;
                let (ua, ub) = (lat.settle(*a), lat.settle(*b));
                let (na, nb) = (&web.nodes[a], &web.nodes[b]);
                let (e0, e1) = r.ends(&web, *a, *b);
                let (least, wide) =
                    Lattice::guess(fa, na.yaw + e0.turn, fb, nb.yaw + e1.turn, 30.0);
                let g = grade_at(-0.5 * (na.p.y + nb.p.y));
                println!(
                    "HELD {a:?} to {b:?}: {:?} len {:.0} at {:.2} for {g:.2}; straight line {chord:.0}, guessed {least:.0} to {wide:.0}; fall on the layers {:.1}, as it stands {:.1} (top moved {ua:+.1}, foot {ub:+.1}); kinds {:?} {:?}; lines at top {} in {} out, at foot {} in {} out; headings off its straight line {:+.0} and {:+.0} degrees, leads {:+.0} {:+.0}; tightest bend {:.0} m",
                    l.miss,
                    l.len(),
                    l.grade,
                    fa.y - fb.y,
                    na.p.y - nb.p.y,
                    web.kind(*a),
                    web.kind(*b),
                    lines(&web.ins, a),
                    lines(&web.outs, a),
                    lines(&web.ins, b),
                    lines(&web.outs, b),
                    wrap(na.yaw + e0.turn - (fb.z - fa.z).atan2(fb.x - fa.x)).to_degrees(),
                    wrap(nb.yaw + e1.turn - (fb.z - fa.z).atan2(fb.x - fa.x)).to_degrees(),
                    e0.lead,
                    e1.lead,
                    l.pieces
                        .iter()
                        .filter_map(|p| match p {
                            Piece::Bend { radius, .. } => Some(*radius),
                            _ => None,
                        })
                        .fold(f64::INFINITY, f64::min),
                );
            }
            // Links of different layers that share no node: the least they are apart, and
            // the least height between them where one passes within 5 m of the other seen
            // from above.
            let pts: Vec<Vec<DVec3>> = links.iter().map(|l| l.points(DVec3::ZERO)).collect();
            let gaps = crate::camera::par_rows(pairs.len(), |i| {
                let (mut across, mut over) = (f64::INFINITY, f64::INFINITY);
                for j in i + 1..pairs.len() {
                    let (x, y) = (pairs[i], pairs[j]);
                    if x.0 == y.0 || x.0 == y.1 || x.1 == y.0 || x.1 == y.1 || x.0[1] == y.0[1] {
                        continue;
                    }
                    if web.nodes[&x.0].p.distance(web.nodes[&y.0].p) > 450.0 {
                        continue;
                    }
                    for p in &pts[i][..pts[i].len() - 1] {
                        for o in &pts[j][..pts[j].len() - 1] {
                            across = across.min(p.distance(*o));
                            if (p.x - o.x).hypot(p.z - o.z) < 5.0 {
                                over = over.min((p.y - o.y).abs());
                            }
                        }
                    }
                }
                (across, over)
            });
            let across = gaps.iter().map(|g| g.0).fold(f64::INFINITY, f64::min);
            let over = gaps.iter().map(|g| g.1).fold(f64::INFINITY, f64::min);
            println!(
                "HELD seed {seed}: two links of different layers that share no node are {across:.1} m apart at the least, and {over:.1} m in height where one passes over the other"
            );
            chords.sort_by(f64::total_cmp);
            ups.sort_by(f64::total_cmp);
            let at = |v: &[f64], f: f64| v[((v.len() - 1) as f64 * f) as usize];
            println!(
                "HELD seed {seed}: {missed} of {} links with all their lines miss; within 5 degrees of the grid's four directions {:.0} %; a link's straight line: 1 in 20 under {:.0}, median {:.0}, 1 in 20 over {:.0}, longest {:.0} m; a node off its layer: median {:.1}, 1 in 20 over {:.1}, most {:.1} m",
                pairs.len(),
                100.0 * grid as f64 / pairs.len() as f64,
                at(&chords, 0.05),
                at(&chords, 0.5),
                at(&chords, 0.95),
                at(&chords, 1.0),
                at(&ups, 0.5),
                at(&ups, 0.95),
                at(&ups, 1.0),
            );
        }
    }

    /// What the side curves of a sample's flyovers are like: the five links of each, and
    /// how near a curve comes to a track it is not joined to.
    #[test]
    #[ignore]
    fn probe_slips() {
        use crate::roam::NodeKind;
        let seed = std::env::var("LAT_SEED").map_or(4, |s| s.parse().unwrap());
        let mut r = tuned(seed);
        if r.params.lat.fly == 0.0 {
            r.params.lat.fly = 0.5;
        }
        if r.params.lat.slip == 0.0 {
            r.params.lat.slip = 1.0;
        }
        let (lo, hi) = (
            DVec3::new(-700.0, -700.0, -700.0),
            DVec3::new(700.0, -500.0, 700.0),
        );
        let t = std::time::Instant::now();
        let web = r.web(lo, hi);
        let web_secs = t.elapsed().as_secs_f64();
        let mut pairs: Vec<(Cell, Cell)> = web
            .outs
            .iter()
            .flat_map(|(a, v)| v.iter().map(|b| (*a, *b)))
            .collect();
        pairs.sort_unstable();
        let links = crate::camera::par_rows(pairs.len(), |i| r.link(&web, pairs[i].0, pairs[i].1));
        let pts: Vec<Vec<DVec3>> = pairs
            .iter()
            .zip(&links)
            .map(|((_, b), l)| l.points(web.nodes[b].p))
            .collect();
        let flyovers = web
            .nodes
            .keys()
            .filter(|c| web.kind(**c) == NodeKind::Flyover)
            .count();
        let role = |a: Cell, b: Cell| match (Lattice::slip_of(a), Lattice::slip_of(b)) {
            (None, None) => None,
            (Some(_), Some(_)) => Some(2),
            (None, Some((_, _, false))) => Some(0),
            (Some((_, _, false)), None) => Some(1),
            (None, Some((_, _, true))) => Some(3),
            (Some((_, _, true)), None) => Some(4),
        };
        let names = [
            "what is left of the lower line's link",
            "the stretch to the crossing",
            "the side curve",
            "the stretch from the crossing",
            "what is left of the upper line's link",
        ];
        let mut rows = [(); 5].map(|_| {
            (
                0usize,
                0usize,
                0usize,
                0usize,
                0usize,
                Vec::<f64>::new(),
                0usize,
            )
        });
        let lat = Lattice::new(&r, 0, 1);
        let full = |c: &Cell| {
            let n = |m: &HashMap<Cell, Vec<Cell>>| m.get(c).map_or(0, Vec::len);
            n(&web.ins) == lat.ins(*c).len() && n(&web.outs) == lat.outs(*c).len()
        };
        let whole = |f: Cell| {
            let mut round = lat.ins(f);
            round.extend(lat.outs(f));
            web.kind(f) == NodeKind::Flyover && round.iter().all(full)
        };
        let asked = web.nodes.keys().filter(|c| lat.slip_asked(**c)).count();
        let first: Vec<Cell> = web
            .nodes
            .keys()
            .copied()
            .filter(|c| lat.slip_asked(*c) && lat.slip_first(*c))
            .collect();
        let planned = first
            .iter()
            .filter(|c| !lat.slip_plans(**c).is_empty())
            .count();
        println!(
            "SLIPS of {asked} asked, {} are first among their neighbours, and {planned} of those have places to try",
            first.len()
        );
        let (mut nearest, mut beside) = (f64::INFINITY, f64::INFINITY);
        let none = ([0; 3], [0; 3]);
        let mut worst = (f64::INFINITY, none, none, DVec3::ZERO);
        for (i, ((a, b), l)) in pairs.iter().zip(&links).enumerate() {
            let Some(x) = role(*a, *b) else {
                continue;
            };
            // Only of a flyover that has all its lines in this web, and whose four nodes
            // have theirs.
            let f = Lattice::slip_of(*a).or(Lattice::slip_of(*b)).unwrap().0;
            if !whole(f) {
                continue;
            }
            let row = &mut rows[x];
            row.0 += 1;
            row.1 += usize::from(l.miss == Some(Miss::Gentle));
            row.2 += usize::from(l.miss == Some(Miss::Steep));
            row.3 += usize::from(l.miss == Some(Miss::NoWay));
            row.4 += usize::from(l.how != How::Plain);
            row.5.push(l.len());
            let pen = Lattice::new(&r, 0, 1).pen(&web, *a, *b);
            row.6 += usize::from(!l.samples.iter().step_by(8).all(|s| pen.holds(s.frame.pos)));
            if l.miss.is_some() && std::env::var("LAT_SHOW").is_ok() {
                let (na, nb) = (&web.nodes[a], &web.nodes[b]);
                let (e0, e1) = r.ends(&web, *a, *b);
                let flat = (nb.p - na.p) * DVec3::new(1.0, 0.0, 1.0);
                let (least, wide) = Lattice::guess(
                    na.p,
                    na.yaw + e0.turn,
                    nb.p,
                    nb.yaw + e1.turn,
                    r.params.lat.radius,
                );
                println!(
                    "SHOW {}: {:?} {:?} len {:.0} grade {:.2} for {:.2}; fall {:.1} (rises {:.1} {:.1}), straight line {:.0} at {:.2}, headings {:.2} {:.2}, leads {} {}; guessed {:.0} to {:.0}; {:?} {:?}",
                    names[x], l.how, l.miss, l.len(), l.grade, grade_at(-na.p.y),
                    na.p.y - nb.p.y, e0.rise, e1.rise, flat.length(), flat.z.atan2(flat.x),
                    na.yaw + e0.turn, nb.yaw + e1.turn, e0.lead, e1.lead, least, wide,
                    web.kind(*a), web.kind(*b)
                );
            }
            if x != 2 {
                continue;
            }
            // The side curve against every other track: one that shares no node with it,
            // and one that does, further than 25 m from the node they share.
            for (j, (c, d)) in pairs.iter().enumerate() {
                if j == i || web.nodes[c].p.distance(web.nodes[a].p) > 500.0 {
                    continue;
                }
                let shared: Vec<DVec3> = [c, d]
                    .into_iter()
                    .filter(|n| *n == a || *n == b)
                    .map(|n| web.nodes[n].p)
                    .collect();
                for p in &pts[i] {
                    for o in &pts[j] {
                        let gap = p.distance(*o);
                        if shared.is_empty() {
                            nearest = nearest.min(gap);
                        } else if shared.iter().all(|n| p.distance(*n) > 40.0) {
                            beside = beside.min(gap);
                        }
                        if shared.is_empty() && gap < worst.0 {
                            worst = (gap, (*a, *b), (*c, *d), *p);
                        }
                    }
                }
            }
        }
        println!(
            "SLIPS seed {seed}: {flyovers} flyovers, {asked} asked for a side curve, {} have one in the web, {} of those with all their lines in it; the web took {web_secs:.0} s",
            web.nodes.keys().filter(|c| matches!(Lattice::slip_of(**c), Some((_, _, false)))).count(),
            rows[2].0
        );
        for (name, row) in names.iter().zip(&mut rows) {
            row.5.sort_by(f64::total_cmp);
            let mid = row.5.get(row.5.len() / 2).copied().unwrap_or(0.0);
            println!(
                "SLIPS {name}: {} links; too gentle {}, too steep {}, not home {}; not a plain bend, straight and bend {}; out of its ground {}; length {:.0} to {:.0}, middling {mid:.0}",
                row.0, row.1, row.2, row.3, row.4, row.6,
                row.5.first().copied().unwrap_or(0.0), row.5.last().copied().unwrap_or(0.0)
            );
        }
        println!(
            "SLIPS a side curve comes within {nearest:.1} m of a track it shares no node with, and within {beside:.1} m of one it does, further than 40 m from that node"
        );
        println!("SLIPS the nearest: {worst:?}");
    }

    /// The track before a track first passes over a later pass of itself that goes the same
    /// way, metres, as the growth layer finds a lap (`grown::laps`): up to the first of its
    /// points (they are [`STEP`] apart) that has a piece of the track 36 to 330 m further
    /// on within `near` of it seen from above, more than 3 m off it in height and heading
    /// within 25 degrees of its own. Infinite if it never does.
    fn first_over(pts: &[DVec3], near: f64) -> f64 {
        let (least, most) = ((36.0 / STEP) as usize, (330.0 / STEP) as usize);
        let flat = |p: DVec3| glam::DVec2::new(p.x, p.z);
        let over = |i: usize| {
            let a = flat(pts[i]);
            let way = (flat(pts[i + 1]) - a).normalize_or_zero();
            (i + least..(i + most).min(pts.len() - 1)).any(|j| {
                let (b, c) = (flat(pts[j]), flat(pts[j + 1]));
                let bc = c - b;
                let t = ((a - b).dot(bc) / bc.length_squared().max(1e-9)).clamp(0.0, 1.0);
                bc.normalize_or_zero().dot(way) > 0.9
                    && (pts[i].y - pts[j].y).abs() > 3.0
                    && (b + bc * t).distance(a) < near
            })
        };
        (0..pts.len() - 1)
            .find(|i| over(*i))
            .map_or(f64::INFINITY, |i| i as f64 * STEP)
    }

    /// How near a track's first lap down comes under its own start, seen from above,
    /// metres: of its points 8 to 30 m lower than its first.
    fn under_its_node(pts: &[DVec3]) -> f64 {
        let top = pts[0];
        pts.iter()
            .filter(|p| (8.0..=30.0).contains(&(top.y - p.y)))
            .map(|p| (p.x - top.x).hypot(p.z - top.z))
            .fold(f64::INFINITY, f64::min)
    }

    /// How large a junction is at a few depths ([`junction_at`]).
    #[test]
    #[ignore]
    fn probe_junction() {
        for depth in [100.0, 600.0, 1300.0, 2000.0, 3000.0, 5000.0, 10_000.0] {
            println!(
                "JUNCTION {depth:.0} m down: carts at {:.1} m/s, a junction {:.1} m",
                link::speed_at(depth),
                junction_at(depth)
            );
        }
    }

    /// What the long links of a sample are like.
    #[test]
    #[ignore]
    fn probe_long() {
        // `LAT_Y` sets the heights the box lies between (`-760,-440`).
        let seed = std::env::var("LAT_SEED").map_or(4, |s| s.parse().unwrap());
        let r = tuned(seed);
        let y = std::env::var("LAT_Y").unwrap_or_else(|_| "-760,-440".into());
        let y: Vec<f64> = y.split(',').map(|v| v.parse().unwrap()).collect();
        let (lo, hi) = (
            DVec3::new(-900.0, y[0], -900.0),
            DVec3::new(900.0, y[1], 900.0),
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
                        if !(p.distance(node) < junction_at(-node.y)
                            && q.distance(node) < junction_at(-node.y))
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
        // `LAT_SHOW` names nodes to tell of ("x,layer,z;x,layer,z"): what their long link is.
        let show = std::env::var("LAT_SHOW").unwrap_or_default();
        for c in show.split(';').filter(|c| !c.is_empty()) {
            let v: Vec<i64> = c.split(',').map(|x| x.trim().parse().unwrap()).collect();
            let a = [v[0], v[1], v[2]];
            match pairs.iter().position(|x| x.0 == a) {
                Some(i) => {
                    let (l, b) = (&links[i], pairs[i].1);
                    let pts = l.points(web.nodes[&b].p);
                    let p = web.nodes[&a].p;
                    println!(
                        "SHOW {a:?} at ({:.0}, {:.0}, {:.0}): {:?}, {:.0} m of track, {:?}; {:.0} m before it first runs over a later pass going its way within 5 m, {:.1} m from its node to the nearest pass 8 to 30 m under it; clear of its start: {}",
                        p.x, p.y, p.z, l.how, l.len(), l.miss, first_over(&pts, 5.0),
                        under_its_node(&pts), !under_its_start(&pts)
                    );
                }
                None => println!("SHOW {a:?}: no long link from it in this box"),
            }
        }
        // By shape: the track before a long link first passes over itself, and how near
        // its first lap down comes under its own node.
        for how in [How::Spiral, How::Switchback, How::Oval] {
            let (mut plain, mut under) = (Vec::new(), Vec::new());
            let (mut astart, mut ainto) = (0, 0);
            let q = &r.params.lat;
            let tight = q.lap_switchback.1 < q.lap_switchback.0 || q.lap_oval.1 < q.lap_oval.0;
            for ((a, b), l) in pairs.iter().zip(&links) {
                if l.how == how {
                    let pts = l.points(web.nodes[b].p);
                    plain.push(first_over(&pts, 5.0));
                    under.push(under_its_node(&pts));
                    astart += under_its_start(&pts) as usize;
                    if tight && how != How::Spiral && under_its_start(&pts) {
                        // Where along its start, and what of it lies under that.
                        let skip = (36.0 / STEP).ceil() as usize;
                        let hit = (0..=14).find_map(|i| {
                            (i + skip..pts.len())
                                .find(|j| passes_under(&pts[i..=i], &pts[*j..=*j], lap_deep(&pts)))
                                .map(|j| (i, j))
                        });
                        if let Some((i, j)) = hit {
                            println!(
                                "UNDER {a:?} {how:?}: its point {:.0} m along has the point {:.0} m along {:.1} m under it, {:.1} m off from above",
                                i as f64 * STEP,
                                j as f64 * STEP,
                                pts[i].y - pts[j].y,
                                (pts[i].x - pts[j].x).hypot(pts[i].z - pts[j].z)
                            );
                        }
                    }
                    let last = (LAP_INTO / STEP).ceil() as usize + 1;
                    let mut into: Vec<DVec3> = Vec::new();
                    for u in web.ins.get(a).into_iter().flatten() {
                        let o = r.link(&web, *u, *a).points(web.nodes[a].p);
                        into.extend(&o[o.len().saturating_sub(last)..]);
                    }
                    ainto += passes_under(&into, &pts, lap_deep(&pts)) as usize;
                    if how != How::Spiral && first_over(&pts, 5.0) < 20.0 && tight {
                        let ps: Vec<String> = l
                            .pieces
                            .iter()
                            .map(|p| match p {
                                Piece::Bend { radius, angle, .. } => {
                                    format!("bend {:.0} r {radius:.1}", angle.to_degrees())
                                }
                                Piece::Straight { len } => format!("straight {len:.0}"),
                                _ => format!("{} {:.0}", p.name(), p.len()),
                            })
                            .collect();
                        println!(
                            "LAPS {a:?} {how:?} passes over itself {:.0} m from its node ({:.1} m under its node): {}",
                            first_over(&pts, 5.0),
                            under_its_node(&pts),
                            ps.join(", ")
                        );
                    }
                }
            }
            if plain.is_empty() {
                continue;
            }
            plain.sort_by(f64::total_cmp);
            under.sort_by(f64::total_cmp);
            let at = |v: &[f64], q: f64| v[((v.len() - 1) as f64 * q) as usize];
            println!(
                "LAPS {how:?} ({}): track before it first passes over a later pass going its way, within 5 m: least {:.0}, 1 in 4 under {:.0}, median {:.0} m, under 20 m on {}; any pass 8 to 30 m under its node, seen from above: least {:.1}, 1 in 4 under {:.1}, median {:.1} m, within 8 m on {}; under its own first 40 m: {astart}; under the last 50 m of a line into its node: {ainto}",
                plain.len(),
                plain[0],
                at(&plain, 0.25),
                at(&plain, 0.5),
                plain.iter().filter(|x| **x < 20.0).count(),
                under[0],
                at(&under, 0.25),
                at(&under, 0.5),
                under.iter().filter(|x| **x < 8.0).count(),
            );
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
