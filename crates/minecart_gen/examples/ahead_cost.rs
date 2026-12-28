//! What a place costs one thread, step by step (round `mine-5`): the lines, the rock, the faces
//! and what stands there, looking round. The table `ahead_reckon` counts by is made of it.
//!
//! ```text
//! cargo run --release -p minecart_gen --example ahead_cost -- [--places 96] [--shown 36]
//!     [--threads 4] [--shafts 1] [--from 0] | [--team <place>]
//! ```
//!
//! A row a place, seconds the processor worked with so many side by side; `-` where it was not shown.

mod shown;

use std::sync::atomic::{AtomicUsize, Ordering};

use minecart_gen::hands::{alone, Crew};
use minecart_gen::mine::ahead::{Digger, Done, Task, Want};
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{Id, Kind, Places, Settings};

fn num(name: &str, or: usize) -> usize {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1).and_then(|v| v.parse().ok()).unwrap_or(or)
}

fn main() {
    let (n, shown, job) = (
        num("places", 96),
        num("shown", 36),
        AtomicUsize::new(num("from", 0)),
    );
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
    // One place by all threads together (`hands::Crew`): by the clock.
    if let i @ 1.. = num("team", 0) {
        let k = i as i64 - 1;
        let (seed, id): (u64, Id) = (i as u64, (k % 5, k / 5 % 4, 1 + k * 5 % 12));
        let threads = num("threads", 4);
        let crew = Crew::new(threads, || {});
        let digger = Digger::new(seed, Settings::default(), Digging::default(), crew);
        digger.also(std::sync::Arc::new(|dug, rock| {
            shown::show(dug, rock);
            None
        }));
        let want = [Want { id, off: 0.0 }];
        digger.ask([Task::Lines(id)], &want);
        digger.wait();
        let Some(Done::Lines(dug)) = digger.take().pop() else {
            panic!("no lines");
        };
        let (t, was) = (std::time::Instant::now(), shown::worked().1);
        digger.ask([Task::Rock(dug.clone())], &want);
        digger.wait();
        let (all, work) = (t.elapsed().as_secs_f64(), shown::worked().1 - was);
        // Of T = own + (work - own) / threads.
        let n = threads as f64;
        let own = (all * n - work) / (n - 1.0).max(1.0);
        println!(
            "mine {seed}, {id:?} {:?}: {threads} threads {all:.1} s, worked {work:.1} s, one thread's own {:.0} %",
            dug.kind,
            100.0 * own / work
        );
        return;
    }
    std::thread::scope(|s| {
        for _ in 0..num("threads", 4) {
            s.spawn(|| alone(one));
        }
    });
}
