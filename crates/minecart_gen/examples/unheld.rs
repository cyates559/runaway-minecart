//! Every spot of the track of many places: what holds it, and what other track runs under it
//! (round `track-rules`). One row a spot, for `--out`; the sums are printed.
//!
//! ```text
//! cargo run --release -p minecart_gen --example unheld -- --from 1 --n 20 --at 0,0,1/0,1,2 --out rows.csv
//! ```

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use minecart_gen::choose::By;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{End, Id, Places};
use minecart_gen::supports::Rock as _;

mod kept;

/// Metres between the spots.
const STEP: f64 = 2.0;
/// Another track this near seen from above is under a spot, metres.
const BESIDE: f64 = 4.5;
/// How far down is looked, metres.
const DEEP: f64 = 45.0;
/// This near a switch a spot belongs to it, metres along a line.
const SWITCH: f64 = 30.0;

fn text(name: &str) -> Option<String> {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1)
}
fn num(name: &str, or: u64) -> u64 {
    text(name).and_then(|v| v.parse().ok()).unwrap_or(or)
}

/// A track under a spot: how far down, whether it runs along with it, whether it is its own.
#[derive(Clone, Copy)]
struct Under {
    down: f64,
    along: bool,
    own: bool,
}

/// The tracks under a spot, the nearest first, each once.
fn under(rock: &Rock, line: usize, s: f64) -> Vec<Under> {
    let f = rock.ways[line].at(s);
    let mut out: Vec<Under> = Vec::new();
    for (n, w) in rock.ways.iter().enumerate() {
        // Of every pass under it the spot nearest seen from above.
        let mut pass: Option<(f64, Under)> = None;
        let mut t = 0.0;
        while t <= w.len() {
            let g = w.at(t);
            let v = f.pos - g.pos;
            let flat = v.x.hypot(v.z);
            let far = n != line || (t - s).abs() > 25.0;
            if far && v.y > 0.8 && v.y < DEEP && flat < BESIDE {
                let here = Under {
                    down: v.y,
                    along: g.tangent.dot(f.tangent).abs() > 0.8,
                    own: n == line,
                };
                if pass.is_none_or(|p| flat < p.0) {
                    pass = Some((flat, here));
                }
            } else if let Some(p) = pass.take() {
                out.push(p.1);
            }
            t += 1.0;
        }
        out.extend(pass.map(|p| p.1));
    }
    out.sort_by(|a, b| a.down.total_cmp(&b.down));
    out
}

fn main() {
    let (from, n, threads) = (num("from", 1), num("n", 10), num("threads", 6) as usize);
    let place = |t: &str| -> Id {
        let v: Vec<i64> = t.split(',').map(|v| v.parse().unwrap()).collect();
        (v[0], v[1], v[2])
    };
    let at = text("at").unwrap_or("0,0,1/0,1,2/1,0,4/0,-1,8".into());
    let ids: Vec<Id> = at.split('/').map(place).collect();
    let jobs: Vec<(u64, Id)> = (from..from + n)
        .flat_map(|s| ids.iter().map(move |id| (s, *id)))
        .collect();
    // (`--places 39:0,1,2/42:1,0,4`: these and no others.)
    let jobs = match text("places") {
        None => jobs,
        Some(t) => (t.split('/'))
            .map(|t| t.split_once(':').expect("mine:place"))
            .map(|(seed, id)| (seed.parse().expect("a mine"), place(id)))
            .collect(),
    };
    let digging = Digging::default();
    let (next, all) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(&(seed, id)) = jobs.get(i) else {
                    return;
                };
                let places = Places::new(seed);
                let t = Instant::now();
                let dug = kept::dig(&places, id);
                let lines = t.elapsed().as_secs_f64();
                let t = Instant::now();
                let rock = Rock::new(&places, &dug, &digging, Look::of(seed, id));
                let dig = t.elapsed().as_secs_f64();
                let mut rows = String::new();
                let mut sum: BTreeMap<String, f64> = BTreeMap::new();
                for (n, w) in rock.ways.iter().enumerate() {
                    let mut at: Vec<f64> = Vec::new();
                    for (m, l) in dug.lines.iter().enumerate() {
                        for (end, own) in [(l.from, 0.0), (l.to, l.len)] {
                            match end {
                                End::On(k, s) if k == n => at.push(s),
                                End::On(..) if m == n => at.push(own),
                                _ => {}
                            }
                        }
                    }
                    let mut s = 0.5 * STEP;
                    while s < w.len() {
                        let held = rock.held[n].iter().find(|h| s >= h.s0 && s <= h.s1);
                        let none = held.is_none_or(|h| h.by == By::Nothing) && !w.is_bare(s);
                        let by = match held.map(|h| h.by) {
                            Some(By::Ground) => "Ground".to_string(),
                            Some(By::Support(k)) => format!("{k:?}"),
                            Some(By::Span(k)) => format!("Span{k:?}"),
                            _ if none => "NOTHING".into(),
                            _ => "gap".into(),
                        };
                        let below = under(&rock, n, s);
                        let near = at
                            .iter()
                            .map(|t| (t - s).abs())
                            .fold(f64::INFINITY, f64::min);
                        let first = below.first();
                        let p = w.at(s).pos;
                        // (With a hand's breadth under the ties to begin with.)
                        let floor = rock.hit(p - glam::DVec3::Y * 0.6, -glam::DVec3::Y, 80.0);
                        let floor = floor.map_or(80.0, |q| p.y - q.y);
                        let list: Vec<String> = below
                            .iter()
                            .map(|u| {
                                format!(
                                    "{:.1}{}{}",
                                    u.down,
                                    if u.along { "a" } else { "x" },
                                    if u.own { "o" } else { "t" }
                                )
                            })
                            .collect();
                        writeln!(
                            rows,
                            "{seed},{} {} {},{:?},{n},{s:.0},{by},{near:.0},{floor:.0},{}",
                            id.0,
                            id.1,
                            id.2,
                            dug.kind,
                            list.join(" ")
                        )
                        .unwrap();
                        *sum.entry("track".into()).or_default() += STEP;
                        if none {
                            *sum.entry("NOTHING".into()).or_default() += STEP;
                            let why = match first {
                                _ if below.iter().any(|u| u.own && u.down < 22.0) => "over itself",
                                _ if near < SWITCH => "at a switch",
                                Some(u) if u.down < 22.0 && u.along => "along over another",
                                Some(u) if u.down < 22.0 => "across over another",
                                _ => "no track under it",
                            };
                            *sum.entry(format!("NOTHING, {why}")).or_default() += STEP;
                        }
                        s += STEP;
                    }
                }
                let real = |e: End| e != End::Nowhere;
                let splits = dug.lines.iter();
                let splits = splits.filter(|l| matches!(l.from, End::On(..)) && real(l.to));
                // (A mark of its lines, to tell which places a rule changes.)
                let mark = dug.lines.iter().fold(0u64, |h, l| {
                    let of = l.len.to_bits() ^ l.start.pos.x.to_bits().rotate_left(17);
                    (h ^ of).wrapping_mul(0x100_0000_01b3)
                });
                let took = (lines, dig, dug.lines.len(), splits.count(), mark);
                all.lock()
                    .unwrap()
                    .push((seed, id, dug.kind, rows, sum, took));
            });
        }
    });
    let mut all = all.into_inner().unwrap();
    all.sort_by_key(|a| (a.0, a.1));
    let mut sums: BTreeMap<String, f64> = BTreeMap::new();
    let (mut rows, mut with) = (String::new(), 0);
    let (mut lines, mut dig, mut many) = (0.0, 0.0, 0);
    let (mut splits, mut marks) = (0, String::new());
    for (seed, id, kind, own, sum, took) in &all {
        rows += own;
        lines += took.0;
        dig += took.1;
        many += took.2;
        splits += took.3;
        marks += &format!(
            "{seed}:{},{},{} {:x} {:.1}\n",
            id.0,
            id.1,
            id.2,
            took.4,
            sum.get("NOTHING").copied().unwrap_or(0.0)
        );
        let bad = sum.get("NOTHING").copied().unwrap_or(0.0);
        if bad > 0.0 {
            with += 1;
        }
        if bad >= 20.0 {
            println!("mine {seed} {id:?} {kind:?}: {bad:.0} m held by nothing");
        }
        for (k, v) in sum {
            *sums.entry(k.clone()).or_default() += v;
        }
    }
    let n = all.len() as f64;
    println!(
        "== {} places, {with} with track held by nothing; {:.1} lines each; lines {:.1} s, rock {:.1} s a place",
        all.len(),
        many as f64 / n,
        lines / n,
        dig / n
    );
    println!("    ways out of a switch: {splits}");
    if let Some(out) = text("marks") {
        std::fs::write(out, marks).expect("the marks");
    }
    let track = sums["track"];
    for (k, v) in &sums {
        println!("    {k}: {v:.0} m, {:.3} %", 100.0 * v / track);
    }
    if let Some(out) = text("out") {
        std::fs::write(out, rows).expect("the rows");
    }
}
