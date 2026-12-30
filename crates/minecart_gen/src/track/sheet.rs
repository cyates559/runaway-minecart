//! Tracks side by side (round `yard-1`, the lanes): a **sheet** is a stretch where several
//! tracks run beside each other, part and meet. It is laid at once, every track of it one
//! drawn segment ([`super::Show::Drawn`]), and the cart rides over it on segments of its own
//! that are never drawn ([`super::Show::Ridden`]), laid only as far as the next choices.
//!
//! Every track of a sheet is measured by how far **along the sheet** it has come, not by its
//! own length: a change of lane of 36 m is 0.2 m longer than going straight on, and counting
//! it as 36 keeps all tracks at the same arc length where they lie side by side. So every way
//! over a sheet is equally long, all of them end on the one track that goes on, and nothing
//! behind the sheet has to be laid twice.

use super::graph::{
    BlockKind, Boulder, Damage, Fallen, Hazard, HazardKind, Mangled, RailEnd, Route, Side,
    SwitchKind, WideSets,
};
use super::piece::Piece;
use super::planner::OBSTACLE_PHI_SLACK;
use super::section::{obstacle_inner, CART_LENGTH};
use super::turtle::TurtleState;
use crate::tnt::TntCart;

/// How near a track may lie beside another whose slide of rock ([`Fallen::Slide`]) comes down on
/// that side, metres from middle to middle: the slide's big rocks reach 3.25 m, and a cart that
/// leans toward them needs the rest. (Loose rocks and slabs leave a lane 2.7 m away free.)
const SLIDE_CLEAR: f64 = 4.2;
/// How far before and past its box on the rail a slide's rocks lie, metres.
const SLIDE_PAST: f64 = 2.0;

/// Two places of a sheet nearer than this are the same place, metres.
const SAME: f64 = 1e-6;

/// One track of a sheet, from `(z0, x0)` to `(z1, x1)`: metres along the sheet, and metres to
/// the right of its first track. Straight where `x0 == x1`, else one smooth S.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strand {
    pub z0: f64,
    pub x0: f64,
    pub z1: f64,
    pub x1: f64,
}

impl Strand {
    /// A straight lane, `x` to the right.
    pub fn lane(x: f64, z0: f64, z1: f64) -> Strand {
        Strand {
            z0,
            x0: x,
            z1,
            x1: x,
        }
    }

    /// A track that changes over from one lane to another.
    pub fn change(z0: f64, x0: f64, z1: f64, x1: f64) -> Strand {
        Strand { z0, x0, z1, x1 }
    }

    pub fn len(&self) -> f64 {
        self.z1 - self.z0
    }

    pub fn is_lane(&self) -> bool {
        (self.x1 - self.x0).abs() < SAME
    }

    fn piece(&self) -> Piece {
        if self.is_lane() {
            Piece::Straight { len: self.len() }
        } else {
            Piece::Shift {
                len: self.len(),
                across: self.x1 - self.x0,
            }
        }
    }
}

/// A lane closed at `z`, on the lane `x` to the right: there a cart that stays on it crashes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    pub z: f64,
    pub x: f64,
    pub what: Closed,
}

/// What closes a lane (the user, 2026-12-24: "A buffer stop is a "warning sign" for something
/// directly ahead of you that you can't pass such as a boulder and/or damaged track or just
/// the end of a line ... the boulder is one of the "whole track" obstacle options").
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Closed {
    /// A buffer stop alone, its face at `z`; the rails run on behind it.
    Stop,
    /// A boulder on both rails. Unwarned, `z` is where its rails leave their line; warned, a
    /// buffer stop stands at `z` and the rock's near face lies [`WARN_AHEAD`] behind it.
    Boulder { boulder: Boulder, warned: bool },
    /// The rails just end, mangled: `z` is where they leave their line.
    RailsEnd(Mangled),
    /// A cart full of TNT, its near end at `z`; its rails are whole, and nothing warns of it
    /// (the user, 2026-12-29: "It doesn't need a warning before it").
    Tnt(TntCart),
}

/// From a buffer stop's face to the near face of the boulder it warns of, metres (as the
/// sketch the user saw: 5 m).
pub const WARN_AHEAD: f64 = 5.0;

impl Stop {
    /// A buffer stop alone.
    pub fn at(z: f64, x: f64) -> Stop {
        Stop {
            z,
            x,
            what: Closed::Stop,
        }
    }

    /// Where the buffer stop's face is, if one stands here.
    pub fn stop_face(&self) -> Option<f64> {
        match self.what {
            Closed::Stop | Closed::Boulder { warned: true, .. } => Some(self.z),
            Closed::Boulder { warned: false, .. } | Closed::RailsEnd(_) | Closed::Tnt(_) => None,
        }
    }

    /// The boulder here and where its rails leave their line.
    pub fn boulder(&self) -> Option<(Boulder, f64)> {
        match self.what {
            Closed::Stop | Closed::RailsEnd(_) | Closed::Tnt(_) => None,
            Closed::Boulder {
                boulder,
                warned: false,
            } => Some((boulder, self.z)),
            Closed::Boulder {
                boulder,
                warned: true,
            } => Some((boulder, self.z + WARN_AHEAD - boulder.rails.reach())),
        }
    }

    /// The cart full of TNT here.
    pub fn tnt(&self) -> Option<TntCart> {
        match self.what {
            Closed::Tnt(t) => Some(t),
            _ => None,
        }
    }

    /// What closes the lane as hazards, metres along the sheet: the cart's middle is half a cart
    /// short of a stop's face, or of where a boulder's rails leave their line, when its front
    /// meets it.
    pub fn hazards(&self) -> impl Iterator<Item = Hazard> {
        let block = |kind: BlockKind, z: f64| {
            let s = z - 0.5 * CART_LENGTH;
            Hazard::bare(HazardKind::Block { kind }, (s, s), s, 0)
        };
        let face = self.stop_face().map(|z| block(BlockKind::BufferStop, z));
        let rock = self
            .boulder()
            .map(|(boulder, z)| block(BlockKind::Boulder(boulder), z));
        let end = match self.what {
            Closed::RailsEnd(m) => Some(block(BlockKind::RailsEnd(m), self.z)),
            Closed::Tnt(t) => Some(block(BlockKind::Tnt(t), self.z)),
            _ => None,
        };
        face.into_iter().chain(rock).chain(end)
    }
}

/// Something on a lane that a rider gets past on two wheels: from `z0` to `z1` on the lane
/// `x` to the right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InWay {
    pub z0: f64,
    pub z1: f64,
    pub x: f64,
    pub thing: Thing,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thing {
    /// The rail on `side` is missing; its two ends look like `ends`, and timber under it is
    /// damaged like `timber` (by the place if `None`).
    Gap {
        side: Side,
        ends: Option<RailEnd>,
        timber: Option<Damage>,
    },
    /// Rocks have fallen on the rail of `side`: lift those wheels over them.
    Rocks { side: Side, fallen: Option<Fallen> },
}

/// On a lane: how far before a missing rail its ties begin to go missing, the roll rocks on one
/// side ask for (degrees), and from and to what height over the rails they kill (the planner's
/// own are `gap_tell_lead`, `phi_dodge` and the low side obstacle's).
const GAP_TELL: f64 = 8.0;
const ROCKS_PHI: f64 = 25.0;
const ROCKS_Y: (f64, f64) = (0.0, 0.28);

impl InWay {
    /// It as a hazard, metres along the sheet.
    pub fn hazard(&self) -> Option<Hazard> {
        let span = (self.z0, self.z1);
        Some(match self.thing {
            Thing::Gap { side, ends, timber } => Hazard::bare(
                HazardKind::OneSidedGap { side },
                span,
                self.z0 - GAP_TELL,
                Hazard::gap_look(ends, timber),
            ),
            Thing::Rocks { side, fallen } => {
                let phi = ROCKS_PHI.to_radians();
                let (y_lo, y_hi) = ROCKS_Y;
                let inner = obstacle_inner(
                    side.x_sign(),
                    crate::timber::GAUGE_HALF,
                    phi,
                    OBSTACLE_PHI_SLACK,
                    y_lo,
                    y_hi,
                    0.1,
                    0.15,
                )?;
                let kind = HazardKind::SideObstacle {
                    side,
                    inner,
                    y_lo,
                    y_hi,
                    phi,
                };
                Hazard::bare(kind, span, self.z0, fallen.map_or(0, |f| f as u8 + 1))
            }
        })
    }
}

/// A stretch of tracks side by side. The first strand is the main track: it lies on the line
/// the track came in on, runs the whole length, and the track after the sheet follows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub len: f64,
    pub strands: Vec<Strand>,
    /// The lanes that are closed, and where. The rails run on behind a stop.
    pub stops: Vec<Stop>,
    /// What lies on a lane and can be passed.
    pub in_way: Vec<InWay>,
    /// From where to where one row of timber sets stands over all the lanes.
    pub timbered: Option<(f64, f64)>,
}

/// A stretch of one strand that is ridden without a choice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leg {
    pub strand: usize,
    pub z0: f64,
    pub z1: f64,
}

impl Sheet {
    /// A sheet of this length with its main track, and `others`.
    pub fn new(len: f64, others: &[Strand]) -> Sheet {
        let mut strands = vec![Strand::lane(0.0, 0.0, len)];
        strands.extend_from_slice(others);
        Sheet {
            len,
            strands,
            stops: Vec::new(),
            in_way: Vec::new(),
            timbered: None,
        }
    }

    /// Whether `(z, x)` lies on strand `i`: anywhere on a lane, at the ends of a change.
    fn on(&self, i: usize, z: f64, x: f64) -> bool {
        let st = &self.strands[i];
        if st.is_lane() {
            (x - st.x0).abs() < SAME && z > st.z0 - SAME && z < st.z1 + SAME
        } else {
            let at = |z1: f64, x1: f64| (z - z1).abs() < SAME && (x - x1).abs() < SAME;
            at(st.z0, st.x0) || at(st.z1, st.x1)
        }
    }

    /// The strands that begin at `(z, x)`.
    fn begin_at(&self, z: f64, x: f64) -> impl Iterator<Item = usize> + '_ {
        (0..self.strands.len()).filter(move |&i| {
            let st = &self.strands[i];
            (st.z0 - z).abs() < SAME && (st.x0 - x).abs() < SAME
        })
    }

    /// From `z` on strand `i` to the next place where another strand leaves it, or its end.
    pub fn leg(&self, i: usize, z: f64) -> Leg {
        let st = self.strands[i];
        let z1 = self
            .strands
            .iter()
            .filter(|o| st.is_lane() && o.z0 > z + SAME && o.z0 < st.z1 - SAME)
            .filter(|o| self.on(i, o.z0, o.x0))
            .map(|o| o.z0)
            .fold(st.z1, f64::min);
        Leg {
            strand: i,
            z0: z,
            z1,
        }
    }

    /// The ways on from the end of a leg, each by the route that takes it. None at the end of
    /// the sheet.
    pub fn ways(&self, leg: &Leg) -> Vec<(Route, Leg)> {
        let (z, st) = (leg.z1, self.strands[leg.strand]);
        if z > self.len - SAME {
            return Vec::new();
        }
        let ended = z > st.z1 - SAME;
        let x = if ended { st.x1 } else { st.x0 };
        let mut next: Vec<usize> = self.begin_at(z, x).collect();
        if !ended {
            next.push(leg.strand);
        } else if let Some(met) = (0..self.strands.len()).find(|&i| {
            // The lane this track has come onto, where it runs on past the place.
            i != leg.strand && !next.contains(&i) && self.on(i, z, x) && {
                self.strands[i].z1 > z + SAME
            }
        }) {
            next.push(met);
        }
        let mut ways: Vec<(Route, Leg)> = next
            .into_iter()
            .map(|i| {
                let across = self.strands[i].x1 - self.strands[i].x0;
                let route = if across.abs() < SAME {
                    Route::Straight
                } else if across > 0.0 {
                    Route::Right
                } else {
                    Route::Left
                };
                (route, self.leg(i, z))
            })
            .collect();
        ways.sort_by_key(|(r, _)| *r);
        ways
    }

    /// The first leg of a ride over the sheet.
    pub fn first(&self) -> Leg {
        self.leg(0, 0.0)
    }

    /// The piece of a leg.
    pub fn piece(&self, leg: &Leg) -> Piece {
        let st = &self.strands[leg.strand];
        if st.is_lane() {
            Piece::Straight {
                len: leg.z1 - leg.z0,
            }
        } else {
            st.piece()
        }
    }

    pub fn strand_piece(&self, i: usize) -> Piece {
        self.strands[i].piece()
    }

    /// The pose a leg begins at, for a sheet laid from `base`.
    pub fn pose(&self, base: &TurtleState, leg: &Leg) -> TurtleState {
        base.beside(leg.z0, self.strands[leg.strand].x0)
    }

    /// The strand that leads into strand `i` end to end, and whether strand `i` ends on a lane
    /// that runs on.
    pub fn before(&self, i: usize) -> Option<usize> {
        let st = self.strands[i];
        (0..self.strands.len()).find(|&j| {
            let o = &self.strands[j];
            j != i && (o.z1 - st.z0).abs() < SAME && (o.x1 - st.x0).abs() < SAME
        })
    }

    /// Where strand `i` is closed between `z0` and `z1`.
    pub fn stops_on(&self, i: usize, z0: f64, z1: f64) -> impl Iterator<Item = f64> + '_ {
        self.closed_on(i, z0, z1).map(|p| p.z)
    }

    /// What closes strand `i` between `z0` and `z1`.
    pub fn closed_on(&self, i: usize, z0: f64, z1: f64) -> impl Iterator<Item = &Stop> + '_ {
        let st = self.strands[i];
        self.stops
            .iter()
            .filter(move |p| st.is_lane() && (p.x - st.x0).abs() < SAME && p.z >= z0 && p.z < z1)
    }

    /// What lies on strand `i` and begins between `z0` and `z1`.
    pub fn in_way_on(&self, i: usize, z0: f64, z1: f64) -> impl Iterator<Item = &InWay> + '_ {
        let st = self.strands[i];
        self.in_way
            .iter()
            .filter(move |p| st.is_lane() && (p.x - st.x0).abs() < SAME && p.z0 >= z0 && p.z0 < z1)
    }

    /// Whether a rider who begins this leg can still come through to the sheet's end.
    pub fn open(&self, leg: &Leg) -> bool {
        if self.stops_on(leg.strand, leg.z0, leg.z1).next().is_some() {
            return false;
        }
        let ways = self.ways(leg);
        ways.is_empty() || ways.iter().any(|(_, next)| self.open(next))
    }

    /// The wide sets of a sheet laid from arc length `base_s`.
    pub fn wide_sets(&self, base_s: f64) -> Option<WideSets> {
        let (z0, z1) = self.timbered?;
        let lanes = || {
            self.strands
                .iter()
                .filter(|st| st.is_lane())
                .map(|st| st.x0)
        };
        Some(WideSets {
            s0: base_s + z0,
            s1: base_s + z1,
            x0: lanes().fold(0.0, f64::min),
            x1: lanes().fold(0.0, f64::max),
        })
    }

    /// What is wrong with the sheet, if anything: every way over it must reach its end on the
    /// main track, a choice must have at most one way to each side and one straight on, and
    /// whoever comes to a choice must have a way through past the buffer stops.
    pub fn fault(&self) -> Option<String> {
        if self.strands[0] != Strand::lane(0.0, 0.0, self.len) {
            return Some("the first strand is not the whole main track".into());
        }
        if let Some(p) = self.stops.iter().find(|p| {
            (0..self.strands.len()).all(|i| self.stops_on(i, p.z, p.z + SAME).count() == 0)
        }) {
            return Some(format!("a stop on no lane at {:.1} m", p.z));
        }
        // What can be passed lies on one lane, clear of the changes of lane at both ends (a
        // rider up on two wheels cannot steer), and of what closes the lane.
        for w in &self.in_way {
            let on = (0..self.strands.len()).find(|&i| {
                let st = &self.strands[i];
                st.is_lane() && (w.x - st.x0).abs() < SAME && w.z0 > st.z0 && w.z1 < st.z1
            });
            if on.is_none() || w.z1 <= w.z0 {
                return Some(format!("something in the way on no lane at {:.1} m", w.z0));
            }
            // A slide comes from a wall: with a track on that side it would lie on that track. (Where
            // the kind is left open, the place may choose a slide.)
            if let Thing::Rocks {
                side,
                fallen: None | Some(Fallen::Slide),
            } = w.thing
            {
                let beside = self.strands.iter().any(|st| {
                    let off = [st.x0, st.x1].map(|x| (x - w.x) * side.x_sign());
                    st.z1 > w.z0 - SLIDE_PAST
                        && st.z0 < w.z1 + SLIDE_PAST
                        && off[0].max(off[1]) > SAME
                        && off[0].min(off[1]) < SLIDE_CLEAR
                });
                if beside {
                    return Some(format!(
                        "a slide of rock at {:.1} m would lie on the track beside it",
                        w.z0
                    ));
                }
            }
            let joins = self.strands.iter().any(|st| {
                !st.is_lane()
                    && [(st.z0, st.x0), (st.z1, st.x1)].iter().any(|(z, x)| {
                        (x - w.x).abs() < SAME && *z > w.z0 - SAME && *z < w.z1 + SAME
                    })
            });
            if joins {
                return Some(format!(
                    "a change of lane inside what lies at {:.1} m",
                    w.z0
                ));
            }
            let shut = self.stops.iter().any(|p| {
                let far = p
                    .boulder()
                    .map_or(p.z, |(b, at)| at + b.rails.reach() + 3.0);
                (p.x - w.x).abs() < SAME && p.z < w.z1 + SAME && far > w.z0 - SAME
            });
            if shut {
                return Some(format!("what lies at {:.1} m is in a closed stretch", w.z0));
            }
        }
        if !self.open(&self.first()) {
            return Some("no way through".into());
        }
        let mut open = vec![self.first()];
        while let Some(leg) = open.pop() {
            if leg.z1 - leg.z0 < 1.0 {
                return Some(format!("a leg of under a metre at {:.1} m", leg.z0));
            }
            let ways = self.ways(&leg);
            if self.stops_on(leg.strand, leg.z0, leg.z1).next().is_some() {
                continue;
            }
            if ways.len() > 1 && !ways.iter().any(|(_, next)| self.open(next)) {
                return Some(format!("no way through from {:.1} m", leg.z1));
            }
            if ways.is_empty() && (leg.strand != 0 || leg.z1 < self.len - SAME) {
                return Some(format!("a way ends at {:.1} m", leg.z1));
            }
            if ways.windows(2).any(|w| w[0].0 == w[1].0) {
                return Some(format!("two ways to one side at {:.1} m", leg.z1));
            }
            if ways.len() == 2 && ways.iter().all(|(r, _)| *r != Route::Straight) {
                return Some(format!("no way straight on at {:.1} m", leg.z1));
            }
            for (_, next) in ways {
                if !open.contains(&next) {
                    open.push(next);
                }
            }
        }
        None
    }
}

/// The shape of the switch that offers these routes.
pub fn switch_kind(routes: &[Route]) -> SwitchKind {
    use super::graph::Side;
    let has = |r: Route| routes.contains(&r);
    match (has(Route::Left), has(Route::Straight), has(Route::Right)) {
        (true, true, true) => SwitchKind::ThreeWay,
        (true, true, false) => SwitchKind::Turnout {
            diverging: Side::Left,
        },
        (false, true, true) => SwitchKind::Turnout {
            diverging: Side::Right,
        },
        _ => SwitchKind::Wye,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_lanes() -> Sheet {
        Sheet::new(
            260.0,
            &[
                Strand::change(0.0, 12.0, 60.0, 3.0),
                Strand::lane(3.0, 60.0, 200.0),
                Strand::change(110.0, 0.0, 146.0, 3.0),
                Strand::change(200.0, 3.0, 236.0, 0.0),
            ],
        )
    }

    #[test]
    fn a_ride_over_a_sheet_finds_its_choice_and_comes_back() {
        let sheet = two_lanes();
        assert_eq!(sheet.fault(), None);
        let first = sheet.first();
        assert_eq!((first.z0, first.z1), (0.0, 110.0));
        let ways = sheet.ways(&first);
        assert_eq!(ways.len(), 2);
        assert_eq!((ways[0].0, ways[0].1.strand), (Route::Straight, 0));
        assert_eq!((ways[1].0, ways[1].1.strand), (Route::Right, 3));
        // Straight on to the end; over and back with no other choice.
        assert_eq!(ways[0].1.z1, 260.0);
        let mut leg = ways[1].1;
        let mut seen = vec![leg.strand];
        while let [(_, next)] = sheet.ways(&leg)[..] {
            leg = next;
            seen.push(leg.strand);
        }
        assert_eq!(seen, [3, 2, 4, 0]);
        assert_eq!(leg.z1, 260.0);
    }

    #[test]
    fn a_lane_nobody_can_leave_in_time_is_at_fault() {
        let mut sheet = two_lanes();
        // Your own lane closed after the points: change over.
        sheet.stops = vec![Stop::at(170.0, 0.0)];
        assert_eq!(sheet.fault(), None);
        // Both closed, a stop before the points, a stop beside the tracks.
        sheet.stops.push(Stop::at(180.0, 3.0));
        assert!(sheet.fault().unwrap().contains("no way through"));
        sheet.stops = vec![Stop::at(90.0, 0.0)];
        assert!(sheet.fault().unwrap().contains("no way through"));
        sheet.stops = vec![Stop::at(90.0, 6.0)];
        assert!(sheet.fault().unwrap().contains("on no lane"));
    }

    /// What can be passed has to lie on a lane, away from the points and from what closes it.
    #[test]
    fn something_in_the_way_at_a_bad_place_is_at_fault() {
        use super::super::graph::{Boulder, Mangled};
        let gap = |z0: f64, z1: f64, x: f64| InWay {
            z0,
            z1,
            x,
            thing: Thing::Gap {
                side: Side::Left,
                ends: None,
                timber: None,
            },
        };
        let mut sheet = two_lanes();
        sheet.in_way = vec![gap(175.0, 185.0, 0.0)];
        assert_eq!(sheet.fault(), None);
        assert_eq!(sheet.in_way_on(0, 100.0, 200.0).count(), 1);
        assert_eq!(sheet.in_way_on(0, 180.0, 200.0).count(), 0);
        sheet.in_way = vec![gap(175.0, 185.0, 1.0)];
        assert!(sheet.fault().unwrap().contains("on no lane"));
        // Over the points where a change of lane leaves the main track (at 110 m).
        sheet.in_way = vec![gap(108.0, 116.0, 0.0)];
        assert!(sheet.fault().unwrap().contains("change of lane inside"));
        // Under a boulder.
        sheet.in_way = vec![gap(175.0, 185.0, 0.0)];
        sheet.stops = vec![Stop {
            z: 172.0,
            x: 0.0,
            what: Closed::Boulder {
                boulder: Boulder {
                    across_cm: Boulder::BIG,
                    rails: Mangled::Torn,
                },
                warned: false,
            },
        }];
        assert!(sheet.fault().unwrap().contains("closed stretch"));
    }

    /// A slide needs a wall on its side; loose rocks and a slab may lie between two lanes.
    #[test]
    fn a_slide_between_two_lanes_is_at_fault() {
        let rocks = |x: f64, side: Side, fallen: Option<Fallen>| {
            let mut sheet = two_lanes();
            sheet.in_way = vec![InWay {
                z0: 165.0,
                z1: 171.0,
                x,
                thing: Thing::Rocks { side, fallen },
            }];
            sheet.fault()
        };
        // Lanes at 0 and at 3 m: their inner sides are the first's right and the second's left.
        for (x, inner) in [(0.0, Side::Right), (3.0, Side::Left)] {
            for fallen in [Some(Fallen::Slide), None] {
                assert!(rocks(x, inner, fallen).unwrap().contains("beside it"));
                assert_eq!(rocks(x, inner.other(), fallen), None);
            }
            for fallen in [Fallen::Loose, Fallen::Slab] {
                assert_eq!(rocks(x, inner, Some(fallen)), None);
            }
        }
    }

    /// A stop warns of a boulder five metres on; alone, the boulder closes the lane where its
    /// rails leave their line.
    #[test]
    fn a_boulder_lies_behind_its_stop() {
        use super::super::graph::{Boulder, Mangled};
        let boulder = Boulder {
            across_cm: Boulder::SMALL,
            rails: Mangled::Snapped,
        };
        let warned = Stop {
            z: 100.0,
            x: 0.0,
            what: Closed::Boulder {
                boulder,
                warned: true,
            },
        };
        assert_eq!(warned.stop_face(), Some(100.0));
        let (_, at) = warned.boulder().unwrap();
        assert!((at + boulder.rails.reach() - 105.0).abs() < 1e-9);
        let bare = Stop {
            what: Closed::Boulder {
                boulder,
                warned: false,
            },
            ..warned
        };
        assert_eq!(bare.stop_face(), None);
        assert_eq!(bare.boulder(), Some((boulder, 100.0)));
        assert_eq!(Stop::at(100.0, 0.0).boulder(), None);
    }

    #[test]
    fn a_sheet_with_a_loose_end_is_at_fault() {
        let mut sheet = two_lanes();
        sheet.strands.pop();
        assert!(sheet.fault().unwrap().contains("ends at 200"));
    }
}
