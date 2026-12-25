//! A driver without a picture (round `mine-4`): rides the ways of a [`Net`] from switch to
//! switch, by a plan or by chance, and looks at every joint of what is laid ahead of it, taken
//! or not.

use std::collections::{BTreeMap, VecDeque};

use super::net::{Net, Onward, Rail, Ways};
use super::places::Door;
use crate::track::{Ahead, Route, Segment, SegmentId, SpeedModel, Switch, Track};

/// Metres of track kept behind the driver, as in the game.
const KEPT: f64 = 150.0;

/// Where a driver stops to be told how to go on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Come {
    /// A switch, on this line at this metre.
    Switch(Switch, Rail, f64),
    /// A door whose far side is not known.
    Door(Door),
    /// The end of the track.
    End(Rail),
}

/// The worst that was found where one segment goes over into the next: metres apart, and how far
/// the headings and the uprights turn, radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Joints {
    pub seen: usize,
    pub apart: f64,
    pub heading: f64,
    pub upright: f64,
}

impl Joints {
    pub fn look(&mut self, a: &Segment, b: &Segment) {
        let (a, b) = (a.samples[a.samples.len() - 1].frame, b.samples[0].frame);
        self.seen += 1;
        self.apart = self.apart.max(a.pos.distance(b.pos));
        // (For angles this small the chord is the angle.)
        self.heading = self.heading.max(a.tangent.distance(b.tangent));
        self.upright = self.upright.max(a.up.distance(b.up));
    }
    pub fn with(self, o: Joints) -> Joints {
        Joints {
            seen: self.seen + o.seen,
            apart: self.apart.max(o.apart),
            heading: self.heading.max(o.heading),
            upright: self.upright.max(o.upright),
        }
    }
}

/// A stretch of a line that was ridden, with what a cart felt there: the sideways pull in
/// degrees for one that never leans, and for one that leans right and goes the fastest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passed {
    pub rail: Rail,
    pub from: f64,
    pub to: f64,
    pub pull: (f64, f64),
    /// The slowest of the one and the fastest of the other, m/s.
    pub speed: (f64, f64),
    /// Seconds, at the speed between the two.
    pub time: f64,
}

/// (The net is handed in at every step, so that places can be added to it on the way.)
pub struct Drive {
    pub ways: Ways,
    pub track: Track,
    /// Metres ridden.
    pub s: f64,
    pub joints: Joints,
    pub passed: Vec<Passed>,
    /// The most segments and the most open ends there were at once.
    pub most: (usize, usize),
}

impl Drive {
    pub fn new(net: &Net, from: Rail, at: f64, v: f64) -> Option<Self> {
        Some(Self {
            ways: Ways::new(net, from, at, 0.0, v, 0.0)?,
            track: Track::new(),
            s: 0.0,
            joints: Joints::default(),
            passed: Vec::new(),
            most: (0, 0),
        })
    }

    fn lay(&mut self, net: &Net) {
        let added = self.ways.maintain(net, &mut self.track, self.s);
        let by_id = |id: SegmentId| self.track.segment_by_id(id);
        for seg in added.into_iter().filter_map(by_id) {
            if let Some(before) = seg.parent.and_then(by_id) {
                self.joints.look(before, seg);
            }
        }
        self.most.0 = self.most.0.max(self.track.len());
        self.most.1 = self.most.1.max(self.ways.ends());
    }

    /// Rides to the end of the segment it is on. Where that is where it stands already, at a
    /// switch or the end of the track, it says so.
    pub fn step(&mut self, net: &Net) -> Option<Come> {
        self.lay(net);
        let seg = self.track.segment_at(self.s).expect("track under the cart");
        let (rail, at) = self.ways.place_on(seg, self.s).expect("a line under it");
        if seg.s_end() - self.s < 1e-6 {
            return Some(match self.track.ahead_of(self.s) {
                Ahead::Fork(sw) => Come::Switch(*sw, rail, at),
                _ => match net.line(rail).map(|h| h.onward) {
                    Some(Onward::Door(d)) => Come::Door(d),
                    _ => Come::End(rail),
                },
            });
        }
        let passed = feel(seg, rail, at);
        self.s = seg.s_end();
        self.passed.push(passed);
        self.ways.drop_before(&mut self.track, self.s - KEPT);
        None
    }

    /// Rides to the next switch, or to where the track ends.
    pub fn on(&mut self, net: &Net) -> Come {
        loop {
            if let Some(come) = self.step(net) {
                return come;
            }
        }
    }

    /// Takes a way out of the switch it stands at.
    pub fn take(&mut self, sw: &Switch, route: Route) -> bool {
        self.ways.take(&mut self.track, sw.id, route).is_some()
    }

    /// Rides a plan: these ways out of the switches it comes to, then straight on. Ends at the
    /// end of the track, or after `most` metres.
    pub fn follow(&mut self, net: &Net, plan: &[Route], most: f64) -> Come {
        let mut plan = plan.iter();
        loop {
            let come = self.on(net);
            let Come::Switch(sw, ..) = come else {
                return come;
            };
            if self.s > most {
                return come;
            }
            let route = plan.next().copied().unwrap_or(sw.default_route);
            assert!(self.take(&sw, route), "no way {route:?} out of {sw:?}");
        }
    }
}

fn feel(seg: &Segment, rail: Rail, at: f64) -> Passed {
    let model = SpeedModel::default();
    let bands = model.integrate(&seg.samples, seg.info.band_start, 1.0);
    let mut out = Passed {
        rail,
        from: at,
        to: at + seg.len(),
        pull: (0.0, 0.0),
        speed: (f64::INFINITY, 0.0),
        time: 0.0,
    };
    for (i, (s, b)) in seg.samples.iter().zip(&bands).enumerate() {
        // (Over a gap and off a hump the cart flies: nothing pulls.)
        if !seg.piece.is_airtime() {
            let pull = |v: f64| model.tilt(&s.frame, v).to_degrees();
            out.pull = (out.pull.0.max(pull(b.lo)), out.pull.1.max(pull(b.hi)));
        }
        out.speed = (out.speed.0.min(b.lo), out.speed.1.max(b.hi));
        if let Some(next) = seg.samples.get(i + 1) {
            out.time += (next.s - s.s) / (0.5 * (b.lo + b.hi)).max(0.5);
        }
    }
    out
}

/// A way out of a switch: the line it is on, which of its switches (counted from 0), and which
/// way.
pub type Choice = (Rail, usize, Route);

/// For every way out of every switch that can be come to from these lines: the line to begin
/// with and the ways to take, that one the last.
pub fn plans(net: &Net, from: &[Rail]) -> BTreeMap<Choice, (Rail, Vec<Route>)> {
    let mut out = BTreeMap::new();
    let mut seen: Vec<(Rail, usize)> = Vec::new();
    // Lines, the first of their switches that is ahead, and how one got there.
    let mut open: VecDeque<(Rail, usize, Rail, Vec<Route>)> =
        from.iter().map(|&r| (r, 0, r, Vec::new())).collect();
    while let Some((rail, k, start, plan)) = open.pop_front() {
        if seen.contains(&(rail, k)) {
            continue;
        }
        seen.push((rail, k));
        let Some(host) = net.line(rail) else { continue };
        let Some(split) = host.splits.get(k) else {
            if let Some((next, at)) = net.onward(rail) {
                let first = net.line(next).map_or(0, |h| h.first_after(at));
                open.push_back((next, first, start, plan));
            }
            continue;
        };
        let to_side = split.ways.iter().map(|&(side, n)| (Route::of(side), n));
        for (route, n) in to_side
            .map(|(r, n)| (r, Some(n)))
            .chain([(Route::Straight, None)])
        {
            let mut plan = plan.clone();
            plan.push(route);
            out.entry((rail, k, route))
                .or_insert_with(|| (start, plan.clone()));
            open.push_back(match n {
                Some(n) => ((rail.0, n), 0, start, plan),
                None => (rail, k + 1, start, plan),
            });
        }
    }
    out
}
