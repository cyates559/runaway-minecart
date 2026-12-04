//! Track pieces (SPEC §5.2). Each piece is a bundle of three profiles over its length: yaw rate,
//! pitch rate (both rad/m) and bank angle (rad). Every rate eases to zero at both ends, so any two
//! pieces chain with continuous curvature.
//!
//! R1 shipped Straight, Arc and Drop. R2 adds S-bend, Banked sweeper and Adverse-bank curve; R3 adds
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
    /// A negative `drop_angle` is a hump / climb (the R2 demo uses one to slow the cart down).
    Drop {
        drop_angle: f64,
        ramp_len: f64,
        hold_len: f64,
    },
    /// Two opposite arcs of the same radius joined by a straight: yaw by `angle` (positive =
    /// left first), run `straight_len`, then yaw back by `angle`. Unbanked. Net heading change
    /// is zero.
    SBend {
        radius: f64,
        angle: f64,
        straight_len: f64,
    },
    /// A banked curve: an [`Piece::Arc`] whose bank into the turn ramps over `bank_ease` metres
    /// (longer than the curvature ease, so steep banks roll in gently). `bank` is positive into
    /// the turn; an over-banked slow curve is simply a large `bank`.
    BankedSweeper {
        radius: f64,
        angle: f64,
        bank: f64,
        bank_ease: f64,
    },
    /// A curve banked *against* the turn (SPEC §7.2 "Adverse bank"): `bank_out > 0` tilts the
    /// track toward the outside, adding to the effective tilt the player must lean against.
    AdverseBank {
        radius: f64,
        angle: f64,
        bank_out: f64,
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
            } => arc_profiles(radius, angle, bank_in, EASE_LEN),
            Piece::BankedSweeper {
                radius,
                angle,
                bank,
                bank_ease,
            } => arc_profiles(radius, angle, bank, bank_ease),
            Piece::AdverseBank {
                radius,
                angle,
                bank_out,
            } => arc_profiles(radius, angle, -bank_out, EASE_LEN),
            Piece::SBend {
                radius,
                angle,
                straight_len,
            } => {
                assert!(radius > 0.0 && angle != 0.0 && straight_len >= 0.0);
                let ease = EASE_LEN.min(radius * angle.abs() / 2.0);
                let half = radius * angle.abs() + ease;
                let kappa = angle.signum() / radius;
                let mut yaw = vec![Trapezoid::new(half, kappa, ease)];
                if straight_len > 0.0 {
                    yaw.push(Trapezoid::flat(straight_len, 0.0));
                }
                yaw.push(Trapezoid::new(half, -kappa, ease));
                let len = 2.0 * half + straight_len;
                PieceProfiles {
                    yaw_rate: Profile::new(yaw),
                    pitch_rate: Profile::constant(len, 0.0),
                    bank: Profile::constant(len, 0.0),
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

    /// Short name for HUD / logs.
    pub fn name(&self) -> &'static str {
        match self {
            Piece::Straight { .. } => "Straight",
            Piece::Arc { .. } => "Arc",
            Piece::Drop { drop_angle, .. } if *drop_angle < 0.0 => "Climb",
            Piece::Drop { .. } => "Drop",
            Piece::SBend { .. } => "S-bend",
            Piece::BankedSweeper { .. } => "Banked sweeper",
            Piece::AdverseBank { .. } => "Adverse bank",
        }
    }
}

/// Constant-radius arc with eased entry/exit, banked by `bank_in` into the turn over `bank_ease`
/// metres at each end. The piece is `radius * |angle| + EASE_LEN` long so that the steady part
/// has exactly `radius`.
fn arc_profiles(radius: f64, angle: f64, bank_in: f64, bank_ease: f64) -> PieceProfiles {
    assert!(radius > 0.0 && angle != 0.0);
    let ease = EASE_LEN.min(radius * angle.abs() / 2.0);
    let len = radius * angle.abs() + ease;
    let kappa = angle.signum() / radius;
    // Positive bank raises the left rail; a left turn (angle > 0) wants the right rail higher,
    // i.e. negative geometric bank.
    let bank = -angle.signum() * bank_in;
    let bank_ease = bank_ease.min(len / 2.0);
    PieceProfiles {
        yaw_rate: Profile::new(vec![Trapezoid::new(len, kappa, ease)]),
        pitch_rate: Profile::constant(len, 0.0),
        bank: Profile::new(vec![Trapezoid::new(len, bank, bank_ease)]),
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
    fn s_bend_returns_to_its_heading() {
        let p = Piece::SBend {
            radius: 50.0,
            angle: 0.7,
            straight_len: 20.0,
        }
        .profiles();
        assert!(p.yaw_rate.total().abs() < 1e-12);
        let half = 50.0 * 0.7 + EASE_LEN;
        assert!((p.yaw_rate.integral(half) - 0.7).abs() < 1e-12);
        assert_eq!(p.yaw_rate.value(half + 10.0), 0.0);
        assert!((p.yaw_rate.value(half + 20.0 + half / 2.0) + 1.0 / 50.0).abs() < 1e-12);
        assert!((p.len() - (2.0 * half + 20.0)).abs() < 1e-12);
    }

    #[test]
    fn banked_pieces_bank_the_right_way() {
        // Left turn (angle > 0): banking into the turn means the right rail is higher, which is
        // a negative geometric bank.
        let sweep = Piece::BankedSweeper {
            radius: 60.0,
            angle: 1.0,
            bank: 0.5,
            bank_ease: 14.0,
        }
        .profiles();
        assert!((sweep.bank.value(sweep.len() / 2.0) + 0.5).abs() < 1e-12);
        // The bank ramps over 14 m, the curvature over 6 m.
        assert!((sweep.bank.value(7.0) + 0.25).abs() < 1e-12);
        assert!((sweep.yaw_rate.value(3.0) - 0.5 / 60.0).abs() < 1e-12);
        // Adverse bank on a left turn tilts toward the outside: positive geometric bank.
        let adverse = Piece::AdverseBank {
            radius: 40.0,
            angle: 1.0,
            bank_out: 0.3,
        }
        .profiles();
        assert!((adverse.bank.value(adverse.len() / 2.0) - 0.3).abs() < 1e-12);
        // Both are equivalent to an Arc with the matching bank_in at mid-piece.
        let arc = Piece::Arc {
            radius: 40.0,
            angle: 1.0,
            bank_in: -0.3,
        }
        .profiles();
        assert_eq!(
            arc.bank.value(arc.len() / 2.0),
            adverse.bank.value(adverse.len() / 2.0)
        );
    }

    #[test]
    fn all_profiles_share_a_length() {
        for piece in [
            Piece::SBend {
                radius: 50.0,
                angle: 0.6,
                straight_len: 10.0,
            },
            Piece::BankedSweeper {
                radius: 60.0,
                angle: 2.0,
                bank: 1.1,
                bank_ease: 14.0,
            },
            Piece::AdverseBank {
                radius: 40.0,
                angle: -1.2,
                bank_out: 0.35,
            },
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
