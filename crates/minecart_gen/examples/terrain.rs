//! Offline look at the R8 density field and mesher, no window needed:
//!
//! ```text
//! cargo run -p minecart_gen --example terrain -- --seed 1 --dist 800            # chunk counts, triangles, timing
//! cargo run -p minecart_gen --example terrain -- --seed 1 --slice 120           # ASCII cross-section at s = 120 m
//! cargo run -p minecart_gen --example terrain -- --seed 1 --plan 300            # ASCII plan view (top down) of the floor level around s = 300 m
//! cargo run -p minecart_gen --example terrain -- --seed 1 --obj out.obj --dist 300   # the meshed chunks as a Wavefront OBJ
//! cargo run -p minecart_gen --example terrain -- --seed 1 --render shot.png --at 120  # a software render from the chase camera at s = 120 m
//! cargo run -p minecart_gen --example terrain -- --seed 1 --render shot.png --at 120 --tilt 50  # the same, the view tilted 50 deg up (a sky cut's rim)
//! ```

use glam::DVec3;
use minecart_gen::density::{leaf_ends, level_basis, DensityField, DensityParams};
use minecart_gen::mesh::{mesh_chunk_styled, ChunkCoord, MeshStyle};
use minecart_gen::track::{PlanParams, Planner, Track};

/// `--exact-ao`: the R8 occlusion probes (the field re-evaluated at every probe) instead of
/// the R9 grid probes, for look comparisons.
struct ExactAo<'a>(minecart_gen::density::ChunkField<'a>);

impl minecart_gen::mesh::Field for ExactAo<'_> {
    fn density(&self, p: DVec3) -> f64 {
        self.0.density(p)
    }
    fn shade(&self, c: DVec3, n: DVec3) -> [f32; 3] {
        self.0.shade(c, n)
    }
    fn classify(&self, c: DVec3, h: f64) -> minecart_gen::mesh::BlockClass {
        self.0.classify(c, h)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut seed = 1u64;
    let mut dist = 800.0;
    let mut slice: Option<f64> = None;
    let mut plan: Option<f64> = None;
    let mut obj: Option<String> = None;
    let mut render: Option<String> = None;
    let mut ats: Vec<f64> = Vec::new();
    let mut end_views: Vec<f64> = Vec::new();
    let mut cell: Option<f64> = None;
    let mut yaw: Option<f64> = None;
    let mut pitch: Option<f64> = None;
    let mut dither: Option<f64> = None;
    let mut style = MeshStyle::Smooth;
    let mut exact_ao = false;
    let mut tilt_deg: f64 = 0.0;
    let mut no_space = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--seed" => {
                i += 1;
                seed = args[i].parse().unwrap();
            }
            "--dist" => {
                i += 1;
                dist = args[i].parse().unwrap();
            }
            "--slice" => {
                i += 1;
                slice = Some(args[i].parse().unwrap());
            }
            "--plan" => {
                i += 1;
                plan = Some(args[i].parse().unwrap());
            }
            "--obj" => {
                i += 1;
                obj = Some(args[i].clone());
            }
            "--render" => {
                i += 1;
                render = Some(args[i].clone());
            }
            "--at" => {
                i += 1;
                ats.push(args[i].parse().unwrap());
            }
            "--cell" => {
                i += 1;
                cell = Some(args[i].parse().unwrap());
            }
            "--lattice" => style = MeshStyle::Lattice,
            "--exact-ao" => exact_ao = true,
            "--honeycomb" => style = MeshStyle::Honeycomb,
            "--wedges" => style = MeshStyle::Wedges,
            "--pyramids" => style = MeshStyle::Pyramids,
            "--bcc" => style = MeshStyle::Bcc,
            "--bcc-lattice" => style = MeshStyle::BccLattice,
            "--yaw" => {
                i += 1;
                yaw = Some(args[i].parse().unwrap());
            }
            "--tilt" => {
                i += 1;
                tilt_deg = args[i].parse().unwrap();
            }
            "--pitch" => {
                i += 1;
                pitch = Some(args[i].parse().unwrap());
            }
            "--dither" => {
                i += 1;
                dither = Some(args[i].parse().unwrap());
            }
            "--end-view" => {
                i += 1;
                end_views.push(args[i].parse().unwrap());
            }
            "--no-space" => no_space = true,
            other => eprintln!("unknown argument {other}"),
        }
        i += 1;
    }
    let mut params = DensityParams::default();
    if let Some(c) = cell {
        params.cell_size = c;
    }
    if let Some(v) = yaw {
        params.grid_yaw_deg = v;
        params.grid_yaw_seeded_deg = 0.0;
    }
    if let Some(v) = pitch {
        params.grid_pitch_deg = v;
    }
    if let Some(v) = dither {
        params.dither = v;
    }
    params.mesh_style = style;
    let t0 = std::time::Instant::now();
    let mut track = Track::new();
    let mut planner = Planner::new(seed, PlanParams::default());
    planner.extend_to(&mut track, PlanParams::default().start_s + dist);
    let plan_ms = t0.elapsed().as_secs_f64() * 1e3;
    let t1 = std::time::Instant::now();
    for seg in track.segments() {
        if seg.ends_dead() {
            println!(
                "dead end: segment {:?} {} ends at s = {:.0} m ({})",
                seg.id,
                seg.piece.name(),
                seg.s_end(),
                if seg.info.kind == minecart_gen::track::BranchKind::Trap {
                    "trap"
                } else {
                    "not a trap"
                }
            );
        }
    }
    let space = minecart_gen::space::SpaceParams {
        enabled: !no_space,
        ..Default::default()
    };
    let field = DensityField::new_with_space(&track, seed, params, space);
    for sp in field
        .carve
        .space
        .open_spans(0.0, PlanParams::default().start_s + dist)
    {
        println!(
            "open span: {:?} {} from {:.0} to {:.0} m ({:.0} m)",
            sp.kind,
            sp.index,
            sp.s0,
            sp.s1,
            sp.s1 - sp.s0
        );
    }
    let ends = leaf_ends(&track);
    let chunks = field.chunks(&ends);
    let all = field.chunks(&[]).len();
    let field_ms = t1.elapsed().as_secs_f64() * 1e3;
    println!(
        "seed {seed}: {} segments to {dist:.0} m ({} open leaves) planned in {plan_ms:.0} ms; {} pills, {} chunks ({} before the leaf-end exclusion), field in {field_ms:.0} ms",
        track.len(),
        ends.len(),
        field.carve.samples.len(),
        chunks.len(),
        all
    );

    if let Some(s) = slice {
        let seg = track.segment_at(s).expect("s on the track");
        let f = seg.eval(s);
        let (right, up) = level_basis(f.tangent);
        println!("cross-section at s = {s:.0} m ({}), 0.25 m per column, 0.25 m per row; # rock, . air, = rails, + axis", seg.piece.name());
        let mut y = 5.0;
        while y >= -3.0 {
            let mut line = String::new();
            let mut x = -5.5;
            while x <= 5.5 {
                let p = f.pos + right * x + up * y;
                let d = field.density(p);
                let c = if (y.abs() < 0.13) && ((x - 0.45).abs() < 0.13 || (x + 0.45).abs() < 0.13)
                {
                    '='
                } else if (y - 0.8).abs() < 0.13 && x.abs() < 0.13 {
                    '+'
                } else if d > 0.0 {
                    '#'
                } else {
                    '.'
                };
                line.push(c);
                x += 0.25;
            }
            println!("{y:5.2} {line}");
            y -= 0.25;
        }
    }

    if let Some(s) = plan {
        let seg = track.segment_at(s).expect("s on the track");
        let f = seg.eval(s);
        let (right, _) = level_basis(f.tangent);
        let fwd = f.tangent;
        println!("plan view around s = {s:.0} m at rail height, 0.5 m per cell, 40 m along x 24 m across; # rock, . air, | track");
        let mut a = 20.0;
        while a >= -20.0 {
            let mut line = String::new();
            let mut x = -12.0;
            while x <= 12.0 {
                let p = f.pos + fwd * a + right * x;
                let near = track.segments().any(|sg| {
                    sg.samples
                        .iter()
                        .step_by(2)
                        .any(|smp| smp.frame.pos.distance_squared(p) < 0.36)
                });
                let c = if near {
                    '|'
                } else if field.density(p) > 0.0 {
                    '#'
                } else {
                    '.'
                };
                line.push(c);
                x += 0.5;
            }
            println!("{a:6.1} {line}");
            a -= 0.5;
        }
    }

    // Mesh everything, single-threaded, for the cost figures (and the OBJ).
    let t2 = std::time::Instant::now();
    let mut tris = 0usize;
    let mut empty = 0usize;
    let mut worst = (0.0f64, ChunkCoord(0, 0, 0));
    let mut slow: Vec<(f64, ChunkCoord, usize, usize)> = Vec::new();
    let mut obj_text = String::new();
    let mut vcount = 0usize;
    let mut all_tris: Vec<([DVec3; 3], [f32; 3])> = Vec::new();
    for &c in &chunks {
        let tc = std::time::Instant::now();
        let cf = field.chunk_field(c);
        let cands = cf.candidates();
        let m = if exact_ao {
            mesh_chunk_styled(&ExactAo(cf), c, params.cell_size, style)
        } else {
            mesh_chunk_styled(&cf, c, params.cell_size, style)
        };
        let ms = tc.elapsed().as_secs_f64() * 1e3;
        if ms > worst.0 {
            worst = (ms, c);
        }
        slow.push((ms, c, cands, m.triangles()));
        if m.is_empty() {
            empty += 1;
        }
        tris += m.triangles();
        if render.is_some() {
            for t in 0..m.triangles() {
                let v = |k: usize| {
                    let p = m.positions[t * 3 + k];
                    field.to_world(DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64) + m.origin)
                };
                all_tris.push(([v(0), v(1), v(2)], m.colors[t * 3]));
            }
        }
        if obj.is_some() {
            for p in &m.positions {
                let w =
                    field.to_world(DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64) + m.origin);
                obj_text.push_str(&format!("v {:.3} {:.3} {:.3}\n", w.x, w.y, w.z));
            }
            for t in 0..m.triangles() {
                let b = vcount + t * 3 + 1;
                obj_text.push_str(&format!("f {} {} {}\n", b, b + 1, b + 2));
            }
            vcount += m.positions.len();
        }
    }
    let mesh_ms = t2.elapsed().as_secs_f64() * 1e3;
    slow.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (ms, c, cands, tris) in slow.iter().take(6) {
        let centre = field
            .to_world(c.origin(params.cell_size) + DVec3::splat(0.5 * 32.0 * params.cell_size));
        println!("slow chunk {c:?}: {ms:.0} ms, {cands} candidate pills, {tris} triangles, centre {:.0} {:.0} {:.0}", centre.x, centre.y, centre.z);
    }
    println!(
        "meshed {} chunks of {:.2} m cells ({:?}, {empty} empty) = {tris} triangles ({} per chunk, {:.0} per metre of plan) in {mesh_ms:.0} ms single-threaded ({:.1} ms per chunk, worst {:.1} ms at {:?}); ~{:.0} MB of vertex data",
        chunks.len(),
        params.cell_size,
        style,
        tris / chunks.len().max(1),
        tris as f64 / dist,
        mesh_ms / chunks.len().max(1) as f64,
        worst.0,
        worst.1,
        tris as f64 * 3.0 * 40.0 / 1e6
    );
    if let Some(path) = obj {
        std::fs::write(&path, obj_text).unwrap();
        println!("wrote {path}");
    }
    if let Some(path) = render {
        if ats.is_empty() && end_views.is_empty() {
            ats.push(60.0);
        }
        let dead: Vec<_> = track.segments().filter(|sg| sg.ends_dead()).collect();
        let mut views: Vec<(String, &minecart_gen::track::Segment, f64)> = Vec::new();
        for at in ats {
            views.push((
                format!("{at:.0}"),
                track.segment_at(at).expect("s on the track"),
                at,
            ));
        }
        for back in end_views {
            let sg = dead.first().expect("a dead end in the plan");
            views.push((format!("end{back:.0}"), sg, sg.s_end() - back));
        }
        for (tag, seg, at) in views {
            let path = if path.contains("{}") {
                path.replace("{}", &tag)
            } else {
                path.clone()
            };
            let f = seg.eval(at);
            let (_, up) = level_basis(f.tangent);
            // The chase camera: 5.8 m back, 2 m up, looking at a point 12 m ahead at axis height.
            let eye = f.pos - f.tangent * 5.8 + up * 2.0;
            let mut look = seg.eval((at + 12.0).min(seg.s_end())).pos + up * 0.8;
            if tilt_deg != 0.0 {
                // Tilt the view up about the eye (a sky cut's rim, a hall's crown).
                let d = look - eye;
                let fwd = d.normalize();
                let (s_t, c_t) = tilt_deg.to_radians().sin_cos();
                look = eye + (fwd * c_t + up * s_t) * d.length();
            }
            let img = raster::render(&all_tris, eye, look, 960, 540, 70.0, &track);
            std::fs::write(&path, raster::png(&img, 960, 540)).unwrap();
            println!(
                "rendered {} triangles from s = {at:.0} m to {path}",
                all_tris.len()
            );
        }
    }
}

/// A tiny software rasteriser (z-buffer, flat faces lit by a headlight at the eye plus an
/// ambient term, grey fog) and a PNG writer with stored deflate blocks: the pane cannot see
/// the screen, this can.
mod raster {
    use glam::DVec3;
    use minecart_gen::track::Track;

    pub fn render(
        tris: &[([DVec3; 3], [f32; 3])],
        eye: DVec3,
        look: DVec3,
        w: usize,
        h: usize,
        fov_deg: f64,
        track: &Track,
    ) -> Vec<[u8; 3]> {
        let fwd = (look - eye).normalize();
        let right = fwd.cross(DVec3::Y).normalize();
        let up = right.cross(fwd);
        let focal = (h as f64 * 0.5) / (fov_deg.to_radians() * 0.5).tan();
        let fog = [0.16f32, 0.16, 0.18];
        let mut color = vec![fog; w * h];
        let mut depth = vec![f64::INFINITY; w * h];
        let project = |p: DVec3| -> Option<(f64, f64, f64)> {
            let d = p - eye;
            let z = d.dot(fwd);
            if z < 0.2 {
                return None;
            }
            let x = d.dot(right) / z * focal + w as f64 * 0.5;
            let y = -d.dot(up) / z * focal + h as f64 * 0.5;
            Some((x, y, z))
        };
        let eye_v = eye.as_vec3();
        let mut shade_tri = |v: &[DVec3; 3], c: [f32; 3], emissive: bool| {
            let (Some(a), Some(b), Some(cc)) = (project(v[0]), project(v[1]), project(v[2])) else {
                return;
            };
            let n = (v[1] - v[0])
                .cross(v[2] - v[0])
                .normalize_or_zero()
                .as_vec3();
            let centre = ((v[0] + v[1] + v[2]) / 3.0).as_vec3();
            let to_eye = eye_v - centre;
            let dist = to_eye.length();
            let l = to_eye / dist.max(1e-3);
            // Headlight from the eye (inverse-square, 60 m range) + ambient, then fog.
            let lambert = n.dot(l).max(0.0);
            let head = 40.0 / (dist * dist + 16.0) * lambert;
            let amb = 0.45;
            let fog_t = (1.0 - (-(dist / 120.0).powi(2) * 1.6).exp()).clamp(0.0, 1.0);
            let lit = |k: usize| {
                let v = if emissive {
                    c[k]
                } else {
                    c[k] * (amb + head).min(1.4)
                };
                v * (1.0 - fog_t) + fog[k] * fog_t
            };
            let col = [lit(0), lit(1), lit(2)];
            let min_x = a.0.min(b.0).min(cc.0).floor().max(0.0) as i64;
            let max_x = a.0.max(b.0).max(cc.0).ceil().min(w as f64 - 1.0) as i64;
            let min_y = a.1.min(b.1).min(cc.1).floor().max(0.0) as i64;
            let max_y = a.1.max(b.1).max(cc.1).ceil().min(h as f64 - 1.0) as i64;
            if min_x > max_x || min_y > max_y {
                return;
            }
            let area = (b.0 - a.0) * (cc.1 - a.1) - (b.1 - a.1) * (cc.0 - a.0);
            if area.abs() < 1e-9 {
                return;
            }
            for py in min_y..=max_y {
                for px in min_x..=max_x {
                    let (x, y) = (px as f64 + 0.5, py as f64 + 0.5);
                    let w0 = ((b.0 - x) * (cc.1 - y) - (b.1 - y) * (cc.0 - x)) / area;
                    let w1 = ((cc.0 - x) * (a.1 - y) - (cc.1 - y) * (a.0 - x)) / area;
                    let w2 = 1.0 - w0 - w1;
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                        continue;
                    }
                    // Perspective-correct depth.
                    let z = 1.0 / (w0 / a.2 + w1 / b.2 + w2 / cc.2);
                    let i = py as usize * w + px as usize;
                    if z < depth[i] {
                        depth[i] = z;
                        color[i] = col;
                    }
                }
            }
        };
        for (v, c) in tris {
            shade_tri(v, *c, false);
        }
        // The rails as thin dark-steel ribbons, so the track reads in the picture.
        for seg in track.segments() {
            for pair in seg.samples.windows(2) {
                for side in [-0.45, 0.45] {
                    let (f0, f1) = (&pair[0].frame, &pair[1].frame);
                    let a = f0.pos + f0.right * side;
                    let b = f1.pos + f1.right * side;
                    let o = f0.right * 0.035;
                    shade_tri(&[a - o, a + o, b + o], [0.75, 0.75, 0.8], false);
                    shade_tri(&[a - o, b + o, b - o], [0.75, 0.75, 0.8], false);
                }
            }
        }
        color
            .iter()
            .map(|c| {
                let to8 = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                [to8(c[0]), to8(c[1]), to8(c[2])]
            })
            .collect()
    }

    pub fn png(pixels: &[[u8; 3]], w: usize, h: usize) -> Vec<u8> {
        let mut raw = Vec::with_capacity((w * 3 + 1) * h);
        for y in 0..h {
            raw.push(0u8);
            for x in 0..w {
                raw.extend_from_slice(&pixels[y * w + x]);
            }
        }
        // zlib stream of stored (uncompressed) deflate blocks.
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
}
