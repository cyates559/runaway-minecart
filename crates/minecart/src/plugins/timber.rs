//! Mine timber (R10, user 2026-12-16: "square-sawn 0.3 m timbers"): the primitives every
//! timber structure is built from, as flat-shaded boxes in world space. Trestle bents carry
//! the track where the ground drops away (a cavern, a pit lip), stringers on cribs carry it
//! where the grade or the bank takes the ballast away, and tunnel frames line timbered
//! stretches. Everything
//! here is geometry only: nothing collides, nothing is simulated. Every piece is drawn as the
//! ties are (R10 fix, user 2026-12-17: "render the wood frame pieces the same way as we are
//! the railroad ties"): the ties' palette and per-piece jitter, rough-hewn faces.

use bevy::prelude::*;
use glam::DVec3;
use minecart_gen::track::Frame;

use super::meshes::{jitter, FlatMesh};
use super::track::{level_basis, GAUGE_HALF, RAIL_HEIGHT, TIE_THICKNESS};
use super::world::WorldOffset;

/// Side of a square-sawn timber, metres.
pub const TIMBER: f64 = 0.3;
/// Crib timbers are lighter stock (stacked blocking under a rail).
pub const CRIB_TIMBER: f64 = 0.2;
/// Height of the tie undersides below the rail plane: the top of every cap and stringer.
pub const TIE_UNDERSIDE: f64 = -RAIL_HEIGHT - TIE_THICKNESS;
/// How far a post's foot is sunk into the ground, so the lattice's ±0.4 m never leaves it
/// floating.
pub const FOOT_SINK: f64 = 0.6;
/// Lateral stance of a bent's posts (user, 2026-12-17: "the trestle should be wider";
/// 2026-12-18: "trestle posts should probably go straight up, not at an angle", so the posts
/// are plumb, where they leaned out 0.12 m per metre of height before).
pub const POST_X: f64 = 1.2;
/// Half the cap's length: to the posts' outer faces (2.7 m across); the lamp posts stand on
/// its ends.
pub const CAP_HALF: f64 = POST_X + TIMBER * 0.5;
/// A crib's courses run this far down past the probed ground, so the lattice's dips never
/// leave one floating.
pub const CRIB_SINK: f64 = 0.3;
/// The thinnest the shim under a stringer gets.
const SHIM_MIN: f64 = 0.06;

/// The ties' wood (L1's hewn-plank palette, shared by every timber since the R10 fix pane,
/// user 2026-12-17: "give it the same texture"): a per-piece brightness and warmth jitter.
pub fn timber_color(a: u64, b: u64, c: u64) -> Color {
    let base = 0.38 + 0.09 * jitter(a, b, c);
    let warm = 0.72 + 0.06 * jitter(a, b, c + 1);
    Color::srgb(base, base * warm, base * 0.5)
}

/// Facet brightness jitter on a hewn timber's faces (the ties' 0.04).
const TIMBER_FACET_JITTER: f32 = 0.04;
/// Relief of the hewn faces as a fraction of the stock's smaller side (2 cm on a 0.3 m timber).
const TIMBER_RELIEF: f64 = 0.07;

/// A deterministic seed for a beam's hewn faces from its two end points (world coordinates
/// at 2 cm, so a rebuilt chunk draws the same timber).
fn beam_seed(a: DVec3, b: DVec3) -> (u64, u64) {
    let q = |v: f64| (v * 50.0).round() as i64 as u64;
    let h = |p: DVec3| {
        q(p.x).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ q(p.y).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
            ^ q(p.z).wrapping_mul(0x1656_67B1_9E37_79F9)
    };
    (h(a), h(b))
}

/// A square-sawn beam from `a` to `b`, `w` wide (along `side`) and `h` tall (along the
/// beam's own up, derived from `up`), with hewn faces. Nothing is drawn for a beam shorter
/// than a centimetre.
#[allow(clippy::too_many_arguments)]
pub fn beam(
    m: &mut FlatMesh,
    offset: &WorldOffset,
    a: DVec3,
    b: DVec3,
    up: DVec3,
    w: f64,
    h: f64,
    color: Color,
) {
    let axis = b - a;
    let len = axis.length();
    if len < 0.01 {
        return;
    }
    let axis = axis / len;
    let mut side = axis.cross(up);
    if side.length_squared() < 1e-6 {
        side = axis.cross(DVec3::X);
    }
    let side = side.normalize();
    let up2 = side.cross(axis).normalize();
    m.hewn_beam(
        offset.render((a + b) * 0.5),
        side.as_vec3() * (w * 0.5) as f32,
        up2.as_vec3() * (h * 0.5) as f32,
        axis.as_vec3() * (len * 0.5) as f32,
        color,
        (w.min(h) * TIMBER_RELIEF) as f32,
        TIMBER_FACET_JITTER,
        beam_seed(a, b),
    );
}

/// Where a bent's two posts end (left, right): each plumb under its end of the cap (which
/// tilts with the bank and the grade), [`FOOT_SINK`] under the ground found under itself.
/// `ground(x)` is the ground height at the lateral offset `x` (level frame, + right), metres
/// along the level up from the rail plane (negative: below). `None` when the ground under the
/// rail centre is too close for a bent at all. A hall's floor steps by a lattice cell (0.8 m)
/// from one foot to the other and more at a mouth, so one height for both feet left one of
/// them in the air (R10 review).
pub fn bent_feet(f: &Frame, ground: &dyn Fn(f64) -> f64) -> Option<[DVec3; 2]> {
    let (right, up) = level_basis(f.tangent);
    let cap_bottom = TIE_UNDERSIDE - TIMBER;
    let height = cap_bottom - ground(0.0);
    if height < 0.15 {
        return None;
    }
    Some([-1.0f64, 1.0].map(|side| {
        let top = f.right * (side * POST_X) + f.up * cap_bottom;
        let (x, y) = (top.dot(right), top.dot(up));
        // Never above the cap (a wall beside a mouth): the post is then a stub in the rock.
        let g = ground(x).min(y - 0.15);
        f.pos + top - DVec3::Y * ((y - (g - FOOT_SINK)) / up.y.max(0.5))
    }))
}

/// A trestle bent under the track at the frame `f`: a cap across under the ties, two plumb
/// posts down to the ground under each ([`bent_feet`]), a sill between the feet, and an X brace
/// between the posts when they are tall. `ground(x)` is the ground height at the lateral offset
/// `x`, metres along the level up (negative: below the rail plane). Returns the post height
/// under the rail centre (0 when the ground is too close for a bent at all).
pub fn bent(
    m: &mut FlatMesh,
    offset: &WorldOffset,
    f: &Frame,
    ground: &dyn Fn(f64) -> f64,
    key: (u64, u64),
) -> f64 {
    let (right, up) = level_basis(f.tangent);
    let (seg, k) = key;
    let color = timber_color(seg, k, 1);
    let Some(feet) = bent_feet(f, ground) else {
        return 0.0;
    };
    // The cap runs across under the tie undersides (in the banked frame, so it meets the ties).
    let cap_c = f.pos + f.up * (TIE_UNDERSIDE - TIMBER * 0.5);
    beam(
        m,
        offset,
        cap_c - f.right * CAP_HALF,
        cap_c + f.right * CAP_HALF,
        f.up,
        TIMBER,
        TIMBER,
        color,
    );
    // Posts: from the cap's underside at ±POST_X plumb down to the ground.
    let cap_bottom = TIE_UNDERSIDE - TIMBER;
    let ground = ground(0.0);
    let height = (cap_bottom - ground).max(0.0);
    for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
        let top = f.pos + f.right * (side * POST_X) + f.up * cap_bottom + f.up * (TIMBER * 0.3);
        beam(
            m,
            offset,
            top,
            feet[i],
            right,
            TIMBER,
            TIMBER,
            timber_color(seg, k, 3 + i as u64),
        );
    }
    // The point of post `i` at the height `y` (level up from the rail plane).
    let on_post =
        |i: usize, y: f64| feet[i] + DVec3::Y * ((y - (feet[i] - f.pos).dot(up)) / up.y.max(0.5));
    if height > 1.0 {
        // A sill across the feet, on the ground of the lower one.
        let foot_y = |p: DVec3| (p - f.pos).dot(up) + FOOT_SINK;
        let sill_y = foot_y(feet[0]).min(foot_y(feet[1])) + TIMBER * 0.5;
        let a = on_post(0, sill_y) - right * TIMBER;
        let b = on_post(1, sill_y) + right * TIMBER;
        beam(m, offset, a, b, up, TIMBER, TIMBER, timber_color(seg, k, 5));
    }
    if height > 1.8 {
        // An X brace between the posts, lighter stock, one diagonal a little in front of the
        // other so they do not pass through each other.
        let y_hi = cap_bottom - 0.25;
        let y_lo = ground + 0.35;
        for (i, dir) in [-1.0f64, 1.0].into_iter().enumerate() {
            let (hi, lo) = if dir < 0.0 { (0, 1) } else { (1, 0) };
            let a = on_post(hi, y_hi) - right * (0.05 * dir) + f.tangent * (0.18 * dir);
            let b = on_post(lo, y_lo) + right * (0.05 * dir) + f.tangent * (0.18 * dir);
            beam(
                m,
                offset,
                a,
                b,
                f.tangent,
                0.2,
                0.12,
                timber_color(seg, k, 7 + i as u64),
            );
        }
    }
    height
}

/// Stringers: two beams along the track under each rail between two frames (the track
/// between bents, or from a ballast end out to a pit lip), their tops at the tie undersides.
pub fn stringers(m: &mut FlatMesh, offset: &WorldOffset, f0: &Frame, f1: &Frame, key: (u64, u64)) {
    let (seg, k) = key;
    for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
        let y = TIE_UNDERSIDE - TIMBER * 0.5;
        let a = f0.pos + f0.right * (side * GAUGE_HALF) + f0.up * y;
        let b = f1.pos + f1.right * (side * GAUGE_HALF) + f1.up * y;
        beam(
            m,
            offset,
            a,
            b,
            f0.up,
            0.26,
            TIMBER,
            timber_color(seg, k, 11 + i as u64),
        );
    }
}

/// A crib of stacked blocking under a stringer (R10 fix, user 2026-12-17: timber on every
/// grade over 4° and bank over 12°): under the stringer's underside at the rail's lateral
/// offset `x_rail` in the banked frame `f` a shim cut to the stringer's tilt (its top the
/// tilted plane, its underside level: the top course "cut to the tie plane"), then level
/// courses of [`CRIB_TIMBER`] stock, alternating along and across the track, down to the
/// ground at `ground` (metres along the level up from the rail plane) and [`CRIB_SINK`] past.
pub fn crib_under(
    m: &mut FlatMesh,
    offset: &WorldOffset,
    f: &Frame,
    x_rail: f64,
    ground: f64,
    key: (u64, u64),
) {
    let (right, up) = level_basis(f.tangent);
    let along = (f.tangent - up * f.tangent.dot(up)).normalize_or_zero();
    let along = if along == DVec3::ZERO {
        f.tangent
    } else {
        along
    };
    let (seg, k) = key;
    // The stringer's underside under the rail.
    let under = f.pos + f.right * x_rail + f.up * (TIE_UNDERSIDE - TIMBER);
    let h = |p: DVec3| (p - f.pos).dot(up);
    let tops = [
        under - f.right * 0.13 - f.tangent * 0.45,
        under + f.right * 0.13 - f.tangent * 0.45,
        under + f.right * 0.13 + f.tangent * 0.45,
        under - f.right * 0.13 + f.tangent * 0.45,
    ];
    let y_shim = tops.iter().map(|p| h(*p)).fold(f64::INFINITY, f64::min) - SHIM_MIN;
    let bottoms = tops.map(|p| p - up * (h(p) - y_shim));
    m.hexahedron(
        bottoms.map(|p| offset.render(p)),
        tops.map(|p| offset.render(p)),
        timber_color(seg, k, 19),
        false,
        false,
    );
    // Level courses from the shim's underside down into the ground.
    let foot = f.pos + right * (under - f.pos).dot(right);
    let layers = (((y_shim - ground + CRIB_SINK) / CRIB_TIMBER).ceil() as usize).max(1);
    for layer in 0..layers {
        let centre = foot + up * (y_shim - CRIB_TIMBER * (layer as f64 + 0.5));
        let color = timber_color(seg, k, 20 + layer as u64);
        if layer % 2 == 0 {
            // Along the track: two timbers either side of the rail.
            for side in [-1.0f64, 1.0] {
                let c = centre + right * (side * 0.32);
                beam(
                    m,
                    offset,
                    c - along * 0.6,
                    c + along * 0.6,
                    up,
                    CRIB_TIMBER,
                    CRIB_TIMBER,
                    color,
                );
            }
        } else {
            for side in [-1.0f64, 1.0] {
                let c = centre + along * (side * 0.32);
                beam(
                    m,
                    offset,
                    c - right * 0.52,
                    c + right * 0.52,
                    up,
                    CRIB_TIMBER,
                    CRIB_TIMBER,
                    color,
                );
            }
        }
    }
}
