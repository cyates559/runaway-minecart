//! Lanes (round `mine-1`, step 6): two or three lines that run side by side for a while. Each
//! comes from a way in of its own and goes on to a way out of its own, so along the stretch
//! lanes join and leave, and the one a rider is in at the end decides where the ride goes
//! (user, 2026-12-24: "one lane leaves and the total is down to 2, then maybe another one
//! joins and it's up to 3"). Where a door is out of reach, a lane splits off the middle one or
//! runs back into it. A change of lane is a short line from one to the next.

use super::*;
use crate::yard::lanes::{APART, CHANGE, STOPS_AT};

/// How long the stretch is that lanes may use, metres.
const LONG: (f64, f64) = (240.0, 300.0);
/// How far two lanes run beside each other at the least, metres.
const BESIDE: f64 = 100.0;
/// Metres of straight before and after a change of lane, for whoever has just joined.
const QUIET: f64 = 24.0;
/// From one place where ties of the middle lane are shared to the next, metres.
const APART_ON_IT: f64 = 58.0;
/// How near two tracks may be to one another by the lanes, metres.
const ABREAST: f64 = APART - 0.1;
/// Which share of the caverns have lanes across them; every tunnel ground tries.
const IN_CAVERNS: f64 = 0.3;

/// A line while it is one of the lanes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lane {
    pub line: usize,
    /// Metres right of the middle one.
    pub x: f64,
    /// From where to where along its own line.
    pub from: f64,
    pub to: f64,
    /// Where it joins, metres along the stretch.
    pub at: f64,
}

impl Lane {
    fn end(&self) -> f64 {
        self.at + self.to - self.from
    }
    /// The metre along its line at `z` metres along the stretch.
    fn s(&self, z: f64) -> f64 {
        self.from + z - self.at
    }
}

/// The straight, evenly falling stretch the lanes lie on.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bed {
    base: DVec3,
    psi: f64,
    slope: f64,
    len: f64,
}

impl Bed {
    fn spot(&self, z: f64, x: f64) -> DVec3 {
        let (d, g) = (dir(self.psi), self.slope.to_radians());
        let on = z * cos(g);
        self.base + DVec3::new(on * d[0] - x * d[1], -z * sin(g), on * d[1] + x * d[0])
    }
    fn pose(&self, z: f64, x: f64) -> Pose {
        Pose {
            p: self.spot(z, x),
            psi: self.psi,
            slope: self.slope,
            end: End::Lane(z),
        }
    }
    /// How near a line at `p` may come to another there.
    pub(super) fn near(&self, p: DVec3, usual: f64) -> f64 {
        let (d, g) = (dir(self.psi), self.slope.to_radians());
        let q = p - self.base;
        let (z, x) = ((q.x * d[0] + q.z * d[1]) / cos(g), q.z * d[0] - q.x * d[1]);
        let by = z > -PARTING && z < self.len + PARTING && x.abs() < 12.0;
        if by && (q.y + z * sin(g)).abs() < 3.0 {
            usual.min(ABREAST)
        } else {
            usual
        }
    }
}

/// Metres from one place to change over to the next: 100 near the top, 60 deep down (as the
/// user rode them on the yard).
pub fn every(depth: f64) -> f64 {
    100.0 - 40.0 * ((depth - 200.0) / 1000.0).clamp(0.0, 1.0)
}

impl Work<'_> {
    /// Lays lanes if this place is to have them and they fit.
    pub(super) fn road(&mut self, r: &mut Rng) {
        let wanted = match self.kind {
            Kind::Tunnels => true,
            Kind::Cavern => draws(self.places.seed, self.cell.id, 35).chance(IN_CAVERNS),
            _ => false,
        };
        if !wanted {
            return;
        }
        // Those first that most doors can reach at the usual slope.
        let mut beds: Vec<(usize, Bed)> = (0..self.set.roads * 40)
            .map(|_| self.bed(r))
            .map(|b| (self.promise(&b), b))
            .filter(|b| b.0 > 2)
            .collect();
        beds.sort_by_key(|b| std::cmp::Reverse(b.0));
        let clear = beds.iter().filter(|b| self.bed_clear(&b.1));
        let beds: Vec<Bed> = clear.take(self.set.roads).map(|b| b.1).collect();
        // The best of the first few that work: the more lanes, and the longer, the better.
        let axis = self.heart.psi;
        let mut best: Option<(f64, Bed, Laned)> = None;
        let mut worked = 0;
        for bed in beds {
            self.bed = Some(bed);
            if self.kind == Kind::Tunnels {
                // The tunnels run the way the lanes do.
                self.heart.psi = bed.psi;
            }
            let mut fits = false;
            for _ in 0..3 {
                self.lines.clear();
                self.lanes.clear();
                self.stops.clear();
                self.net = Net::new(self.cell.c);
                fits = self.lanes_on(&bed, r).is_some();
                if fits {
                    break;
                }
            }
            self.bed = None;
            let lines = std::mem::take(&mut self.lines);
            let lanes = std::mem::take(&mut self.lanes);
            let stops = std::mem::take(&mut self.stops);
            self.net = Net::new(self.cell.c);
            if fits {
                let long: f64 = lanes.iter().map(|l| l.to - l.from).sum();
                if best.as_ref().is_none_or(|b| long > b.0) {
                    best = Some((long, bed, (lines, lanes, stops)));
                }
                worked += 1;
                if worked == 4 {
                    break;
                }
            }
        }
        self.heart.psi = axis;
        if let Some((_, bed, (lines, lanes, stops))) = best {
            self.laned = Some(bed);
            if self.kind == Kind::Tunnels {
                self.heart.psi = bed.psi;
            }
            for l in lines {
                self.add(l);
            }
            (self.lanes, self.stops) = (lanes, stops);
        }
    }

    /// How many doors, of three each way at the most, have a spot on this stretch at the right
    /// height for the way there.
    fn promise(&self, bed: &Bed) -> usize {
        let mut n = [0, 0];
        for d in self.doors {
            let up = d.lower == self.cell.id;
            let reach = (0..=6).any(|i| {
                let z = i as f64 / 6.0 * (bed.len - BESIDE);
                let p = bed.spot(if up { z } else { bed.len - z }, 0.0);
                let (from, to) = if up { (d.at, p) } else { (p, d.at) };
                let fall = from.y - to.y;
                let crow = len2(from.x - to.x, from.z - to.z);
                let (least, most) = self.lens(fall.max(0.1));
                // Not straight back the way one came.
                let ahead = dir(if up { d.psi } else { bed.psi });
                let on = (to.x - from.x) * ahead[0] + (to.z - from.z) * ahead[1];
                (3.2..=48.0).contains(&fall)
                    && crow > 30.0
                    && crow + 8.0 < most
                    && crow + 330.0 > least
                    && on > -0.3 * crow
            });
            n[usize::from(up)] += usize::from(reach);
        }
        if n[0] < 2 || n[1] < 1 {
            return 0;
        }
        n[0].min(3) + n[1].min(3)
    }

    /// Whether a stretch lies in the place, wide enough and clear of the doors.
    fn bed_clear(&self, bed: &Bed) -> bool {
        let ends = (bed.pose(0.0, 0.0), bed.pose(bed.len, 0.0));
        [-APART, 0.0, APART].into_iter().all(|x| {
            let spots: Vec<Spot> = (0..=(bed.len / STEP) as usize)
                .map(|i| i as f64 * STEP)
                .map(|s| Spot {
                    p: bed.spot(s, x),
                    s,
                })
                .collect();
            self.clear(&spots, bed.len, &ends.0, &ends.1, 0.0)
        })
    }

    /// A straight through the place, any way about.
    fn bed(&self, r: &mut Rng) -> Bed {
        let h = &self.heart;
        let psi = r.range(0.0, TAU);
        let len = r.range(LONG.0, LONG.1);
        let mid = h.spot(r.range(-35.0, 35.0), r.range(-35.0, 35.0));
        let y = h.c.y + r.range(-0.3, 0.3) * self.cell.tall;
        let mut bed = Bed {
            base: DVec3::new(mid[0], y, mid[1]),
            psi,
            slope: self.slope,
            len,
        };
        bed.base = bed.spot(-0.5 * len, 0.0);
        bed
    }

    fn lanes_on(&mut self, bed: &Bed, r: &mut Rng) -> Option<()> {
        let own = |up: bool| {
            let mine = |d: &usize| {
                let door = &self.doors[*d];
                self.cell.id == if up { door.lower } else { door.upper }
            };
            (0..self.doors.len()).filter(mine).collect::<Vec<_>>()
        };
        // Doors from the left of the stretch to the right of it, so that every lane gets those
        // on its own side and none has to cross another.
        let across = |mut v: Vec<usize>| {
            let d = dir(bed.psi);
            let x = |i: &usize| {
                let q = self.doors[*i].at - bed.base;
                q.z * d[0] - q.x * d[1]
            };
            v.sort_by(|a, b| x(a).total_cmp(&x(b)));
            v
        };
        let (mut ins, mut outs) = (across(own(true)), across(own(false)));
        let side = r.sign();
        // The middle one runs nearly the whole way.
        let whole = ((0.0, 0.2 * bed.len), (0.8 * bed.len, bed.len));
        let middle = |v: &[usize]| {
            // The second from the far side, or the first of only two.
            let k = usize::from(v.len() > 2);
            if side > 0.0 {
                k
            } else {
                v.len() - 1 - k
            }
        };
        if ins.is_empty() || outs.len() < 2 {
            return None;
        }
        let firsts = (ins[middle(&ins)], outs[middle(&outs)]);
        let a = self.in_by_door(bed, 0.0, whole.0, &ins, Some(firsts.0), r)?;
        let b = self.out_by_door(bed, 0.0, whole.1, &outs, Some(firsts.1), r)?;
        self.lay_lane(0.0, a, b, (&mut ins, &mut outs))?;
        let mid = self.lanes[0];
        // One or two beside it: from a door if one is in reach, else out of the middle one; to a
        // door, else back into the middle one.
        let mut own_way = false;
        for side in [side, -side] {
            let x = side * APART;
            let (z0, z1) = (mid.at, mid.end());
            let soon = (z0, z0 + 0.4 * (z1 - z0 - BESIDE).max(0.0));
            let a = match self.in_by_door(bed, x, soon, &ins, None, r) {
                Some(a) => a,
                None => self.off_middle(bed, x)?,
            };
            // As late as it can, for the same reason.
            let first = a.z + BESIDE;
            let late = z1 - 0.4 * (z1 - first).max(0.0);
            let to_door = [(late, z1), (first, late)]
                .into_iter()
                .find_map(|span| self.out_by_door(bed, x, span, &outs, None, r));
            let (a, b) = match to_door {
                Some(b) => (a, b),
                None => {
                    let b = self.back_to_middle(x)?;
                    if b.z - a.z < 40.0 {
                        continue;
                    }
                    (a, b)
                }
            };
            let out = matches!(b.end, End::Door(_));
            if self.lay_lane(x, a, b, (&mut ins, &mut outs)).is_some() {
                own_way |= out;
            }
        }
        // The lane one is in at the end is to matter.
        if !own_way {
            return None;
        }
        self.changes(bed, r)
    }

    /// The beginning of a lane: from the first of these ways in, its own side's first, that
    /// comes onto it within these metres.
    fn in_by_door(
        &self,
        bed: &Bed,
        x: f64,
        span: (f64, f64),
        doors: &[usize],
        first: Option<usize>,
        r: &mut Rng,
    ) -> Option<Half> {
        let on = stations(bed, x, span);
        in_order(x, doors, first).into_iter().find_map(|d| {
            let l = self.join(&[self.door_pose(d)], &on, r)?;
            let End::Lane(z) = l.to else { return None };
            Some(Half {
                z,
                end: l.from,
                start: Some(l.start),
                pieces: l.pieces,
                len: l.len,
                winds: l.winds,
            })
        })
    }

    /// The end of a lane, likewise: to a way out.
    fn out_by_door(
        &self,
        bed: &Bed,
        x: f64,
        span: (f64, f64),
        doors: &[usize],
        first: Option<usize>,
        r: &mut Rng,
    ) -> Option<Half> {
        if span.1 < span.0 {
            return None;
        }
        let on = stations(bed, x, span);
        in_order(x, doors, first).into_iter().find_map(|d| {
            let l = self.join(&on, &[self.door_pose(d)], r)?;
            let End::Lane(z) = l.from else { return None };
            Some(Half {
                z,
                end: l.to,
                start: None,
                pieces: l.pieces,
                len: l.len,
                winds: l.winds,
            })
        })
    }

    /// The beginning of a lane that splits off the middle one, near where that begins.
    fn off_middle(&self, bed: &Bed, x: f64) -> Option<Half> {
        let mid = self.lanes[0];
        let z = mid.at + 8.0;
        (z + CHANGE < bed.len).then(|| Half {
            z: z + CHANGE,
            end: End::On(mid.line, mid.s(z)),
            start: Some(self.spot_on(mid.line, mid.s(z))),
            pieces: vec![Piece::Shift {
                len: CHANGE,
                across: x,
            }],
            len: CHANGE,
            winds: 0.0,
        })
    }

    /// The end of a lane that runs into the middle one, near where that ends.
    fn back_to_middle(&self, x: f64) -> Option<Half> {
        let mid = self.lanes[0];
        let z = mid.end() - 8.0 - CHANGE;
        (z > mid.at).then(|| Half {
            z,
            end: End::On(mid.line, mid.s(z + CHANGE)),
            start: None,
            pieces: vec![Piece::Shift {
                len: CHANGE,
                across: -x,
            }],
            len: CHANGE,
            winds: 0.0,
        })
    }

    /// The pose of a line `s` metres along it, on one of its straights.
    fn spot_on(&self, line: usize, s: f64) -> TurtleState {
        let host = &self.lines[line];
        let mut at = host.start;
        for p in &host.pieces {
            if at.s + p.len() >= s {
                at = Turtle::end(at, &Piece::Straight { len: s - at.s });
                break;
            }
            at = Turtle::end(at, p);
        }
        TurtleState { s: 0.0, ..at }
    }

    /// A beginning, so many metres of lane and an end, as one line.
    fn lay_lane(
        &mut self,
        x: f64,
        a: Half,
        b: Half,
        (ins, outs): (&mut Vec<usize>, &mut Vec<usize>),
    ) -> Option<()> {
        let start = a.start?;
        let along = b.z - a.z;
        let mut pieces = a.pieces;
        pieces.push(Piece::Straight { len: along });
        pieces.extend(&b.pieces);
        let samples = samples(start, &pieces);
        let len = a.len + along + b.len;
        let pose = |s: Option<&Sample>, end: End| {
            let f = s?.frame;
            Some(Pose {
                p: f.pos,
                psi: atan2(f.tangent.z, f.tangent.x),
                slope: -asin(f.tangent.y).to_degrees(),
                end,
            })
        };
        let r = Rough {
            moves: Vec::new(),
            from: pose(samples.first(), a.end)?,
            to: pose(samples.last(), b.end)?,
            len,
            winds: (a.winds * a.len + b.winds * b.len) / len,
            bit: None,
        };
        let line = self.judge(&r, pieces, start, samples, -self.slope.to_radians())?;
        self.lanes.push(Lane {
            line: self.lines.len(),
            x,
            from: a.len,
            to: a.len + along,
            at: a.z,
        });
        let own = |e: End| matches!(e, End::Door(_));
        self.add(Line {
            winds: r.winds,
            // Out of the middle one and back into it is no choice of where to go.
            change: !own(a.end) && !own(b.end),
            ..line
        });
        ins.retain(|&d| a.end != End::Door(d));
        outs.retain(|&d| b.end != End::Door(d));
        Some(())
    }

    /// The places to change over, the same for all lanes, and the lanes closed after them.
    fn changes(&mut self, bed: &Bed, r: &mut Rng) -> Option<()> {
        let step = every(-self.cell.c.y);
        // Neighbours, and from where to where one can change between them.
        let mut pairs: Vec<(usize, usize, f64, f64)> = Vec::new();
        for (i, a) in self.lanes.iter().enumerate() {
            for (j, b) in self.lanes.iter().enumerate() {
                let (z0, z1) = (
                    a.at.max(b.at) + QUIET,
                    a.end().min(b.end()) - CHANGE - QUIET,
                );
                if (b.x - a.x - APART).abs() < 0.1 && z1 >= z0 {
                    pairs.push((i, j, z0, z1));
                }
            }
        }
        let grid = |first: f64| {
            (0..8)
                .map(move |k| first + step * k as f64)
                .take_while(|z| *z < bed.len)
        };
        let mid = self.lanes[0];
        let on_it: Vec<f64> = self
            .switches(mid.line)
            .into_iter()
            .map(|(s, split)| s - mid.from + mid.at - if split { 0.0 } else { CHANGE })
            .collect();
        let here = |p: &(usize, usize, f64, f64), z: f64| {
            z >= p.2 && z <= p.3 && on_it.iter().all(|e| (z - e).abs() >= APART_ON_IT)
        };
        // Set out so that every two neighbours have one, and there are as many as can be.
        let score = |first: f64| {
            let of = |p| grid(first).filter(|&z| here(p, z)).count();
            let all: Vec<usize> = pairs.iter().map(of).collect();
            (
                all.iter().filter(|n| **n > 0).count(),
                all.iter().sum::<usize>(),
            )
        };
        let first = (0..(step / 4.0) as usize)
            .map(|i| 4.0 * i as f64)
            .max_by_key(|&f| score(f))?;
        if score(first).0 < pairs.len() || pairs.len() + 1 < self.lanes.len() {
            return None;
        }
        let spots: Vec<f64> = grid(first).collect();
        for (k, &z) in spots.iter().enumerate() {
            let now: Vec<_> = pairs.iter().filter(|p| here(p, z)).copied().collect();
            for &(i, j, ..) in &now {
                for (a, b) in [(i, j), (j, i)] {
                    let line = self.change(a, b, z)?;
                    self.add(line);
                }
            }
            // A lane is closed only where whoever is on it can leave it before, and come back
            // to it after, so its own way out is never lost.
            let next: Vec<_> = spots
                .get(k + 1)
                .map(|&z| pairs.iter().filter(|p| here(p, z)).copied().collect())
                .unwrap_or_default();
            let beside = |v: &[(usize, usize, f64, f64)], l: usize| -> Vec<usize> {
                v.iter()
                    .filter_map(|p| match l {
                        _ if l == p.0 => Some(p.1),
                        _ if l == p.1 => Some(p.0),
                        _ => None,
                    })
                    .collect()
            };
            let mut can: Vec<usize> = (0..self.lanes.len())
                .filter(|&l| {
                    let back = beside(&now, l).iter().any(|m| beside(&next, l).contains(m));
                    let ends = matches!(self.lines[self.lanes[l].line].to, End::On(..));
                    back || (ends && !beside(&now, l).is_empty())
                })
                .collect();
            if can.is_empty() {
                continue;
            }
            let shut = can.remove(r.below(can.len() as u64) as usize);
            let mut closed = vec![shut];
            // Deep down now and then two of three, both beside the one left open.
            let outer: Vec<usize> = can
                .iter()
                .copied()
                .filter(|&l| (self.lanes[l].x + self.lanes[shut].x).abs() < 0.1 && l != shut)
                .filter(|&l| self.lanes[l].x.abs() > 0.1)
                .collect();
            if let Some(&l) = outer.first() {
                if step < 75.0 && r.chance(0.5) {
                    closed.push(l);
                }
            }
            for l in closed {
                let lane = self.lanes[l];
                self.stops.push((lane.line, lane.s(z + STOPS_AT)));
            }
        }
        Some(())
    }

    /// The change from one lane to another at `z` along the stretch.
    fn change(&self, a: usize, b: usize, z: f64) -> Option<Line> {
        let (a, b) = (self.lanes[a], self.lanes[b]);
        let s = a.s(z);
        let start = self.spot_on(a.line, s);
        let pieces = vec![Piece::Shift {
            len: CHANGE,
            across: b.x - a.x,
        }];
        let samples = samples(start, &pieces);
        let v = speed_at(-start.pos.y);
        let bands = SpeedModel::default().integrate(&samples, Band { lo: v, hi: v }, 1.0);
        let end = bands.last()?;
        Some(Line {
            from: End::On(a.line, s),
            to: End::On(b.line, b.s(z + CHANGE)),
            pieces,
            start,
            way: laid(&samples, &bands, v),
            len: CHANGE,
            slope: self.slope,
            winds: 0.0,
            speed: (1.0, 1.0),
            ends: (end.lo, end.hi),
            highlight: None,
            small: Vec::new(),
            change: true,
        })
    }
}

/// Lines with their lanes and where those are closed.
type Laned = (Vec<Line>, Vec<Lane>, Vec<(usize, f64)>);

/// One end of a lane: the way onto it or off it, and where along the stretch that is.
struct Half {
    z: f64,
    end: End,
    start: Option<TurtleState>,
    pieces: Vec<Piece>,
    len: f64,
    winds: f64,
}

/// The spots of a lane every 10 m of a span.
fn stations(bed: &Bed, x: f64, (a, b): (f64, f64)) -> Vec<Pose> {
    let n = ((b - a) / 10.0) as usize;
    (0..=n).map(|i| bed.pose(a + 10.0 * i as f64, x)).collect()
}

/// Doors sorted from left to right: the one asked for first, else from the lane's own side.
fn in_order(x: f64, doors: &[usize], first: Option<usize>) -> Vec<usize> {
    let mut v = doors.to_vec();
    if x > 0.0 {
        v.reverse();
    }
    v.sort_by_key(|d| Some(*d) != first);
    v
}

/// These pieces from a start, spot by spot.
pub(super) fn samples(start: TurtleState, pieces: &[Piece]) -> Vec<Sample> {
    let mut out: Vec<Sample> = Vec::new();
    let mut at = start;
    for p in pieces {
        let (s, e) = Turtle::integrate(at, p);
        out.extend(s.into_iter().skip(usize::from(!out.is_empty())));
        at = e;
    }
    out
}
