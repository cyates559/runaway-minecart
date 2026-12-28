//! The net (round `mine-4`): every line of some places, joined at their switches and at the
//! doors they share, and what a cart may ride of it from where it is.
//!
//! Two things are kept apart. **A line** of a place is the real track: it is there once,
//! whichever way anybody comes to it, and what is drawn, dug and held goes by it alone
//! ([`Rail`], metres along it). **A way** ([`Ways`]) is what the cart rides: segments of the
//! game's [`Track`] that lie on the lines and are only ridden ([`Show::Ridden`]). It is laid
//! two choices ahead and let go behind. Two ways that lead onto the same track hold the same
//! metres of it twice, each counted as it was come by; a way that is not taken is dropped, and
//! the track it lay on stays as it is.

use std::collections::{BTreeMap, HashMap};

use glam::DVec3;

use super::in_way::What;
use super::lines::{Dug, End, Line};
use super::places::{Door, Id};
use super::ride::Standing;
use super::rock::Rock;
use crate::maths::turn;
use crate::rng::child_id;
use crate::track::{
    Band, Branch, BranchKind, Cut, Hazard, HazardKind, Node, NodeId, NodeKind, Piece, Route,
    Segment, SegmentId, SegmentInfo, Show, Side, SpeedModel, Stop, Switch, SwitchKind, Track,
    Turtle, TurtleState, CART_LENGTH,
};

/// A line of a place: the place, and the line's number there.
pub type Rail = (Id, usize);

/// Choices worked out ahead of the cart.
pub const CHOICES: usize = 2;
/// Metres worked out ahead at the least, however near the choices are to each other (as much
/// as the game has always had ahead), and at the most, where there are none.
pub const AHEAD: (f64, f64) = (250.0, 700.0);
/// Metres nearer than this are the same spot of a line.
const SAME: f64 = 1e-6;
/// A line that leaves or joins another so near a joint between two of its pieces does so at the
/// joint: lines are laid to a fraction of a millimetre, and a switch meant for the end of a bend
/// would else lie in it.
const JOINT_NEAR: f64 = 0.001;
/// What the names of a segment's followers are worked out with: the next one, the switch at its
/// end, the joint at its start. (The ways out of a switch have [`Route::child_index`], 1 to 3.)
const NEXT: u64 = 0;
const SWITCH: u64 = 4;
const JOINT: u64 = 5;
/// From where a closed lane can be seen: the points right before it.
const STOP_SEEN: f64 = crate::yard::lanes::STOPS_AT;

/// A switch of a line: where the ways out of it begin.
#[derive(Clone, Debug, PartialEq)]
pub struct Split {
    /// Metres along the line.
    pub at: f64,
    /// The lines that leave there, one to a side at the most. The line itself goes straight on.
    pub ways: Vec<(Side, usize)>,
}

/// Where a line leads at its end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Onward {
    /// Onto another line of its place, at a metre of it.
    On(usize, f64),
    /// Through a door.
    Door(Door),
    /// Nowhere: a drift that is only looked into.
    Open,
}

/// A line as the net has it.
#[derive(Clone, Debug)]
pub struct Host {
    /// Its pieces, each with the pose it begins at; `s` is the metre along the line.
    pieces: Vec<(TurtleState, Piece)>,
    pub len: f64,
    pub splits: Vec<Split>,
    /// Where others run into it: the metre, the line, and the side it comes from.
    pub joins: Vec<(f64, usize, Side)>,
    /// Where it is closed (a lane's buffer stops).
    pub stops: Vec<f64>,
    /// What the cart meets on it, stops too, in metres of the line, each with the metre by which
    /// it belongs to a stretch.
    pub meets: Vec<(f64, Hazard)>,
    pub onward: Onward,
    /// Whether it is a change from one lane to the next.
    pub change: bool,
}

impl Host {
    /// What the cart meets: this, and a buffer stop where a lane is closed by nothing else.
    fn lies(&mut self, in_way: impl Iterator<Item = What>) {
        let mut all: Vec<What> = in_way.collect();
        for &s in &self.stops {
            let shut = |w: &What| matches!(w, What::Closed(_)) && w.at() == s;
            if !all.iter().any(shut) {
                all.push(What::Closed(Stop::at(s, 0.0)));
            }
        }
        let of = |w: &What| {
            let at = w.at();
            w.hazards().into_iter().map(move |h| (at, h))
        };
        self.meets = all.iter().flat_map(of).collect();
        self.meets.sort_by(|a, b| a.1.s0.total_cmp(&b.1.s0));
    }

    /// The same between two of its metres, for a cart that counts the first as `s` and comes
    /// there at `v` at the most.
    fn met(&self, (a, b): (f64, f64), s: f64, v: f64) -> impl Iterator<Item = Hazard> + '_ {
        (self.meets.iter())
            .filter(move |(at, h)| match h.kind {
                HazardKind::Block { .. } => *at >= a && *at < b,
                // (What is long may lie on several pieces: each has to know of it.)
                _ => h.s1 + 0.5 * CART_LENGTH > a && h.s0 - 0.5 * CART_LENGTH < b,
            })
            .map(move |x| {
                let h = x.1.moved(s - a);
                Hazard {
                    see_from_s: h.s0 - STOP_SEEN,
                    t_react: STOP_SEEN / v.max(1.0),
                    v_hi: v,
                    ..h
                }
            })
    }

    /// The pose at a metre of it that lies on a straight or between two pieces.
    pub(super) fn pose(&self, at: f64) -> Option<TurtleState> {
        let k = self.piece_at(at);
        let (start, piece) = self.pieces.get(k)?;
        let on = at - start.s;
        if on < SAME {
            return Some(*start);
        }
        if (on - piece.len()).abs() < SAME {
            return Some(Turtle::end(*start, piece));
        }
        matches!(piece, Piece::Straight { .. })
            .then(|| Turtle::end(*start, &Piece::Straight { len: on }))
    }
    /// The metre itself, or that of the joint it is as good as on ([`JOINT_NEAR`]).
    fn snapped(&self, at: f64) -> f64 {
        // (Not the line's own beginning or end: a switch there would be another thing.)
        let joints = self.pieces.iter().skip(1).map(|p| p.0.s);
        let near = joints.min_by(|a, b| (a - at).abs().total_cmp(&(b - at).abs()));
        near.filter(|s| (s - at).abs() < JOINT_NEAR).unwrap_or(at)
    }
    /// The piece a metre lies on; at a joint, the one that begins there.
    fn piece_at(&self, at: f64) -> usize {
        let after = self.pieces.partition_point(|p| p.0.s <= at + SAME);
        after.saturating_sub(1)
    }
    /// How far it has run without a bend when it comes to a metre: what a rider has to let go of
    /// the lean the last bend asked for, before a lean counts as a choice.
    pub fn straight_before(&self, at: f64) -> f64 {
        let bends = self.pieces.iter().filter(|(_, p)| p.turns());
        let ends = bends.map(|(s, p)| s.s + p.len());
        at - ends.filter(|e| *e <= at + SAME).fold(0.0, f64::max)
    }
    fn next_split(&self, at: f64) -> Option<&Split> {
        self.splits.get(self.first_after(at))
    }
    /// The number of its first switch past a metre.
    pub fn first_after(&self, at: f64) -> usize {
        self.splits.partition_point(|x| x.at <= at + SAME)
    }
}

/// To which side of `from` a line goes that begins there with `pieces`.
fn side_of(from: TurtleState, pieces: &[Piece]) -> Option<Side> {
    let (here, right) = {
        let f = Turtle::integrate(from, &Piece::Straight { len: 1.0 }).0[0].frame;
        (f.pos, f.right)
    };
    let mut at = from;
    pieces.iter().find_map(|p| {
        at = Turtle::end(at, p);
        let x = (at.pos - here).dot(right);
        (x.abs() > 0.3).then_some(if x > 0.0 { Side::Right } else { Side::Left })
    })
}

/// From which side a line comes that ends at `to` with `pieces`.
fn side_from(to: TurtleState, start: TurtleState, pieces: &[Piece]) -> Option<Side> {
    let f = Turtle::integrate(to, &Piece::Straight { len: 1.0 }).0[0].frame;
    let mut begins = vec![start];
    for p in pieces {
        begins.push(Turtle::end(begins[begins.len() - 1], p));
    }
    begins.iter().rev().find_map(|b| {
        let x = (b.pos - f.pos).dot(f.right);
        (x.abs() > 0.3).then_some(if x > 0.0 { Side::Right } else { Side::Left })
    })
}

/// How the places stand for the cart: turned about the upright and moved. They lie as they are
/// but on a ride that comes round again ([`Net::round`]), where they stand anew each time.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stand {
    /// How many times the ride has come round.
    pub round: u64,
    yaw: f64,
    shift: DVec3,
}

impl Stand {
    /// How they have to stand for `here`, a pose of a line, to come to lie at `there`.
    pub fn onto(here: &TurtleState, there: &TurtleState, round: u64) -> Self {
        let yaw = there.yaw - here.yaw;
        Self {
            round,
            yaw,
            shift: there.pos - turn(DVec3::Y, yaw) * here.pos,
        }
    }
    fn out(&self, at: TurtleState) -> TurtleState {
        TurtleState {
            pos: self.shift + turn(DVec3::Y, self.yaw) * at.pos,
            yaw: self.yaw + at.yaw,
            ..at
        }
    }
    pub fn standing(&self) -> Standing {
        Standing {
            leg: self.round,
            turn: turn(DVec3::Y, self.yaw),
            shift: self.shift,
        }
    }
}

/// The lines of all the places that are known, joined.
#[derive(Clone, Debug, Default)]
pub struct Net {
    places: BTreeMap<Id, Vec<Host>>,
    /// The line that begins in a door, by the two places it joins, upper and lower.
    begins: BTreeMap<(Id, Id), Rail>,
    /// Drifts at whose end a ride goes on at a metre of another line, the places turned and
    /// moved so that it fits.
    rounds: BTreeMap<Rail, (Rail, f64)>,
}

impl Net {
    /// The net of some places.
    pub fn of<'a>(places: impl IntoIterator<Item = &'a Dug>) -> Result<Self, String> {
        let mut net = Self::default();
        for p in places {
            net.add(p)?;
        }
        Ok(net)
    }

    /// Takes a place in. An error says what of its lines no cart could ride; the net is then as
    /// it was.
    pub fn add(&mut self, dug: &Dug) -> Result<(), String> {
        let mut hosts: Vec<Host> = dug.lines.iter().map(|l| Self::host(dug, l)).collect();
        for &(n, s) in &dug.stops {
            hosts[n].stops.push(s);
        }
        for (n, l) in dug.lines.iter().enumerate() {
            let wrong = |what: &str| format!("line {n} of {:?}: {what}", dug.id);
            if let End::On(m, s) = l.from {
                let host = hosts.get_mut(m).ok_or(wrong("leaves no line"))?;
                let s = host.snapped(s);
                if s > host.len - SAME {
                    // It goes on from the other one's end.
                    host.onward = Onward::On(n, 0.0);
                } else {
                    let at = host.pose(s).ok_or(wrong("leaves another in a bend"))?;
                    let side = side_of(at, &l.pieces).ok_or(wrong("never leaves the other"))?;
                    match host.splits.iter_mut().find(|x| (x.at - s).abs() < SAME) {
                        Some(x) if x.ways.iter().any(|w| w.0 == side) => {
                            return Err(wrong("leaves where another leaves to that side"));
                        }
                        Some(x) => x.ways.push((side, n)),
                        None => host.splits.push(Split {
                            at: s,
                            ways: vec![(side, n)],
                        }),
                    }
                }
            }
            if let End::On(m, s) = l.to {
                let host = hosts.get_mut(m).ok_or(wrong("joins no line"))?;
                let (laid, s) = (s, host.snapped(s));
                let at = host.pose(s).ok_or(wrong("joins another in a bend"))?;
                if let Some(side) = side_from(at, l.start, &l.pieces) {
                    host.joins.push((s, n, side));
                }
                if hosts[n].onward == Onward::On(m, laid) {
                    hosts[n].onward = Onward::On(m, s);
                }
            }
        }
        for h in &mut hosts {
            h.splits.sort_by(|a, b| a.at.total_cmp(&b.at));
            h.joins.sort_by(|a, b| a.0.total_cmp(&b.0));
            h.stops.sort_by(f64::total_cmp);
        }
        for (n, h) in hosts.iter_mut().enumerate() {
            let own = dug.in_way.iter().filter(|x| x.0 == n);
            h.lies(own.map(|x| x.1));
        }
        for (n, l) in dug.lines.iter().enumerate() {
            if let End::Door(d) = l.from {
                let d = &dug.doors[d];
                self.begins.insert((d.upper, d.lower), (dug.id, n));
            }
        }
        self.places.insert(dug.id, hosts);
        Ok(())
    }

    /// Lets a ride go on from the end of a drift that leads nowhere at metre `at` of another
    /// line. Both must have the same slope there.
    pub fn round(&mut self, end: Rail, to: Rail, at: f64) {
        self.rounds.insert(end, (to, at));
    }
    pub fn comes_round(&self, end: Rail) -> Option<(Rail, f64)> {
        self.rounds.get(&end).copied()
    }

    /// The rock of a place is dug: only what is fair in it lies in the way there
    /// ([`super::in_way::fair`]). What is laid for a cart already is told by [`Ways::again`].
    pub fn dug(&mut self, id: Id, rock: &Rock) {
        for (h, way) in (self.places.get_mut(&id).into_iter().flatten()).zip(&rock.ways) {
            h.lies(way.in_way.iter().copied());
        }
    }

    /// Lets a place go.
    pub fn forget(&mut self, id: Id) {
        self.rounds.retain(|end, to| end.0 != id && to.0 .0 != id);
        self.places.remove(&id);
        self.begins.retain(|_, rail| rail.0 != id);
    }

    fn host(dug: &Dug, l: &Line) -> Host {
        let mut at = TurtleState { s: 0.0, ..l.start };
        let mut pieces = Vec::with_capacity(l.pieces.len());
        for p in &l.pieces {
            pieces.push((at, *p));
            at = Turtle::end(at, p);
        }
        Host {
            pieces,
            len: at.s,
            splits: Vec::new(),
            joins: Vec::new(),
            stops: Vec::new(),
            meets: Vec::new(),
            onward: match l.to {
                End::Door(d) => Onward::Door(dug.doors[d]),
                End::On(m, s) => Onward::On(m, s),
                End::Lane(_) | End::Nowhere => Onward::Open,
            },
            change: l.change,
        }
    }

    pub fn knows(&self, id: Id) -> bool {
        self.places.contains_key(&id)
    }
    pub fn line(&self, rail: Rail) -> Option<&Host> {
        self.places.get(&rail.0)?.get(rail.1)
    }
    /// Every line, place by place.
    pub fn lines(&self) -> impl Iterator<Item = (Rail, &Host)> {
        (self.places.iter())
            .flat_map(|(id, hosts)| hosts.iter().enumerate().map(|(n, h)| ((*id, n), h)))
    }
    /// The line that begins in a door.
    pub fn behind(&self, door: &Door) -> Option<Rail> {
        self.begins.get(&(door.upper, door.lower)).copied()
    }
    /// The line that goes on where one ends, and the metre of it.
    pub fn onward(&self, rail: Rail) -> Option<(Rail, f64)> {
        match self.line(rail)?.onward {
            Onward::On(m, s) => Some(((rail.0, m), s)),
            Onward::Door(d) => Some((self.behind(&d)?, 0.0)),
            Onward::Open => self.comes_round(rail),
        }
    }

    /// The lines at whose beginning nobody known comes: where a ride can begin.
    pub fn starts(&self) -> Vec<Rail> {
        let mut led: Vec<Rail> = Vec::new();
        for (rail, host) in self.lines() {
            // (Who runs into a line half way does not come to its beginning.)
            led.extend(self.onward(rail).filter(|x| x.1 < SAME).map(|x| x.0));
            led.extend((host.splits.iter()).flat_map(|x| x.ways.iter().map(|w| (rail.0, w.1))));
        }
        let all = self.lines().map(|x| x.0);
        all.filter(|r| !led.contains(r)).collect()
    }

    /// Whether whoever is at a metre of a line can still get out of the known places, or is
    /// already bound for a closed lane's stops.
    pub fn leads_out(&self, rail: Rail, at: f64) -> bool {
        self.leads(rail, at, &mut BTreeMap::new())
    }

    fn leads(&self, rail: Rail, at: f64, known: &mut BTreeMap<(Rail, u64), bool>) -> bool {
        let Some(host) = self.line(rail) else {
            return false;
        };
        let spot = (rail, (at.max(0.0) * 1000.0).round() as u64);
        if let Some(&k) = known.get(&spot) {
            return k;
        }
        let split = host.next_split(at);
        let to = split.map_or(host.len, |x| x.at);
        let out = if host.stops.iter().any(|&s| s >= at && s < to) {
            false
        } else if let Some(x) = split {
            let mut aside = x.ways.iter().map(|w| (rail.0, w.1));
            self.leads(rail, x.at, known) || aside.any(|r| self.leads(r, 0.0, known))
        } else if self.rounds.contains_key(&rail) {
            true
        } else {
            match self.onward(rail) {
                Some((next, s)) => self.leads(next, s, known),
                None => matches!(host.onward, Onward::Door(_)),
            }
        };
        known.insert(spot, out);
        out
    }

    /// The doors a cart at a metre of a line can come to before any other, whose far side is
    /// not known, and how many metres off each is by the shortest way: what is to be dug next,
    /// the nearest first.
    pub fn unknown(&self, rail: Rail, at: f64, within: f64) -> Vec<(f64, Door)> {
        let mut out: Vec<(f64, Door)> = Vec::new();
        // The least metres to each line, and the metre of it that is come to.
        let mut best: BTreeMap<(Rail, u64), f64> = BTreeMap::new();
        let mut open = vec![(0.0, rail, at)];
        while let Some((far, rail, at)) = open.pop() {
            let spot = (rail, (at * 100.0).round() as u64);
            if far > within || best.get(&spot).is_some_and(|b| *b <= far) {
                continue;
            }
            best.insert(spot, far);
            let Some(host) = self.line(rail) else {
                continue;
            };
            for x in host.splits.iter().filter(|x| x.at > at + SAME) {
                let there = far + x.at - at;
                open.extend(x.ways.iter().map(|w| (there, (rail.0, w.1), 0.0)));
            }
            let end = far + host.len - at;
            match (self.onward(rail), host.onward) {
                (Some((next, s)), _) => open.push((end, next, s)),
                (None, Onward::Door(d)) if end <= within => {
                    match out.iter_mut().find(|x| x.1 == d) {
                        Some(x) => x.0 = x.0.min(end),
                        None => out.push((end, d)),
                    }
                }
                _ => {}
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }
}

/// Where a segment of the cart's track lies on the real one.
#[derive(Clone, Copy, Debug, PartialEq)]
struct On {
    rail: Rail,
    /// The metre of the line at the segment's start.
    at: f64,
    /// How the places stand for it.
    stand: Stand,
}

/// An end of what is laid ahead.
#[derive(Clone, Debug)]
struct Tip {
    /// The last segment, if there is one.
    seg: Option<SegmentId>,
    on: On,
    /// Metres as the cart counts them, and its speeds there.
    s: f64,
    band: Band,
    /// Pieces since the start.
    index: u64,
    /// The switches between the cart and here that are still open.
    open: Vec<NodeId>,
}

/// What the cart may ride: laid ahead of it on the lines of a [`Net`], two choices at a time.
#[derive(Clone, Debug)]
pub struct Ways {
    tips: Vec<Tip>,
    on: HashMap<SegmentId, On>,
    model: SpeedModel,
}

/// What came of a choice.
#[derive(Clone, Debug)]
pub struct Chosen {
    pub route: Route,
    /// Whether the lean decided it.
    pub by_lean: bool,
    pub cut: Cut,
}

impl Ways {
    /// The ways of a cart that stands at metre `at` of a line, which it counts as `s`, at `v`
    /// metres a second. What is laid begins with a piece of the line, up to `behind` metres
    /// before that. `None` where there is no such line.
    pub fn new(net: &Net, rail: Rail, at: f64, s: f64, v: f64, behind: f64) -> Option<Self> {
        let host = net.line(rail)?;
        let from = host.pieces[host.piece_at((at - behind).max(0.0))].0.s;
        let tip = Tip {
            seg: None,
            on: On {
                rail,
                at: from,
                stand: Stand::default(),
            },
            s: s - (at - from),
            band: Band { lo: v, hi: v },
            index: 0,
            open: Vec::new(),
        };
        Some(Self {
            tips: vec![tip],
            on: HashMap::new(),
            model: SpeedModel::default(),
        })
    }

    /// The same ways with the places standing so for them. Before anything is laid.
    pub fn standing(mut self, stand: Stand) -> Self {
        self.tips.iter_mut().for_each(|t| t.on.stand = stand);
        self
    }

    /// Lays on ahead of a cart at `s`, up to [`CHOICES`] switches and [`AHEAD`] metres on
    /// every way. Returns the segments added.
    pub fn maintain(&mut self, net: &Net, track: &mut Track, s: f64) -> Vec<SegmentId> {
        let mut added = Vec::new();
        let mut k = 0;
        while k < self.tips.len() {
            let tip = &self.tips[k];
            let far = if tip.open.len() < CHOICES {
                AHEAD.1
            } else {
                AHEAD.0
            };
            if tip.s >= s + far || !self.extend(k, net, track, s, &mut added) {
                k += 1;
            }
        }
        added
    }

    /// Lays one tip on by a piece, or opens the switch it has come to. `false` where the known
    /// track ends.
    fn extend(
        &mut self,
        k: usize,
        net: &Net,
        track: &mut Track,
        cart: f64,
        added: &mut Vec<SegmentId>,
    ) -> bool {
        // At the end of a line, on to the next one.
        loop {
            let on = self.tips[k].on;
            let Some(host) = net.line(on.rail) else {
                return false;
            };
            if on.at < host.len - SAME {
                break;
            }
            let Some((rail, at)) = net.onward(on.rail) else {
                return false;
            };
            let mut stand = on.stand;
            if net.comes_round(on.rail).is_some() {
                let to = net.line(rail).and_then(|h| h.pose(at));
                let (Some(end), Some(to)) = (host.pose(host.len), to) else {
                    return false;
                };
                stand = Stand::onto(&to, &stand.out(end), stand.round + 1);
            }
            self.tips[k].on = On { rail, at, stand };
        }
        let on = self.tips[k].on;
        let host = net.line(on.rail).expect("the line it is on");
        // (A switch behind the cart, laid only to be seen, is no choice any more. Nor is one at
        // the very start of what is laid.)
        let here = |x: &&Split| (x.at - on.at).abs() < SAME;
        let split = host.splits.iter().find(here);
        match (split, self.tips[k].seg) {
            (Some(split), Some(trunk)) if self.tips[k].s > cart + SAME => {
                self.open(k, net, trunk, split, track, added);
            }
            _ => {
                let id = match self.tips[k].seg {
                    Some(last) => SegmentId(child_id(last.0, NEXT)),
                    // The first of all: by where it is, not by when.
                    None => SegmentId(child_id(
                        child_id(on.rail.0 .0 as u64, on.rail.0 .1 as u64),
                        child_id(on.rail.0 .2 as u64, on.rail.1 as u64),
                    )),
                };
                let seg = self.piece(k, net, id, None);
                added.push(seg.id);
                track.push(seg);
            }
        }
        true
    }

    /// Opens a switch at the end of a tip: a first segment on every way out of it.
    fn open(
        &mut self,
        k: usize,
        net: &Net,
        trunk: SegmentId,
        split: &Split,
        track: &mut Track,
        added: &mut Vec<SegmentId>,
    ) {
        let node = NodeId(child_id(trunk.0, SWITCH));
        let mut tip = self.tips[k].clone();
        tip.open.push(node);
        let mut ways = vec![(Route::Straight, tip.on)];
        ways.extend(split.ways.iter().map(|&(side, line)| {
            let rail = (tip.on.rail.0, line);
            let stand = tip.on.stand;
            (
                Route::of(side),
                On {
                    rail,
                    at: 0.0,
                    stand,
                },
            )
        }));
        let id = |r: Route| SegmentId(child_id(trunk.0, r.child_index()));
        let mut branches = [None; 3];
        for (n, &(route, on)) in ways.iter().enumerate() {
            let own = if n == 0 { k } else { self.tips.len() };
            let own_tip = Tip { on, ..tip.clone() };
            if n == 0 {
                self.tips[k] = own_tip;
            } else {
                self.tips.push(own_tip);
            }
            let mut siblings = [None; 2];
            let others = ways.iter().filter(|w| w.0 != route);
            for (slot, w) in siblings.iter_mut().zip(others) {
                *slot = Some(id(w.0));
            }
            let branch = Branch {
                switch: node,
                route,
                siblings,
                kind: BranchKind::Trunk,
                default: route == Route::Straight,
            };
            let seg = self.piece(own, net, id(route), Some(branch));
            added.push(seg.id);
            track.push(seg);
            let slot = Route::ALL.iter().position(|r| *r == route);
            branches[slot.expect("one of the three")] = Some(id(route));
        }
        track.add_switch(Switch {
            id: node,
            frog_s: tip.s,
            trunk,
            branches,
            kind: match split.ways[..] {
                [(side, _)] => SwitchKind::Turnout { diverging: side },
                _ => SwitchKind::ThreeWay,
            },
            default_route: Route::Straight,
        });
    }

    /// The next piece of a tip's line, up to its end or the next switch, as a segment; the tip
    /// moves on to its end.
    fn piece(&mut self, k: usize, net: &Net, id: SegmentId, branch: Option<Branch>) -> Segment {
        let tip = &mut self.tips[k];
        let host = net.line(tip.on.rail).expect("the line it is on");
        let (begin, whole) = host.pieces[host.piece_at(tip.on.at)];
        let end = begin.s + whole.len();
        let to = host.next_split(tip.on.at).map_or(end, |x| x.at.min(end));
        let cut = tip.on.at - begin.s > SAME || end - to > SAME;
        // (`Net::add` lets nothing leave or join but on a straight.)
        let piece = if cut {
            Piece::Straight {
                len: to - tip.on.at,
            }
        } else {
            whole
        };
        let from = tip.on.stand.out(host.pose(tip.on.at).unwrap_or(begin));
        let (samples, _) = Turtle::integrate(TurtleState { s: tip.s, ..from }, &piece);
        let bands = self.model.integrate(&samples, tip.band, 1.0);
        let last = bands[bands.len() - 1];
        let gap = piece.gap_span().map(|(a, b)| Hazard {
            kind: HazardKind::FullGap,
            s0: tip.s + a,
            s1: tip.s + b,
            tell_s: tip.s,
            see_from_s: tip.s - 60.0,
            t_react: 3.0,
            v_hi: tip.band.hi,
            look: 0,
        });
        let node = |id: u64, kind: NodeKind| Node {
            id: NodeId(id),
            kind,
        };
        let seg = Segment {
            id,
            piece,
            start_node: match branch {
                Some(b) => Node {
                    id: b.switch,
                    kind: NodeKind::Switch,
                },
                None => node(child_id(id.0, JOINT), NodeKind::Continue),
            },
            end_node: node(child_id(child_id(id.0, NEXT), JOINT), NodeKind::Continue),
            info: SegmentInfo {
                index: tip.index,
                friction_scale: 1.0,
                band_start: tip.band,
                band_end: last,
                ..SegmentInfo::default()
            },
            parent: tip.seg,
            branch,
            stub: false,
            show: Show::Ridden,
            sets: None,
            crossed: None,
            joins: Vec::new(),
            hazards: gap
                .into_iter()
                .chain(host.met((tip.on.at, to), tip.s, tip.band.hi))
                .collect(),
            timbered_before_cut: None,
            near_hall: false,
            samples,
        };
        self.on.insert(id, tip.on);
        tip.on.at = to;
        // (From the last sample itself: reckoned another way the next one's start may differ in
        // its last digit, and a cart right on the joint would stand on neither.)
        tip.s = seg.s_end();
        tip.band = last;
        tip.seg = Some(id);
        tip.index += 1;
        seg
    }

    /// What lies in the way of a place is another now ([`Net::dug`]): so for the segments laid on
    /// its lines too.
    pub fn again(&self, net: &Net, track: &mut Track, id: Id) {
        for (seg, on) in self.on.iter().filter(|x| x.1.rail.0 == id) {
            let (Some(host), Some(seg)) = (net.line(on.rail), track.segment_by_id_mut(*seg)) else {
                continue;
            };
            let (s, len) = (seg.s_start(), seg.len());
            seg.hazards.retain(|h| h.kind == HazardKind::FullGap);
            let met = host.met((on.at, on.at + len), s, seg.info.band_start.hi);
            seg.hazards.extend(met);
        }
    }

    /// Takes a way out of a switch, by the lean as the game counts it ([`Switch::choose`]).
    /// The other ways are dropped; the lines they lay on are not touched.
    pub fn choose(
        &mut self,
        track: &mut Track,
        switch: NodeId,
        lean: f64,
        deadzone: f64,
    ) -> Option<Chosen> {
        let (route, by_lean) = track.switch(switch)?.choose(lean, deadzone);
        let cut = self.take(track, switch, route)?;
        Some(Chosen {
            route,
            by_lean,
            cut,
        })
    }

    /// Takes the way out of a switch that is named. `None` where the switch has none there.
    pub fn take(&mut self, track: &mut Track, switch: NodeId, route: Route) -> Option<Cut> {
        track.switch(switch)?.branch(route)?;
        let cut = track.resolve(switch, route, 0.0);
        let gone = |id: &SegmentId| cut.removed.contains(id);
        self.tips.retain(|t| !t.seg.as_ref().is_some_and(gone));
        for t in &mut self.tips {
            t.open.retain(|n| *n != switch);
        }
        self.on.retain(|id, _| !gone(id));
        Some(cut)
    }

    /// Lets go what lies behind `s`. The lines stay.
    pub fn drop_before(&mut self, track: &mut Track, s: f64) -> Vec<SegmentId> {
        let gone = track.drop_before(s);
        self.on.retain(|id, _| !gone.contains(id));
        gone
    }

    /// Where on the real track the cart is at `s`: the line, and the metre along it. `None`
    /// past a switch that is still open.
    pub fn place(&self, track: &Track, s: f64) -> Option<(Rail, f64)> {
        let open = track.next_switch().map_or(f64::INFINITY, |sw| sw.frog_s);
        let seg = track.segment_at(s).filter(|_| s <= open + SAME)?;
        self.place_on(seg, s)
    }
    /// The same for a spot of a segment.
    pub fn place_on(&self, seg: &Segment, s: f64) -> Option<(Rail, f64)> {
        let on = self.on.get(&seg.id)?;
        Some((on.rail, on.at + s - seg.s_start()))
    }

    /// How the places stand for a segment.
    pub fn stand(&self, seg: &Segment) -> Option<Stand> {
        Some(self.on.get(&seg.id)?.stand)
    }

    /// Every metre of the real track that is laid for the cart, each once however many ways lead
    /// to it: the stretches of every line, in order.
    pub fn reach(&self, track: &Track) -> BTreeMap<Rail, Vec<(f64, f64)>> {
        let mut out: BTreeMap<Rail, Vec<(f64, f64)>> = BTreeMap::new();
        for seg in track.live_segments() {
            if let Some(on) = self.on.get(&seg.id) {
                let part = (on.at, on.at + seg.len());
                out.entry(on.rail).or_default().push(part);
            }
        }
        for parts in out.values_mut() {
            parts.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut one: Vec<(f64, f64)> = Vec::new();
            for &(a, b) in parts.iter() {
                match one.last_mut() {
                    Some(last) if a <= last.1 + SAME => last.1 = last.1.max(b),
                    _ => one.push((a, b)),
                }
            }
            *parts = one;
        }
        out
    }

    /// The ends of what is laid that cannot be laid on, at which of the cart's metres: each at a
    /// door whose far side is not known, or (`None`) where the track simply ends.
    pub fn held(&self, net: &Net) -> Vec<(f64, Option<Door>)> {
        let held = self.tips.iter().filter_map(|t| {
            let host = net.line(t.on.rail)?;
            let done = t.on.at >= host.len - SAME && net.onward(t.on.rail).is_none();
            done.then_some(match host.onward {
                Onward::Door(d) => (t.s, Some(d)),
                _ => (t.s, None),
            })
        });
        held.collect()
    }

    /// Ways laid ahead that are still open, one to an end.
    pub fn ends(&self) -> usize {
        self.tips.len()
    }
}
