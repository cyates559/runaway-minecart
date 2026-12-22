//! What a track that does not seek the hollows is in (round W2, the rethink of 2026-12-21):
//! straight lines falling at their depth's slope through the world, any way, anywhere. A
//! network laid on a lattice (`notes/rounds/W2-rethink.md`) meets the hollows like this, so
//! this is what its rides have between their junctions, and what the rock near them costs:
//! the first layer alone, or with the caves grown round the lines (`--grow`). No window,
//! nothing of the game changes.
//!
//! `cargo run --release -p minecart_gen --example lines -- [--seed 1] [--lines 60] [--km 1]
//!  [--cost 24] [--grow] [--head] [--tune key=value,...]`
//!
//! `--tune` takes the hollows' dials (`amount place sheet flat tall wide least spread share
//! link pinch fill`) and, for `--grow`, the third layer's (`system deeper taper near swell
//! most cavern cwide chasm deep gspread gflat zone`). It prints one row of a Markdown table
//! a run; `--head` prints the heads first.

use std::collections::BTreeSet;

use glam::DVec3;
use minecart_gen::camera::{chunks_within, mesh_chunks, par_rows};
use minecart_gen::grown::{GrowParams, Grown, Hold, Made, Strand};
use minecart_gen::hollows::{HollowParams, Hollows, Region};
use minecart_gen::mesh::{mesh_chunk_styled, BlockClass, ChunkCoord, Field, MeshStyle};
use minecart_gen::rng::{fnv1a, Rng};
use minecart_gen::roam::{grade_at, STEP};

const CELL: f64 = 0.8;

/// The hollows and the tracks' layer as the mesher sees them.
struct Rock<'a>(&'a Grown);

impl Field for Rock<'_> {
    fn density(&self, p: DVec3) -> f64 {
        self.0.sd(p).0
    }
    fn shade(&self, _c: DVec3, _n: DVec3) -> [f32; 3] {
        [0.5, 0.5, 0.5]
    }
    fn classify(&self, centre: DVec3, half_diag: f64) -> BlockClass {
        // The hollows' `sd` is a rough distance: trust it only with room to spare.
        if self.0.region.sd(centre).0 > half_diag * 2.0 + 2.0
            && self.0.no_track_within(centre, half_diag + 1.0)
        {
            BlockClass::Solid
        } else {
            BlockClass::Mixed
        }
    }
}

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

/// The triangles of the chunks that hold rock in sight from `eye` within `reach`: `rays`
/// looks spread evenly over every way, each marched through the air until it meets rock.
/// A chunk counts whole once any look ends in it, so this is over what is seen, never
/// under.
///
/// Two counts: all round (what would have to be built), and within 55 degrees of `ahead`
/// (what a camera looking down the track has in view at once).
fn in_sight<F: Field + Sync>(
    field: &F,
    eye: DVec3,
    ahead: DVec3,
    reach: f64,
    rays: usize,
) -> (f64, f64) {
    let golden = std::f64::consts::PI * (3.0 - 5f64.sqrt());
    let cone = 55f64.to_radians().cos();
    let ends = par_rows(rays, |i| {
        let y = 1.0 - 2.0 * (i as f64 + 0.5) / rays as f64;
        let r = (1.0 - y * y).sqrt();
        let a = golden * i as f64;
        let dir = DVec3::new(r * a.cos(), y, r * a.sin());
        let mut t = 0.0;
        while t < reach {
            let d = field.density(eye + dir * t);
            if d >= 0.0 {
                // A surface on a chunk's border is meshed on both sides of it.
                return Some((
                    [
                        ChunkCoord::of_point(eye + dir * t, CELL),
                        ChunkCoord::of_point(eye + dir * (t + 0.8), CELL),
                    ],
                    dir.dot(ahead) >= cone,
                ));
            }
            t += (0.6 * d.abs()).clamp(0.4, 3.0);
        }
        None
    });
    let (mut seen, mut front): (BTreeSet<ChunkCoord>, BTreeSet<ChunkCoord>) = Default::default();
    for (chunks, in_front) in ends.into_iter().flatten() {
        for c in chunks {
            seen.insert(c);
            if in_front {
                front.insert(c);
            }
        }
    }
    let coords: Vec<ChunkCoord> = seen.into_iter().collect();
    let each = par_rows(coords.len(), |i| {
        mesh_chunk_styled(field, coords[i], CELL, MeshStyle::Lattice).triangles()
    });
    let all = each.iter().sum::<usize>() as f64;
    let ahead = coords
        .iter()
        .zip(&each)
        .filter(|(c, _)| front.contains(c))
        .map(|(_, n)| *n)
        .sum::<usize>() as f64;
    (all, ahead)
}

fn tris<F: Field + Sync>(field: &F, eye: DVec3) -> f64 {
    let coords: Vec<_> = chunks_within(eye, 60.0, CELL)
        .into_iter()
        .filter(|c| c.centre(CELL).distance(eye) <= 60.0)
        .collect();
    mesh_chunks(&coords, |c| {
        mesh_chunk_styled(field, c, CELL, MeshStyle::Lattice)
    })
    .iter()
    .map(|m| m.triangles())
    .sum::<usize>() as f64
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| -> Option<String> {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1).cloned())
    };
    let has = |name: &str| args.iter().any(|a| a == name);
    let num = |name: &str, or: f64| arg(name).map_or(or, |v| v.parse().expect(name));
    let seed = num("--seed", 1.0) as u64;
    let lines = num("--lines", 60.0) as usize;
    let km = num("--km", 1.0);
    let cost = num("--cost", 24.0) as usize;
    let mut rock = HollowParams::default();
    let mut grow = if has("--grow") {
        GrowParams::default()
    } else {
        GrowParams::none()
    };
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
            "system" => grow.system = v,
            "deeper" => grow.system_in = v,
            "taper" => grow.taper = v,
            "near" => grow.near = v,
            "swell" => grow.swell = v,
            "most" => grow.most = v,
            "cavern" => grow.cavern.0 = v,
            "cwide" => grow.cavern.1 = v,
            "chasm" => grow.chasm.0 = v,
            "deep" => grow.chasm.1 = v,
            "gspread" => grow.spread_share = v,
            "gflat" => grow.flat_share = v,
            "zone" => grow.zone_share = v,
            other => panic!("--tune: unknown key {other}"),
        }
    }
    if has("--head") {
        println!("| The setting | Of a line: a mined drift / a natural bore / a grown cave / a hollow of the first layer | not in a drift | A natural stretch: 1 in 10 under, median, 1 in 10 over, m | A drift: the same | Held by: the cut's floor / the ground / a trestle (16 m) / a wall / a bridge / nothing in reach | Triangles of rock within 60 m: average, most (the hollows alone) | Triangles of rock in view ahead within 210 m (the chunks a look within 55 degrees of the way ahead ends in): average, most (average where the cart is in the open, in a drift) | The same all round (what would be built) |");
        println!("|---|---|---|---|---|---|---|---|---|");
    }
    let hollows = Hollows::new(seed, rock);
    let mut rng = Rng::new(seed, 0, fnv1a("lines"));
    let n = (km * 1000.0 / STEP) as usize;
    let mut share = [0usize; 4];
    let mut holds = [0usize; 6];
    let (mut stays, mut gaps): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    let mut total = 0usize;
    let (mut all, mut bare): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    let (mut sight, mut sight_in): (Vec<f64>, Vec<bool>) = (Vec::new(), Vec::new());
    let mut view: Vec<f64> = Vec::new();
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
        let pad = DVec3::splat(120.0);
        let (lo, hi) = pts
            .iter()
            .fold((pts[0], pts[0]), |(lo, hi), q| (lo.min(*q), hi.max(*q)));
        let region = hollows.region(lo - pad, hi + pad);
        let key = ([li as i64, 0, 0], [li as i64, 1, 0]);
        let strand = Strand::new(seed, &grow, &region, key, pts.clone());
        let g = Grown::new(seed, grow, region, vec![strand]);
        let s = g.strand(key).expect("the line's strand");
        let made = g.made(s);
        let held = g.holds(s, &made, 16.0);
        let mut run = 0usize;
        let mut was: Option<bool> = None;
        // A line's first and last runs are cut short by its ends: not counted.
        let mut first = true;
        for (m, h) in made.iter().zip(&held) {
            total += 1;
            share[match m {
                Made::Drift => 0,
                Made::Bore => 1,
                Made::Cave => 2,
                Made::Hollow(_) => 3,
            }] += 1;
            holds[match h {
                Hold::Cut => 0,
                Hold::Ground => 1,
                Hold::Trestle => 2,
                Hold::Wall => 3,
                Hold::Bridge => 4,
                Hold::Pier => 5,
            }] += 1;
            let natural = m.natural();
            if was == Some(natural) {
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
                was = Some(natural);
                run = 1;
            }
        }
        // The rock near the line: the chunks whose middles are within 60 m of its middle,
        // and the chunks in sight from the cart there and at its quarters, out to 210 m.
        if li < cost {
            let eye = pts[n / 2];
            all.push(tris(&Rock(&g), eye));
            bare.push(tris(&Bare(&g.region), eye));
            for k in [n / 4, n / 2, 3 * n / 4] {
                let eye = pts[k] + DVec3::Y * 1.7;
                let ahead = (pts[k + 1] - pts[k]).normalize();
                let (round, front) = in_sight(&Rock(&g), eye, ahead, 210.0, 6000);
                sight.push(round);
                view.push(front);
                sight_in.push(made[k].natural());
            }
        }
    }
    let pct = |k: usize| 100.0 * k as f64 / total.max(1) as f64;
    let (s, g) = (spread(&mut stays), spread(&mut gaps));
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64 / 1000.0;
    let most = |v: &[f64]| v.iter().cloned().fold(0.0, f64::max) / 1000.0;
    let name = match (has("--grow"), tune.is_empty()) {
        (false, true) => "as approved, nothing grown".to_string(),
        (true, true) => "caves grown".to_string(),
        (false, false) => format!("nothing grown, {tune}"),
        (true, false) => format!("caves grown, {tune}"),
    };
    let part = |of: &[f64], open: bool| -> Vec<f64> {
        of.iter()
            .zip(&sight_in)
            .filter(|(_, o)| **o == open)
            .map(|(v, _)| *v)
            .collect()
    };
    let seen = format!(
        "{:.0},000, {:.0},000 ({:.0},000, {:.0},000) | {:.0},000, {:.0},000 ({:.0},000, {:.0},000)",
        mean(&view),
        most(&view),
        mean(&part(&view, true)),
        mean(&part(&view, false)),
        mean(&sight),
        most(&sight),
        mean(&part(&sight, true)),
        mean(&part(&sight, false)),
    );
    println!(
        "| {} | {:.1} / {:.1} / {:.1} / {:.1} % | **{:.1} %** | {:.0}, {:.0}, {:.0} | {:.0}, {:.0}, {:.0} | {:.1} / {:.1} / {:.1} / {:.1} / {:.1} / **{:.2}** % | {:.0},000, {:.0},000 ({:.0},000, {:.0},000) | {seen} |",
        name,
        pct(share[0]),
        pct(share[1]),
        pct(share[2]),
        pct(share[3]),
        pct(share[1] + share[2] + share[3]),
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
        mean(&all),
        most(&all),
        mean(&bare),
        most(&bare),
    );
}
