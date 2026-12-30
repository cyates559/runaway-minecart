//! How often a way into a place has no track behind it (round `track-rules`): a cart that came
//! through that door would ride into rock.
//!
//! ```text
//! cargo run --release -p minecart_gen --example stuck -- --from 1 --n 300 --secs 50
//! ```

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use minecart_gen::mine::{Id, Places, Settings};

fn num(name: &str, or: u64) -> u64 {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1).and_then(|v| v.parse().ok()).unwrap_or(or)
}

fn main() {
    const AT: [Id; 6] = [
        (0, 0, 1),
        (0, 1, 2),
        (1, 0, 4),
        (0, -1, 8),
        (-1, 1, 14),
        (2, 0, 22),
    ];
    let (from, n, secs) = (num("from", 1), num("n", 300) as usize, num("secs", 50));
    let began = Instant::now();
    let (next, all) = (
        AtomicUsize::new(0),
        Mutex::new((0usize, 0usize, [0usize; 3])),
    );
    std::thread::scope(|sc| {
        for _ in 0..num("threads", 8) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n * AT.len() || began.elapsed().as_secs() >= secs {
                    return;
                }
                let (seed, id) = (from + (i / AT.len()) as u64, AT[i % AT.len()]);
                let dug = Places::new(seed).dig(id, &Settings::default());
                let ins = (0..dug.doors.len()).filter(|&d| dug.is_in(d)).count();
                let stuck = dug.unserved.iter().filter(|&&d| dug.is_in(d)).count();
                let mut all = all.lock().unwrap();
                all.0 += 1;
                all.1 += ins;
                all.2[0] += usize::from(stuck > 0);
                all.2[1] += stuck;
                all.2[2] += dug.unserved.len() - stuck;
                if stuck > 0 || dug.rounds > 48 {
                    println!(
                        "mine {seed} {id:?} {:?}: {stuck} of {ins} ways in without a line, {} rounds",
                        dug.kind, dug.rounds
                    );
                    for l in &dug.lines {
                        println!("    {:?} to {:?}, {:.0} m", l.from, l.to, l.len);
                    }
                }
            });
        }
    });
    let (places, ins, [with, stuck, outs]) = *all.lock().unwrap();
    println!("== {places} places, {ins} ways in: {stuck} without a line, in {with} places; {outs} ways out without one");
}
