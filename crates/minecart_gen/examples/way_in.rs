//! Which mines have no way into their first place, and how much of its track lies higher than the
//! spot a ride begins at (round `track-rules`).
//!
//! ```text
//! cargo run -p minecart_gen --example way_in -- --from 1 --n 250
//! ```

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use minecart_gen::mine::start::{led_in, way_in, FIRST};
use minecart_gen::mine::{End, Places, Settings};

fn num(name: &str, or: u64) -> u64 {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1).and_then(|v| v.parse().ok()).unwrap_or(or)
}

fn main() {
    let (from, n) = (num("from", 1), num("n", 250));
    let (next, all) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|sc| {
        for _ in 0..num("threads", 8) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed) as u64;
                if i >= n {
                    return;
                }
                let dug = led_in(Places::new(from + i).dig(FIRST, &Settings::default()));
                let Some(way) = way_in(&dug) else {
                    println!("mine {}: no way in, after {} rounds", from + i, dug.rounds);
                    continue;
                };
                // Of the track that is higher: how much, how high, how near seen from above.
                let start = dug.lines[way].start.pos;
                let (mut long, mut high, mut near) = (0.0, 0.0f64, f64::INFINITY);
                let others = dug.lines.iter().filter(|l| !matches!(l.from, End::Lane(_)));
                for w in others.flat_map(|l| &l.way).filter(|w| w.at.y > start.y) {
                    long += 2.5;
                    high = high.max(w.at.y - start.y);
                    near = near.min((w.at.x - start.x).hypot(w.at.z - start.z));
                }
                all.lock().unwrap().push((long, high, near));
            });
        }
    });
    let all = all.into_inner().unwrap();
    let with = all.iter().filter(|a| a.0 > 0.0).count();
    let high = all.iter().map(|a| a.1).fold(0.0, f64::max);
    let near = all.iter().map(|a| a.2).fold(f64::INFINITY, f64::min);
    println!("== {} of {n} mines have a way in", all.len());
    println!("track higher than the start: {with} mines, {high:.0} m at most, {near:.0} m off at the nearest");
}
