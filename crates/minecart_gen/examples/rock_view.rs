//! Pictures of the new mine's rock from the cart (round `mine-2`), with its track, timber and
//! lamps, without a window.
//!
//! ```text
//! cargo run --release -p minecart_gen --example rock_view -- --seed 3 --at 1,0,2 --look 1 --out dir
//! ```
//!
//! Without `--shots` it writes a sheet's worth of looks along the most open line and prints
//! where each is; `--shots 4:120,4:150:-20` takes those alone: line, metre, and degrees to look
//! aside (left below 0) and down. `--kinds 2` only says which kind of place stands where in that layer. `--wide 960` is the width. Without `--look` the place gets its own kind of rock;
//! `--coarse 64` draws the rock farther than that from the first shot with cells twice as wide.

use glam::DVec3;
use minecart_gen::camera::{mesh_chunks, Paint, Scene};
use minecart_gen::choose::{timber_of, By};
use minecart_gen::density::level_basis;
use minecart_gen::mesh::{chunks_touching, mesh_chunk_styled, ChunkCoord, MeshStyle};
use minecart_gen::mine::rock::{Digging, Look, Rock, CELL};
use minecart_gen::mine::{Id, Places, Settings};
use minecart_gen::replay::{paint_beam, png};
use minecart_gen::supports::Rock as _;

fn text(name: &str) -> Option<String> {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1)
}
fn num(name: &str, or: f64) -> f64 {
    text(name).and_then(|v| v.parse().ok()).unwrap_or(or)
}

const WOOD: [u8; 3] = [133, 92, 56];
const DARK: [u8; 3] = [102, 71, 46];
const STEEL: [u8; 3] = [178, 184, 194];

/// How far it is to rock from over the rails, each way.
fn room(rock: &Rock, line: usize, s: f64) -> [f64; 4] {
    let f = rock.ways[line].at(s);
    let (r, _) = level_basis(f.tangent);
    let eye = f.pos + DVec3::Y * 2.0;
    [r, -r, DVec3::Y, -DVec3::Y].map(|d| {
        (1..40)
            .find(|&k| rock.solid(eye + d * (2 * k) as f64))
            .unwrap_or(40) as f64
            * 2.0
    })
}

/// The track, its timber and its lamps.
fn dress(rock: &Rock) -> (Vec<Paint>, Vec<DVec3>) {
    let (mut out, mut lamps) = (Vec::new(), Vec::new());
    for (n, w) in rock.ways.iter().enumerate() {
        let eval = |s: f64| w.at(s);
        let bare = |s: f64| w.gaps.iter().any(|g| s > g.0 && s < g.1);
        let steps = (w.len() / 0.6) as usize;
        for i in 0..steps {
            let s = i as f64 * 0.6;
            if bare(s) || bare(s + 0.6) {
                continue;
            }
            let (f, g) = (w.at(s), w.at(s + 0.6));
            let tie = f.pos - f.up * 0.16;
            out.extend(paint_beam(
                tie - f.right * 0.65,
                tie + f.right * 0.65,
                f.up,
                0.2,
                0.08,
                DARK,
            ));
            for x in [-0.45, 0.45] {
                let (a, b) = (f.pos + f.right * x, g.pos + g.right * x);
                out.extend(paint_beam(
                    a - f.up * 0.06,
                    b - g.up * 0.06,
                    f.up,
                    0.07,
                    0.12,
                    STEEL,
                ));
            }
        }
        for h in &rock.held[n] {
            for b in timber_of(rock, &eval, h, n as u64) {
                out.extend(paint_beam(b.a, b.b, b.up, b.w, b.h, WOOD));
            }
            let kind = !matches!(h.by, By::Ground | By::Nothing);
            let m = ((h.s1 - h.s0) / 2.0).ceil() as usize;
            for k in (0..m).filter(|_| kind) {
                let (f, g) = (
                    w.at(h.s0 + (h.s1 - h.s0) * k as f64 / m as f64),
                    w.at(h.s0 + (h.s1 - h.s0) * (k + 1) as f64 / m as f64),
                );
                for x in [-0.45, 0.45] {
                    let (a, b) = (f.pos + f.right * x, g.pos + g.right * x);
                    out.extend(paint_beam(
                        a - f.up * 0.33,
                        b - g.up * 0.33,
                        f.up,
                        0.26,
                        0.26,
                        WOOD,
                    ));
                }
            }
        }
        // Sets where there is rock close over the track, a lamp at every third, and at every
        // sixth spot in the open.
        for i in 0..(w.len() / 4.0) as usize {
            let s = 2.0 + 4.0 * i as f64;
            let f = w.at(s);
            let (r, up) = level_basis(f.tangent);
            let near = |d: DVec3, reach: f64| rock.hit(f.pos + up * 2.0, d, reach).is_some();
            let set = near(up, 3.6) && near(r, 4.2) && near(-r, 4.2);
            if set {
                for x in [-1.9, 1.9] {
                    let foot = f.pos + r * x;
                    out.extend(paint_beam(
                        foot - up * 1.1,
                        foot + up * 3.3,
                        r,
                        0.3,
                        0.3,
                        WOOD,
                    ));
                }
                let cap = f.pos + up * 3.45;
                out.extend(paint_beam(cap - r * 2.2, cap + r * 2.2, up, 0.3, 0.3, WOOD));
            }
            if i % if set { 3 } else { 6 } == 0 {
                // On a post beside the track in the open, on a set's post in a drift.
                let x = if set { 1.6 } else { 1.75 };
                let at = f.pos + r * x + up * 2.1;
                lamps.push(at - r * 0.3);
                out.extend(paint_beam(
                    at,
                    at + up * 0.28,
                    r,
                    0.18,
                    0.18,
                    [255, 226, 160],
                ));
                if !set {
                    let foot = f.pos + r * x - up * 0.2;
                    out.extend(paint_beam(foot, at + up * 0.34, r, 0.12, 0.12, DARK));
                }
            }
        }
    }
    (out, lamps)
}

fn main() {
    let at: Vec<i64> = (text("at").unwrap_or("1,0,2".into()).split(','))
        .map(|v| v.parse().unwrap())
        .collect();
    let id: Id = (at[0], at[1], at[2]);
    let seed = num("seed", 3.0) as u64;
    let look = match text("look") {
        Some(k) => Look::ALL[k.parse::<usize>().unwrap()],
        None => Look::of(seed, id),
    };
    let t = std::time::Instant::now();
    let places = Places::new(seed);
    if let Some(k) = text("kinds") {
        // What stands where, one layer of the mine, without digging it.
        for i in 0..16 {
            let id = (i % 4, i / 4, k.parse().unwrap());
            let look = Look::ALL.iter().position(|l| *l == Look::of(seed, id));
            println!("{id:?} {:?}, look {}", places.kind(id), look.unwrap());
        }
        return;
    }
    let dug = places.dig(id, &Settings::default());
    let digging = Digging {
        out: num("dig", Digging::default().out),
        rounds: num("rounds", Digging::default().rounds as f64) as usize,
        ..Default::default()
    };
    let rock = Rock::new(&places, &dug, &digging, look);
    eprintln!(
        "{:?} {id:?}, {} lines, {:.0} s",
        dug.kind,
        dug.lines.len(),
        t.elapsed().as_secs_f64()
    );
    // The shots: as asked, or along the lines where it is most open.
    let shots: Vec<(usize, f64, f64, f64)> = match text("shots") {
        Some(v) => v
            .split(',')
            .map(|s| {
                let p: Vec<f64> = s.split(':').map(|v| v.parse().unwrap()).collect();
                (
                    p[0] as usize,
                    p[1],
                    p.get(2).copied().unwrap_or(0.0),
                    p.get(3).copied().unwrap_or(0.0),
                )
            })
            .collect(),
        None => {
            let mut all: Vec<(f64, usize, f64)> = Vec::new();
            for (n, w) in rock.ways.iter().enumerate() {
                for i in 1..(w.len() / 15.0) as usize {
                    let s = i as f64 * 15.0;
                    let r = room(&rock, n, s);
                    all.push(((r[0] + r[1]).min(80.0) + (r[2] + r[3]).min(50.0), n, s));
                }
            }
            all.sort_by(|a, b| b.0.total_cmp(&a.0));
            let mut out: Vec<(usize, f64, f64, f64)> = Vec::new();
            for (_, n, s) in all {
                let p = rock.ways[n].at(s).pos;
                let fresh =
                    |o: &(usize, f64, f64, f64)| rock.ways[o.0].at(o.1).pos.distance(p) > 25.0;
                if out.iter().all(fresh) {
                    out.push((n, s, 0.0, 0.0));
                }
                if out.len() >= num("n", 6.0) as usize {
                    break;
                }
            }
            out
        }
    };
    let far = num("far", 170.0);
    let (mut lo, mut hi) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
    for w in &rock.ways {
        for s in &w.samples {
            lo = lo.min(s.frame.pos);
            hi = hi.max(s.frame.pos);
        }
    }
    let eyes: Vec<DVec3> = shots
        .iter()
        .map(|&(n, s, ..)| rock.ways[n].at(s).pos)
        .collect();
    let pad = DVec3::splat(40.0);
    let chunks: Vec<_> = chunks_touching(lo - pad, hi + pad, CELL)
        .filter(|c| eyes.iter().any(|e| c.centre(CELL).distance(*e) < far))
        .collect();
    // Far rock in cells twice as wide: a chunk of those takes the place of eight.
    let coarse = num("coarse", f64::INFINITY);
    let wide_of =
        |c: &ChunkCoord| ChunkCoord(c.0.div_euclid(2), c.1.div_euclid(2), c.2.div_euclid(2));
    let is_far =
        |c: &ChunkCoord| wide_of(c).centre(2.0 * CELL).distance(eyes[0]) > coarse + 0.87 * 51.2;
    let mut wides: Vec<ChunkCoord> = chunks.iter().filter(|c| is_far(c)).map(wide_of).collect();
    wides.sort_unstable();
    wides.dedup();
    let chunks: Vec<_> = chunks.into_iter().filter(|c| !is_far(c)).collect();
    let mut scene = Scene::new();
    scene.headlight = num("headlight", 0.35);
    let mut rocks = 0;
    for m in mesh_chunks(&chunks, |c| {
        mesh_chunk_styled(&rock, c, CELL, MeshStyle::Lattice)
    }) {
        rocks += m.triangles();
        scene.add_mesh(&m, |p| p);
    }
    for m in mesh_chunks(&wides, |c| {
        mesh_chunk_styled(&rock, c, 2.0 * CELL, MeshStyle::Lattice)
    }) {
        rocks += m.triangles();
        scene.add_mesh(&m, |p| p);
    }
    let (paint, lamps) = dress(&rock);
    eprintln!(
        "{rocks} triangles of rock, {} of track and timber, {:.0} s",
        paint.len(),
        t.elapsed().as_secs_f64()
    );
    scene.add_paint(&paint);
    scene.add_lamps(lamps);
    let dir = text("out").unwrap_or("screenshots/mine-2".into());
    std::fs::create_dir_all(&dir).unwrap();
    let wide = num("wide", 800.0) as usize;
    let size = (wide * 2, wide * 9 / 16 * 2);
    for (k, &(n, s, aside, down)) in shots.iter().enumerate() {
        let f = rock.ways[n].at(s);
        let (r, _) = level_basis(f.tangent);
        let on = rock.ways[n].at((s + 14.0).min(rock.ways[n].len())).pos + DVec3::Y * 1.2;
        let eye = f.pos - f.tangent * 3.0 + DVec3::Y * 2.7;
        let (a, b) = (aside.to_radians(), down.to_radians());
        let ahead = (on - eye).normalize();
        let to = (ahead * a.cos() + r * a.sin()) * b.cos() - DVec3::Y * b.sin();
        let px = scene.shoot(eye, to, size);
        // Two pixels to one each way: smoother edges.
        let small: Vec<[u8; 3]> = (0..size.1 / 2 * wide)
            .map(|i| {
                let (x, y) = (i % wide * 2, i / wide * 2);
                let p = [
                    y * size.0 + x,
                    y * size.0 + x + 1,
                    (y + 1) * size.0 + x,
                    (y + 1) * size.0 + x + 1,
                ];
                [0, 1, 2].map(|c| (p.iter().map(|&j| px[j][c] as u32).sum::<u32>() / 4) as u8)
            })
            .collect();
        let name = format!("{dir}/{}{k}.png", text("name").unwrap_or("shot".into()));
        std::fs::write(&name, png(&small, wide, size.1 / 2)).unwrap();
        println!("{name}: line {n} at {s:.0}, room {:?}", room(&rock, n, s));
    }
    eprintln!("{:.0} s", t.elapsed().as_secs_f64());
}
