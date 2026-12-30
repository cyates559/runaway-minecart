//! The ride without an end as a game plays it (round `mine-5`): the mine of a seed, dug ahead of
//! the cart ([`Ahead`]), and the ways of the cart over it ([`Ways`]), every switch to be taken,
//! into a closed lane too.
//!
//! The places lie as they are in the mine; it is only turned and moved once, so that the ride
//! begins where every run of the game does. Begun again it is the very same ride, and the places
//! it begins in are kept for that.

use std::collections::BTreeSet;

use glam::DVec3;

use super::ahead::{wants, Ahead, Also, Job, Reach, Want};
use super::net::{Chosen, Net, Rail, Stand, Ways};
use super::rock::Digging;
use super::start::{after, way_in, FIRST};
use super::{Id, Settings, Standing};
use crate::hands::Crew;
use crate::track::{NodeId, SegmentId, Track, TurtleState};

/// A ride begins when everything this near to its beginning is there, metres.
pub const BEFORE: f64 = 600.0;
/// Nearer to a place that is not there the cart stands still until it is, metres.
const STOPS: f64 = 60.0;

pub struct Endless {
    pub seed: u64,
    ahead: Ahead,
    /// The place the ride begins in: [`FIRST`], or the next that has a way in.
    first: Id,
    /// `None` until a ride has begun.
    ways: Option<Ways>,
    stand: Stand,
}

impl Endless {
    /// `also`: what the game needs of a place besides its rock. Digging begins at once.
    pub fn new(seed: u64, digging: Option<Digging>, crew: Crew, also: Option<Also>) -> Self {
        Self::with(seed, Settings::default(), digging, crew, also)
    }

    /// With other settings than usual: another mine, though of the same seed.
    pub fn with(
        seed: u64,
        set: Settings,
        digging: Option<Digging>,
        crew: Crew,
        also: Option<Also>,
    ) -> Self {
        let mut ahead = Ahead::new(seed, set, digging, Reach::default(), crew);
        ahead.digger().start(FIRST);
        if let Some(also) = also {
            ahead.digger().also(also);
        }
        ahead.begin(FIRST);
        Self {
            seed,
            ahead,
            first: FIRST,
            ways: None,
            stand: Stand::default(),
        }
    }

    pub fn ahead(&self) -> &Ahead {
        &self.ahead
    }
    pub fn net(&self) -> &Net {
        self.ahead.net()
    }
    pub fn ways(&self) -> Option<&Ways> {
        self.ways.as_ref()
    }

    /// The line a ride begins on, once it is known.
    pub fn start(&self) -> Option<Rail> {
        let first = self.ahead.place(self.first)?;
        Some((self.first, way_in(&first.dug)?))
    }

    /// Takes in what is dug and asks for what the cart at `s` may come to. Not every step: some
    /// ten times a second. Returns what is new and the places let go.
    pub fn dig(&mut self, track: &Track, s: f64) -> (Vec<Job>, Vec<Id>) {
        if let Some(ways) = self.ways.as_ref().filter(|_| !track.is_empty()) {
            return self.ahead.ride(ways, track, s);
        }
        let known: BTreeSet<Id> = self.ahead.places().map(|p| p.0).collect();
        let new = match self.start() {
            Some(from) => self.ahead.before(from, 0.0, BEFORE),
            // (Let go since the last ride, if nothing was kept.)
            None => {
                let new = self.ahead.take();
                if self.start().is_none() {
                    // (There, and no way in: a ride would wait here for ever.)
                    if self.ahead.place(self.first).is_some() {
                        self.first = after(self.first);
                        self.ahead.digger().start(self.first);
                    }
                    self.ahead.begin(self.first);
                }
                new
            }
        };
        let gone = known.into_iter();
        let gone = gone.filter(|id| self.ahead.place(*id).is_none());
        (new, gone.collect())
    }

    /// The places a cart may come to within so many metres, the nearest first.
    pub fn near(&self, track: &Track, s: f64, within: f64) -> Vec<Want> {
        match (
            self.ways.as_ref().filter(|_| !track.is_empty()),
            self.start(),
        ) {
            (Some(ways), _) => super::ahead::wants_of(self.net(), ways, track, s, within),
            (None, Some(from)) => wants(self.net(), from, 0.0, within),
            _ => Vec::new(),
        }
    }

    /// Whether a ride can begin: The rock is dug of every place near by, and `there`
    /// says of one whether it is far enough besides. The places it
    /// begins in are kept from then on.
    pub fn ready(&mut self, there: impl Fn(&Want) -> bool) -> bool {
        let Some(from) = self.start() else {
            return false;
        };
        let near = wants(self.net(), from, 0.0, BEFORE);
        let dug = |id: Id| self.ahead.place(id).is_some_and(|p| p.rock.is_some());
        let ready = near.iter().all(|w| dug(w.id) && there(w));
        if ready {
            self.ahead.keep(near.iter().map(|w| w.id));
        }
        ready
    }

    /// Lays on ahead of a cart at `s`. On a track that is empty yet a run begins, at `v` metres
    /// a second, where every run of the game does. Returns the segments added.
    pub fn maintain(&mut self, track: &mut Track, s: f64, v: f64) -> Vec<SegmentId> {
        if track.is_empty() {
            self.ways = None;
            let Some(rail) = self.start() else {
                return Vec::new();
            };
            let here = self.net().line(rail).and_then(|h| h.pose(0.0));
            let there = TurtleState::new(DVec3::ZERO, 0.0, 0.0);
            self.stand = Stand::onto(&here.expect("its beginning"), &there, 0);
            let ways = Ways::new(self.net(), rail, 0.0, 0.0, v, 0.0);
            self.ways = ways.map(|w| w.standing(self.stand));
        }
        let again = self.ahead.again();
        match &mut self.ways {
            Some(ways) => {
                (again.into_iter()).for_each(|id| ways.again(self.ahead.net(), track, id));
                ways.maintain(self.ahead.net(), track, s)
            }
            None => Vec::new(),
        }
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

    /// How the mine stands in the world of the ride.
    pub fn standing(&self) -> Standing {
        self.stand.standing()
    }

    /// The line the cart is on at `s`, and the metre of it.
    pub fn place(&self, track: &Track, s: f64) -> Option<(Rail, f64)> {
        self.ways.as_ref()?.place(track, s)
    }

    /// The place the cart is about to come to and that is not there: it has to stand still. (It
    /// is not meant to happen, ever.)
    pub fn late(&self, track: &Track, s: f64, there: impl Fn(Id) -> bool) -> Option<Id> {
        let ways = self.ways.as_ref()?;
        let near = |seg: &&crate::track::Segment| seg.s_end() > s && seg.s_start() < s + STOPS;
        let on = track.live_segments().filter(near);
        let laid = on.filter_map(|seg| Some(ways.place_on(seg, seg.s_start())?.0 .0));
        let held = ways.held(self.net()).into_iter();
        let ends = held.filter_map(|(at, door)| Some(door.filter(|_| at < s + STOPS)?.lower));
        laid.chain(ends).find(|id| !there(*id))
    }
}
