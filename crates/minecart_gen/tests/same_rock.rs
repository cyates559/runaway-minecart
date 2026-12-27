//! The rock of the new mine (round `mine-2`) is the same for everyone: dug twice, and on every
//! machine.

use minecart_gen::mine::dress::Dress;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::start::{led_in, FIRST};
use minecart_gen::mine::{Id, Kind, Places, Settings};
use minecart_gen::timber::Beam;

/// Quick settings: fewer ways looked at, the same rules.
fn quick() -> Settings {
    Settings {
        tries: 4000,
        keep: 8,
        rounds: 2,
        split_every: 700.0,
        ..Settings::default()
    }
}

/// A number for a row of numbers (FNV-1a over their bits), alike only where every digit is.
#[derive(Clone, Copy, PartialEq)]
struct Mark(u64);

impl Mark {
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
    fn bits(&mut self, v: u64) {
        for b in v.to_le_bytes() {
            self.0 = (self.0 ^ b as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }
    /// (Nothing is nothing: which sign a zero gets is left to the processor.)
    fn all(&mut self, v: impl IntoIterator<Item = f64>) {
        v.into_iter().for_each(|v| self.bits((v + 0.0).to_bits()));
    }
    fn text(&mut self, v: &str) {
        v.bytes().for_each(|b| self.bits(b as u64));
    }
    fn beam(&mut self, b: &Beam) {
        self.all([b.a, b.b, b.up].into_iter().flat_map(|v| v.to_array()));
        self.all([b.w, b.h]);
        for k in [b.key.0, b.key.1, b.key.2] {
            self.bits(k);
        }
    }
}

impl std::fmt::Debug for Mark {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:#018x}", self.0)
    }
}

/// What a place comes to: how high the carts fly in it, its hollows, what holds its lines, the
/// rock as it is drawn (its corners, its colours), and what stands along the lines.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Marks {
    flown: Mark,
    hollows: Mark,
    held: Mark,
    corners: Mark,
    colours: Mark,
    dress: Mark,
}

fn marks(rock: &Rock) -> Marks {
    let mut m = Marks {
        flown: Mark::new(),
        hollows: Mark::new(),
        held: Mark::new(),
        corners: Mark::new(),
        colours: Mark::new(),
        dress: Mark::new(),
    };
    for w in &rock.ways {
        m.flown.all(w.flown.iter().flat_map(|f| [f.0, f.1]));
    }
    for (s, c) in rock.lumps.solid.iter().zip(&rock.lumps.cut) {
        m.hollows.bits(u64::from(*s) * 2 + u64::from(*c));
    }
    m.hollows
        .text(&format!("{:?}{:?}", rock.lumps.held, rock.lumps.piers));
    for h in rock.held.iter().flatten() {
        m.held.text(&format!("{:?}", h.by));
        m.held.all([h.s0, h.s1, h.timber]);
    }
    for d in rock.drawn(|_| ()) {
        m.corners.all(d.mid.to_array());
        let all = |v: &[[f32; 3]]| v.iter().flatten().map(|v| *v as f64).collect::<Vec<_>>();
        m.corners.all(all(&d.mesh.positions));
        m.corners.all(all(&d.mesh.normals));
        m.colours.all(all(&d.mesh.colors));
    }
    for (n, w) in rock.ways.iter().enumerate() {
        let d = Dress::of(rock, n, (0.0, w.len()));
        for (s, b) in &d.beams {
            m.dress.all([*s]);
            m.dress.beam(b);
        }
        m.dress
            .all(d.cribs.iter().flat_map(|c| [c.0, c.1[0], c.1[1]]));
        m.dress.all(d.gravel.iter().flat_map(|g| [g.0, g.1]));
        for l in &d.lamps {
            m.dress.all([l.s]);
            let five = [l.base, l.along, l.up, l.inward, l.light];
            m.dress.all(five.into_iter().flat_map(|v| v.to_array()));
        }
    }
    m
}

/// A place of each kind, near the top and farther down; in all but the shaft carts fly.
const PLACES: [(u64, Id, Kind); 4] = [
    (5, (2, 1, 3), Kind::Cavern),
    (5, (1, 0, 3), Kind::Chasm),
    (3, (1, 1, 3), Kind::Shaft),
    (3, (1, 0, 7), Kind::Tunnels),
];

/// The place's lines, dug, and its rock as often as asked.
fn dug((seed, id, kind): (u64, Id, Kind), times: usize) -> Vec<Marks> {
    let places = Places::new(seed);
    let dug = places.dig(id, &quick());
    assert_eq!(dug.kind, kind);
    let one = |_| {
        let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
        let flies = rock.ways.iter().any(|w| !w.flown.is_empty());
        assert_eq!(flies, kind != Kind::Shaft, "{kind:?}");
        marks(&rock)
    };
    (0..times).map(one).collect()
}

/// The rock, what holds the lines and what stands along them come out the same however the
/// threads take turns and whatever order the hash maps are in.
#[test]
fn the_same_rock_every_time() {
    let two = dug(PLACES[1], 2);
    assert_eq!(two[0], two[1]);
}

/// Two players with one seed must see the same mine (user, 2026-12-22): its rock too, not only
/// its lines (`tests/mine.rs`). Prints a mark of a place of every kind, to be compared between
/// machines (how: `notes/rounds/mine-chores.md`). Numbers to compare with are written down here,
/// and the test run with the others, once the rock of round `mine-2` stands still.
#[test]
#[ignore = "prints marks to compare by hand until the rock stands still"]
fn the_same_rock_on_every_machine() {
    for place in PLACES {
        println!("{place:?} {:?}", dug(place, 1)[0]);
    }
}

/// The same for the endless mine as the game digs it (round `mine-5`): the place a ride begins
/// in, with the way into it, and the places behind its doors, whole.
#[test]
#[ignore = "prints marks to compare by hand until the rock stands still"]
fn the_same_endless_mine_on_every_machine() {
    for seed in [1, 2, 157] {
        let places = Places::new(seed);
        let first = led_in(places.dig(FIRST, &Settings::default()));
        let doors = first.doors.iter();
        let next = doors.map(|d| if d.upper == FIRST { d.lower } else { d.upper });
        let mut next: Vec<Id> = next.collect();
        next.sort_unstable();
        next.dedup();
        // (Nothing is dug above the first row.)
        let next = next.into_iter().filter(|id| id.2 > 0).take(2);
        let next: Vec<_> = next
            .map(|id| places.dig(id, &Settings::default()))
            .collect();
        for dug in [first].iter().chain(&next) {
            let rock = Rock::new(&places, dug, &Digging::default(), Look::of(seed, dug.id));
            println!("mine {seed} {:?}: {:?}", dug.id, marks(&rock));
        }
    }
}
