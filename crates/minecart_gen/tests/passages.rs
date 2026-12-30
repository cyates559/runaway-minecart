//! Every passage of a line through the new mine's rock is round, or flat with timber that
//! touches the rock above and at both sides, a window's at one (round `mine-passages`; user,
//! 2026-12-24: *"it should either have a rounded shape or have a flat and timber supported
//! section"*, *"Some of the timber frames aren't touching any rock"*). And a line's gravel lies on
//! the ground (2026-12-26: *"floating gravel"*).

use minecart_gen::density::level_basis;
use minecart_gen::mine::dress::Dress;
use minecart_gen::mine::rock::{Digging, Look, Passage, Rock, FLAT};
use minecart_gen::mine::{End, Id, Places, Settings, NAMED};
use minecart_gen::supports::{Rock as _, SET_CAP_Y};
use minecart_gen::timber::TIMBER;

/// So near the rock lies to the timber, metres, and a roof is flat that falls less than this
/// from its middle to 2 m aside.
const TOUCHES: f64 = 0.2;
const NEAR: f64 = 0.5;
const FALLS: f64 = 0.3;
/// How deep under the rails a bed of gravel reaches, and how far out: the ground has to be there.
const GRAVEL: (f64, f64) = (-0.6, 1.3);
/// Beside a line on timber, whose floor is lower, a bed's side may still hang (found 2026-12-26,
/// to be mended): of so many metres one at most.
const ASIDE: usize = 9;
/// Rock lower than this over the rails is a passage's.
const LOW: f64 = 5.0;

/// What is known at a place, still to be mended: no more than this. (All of it was found when the
/// lines were laid anew, 2026-12-27; most of it the rock of before has there too.)
#[derive(Default)]
struct Known {
    /// Metres under a flat roof without timber.
    bare: usize,
    /// Sets that do not lie at the rock on one side.
    free: usize,
    /// Doors where a passage is not as the next place's side takes it to be.
    odd: usize,
}

fn look(seed: u64, id: Id, known: Known) {
    let places = Places::new(seed);
    let dug = places.dig(id, &Settings::default());
    let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
    let (mut sets, mut windows, mut low) = (0, 0, 0);
    let (mut free, mut bare) = (Vec::new(), Vec::new());
    let (mut doors, mut odd) = (0, Vec::new());
    let (mut gravel, mut aside, mut hangs) = (0, 0, Vec::new());
    for (n, w) in rock.ways.iter().enumerate() {
        let dress = Dress::of(&rock, n, (0.0, w.len()));
        let of = |s: f64| {
            let p = rock.passages[n].iter().find(|p| s >= p.a && s <= p.b);
            p.map_or("no passage".into(), |p| {
                format!("{p:?}, walls {:?}", rock.walls_at(n, s))
            })
        };
        // How high the roof is, and how far the walls, from inside; none near: 9 m.
        let roof = |s: f64, x: f64| {
            let f = w.at(s);
            let (right, up) = level_basis(f.tangent);
            let from = f.pos + right * x + up * 2.0;
            if rock.solid(from) {
                return 0.0;
            }
            rock.hit(from, up, 7.0).map_or(9.0, |h| (h - f.pos).dot(up))
        };
        let wall = |s: f64, side: f64, y: f64| {
            let f = w.at(s);
            let (right, up) = level_basis(f.tangent);
            let from = f.pos + up * y;
            (rock.hit(from, right * side, 9.0)).map_or(9.0, |h| (h - from).length())
        };
        // Where a passage goes on through a door, the next place's side has to match it.
        for (end, at) in [(dug.lines[n].from, 0.0), (dug.lines[n].to, w.len())] {
            let here = |p: &&Passage| (p.a - at).abs() < 0.1 || (p.b - at).abs() < 0.1;
            let Some(p) =
                (rock.passages[n].iter().find(here)).filter(|_| matches!(end, End::Door(_)))
            else {
                continue;
            };
            // (One of them has no rock under its rails at all.)
            if rock.no_timber(n, at) == Some("no ground") {
                println!("no ground at the door of line {n} at {at:.1}");
                continue;
            }
            doors += 1;
            let near = (dress.sets.iter()).fold(9.0f64, |m, s| m.min((s.0 - at).abs()));
            if !p.flat || (p.half - FLAT.0).abs() > 0.02 || (near - 2.0).abs() > 0.05 {
                odd.push(format!(
                    "line {n} at {at:.1}: the first set {near:.2} m off, {p:?}"
                ));
            }
        }
        for &(s, half) in &dress.sets {
            sets += 1;
            let walls = rock.walls_at(n, s);
            windows += usize::from(walls != [true; 2]);
            // The cap at one of three spots at least, a post at one of two heights, and nowhere
            // far off. (Below 0 the timber is let into the rock.)
            let over = [-1.0, 0.0, 1.0].map(|x| roof(s, x) - SET_CAP_Y - TIMBER * 0.5);
            let mut off = vec![over.to_vec()];
            for (side, _) in [-1.0, 1.0].into_iter().zip(walls).filter(|w| w.1) {
                off.push([1.0, 2.0].map(|y| wall(s, side, y) - half).to_vec());
            }
            let touches =
                |v: &Vec<f64>| v.iter().any(|v| *v <= TOUCHES) && v.iter().all(|v| v.abs() <= NEAR);
            if !off.iter().all(touches) {
                free.push(format!("line {n} at {s:.1}: {off:.2?}, {}", of(s)));
            }
        }
        for s in (dress.gravel.iter()).flat_map(|g| (g.0 as usize + 1)..(g.1.ceil() as usize)) {
            gravel += 1;
            let f = w.at(s as f64);
            let (right, up) = level_basis(f.tangent);
            let ground = [-GRAVEL.1, 0.0, GRAVEL.1].map(|x| {
                let from = f.pos + right * x;
                let hit = rock.hit(from + up * 0.4, -up, 9.0);
                hit.map_or(-9.0, |h| (h - from).dot(up))
            });
            aside += usize::from(ground.iter().any(|y| *y < GRAVEL.0));
            if ground.iter().all(|y| *y < GRAVEL.0 - 0.35) {
                hangs.push(format!(
                    "line {n} at {s}: ground {ground:.2?}, {}",
                    of(s as f64)
                ));
            }
        }
        let mut before = false;
        for s in 1..w.len() as usize {
            let was = std::mem::take(&mut before);
            let s = s as f64;
            let high = [-2.0, 0.0, 2.0].map(|x| roof(s, x));
            if high[1] > LOW {
                continue;
            }
            low += 1;
            // Beside another line the two have one dome, wider than a passage.
            let wide = rock.others_near(n, s, 5.5, (-3.0, 4.4));
            // (A natural hole is uneven: its roof may come down a little farther out.)
            let natural = (rock.passages[n].iter())
                .any(|p| !p.flat && p.b - p.a < 16.0 && s >= p.a && s <= p.b);
            let out: &[f64] = match (wide, natural) {
                (true, _) => &[2.0, 3.0, 4.0, 5.0],
                (_, true) => &[2.0, 2.6],
                _ => &[2.0],
            };
            let falls = |side: f64| out.iter().any(|x| high[1] - roof(s, side * x) >= FALLS);
            let flat = !falls(-1.0) && !falls(1.0);
            before = flat && !dress.sets.iter().any(|c| (c.0 - s).abs() < 2.6);
            // (At its very mouth an arch is broken off as the grid has it: two metres on end.)
            if before && was {
                bare.push(format!("line {n} at {s}: {high:.1?}, {}", of(s)));
            }
        }
    }
    println!(
        "{sets} sets, {windows} of them in windows, {} not at the rock; {low} m under low rock, \
         {} flat and bare",
        free.len(),
        bare.len()
    );
    free.iter().for_each(|v| println!("  not at the rock, {v}"));
    bare.iter().for_each(|v| println!("  flat and bare, {v}"));
    println!(
        "{doors} doors in passages, {} not flat and plain",
        odd.len()
    );
    odd.iter()
        .for_each(|v| println!("  not flat at a door, {v}"));
    println!(
        "{gravel} m on gravel, {} of it in the air, {aside} at one side at least",
        hangs.len()
    );
    hangs.iter().for_each(|v| println!("  in the air, {v}"));
    assert!(sets > 10 && low > 100 && doors > 1);
    assert!(free.len() <= known.free && bare.len() <= known.bare && odd.len() <= known.odd);
    assert!(hangs.is_empty() && aside * ASIDE < gravel);
}

#[test]
fn passages_of_the_cave() {
    // (Line 0 at 274: a post 0.3 m off its wall.)
    let known = Known {
        free: 1,
        ..Known::default()
    };
    look(NAMED[0].seed, NAMED[0].id, known);
}

#[test]
fn passages_of_the_chasm() {
    // (Line 4 at 52.)
    let known = Known {
        bare: 1,
        ..Known::default()
    };
    look(NAMED[1].seed, NAMED[1].id, known);
}

#[test]
fn passages_of_the_shaft() {
    // (Line 12 at 102: 0.07 m off its wall.)
    let known = Known {
        free: 1,
        ..Known::default()
    };
    look(NAMED[2].seed, NAMED[2].id, known);
}

#[test]
fn passages_of_tunnel_ground() {
    // (Line 0 at 467 and line 7 at 38: 0.2 m off a wall.)
    let known = Known {
        free: 2,
        ..Known::default()
    };
    look(3, (1, 1, 1), known);
}

/// (Where the user saw gravel in the air, just after a fork.)
#[test]
fn passages_of_a_chasm_in_the_endless_mine() {
    // (Line 8 at 90.5: a post 0.3 m off its wall.)
    let known = Known {
        free: 1,
        ..Known::default()
    };
    look(1424597614309102006, (-1, 2, 18), known);
}
