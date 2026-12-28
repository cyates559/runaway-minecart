//! Dead end choices (round `mine-obstacles`, the user, 2026-12-27: "I want track to come to an
//! obvious end right after a switch that's not in a multi-lane area"): a short way out of a new
//! switch that ends at once. Laid on top of the lines that are there, which stay as they are, so
//! no good choice is lost.
//!
//! So far one kind: the way one leans into ends at a buffer stop.

use super::super::in_way::{BEHIND_STOP, TUBE};
use super::*;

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

impl Work<'_> {
    /// Lays them, once everything else is laid.
    pub(super) fn dead_ends(&mut self, r: &mut Rng) {
        let laid: f64 = self.lines.iter().map(|l| l.len).sum();
        for _ in 0..(laid / EVERY + r.range(0.0, 1.0)) as usize {
            let mut seats = self.seats(true);
            seats.retain(|p| !self.by_a_hop(p.end));
            if seats.is_empty() {
                return;
            }
            let found = (0..TRIES).find_map(|_| {
                let seat = &seats[r.below(seats.len() as u64) as usize];
                self.dead_end(seat, r.sign())
            });
            let Some((line, stop)) = found else { return };
            self.stops.push((self.lines.len(), stop));
            self.add(line);
        }
    }

    /// Whether a spot of a line lies by one of its small drops and humps.
    fn by_a_hop(&self, at: End) -> bool {
        let End::On(l, s) = at else { return false };
        let mut small = self.lines[l].small.iter();
        small.any(|&(_, a, b)| s > a - HOP - STEP && s < b + HOP + STEP)
    }

    /// One that leaves here to a side, and the metre of its stop.
    fn dead_end(&self, from: &Pose, side: f64) -> Option<(Line, f64)> {
        let fork = &self.shapes.fork;
        let on = ((BESIDE - fork.side) / sin(fork.angle)).max(2.0);
        let stop = fork.len + on;
        let len = stop + BEHIND_STOP;
        let pieces = vec![
            fork.piece(-side),
            Piece::Straight {
                len: on + BEHIND_STOP,
            },
        ];
        let pitch = -from.slope.to_radians();
        let start = TurtleState::new(from.p, -std::f64::consts::FRAC_PI_2 - from.psi, pitch);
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
            len,
            winds: 0.0,
            bit: None,
        };
        let line = self.judge(&r, pieces, start, samples, pitch)?;
        self.end_seen(from, &line, stop).then_some((line, stop))
    }

    /// Whether the end is seen from [`SEEN`] metres before the switch: along the passage of the
    /// two lines, or through the open of a hollow.
    fn end_seen(&self, from: &Pose, line: &Line, stop: f64) -> bool {
        let End::On(host, s) = from.end else {
            return false;
        };
        let way = &self.lines[host].way;
        let near = |of: &[Laid], s: f64| of.partition_point(|w| w.s < s).min(of.len() - 1);
        let (eye, last) = (near(way, s - SEEN), near(way, s));
        if s < SEEN || way[last].before < SEEN {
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
