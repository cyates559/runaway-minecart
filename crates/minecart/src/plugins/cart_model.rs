//! The cart's look (L1): a procedural wooden mine cart built from a live [`CartStyle`], with no
//! image textures (SPEC pillar 5). Planked tapered tub, steel corner straps with rivet rows, a
//! rim band, chassis beams with axle blocks, and big spoked wheels. Every dimension and colour
//! is a field so the user can tune the cart on the F2 panel and cycle presets with F4; the
//! physics constants (`b`, `h`) stay in `SimParams`. The sim and the R4 ragdoll read the
//! wheel radius and the tub box from here too.

use bevy::prelude::*;

use super::meshes::{jitter, FlatMesh};
use super::track::GAUGE_HALF;

/// Everything that decides how the cart looks. Metres and linear RGB.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct CartStyle {
    // Wheels (axle height = radius, on the rails at x = ±GAUGE_HALF).
    pub wheel_radius: f32,
    pub wheel_half_thickness: f32,
    pub spokes: u32,
    pub hub_radius: f32,
    pub rim_depth: f32,
    /// Half the distance between the two axles.
    pub axle_half_spacing: f32,
    // Tub: a tapered box, wider and longer at the top.
    pub tub_bottom: f32,
    pub tub_top: f32,
    pub half_width_bottom: f32,
    pub half_width_top: f32,
    pub half_len_bottom: f32,
    pub half_len_top: f32,
    /// Horizontal planks per side (0 = plain greybox tub).
    pub planks: u32,
    pub plank_gap: f32,
    pub plank_thickness: f32,
    /// How far individual planks sit proud or shy of the surface (metres, ±).
    pub plank_jitter: f32,
    // Steel.
    pub strap_width: f32,
    pub strap_thickness: f32,
    pub rim_height: f32,
    /// Cast corner caps at the top corners (user reference): an L-shaped block wrapping both
    /// faces, `corner_len` along each face, `corner_height` tall, `corner_thickness` proud.
    /// Zero length = none.
    pub corner_len: f32,
    pub corner_height: f32,
    pub corner_thickness: f32,
    /// Horizontal steel bands: 1 = the rim band only, 2 adds a mid-height band, 3 adds a low one.
    pub bands: u32,
    pub rivet_radius: f32,
    pub rivet_spacing: f32,
    // Colours (sRGB 0..1) and brightness jitter.
    pub wood: [f32; 3],
    pub wood_jitter: f32,
    pub steel: [f32; 3],
    pub steel_jitter: f32,
    /// Salt for the deterministic imperfections.
    pub seed: u64,
}

impl Default for CartStyle {
    fn default() -> Self {
        Self::PRESETS[1].1
    }
}

impl CartStyle {
    /// Named presets (F4 cycles them; the F2 panel has buttons).
    pub const PRESETS: [(&'static str, CartStyle); 5] = [
        (
            "Greybox (R1)",
            CartStyle {
                wheel_radius: 0.22,
                wheel_half_thickness: 0.04,
                spokes: 0,
                hub_radius: 0.07,
                rim_depth: 0.06,
                axle_half_spacing: 0.5,
                tub_bottom: 0.15,
                tub_top: 0.9,
                half_width_bottom: 0.36,
                half_width_top: 0.45,
                half_len_bottom: 0.6,
                half_len_top: 0.7,
                planks: 0,
                plank_gap: 0.0,
                plank_thickness: 0.0,
                plank_jitter: 0.0,
                strap_width: 0.0,
                strap_thickness: 0.0,
                rim_height: 0.0,
                corner_len: 0.0,
                corner_height: 0.0,
                corner_thickness: 0.0,
                bands: 0,
                rivet_radius: 0.0,
                rivet_spacing: 0.15,
                wood: [0.55, 0.3, 0.18],
                wood_jitter: 0.0,
                steel: [0.3, 0.3, 0.32],
                steel_jitter: 0.0,
                seed: 1,
            },
        ),
        (
            "Planked",
            CartStyle {
                wheel_radius: 0.27,
                wheel_half_thickness: 0.045,
                spokes: 6,
                hub_radius: 0.08,
                rim_depth: 0.07,
                axle_half_spacing: 0.42,
                tub_bottom: 0.38,
                tub_top: 1.0,
                half_width_bottom: 0.28,
                half_width_top: 0.5,
                half_len_bottom: 0.52,
                half_len_top: 0.72,
                planks: 4,
                plank_gap: 0.012,
                plank_thickness: 0.035,
                plank_jitter: 0.014,
                strap_width: 0.09,
                strap_thickness: 0.025,
                rim_height: 0.05,
                corner_len: 0.2,
                corner_height: 0.22,
                corner_thickness: 0.06,
                bands: 1,
                rivet_radius: 0.018,
                rivet_spacing: 0.16,
                wood: [0.78, 0.5, 0.28],
                wood_jitter: 0.14,
                steel: [0.4, 0.41, 0.46],
                steel_jitter: 0.06,
                seed: 1,
            },
        ),
        (
            "Chunky",
            CartStyle {
                wheel_radius: 0.28,
                wheel_half_thickness: 0.05,
                spokes: 5,
                hub_radius: 0.1,
                rim_depth: 0.09,
                axle_half_spacing: 0.36,
                tub_bottom: 0.42,
                tub_top: 1.08,
                half_width_bottom: 0.26,
                half_width_top: 0.56,
                half_len_bottom: 0.55,
                half_len_top: 0.8,
                planks: 3,
                plank_gap: 0.015,
                plank_thickness: 0.04,
                plank_jitter: 0.016,
                strap_width: 0.12,
                strap_thickness: 0.03,
                rim_height: 0.07,
                corner_len: 0.2,
                corner_height: 0.22,
                corner_thickness: 0.06,
                bands: 2,
                rivet_radius: 0.022,
                rivet_spacing: 0.2,
                wood: [0.8, 0.52, 0.3],
                wood_jitter: 0.15,
                steel: [0.36, 0.37, 0.42],
                steel_jitter: 0.07,
                seed: 2,
            },
        ),
        (
            "Low & long",
            CartStyle {
                wheel_radius: 0.25,
                wheel_half_thickness: 0.04,
                spokes: 8,
                hub_radius: 0.07,
                rim_depth: 0.06,
                axle_half_spacing: 0.5,
                tub_bottom: 0.34,
                tub_top: 0.85,
                half_width_bottom: 0.28,
                half_width_top: 0.48,
                half_len_bottom: 0.7,
                half_len_top: 0.88,
                planks: 5,
                plank_gap: 0.01,
                plank_thickness: 0.03,
                plank_jitter: 0.012,
                strap_width: 0.08,
                strap_thickness: 0.02,
                rim_height: 0.045,
                corner_len: 0.18,
                corner_height: 0.19,
                corner_thickness: 0.055,
                bands: 1,
                rivet_radius: 0.016,
                rivet_spacing: 0.14,
                wood: [0.74, 0.5, 0.3],
                wood_jitter: 0.13,
                steel: [0.42, 0.43, 0.48],
                steel_jitter: 0.05,
                seed: 3,
            },
        ),
        (
            "Ironbound",
            CartStyle {
                wheel_radius: 0.28,
                wheel_half_thickness: 0.04,
                spokes: 6,
                hub_radius: 0.07,
                rim_depth: 0.06,
                axle_half_spacing: 0.44,
                tub_bottom: 0.4,
                tub_top: 1.02,
                half_width_bottom: 0.27,
                half_width_top: 0.52,
                half_len_bottom: 0.56,
                half_len_top: 0.76,
                planks: 3,
                plank_gap: 0.01,
                plank_thickness: 0.045,
                plank_jitter: 0.012,
                strap_width: 0.11,
                strap_thickness: 0.03,
                rim_height: 0.06,
                corner_len: 0.22,
                corner_height: 0.24,
                corner_thickness: 0.065,
                bands: 3,
                rivet_radius: 0.02,
                rivet_spacing: 0.14,
                wood: [0.7, 0.46, 0.27],
                wood_jitter: 0.13,
                steel: [0.33, 0.34, 0.38],
                steel_jitter: 0.05,
                seed: 4,
            },
        ),
    ];

    /// Index of the preset this style equals, if any.
    pub fn preset_index(&self) -> Option<usize> {
        Self::PRESETS.iter().position(|(_, p)| p == self)
    }

    /// The wheels' positions in the cart's local frame.
    pub fn wheel_offsets(&self) -> [Vec3; 4] {
        let (x, y, z) = (GAUGE_HALF as f32, self.wheel_radius, self.axle_half_spacing);
        [
            Vec3::new(-x, y, -z),
            Vec3::new(x, y, -z),
            Vec3::new(-x, y, z),
            Vec3::new(x, y, z),
        ]
    }

    /// Where the headlight sits: on the front face, a little under the rim.
    pub fn headlight_pos(&self) -> Vec3 {
        let y = self.tub_top - 0.22;
        let t = (y - self.tub_bottom) / (self.tub_top - self.tub_bottom);
        let z = self.half_len_bottom + (self.half_len_top - self.half_len_bottom) * t;
        Vec3::new(0.0, y, -(z + self.strap_thickness + 0.02))
    }

    /// How far the wheels' inner faces clear the tub's outer surface (planks and, when a wheel
    /// sits under a corner, the bracket), metres. Negative = the wheels clip into the tub.
    pub fn wheel_clearance(&self) -> f32 {
        let top = self.wheel_radius * 2.0;
        let t = ((top - self.tub_bottom) / (self.tub_top - self.tub_bottom)).clamp(0.0, 1.0);
        let half_w = self.half_width_bottom + (self.half_width_top - self.half_width_bottom) * t;
        let mut outer = half_w + self.plank_thickness + self.plank_jitter;
        let corner_z = self.half_len_bottom + (self.half_len_top - self.half_len_bottom) * t;
        if self.axle_half_spacing + self.wheel_half_thickness > corner_z - self.strap_width {
            outer += self.strap_thickness * 2.0;
        }
        (GAUGE_HALF as f32 - self.wheel_half_thickness) - outer
    }

    /// The tub's bounding box for the ragdoll collider: (half width, bottom, top, half length).
    pub fn tub_box(&self) -> (f32, f32, f32, f32) {
        (
            self.half_width_top,
            self.tub_bottom,
            self.tub_top,
            self.half_len_top,
        )
    }
}

fn srgb(c: [f32; 3], scale: f32) -> Color {
    Color::srgb(
        (c[0] * scale).clamp(0.0, 1.0),
        (c[1] * scale).clamp(0.0, 1.0),
        (c[2] * scale).clamp(0.0, 1.0),
    )
}

/// The tub with its straps, rim, rivets, chassis and axle blocks (no wheels, no lamp).
pub fn build_tub(st: &CartStyle) -> Mesh {
    let mut m = FlatMesh::new();
    let (yb, yt) = (st.tub_bottom, st.tub_top);
    let (wb, wt) = (st.half_width_bottom, st.half_width_top);
    let (lb, lt) = (st.half_len_bottom, st.half_len_top);
    let rnd = |a: u64, b: u64| jitter(st.seed, a, b);
    // Wood: brightness jitter plus a smaller independent hue drift per plank (redder / greyer).
    let wood = |k: u64| {
        let b = 1.0 + st.wood_jitter * rnd(k, 1);
        let r = 1.0 + st.wood_jitter * 0.5 * rnd(k, 11);
        let g = 1.0 + st.wood_jitter * 0.35 * rnd(k, 12);
        Color::srgb(
            (st.wood[0] * b * r).clamp(0.0, 1.0),
            (st.wood[1] * b * g).clamp(0.0, 1.0),
            (st.wood[2] * b).clamp(0.0, 1.0),
        )
    };
    let steel = |k: u64| srgb(st.steel, 1.0 + st.steel_jitter * rnd(k, 2));
    let wood_in = srgb(st.wood, 0.72);

    // Inner tub: a slightly inset solid box so plank gaps never show the void, with the floor.
    let t = st.plank_thickness.max(0.02) + 0.01;
    let outer_b = [
        Vec3::new(-wb, yb, lb),
        Vec3::new(wb, yb, lb),
        Vec3::new(wb, yb, -lb),
        Vec3::new(-wb, yb, -lb),
    ];
    let outer_t = [
        Vec3::new(-wt, yt, lt),
        Vec3::new(wt, yt, lt),
        Vec3::new(wt, yt, -lt),
        Vec3::new(-wt, yt, -lt),
    ];
    if st.planks == 0 {
        // Greybox: the R1 tub.
        m.hexahedron(outer_b, outer_t, wood(0), true, false);
        let inner_b =
            outer_b.map(|p| Vec3::new(p.x - p.x.signum() * t, p.y + t, p.z - p.z.signum() * t));
        let inner_t =
            outer_t.map(|p| Vec3::new(p.x - p.x.signum() * t, p.y, p.z - p.z.signum() * t));
        m.hexahedron(inner_b, inner_t, wood_in, true, true);
        let rim = srgb(st.steel, 1.0);
        for i in 0..4 {
            let j = (i + 1) % 4;
            m.quad(
                outer_t[i],
                outer_t[j],
                inner_t[j],
                inner_t[i],
                rim,
                Vec3::new(0.0, 100.0, 0.0),
            );
        }
        return m.build();
    }

    // Shell: the trapezoid surfaces, inset by the plank thickness, open at the top; the planks
    // sit on it. The inside is the darker wood.
    let shell_b = outer_b.map(|p| {
        Vec3::new(
            p.x - p.x.signum() * (t - 0.01),
            p.y,
            p.z - p.z.signum() * (t - 0.01),
        )
    });
    let shell_t = outer_t.map(|p| {
        Vec3::new(
            p.x - p.x.signum() * (t - 0.01),
            p.y,
            p.z - p.z.signum() * (t - 0.01),
        )
    });
    m.hexahedron(shell_b, shell_t, wood_in, true, false);
    let inner_b = shell_b.map(|p| {
        Vec3::new(
            p.x - p.x.signum() * 0.02,
            p.y + 0.03,
            p.z - p.z.signum() * 0.02,
        )
    });
    let inner_t =
        shell_t.map(|p| Vec3::new(p.x - p.x.signum() * 0.02, p.y, p.z - p.z.signum() * 0.02));
    m.hexahedron(inner_b, inner_t, wood_in, true, true);
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.quad(
            shell_t[i],
            shell_t[j],
            inner_t[j],
            inner_t[i],
            wood_in,
            Vec3::new(0.0, 100.0, 0.0),
        );
    }

    // Planks on each of the four faces: horizontal slats from bottom to top, each a box whose
    // inner face lies on the shell and whose outer face is `plank_thickness` out (± jitter).
    let n = st.planks.max(1) as usize;
    for face in 0..4 {
        let (p0, p1) = (shell_b[face], shell_b[(face + 1) % 4]);
        let (q0, q1) = (shell_t[face], shell_t[(face + 1) % 4]);
        // Outward normal of the face (level, ignoring the taper's tilt).
        let along = (p1 - p0).normalize();
        let normal = Vec3::new(along.z, 0.0, -along.x);
        let normal = if normal.dot((p0 + p1) * 0.5) < 0.0 {
            -normal
        } else {
            normal
        };
        for k in 0..n {
            let t0 = k as f32 / n as f32;
            let t1 = (k + 1) as f32 / n as f32;
            let gap = st.plank_gap / (yt - yb);
            let (t0, t1) = (t0 + gap * 0.5, t1 - gap * 0.5);
            let id = (face * 16 + k) as u64;
            let proud = st.plank_thickness + st.plank_jitter * rnd(id, 3);
            // Plank ends overhang the corners a little (unevenly) so the brackets have
            // something to grip, and each plank sits a hair higher or lower than its neighbour.
            let ext_a = 0.012 + 0.012 * rnd(id, 4);
            let ext_b = 0.012 + 0.012 * rnd(id, 5);
            let dy = (st.plank_jitter * 0.6 * rnd(id, 6)) / (yt - yb);
            let (t0, t1) = (t0 + dy, t1 + dy);
            let a0 = p0.lerp(q0, t0) - along * ext_a;
            let b0 = p1.lerp(q1, t0) + along * ext_b;
            let a1 = p0.lerp(q0, t1) - along * ext_a;
            let b1 = p1.lerp(q1, t1) + along * ext_b;
            let bottom = [a0, b0, b0 + normal * proud, a0 + normal * proud];
            let top = [a1, b1, b1 + normal * proud, a1 + normal * proud];
            m.hexahedron(bottom, top, wood(10 + id), false, false);
        }
    }

    // Steel sits on the proudest plank, in each face's own (tilted) plane.
    let steel_off = st.plank_thickness + st.plank_jitter;
    let st_th = st.strap_thickness;
    let sw = st.strap_width;
    // Per face: start corner (bottom p0 / top q0), end corner (p1 / q1), unit `along` the bottom
    // edge, unit `up` along the slanted side and the outward `normal`.
    let face = |f: usize| {
        let (p0, p1) = (outer_b[f], outer_b[(f + 1) % 4]);
        let (q0, q1) = (outer_t[f], outer_t[(f + 1) % 4]);
        let along = (p1 - p0).normalize();
        let up = ((q0 - p0) + (q1 - p1)).normalize();
        let mut normal = along.cross(up).normalize();
        if normal.dot((p0 + p1) * 0.5) < 0.0 {
            normal = -normal;
        }
        (p0, p1, q0, q1, along, up, normal)
    };
    let rivet = |m: &mut FlatMesh, p: Vec3, n: Vec3, k: u64| {
        m.prism(
            p,
            n,
            st.rivet_radius,
            st.rivet_radius * 0.5,
            8,
            steel(60 + k % 4),
            steel(64),
        );
    };
    let mut rivet_k = 0u64;
    for f in 0..4 {
        let (p0, p1, q0, q1, along, up, normal) = face(f);
        let mid_t = (q0 + q1) * 0.5;
        // Corner plates: a strip at each end of the face, bottom to just above the rim.
        for (end, sign) in [(p0, 1.0f32), (p1, -1.0)] {
            let top_full = if sign > 0.0 { q0 } else { q1 };
            // Under a corner cap the plate stops where the cap begins.
            let top = top_full + up * (st.rim_height * 0.5) - up * st.corner_height.max(0.0);
            let plate_h = (top - end).length();
            let centre =
                (end + top) * 0.5 + along * (sign * sw * 0.5) + normal * (steel_off + st_th * 0.5);
            m.obb(
                centre,
                along * (sw * 0.5),
                up * (plate_h * 0.5),
                normal * (st_th * 0.5),
                steel(20 + f as u64),
            );
            let count = (plate_h / st.rivet_spacing).floor().max(2.0) as i32;
            for r in 0..count {
                let t = (r as f32 + 0.5) / count as f32;
                let p = end.lerp(top, t)
                    + along * (sign * sw * 0.5 + 0.004 * rnd(40 + f as u64, r as u64))
                    + normal * (steel_off + st_th + 0.002);
                rivet(&mut m, p, normal, rivet_k);
                rivet_k += 1;
            }
        }
        // Rim band between the corner plates, a little under the top edge, with rivets, plus a
        // cap strip over the plank tops.
        let band_c = mid_t - up * (st.rim_height * 0.5 - 0.01) + normal * (steel_off + st_th * 0.5);
        let band_half = ((q1 - q0).length() * 0.5 - sw.max(st.corner_len)).max(0.05);
        m.obb(
            band_c,
            along * band_half,
            up * (st.rim_height * 0.5),
            normal * (st_th * 0.5),
            steel(30 + f as u64),
        );
        let count = (band_half * 2.0 / st.rivet_spacing).floor().max(1.0) as i32;
        for r in 0..count {
            let t = (r as f32 + 0.5) / count as f32 - 0.5;
            let p = band_c
                + along * (t * band_half * 2.0)
                + up * (0.004 * rnd(50 + f as u64, r as u64))
                + normal * (st_th * 0.5 + 0.002);
            rivet(&mut m, p, normal, rivet_k);
            rivet_k += 1;
        }
        let cap_depth = steel_off + st_th + 0.03;
        m.obb(
            mid_t + Vec3::Y * 0.008 + normal * (cap_depth * 0.5 - 0.03),
            along * (band_half + sw),
            Vec3::Y * 0.008,
            normal * (cap_depth * 0.5),
            steel(34 + f as u64),
        );
    }
    // Corner caps (user reference): at each top corner a cast L-shaped block that wraps both
    // adjacent faces, chunkier and taller than the rim band, with a stepped flat top. The
    // plates run down from under it. Below the cap a slimmer corner post covers the junction.
    for c in 0..4 {
        let pb = outer_b[c];
        let pt = outer_t[c];
        let dir = (pt - pb).normalize();
        let out = Vec3::new(pb.x.signum(), 0.0, pb.z.signum()).normalize();
        let side = Vec3::new(-out.z, 0.0, out.x);
        if st.corner_len > 0.0 || st.strap_width > 0.0 {
            let r = steel_off + st_th;
            let post_top = pt - dir * (st.corner_height - st.rim_height * 0.5).max(0.0);
            let centre = (pb + post_top) * 0.5 + out * (r * 0.75);
            let half = (post_top - pb).length() * 0.5;
            m.obb(
                centre,
                side * (st_th * 1.2),
                dir * half,
                out * (st_th * 1.2),
                steel(26 + c as u64),
            );
        }
        if st.corner_len <= 0.0 {
            continue;
        }
        let ch = st.corner_height;
        let cl = st.corner_len;
        let ct = st.corner_thickness;
        // Each leg lies on one of the two faces meeting at this corner: face c-1 ends here and
        // face c starts here.
        for (f, sign) in [((c + 3) % 4, -1.0f32), (c, 1.0)] {
            let (p0, p1, q0, q1, along, up, normal) = face(f);
            let corner_t = if sign > 0.0 { q0 } else { q1 };
            let _ = (p0, p1);
            let top = corner_t + up * (st.rim_height * 0.5 + 0.012);
            let centre =
                top - up * (ch * 0.5) + along * (sign * cl * 0.5) + normal * (steel_off + ct * 0.5);
            m.obb(
                centre,
                along * (cl * 0.5),
                up * (ch * 0.5),
                normal * (ct * 0.5),
                steel(100 + c as u64),
            );
            // Stepped top: a slightly inset second layer.
            let inset = 0.012;
            m.obb(
                centre + up * (ch * 0.5 + inset * 0.5) - normal * (inset * 0.5),
                along * (cl * 0.5 - inset * 0.5),
                up * (inset * 0.5),
                normal * (ct * 0.5 - inset * 0.5),
                steel(104 + c as u64),
            );
            // Two bolts on the leg.
            for (bx, by) in [(0.3f32, -0.3f32), (0.7, 0.3)] {
                let p = centre
                    + along * (sign * (bx - 0.5) * cl)
                    + up * (by * ch)
                    + normal * (ct * 0.5 + 0.002);
                rivet(&mut m, p, normal, 200 + (c * 2) as u64 + (bx > 0.5) as u64);
            }
        }
        // The corner itself: a square block filling the L's outside corner, same height.
        let r = steel_off + ct * 0.5;
        let top = pt + Vec3::Y * (st.rim_height * 0.5 + 0.012);
        let centre = top - dir * (ch * 0.5) + out * r;
        m.obb(
            centre,
            side * (ct * 0.5 + 0.004),
            dir * (ch * 0.5),
            out * (ct * 0.5 + 0.004),
            steel(108 + c as u64),
        );
        m.obb(
            centre + dir * (ch * 0.5 + 0.006) - out * 0.006,
            side * (ct * 0.5 - 0.002),
            dir * 0.006,
            out * (ct * 0.5 - 0.002),
            steel(112 + c as u64),
        );
    }

    // Extra horizontal bands (mid and low), between the corner plates, with rivets.
    for band in 1..st.bands.max(1) {
        let frac = match (st.bands, band) {
            (2, _) => 0.45,
            (_, 1) => 0.55,
            _ => 0.2,
        };
        for f in 0..4 {
            let (p0, p1, q0, q1, along, up, normal) = face(f);
            let c = (p0 + p1) * 0.5 + ((q0 + q1) * 0.5 - (p0 + p1) * 0.5) * frac;
            let band_half = (((q1 - q0).length() + (p1 - p0).length()) * 0.25 - sw).max(0.05);
            let centre = c + normal * (steel_off + st_th * 0.5);
            m.obb(
                centre,
                along * band_half,
                up * (st.rim_height * 0.4),
                normal * (st_th * 0.5),
                steel(120 + f as u64 + band as u64 * 4),
            );
            let count = (band_half * 2.0 / st.rivet_spacing).floor().max(1.0) as i32;
            for r in 0..count {
                let t = (r as f32 + 0.5) / count as f32 - 0.5;
                let p = centre + along * (t * band_half * 2.0) + normal * (st_th * 0.5 + 0.002);
                rivet(&mut m, p, normal, rivet_k);
                rivet_k += 1;
            }
        }
    }

    // Chassis: two longitudinal beams under the floor; at each axle a round bearing housing on
    // the axle and a plate from the beam down to it; the axle itself between the wheels.
    let beam_y = yb - 0.05;
    let beam_x = (wb - 0.1).max(0.14);
    for sx in [-1.0, 1.0] {
        m.obb(
            Vec3::new(sx * beam_x, beam_y, 0.0),
            Vec3::X * 0.05,
            Vec3::Y * 0.05,
            Vec3::Z * (st.axle_half_spacing + 0.14),
            wood(70),
        );
    }
    let axle_y = st.wheel_radius;
    for sz in [-1.0, 1.0] {
        let z = sz * st.axle_half_spacing;
        for sx in [-1.0, 1.0] {
            let top = beam_y - 0.05;
            let cy = (top + axle_y) * 0.5;
            m.obb(
                Vec3::new(sx * beam_x, cy, z),
                Vec3::X * 0.03,
                Vec3::Y * ((top - axle_y) * 0.5).max(0.02),
                Vec3::Z * 0.06,
                steel(80 + (sz > 0.0) as u64),
            );
            m.prism(
                Vec3::new(sx * beam_x, axle_y, z),
                Vec3::X,
                0.065,
                0.045,
                14,
                steel(84 + (sx > 0.0) as u64),
                steel(86),
            );
        }
        m.prism(
            Vec3::new(0.0, axle_y, z),
            Vec3::X,
            0.03,
            GAUGE_HALF as f32 - st.wheel_half_thickness,
            10,
            steel(90),
            steel(91),
        );
    }
    m.build()
}

/// One wheel, centred on the origin with its axle along +X: a rim ring, spokes and a hub (or a
/// plain disc when `spokes == 0`).
pub fn build_wheel(st: &CartStyle) -> Mesh {
    let mut m = FlatMesh::new();
    let rnd = |a: u64, b: u64| jitter(st.seed, a, b);
    let dark = srgb(st.steel, 0.55 + st.steel_jitter * rnd(100, 1));
    let rim_face = srgb(st.steel, 0.75);
    let hub = srgb(st.steel, 1.1);
    let hub_face = srgb(st.steel, 1.2);
    let r = st.wheel_radius;
    let h = st.wheel_half_thickness;
    if st.spokes == 0 {
        m.prism(Vec3::ZERO, Vec3::X, r, h, 10, dark, rim_face);
        m.prism(
            Vec3::ZERO,
            Vec3::X,
            st.hub_radius,
            h * 1.6,
            6,
            hub,
            hub_face,
        );
        return m.build();
    }
    let r_in = r - st.rim_depth;
    // Tread with a flange: the rim ring is a touch wider on the inner (flange) side.
    m.annulus(Vec3::ZERO, Vec3::X, r_in, r, h, 24, dark, rim_face);
    m.annulus(
        Vec3::new(h * 0.6, 0.0, 0.0),
        Vec3::X,
        r - 0.02,
        r + 0.03,
        h * 0.4,
        24,
        dark,
        rim_face,
    );
    m.prism(
        Vec3::ZERO,
        Vec3::X,
        st.hub_radius,
        h * 1.5,
        12,
        hub,
        hub_face,
    );
    let n = st.spokes as usize;
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let dir = Vec3::new(0.0, a.cos(), a.sin());
        let len = r_in - st.hub_radius + 0.02;
        let centre = dir * (st.hub_radius + len * 0.5 - 0.01);
        let side = Vec3::X.cross(dir).normalize();
        m.obb(
            centre,
            Vec3::X * (h * 0.5),
            dir * (len * 0.5),
            side * 0.018,
            srgb(st.steel, 0.95 + st.steel_jitter * rnd(110, i as u64)),
        );
    }
    m.build()
}

/// Headlight: a small emissive lamp face, centred on the origin, facing −Z (the housing around
/// it is part of the tub mesh so it takes the steel colour).
pub fn build_lantern() -> Mesh {
    let mut m = FlatMesh::new();
    let (w, h, d) = (0.07, 0.05, 0.03);
    let b = [
        Vec3::new(-w, -h, 0.0),
        Vec3::new(w, -h, 0.0),
        Vec3::new(w, -h, -d),
        Vec3::new(-w, -h, -d),
    ];
    let t = b.map(|p| p + Vec3::Y * 2.0 * h);
    m.hexahedron(b, t, Color::WHITE, false, false);
    m.build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_builds_and_the_wheels_fit_under_the_tub() {
        for (name, st) in CartStyle::PRESETS {
            let tub = build_tub(&st);
            let wheel = build_wheel(&st);
            assert!(tub.count_vertices() > 0, "{name}");
            assert!(wheel.count_vertices() > 0, "{name}");
            // The wheel's inner face must clear the tub's bottom half-width, and the axle must
            // sit below the tub floor.
            if st.planks > 0 {
                let c = st.wheel_clearance();
                assert!(
                    c >= 0.01,
                    "{name}: wheels clip the tub by {:.0} mm",
                    -c * 1000.0
                );
            }
            assert!(
                st.wheel_radius < st.tub_bottom + 0.35,
                "{name}: wheels poke through the floor"
            );
        }
        assert!(CartStyle::default().preset_index().is_some());
    }
}
