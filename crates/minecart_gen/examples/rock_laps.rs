//! Which lines of a place of the new mine make a good lap (round `mine-2`): every order of up to
//! three ways through it, a way over switches among them, as long as the drifts between them
//! find room; the eight that look big for most of the lap.
//!
//! ```text
//! cargo run --release -p minecart_gen --example rock_laps -- 3:0,3,3 8:0,3,1
//! ```
//!
//! What it finds can be ridden: `--place 0,3,1 --seed 8 --over 0,1`.

use minecart_gen::mine::rock::{Digging, Look, Rock, LOOKS_BIG};
use minecart_gen::mine::{Dug, End, Id, Part, Places, Ride, Settings};

/// How often a line is looked at, metres; the most lines a way goes over; the most ways through
/// a place of which every order of three is tried.
const LOOK: f64 = 6.0;
const OVER: usize = 4;
const THREE: usize = 14;
/// The least a drift between two lines keeps clear of the others, and the least of a lap.
const CLEAR: f64 = 7.0;
const LEAST: f64 = 700.0;

/// Every way from a door to a door.
fn ways(dug: &Dug) -> Vec<Vec<usize>> {
    let door = |e: End| matches!(e, End::Door(_));
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut todo: Vec<Vec<usize>> = (0..dug.lines.len())
        .filter(|&n| door(dug.lines[n].from))
        .map(|n| vec![n])
        .collect();
    while let Some(way) = todo.pop() {
        if way.len() < OVER {
            for n in (0..dug.lines.len()).filter(|n| !way.contains(n)) {
                let longer: Vec<usize> = way.iter().copied().chain([n]).collect();
                if dug.route(&longer).is_some() {
                    todo.push(longer);
                }
            }
        }
        if door(dug.lines[way[way.len() - 1]].to) {
            out.push(way);
        }
    }
    out.sort();
    out
}

fn look(seed: u64, id: Id) -> String {
    let places = Places::new(seed);
    let dug = places.dig(id, &Settings::default());
    let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
    let big: Vec<Vec<bool>> = (0..rock.ways.len())
        .map(|n| {
            (0..=(rock.ways[n].len() / LOOK) as usize)
                .map(|i| rock.far_off(n, LOOK * i as f64) >= LOOKS_BIG)
                .collect()
        })
        .collect();
    // Metres of a way, and those that look big.
    let share = |way: &[Part]| -> (f64, f64) {
        let mut out = (0.0, 0.0);
        for &(n, a, b) in way {
            for (i, big) in big[n].iter().enumerate() {
                let s = LOOK * i as f64;
                if s >= a && s < b {
                    out.0 += LOOK;
                    out.1 += if *big { LOOK } else { 0.0 };
                }
            }
        }
        out
    };
    let ways: Vec<(String, Vec<Part>)> = (ways(&dug).iter())
        .map(|w| {
            let name: Vec<String> = w.iter().map(|n| n.to_string()).collect();
            (name.join("-"), dug.route(w).expect("a way"))
        })
        .collect();
    let mut laps: Vec<Vec<usize>> = Vec::new();
    for a in 0..ways.len() {
        laps.push(vec![a]);
        for b in (0..ways.len()).filter(|&b| b > a) {
            laps.push(vec![a, b]);
            let three = (a + 1..ways.len()).filter(|&c| c != b && ways.len() <= THREE);
            laps.extend(three.map(|c| vec![a, b, c]));
        }
    }
    let mut found: Vec<(f64, String)> = Vec::new();
    for lap in laps {
        let routes: Vec<Vec<Part>> = lap.iter().map(|&i| ways[i].1.clone()).collect();
        let Some(ride) = Ride::new(dug.clone(), &routes) else {
            continue;
        };
        let (len, big) = (routes.iter().map(|r| share(r)))
            .fold((0.0, 0.0), |s, r: (f64, f64)| (s.0 + r.0, s.1 + r.1));
        if ride.apart < CLEAR || len < LEAST {
            continue;
        }
        let all = ride.lap().len;
        let name: Vec<&str> = lap.iter().map(|&i| ways[i].0.as_str()).collect();
        let text = format!(
            "    --over {:<16} {all:.0} m, {:.0} % looks big, drifts {:.0} m clear\n",
            name.join(","),
            100.0 * big / all,
            ride.apart
        );
        found.push((big / all, text));
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    let kind = Look::ALL.iter().position(|l| *l == Look::of(seed, id));
    let mut out = format!(
        "seed {seed} {id:?}: {:?}, rock of kind {}, {} lines\n",
        dug.kind,
        kind.expect("one of them"),
        dug.lines.len()
    );
    for (name, way) in ways.iter().filter(|w| w.1.len() == 1) {
        let (len, big) = share(way);
        let big = 100.0 * big / len;
        out += &format!("  line {name}: {len:.0} m, {big:.0} % looks big\n");
    }
    out.extend(found.into_iter().take(8).map(|f| f.1));
    out
}

fn main() {
    let read = |a: String| -> Option<(u64, Id)> {
        let (seed, at) = a.split_once(':')?;
        let v: Vec<i64> = at.split(',').filter_map(|v| v.parse().ok()).collect();
        Some((seed.parse().ok()?, (*v.first()?, *v.get(1)?, *v.get(2)?)))
    };
    std::thread::scope(|scope| {
        let all: Vec<_> = (std::env::args().skip(1))
            .map(|a| read(a).expect("seed:i,j,k"))
            .map(|(seed, id)| scope.spawn(move || look(seed, id)))
            .collect();
        for one in all {
            print!("{}", one.join().expect("a place"));
        }
    });
}
