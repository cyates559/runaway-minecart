//! The bare lanes lap, in a process of its own: the yard's lap is built once in a process.

use minecart_gen::density::{DensityField, DensityParams};
use minecart_gen::track::{Ahead, PlanParams, Planner, Route, Show, Track};
use minecart_gen::yard;

/// Ride along the plan in steps of a metre, choosing by `lean` at every switch; returns the
/// track as it is at the end, and where the rider was at every metre.
fn ride(lean: f64, end: f64) -> (Track, Planner, Vec<glam::DVec3>) {
    let mut track = Track::new();
    let mut planner = Planner::new(1, PlanParams::lap());
    let mut at = Vec::new();
    for s in 1..end as usize {
        let s = s as f64;
        planner.maintain(&mut track, s);
        while let Some(sw) = track.next_switch().copied().filter(|sw| sw.frog_s <= s) {
            let sheet: Vec<_> = track.drawn_segments().map(|g| g.id).collect();
            let res = planner.resolve(&mut track, sw.id, lean);
            assert!(res.cut.truncated.is_empty());
            // Not one drawn track is touched by a choice.
            assert!(sheet.iter().all(|id| track.segment_by_id(*id).is_some()));
        }
        assert!(planner.open_leaves() <= 4, "{}", planner.open_leaves());
        // There is one track under the cart, and track to look at ahead.
        let seg = track
            .segment_at(s)
            .unwrap_or_else(|| panic!("no track at {s} m"));
        assert_ne!(seg.show, Show::Drawn);
        assert!(!matches!(track.ahead_of(s), Ahead::End), "the end at {s} m");
        for ahead in 0..150 {
            assert!(
                track.eval(s + ahead as f64).is_some(),
                "{ahead} m after {s}"
            );
        }
        at.push(track.eval(s).unwrap().pos);
    }
    (track, planner, at)
}

#[test]
fn both_ways_over_the_bare_lanes_are_one_lap() {
    assert!(yard::use_lap("lanes-bare"));
    let lap = yard::lap();
    let end = yard::LAP_START + lap.len + 100.0;
    let (track, planner, stay) = ride(0.0, end);
    let (_, _, right) = ride(1.0, end);
    let (_, _, left) = ride(-1.0, end);
    assert_eq!(planner.stats.choices, 2);
    // Leaning to the second track rides 3 m beside the one who stays, and comes back.
    for (rode, mark) in [(&right, &lap.marks[0]), (&left, &lap.marks[1])] {
        let off: Vec<f64> = stay.iter().zip(rode).map(|(a, b)| a.distance(*b)).collect();
        let most = off.iter().copied().fold(0.0, f64::max);
        assert!((most - 3.0).abs() < 1e-6, "{most} m to the side");
        for (i, d) in off.iter().enumerate() {
            let x = (i + 1) as f64 - yard::LAP_START;
            assert!(
                *d < 1e-6 || (x > mark.s0 && x < mark.s1),
                "{d} m off at {x}"
            );
        }
    }
    // The rock is open round every track that is drawn, and round nothing else.
    let params = PlanParams::lap();
    let field = DensityField::new_with_space(&track, 1, DensityParams::default(), params.space);
    let mut sheet_tracks = 0;
    for seg in track.drawn_segments() {
        sheet_tracks += usize::from(seg.show == Show::Drawn);
        for smp in seg.samples.iter().step_by(4) {
            let f = smp.frame;
            for (up, side) in [(0.5, 0.0), (2.2, 0.0), (1.2, 0.8), (1.2, -0.8)] {
                let p = f.pos + f.up * up + f.right * side;
                assert!(field.density(p) < 0.0, "rock on a track at {:.0} m", smp.s);
            }
        }
    }
    assert!(sheet_tracks >= 5);
    // Straight on is the way with no lean.
    let mut planner = Planner::new(1, params);
    let mut track = Track::new();
    planner.maintain(&mut track, 1.0);
    planner.extend_ahead(&mut track, 500.0);
    let sw = track.next_switch().unwrap();
    assert_eq!(sw.default_route, Route::Straight);
}
