//! The plunges lap, in a process of its own: the yard's lap is built once in a process.

use minecart_gen::density::{DensityField, DensityParams};
use minecart_gen::track::{PlanParams, Planner, Track};
use minecart_gen::yard;

/// The planner lays the lap, the rock opens round every metre of it, up to 60 degrees steep,
/// its captions name every plunge, and it keeps clear of itself.
#[test]
fn the_plunges_lap_is_laid_in_rock() {
    assert!(yard::use_lap("plunges"));
    let lap = yard::lap();
    let params = PlanParams::lap();
    let mut track = Track::new();
    let end = yard::LAP_START + lap.len + 20.0;
    Planner::new(1, params).plan_to(&mut track, end);
    let field = DensityField::new_with_space(&track, 1, DensityParams::default(), params.space);
    let mut blocked = Vec::new();
    let mut captions: Vec<String> = Vec::new();
    for s in 1..end as usize - 2 {
        let f = track.eval(s as f64).unwrap();
        // The cart's box: up its own up, and out to both sides at shoulder height.
        for (up, side) in [(0.5, 0.0), (1.5, 0.0), (2.2, 0.0), (1.2, 0.8), (1.2, -0.8)] {
            if field.density(f.pos + f.up * up + f.right * side) >= 0.0 {
                blocked.push((s, up, side));
            }
        }
        if let Some(c) = yard::caption(s as f64) {
            if captions.last() != Some(&c) {
                println!("{s} m: {c}");
                captions.push(c);
            }
        }
    }
    assert!(blocked.is_empty(), "rock in the cart's way: {blocked:?}");
    // Each plunge as the next and as itself, the end of the lap, the next lap's first.
    assert_eq!(captions.len(), 2 * yard::plunges::PLUNGES.len() + 2);
    let pts: Vec<_> = (0..end as usize - 2)
        .step_by(3)
        .map(|s| track.eval(s as f64 + 1.0).unwrap().pos)
        .collect();
    assert!(pts.windows(2).all(|w| w[1].y < w[0].y), "the lap climbs");
    for (i, a) in pts.iter().enumerate() {
        for b in pts.iter().skip(i + 30) {
            assert!(a.distance(*b) > 12.0, "the track comes near itself");
        }
    }
}
