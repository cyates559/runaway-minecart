//! No end (round `mine-5`): a driver rides on and on through places dug ahead of it on spare
//! threads and let go behind it. The track goes on, nothing jumps at a door, what is held stays
//! level, and a place is the same whoever comes to it, when, and by which way.
//!
//! Every test is a process of its own and they run side by side; few threads each.

use std::collections::BTreeMap;
use std::sync::Arc;

use minecart_gen::hands::Crew;
use minecart_gen::mine::ahead::{next, wants, Ahead, Digger, Done, Job, Reach, Task, Want};
use minecart_gen::mine::drive::{plans, Come, Drive};
use minecart_gen::mine::net::{Net, Rail};
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{Dug, End, Id, Line, Places, Settings};
use minecart_gen::rng::Rng;
use minecart_gen::track::{Frame, Piece, Route};

/// Fewer ways looked at than the game does, by the same rules (as in `tests/net.rs`).
fn quick() -> Settings {
    Settings {
        tries: 2000,
        keep: 4,
        rounds: 2,
        ..Settings::default()
    }
}

/// A number over a text (FNV-1a); numbers are written with every digit they have.
fn mark(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}
fn lines_mark(dug: &Dug) -> u64 {
    mark(&format!(
        "{:?}{:?}{:?}{:?}{:?}",
        dug.doors, dug.lines, dug.lanes, dug.stops, dug.unserved
    ))
}
fn rock_mark(rock: &Rock) -> u64 {
    mark(&format!("{:?}{:?}", rock.lumps.solid, rock.held))
}

/// What one ride found: a mark for every place it was given, and the rails at every switch it
/// came to, by where on the real track that was.
#[derive(Default)]
struct Ridden {
    marks: BTreeMap<Id, u64>,
    spots: BTreeMap<(Rail, u64), (f64, Frame)>,
    metres: f64,
    /// The most places there were at once, in each kilometre.
    held: Vec<usize>,
}

/// Rides `km` from a line of a place, the same for every `luck`, by which it then chooses.
fn ride(seed: u64, first: Id, luck: u64, km: f64, threads: usize) -> Ridden {
    let reach = Reach {
        lines: 900.0,
        rock: 0.0,
    };
    let mut ahead = Ahead::new(seed, quick(), None, reach, Crew::new(threads, || {}));
    let mut out = Ridden::default();
    let look = |ahead: &Ahead, new: Vec<Job>, out: &mut Ridden| {
        for job in new {
            let dug = &ahead.place(job.place()).expect("it is there").dug;
            let now = lines_mark(dug);
            let was = *out.marks.entry(dug.id).or_insert(now);
            assert_eq!(was, now, "{:?} came out differently", dug.id);
        }
    };
    ahead.begin(first);
    ahead.digger().wait();
    let new = ahead.take();
    look(&ahead, new, &mut out);
    let starts = ahead.net().starts();
    let from = starts[Rng::new(seed, 0, 61).below(starts.len() as u64) as usize];
    let mut r = Rng::new(seed, luck, 62);
    let mut d = Drive::new(ahead.net(), from, 0.0, 18.0).expect("a line to begin with");
    while d.s < km * 1000.0 {
        let (new, _) = ahead.ride(&d.ways, &d.track, d.s);
        look(&ahead, new, &mut out);
        // (This driver rides far faster than a cart and waits at every door for the digging.)
        // (Track laid to the end of a dead end choice stops at no door. This driver takes none:
        // whoever comes to an end of the track all the same panics below.)
        while (d.ways.held(ahead.net()).iter()).any(|(_, door)| {
            let Some(door) = *door else { return false };
            assert!(ahead.wrong.is_empty(), "{:?}", ahead.wrong);
            let known = ahead.net().knows(door.lower);
            let on = ahead.net().behind(&door).is_some();
            assert!(on || !known, "no line behind {door:?}, {:.0} m on", d.s);
            !known
        }) {
            assert!(
                !ahead.digger().is_idle(),
                "nobody digs what is needed: {:?} at {:.0} m",
                d.ways.held(ahead.net()),
                d.s
            );
            ahead.digger().wait();
            let (new, _) = ahead.ride(&d.ways, &d.track, d.s);
            look(&ahead, new, &mut out);
        }
        let thousand = (d.s / 1000.0) as usize;
        out.held.resize(out.held.len().max(thousand + 1), 0);
        out.held[thousand] = out.held[thousand].max(ahead.places().count());
        match d.step(ahead.net()) {
            None => {}
            Some(Come::Switch(sw, rail, at)) => {
                let now = (d.s, d.track.eval(d.s).unwrap());
                out.spots.insert((rail, (at * 1000.0).round() as u64), now);
                let mut ways: Vec<Route> = sw.routes().map(|w| w.0).collect();
                // (Nobody goes on where a closed lane stops them.)
                ways.retain(|&w| {
                    let seg = d.track.segment_by_id(sw.branch(w).unwrap()).unwrap();
                    let (to, s) = d.ways.place_on(seg, seg.s_start()).unwrap();
                    ahead.net().leads_out(to, s)
                });
                assert!(!ways.is_empty(), "only closed lanes at {:.0} m", d.s);
                assert!(d.take(&sw, ways[r.below(ways.len() as u64) as usize]));
            }
            // (The laid track is looked at above, so the cart itself never stands at a door.)
            Some(come) => panic!("{come:?} after {:.0} m", d.s),
        }
    }
    let j = d.joints;
    assert!(
        j.apart < 0.005 && j.heading < 1e-4 && j.upright < 1e-4,
        "{j:?}"
    );
    assert!(
        ahead.place(first).is_none(),
        "the first place is still held"
    );
    out.metres = d.s;
    out
}

/// Rides through one mine that begin on one line and choose differently, each on another number
/// of spare threads: every place that several were given is the same place, and a spot several
/// came to is the same spot. Returns how many places and spots that were, and at how many of
/// the spots the rides had come by ways of different length.
fn one_mine(seed: u64, first: Id, km: f64, rides: u64) -> [usize; 3] {
    let all: Vec<Ridden> = std::thread::scope(|s| {
        let go = |n| s.spawn(move || ride(seed, first, n, km, 1 + 2 * (n as usize % 2)));
        let work: Vec<_> = (0..rides).map(go).collect();
        work.into_iter().map(|w| w.join().unwrap()).collect()
    });
    let mut met = [0; 3];
    for (n, a) in all.iter().enumerate() {
        for b in &all[n + 1..] {
            for (id, m) in &a.marks {
                if let Some(n) = b.marks.get(id) {
                    assert_eq!(m, n, "place {id:?} is not the same on two rides");
                    met[0] += 1;
                }
            }
            for (at, (s, f)) in &a.spots {
                if let Some((t, g)) = b.spots.get(at) {
                    let off = [f.pos - g.pos, f.tangent - g.tangent, f.up - g.up];
                    let off = off.map(|v| v.length());
                    assert!(off.iter().all(|o| *o < 1e-5), "{at:?}: {off:?}");
                    met[1] += 1;
                    met[2] += usize::from((s - t).abs() > 1.0);
                }
            }
        }
    }
    println!(
        "mine {seed}: {rides} rides, {:.1} km, {} places; met: {} places, {} switches, {} of them \
         by ways of different length; held at most, km by km: {:?}",
        all.iter().map(|r| r.metres).sum::<f64>() / 1000.0,
        all.iter().map(|r| r.marks.len()).sum::<usize>(),
        met[0],
        met[1],
        met[2],
        all.iter().map(|r| &r.held).collect::<Vec<_>>()
    );
    for held in all.iter().map(|r| &r.held) {
        assert!(held.iter().all(|h| *h <= 20), "too many held: {held:?}");
    }
    met
}

/// Many mines, ten kilometres and more, by hand (`notes/rounds/mine-5.md`): `MINES=1-25 KM=10`.
#[test]
#[ignore = "takes long"]
fn many_mines_have_no_end() {
    let var = |name: &str, or: &str| std::env::var(name).unwrap_or(or.into());
    let mines = var("MINES", "1-4");
    let (a, b) = mines.split_once('-').expect("MINES=1-25");
    let km: f64 = var("KM", "10").parse().unwrap();
    let (mut met, mut wrong) = ([0; 3], 0);
    for seed in a.parse::<u64>().unwrap()..=b.parse().unwrap() {
        let first = (seed as i64 % 5, seed as i64 / 5 % 5, 1);
        match std::panic::catch_unwind(|| one_mine(seed, first, km, 2)) {
            Ok(m) => (0..3).for_each(|i| met[i] += m[i]),
            Err(_) => {
                println!("mine {seed}: WRONG");
                wrong += 1;
            }
        }
    }
    println!("all: met {met:?}, {wrong} mines wrong");
    assert_eq!(wrong, 0);
}

#[test]
fn a_ride_goes_on_and_on_mine_1() {
    let met = one_mine(1, (1, 0, 1), 2.0, 2);
    assert!(met[0] > 1 && met[1] > 0, "{met:?}");
}
#[test]
fn a_ride_goes_on_and_on_mine_106() {
    let met = one_mine(106, (0, 0, 1), 2.0, 2);
    assert!(met[0] > 1 && met[1] > 0, "{met:?}");
}

/// A net of one place, for the rules alone.
fn one() -> (Net, Dug) {
    let dug = Places::new(8).dig((2, 2, 1), &quick());
    (Net::of([&dug]).unwrap(), dug)
}

/// The nearest place first, each once, by the shortest way: as `Net::unknown` finds the doors.
#[test]
fn the_nearest_place_is_wanted_first() {
    let (net, dug) = one();
    let mut some = 0;
    for from in net.starts() {
        let all = wants(&net, from, 0.0, 5000.0);
        assert_eq!(
            all[0],
            Want {
                id: dug.id,
                off: 0.0
            }
        );
        assert!(all.windows(2).all(|w| w[0].off <= w[1].off));
        let doors = net.unknown(from, 0.0, 5000.0);
        let mut nearest: BTreeMap<Id, f64> = BTreeMap::new();
        for (off, door) in doors {
            let least = nearest.entry(door.lower).or_insert(off);
            *least = least.min(off);
        }
        assert_eq!(all.len(), nearest.len() + 1);
        for w in &all[1..] {
            assert!((nearest[&w.id] - w.off).abs() < 1e-6, "{w:?}");
            some += 1;
        }
        let near = wants(&net, from, 0.0, all[1].off - 1.0);
        assert_eq!(near.len(), 1, "a place out of reach is wanted");
    }
    assert!(some > 2);
}

/// A place that has no line behind the door the track comes to is wanted all the same, once it is
/// known: let go, it would be dug again for ever (mine 4 of `many_mines_have_no_end`).
#[test]
fn a_place_with_nothing_behind_the_door_stays() {
    let (mut net, dug) = one();
    let from = net.starts()[0];
    let next = wants(&net, from, 0.0, 5000.0)[1];
    let bare = Dug {
        id: next.id,
        doors: Vec::new(),
        lines: Vec::new(),
        lanes: Vec::new(),
        stops: Vec::new(),
        dead: Vec::new(),
        in_way: Vec::new(),
        ..dug
    };
    net.add(&bare).unwrap();
    assert!(net.knows(next.id));
    assert_eq!(wants(&net, from, 0.0, 5000.0)[1], next);
}

/// A line that leaves another a third of a millimetre before a bend's end leaves it at the end:
/// the net refused such a place (mine 23, place (1, 5, 10), with few tries). A centimetre into the
/// bend it is still refused.
#[test]
fn a_switch_a_hair_inside_a_bend_stands_at_its_end() {
    let (_, dug) = one();
    // Where a straight follows a bend, on a line that others leave.
    let end = |l: &Line| {
        let ends = l.pieces.iter().scan(0.0, |s, p| {
            *s += p.len();
            Some(*s)
        });
        let next = l.pieces.iter().skip(1).map(Piece::turns);
        let turns = l.pieces.iter().map(Piece::turns).zip(next);
        ends.zip(turns)
            .find(|(_, t)| *t == (true, false))
            .map(|x| x.0)
    };
    let mut tried = 0;
    for (n, l) in dug.lines.iter().enumerate() {
        let End::On(m, _) = l.from else { continue };
        let Some(at) = end(&dug.lines[m]) else {
            continue;
        };
        let with = |s: f64| {
            let mut dug = dug.clone();
            dug.lines[n].from = End::On(m, s);
            Net::of([&dug])
        };
        // (Its own side may be taken there, by another line: not what is asked here.)
        let Ok(net) = with(at) else { continue };
        let there = |net: &Net| net.line((dug.id, m)).unwrap().splits.clone();
        let near = with(at - 0.0003).expect("a hair before the end");
        let (a, b) = (there(&net), there(&near));
        assert!(a
            .iter()
            .zip(&b)
            .all(|(a, b)| (a.at - b.at).abs() < 1e-6 && a.ways == b.ways));
        assert_eq!(a.len(), b.len());
        assert!(with(at - 0.01).is_err(), "a switch in a bend");
        tried += 1;
    }
    assert!(tried > 0);
}

/// The place itself: its lines are a net, and every way out of its switches fits.
#[test]
fn the_place_with_a_switch_a_hair_inside_a_bend_is_ridden() {
    let set = Settings {
        tries: 4000,
        keep: 8,
        ..quick()
    };
    let dug = Places::new(23).dig((1, 5, 10), &set);
    let net = Net::of([&dug]).expect("a net");
    let mut joints = 0;
    for (from, plan) in plans(&net, &net.starts()).into_values() {
        let mut d = Drive::new(&net, from, 0.0, 18.0).unwrap();
        d.follow(&net, &plan, f64::INFINITY);
        let j = d.joints;
        assert!(
            j.apart < 0.005 && j.heading < 1e-4 && j.upright < 1e-4,
            "{j:?}"
        );
        joints += j.seen;
    }
    assert!(joints > 0);
}

/// Lines before rock, rock only where the lines are and in reach.
#[test]
fn lines_come_first_then_the_nearest_rock() {
    let want = |x: i64, off: f64| Want { id: (x, 0, 1), off };
    let all = [
        want(0, 0.0),
        want(1, 200.0),
        want(2, 500.0),
        want(3, 800.0),
        want(4, 2000.0),
    ];
    let reach = Reach {
        lines: 1000.0,
        rock: 600.0,
    };
    let jobs = next(&all, &reach, |id| id.0 < 3, |id| id.0 == 0);
    let id = |x| (x, 0, 1);
    assert_eq!(
        jobs,
        [Job::Lines(id(3)), Job::Rock(id(1)), Job::Rock(id(2))]
    );
}

/// What a place can be ridden without for a while does not hold it up: it is there first, and
/// that is done after it, or never if nobody can come to the place any more.
#[test]
fn a_place_is_there_before_what_is_done_later() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc::channel;
    // (Mine 5's tunnel ground: the quickest rock.)
    let (seed, id) = (5, (0, 3, 3));
    let digging = Digging {
        rounds: 1,
        ..Digging::default()
    };
    let few = Settings {
        split_every: 700.0,
        ..quick()
    };
    let dug = Arc::new(Places::new(seed).dig(id, &few));
    for wanted in [true, false] {
        let digger = Digger::new(seed, few, digging, Crew::new(2, || {}));
        let (go, wait) = channel::<()>();
        let wait = Arc::new(std::sync::Mutex::new(wait));
        let rows = Arc::new(AtomicUsize::new(0));
        let count = rows.clone();
        digger.also(Arc::new(move |_, _| {
            let (wait, count) = (wait.clone(), count.clone());
            Some(Box::new(move || {
                wait.lock().unwrap().recv().unwrap();
                minecart_gen::hands::par_rows(9, |_| count.fetch_add(1, Ordering::Relaxed));
            }))
        }));
        let want = [Want { id, off: 100.0 }];
        digger.ask([Task::Rock(dug.clone())], &want);
        digger.wait();
        let done = digger.take();
        assert!(matches!(&done[..], [Done::Rock(got, _)] if *got == id));
        assert_eq!(digger.load(), (1, 0), "something is still to be done");
        assert_eq!(rows.load(Ordering::Relaxed), 0);
        digger.ask([], if wanted { &want } else { &[] });
        go.send(()).unwrap();
        digger.wait();
        assert!(digger.is_idle(), "it went wrong");
        assert_eq!(rows.load(Ordering::Relaxed), if wanted { 9 } else { 0 });
        let later: Vec<bool> = digger.went().iter().map(|w| w.later).collect();
        assert_eq!(
            later,
            if wanted {
                vec![false, true]
            } else {
                vec![false]
            }
        );
    }
}

/// The digger hands over the same place, lines and rock, as one that is dug by itself on every
/// core; and what was asked for and not begun is dropped when nobody wants it any more.
#[test]
fn a_place_is_the_same_on_a_spare_thread() {
    // (Mine 5's tunnel ground: the quickest rock.)
    let (seed, id) = (5, (0, 3, 3));
    let digging = Digging {
        rounds: 1,
        ..Digging::default()
    };
    let few = Settings {
        split_every: 700.0,
        ..quick()
    };
    // (Both at the same time: the rock takes long.)
    let by_itself = std::thread::spawn(move || {
        let places = Places::new(seed);
        let own = places.dig(id, &few);
        let rock = Rock::new(&places, &own, &digging, Look::of(seed, id));
        (lines_mark(&own), rock_mark(&rock))
    });

    let digger = Digger::new(seed, few, digging, Crew::new(1, || {}));
    let near = |x: i64| Want {
        id: (x, 3, 3),
        off: 100.0 * x as f64,
    };
    let all: Vec<Want> = (0..4).map(near).collect();
    digger.ask([Task::Lines(id)], &all);
    digger.wait();
    let mut done = digger.take();
    let Some(Done::Lines(dug)) = done.pop() else {
        panic!("no lines");
    };
    let its_lines = lines_mark(&dug);
    digger.ask([Task::Rock(Arc::clone(&dug))], &all);
    while digger.load().0 == 0 {
        std::thread::yield_now();
    }
    // Asked for again while it is being dug: not dug twice. The others are not wanted after all.
    let other: Vec<Task> = (1..4).map(|x| Task::Lines((x, 3, 3))).collect();
    digger.ask(
        [Task::Rock(Arc::clone(&dug))].into_iter().chain(other),
        &all,
    );
    assert_eq!(digger.load(), (1, 3));
    digger.ask([Task::Rock(dug)], &all);
    assert_eq!(digger.load(), (1, 0));
    digger.wait();
    let done = digger.take();
    let [Done::Rock(got, there)] = &done[..] else {
        panic!("{} things done", done.len());
    };
    assert_eq!(*got, id);
    let alone = (its_lines, rock_mark(there));
    assert_eq!(by_itself.join().unwrap(), alone);
    assert_eq!(digger.load(), (0, 0));

    // And by five together.
    let digger = Digger::new(seed, few, digging, Crew::new(5, || {}));
    let mut task = Task::Lines(id);
    for _ in 0..2 {
        digger.ask([task.clone()], &all);
        digger.wait();
        match digger.take().pop() {
            Some(Done::Lines(dug)) => task = Task::Rock(dug),
            Some(Done::Rock(_, rock)) => assert_eq!(rock_mark(&rock), alone.1),
            _ => panic!("nothing done"),
        }
    }
    assert!(matches!(task, Task::Rock(_)));
}
