//! What a place costs one thread, step by step (round `mine-5`): the lines, the rock, the faces
//! and what stands there, looking round. The table `ahead_reckon` counts by is made of it.
//!
//! ```text
//! cargo run --release -p minecart_gen --example ahead_cost -- [--places 96] [--shown 36]
//!     [--threads 4] [--shafts 1]
//! ```
//!
//! A row a place, seconds the processor worked with so many side by side; `-` where it was not shown.

mod shown;

use std::sync::atomic::{AtomicUsize, Ordering};

use minecart_gen::camera::alone;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{Id, Kind, Places, Settings};

fn num(name: &str, or: usize) -> usize {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1).and_then(|v| v.parse().ok()).unwrap_or(or)
}

fn main() {
    let (n, shown, job) = (num("places", 96), num("shown", 36), AtomicUsize::new(0));
    let one = || loop {
        let i = job.fetch_add(1, Ordering::Relaxed);
        if i >= n {
            return;
        }
        // Every kind, near the top and deep down, of many mines.
        let k = i as i64;
        let (seed, id): (u64, Id) = (1 + i as u64, (k % 5, k / 5 % 4, 1 + k * 5 % 12));
        let (places, t) = (Places::new(seed), shown::worked().0);
        if num("shafts", 0) > 0 && places.kind(id) != Kind::Shaft {
            continue;
        }
        let dug = places.dig(id, &Settings::default());
        let (lines, t) = (shown::worked().0 - t, shown::worked().0);
        let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
        let dig = shown::worked().0 - t;
        let more = (i < shown).then(|| shown::show(&dug, &rock));
        let more = more.map_or("- -".into(), |(a, b)| format!("{a:.1} {b:.1}"));
        println!("{seed} {:?} {:?} {lines:.1} {dig:.1} {more}", id, dug.kind);
    };
    std::thread::scope(|s| {
        for _ in 0..num("threads", 4) {
            s.spawn(|| alone(one));
        }
    });
}
