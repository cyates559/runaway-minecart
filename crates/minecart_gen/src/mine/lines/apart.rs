//! Lines that run over one another in fewer ways (round `rock-support`, the user's idea of
//! 26 December): of the ways found for a line, each metre over or under another track counts
//! against it.

use std::sync::OnceLock;

use super::*;

/// Seen from above, a track this near is over or under another, metres.
pub(super) const BESIDE: f64 = 6.0;
/// A track further down than this is no trouble to what holds the upper one, metres.
pub(super) const DEEP: f64 = 22.0;

/// What 100 m over or under another track cost a way. (To compare, `MINECART_LINES=apart=0`: as
/// it was until 27 December 2026.)
const WEIGHT: f64 = 2.0;
fn weight() -> f64 {
    static SAID: OnceLock<f64> = OnceLock::new();
    *SAID.get_or_init(|| {
        let said = std::env::var("MINECART_LINES").unwrap_or_default();
        said.strip_prefix("apart=")
            .map_or(WEIGHT, |v| v.parse().expect("MINECART_LINES: apart=2"))
    })
}

impl Work<'_> {
    /// What a way's metres over or under another track, or itself, take off its worth. In a
    /// shaft all lines wind round one hole: there it is the place's own shape, and free.
    pub(super) fn stacked(&self, spots: &[Spot]) -> f64 {
        let weight = weight();
        if weight == 0.0 || self.kind == Kind::Shaft {
            return 0.0;
        }
        let near = |p: DVec3, q: DVec3| {
            let high = (p.y - q.y).abs();
            high > 0.5 * OVER && high < DEEP && len2(p.x - q.x, p.z - q.z) < BESIDE
        };
        let skip = (25.0 / STEP) as usize;
        let over = |i: usize| {
            let p = spots[i].p;
            self.net.any(p, |l, k| near(p, self.lines[l].way[k].at))
                || (spots.iter().skip(i + skip)).any(|w| near(p, w.p))
        };
        let count = (0..spots.len()).filter(|&i| over(i)).count();
        weight * count as f64 * STEP / 100.0
    }
}
