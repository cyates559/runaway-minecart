//! What a place of the endless mine costs with all that the game draws of it, and whether it is
//! there in time then (round `mine-5`, step 1). By hand, in a quiet hour:
//!
//! ```text
//! RIDE_SEED=1 RIDE_THREADS=10 RIDE_WALL=1 cargo test -p minecart a_ride_by_the_clock -- --ignored --nocapture
//! PLACES=24 cargo test -p minecart what_a_place_costs -- --ignored --nocapture
//! ```

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use minecart_gen::hands::alone;
use minecart_gen::mine::joined::Joined;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{Id, Places, Settings};

use super::place::Drawn;

#[path = "../../../minecart_gen/examples/ahead_ride.rs"]
mod ahead_ride;
#[path = "../../../minecart_gen/examples/shown/worked.rs"]
mod worked;

#[test]
#[ignore = "a measurement of ten minutes"]
fn a_ride_by_the_clock() {
    let also = Arc::new(|_: &_, rock: &Arc<Rock>| {
        std::hint::black_box(Drawn::whole(&Joined::of(vec![rock.clone()])));
    });
    ahead_ride::ride(Some(also), super::digging::stand_back);
}

/// Seconds the processor worked, one thread a place, eleven side by side: the places of
/// `ahead_cost`.
#[test]
#[ignore = "a measurement of some minutes"]
fn what_a_place_costs() {
    let n = std::env::var("PLACES").map_or(24, |v| v.parse().unwrap());
    let next = AtomicUsize::new(0);
    println!("rock, dressed, faces, track, looks; megabytes of rock's and track's meshes");
    let one = || loop {
        let i = next.fetch_add(1, Ordering::Relaxed);
        if i >= n {
            return;
        }
        let k = i as i64;
        let (seed, id): (u64, Id) = (1 + i as u64, (k % 5, k / 5 % 4, 1 + k * 5 % 12));
        let places = Places::new(seed);
        let dug = places.dig(id, &Settings::default());
        let t = worked::worked().0;
        let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
        let dig = worked::worked().0 - t;
        let (cost, mb) = Drawn::cost(&Joined::of(vec![Arc::new(rock)]), || worked::worked().0);
        let cost = cost.map(|c| format!("{c:.1}")).join(" ");
        println!(
            "{seed} {id:?} {:?} {dig:.1} {cost}; {:.0} {:.0}",
            dug.kind, mb[0], mb[1]
        );
    };
    std::thread::scope(|s| {
        for _ in 0..11 {
            s.spawn(|| alone(one));
        }
    });
}
