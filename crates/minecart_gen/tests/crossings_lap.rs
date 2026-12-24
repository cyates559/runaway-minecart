//! The level crossings' lap, in a process of its own: the yard's lap is built once in a process.

use minecart_gen::density::{segment_timbered, DensityField, DensityParams};
use minecart_gen::track::{PlanParams, Planner, Show, Track};
use minecart_gen::yard::{
    self,
    crossings::{CURVED, PLAIN},
};

/// On both lines and on the curve there is air for the cart and a gravel bed, before the choice
/// and after it whichever way was taken; the other line ends in rock.
#[test]
fn the_crossings_have_room_on_every_line() {
    assert!(yard::use_lap("crossings"));
    let lap = yard::lap();
    let params = PlanParams::lap();
    let mut rides = vec![(PLAIN.len() - 1, 0.0)];
    for (i, angle) in CURVED.iter().enumerate() {
        rides.extend([(PLAIN.len() + i, 0.0), (PLAIN.len() + i, angle.signum())]);
    }
    for (mark, lean) in rides {
        let mut track = Track::new();
        let mut planner = Planner::new(1, params);
        planner.maintain(&mut track, 1.0);
        let to = yard::LAP_START + lap.marks[mark].s1 + 40.0;
        // Straight on at the switches before this one, then as asked.
        while let Some(sw) = track.next_switch().copied().filter(|s| s.frog_s < to) {
            if mark < PLAIN.len() {
                break;
            }
            let last = sw.frog_s > yard::LAP_START + lap.marks[mark - 1].s1;
            check(&track, params);
            planner.resolve(&mut track, sw.id, if last { lean } else { 0.0 });
            if last {
                break;
            }
            planner.extend_ahead(&mut track, to);
        }
        check(&track, params);
    }
}

fn check(track: &Track, params: PlanParams) {
    let field = DensityField::new_with_space(track, 1, DensityParams::default(), params.space);
    let mut others = 0;
    for seg in track.drawn_segments() {
        assert!(!segment_timbered(seg), "timber at {:.0} m", seg.s_start());
        for smp in seg.samples.iter().step_by(4) {
            // The last metres of a way that was cut off are its wall.
            if seg.stub && seg.ends_dead() && smp.s > seg.s_end() - 6.0 {
                continue;
            }
            let f = smp.frame;
            for (up, side) in [(0.5, 0.0), (2.2, 0.0), (1.2, 0.8), (1.2, -0.8)] {
                let p = f.pos + f.up * up + f.right * side;
                assert!(field.density(p) < 0.0, "rock on a track at {:.0} m", smp.s);
            }
        }
        if seg.show == Show::Drawn {
            others += 1;
            let f = seg.eval(seg.s_start());
            // (Any tunnel runs on some 12 m past its last sample before it closes.)
            assert!(field.density(f.pos + f.up * 1.2 - f.tangent * 16.0) > 0.0);
        }
    }
    assert!(others > 0);
}
