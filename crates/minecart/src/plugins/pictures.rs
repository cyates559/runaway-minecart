//! Pictures of a yard lap as the game draws it, without a window: the track's own meshes (rails,
//! ties, bed, timber, sets) and the rock, seen by the headless camera. For a pane that works
//! while the user sleeps. Nothing here is in the game.
//!
//! ```text
//! MINECART_SHOTS=shots.txt cargo test -p minecart pictures -- --nocapture
//! ```
//!
//! Only the small copy is written, `file-small.png`: a pane pays for a picture by its pixels
//! (retro of `impl-yard-2`, item 5). `MINECART_SHOTS_LARGE=1` writes the large one too, for a page
//! made for the user.
//!
//! `shots.txt`: a line per picture, `file.png lap s right up ahead down [route]`: from `right`
//! and `up` metres off the rails at arc length `s`, looking at the rails `ahead` metres on and
//! `down` metres under them. An `s` of `#3+20` is 20 m past the start of station (or mark) 3.
//! All the lines of one file are of one lap; `mine:4` for a lap is the mine of seed 4. `route` (L, S, R): the way at the first switch
//! ahead whose track the eye follows. `MINECART_LOOK=pair` or `corbel` draws the changes of support
//! another way.

use std::collections::BTreeSet;

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use glam::DVec3;
use minecart_gen::camera::{mesh_chunks, Paint, Scene};
use minecart_gen::density::{level_basis, BedJoints, DensityField, DensityParams};
use minecart_gen::halls::Opens;
use minecart_gen::track::{PlanParams, Planner, Track};
use minecart_gen::yard;

use super::track::{build_rails, build_ties, chunks_of, Siblings};
use super::world::WorldOffset;

/// How far round the eye the track and the rock are built, metres.
const NEAR: f64 = 75.0;
const SIZE: (usize, usize) = (960, 540);

fn paint(mesh: &Mesh, out: &mut Vec<Paint>) {
    let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return;
    };
    let colours = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
        Some(VertexAttributeValues::Float32x4(c)) => Some(c),
        _ => None,
    };
    let at = |i: usize| DVec3::new(pos[i][0] as f64, pos[i][1] as f64, pos[i][2] as f64);
    let corners: Vec<usize> = match mesh.indices() {
        Some(ix) => ix.iter().collect(),
        None => (0..pos.len()).collect(),
    };
    for t in corners.as_chunks::<3>().0 {
        let c = colours.map_or([0.3; 3], |c| [c[t[0]][0], c[t[0]][1], c[t[0]][2]]);
        let srgb = Color::linear_rgb(c[0], c[1], c[2]).to_srgba();
        out.push(Paint {
            tri: [at(t[0]), at(t[1]), at(t[2])],
            colour: [srgb.red, srgb.green, srgb.blue].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8),
        });
    }
}

#[test]
fn pictures() {
    let Ok(list) = std::env::var("MINECART_SHOTS") else {
        return;
    };
    let list = std::fs::read_to_string(list).expect("the list of shots");
    let shots: Vec<Vec<&str>> = list
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>())
        .filter(|l| l.len() >= 7)
        .collect();
    let mine = shots[0][1].strip_prefix("mine:");
    let seed = mine.map_or(1, |seed| seed.parse::<u64>().expect("a seed"));
    assert!(
        mine.is_some() || yard::use_lap(shots[0][1]),
        "no lap {}",
        shots[0][1]
    );
    let lap = yard::lap();
    let place = |s: &str| -> f64 {
        let Some(rest) = s.strip_prefix('#') else {
            return s.parse().unwrap();
        };
        let (no, by) = rest.split_once('+').unwrap_or((rest, "0"));
        let (no, by): (usize, f64) = (no.parse().unwrap(), by.parse().unwrap());
        let from = lap.stations.iter().find(|st| st.no == no).map(|st| st.s0);
        let from = from.or_else(|| lap.marks.iter().find(|m| m.no == no).map(|m| m.s0));
        yard::LAP_START + from.expect("that number on the lap") + by
    };
    let number = |s: &str| s.parse::<f64>().unwrap();
    let last = shots.iter().map(|l| place(l[2])).fold(0.0, f64::max);
    let params = if mine.is_some() {
        PlanParams::default()
    } else {
        PlanParams::lap()
    };
    let mut planner = Planner::new(seed, params);
    let mut track = Track::new();
    planner.plan_to(&mut track, last + 2.0 * NEAR);
    let space = *planner.space();
    let density = DensityParams::default();
    let field = DensityField::new_with_space(&track, seed, density, space.params);
    let offset = WorldOffset(DVec3::ZERO);
    let shoot = |l: &Vec<&str>| {
        let t0 = std::time::Instant::now();
        let opens = Opens::new(&space, Some(&field.carve.halls));
        let s = place(l[2]);
        let on = track
            .drawn_segments()
            .filter(|g| g.contains(s))
            .find(|g| {
                l.get(7).is_none_or(|r| {
                    g.branch
                        .is_none_or(|b| format!("{:?}", b.route).starts_with(r))
                })
            })
            .expect("track there");
        let f = on.eval(s);
        let (right, _) = level_basis(f.tangent);
        let eye = f.pos + right * number(l[3]) + DVec3::Y * number(l[4]);
        let to = s + number(l[5]);
        let to = if on.contains(to) {
            on.eval(to).pos
        } else {
            f.pos + f.tangent * number(l[5])
        };
        let look = to - DVec3::Y * number(l[6]) - eye;
        let mut all = Vec::new();
        let mut chunks = BTreeSet::new();
        for seg in track.drawn_segments() {
            for (c, a, b) in field.chunks_of_segment(seg.id) {
                if b > s - NEAR && a < s + NEAR {
                    chunks.insert(c);
                }
            }
            for chunk in chunks_of(seg) {
                let samples = &seg.samples[chunk.first..=chunk.last];
                let (lo, hi) = (samples[0].s, samples[samples.len() - 1].s);
                if hi < s - NEAR || lo > s + NEAR {
                    continue;
                }
                let sibs = Siblings::around(&track, seg, lo, hi);
                let sb = sibs.as_ref();
                let look = Default::default();
                let joints = BedJoints::of(&track, seg);
                for mesh in [
                    build_rails(seg, samples, sb, &offset),
                    build_ties(seg, lo, hi, sb, &offset),
                    super::ballast::build_ballast(
                        seg, samples, sb, &look, &opens, &density, joints, &offset,
                    ),
                    super::ballast::build_bed_timber(
                        seg,
                        lo,
                        hi,
                        sb,
                        &look,
                        Some(&field),
                        &opens,
                        density.floor,
                        joints,
                        &offset,
                    ),
                    super::frames::build_frames(
                        seg,
                        lo,
                        hi,
                        sb,
                        Some(&field),
                        &opens,
                        density.floor,
                        &offset,
                    ),
                ] {
                    paint(&mesh, &mut all);
                }
            }
        }
        let mut scene = Scene::new();
        let chunks: Vec<_> = chunks.into_iter().collect();
        for m in mesh_chunks(&chunks, |c| {
            minecart_gen::mesh::mesh_chunk_styled(
                &field.chunk_field(c),
                c,
                density.cell_size,
                density.mesh_style,
            )
        }) {
            scene.add_mesh(&m, |p| field.to_world(p));
        }
        scene.add_paint(&all);
        let px = scene.shoot(eye, look.normalize(), SIZE);
        // (A relative one from the repository's root.)
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let path = &root.join(l[0]);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).unwrap();
        }
        let written = if std::env::var("MINECART_SHOTS_LARGE").is_ok() {
            minecart_gen::replay::write_png(path, &px, SIZE.0, SIZE.1).unwrap();
            path.clone()
        } else {
            minecart_gen::replay::write_small(path, &px, SIZE.0, SIZE.1).unwrap()
        };
        println!(
            "{} in {:.1} s",
            written.file_name().unwrap().to_string_lossy(),
            t0.elapsed().as_secs_f64()
        );
    };
    for four in shots.chunks(4) {
        std::thread::scope(|scope| {
            for l in four {
                scope.spawn(|| shoot(l));
            }
        });
    }
}
