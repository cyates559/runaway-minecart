//! The new mine (round `mine-1`): places dug by crews, the doors between them and the lines
//! through them, all from the seed and the place alone. Nothing in the game reads it yet;
//! `examples/mine.rs` counts and draws it.

mod highlights;
mod lines;
mod maths;
mod places;
mod shapes;
mod small;

pub use highlights::Highlight;
pub use lines::{Dug, End, Laid, Lane, Line, Settings};
pub use places::{grade_at, Cell, Door, Heart, Id, Kind, Places, NEAR, OVER, STUB};
pub use shapes::{Shape, Shapes, SEAT};
pub use small::Small;
