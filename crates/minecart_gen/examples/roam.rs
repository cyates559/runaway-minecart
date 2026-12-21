//! The network of track through the hollows, second sketch, on paper (round W2, second look;
//! the user's model of 2026-12-20: lines any way, nodes more than junctions, steepness by
//! depth in a band). `minecart_gen::roam` makes it; this draws it over the hollows and
//! measures it along rides.
//!
//! ```text
//! cargo run --release -p minecart_gen --example roam -- --seed 1 --out screenshots/w2/roam
//! ```
//!
//! For each layout: `<name>_top.png` (a slab of the world from above), `<name>_side.png` (a
//! cut), `<name>_rides.png` (rides unrolled) and one `index.html` with the pictures and the
//! numbers, taken over `--seeds` seeds (from 1) and `--rides` rides of `--km` km a seed. The
//! table is also printed as Markdown. `--numbers` skips the pictures; `--only <name>`;
//! `--tune cell=150,layer=22,band=1.5,radius=18,look=36,rock=0.2,second=0.6,fall0=9,fall1=30`
//! changes the layout named `roam`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use glam::DVec3;
use minecart_gen::camera::par_rows as rows;
use minecart_gen::hollows::{HollowParams, Hollows, Kind, Region};
use minecart_gen::replay::write_png;
use minecart_gen::rng::Rng;
use minecart_gen::roam::{grade_at, Cell, NodeKind, Roam, RoamParams, Track, Web, STEP};

const ROCK: [u8; 3] = [34, 32, 36];
const TRACK_AIR: [u8; 3] = [255, 255, 255];
const TRACK_ROCK: [u8; 3] = [255, 130, 40];
const TRACK_FAR: [u8; 3] = [120, 84, 60];

fn colour(k: Kind) -> [u8; 3] {
    match k {
        Kind::Cave => [240, 190, 70],
        Kind::Cavern => [90, 170, 250],
        Kind::Chasm => [235, 95, 200],
        Kind::Sited => [110, 225, 120],
    }
}

fn node_colour(k: NodeKind) -> [u8; 3] {
    match k {
        NodeKind::Split => [255, 235, 60],
        NodeKind::Merge => [60, 235, 235],
        NodeKind::Crossing => [255, 90, 90],
        NodeKind::MergeSplit => [255, 160, 60],
        NodeKind::Waypoint => [170, 170, 180],
        NodeKind::Start => [120, 255, 120],
        NodeKind::End => [200, 80, 255],
    }
}

const KINDS: [(NodeKind, &str); 7] = [
    (NodeKind::Split, "split"),
    (NodeKind::Merge, "merge"),
    (NodeKind::Crossing, "level crossing"),
    (NodeKind::Waypoint, "waypoint"),
    (NodeKind::Start, "line start"),
    (NodeKind::End, "line end"),
    (NodeKind::MergeSplit, "merge and split"),
];

fn index(k: Kind) -> usize {
    Kind::ALL.iter().position(|x| *x == k).unwrap()
}

fn blend(a: [u8; 3], b: [u8; 3], t: f64) -> [u8; 3] {
    let m = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t.clamp(0.0, 1.0)) as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2])]
}

fn pct(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[((sorted.len() - 1) as f64 * q).round() as usize]
}

/// A ride unrolled: the hollows along it a step a sample, and where its nodes are.
type Unrolled = (Vec<u8>, Vec<(usize, NodeKind)>);

struct Link {
    track: Track,
    /// For every point: 0 in rock, else 1 + the kind's index.
    kind: Vec<u8>,
}

struct World {
    roam: Roam,
    web: Web,
    /// Nodes inside this box have the world's own links.
    lo: DVec3,
    hi: DVec3,
    links: Mutex<HashMap<(Cell, Cell), Arc<Link>>>,
}

impl World {
    fn new(roam: Roam, lo: DVec3, hi: DVec3) -> Self {
        let m = roam.margin();
        let grow = DVec3::new(m, 0.3 * m, m);
        Self {
            roam,
            web: roam.web(lo - grow, hi + grow),
            lo,
            hi,
            links: Mutex::new(HashMap::new()),
        }
    }

    fn inside(&self, p: DVec3) -> bool {
        p.cmpge(self.lo).all() && p.cmple(self.hi).all()
    }

    fn link(&self, a: Cell, b: Cell) -> Arc<Link> {
        if let Some(l) = self.links.lock().unwrap().get(&(a, b)) {
            return l.clone();
        }
        let track = self.roam.track(&self.web.nodes[&a], &self.web.nodes[&b]);
        let (mut lo, mut hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
        for p in &track.pts {
            lo = lo.min(*p);
            hi = hi.max(*p);
        }
        let region = self.roam.hollows.region(lo, hi);
        let kind = track
            .pts
            .iter()
            .map(|p| Roam::kind_at(&region, *p))
            .collect();
        let l = Arc::new(Link { track, kind });
        self.links.lock().unwrap().insert((a, b), l.clone());
        l
    }
}

/// What rides meet.
#[derive(Default)]
struct Tally {
    metres: f64,
    in_kind: [f64; 4],
    stays: Vec<f64>,
    rocks: Vec<f64>,
    /// Nodes passed, by kind (in `KINDS` order).
    passed: [usize; 7],
    lengths: Vec<f64>,
    turned: f64,
    missed: usize,
    links: usize,
    /// Rides that came to a line's end, and those that ended behind a split (a blockage on
    /// one way out of a junction) rather than with no choice before them.
    ended: usize,
    ended_after_split: usize,
    rides: usize,
    left_box: usize,
}

impl Tally {
    fn merge(&mut self, o: Tally) {
        self.metres += o.metres;
        for i in 0..4 {
            self.in_kind[i] += o.in_kind[i];
        }
        for i in 0..7 {
            self.passed[i] += o.passed[i];
        }
        self.stays.extend(o.stays);
        self.rocks.extend(o.rocks);
        self.lengths.extend(o.lengths);
        self.turned += o.turned;
        self.missed += o.missed;
        self.links += o.links;
        self.ended += o.ended;
        self.ended_after_split += o.ended_after_split;
        self.rides += o.rides;
        self.left_box += o.left_box;
    }
}

/// One ride from `start`: a way at random at every split, straight over at a crossing. The
/// kinds along it a step a sample, and where its nodes are.
fn ride(world: &World, start: Cell, metres: f64, rng: &mut Rng, t: &mut Tally) -> Unrolled {
    let mut at = start;
    let mut from: Option<Cell> = None;
    let mut kinds: Vec<u8> = Vec::new();
    let mut marks = Vec::new();
    let mut last_was_split = false;
    t.rides += 1;
    while (kinds.len() as f64) * STEP < metres {
        if !world.inside(world.web.nodes[&at].p) {
            t.left_box += 1;
            break;
        }
        let kind = world.web.kind(at);
        if from.is_some() {
            t.passed[KINDS.iter().position(|k| k.0 == kind).unwrap()] += 1;
            marks.push((kinds.len(), kind));
        }
        let Some(outs) = world.web.outs.get(&at) else {
            t.ended += 1;
            if last_was_split {
                t.ended_after_split += 1;
            }
            break;
        };
        let to = match kind {
            // Two lines cross: the one that came in first goes out first.
            NodeKind::Crossing => {
                let i = world.web.ins[&at]
                    .iter()
                    .position(|c| Some(*c) == from)
                    .unwrap_or(0);
                outs[i]
            }
            _ => outs[rng.below(outs.len() as u64) as usize],
        };
        last_was_split = outs.len() == 2 && kind != NodeKind::Crossing;
        let l = world.link(at, to);
        t.links += 1;
        t.lengths.push(l.track.len);
        t.turned += l.track.turned;
        t.missed += !l.track.home as usize;
        kinds.extend(&l.kind[..l.kind.len() - 1]);
        from = Some(at);
        at = to;
    }
    let (mut run, mut was, mut first) = (0.0, 0u8, true);
    for &k in &kinds {
        t.metres += STEP;
        if k > 0 {
            t.in_kind[k as usize - 1] += STEP;
        }
        if (k > 0) != (was > 0) && run > 0.0 {
            if !first {
                if was > 0 {
                    t.stays.push(run);
                } else {
                    t.rocks.push(run);
                }
            }
            first = false;
            run = 0.0;
        }
        was = k;
        run += STEP;
    }
    (kinds, marks)
}

/// Nodes near the top of the box's middle that have a line out.
fn starts(world: &World, n: usize, rng: &mut Rng) -> Vec<Cell> {
    let mut ids: Vec<Cell> = world
        .web
        .nodes
        .values()
        .filter(|node| {
            node.p.x.abs() < 800.0
                && node.p.z.abs() < 800.0
                && node.p.y > world.hi.y - 120.0
                && node.p.y < world.hi.y
                && world.web.outs.contains_key(&node.cell)
        })
        .map(|node| node.cell)
        .collect();
    ids.sort_unstable();
    (0..n)
        .map(|_| ids[rng.below(ids.len() as u64) as usize])
        .collect()
}

fn xray(
    region: &Region,
    w: usize,
    h: usize,
    depth: f64,
    at: impl Fn(f64, f64, f64) -> DVec3 + Sync,
) -> Vec<[u8; 3]> {
    let lines = rows(h / 2, |j| {
        (0..w / 2)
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
                    blend(
                        ROCK,
                        colour(Kind::ALL[best]),
                        0.30 + 0.35 * (most / 14.0).min(1.0),
                    )
                } else {
                    ROCK
                };
                if (i * 2) % 100 == 0 || (j * 2) % 100 == 0 {
                    c = blend(c, [120, 120, 130], 0.14);
                }
                c
            })
            .collect::<Vec<_>>()
    });
    let mut px = Vec::with_capacity(w * h);
    for line in &lines {
        for _ in 0..2 {
            for c in line {
                px.push(*c);
                px.push(*c);
            }
        }
    }
    for y in (h - 22)..(h - 16) {
        for x in 20..120 {
            px[y * w + x] = [255, 255, 255];
        }
    }
    px
}

struct Canvas {
    px: Vec<[u8; 3]>,
    w: usize,
    h: usize,
}

impl Canvas {
    fn dot(&mut self, x: f64, y: f64, r: i64, c: [u8; 3]) {
        let (cx, cy) = (x.round() as i64, y.round() as i64);
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy > r * r + r {
                    continue;
                }
                let (x, y) = (cx + dx, cy + dy);
                if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
                    self.px[y as usize * self.w + x as usize] = c;
                }
            }
        }
    }

    /// A line of track between two of a link's points, a dot a metre.
    fn seg(&mut self, a: (f64, f64), b: (f64, f64), r: i64, c: [u8; 3]) {
        let n = ((a.0 - b.0).hypot(a.1 - b.1)).ceil().max(1.0) as usize;
        for i in 0..=n {
            let t = i as f64 / n as f64;
            self.dot(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, r, c);
        }
    }
}

/// A slab from above and a cut from the side, round the middle of the box.
fn maps(world: &World, out: &str, name: &str) {
    let (long, wide, deep, slab, thick) = (1500.0, 1000.0, 600.0, 50.0, 40.0);
    let mid = DVec3::new(0.0, 0.5 * (world.lo.y + world.hi.y), 0.0);
    let lo = mid - DVec3::new(long / 2.0, deep / 2.0, wide / 2.0);
    let hi = mid + DVec3::new(long / 2.0, deep / 2.0, wide / 2.0);
    let region = world.roam.hollows.region(lo, hi);
    let reach = world.roam.reach() + 40.0;
    let mut links: Vec<Arc<Link>> = Vec::new();
    let mut cells: Vec<(Cell, NodeKind)> = Vec::new();
    let mut ids: Vec<&Cell> = world.web.nodes.keys().collect();
    ids.sort_unstable();
    let near: Vec<Cell> = ids
        .into_iter()
        .filter(|c| {
            let p = world.web.nodes[*c].p;
            p.cmpge(lo - DVec3::splat(reach)).all() && p.cmple(hi + DVec3::splat(reach)).all()
        })
        .copied()
        .collect();
    let pairs: Vec<(Cell, Cell)> = near
        .iter()
        .flat_map(|a| {
            world
                .web
                .outs
                .get(a)
                .into_iter()
                .flatten()
                .map(|b| (*a, *b))
        })
        .collect();
    links.extend(rows(pairs.len(), |i| world.link(pairs[i].0, pairs[i].1)));
    for c in &near {
        cells.push((*c, world.web.kind(*c)));
    }

    // From above: a slab 50 m thick at the middle depth.
    let (w, h) = (long as usize, wide as usize);
    let px = xray(&region, w, h, slab, |u, v, d| {
        DVec3::new(lo.x + u, mid.y + slab / 2.0 - d, lo.z + v)
    });
    let mut c = Canvas { px, w, h };
    for pass in 0..2 {
        for l in &links {
            for (i, pair) in l.track.pts.windows(2).enumerate() {
                let inside = (pair[0].y - mid.y).abs() <= slab / 2.0;
                let (a, b) = (
                    (pair[0].x - lo.x, pair[0].z - lo.z),
                    (pair[1].x - lo.x, pair[1].z - lo.z),
                );
                if pass == 0 && !inside && (pair[0].y - mid.y).abs() < 90.0 {
                    c.seg(a, b, 0, TRACK_FAR);
                } else if pass == 1 && inside {
                    c.seg(a, b, 1, if l.kind[i] > 0 { TRACK_AIR } else { TRACK_ROCK });
                }
            }
        }
    }
    for (cell, kind) in &cells {
        let p = world.web.nodes[cell].p;
        if (p.y - mid.y).abs() <= slab / 2.0 {
            c.dot(p.x - lo.x, p.z - lo.z, 5, [0, 0, 0]);
            c.dot(p.x - lo.x, p.z - lo.z, 4, node_colour(*kind));
        }
    }
    write_png(format!("{out}/{name}_top.png").as_ref(), &c.px, w, h).unwrap();

    // From the side: a cut through a slab 40 m thick.
    let (w, h) = (long as usize, deep as usize);
    let px = xray(&region, w, h, thick, |u, v, d| {
        DVec3::new(lo.x + u, hi.y - v, -thick / 2.0 + d)
    });
    let mut c = Canvas { px, w, h };
    for pass in 0..2 {
        for l in &links {
            for (i, pair) in l.track.pts.windows(2).enumerate() {
                let inside = pair[0].z.abs() <= thick / 2.0;
                let (a, b) = (
                    (pair[0].x - lo.x, hi.y - pair[0].y),
                    (pair[1].x - lo.x, hi.y - pair[1].y),
                );
                if pass == 0 && !inside && pair[0].z.abs() < 120.0 {
                    c.seg(a, b, 0, TRACK_FAR);
                } else if pass == 1 && inside {
                    c.seg(a, b, 1, if l.kind[i] > 0 { TRACK_AIR } else { TRACK_ROCK });
                }
            }
        }
    }
    for (cell, kind) in &cells {
        let p = world.web.nodes[cell].p;
        if p.z.abs() <= thick / 2.0 {
            c.dot(p.x - lo.x, hi.y - p.y, 5, [0, 0, 0]);
            c.dot(p.x - lo.x, hi.y - p.y, 4, node_colour(*kind));
        }
    }
    write_png(format!("{out}/{name}_side.png").as_ref(), &c.px, w, h).unwrap();
}

/// Rides unrolled, 4 m a pixel.
fn strips(out: &str, name: &str, rides: &[Unrolled], bore: f64) {
    let (w, per) = (1500usize, 26usize);
    let h = per * rides.len() + 6;
    let mut px = vec![[22u8, 21, 26]; w * h];
    for (n, (kinds, marks)) in rides.iter().enumerate() {
        let y0 = n * per + 6;
        let mut short = vec![false; kinds.len()];
        let mut i = 0;
        while i < kinds.len() {
            if kinds[i] == 0 {
                let j = (i..kinds.len())
                    .find(|j| kinds[*j] > 0)
                    .unwrap_or(kinds.len());
                if i > 0 && j < kinds.len() && ((j - i) as f64 * STEP) < bore {
                    short[i..j].iter_mut().for_each(|s| *s = true);
                }
                i = j;
            } else {
                i += 1;
            }
        }
        for (x, col) in px[(y0 + 6) * w..(y0 + 7) * w].to_vec().iter().enumerate() {
            let _ = col;
            let a = (x as f64 * 4.0 / STEP) as usize;
            let b = (((x + 1) as f64 * 4.0 / STEP).ceil() as usize).min(kinds.len());
            if a >= b {
                break;
            }
            let air = kinds[a..b].iter().copied().filter(|k| *k > 0).max();
            let c = match air {
                Some(k) => colour(Kind::ALL[k as usize - 1]),
                None if short[a] => [150, 112, 70],
                None => [66, 62, 70],
            };
            for y in 0..12 {
                px[(y0 + 6 + y) * w + x] = c;
            }
        }
        for (at, kind) in marks {
            let x = (*at as f64 * STEP / 4.0) as usize;
            if x + 1 < w {
                for y in 0..5 {
                    px[(y0 + y) * w + x] = node_colour(*kind);
                    px[(y0 + y) * w + x + 1] = node_colour(*kind);
                }
            }
        }
    }
    write_png(format!("{out}/{name}_rides.png").as_ref(), &px, w, h).unwrap();
}

struct Layout {
    name: &'static str,
    title: &'static str,
    what: &'static str,
    params: RoamParams,
}

fn main() {
    let (mut seed, mut seeds, mut n_rides, mut km) = (1u64, 4u64, 24usize, 6.0);
    let mut out = String::from("screenshots/w2/roam");
    let mut only: Option<String> = None;
    let (mut numbers, mut tune, bore) = (false, String::new(), 60.0);
    let v: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < v.len() {
        let next = v.get(i + 1).cloned().unwrap_or_default();
        match v[i].as_str() {
            "--seed" => seed = next.parse().expect("--seed <n>"),
            "--seeds" => seeds = next.parse().expect("--seeds <n>"),
            "--rides" => n_rides = next.parse().expect("--rides <n>"),
            "--km" => km = next.parse().expect("--km <n>"),
            "--out" => out = next,
            "--only" => only = Some(next),
            "--tune" => tune = next,
            "--numbers" => {
                numbers = true;
                i += 1;
                continue;
            }
            other => panic!("unknown argument {other}"),
        }
        i += 2;
    }
    std::fs::create_dir_all(&out).unwrap();
    let mut tuned = RoamParams::default();
    for kv in tune.split(',').filter(|s| !s.is_empty()) {
        let (k, v) = kv.split_once('=').expect("--tune key=value,...");
        let v: f64 = v.parse().expect("--tune key=number");
        match k {
            "cell" => tuned.cell = v,
            "layer" => tuned.layer = v,
            "band" => tuned.band = v,
            "radius" => tuned.radius = v,
            "look" => tuned.look = v,
            "rock" => tuned.rock_nodes = v,
            "second" => tuned.second_out = v,
            "fall0" => tuned.fall.0 = v,
            "fall1" => tuned.fall.1 = v,
            "in" => tuned.most_in = v as usize,
            other => panic!("--tune: unknown key {other}"),
        }
    }
    let layouts = [
        Layout {
            name: "home",
            title: "A: straight home",
            what: "The nodes in the hollows, each link running straight to its end node: what placing the nodes alone buys.",
            params: RoamParams {
                roam: false,
                ..RoamParams::default()
            },
        },
        Layout {
            name: "roam",
            title: "B: roaming",
            what: "The same nodes and links; each link roams through the most air it finds, turning any way, and comes home to its end node as its fall runs out.",
            params: tuned,
        },
    ];
    // The piece of world the rides stay in.
    let (lo, hi) = (
        DVec3::new(-2600.0, -1250.0, -2600.0),
        DVec3::new(2600.0, -350.0, 2600.0),
    );
    let mut table: Vec<(String, Vec<String>)> = Vec::new();
    let mut titles = Vec::new();
    let mut html_layouts = String::new();
    for lay in &layouts {
        if only.as_ref().is_some_and(|o| o != lay.name) {
            continue;
        }
        titles.push(lay.title);
        let t0 = Instant::now();
        let mut tally = Tally::default();
        let mut census = [0usize; 7];
        let mut in_air = (0usize, 0usize);
        let mut volume = 0.0;
        for s in seed..seed + seeds {
            let world = World::new(
                Roam::new(s, lay.params, Hollows::new(s, HollowParams::some())),
                lo,
                hi,
            );
            eprintln!(
                "{} seed {s}: {} nodes in {:.0} s",
                lay.name,
                world.web.nodes.len(),
                t0.elapsed().as_secs_f64()
            );
            for n in world.web.nodes.values().filter(|n| world.inside(n.p)) {
                census[KINDS
                    .iter()
                    .position(|k| k.0 == world.web.kind(n.cell))
                    .unwrap()] += 1;
                in_air.0 += n.in_air as usize;
                in_air.1 += 1;
            }
            volume += (hi - lo).x * (hi - lo).y * (hi - lo).z;
            let mut rng = Rng::new(s, 7, 7);
            let st = starts(&world, n_rides, &mut rng);
            let per = rows(st.len(), |i| {
                let mut rng = Rng::new(s, i as u64, 8);
                let mut t = Tally::default();
                let r = ride(&world, st[i], km * 1000.0, &mut rng, &mut t);
                (t, r)
            });
            let mut shown = Vec::new();
            for (t, r) in per {
                tally.merge(t);
                if shown.len() < 6 {
                    shown.push(r);
                }
            }
            if s == seed && !numbers {
                maps(&world, &out, lay.name);
                strips(&out, lay.name, &shown, bore);
            }
        }
        eprintln!("{}: done in {:.0} s", lay.name, t0.elapsed().as_secs_f64());
        tally.stays.sort_by(f64::total_cmp);
        tally.rocks.sort_by(f64::total_cmp);
        tally.lengths.sort_by(f64::total_cmp);
        let k = tally.metres / 1000.0;
        let total: usize = census.iter().sum();
        let mut cell = |name: &str, value: String| match table.iter_mut().find(|r| r.0 == name) {
            Some(r) => r.1.push(value),
            None => table.push((name.to_string(), vec![value])),
        };
        cell(
            "**Of a ride, in a hollow** (the target: a little under half; the lattice of page 1: 11 %; a line with no node to reach: 40 %)",
            format!("**{:.1} %**", 100.0 * tally.in_kind.iter().sum::<f64>() / tally.metres),
        );
        cell(
            "of it cave / cavern / chasm / sited cavern, % of the ride",
            tally
                .in_kind
                .iter()
                .map(|x| format!("{:.1}", 100.0 * x / tally.metres))
                .collect::<Vec<_>>()
                .join(" / "),
        );
        cell(
            "Hollows entered, a km of ride",
            format!("{:.1}", tally.stays.len() as f64 / k),
        );
        cell(
            "A stay in a hollow: median, 1 in 4 over, 1 in 10 over, longest, m",
            format!(
                "{:.0}, {:.0}, {:.0}, {:.0}",
                pct(&tally.stays, 0.5),
                pct(&tally.stays, 0.75),
                pct(&tally.stays, 0.9),
                pct(&tally.stays, 1.0)
            ),
        );
        cell(
            "Rock between two hollows: median, 1 in 4 over, 1 in 10 over, m",
            format!(
                "{:.0}, {:.0}, {:.0}",
                pct(&tally.rocks, 0.5),
                pct(&tally.rocks, 0.75),
                pct(&tally.rocks, 0.9)
            ),
        );
        cell(
            "Stretches of rock under 60 m (a natural bore, if that is the length): % of them, % of the ride",
            format!(
                "{:.0}, {:.1}",
                100.0 * tally.rocks.iter().filter(|r| **r < bore).count() as f64 / tally.rocks.len().max(1) as f64,
                100.0 * tally.rocks.iter().filter(|r| **r < bore).sum::<f64>() / tally.metres
            ),
        );
        cell(
            "**Passed a km of ride: splits, merges, level crossings, waypoints** (a node where lines merge and split at once counts as both; today: 3.7 splits, no merges)",
            format!(
                "**{:.1}, {:.1}, {:.1}, {:.1}**",
                (tally.passed[0] + tally.passed[6]) as f64 / k,
                (tally.passed[1] + tally.passed[6]) as f64 / k,
                tally.passed[2] as f64 / k,
                tally.passed[3] as f64 / k
            ),
        );
        cell(
            "A link: median length, shortest 1 in 20, longest 1 in 20, m",
            format!(
                "{:.0}, {:.0}, {:.0}",
                pct(&tally.lengths, 0.5),
                pct(&tally.lengths, 0.05),
                pct(&tally.lengths, 0.95)
            ),
        );
        cell(
            "Full turns, a km of ride",
            format!("{:.1}", tally.turned / std::f64::consts::TAU / k),
        );
        cell(
            "Links that did not come home within the band",
            format!(
                "{:.1} %",
                100.0 * tally.missed as f64 / tally.links.max(1) as f64
            ),
        );
        cell(
            "**Rides that came to a line's end** before their length (of them behind a split, so a blockage the player could have avoided)",
            format!("**{} of {}** ({})", tally.ended, tally.rides, tally.ended_after_split),
        );
        cell(
            "Rides that left the measured box",
            format!("{}", tally.left_box),
        );
        cell(
            "Of all nodes, %: split / merge / level crossing / waypoint / line start / line end / merge and split",
            census
                .iter()
                .map(|c| format!("{:.0}", 100.0 * *c as f64 / total.max(1) as f64))
                .collect::<Vec<_>>()
                .join(" / "),
        );
        cell(
            "Nodes standing in a hollow",
            format!("{:.0} %", 100.0 * in_air.0 as f64 / in_air.1.max(1) as f64),
        );
        cell(
            "Nodes within 210 m of a point, on average",
            format!(
                "{:.0}",
                total as f64 / volume * 4.0 / 3.0 * std::f64::consts::PI * 210.0f64.powi(3)
            ),
        );
        let key = |c: [u8; 3]| {
            format!(
                "<span class=k style='background:rgb({},{},{})'></span>",
                c[0], c[1], c[2]
            )
        };
        html_layouts += &format!(
            "<h2>{}</h2><p>{}</p>\
             <figure><img src='{n}_top.png'><figcaption>From above, 1,500 m by 1,000 m, through a slab 50 m thick. Bright track is in the slab ({}in a hollow, {}in rock); faint brown is track up to 90 m above or below it.</figcaption></figure>\
             <figure><img src='{n}_side.png'><figcaption>A cut, 1,500 m by 600 m, through a slab 40 m thick; faint brown is track up to 120 m in front of or behind it.</figcaption></figure>\
             <figure><img src='{n}_rides.png'><figcaption>Six rides, start at the left, 4 m a pixel. The band: the hollow the track is in (the hollows' colours), {}rock, {}a stretch of rock under {bore:.0} m between two hollows. The ticks are the nodes passed.</figcaption></figure>\n",
            lay.title,
            lay.what,
            key(TRACK_AIR),
            key(TRACK_ROCK),
            key([66, 62, 70]),
            key([150, 112, 70]),
            n = lay.name,
        );
    }
    let strip = |s: &str| s.replace("**", "");
    let mut md = format!(
        "| | {} |\n|---|{}\n",
        titles.join(" | "),
        "---|".repeat(titles.len())
    );
    let mut html_table = format!(
        "<table><tr><th></th>{}</tr>\n",
        titles
            .iter()
            .map(|t| format!("<th>{t}</th>"))
            .collect::<String>()
    );
    for (name, cells) in &table {
        md += &format!("| {} | {} |\n", name, cells.join(" | "));
        html_table += &format!(
            "<tr{}><td>{}</td>{}</tr>\n",
            if name.starts_with("**") {
                " class=key"
            } else {
                ""
            },
            strip(name),
            cells
                .iter()
                .map(|c| format!("<td>{}</td>", strip(c)))
                .collect::<String>()
        );
    }
    html_table += "</table>\n";
    println!("{md}");
    if only.is_some() || numbers {
        return;
    }
    let p = RoamParams::default();
    let key = |c: [u8; 3], s: &str| {
        format!(
            "<span class=k style='background:rgb({},{},{})'></span>{s}",
            c[0], c[1], c[2]
        )
    };
    let mut html = String::from(
        "<!doctype html><meta charset=utf-8><title>W2: the network, second sketch</title>\
         <style>body{background:#16151a;color:#ddd;font:15px/1.5 Tahoma,sans-serif;margin:24px;max-width:1560px}\
         img{max-width:100%;border:1px solid #444}h2{margin-top:48px;border-top:1px solid #555;padding-top:16px}\
         table{border-collapse:collapse;margin:12px 0}td,th{border:1px solid #555;padding:4px 10px;text-align:right}\
         th:first-child,td:first-child{text-align:left;max-width:560px}tr.key td{background:#2a2833;font-weight:bold}\
         figure{margin:12px 0}.k{display:inline-block;width:12px;height:12px;margin:0 4px 0 12px}\
         dt{font-weight:bold;margin-top:6px}dd{margin-left:20px}</style>\n",
    );
    html += &format!(
        "<h1>W2, second look: the network, second sketch (seed {seed})</h1>\
         <p><b>What this is.</b> Your model on paper: lines head any way, nodes are places the track goes on purpose and only some are junctions, and steepness comes from depth ({:.1} degrees at 400 m down, {:.1} at 1,200 m, held within {:.1} degrees either side). Still a sketch: no real track pieces, no supports, no speeds; the hollows are the rock you approved.</p>\
         <dl><dt>Node</dt><dd>A place the track goes on purpose. The world is cut into cells {:.0} m square and {:.0} m tall; each cell picks its own node, the best spot of hollow in it (a sited big cavern first); a cell of solid rock has a node one time in five. So any piece of the world gives the same nodes, whatever was asked before.</dd>\
         <dt>What a node is</dt><dd>By its lines in and out: {} (one in, two out), {} (two or three in, one out), {} (two or three in, two out), {} (two in, two out, three times in ten: two lines cross on the level, no choice), {} (one in, one out), {} (no line in), {} (no line out: no lower node in reach).</dd>\
         <dt>Link</dt><dd>The track from a node to a lower one. Every node's line runs on to the lower node it likes best (one its fall can reach, with room to roam, in a hollow); six nodes in ten ask for a second line out, to a node no line has reached if there is one. A link's track depends on its two ends alone: it leaves one, roams through the most air it finds, turning any way (no tighter than {:.0} m), loops if it likes, and comes home to the other as its fall runs out.</dd></dl>\
         <p>Hollows: {}{}{}{}. The white bar is 100 m, the faint lines are 100 m apart. The numbers are over {seeds} seeds, {n_rides} rides of {km:.0} km a seed taking a way at random at every split.</p>\n",
        grade_at(400.0),
        grade_at(1200.0),
        p.band,
        p.cell,
        p.layer,
        key(node_colour(NodeKind::Split), "a split"),
        key(node_colour(NodeKind::Merge), "a merge"),
        key(node_colour(NodeKind::MergeSplit), "a merge and split"),
        key(node_colour(NodeKind::Crossing), "a level crossing"),
        key(node_colour(NodeKind::Waypoint), "a waypoint"),
        key(node_colour(NodeKind::Start), "a line start"),
        key(node_colour(NodeKind::End), "a line end"),
        p.radius,
        key(colour(Kind::Cave), "cave"),
        key(colour(Kind::Cavern), "cavern"),
        key(colour(Kind::Chasm), "chasm"),
        key(colour(Kind::Sited), "sited big cavern"),
    );
    html += "<h2>The numbers</h2>\n";
    for l in &layouts {
        html += &format!("<p><b>{}.</b> {}</p>\n", l.title, l.what);
    }
    html += &html_table;
    html += &html_layouts;
    std::fs::write(format!("{out}/index.html"), html).unwrap();
    eprintln!("wrote {out}/index.html");
}
