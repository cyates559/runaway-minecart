//! The passages of a place's lines through the rock (round `mine-passages`), line by line:
//! where each is, round or flat, how many sets stand in it, and what holds no track.
//!
//! ```text
//! cargo run -p minecart_gen --example passages -- "3:0,1,1;8:2,2,1"
//! ```

use minecart_gen::choose::By;
use minecart_gen::mine::dress::Dress;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{Id, Places, Settings};

fn main() {
    let list = (std::env::args().nth(1)).unwrap_or("3:0,1,1;8:2,2,1;8:0,3,1".into());
    for word in list.split(';') {
        let (seed, id) = word.split_once(':').expect("seed:i,j,k");
        let v: Vec<i64> = id
            .split(',')
            .map(|v| v.parse().expect("a number"))
            .collect();
        let (seed, id): (u64, Id) = (seed.parse().expect("a seed"), (v[0], v[1], v[2]));
        let places = Places::new(seed);
        let dug = places.dig(id, &Settings::default());
        let t = std::time::Instant::now();
        let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
        let took = t.elapsed().as_secs_f64();
        let (mut flat, mut round, mut track) = ((0, 0.0), (0, 0.0), 0.0);
        println!("== {seed}:{id:?} {:?}, rock in {took:.1} s", dug.kind);
        for (n, w) in rock.ways.iter().enumerate() {
            let dress = Dress::of(&rock, n, (0.0, w.len()));
            track += w.len();
            let mut words = Vec::new();
            for p in &rock.passages[n] {
                let sum = if p.flat { &mut flat } else { &mut round };
                *sum = (sum.0 + 1, sum.1 + p.b - p.a);
                let here = |s: f64| s >= p.a && s <= p.b;
                let sets = dress.beams.iter().filter(|b| b.1.key.2 == 42 && here(b.0));
                words.push(format!(
                    "{:.0}-{:.0} {}{}",
                    p.a,
                    p.b,
                    match (p.flat, sets.count()) {
                        (true, 0) => "FLAT AND BARE".to_string(),
                        (true, n) => format!("{n} sets"),
                        _ => "round".to_string(),
                    },
                    if p.thin { ", thin" } else { "" }
                ));
            }
            let none = rock.held[n].iter().filter(|h| h.by == By::Nothing);
            words.extend(none.map(|h| format!("NOTHING HOLDS {:.0}-{:.0}", h.s0, h.s1)));
            words.extend(
                (rock.why_round(n).iter()).map(|(why, m)| format!("[no timber: {why} {m:.0} m]")),
            );
            println!("line {n}, {:.0} m: {}", w.len(), words.join("; "));
        }
        println!(
            "{track:.0} m of track: {} flat, {:.0} m; {} round, {:.0} m",
            flat.0, flat.1, round.0, round.1
        );
    }
}
