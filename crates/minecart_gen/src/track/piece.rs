//! Track pieces (SPEC §5.2). Each piece is a bundle of three profiles over its length: yaw rate,
//! pitch rate (both rad/m) and bank angle (rad). Every rate eases to zero at both ends, so any two
//! pieces chain with continuous curvature.
//!
//! R1 ships Straight, Arc and Drop. R2 adds S-bend, Banked sweeper and Adverse-bank curve; R3 adds
//! Helix and Crest.

use super::profile::{Profile, Trapezoid};

/// Default clothoid easing length at each end of a curvature or bank ramp, metres.
pub const EASE_LEN: f64 = 6.0;

/// Conventions: yaw is about +Y, **positive = left turn**. Pitch is **positive = nose up**.
/// Bank is a rotation of the level frame about the tangent (right-hand rule), so **positive bank
/// raises the left rail** (banked for a right turn); [`Piece::Arc`] takes `bank_in` and chooses
/// the sign itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Piece {
    /// Level-pitch-rate straight. Keeps whatever pitch and bank the turtle already has (bank
    /// should be zero at a piece boundary; the eased profiles guarantee that).
    Straight { len: f64 },
    /// Constant-radius arc with eased entry/exit. `angle` is the total yaw change in radians
    /// (positive = left). `bank_in` is the bank *into* the turn, radians (negative = adverse bank).
    /// The piece is `radius * |angle| + ease` long so that the steady part has exactly `radius`.
    Arc {
        radius: f64,
        angle: f64,
        bank_in: f64,
    },
    /// Steep pitch-down: pitch down by `drop_angle` over `ramp_len`, hold for `hold_len`, pitch
    /// back up over `ramp_len`. Net pitch change is zero so the base descent resumes afterwards.
    Drop {
        drop_angle: f64,
        ramp_len: f64,
        hold_len: f64,
    },
}

/// The three profiles of a piece, all of the same length.
#[derive(Clone, Debug, PartialEq)]
pub struct PieceProfiles {
    pub yaw_rate: Profile,
    pub pitch_rate: Profile,
    pub bank: Profile,
}

impl PieceProfiles {
    pub fn len(&self) -> f64 {
        self.yaw_rate.len()
    }
}

impl Piece {
    pub fn profiles(&self) -> PieceProfiles {
        match *self {
            Piece::Straight { len } => PieceProfiles {
                yaw_rate: Profile::constant(len, 0.0),
                pitch_rate: Profile::constant(len, 0.0),
                bank: Profile::constant(len, 0.0),
            },
            Piece::Arc {
                radius,
                angle,
                bank_in,
            } => {
                assert!(radius > 0.0 && angle != 0.0);
                let ease = EASE_LEN.min(radius * angle.abs() / 2.0);
                let len = radius * angle.abs() + ease;
                let kappa = angle.signum() / radius;
                // Positive bank raises the left rail; a left turn (angle > 0) wants the right
                // rail higher, i.e. negative geometric bank.
                let bank = -angle.signum() * bank_in;
                PieceProfiles {
                    yaw_rate: Profile::new(vec![Trapezoid::new(len, kappa, ease)]),
                    pitch_rate: Profile::constant(len, 0.0),
                    bank: Profile::new(vec![Trapezoid::new(len, bank, ease)]),
                }
            }
            Piece::Drop {
                drop_angle,
                ramp_len,
                hold_len,
            } => {
                assert!(ramp_len > 0.0 && hold_len > 0.0);
                let ease = EASE_LEN.min(ramp_len / 2.0);
                let rate = Trapezoid::peak_for_total(ramp_len, ease, drop_angle);
                let len = 2.0 * ramp_len + hold_len;
                PieceProfiles {
                    yaw_rate: Profile::constant(len, 0.0),
                    pitch_rate: Profile::new(vec![
                        Trapezoid::new(ramp_len, -rate, ease),
                        Trapezoid::flat(hold_len, 0.0),
                        Trapezoid::new(ramp_len, rate, ease),
                    ]),
                    bank: Profile::constant(len, 0.0),
                }
            }
        }
    }

    /// Total length of the piece along the track.
    pub fn len(&self) -> f64 {
        self.profiles().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arc_turns_by_its_angle_and_has_its_radius() {
        let p = Piece::Arc {
            radius: 40.0,
            angle: 1.0,
            bank_in: 0.0,
        }
        .profiles();
        assert!((p.yaw_rate.total() - 1.0).abs() < 1e-12);
        assert!((p.yaw_rate.value(p.len() / 2.0) - 1.0 / 40.0).abs() < 1e-12);
        assert_eq!(p.yaw_rate.value(0.0), 0.0);
        assert_eq!(p.yaw_rate.value(p.len()), 0.0);
    }

    #[test]
    fn drop_returns_to_start_pitch() {
        let p = Piece::Drop {
            drop_angle: 0.3,
            ramp_len: 20.0,
            hold_len: 40.0,
        }
        .profiles();
        assert!((p.pitch_rate.integral(20.0) + 0.3).abs() < 1e-12);
        assert!((p.pitch_rate.integral(60.0) + 0.3).abs() < 1e-12);
        assert!(p.pitch_rate.total().abs() < 1e-12);
    }

    #[test]
    fn all_profiles_share_a_length() {
        for piece in [
            Piece::Straight { len: 50.0 },
            Piece::Arc {
                radius: 30.0,
                angle: -1.5,
                bank_in: 0.2,
            },
            Piece::Drop {
                drop_angle: 0.4,
                ramp_len: 15.0,
                hold_len: 30.0,
            },
        ] {
            let p = piece.profiles();
            assert_eq!(p.yaw_rate.len(), p.pitch_rate.len());
            assert_eq!(p.yaw_rate.len(), p.bank.len());
        }
    }
}
