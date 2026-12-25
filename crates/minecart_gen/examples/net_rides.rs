//! The net of the new mine, counted (round `mine-4`): rides without end that choose by chance at
//! every switch, with the places dug as their doors come in reach and let go behind.
//!
//! ```text
//! cargo run --release -p minecart_gen --example net_rides -- --seed 1 --mines 3 --rides 24 --km 3
//! cargo run --release -p minecart_gen --example net_rides -- --sight 12
//! ```
//!
//! How long it is from one choice to the next, how often more than two tracks come together at
//! once, whether the track ever ends ahead of the cart. With `--sight N`: how far before a
//! switch it and its ways can be seen, over N places with their rock (timber is not asked).
//! `--threads` for both (4).

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use glam::DVec3;
use minecart_gen::mine::drive::{Come, Drive, Joints};
use minecart_gen::mine::net::Net;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{grade_at, Dug, Id, Kind, Places, Settings};
use minecart_gen::rng::Rng;
use minecart_gen::supports::Rock as _;
use minecart_gen::track::{Route, SpeedModel};

fn num(name: &str, or: f64) -> f64 {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1).and_then(|v| v.parse().ok()).unwrap_or(or)
}

fn usual(depth: f64) -> f64 {
    let m = SpeedModel::default();
    let g = grade_at(depth).to_radians();
    ((m.gravity * g.sin() - m.c_rr * m.gravity * g.cos()) / m.c_drag).sqrt()
}

/// Work on several threads, in order of the jobs.
fn on_threads<T: Send>(jobs: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let (next, out) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..num("threads", 4.0) as usize {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= jobs {
                    return;
                }
                let done = f(i);
                out.lock().unwrap().push((i, done));
            });
        }
    });
    let mut out = out.into_inner().unwrap();
    out.sort_by_key(|x| x.0);
    out.into_iter().map(|x| x.1).collect()
}

/// The share `q` of the way up the sorted numbers.
fn at(v: &[f64], q: f64) -> f64 {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    let i = ((v.len() as f64 - 1.0).max(0.0) * q) as usize;
    v.get(i).copied().unwrap_or(f64::NAN)
}
fn spread(v: &[f64]) -> String {
    let [a, b, c, d, e] = [0.0, 0.1, 0.5, 0.9, 1.0].map(|q| at(v, q));
    format!(
        "least {a:.1}, one in ten under {b:.1}, middle {c:.1}, one in ten over {d:.1}, most {e:.1}"
    )
}

#[derive(Default)]
struct Ridden {
    metres: f64,
    seconds: f64,
    /// Seconds and metres from one switch to the next, and whether both are changes of lane.
    between: Vec<(f64, f64, bool)>,
    /// Seconds from one choice of where to go to the next: changes of lane not counted.
    roads: Vec<f64>,
    /// Switches with three ways out; spots where two lines run into the rider's at once; spots
    /// where one runs in within 42 m of a way out.
    three_out: usize,
    three_in: usize,
    in_by_out: usize,
    runs_in: usize,
    joints: Joints,
    pull: (f64, f64),
    speed: (f64, f64),
    most: (usize, usize),
    ended: Option<String>,
    /// Places dug, the longest that took, and how many metres off the nearest was when it was
    /// asked for.
    dug: usize,
    slowest: f64,
    soonest: f64,
    /// Seconds of track without a bend before every fork that was come to.
    straight: Vec<f64>,
}

/// The places of all rides, each dug once: rides of one mine begin at the same place.
#[derive(Default)]
struct Dugs(Mutex<BTreeMap<(u64, Id), Shared>>);
/// A place that is dug by whoever asks for it first.
type Shared = Arc<OnceLock<Dug>>;

impl Dugs {
    /// The place, and how many seconds it took if this is who digs it.
    fn get(&self, seed: u64, id: Id) -> (Shared, f64) {
        let own = self
            .0
            .lock()
            .unwrap()
            .entry((seed, id))
            .or_default()
            .clone();
        let mut took = 0.0;
        own.get_or_init(|| {
            let clock = Instant::now();
            // (The game's rules and as many switches, with fewer tries: `--full` for all.)
            let set = match num("full", 0.0) as usize {
                0 => Settings {
                    tries: 4000,
                    keep: 8,
                    rounds: 2,
                    ..Settings::default()
                },
                _ => Settings::default(),
            };
            let dug = Places::new(seed).dig(id, &set);
            took = clock.elapsed().as_secs_f64();
            dug
        });
        (own, took)
    }
}

fn ride(dugs: &Dugs, seed: u64, n: usize, km: f64) -> Ridden {
    let places = Places::new(seed);
    let first = (
        seed as i64 % 5,
        seed as i64 / 5 % 5,
        num("from", 1.0) as i64,
    );
    let mut out = Ridden {
        soonest: f64::INFINITY,
        speed: (f64::INFINITY, 0.0),
        ..Ridden::default()
    };
    let mut net = Net::default();
    let mut dig = |net: &mut Net, id: Id| {
        let (dug, took) = dugs.get(seed, id);
        out.slowest = out.slowest.max(took);
        out.dug += usize::from(took > 0.0);
        net.add(dug.get().expect("dug"))
    };
    if let Err(e) = dig(&mut net, first) {
        out.ended = Some(e);
        return out;
    }
    let mut r = Rng::new(seed, n as u64, 41);
    let starts = net.starts();
    let from = starts[r.below(starts.len() as u64) as usize];
    let v = usual(-places.cell(first).c.y);
    let mut d = Drive::new(&net, from, 0.0, v).expect("a line to begin with");
    // Seconds ridden at the last switch, and at the last that was no change of lane.
    let (mut last, mut last_road): (Option<(f64, f64, bool)>, Option<f64>) = (None, None);
    let mut seen = 0;
    while d.s < km * 1000.0 {
        for (s, door) in d.ways.held(&net) {
            // (Two ways may have come to one door, and the first of them had it opened.)
            if door.is_some_and(|x| net.behind(&x).is_some()) {
                continue;
            }
            let Some(door) = door.filter(|x| !net.knows(x.lower)) else {
                out.ended = Some(format!("the track ends at {s:.0} m"));
                break;
            };
            out.soonest = out.soonest.min(s - d.s);
            if let Err(e) = dig(&mut net, door.lower) {
                out.ended = Some(e);
            }
        }
        if out.ended.is_some() {
            break;
        }
        let come = d.step(&net);
        for p in &d.passed[seen..] {
            out.seconds += p.time;
            out.pull = (out.pull.0.max(p.pull.0), out.pull.1.max(p.pull.1));
            out.speed = (out.speed.0.min(p.speed.0), out.speed.1.max(p.speed.1));
            let host = net.line(p.rail).expect("a known line");
            let here = |x: f64| x > p.from + 1e-6 && x <= p.to + 1e-6;
            let mut spots: Vec<f64> = Vec::new();
            for j in host.joins.iter().filter(|j| here(j.0)) {
                if spots.last().is_some_and(|s| (s - j.0).abs() < 1.0) {
                    out.three_in += 1;
                } else {
                    out.runs_in += 1;
                    let near = host.splits.iter().any(|x| (x.at - j.0).abs() < 42.0);
                    out.in_by_out += usize::from(near);
                }
                spots.push(j.0);
            }
        }
        seen = d.passed.len();
        match come {
            None => {}
            Some(Come::Switch(sw, rail, at)) => {
                let changes = |w: &(Route, _)| {
                    let seg = d.track.segment_by_id(w.1).expect("a way out");
                    let (to, _) = d.ways.place_on(seg, seg.s_start()).expect("its line");
                    to != rail && net.line(to).is_some_and(|h| h.change)
                };
                let lane = sw.routes().any(|w| changes(&w));
                if let Some((t, s, was_lane)) = last {
                    out.between
                        .push((out.seconds - t, d.s - s, lane && was_lane));
                }
                last = Some((out.seconds, d.s, lane));
                if !lane {
                    let host = net.line(rail).expect("the line it is on");
                    out.straight.push(host.straight_before(at) / usual_now(&d));
                    out.roads.extend(last_road.map(|t| out.seconds - t));
                    last_road = Some(out.seconds);
                }
                let mut ways: Vec<Route> = sw.routes().map(|w| w.0).collect();
                out.three_out += usize::from(ways.len() > 2);
                // (Nobody goes on where a closed lane stops them.)
                ways.retain(|&w| {
                    let seg = d.track.segment_by_id(sw.branch(w).unwrap()).unwrap();
                    let (to, s) = d.ways.place_on(seg, seg.s_start()).unwrap();
                    net.leads_out(to, s)
                });
                if ways.is_empty() {
                    out.ended = Some(format!("only closed lanes at {:.0} m", d.s));
                    break;
                }
                let route = ways[r.below(ways.len() as u64) as usize];
                assert!(d.take(&sw, route));
                // Places no way ahead leads into any more.
                let reach = d.ways.reach(&d.track);
                let gone: Vec<Id> = net
                    .lines()
                    .map(|x| x.0 .0)
                    .filter(|id| !reach.keys().any(|k| k.0 == *id))
                    .collect();
                gone.into_iter().for_each(|id| net.forget(id));
            }
            Some(come) => out.ended = Some(format!("{come:?} at {:.0} m", d.s)),
        }
    }
    out.metres = d.s;
    out.joints = d.joints;
    out.most = d.most;
    out
}

fn rides() {
    let (seed, n, km) = (
        num("seed", 1.0) as u64,
        num("rides", 12.0) as usize,
        num("km", 6.0),
    );
    let mines = num("mines", 3.0).max(1.0) as u64;
    let clock = Instant::now();
    let dugs = Dugs::default();
    let all = on_threads(n, |i| ride(&dugs, seed + i as u64 % mines, i, km));
    let sum = |f: &dyn Fn(&Ridden) -> f64| all.iter().map(f).sum::<f64>();
    let most = |f: &dyn Fn(&Ridden) -> f64| all.iter().map(f).fold(0.0, f64::max);
    let (metres, seconds) = (sum(&|r| r.metres), sum(&|r| r.seconds));
    println!(
        "{n} rides in {mines} mines from seed {seed} on, {:.1} km, {:.0} minutes to ride, {:.0} s to work out",
        metres / 1000.0,
        seconds / 60.0,
        clock.elapsed().as_secs_f64()
    );
    for (i, r) in all.iter().enumerate() {
        if let Some(e) = &r.ended {
            println!("  ride {i} (seed {}) ended: {e}", seed + i as u64 % mines);
        }
    }
    let joints = all.iter().fold(Joints::default(), |a, r| a.with(r.joints));
    println!("joints: {joints:?}");
    println!(
        "pull {:.0} degrees with no lean, {:.0} for the fastest; {:.1} to {:.1} m/s",
        most(&|r| r.pull.0),
        most(&|r| r.pull.1),
        all.iter().map(|r| r.speed.0).fold(f64::INFINITY, f64::min),
        most(&|r| r.speed.1)
    );
    let pick = |lanes: Option<bool>, metres: bool| -> Vec<f64> {
        (all.iter().flat_map(|r| &r.between))
            .filter(|b| lanes.is_none_or(|l| b.2 == l))
            .map(|b| if metres { b.1 } else { b.0 })
            .collect()
    };
    let every = pick(None, false);
    println!("from one switch to the next, {} times:", every.len());
    println!("  all, seconds:             {}", spread(&every));
    println!("  all, metres:              {}", spread(&pick(None, true)));
    println!(
        "  not from lane to lane, s: {}",
        spread(&pick(Some(false), false))
    );
    println!(
        "  from lane to lane, s:     {}",
        spread(&pick(Some(true), false))
    );
    let roads: Vec<f64> = all.iter().flat_map(|r| r.roads.clone()).collect();
    println!("  forks alone, seconds:     {}", spread(&roads));
    let quick =
        |t: f64| 100.0 * every.iter().filter(|x| **x < t).count() as f64 / every.len() as f64;
    println!(
        "  under 3 s: {:.0} percent, under 5 s: {:.0}",
        quick(3.0),
        quick(5.0)
    );
    let straight: Vec<f64> = all.iter().flat_map(|r| r.straight.clone()).collect();
    println!(
        "seconds without a bend before a fork: {}",
        spread(&straight)
    );
    let short = straight.iter().filter(|s| **s < 0.5).count();
    println!("  under half a second: {short} of {}", straight.len());
    let km = metres / 1000.0;
    println!(
        "per km: {:.2} lines run in; two at once {:.2}; one within 42 m of a way out {:.2}; three ways out {:.2}",
        sum(&|r| r.runs_in as f64) / km,
        sum(&|r| r.three_in as f64) / km,
        sum(&|r| r.in_by_out as f64) / km,
        sum(&|r| r.three_out as f64) / km
    );
    println!(
        "at most {:.0} segments and {:.0} ends laid at once; {:.0} places dug, {:.2} a km ridden; \
         the slowest took {:.1} s; the nearest was {:.0} m ahead when it was asked for",
        most(&|r| r.most.0 as f64),
        most(&|r| r.most.1 as f64),
        sum(&|r| r.dug as f64),
        sum(&|r| r.dug as f64) / km,
        most(&|r| r.slowest),
        all.iter().map(|r| r.soonest).fold(f64::INFINITY, f64::min)
    );
}

/// The speed of the cart as it was last ridden, m/s.
fn usual_now(d: &Drive) -> f64 {
    d.passed
        .last()
        .map_or(15.0, |p| (p.to - p.from) / p.time.max(1e-3))
}

/// A switch as it is come to: how many metres before it the points can be seen from there on
/// without a break, and all its ways where they have parted; and the usual speed.
struct Sight {
    kind: Kind,
    lane: bool,
    points: f64,
    ways: f64,
    v: f64,
}

/// Metres past the points at which two ways are two tracks to the eye.
const PARTED: f64 = 20.0;
const FARTHEST: f64 = 180.0;

fn sights(dug: &Dug, rock: &Rock, net: &Net) -> Vec<Sight> {
    let mut out = Vec::new();
    for ((_, n), host) in net.lines() {
        for x in &host.splits {
            let w = &rock.ways[n];
            let sees = |from: f64, to: DVec3| {
                let f = w.at(from);
                let eye = f.pos + DVec3::Y * 2.4;
                let on = to - eye;
                let far = on.length();
                // In the picture: 56 degrees to either side.
                on.dot(f.tangent) > 0.56 * far && rock.hit(eye, on / far, far - 0.5).is_none()
            };
            let low = DVec3::Y * 0.3;
            let mut parted = vec![w.at((x.at + PARTED).min(w.len())).pos + low];
            parted.extend(
                x.ways
                    .iter()
                    .map(|&(_, m)| rock.ways[m].at(PARTED).pos + low),
            );
            // Back from the points until something is in the way.
            let back = |all: &[DVec3]| {
                let mut d = 4.0;
                while d < FARTHEST.min(x.at) && all.iter().all(|p| sees(x.at - d, *p)) {
                    d += 2.0;
                }
                d - 2.0
            };
            out.push(Sight {
                kind: dug.kind,
                lane: x.ways.iter().any(|&(_, m)| dug.lines[m].change),
                points: back(&[w.at(x.at).pos + low]),
                ways: back(&parted),
                v: usual(-w.at(x.at).pos.y),
            });
        }
    }
    out
}

fn sight(n: usize) {
    let seed = num("seed", 1.0) as u64;
    let clock = Instant::now();
    // As many of each kind, the first there are.
    let places = Places::new(seed);
    let mut ids: Vec<Id> = Vec::new();
    let mut of: BTreeMap<usize, usize> = BTreeMap::new();
    for i in 0..400i64 {
        let id = (i % 5, i / 5 % 5, 1 + i / 25);
        let n_of = of.entry(places.kind(id) as usize).or_default();
        if ids.len() < n && *n_of < n.div_ceil(4) {
            *n_of += 1;
            ids.push(id);
        }
    }
    let all = on_threads(ids.len(), |i| {
        let places = Places::new(seed);
        let dug = places.dig(ids[i], &Settings::default());
        let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, ids[i]));
        sights(&dug, &rock, &Net::of([&dug]).expect("a net"))
    });
    let all: Vec<Sight> = all.into_iter().flatten().collect();
    println!(
        "{} switches in {} places of seed {seed}, {:.0} s to work out",
        all.len(),
        ids.len(),
        clock.elapsed().as_secs_f64()
    );
    let say = |name: &str, those: Vec<&Sight>| {
        if those.is_empty() {
            return;
        }
        let secs = |f: fn(&Sight) -> f64| those.iter().map(|s| f(s) / s.v).collect::<Vec<_>>();
        println!(
            "{name}, {} switches, seconds before the points:",
            those.len()
        );
        println!("  the points are seen: {}", spread(&secs(|s| s.points)));
        println!("  all the ways out:    {}", spread(&secs(|s| s.ways)));
    };
    say("all", all.iter().collect());
    say("lanes", all.iter().filter(|s| s.lane).collect());
    for kind in [Kind::Cavern, Kind::Chasm, Kind::Shaft, Kind::Tunnels] {
        let those = all.iter().filter(|s| s.kind == kind && !s.lane).collect();
        say(&format!("{kind:?}, forks"), those);
    }
}

fn main() {
    match num("sight", 0.0) as usize {
        0 => rides(),
        n => sight(n),
    }
}
