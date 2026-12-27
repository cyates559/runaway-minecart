//! More kinds of curve (round `same-curves`; the user, 2026-12-26: "the general vibe is a bit
//! repetetive, we get a lot of the same curves", "we could use more randomness like minecraft").
//!
//! Three ways, all on in the game since 27 December 2026 (the user rode them), each to be switched
//! off by itself:
//!
//! - **sizes**: every place draws the sizes and the banks of its bends for itself, and leans to
//!   a character of its own ([`Lean`]): tight and tangled, wide and fast, weaving, or anything.
//! - **slopes**: a bend may fall steeper than the track before it, or flatter, so the cart
//!   gathers speed into one and loses it in the next.
//! - **figures**: bends that change on the way and chains of them ([`Figure`]), every place
//!   its own few.
//!
//! All of it is drawn from the seed and the place, and laid as pieces of the game.

use glam::DVec3;

use super::places::{draws, Id, Kind};
use crate::maths::{settled, sin};
use crate::rng::Rng;
use crate::track::{sweep_spare, Piece, Turtle, TurtleState, EASE_LEN};

/// Which of the ways are on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vary {
    pub sizes: bool,
    pub slopes: bool,
    pub figures: bool,
}

impl Default for Vary {
    fn default() -> Self {
        Self::ALL
    }
}

impl Vary {
    pub const ALL: Vary = Vary {
        sizes: true,
        slopes: true,
        figures: true,
    };
    /// The curves as they were until 27 December 2026.
    pub const NONE: Vary = Vary {
        sizes: false,
        slopes: false,
        figures: false,
    };
    /// Only the ways named, with commas between them: `sizes`, `slopes`, `figures`, `all`, `none`.
    pub fn named(words: &str) -> Result<Vary, String> {
        let mut v = Vary::NONE;
        for w in words.split(',').filter(|w| !w.is_empty()) {
            match w {
                "sizes" => v.sizes = true,
                "slopes" => v.slopes = true,
                "figures" => v.figures = true,
                "all" => v = Vary::ALL,
                "none" => v = Vary::NONE,
                _ => return Err(format!("no way to vary the curves is called {w}")),
            }
        }
        Ok(v)
    }
}

/// What the bends of a place lean to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lean {
    /// Tight bends one after the other, with laps.
    Tight,
    /// Wide fast ones that turn less.
    Wide,
    /// Left and right in turns, never far round.
    Weaving,
    /// Anything.
    Mixed,
}

/// A place's character: its lean, the radii of its bends, how much of the usual winding it
/// aims at, and how often a line goes on roughly the way it is heading.
#[derive(Clone, Copy, Debug)]
pub struct Character {
    pub lean: Lean,
    pub radii: (f64, f64),
    pub winds: f64,
    pub onward: f64,
}

/// The tightest a bend may be, metres (the user rode turns to 8 m and found them fine).
const TIGHTEST: f64 = 8.5;
/// The bends drawn for a place.
const BENDS: usize = 36;
/// The figures drawn for a place.
const FIGURES: usize = 6;

impl Character {
    pub fn of(seed: u64, id: Id, kind: Kind) -> Character {
        let mut r = draws(seed, id, 80);
        let lean = match r.below(10) {
            0..=2 => Lean::Tight,
            3..=5 => Lean::Wide,
            6 | 7 => Lean::Weaving,
            _ => Lean::Mixed,
        };
        // What makes a chasm or a shaft one to look at is the way its lines run by the wall, and
        // few other bends fit that: they keep to the usual range, with any size in it.
        if let Some(radii) = match kind {
            Kind::Chasm => Some((14.0, 46.0)),
            Kind::Shaft => Some((14.0, 37.0)),
            _ => None,
        } {
            return Character {
                lean: Lean::Mixed,
                radii,
                winds: 1.0,
                onward: 0.0,
            };
        }
        // Straight tunnels stay a rest from the caves.
        let more = if kind == Kind::Tunnels { 1.5 } else { 1.0 };
        let (radii, winds, onward) = match lean {
            Lean::Tight => ((TIGHTEST, r.range(15.0, 20.0)), r.range(1.1, 1.4), 0.0),
            Lean::Wide => ((r.range(24.0, 30.0), r.range(55.0, 80.0)), 0.6, 0.5),
            Lean::Weaving => ((r.range(11.0, 14.0), r.range(28.0, 40.0)), 0.8, 0.9),
            Lean::Mixed => ((TIGHTEST, r.range(50.0, 80.0)), 1.0, 0.3),
        };
        Character {
            lean,
            radii: (radii.0 * more, radii.1 * more.min(80.0 / radii.1).max(1.0)),
            winds,
            onward,
        }
    }

    /// The radius, the pull (degrees) and the dip (degrees steeper) of each of a place's bends.
    pub fn bends(
        this: Option<&Character>,
        vary: Vary,
        seed: u64,
        id: Id,
        kind: Kind,
        usual: &[(f64, f64)],
    ) -> Vec<(f64, f64, f64)> {
        let mut r = draws(seed, id, 81);
        let mut out: Vec<(f64, f64, f64)> = match this {
            // (A few of any size beside its own: the ways to the doors have little room.)
            Some(c) => (0..BENDS + 12)
                .map(|i| {
                    let (lo, hi) = if i < BENDS { c.radii } else { (11.0, 40.0) };
                    let radius = lo * crate::maths::exp(r.unit() * crate::maths::ln(hi / lo));
                    (settled(radius), settled(r.range(3.0, 38.0)), 0.0)
                })
                .collect(),
            None => {
                let twice = if vary.slopes { 2 } else { 1 };
                let all = usual.iter().map(|&(a, b)| (a, b, 0.0));
                all.flat_map(|b| std::iter::repeat_n(b, twice)).collect()
            }
        };
        if vary.slopes {
            for b in &mut out {
                let even = match kind {
                    Kind::Chasm | Kind::Shaft => 0.5,
                    _ => 0.2,
                };
                b.2 = if r.chance(even) {
                    0.0
                } else if r.chance(0.5) {
                    settled(r.range(4.0, 12.0))
                } else {
                    settled(r.range(-6.0, -2.0))
                };
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }
}

/// A chain of pieces laid as one, the same from any heading: to the right as it is kept, or
/// mirrored.
#[derive(Clone, Debug)]
pub struct Figure {
    pub pieces: Vec<Piece>,
    pub len: f64,
    /// How far it turns in all, whichever way, radians.
    pub turns: f64,
    /// How much flatter than the track before it it gets, radians (0 or less).
    pub flattest: f64,
    /// For each metre of it: how far on, how far to the right, and how far deeper than the
    /// track before it would have come.
    way: Vec<[f64; 3]>,
    /// The same at its end, and how far the heading has turned there.
    pub end: ([f64; 3], f64),
}

/// What a bend of a figure is drawn from: radii at both ends, angle to the right (degrees), dip
/// (degrees).
type Bent = ((f64, f64), f64, f64);

/// The game's piece for a bend that changes, for a cart that comes at `v`: banked to leave
/// `pull` degrees to lean against. As much wider an angle as its eases need.
fn sweep((radii, deg, dip): Bent, pull: f64, v: f64) -> Piece {
    // A cart gathers speed where the track dips, and is banked for that.
    let v = v * (1.0 + 0.014 * dip);
    let side = settled(v * v / 9.81);
    let bank = |r: f64| {
        let full = crate::maths::atan(side / r).to_degrees();
        settled((full - pull).clamp(0.0, 64.0).to_radians())
    };
    let banks = (bank(radii.0), bank(radii.1));
    let ease = settled(EASE_LEN.max(banks.0.max(banks.1) * v / 100.0_f64.to_radians()));
    let mut angle = deg.abs().to_radians();
    while sweep_spare(radii, angle, banks, side, ease) < 1.0 {
        angle += 0.05;
    }
    Piece::Sweep {
        radii,
        angle: -deg.signum() * angle,
        banks,
        side,
        ease,
        dip: dip.to_radians(),
        // Enough metres for the slope to change without a jolt.
        ramp: settled(8.0 + 1.6 * dip.abs()),
    }
}

impl Figure {
    /// At a slope of `slope` degrees.
    fn new(pieces: Vec<Piece>, slope: f64) -> Figure {
        let pitch = -slope.to_radians();
        let mut at = TurtleState::new(DVec3::ZERO, 0.0, pitch);
        let (mut way, mut s0, mut next) = (Vec::new(), 0.0, 0.0);
        let (mut turns, mut flattest) = (0.0, 0.0_f64);
        let spot = |p: DVec3, s: f64| [settled(-p.z), settled(p.x), settled(-p.y + s * sin(pitch))];
        for p in &pieces {
            let (samples, end) = Turtle::integrate(at, p);
            for x in &samples {
                let s = s0 + x.s - samples[0].s;
                if s >= next - 1e-9 {
                    way.push(spot(x.frame.pos, s));
                    next += 1.0;
                }
            }
            s0 += p.len();
            if let Piece::Sweep { angle, dip, .. } = p {
                turns += angle.abs();
                flattest = flattest.min(*dip);
            }
            at = end;
        }
        let end = spot(at.pos, s0);
        way.push(end);
        Figure {
            len: s0,
            turns,
            flattest,
            way,
            end: (end, settled(-at.yaw)),
            pieces,
        }
    }

    /// Where it is `s` metres on, to the right as it is kept.
    pub fn at(&self, s: f64) -> [f64; 3] {
        if s >= self.len {
            return self.end.0;
        }
        let i = (s.max(0.0) as usize).min(self.way.len() - 2);
        let from = i as f64;
        let to = (from + 1.0).min(self.len);
        let t = ((s - from) / (to - from).max(1e-9)).clamp(0.0, 1.0);
        let (a, b) = (self.way[i], self.way[i + 1]);
        [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
    }

    /// Its pieces, to the right or mirrored.
    pub fn laid(&self, hand: f64) -> impl Iterator<Item = Piece> + '_ {
        self.pieces.iter().map(move |p| {
            let mut p = *p;
            if let Piece::Sweep { angle, .. } = &mut p {
                *angle *= hand;
            }
            p
        })
    }

    /// The figures of a place. `dips`: whether its bends may fall steeper or flatter.
    pub fn drawn(
        lean: Lean,
        kind: Kind,
        (v, slope): (f64, f64),
        dips: bool,
        r: &mut Rng,
    ) -> Vec<Figure> {
        // Wider where carts are faster, as the highlights are.
        let k = v / 19.0;
        let (lo, hi) = match lean {
            Lean::Tight => (9.0, 20.0),
            Lean::Wide => (22.0, 60.0),
            Lean::Weaving => (14.0, 36.0),
            Lean::Mixed => (9.5, 50.0),
        };
        let mut out = Vec::new();
        // Each sort once at the most: a place is not to repeat itself either.
        let mut sorts: Vec<u64> = match kind {
            Kind::Tunnels | Kind::Chasm => vec![2, 3, 5, 6],
            _ => (0..8).collect(),
        };
        while out.len() < FIGURES && !sorts.is_empty() {
            let sort = sorts.remove(r.below(sorts.len() as u64) as usize);
            let pull = r.range(8.0, 30.0);
            let dip = |a: f64, b: f64, r: &mut Rng| if dips { settled(r.range(a, b)) } else { 0.0 };
            let size = |a: f64, b: f64, r: &mut Rng| settled(k * (lo + (hi - lo) * r.range(a, b)));
            let near = |r: &mut Rng| settled(r.range(3.0, 14.0));
            let mut bends: Vec<(Bent, f64)> = Vec::new();
            match sort {
                // It tightens, to the end or nearly round.
                0 => {
                    let (a, b) = (size(0.6, 1.0, r), size(0.0, 0.3, r));
                    let d = dip(1.0, 6.0, r);
                    bends.push((((a, b), r.range(130.0, 320.0), d), 0.0));
                }
                // It opens.
                1 => {
                    let (a, b) = (size(0.0, 0.3, r), size(0.6, 1.0, r));
                    let d = dip(-4.0, 3.0, r);
                    bends.push((((a, b), r.range(130.0, 300.0), d), 0.0));
                }
                // A drop into a bend, and a flatter one back out of it.
                2 => {
                    let (a, b) = (size(0.2, 0.8, r), size(0.2, 0.8, r));
                    let (d, u) = (dip(8.0, 13.0, r), dip(-6.0, -3.0, r));
                    bends.push((((a, 0.85 * a), r.range(70.0, 170.0), d), near(r)));
                    bends.push((((b, b), r.range(-120.0, -45.0), u), 0.0));
                }
                // A sweeping S.
                3 => {
                    let (a, b) = (size(0.4, 1.0, r), size(0.4, 1.0, r));
                    let (c, deg) = (size(0.4, 1.0, r), r.range(45.0, 100.0));
                    let (d, e) = (dip(-4.0, 6.0, r), dip(-4.0, 6.0, r));
                    let back = r.range(60.0, 130.0);
                    bends.push((((a, c), deg, d), near(r)));
                    bends.push((((c, b), -back, e), 0.0));
                }
                // A spiral down that closes or opens like a funnel.
                4 => {
                    let (a, b) = (size(0.1, 0.5, r), size(0.4, 0.9, r));
                    let radii = if r.chance(0.5) { (a, b) } else { (b, a) };
                    // Deep enough that a lap clears the one before it.
                    let lap = std::f64::consts::TAU * 0.5 * (radii.0 + radii.1);
                    let least = (8.0 / lap).atan_deg() - slope;
                    let d = least.max(0.0) + dip(0.0, 5.0, r);
                    bends.push((((radii.0, radii.1), r.range(400.0, 760.0), d), 0.0));
                }
                // Quick left-rights, each its own size.
                5 => {
                    let n = 3 + r.below(3);
                    let mut hand = 1.0;
                    for i in 0..n {
                        let a = size(0.0, 0.5, r);
                        let end = if i == 0 || i + 1 == n { 0.6 } else { 1.0 };
                        let deg = hand * end * r.range(40.0, 85.0);
                        let d = dip(-3.0, 5.0, r);
                        let gap = if r.chance(0.3) { near(r) } else { 0.0 };
                        bends.push((((a, a), deg, d), gap));
                        hand = -hand;
                    }
                }
                // Two bends the same way with a breath between them.
                6 => {
                    let (a, b) = (size(0.0, 0.6, r), size(0.2, 1.0, r));
                    let (d, e) = (dip(-4.0, 8.0, r), dip(-4.0, 8.0, r));
                    let gap = r.range(8.0, 30.0);
                    bends.push((((a, a), r.range(50.0, 110.0), d), settled(gap)));
                    bends.push((((b, b), r.range(40.0, 110.0), e), 0.0));
                }
                // A hook: nearly round one way, then off the other.
                _ => {
                    let (a, b, c) = (size(0.0, 0.4, r), size(0.2, 0.7, r), size(0.2, 0.8, r));
                    let (d, e) = (dip(2.0, 8.0, r), dip(-5.0, 0.0, r));
                    bends.push((((b, a), r.range(200.0, 290.0), d), near(r)));
                    bends.push((((c, c), r.range(-130.0, -60.0), e), 0.0));
                }
            }
            let mut pieces = Vec::new();
            for (bent, gap) in bends {
                pieces.push(sweep(bent, pull, v));
                if gap > 0.0 {
                    pieces.push(Piece::Straight { len: gap });
                }
            }
            out.push(Figure::new(pieces, slope));
        }
        out
    }
}

trait AtanDeg {
    fn atan_deg(self) -> f64;
}
impl AtanDeg for f64 {
    fn atan_deg(self) -> f64 {
        crate::maths::atan(self).to_degrees()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The game has all of them; who names some gets those and no others.
    #[test]
    fn only_the_ways_that_are_named() {
        let sizes = Vary {
            sizes: true,
            ..Vary::NONE
        };
        assert_eq!(Vary::default(), Vary::ALL);
        assert_eq!(Vary::named("none"), Ok(Vary::NONE));
        assert_eq!(Vary::named("sizes"), Ok(sizes));
        assert_eq!(Vary::named("sizes,slopes,figures"), Ok(Vary::ALL));
        assert!(Vary::named("size").is_err());
    }

    /// A figure ends where it says, whichever hand it is laid to, and falls as much deeper.
    #[test]
    fn a_figure_ends_where_it_says() {
        let mut seen = 0;
        for n in 0..40 {
            let mut r = Rng::new(7, n, 1);
            let lean = [Lean::Tight, Lean::Wide, Lean::Weaving, Lean::Mixed][n as usize % 4];
            for f in Figure::drawn(lean, Kind::Cavern, (19.0, 6.0), n % 3 > 0, &mut r) {
                for hand in [1.0, -1.0] {
                    let start = TurtleState::new(DVec3::ZERO, 0.0, -6.0_f64.to_radians());
                    let e = f.laid(hand).fold(start, |at, p| Turtle::end(at, &p));
                    let ([on, right, deeper], turn) = f.end;
                    let deep = deeper + f.len * 6.0_f64.to_radians().sin();
                    let off = DVec3::new(hand * right, -deep, -on).distance(e.pos);
                    assert!(off < 0.01, "{off} m off: {:?}", f.pieces);
                    assert!((e.yaw + hand * turn).abs() < 1e-3);
                    assert!((e.pitch - start.pitch).abs() < 1e-9 && e.bank.abs() < 1e-9);
                }
                seen += 1;
            }
        }
        assert!(seen > 200);
    }
}
