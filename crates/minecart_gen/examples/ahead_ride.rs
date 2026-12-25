//! A ride by the real clock through places really dug ahead of it, lines and rock, at the game's
//! settings (round `mine-5`): what `ahead_reckon` reckons, done.
//!
//! ```text
//! cargo run --release -p minecart_gen --example ahead_ride -- --seed 1 --minutes 10 --threads 2
//!     [--lean 0.5] [--rock 1200] [--lines 1800] [--before 600]
//! ```
//!
//! A row a place come to: seconds into the ride, how long its rock had been there, places held,
//! the program's memory. A place that is not there when the cart is at its door: the cart waits,
//! and the row says how long.

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use minecart_gen::mine::ahead::{wants, Ahead, Job, Reach};
use minecart_gen::mine::drive::{Come, Drive};
use minecart_gen::mine::rock::Digging;
use minecart_gen::mine::{Id, Settings};
use minecart_gen::rng::Rng;
use minecart_gen::track::Route;

fn num(name: &str, or: f64) -> f64 {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1).and_then(|v| v.parse().ok()).unwrap_or(or)
}

/// The program's memory, MB (Linux; 0 elsewhere).
fn memory() -> f64 {
    let pages = std::fs::read_to_string("/proc/self/statm").unwrap_or_default();
    let pages = pages.split(' ').nth(1).and_then(|v| v.parse::<f64>().ok());
    pages.unwrap_or(0.0) * 4096.0 / 1e6
}

fn main() {
    let seed = num("seed", 1.0) as u64;
    let (minutes, lean) = (num("minutes", 10.0), num("lean", 0.5));
    let reach = Reach {
        lines: num("lines", 1800.0),
        rock: num("rock", 1200.0),
    };
    let before = num("before", 600.0);
    let first: Id = (seed as i64 % 5, seed as i64 / 5 % 5, 1);
    let clock = Instant::now();
    let mut ahead = Ahead::new(
        seed,
        Settings::default(),
        Some(Digging::default()),
        reach,
        num("threads", 2.0) as usize,
    );
    ahead.begin(first);
    while ahead.place(first).is_none() {
        ahead.digger().wait();
        ahead.take();
    }
    let mut r = Rng::new(seed, 0, 51);
    let starts = ahead.net().starts();
    let from = starts[r.below(starts.len() as u64) as usize];
    // Before the ride: everything near.
    let mut since: BTreeMap<Id, Instant> = BTreeMap::new();
    let there = |new: &[Job], since: &mut BTreeMap<Id, Instant>| {
        for job in new {
            if let Job::Rock(id) = job {
                since.insert(*id, Instant::now());
            }
        }
    };
    loop {
        there(&ahead.before(from, 0.0), &mut since);
        let near = wants(ahead.net(), from, 0.0, before);
        if near.iter().all(|w| since.contains_key(&w.id)) {
            break;
        }
        ahead.digger().wait();
    }
    println!(
        "mine {seed}: {:.0} s of digging before the ride",
        clock.elapsed().as_secs_f64()
    );
    let mut d = Drive::new(ahead.net(), from, 0.0, 18.0).expect("a line to begin with");
    let start = Instant::now();
    // Seconds of riding, by the driver's own speed, and seconds waited for a place.
    let (mut ridden, mut waited, mut seen) = (0.0, 0.0, 0);
    let mut been = BTreeSet::from([first]);
    let mut spare: Vec<f64> = Vec::new();
    while ridden < 60.0 * minutes {
        let (rail, _) = d.ways.place(&d.track, d.s).unwrap_or((from, 0.0));
        let (new, gone) = ahead.ride(&d.ways, &d.track, d.s);
        there(&new, &mut since);
        since.retain(|id, _| !gone.contains(id));
        if been.insert(rail.0) || !since.contains_key(&rail.0) {
            let late = Instant::now();
            while !since.contains_key(&rail.0) {
                std::thread::sleep(Duration::from_millis(20));
                there(&ahead.ride(&d.ways, &d.track, d.s).0, &mut since);
            }
            let late = late.elapsed().as_secs_f64();
            waited += late;
            let had = since[&rail.0].elapsed().as_secs_f64();
            spare.push(if late > 0.02 { -late } else { had });
            println!(
                "{ridden:5.0} s {:?} {:?}: there for {had:.0} s{}; {} places, {} with rock, {:.0} MB",
                rail.0,
                ahead.place(rail.0).unwrap().dug.kind,
                if late > 0.02 { format!(", WAITED {late:.1} s") } else { String::new() },
                ahead.places().count(),
                ahead.places().filter(|p| p.1.rock.is_some()).count(),
                memory()
            );
        }
        match d.step(ahead.net()) {
            None => {}
            Some(Come::Switch(sw, ..)) => {
                let mut ways: Vec<Route> = sw.routes().map(|w| w.0).collect();
                ways.retain(|&w| {
                    let seg = d.track.segment_by_id(sw.branch(w).unwrap()).unwrap();
                    let (to, s) = d.ways.place_on(seg, seg.s_start()).unwrap();
                    ahead.net().leads_out(to, s)
                });
                let straight = ways.contains(&Route::Straight) && r.unit() >= lean;
                let aside: Vec<Route> = (ways.iter().copied())
                    .filter(|w| *w != Route::Straight)
                    .collect();
                let way = if straight || aside.is_empty() {
                    Route::Straight
                } else {
                    aside[r.below(aside.len() as u64) as usize]
                };
                assert!(d.take(&sw, way));
            }
            Some(come) => {
                println!("the track ends: {come:?} after {:.0} m", d.s);
                break;
            }
        }
        ridden += d.passed[seen..].iter().map(|p| p.time).sum::<f64>();
        seen = d.passed.len();
        let now = start.elapsed().as_secs_f64() - waited;
        if ridden > now {
            std::thread::sleep(Duration::from_secs_f64(ridden - now));
        }
    }
    spare.sort_by(f64::total_cmp);
    println!(
        "mine {seed}: {:.1} km, {} places, the least spare {:.0} s, the middle {:.0} s, waited {waited:.0} s; {:?}; wrong: {:?}",
        d.s / 1000.0,
        spare.len(),
        spare.first().unwrap_or(&f64::NAN),
        spare.get(spare.len() / 2).unwrap_or(&f64::NAN),
        d.joints,
        ahead.wrong
    );
}
