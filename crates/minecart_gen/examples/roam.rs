//! The network of track through the hollows, second sketch, on paper (round W2, second look;
//! the user's model of 2026-12-20: lines any way, nodes more than junctions, steepness by
//! depth in a band). `minecart_gen::roam` makes it; this draws it over the hollows and
//! measures it along rides.
//!
//! ```text
//! cargo run --release -p minecart_gen --example roam -- --seed 1 --out screenshots/w2/roam
//! ```
//!
//! For each layout: `<name>_top.png` (a slab of the world from above), `<name>_paths.png`
//! (rides from above), `<name>_side.png` (a cut), `<name>_rides.png` (rides unrolled) and
//! one `index.html` with the pictures and the
//! numbers, taken over `--seeds` seeds (from 1) and `--rides` rides of `--km` km a seed. The
//! table is also printed as Markdown. `--numbers` skips the pictures; `--only <name>`;
//! `--starts cells` picks the lattice's rides by where their first node is on the grid, so
//! that settings which move the nodes about are ridden along the same rides;
//! `--tune cell=100,layer=15,band=1.5,radius=18,look=36,rock=0.05,air=1,apart=0,second=1,fall0=6,fall1=27,long=3,in=3`
//! changes the layout named `busy` (C, the defaults); `lattice=1` makes it the warped lattice
//! (`minecart_gen::lattice`), which is also the layout named `lattice` (E); `--only` takes
//! several names with commas.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use glam::DVec3;
use minecart_gen::camera::par_rows as rows;
use minecart_gen::hollows::{HollowParams, Hollows, Kind, Region};
use minecart_gen::lattice::Lattice;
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
        NodeKind::Flyover => [255, 110, 220],
        NodeKind::MergeSplit => [255, 160, 60],
        NodeKind::Waypoint => [170, 170, 180],
        NodeKind::Start => [120, 255, 120],
        NodeKind::End => [200, 80, 255],
    }
}

const KINDS: [(NodeKind, &str); 8] = [
    (NodeKind::Split, "split"),
    (NodeKind::Merge, "merge"),
    (NodeKind::Crossing, "level crossing"),
    (NodeKind::Waypoint, "waypoint"),
    (NodeKind::Start, "line start"),
    (NodeKind::End, "line end"),
    (NodeKind::MergeSplit, "merge and split"),
    (NodeKind::Flyover, "flyover"),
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
    /// For every point: in a hollow or within a window's depth of one.
    open: Vec<bool>,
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
        let track = self.roam.track_in(&self.web, a, b);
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
        let open = track
            .pts
            .iter()
            .map(|p| region.sd(*p).0 < WINDOW + 1.5)
            .collect();
        let l = Arc::new(Link { track, kind, open });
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
    passed: [usize; 8],
    lengths: Vec<f64>,
    turned: f64,
    missed: usize,
    /// Of links of real pieces: those with no way home, too steep, too gentle; how far off
    /// the coasting speed of its depth each arrives (slow end, fast end), m/s; the most
    /// pull along each, degrees.
    why: [usize; 3],
    slow: Vec<f64>,
    fast: Vec<f64>,
    pulls: Vec<f64>,
    links: usize,
    /// Rides that came to a line's end, and those that ended behind a split (a blockage on
    /// one way out of a junction) rather than with no choice before them.
    ended: usize,
    ended_after_split: usize,
    rides: usize,
    left_box: usize,
    /// Steps of a ride after which, 180 m on, it heads the same way (within 45 degrees),
    /// to a side, back.
    ahead: [f64; 3],
    /// The links of the one ride this tally began with (not merged).
    path: Vec<(Cell, Cell)>,
}

impl Tally {
    fn merge(&mut self, o: Tally) {
        self.metres += o.metres;
        for i in 0..4 {
            self.in_kind[i] += o.in_kind[i];
        }
        for i in 0..8 {
            self.passed[i] += o.passed[i];
        }
        self.stays.extend(o.stays);
        self.rocks.extend(o.rocks);
        self.lengths.extend(o.lengths);
        self.turned += o.turned;
        self.missed += o.missed;
        for i in 0..3 {
            self.why[i] += o.why[i];
        }
        self.slow.extend(o.slow);
        self.fast.extend(o.fast);
        self.pulls.extend(o.pulls);
        self.links += o.links;
        self.ended += o.ended;
        self.ended_after_split += o.ended_after_split;
        self.rides += o.rides;
        self.left_box += o.left_box;
        for i in 0..3 {
            self.ahead[i] += o.ahead[i];
        }
    }
}

/// Where a ride heads 180 m on, seen from above, against where it heads now: the same way
/// (within 45 degrees), to a side, back; counted at every step of the ride.
fn heads_on(world: &World, path: &[(Cell, Cell)]) -> [f64; 3] {
    let mut pts: Vec<DVec3> = Vec::new();
    for (a, b) in path {
        let l = world.link(*a, *b);
        pts.extend(l.track.pts.iter().skip(usize::from(!pts.is_empty())));
    }
    let ways: Vec<f64> = pts
        .windows(2)
        .map(|w| w[1] - w[0])
        .filter(|d| d.x.hypot(d.z) > 1e-6)
        .map(|d| d.z.atan2(d.x).to_degrees())
        .collect();
    let lag = (180.0 / STEP) as usize;
    let mut out = [0.0; 3];
    for i in 0..ways.len().saturating_sub(lag) {
        let d = ((ways[i + lag] - ways[i] + 180.0).rem_euclid(360.0) - 180.0).abs();
        out[if d < 45.0 {
            0
        } else if d < 135.0 {
            1
        } else {
            2
        }] += 1.0;
    }
    out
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
            // Two lines cross, on the level or one over the other: the one that came in
            // first goes out first.
            NodeKind::Crossing | NodeKind::Flyover => {
                let i = world.web.ins[&at]
                    .iter()
                    .position(|c| Some(*c) == from)
                    .unwrap_or(0);
                outs[i]
            }
            _ => outs[rng.below(outs.len() as u64) as usize],
        };
        last_was_split = outs.len() == 2 && !world.web.passes(at);
        let l = world.link(at, to);
        t.path.push((at, to));
        t.links += 1;
        t.lengths.push(l.track.len);
        t.turned += l.track.turned;
        t.missed += !l.track.home as usize;
        if let Some((miss, lo, hi, want, pull)) = l.track.real {
            use minecart_gen::link::Miss;
            match miss {
                Some(Miss::NoWay) => t.why[0] += 1,
                Some(Miss::Steep) => t.why[1] += 1,
                Some(Miss::Gentle) => t.why[2] += 1,
                None => {}
            }
            if miss.is_none() {
                t.slow.push(lo - want);
                t.fast.push(hi - want);
                t.pulls.push(pull);
            }
        }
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

/// How far a line can be seen, metres, and how much of a sight line's ends may be rock (a
/// drift's wall open onto a hollow is a window).
const VIEW: f64 = 210.0;
const WINDOW: f64 = 3.0;

/// Is the straight line from `a` to `b` clear of rock, the first and last metres not counted?
fn clear(region: &Region, a: DVec3, b: DVec3) -> bool {
    let len = (b - a).length();
    let dir = (b - a) / len.max(1e-9);
    let mut t = WINDOW;
    while t < len - WINDOW {
        let d = region.sd(a + dir * t).0;
        if d >= 0.0 {
            return false;
        }
        t += (-d).max(1.5);
    }
    true
}

/// Other lines along a ride.
#[derive(Default)]
struct Views {
    eyes: usize,
    /// Places with 0, 1, 2, 3, 4 or more other lines in view.
    lines: [usize; 5],
    /// Of the places with a line in view: the cart is in a hollow there.
    from_hollow: usize,
    /// Metres of other track within `VIEW` of the cart, summed over the places.
    near_track: f64,
    /// Metres of other track in view at each place.
    seen: Vec<f64>,
    /// Those metres summed, by how far off: under 60 m, 60 to 120 m, beyond.
    bands: [f64; 3],
}

impl Views {
    fn merge(&mut self, o: Views) {
        self.eyes += o.eyes;
        for i in 0..5 {
            self.lines[i] += o.lines[i];
        }
        self.from_hollow += o.from_hollow;
        self.near_track += o.near_track;
        self.seen.extend(o.seen);
        for i in 0..3 {
            self.bands[i] += o.bands[i];
        }
    }
}

/// Other lines in view along the first `metres` of a ride, looked for every 30 m.
fn views(world: &World, path: &[(Cell, Cell)], metres: f64) -> Views {
    let mut v = Views::default();
    let mut ridden = 0.0;
    // Links from nodes this near can come within view (the few long links of stranded nodes
    // from further off are missed).
    let flat = VIEW + reach_flat(world);
    let grow = DVec3::new(flat, VIEW + world.roam.params.fall.1, flat);
    for (n, id) in path.iter().enumerate() {
        if ridden >= metres {
            break;
        }
        let l = world.link(id.0, id.1);
        ridden += l.track.len;
        let (mut lo, mut hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
        for p in &l.track.pts {
            lo = lo.min(*p);
            hi = hi.max(*p);
        }
        let mut pairs: Vec<(Cell, Cell)> = world
            .web
            .nodes
            .values()
            .filter(|node| node.p.cmpge(lo - grow).all() && node.p.cmple(hi + grow).all())
            .flat_map(|node| {
                world
                    .web
                    .outs
                    .get(&node.cell)
                    .into_iter()
                    .flatten()
                    .map(|b| (node.cell, *b))
            })
            .filter(|m| m != id)
            .collect();
        pairs.sort_unstable();
        let near: Vec<Arc<Link>> = rows(pairs.len(), |i| world.link(pairs[i].0, pairs[i].1));
        let eyes: Vec<usize> = (0..l.track.pts.len() - 1).step_by(10).collect();
        let per = rows(eyes.len(), |e| {
            let i = eyes[e];
            let p = l.track.pts[i];
            let eye = p + DVec3::Y * 1.5;
            let region = world.roam.hollows.region(
                eye - DVec3::splat(VIEW + 2.0),
                eye + DVec3::splat(VIEW + 2.0),
            );
            let can_see = region.sd(p).0 < WINDOW + 1.5;
            let mut near_track = 0.0;
            let mut bands = [0.0f64; 3];
            let mut visible: Vec<(Cell, Cell)> = Vec::new();
            for (m, mid) in near.iter().zip(&pairs) {
                // The ride's own last and next links are its own line.
                let own =
                    (n > 0 && *mid == path[n - 1]) || (n + 1 < path.len() && *mid == path[n + 1]);
                let mut seen = false;
                for j in (0..m.track.pts.len()).step_by(2) {
                    let q = m.track.pts[j];
                    let far = (q - p).length();
                    if far > VIEW {
                        continue;
                    }
                    near_track += 2.0 * STEP;
                    if own || !can_see || !m.open[j] {
                        continue;
                    }
                    // A line that leaves or joins this link is its own business near the
                    // node they share.
                    let from_shared = (mid.0 == id.0 || mid.0 == id.1) && (j as f64) * STEP < 40.0
                        || (mid.1 == id.0 || mid.1 == id.1)
                            && ((m.track.pts.len() - 1 - j) as f64) * STEP < 40.0;
                    if clear(&region, eye, q + DVec3::Y) {
                        bands[if far < 60.0 {
                            0
                        } else if far < 120.0 {
                            1
                        } else {
                            2
                        }] += 2.0 * STEP;
                        seen = seen || !from_shared;
                    }
                }
                if seen {
                    visible.push(*mid);
                }
            }
            // Lines, not links: links in view that join one another are one line.
            let mut group: Vec<usize> = (0..visible.len()).collect();
            for a in 0..visible.len() {
                for b in 0..a {
                    let (x, y) = (visible[a], visible[b]);
                    if x.0 == y.0 || x.0 == y.1 || x.1 == y.0 || x.1 == y.1 {
                        let (ga, gb) = (group[a], group[b]);
                        for g in &mut group {
                            if *g == ga {
                                *g = gb;
                            }
                        }
                    }
                }
            }
            group.sort_unstable();
            group.dedup();
            (group.len().min(4), l.kind[i] > 0, near_track, bands)
        });
        for (lines, in_hollow, near_track, bands) in per {
            v.seen.push(bands.iter().sum());
            for i in 0..3 {
                v.bands[i] += bands[i];
            }
            v.eyes += 1;
            v.lines[lines] += 1;
            v.from_hollow += (lines > 0 && in_hollow) as usize;
            v.near_track += near_track;
        }
    }
    v
}

/// How far a link of this network runs seen from above (not the few long links of the
/// cell network's stranded nodes).
fn reach_flat(world: &World) -> f64 {
    let p = &world.roam.params;
    if p.lattice {
        world.roam.reach()
    } else {
        world.roam.reach() / p.long.max(1.0)
    }
}

/// Nodes near the top of the box's middle that have a line out.
/// Where rides begin: nodes near the top of the box, round its middle. With `by_cell`
/// (the lattice only) they are picked by their place on the grid and their layer, not by
/// where they stand, so that the same rides are ridden whatever moves the nodes about
/// (`nudge`, `lhold`, `lturn`).
fn starts(world: &World, n: usize, rng: &mut Rng, by_cell: bool) -> Vec<Cell> {
    let lat = Lattice::around(&world.roam, world.lo, world.hi);
    let (quad, top) = (world.roam.params.lat.quad, -world.hi.y);
    let mut ids: Vec<Cell> = world
        .web
        .nodes
        .values()
        .filter(|node| {
            let c = node.cell;
            let here = if by_cell && world.roam.params.lattice {
                let depth = lat.depth(Lattice::layer(c));
                (c[0] as f64 * quad).abs() < 800.0
                    && (c[2] as f64 * quad).abs() < 800.0
                    && depth > top + 15.0
                    && depth < top + 120.0
            } else {
                node.p.x.abs() < 800.0
                    && node.p.z.abs() < 800.0
                    && node.p.y > world.hi.y - 120.0
                    && node.p.y < world.hi.y
            };
            here && world.web.outs.contains_key(&c)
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

/// Rides from above, each in its own colour and brighter as it goes, a dot where it begins;
/// the white bar is 500 m. The frame is set on whole hundreds of metres, so that the same
/// rides drawn with other settings fall on the same picture.
fn paths(world: &World, out: &str, name: &str, rides: &[Vec<(Cell, Cell)>]) {
    const HUES: [[u8; 3]; 8] = [
        [255, 140, 50],
        [90, 190, 255],
        [130, 220, 110],
        [240, 100, 170],
        [250, 215, 80],
        [170, 140, 255],
        [90, 215, 200],
        [235, 235, 235],
    ];
    const DARK: [u8; 3] = [22, 21, 26];
    let lines: Vec<Vec<DVec3>> = rides
        .iter()
        .map(|r| {
            r.iter()
                .flat_map(|(a, b)| world.link(*a, *b).track.pts.clone())
                .collect()
        })
        .collect();
    let (mut lo, mut hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
    for p in lines.iter().flatten() {
        lo = lo.min(*p);
        hi = hi.max(*p);
    }
    if !lo.is_finite() {
        return;
    }
    let size = 1400usize;
    let round = |v: f64, to: f64| (v / to).round() * to;
    let side = (((hi.x - lo.x).max(hi.z - lo.z) + 300.0) / 500.0).ceil() * 500.0;
    let mid = DVec3::new(
        round(0.5 * (lo.x + hi.x), 200.0),
        0.0,
        round(0.5 * (lo.z + hi.z), 200.0),
    );
    let s = size as f64 / side;
    let at = |p: DVec3| {
        (
            (p.x - mid.x) * s + size as f64 / 2.0,
            (p.z - mid.z) * s + size as f64 / 2.0,
        )
    };
    let mut c = Canvas {
        px: vec![DARK; size * size],
        w: size,
        h: size,
    };
    for (n, line) in lines.iter().enumerate() {
        for (i, w) in line.windows(2).enumerate() {
            let t = 0.45 + 0.55 * i as f64 / line.len() as f64;
            c.seg(at(w[0]), at(w[1]), 1, blend(DARK, HUES[n % 8], t));
        }
    }
    for (n, line) in lines.iter().enumerate() {
        if let Some(p) = line.first() {
            let (x, y) = at(*p);
            c.dot(x, y, 6, [0, 0, 0]);
            c.dot(x, y, 5, HUES[n % 8]);
        }
    }
    let y = size as f64 - 28.0;
    c.seg((28.0, y), (28.0 + 500.0 * s, y), 2, [255, 255, 255]);
    write_png(
        format!("{out}/{name}_paths.png").as_ref(),
        &c.px,
        size,
        size,
    )
    .unwrap();
}

/// A slab from above and a cut from the side, round the middle of the box.
fn maps(world: &World, out: &str, name: &str) {
    let (long, wide, deep, slab, thick) = (1500.0, 1000.0, 600.0, 50.0, 40.0);
    let mid = DVec3::new(0.0, 0.5 * (world.lo.y + world.hi.y), 0.0);
    let lo = mid - DVec3::new(long / 2.0, deep / 2.0, wide / 2.0);
    let hi = mid + DVec3::new(long / 2.0, deep / 2.0, wide / 2.0);
    let region = world.roam.hollows.region(lo, hi);
    // Links from nodes this near can cross the map (not the few long links of stranded nodes).
    let flat = reach_flat(world) + 40.0;
    let reach = DVec3::new(flat, world.roam.params.fall.1 + 10.0, flat);
    let mut links: Vec<Arc<Link>> = Vec::new();
    let mut cells: Vec<(Cell, NodeKind)> = Vec::new();
    let mut ids: Vec<&Cell> = world.web.nodes.keys().collect();
    ids.sort_unstable();
    let near: Vec<Cell> = ids
        .into_iter()
        .filter(|c| {
            let p = world.web.nodes[*c].p;
            p.cmpge(lo - reach).all() && p.cmple(hi + reach).all()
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
    let (mut view_rides, mut view_km) = (2usize, 3.0);
    let mut by_cell = false;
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
            "--view-rides" => view_rides = next.parse().expect("--view-rides <n>"),
            "--view-km" => view_km = next.parse().expect("--view-km <n>"),
            "--starts" => by_cell = next == "cells",
            "--numbers" => {
                numbers = true;
                i += 1;
                continue;
            }
            other => panic!("unknown argument {other}"),
        }
        i += 2;
    }
    // `--numbers` leaves the lines in view out unless `--view-rides` is given too.
    if numbers && !v.iter().any(|a| a == "--view-rides") {
        view_rides = 0;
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
            "fork" => tuned.fork = v,
            "radius" => tuned.radius = v,
            "real" => tuned.real = v != 0.0,
            "look" => tuned.look = v,
            "rock" => tuned.rock_nodes = v,
            "air" => tuned.air_nodes = v,
            "apart" => tuned.apart = v,
            "second" => tuned.second_out = v,
            "fall0" => tuned.fall.0 = v,
            "fall1" => tuned.fall.1 = v,
            "long" => tuned.long = v,
            "in" => tuned.most_in = v as usize,
            "lattice" => tuned.lattice = v != 0.0,
            "quad" => tuned.lat.quad = v,
            "lsecond" => tuned.lat.second = v,
            "llong" => tuned.lat.long = v,
            "lspiral" => tuned.lat.long_mix.0 = v,
            "lswitch" => tuned.lat.long_mix.1 = v,
            "lback" => tuned.lat.back = v,
            "lfly" => tuned.lat.fly = v,
            "lcross" => tuned.lat.cross = v,
            "lover" => tuned.lat.over = v,
            "lhold" => tuned.lat.hold = v > 0.5,
            "lsides" => tuned.lat.sides = v > 0.5,
            "lturn" => tuned.lat.turn = v,
            "lslip" => tuned.lat.slip = v,
            "ltight" => {
                if v > 0.5 {
                    [tuned.lat.lap_switchback, tuned.lat.lap_oval] =
                        minecart_gen::lattice::LAP_TIGHT;
                }
            }
            "swingdeep" => tuned.lat.swing_deep = v,
            "jitter" => tuned.lat.jitter = v,
            "warp" => tuned.lat.warp = v,
            "warpscale" => tuned.lat.warp_scale = v,
            "nudge" => tuned.lat.nudge = v,
            "sweep" => tuned.lat.sweep = v,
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
                ..RoamParams::calm()
            },
        },
        Layout {
            name: "roam",
            title: "B: roaming",
            what: "The same nodes and links; each link roams through the most air it finds, turning any way, and comes home to its end node as its fall runs out.",
            params: RoamParams::calm(),
        },
        Layout {
            name: "busy",
            title: "C: roaming, busier",
            what: "Nodes closer together (cells 100 m square and 15 m tall, a link falling 6 to 27 m), every node asking for a second line out, and next to no nodes in solid rock: about as many splits as today.",
            params: tuned,
        },
        Layout {
            name: "thin",
            title: "D: roaming, thinner",
            what: "As B, but one node in four asks for a second line out instead of six in ten: fewer lines through each hollow, and fewer choices.",
            params: RoamParams {
                second_out: 0.25,
                ..RoamParams::calm()
            },
        },
        Layout {
            name: "lattice",
            title: "E: the lattice",
            what: "The network as a warped lattice (the rethink of 2026-12-21): layers of nodes a link's fall apart, each node sending one or two lines to the four nodes under it, every link in a box of its own, real pieces.",
            params: RoamParams {
                lattice: true,
                real: true,
                radius: 8.0,
                ..tuned
            },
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
        if only
            .as_ref()
            .is_some_and(|o| !o.split(',').any(|n| n == lay.name))
        {
            continue;
        }
        titles.push(lay.title);
        let t0 = Instant::now();
        let mut tally = Tally::default();
        let mut census = [0usize; 8];
        let mut in_air = (0usize, 0usize);
        let mut volume = 0.0;
        let mut seen = Views::default();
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
            let st = starts(&world, n_rides, &mut rng, by_cell);
            let per = rows(st.len(), |i| {
                let mut rng = Rng::new(s, i as u64, 8);
                let mut t = Tally::default();
                let r = ride(&world, st[i], km * 1000.0, &mut rng, &mut t);
                t.ahead = heads_on(&world, &t.path);
                (t, r)
            });
            let mut shown = Vec::new();
            let mut ridden: Vec<Vec<(Cell, Cell)>> = Vec::new();
            for (n, (t, r)) in per.into_iter().enumerate() {
                if n < view_rides {
                    seen.merge(views(&world, &t.path, view_km * 1000.0));
                }
                if ridden.len() < 8 {
                    ridden.push(t.path.clone());
                }
                tally.merge(t);
                if shown.len() < 6 {
                    shown.push(r);
                }
            }
            if s == seed && !numbers {
                maps(&world, &out, lay.name);
                strips(&out, lay.name, &shown, bore);
                paths(&world, &out, lay.name, &ridden);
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
            "**Of a ride, in a hollow or a natural bore** (the target: a little under half; a bore here is rock under 60 m between two hollows)",
            format!(
                "**{:.1} %**",
                100.0 * (tally.in_kind.iter().sum::<f64>()
                    + tally.rocks.iter().filter(|r| **r < bore).sum::<f64>())
                    / tally.metres
            ),
        );
        cell(
            "**Of a ride, in a hollow** (the lattice of page 1: 11 %; a line with no node to reach: 40 %)",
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
            "**Passed a km of ride: splits, merges, level crossings, waypoints, flyovers** (a node where lines merge and split at once counts as both; today: 3.7 splits, no merges)",
            format!(
                "**{:.1}, {:.1}, {:.1}, {:.1}, {:.1}**",
                (tally.passed[0] + tally.passed[6]) as f64 / k,
                (tally.passed[1] + tally.passed[6]) as f64 / k,
                tally.passed[2] as f64 / k,
                tally.passed[3] as f64 / k,
                tally.passed[7] as f64 / k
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
        let ahead: f64 = tally.ahead.iter().sum::<f64>().max(1.0);
        cell(
            "180 m on, a ride heads the same way (within 45 degrees) / to a side / back, % (any way at all: 25 / 50 / 25)",
            format!(
                "{:.0} / {:.0} / {:.0}",
                100.0 * tally.ahead[0] / ahead,
                100.0 * tally.ahead[1] / ahead,
                100.0 * tally.ahead[2] / ahead
            ),
        );
        cell(
            "Links that did not come home within the band",
            format!(
                "{:.1} %",
                100.0 * tally.missed as f64 / tally.links.max(1) as f64
            ),
        );
        if !tally.pulls.is_empty() {
            let n = tally.links.max(1) as f64;
            tally.slow.sort_by(f64::total_cmp);
            tally.fast.sort_by(f64::total_cmp);
            tally.pulls.sort_by(f64::total_cmp);
            cell(
                "Real pieces: links with no way onto their node / too steep for the band / too gentle",
                format!(
                    "{:.1} % / {:.1} % / {:.1} %",
                    100.0 * tally.why[0] as f64 / n,
                    100.0 * tally.why[1] as f64 / n,
                    100.0 * tally.why[2] as f64 / n
                ),
            );
            cell(
                "Real pieces: a cart that left at its node's coasting speed arrives off the next node's by, m/s: slowest 1 in 20 / median / fastest 1 in 20",
                format!(
                    "{:+.1} / {:+.1} / {:+.1}",
                    pct(&tally.slow, 0.05),
                    pct(&tally.fast, 0.5),
                    pct(&tally.fast, 0.95)
                ),
            );
            cell(
                "Real pieces: the most pull past the bank along a link, degrees: median / 1 in 20 over / most",
                format!(
                    "{:.0} / {:.0} / {:.0}",
                    pct(&tally.pulls, 0.5),
                    pct(&tally.pulls, 0.95),
                    pct(&tally.pulls, 1.0)
                ),
            );
        }
        cell(
            "**Rides that came to a line's end** before their length (of them behind a split, so a blockage the player could have avoided)",
            format!("**{} of {}** ({})", tally.ended, tally.rides, tally.ended_after_split),
        );
        cell(
            "Rides that left the measured box",
            format!("{}", tally.left_box),
        );
        cell(
            "Of all nodes, %: split / merge / level crossing / waypoint / line start / line end / merge and split / flyover",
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
        if seen.eyes > 0 {
            let e = seen.eyes as f64;
            seen.seen.sort_by(f64::total_cmp);
            let all: f64 = seen.bands.iter().sum::<f64>().max(1e-9);
            cell(
                "**Other lines in view**: none / 1 / 2 / 3 / 4 or more, % of the ride (the target: none to three; the lattice of page 1: 93 / 5 / 2 / 1 / 0)",
                format!(
                    "**{}**",
                    seen.lines.iter().map(|n| format!("{:.0}", 100.0 * *n as f64 / e)).collect::<Vec<_>>().join(" / ")
                ),
            );
            cell(
                "Of the places with a line in view, the cart is in a hollow",
                format!(
                    "{:.0} %",
                    100.0 * seen.from_hollow as f64 / (seen.eyes - seen.lines[0]).max(1) as f64
                ),
            );
            cell(
                "**Other track in view at once, m**: average / 1 place in 10 over / 1 in 100 over / most",
                format!(
                    "**{:.0} / {:.0} / {:.0} / {:.0}**",
                    seen.seen.iter().sum::<f64>() / e,
                    pct(&seen.seen, 0.9),
                    pct(&seen.seen, 0.99),
                    pct(&seen.seen, 1.0)
                ),
            );
            cell(
                "of it under 60 m off / 60 to 120 m / beyond, %",
                seen.bands
                    .iter()
                    .map(|b| format!("{:.0}", 100.0 * b / all))
                    .collect::<Vec<_>>()
                    .join(" / "),
            );
            cell(
                "**That track as triangles, at 200 a metre** (rails, ties and spikes, no timber under it; the budget for everything is 500,000): average / 1 in 100 over / most",
                format!(
                    "**{:.0}k / {:.0}k / {:.0}k**",
                    0.2 * seen.seen.iter().sum::<f64>() / e,
                    0.2 * pct(&seen.seen, 0.99),
                    0.2 * pct(&seen.seen, 1.0)
                ),
            );
            cell(
                "Other track within 210 m of the cart, km",
                format!("{:.1}", seen.near_track / e / 1000.0),
            );
        }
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
             <figure><img src='{n}_paths.png'><figcaption>Up to eight rides from above, each its own colour and brighter as it goes, a dot where it begins; the white bar is 500 m.</figcaption></figure>\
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
    let p = RoamParams::calm();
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
         <dl><dt>Node</dt><dd>A place the track goes on purpose. The world is cut into cells {:.0} m square and {:.0} m tall; each cell picks its own node, the best spot of hollow in it (a sited big cavern first); a cell of solid rock has a node one time in five. A node with no lower node in reach falls up to twice as far to find one, so no line ends where the rider had no choice. So any piece of the world gives the same nodes, whatever was asked before.</dd>\
         <dt>What a node is</dt><dd>By its lines in and out: {} (one in, two out), {} (two or three in, one out), {} (two or three in, two out), {} (two in, two out, three times in ten: two lines cross on the level, no choice), {} (one in, one out), {} (no line in), {} (no line out: no lower node in reach).</dd>\
         <dt>Link</dt><dd>The track from a node to a lower one. Every node's line runs on to the lower node it likes best (one its fall can reach, with room to roam, in a hollow); six nodes in ten ask for a second line out, to a node no line has reached if there is one. A link's track depends on its two ends alone: it leaves one, roams through the most air it finds, turning any way (no tighter than {:.0} m), loops if it likes, and comes home to the other as its fall runs out.</dd></dl>\
         <p>Hollows: {}{}{}{}. The white bar is 100 m, the faint lines are 100 m apart. The numbers are over {seeds} seeds, {n_rides} rides of {km:.0} km a seed taking a way at random at every split; lines in view on {view_rides} of those rides a seed for {view_km:.0} km each, looked for every 30 m (a line is in view when some point of it is within 210 m of the cart and the straight line between is clear of rock, the first and last 3 m not counted; links that join one another are one line).</p>\n",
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
