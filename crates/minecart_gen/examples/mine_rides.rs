//! Rides over several places of the mine as they lie beside each other (round `mine-3`): every
//! way in at the first and out at the last, how long it is and how much of it looks big.
//!
//! ```text
//! cargo run -p minecart_gen --example mine_rides -- 8:2,2,1:2,1,2 8:1,2,0:2,2,1:2,1,2
//! ```

use minecart_gen::camera::par_rows;
use minecart_gen::mine::joined::{Joined, Lines};
use minecart_gen::mine::rock::{Digging, LOOKS_BIG};
use minecart_gen::mine::{End, Id, Ride, Settings};
use minecart_gen::supports::Rock as _;
use std::fmt::Write;

/// How often a way is looked at, metres; the most lines it goes over in one place; how near a
/// stranger's track is one that is met.
const LOOK: f64 = 8.0;
const OVER: usize = 3;
const MET: f64 = 45.0;

fn ways(lines: &Lines, last: usize) -> Vec<Vec<usize>> {
    let all = &lines.all.lines;
    let door = |e: End| matches!(e, End::Door(_));
    let mut out = Vec::new();
    let mut todo: Vec<Vec<usize>> = (0..all.len())
        .filter(|&n| door(all[n].from) && lines.place(n) == 0)
        .map(|n| vec![n])
        .collect();
    while let Some(way) = todo.pop() {
        let end = way[way.len() - 1];
        for n in (0..all.len()).filter(|n| !way.contains(n)) {
            let same = way.iter().filter(|w| lines.place(**w) == lines.place(n));
            if same.count() < OVER {
                let longer: Vec<usize> = way.iter().copied().chain([n]).collect();
                if lines.all.route(&longer).is_some() {
                    todo.push(longer);
                }
            }
        }
        if lines.place(end) == last && door(all[end].to) {
            out.push(way);
        }
    }
    out
}

fn look(word: &str) -> String {
    let t = std::time::Instant::now();
    let (seed, ids) = word.split_once(':').expect("seed:i,j,k:i,j,k");
    let seed = seed.parse().expect("a seed");
    let ids: Vec<Id> = (ids.split(':'))
        .map(|p| {
            let v: Vec<i64> = p.split(',').map(|v| v.parse().expect("i,j,k")).collect();
            (v[0], v[1], v[2])
        })
        .collect();
    let lines = Lines::lay(seed, &ids, &Settings::default()).expect("a place");
    let mut out = format!("== {word}\n");
    let ways = ways(&lines, ids.len() - 1);
    if ways.is_empty() {
        out += "no way in at the first and out at the last\n";
        return out;
    }
    let laid = t.elapsed().as_secs_f64();
    let rock = Joined::dig(seed, &lines, &Digging::default());
    let dug = t.elapsed().as_secs_f64();
    let way = |n: usize| &rock.parts[rock.at[n].0].ways[rock.at[n].1];
    // Of every line, step by step: whether it looks big, and how many others are in plain view
    // near by.
    let seen: Vec<Vec<(bool, usize)>> = par_rows(rock.at.len(), |n| {
        let (w, (part, own)) = (way(n), rock.at[n]);
        (0..=(w.len() / LOOK) as usize)
            .map(|i| {
                let s = LOOK * i as f64;
                let big = rock.parts[part].far_off(own, s) >= LOOKS_BIG;
                let eye = w.at(s).pos + glam::DVec3::Y * 2.4;
                let met = |m: usize| {
                    (way(m).samples.iter().step_by(16)).any(|x| {
                        let v = x.frame.pos + glam::DVec3::Y * 0.5 - eye;
                        let far = v.length();
                        far < MET && rock.hit(eye, v / far, far).is_none()
                    })
                };
                (
                    big,
                    (0..rock.at.len()).filter(|&m| m != n && met(m)).count(),
                )
            })
            .collect()
    });
    let mut found: Vec<(f64, String)> = Vec::new();
    for w in ways {
        let route = lines.all.route(&w).expect("a way");
        let Some(ride) = Ride::new(lines.all.clone(), std::slice::from_ref(&route)) else {
            continue;
        };
        let (mut len, mut looks, mut big, mut met) = (0.0, 0.0, 0.0, 0.0);
        for &(n, a, b) in &route {
            len += b.min(way(n).len()) - a;
            for (i, s) in seen[n].iter().enumerate() {
                if (a..b).contains(&(LOOK * i as f64)) {
                    looks += 1.0;
                    big += f64::from(s.0);
                    met += f64::from(s.1 as u32);
                }
            }
        }
        let names: Vec<String> = w.iter().map(|n| n.to_string()).collect();
        let text = format!(
            "  --over {:<18} {len:.0} m, {:.0} % looks big, {:.1} other tracks in view, the drift back {:.0} m clear\n",
            names.join("-"),
            100.0 * big / looks,
            met / looks,
            ride.apart
        );
        found.push((big / looks, text));
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    let kinds: Vec<String> = ids
        .iter()
        .map(|id| format!("{:?}", minecart_gen::mine::Places::new(seed).kind(*id)))
        .collect();
    let _ = writeln!(
        out,
        "{}; laid after {laid:.0} s, dug after {dug:.0}, {:.0} in all",
        kinds.join(", "),
        t.elapsed().as_secs_f64()
    );
    out.extend(found.into_iter().take(8).map(|f| f.1));
    out
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    std::thread::scope(|scope| {
        let work: Vec<_> = words.iter().map(|w| scope.spawn(move || look(w))).collect();
        for w in work {
            println!("{}", w.join().expect("a ride"));
        }
    });
}
