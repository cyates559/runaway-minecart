//! Dead end choices (round `mine-obstacles`, the user, 2026-12-27: "I want track to come to an
//! obvious end right after a switch that's not in a multi-lane area"): a short way out of a new
//! switch that ends at once. Laid on top of the track that is there, which stays where it is, so
//! no good choice is lost.
//!
//! - **The way one leans into ends** ([`Work::dead_ends`]): at a buffer stop, at a boulder, or the
//!   rails just end. Also out of a highway's outer lane ([`Work::exits`]).
//! - **Straight on ends** and the way one leans into is the good one ([`Work::straight_ends`]):
//!   where a line bends, the bend becomes the way out of a switch.
//! - **A real track is blocked** by a boulder that another way passes ([`Work::shut_link`]): now
//!   and then, since it takes a good choice away.

use super::super::in_way::{BEHIND_STOP, BOULDER, TUBE};
use super::*;
use crate::track::{Boulder, Mangled};

/// Metres of track laid for one of them (a first guess: the user has not seen any yet).
const EVERY: f64 = 400.0;
/// How far beside the line it leaves its end stands at the least, metres: a cart gets past.
const BESIDE: f64 = 3.4;
/// Metres before the switch from which its end is seen, on straight track.
const SEEN: f64 = 30.0;
/// Metres from a switch to a small drop or hump at the least.
const HOP: f64 = 20.0;
/// Spots tried for each.
const TRIES: usize = 60;
/// What a short way ends at, as shares, over an open hollow (a boulder falls from a roof onto a
/// bed, not onto a bridge) and in rock: a plain stop, rails that just end, a bare boulder; the
/// rest are boulders behind a stop.
const OPEN: [f64; 3] = [0.4, 0.6, 0.0];
const ROCK: [f64; 3] = [0.25, 0.3, 0.25];
/// Metres of track behind rails that just end.
const BEHIND_END: f64 = 1.5;
/// Metres of track for show behind a boulder, and how often there is any.
const SHOW: (f64, f64) = (8.0, 22.0);
const SHOWS: f64 = 0.7;
/// The share of places that try for a dead end at a highway's exit. (For straight on to end and
/// for a boulder on a real track there is so rarely room that every place tries.)
const EXIT: f64 = 0.6;
/// Metres past a closed lane's stop: that would hide the end, and one has just come back there.
const PAST_STOP: f64 = 60.0;
/// Where straight on ends, whoever does nothing dies: its end is seen from further off, metres.
const SEEN_AHEAD: f64 = 38.0;
/// How far on straight on ends, and how far on a boulder lies on a real track, metres.
const AHEAD: (f64, f64) = (24.0, 38.0);
const ON_REAL: (f64, f64) = (26.0, 40.0);

impl Work<'_> {
    /// Lays them, once everything else is laid: where they are by `r`, all else by `other`.
    pub(super) fn dead_ends(&mut self, r: &mut Rng, other: &mut Rng) {
        let laid: f64 = self.lines.iter().map(|l| l.len).sum();
        for _ in 0..(laid / EVERY + r.range(0.0, 1.0)) as usize {
            let mut seats = self.seats(true);
            seats.retain(|p| !self.by_a_hop(p.end));
            if seats.is_empty() {
                break;
            }
            let found = (0..TRIES).find_map(|_| {
                let seat = &seats[r.below(seats.len() as u64) as usize];
                let side = r.sign();
                Some((*seat, side, self.dead_end(seat, side)?))
            });
            let Some((seat, side, plain)) = found else {
                break;
            };
            self.end_it(&seat, side, plain, other);
        }
        if !self.set.other_ends {
            return;
        }
        if other.chance(EXIT) {
            self.exits(other);
        }
        self.straight_ends(other);
        self.shut_link(other);
    }

    /// Takes in a short way that was found, with what it ends at.
    fn end_it(&mut self, seat: &Pose, side: f64, (line, stop): (Line, f64), r: &mut Rng) {
        let at = line.way[line.way.len() - 1].at;
        let what = self.ending(at, r);
        let show = shown(what, r);
        // (With track for show if there is room for it, else without, else a plain stop.)
        let other = behind(what)
            .into_iter()
            .flat_map(|b| [b + show, b])
            .find_map(|b| self.short_way(seat, side, b));
        let (line, what) = match other {
            Some((l, _)) => (l, what),
            None => (line, Closed::Stop),
        };
        self.stops.push((self.lines.len(), stop));
        self.dead.push(DeadEnd {
            line: self.lines.len(),
            what,
            seen: stop + SEEN,
        });
        self.add(line);
    }

    /// What a dead end whose end is at `at` ends at.
    fn ending(&self, at: DVec3, r: &mut Rng) -> Closed {
        let (luck, rails, big) = (r.range(0.0, 1.0), r.below(3) as usize, r.chance(0.5));
        if !self.set.other_ends {
            return Closed::Stop;
        }
        let rails = Mangled::ALL[rails];
        let open = self.kind != Kind::Tunnels && self.heart.holds(at);
        let [stop, end, bare] = if open { OPEN } else { ROCK };
        let boulder = Boulder {
            across_cm: if big { Boulder::BIG } else { Boulder::SMALL },
            rails,
        };
        match luck {
            x if x < stop => Closed::Stop,
            x if x < stop + end => Closed::RailsEnd(rails),
            x => Closed::Boulder {
                boulder,
                warned: x >= stop + end + bare,
            },
        }
    }

    /// One short way out of the outer lane of a highway, to the outside.
    fn exits(&mut self, r: &mut Rng) {
        self.bed = self.laned;
        let seats = self.exit_seats();
        let found = (0..TRIES.min(4 * seats.len())).find_map(|_| {
            let (seat, side) = seats[r.below(seats.len() as u64) as usize];
            Some((seat, side, self.dead_end(&seat, side)?))
        });
        if let Some((seat, side, plain)) = found {
            self.end_it(&seat, side, plain, r);
        }
        self.bed = None;
    }

    /// The spots of the lanes with no lane beside them to one side where a switch can stand, and
    /// that side.
    fn exit_seats(&self) -> Vec<(Pose, f64)> {
        let mut out = Vec::new();
        for lane in &self.lanes {
            let line = &self.lines[lane.line];
            let taken = self.switches(lane.line);
            let shut = |s: f64| {
                let own = self.stops.iter().filter(|x| x.0 == lane.line);
                own.map(|x| x.1).any(|x| x > s - PAST_STOP)
            };
            let (merge, ties, splits) = self.set.apart;
            let near = |s: f64| {
                taken.iter().any(|&(t, split)| match split {
                    true => (t - s).abs() < splits,
                    false if s > t => s - t < merge,
                    false => t - s < ties,
                })
            };
            for w in line.way.iter().step_by(2) {
                let inside = w.s > lane.from + 10.0 && w.s < lane.to;
                if !inside || w.after < SEAT || w.fast > FAST || shut(w.s) || near(w.s) {
                    continue;
                }
                let at = lane.at + w.s - lane.from;
                for side in [-1.0, 1.0] {
                    let beside = self.lanes.iter().any(|o| {
                        let along = at > o.at - PARTING && at < o.at + o.to - o.from + PARTING;
                        along && (o.x - lane.x) * side > 0.1
                    });
                    if !beside {
                        out.push((
                            Pose {
                                p: w.at,
                                psi: w.psi,
                                slope: w.slope,
                                end: End::On(lane.line, w.s),
                            },
                            side,
                        ));
                    }
                }
            }
        }
        out
    }

    /// One place where a line bends after a straight: straight on becomes a short way that ends,
    /// and the bend the way out of a switch. The track itself lies where it lay.
    fn straight_ends(&mut self, r: &mut Rng) {
        let mut seats: Vec<(usize, usize, f64)> = Vec::new();
        for (l, line) in self.lines.iter().enumerate() {
            if line.change || line.to == End::Nowhere {
                continue;
            }
            let taken = self.switches(l);
            let (_, ties, splits) = self.set.apart;
            let mut s = 0.0;
            for (k, p) in line.pieces.iter().enumerate() {
                let (at, was) = (s, k.checked_sub(1).map(|j| line.pieces[j]));
                s += p.len();
                let near = line.way.partition_point(|w| w.s < at).saturating_sub(1);
                let long = matches!(was, Some(Piece::Straight { .. }))
                    && line.way[near].before > SEEN_AHEAD;
                let free = |a: f64, b: f64| b < at - 10.0 || a > at + PARTING;
                let good = long
                    && p.turns()
                    && at < line.len - 60.0
                    && line.highlight.is_none_or(|(_, a, b)| free(a, b))
                    && !self.by_a_hop(End::On(l, at))
                    && !self.stops.iter().any(|x| x.0 == l)
                    && (self.lanes.iter().filter(|x| x.line == l))
                        .all(|x| free(x.from - PARTING, x.to + PARTING))
                    && taken
                        .iter()
                        .all(|&(t, split)| (t - at).abs() > if split { splits } else { ties });
                if good {
                    seats.push((l, k, at));
                }
            }
        }
        for _ in 0..TRIES.min(2 * seats.len()) {
            let (l, k, at) = seats[r.below(seats.len() as u64) as usize];
            if self.straight_end(l, k, at, r).is_some() {
                return;
            }
        }
    }

    fn straight_end(&mut self, l: usize, k: usize, at: f64, r: &mut Rng) -> Option<()> {
        let old = &self.lines[l];
        let mut here = TurtleState {
            s: 0.0,
            ..old.start
        };
        for p in &old.pieces[..k] {
            here = Turtle::end(here, p);
        }
        let here = TurtleState { s: 0.0, ..here };
        let rest = road::samples(here, &old.pieces[k..]);
        // How far on the bend is far enough beside straight on.
        let f = rest[0].frame;
        let off = |d: f64| {
            let q = rest[rest.partition_point(|x| x.s < d).min(rest.len() - 1)]
                .frame
                .pos
                - f.pos;
            len2(
                q.x - f.tangent.x * q.dot(f.tangent),
                q.z - f.tangent.z * q.dot(f.tangent),
            )
        };
        let stop = (AHEAD.0 as usize..=AHEAD.1 as usize)
            .map(|d| d as f64)
            .find(|d| off(*d) > BESIDE + 0.4)?;
        let from = Pose {
            p: here.pos,
            psi: atan2(f.tangent.z, f.tangent.x),
            slope: -asin(f.tangent.y).to_degrees(),
            end: End::On(l, at),
        };
        let what = self.ending(here.pos + f.tangent * stop, r);
        let show = shown(what, r);
        let ways = behind(what).into_iter().flat_map(|b| [b + show, b]);
        let mut ways = ways.map(|b| (what, b)).collect::<Vec<_>>();
        ways.push((Closed::Stop, BEHIND_STOP));
        let (what, short) = ways.into_iter().find_map(|(w, b)| {
            let on = vec![Piece::Straight { len: stop + b }];
            let line = self.laid_short(&from, here, on)?;
            self.end_seen(&from, &line, stop, SEEN_AHEAD)
                .then_some((w, line))
        })?;

        let u = speed_at(-here.pos.y);
        let flat = |samples: &[Sample]| {
            let bands = SpeedModel::default().integrate(samples, Band { lo: u, hi: u }, 1.0);
            laid(samples, &bands, u)
        };
        let new = self.lines.len();
        let old = self.lines[l].clone();
        let after = Line {
            from: End::On(l, at),
            pieces: old.pieces[k..].to_vec(),
            start: here,
            way: flat(&rest),
            len: old.len - at,
            highlight: (old.highlight.filter(|h| h.1 > at)).map(|(h, a, b)| (h, a - at, b - at)),
            small: (old.small.iter().filter(|x| x.1 > at))
                .map(|&(h, a, b)| (h, a - at, b - at))
                .collect(),
            ..old.clone()
        };
        let mut pieces = old.pieces[..k].to_vec();
        pieces.extend(&short.pieces);
        let start = TurtleState {
            s: 0.0,
            ..old.start
        };
        self.lines[l] = Line {
            to: End::Nowhere,
            way: flat(&road::samples(start, &pieces)),
            pieces,
            len: at + short.len,
            highlight: old.highlight.filter(|h| h.1 < at),
            small: old.small.iter().copied().filter(|x| x.1 < at).collect(),
            ..old
        };
        // What was on the line past the switch is on the new one.
        for x in &mut self.lines {
            for e in [&mut x.from, &mut x.to] {
                if let End::On(m, s) = e {
                    if *m == l && *s > at {
                        *e = End::On(new, *s - at);
                    }
                }
            }
        }
        for x in self.lanes.iter_mut().filter(|x| x.line == l && x.from > at) {
            (x.line, x.from, x.to) = (new, x.from - at, x.to - at);
        }
        self.lines.push(after);
        self.stops.push((l, at + stop));
        self.dead.push(DeadEnd {
            line: l,
            what,
            seen: stop + SEEN_AHEAD,
        });
        self.net = Net::new(self.cell.c);
        for (i, x) in self.lines.iter().enumerate() {
            self.net.add(i, &x.way);
        }
        Some(())
    }

    /// One boulder on a real track, right after the switch that leads there, before another way
    /// joins it.
    fn shut_link(&mut self, r: &mut Rng) {
        let mut can: Vec<(usize, f64)> = Vec::new();
        for (l, line) in self.lines.iter().enumerate() {
            let End::On(host, s) = line.from else {
                continue;
            };
            let z = r.range(ON_REAL.0, ON_REAL.1);
            let first = |split: bool| {
                let own = self.switches(l).into_iter().filter(|x| x.1 == split);
                own.map(|x| x.0).fold(f64::INFINITY, f64::min)
            };
            let busy = |a: f64, b: f64| b > z - 10.0 && a < z + BOULDER + 5.0;
            let way = &line.way;
            let at = way[way.partition_point(|w| w.s < z).min(way.len() - 1)].at;
            let from = Pose {
                p: line.way[0].at,
                psi: line.way[0].psi,
                slope: line.way[0].slope,
                end: End::On(host, s),
            };
            let good = !line.change
                && line.to != End::Nowhere
                && s < self.lines[host].len - 1.0
                && first(false) < first(true)
                && first(false) > z + BOULDER + 8.0
                && first(false).is_finite()
                && !self.stops.iter().any(|x| x.0 == l || x.0 == host)
                && !self.lanes.iter().any(|x| x.line == l)
                && !line.highlight.is_some_and(|(_, a, b)| busy(a, b))
                && !line.small.iter().any(|&(_, a, b)| busy(a, b))
                && (self.kind == Kind::Tunnels || !self.heart.holds(at))
                && self.end_seen(&from, line, z, SEEN);
            if good {
                can.push((l, z));
            }
        }
        if can.is_empty() {
            return;
        }
        let (l, z) = can[r.below(can.len() as u64) as usize];
        let boulder = Boulder {
            across_cm: Boulder::BIG,
            rails: Mangled::ALL[r.below(3) as usize],
        };
        let warned = r.chance(0.5);
        self.stops.push((l, z));
        self.dead.push(DeadEnd {
            line: l,
            what: Closed::Boulder { boulder, warned },
            seen: z + SEEN,
        });
    }

    /// Whether a spot of a line lies by one of its small drops and humps.
    fn by_a_hop(&self, at: End) -> bool {
        let End::On(l, s) = at else { return false };
        let mut small = self.lines[l].small.iter();
        small.any(|&(_, a, b)| s > a - HOP - STEP && s < b + HOP + STEP)
    }

    /// One that leaves here to a side for a plain stop, and the metre of that; its end is seen.
    fn dead_end(&self, from: &Pose, side: f64) -> Option<(Line, f64)> {
        let (line, stop) = self.short_way(from, side, BEHIND_STOP)?;
        (self.end_seen(from, &line, stop, SEEN)).then_some((line, stop))
    }

    /// One that leaves here to a side with so many metres of track behind its end, and the metre
    /// of that.
    fn short_way(&self, from: &Pose, side: f64, behind: f64) -> Option<(Line, f64)> {
        let fork = &self.shapes.fork;
        let on = ((BESIDE - fork.side) / sin(fork.angle)).max(2.0);
        let stop = fork.len + on;
        let pieces = vec![fork.piece(-side), Piece::Straight { len: on + behind }];
        let pitch = -from.slope.to_radians();
        let start = TurtleState::new(from.p, -std::f64::consts::FRAC_PI_2 - from.psi, pitch);
        Some((self.laid_short(from, start, pieces)?, stop))
    }

    /// A short way of these pieces that ends nowhere, if there is room for it.
    fn laid_short(&self, from: &Pose, start: TurtleState, pieces: Vec<Piece>) -> Option<Line> {
        let pitch = -from.slope.to_radians();
        let samples = road::samples(start, &pieces);
        let f = samples.last()?.frame;
        let r = Rough {
            moves: Vec::new(),
            from: *from,
            to: Pose {
                p: f.pos,
                psi: atan2(f.tangent.z, f.tangent.x),
                slope: from.slope,
                end: End::Nowhere,
            },
            len: pieces.iter().map(Piece::len).sum(),
            winds: 0.0,
            bit: None,
        };
        self.judge(&r, pieces, start, samples, pitch)
    }

    /// Whether the end is seen from `seen` metres before the switch: along the passage of the
    /// two lines, or through the open of a hollow.
    fn end_seen(&self, from: &Pose, line: &Line, stop: f64, seen: f64) -> bool {
        let End::On(host, s) = from.end else {
            return false;
        };
        let way = &self.lines[host].way;
        let near = |of: &[Laid], s: f64| of.partition_point(|w| w.s < s).min(of.len() - 1);
        let (eye, last) = (near(way, s - seen), near(way, s));
        if s < seen || way[last].before < seen {
            return false;
        }
        let (a, b) = (
            way[eye].at + DVec3::Y * 2.0,
            line.way[near(&line.way, stop)].at + DVec3::Y * 0.6,
        );
        let n = a.distance(b).ceil() as usize;
        (1..n).all(|k| {
            let p = a.lerp(b, k as f64 / n as f64);
            let by = |w: &Laid| (w.at + DVec3::Y * TUBE.1).distance(p) < TUBE.0;
            (self.kind != Kind::Tunnels && self.heart.holds(p))
                || way[eye..=last].iter().chain(&line.way).any(by)
        })
    }
}

/// Metres of track behind where a short way is closed, for what is there; `None` for a plain stop,
/// which the way is found with.
fn behind(what: Closed) -> Option<f64> {
    match what {
        // (A cart full of TNT comes later, in place of a stop or a boulder: `in_way`.)
        Closed::Stop | Closed::Tnt(_) => None,
        Closed::RailsEnd(_) => Some(BEHIND_END),
        Closed::Boulder { warned, .. } => Some(BOULDER + if warned { 2.0 } else { 0.0 }),
    }
}

/// Metres of track for show past that: behind a boulder there may be some.
fn shown(what: Closed, r: &mut Rng) -> f64 {
    let (some, long) = (r.chance(SHOWS), r.range(SHOW.0, SHOW.1));
    if some && matches!(what, Closed::Boulder { .. }) {
        long
    } else {
        0.0
    }
}
