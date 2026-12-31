//! Halls that several tracks run through, on the obstacles' lap in a process of its own (the
//! yard's lap is built once in a process): each hall is there once, and whoever rides through
//! another track's hall rides in its air.

use std::collections::HashSet;

use minecart_gen::density::{level_basis, DensityField, DensityParams};
use minecart_gen::halls::{HallMap, HallPlace, Opens, SLICE_SPACING};
use minecart_gen::mesh::ChunkCoord;
use minecart_gen::space::{SpaceKind, SpaceLayout, Span};
use minecart_gen::track::{PlanParams, Planner, SegmentId, Track};
use minecart_gen::yard;

fn obstacles() -> (Track, SpaceLayout) {
    assert!(yard::use_lap("obstacles"));
    let (mut planner, mut track) = (Planner::new(1, PlanParams::lap()), Track::new());
    planner.plan_to(&mut track, yard::LAP_START + yard::lap().len + 60.0);
    (track, *planner.space())
}

fn params() -> DensityParams {
    DensityParams::default()
}

fn map(track: &Track, space: &SpaceLayout) -> HallMap {
    let p = params();
    HallMap::from_track(
        track,
        space,
        p.tunnel_radius,
        p.axis_height,
        p.cavern_noise + 0.5,
    )
}

/// One hall per span and branch chain; a hall is placed once, by the first track planned
/// through it; no track that starts inside or beside a hall places a second one over it.
#[test]
fn a_world_hall_is_placed_once_by_its_first_track() {
    let mut seen_inside = 0;
    let (track, space) = obstacles();
    let m = map(&track, &space);
    assert!(!m.halls.is_empty());
    for (a, ha) in m.halls.iter().enumerate() {
        assert!(!ha.slices.is_empty());
        // Slices follow the owner chain without gaps.
        for w in ha.slices.windows(2) {
            assert!((w[1].s - w[0].s - SLICE_SPACING).abs() < 1e-6, "hall {a}");
        }
        // Two halls of one span never overlap: their rails are more than a hall
        // width apart.
        for hb in m
            .halls
            .iter()
            .skip(a + 1)
            .filter(|h| h.span.index == ha.span.index)
        {
            let d = ha
                .slices
                .iter()
                .flat_map(|x| hb.slices.iter().map(move |y| x.pos.distance(y.pos)))
                .fold(f64::INFINITY, f64::min);
            assert!(
                d > ha.slices[0].half_width,
                "halls of span {} {d:.1} m apart",
                ha.span.index
            );
        }
    }
    for seg in track.segments() {
        let mut s = seg.s_start();
        while s <= seg.s_end() {
            let f = seg.eval(s);
            if let HallPlace::Inside { .. } = m.place(seg.id, s, f.pos, 0.0) {
                seen_inside += 1;
            }
            s += 4.0;
        }
    }
    assert!(seen_inside > 0, "no track ran through another's hall");
}

/// The map depends only on the plan order: built segment by segment, it equals the map of
/// the whole track (the streaming game and a static field agree).
#[test]
fn the_hall_map_is_the_same_streamed_or_whole() {
    let (track, space) = obstacles();
    let whole = map(&track, &space);
    let p = params();
    let mut streamed = HallMap::new(p.tunnel_radius, p.axis_height, p.cavern_noise + 0.5);
    for seg in track.segments() {
        streamed.observe_segment(seg, &space);
        streamed.observe_segment(seg, &space);
    }
    assert_eq!(whole.halls.len(), streamed.halls.len());
    for (a, b) in whole.halls.iter().zip(&streamed.halls) {
        assert_eq!(a.owners, b.owners);
        assert_eq!(a.slices, b.slices);
    }
}

/// A track inside another's hall makes no pills there, and its rails are in air with the
/// tub's headroom: the owner's hall carves the space.
#[test]
fn a_track_inside_a_world_hall_rides_in_its_air() {
    let mut checked = 0;
    let (track, space) = obstacles();
    let field = DensityField::new_with_space(&track, 1, params(), space.params);
    let m = &field.carve.halls;
    for seg in track.segments() {
        let pills = field.carve.segment_pills(seg.id).unwrap_or(&[]);
        let mut s = seg.s_start();
        while s <= seg.s_end() {
            let f = seg.eval(s);
            if let HallPlace::Inside { hall, .. } = m.place(seg.id, s, f.pos, 0.0) {
                // Plan order decides: a piece planned before the hall's first owner
                // (the parent whose last sample is the hall's first slice) keeps the
                // pills it made.
                let order = |id: SegmentId| track.segments().position(|x| x.id == id);
                if order(seg.id) < order(m.halls[hall].owners[0]) {
                    s += 2.0;
                    continue;
                }
                assert!(
                    !pills.iter().any(|p| (p.s - s).abs() < 0.01),
                    "a pill at s {s:.1} inside a hall"
                );
                let (right, up) = level_basis(f.tangent);
                for (x, y) in [(0.0, 0.3), (0.9, 0.3), (-0.9, 0.3), (0.0, 1.6)] {
                    let q = f.pos + right * x + up * y;
                    let d = field.density(q);
                    assert!(d < 0.0, "s {s:.1}: rock {d:.2} at ({x}, {y})");
                }
                checked += 1;
            }
            s += 2.0;
        }
    }
    assert!(checked > 20, "{checked} points inside halls");
}

/// The dressing asks for a segment's cavern stretches chunk by chunk and ring by ring: the
/// stretch a track runs inside another track's hall must be the same whatever window asks
/// (the trestle's bents and the lamps on them are placed from its ends), and the open kind
/// in it is a cavern (no wall lamp hangs in a hall).
#[test]
fn the_runs_inside_a_hall_do_not_depend_on_the_window_asked() {
    let mut runs = 0;
    let (track, space) = obstacles();
    let m = map(&track, &space);
    let opens = Opens::new(&space, Some(&m));
    for seg in track.segments() {
        let whole = opens.caverns(seg, seg.s_start(), seg.s_end());
        let owned = |sp: &Span| {
            m.halls
                .iter()
                .any(|h| h.owners.contains(&seg.id) && h.span == *sp)
        };
        for run in whole.iter().filter(|sp| !owned(sp)) {
            runs += 1;
            let mid = (run.s0 + run.s1) * 0.5;
            assert_eq!(
                opens.open_kind(seg, mid),
                Some(SpaceKind::Cavern),
                "s {mid:.1} inside a hall is not open"
            );
            // Chunk-sized windows and the bed's ring windows over the run.
            for (len, step) in [(30.0, 30.0), (5.0, 3.7)] {
                let mut a = seg.s_start();
                while a < seg.s_end() {
                    let b = a + len;
                    if b > run.s0 && a < run.s1 {
                        let got = opens.caverns(seg, a, b);
                        assert!(
                            got.contains(run),
                            "window {a:.1}-{b:.1} of the run {:.1}-{:.1} gave {got:?}",
                            run.s0,
                            run.s1
                        );
                    }
                    a += step;
                }
            }
        }
    }
    assert!(runs > 0, "no run inside a hall");
}

/// Every drawn piece, beside other tracks' halls too, asks for the rock chunks around its own
/// rails: the floor under the rails, the walls of a tunnel
/// and the air over the rails. And the cart's envelope over them is air.
#[test]
fn every_track_of_the_halls_asks_for_the_rock_round_it() {
    let (track, space) = obstacles();
    let params = params();
    let field = DensityField::new_with_space(&track, 1, params, space.params);
    let mut probed = 0;
    for seg in track.drawn_segments() {
        let asked: HashSet<_> = (field.chunks_of_segment(seg.id).into_iter())
            .map(|(c, _, _)| c)
            .collect();
        for smp in seg.samples.iter().step_by(2) {
            let f = &smp.frame;
            let (right, up) = level_basis(f.tangent);
            let place = field.carve.halls.place(seg.id, smp.s, f.pos, 0.0);
            probed += 1;
            for (x, y) in [(0.0, -1.5), (-3.0, 1.0), (3.0, 1.0), (0.0, 3.0)] {
                let g = field.to_grid(f.pos + right * x + up * y);
                let c = ChunkCoord::of_point(g, params.cell_size);
                let at = format!("({x}, {y}) from the rails at s = {:.1}", smp.s);
                assert!(asked.contains(&c), "{} {at} ({place:?})", seg.piece.name());
            }
            for (x, y) in [
                (-1.0, -0.2),
                (1.0, -0.2),
                (-1.0, 1.2),
                (1.0, 1.2),
                (0.0, 1.2),
            ] {
                let d = field.density(f.pos + right * x + up * y);
                assert!(d < 0.0, "rock ({d:.2}) at ({x}, {y}), s = {:.1}", smp.s);
            }
        }
    }
    assert!(probed > 1000, "{probed}");
}
