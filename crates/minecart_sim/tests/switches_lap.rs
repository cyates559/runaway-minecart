//! The tilted switches ridden with the cart's own step, in a process of its own (the yard's lap
//! is built once in a process).

use minecart_gen::track::{PlanParams, Planner, Route, Track};
use minecart_gen::yard::{self, switches::SWITCHES};
use minecart_sim::{
    choice_signal, step, CartInput, CartState, Mode, RollMode, SimParams, StepReport,
};

const DT: f64 = 1.0 / 120.0;

/// What a rider does between the choices.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Rider {
    /// Nothing, not even at a choice.
    Nothing,
    /// Leans fully for the way they want from 0.4 s before the points to 0.3 s after, then
    /// lets go.
    Leans,
    /// Leans for it as long as that before the points, and otherwise against whatever pulls.
    Balances,
}

#[derive(Clone, Debug)]
struct Ridden {
    want: Route,
    took: Route,
    speed: f64,
    /// The most roll from the points on, degrees.
    roll: f64,
    /// Where it came off, metres past the points.
    off: Option<f64>,
}

/// Ride the lap once, for the `way`-th way of every switch. A cart that comes off is put back
/// on the rails where it was.
fn ride(mode: RollMode, way: usize, rider: Rider) -> Vec<Ridden> {
    let params = SimParams {
        roll_mode: mode,
        ..SimParams::default()
    };
    let lap = yard::lap();
    let mut track = Track::new();
    let mut planner = Planner::new(1, PlanParams::lap());
    planner.maintain(&mut track, 1.0);
    let mut st = CartState::at_speed(4.0, 19.2);
    let mut report = StepReport::default();
    let mut out: Vec<Ridden> = Vec::new();
    let mut frog = f64::NEG_INFINITY;
    while st.s < yard::LAP_START + lap.len - 5.0 {
        planner.maintain(&mut track, st.s);
        let next = track.next_switch().copied();
        let want = lap.switches.get(out.len()).map(|(_, sw)| sw.ways[way].0);
        let near = next.is_some_and(|sw| sw.frog_s - st.s < 0.4 * st.v);
        let past = rider == Rider::Leans && st.s >= frog && st.s - frog < 0.3 * st.v;
        let toward = if near {
            want
        } else {
            out.last().filter(|_| past).map(|r| r.want)
        };
        let lean = match toward {
            _ if rider == Rider::Nothing => 0.0,
            Some(route) if route != Route::Straight => -route.sign(),
            _ if rider == Rider::Balances && report.f_u < -1e-6 => {
                (params.h * report.f_r / report.f_u / params.y_max).clamp(-1.0, 1.0)
            }
            _ => 0.0,
        };
        if let Some(sw) = next.filter(|sw| sw.frog_s - st.s <= 3.0 * st.v * DT) {
            let signal = choice_signal(&st, &report, &params, lean);
            frog = sw.frog_s;
            out.push(Ridden {
                want: want.unwrap(),
                took: planner.resolve(&mut track, sw.id, signal).route,
                speed: st.v,
                roll: 0.0,
                off: None,
            });
        }
        let input = CartInput {
            lean,
            ..CartInput::default()
        };
        report = step(&mut st, &input, &params, &track, DT);
        if let Some(r) = out.last_mut() {
            r.roll = r.roll.max(st.phi.abs().to_degrees());
        }
        if st.mode == Mode::Derailed {
            if let Some(r) = out.last_mut() {
                r.off.get_or_insert(st.s - frog);
            }
            st = CartState::at_speed(st.s, 19.2);
            report = StepReport::default();
        }
        assert!(!report.off_track && st.v > 5.0, "stuck at {:.0} m", st.s);
    }
    out
}

#[test]
fn the_tilted_switches_are_ridden_both_ways() {
    assert!(yard::use_lap("switches"));
    println!("the lap is {:.0} m", yard::lap().len);
    for mode in [RollMode::Kinematic, RollMode::Physical] {
        for rider in [Rider::Nothing, Rider::Leans, Rider::Balances] {
            for way in 0..2 {
                if rider == Rider::Nothing && way == 1 {
                    continue;
                }
                let rides = ride(mode, way, rider);
                assert_eq!(rides.len(), SWITCHES.len());
                for (no, (r, m)) in rides.iter().zip(&yard::lap().marks).enumerate() {
                    println!(
                        "{} {rider:?} {}. {}: wants {:?}, took {:?}, {:.1} m/s, roll {:.0}{}",
                        mode.name(),
                        no + 1,
                        m.words,
                        r.want,
                        r.took,
                        r.speed,
                        r.roll,
                        r.off
                            .map_or(String::new(), |s| format!(", OFF {s:.0} m past"))
                    );
                    if rider == Rider::Balances {
                        assert_eq!(r.took, r.want, "switch {}", no + 1);
                        assert_eq!(r.off, None, "switch {}", no + 1);
                    }
                    assert!(rider != Rider::Nothing || r.off.is_none(), "{}", no + 1);
                }
            }
        }
    }

    // Back after a crash at the ninth: the lap begins with it, and is as rideable as before.
    let ninth = yard::lap().marks[8].s0 + yard::LAP_START + 5.0;
    assert_eq!(yard::restart_at(ninth), Some(9));
    assert_eq!(yard::lap().marks[0].no, 9);
    assert_eq!(yard::restart_at(3.0), None);
    let rides = ride(RollMode::Kinematic, 1, Rider::Balances);
    assert_eq!(rides.len(), SWITCHES.len());
    assert!(rides.iter().all(|r| r.took == r.want && r.off.is_none()));
}
