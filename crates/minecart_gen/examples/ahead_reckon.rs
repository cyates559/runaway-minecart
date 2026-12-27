//! How far ahead of the cart places must be dug (round `mine-5`, step 1): rides by chance over
//! the net of many mines, by the clock, with the digging counted by a table of measured times
//! and nothing really dug but the lines (with few tries). `notes/rounds/mine-5.md` has the
//! findings.
//!
//! ```text
//! cargo run --release -p minecart_gen --example ahead_reckon -- [--mines 100] [--minutes 5]
//!     [--threads 4] [--seed 1] [--only reach|rule|pc|game|threads|start|shown|ideas|team|pcs|crew|far]
//!     [--times mixed|gaia|now|then|aim]
//! cargo run --release -p minecart_gen --example ahead_reckon -- --blind 1000
//!     [--game 1]
//! ```
//!
//! `--times mixed`, for `--only crew`, goes by the times of 2026-12-26 with the mixed rock, the
//! rough tunnels and the quicker showing (pane `endless-2`). `--times gaia`, which `--only shown` needs, goes by the times of 2026-12-26 on Gaia
//! (`ahead_cost`), `then` by the times before the passages of `mine-passages`, which made the rock
//! three times as dear, `aim` by what `mine-chores` works towards.
//!
//! A row a way of digging: the seconds a place was ready before the cart came to its door, how
//! many came too late, how many were dug for nothing, how many are held at once.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use minecart_gen::mine::ahead::{next, wants, Job, Reach};
use minecart_gen::mine::net::{Net, Onward, Rail};
use minecart_gen::mine::{grade_at, Dug, Id, Kind, Places, Settings};
use minecart_gen::rng::{hash3, Rng};
use minecart_gen::track::SpeedModel;

fn text(name: &str) -> Option<String> {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1)
}
fn num(name: &str, or: f64) -> f64 {
    text(name).and_then(|v| v.parse().ok()).unwrap_or(or)
}

include!("ahead_times.in");

/// Seconds one thread takes for a place: its lines, its rock, and what is needed to show it. A measured place of the
/// same kind, drawn by the place.
fn cost(seed: u64, id: Id, kind: Kind) -> (f64, f64, f64) {
    let h = hash3(seed, hash3(id.0 as u64, id.1 as u64, id.2 as u64), 77);
    let gaia = match text("times").as_deref() {
        Some("gaia") => Some(GAIA),
        Some("mixed") => Some(MIXED),
        _ => None,
    };
    if let Some(gaia) = gaia {
        let own = || gaia.iter().filter(|t| t.0 == kind);
        let t = own().nth((h % own().count() as u64) as usize);
        let t = t.expect("a measured place");
        // (`--big 0.05`: so many are three times as dear, more than any that was measured.)
        let by = if hash3(h, 5, 7) % 1000 < (1000.0 * num("big", 0.0)) as u64 {
            3.0
        } else {
            1.0
        };
        return (t.1, by * t.2, by * t.3);
    }
    // (The aim: 8 s in the middle and 25 at worst, lines and rock.)
    let (table, by) = match text("times").as_deref() {
        Some("then") => (TIMES, 1.0),
        Some("aim") => (TIMES, 0.7),
        _ => (NOW, 1.0),
    };
    let those: Vec<(f64, f64)> = (table.iter())
        .filter(|t| t.0 == kind)
        .map(|t| (by * t.1, by * t.2))
        .collect();
    let (a, b) = those[(h % those.len() as u64) as usize];
    (a, b, 0.0)
}

/// Of the work on a place, the share that only one thread can do (`ahead_cost --team`).
fn own_share() -> f64 {
    num("own", 0.05)
}

fn usual(depth: f64) -> f64 {
    let m = SpeedModel::default();
    let g = grade_at(depth).to_radians();
    ((m.gravity * g.sin() - m.c_rr * m.gravity * g.cos()) / m.c_drag).sqrt()
}

/// The places of one mine, each dug once.
struct Mine {
    places: Places,
    dug: BTreeMap<Id, Dug>,
}

impl Mine {
    fn get(&mut self, id: Id) -> &Dug {
        let set = Settings {
            tries: 4000,
            keep: 8,
            rounds: 2,
            ..Settings::default()
        };
        self.dug
            .entry(id)
            .or_insert_with(|| self.places.dig(id, &set))
    }
}

/// A stretch of a line as it is ridden: from when, on what, from which metre, how many, how fast.
struct Leg {
    t: f64,
    rail: Rail,
    at: f64,
    len: f64,
    v: f64,
}

/// A ride by chance: `lean` is how often a way to the side is taken at a switch.
fn path(
    mine: &mut Mine,
    seed: u64,
    first: Id,
    seconds: f64,
    lean: f64,
) -> Result<Vec<Leg>, String> {
    let mut net = Net::default();
    net.add(mine.get(first))?;
    let mut r = Rng::new(seed, 0, 51);
    let starts = net.starts();
    let mut rail = starts[r.below(starts.len() as u64) as usize];
    let (mut at, mut t) = (0.0, 0.0);
    let mut out = Vec::new();
    while t < seconds {
        let v = usual(-mine.places.cell(rail.0).c.y);
        let host = net.line(rail).expect("a known line").clone();
        let split = host.splits.get(host.first_after(at));
        let to = split.map_or(host.len, |x| x.at);
        out.push(Leg {
            t,
            rail,
            at,
            len: to - at,
            v,
        });
        t += (to - at) / v;
        at = to;
        if let Some(x) = split {
            let mut ways: Vec<(Rail, f64)> = vec![(rail, at)];
            ways.extend(x.ways.iter().map(|w| ((rail.0, w.1), 0.0)));
            ways.retain(|w| net.leads_out(w.0, w.1));
            // (The way straight on may be a closed lane.)
            let on = ways.first().is_some_and(|w| w.0 == rail);
            (rail, at) = match ways.len() {
                0 => return Err(format!("only closed lanes after {t:.0} s")),
                1 => ways[0],
                _ if on && r.unit() >= lean => ways[0],
                n if on => ways[1 + r.below(n as u64 - 1) as usize],
                n => ways[r.below(n as u64) as usize],
            };
            continue;
        }
        if let Onward::Door(d) = host.onward {
            if !net.knows(d.lower) {
                net.add(mine.get(d.lower))?;
            }
        }
        (rail, at) = net
            .onward(rail)
            .ok_or_else(|| format!("nothing goes on after {t:.0} s, at the end of {rail:?}"))?;
    }
    Ok(out)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Rule {
    Nearest,
    /// The places come to by doing nothing first.
    Straight,
    /// The deepest first.
    Down,
}

/// A way of digging.
#[derive(Clone, Copy, Debug)]
struct Way {
    reach: Reach,
    threads: usize,
    rule: Rule,
    /// Lines and rock in one go, so that nothing is known past a place until it is all there.
    whole: bool,
    /// How many times as long as on zeus a place takes, and seconds on top for its triangles.
    slow: f64,
    more: f64,
    /// How much of the measured time for showing a place is counted (`--times gaia`).
    shown: f64,
    /// Work on a place nobody can come to any more is broken off.
    stop: bool,
    /// What is needed to show a place is a step of its own, done only this near, metres.
    near: Option<f64>,
    /// Metres round the start that are dug before the ride begins.
    before: f64,
    /// All threads together, the nearest place first, as `hands::Crew` does it.
    crew: bool,
}

const WAY: Way = Way {
    reach: Reach {
        lines: 1800.0,
        rock: 1200.0,
    },
    threads: 2,
    rule: Rule::Nearest,
    whole: false,
    slow: 1.0,
    more: 0.0,
    shown: 0.0,
    stop: false,
    near: None,
    before: 600.0,
    crew: false,
};

#[derive(Default, Clone)]
struct Found {
    /// Seconds each place was ready before the cart came to its door.
    spare: Vec<f64>,
    /// The same with what the place is.
    kinds: Vec<(Kind, f64)>,
    /// Seconds the digging before the ride took.
    start: f64,
    dug: usize,
    /// Of those dug, how many were let go and never come to.
    nothing: usize,
    /// Places with rock held: seconds times places, and the most.
    held: f64,
    most: usize,
    /// Places known by their lines, the most.
    known: usize,
    seconds: f64,
    /// Seconds of work done for the ride, all threads.
    work: f64,
    /// A place no cart can ride.
    wrong: Option<String>,
}

fn reckon(mine: &mut Mine, seed: u64, path: &[Leg], way: &Way) -> Found {
    let mut out = Found::default();
    let mut net = Net::default();
    let first = path[0].rail.0;
    net.add(mine.get(first)).expect("the first place");
    let last = path.last().expect("a ride");
    let end = last.t + last.len / last.v;
    // When the cart comes to each place; how long it stays laid behind it.
    let mut comes: BTreeMap<Id, f64> = BTreeMap::new();
    for l in path {
        comes.entry(l.rail.0).or_insert(l.t);
    }
    let mut rock: BTreeSet<Id> = BTreeSet::from([first]);
    let mut lines: BTreeSet<Id> = BTreeSet::from([first]);
    // Places dug and not yet to be seen, and those that are being made so.
    let mut bare: BTreeSet<Id> = BTreeSet::new();
    let mut showing: BTreeSet<Id> = BTreeSet::new();
    let mut busy: Vec<(f64, Job)> = Vec::new();
    // What a crew has begun, and the seconds of one thread that are left of it.
    let mut doing: BTreeMap<Job, f64> = BTreeMap::new();
    // The clock, and how much of it went by before the ride.
    let (mut clock, mut riding) = (0.0_f64, false);
    const TICK: f64 = 0.5;
    // (Farther than is dug nobody can wait for.)
    let before = way.before.min(way.reach.rock);
    let mut leg = 0;
    loop {
        let t = if riding { clock - out.start } else { 0.0 };
        if t >= end {
            break;
        }
        assert!(riding || clock < 1000.0, "the ride never begins: {way:?}");
        while leg + 1 < path.len() && path[leg + 1].t <= t {
            leg += 1;
        }
        let l = &path[leg];
        let at = (l.at + (t - l.t) * l.v).min(l.at + l.len);
        busy.retain(|&(done, job)| {
            if done > clock {
                return true;
            }
            let id = job.place();
            if matches!(job, Job::Lines(_)) || way.whole {
                lines.insert(id);
                if let Err(e) = net.add(mine.get(id)) {
                    out.wrong.get_or_insert(e);
                }
            }
            if matches!(job, Job::Rock(_)) && way.near.is_some() && !showing.remove(&id) {
                bare.insert(id);
            } else if matches!(job, Job::Rock(_)) || way.whole {
                rock.insert(id);
                out.dug += 1;
                if let Some(c) = comes.get(&id) {
                    let had = c - (done - if riding { out.start } else { clock });
                    out.spare.push(had);
                    out.kinds.push((mine.get(id).kind, had));
                }
            }
            false
        });
        let far = way.reach.lines.max(way.reach.rock);
        let want = wants(&net, l.rail, at, far);
        // Behind the cart 150 m are kept.
        let mut keep: BTreeSet<Id> = want.iter().map(|w| w.id).collect();
        let near = |l: &&Leg| l.t <= t && l.t + l.len / l.v > t - 8.0;
        keep.extend(path.iter().filter(near).map(|l| l.rail.0));
        for id in lines.clone() {
            if !keep.contains(&id) {
                lines.remove(&id);
                net.forget(id);
                bare.remove(&id);
                if rock.remove(&id) && !comes.contains_key(&id) {
                    out.nothing += 1;
                }
            }
        }
        if way.stop {
            busy.retain(|b| {
                let on = keep.contains(&b.1.place());
                if !on {
                    out.work -= b.0 - clock;
                    showing.remove(&b.1.place());
                }
                on
            });
        }
        if !riding {
            let ready = |w: &minecart_gen::mine::ahead::Want| rock.contains(&w.id);
            riding = want.iter().filter(|w| w.off <= before).all(ready);
            out.start = clock;
        } else {
            out.held += TICK * rock.len() as f64;
            out.seconds += TICK;
        }
        out.most = out.most.max(rock.len());
        out.known = out.known.max(lines.len());
        if way.crew {
            doing.retain(|job, _| keep.contains(&job.place()));
            let mut jobs = next(
                &want,
                &way.reach,
                |id| lines.contains(&id),
                |id| rock.contains(&id),
            );
            jobs.retain(|j| !busy.iter().any(|b| b.1 == *j));
            let mut hands = way.threads as f64;
            for job in jobs {
                if hands < 0.05 {
                    break;
                }
                let id = job.place();
                let kind = mine.get(id).kind;
                let (a, b, c) = cost(seed, id, kind);
                // Seconds of one thread, and how many of them cannot be shared out.
                let (work, own) = match job {
                    Job::Lines(_) => (a, a),
                    Job::Rock(_) => {
                        let work = b + way.shown * c;
                        (work, own_share() * work)
                    }
                };
                let takes = own + (work - own) / hands.max(1.0);
                // (Less than a whole hand left over: so much the slower.)
                let at_it = (work / takes).min(hands);
                let left = doing.entry(job).or_insert(work);
                *left -= at_it * TICK / way.slow;
                hands -= at_it;
                out.work += at_it * TICK;
                if *left <= 0.0 {
                    doing.remove(&job);
                    busy.push((clock + TICK, job));
                }
            }
        } else if busy.len() < way.threads {
            let mut jobs = next(
                &want,
                &way.reach,
                |id| lines.contains(&id),
                |id| rock.contains(&id),
            );
            if let Some(near) = way.near {
                let far = |id: Id| want.iter().any(|w| w.id == id && w.off > near);
                jobs.retain(|j| !bare.contains(&j.place()) || !far(j.place()));
            }
            jobs.retain(|j| !busy.iter().any(|b| b.1 == *j));
            match way.rule {
                Rule::Nearest => {}
                Rule::Down => jobs.sort_by_key(|j| (matches!(j, Job::Rock(_)), -j.place().2)),
                Rule::Straight => {
                    let mut on = BTreeSet::new();
                    let mut rail = Some((l.rail, at));
                    while let Some((r, _)) = rail.filter(|r| on.len() < 12 || on.contains(&r.0 .0))
                    {
                        on.insert(r.0);
                        rail = net.onward(r);
                    }
                    jobs.sort_by_key(|j| (matches!(j, Job::Rock(_)), !on.contains(&j.place())));
                }
            }
            for job in jobs.into_iter().take(way.threads - busy.len()) {
                let id = job.place();
                let kind = mine.get(id).kind;
                let (a, b, c) = cost(seed, id, kind);
                let b = match way.near {
                    None => b + way.shown * c,
                    Some(_) if bare.remove(&id) => {
                        showing.insert(id);
                        way.shown * c
                    }
                    Some(_) => b,
                };
                let takes = way.slow
                    * match job {
                        _ if way.whole => a + b + way.more,
                        Job::Lines(_) => a,
                        Job::Rock(_) => b + way.more,
                    };
                out.work += takes;
                busy.push((clock + takes, job));
            }
        }
        clock += TICK;
    }
    // Places come to that were never ready.
    let never = comes.keys().filter(|id| **id != first).count();
    for _ in out.spare.len()..never {
        out.spare.push(-60.0);
    }
    out
}

fn at(v: &[f64], q: f64) -> f64 {
    let i = ((v.len() as f64 - 1.0).max(0.0) * q) as usize;
    v.get(i).copied().unwrap_or(f64::NAN)
}

fn ways() -> Vec<(String, Way)> {
    let mut out = Vec::new();
    let only = text("only");
    let on = |n: &str| only.as_deref().is_none_or(|o| o == n);
    if on("reach") {
        for threads in 1..=3 {
            for rock in [400.0, 600.0, 900.0, 1200.0, 1500.0] {
                let reach = Reach {
                    lines: rock + 600.0,
                    rock,
                };
                out.push((
                    format!("{threads} threads, rock {rock:.0} m ahead"),
                    Way {
                        reach,
                        threads,
                        ..WAY
                    },
                ));
            }
        }
    }
    if on("rule") {
        for threads in 1..=3 {
            for rule in [Rule::Nearest, Rule::Straight, Rule::Down] {
                out.push((
                    format!("{threads} threads, {rule:?} first"),
                    Way {
                        rule,
                        threads,
                        ..WAY
                    },
                ));
            }
            let reach = Reach {
                lines: 1200.0,
                rock: 1200.0,
            };
            out.push((
                format!("{threads} threads, lines and rock in one"),
                Way {
                    whole: true,
                    reach,
                    threads,
                    ..WAY
                },
            ));
        }
    }
    if on("pc") {
        for threads in 1..=3 {
            for slow in [0.75, 1.5, 2.0] {
                out.push((
                    format!("{threads} threads, {slow} times as long as on zeus"),
                    Way {
                        slow,
                        threads,
                        ..WAY
                    },
                ));
            }
            out.push((
                format!("{threads} threads, all triangles too (7 s)"),
                Way {
                    more: 7.0,
                    threads,
                    ..WAY
                },
            ));
        }
    }
    // (What is seen of a place, its meshes and the looks that find out what can be seen, takes 48
    // to 60 s in the game today: `notes/rounds/mine-3.md`.)
    if on("game") {
        for threads in [2, 3, 4, 6] {
            for more in [50.0, 25.0, 12.0] {
                out.push((
                    format!("{threads} threads, and {more:.0} s for what is seen"),
                    Way {
                        more,
                        threads,
                        ..WAY
                    },
                ));
            }
        }
    }
    if on("threads") {
        for rock in [1200.0, 1800.0] {
            for threads in [2, 3, 4, 6] {
                let reach = Reach {
                    lines: rock + 600.0,
                    rock,
                };
                out.push((
                    format!("{threads} threads, rock {rock:.0} m ahead"),
                    Way {
                        reach,
                        threads,
                        ..WAY
                    },
                ));
            }
        }
    }
    if only.as_deref() == Some("ideas") {
        let all = Way { shown: 1.0, ..WAY };
        let far = Reach {
            lines: 2400.0,
            rock: 1800.0,
        };
        for threads in [3, 4, 6] {
            let all = Way { threads, ..all };
            let ideas = [
                ("as it is", all),
                ("broken off", Way { stop: true, ..all }),
                (
                    "shown within 600 m",
                    Way {
                        near: Some(600.0),
                        ..all
                    },
                ),
                (
                    "both",
                    Way {
                        stop: true,
                        near: Some(600.0),
                        ..all
                    },
                ),
                (
                    "both, 1800 m, shown within 900",
                    Way {
                        stop: true,
                        near: Some(900.0),
                        reach: far,
                        ..all
                    },
                ),
                (
                    "both, showing it in half",
                    Way {
                        stop: true,
                        near: Some(600.0),
                        shown: 0.5,
                        ..all
                    },
                ),
                (
                    "the same, 1800 m, within 900",
                    Way {
                        stop: true,
                        near: Some(900.0),
                        reach: far,
                        shown: 0.5,
                        ..all
                    },
                ),
            ];
            let named = |(name, way): (&str, Way)| (format!("{threads} threads, {name}"), way);
            out.extend(ideas.into_iter().map(named));
        }
    }
    // The PC with nothing else to do (the heaviest places take 0.55 of the table's times then), as
    // busy as when the table was made, and one half as quick as that.
    if only.as_deref() == Some("pcs") {
        for (pc, slow) in [("quiet", 0.55), ("busy", 1.0), ("half as quick", 2.0)] {
            let own = Way {
                threads: 4,
                shown: 1.0,
                slow,
                ..WAY
            };
            let team = Way {
                threads: 1,
                slow: slow / 3.2,
                stop: true,
                ..own
            };
            let half = Way { shown: 0.5, ..team };
            let six = Way {
                slow: slow / 4.2,
                ..half
            };
            for (name, way) in [
                ("4, a place each", own),
                ("4 on one place", team),
                ("4 on one, showing in half", half),
                ("6 on one, showing in half", six),
            ] {
                out.push((format!("{pc}: {name}"), way));
            }
        }
    }
    // As it is built now: all threads together on the nearest places.
    // How far ahead a crew should dig when a place now and then is very big.
    if only.as_deref() == Some("far") {
        for (threads, slow) in [(10, 1.5), (6, 2.0)] {
            for rock in [900.0, 1200.0, 1500.0, 1800.0, 2200.0] {
                let way = Way {
                    crew: true,
                    threads,
                    shown: 1.0,
                    stop: true,
                    slow,
                    reach: Reach {
                        lines: rock + 600.0,
                        rock,
                    },
                    ..WAY
                };
                let name = format!("{threads} together, {slow} times as slow, {rock:.0} m");
                out.push((name, way));
            }
        }
    }
    if only.as_deref() == Some("crew") {
        // (A PC whose threads each take so many times as long as Gaia's with all twelve at work.)
        for slow in [1.0, 2.0, 3.0, 4.0] {
            for threads in [2, 4, 6, 8, 10, 12, 16] {
                let way = Way {
                    threads,
                    crew: true,
                    shown: 1.0,
                    stop: true,
                    slow,
                    ..WAY
                };
                out.push((format!("{threads} together, {slow} times as slow"), way));
            }
        }
    }
    // Several threads on one place at a time, the nearest: as if one thread did it so much
    // quicker, a fifth of what they do lost by sharing.
    if only.as_deref() == Some("team") {
        for team in [2.0, 3.0, 4.0, 6.0] {
            for (rock, shown) in [(1200.0, 1.0), (1800.0, 1.0), (1200.0, 0.5), (1800.0, 0.5)] {
                let way = Way {
                    threads: 1,
                    slow: 1.0 / (0.8 * team),
                    stop: true,
                    shown,
                    reach: Reach {
                        lines: rock + 600.0,
                        rock,
                    },
                    ..WAY
                };
                let name = format!("{team} on one place, {rock:.0} m, {shown} of showing");
                out.push((name, way));
            }
        }
    }
    if only.as_deref() == Some("shown") {
        for shown in [0.0, 1.0, 0.5, 0.25] {
            for threads in [2, 3, 4, 6] {
                for rock in [1200.0, 1800.0] {
                    let reach = Reach {
                        lines: rock + 600.0,
                        rock,
                    };
                    let name = format!("{threads} threads, {rock:.0} m, {shown} of showing it");
                    out.push((
                        name,
                        Way {
                            reach,
                            threads,
                            shown,
                            ..WAY
                        },
                    ));
                }
            }
        }
    }
    if on("start") {
        for before in [0.0, 900.0] {
            out.push((
                format!("2 threads, {before:.0} m dug before the start"),
                Way { before, ..WAY },
            ));
        }
    }
    out
}

/// How many places have a door in with no line behind it, by the settings of the rides here and
/// by the game's.
fn blind(n: usize) {
    let quick = Settings {
        tries: 4000,
        keep: 8,
        rounds: 2,
        ..Settings::default()
    };
    let job = AtomicUsize::new(0);
    /// The mine, the place, and its dead doors by both settings.
    type Dead = (u64, Id, Kind, usize, usize);
    let found: Mutex<Vec<Dead>> = Mutex::default();
    let refused: Mutex<Vec<String>> = Mutex::default();
    std::thread::scope(|s| {
        for _ in 0..num("threads", 4.0) as usize {
            s.spawn(|| loop {
                let i = job.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    return;
                }
                let k = i as i64;
                let (seed, id) = (
                    num("seed", 1.0) as u64 + i as u64 / 40,
                    (k % 5, k / 5 % 2, 1 + k / 10 % 4 * 2),
                );
                let no = |set: &Settings, name: &str| {
                    let t = Instant::now();
                    let d = Places::new(seed).dig(id, set);
                    if d.rounds > 2 * set.rounds {
                        let t = t.elapsed().as_secs_f64();
                        println!(
                            "  dug again: mine {seed}, {id:?}, {name}: {} rounds, {t:.1} s",
                            d.rounds
                        );
                    }
                    if let Err(e) = Net::of([&d]) {
                        let e = format!("mine {seed}, {:?}, {name}: {e}", d.kind);
                        refused.lock().unwrap().push(e);
                    }
                    (d.kind, d.unserved.iter().filter(|u| d.is_in(**u)).count())
                };
                let (kind, b) = no(&Settings::default(), "the game's");
                let a = if text("game").is_some() {
                    0
                } else {
                    no(&quick, "quick").1
                };
                if a + b > 0 {
                    found.lock().unwrap().push((seed, id, kind, a, b));
                }
            });
        }
    });
    let found = found.into_inner().unwrap();
    println!(
        "of {n} places {} have a door in with no line behind it by the quick settings, {} by the game's",
        found.iter().filter(|f| f.3 > 0).count(),
        found.iter().filter(|f| f.4 > 0).count()
    );
    found.iter().for_each(|f| println!("  {f:?}"));
    let refused = refused.into_inner().unwrap();
    println!("{} times a place no cart can ride", refused.len());
    refused.iter().for_each(|e| println!("  {e}"));
}

fn main() {
    if let Some(n) = text("blind").and_then(|v| v.parse().ok()) {
        return blind(n);
    }
    let clock = Instant::now();
    let (n, seed) = (num("mines", 100.0) as usize, num("seed", 1.0) as u64);
    let (seconds, lean) = (60.0 * num("minutes", 5.0), num("lean", 0.5));
    let ways = ways();
    let job = AtomicUsize::new(0);
    let all: Mutex<Vec<(u64, Vec<Found>)>> = Mutex::default();
    let failed: Mutex<Vec<String>> = Mutex::default();
    let blind = AtomicUsize::new(0);
    let known = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..num("threads", 4.0) as usize {
            s.spawn(|| loop {
                let i = job.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    return;
                }
                let seed = seed + i as u64;
                let mut mine = Mine {
                    places: Places::new(seed),
                    dug: BTreeMap::new(),
                };
                let first = (
                    seed as i64 % 5,
                    seed as i64 / 5 % 5,
                    num("from", 1.0) as i64,
                );
                match path(&mut mine, seed, first, seconds, lean) {
                    Err(e) => failed.lock().unwrap().push(format!("mine {seed}: {e}")),
                    Ok(path) => {
                        let found = ways.iter().map(|w| reckon(&mut mine, seed, &path, &w.1));
                        let found: Vec<Found> = found.collect();
                        if let Some(e) = found.iter().find_map(|f| f.wrong.clone()) {
                            failed
                                .lock()
                                .unwrap()
                                .push(format!("mine {seed}, a place in reach: {e}"));
                        }
                        all.lock().unwrap().push((seed, found));
                    }
                }
                known.fetch_add(mine.dug.len(), Ordering::Relaxed);
                eprintln!(
                    "mine {seed}: {} places, {:.0} s",
                    mine.dug.len(),
                    clock.elapsed().as_secs_f64()
                );
                let no = |d: &Dug| d.unserved.iter().filter(|u| d.is_in(**u)).count();
                blind.fetch_add(mine.dug.values().map(no).sum(), Ordering::Relaxed);
            });
        }
    });
    let all = all.into_inner().unwrap();
    println!(
        "{} rides of {:.0} minutes, {} places known, {} doors in with no line behind them; {:.0} s",
        all.len(),
        seconds / 60.0,
        known.into_inner(),
        blind.into_inner(),
        clock.elapsed().as_secs_f64()
    );
    for f in failed.into_inner().unwrap() {
        println!("  broke off: {f}");
    }
    println!(
        "{:44} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>8} {:>6} {:>6} {:>5}",
        "spare seconds:",
        "least",
        "1 %",
        "10 %",
        "middle",
        "late %",
        "<10 s%",
        "unused %",
        "held",
        "most",
        "load"
    );
    for (k, (name, way)) in ways.iter().enumerate() {
        let those: Vec<&Found> = all.iter().map(|x| &x.1[k]).collect();
        let mut spare: Vec<f64> = those.iter().flat_map(|f| f.spare.clone()).collect();
        spare.sort_by(f64::total_cmp);
        let share =
            |t: f64| 100.0 * spare.iter().filter(|s| **s < t).count() as f64 / spare.len() as f64;
        let sum = |f: &dyn Fn(&Found) -> f64| those.iter().map(|x| f(x)).sum::<f64>();
        let mut start: Vec<f64> = those.iter().map(|f| f.start).collect();
        start.sort_by(f64::total_cmp);
        println!(
            "{name:44} {:6.0} {:6.0} {:6.0} {:6.0} {:6.1} {:6.1} {:8.0} {:6.1} {:6} {:4.0}%  start {:.0} to {:.0} s, lines of {} known",
            at(&spare, 0.0), at(&spare, 0.01), at(&spare, 0.1), at(&spare, 0.5), share(0.0), share(10.0),
            100.0 * sum(&|f| f.nothing as f64) / sum(&|f| f.dug as f64),
            sum(&|f| f.held) / sum(&|f| f.seconds),
            those.iter().map(|f| f.most).max().unwrap_or(0),
            100.0 * sum(&|f| f.work) / way.threads as f64 / sum(&|f| f.seconds + f.start),
            at(&start, 0.5), at(&start, 1.0),
            those.iter().map(|f| f.known).max().unwrap_or(0),
        );
        for kind in [Kind::Cavern, Kind::Chasm, Kind::Shaft, Kind::Tunnels] {
            let all = those.iter().flat_map(|f| &f.kinds);
            let mut had: Vec<f64> = all.filter(|x| x.0 == kind).map(|x| x.1).collect();
            had.sort_by(f64::total_cmp);
            let late = had.iter().filter(|s| **s < 0.0).count();
            println!(
                "    {kind:?}: {} places, {late} late, least {:.0} s, middle {:.0} s",
                had.len(),
                at(&had, 0.0),
                at(&had, 0.5)
            );
        }
    }
}
