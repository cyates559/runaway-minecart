//! What working out a place costs, and a mark over every digit of its lines, to see that a
//! quicker way to them finds the same ones (`notes/rounds/mine-chores.md`, second job).
//!
//! `cargo run --release -p minecart_gen --example place_cost -- [--places 100] [--part 0/1]
//!  [--rock]`
//!
//! A row a place: seed, place, kind, milliseconds, lines, rounds, marks. The milliseconds are
//! those the processor worked for it on Linux (other programs do not count), those of the
//! clock elsewhere. `--part 1/4` does every fourth place from the second on, so four of these
//! side by side do them all. `--rock` digs the place too: its time on the clock, for that takes
//! all processors.

use std::fmt::Write as _;
use std::time::Instant;

use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{Id, Places, Settings};

/// Milliseconds this thread has worked.
fn worked(since: Instant) -> f64 {
    std::fs::read_to_string("/proc/thread-self/schedstat")
        .ok()
        .and_then(|s| s.split(' ').next()?.parse::<f64>().ok())
        .map_or_else(|| since.elapsed().as_secs_f64() * 1e3, |ns| ns / 1e6)
}

/// FNV-1a over a text; numbers are written with every digit they have.
fn mark(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The places looked at: near the top and deep down, of a few mines.
fn places(n: usize) -> Vec<(u64, Id)> {
    let layers = [3, 1, 7, 2, 12, 5];
    (0..n)
        .map(|i| {
            let k = i as i64;
            let id = (k % 5, (k / 5) % 4, layers[i % layers.len()]);
            ([3, 5, 1, 8, 21][(i / 20) % 5], id)
        })
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| {
        let i = args.iter().position(|a| a == name)?;
        args.get(i + 1).cloned()
    };
    let n = arg("--places").map_or(100, |v| v.parse().expect("--places"));
    let part = arg("--part").unwrap_or("0/1".into());
    let (part, of) = part.split_once('/').expect("--part 0/4");
    let (part, of): (usize, usize) = (part.parse().unwrap(), of.parse().unwrap());
    let start = Instant::now();
    for (seed, id) in places(n).into_iter().skip(part).step_by(of) {
        let mine = Places::new(seed);
        // The doors, which places share, by themselves.
        mine.doors_of(id);
        let t = worked(start);
        let dug = mine.dig(id, &Settings::default());
        let ms = worked(start) - t;
        let mut text = String::new();
        write!(text, "{:?}{:?}{:?}", dug.lines, dug.lanes, dug.stops).unwrap();
        write!(text, "{:?}{:?}", dug.unserved, dug.heart).unwrap();
        let mut row = format!(
            "{seed} {id:?} {:?} {ms:.0} {} {} {:016x}",
            dug.kind,
            dug.lines.len(),
            dug.rounds,
            mark(&text)
        );
        if args.iter().any(|a| a == "--rock") {
            let t = Instant::now();
            let rock = Rock::new(&mine, &dug, &Digging::default(), Look::of(seed, id));
            write!(row, " {:.0}", t.elapsed().as_secs_f64() * 1e3).unwrap();
            let mut text = String::new();
            write!(text, "{:?}{:?}", rock.lumps.solid, rock.held).unwrap();
            write!(row, " {:016x}", mark(&text)).unwrap();
        }
        println!("{}", row.replace(", ", ","));
    }
}
