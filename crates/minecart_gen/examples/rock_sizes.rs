//! Where rock is drawn in a cart's way, for the ways to draw it (`notes/rounds/detail-cost.md`):
//! looks go along the rails through all the room a cart takes and meet the drawn rock or do not.
//! `cargo run -p minecart_gen --example rock_sizes -- cave fine,dug:8,mix:60`

use std::collections::HashMap;

use glam::DVec3;
use minecart_gen::camera::par_rows;
use minecart_gen::mine::joined::{Joined, Lines};
use minecart_gen::mine::rock::{Digging, Fineness};
use minecart_gen::mine::{Settings, NAMED};

/// The side of a bucket of triangles; how far is looked; spots apart.
const BUCKET: f64 = 3.2;
const FAR: f64 = 30.0;
const APART: f64 = 1.0;
/// The room a cart and its rider take: half as wide, and from here to there over the rails.
const HALF: f64 = 1.0;
const LOW: f64 = 0.2;
const HIGH: f64 = 2.2;

type Buckets = HashMap<[i32; 3], Vec<[DVec3; 3]>>;

fn bucket(p: DVec3) -> [i32; 3] {
    (p / BUCKET).floor().as_ivec3().to_array()
}

/// How far on a look meets a triangle, metres.
fn meets(from: DVec3, dir: DVec3, t: &[DVec3; 3]) -> Option<f64> {
    let (e, f) = (t[1] - t[0], t[2] - t[0]);
    let h = dir.cross(f);
    let a = e.dot(h);
    if a.abs() < 1e-12 {
        return None;
    }
    let s = from - t[0];
    let u = s.dot(h) / a;
    let q = s.cross(e);
    let v = dir.dot(q) / a;
    let on = f.dot(q) / a;
    (u >= -1e-9 && v >= -1e-9 && u + v <= 1.0 + 1e-9 && on > 1e-6).then_some(on)
}

fn look(all: &Buckets, from: DVec3, dir: DVec3) -> f64 {
    let mut best = FAR;
    let mut last = None;
    let n = (FAR / 0.4) as usize;
    for i in 0..=n {
        let on = 0.4 * i as f64;
        if on > best + BUCKET {
            break;
        }
        let k = bucket(from + dir * on);
        if last.replace(k) == Some(k) {
            continue;
        }
        for t in all.get(&k).into_iter().flatten() {
            if let Some(d) = meets(from, dir, t) {
                best = best.min(d);
            }
        }
    }
    best
}

fn main() {
    let name = std::env::args().nth(1).unwrap_or("cave".into());
    let n = NAMED.iter().find(|n| n.name == name).expect("a place");
    let lines = Lines::lay(n.seed, &[n.id], &Settings::default()).expect("a place");
    let (lines, ride) = lines.ride(n.over).expect("a ride");
    let rock = Joined::dig(n.seed, &lines, &Digging::default());
    let names: Vec<String> = match std::env::args().nth(2) {
        Some(v) => v.split(',').map(str::to_string).collect(),
        None => ["fine", "dug:8", "mix:20", "mix:60", "dug:4", "dug:8:25"]
            .map(String::from)
            .into(),
    };
    let sizes: Vec<Buckets> = (names.iter())
        .map(|name| {
            assert!(Fineness::choose(name), "no way {name}");
            let drawn = rock.drawn(|m| ride.trim(m));
            let mut out = Buckets::new();
            for d in &drawn {
                for t in d.levels[0].positions.as_chunks::<3>().0 {
                    let t = t.map(|v| d.mid + DVec3::from(v.map(f64::from)));
                    let (lo, hi) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
                    let (a, b) = (bucket(lo), bucket(hi));
                    for x in a[0]..=b[0] {
                        for y in a[1]..=b[1] {
                            for z in a[2]..=b[2] {
                                out.entry([x, y, z]).or_default().push(t);
                            }
                        }
                    }
                }
            }
            out
        })
        .collect();
    // Looks along the rails, through all the room a cart takes, from one spot on to the next.
    let mut looks = Vec::new();
    for (n, (w, (a, b))) in rock.ways.iter().zip(&ride.shown).enumerate() {
        let b = b.min(w.len());
        for i in 0..((b - a) / APART) as usize {
            let s = a + APART * i as f64;
            looks.push((n, s, w.at(s), w.at((s + APART).min(w.len()))));
        }
    }
    let all = par_rows(looks.len(), |i| {
        let (_, _, f, g) = &looks[i];
        let mut met = vec![false; sizes.len()];
        for x in [-HALF, -0.5 * HALF, 0.0, 0.5 * HALF, HALF] {
            for y in [LOW, 0.5 * (LOW + HIGH), HIGH] {
                let at = |f: &minecart_gen::track::Frame| f.pos + f.right * x + f.up * y;
                let (p, q) = (at(f), at(g));
                let far = p.distance(q);
                if far < 1e-6 {
                    continue;
                }
                for (m, all) in met.iter_mut().zip(&sizes) {
                    *m |= look(all, p, (q - p) / far) < far;
                }
            }
        }
        met
    });
    println!("{name}: {} m of track", looks.len());
    for (k, way) in names.iter().enumerate() {
        let m: Vec<usize> = (0..all.len()).filter(|&i| all[i][k]).collect();
        let new: Vec<String> = (m.iter().filter(|&&i| !all[i][0]))
            .map(|&i| format!("{}:{:.0}", looks[i].0, looks[i].1))
            .collect();
        println!(
            "  {way}: rock in the cart's room on {} m of it; where the first way has none: {} m {}",
            m.len(),
            new.len(),
            new[..new.len().min(12)].join(" ")
        );
    }
}
