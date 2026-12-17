//! Tunnel timber frames (R10, user 2026-12-16: "timbered stretches, about a third of the
//! tunnel"): in a timbered stretch of the layout a square-sawn set stands every
//! [`FRAME_SPACING`] metres: two posts a little outside the tie ends and a cap across under
//! the crown, with the wall lamps hung on the posts (`track::build_lamps`). Geometry only.

use bevy::prelude::*;
use minecart_gen::density::gap_pit_depth;
use minecart_gen::space::SpaceLayout;
use minecart_gen::track::Segment;

use super::meshes::FlatMesh;
use super::timber::{beam, timber_color, FOOT_SINK, TIMBER};
use super::track::{empty_mesh, level_basis, separation, Siblings, RAIL_SPLIT_SEP};
use super::world::WorldOffset;

/// A set every this many metres along a timbered stretch (SPEC §6).
pub const FRAME_SPACING: f64 = 4.0;
/// Lateral stance of the posts' centres: inside the carved wall (3.15 m at the lamp height,
/// less the roughness) with room for a lamp housing on the inner face.
pub const FRAME_POST_X: f64 = 1.9;
/// Height of the cap's centre over the rail plane: under the carved crown at the posts'
/// stance (3.4 m, less the roughness).
pub const FRAME_CAP_Y: f64 = 2.75;

/// The arc length of the set nearest `s`, if the tunnel is timbered there.
pub fn frame_s_near(s: f64, space: &SpaceLayout) -> Option<f64> {
    let snapped = (s / FRAME_SPACING).round() * FRAME_SPACING;
    space.timbered_at(snapped).map(|_| snapped)
}

/// Whether a set stands at `s` on this segment: a timbered stretch, the segment's own
/// tunnel (not a fork's merged span), not over a pit.
pub fn frame_at(seg: &Segment, s: f64, sibling: Option<&Siblings>, space: &SpaceLayout) -> bool {
    if !seg.contains(s) || space.timbered_at(s).is_none() || gap_pit_depth(seg, s) > 0.0 {
        return false;
    }
    let default_sib = sibling
        .filter(|sib| !sib.is_default)
        .and_then(|sib| sib.default_sibling());
    !default_sib.is_some_and(|def| separation(def, seg, s) < RAIL_SPLIT_SEP)
}

/// The sets of one chunk, `s_lo` inclusive to `s_hi` exclusive.
pub fn build_frames(
    seg: &Segment,
    s_lo: f64,
    s_hi: f64,
    sibling: Option<&Siblings>,
    space: &SpaceLayout,
    floor: f64,
    offset: &WorldOffset,
) -> Mesh {
    let mut m = FlatMesh::new();
    let mut k = (s_lo / FRAME_SPACING).ceil() as i64;
    while (k as f64) * FRAME_SPACING < s_hi {
        let s = k as f64 * FRAME_SPACING;
        let kk = k as u64;
        k += 1;
        if !frame_at(seg, s, sibling, space) {
            continue;
        }
        let f = seg.eval(s);
        let (right, up) = level_basis(f.tangent);
        let cap_y = FRAME_CAP_Y;
        let foot_y = floor - FOOT_SINK * 0.5;
        for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
            let x = side * FRAME_POST_X;
            let top = f.pos + right * x + up * (cap_y - TIMBER * 0.5);
            let foot = f.pos + right * x + up * foot_y;
            beam(
                &mut m,
                offset,
                top,
                foot,
                right,
                TIMBER,
                TIMBER,
                timber_color(seg.id.0, kk, 40 + i as u64),
            );
        }
        let a = f.pos - right * (FRAME_POST_X + TIMBER * 0.5) + up * cap_y;
        let b = f.pos + right * (FRAME_POST_X + TIMBER * 0.5) + up * cap_y;
        beam(
            &mut m,
            offset,
            a,
            b,
            up,
            TIMBER,
            TIMBER,
            timber_color(seg.id.0, kk, 42),
        );
        // A wedge of blocking between the cap and the crown, so the set reads as bearing.
        let block = f.pos + up * (cap_y + TIMBER * 0.5 + 0.12);
        beam(
            &mut m,
            offset,
            block - right * 0.3,
            block + right * 0.3,
            up,
            0.25,
            0.24,
            timber_color(seg.id.0, kk, 43),
        );
    }
    if m.is_empty() {
        return empty_mesh(seg, offset);
    }
    m.build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::DVec3;
    use minecart_gen::space::SpaceParams;
    use minecart_gen::track::{PlanParams, Planner, Track};

    /// Sets stand only in timbered stretches, every 4 m, and the lamp snap lands on one.
    #[test]
    fn frames_stand_in_timbered_stretches_only() {
        let mut track = Track::new();
        let mut planner = Planner::new(7, PlanParams::default());
        planner.plan_to(&mut track, 200.0);
        planner.extend_to(&mut track, 3000.0);
        let space = *planner.space();
        let mut timbered = 0.0;
        let mut s = 100.0;
        let mut inside = None;
        while s < 2800.0 {
            if space.timbered_at(s).is_some() {
                timbered += 10.0;
                // Well inside a timbered run (a cavern may cut a stretch).
                if space.timbered_at(s - 10.0).is_some()
                    && space.timbered_at(s + 10.0).is_some()
                    && track.segment_at(s + 4.0).is_some()
                {
                    inside.get_or_insert(s);
                }
            }
            s += 10.0;
        }
        assert!(
            timbered > 300.0 && timbered < 1800.0,
            "{timbered} m timbered of 2700"
        );
        let s = inside.expect("a timbered stretch");
        let near = frame_s_near(s + 1.3, &space).unwrap();
        assert!((near / FRAME_SPACING).fract().abs() < 1e-9);
        let seg = track.segment_at(near).unwrap();
        assert!(frame_at(seg, near, None, &space));
        let offset = WorldOffset(DVec3::ZERO);
        let m = build_frames(seg, near - 0.5, near + 0.5, None, &space, -0.6, &offset);
        assert_eq!(m.count_vertices() / 3, 4 * 12);
        let none = SpaceLayout::new(
            1,
            SpaceParams {
                enabled: false,
                ..SpaceParams::default()
            },
        );
        assert!(frame_s_near(near, &none).is_none());
        let m = build_frames(seg, near - 0.5, near + 0.5, None, &none, -0.6, &offset);
        assert!(m.count_vertices() <= 3);
    }
}
