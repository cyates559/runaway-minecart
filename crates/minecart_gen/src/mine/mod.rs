//! The new mine (round `mine-1`): places dug by crews, the doors between them and the lines
//! through them, all from the seed and the place alone. Nothing in the game reads it yet;
//! `examples/mine.rs` counts and draws it.

// The same seed, the same mine on every machine: clippy.toml has the list, `crate::maths` the way.
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

pub mod ahead;
pub mod choose;
pub mod dress;
pub mod drive;
pub mod endless;
mod highlights;
pub mod in_way;
pub mod joined;
mod lines;
pub mod net;
mod places;
mod ride;
pub mod rock;
mod shapes;
mod small;
pub mod start;
pub mod vary;

pub use highlights::Highlight;
pub use lines::{DeadEnd, Dug, End, Laid, Lane, Line, Settings};
pub use places::{grade_at, Cell, Door, Heart, Id, Kind, Places, NEAR, OVER, STUB};
pub use ride::{Leg, Named, Part, Ride, Seam, Standing, Stands, NAMED};
pub use shapes::{Shape, Shapes, SEAT};
pub use small::Small;
