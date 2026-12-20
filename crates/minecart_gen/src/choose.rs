//! The choice of a support (round W1b): what holds a stretch of track, decided from the rock
//! alone. The stretch is read with the what-is-around query ([`crate::around`]) and the
//! supports' own probes; every support that fits it within its reach is built to see that it
//! stands, and the one that needs the least timber is taken (user, 2026-12-20: "Least
//! timber"). Supports of one family fit the same places: the rock's detail rules out those
//! that cannot stand, the seed picks among the rest, the same for the whole stretch.
//!
//! Where nothing fits, nothing is chosen: a track may not go there, and the hollows are made
//! so that it need not (DECISIONS 2026-12-20).
//!
//! Bevy-free (SPEC §14).

use glam::DVec3;

use crate::around::around;
use crate::density::DensityField;
use crate::supports::{ground, kerb_point, wall_side, Kind, Run};
use crate::timber::POST_X;
use crate::track::Frame;

/// The reaches (user, 2026-12-20, from the pictures of the ladder of sizes; DECISIONS).
/// A gap a beam bridge, a strutted bridge and a braced bridge cross, metres along the track.
pub const BEAM_REACH: f64 = 13.0;
pub const STRUTTED_REACH: f64 = 22.0;
pub const BRACED_REACH: f64 = 44.0;
/// A rock pier's span, from a wall to the column.
pub const PIER_REACH: f64 = 22.0;
/// The wall's distance from the centre line for a bracket, a timber shelf or a corner shelf:
/// 6.5 m as the hollow is made, which the rough rock makes up to this much at its farthest
/// place along a stretch (measured on the ladder's 6.5 m stations: 6.9 to 7.3 m).
pub const WALL_FIT: f64 = 7.5;
/// A gap as read is up to this much wider than it was made (the rock's roughness, the
/// reading's step).
pub const GAP_SLACK: f64 = 1.0;

/// The floor this close under the rail plane is the ground the track's bed lies on (the
/// tunnel's floor lies 0.1 to 1.6 m under, `around`'s test).
pub const ON_GROUND: f64 = 1.8;
/// Rock this close over a ledge's edge is an overhang its posts stand up to.
pub const OVERHANG: f64 = 5.0;
/// Ground inside a gap is a column to stand a pier on when the gap goes on at least this far
/// on either side of it (less: a knob of the rough wall).
pub const COLUMN_SPAN_MIN: f64 = 5.0;
/// The stretch is read every this many metres.
const STEP: f64 = 1.0;

/// The supports that fit the same places.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    /// The track lies on a shelf with a drop beside it: bare, a kerb, posts.
    Ledge,
    /// The shelf ends under the track: its outer half on an arm and a strut.
    HalfShelf,
    /// Out of a wall beside the track: bracket, timber shelf, corner shelf.
    Wall,
    Beams,
    Strutted,
    Braced,
    Trestle,
    /// On a column of rock under the track: rough, squared.
    Pier,
}

impl Family {
    pub fn kinds(self) -> &'static [Kind] {
        match self {
            Family::Ledge => &[Kind::LedgeBare, Kind::LedgeKerb, Kind::LedgePosts],
            Family::HalfShelf => &[Kind::HalfShelf],
            Family::Wall => &[Kind::Bracket, Kind::TimberShelf, Kind::CornerShelf],
            Family::Beams => &[Kind::Beams],
            Family::Strutted => &[Kind::Strutted],
            Family::Braced => &[Kind::Framed],
            Family::Trestle => &[Kind::Trestle],
            Family::Pier => &[Kind::PierRough, Kind::PierSquared],
        }
    }

    pub fn of(kind: Kind) -> Option<Family> {
        [
            Family::Ledge,
            Family::HalfShelf,
            Family::Wall,
            Family::Beams,
            Family::Strutted,
            Family::Braced,
            Family::Trestle,
            Family::Pier,
        ]
        .into_iter()
        .find(|f| f.kinds().contains(&kind) || (kind == Kind::FramedPlain && *f == Family::Braced))
    }
}

/// What the rock is like along a stretch, as far as the choice needs it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    /// The part of the stretch whose floor is not the ground under the rails, by arc length;
    /// `None`: the track lies on the ground all along.
    pub open: Option<(f64, f64)>,
    /// The ground lies under the rails before the open part and after it, inside the stretch
    /// asked about (a gap with two sides, which a bridge can cross).
    pub banks: bool,
    /// How far the open part is across, from the last ground before it to the first after.
    pub gap: f64,
    /// The deepest floor under the open part; `None`: none found somewhere.
    pub floor: Option<f64>,
    /// The farthest the nearer wall is from the centre line along the open part; `None`: no
    /// wall in reach somewhere.
    pub wall: Option<f64>,
    /// A column of rock up to the rails inside the open part: where it stands, and the longer
    /// of the two spans beside it.
    pub column: Option<(f64, f64, f64)>,
    /// On the ground: a drop beside the track (a ledge), and rock low over the ledge's edge
    /// (posts can stand up to it).
    pub drop: bool,
    pub overhang: bool,
    /// The ground lies under one side of the rails and not under the other (a half shelf).
    pub half: bool,
}

/// Reads the stretch from `s0` to `s1`.
pub fn site(field: &DensityField, eval: &dyn Fn(f64) -> Frame, s0: f64, s1: f64) -> Site {
    let n = ((s1 - s0) / STEP).round().max(1.0) as usize;
    let at = |i: usize| s0 + (s1 - s0) * i as f64 / n as f64;
    let floors: Vec<Option<f64>> = (0..=n)
        .map(|i| around(field, &eval(at(i)), 60.0).floor)
        .collect();
    let off = |i: usize| floors[i].is_none_or(|d| d > ON_GROUND);
    let first = (0..=n).find(|&i| off(i));
    let last = (0..=n).rev().find(|&i| off(i));
    let mut out = Site {
        open: None,
        banks: false,
        gap: 0.0,
        floor: None,
        wall: None,
        column: None,
        drop: false,
        overhang: false,
        half: false,
    };
    let (Some(a), Some(b)) = (first, last) else {
        // On the ground: is there a drop beside it, and rock over its edge.
        let (mut drops, mut roofed) = (0, 0);
        for i in 0..=n {
            if let Some(p) = kerb_point(&eval(at(i)), field) {
                drops += 1;
                if field
                    .wall_hit(p + DVec3::Y * 0.5, DVec3::Y, OVERHANG)
                    .is_some()
                {
                    roofed += 1;
                }
            }
        }
        out.drop = drops * 2 > n;
        out.overhang = out.drop && roofed * 2 > drops;
        return out;
    };
    // The supports start and end on the ground beside the open part.
    out.banks = a > 0 && b < n;
    out.gap = at(b) - at(a) + STEP;
    out.open = Some((at(a.saturating_sub(1)), at((b + 1).min(n))));
    let one_side = (a..=b)
        .filter(|&i| {
            let f = eval(at(i));
            let side = |x: f64| ground(field, &f, x).is_some_and(|g| g > -ON_GROUND);
            side(-POST_X) != side(POST_X)
        })
        .count();
    out.half = one_side * 2 > b - a + 1;
    out.floor = (a..=b)
        .filter(|&i| off(i))
        .map(|i| floors[i])
        .try_fold(0.0f64, |m, d| d.map(|d| m.max(d)));
    out.wall = (a..=b)
        .map(|i| wall_side(&eval(at(i)), field).map(|(_, d)| d))
        .try_fold(0.0f64, |m, d| d.map(|d| m.max(d)));
    // One run of ground inside the open part, with a span to cross on either side: a column.
    let inner: Vec<usize> = (a..=b).filter(|&i| !off(i)).collect();
    if let (Some(&c0), Some(&c1)) = (inner.first(), inner.last()) {
        let (before, after) = (at(c0) - at(a), at(b) - at(c1));
        if c1 - c0 + 1 == inner.len() && c1 > c0 && before.min(after) >= COLUMN_SPAN_MIN {
            out.column = Some((at(c0), at(c1), before.max(after) + STEP));
        }
    }
    out
}

/// What holds a stretch.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub site: Site,
    /// The support, over `s0..s1` of the track; `None` with `site.open` `None`: the track's
    /// bed on the ground; `None` otherwise: nothing fits.
    pub kind: Option<Kind>,
    pub s0: f64,
    pub s1: f64,
    /// Every family that fits, with the metres of timber its cheapest member needs here,
    /// the least first.
    pub fits: Vec<(Family, f64)>,
}

/// Chooses what holds the track from `s0` to `s1`. `seed` picks among the supports of a
/// family that all stand.
pub fn choose(
    field: &DensityField,
    eval: &dyn Fn(f64) -> Frame,
    s0: f64,
    s1: f64,
    seed: u64,
) -> Choice {
    let site = site(field, eval, s0, s1);
    let (r0, r1) = site.open.unwrap_or((s0, s1));
    let gap = site.gap - GAP_SLACK;
    let mut families = Vec::new();
    match site.open {
        None if site.drop => families.push(Family::Ledge),
        None => {}
        Some(_) if site.half => families.push(Family::HalfShelf),
        Some(_) => {
            if let Some((_, _, span)) = site.column {
                if span - GAP_SLACK <= PIER_REACH {
                    families.push(Family::Pier);
                }
            } else if site.banks {
                if gap <= BEAM_REACH {
                    families.push(Family::Beams);
                }
                if gap <= STRUTTED_REACH {
                    families.push(Family::Strutted);
                }
                if gap <= BRACED_REACH {
                    families.push(Family::Braced);
                }
            }
            if site.column.is_none() {
                if site.wall.is_some_and(|d| d <= WALL_FIT) {
                    families.push(Family::Wall);
                }
                if site.floor.is_some() {
                    families.push(Family::Trestle);
                }
            }
        }
    }
    // Build each: what stands, and what it takes.
    let timber = |kind: Kind| {
        let built = Run {
            kind,
            s0: r0,
            s1: r1,
            eval,
            rock: field,
            key: 0,
        }
        .all();
        built
            .sound
            .then(|| built.beams.iter().map(|b| b.len()).sum::<f64>())
    };
    let mut fits: Vec<(Family, f64, Kind)> = Vec::new();
    for family in families {
        // The rock's detail: posts on a ledge where rock hangs over its edge, and only there.
        let kinds: &[Kind] = match family {
            Family::Ledge if site.overhang => &[Kind::LedgePosts],
            Family::Ledge => &[Kind::LedgeBare, Kind::LedgeKerb],
            _ => family.kinds(),
        };
        let stand: Vec<(Kind, f64)> = kinds
            .iter()
            .filter_map(|&k| timber(k).map(|t| (k, t)))
            .collect();
        if stand.is_empty() {
            continue;
        }
        let least = stand.iter().map(|s| s.1).fold(f64::INFINITY, f64::min);
        let pick =
            stand[(crate::rng::hash3(seed, r0.to_bits(), 0x5c4) % stand.len() as u64) as usize].0;
        fits.push((family, least, pick));
    }
    fits.sort_by(|a, b| a.1.total_cmp(&b.1));
    Choice {
        site,
        kind: fits.first().map(|f| f.2),
        s0: r0,
        s1: r1,
        fits: fits.iter().map(|f| (f.0, f.1)).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::density::DensityParams;
    use crate::track::{PlanParams, Planner, Track};
    use crate::yard::{self, Hold};

    /// Each station of the yard is told its support; the choice, from the rock alone, finds a
    /// support of the same family on every one (a single trestle under a stacked one's ridden
    /// track: a stack is a matter of several tracks, not of the rock), in several rocks.
    /// `YARD_REACHES=1` with this test run alone asks the same of the ladder of sizes.
    #[test]
    fn the_choice_on_the_yard() {
        if std::env::var("YARD_REACHES").is_ok() {
            yard::use_reaches();
        }
        let lap = yard::lap();
        let mut bad = Vec::new();
        for seed in 1..=3u64 {
            let mut planner = Planner::new(seed, PlanParams::yard());
            let mut track = Track::new();
            planner.plan_to(&mut track, yard::LAP_START + lap.len + 50.0);
            let field = DensityField::new_with_space(
                &track,
                seed,
                DensityParams::default(),
                planner.space().params,
            );
            let eval = |s: f64| track.eval(s).unwrap();
            for st in &lap.stations {
                // A little of the tunnel either side, so that a gap has its banks.
                let (s0, s1) = (yard::LAP_START + st.s0 - 6.0, yard::LAP_START + st.s1 + 6.0);
                let c = choose(&field, &eval, s0, s1, seed);
                let told = match st.hold {
                    Hold::Bed | Hold::Set | Hold::Crib => None,
                    Hold::Trestle | Hold::New(Kind::Stacked(_)) => Some(Family::Trestle),
                    Hold::New(k) => Family::of(k),
                };
                let chose = c.kind.and_then(Family::of);
                println!(
                    "seed {seed} {:2} {:44} chose {:12} fits {:?}",
                    st.no,
                    st.name,
                    match (c.kind, c.site.open) {
                        (Some(k), _) => format!("{k:?}"),
                        (None, None) => "the ground".into(),
                        (None, Some(_)) => "NOTHING".into(),
                    },
                    c.fits
                        .iter()
                        .map(|(f, t)| format!("{f:?} {t:.0} m"))
                        .collect::<Vec<_>>(),
                );
                if chose != told {
                    bad.push(format!(
                        "seed {seed} {}: {:?}, {:?}",
                        st.name, c.kind, c.site
                    ));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
