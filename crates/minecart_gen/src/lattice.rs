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
//! Bevy-free (SPEC §14). `examples/roam.rs` and `examples/grown.rs` draw and measure it
//! with `--tune lattice=1` (in `grown` its dials are `quad len lsecond swing swingscale
//! swingdeep jitter warp warpscale heave nudge seek lradius lzone margin sweep lroam`);
//! nothing in the game reads it. What it was found to do: `notes/rounds/W2-lattice.md`.

use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use glam::DVec3;

use crate::hollows::Kind;
use crate::link::{self, Dials, Link, Miss, Pen};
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

/// The four ways down from a node (and up), as steps in x and z: their headings are 45,
/// 135, 225 and 315 degrees as the nodes count yaw.
const DIRS: [(i64, i64); 4] = [(1, 1), (-1, 1), (-1, -1), (1, -1)];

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
        let pad = q.heave + q.nudge_y + 1.0;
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
        let mut kept = order[..2]
            .iter()
            .copied()
            .filter(|&i| top || self.off(Self::above(c, i), (i + 2) % 4) >= FRAC_PI_2);
        let first = kept.next().unwrap_or(order[0]);
        (first, kept.next())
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

    pub fn ins(&self, c: Cell) -> Vec<Cell> {
        self.ins_how(c).0
    }

    /// The nodes `c` sends a line to.
    pub fn outs(&self, c: Cell) -> Vec<Cell> {
        (0..4)
            .map(|i| Self::under(c, i))
            .filter(|m| self.ins(*m).contains(&c))
            .collect()
    }

    /// Where a node stands, and whether in a hollow: its bent grid point, nudged by its own
    /// draw; with `seek`, the best spot of hollow among that many draws.
    pub fn place(&self, c: Cell) -> (DVec3, bool) {
        let q = &self.q;
        let base = self.bent(self.grid(c));
        let reach = DVec3::splat(q.nudge + q.nudge_y + 2.0);
        let region = self.roam.hollows.region(base - reach, base + reach);
        let mut rng = Rng::new(self.roam.seed, cell_key(c), P_NUDGE);
        let mut best: Option<(f64, DVec3, bool)> = None;
        for _ in 0..q.seek.max(1) {
            let (r, a) = (q.nudge * rng.unit().sqrt(), rng.range(0.0, TAU));
            let p = base + DVec3::new(r * a.cos(), rng.range(-q.nudge_y, q.nudge_y), r * a.sin());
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
        let (_, p, air) = best.unwrap();
        (p, air)
    }

    /// A node's lines in and out in the order the web keeps them, and its heading: midway
    /// between the leftmost and the rightmost of its lines' directions, so that the line
    /// that turns most at the node turns as little as may be.
    /// Lines are in order of their direction from left to right; at a level crossing the
    /// heading is midway between the two lines, each of which runs straight over
    /// (the first in to the first out).
    pub fn lines(&self, c: Cell, place: &dyn Fn(Cell) -> DVec3) -> (Vec<Cell>, Vec<Cell>, f64) {
        let p = place(c);
        let flat = |d: DVec3| DVec3::new(d.x, 0.0, d.z).normalize_or_zero();
        let mut ins: Vec<(DVec3, Cell)> = self
            .ins(c)
            .into_iter()
            .map(|u| (flat(p - place(u)), u))
            .collect();
        let mut outs: Vec<(DVec3, Cell)> = self
            .outs(c)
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
        if ins.len() == 2 && outs.len() == 2 && crate::roam::crosses(c) {
            let through = flat(ins[0].0 + outs[0].0) + flat(ins[1].0 + outs[1].0);
            if through.length() > 0.2 {
                yaw = through.z.atan2(through.x);
            }
        }
        (
            ins.into_iter().map(|x| x.1).collect(),
            outs.into_iter().map(|x| x.1).collect(),
            yaw,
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
        let pad = q.warp + q.nudge + 1.0;
        let ix = |v: f64| (v / q.quad).floor() as i64;
        let (x0, x1) = (ix(lo.x - pad) - 1, ix(hi.x + pad) + 2);
        let (z0, z1) = (ix(lo.z - pad) - 1, ix(hi.z + pad) + 2);
        let pad_y = q.heave + q.nudge_y + 1.0;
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
    /// beside them.
    pub fn pen(&self, web: &Web, a: Cell, b: Cell) -> Pen {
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
        (a, b): (Cell, Cell),
        radius: f64,
        (roaming, loops): (bool, bool),
        first: &[Piece],
    ) -> (Link, bool) {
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
        let l = link::solve(
            link::Ask {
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
            },
            &dials,
        );
        let kept = l.samples.iter().step_by(8).all(|s| pen.holds(s.frame.pos));
        (l, kept)
    }

    /// The link from `a` to `b` as real pieces, in its box: a bend, a straight and a bend
    /// with the widest bends that fit; bowed out to one side where it is too short for its
    /// fall (or by its own draw, with `sweep`); round a loop only if nothing else holds the
    /// slope band. With `roam` it first tries roaming for air inside its box.
    pub fn link(roam: &Roam, web: &Web, a: Cell, b: Cell) -> Link {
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
            for deg in [20.0_f64, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0] {
                for r in &radii {
                    let both = [1.0, -1.0].map(|s| bow(*r, s * deg.to_radians()));
                    let best = both
                        .into_iter()
                        .flatten()
                        .min_by(|x, y| x.turned.total_cmp(&y.turned));
                    if let Some(l) = best {
                        return l;
                    }
                }
            }
            // Round a loop, as the cell network's links do.
            for r in radii.iter().rev() {
                let (l, _) = Self::attempt(roam, web, (a, b), *r, (false, true), &[]);
                if l.miss.is_none() {
                    return l;
                }
            }
        }
        spare.unwrap().0
    }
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
        let r = roam(6);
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
                if seen % 7 == 0 {
                    assert_eq!(r.node(*c), Some(*n));
                }
            }
        }
        assert!(seen > 60, "only {seen} nodes inside");
    }

    /// Every node has a line out, and a line in unless it is in the top layer; none has
    /// more than two either way; every link goes down one layer across one quadrant; no
    /// line turns back under the line it came by; no line had to be sent outside its
    /// sender's two choices.
    #[test]
    fn every_node_has_one_or_two_lines_each_way() {
        for seed in [1, 2, 3] {
            let r = roam(seed);
            // No hollows are asked: the links hang on the lattice alone.
            let lat = Lattice::new(&r, 0, 60);
            let (mut nodes, mut two_out, mut two_in, mut made) = (0, 0, 0, 0);
            for k in [0, 1, 2, 20, 21, 40, 41] {
                for x in -60..60 {
                    for z in -60..60 {
                        let c = [x, -k, z];
                        if !Lattice::valid(c) {
                            continue;
                        }
                        nodes += 1;
                        let (ins, how) = lat.ins_how(c);
                        let outs = lat.outs(c);
                        assert!((1..=2).contains(&outs.len()), "{c:?} sends {outs:?}");
                        assert!(ins.len() <= 2, "{c:?} takes {ins:?}");
                        assert_eq!(ins.is_empty(), k == 0, "{c:?} takes {ins:?}");
                        assert!(how < 2, "{c:?} was sent a line outside the two choices");
                        made += (how == 1) as usize;
                        two_out += (outs.len() == 2) as usize;
                        two_in += (ins.len() == 2) as usize;
                        for m in &outs {
                            assert_eq!(m[1], c[1] - 1);
                            assert_eq!(((m[0] - c[0]).abs(), (m[2] - c[2]).abs()), (1, 1));
                            // Not back under a line in.
                            let back = [m[0], c[1] + 1, m[2]];
                            assert!(!ins.contains(&back), "{c:?} turns back to {m:?}");
                        }
                    }
                }
            }
            assert!(nodes > 20_000);
            println!(
                "seed {seed}: {nodes} nodes, two out {:.1} %, two in {:.1} %, sent a second line whatever its chance {:.2} %",
                100.0 * two_out as f64 / nodes as f64,
                100.0 * two_in as f64 / nodes as f64,
                100.0 * made as f64 / nodes as f64
            );
        }
    }

    /// Every link's track ends on its node within its slope band and stays in its box, and
    /// no two tracks that share no node come within 20 m of each other.
    #[test]
    fn tracks_stay_in_their_boxes_and_clear_of_each_other() {
        let r = roam(4);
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
        for ((a, b), l) in pairs.iter().zip(&links) {
            assert_eq!(l.miss, None, "{a:?} to {b:?}");
            assert!(l.off < 0.02);
            plain += (l.how == How::Plain) as usize;
            let pen = Lattice::new(&r, -a[1], -a[1] + 1).pen(&web, *a, *b);
            let (top, bottom) = (web.nodes[a].p.y, web.nodes[b].p.y);
            for s in l.samples.iter().step_by(4) {
                let p = s.frame.pos;
                // Half a metre of grace: the link checks itself at every other of these.
                let grace = Pen {
                    margin: pen.margin - 0.5,
                    ..pen
                };
                assert!(grace.holds(p), "{a:?} to {b:?} leaves its box at {p:?}");
                assert!(
                    p.y <= top + 0.05 && p.y >= bottom - 0.05,
                    "{a:?} to {b:?}: {} outside {top} to {bottom}",
                    p.y
                );
                if pen.inside(p) < 0.0 {
                    out = out.max(-pen.inside(p));
                }
            }
        }
        assert!(plain * 10 >= pairs.len() * 9, "{plain} plain links");
        println!(
            "{} links, {plain} plain; the furthest outside its box near a node: {out:.1} m",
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

    /// What the links of a sample are like.
    #[test]
    #[ignore]
    fn probe_links() {
        let r = roam(4);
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
        for ((a, b), l) in pairs.iter().zip(&links) {
            let (na, nb) = (&web.nodes[a], &web.nodes[b]);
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
}
