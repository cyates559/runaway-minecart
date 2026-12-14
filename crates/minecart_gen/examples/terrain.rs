//! Offline look at the R8 density field and mesher, no window needed:
//!
//! ```text
//! cargo run -p minecart_gen --example terrain -- --seed 1 --dist 800            # chunk counts, triangles, timing
//! cargo run -p minecart_gen --example terrain -- --seed 1 --slice 120           # ASCII cross-section at s = 120 m
//! cargo run -p minecart_gen --example terrain -- --seed 1 --plan 300            # ASCII plan view (top down) of the floor level around s = 300 m
//! cargo run -p minecart_gen --example terrain -- --seed 1 --obj out.obj --dist 300   # the meshed chunks as a Wavefront OBJ
//! ```

use glam::DVec3;
use minecart_gen::density::{leaf_ends, level_basis, DensityField, DensityParams};
use minecart_gen::mesh::{mesh_chunk, ChunkCoord};
use minecart_gen::track::{PlanParams, Planner, Track};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut seed = 1u64;
    let mut dist = 800.0;
    let mut slice: Option<f64> = None;
    let mut plan: Option<f64> = None;
    let mut obj: Option<String> = None;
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
            other => eprintln!("unknown argument {other}"),
        }
        i += 1;
    }
    let params = DensityParams::default();
    let t0 = std::time::Instant::now();
    let mut track = Track::new();
    let mut planner = Planner::new(seed, PlanParams::default());
    planner.extend_to(&mut track, PlanParams::default().start_s + dist);
    let plan_ms = t0.elapsed().as_secs_f64() * 1e3;
    let t1 = std::time::Instant::now();
    let field = DensityField::new(&track, seed, params);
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
                let c = if (y.abs() < 0.13) && ((x - 0.45).abs() < 0.13 || (x + 0.45).abs() < 0.13) {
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
                let near = track
                    .segments()
                    .any(|sg| sg.samples.iter().step_by(2).any(|smp| smp.frame.pos.distance_squared(p) < 0.36));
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
    let mut obj_text = String::new();
    let mut vcount = 0usize;
    for &c in &chunks {
        let tc = std::time::Instant::now();
        let m = mesh_chunk(&field.chunk_field(c), c, params.cell_size);
        let ms = tc.elapsed().as_secs_f64() * 1e3;
        if ms > worst.0 {
            worst = (ms, c);
        }
        if m.is_empty() {
            empty += 1;
        }
        tris += m.triangles();
        if obj.is_some() {
            for p in &m.positions {
                let w = DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64) + m.origin;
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
    println!(
        "meshed {} chunks ({empty} empty) = {tris} triangles ({} per chunk) in {mesh_ms:.0} ms single-threaded ({:.1} ms per chunk, worst {:.1} ms at {:?}); ~{:.0} MB of vertex data",
        chunks.len(),
        tris / chunks.len().max(1),
        mesh_ms / chunks.len().max(1) as f64,
        worst.0,
        worst.1,
        tris as f64 * 3.0 * 40.0 / 1e6
    );
    if let Some(path) = obj {
        std::fs::write(&path, obj_text).unwrap();
        println!("wrote {path}");
    }
}
