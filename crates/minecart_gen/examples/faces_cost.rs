//! What drawing the rock of a place is made of, seconds of one thread (pane `endless-2`):
//! `--example faces_cost -- <mine> ...`, the places of `ahead_cost`.

#[path = "shown/worked.rs"]
mod worked;

use minecart_gen::hands::alone;
use std::cell::Cell;

use glam::DVec3;
use minecart_gen::mesh::{BlockClass, ChunkMesh, Field};
use minecart_gen::mine::dress::Dress;
use minecart_gen::mine::rock::{drawn, small_blocks, Digging, Look, Painted, Rock};
use minecart_gen::mine::{Id, Places, Settings};
use worked::worked;

/// The rock, with a watch on every question to it.
struct Watched<'a>(&'a Rock, [Cell<(u64, u64)>; 4]);
// SAFETY: only ever asked by one thread (`alone`).
unsafe impl Sync for Watched<'_> {}
impl Watched<'_> {
    fn watch<T>(&self, k: usize, f: impl FnOnce() -> T) -> T {
        let t = std::time::Instant::now();
        let out = f();
        let (n, ns) = self.1[k].get();
        self.1[k].set((n + 1, ns + t.elapsed().as_nanos() as u64));
        out
    }
}
impl Field for Watched<'_> {
    fn density(&self, p: DVec3) -> f64 {
        self.watch(0, || Field::density(self.0, p))
    }
    fn exact_cut(&self, a: DVec3, b: DVec3) -> Option<f64> {
        self.watch(1, || self.0.exact_cut(a, b))
    }
    fn classify(&self, c: DVec3, r: f64) -> BlockClass {
        self.watch(2, || self.0.classify(c, r))
    }
    fn shade(&self, p: DVec3, n: DVec3) -> [f32; 3] {
        self.0.shade(p, n)
    }
}
impl Painted for Watched<'_> {
    fn painted(&self, p: DVec3, n: DVec3, s: &dyn Fn(DVec3) -> bool, c: f64) -> [f32; 3] {
        self.watch(3, || self.0.painted(p, n, s, c))
    }
}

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
    let w = Watched(&rock, Default::default());
    let t = std::time::Instant::now();
    drawn_again(&w, &small);
    println!(
        "  again {:.1} s; density, cut, classify, painted (which asks density): {}",
        t.elapsed().as_secs_f64(),
        w.1.map(|c| format!("{} {:.1} s", c.get().0, c.get().1 as f64 / 1e9))
            .join(", ")
    );
}

fn drawn_again(w: &Watched, small: &minecart_gen::mine::rock::Blocks) {
    drawn(w, w.0.reach(), small, |_: &mut ChunkMesh| {});
}
