//! The new mine's drops, humps and jumps ridden with the cart's own step, in a process of its
//! own (the yard's lap is built once in a process): nobody leans, nobody brakes.

use minecart_gen::density::{DensityField, DensityParams};
use minecart_gen::track::{HazardKind, PlanParams, Planner, Track};
use minecart_gen::yard;
use minecart_sim::{step, CartInput, CartState, DerailCause, Mode, RollMode, SimParams};

const DT: f64 = 1.0 / 120.0;

/// Nobody comes off, the wheels stay on over the small ones, the cart flies off the big hump and
/// over missing rails, the track keeps clear of itself, and the rock is open round it.
#[test]
fn the_hops_are_flown_and_landed() {
    assert!(yard::use_lap("hops"));
    let (lap, params) = (yard::lap(), PlanParams::lap());
    let mut track = Track::new();
    let end = yard::LAP_START + lap.len * 2.2;
    Planner::new(1, params).plan_to(&mut track, end);

    let pts: Vec<_> = (1..end as usize)
        .map(|s| track.eval(s as f64).unwrap())
        .collect();
    let mut nearest = (f64::INFINITY, 0, 0);
    for a in 0..pts.len() {
        for b in (a + 45)..pts.len() {
            let d = (pts[a].pos - pts[b].pos).length();
            if d < nearest.0 {
                nearest = (d, a, b);
            }
        }
    }
    println!(
        "lap {:.0} m; nearest to itself {:.1} m, at {} and {} m",
        lap.len, nearest.0, nearest.1, nearest.2
    );
    let field = DensityField::new_with_space(&track, 1, DensityParams::default(), params.space);
    let blocked = pts
        .iter()
        .enumerate()
        .filter(|(_, f)| {
            [(0.5, 0.0), (1.5, 0.0), (2.2, 0.0), (1.2, 0.8), (1.2, -0.8)]
                .into_iter()
                .any(|(up, side)| field.density(f.pos + f.up * up + f.right * side) >= 0.0)
        })
        .map(|x| x.0)
        .collect::<Vec<_>>();

    let mut off = Vec::new();
    for roll_mode in [RollMode::Kinematic, RollMode::Physical] {
        let p = SimParams {
            roll_mode,
            ..SimParams::default()
        };
        let mut st = CartState::at_speed(2.0, params.v_start);
        let mut seen = vec![
            (
                f64::INFINITY,
                0.0f64,
                0.0f64,
                0.0f64,
                0.0f64,
                0.0f64,
                0.0f64
            );
            lap.marks.len()
        ];
        while st.s < yard::LAP_START + lap.len - 1.0 {
            if st.mode == Mode::Derailed {
                off.push((roll_mode.name(), st.s));
                break;
            }
            let x = st.s - yard::LAP_START;
            let rep = step(&mut st, &CartInput::default(), &p, &track, DT);
            assert!(!rep.off_track && st.v > 5.0, "stuck at {:.0} m", st.s);
            if let Some(i) = lap.marks.iter().position(|m| x >= m.s0 && x < m.s1) {
                let w = &mut seen[i];
                w.0 = w.0.min(st.v);
                w.1 = w.1.max(st.v);
                w.2 = w.2.max(-rep.f_u / p.gravity);
                w.3 += DT;
                w.4 = w.4.max(rep.height);
                w.5 += if st.mode == Mode::Airborne { DT } else { 0.0 };
                w.6 = w.6.max(rep.landed_air.unwrap_or(0.0));
            }
        }
        let air: Vec<bool> = seen.iter().map(|w| w.5 > 0.25).collect();
        assert_eq!(air, [false, false, true, true], "who flies");
        for (m, w) in lap.marks.iter().zip(seen) {
            println!(
                "{}: {}: {:.0} m, {:.1} s, {:.1} to {:.1} m/s, {:.1} g at the most, hop {:.2} m, {:.2} s in the air, lands at {:.1} m/s",
                roll_mode.name(),
                m.words,
                m.s1 - m.s0,
                w.3,
                w.0,
                w.1,
                w.2,
                w.4,
                w.5,
                w.6
            );
        }
    }
    // The rails are left out once a lap, and only a cart that brakes hard falls in.
    let gaps: Vec<(f64, f64)> = track
        .segments()
        .flat_map(|g| g.hazards.iter())
        .filter(|h| h.kind == HazardKind::FullGap && h.s1 < yard::LAP_START + lap.len)
        .map(|h| (h.s0, h.s1))
        .collect();
    assert_eq!(gaps.len(), 1, "gaps {gaps:?}");
    let p = SimParams::default();
    let clears = |v: f64| {
        let mut st = CartState::at_speed(gaps[0].0 - 0.5, v);
        while st.s < gaps[0].1 + 40.0 && st.mode != Mode::Derailed {
            step(&mut st, &CartInput::default(), &p, &track, DT);
        }
        // (Within a hair of enough it meets the end of the far rails instead.)
        let short = [Some(DerailCause::MissedGap), Some(DerailCause::BadLanding)];
        assert!(st.mode != Mode::Derailed || short.contains(&st.derail_cause));
        st.mode != Mode::Derailed
    };
    let slowest = (50..400).map(|v| v as f64 / 10.0).find(|&v| clears(v));
    println!("gap {gaps:?}: the slowest that clears it leaves the lip at {slowest:?} m/s");
    assert!(slowest.is_some_and(|v| (8.0..16.0).contains(&v)));
    println!("off: {off:?}; rock in the way at {blocked:?}");
    assert!(off.is_empty() && blocked.is_empty());
    assert!(nearest.0 > 8.0);
}
