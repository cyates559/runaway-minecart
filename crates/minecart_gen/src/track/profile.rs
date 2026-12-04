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
        Self { sections }
    }

    /// A single constant section (zero everywhere if `peak == 0`).
    pub fn constant(len: f64, peak: f64) -> Self {
        Self::new(vec![Trapezoid::flat(len, peak)])
    }

    pub fn sections(&self) -> &[Trapezoid] {
        &self.sections
    }

    pub fn len(&self) -> f64 {
        self.sections.iter().map(|t| t.len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.sections.is_empty()
    }

    /// Value at arc length `x` from the start of the profile.
    pub fn value(&self, x: f64) -> f64 {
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
