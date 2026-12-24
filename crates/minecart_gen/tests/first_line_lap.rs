//! The first line of the new mine as a lap of the test yard (round `mine-1`), in a process of
//! its own: the yard's lap is built once in a process.

use minecart_gen::density::{DensityField, DensityParams};
use minecart_gen::track::{PlanParams, Planner, Track};
use minecart_gen::{first_line, yard};

/// The planner lays the line, a run begins at the line's speed, the rock is open round every
/// metre of it for the cart, and it keeps clear of itself from lap to lap.
#[test]
fn the_first_line_is_laid_in_rock() {
    assert!(yard::use_lap("mine1"));
    let lap = yard::lap();
    let params = PlanParams::lap();
    assert_eq!(params.v_start, first_line::SPEED);
    let mut planner = Planner::new(1, params);
    let mut track = Track::new();
    let end = yard::LAP_START + lap.len * 2.3;
    planner.plan_to(&mut track, end);
    let field = DensityField::new_with_space(&track, 1, DensityParams::default(), params.space);
    let pts: Vec<_> = (0..(end as usize - 2))
        .map(|s| track.eval(s as f64 + 1.0).unwrap())
        .collect();
    let mut blocked = Vec::new();
    for (s, f) in pts.iter().enumerate() {
        // The cart's box: up its own (banked) up, and out to both sides at shoulder height.
        for (up, side) in [(0.5, 0.0), (1.5, 0.0), (2.2, 0.0), (1.2, 0.8), (1.2, -0.8)] {
            if field.density(f.pos + f.up * up + f.right * side) >= 0.0 {
                blocked.push((s, up, side));
            }
        }
    }
    println!("rock in the cart's way at (m along, m over the rails, m aside): {blocked:?}");
    assert!(blocked.is_empty());
    let mut nearest = f64::INFINITY;
    for a in (0..pts.len()).step_by(3) {
        for b in ((a + 60)..pts.len()).step_by(3) {
            nearest = nearest.min((pts[a].pos - pts[b].pos).length());
        }
    }
    let mut last = String::new();
    for s in 0..end as usize {
        let words = yard::caption(s as f64).unwrap_or_default();
        if words != last {
            println!("{s} m: {words}");
            last = words;
        }
    }
    println!("lap {:.0} m, nearest {nearest:.1} m", lap.len);
    assert!(nearest > 8.0);
}
