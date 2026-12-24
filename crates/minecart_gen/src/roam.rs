//! The network of track through the hollows, second sketch (round W2, second look; the
//! user's model of 2026-12-20): lines head any way, nodes are places the track goes on
//! purpose and only some are junctions, and steepness comes from depth within a band.
//!
//! **Nodes** come from the seed and the place alone: the world is cut into cells and each
//! cell picks its own node, the best spot of hollow in it; a cell of solid rock has a node
//! only sometimes. **Links** run from a node to nodes below it that its fall can reach. Which
//! links exist: every node's line runs on to the lower node it likes best, and a share of
//! the nodes ask for a second line out, to a node no line has reached if there is one. So a
//! node is a waypoint, a split, a merge (of two lines, sometimes three) or a level crossing;
//! a node no line reaches is a line's start, and only a node with no lower node in reach is
//! a line's end. A **link's track** depends on its two ends
//! alone: it leaves one, roams through the most air it can find, turning any way, and comes
//! home to the other, its length set by the height it has to lose.
//!
//! `examples/roam.rs` draws and measures it. Bevy-free (SPEC §14); nothing in the game reads
//! this.

use std::collections::HashMap;

use glam::DVec3;

use crate::hollows::{Hollows, Kind, Region};
use crate::rng::{fnv1a, mix64, Rng};

const P_NODE: u64 = fnv1a("roam node");
const P_PAIR: u64 = fnv1a("roam pair");
const P_WANT: u64 = fnv1a("roam want");
const P_LINK: u64 = fnv1a("roam link");
/// How far a node looks along a line for the end of its hollow, metres.
const AXIS_REACH: f64 = 60.0;

/// A step of a link's track, metres.
pub const STEP: f64 = 3.0;

/// A cell of the world: across x, down the layers (higher is up), across z.
pub type Cell = [i64; 3];

pub(crate) fn cell_key(c: Cell) -> u64 {
    let mut h = 0x0A0A_17E5u64;
    for v in c {
        h = mix64(h ^ (v as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    }
    h
}

/// Of the nodes with two lines each way, three in ten are level crossings (the pane's share).
pub(crate) fn crosses(c: Cell) -> bool {
    cell_key(c) % 10 < 3
}

/// Today's base descent (SPEC §13: 4° + 0.8° · ln(1 + dist / 250 m)) read from depth: a ride
/// falls about 0.114 m a metre, so 250 m of ride is about 28.5 m of depth. Degrees.
pub fn grade_at(depth: f64) -> f64 {
    4.0 + 0.8 * (1.0 + depth.max(0.0) / 28.5).ln()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoamParams {
    /// A cell seen from above, and the height of a layer of cells, metres.
    pub cell: f64,
    pub layer: f64,
    /// Places tried in a cell for its node.
    pub tries: u32,
    /// The chance that a cell with no hollow has a node all the same, in rock.
    pub rock_nodes: f64,
    /// The share of cells with a hollow that have a node (1: all of them).
    pub air_nodes: f64,
    /// Of two nodes nearer than this, metres, only one stays (0: all stay): it keeps a big
    /// hollow, where many cells each find a spot, from filling with lines.
    pub apart: f64,
    /// How far off a node's heading a line may arrive or leave, radians ([`FORK`]; more
    /// stands for junctions that take lines at wider angles, as a crossing does).
    pub fork: f64,
    /// A link holds the steepness of its depth within this, degrees either side.
    pub band: f64,
    /// The tightest turn, metres.
    pub radius: f64,
    /// How far ahead a link looks for air, metres.
    pub look: f64,
    /// A link loses between these heights, metres.
    pub fall: (f64, f64),
    /// A node with no lower node in reach may fall this many times further to find one.
    pub long: f64,
    /// The share of nodes that ask for a second line out.
    pub second_out: f64,
    /// The most lines into one node (2: merges of two; 3: three-way merges too).
    pub most_in: usize,
    /// Off: a link runs straight home without roaming (the baseline).
    pub roam: bool,
    /// A link's track is real pieces from the link solver ([`crate::link`]) instead of the
    /// sketch's steps; `radius` is then the tightest bend.
    pub real: bool,
    /// The network is the warped lattice ([`crate::lattice`]) instead of the cells: its
    /// nodes, links and tracks come from `lat`, `band` and `radius` (the tightest bend a
    /// link may fall back to), and its tracks are always real pieces.
    pub lattice: bool,
    pub lat: crate::lattice::LatticeParams,
}

impl Default for RoamParams {
    /// The busier network the user chose to aim for (DECISIONS 2026-12-20, "aim for layout
    /// C"): nodes about 100 m apart, every node asking for a second line out.
    fn default() -> Self {
        Self {
            cell: 100.0,
            layer: 15.0,
            fall: (6.0, 27.0),
            second_out: 1.0,
            rock_nodes: 0.05,
            long: 3.0,
            ..Self::calm()
        }
    }
}

impl RoamParams {
    /// The calmer network of the first pass (layout B): nodes about 150 m apart, six in ten
    /// asking for a second line out, a node in one solid cell in five.
    pub fn calm() -> Self {
        Self {
            cell: 150.0,
            layer: 22.0,
            tries: 40,
            rock_nodes: 0.2,
            air_nodes: 1.0,
            apart: 0.0,
            fork: FORK,
            band: 1.5,
            radius: 18.0,
            look: 36.0,
            fall: (9.0, 40.0),
            long: 2.0,
            second_out: 0.6,
            most_in: 3,
            roam: true,
            real: false,
            lattice: false,
            lat: crate::lattice::LatticeParams {
                quad: 110.0,
                len: 187.0,
                second: 0.8,
                back: 0.0,
                long: 0.0,
                long_mix: (0.4, 0.3),
                long_zone: 65.0,
                lap_switchback: (12.0, 12.0),
                lap_oval: (16.5, 16.5),
                fly: 0.0,
                slip: 0.0,
                cross: 0.3,
                over: 5.5,
                swing: 1.0,
                swing_scale: 5000.0,
                swing_deep: 1500.0,
                jitter: 0.3,
                warp: 40.0,
                warp_scale: 600.0,
                heave: 4.0,
                nudge: 10.0,
                nudge_y: 0.5,
                hold: false,
                sides: true,
                turn: 0.0,
                seek: 0,
                radius: 30.0,
                zone: 60.0,
                margin: 0.0,
                sweep: 0.0,
                roam: false,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    pub cell: Cell,
    pub p: DVec3,
    pub in_air: bool,
    /// The way the track runs through the node, radians: lines arrive and leave within
    /// [`FORK`] of it. Along the hollow the node stands in, by the longest run of air.
    pub yaw: f64,
}

/// How far off a node's heading a line may arrive or leave, radians (a switch's branch parts
/// from its trunk by about 26 degrees; half of that either side).
pub const FORK: f64 = 0.22;

/// The shortest way from a place and heading to another seen from above, with turns of
/// radius `r`: an arc, a straight and an arc. Its length, the first arc's side and angle, the
/// straight's heading and length, the last arc's side and angle.
pub(crate) fn way_home(
    p: DVec3,
    yaw: f64,
    to: DVec3,
    yaw1: f64,
    r: f64,
) -> (f64, f64, f64, f64, f64, f64, f64) {
    way_home_by(p, yaw, to, yaw1, r, None)
}

/// [`way_home`] with the sides of its two arcs given (`only`): the shortest way that turns
/// to those sides, of infinite length if there is none.
pub(crate) fn way_home_by(
    p: DVec3,
    yaw: f64,
    to: DVec3,
    yaw1: f64,
    r: f64,
    only: Option<(f64, f64)>,
) -> (f64, f64, f64, f64, f64, f64, f64) {
    use std::f64::consts::TAU;
    let mut best = (f64::INFINITY, 1.0, 0.0, yaw, 0.0, 1.0, 0.0);
    if let Some((s0, s1)) = only {
        best = (f64::INFINITY, s0, 0.0, yaw, 0.0, s1, 0.0);
    }
    for s0 in [1.0, -1.0] {
        for s1 in [1.0, -1.0] {
            if only.is_some_and(|o| o != (s0, s1)) {
                continue;
            }
            let (cx, cz) = (p.x - s0 * r * yaw.sin(), p.z + s0 * r * yaw.cos());
            let (ex, ez) = (to.x - s1 * r * yaw1.sin(), to.z + s1 * r * yaw1.cos());
            let d = (ex - cx).hypot(ez - cz);
            let line = (ez - cz).atan2(ex - cx);
            let (heading, straight) = if s0 == s1 {
                (line, d)
            } else if d >= 2.0 * r {
                (
                    line + s0 * (2.0 * r / d).asin(),
                    (d * d - 4.0 * r * r).sqrt(),
                )
            } else {
                continue;
            };
            // An arc a hair short of a full turn is no arc: the steps are 3 m long.
            let arc = |x: f64| {
                let x = x.rem_euclid(TAU);
                if x > TAU - 0.02 {
                    0.0
                } else {
                    x
                }
            };
            let (arc0, arc1) = (arc(s0 * (heading - yaw)), arc(s1 * (yaw1 - heading)));
            let len = r * (arc0 + arc1) + straight;
            if len < best.0 {
                best = (len, s0, arc0, heading, straight, s1, arc1);
            }
        }
    }
    best
}

/// What a node is, by its lines in and out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeKind {
    /// No line in: a line begins here.
    Start,
    /// No line out: a line ends here.
    End,
    /// One in, one out: the track passes on purpose, no choice.
    Waypoint,
    /// One in, two out.
    Split,
    /// Two in, one out.
    Merge,
    /// Two in, two out: two lines cross on the level, no choice.
    Crossing,
    /// Two in, two out: two lines pass one over the other and are not joined, no choice
    /// (the lattice, [`crate::lattice::LatticeParams::fly`]).
    Flyover,
    /// Two or three in, two out: lines merge and the one line splits again at once.
    MergeSplit,
}

/// The nodes and links of a box of the world. Links of nodes nearer the box's edge than
/// [`Roam::margin`] may differ from what a larger box would give.
#[derive(Clone, Debug, Default)]
pub struct Web {
    pub nodes: HashMap<Cell, Node>,
    pub outs: HashMap<Cell, Vec<Cell>>,
    pub ins: HashMap<Cell, Vec<Cell>>,
    /// What the nodes with two lines each way are, where the network says so itself (the
    /// lattice: [`crate::lattice::Lattice::pass`]; a node with a long link is a merge and
    /// a split at once).
    pub set: HashMap<Cell, NodeKind>,
}

impl Web {
    /// Do the two lines of this node each run straight through it, the first line in to
    /// the first line out: a level crossing or a flyover, where a ride has no choice.
    pub fn passes(&self, c: Cell) -> bool {
        matches!(self.kind(c), NodeKind::Crossing | NodeKind::Flyover)
    }

    pub fn kind(&self, c: Cell) -> NodeKind {
        let n_in = self.ins.get(&c).map_or(0, Vec::len);
        let n_out = self.outs.get(&c).map_or(0, Vec::len);
        match (n_in, n_out) {
            (_, 0) => NodeKind::End,
            (0, _) => NodeKind::Start,
            (1, 1) => NodeKind::Waypoint,
            (1, _) => NodeKind::Split,
            (2, 2) if self.set.contains_key(&c) => self.set[&c],
            (2, 2) if crosses(c) => NodeKind::Crossing,
            (_, 1) => NodeKind::Merge,
            _ => NodeKind::MergeSplit,
        }
    }
}

/// A link's track: points [`STEP`] apart, and whether it came home within its band.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub pts: Vec<DVec3>,
    pub len: f64,
    /// Radians turned along it.
    pub turned: f64,
    /// It reached its end node at the node's height (within 2 m) holding the band.
    pub home: bool,
    /// Of a link of real pieces: why it is not as it should be, the speeds it arrives with
    /// (the band's slow and fast end) and the coasting speed of the node's depth, m/s, and
    /// the most pull past the bank along it, degrees.
    pub real: Option<(Option<crate::link::Miss>, f64, f64, f64, f64)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roam {
    pub seed: u64,
    pub params: RoamParams,
    pub hollows: Hollows,
}

impl Roam {
    pub fn new(seed: u64, params: RoamParams, hollows: Hollows) -> Self {
        Self {
            seed,
            params,
            hollows,
        }
    }

    pub fn cell_of(&self, p: DVec3) -> Cell {
        let q = &self.params;
        [
            (p.x / q.cell).floor() as i64,
            (p.y / q.layer).floor() as i64,
            (p.z / q.cell).floor() as i64,
        ]
    }

    /// The node of a cell, if it has one: the best spot of hollow in it (the lattice: the
    /// node of that place of the lattice, heading and all).
    pub fn node(&self, cell: Cell) -> Option<Node> {
        use crate::lattice::Lattice;
        if self.params.lattice {
            let k = Lattice::level(cell);
            return Lattice::new(self, k, k).node(cell);
        }
        let q = &self.params;
        let lo = DVec3::new(
            cell[0] as f64 * q.cell,
            cell[1] as f64 * q.layer,
            cell[2] as f64 * q.cell,
        );
        let size = DVec3::new(q.cell, q.layer, q.cell);
        let far = DVec3::splat(AXIS_REACH);
        let region = self.hollows.region(lo - far, lo + size + far);
        let mut rng = Rng::new(self.seed, cell_key(cell), P_NODE);
        let rock_ok = rng.chance(q.rock_nodes);
        let air_ok = rng.chance(q.air_nodes);
        let mut best: Option<(f64, DVec3, bool)> = None;
        for _ in 0..q.tries {
            let p = lo + size * DVec3::new(rng.unit(), rng.unit(), rng.unit());
            let (d, k) = region.sd(p);
            let (score, air) = if d < -1.5 {
                let kind = match k {
                    Kind::Sited => 5.0,
                    Kind::Cavern | Kind::Chasm => 3.0,
                    Kind::Cave => 2.0,
                };
                (kind + (-d).min(6.0) / 6.0, true)
            } else {
                (-(d + 1.5).min(60.0) / 10.0, false)
            };
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, p, air));
            }
        }
        let (_, p, in_air) = best?;
        if !(if in_air { air_ok } else { rock_ok }) {
            return None;
        }
        // The heading: along the hollow, by the longest run of air through the spot seen from
        // above (six lines tried); which of its two ways, and any way at all in rock, is a draw.
        let turn = rng.range(0.0, std::f64::consts::TAU);
        let mut yaw = turn;
        if in_air {
            let run = |yaw: f64| {
                let dir = DVec3::new(yaw.cos(), 0.0, yaw.sin());
                let mut d = 0.0;
                while d < AXIS_REACH && region.sd(p + dir * (d + 6.0)).0 < 0.0 {
                    d += 6.0;
                }
                d
            };
            let mut longest = -1.0;
            for k in 0..6 {
                let line = turn + k as f64 * std::f64::consts::PI / 6.0;
                let len = run(line) + run(line + std::f64::consts::PI);
                if len > longest {
                    longest = len;
                    yaw = line;
                }
            }
            if rng.chance(0.5) {
                yaw += std::f64::consts::PI;
            }
        }
        Some(Node {
            cell,
            p,
            in_air,
            yaw,
        })
    }

    /// The longest a link can be, seen from above, metres.
    pub fn reach(&self) -> f64 {
        if self.params.lattice {
            return 2.0 * self.params.lat.quad;
        }
        self.params.long.max(1.0) * self.params.fall.1
            / (grade_at(100.0) - self.params.band).to_radians().tan()
    }

    /// How far inside a box's edge a node must be for its links to be the world's own: a
    /// node's lines depend on the nodes it can reach and on who else can reach those.
    pub fn margin(&self) -> f64 {
        // The lattice's links hang on the place alone: room for a link to lie in is enough.
        if self.params.lattice {
            return 2.0 * self.params.lat.quad;
        }
        3.0 * (self.reach() + self.params.cell)
    }

    /// How well a link from `a` down to `b` would do, or `None` if `a`'s fall cannot reach
    /// `b`: the same for both ends.
    fn liking(&self, a: &Node, b: &Node, long: f64) -> Option<f64> {
        let q = &self.params;
        let fall = a.p.y - b.p.y;
        if fall < q.fall.0 || fall > long * q.fall.1 {
            return None;
        }
        let across = (a.p.x - b.p.x).hypot(a.p.z - b.p.z);
        let g = grade_at(-0.5 * (a.p.y + b.p.y));
        // The band takes up what the turn for home costs; past that the node is out of reach.
        if across > 0.95 * fall / g.to_radians().tan() - 10.0 || across < 20.0 {
            return None;
        }
        // Room to roam: the track about one and a half times the straight line.
        let room = fall / g.to_radians().tan() / across;
        let chance = Rng::new(
            self.seed,
            cell_key(a.cell) ^ cell_key(b.cell).rotate_left(23),
            P_PAIR,
        )
        .unit();
        Some(1.0 - (room / 1.6).ln().abs() + 0.5 * chance + if b.in_air { 0.4 } else { 0.0 })
    }

    /// The nodes of a box and the links agreed among them.
    pub fn web(&self, lo: DVec3, hi: DVec3) -> Web {
        if self.params.lattice {
            return crate::lattice::Lattice::web(self, lo, hi);
        }
        let q = &self.params;
        let (c0, c1) = (self.cell_of(lo), self.cell_of(hi));
        let mut cells = Vec::new();
        for x in c0[0]..=c1[0] {
            for y in c0[1]..=c1[1] {
                for z in c0[2]..=c1[2] {
                    cells.push([x, y, z]);
                }
            }
        }
        let found = crate::camera::par_rows(cells.len(), |i| self.node(cells[i]));
        let mut web = Web::default();
        let all: HashMap<Cell, Node> = found.into_iter().flatten().map(|n| (n.cell, n)).collect();
        // Of two nodes too near one another the one its cell's draw favours stays. A node
        // gives way to any nearer cell's choice, kept or not, so this is settled by the
        // cells next to it alone.
        let rank = |c: Cell| mix64(cell_key(c) ^ self.seed.rotate_left(17));
        let (near_xz, near_y) = (
            (q.apart / q.cell).ceil() as i64,
            (q.apart / q.layer).ceil() as i64,
        );
        for (c, n) in &all {
            let mut stays = true;
            if q.apart > 0.0 {
                'near: for dx in -near_xz..=near_xz {
                    for dy in -near_y..=near_y {
                        for dz in -near_xz..=near_xz {
                            let o = [c[0] + dx, c[1] + dy, c[2] + dz];
                            if let Some(m) = all.get(&o) {
                                if o != *c && (m.p - n.p).length() < q.apart && rank(o) > rank(*c) {
                                    stays = false;
                                    break 'near;
                                }
                            }
                        }
                    }
                }
            }
            if stays {
                web.nodes.insert(*c, *n);
            }
        }
        // Every lower node a node's fall can reach, best liked first.
        let side = (self.reach() / q.cell).ceil() as i64;
        let (down0, down1) = (
            (q.fall.0 / q.layer).floor() as i64,
            (q.long.max(1.0) * q.fall.1 / q.layer).ceil() as i64 + 1,
        );
        let ids: Vec<Cell> = {
            let mut v: Vec<Cell> = web.nodes.keys().copied().collect();
            v.sort_unstable();
            v
        };
        // (Each node looks at thousands of cells below it: a table of the box's cells, holding
        // the node's place in `ids` plus one, answers that many times faster than the map.)
        let dim = [0, 1, 2].map(|k| (c1[k] - c0[k] + 1) as usize);
        let slot = |c: &Cell| {
            let at = [0, 1, 2].map(|k| (c[k] - c0[k]) as usize);
            (at[0] < dim[0] && at[1] < dim[1] && at[2] < dim[2])
                .then(|| (at[0] * dim[1] + at[1]) * dim[2] + at[2])
        };
        let mut table = vec![0u32; dim[0] * dim[1] * dim[2]];
        for (i, c) in ids.iter().enumerate() {
            table[slot(c).expect("a node of the box")] = i as u32 + 1;
        }
        let found: Vec<Node> = ids.iter().map(|c| web.nodes[c]).collect();
        let node_at = |c: &Cell| match slot(c).map_or(0, |k| table[k]) {
            0 => None,
            i => Some(&found[i as usize - 1]),
        };
        let likes: Vec<Vec<(f64, Cell)>> = crate::camera::par_rows(ids.len(), |i| {
            let a = &found[i];
            let mut v = Vec::new();
            // A node with no lower node in reach falls further to find one, so that a line
            // does not end where the player had no choice.
            for long in [1.0, q.long] {
                for dx in -side..=side {
                    for dz in -side..=side {
                        for dy in down0..=down1 {
                            let c = [a.cell[0] + dx, a.cell[1] - dy, a.cell[2] + dz];
                            if let Some(b) = node_at(&c) {
                                if let Some(w) = self.liking(a, b, long) {
                                    v.push((w, c));
                                }
                            }
                        }
                    }
                }
                if !v.is_empty() || long >= q.long {
                    break;
                }
            }
            v.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.cmp(&y.1)));
            v
        });
        // A node that can reach lower nodes heads towards the three it likes best (the
        // hollow's own line stays the heading of a node that reaches none): the lines of a
        // place then run the same way through it.
        for (i, a) in ids.iter().enumerate() {
            let from = web.nodes[a].p;
            let mut to = DVec3::ZERO;
            for (_, b) in likes[i].iter().take(3) {
                let d = web.nodes[b].p - from;
                to += DVec3::new(d.x, 0.0, d.z).normalize_or_zero();
            }
            if to.length() > 0.2 {
                web.nodes.get_mut(a).unwrap().yaw = to.z.atan2(to.x);
            }
        }
        // A link must have a way from the one heading onto the other that its fall can
        // cover, however it leaves and arrives within the forks. A node none of whose links
        // suits keeps the one it likes best.
        let suits = |a: &Cell, b: &Cell| {
            let (a, b) = (&web.nodes[a], &web.nodes[b]);
            let g = grade_at(-0.5 * (a.p.y + b.p.y));
            let h = a.p.y - b.p.y;
            let longest = h / (g - 0.7 * q.band).to_radians().tan();
            let shortest = h / (g + 0.7 * q.band).to_radians().tan();
            let far = (a.p.x - b.p.x).hypot(a.p.z - b.p.z) >= 4.0 * q.radius;
            if q.real {
                // Real pieces leave and arrive on the headings themselves, by a lead and
                // a grade at each end, and their bends are wider than their radius.
                let d = crate::link::Dials::default();
                let t = d.lead_len + d.grade_len;
                let r = crate::link::wide(q.radius);
                let dir = |yaw: f64| DVec3::new(yaw.cos(), 0.0, yaw.sin());
                let (pa, pb) = (a.p + dir(a.yaw) * t, b.p - dir(b.yaw) * t);
                let way = 2.0 * t + way_home(pa, a.yaw, pb, b.yaw, r).0;
                let far = (pa.x - pb.x).hypot(pa.z - pb.z) >= 4.0 * r;
                return way <= longest
                    && (way >= shortest || way + std::f64::consts::TAU * r <= longest || far);
            }
            [-q.fork, q.fork].iter().all(|x| {
                [-q.fork, q.fork].iter().all(|y| {
                    let way = way_home(a.p, a.yaw + x, b.p, b.yaw + y, q.radius).0;
                    // Short enough for the fall; and where it is too short, room to lengthen
                    // it: a loop that fits, or roaming on with the node still far off.
                    way <= longest
                        && (way >= shortest
                            || way + std::f64::consts::TAU * q.radius <= longest
                            || far)
                })
            })
        };
        let likes: Vec<Vec<(f64, Cell)>> = crate::camera::par_rows(ids.len(), |i| {
            let (a, all) = (&ids[i], &likes[i]);
            let fit: Vec<(f64, Cell)> = all.iter().filter(|(_, b)| suits(a, b)).copied().collect();
            if fit.is_empty() {
                all.iter().take(1).copied().collect()
            } else {
                fit
            }
        });
        let wants_two = |c: Cell| Rng::new(self.seed, cell_key(c), P_WANT).chance(q.second_out);
        // First, every node's line runs on to the lower node it likes best: nothing that can
        // reach a lower node is a line's end, and no node is asked to wait its turn.
        for (i, a) in ids.iter().enumerate() {
            if let Some((_, b)) = likes[i].first() {
                web.outs.entry(*a).or_default().push(*b);
                web.ins.entry(*b).or_default().push(*a);
            }
        }
        // Then a node that wants a second line out asks for one: a node no line has reached
        // if it can reach one, else the next it likes. A node takes the best liked of those
        // who ask, up to `most_in` lines in.
        let first_ins: HashMap<Cell, usize> = web.ins.iter().map(|(c, v)| (*c, v.len())).collect();
        let mut asks: HashMap<Cell, Vec<(f64, Cell)>> = HashMap::new();
        for (i, a) in ids.iter().enumerate() {
            if likes[i].len() < 2 || !wants_two(*a) {
                continue;
            }
            let rest = &likes[i][1..];
            let pick = rest
                .iter()
                .find(|(_, b)| !first_ins.contains_key(b))
                .or_else(|| {
                    rest.iter().find(|(_, b)| {
                        first_ins.get(b).is_some_and(|n| *n < q.most_in) && suits(a, b)
                    })
                });
            if let Some((w, b)) = pick {
                asks.entry(*b).or_default().push((*w, *a));
            }
        }
        let mut order: Vec<Cell> = asks.keys().copied().collect();
        order.sort_unstable();
        for b in order {
            let mut v = asks.remove(&b).unwrap();
            v.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.cmp(&y.1)));
            for (_, a) in v {
                let ins = web.ins.entry(b).or_default();
                if ins.len() >= q.most_in {
                    break;
                }
                ins.push(a);
                web.outs.entry(a).or_default().push(b);
            }
        }
        web
    }

    /// The track of the link from `a` down to `b`: it leaves `a` on the node's heading, roams
    /// through the most air it finds, turning any way, and comes home to `b` on that node's
    /// heading as its fall runs out.
    pub fn track(&self, a: &Node, b: &Node) -> Track {
        use std::f64::consts::TAU;
        let q = &self.params;
        let grow = DVec3::splat(self.reach() + 60.0);
        let region = self
            .hollows
            .region(a.p.min(b.p) - grow, a.p.max(b.p) + grow);
        let mut rng = Rng::new(
            self.seed,
            cell_key(a.cell) ^ cell_key(b.cell).rotate_left(23),
            P_LINK,
        );
        let r = q.radius;
        let yaw0 = a.yaw + rng.range(-q.fork, q.fork);
        let yaw1 = b.yaw + rng.range(-q.fork, q.fork);
        let to_b = |p: DVec3| (b.p.x - p.x).hypot(b.p.z - p.z);
        let most = STEP / r;
        let turns = [-most, -0.5 * most, 0.0, 0.5 * most, most];
        // The shortest way home seen from above: an arc, a straight and an arc onto the
        // node's heading. Its length, the first arc's side and angle, the straight's heading
        // and length, the last arc's side and angle.
        let way = |p: DVec3, yaw: f64| way_home(p, yaw, b.p, yaw1, r);
        let tan = |deg: f64| deg.to_radians().tan();
        // Roaming is over when the way home needs the track that is left at the depth's own
        // grade; the band then takes up the rest.
        let must_home = |p: DVec3, yaw: f64| {
            way(p, yaw).0 + STEP > (p.y - b.p.y).max(0.0) / tan(grade_at(-p.y))
        };
        // A place the track may roam to: some way home from it loses the height left within
        // the band. The shortest way must not be too long; and where it is too short there
        // must be room to lengthen it, by a loop that fits or by roaming on with the node
        // still far off.
        let can_home = |p: DVec3, yaw: f64| {
            let g = grade_at(-p.y);
            let h = (p.y - b.p.y).max(0.0);
            let longest = h / tan(g - 0.8 * q.band);
            let shortest = h / tan(g + 0.8 * q.band);
            let d = way(p, yaw).0;
            d <= longest && (d >= shortest || d + TAU * r <= longest || to_b(p) >= 4.0 * r)
        };
        let step = |p: DVec3, yaw: f64, grade: f64| {
            let g = grade.to_radians();
            p + DVec3::new(yaw.cos() * g.cos(), -g.sin(), yaw.sin() * g.cos()) * STEP
        };
        let mut p = a.p;
        let mut yaw = yaw0;
        let mut pts = vec![p];
        let mut turned = 0.0;
        let horizon = (q.look / STEP).round().max(2.0) as usize;
        let limit = (3.0 * self.reach() / STEP) as usize + 200;
        while q.roam && pts.len() < limit && !must_home(p, yaw) {
            let g = grade_at(-p.y);
            // Look ahead, keep the ways with the most air, take the first step of the best.
            let mut beam: Vec<(DVec3, f64, f64, f64)> = vec![(p, yaw, 0.0, 0.0)];
            let mut any = false;
            for depth in 0..horizon {
                let mut next = Vec::with_capacity(beam.len() * turns.len());
                for &(bp, byaw, score, first) in &beam {
                    for &t in &turns {
                        let np = step(bp, byaw + t, grade_at(-bp.y));
                        if !can_home(np, byaw + t) {
                            continue;
                        }
                        let d = region.sd(np).0;
                        let gain = if d < 0.0 { STEP } else { -0.02 * d.min(60.0) }
                            - 0.15 * t.abs() / most
                            - if must_home(np, byaw + t) { 1.0 } else { 0.0 };
                        next.push((
                            np,
                            byaw + t,
                            score + gain,
                            if depth == 0 { t } else { first },
                        ));
                    }
                }
                next.sort_by(|x, y| y.2.total_cmp(&x.2));
                next.truncate(20);
                if next.is_empty() {
                    break;
                }
                any = true;
                beam = next;
            }
            // No step keeps a way home: go home from here.
            if !any {
                break;
            }
            let turn = beam
                .iter()
                .max_by(|x, y| {
                    let end =
                        |s: &(DVec3, f64, f64, f64)| s.2 - 0.2 * region.sd(s.0).0.clamp(0.0, 60.0);
                    end(x).total_cmp(&end(y))
                })
                .map_or(0.0, |s| s.3);
            yaw += turn;
            turned += turn.abs();
            p = step(p, yaw, g);
            pts.push(p);
        }
        // Home: the arc, the straight and the arc, falling evenly by the height left. With
        // more height left than the band's steepest loses on the way, the first arc goes
        // round once or twice more (a loop loses height in a small space).
        let (mut len, s0, mut arc0, heading, straight, s1, arc1) = way(p, yaw);
        let g = grade_at(-0.5 * (p.y + b.p.y));
        let h = p.y - b.p.y;
        while h / len.max(STEP) > tan(g + q.band) && h / (len + TAU * r) >= tan(g - q.band) {
            arc0 += TAU;
            len += TAU * r;
        }
        let slope = h / len.max(STEP);
        let home = slope <= tan(g + q.band) + 1e-9 && slope >= tan(g - q.band) - 1e-9;
        let fall = slope.clamp(tan(g - q.band), tan(g + q.band));
        let heading_at = |d: f64| {
            if d < r * arc0 {
                yaw + s0 * d / r
            } else if d < r * arc0 + straight {
                heading
            } else {
                heading + s1 * (d - r * arc0 - straight) / r
            }
        };
        let n = (len / STEP).floor() as usize;
        for k in 0..n {
            let at = heading_at((k as f64 + 0.5) * STEP);
            p += DVec3::new(at.cos(), -fall, at.sin()) * STEP;
            pts.push(p);
        }
        turned += arc0 + arc1;
        pts.push(b.p);
        Track {
            len: (pts.len() - 1) as f64 * STEP,
            pts,
            turned,
            home,
            real: None,
        }
    }

    /// The ends of the link from `a` to `b` at its two nodes: at a level crossing the two
    /// lines pass at an angle; at a split the ways out part by leads, the leftmost to the
    /// left; at a merge the ways in join by leads.
    pub fn ends(&self, web: &Web, a: Cell, b: Cell) -> (crate::link::End, crate::link::End) {
        use crate::link::End;
        let end = |at: Cell, others: &[Cell], this: Cell, crossing: bool| -> End {
            let i = others.iter().position(|c| *c == this).unwrap_or(0);
            // Where a line's other node stands. Of a line that a flyover's side curve cuts
            // it is the node the line had before, not the curve's node on the way to it
            // (seen from the flyover itself, the node past its own split or merge): so
            // nothing at a node of the lattice hangs on a side curve.
            let slip_of = crate::lattice::Lattice::slip_of;
            let far = |c: Cell| -> DVec3 {
                let past = |m: &HashMap<Cell, Vec<Cell>>| {
                    m.get(&c).and_then(|v| v.first().copied()).unwrap_or(c)
                };
                let c = match slip_of(c) {
                    Some((f, _, _)) if f != at && slip_of(at).is_none() => f,
                    Some((_, _, false)) if slip_of(at).is_none() => past(&web.ins),
                    Some((_, _, true)) if slip_of(at).is_none() => past(&web.outs),
                    _ => c,
                };
                web.nodes[&c].p
            };
            if crossing && self.params.lattice {
                // The lattice's two lines each run straight over: this one passes along
                // the mean of its way in and its way out.
                let n = &web.nodes[&at];
                let flat = |d: DVec3| DVec3::new(d.x, 0.0, d.z).normalize_or_zero();
                let (u, m) = (web.ins[&at][i], web.outs[&at][i]);
                let through = flat(n.p - far(u)) + flat(far(m) - n.p);
                // At a flyover the line along one diagonal of the lattice passes over
                // the line along the other, whichever node it is: a link between two
                // flyovers then passes both over, or both under.
                let over = (this[0] - at[0]) * (this[2] - at[2]) > 0;
                let rise = match web.kind(at) {
                    NodeKind::Flyover if over => 0.5 * self.params.lat.over,
                    NodeKind::Flyover => -0.5 * self.params.lat.over,
                    _ => 0.0,
                };
                return End {
                    turn: crate::lattice::wrap(through.z.atan2(through.x) - n.yaw),
                    lead: 0.0,
                    rise,
                };
            }
            if crossing {
                return End {
                    turn: if i == 0 {
                        self.params.fork
                    } else {
                        -self.params.fork
                    },
                    ..End::default()
                };
            }
            if others.len() < 2 {
                return End::default();
            }
            // Where the other node of each line lies off this node's heading: the nodes'
            // yaw rises to the right, so the least is the leftmost.
            let n = &web.nodes[&at];
            let off = |c: &Cell| {
                let d = far(*c) - n.p;
                n.yaw.cos() * d.z - n.yaw.sin() * d.x
            };
            // A flyover's side curve leaves its line, and joins the other, as a turnout:
            // the line runs straight on and the curve parts from it by a lead.
            if let Some((f, _, _)) = crate::lattice::Lattice::slip_of(at) {
                if this == f {
                    return End::default();
                }
                return End {
                    lead: if off(&this) < off(&f) { 1.0 } else { -1.0 },
                    ..End::default()
                };
            }
            // The lattice's long link lies right under or over this node: it parts to the
            // side its sister's far node is not on.
            let long = |c: &Cell| self.params.lattice && (c[1] - at[1]).abs() == 2;
            if let (Some(_), Some(near)) = (
                others.iter().find(|c| long(c)),
                others.iter().find(|c| !long(c)),
            ) {
                let lead = if off(near) < 0.0 { 1.0 } else { -1.0 };
                return End {
                    lead: if long(&this) { -lead } else { lead },
                    ..End::default()
                };
            }
            let mut order: Vec<Cell> = others.to_vec();
            order.sort_by(|x, y| off(x).total_cmp(&off(y)).then(x.cmp(y)));
            let rank = order.iter().position(|c| *c == this).unwrap();
            let lead = if rank == 0 {
                1.0
            } else if rank == order.len() - 1 {
                -1.0
            } else {
                0.0
            };
            End {
                lead,
                ..End::default()
            }
        };
        let none: Vec<Cell> = Vec::new();
        let outs = web.outs.get(&a).unwrap_or(&none);
        let ins = web.ins.get(&b).unwrap_or(&none);
        // A crossing's line keeps its side: the line that came in first goes out first.
        (
            end(a, outs, b, web.passes(a)),
            end(b, ins, a, web.passes(b)),
        )
    }

    /// The link from `a` to `b` as real pieces ([`crate::link::solve`]).
    pub fn link(&self, web: &Web, a: Cell, b: Cell) -> crate::link::Link {
        if self.params.lattice {
            return crate::lattice::Lattice::link(self, web, a, b);
        }
        let (na, nb) = (&web.nodes[&a], &web.nodes[&b]);
        let grow = DVec3::splat(self.reach() + 60.0);
        let region = self
            .hollows
            .region(na.p.min(nb.p) - grow, na.p.max(nb.p) + grow);
        let (from_end, to_end) = self.ends(web, a, b);
        let dials = crate::link::Dials {
            radius: self.params.radius,
            band: self.params.band,
            roam: self.params.roam,
            ..Default::default()
        };
        crate::link::solve(
            crate::link::Ask {
                from: na.p,
                from_yaw: na.yaw,
                from_end,
                to: nb.p,
                to_yaw: nb.yaw,
                to_end,
                region: &region,
                rng: Rng::new(self.seed, cell_key(a) ^ cell_key(b).rotate_left(23), P_LINK),
                pen: None,
                first: &[],
                sides: None,
                laps: (0.0, 0.0),
            },
            &dials,
        )
    }

    /// The track of the link from `a` to `b` in `web`: the sketch's ([`Roam::track`]), or
    /// with `real` the link solver's pieces sampled as the sketch's points are.
    pub fn track_in(&self, web: &Web, a: Cell, b: Cell) -> Track {
        if !self.params.real && !self.params.lattice {
            return self.track(&web.nodes[&a], &web.nodes[&b]);
        }
        let link = self.link(web, a, b);
        let pts = link.points(web.nodes[&b].p);
        let last = link.bands.last().copied().unwrap_or_default();
        Track {
            len: (pts.len() - 1) as f64 * STEP,
            pts,
            turned: link.turned,
            home: link.miss.is_none(),
            real: Some((link.miss, last.lo, last.hi, link.speed_home, link.pull_most)),
        }
    }

    /// What the hollows are at a point: 0 in rock, else 1 + the kind's place in `Kind::ALL`.
    pub fn kind_at(region: &Region, p: DVec3) -> u8 {
        let (d, k) = region.sd(p);
        if d < 0.0 {
            1 + Kind::ALL.iter().position(|x| *x == k).unwrap() as u8
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hollows::HollowParams;

    fn roam(seed: u64) -> Roam {
        Roam::new(
            seed,
            RoamParams::default(),
            Hollows::new(seed, HollowParams::some()),
        )
    }

    /// A node is the same whatever box it is asked through, and so are the links of a node
    /// further inside the box than the margin.
    #[test]
    fn nodes_and_links_come_from_the_seed_and_the_place_alone() {
        let r = roam(6);
        let m = r.margin();
        let mid = DVec3::new(300.0, -600.0, -200.0);
        let half = DVec3::new(260.0, 60.0, 260.0);
        let grow = |extra: f64| DVec3::new(m + extra, 0.25 * m + extra, m + extra);
        let small = r.web(mid - half - grow(0.0), mid + half + grow(0.0));
        let large = r.web(mid - half - grow(450.0), mid + half + grow(450.0));
        let mut seen = 0;
        for (c, n) in &small.nodes {
            assert_eq!(r.node(*c).map(|x| x.p), Some(n.p));
            if n.p.cmpge(mid - half).all() && n.p.cmple(mid + half).all() {
                seen += 1;
                assert_eq!(large.nodes.get(c), Some(n));
                assert_eq!(small.outs.get(c), large.outs.get(c), "out of {c:?}");
                assert_eq!(small.ins.get(c), large.ins.get(c), "into {c:?}");
            }
        }
        assert!(seen > 20, "only {seen} nodes inside");
    }

    /// Lines in and out are one or two, both ends of a link agree, and every link goes down.
    #[test]
    fn a_node_has_one_or_two_lines_each_way() {
        let r = roam(2);
        let web = r.web(
            DVec3::new(-900.0, -800.0, -900.0),
            DVec3::new(900.0, -400.0, 900.0),
        );
        assert!(web.nodes.len() > 300, "{} nodes", web.nodes.len());
        let mut links = 0;
        for (a, outs) in &web.outs {
            assert!(!outs.is_empty() && outs.len() <= 2);
            for b in outs {
                links += 1;
                assert!(web.ins[b].contains(a));
                assert!(web.nodes[b].p.y < web.nodes[a].p.y);
            }
        }
        for ins in web.ins.values() {
            assert!(!ins.is_empty());
        }
        assert!(links > 300, "{links} links");
    }

    /// A link's track leaves its node, falls all the way and comes home, and is the same
    /// asked twice.
    #[test]
    fn a_track_roams_and_comes_home() {
        let r = roam(3);
        let web = r.web(
            DVec3::new(-500.0, -700.0, -500.0),
            DVec3::new(500.0, -500.0, 500.0),
        );
        let (mut n, mut homes) = (0, 0);
        let mut cells: Vec<&Cell> = web.outs.keys().collect();
        cells.sort_unstable();
        for a in cells.into_iter().take(40) {
            let b = web.outs[a][0];
            let t = r.track(&web.nodes[a], &web.nodes[&b]);
            n += 1;
            homes += t.home as usize;
            if !t.home {
                let e = t.pts[t.pts.len() - 2];
                let z = web.nodes[&b].p;
                if std::env::var("ROAM_TRACE").is_ok() {
                    for (k, q) in t.pts.iter().enumerate() {
                        println!(
                            "  {k} across {:.0} high {:.1}",
                            (q.x - z.x).hypot(q.z - z.z),
                            q.y - z.y
                        );
                    }
                }
                println!(
                    "missed: {:.1} m high, {:.1} m off, track {:.0} m, straight {:.0} m",
                    e.y - z.y,
                    (e.x - z.x).hypot(e.z - z.z),
                    t.len,
                    (web.nodes[a].p - z).length()
                );
            }
            assert_eq!(t.pts[0], web.nodes[a].p);
            assert_eq!(*t.pts.last().unwrap(), web.nodes[&b].p);
            for w in t.pts[..t.pts.len() - 1].windows(2) {
                assert!(w[1].y < w[0].y);
            }
            assert_eq!(t, r.track(&web.nodes[a], &web.nodes[&b]));
        }
        // About one link in ten still misses its grade (W2.md, "nodes with a heading"): a
        // node none of whose links suits its heading keeps the one it likes best.
        assert!(homes * 10 >= n * 8, "{homes} of {n} tracks came home");
    }
}

#[cfg(test)]
mod probe {
    use super::*;
    use crate::hollows::HollowParams;

    #[test]
    #[ignore]
    fn probe_real_links() {
        let r = Roam::new(
            3,
            RoamParams {
                real: true,
                radius: 12.0,
                ..RoamParams::default()
            },
            Hollows::new(3, HollowParams::some()),
        );
        let web = r.web(
            DVec3::new(-700.0, -750.0, -700.0),
            DVec3::new(700.0, -450.0, 700.0),
        );
        let mut cells: Vec<&Cell> = web.outs.keys().collect();
        cells.sort_unstable();
        let mut n = 0;
        for a in cells {
            for b in &web.outs[a] {
                let (na, nb) = (&web.nodes[a], &web.nodes[b]);
                if na.p.x.abs() > 300.0 || na.p.z.abs() > 300.0 {
                    continue;
                }
                let l = r.link(&web, *a, *b);
                let g = grade_at(-0.5 * (na.p.y + nb.p.y));
                let h = na.p.y - nb.p.y;
                let (e0, e1) = r.ends(&web, *a, *b);
                let roamed = l.pieces.len();
                println!(
                    "{:?} len {:.0} across {:.0} fall {:.1} wants {:.0}..{:.0} grade {:.1} pieces {roamed} leads {} {} sketchway {:.0}",
                    l.miss,
                    l.len(),
                    (na.p.x - nb.p.x).hypot(na.p.z - nb.p.z),
                    h,
                    h / (g + 1.5).to_radians().tan(),
                    h / (g - 1.5).to_radians().tan(),
                    l.grade,
                    e0.lead,
                    e1.lead,
                    way_home(na.p, na.yaw, nb.p, nb.yaw, 12.0).0,
                );
                n += 1;
                if n > 70 {
                    return;
                }
            }
        }
    }

    /// Where along a real link the air is: the first and last 30 m (lead and grade), and
    /// the rest by tenths of the link.
    #[test]
    #[ignore]
    fn probe_air_along() {
        let radius: f64 = std::env::var("PROBE_RADIUS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(8.0);
        let r = Roam::new(
            3,
            RoamParams {
                real: true,
                radius,
                roam: std::env::var("PROBE_NOROAM").is_err(),
                ..RoamParams::default()
            },
            Hollows::new(3, HollowParams::some()),
        );
        let web = r.web(
            DVec3::new(-800.0, -800.0, -800.0),
            DVec3::new(800.0, -400.0, 800.0),
        );
        let mut cells: Vec<&Cell> = web.outs.keys().collect();
        cells.sort_unstable();
        let (mut ends, mut mid) = ([0.0_f64; 2], [[0.0_f64; 2]; 10]);
        let (mut total, mut n, mut pieces) = ([0.0_f64; 2], 0, 0);
        for a in cells {
            for b in &web.outs[a] {
                let (na, nb) = (&web.nodes[a], &web.nodes[b]);
                if na.p.x.abs() > 400.0 || na.p.z.abs() > 400.0 {
                    continue;
                }
                let l = r.link(&web, *a, *b);
                if l.miss.is_some() {
                    continue;
                }
                let grow = DVec3::splat(r.reach() + 200.0);
                let region = r
                    .hollows
                    .region(na.p.min(nb.p) - grow, na.p.max(nb.p) + grow);
                let len = l.len();
                let s0 = l.samples[0].s;
                for smp in l.samples.iter().step_by(8) {
                    let s = smp.s - s0;
                    let air = (region.sd(smp.frame.pos).0 < 0.0) as usize as f64;
                    total[0] += air;
                    total[1] += 1.0;
                    if s < 30.0 || s > len - 30.0 {
                        ends[0] += air;
                        ends[1] += 1.0;
                    } else {
                        let t = (((s - 30.0) / (len - 60.0)) * 10.0).min(9.0) as usize;
                        mid[t][0] += air;
                        mid[t][1] += 1.0;
                    }
                }
                n += 1;
                pieces += l.pieces.len();
            }
        }
        println!(
            "links {n}, pieces a link {:.1}, in air {:.1} %",
            pieces as f64 / n as f64,
            100.0 * total[0] / total[1]
        );
        println!(
            "ends (30 m each): {:.1} % in air, {:.0} % of the track",
            100.0 * ends[0] / ends[1],
            100.0 * ends[1] / total[1]
        );
        for (i, m) in mid.iter().enumerate() {
            println!("tenth {i}: {:.1} %", 100.0 * m[0] / m[1]);
        }
    }
}
