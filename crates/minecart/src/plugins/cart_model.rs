//! The cart's look (L1): a procedural wooden mine cart built from a live [`CartStyle`], with no
//! image textures (SPEC pillar 5). Planked tapered tub, steel corner straps with rivet rows, a
//! rim band, chassis beams with axle blocks, and big spoked wheels. Every dimension and colour
//! is a field so the user can tune the cart on the F2 panel and cycle presets with F4; the
//! physics constants (`b`, `h`) stay in `SimParams`. The sim and the R4 ragdoll read the
//! wheel radius and the tub box from here too.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::meshes::{jitter, FlatMesh};
use super::track::{GAUGE_HALF, RAIL_HEAD_W, RAIL_STEP, RAIL_WOBBLE_X};

/// How far a wheel's flange reaches below the tread, metres.
const FLANGE_DEPTH: f32 = 0.03;
/// The play between flange and rail, for the rails' ends at frogs and level crossings, metres.
const FLANGE_PLAY: f32 = 0.006;
/// The tightest curve a cart rides, metres (the endless mine's, `minecart_gen::mine::vary`).
const TIGHTEST_CURVE: f32 = 8.5;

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
    /// How thick the flange is, metres: inward from where it clears the rail.
    pub flange_thickness: f32,
    /// How far the web (the disc with the holes, or the spokes) lies behind the rim's outer
    /// face, metres.
    pub recess: f32,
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
        Self::PRESETS[Self::TUNED].1
    }
}

impl CartStyle {
    /// How thick the F2 panel lets a flange be, metres.
    pub const FLANGE_THICKNESS: std::ops::RangeInclusive<f32> = 0.004..=0.04;

    /// How deep the F2 panel lets the web lie behind the rim's face, metres.
    pub const RECESS: std::ops::RangeInclusive<f32> = 0.005..=0.08;

    /// The preset the game starts with.
    const TUNED: usize = 5;

    /// Named presets (F4 cycles them; the F2 panel has buttons).
    pub const PRESETS: [(&'static str, CartStyle); 6] = [
        (
            "Greybox (R1)",
            CartStyle {
                wheel_radius: 0.22,
                wheel_half_thickness: 0.04,
                spokes: 0,
                wheel_holes: 0,
                hub_radius: 0.07,
                rim_depth: 0.06,
                flange_thickness: 0.01,
                recess: 0.02,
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
            // The user's tuning of 2026-12-12 (evening, R5): smaller, thicker wheels with a
            // small hub, a tub that is a touch wider at the bottom and narrower at the top.
            CartStyle {
                wheel_radius: 0.195,
                wheel_half_thickness: 0.05,
                spokes: 6,
                wheel_holes: 4,
                hub_radius: 0.04,
                rim_depth: 0.07,
                flange_thickness: 0.01,
                recess: 0.0275,
                // 0.42 in the user's snapshot; with the wider wheels that put the wheel's edge
                // under the corner strap (8 mm of clipping), so the axles sit 3.5 cm further in
                // (the L1 rule: nothing clips).
                axle_half_spacing: 0.385,
                tub_bottom: 0.355,
                tub_top: 1.01,
                half_width_bottom: 0.295,
                half_width_top: 0.43,
                half_len_bottom: 0.52,
                half_len_top: 0.65,
                planks: 4,
                plank_gap: 0.012,
                plank_thickness: 0.035,
                plank_jitter: 0.014,
                strap_width: 0.083,
                strap_thickness: 0.025,
                rim_height: 0.066,
                corner_len: 0.145,
                corner_height: 0.09,
                corner_thickness: 0.0,
                bands: 0,
                rivet_radius: 0.018,
                rivet_spacing: 0.16,
                // Close to the ties' wood (user, R5), a touch lighter so the cart still reads.
                wood: [0.5, 0.36, 0.23],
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
                flange_thickness: 0.01,
                recess: 0.0275,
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
                corner_height: 0.1,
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
                flange_thickness: 0.01,
                recess: 0.02,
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
                corner_height: 0.09,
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
                flange_thickness: 0.01,
                recess: 0.022,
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
                corner_height: 0.12,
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
        (
            "Tuned",
            // The user's cart: the body of "Planked" on the wheels they tuned on the evening of
            // 2026-12-28 (`notes/tuning/user-2026-12-28-evening.toml`), with a deeper recess
            // (their note: "the rim looks too flat"). The default while they go on tuning.
            CartStyle {
                wheel_radius: 0.18,
                wheel_half_thickness: 0.02,
                spokes: 2,
                wheel_holes: 4,
                hub_radius: 0.04,
                rim_depth: 0.061,
                flange_thickness: 0.0365,
                recess: 0.04,
                axle_half_spacing: 0.385,
                tub_bottom: 0.355,
                tub_top: 1.01,
                half_width_bottom: 0.295,
                half_width_top: 0.43,
                half_len_bottom: 0.52,
                half_len_top: 0.65,
                planks: 4,
                plank_gap: 0.012,
                plank_thickness: 0.035,
                plank_jitter: 0.014,
                strap_width: 0.083,
                strap_thickness: 0.025,
                rim_height: 0.066,
                corner_len: 0.145,
                corner_height: 0.09,
                corner_thickness: 0.0,
                bands: 0,
                rivet_radius: 0.018,
                rivet_spacing: 0.16,
                wood: [0.5, 0.36, 0.23],
                wood_jitter: 0.14,
                wood_relief: 0.012,
                steel: [0.4, 0.41, 0.46],
                steel_jitter: 0.06,
                seed: 1,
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

    /// Where the headlight's spot light sits (player and runaway): just ahead of the lens.
    pub fn beam_pos(&self) -> Vec3 {
        self.headlight_pos() - Vec3::Z * 0.08
    }

    /// How far inside the rail's middle the flange begins, metres: past the rail's head, and past
    /// what the head comes inward under the flange's ends in the tightest curve. (Each axle stands
    /// square to the rails under it, `cart::Axles`; the drawn rail is straight between two rings.)
    fn flange_from(&self) -> f32 {
        let ring = (RAIL_STEP as f64 * minecart_gen::SAMPLE_SPACING) as f32;
        let r = self.wheel_radius;
        let reach = (r + FLANGE_DEPTH).powi(2) - r * r;
        let bow = reach + (ring * 0.5).powi(2);
        (RAIL_HEAD_W * 0.5 + RAIL_WOBBLE_X) as f32 + FLANGE_PLAY + bow / (2.0 * TIGHTEST_CURVE)
    }

    /// How far inside the rail's middle the wheel ends: the flange's back.
    fn wheel_inside(&self) -> f32 {
        if self.spokes == 0 {
            return self.wheel_half_thickness;
        }
        self.flange_from() + self.flange_thickness
    }

    /// The wheel as drawn, tread and flange: how far its middle lies inside the rail's, and half
    /// its width, metres.
    pub fn wheel_span(&self) -> (f32, f32) {
        let (outer, inner) = (-self.wheel_half_thickness, self.wheel_inside());
        ((outer + inner) * 0.5, (inner - outer) * 0.5)
    }

    /// Where the web of this half thickness lies: its middle, inside the rail's middle. A recess
    /// deeper than the wheel ends just before the flange's back.
    fn web_middle(&self, half: f32) -> f32 {
        let deepest = self.wheel_inside() - 0.002 - half;
        (self.recess - self.wheel_half_thickness + half).min(deepest)
    }

    /// How far outside the rail's middle a cart on two wheels is drawn to rest: on the edge of
    /// the rail's head, or of a wheel that is narrower.
    pub fn tips_on(&self) -> f64 {
        (RAIL_HEAD_W * 0.5).min(self.wheel_half_thickness as f64)
    }

    /// How far the drawn tub stays off the wheels' inner faces, metres; negative = clipping.
    /// Measured on spots of the tub's faces beside a wheel, from the floor's plate up (the axles
    /// and their brackets do reach the wheels). It builds the tub: not for every frame.
    pub fn wheel_clearance(&self) -> f32 {
        const N: usize = 10;
        let tub = build_tub(self);
        let Some(VertexAttributeValues::Float32x3(at)) = tub.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            return f32::MAX;
        };
        let flange = if self.spokes == 0 { 0.0 } else { FLANGE_DEPTH };
        let round = self.wheel_radius + flange;
        let inner = GAUGE_HALF as f32 - self.wheel_inside();
        let mut gap = inner;
        for t in at.as_chunks::<3>().0 {
            let [a, b, c] = t.map(Vec3::from_array);
            if [a, b, c].iter().any(|p| p.y < self.tub_bottom - 0.031) {
                continue;
            }
            for (i, j) in (0..=N).flat_map(|i| (0..=N - i).map(move |j| (i, j))) {
                let p = a + (b - a) * (i as f32 / N as f32) + (c - a) * (j as f32 / N as f32);
                let off = Vec2::new(p.y - self.wheel_radius, p.z.abs() - self.axle_half_spacing);
                if off.length() < round {
                    gap = gap.min(inner - p.x.abs());
                }
            }
        }
        gap
    }

    /// Plank rows that carry a lower hoop (`bands` − 1 of them, from the row under the rim
    /// down), skipping any row whose hoop would reach down to the wheels.
    pub fn hoop_rows(&self) -> Vec<usize> {
        let n = self.planks.max(1) as usize;
        let wheel_top = self.wheel_radius * 2.0 + FLANGE_DEPTH;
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

/// The tub with its straps, rim, rivets, chassis, axle blocks and the headlight's steel can and
/// hood (no wheels, and not the glowing lens: `build_lantern`).
pub fn build_tub(st: &CartStyle) -> Mesh {
    tub(st, true)
}

/// The same without the headlight's steel: for a cart that has none.
pub fn build_bare_tub(st: &CartStyle) -> Mesh {
    tub(st, false)
}

fn tub(st: &CartStyle, lamp: bool) -> Mesh {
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
    // The proudest plank of a face: where one-piece steel (edge straps, caps) sits.
    let off_max = |face: usize| {
        (0..st.planks.max(1) as usize)
            .map(|k| steel_off_of(face, k))
            .fold(f32::MIN, f32::max)
    };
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
    // The floor is beaten steel (user, 2026-12-12; reference 3 showed a steel floor).
    m.hewn_slab(
        [inner_b[0], inner_b[1], inner_b[3], inner_b[2]],
        Vec3::Y,
        0.015,
        st.wood_relief * 0.5,
        4,
        6,
        srgb(st.steel, 0.8),
        0.05,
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
        // (The cap's bar is a hair wider than the strap, user reference 4.) The bar's end is
        // measured from the corner at the cap's top; the strap's from the slanted corner edge at
        // its own height, so the top width is corrected by the taper's shift along the face.
        let cap_w = (st.corner_len - 0.004).max(0.02);
        let t_cap = (cap_top - yb) / (yt - yb);
        // Each strap also wraps round the corner as far as the neighbouring face's strap outer
        // surface, so the two straps meet in a closed L and no plank end shows between them.
        let (fa, fb) = ((f + 3) % 4, (f + 1) % 4);
        for (end_b, end_t, sign, nb) in [(p0, q0, 1.0f32, fa), (p1, q1, -1.0, fb)] {
            let corr = (end_b.lerp(end_t, t_cap) - end_b.lerp(end_t, t_top)).dot(along) * sign;
            let w_top = cap_w + corr;
            let width = |t: f32| sw + (w_top - sw) * (t / t_top).clamp(0.0, 1.0);
            // One continuous plate (user, 2026-12-12: it must read as a single piece of steel),
            // sitting on the proudest plank it crosses; thinner planks get a wooden packing
            // piece under it so nothing floats.
            let off = off_max(f);
            let wrap = off_max(nb) + st_th;
            let ring = |t: f32, o0: f32, o1: f32, wrapped: bool| {
                let wr = if wrapped { wrap } else { 0.0 };
                let o = end_b.lerp(end_t, t) + normal * o0 - along * (sign * wr);
                let w = along * (sign * (width(t) + wr));
                [o, o + w, o + w + normal * (o1 - o0), o + normal * (o1 - o0)]
            };
            m.hexahedron(
                ring(0.0, off, off + st_th, true),
                ring(t_top, off, off + st_th, true),
                steel(20 + f as u64),
                false,
                false,
            );
            for k in 0..n {
                let (ta, tb) = (bound(k), bound(k + 1).min(t_top));
                if tb <= ta {
                    continue;
                }
                let under = steel_off_of(f, k);
                if off - under > 0.002 {
                    m.hexahedron(
                        ring(ta, under, off + 0.001, false),
                        ring(tb, under, off + 0.001, false),
                        wood(10 + (f * 16 + k) as u64),
                        false,
                        false,
                    );
                }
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
    // Corner caps (user references, 2026-12-12): an L in plan at each top corner, two bars that
    // each cover their wall's top from the inner overhang to the outer overhang (`corner_thickness
    // − strap_thickness` proud of the rim), `corner_len` long from the corner edge, one flat top,
    // vertical sides (a rectangle from the front or the side). The edge straps end under them.
    for c in 0..4 {
        let (cl, ct) = (st.corner_len, st.corner_thickness);
        if cl <= 0.0 {
            continue;
        }
        let (fa, fb) = ((c + 3) % 4, c);
        let lvl_of = |f: usize| {
            let n = face(f).6;
            Vec3::new(n.x, 0.0, n.z).normalize()
        };
        let (na, nb) = (lvl_of(fa), lvl_of(fb));
        let e = (ct - st_th).max(0.004);
        let out_a = off_max(fa) + st_th + e;
        let out_b = off_max(fb) + st_th + e;
        let inn = rim_in + e;
        let top = edge_at(c, cap_top);
        // A box in the corner's frame with vertical sides: `xa` / `xb` extents along the two
        // faces' level normals, between `y0` and `y1`.
        let block = |m: &mut FlatMesh, xa: (f32, f32), xb: (f32, f32), color: Color| {
            let ring = |y: f32| {
                let o = Vec3::new(top.x, y, top.z);
                [
                    o + na * xa.0 + nb * xb.0,
                    o + na * xa.1 + nb * xb.0,
                    o + na * xa.1 + nb * xb.1,
                    o + na * xa.0 + nb * xb.1,
                ]
            };
            m.hexahedron(ring(cap_bottom), ring(cap_top), color, false, false);
        };
        // Bar along face B (away from the corner is −na) and bar along face A (−nb).
        block(&mut m, (-cl, out_a), (-inn, out_b), steel(108 + c as u64));
        // (The second bar stops at the first so no faces coincide: no z-fighting.)
        block(&mut m, (-inn, out_a), (-cl, -inn), steel(104 + c as u64));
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

    // Chassis (user, 2026-12-12: a steel bottom, no wooden beams): a steel plate under the whole
    // floor, and at each axle a bearing bracket bolted straight to the plate with a round
    // housing on the axle; the axle itself between the wheels.
    let plate_t = 0.03;
    let plate_y = yb - plate_t * 0.5;
    m.obb(
        Vec3::new(0.0, plate_y, 0.0),
        Vec3::X * (wb + st.plank_thickness),
        Vec3::Y * (plate_t * 0.5),
        Vec3::Z * (lb + st.plank_thickness),
        steel(70),
    );
    let beam_x = (wb - 0.1).max(0.14);
    let axle_y = st.wheel_radius;
    for sz in [-1.0, 1.0] {
        let z = sz * st.axle_half_spacing;
        for sx in [-1.0, 1.0] {
            let top = yb - plate_t;
            let cy = (top + axle_y) * 0.5;
            m.obb(
                Vec3::new(sx * beam_x, cy, z),
                Vec3::X * 0.03,
                Vec3::Y * ((top - axle_y) * 0.5).max(0.02),
                Vec3::Z * 0.06,
                steel(80 + (sz > 0.0) as u64),
            );
            // Two bolts through the bracket's outer face, just under the plate.
            for bz in [-0.035f32, 0.035] {
                rivet(
                    &mut m,
                    Vec3::new(sx * (beam_x + 0.032), top - 0.035, z + bz),
                    Vec3::X * sx,
                    300 + (sz > 0.0) as u64 * 2 + (sx > 0.0) as u64,
                );
            }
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
    if lamp {
        lamp_case(&mut m, st);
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
    // The tread lies on the rail and reaches inward to the flange, which hangs down beside the
    // rail's head (user, 2026-12-28: "actually sit inside").
    let (from, inside) = (st.flange_from(), st.wheel_inside());
    let mut ring = |x0: f32, x1: f32, r0: f32, r1: f32| {
        let middle = Vec3::X * (inner.signum() * (x0 + x1) * 0.5);
        let half = (x1 - x0) * 0.5;
        m.annulus(middle, Vec3::X, r0, r1, half, 24, dark, rim_face);
    };
    ring(-h, from, r_in, r);
    ring(from, inside, r_in, r + FLANGE_DEPTH);
    // The web (or the spokes) lies `recess` behind the rim's face; the hub reaches through it.
    let half = if st.wheel_holes > 0 {
        h * 0.45
    } else {
        h * 0.5
    };
    let middle = st.web_middle(half);
    let web_at = Vec3::X * (inner.signum() * middle);
    let (hub_out, hub_in) = (-h * 1.5, (h * 1.5).max(middle + half));
    m.prism(
        Vec3::X * (inner.signum() * (hub_out + hub_in) * 0.5),
        Vec3::X,
        st.hub_radius,
        (hub_in - hub_out) * 0.5,
        12,
        hub,
        hub_face,
    );
    if st.wheel_holes > 0 {
        // Cast web (user, 2026-12-12: a variant with holes instead of spokes): a solid disc
        // between hub and rim with `wheel_holes` round openings. Each sector is a 12-point loop
        // (inner arc, radial edge, outer arc, radial edge) bridged to a 12-point hole loop.
        let holes = st.wheel_holes as usize;
        let w = half;
        let r0 = st.hub_radius * 0.9;
        let r1 = r_in + 0.01;
        let rho = (r0 + r1) * 0.5;
        let sector = std::f32::consts::TAU / holes as f32;
        let hole_r = (rho * sector * 0.5 * 0.62).min((r1 - r0) * 0.36);
        let web = srgb(st.steel, 0.95 + st.steel_jitter * rnd(110, 0));
        let web_dark = srgb(st.steel, 0.7);
        let pt = |v: Vec2| web_at + Vec3::new(0.0, v.x, v.y);
        let polar = |rad: f32, a: f32| Vec2::new(rad * a.cos(), rad * a.sin());
        for i in 0..holes {
            let a0 = i as f32 * sector;
            let a1 = a0 + sector;
            let centre = polar(rho, a0 + sector * 0.5);
            // The sector's boundary as a dense closed polyline: inner arc, radial edge, outer
            // arc, radial edge.
            let mut boundary = Vec::with_capacity(40);
            for j in 0..12 {
                boundary.push(polar(r0, a0 + sector * j as f32 / 12.0));
            }
            for j in 0..8 {
                boundary.push(polar(r0 + (r1 - r0) * j as f32 / 8.0, a1));
            }
            for j in 0..12 {
                boundary.push(polar(r1, a1 - sector * j as f32 / 12.0));
            }
            for j in 0..8 {
                boundary.push(polar(r1 - (r1 - r0) * j as f32 / 8.0, a0));
            }
            // Ray directions: 16 even steps round the hole (a round hole, user 2026-12-12) plus
            // the four corner directions so the sector corners are kept exactly.
            let mut angles: Vec<f32> = (0..16)
                .map(|j| j as f32 / 16.0 * std::f32::consts::TAU)
                .collect();
            for corner in [polar(r0, a0), polar(r0, a1), polar(r1, a1), polar(r1, a0)] {
                let d = corner - centre;
                angles.push(d.y.atan2(d.x).rem_euclid(std::f32::consts::TAU));
            }
            angles.sort_by(|a, b| a.partial_cmp(b).unwrap());
            angles.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
            let hit = |dir: Vec2| {
                let mut best = f32::MAX;
                let count = boundary.len();
                for j in 0..count {
                    let (p, q) = (boundary[j], boundary[(j + 1) % count]);
                    let e = q - p;
                    let denom = dir.perp_dot(e);
                    if denom.abs() < 1e-9 {
                        continue;
                    }
                    let pc = p - centre;
                    let t = pc.perp_dot(e) / denom;
                    let u = pc.perp_dot(dir) / denom;
                    if t > 0.0 && (-1e-4..=1.0 + 1e-4).contains(&u) && t < best {
                        best = t;
                    }
                }
                centre + dir * best
            };
            let ring: Vec<Vec2> = angles
                .iter()
                .map(|&a| hit(Vec2::new(a.cos(), a.sin())))
                .collect();
            let hole: Vec<Vec2> = angles
                .iter()
                .map(|&a| centre + Vec2::new(a.cos(), a.sin()) * hole_r)
                .collect();
            let count = ring.len();
            for j in 0..count {
                let k = (j + 1) % count;
                for x in [w, -w] {
                    let off = Vec3::X * x;
                    m.quad(
                        pt(ring[j]) + off,
                        pt(ring[k]) + off,
                        pt(hole[k]) + off,
                        pt(hole[j]) + off,
                        web,
                        Vec3::X * (x * 1e3),
                    );
                }
                m.quad(
                    pt(hole[j]) + Vec3::X * w,
                    pt(hole[k]) + Vec3::X * w,
                    pt(hole[k]) - Vec3::X * w,
                    pt(hole[j]) - Vec3::X * w,
                    web_dark,
                    pt(centre),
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
        let centre = web_at + dir * (st.hub_radius + len * 0.5 - 0.01);
        let side = Vec3::X.cross(dir).normalize();
        m.obb(
            centre,
            Vec3::X * half,
            dir * (len * 0.5),
            side * 0.018,
            srgb(st.steel, 0.95 + st.steel_jitter * rnd(110, i as u64)),
        );
    }
    m.build()
}

// The round headlight (contrib `round-headlight`, notes/contrib/round-headlight.md): a 12 cm
// glowing lens in a short steel can with a bezel ring and a hood over its top half, like an old
// locomotive lamp. The can, bezel and hood are part of the tub mesh, so they take the cart's
// steel colour and follow its style; only the lens (`build_lantern`) glows.

/// A cart's headlight beam: where it points and its cone's inner and outer angles, radians.
pub struct Beam {
    pub aim: Vec3,
    pub inner: f32,
    pub outer: f32,
}

/// The player's beam (`lighting.rs`).
pub const HEADLIGHT_BEAM: Beam = Beam {
    aim: Vec3::new(0.0, -0.08, -1.0),
    inner: 0.35,
    outer: 0.6,
};
/// The runaway's beam (`runaway.rs`), a little narrower and flatter.
pub const RUNAWAY_BEAM: Beam = Beam {
    aim: Vec3::new(0.0, -0.06, -1.0),
    inner: 0.3,
    outer: 0.55,
};

/// Radius of the glowing glass, metres (12 cm across).
const LENS_RADIUS: f32 = 0.06;
/// The can: its radius, and how far it reaches back into the planks and forward from
/// `headlight_pos` (so the sloped front face never shows a gap behind it).
const CAN_RADIUS: f32 = 0.07;
const CAN_BACK: f32 = 0.06;
const CAN_FRONT: f32 = 0.05;
/// The bezel ring round the glass: inner and outer radius, and its front face.
const BEZEL_IN: f32 = 0.056;
const BEZEL_OUT: f32 = 0.078;
const BEZEL_FRONT: f32 = 0.064;
/// The lens sits just inside the bezel's front face.
const LENS_FRONT: f32 = 0.061;
const LENS_BACK: f32 = 0.053;
/// The hood: a curved visor over the top, from just above one side to just above the other,
/// reaching this far ahead of `headlight_pos`.
const HOOD_IN: f32 = 0.08;
const HOOD_OUT: f32 = 0.09;
const HOOD_FRONT: f32 = 0.10;
const HOOD_FROM: f32 = 0.26;
const SIDES: usize = 18;

/// The lamp's steel: the can, the bezel ring and the hood, round `st.headlight_pos()`.
fn lamp_case(m: &mut FlatMesh, st: &CartStyle) {
    let o = st.headlight_pos();
    let can = srgb(st.steel, 1.0);
    let bezel = srgb(st.steel, 1.3);
    let hood = srgb(st.steel, 0.85);
    let shade = srgb(st.steel, 0.55);
    m.prism(
        o + Vec3::Z * ((CAN_BACK - CAN_FRONT) * 0.5),
        Vec3::Z,
        CAN_RADIUS,
        (CAN_BACK + CAN_FRONT) * 0.5,
        SIDES,
        can,
        can,
    );
    m.annulus(
        o - Vec3::Z * ((CAN_FRONT + BEZEL_FRONT) * 0.5),
        Vec3::Z,
        BEZEL_IN,
        BEZEL_OUT,
        (BEZEL_FRONT - CAN_FRONT) * 0.5,
        SIDES,
        bezel,
        bezel,
    );
    // The hood, from angle HOOD_FROM over the top to π − HOOD_FROM.
    let n = 10;
    let at = |i: usize, r: f32, z: f32| {
        let a = HOOD_FROM + (std::f32::consts::PI - 2.0 * HOOD_FROM) * i as f32 / n as f32;
        o + Vec3::new(a.cos() * r, a.sin() * r, z)
    };
    let (zb, zf) = (CAN_BACK, -HOOD_FRONT);
    for i in 0..n {
        let j = i + 1;
        let up = (at(i, 1.0, 0.0) + at(j, 1.0, 0.0)) * 0.5 - o;
        // Outer and inner skins.
        m.quad(
            at(i, HOOD_OUT, zb),
            at(j, HOOD_OUT, zb),
            at(j, HOOD_OUT, zf),
            at(i, HOOD_OUT, zf),
            hood,
            o + up * 1e3,
        );
        m.quad(
            at(i, HOOD_IN, zb),
            at(j, HOOD_IN, zb),
            at(j, HOOD_IN, zf),
            at(i, HOOD_IN, zf),
            shade,
            o,
        );
        // Its front edge (the back is in the planks).
        m.quad(
            at(i, HOOD_IN, zf),
            at(j, HOOD_IN, zf),
            at(j, HOOD_OUT, zf),
            at(i, HOOD_OUT, zf),
            hood,
            o - Vec3::Z * 1e3,
        );
    }
    // The hood's two ends.
    for (i, side) in [(0, 1.0), (n, -1.0)] {
        let toward = at(i, 1.0, 0.0) + Vec3::new(side * 0.2, -1.0, 0.0) * 1e3;
        m.quad(
            at(i, HOOD_IN, zb),
            at(i, HOOD_OUT, zb),
            at(i, HOOD_OUT, zf),
            at(i, HOOD_IN, zf),
            hood,
            toward,
        );
    }
}

/// Headlight: the round glowing lens, centred on the origin (`headlight_pos`), facing −Z, just
/// inside its bezel. The steel round it is part of the tub mesh (`lamp_case`).
pub fn build_lantern() -> Mesh {
    let mut m = FlatMesh::new();
    m.prism(
        -Vec3::Z * ((LENS_FRONT + LENS_BACK) * 0.5),
        Vec3::Z,
        LENS_RADIUS,
        (LENS_FRONT - LENS_BACK) * 0.5,
        SIDES,
        Color::WHITE,
        Color::WHITE,
    );
    m.build()
}

// Christmas lights (contrib `christmas-lights`, notes/contrib/christmas-lights.md): in December a
// string of steady multicoloured C7 bulbs on a dark green wire swoops round the top rim, hook to
// hook. The bulbs glow (emissive) but light nothing.

/// The bulbs' colours in order round the rim (sRGB): red, green, blue, yellow, orange.
pub const LIGHT_COLOURS: [[f32; 3]; 5] = [
    [0.95, 0.08, 0.06],
    [0.1, 0.85, 0.2],
    [0.12, 0.3, 1.0],
    [1.0, 0.85, 0.1],
    [1.0, 0.45, 0.05],
];
/// Emissive strength of a bulb (its colour times this, linear), tuned by eye in the play-test.
pub const BULB_GLOW: f32 = 6.0;
/// Hooks along each side, as close to this far apart as the side allows, metres.
pub const HOOK_SPACING: f32 = 0.30;
/// Bulbs along each swoop, as close to this far apart as the swoop allows, metres.
pub const BULB_SPACING: f32 = 0.15;
/// How far the wire sags mid-swoop below its hooks, metres.
pub const LIGHT_DROOP: f32 = 0.04;
/// Clearance between the string and the steel at the top of the tub, metres.
const LIGHT_CLEAR: f32 = 0.02;
const WIRE_HALF: f32 = 0.003;
/// The bulbs and their sockets at 1.4× the first 3 cm C7 (contributor, play-test 2026-12-18:
/// *"the light color is perfect and the shape. I would like them to be a little bigger"*).
const BULB_SCALE: f32 = 1.4;
const SOCKET_LEN: f32 = 0.008 * BULB_SCALE;
const SOCKET_RADIUS: f32 = 0.0055 * BULB_SCALE;
/// The C7 bulb's profile from the socket down: (depth, radius) at the 3 cm size, scaled by
/// `BULB_SCALE` when built.
const BULB_PROFILE: [(f32, f32); 6] = [
    (0.0, 0.0045),
    (0.005, 0.0085),
    (0.013, 0.0095),
    (0.022, 0.0075),
    (0.027, 0.0035),
    (0.03, 0.0),
];

/// Where the string goes on a cart of style `st`, in the cart's local frame.
#[derive(Clone, Debug)]
pub struct LightLayout {
    /// Each swoop's two hooks, in order round the rim.
    pub spans: Vec<(Vec3, Vec3)>,
    /// Where each bulb's socket hangs from the wire, in order round the rim.
    pub bulbs: Vec<Vec3>,
}

/// A point on a swoop from hook `a` to hook `b` (`u` from 0 to 1): a parabola sagging
/// `LIGHT_DROOP` in the middle.
fn sag(a: Vec3, b: Vec3, u: f32) -> Vec3 {
    a.lerp(b, u) - Vec3::Y * (4.0 * LIGHT_DROOP * u * (1.0 - u))
}

/// The string's path: a rectangle just outside everything at the top of the tub (rim band, corner
/// caps, rim rivets), at the rim's height. The corners are hooks, the hooks on each side are
/// spaced evenly, and the bulbs evenly along each swoop.
pub fn light_layout(st: &CartStyle) -> LightLayout {
    let (yb, yt) = (st.tub_bottom, st.tub_top);
    // The highest steel (the caps' top), where the tapered walls reach furthest out.
    let top_y = if st.planks == 0 {
        yt
    } else {
        yt + st.rim_height * 0.5 + 0.012
    };
    let edge = |bottom: f32, top: f32| top + (top - bottom) / (yt - yb) * (top_y - yt);
    // How far the steel stands proud of the tub's corner edges (`build_tub`): the proudest top
    // plank, the rim band, then the caps or the rim's rivet heads.
    let reach = if st.planks == 0 {
        0.0
    } else {
        let shell_in = st.plank_thickness.max(0.02);
        let plank = (st.plank_thickness + st.plank_jitter - shell_in).max(0.0);
        let cap = if st.corner_len > 0.0 {
            (st.corner_thickness - st.strap_thickness).max(0.004)
        } else {
            0.0
        };
        let rivet = 0.002 + st.rivet_radius * 0.5;
        plank + st.strap_thickness + cap.max(rivet)
    };
    let hx = edge(st.half_width_bottom, st.half_width_top) + reach + LIGHT_CLEAR;
    let hz = edge(st.half_len_bottom, st.half_len_top) + reach + LIGHT_CLEAR;
    // The hooks sit at the rim's middle.
    let hook_y = yt;
    let corners = [
        Vec3::new(-hx, hook_y, hz),
        Vec3::new(hx, hook_y, hz),
        Vec3::new(hx, hook_y, -hz),
        Vec3::new(-hx, hook_y, -hz),
    ];
    let mut spans = Vec::new();
    let mut bulbs = Vec::new();
    for i in 0..4 {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        let n = ((a - b).length() / HOOK_SPACING).round().max(1.0) as usize;
        for j in 0..n {
            let (p, q) = (
                a.lerp(b, j as f32 / n as f32),
                a.lerp(b, (j + 1) as f32 / n as f32),
            );
            let k = ((p - q).length() / BULB_SPACING).round().max(1.0) as usize;
            for m in 0..k {
                bulbs.push(sag(p, q, (m as f32 + 0.5) / k as f32));
            }
            spans.push((p, q));
        }
    }
    LightLayout { spans, bulbs }
}

/// The dark green wire, swooping hook to hook, with a green socket over every bulb.
pub fn build_light_wire(st: &CartStyle) -> Mesh {
    let layout = light_layout(st);
    let mut m = FlatMesh::new();
    let green = Color::srgb(0.05, 0.2, 0.08);
    let green_dark = Color::srgb(0.03, 0.13, 0.05);
    const STEPS: usize = 8;
    for &(a, b) in &layout.spans {
        for s in 0..STEPS {
            let p = sag(a, b, s as f32 / STEPS as f32);
            let q = sag(a, b, (s + 1) as f32 / STEPS as f32);
            let dir = (q - p).normalize();
            let side = dir.cross(Vec3::Y).normalize();
            let up = side.cross(dir);
            m.obb(
                (p + q) * 0.5,
                dir * ((q - p).length() * 0.5 + WIRE_HALF),
                up * WIRE_HALF,
                side * WIRE_HALF,
                green,
            );
        }
    }
    for &p in &layout.bulbs {
        m.prism(
            p - Vec3::Y * (SOCKET_LEN * 0.5),
            Vec3::Y,
            SOCKET_RADIUS,
            SOCKET_LEN * 0.5,
            6,
            green,
            green_dark,
        );
    }
    m.build()
}

/// The bulbs of one colour (`colour` indexes `LIGHT_COLOURS`; every fifth bulb round the rim):
/// small rounded C7 bulbs hanging point-down under their sockets.
pub fn build_light_bulbs(st: &CartStyle, colour: usize) -> Mesh {
    let layout = light_layout(st);
    let mut m = FlatMesh::new();
    let col = srgb(LIGHT_COLOURS[colour % LIGHT_COLOURS.len()], 1.0);
    const SIDES: usize = 6;
    for (i, &socket) in layout.bulbs.iter().enumerate() {
        if i % LIGHT_COLOURS.len() != colour {
            continue;
        }
        let top = socket - Vec3::Y * SOCKET_LEN;
        let ring = |(d, r): (f32, f32)| -> Vec<Vec3> {
            let (d, r) = (d * BULB_SCALE, r * BULB_SCALE);
            (0..SIDES)
                .map(|k| {
                    let a = k as f32 / SIDES as f32 * std::f32::consts::TAU;
                    top + Vec3::new(a.cos() * r, -d, a.sin() * r)
                })
                .collect()
        };
        m.polygon(&ring(BULB_PROFILE[0]), col, top + Vec3::Y);
        for w in BULB_PROFILE.windows(2) {
            let (r0, r1) = (ring(w[0]), ring(w[1]));
            let axis = top - Vec3::Y * ((w[0].0 + w[1].0) * 0.5);
            for k in 0..SIDES {
                let j = (k + 1) % SIDES;
                let c = (r0[k] + r0[j] + r1[k] + r1[j]) * 0.25;
                let out = axis + (c - axis) * 1e3;
                if w[1].1 == 0.0 {
                    m.tri(r0[k], r0[j], r1[k], col, out);
                } else {
                    m.quad(r0[k], r0[j], r1[j], r1[k], col, out);
                }
            }
        }
    }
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
                println!("{name}: {:.0} mm between wheel and tub", c * 1000.0);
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

    /// The recess is what its slider says, on either side of the cart, until the web reaches the
    /// flange's back; nothing of the wheel then stands out behind.
    #[test]
    fn the_web_lies_as_deep_as_the_recess_says() {
        let own = CartStyle::default();
        let most = *CartStyle::RECESS.end();
        for (holes, recess) in [0, 4]
            .into_iter()
            .flat_map(|h| [*CartStyle::RECESS.start(), 0.03, 0.05, most].map(|r| (h, r)))
        {
            for thick in [*CartStyle::FLANGE_THICKNESS.start(), own.flange_thickness] {
                let st = CartStyle {
                    wheel_holes: holes,
                    recess,
                    flange_thickness: thick,
                    ..own
                };
                for inner in [1.0, -1.0] {
                    // Between hub and rim there is only the web.
                    let mesh = build_wheel(&st, inner);
                    let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
                    let at = at.as_float3().unwrap();
                    let (lo, hi) = (
                        st.hub_radius + 0.005,
                        st.wheel_radius - st.rim_depth - 0.005,
                    );
                    let web = at
                        .iter()
                        .filter(|p| (lo..hi).contains(&p[1].hypot(p[2])))
                        .map(|p| p[0] * inner);
                    let face = web.fold(f32::MAX, f32::min) + st.wheel_half_thickness;
                    if holes > 0 {
                        let room = st.wheel_inside() + st.wheel_half_thickness * 0.1 - 0.002;
                        assert!((face - recess.min(room)).abs() < 1e-4, "{recess}: {face}");
                    }
                    let back = at.iter().map(|p| p[0] * inner).fold(f32::MIN, f32::max);
                    assert!(back <= st.wheel_inside() + 1e-4, "{recess}: {back}");
                }
            }
        }
    }

    /// The flange's slider at its end leaves the default cart's wheels clear of the tub.
    #[test]
    fn the_thickest_flange_clears_the_tub() {
        let gap = |thick: f32| {
            let st = CartStyle {
                flange_thickness: thick,
                ..CartStyle::default()
            };
            st.wheel_clearance()
        };
        let most = *CartStyle::FLANGE_THICKNESS.end();
        assert!(gap(most) > 0.02, "{}", gap(most));
        // (And it is the flange that is measured.)
        assert!(((gap(0.01) - gap(most)) - (most - 0.01)).abs() < 1e-3);
    }

    /// The bulb's length below its socket, metres (about 4 cm).
    const BULB_LEN: f32 = 0.03 * BULB_SCALE;

    fn positions(mesh: &Mesh) -> Vec<Vec3> {
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .map(|p| p.iter().map(|&v| Vec3::from_array(v)).collect())
            .unwrap_or_default()
    }

    #[test]
    fn the_christmas_lights_build_on_every_preset() {
        for (name, st) in CartStyle::PRESETS {
            let layout = light_layout(&st);
            let wire = positions(&build_light_wire(&st));
            assert!(!wire.is_empty(), "{name}: no wire");
            assert!(
                wire.iter().all(|v| v.is_finite()),
                "{name}: wire not finite"
            );
            for c in 0..LIGHT_COLOURS.len() {
                let bulbs = positions(&build_light_bulbs(&st, c));
                assert!(!bulbs.is_empty(), "{name}: no bulbs of colour {c}");
                assert!(
                    bulbs.iter().all(|v| v.is_finite()),
                    "{name}: bulb not finite"
                );
                // Small droop: no bulb hangs more than the 4 cm sag plus its socket and length.
                let lowest = bulbs.iter().map(|v| v.y).fold(f32::MAX, f32::min);
                let floor = st.tub_top - LIGHT_DROOP - SOCKET_LEN - BULB_LEN - 0.001;
                assert!(lowest >= floor, "{name}: bulbs hang {lowest} < {floor}");
            }
            let lowest = wire.iter().map(|v| v.y).fold(f32::MAX, f32::min);
            let floor = st.tub_top - LIGHT_DROOP - SOCKET_LEN - 0.002;
            assert!(lowest >= floor, "{name}: wire sags {lowest} < {floor}");
            // Hooks about 30 cm apart, bulbs about 15 cm apart.
            for &(a, b) in &layout.spans {
                let d = (a - b).length();
                assert!((0.2..=0.4).contains(&d), "{name}: hooks {d} m apart");
            }
        }
        let planked = light_layout(&CartStyle::PRESETS[1].1);
        let n = planked.bulbs.len();
        assert!((25..=35).contains(&n), "Planked: {n} bulbs");
    }

    /// The round headlight on every preset: the lens is 12 cm across and sits inside its bezel,
    /// the hood stays under the rim, and no part of the steel is in either cart's beam (the
    /// spot lights at `beam_pos`, `HEADLIGHT_BEAM` and `RUNAWAY_BEAM`), so the lamp
    /// never shadows its own light.
    #[test]
    fn the_round_headlight_fits_and_stays_out_of_its_beam() {
        let lens = positions(&build_lantern());
        let r = lens
            .iter()
            .map(|v| v.truncate().length())
            .fold(0.0, f32::max);
        assert!((r - LENS_RADIUS).abs() < 1e-4 && (2.0 * r - 0.12).abs() < 1e-3);
        assert!(lens.iter().all(|v| v.z < 0.0 && v.z > -BEZEL_FRONT));
        for (name, st) in CartStyle::PRESETS {
            let mut case = FlatMesh::new();
            lamp_case(&mut case, &st);
            let case = positions(&case.build());
            let top = case.iter().map(|v| v.y).fold(f32::MIN, f32::max);
            assert!(top < st.tub_top - 0.1, "{name}: the hood reaches {top}");
            let light = st.beam_pos();
            for beam in [HEADLIGHT_BEAM, RUNAWAY_BEAM] {
                for v in &case {
                    let to = *v - light;
                    let angle = to.angle_between(beam.aim.normalize());
                    assert!(angle > beam.outer + 0.1, "{name}: steel at {v} in the beam");
                }
            }
        }
    }

    /// The L1 rule, nothing clips: every vertex of the string stays outside the tub at its own
    /// height (outside the box round every tub vertex within 3 cm of that height, which holds
    /// the rim, caps, rivets and straps) and clear of the headlight.
    #[test]
    fn the_christmas_lights_clear_the_tub() {
        for (name, st) in CartStyle::PRESETS {
            let tub = positions(&build_tub(&st));
            let lamp_pos = st.headlight_pos();
            let lamp: Vec<Vec3> = positions(&build_lantern())
                .into_iter()
                .map(|v| v + lamp_pos)
                .collect();
            let mut lights = positions(&build_light_wire(&st));
            for c in 0..LIGHT_COLOURS.len() {
                lights.extend(positions(&build_light_bulbs(&st, c)));
            }
            for v in lights {
                let (mut bx, mut bz) = (0.0f32, 0.0f32);
                for p in tub.iter().chain(&lamp) {
                    if (p.y - v.y).abs() < 0.03 {
                        bx = bx.max(p.x.abs());
                        bz = bz.max(p.z.abs());
                    }
                }
                assert!(
                    v.x.abs() > bx + 0.002 || v.z.abs() > bz + 0.002,
                    "{name}: light vertex {v} inside the tub ({bx}, {bz})"
                );
            }
        }
    }
}
