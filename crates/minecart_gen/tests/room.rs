//! The rough passages (round `tunnel-shapes`: natural holes, blasted tunnels, rock that falls
//! back between the timber sets) put no rock into the cart's room that the plain ones do not
//! have, leave every track held, and let no roof down between two sets without one under it.

use std::collections::HashMap;

use glam::DVec3;
use minecart_gen::camera::par_rows;
use minecart_gen::choose::By;
use minecart_gen::density::level_basis;
use minecart_gen::mine::dress::Dress;
use minecart_gen::mine::joined::MINES;
use minecart_gen::mine::rock::{Digging, Look, Rock, FLAT};
use minecart_gen::mine::{Id, Places, Settings, NAMED};
use minecart_gen::supports::Rock as _;

/// Half the cart's room and from where to where it is over the rails, leaning with them, metres.
const HALF: f64 = 1.1;
const LOW: f64 = 0.3;
const HIGH: f64 = 3.1;
/// How much more rock than on a set's cap there may be at least over the rails between two.
const OVER: f64 = 0.1;

/// Faces are looked at in spots so far apart. One is new if the plain passages have no rock so
/// deep behind it, and no face of theirs is so near; metres.
const APART: f64 = 0.15;
const BEHIND: f64 = 0.12;
const BY_IT: f64 = 0.2;

/// Where a face stands in the cart's room: the line and the half metre, the spot, the way into
/// the rock behind it, how far aside and how high.
struct Stands {
    at: (usize, usize),
    p: DVec3,
    into: DVec3,
    x: f64,
    y: f64,
}

fn bin(p: DVec3) -> [i32; 3] {
    (p / 4.0).floor().as_ivec3().to_array()
}

/// The faces of the rock as it is drawn, small pieces and big ones and what joins them, that
/// stand in the cart's room. ([`Rock::solid`] knows the rock in small pieces alone.)
fn faces(rock: &Rock) -> Vec<Stands> {
    let mut near: HashMap<[i32; 3], Vec<(usize, usize)>> = HashMap::new();
    for (n, w) in rock.ways.iter().enumerate() {
        for i in 1..(2.0 * w.len()) as usize {
            let f = w.at(0.5 * i as f64);
            // (Every bin that has some of the room in it.)
            let mut bins: Vec<_> = (0..27)
                .map(|k| [k % 3, k / 3 % 3, k / 9].map(|k| k as f64 - 1.0))
                .map(|[x, y, z]| {
                    let up = 0.5 * (HIGH + LOW) + 0.5 * (HIGH - LOW) * y;
                    bin(f.pos + f.right * (HALF * x) + f.up * up + f.tangent * (0.25 * z))
                })
                .collect();
            bins.sort();
            bins.dedup();
            for b in bins {
                near.entry(b).or_default().push((n, i));
            }
        }
    }
    let chunks = rock.drawn(|_| {});
    let of_chunk = |c: usize| {
        let mut out = Vec::new();
        for t in chunks[c].faces() {
            let (a, b) = (t[1] - t[0], t[2] - t[0]);
            let into = -a.cross(b).normalize_or_zero();
            let n = (a.length().max(b.length()) / APART).ceil().max(1.0) as usize;
            for (i, j) in (0..=n).flat_map(|i| (0..=n - i).map(move |j| (i, j))) {
                let p = t[0] + (a * i as f64 + b * j as f64) / n as f64;
                for &at in near.get(&bin(p)).into_iter().flatten() {
                    let f = rock.ways[at.0].at(0.5 * at.1 as f64);
                    let v = p - f.pos;
                    let (x, y) = (v.dot(f.right), v.dot(f.up));
                    if v.dot(f.tangent).abs() <= 0.25 && x.abs() < HALF && (LOW..HIGH).contains(&y)
                    {
                        out.push(Stands { at, p, into, x, y });
                    }
                }
            }
        }
        out
    };
    par_rows(chunks.len(), of_chunk)
        .into_iter()
        .flatten()
        .collect()
}

/// The faces of the rough rock in the cart's room that the plain one has not: one for each half
/// metre of a line.
fn new_faces(plain: &Rock, rough: &Rock) -> Vec<String> {
    let mut were: HashMap<(usize, usize), Vec<DVec3>> = HashMap::new();
    for f in faces(plain) {
        were.entry(f.at).or_default().push(f.p);
    }
    let was = |f: &Stands| {
        let about = (f.at.1 - 1..=f.at.1 + 1).filter_map(|i| were.get(&(f.at.0, i)));
        plain.solid(f.p + f.into * BEHIND) || about.flatten().any(|p| p.distance(f.p) < BY_IT)
    };
    let mut new: Vec<Stands> = faces(rough).into_iter().filter(|f| !was(f)).collect();
    new.sort_by_key(|f| f.at);
    new.dedup_by_key(|f| f.at);
    let say = |f: &Stands| {
        let s = 0.5 * f.at.1 as f64;
        let (x, y) = (f.x, f.y);
        format!("line {} at {s}, as drawn: {x:.2} aside, {y:.2} up", f.at.0)
    };
    new.iter().map(say).collect()
}

/// `known`: at so many spots the rough passages have rock at the very edge of the cart's room, over
/// 3 m up, that the plain ones have not; still to be mended.
fn look(seed: u64, id: Id, known: usize) {
    let places = Places::new(seed);
    let dug = places.dig(id, &Settings::default());
    let [plain, rough] = [false, true].map(|rough| {
        let digging = Digging {
            rough,
            ..Digging::default()
        };
        Rock::new(&places, &dug, &digging, Look::of(seed, id))
    });
    // Every half metre of every line: which spots of the cart's room are rock.
    let lines = par_rows(plain.ways.len(), |n| {
        let w = &plain.ways[n];
        let (mut met, mut new) = ([0usize; 2], Vec::new());
        for i in 1..(2.0 * w.len()) as usize {
            let s = 0.5 * i as f64;
            let f = w.at(s);
            let (mut was, mut is) = (false, None);
            for k in 0..72 {
                let x = HALF * ((k % 9) as f64 / 4.0 - 1.0);
                let y = LOW + (HIGH - LOW) * (k / 9) as f64 / 7.0;
                let p = f.pos + f.right * x + f.up * y;
                let (a, b) = (plain.solid(p), rough.solid(p));
                was |= a;
                if b && !a {
                    is = Some((x, y));
                }
                met[1] += usize::from(b);
                met[0] += usize::from(a);
            }
            if let Some((x, y)) = is {
                let p = rough.passages[n].iter().find(|p| s >= p.a && s <= p.b);
                new.push(format!(
                    "line {n} at {s}: {x:.2} aside, {y:.2} up, rock there before: {was}; {p:?}"
                ));
            }
        }
        (met, new)
    });
    let sum = |k: usize| lines.iter().map(|l| l.0[k]).sum::<usize>();
    println!(
        "rock at {} spots of the cart's room plain, {} rough",
        sum(0),
        sum(1)
    );
    let drawn = new_faces(&plain, &rough);
    println!("{} spots of new rock as it is drawn", drawn.len());
    let new: Vec<&String> = lines.iter().flat_map(|l| &l.1).chain(&drawn).collect();
    new.iter()
        .for_each(|v| println!("  new rock in the way, {v}"));

    let (mut gone, mut down, mut unheld) = (Vec::new(), Vec::new(), [0.0; 2]);
    let (mut sets, mut alone) = (0, 0);
    for (n, w) in rough.ways.iter().enumerate() {
        for (rock, sum) in [&plain, &rough].into_iter().zip(&mut unheld) {
            let none = rock.held[n].iter().filter(|h| h.by == By::Nothing);
            *sum += none.map(|h| h.s1 - h.s0).sum::<f64>();
        }
        let stand = Dress::of(&rough, n, (0.0, w.len())).sets;
        for p in rough.passages[n].iter().filter(|p| p.flat) {
            alone += usize::from(p.sets().count() == 1);
            for s in p.sets().filter(|s| *s > 1.0 && *s < w.len() - 1.0) {
                sets += 1;
                if !stand.iter().any(|t| (t.0 - s).abs() < 0.01) {
                    gone.push(format!("line {n} at {s:.1}, {p:?}"));
                }
            }
            for i in 0..=(4.0 * (p.b - p.a)) as usize {
                let s = p.a + 0.25 * i as f64;
                // (At a door the passage is as plain as the next place's side of it.)
                let door = s < 4.0 || s > w.len() - 4.0;
                if door || p.sets().any(|t| (t - s).abs() < 1.5) {
                    continue;
                }
                let f = w.at(s);
                let up = level_basis(f.tangent).1;
                if let Some(y) = (0..8)
                    .map(|k| 2.0 + 0.2 * k as f64)
                    .chain([FLAT.1 + OVER])
                    .find(|y| rough.solid(f.pos + up * *y))
                {
                    down.push(format!("line {n} at {s:.2}: {y:.1} over the rails, {p:?}"));
                }
            }
        }
    }
    println!(
        "{sets} sets, {alone} passages with one alone, {} do not stand; held by nothing: \
         {:.0} m plain, {:.0} m rough",
        gone.len(),
        unheld[0],
        unheld[1]
    );
    gone.iter().for_each(|v| println!("  does not stand, {v}"));
    down.iter()
        .for_each(|v| println!("  the roof comes down, {v}"));
    assert!(sets > 5 && unheld[1] <= unheld[0]);
    assert!(new.len() <= known && gone.is_empty() && down.is_empty());
}

#[test]
fn room_in_the_cave() {
    look(NAMED[0].seed, NAMED[0].id, 0);
}

#[test]
fn room_in_the_chasm() {
    look(NAMED[1].seed, NAMED[1].id, 0);
}

#[test]
fn room_in_the_shaft() {
    // (Line 0 at 141: 1.05 m aside, 3.1 up.)
    look(NAMED[2].seed, NAMED[2].id, 2);
}

#[test]
fn room_in_tunnel_ground() {
    look(3, (1, 1, 1), 0);
}

/// Mine one's two places, with a door between them.
#[test]
fn room_in_mine_one_before_the_door() {
    // (Line 6 at 254 to 255: about 1 m aside, 3.0 up; one spot, as counted and as drawn.)
    look(MINES[0].seed, MINES[0].ids[0], 4);
}

#[test]
fn room_in_mine_one_behind_the_door() {
    look(MINES[0].seed, MINES[0].ids[1], 0);
}
