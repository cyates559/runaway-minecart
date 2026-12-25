//! What a rider sees of the new mine's hollows, kind by kind (round `mine-2`): for how much of
//! a ride the place looks big, a quarter to a half being the user's hard requirement. Riders
//! come in by every way in alike and take either way at each split. It names every place where
//! nothing holds some of the track.
//!
//! ```text
//! cargo run --release -p minecart_gen --example rock_seen -- --seed 3,8 --box 4,4,4
//! cargo run --release -p minecart_gen --example rock_seen -- --only Chasm --digs "/out=62,walled=62"
//! ```
//!
//! `--box`: how many places each way from `0,0,0`. `--digs`: one count for each of these
//! settings (`Digging::but`; an empty one is what the game digs by). 64 places take about three
//! minutes with every thread.

use std::sync::Mutex;

use minecart_gen::choose::By;
use minecart_gen::mine::rock::{Digging, Look, Rock, LOOKS_BIG};
use minecart_gen::mine::{Dug, End, Id, Kind, Places, Settings};

fn text(name: &str, or: &str) -> String {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1).unwrap_or(or.to_string())
}

/// The stretches of the lines, from where to where, and what share of the riders passes them.
fn flow(dug: &Dug) -> Vec<(usize, f64, f64, f64)> {
    // Every line's beginning and end, from the top down.
    let mut all: Vec<(f64, usize, bool)> = Vec::new();
    for (i, l) in dug.lines.iter().enumerate() {
        all.push((l.start.pos.y, i, true));
        all.extend(l.way.last().map(|w| (w.at.y, i, false)));
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    // Of each line: how many ride on it now, and since which metre.
    let mut now = vec![(0.0f64, 0.0f64); dug.lines.len()];
    let (mut riders, mut out) = (0.0f64, Vec::new());
    for (_, i, begins) in all {
        let l = &dug.lines[i];
        if begins {
            match l.from {
                End::On(m, s) => {
                    out.push((m, now[m].1, s, now[m].0));
                    now[m] = (now[m].0 / 2.0, s);
                    now[i].0 += now[m].0;
                }
                _ => {
                    now[i].0 += 1.0;
                    riders += 1.0;
                }
            }
        } else {
            out.push((i, now[i].1, l.len, now[i].0));
            if let End::On(m, s) = l.to {
                out.push((m, now[m].1, s, now[m].0));
                now[m] = (now[m].0 + now[i].0, s);
            }
        }
    }
    out.retain(|o| o.2 > o.1 && o.3 > 0.0);
    (out.into_iter())
        .map(|(l, a, b, w)| (l, a, b, w / riders.max(1.0)))
        .collect()
}

/// Metres: of a ride through a place (or through several, one after the other), and of track.
#[derive(Clone, Copy, Default)]
struct Sum {
    places: usize,
    ridden: f64,
    big: f64,
    /// Inside the place's own outline.
    inside: f64,
    track: f64,
    unheld: f64,
}

impl Sum {
    fn add(&mut self, o: &Sum) {
        self.places += o.places;
        self.ridden += o.ridden;
        self.big += o.big;
        self.inside += o.inside;
        self.track += o.track;
        self.unheld += o.unheld;
    }
    fn words(&self) -> String {
        let share = |v: f64| 100.0 * v / self.ridden.max(1e-9);
        format!(
            "{:.0} m to ride each, {:.0} % of that looks big, {:.0} % inside the outline; nothing \
             holds {:.0} m of {:.0}",
            self.ridden / self.places.max(1) as f64,
            share(self.big),
            share(self.inside),
            self.unheld,
            self.track
        )
    }
}

fn count(dug: &Dug, rock: &Rock) -> Sum {
    const LOOK: f64 = 6.0;
    let mut sum = Sum {
        places: 1,
        ..Default::default()
    };
    for (n, a, b, share) in flow(dug) {
        let steps = ((b - a) / LOOK).ceil().max(1.0);
        for i in 0..steps as usize {
            let s = a + (b - a) * (i as f64 + 0.5) / steps;
            let m = share * (b - a) / steps;
            sum.ridden += m;
            if rock.far_off(n, s) >= LOOKS_BIG {
                sum.big += m;
            }
            if dug.outline(rock.ways[n].at(s).pos) < 1.0 {
                sum.inside += m;
            }
        }
    }
    for (w, held) in rock.ways.iter().zip(&rock.held) {
        sum.track += w.len();
        let none = held.iter().filter(|h| h.by == By::Nothing);
        sum.unheld += none.map(|h| h.s1 - h.s0).sum::<f64>();
    }
    sum
}

fn main() {
    let size: Vec<i64> = (text("box", "4,4,4").split(','))
        .map(|v| v.parse().expect("--box 4,4,4"))
        .collect();
    let words = text("digs", "");
    let digs: Vec<(&str, Digging)> = (words.split('/'))
        .map(|w| (w, Digging::but(w).expect("--digs out=62,.../...")))
        .collect();
    let only = text("only", "");
    let mut jobs: Vec<(u64, Id, usize)> = Vec::new();
    for seed in text("seed", "3").split(',') {
        let seed: u64 = seed.parse().expect("--seed 3,8");
        let places = Places::new(seed);
        for i in 0..size[0] * size[1] * size[2] {
            let id = (i % size[0], i / size[0] % size[1], i / (size[0] * size[1]));
            if only.is_empty() || format!("{:?}", places.kind(id)) == only {
                jobs.extend((0..digs.len()).map(|k| (seed, id, k)));
            }
        }
    }
    jobs.reverse();
    let (jobs, done) = (Mutex::new(jobs), Mutex::new(Vec::new()));
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let Some((seed, id, k)) = jobs.lock().unwrap().pop() else {
                    return;
                };
                let places = Places::new(seed);
                let dug = places.dig(id, &Settings::default());
                let rock = Rock::new(&places, &dug, &digs[k].1, Look::of(seed, id));
                let sum = count(&dug, &rock);
                done.lock().unwrap().push((k, dug.kind, seed, id, sum));
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|d| (d.2, d.3));
    for (k, (words, _)) in digs.iter().enumerate() {
        println!("== dug as by default {words}");
        let mut all = Sum::default();
        for kind in [Kind::Cavern, Kind::Chasm, Kind::Shaft, Kind::Tunnels] {
            let mut sum = Sum::default();
            for (_, _, seed, id, s) in done.iter().filter(|d| d.0 == k && d.1 == kind) {
                sum.add(s);
                if s.unheld > 0.0 || !only.is_empty() {
                    println!("   seed {seed} {id:?}: {}", s.words());
                }
            }
            if sum.places > 0 {
                println!("{kind:?}, {} places: {}", sum.places, sum.words());
            }
            all.add(&sum);
        }
        println!("all {} places: {}", all.places, all.words());
    }
}
