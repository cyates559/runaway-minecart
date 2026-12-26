//! No face of the rock as it is drawn stands in the cart's way that small pieces alone would not
//! put there: not a big piece, and not what joins big ones to small ones (`fresh-eyes`,
//! 2026-12-25: a dark plate right across the rails of the chasm, which the cart went through).

use std::collections::{BTreeMap, HashMap, HashSet};

use glam::DVec3;
use minecart_gen::density::level_basis;
use minecart_gen::mine::rock::{drawn, Digging, Drawn, Look, Rock, CHUNK};
use minecart_gen::mine::{Id, Places, Settings, NAMED};

/// The cart's room: so far to either side of the rails' middle, and from here to there over them.
const WIDE: f64 = 1.1;
const HIGH: (f64, f64) = (0.15, 2.5);
/// Faces are looked at in spots so far apart, metres.
const APART: f64 = 0.15;

fn look(seed: u64, id: Id) {
    let places = Places::new(seed);
    let dug = places.dig(id, &Settings::default());
    let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
    // Every metre of rails by where it is.
    let bin = |p: DVec3| (p / 4.0).floor().as_ivec3().to_array();
    let mut near: HashMap<[i32; 3], Vec<(usize, f64, DVec3)>> = HashMap::new();
    for (n, w) in rock.ways.iter().enumerate() {
        for q in &w.samples {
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
    look(NAMED[0].seed, NAMED[0].id);
}

#[test]
fn nothing_across_the_rails_of_the_chasm() {
    look(NAMED[1].seed, NAMED[1].id);
}

#[test]
fn nothing_across_the_rails_of_the_shaft() {
    look(NAMED[2].seed, NAMED[2].id);
}

#[test]
fn nothing_across_the_rails_of_tunnel_ground() {
    look(3, (1, 1, 1));
}
