//! What hangs over the tracks of the new mine's places (round `mine-roof`): the share of the
//! track under thin rock, by what lies on that rock, and with `--each` the longest stretches.
//!
//! ```text
//! cargo run -p minecart_gen --example overhead -- --each
//! cargo run -p minecart_gen --example overhead -- --places "8:2,2,1;3:0,3,3" --digs "/roof=0"
//! ```
//!
//! `--places`: seed and place of each; the three that can be ridden without it. `--digs`: one
//! count for each of these settings (`Digging::but`).

use std::sync::Mutex;
use std::time::Instant;

use minecart_gen::choose::By;
use minecart_gen::mine::rock::{Digging, Lies, Look, Rock, LOOKS_BIG, THICK};
use minecart_gen::mine::{Id, Places, NAMED};

mod kept;

fn text(name: &str, or: &str) -> String {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1).unwrap_or(or.to_string())
}

/// Metres of track.
#[derive(Clone, Default)]
struct Sum {
    track: f64,
    /// Under rock thinner than 4, 8, 12 and 16 m.
    thin: [f64; 4],
    /// By what lies on it: the cave, a track in the open, a track in a passage.
    on: [f64; 3],
    big: f64,
    unheld: f64,
    /// From, how long, how thin, what lies on it, the line.
    runs: Vec<(f64, f64, f64, Lies, usize)>,
}

impl Sum {
    fn of(rock: &Rock) -> Self {
        let lines = minecart_gen::camera::par_rows(rock.ways.len(), |n| {
            let mut t = Self::default();
            let mut last = f64::NEG_INFINITY;
            for i in 1..rock.ways[n].len() as usize {
                let s = i as f64;
                t.track += 1.0;
                if i % 6 == 0 && rock.far_off(n, s) >= LOOKS_BIG {
                    t.big += 6.0;
                }
                let Some(o) = rock.thinnest(n, s).filter(|o| o.thick < THICK) else {
                    continue;
                };
                t.thin[(o.thick / 4.0) as usize] += 1.0;
                t.on[match o.lies {
                    Lies::Track(_) => 1,
                    Lies::Passage(_) => 2,
                    _ => 0,
                }] += 1.0;
                match t.runs.last_mut() {
                    Some(r) if s - last < 2.5 => {
                        r.1 = s - r.0 + 1.0;
                        if o.thick < r.2 {
                            (r.2, r.3) = (o.thick, o.lies);
                        }
                    }
                    _ => t.runs.push((s, 1.0, o.thick, o.lies, n)),
                }
                last = s;
            }
            let none = rock.held[n].iter().filter(|h| h.by == By::Nothing);
            t.unheld = none.map(|h| h.s1 - h.s0).sum();
            t
        });
        lines.iter().fold(Self::default(), |a, b| a.and(b))
    }
    fn and(mut self, o: &Self) -> Self {
        self.track += o.track;
        self.big += o.big;
        self.unheld += o.unheld;
        (0..4).for_each(|k| self.thin[k] += o.thin[k]);
        (0..3).for_each(|k| self.on[k] += o.on[k]);
        self.runs.extend(&o.runs);
        self
    }
    fn words(&self) -> String {
        let p = |v: f64| 100.0 * v / self.track;
        let thin = self.thin.map(p);
        format!(
            "{:.0} m, under rock thinner than 16 m {:.1} % (by fours {:.1} {:.1} {:.1} {:.1}); \
             on it the cave {:.1}, a track {:.1}, a passage {:.1}; big {:.0} %, unheld {:.0} m",
            self.track,
            thin.iter().sum::<f64>(),
            thin[0],
            thin[1],
            thin[2],
            thin[3],
            p(self.on[0]),
            p(self.on[1]),
            p(self.on[2]),
            p(self.big),
            self.unheld
        )
    }
}

fn main() {
    let named: Vec<String> = (NAMED.iter())
        .map(|n| format!("{}:{},{},{}", n.seed, n.id.0, n.id.1, n.id.2))
        .collect();
    let list: Vec<(u64, Id)> = text("places", &named.join(";"))
        .split(';')
        .map(|w| {
            let (seed, id) = w.split_once(':').expect("--places seed:i,j,k;...");
            let v: Vec<i64> = id.split(',').map(|x| x.parse().unwrap()).collect();
            (seed.parse().unwrap(), (v[0], v[1], v[2]))
        })
        .collect();
    let words = text("digs", "");
    let digs: Vec<Digging> = (words.split('/'))
        .map(|w| Digging::but(w).expect("--digs out=62,.../..."))
        .collect();
    let each = std::env::args().any(|a| a == "--each");
    let done = Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for (k, &(seed, id)) in list.iter().enumerate() {
            let (digs, done) = (&digs, &done);
            sc.spawn(move || {
                let t0 = Instant::now();
                let places = Places::new(seed);
                let dug = kept::dig(&places, id);
                let lines = t0.elapsed().as_secs_f64();
                for (j, d) in digs.iter().enumerate() {
                    let t1 = Instant::now();
                    let rock = Rock::new(&places, &dug, d, Look::of(seed, id));
                    let dig = t1.elapsed().as_secs_f64();
                    let sum = Sum::of(&rock);
                    let all = t1.elapsed().as_secs_f64();
                    let name = format!(
                        "{seed}:{id:?} {:?} (lines {lines:.1} s, rock {dig:.1}, count {:.1})",
                        dug.kind,
                        all - dig
                    );
                    done.lock().unwrap().push((j, k, name, sum));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|d| (d.0, d.1));
    for (j, w) in words.split('/').enumerate() {
        println!("== dug as by default {w}");
        let mut all = Sum::default();
        for (_, _, name, t) in done.iter().filter(|d| d.0 == j) {
            println!("{name}: {}", t.words());
            all = all.and(t);
            let mut runs = t.runs.clone();
            runs.sort_by(|a, b| b.1.total_cmp(&a.1));
            for (from, len, thin, lies, n) in runs.iter().take(if each { 12 } else { 0 }) {
                println!(
                    "   line {n}, {len:.0} m from {from:.0}: {thin:.1} m thick, on it {lies:?}"
                );
            }
        }
        println!("ALL: {}", all.words());
    }
}
