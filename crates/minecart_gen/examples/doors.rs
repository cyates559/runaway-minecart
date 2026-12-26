//! The doors between the places of the new mine (round `mine-3`).
//!
//! ```text
//! cargo run -p minecart_gen --example doors -- --list 1..40
//! cargo run -p minecart_gen --example doors -- 3:0,1,1:1,1,2 8:2,2,1:2,1,2
//! ```
//!
//! `--list` names the doors of the places near the top of some mines: what kinds of place and
//! of rock each joins. Otherwise the two places of each door are dug and joined, and it says
//! what a rider meets there: whether the rails go on, how floor, walls and roof run through it,
//! where else the two are open to each other, what the game's supports find on the two joined
//! that they did not on each alone, and timber of one in the other's way. `--out dir` takes
//! pictures from the cart as it goes through (`--from -60,-30,-8,20,50`: metres from the door).

use glam::DVec3;
use minecart_gen::camera::{mesh_chunks, Paint, Scene};
use minecart_gen::choose::{self, By};
use minecart_gen::density::level_basis;
use minecart_gen::mesh::{chunks_touching, mesh_chunk_styled, Field, MeshStyle};
use minecart_gen::mine::dress::Dress;
use minecart_gen::mine::joined::{Joined, Lines};
use minecart_gen::mine::rock::Way;
use minecart_gen::mine::rock::{Digging, Look, CELL};
use minecart_gen::mine::{End, Id, Places, Settings};
use minecart_gen::replay::{paint_beam, png};
use minecart_gen::supports::{Built, Rock as _};
use std::fmt::Write;

fn text(name: &str) -> Option<String> {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1)
}

const WOOD: [u8; 3] = [133, 92, 56];
const DARK: [u8; 3] = [102, 71, 46];
const STEEL: [u8; 3] = [178, 184, 194];

/// The rails and ties of a line.
fn rails(w: &Way) -> Vec<Paint> {
    let mut out = Vec::new();
    for i in 0..(w.len() / 0.6) as usize {
        let s = i as f64 * 0.6;
        if w.is_bare(s) || w.is_bare(s + 0.6) {
            continue;
        }
        let (f, g) = (w.at(s), w.at((s + 0.6).min(w.len())));
        let tie = f.pos - f.up * 0.16;
        let half = f.right * 0.65;
        out.extend(paint_beam(tie - half, tie + half, f.up, 0.2, 0.08, DARK));
        for x in [-0.45, 0.45] {
            let (a, b) = (f.pos + f.right * x, g.pos + g.right * x);
            let low = f.up * 0.06;
            out.extend(paint_beam(a - low, b - low, f.up, 0.07, 0.12, STEEL));
        }
    }
    out
}

/// Pictures from the cart, so many metres from a door, on the line that ends in it and the one
/// that goes on.
fn shoot(rock: &Joined, (w, v): (&Way, &Way), dresses: &[Dress], name: &str, from: &[f64]) {
    let at = |s: f64| if s < 0.0 { w.at(w.len() + s) } else { v.at(s) };
    let eyes: Vec<DVec3> = from.iter().map(|s| at(*s).pos).collect();
    let far = 170.0;
    let near = |p: DVec3, more: f64| eyes.iter().any(|e| e.distance(p) < far + more);
    let (lo, hi) = eyes
        .iter()
        .fold((eyes[0], eyes[0]), |(a, b), e| (a.min(*e), b.max(*e)));
    let chunks: Vec<_> = chunks_touching(lo - DVec3::splat(far), hi + DVec3::splat(far), CELL)
        .filter(|c| near(c.centre(CELL), 0.0))
        .collect();
    let mut scene = Scene::new();
    scene.headlight = 0.35;
    for m in mesh_chunks(&chunks, |c| {
        mesh_chunk_styled(rock, c, CELL, MeshStyle::Lattice)
    }) {
        scene.add_mesh(&m, |p| p);
    }
    let mut lamps = Vec::new();
    for (n, d) in dresses.iter().enumerate() {
        let (p, l) = rock.at[n];
        scene.add_paint(&rails(&rock.parts[p].ways[l]));
        for (_, b) in d.beams.iter().filter(|b| near(b.1.a, 0.0)) {
            scene.add_paint(&paint_beam(b.a, b.b, b.up, b.w, b.h, WOOD));
        }
        for l in d.lamps.iter().filter(|l| near(l.light, 0.0)) {
            lamps.push(l.light);
            let on = l.base + l.inward * 0.1;
            let (a, b) = (on - l.up * 0.14, on + l.up * 0.14);
            scene.add_paint(&paint_beam(a, b, l.inward, 0.18, 0.18, [255, 226, 160]));
        }
    }
    scene.add_lamps(lamps);
    let size = (800, 450);
    for s in from {
        let f = at(*s);
        let eye = f.pos - f.tangent * 3.0 + DVec3::Y * 2.7;
        let to = (at(s + 14.0).pos + DVec3::Y * 1.2 - eye).normalize();
        let px = scene.shoot(eye, to, size);
        std::fs::write(format!("{name}{s:+.0}.png"), png(&px, size.0, size.1)).unwrap();
    }
}

fn list(seeds: std::ops::Range<u64>) {
    for seed in seeds {
        let places = Places::new(seed);
        for i in 0..27i64 {
            let id = (i % 3, i / 3 % 3, i / 9);
            for d in places.doors_of(id).iter().filter(|d| d.upper == id) {
                let look = |id: Id| Look::ALL.iter().position(|l| *l == Look::of(seed, id));
                println!(
                    "{seed}:{},{},{}:{},{},{} {:?} {} to {:?} {}{}{}",
                    id.0,
                    id.1,
                    id.2,
                    d.lower.0,
                    d.lower.1,
                    d.lower.2,
                    places.kind(id),
                    look(id).unwrap(),
                    places.kind(d.lower),
                    look(d.lower).unwrap(),
                    if d.open { ", by an opening" } else { "" },
                    if d.graze { ", through a floor" } else { "" },
                );
            }
        }
    }
}

fn look(seed: u64, a: Id, b: Id) -> String {
    let t = std::time::Instant::now();
    let mut out = format!("== {seed} {a:?} {b:?}\n");
    let lines = Lines::lay(seed, &[a, b], &Settings::default()).expect("two places");
    let laid = t.elapsed().as_secs_f64();
    let rock = Joined::dig(seed, &lines, &Digging::default());
    let _ = writeln!(
        out,
        "{} lines after {laid:.0} s, dug after {:.0} s",
        lines.all.lines.len(),
        t.elapsed().as_secs_f64()
    );
    let way = |n: usize| {
        let (p, l) = rock.at[n];
        &rock.parts[p].ways[l]
    };
    let mut doors = Vec::new();
    for n in 0..lines.all.lines.len() {
        let Some(m) = lines.next(n) else { continue };
        let End::Door(d) = lines.all.lines[n].to else {
            continue;
        };
        let door = &lines.all.doors[d];
        doors.push(door.at);
        let (w, v) = (way(n), way(m));
        let (e, f) = (w.at(w.len()), v.at(0.0));
        let _ = writeln!(
            out,
            "line {n} goes on as {m} through {}{} door at depth {:.0}: the rails are {:.1} mm and {:.4} degrees apart",
            if door.open { "an opening's" } else { "a wall's" },
            if door.graze { " grazing" } else { "" },
            -door.at.y,
            1000.0 * e.pos.distance(f.pos),
            e.tangent.angle_between(f.tangent).to_degrees(),
        );
        // How far it is to the rock on every side, metre by metre through the door.
        let _ = writeln!(out, "   metre  floor  left  right  roof, of the two joined");
        for k in -10..=10 {
            let s = 1.6 * k as f64;
            let g = if s < 0.0 { w.at(w.len() + s) } else { v.at(s) };
            let (right, up) = level_basis(g.tangent);
            let eye = g.pos + up * 1.5;
            let far = |d: DVec3| rock.hit(eye, d, 30.0).map_or(30.0, |h| h.distance(eye));
            let _ = writeln!(
                out,
                "  {s:6.1} {:6.2} {:5.2} {:5.2} {:5.2}",
                1.5 - far(-up),
                far(-right),
                far(right),
                1.5 + far(up)
            );
        }
    }
    // Where both are open, or one is right beside the other: a way through that is no door.
    let (p, q) = (&*rock.parts[0], &*rock.parts[1]);
    let ((a0, a1), (b0, b1)) = (p.lumps.bounds(), q.lumps.bounds());
    let (lo, hi) = (a0.max(b0), a1.min(b1));
    let n = ((hi - lo) / CELL).floor().max(DVec3::ZERO).as_usizevec3();
    let open: Vec<DVec3> = minecart_gen::camera::par_rows(n.y, |y| {
        let mut out = Vec::new();
        for i in 0..n.x * n.z {
            let c = lo + DVec3::new((i % n.x) as f64, y as f64, (i / n.x) as f64) * CELL;
            if Field::density(p, c) > 0.0 {
                continue;
            }
            let near = [
                DVec3::ZERO,
                DVec3::X,
                DVec3::Y,
                DVec3::Z,
                -DVec3::X,
                -DVec3::Y,
                -DVec3::Z,
            ];
            if near.iter().any(|d| Field::density(q, c + *d * CELL) <= 0.0) {
                out.push(c);
            }
        }
        out
    })
    .into_iter()
    .flatten()
    .collect();
    let mut holes: Vec<(DVec3, usize, f64)> = Vec::new();
    for c in open {
        match holes.iter_mut().find(|h| h.0.distance(c) < 14.0) {
            Some(h) => {
                h.1 += 1;
                h.2 = h.2.max(h.0.distance(c));
            }
            None => holes.push((c, 1, 0.0)),
        }
    }
    for (c, count, wide) in holes {
        let near = doors
            .iter()
            .map(|d| d.distance(c))
            .fold(f64::INFINITY, f64::min);
        let _ = writeln!(out, "open to each other at {c:.0}: {count} corners, {wide:.0} m wide, {near:.0} m from a door");
    }
    // The game's own supports asked again, on the two joined; and timber of one place in the way
    // of the other's carts.
    let dresses: Vec<Dress> = minecart_gen::camera::par_rows(rock.at.len(), |n| {
        let (k, l) = rock.at[n];
        Dress::of(&rock.parts[k], l, (0.0, way(n).len()))
    });
    let found: Vec<String> = minecart_gen::camera::par_rows(rock.at.len(), |n| {
        let (k, l) = rock.at[n];
        let (own, w) = (&rock.parts[k], way(n));
        let bare = |held: &[choose::Held]| -> f64 {
            let none = held.iter().filter(|h| h.by == By::Nothing);
            none.map(|h| h.s1 - h.s0).sum()
        };
        let clear = |b: &Built, s0: f64, s1: f64| b.beams.iter().all(|m| own.free(m, l, (s0, s1)));
        let (eval, how) = (|s: f64| w.at(s), choose::Chain::default());
        let held = choose::along(&rock, &eval, 0.0, w.len(), 7, &clear, how);
        let (was, now) = (bare(&own.held[l]), bare(&held));
        let mut out = String::new();
        if was + now > 0.0 {
            let _ = writeln!(
                out,
                "line {n}: {was:.0} m held by nothing alone, {now:.0} m joined"
            );
        }
        let line = &lines.all.lines[n];
        let door = |s: f64| {
            (lines.through(n, line.from) && s < 14.0)
                || (lines.through(n, line.to) && s > w.len() - 14.0)
        };
        let others = |b| (rock.parts.iter().enumerate()).all(|(i, r)| i == k || r.well_clear(b));
        for (s, b) in dresses[n]
            .beams
            .iter()
            .filter(|b| !door(b.0) && !others(&b.1))
        {
            let _ = writeln!(
                out,
                "line {n}: timber at {s:.0} m in the other place's way: {:?}",
                b.key
            );
        }
        out
    });
    out.extend(found);
    if let Some(dir) = text("out") {
        std::fs::create_dir_all(&dir).unwrap();
        let from: Vec<f64> = (text("from").unwrap_or("-60,-30,-8,20,50".into()).split(','))
            .map(|v| v.parse().expect("--from -60,20"))
            .collect();
        for n in 0..lines.all.lines.len() {
            let Some(m) = lines.next(n) else { continue };
            let name = format!("{dir}/{seed}-{}{}{}-{n}", a.0, a.1, a.2);
            shoot(&rock, (way(n), way(m)), &dresses, &name, &from);
        }
    }
    // How near the lines of the two come.
    let mut least = (f64::INFINITY, 0, 0, 0.0, 0.0);
    for a in (0..rock.at.len()).filter(|a| rock.at[*a].0 == 0) {
        for b in (0..rock.at.len()).filter(|b| rock.at[*b].0 == 1) {
            let joint = lines.next(a) == Some(b) || lines.next(b) == Some(a);
            for x in way(a).samples.iter().step_by(8) {
                for y in way(b).samples.iter().step_by(8) {
                    let far = x.frame.pos.distance(y.frame.pos);
                    if far < least.0 && !(joint && far < 60.0) {
                        least = (far, a, b, x.s, y.s);
                    }
                }
            }
        }
    }
    let _ = writeln!(
        out,
        "the lines of the two are {:.1} m apart at least: {least:?}",
        least.0
    );
    let _ = writeln!(out, "{:.0} s", t.elapsed().as_secs_f64());
    out
}

fn main() {
    let words: Vec<String> = std::env::args()
        .skip(1)
        .take_while(|w| w != "--out")
        .collect();
    if words[0] == "--list" {
        let (a, b) = words[1].split_once("..").expect("--list 1..40");
        return list(a.parse().unwrap()..b.parse().unwrap());
    }
    let id = |t: &str| -> Id {
        let v: Vec<i64> = t.split(',').map(|v| v.parse().expect("i,j,k")).collect();
        (v[0], v[1], v[2])
    };
    std::thread::scope(|scope| {
        let work: Vec<_> = (words.iter())
            .map(|w| {
                let p: Vec<&str> = w.split(':').collect();
                let (seed, a, b) = (p[0].parse().expect("a seed"), id(p[1]), id(p[2]));
                scope.spawn(move || look(seed, a, b))
            })
            .collect();
        for w in work {
            println!("{}", w.join().expect("two places"));
        }
    });
}
