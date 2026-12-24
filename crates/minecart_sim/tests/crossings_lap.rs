//! The level crossings ridden with the cart's own step, in a process of its own (the yard's lap
//! is built once in a process).

use minecart_gen::track::{PlanParams, Planner, Route, Show, Track};
use minecart_gen::yard::{
    self,
    crossings::{CURVED, PLAIN},
};
use minecart_sim::{
    choice_signal, step, CartInput, CartState, Mode, RollMode, SimParams, StepReport,
};

const DT: f64 = 1.0 / 120.0;

/// Ride the lap once, leaning for the curve or not at all: the most roll, the least and the
/// most speed, and how often the cart went over the middle of a crossing.
fn ride(mode: RollMode, curve: bool) -> (f64, f64, f64, usize) {
    let params = SimParams {
        roll_mode: mode,
        ..SimParams::default()
    };
    let lap = yard::lap();
    let mut track = Track::new();
    let mut planner = Planner::new(1, PlanParams::lap());
    let mut st = CartState::at_speed(4.0, 19.2);
    let mut report = StepReport::default();
    let (mut roll, mut slow, mut fast, mut over) = (0.0f64, f64::INFINITY, 0.0f64, 0);
    let mut frog = f64::NEG_INFINITY;
    let mut taken = 0;
    let mut toward = 0.0;
    while st.s < yard::LAP_START + lap.len - 5.0 {
        planner.maintain(&mut track, st.s);
        let next = track.next_switch().copied();
        let near = next.is_some_and(|sw| sw.frog_s - st.s < 0.4 * st.v);
        if near && curve {
            let (_, sw) = &lap.switches[taken];
            toward = -sw.ways[1].0.sign();
        }
        let lean = if near || st.s - frog < 0.3 * st.v {
            toward
        } else {
            0.0
        };
        if let Some(sw) = next.filter(|sw| sw.frog_s - st.s <= 3.0 * st.v * DT) {
            let signal = choice_signal(&st, &report, &params, lean);
            let took = planner.resolve(&mut track, sw.id, signal).route;
            assert_eq!(took != Route::Straight, curve);
            frog = sw.frog_s;
            taken += 1;
        }
        let input = CartInput {
            lean,
            ..CartInput::default()
        };
        let before = st.s;
        report = step(&mut st, &input, &params, &track, DT);
        assert_ne!(st.mode, Mode::Derailed, "off at {:.0} m", st.s);
        assert!(!report.off_track);
        roll = roll.max(st.phi.abs().to_degrees());
        (slow, fast) = (slow.min(st.v), fast.max(st.v));
        let here = track.segment_at(st.s).unwrap();
        assert_ne!(here.show, Show::Drawn);
        if let Some(c) = here.crossed.filter(|c| before < c.s && st.s >= c.s) {
            // The other line is there, in this one's plane and at the angle they say.
            let own = here.eval(c.s);
            let other = track
                .segments()
                .filter(|g| g.show == Show::Drawn)
                .filter_map(|g| g.crossed.map(|x| (x, g.eval(x.s))))
                .min_by(|a, b| {
                    let d = |f: &minecart_gen::track::Frame| f.pos.distance(own.pos);
                    d(&a.1).total_cmp(&d(&b.1))
                });
            let (x, f) = other.expect("the other line");
            assert!(c.main && !x.main && c.angle == -x.angle && c.other_s == x.s);
            assert!(c.ties != x.ties);
            assert!(f.pos.distance(own.pos) < 1e-6);
            let way = own.tangent * c.angle.cos() + own.right * c.angle.sin();
            assert!(f.tangent.distance(way) < 1e-6);
            assert!((f.up - own.up).length() < 1e-6);
            assert!(
                (f.tangent.y - own.tangent.y).abs() < 1e-4,
                "both fall alike"
            );
            over += 1;
        }
    }
    assert_eq!(taken, CURVED.len());
    (roll, slow, fast, over)
}

#[test]
fn the_crossings_are_ridden_both_ways() {
    assert!(yard::use_lap("crossings"));
    println!("the lap is {:.0} m", yard::lap().len);
    for mode in [RollMode::Kinematic, RollMode::Physical] {
        for curve in [false, true] {
            let (roll, slow, fast, over) = ride(mode, curve);
            println!(
                "{} {}: roll {roll:.0}, {slow:.1} to {fast:.1} m/s, over {over} crossings",
                mode.name(),
                if curve { "by the curves" } else { "straight" }
            );
            let all = PLAIN.len() + CURVED.len();
            assert_eq!(over, if curve { PLAIN.len() } else { all });
            assert!(slow > 12.0);
        }
    }
}
