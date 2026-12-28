//! Several places of the mine as they really lie beside each other (round `mine-3`): their
//! lines in one list, joined end to end at the doors they share, and their rock as one. Every
//! place is dug by itself and is solid past its own walls, so the rock of all of them is open
//! wherever one of them is. Nothing is moved or turned.

use std::sync::Arc;

use glam::DVec3;

use super::dress::Dress;
use super::lines::{DeadEnd, Dug, End, Lane, Line};
use super::places::{Door, Id, Places};
use super::ride::Ride;
use super::rock::{drawn, small_blocks, Digging, Drawn, Look, Painted, Rock, Way, CELL};
use super::Settings;
use crate::mesh::{BlockClass, ChunkMesh, Field};
use crate::supports::{Holding, Rock as Around};
use crate::timber::Beam;

/// A ride over several places that can be asked for by name (the game's `--mine <name>`).
pub struct Mine {
    pub name: &'static str,
    pub seed: u64,
    /// The places, each with a door into the next.
    pub ids: &'static [Id],
    /// The lines ridden, numbered through all the places ([`Dug::routes`]).
    pub over: &'static str,
}

/// Two rides to compare: one was picked, one drawn blindly. Which is which stands in
/// `notes/rounds/mine-3.md` and is not to be told in the game.
pub const MINES: &[Mine] = &[
    Mine {
        name: "one",
        seed: 106,
        ids: &[(0, 0, 1), (0, 1, 2)],
        over: "0-9",
    },
    Mine {
        name: "two",
        seed: 11,
        ids: &[(0, 1, 2), (-1, 1, 3)],
        over: "1-10",
    },
];

/// The lines of several places in one list.
#[derive(Clone, Debug)]
pub struct Lines {
    /// All of them as if they were one place, the first one's middle its middle. A door that
    /// two of the places share is in the list once: a line that ends in it and one that begins
    /// in it name the same.
    pub all: Dug,
    /// Every place without its lines, and the place each line of `all` is from.
    own: Vec<Dug>,
    of: Vec<usize>,
    /// Whether what lies in the way on them is there ([`Lines::lying`]).
    lies: bool,
}

fn moved(e: End, doors: &[usize], by: usize) -> End {
    match e {
        End::Door(d) => End::Door(doors[d]),
        End::On(m, s) => End::On(m + by, s),
        lane => lane,
    }
}

impl Lines {
    /// Lays the tracks of each place, at the same time.
    pub fn lay(seed: u64, ids: &[Id], set: &Settings) -> Option<Self> {
        let laid: Vec<Dug> = std::thread::scope(|scope| {
            let work: Vec<_> = (ids.iter())
                .map(|&id| scope.spawn(move || Places::new(seed).dig(id, set)))
                .collect();
            let done = work.into_iter().map(|w| w.join().expect("a place"));
            done.collect()
        });
        Self::of(laid)
    }

    pub fn of(places: Vec<Dug>) -> Option<Self> {
        let mut all = Dug {
            doors: Vec::new(),
            lines: Vec::new(),
            lanes: Vec::new(),
            stops: Vec::new(),
            dead: Vec::new(),
            // (The named rides stay as they were ridden.)
            in_way: Vec::new(),
            unserved: Vec::new(),
            ..places.first()?.clone()
        };
        let (mut own, mut of) = (Vec::new(), Vec::new());
        for (k, place) in places.into_iter().enumerate() {
            let by = all.lines.len();
            let mut doors = Vec::new();
            for d in &place.doors {
                let known = all.doors.iter().position(|o: &Door| o == d);
                doors.push(known.unwrap_or(all.doors.len()));
                if known.is_none() {
                    all.doors.push(*d);
                }
            }
            all.unserved
                .extend(place.unserved.iter().map(|&d| doors[d]));
            all.lines.extend(place.lines.iter().map(|l| Line {
                from: moved(l.from, &doors, by),
                to: moved(l.to, &doors, by),
                ..l.clone()
            }));
            of.resize(all.lines.len(), k);
            let lanes = place.lanes.iter().map(|l| Lane {
                line: l.line + by,
                ..*l
            });
            all.lanes.extend(lanes);
            (all.stops).extend(place.stops.iter().map(|&(l, s)| (l + by, s)));
            (all.dead).extend(place.dead.iter().map(|d| DeadEnd {
                line: d.line + by,
                ..*d
            }));
            own.push(Dug {
                lines: Vec::new(),
                ..place
            });
        }
        Some(Self {
            all,
            own,
            of,
            lies: false,
        })
    }

    /// The same with what lies in the way on them, to be looked at: the cart of a ride over a
    /// place alone does not meet it.
    pub fn lying(mut self) -> Self {
        self.lies = true;
        self
    }

    /// The same places with drifts added to their lines, as a ride does: each belongs to the
    /// place of the line it hangs on.
    pub fn with(mut self, all: Dug) -> Self {
        for l in &all.lines[self.of.len()..] {
            let on = [l.from, l.to].into_iter().find_map(|e| match e {
                End::On(m, _) => Some(m),
                _ => None,
            });
            self.of.push(self.of[on.expect("a drift hangs on a line")]);
        }
        self.all = all;
        self
    }

    /// The ride over some of the lines ([`Dug::routes`]), and the lines with its drifts.
    pub fn ride(self, over: &str) -> Result<(Self, Ride), String> {
        let routes = self.all.routes(over)?;
        let ride = Ride::new(self.all.clone(), &routes);
        let ride = ride.ok_or("no room for a way back between the lines")?;
        Ok((self.with(ride.dug.clone()), ride))
    }

    /// The line that goes on from the end of one through a door into the next place.
    pub fn next(&self, line: usize) -> Option<usize> {
        let End::Door(d) = self.all.lines[line].to else {
            return None;
        };
        self.all.lines.iter().position(|l| l.from == End::Door(d))
    }

    /// Whether a line begins or ends in a door that two of the places share.
    pub fn through(&self, line: usize, end: End) -> bool {
        let same = |l: &Line| l.from == end || l.to == end;
        let others = self.all.lines.iter().zip(&self.of);
        matches!(end, End::Door(_))
            && others
                .into_iter()
                .any(|(l, p)| *p != self.of[line] && same(l))
    }

    /// Which of the places a line is from.
    pub fn place(&self, line: usize) -> usize {
        self.of[line]
    }

    /// The places one by one again, each with its own lines numbered from 0; and where each
    /// line of `all` went: its place, and its number there.
    fn apart(&self) -> (Vec<Dug>, Vec<(usize, usize)>) {
        let mut out = self.own.clone();
        if !self.lies {
            out.iter_mut().for_each(|p| p.in_way.clear());
        }
        let mut at = Vec::new();
        for (n, l) in self.all.lines.iter().enumerate() {
            let k = self.of[n];
            at.push((k, out[k].lines.len()));
            out[k].lines.push(l.clone());
        }
        let own = |e: End| match e {
            End::On(m, s) => End::On(at[m].1, s),
            e => e,
        };
        for l in out.iter_mut().flat_map(|p| &mut p.lines) {
            (l.from, l.to) = (own(l.from), own(l.to));
        }
        (out, at)
    }
}

/// The rock of several places as one.
pub struct Joined {
    pub parts: Vec<Arc<Rock>>,
    /// Where each line of [`Lines::all`] is: which part, and its number there.
    pub at: Vec<(usize, usize)>,
    /// The rails of each line of [`Lines::all`], its ends as they are named there.
    pub ways: Vec<Way>,
    /// How far each part reaches, its low and its high corner: past that it is solid rock, and
    /// is not asked. (Outside its own grid it would have to work out every spot anew.)
    reach: Vec<(DVec3, DVec3)>,
}

impl Joined {
    /// Digs every place by itself, one after the other (each takes every core there is).
    pub fn dig(seed: u64, lines: &Lines, digging: &Digging) -> Self {
        let places = Places::new(seed);
        let (own, at) = lines.apart();
        let parts: Vec<Arc<Rock>> = (own.iter())
            .map(|d| Arc::new(Rock::new(&places, d, digging, Look::of(seed, d.id))))
            .collect();
        let ways = (at.iter().zip(&lines.all.lines)).map(|(&(k, n), l)| {
            let mut way = parts[k].ways[n].clone();
            (way.from, way.to) = (l.from, l.to);
            way
        });
        let ways = ways.collect();
        let reach = parts.iter().map(|r| r.reach()).collect();
        Self {
            parts,
            at,
            ways,
            reach,
        }
    }

    /// Places that are dug, one or several with doors into each other. Their lines are numbered on
    /// from one place to the next.
    pub fn of(parts: Vec<Arc<Rock>>) -> Self {
        let (mut at, mut ways) = (Vec::new(), Vec::new());
        for (k, rock) in parts.iter().enumerate() {
            let by = ways.len();
            let on = |e: End| match e {
                End::On(m, s) => End::On(m + by, s),
                other => other,
            };
            for (n, w) in rock.ways.iter().enumerate() {
                let mut way = w.clone();
                (way.from, way.to) = (on(w.from), on(w.to));
                at.push((k, n));
                ways.push(way);
            }
        }
        let reach = parts.iter().map(|r| r.reach()).collect();
        Self {
            parts,
            at,
            ways,
            reach,
        }
    }

    /// The parts that may be open within `off` metres of a spot.
    fn near(&self, p: DVec3, off: f64) -> impl Iterator<Item = &Rock> {
        let all = self.parts.iter().zip(&self.reach);
        all.filter(move |(_, (lo, hi))| (p + off).cmpge(*lo).all() && (p - off).cmple(*hi).all())
            .map(|(r, _)| &**r)
    }

    /// What stands along a line from one of its metres to another.
    pub fn dress(&self, line: usize, stretch: (f64, f64)) -> Dress {
        let (k, n) = self.at[line];
        Dress::of(&self.parts[k], n, stretch)
    }

    /// Every chunk of the rock that is to be seen, `trim`med ([`Rock::drawn`]).
    pub fn drawn(&self, trim: impl Fn(&mut ChunkMesh) + Sync) -> Vec<Drawn> {
        let (mut lo, mut hi) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
        for (a, b) in &self.reach {
            (lo, hi) = (lo.min(*a), hi.max(*b));
        }
        let small = small_blocks(&self.ways, |n| self.dress(n, (0.0, self.ways[n].len())));
        drawn(self, (lo, hi), &small, trim)
    }

    /// Above 0: rock.
    pub fn deep(&self, p: DVec3) -> f64 {
        let all = self.parts.iter().map(|r| r.density(p));
        all.fold(f64::INFINITY, f64::min)
    }
}

impl Around for Joined {
    fn solid(&self, p: DVec3) -> bool {
        self.near(p, 1.0).all(|r| r.solid(p))
    }
    fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3> {
        // The first spot where all of them are rock: from one's face on to the next one's
        // until none is open there any more.
        let mut p = from;
        loop {
            let open = self.near(p, 1.0).find(|r| !r.solid(p));
            let Some(open) = open else {
                return (p != from).then_some(p);
            };
            let left = max - (p - from).dot(dir);
            // (A finger's width on: the face itself is neither rock nor open.)
            p = open.hit(p, dir, left)? + dir * 0.01;
        }
    }
    fn clear(&self, timber: &Beam) -> bool {
        self.parts.iter().all(|r| r.well_clear(timber))
    }
    fn holding(&self) -> Holding {
        Holding::mine()
    }
}

impl Painted for Joined {
    fn painted(
        &self,
        p: DVec3,
        normal: DVec3,
        solid: &dyn Fn(DVec3) -> bool,
        cell: f64,
    ) -> [f32; 3] {
        // (The colours are the mine's, the same in every place.)
        self.parts[0].painted(p, normal, solid, cell)
    }
}

impl Field for Joined {
    fn density(&self, p: DVec3) -> f64 {
        let all = self.near(p, 1.0).map(|r| Field::density(r, p));
        all.fold(1.0, f64::min)
    }
    fn classify(&self, centre: DVec3, half_diag: f64) -> BlockClass {
        let mut out = BlockClass::Solid;
        for r in self.near(centre, half_diag + 1.0) {
            match r.classify(centre, half_diag) {
                BlockClass::Air => return BlockClass::Air,
                BlockClass::Mixed => out = BlockClass::Mixed,
                BlockClass::Solid => {}
            }
        }
        out
    }
    /// The floor's plane, by the place in whose rock the edge has an end in the open.
    fn exact_cut(&self, a: DVec3, b: DVec3) -> Option<f64> {
        let cut = |r: &Rock| (Field::density(r, a) > 0.0) != (Field::density(r, b) > 0.0);
        let mut all = self.near(a, 2.0 * CELL).filter(|r| cut(r));
        all.find_map(|r| r.exact_cut(a, b))
    }
    fn shade(&self, p: DVec3, normal: DVec3) -> [f32; 3] {
        self.shade_probed(p, normal, &|q| Field::density(self, q) > 0.0)
    }
    fn shade_probed(&self, p: DVec3, n: DVec3, solid: &dyn Fn(DVec3) -> bool) -> [f32; 3] {
        // (The colours are the mine's, the same in every place.)
        self.parts[0].shade_probed(p, n, solid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only who asks for it sees what lies in the way, also with a ride's own drifts added; and
    /// it lies on the lines it was laid on.
    #[test]
    fn what_lies_in_the_way_is_there_when_asked_for() {
        let (seed, id) = (12, (0, 0, 2));
        let set = Settings::default();
        let laid = Places::new(seed).dig(id, &set);
        assert!(!laid.in_way.is_empty());
        let lines = Lines::lay(seed, &[id], &set).expect("a place");
        assert!(lines.apart().0[0].in_way.is_empty());
        let (lines, _) = lines.lying().ride("1").expect("a ride");
        let own = lines.apart().0.remove(0);
        assert_eq!(own.in_way, laid.in_way);
        assert!((own.lines.iter().zip(&laid.lines)).all(|(a, b)| a.pieces == b.pieces));
    }
}
