//! Small drops and humps in the straights nothing else needs, once every line is laid.

use super::*;

impl Work<'_> {
    /// Small drops and humps in the straights that are left, once every line is laid: a switch
    /// goes before them.
    pub(super) fn small(&mut self, r: &mut Rng) {
        for l in 0..self.lines.len() {
            let mut done = 0.0;
            while let Some((k, a, b)) = self.spare(l, done) {
                done = b;
                let line = &self.lines[l];
                let u = 0.5
                    * (speed_at(-line.way[0].at.y) + speed_at(-line.way[line.way.len() - 1].at.y));
                let near = line.way[(a / STEP) as usize + 1];
                let (v, slope) = (u * near.fast, near.slope);
                // A drop needs more room, so it comes first where there is enough.
                for what in [Small::Drop, Small::Hump] {
                    let Some(hop) = fitting(what, v, slope, b - a) else {
                        continue;
                    };
                    let at = a + r.range(0.0, 1.0) * (b - a - hop.on).min(12.0);
                    if let Some(new) = self.hopped(l, k, at, &hop, u) {
                        let more = hop.len - hop.on;
                        done = at + hop.len + 12.0;
                        self.lines[l] = new;
                        for x in self.lines.iter_mut() {
                            for e in [&mut x.from, &mut x.to] {
                                if let End::On(m, s) = e {
                                    if *m == l && *s > at {
                                        *s += more;
                                    }
                                }
                            }
                        }
                        for x in self.lanes.iter_mut().filter(|x| x.line == l && x.from > at) {
                            x.from += more;
                            x.to += more;
                        }
                        for x in self.stops.iter_mut().filter(|x| x.0 == l && x.1 > at) {
                            x.1 += more;
                        }
                        self.net = Net::new(self.cell.c);
                        for (i, x) in self.lines.iter().enumerate() {
                            self.net.add(i, &x.way);
                        }
                        break;
                    }
                }
            }
        }
    }

    /// The first stretch of straight from `done` on that nothing else on the line needs, and
    /// the piece it is on.
    pub(super) fn spare(&self, l: usize, done: f64) -> Option<(usize, f64, f64)> {
        let line = &self.lines[l];
        let end = |e: End| match e {
            End::On(..) => PARTING,
            _ => CALM,
        };
        let mut taken = vec![
            (0.0, done.max(end(line.from))),
            (line.len - end(line.to), line.len),
        ];
        // Beside a switch the two tracks are still near one another.
        taken.extend(self.switches(l).into_iter().map(|(s, split)| {
            if split {
                (s - CALM, s + PARTING)
            } else {
                (s - PARTING, s + CALM)
            }
        }));
        taken.extend(line.highlight.map(|(_, a, b)| (a, b + 10.0)));
        let own = self.lanes.iter().filter(|x| x.line == l);
        taken.extend(own.map(|x| (x.from - PARTING, x.to + PARTING)));
        taken.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut s0 = 0.0;
        for (k, p) in line.pieces.iter().enumerate() {
            let s1 = s0 + p.len();
            if let Piece::Straight { .. } = p {
                let mut a = s0 + 1.0;
                for &(x, y) in taken.iter().chain([&(s1 - 1.0, s1)]) {
                    if x.min(s1 - 1.0) - a >= 30.0 {
                        return Some((k, a, x.min(s1 - 1.0)));
                    }
                    a = a.max(y);
                }
            }
            s0 = s1;
        }
        None
    }

    /// A line with a small drop or hump at `at` in its piece `k`, if that is clear and keeps
    /// the wheels on.
    pub(super) fn hopped(&self, l: usize, k: usize, at: f64, hop: &Hop, u: f64) -> Option<Line> {
        let old = &self.lines[l];
        let s0: f64 = old.pieces[..k].iter().map(Piece::len).sum();
        let (before, after) = (at - s0, s0 + old.pieces[k].len() - at - hop.on);
        let mut pieces = old.pieces[..k].to_vec();
        pieces.push(Piece::Straight { len: before });
        pieces.extend(&hop.pieces);
        pieces.push(Piece::Straight { len: after });
        pieces.extend(&old.pieces[k + 1..]);
        let mut samples: Vec<Sample> = Vec::new();
        let mut turtle = old.start;
        for p in &pieces {
            let (s, e) = Turtle::integrate(turtle, p);
            samples.extend(s.into_iter().skip(usize::from(!samples.is_empty())));
            turtle = e;
        }
        let len = samples.last()?.s;
        let v0 = speed_at(-old.start.pos.y);
        let model = SpeedModel::default();
        let bands = model.integrate(&samples, Band { lo: v0, hi: v0 }, 1.0);
        let on = |s: f64| s >= at && s <= at + hop.len;
        let lifts = samples.iter().zip(&bands).any(|(s, b)| {
            on(s.s) && model.specific_force(&s.frame, FAST * b.hi).1 > -0.05 * model.gravity
        });
        let way = laid(&samples, &bands, u);
        let spots: Vec<Spot> = way
            .iter()
            .filter(|w| on(w.s))
            .map(|w| Spot { p: w.at, s: w.s })
            .collect();
        let clear = self.within(&spots, len, (old.from, old.to), 0.4)
            && !spots.iter().any(|w| {
                self.net.any(w.p, |m, i| {
                    let o = &self.lines[m].way[i];
                    len2(w.p.x - o.at.x, w.p.z - o.at.z) < NEAR - 0.4
                        && (w.p.y - o.at.y).abs() < OVER - 0.4
                        && (m != l || (o.s - w.s).abs() > 25.0)
                })
            });
        if lifts || !clear {
            return None;
        }
        let more = hop.len - hop.on;
        let moved = |(h, a, b): (Highlight, f64, f64)| {
            let d = if a > at { more } else { 0.0 };
            (h, a + d, b + d)
        };
        let mut small = old.small.clone();
        small.push((hop.what, at, at + hop.len));
        Some(Line {
            pieces,
            way,
            len,
            highlight: old.highlight.map(moved),
            small,
            ..old.clone()
        })
    }
}
