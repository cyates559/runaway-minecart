//! The three lanes' lap, in a process of its own: the yard's lap is built once in a process.

use minecart_gen::density::{segment_timbered, DensityField, DensityParams};
use minecart_gen::supports::SET_CAP_Y;
use minecart_gen::track::{HazardKind, PlanParams, Planner, Show, Track};
use minecart_gen::yard;

/// Round every track there is air for the cart, the wide timber sets stand in air with rock
/// over them and ground under their posts, and each buffer stop is there to be seen and, on
/// the cart's own way, to be hit at the same place.
#[test]
fn the_lanes_have_room_for_the_cart_and_the_wide_sets() {
    assert!(yard::use_lap("lanes"));
    let lap = yard::lap();
    let mut track = Track::new();
    let params = PlanParams::lap();
    let mut planner = Planner::new(1, params);
    planner.maintain(&mut track, 1.0);
    planner.extend_ahead(&mut track, yard::LAP_START + lap.marks[0].s1 + 60.0);
    let field = DensityField::new_with_space(&track, 1, DensityParams::default(), params.space);
    for seg in track.drawn_segments() {
        assert!(
            !segment_timbered(seg),
            "no gravel bed under the track at {:.0} m",
            seg.s_start()
        );
        for smp in seg.samples.iter().step_by(4) {
            let f = smp.frame;
            for (up, side) in [(0.5, 0.0), (2.2, 0.0), (1.2, 0.8), (1.2, -0.8)] {
                let p = f.pos + f.up * up + f.right * side;
                assert!(field.density(p) < 0.0, "rock on a track at {:.0} m", smp.s);
            }
        }
    }
    let main = track.segments().find(|g| g.sets.is_some()).unwrap();
    let sets = main.sets.unwrap();
    let base = yard::LAP_START + lap.marks[0].s0;
    assert!((sets.s0 - base - 60.0).abs() < 1e-6);
    let (mut buried, mut looked, mut s) = (0, 0, sets.s0 + 4.0);
    while s < sets.s1 {
        let f = main.eval(s);
        assert!(params.space.enabled && planner.space().timbered_at(s).is_some());
        for x in [sets.x0 - 1.9, sets.x1 + 1.9] {
            let at = |up: f64| f.pos + f.right * x + f.up * up;
            assert!(
                field.density(at(1.0)) < 0.0,
                "a post in the rock at {s:.0} m"
            );
            assert!(field.density(at(-1.8)) > 0.0, "no ground at {s:.0} m");
        }
        // The upper beam from end to end, and the roof over the middle.
        for i in 0..=20 {
            let x = sets.x0 - 2.05 + (sets.x1 - sets.x0 + 4.1) * i as f64 / 20.0;
            looked += 1;
            buried +=
                usize::from(field.density(f.pos + f.right * x + f.up * (SET_CAP_Y + 0.42)) >= 0.0);
        }
        assert!(field.density(f.pos + f.up * (SET_CAP_Y + 2.2)) > 0.0);
        s += 4.0;
    }
    println!("{buried} of {looked} places on the upper beams are in the rock");
    assert!(buried * 20 < looked, "{buried} of {looked}");
    // The stops: drawn once each, and met where they are drawn.
    let blocks = |show: Show| {
        let mut at: Vec<(i64, i64)> = track
            .segments()
            .filter(|g| g.show == show)
            .flat_map(|g| g.hazards.iter().map(move |h| (g, h)))
            .filter(|(_, h)| matches!(h.kind, HazardKind::Block { .. }))
            .map(|(g, h)| {
                let x = (g.eval(h.s0).pos - main.eval(h.s0).pos).dot(main.eval(h.s0).right);
                ((h.s0 * 100.0).round() as i64, (x * 100.0).round() as i64)
            })
            .collect();
        at.sort_unstable();
        at
    };
    let drawn = blocks(Show::Drawn);
    assert_eq!(drawn.len(), lap.sheets[0].1.stops.len());
    let met = blocks(Show::Ridden);
    assert!(!met.is_empty() && met.iter().all(|m| drawn.contains(m)));
}
