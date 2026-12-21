//! The test yard's third curves lap (round W2), in a process of its own: the yard's lap is
//! built once in a process, so this must not share one with the yard's other tests.

use minecart_gen::density::{DensityField, DensityParams};
use minecart_gen::track::{PlanParams, Planner, Track};
use minecart_gen::yard;

/// The planner lays the third curves lap, the rock opens round every metre of it (rolled
/// up to 28 degrees the wrong way), its captions name every curve, and it keeps clear of
/// itself.
#[test]
fn the_third_curves_lap_is_laid_in_rock() {
    yard::use_curves(3);
    let lap = yard::lap();
    assert!(lap.stations.is_empty());
    let params = PlanParams::curves();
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
    let mut captions: Vec<String> = Vec::new();
    for s in 0..(yard::LAP_START + lap.len) as usize {
        if let Some(c) = yard::curve_caption(s as f64) {
            if captions.last() != Some(&c) {
                println!("{s} m: {c}");
                captions.push(c);
            }
        }
    }
    assert_eq!(captions.len(), 2 * yard::CURVES_LAP3.len() + 1);
    println!("rock in the cart's way at (m along, m over the rails, m aside): {blocked:?}");
    assert!(blocked.is_empty());
    let mut nearest = f64::INFINITY;
    for a in (0..pts.len()).step_by(3) {
        for b in ((a + 60)..pts.len()).step_by(3) {
            nearest = nearest.min((pts[a].pos - pts[b].pos).length());
        }
    }
    println!(
        "the lap is {:.0} m, falls {:.0} m; its track comes within {nearest:.1} m of itself",
        lap.len,
        pts[yard::LAP_START as usize].pos.y - pts[(yard::LAP_START + lap.len) as usize].pos.y
    );
    assert!(
        nearest > 8.0,
        "the track comes within {nearest:.1} m of itself"
    );
}
