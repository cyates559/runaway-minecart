//! A ride by the real clock through places really dug ahead of it, lines and rock, at the game's
//! settings (round `mine-5`): what `ahead_reckon` reckons, done.
//!
//! While places are dug its clock goes by the work the digging threads get done, so that what
//! else the PC does is not counted as lateness.
//!
//! ```text
//! cargo run --release -p minecart_gen --example ahead_ride -- --seed 1 --minutes 10 --threads 2
//!     [--lean 0.5] [--rock 1500] [--lines 2100] [--before 600] [--shown 1] [--wall 1]
//! ```
//!
//! `--wall 1`: the clock on the wall, whatever else the PC does.
//! `--shown 1`: a place counts as there only when what the game needs to show it is made too.
//!
//! (Or the same names in the environment, `RIDE_SEED=1`: the game has this ride too, with all that
//! it draws itself: `plugins/ahead_tests.rs`.)
//!
//! A row a place come to: seconds into the ride, how long its rock had been there, places held,
//! the program's memory. A place that is not there when the cart is at its door: the cart waits,
//! and the row says how long.

pub mod shown;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use minecart_gen::hands::Crew;
use minecart_gen::mine::ahead::{wants, Ahead, Also, Job, Reach};
use minecart_gen::mine::drive::{Come, Drive};
use minecart_gen::mine::rock::Digging;
use minecart_gen::mine::{Id, Kind, Settings};
use minecart_gen::rng::Rng;
use minecart_gen::track::Route;

fn num(name: &str, or: f64) -> f64 {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    let env = || std::env::var(format!("RIDE_{}", name.to_uppercase())).ok();
    let said = a.nth(1).or_else(env);
    said.and_then(|v| v.parse().ok()).unwrap_or(or)
}

/// The ride's own clock. While something is dug it goes as fast as the digging threads get to
/// work, and stands still when other programs have the processor; else it is the real one.
struct Clock {
    now: f64,
    real: Instant,
    /// Seconds the processor worked, and seconds the threads were at work by the wall's clock.
    work: (f64, f64),
    /// Rock: when it was begun, and when it was there.
    begun: BTreeMap<Id, f64>,
    done: BTreeMap<Id, f64>,
}

impl Clock {
    /// Waits a moment, takes in what is dug meanwhile and says what is new.
    fn tick(&mut self, ahead: &Ahead) {
        let busy = ahead.digger().busy();
        std::thread::sleep(Duration::from_millis(25));
        let real = self.real.elapsed().as_secs_f64();
        let work = (shown::worked().1, ahead.digger().crew().worked());
        let (done, there) = (work.0 - self.work.0, work.1 - self.work.1);
        // (Woken and sent back to sleep is no work.)
        let at_work = there > 0.1 * real && num("wall", 0.0) == 0.0;
        self.now += real
            * if at_work {
                (done / there).min(1.0)
            } else {
                1.0
            };
        (self.real, self.work) = (Instant::now(), work);
        for job in busy {
            if let Job::Rock(id) = job {
                self.begun.entry(id).or_insert(self.now);
            }
        }
    }
    fn there(&mut self, new: &[Job]) {
        for job in new {
            if let Job::Rock(id) = job {
                self.done.insert(*id, self.now);
            }
        }
    }
}

#[allow(dead_code)]
fn main() {
    let shown = Arc::new(|dug: &_, rock: &Arc<_>| {
        shown::show(dug, rock);
        None
    });
    ride((num("shown", 0.0) > 0.0).then_some(shown as Also), || {});
}

/// The ride, `also` made for every place; what a digging thread does first.
pub fn ride(also: Option<Also>, begin: fn()) {
    let seed = num("seed", 1.0) as u64;
    let (minutes, lean) = (num("minutes", 10.0), num("lean", 0.5));
    let reach = Reach {
        lines: num("lines", 2100.0),
        rock: num("rock", 1500.0),
    };
    let before = num("before", 600.0);
    let first: Id = (seed as i64 % 5, seed as i64 / 5 % 5, 1);
    let mut ahead = Ahead::new(
        seed,
        Settings::default(),
        Some(Digging::default()),
        reach,
        Crew::new(num("threads", 2.0) as usize, begin),
    );
    if let Some(also) = also {
        ahead.digger().also(also);
    }
    ahead.begin(first);
    while ahead.place(first).is_none() {
        ahead.digger().wait();
        ahead.take();
    }
    let mut r = Rng::new(seed, 0, 51);
    let starts = ahead.net().starts();
    let from = starts[r.below(starts.len() as u64) as usize];
    // Before the ride: everything near.
    let mut clock = Clock {
        now: 0.0,
        real: Instant::now(),
        work: (shown::worked().1, ahead.digger().crew().worked()),
        begun: BTreeMap::new(),
        done: BTreeMap::new(),
    };
    loop {
        let new = ahead.before(from, 0.0, before);
        clock.there(&new);
        let near = wants(ahead.net(), from, 0.0, before);
        if near.iter().all(|w| clock.done.contains_key(&w.id)) {
            break;
        }
        clock.tick(&ahead);
    }
    let start = clock.now;
    println!("mine {seed}: {start:.0} s of digging before the ride");
    let mut d = Drive::new(ahead.net(), from, 0.0, 18.0).expect("a line to begin with");
    // Seconds of riding, by the driver's own speed, and seconds waited for a place.
    let (mut ridden, mut waited, mut seen) = (0.0, 0.0, 0);
    let mut been = BTreeSet::from([first]);
    let mut spare: Vec<f64> = Vec::new();
    // For the picture: what every place is, and when the cart came to it.
    let mut kinds: BTreeMap<Id, Kind> = BTreeMap::new();
    let mut came: BTreeMap<Id, f64> = BTreeMap::new();
    let real = Instant::now();
    let there = ahead.digger().crew().worked();
    while ridden < 60.0 * minutes {
        let (rail, _) = d.ways.place(&d.track, d.s).unwrap_or((from, 0.0));
        clock.there(&ahead.ride(&d.ways, &d.track, d.s).0);
        kinds.extend(ahead.places().map(|(id, p)| (id, p.dug.kind)));
        let has = |ahead: &Ahead| ahead.place(rail.0).is_some_and(|p| p.rock.is_some());
        if been.insert(rail.0) || !has(&ahead) {
            let late = clock.now;
            came.insert(rail.0, late);
            while !has(&ahead) {
                clock.tick(&ahead);
                clock.there(&ahead.ride(&d.ways, &d.track, d.s).0);
            }
            let had = late - clock.done[&rail.0];
            waited += (-had).max(0.0);
            spare.push(had);
            println!(
                "{ridden:5.0} s {:?} {:?}: there {had:.0} s before the cart; {} places, {} with rock, {:.0} MB",
                rail.0,
                kinds[&rail.0],
                ahead.places().count(),
                ahead.places().filter(|p| p.1.rock.is_some()).count(),
                shown::worked().2
            );
        }
        match d.step(ahead.net()) {
            None => {}
            Some(Come::Switch(sw, ..)) => {
                let mut ways: Vec<Route> = sw.routes().map(|w| w.0).collect();
                ways.retain(|&w| {
                    let seg = d.track.segment_by_id(sw.branch(w).unwrap()).unwrap();
                    let (to, s) = d.ways.place_on(seg, seg.s_start()).unwrap();
                    ahead.net().leads_out(to, s)
                });
                let straight = ways.contains(&Route::Straight) && r.unit() >= lean;
                let aside: Vec<Route> = (ways.iter().copied())
                    .filter(|w| *w != Route::Straight)
                    .collect();
                let way = if straight || aside.is_empty() {
                    Route::Straight
                } else {
                    aside[r.below(aside.len() as u64) as usize]
                };
                assert!(d.take(&sw, way));
            }
            Some(come) => {
                println!("the track ends: {come:?} after {:.0} m", d.s);
                break;
            }
        }
        ridden += d.passed[seen..].iter().map(|p| p.time).sum::<f64>();
        seen = d.passed.len();
        while clock.now - start - waited < ridden {
            clock.tick(&ahead);
            clock.there(&ahead.ride(&d.ways, &d.track, d.s).0);
        }
    }
    for (id, from) in &clock.begun {
        let at = |t: Option<&f64>| t.map_or("-".into(), |t| format!("{:.1}", t - start));
        let (to, came) = (clock.done.get(id), came.get(id));
        let kind = kinds.get(id);
        println!(
            "# {id:?} {kind:?} {} {} {}",
            at(Some(from)),
            at(to),
            at(came)
        );
    }
    println!(
        "{:.0} s of the ride's clock took {:.0} s; {} jobs broken off; threads at work: {:.1}",
        clock.now - start,
        real.elapsed().as_secs_f64(),
        ahead.digger().given_up(),
        (ahead.digger().crew().worked() - there) / real.elapsed().as_secs_f64()
    );
    spare.sort_by(f64::total_cmp);
    println!(
        "mine {seed}: {:.1} km, {} places, the least spare {:.0} s, the middle {:.0} s, waited {waited:.0} s; {:?}; wrong: {:?}",
        d.s / 1000.0,
        spare.len(),
        spare.first().unwrap_or(&f64::NAN),
        spare.get(spare.len() / 2).unwrap_or(&f64::NAN),
        d.joints,
        ahead.wrong
    );
}
