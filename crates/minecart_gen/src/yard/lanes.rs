//! The lanes to ride (round `yard-1`, second ride): tracks side by side with changes of lane
//! from one to the other.

use super::plunges::PITCH_DEG;
use super::Lap;
use crate::track::{Piece, Sheet, Strand};

/// From the middle of one track to the middle of the next, metres.
pub const APART: f64 = 3.0;
/// A change to the next lane takes this far, metres: a little under 2 seconds at 19 m/s.
pub const CHANGE: f64 = 36.0;
/// How far off to the side a track that joins yours comes out of the rock, and how long it
/// takes to come alongside, metres.
const FROM: f64 = 12.0;
const ALONGSIDE: f64 = 60.0;

/// The bare test (the first thing to look at): a second track comes alongside on `side` (+1
/// right, -1 left), there is one change over to it, and further on it runs into yours again.
pub fn bare(side: f64) -> Sheet {
    let x = side * APART;
    let change = ALONGSIDE + 50.0;
    let back = change + CHANGE + 60.0;
    Sheet::new(
        back + CHANGE + 24.0,
        &[
            Strand::change(0.0, side * FROM, ALONGSIDE, x),
            Strand::lane(x, ALONGSIDE, back),
            Strand::change(change, 0.0, change + CHANGE, x),
            Strand::change(back, x, back + CHANGE, 0.0),
        ],
    )
}

/// Two bare stretches, the other track first on the right, then on the left.
pub fn build_bare() -> Lap {
    let mut lap = Lap::new(PITCH_DEG);
    lap.noun = "stretch";
    for (side, words) in [
        (
            1.0,
            "a second track on the right, lean right to change over",
        ),
        (-1.0, "a second track on the left, lean left to change over"),
    ] {
        lap.push(Piece::Straight { len: 60.0 });
        lap.push(Piece::SBend {
            radius: 150.0,
            angle: 0.2 * side,
            straight_len: 0.0,
        });
        lap.push(Piece::Straight { len: 40.0 });
        lap.lanes(words.to_string(), bare(side));
    }
    lap
}
