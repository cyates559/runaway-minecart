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
use super::track::level_basis;
use super::world::WorldOffset;

#[cfg(test)]
pub use minecart_gen::timber::bent_feet;
pub use minecart_gen::timber::{CAP_HALF, CRIB_TIMBER, FOOT_SINK, TIE_UNDERSIDE, TIMBER};

/// A crib's courses run this far down past the probed ground, so the lattice's dips never
/// leave one floating.
pub const CRIB_SINK: f64 = 0.3;
/// The thinnest the shim under a stringer gets.
pub const SHIM_MIN: f64 = 0.06;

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
    #[cfg(test)]
    drawn::note(a, b, up, w, h);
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

/// Draw beams of `minecart_gen::timber` as the ties are drawn: hewn faces, the ties' palette
/// by each beam's key.
pub fn draw_beams(m: &mut FlatMesh, offset: &WorldOffset, beams: &[minecart_gen::timber::Beam]) {
    for b in beams {
        let (k0, k1, k2) = b.key;
        beam(
            m,
            offset,
            b.a,
            b.b,
            b.up,
            b.w,
            b.h,
            if k2 == minecart_gen::timber::STEEL_KEY {
                super::track::steel_shade(0.42, k0, k1, 3)
            } else {
                timber_color(k0, k1, k2)
            },
        );
    }
}

/// Fresh wood, where a timber broke.
const BROKEN_WOOD: [f32; 3] = [0.62, 0.48, 0.31];

/// The splinters at the broken ends of timbers (the sketches the user picked from,
/// `splinters` in `scripts/obstacle-sketch.py`): three spikes on from each, of fresh wood.
pub fn draw_broken(m: &mut FlatMesh, offset: &WorldOffset, ends: &[minecart_gen::bite::BrokenEnd]) {
    const N: usize = 3;
    for e in ends {
        #[cfg(test)]
        drawn::note_as(drawn::BROKEN, e.at, e.at + e.dir * 0.05, e.up, 0.1, 0.1);
        let j = |a: u64, k: usize| jitter(e.seed, a, k as u64) as f64;
        for k in 0..N {
            let u0 = -1.0 + 2.0 * k as f64 / N as f64;
            let u1 = u0 + 2.0 / N as f64;
            let base = [(u0, -1.0), (u1, -1.0), (u1, 1.0), (u0, 1.0)]
                .map(|(u, v)| e.at + e.across * u + e.up * v);
            let tip = e.at
                + e.dir * (e.long * (0.35 + 0.65 * j(1, k).abs()))
                + e.across * ((u0 + u1) * 0.5 + 0.3 * j(2, k))
                + e.up * (0.6 * j(3, k));
            let shade = 1.0 + 0.08 * j(4, k) as f32;
            let c = BROKEN_WOOD.map(|v| v * shade);
            let color = Color::srgb(c[0], c[1], c[2]);
            let mid = (base.iter().sum::<DVec3>() / 4.0 + tip) * 0.5;
            for i in 0..4 {
                let (a, b) = (base[i], base[(i + 1) % 4]);
                let face = (a + b + tip) / 3.0;
                m.tri(
                    offset.render(a),
                    offset.render(b),
                    offset.render(tip),
                    color,
                    offset.render(face + (face - mid) * 10.0),
                );
            }
        }
    }
}

/// The corners of everything a mesh draws, to look for a timber in ([`is_drawn`]).
#[cfg(test)]
pub fn corners(mesh: &Mesh) -> std::collections::HashSet<[u32; 3]> {
    use bevy::mesh::VertexAttributeValues::Float32x3;
    match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(Float32x3(p)) => p.iter().map(|p| p.map(f32::to_bits)).collect(),
        _ => Default::default(),
    }
}

/// Whether a mesh with these [`corners`] holds this very timber, every corner of it.
#[cfg(test)]
pub fn is_drawn(
    all: &std::collections::HashSet<[u32; 3]>,
    offset: &WorldOffset,
    b: &minecart_gen::timber::Beam,
) -> bool {
    let mut one = FlatMesh::new();
    draw_beams(&mut one, offset, &[*b]);
    let one = corners(&one.build());
    !one.is_empty() && one.is_subset(all)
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

/// Every beam drawn on this thread while a list is open, for the fault hunt: it looks at the
/// timbers the game draws, whichever code built them.
#[cfg(test)]
pub mod drawn {
    use glam::DVec3;
    use minecart_gen::timber::Beam;
    use std::cell::RefCell;

    thread_local! {
        static LIST: RefCell<Option<Vec<(&'static str, Beam)>>> = const { RefCell::new(None) };
        static PART: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
    }

    /// The name the broken ends of timbers are listed under (no timbers: each marks a place
    /// where one was snapped on purpose).
    pub const BROKEN: &str = "broken ends";

    /// The beams drawn from here on belong to this mesh of the chunk.
    pub fn part(name: &'static str) {
        PART.set(name);
    }

    /// A box that is no timber, listed with the mesh `part` (a wall lamp's housing).
    pub fn note_as(part: &'static str, a: DVec3, b: DVec3, up: DVec3, w: f64, h: f64) {
        let was = PART.replace(part);
        note(a, b, up, w, h);
        PART.set(was);
    }

    pub(super) fn note(a: DVec3, b: DVec3, up: DVec3, w: f64, h: f64) {
        LIST.with_borrow_mut(|list| {
            if let Some(list) = list {
                let key = (list.len() as u64, 0, 0);
                list.push((
                    PART.get(),
                    Beam {
                        a,
                        b,
                        up,
                        w,
                        h,
                        key,
                    },
                ));
            }
        });
    }

    /// What `draw` draws, and the beams among it, each with its mesh's name.
    pub fn listed<T>(draw: impl FnOnce() -> T) -> (T, Vec<(&'static str, Beam)>) {
        LIST.set(Some(Vec::new()));
        let out = draw();
        (out, LIST.take().unwrap_or_default())
    }
}
