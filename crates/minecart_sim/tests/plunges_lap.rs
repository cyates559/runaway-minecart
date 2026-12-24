//! The plunges lap ridden with the cart's own step, in a process of its own (the yard's lap is
//! built once in a process): nobody leans, nobody brakes.

use minecart_gen::track::{PlanParams, Planner, Track};
use minecart_gen::yard::{self, plunges::PLUNGES};
use minecart_sim::{step, CartInput, CartState, Mode, RollMode, SimParams};

const DT: f64 = 1.0 / 120.0;

struct Ridden {
    speed_at_lip: f64,
    least: f64,
    most: f64,
    speed_out: f64,
    falls: f64,
    steepest: f64,
    hop: f64,
    flew: bool,
}

/// Ride one lap. With `faster`, every lip is met at that many times the speed it is built for.
fn ride(track: &Track, roll_mode: RollMode, faster: Option<f64>) -> Vec<Ridden> {
    let params = SimParams {
        roll_mode,
        ..SimParams::default()
    };
    let lap = yard::lap();
    let mut st = CartState::at_speed(2.0, PlanParams::lap().v_start);
    let mut out: Vec<Ridden> = Vec::new();
    let mut inside = false;
    let mut y0 = 0.0;
    let g = params.gravity;
    while st.s < yard::LAP_START + lap.len - 1.0 {
        assert_ne!(
            st.mode,
            Mode::Derailed,
            "{roll_mode:?}: off at {:.0} m",
            st.s
        );
        let x = st.s - yard::LAP_START;
        let here = lap.marks.iter().any(|m| x >= m.s0 && x < m.s1);
        if here && !inside {
            let speed_at_lip = st.v;
            if let Some(k) = faster {
                st.v = k * PLUNGES[out.len()].speed;
            }
            y0 = track.eval(st.s).unwrap().pos.y;
            out.push(Ridden {
                speed_at_lip,
                least: f64::INFINITY,
                most: 0.0,
                speed_out: 0.0,
                falls: 0.0,
                steepest: 0.0,
                hop: 0.0,
                flew: false,
            });
        }
        let rep = step(&mut st, &CartInput::default(), &params, track, DT);
        assert!(!rep.off_track && st.v > 5.0, "stuck at {:.0} m", st.s);
        let frame = track.eval(st.s).unwrap();
        if let Some(r) = out.last_mut() {
            r.hop = r.hop.max(rep.height);
            r.flew |= rep.lifted_off;
            if here {
                if st.mode == Mode::OnRail && rep.landed_air.is_none() {
                    r.least = r.least.min(-rep.f_u / g);
                    r.most = r.most.max(-rep.f_u / g);
                }
                r.speed_out = st.v;
                r.falls = y0 - frame.pos.y;
                r.steepest = r.steepest.max(-frame.tangent.y.asin().to_degrees());
            }
        }
        inside = here;
    }
    out
}

#[test]
fn the_plunges_are_ridden_on_the_rails() {
    assert!(yard::use_lap("plunges"));
    let mut track = Track::new();
    let mut planner = Planner::new(1, PlanParams::lap());
    planner.plan_to(&mut track, yard::LAP_START + yard::lap().len + 80.0);
    println!("the lap is {:.0} m", yard::lap().len);
    for mode in [RollMode::Kinematic, RollMode::Physical] {
        for faster in [None, Some(0.9), Some(1.1)] {
            let rides = ride(&track, mode, faster);
            assert_eq!(rides.len(), PLUNGES.len());
            for (r, p) in rides.iter().zip(PLUNGES) {
                println!(
                    "{} {faster:?}: {:.0} degrees{}: {:.1} m/s at the lip, {:.0} % of the weight left at the least, {:.1} g at the foot, falls {:.1} m, {:.1} m/s out, hop {:.2} m",
                    mode.name(),
                    p.steep,
                    if p.run_up.is_none() { " at full speed" } else { "" },
                    r.speed_at_lip,
                    100.0 * r.least,
                    r.most,
                    r.falls,
                    r.speed_out,
                    r.hop
                );
                assert!((r.steepest - p.steep).abs() < 0.5);
                assert!((r.falls - p.falls).abs() < 1.5, "falls {:.1} m", r.falls);
                assert!(r.most < 5.0, "{:.1} g at the foot", r.most);
                assert!(r.hop < 0.7, "a hop of {:.2} m", r.hop);
                match faster {
                    None => assert!((r.speed_at_lip - p.speed).abs() < 0.3),
                    Some(k) if k > 1.0 => continue,
                    Some(_) => {}
                }
                assert!(!r.flew && r.least > 0.08, "the cart leaves the rails");
            }
        }
    }
}
