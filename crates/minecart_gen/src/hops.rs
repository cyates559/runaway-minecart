//! Drops, humps and jumps for the new mine to ride (round `mine-1`; the user, 2026-12-24), as a
//! lap of the test yard: two small drops, two humps, a big hump the cart flies off and a jump
//! over missing track, with easy track between them. Sized for the speed a cart coasts at
//! there, 19 to 20 m/s. Plain tunnel in solid rock, like the twists ([`crate::twists`]).

use crate::track::Piece;
use crate::twists::{easy, PITCH_DEG};
use crate::yard::Lap;

fn straight(len: f64) -> Piece {
    Piece::Straight { len }
}

/// The track dips for a moment: about two thirds of the weight goes at its lip.
fn small_drop() -> Piece {
    Piece::Drop {
        drop_angle: 12.0_f64.to_radians(),
        ramp_len: 18.0,
        hold_len: 6.0,
    }
}
/// A small rise; over its top about two thirds of the weight goes, the wheels stay on.
fn hump() -> Piece {
    Piece::Crest {
        angle: 9.0_f64.to_radians(),
        up_len: 16.0,
        over_len: 20.0,
        runout_len: 10.0,
    }
}
/// A rise so sharp at its top that a cart lifts off from about three quarters of its usual
/// speed on (as today's game has them, `planner.rs`).
fn big_hump() -> Piece {
    Piece::Crest {
        angle: 14.0_f64.to_radians(),
        up_len: 20.0,
        over_len: 13.0,
        runout_len: 55.0,
    }
}
/// A lip, 7 m without rails, and a straight to land on.
fn gap() -> Piece {
    Piece::Jump {
        lip_angle: 18.0_f64.to_radians(),
        lip_len: 14.0,
        gap_len: 7.0,
        runout_len: 62.0,
    }
}

/// The lap of the yard's list (`--lap hops`).
pub(crate) fn lap() -> Lap {
    let mut lap = Lap::new(PITCH_DEG);
    lap.noun = "hop";
    lap.push(straight(60.0));
    for (words, pieces) in [
        (
            "two small drops",
            vec![small_drop(), straight(25.0), small_drop()],
        ),
        ("two humps", vec![hump(), straight(15.0), hump()]),
        ("big hump, the cart leaves the rails", vec![big_hump()]),
        ("jump over missing track, do not brake", vec![gap()]),
    ] {
        lap.mark(words.to_string(), &[], &pieces);
        easy(&mut lap);
    }
    lap
}
