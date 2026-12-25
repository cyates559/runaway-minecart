//! Piecewise-linear rate profiles over arc length, with closed-form integrals.
//!
//! A piece's yaw rate, pitch rate and bank angle are each a [`Profile`]: a chain of
//! [`Trapezoid`]s. A trapezoid ramps linearly from 0 to `peak` over `ease` metres, holds, and
//! ramps back down over the last `ease` metres. A linear curvature ramp is a clothoid, which is
//! what gives the track continuous curvature at every piece join (SPEC §5.2).

/// One trapezoidal section of a profile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trapezoid {
    /// Length of the section along the track, metres. Must be > 0.
    pub len: f64,
    /// Value on the flat top of the trapezoid.
    pub peak: f64,
    /// Ramp length at each end. `0` gives a step; must satisfy `2 * ease <= len`.
    pub ease: f64,
}

impl Trapezoid {
    pub const fn new(len: f64, peak: f64, ease: f64) -> Self {
        Self { len, peak, ease }
    }

    /// A section with constant value `peak`.
    pub const fn flat(len: f64, peak: f64) -> Self {
        Self {
            len,
            peak,
            ease: 0.0,
        }
    }

    /// Unit ramp shape `ramp(x) ∈ [0, 1]` at local arc length `x`.
    fn ramp(&self, x: f64) -> f64 {
        if x <= 0.0 || x >= self.len {
            return 0.0;
        }
        if self.ease <= 0.0 {
            return 1.0;
        }
        if x < self.ease {
            x / self.ease
        } else if x > self.len - self.ease {
            (self.len - x) / self.ease
        } else {
            1.0
        }
    }

    /// Value at local arc length `x ∈ [0, len]`.
    pub fn value(&self, x: f64) -> f64 {
        self.peak * self.ramp(x)
    }

    /// `∫₀ˣ value` in closed form.
    pub fn integral(&self, x: f64) -> f64 {
        let x = x.clamp(0.0, self.len);
        let e = self.ease;
        if e <= 0.0 {
            return self.peak * x;
        }
        let area = if x <= e {
            x * x / (2.0 * e)
        } else if x <= self.len - e {
            e / 2.0 + (x - e)
        } else {
            let r = self.len - x; // remaining length inside the down-ramp
            e / 2.0 + (self.len - 2.0 * e) + (e / 2.0 - r * r / (2.0 * e))
        };
        self.peak * area
    }

    /// `∫₀ˡᵉⁿ value`.
    pub fn total(&self) -> f64 {
        self.peak * (self.len - self.ease)
    }

    /// Peak needed for the trapezoid to integrate to `total` over its length.
    pub fn peak_for_total(len: f64, ease: f64, total: f64) -> f64 {
        total / (len - ease)
    }
}

/// A chain of trapezoids, evaluated and integrated as one function of arc length.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Profile {
    sections: Vec<Trapezoid>,
    /// Instead of sections: `(arc length, value)` corners joined by straight lines, the
    /// first at 0 ([`Profile::lines`]).
    knots: Vec<(f64, f64)>,
    /// `∫` from 0 to each corner: a bend has 35 of them and is asked thousands of times.
    sums: Vec<f64>,
}

/// `∫` over the line from one corner towards the next, as far as `x`.
fn under(((x0, v0), (x1, v1)): ((f64, f64), (f64, f64)), x: f64) -> f64 {
    if x1 <= x0 {
        return 0.0;
    }
    let to = x.clamp(x0, x1);
    let v = v0 + (v1 - v0) * (to - x0) / (x1 - x0);
    0.5 * (v0 + v) * (to - x0)
}

impl Profile {
    pub fn new(sections: Vec<Trapezoid>) -> Self {
        for t in &sections {
            assert!(t.len > 0.0, "profile section must have positive length");
            assert!(
                t.ease >= 0.0 && 2.0 * t.ease <= t.len + 1e-9,
                "ease too long for section"
            );
        }
        Self {
            sections,
            knots: Vec::new(),
            sums: Vec::new(),
        }
    }

    /// A profile drawn through corners `(arc length, value)` by straight lines: any shape a
    /// stretch of track needs (a turn that tightens twice, a bank that waits), where a chain
    /// of trapezoids must come back to zero between sections. The first corner is at 0 and
    /// the arc lengths never go back.
    pub fn lines(knots: Vec<(f64, f64)>) -> Self {
        assert!(
            knots.len() >= 2 && knots[0].0 == 0.0,
            "a profile starts at 0"
        );
        assert!(
            knots.windows(2).all(|w| w[1].0 >= w[0].0),
            "a profile's corners run forward"
        );
        let mut sums = vec![0.0; knots.len()];
        for (i, w) in knots.windows(2).enumerate() {
            sums[i + 1] = sums[i] + under((w[0], w[1]), w[1].0);
        }
        Self {
            sections: Vec::new(),
            knots,
            sums,
        }
    }

    /// A single constant section (zero everywhere if `peak == 0`).
    pub fn constant(len: f64, peak: f64) -> Self {
        Self::new(vec![Trapezoid::flat(len, peak)])
    }

    pub fn sections(&self) -> &[Trapezoid] {
        &self.sections
    }

    pub fn len(&self) -> f64 {
        if let Some(last) = self.knots.last() {
            return last.0;
        }
        self.sections.iter().map(|t| t.len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.sections.is_empty() && self.knots.is_empty()
    }

    /// Value at arc length `x` from the start of the profile.
    pub fn value(&self, x: f64) -> f64 {
        for w in self.knots.windows(2) {
            let ((x0, v0), (x1, v1)) = (w[0], w[1]);
            if x <= x1 && x1 > x0 {
                return v0 + (v1 - v0) * ((x - x0) / (x1 - x0)).clamp(0.0, 1.0);
            }
        }
        if let Some(last) = self.knots.last() {
            return last.1;
        }
        let mut start = 0.0;
        for t in &self.sections {
            if x < start + t.len {
                return t.value(x - start);
            }
            start += t.len;
        }
        0.0
    }

    /// `∫₀ˣ value`.
    pub fn integral(&self, x: f64) -> f64 {
        if !self.knots.is_empty() {
            // The corners behind `x` are summed up already, those ahead add nothing.
            let i = self.knots.partition_point(|k| k.0 < x).max(1) - 1;
            let next = self.knots.get(i + 1);
            return self.sums[i] + next.map_or(0.0, |&k| under((self.knots[i], k), x));
        }
        let mut start = 0.0;
        let mut acc = 0.0;
        for t in &self.sections {
            if x <= start + t.len {
                return acc + t.integral(x - start);
            }
            acc += t.total();
            start += t.len;
        }
        acc
    }

    /// `∫` over the whole profile.
    pub fn total(&self) -> f64 {
        if !self.knots.is_empty() {
            return self.integral(self.len());
        }
        self.sections.iter().map(Trapezoid::total).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numeric_integral(t: &Trapezoid, x: f64) -> f64 {
        let n = 20_000;
        let h = x / n as f64;
        (0..n).map(|i| t.value((i as f64 + 0.5) * h) * h).sum()
    }

    #[test]
    fn trapezoid_integral_matches_numeric() {
        let t = Trapezoid::new(30.0, 0.05, 6.0);
        for x in [0.0, 1.0, 6.0, 10.0, 24.0, 27.5, 30.0] {
            let a = t.integral(x);
            let b = numeric_integral(&t, x);
            assert!((a - b).abs() < 1e-6, "x={x}: closed {a} vs numeric {b}");
        }
        assert!((t.total() - t.integral(30.0)).abs() < 1e-12);
        assert!((t.total() - 0.05 * 24.0).abs() < 1e-12);
    }

    #[test]
    fn step_profile_has_no_ramp() {
        let t = Trapezoid::flat(10.0, 2.0);
        assert_eq!(t.value(0.1), 2.0);
        assert_eq!(t.value(9.9), 2.0);
        assert_eq!(t.integral(10.0), 20.0);
    }

    #[test]
    fn a_profile_of_lines_is_read_and_summed_between_its_corners() {
        let p = Profile::lines(vec![
            (0.0, 0.0),
            (4.0, 2.0),
            (10.0, 2.0),
            (12.0, 6.0),
            (20.0, 0.0),
        ]);
        assert_eq!(p.len(), 20.0);
        assert_eq!(p.value(0.0), 0.0);
        assert!((p.value(2.0) - 1.0).abs() < 1e-12);
        assert!((p.value(7.0) - 2.0).abs() < 1e-12);
        assert!((p.value(11.0) - 4.0).abs() < 1e-12);
        assert_eq!(p.value(20.0), 0.0);
        assert!((p.integral(4.0) - 4.0).abs() < 1e-12);
        assert!((p.integral(11.0) - (4.0 + 12.0 + 3.0)).abs() < 1e-12);
        assert!((p.total() - (4.0 + 12.0 + 8.0 + 24.0)).abs() < 1e-12);
        assert!((p.integral(99.0) - p.total()).abs() < 1e-12);
    }

    /// Summed from the corner before, it is the sum over all of them to the last bit.
    #[test]
    fn a_profile_of_lines_sums_the_same_from_any_corner() {
        let knots: Vec<(f64, f64)> = (0..35)
            .map(|i| {
                let t = i as f64;
                // Two corners in one place, as where nothing is held between two eases.
                let x = if i == 17 { 16.0 } else { t };
                (x * 0.73, 0.05 * (t * 0.61).sin() / (1.0 + 0.1 * t))
            })
            .collect();
        let p = Profile::lines(knots.clone());
        for i in -20..5400 {
            let x = i as f64 * 0.005;
            let pairs = knots.windows(2).map(|w| (w[0], w[1]));
            let whole = pairs.fold(0.0, |sum, w| sum + under(w, x));
            assert_eq!(p.integral(x), whole, "{x}");
        }
    }

    #[test]
    fn profile_chains_sections() {
        let p = Profile::new(vec![
            Trapezoid::new(10.0, 1.0, 2.0),
            Trapezoid::flat(5.0, 0.0),
            Trapezoid::new(10.0, -1.0, 2.0),
        ]);
        assert_eq!(p.len(), 25.0);
        assert!((p.integral(10.0) - 8.0).abs() < 1e-12);
        assert!((p.integral(15.0) - 8.0).abs() < 1e-12);
        assert!(
            p.total().abs() < 1e-12,
            "drop profile returns to the start pitch"
        );
        assert_eq!(p.value(12.0), 0.0);
        assert!((p.value(20.0) + 1.0).abs() < 1e-12);
    }
}
