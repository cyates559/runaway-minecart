//! What a ride through the new mine is made of (`notes/rounds/same-curves.md`): rides without
//! end that choose by chance at every switch, written down piece by piece and spot by spot, for
//! `scripts/curves.py` to count and to draw.
//!
//! ```text
//! cargo run --release -p minecart_gen --example curves -- --seed 1 --rides 6 --km 6 > rides.json
//! ```
//!
//! No window, no rock. `--vary` picks the variety, as in the game.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use minecart_gen::mine::net::{Net, Onward, Rail};
use minecart_gen::mine::vary::Vary;
use minecart_gen::mine::{grade_at, Dug, Id, Places, Settings};
use minecart_gen::rng::Rng;
use minecart_gen::track::{Band, Piece, Sample, SpeedModel, Turtle};

fn word(name: &str) -> Option<String> {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1)
}
fn num(name: &str, or: f64) -> f64 {
    word(name).and_then(|v| v.parse().ok()).unwrap_or(or)
}

fn settings() -> Settings {
    let vary = word("vary").map_or(Ok(Vary::default()), |w| Vary::named(&w));
    Settings {
        vary: vary.expect("sizes, slopes, figures, all or none"),
        ..Settings::default()
    }
}

fn usual(depth: f64) -> f64 {
    let m = SpeedModel::default();
    let g = grade_at(depth).to_radians();
    ((m.gravity * g.sin() - m.c_rr * m.gravity * g.cos()) / m.c_drag).sqrt()
}

/// The places of all rides, each dug once, and the seconds that took.
type Shared = Arc<OnceLock<(Dug, f64)>>;
#[derive(Default)]
struct Dugs(Mutex<BTreeMap<(u64, Id), Shared>>);

impl Dugs {
    fn get(&self, seed: u64, id: Id) -> Shared {
        let own = self
            .0
            .lock()
            .unwrap()
            .entry((seed, id))
            .or_default()
            .clone();
        own.get_or_init(|| {
            let clock = Instant::now();
            let dug = Places::new(seed).dig(id, &settings());
            let took = clock.elapsed().as_secs_f64();
            if took > 5.0 {
                let (kind, rounds) = (dug.kind, dug.rounds);
                eprintln!("mine {seed}, place {id:?}: {took:.0} s, {kind:?}, {rounds} rounds");
            }
            (dug, took)
        });
        own
    }
}

/// A piece as the counting wants it: its sort, radius, angle (degrees, left positive), bank and
/// pull (degrees), length.
fn told(p: &Piece) -> String {
    let (mut r, mut a, mut b, mut q) = (0.0, 0.0, 0.0, 0.0);
    if let Piece::Sweep {
        radii,
        angle,
        banks,
        side,
        ..
    } = p
    {
        let r1 = radii.0.min(radii.1);
        let b1 = banks.0.max(banks.1).to_degrees();
        (r, a, b, q) = (
            r1,
            angle.to_degrees(),
            b1,
            (side / r1).atan().to_degrees() - b1,
        );
    }
    if let Piece::Bend {
        radius,
        angle,
        bank,
        pull,
        ..
    } = p
    {
        (r, a, b, q) = (
            *radius,
            angle.to_degrees(),
            bank.to_degrees(),
            pull.to_degrees(),
        );
    }
    let changes = matches!(p, Piece::Sweep { radii, .. } if radii.0 != radii.1);
    format!(
        "[\"{}\",{r:.1},{a:.0},{b:.0},{q:.0},{:.1},{}]",
        p.name(),
        p.len(),
        u8::from(changes)
    )
}

fn ride(dugs: &Dugs, seed: u64, n: usize, km: f64) -> String {
    let first = (
        seed as i64 % 5,
        seed as i64 / 5 % 5,
        num("from", 1.0) as i64,
    );
    let mut net = Net::default();
    let mut dug = BTreeMap::new();
    let dig = |net: &mut Net, id: Id| {
        let own = dugs.get(seed, id);
        if let Err(e) = net.add(&own.get().unwrap().0) {
            panic!("mine {seed}: {e}");
        }
        own
    };
    dug.insert(first, dig(&mut net, first));
    let mut r = Rng::new(seed, n as u64, 41);
    let starts = net.starts();
    let mut rail: Rail = starts[r.below(starts.len() as u64) as usize];
    let mut at = 0.0;
    let v = usual(-dug[&first].get().unwrap().0.lines[rail.1].start.pos.y);
    let mut band = Band { lo: v, hi: v };
    let (mut s, mut out) = (0.0, Vec::new());
    while s < km * 1000.0 {
        let host = net.line(rail).expect("a line").clone();
        // The way from here to the next switch, and which way there.
        let split = host.splits.get(host.first_after(at));
        let to = split.map_or(host.len, |x| x.at);
        let own = &dug[&rail.0].get().unwrap().0;
        let line = &own.lines[rail.1];
        let mut samples: Vec<Sample> = Vec::new();
        let mut turtle = line.start;
        turtle.s = 0.0;
        let mut pieces = Vec::new();
        for p in &line.pieces {
            let (some, end) = Turtle::integrate(turtle, p);
            let (a, b) = (turtle.s, end.s);
            if b > at + 0.01 && a < to - 0.01 {
                // (Straights are cut at the switches; a bend counts where most of it is.)
                match p {
                    Piece::Straight { .. } => pieces.push(told(&Piece::Straight {
                        len: b.min(to) - a.max(at),
                    })),
                    _ if 0.5 * (a + b) > at && 0.5 * (a + b) <= to => pieces.push(told(p)),
                    _ => {}
                }
            }
            samples.extend(some.into_iter().skip(usize::from(!samples.is_empty())));
            turtle = end;
        }
        samples.retain(|x| x.s >= at - 1e-6 && x.s <= to + 1e-6);
        let bands = SpeedModel::default().integrate(&samples, band, 1.0);
        let mut spots = String::new();
        for (x, b) in samples.iter().zip(&bands).step_by(10) {
            let p = x.frame.pos;
            let _ = write!(
                spots,
                "{}[{:.1},{:.1},{:.1},{:.1}]",
                if spots.is_empty() { "" } else { "," },
                p.x,
                p.y,
                p.z,
                0.5 * (b.lo + b.hi)
            );
        }
        band = *bands.last().expect("a way");
        // Metres of it beside another lane.
        let beside = own.lanes.iter().filter(|x| x.line == rail.1);
        let lanes: f64 = beside
            .map(|x| (x.to.min(to) - x.from.max(at)).max(0.0))
            .sum();
        out.push(format!(
            "{{\"kind\":\"{:?}\",\"place\":[{},{},{}],\"line\":{},\"slope\":{:.1},\"high\":{},\"lanes\":{lanes:.0},\"from\":{at:.0},\"to\":{to:.0},\"pieces\":[{}],\"spots\":[{spots}]}}",
            own.kind,
            rail.0 .0,
            rail.0 .1,
            rail.0 .2,
            rail.1,
            line.slope,
            line.highlight
                .filter(|h| h.1 >= at - 1.0 && h.2 <= to + 1.0)
                .map_or("null".to_string(), |h| format!("\"{:?}\"", h.0)),
            pieces.join(",")
        ));
        s += to - at;
        // Every door this line or another may lead to is dug when it is come to.
        let ways: Vec<Rail> = split
            .map(|x| x.ways.iter().map(|w| (rail.0, w.1)).collect())
            .unwrap_or_default();
        if split.is_some() {
            let mut open: Vec<(Rail, f64)> = ways.into_iter().map(|w| (w, 0.0)).collect();
            open.push((rail, to));
            open.retain(|w| net.leads_out(w.0, w.1));
            if open.is_empty() {
                break;
            }
            (rail, at) = open[r.below(open.len() as u64) as usize];
            continue;
        }
        if let Onward::Door(d) = host.onward {
            if !net.knows(d.lower) {
                let own = dig(&mut net, d.lower);
                dug.insert(d.lower, own);
            }
        }
        match net.onward(rail) {
            Some(x) => (rail, at) = x,
            None => break,
        }
    }
    format!(
        "{{\"seed\":{seed},\"metres\":{s:.0},\"way\":[\n{}\n]}}",
        out.join(",\n")
    )
}

fn main() {
    let (seed, n) = (num("seed", 1.0) as u64, num("rides", 6.0) as usize);
    let (km, mines) = (num("km", 6.0), num("mines", 6.0).max(1.0) as u64);
    let threads = num("threads", 6.0) as usize;
    let clock = Instant::now();
    let (dugs, next) = (Dugs::default(), AtomicUsize::new(0));
    let all = Mutex::new(BTreeMap::new());
    std::thread::scope(|t| {
        for _ in 0..threads {
            t.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    break;
                }
                let one = ride(&dugs, seed + i as u64 % mines, i, km);
                all.lock().unwrap().insert(i, one);
            });
        }
    });
    let all: Vec<String> = all.into_inner().unwrap().into_values().collect();
    println!("[{}]", all.join(",\n"));
    let dugs = dugs.0.into_inner().unwrap();
    // How many places ask for each highlight, how many have it, and on how many of their lines.
    let mut asked: BTreeMap<String, [usize; 4]> = BTreeMap::new();
    for (d, _) in dugs.values().filter_map(|d| d.get()) {
        let with = d.lines.iter().filter(|l| l.highlight.is_some()).count();
        let sum = asked.entry(format!("{:?}", d.highlight)).or_default();
        for (a, b) in (sum.iter_mut()).zip([1, usize::from(with > 0), with, d.lines.len()]) {
            *a += b;
        }
    }
    for (name, [places, have, with, lines]) in asked {
        eprintln!("asks {name}: {places} places, {have} have it, on {with} of {lines} lines");
    }
    let took: Vec<f64> = dugs.values().filter_map(|d| Some(d.get()?.1)).collect();
    eprintln!(
        "{} places dug, {:.1} s each, the longest {:.1}; {:.0} s in all",
        took.len(),
        took.iter().sum::<f64>() / took.len() as f64,
        took.iter().copied().fold(0.0, f64::max),
        clock.elapsed().as_secs_f64()
    );
}
