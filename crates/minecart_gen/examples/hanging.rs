//! How much of the track of some places nothing holds, and why, and how long the legs under the
//! rest are (round `rock-support`, the night of 26 December).
//!
//! ```text
//! cargo run --release -p minecart_gen --example hanging -- --seed 3 --at 0,1,1/0,3,3
//! ```

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use glam::DVec3;
use minecart_gen::choose::By;
use minecart_gen::density::level_basis;
use minecart_gen::mine::dress::Dress;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{Id, Places};
use minecart_gen::supports::{Kind, Rock as _, Run};

mod kept;

fn text(name: &str) -> Option<String> {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1)
}

type Tally = BTreeMap<String, f64>;

/// How far under a spot of a line the next track runs that its legs would meet, and whether
/// that one runs along with it.
fn below(rock: &Rock, line: usize, s: f64) -> Option<(f64, bool)> {
    let f = rock.ways[line].at(s);
    let (r, _) = level_basis(f.tangent);
    let mut least: Option<(f64, bool)> = None;
    for (n, w) in rock.ways.iter().enumerate() {
        let mut t = 0.0;
        while t <= w.len() {
            let g = w.at(t);
            let v = f.pos - g.pos;
            let own = n == line && (t - s).abs() < 25.0;
            let flat = DVec3::new(v.x, 0.0, v.z);
            if v.y > 0.8 && v.y < 45.0 && !own && flat.length() < 4.5 {
                let along = g.tangent.dot(f.tangent).abs() > 0.8;
                if least.is_none_or(|l| v.y < l.0) {
                    least = Some((v.y, along));
                }
            }
            t += 1.0;
        }
        let _ = r;
    }
    least
}

/// How the ground lies on both sides of a line where it lies on rock: a drop of over 6 m on
/// both within 9 m is a ridge.
fn ridge(rock: &Rock, p: DVec3, r: DVec3) -> bool {
    [1.0, -1.0].iter().all(|side| {
        [6.0, 9.0].iter().any(|x| {
            let q = p + r * (side * x) + DVec3::Y * 1.5;
            !rock.solid(q) && rock.hit(q, -DVec3::Y, 7.5).is_none()
        })
    })
}

fn count(rock: &Rock, more: bool) -> (Tally, Vec<String>) {
    let mut t = Tally::new();
    let mut said = Vec::new();
    for (n, w) in rock.ways.iter().enumerate() {
        let eval = |s: f64| w.at(s);
        // (A lamp stands every 14 m; so far from the next one it is dark.)
        let lamps: Vec<f64> = match text("lamps") {
            Some(_) => {
                let own = Dress::of(rock, n, (0.0, w.len()));
                own.lamps.iter().map(|l| l.s).collect()
            }
            None => Vec::new(),
        };
        for (i, h) in rock.held[n].iter().enumerate() {
            let len = h.s1 - h.s0;
            *t.entry("0 track".into()).or_default() += len;
            let name = match h.by {
                By::Ground => "ground".to_string(),
                By::Support(k) => format!("{k:?}"),
                By::Span(k) => format!("bridge {k:?}"),
                By::Nothing => "NOTHING".into(),
            };
            *t.entry(format!("1 {name}")).or_default() += len;
            if text("lamps").is_some() {
                let m = (len / 2.0).ceil().max(1.0) as usize;
                for k in 0..m {
                    let s = h.s0 + (k as f64 + 0.5) * len / m as f64;
                    let lit = lamps.iter().any(|l| (l - s).abs() < 12.0);
                    if !lit && !w.is_bare(s) {
                        *t.entry(format!("8 dark on {name}")).or_default() += len / m as f64;
                        *t.entry("8 dark, all".into()).or_default() += len / m as f64;
                    }
                }
            }
            if name == "Astride" && len > 7.0 {
                let p = w.at(0.5 * (h.s0 + h.s1)).pos;
                said.push(format!(
                    "astride: line {n} {:.0}..{:.0} at {p:.1}",
                    h.s0, h.s1
                ));
            }
            let lies = name == "ground" || name.starts_with("Ledge");
            if lies {
                let m = (len / 2.0).ceil().max(1.0) as usize;
                for k in 0..m {
                    let f = w.at(h.s0 + (k as f64 + 0.5) * len / m as f64);
                    if ridge(rock, f.pos, level_basis(f.tangent).0) {
                        *t.entry("5 on a ridge of rock, a drop on both sides".into())
                            .or_default() += len / m as f64;
                    }
                }
            }
            if h.by == By::Nothing {
                let mut bare = 0.0;
                let mut why = Tally::new();
                let m = len.ceil().max(1.0) as usize;
                for k in 0..m {
                    let s = h.s0 + (k as f64 + 0.5) * len / m as f64;
                    let one = len / m as f64;
                    if w.is_bare(s) {
                        bare += one;
                        continue;
                    }
                    let p = w.at(s).pos;
                    let floor = rock.hit(p - DVec3::Y * 0.6, -DVec3::Y, 80.0);
                    let floor = floor.map_or(80.0, |q| p.y - q.y);
                    let what = match below(rock, n, s) {
                        Some((d, true)) if d < floor + 2.0 => "a track along under it",
                        Some((d, false)) if d < floor + 2.0 => "a track across under it",
                        _ if floor > 18.0 => "floor deeper than 18 m",
                        _ => "floor in reach",
                    };
                    *why.entry(what.into()).or_default() += one;
                    let frame = minecart_gen::supports::astride::why(&w.at(s), rock);
                    *t.entry(format!("4 no frame astride: {frame}")).or_default() += one;
                }
                *t.entry("2 nothing, but a jump's gap".into()).or_default() += bare;
                for (what, m) in &why {
                    *t.entry(format!("2 nothing: {what}")).or_default() += m;
                }
                if more && len - bare > 0.5 {
                    said.push(format!("line {n} {:.0}..{:.0}: {why:.0?}", h.s0, h.s1));
                    let mut s = h.s0;
                    let mut row = String::new();
                    while s <= h.s1 + 0.01 {
                        let f = w.at(s);
                        let lines = rock.ways.len();
                        let run = Run {
                            kind: Kind::Astride,
                            s0: s,
                            s1: (s + 4.0).min(w.len()),
                            eval: &eval,
                            rock,
                            key: 0,
                        };
                        let frame = run.frame(0);
                        let bad = |b: &[minecart_gen::timber::Beam]| {
                            let of = b.iter().filter(|b| !rock.free(b, n, (s - 4.0, s + 4.0)));
                            of.map(|b| b.key.2.to_string())
                                .collect::<Vec<_>>()
                                .join("+")
                        };
                        let bay = run.bay(0);
                        let near = (0..lines).filter(|&m| m != n).filter_map(|m| {
                            let o = &rock.ways[m];
                            let d = (0..(o.len() as usize)).map(|t| o.at(t as f64).pos - f.pos);
                            let flat = |v: &DVec3| v.x.hypot(v.z);
                            d.filter(|v| flat(v) < 5.0 && v.y < 0.5 && v.y > -9.0)
                                .min_by(|a, b| flat(a).total_cmp(&flat(b)))
                                .map(|v| format!("{m}:{:.1}/{:.1}", flat(&v), v.y))
                        });
                        row += &format!(
                            " [{s:.0} {} frame({}) bay({}) near {}]",
                            minecart_gen::supports::astride::why(&f, rock),
                            bad(&frame.beams),
                            bad(&bay.beams),
                            near.collect::<Vec<_>>().join(" ")
                        );
                        s += 4.0;
                    }
                    said.push(row);
                }
            }
            let (By::Support(kind) | By::Span(kind)) = h.by else {
                continue;
            };
            let run = Run {
                kind,
                s0: h.s0,
                s1: h.s1,
                eval: &eval,
                rock,
                key: 0,
            };
            let (pitch, m) = run.pitch();
            for k in 0..=m {
                let s = h.s0 + pitch * k as f64;
                let built = run.frame(k);
                let feet = built.feet.iter().map(|q| w.at(s).pos.y - q.y);
                // (Of a frame astride the legs themselves: its cap may hang low at one end.)
                let legs = built.beams.iter().filter(|b| matches!(b.key.2, 3 | 4));
                let deep = match kind {
                    Kind::Astride => legs.map(|b| b.a.distance(b.b)).fold(0.0, f64::max),
                    _ => feet.fold(0.0, f64::max),
                };
                if deep > 19.5 {
                    *t.entry("3 frames with a leg over 19 m".into()).or_default() += 1.0;
                    if more {
                        said.push(format!(
                            "line {n} at {s:.0}, {kind:?}: a leg {deep:.0} m down"
                        ));
                    }
                }
            }
            let _ = i;
        }
    }
    // How much track runs over another that is 3 to 22 m down.
    for (n, w) in rock.ways.iter().enumerate() {
        let spots: Vec<DVec3> = (0..w.len() as usize).map(|s| w.at(s as f64).pos).collect();
        let over = |i: usize| {
            rock.ways.iter().enumerate().any(|(m, o)| {
                (0..o.len() as usize).step_by(2).any(|k| {
                    if m == n && k.abs_diff(i) < 25 {
                        return false;
                    }
                    let d = spots[i] - o.at(k as f64).pos;
                    (3.0..22.0).contains(&d.y) && d.x.hypot(d.z) < 5.0
                })
            })
        };
        let all = (0..spots.len()).step_by(4).filter(|&i| over(i)).count();
        *t.entry("7 over another track, 3 to 22 m down".into())
            .or_default() += 4.0 * all as f64;
    }
    let lumps = rock.lumps.hanging();
    for l in &lumps {
        let p = l.iter().map(|&i| rock.lumps.mid(i)).sum::<DVec3>() / l.len() as f64;
        said.push(format!("hanging lump of {} at {p:.0}", l.len()));
    }
    *t.entry("9 lumps hanging".into()).or_default() += lumps.len() as f64;
    let solid = rock.lumps.solid.iter().filter(|s| **s).count();
    *t.entry("6 lumps of rock".into()).or_default() += solid as f64;
    (t, said)
}

fn main() {
    let seed: u64 = text("seed").map_or(3, |v| v.parse().unwrap());
    let place = |t: &str| -> Id {
        let v: Vec<i64> = t.split(',').map(|v| v.parse().unwrap()).collect();
        (v[0], v[1], v[2])
    };
    let ids: Vec<Id> = text("at").unwrap().split('/').map(place).collect();
    let threads: usize = text("threads").map_or(4, |v| v.parse().unwrap());
    let digging = Digging::default();
    let (next, all) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(&id) = ids.get(i) else { return };
                let places = Places::new(seed);
                let dug = kept::dig(&places, id);
                let from = Instant::now();
                let rock = Rock::new(&places, &dug, &digging, Look::of(seed, id));
                let took = from.elapsed().as_secs_f64();
                if let Some(at) = text("column") {
                    let (n, s) = at.split_once(':').unwrap();
                    let (n, s): (usize, f64) = (n.parse().unwrap(), s.parse().unwrap());
                    let f = rock.ways[n].at(s);
                    let (r, _) = level_basis(f.tangent);
                    println!(
                        "line {n} at {s}: {:.1}, box from {:.1}",
                        f.pos, rock.lumps.o
                    );
                    for x in [-8.0, -4.0, 0.0, 4.0, 8.0] {
                        let mut row = String::new();
                        let mut y = 0.0;
                        while y < 100.0 {
                            let p = f.pos + r * x - DVec3::Y * y;
                            let q = ((p - rock.lumps.o) / 4.0).floor();
                            let out = q.y < 0.0;
                            let i = ((q.y * 74.0 + q.z) * 74.0 + q.x) as usize;
                            let lump = !out && rock.lumps.solid[i];
                            let cut = !out && rock.lumps.cut[i];
                            row.push(match (out, cut, lump, rock.solid(p)) {
                                (true, ..) => 'x',
                                (_, true, ..) => 'T',
                                (_, _, true, true) => '#',
                                (_, _, true, false) => 'o',
                                (_, _, false, true) => '+',
                                _ => '.',
                            });
                            y += 2.0;
                        }
                        println!("  {x:>4}: {row}");
                    }
                }
                if let Some(dir) = text("map") {
                    // Every line from above: x, z, height, what holds it.
                    let mut out = String::new();
                    for (n, w) in rock.ways.iter().enumerate() {
                        for k in 0..=(w.len() / 2.0) as usize {
                            let s = 2.0 * k as f64;
                            let p = w.at(s).pos;
                            let h = rock.held[n].iter().find(|h| s >= h.s0 && s <= h.s1);
                            let by = h.map_or("none".into(), |h| format!("{:?}", h.by));
                            out += &format!("{n} {s:.0} {:.1} {:.1} {:.1} {by}\n", p.x, p.z, p.y);
                        }
                    }
                    let (x, y, z) = id;
                    std::fs::write(format!("{dir}/{x}_{y}_{z}.txt"), out).expect("the map");
                }
                let (t, said) = count(&rock, text("more").is_some());
                all.lock()
                    .unwrap()
                    .push((i, id, format!("{:?}", dug.kind), took, t, said));
            });
        }
    });
    let mut all = all.into_inner().unwrap();
    all.sort_by_key(|a| a.0);
    let mut sum = Tally::new();
    for (_, id, kind, took, t, said) in &all {
        let get = |k: &str| t.get(k).copied().unwrap_or(0.0);
        let bare = get("2 nothing, but a jump's gap");
        let non = get("1 NOTHING") - bare;
        println!(
            "{id:?} {kind}: {:.0} m, nothing under {non:.0} m ({:.1} %), long legs {:.0}, {took:.1} s",
            get("0 track"),
            100.0 * non / get("0 track"),
            get("3 frames with a leg over 19 m")
        );
        said.iter().for_each(|s| println!("    {s}"));
        for (k, v) in t {
            *sum.entry(k.clone()).or_default() += v;
        }
    }
    let track = sum["0 track"];
    println!("== {} places", all.len());
    for (k, v) in &sum {
        println!("    {k}: {v:.0}, {:.2} %", 100.0 * v / track);
    }
}
