//! The supports that hand over (round `yard-2`): first each change from one support to another
//! in a hollow of its own, then one long hollow with all of them, in a bend, and on a bank. The
//! rock changes along each hollow (the wall draws back, the floor falls away), and the support
//! changes where it does.

use super::{Block, Hold, Hollow, Lap, Work, PITCH_DEG, WALL_AT};
use crate::chain::{Look, Part};
use crate::supports::Kind;
use crate::timber::{TIE_UNDERSIDE, TIMBER};
use crate::track::Piece;

/// Supports end to end: each kind and where it ends, from 0.
pub fn row(of: &[(Kind, f64)]) -> &'static [Part] {
    let mut from = 0.0;
    let parts: Vec<Part> = of
        .iter()
        .map(|&(kind, to)| {
            let part = Part {
                kind,
                s0: from,
                s1: to,
            };
            from = to;
            part
        })
        .collect();
    Box::leak(parts.into_boxed_slice())
}

/// The hollows themselves: walls and floor far off, so that only a bridge would cross them.
const FAR: f64 = 13.0;
const DEEP: f64 = 25.0;
const HOLLOW: Hollow = Hollow {
    half_width: FAR,
    depth: DEEP,
    height: 11.0,
    x_off: 2.0,
};
/// Under the deepest floor.
const BOTTOM: f64 = -DEEP - 8.0;

/// A floor in reach of a trestle's legs, `depth` under the rails.
fn terrace(s0: f64, s1: f64, depth: f64) -> Block {
    Block {
        s0,
        s1,
        x0: -FAR - 4.0,
        x1: FAR + 6.0,
        y0: BOTTOM,
        y1: -depth,
        rough: 0.7,
    }
}

/// A wall beside the track in reach of a bracket's arm.
fn wall(s0: f64, s1: f64) -> Block {
    Block {
        s0,
        s1,
        x0: -FAR - 4.0,
        x1: -WALL_AT - 0.2,
        y0: BOTTOM,
        y1: 20.0,
        rough: 0.7,
    }
}

/// A shelf out of that wall as far as `edge` to the right of the rails' middle.
fn shelf(s0: f64, s1: f64, edge: f64) -> Block {
    Block {
        x1: edge,
        // (The sleepers a little sunk into it.)
        y1: TIE_UNDERSIDE - TIMBER + 0.08,
        rough: 0.05,
        ..wall(s0, s1)
    }
}

fn blocks(of: &[Block]) -> Work {
    Work::Blocks(Box::leak(of.to_vec().into_boxed_slice()))
}

/// How far past a support's last frame the rock goes on that it stands on.
const ON: f64 = 1.6;

/// The long hollow: its supports, and the rock each of them grabs onto.
fn long_row() -> &'static [Part] {
    row(&[
        (Kind::LedgeKerb, 24.0),
        (Kind::HalfShelf, 40.0),
        (Kind::Bracket, 60.0),
        (Kind::Trestle, 84.0),
        (Kind::FramedPlain, 112.0),
        (Kind::Trestle, 132.0),
        (Kind::Bracket, 148.0),
        (Kind::Beams, 155.0),
        (Kind::Bracket, 176.0),
    ])
}

fn long_rock() -> Work {
    blocks(&[
        wall(0.0, 65.0),
        shelf(-1.5, 24.0, 2.1),
        shelf(24.0, 40.0, -0.1),
        terrace(56.0, 84.0 + ON, 11.0),
        terrace(112.0 - ON, 136.0, 10.0),
        wall(127.0, 148.0 + ON),
        wall(155.0 - ON, 176.0),
    ])
}

/// The bend some of them lie in, and its bank; the bank of the straight one.
const BEND_RADIUS: f64 = 45.0;
const BEND_BANK_DEG: f64 = 12.0;
const BANK_DEG: f64 = 25.0;

/// The lap.
pub fn build() -> Lap {
    let mut lap = Lap::new(PITCH_DEG);
    let shared = |of: &[(Kind, f64)]| Hold::Chain(row(of), Look::Shared);
    // The old ones alone, to compare.
    lap.hollow(
        "a trestle alone, as it was",
        Hold::New(Kind::Trestle),
        48.0,
        HOLLOW,
        blocks(&[terrace(0.0, 48.0, 11.0)]),
    );
    lap.hollow(
        "brackets alone, as they were",
        Hold::New(Kind::Bracket),
        44.0,
        HOLLOW,
        blocks(&[wall(0.0, 44.0)]),
    );
    // Each change by itself.
    lap.hollow(
        "brackets to trestle",
        shared(&[(Kind::Bracket, 32.0), (Kind::Trestle, 64.0)]),
        64.0,
        HOLLOW,
        blocks(&[wall(0.0, 37.0), terrace(28.0, 64.0, 11.0)]),
    );
    lap.hollow(
        "ledge to half shelf to brackets",
        shared(&[
            (Kind::LedgeKerb, 24.0),
            (Kind::HalfShelf, 40.0),
            (Kind::Bracket, 64.0),
        ]),
        64.0,
        HOLLOW,
        blocks(&[
            wall(0.0, 64.0),
            shelf(-1.5, 24.0, 2.1),
            shelf(24.0, 40.0, -0.1),
        ]),
    );
    lap.hollow(
        "trestle to braced bridge and back",
        shared(&[
            (Kind::Trestle, 24.0),
            (Kind::FramedPlain, 52.0),
            (Kind::Trestle, 76.0),
        ]),
        76.0,
        HOLLOW,
        blocks(&[
            terrace(0.0, 24.0 + ON, 11.0),
            terrace(52.0 - ON, 76.0, 11.0),
        ]),
    );
    lap.hollow(
        "trestle to beam bridge and back",
        shared(&[
            (Kind::Trestle, 24.0),
            (Kind::Beams, 31.0),
            (Kind::Trestle, 55.0),
        ]),
        55.0,
        HOLLOW,
        blocks(&[
            terrace(0.0, 24.0 + ON, 11.0),
            terrace(31.0 - ON, 55.0, 11.0),
        ]),
    );
    lap.hollow(
        "brackets to beam bridge and back",
        shared(&[
            (Kind::Bracket, 26.0),
            (Kind::Beams, 34.0),
            (Kind::Bracket, 60.0),
        ]),
        60.0,
        HOLLOW,
        blocks(&[wall(0.0, 26.0 + ON), wall(34.0 - ON, 60.0)]),
    );
    lap.last_set_before(3.0);
    lap.timbered_crossing(
        "timbered tunnel to braced bridge",
        shared(&[(Kind::FramedPlain, 28.0)]),
        28.0,
    );
    lap.last_set_before(3.0);
    lap.timbered(
        "timbered tunnel to trestle",
        shared(&[(Kind::Trestle, 44.0)]),
        44.0,
        HOLLOW,
        blocks(&[terrace(0.0, 44.0, 11.0)]),
    );
    // All of them.
    lap.hollow(
        "all of them in one long hollow",
        Hold::Chain(long_row(), Look::Shared),
        176.0,
        HOLLOW,
        long_rock(),
    );
    for (name, bank, bend) in [
        (
            "in a bend: brackets, trestle, beam bridge, trestle, brackets",
            BEND_BANK_DEG,
            -1.0 / BEND_RADIUS,
        ),
        (
            "on a bank: brackets, trestle, beam bridge, trestle, brackets",
            BANK_DEG,
            0.0,
        ),
    ] {
        let roll = |len: f64, a: (f64, f64), b: (f64, f64)| Piece::Roll {
            len,
            slope: (PITCH_DEG.to_radians(), PITCH_DEG.to_radians()),
            bank: (a.0.to_radians(), b.0.to_radians()),
            bend: (a.1, b.1),
        };
        lap.push(roll(30.0, (0.0, 0.0), (bank, bend)));
        lap.hollow_on(
            name,
            shared(&[
                (Kind::Bracket, 26.0),
                (Kind::Trestle, 42.0),
                (Kind::Beams, 48.0),
                (Kind::Trestle, 60.0),
                (Kind::Bracket, 82.0),
            ]),
            roll(94.0, (bank, bend), (bank, bend)),
            (6.0, 88.0),
            HOLLOW,
            blocks(&[
                wall(0.0, 31.0),
                terrace(22.0, 42.0 + ON, 11.0),
                terrace(48.0 - ON, 64.0, 11.0),
                wall(55.0, 82.0),
            ]),
        );
        lap.push(roll(30.0, (bank, bend), (0.0, 0.0)));
        lap.push(Piece::Straight { len: 20.0 });
    }
    lap.hollow(
        "the long hollow again, each support with an end of its own",
        Hold::Chain(long_row(), Look::Pair),
        176.0,
        HOLLOW,
        long_rock(),
    );
    lap.push(Piece::Straight { len: 30.0 });
    lap
}
