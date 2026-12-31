//! One stretch of track with something of everything the game can draw, for the tests of both
//! crates: level and climbing track, drops, banks up to 40 degrees, bends that lean out, a crest,
//! two jumps over a gap, and a switch. Nothing of it is drawn at random, and no mine holds it.

use std::sync::LazyLock;

use super::{Piece, PlanParams, Planner, Route, Track};
use crate::space::{SpaceLayout, Span};
use crate::yard::Switch;

/// The run without its switch, about 3 km, clear of itself.
pub const RUN: &[Piece] = &[
    drop(15.0, 8.0, 25.0),
    level(35.0),
    turn(65.0, -82.0),
    level(100.0),
    drop(13.0, 21.0, 46.0),
    grade(41.0, -0.3),
    Piece::Jump {
        lip_angle: 0.3445,
        lip_len: 13.5,
        gap_len: 10.7,
        runout_len: 44.5,
    },
    level(60.0),
    grade(38.0, 0.7),
    drop(11.6, 20.0, 42.0),
    turn(120.0, -26.0),
    sweeper(109.0, -71.0, 14.2, 12.8),
    turn(111.0, -79.0),
    grade(57.5, -1.0),
    level(60.0),
    drop(12.2, 23.0, 26.0),
    turn(120.0, -26.0),
    sweeper(70.0, -96.0, 35.6, 11.5),
    level(119.0),
    lean_out(62.5, -72.0, 6.3),
    turn(58.0, 80.0),
    turn(115.0, 95.5),
    turn(112.0, -50.0),
    level(127.0),
    turn(42.5, 30.0),
    level(60.0),
    sweeper(34.5, -70.5, 40.0, 11.4),
    level(60.0),
    grade(40.0, 0.6),
    grade(45.0, -0.9),
    lean_out(83.0, -45.0, 12.1),
    drop(19.0, 23.0, 56.0),
    turn(120.0, -26.0),
    sweeper(120.0, -83.5, 34.5, 15.4),
    drop(12.0, 21.0, 44.0),
    lean_out(80.0, 58.0, 5.3),
    sweeper(98.0, -33.0, 19.4, 13.7),
    turn(65.0, -62.0),
    level(80.0),
    Piece::Crest {
        angle: 0.2566,
        up_len: 31.4,
        over_len: 9.6,
        runout_len: 40.8,
    },
    level(60.0),
    Piece::Jump {
        lip_angle: 0.4331,
        lip_len: 14.6,
        gap_len: 7.4,
        runout_len: 39.3,
    },
    level(38.0),
];

const fn level(len: f64) -> Piece {
    Piece::Straight { len }
}

const fn turn(radius: f64, degrees: f64) -> Piece {
    Piece::Arc {
        radius,
        angle: degrees.to_radians(),
        bank_in: 0.0,
    }
}

const fn grade(len: f64, degrees: f64) -> Piece {
    Piece::Grade {
        len,
        pitch_delta: degrees.to_radians(),
    }
}

const fn drop(degrees: f64, ramp_len: f64, hold_len: f64) -> Piece {
    Piece::Drop {
        drop_angle: degrees.to_radians(),
        ramp_len,
        hold_len,
    }
}

const fn sweeper(radius: f64, degrees: f64, bank: f64, bank_ease: f64) -> Piece {
    Piece::BankedSweeper {
        radius,
        angle: degrees.to_radians(),
        bank: bank.to_radians(),
        bank_ease,
    }
}

const fn lean_out(radius: f64, degrees: f64, bank: f64) -> Piece {
    Piece::AdverseBank {
        radius,
        angle: degrees.to_radians(),
        bank_out: bank.to_radians(),
    }
}

/// The switch: straight on, or away to the right.
static SWITCH: LazyLock<Switch> = LazyLock::new(|| Switch {
    ways: vec![
        (
            Route::Straight,
            vec![level(60.0), turn(110.0, -60.0), level(60.0)],
        ),
        (
            Route::Right,
            vec![
                Piece::Fork {
                    side: 1.0,
                    radius: 120.0,
                    angle: 0.45,
                },
                turn(110.0, 60.0),
                level(60.0),
            ],
        ),
    ],
    default: Route::Straight,
    crossing: None,
});

fn begin() -> (Planner, Track) {
    let mut params = PlanParams::yard();
    params.space = Default::default();
    // (The laps' speed: a cart that stands does not fly over a gap.)
    params.v_start = 14.0;
    let (mut planner, mut track) = (Planner::new(1, params), Track::new());
    planner.extend_to(&mut track, 1.0);
    (planner, track)
}

/// [`RUN`], laid in plain rock (`Planner::space` has nothing open in it).
pub fn run() -> (Planner, Track) {
    let (mut planner, mut track) = begin();
    planner.lay_run(&mut track, RUN);
    (planner, track)
}

/// A few pieces and then a switch nobody has come to yet, both ways laid to their ends.
pub fn open_switch() -> (Planner, Track) {
    let (mut planner, mut track) = begin();
    planner.lay_switch_here(&mut track, &RUN[1..4], &SWITCH);
    (planner, track)
}

/// The same switch at `s` of a level track.
pub fn switch_at(s: f64) -> (Planner, Track) {
    let (mut planner, mut track) = begin();
    let run_up = level(s - planner.cursor_s());
    planner.lay_switch_here(&mut track, &[run_up], &SWITCH);
    (planner, track)
}

/// The tracks the checks walk, with where each is open: the test yard with its hollows and sets,
/// the run and the open switch through plain rock, and the switch at the edge of the yard's
/// deepest hall, which its ways then ride through beside each other.
pub fn all() -> Vec<(&'static str, Track, SpaceLayout)> {
    let mut yard = Track::new();
    let mut planner = Planner::new(1, PlanParams::yard());
    planner.plan_to(&mut yard, yard_end());
    let space = *planner.space();
    let halls = space.open_spans(0.0, yard_end());
    let deep = |sp: &Span| space.section_at((sp.s0 + sp.s1) * 0.5).depth;
    let hall = (halls.iter())
        .filter(|sp| sp.len() > 30.0)
        .max_by(|a, b| deep(a).total_cmp(&deep(b)))
        .expect("a hall in the yard");
    let plain = SpaceLayout::default();
    vec![
        ("the yard", yard, space),
        ("the run", run().1, plain),
        ("the fork", open_switch().1, plain),
        ("the switch", switch_at(hall.s0 + 5.0).1, space),
    ]
}

/// Where the first lap of the yard is over.
pub fn yard_end() -> f64 {
    crate::yard::LAP_START + crate::yard::lap().len + 60.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::track::HazardKind;

    #[test]
    fn it_has_something_of_everything_and_keeps_clear_of_itself() {
        let (planner, track) = run();
        let gaps = |t: &Track| {
            (t.segments().flat_map(|g| &g.hazards))
                .filter(|h| h.kind == HazardKind::FullGap)
                .count()
        };
        assert_eq!(gaps(&track), 2);
        assert!(track.segments().any(|g| g.info.flight_top.is_some()));
        let on_timber = track
            .segments()
            .filter(|g| crate::density::segment_timbered(g));
        let on_timber = on_timber.count();
        assert!(on_timber > 10 && track.segments().count() - on_timber > 10);
        assert!(planner.space().open_spans(0.0, 1e4).is_empty());
        let all: Vec<_> = (track.segments().flat_map(|g| &g.samples))
            .step_by(8)
            .collect();
        for (i, a) in all.iter().enumerate() {
            for b in all[..i].iter().filter(|b| a.s - b.s > 60.0) {
                let d = a.frame.pos.distance(b.frame.pos);
                assert!(d > 12.0, "{d:.1} m apart at {:.0} and {:.0} m", a.s, b.s);
            }
        }
        let (_, track) = open_switch();
        assert_eq!(track.next_switch().unwrap().routes().count(), 2);
    }
}
