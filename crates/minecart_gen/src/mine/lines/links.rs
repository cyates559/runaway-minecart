//! The links between the lines, which are the choices: where a switch can stand, and the lines
//! from one switch to another.

use super::moves::SIDES;
use super::*;

/// A link that has the right length, not yet looked at: a bend, a straight and a bend between
/// two ends.
struct Fit<'a> {
    ends: (&'a Pose, &'a Pose),
    gates: (&'a Gate, &'a Gate),
    bends: (Shape, Shape),
    /// How far the bends turn and, between them, how long the straight is.
    turns: (f64, f64, f64),
    len: f64,
}

impl Fit<'_> {
    fn rough(&self, work: &Work) -> Rough {
        let [m, n] = self.gates.0.moves;
        let [y, z] = self.gates.1.moves;
        let (first, straight, last) = self.turns;
        let moves = vec![
            m,
            n,
            Move::Turn(self.bends.0, first),
            Move::Run(straight),
            Move::Turn(self.bends.1, last),
            y,
            z,
        ];
        Rough {
            winds: work.winds_of(&moves, self.len),
            moves,
            from: *self.ends.0,
            to: *self.ends.1,
            len: self.len,
            bit: None,
        }
    }
}

impl Work<'_> {
    /// The spots of the lines where a switch can stand: to leave a line, or to join one.
    pub(super) fn seats(&self, leave: bool) -> Vec<Pose> {
        let mut out = Vec::new();
        for (l, line) in self.lines.iter().enumerate() {
            let taken = self.switches(l);
            let abreast = |s: f64| {
                self.lanes
                    .iter()
                    .any(|x| x.line == l && s > x.from - 10.0 && s < x.to + 10.0)
            };
            for w in line.way.iter().step_by(2) {
                let room = if leave { w.after } else { w.before };
                let edge = 32.0;
                if room < SEAT
                    || line.change
                    || abreast(w.s)
                    || (leave && w.fast > FAST)
                    || line.highlight.is_some_and(|(_, a, b)| w.s > a && w.s < b)
                    || w.s < edge
                    || w.s > line.len - edge
                    || taken.iter().any(|&(t, split)| {
                        let (merge, ties, splits) = self.set.apart;
                        let need = match (leave, split) {
                            (true, true) => splits,
                            (true, false) if w.s > t => merge,
                            (false, true) if w.s < t => merge,
                            _ => ties,
                        };
                        (t - w.s).abs() < need
                    })
                {
                    continue;
                }
                out.push(Pose {
                    p: w.at,
                    psi: w.psi,
                    slope: w.slope,
                    end: End::On(l, w.s),
                });
            }
        }
        out
    }

    /// Those of `seats` that stand in the longest stretch of a line without a split, if it is
    /// longer than `bare`, and not near its ends: a rider there has gone longest without a
    /// choice. `spent` are stretches (their line and beginning) where no link was found.
    pub(super) fn barest(
        &self,
        seats: &[Pose],
        spent: &[(usize, f64)],
    ) -> Option<((usize, f64), Vec<Pose>)> {
        let mut gaps: Vec<(f64, usize, f64)> = Vec::new();
        for (l, line) in self.lines.iter().enumerate() {
            let mut at: Vec<f64> = self
                .switches(l)
                .into_iter()
                .filter(|x| x.1)
                .map(|x| x.0)
                .collect();
            at.extend([0.0, line.len]);
            at.sort_by(f64::total_cmp);
            gaps.extend(at.windows(2).map(|w| (w[1] - w[0], l, w[0])));
        }
        gaps.retain(|g| g.0 > self.set.bare && !spent.contains(&(g.1, g.2)));
        gaps.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        gaps.into_iter().find_map(|(long, l, from)| {
            let here: Vec<Pose> = seats
                .iter()
                .copied()
                .filter(|p| {
                    let edge = 0.2 * long;
                    matches!(p.end, End::On(m, s)
                        if m == l && s > from + edge && s < from + long - edge)
                })
                .collect();
            (!here.is_empty()).then_some(((l, from), here))
        })
    }

    /// Where the switches of a line stand, metres along it, and whether each is a split.
    pub(super) fn switches(&self, l: usize) -> Vec<(f64, bool)> {
        self.lines
            .iter()
            .flat_map(|x| [(x.from, true), (x.to, false)])
            .filter_map(|(e, split)| match e {
                End::On(m, s) if m == l => Some((s, split)),
                _ => None,
            })
            .collect()
    }

    /// A line with the place's highlight from one line to another.
    pub(super) fn detour(&self, want: Highlight, r: &mut Rng) -> Option<Line> {
        let (from, to) = (self.seats(true), self.seats(false));
        if from.is_empty() || to.is_empty() {
            return None;
        }
        let mut good: Vec<(f64, Rough)> = Vec::new();
        let mut spots = Vec::new();
        for _ in 0..self.set.tries {
            let f = &from[r.below(from.len() as u64) as usize];
            let t = &to[r.below(to.len() as u64) as usize];
            // Less height than this is too short a line, more one that takes the place over.
            if !(18.0..=70.0).contains(&(f.p.y - t.p.y)) {
                continue;
            }
            let (heads, tails) = (self.leaving(f), self.coming(t));
            let ends = ((f, &heads), (t, &tails));
            let Some(w) = self.wander(ends.0, ends.1, self.kind, Some(want), r) else {
                continue;
            };
            if self.way_clear(&w, &mut spots) {
                good.push((self.worth(&w, &spots) - self.stacked(&spots), w));
                if good.len() >= 8 {
                    break;
                }
            }
        }
        good.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.first(&good, r)
    }

    /// The best line from one of these poses to one of those: every pair is looked at, by a
    /// bend, a straight and a bend, with a lap if there is height to lose.
    pub(super) fn join(&self, from: &[Pose], to: &[Pose], r: &mut Rng) -> Option<Line> {
        let (aim, radii) = self.habit(self.kind);
        // (The ways to and from the lanes have little room.)
        let least = if self.bed.is_some() { 0.0 } else { radii.0 };
        let radii = match self.character {
            // (Half of them any bend: a wide one alone finds few ways.)
            Some(_) if self.bed.is_none() => radii,
            Some(_) => (12.0, radii.1.max(30.0)),
            None => (least.max(13.0), radii.1),
        };
        let mut fits: Vec<(u64, Fit)> = Vec::new();
        let linking = from.len().min(to.len()) > 1;
        // How much of a link must follow the pattern of the place. None of it round a shaft or
        // beside a chasm: what goes there is in the rock, and asking for it left a rider in a
        // shaft without a single choice. (Their middles stay free by `open_middle`.)
        let least = match self.kind {
            Kind::Chasm | Kind::Shaft => 0.0,
            _ => 0.2,
        };
        // Whole laps suit a tangle or a shaft, not straight tunnels.
        let winds = matches!(self.kind, Kind::Cavern | Kind::Shaft) || self.wound;
        let laps = if winds || self.bed.is_some() { 2 } else { 1 };
        // More tries for each pair where there are few pairs.
        let turns = (12_000 / (from.len() * to.len()).max(1)).clamp(3, 40);
        let heads: Vec<[Gate; 2]> = from.iter().map(|f| self.leaving(f)).collect();
        let tails: Vec<[Gate; 2]> = to.iter().map(|t| self.coming(t)).collect();
        for (f, heads) in from.iter().zip(&heads) {
            for (t, tails) in to.iter().zip(&tails) {
                let fall = f.p.y - t.p.y;
                if !(3.2..=48.0).contains(&fall) {
                    continue;
                }
                if let (End::On(a, s), End::On(b, u)) = (f.end, t.end) {
                    if a == b && u < s + 60.0 {
                        continue;
                    }
                }
                let (least, most) = self.lens(fall);
                if len2(f.p.x - t.p.x, f.p.z - t.p.z) > most {
                    continue;
                }
                for _ in 0..turns {
                    let mut side = || usize::from(r.sign() > 0.0);
                    let (head, tail) = (&heads[side()], &tails[side()]);
                    let fixed = head.len + tail.len;
                    let bends = (*self.bend(r, radii), *self.bend(r, radii));
                    let (a, b) = &bends;
                    let ways = Way::new((head.at, head.dir), a, (tail.at, tail.dir), b, self.flat);
                    for (sa, sb) in SIDES {
                        // (A straight longer than the whole line may be: no need to know more.)
                        let Some(w) = ways.by(sa, sb, most) else {
                            continue;
                        };
                        let once = fixed + a.len(w.0) + w.1 + b.len(w.2);
                        for lap in [0.0, TAU].into_iter().take(laps) {
                            let len = once + a.radius * lap;
                            if len < least || len > most {
                                continue;
                            }
                            let turns = (sa * (w.0 + lap), w.1, sb * w.2);
                            fits.push((
                                r.next_u64(),
                                Fit {
                                    ends: (f, t),
                                    gates: (head, tail),
                                    bends,
                                    turns,
                                    len,
                                },
                            ));
                        }
                    }
                }
            }
        }
        fits.sort_unstable_by_key(|x| x.0);
        let mut good: Vec<(f64, Rough)> = Vec::new();
        let mut spots = Vec::new();
        for (_, fit) in fits.iter().take(1500) {
            let w = fit.rough(self);
            if !self.way_clear(&w, &mut spots) {
                continue;
            }
            // A choice is worth more than the pattern, but not a line right across it.
            let grain = self.grain(&spots);
            if grain < least && linking {
                continue;
            }
            let other = !matches!((w.from.end, w.to.end), (End::On(a, _), End::On(b, _)) if a == b);
            let seat = w
                .moves
                .iter()
                .any(|m| matches!(m, Move::Run(l) if *l > 24.0));
            good.push((
                -(w.winds - aim).abs() / 600.0
                    + if other { 1.0 } else { 0.0 }
                    + if seat { 0.6 } else { 0.0 }
                    + 4.0 * grain
                    - self.stacked(&spots),
                w,
            ));
            if good.len() >= 16 {
                break;
            }
        }
        good.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.first(&good, r)
    }
}
