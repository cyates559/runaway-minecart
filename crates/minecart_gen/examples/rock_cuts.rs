//! Cuts through a place of the new mine and its rock (round `mine-2`): three plans, from the
//! top down, then a cut along the place's length and one across it. Rock is dark, a line's own
//! drift grey, the hollow light; the place's outline is red, track within 4 m of the cut orange.
//!
//! ```text
//! cargo run --release -p minecart_gen --example rock_cuts -- --seed 3 --at 3,0,2/1,1,3 --digs "/out=62" --out dir
//! ```
//!
//! One picture a place, with a row for each of the settings (`Digging::but`; an empty one is
//! what the game digs by). It prints how much of the hollow lies past the outline.

use glam::DVec3;
use minecart_gen::camera::par_rows;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{Id, Places, Settings};
use minecart_gen::replay::write_png;
use minecart_gen::supports::Rock as _;

/// Pixels to a metre; half a cut's width and height, metres.
const FINE: f64 = 1.3;
const HALF: (f64, f64) = (135.0, 90.0);

fn text(name: &str, or: &str) -> String {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1).unwrap_or(or.to_string())
}

fn main() {
    let places = Places::new(text("seed", "3").parse().expect("--seed 3"));
    let dir = std::path::PathBuf::from(text("out", "screenshots/cuts"));
    std::fs::create_dir_all(&dir).expect("the folder");
    let words = text("digs", "");
    let digs: Vec<Digging> = (words.split('/'))
        .map(|w| Digging::but(w).expect("--digs out=62,.../..."))
        .collect();
    for at in text("at", "0,1,1").split('/') {
        let n: Vec<i64> = at
            .split(',')
            .map(|v| v.parse().expect("--at i,j,k"))
            .collect();
        one(&places, (n[0], n[1], n[2]), &digs, &dir);
    }
}

fn one(places: &Places, id: Id, digs: &[Digging], dir: &std::path::Path) {
    let dug = places.dig(id, &Settings::default());
    let heart = dug.heart;
    let c = heart.c;
    let side = |h: f64| (2.0 * h * FINE) as usize;
    let (w, plan, cut) = (side(HALF.0), side(HALF.0), side(HALF.1));
    let along = {
        let [x, z] = heart.spot(1.0, 0.0);
        DVec3::new(x - c.x, 0.0, z - c.z)
    };
    let across = DVec3::new(-along.z, 0.0, along.x);
    let up = DVec3::Y * (0.55 * heart.h);
    // Of each cut: which way its picture goes to the right and down, its middle, its height.
    let cuts = [
        (along, across, c + up, plan),
        (along, across, c, plan),
        (along, across, c - up, plan),
        (along, -DVec3::Y, c, cut),
        (across, -DVec3::Y, c, cut),
    ];
    let wide = cuts.len() * (w + 6);
    let mut all: Vec<[u8; 3]> = Vec::new();
    for digging in digs {
        let rock = Rock::new(places, &dug, digging, Look::of(places.seed, id));
        let mut row = vec![[255u8; 3]; wide * plan];
        for (k, &(x, y, mid, tall)) in cuts.iter().enumerate() {
            let at = |i: usize, j: usize| {
                let (u, v) = (i as f64 - 0.5 * w as f64, j as f64 - 0.5 * tall as f64);
                mid + x * (u / FINE) + y * (v / FINE)
            };
            let edge = |i: usize, j: usize| dug.outline(at(i, j)) < 1.0;
            let lines = par_rows(tall, |j| {
                let colour = |i: usize| {
                    let p = at(i, j);
                    let here = edge(i, j);
                    if here != edge(i + 1, j) || here != edge(i, j + 1) {
                        [220, 40, 40]
                    } else if !rock.inside(p) {
                        [30, 30, 34]
                    } else if rock.solid(p) {
                        [74, 70, 68]
                    } else if rock.hollow(p) > 0.0 {
                        [128, 124, 120]
                    } else {
                        [226, 220, 206]
                    }
                };
                (0..w).map(colour).collect::<Vec<[u8; 3]>>()
            });
            for (j, line) in lines.iter().enumerate() {
                let from = j * wide + k * (w + 6);
                row[from..from + w].copy_from_slice(line);
            }
            let through = x.cross(y).normalize();
            for way in &rock.ways {
                for s in 0..2 * way.len() as usize {
                    let v = way.at(0.5 * s as f64).pos - mid;
                    let i = v.dot(x) * FINE + 0.5 * w as f64;
                    let j = v.dot(y) * FINE + 0.5 * tall as f64;
                    let seen = i >= 0.0 && j >= 0.0 && i < w as f64 && j < tall as f64;
                    if seen && v.dot(through).abs() < 4.0 {
                        row[j as usize * wide + k * (w + 6) + i as usize] = [240, 130, 20];
                    }
                }
            }
        }
        all.extend(row);
        let open = |i: &usize| !rock.lumps.solid[*i] && !rock.lumps.cut[*i];
        let hollow: Vec<usize> = (0..rock.lumps.solid.len()).filter(open).collect();
        let past = |i: &&usize| dug.outline(rock.lumps.mid(**i)) > 1.0;
        println!(
            "{:?} {id:?}: {:.0} thousand m³ of hollow, {:.0} % of it past the outline",
            dug.kind,
            hollow.len() as f64 * 0.064,
            100.0 * hollow.iter().filter(past).count() as f64 / hollow.len().max(1) as f64
        );
    }
    let file = dir.join(format!("{:?}-{}-{}-{}.png", dug.kind, id.0, id.1, id.2));
    write_png(&file, &all, wide, plan * digs.len()).expect("the picture");
}
