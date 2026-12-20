//! A measurement for W2's second grill (impl-w2-b, 2026-12-20): what a track meets if it is
//! laid blind, a straight line falling at the game's average grade, through the hollows.
//!
//! cargo run --release -p minecart_gen --example blind -- --seeds 4 --lines 200
//!
//! Prints the share of the line's length in air by kind, how often it enters a hollow, how
//! long each stay in air and each run of rock between is, and the same for a line that is
//! allowed to pass within `--near` metres of air (a window onto a hollow, not a crossing).

use glam::DVec3;
use minecart_gen::hollows::{HollowParams, Hollows, Kind};
use minecart_gen::rng::Rng;

fn pct(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[((sorted.len() - 1) as f64 * q).round() as usize]
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |name: &str, d: f64| -> f64 {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .and_then(|v| v.parse().ok())
            .unwrap_or(d)
    };
    let seeds = get("--seeds", 4.0) as u64;
    let lines = get("--lines", 200.0) as usize;
    let len = get("--len", 2000.0);
    let grade = get("--grade", 7.5f64).to_radians();
    let near = get("--near", 15.0);
    let set = args
        .iter()
        .position(|a| a == "--set")
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
        .unwrap_or("some");
    let params = HollowParams::named(set).expect("few, some or many");

    let mut total = 0.0;
    let mut in_kind = [0.0f64; 4];
    let mut near_len = 0.0;
    let mut stays: Vec<f64> = Vec::new();
    let mut stays_kind: [Vec<f64>; 4] = Default::default();
    let mut rocks: Vec<f64> = Vec::new();
    for seed in 1..=seeds {
        let hollows = Hollows::new(seed, params);
        let mut rng = Rng::new(seed, 77, 1);
        for _ in 0..lines {
            let start = DVec3::new(
                rng.range(-4000.0, 4000.0),
                rng.range(-1500.0, -200.0),
                rng.range(-4000.0, 4000.0),
            );
            let yaw = rng.range(0.0, std::f64::consts::TAU);
            let dir = DVec3::new(
                yaw.cos() * grade.cos(),
                -grade.sin(),
                yaw.sin() * grade.cos(),
            );
            let end = start + dir * len;
            let region = hollows.region(start.min(end), start.max(end));
            let mut run = 0.0;
            let mut was: Option<Kind> = None;
            let mut first = true;
            let mut s = 0.0;
            while s < len {
                let p = start + dir * s;
                let (d, k) = region.sd(p);
                let now = (d < 0.0).then_some(k);
                total += 1.0;
                if let Some(k) = now {
                    in_kind[Kind::ALL.iter().position(|x| *x == k).unwrap()] += 1.0;
                }
                if d < near {
                    near_len += 1.0;
                }
                if now.is_some() != was.is_some() && s > 0.0 {
                    // The run that began at the line's start is cut short: leave it out.
                    if !first {
                        match was {
                            Some(k) => {
                                stays.push(run);
                                stays_kind[Kind::ALL.iter().position(|x| *x == k).unwrap()]
                                    .push(run);
                            }
                            None => rocks.push(run),
                        }
                    }
                    first = false;
                    run = 0.0;
                }
                was = now;
                run += 1.0;
                s += 1.0;
            }
        }
    }
    stays.sort_by(f64::total_cmp);
    rocks.sort_by(f64::total_cmp);
    let km = total / 1000.0;
    println!(
        "{} seeds, {} lines a seed, each {:.0} m falling {:.1} degrees, the hollows at '{}' by region",
        seeds,
        lines,
        len,
        grade.to_degrees(),
        set
    );
    println!(
        "in air: {:.1} % of the length (cave {:.1}, cavern {:.1}, chasm {:.1}, sited {:.1})",
        100.0 * in_kind.iter().sum::<f64>() / total,
        100.0 * in_kind[0] / total,
        100.0 * in_kind[1] / total,
        100.0 * in_kind[2] / total,
        100.0 * in_kind[3] / total
    );
    println!(
        "within {:.0} m of air (rough distance): {:.1} % of the length",
        near,
        100.0 * near_len / total
    );
    println!(
        "enters a hollow {:.1} times a km; a stay in air: median {:.0} m, 1 in 4 over {:.0} m, 1 in 10 over {:.0} m, longest {:.0} m",
        stays.len() as f64 / km,
        pct(&stays, 0.5),
        pct(&stays, 0.75),
        pct(&stays, 0.9),
        pct(&stays, 1.0)
    );
    for (i, k) in Kind::ALL.iter().enumerate() {
        let v = &mut stays_kind[i];
        v.sort_by(f64::total_cmp);
        println!(
            "  {:<7} {:.2} a km, median {:.0} m, 1 in 10 over {:.0} m",
            k.name(),
            v.len() as f64 / km,
            pct(v, 0.5),
            pct(v, 0.9)
        );
    }
    println!(
        "rock between two hollows: median {:.0} m, 1 in 4 over {:.0} m, 1 in 10 over {:.0} m",
        pct(&rocks, 0.5),
        pct(&rocks, 0.75),
        pct(&rocks, 0.9)
    );
}
