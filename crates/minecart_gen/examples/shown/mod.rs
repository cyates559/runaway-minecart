//! What a place needs once its rock is dug before it can be seen, as the game does it: what
//! stands along its lines, the faces of its rock, and what of all that is seen from where.
//! For one place by itself: a look through a door into the next place ends there.

pub mod worked;

use minecart_gen::mine::ahead::{faces, sights};
use minecart_gen::mine::rock::Rock;
use minecart_gen::mine::Dug;
pub use worked::worked;

/// Seconds the processor worked on this thread for what stands there with the faces of the rock,
/// and for looking round.
pub fn show(_: &Dug, rock: &Rock) -> (f64, f64) {
    let t = worked().0;
    let drawn = faces(rock);
    let faces = worked().0 - t;
    let t = worked().0;
    std::hint::black_box(sights(rock, &drawn, 205.0));
    std::hint::black_box(drawn);
    (faces, worked().0 - t)
}
