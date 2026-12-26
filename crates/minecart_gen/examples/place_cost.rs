//! What working out a place costs, and a mark over every digit of its lines, to see that a
//! quicker way to them finds the same ones (`notes/rounds/mine-chores.md`, second job).
//!
//! `cargo run --release -p minecart_gen --example place_cost -- [--places 100] [--part 0/1]
//!  [--rock]`
//!
//! A row a place: seed, place, kind, milliseconds, lines, rounds, marks. The milliseconds are
//! those the processor worked for it on Linux (other programs do not count), those of the
//! clock elsewhere. `--part 1/4` does every fourth place from the second on, so four of these
//! side by side do them all. `--rock` digs the place too: what all threads worked for it (of one
//! alone under `taskset -c 0`), and a mark over the rock.

use std::fmt::Write as _;
use std::time::Instant;

use glam::DVec3;
use minecart_gen::mesh::Field;
use minecart_gen::mine::rock::{Digging, Look, Rock, CELL};
use minecart_gen::mine::{Id, Places, Settings};

/// Milliseconds this thread has worked.
fn worked(since: Instant) -> f64 {
    std::fs::read_to_string("/proc/thread-self/schedstat")
        .ok()
        .and_then(|s| s.split(' ').next()?.parse::<f64>().ok())
        .map_or_else(|| since.elapsed().as_secs_f64() * 1e3, |ns| ns / 1e6)
}

/// Milliseconds all threads of this program have worked, to the hundredth of a second.
fn all_worked(since: Instant) -> f64 {
    let ticks = std::fs::read_to_string("/proc/self/stat")
        .ok()
        .and_then(|s| {
            let after = s.rsplit(") ").next()?.to_owned();
            let of = |n: usize| after.split(' ').nth(n)?.parse::<f64>().ok();
            Some(of(11)? + of(12)?)
        });
    ticks.map_or_else(|| since.elapsed().as_secs_f64() * 1e3, |t| t * 10.0)
}

/// FNV-1a over a text; numbers are written with every digit they have.
fn mark(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// A mark over the rock: what was dug, what holds the lines, the passages, every corner of the
/// drawn grid, and how far the rock is about every line.
fn mark_of(rock: &Rock) -> u64 {
    let mut text = String::new();
    write!(text, "{:?}{:?}", rock.lumps.solid, rock.held).unwrap();
    write!(text, "{:?}", rock.passages).unwrap();
    let (lo, hi) = rock.lumps.bounds();
    let (lo, hi) = ((lo / CELL).floor(), (hi / CELL).ceil());
    let n = (hi - lo).as_usizevec3();
    for i in 0..n.x * n.y * n.z {
        let k = DVec3::new(
            (i % n.x) as f64,
            (i / (n.x * n.z)) as f64,
            (i / n.x % n.z) as f64,
        );
        let solid = Field::density(rock, (lo + k) * CELL) > 0.0;
        text.push(if solid { '#' } else { '.' });
    }
    for (line, w) in rock.ways.iter().enumerate() {
        for s in (0..w.len() as usize).step_by(2).map(|s| s as f64) {
            write!(
                text,
                "{:?}{:?}",
                rock.floor(line, s),
                rock.walls_at(line, s)
            )
            .unwrap();
            let f = w.at(s);
            for k in 0..15 {
                let (x, y) = (f64::from(k % 5) * 1.7 - 3.4, f64::from(k / 5) * 3.1 - 1.3);
                let there = rock.density(f.pos + f.right * x + f.up * y);
                write!(text, "{there:?}").unwrap();
            }
        }
    }
    mark(&text)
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
            let t = all_worked(start);
            let rock = Rock::new(&mine, &dug, &Digging::default(), Look::of(seed, id));
            write!(row, " {:.0}", all_worked(start) - t).unwrap();
            write!(row, " {:016x}", mark_of(&rock)).unwrap();
        }
        println!("{}", row.replace(", ", ","));
    }
}
