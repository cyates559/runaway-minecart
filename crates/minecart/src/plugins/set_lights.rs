//! Christmas lights on the tunnel sets (contrib `christmas-set-lights`,
//! notes/contrib/christmas-set-lights.md). In December (the cart lights' month rule,
//! `christmas.rs`) every [`LIT_EVERY`]-th set wears a string of steady multicoloured C9 bulbs on
//! a dark green wire, the bulbs pointing out of the wood: one continuous string from the ground
//! up one post, across the cap and down the other post, an even spiral (about one turn every
//! [`WRAP_PITCH`]) along the whole of each. Where a knee brace or a girt joins, the thin wire
//! tucks behind it for a few centimetres, the way real lights squeeze between two timbers, and
//! a bulb that would land inside that wood is left out, so no bulb pokes through anything; a
//! wall lamp the string hops past on the post's outer edge. The bulbs glow (emissive) but light
//! nothing. Geometry only, built per chunk next to [`super::frames::build_frames`], in one wire
//! mesh and one mesh per bulb colour.

use bevy::prelude::*;
use glam::DVec3;
use minecart_gen::density::DensityField;
use minecart_gen::halls::Opens;
use minecart_gen::track::Segment;

use super::ballast::ground_at;
use super::cart_model::LIGHT_COLOURS;
use super::frames::{
    set_stands, BRACE_BURY, BRACE_DEPTH, BRACE_LEG, BRACE_WIDTH, FRAME_CAP_Y, FRAME_POST_X,
    FRAME_SPACING, GIRT,
};
use super::lighting::{LAMP_HEIGHT, LAMP_SPACING};
use super::meshes::FlatMesh;
use super::timber::TIMBER;
use super::track::{level_basis, Siblings};
use super::world::WorldOffset;

/// Every this many-th set is lit, one every 20 m (contributor, play-test 2026-12-18: lights on
/// every set were *"way to busy now and its slowing down the game ... every 5"*).
pub const LIT_EVERY: i64 = 5;
/// One turn of the spiral every this many metres along the timber (contributor: 40 cm).
pub const WRAP_PITCH: f64 = 0.40;
/// Bulbs along the wire this far apart, metres (contributor: 30 cm).
pub const SET_BULB_SPACING: f64 = 0.30;
/// The wire's centre this far off the timber's faces (the hewn facets only sink into the wood,
/// so the nominal faces are its outside).
const WRAP_CLEAR: f64 = 0.012;
/// Half the wire's thickness: 1.2 cm, thicker than the cart's so it reads from the cart.
const WIRE_HALF: f32 = 0.006;
/// Where a post's string starts above the ground under it.
const WRAP_FROM_GROUND: f64 = 0.15;
/// Room left above and below a wall lamp before the spiral resumes, metres.
const LAMP_ROOM: f64 = 0.12;
/// The wall lamp housing's half height on a post (`track::build_lamps`).
const LAMP_HALF_HEIGHT: f64 = 0.16;
/// The C9 bulb (contributor: 7 cm, the cart's rounded shape scaled up) from its socket out:
/// (distance, radius), metres. Five sides: low-poly, there are many of them.
const SOCKET_LEN: f32 = 0.014;
const SOCKET_RADIUS: f32 = 0.011;
const BULB_PROFILE: [(f32, f32); 5] = [
    (0.0, 0.010),
    (0.012, 0.020),
    (0.035, 0.022),
    (0.058, 0.012),
    (0.07, 0.0),
];
const SIDES: usize = 5;

/// The set lights of one chunk: the wire (with the sockets) and the bulbs of each colour.
pub struct SetLightMeshes {
    pub wire: Mesh,
    pub bulbs: [Mesh; 5],
    /// How many bulbs (the tests and the debug log).
    pub bulb_count: usize,
}

/// One timber the string follows: its centre line from `a` along `dir`, two unit axes across
/// it, which corner of its square (`edge`) the string starts and ends each spiral on, and its
/// index among the set's solids (`id`, so a bulb is never tested against its own timber).
struct Timber {
    a: DVec3,
    dir: DVec3,
    corners: [DVec3; 4],
    edge: usize,
    id: usize,
}

impl Timber {
    fn new(a: DVec3, dir: DVec3, u: DVec3, v: DVec3, edge: usize, id: usize) -> Self {
        let h = TIMBER * 0.5 + WRAP_CLEAR;
        Self {
            a,
            dir,
            corners: [u + v, -u + v, -u - v, u - v].map(|c| c * h),
            edge,
            id,
        }
    }

    /// The point on corner `c`'s line (offset by the clearance) at `t` metres along.
    fn at(&self, t: f64, c: usize) -> DVec3 {
        self.a + self.dir * t + self.corners[c % 4]
    }

    /// The string along this timber from `t0` to `t1`, spiralling through each of `spirals`
    /// (intervals along the timber) in whole turns from and back to the `edge` corner, the
    /// pitch stretched a little so the turns fill the interval exactly, and straight along that
    /// edge between them (past a lamp). Each run carries this timber for its normal.
    fn string(&self, t0: f64, t1: f64, spirals: &[(f64, f64)], runs: &mut Vec<Run>) {
        let mut pts = vec![self.at(t0, self.edge)];
        for &(a, b) in spirals {
            let (a, b) = (a.max(t0), b.min(t1));
            let turns = ((b - a) / WRAP_PITCH).round() as usize;
            if turns == 0 {
                continue;
            }
            let quarter = (b - a) / (turns * 4) as f64;
            for i in 0..=turns * 4 {
                pts.push(self.at(a + i as f64 * quarter, self.edge + i));
            }
        }
        pts.push(self.at(t1, self.edge));
        for w in pts.windows(2) {
            if (w[1] - w[0]).length_squared() > 1e-10 {
                runs.push(Run {
                    p: w[0],
                    q: w[1],
                    axis_a: self.a,
                    axis_dir: self.dir,
                    timber: self.id,
                });
            }
        }
    }
}

/// One straight piece of wire, the centre line of the timber it lies on, and that timber's id.
struct Run {
    p: DVec3,
    q: DVec3,
    axis_a: DVec3,
    axis_dir: DVec3,
    timber: usize,
}

impl Run {
    /// Out of the wood: from the timber's centre line to the run's middle.
    fn normal(&self) -> DVec3 {
        let mid = (self.p + self.q) * 0.5;
        let centre = self.axis_a + self.axis_dir * (mid - self.axis_a).dot(self.axis_dir);
        (mid - centre).normalize()
    }
}

/// A solid of the set (a timber or a lamp housing) as an oriented box: centre and three unit
/// axes with their half extents.
struct Solid {
    c: DVec3,
    axes: [(DVec3, f64); 3],
}

impl Solid {
    /// Whether `p` is inside the box grown by `grow`.
    fn holds(&self, p: DVec3, grow: f64) -> bool {
        self.axes
            .iter()
            .all(|(a, h)| (p - self.c).dot(*a).abs() < h + grow)
    }
}

/// Whether the set at `s` is lit: every [`LIT_EVERY`]-th set along the track (sets stand at
/// multiples of `FRAME_SPACING`, so every 20 m).
pub fn set_lit(s: f64) -> bool {
    ((s / FRAME_SPACING).round() as i64).rem_euclid(LIT_EVERY) == 0
}

/// Which post of the set at `s` carries a wall lamp (−1 left, +1 right): the lamps of
/// `track::build_lamps`, every `LAMP_SPACING` snapped to the nearest set, alternating sides.
pub fn lamp_side_at(s: f64) -> Option<f64> {
    let k0 = ((s - FRAME_SPACING) / LAMP_SPACING).floor() as i64;
    let k1 = ((s + FRAME_SPACING) / LAMP_SPACING).ceil() as i64;
    (k0..=k1).find_map(|k| {
        let snapped = (k as f64 * LAMP_SPACING / FRAME_SPACING).round() * FRAME_SPACING;
        ((snapped - s).abs() < 1e-6).then_some(if (k + 1) % 2 == 0 { 1.0 } else { -1.0 })
    })
}

/// The set at `s`'s solids, as `frames::build_frames` and `track::build_lamps` build them:
/// 0 the left post, 1 the cap, 2 the right post, then the knee braces, the girts (both ways
/// along the track) and a wall lamp housing.
fn set_solids(seg: &Segment, s: f64) -> Vec<Solid> {
    let f = seg.eval(s);
    let (right, up) = level_basis(f.tangent);
    let fwd = right.cross(up).normalize();
    let t = TIMBER * 0.5;
    let cap_bottom = FRAME_CAP_Y - t;
    let post = |side: f64| Solid {
        c: f.pos + right * (side * FRAME_POST_X) + up * ((cap_bottom - 3.0) * 0.5),
        axes: [(right, t), (up, (cap_bottom + 3.0) * 0.5), (fwd, t)],
    };
    let mut solids = vec![
        post(-1.0),
        Solid {
            c: f.pos + up * FRAME_CAP_Y,
            axes: [(right, FRAME_POST_X + t), (up, t), (fwd, t)],
        },
        post(1.0),
    ];
    for side in [-1.0f64, 1.0] {
        let x = side * FRAME_POST_X;
        let x_face = side * (FRAME_POST_X - t);
        let p = f.pos + right * x_face + up * (cap_bottom - BRACE_LEG);
        let q = f.pos + right * (x_face - side * BRACE_LEG) + up * cap_bottom;
        let d = (q - p).normalize();
        let n = d.cross(fwd).normalize();
        solids.push(Solid {
            c: (p + q) * 0.5,
            axes: [
                (d, (q - p).length() * 0.5 + BRACE_BURY),
                (n, BRACE_DEPTH * 0.5),
                (fwd, BRACE_WIDTH * 0.5),
            ],
        });
        solids.push(Solid {
            c: f.pos + right * x + up * (cap_bottom - GIRT * 0.5),
            axes: [(right, GIRT * 0.5), (up, GIRT * 0.5), (fwd, FRAME_SPACING)],
        });
        if lamp_side_at(s) == Some(side) {
            solids.push(Solid {
                c: f.pos + right * (x - side * (t + 0.11)) + up * LAMP_HEIGHT,
                axes: [(right, 0.11), (up, LAMP_HALF_HEIGHT), (fwd, 0.13)],
            });
        }
    }
    solids
}

/// The string of the set at `s`, in world space: up the left post, across the cap, down the
/// right post, each one even spiral along its whole length (the wire tucks behind the knee
/// brace and the girt ends where they join), except a straight hop past a wall lamp.
fn set_string(
    seg: &Segment,
    s: f64,
    field: Option<&DensityField>,
    space: &Opens,
    floor: f64,
) -> Vec<Run> {
    let f = seg.eval(s);
    let (right, up) = level_basis(f.tangent);
    let across = right.cross(up).normalize();
    let h = TIMBER * 0.5 + WRAP_CLEAR;
    let cap_bottom = FRAME_CAP_Y - TIMBER * 0.5;
    // Up to the cap's top edge, where the post's outer edge meets the cap's top edge.
    let top = FRAME_CAP_Y + h;
    let lamp = lamp_side_at(s);
    let mut runs = Vec::new();
    for side in [-1.0f64, 1.0] {
        let x = side * FRAME_POST_X;
        let lo = ground_at(seg, s, x, field, space, floor) + WRAP_FROM_GROUND;
        // The post from the bottom (`t` = height − `lo`), spiralling from and back to its
        // outer front edge (corner 0 is +u +v; with u = right, the left post's is corner 1),
        // which then runs on up the cap's end to its top edge.
        let post = Timber::new(
            f.pos + right * x + up * lo,
            up,
            right,
            across,
            if side > 0.0 { 0 } else { 1 },
            if side > 0.0 { 2 } else { 0 },
        );
        let spirals = if lamp == Some(side) {
            let (l0, l1) = (
                LAMP_HEIGHT - LAMP_HALF_HEIGHT - LAMP_ROOM,
                LAMP_HEIGHT + LAMP_HALF_HEIGHT + LAMP_ROOM,
            );
            vec![(0.0, l0 - lo), (l1 - lo, cap_bottom - lo)]
        } else {
            vec![(0.0, cap_bottom - lo)]
        };
        let mut post_runs = Vec::new();
        post.string(0.0, top - lo, &spirals, &mut post_runs);
        if side > 0.0 {
            // Down the right post: the same runs, reversed.
            runs.extend(post_runs.into_iter().rev().map(|r| Run {
                p: r.q,
                q: r.p,
                ..r
            }));
        } else {
            runs.extend(post_runs);
            // Across the whole cap from the left post's outer edge, from and back to its top
            // front edge (u = up, corner 0).
            let end = FRAME_POST_X + h;
            let cap = Timber::new(
                f.pos - right * end + up * FRAME_CAP_Y,
                right,
                up,
                across,
                0,
                1,
            );
            cap.string(0.0, 2.0 * end, &[(0.0, 2.0 * end)], &mut runs);
        }
    }
    runs
}

/// The set lights of a chunk, `s_lo` inclusive to `s_hi` exclusive, on the lit ones of the sets
/// [`super::frames::build_frames`] builds. `None` when the chunk has no lit set. A bulb that
/// would land in another timber or a lamp (where the wire tucks behind a joint) is left out,
/// with its socket; the bulbs keep their colour order and spacing either side.
#[allow(clippy::too_many_arguments)]
pub fn build_set_lights(
    seg: &Segment,
    s_lo: f64,
    s_hi: f64,
    sibling: Option<&Siblings>,
    field: Option<&DensityField>,
    space: &Opens,
    floor: f64,
    offset: &WorldOffset,
) -> Option<SetLightMeshes> {
    let mut wire = FlatMesh::new();
    let mut bulbs: [FlatMesh; 5] = std::array::from_fn(|_| FlatMesh::new());
    // Linear once, here: `FlatMesh` converts per triangle, and there are thousands of them.
    let linear = |r, g, b| Color::from(Color::srgb(r, g, b).to_linear());
    let green = linear(0.05, 0.2, 0.08);
    let green_dark = linear(0.03, 0.13, 0.05);
    let cols = LIGHT_COLOURS.map(|c| linear(c[0], c[1], c[2]));
    let reach = (SOCKET_LEN + BULB_PROFILE[BULB_PROFILE.len() - 1].0) as f64;
    let girth = BULB_PROFILE.iter().map(|p| p.1).fold(0.0, f32::max) as f64 + 0.005;
    let mut count = 0usize;
    let mut slot = 0usize;
    let mut k = (s_lo / FRAME_SPACING).ceil() as i64;
    while (k as f64) * FRAME_SPACING < s_hi {
        let s = k as f64 * FRAME_SPACING;
        k += 1;
        if !set_lit(s) || !set_stands(seg, s, sibling, field, space) {
            continue;
        }
        let solids = set_solids(seg, s);
        // Distance along the wire to the next bulb.
        let mut next = SET_BULB_SPACING * 0.5;
        let mut walked = 0.0;
        for run in set_string(seg, s, field, space, floor) {
            let (p, q) = (run.p, run.q);
            let (pr, qr) = (offset.render(p), offset.render(q));
            let d = (qr - pr).normalize();
            let nd = run.normal();
            let n = nd.as_vec3();
            let side = d.cross(n).normalize();
            wire.obb(
                (pr + qr) * 0.5,
                d * ((qr - pr).length() * 0.5 + WIRE_HALF),
                n * WIRE_HALF,
                side * WIRE_HALF,
                green,
            );
            let len = (q - p).length();
            while next <= walked + len {
                let at = p + (q - p) * ((next - walked) / len);
                next += SET_BULB_SPACING;
                let c = slot % LIGHT_COLOURS.len();
                slot += 1;
                let blocked = solids.iter().enumerate().any(|(i, sol)| {
                    i != run.timber
                        && (0..=4).any(|j| sol.holds(at + nd * (reach * j as f64 / 4.0), girth))
                });
                if blocked {
                    continue;
                }
                let base = offset.render(at) + n * WIRE_HALF;
                wire.prism(
                    base + n * (SOCKET_LEN * 0.5),
                    n,
                    SOCKET_RADIUS,
                    SOCKET_LEN * 0.5,
                    SIDES,
                    green,
                    green_dark,
                );
                bulb(&mut bulbs[c], base + n * SOCKET_LEN, n, cols[c]);
                count += 1;
            }
            walked += len;
        }
    }
    if wire.is_empty() {
        return None;
    }
    Some(SetLightMeshes {
        wire: wire.build(),
        bulbs: bulbs.map(FlatMesh::build),
        bulb_count: count,
    })
}

/// One C9 bulb from `top` (its socket end) out along `axis`; open at that end, where the
/// wider socket covers it.
fn bulb(m: &mut FlatMesh, top: Vec3, axis: Vec3, col: Color) {
    let u = axis.any_orthonormal_vector();
    let v = axis.cross(u);
    let around: [Vec3; SIDES] = std::array::from_fn(|k| {
        let a = k as f32 / SIDES as f32 * std::f32::consts::TAU;
        u * a.cos() + v * a.sin()
    });
    let rings = BULB_PROFILE.map(|(d, r)| around.map(|o| top + axis * d + o * r));
    for (w, ring) in BULB_PROFILE.windows(2).zip(rings.windows(2)) {
        let (r0, r1) = (ring[0], ring[1]);
        let centre = top + axis * ((w[0].0 + w[1].0) * 0.5);
        for k in 0..SIDES {
            let j = (k + 1) % SIDES;
            let c = (r0[k] + r0[j] + r1[k] + r1[j]) * 0.25;
            let out = centre + (c - centre) * 1e3;
            if w[1].1 == 0.0 {
                m.tri(r0[k], r0[j], r1[k], col, out);
            } else {
                m.quad(r0[k], r0[j], r1[j], r1[k], col, out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecart_gen::track::{PlanParams, Planner, Track};

    fn positions(mesh: &Mesh) -> Vec<Vec3> {
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .map(|p| p.iter().map(|&v| Vec3::from_array(v)).collect())
            .unwrap_or_default()
    }

    /// Inside an oriented box: centre `c`, unit axes with half extents.
    fn inside(p: DVec3, c: DVec3, axes: [(DVec3, f64); 3]) -> bool {
        axes.iter().all(|(a, h)| (p - c).dot(*a).abs() < *h)
    }

    #[test]
    fn every_fifth_set_is_lit() {
        let lit: Vec<f64> = (0..12)
            .map(|k| k as f64 * FRAME_SPACING)
            .filter(|&s| set_lit(s))
            .collect();
        assert_eq!(lit, vec![0.0, 20.0, 40.0]);
    }

    #[test]
    fn the_lamps_alternate_on_the_sets_they_snap_to() {
        // 14 m snapped to the 4 m sets: 0, 16 (14 → 16), 28, 44 (42 → 44), 56.
        assert_eq!(lamp_side_at(0.0), Some(-1.0));
        assert_eq!(lamp_side_at(16.0), Some(1.0));
        assert_eq!(lamp_side_at(28.0), Some(-1.0));
        assert_eq!(lamp_side_at(44.0), Some(1.0));
        assert_eq!(lamp_side_at(4.0), None);
        assert_eq!(lamp_side_at(20.0), None);
    }

    /// `lamp_side_at` agrees with where `track::build_lamps` really hangs the lamps on sets.
    #[test]
    fn the_lamp_rule_matches_the_lamps() {
        let mut track = Track::new();
        let mut planner = Planner::new(7, PlanParams::default());
        planner.plan_to(&mut track, 200.0);
        planner.extend_to(&mut track, 3000.0);
        let space = *planner.space();
        let opens = Opens::plain(&space);
        let offset = WorldOffset(DVec3::ZERO);
        let (mut lamps, mut bare) = (0, 0);
        let mut s = 100.0;
        while s < 2800.0 {
            s += FRAME_SPACING;
            let Some(seg) = track.segment_at(s) else {
                continue;
            };
            if !set_stands(seg, s, None, None, &opens) {
                continue;
            }
            let (_, _, lights) = super::super::track::build_lamps(
                seg,
                s - 0.5,
                s + 0.5,
                None,
                None,
                &opens,
                &offset,
            );
            let f = seg.eval(s);
            let (right, _) = level_basis(f.tangent);
            // A lamp on a set's post has its light 0.6 m in from a 0.22 m housing on the post's
            // inner face (|x| ≈ 0.93 m); a hall's lamp post stands nearer the middle (≈ 0.35 m)
            // and is not on the set, so it is left out.
            let real = lights
                .iter()
                .map(|p| (p.as_dvec3() - f.pos).dot(right))
                .find(|x| x.abs() > 0.6)
                .map(f64::signum);
            assert_eq!(real, lamp_side_at(s), "set at {s}");
            if real.is_some() {
                lamps += 1;
            } else {
                bare += 1;
            }
        }
        assert!(lamps >= 5 && bare >= 5, "{lamps} lamp sets, {bare} bare");
    }

    /// Every fifth timbered set over a few kilometres gets its string, the others none: about
    /// 100 bulbs from the ground over the cap and back, finite; no bulb inside a post, the cap,
    /// a knee brace, a girt or a wall lamp housing, and the wire only tucked into the joints.
    #[test]
    fn lit_sets_wear_lights_that_clear_their_timbers() {
        let mut track = Track::new();
        let mut planner = Planner::new(7, PlanParams::default());
        planner.plan_to(&mut track, 200.0);
        planner.extend_to(&mut track, 3000.0);
        let space = *planner.space();
        let opens = Opens::plain(&space);
        let offset = WorldOffset(DVec3::ZERO);
        let floor = -0.6;
        let mut sets = 0;
        let mut s = 100.0;
        while s < 2800.0 && sets < 40 {
            s += FRAME_SPACING;
            let Some(seg) = track.segment_at(s) else {
                continue;
            };
            if !set_stands(seg, s, None, None, &opens) {
                continue;
            }
            if !set_lit(s) {
                // An unlit set gets nothing.
                assert!(
                    build_set_lights(seg, s - 0.5, s + 0.5, None, None, &opens, floor, &offset)
                        .is_none(),
                    "unlit set at {s} has lights"
                );
                continue;
            }
            sets += 1;
            let m = build_set_lights(seg, s - 0.5, s + 0.5, None, None, &opens, floor, &offset)
                .expect("a set has lights");
            assert!(
                (70..=130).contains(&m.bulb_count),
                "set at {s}: {} bulbs",
                m.bulb_count
            );
            let wire = positions(&m.wire);
            let pts: Vec<Vec3> = m.bulbs.iter().flat_map(positions).collect();
            assert!(wire.iter().chain(&pts).all(|p| p.is_finite()));
            // The set's timbers (frames.rs) as boxes, a hair smaller than nominal.
            let f = seg.eval(s);
            let (right, up) = level_basis(f.tangent);
            let fwd = right.cross(up).normalize();
            // (`fwd` is level along the track, either way: the boxes are symmetric.)
            let t = TIMBER * 0.5 - 0.001;
            let cap_bottom = FRAME_CAP_Y - TIMBER * 0.5;
            let mut boxes = vec![(
                f.pos + up * FRAME_CAP_Y,
                [(right, FRAME_POST_X + t), (up, t), (fwd, t)],
            )];
            for side in [-1.0f64, 1.0] {
                let x = side * FRAME_POST_X;
                // Post (down to well below any floor).
                boxes.push((
                    f.pos + right * x + up * ((cap_bottom - 3.0) * 0.5),
                    [(right, t), (up, (cap_bottom + 3.0) * 0.5), (fwd, t)],
                ));
                // Knee brace: 0.6 m legs at 45°, 0.2 deep, 0.15 wide, buried 0.1 at each end.
                let x_face = side * (FRAME_POST_X - TIMBER * 0.5);
                let p = f.pos + right * x_face + up * (cap_bottom - BRACE_LEG);
                let q = f.pos + right * (x_face - side * BRACE_LEG) + up * cap_bottom;
                let d = (q - p).normalize();
                let n = d.cross(fwd).normalize();
                boxes.push((
                    (p + q) * 0.5,
                    [(d, (q - p).length() * 0.5 + 0.1), (n, 0.1), (fwd, 0.075)],
                ));
                // Girts: 0.2 square along the track from the posts' faces to the next and the
                // previous set's, under the cap.
                boxes.push((
                    f.pos + right * x + up * (cap_bottom - 0.1),
                    [(right, 0.1), (up, 0.1), (fwd, FRAME_SPACING)],
                ));
                // A wall lamp housing on the inner face: 0.26 along the track, 0.32 tall,
                // 0.22 out.
                if lamp_side_at(s) == Some(side) {
                    boxes.push((
                        f.pos + right * (x - side * (t + 0.11)) + up * LAMP_HEIGHT,
                        [(right, 0.11), (up, 0.16), (fwd, 0.13)],
                    ));
                }
            }
            // The wire never goes into the cap, nor into a post below the 3 cm under the cap
            // where the cap's spiral tucks between the cap and the post's top; it may tuck
            // behind a knee brace or a girt end.
            for p in &wire {
                let p = p.as_dvec3();
                assert!(
                    !inside(p, boxes[0].0, boxes[0].1),
                    "set at {s}: wire vertex {p} in the cap"
                );
                for side in [-1.0f64, 1.0] {
                    let top = cap_bottom - 0.03;
                    let c = f.pos + right * (side * FRAME_POST_X) + up * ((top - 3.0) * 0.5);
                    let axes = [(right, t), (up, (top + 3.0) * 0.5), (fwd, t)];
                    assert!(!inside(p, c, axes), "set at {s}: wire vertex {p} in a post");
                }
            }
            // No bulb anywhere in any timber or lamp.
            for p in &pts {
                let p = p.as_dvec3();
                for (c, axes) in &boxes {
                    assert!(
                        !inside(p, *c, *axes),
                        "set at {s}: bulb vertex {p} in a timber"
                    );
                }
            }
        }
        assert!(sets >= 10, "only {sets} sets checked");
    }
}
