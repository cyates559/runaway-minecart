//! A ride on which every switch works (round `mine-4`): the ride over some places that is
//! known ([`super::joined`]), with the ways nobody rode there. Whoever leans at a switch leaves
//! it, whoever does nothing stays on it.
//!
//! Every way ends in some door whose far side is not dug here. From each of them a drift leads
//! back to the beginning, as from the end of the known ride ([`Ride`]): so it comes round
//! whichever way is taken.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use glam::DVec3;

use super::joined::Lines;
use super::lines::{Dug, End};
use super::net::{Chosen, Net, Rail, Stand, Ways};
use super::ride::{Part, Ride, Stands, STANDS};
use crate::track::{NodeId, SegmentId, Track, TurtleState};

/// The nearest an added drift may come to any other track, metres.
const APART: f64 = 12.0;

/// The lines a cart can come to from the beginning of one of them.
struct Found {
    /// The least metre at which it comes to each.
    from: BTreeMap<usize, f64>,
    /// A way to every line that leads out of the places: the lines it goes over.
    out: Vec<Vec<usize>>,
}

fn find(dug: &Dug, first: usize) -> Found {
    let mut found = Found {
        from: BTreeMap::new(),
        out: Vec::new(),
    };
    let mut seen = BTreeSet::new();
    let mut open = VecDeque::from([(vec![first], 0.0_f64)]);
    while let Some((way, at)) = open.pop_front() {
        let n = way[way.len() - 1];
        if !seen.insert((n, (at * 100.0).round() as u64)) {
            continue;
        }
        let least = found.from.entry(n).or_insert(at);
        *least = least.min(at);
        let mut go = |m: usize, s: f64| {
            let on = way.iter().copied().chain([m]).collect();
            open.push_back((on, s));
        };
        for (m, l) in dug.lines.iter().enumerate() {
            if matches!(l.from, End::On(k, s) if k == n && s > at) {
                go(m, 0.0);
            }
        }
        match dug.lines[n].to {
            End::On(m, s) => go(m, s),
            End::Door(d) => match dug.lines.iter().position(|l| l.from == End::Door(d)) {
                Some(m) => go(m, 0.0),
                None if found.out.iter().any(|w| w.last() == Some(&n)) => {}
                None => found.out.push(way),
            },
            End::Lane(_) | End::Nowhere => {}
        }
    }
    found
}

/// The ways of the cart over a ride's places, for as long as it is ridden.
#[derive(Clone, Debug)]
pub struct Choosing {
    net: Net,
    /// Where a run begins.
    start: (Rail, f64),
    /// The drifts that lead back, and the metre of each at which its doorway stands.
    back: BTreeMap<Rail, f64>,
    ways: Option<Ways>,
}

/// The ride over the lines that `over` names ([`Dug::routes`], one way without a gap), every
/// other way with a drift back to its beginning, and the ways of the cart over all of it.
pub fn every_way(lines: Lines, over: &str) -> Result<(Lines, Ride, Choosing), String> {
    let mut routes = lines.all.routes(over)?;
    if routes.len() != 1 {
        return Err(format!("{over}: only a ride of one way can be left"));
    }
    let known = routes[0].clone();
    let (first, last) = (known[0].0, known[known.len() - 1].0);
    let found = find(&lines.all, first);
    for way in found.out.iter().filter(|w| w.last() != Some(&last)) {
        let route = lines.all.route(way).ok_or("a way that cannot be ridden")?;
        routes.push(route);
    }
    let ride = Ride::new(lines.all.clone(), &routes).ok_or("no room for the ways back")?;
    if ride.apart < APART {
        return Err(format!(
            "a way back comes within {:.1} m of a track",
            ride.apart
        ));
    }
    let mut ride = ride;
    // (The lap is the known ride's; what is ridden besides is only looked from.)
    ride.legs.truncate(1);
    ride.aside = aside(&ride.dug, &known, &found.from);
    let choosing = Choosing::new(&ride)?;
    Ok((lines.with(ride.dug.clone()), ride, choosing))
}

/// What of the lines that can be come to the known ride does not go over.
fn aside(dug: &Dug, known: &[Part], from: &BTreeMap<usize, f64>) -> Vec<Part> {
    let mut out = Vec::new();
    for (&n, &at) in from {
        let end = dug.lines[n].len;
        match known.iter().find(|p| p.0 == n) {
            None => out.push((n, at, end)),
            Some(&(_, a, b)) => {
                let rest = [(n, at, a), (n, b.max(at), end)];
                out.extend(rest.into_iter().filter(|p| p.2 - p.1 > 0.01));
            }
        }
    }
    out
}

impl Choosing {
    fn new(ride: &Ride) -> Result<Self, String> {
        let dug = &ride.dug;
        let first = ride.legs[0].over[0].0;
        let mut net = Net::of([dug])?;
        let hung = |n: usize| (dug.id, n);
        let drift = |l: &super::Line| {
            matches!(l.from, End::Lane(_))
                && matches!(l.to, End::On(m, s) if m == first && s == 0.0)
        };
        let into = dug.lines.iter().position(drift);
        let into = hung(into.ok_or("no drift to the beginning")?);
        let bend = ride.legs[0].on[1].len();
        let straight = ride.legs[0].on[2].len();
        let mut back = BTreeMap::new();
        for seam in ride.seams.iter().filter(|s| hung(s.line) != into) {
            net.round(hung(seam.line), into, bend + straight);
            back.insert(hung(seam.line), ride.shown[seam.line].1);
        }
        Ok(Self {
            net,
            start: (into, bend),
            back,
            ways: None,
        })
    }

    pub fn net(&self) -> &Net {
        &self.net
    }
    pub fn ways(&self) -> Option<&Ways> {
        self.ways.as_ref()
    }

    /// Lays on ahead of a cart at `s`. On a track that is empty yet a run begins, at `v` metres
    /// a second, where every run of the game does. Returns the segments added.
    pub fn maintain(&mut self, track: &mut Track, s: f64, v: f64) -> Vec<SegmentId> {
        if track.is_empty() {
            let (rail, at) = self.start;
            let here = self.net.line(rail).and_then(|h| h.pose(at));
            let there = TurtleState::new(DVec3::ZERO, 0.0, 0.0);
            let stand = Stand::onto(&here.expect("a straight"), &there, 0);
            let ways = Ways::new(&self.net, rail, at, 0.0, v, 0.0);
            self.ways = ways.map(|w| w.standing(stand));
        }
        let ways = self.ways.as_mut().expect("a run that has begun");
        ways.maintain(&self.net, track, s)
    }

    /// See [`Ways::choose`].
    pub fn choose(
        &mut self,
        track: &mut Track,
        switch: NodeId,
        lean: f64,
        deadzone: f64,
    ) -> Option<Chosen> {
        self.ways.as_mut()?.choose(track, switch, lean, deadzone)
    }

    /// See [`Ways::drop_before`].
    pub fn drop_before(&mut self, track: &mut Track, s: f64) -> Vec<SegmentId> {
        match &mut self.ways {
            Some(ways) => ways.drop_before(track, s),
            None => Vec::new(),
        }
    }

    /// How the places stand while the cart is at `s`, as [`Ride::stands`] says it for the known
    /// ride: for the round it is on, and near the doorway of a drift back for the next one too.
    pub fn stands(&self, track: &Track, s: f64, was: &Stands) -> Stands {
        let here = track.segment_at(s).and_then(|seg| {
            let ways = self.ways.as_ref()?;
            Some((ways.stand(seg)?, ways.place_on(seg, s)?))
        });
        let Some((stand, (rail, at))) = here else {
            return *was;
        };
        // The doorway ahead, in metres of the cart's, if it is on the drift there or near it.
        let door = match self.back.get(&rail) {
            Some(door) => Some(door - at),
            None => self.net.line(rail).and_then(|host| {
                let left = host.len - at;
                let (next, _) = self.net.onward(rail).filter(|_| left <= STANDS.0)?;
                Some(left + self.back.get(&next)?)
            }),
        };
        let mut out = [None; 2];
        let mut put = |x: Stand| out[(x.round % 2) as usize] = Some(x.standing());
        if door.is_none_or(|d| -d <= STANDS.1) {
            put(stand);
        }
        if door.is_some() {
            // (No switch is left between here and there, so it is one and the same on every way.)
            let ways = self.ways.as_ref();
            let next = track.live_segments().filter(|x| x.s_end() > s);
            let mut next = next.filter_map(|x| ways?.stand(x));
            if let Some(x) = next.find(|x| x.round == stand.round + 1) {
                put(x);
            }
        }
        out
    }
}
