//! What hangs over a track (round `mine-roof`): rock over the rails is held as rock under them
//! is. It goes on up as far as the ground goes on down under a track, or there is none.

use glam::DVec3;

use super::{bin, Pill, Rock, CELL};
use crate::mesh::Field;

/// Rock over a track is this thick at least, metres (as [`super::Digging::foot`] below one).
pub const THICK: f64 = 16.0;
/// The least rock between a passage and the track over it, metres.
pub const CROWN: f64 = 5.0;
/// How far up is looked, metres over the rails.
const HIGH: f64 = 64.0;

/// What lies on the first rock over a track.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lies {
    /// More rock, [`THICK`] or more of it.
    Rock,
    /// The open cave: the rock is left over, it carries nothing.
    Cave,
    /// Another track in the open.
    Track(usize),
    /// Another track in a passage of its own: the rock goes on round it.
    Passage(usize),
}

/// The first rock over a spot of track.
#[derive(Clone, Copy, Debug)]
pub struct Over {
    /// How high it hangs over the rails, metres.
    pub low: f64,
    /// How thick it is, metres.
    pub thick: f64,
    pub lies: Lies,
}

impl Rock {
    /// The first rock straight over a line, `aside` metres to its right. `None`: open air.
    pub fn over(&self, line: usize, s: f64, aside: f64) -> Option<Over> {
        let p = self.pill(line, s);
        let from = p.pos + p.right * aside;
        let step = 0.5 * CELL;
        let solid = |h: f64| Field::density(self, from + DVec3::Y * h) > 0.0;
        let n = (HIGH / step) as usize;
        let first = (5..n).map(|k| k as f64 * step).find(|&h| solid(h))?;
        let top = (1..=(THICK / step) as usize)
            .map(|k| first + k as f64 * step)
            .find(|&h| !solid(h));
        let Some(top) = top else {
            return Some(Over {
                low: first,
                thick: THICK,
                lies: Lies::Rock,
            });
        };
        let own = |n: &Pill| n.line as usize == line && (n.s - s).abs() < 12.0;
        let air = from + DVec3::Y * (top + CELL);
        let near = self.lie.bins.get(&bin(air)).into_iter().flatten();
        let on = near
            .map(|&i| &self.pills[i as usize])
            .filter(|n| !own(n))
            .map(|n| (n, air - n.pos))
            .filter(|(_, v)| v.x * v.x + v.z * v.z < 16.0 && (-3.0..5.0).contains(&v.y))
            .min_by(|a, b| a.1.length_squared().total_cmp(&b.1.length_squared()));
        let lies = match on {
            Some((n, _)) if n.open < 0.3 => Lies::Passage(n.line as usize),
            Some((n, _)) => Lies::Track(n.line as usize),
            None => Lies::Cave,
        };
        Some(Over {
            low: first,
            thick: top - first,
            lies,
        })
    }

    /// The thinnest of the first rock over the track's width that is too thin: under
    /// [`THICK`], or under [`CROWN`] between a passage and a track over it, which a rider in
    /// either sees as one mass.
    pub fn thinnest(&self, line: usize, s: f64) -> Option<Over> {
        let shut = self.pill(line, s).open < 0.3;
        let all = [-1.5, 0.0, 1.5].map(|x| self.over(line, s, x));
        let thin = all.into_iter().flatten().filter(|o| {
            let crown = shut && !matches!(o.lies, Lies::Cave) && o.thick >= CROWN;
            o.thick < THICK && !crown
        });
        thin.min_by(|a, b| a.thick.total_cmp(&b.thick))
    }
}
