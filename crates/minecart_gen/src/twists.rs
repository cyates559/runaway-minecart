//! The four twisty bits of the new mine to ride (round `mine-1`; the user, 2026-12-23: all
//! four wanted, each ridden before it stays), as a lap of the test yard: a slalom, a zigzag, a
//! knot and a corkscrew after a plunge, with easy track between them. Plain tunnel in solid
//! rock: the caves they belong in are not dug yet.

use crate::track::{bank_for, Piece, EASE_LEN};
use crate::yard::Lap;

/// The slope of the lap, degrees, and the speed a run begins at, m/s: a line about 350 m
/// down, where a cart coasts at 19.2.
pub const PITCH_DEG: f64 = crate::yard::plunges::PITCH_DEG;
pub const SPEED: f64 = crate::yard::plunges::SPEED;
/// The most a turn is banked, degrees, and the fastest it rolls, degrees a second (as the
/// mine's own bends).
const BANK_MOST: f64 = 64.0;
const ROLL: f64 = 100.0;
/// Easy track between two of them, metres at least.
const BETWEEN: f64 = 170.0;

/// A turn ridden at `v` that leaves `pull` degrees to lean against; `angle` in degrees,
/// positive to the left.
fn turn(radius: f64, angle: f64, v: f64, pull: f64) -> Piece {
    let bank = bank_for(
        radius,
        v,
        pull.to_radians(),
        BANK_MOST.to_radians(),
        12.0_f64.to_radians(),
    );
    Piece::Bend {
        radius,
        angle: angle.to_radians(),
        bank,
        pull: (v * v / (radius * 9.81)).atan() - bank,
        ease: EASE_LEN.max(bank.abs() * v / ROLL.to_radians()),
        lead_len: 0.0,
        lead_radius: 0.0,
    }
}
fn straight(len: f64) -> Piece {
    Piece::Straight { len }
}

/// Quick left-rights, as round pillars of rock.
fn slalom() -> Vec<Piece> {
    let mut out = vec![turn(24.0, 35.0, 19.0, 24.0)];
    for i in 0..5 {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        out.push(turn(24.0, side * 70.0, 19.0, 24.0));
    }
    out.push(turn(24.0, 35.0, 19.0, 24.0));
    out
}
/// Hairpins one below the other, as down a cave's wall.
fn zigzag() -> Vec<Piece> {
    let mut out = Vec::new();
    for i in 0..3 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        out.push(turn(13.0, side * 180.0, 18.0, 20.0));
        out.push(straight(20.0));
    }
    out.push(turn(13.0, -180.0, 18.0, 20.0));
    out
}
/// Over and then under itself, once to the left and once to the right.
fn knot() -> Vec<Piece> {
    vec![
        straight(28.0),
        turn(16.0, 270.0, 18.5, 20.0),
        straight(56.0),
        turn(16.0, -270.0, 18.5, 20.0),
        straight(28.0),
    ]
}
/// A plunge and, straight out of it, a tight spiral of two turns.
fn corkscrew() -> (Vec<Piece>, Vec<Piece>) {
    let level = 1.5_f64;
    let run_up = vec![
        Piece::Grade {
            len: 20.0,
            pitch_delta: (-PITCH_DEG - level).to_radians(),
        },
        straight(110.0),
    ];
    let plunge = Piece::Plunge {
        from: level.to_radians(),
        steep: 32.0_f64.to_radians(),
        to: (-PITCH_DEG).to_radians(),
        speed: 15.2,
        lip_len: 23.0,
        hold_len: 25.0,
        foot_len: 15.0,
    };
    (run_up, vec![plunge, turn(15.0, -720.0, 22.0, 15.0)])
}

/// The lap of the yard's list (`--lap twists`).
pub(crate) fn lap() -> Lap {
    let mut lap = Lap::new(PITCH_DEG);
    lap.noun = "twist";
    lap.push(straight(60.0));
    let (run_up, cork) = corkscrew();
    for (words, run_up, pieces) in [
        ("slalom, quick left-rights", vec![], slalom()),
        (
            "zigzag, four hairpins one below the other",
            vec![],
            zigzag(),
        ),
        ("knot, over and then under itself, twice", vec![], knot()),
        (
            "corkscrew, a plunge and a tight spiral out of it",
            run_up,
            cork,
        ),
    ] {
        lap.mark(words.to_string(), &run_up, &pieces);
        easy(&mut lap);
    }
    lap
}

/// Easy track that sways a little, before the next thing to ride.
pub(crate) fn easy(lap: &mut Lap) {
    let end = lap.len + BETWEEN;
    let mut left = true;
    lap.push(straight(40.0));
    while lap.len < end {
        lap.push(Piece::SBend {
            radius: 150.0,
            angle: if left { 0.2 } else { -0.2 },
            straight_len: 0.0,
        });
        left = !left;
    }
    lap.push(straight(30.0));
}
