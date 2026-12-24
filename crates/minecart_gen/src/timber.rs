//! Mine timber as geometry (round W1b): the beams of the structures that hold the track, as a
//! list any drawer can use. The game draws them with its hewn-timber mesh and palette
//! (`minecart::plugins::timber`), the headless pictures paint them into a snapshot
//! (`crate::replay`), and the tests ask where their feet are. The trestle bent and the
//! stringers were the game crate's (R10); they are here unchanged so every new support is
//! built from the same stock, sizes and joints.
//!
//! Bevy-free (SPEC §14).

use glam::DVec3;

use crate::density::level_basis;
use crate::track::Frame;

/// Cart gauge half-width `b` (SPEC §16), the rail's height and the tie's thickness, metres.
pub const GAUGE_HALF: f64 = 0.45;
pub const RAIL_HEIGHT: f64 = 0.12;
pub const TIE_THICKNESS: f64 = 0.08;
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
/// The X brace's stock: lighter than the posts.
pub const BRACE_W: f64 = 0.2;
pub const BRACE_H: f64 = 0.12;
/// A stringer's width (its height is [`TIMBER`]).
pub const STRINGER_W: f64 = 0.26;

/// A beam whose key ends in this is not timber but a rail's steel (a rail nobody rides, laid
/// to be looked at: the test yard's stacked trestle).
pub const STEEL_KEY: u64 = u64::MAX;

/// One square-sawn beam from `a` to `b`, `w` wide and `h` tall about `up`. `key` picks its
/// colour from the ties' palette (the drawer's business).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beam {
    pub a: DVec3,
    pub b: DVec3,
    pub up: DVec3,
    pub w: f64,
    pub h: f64,
    pub key: (u64, u64, u64),
}

impl Beam {
    pub fn len(&self) -> f64 {
        self.a.distance(self.b)
    }

    pub fn is_empty(&self) -> bool {
        self.len() < 0.01
    }
}

/// Where a bent's two posts end (left, right): each plumb under its end of the cap (which
/// tilts with the bank and the grade), [`FOOT_SINK`] under the ground found under itself.
/// `ground(x)` is the ground height at the lateral offset `x` (level frame, + right), metres
/// along the level up from the rail plane (negative: below). `None` when the ground under the
/// rail centre is too close for a bent at all. A hall's floor steps by a lattice cell (0.8 m)
/// from one foot to the other and more at a mouth, so one height for both feet left one of
/// them in the air (R10 review).
pub fn bent_feet(f: &Frame, ground: &dyn Fn(f64) -> f64) -> Option<[DVec3; 2]> {
    bent_feet_along(f, level_basis(f.tangent).1, ground)
}

/// Level to the right of a track that runs along `tangent`, and plumb up: what everything
/// that stands on the ground stands by, however steep the track over it.
pub fn plumb_basis(tangent: DVec3) -> (DVec3, DVec3) {
    (level_basis(tangent).0, DVec3::Y)
}

/// [`bent_feet`] with the ground's heights measured along `up` (plumb, for the catalogue's
/// supports: over a steep track the ground square to it is not the ground under it).
pub fn bent_feet_along(f: &Frame, up: DVec3, ground: &dyn Fn(f64) -> f64) -> Option<[DVec3; 2]> {
    let right = level_basis(f.tangent).0;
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
/// `x`, metres along the level up (negative: below the rail plane). Returns the beams and the
/// post height under the rail centre (no beams and 0 when the ground is too close for a bent).
pub fn bent(f: &Frame, ground: &dyn Fn(f64) -> f64, key: (u64, u64)) -> (Vec<Beam>, f64) {
    bent_along(f, level_basis(f.tangent).1, ground, key)
}

/// [`bent`] with the ground's heights measured along `up`, as [`bent_feet_along`].
pub fn bent_along(
    f: &Frame,
    up: DVec3,
    ground: &dyn Fn(f64) -> f64,
    key: (u64, u64),
) -> (Vec<Beam>, f64) {
    let right = level_basis(f.tangent).0;
    // Across the bent's own plane, for what lies in front of it.
    let along = right.cross(up) * -1.0;
    let (seg, k) = key;
    let mut out = Vec::new();
    let Some(feet) = bent_feet_along(f, up, ground) else {
        return (out, 0.0);
    };
    // The cap runs across under the tie undersides (in the banked frame, so it meets the ties).
    let cap_c = f.pos + f.up * (TIE_UNDERSIDE - TIMBER * 0.5);
    out.push(Beam {
        a: cap_c - f.right * CAP_HALF,
        b: cap_c + f.right * CAP_HALF,
        up: f.up,
        w: TIMBER,
        h: TIMBER,
        key: (seg, k, 1),
    });
    // Posts: from the cap's underside at ±POST_X plumb down to the ground.
    let cap_bottom = TIE_UNDERSIDE - TIMBER;
    let ground = ground(0.0);
    let height = (cap_bottom - ground).max(0.0);
    for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
        let top = f.pos + f.right * (side * POST_X) + f.up * cap_bottom + f.up * (TIMBER * 0.3);
        out.push(Beam {
            a: top,
            b: feet[i],
            up: right,
            w: TIMBER,
            h: TIMBER,
            key: (seg, k, 3 + i as u64),
        });
    }
    // The point of post `i` at the height `y` (level up from the rail plane).
    let on_post =
        |i: usize, y: f64| feet[i] + DVec3::Y * ((y - (feet[i] - f.pos).dot(up)) / up.y.max(0.5));
    if height > 1.0 {
        // A sill across the feet, on the ground of the lower one.
        let foot_y = |p: DVec3| (p - f.pos).dot(up) + FOOT_SINK;
        let sill_y = foot_y(feet[0]).min(foot_y(feet[1])) + TIMBER * 0.5;
        out.push(Beam {
            a: on_post(0, sill_y) - right * TIMBER,
            b: on_post(1, sill_y) + right * TIMBER,
            up,
            w: TIMBER,
            h: TIMBER,
            key: (seg, k, 5),
        });
    }
    if height > 1.8 {
        // An X brace between the posts, lighter stock, one diagonal a little in front of the
        // other so they do not pass through each other.
        let y_hi = cap_bottom - 0.25;
        let y_lo = ground + 0.35;
        for (i, dir) in [-1.0f64, 1.0].into_iter().enumerate() {
            let (hi, lo) = if dir < 0.0 { (0, 1) } else { (1, 0) };
            out.push(Beam {
                a: on_post(hi, y_hi) - right * (0.05 * dir) + along * (0.18 * dir),
                b: on_post(lo, y_lo) + right * (0.05 * dir) + along * (0.18 * dir),
                up: along,
                w: BRACE_W,
                h: BRACE_H,
                key: (seg, k, 7 + i as u64),
            });
        }
    }
    (out, height)
}

/// Stringers: two beams along the track under each rail between two frames (the track
/// between bents, or from a ballast end out to a pit lip), their tops at the tie undersides.
pub fn stringers(f0: &Frame, f1: &Frame, key: (u64, u64)) -> [Beam; 2] {
    let (seg, k) = key;
    let mut i = 0u64;
    [-1.0f64, 1.0].map(|side| {
        let y = TIE_UNDERSIDE - TIMBER * 0.5;
        let beam = Beam {
            a: f0.pos + f0.right * (side * GAUGE_HALF) + f0.up * y,
            b: f1.pos + f1.right * (side * GAUGE_HALF) + f1.up * y,
            up: f0.up,
            w: STRINGER_W,
            h: TIMBER,
            key: (seg, k, 11 + i),
        };
        i += 1;
        beam
    })
}
