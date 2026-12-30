//! A way found becomes a line: the game's own pieces, ending where they should, and the speed
//! on them near the usual.

use super::apart::{BESIDE, DEEP};
use super::*;
use crate::supports::astride::has_room;
use crate::track::Frame;

/// What a line with a plunge may pull, degrees, and press, times the weight; and how fast over
/// the usual speed a line may end, or be where a way out leaves it.
const PULL_MOST: f64 = 46.0;
const PRESS_MOST: f64 = 4.6;
/// The spots of a line, every [`STEP`] metres.
pub(super) fn laid(samples: &[Sample], bands: &[Band], u: f64) -> Vec<Laid> {
    let bent = |s: &Sample| s.frame.curvature.length_squared() > 1e-12;
    let every = (STEP / crate::SAMPLE_SPACING) as usize;
    let mut way: Vec<Laid> = Vec::new();
    let mut last_bent = 0.0;
    for (i, s) in samples.iter().enumerate() {
        if bent(s) {
            last_bent = s.s;
        }
        if i % every == 0 {
            let t = s.frame.tangent;
            way.push(Laid {
                at: s.frame.pos,
                psi: atan2(t.z, t.x),
                s: s.s,
                before: s.s - last_bent,
                after: 0.0,
                fast: bands[i].hi / u,
                slope: -asin(t.y).to_degrees(),
            });
        }
    }
    let (mut next_bent, mut j) = (samples.last().map_or(0.0, |s| s.s), way.len());
    for (i, s) in samples.iter().enumerate().rev() {
        if bent(s) {
            next_bent = s.s;
        }
        if i % every == 0 {
            j -= 1;
            way[j].after = next_bent - s.s;
        }
    }
    way
}

/// Whether every piece the cart flies off is cleared by one a tenth slower than the slowest
/// that never brakes, and lands one an eighth faster than the fastest before the piece ends.
fn flights_fit(pieces: &[Piece], samples: &[Sample], bands: &[Band]) -> bool {
    let model = SpeedModel::default();
    let mut s0 = 0.0;
    pieces.iter().all(|p| {
        let from = s0;
        s0 += p.len();
        if !p.is_airtime() {
            return true;
        }
        let i0 = samples.partition_point(|s| s.s < from - 1e-6);
        let i1 = samples.partition_point(|s| s.s <= s0 + 1e-6);
        let (own, bands) = (&samples[i0..i1], &bands[i0..i1]);
        let gap = p.gap_span().map(|(a, b)| (from + a, from + b));
        let lip = gap.map(|(a, _)| own.partition_point(|s| s.s < a - 1e-9));
        let flies = |v: &dyn Fn(usize) -> f64| {
            let i = match (first_lift_off(&model, own, v), lip) {
                (Some(i), Some(j)) => i.min(j),
                (i, j) => i.or(j)?,
            };
            Some(simulate_flight(model.gravity, own, i, v(i)).map_or(f64::INFINITY, |f| f.s_land))
        };
        let slow = flies(&|i| 0.9 * bands[i].lo);
        let fast = flies(&|i| FAST * bands[i].hi);
        gap.is_none_or(|(_, b)| slow.is_some_and(|s| s > b + 0.5))
            && fast.is_some_and(|s| s < s0 - 4.0)
    })
}

/// So many metres on end over a lap of its own a line may be without room for a frame: a bridge
/// gets over them.
const BRIDGED: f64 = 8.0;

/// Whether a line that runs along over itself leaves room there for what is to hold the upper lap:
/// frames that stand astride the lower one. (Height alone does not say so. Two laps of a steeply
/// banked spiral 6.6 m over one another are 3.7 m apart as they lean: no timber for the upper one
/// kept out of the lower one's way, and nothing held it. Mine 87, place 0,1,1.)
fn laps_fit(samples: &[Sample]) -> bool {
    let every = (STEP / crate::SAMPLE_SPACING) as usize;
    let some: Vec<Frame> = samples.iter().step_by(every).map(|s| s.frame).collect();
    let skip = (25.0 / STEP) as usize;
    let mut without = 0.0;
    some.iter().enumerate().all(|(i, f)| {
        let on = some.get(i + skip..).unwrap_or_default();
        let off = |g: &Frame| len2(f.pos.x - g.pos.x, f.pos.z - g.pos.z);
        let down = |g: &Frame| f.pos.y - g.pos.y;
        let over = on.iter().any(|g| {
            let along = g.tangent.dot(f.tangent) > 0.8;
            along && (0.5 * OVER..LEGS).contains(&down(g)) && off(g) < BESIDE
        });
        let fits = !over || {
            let near = on.iter().filter(|g| down(g) < DEEP && off(g) < 12.0);
            has_room(f, &near.copied().collect::<Vec<_>>(), STEP)
        };
        without = if fits { 0.0 } else { without + STEP };
        without <= BRIDGED
    })
}
/// A lower lap this far down is out of the legs' reach, metres.
const LEGS: f64 = 16.0;

/// The least a cart may weigh on a bend that falls away under it, as a share of its weight.
const LIGHT: f64 = 0.3;
/// How far from the usual a cart that never leans may be at the end of a line, as a share: the
/// next place gets it from there.
const SLOW: f64 = 0.86;

impl Work<'_> {
    /// Whether a line whose bends change on the way keeps the cart on the rails and hands it on
    /// at about its usual speed: what [`Self::judge`] asks of a line with a plunge.
    fn rides(&self, pieces: &[Piece], samples: &[Sample], bands: &[Band]) -> bool {
        let model = SpeedModel::default();
        let mut s0 = 0.0;
        let bends = pieces.iter().all(|p| {
            let from = s0;
            s0 += p.len();
            if !matches!(p, Piece::Sweep { .. } | Piece::Bend { .. }) {
                return true;
            }
            let i0 = samples.partition_point(|s| s.s < from - 1e-6);
            let i1 = samples.partition_point(|s| s.s <= s0 + 1e-6);
            let own = samples[i0..i1].iter().zip(&bands[i0..i1]);
            // (Flatter than the line, and the line as laid less steep than was reckoned: uphill.)
            let falls = samples[i0..i1].iter().all(|s| s.frame.tangent.y < 0.0);
            falls
                && own.step_by(4).all(|(s, b)| {
                    let press = -model.specific_force(&s.frame, FAST * b.hi).1 / model.gravity;
                    model.tilt(&s.frame, b.hi).to_degrees() <= PULL_MOST
                        && press > LIGHT
                        && press < PRESS_MOST
                })
        });
        let (Some(end), Some(last)) = (bands.last(), samples.last()) else {
            return false;
        };
        let u = speed_at(-last.frame.pos.y);
        bends && end.hi <= FAST * u && end.lo >= SLOW * u
    }

    /// The moves as the game's own pieces, at a slope.
    pub(super) fn pieces(&self, r: &Rough, moves: &[Move], pitch: f64) -> Vec<Piece> {
        let mut pieces: Vec<Piece> = Vec::new();
        let mut slopes = [
            pitch + r.from.slope.to_radians(),
            -r.to.slope.to_radians() - pitch,
        ]
        .into_iter();
        for m in moves {
            match *m {
                Move::Run(l) => match pieces.last_mut() {
                    Some(Piece::Straight { len }) => *len += l,
                    _ if l > 1e-6 => pieces.push(Piece::Straight { len: l }),
                    _ => {}
                },
                Move::Turn(s, a) => pieces.push(s.piece(-a)),
                Move::Fork(s) => pieces.push(self.shapes.fork.piece(-s)),
                Move::Fall(i) => pieces.push(self.shapes.falls[i].piece(-pitch)),
                Move::Figure(i, hand) => pieces.extend(self.figures[i].laid(hand)),
                Move::Slope => pieces.push(Piece::Grade {
                    len: EASE,
                    pitch_delta: slopes.next().unwrap_or(0.0),
                }),
            }
        }
        pieces
    }

    /// The first of the ways found, the best first, that can be laid: if places have figures,
    /// with bends that tighten or open if that can be, else as it was found.
    pub(super) fn first(&self, good: &[(f64, Rough)], r: &mut Rng) -> Option<Line> {
        let changing = self.set.vary.figures && self.bed.is_none();
        good.iter().enumerate().find_map(|(i, (_, w))| {
            // (Only the best few: where those do not fit, the rest seldom do, and it takes time.)
            let tries = if changing && i < 5 { 2 } else { 0 };
            let first = (0..tries).find_map(|_| self.lay(&self.changed(w, r)));
            first.or_else(|| self.lay(w))
        })
    }

    /// The same way with most of its bends tightening or opening. It ends a little beside the
    /// goal then, which [`Self::lay`] makes good.
    fn changed(&self, w: &Rough, r: &mut Rng) -> Rough {
        let mut moves = w.moves.clone();
        for m in &mut moves {
            if let Move::Turn(s, a) = m {
                let (much, hand) = (r.range(0.15, 0.42), r.sign());
                if r.chance(0.75) {
                    *s = s.changing(*a, hand * much);
                }
            }
        }
        // (Such a bend is not quite as long as the plain one: what lies behind it moves.)
        let now = |s: f64| self.moved(s, &w.moves, &moves);
        Rough {
            len: w.len + self.len_of(&moves) - self.len_of(&w.moves),
            bit: w.bit.map(|(b, x, y)| (b, now(x), now(y))),
            moves,
            ..w.clone()
        }
    }

    /// The way in the game's own pieces, ending where it should: its slope and two of its
    /// measures take up what the search left over (two straights that do not run the same
    /// way, or a straight and how far the first bend turns, which the last makes good).
    pub(super) fn lay(&self, r: &Rough) -> Option<Line> {
        #[derive(Clone, Copy)]
        enum Give {
            Run(usize),
            Swing(usize, usize),
        }
        let start = TurtleState::new(
            r.from.p,
            -std::f64::consts::FRAC_PI_2 - r.from.psi,
            -r.from.slope.to_radians(),
        );
        let mut runs: Vec<(usize, f64)> = Vec::new();
        let mut turns: Vec<usize> = Vec::new();
        let mut h = r.from.psi;
        for (i, m) in r.moves.iter().enumerate() {
            match m {
                Move::Run(l) if *l > 1.5 => runs.push((i, h)),
                Move::Turn(_, a) => {
                    h += a;
                    turns.push(i);
                }
                Move::Fork(s) => h += s * self.shapes.fork.angle,
                Move::Figure(i, hand) => h += hand * self.figures[*i].end.1,
                _ => {}
            }
        }
        let mut pair = (0.0, 0, 0);
        for a in 0..runs.len() {
            for b in a + 1..runs.len() {
                let s = sin(runs[a].1 - runs[b].1).abs();
                if s > pair.0 {
                    pair = (s, runs[a].0, runs[b].0);
                }
            }
        }
        let gives = if pair.0 > 0.25 {
            [Give::Run(pair.1), Give::Run(pair.2)]
        } else {
            let (first, last) = (*turns.first()?, *turns.last()?);
            let run = runs.iter().find(|x| first < x.0 && x.0 < last)?;
            [Give::Run(run.0), Give::Swing(first, last)]
        };
        let give = |moves: &mut [Move], g: Give, d: f64| match g {
            Give::Run(i) => {
                if let Move::Run(l) = &mut moves[i] {
                    *l += d;
                }
            }
            Give::Swing(i, j) => {
                for (k, d) in [(i, d), (j, -d)] {
                    if let Move::Turn(_, a) = &mut moves[k] {
                        *a += d;
                    }
                }
            }
        };
        let fair = |moves: &[Move]| {
            moves.iter().all(|m| match m {
                Move::Run(l) => *l >= 0.0,
                Move::Turn(s, a) => a.abs() >= s.least,
                _ => true,
            })
        };
        let mut moves = r.moves.clone();
        let mut pitch = -asin(self.rest(r));
        for _ in 0..10 {
            let pieces = self.pieces(r, &moves, pitch);
            // Where each piece begins, and the last ends.
            let mut at = vec![start];
            for p in &pieces {
                at.push(Turtle::end(at[at.len() - 1], p));
            }
            let end = at[pieces.len()];
            let off = r.to.p - end.pos;
            if off.length() < 0.003 {
                let mut samples: Vec<Sample> = Vec::new();
                let mut at = start;
                for p in &pieces {
                    let (s, e) = Turtle::integrate(at, p);
                    samples.extend(s.into_iter().skip(usize::from(!samples.is_empty())));
                    at = e;
                }
                let bit = r.bit.map(|(b, x, y)| {
                    let now = |s: f64| self.moved(s, &r.moves, &moves);
                    (b, now(x), now(y))
                });
                return self.judge(&Rough { bit, ..r.clone() }, pieces, start, samples, pitch);
            }
            // How the end moves with each of the two, by trying.
            let mut cols = [[0.0; 2]; 2];
            for (col, g) in cols.iter_mut().zip(gives) {
                let step = if let Give::Run(_) = g { 0.05 } else { 1e-3 };
                let mut m = moves.clone();
                give(&mut m, g, step);
                if !fair(&m) {
                    return None;
                }
                // The same as before up to the first piece that is not.
                let new = self.pieces(r, &m, pitch);
                let same = new.iter().zip(&pieces).take_while(|(a, b)| a == b).count();
                let e = new[same..].iter().fold(at[same], Turtle::end).pos - end.pos;
                *col = [e.x / step, e.z / step];
            }
            pitch += off.y / end.s;
            let [a, b] = cols;
            let det = a[0] * b[1] - a[1] * b[0];
            if det.abs() < 1e-3 {
                return None;
            }
            give(&mut moves, gives[0], (off.x * b[1] - off.z * b[0]) / det);
            give(&mut moves, gives[1], (a[0] * off.z - a[1] * off.x) / det);
            if !fair(&moves) {
                return None;
            }
        }
        None
    }

    /// The laid line, if it is clear as laid and the speed on it is near the usual.
    pub(super) fn judge(
        &self,
        r: &Rough,
        pieces: Vec<Piece>,
        start: TurtleState,
        samples: Vec<Sample>,
        pitch: f64,
    ) -> Option<Line> {
        let len = samples.last()?.s;
        let u = 0.5 * (speed_at(-r.from.p.y) + speed_at(-r.to.p.y));
        let v0 = speed_at(-r.from.p.y);
        let bands = SpeedModel::default().integrate(&samples, Band { lo: v0, hi: v0 }, 1.0);
        let (mut slow, mut fast) = (0.0, 0.0);
        for (w, b) in samples.windows(2).zip(&bands) {
            let d = w[1].s - w[0].s;
            slow += d / b.lo.max(0.5);
            fast += d / b.hi.max(0.5);
        }
        let speed = (len / slow / u, len / fast / u);
        if !flights_fit(&pieces, &samples, &bands) {
            return None;
        }
        // A short link has no time to go wrong.
        let mut off = self.set.off * if len < 250.0 { 1.6 } else { 1.0 };
        let end = bands.last()?;
        if plunges(&r.moves) {
            // A plunge may raise its minute by 15 percent; but nobody is thrown out of the
            // bends after it, and the next place gets a cart at about its usual speed.
            off = off.max(0.14);
            let model = SpeedModel::default();
            let rough = samples.iter().zip(&bands).step_by(4).any(|(s, b)| {
                model.tilt(&s.frame, b.hi).to_degrees() > PULL_MOST
                    || -model.specific_force(&s.frame, b.hi).1 > PRESS_MOST * model.gravity
            });
            if rough || end.hi > FAST * speed_at(-r.to.p.y) {
                return None;
            }
        }
        if (self.set.vary.slopes || self.set.vary.figures) && !self.rides(&pieces, &samples, &bands)
        {
            return None;
        }
        if speed.0 < 1.0 - off || speed.1 > 1.0 + off {
            return None;
        }
        if !laps_fit(&samples) {
            return None;
        }
        let way = laid(&samples, &bands, u);
        let spots: Vec<Spot> = way.iter().map(|w| Spot { p: w.at, s: w.s }).collect();
        if !self.clear(&spots, len, &r.from, &r.to, 0.4) {
            return None;
        }
        Some(Line {
            from: r.from.end,
            to: r.to.end,
            pieces,
            start,
            way,
            len,
            slope: -pitch.to_degrees(),
            winds: self.winds_of(&r.moves, r.len),
            speed,
            ends: (end.lo, end.hi),
            highlight: r.bit,
            small: Vec::new(),
            change: false,
        })
    }
}
