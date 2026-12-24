//! The switches to ride (round `yard-1`, third ride): the same switch on growing banks, in a
//! banked turn, and on growing slopes. Each lies in one plane, tilted as a whole, from a little
//! before the points until the ties have parted; then each way rolls back to the lap's slope.

use super::plunges::{PITCH_DEG, SPEED};
use super::{Lap, Switch};
use crate::track::{Band, Piece, Route, SpeedModel, Turtle, TurtleState, EASE_LEN};

/// The curve out of a switch at [`COASTING`], metres; laid wider where the cart is faster, so
/// that it always pulls the same.
const RADIUS: f64 = 71.0;
/// The speed a cart coasts at on the lap's slope, m/s.
const COASTING: f64 = 19.2;
/// Flat in its plane before the points, metres.
const HOLD: f64 = 16.0;
/// And past them until the two tracks are this far apart, which is clear of a shared tie.
const PARTED: f64 = 2.2;

/// Which ways a switch has, seen from its low side (the right where it is not banked).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// Straight on, and a curve to the low side.
    Low,
    /// Straight on, and a curve to the high side.
    High,
    /// A curve to each side.
    Both,
    /// In a banked turn: on round the turn, or straight out of it.
    Turn,
}

/// One switch of the lap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tilted {
    pub shape: Shape,
    /// Degrees; its low side is on the right for an even place on the lap, else on the left.
    pub bank: f64,
    /// Degrees under the horizon.
    pub slope: f64,
    /// The radius of the turn it lies in, metres.
    pub turn: f64,
}

const fn at(shape: Shape, bank: f64) -> Tilted {
    Tilted {
        shape,
        bank,
        slope: -PITCH_DEG,
        turn: 0.0,
    }
}

const fn steep(shape: Shape, bank: f64, slope: f64) -> Tilted {
    Tilted {
        shape,
        bank,
        slope,
        turn: 0.0,
    }
}

/// The lap in order.
pub const SWITCHES: [Tilted; 18] = [
    at(Shape::Low, 0.0),
    at(Shape::Both, 0.0),
    at(Shape::Low, 10.0),
    at(Shape::Low, 20.0),
    at(Shape::Low, 30.0),
    at(Shape::Low, 40.0),
    at(Shape::High, 10.0),
    at(Shape::High, 20.0),
    at(Shape::High, 30.0),
    at(Shape::Both, 10.0),
    at(Shape::Both, 20.0),
    at(Shape::Both, 30.0),
    Tilted {
        turn: 60.0,
        ..at(Shape::Turn, 25.0)
    },
    Tilted {
        turn: 40.0,
        ..at(Shape::Turn, 35.0)
    },
    steep(Shape::Low, 0.0, 10.0),
    steep(Shape::Low, 0.0, 20.0),
    steep(Shape::Low, 0.0, 30.0),
    steep(Shape::Low, 20.0, 20.0),
];

impl Tilted {
    /// Its low side: +1 on the right, -1 on the left.
    pub fn low(no: usize) -> f64 {
        if no.is_multiple_of(2) {
            1.0
        } else {
            -1.0
        }
    }

    fn words(&self) -> String {
        let shape = match self.shape {
            Shape::Low if self.bank == 0.0 => "straight on or a curve",
            Shape::Both if self.bank == 0.0 => "a curve to each side",
            Shape::Low => "straight on or down to the low side",
            Shape::High => "straight on or up to the high side",
            Shape::Both => "a curve to each side",
            Shape::Turn => "on round the turn or straight out of it",
        };
        let bank = if self.bank > 0.0 {
            format!(", banked {:.0} degrees", self.bank)
        } else {
            ", not banked".to_string()
        };
        let slope = if self.slope > 8.0 {
            format!(", {:.0} degrees steep", self.slope)
        } else {
            String::new()
        };
        format!("{shape}{bank}{slope}")
    }

    /// The pieces that lead to it, and the switch, for a cart that comes at speed `v`; `low` as
    /// [`Tilted::low`].
    pub fn lay(&self, low: f64, v: f64) -> (Vec<Piece>, Switch) {
        let slope = |deg: f64| -deg.to_radians();
        let (lap, own) = (PITCH_DEG.to_radians(), slope(self.slope));
        let bank = low * self.bank.to_radians();
        // Bends are positive to the left.
        let before = if self.turn > 0.0 {
            -low / self.turn
        } else {
            0.0
        };
        // Rolled in at a degree a metre at the most, and over the edge of a steeper slope so
        // slowly that half the weight stays on the rails.
        let into = self.bank.max((lap - own) * 160.0).max(20.0);
        let mut run_up = vec![Piece::Roll {
            len: into,
            slope: (lap, own),
            bank: (0.0, bank),
            bend: (0.0, before),
        }];
        if before == 0.0 {
            run_up.push(Piece::Straight { len: HOLD });
        }
        let (pose, v) = coast(TurtleState::new(glam::DVec3::ZERO, 0.0, lap), v, &run_up);
        let curve = (COASTING / v).powi(2).min(1.0) / RADIUS;
        let (to_low, to_high) = if low > 0.0 {
            (Route::Right, Route::Left)
        } else {
            (Route::Left, Route::Right)
        };
        let ways = match self.shape {
            Shape::Low => vec![(Route::Straight, 0.0), (to_low, -low * curve)],
            Shape::High => vec![(Route::Straight, 0.0), (to_high, low * curve)],
            Shape::Both => vec![(to_low, -low * curve), (to_high, low * curve)],
            // The way out parts from the turn to its high side, so a lean to that side takes it.
            Shape::Turn => vec![(Route::Straight, before), (to_high, 0.0)],
        };
        let out = if self.slope > 8.0 { 50.0 } else { 40.0 };
        // They part as the difference of their bends has them, which begins over the ease.
        let differ = (ways[0].1 - ways[1].1).abs();
        let lead_len = EASE_LEN * 0.5 + (2.0 * PARTED / differ).sqrt();
        let way = |bend: f64| {
            let lead = Piece::Plane {
                len: lead_len.max(20.0),
                from: before,
                to: bend,
            };
            let end = Turtle::integrate(pose, &lead).1;
            let level = Piece::Roll {
                len: out,
                slope: (end.pitch, lap),
                bank: (end.bank, 0.0),
                bend: (bend, 0.0),
            };
            vec![lead, level]
        };
        let default = ways[0].0;
        let ways = ways.into_iter().map(|(r, bend)| (r, way(bend))).collect();
        let switch = Switch {
            ways,
            default,
            crossing: None,
        };
        (run_up, switch)
    }
}

/// Where these pieces end, and how fast a cart is there that comes at `v` and does nothing.
pub(super) fn coast(from: TurtleState, v: f64, pieces: &[Piece]) -> (TurtleState, f64) {
    let model = SpeedModel::default();
    let mut band = Band { lo: v, hi: v };
    let mut pose = from;
    for piece in pieces {
        let (samples, end) = Turtle::integrate(pose, piece);
        band = *model.integrate(&samples, band, 1.0).last().unwrap();
        pose = end;
    }
    (pose, band.lo)
}

/// The lap: 60 m to settle, then each switch with its run-up and easy track after it.
pub fn build() -> Lap {
    let mut lap = Lap::new(PITCH_DEG);
    lap.noun = "switch";
    lap.push(Piece::Straight { len: 60.0 });
    let level = TurtleState::new(glam::DVec3::ZERO, 0.0, PITCH_DEG.to_radians());
    let (_, mut v) = coast(level, SPEED, &lap.pieces);
    for (no, sw) in SWITCHES.iter().enumerate() {
        let (run_up, switch) = sw.lay(Tilted::low(no), v);
        let easy = Piece::Straight {
            len: if sw.slope > 8.0 { 220.0 } else { 110.0 },
        };
        let mut ridden = run_up.clone();
        ridden.extend_from_slice(switch.way(switch.default));
        ridden.push(easy);
        (_, v) = coast(level, v, &ridden);
        lap.switch(sw.words(), &run_up, switch);
        lap.push(easy);
    }
    lap
}
