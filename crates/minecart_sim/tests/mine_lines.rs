//! Lines of the new mine that have a jump, a big hump or small drops and humps, ridden with the
//! cart's own step: nobody leans, nobody brakes.

use minecart_gen::mine::{grade_at, Highlight, Places, Settings};
use minecart_gen::track::{RepeatingSource, SpeedModel, Track};
use minecart_sim::{step, CartInput, CartState, Mode, RollMode, SimParams};

const DT: f64 = 1.0 / 120.0;

fn usual(depth: f64) -> f64 {
    let m = SpeedModel::default();
    let g = grade_at(depth).to_radians();
    ((m.gravity * g.sin() - m.c_rr * m.gravity * g.cos()) / m.c_drag).sqrt()
}

/// The cart flies over every gap and off every big hump and lands on the rails; over a small
/// drop or hump its wheels stay on; and gaps are longer further down. Met a tenth slower than
/// usual, at the usual speed and a tenth faster: at a small one the usual speed of a cart at that
/// spot, which has slower and faster stretches before it (2026-12-27; it was that of the line's
/// beginning).
#[test]
fn the_hops_of_the_mine_are_ridden() {
    let set = Settings {
        tries: 4000,
        keep: 8,
        rounds: 2,
        ..Settings::default()
    };
    let ids: Vec<_> = [2, 3, 14, 15]
        .into_iter()
        .flat_map(|k| (0..2).flat_map(move |i| (0..2).map(move |j| (i, j, k))))
        .collect();
    let mut dug = Vec::new();
    std::thread::scope(|scope| {
        let work: Vec<_> = ids
            .chunks(4)
            .map(|ids| {
                scope.spawn(move || {
                    // (Mines that have jumps there.)
                    let places = Places::new(if ids[0].2 > 9 { 3 } else { 13 });
                    ids.iter()
                        .map(|&id| places.dig(id, &set))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for w in work {
            dug.extend(w.join().unwrap());
        }
    });
    let (mut flown, mut small, mut gaps) = (0, 0, [Vec::new(), Vec::new()]);
    for (d, l) in dug.iter().flat_map(|d| d.lines.iter().map(move |l| (d, l))) {
        let flies = l
            .highlight
            .filter(|h| matches!(h.0, Highlight::Jump | Highlight::Hump));
        for p in &l.pieces {
            if let Some((a, b)) = p.gap_span() {
                gaps[usize::from(d.id.2 > 9)].push(b - a);
            }
        }
        if flies.is_none() && l.small.is_empty() {
            continue;
        }
        let mut track = Track::new();
        RepeatingSource::new(l.pieces.clone(), l.start).extend_to(&mut track, l.len + 5.0);
        let ends = [&l.way[0], &l.way[l.way.len() - 1]].map(|w| usual(-w.at.y));
        // Each from right before it to just past it: the bends between want a rider who leans.
        let hops = flies.map(|(_, a, b)| (a, b, true)).into_iter();
        for (a, b, fly) in hops.chain(l.small.iter().map(|&(_, a, b)| (a, b, false))) {
            for roll_mode in [RollMode::Kinematic, RollMode::Physical] {
                for share in [0.9, 1.0, 1.1] {
                    let p = SimParams {
                        roll_mode,
                        ..SimParams::default()
                    };
                    let there = l.way.iter().rfind(|w| w.s <= a).unwrap_or(&l.way[0]);
                    let v = if fly {
                        usual(-l.start.pos.y)
                    } else {
                        0.5 * (ends[0] + ends[1]) * there.fast
                    };
                    let mut st = CartState::at_speed(a - 1.0, share * v);
                    let mut air = 0.0;
                    while st.s < b {
                        let rep = step(&mut st, &CartInput::default(), &p, &track, DT);
                        let at = format!("{:?} at {:.0} m, {share}, {:?}", d.id, st.s, (a, b));
                        assert!(st.mode != Mode::Derailed, "{at}: {:?}", st.derail_cause);
                        assert!(!rep.off_track);
                        air += if st.mode == Mode::Airborne { DT } else { 0.0 };
                    }
                    assert!(st.mode == Mode::OnRail);
                    let right = if fly {
                        air > 0.3 || share < 1.0
                    } else {
                        air == 0.0
                    };
                    assert!(
                        right,
                        "{:?}, {share}, {:?}: {air:.2} s in the air",
                        d.id,
                        (a, b)
                    );
                }
            }
        }
        flown += usize::from(flies.is_some());
        small += l.small.len();
    }
    println!("{flown} lines with a jump or a big hump, {small} small ones; gaps {gaps:.1?}");
    assert!(flown > 5 && small > 40);
    let most = |v: &[f64]| v.iter().copied().fold(0.0, f64::max);
    let least = |v: &[f64]| v.iter().copied().fold(f64::INFINITY, f64::min);
    assert!(gaps.iter().all(|g| !g.is_empty()));
    assert!(least(&gaps[1]) > 1.3 * most(&gaps[0]));
}
