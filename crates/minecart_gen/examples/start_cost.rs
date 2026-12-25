//! What it costs to make a ride over several places ready (`mine::joined::MINES`), step by step:
//! prints a line after each. On a busy PC the clock says little; read the processor time the
//! program has used at each line instead.
//! `cargo run -p minecart_gen --example start_cost -- one`

use glam::DVec3;
use minecart_gen::mine::joined::{Joined, Lines, MINES};
use minecart_gen::mine::rock::{Digging, Sights, Thing};
use minecart_gen::mine::Settings;
use minecart_gen::rng::mix64;

fn main() {
    let name = std::env::args().nth(1).unwrap_or("one".into());
    let mine = MINES.iter().find(|m| m.name == name).expect("a mine");
    println!("begun");
    let lines = Lines::lay(mine.seed, mine.ids, &Settings::default()).expect("places");
    println!("lines laid");
    let (lines, ride) = lines.ride(mine.over).expect("a ride");
    println!("ride found");
    let rock = Joined::dig(mine.seed, &lines, &Digging::default());
    println!("rock dug");
    let dress = ride.dress_with(|n, shown| rock.dress(n, shown));
    println!("dressed");
    let drawn = rock.drawn(|m| ride.trim(m));
    // The same mark, the same picture.
    let mut mark = 0u64;
    for m in drawn.iter().flat_map(|d| &d.levels) {
        let all = [&m.positions, &m.normals, &m.colors];
        for x in all.into_iter().flatten().flatten() {
            mark = mix64(mark ^ x.to_bits() as u64);
        }
        mark = mix64(mark ^ m.positions.len() as u64);
    }
    println!("rock drawn: {} chunks, mark {mark:016x}", drawn.len());
    // The rails in stretches of 6 m and the lamps, as the game asks.
    let mut things: Vec<Thing> = drawn.iter().map(|d| Thing::Rock(d.mid)).collect();
    for (w, (a, b)) in rock.ways.iter().zip(&ride.shown) {
        let all = (0..).map(|i| a + 2.0 * i as f64);
        let on: Vec<DVec3> = (all.take_while(|s| *s < b.min(w.len())))
            .map(|s| w.at(s).pos)
            .collect();
        things.extend(on.chunks(3).map(|c| Thing::Stands(c.to_vec())));
    }
    let stands = things.len() - drawn.len();
    let from = ride.looked_from();
    let sights = |things: &[Thing]| Sights::new(&rock.parts, &rock.ways, &from, things, 205.0);
    sights(&things);
    println!("looked round without lamps: {stands} stretches");
    let lamps = dress.iter().flat_map(|d| &d.lamps);
    things.extend(lamps.map(|l| Thing::Lamp(l.light, if l.open { 18.0 } else { 14.0 })));
    sights(&things);
    println!("looked round with lamps: {} things", things.len());
}
