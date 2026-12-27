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

// The new mine's rock asks it: the same on every machine (clippy.toml).
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

use std::cell::RefCell;
use std::collections::HashMap;

use glam::DVec3;

use crate::around::EYE;
use crate::supports::{ground, kerb_point, wall_side, Built, Kind, Rock, Run, FRAME_SPACING};
use crate::timber::{Beam, POST_X};
use crate::track::Frame;

/// The reaches (user, 2026-12-20, from the pictures of the ladder of sizes; DECISIONS).
/// A gap a beam bridge, a strutted bridge and a braced bridge cross, metres along the track.
pub const BEAM_REACH: f64 = 13.0;
pub const STRUTTED_REACH: f64 = 22.0;
pub const BRACED_REACH: f64 = 36.0;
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
    /// Astride a lower track: only where no other support stands (round `rock-support`).
    Astride,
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
            Family::Astride => &[Kind::Astride],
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
            Family::Astride,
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
    /// How far the track's middle leaves the straight line across the open part ([`bow`]).
    pub bow: f64,
}

/// The floor straight under the rails at `f`, metres under the rail plane, if there is one
/// within `reach` (what [`crate::around::around`] calls the floor).
pub fn floor_under(rock: &dyn Rock, f: &Frame, reach: f64) -> Option<f64> {
    rock.hit(f.pos + DVec3::Y * EYE, -DVec3::Y, reach + EYE)
        .map(|hit| f.pos.y - hit.y)
}

/// Half a tie's length (the app's `TIE_HALF_WIDTH`): a tie bears on the ground at both ends.
pub const TIE_END: f64 = 0.65;

/// Whether the track at `f` is off the ground: no rock within [`ON_GROUND`] under the rails'
/// middle, or none under one end of the ties. A rail over a drop is not on the ground,
/// whatever lies under the middle (review-w2, item 14).
pub fn off_ground(rock: &dyn Rock, f: &Frame) -> bool {
    floor_under(rock, f, ON_GROUND + 1.0).is_none_or(|d| d > ON_GROUND)
        || [-TIE_END, TIE_END]
            .into_iter()
            .any(|x| ground(rock, f, x).is_none_or(|g| g <= -ON_GROUND))
}

/// A bridge is straight from seat to seat and the track on it is not: how far the rails'
/// middle may leave the bridge's line, seen from above (review-w2, item 14). A beam bridge
/// lays more long beams on the side the track bows to, as chords are laid on a real curve
/// (`supports::DECK_STEP`), up to a deck of this bow: as much as a beam's reach of track
/// bows on a 12 m turn, a deck 2.7 m wide. A strutted bridge's beams and struts lie under
/// the two rails only. A framed bridge is built bay by bay along the track, and is still a
/// bridge while it bends no more than this.
pub const DECK_BOW: f64 = 1.8;
pub const STRUT_BOW: f64 = 0.15;
pub const TRUSS_BOW: f64 = 0.5;

/// How far the track's middle leaves the straight line from `a` to `b`, seen from above.
pub fn bow(eval: &dyn Fn(f64) -> Frame, a: f64, b: f64) -> f64 {
    let (pa, pb) = (eval(a).pos, eval(b).pos);
    let (cx, cz) = (pb.x - pa.x, pb.z - pa.z);
    let len = crate::maths::len2(cx, cz).max(1e-9);
    let n = ((b - a) / STEP).ceil().max(1.0) as usize;
    (1..n)
        .map(|i| {
            let p = eval(a + (b - a) * i as f64 / n as f64).pos - pa;
            (p.x * cz - p.z * cx).abs() / len
        })
        .fold(0.0, f64::max)
}

/// Reads the stretch from `s0` to `s1`.
pub fn site(rock: &dyn Rock, eval: &dyn Fn(f64) -> Frame, s0: f64, s1: f64) -> Site {
    let field = rock;
    let n = ((s1 - s0) / STEP).round().max(1.0) as usize;
    let at = |i: usize| s0 + (s1 - s0) * i as f64 / n as f64;
    let floors: Vec<Option<f64>> = (0..=n)
        .map(|i| floor_under(rock, &eval(at(i)), 60.0))
        .collect();
    // Off the ground: under the rails' middle, or under one end of the ties.
    let offs: Vec<bool> = (0..=n).map(|i| off_ground(rock, &eval(at(i)))).collect();
    let off = |i: usize| offs[i];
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
        bow: 0.0,
    };
    let (Some(a), Some(b)) = (first, last) else {
        // On the ground: is there a drop beside it, and rock over its edge.
        let (mut drops, mut roofed) = (0, 0);
        for i in 0..=n {
            if let Some(p) = kerb_point(&eval(at(i)), field) {
                drops += 1;
                if field.hit(p + DVec3::Y * 0.5, DVec3::Y, OVERHANG).is_some() {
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
    out.bow = bow(eval, at(a.saturating_sub(1)), at((b + 1).min(n)));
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
    /// The metres of timber in `kind` as built over `s0..s1` (0 with no kind).
    pub timber: f64,
}

/// Whether a support as built over a stretch of track (its two ends) may stand: what the
/// rock cannot tell, such as timber in another track's way.
pub type Clear<'a> = dyn Fn(&Built, f64, f64) -> bool + 'a;

/// Chooses what holds the track from `s0` to `s1`. `seed` picks among the supports of a
/// family that all stand.
pub fn choose(rock: &dyn Rock, eval: &dyn Fn(f64) -> Frame, s0: f64, s1: f64, seed: u64) -> Choice {
    choose_with(rock, eval, s0, s1, seed, None, &|_, _, _| true)
}

/// [`choose`] with two things more. `pick`: the draw among a family's members is this
/// stretch's own (`None`) or one given, so that windows of one long stretch draw alike.
/// `clear`: a support stands only if this says so of it as built over its stretch (the
/// beams, and the stretch's two ends along the track: no timber in another
/// track's way, which the rock alone cannot tell).
pub fn choose_with(
    rock: &dyn Rock,
    eval: &dyn Fn(f64) -> Frame,
    s0: f64,
    s1: f64,
    seed: u64,
    pick: Option<u64>,
    clear: &Clear,
) -> Choice {
    chosen(rock, eval, (s0, s1), seed, pick, clear, false)
}

/// [`choose_with`], and with `trestle_first` no bridge where a trestle stands
/// ([`Chain::trestle_first`]).
fn chosen(
    rock: &dyn Rock,
    eval: &dyn Fn(f64) -> Frame,
    (s0, s1): (f64, f64),
    seed: u64,
    pick: Option<u64>,
    clear: &Clear,
    trestle_first: bool,
) -> Choice {
    let field = rock;
    let site = site(field, eval, s0, s1);
    let (r0, r1) = site.open.unwrap_or((s0, s1));
    let families = families_of(&site);
    // Build each: what stands, and what it takes.
    let over = |kind: Kind, a: f64, b: f64| {
        let built = Run {
            kind,
            s0: a,
            s1: b,
            eval,
            rock: field,
            key: 0,
        }
        .all();
        (built.sound && clear(&built, a, b))
            .then(|| built.beams.iter().map(|b| b.len()).sum::<f64>() + 0.0)
    };
    // A bridge's seats lie back from a bank that runs askew of the track (the banks are read
    // under the rails; a truss's seats are 1.9 m to each side of them): where a bridge does
    // not stand between the banks as read, its ends are tried further back a metre at a
    // time, the least first, up to [`SEAT_BACK`] at each end, within what was read and
    // within its own reach.
    let seated = |kind: Kind| -> Option<(f64, (f64, f64))> {
        let reach = match kind {
            Kind::Beams => BEAM_REACH,
            Kind::Strutted => STRUTTED_REACH,
            Kind::Framed | Kind::FramedPlain => BRACED_REACH,
            _ => return over(kind, r0, r1).map(|t| (t, (r0, r1))),
        };
        for back in 0..=2 * SEAT_BACK {
            for d0 in back.saturating_sub(SEAT_BACK)..=back.min(SEAT_BACK) {
                let (a, b) = ((r0 - d0 as f64).max(s0), (r1 + (back - d0) as f64).min(s1));
                if back > 0 && b - a - GAP_SLACK > reach + 1e-9 {
                    continue;
                }
                if let Some(t) = over(kind, a, b) {
                    return Some((t, (a, b)));
                }
            }
        }
        None
    };
    type Fit = (Family, f64, (Kind, f64), (f64, f64));
    let mut fits: Vec<Fit> = Vec::new();
    for family in families {
        // The rock's detail: posts on a ledge where rock hangs over its edge, and only there.
        let kinds: &[Kind] = match family {
            Family::Ledge if site.overhang => &[Kind::LedgePosts],
            Family::Ledge => &[Kind::LedgeBare, Kind::LedgeKerb],
            _ => family.kinds(),
        };
        let stand: Vec<(Kind, f64, (f64, f64))> = kinds
            .iter()
            .filter_map(|&k| seated(k).map(|(t, over)| (k, t, over)))
            .collect();
        if stand.is_empty() {
            continue;
        }
        let least = stand.iter().map(|s| s.1).fold(f64::INFINITY, f64::min);
        let draw = crate::rng::hash3(seed, pick.unwrap_or(draw_key(r0)), 0x5c4);
        let timbers: Vec<f64> = stand.iter().map(|s| s.1).collect();
        let pick = stand[drawn(&timbers, r1 - r0, draw)];
        fits.push((family, least, (pick.0, pick.1), pick.2));
    }
    fits.sort_by(|a, b| a.1.total_cmp(&b.1));
    // With `trestle_first` no braced bridge where a trestle stands. The short beam bridges
    // stay: the rule offered was "a braced bridge only where the floor is too deep for a
    // trestle" (OPEN_QUESTIONS), and over a gap of 12 to 24 m a trestle needs three to four
    // times a beam bridge's timber (review-w2, 23 December).
    if trestle_first && fits.iter().any(|f| f.0 == Family::Trestle) {
        fits.retain(|f| f.0 != Family::Braced);
    }
    let (b0, b1) = fits.first().map_or((r0, r1), |f| f.3);
    Choice {
        site,
        kind: fits.first().map(|f| f.2 .0),
        s0: b0,
        s1: b1,
        timber: fits.first().map_or(0.0, |f| f.2 .1),
        fits: fits.iter().map(|f| (f.0, f.1)).collect(),
    }
}

/// How far back from a bank as read a bridge's end may be seated, whole metres ([`chosen`],
/// [`open_part`]).
const SEAT_BACK: usize = 3;
/// The same for a bridge's end on a bay of ground inside an open part: half a bay at the
/// most, so that two bridges seated back onto one bay of ground do not lie over each other.
const SEAT_IN: usize = 2;

/// What a draw is keyed by for a stretch that begins `at` metres along: the whole metre, so
/// that the last bits of a length do not change it (review-w2, 22 December: links longer
/// by one part in 10^13 changed 22 of 74 supports, which is also most of what made two
/// machines differ).
fn draw_key(at: f64) -> u64 {
    at.round() as i64 as u64
}

/// Which of a family's members that stand is drawn: the seed's choice, with odds of one
/// over what each needs, its metres of timber and one more for every metre of track it
/// carries. So the seed chooses where the rock leaves it open (the user, 20 December) and
/// mostly chooses little timber (the user's first rule, "least timber"): a timber shelf,
/// 22 m of timber a metre, had been drawn as often as a bracket, 3.4, and stood where a
/// low trestle needed a tenth of it (review-w2, 22 December). The extra metre keeps a
/// kerb, which needs almost nothing, about as likely as a bare ledge, which needs nothing.
fn drawn(timbers: &[f64], length: f64, draw: u64) -> usize {
    let odds = |t: f64| 1.0 / (t + length.max(1.0));
    let mut u = (draw % 100_000) as f64 / 100_000.0 * timbers.iter().map(|t| odds(*t)).sum::<f64>();
    let mut at = 0;
    while at + 1 < timbers.len() && u >= odds(timbers[at]) {
        u -= odds(timbers[at]);
        at += 1;
    }
    at
}

/// The families a site admits, before any support of them is built in it.
fn families_of(site: &Site) -> Vec<Family> {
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
                // A bridge is straight: only where the track is, nearly ([`bow`]).
                if gap <= BEAM_REACH && site.bow <= DECK_BOW {
                    families.push(Family::Beams);
                }
                if gap <= STRUTTED_REACH && site.bow <= STRUT_BOW {
                    families.push(Family::Strutted);
                }
                if gap <= BRACED_REACH && site.bow <= TRUSS_BOW {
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
    families
}

/// For a tool to print why a stretch is held as it is: its site as read, and of every kind
/// of every family the site admits, whether it stands in the rock as built there and
/// whether `clear` lets it.
pub fn why(
    rock: &dyn Rock,
    eval: &dyn Fn(f64) -> Frame,
    s0: f64,
    s1: f64,
    clear: &Clear,
) -> (Site, Vec<(Kind, bool, bool)>) {
    let site = site(rock, eval, s0, s1);
    let (r0, r1) = site.open.unwrap_or((s0, s1));
    let mut out = Vec::new();
    for family in families_of(&site) {
        for &kind in family.kinds() {
            let built = Run {
                kind,
                s0: r0,
                s1: r1,
                eval,
                rock,
                key: 0,
            }
            .all();
            out.push((kind, built.sound, clear(&built, r0, r1)));
        }
    }
    (site, out)
}

/// What holds one stretch of a length of track ([`along`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum By {
    /// The track's bed on the ground.
    Ground,
    /// A support of the catalogue, standing in the rock found round it.
    Support(Kind),
    /// No rock in reach, for no longer than a bridge spans: a bridge of this kind (beams,
    /// or a braced one: a strutted bridge's struts need walls) from the support before it
    /// to the support after it. Its ends rest on their timber, not on rock; how such a
    /// join is built is round W2j's.
    Span(Kind),
    /// Nothing fits: the track may not go here as the rock is.
    Nothing,
}

/// A stretch of track and what holds it. A support or a span is the one [`Run`] over
/// `s0..s1`, as it was built and found to stand when it was chosen ([`timber_of`] builds it
/// again).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    pub s0: f64,
    pub s1: f64,
    pub by: By,
    /// Metres of timber in it.
    pub timber: f64,
}

/// The timber of one stretch [`along`] chose, built in the same rock.
pub fn timber_of(rock: &dyn Rock, eval: &dyn Fn(f64) -> Frame, held: &Held, key: u64) -> Vec<Beam> {
    match held.by {
        By::Support(kind) | By::Span(kind) => {
            Run {
                kind,
                s0: held.s0,
                s1: held.s1,
                eval,
                rock,
                key,
            }
            .all()
            .beams
        }
        By::Ground | By::Nothing => Vec::new(),
    }
}

/// A long open stretch is read in windows of about this length, each with the support that
/// fits it there, so that the supports hand over to one another along the track (user,
/// 2026-12-20: "grabbing onto whatever is available").
pub const WINDOW: f64 = 12.0;
/// A stretch no longer than this has one support.
const ONE_SUPPORT: f64 = 16.0;
/// A ledge is looked for along a stretch of ground at least this long.
const LEDGE_MIN: f64 = 6.0;
/// Along a long open stretch the draw among a family's members holds for this far.
const DRAW_FOR: f64 = 48.0;
/// Ground under the rails for less than this, with air before it and after it, is a sliver
/// and no bank (a frame's spacing).
const SLIVER: f64 = 4.0;

/// The bridge for the gap from `a` to `b` along the track between two supports, if any
/// spans it: long beams where the track is straight enough for them ([`DECK_BOW`]), a plain
/// truss where it is for that ([`TRUSS_BOW`]), nothing on a bend tighter than either.
fn span_for(eval: &dyn Fn(f64) -> Frame, a: f64, b: f64) -> Option<Kind> {
    let gap = b - a - GAP_SLACK;
    if gap > BRACED_REACH {
        return None;
    }
    let bow = bow(eval, a, b);
    if gap <= BEAM_REACH && bow <= DECK_BOW {
        Some(Kind::Beams)
    } else if bow <= TRUSS_BOW {
        Some(Kind::FramedPlain)
    } else {
        None
    }
}

/// A long bridge as built: the truss with struts under its ends wherever the rock takes
/// them and they stand clear (`stands`), the plain truss elsewhere. The user chose the
/// braced bridge with struts ("second bridge is better", "should have the bottom struts",
/// 20 December); it is reckoned at the plain truss's timber, so that the struts never lose
/// it the place to something lighter (review-w2, 22 December: over a hollow 30 m across
/// and 18 m deep none had struts).
fn strutted(kind: Kind, stands: &dyn Fn(Kind) -> bool) -> Kind {
    if kind == Kind::FramedPlain && stands(Kind::Framed) {
        Kind::Framed
    } else {
        kind
    }
}

/// How the search along an open part ([`open_part`]) may bridge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Chain {
    /// A bridge may take the place of supports that stand, where the chain then needs less
    /// timber: a truss from one trestle tower to the next instead of a bent every 4 m. Off:
    /// a bridge only over a stretch nothing else holds (and over a short gap between two
    /// banks, where it is one of the supports that fit). The user's open question "bridge or
    /// trestle" (OPEN_QUESTIONS); off until they have seen both.
    pub bridge_over: bool,
    /// The other rule offered for that question (DECISIONS 2026-12-20, "a bridge only where
    /// the floor is deeper than a trestle's 16 m"): no braced bridge where a trestle stands,
    /// however little timber the bridge needs, and where the floor is too deep for a trestle
    /// under a part of a hollow only, a bridge over that part from tower to tower and not
    /// over all of it. The short beam bridges, a wall's supports and a half shelf still go
    /// before a trestle by their timber. It overrides `bridge_over`. Off: over a short gap
    /// between two banks whichever needs the least timber.
    pub trestle_first: bool,
    /// (Round `rock-support`.) Whether the rails end at the stretch's begin and at its end, at a
    /// jump: nothing after it holds a bridge up there, so what holds the edge has to stand.
    pub edges: (bool, bool),
}

/// What holds the track from `s0` to `s1`, stretch by stretch in order: the ground where it
/// lies under the rails, and over every open part the cheapest chain of the supports that
/// fit there, one handing over to the next where the rock changes ([`open_part`]). `clear`
/// as in [`choose_with`].
pub fn along(
    rock: &dyn Rock,
    eval: &dyn Fn(f64) -> Frame,
    s0: f64,
    s1: f64,
    seed: u64,
    clear: &Clear,
    chain: Chain,
) -> Vec<Held> {
    let n = ((s1 - s0) / STEP).round().max(1.0) as usize;
    let at = |i: usize| s0 + (s1 - s0) * i as f64 / n as f64;
    let mut off: Vec<bool> = (0..=n).map(|i| off_ground(rock, &eval(at(i)))).collect();
    // A sliver of rock under the rails with air before it and after it is no bank: nothing
    // can be seated on it, so it does not part the open stretch it stands in (a support
    // there may still use it, as a column).
    let sliver = (SLIVER * n as f64 / (s1 - s0).max(1e-9)).round() as usize;
    let mut i = 0;
    while i <= n {
        if off[i] {
            i += 1;
            continue;
        }
        let a = i;
        while i <= n && !off[i] {
            i += 1;
        }
        if a > 0 && i <= n && i - a < sliver {
            off[a..i].fill(true);
        }
    }
    let mut out: Vec<Held> = Vec::new();
    // A stretch on the ground: the track's bed alone, or a ledge where there is a drop
    // beside it (read in windows, as an open part is).
    let ground = |out: &mut Vec<Held>, a: f64, b: f64| {
        if b - a < 1e-6 {
            return;
        }
        let m = if b - a < LEDGE_MIN {
            1
        } else {
            ((b - a) / WINDOW).ceil().max(1.0) as usize
        };
        for k in 0..m {
            let (w0, w1) = (
                a + (b - a) * k as f64 / m as f64,
                a + (b - a) * (k + 1) as f64 / m as f64,
            );
            let ledge = (b - a >= LEDGE_MIN)
                .then(|| choose_with(rock, eval, w0, w1, seed, Some(draw_key(a)), clear))
                .filter(|c| c.site.open.is_none())
                .and_then(|c| c.kind.map(|kind| (kind, c.timber)));
            let h = Held {
                s0: w0,
                s1: w1,
                by: ledge.map_or(By::Ground, |l| By::Support(l.0)),
                timber: ledge.map_or(0.0, |l| l.1),
            };
            match out.last_mut() {
                Some(last)
                    if last.by == By::Ground
                        && h.by == By::Ground
                        && (last.s1 - h.s0).abs() < 1e-6 =>
                {
                    last.s1 = h.s1
                }
                _ => out.push(h),
            }
        }
    };
    let (mut i, mut from) = (0, s0);
    while i <= n {
        if !off[i] {
            i += 1;
            continue;
        }
        let a = i;
        while i <= n && off[i] {
            i += 1;
        }
        // The open part with the metre of ground on either side of it, as `site` gives it.
        let (r0, r1) = (at(a.saturating_sub(1)).max(from), at(i.min(n)));
        let edges = (chain.edges.0 && r0 <= s0, chain.edges.1 && r1 >= s1);
        // The ground it may be read with: from the open part before it to the one after.
        let next = (i..=n).find(|&j| off[j]).map_or(s1, |j| at(j - 1));
        let part = open_part(
            rock,
            eval,
            (from, next.max(r1)),
            (r0, r1),
            seed,
            clear,
            Chain { edges, ..chain },
        );
        // A support stands where it was built, which is where the rock was found to open:
        // within a metre of where this reading has it.
        let (p0, p1) = (
            part.first().map_or(r0, |h| h.s0),
            part.last().map_or(r1, |h| h.s1),
        );
        ground(&mut out, from, p0);
        out.extend(part);
        from = p1.max(from);
    }
    ground(&mut out, from, s1);
    // Ground beside ground is one stretch, and so are two stretches of a ledge of one kind,
    // where one run of it stands over both.
    let mut joined: Vec<Held> = Vec::with_capacity(out.len());
    for h in out {
        let Some(last) = joined.last_mut() else {
            joined.push(h);
            continue;
        };
        let beside = (h.s0 - last.s1).abs() < 1e-6;
        match (last.by, h.by) {
            (By::Ground, By::Ground) if h.s0 - last.s1 < 1e-6 => last.s1 = last.s1.max(h.s1),
            (By::Support(a), By::Support(b))
                if a == b && beside && Family::of(a) == Some(Family::Ledge) =>
            {
                let run = Run {
                    kind: a,
                    s0: last.s0,
                    s1: h.s1,
                    eval,
                    rock,
                    key: 0,
                };
                match as_built(&run, true, clear) {
                    Some(timber) => {
                        last.s1 = h.s1;
                        last.timber = timber;
                    }
                    None => joined.push(h),
                }
            }
            _ => joined.push(h),
        }
    }
    joined
}

/// The timber of a run as built, if it may be there: its feet in the rock where it has to
/// `stand` by itself, and none of its timber in a cart's space. `clear` is asked frame by
/// frame and bay by bay, each with its own few metres of the track, so that a long run round
/// a spiral is not let off the lap under it.
fn as_built(run: &Run, stand: bool, clear: &Clear) -> Option<f64> {
    let (pitch, n) = run.pitch();
    let at = |k: u64| run.s0 + pitch * k as f64;
    let mut timber = 0.0;
    for k in 0..=n {
        let frame = run.frame(k);
        let (a, b) = ((at(k) - pitch).max(run.s0), (at(k) + pitch).min(run.s1));
        if (stand && !frame.sound) || !clear(&frame, a, b) {
            return None;
        }
        timber += frame.beams.iter().map(|b| b.len()).sum::<f64>();
        if k < n {
            let bay = run.bay(k);
            if (stand && !bay.sound) || !clear(&bay, at(k), at(k + 1)) {
                return None;
            }
            timber += bay.beams.iter().map(|b| b.len()).sum::<f64>();
        }
    }
    Some(timber)
}

/// What beginning a support or a bridge costs in the search along an open part, in metres of
/// timber: a joint to build where it meets the one before, and a frame more.
const HAND_OVER: f64 = 40.0;
/// What a metre of track that nothing holds costs there: more than any support.
const UNHELD: f64 = 1.0e4;
/// How far apart the two frames of a tower stand that two bridges meet on, metres.
const TOWER: f64 = 2.0;
/// What a bridge costs more there whose end on the ground finds no rock under it, in metres
/// of timber: more than seating a bridge elsewhere or a few bays of another support, far
/// less than leaving its stretch to nothing.
const LOOSE_END: f64 = 200.0;
/// What a metre under a member of a family costs more there for each place it comes after
/// the first in the seed's draw, in metres of timber: over a whole [`DRAW_FOR`] it is worth
/// a hand-over to the member drawn, over a few metres it is not.
const OFF_DRAW: f64 = 1.0;

/// [`along`] for one open part `r0..r1` of the track `lo..hi`: the ground lies under the
/// rails at its two ends (or the track's own end is there). What it gives depends on the
/// rock and on these numbers alone, so two readings of one part agree.
pub fn open_part(
    rock: &dyn Rock,
    eval: &dyn Fn(f64) -> Frame,
    (lo, hi): (f64, f64),
    (r0, r1): (f64, f64),
    seed: u64,
    clear: &Clear,
    how: Chain,
) -> Vec<Held> {
    let len = r1 - r0;
    // A choice's support where it was built.
    let one = |c: &Choice| {
        c.kind.map(|k| Held {
            s0: c.s0,
            s1: c.s1,
            by: By::Support(k),
            timber: c.timber,
        })
    };
    // The timber of one run of `kind` over `a..b` as built, if it may be there: clear of
    // every track's way, and with its feet in the rock if it has to `stand` by itself.
    let run = |kind: Kind, a: f64, b: f64, stand: bool| {
        as_built(
            &Run {
                kind,
                s0: a,
                s1: b,
                eval,
                rock,
                key: 0,
            },
            stand,
            clear,
        )
    };
    // Whether the ground lies under the rails at the part's start and at its end. Where it
    // does not, the end is the track's own, in the air, and what holds the track there is
    // the next link's to say (a junction's landing; W2j).
    let banks = (!off_ground(rock, &eval(r0)), !off_ground(rock, &eval(r1)));
    let loose = (how.edges.0 && !banks.0, how.edges.1 && !banks.1);
    // A bridge over `a..b`: its kind, its timber as built and where its ends are. An end that
    // lies on the ground (`on`) bears on the rock there. Where it finds none under it (a
    // bank that runs askew of the track: the banks are read under the rails, a truss's seats
    // are 1.9 m to each side of them), the end is taken back over the ground a metre at a
    // time, the least first, up to `back`, as [`chosen`] does; an end on a support rests
    // on its timber and is where it is. (review-w2, 23 December: of the bridges this search
    // laid over a deep hollow with a bank askew, every truss of 26 m and more ended 1.5 to
    // 2.5 m short of the rock on one side.) The first that is seated is the bridge: timber
    // in a cart's way is in it a metre further back too. Where no end finds a seat that far
    // back the bridge is kept where it was, rather than leave the track to nothing, and
    // said not to be seated (the last of what is given): dearer in the search by
    // [`LOOSE_END`], and for a tool to count as not held ([`crate::grown::Grown::loose`]).
    type Span = (Kind, f64, (f64, f64), bool);
    let span = |a: f64, b: f64, on: (bool, bool), back: (usize, usize)| -> Option<Span> {
        let built = |a: f64, b: f64, kind: Kind, seated: bool| -> Option<Span> {
            let timber = run(kind, a, b, false)?;
            let kind = strutted(kind, &|k| run(k, a, b, false).is_some());
            Some((kind, timber, (a, b), seated))
        };
        let most = (if on.0 { back.0 } else { 0 }, if on.1 { back.1 } else { 0 });
        for total in 0..=most.0 + most.1 {
            for d0 in total.saturating_sub(most.1)..=total.min(most.0) {
                let (a, b) = ((a - d0 as f64).max(lo), (b + (total - d0) as f64).min(hi));
                let Some(kind) = span_for(eval, a, b) else {
                    continue;
                };
                let ends = Run {
                    kind,
                    s0: a,
                    s1: b,
                    eval,
                    rock,
                    key: 0,
                };
                if (on.0 && !ends.seated(false)) || (on.1 && !ends.seated(true)) {
                    continue;
                }
                return built(a, b, kind, true);
            }
        }
        built(a, b, span_for(eval, a, b)?, false)
    };
    // One support for all of it, a little of the ground either side read with it so that a
    // gap has its banks.
    let whole = (len <= BRACED_REACH + GAP_SLACK + 2.0 * STEP)
        .then(|| {
            chosen(
                rock,
                eval,
                ((r0 - 6.0).max(lo), (r1 + 6.0).min(hi)),
                seed,
                None,
                clear,
                how.trestle_first,
            )
        })
        .filter(|c| c.site.open.is_some())
        .filter(|c| {
            use Family::{Astride, HalfShelf, Trestle, Wall};
            let stands = |k| {
                [HalfShelf, Wall, Trestle, Astride]
                    .iter()
                    .any(|f| f.kinds().contains(&k))
            };
            !(loose.0 || loose.1) || c.kind.is_some_and(stands)
        });
    if len <= ONE_SUPPORT {
        // One support; or, where nothing that fits the rock may be there (a half shelf
        // whose posts would stand in a lower lap's way), a bridge from bank to bank.
        let held = whole.as_ref().and_then(one).or_else(|| {
            if loose.0 || loose.1 {
                return None;
            }
            let (kind, timber, (s0, s1), _) = span(r0, r1, banks, (SEAT_BACK, SEAT_BACK))?;
            Some(Held {
                s0,
                s1,
                by: By::Span(kind),
                timber,
            })
        });
        let astride = || {
            let timber = run(Kind::Astride, r0, r1, true)?;
            Some(Held {
                s0: r0,
                s1: r1,
                by: By::Support(Kind::Astride),
                timber,
            })
        };
        let held = held.or_else(|| rock.holding().astride.then(astride)?);
        // (What one support cannot hold the search may still hold in part.)
        if held.is_some() || !rock.holding().astride {
            return vec![held.unwrap_or(Held {
                s0: r0,
                s1: r1,
                by: By::Nothing,
                timber: 0.0,
            })];
        }
    }
    // One search along the whole open part (review-w2, item 2), where windows used to choose
    // each for itself and changed support every few metres. Positions a frame apart; each
    // bay is the ground, or under a support of a kind that stands there, or under nothing;
    // a bridge goes from any position to any within its reach, seated at both ends on the
    // ground or on a support. The cheapest chain wins: its timber, and [`HAND_OVER`] for
    // every support or bridge begun.
    let base = FRAME_SPACING - 1e-9;
    let n = (len / base).ceil().max(1.0) as usize;
    let at = |k: usize| if k >= n { r1 } else { r0 + base * k as f64 };
    // A frame (`bay` false) or a bay of a run of `kind` at these positions: its timber, or
    // `None` where it may not be (no footing, or timber in a cart's space). Built once.
    type Pieces = HashMap<(Kind, usize, bool), Option<f64>>;
    let pieces: RefCell<Pieces> = RefCell::new(HashMap::new());
    let piece = |kind: Kind, k: usize, bay: bool| -> Option<f64> {
        if let Some(&known) = pieces.borrow().get(&(kind, k, bay)) {
            return known;
        }
        // The run they are taken from: a frame apart from the part's start, and the part's
        // last bay, which is shorter, by itself.
        let last = n == 1 || (bay && k == n - 1) || (!bay && k == n);
        let (s0, s1, i) = if last {
            (at(n - 1), r1, k - (n - 1))
        } else {
            (r0, at(n - 1), k)
        };
        let run = Run {
            kind,
            s0,
            s1,
            eval,
            rock,
            key: 0,
        };
        let (built, a, b) = if bay {
            (run.bay(i as u64), at(k), at(k + 1))
        } else {
            (run.frame(i as u64), at(k.saturating_sub(1)), at(k + 1))
        };
        let timber = (built.sound && clear(&built, a, b))
            .then(|| built.beams.iter().map(|b| b.len()).sum::<f64>() + 0.0);
        pieces.borrow_mut().insert((kind, k, bay), timber);
        timber
    };
    // What a bay admits: the ground and nothing else, or the kinds of running support its
    // rock fits (a half shelf, the wall's, a trestle). Every member of a family that stands
    // is a way to hold the bay, each at the family's least timber there (a family is chosen
    // by what it needs, its member by the seed) and a little dearer the later it comes in
    // the order drawn for this stretch ([`DRAW_FOR`], [`OFF_DRAW`]). So a long way round a
    // wall is not one kind of timber from end to end, and a run changes its kind where the
    // draw does only if the new kind stands long enough to be worth a hand-over. Each: the
    // kind built, the kind whose timber it is reckoned at, its place in the draw.
    let sites: Vec<Site> = (0..n).map(|k| site(rock, eval, at(k), at(k + 1))).collect();
    type Bay = (bool, Vec<(Kind, Kind, usize)>);
    let bays: Vec<Bay> = (0..n)
        .map(|k| {
            let site = &sites[k];
            if site.open.is_none() {
                return (true, Vec::new());
            }
            // A half shelf carries on for one bay past the rock it rests on, so that the
            // support before it or after it is not one bay long.
            let beside = |j: Option<usize>| {
                j.and_then(|j| sites.get(j))
                    .is_some_and(|s| s.open.is_some() && s.half)
            };
            let mut families = families_of(site);
            if !site.half && (beside(k.checked_sub(1)) || beside(Some(k + 1))) {
                families.insert(0, Family::HalfShelf);
            }
            let stands = |kind: Kind| {
                Some(piece(kind, k, false)? + piece(kind, k, true)? + piece(kind, k + 1, false)?)
            };
            let block = ((at(k) - r0 + 1e-6) / DRAW_FOR).floor() as u64;
            let draw =
                crate::rng::hash3(seed, crate::rng::hash3(draw_key(r0), block, 0x51a7), 0x5c4);
            let mut kinds = Vec::new();
            for family in families {
                if !matches!(family, Family::HalfShelf | Family::Wall | Family::Trestle) {
                    continue;
                }
                // The members that stand, in the order drawn: from one of them on, forwards
                // or back. Which one is first goes by how little timber each needs
                // ([`drawn`]).
                let standing: Vec<(Kind, f64)> = family
                    .kinds()
                    .iter()
                    .filter_map(|&kind| stands(kind).map(|t| (kind, t)))
                    .collect();
                let Some(least) = standing
                    .iter()
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|s| s.0)
                else {
                    continue;
                };
                let timbers: Vec<f64> = standing.iter().map(|s| s.1).collect();
                let m = standing.len();
                let first = drawn(&timbers, at(k + 1) - at(k), draw);
                let back = (draw / 100_000) % 2 == 1;
                kinds.extend(standing.iter().enumerate().map(|(i, &(kind, _))| {
                    let place = if back { first + m - i } else { i + m - first } % m;
                    (kind, least, place)
                }));
            }
            if rock.holding().astride && kinds.is_empty() && stands(Kind::Astride).is_some() {
                kinds.push((Kind::Astride, Kind::Astride, 0));
            }
            (false, kinds)
        })
        .collect();
    // A bridge from one position to another, seated at its ends: its kind, its timber and
    // where its ends are ([`span`]), if one spans that far clear of every cart's space.
    // `grounded`: it starts from the ground and not from a support. Its far end lies on
    // the ground where a bay of ground follows, and at the part's end. Built once.
    type Bridges = HashMap<(usize, usize, bool, bool, bool), Option<Span>>;
    let bridges: RefCell<Bridges> = RefCell::new(HashMap::new());
    // `towers`: whether its two ends lie on a tower, whose near frame is a metre before the
    // position.
    let bridge = |i: usize, j: usize, grounded: bool, towers: (bool, bool)| -> Option<Span> {
        if (loose.0 && i == 0) || (loose.1 && j == n) {
            return None;
        }
        let key = (i, j, grounded, towers.0, towers.1);
        if let Some(&known) = bridges.borrow().get(&key) {
            return known;
        }
        let on = (
            grounded && (i > 0 || banks.0),
            if j == n { banks.1 } else { bays[j].0 },
        );
        let back = (
            if i == 0 { SEAT_BACK } else { SEAT_IN },
            if j == n { SEAT_BACK } else { SEAT_IN },
        );
        let from = at(i) + if towers.0 { 0.5 * TOWER } else { 0.0 };
        let to = at(j) - if towers.1 { 0.5 * TOWER } else { 0.0 };
        let found = span(from, to, on, back);
        bridges.borrow_mut().insert(key, found);
        found
    };
    // (Round `rock-support`.) A tower for two bridges to meet on, where a frame stands and no run
    // of them does: two frames close together.
    let known: RefCell<HashMap<usize, Option<(Kind, f64)>>> = RefCell::new(HashMap::new());
    let tower = |j: usize| -> Option<(Kind, f64)> {
        if !rock.holding().astride || j == 0 || j == n {
            return None;
        }
        *(known.borrow_mut().entry(j)).or_insert_with(|| {
            let (a, b) = (at(j) - 0.5 * TOWER, at(j) + 0.5 * TOWER);
            [Kind::Trestle, Kind::Astride]
                .into_iter()
                .find_map(|k| run(k, a, b, true).map(|t| (k, t)))
        })
    };
    // The cheapest chain. Where it stands at a position: 0 on the ground or at the part's
    // start, 1 at a bridge's far end, 2 after a bay nothing holds, 3 and up on a support of
    // one kind; the last, at a bridge's far end on a tower.
    #[derive(Clone, Copy)]
    enum Step {
        Ground,
        Nothing,
        Run(Kind),
        /// Its kind, its timber, its two ends along the track.
        Bridge(Kind, f64, (f64, f64)),
        /// The same, and the tower at its far end.
        ToTower(Kind, f64, (f64, f64), (Kind, f64)),
    }
    let mut kinds: Vec<Kind> = Vec::new();
    for (_, admitted) in &bays {
        for &(kind, _, _) in admitted {
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
    }
    let states = 4 + kinds.len();
    let on_tower = states - 1;
    let mut best = vec![vec![f64::INFINITY; states]; n + 1];
    let mut came: Vec<Vec<Option<(usize, usize, Step)>>> = vec![vec![None; states]; n + 1];
    best[0][0] = 0.0;
    for k in 0..n {
        for s in 0..states {
            let cost = best[k][s];
            if !cost.is_finite() {
                continue;
            }
            let mut relax = |to: usize, state: usize, c: f64, step: Step| {
                if c < best[to][state] {
                    best[to][state] = c;
                    came[to][state] = Some((k, s, step));
                }
            };
            let (ground, admitted) = &bays[k];
            // (From a tower only another bridge goes on: it is a metre past the position.)
            if s == on_tower {
            } else if *ground {
                relax(k + 1, 0, cost, Step::Ground);
            } else {
                for &(kind, least, place) in admitted {
                    let (Some(frame0), Some(bay), Some(frame1)) = (
                        piece(least, k, false),
                        piece(least, k, true),
                        piece(least, k + 1, false),
                    ) else {
                        continue;
                    };
                    let state = 3 + kinds.iter().position(|&x| x == kind).unwrap_or(0);
                    let begun = if s == state { 0.0 } else { HAND_OVER + frame0 };
                    let off = OFF_DRAW * place as f64 * (at(k + 1) - at(k));
                    relax(
                        k + 1,
                        state,
                        cost + begun + bay + frame1 + off,
                        Step::Run(kind),
                    );
                }
                // Nothing under it: never at a bridge's far end, which needs a seat.
                if s != 1 {
                    relax(k + 1, 2, cost + UNHELD * (at(k + 1) - at(k)), Step::Nothing);
                }
            }
            // A bridge from here, where here is a seat: the ground, the part's start, a
            // support. Its far end is one too: after it only the ground or a support. Over
            // bays nothing else holds, or over any where a bridge may take a support's place.
            if s == 0 || s >= 3 {
                for j in k + 1..=n {
                    if at(j) - at(k) > BRACED_REACH {
                        break;
                    }
                    let (ground, admitted) = &bays[j - 1];
                    let over = how.bridge_over && !how.trestle_first;
                    let held = admitted.iter().any(|a| a.0 != Kind::Astride);
                    if !over && (*ground || held) {
                        break;
                    }
                    if let Some((of, extra)) = tower(j) {
                        let from = (s == on_tower, true);
                        if let Some((kind, timber, ends, seated)) = bridge(k, j, s == 0, from) {
                            let loose = if seated { 0.0 } else { LOOSE_END };
                            relax(
                                j,
                                on_tower,
                                cost + 2.0 * HAND_OVER + timber + extra + loose,
                                Step::ToTower(kind, timber, ends, (of, extra)),
                            );
                        }
                    }
                    let from = (s == on_tower, false);
                    if let Some((kind, timber, ends, seated)) = bridge(k, j, s == 0, from) {
                        let loose = if seated { 0.0 } else { LOOSE_END };
                        relax(
                            j,
                            1,
                            cost + HAND_OVER + timber + loose,
                            Step::Bridge(kind, timber, ends),
                        );
                    }
                }
            }
        }
    }
    let mut state = (0..states)
        .filter(|&s| s != on_tower)
        .min_by(|&a, &b| best[n][a].total_cmp(&best[n][b]))
        .unwrap_or(0);
    let mut chain: Vec<(usize, usize, Step)> = Vec::new();
    let mut k = n;
    while k > 0 {
        let Some((from, before, step)) = came[k][state] else {
            break;
        };
        chain.push((from, k, step));
        (k, state) = (from, before);
    }
    chain.reverse();
    if k != 0 {
        chain = vec![(0, n, Step::Nothing)];
    }
    // The chain as stretches: bays alike are one, and a support is built whole and tested
    // as built (in halves where that fails, though its bays stood one by one).
    let mut parts: Vec<Held> = Vec::new();
    let plain = |a: usize, b: usize, by: By, timber: f64| Held {
        s0: at(a),
        s1: at(b),
        by,
        timber,
    };
    let mut i = 0;
    while i < chain.len() {
        let (a, mut b, step) = chain[i];
        let alike = |x: Step, y: Step| match (x, y) {
            (Step::Ground, Step::Ground) | (Step::Nothing, Step::Nothing) => true,
            (Step::Run(p), Step::Run(q)) => p == q,
            _ => false,
        };
        while i + 1 < chain.len() && alike(step, chain[i + 1].2) {
            i += 1;
            b = chain[i].1;
        }
        i += 1;
        match step {
            Step::Ground => parts.push(plain(a, b, By::Ground, 0.0)),
            Step::Nothing => parts.push(plain(a, b, By::Nothing, 0.0)),
            Step::Bridge(kind, timber, (s0, s1)) => parts.push(Held {
                s0,
                s1,
                by: By::Span(kind),
                timber,
            }),
            Step::ToTower(kind, timber, (s0, s1), (of, extra)) => {
                parts.push(Held {
                    s0,
                    s1,
                    by: By::Span(kind),
                    timber,
                });
                parts.push(Held {
                    s0: s1,
                    s1: s1 + TOWER,
                    by: By::Support(of),
                    timber: extra,
                });
            }
            Step::Run(kind) => {
                let mut stack = vec![(a, b)];
                while let Some((a, b)) = stack.pop() {
                    match run(kind, at(a), at(b), true) {
                        Some(timber) => parts.push(plain(a, b, By::Support(kind), timber)),
                        None if b - a > 1 => {
                            let mid = (a + b) / 2;
                            stack.push((mid, b));
                            stack.push((a, mid));
                        }
                        None => match parts.last_mut() {
                            Some(last) if last.by == By::Nothing => last.s1 = at(b),
                            _ => parts.push(plain(a, b, By::Nothing, 0.0)),
                        },
                    }
                }
            }
        }
    }
    // A stretch nothing reaches, between two that are held: a bridge from one to the other,
    // if one spans it clear of every track's way.
    for k in 0..parts.len() {
        if parts[k].by != By::Nothing {
            continue;
        }
        let held = |h: Option<&Held>| h.is_none_or(|h| h.by != By::Nothing);
        let (before, after) = (
            k.checked_sub(1).and_then(|j| parts.get(j)),
            parts.get(k + 1),
        );
        if !(held(before) && held(after)) {
            continue;
        }
        if (loose.0 && before.is_none()) || (loose.1 && after.is_none()) {
            continue;
        }
        // Its end lies on the ground beside a stretch of ground and at the part's own end.
        let grounded = |h: Option<&Held>, bank: bool| h.map_or(bank, |h| h.by == By::Ground);
        let on = (grounded(before, banks.0), grounded(after, banks.1));
        let back = (
            if before.is_none() { SEAT_BACK } else { SEAT_IN },
            if after.is_none() { SEAT_BACK } else { SEAT_IN },
        );
        if let Some((kind, timber, (s0, s1), _)) = span(parts[k].s0, parts[k].s1, on, back) {
            parts[k] = Held {
                s0,
                s1,
                by: By::Span(kind),
                timber,
            };
        }
    }
    // A bridge seated back lies over the ground it bears on: that much of the ground beside
    // it is the bridge's.
    for k in 0..parts.len() {
        if !matches!(parts[k].by, By::Span(_)) {
            continue;
        }
        let (a, b) = (parts[k].s0, parts[k].s1);
        if let Some(before) = k.checked_sub(1).map(|j| &mut parts[j]) {
            if before.by == By::Ground {
                before.s1 = before.s1.min(a);
            }
        }
        if let Some(after) = parts.get_mut(k + 1) {
            if after.by == By::Ground {
                after.s0 = after.s0.max(b);
            }
        }
    }
    parts.retain(|h| h.by != By::Ground || h.s1 - h.s0 > 1e-6);
    // One support for all of it, where there is one, rather than a chain that leaves a
    // stretch unheld; otherwise whichever costs less, a hand-over counted as in the search.
    let held = |h: &[Held]| h.iter().all(|h| h.by != By::Nothing);
    let cost = |h: &[Held]| {
        h.iter()
            .map(|h| match h.by {
                By::Support(_) | By::Span(_) => h.timber + HAND_OVER,
                By::Ground | By::Nothing => 0.0,
            })
            .sum::<f64>()
    };
    // With `trestle_first` a truss over all of it does not take the place of a chain that
    // holds every metre with a trestle in it: there the truss is for the part whose floor is
    // too deep for a trestle, from tower to tower, and the chain has it.
    let is = |h: &Held, family: Family| matches!(h.by, By::Support(k) | By::Span(k) if Family::of(k) == Some(family));
    let towers = how.trestle_first && parts.iter().any(|h| is(h, Family::Trestle));
    match whole.as_ref().and_then(one) {
        Some(w) if !held(&parts) => vec![w],
        Some(w) if w.timber + HAND_OVER <= cost(&parts) && !(towers && is(&w, Family::Braced)) => {
            vec![w]
        }
        _ => parts,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::density::{DensityField, DensityParams};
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
                    Hold::Chain(..) => unreachable!("not on this lap"),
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

    /// A made-up rock for [`along`]: a level track along z, 10 m over a floor, that comes out
    /// of a wall. The wall's face draws back from the rails (rock is left of the face), and
    /// further on the floor drops away for a while; then the rock is whole again.
    struct Wall;

    impl Wall {
        const RAILS: f64 = 10.0;

        /// Where the wall's face is at `z` (rock at lesser x) and how high the floor.
        fn face(z: f64) -> (f64, f64) {
            let face = if !(20.0..150.0).contains(&z) {
                5.0
            } else if z < 60.0 {
                // From the centre line to 6 m off it.
                -(z - 20.0) * 0.15
            } else {
                // Out of a bracket's reach.
                -6.0 - (z - 60.0) * 0.6
            };
            let floor = if (110.0..140.0).contains(&z) {
                -40.0
            } else {
                0.0
            };
            (face, floor)
        }
    }

    impl Rock for Wall {
        fn solid(&self, p: DVec3) -> bool {
            let (face, floor) = Wall::face(p.z);
            // The track's own cut, as the caves' layer makes it.
            let cut = p.x.hypot(p.y - (Wall::RAILS + 1.3)) < 2.4;
            (p.x < face || p.y < floor) && !cut
        }

        fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3> {
            let mut t = 0.0;
            while t <= max {
                if self.solid(from + dir * t) {
                    return Some(from + dir * t);
                }
                t += 0.05;
            }
            None
        }
    }

    /// The supports hand over to one another along a track as the rock round it changes
    /// (user, 2026-12-20): on the ground in its cut, then held from the wall while the wall
    /// is near, then on a trestle from the floor, then a bridge over the part with no floor
    /// in reach, and on the ground again. Nothing is left unheld.
    #[test]
    fn the_supports_hand_over_as_the_rock_draws_back() {
        let eval = |s: f64| Frame {
            pos: DVec3::new(0.0, Wall::RAILS, s),
            tangent: DVec3::Z,
            up: DVec3::Y,
            right: DVec3::Z.cross(DVec3::Y),
            curvature: DVec3::ZERO,
        };
        let held = along(
            &Wall,
            &eval,
            0.0,
            170.0,
            7,
            &|_, _, _| true,
            Chain::default(),
        );
        for h in &held {
            println!(
                "{:6.1} to {:6.1}: {:?}, {:.0} m of timber",
                h.s0, h.s1, h.by, h.timber
            );
        }
        assert!(
            held.iter().all(|h| h.by != By::Nothing),
            "a stretch is unheld"
        );
        // End to end, nothing left out.
        assert!(held[0].s0 == 0.0 && held.last().unwrap().s1 == 170.0);
        assert!(held.windows(2).all(|w| (w[0].s1 - w[1].s0).abs() < 1e-6));
        let family = |h: &Held| match h.by {
            By::Support(k) => Family::of(k),
            _ => None,
        };
        let first = |want: &dyn Fn(&Held) -> bool| held.iter().position(want);
        let ground = first(&|h| h.by == By::Ground).unwrap();
        let wall = first(&|h| matches!(family(h), Some(Family::Wall | Family::HalfShelf)))
            .expect("held from the wall");
        let trestle = first(&|h| family(h) == Some(Family::Trestle)).expect("a trestle");
        let bridge = first(&|h| {
            matches!(h.by, By::Span(_))
                || matches!(
                    family(h),
                    Some(Family::Beams | Family::Strutted | Family::Braced)
                )
        })
        .expect("a bridge");
        assert!(
            ground < wall && wall < trestle && trestle < bridge,
            "{held:#?}"
        );
        assert_eq!(held.last().unwrap().by, By::Ground);
        // The wall holds it while it is near, the trestle takes over where it is not.
        let at = |s: f64| held.iter().find(|h| h.s0 <= s && s < h.s1).unwrap();
        assert!(
            matches!(family(at(40.0)), Some(Family::Wall)),
            "{:?}",
            at(40.0)
        );
        assert_eq!(family(at(90.0)), Some(Family::Trestle), "{:?}", at(90.0));
        // The chain is searched as a whole, with a cost to every hand-over: one support of
        // each kind the rock asks for, not one at every change of a few metres.
        assert!(
            held.iter().filter(|h| h.by != By::Ground).count() <= 5,
            "{held:#?}"
        );
        // Where a bridge may take the place of supports that stand, the same track is held
        // with less timber, on towers with trusses between them, and nothing is unheld.
        let over = along(
            &Wall,
            &eval,
            0.0,
            170.0,
            7,
            &|_, _, _| true,
            Chain {
                bridge_over: true,
                ..Chain::default()
            },
        );
        let timber = |held: &[Held]| held.iter().map(|h| h.timber).sum::<f64>();
        assert!(over.iter().all(|h| h.by != By::Nothing), "{over:#?}");
        assert!(over.windows(2).all(|w| (w[0].s1 - w[1].s0).abs() < 1e-6));
        assert!(timber(&over) < 0.8 * timber(&held), "{over:#?}");
        let spans = |held: &[Held]| held.iter().filter(|h| matches!(h.by, By::Span(_))).count();
        assert!(spans(&over) > spans(&held), "{over:#?}");
    }

    /// Rock under everything with `x` less than its number, up to the height 0; air beside
    /// it and over it. A rim that runs along a track heading +Z.
    struct Rim(f64);

    impl Rock for Rim {
        fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3> {
            (0..=(max / 0.02) as usize)
                .map(|i| from + dir * (i as f64 * 0.02))
                .find(|&p| self.solid(p))
        }

        fn solid(&self, p: DVec3) -> bool {
            p.y < 0.0 && p.x < self.0
        }
    }

    /// A rail over a drop is not on the ground, whatever is under the rails' middle
    /// (review-w2, item 14: a lap's rail ran 15 m over its pit and was read as on rock).
    #[test]
    fn a_rail_over_a_drop_is_not_on_the_ground() {
        let f = Frame {
            pos: DVec3::new(0.0, 0.3, 0.0),
            tangent: DVec3::Z,
            up: DVec3::Y,
            right: DVec3::Z.cross(DVec3::Y),
            curvature: DVec3::ZERO,
        };
        // The rim 0.3 m beside the middle: rock under the middle, none under one rail.
        assert!(floor_under(&Rim(0.3), &f, 3.0).is_some_and(|d| d < ON_GROUND));
        assert!(off_ground(&Rim(0.3), &f));
        // The rim past the ties' ends: on the ground. No rock under the middle: off it.
        assert!(!off_ground(&Rim(1.0), &f));
        assert!(off_ground(&Rim(-1.0), &f));
        // And the stretch is read as a half shelf's: the ground under one side only.
        let eval = |s: f64| Frame {
            pos: DVec3::new(0.0, 0.3, s),
            ..f
        };
        let read = site(&Rim(0.3), &eval, 0.0, 12.0);
        assert!(read.open.is_some() && read.half, "{read:?}");
    }

    /// A level track that turns at `r` metres (to its right).
    fn round(r: f64) -> impl Fn(f64) -> Frame {
        move |s: f64| {
            let a = s / r;
            let tangent = DVec3::new(a.cos(), 0.0, a.sin());
            Frame {
                pos: DVec3::new(r * a.sin(), 0.0, r * (1.0 - a.cos())),
                tangent,
                up: DVec3::Y,
                right: tangent.cross(DVec3::Y),
                curvature: DVec3::ZERO,
            }
        }
    }

    /// Rock up to the height 0, but for a chasm across a track that heads +Z: from 0 to
    /// its first number along the track, its floor its second number down.
    struct Chasm(f64, f64);

    impl Rock for Chasm {
        fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3> {
            (0..=(max / 0.05) as usize)
                .map(|i| from + dir * (i as f64 * 0.05))
                .find(|&p| self.solid(p))
        }

        fn solid(&self, p: DVec3) -> bool {
            p.y < if p.z > 0.0 && p.z < self.0 {
                -self.1
            } else {
                0.0
            }
        }
    }

    /// The long bridge has its struts wherever the rock takes them (the user, 20 December:
    /// "second bridge is better", "should have the bottom struts"; review-w2, 22 December:
    /// over a chasm 30 m across and 18 m deep it had none, the plain truss being lighter).
    #[test]
    fn a_long_bridge_over_a_chasm_has_struts() {
        let eval = |s: f64| Frame {
            pos: DVec3::new(0.0, 0.3, s),
            tangent: DVec3::Z,
            up: DVec3::Y,
            right: DVec3::Z.cross(DVec3::Y),
            curvature: DVec3::ZERO,
        };
        for bridge_over in [false, true] {
            let rock = Chasm(30.0, 18.0);
            let chain = Chain {
                bridge_over,
                ..Chain::default()
            };
            let held = along(&rock, &eval, -30.0, 60.0, 7, &|_, _, _| true, chain);
            let over: Vec<&Held> = held.iter().filter(|h| h.s1 > 2.0 && h.s0 < 28.0).collect();
            assert!(
                matches!(over[..], [h] if h.by == By::Span(Kind::Framed)
                    || h.by == By::Support(Kind::Framed)),
                "{held:?}"
            );
        }
    }

    /// Where the rails end at a jump over a chasm, nothing beyond holds a bridge up: what
    /// holds the edge stands on the floor, or, where no support reaches it, nothing does and
    /// the rock is asked for more (round `rock-support`, 27 December: a truss ended in the air).
    #[test]
    fn no_bridge_ends_in_the_air_at_a_jump() {
        let eval = |s: f64| Frame {
            pos: DVec3::new(0.0, 0.3, s),
            tangent: DVec3::Z,
            up: DVec3::Y,
            right: DVec3::Z.cross(DVec3::Y),
            curvature: DVec3::ZERO,
        };
        for (wide, deep, stands) in [(60.0, 10.0, true), (60.0, 30.0, false)] {
            for ahead in [true, false] {
                let edges = (!ahead, ahead);
                let how = Chain {
                    edges,
                    ..Chain::default()
                };
                let rock = Chasm(wide, deep);
                let (a, b) = if ahead { (-30.0, 24.0) } else { (36.0, 90.0) };
                let held = along(&rock, &eval, a, b, 7, &|_, _, _| true, how);
                let edge = if ahead { held.last() } else { held.first() }.expect("some");
                let trestle = edge.by == By::Support(Kind::Trestle);
                let fine = if stands {
                    trestle
                } else {
                    edge.by == By::Nothing
                };
                assert!(fine, "{deep} m, ahead {ahead}: {held:?}");
            }
        }
    }

    /// The two rules offered for "bridge or trestle" over a short hollow (DECISIONS
    /// 2026-12-20), on a chasm 30 m across with its floor 10 m down: by the least timber a
    /// bridge stands over it, and with [`Chain::trestle_first`] a trestle does. Where the
    /// floor is out of a trestle's reach (18 m down) it is a bridge under either rule.
    #[test]
    fn a_trestle_goes_before_a_bridge_only_where_that_is_asked() {
        let eval = |s: f64| Frame {
            pos: DVec3::new(0.0, 0.3, s),
            tangent: DVec3::Z,
            up: DVec3::Y,
            right: DVec3::Z.cross(DVec3::Y),
            curvature: DVec3::ZERO,
        };
        let over = |rock: &dyn Rock, wide: f64, trestle_first: bool| -> Vec<By> {
            let chain = Chain {
                trestle_first,
                ..Chain::default()
            };
            along(rock, &eval, -30.0, 60.0, 7, &|_, _, _| true, chain)
                .iter()
                .filter(|h| h.s1 > 2.0 && h.s0 < wide - 2.0)
                .map(|h| h.by)
                .collect()
        };
        let bridge = |by: &By| {
            matches!(
                by,
                By::Span(_) | By::Support(Kind::Framed | Kind::FramedPlain)
            )
        };
        let least = over(&Chasm(30.0, 10.0), 30.0, false);
        assert!(least.len() == 1 && bridge(&least[0]), "{least:?}");
        let first = over(&Chasm(30.0, 10.0), 30.0, true);
        assert_eq!(first, vec![By::Support(Kind::Trestle)]);
        let deep = over(&Chasm(30.0, 18.0), 30.0, true);
        assert!(deep.len() == 1 && bridge(&deep[0]), "{deep:?}");
        // The rule is about the truss: a short gap keeps its beam bridge under either (over
        // 12 m a trestle needs three times its timber; review-w2, 23 December).
        for trestle_first in [false, true] {
            let short = over(&Chasm(12.0, 10.0), 12.0, trestle_first);
            assert!(
                matches!(short[..], [By::Support(Kind::Beams | Kind::Strutted)]),
                "{trestle_first}: {short:?}"
            );
        }
        // A pit too deep for a trestle in the floor of a hollow that is not: by the least
        // timber one truss over all of it; with a trestle first, trestles, and a bridge from
        // tower to tower over the pit alone.
        let pit = Pit(34.0, 15.0, (15.0, 19.0), 40.0);
        let least = over(&pit, 34.0, false);
        assert!(
            matches!(least[..], [By::Support(Kind::Framed | Kind::FramedPlain)]),
            "{least:?}"
        );
        let first = over(&pit, 34.0, true);
        let trestles = first
            .iter()
            .filter(|by| **by == By::Support(Kind::Trestle))
            .count();
        let spans = first.iter().filter(|by| matches!(by, By::Span(_))).count();
        assert!(trestles == 2 && spans == 1 && first.len() == 3, "{first:?}");
    }

    /// [`Chasm`] with a pit in its floor: between its third numbers along the track the
    /// floor is its fourth number down.
    struct Pit(f64, f64, (f64, f64), f64);

    impl Rock for Pit {
        fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3> {
            (0..=(max / 0.05) as usize)
                .map(|i| from + dir * (i as f64 * 0.05))
                .find(|&p| self.solid(p))
        }

        fn solid(&self, p: DVec3) -> bool {
            let floor = if p.z > self.2 .0 && p.z < self.2 .1 {
                self.3
            } else {
                self.1
            };
            p.y < if p.z > 0.0 && p.z < self.0 {
                -floor
            } else {
                0.0
            }
        }
    }

    /// [`Chasm`], its far bank its third number further on to the right of the track's
    /// rails: a bank that runs askew.
    struct Askew(f64, f64, f64);

    impl Rock for Askew {
        fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3> {
            (0..=(max / 0.05) as usize)
                .map(|i| from + dir * (i as f64 * 0.05))
                .find(|&p| self.solid(p))
        }

        fn solid(&self, p: DVec3) -> bool {
            let far = self.0 + if p.x > 1.0 { self.2 } else { 0.0 };
            p.y < if p.z > 0.0 && p.z < far { -self.1 } else { 0.0 }
        }
    }

    /// A bridge's seat lies back from a bank that runs askew of the track: the banks are
    /// read under the rails, a truss's seats are 1.9 m to each side of them, and with one
    /// of the four over air the truss had not stood at all, so a trestle took a hollow a
    /// bridge was lighter over. Its end is a metre or two further back, on rock. The same
    /// where the floor is out of a trestle's reach (19 m down): there the bridge comes from
    /// the search along the open part, which asked for no rock under its ends, and it ended
    /// 1.5 m short of the bank on one side (review-w2, 23 December).
    #[test]
    fn a_bridge_is_seated_back_from_a_bank_that_runs_askew() {
        let eval = |s: f64| Frame {
            pos: DVec3::new(0.0, 0.3, s),
            tangent: DVec3::Z,
            up: DVec3::Y,
            right: DVec3::Z.cross(DVec3::Y),
            curvature: DVec3::ZERO,
        };
        let over = |rock: &dyn Rock| -> Vec<Held> {
            along(
                rock,
                &eval,
                -30.0,
                60.0,
                7,
                &|_, _, _| true,
                Chain::default(),
            )
            .into_iter()
            .filter(|h| h.s1 > 2.0 && h.s0 < 28.0)
            .collect()
        };
        for deep in [10.0, 19.0, 30.0] {
            let square = over(&Chasm(30.0, deep));
            let askew = over(&Askew(30.0, deep, 1.5));
            for held in [&square, &askew] {
                assert!(
                    matches!(held[..], [h] if h.by == By::Support(Kind::Framed)
                        || h.by == By::Span(Kind::Framed)),
                    "{deep} m deep: {held:?}"
                );
            }
            assert!(
                askew[0].s1 > square[0].s1 + 0.9 && askew[0].s1 < square[0].s1 + 3.1,
                "{deep} m deep: {square:?} {askew:?}"
            );
            // As built over that stretch it stands: every seat on rock.
            let rock = Askew(30.0, deep, 1.5);
            let built = Run {
                kind: Kind::Framed,
                s0: askew[0].s0,
                s1: askew[0].s1,
                eval: &eval,
                rock: &rock,
                key: 0,
            }
            .all();
            assert!(built.sound, "{deep} m deep");
        }
    }

    /// A bridge is straight and the track on it may not be: long beams only where the track
    /// bows no more than a deck is wide off their line ([`DECK_BOW`]), a truss where under
    /// half a metre, nothing on a bend tighter than that (review-w2, item 14: the rails of
    /// a bridge on a bend ran 0.47 m beside its beams).
    #[test]
    fn a_bridge_is_offered_only_where_the_track_is_straight_enough() {
        let straight = round(1e7);
        assert!(bow(&straight, 0.0, 30.0) < 1e-3);
        assert!((bow(&round(12.0), 0.0, 8.0) - 0.66).abs() < 0.03);
        assert_eq!(span_for(&straight, 0.0, 10.0), Some(Kind::Beams));
        assert_eq!(span_for(&straight, 0.0, 30.0), Some(Kind::FramedPlain));
        assert_eq!(span_for(&straight, 0.0, 40.0), None);
        // On a 12 m turn beams as far as they reach; on an 8 m turn 12.5 m bows 2.4 m off
        // their line, which no deck is wide enough for.
        assert_eq!(span_for(&round(12.0), 0.0, 8.0), Some(Kind::Beams));
        assert_eq!(span_for(&round(12.0), 0.0, 13.0), Some(Kind::Beams));
        assert_eq!(span_for(&round(8.0), 0.0, 12.5), None);
        // A truss on a gentle bend, not on one where it would bend over half a metre.
        assert_eq!(span_for(&round(100.0), 0.0, 18.0), Some(Kind::FramedPlain));
        assert_eq!(span_for(&round(40.0), 0.0, 20.0), None);
    }

    /// A beam bridge on a bend lays more long beams on the side the track bows to: all the
    /// way over, each rail runs within a beam's width of a long beam's middle. On straight
    /// track it is the two beams it was.
    #[test]
    fn a_beam_bridge_on_a_bend_has_a_beam_near_each_rail() {
        use crate::timber::GAUGE_HALF;
        let long = |eval: &dyn Fn(f64) -> Frame| -> Vec<Beam> {
            Run {
                kind: Kind::Beams,
                s0: 0.0,
                s1: 8.0,
                eval,
                rock: &Rim(-1e6),
                key: 0,
            }
            .all()
            .beams
            .into_iter()
            .filter(|b| b.len() > 6.0)
            .collect()
        };
        assert_eq!(long(&round(1e7)).len(), 2);
        let eval = round(12.0);
        let beams = long(&eval);
        assert_eq!(beams.len(), 5, "{beams:?}");
        // The plan distance from a point to a beam's middle line.
        let beside = |p: DVec3, b: &Beam| {
            let (d, to) = (b.b - b.a, p - b.a);
            (to.x * d.z - to.z * d.x).abs() / d.x.hypot(d.z)
        };
        for i in 0..=16 {
            let f = eval(8.0 * i as f64 / 16.0);
            for x in [-GAUGE_HALF, GAUGE_HALF] {
                let rail = f.pos + f.right * x;
                let near = beams.iter().map(|b| beside(rail, b)).fold(9.0, f64::min);
                assert!(near < 0.24, "a rail {near:.2} m from any beam at {i}");
            }
        }
    }
}
