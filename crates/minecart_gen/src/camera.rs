//! The headless camera: a picture of any rock field from any eye, with the game's look, so a
//! pane can see a field without opening a window (RETRO "Retro of impl-w2" item 2; DECISIONS
//! 2026-12-20 "one headless camera for any field").
//!
//! The rock is the game's own: the field meshed by [`mesh_chunk_styled`] (faceted, in the
//! field's face colours: strata, floor dirt, ambient occlusion). The light is the game's,
//! approximated: its dim ambient, a lamp at the eye in place of the cart's headlight (all
//! round, so a look back is lit too; the wall lamps along a track are not drawn), and its grey
//! distance fog, 180 m to near-full. Two debug colours stay (user): rock seen from behind is
//! red (an open shell), and a ray that meets nothing within [`REACH`] is magenta (a missing
//! chunk, or open space).
//!
//! A [`Scene`] holds triangles in world space, binned in a grid so a ray only tests those near
//! its path; [`Scene::shoot`] runs the rows on every core. [`snapshot_field`] is the one-call
//! form for a field whose grid space is world space; `replay` builds its scene from the chunks
//! the game would hold.

use std::collections::HashMap;

use glam::DVec3;

use crate::mesh::{mesh_chunk_styled, ChunkCoord, ChunkMesh, Field, MeshStyle};

/// How far a ray looks, and how far round the eye [`snapshot_field`] meshes, metres. The fog
/// is over 99 % at 230 m, so nothing further would show.
pub const REACH: f64 = 260.0;
/// Half the vertical field of view, degrees.
pub const HALF_FOV_DEG: f64 = 40.0;
/// The near plane, metres.
const NEAR: f64 = 0.2;

// The game's light (`minecart::plugins::lighting`), scaled by Bevy's default exposure
// (EV100 9.7: 1 / (1.2 · 2^9.7) ≈ 1 / 998). Bevy's tone mapping is left out; values clamp.
const EXPOSURE: f64 = 1.0 / 997.7;
/// `AMBIENT_BRIGHTNESS` 420 and its colour (0.85, 0.88, 1.0), linear.
const AMBIENT: [f64; 3] = [
    0.6939 * 420.0 * EXPOSURE,
    0.7454 * 420.0 * EXPOSURE,
    420.0 * EXPOSURE,
];
/// The headlight: 3,000,000 lm (Bevy: candela = lumens / 4π), colour (1.0, 0.92, 0.75), range
/// 120 m. The lamp at the eye shines like it, all round.
const LAMP_CANDELA: f64 = 3_000_000.0 / (4.0 * std::f64::consts::PI) * EXPOSURE;
const LAMP_COLOUR: [f64; 3] = [1.0, 0.8308, 0.5225];
const LAMP_RANGE: f64 = 120.0;
/// The lamp lights nothing as if nearer than this, metres.
const LAMP_NEAREST: f64 = 3.0;
/// The linear luminance the tone curve takes to white.
const WHITE: f64 = 4.0;
/// `FOG_COLOR` (0.16, 0.16, 0.18) sRGB, and `FogFalloff::from_visibility_squared(180)`:
/// exponential squared, 95 % at 180 m.
const FOG_SRGB: [f64; 3] = [0.16, 0.16, 0.18];
const FOG_DENSITY: f64 = 1.730_818 / 180.0;

const MAGENTA: [u8; 3] = [255, 0, 255];

/// A coloured triangle drawn with the rock: rails, timber.
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    pub tri: [DVec3; 3],
    pub colour: [u8; 3],
}

/// One triangle of a scene: world space, linear colour.
#[derive(Clone, Copy, Debug)]
struct Face {
    tri: [DVec3; 3],
    colour: [f64; 3],
    /// Rock has a front and a back (the mesher winds every triangle with its normal into the
    /// air); paint is lit from either side.
    rock: bool,
}

/// The side of a bin of the scene's grid, metres.
const BIN: f64 = 1.6;

impl Default for Scene {
    fn default() -> Self {
        Self {
            faces: Vec::new(),
            bins: HashMap::new(),
            lamps: HashMap::new(),
            headlight: 1.0,
        }
    }
}

/// Triangles to take a picture of.
pub struct Scene {
    faces: Vec<Face>,
    bins: HashMap<[i32; 3], Vec<u32>>,
    /// Lamps along the tracks, by [`LAMP_BIN`].
    lamps: HashMap<[i32; 3], Vec<DVec3>>,
    /// How strong the lamp at the eye is, of the game's headlight.
    pub headlight: f64,
}

/// A track lamp lights this far, metres, and as strongly as this at one metre.
const TRACK_LAMP: (f64, f64) = (24.0, 26.0);
const LAMP_BIN: f64 = 24.0;

fn lamp_bin(p: DVec3) -> [i32; 3] {
    let q = (p / LAMP_BIN).floor();
    [q.x as i32, q.y as i32, q.z as i32]
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    /// Lamps that light what they can see near them.
    pub fn add_lamps(&mut self, at: impl IntoIterator<Item = DVec3>) {
        for p in at {
            self.lamps.entry(lamp_bin(p)).or_default().push(p);
        }
    }

    /// The light of the lamps on a spot whose face looks along `normal`.
    fn lamplight(&self, p: DVec3, normal: DVec3) -> f64 {
        let b = lamp_bin(p);
        let mut sum = 0.0;
        for i in 0..27 {
            let k = [b[0] + i % 3 - 1, b[1] + i / 3 % 3 - 1, b[2] + i / 9 - 1];
            for &l in self.lamps.get(&k).into_iter().flatten() {
                let v = l - p;
                let d = v.length();
                let cos = normal.dot(v / d);
                if d > TRACK_LAMP.0 || cos <= 0.0 {
                    continue;
                }
                let from = p + normal * 0.05;
                let way = l - from;
                let far = way.length();
                let shut = self
                    .trace(from, way / far)
                    .is_some_and(|hit| hit.0 < far - 0.4);
                if !shut {
                    let edge = (1.0 - (d / TRACK_LAMP.0).powi(4)).powi(2);
                    sum += TRACK_LAMP.1 / d.max(1.0).powi(2) * cos * edge;
                }
            }
        }
        sum
    }

    /// How many triangles the scene holds.
    pub fn len(&self) -> usize {
        self.faces.len()
    }

    pub fn is_empty(&self) -> bool {
        self.faces.is_empty()
    }

    fn push(&mut self, face: Face) {
        let i = self.faces.len() as u32;
        let lo = face.tri[0].min(face.tri[1]).min(face.tri[2]);
        let hi = face.tri[0].max(face.tri[1]).max(face.tri[2]);
        let (a, b) = (bin_of(lo), bin_of(hi));
        for x in a[0]..=b[0] {
            for y in a[1]..=b[1] {
                for z in a[2]..=b[2] {
                    self.bins.entry([x, y, z]).or_default().push(i);
                }
            }
        }
        self.faces.push(face);
    }

    /// A chunk's rock, its grid-space positions taken to the world by `to_world`.
    pub fn add_mesh(&mut self, m: &ChunkMesh, to_world: impl Fn(DVec3) -> DVec3) {
        let at =
            |p: [f32; 3]| to_world(m.origin + DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
        for (k, t) in m.positions.as_chunks::<3>().0.iter().enumerate() {
            let c = m.colors[k * 3];
            self.push(Face {
                tri: [at(t[0]), at(t[1]), at(t[2])],
                colour: c.map(|v| srgb_to_linear(v as f64)),
                rock: true,
            });
        }
    }

    /// Rails, timber: lit like the rock, in their own colours.
    pub fn add_paint(&mut self, paint: &[Paint]) {
        for p in paint {
            self.push(Face {
                tri: p.tri,
                colour: p.colour.map(|v| srgb_to_linear(v as f64 / 255.0)),
                rock: false,
            });
        }
    }

    /// The nearest triangle the ray from `eye` along `dir` (unit) meets within [`REACH`]: its
    /// distance, index and the dot of its normal with `dir`. Walks the grid's bins in order
    /// (Amanatides and Woo) and stops once the best hit is nearer than the next bin.
    fn trace(&self, eye: DVec3, dir: DVec3) -> Option<(f64, u32, f64)> {
        self.trace_of(eye, dir, false)
    }

    /// The nearest rock the ray from `eye` along `dir` meets within [`REACH`], as it is drawn:
    /// how far, and whether it is met from behind (the eye is in the rock). Timber and rails
    /// are looked through.
    pub fn rock_along(&self, eye: DVec3, dir: DVec3) -> Option<(f64, bool)> {
        (self.trace_of(eye, dir.normalize(), true)).map(|(t, _, facing)| (t, facing > 0.0))
    }

    /// [`Self::trace`], over the rock alone if asked.
    fn trace_of(&self, eye: DVec3, dir: DVec3, rock_only: bool) -> Option<(f64, u32, f64)> {
        let mut cell = bin_of(eye);
        let step = [dir.x, dir.y, dir.z].map(|d| if d > 0.0 { 1 } else { -1 });
        let mut t_max = [0.0f64; 3];
        let mut t_delta = [0.0f64; 3];
        for a in 0..3 {
            let d = dir[a];
            if d.abs() < 1e-12 {
                t_max[a] = f64::INFINITY;
                t_delta[a] = f64::INFINITY;
            } else {
                let edge = (cell[a] + i32::from(d > 0.0)) as f64 * BIN;
                t_max[a] = (edge - eye[a]) / d;
                t_delta[a] = BIN / d.abs();
            }
        }
        let mut best: Option<(f64, u32, f64)> = None;
        loop {
            let exit = t_max[0].min(t_max[1]).min(t_max[2]);
            if let Some(list) = self.bins.get(&cell) {
                for &i in list {
                    if rock_only && !self.faces[i as usize].rock {
                        continue;
                    }
                    if let Some((t, facing)) = ray_tri(eye, dir, &self.faces[i as usize].tri) {
                        if best.is_none_or(|b| t < b.0) {
                            best = Some((t, i, facing));
                        }
                    }
                }
            }
            if best.is_some_and(|b| b.0 <= exit) || exit > REACH {
                return best.filter(|b| b.0 <= REACH);
            }
            let a = if t_max[0] <= t_max[1] && t_max[0] <= t_max[2] {
                0
            } else if t_max[1] <= t_max[2] {
                1
            } else {
                2
            };
            cell[a] += step[a];
            t_max[a] += t_delta[a];
        }
    }

    /// The picture from `eye` looking along `forward`, `w` by `h`, row by row (sRGB).
    pub fn shoot(&self, eye: DVec3, forward: DVec3, (w, h): (usize, usize)) -> Vec<[u8; 3]> {
        let forward = forward.normalize();
        let mut right = forward.cross(DVec3::Y);
        if right.length_squared() < 1e-9 {
            right = forward.cross(DVec3::X);
        }
        let right = right.normalize();
        let up = right.cross(forward);
        let tan = HALF_FOV_DEG.to_radians().tan();
        par_rows(h, |j| {
            (0..w)
                .map(|i| {
                    let u = (2.0 * (i as f64 + 0.5) / w as f64 - 1.0) * tan * w as f64 / h as f64;
                    let v = (1.0 - 2.0 * (j as f64 + 0.5) / h as f64) * tan;
                    let dir = (forward + right * u + up * v).normalize();
                    match self.trace(eye, dir) {
                        None => MAGENTA,
                        Some((t, i, facing)) => {
                            let f = &self.faces[i as usize];
                            if f.rock && facing > 0.0 {
                                // Rock seen from behind: the shell is open in front of it.
                                let fade = (1.0 - t / 220.0).clamp(0.15, 1.0);
                                [
                                    ((0.35 + 0.65 * facing) * fade * 235.0).max(90.0) as u8,
                                    0,
                                    0,
                                ]
                            } else {
                                let lamps = if self.lamps.is_empty() {
                                    0.0
                                } else {
                                    let n = (f.tri[1] - f.tri[0]).cross(f.tri[2] - f.tri[0]);
                                    let n = n.normalize_or_zero() * -facing.signum();
                                    self.lamplight(eye + dir * t, n)
                                };
                                light(f.colour, t, facing.abs(), self.headlight, lamps)
                            }
                        }
                    }
                })
                .collect::<Vec<_>>()
        })
        .into_iter()
        .flatten()
        .collect()
    }
}

/// A face of linear colour `colour`, `t` metres from the eye, its normal at `cos` to the ray:
/// the game's ambient, the lamp at the eye, the fog, then a tone curve. sRGB out.
fn light(colour: [f64; 3], t: f64, cos: f64, headlight: f64, lamps: f64) -> [u8; 3] {
    let window = (1.0 - (t / LAMP_RANGE).powi(4)).max(0.0).powi(2);
    // The game's headlight is on the cart, a few metres from any wall the camera sees; a lamp
    // in the eye itself would blow out the wall beside it.
    let lamp = lamps
        + headlight * LAMP_CANDELA / t.max(LAMP_NEAREST).powi(2) * window * cos
            / std::f64::consts::PI;
    let fog = 1.0 - (-(t * FOG_DENSITY).powi(2)).exp();
    let mut lit = [0.0; 3];
    for k in 0..3 {
        let c = colour[k] * (AMBIENT[k] + lamp * LAMP_COLOUR[k]);
        lit[k] = c + (srgb_to_linear(FOG_SRGB[k]) - c) * fog;
    }
    // Bevy tone-maps (TonyMcMapface): here an extended Reinhard on the luminance, nearly
    // straight in the dark and rolling off to white at `WHITE`.
    let l = 0.2126 * lit[0] + 0.7152 * lit[1] + 0.0722 * lit[2];
    let scale = if l > 1e-9 {
        (1.0 + l / (WHITE * WHITE)) / (1.0 + l)
    } else {
        1.0
    };
    lit.map(|c| (linear_to_srgb((c * scale).clamp(0.0, 1.0)) * 255.0).round() as u8)
}

fn bin_of(p: DVec3) -> [i32; 3] {
    [
        (p.x / BIN).floor() as i32,
        (p.y / BIN).floor() as i32,
        (p.z / BIN).floor() as i32,
    ]
}

fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f64) -> f64 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// Where the ray from `eye` along `dir` meets the triangle beyond the near plane: the
/// distance and how the triangle faces the ray (the dot of its normal with `dir`).
#[inline]
fn ray_tri(eye: DVec3, dir: DVec3, tri: &[DVec3; 3]) -> Option<(f64, f64)> {
    let (e1, e2) = (tri[1] - tri[0], tri[2] - tri[0]);
    let hh = dir.cross(e2);
    let a = e1.dot(hh);
    if a.abs() < 1e-12 {
        return None;
    }
    let sv = eye - tri[0];
    let uu = sv.dot(hh) / a;
    if !(0.0..=1.0).contains(&uu) {
        return None;
    }
    let q = sv.cross(e1);
    let vv = dir.dot(q) / a;
    if vv < 0.0 || uu + vv > 1.0 {
        return None;
    }
    let t = e2.dot(q) / a;
    (t > NEAR).then(|| (t, e1.cross(e2).normalize().dot(dir)))
}

thread_local! {
    static ALONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Does `f` on this thread and no other: inside it [`par_rows`] shares nothing out. For work
/// beside a running game, which must not take every core at once.
pub fn alone<T>(f: impl FnOnce() -> T) -> T {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            ALONE.set(self.0);
        }
    }
    let _back = Back(ALONE.replace(true));
    f()
}

/// `f(i)` for `i` in `0..n` on every core ([`alone`]: on this one), in order.
pub fn par_rows<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    if ALONE.get() {
        return (0..n).map(f).collect();
    }
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut out: Vec<(usize, T)> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if i >= n {
                            return mine;
                        }
                        mine.push((i, f(i)));
                    }
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, t)| t).collect()
}

/// Every chunk whose cube comes within `radius` of `centre`.
pub fn chunks_within(centre: DVec3, radius: f64, cell: f64) -> Vec<ChunkCoord> {
    let half_diag = ChunkCoord::size(cell) * 0.5 * 3f64.sqrt();
    crate::mesh::chunks_touching(
        centre - DVec3::splat(radius),
        centre + DVec3::splat(radius),
        cell,
    )
    .filter(|c| c.centre(cell).distance(centre) <= radius + half_diag)
    .collect()
}

/// `mesh(c)` for every chunk on every core; the empty ones left out.
pub fn mesh_chunks(
    coords: &[ChunkCoord],
    mesh: impl Fn(ChunkCoord) -> ChunkMesh + Sync,
) -> Vec<ChunkMesh> {
    par_rows(coords.len(), |i| mesh(coords[i]))
        .into_iter()
        .filter(|m| !m.is_empty())
        .collect()
}

/// The triangles of the chunks that hold rock in sight of `eye` within `reach`: `rays` looks
/// spread evenly over every way, each marched through the air until it meets rock (the
/// field's density taken as a rough distance, metres). A chunk counts whole once any look
/// ends in it, so this is over what is seen, never under.
///
/// Two counts: all round (what would have to be built), and in the chunks a look within
/// `cone_deg` of `ahead` ends in (what a camera looking down the track has in view at once).
pub fn triangles_in_sight<F: Field + Sync>(
    field: &F,
    eye: DVec3,
    ahead: DVec3,
    cone_deg: f64,
    reach: f64,
    rays: usize,
    cell: f64,
) -> (usize, usize) {
    let golden = std::f64::consts::PI * (3.0 - 5f64.sqrt());
    let cone = cone_deg.to_radians().cos();
    let ends = par_rows(rays, |i| {
        let y = 1.0 - 2.0 * (i as f64 + 0.5) / rays as f64;
        let r = (1.0 - y * y).sqrt();
        let a = golden * i as f64;
        let dir = DVec3::new(r * a.cos(), y, r * a.sin());
        let mut t = 0.0;
        while t < reach {
            let d = field.density(eye + dir * t);
            if d >= 0.0 {
                // A surface on a chunk's border is meshed on both sides of it.
                return Some((
                    [
                        ChunkCoord::of_point(eye + dir * t, cell),
                        ChunkCoord::of_point(eye + dir * (t + cell), cell),
                    ],
                    dir.dot(ahead) >= cone,
                ));
            }
            t += (0.6 * d.abs()).clamp(0.5 * cell, 3.0);
        }
        None
    });
    let mut seen: std::collections::BTreeMap<ChunkCoord, bool> = Default::default();
    for (chunks, in_front) in ends.into_iter().flatten() {
        for c in chunks {
            *seen.entry(c).or_default() |= in_front;
        }
    }
    let coords: Vec<(ChunkCoord, bool)> = seen.into_iter().collect();
    let each = par_rows(coords.len(), |i| {
        mesh_chunk_styled(field, coords[i].0, cell, MeshStyle::Lattice).triangles()
    });
    let all = each.iter().sum();
    let front = coords
        .iter()
        .zip(&each)
        .filter(|((_, in_front), _)| *in_front)
        .map(|(_, n)| *n)
        .sum();
    (all, front)
}

/// The picture of `field` (its grid space the world's) from `eye` along `forward`, `size`
/// pixels, with `paint` among the rock: every chunk within [`REACH`] of the eye meshed in
/// `style` with cells of `cell` metres.
pub fn snapshot_field<F: Field>(
    field: &F,
    cell: f64,
    style: MeshStyle,
    eye: DVec3,
    forward: DVec3,
    paint: &[Paint],
    size: (usize, usize),
) -> Vec<[u8; 3]> {
    let mut scene = Scene::new();
    for m in mesh_chunks(&chunks_within(eye, REACH, cell), |c| {
        mesh_chunk_styled(field, c, cell, style)
    }) {
        scene.add_mesh(&m, |p| p);
    }
    scene.add_paint(paint);
    scene.shoot(eye, forward, size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::BlockClass;

    /// A room: air inside a box 20 m across and 8 m tall, rock round it, its faces mid grey.
    struct Room;

    impl Field for Room {
        fn density(&self, p: DVec3) -> f64 {
            let d = (p - DVec3::new(0.0, 4.0, 0.0)).abs() - DVec3::new(10.0, 4.0, 10.0);
            d.max_element()
        }
        fn shade(&self, _c: DVec3, _n: DVec3) -> [f32; 3] {
            [0.5, 0.5, 0.5]
        }
        fn classify(&self, centre: DVec3, half_diag: f64) -> BlockClass {
            if self.density(centre) > half_diag + 1.0 {
                BlockClass::Solid
            } else {
                BlockClass::Mixed
            }
        }
    }

    #[test]
    fn a_room_seen_from_inside_is_lit_rock_all_round() {
        let eye = DVec3::new(0.3, 2.0, 0.2);
        for look in [DVec3::X, -DVec3::Z, DVec3::new(0.3, -1.0, 0.1), DVec3::Y] {
            let px = snapshot_field(&Room, 0.8, MeshStyle::Lattice, eye, look, &[], (64, 36));
            assert_eq!(px.len(), 64 * 36);
            assert!(!px.contains(&MAGENTA), "a closed room has no hole ({look})");
            assert!(
                px.iter().all(|p| p[1] != 0 || p[2] != 0),
                "no rock from behind"
            );
            // Grey rock, lit: brighter than the fog, not blown out.
            let mean = px.iter().map(|p| p[0] as f64).sum::<f64>() / px.len() as f64;
            assert!((60.0..250.0).contains(&mean), "{look}: mean {mean}");
        }
    }

    #[test]
    fn a_room_seen_from_outside_is_red_and_open_space_magenta() {
        // From inside the rock, looking at the room: its walls face away from the eye.
        let px = snapshot_field(
            &Room,
            0.8,
            MeshStyle::Lattice,
            DVec3::new(-14.0, 4.0, 0.0),
            DVec3::X,
            &[],
            (32, 18),
        );
        let centre = px[9 * 32 + 16];
        assert!(
            centre[0] >= 90 && centre[1] == 0 && centre[2] == 0,
            "{centre:?}"
        );
        // Nothing at all within reach: magenta.
        let scene = Scene::new();
        assert!(scene
            .shoot(DVec3::ZERO, DVec3::X, (4, 4))
            .iter()
            .all(|p| *p == MAGENTA));
    }

    #[test]
    fn the_nearest_face_wins_and_paint_shows_from_both_sides() {
        let quad = |x: f64, colour: [u8; 3]| {
            let (a, b, c, d) = (
                DVec3::new(x, -50.0, -50.0),
                DVec3::new(x, 50.0, -50.0),
                DVec3::new(x, 50.0, 50.0),
                DVec3::new(x, -50.0, 50.0),
            );
            [
                Paint {
                    tri: [a, b, c],
                    colour,
                },
                Paint {
                    tri: [a, c, d],
                    colour,
                },
            ]
        };
        let mut scene = Scene::new();
        scene.add_paint(&quad(30.0, [0, 0, 255]));
        scene.add_paint(&quad(10.0, [255, 0, 0]));
        let px = scene.shoot(DVec3::ZERO, DVec3::X, (8, 8));
        assert!(
            px.iter().all(|p| p[0] > p[2]),
            "the red quad is nearer: {:?}",
            px[0]
        );
        let back = scene.shoot(DVec3::new(40.0, 0.0, 0.0), -DVec3::X, (8, 8));
        assert!(
            back.iter().all(|p| p[2] > p[0]),
            "from behind, the blue one: {:?}",
            back[0]
        );
    }
}
