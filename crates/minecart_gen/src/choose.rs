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

use crate::around::EYE;
use crate::supports::{ground, kerb_point, wall_side, Built, Kind, Rock, Run};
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

/// The floor straight under the rails at `f`, metres under the rail plane, if there is one
/// within `reach` (what [`crate::around::around`] calls the floor).
pub fn floor_under(rock: &dyn Rock, f: &Frame, reach: f64) -> Option<f64> {
    rock.hit(f.pos + DVec3::Y * EYE, -DVec3::Y, reach + EYE)
        .map(|hit| f.pos.y - hit.y)
}

/// Reads the stretch from `s0` to `s1`.
pub fn site(rock: &dyn Rock, eval: &dyn Fn(f64) -> Frame, s0: f64, s1: f64) -> Site {
    let field = rock;
    let n = ((s1 - s0) / STEP).round().max(1.0) as usize;
    let at = |i: usize| s0 + (s1 - s0) * i as f64 / n as f64;
    let floors: Vec<Option<f64>> = (0..=n)
        .map(|i| floor_under(rock, &eval(at(i)), 60.0))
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
    let field = rock;
    let site = site(field, eval, s0, s1);
    let (r0, r1) = site.open.unwrap_or((s0, s1));
    let families = families_of(&site);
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
        (built.sound && clear(&built, r0, r1))
            .then(|| built.beams.iter().map(|b| b.len()).sum::<f64>() + 0.0)
    };
    let mut fits: Vec<(Family, f64, (Kind, f64))> = Vec::new();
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
        let draw = pick.unwrap_or(r0.to_bits());
        let pick = stand[(crate::rng::hash3(seed, draw, 0x5c4) % stand.len() as u64) as usize];
        fits.push((family, least, pick));
    }
    fits.sort_by(|a, b| a.1.total_cmp(&b.1));
    Choice {
        site,
        kind: fits.first().map(|f| f.2 .0),
        s0: r0,
        s1: r1,
        timber: fits.first().map_or(0.0, |f| f.2 .1),
        fits: fits.iter().map(|f| (f.0, f.1)).collect(),
    }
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

/// The bridge for a gap of `len` metres between two supports, if any spans it.
fn span_for(len: f64) -> Option<Kind> {
    let gap = len - GAP_SLACK;
    if gap <= BEAM_REACH {
        Some(Kind::Beams)
    } else if gap <= BRACED_REACH {
        Some(Kind::FramedPlain)
    } else {
        None
    }
}

/// What holds the track from `s0` to `s1`, stretch by stretch in order: the ground where it
/// lies under the rails, and over every open part the supports that fit there with the
/// least timber, one handing over to the next where the rock changes ([`WINDOW`]). `clear`
/// as in [`choose_with`].
pub fn along(
    rock: &dyn Rock,
    eval: &dyn Fn(f64) -> Frame,
    s0: f64,
    s1: f64,
    seed: u64,
    clear: &Clear,
) -> Vec<Held> {
    let n = ((s1 - s0) / STEP).round().max(1.0) as usize;
    let at = |i: usize| s0 + (s1 - s0) * i as f64 / n as f64;
    let mut off: Vec<bool> = (0..=n)
        .map(|i| floor_under(rock, &eval(at(i)), ON_GROUND + 1.0).is_none_or(|d| d > ON_GROUND))
        .collect();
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
                .then(|| choose_with(rock, eval, w0, w1, seed, Some(a.to_bits()), clear))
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
        // The ground it may be read with: from the open part before it to the one after.
        let next = (i..=n).find(|&j| off[j]).map_or(s1, |j| at(j - 1));
        let part = open_part(rock, eval, (from, next.max(r1)), (r0, r1), seed, clear);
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
    // Ground beside ground is one stretch.
    let mut joined: Vec<Held> = Vec::with_capacity(out.len());
    for h in out {
        match joined.last_mut() {
            Some(last) if last.by == By::Ground && h.by == By::Ground && h.s0 - last.s1 < 1e-6 => {
                last.s1 = last.s1.max(h.s1)
            }
            _ => joined.push(h),
        }
    }
    joined
}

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
        let built = Run {
            kind,
            s0: a,
            s1: b,
            eval,
            rock,
            key: 0,
        }
        .all();
        ((built.sound || !stand) && clear(&built, a, b))
            .then(|| built.beams.iter().map(|b| b.len()).sum::<f64>() + 0.0)
    };
    // One support for all of it, a little of the ground either side read with it so that a
    // gap has its banks.
    let whole = (len <= BRACED_REACH + GAP_SLACK + 2.0 * STEP)
        .then(|| {
            choose_with(
                rock,
                eval,
                (r0 - 6.0).max(lo),
                (r1 + 6.0).min(hi),
                seed,
                None,
                clear,
            )
        })
        .filter(|c| c.site.open.is_some());
    if len <= ONE_SUPPORT {
        // One support; or, where nothing that fits the rock may be there (a half shelf
        // whose posts would stand in a lower lap's way), a bridge from bank to bank.
        let held = whole.as_ref().and_then(one).or_else(|| {
            let kind = span_for(len)?;
            run(kind, r0, r1, false).map(|timber| Held {
                s0: r0,
                s1: r1,
                by: By::Span(kind),
                timber,
            })
        });
        return vec![held.unwrap_or(Held {
            s0: r0,
            s1: r1,
            by: By::Nothing,
            timber: 0.0,
        })];
    }
    // Window by window. The draw among a family's members is the same for a few windows
    // running ([`DRAW_FOR`]) and then made again, so that a long way round a wall is not
    // one kind of timber from end to end, nor another at every window.
    let m = (len / WINDOW).ceil().max(1.0) as usize;
    let draw_of = |w0: f64| {
        let block = ((w0 - r0 + 1e-6) / DRAW_FOR).floor() as u64;
        Some(crate::rng::hash3(r0.to_bits(), block, 0x51a7))
    };
    let mut windows: Vec<Held> = Vec::new();
    // A window nothing fits is read again in halves, down to about a frame's spacing, so
    // that a support ends where the rock it needs does and not at the window's end.
    let mut todo: Vec<(f64, f64)> = (0..m)
        .rev()
        .map(|k| {
            (
                r0 + len * k as f64 / m as f64,
                r0 + len * (k + 1) as f64 / m as f64,
            )
        })
        .collect();
    while let Some((w0, w1)) = todo.pop() {
        let c = choose_with(rock, eval, w0, w1, seed, draw_of(w0), clear);
        let plain = |a: f64, b: f64, by: By| Held {
            s0: a,
            s1: b,
            by,
            timber: 0.0,
        };
        let Some((o0, o1)) = c.site.open else {
            windows.push(plain(w0, w1, By::Ground));
            continue;
        };
        let Some(held) = one(&c) else {
            if w1 - w0 > 1.5 * crate::supports::FRAME_SPACING {
                let mid = 0.5 * (w0 + w1);
                todo.push((mid, w1));
                todo.push((w0, mid));
            } else {
                windows.push(plain(w0, w1, By::Nothing));
            }
            continue;
        };
        // The window's support, and the ground this reading found before and after it.
        if o0 - w0 > 1e-6 {
            windows.push(plain(w0, o0, By::Ground));
        }
        windows.push(held);
        if w1 - o1 > 1e-6 {
            windows.push(plain(o1, w1, By::Ground));
        }
    }
    // Neighbours alike are one: the ground and a stretch nothing reaches as they are, a
    // support if one run of it stands over all of them (else in halves of them).
    let alike = |a: &Held, b: &Held| a.by == b.by && (a.s1 - b.s0).abs() < 1e-6;
    let mut groups: Vec<Vec<Held>> = Vec::new();
    for h in windows {
        match groups.last_mut() {
            Some(g) if alike(g.last().unwrap(), &h) => g.push(h),
            _ => groups.push(vec![h]),
        }
    }
    let mut parts: Vec<Held> = Vec::new();
    let mut stack: Vec<Vec<Held>> = groups.into_iter().rev().collect();
    while let Some(g) = stack.pop() {
        let (first, last) = (g[0], g[g.len() - 1]);
        let by = first.by;
        let joined = match by {
            _ if g.len() == 1 => Some(first.timber),
            By::Support(kind) => run(kind, first.s0, last.s1, true),
            _ => Some(0.0),
        };
        match joined {
            Some(timber) => parts.push(Held {
                s0: first.s0,
                s1: last.s1,
                by,
                timber,
            }),
            None => {
                let (a, b) = g.split_at(g.len() / 2);
                stack.push(b.to_vec());
                stack.push(a.to_vec());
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
        let (a, b) = (parts[k].s0, parts[k].s1);
        if let Some((kind, timber)) =
            span_for(b - a).and_then(|kind| run(kind, a, b, false).map(|t| (kind, t)))
        {
            parts[k].by = By::Span(kind);
            parts[k].timber = timber;
        }
    }
    // One support with its feet in the rock, where there is one, rather than windows that
    // leave a span or nothing; otherwise the least timber.
    let sound = |h: &[Held]| {
        h.iter()
            .all(|h| matches!(h.by, By::Support(_) | By::Ground))
    };
    let total = |h: &[Held]| h.iter().map(|h| h.timber).sum::<f64>();
    match whole.as_ref().and_then(one) {
        Some(w) if !sound(&parts) || w.timber <= total(&parts) => vec![w],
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
        let held = along(&Wall, &eval, 0.0, 170.0, 7, &|_, _, _| true);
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
    }
}
