//! The obstacles' lap (round `obstacles`) ridden with the cart's own step, in a process of its
//! own (the yard's lap is built once in a process): boulders that close a lane, a rail missing,
//! rocks fallen on one rail. The rider chooses a lane that is open, as on the lanes' lap, and
//! gets up on two wheels for what lies on it with the fairness bot's hands (`bot::drive`).

use minecart_gen::track::{Closed, PlanParams, Planner, Route, Track, CART_LENGTH};
use minecart_gen::yard;
use minecart_sim::bot::{drive, BotParams};
use minecart_sim::{
    choice_signal, step, CartInput, CartState, DerailCause, Mode, RollMode, SimParams,
};

const DT: f64 = 1.0 / 120.0;

/// Which way through a rider likes best, of those that lead on past the buffer stops.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Likes {
    /// To stay on the lane, but sits still from this far along the lap on, whatever comes.
    NothingFrom(f64),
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
    /// How many times it went up on two wheels for something on its lane.
    lifts: usize,
}

/// Ride a lap, leaning from `before` seconds ahead of the points to `after` seconds past them.
/// `lifts`: whether the rider gets up on two wheels for what lies on the lane.
fn ride(roll_mode: RollMode, likes: Likes, before: f64, after: f64, lifts: bool) -> Ridden {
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
    let mut lifting = false;
    while st.s < yard::LAP_START + lap.len - 1.0 {
        planner.maintain(&mut track, st.s);
        let next = track.next_switch().copied();
        let mut lean = 0.0;
        let mut choosing = true;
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
                Likes::NothingFrom(at) if x > at => Route::Straight,
                Likes::Staying | Likes::NothingFrom(_) => *open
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
        } else {
            choosing = false;
        }
        if !choosing && lifts {
            let (input, action) = drive(&track, &st, &report, &params, &BotParams::default());
            lean = input.lean;
            let up = matches!(
                action,
                minecart_sim::bot::BotAction::Lift(_) | minecart_sim::bot::BotAction::Hold(_)
            );
            out.lifts += usize::from(up && !lifting);
            lifting = up;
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

/// Whoever goes an open way and gets up on two wheels for what lies on it comes through,
/// both modes. Whoever sits still runs into the first buffer stop, or, further on, into the
/// first boulder with nothing before it, where its rails leave their line; whoever chooses well but never
/// lifts a wheel comes off at the first missing rail.
#[test]
fn the_obstacles_are_ridden_through() {
    assert!(yard::use_lap("obstacles"));
    println!("the lap is {:.0} m", yard::lap().len);
    let mut wrong = Vec::new();
    for mode in [RollMode::Kinematic, RollMode::Physical] {
        for likes in [
            Likes::Staying,
            Likes::Changing(Route::Left),
            Likes::Changing(Route::Right),
        ] {
            for (before, after) in [(0.3, 0.5), (0.6, 0.5)] {
                let r = ride(mode, likes, before, after, true);
                let line = format!(
                    "{} {likes:?}, lean {before} s before to {after} s after: {} changes, {} times on two wheels, {:.1} to {:.1} m/s, rolled {:.0} at the most, off {:?}, missed {:?}",
                    mode.name(), r.changes, r.lifts, r.speed.0, r.speed.1, r.most_roll, r.off, r.missed
                );
                println!("{line}");
                if r.off.is_some() || !r.missed.is_empty() || r.lifts < 5 {
                    wrong.push(line);
                }
            }
        }
        let still = ride(mode, Likes::NothingFrom(0.0), 0.3, 0.5, true);
        println!("{} sitting still: off at {:?}", mode.name(), still.off);
        assert!(matches!(still.off, Some((_, DerailCause::HitBufferStop))));
        assert_eq!(still.changes, 0);
        // The first boulder with nothing before it, and a rider who sits still before its points.
        let lap = yard::lap();
        let bare = (lap.sheets[0].1.stops.iter())
            .find(|p| matches!(p.what, Closed::Boulder { warned: false, .. }))
            .unwrap();
        let from = lap.marks[0].s0 + bare.z;
        let late = ride(mode, Likes::NothingFrom(from - 100.0), 0.3, 0.5, true);
        println!("{} still from there on: off at {:?}", mode.name(), late.off);
        assert!(
            matches!(late.off, Some((at, DerailCause::HitBoulder))
                if (at + CART_LENGTH * 0.5 - from).abs() < 0.3),
            "{:?}, the rails leave their line at {from:.1}",
            late.off
        );
        let flat = ride(mode, Likes::Staying, 0.3, 0.5, false);
        println!("{} never on two wheels: off at {:?}", mode.name(), flat.off);
        let second = yard::lap().marks[1].s0;
        assert!(
            matches!(flat.off, Some((at, DerailCause::FellInGap | DerailCause::RailEnd)) if at > second),
            "{:?}",
            flat.off
        );
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
