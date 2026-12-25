//! The obstacles' lap (round `obstacles`), in a process of its own: the yard's lap is built
//! once in a process.

use minecart_gen::track::{Closed, HazardKind, PlanParams, Planner, Show, Thing, Track};
use minecart_gen::yard;

/// Everything that lies on the lanes is on the track that is drawn, once each, and where the
/// cart's own way has it, it has it at the same place: what is seen is what is met.
#[test]
fn what_lies_on_the_lanes_is_drawn_once_and_met_where_it_is_drawn() {
    assert!(yard::use_lap("obstacles"));
    let lap = yard::lap();
    let mut track = Track::new();
    let mut planner = Planner::new(1, PlanParams::lap());
    planner.maintain(&mut track, 1.0);
    planner.extend_ahead(&mut track, yard::LAP_START + lap.len + 60.0);
    let main = |s: f64| {
        track
            .segments()
            .filter(|g| s >= g.s_start() && s <= g.s_end())
            .min_by_key(|g| g.sets.is_none())
            .expect("the main track of a stretch")
            .eval(s)
    };
    let found = |show: Show| {
        let mut at: Vec<(&'static str, i64, i64, u8)> = track
            .segments()
            .filter(|g| g.show == show)
            .flat_map(|g| g.hazards.iter().map(move |h| (g, h)))
            .map(|(g, h)| {
                let m = main(h.s0);
                let x = (g.eval(h.s0).pos - m.pos).dot(m.right);
                (
                    h.name(),
                    (h.s0 * 100.0).round() as i64,
                    (x * 100.0).round() as i64,
                    h.look,
                )
            })
            .collect();
        at.sort_unstable();
        at
    };
    let drawn = found(Show::Drawn);
    let count = |name: &str| drawn.iter().filter(|d| d.0.starts_with(name)).count();
    let (mut stops, mut boulders, mut gaps, mut rocks) = (0, 0, 0, 0);
    for (_, sheet) in &lap.sheets {
        for stop in &sheet.stops {
            stops += usize::from(stop.stop_face().is_some());
            boulders += usize::from(matches!(stop.what, Closed::Boulder { .. }));
        }
        for w in &sheet.in_way {
            match w.thing {
                Thing::Gap { .. } => gaps += 1,
                Thing::Rocks { .. } => rocks += 1,
            }
        }
    }
    println!(
        "{stops} buffer stops, {boulders} boulders, {gaps} missing rails, {rocks} falls of rock"
    );
    assert!(boulders >= 12 && gaps >= 9 && rocks >= 10);
    assert_eq!(count("buffer stop"), stops);
    assert_eq!(count("boulder"), boulders);
    assert_eq!(count("gap"), gaps);
    assert_eq!(count("beam"), rocks);
    // Rocks on a rail are low enough for the lifted wheels: none of them is a beam.
    let low = track
        .segments()
        .flat_map(|g| g.hazards.iter())
        .filter(|h| matches!(h.kind, HazardKind::SideObstacle { .. }))
        .all(|h| h.is_fallen_rocks());
    assert!(low);
    let met = found(Show::Ridden);
    assert!(!met.is_empty());
    for m in &met {
        assert!(drawn.contains(m), "met but not drawn: {m:?}");
    }
}
