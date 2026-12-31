//! Tunnel timber frames (R10, user 2026-12-16: "timbered stretches, about a third of the
//! tunnel"; reworked after the 2026-12-17 play-test): in a timbered stretch of the layout a
//! square-sawn set stands every [`FRAME_SPACING`] metres: two posts a little outside the tie
//! ends and a cap across under the crown, a girt along the track from each post to the next
//! set's post, and a knee brace under each end of the cap. The stretch is carved bigger
//! (`SpaceParams::timber_radius`) so the cap stands clear over the chase camera. The wall
//! lamps hang on the posts (`track::build_lamps`). Geometry only.

use bevy::prelude::*;
use glam::DVec3;
use minecart_gen::density::{gap_pit_depth, DensityField};
use minecart_gen::halls::Opens;
use minecart_gen::track::{Frame, NodeKind, Segment, Show};

use super::ballast::ground_at;
use super::meshes::FlatMesh;
use super::timber::{beam, timber_color, FOOT_SINK, TIMBER};
use super::track::{empty_mesh, level_basis, Siblings};
use super::world::WorldOffset;

/// A set every this many metres along a timbered stretch (SPEC §6).
pub const FRAME_SPACING: f64 = 4.0;
/// Lateral stance of the posts' centres: inside the carved wall with room for a lamp housing
/// on the inner face.
pub const FRAME_POST_X: f64 = 1.9;
/// Height of the cap's centre over the rail plane (user, 2026-12-17): 0.65 m over the chase
/// eye at 2.8 m, under the swollen crown (4.0 m over the posts at radius 3.75 m, less the
/// roughness).
pub const FRAME_CAP_Y: f64 = minecart_gen::supports::SET_CAP_Y;
/// Girt stock, square: the along-track timber from post to post at the top of the posts, just
/// under the cap (user, 2026-12-17: "joists parallel with the track that meet the posts
/// adjacent to where the perpendicular joists touch the posts").
pub const GIRT: f64 = 0.2;
/// A knee brace's legs (user: "a 45deg supporting wood bracket"; cap-to-post only for now,
/// OPEN_QUESTIONS) and its stock: depth in the set's plane, width along the track.
pub const BRACE_LEG: f64 = 0.6;
const BRACE_DEPTH: f64 = 0.2;
const BRACE_WIDTH: f64 = 0.15;
/// How far a brace's ends run into the post and the cap, so no gap shows.
const BRACE_BURY: f64 = 0.1;
/// No set while a sibling branch's centreline is this close (user's notes 2 and 4,
/// 2026-12-17: sets standing in the middle of the other branch just past a fork).
pub const FRAME_SIBLING_SEP: f64 = 5.0;

/// A set over several tracks side by side has a second beam on top of its cap, this much
/// higher, with blocks between the two (user, 2026-12-23: "C. Double beam").
pub const SECOND_BEAM_UP: f64 = 0.42;
/// The blocks between the two beams: how many, and their length along the beams.
const BLOCKS: usize = 5;
const BLOCK_LEN: f64 = 0.4;

/// How far to the right the posts of the set at `s` stand, left and right: outside the ties,
/// and on a sheet outside those of its outermost tracks.
pub fn post_xs(seg: &Segment, s: f64) -> [f64; 2] {
    let (x0, x1) = match seg.sets {
        Some(w) if s >= w.s0 && s < w.s1 => (w.x0, w.x1),
        _ => (0.0, 0.0),
    };
    [x0 - FRAME_POST_X, x1 + FRAME_POST_X]
}

/// The arc length of the set nearest `s`, if the tunnel is timbered there.
pub fn frame_s_near(s: f64, space: &Opens) -> Option<f64> {
    let snapped = (s / FRAME_SPACING).round() * FRAME_SPACING;
    space.timbered_at(snapped).map(|_| snapped)
}

/// Whether a set stands at `s` on this segment: a timbered stretch, not over a pit, and no
/// sibling branch within [`FRAME_SIBLING_SEP`] (the sets of both branches stay away from the
/// frog until the tunnels have parted).
pub fn frame_at(seg: &Segment, s: f64, sibling: Option<&Siblings>, space: &Opens) -> bool {
    // Of the tracks of a sheet one carries the sets, over all of them.
    if seg.show == Show::Drawn {
        return seg.sets.is_some_and(|w| s >= w.s0 && s < w.s1);
    }
    // Nor across the other line at a level crossing.
    if super::track::at_crossing(seg, s, FRAME_SIBLING_SEP) {
        return false;
    }
    if !seg.contains(s) || space.timbered_at(s).is_none() || gap_pit_depth(seg, s) > 0.0 {
        return false;
    }
    !sibling.is_some_and(|sib| sib.min_separation(seg, s) < FRAME_SIBLING_SEP)
        && !beside_a_portal(space, s)
}

/// The same where `s` may lie on a neighbouring piece of plain track: only whether the tunnel is
/// timbered there.
pub fn frame_at_any(seg: &Segment, s: f64, sibling: Option<&Siblings>, space: &Opens) -> bool {
    if seg.contains(s) {
        frame_at(seg, s, sibling, space)
    } else {
        space.timbered_at(s).is_some() && !beside_a_portal(space, s)
    }
}

/// Whether the end frame of a bridge that begins at the tunnel's mouth stands so near `s` that it
/// takes the place of the set there.
fn beside_a_portal(space: &Opens, s: f64) -> bool {
    space.params.yard && minecart_gen::yard::portal_near(s, FRAME_SPACING * 0.5)
}

/// A set stands only under rock: this far above its cap at most, and with floor under both
/// posts within this much of the carved floor (user, 2026-12-18: sets "a bit too far into the
/// cavern/hall ... they aren't supporting anything, there's no rock above them"; a hall's end
/// is round and its wall uneven, so arc length alone cannot say where the tunnel ends).
pub const SET_ROOF_REACH: f64 = 2.0;
pub const SET_FLOOR_REACH: f64 = 1.0;

/// Whether the rock the field has at `s` holds a set: a roof within [`SET_ROOF_REACH`] over
/// the cap and floor under both posts within [`SET_FLOOR_REACH`] of the carved floor. True
/// with no field (the greybox). `s` may lie past the piece's end (along the end tangent).
pub fn set_in_rock(seg: &Segment, s: f64, field: Option<&DensityField>, space: &Opens) -> bool {
    let Some(fd) = field else {
        return true;
    };
    let sc = s.clamp(seg.s_start(), seg.s_end());
    let f = seg.eval(sc);
    let (right, up) = level_basis(f.tangent);
    let base = f.pos + f.tangent * (s - sc);
    // From the middle of the tunnel's air, so the ray starts clear of the lattice's steps.
    let from = 2.0;
    let roof = FRAME_CAP_Y + TIMBER * 0.5 - from + SET_ROOF_REACH;
    if fd.wall_hit(base + up * from, up, roof).is_none() {
        return false;
    }
    post_xs(seg, s).into_iter().all(|x| {
        let carved = ground_at(seg, s, x, None, space, fd.params.floor);
        fd.wall_hit(
            base + right * x + up * 0.5,
            -up,
            0.5 - carved + SET_FLOOR_REACH,
        )
        .is_some()
    })
}

/// Whether a set is built at `s`: planned there ([`frame_at`]) and under rock
/// ([`set_in_rock`]).
pub fn set_stands(
    seg: &Segment,
    s: f64,
    sibling: Option<&Siblings>,
    field: Option<&DensityField>,
    space: &Opens,
) -> bool {
    frame_at(seg, s, sibling, space) && set_in_rock(seg, s, field, space)
}

/// The frame of the next set after the one at `s`, if a set stands there: on this segment by
/// `set_stands`; past its end, where the track simply continues (no switch, no dead end) and is
/// still timbered, the end frame carried on along the tangent.
fn next_frame(
    seg: &Segment,
    s: f64,
    sibling: Option<&Siblings>,
    field: Option<&DensityField>,
    space: &Opens,
) -> Option<Frame> {
    let next = s + FRAME_SPACING;
    if seg.contains(next) {
        return set_stands(seg, next, sibling, field, space).then(|| seg.eval(next));
    }
    if seg.end_node.kind != NodeKind::Continue
        || space.timbered_at(next).is_none()
        || gap_pit_depth(seg, seg.s_end()) > 0.0
        || !set_in_rock(seg, next, field, space)
    {
        return None;
    }
    let mut f = seg.eval(seg.s_end());
    f.pos += f.tangent * (next - seg.s_end());
    Some(f)
}

/// The longest stretch of rock, 0.3 m or more, that a timber from `a` to `b` runs into and comes
/// out of again: how long it is, and its middle.
pub fn rock_across(field: &DensityField, a: DVec3, b: DVec3) -> Option<(f64, DVec3)> {
    let len = a.distance(b);
    let n = (len / 0.1).ceil() as usize;
    let at = |k: f64| a.lerp(b, k / n as f64);
    let (mut worst, mut from) = ((0, 0), None);
    for k in 0..=n {
        if field.solid_at(at(k as f64)) {
            from.get_or_insert(k);
        } else if let Some(f) = from.take() {
            // (Not an end that is bedded in the rock.)
            if f > 2 && k < n - 1 && k - f > worst.1 - worst.0 {
                worst = (f, k);
            }
        }
    }
    let through = (worst.1 - worst.0) as f64 * len / n as f64;
    (through >= 0.3).then(|| (through, at((worst.0 + worst.1) as f64 * 0.5)))
}

/// The sets of one chunk, `s_lo` inclusive to `s_hi` exclusive. The posts stand on the ground
/// the field finds under them (R10 fix, user's note 8, 2026-12-17: posts "that aren't touching
/// the ground"; the carried track's floor is lower than the nominal one).
#[allow(clippy::too_many_arguments)]
pub fn build_frames(
    seg: &Segment,
    s_lo: f64,
    s_hi: f64,
    sibling: Option<&Siblings>,
    field: Option<&DensityField>,
    space: &Opens,
    floor: f64,
    offset: &WorldOffset,
) -> Mesh {
    let mut m = FlatMesh::new();
    let mut k = (s_lo / FRAME_SPACING).ceil() as i64;
    while (k as f64) * FRAME_SPACING < s_hi {
        let s = k as f64 * FRAME_SPACING;
        let kk = k as u64;
        k += 1;
        if !set_stands(seg, s, sibling, field, space) {
            continue;
        }
        let f = seg.eval(s);
        let plumb = space.params.yard && minecart_gen::yard::sets_plumb_at(s);
        // A plumb set's heights are measured along its posts, so that its cap lies as far over
        // the track as that of a square one.
        let basis = |f: &Frame| -> (DVec3, DVec3, f64) {
            let (right, up) = level_basis(f.tangent);
            if plumb {
                (right, DVec3::Y, 1.0 / up.y)
            } else {
                (right, up, 1.0)
            }
        };
        let (right, up, longer) = basis(&f);
        let cap_y = FRAME_CAP_Y * longer;
        let cap_bottom = cap_y - TIMBER * 0.5;
        let xs = post_xs(seg, s);
        for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
            let x = xs[i];
            let foot_y = ground_at(seg, s, x, field, space, floor) * longer
                - FOOT_SINK * 0.5 * longer.powi(2);
            let top = f.pos + right * x + up * cap_bottom;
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
            // Knee brace in the set's plane: from the post's inner face up to the cap's
            // underside at 45°, buried a little in both.
            let x_face = x - side * TIMBER * 0.5;
            let p = f.pos + right * x_face + up * (cap_bottom - BRACE_LEG);
            let q = f.pos + right * (x_face - side * BRACE_LEG) + up * cap_bottom;
            let d = (q - p).normalize();
            beam(
                &mut m,
                offset,
                p - d * BRACE_BURY,
                q + d * BRACE_BURY,
                f.tangent,
                BRACE_DEPTH,
                BRACE_WIDTH,
                timber_color(seg.id.0, kk, 46 + i as u64),
            );
        }
        let a = f.pos + right * (xs[0] - TIMBER * 0.5) + up * cap_y;
        let b = f.pos + right * (xs[1] + TIMBER * 0.5) + up * cap_y;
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
        if seg.sets.is_some() {
            let over = up * SECOND_BEAM_UP;
            beam(
                &mut m,
                offset,
                a + over,
                b + over,
                up,
                TIMBER,
                TIMBER,
                timber_color(seg.id.0, kk, 43),
            );
            for j in 0..BLOCKS {
                let x = xs[0] + (xs[1] - xs[0]) * j as f64 / (BLOCKS - 1) as f64;
                let mid = f.pos + right * x + up * (cap_y + SECOND_BEAM_UP * 0.5);
                // Flush with the beams' ends at the posts.
                let half = right
                    * if j == 0 || j == BLOCKS - 1 {
                        TIMBER * 0.5
                    } else {
                        BLOCK_LEN * 0.5
                    };
                beam(
                    &mut m,
                    offset,
                    mid - half,
                    mid + half,
                    up,
                    TIMBER * 0.9,
                    SECOND_BEAM_UP - TIMBER,
                    timber_color(seg.id.0, kk, 48 + j as u64),
                );
            }
        }
        // Girts: from this set's posts to the next set's, at the top of the posts under the
        // cap, butted against the post faces. None where the next set is skipped (a pit, a
        // fork, the end of the stretch), nor on a side where a spur of rock stands between the
        // two sets (it ran through the rock and out again: user, 2026-12-24, "Timbers/rails
        // Clipping through dirt/rock").
        if let Some(fnx) = next_frame(seg, s, sibling, field, space) {
            let (right2, up2, longer2) = basis(&fnx);
            let y = cap_bottom - GIRT * 0.5 * longer;
            let y2 = FRAME_CAP_Y * longer2 - TIMBER * 0.5 - GIRT * 0.5 * longer2;
            for (i, x) in xs.into_iter().enumerate() {
                let a = f.pos + right * x + up * y + f.tangent * (TIMBER * 0.5);
                let b = fnx.pos + right2 * x + up2 * y2 - fnx.tangent * (TIMBER * 0.5);
                if field.is_some_and(|field| rock_across(field, a, b).is_some()) {
                    continue;
                }
                beam(
                    &mut m,
                    offset,
                    a,
                    b,
                    up,
                    GIRT,
                    GIRT,
                    timber_color(seg.id.0, kk, 44 + i as u64),
                );
            }
        }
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
    use minecart_gen::space::SpaceLayout;
    use minecart_gen::space::SpaceParams;
    use minecart_gen::track::{varied, PlanParams, Planner, Track};

    /// Sets stand only in timbered stretches, every 4 m, and the lamp snap lands on one.
    #[test]
    fn frames_stand_in_timbered_stretches_only() {
        let mut track = Track::new();
        let mut planner = Planner::new(7, PlanParams::yard());
        planner.plan_to(&mut track, 200.0);
        planner.extend_to(&mut track, 3000.0);
        let space = *planner.space();
        let mut inside = None;
        let (mut timbered, mut bare) = (0.0, 0.0);
        let mut s = 100.0;
        while s < 2800.0 {
            if space.timbered_at(s).is_none() {
                bare += 10.0;
            } else {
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
            timbered > 0.0 && bare > 0.0,
            "{timbered} m timbered, {bare} m bare"
        );
        let s = inside.expect("a timbered stretch");
        let near = frame_s_near(s + 1.3, &Opens::plain(&space)).unwrap();
        assert!((near / FRAME_SPACING).fract().abs() < 1e-9);
        let seg = track.segment_at(near).unwrap();
        assert!(frame_at(seg, near, None, &Opens::plain(&space)));
        let offset = WorldOffset(DVec3::ZERO);
        let m = build_frames(
            seg,
            near - 0.5,
            near + 0.5,
            None,
            None,
            &Opens::plain(&space),
            -0.6,
            &offset,
        );
        // Two posts, a cap, two knee braces, and the two girts to the next set: seven hewn
        // timbers of at least 12 triangles each.
        let tris = m.count_vertices() / 3;
        assert!(tris >= 7 * 12, "{tris} triangles for one set");
        let none = SpaceLayout::new(
            1,
            SpaceParams {
                enabled: false,
                ..SpaceParams::default()
            },
        );
        assert!(frame_s_near(near, &Opens::plain(&none)).is_none());
        let m = build_frames(
            seg,
            near - 0.5,
            near + 0.5,
            None,
            None,
            &Opens::plain(&none),
            -0.6,
            &offset,
        );
        assert!(m.count_vertices() <= 3);
    }

    /// R10 fix (user's notes, 2026-12-17): no set on either branch while the sibling's
    /// centreline is within 5 m, so none stands in the other branch's tunnel past a fork.
    #[test]
    fn no_set_while_a_sibling_is_close() {
        // A switch at the beginning of the yard's timbered stretch.
        let space = SpaceLayout::new(1, PlanParams::yard().space);
        let st = (0..3000).find_map(|s| space.timbered_at(s as f64)).unwrap();
        let (_, track) = varied::switch_at(st.s0);
        let (mut checked, mut standing) = (0, 0);
        let segs: Vec<&Segment> = track.segments().collect();
        for seg in &segs {
            let Some(branch) = seg.branch else { continue };
            let sibs: Vec<&Segment> = segs
                .iter()
                .copied()
                .filter(|o| o.id != seg.id && o.parent == seg.parent && o.branch.is_some())
                .collect();
            if sibs.is_empty() {
                continue;
            }
            let siblings = Siblings {
                segs: sibs,
                side: 0.0,
                is_default: branch.default,
                sheet_voids: None,
                sheet: Vec::new(),
            };
            let mut s = (seg.s_start() / FRAME_SPACING).ceil() * FRAME_SPACING;
            while s < seg.s_end() {
                let sep = siblings.min_separation(seg, s);
                let at = frame_at(seg, s, Some(&siblings), &Opens::plain(&space));
                if sep < FRAME_SIBLING_SEP {
                    assert!(!at, "a set at {s:.0} with a sibling {sep:.1} m away");
                    checked += 1;
                } else if space.timbered_at(s).is_some() && gap_pit_depth(seg, s) == 0.0 {
                    assert!(at, "no set at {s:.0} with the sibling {sep:.1} m away");
                    standing += 1;
                }
                s += FRAME_SPACING;
            }
        }
        assert!(checked > 3, "{checked} close positions checked");
        assert!(standing > 0);
    }
}
