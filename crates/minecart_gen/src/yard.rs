//! The test yard (round W1b, user 2026-12-19: "I'd love to just test those first"): one fixed
//! piece of track across made-up hollows, a station per support, repeating lap after lap. It
//! is not part of any seed's mine: the planner lays these pieces instead of drawing its own
//! only when [`crate::track::PlanParams::yard`] is set, and the layout places these hollows
//! instead of the seed's caverns only when [`crate::space::SpaceParams::yard`] is set. Both
//! are off by default, so every seed and the goldens stay as they are.
//!
//! Decisions (user, 2026-12-19, grilled by impl-w1b): one line with no switches, a station
//! after another with plain tunnel between; the lap repeats forever, lower down; the supports
//! the game has (the bed, the set, the crib, the trestle) are the first stations.
//!
//! Every size in this file is the pane's placeholder until the user has decided it on the yard.

pub mod crossings;
pub mod lanes;
pub mod obstacles;
pub mod plunges;
pub mod switches;
pub mod transitions;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{OnceLock, RwLock};

use crate::chain::{Look, Part};
use crate::density::Plug;
use crate::space::{SpaceKind, Span, Stretch};
use crate::supports::Kind;
#[cfg(test)]
use crate::track::Frame;
use crate::track::{Piece, Route, Segment, Sheet, Turtle, TurtleState};

/// What holds the track at a station.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hold {
    /// The supports the game has: the gravel bed on the tunnel floor, the timber sets of a
    /// timbered stretch, stringers on cribs on a steep grade, the trestle across a hall.
    Bed,
    Set,
    Crib,
    Trestle,
    /// A support of the catalogue (`crate::supports`, DECISIONS 2026-12-19, site-w1a).
    New(Kind),
    /// Several of them, one handing over to the next, by metres from the station's start
    /// ([`crate::chain`]).
    Chain(&'static [Part], Look),
}

/// The shape of a station's hollow, in the layout's terms ([`crate::space::Section`]): a dome
/// of radius `half_width` whose crown is `height` over the rails, over a slot of the same
/// half-width down to a floor `depth` under the rails, its centre line `x_off` to the right of
/// the track.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hollow {
    pub half_width: f64,
    pub depth: f64,
    pub height: f64,
    pub x_off: f64,
}

/// A ledge: the tunnel stays as it is, on its gravel bed, and a hollow opens beside it on the
/// right from `edge` (metres right of the centre line) outward: `half_width` to its middle,
/// `depth` under the rails, its wall plumb up to `height - half_width` over them. With
/// `open_above` a second carve takes the tunnel's roof away: a circle of `over_radius` about
/// the point `over_x` right of and `over_axis` over the rails, cut off at the tunnel's floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ledge {
    pub edge: f64,
    pub half_width: f64,
    pub depth: f64,
    pub height: f64,
    pub open_above: bool,
    pub over_radius: f64,
    pub over_x: f64,
    pub over_axis: f64,
}

/// A block of rock left standing in a station's hollow, following the track: along it from `s0`
/// to `s1` (metres from the station's start), across it from `x0` to `x1` (to the right of the
/// rails' middle), from `y0` up to `y1` (over the rails), its faces rough by `rough`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub s0: f64,
    pub s1: f64,
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
    pub rough: f64,
}

/// Rock work at a station beyond the layout's hollow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Work {
    None,
    Ledge(Ledge),
    /// Rock left under the track's inner half in a hall with a wall on the left: a shelf from
    /// the wall out to `edge` (metres right of the centre line; negative: left of it).
    Shelf {
        edge: f64,
    },
    /// Rock put back in the hollow: shelves, terraces, walls.
    Blocks(&'static [Block]),
    /// The track crosses the hollow: the station is a piece of its own and the rock is put
    /// back fore and aft of it, so the walls stand where the piece starts and ends.
    Crossing,
    /// A crossing with a column of rock standing under the middle of it.
    Column {
        squared: bool,
    },
}

/// One station of the lap, by arc length from the lap's start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Station {
    pub name: &'static str,
    pub hold: Hold,
    pub s0: f64,
    pub s1: f64,
    pub hollow: Option<Hollow>,
    pub work: Work,
    /// Its number on the lap as built, from 1 (the pictures and the HUD name it so), and
    /// where its pieces begin: the piece's index and the lap's length before it.
    pub no: usize,
    piece0: usize,
    lead0: f64,
}

impl Station {
    /// The catalogue support standing here, if it is one of the new ones.
    pub fn kind(&self) -> Option<Kind> {
        match self.hold {
            Hold::New(kind) => Some(kind),
            _ => None,
        }
    }

    pub fn crossing(&self) -> bool {
        matches!(self.work, Work::Crossing | Work::Column { .. })
    }
}

/// The planner's first straight in the yard (the cart starts on it), then a short grade that
/// eases the descent to the lap's own ([`Lap::pitch_deg`]); the first lap starts after both.
pub const FIRST_STRAIGHT: f64 = 26.0;
const LEAD_GRADE: f64 = 12.0;
pub const LAP_START: f64 = FIRST_STRAIGHT + LEAD_GRADE;
/// The yard's steady descent, degrees (the planner's root pitch is −4°).
pub const PITCH_DEG: f64 = -3.0;
pub(crate) const ROOT_PITCH_DEG: f64 = -4.0;
/// Plain tunnel before and after a hollow, so the pieces beside it are farther than
/// `density::HALL_TIMBER_REACH` from it and keep their bed.
pub const HOLLOW_LEAD: f64 = 40.0;
/// A ledge's side hollow eases in and out over this much of the station.
const LEDGE_EASE: f64 = 8.0;
/// A wall beside the track in a hall stands this far from the centre line (the hall's clear
/// zone, `density::HALL_CLEAR_HALF_WIDTH`, lets no rock nearer).
pub const WALL_AT: f64 = 3.2;
/// How far past a crossing's hollow the rock is put back, beyond the hollow's half width.
const CROSSING_BACK: f64 = 6.0;
/// The rough column's radius, and the top of each column under the rail plane.
pub const COLUMN_RADIUS: f64 = 2.6;
pub const COLUMN_TOP_ROUGH: f64 = -1.1;
pub const COLUMN_HALF_SQUARED: f64 = 1.5;
pub const COLUMN_TOP_SQUARED: f64 = -0.82;

/// How much steeper than the yard's descent the drop at the end of a lap is, degrees (the
/// game's drops are 10 to 18 at the start of a run). A placeholder.
pub const LAP_DROP_DEG: f64 = 18.0;

/// One lap: its pieces in order, what stands on it, its length.
pub struct Lap {
    pub pieces: Vec<Piece>,
    /// The supports to look at: a hollow or a hold each, one piece of track.
    pub stations: Vec<Station>,
    /// The things to ride, each of any number of pieces; the HUD names them ([`caption`]).
    pub marks: Vec<Mark>,
    /// What the HUD calls a mark ("curve", "plunge").
    pub noun: &'static str,
    /// The slope the lap begins on, degrees: the grade before the first lap eases to it, and
    /// the last piece must come back to it.
    pub pitch_deg: f64,
    pub len: f64,
    /// Stretches of tracks side by side, each in place of the straight piece of this index.
    pub sheets: Vec<(usize, Sheet)>,
    /// The switches, each with the index of its first piece.
    pub switches: Vec<(usize, Switch)>,
    /// The crossings without a choice, each with the index of the piece it is on.
    pub crossings: Vec<(usize, Crossing)>,
    /// Where wide timber sets stand over them, as arc lengths from the lap's start.
    pub wide_sets: Vec<(f64, f64)>,
    /// Where a slope's sets stand plumb, not square to the track (to compare the two).
    pub plumb_sets: Vec<(f64, f64)>,
}

/// A switch on a lap: its ways out, each of the same number of pieces and equally long, after
/// which all of them go on with the lap. The lap's own list holds the default way's.
#[derive(Clone, Debug, PartialEq)]
pub struct Switch {
    pub ways: Vec<(Route, Vec<Piece>)>,
    /// The way of a rider who does nothing.
    pub default: Route,
    /// The line the straight way crosses. The other way's last pieces but one run into it.
    pub crossing: Option<Crossing>,
}

/// Another line across the track at the same height, in the track's own plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossing {
    /// How far on it crosses, metres.
    pub at: f64,
    /// How far to the right the other line heads from the track, radians (negative: left).
    pub angle: f64,
    /// Its length before the crossing and past it, metres.
    pub before: f64,
    pub after: f64,
}

/// A thing to ride on a lap: a stretch of several pieces with a caption.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub words: String,
    /// Arc length from the lap's start: where the thing itself begins and ends.
    pub s0: f64,
    pub s1: f64,
    /// Its number on the lap as built, from 1, and where its pieces begin (they may begin
    /// before `s0`, with a run-up): the piece's index and the lap's length before it.
    pub no: usize,
    piece0: usize,
    lead0: f64,
}

/// A lap that can be asked for by name (the app's `--lap <name>`).
pub struct LapEntry {
    pub name: &'static str,
    /// What it is, in one line, for the list the app prints.
    pub about: &'static str,
    /// The speed every run and every new try begins at, m/s.
    pub v_start: f64,
    pub build: fn() -> Lap,
}

/// The yard's laps. A new one is a function that builds it and one entry here.
pub static LAPS: &[LapEntry] = &[
    LapEntry {
        name: "yard",
        about: "the supports, a station each",
        v_start: YARD_SPEED,
        build,
    },
    LapEntry {
        name: "reaches",
        about: "each support at several growing sizes",
        v_start: YARD_SPEED,
        build: build_reaches,
    },
    LapEntry {
        name: "mine1",
        about: "one line of the new mine, 870 m that wind 1,260 degrees a km",
        v_start: crate::first_line::SPEED,
        build: crate::first_line::lap,
    },
    LapEntry {
        name: "twists",
        about: "a slalom, a zigzag, a knot and a corkscrew, for the new mine",
        v_start: crate::twists::SPEED,
        build: crate::twists::lap,
    },
    LapEntry {
        name: "hops",
        about: "small drops, humps, a big hump and a jump over missing track, for the new mine",
        v_start: crate::twists::SPEED,
        build: crate::hops::lap,
    },
    LapEntry {
        name: "curves1",
        about: "turns of 35, 25 and 18 m banked 40 degrees, two of them full turns",
        v_start: CURVES_SPEED,
        build: build_curves,
    },
    LapEntry {
        name: "curves2",
        about: "turns of 18, 12 and 8 m banked by the one formula",
        v_start: CURVES_SPEED,
        build: || build_curves2(&CURVES_LAP2),
    },
    LapEntry {
        name: "curves3",
        about: "turns that pull 34 to 50 degrees, flat or rolled the wrong way",
        v_start: CURVES_SPEED,
        build: || build_curves2(&CURVES_LAP3),
    },
    LapEntry {
        name: "plunges",
        about: "plunges of 32, 45 and 60 degrees after a slow run-up, and one of 45 without",
        v_start: plunges::SPEED,
        build: plunges::build,
    },
    LapEntry {
        name: "lanes-bare",
        about: "two tracks side by side and one change of lane, nothing else",
        v_start: plunges::SPEED,
        build: lanes::build_bare,
    },
    LapEntry {
        name: "lanes",
        about: "three lanes under one timber set with buffer stops in the way, easy and hard",
        v_start: plunges::SPEED,
        build: lanes::build,
    },
    LapEntry {
        name: "obstacles",
        about:
            "boulders, bent rail ends and fallen rocks on three lanes: each alone, then in a row",
        v_start: plunges::SPEED,
        build: obstacles::build,
    },
    LapEntry {
        name: "switches",
        about: "the same switch on growing banks, in banked turns and on growing slopes",
        v_start: plunges::SPEED,
        build: switches::build,
    },
    LapEntry {
        name: "transitions",
        about: "the supports handing over to one another: each change, then one long hollow",
        v_start: YARD_SPEED,
        build: transitions::build,
    },
    LapEntry {
        name: "crossings",
        about: "level crossings: straight over, or by a connecting curve onto the other line",
        v_start: plunges::SPEED,
        build: crossings::build,
    },
];

/// The speed the supports are ridden past at first, m/s.
pub const YARD_SPEED: f64 = 8.0;

/// Which of [`LAPS`] is laid.
static CHOSEN: AtomicUsize = AtomicUsize::new(0);

/// Lay the lap of this name; false if there is none. Call it before anything asks for the
/// lap (it is built once in a process) and ride it with [`crate::track::PlanParams::lap`].
pub fn use_lap(name: &str) -> bool {
    match LAPS.iter().position(|e| e.name == name) {
        Some(i) => {
            CHOSEN.store(i, Ordering::Relaxed);
            true
        }
        None => false,
    }
}

/// A lap that is not on the list, made by its caller.
static OWN: OnceLock<LapEntry> = OnceLock::new();

/// Lay a lap that is not on the list; false if there is one already. As with [`use_lap`],
/// before anything asks for the lap.
pub fn use_own(entry: LapEntry) -> bool {
    OWN.set(entry).is_ok()
}

/// The lap that is laid.
pub fn chosen() -> &'static LapEntry {
    (OWN.get()).unwrap_or_else(|| &LAPS[CHOSEN.load(Ordering::Relaxed)])
}

fn bend(left: bool) -> Piece {
    Piece::SBend {
        radius: 60.0,
        angle: if left { 1.0 } else { -1.0 } * 12.0_f64.to_radians(),
        straight_len: 0.0,
    }
}

impl Lap {
    /// An empty lap that begins (and must end) on this slope, degrees.
    pub(crate) fn new(pitch_deg: f64) -> Lap {
        Lap {
            pieces: Vec::new(),
            stations: Vec::new(),
            marks: Vec::new(),
            noun: "station",
            pitch_deg,
            len: 0.0,
            sheets: Vec::new(),
            wide_sets: Vec::new(),
            plumb_sets: Vec::new(),
            switches: Vec::new(),
            crossings: Vec::new(),
        }
    }

    /// A thing to ride, made of these pieces, after `run_up` pieces that lead to it: the HUD
    /// says what is next on the run-up and what it is from there on.
    pub(crate) fn mark(&mut self, words: String, run_up: &[Piece], pieces: &[Piece]) {
        let (piece0, lead0) = (self.pieces.len(), self.len);
        for piece in run_up {
            self.push(*piece);
        }
        let s0 = self.len;
        for piece in pieces {
            self.push(*piece);
        }
        self.marks.push(Mark {
            words,
            s0,
            s1: self.len,
            no: self.stations.len() + self.marks.len() + 1,
            piece0,
            lead0,
        });
    }

    /// A thing to ride made of tracks side by side.
    pub(crate) fn lanes(&mut self, words: String, sheet: Sheet) {
        debug_assert_eq!(sheet.fault(), None);
        let main = Piece::Straight { len: sheet.len };
        if let Some((z0, z1)) = sheet.timbered {
            self.wide_sets.push((self.len + z0, self.len + z1));
        }
        self.sheets.push((self.pieces.len(), sheet));
        self.mark(words, &[], &[main]);
    }

    /// A switch to ride, after `run_up` pieces that lead to it.
    pub(crate) fn switch(&mut self, words: String, run_up: &[Piece], switch: Switch) {
        let own = switch.way(switch.default).to_vec();
        let len = |pieces: &[Piece]| pieces.iter().map(Piece::len).sum::<f64>();
        for (_, way) in &switch.ways {
            assert_eq!(way.len(), own.len());
            assert!((len(way) - len(&own)).abs() < 1e-9);
        }
        self.switches
            .push((self.pieces.len() + run_up.len(), switch));
        self.mark(words, run_up, &own);
    }

    pub(crate) fn push(&mut self, piece: Piece) {
        self.len += piece.len();
        self.pieces.push(piece);
    }

    fn tunnel(&mut self) {
        let left = self.pieces.len().is_multiple_of(2);
        self.push(bend(left));
    }

    /// A station on a piece of plain tunnel.
    fn plain(&mut self, name: &'static str, hold: Hold, piece: Piece, work: Work) {
        self.stations.push(Station {
            name,
            hold,
            s0: self.len,
            s1: self.len + piece.len(),
            hollow: None,
            work,
            no: self.stations.len() + self.marks.len() + 1,
            piece0: self.pieces.len(),
            lead0: self.len,
        });
        self.push(piece);
        self.tunnel();
    }

    /// A station in a hall the track runs along: one straight, the hall in its middle.
    fn hall(&mut self, name: &'static str, hold: Hold, len: f64, hollow: Hollow, work: Work) {
        self.stations.push(Station {
            name,
            hold,
            s0: self.len + HOLLOW_LEAD,
            s1: self.len + HOLLOW_LEAD + len,
            hollow: Some(hollow),
            work,
            no: self.stations.len() + self.marks.len() + 1,
            piece0: self.pieces.len(),
            lead0: self.len,
        });
        self.push(Piece::Straight {
            len: len + 2.0 * HOLLOW_LEAD,
        });
        self.tunnel();
    }

    /// A station in a hollow with rock left standing in it, on a straight with plain tunnel at
    /// both ends.
    fn hollow(&mut self, name: &'static str, hold: Hold, len: f64, shape: Hollow, work: Work) {
        let piece = Piece::Straight {
            len: len + 2.0 * HOLLOW_LEAD,
        };
        self.hollow_on(
            name,
            hold,
            piece,
            (HOLLOW_LEAD, HOLLOW_LEAD + len),
            shape,
            work,
        );
        self.tunnel();
    }

    /// The same from `span.0` to `span.1` of `piece`, and nothing after it.
    fn hollow_on(
        &mut self,
        name: &'static str,
        hold: Hold,
        piece: Piece,
        span: (f64, f64),
        shape: Hollow,
        work: Work,
    ) {
        self.stations.push(Station {
            name,
            hold,
            s0: self.len + span.0,
            s1: self.len + span.1,
            hollow: Some(shape),
            work,
            no: self.stations.len() + self.marks.len() + 1,
            piece0: self.pieces.len(),
            lead0: self.len,
        });
        self.push(piece);
    }

    /// Plain track, so that a hollow that opens after one lead begins `by` metres past a place
    /// where a timber set stands.
    fn last_set_before(&mut self, by: f64) {
        let at = LAP_START + self.len + HOLLOW_LEAD;
        self.push(Piece::Straight {
            len: 4.0 + (by - at).rem_euclid(4.0),
        });
    }

    /// Three or more tracks over a hollow from `span.0` to `span.1` of their sheet.
    fn lanes_over(
        &mut self,
        name: &'static str,
        hold: Hold,
        sheet: Sheet,
        span: (f64, f64),
        shape: Hollow,
        work: Work,
    ) {
        debug_assert_eq!(sheet.fault(), None);
        let main = Piece::Straight { len: sheet.len };
        if let Some((z0, z1)) = sheet.timbered {
            self.wide_sets.push((self.len + z0, self.len + z1));
        }
        self.sheets.push((self.pieces.len(), sheet));
        self.hollow_on(name, hold, main, span, shape, work);
    }

    /// A timbered tunnel down a slope of `deg` degrees, `half` metres with its sets square to the
    /// track and as much with them plumb, bare rock between the two.
    fn steep_drift(&mut self, names: [&'static str; 2], deg: f64, half: f64) {
        let (own, steep) = (self.pitch_deg.to_radians(), -deg.to_radians());
        let over = |a: f64, b: f64, len: f64| Piece::Roll {
            len,
            slope: (a, b),
            bank: (0.0, 0.0),
            bend: (0.0, 0.0),
        };
        // (Both begin with the run-up, on the lap's own slope.)
        let (piece0, lead0) = (self.pieces.len(), self.len);
        self.push(over(own, steep, 40.0));
        for (i, name) in names.into_iter().enumerate() {
            let s0 = self.len;
            self.push(Piece::Straight { len: half });
            self.stations.push(Station {
                name,
                hold: Hold::Set,
                s0,
                s1: self.len,
                hollow: None,
                work: Work::None,
                no: self.stations.len() + self.marks.len() + 1,
                piece0,
                lead0,
            });
            if i == 0 {
                self.push(Piece::Straight { len: 8.0 });
            } else {
                self.plumb_sets.push((s0, self.len));
            }
        }
        self.push(over(steep, own, 60.0));
    }

    /// The same between two stretches of timbered tunnel that reach up to it.
    fn timbered(&mut self, name: &'static str, hold: Hold, len: f64, shape: Hollow, work: Work) {
        let from = self.len;
        self.hollow(name, hold, len, shape, work);
        self.sets_beside(from, len);
    }

    /// A crossing from wall to wall between two stretches of timbered tunnel.
    fn timbered_crossing(&mut self, name: &'static str, hold: Hold, width: f64) {
        let from = self.len;
        self.crossing(name, Kind::FramedPlain, width, Work::Crossing);
        if let Some(st) = self.stations.last_mut() {
            st.hold = hold;
        }
        self.sets_beside(from, width);
    }

    /// Timber sets over the leads of a hollow whose first lead begins at `from`.
    fn sets_beside(&mut self, from: f64, len: f64) {
        let (a, b) = (from + HOLLOW_LEAD, from + HOLLOW_LEAD + len);
        self.wide_sets.push((from + 8.0, a));
        self.wide_sets.push((b, b + HOLLOW_LEAD - 8.0));
    }

    /// A station where the track crosses a hollow `width` across: a piece of its own between
    /// two straights of plain tunnel.
    fn crossing(&mut self, name: &'static str, kind: Kind, width: f64, work: Work) {
        let (piece0, lead0) = (self.pieces.len(), self.len);
        self.push(Piece::Straight { len: HOLLOW_LEAD });
        self.stations.push(Station {
            name,
            hold: Hold::New(kind),
            s0: self.len,
            s1: self.len + width,
            hollow: Some(Hollow {
                half_width: 12.0,
                depth: 24.0,
                height: 13.0,
                x_off: 0.0,
            }),
            work,
            no: self.stations.len() + self.marks.len() + 1,
            piece0,
            lead0,
        });
        self.push(Piece::Straight { len: width });
        self.push(Piece::Straight { len: HOLLOW_LEAD });
        self.tunnel();
    }
}

/// A hall with a wall [`WALL_AT`] to the left of the track.
fn wall_hall(half_width: f64, depth: f64, height: f64) -> Hollow {
    Hollow {
        half_width,
        depth,
        height,
        x_off: half_width - WALL_AT,
    }
}

/// The lap, built on first use ([`restart_at`] may turn it later).
pub fn lap() -> &'static Lap {
    if let Some(lap) = *LAP.read().expect("the lap") {
        return lap;
    }
    LAP.write().expect("the lap").get_or_insert_with(|| {
        let no = FIRST_STATION.load(Ordering::Relaxed);
        Box::leak(Box::new((chosen().build)().starting_at(no)))
    })
}

static LAP: RwLock<Option<&'static Lap>> = RwLock::new(None);

/// Turn a lap of marks so that a new run begins with the thing the last one had come to at arc
/// length `s`: a crash far into a lap does not cost the way there. Gives that mark's number, or
/// `None` where nothing changes. Only between two runs: the track laid so far no longer fits.
/// (Each turned lap stays in memory, a few kilobytes a restart.)
pub fn restart_at(s: f64) -> Option<usize> {
    let lap = lap();
    let at = (s - LAP_START).max(0.0) % lap.len;
    let no = lap.marks.iter().rev().find(|m| m.lead0 <= at)?.no;
    if lap.marks[0].no == no {
        return None;
    }
    let turned = (chosen().build)().starting_at(no);
    if turned.marks[0].no != no {
        return None;
    }
    *LAP.write().expect("the lap") = Some(Box::leak(Box::new(turned)));
    Some(no)
}

/// Make the lap the ladder of sizes: each support at several growing sizes in a row, for the
/// pictures the reaches are judged from (user, 2026-12-19: "Pictures only"). [`use_lap`]
/// says when to call it.
pub fn use_reaches() {
    use_lap("reaches");
}

/// The ladder: the sizes the user accepted (DECISIONS 2026-12-19 night), one station each.
fn build_reaches() -> Lap {
    use crate::supports::{Stack, STACK_OUT};
    let mut lap = Lap::new(PITCH_DEG);
    let name = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
    let centred = |half_width, depth, height| Hollow {
        half_width,
        depth,
        height,
        x_off: 0.0,
    };
    // The trestle by the floor under the rails: plumb to 8 m, leaning more from there to
    // 20 m. (The halls are wide so that the picture's eye can stand back from the bents.)
    for depth in [4.0, 6.0, 8.0, 10.0, 13.0, 16.0] {
        lap.hall(
            name(format!("trestle, floor {depth} m under")),
            Hold::New(Kind::Trestle),
            44.0,
            centred(20.0, depth, 12.0),
            Work::None,
        );
    }
    // Bridges by how far across (the last of each: one size past what looked right).
    for (what, kind, widths) in [
        ("beam bridge", Kind::Beams, vec![5.0, 7.0, 10.0, 13.0]),
        ("strutted bridge", Kind::Strutted, vec![12.0, 16.0, 22.0]),
        ("braced bridge", Kind::Framed, vec![22.0, 28.0, 36.0, 44.0]),
    ] {
        for width in widths {
            lap.crossing(
                name(format!("{what}, {width} m across")),
                kind,
                width,
                Work::Crossing,
            );
        }
    }
    for (what, kind, squared) in [
        ("rock pier rough", Kind::PierRough, false),
        ("rock pier squared", Kind::PierSquared, true),
    ] {
        for span in [15.0, 22.0] {
            lap.crossing(
                name(format!("{what}, two spans of {span} m")),
                kind,
                2.0 * span,
                Work::Column { squared },
            );
        }
    }
    // Along a wall, by how far the wall is from the centre line.
    for (what, kind, half_width, height) in [
        ("bracket", Kind::Bracket, 10.0, 11.0),
        ("timber shelf", Kind::TimberShelf, 10.0, 11.0),
        ("corner shelf", Kind::CornerShelf, 7.0, 5.5),
    ] {
        for wall in [3.2, 4.5, 5.5, 6.5] {
            lap.hall(
                name(format!("{what}, wall {wall} m away")),
                Hold::New(kind),
                44.0,
                Hollow {
                    half_width,
                    depth: 18.0,
                    height,
                    x_off: half_width - wall,
                },
                Work::None,
            );
        }
    }
    // The stacked trestle by its levels' gap: both sides, the cart on the middle level; and
    // one with a track along its top, the cart on it (the tallest tower, legs leaning most).
    for (gap_dm, over) in [(45u8, false), (54, false), (65, false), (45, true)] {
        let gap = gap_dm as f64 * 0.1;
        let (level, below) = if over { (3, 3.0) } else { (1, 1.0) };
        lap.hall(
            name(if over {
                format!("stacked trestle with a track on top, levels {gap} m apart")
            } else {
                format!("stacked trestle, levels {gap} m apart")
            }),
            Hold::New(Kind::Stacked(Stack {
                side: 1,
                level,
                both: true,
                over,
                gap_dm,
            })),
            80.0,
            Hollow {
                half_width: 13.0,
                depth: below * gap + 2.5,
                height: if over { 7.0 } else { gap + 7.0 },
                x_off: if over { 0.0 } else { STACK_OUT },
            },
            Work::None,
        );
    }
    lap.push(Piece::Straight { len: 30.0 });
    lap
}

/// The lap as built, station 1 first.
fn build() -> Lap {
    {
        let mut lap = Lap::new(PITCH_DEG);
        let straight = Piece::Straight { len: 60.0 };
        // The supports the game has.
        lap.plain("gravel bed", Hold::Bed, straight, Work::None);
        lap.plain("timber sets", Hold::Set, straight, Work::None);
        lap.plain(
            "cribs on a grade",
            Hold::Crib,
            Piece::Drop {
                drop_angle: 7.0_f64.to_radians(),
                ramp_len: 8.0,
                hold_len: 24.0,
            },
            Work::None,
        );
        let centred = |half_width, depth, height| Hollow {
            half_width,
            depth,
            height,
            x_off: 0.0,
        };
        lap.hall(
            "trestle, one storey",
            Hold::Trestle,
            60.0,
            centred(13.0, 10.0, 11.0),
            Work::None,
        );
        // The trestle, one formula (user, 2026-12-20): legs leaning a little over a floor
        // 13 m under, more over one 16 m under (the deepest a trestle stands on).
        lap.hall(
            "trestle",
            Hold::New(Kind::Trestle),
            52.0,
            centred(11.0, 13.0, 9.0),
            Work::None,
        );
        lap.hall(
            "tall trestle",
            Hold::New(Kind::Trestle),
            44.0,
            centred(13.0, 16.0, 9.0),
            Work::None,
        );
        // Ledges (1A, 1B, 1D): the tunnel's own floor and bed, a drop on the right.
        let ledge = |edge, open_above| {
            Work::Ledge(Ledge {
                edge,
                half_width: 8.0,
                depth: 16.0,
                height: 13.0,
                open_above,
                over_radius: 7.0,
                over_x: 1.5,
                over_axis: 6.4,
            })
        };
        lap.plain(
            "ledge, bare shelf",
            Hold::New(Kind::LedgeBare),
            straight,
            ledge(3.4, true),
        );
        lap.plain(
            "ledge with a kerb",
            Hold::New(Kind::LedgeKerb),
            straight,
            ledge(1.9, true),
        );
        lap.plain(
            "ledge under the rock, posts",
            Hold::New(Kind::LedgePosts),
            straight,
            ledge(2.1, false),
        );
        // Along a wall (1C, the bracket, 1E, 1F).
        lap.hall(
            "half shelf",
            Hold::New(Kind::HalfShelf),
            44.0,
            wall_hall(10.0, 18.0, 11.0),
            Work::Shelf { edge: -0.1 },
        );
        lap.hall(
            "bracket",
            Hold::New(Kind::Bracket),
            44.0,
            wall_hall(10.0, 18.0, 11.0),
            Work::None,
        );
        lap.hall(
            "timber shelf",
            Hold::New(Kind::TimberShelf),
            44.0,
            wall_hall(10.0, 18.0, 11.0),
            Work::None,
        );
        lap.hall(
            "corner shelf",
            Hold::New(Kind::CornerShelf),
            44.0,
            wall_hall(7.0, 18.0, 5.5),
            Work::None,
        );
        // Bridges wall to wall (3C, 3A, 3B) and rock piers (4A, 4B).
        lap.crossing("beam bridge", Kind::Beams, 7.0, Work::Crossing);
        lap.crossing("strutted bridge", Kind::Strutted, 16.0, Work::Crossing);
        // The braced bridge finds its own struts where the walls have rock for them; the
        // plain one is built without, to show both forms.
        lap.crossing(
            "braced bridge, plain",
            Kind::FramedPlain,
            28.0,
            Work::Crossing,
        );
        lap.crossing("braced bridge", Kind::Framed, 28.0, Work::Crossing);
        lap.crossing(
            "rock pier, rough",
            Kind::PierRough,
            30.0,
            Work::Column { squared: false },
        );
        lap.crossing(
            "rock pier, squared",
            Kind::PierSquared,
            30.0,
            Work::Column { squared: true },
        );
        // The stacked trestle (the user's idea, 2026-12-19: "3 different levels and I want to
        // experience each level and from both sides"): one-sided with the tower on the left,
        // two-sided with the tower on the right, the cart on each of the three levels in turn.
        // Last, the track along the tower's top (user's note, 2026-12-19: "we should be able
        // to cross directly over the top"), ridden, the three levels below on one side, then
        // on both.
        for (name, side, level, both, over) in [
            ("stacked trestle, low level", -1i8, 0u8, false, false),
            ("stacked trestle, middle level", -1, 1, false, false),
            ("stacked trestle, top level", -1, 2, false, false),
            ("stacked trestle both sides, low level", 1, 0, true, false),
            (
                "stacked trestle both sides, middle level",
                1,
                1,
                true,
                false,
            ),
            ("stacked trestle both sides, top level", 1, 2, true, false),
            ("stacked trestle, along the top", 1, 3, false, true),
            (
                "stacked trestle both sides, along the top",
                1,
                3,
                true,
                true,
            ),
        ] {
            use crate::supports::{Stack, STACK_GAP, STACK_OUT};
            // A tower with a track along its top has one level more: its levels are closer,
            // so that it stays within a trestle's 16 m.
            let gap = if over { 4.5 } else { STACK_GAP };
            let (below, above) = (level as f64, (2.0 - level as f64).max(0.0));
            let tower_x = if level == 3 {
                0.0
            } else {
                side as f64 * STACK_OUT
            };
            lap.hall(
                name,
                Hold::New(Kind::Stacked(Stack {
                    side,
                    level,
                    both,
                    over,
                    gap_dm: (gap * 10.0).round() as u8,
                })),
                80.0,
                Hollow {
                    half_width: 12.0,
                    depth: below * gap + if over { 2.5 } else { 4.5 },
                    height: above * gap + 7.0,
                    x_off: tower_x,
                },
                Work::None,
            );
        }
        // The end of a lap: a drop, as steep and as long as the game's own steepest at the
        // start of a run (user, 2026-12-19: "after each run through the test track we should
        // have a nice drop"), and a straight to settle on before the first station comes again.
        lap.push(Piece::Drop {
            drop_angle: LAP_DROP_DEG.to_radians(),
            ramp_len: 20.0,
            hold_len: 40.0,
        });
        lap.push(Piece::Straight { len: 30.0 });
        lap
    }
}

/// Make the lap the curves to feel (round W2, user 2026-12-21: how tight a turn may be at
/// speed decides how much of a ride is in a hollow, and only riding one can judge it): no
/// stations and no hollows, plain tunnel on the grade a deep line falls at. `lap` 1 is the
/// first lap ([`CURVES_LAP`]), 2 the second ([`CURVES_LAP2`]), 3 the third ([`CURVES_LAP3`]),
/// all ridden 2026-12-21. [`use_lap`] by number, for the laps' old names.
pub fn use_curves(lap: u8) {
    use_lap(match lap {
        1 => "curves1",
        2 => "curves2",
        3 => "curves3",
        _ => "yard",
    });
}

/// The grade of the curves lap, degrees: what a line falls at about 600 m down.
pub const CURVES_PITCH_DEG: f64 = -6.5;
/// The speed the curves lap is begun at, m/s: about what a cart coasts at on that grade.
pub const CURVES_SPEED: f64 = 20.0;
/// The curves of the lap in order: radius in metres, degrees turned (positive: left).
pub const CURVES_LAP: [(f64, f64); 8] = [
    (35.0, 180.0),
    (35.0, -180.0),
    (25.0, 180.0),
    (25.0, -180.0),
    (18.0, 180.0),
    (18.0, -180.0),
    (25.0, 360.0),
    (18.0, -360.0),
];

/// The curves lap: after a grade down to [`CURVES_PITCH_DEG`], banked half turns of 35, 25
/// and 18 m radius, left then right, then a full turn of 25 m and one of 18 m (a line
/// looping over itself), 60 m of straight between them; every curve banked 40 degrees (the
/// game's most). The last piece lifts the grade back, so the lap repeats.
fn build_curves() -> Lap {
    let mut lap = Lap::new(PITCH_DEG);
    let steeper = (CURVES_PITCH_DEG - PITCH_DEG).to_radians();
    lap.push(Piece::Grade {
        len: 30.0,
        pitch_delta: steeper,
    });
    lap.push(Piece::Straight { len: 60.0 });
    for (radius, degrees) in CURVES_LAP {
        lap.curve(Piece::BankedSweeper {
            radius,
            angle: degrees.to_radians(),
            bank: 40.0_f64.to_radians(),
            bank_ease: 12.0,
        });
        lap.push(Piece::Straight { len: 60.0 });
    }
    lap.push(Piece::Grade {
        len: 30.0,
        pitch_delta: -steeper,
    });
    lap
}

/// A curve of the second curves lap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curve2 {
    /// Radius, metres, and degrees turned (positive: left).
    pub radius: f64,
    pub degrees: f64,
    /// The pull left for the rider to lean against at [`CURVES_SPEED`], degrees: the bank
    /// is the balanced bank less this ([`crate::track::bank_for`]).
    pub pull: f64,
    /// A switch leg's flat start, metres (0: an ordinary turn), no tighter than
    /// [`CURVES_LEAD_RADIUS`].
    pub lead: f64,
}

/// The second curves lap in order (DECISIONS 2026-12-21, "a second curves lap sets the
/// dials by feel"): each differs in one thing from a turn already ridden. 18 m at a pull of
/// 10 degrees (the first lap's pulled 26); 12 m at 26 and at 10; 8 m at 26; a full turn of
/// 12 m; a switch leg alone, 18 m flat and gentle and then a 12 m turn.
pub const CURVES_LAP2: [Curve2; 6] = [
    Curve2 {
        radius: 18.0,
        degrees: 180.0,
        pull: 10.0,
        lead: 0.0,
    },
    Curve2 {
        radius: 12.0,
        degrees: -180.0,
        pull: 26.0,
        lead: 0.0,
    },
    Curve2 {
        radius: 12.0,
        degrees: 180.0,
        pull: 10.0,
        lead: 0.0,
    },
    Curve2 {
        radius: 8.0,
        degrees: -180.0,
        pull: 26.0,
        lead: 0.0,
    },
    Curve2 {
        radius: 12.0,
        degrees: 360.0,
        pull: 26.0,
        lead: 0.0,
    },
    Curve2 {
        radius: 12.0,
        degrees: -150.0,
        pull: 26.0,
        lead: 18.0,
    },
];
/// The third curves lap (user, 2026-12-21, after the second: none of its turns was too hard;
/// "make different adverse options for me to find the limit in that direction"): quarter
/// turns that pull more than any ridden (the most was 25 degrees), by being flat or rolled
/// the wrong way, with one tight banked turn of the same pull to tell the pull from the
/// roll. In order of the pull: 34, 34, 40, 40, 46, 50 degrees; an unleaned cart lifts its
/// wheels past 39, a fully leaned one goes over past 62.
pub const CURVES_LAP3: [Curve2; 6] = [
    Curve2 {
        radius: 60.0,
        degrees: 90.0,
        pull: 34.2,
        lead: 0.0,
    },
    Curve2 {
        radius: 100.0,
        degrees: -90.0,
        pull: 34.2,
        lead: 0.0,
    },
    Curve2 {
        radius: 18.0,
        degrees: 180.0,
        pull: 40.0,
        lead: 0.0,
    },
    Curve2 {
        radius: 60.0,
        degrees: -90.0,
        pull: 40.0,
        lead: 0.0,
    },
    Curve2 {
        radius: 60.0,
        degrees: 90.0,
        pull: 46.0,
        lead: 0.0,
    },
    Curve2 {
        radius: 100.0,
        degrees: -90.0,
        pull: 50.0,
        lead: 0.0,
    },
];
/// The tightest a switch leg turns while its ties are shared, metres: a flat turn that pulls
/// 30 degrees at [`CURVES_SPEED`].
pub const CURVES_LEAD_RADIUS: f64 = 71.0;
/// The length a bend of the second lap tightens and banks over, metres (the first lap's
/// bank ease).
pub const CURVES_EASE: f64 = 12.0;

impl Curve2 {
    /// The bank, radians.
    pub fn bank(&self) -> f64 {
        crate::track::bank_for(
            self.radius,
            CURVES_SPEED,
            self.pull.to_radians(),
            std::f64::consts::FRAC_PI_2,
            std::f64::consts::FRAC_PI_2,
        )
    }

    pub fn piece(&self) -> Piece {
        Piece::Bend {
            radius: self.radius,
            angle: self.degrees.to_radians(),
            bank: self.bank(),
            pull: self.pull.to_radians(),
            ease: CURVES_EASE,
            lead_len: self.lead,
            lead_radius: if self.lead > 0.0 {
                CURVES_LEAD_RADIUS
            } else {
                0.0
            },
        }
    }
}

impl Lap {
    /// A curve to feel, named by its own numbers.
    fn curve(&mut self, piece: Piece) {
        self.noun = "curve";
        self.mark(curve_words(&piece).unwrap_or_default(), &[], &[piece]);
    }
}

/// What the HUD says of a curve of this kind.
fn curve_words(piece: &Piece) -> Option<String> {
    match *piece {
        Piece::BankedSweeper {
            radius,
            angle,
            bank,
            ..
        } => Some(format!(
            "{radius:.0} m, {}, banked {:.0}",
            turn_words(angle),
            bank.to_degrees()
        )),
        Piece::Bend {
            radius,
            angle,
            bank,
            pull,
            lead_len,
            ..
        } => {
            let roll = bank.to_degrees();
            let banked = if roll.abs() < 0.5 {
                "flat".to_string()
            } else if roll < 0.0 {
                format!("rolled {:.0} the wrong way", -roll)
            } else {
                format!("banked {roll:.0}")
            };
            Some(format!(
                "{}{radius:.0} m, {}, {banked}, pulls {:.0}",
                if lead_len > 0.0 { "switch leg, " } else { "" },
                turn_words(angle),
                pull.to_degrees()
            ))
        }
        _ => None,
    }
}

fn turn_words(angle: f64) -> String {
    let side = if angle > 0.0 { "left" } else { "right" };
    let deg = angle.abs().to_degrees();
    if (deg - 360.0).abs() < 1.0 {
        format!("full turn {side}")
    } else if (deg - 180.0).abs() < 1.0 {
        format!("half turn {side}")
    } else if (deg - 90.0).abs() < 1.0 {
        format!("quarter turn {side}")
    } else {
        format!("{deg:.0} degrees {side}")
    }
}

/// The caption of the mark at `s`, or of the one the track at `s` leads to ("lap 1, next:
/// curve 3 of 6: 12 m, half turn left, banked 64, pulls 10"); after the last one it says the
/// next lap is coming. None on a lap without marks.
pub fn caption(s: f64) -> Option<String> {
    let lap = lap();
    if lap.marks.is_empty() {
        return None;
    }
    let (k, x) = lap_of(s)?;
    let Some(mark) = lap.marks.iter().find(|m| x < m.s1) else {
        return Some(format!("lap {} done, lap {} next", k + 1, k + 2));
    };
    Some(format!(
        "lap {}, {}{} {} of {}: {}",
        k + 1,
        if x < mark.s0 { "next: " } else { "" },
        lap.noun,
        mark.no,
        lap.marks.len(),
        mark.words
    ))
}

/// A lap of [`Curve2`]s on the first lap's grade and straights.
fn build_curves2(curves: &[Curve2]) -> Lap {
    let mut lap = Lap::new(PITCH_DEG);
    let steeper = (CURVES_PITCH_DEG - PITCH_DEG).to_radians();
    lap.push(Piece::Grade {
        len: 30.0,
        pitch_delta: steeper,
    });
    lap.push(Piece::Straight { len: 60.0 });
    for curve in curves {
        lap.curve(curve.piece());
        lap.push(Piece::Straight { len: 60.0 });
    }
    lap.push(Piece::Grade {
        len: 30.0,
        pitch_delta: -steeper,
    });
    lap
}

/// The station the lap begins with (0: as built).
static FIRST_STATION: AtomicUsize = AtomicUsize::new(0);

/// Begin the lap at station `no` (from 1), so a run starts just before it; the stations keep
/// their numbers and their order. Call it before anything asks for the lap (the app's
/// `--station`): the lap is built once.
pub fn start_at_station(no: usize) {
    FIRST_STATION.store(no, Ordering::Relaxed);
}

impl Lap {
    /// The same lap begun at station or mark `no`'s first piece (0 or an unknown number: as
    /// built). A mark whose pieces do not begin on the lap's own slope cannot come first
    /// (the curves laps ease to theirs at the start): the lap then stays as built.
    fn starting_at(mut self, no: usize) -> Lap {
        let (piece0, lead0) = if let Some(st) = self.stations.iter().find(|st| st.no == no) {
            (st.piece0, st.lead0)
        } else if let Some(m) = self.marks.iter().find(|m| m.no == no) {
            if (self.pitch_before(m.piece0) - self.pitch_deg.to_radians()).abs() > 1e-6 {
                return self;
            }
            (m.piece0, m.lead0)
        } else {
            return self;
        };
        self.pieces.rotate_left(piece0);
        let (len, n) = (self.len, self.pieces.len());
        for st in &mut self.stations {
            let d = st.s1 - st.s0;
            st.s0 = (st.s0 - lead0).rem_euclid(len);
            st.s1 = st.s0 + d;
            st.lead0 = (st.lead0 - lead0).rem_euclid(len);
            st.piece0 = (st.piece0 + n - piece0) % n;
        }
        for m in &mut self.marks {
            let (to, d) = (m.s0 - m.lead0, m.s1 - m.s0);
            m.piece0 = (m.piece0 + n - piece0) % n;
            m.lead0 = (m.lead0 - lead0).rem_euclid(len);
            m.s0 = m.lead0 + to;
            m.s1 = m.s0 + d;
        }
        for (a, b) in self.wide_sets.iter_mut().chain(&mut self.plumb_sets) {
            let d = *b - *a;
            *a = (*a - lead0).rem_euclid(len);
            *b = *a + d;
        }
        for (at, _) in &mut self.sheets {
            *at = (*at + n - piece0) % n;
        }
        for (at, _) in &mut self.switches {
            *at = (*at + n - piece0) % n;
        }
        self.stations.sort_by_key(|st| st.piece0);
        self.marks.sort_by_key(|m| m.piece0);
        for (at, _) in &mut self.crossings {
            *at = (*at + n - piece0) % n;
        }
        self.switches.sort_by_key(|(at, _)| *at);
        self
    }

    /// The track's pitch where piece `i` begins, radians.
    fn pitch_before(&self, i: usize) -> f64 {
        let start = TurtleState::new(glam::DVec3::ZERO, 0.0, self.pitch_deg.to_radians());
        self.pieces[..i]
            .iter()
            .fold(start, |at, piece| Turtle::integrate(at, piece).1)
            .pitch
    }
}

/// The `k`-th piece the planner lays after its first straight.
pub fn piece(k: u64) -> Piece {
    if k == 0 {
        return Piece::Grade {
            len: LEAD_GRADE,
            pitch_delta: (lap().pitch_deg - ROOT_PITCH_DEG).to_radians(),
        };
    }
    let lap = lap();
    lap.pieces[((k - 1) % lap.pieces.len() as u64) as usize]
}

impl Switch {
    /// How far on the curve of a crossing has run into the other line: before its last piece.
    pub fn joined_at(&self) -> f64 {
        let curve = self.ways.iter().find(|(r, _)| *r != self.default);
        let (_, curve) = curve.expect("a curve");
        curve[..curve.len() - 1].iter().map(Piece::len).sum()
    }

    /// The pieces of one of its ways.
    pub fn way(&self, route: Route) -> &[Piece] {
        let way = self.ways.iter().find(|(r, _)| *r == route);
        &way.expect("a way of this switch").1
    }
}

/// The switch whose first pieces are the lap's `k`-th, if there is one.
pub fn switch(k: u64) -> Option<&'static Switch> {
    let lap = lap();
    let at = (k.checked_sub(1)? % lap.pieces.len() as u64) as usize;
    lap.switches.iter().find(|(i, _)| *i == at).map(|(_, s)| s)
}

/// The line that crosses the lap's `k`-th piece, if one does.
pub fn crossing(k: u64) -> Option<&'static Crossing> {
    let lap = lap();
    let at = (k.checked_sub(1)? % lap.pieces.len() as u64) as usize;
    lap.crossings.iter().find(|(i, _)| *i == at).map(|(_, c)| c)
}

/// The `k`-th piece for a cart that left the switch at `turn.0` by `turn.1`: that way's for as
/// long as it lasts, then the lap's.
pub fn piece_on(k: u64, turn: Option<(u64, &'static Switch, Route)>) -> Piece {
    turn.and_then(|(from, switch, route)| {
        let way = switch.way(route);
        way.get((k - from) as usize).copied()
    })
    .unwrap_or_else(|| piece(k))
}

/// The tracks side by side that the planner lays as its `k`-th piece, if it is such a stretch.
pub fn sheet(k: u64) -> Option<&'static Sheet> {
    let lap = lap();
    let at = (k.checked_sub(1)? % lap.pieces.len() as u64) as usize;
    lap.sheets.iter().find(|(i, _)| *i == at).map(|(_, s)| s)
}

/// The lap number and the arc length from that lap's start, for a track arc length.
pub fn lap_of(s: f64) -> Option<(u64, f64)> {
    if s < LAP_START {
        return None;
    }
    let len = lap().len;
    let k = ((s - LAP_START) / len).floor();
    Some((k as u64, s - LAP_START - k * len))
}

/// Every station that overlaps `s_lo..s_hi`, with the lap it is on and its span on the track.
pub fn stations_between(s_lo: f64, s_hi: f64) -> Vec<(u64, &'static Station, f64, f64)> {
    let lap = lap();
    let mut out = Vec::new();
    if s_hi < LAP_START {
        return out;
    }
    let k0 = lap_of(s_lo.max(LAP_START)).map_or(0, |(k, _)| k);
    let mut k = k0;
    loop {
        let base = LAP_START + k as f64 * lap.len;
        if base > s_hi {
            break;
        }
        for st in &lap.stations {
            let (a, b) = (base + st.s0, base + st.s1);
            if b >= s_lo && a <= s_hi {
                out.push((k, st, a, b));
            }
        }
        k += 1;
    }
    out
}

/// The station at `s`, with its span on the track.
pub fn station_at(s: f64) -> Option<(&'static Station, f64, f64)> {
    stations_between(s, s)
        .into_iter()
        .find(|(_, _, a, b)| s >= *a && s <= *b)
        .map(|(_, st, a, b)| (st, a, b))
}

/// A station's number on the lap, from 1 (the pictures and the HUD name it so).
pub fn station_no(st: &Station) -> usize {
    st.no
}

fn index_of(lap_no: u64, st: &Station) -> u64 {
    let lap = lap();
    let i = lap
        .stations
        .iter()
        .position(|x| std::ptr::eq(x, st))
        .unwrap_or(0);
    lap_no * lap.stations.len() as u64 + i as u64
}

/// The hollows that overlap `s_lo..s_hi`, as the layout's open spans.
pub fn open_spans(s_lo: f64, s_hi: f64) -> Vec<Span> {
    stations_between(s_lo, s_hi)
        .into_iter()
        .filter(|(_, st, _, _)| st.hollow.is_some())
        .map(|(k, st, a, b)| Span {
            kind: SpaceKind::Cavern,
            s0: a,
            s1: b,
            index: index_of(k, st),
        })
        .collect()
}

/// The station of an open span from [`open_spans`].
pub fn station_of(index: u64) -> &'static Station {
    let lap = lap();
    &lap.stations[(index % lap.stations.len() as u64) as usize]
}

/// The hollow of an open span from [`open_spans`].
pub fn hollow_of(index: u64) -> Hollow {
    station_of(index)
        .hollow
        .expect("an open span of the yard is a station with a hollow")
}

/// How long the mouth of an open span is, where the yard says: a crossing opens at once.
pub fn mouth_of(index: u64) -> Option<f64> {
    station_of(index).crossing().then_some(0.5)
}

/// The ledge at `s` and how far its side hollow has opened there (0 to 1).
pub fn ledge_at(s: f64) -> Option<(Ledge, f64)> {
    let (st, a, b) = station_at(s)?;
    let Work::Ledge(ledge) = st.work else {
        return None;
    };
    let t = (((s - a) / LEDGE_EASE).min((b - s) / LEDGE_EASE)).clamp(0.0, 1.0);
    Some((ledge, t * t * (3.0 - 2.0 * t)))
}

/// The rock put back at the stations on `seg` ([`Work`]), as plugs of the density field.
pub fn plugs(seg: &Segment) -> Vec<Plug> {
    let mut out = Vec::new();
    for (_, st, a, b) in stations_between(seg.s_start(), seg.s_end()) {
        let mid = (a + b) * 0.5;
        if !seg.contains(mid) || st.work == Work::None {
            continue;
        }
        let Some(h) = st.hollow else {
            continue;
        };
        let f = seg.eval(mid);
        let (right, up) = crate::density::level_basis(f.tangent);
        let plug = Plug {
            pos: f.pos,
            tangent: f.tangent,
            right,
            up,
            half_len: 0.0,
            half_width: 0.0,
            y_lo: -(h.depth + 6.0),
            y_hi: h.height + 6.0,
            scree: None,
            seg: seg.id,
            round: false,
            rough: 0.0,
        };
        match st.work {
            Work::Blocks(blocks) => {
                // In short lengths, so that they follow a bend.
                for b in blocks {
                    let n = ((b.s1 - b.s0) / 4.0).ceil().max(1.0);
                    let half = (b.s1 - b.s0) / n * 0.5;
                    for i in 0..n as usize {
                        let f = seg.eval(a + b.s0 + half * (2 * i + 1) as f64);
                        let (right, up) = crate::density::level_basis(f.tangent);
                        out.push(Plug {
                            pos: f.pos + right * ((b.x0 + b.x1) * 0.5),
                            tangent: f.tangent,
                            right,
                            up,
                            half_len: half + 0.05,
                            half_width: (b.x1 - b.x0) * 0.5,
                            y_lo: b.y0,
                            y_hi: b.y1,
                            rough: b.rough,
                            ..plug
                        });
                    }
                }
            }
            Work::Shelf { edge } => {
                let far = -(WALL_AT + 6.0);
                out.push(Plug {
                    pos: f.pos + right * ((edge + far) * 0.5),
                    half_len: (b - a) * 0.5 - 1.0,
                    half_width: (edge - far) * 0.5,
                    y_hi: crate::timber::TIE_UNDERSIDE - crate::timber::TIMBER,
                    rough: 0.1,
                    ..plug
                });
            }
            Work::Crossing | Work::Column { .. } => {
                let back = (h.half_width + CROSSING_BACK) * 0.5;
                for side in [-1.0, 1.0] {
                    out.push(Plug {
                        pos: f.pos + f.tangent * (side * ((b - a) * 0.5 + back)),
                        half_len: back,
                        half_width: h.half_width + CROSSING_BACK,
                        rough: 0.7,
                        ..plug
                    });
                }
                match st.work {
                    Work::Column { squared: false } => out.push(Plug {
                        half_len: COLUMN_RADIUS,
                        half_width: COLUMN_RADIUS,
                        y_hi: COLUMN_TOP_ROUGH,
                        round: true,
                        rough: 0.9,
                        ..plug
                    }),
                    Work::Column { squared: true } => {
                        for (half, top) in [(COLUMN_HALF_SQUARED, COLUMN_TOP_SQUARED), (2.1, -4.5)]
                        {
                            out.push(Plug {
                                half_len: half,
                                half_width: half,
                                y_hi: top,
                                rough: 0.08,
                                ..plug
                            });
                        }
                    }
                    _ => {}
                }
            }
            Work::None | Work::Ledge(_) => {}
        }
    }
    out
}

/// Whether a bridge that begins or ends on a frame like a tunnel's set does so within `reach` of
/// `s` ([`crate::chain::has_portal`]).
pub fn portal_near(s: f64, reach: f64) -> bool {
    stations_between(s - reach, s + reach)
        .into_iter()
        .any(|(_, st, a, b)| {
            let Hold::Chain(parts, look) = st.hold else {
                return false;
            };
            [(parts.first(), a), (parts.last(), b)]
                .into_iter()
                .any(|(part, at)| {
                    (s - at).abs() < reach
                        && part.is_some_and(|p| crate::chain::has_portal(p.kind, look))
                })
        })
}

/// Whether a timber set at `s` stands plumb whatever the slope ([`Lap::plumb_sets`]).
pub fn sets_plumb_at(s: f64) -> bool {
    lap_of(s).is_some_and(|(_, x)| lap().plumb_sets.iter().any(|(a, b)| x >= *a && x < *b))
}

/// The timber draw at `s`: the stretch containing it and whether it is timbered (the station
/// of the sets is, and tracks side by side under wide ones).
pub fn stretch_at(s: f64) -> Option<(Stretch, bool)> {
    if s < 0.0 {
        return None;
    }
    if let Some((k, st, a, b)) = stations_between(s, s)
        .into_iter()
        .find(|(_, st, a, b)| st.hold == Hold::Set && s >= *a && s < *b)
    {
        return Some((
            Stretch {
                s0: a,
                s1: b,
                index: index_of(k, st),
            },
            true,
        ));
    }
    if let Some((k, x)) = lap_of(s) {
        let base = s - x;
        let sets = &lap().wide_sets;
        if let Some(i) = sets.iter().position(|(a, b)| x >= *a && x < *b) {
            return Some((
                Stretch {
                    s0: base + sets[i].0,
                    s1: base + sets[i].1,
                    // Apart from the stations' own numbers.
                    index: 1_000_000 + k * sets.len() as u64 + i as u64,
                },
                true,
            ));
        }
    }
    Some((
        Stretch {
            s0: s,
            s1: s + 1.0,
            index: u64::MAX,
        },
        false,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::density::{segment_timbered, DensityField, DensityParams};
    use crate::track::{PlanParams, Planner, Track};

    /// The curves lap chains, falls all the way, and its curves are ridable by the speed
    /// model's own measure at the speed it is begun at (run with `--nocapture` for the table).
    #[test]
    fn the_curves_lap_is_ridable() {
        use crate::track::{Band, SpeedModel, Turtle, TurtleState};
        use glam::DVec3;
        let lap = build_curves();
        let model = SpeedModel::default();
        let mut at = TurtleState::new(DVec3::ZERO, 0.0, PITCH_DEG.to_radians());
        let mut band = Band {
            lo: CURVES_SPEED,
            hi: CURVES_SPEED,
        };
        let mut curve = 0;
        for piece in &lap.pieces {
            let (samples, end) = Turtle::integrate(at, piece);
            let bands = model.integrate(&samples, band, 1.0);
            if let Piece::BankedSweeper { radius, .. } = piece {
                let mid = samples.len() / 2;
                let v = bands[mid].hi;
                let tilt = model.tilt(&samples[mid].frame, v).to_degrees();
                println!(
                    "curve {}: radius {radius} m, {} degrees, in at {:.1} m/s, {:.1} m/s in the middle, {:.2} g sideways, tilt past the bank {tilt:.0} degrees, {:.0} m long, falls {:.1} m",
                    curve + 1,
                    CURVES_LAP[curve].1,
                    band.hi,
                    v,
                    v * v / radius / 9.81,
                    piece.len(),
                    at.pos.y - end.pos.y
                );
                assert!(
                    tilt < 50.0,
                    "curve {} tilts the cart {tilt:.0} degrees",
                    curve + 1
                );
                curve += 1;
            }
            assert!(end.pos.y < at.pos.y, "the lap climbs");
            band = *bands.last().unwrap();
            assert!(band.lo > 8.0, "the cart slows to {:.1} m/s", band.lo);
            at = end;
        }
        assert_eq!(curve, CURVES_LAP.len());
        assert!((at.pitch - PITCH_DEG.to_radians()).abs() < 1e-9);
    }

    /// The second and third curves laps chain and fall all the way; no curve pulls more than
    /// the 50 degrees the planner allows, and none pulls far past what it was built to (run
    /// with `--nocapture` for the table).
    #[test]
    fn the_second_curves_lap_is_ridable() {
        ridable(&CURVES_LAP2);
    }

    #[test]
    fn the_third_curves_lap_is_ridable() {
        ridable(&CURVES_LAP3);
    }

    fn ridable(curves: &[Curve2]) {
        use crate::track::{Band, SpeedModel, Turtle, TurtleState};
        use glam::DVec3;
        let lap = build_curves2(curves);
        let model = SpeedModel::default();
        let mut at = TurtleState::new(DVec3::ZERO, 0.0, PITCH_DEG.to_radians());
        let mut band = Band {
            lo: CURVES_SPEED,
            hi: CURVES_SPEED,
        };
        let mut curve = 0;
        for piece in &lap.pieces {
            let (samples, end) = Turtle::integrate(at, piece);
            let bands = model.integrate(&samples, band, 1.0);
            if let Piece::Bend { radius, bank, .. } = piece {
                let c = curves[curve];
                let mid = samples.len() / 2;
                let most = samples
                    .iter()
                    .zip(&bands)
                    .map(|(s, b)| model.tilt(&s.frame, b.hi).to_degrees())
                    .fold(0.0, f64::max);
                println!(
                    "curve {}: radius {radius} m, {} degrees, banked {:.0}, in at {:.1} m/s, {:.1} m/s in the middle, {:.1} g sideways, pull past the bank {:.0} degrees in the middle and {most:.0} at the most, the bank rolls at up to {:.0} degrees a second, {:.0} m long, falls {:.1} m",
                    curve + 1,
                    c.degrees,
                    bank.to_degrees(),
                    band.hi,
                    bands[mid].hi,
                    bands[mid].hi.powi(2) / radius / 9.81,
                    model.tilt(&samples[mid].frame, bands[mid].hi).to_degrees(),
                    samples
                        .windows(2)
                        .map(|w| {
                            let roll = w[0].frame.up.angle_between(w[1].frame.up).to_degrees();
                            let yaw = w[0].frame.tangent.angle_between(w[1].frame.tangent);
                            (roll - yaw.to_degrees()).max(0.0) / (w[1].s - w[0].s) * band.hi
                        })
                        .fold(0.0, f64::max),
                    piece.len(),
                    at.pos.y - end.pos.y
                );
                assert!(most < 50.5, "curve {} pulls {most:.0} degrees", curve + 1);
                assert!(curve_words(piece).is_some());
                assert!(
                    most < c.pull.max(30.0) + 4.0,
                    "curve {} pulls {most:.0} degrees, built for {}",
                    curve + 1,
                    c.pull
                );
                curve += 1;
            }
            assert!(end.pos.y < at.pos.y, "the lap climbs");
            band = *bands.last().unwrap();
            assert!(band.lo > 8.0, "the cart slows to {:.1} m/s", band.lo);
            at = end;
        }
        assert_eq!(curve, curves.len());
        assert!((at.pitch - PITCH_DEG.to_radians()).abs() < 1e-9);
    }

    fn planned(dist: f64) -> (Planner, Track) {
        let mut planner = Planner::new(1, PlanParams::yard());
        let mut track = Track::new();
        planner.plan_to(&mut track, dist);
        (planner, track)
    }

    #[test]
    fn the_yard_lays_its_pieces_lap_after_lap() {
        let lap = lap();
        let (_, track) = planned(LAP_START + 2.2 * lap.len);
        let segs: Vec<_> = track.segments().collect();
        assert!(segs.len() > 2 * lap.pieces.len());
        // The lap starts where the table says, and the second lap repeats the first.
        assert!((segs[2].s_start() - LAP_START).abs() < 1e-9);
        for (i, piece) in lap.pieces.iter().enumerate() {
            assert_eq!(segs[2 + i].piece, *piece);
            assert_eq!(segs[2 + i + lap.pieces.len()].piece, *piece);
        }
        let second = segs[2 + lap.pieces.len()].s_start();
        assert!((second - LAP_START - lap.len).abs() < 1e-6);
        // No switch, no hazard, nothing forced.
        assert!(track.switches().is_empty());
        assert!(segs.iter().all(|g| g.hazards.is_empty() && !g.info.forced));
        // It keeps going down and never comes near itself.
        let pts: Vec<_> = segs
            .iter()
            .flat_map(|g| g.samples.iter().step_by(16))
            .map(|smp| (smp.s, smp.frame.pos))
            .collect();
        assert!(pts.windows(2).all(|w| w[1].1.y <= w[0].1.y));
        for (i, (sa, pa)) in pts.iter().enumerate() {
            for (sb, pb) in &pts[i + 1..] {
                assert!(sb - sa < 60.0 || pa.distance(*pb) > 30.0);
            }
        }
    }

    #[test]
    fn every_station_is_what_its_name_says() {
        let lap = lap();
        let (planner, track) = planned(LAP_START + lap.len + 50.0);
        let space = planner.space();
        for st in &lap.stations {
            let (a, b) = (LAP_START + st.s0, LAP_START + st.s1);
            let mid = (a + b) * 0.5;
            let seg = track.segment_at(mid).unwrap();
            let sec = space.section_at(mid);
            match st.hold {
                Hold::Bed => {
                    assert!(!segment_timbered(seg), "{}: bedded", st.name);
                    assert!(sec.kind == SpaceKind::Tunnel && space.timbered_at(mid).is_none());
                }
                Hold::Set => {
                    assert!(space.timbered_at(mid).is_some(), "{}: sets", st.name);
                    assert!(space.timbered_at(a - 5.0).is_none());
                }
                Hold::Crib => {
                    assert!(segment_timbered(seg), "{}: on timber", st.name);
                    assert!(sec.kind == SpaceKind::Tunnel);
                }
                Hold::Trestle | Hold::New(_) | Hold::Chain(..) => {
                    let Some(h) = st.hollow else {
                        // A ledge: plain bedded tunnel, the hollow beside it is not the
                        // layout's.
                        assert!(matches!(st.work, Work::Ledge(_)), "{}", st.name);
                        assert!(!segment_timbered(seg), "{}: bedded", st.name);
                        assert!(sec.kind == SpaceKind::Tunnel);
                        continue;
                    };
                    assert_eq!(sec.kind, SpaceKind::Cavern, "{}", st.name);
                    assert!((sec.t - 1.0).abs() < 1e-9);
                    assert_eq!(
                        (sec.half_width, sec.depth, sec.height, sec.x_off),
                        (h.half_width, h.depth, h.height, h.x_off)
                    );
                    // The hollow lies on a straight, clear of the bends.
                    assert!(matches!(seg.piece, Piece::Straight { .. }));
                    if st.crossing() {
                        assert!((seg.s_start() - a).abs() < 1e-6 && (seg.s_end() - b).abs() < 1e-6);
                    } else {
                        assert!(seg.s_start() <= a - HOLLOW_LEAD + 1e-6);
                        assert!(seg.s_end() >= b + HOLLOW_LEAD - 1e-6);
                    }
                }
            }
        }
        // The bends between stations keep their bed.
        for seg in track.segments() {
            if matches!(seg.piece, Piece::SBend { .. }) {
                assert!(!segment_timbered(seg), "bend at {:.0} m", seg.s_start());
            }
        }
    }

    #[test]
    fn the_hollows_are_carved_and_the_envelope_is_air() {
        let lap = lap();
        let (planner, track) = planned(LAP_START + lap.len + 50.0);
        let field = DensityField::new_with_space(
            &track,
            1,
            DensityParams::default(),
            planner.space().params,
        );
        for st in lap.stations.iter().filter(|st| st.hollow.is_some()) {
            let h = st.hollow.unwrap();
            let mid = LAP_START + (st.s0 + st.s1) * 0.5;
            let f = track.eval(mid).unwrap();
            // Air over the rails and well under them, rock under the floor.
            assert!(field.density(f.pos + f.up * 0.5) < 0.0, "{}", st.name);
            let down = h.depth * 0.6;
            // Beside the column or the shelf, where a station has one.
            let (right, _) = crate::density::level_basis(f.tangent);
            let f = Frame {
                pos: f.pos + right * 5.0,
                ..f
            };
            assert!(
                field.density(f.pos - glam::DVec3::Y * down) < 0.0,
                "{}: air {down:.0} m under the rails",
                st.name
            );
            assert!(
                field.density(f.pos - glam::DVec3::Y * (h.depth + 6.0)) > 0.0,
                "{}: rock under the floor",
                st.name
            );
        }
    }

    /// Every lap of the list has a name of its own, is found by it, and comes back to the
    /// slope it began on, so it can be laid again and again.
    #[test]
    fn every_lap_of_the_list_can_be_repeated() {
        for (i, e) in LAPS.iter().enumerate() {
            assert!(LAPS[..i].iter().all(|o| o.name != e.name), "{}", e.name);
            assert!(e.v_start > 0.0);
            let lap = (e.build)();
            assert!(!lap.pieces.is_empty());
            // Stations and marks share one row of numbers, each used once (`--station`).
            let mut nos: Vec<_> = lap.stations.iter().map(|st| st.no).collect();
            nos.extend(lap.marks.iter().map(|m| m.no));
            nos.sort();
            assert!(nos.iter().copied().eq(1..=nos.len()), "{}: {nos:?}", e.name);
            let sum: f64 = lap.pieces.iter().map(Piece::len).sum();
            assert!((sum - lap.len).abs() < 1e-6, "{}", e.name);
            let end = lap.pitch_before(lap.pieces.len()).to_degrees();
            assert!(
                (end - lap.pitch_deg).abs() < 1e-6,
                "{} begins at {} degrees and ends at {end}",
                e.name,
                lap.pitch_deg
            );
            for m in &lap.marks {
                assert!(m.lead0 <= m.s0 && m.s0 < m.s1 && m.s1 <= lap.len + 1e-9);
            }
        }
        assert!(LAPS.iter().all(|e| e.name != "no such lap"));
    }

    /// A lap of marks turned: the asked one's run-up comes first, all keep their numbers.
    #[test]
    fn a_lap_of_marks_can_begin_at_any_of_them() {
        let build = || {
            let mut lap = Lap::new(-5.0);
            for i in 1..=3 {
                lap.push(Piece::Straight { len: 10.0 });
                let (up, own) = (Piece::Straight { len: 20.0 }, Piece::Straight { len: 30.0 });
                lap.mark(format!("thing {i}"), &[up], &[own, own]);
            }
            lap
        };
        let lap = build().starting_at(2);
        let seen: Vec<_> = lap.marks.iter().map(|m| (m.no, m.s0, m.s1)).collect();
        assert_eq!(
            seen,
            [(2, 20.0, 80.0), (3, 110.0, 170.0), (1, 200.0, 260.0)]
        );
        assert_eq!(build().starting_at(9).marks, build().marks);
        // The curves laps ease to their slope first, so they stay as built.
        assert_eq!(build_curves().starting_at(3).marks, build_curves().marks);
    }

    /// The lap begun at another station is the same lap turned: that station's pieces come
    /// first, every station keeps its number and its length and begins where its pieces do.
    #[test]
    fn the_lap_can_begin_at_any_station() {
        let whole = build();
        for no in [1, 7, 17, whole.stations.len()] {
            let lap = build().starting_at(no);
            assert_eq!(lap.stations[0].no, no);
            assert_eq!(lap.stations[0].lead0, 0.0);
            assert_eq!(lap.pieces.len(), whole.pieces.len());
            for st in &lap.stations {
                let lead: f64 = lap.pieces[..st.piece0].iter().map(Piece::len).sum();
                assert!((lead - st.lead0).abs() < 1e-6, "{}", st.name);
                assert!(
                    st.s0 >= st.lead0 - 1e-9 && st.s1 <= lap.len + 1e-9,
                    "{}",
                    st.name
                );
                let was = whole.stations.iter().find(|w| w.no == st.no).unwrap();
                assert_eq!(was.name, st.name);
                assert!((was.s1 - was.s0 - (st.s1 - st.s0)).abs() < 1e-9);
            }
        }
    }
}
