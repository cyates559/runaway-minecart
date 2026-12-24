//! The three lanes ridden with the cart's own step, in a process of its own (the yard's lap is
//! built once in a process).

use minecart_gen::track::{PlanParams, Planner, Route, Track};
use minecart_gen::yard;
use minecart_sim::{
    choice_signal, step, CartInput, CartState, DerailCause, Mode, RollMode, SimParams,
};

const DT: f64 = 1.0 / 120.0;

/// Which way through a rider likes best, of those that lead on past the buffer stops.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Likes {
    /// Sits still whatever comes.
    Nothing,
    /// To stay on the lane.
    Staying,
    /// To change over, to this side first.
    Changing(Route),
}

#[derive(Default)]
struct Ridden {
    changes: usize,
    /// Places where the cart went another way than the rider meant.
    missed: Vec<String>,
    /// The most roll when a rider comes to the next place to choose, degrees.
    roll_at_points: f64,
    most_roll: f64,
    speed: (f64, f64),
    /// Where and why the cart came off.
    off: Option<(f64, DerailCause)>,
}

/// Ride a lap, leaning from `before` seconds ahead of the points to `after` seconds past them.
fn ride(roll_mode: RollMode, likes: Likes, before: f64, after: f64) -> Ridden {
    let params = SimParams {
        roll_mode,
        ..SimParams::default()
    };
    let lap = yard::lap();
    let mut track = Track::new();
    let mut planner = Planner::new(1, PlanParams::lap());
    let mut st = CartState::at_speed(2.0, PlanParams::lap().v_start);
    let mut out = Ridden {
        speed: (f64::MAX, 0.0),
        ..Ridden::default()
    };
    let mut report = Default::default();
    let mut frog = f64::NEG_INFINITY;
    // The leg of the sheet under the cart, on the stretch it is on.
    let mut stretch = usize::MAX;
    let mut leg = lap.sheets[0].1.first();
    let mut want = Route::Straight;
    while st.s < yard::LAP_START + lap.len - 1.0 {
        planner.maintain(&mut track, st.s);
        let next = track.next_switch().copied();
        let mut lean = 0.0;
        if let Some(sw) = next.filter(|sw| sw.frog_s - st.s < before * st.v) {
            let x = sw.frog_s - yard::LAP_START;
            let at = lap.marks.iter().position(|m| x < m.s1).unwrap();
            let sheet = &lap.sheets[at].1;
            if at != stretch {
                (stretch, leg) = (at, sheet.first());
            }
            while sheet.ways(&leg).len() < 2 {
                leg = sheet.ways(&leg)[0].1;
            }
            assert!((lap.marks[at].s0 + leg.z1 - x).abs() < 1e-6);
            let open: Vec<Route> = sheet
                .ways(&leg)
                .iter()
                .filter(|(_, l)| sheet.open(l))
                .map(|(r, _)| *r)
                .collect();
            want = match likes {
                Likes::Nothing => Route::Straight,
                Likes::Staying => *open
                    .iter()
                    .find(|r| **r == Route::Straight)
                    .unwrap_or(&open[0]),
                Likes::Changing(side) => *open
                    .iter()
                    .find(|r| **r == side)
                    .or(open.iter().find(|r| **r != Route::Straight))
                    .unwrap_or(&open[0]),
            };
            lean = -want.sign();
        } else if st.s - frog < after * st.v {
            lean = -want.sign();
        }
        if let Some(sw) = next.filter(|sw| sw.frog_s - st.s <= 3.0 * st.v * DT) {
            let signal = choice_signal(&st, &report, &params, lean);
            out.roll_at_points = out.roll_at_points.max(if want == Route::Straight {
                st.phi.abs().to_degrees()
            } else {
                0.0
            });
            let res = planner.resolve(&mut track, sw.id, signal);
            if res.route != want {
                out.missed.push(format!(
                    "{:?} for {want:?} at {:.0} m",
                    res.route, sw.frog_s
                ));
            }
            out.changes += usize::from(res.route != Route::Straight);
            let sheet = &lap.sheets[stretch].1;
            leg = sheet
                .ways(&leg)
                .iter()
                .find(|(r, _)| *r == res.route)
                .unwrap()
                .1;
            out.speed = (out.speed.0.min(st.v), out.speed.1.max(st.v));
            frog = sw.frog_s;
        }
        report = step(
            &mut st,
            &CartInput {
                lean,
                ..CartInput::default()
            },
            &params,
            &track,
            DT,
        );
        out.most_roll = out.most_roll.max(st.phi.abs().to_degrees());
        if st.mode == Mode::Derailed {
            out.off = Some((st.s - yard::LAP_START, st.derail_cause.unwrap()));
            return out;
        }
        assert!(!report.off_track && st.v > 5.0, "stuck at {:.0} m", st.s);
    }
    out
}

/// Whoever goes the open way comes through, both modes; whoever sits still meets a stop.
#[test]
fn the_three_lanes_are_ridden_through() {
    assert!(yard::use_lap("lanes"));
    println!("the lap is {:.0} m", yard::lap().len);
    let mut wrong = Vec::new();
    for mode in [RollMode::Kinematic, RollMode::Physical] {
        for likes in [
            Likes::Staying,
            Likes::Changing(Route::Left),
            Likes::Changing(Route::Right),
        ] {
            for (before, after) in [(0.3, 0.0), (0.3, 0.5), (0.3, 0.9), (0.6, 0.5)] {
                let r = ride(mode, likes, before, after);
                let line = format!(
                    "{} {likes:?}, lean {before} s before to {after} s after: {} changes at {:.1} to {:.1} m/s, rolled {:.0} at the most, {:.0} left where they go straight on, off {:?}, missed {:?}",
                    mode.name(), r.changes, r.speed.0, r.speed.1, r.most_roll, r.roll_at_points, r.off, r.missed
                );
                println!("{line}");
                if r.off.is_some() || !r.missed.is_empty() {
                    wrong.push(line);
                }
            }
        }
        let still = ride(mode, Likes::Nothing, 0.3, 0.5);
        println!("{} sitting still: off at {:?}", mode.name(), still.off);
        assert!(matches!(still.off, Some((_, DerailCause::HitBufferStop))));
        assert_eq!(still.changes, 0);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
