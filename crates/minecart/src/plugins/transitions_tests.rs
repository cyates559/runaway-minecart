//! What the game draws on the lap of supports that hand over: every timber of a chain, no
//! tunnel set right beside a bridge's own end frame, and a steep tunnel's sets square to the
//! track or plumb.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use glam::DVec3;
use minecart_gen::chain::{sets_beside, Chain};
use minecart_gen::density::{BedJoints, DensityField, DensityParams};
use minecart_gen::halls::Opens;
use minecart_gen::track::{PlanParams, Planner, Track};
use minecart_gen::yard::{self, Hold};

use super::ballast::{build_bed_timber, BENT_LINK};
use super::frames::{build_frames, frame_at_any, FRAME_SPACING};
use super::timber::{corners, is_drawn};
use super::track::{level_basis, Siblings};
use super::world::WorldOffset;

/// Set in the process that has the lap.
const IN_IT: &str = "MINECART_TRANSITIONS_TEST";

/// (A process has one lap, and the other tests here have the yard's own, so this one runs again
/// in a process by itself.)
#[test]
fn the_game_draws_the_lap_of_transitions() {
    if std::env::var(IN_IT).is_ok() {
        return the_lap();
    }
    let run = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "plugins::transitions_tests::the_game_draws_the_lap_of_transitions",
            "--nocapture",
        ])
        .env(IN_IT, "1")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&run.stdout);
    println!("{said}");
    assert!(
        run.status.success() && said.contains("timbers drawn"),
        "{said}{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

fn the_lap() {
    assert!(yard::use_lap("transitions"));
    let lap = yard::lap();
    let mut track = Track::new();
    let mut planner = Planner::new(1, PlanParams::lap());
    planner.plan_to(&mut track, yard::LAP_START + lap.len + 60.0);
    let space = *planner.space();
    let field = DensityField::new_with_space(&track, 1, DensityParams::default(), space.params);
    let opens = Opens::plain(&space);
    let offset = WorldOffset(DVec3::ZERO);
    let floor = field.params.floor;
    let (mut drawn, mut mouths, mut steep) = (0, 0, 0);
    for st in &lap.stations {
        let (a, b) = (yard::LAP_START + st.s0, yard::LAP_START + st.s1);
        let mid = (a + b) * 0.5;
        let seg = track.segment_at(mid).unwrap();
        let sets = |lo: f64, hi: f64| {
            let seg = track.segment_at((lo + hi) * 0.5).unwrap();
            let sibs = Siblings::around(&track, seg, lo, hi);
            let m = build_frames(
                seg,
                lo,
                hi,
                sibs.as_ref(),
                Some(&field),
                &opens,
                floor,
                &offset,
            );
            match m.attribute(Mesh::ATTRIBUTE_POSITION) {
                // (Nothing drawn is one triangle without a size.)
                Some(VertexAttributeValues::Float32x3(p)) if p.len() > 3 => p
                    .iter()
                    .map(|p| DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64))
                    .collect(),
                _ => Vec::new(),
            }
        };
        match st.hold {
            Hold::Chain(parts, look) => {
                let sibs = Siblings::around(&track, seg, a, b);
                let sibs = sibs.as_ref();
                let on = |q: f64| {
                    let c = q.clamp(seg.s_start(), seg.s_end());
                    let mut f = seg.eval(c);
                    f.pos += f.tangent * (q - c);
                    f
                };
                let chain = Chain {
                    parts: parts.iter().map(|p| p.moved(a)).collect(),
                    eval: &on,
                    rock: &field,
                    key: seg.id.0,
                    look,
                    tracks: sibs.map_or((0.0, 0.0), |x| {
                        x.stands_under(seg, mid, BENT_LINK)
                            .expect("the middle track")
                    }),
                    sets: sets_beside(a, b, &|s| frame_at_any(seg, s, sibs, &opens)),
                };
                // (The frame at a piece's very end may be the next piece's to draw.)
                let meshes: Vec<_> = [a + 1e-6, mid, b + 1e-6]
                    .into_iter()
                    .filter_map(|s| track.segment_at(s))
                    .map(|g| {
                        corners(&build_bed_timber(
                            g,
                            (a - 1.0).max(g.s_start()),
                            (b + 1.0).min(g.s_end()),
                            Siblings::around(&track, g, a, b).as_ref(),
                            &Default::default(),
                            Some(&field),
                            &opens,
                            floor,
                            BedJoints::of(&track, g),
                            &offset,
                        ))
                    })
                    .collect();
                for beam in chain.all().beams {
                    let shown = meshes.iter().any(|m| is_drawn(m, &offset, &beam));
                    assert!(shown, "{}: {beam:?}", st.name);
                    drawn += 1;
                }
                // A tunnel's set nearer than half their spacing to the bridge's end frame.
                if st.name.contains("timbered tunnel to braced bridge") {
                    let half = FRAME_SPACING * 0.5 - 0.01;
                    for (lo, hi) in [(a - half, a), (b, b + half)] {
                        assert!(sets(lo, hi).is_empty(), "{}: two frames", st.name);
                        mouths += 1;
                    }
                    assert!(!sets(b, b + 2.0 * FRAME_SPACING).is_empty(), "{}", st.name);
                }
            }
            Hold::Set => {
                // One set: how far its timber reaches along the level.
                let s = (mid / FRAME_SPACING).round() * FRAME_SPACING;
                let along = {
                    let t = seg.eval(s).tangent;
                    let (right, _) = level_basis(t);
                    DVec3::Y.cross(right).normalize()
                };
                // (Without the girts to the next: the posts' feet and the cap above them.)
                let f = seg.eval(s);
                let all = sets(s - 0.01, s + 0.01);
                assert!(!all.is_empty(), "{}", st.name);
                let low = all.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                let foot = all.iter().filter(|p| p.y < low + 0.05);
                let off = foot
                    .map(|p| (*p - f.pos).dot(along).abs())
                    .fold(0.0, f64::max);
                println!(
                    "{}: the feet are {off:.2} m along from the rails' point",
                    st.name
                );
                assert_eq!(off < 0.25, yard::sets_plumb_at(s), "{}: {off:.2}", st.name);
                steep += 1;
            }
            _ => {}
        }
    }
    assert!(
        mouths == 2 && steep == 2,
        "{mouths} mouths, {steep} steep tunnels"
    );
    println!("{drawn} timbers drawn");
}
