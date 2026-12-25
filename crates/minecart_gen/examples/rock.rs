//! The rock of the new mine, counted (round `mine-2`): what the game's own supports hold in
//! it, and how much track nothing holds.
//!
//! ```text
//! cargo run --release -p minecart_gen --example rock -- --seed 3 --places 10 --threads 5
//! ```
//!
//! `--lines` says more of every line. `--sight 100` counts the triangles of rock in view as well, every so many metres.
//! `--at 0,1,2/3,0,2` counts just those places. `--tall 16`, `--out 62`, `--bed 4.2`, `--look 0` to 2 set what the digging and the look go by.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use glam::DVec3;
use minecart_gen::camera::triangles_in_sight;
use minecart_gen::choose::By;
use minecart_gen::mine::rock::{Digging, Look, Rock, CELL};
use minecart_gen::mine::{Dug, Id, Kind, Places, Settings};
use minecart_gen::supports::{ground, Rock as _};

fn num(name: &str, or: f64) -> f64 {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1).and_then(|v| v.parse().ok()).unwrap_or(or)
}

/// How much of the picture from the cart is further off than 20 m, at a metre of a line: over
/// 26 percent looks big (the rider critic's rule, fitted to its eye on 72 pictures,
/// `notes/rounds/places/critics/rider.md`).
fn far_off(rock: &Rock, line: usize, s: f64) -> f64 {
    let f = rock.ways[line].at(s);
    let ahead = f.tangent;
    let right = ahead.cross(DVec3::Y).normalize();
    let up = right.cross(ahead);
    let eye = f.pos + DVec3::Y * 2.4;
    let (w, h) = (24, 14);
    let tan = 40f64.to_radians().tan();
    let far = (0..w * h).filter(|i| {
        let u = (2.0 * ((i % w) as f64 + 0.5) / w as f64 - 1.0) * tan * 16.0 / 9.0;
        let v = (1.0 - 2.0 * ((i / w) as f64 + 0.5) / h as f64) * tan;
        let dir = (ahead + right * u + up * v).normalize();
        (1..=27).all(|k| !rock.solid(eye + dir * (0.75 * k as f64)))
    });
    far.count() as f64 / (w * h) as f64
}

/// A stretch that nothing holds, in words: how far under its rails and beside them the rock is,
/// what the digging took it for, and the nearest rails of another line under it.
fn under(rock: &Rock, line: usize, a: f64, b: f64) -> String {
    let way = &rock.ways[line];
    let mut s = format!("line {line}, {a:.0} to {b:.0} of {:.0}:", way.len());
    for k in 0..3 {
        let at = a + (b - a) * k as f64 / 2.0;
        let f = way.at(at);
        let right = f.tangent.cross(DVec3::Y).normalize();
        let from = f.pos - DVec3::Y * 1.0;
        let far = |d: DVec3| (rock.hit(from, d, 40.0)).map_or(99.0, |h| h.distance(from));
        let held = &rock.lumps.held[line];
        let took = held[((at / 2.5).round() as usize).min(held.len() - 1)];
        let mut low = (99.0, 0);
        for (n, o) in rock.ways.iter().enumerate() {
            for p in o.samples.iter().step_by(4) {
                let v = f.pos - p.frame.pos;
                if v.y > 1.0 && v.y < low.0 && v.x.hypot(v.z) < 4.0 {
                    low = (v.y, n);
                }
            }
        }
        s += &format!(
            " [{took:?}, floor {:?}, down {:.0}, right {:.0}, left {:.0}, line {} is {:.0} under]",
            [-1.6, -0.8, 0.0, 0.8, 1.6]
                .map(|x| ground(rock, &f, x).map(|y| (y * 10.0).round() / 10.0)),
            far(-DVec3::Y),
            far(right),
            far(-right),
            low.1,
            low.0,
        );
    }
    s
}

/// How much of a shaft's middle is open, level by level from its top (percent of the disc of
/// seven tenths of its ring), and how many metres of track lie in it.
fn middle(rock: &Rock, dug: &Dug) -> String {
    let (c, reach) = (dug.heart.c, 0.7 * dug.ring);
    let level = |y: f64| {
        let (mut all, mut open) = (0, 0);
        for i in -12..=12 {
            for k in -12..=12 {
                let (x, z) = (i as f64 / 12.0 * reach, k as f64 / 12.0 * reach);
                if x.hypot(z) <= reach {
                    all += 1;
                    open += usize::from(!rock.solid(DVec3::new(c.x + x, y, c.z + z)));
                }
            }
        }
        100 * open / all
    };
    let h = dug.heart.h;
    let levels: Vec<String> = (0..=10)
        .map(|k| level(c.y + h - 0.2 * h * k as f64).to_string())
        .collect();
    let near = |p: DVec3| (p.x - c.x).hypot(p.z - c.z) < reach && (p.y - c.y).abs() < h;
    let track: f64 = (rock.ways.iter())
        .flat_map(|w| w.samples.windows(2))
        .filter(|s| near(s[0].frame.pos))
        .map(|s| s[1].s - s[0].s)
        .sum();
    format!(
        "ring {:.0} m, {:.0} m tall, middle open {} percent, {track:.0} m of track in it",
        dug.ring,
        2.0 * h,
        levels.join(" ")
    )
}

struct Counted {
    /// Spots looked at, and those that look big.
    looks: (usize, usize),
    id: Id,
    kind: Kind,
    len: f64,
    by: BTreeMap<String, f64>,
    /// Every stretch that nothing holds, and what is under it.
    bare: Vec<String>,
    text: String,
}

fn main() {
    let digging = Digging {
        tall: num("tall", Digging::default().tall),
        out: num("out", Digging::default().out),
        bed: num("bed", Digging::default().bed),
        rounds: num("rounds", Digging::default().rounds as f64) as usize,
        ..Default::default()
    };
    let look = [Look::LUMPY, Look::LAYERED, Look::BROKEN][num("look", 0.0) as usize];
    let seed = num("seed", 3.0) as u64;
    let many = num("places", 10.0) as usize;
    let k = num("k", 2.0) as i64;
    let mut ids: Vec<Id> = (0..many as i64)
        .map(|i| (i % 4, i / 4 % 4, k + i / 16))
        .collect();
    if let Some(at) = std::env::args().skip_while(|a| a != "--at").nth(1) {
        let place = |t: &str| {
            let v: Vec<i64> = t.split(',').map(|v| v.parse().expect("a number")).collect();
            (v[0], v[1], v[2])
        };
        ids = at.split('/').map(place).collect();
    }
    let (next, out) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..num("threads", 5.0) as usize {
            s.spawn(|| {
                let places = Places::new(seed);
                while let Some(&id) = ids.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let t = Instant::now();
                    let dug = places.dig(id, &Settings::default());
                    let lines = t.elapsed().as_secs_f64();
                    let rock = Rock::new(&places, &dug, &digging, look);
                    let dig = t.elapsed().as_secs_f64() - lines;
                    let mut by = BTreeMap::new();
                    let mut bare = Vec::new();
                    let mut len = 0.0;
                    let mut looks = (0, 0);
                    for n in 0..dug.lines.len() {
                        len += rock.ways[n].len();
                        let was = looks.1;
                        for k in 0..(rock.ways[n].len() / 10.0) as usize {
                            looks.0 += 1;
                            looks.1 += (far_off(&rock, n, 10.0 * k as f64) >= 0.26) as usize;
                        }
                        if std::env::args().any(|a| a == "--lines") {
                            let l = &dug.lines[n];
                            eprintln!(
                                "{id:?} line {n}: {:?} to {:?}, {:.0} m, big {:.0}%, gaps {:?}, \
                                 highlight {:?}, small {}, slope {:.1}, pitch at its start {:.1}",
                                l.from,
                                l.to,
                                l.len,
                                1000.0 * (looks.1 - was) as f64 / l.len,
                                rock.ways[n].gaps,
                                l.highlight.map(|h| h.0),
                                l.small.len(),
                                l.slope,
                                l.start.pitch.to_degrees(),
                            );
                        }
                        for h in &rock.held[n] {
                            let what = match h.by {
                                By::Ground => "ground".to_string(),
                                By::Support(k) => format!("{k:?}"),
                                By::Span(k) => format!("over to {k:?}"),
                                By::Nothing => "nothing".to_string(),
                            };
                            *by.entry(what).or_insert(0.0) += h.s1 - h.s0;
                            if h.by == By::Nothing {
                                bare.push(under(&rock, n, h.s0, h.s1));
                            }
                        }
                    }
                    let mut sight: Vec<(usize, usize, usize)> = Vec::new();
                    let mut coarse: Vec<usize> = Vec::new();
                    let every = num("sight", 0.0);
                    for n in (0..dug.lines.len()).filter(|_| every > 0.0) {
                        for k in 0..(rock.ways[n].len() / every) as usize {
                            let at = (k as f64 + 0.5) * every;
                            let f = rock.ways[n].at(at);
                            let eye = f.pos + DVec3::Y * 2.4;
                            let ahead = f.tangent;
                            let (all, front) =
                                triangles_in_sight(&rock, eye, ahead, 55.0, 170.0, 6000, CELL);
                            // Drawn with cells twice as wide beyond 64 m: about a quarter.
                            let near =
                                triangles_in_sight(&rock, eye, ahead, 55.0, 64.0, 6000, CELL).1;
                            coarse.push(near + (front - near) / 4);
                            sight.push((front, all, n * 10_000 + at as usize));
                        }
                    }
                    sight.sort_unstable();
                    coarse.sort_unstable();
                    let all = t.elapsed().as_secs_f64() - lines - dig;
                    let nothing = by.get("nothing").copied().unwrap_or(0.0);
                    let text = format!(
                        "{:?} {id:?}: {} lines, {len:.0} m; lines {lines:.1} s, rock {dig:.1} s, \
                         supports {all:.1} s; face {:.0} m2, lumps say {} spots unheld; \
                         nothing holds {nothing:.0} m; looks big {:.0}%",
                        dug.kind,
                        dug.lines.len(),
                        rock.lumps.face,
                        rock.lumps.unheld,
                        100.0 * looks.1 as f64 / looks.0.max(1) as f64,
                    );
                    let text = match sight.last() {
                        Some(most) => format!(
                            "{text}; rock in view ahead: over 500,000 triangles at {} of {} \
                             spots, middle {}, most {} (all round {}) on line {} at {}; coarser beyond 64 m: \
                             over at {}, most {}",
                            sight.iter().filter(|v| v.0 > 500_000).count(),
                            sight.len(),
                            sight[sight.len() / 2].0,
                            most.0,
                            most.1,
                            most.2 / 10_000,
                            most.2 % 10_000,
                            coarse.iter().filter(|&&v| v > 500_000).count(),
                            coarse[coarse.len() - 1],
                        ),
                        None => text,
                    };
                    let text = match dug.kind {
                        Kind::Shaft => format!("{text}; {}", middle(&rock, &dug)),
                        _ => text,
                    };
                    eprintln!("{text}");
                    out.lock().unwrap().push(Counted {
                        looks,
                        id,
                        kind: dug.kind,
                        len,
                        by,
                        bare,
                        text,
                    });
                }
            });
        }
    });
    let mut out = out.into_inner().unwrap();
    out.sort_by_key(|c| c.id);
    for c in &out {
        println!("{}", c.text);
        for b in &c.bare {
            println!("    {b}");
        }
    }
    for kind in [
        None,
        Some(Kind::Cavern),
        Some(Kind::Chasm),
        Some(Kind::Shaft),
        Some(Kind::Tunnels),
    ] {
        let some = out.iter().filter(|c| kind.is_none_or(|k| k == c.kind));
        let (mut len, mut by, mut n, mut looks) = (0.0, BTreeMap::new(), 0, (0, 0));
        for c in some {
            n += 1;
            len += c.len;
            looks = (looks.0 + c.looks.0, looks.1 + c.looks.1);
            for (k, v) in &c.by {
                *by.entry(k.as_str()).or_insert(0.0) += v;
            }
        }
        if n == 0 {
            continue;
        }
        let name = kind.map_or("all".to_string(), |k| format!("{k:?}"));
        let mut by: Vec<(&str, f64)> = by.into_iter().collect();
        by.sort_by(|a, b| b.1.total_cmp(&a.1));
        let by: Vec<String> = by
            .iter()
            .map(|(k, v)| format!("{k} {:.1}%", 100.0 * v / len))
            .collect();
        let big = 100.0 * looks.1 as f64 / looks.0.max(1) as f64;
        println!(
            "{name}, {n} places, {len:.0} m, looks big {big:.0}%: {}",
            by.join(", ")
        );
    }
}
