//! The bare lanes lap ridden with the cart's own step, in a process of its own (the yard's lap
//! is built once in a process).

use minecart_gen::track::{PlanParams, Planner, Route, Track};
use minecart_gen::yard;
use minecart_sim::{choice_signal, step, CartInput, CartState, Mode, RollMode, SimParams};

const DT: f64 = 1.0 / 120.0;

/// What the rider does about a change of lane.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Rider {
    /// Sits still.
    Still,
    /// Leans to it `before` seconds ahead of the points and lets go `after` seconds past them.
    Leans { before: f64, after: f64 },
}

struct Ridden {
    routes: Vec<Route>,
    /// Speed at the points, and the most roll from there to the end of the change, degrees.
    speed: Vec<f64>,
    roll: Vec<f64>,
}

/// Ride a lap; an error says where the cart came off.
fn ride(roll_mode: RollMode, rider: Rider) -> Result<Ridden, String> {
    let params = SimParams {
        roll_mode,
        ..SimParams::default()
    };
    let lap = yard::lap();
    let mut track = Track::new();
    let mut planner = Planner::new(1, PlanParams::lap());
    let mut st = CartState::at_speed(2.0, PlanParams::lap().v_start);
    let mut out = Ridden {
        routes: Vec::new(),
        speed: Vec::new(),
        roll: Vec::new(),
    };
    let mut report = Default::default();
    let mut frog = f64::NEG_INFINITY;
    let mut toward = 0.0;
    while st.s < yard::LAP_START + lap.len - 1.0 {
        planner.maintain(&mut track, st.s);
        let next = track.next_switch().copied();
        let mut lean = 0.0;
        if let Rider::Leans { before, after } = rider {
            if let Some(sw) = next.filter(|sw| sw.frog_s - st.s < before * st.v) {
                toward = if sw.branch(Route::Right).is_some() {
                    1.0
                } else {
                    -1.0
                };
                lean = toward;
            } else if st.s - frog < after * st.v {
                lean = toward;
            }
        }
        if let Some(sw) = next.filter(|sw| sw.frog_s - st.s <= 3.0 * st.v * DT) {
            let signal = choice_signal(&st, &report, &params, lean);
            let res = planner.resolve(&mut track, sw.id, signal);
            out.routes.push(res.route);
            out.speed.push(st.v);
            out.roll.push(0.0);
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
        if st.mode == Mode::Derailed {
            return Err(format!(
                "off at {:.0} m, {:.0} past the points",
                st.s,
                st.s - frog
            ));
        }
        assert!(!report.off_track && st.v > 5.0, "stuck at {:.0} m", st.s);
        if st.s - frog < yard::lanes::CHANGE + 20.0 {
            let most = out.roll.last_mut().unwrap();
            *most = most.max(st.phi.abs().to_degrees());
        }
    }
    Ok(out)
}

#[test]
fn the_bare_lanes_are_ridden_both_ways() {
    assert!(yard::use_lap("lanes-bare"));
    println!("the lap is {:.0} m", yard::lap().len);
    for mode in [RollMode::Kinematic, RollMode::Physical] {
        for rider in [
            Rider::Still,
            Rider::Leans {
                before: 0.3,
                after: 0.0,
            },
            Rider::Leans {
                before: 0.3,
                after: 0.5,
            },
            Rider::Leans {
                before: 0.3,
                after: 0.9,
            },
            Rider::Leans {
                before: 0.6,
                after: 0.5,
            },
        ] {
            match ride(mode, rider) {
                Ok(r) => println!(
                    "{} {rider:?}: {:?} at {:.1?} m/s, rolled {:.0?} degrees at the most",
                    mode.name(),
                    r.routes,
                    r.speed,
                    r.roll
                ),
                Err(e) => println!("{} {rider:?}: {e}", mode.name()),
            }
        }
        let still = ride(mode, Rider::Still).unwrap();
        assert_eq!(still.routes, [Route::Straight; 2]);
        assert!(still.roll.iter().all(|r| *r < 1.0));
        let over = ride(
            mode,
            Rider::Leans {
                before: 0.3,
                after: 0.5,
            },
        )
        .unwrap();
        assert_eq!(over.routes, [Route::Right, Route::Left]);
    }
}
