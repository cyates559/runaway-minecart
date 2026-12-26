//! What drawing the rock of a place is made of, seconds of one thread (pane `endless-2`):
//! `--example faces_cost -- <mine> ...`, the places of `ahead_cost`.

#[path = "shown/worked.rs"]
mod worked;

use minecart_gen::hands::alone;
use minecart_gen::mesh::ChunkMesh;
use minecart_gen::mine::dress::Dress;
use minecart_gen::mine::rock::{drawn, small_blocks, Digging, Look, Rock};
use minecart_gen::mine::{Id, Places, Settings};
use worked::worked;

fn main() {
    let all: Vec<u64> = std::env::args()
        .skip(1)
        .map(|a| a.parse().unwrap())
        .collect();
    std::thread::scope(|s| {
        for seed in all {
            s.spawn(move || alone(|| one(seed)));
        }
    });
}

fn one(seed: u64) {
    let k = seed as i64 - 1;
    let id: Id = (k % 5, k / 5 % 4, 1 + k * 5 % 12);
    let places = Places::new(seed);
    let dug = places.dig(id, &Settings::default());
    let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
    let time = |t: &mut f64| {
        let was = std::mem::replace(t, worked().0);
        *t - was
    };
    let mut t = worked().0;
    let dress = |n: usize| Dress::of(&rock, n, (0.0, rock.ways[n].len()));
    let all: Vec<Dress> = (0..rock.ways.len()).map(dress).collect();
    let a = time(&mut t);
    let small = small_blocks(&rock.ways, |n| all[n].clone());
    let b = time(&mut t);
    let drawn = drawn(&rock, rock.reach(), &small, |_: &mut ChunkMesh| {});
    let c = time(&mut t);
    let faces: usize = drawn.iter().map(|d| d.faces().count()).sum();
    // (A mark over every point, normal and colour, to see that a quicker way draws the same.)
    let mark = drawn.iter().fold(0xcbf2_9ce4_8422_2325, |h: u64, d| {
        let m = &d.mesh;
        let all = m.positions.iter().chain(&m.normals).chain(&m.colors);
        all.flatten().fold(h, |h, v| {
            (h ^ u64::from(v.to_bits())).wrapping_mul(0x0100_0000_01b3)
        })
    });
    println!(
        "mine {seed} {:?}: dress {a:.1}, small blocks {b:.1} ({}), drawn {c:.1} ({} chunks, {faces} faces), mark {mark:016x}",
        dug.kind,
        small.len(),
        drawn.len()
    );
    let mut t = worked().0;
    let seen = minecart_gen::mine::ahead::sights(&rock, &(all, drawn), 205.0);
    println!(
        "  mine {seed}: looks {:.1} s, mark {:016x}",
        time(&mut t),
        seen.mark()
    );
}
