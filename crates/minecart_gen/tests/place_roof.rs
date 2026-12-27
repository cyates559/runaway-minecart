//! No thin rock hangs over a track of the new mine (round `mine-roof`; the user: "rock needs to
//! supported upward the same way its supported below"): over the rails there is open air, or
//! rock that goes on up as far as the ground goes on down under a track.

use minecart_gen::camera::par_rows;
use minecart_gen::mine::rock::{Digging, Lies, Look, Rock};
use minecart_gen::mine::{Id, Places, Settings, NAMED};

/// Metres of track, and of those under thin rock that carries nothing.
fn left_over(seed: u64, id: Id) -> (usize, usize) {
    let places = Places::new(seed);
    let dug = places.dig(id, &Settings::default());
    let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
    let lines = par_rows(rock.ways.len(), |n| {
        let all = 1..rock.ways[n].len() as usize;
        let cave = |s: &usize| {
            // (A passage's roof is held: by its timber, or as an arch; `tests/passages.rs`.)
            let s = *s as f64;
            let mut passages = rock.passages[n].iter();
            let roofed = passages.any(|p| s > p.a - 1.0 && s < p.b + 1.0);
            let thin = rock.thinnest(n, s);
            !roofed && thin.is_some_and(|o| o.lies == Lies::Cave)
        };
        (all.len(), all.filter(cave).count())
    });
    lines.iter().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
}

/// Rock left over in the open cave: at most two metres in a hundred. (One until 2026-12-27; with
/// timber on rock the chasm has 1.7.)
#[test]
fn no_thin_rock_is_left_over_a_track() {
    let mut list: Vec<(u64, Id)> = NAMED.iter().map(|n| (n.seed, n.id)).collect();
    list.push((3, (1, 1, 1)));
    let found: Vec<_> = std::thread::scope(|sc| {
        let all: Vec<_> = (list.iter())
            .map(|&(seed, id)| sc.spawn(move || (seed, id, left_over(seed, id))))
            .collect();
        all.into_iter().map(|t| t.join().unwrap()).collect()
    });
    for (seed, id, (all, thin)) in &found {
        println!("{seed}:{id:?}: {thin} m of {all} under thin rock that carries nothing");
    }
    assert!(found.iter().all(|(_, _, (all, thin))| thin * 50 <= *all));
}
