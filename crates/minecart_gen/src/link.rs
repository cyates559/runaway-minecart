//! The link solver (round W2, second look, page 2): a link of the network as real track
//! pieces, from one node's place and heading exactly onto the next one's.
//!
//! One description for every stretch (DECISIONS 2026-12-21): a link is bends, straights and
//! two grades. A bend's bank is the one formula's ([`bank_for`]): the bank that balances its
//! radius at the speed of its depth, less a pull drawn for that bend. A way out of a split
//! or into a merge begins or ends with a **lead**: flat and gentle while the two tracks
//! share their ties.
//!
//! The link leaves its node, roams through the air it finds with real bends, and comes home
//! by a bend, a straight and a bend whose two free numbers, with the grade it holds between
//! its ends, are solved so that the track ends on the far node to the centimetre.
//!
//! Bevy-free (SPEC §14); `examples/roam.rs` measures it. Nothing in the game reads it yet.

use glam::{DMat3, DVec3};

use crate::hollows::Region;
use crate::rng::Rng;
use crate::roam::{grade_at, way_home_by, STEP};
use crate::track::{
    bank_for, bend_spare, Band, Piece, Sample, SpeedModel, Turtle, TurtleState, EASE_LEN,
};

/// The dials of a link's pieces, as ridden on the curves laps at 20 m/s (DECISIONS
/// 2026-12-21, three entries).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dials {
    /// The tightest bend, metres.
    pub radius: f64,
    /// A bend's pull is drawn between these, radians.
    pub pull: (f64, f64),
    /// The most bank, and the most the wrong way, radians.
    pub bank_most: f64,
    pub adverse_most: f64,
    /// The fastest a bank rolls in, radians a second.
    pub roll: f64,
    /// A lead: its length, metres, and the pull its flat turn may have, radians.
    pub lead_len: f64,
    pub lead_pull: f64,
    /// The length of the grade at each end of a link, metres.
    pub grade_len: f64,
    /// A link holds the steepness of its depth within this, degrees either side.
    pub band: f64,
    /// Off: the link comes straight home without roaming.
    pub roam: bool,
    /// Roaming may lay a hairpin's half turn, a leg of a switchback or a lap of an oval
    /// as one move.
    pub shapes: bool,
    /// A link too steep for its band may go round once or twice more to use up height.
    pub loops: bool,
    /// The two bends of the way home may be as slight as they come (off: a bend of under
    /// 0.01 radians is left out, and a link that runs nearly straight from node to node
    /// may then find no way onto its end).
    pub fine: bool,
}

impl Default for Dials {
    fn default() -> Self {
        let deg = f64::to_radians;
        Self {
            radius: 12.0,
            pull: (0.0, deg(40.0)),
            bank_most: deg(64.0),
            adverse_most: deg(12.0),
            roll: deg(100.0),
            lead_len: 20.0,
            lead_pull: deg(30.0),
            grade_len: 10.0,
            band: 1.5,
            roam: true,
            shapes: true,
            loops: true,
            fine: false,
        }
    }
}

/// The speed a cart coasts at on the grade of a depth, m/s: where the grade's pull and the
/// speed model's losses meet on a straight.
pub fn speed_at(depth: f64) -> f64 {
    let m = SpeedModel::default();
    let g = grade_at(depth).to_radians();
    ((m.gravity * g.sin() - m.c_rr * m.gravity * g.cos()) / m.c_drag)
        .max(1.0)
        .sqrt()
}

/// One end of a link at its node.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct End {
    /// How far off the node's heading the link passes it, radians as the node's yaw is
    /// counted (a level crossing's two lines).
    pub turn: f64,
    /// The lead at this end: +1 curving left, −1 right, 0 none.
    pub lead: f64,
    /// How far above its node's place the link passes it, metres: one of the two lines of a
    /// flyover, which pass one over the other at their node and are not joined.
    pub rise: f64,
}

/// Why a link is not as it should be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Miss {
    /// No bend, straight and bend was found that ends on the node.
    NoWay,
    /// It ends on the node, but steeper than the band of its depth allows.
    Steep,
    /// It ends on the node, but gentler than the band allows.
    Gentle,
}

/// How a link came by its shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum How {
    /// A bend, a straight and a bend between its ends.
    Plain,
    /// Pieces laid first on purpose ([`Ask::first`]), then home.
    Swept,
    /// It roamed for air, then home.
    Roamed,
    /// It went round at least once to use up height.
    Looped,
    /// The lattice's long links ([`crate::lattice::Lattice::long`]), down two layers in
    /// one column: round and round on one spot,
    Spiral,
    /// out and back under itself by hairpins,
    Switchback,
    /// or once round a wide lap.
    Oval,
}

/// The box a link has to itself, seen from above (the lattice, [`crate::lattice`]): four
/// corners in order round it, the link's two nodes the first and the third. Within `zone` of
/// either node the link may be anywhere; elsewhere it keeps `margin` inside the box's edges.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pen {
    pub quad: [DVec3; 4],
    pub zone: f64,
    pub margin: f64,
}

impl Pen {
    /// No box at all: only within `zone` of either node.
    pub fn zone_only(a: DVec3, b: DVec3, zone: f64) -> Self {
        Self {
            quad: [a, a, b, b],
            zone,
            margin: f64::INFINITY,
        }
    }

    /// How far inside the box's edges `p` is seen from above, metres (negative: outside).
    pub fn inside(&self, p: DVec3) -> f64 {
        let q = &self.quad;
        let area: f64 = (0..4)
            .map(|i| {
                let (a, b) = (q[i], q[(i + 1) % 4]);
                a.x * b.z - b.x * a.z
            })
            .sum();
        let way = area.signum();
        (0..4)
            .map(|i| {
                let (a, b) = (q[i], q[(i + 1) % 4]);
                let (ex, ez) = (b.x - a.x, b.z - a.z);
                way * (ex * (p.z - a.z) - ez * (p.x - a.x)) / ex.hypot(ez).max(1e-9)
            })
            .fold(f64::INFINITY, f64::min)
    }

    /// How far `p` is from the nearer of the two nodes, seen from above.
    pub fn from_node(&self, p: DVec3) -> f64 {
        let d = |n: DVec3| (p.x - n.x).hypot(p.z - n.z);
        d(self.quad[0]).min(d(self.quad[2]))
    }

    pub fn holds(&self, p: DVec3) -> bool {
        self.from_node(p) <= self.zone || self.inside(p) >= self.margin
    }
}

/// A solved link.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub pieces: Vec<Piece>,
    pub samples: Vec<Sample>,
    /// The speed model's band along `samples`, begun at the coasting speed of the first
    /// node's depth.
    pub bands: Vec<Band>,
    pub miss: Option<Miss>,
    /// How far from the node it ends, metres (a centimetre or less unless `NoWay`).
    pub off: f64,
    /// The grade it holds between its ends, degrees down.
    pub grade: f64,
    /// The coasting speed of the far node's depth, m/s.
    pub speed_home: f64,
    /// The most pull past the bank along it at the band's fast end, degrees.
    pub pull_most: f64,
    /// Radians turned along it.
    pub turned: f64,
    pub how: How,
    /// How far above its far node's place it ends, metres ([`End::rise`]).
    pub lift: f64,
}

impl Link {
    pub fn len(&self) -> f64 {
        self.samples.last().map_or(0.0, |s| s.s - self.samples[0].s)
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// Points [`STEP`] apart along it, the last where it ends: its far node's place `home`,
    /// or over or under that at a flyover.
    pub fn points(&self, home: DVec3) -> Vec<DVec3> {
        let s0 = self.samples[0].s;
        let mut out = Vec::new();
        let mut next = 0.0;
        for smp in &self.samples {
            if smp.s - s0 >= next {
                out.push(smp.frame.pos);
                next += STEP;
            }
        }
        out.push(home + DVec3::Y * self.lift);
        out
    }

    /// The rail plane's up at every point of [`Link::points`]: the track's bank there (at
    /// its last point as at its last sample).
    pub fn ups(&self) -> Vec<DVec3> {
        let s0 = self.samples[0].s;
        let mut out = Vec::new();
        let mut next = 0.0;
        for smp in &self.samples {
            if smp.s - s0 >= next {
                out.push(smp.frame.up);
                next += STEP;
            }
        }
        out.push(self.samples[self.samples.len() - 1].frame.up);
        out
    }
}

/// The turtle's yaw for a heading as the nodes count it (their yaw `a` heads along
/// `(cos a, sin a)` in x and z).
fn turtle_yaw(node_yaw: f64) -> f64 {
    -std::f64::consts::FRAC_PI_2 - node_yaw
}

/// A bend through `angle` (the turtle's: positive left) at the tightest radius its eases
/// fit, banked by the formula for the speed `v`; `None` for next to no angle.
pub fn bend(angle: f64, v: f64, pull: f64, d: &Dials) -> Option<Piece> {
    bend_over(0.01, angle, v, pull, d)
}

/// [`bend`], with the least angle that still makes a piece given.
fn bend_over(least: f64, angle: f64, v: f64, pull: f64, d: &Dials) -> Option<Piece> {
    if angle.abs() < least {
        return None;
    }
    let make = |radius: f64| {
        let bank = bank_for(radius, v, pull, d.bank_most, d.adverse_most);
        // What is left to lean against once the bank has been kept within its ends.
        let pull = (v * v / (radius * 9.81)).atan() - bank;
        let ease = EASE_LEN.max(bank.abs() * v / d.roll);
        (radius, bank, pull, ease)
    };
    let spare = |radius: f64| {
        let (r, bank, pull, ease) = make(radius);
        bend_spare(r, angle, bank, pull, ease)
    };
    let mut radius = d.radius;
    if spare(radius) < 0.0 {
        let (mut lo, mut hi) = (radius, radius * 2.0);
        while spare(hi) < 0.0 && hi < 1e6 {
            lo = hi;
            hi *= 2.0;
        }
        for _ in 0..40 {
            let mid = 0.5 * (lo + hi);
            if spare(mid) < 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        radius = hi;
        // So slight that no radius fits its eases: no bend.
        if spare(radius) < 0.0 {
            return None;
        }
    }
    let (radius, bank, pull, ease) = make(radius);
    Some(Piece::Bend {
        radius,
        angle,
        bank,
        pull,
        ease,
        lead_len: 0.0,
        lead_radius: 0.0,
    })
}

/// A lead: flat, no tighter than a flat turn that pulls `lead_pull` at `v`.
fn lead(side: f64, v: f64, d: &Dials) -> Option<Piece> {
    if side == 0.0 {
        return None;
    }
    let radius = (v * v / (9.81 * d.lead_pull.tan())).max(d.radius);
    Some(Piece::Fork {
        side,
        radius,
        angle: (d.lead_len - EASE_LEN) / radius,
    })
}

fn grade(len: f64, delta: f64) -> Piece {
    if delta.abs() < 1e-7 {
        Piece::Straight { len }
    } else {
        Piece::Grade {
            len,
            pitch_delta: delta,
        }
    }
}

fn run(start: TurtleState, pieces: &[Piece]) -> TurtleState {
    let mut at = start;
    for p in pieces {
        at = Turtle::integrate(at, p).1;
    }
    at
}

/// How wide a bend of the tightest radius is seen from above, with its eases, metres: the
/// radius the rough way home is reckoned with.
pub(crate) fn wide(radius: f64) -> f64 {
    1.25 * radius + 4.0
}

/// What the solver knows of a link before it solves it.
pub struct Ask<'a> {
    pub from: DVec3,
    pub from_yaw: f64,
    pub from_end: End,
    pub to: DVec3,
    pub to_yaw: f64,
    pub to_end: End,
    /// The hollows round the link, to roam through.
    pub region: &'a Region,
    /// The draws of this link.
    pub rng: Rng,
    /// The box roaming must keep to, if the link has one.
    pub pen: Option<Pen>,
    /// Pieces to lay after the head, before any roaming and the way home.
    pub first: &'a [Piece],
    /// The sides the two bends of the way home turn to, if they are not free: +1 to the
    /// right, -1 to the left.
    pub sides: Option<(f64, f64)>,
    /// Whole turns the first and the last bend of the way home go round besides.
    pub laps: (f64, f64),
}

/// The rough way home of a link from the end of its head and its first pieces, before
/// anything is solved: what [`solve`] starts from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rough {
    /// Its length, metres: infinite if the sides asked have no way.
    pub len: f64,
    /// The length of its straight.
    pub straight: f64,
    /// The middles of its two turns and their radius.
    pub mids: [DVec3; 2],
    pub radius: f64,
}

pub fn rough_way(ask: &Ask, d: &Dials) -> Rough {
    let (g0, g1) = (grade_at(-ask.from.y), grade_at(-ask.to.y));
    let pm = -(0.5 * (g0 + g1)).to_radians();
    let (p0, p1) = (-g0.to_radians(), -g1.to_radians());
    let (psi0, psi1) = (
        ask.from_yaw + ask.from_end.turn,
        ask.to_yaw + ask.to_end.turn,
    );
    let mut at = TurtleState::new(ask.from, turtle_yaw(psi0), p0);
    let lead_out = lead(ask.from_end.lead, speed_at(-ask.from.y), d);
    at = run(at, &lead_out.into_iter().collect::<Vec<_>>());
    at = run(at, &[grade(d.grade_len, pm - p0)]);
    at = run(at, ask.first);
    let lead_in = lead(ask.to_end.lead, speed_at(-ask.to.y), d);
    let psi_tail = psi1 + lead_in.map_or(0.0, |p| p.profiles().yaw_rate.total());
    let mut tail = vec![grade(d.grade_len, p1 - pm)];
    tail.extend(lead_in);
    let end = run(
        TurtleState::new(DVec3::ZERO, turtle_yaw(psi_tail), pm),
        &tail,
    );
    let yaw = -std::f64::consts::FRAC_PI_2 - at.yaw;
    let (r, home) = (wide(d.radius), ask.to - end.pos);
    let w = way_home_by(at.pos, yaw, home, psi_tail, r, ask.sides);
    let (s0, s1) = (w.1, w.5);
    Rough {
        len: w.0,
        straight: w.4,
        mids: [
            at.pos + s0 * r * DVec3::new(-yaw.sin(), 0.0, yaw.cos()),
            home + s1 * r * DVec3::new(-psi_tail.sin(), 0.0, psi_tail.cos()),
        ],
        radius: r,
    }
}

/// Solve a link.
pub fn solve(ask: Ask, d: &Dials) -> Link {
    use std::f64::consts::TAU;
    let Ask {
        from,
        from_yaw,
        from_end,
        to,
        to_yaw,
        to_end,
        region,
        mut rng,
        pen,
        first,
        sides,
        laps,
    } = ask;
    // Where it passes its nodes: over or under their places at a flyover.
    let (from, to) = (from + DVec3::Y * from_end.rise, to + DVec3::Y * to_end.rise);
    let (g0, g1) = (grade_at(-from.y), grade_at(-to.y));
    let g = 0.5 * (g0 + g1);
    let (p0, p1) = (-g0.to_radians(), -g1.to_radians());
    let (v0, v1) = (speed_at(-from.y), speed_at(-to.y));
    let v = 0.5 * (v0 + v1);
    let tan = |deg: f64| deg.to_radians().tan();
    let (psi0, psi1) = (from_yaw + from_end.turn, to_yaw + to_end.turn);
    let start = TurtleState::new(from, turtle_yaw(psi0), p0);
    let lead_out = lead(from_end.lead, v0, d);
    let lead_in = lead(to_end.lead, v1, d);
    let draw = |rng: &mut Rng| rng.range(d.pull.0, d.pull.1);

    // The head: the lead out and the grade onto the link's own steepness.
    let head = |pm: f64| -> Vec<Piece> {
        let mut v = Vec::new();
        v.extend(lead_out);
        v.push(grade(d.grade_len, pm - p0));
        v
    };
    // The tail, and where it begins if it is to end on the node: its heading there as the
    // nodes count it, and how far it carries.
    let tail = |pm: f64| -> Vec<Piece> {
        let mut v = vec![grade(d.grade_len, p1 - pm)];
        v.extend(lead_in);
        v
    };
    let tail_turn: f64 = lead_in.map_or(0.0, |p| p.profiles().yaw_rate.total());
    // The turtle turns left by `tail_turn`; the nodes' yaw falls by as much.
    let psi_tail = psi1 + tail_turn;
    let tail_from = |pm: f64| {
        let end = run(
            TurtleState::new(DVec3::ZERO, turtle_yaw(psi_tail), pm),
            &tail(pm),
        );
        to - end.pos
    };

    // Roaming, at the depth's own grade: real bends and straights through the most air,
    // while some way home still loses the height left within the band.
    let pm0 = -g.to_radians();
    let r = wide(d.radius);
    let home_at = tail_from(pm0);
    let way = |p: DVec3, yaw: f64| {
        let yaw = -std::f64::consts::FRAC_PI_2 - yaw;
        way_home_by(p, yaw, home_at, psi_tail, r, sides)
    };
    let left = |p: DVec3| (p.y - home_at.y).max(0.0);
    let can_home = |p: DVec3, yaw: f64| {
        let h = left(p);
        let longest = h / tan(g - 0.7 * d.band);
        let shortest = h / tan(g + 0.7 * d.band);
        let w = way(p, yaw).0;
        let far = (home_at.x - p.x).hypot(home_at.z - p.z) >= 4.0 * r;
        // A loop of the tightest radius, with its eases, is what going round once costs.
        w <= longest && (w >= shortest || w + TAU * d.radius + 20.0 <= longest || far)
    };
    let must_home = |p: DVec3, yaw: f64| way(p, yaw).0 + 25.0 > left(p) / tan(g);
    let air = |samples: &[Sample]| -> f64 {
        samples
            .iter()
            .step_by(12)
            .map(|s| {
                let dist = region.sd(s.frame.pos).0;
                if dist < 0.0 {
                    STEP
                } else {
                    -0.02 * dist.min(60.0)
                }
            })
            .sum()
    };
    let mut roamed: Vec<Piece> = first.to_vec();
    let mut at = run(run(start, &head(pm0)), first);
    if d.roam {
        for _ in 0..40 {
            if must_home(at.pos, at.yaw) {
                break;
            }
            let pulls = [draw(&mut rng), draw(&mut rng), draw(&mut rng)];
            // The moves: a straight, a bend either way, and the shapes that turn in a
            // small space as one move each, so that a search two moves deep finds them: a
            // half turn (a hairpin), a leg of a switchback, a lap of an oval.
            let mut moves: Vec<Vec<Piece>> = vec![
                vec![Piece::Straight { len: 15.0 }],
                vec![Piece::Straight { len: 40.0 }],
            ];
            for (i, deg) in [50.0_f64, 100.0, 180.0].into_iter().enumerate() {
                for side in [1.0, -1.0] {
                    moves.extend(bend(side * deg.to_radians(), v, pulls[i], d).map(|b| vec![b]));
                }
            }
            let simple = moves.len();
            if d.shapes {
                for side in [1.0, -1.0] {
                    let half = |way: f64| bend(way * std::f64::consts::PI, v, pulls[2], d);
                    for leg in [20.0, 40.0] {
                        let leg = Piece::Straight { len: leg };
                        if let (Some(a), Some(b)) = (half(side), half(-side)) {
                            moves.push(vec![a, leg, b]);
                            moves.push(vec![a, leg, a, leg]);
                        }
                    }
                }
            }
            let go = |from: TurtleState, m: &[Piece]| -> (f64, TurtleState) {
                let (mut at, mut sum) = (from, 0.0);
                for p in m {
                    let (samples, end) = Turtle::integrate(at, p);
                    sum += air(&samples) - if p.turns() { 1.5 } else { 0.0 };
                    // A move that leaves the link's box is no move.
                    if let Some(pen) = &pen {
                        if !samples.iter().step_by(8).all(|s| pen.holds(s.frame.pos)) {
                            sum = f64::NEG_INFINITY;
                        }
                    }
                    at = end;
                }
                (sum, at)
            };
            // The best first move by the air along it and along the best move after it.
            let mut best: Option<(f64, usize, TurtleState)> = None;
            for (i, m) in moves.iter().enumerate() {
                let (mut score, end) = go(at, m);
                if !score.is_finite() || !can_home(end.pos, end.yaw) {
                    continue;
                }
                if !must_home(end.pos, end.yaw) {
                    let after = moves[..simple]
                        .iter()
                        .filter_map(|n| {
                            let (s2, e2) = go(end, n);
                            (s2.is_finite() && can_home(e2.pos, e2.yaw)).then_some(s2)
                        })
                        .fold(f64::NEG_INFINITY, f64::max);
                    if after.is_finite() {
                        score += after;
                    }
                }
                // Per metre, so that a long move is not chosen for its length alone.
                let len: f64 = m.iter().map(|p| p.len()).sum::<f64>() + 30.0;
                let score = score / len;
                if best.as_ref().is_none_or(|b| score > b.0) {
                    best = Some((score, i, end));
                }
            }
            let Some((_, i, end)) = best else {
                break;
            };
            roamed.extend(moves[i].iter().copied());
            at = end;
        }
    }

    // Home: a bend, a straight and a bend. The rough way gives the sides and a first guess;
    // the first bend's angle, the straight's length and the link's own grade are then
    // solved so that the whole chain ends on the node.
    let (rough_way, s0, arc0, _, straight0, s1, arc1) = way(at.pos, at.yaw);
    let psi_h = -std::f64::consts::FRAC_PI_2 - at.yaw;
    // The last bend turns whatever is left: psi_tail = psi_h + s0·a0 + s1·a1 + whole turns.
    let whole = ((s1 * arc1 - (psi_tail - psi_h - s0 * arc0)) / TAU).round();
    let pulls = (draw(&mut rng), draw(&mut rng));
    let chain = |x: DVec3, loops: f64| -> Vec<Piece> {
        let (a0, len, pm) = (x.x, x.y, x.z);
        let a1 = s1 * (psi_tail - psi_h - s0 * a0 + TAU * whole);
        let mut v = head(pm);
        v.extend(roamed.iter().copied());
        // The nodes' yaw rises to the right of the turtle: a turn of side +1 is a right turn.
        let least = if d.fine { 1e-6 } else { 0.01 };
        let vm = 0.5 * (v0 + v1);
        v.extend(bend_over(
            least,
            -s0 * (a0 + TAU * (loops + laps.0)),
            vm,
            pulls.0,
            d,
        ));
        v.push(Piece::Straight { len: len.max(0.01) });
        v.extend(bend_over(least, -s1 * (a1 + TAU * laps.1), vm, pulls.1, d));
        v.extend(tail(pm));
        v
    };
    let miss_of = |x: DVec3, loops: f64| run(start, &chain(x, loops)).pos - to;
    let mut found: Option<(DVec3, f64, f64, f64)> = None;
    for loops in [0.0, 1.0, 2.0] {
        let before: f64 = roamed.iter().map(|p| p.len()).sum();
        let round = laps.0 + laps.1;
        let rough = if before + round > 0.0 {
            2.0 * (d.lead_len + d.grade_len) + before + rough_way.min(1e3) + TAU * d.radius * round
        } else {
            (start.pos - to).length().max(60.0)
        } + TAU * r * loops;
        let mut x = DVec3::new(
            arc0,
            straight0,
            -((from.y - to.y) / rough.max(1.0)).clamp(0.02, 0.5).asin(),
        );
        let mut off = f64::INFINITY;
        // With the sides given there may be no way at all: nothing to solve then.
        for _ in 0..if rough_way.is_finite() { 40 } else { 0 } {
            let f = miss_of(x, loops);
            off = f.length();
            if off < 0.005 {
                break;
            }
            let h = DVec3::new(1e-4, 1e-3, 1e-5);
            let col = |k: usize| {
                let mut y = x;
                y[k] += h[k];
                (miss_of(y, loops) - f) / h[k]
            };
            let j = DMat3::from_cols(col(0), col(1), col(2));
            if j.determinant().abs() < 1e-9 {
                break;
            }
            let step = -(j.inverse() * f);
            let step = step.clamp(DVec3::new(-0.4, -25.0, -0.04), DVec3::new(0.4, 25.0, 0.04));
            x += step;
            x.z = x.z.clamp(-0.6, -0.005);
            // The straight is kept over nothing: `chain` lays a shorter one 0.01 m long
            // whatever its number, so its length would no longer move the end, the
            // determinant would be nothing and the way would be given up, though the next
            // steps find it (a long link's clear ways home came back as no way at all).
            x.y = x.y.max(0.02);
        }
        let ok = off < 0.02 && x.y >= 0.0;
        let grade = -x.z.to_degrees();
        // How far outside the band of its depth; a link that is not on its node at all
        // is worse than any that is.
        let outside = if ok {
            (grade - (g + d.band)).max((g - d.band) - grade).max(0.0)
        } else {
            1e3 + off
        };
        if found.as_ref().is_none_or(|f| outside < f.3) {
            found = Some((x, loops, if ok { off } else { off.max(1.0) }, outside));
        }
        // A link too steep for its band goes round once more; anything else is settled.
        if !(d.loops && ok && grade > g + d.band) {
            break;
        }
    }
    let (x, loops, off, _) = found.unwrap();
    let how = if loops > 0.0 {
        How::Looped
    } else if roamed.len() > first.len() {
        How::Roamed
    } else if !first.is_empty() {
        How::Swept
    } else {
        How::Plain
    };
    let pieces = chain(x, loops);
    let grade = -x.z.to_degrees();
    let miss = if off >= 0.02 {
        Some(Miss::NoWay)
    } else if grade > g + d.band + 1e-6 {
        Some(Miss::Steep)
    } else if grade < g - d.band - 1e-6 {
        Some(Miss::Gentle)
    } else {
        None
    };

    let mut samples: Vec<Sample> = Vec::new();
    let mut at = start;
    let mut turned = 0.0;
    for p in &pieces {
        let (s, end) = Turtle::integrate(at, p);
        turned += (end.yaw - at.yaw).abs();
        samples.extend(if samples.is_empty() { &s[..] } else { &s[1..] });
        at = end;
    }
    let model = SpeedModel::default();
    let bands = model.integrate(&samples, Band { lo: v0, hi: v0 }, 1.0);
    let pull_most = samples
        .iter()
        .zip(&bands)
        .map(|(s, b)| model.tilt(&s.frame, b.hi).to_degrees())
        .fold(0.0, f64::max);
    Link {
        pieces,
        samples,
        bands,
        miss,
        off: (at.pos - to).length(),
        grade,
        speed_home: v1,
        pull_most,
        turned,
        how,
        lift: to_end.rise,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hollows::{HollowParams, Hollows};

    fn ask<'a>(region: &'a Region, to: DVec3, to_yaw: f64, ends: (End, End)) -> Ask<'a> {
        Ask {
            from: DVec3::new(0.0, -600.0, 0.0),
            from_yaw: 0.3,
            from_end: ends.0,
            to,
            to_yaw,
            to_end: ends.1,
            region,
            rng: Rng::new(7, 11, 13),
            pen: None,
            first: &[],
            sides: None,
            laps: (0.0, 0.0),
        }
    }

    /// A bend takes the tightest radius its eases fit: the dial's for a wide angle, a wider
    /// one for a small angle, and the same piece asked twice.
    #[test]
    fn a_bend_is_as_tight_as_its_angle_allows() {
        let d = Dials::default();
        let wide = bend(2.0, 20.0, 0.3, &d).unwrap();
        assert_eq!(wide.radius(), Some(d.radius));
        let small = bend(-0.2, 20.0, 0.3, &d).unwrap();
        assert!(small.radius().unwrap() > 2.0 * d.radius, "{small:?}");
        assert!((small.profiles().yaw_rate.total() + 0.2).abs() < 1e-9);
        assert!(bend(0.001, 20.0, 0.3, &d).is_none());
        // Nearly the same angle, nearly the same piece: the solver leans on that.
        let near = bend(-0.2001, 20.0, 0.3, &d).unwrap();
        assert!((near.len() - small.len()).abs() < 0.05);
    }

    /// Links end on their node to the centimetre, on its heading and its grade, whatever
    /// the leads at their ends, and hold the band of their depth.
    #[test]
    fn a_link_of_real_pieces_ends_on_its_node() {
        let hollows = Hollows::new(3, HollowParams::some());
        let region = hollows.region(
            DVec3::new(-400.0, -700.0, -400.0),
            DVec3::new(400.0, -500.0, 400.0),
        );
        let d = Dials::default();
        let none = End::default();
        let left = End {
            lead: 1.0,
            ..End::default()
        };
        let right = End {
            lead: -1.0,
            ..End::default()
        };
        let cases = [
            (DVec3::new(120.0, -616.0, 60.0), 0.9, (none, none)),
            (DVec3::new(-90.0, -626.0, 80.0), 3.0, (left, right)),
            (DVec3::new(40.0, -622.0, -110.0), -1.2, (right, left)),
            (DVec3::new(150.0, -620.0, -20.0), 0.0, (left, none)),
        ];
        for (to, to_yaw, ends) in cases {
            let link = solve(ask(&region, to, to_yaw, ends), &d);
            println!(
                "to {to:?}: {:?}, off {:.3} m, {:.0} m long, grade {:.1}, arrives {:.1} to {:.1} m/s for {:.1}, most pull {:.0}, {} pieces",
                link.miss,
                link.off,
                link.len(),
                link.grade,
                link.bands.last().unwrap().lo,
                link.bands.last().unwrap().hi,
                link.speed_home,
                link.pull_most,
                link.pieces.len()
            );
            assert_eq!(link.miss, None);
            assert!(link.off < 0.02);
            let last = link.samples.last().unwrap().frame;
            let want = DVec3::new(to_yaw.cos(), 0.0, to_yaw.sin());
            let flat = DVec3::new(last.tangent.x, 0.0, last.tangent.z).normalize();
            assert!(flat.dot(want) > 0.99999, "heading {flat:?} for {want:?}");
            let pitch = -last.tangent.y.asin().to_degrees();
            assert!((pitch - grade_at(-to.y)).abs() < 1e-6, "pitch {pitch}");
            assert!(link
                .samples
                .windows(2)
                .all(|w| w[1].frame.pos.y < w[0].frame.pos.y));
            assert!(link.pull_most < 50.0);
            assert_eq!(link, solve(ask(&region, to, to_yaw, ends), &d));
        }
    }
}
