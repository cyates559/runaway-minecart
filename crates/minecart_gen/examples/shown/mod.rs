//! What a place needs once its rock is dug before it can be seen, as the game does it: what
//! stands along its lines, the faces of its rock, and what of all that is seen from where.
//! For one place by itself: a look through a door into the next place ends there.

mod worked;

use minecart_gen::mine::dress::Dress;
use minecart_gen::mine::rock::{Rock, Sights, Thing};
use minecart_gen::mine::Dug;
pub use worked::worked;

/// Seconds the processor worked for what stands there with the faces of the rock, and for looking round.
pub fn show(dug: &Dug, rock: &Rock) -> (f64, f64) {
    let t = worked().0;
    let all = (0..rock.ways.len()).map(|n| (n, (0.0, rock.ways[n].len())));
    let dress: Vec<Dress> = all.map(|(n, on)| Dress::of(rock, n, on)).collect();
    let drawn = rock.drawn(|_| {});
    let faces = worked().0 - t;
    let t = worked().0;
    let mut things: Vec<Thing> = drawn.iter().map(|d| Thing::Rock(d.mid)).collect();
    for w in &rock.ways {
        let on: Vec<_> = (0..(w.len() / 2.0) as usize)
            .map(|i| w.at(2.0 * i as f64).pos)
            .collect();
        things.extend(on.chunks(3).map(|c| Thing::Stands(c.to_vec())));
    }
    let lamps = dress.iter().flat_map(|d| &d.lamps);
    things.extend(lamps.map(|l| Thing::Lamp(l.light, if l.open { 18.0 } else { 14.0 })));
    let from: Vec<(usize, f64, f64)> = (0..dug.lines.len())
        .map(|n| (n, 0.0, f64::INFINITY))
        .collect();
    let rocks = std::slice::from_ref(rock);
    std::hint::black_box(Sights::new(rocks, &rock.ways, &from, &things, 205.0));
    std::hint::black_box(drawn);
    (faces, worked().0 - t)
}
