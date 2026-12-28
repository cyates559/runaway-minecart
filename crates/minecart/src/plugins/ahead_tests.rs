//! What a place of the endless mine costs with all that the game draws of it, and whether it is
//! there in time then (round `mine-5`, step 1). By hand, in a quiet hour:
//!
//! ```text
//! RIDE_SEED=1 RIDE_THREADS=10 RIDE_WALL=1 cargo test -p minecart a_ride_by_the_clock -- --ignored --nocapture
//! PLACES=24 cargo test -p minecart what_a_place_costs -- --ignored --nocapture
//! ```

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use minecart_gen::hands::alone;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{Id, Places, Settings};

use super::endless::Piece;

#[path = "../../../minecart_gen/examples/ahead_ride.rs"]
mod ahead_ride;
use ahead_ride::shown::worked;

#[test]
#[ignore = "a measurement of ten minutes"]
fn a_ride_by_the_clock() {
    let also = Arc::new(|dug: &_, rock: &Arc<Rock>| {
        std::hint::black_box(Piece::of(dug, rock));
        None
    });
    ahead_ride::ride(Some(also), super::digging::stand_back);
}

/// Seconds the processor worked, one thread a place, eleven side by side: the places of
/// `ahead_cost`.
#[test]
#[ignore = "a measurement of some minutes"]
fn what_a_place_costs() {
    let n = std::env::var("PLACES").map_or(24, |v| v.parse().unwrap());
    let next = AtomicUsize::new(0);
    println!("rock, and all that is made of it");
    let one = || loop {
        let i = next.fetch_add(1, Ordering::Relaxed);
        if i >= n {
            return;
        }
        let k = i as i64;
        let (seed, id): (u64, Id) = (1 + i as u64, (k % 5, k / 5 % 4, 1 + k * 5 % 12));
        let places = Places::new(seed);
        let dug = places.dig(id, &Settings::default());
        let t = worked::worked().0;
        let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
        let dig = worked::worked().0 - t;
        let t = worked::worked().0;
        Piece::of(&dug, &Arc::new(rock));
        let all = worked::worked().0 - t;
        println!("{seed} {id:?} {:?} {dig:.1} {all:.1}", dug.kind);
    };
    std::thread::scope(|s| {
        for _ in 0..11 {
            s.spawn(|| alone(one));
        }
    });
}

/// How long a crew is at some places, one after the other, the clock on the wall:
/// `AT=1:0,2,5;1:1,1,5`, `HANDS=10`.
#[test]
#[ignore = "a measurement"]
fn how_long_a_crew_is_at_a_place() {
    use minecart_gen::hands::Crew;
    use minecart_gen::mine::ahead::{Digger, Done, Task, Want};
    let hands = std::env::var("HANDS").map_or(10, |v| v.parse().unwrap());
    for at in std::env::var("AT").expect("AT").split(';') {
        let (seed, id) = at.split_once(':').unwrap();
        let id: Vec<i64> = id.split(',').map(|v| v.parse().unwrap()).collect();
        let (seed, id): (u64, Id) = (seed.parse().unwrap(), (id[0], id[1], id[2]));
        let crew = Crew::new(hands, || {});
        let digger = Digger::new(seed, Settings::default(), Digging::default(), crew);
        let made = Arc::new(std::sync::Mutex::new((0.0, 0.0)));
        let begun = std::time::Instant::now();
        let times = made.clone();
        digger.also(Arc::new(move |dug, rock| {
            let dig = begun.elapsed().as_secs_f64();
            Piece::of(dug, rock);
            *times.lock().unwrap() = (dig, begun.elapsed().as_secs_f64());
            None
        }));
        let dug = Arc::new(Places::new(seed).dig(id, &Settings::default()));
        let lines = begun.elapsed().as_secs_f64();
        let work = worked::worked().0;
        digger.ask([Task::Rock(dug.clone())], &[Want { id, off: 0.0 }]);
        loop {
            digger.wait();
            if digger.take().iter().any(|d| matches!(d, Done::Rock(..))) {
                break;
            }
        }
        let (dig, all) = *made.lock().unwrap();
        println!(
            "{seed} {id:?} {:?}: lines {lines:.1} s on one, rock {:.1}, what is shown {:.1}, {} m of line; {:.1} s of this thread",
            dug.kind,
            dig - lines,
            all - dig,
            dug.lines.iter().map(|l| l.len).sum::<f64>() as u32,
            worked::worked().0 - work,
        );
    }
}

/// What some places hold in memory, part by part, megabytes: `AT=1:0,2,5;1:1,1,5`.
#[test]
#[ignore = "a measurement"]
fn what_a_place_weighs() {
    let mut sums = std::collections::BTreeMap::new();
    let at = std::env::var("AT").expect("AT");
    for at in at.split(';') {
        let (seed, id) = at.split_once(':').unwrap();
        let id: Vec<i64> = id.split(',').map(|v| v.parse().unwrap()).collect();
        let (seed, id): (u64, Id) = (seed.parse().unwrap(), (id[0], id[1], id[2]));
        let places = Places::new(seed);
        let dug = places.dig(id, &Settings::default());
        let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
        let rock = Arc::new(rock);
        let all = Piece::of(&dug, &rock).weighs();
        let mb = |b: usize| b as f64 / 1e6;
        let sum = mb(all.iter().map(|p| p.1).sum());
        let parts: Vec<String> = (all.iter())
            .map(|(n, b)| format!("{n} {:.1}", mb(*b)))
            .collect();
        println!("{id:?} {:?}: {sum:.0} MB: {}", dug.kind, parts.join(", "));
        for (n, b) in all {
            *sums.entry(n).or_insert(0.0) += mb(b);
        }
    }
    println!("all: {sums:.0?}");
}
