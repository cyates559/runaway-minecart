//! What it costs to make a ride ready, over several places (`mine::joined::MINES`) or through one
//! with a name (`mine::NAMED`), step by step:
//! prints a line after each, with the seconds since the one before. On a busy PC the clock says
//! little; read the processor time the program has used at each line instead.
//! `cargo run -p minecart_gen --example start_cost -- one`

use glam::DVec3;
use minecart_gen::mine::joined::{Joined, Lines, MINES};
use minecart_gen::mine::rock::{Digging, Sights, Thing};
use minecart_gen::mine::{Settings, NAMED};
use minecart_gen::rng::mix64;

fn main() {
    let name = std::env::args().nth(1).unwrap_or("one".into());
    let mines = MINES.iter().map(|m| (m.name, m.seed, m.ids, m.over));
    let places = NAMED
        .iter()
        .map(|n| (n.name, n.seed, std::slice::from_ref(&n.id), n.over));
    let (_, seed, ids, over) = mines
        .chain(places)
        .find(|m| m.0 == name)
        .expect("a mine or a place with that name");
    let mut t = std::time::Instant::now();
    let mut say = |what: String| {
        println!("{:5.1} s  {what}", t.elapsed().as_secs_f64());
        t = std::time::Instant::now();
    };
    let lines = Lines::lay(seed, ids, &Settings::default()).expect("places");
    say("lines laid".into());
    let (lines, ride) = lines.ride(over).expect("a ride");
    say("ride found".into());
    let rock = Joined::dig(seed, &lines, &Digging::default());
    say("rock dug".into());
    let dress = ride.dress_with(|n, shown| rock.dress(n, shown));
    say("dressed".into());
    let drawn = rock.drawn(|m| ride.trim(m));
    // The same mark, the same picture.
    let mut mark = 0u64;
    for m in drawn.iter().map(|d| &d.mesh) {
        let all = [&m.positions, &m.normals, &m.colors];
        for x in all.into_iter().flatten().flatten() {
            mark = mix64(mark ^ x.to_bits() as u64);
        }
        mark = mix64(mark ^ m.positions.len() as u64);
    }
    say(format!(
        "rock drawn: {} chunks, mark {mark:016x}",
        drawn.len()
    ));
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
    let mark = sights(&things).mark();
    say(format!(
        "looked round without lamps: {stands} stretches, mark {mark:016x}"
    ));
    let lamps = dress.iter().flat_map(|d| &d.lamps);
    things.extend(lamps.map(|l| Thing::Lamp(l.light, if l.open { 18.0 } else { 14.0 })));
    let mark = sights(&things).mark();
    say(format!(
        "looked round with lamps: {} things, mark {mark:016x}",
        things.len()
    ));
}
