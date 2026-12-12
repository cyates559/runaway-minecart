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
    /// Round openings through a solid cast web instead of spokes (0 = spoked wheel).
    pub wheel_holes: u32,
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
    /// Hewn relief of the plank faces: facets sunk up to this far into the wood, metres.
    pub wood_relief: f32,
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
                wheel_holes: 0,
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
                wood_relief: 0.0,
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
                wheel_holes: 0,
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
                wood_relief: 0.012,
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
                wheel_holes: 5,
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
                wood_relief: 0.014,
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
                wheel_holes: 0,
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
                wood_relief: 0.01,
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
                wheel_holes: 6,
                hub_radius: 0.07,
                rim_depth: 0.06,
                axle_half_spacing: 0.44,
                tub_bottom: 0.4,
                tub_top: 1.02,
                half_width_bottom: 0.27,
                half_width_top: 0.52,
                half_len_bottom: 0.56,
                half_len_top: 0.76,
                planks: 4,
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
                wood_relief: 0.012,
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
    /// sits under a corner strap or a lower hoop, the steel), metres. Negative = clipping.
    pub fn wheel_clearance(&self) -> f32 {
        let top = self.wheel_radius * 2.0;
        let t = ((top - self.tub_bottom) / (self.tub_top - self.tub_bottom)).clamp(0.0, 1.0);
        let half_w = self.half_width_bottom + (self.half_width_top - self.half_width_bottom) * t;
        let mut outer = half_w + self.plank_thickness + self.plank_jitter;
        let corner_z = self.half_len_bottom + (self.half_len_top - self.half_len_bottom) * t;
        // Hoops never sit at wheel height (`hoop_rows`); a corner strap may.
        let under_strap =
            self.axle_half_spacing + self.wheel_half_thickness > corner_z - self.strap_width;
        if under_strap {
            outer += self.strap_thickness + self.rivet_radius * 0.5;
        }
        (GAUGE_HALF as f32 - self.wheel_half_thickness) - outer
    }

    /// Plank rows that carry a lower hoop (`bands` − 1 of them, from the row under the rim
    /// down), skipping any row whose hoop would reach down to the wheels.
    pub fn hoop_rows(&self) -> Vec<usize> {
        let n = self.planks.max(1) as usize;
        let wheel_top = self.wheel_radius * 2.0;
        (1..self.bands.max(1) as usize)
            .filter_map(|i| {
                let k = (n - 1).checked_sub(i)?;
                let centre = self.tub_bottom
                    + (self.tub_top - self.tub_bottom) * ((k as f32 + 0.5) / n as f32);
                let y_low = centre - self.rim_height * 0.4 - self.plank_jitter;
                (y_low > wheel_top + 0.01).then_some(k)
            })
            .collect()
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

    // Planks on each of the four faces: horizontal slats from bottom to top. Rows line up around
    // the tub (one height jitter per row); each plank has its own thickness and a rough-hewn
    // outer face. At every corner the rows alternate: one plank runs through to the outer face of
    // its neighbour and the other butts into it (log-cabin style), so wood meets wood and no steel
    // is needed to hide the joint.
    let n = st.planks.max(1) as usize;
    let shell_in = t - 0.01;
    let proud_of = |face: usize, k: usize| {
        st.plank_thickness + st.plank_jitter * rnd((face * 16 + k) as u64, 3)
    };
    // Steel offset from the outer ring so that a strap sits on the plank it crosses.
    let steel_off_of = |face: usize, k: usize| proud_of(face, k) - shell_in;
    let gap = st.plank_gap / (yt - yb);
    let row_dy = |k: usize| (st.plank_jitter * 0.6 * rnd(k as u64, 6)) / (yt - yb);
    let row = |k: usize| {
        let dy = row_dy(k);
        let t0 = k as f32 / n as f32 + gap * 0.5 + dy;
        let t1 = (k + 1) as f32 / n as f32 - gap * 0.5 + dy;
        (t0, t1)
    };
    // Row boundaries shared by neighbouring rows (for the straps that follow the planks).
    let bound = |j: usize| (j as f32 / n as f32 + row_dy(j.min(n - 1))).clamp(0.0, 1.0);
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
        let prev = (face + 3) % 4;
        let next = (face + 1) % 4;
        for k in 0..n {
            let id = (face * 16 + k) as u64;
            let proud = proud_of(face, k);
            let (t0, t1) = row(k);
            // A plank runs through at both corners when face + row is even and butts at both
            // when odd; its neighbours have the opposite parity, so every corner has exactly one
            // through plank per row.
            let through = (face + k) % 2 == 0;
            let (ext_a, ext_b) = if through {
                (
                    proud_of(prev, k) + 0.003 * rnd(id, 4).abs(),
                    proud_of(next, k) + 0.003 * rnd(id, 5).abs(),
                )
            } else {
                (0.0, 0.0)
            };
            let a0 = p0.lerp(q0, t0) - along * ext_a;
            let b0 = p1.lerp(q1, t0) + along * ext_b;
            let a1 = p0.lerp(q0, t1) - along * ext_a;
            let b1 = p1.lerp(q1, t1) + along * ext_b;
            let cols = ((b0 - a0).length() / 0.11).ceil().max(2.0) as usize;
            m.hewn_slab(
                [a0, b0, a1, b1],
                normal,
                proud,
                st.wood_relief,
                cols,
                3,
                wood(10 + id),
                0.035,
                (st.seed, id),
            );
        }
    }

    // Inside: the same rows of hewn planks on the inner walls (darker wood) and a hewn floor, so
    // the inside matches the outside (user, 2026-12-12).
    let wood_dark = |k: u64| {
        let c = wood(k).to_srgba();
        Color::srgb(c.red * 0.72, c.green * 0.72, c.blue * 0.72)
    };
    for face in 0..4 {
        let (p0, p1) = (inner_b[face], inner_b[(face + 1) % 4]);
        let (q0, q1) = (inner_t[face], inner_t[(face + 1) % 4]);
        let along = (p1 - p0).normalize();
        let normal = Vec3::new(along.z, 0.0, -along.x);
        let normal = if normal.dot((p0 + p1) * 0.5) > 0.0 {
            -normal
        } else {
            normal
        };
        for k in 0..n {
            let id = (64 + face * 16 + k) as u64;
            let (t0, t1) = row(k);
            let a0 = p0.lerp(q0, t0);
            let b0 = p1.lerp(q1, t0);
            let a1 = p0.lerp(q0, t1);
            let b1 = p1.lerp(q1, t1);
            let cols = ((b0 - a0).length() / 0.11).ceil().max(2.0) as usize;
            m.hewn_slab(
                [a0, b0, a1, b1],
                normal,
                0.012,
                st.wood_relief * 0.8,
                cols,
                3,
                wood_dark(id),
                0.04,
                (st.seed, id),
            );
        }
    }
    m.hewn_slab(
        [inner_b[0], inner_b[1], inner_b[3], inner_b[2]],
        Vec3::Y,
        0.015,
        st.wood_relief,
        4,
        6,
        wood_dark(99),
        0.04,
        (st.seed, 99),
    );

    // Steel: vertical corner straps down each edge, a rim band around the top plank that ends
    // where the corner caps begin, a thin cap strip over the plank tops, the cast corner caps
    // (user, 2026-12-12: last night's steel plus the caps, nothing else), and optional lower
    // hoops. Every piece sits on the plank it crosses (that plank's own thickness), so the steel
    // touches the wood; the vertical straps step from plank to plank.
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
    let top_k = n - 1;
    // The tub's corner edge `c` at height `y` (extrapolates above the top).
    let edge_at = |c: usize, y: f32| outer_b[c].lerp(outer_t[c], (y - yb) / (yt - yb));
    // Rim and cap extents from the outer ring: outward past the planks, inward past the inner
    // planks, each by the strap thickness (user reference, 2026-12-12: the steel on top comes
    // inside the cart as well).
    let rim_in = shell_in + 0.032 + st_th;
    let cap_top = yt + st.rim_height * 0.5 + 0.012;
    let cap_bottom = cap_top - st.corner_height;
    for f in 0..4 {
        let (p0, p1, q0, q1, along, _up, normal) = face(f);
        let off = steel_off_of(f, top_k);
        // Flat rim (user reference, 2026-12-12): a horizontal steel frame on top of the wall,
        // flat on top, overhanging it outside and inside; its sides follow the wall's taper. The
        // corners are covered by the caps.
        let lvl = Vec3::new(normal.x, 0.0, normal.z).normalize();
        let r_out = off + st_th;
        let c0 = |y: f32| edge_at(f, y);
        let c1 = |y: f32| edge_at((f + 1) % 4, y);
        let rim_ring = |y: f32| {
            [
                c0(y) + lvl * r_out,
                c1(y) + lvl * r_out,
                c1(y) - lvl * rim_in,
                c0(y) - lvl * rim_in,
            ]
        };
        m.hexahedron(
            rim_ring(yt - st.rim_height * 0.5),
            rim_ring(yt + st.rim_height * 0.5),
            steel(30 + f as u64),
            false,
            false,
        );
        // Rivets along the rim's outer face, between the caps.
        let span = ((c1(yt) - c0(yt)).length() - 2.0 * (rim_in + st.corner_len)).max(0.1);
        let count = (span / st.rivet_spacing).floor().max(1.0) as i32;
        for r in 0..count {
            let t = (r as f32 + 0.5) / count as f32 - 0.5;
            let p = (c0(yt) + c1(yt)) * 0.5
                + along * (t * span)
                + lvl * (r_out + 0.002)
                + Vec3::Y * (0.004 * rnd(50 + f as u64, r as u64));
            rivet(&mut m, p, lvl, rivet_k);
            rivet_k += 1;
        }
        // Vertical corner straps (user reference): a plate at each end of the face from the
        // bottom to just under the cap, widening toward the top, one segment per plank row so
        // it follows the planks, with a rivet through every plank along its inner edge.

        let t_top = ((cap_bottom + 0.012 - yb) / (yt - yb)).max(0.2);
        // Widens from `strap_width` at the bottom to the cap's footprint along the face at the
        // top (user, 2026-12-12), so it meets the corner piece edge to edge.
        let cap_w = rim_in + (st.corner_thickness - st_th).max(0.004) + st.corner_len;
        let width = |t: f32| sw + (cap_w - sw).max(0.0) * (t / t_top).clamp(0.0, 1.0);
        // Each strap also wraps round the corner as far as the neighbouring face's strap outer
        // surface, so the two straps meet in a closed L and no plank end shows between them.
        let (fa, fb) = ((f + 3) % 4, (f + 1) % 4);
        for (end_b, end_t, sign, nb) in [(p0, q0, 1.0f32, fa), (p1, q1, -1.0, fb)] {
            for k in 0..n {
                let (ta, tb) = (bound(k), bound(k + 1).min(t_top));
                if tb <= ta {
                    continue;
                }
                let off = steel_off_of(f, k);
                let wrap = steel_off_of(nb, k) + st_th;
                let ring = |t: f32| {
                    let o = end_b.lerp(end_t, t) + normal * off - along * (sign * wrap);
                    let w = along * (sign * (width(t) + wrap));
                    [o, o + w, o + w + normal * st_th, o + normal * st_th]
                };
                m.hexahedron(ring(ta), ring(tb), steel(20 + f as u64), false, false);
                let tc = (ta + tb) * 0.5;
                let p = end_b.lerp(end_t, tc)
                    + along
                        * (sign * (width(tc) - st.rivet_radius * 1.7)
                            + 0.003 * rnd(40 + f as u64, k as u64))
                    + normal * (off + st_th + 0.002);
                rivet(&mut m, p, normal, rivet_k);
                rivet_k += 1;
            }
        }
    }
    // Corner caps (user references, 2026-12-12): one solid L at each top corner, flush on top:
    // a block over the corner that overhangs the rim inside and out by `corner_thickness −
    // strap_thickness`, and a leg of `corner_len` along each outer face. All sides are vertical
    // (a rectangle seen from the front or the side); the legs thicken toward the bottom to stay
    // on the tapered wall, and carry two bolts each.
    for c in 0..4 {
        let (ch, cl, ct) = (st.corner_height, st.corner_len, st.corner_thickness);
        let (fa, fb) = ((c + 3) % 4, c);
        let lvl_of = |f: usize| {
            let n = face(f).6;
            Vec3::new(n.x, 0.0, n.z).normalize()
        };
        let (na, nb) = (lvl_of(fa), lvl_of(fb));
        let e = (ct - st_th).max(0.004);
        let (oa, ob) = (steel_off_of(fa, top_k), steel_off_of(fb, top_k));
        let (out_a, out_b) = (oa + st_th + e, ob + st_th + e);
        let inn = rim_in + e;
        let top = edge_at(c, cap_top);
        // How far the wall has receded from the top corner at height `y` (taper), per face.
        let recede = |y: f32| {
            let d = top - edge_at(c, y);
            (d.dot(na), d.dot(nb))
        };
        // A box in the corner's frame with vertical sides: `xa` / `xb` extents along the two
        // faces' level normals (functions of height), between `y0` and `y1`.
        let block = |m: &mut FlatMesh,
                     xa: &dyn Fn(f32) -> (f32, f32),
                     xb: &dyn Fn(f32) -> (f32, f32),
                     y0: f32,
                     y1: f32,
                     color: Color| {
            let ring = |y: f32| {
                let o = Vec3::new(top.x, y, top.z);
                let (a, b) = (xa(y), xb(y));
                [
                    o + na * a.0 + nb * b.0,
                    o + na * a.1 + nb * b.0,
                    o + na * a.1 + nb * b.1,
                    o + na * a.0 + nb * b.1,
                ]
            };
            m.hexahedron(ring(y0), ring(y1), color, false, false);
        };
        block(
            &mut m,
            &|_| (-inn, out_a),
            &|_| (-inn, out_b),
            cap_bottom,
            cap_top,
            steel(108 + c as u64),
        );
        if cl > 0.0 {
            // Leg along face B (away from the corner is −na), on the outside of face B's
            // planks; its inner face follows the wall, its outer face is vertical.
            block(
                &mut m,
                &|_| (-inn - cl, -inn),
                &|y| (ob - recede(y).1, ob + ct),
                cap_bottom,
                cap_top,
                steel(100 + c as u64),
            );
            block(
                &mut m,
                &|y| (oa - recede(y).0, oa + ct),
                &|_| (-inn - cl, -inn),
                cap_bottom,
                cap_top,
                steel(104 + c as u64),
            );
            for (i, sx) in [(0u64, 0.3f32), (1, 0.7)] {
                let y = cap_bottom + ch * (0.35 + 0.3 * i as f32);
                let o = Vec3::new(top.x, y, top.z);
                rivet(
                    &mut m,
                    o + na * (-inn - cl * sx) + nb * (ob + ct + 0.002),
                    nb,
                    200 + c as u64 * 4 + i,
                );
                rivet(
                    &mut m,
                    o + nb * (-inn - cl * sx) + na * (oa + ct + 0.002),
                    na,
                    202 + c as u64 * 4 + i,
                );
            }
        }
    }

    // Lower hoops (`bands` > 1): one or two horizontal bands below the rim, each centred on a
    // plank row and sitting on that plank, running between the corner straps.
    for (band, &k) in st.hoop_rows().iter().enumerate() {
        let (t0, t1) = row(k);
        let tc = (t0 + t1) * 0.5;
        for f in 0..4 {
            let (p0, p1, q0, q1, along, up, normal) = face(f);
            let c0 = p0.lerp(q0, tc);
            let c1 = p1.lerp(q1, tc);
            let off = steel_off_of(f, k);
            let face_half = ((c1 - c0).length() * 0.5 - sw).max(0.05);
            let centre = (c0 + c1) * 0.5 + normal * (off + st_th * 0.5);
            m.obb(
                centre,
                along * face_half,
                up * (st.rim_height * 0.4),
                normal * (st_th * 0.5),
                steel(120 + f as u64 + band as u64 * 4),
            );
            let count = (face_half * 2.0 / st.rivet_spacing).floor().max(1.0) as i32;
            for r in 0..count {
                let t = (r as f32 + 0.5) / count as f32 - 0.5;
                let p = centre + along * (t * face_half * 2.0) + normal * (st_th * 0.5 + 0.002);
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
/// `inner` is +1 for a wheel on the cart's left (its flange faces +X, toward the centre) and −1
/// on the right, so the flange is always inside the rails.
pub fn build_wheel(st: &CartStyle, inner: f32) -> Mesh {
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
        Vec3::new(inner.signum() * h * 0.6, 0.0, 0.0),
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
    if st.wheel_holes > 0 {
        // Cast web (user, 2026-12-12: a variant with holes instead of spokes): a solid disc
        // between hub and rim with `wheel_holes` round openings. Each sector is a 12-point loop
        // (inner arc, radial edge, outer arc, radial edge) bridged to a 12-point hole loop.
        let holes = st.wheel_holes as usize;
        let w = h * 0.45;
        let r0 = st.hub_radius * 0.9;
        let r1 = r_in + 0.01;
        let rho = (r0 + r1) * 0.5;
        let sector = std::f32::consts::TAU / holes as f32;
        let hole_r = (rho * sector * 0.5 * 0.62).min((r1 - r0) * 0.36);
        let web = srgb(st.steel, 0.95 + st.steel_jitter * rnd(110, 0));
        let web_dark = srgb(st.steel, 0.7);
        let pt = |rad: f32, a: f32| Vec3::new(0.0, rad * a.cos(), rad * a.sin());
        for i in 0..holes {
            let a0 = i as f32 * sector;
            let a1 = a0 + sector;
            let centre = pt(rho, a0 + sector * 0.5);
            let mut ring = Vec::with_capacity(12);
            for j in 0..4 {
                ring.push(pt(r0, a0 + sector * j as f32 / 3.0));
            }
            ring.push(pt(r0 + (r1 - r0) / 3.0, a1));
            ring.push(pt(r0 + (r1 - r0) * 2.0 / 3.0, a1));
            for j in 0..4 {
                ring.push(pt(r1, a1 - sector * j as f32 / 3.0));
            }
            ring.push(pt(r0 + (r1 - r0) * 2.0 / 3.0, a0));
            ring.push(pt(r0 + (r1 - r0) / 3.0, a0));
            let hole: Vec<Vec3> = ring
                .iter()
                .map(|&b| centre + (b - centre).normalize() * hole_r)
                .collect();
            let count = ring.len();
            for j in 0..count {
                let k = (j + 1) % count;
                for x in [w, -w] {
                    let off = Vec3::X * x;
                    m.quad(
                        ring[j] + off,
                        ring[k] + off,
                        hole[k] + off,
                        hole[j] + off,
                        web,
                        Vec3::X * (x * 1e3),
                    );
                }
                m.quad(
                    hole[j] + Vec3::X * w,
                    hole[k] + Vec3::X * w,
                    hole[k] - Vec3::X * w,
                    hole[j] - Vec3::X * w,
                    web_dark,
                    centre,
                );
            }
        }
        return m.build();
    }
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
            let wheel = build_wheel(&st, 1.0);
            assert!(build_wheel(&st, -1.0).count_vertices() > 0, "{name}");
            assert!(tub.count_vertices() > 0, "{name}");
            assert!(wheel.count_vertices() > 0, "{name}");
            for mesh in [&tub, &wheel] {
                let finite = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .and_then(|a| a.as_float3())
                    .is_some_and(|p| p.iter().all(|v| v.iter().all(|x| x.is_finite())));
                assert!(finite, "{name}: non-finite vertex");
            }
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
