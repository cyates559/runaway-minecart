//! What the wait before a ride is made of (round `purge`): the places within 600 m of the
//! beginning of a mine, dug as the game digs them, how long each took and on how many threads.
//!
//! ```text
//! cargo run --release -p minecart_gen --example first_wait -- [--threads 10] <seed> <seed> ..
//! ```
//!
//! `mark` is a number for everything drawn of those places: the same mark, the same mine.

#[path = "shown/worked.rs"]
mod worked;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use minecart_gen::hands::Crew;
use minecart_gen::mine::ahead::Job;
use minecart_gen::mine::endless::Endless;
use minecart_gen::mine::rock::Digging;
use minecart_gen::rng::mix64;
use minecart_gen::track::Track;

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut threads = 10;
    if let Some(k) = args.iter().position(|a| a == "--threads") {
        threads = args[k + 1].parse().expect("a number");
        args.drain(k..k + 2);
    }
    for seed in args.iter().map(|a| a.parse::<u64>().expect("a seed")) {
        let marks = Arc::new(Mutex::new(BTreeMap::new()));
        let also = {
            let marks = marks.clone();
            move |dug: &minecart_gen::mine::Dug, rock: &Arc<minecart_gen::mine::rock::Rock>| {
                let mut mark = 0u64;
                let (dress, drawn) = minecart_gen::mine::ahead::faces(rock);
                for m in drawn.iter().map(|d| &d.mesh) {
                    let all = [&m.positions, &m.normals, &m.colors];
                    for x in all.into_iter().flatten().flatten() {
                        mark = mix64(mark ^ x.to_bits() as u64);
                    }
                }
                mark = mix64(mark ^ dress.iter().map(|d| d.lamps.len() as u64).sum::<u64>());
                marks.lock().unwrap().insert(dug.id, mark);
                None
            }
        };
        let (t, work) = (Instant::now(), worked::worked().1);
        let crew = Crew::new(threads, || {});
        let mut mine = Endless::new(seed, Some(Digging::default()), crew, Some(Arc::new(also)));
        let track = Track::new();
        while !mine.ready(|_| true) {
            for job in mine.dig(&track, 0.0).0 {
                println!("    {:5.1} s  {job:?}", t.elapsed().as_secs_f64());
            }
            for w in mine.ahead().digger().went() {
                if let Job::Rock(_) = w.job {
                    println!(
                        "           {:?} took {:.1} s, {:.1} threads at it",
                        w.job,
                        w.took,
                        w.hands / w.took.max(0.01)
                    );
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let near = mine.near(&track, 0.0, 600.0);
        let marks = marks.lock().unwrap();
        let mark = near.iter().fold(0, |m, w| mix64(m ^ marks[&w.id]));
        println!(
            "mine {seed}: ready after {:.1} s, {:.1} s of work, {} places, mark {mark:016x}",
            t.elapsed().as_secs_f64(),
            worked::worked().1 - work,
            near.len()
        );
    }
}
