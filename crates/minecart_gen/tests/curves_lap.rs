//! The test yard's first curves lap (round W2), in a process of its own: the yard's lap is built
//! once in a process, so this must not share one with the yard's other tests.

use minecart_gen::density::{DensityField, DensityParams};
use minecart_gen::track::{PlanParams, Planner, Track};
use minecart_gen::yard;

/// The planner lays the curves lap, the rock opens round every metre of it, the yard's
/// questions answer without a station to name, and the full turns clear their own track.
#[test]
fn the_curves_lap_is_laid_in_rock() {
    yard::use_curves(1);
    let lap = yard::lap();
    assert!(lap.stations.is_empty());
    let params = PlanParams::curves();
    let mut planner = Planner::new(1, params);
    let mut track = Track::new();
    let end = yard::LAP_START + lap.len * 2.6;
    planner.plan_to(&mut track, end);
    let field = DensityField::new_with_space(&track, 1, DensityParams::default(), params.space);
    assert!(yard::stations_between(0.0, end).is_empty());
    assert!(yard::open_spans(0.0, end).is_empty());
    assert!(yard::station_at(yard::LAP_START + 100.0).is_none());
    for seg in track.segments() {
        yard::plugs(seg);
    }
    let pts: Vec<_> = (0..(end as usize - 2))
        .map(|s| track.eval(s as f64 + 1.0).unwrap())
        .collect();
    let mut blocked = Vec::new();
    for (s, f) in pts.iter().enumerate() {
        for up in [0.5, 1.5, 2.5] {
            if field.density(f.pos + f.up * up) >= 0.0 {
                blocked.push((s, up));
            }
        }
        yard::stretch_at(s as f64);
    }
    println!("rock in the cart's way at (m along, m over the rails): {blocked:?}");
    assert!(blocked.is_empty());
    // A track's own turns pass over one another with room for a tunnel each.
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
