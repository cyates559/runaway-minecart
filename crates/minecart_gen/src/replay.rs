//! The yard's track ridden without a window ([`Replay`]): it plans, resolves switches, plugs cut
//! stubs and drops track behind the way the game streams it, so its density field is the rock the
//! game holds; [`snapshot_with`] takes a picture of it. And the small tools every headless
//! picture uses: beams as paint, and PNG files with a small copy beside them.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use glam::DVec3;

pub use crate::camera::Paint;
use crate::camera::{mesh_chunks, Scene, REACH};
use crate::density::{DensityField, DensityParams};
use crate::mesh::{mesh_chunk_styled, ChunkCoord};
use crate::track::{PlanParams, Planner, SegmentId, Track};

/// A ride replayed the way the game streams it: the plan kept 400 m ahead and capped at the
/// first open frog, each switch resolved at its frog with the recorded route, cut stubs
/// plugged, track dropped 120 m behind.
pub struct Replay {
    pub track: Track,
    pub planner: Planner,
    pub field: DensityField,
    known: HashMap<SegmentId, f64>,
    plugged: HashSet<SegmentId>,
    /// The chunks the game would hold a mesh of: every chunk a known segment has listed, until
    /// all of its touches are 120 m behind (value: the last arc length touching it). Filled
    /// only while [`Self::track_held`] is set.
    pub held: HashMap<ChunkCoord, f64>,
    pub track_held: bool,
    /// How far the ride has come.
    pub s: f64,
}

impl Replay {
    /// A ride on `params`' track (the test yard's: `PlanParams::yard`).
    pub fn with_params(seed: u64, params: PlanParams) -> Self {
        let planner = Planner::new(seed, params);
        let space = *planner.space();
        Replay {
            track: Track::new(),
            field: DensityField::with_space(seed, DensityParams::default(), space.params),
            planner,
            known: Default::default(),
            plugged: Default::default(),
            held: Default::default(),
            track_held: false,
            s: 0.0,
        }
    }

    fn sync(&mut self) {
        let present: HashMap<_, _> = self
            .track
            .drawn_segments()
            .map(|g| (g.id, g.s_end()))
            .collect();
        let gone: Vec<_> = self
            .known
            .keys()
            .filter(|id| !present.contains_key(id))
            .copied()
            .collect();
        for id in gone {
            self.known.remove(&id);
            self.field.carve.discard_segment(id);
        }
        for (id, end) in &present {
            match self.known.get(id) {
                Some(k) if *end < k - 1e-6 => {
                    self.known.insert(*id, *end);
                    self.field.carve.truncate_segment(*id, *end);
                }
                Some(_) => {}
                None => {
                    self.known.insert(*id, *end);
                    let seg = self.track.segment_by_id(*id).unwrap();
                    self.field.add_segment(seg);
                }
            }
        }
        let stubs: Vec<_> = self
            .track
            .segments()
            .filter(|g| g.stub && g.ends_dead() && !self.plugged.contains(&g.id))
            .map(|g| g.id)
            .collect();
        for id in stubs {
            self.plugged.insert(id);
            let seg = self.track.segment_by_id(id).unwrap();
            self.field.add_plug(seg);
        }
    }

    /// Ride to `stop`, taking every switch's default route.
    pub fn ride(&mut self, stop: f64) {
        if self.s == 0.0 {
            self.s = self.planner.params.start_s;
        }
        while self.s < stop {
            self.planner.maintain(&mut self.track, self.s);
            self.planner.extend_ahead(&mut self.track, self.s + 400.0);
            self.sync();
            if let Some(sw) = self.track.next_switch().copied() {
                if self.s >= sw.frog_s {
                    self.planner
                        .resolve_route(&mut self.track, sw.id, sw.default_route, false);
                    self.sync();
                }
            }
            self.track.drop_before(self.s - 120.0);
            self.sync();
            if self.track_held {
                for id in self.known.keys() {
                    for (c, _, s_max) in self.field.chunks_of_segment(*id) {
                        let e = self.held.entry(c).or_insert(s_max);
                        *e = e.max(s_max);
                    }
                }
                let s = self.s;
                self.held.retain(|_, s_max| *s_max >= s - 120.0);
            }
            self.field.carve.forget_before(self.s - 1000.0);
            self.s += 2.0;
        }
    }
}

// ---- pictures ---------------------------------------------------------------------------------

/// A square-sawn beam from `a` to `b`, `w` wide and `h` tall about `up`, as [`Paint`].
pub fn paint_beam(a: DVec3, b: DVec3, up: DVec3, w: f64, h: f64, colour: [u8; 3]) -> Vec<Paint> {
    let axis = (b - a).normalize_or_zero();
    let mut side = axis.cross(up);
    if side.length_squared() < 1e-6 {
        side = axis.cross(DVec3::X);
    }
    let side = side.normalize() * (w * 0.5);
    let up = side.cross(axis).normalize() * (h * 0.5);
    let c = |k: usize| {
        (if k & 1 != 0 { b } else { a })
            + (if k & 2 != 0 { side } else { -side })
            + (if k & 4 != 0 { up } else { -up })
    };
    let mut out = Vec::with_capacity(12);
    for q in [
        [0, 1, 3, 2],
        [4, 6, 7, 5],
        [0, 4, 5, 1],
        [2, 3, 7, 6],
        [0, 2, 6, 4],
        [1, 5, 7, 3],
    ] {
        for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
            out.push(Paint {
                tri: t.map(c),
                colour,
            });
        }
    }
    out
}

/// Timber beams ([`crate::timber`]) as [`Paint`], in the ties' wood with a little variation
/// from beam to beam.
pub fn paint_timber(beams: &[crate::timber::Beam]) -> Vec<Paint> {
    let mut out = Vec::with_capacity(beams.len() * 12);
    for b in beams {
        if b.is_empty() {
            continue;
        }
        let (k0, k1, k2) = b.key;
        let j = (crate::rng::hash3(k0, k1, k2) >> 40) as f64 / (1u64 << 24) as f64;
        let base = 0.38 + 0.09 * (2.0 * j - 1.0);
        let colour = if k2 == crate::timber::STEEL_KEY {
            [150, 150, 160]
        } else {
            [base, base * 0.72, base * 0.5].map(|c| (c.sqrt() * 255.0) as u8)
        };
        out.extend(paint_beam(b.a, b.b, b.up, b.w, b.h, colour));
    }
    out
}

/// The headless camera ([`crate::camera`]) over the chunks the game would hold
/// ([`Replay::held`]): the picture from `eye` looking along `forward`, row by row, with the
/// game's rock, light and fog, and `paint` drawn among the rock (lit like it, in its own
/// colours). Rock seen from behind (an open shell: a chunk is missing in front of it) is red,
/// nothing at all magenta.
pub fn snapshot_with(
    r: &Replay,
    eye: DVec3,
    forward: DVec3,
    paint: &[Paint],
    size: (usize, usize),
) -> Vec<[u8; 3]> {
    let cell = r.field.params.cell_size;
    let style = r.field.params.mesh_style;
    let half_diag = ChunkCoord::size(cell) * 0.5 * 3f64.sqrt();
    let near: Vec<ChunkCoord> = r
        .held
        .keys()
        .copied()
        .filter(|c| r.field.to_world(c.centre(cell)).distance(eye) < REACH + half_diag)
        .collect();
    let field = &r.field;
    let mut scene = Scene::new();
    for m in mesh_chunks(&near, |c| {
        mesh_chunk_styled(&field.chunk_field(c), c, cell, style)
    }) {
        scene.add_mesh(&m, |p| field.to_world(p));
    }
    scene.add_paint(paint);
    scene.shoot(eye, forward, size)
}

/// An RGB picture (`pixels` row by row, `w` by `h`) as a PNG file's bytes: stored
/// (uncompressed) deflate blocks, so the crate needs no image library. For this module's
/// pictures and any other headless tool's (a map of a seed).
pub fn png(pixels: &[[u8; 3]], w: usize, h: usize) -> Vec<u8> {
    let mut raw = Vec::with_capacity((w * 3 + 1) * h);
    for y in 0..h {
        raw.push(0u8);
        for x in 0..w {
            raw.extend_from_slice(&pixels[y * w + x]);
        }
    }
    let mut z = vec![0x78u8, 0x01];
    let mut i = 0;
    while i < raw.len() {
        let n = (raw.len() - i).min(65535);
        let last = i + n == raw.len();
        z.push(u8::from(last));
        z.extend_from_slice(&(n as u16).to_le_bytes());
        z.extend_from_slice(&(!(n as u16)).to_le_bytes());
        z.extend_from_slice(&raw[i..i + n]);
        i += n;
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in &raw {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    fn crc32(data: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for &b in data {
            crc ^= b as u32;
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut chunk = |kind: &[u8; 4], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut c = Vec::with_capacity(4 + data.len());
        c.extend_from_slice(kind);
        c.extend_from_slice(data);
        out.extend_from_slice(&c);
        out.extend_from_slice(&crc32(&c).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(b"IHDR", &ihdr);
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    out
}

/// The longer edge of a small copy, in pixels (see [`write_png`]).
pub const SMALL_EDGE: usize = 800;

/// A picture shrunk by a whole factor, each pixel the mean of a block, until its longer edge
/// is at most `max_edge`. A picture already that small comes back as it is.
pub fn shrink(
    pixels: &[[u8; 3]],
    w: usize,
    h: usize,
    max_edge: usize,
) -> (Vec<[u8; 3]>, usize, usize) {
    let k = w.max(h).div_ceil(max_edge.max(1)).max(1);
    if k == 1 {
        return (pixels.to_vec(), w, h);
    }
    let (sw, sh) = (w.div_ceil(k), h.div_ceil(k));
    let mut out = Vec::with_capacity(sw * sh);
    for sy in 0..sh {
        for sx in 0..sw {
            let (mut sum, mut n) = ([0u32; 3], 0u32);
            for y in sy * k..((sy + 1) * k).min(h) {
                for x in sx * k..((sx + 1) * k).min(w) {
                    let p = pixels[y * w + x];
                    for c in 0..3 {
                        sum[c] += p[c] as u32;
                    }
                    n += 1;
                }
            }
            out.push([(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8]);
        }
    }
    (out, sw, sh)
}

/// Writes a picture to `path` and a small copy beside it, `<name>-small.png` (longer edge at
/// most [`SMALL_EDGE`]), and returns the small copy's path. A pane reads the small one: a
/// picture costs context by its pixels, and the full one is for a person's eyes (RETRO
/// "impl-r10-5" item 4).
pub fn write_png(path: &Path, pixels: &[[u8; 3]], w: usize, h: usize) -> std::io::Result<PathBuf> {
    std::fs::write(path, png(pixels, w, h))?;
    write_small(path, pixels, w, h)
}

/// Writes only the small copy [`write_png`] puts beside the picture at `path`, and returns its
/// path.
pub fn write_small(
    path: &Path,
    pixels: &[[u8; 3]],
    w: usize,
    h: usize,
) -> std::io::Result<PathBuf> {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let small = path.with_file_name(format!("{stem}-small.png"));
    let (px, sw, sh) = shrink(pixels, w, h, SMALL_EDGE);
    std::fs::write(&small, png(&px, sw, sh))?;
    Ok(small)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_png_is_a_png() {
        let bytes = png(&[[255, 0, 0], [0, 255, 0], [0, 0, 255], [9, 9, 9]], 2, 2);
        assert_eq!(
            &bytes[..8],
            &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]
        );
        assert_eq!(&bytes[12..16], b"IHDR");
        assert_eq!(&bytes[bytes.len() - 8..bytes.len() - 4], b"IEND");
    }

    #[test]
    fn a_small_copy_is_the_mean_of_its_blocks() {
        // 5 by 3 down to at most 2 on the longer edge: blocks of 3, the last column 2 wide.
        let mut px = vec![[0u8, 0, 0]; 15];
        for (i, p) in px.iter_mut().enumerate() {
            *p = [(i % 5) as u8 * 10, 90, 0];
        }
        let (small, w, h) = shrink(&px, 5, 3, 2);
        assert_eq!((w, h), (2, 1));
        assert_eq!(small, vec![[10, 90, 0], [35, 90, 0]]);
        // Already small enough: untouched.
        assert_eq!(shrink(&px, 5, 3, 5), (px.clone(), 5, 3));

        let dir = std::env::temp_dir().join(format!("minecart-small-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let big = vec![[7u8, 8, 9]; 1600 * 1000];
        let small = write_png(&dir.join("top.png"), &big, 1600, 1000).unwrap();
        assert_eq!(small, dir.join("top-small.png"));
        let bytes = std::fs::read(&small).unwrap();
        assert_eq!(&bytes[16..24], &[0, 0, 3, 32, 0, 0, 1, 244], "800 by 500");
        assert!(dir.join("top.png").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
