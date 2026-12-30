//! Finding one line: the stops its kind of place makes for, a way by them, and which of the
//! ways found is the best.

use super::moves::SIDES;
use super::*;

/// The ring a shaft's lines wind in: which way about, and the bend they do it with.
/// (`own`: the speed there, where the place's bends are its own: the ring falls with the line.)
pub(super) fn ring(places: &Places, id: Id, shapes: &Shapes, own: Option<f64>) -> (f64, Shape) {
    let mut p = draws(places.seed, id, 34);
    let (hand, wide) = (p.sign(), p.range(21.0, 30.0));
    if let Some(v) = own {
        return (hand, Shape::new(wide, p.range(8.0, 36.0), v));
    }
    let shape = shapes.between(wide, wide + 4.0).last();
    (hand, *shape.unwrap_or(&shapes.all[0]))
}

impl Work<'_> {
    /// The spots a line of this kind of place makes for.
    pub(super) fn stops(&self, kind: Kind, from: &Pose, to: &Pose, r: &mut Rng) -> Vec<Stop> {
        let h = &self.heart;
        let mut out: Vec<Stop> = Vec::new();
        let lean = self.character.map(|c| c.lean);
        let onward = self.character.map_or(0.0, |c| c.onward);
        // Where a line comes from as it makes for the next spot.
        let mut last = [from.p.x, from.p.z];
        let stop = |at: [f64; 2], psi: f64, run: f64| Stop {
            at,
            psi,
            run,
            does: Vec::new(),
            bit: None,
            bend: None,
        };
        match kind {
            Kind::Cavern => {
                for _ in 0..1 + r.below(5) {
                    let (u, v) = loop {
                        let (u, v) = (r.range(-1.0, 1.0), r.range(-1.0, 1.0));
                        if u * u + v * v < 1.0 {
                            break (u * h.a, v * h.b);
                        }
                    };
                    let long = if lean == Some(Lean::Tight) { 0.45 } else { 0.8 };
                    let run = if r.chance(long) {
                        r.range(26.0, 60.0)
                    } else {
                        r.range(4.0, 26.0)
                    };
                    let mut does = Vec::new();
                    let laps = match lean {
                        Some(Lean::Tight) => 0.2,
                        Some(Lean::Wide | Lean::Weaving) => 0.06,
                        _ => 0.12,
                    };
                    if r.chance(laps) {
                        let (lo, hi) = self.small_radii();
                        let s = *self.pick(r, lo, hi);
                        does.push(Move::Turn(s, r.sign() * r.range(0.8, 2.1) * TAU));
                    } else if !self.figures.is_empty() && r.chance(0.75) {
                        does.push(self.figure(r));
                    }
                    let mut at = h.spot(u, v);
                    let mut psi = r.range(0.0, TAU);
                    if onward > 0.0 && r.chance(onward) {
                        psi = atan2(at[1] - last[1], at[0] - last[0]) + r.range(-0.7, 0.7);
                    }
                    if let [Move::Figure(..)] = does[..] {
                        // Its middle comes to the spot, not its beginning.
                        let end = self.after(([0.0; 2], psi), &does).0;
                        at = [at[0] - 0.5 * end[0], at[1] - 0.5 * end[1]];
                    }
                    last = at;
                    out.push(Stop {
                        does,
                        ..stop(at, psi, run)
                    });
                }
            }
            Kind::Chasm => {
                // Up and down the crack, along one wall or the other, and now and then straight
                // over it on a bridge.
                let mut way = r.sign();
                for _ in 0..1 + r.below(4) {
                    if r.chance(0.25) {
                        let side = r.sign();
                        let u = r.range(-0.6, 0.6) * h.a;
                        let psi = h.psi + side * 0.5 * PI + r.range(-0.3, 0.3);
                        let over = 2.0 * h.b + 8.0;
                        out.push(stop(h.spot(u, -side * (h.b + 4.0)), psi, over));
                        continue;
                    }
                    let run = r.range(0.9, 1.8) * h.a;
                    let u = -way * r.range(0.45, 0.55) * run;
                    let v = r.sign() * (h.b - r.range(3.5, 7.0));
                    let psi = h.psi + if way > 0.0 { 0.0 } else { PI };
                    out.push(stop(h.spot(u, v), psi, run));
                    if r.chance(0.8) {
                        way = -way;
                    }
                }
            }
            Kind::Shaft => {
                // Everyone winds round the same hole, the same way about, at the same width,
                // for as long as the height lasts that the ways there and back leave.
                let (hand, shape) = self.ring;
                let on = shape.wide * self.flat;
                let off = |p: &Pose| len2(p.p.x - h.c.x, p.p.z - h.c.z);
                let spare =
                    (from.p.y - to.p.y) / sin(self.slope.to_radians()) - off(from) - off(to);
                let laps = r.range(0.6, 1.25) * (spare / (TAU * shape.radius)).clamp(0.6, 5.0);
                let a = r.range(0.0, TAU);
                // (Straight on after it, for a switch: every other way in has to join this line.)
                let run = if self.wound {
                    (24.0, 90.0)
                } else {
                    (0.0, 34.0)
                };
                let laps = if self.wound { laps * 0.85 } else { laps };
                let (c, psi) = (dir(a), a + hand * 0.5 * PI);
                let (d, back) = (dir(psi), shape.lead * self.flat);
                let at = [
                    h.c.x + on * c[0] - back * d[0],
                    h.c.z + on * c[1] - back * d[1],
                ];
                out.push(Stop {
                    does: vec![Move::Turn(shape, hand * laps * TAU)],
                    bit: (laps > 1.4).then_some(Highlight::Spiral),
                    ..stop(at, psi, r.range(run.0, run.1))
                });
            }
            Kind::Tunnels => {
                // Long runs on one axis, out and back: two square corners join one to the
                // next, so a run lies as far over as its corners are wide.
                let mut way = r.sign();
                let mut over = r.range(-1.0, 1.0) * h.b;
                for _ in 0..1 + r.below(3) {
                    let run = r.range(80.0, 150.0);
                    let (lo, hi) = self.small_radii();
                    let bend = *self.pick(r, lo, hi);
                    let mut at = h.spot(-way * r.range(0.3, 0.5) * run, over);
                    let psi = h.psi + if way > 0.0 { 0.0 } else { PI };
                    // Beside a straight of a line laid before, if there is one to follow.
                    if !self.lines.is_empty() && r.chance(0.5) {
                        let l = &self.lines[r.below(self.lines.len() as u64) as usize];
                        let w = l.way[r.below(l.way.len() as u64) as usize];
                        let (d, e) = (dir(w.psi), r.sign() * r.range(4.9, 7.0));
                        if w.after > 45.0 && cos(w.psi - psi) > 0.99 {
                            at = [w.at.x - e * d[1], w.at.z + e * d[0]];
                        }
                    }
                    let mut does = Vec::new();
                    let mut run = run;
                    if !self.figures.is_empty() && r.chance(0.4) {
                        does.push(self.figure(r));
                        run = r.range(24.0, 70.0);
                    }
                    out.push(Stop {
                        bend: Some(bend),
                        does,
                        ..stop(at, psi, run)
                    });
                    way = -way;
                    let next = 2.0 * (bend.wide + bend.lead) + r.range(1.0, 14.0);
                    over += if over > 0.0 { -next } else { next };
                }
            }
        }
        out
    }

    /// The stop at which a line does a highlight, with its middle somewhere in the cave. The
    /// sizes are those the user rode (`crate::twists`), wider where carts are faster.
    pub(super) fn special(&self, b: Highlight, r: &mut Rng) -> Option<Stop> {
        let k = speed_at(-self.cell.c.y) / 19.0;
        let hand = r.sign();
        let turn = |s: Shape, deg: f64| Move::Turn(s, hand * deg.to_radians());
        let does = match b {
            Highlight::Slalom => {
                // It weaves along a gentle curve, and has three to five of its bends: ridden
                // straight and whole it is as long as a cave.
                let (s, n) = (self.shapes.slalom, 3 + r.below(3) as usize);
                let round = r.range(8.0, 20.0);
                let side = |i: usize| if i.is_multiple_of(2) { 1.0 } else { -1.0 };
                let mut m = vec![turn(s, 35.0)];
                m.extend((1..=n).map(|i| turn(s, 70.0 * side(i) - round)));
                m.push(turn(s, 35.0 * side(n + 1)));
                m
            }
            Highlight::Zigzag => {
                let s = self.shapes.zigzag;
                let mut m = Vec::new();
                let n = 3 + r.below(2);
                for i in 0..n {
                    m.push(turn(s, if i % 2 == 0 { 180.0 } else { -180.0 }));
                    if i + 1 < n {
                        m.push(Move::Run(20.0));
                    }
                }
                m
            }
            Highlight::Knot => {
                let s = self.shapes.knot;
                vec![
                    Move::Run(28.0 * k),
                    turn(s, 270.0),
                    Move::Run(56.0 * k),
                    turn(s, -270.0),
                    Move::Run(28.0 * k),
                ]
            }
            Highlight::Spiral => {
                let s = self.shapes.spirals[r.below(3) as usize];
                vec![turn(s, r.range(1.6, 2.2) * 360.0)]
            }
            Highlight::Plunge => vec![Move::Fall(r.below(2) as usize), Move::Run(12.0)],
            Highlight::Corkscrew => {
                vec![Move::Fall(0), turn(self.shapes.cork, 720.0)]
            }
            Highlight::Hump => vec![Move::Fall(2)],
            Highlight::Jump => vec![Move::Fall(3)],
        };
        let fits = |m: &Move| !matches!(m, Move::Turn(s, a) if a.abs() < s.least);
        if !does.iter().all(fits) {
            return None;
        }
        // A straight before it and one after, where a switch has room.
        let does: Vec<Move> = [Move::Run(SEAT + 8.0)].into_iter().chain(does).collect();
        // Across a chasm, from rock to rock; a zigzag's straights along the cave, the rest any
        // way.
        let h = &self.heart;
        let along = h.psi + if r.chance(0.5) { PI } else { 0.0 };
        let psi = match (self.kind, b) {
            (Kind::Chasm, _) => along + 0.5 * PI + r.range(-0.4, 0.4),
            (_, Highlight::Zigzag) => along,
            _ => r.range(0.0, TAU),
        };
        // The long slalom needs the middle, and so does what crosses a chasm.
        let (long, wide) = match (self.kind, b) {
            (Kind::Chasm, _) => (0.5, 0.2),
            (_, Highlight::Slalom) => (0.2, 0.3),
            _ => (0.5, 0.5),
        };
        let want = h.spot(r.range(-long, long) * h.a, r.range(-wide, wide) * h.b);
        let mut half = self
            .after(([0.0; 2], psi), &does[..does.len().div_ceil(2)])
            .0;
        if let Some(Move::Fall(i)) = does.last() {
            let (on, d) = (self.shapes.falls[*i].middle() * self.flat, dir(psi));
            half = [half[0] + on * d[0], half[1] + on * d[1]];
        }
        Some(Stop {
            at: [want[0] - half[0], want[1] - half[1]],
            psi,
            run: r.range(SEAT, SEAT + 20.0),
            does,
            bit: Some(b),
            bend: None,
        })
    }

    /// One of the place's own figures, either way about.
    fn figure(&self, r: &mut Rng) -> Move {
        let i = r.below(self.figures.len() as u64) as usize;
        Move::Figure(i, r.sign())
    }

    /// A bend of these radii; where a place has its own, now and then one of any size, which
    /// finds a way where the others do not fit.
    pub(super) fn bend(&self, r: &mut Rng, (lo, hi): (f64, f64)) -> &Shape {
        if self.character.is_some() && r.chance(0.2) {
            return self.pick(r, 11.0, 40.0);
        }
        self.pick(r, lo, hi)
    }

    pub(super) fn pick(&self, r: &mut Rng, lo: f64, hi: f64) -> &Shape {
        let v = self.shapes.between(lo, hi);
        &v[r.below(v.len() as u64) as usize]
    }

    /// One try at a line from a way in to a way out, by way of the kind's stops.
    pub(super) fn wander(
        &self,
        (from, heads): (&Pose, &[Gate; 2]),
        (to, tails): (&Pose, &[Gate; 2]),
        kind: Kind,
        want: Option<Highlight>,
        r: &mut Rng,
    ) -> Option<Rough> {
        let mut stops = self.stops(kind, from, to, r);
        if let Some(b) = want {
            // It takes the place of some of the winding, and comes first: further along,
            // most riders have turned off before it; and a cart out of a plunge has the rest of
            // the line to come back to its usual speed.
            stops.truncate(r.below(3) as usize);
            stops.insert(0, self.special(b, r)?);
        }
        self.by_way_of(
            (from, heads),
            (to, tails),
            &stops,
            (kind, want.is_some()),
            r,
        )
    }

    /// A line by way of these stops. (`special`: the first of them does a highlight.)
    fn by_way_of(
        &self,
        (from, heads): (&Pose, &[Gate; 2]),
        (to, tails): (&Pose, &[Gate; 2]),
        stops: &[Stop],
        (kind, special): (Kind, bool),
        r: &mut Rng,
    ) -> Option<Rough> {
        let (drop, dropped) = stops.iter().fold((0.0, 0.0), |a, s| {
            let b = self.dropped(&s.does);
            (a.0 + b.0, a.1 + b.1)
        });
        let fall = from.p.y - to.p.y - drop;
        if fall <= 0.0 {
            return None;
        }
        let (least, mut most) = self.lens(fall);
        if stops.iter().any(|s| plunges(&s.does)) {
            // What a plunge took of the height, the rest may be flatter by.
            most = fall / sin((self.slope - 1.4).to_radians());
        }
        let (least, most) = (least + dropped, most + dropped);
        let radii = self.habit(kind).1;
        // From and to a switch there is a side to choose.
        let mut side = |end: End| matches!(end, End::On(..)) && r.sign() > 0.0;
        let head = &heads[usize::from(side(from.end))];
        let tail = &tails[usize::from(side(to.end))];
        let (mut at, mut ahead) = (head.at, head.dir);
        let mut len = head.len + tail.len;
        // Too long already as the crow flies.
        if special {
            let (mut p, mut crow) = (at.0, len);
            for s in stops {
                let end = self.after((s.at, s.psi), &s.does).0;
                crow += len2(s.at[0] - p[0], s.at[1] - p[1]) + self.len_of(&s.does);
                p = end;
            }
            if crow + len2(tail.at.0[0] - p[0], tail.at.0[1] - p[1]) > most {
                return None;
            }
        }
        let mut moves = Vec::with_capacity(4 + 3 * (stops.len() + 1) + 8);
        moves.extend(head.moves);
        let mut bit = None;
        let mut fast = false;
        for i in 0..=stops.len() {
            let (q, there, run) = match stops.get(i) {
                Some(s) => ((s.at, s.psi), dir(s.psi), s.run),
                None => (tail.at, tail.dir, 0.0),
            };
            // Wide bends for a cart that comes out of a plunge.
            let radii = if fast {
                (radii.0.max(25.0), radii.1.max(46.0))
            } else {
                radii
            };
            // The bend asked for joins two stops; to and from the doors any will do.
            let asked = stops.get(i).filter(|_| i > 0).and_then(|s| s.bend);
            let (a, b) = (
                asked.unwrap_or(*self.bend(r, radii)),
                asked.unwrap_or(*self.bend(r, radii)),
            );
            let way = Way::new((at, ahead), &a, (q, there), &b, self.flat);
            // Too long whichever way it bends. (What is drawn for it is drawn all the same.)
            if len + way.least() > most {
                if SIDES
                    .into_iter()
                    .any(|(sa, sb)| way.by(sa, sb, f64::INFINITY).is_some())
                    && !r.chance(0.65)
                {
                    r.next_u64();
                }
                return None;
            }
            let mut found: Vec<_> = SIDES
                .into_iter()
                .filter_map(|(sa, sb)| {
                    let w = way.by(sa, sb, f64::INFINITY)?;
                    Some((a.len(w.0) + w.1 + b.len(w.2), (sa * w.0, w.1, sb * w.2)))
                })
                .collect();
            if found.is_empty() {
                return None;
            }
            found.sort_by(|x, y| x.0.total_cmp(&y.0));
            let k = if r.chance(0.65) {
                0
            } else {
                r.below(found.len() as u64) as usize
            };
            len += found[k].0;
            let (first, straight, last) = found[k].1;
            moves.extend([
                Move::Turn(a, first),
                Move::Run(straight),
                Move::Turn(b, last),
            ]);
            (at, ahead) = (q, there);
            if let Some(s) = stops.get(i).filter(|s| !s.does.is_empty()) {
                let long = self.len_of(&s.does);
                // A special one begins with the straight for a switch.
                let lead = match (special, s.does[0]) {
                    (true, Move::Run(l)) => l,
                    _ => 0.0,
                };
                // (The line's last moves are in its length already.)
                let here = len - tail.len;
                bit = bit.or(s.bit.map(|b| (b, here + lead, here + long)));
                fast |= plunges(&s.does);
                len += long;
                at = self.after(at, &s.does);
                ahead = dir(at.1);
                moves.extend(&s.does);
            }
            if run > 0.0 {
                moves.push(Move::Run(run / self.flat));
                len += run / self.flat;
                at.0 = [at.0[0] + run * ahead[0], at.0[1] + run * ahead[1]];
            }
            if len > most {
                return None;
            }
        }
        moves.extend(tail.moves);
        (len >= least).then(|| Rough {
            winds: self.winds_of(&moves, len),
            moves,
            from: *from,
            to: *to,
            len,
            bit,
        })
    }

    /// How much of a way follows the pattern of its kind of place, 0 to 1: along the one axis
    /// of a tunnel ground; along a chasm and between its walls; round a shaft's ring; inside a
    /// cavern.
    pub(super) fn grain(&self, spots: &[Spot]) -> f64 {
        let h = &self.heart;
        let (d, ring) = (dir(h.psi), self.ring.1.wide * self.flat);
        let fits = spots.windows(2).filter(|w| {
            let (p, q) = (w[0].p, w[1].p);
            let (x, z) = (q.x - p.x, q.z - p.z);
            let along = (x * d[1] - z * d[0]).abs() < 0.2 * len2(x, z);
            let (dx, dz) = (p.x - h.c.x, p.z - h.c.z);
            match self.kind {
                Kind::Tunnels => along,
                // In the crack itself, by a wall or over it, not beside it in the rock.
                Kind::Chasm => {
                    (dx * d[0] + dz * d[1]).abs() < h.a
                        && (dz * d[0] - dx * d[1]).abs() < h.b
                        && (p.y - h.c.y).abs() < h.h
                }
                Kind::Shaft => (len2(dx, dz) - ring).abs() < 6.0,
                Kind::Cavern => h.holds(p),
            }
        });
        fits.count() as f64 / spots.len().max(2) as f64
    }

    /// How good a stranger's line is to ride and to build on.
    pub(super) fn worth(&self, r: &Rough, spots: &[Spot]) -> f64 {
        let aim = self.habit(self.kind).0;
        let mut score = -(r.winds - aim).abs() / 350.0;
        let pattern = match self.kind {
            Kind::Cavern => 1.0,
            Kind::Chasm => 14.0,
            _ => 6.0,
        };
        score += pattern * self.grain(spots);
        // A long stay in the cave, and no long stretch out of it.
        let (mut stay, mut out, mut best, mut worst) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for w in spots {
            if self.heart.holds(w.p) {
                stay += STEP;
                out = 0.0;
            } else {
                out += STEP;
                stay = 0.0;
            }
            best = best.max(stay);
            worst = worst.max(out);
        }
        if self.kind != Kind::Tunnels {
            score += (best / 160.0).min(1.0) * 1.2 - ((worst - 240.0) / 100.0).max(0.0);
        }
        // Straights a switch can stand on.
        let seats = r
            .moves
            .iter()
            .map(|m| {
                if let Move::Run(l) = m {
                    (l / 24.0).floor().min(3.0)
                } else {
                    0.0
                }
            })
            .sum::<f64>();
        score += 0.3 * seats.min(9.0);
        // Its own figures, each once.
        let mut own: Vec<usize> = r
            .moves
            .iter()
            .filter_map(|m| match m {
                Move::Figure(i, _) => Some(*i),
                _ => None,
            })
            .collect();
        own.sort_unstable();
        own.dedup();
        score += 0.8 * own.len().min(3) as f64;
        // A highlight is there to be seen: in the open, not in the rock beside it.
        if let Some((_, a, b)) = r.bit {
            let on = |w: &&Spot| w.s >= a && w.s <= b;
            let open = |w: &&Spot| self.heart.holds(w.p);
            let (all, seen) = (
                spots.iter().filter(on).count(),
                spots.iter().filter(on).filter(open).count(),
            );
            score += 3.0 * seen as f64 / all.max(1) as f64;
        }
        if self.kind == Kind::Shaft {
            // Half a turn from whoever winds down already.
            let here = |p: DVec3| len2(p.x - self.heart.c.x, p.z - self.heart.c.z) < 40.0;
            for l in &self.lines {
                let mut gaps: Vec<f64> = Vec::new();
                for w in spots.iter().filter(|w| here(w.p)).step_by(4) {
                    let near = l
                        .way
                        .iter()
                        .filter(|o| len2(o.at.x - w.p.x, o.at.z - w.p.z) < 5.0)
                        .map(|o| (o.at.y - w.p.y).abs())
                        .fold(f64::INFINITY, f64::min);
                    if near.is_finite() {
                        gaps.push(near);
                    }
                }
                score += (gaps.len() as f64 / 12.0).min(1.5);
            }
        }
        score
    }

    pub(super) fn through(
        &self,
        from: &Pose,
        to: &Pose,
        kind: Kind,
        want: Option<Highlight>,
        r: &mut Rng,
    ) -> Option<Line> {
        let mut good: Vec<(f64, Rough)> = Vec::new();
        // Few ways round a ring come out at the right length, so a shaft looks at more, and
        // only at those near the usual slope: steeper ones ride too fast to be kept.
        let ring = kind == Kind::Shaft;
        let picky = matches!(self.kind, Kind::Shaft | Kind::Chasm);
        let steepest = sin((self.slope + 0.8).to_radians());
        let (heads, tails) = (self.leaving(from), self.coming(to));
        let mut spots = Vec::new();
        for _ in 0..self.set.tries * if picky && want.is_none() { 5 } else { 1 } {
            let Some(w) = self.wander((from, &heads), (to, &tails), kind, want, r) else {
                continue;
            };
            if ring && (from.p.y - to.p.y) / w.len > steepest {
                continue;
            }
            if self.way_clear(&w, &mut spots) {
                good.push((self.worth(&w, &spots) - self.stacked(&spots), w));
                if good.len() >= self.set.keep * if kind == Kind::Chasm { 4 } else { 1 } {
                    break;
                }
            }
        }
        good.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.first(&good, r)
    }
}
