//! Track pieces (SPEC §5.2). Each piece is a bundle of three profiles over its length: yaw rate,
//! pitch rate (both rad/m) and bank angle (rad). Every rate eases to zero at both ends, so any two
//! pieces chain with continuous curvature.
//!
//! R1 shipped Straight, Arc and Drop. R2 added S-bend, Banked sweeper and Adverse-bank curve. R3
//! adds Helix and Crest (the §5.2 catalog) plus Grade, a straight that changes the base pitch so
//! the planner can steer the global descent bias (§5.3).

// The same seed, the same mine on every machine: clippy.toml has the list, `crate::maths` the way.
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

use super::profile::{Profile, Trapezoid};
use crate::maths;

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
    /// A turn as the one world lays it (round W2, DECISIONS 2026-12-21 "turns and banking
    /// are one formula"): `radius` through `angle` (positive = left), banked `bank` into the
    /// turn. Along the `ease` metres into and out of the turn the bank rolls evenly and the
    /// turn tightens just as fast as keeps the pull on the cart from running ahead of the
    /// bank: the pull past the bank grows evenly to `pull`, what the steady part leaves the
    /// rider to lean against. With `lead_len > 0`
    /// it is a way out of a switch: flat and no tighter than `lead_radius` for `lead_len`
    /// metres, while the two tracks share their ties, and only then tightening and banking.
    /// The bank is the caller's, from the radius and the speed there ([`bank_for`]); a
    /// negative one is rolled the wrong way (adverse), and `bank + pull` is still the
    /// balanced bank.
    Bend {
        radius: f64,
        angle: f64,
        bank: f64,
        pull: f64,
        ease: f64,
        lead_len: f64,
        lead_radius: f64,
    },
    /// A bend that changes on the way (round `same-curves`): it tightens or opens evenly from
    /// the first radius to the second, its bank going over with it, and falls `dip` radians
    /// steeper than the track before it (less than nothing: flatter), over `ramp` metres at its
    /// beginning and back at its end. The eases are those of a [`Piece::Bend`]; `side` is the
    /// speed squared over the weight it is laid for, metres.
    Sweep {
        radii: (f64, f64),
        angle: f64,
        banks: (f64, f64),
        side: f64,
        ease: f64,
        dip: f64,
        ramp: f64,
    },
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
    /// A change of lane (round `yard-1`): over to a track `across` metres to the right
    /// (negative: left) that runs the same way, in one smooth S, flat in the plane the track
    /// already has. `len` is how far along the lanes it takes, and it is **counted as that
    /// long** though it is a little longer (0.5 % at 3 m over 36 m), so that tracks side by
    /// side agree on their arc lengths ([`super::Sheet`]).
    Shift { len: f64, across: f64 },
    /// A stretch flat in the plane the track already has, however that plane is tilted (round
    /// `yard-1`, the switches): it turns about its own upright, not the world's, so two ways
    /// out of a switch lie in one plane while they share their ties. `from` and `to` are its
    /// bends, one over the radius, positive to the left; it goes from one to the other over
    /// the first [`EASE_LEN`] metres. Its slope and bank follow from where it turns.
    Plane { len: f64, from: f64, to: f64 },
    /// The way into such a plane and out of it: from one slope, bank and bend to another, all
    /// smoothly over `len`. Slopes are radians nose up, banks as in [`super::TurtleState`],
    /// bends as in [`Piece::Plane`]; the first of each pair is what the track already has.
    Roll {
        len: f64,
        slope: (f64, f64),
        bank: (f64, f64),
        bend: (f64, f64),
    },
    /// A plunge (round `yard-1`; the user, 2026-12-23: "as steep (if not steeper) than they
    /// are in the game today already"): over a lip from a slope of `from` to one of `steep`,
    /// down `hold_len` of straight, and through a foot out onto a slope of `to`. The slopes
    /// are radians under the horizon, `from` the one the track already has. A cart runs
    /// faster all the way down the lip, so a bend of one steady rate that is right at the top
    /// throws it off at the bottom ([`Piece::Drop`], [`Piece::Grade`]). Here the bend is laid
    /// from `speed`, the cart's at the lip, and eases off as the cart gathers speed, so the
    /// same share of its weight stays on the rails from end to end; the foot likewise presses
    /// evenly. How much of the weight that is follows from the lengths.
    Plunge {
        from: f64,
        steep: f64,
        to: f64,
        speed: f64,
        lip_len: f64,
        hold_len: f64,
        foot_len: f64,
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
            // (A change of lane and a turn in a tilted plane are laid by the turtle itself; only
            // their length is read here.)
            Piece::Straight { len } | Piece::Shift { len, .. } | Piece::Plane { len, .. } => {
                PieceProfiles {
                    yaw_rate: Profile::constant(len, 0.0),
                    pitch_rate: Profile::constant(len, 0.0),
                    bank: Profile::constant(len, 0.0),
                }
            }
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
            Piece::Bend {
                radius,
                angle,
                bank,
                pull,
                ease,
                lead_len,
                lead_radius,
            } => bend_profiles(radius, angle, bank, pull, ease, lead_len, lead_radius),
            Piece::Sweep {
                radii,
                angle,
                banks,
                side,
                ease,
                dip,
                ramp,
            } => sweep_profiles(radii, angle, banks, side, ease, (dip, ramp)),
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
            Piece::Roll {
                len,
                slope,
                bank,
                bend,
            } => roll_profiles(len, slope, bank, bend),
            Piece::Plunge {
                from,
                steep,
                to,
                speed,
                lip_len,
                hold_len,
                foot_len,
            } => {
                let (mut knots, v) = even_press(from, steep, speed, lip_len);
                let v = coast(steep, v, hold_len);
                let (foot, _) = even_press(steep, to, v, foot_len);
                let at = lip_len + hold_len;
                knots.extend(foot.into_iter().map(|(x, k)| (at + x, k)));
                let len = at + foot_len;
                PieceProfiles {
                    yaw_rate: Profile::constant(len, 0.0),
                    pitch_rate: Profile::lines(knots),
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
                | Piece::Bend { .. }
                | Piece::Sweep { .. }
                | Piece::Shift { .. }
                | Piece::Plane { .. }
                | Piece::Roll { .. }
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
            | Piece::Fork { radius, .. }
            | Piece::Bend { radius, .. } => Some(*radius),
            Piece::Sweep { radii, .. } => Some(radii.0.min(radii.1)),
            _ => None,
        }
    }

    /// Total length of the piece along the track.
    pub fn len(&self) -> f64 {
        if let Piece::Plunge {
            lip_len,
            hold_len,
            foot_len,
            ..
        } = *self
        {
            return lip_len + hold_len + foot_len;
        }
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
            Piece::Bend { lead_len, .. } if *lead_len > 0.0 => "Switch leg",
            Piece::Bend { .. } => "Bend",
            Piece::Sweep { .. } => "Sweep",
            Piece::Jump { .. } => "Jump",
            Piece::Shift { across, .. } if *across < 0.0 => "Change of lane left",
            Piece::Shift { .. } => "Change of lane right",
            Piece::Plunge { .. } => "Plunge",
            Piece::Plane { .. } => "Flat in its plane",
            Piece::Roll { .. } => "Roll",
        }
    }

    /// Is this piece the first piece of a switch branch?
    pub fn is_fork(&self) -> bool {
        matches!(self, Piece::Fork { .. })
    }
}

/// Easing at each end of a crest's apex ramp, metres: short, so the apex is a real hump.
pub const CREST_APEX_EASE: f64 = 3.0;

/// The slices of a [`Piece::Roll`].
const ROLL_STEPS: usize = 32;

/// How a bend in a banked plane splits into yaw and pitch, radians a metre.
fn rates(bend: f64, slope: f64, bank: f64) -> (f64, f64) {
    (
        bend * maths::cos(bank) / maths::cos(slope),
        bend * maths::sin(bank),
    )
}

/// The profiles of a [`Piece::Roll`]: the bank, and the yaw and pitch rates that the bends at
/// both ends ask for, go over smoothly; the slope's difference comes on top as one bump.
fn roll_profiles(len: f64, slope: (f64, f64), bank: (f64, f64), bend: (f64, f64)) -> PieceProfiles {
    assert!(len > 0.0);
    let (yaw0, pitch0) = rates(bend.0, slope.0, bank.0);
    let (yaw1, pitch1) = rates(bend.1, slope.1, bank.1);
    let at = |i: usize| i as f64 / ROLL_STEPS as f64;
    let ease = |t: f64| t * t * (3.0 - 2.0 * t);
    let over = |a: f64, b: f64, t: f64| a + (b - a) * ease(t);
    let bump = |t: f64| t * t * (1.0 - t) * (1.0 - t);
    // What the corners add up to, as the profile integrates them (both ends count half, and
    // the two rates are as far from their middle on one side as on the other).
    let bumps: f64 = (0..=ROLL_STEPS).map(|i| bump(at(i))).sum::<f64>() * len / ROLL_STEPS as f64;
    let more = (slope.1 - slope.0 - len * (pitch0 + pitch1) * 0.5) / bumps;
    let lines = |f: &dyn Fn(f64) -> f64| {
        Profile::lines((0..=ROLL_STEPS).map(|i| (at(i) * len, f(at(i)))).collect())
    };
    PieceProfiles {
        yaw_rate: lines(&|t| over(yaw0, yaw1, t)),
        pitch_rate: lines(&|t| over(pitch0, pitch1, t) + more * bump(t)),
        bank: lines(&|t| (bank.1 - bank.0) * ease(t)),
    }
}

/// The slices a plunge's bend is worked out in.
const PLUNGE_STEPS: usize = 48;

/// A bend from a slope of `from` to one of `to` (radians under the horizon) over `len`
/// metres, begun at `speed`, that presses the cart onto the rails with one share of its weight
/// all along, but for an ease of [`EASE_LEN`] at both ends: its pitch rate as corners, and the
/// speed at its end. The share is found by halving; more of it always bends less downward.
fn even_press(from: f64, to: f64, speed: f64, len: f64) -> (Vec<(f64, f64)>, f64) {
    assert!(speed > 0.0 && len > 0.0);
    let ease = EASE_LEN.min(len / 2.0);
    let h = len / PLUNGE_STEPS as f64;
    let g = super::SpeedModel::default().gravity;
    let lay = |share: f64| {
        let (mut slope, mut v) = (from, speed);
        let rate = |x: f64, slope: f64, v: f64| {
            let ramp = (x / ease).min((len - x) / ease).clamp(0.0, 1.0);
            ramp * g * (maths::cos(slope) - share) / (v * v)
        };
        let mut knots = vec![(0.0, 0.0)];
        for i in 0..PLUNGE_STEPS {
            let x = i as f64 * h;
            let mid = slope + 0.5 * h * rate(x, slope, v);
            v = coast(mid, v, h);
            let k0 = knots[i].1;
            // Looked up at the slice's end with the slope it is heading for; the slope then
            // follows the corners exactly, as the turtle will.
            let k1 = rate(x + h, slope + h * -k0, v);
            slope += 0.5 * h * (-k0 + k1);
            knots.push((x + h, -k1));
        }
        (knots, slope, v)
    };
    let (mut lo, mut hi) = (-20.0, 20.0);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if lay(mid).1 > to {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let (mut knots, slope, v) = lay(0.5 * (lo + hi));
    // What rounding leaves of the angle goes in evenly, so the slope after it is exact.
    let turned = slope - from;
    if turned.abs() > 1e-9 {
        for k in &mut knots {
            k.1 *= (to - from) / turned;
        }
    }
    (knots, v)
}

/// The speed after `len` metres down a steady slope (radians under the horizon), a cart left
/// to roll.
fn coast(slope: f64, speed: f64, len: f64) -> f64 {
    let m = super::SpeedModel::default();
    let steps = (len / 0.5).ceil().max(1.0);
    let h = len / steps;
    let mut v2 = speed * speed;
    for _ in 0..steps as usize {
        let a = m.gravity * (maths::sin(slope) - m.c_rr * maths::cos(slope)) - m.c_drag * v2;
        v2 = (v2 + 2.0 * a * h).max(1.0);
    }
    v2.sqrt()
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

/// The bank that balances a turn of `radius` ridden at `speed`, radians. Whoever takes a bank
/// off it to get what is left to lean against must use this very function: worked out another
/// way it may come out a hair under the bank, and a [`Piece::Bend`] refuses less than nothing.
pub fn balanced(radius: f64, speed: f64) -> f64 {
    maths::atan(speed * speed / (radius * 9.81))
}

/// The bank of a turn of `radius` ridden at `speed`, radians (the one formula, DECISIONS
/// 2026-12-21): the bank that balances the turn, less the `pull` left for the rider to lean
/// against, never over `most`. A pull larger than the balanced bank gives a negative bank:
/// the track rolled the wrong way (an adverse bank), never by more than `adverse`.
pub fn bank_for(radius: f64, speed: f64, pull: f64, most: f64, adverse: f64) -> f64 {
    (balanced(radius, speed) - pull).clamp(-adverse, most)
}

/// The corners of a [`Piece::Bend`]: the curvature and the bank up to the end of the ease in
/// (signed), the ease out as `(metres into it, curvature, bank)` unsigned, and the length of
/// the steady part between them, which is negative when the angle is too small for the
/// eases.
type BendParts = (Vec<(f64, f64)>, Vec<(f64, f64)>, Vec<(f64, f64, f64)>, f64);

/// Along an ease the direction of the pull on the cart swings evenly from straight down to
/// where the steady turn holds it, the bank rolls evenly with it (a steady roll,
/// `bank / ease` a metre), and the curvature is whatever gives that pull: gentle at first,
/// tightening fastest at the end. So the pull past the bank grows evenly to `pull` and
/// never passes it.
fn bend_parts(
    radius: f64,
    angle: f64,
    bank: f64,
    pull: f64,
    ease: f64,
    lead_len: f64,
    lead_radius: f64,
) -> BendParts {
    assert!(radius > 0.0 && angle != 0.0 && ease > 0.0 && lead_len >= 0.0);
    assert!(pull >= 0.0 && bank + pull >= 0.0 && bank + pull < std::f64::consts::FRAC_PI_2);
    const STEPS: usize = 16;
    let turn = angle.abs();
    let kappa = 1.0 / radius;
    // The steady part's balanced bank tells the speed: v²/g = radius · tan(bank + pull).
    let full = bank + pull;
    let side = radius * maths::tan(full);
    // The lead: eased in over at most EASE_LEN, then held, flat.
    let (lead_kappa, lead_ease) = if lead_len > 0.0 {
        assert!(lead_radius >= radius, "a lead is no tighter than its turn");
        (1.0 / lead_radius, EASE_LEN.min(lead_len / 2.0))
    } else {
        (0.0, 0.0)
    };
    // The curvature and the bank `t` of the way (0 to 1) through an ease up from `k0`.
    let eased = |k0: f64, t: f64| {
        if full < 0.02 {
            // Next to no pull at all (a wide turn, a slow line): a plain ramp.
            return (k0 + (kappa - k0) * t, bank * t);
        }
        let from = maths::atan(k0 * side);
        ((maths::tan(from + (full - from) * t) / side), bank * t)
    };
    let sign = angle.signum();
    let mut yaw = vec![(0.0, 0.0)];
    let mut roll = vec![(0.0, 0.0)];
    if lead_len > 0.0 {
        yaw.push((lead_ease, sign * lead_kappa));
        yaw.push((lead_len, sign * lead_kappa));
        roll.push((lead_len, 0.0));
    }
    // Positive bank raises the left rail; a left turn wants the right rail higher.
    for i in 1..=STEPS {
        let t = i as f64 / STEPS as f64;
        let (k, b) = eased(lead_kappa, t);
        yaw.push((lead_len + ease * t, sign * k));
        roll.push((lead_len + ease * t, -sign * b));
    }
    // The way out mirrors an ease from straight; the steady part makes up the angle.
    let out: Vec<(f64, f64, f64)> = (0..STEPS)
        .map(|i| {
            let t = 1.0 - i as f64 / STEPS as f64;
            let (k, b) = eased(0.0, t);
            (ease * (1.0 - t), k, b)
        })
        .chain([(ease, 0.0, 0.0)])
        .collect();
    let in_turn: f64 = yaw
        .windows(2)
        .map(|w| 0.5 * (w[0].1 + w[1].1).abs() * (w[1].0 - w[0].0))
        .sum();
    let out_turn: f64 = out
        .windows(2)
        .map(|w| 0.5 * (w[0].1 + w[1].1) * (w[1].0 - w[0].0))
        .sum();
    let hold = (turn - in_turn - out_turn) / kappa;
    (yaw, roll, out, hold)
}

/// How many metres of steady turn a [`Piece::Bend`] of these numbers has between its eases:
/// negative when the angle is too small for them (a wider radius is needed).
pub fn bend_spare(radius: f64, angle: f64, bank: f64, pull: f64, ease: f64) -> f64 {
    bend_parts(radius, angle, bank, pull, ease, 0.0, 0.0).3
}

/// [`Piece::Bend`].
fn bend_profiles(
    radius: f64,
    angle: f64,
    bank: f64,
    pull: f64,
    ease: f64,
    lead_len: f64,
    lead_radius: f64,
) -> PieceProfiles {
    let (mut yaw, mut roll, out, hold) =
        bend_parts(radius, angle, bank, pull, ease, lead_len, lead_radius);
    assert!(
        hold >= -1e-9,
        "a bend of {:.1} degrees is too short for its eases",
        angle.abs().to_degrees()
    );
    let hold = hold.max(0.0);
    let sign = angle.signum();
    let at = lead_len + ease + hold;
    for (i, (x, k, b)) in out.iter().enumerate() {
        if i == 0 && hold < 1e-9 {
            continue;
        }
        yaw.push((at + x, sign * k));
        roll.push((at + x, -sign * b));
    }
    let len = at + ease;
    PieceProfiles {
        yaw_rate: Profile::lines(yaw),
        pitch_rate: Profile::constant(len, 0.0),
        bank: Profile::lines(roll),
    }
}

/// The eases of a [`Piece::Sweep`], as `(metres, curvature, bank)` unsigned from its beginning
/// up and from its end back, how far each turns, and the metres between them: negative when the
/// angle is too small.
type SweepParts = ([Vec<(f64, f64, f64)>; 2], f64);

fn sweep_parts(
    radii: (f64, f64),
    angle: f64,
    banks: (f64, f64),
    side: f64,
    ease: f64,
) -> SweepParts {
    const STEPS: usize = 16;
    assert!(radii.0 > 0.0 && radii.1 > 0.0 && side > 0.0 && ease > 0.0);
    let up = |radius: f64, bank: f64| -> Vec<(f64, f64, f64)> {
        let full = maths::atan(side / radius);
        (0..=STEPS)
            .map(|i| {
                let t = i as f64 / STEPS as f64;
                (ease * t, maths::tan(full * t) / side, bank * t)
            })
            .collect()
    };
    let turned = |v: &[(f64, f64, f64)]| -> f64 {
        v.windows(2)
            .map(|w| 0.5 * (w[0].1 + w[1].1) * (w[1].0 - w[0].0))
            .sum()
    };
    let eases = [up(radii.0, banks.0), up(radii.1, banks.1)];
    let left = angle.abs() - turned(&eases[0]) - turned(&eases[1]);
    (eases, left / (0.5 / radii.0 + 0.5 / radii.1))
}

/// How many metres a [`Piece::Sweep`] of these numbers has between its eases: negative when the
/// angle is too small for them.
pub fn sweep_spare(radii: (f64, f64), angle: f64, banks: (f64, f64), side: f64, ease: f64) -> f64 {
    sweep_parts(radii, angle, banks, side, ease).1
}

/// [`Piece::Sweep`].
fn sweep_profiles(
    radii: (f64, f64),
    angle: f64,
    banks: (f64, f64),
    side: f64,
    ease: f64,
    (dip, ramp): (f64, f64),
) -> PieceProfiles {
    let ([up, down], hold) = sweep_parts(radii, angle, banks, side, ease);
    assert!(hold >= -1e-9, "a sweep too short for its eases");
    let (hold, sign) = (hold.max(0.0), angle.signum());
    let len = 2.0 * ease + hold;
    // (The curvature and the bank go over evenly between the eases: straight lines.)
    let out = down.iter().rev().map(|&(x, k, b)| (len - x, k, b));
    let skip = usize::from(hold < 1e-9);
    let spots: Vec<(f64, f64, f64)> = up.iter().copied().chain(out.skip(skip)).collect();
    let pitch_rate = if dip == 0.0 {
        Profile::constant(len, 0.0)
    } else {
        let ramp = ramp.min(0.5 * len);
        let corner = EASE_LEN.min(0.5 * ramp);
        let rate = Trapezoid::peak_for_total(ramp, corner, dip);
        let mut parts = vec![Trapezoid::new(ramp, -rate, corner)];
        if len - 2.0 * ramp > 1e-9 {
            parts.push(Trapezoid::flat(len - 2.0 * ramp, 0.0));
        }
        parts.push(Trapezoid::new(ramp, rate, corner));
        Profile::new(parts)
    };
    PieceProfiles {
        yaw_rate: Profile::lines(spots.iter().map(|s| (s.0, sign * s.1)).collect()),
        pitch_rate,
        // Positive bank raises the left rail; a left turn wants the right rail higher.
        bank: Profile::lines(spots.iter().map(|s| (s.0, -sign * s.2)).collect()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bend turns by its angle, holds its radius and its bank in the middle, and tightens
    /// and banks over the same metres; as a switch leg it is flat and gentle first.
    #[test]
    fn a_bend_banks_as_it_tightens_and_a_leg_starts_flat() {
        let bank = bank_for(12.0, 20.0, 26f64.to_radians(), 1.3, 0.0);
        assert!(
            (bank.to_degrees() - 47.6).abs() < 0.1,
            "{}",
            bank.to_degrees()
        );
        assert_eq!(bank_for(500.0, 5.0, 0.3, 1.3, 0.0), 0.0);
        assert_eq!(bank_for(8.0, 30.0, 0.0, 1.0, 0.0), 1.0);
        // More pull than the turn has: rolled the wrong way, as far as allowed.
        let wrong = bank_for(100.0, 20.0, 34f64.to_radians(), 1.3, 0.5);
        assert!(
            (wrong.to_degrees() + 11.8).abs() < 0.1,
            "{}",
            wrong.to_degrees()
        );
        assert_eq!(bank_for(100.0, 20.0, 1.2, 1.3, 0.3), -0.3);
        let adverse = Piece::Bend {
            radius: 100.0,
            angle: 1.5,
            bank: wrong,
            pull: 34f64.to_radians(),
            ease: 12.0,
            lead_len: 0.0,
            lead_radius: 0.0,
        }
        .profiles();
        assert!((adverse.yaw_rate.total() - 1.5).abs() < 1e-12);
        // A left turn rolled the wrong way raises the left rail: positive geometric bank.
        assert!((adverse.bank.value(adverse.len() / 2.0) + wrong).abs() < 1e-12);
        let p = Piece::Bend {
            radius: 12.0,
            angle: -std::f64::consts::PI,
            bank,
            pull: 26f64.to_radians(),
            ease: 12.0,
            lead_len: 0.0,
            lead_radius: 0.0,
        }
        .profiles();
        assert!((p.yaw_rate.total() + std::f64::consts::PI).abs() < 1e-12);
        assert!((p.yaw_rate.value(p.len() / 2.0) + 1.0 / 12.0).abs() < 1e-12);
        // A right turn raises the left rail: positive geometric bank.
        assert!((p.bank.value(p.len() / 2.0) - bank).abs() < 1e-12);
        // On the way in the bank rolls evenly and the pull past it never passes the steady
        // part's 26 degrees.
        let side_g = 12.0 * (bank + 26f64.to_radians()).tan();
        for i in 0..=48 {
            let x = i as f64 * 0.25;
            assert!((p.bank.value(x) - bank * x / 12.0).abs() < 1e-9);
            let past = (p.yaw_rate.value(x).abs() * side_g).atan() - p.bank.value(x);
            assert!(past.to_degrees() < 26.5, "{x} m in: {}", past.to_degrees());
        }
        assert_eq!(p.bank.value(p.len()), 0.0);
        let leg = Piece::Bend {
            radius: 12.0,
            angle: 2.0,
            bank,
            pull: 26f64.to_radians(),
            ease: 12.0,
            lead_len: 18.0,
            lead_radius: 71.0,
        }
        .profiles();
        assert!((leg.yaw_rate.total() - 2.0).abs() < 1e-12);
        assert!((leg.yaw_rate.value(10.0) - 1.0 / 71.0).abs() < 1e-12);
        assert_eq!(leg.bank.value(18.0), 0.0);
        assert!((leg.bank.value(leg.len() - 13.0) + bank).abs() < 1e-12);
        assert_eq!(leg.yaw_rate.len(), leg.bank.len());
        assert_eq!(leg.yaw_rate.len(), leg.pitch_rate.len());
    }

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

    /// A plunge ends on the slope it was built to, bends less the faster the cart gets, and
    /// eases in and out like any piece.
    #[test]
    fn a_plunge_bends_less_as_the_cart_gathers_speed() {
        let rad = f64::to_radians;
        let piece = Piece::Plunge {
            from: rad(1.0),
            steep: rad(60.0),
            to: rad(6.1),
            speed: 13.1,
            lip_len: 55.0,
            hold_len: 6.0,
            foot_len: 37.0,
        };
        let p = piece.profiles();
        assert!((p.len() - 98.0).abs() < 1e-9 && (piece.len() - 98.0).abs() < 1e-9);
        assert!((p.pitch_rate.integral(55.0) + rad(59.0)).abs() < 1e-6);
        assert!((p.pitch_rate.integral(61.0) + rad(59.0)).abs() < 1e-6);
        assert!((p.pitch_rate.total() + rad(5.1)).abs() < 1e-6);
        for x in [0.0, 55.0, 58.0, 61.0, 98.0] {
            assert!(p.pitch_rate.value(x).abs() < 1e-9, "at {x}");
        }
        let (top, bottom) = (p.pitch_rate.value(8.0), p.pitch_rate.value(47.0));
        assert!(top < 2.0 * bottom && bottom < 0.0, "{top} then {bottom}");
        assert!(!piece.turns() && !piece.is_airtime());
    }

    #[test]
    fn all_profiles_share_a_length() {
        for piece in [
            Piece::Plunge {
                from: 0.03,
                steep: 0.8,
                to: 0.1,
                speed: 15.0,
                lip_len: 36.0,
                hold_len: 0.0,
                foot_len: 23.0,
            },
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
