//! What the mine must not be able to do (round `track-rules`, the user, 2026-12-30): a first place
//! without a way in, and track that nothing can hold because it lies too close over itself.

use minecart_gen::choose::By;
use minecart_gen::hands::Crew;
use minecart_gen::mine::endless::Endless;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::start::{led_in, way_in, FIRST};
use minecart_gen::mine::{Id, Places, Settings};
use minecart_gen::track::Track;

/// Mine 261's first place is tall and narrow, with one way out 80 m under its ways in: until
/// 30 December 2026 no line was found there, and a ride would have waited for ever.
#[test]
fn a_tall_narrow_place_gets_a_line() {
    let dug = Places::new(261).dig(FIRST, &Settings::default());
    assert!(dug.unserved.iter().all(|&d| !dug.is_in(d)), "a dead door");
    assert!(way_in(&led_in(dug)).is_some());
}

/// Where the first place has no way in all the same, the ride begins in the next one that has,
/// and begins there again. (With so few ways looked at that it happens.)
#[test]
fn a_ride_begins_in_the_next_place_if_it_must() {
    let set = Settings {
        tries: 1,
        keep: 1,
        rounds: 1,
        ..Settings::default()
    };
    let begins = |seed: u64| {
        let mut mine = Endless::with(seed, set, None, Crew::new(2, || {}), None);
        while mine.start().is_none() {
            mine.ahead().digger().wait();
            mine.dig(&Track::new(), 0.0);
        }
        mine.start().expect("a way in")
    };
    let none = |seed: &u64| way_in(&led_in(Places::new(*seed).dig(FIRST, &set))).is_none();
    let seed = (1..60).find(none).expect("a mine without a way in");
    let (id, line) = begins(seed);
    println!("mine {seed} begins in {id:?}");
    assert!(id != FIRST && id.2 == FIRST.2);
    assert_eq!(begins(seed), (id, line));
}

/// Metres of a place's track that nothing holds, without the jumps' gaps.
fn unheld(seed: u64, id: Id) -> f64 {
    let places = Places::new(seed);
    let dug = places.dig(id, &Settings::default());
    let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
    let lines = rock.ways.iter().zip(&rock.held);
    let bad = lines.flat_map(|(w, held)| {
        let gap = |s: f64| w.is_bare(s);
        let bad = held.iter().filter(|h| h.by == By::Nothing);
        bad.filter(move |h| !gap(0.5 * (h.s0 + h.s1)))
            .map(|h| h.s1 - h.s0)
    });
    bad.sum()
}

/// Laps that lay too close for any timber (mine 87: 64 m of a spiral; mine 39: 100 m), and track
/// for which the rock had to come nearer once more (mine 33: 24 m).
#[test]
fn track_over_itself_is_held() {
    std::thread::scope(|sc| {
        for (seed, id) in [(87, (0, 1, 1)), (39, (0, 1, 2)), (33, (1, 0, 4))] {
            sc.spawn(move || {
                let bad = unheld(seed, id);
                assert!(bad < 1.0, "mine {seed} {id:?}: {bad:.0} m");
            });
        }
    });
}
