//! `DensityField::solid_at` and `wall_hit` answer for the rock as it is drawn: behind every face
//! of the mesh is rock, before it is air. Lamps, posts, cribs and supports are set by them; asking
//! the nearest grid point instead, as they used to, sank lamps in the wall and hung them off it
//! (fault hunt, 2026-12-24).

use glam::DVec3;
use minecart_gen::density::{DensityField, DensityParams};
use minecart_gen::mesh::{chunks_touching, mesh_chunk_styled};
use minecart_gen::track::{PlanParams, Planner, Track};

/// How far before and behind a face it is asked, metres.
const BY: f64 = 0.04;

#[test]
fn the_rock_asked_for_is_the_rock_drawn() {
    let mut track = Track::new();
    let mut planner = Planner::new(1, PlanParams::default());
    planner.plan_to(&mut track, 400.0);
    let space = *planner.space();
    let field = DensityField::new_with_space(&track, 1, DensityParams::default(), space.params);
    let cell = field.params.cell_size;
    let (mut faces, mut wrong, mut nearest_wrong) = (0usize, 0usize, 0usize);
    for s in [60.0, 150.0, 260.0] {
        let at = field.to_grid(track.eval(s).unwrap().pos);
        for c in chunks_touching(at, at, cell) {
            let chunk = field.chunk_field(c);
            let m = mesh_chunk_styled(&chunk, c, cell, field.params.mesh_style);
            for t in m.positions.as_chunks::<3>().0 {
                let p = |k: usize| {
                    m.origin + DVec3::new(t[k][0] as f64, t[k][1] as f64, t[k][2] as f64)
                };
                let (a, b, c) = (p(0), p(1), p(2));
                let out = (b - a).cross(c - a).normalize_or_zero();
                let mid = (a + b + c) / 3.0;
                // (Under and beside gravel the floor is cut to a plane of its own, 0.54 m under the
                // rails, and the cells it passes through with it.)
                let bed = (field.local_at(field.to_world(mid))).is_some_and(|l| {
                    l.x.abs() < 4.0 && (l.bed && l.y < 0.6 || (-1.0..-0.1).contains(&l.y))
                });
                if bed || out == DVec3::ZERO {
                    continue;
                }
                let (before, behind) = (mid + out * BY, mid - out * BY);
                faces += 1;
                let solid = |g: DVec3| field.solid_at(field.to_world(g));
                wrong += usize::from(solid(before) || !solid(behind));
                let near =
                    |g: DVec3| field.density(field.to_world((g / cell).round() * cell)) > 0.0;
                nearest_wrong += usize::from(near(before) || !near(behind));
            }
        }
    }
    println!("{faces} faces: {wrong} answered wrong, {nearest_wrong} by the nearest grid point");
    assert!(faces > 2000, "{faces}");
    assert_eq!(wrong, 0, "of {faces} faces");
    assert!(nearest_wrong > faces / 10, "the test tells the two apart");
}
