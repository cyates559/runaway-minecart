//! A slice through a place's rock, square to a line or level, as letters: what stands there, and
//! whether it is the hollows' own rock or was put there for a passage or a track's bed
//! (`notes/rounds/rock-mixed.md`).
//! `cargo run --release -p minecart_gen --example rock_slice -- shaft 0:574 0:582 0:582:3.5`
//! A slice is `line:s` (square to the line) or `line:s:y` (level, `y` metres over the rails).
//! `#` rock of the hollows, `+` rock that was put there, `.` open hollow, `,` rock taken away.

use glam::DVec3;
use minecart_gen::density::level_basis;
use minecart_gen::mine::joined::{Joined, Lines};
use minecart_gen::mine::rock::Digging;
use minecart_gen::mine::{Settings, NAMED};
use minecart_gen::supports::Rock as Around;

const STEP: f64 = 0.4;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let name = args.first().map_or("shaft", |v| v.as_str());
    let named = NAMED.iter().find(|n| n.name == name).expect("a place");
    let lines = Lines::lay(named.seed, &[named.id], &Settings::default()).expect("a place");
    let (lines, ride) = lines.ride(named.over).expect("a ride");
    let joined = Joined::dig(named.seed, &lines, &Digging::default());
    let rock = &joined.parts[0];
    let lap = ride.lap();
    println!("a lap is {:.0} m; its lines begin at", lap.len);
    lap.marks.iter().for_each(|m| println!("  {:.0} m", m.s0));
    for (n, w) in rock.ways.iter().enumerate() {
        println!("line {n}, {:.0} m: {:?}", w.len(), rock.passages.get(n));
        for h in &rock.held[n] {
            println!("  held {n}: {:.1} to {:.1} m by {:?}", h.s0, h.s1, h.by);
        }
    }
    for slice in &args[1..] {
        let v: Vec<f64> = slice.split(':').filter_map(|v| v.parse().ok()).collect();
        let (line, s) = (v[0] as usize, v[1]);
        let f = rock.ways[line].at(s);
        let (right, up) = level_basis(f.tangent);
        let ahead = up.cross(right).normalize();
        let ahead = if ahead.dot(f.tangent) < 0.0 {
            -ahead
        } else {
            ahead
        };
        println!("== {name} line {line} at {s} m, {:.1?}, {slice}", f.pos);
        let (lo, hi) = if v.len() > 2 {
            (-12.0, 12.0)
        } else {
            (-4.0, 16.0)
        };
        let rows = ((hi - lo) / STEP) as i32;
        for r in (0..=rows).rev() {
            let b = lo + STEP * r as f64;
            let row: String = (-40..=40)
                .map(|c| {
                    let a = STEP * c as f64;
                    let p: DVec3 = match v.get(2) {
                        Some(y) => f.pos + right * a + up * *y + ahead * b,
                        None => f.pos + right * a + up * b,
                    };
                    match (rock.solid(p), rock.hollow(p) > 0.0) {
                        (true, true) => '#',
                        (true, false) => '+',
                        (false, true) => ',',
                        _ => '.',
                    }
                })
                .collect();
            println!("{b:6.1} {row}");
        }
    }
}
