//! Flat-shaded mesh building. Every face gets its own vertices and a face normal, so the look is
//! faceted with no textures (SPEC §9). Colours are per-face vertex colours multiplied by a white
//! material.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::PrimitiveTopology;

/// Accumulates faces and turns them into a `Mesh`.
#[derive(Default)]
pub struct FlatMesh {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
}

impl FlatMesh {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    /// Push a triangle, winding it so its normal points toward `toward`.
    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, color: Color, toward: Vec3) {
        let mut n = (b - a).cross(c - a);
        if n.length_squared() < 1e-12 {
            return;
        }
        let centroid = (a + b + c) / 3.0;
        let (b, c) = if n.dot(toward - centroid) < 0.0 {
            n = -n;
            (c, b)
        } else {
            (b, c)
        };
        let n = n.normalize().to_array();
        let col = color.to_linear().to_f32_array();
        for p in [a, b, c] {
            self.positions.push(p.to_array());
            self.normals.push(n);
            self.colors.push(col);
        }
    }

    /// Push a quad `a b c d` (in loop order) as two triangles facing `toward`.
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: Color, toward: Vec3) {
        self.tri(a, b, c, color, toward);
        self.tri(a, c, d, color, toward);
    }

    /// A convex polygon fan, facing `toward`.
    pub fn polygon(&mut self, pts: &[Vec3], color: Color, toward: Vec3) {
        for i in 1..pts.len().saturating_sub(1) {
            self.tri(pts[0], pts[i], pts[i + 1], color, toward);
        }
    }

    /// Closed box from 8 corners: `b` bottom ring (loop order), `t` top ring (same order).
    /// All faces face away from the box centre. `skip_top` leaves the top open.
    pub fn hexahedron(
        &mut self,
        b: [Vec3; 4],
        t: [Vec3; 4],
        color: Color,
        skip_top: bool,
        inward: bool,
    ) {
        let centre = (b.iter().sum::<Vec3>() + t.iter().sum::<Vec3>()) / 8.0;
        let far = |c: Vec3| {
            if inward {
                centre
            } else {
                centre + (c - centre) * 1e3
            }
        };
        let face = |m: &mut Self, p: [Vec3; 4]| {
            let c = (p[0] + p[1] + p[2] + p[3]) / 4.0;
            m.quad(p[0], p[1], p[2], p[3], color, far(c));
        };
        face(self, [b[0], b[1], b[2], b[3]]);
        if !skip_top {
            face(self, [t[0], t[1], t[2], t[3]]);
        }
        for i in 0..4 {
            let j = (i + 1) % 4;
            face(self, [b[i], b[j], t[j], t[i]]);
        }
    }

    /// A tetrahedron from four points, every face wound outward.
    pub fn tetra(&mut self, p: [Vec3; 4], color: Color) {
        for i in 0..4 {
            let (a, b, c) = (p[(i + 1) % 4], p[(i + 2) % 4], p[(i + 3) % 4]);
            let centroid = (a + b + c) / 3.0;
            self.tri(a, b, c, color, centroid + (centroid - p[i]) * 1e3);
        }
    }

    /// An oriented box: `centre ± hx ± hy ± hz`, where the three vectors are half-extents along
    /// the box's own axes (not necessarily orthogonal to the world axes).
    pub fn obb(&mut self, centre: Vec3, hx: Vec3, hy: Vec3, hz: Vec3, color: Color) {
        let b = [
            centre - hy - hx - hz,
            centre - hy + hx - hz,
            centre - hy + hx + hz,
            centre - hy - hx + hz,
        ];
        let t = b.map(|p| p + hy * 2.0);
        self.hexahedron(b, t, color, false, false);
    }

    /// A square-sawn timber with rough-hewn faces (R10 fix, user 2026-12-17: "render the wood
    /// frame pieces the same way as we are the railroad ties"): the box `centre ± hx ± hy ± hz`
    /// (`hz` along the timber), its four long edges broken into rows about [`HEWN_ROW`] long
    /// whose vertices sink into the wood by up to `relief` along the edge's inward diagonal;
    /// each face is a strip of facets between two edges with the ties' per-facet brightness
    /// jitter, the ends flat. Deterministic from `seed`.
    #[allow(clippy::too_many_arguments)]
    pub fn hewn_beam(
        &mut self,
        centre: Vec3,
        hx: Vec3,
        hy: Vec3,
        hz: Vec3,
        color: Color,
        relief: f32,
        color_jitter: f32,
        seed: (u64, u64),
    ) {
        let len = hz.length() * 2.0;
        let rows = ((len / HEWN_ROW).ceil() as usize).clamp(1, 12);
        // The four edges in loop order around the axis.
        let corners = [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let mut pts = Vec::with_capacity(4 * (rows + 1));
        for (e, (sx, sy)) in corners.iter().enumerate() {
            let inward = -(hx * *sx + hy * *sy).normalize_or_zero();
            for j in 0..=rows {
                let t = j as f32 / rows as f32;
                let row = seed.1.wrapping_mul(97).wrapping_add(e as u64);
                let sink = relief * 0.5 * (1.0 + jitter(seed.0, row, 300 + j as u64));
                pts.push(centre + hx * *sx + hy * *sy + hz * (2.0 * t - 1.0) + inward * sink);
            }
        }
        let p = |e: usize, j: usize| pts[(e % 4) * (rows + 1) + j];
        let base = color.to_srgba();
        for e in 0..4 {
            let (sx0, sy0) = corners[e];
            let (sx1, sy1) = corners[(e + 1) % 4];
            let out = hx * ((sx0 + sx1) * 0.5) + hy * ((sy0 + sy1) * 0.5);
            for j in 0..rows {
                let row = seed.1.wrapping_mul(97).wrapping_add(50 + e as u64);
                let f = 1.0 + color_jitter * jitter(seed.0, row, 400 + j as u64);
                let c = Color::srgb(
                    (base.red * f).clamp(0.0, 1.0),
                    (base.green * f).clamp(0.0, 1.0),
                    (base.blue * f).clamp(0.0, 1.0),
                );
                self.quad(
                    p(e, j),
                    p(e + 1, j),
                    p(e + 1, j + 1),
                    p(e, j + 1),
                    c,
                    centre + out * 1e3,
                );
            }
        }
        self.quad(p(0, 0), p(1, 0), p(2, 0), p(3, 0), color, centre - hz * 1e3);
        self.quad(
            p(0, rows),
            p(1, rows),
            p(2, rows),
            p(3, rows),
            color,
            centre + hz * 1e3,
        );
    }

    /// A slab with a rough-hewn outer surface. `a0 → b0` is the inner face's bottom edge and
    /// `a1 → b1` its top edge; `normal` points out of the slab and `thick` is the nominal
    /// thickness. The outer face is `cols × rows` facets whose shared vertices sink into the
    /// wood by up to `relief` (never out of it, so a strap laid at `thick` touches the ridges);
    /// every facet also gets a small brightness jitter on top of its own flat-shaded normal. The
    /// inner face is skipped (it sits on something). Deterministic from `seed`.
    #[allow(clippy::too_many_arguments)]
    pub fn hewn_slab(
        &mut self,
        [a0, b0, a1, b1]: [Vec3; 4],
        normal: Vec3,
        thick: f32,
        relief: f32,
        cols: usize,
        rows: usize,
        color: Color,
        color_jitter: f32,
        seed: (u64, u64),
    ) {
        let cols = cols.max(1);
        let rows = rows.max(1);
        let inner = |i: usize, j: usize| {
            let u = i as f32 / cols as f32;
            let v = j as f32 / rows as f32;
            a0.lerp(b0, u).lerp(a1.lerp(b1, u), v)
        };
        let mut outer = Vec::with_capacity((cols + 1) * (rows + 1));
        for j in 0..=rows {
            for i in 0..=cols {
                let sink =
                    relief * 0.5 * (1.0 + jitter(seed.0, seed.1 * 97 + j as u64, 300 + i as u64));
                outer.push(inner(i, j) + normal * (thick - sink));
            }
        }
        let o = |i: usize, j: usize| outer[j * (cols + 1) + i];
        let centre = (a0 + b0 + a1 + b1) * 0.25 + normal * (thick * 0.5);
        let along = (b0 - a0).normalize_or_zero();
        let up = ((a1 - a0) + (b1 - b0)).normalize_or_zero();
        let base = color.to_srgba();
        for j in 0..rows {
            for i in 0..cols {
                let f = 1.0
                    + color_jitter * jitter(seed.0, seed.1 * 97 + 50 + j as u64, 400 + i as u64);
                let c = Color::srgb(
                    (base.red * f).clamp(0.0, 1.0),
                    (base.green * f).clamp(0.0, 1.0),
                    (base.blue * f).clamp(0.0, 1.0),
                );
                self.quad(
                    o(i, j),
                    o(i + 1, j),
                    o(i + 1, j + 1),
                    o(i, j + 1),
                    c,
                    centre + normal * 1e3,
                );
            }
        }
        for i in 0..cols {
            self.quad(
                inner(i, 0),
                inner(i + 1, 0),
                o(i + 1, 0),
                o(i, 0),
                color,
                centre - up * 1e3,
            );
            self.quad(
                inner(i, rows),
                inner(i + 1, rows),
                o(i + 1, rows),
                o(i, rows),
                color,
                centre + up * 1e3,
            );
        }
        let mut end = vec![a0];
        end.extend((0..=rows).map(|j| o(0, j)));
        end.push(a1);
        self.polygon(&end, color, centre - along * 1e3);
        let mut end = vec![b0];
        end.extend((0..=rows).map(|j| o(cols, j)));
        end.push(b1);
        self.polygon(&end, color, centre + along * 1e3);
    }

    /// A flat ring (annulus) between `r_in` and `r_out` around `axis`, `half_len` thick: the two
    /// annular faces plus the inner and outer cylinder walls. Used for spoked wheels.
    #[allow(clippy::too_many_arguments)]
    pub fn annulus(
        &mut self,
        centre: Vec3,
        axis: Vec3,
        r_in: f32,
        r_out: f32,
        half_len: f32,
        sides: usize,
        color: Color,
        face_color: Color,
    ) {
        let axis = axis.normalize();
        let u = axis.any_orthonormal_vector();
        let v = axis.cross(u);
        let ring = |off: f32, r: f32| -> Vec<Vec3> {
            (0..sides)
                .map(|i| {
                    let a = i as f32 / sides as f32 * std::f32::consts::TAU;
                    centre + axis * off + (u * a.cos() + v * a.sin()) * r
                })
                .collect()
        };
        let (o0, o1) = (ring(-half_len, r_out), ring(half_len, r_out));
        let (i0, i1) = (ring(-half_len, r_in), ring(half_len, r_in));
        let far = 1e3;
        for i in 0..sides {
            let j = (i + 1) % sides;
            let c = (o0[i] + o0[j] + o1[j] + o1[i]) / 4.0;
            self.quad(
                o0[i],
                o0[j],
                o1[j],
                o1[i],
                color,
                centre + (c - centre) * far,
            );
            // Inner wall faces the axis.
            self.quad(i0[i], i0[j], i1[j], i1[i], color, centre);
            // Annular faces.
            self.quad(o0[i], o0[j], i0[j], i0[i], face_color, centre - axis * far);
            self.quad(o1[i], o1[j], i1[j], i1[i], face_color, centre + axis * far);
        }
    }

    /// A regular prism (low-poly wheel) around `axis` through `centre`.
    #[allow(clippy::too_many_arguments)]
    pub fn prism(
        &mut self,
        centre: Vec3,
        axis: Vec3,
        radius: f32,
        half_len: f32,
        sides: usize,
        color: Color,
        cap_color: Color,
    ) {
        let axis = axis.normalize();
        let u = axis.any_orthonormal_vector();
        let v = axis.cross(u);
        let ring = |off: f32| -> Vec<Vec3> {
            (0..sides)
                .map(|i| {
                    let a = i as f32 / sides as f32 * std::f32::consts::TAU;
                    centre + axis * off + (u * a.cos() + v * a.sin()) * radius
                })
                .collect()
        };
        let r0 = ring(-half_len);
        let r1 = ring(half_len);
        let far = 1e3;
        for i in 0..sides {
            let j = (i + 1) % sides;
            let c = (r0[i] + r0[j] + r1[j] + r1[i]) / 4.0;
            self.quad(
                r0[i],
                r0[j],
                r1[j],
                r1[i],
                color,
                centre + (c - centre) * far,
            );
        }
        self.polygon(&r0, cap_color, centre - axis * far);
        self.polygon(&r1, cap_color, centre + axis * far);
    }

    pub fn build(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
    }
}

/// Length of a hewn timber's facet rows along the timber, metres.
pub const HEWN_ROW: f32 = 0.8;

/// Deterministic per-face jitter in `[-1, 1]` from a few integers (splitmix64 finaliser).
pub fn jitter(a: u64, b: u64, c: u64) -> f32 {
    let mut z = a
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F))
        .wrapping_add(c.wrapping_mul(0x1656_67B1_9E37_79F9));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f32 / (1u64 << 53) as f32 * 2.0 - 1.0
}

/// Grey with a per-face brightness jitter.
pub fn jittered_grey(base: f32, amount: f32, a: u64, b: u64, c: u64) -> Color {
    let g = (base + amount * jitter(a, b, c)).clamp(0.0, 1.0);
    Color::srgb(g, g, g * 1.02)
}

/// Material that shows vertex colours, rough and flat.
pub fn flat_material(metallic: f32, roughness: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: roughness,
        metallic,
        reflectance: 0.2,
        ..default()
    }
}
