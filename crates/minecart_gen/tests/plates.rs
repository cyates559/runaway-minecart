//! No face of the rock as it is drawn stands in the cart's way: not the rock's own, and not the
//! strips that close the gaps between its chunks (`fresh-eyes`, 2026-12-25: a dark plate right
//! across the rails of the chasm, which the cart went through).

use std::collections::{BTreeMap, HashMap};

use glam::{DVec3, Vec3};
use minecart_gen::density::level_basis;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{Id, Places, Settings, NAMED};
use minecart_gen::supports::Rock as _;

/// The cart's room: so far to either side of the rails' middle, and from here to there over them.
const WIDE: f64 = 1.1;
const HIGH: (f64, f64) = (0.15, 2.5);
/// Faces are looked at in spots so far apart, metres.
const APART: f64 = 0.15;
/// So much of the strips may stand in the open in a whole place, square metres.
const MOST_OPEN: f64 = 10.0;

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
    // By line, metre and whether it is a strip: how high it reaches, and how near the middle.
    type Found = BTreeMap<(usize, i64, bool), (f64, f64)>;
    let mut found: Vec<Found> = vec![Found::new(); 3];
    // Strips of the finest cells that come out of the rock again: square metres, and where.
    let (mut open, mut strips, mut worst) = (0.0f64, 0.0f64, (0.0, DVec3::ZERO));
    let free = |p: DVec3| {
        let off = [
            DVec3::X,
            -DVec3::X,
            DVec3::Y,
            -DVec3::Y,
            DVec3::Z,
            -DVec3::Z,
        ];
        !rock.solid(p) && off.iter().all(|o| !rock.solid(p + *o * 0.25))
    };
    for chunk in rock.drawn(|_| {}) {
        for (level, mesh) in chunk.levels.iter().enumerate() {
            for (t, at) in mesh.positions.as_chunks::<3>().0.iter().zip(0..) {
                let t = t.map(|v| Vec3::from(v).as_dvec3());
                let (a, b) = (t[1] - t[0], t[2] - t[0]);
                // A strip has the normal of the face it hangs from, and goes along it.
                let normal = Vec3::from(mesh.normals[3 * at]).as_dvec3();
                let strip = a.cross(b).normalize_or_zero().dot(normal).abs() < 0.5;
                let n = (a.length().max(b.length()) / APART).ceil().max(1.0) as usize;
                let spots = (0..=n).flat_map(|i| (0..=n - i).map(move |j| (i, j)));
                let k = 1.0 / n as f64;
                for (i, j) in spots {
                    let p = chunk.mid + t[0] + a * (i as f64 * k) + b * (j as f64 * k);
                    if let Some((n, s, y, x)) = in_the_way(p) {
                        let most = found[level]
                            .entry((n, s.round() as i64, strip))
                            .or_insert((y, x));
                        *most = (most.0.max(y), most.1.min(x));
                    }
                }
                if strip && level == 0 {
                    let area = a.cross(b).length() * 0.5;
                    strips += area;
                    if area > 0.05 && free(chunk.mid + t[0] + (a + b) / 3.0) {
                        open += area;
                        if area > worst.0 {
                            worst = (area, chunk.mid + t[0]);
                        }
                    }
                }
            }
        }
    }
    for (level, of) in found.iter().enumerate() {
        let strips = of.keys().filter(|f| f.2).count();
        println!(
            "{seed}:{id:?}, cells {level}: {strips} metres with a strip in the way, {} with rock",
            of.len() - strips
        );
        for ((n, s, strip), (y, x)) in of.iter().filter(|f| level == 0 || f.0 .2) {
            let what = if *strip { "strip" } else { "rock" };
            println!(
                "  line {n} at {s}: {what}, up to {y:.2} over the rails, {x:.2} from the middle"
            );
        }
    }
    println!("{seed}:{id:?}: {open:.1} of {strips:.0} m2 of strips stand in the open, the largest {worst:.1?}");
    // (In the wider cells, seen from 32 m on, the rock itself lies up to a cell beside its place,
    // and a few strips with it: printed, not asked.)
    let across = found[0].keys().filter(|f| f.2).count();
    assert_eq!(across, 0, "strips between chunks stand in the cart's way");
    assert!(open < MOST_OPEN, "strips between chunks stand in the open");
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
