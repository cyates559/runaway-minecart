//! The lanes to ride (round `yard-1`, second ride): tracks side by side with changes of lane
//! from one to the other.

use super::plunges::PITCH_DEG;
use super::Lap;
use crate::track::{Piece, Sheet, Stop, Strand};

/// From the middle of one track to the middle of the next, metres (user, 2026-12-23, after the
/// bare test: "a tiny more compact"), and in the bare test.
pub const APART: f64 = 2.7;
pub const BARE_APART: f64 = 3.0;
/// A change to the next lane takes this far, metres: a little under 2 seconds at 19 m/s.
pub const CHANGE: f64 = 36.0;
/// How far off to the side a track that joins yours comes out of the rock, and how long it
/// takes to come alongside, metres.
pub(super) const FROM: f64 = 12.0;
pub(super) const ALONGSIDE: f64 = 60.0;

/// The bare test (the first thing to look at): a second track comes alongside on `side` (+1
/// right, -1 left), there is one change over to it, and further on it runs into yours again.
pub fn bare(side: f64) -> Sheet {
    let x = side * BARE_APART;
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

/// From a place to change over to the buffer stops after it, metres: as near as can be, where
/// the changes have just come onto the lanes (user, 2026-12-23: "not enough warning, it should
/// be like right after the switch").
pub const STOPS_AT: f64 = CHANGE + 4.0;

/// How a stretch of three lanes is set out. The lanes are `L`, `M` and `R`; after each place
/// to change over some of them are closed.
pub struct Lanes {
    /// From one place to change over to the next, metres.
    pub every: f64,
    /// The lanes closed after each place, in order.
    pub closed: &'static [&'static str],
}

/// As near the top: a place to change over every 100 m, one lane closed at a time.
pub const EASY: Lanes = Lanes {
    every: 100.0,
    closed: &["M", "L", "R", "M"],
};

/// As deep down: every 60 m, one or two lanes closed at once.
pub const HARD: Lanes = Lanes {
    every: 60.0,
    closed: &["M", "LR", "M", "L", "LM", "R"],
};

impl Lanes {
    /// Three tracks under one row of timber sets. The outer two come alongside, at every place
    /// to change over each lane has a way to the one beside it, and at the end the outer two
    /// run into the middle one.
    pub fn sheet(&self) -> Sheet {
        let first = ALONGSIDE + 40.0;
        let back = first + self.every * self.closed.len() as f64;
        let mut others = Vec::new();
        for side in [-1.0, 1.0] {
            let x = side * APART;
            others.push(Strand::change(0.0, side * FROM, ALONGSIDE, x));
            others.push(Strand::lane(x, ALONGSIDE, back));
            for k in 0..self.closed.len() {
                let z = first + self.every * k as f64;
                others.push(Strand::change(z, 0.0, z + CHANGE, x));
                others.push(Strand::change(z, x, z + CHANGE, 0.0));
            }
            others.push(Strand::change(back, x, back + CHANGE, 0.0));
        }
        let mut sheet = Sheet::new(back + CHANGE + 24.0, &others);
        for (k, lanes) in self.closed.iter().enumerate() {
            let z = first + self.every * k as f64 + STOPS_AT;
            sheet.stops.extend(lanes.chars().map(|lane| {
                Stop::at(
                    z,
                    match lane {
                        'L' => -APART,
                        'R' => APART,
                        _ => 0.0,
                    },
                )
            }));
        }
        sheet.timbered = Some((ALONGSIDE, back));
        sheet
    }
}

/// The lanes to ride: an easy stretch, then a hard one.
pub fn build() -> Lap {
    let mut lap = Lap::new(PITCH_DEG);
    lap.noun = "stretch";
    for (side, words, lanes) in [
        (1.0, "easy: one lane closed at a time", &EASY),
        (-1.0, "hard: one or two lanes closed at once", &HARD),
    ] {
        lap.push(Piece::Straight { len: 60.0 });
        lap.push(Piece::SBend {
            radius: 150.0,
            angle: 0.2 * side,
            straight_len: 0.0,
        });
        lap.push(Piece::Straight { len: 40.0 });
        lap.lanes(words.to_string(), lanes.sheet());
    }
    lap
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Begun at the hard stretch, the lap has its tracks and its timber sets there first.
    #[test]
    fn the_lap_can_begin_at_the_hard_stretch() {
        for no in [1, 2] {
            let lap = build().starting_at(no);
            assert_eq!(lap.marks[0].no, no);
            assert_eq!((lap.sheets.len(), lap.wide_sets.len()), (2, 2));
            for (i, sheet) in &lap.sheets {
                let before: f64 = lap.pieces[..*i].iter().map(Piece::len).sum();
                assert_eq!(lap.pieces[*i], Piece::Straight { len: sheet.len });
                let (z0, z1) = sheet.timbered.unwrap();
                let there = |w: &&(f64, f64)| {
                    (w.0 - before - z0).abs() < 1e-6 && (w.1 - before - z1).abs() < 1e-6
                };
                assert_eq!(lap.wide_sets.iter().filter(there).count(), 1);
            }
        }
        let hard = &build().starting_at(2);
        let first = hard.sheets.iter().find(|(i, _)| *i == 0).unwrap();
        assert_eq!(first.1, HARD.sheet());
    }

    #[test]
    fn there_is_a_way_through_both_stretches() {
        for lanes in [EASY, HARD] {
            let sheet = lanes.sheet();
            assert_eq!(sheet.fault(), None);
            // Never all three closed, and whoever only sits still is stopped.
            assert!(lanes.closed.iter().all(|c| c.len() < 3));
            assert!(sheet.stops_on(0, 0.0, sheet.len).count() > 0);
        }
    }
}
