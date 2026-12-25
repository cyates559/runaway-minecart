//! The obstacles to ride (round `obstacles`): everything the user picked from the sketches on
//! 2026-12-24, on three lanes. Each alone first, then in a row.
//!
//! - **Boulders** close a lane: about the cart's size and half as big again, the rails under
//!   them mangled three ways, with and without a buffer stop before them.
//! - **A rail missing**, its two ends curled off to the side or broken off.
//! - **Rocks fallen on one rail**: a handful from the roof, a slab, a slide from the wall.
//! - **A rail missing on a trestle**, the timber under it damaged three ways: the long beam
//!   gone, the frames bitten too, the ties' edge in round bites. Once over the game's own low
//!   trestle and once over a tall one of the catalogue.
//!
//! The rules (the user's): there is always a way through and it is seen in time to lean;
//! nothing asks for a lean against a turn (the lanes are straight).

use super::lanes::{ALONGSIDE, APART, CHANGE, FROM, STOPS_AT};
use super::plunges::PITCH_DEG;
use super::{Hold, Hollow, Lap, Work};
use crate::supports::Kind;
use crate::track::{
    Boulder, Closed, Damage, Fallen, InWay, Mangled, Piece, RailEnd, Sheet, Side, Stop, Strand,
    Thing,
};

/// What lies on one lane after a place to change over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum On {
    Open,
    /// A buffer stop alone.
    Stop,
    /// A boulder this wide (centimetres), its rails mangled so, and whether a buffer stop
    /// stands before it.
    Rock(u16, Mangled, bool),
    /// The rail on this side missing.
    Gap(Side, RailEnd),
    /// Rocks fallen on the rail of this side.
    Rocks(Side, Fallen),
}

/// From a place to change over to what one passes on two wheels after it, metres: the cart
/// has been on its new lane for two seconds (at 20 m/s) when it comes to it. (SPEC 7.2 gives
/// a rider 1.2 s to react deep down, and 0.8 s more to get up on two wheels.)
pub const PASS_AT: f64 = CHANGE + 44.0;
/// How long a missing rail and rocks on a rail are, metres.
pub const GAP_LEN: f64 = 9.0;
pub const ROCKS_LEN: f64 = 6.0;

/// Three lanes under one row of timber sets, with a place to change over every `every`
/// metres and after each what `places` says for the left, the middle and the right lane.
pub fn sheet(every: f64, places: &[[On; 3]]) -> Sheet {
    let first = ALONGSIDE + 40.0;
    let back = first + every * places.len() as f64;
    let mut others = Vec::new();
    for side in [-1.0, 1.0] {
        let x = side * APART;
        others.push(Strand::change(0.0, side * FROM, ALONGSIDE, x));
        others.push(Strand::lane(x, ALONGSIDE, back));
        for k in 0..places.len() {
            let z = first + every * k as f64;
            others.push(Strand::change(z, 0.0, z + CHANGE, x));
            others.push(Strand::change(z, x, z + CHANGE, 0.0));
        }
        others.push(Strand::change(back, x, back + CHANGE, 0.0));
    }
    let mut sheet = Sheet::new(back + CHANGE + 24.0, &others);
    for (k, lanes) in places.iter().enumerate() {
        let z = first + every * k as f64;
        for (on, x) in lanes.iter().zip([-APART, 0.0, APART]) {
            match *on {
                On::Open => {}
                On::Stop => sheet.stops.push(Stop::at(z + STOPS_AT, x)),
                On::Rock(across_cm, rails, warned) => sheet.stops.push(Stop {
                    z: z + STOPS_AT,
                    x,
                    what: Closed::Boulder {
                        boulder: Boulder { across_cm, rails },
                        warned,
                    },
                }),
                On::Gap(side, ends) => sheet.in_way.push(InWay {
                    z0: z + PASS_AT,
                    z1: z + PASS_AT + GAP_LEN,
                    x,
                    thing: Thing::Gap {
                        side,
                        ends: Some(ends),
                        timber: None,
                    },
                }),
                On::Rocks(side, fallen) => sheet.in_way.push(InWay {
                    z0: z + PASS_AT,
                    z1: z + PASS_AT + ROCKS_LEN,
                    x,
                    thing: Thing::Rocks {
                        side,
                        fallen: Some(fallen),
                    },
                }),
            }
        }
    }
    sheet.timbered = Some((ALONGSIDE, back));
    sheet
}

const SMALL: u16 = Boulder::SMALL;
const BIG: u16 = Boulder::BIG;
use Mangled::{Pressed, Snapped, Torn};
use On::{Gap, Open, Rock, Rocks};
use Side::{Left, Right};

/// Each boulder alone: the small and the large one by turns, the rails three ways, the last
/// three behind a buffer stop.
pub const BOULDERS: [[On; 3]; 6] = [
    [Open, Rock(SMALL, Pressed, false), Open],
    [Rock(BIG, Snapped, false), Open, Open],
    [Open, Open, Rock(SMALL, Torn, false)],
    [Open, Rock(BIG, Pressed, true), Open],
    [Rock(SMALL, Snapped, true), Open, Open],
    [Open, Open, Rock(BIG, Torn, true)],
];

/// Each thing one passes on two wheels alone, on all three lanes alike, so that whichever
/// lane a rider is on they meet it. The slide comes from a wall, so it lies on the two outer
/// lanes and the middle one is closed there.
pub const PASSED: [[On; 3]; 5] = [
    [Gap(Left, RailEnd::Curled); 3],
    [Gap(Right, RailEnd::Broken); 3],
    [Rocks(Left, Fallen::Loose); 3],
    [Rocks(Right, Fallen::Slab); 3],
    [
        Rocks(Left, Fallen::Slide),
        On::Stop,
        Rocks(Right, Fallen::Slide),
    ],
];

/// All of it in a row: one or two lanes closed after each place, and something to pass on
/// an open one.
pub const ROW: [[On; 3]; 6] = [
    [
        Gap(Left, RailEnd::Broken),
        Rock(BIG, Snapped, true),
        Rocks(Right, Fallen::Slide),
    ],
    [
        Rock(SMALL, Torn, false),
        Gap(Right, RailEnd::Curled),
        Rock(BIG, Pressed, true),
    ],
    [
        Rocks(Left, Fallen::Slab),
        Rock(SMALL, Pressed, false),
        Gap(Left, RailEnd::Curled),
    ],
    [On::Stop, Rocks(Left, Fallen::Loose), Rock(BIG, Torn, false)],
    [
        Gap(Right, RailEnd::Broken),
        Rock(SMALL, Snapped, true),
        Rocks(Right, Fallen::Loose),
    ],
    [Open, Gap(Left, RailEnd::Broken), Open],
];

/// How far apart the places to change over are, metres: alone, and in a row. (At 110 m in a
/// row a rider who leaned for the next points 0.6 s ahead was still coming down from two
/// wheels and tipped over, in the mode with the cart's own roll.)
pub const ALONE_EVERY: f64 = 120.0;
pub const ROW_EVERY: f64 = 120.0;

/// The obstacles to ride: the boulders, what is passed on two wheels, then all in a row.
pub fn build() -> Lap {
    let mut lap = Lap::new(PITCH_DEG);
    lap.noun = "stretch";
    for (side, words, every, places) in [
        (
            1.0,
            "boulders: small, large, small; then the same behind a buffer stop",
            ALONE_EVERY,
            &BOULDERS[..],
        ),
        (
            -1.0,
            "on two wheels: a rail curled aside, a rail broken off, loose rocks, a slab, a slide",
            ALONE_EVERY,
            &PASSED[..],
        ),
        (1.0, "all of it in a row", ROW_EVERY, &ROW[..]),
    ] {
        lap.push(Piece::Straight { len: 60.0 });
        lap.push(Piece::SBend {
            radius: 150.0,
            angle: 0.2 * side,
            straight_len: 0.0,
        });
        lap.push(Piece::Straight { len: 40.0 });
        lap.lanes(words.to_string(), sheet(every, places));
    }
    for (name, hold, depth, first) in [
        (
            "a rail missing on a low trestle: its beam gone, its frames bitten, all in round bites",
            Hold::Trestle,
            4.4,
            Side::Left,
        ),
        (
            "the same on a tall trestle",
            Hold::New(Kind::Trestle),
            10.0,
            Side::Right,
        ),
    ] {
        lap.push(Piece::Straight { len: 40.0 });
        lap.lanes_over(
            name,
            hold,
            trestle(first),
            (LEAD, LEAD + OVER),
            Hollow {
                half_width: 9.0,
                depth,
                height: 9.0,
                x_off: 0.0,
            },
            Work::None,
        );
    }
    lap.push(Piece::Straight { len: 40.0 });
    lap
}

/// The hollow a trestle crosses, the plain tunnel before and after it on the same piece, and
/// how far apart the missing rails on it are, metres (a rider comes down from two wheels and
/// up on the other two in between).
const OVER: f64 = 150.0;
const LEAD: f64 = 60.0;
const GAPS_EVERY: f64 = 52.0;

/// One track with three missing rails, on this side, the other and this again, for a hollow
/// from [`LEAD`] on: each with one of the damages.
fn trestle(first: Side) -> Sheet {
    let mut sheet = Sheet::new(LEAD + OVER + 60.0, &[]);
    for (k, timber) in [Damage::Stringer, Damage::Bent, Damage::Bite]
        .into_iter()
        .enumerate()
    {
        let z0 = LEAD + 18.0 + GAPS_EVERY * k as f64;
        sheet.in_way.push(InWay {
            z0,
            z1: z0 + GAP_LEN,
            x: 0.0,
            thing: Thing::Gap {
                side: if k == 1 { first.other() } else { first },
                ends: Some([RailEnd::Curled, RailEnd::Broken][k % 2]),
                timber: Some(timber),
            },
        });
    }
    sheet
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every stretch has a way through, and everything the user picked is on the lap: both
    /// sizes of boulder with each of the three rails, bare and behind a stop; both rail ends;
    /// the three stories of fallen rock.
    #[test]
    fn all_that_was_picked_is_there_and_there_is_a_way_through() {
        let mut rocks = Vec::new();
        let mut ends = Vec::new();
        let mut fallen = Vec::new();
        for (every, places) in [
            (ALONE_EVERY, &BOULDERS[..]),
            (ALONE_EVERY, &PASSED[..]),
            (ROW_EVERY, &ROW[..]),
        ] {
            let sheet = sheet(every, places);
            assert_eq!(sheet.fault(), None);
            assert!(places
                .iter()
                .all(|lanes| lanes.iter().any(|on| !matches!(on, On::Stop | Rock(..)))));
            for stop in &sheet.stops {
                if let Closed::Boulder { boulder, warned } = stop.what {
                    rocks.push((boulder.across_cm, boulder.rails, warned));
                }
            }
            for w in &sheet.in_way {
                match w.thing {
                    Thing::Gap { ends: e, .. } => ends.push(e.unwrap()),
                    Thing::Rocks { fallen: f, .. } => fallen.push(f.unwrap()),
                }
            }
        }
        for size in [SMALL, BIG] {
            for rails in Mangled::ALL {
                assert!(rocks.iter().any(|r| r.0 == size && r.1 == rails));
            }
        }
        for warned in [false, true] {
            for rails in Mangled::ALL {
                assert!(rocks.iter().any(|r| r.1 == rails && r.2 == warned));
            }
        }
        assert!(ends.contains(&RailEnd::Curled) && ends.contains(&RailEnd::Broken));
        for f in [Fallen::Slide, Fallen::Loose, Fallen::Slab] {
            assert!(fallen.contains(&f));
        }
    }

    /// Each damage of the timber is met on both trestles, over the hollow and well inside it.
    #[test]
    fn the_trestles_have_every_damage() {
        for first in [Left, Right] {
            let sheet = trestle(first);
            assert_eq!(sheet.fault(), None);
            let mut seen = Vec::new();
            for w in &sheet.in_way {
                assert!(w.z0 > LEAD + 8.0 && w.z1 < LEAD + OVER - 8.0);
                if let Thing::Gap { timber, .. } = w.thing {
                    seen.push(timber.unwrap());
                }
            }
            assert_eq!(seen, [Damage::Stringer, Damage::Bent, Damage::Bite]);
        }
    }

    /// A slide comes from a wall: it lies only on an outer lane's outer rail.
    #[test]
    fn a_slide_lies_against_a_wall() {
        for places in [&PASSED[..], &ROW[..]] {
            for lanes in places {
                assert_ne!(lanes[0], Rocks(Right, Fallen::Slide));
                assert!(!matches!(lanes[1], Rocks(_, Fallen::Slide)));
                assert_ne!(lanes[2], Rocks(Left, Fallen::Slide));
            }
        }
    }
}
