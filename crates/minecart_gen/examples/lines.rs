//! What the first layer gives a track that does not seek it (round W2, the rethink of
//! 2026-12-21): straight lines falling at their depth's slope through the hollows, any way,
//! anywhere. A network laid on a lattice (`notes/rounds/W2-rethink.md`) meets the hollows
//! like this, so this is what its rides have before any cave is grown for them, and what
//! the rock near them costs. No window, nothing of the game changes.
//!
//! `cargo run --release -p minecart_gen --example lines -- [--seed 1] [--lines 60] [--km 1]
//!  [--cost 24] [--tune key=value,...]`
//!
//! `--tune` takes the hollows' dials: `amount place sheet flat tall wide least spread share
//! link pinch fill`. It prints one row of a Markdown table a run; `--head` prints the heads.

use glam::DVec3;
use minecart_gen::camera::{chunks_within, mesh_chunks};
use minecart_gen::grown::{GrowParams, Grown, Hold, Made, Strand};
use minecart_gen::hollows::{HollowParams, Hollows, Kind, Region};
use minecart_gen::mesh::{mesh_chunk_styled, BlockClass, Field, MeshStyle};
use minecart_gen::rng::{fnv1a, Rng};
use minecart_gen::roam::{grade_at, STEP};

const CELL: f64 = 0.8;

/// The hollows alone.
struct Bare<'a>(&'a Region);

impl Field for Bare<'_> {
    fn density(&self, p: DVec3) -> f64 {
        self.0.sd(p).0
    }
    fn shade(&self, _c: DVec3, _n: DVec3) -> [f32; 3] {
        [0.5, 0.5, 0.5]
    }
    fn classify(&self, centre: DVec3, half_diag: f64) -> BlockClass {
        if self.0.sd(centre).0 > half_diag * 2.0 + 2.0 {
            BlockClass::Solid
        } else {
            BlockClass::Mixed
        }
    }
}

/// The value a tenth, a half and nine tenths of `v` are under.
fn spread(v: &mut [f64]) -> (f64, f64, f64) {
    if v.is_empty() {
        return (0.0, 0.0, 0.0);
    }
    v.sort_by(f64::total_cmp);
    let at = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    (at(0.1), at(0.5), at(0.9))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| -> Option<String> {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1).cloned())
    };
    let num = |name: &str, or: f64| arg(name).map_or(or, |v| v.parse().expect(name));
    let seed = num("--seed", 1.0) as u64;
    let lines = num("--lines", 60.0) as usize;
    let km = num("--km", 1.0);
    let cost = num("--cost", 24.0) as usize;
    let mut rock = HollowParams::default();
    let tune = arg("--tune").unwrap_or_default();
    for pair in tune.split(',').filter(|s| !s.is_empty()) {
        let (k, v) = pair.split_once('=').expect("--tune key=value");
        let v: f64 = v.parse().expect("--tune value");
        match k {
            "amount" => rock.amount = v,
            "place" => rock.place_wave = v,
            "sheet" => rock.sheet_wave = v,
            "flat" => rock.flatness = v,
            "tall" => rock.tall = v,
            "wide" => rock.wide = v,
            "least" => rock.thin_least = v,
            "spread" => rock.spread = v,
            "share" => rock.spread_share = v,
            "link" => rock.link = v,
            "pinch" => rock.pinch = v,
            "fill" => rock.site_fill = v,
            other => panic!("--tune: unknown key {other}"),
        }
    }
    if args.iter().any(|a| a == "--head") {
        println!("| The hollows | Of a line in a hollow: cave / cavern / chasm / big cavern | all | A stay in a hollow: 1 in 10 under, median, 1 in 10 over, m | The rock between two stays: the same | Held by: the cut's floor / the ground / a trestle (16 m) / a wall / a bridge / nothing in reach | Triangles of rock within 60 m: average, most |");
        println!("|---|---|---|---|---|---|---|");
    }
    let hollows = Hollows::new(seed, rock);
    let mut rng = Rng::new(seed, 0, fnv1a("lines"));
    let n = (km * 1000.0 / STEP) as usize;
    let mut share = [0usize; 5];
    let mut holds = [0usize; 6];
    let (mut stays, mut gaps): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    let mut total = 0usize;
    let mut eyes: Vec<DVec3> = Vec::new();
    for li in 0..lines {
        // Anywhere, any way, falling as its depth says.
        let mut p = DVec3::new(
            rng.range(-6000.0, 6000.0),
            -rng.range(250.0, 1500.0),
            rng.range(-6000.0, 6000.0),
        );
        let yaw = rng.range(0.0, std::f64::consts::TAU);
        let mut pts = Vec::with_capacity(n + 1);
        for _ in 0..=n {
            pts.push(p);
            let g = grade_at(-p.y).to_radians();
            p += DVec3::new(yaw.cos() * g.cos(), -g.sin(), yaw.sin() * g.cos()) * STEP;
        }
        let pad = DVec3::splat(80.0);
        let (lo, hi) = pts
            .iter()
            .fold((pts[0], pts[0]), |(lo, hi), q| (lo.min(*q), hi.max(*q)));
        let region = hollows.region(lo - pad, hi + pad);
        let none = GrowParams::none();
        let key = ([li as i64, 0, 0], [li as i64, 1, 0]);
        let strand = Strand::new(seed, &none, &region, key, pts.clone());
        let g = Grown::new(seed, none, region, vec![strand]);
        let s = g.strand(key).expect("the line's strand");
        let made = g.made(s);
        let held = g.holds(s, &made, 16.0);
        let mut run = 0usize;
        let mut was: Option<bool> = None;
        // A line's first and last runs are cut short by its ends: not counted.
        let mut first = true;
        for (m, h) in made.iter().zip(&held) {
            total += 1;
            let k = match m {
                Made::Hollow(Kind::Cave) => 0,
                Made::Hollow(Kind::Cavern) => 1,
                Made::Hollow(Kind::Chasm) => 2,
                Made::Hollow(Kind::Sited) => 3,
                _ => 4,
            };
            share[k] += 1;
            holds[match h {
                Hold::Cut => 0,
                Hold::Ground => 1,
                Hold::Trestle => 2,
                Hold::Wall => 3,
                Hold::Bridge => 4,
                Hold::Pier => 5,
            }] += 1;
            let inside = k < 4;
            if was == Some(inside) {
                run += 1;
            } else {
                if let Some(w) = was {
                    if !first {
                        if w {
                            stays.push(run as f64 * STEP);
                        } else {
                            gaps.push(run as f64 * STEP);
                        }
                    }
                    first = false;
                }
                was = Some(inside);
                run = 1;
            }
        }
        if li < cost {
            eyes.push(pts[n / 2]);
        }
    }
    // The rock near the lines: the chunks whose middles are within 60 m.
    let mut tris: Vec<f64> = eyes
        .iter()
        .map(|eye| {
            let pad = DVec3::splat(100.0);
            let region = hollows.region(*eye - pad, *eye + pad);
            let coords: Vec<_> = chunks_within(*eye, 60.0, CELL)
                .into_iter()
                .filter(|c| c.centre(CELL).distance(*eye) <= 60.0)
                .collect();
            mesh_chunks(&coords, |c| {
                mesh_chunk_styled(&Bare(&region), c, CELL, MeshStyle::Lattice)
            })
            .iter()
            .map(|m| m.triangles())
            .sum::<usize>() as f64
        })
        .collect();
    let pct = |k: usize| 100.0 * k as f64 / total.max(1) as f64;
    let (s, g) = (spread(&mut stays), spread(&mut gaps));
    let average = tris.iter().sum::<f64>() / tris.len().max(1) as f64;
    let most = tris.iter().cloned().fold(0.0, f64::max);
    tris.clear();
    println!(
        "| {} | {:.1} / {:.1} / {:.1} / {:.1} % | **{:.1} %** | {:.0}, {:.0}, {:.0} | {:.0}, {:.0}, {:.0} | {:.1} / {:.1} / {:.1} / {:.1} / {:.1} / **{:.2}** % | {:.0},000, {:.0},000 |",
        if tune.is_empty() { "as approved" } else { &tune },
        pct(share[0]),
        pct(share[1]),
        pct(share[2]),
        pct(share[3]),
        pct(share[0] + share[1] + share[2] + share[3]),
        s.0,
        s.1,
        s.2,
        g.0,
        g.1,
        g.2,
        pct(holds[0]),
        pct(holds[1]),
        pct(holds[2]),
        pct(holds[3]),
        pct(holds[4]),
        pct(holds[5]),
        average / 1000.0,
        most / 1000.0,
    );
}
