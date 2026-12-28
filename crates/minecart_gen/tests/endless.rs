//! The ride without an end as the game plays it (round `mine-5`).

use std::collections::BTreeSet;
use std::sync::Arc;

use minecart_gen::hands::Crew;
use minecart_gen::mine::dress::Dress;
use minecart_gen::mine::endless::{Endless, BEFORE};
use minecart_gen::mine::joined::Joined;
use minecart_gen::mine::net::Rail;
use minecart_gen::mine::rock::{drawn_in, small_blocks, Blocks, Digging, Drawn, Key, Look, Rock};
use minecart_gen::mine::start::{led_in, FIRST};
use minecart_gen::mine::{Dug, Id, Places, Settings};
use minecart_gen::rng::Rng;
use minecart_gen::track::Track;

/// Rides a mine without rock, a choice of its own at every switch: into every way there is, dead
/// ends too. Says where it came by, and whether it ended at a buffer stop.
fn ride(mine: &mut Endless, luck: u64, far: f64) -> (Vec<Rail>, bool) {
    let mut r = Rng::from_key(luck);
    leaning(mine, || r.range(-1.0, 1.0), far)
}

/// The same with what is leaned at each switch.
fn leaning(mine: &mut Endless, mut lean: impl FnMut() -> f64, far: f64) -> (Vec<Rail>, bool) {
    let mut track = Track::new();
    let (mut s, mut been) = (20.0, Vec::new());
    // (No rock: a place is there with its lines.)
    while mine.start().is_none() {
        mine.dig(&track, s);
        mine.ahead().digger().wait();
    }
    loop {
        mine.maintain(&mut track, s, 0.0);
        mine.dig(&track, s);
        while let Some(id) = {
            let known: BTreeSet<Id> = mine.ahead().places().map(|p| p.0).collect();
            mine.late(&track, s, |id| known.contains(&id))
        } {
            assert!(
                !mine.ahead().wrong.keys().any(|j| j.place() == id),
                "{id:?}"
            );
            mine.ahead().digger().wait();
            mine.dig(&track, s);
            mine.maintain(&mut track, s, 0.0);
        }
        let seg = track.segment_at(s).expect("track under the cart");
        if seg.hazards.iter().any(|h| {
            matches!(h.kind, minecart_gen::track::HazardKind::Block { .. }) && h.s0 < s + 10.0
        }) {
            return (been, true);
        }
        let (rail, _) = mine.place(&track, s).unwrap_or_else(|| {
            let w = mine.ways().unwrap();
            w.place_on(seg, s).expect("a line under it")
        });
        if been.last() != Some(&rail) {
            been.push(rail);
        }
        if s > far {
            return (been, false);
        }
        if let Some(sw) = track.next_switch().copied().filter(|x| x.frog_s < s + 5.0) {
            assert!(mine.choose(&mut track, sw.id, lean(), 0.33).is_some());
        }
        s += 4.0;
        mine.drop_before(&mut track, s - 120.0);
    }
}

fn mine(seed: u64) -> Endless {
    Endless::new(seed, None, Crew::new(2, || {}), None)
}

/// A dead end can be ridden into, and its buffer stop is there.
#[test]
fn a_dead_end_can_be_taken() {
    let mut mine = mine(108);
    assert!(leaning(&mut mine, || 1.0, 600.0).1, "no stop to the right");
    assert!(!leaning(&mut mine, || 0.0, 600.0).1, "a stop on the way on");
}

/// Every mine can be ridden on and on, whatever is chosen; the same seed and the same choices
/// are the same ride, begun again in the same mine or in a new one, and another seed is another.
#[test]
fn a_seed_is_a_mine_and_a_retry_rides_it_again() {
    // (Beside each other: every mine is ridden alone.)
    let stops: usize = std::thread::scope(|scope| {
        let all = [1, 2, 3, 4].map(|seed| {
            scope.spawn(move || {
                let mut one = mine(seed);
                let (first, stopped) = ride(&mut one, seed, 2000.0);
                let again = ride(&mut one, seed, 2000.0).0;
                assert_eq!(again, first, "mine {seed}, begun again");
                let anew = ride(&mut mine(seed), seed, 2000.0).0;
                assert_eq!(anew, first, "mine {seed}, anew");
                // Another way through the same mine: a place it came to is the one that is
                // there for whoever asks for it alone.
                let mut two = mine(seed);
                let other = ride(&mut two, 100 + seed, 2000.0);
                let places = Places::new(seed);
                for (id, place) in two.ahead().places().take(2) {
                    let own = places.dig(id, &Settings::default());
                    let own = if id == FIRST { led_in(own) } else { own };
                    assert_eq!(format!("{own:?}"), format!("{:?}", place.dug), "{id:?}");
                }
                for m in [&one, &two] {
                    assert!(m.ahead().wrong.is_empty(), "{:?}", m.ahead().wrong);
                }
                usize::from(stopped) + usize::from(other.1)
            })
        });
        all.into_iter().map(|t| t.join().expect("a ride")).sum()
    });
    println!("{stops} of 8 rides ended at a buffer stop");
    // Another seed is another mine.
    let lies = |seed: u64| {
        let mut m = mine(seed);
        while m.start().is_none() {
            m.ahead().digger().wait();
            m.dig(&Track::new(), 0.0);
        }
        let (id, line) = m.start().unwrap();
        m.ahead().place(id).unwrap().dug.lines[line].start.pos
    };
    assert_ne!(lies(1), lies(2));
}

/// Before a ride only what it waits for is dug, so that all threads are at that; what an earlier
/// ride had dug farther off is still there when it begins again.
#[test]
fn before_a_ride_only_what_it_waits_for_is_dug() {
    let mut m = mine(7);
    let none = Track::new();
    // (Twice nothing to do: a step that takes in the first place asks for nothing yet.)
    let settle = |m: &mut Endless, track: &Track| {
        let mut idle = 0;
        while idle < 2 {
            m.dig(track, 0.0);
            idle = if m.ahead().digger().is_idle() {
                idle + 1
            } else {
                0
            };
            m.ahead().digger().wait();
        }
    };
    let there = |m: &Endless| -> BTreeSet<Id> { m.ahead().places().map(|p| p.0).collect() };
    settle(&mut m, &none);
    let near: BTreeSet<Id> = (m.near(&none, 0.0, BEFORE).iter()).map(|w| w.id).collect();
    assert!(near.len() > 1, "a mine with more than one place near by");
    assert_eq!(there(&m), near);
    // A ride has begun: farther ones come too, and stay when it begins again.
    let mut track = Track::new();
    m.maintain(&mut track, 0.0, 0.0);
    settle(&mut m, &track);
    let ridden = there(&m);
    assert!(ridden.len() > near.len() && ridden.is_superset(&near));
    settle(&mut m, &none);
    assert_eq!(there(&m), ridden);
}

fn small(rock: &Arc<Rock>) -> Blocks {
    small_blocks(&rock.ways, |n| {
        Dress::of(rock, n, (0.0, rock.ways[n].len()))
    })
}

/// Two places with a door between them, each drawn alone, and together only what both have a say
/// in, are the rock that is drawn of both at once.
#[test]
fn a_door_is_drawn_of_both_places() {
    let (seed, ids) = (8, [(2, 2, 1), (2, 1, 2)]);
    let places = Places::new(seed);
    let digging = Digging::default();
    let rocks = ids.map(|id: Id| {
        let dug: Dug = places.dig(id, &Settings::default());
        Arc::new(Rock::new(&places, &dug, &digging, Look::of(seed, id)))
    });
    let smalls = [0, 1].map(|k| small(&rocks[k]));
    let touched = [0, 1].map(|k| rocks[k].touched(&smalls[k]));
    let both: BTreeSet<Key> = touched[0].intersection(&touched[1]).copied().collect();
    let all: Blocks = smalls.iter().flatten().copied().collect();
    let joined = Joined::of(rocks.to_vec());
    let mut parts: Vec<Drawn> = drawn_in(&joined, &both, &all);
    for k in 0..2 {
        let own: BTreeSet<Key> = touched[k].difference(&both).copied().collect();
        parts.extend(drawn_in(&*rocks[k], &own, &smalls[k]));
    }
    let whole = joined.drawn(|_| {});
    let faces = |all: &[Drawn]| {
        let mut out: Vec<[i64; 3]> = (all.iter().flat_map(|d| d.faces()))
            .map(|t| {
                ((t[0] + t[1] + t[2]) * 100.0)
                    .round()
                    .as_i64vec3()
                    .to_array()
            })
            .collect();
        out.sort_unstable();
        out
    };
    let (parts, whole) = (faces(&parts), faces(&whole));
    println!(
        "{} chunks of {} and {} drawn of both; {} faces",
        both.len(),
        touched[0].len(),
        touched[1].len(),
        whole.len()
    );
    assert!(!both.is_empty());
    assert!(parts == whole, "{} faces, not {}", parts.len(), whole.len());
}
