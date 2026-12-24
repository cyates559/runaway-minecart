//! The highlight of each place (round `mine-1`, step 5; the user, 2026-12-23): about one a
//! place, never the same kind twice in a row, more often deeper down.
//!
//! A place works its own out from its draws and those of the places it has doors to, so it
//! comes out the same from any window. Two places with a door between them never have the
//! same kind.

use super::places::{draws, Id, Kind, Places};

/// The one special stretch of a line through a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Highlight {
    /// Quick left-rights.
    Slalom,
    /// Hairpins, one below the other.
    Zigzag,
    /// Over and then under itself, to one side and to the other.
    Knot,
    /// A wide spiral; in a shaft its own.
    Spiral,
    /// Down over an edge.
    Plunge,
    /// A plunge and a tight spiral straight out of it.
    Corkscrew,
    /// A hump the cart flies off.
    Hump,
    /// Over missing track, further the deeper it is.
    Jump,
}

impl Highlight {
    /// Those that suit a kind of place, each as often as it is named.
    fn of(kind: Kind) -> &'static [Highlight] {
        use Highlight::*;
        match kind {
            Kind::Cavern => &[Slalom, Zigzag, Knot, Spiral, Plunge, Corkscrew, Hump, Jump],
            // Its middle stays free, so nothing that winds.
            Kind::Chasm => &[Plunge, Jump],
            Kind::Shaft => &[Spiral],
            Kind::Tunnels => &[Slalom, Plunge, Corkscrew, Hump, Jump],
        }
    }
}

impl Places {
    /// Whether a place wants a highlight at all: 17 in 20 near the top, nearly all deep down.
    fn wants(&self, id: Id) -> bool {
        let depth = -self.cell(id).c.y;
        draws(self.seed, id, 41).chance(0.85 + 0.15 * depth / (depth + 400.0))
    }

    /// Whose turn to choose comes first: those with the fewest kinds to choose from, and by
    /// chance among the like.
    fn turn(&self, id: Id) -> (usize, u64) {
        let choices = Highlight::of(self.kind(id)).len();
        (choices, draws(self.seed, id, 42).next_u64())
    }

    /// What a place's highlight is: one its neighbours that chose before it have not.
    pub fn highlight(&self, id: Id) -> Option<Highlight> {
        if let Some(h) = self.special.borrow().get(&id) {
            return *h;
        }
        let h = self.wants(id).then(|| self.choose(id)).flatten();
        self.special.borrow_mut().insert(id, h);
        h
    }
    fn choose(&self, id: Id) -> Option<Highlight> {
        let mine = self.turn(id);
        let taken: Vec<Highlight> = self
            .beside(id)
            .into_iter()
            .filter(|&q| self.turn(q) < mine)
            .filter_map(|q| self.highlight(q))
            .collect();
        let left: Vec<Highlight> = Highlight::of(self.kind(id))
            .iter()
            .copied()
            .filter(|h| !taken.contains(h))
            .collect();
        let mut r = draws(self.seed, id, 43);
        (!left.is_empty()).then(|| left[r.below(left.len() as u64) as usize])
    }
}
