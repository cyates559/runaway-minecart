//! No face of the rock as it is drawn stands in the cart's way that small pieces alone would not
//! put there: not a big piece, and not what joins big ones to small ones (`fresh-eyes`,
//! 2026-12-25: a dark plate right across the rails of the chasm, which the cart went through).

use std::collections::{BTreeMap, HashMap, HashSet};

use glam::DVec3;
use minecart_gen::density::level_basis;
use minecart_gen::mine::dress::Dress;
use minecart_gen::mine::rock::{drawn, small_blocks, Digging, Drawn, Look, Rock, CHUNK};
use minecart_gen::mine::{Id, Places, Settings, NAMED};

/// The cart's room: so far to either side of the rails' middle, and from here to there over them.
const WIDE: f64 = 1.1;
const HIGH: (f64, f64) = (0.15, 2.5);
/// Faces are looked at in spots so far apart, metres.
const APART: f64 = 0.15;

/// The gravel beside the rails reaches so far from their middle, its last loose stones with it,
/// and its foot lies this far under them, metres (`app/bed_edge.rs`, `app/terrain.rs`).
const GRAVEL: (f64, [f64; 2]) = (1.75, [-0.46, -0.9]);

/// It is laid on the rock of the finest cells, and is a plain bar from afar: under all of it the
/// rock is drawn in those, however far off the eye is, or it would hang in the air or drown.
/// (`known`: at so many spots it is not, still to be mended.)
fn gravel_lies_on_small_pieces(rock: &Rock, known: usize) {
    let of = |n: usize| Dress::of(rock, n, (0.0, rock.ways[n].len()));
    let small = small_blocks(&rock.ways, of);
    let unit = CHUNK / 4.0;
    let (mut on, mut off) = (0, Vec::new());
    for (n, w) in rock.ways.iter().enumerate() {
        for (a, b) in of(n).gravel {
            for i in 0..=((b - a) / 0.5) as usize {
                let s = a + 0.5 * i as f64;
                let f = w.at(s);
                for x in [-1.0, -0.6, 0.0, 0.6, 1.0] {
                    for y in GRAVEL.1 {
                        let p = f.pos + f.right * (x * GRAVEL.0) + f.up * y;
                        let block = (p / unit).floor().as_i64vec3().to_array();
                        on += 1;
                        if !small.contains(&block) {
                            off.push((n, s, x));
                        }
                    }
                }
            }
        }
    }
    println!("{on} spots under gravel, on big pieces of rock: {off:.1?}");
    assert!(off.len() <= known, "gravel lies on big pieces of rock");
}

fn look(seed: u64, id: Id, known: usize) {
    let places = Places::new(seed);
    let dug = places.dig(id, &Settings::default());
    let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
    gravel_lies_on_small_pieces(&rock, known);
    // Every metre of rails by where it is.
    let bin = |p: DVec3| (p / 4.0).floor().as_ivec3().to_array();
    let mut near: HashMap<[i32; 3], Vec<(usize, f64, DVec3)>> = HashMap::new();
    for (n, w) in rock.ways.iter().enumerate() {
        for q in w.samples.iter() {
            for k in 0..27 {
                let off = DVec3::new((k % 3) as f64, (k / 3 % 3) as f64, (k / 9) as f64) - 1.0;
                near.entry(bin(q.frame.pos + off * 4.0))
                    .or_default()
                    .push((n, q.s, q.frame.pos));
            }
        }
    }
    // The line and the metre whose cart would meet a spot, how high it is and how far aside.
    let in_the_way = |p: DVec3| -> Option<(usize, f64, f64, f64)> {
        near.get(&bin(p))?.iter().find_map(|&(n, s, at)| {
            let v = p - at;
            if v.length_squared() > 8.0 {
                return None;
            }
            let f = rock.ways[n].at(s);
            let (right, up) = level_basis(f.tangent);
            let (x, y) = (v.dot(right).abs(), v.dot(up));
            let hit = v.dot(f.tangent).abs() < 0.15 && x < WIDE && (HIGH.0..HIGH.1).contains(&y);
            hit.then_some((n, s, y, x))
        })
    };
    // By line and metre: how high the rock reaches there, and how near the middle.
    type Found = BTreeMap<(usize, i64), (f64, f64)>;
    let find = |chunks: Vec<Drawn>| {
        let mut found = Found::new();
        for t in chunks.iter().flat_map(Drawn::faces) {
            let (a, b) = (t[1] - t[0], t[2] - t[0]);
            let n = (a.length().max(b.length()) / APART).ceil().max(1.0) as usize;
            let spots = (0..=n).flat_map(|i| (0..=n - i).map(move |j| (i, j)));
            let k = 1.0 / n as f64;
            for (i, j) in spots {
                let p = t[0] + a * (i as f64 * k) + b * (j as f64 * k);
                if let Some((n, s, y, x)) = in_the_way(p) {
                    let most = found.entry((n, s.round() as i64)).or_insert((y, x));
                    *most = (most.0.max(y), most.1.min(x));
                }
            }
        }
        found
    };
    let found = find(rock.drawn(|_| {}));
    if found.is_empty() {
        println!("{seed}:{id:?}: no rock in the cart's room");
        return;
    }
    // All of it in small pieces.
    let (lo, hi) = rock.reach();
    let unit = CHUNK / 4.0;
    let (a, b) = (
        (lo / unit).floor().as_i64vec3() - 8,
        (hi / unit).ceil().as_i64vec3() + 8,
    );
    let all: HashSet<[i64; 3]> = (a.x..b.x)
        .flat_map(|x| (a.y..b.y).flat_map(move |y| (a.z..b.z).map(move |z| [x, y, z])))
        .collect();
    let small = find(drawn(&rock, (lo, hi), &all, |_| {}));
    let more: Vec<_> = found.iter().filter(|f| !small.contains_key(f.0)).collect();
    println!(
        "{seed}:{id:?}: rock in the cart's room at {} metres, at {} in small pieces alone; only as \
         it is drawn (line, metre), (how high, how near the middle): {more:.2?}",
        found.len(),
        small.len()
    );
    assert!(
        more.is_empty(),
        "big pieces of rock stand in the cart's way"
    );
}

#[test]
fn nothing_across_the_rails_of_the_cave() {
    look(NAMED[0].seed, NAMED[0].id, 0);
}

#[test]
fn nothing_across_the_rails_of_the_chasm() {
    look(NAMED[1].seed, NAMED[1].id, 0);
}

#[test]
fn nothing_across_the_rails_of_the_shaft() {
    look(NAMED[2].seed, NAMED[2].id, 0);
}

#[test]
fn nothing_across_the_rails_of_tunnel_ground() {
    // (One corner of the bed, line 4 at 75.5.)
    look(3, (1, 1, 1), 2);
}
