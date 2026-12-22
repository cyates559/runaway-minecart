//! The hollows of the one world on paper (round W2, first look): no track, no window. The
//! page has the dial at three places with the same amount everywhere (few, some, many), and
//! one wide map of the world as it is meant: the amount changing by region.
//!
//! ```text
//! cargo run --release -p minecart_gen --example hollows -- --seed 1 --out screenshots/w2/ribbon
//! ```
//!
//! For each setting (`--set few|some|many`, all three by default) it writes
//! `<set>_top.png` (seen from above through one layer of the world), `<set>_side.png` (seen
//! from the side through a slab 30 m thick), `<set>_<kind>.png` (a view from inside one hollow
//! of each kind, taken by the game's headless camera, `minecart_gen::camera`) and one
//! `index.html` with the pictures and the numbers: how much of the world is air, how much of
//! that air is within a support's reach, how connected it is, and what the rock costs to
//! build. `--no-views` and `--no-cost` skip the slow parts. `--slopes` measures how a cave
//! runs for a descending track instead. `--md` prints the numbers as Markdown (headings,
//! tables, paragraphs) ready to paste into the notes, the timings on stderr.

use std::time::Instant;

use glam::DVec3;
use minecart_gen::camera::{par_rows as rows, snapshot_field};
use minecart_gen::density::{DensityField, DensityParams};
use minecart_gen::hollows::{HollowParams, Hollows, Kind, Region};
use minecart_gen::mesh::{mesh_chunk_styled, BlockClass, ChunkCoord, Field, MeshStyle};
use minecart_gen::replay::write_png;

/// The reaches (DECISIONS 2026-12-20): a trestle's floor, a bracket's wall, the widest gap.
const FLOOR_REACH: f64 = 16.0;
const WALL_REACH: f64 = 6.5;
const GAP_REACH: f64 = 36.0;

/// The piece of world every picture and number is taken from, metres.
const BOX_ACROSS: f64 = 1200.0;
const BOX_DEEP: f64 = 700.0;
/// The game's rock grid.
const CELL: f64 = 0.8;

fn colour(k: Kind) -> [u8; 3] {
    match k {
        Kind::Cave => [240, 190, 70],
        Kind::Cavern => [90, 170, 250],
        Kind::Chasm => [235, 95, 200],
        Kind::Sited => [110, 225, 120],
    }
}

fn index(k: Kind) -> usize {
    Kind::ALL.iter().position(|x| *x == k).unwrap()
}

fn blend(a: [u8; 3], b: [u8; 3], t: f64) -> [u8; 3] {
    let m = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t.clamp(0.0, 1.0)) as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2])]
}

const ROCK: [u8; 3] = [34, 32, 36];

/// A picture through a slab: each pixel is 2 m, coloured by the kind with the most air along
/// the line of sight, brighter the more air there is. `at(u, v, w)` gives the world point.
fn xray(
    region: &Region,
    w: usize,
    h: usize,
    depth: f64,
    at: impl Fn(f64, f64, f64) -> DVec3 + Sync,
) -> Vec<[u8; 3]> {
    let lines = rows(h, |j| {
        (0..w)
            .map(|i| {
                let mut air = [0.0f64; 4];
                let mut d = 1.0;
                while d < depth {
                    if let Some(k) = region.at(at(i as f64 * 2.0 + 1.0, j as f64 * 2.0 + 1.0, d)) {
                        air[index(k)] += 2.0;
                    }
                    d += 2.0;
                }
                let (best, most) =
                    air.iter()
                        .enumerate()
                        .fold((0, 0.0), |b, (i, a)| if *a > b.1 { (i, *a) } else { b });
                let mut c = if most > 0.0 {
                    blend(ROCK, colour(Kind::ALL[best]), 0.45 + 0.55 * most / 14.0)
                } else {
                    ROCK
                };
                // A faint line every 100 m.
                if (i * 2) % 100 == 0 || (j * 2) % 100 == 0 {
                    c = blend(c, [120, 120, 130], 0.18);
                }
                c
            })
            .collect::<Vec<_>>()
    });
    // Two pixels a sample, so a metre is a pixel.
    let mut px = Vec::with_capacity(w * h * 4);
    for line in &lines {
        for _ in 0..2 {
            for c in line {
                px.push(*c);
                px.push(*c);
            }
        }
    }
    // A white bar 100 m long, bottom left.
    for y in (h * 2 - 22)..(h * 2 - 16) {
        for x in 20..120 {
            px[y * w * 2 + x] = [255, 255, 255];
        }
    }
    px
}

#[derive(Default, Clone, Copy)]
struct Tame {
    /// Points of air looked at.
    n: usize,
    /// A floor within a trestle's reach or a wall within a bracket's: held whichever way a
    /// track runs.
    held: usize,
    /// Neither, but some way across is a gap a bridge spans.
    gap: usize,
    /// Nothing reaches.
    out: usize,
}

/// Whether a track through `p` is held (a floor or a wall in reach) and, if not, whether it is
/// in a gap a bridge spans. A point of a cave, cavern or chasm is asked with the sited caverns
/// left out (`tame`): where one of those opens into a sited cavern the track is the sited
/// cavern's business.
fn tame_at(region: &Region, p: DVec3, tame: bool) -> (bool, bool) {
    let rock = |q: DVec3| {
        if tame {
            region.tame_sd(q).0 >= 0.0
        } else {
            region.sd(q).0 >= 0.0
        }
    };
    let floor = (1..=FLOOR_REACH as i32).any(|i| rock(p - DVec3::Y * i as f64));
    if floor {
        return (true, true);
    }
    let dirs: Vec<DVec3> = (0..16)
        .map(|a| {
            let a = a as f64 * std::f64::consts::FRAC_PI_8;
            DVec3::new(a.cos(), 0.0, a.sin())
        })
        .collect();
    let reach = |d: DVec3, max: f64| -> Option<f64> {
        let mut t = 0.5;
        while t <= max {
            if rock(p + d * t) {
                return Some(t);
            }
            t += 0.5;
        }
        None
    };
    if dirs.iter().any(|d| reach(*d, WALL_REACH).is_some()) {
        return (true, true);
    }
    // A gap: both ways along some line, no further apart than a braced bridge spans, the
    // track is held again: rock at the rails' height, or a floor a trestle can stand on (one
    // hollow opening under another, a chasm through a cavern's floor).
    let land = |d: DVec3, max: f64| -> Option<f64> {
        let mut t = 0.5;
        while t <= max {
            let q = p + d * t;
            if rock(q) || (1..=FLOOR_REACH as i32).any(|i| rock(q - DVec3::Y * i as f64)) {
                return Some(t);
            }
            t += 0.5;
        }
        None
    };
    let gap = (0..8).any(
        |i| match (land(dirs[i], GAP_REACH), land(-dirs[i], GAP_REACH)) {
            (Some(a), Some(b)) => a + b <= GAP_REACH,
            _ => false,
        },
    );
    (false, gap)
}

struct Counts {
    /// Grid points looked at, and those in air by kind.
    points: usize,
    air: [usize; 4],
    tame: [Tame; 4],
}

fn count(region: &Region) -> Counts {
    let step = 4.0;
    let (nx, ny) = ((BOX_ACROSS / step) as usize, (BOX_DEEP / step) as usize);
    let slabs = rows(nx, |i| {
        let mut air = [0usize; 4];
        let mut tame = [Tame::default(); 4];
        for j in 0..ny {
            for k in 0..nx {
                let p =
                    region.lo + DVec3::new(i as f64 + 0.5, j as f64 + 0.5, k as f64 + 0.5) * step;
                let Some(kind) = region.at(p) else { continue };
                air[index(kind)] += 1;
                // Only where a cart fits is asked what reaches it: 3 m of air overhead.
                if (1..=3).any(|i| region.at(p + DVec3::Y * i as f64).is_none()) {
                    continue;
                }
                let t = &mut tame[index(kind)];
                // Every other point each way is asked what reaches it.
                if i % 2 == 0 && j % 2 == 0 && k % 2 == 0 {
                    let (held, gap) = tame_at(region, p, kind != Kind::Sited);
                    t.n += 1;
                    if held {
                        t.held += 1;
                    } else if gap {
                        t.gap += 1;
                    } else {
                        t.out += 1;
                        if std::env::var("HOLLOWS_OUT").is_ok() && t.out % 40 == 1 {
                            eprintln!("   out of reach: {} at {p:.0}", kind.name());
                        }
                    }
                }
            }
        }
        (air, tame)
    });
    let mut c = Counts {
        points: nx * ny * nx,
        air: [0; 4],
        tame: [Tame::default(); 4],
    };
    for (air, tame) in slabs {
        for i in 0..4 {
            c.air[i] += air[i];
            c.tame[i].n += tame[i].n;
            c.tame[i].held += tame[i].held;
            c.tame[i].gap += tame[i].gap;
            c.tame[i].out += tame[i].out;
        }
    }
    c
}

/// How connected the air is: a box 800 m square and 400 m deep in 2 m cells, flood-filled
/// (cells joined by their faces). Systems of under 400 cubic metres are specks and left out.
struct Joined {
    systems: usize,
    /// Share of the air in the largest system, and in systems over 200 m from end to end.
    largest: f64,
    long: f64,
    /// The largest system's size from end to end, and the median system's, metres.
    largest_span: f64,
    median_span: f64,
    /// Systems that run out of the box (so are larger than counted).
    cut: usize,
}

fn joined(region: &Region) -> Joined {
    let step = 2.0;
    let (nx, ny, nz) = (400usize, 200usize, 400usize);
    let mid = (region.lo + region.hi) * 0.5;
    let lo = mid - DVec3::new(nx as f64, ny as f64, nz as f64) * step * 0.5;
    let slabs = rows(nx, |i| {
        let mut v = vec![false; ny * nz];
        for j in 0..ny {
            for k in 0..nz {
                let p = lo + DVec3::new(i as f64 + 0.5, j as f64 + 0.5, k as f64 + 0.5) * step;
                v[j * nz + k] = region.sd(p).0 < 0.0;
            }
        }
        v
    });
    let at = |i: usize, j: usize, k: usize| (i * ny + j) * nz + k;
    let mut air: Vec<bool> = slabs.into_iter().flatten().collect();
    let total = air.iter().filter(|a| **a).count();
    // (cells, span, cut)
    let mut found: Vec<(usize, f64, bool)> = Vec::new();
    let mut stack = Vec::new();
    for start in 0..air.len() {
        if !air[start] {
            continue;
        }
        air[start] = false;
        stack.push(start);
        let (mut n, mut cut) = (0usize, false);
        let (mut a, mut b) = ([usize::MAX; 3], [0usize; 3]);
        while let Some(c) = stack.pop() {
            n += 1;
            let ijk = [c / (ny * nz), (c / nz) % ny, c % nz];
            let dims = [nx, ny, nz];
            for d in 0..3 {
                a[d] = a[d].min(ijk[d]);
                b[d] = b[d].max(ijk[d]);
                if ijk[d] == 0 || ijk[d] + 1 == dims[d] {
                    cut = true;
                }
                for sign in [-1i64, 1] {
                    let v = ijk[d] as i64 + sign;
                    if v < 0 || v as usize >= dims[d] {
                        continue;
                    }
                    let mut q = ijk;
                    q[d] = v as usize;
                    let qi = at(q[0], q[1], q[2]);
                    if air[qi] {
                        air[qi] = false;
                        stack.push(qi);
                    }
                }
            }
        }
        if n >= 50 {
            let span = (0..3)
                .map(|d| (b[d] - a[d] + 1) as f64 * step)
                .fold(0.0, f64::max);
            found.push((n, span, cut));
        }
    }
    found.sort_by_key(|x| std::cmp::Reverse(x.0));
    let mut spans: Vec<f64> = found.iter().map(|f| f.1).collect();
    spans.sort_by(|x, y| x.partial_cmp(y).unwrap());
    let long: usize = found.iter().filter(|f| f.1 > 200.0).map(|f| f.0).sum();
    Joined {
        systems: found.len(),
        largest: found.first().map_or(0.0, |f| f.0 as f64) / total.max(1) as f64,
        long: long as f64 / total.max(1) as f64,
        largest_span: found.first().map_or(0.0, |f| f.1),
        median_span: spans.get(spans.len() / 2).copied().unwrap_or(0.0),
        cut: found.iter().filter(|f| f.2).count(),
    }
}

/// The hollows as the mesher sees them: no track, no roughness.
struct Rock<'a>(&'a Region);

impl Field for Rock<'_> {
    fn density(&self, p: DVec3) -> f64 {
        self.0.sd(p).0
    }
    fn shade(&self, _c: DVec3, _n: DVec3) -> [f32; 3] {
        [0.5, 0.5, 0.5]
    }
    fn classify(&self, centre: DVec3, half_diag: f64) -> BlockClass {
        // `sd` is a rough distance: trust it only with room to spare.
        let d = self.0.sd(centre).0;
        if d > half_diag * 2.0 + 2.0 {
            BlockClass::Solid
        } else {
            BlockClass::Mixed
        }
    }
}

/// [`Rock`] in the game's face colours (strata, floor dirt, ambient occlusion; no track, so no
/// gravel), for the views.
struct Seen<'a> {
    region: &'a Region,
    look: DensityField,
}

impl Field for Seen<'_> {
    fn density(&self, p: DVec3) -> f64 {
        Rock(self.region).density(p)
    }
    fn shade(&self, c: DVec3, n: DVec3) -> [f32; 3] {
        self.shade_probed(c, n, &|p| self.density(p) > 0.0)
    }
    fn shade_probed(&self, c: DVec3, n: DVec3, solid: &dyn Fn(DVec3) -> bool) -> [f32; 3] {
        let occlusion = self.look.occlusion(c, n, solid);
        self.look.shade_at(c, n, occlusion, None)
    }
    fn classify(&self, centre: DVec3, half_diag: f64) -> BlockClass {
        Rock(self.region).classify(centre, half_diag)
    }
}

/// The same with nothing skipped, to check the skipping.
struct RockFull<'a>(&'a Region);

impl Field for RockFull<'_> {
    fn density(&self, p: DVec3) -> f64 {
        self.0.sd(p).0
    }
    fn shade(&self, _c: DVec3, _n: DVec3) -> [f32; 3] {
        [0.5, 0.5, 0.5]
    }
}

#[derive(Default)]
struct Cost {
    chunks: usize,
    with_surface: usize,
    /// Milliseconds, one thread: every chunk, and those with surface.
    ms_all: f64,
    ms_surface: f64,
    ms_worst: f64,
    tris: usize,
    tris_most: usize,
    /// Chunks checked against sampling every point, and how many differed.
    checked: usize,
    differed: usize,
    /// The most triangles within 210 m (the game draws no further) of any of a few hundred
    /// points, and the mean.
    in_view_most: usize,
    in_view_mean: f64,
    /// The same within 60 m: what a rule "build the hollows near the track" would hold.
    near_most: usize,
    near_mean: f64,
}

fn cost(region: &Region) -> Cost {
    // A block of 16 x 10 x 16 chunks (410 x 256 x 410 m) from the middle of the box.
    let mid = (region.lo + region.hi) * 0.5;
    let c0 = ChunkCoord::of_point(mid, CELL);
    let (ax, ay) = (16i32, 10i32);
    let n = (ax * ay * ax) as usize;
    let field = Rock(region);
    let coord = |i: usize| {
        let i = i as i32;
        ChunkCoord(
            c0.0 - ax / 2 + i % ax,
            c0.1 - ay / 2 + (i / ax) % ay,
            c0.2 - ax / 2 + i / (ax * ay),
        )
    };
    let done = rows(n, |i| {
        let t = Instant::now();
        let m = mesh_chunk_styled(&field, coord(i), CELL, MeshStyle::Lattice);
        (t.elapsed().as_secs_f64() * 1e3, m.triangles(), m.hash)
    });
    let mut c = Cost {
        chunks: n,
        ..Cost::default()
    };
    let mut check = Vec::new();
    for (i, (ms, tris, hash)) in done.iter().enumerate() {
        c.ms_all += ms;
        if *tris > 0 {
            c.with_surface += 1;
            c.ms_surface += ms;
            c.ms_worst = c.ms_worst.max(*ms);
            c.tris += tris;
            c.tris_most = c.tris_most.max(*tris);
        }
        // Every seventh chunk is built again with every point sampled.
        if i % 7 == 0 {
            check.push((i, *hash));
        }
    }
    let full = RockFull(region);
    let same = rows(check.len(), |j| {
        let (i, hash) = check[j];
        mesh_chunk_styled(&full, coord(i), CELL, MeshStyle::Lattice).hash == hash
    });
    c.checked = same.len();
    c.differed = same.iter().filter(|s| !**s).count();
    // Triangles within the draw distance of points of the block's middle part.
    let size = ChunkCoord::size(CELL);
    let (mut sum, mut sum_near) = (0usize, 0usize);
    let mut eyes = 0usize;
    for e in (0..n).step_by(11) {
        let pe = coord(e).centre(CELL);
        if (pe - mid).abs().max_element() > size * 2.5 {
            continue;
        }
        let (mut t, mut near) = (0usize, 0usize);
        for (i, d) in done.iter().enumerate() {
            let far = (coord(i).centre(CELL) - pe).length();
            if far <= 210.0 {
                t += d.1;
            }
            if far <= 60.0 {
                near += d.1;
            }
        }
        c.in_view_most = c.in_view_most.max(t);
        c.near_most = c.near_most.max(near);
        sum += t;
        sum_near += near;
        eyes += 1;
    }
    c.in_view_mean = sum as f64 / eyes.max(1) as f64;
    c.near_mean = sum_near as f64 / eyes.max(1) as f64;
    c
}

/// A place to stand in a hollow of a kind, and the way to look: the point of that kind
/// nearest the box's middle with 1.5 m of air round it, looking down the longest clear line.
fn stand(region: &Region, kind: Kind) -> Option<(DVec3, DVec3)> {
    let mid = (region.lo + region.hi) * 0.5;
    let mut best: Option<(f64, DVec3)> = None;
    let step = 6.0;
    let n = (BOX_ACROSS * 0.8 / step) as i32;
    let m = (BOX_DEEP * 0.8 / step) as i32;
    for i in -n / 2..n / 2 {
        for j in -m / 2..m / 2 {
            for k in -n / 2..n / 2 {
                let p = mid + DVec3::new(i as f64, j as f64, k as f64) * step;
                let d2 = (p - mid).length_squared();
                if best.is_some_and(|b| b.0 <= d2) {
                    continue;
                }
                let (d, kd) = region.sd(p);
                // Well clear of the walls, so the view is of the hollow and not of one wall.
                let clear = match kind {
                    Kind::Cave => 1.5,
                    Kind::Chasm => 3.0,
                    _ => 4.0,
                };
                if kd == kind && d < -clear {
                    best = Some((d2, p));
                }
            }
        }
    }
    let (_, mut eye) = best?;
    // Down to 1.7 m over the floor, where a person's eye would be (a cave is too small, a
    // chasm's floor too far).
    if kind == Kind::Cavern || kind == Kind::Sited {
        while region.sd(eye - DVec3::Y * 1.7).0 < 0.0 && region.sd(eye - DVec3::Y * 0.5).1 == kind {
            eye.y -= 0.5;
        }
    }
    let mut look = (0.0, DVec3::X);
    for a in 0..48 {
        let a = a as f64 * std::f64::consts::TAU / 48.0;
        let dir = DVec3::new(a.cos(), 0.0, a.sin());
        let mut t = 0.0;
        while t < 200.0 && region.sd(eye + dir * t).0 < 0.0 {
            t += 1.0;
        }
        if t > look.0 {
            look = (t, dir);
        }
    }
    Some((eye, look.1))
}

/// How a cave runs, for a track that only goes down: the slope of the caves, and how far a
/// track could follow one from a point picked at random, going the downhill way, before the
/// cave ends, widens into something else, climbs, or falls steeper than `steep` degrees.
fn slopes(seed: u64, say: &Say) {
    say.head(
        &format!("caves and a descending track (seed {seed}, the amount even at 'some'):"),
        &format!("### Caves and a descending track (seed {seed}, the amount even at 'some')"),
    );
    say.plain("  sheet/cave flatness | cave slope: median, share under 4, 4 to 10, over 10 deg | a run within 0 to 10 deg down: median, 1 in 4 over, 1 in 10 over | fall per 100 m of such runs");
    let mut table = Vec::new();
    for (flat, cave_flat) in [(1.5, 1.0), (1.5, 2.0), (1.5, 3.5), (2.5, 3.5), (1.5, 6.0)] {
        let params = HollowParams {
            flatness: flat,
            cave_flatness: cave_flat,
            ..HollowParams::some().even()
        };
        let h = Hollows::new(seed, params);
        let lo = DVec3::new(-900.0, -1400.0, -900.0);
        let step = 6.0;
        let n = 300usize;
        let found = rows(n, |i| {
            let mut out = Vec::new();
            for j in 0..200 {
                for k in 0..n {
                    let p = lo + DVec3::new(i as f64, j as f64, k as f64) * step;
                    let (d, kind) = h.ribbon_sd(p);
                    if d >= -1.0 || kind != Kind::Cave {
                        continue;
                    }
                    let pitch = |q: DVec3| (-h.cave_way(q).y).asin().to_degrees();
                    let first = pitch(p);
                    // Walk the downhill way while the cave is a cave and the slope is rideable.
                    let (mut q, mut run, mut fall) = (p, 0.0, 0.0);
                    let mut way = h.cave_way(p);
                    while run < 2000.0 {
                        let t = h.cave_way(q);
                        // Keep going the same way along the cave even where it starts to climb.
                        let t = if t.dot(way) < 0.0 { -t } else { t };
                        let deg = (-t.y).asin().to_degrees();
                        let (d, kind) = h.ribbon_sd(q);
                        if d >= 0.0 || kind != Kind::Cave || !(0.0..=10.0).contains(&deg) {
                            break;
                        }
                        q += t * 2.0;
                        fall -= t.y * 2.0;
                        run += 2.0;
                        way = t;
                    }
                    out.push((first, run, fall));
                }
            }
            out
        });
        let all: Vec<(f64, f64, f64)> = found.into_iter().flatten().collect();
        let mut pitch: Vec<f64> = all.iter().map(|a| a.0).collect();
        let mut runs: Vec<f64> = all.iter().map(|a| a.1).collect();
        pitch.sort_by(|a, b| a.partial_cmp(b).unwrap());
        runs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let share = |lo: f64, hi: f64| {
            100.0 * pitch.iter().filter(|p| **p >= lo && **p < hi).count() as f64
                / pitch.len().max(1) as f64
        };
        let at =
            |v: &Vec<f64>, f: f64| v.get((v.len() as f64 * f) as usize).copied().unwrap_or(0.0);
        let (len, fall): (f64, f64) = all.iter().fold((0.0, 0.0), |s, a| (s.0 + a.1, s.1 + a.2));
        let row = vec![
            format!("{flat:.1} / {cave_flat:.1}"),
            format!("{:.0} deg", at(&pitch, 0.5)),
            format!("{:.0} %", share(0.0, 4.0)),
            format!("{:.0} %", share(4.0, 10.0)),
            format!("{:.0} %", share(10.0, 91.0)),
            format!("{:.0} m", at(&runs, 0.5)),
            format!("{:.0} m", at(&runs, 0.75)),
            format!("{:.0} m", at(&runs, 0.9)),
            format!("{:.1} m", 100.0 * fall / len.max(1.0)),
            all.len().to_string(),
        ];
        say.plain(&format!(
            "  {} | {}, {}, {}, {} | {}, {}, {} | {} ({} points)",
            row[0], row[1], row[2], row[3], row[4], row[5], row[6], row[7], row[8], row[9]
        ));
        table.push(row);
    }
    say.table(
        &[
            "Sheet / cave flatness",
            "Cave slope, median",
            "Under 4 deg",
            "4 to 10 deg",
            "Over 10 deg",
            "Run at 0 to 10 deg down, median",
            "1 in 4 over",
            "1 in 10 over",
            "Fall per 100 m of such runs",
            "Points",
        ],
        &table,
    );
}

/// Where the tool's words go (RETRO "Retro of impl-w2" item 8a): plain lines on stdout, or
/// with `--md` Markdown on stdout, ready to paste into the notes, and the progress (timings,
/// files written) on stderr.
struct Say {
    md: bool,
}

impl Say {
    /// A heading.
    fn head(&self, plain: &str, md: &str) {
        if self.md {
            println!("\n{md}\n");
        } else {
            println!("{plain}");
        }
    }
    /// A finding: a plain line, or a Markdown paragraph.
    fn line(&self, plain: &str, md: &str) {
        if self.md {
            println!("{md}\n");
        } else {
            println!("{plain}");
        }
    }
    /// A line only the plain form prints (the Markdown has it in a table).
    fn plain(&self, s: &str) {
        if !self.md {
            println!("{s}");
        }
    }
    /// How long a step took, what was written: stdout plain, stderr with `--md`.
    fn progress(&self, s: &str) {
        if self.md {
            eprintln!("{s}");
        } else {
            println!("{s}");
        }
    }
    /// A Markdown table (first column left, the rest right); nothing in the plain form.
    fn table(&self, header: &[&str], rows: &[Vec<String>]) {
        if self.md {
            print!("{}", md_table(header, rows));
            println!();
        }
    }
}

fn md_table(header: &[&str], rows: &[Vec<String>]) -> String {
    let mut out = format!("| {} |\n|", header.join(" | "));
    for i in 0..header.len() {
        out += if i == 0 { " --- |" } else { " ---: |" };
    }
    out.push('\n');
    for r in rows {
        out += &format!("| {} |\n", r.join(" | "));
    }
    out
}

fn pct(a: usize, b: usize) -> String {
    if b == 0 {
        "none".into()
    } else {
        format!("{:.1} %", 100.0 * a as f64 / b as f64)
    }
}

fn main() {
    let mut seed = 1u64;
    let mut sets = vec!["few", "some", "many"];
    let mut out = String::from("screenshots/w2/ribbon");
    // Dials changed for a trial, on top of every setting: `--tune sheet=190,tall=26` (the
    // rethink of 2026-12-21, "fewer, bigger").
    let mut tune = String::new();
    let (mut views, mut costs, mut wide) = (true, true, true);
    let (mut do_slopes, mut say) = (false, Say { md: false });
    let v: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < v.len() {
        let next = v.get(i + 1).cloned().unwrap_or_default();
        match v[i].as_str() {
            "--seed" => {
                seed = next.parse().expect("--seed <n>");
                i += 1;
            }
            "--set" => {
                sets = vec![Box::leak(next.into_boxed_str())];
                i += 1;
            }
            "--out" => {
                out = next;
                i += 1;
            }
            "--tune" => {
                tune = next;
                i += 1;
            }
            "--no-views" => views = false,
            "--no-cost" => costs = false,
            "--no-wide" => wide = false,
            "--slopes" => do_slopes = true,
            "--md" => say.md = true,
            other => panic!("unknown argument {other}"),
        }
        i += 1;
    }
    if do_slopes {
        slopes(seed, &say);
        return;
    }
    std::fs::create_dir_all(&out).unwrap();
    let lo = DVec3::new(-BOX_ACROSS / 2.0, -BOX_DEEP - 200.0, -BOX_ACROSS / 2.0);
    let hi = lo + DVec3::new(BOX_ACROSS, BOX_DEEP, BOX_ACROSS);
    let mut html = String::from(
        "<!doctype html><meta charset=utf-8><title>W2: the hollows</title>\
         <style>body{background:#16151a;color:#ddd;font:15px/1.5 Tahoma,sans-serif;margin:24px;max-width:1500px}\
         img{max-width:100%;border:1px solid #444}h2{margin-top:48px;border-top:1px solid #555;padding-top:16px}\
         table{border-collapse:collapse;margin:12px 0}td,th{border:1px solid #555;padding:4px 10px;text-align:right}\
         th:first-child,td:first-child{text-align:left}.row{display:flex;gap:12px;flex-wrap:wrap}.row figure{margin:0;flex:1 1 420px}\
         .k{display:inline-block;width:12px;height:12px;margin:0 4px 0 12px}</style>\n",
    );
    html += &format!(
        "<h1>W2, first look, second page: one formula for every hollow (seed {seed})</h1>\
         <p>No track yet. One piece of world, {BOX_ACROSS:.0} m square seen from above and {BOX_DEEP:.0} m deep, with the dial at three places (the same amount everywhere, to compare them); the wide map at the end is the world as meant, the amount changing by region. Every hollow but the sited big caverns is one ribbon of air: a cave where it is narrow, a cavern where it spreads lying flat, a chasm where it spreads standing on edge.\
         <span class=k style='background:rgb(240,190,70)'></span>cave\
         <span class=k style='background:rgb(90,170,250)'></span>cavern\
         <span class=k style='background:rgb(235,95,200)'></span>chasm\
         <span class=k style='background:rgb(110,225,120)'></span>sited big cavern.\
         The white bar is 100 m; the faint lines are 100 m apart. The inside views are the game's headless camera \
         (its faceted rock, ambient and fog, a lamp at the eye in place of the headlight); the hollows have no roughness yet and no timber.</p>\n"
    );
    for set in sets {
        let mut params = HollowParams::named(set)
            .expect("--set few|some|many")
            .even();
        for pair in tune.split(',').filter(|s| !s.is_empty()) {
            let (k, v) = pair.split_once('=').expect("--tune key=value");
            let v: f64 = v.parse().expect("--tune value");
            match k {
                "place" => params.place_wave = v,
                "sheet" => params.sheet_wave = v,
                "tall" => params.tall = v,
                "wide" => params.wide = v,
                "least" => params.thin_least = v,
                "spread" => params.spread = v,
                "share" => params.spread_share = v,
                "link" => params.link = v,
                other => panic!("--tune: unknown key {other}"),
            }
        }
        let hollows = Hollows::new(seed, params);
        let region = hollows.region(lo - DVec3::splat(260.0), hi + DVec3::splat(260.0));
        let region = Region { lo, hi, ..region };
        let sites = hollows.sites_in(lo, hi).len();
        say.head(
            &format!("== {set} (seed {seed}): {sites} sited caverns in the box"),
            &format!("### Setting: {set} (seed {seed})\n\n{sites} sited caverns in the box."),
        );
        html += &format!("<h2>Setting: {set}</h2>\n");

        // Seen from above through one layer of caverns, in the middle of the box's depth.
        let slab = 70.0;
        let layer = lo.y + BOX_DEEP * 0.5 - slab * 0.5;
        let (w, h) = ((BOX_ACROSS / 2.0) as usize, (BOX_ACROSS / 2.0) as usize);
        let top = xray(&region, w, h, slab, |u, v, d| {
            DVec3::new(lo.x + u, layer + slab - d, lo.z + v)
        });
        write_png(format!("{out}/{set}_top.png").as_ref(), &top, w * 2, h * 2).unwrap();
        let hs = (BOX_DEEP / 2.0) as usize;
        let side = xray(&region, w, hs, 30.0, |u, v, d| {
            DVec3::new(lo.x + u, hi.y - v, -15.0 + d)
        });
        write_png(
            format!("{out}/{set}_side.png").as_ref(),
            &side,
            w * 2,
            hs * 2,
        )
        .unwrap();
        html += &format!(
            "<div class=row><figure><img src='{set}_top.png'><figcaption>From above, through the {:.0} m of depth from {:.0} to {:.0} m.</figcaption></figure>\
             <figure><img src='{set}_side.png'><figcaption>From the side, through a slab 30 m thick; the top edge is {:.0} m, the bottom {:.0} m.</figcaption></figure></div>\n",
            slab, layer + slab, layer, hi.y, lo.y
        );

        let t = Instant::now();
        let c = count(&region);
        let air: usize = c.air.iter().sum();
        say.progress(&format!("   counted in {:.1} s", t.elapsed().as_secs_f64()));
        say.line(
            &format!("   air: {} of the box", pct(air, c.points)),
            &format!("**{} of this piece of world is air.**", pct(air, c.points)),
        );
        let mut table = Vec::new();
        html += &format!(
            "<p><b>{} of this piece of world is air.</b></p>",
            pct(air, c.points)
        );
        html += "<table><tr><th>Kind</th><th>Share of the world</th><th>Where a cart fits (3 m of air overhead): held whichever way a track runs (a floor within 16 m or a wall within 6.5 m)</th><th>Only as a gap a bridge spans (36 m)</th><th>Out of every support's reach</th></tr>\n";
        for k in Kind::ALL {
            let (a, t) = (c.air[index(k)], c.tame[index(k)]);
            say.plain(&format!(
                "   {:13} {:>7} of the box; held {}, gap only {}, out of reach {} (of {} points)",
                k.name(),
                pct(a, c.points),
                pct(t.held, t.n),
                pct(t.gap, t.n),
                pct(t.out, t.n),
                t.n
            ));
            table.push(vec![
                k.name().to_string(),
                pct(a, c.points),
                pct(t.held, t.n),
                pct(t.gap, t.n),
                pct(t.out, t.n),
                t.n.to_string(),
            ]);
            html += &format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>\n",
                k.name(),
                pct(a, c.points),
                pct(t.held, t.n),
                pct(t.gap, t.n),
                pct(t.out, t.n)
            );
        }
        html += "</table>\n";
        say.table(
            &[
                "Kind",
                "Share of the world",
                "Held (floor within 16 m or wall within 6.5 m)",
                "Gap only (36 m)",
                "Out of reach",
                "Points asked",
            ],
            &table,
        );
        let t = Instant::now();
        let j = joined(&region);
        let line = format!(
            "{} separate systems of hollows in a box 800 m square and 400 m deep ({} of them run out of the box). The largest holds {:.0} % of the air and is {:.0} m from end to end; the median system is {:.0} m; {:.0} % of the air is in systems over 200 m.",
            j.systems,
            j.cut,
            j.largest * 100.0,
            j.largest_span,
            j.median_span,
            j.long * 100.0
        );
        say.progress(&format!("   joined in {:.1} s", t.elapsed().as_secs_f64()));
        say.line(
            &format!("   joined: {line}"),
            &format!("**How connected:** {line}"),
        );
        html += &format!("<p><b>How connected:</b> {line}</p>\n");

        if costs {
            let t = Instant::now();
            let k = cost(&region);
            say.progress(&format!(
                "   meshed {} chunks in {:.1} s",
                k.chunks,
                t.elapsed().as_secs_f64()
            ));
            let line = format!(
                "{} of {} chunks (25.6 m cubes) hold rock surface. Building one of those: {:.1} ms on average, {:.1} ms the slowest (the game's budget is 50 ms; a tunnel chunk takes about 5 ms today); a chunk of solid rock {:.2} ms. Triangles: {:.0} a surface chunk on average, {} the most. If every hollow within the 210 m the game draws were built: {:.0} triangles on average, {} at the most. If only those within 60 m: {:.0} on average, {} at the most. (The game's budget is 500,000 alive.) Skipping deep rock was checked against sampling every point on {} chunks: {} differed.",
                k.with_surface,
                k.chunks,
                k.ms_surface / k.with_surface.max(1) as f64,
                k.ms_worst,
                (k.ms_all - k.ms_surface) / (k.chunks - k.with_surface).max(1) as f64,
                k.tris as f64 / k.with_surface.max(1) as f64,
                k.tris_most,
                k.in_view_mean,
                k.in_view_most,
                k.near_mean,
                k.near_most,
                k.checked,
                k.differed
            );
            say.line(
                &format!("   {line}"),
                &format!("**Cost of the rock** (one thread a chunk): {line}"),
            );
            html += &format!(
                "<p><b>Cost of the rock</b> (measured here, one thread a chunk): {line}</p>\n"
            );
        }

        if views {
            let seen = Seen {
                region: &region,
                look: DensityField::empty(seed, DensityParams::default()),
            };
            html += "<div class=row>";
            for k in Kind::ALL {
                let Some((eye, dir)) = stand(&region, k) else {
                    say.line(
                        &format!("   no {} to stand in", k.name()),
                        &format!("No {} to stand in.", k.name()),
                    );
                    continue;
                };
                let (w, h) = (800, 450);
                let px = snapshot_field(&seen, CELL, MeshStyle::Lattice, eye, dir, &[], (w, h));
                let name = k.name().replace(' ', "_");
                write_png(format!("{out}/{set}_{name}.png").as_ref(), &px, w, h).unwrap();
                let at = format!("({:.0}, {:.0}, {:.0})", eye.x, eye.y, eye.z);
                say.line(
                    &format!("   view of a {} from {at}", k.name()),
                    &format!("![Inside a {} at {at}]({set}_{name}-small.png)", k.name()),
                );
                html += &format!(
                    "<figure><img src='{set}_{name}.png'><figcaption>Inside a {}, at ({:.0}, {:.0}, {:.0}).</figcaption></figure>",
                    k.name(), eye.x, eye.y, eye.z
                );
            }
            html += "</div>\n";
        }
    }
    if wide {
        // The world as meant: the amount by region, 4 km square, each pixel 4 m, through 70 m.
        let params = HollowParams::some();
        let hollows = Hollows::new(seed, params);
        let half = 2000.0;
        let (a, b) = (DVec3::new(-half, lo.y, -half), DVec3::new(half, hi.y, half));
        let region = hollows.region(a, b);
        let y = lo.y + BOX_DEEP * 0.5 + 35.0;
        let n = (half / 2.0) as usize;
        let lines = rows(n, |j| {
            (0..n)
                .map(|i| {
                    let mut air = [0.0f64; 4];
                    let mut d = 2.0;
                    while d < 70.0 {
                        let p = DVec3::new(
                            a.x + i as f64 * 4.0 + 2.0,
                            y - d,
                            a.z + j as f64 * 4.0 + 2.0,
                        );
                        if let Some(k) = region.at(p) {
                            air[index(k)] += 4.0;
                        }
                        d += 4.0;
                    }
                    let (best, most) =
                        air.iter()
                            .enumerate()
                            .fold((0, 0.0), |b, (i, a)| if *a > b.1 { (i, *a) } else { b });
                    let mut c = if most > 0.0 {
                        blend(ROCK, colour(Kind::ALL[best]), 0.5 + 0.5 * most / 14.0)
                    } else {
                        // The rock a little lighter where the region is more hollow.
                        let q = DVec3::new(a.x + i as f64 * 4.0, y - 35.0, a.z + j as f64 * 4.0);
                        blend(ROCK, [90, 84, 96], hollows.amount_at(q) * 0.6)
                    };
                    if (i * 4) % 500 == 0 || (j * 4) % 500 == 0 {
                        c = blend(c, [120, 120, 130], 0.25);
                    }
                    c
                })
                .collect::<Vec<_>>()
        });
        let mut px = Vec::with_capacity(n * n * 4);
        for line in &lines {
            for _ in 0..2 {
                for c in line {
                    px.push(*c);
                    px.push(*c);
                }
            }
        }
        write_png(format!("{out}/regions_top.png").as_ref(), &px, n * 2, n * 2).unwrap();
        html += &format!(
            "<h2>The world as meant: the amount by region</h2>\
             <p>4 km square from above, through 70 m of depth; the lines are 500 m apart. The dial is at 'some' ({:.2}); a region strays up to {:.2} either way over about {:.0} m, from nearly solid rock to a labyrinth like 'many'. The rock is drawn a little lighter where the region is more hollow.</p>\
             <img src='regions_top.png'>\n",
            params.amount, params.amount_spread, params.amount_wave
        );
        say.progress("== regions: wrote the wide map");
    }
    std::fs::write(format!("{out}/index.html"), html).unwrap();
    say.progress(&format!("wrote {out}/index.html"));
}
