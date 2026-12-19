//! Track pieces (SPEC §5.2). Each piece is a bundle of three profiles over its length: yaw rate,
//! pitch rate (both rad/m) and bank angle (rad). Every rate eases to zero at both ends, so any two
//! pieces chain with continuous curvature.
//!
//! R1 shipped Straight, Arc and Drop. R2 added S-bend, Banked sweeper and Adverse-bank curve. R3
//! adds Helix and Crest (the §5.2 catalog) plus Grade, a straight that changes the base pitch so
//! the planner can steer the global descent bias (§5.3).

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
    /// Descending spiral (SPEC §5.2): a constant-radius arc through `angle` (several turns,
    /// positive = left) that pitches down by an extra `pitch_delta` (negative = steeper) over
    /// `ramp_len` at the start, holds, and pitches back over `ramp_len` at the end, banked into
    /// the turn by `bank`. The planner checks the helix rule (`2πR·tan(pitch) ≥ clearance`)
    /// against the resulting absolute pitch.
    Helix {
        radius: f64,
        angle: f64,
        pitch_delta: f64,
        bank: f64,
        ramp_len: f64,
    },
    /// Airtime bait (SPEC §5.2, §7.2): pitch up by `angle` over `up_len`, pitch down by
    /// `2·angle` over the short `over_len` (the convex apex where `f_u ≥ 0` at speed), pitch
    /// back up by `angle` over `up_len`, then run out straight for `runout_len` (the landing
    /// zone). Net pitch change is zero. Straight and unbanked throughout.
    Crest {
        angle: f64,
        up_len: f64,
        over_len: f64,
        runout_len: f64,
    },
    /// A straight that changes the pitch by `pitch_delta` (eased) over `len`. The planner uses
    /// it to steer the base descent toward `pitch_base(dist)` (SPEC §5.3 "Global descent bias").
    Grade { len: f64, pitch_delta: f64 },
    /// One branch of a switch (SPEC §5.4, R5): an unbanked arc of `radius` through `angle`
    /// yawing away from the sibling branch (`side` +1 = the left branch, −1 = the right one).
    /// Both branches of a switch start tangent at the frog; this piece is their lateral
    /// separation geometry (`switch_sep_len`), long enough that the two are at least `clearance`
    /// apart when the clearance check resumes at `clearance_path_skip`.
    Fork { side: f64, radius: f64, angle: f64 },
    /// A full gap (SPEC §7.2, R6): straight and unbanked. The track pitches up by `lip_angle`
    /// over `lip_len` into a lip where both rails end; across the next `gap_len` the reference
    /// line pitches back down by `lip_angle` (nobody rides it: the cart flies from the lip and
    /// the far rails resume lower than the lip's tangent), then `runout_len` of straight at the
    /// original pitch catches the landing. The gap span is `[lip_len, lip_len + gap_len]` from
    /// the piece start.
    Jump {
        lip_angle: f64,
        lip_len: f64,
        gap_len: f64,
        runout_len: f64,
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
            Piece::Fork {
                side,
                radius,
                angle,
            } => arc_profiles(radius, side.signum() * angle.abs(), 0.0, EASE_LEN),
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
            Piece::Helix {
                radius,
                angle,
                pitch_delta,
                bank,
                ramp_len,
            } => {
                assert!(radius > 0.0 && angle != 0.0 && ramp_len > 0.0);
                let ease = EASE_LEN.min(radius * angle.abs() / 2.0);
                let len = radius * angle.abs() + ease;
                let kappa = angle.signum() / radius;
                let ramp = ramp_len.min(len / 2.0);
                let pease = EASE_LEN.min(ramp / 2.0);
                let rate = Trapezoid::peak_for_total(ramp, pease, pitch_delta);
                let mut pitch = vec![Trapezoid::new(ramp, rate, pease)];
                let hold = len - 2.0 * ramp;
                if hold > 1e-9 {
                    pitch.push(Trapezoid::flat(hold, 0.0));
                }
                pitch.push(Trapezoid::new(ramp, -rate, pease));
                let bank_geom = -angle.signum() * bank;
                let bank_ease = (2.0 * EASE_LEN).min(len / 2.0);
                PieceProfiles {
                    yaw_rate: Profile::new(vec![Trapezoid::new(len, kappa, ease)]),
                    pitch_rate: Profile::new(pitch),
                    bank: Profile::new(vec![Trapezoid::new(len, bank_geom, bank_ease)]),
                }
            }
            Piece::Crest {
                angle,
                up_len,
                over_len,
                runout_len,
            } => {
                assert!(angle > 0.0 && up_len > 0.0 && over_len > 0.0 && runout_len >= 0.0);
                let ease_up = EASE_LEN.min(up_len / 2.0);
                let ease_over = CREST_APEX_EASE.min(over_len / 2.0);
                let rate_up = Trapezoid::peak_for_total(up_len, ease_up, angle);
                let rate_over = Trapezoid::peak_for_total(over_len, ease_over, -2.0 * angle);
                let mut pitch = vec![
                    Trapezoid::new(up_len, rate_up, ease_up),
                    Trapezoid::new(over_len, rate_over, ease_over),
                    Trapezoid::new(up_len, rate_up, ease_up),
                ];
                if runout_len > 1e-9 {
                    pitch.push(Trapezoid::flat(runout_len, 0.0));
                }
                let len = 2.0 * up_len + over_len + runout_len;
                PieceProfiles {
                    yaw_rate: Profile::constant(len, 0.0),
                    pitch_rate: Profile::new(pitch),
                    bank: Profile::constant(len, 0.0),
                }
            }
            Piece::Grade { len, pitch_delta } => {
                assert!(len > 0.0);
                let ease = EASE_LEN.min(len / 2.0);
                let rate = Trapezoid::peak_for_total(len, ease, pitch_delta);
                PieceProfiles {
                    yaw_rate: Profile::constant(len, 0.0),
                    pitch_rate: Profile::new(vec![Trapezoid::new(len, rate, ease)]),
                    bank: Profile::constant(len, 0.0),
                }
            }
            Piece::Jump {
                lip_angle,
                lip_len,
                gap_len,
                runout_len,
            } => {
                assert!(lip_angle > 0.0 && lip_len > 0.0 && gap_len > 0.0 && runout_len >= 0.0);
                let ease_lip = EASE_LEN.min(lip_len / 2.0);
                let rate_lip = Trapezoid::peak_for_total(lip_len, ease_lip, lip_angle);
                // The reference across the gap pitches down at a constant rate from the lip
                // on (a step, no easing): the cart leaves along the lip's tangent, so the
                // track must fall away from the first metre or the flight would read as
                // "below the track" inside the gap. Nobody rides this part.
                let rate_gap = -lip_angle / gap_len;
                let mut pitch = vec![
                    Trapezoid::new(lip_len, rate_lip, ease_lip),
                    Trapezoid::new(gap_len, rate_gap, 0.0),
                ];
                if runout_len > 1e-9 {
                    pitch.push(Trapezoid::flat(runout_len, 0.0));
                }
                let len = lip_len + gap_len + runout_len;
                PieceProfiles {
                    yaw_rate: Profile::constant(len, 0.0),
                    pitch_rate: Profile::new(pitch),
                    bank: Profile::constant(len, 0.0),
                }
            }
        }
    }

    /// The span of a [`Piece::Jump`]'s gap, relative to the piece start: `(lip end, far rails)`.
    pub fn gap_span(&self) -> Option<(f64, f64)> {
        match *self {
            Piece::Jump {
                lip_len, gap_len, ..
            } => Some((lip_len, lip_len + gap_len)),
            _ => None,
        }
    }

    /// Does the piece turn (non-zero yaw rate somewhere)? Turning pieces must never lift off
    /// (SPEC §5.3 "Airborne only on straights").
    pub fn turns(&self) -> bool {
        matches!(
            self,
            Piece::Arc { .. }
                | Piece::SBend { .. }
                | Piece::BankedSweeper { .. }
                | Piece::AdverseBank { .. }
                | Piece::Helix { .. }
                | Piece::Fork { .. }
        )
    }

    /// Pieces that are allowed to produce airtime (SPEC §5.3): Crest and a descending Drop.
    /// Everything else must keep the cart pressed onto the rails at `v_hi`.
    pub fn is_airtime(&self) -> bool {
        match self {
            Piece::Crest { .. } | Piece::Jump { .. } => true,
            Piece::Drop { drop_angle, .. } => *drop_angle > 0.0,
            _ => false,
        }
    }

    /// Steady curve radius for turning pieces (`None` for straights).
    pub fn radius(&self) -> Option<f64> {
        match self {
            Piece::Arc { radius, .. }
            | Piece::SBend { radius, .. }
            | Piece::BankedSweeper { radius, .. }
            | Piece::AdverseBank { radius, .. }
            | Piece::Helix { radius, .. }
            | Piece::Fork { radius, .. } => Some(*radius),
            _ => None,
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
            Piece::Helix { .. } => "Helix",
            Piece::Crest { .. } => "Crest",
            Piece::Grade { pitch_delta, .. } if *pitch_delta < 0.0 => "Grade (steeper)",
            Piece::Grade { .. } => "Grade (shallower)",
            Piece::Fork { side, .. } if *side > 0.0 => "Fork left",
            Piece::Fork { .. } => "Fork right",
            Piece::Jump { .. } => "Jump",
        }
    }

    /// Is this piece the first piece of a switch branch?
    pub fn is_fork(&self) -> bool {
        matches!(self, Piece::Fork { .. })
    }
}

/// Easing at each end of a crest's apex ramp, metres: short, so the apex is a real hump.
pub const CREST_APEX_EASE: f64 = 3.0;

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
    fn helix_pitches_down_and_back_and_turns_by_its_angle() {
        let p = Piece::Helix {
            radius: 20.0,
            angle: 2.0 * std::f64::consts::PI,
            pitch_delta: -0.1,
            bank: 0.3,
            ramp_len: 15.0,
        }
        .profiles();
        assert!((p.yaw_rate.total() - 2.0 * std::f64::consts::PI).abs() < 1e-12);
        assert!(
            (p.pitch_rate.integral(15.0) + 0.1).abs() < 1e-12,
            "steeper by 0.1"
        );
        assert!((p.pitch_rate.integral(p.len() / 2.0) + 0.1).abs() < 1e-12);
        assert!(p.pitch_rate.total().abs() < 1e-12, "pitch restored");
        // Left turn banked into the turn: right rail higher = negative geometric bank.
        assert!((p.bank.value(p.len() / 2.0) + 0.3).abs() < 1e-12);
    }

    #[test]
    fn crest_is_a_hump_with_net_zero_pitch() {
        let angle = 0.2;
        let p = Piece::Crest {
            angle,
            up_len: 25.0,
            over_len: 10.0,
            runout_len: 30.0,
        }
        .profiles();
        assert!((p.pitch_rate.integral(25.0) - angle).abs() < 1e-12, "up");
        assert!(
            (p.pitch_rate.integral(35.0) + angle).abs() < 1e-12,
            "over the top"
        );
        assert!(p.pitch_rate.integral(60.0).abs() < 1e-12, "pulled out");
        assert!(p.pitch_rate.total().abs() < 1e-12);
        assert_eq!(p.pitch_rate.value(70.0), 0.0, "run-out is straight");
        // The apex pitch rate (the convex curvature that lifts the cart) is 2·angle over the
        // over_len minus its ease.
        let apex = p.pitch_rate.value(30.0);
        assert!((apex + 2.0 * angle / (10.0 - CREST_APEX_EASE)).abs() < 1e-12);
        assert!(p.yaw_rate.total() == 0.0 && p.bank.total() == 0.0);
        assert!(Piece::Crest {
            angle,
            up_len: 25.0,
            over_len: 10.0,
            runout_len: 30.0
        }
        .is_airtime());
    }

    #[test]
    fn grade_changes_the_pitch_by_its_delta() {
        let p = Piece::Grade {
            len: 40.0,
            pitch_delta: -0.05,
        }
        .profiles();
        assert!((p.pitch_rate.total() + 0.05).abs() < 1e-12);
        assert_eq!(p.len(), 40.0);
        assert!(!Piece::Grade {
            len: 40.0,
            pitch_delta: -0.05
        }
        .turns());
        assert!(Piece::Helix {
            radius: 20.0,
            angle: 6.0,
            pitch_delta: -0.1,
            bank: 0.2,
            ramp_len: 15.0
        }
        .turns());
        assert!(
            !Piece::Drop {
                drop_angle: -0.1,
                ramp_len: 15.0,
                hold_len: 20.0
            }
            .is_airtime(),
            "a climb is not an airtime piece"
        );
    }

    #[test]
    fn jump_lips_up_and_the_reference_comes_back_down_across_the_gap() {
        let a = 0.25;
        let piece = Piece::Jump {
            lip_angle: a,
            lip_len: 15.0,
            gap_len: 8.0,
            runout_len: 40.0,
        };
        let p = piece.profiles();
        assert!((p.pitch_rate.integral(15.0) - a).abs() < 1e-12, "lip");
        assert!(
            p.pitch_rate.integral(23.0).abs() < 1e-12,
            "back to the base pitch"
        );
        assert!(p.pitch_rate.total().abs() < 1e-12);
        assert_eq!(p.pitch_rate.value(40.0), 0.0, "runout is straight");
        assert_eq!(piece.gap_span(), Some((15.0, 23.0)));
        assert!(piece.is_airtime() && !piece.turns());
        assert!((p.len() - 63.0).abs() < 1e-12);
    }

    #[test]
    fn all_profiles_share_a_length() {
        for piece in [
            Piece::Helix {
                radius: 25.0,
                angle: -7.0,
                pitch_delta: -0.12,
                bank: 0.25,
                ramp_len: 15.0,
            },
            Piece::Crest {
                angle: 0.15,
                up_len: 20.0,
                over_len: 8.0,
                runout_len: 25.0,
            },
            Piece::Grade {
                len: 35.0,
                pitch_delta: 0.03,
            },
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
