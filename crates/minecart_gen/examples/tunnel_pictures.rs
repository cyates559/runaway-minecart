//! Pictures of one spot of a place, its passages plain (`--rough 0`) or rough (`--rough 1`), from
//! the cart, from outside and cut open (rounds `tunnel-pictures`, `tunnel-shapes`):
//! `--at 0,1,1 --seed 3 --name out/a --shots line:metre[:aside[:down]]`,
//! `--outside line:from:to:aside:up:far`, `--along line:from:to`, `--across line:metre:metre`.

use glam::DVec3;
use minecart_gen::camera::{mesh_chunks, Paint, Scene};
use minecart_gen::density::level_basis;
use minecart_gen::mesh::{chunks_touching, mesh_chunk_styled, ChunkCoord, ChunkMesh, MeshStyle};
use minecart_gen::mine::dress::Dress;
use minecart_gen::mine::rock::{Digging, Look, Rock, CELL};
use minecart_gen::mine::{Id, Places};
use minecart_gen::replay::{paint_beam, png};
use minecart_gen::supports::Rock as _;

mod kept;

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

fn dress(
    rock: &Rock,
    near: &[DVec3],
    reach: f64,
    only: Option<(usize, f64, f64)>,
) -> (Vec<Paint>, Vec<DVec3>) {
    let (mut out, mut lamps) = (Vec::new(), Vec::new());
    let here = |p: DVec3| near.iter().any(|e| e.distance(p) < reach);
    for (n, w) in rock.ways.iter().enumerate() {
        if only.is_some_and(|o| o.0 != n) {
            continue;
        }
        for i in 0..(w.len() / 0.6) as usize {
            let s = i as f64 * 0.6;
            let (f, g) = (w.at(s), w.at(s + 0.6));
            if only.is_some_and(|o| s < o.1 || s > o.2) {
                continue;
            }
            if w.is_bare(s) || w.is_bare(s + 0.6) || !here(f.pos) {
                continue;
            }
            let tie = f.pos - f.up * 0.16;
            let side = f.right * 0.65;
            out.extend(paint_beam(tie - side, tie + side, f.up, 0.2, 0.08, DARK));
            for x in [-0.45, 0.45] {
                let a = f.pos + f.right * x - f.up * 0.06;
                let b = g.pos + g.right * x - g.up * 0.06;
                out.extend(paint_beam(a, b, f.up, 0.07, 0.12, STEEL));
            }
        }
        let own = Dress::of(rock, n, (0.0, w.len()));
        for (_, b) in own
            .beams
            .iter()
            .filter(|b| here(b.1.a) && only.is_none_or(|o| b.0 > o.1 && b.0 < o.2))
        {
            out.extend(paint_beam(b.a, b.b, b.up, b.w, b.h, WOOD));
        }
        for l in own.lamps.iter().filter(|l| here(l.light)) {
            lamps.push(l.light);
            let on = l.base + l.inward * 0.1;
            let (a, b) = (on - l.up * 0.14, on + l.up * 0.14);
            out.extend(paint_beam(a, b, l.inward, 0.18, 0.18, [255, 226, 160]));
        }
    }
    (out, lamps)
}

fn save(name: &str, scene: &Scene, eye: DVec3, to: DVec3, (w, h): (usize, usize)) {
    let px = scene.shoot(eye, to, (w * 2, h * 2));
    let small: Vec<[u8; 3]> = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w * 2, i / w * 2);
            let p = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| {
                match px[(y + b) * w * 2 + x + a] {
                    [255, 0, 255] => [38, 40, 46],
                    // (A hair's breadth between fine and coarse cells far off.)
                    [_, 0, 0] => [44, 44, 48],
                    c => c,
                }
            });
            [0, 1, 2].map(|c| (p.iter().map(|q| q[c] as u32).sum::<u32>() / 4) as u8)
        })
        .collect();
    std::fs::write(name, png(&small, w, h)).unwrap();
    println!("{name}");
}

fn mesh(rock: &Rock, chunks: &[ChunkCoord], cell: f64) -> Vec<ChunkMesh> {
    mesh_chunks(chunks, |c| {
        mesh_chunk_styled(rock, c, cell, MeshStyle::Lattice)
    })
}

fn main() {
    let v: Vec<i64> = (text("at").unwrap().split(','))
        .map(|v| v.parse().unwrap())
        .collect();
    let id: Id = (v[0], v[1], v[2]);
    let seed = num("seed", 3.0) as u64;
    let rough = num("rough", 1.0) > 0.0;
    let t0 = std::time::Instant::now();
    let places = Places::new(seed);
    let dug = kept::dig(&places, id);
    if text("ends").is_some() {
        for (n, l) in dug.lines.iter().enumerate() {
            println!("line {n}: {:?} to {:?}, {:.0} m", l.from, l.to, l.len);
        }
        return;
    }
    let rock = {
        let digging = Digging {
            rough,
            ..Digging::default()
        };
        Rock::new(&places, &dug, &digging, Look::of(seed, id))
    };
    println!("rock ready after {:.0} s", t0.elapsed().as_secs_f64());
    if text("list").is_some() {
        for (n, w) in rock.ways.iter().enumerate() {
            let own = Dress::of(&rock, n, (0.0, w.len()));
            for p in rock.passages[n]
                .iter()
                .filter(|p| p.flat && p.b - p.a < num("list", 9.0))
            {
                let sets: Vec<String> = (own.sets.iter())
                    .filter(|s| s.0 >= p.a && s.0 <= p.b)
                    .map(|s| format!("{:.1}", s.0))
                    .collect();
                // Rock over the rails (to 8 m) and beside them at the posts' height, along it.
                let row = |x: f64, y: f64| -> String {
                    (-6..=((p.b - p.a) * 2.0) as i64 + 6)
                        .map(|i| {
                            let f = w.at((p.a + 0.5 * i as f64).clamp(0.0, w.len()));
                            let (r, u) = level_basis(f.tangent);
                            if rock.solid(f.pos + r * x + u * y) {
                                '#'
                            } else {
                                '.'
                            }
                        })
                        .collect()
                };
                println!(
                    "line {n} of {:.0} m: {:.2}-{:.2} ({:.1} m) half {:.2}{} sets [{}]\n   over {} {} {}  left {} right {}",
                    w.len(), p.a, p.b, p.b - p.a, p.half, if p.thin { " thin" } else { "" }, sets.join(" "),
                    row(0.0, 4.0), row(0.0, 5.0), row(0.0, 7.0), row(-2.5, 1.8), row(2.5, 1.8)
                );
            }
        }
        return;
    }
    if text("check").is_some() {
        use minecart_gen::choose::By;
        let (mut bare, mut inside, mut all, mut sets, mut round, mut flat) =
            (0.0, 0, 0, 0, 0.0, 0.0);
        for (n, w) in rock.ways.iter().enumerate() {
            bare += (rock.held[n].iter().filter(|h| h.by == By::Nothing))
                .map(|h| h.s1 - h.s0)
                .sum::<f64>();
            sets += Dress::of(&rock, n, (0.0, w.len())).sets.len();
            for p in &rock.passages[n] {
                *(if p.flat { &mut flat } else { &mut round }) += p.b - p.a;
                for i in 0..((p.b - p.a) * 2.0) as usize {
                    let f = w.at(p.a + 0.5 * i as f64);
                    let hit = (0..40).any(|k| {
                        let (x, y) = ((k % 5) as f64 * 0.55 - 1.1, (k / 5) as f64 * 0.4 + 0.3);
                        rock.solid(f.pos + f.right * x + f.up * y)
                    });
                    inside += usize::from(hit);
                    all += 1;
                }
            }
        }
        println!("rough {}: {bare:.0} m held by nothing; rock in the cart's room at {inside} of {all} spots in passages; {sets} sets; round {round:.0} m, flat {flat:.0} m", num("rough", 1.0));
        return;
    }
    let of = |s: String| -> Vec<Vec<f64>> {
        let one = |s: &str| s.split(':').map(|v| v.parse().unwrap()).collect();
        s.split(',').map(one).collect()
    };
    let shots = text("shots").map(of).unwrap_or_default();
    let outside = text("outside").map(of).unwrap_or_default();
    let cell = num("cell", CELL);
    let wide = num("wide", 1280.0) as usize;
    let size = (wide, wide * 9 / 16);
    let name = text("name").unwrap();
    let light = num("headlight", 0.35);

    // From the cart: today's cells far off, the asked ones near by.
    let eyes: Vec<DVec3> = (shots.iter())
        .map(|q| rock.ways[q[0] as usize].at(q[1]).pos)
        .collect();
    if !eyes.is_empty() {
        let near = |p: DVec3, r: f64| eyes.iter().any(|e| e.distance(p) < r);
        let (lo, hi) = (eyes.iter()).fold((eyes[0], eyes[0]), |b, e| (b.0.min(*e), b.1.max(*e)));
        let pad = DVec3::splat(120.0);
        let (mut coarse, mut fine) = (Vec::new(), Vec::new());
        for c in chunks_touching(lo - pad, hi + pad, CELL) {
            let far = |r: f64| near(c.centre(CELL), r);
            if cell < CELL && far(num("fine", 50.0)) {
                fine.extend((0..8).map(|k| {
                    ChunkCoord(
                        c.0 * 2 + (k & 1),
                        c.1 * 2 + (k >> 1 & 1),
                        c.2 * 2 + (k >> 2),
                    )
                }));
            } else if far(120.0) {
                coarse.push(c);
            }
        }
        let mut scene = Scene::new();
        scene.headlight = light;
        for m in mesh(&rock, &coarse, CELL)
            .iter()
            .chain(&mesh(&rock, &fine, cell))
        {
            scene.add_mesh(m, |p| p);
        }
        let (paint, lamps) = dress(&rock, &eyes, 120.0, None);
        scene.add_paint(&paint);
        scene.add_lamps(lamps);
        println!("drawn into cells after {:.0} s", t0.elapsed().as_secs_f64());
        for (k, q) in shots.iter().enumerate() {
            let w = &rock.ways[q[0] as usize];
            let f = w.at(q[1]);
            let (r, _) = level_basis(f.tangent);
            let (a, b) = (
                q.get(2).map_or(0.0, |v| v.to_radians()),
                q.get(3).map_or(0.0, |v| v.to_radians()),
            );
            let eye = f.pos - f.tangent * 3.0 + DVec3::Y * 2.7;
            let ahead = (w.at((q[1] + 14.0).min(w.len())).pos + DVec3::Y * 1.2 - eye).normalize();
            let to = (ahead * a.cos() + r * a.sin()) * b.cos() - DVec3::Y * b.sin();
            save(&format!("{name}-ride{k}.png"), &scene, eye, to, size);
        }
        // From the cave: line:metre looked at:to its right:up:along.
        for (k, q) in text("free").map(of).unwrap_or_default().iter().enumerate() {
            let f = rock.ways[q[0] as usize].at(q[1]);
            let (r, _) = level_basis(f.tangent);
            let on = f.pos + DVec3::Y * 2.0;
            let eye = on + r * q[2] + DVec3::Y * q[3] + f.tangent * q[4];
            if rock.solid(eye) {
                println!("{name}-free{k}: in the rock");
                continue;
            }
            save(&format!("{name}-free{k}.png"), &scene, eye, on - eye, size);
        }
    }

    // Cut straight across the track, at several metres of it: rock, air, rails and a cart.
    for (k, q) in text("across")
        .map(of)
        .unwrap_or_default()
        .iter()
        .enumerate()
    {
        let (w, spots) = (&rock.ways[q[0] as usize], &q[1..]);
        let (pw, ph, m) = (400usize, 300usize, 36.0);
        let mut px = vec![[0u8; 3]; pw * ph * spots.len()];
        for (j, s) in spots.iter().enumerate() {
            let f = w.at(*s);
            let (r, u) = level_basis(f.tangent);
            let at = |i: usize| {
                let (x, y) = ((i % pw) as f64 + 0.5, (i / pw) as f64 + 0.5);
                let (x, y) = ((x - 0.5 * pw as f64) / m, (ph as f64 - y) / m - 1.6);
                if x.abs() > 0.5 * pw as f64 / m - 0.06 {
                    return [255, 253, 248];
                }
                let cart = x.abs() < 0.62 && y > 0.25 && y < 1.25;
                let rail = (x.abs() - 0.45).abs() < 0.06 && y.abs() < 0.08;
                let tie = x.abs() < 0.75 && y > -0.2 && y < -0.08;
                match rock.solid(f.pos + r * x + u * y) {
                    _ if cart => [168, 74, 48],
                    _ if rail || tie => [60, 48, 38],
                    true => [134, 126, 112],
                    false => [236, 231, 219],
                }
            };
            let one = minecart_gen::camera::par_rows(ph, |y| {
                (0..pw).map(|x| at(y * pw + x)).collect::<Vec<_>>()
            });
            for (y, row) in one.iter().enumerate() {
                let from = y * pw * spots.len() + j * pw;
                px[from..from + pw].copy_from_slice(row);
            }
        }
        let file = format!("{name}-across{k}.png");
        std::fs::write(&file, png(&px, pw * spots.len(), ph)).unwrap();
        println!("{file}");
    }

    // Cut open along the track, through its middle, seen from its right; the frames in front of
    // it. And how far the rock stands off a frame, at every frame and just inside each mouth.
    for (k, q) in text("along").map(of).unwrap_or_default().iter().enumerate() {
        let (n, a, b) = (q[0] as usize, q[1], q[2]);
        let w = &rock.ways[n];
        let own = Dress::of(&rock, n, (0.0, w.len()));
        let sets: Vec<(f64, f64)> = (own.sets.iter().copied())
            .filter(|s| s.0 > a && s.0 < b)
            .collect();
        let m = 60.0;
        let (pw, ph) = (((b - a) * m) as usize, 480usize);
        let at = |i: usize| {
            let (s, y) = (a + (i % pw) as f64 / m, 6.6 - (i / pw) as f64 / m);
            let f = w.at(s);
            let (_, u) = level_basis(f.tangent);
            let near = |t: &(f64, f64)| (t.0 - s).abs();
            let frame = sets.iter().any(|t| near(t) < 0.15 && y < 3.6 && y > -0.2);
            let girt = sets.len() > 1
                && s > sets[0].0
                && s < sets[sets.len() - 1].0
                && (3.1..3.3).contains(&y);
            let solid = rock.solid(f.pos + u * y);
            match solid {
                _ if y.abs() < 0.07 => [60, 48, 38],
                _ if frame || girt => [184, 112, 58],
                true => [134, 126, 112],
                false => [236, 231, 219],
            }
        };
        let px: Vec<[u8; 3]> = minecart_gen::camera::par_rows(ph, |y| {
            (0..pw).map(|x| at(y * pw + x)).collect::<Vec<_>>()
        })
        .concat();
        let file = format!("{name}-along{k}.png");
        std::fs::write(&file, png(&px, pw, ph)).unwrap();
        println!("{file}");
        let off = |s: f64, half: f64| -> String {
            let f = w.at(s);
            let (r, u) = level_basis(f.tangent);
            let gap = |from: DVec3, way: DVec3| {
                let hit = (0..80).find(|i| rock.solid(from + way * (0.05 * *i as f64)));
                hit.map_or("none".into(), |i| format!("{:.2}", 0.05 * i as f64))
            };
            let up = [-1.4, 0.0, 1.4].map(|x| gap(f.pos + r * x + u * 3.6, u));
            let left = [1.0, 2.0].map(|y| gap(f.pos - r * half + u * y, -r));
            let right = [1.0, 2.0].map(|y| gap(f.pos + r * half + u * y, r));
            format!(
                "over {} left {} right {}",
                up.join(" "),
                left.join(" "),
                right.join(" ")
            )
        };
        for p in rock.passages[n]
            .iter()
            .filter(|p| p.flat && p.a < b && p.b > a)
        {
            println!("passage {:.1}-{:.1}", p.a, p.b);
            println!("  mouth in  : {}", off(p.a + 0.2, p.half));
            for t in sets.iter().filter(|t| t.0 > p.a && t.0 < p.b) {
                println!("  frame {:.2}: {}", t.0, off(t.0, p.half));
            }
            println!("  mouth out : {}", off(p.b - 0.2, p.half));
        }
    }
    println!("done after {:.0} s", t0.elapsed().as_secs_f64());

    // From outside: the hole alone, as if poured full, or cut open along the track.
    for (k, q) in outside.iter().enumerate() {
        let (n, a, b) = (q[0] as usize, q[1], q[2]);
        let w = &rock.ways[n];
        let mid = w.at(0.5 * (a + b));
        let steps: Vec<(f64, _)> = (0..=((b - a) * 4.0) as usize)
            .map(|i| (a + i as f64 * 0.25, w.at(a + i as f64 * 0.25)))
            .collect();
        let reach = DVec3::splat(0.5 * (b - a) + 9.0);
        let chunks: Vec<_> = chunks_touching(mid.pos - reach, mid.pos + reach, cell).collect();
        let (right, _) = level_basis(mid.tangent);
        let side = q[3].signum();
        let cut = q.get(6).is_some_and(|c| *c > 0.0);
        let sun = (DVec3::Y * 0.9 + right * side * 0.5 + mid.tangent * 0.6).normalize();
        let (mut paint, mut count) = (Vec::new(), 0);
        for m in mesh(&rock, &chunks, cell) {
            let at = |v: [f32; 3]| m.origin + DVec3::from(v.map(f64::from));
            for (t, c) in m
                .positions
                .as_chunks::<3>()
                .0
                .iter()
                .zip(m.colors.iter().step_by(3))
            {
                let tri = t.map(at);
                let c0 = (tri[0] + tri[1] + tri[2]) / 3.0;
                let (_, f) = (steps.iter())
                    .min_by(|x, y| {
                        let d = |f: DVec3| f.distance_squared(c0);
                        d(x.1.pos).total_cmp(&d(y.1.pos))
                    })
                    .unwrap();
                let (r, u) = level_basis(f.tangent);
                let v = c0 - f.pos;
                let (x, y, z) = (v.dot(r), v.dot(u), v.dot(f.tangent));
                let normal = (tri[1] - tri[0]).cross(tri[2] - tri[0]).normalize_or_zero();
                // (Only what faces the track: the rock's outer side is left away.)
                let faces = normal.dot((r * x + u * (y - 1.6)).normalize_or_zero()) < -0.35;
                if z.abs() > 0.4 || x.abs() > 5.0 || !(-1.6..6.2).contains(&y) || !faces {
                    continue;
                }
                count += 1;
                if cut && x * side > 0.6 {
                    continue;
                }
                let lit = 0.45 + 0.55 * (if cut { normal } else { -normal }).dot(sun).max(0.0);
                let base = if cut {
                    c.map(|v| v as f64)
                } else {
                    [0.80, 0.77, 0.70]
                };
                paint.push(Paint {
                    tri,
                    colour: base.map(|v| (v * lit.sqrt() * 255.0) as u8),
                });
            }
        }
        println!(
            "{name}: line {n} {a}-{b}: {:.0} triangles a metre",
            count as f64 / (b - a)
        );
        if cut {
            let (own, _) = dress(&rock, &[mid.pos], 99.0, Some((n, a, b)));
            paint.extend(own);
        }
        let mut scene = Scene::new();
        scene.add_paint(&paint);
        let far = q[5];
        scene.headlight = 0.14 * far * far / 9.0;
        let (t, e) = (q[3].to_radians(), q[4].to_radians());
        // (Aside: 90 is square to the track, less looks along it.)
        let from = (right * t.sin() - mid.tangent * t.cos()) * e.cos() + DVec3::Y * e.sin();
        let look = mid.pos + DVec3::Y * 1.6;
        save(
            &format!("{name}-out{k}.png"),
            &scene,
            look + from * far,
            -from,
            size,
        );
    }
}
