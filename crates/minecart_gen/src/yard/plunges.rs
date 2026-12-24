//! The plunges to ride (round `yard-1`, first ride): 32, 45 and 60 degrees, each after a slow,
//! nearly level run-up, so that it is seen coming, and the 45 once straight from the usual
//! speed. Plain tunnel in solid rock, easy track after each foot until the cart is back at its
//! usual speed.

use super::Lap;
use crate::track::Piece;

/// What the lap falls at between the plunges, degrees: a line about 350 m down.
pub const PITCH_DEG: f64 = -6.1;
/// The speed the lap is begun at, m/s (a cart coasts at 19.2 on that slope).
pub const SPEED: f64 = 20.0;
/// The run-up's slope is eased into over this much track, metres.
const RUN_UP_EASE: f64 = 20.0;

/// One plunge of the lap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plunge {
    /// Degrees under the horizon.
    pub steep: f64,
    /// The nearly level track before it: metres, and degrees under the horizon. None: it is
    /// met straight from the lap's slope.
    pub run_up: Option<(f64, f64)>,
    /// The cart's speed at the lip, m/s.
    pub speed: f64,
    pub lip: f64,
    pub hold: f64,
    pub foot: f64,
    /// Easy track after the foot, metres at least.
    pub after: f64,
    /// How far it falls, metres (for the caption; a test holds it to the track).
    pub falls: f64,
}

/// The lap in order (lengths ridden with the cart's own step, `notes/rounds/yard-1.md`).
pub const PLUNGES: [Plunge; 4] = [
    Plunge {
        steep: 32.0,
        run_up: Some((110.0, 1.5)),
        speed: 15.2,
        lip: 23.0,
        hold: 25.0,
        foot: 15.0,
        after: 400.0,
        falls: 25.0,
    },
    Plunge {
        steep: 45.0,
        run_up: Some((110.0, 1.5)),
        speed: 15.2,
        lip: 36.0,
        hold: 12.0,
        foot: 23.0,
        after: 520.0,
        falls: 34.0,
    },
    Plunge {
        steep: 60.0,
        run_up: Some((160.0, 1.0)),
        speed: 13.1,
        lip: 55.0,
        hold: 6.0,
        foot: 37.0,
        after: 700.0,
        falls: 58.0,
    },
    Plunge {
        steep: 45.0,
        run_up: None,
        speed: 19.2,
        lip: 49.0,
        hold: 0.0,
        foot: 25.0,
        after: 430.0,
        falls: 33.0,
    },
];

impl Plunge {
    fn piece(&self) -> Piece {
        let from = self.run_up.map_or(-PITCH_DEG, |(_, deg)| deg);
        Piece::Plunge {
            from: from.to_radians(),
            steep: self.steep.to_radians(),
            to: (-PITCH_DEG).to_radians(),
            speed: self.speed,
            lip_len: self.lip,
            hold_len: self.hold,
            foot_len: self.foot,
        }
    }

    fn words(&self) -> String {
        format!(
            "{:.0} degrees, falls {:.0} m{}",
            self.steep,
            self.falls,
            if self.run_up.is_none() {
                ", at full speed"
            } else {
                ""
            }
        )
    }
}

/// The lap: 60 m to settle, then each plunge with its run-up and its easy track, which sways
/// gently from side to side.
pub fn build() -> Lap {
    let mut lap = Lap::new(PITCH_DEG);
    lap.noun = "plunge";
    lap.push(Piece::Straight { len: 60.0 });
    for p in PLUNGES {
        let run_up: Vec<Piece> = p.run_up.map_or(Vec::new(), |(len, deg)| {
            vec![
                Piece::Grade {
                    len: RUN_UP_EASE,
                    pitch_delta: (-PITCH_DEG - deg).to_radians(),
                },
                Piece::Straight { len },
            ]
        });
        lap.mark(p.words(), &run_up, &[p.piece()]);
        let end = lap.len + p.after;
        lap.push(Piece::Straight { len: 30.0 });
        let mut left = true;
        while lap.len < end {
            lap.push(Piece::SBend {
                radius: 150.0,
                angle: if left { 0.2 } else { -0.2 },
                straight_len: 0.0,
            });
            left = !left;
        }
        lap.push(Piece::Straight { len: 40.0 });
    }
    lap
}
