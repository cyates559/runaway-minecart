//! The network of track through the hollows on paper (round W2, second look, page 1: the
//! rough layout). No solver, no supports, no window: junctions from the seed and the place,
//! links as plain curves at a steady fall (`minecart_gen::network`), drawn over the hollows
//! and measured along rides.
//!
//! ```text
//! cargo run --release -p minecart_gen --example graph -- --seed 1 --out screenshots/w2/graph
//! ```
//!
//! For each layout it writes `<name>_top.png` (one level of the network from above, through
//! the slab of world that level lies in), `<name>_side.png` (a cut along the way the levels
//! fall), `<name>_rides.png` (rides unrolled: hollow or rock, junctions, lines in view) and one
//! `index.html` with the pictures and the numbers. The numbers are taken over `--seeds` seeds
//! (from 1) and `--rides` rides of `--km` km a seed; lines in view on `--view-rides` of them
//! for `--view-km` km. `--only <name>` draws one layout; `--quick` is a small run for a look
//! at the page. The comparison table is also printed as Markdown.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use glam::DVec3;
use minecart_gen::camera::par_rows as rows;
use minecart_gen::hollows::{HollowParams, Hollows, Kind, Region};
use minecart_gen::network::{LinkPath, NetParams, Network, NodeId, NodeKind};
use minecart_gen::replay::write_png;
use minecart_gen::rng::Rng;

/// The game draws this far.
const VIEW: f64 = 210.0;
/// A drift's wall is open onto a hollow (a window) when the hollow is this near the track.
const WINDOW: f64 = 3.0;

const ROCK: [u8; 3] = [34, 32, 36];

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

fn pct(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[((sorted.len() - 1) as f64 * q).round() as usize]
}

/// A link with what the hollows are along it.
struct Link {
    path: LinkPath,
    /// For every point: 0 in rock, else 1 + the kind's index.
    kind: Vec<u8>,
    /// For every point: metres into rock (positive) or air, roughly.
    sd: Vec<f32>,
    lo: DVec3,
    hi: DVec3,
}

impl Link {
    fn id(&self) -> (NodeId, NodeId) {
        (self.path.from, self.path.to)
    }
}

/// A network with what has been asked of it remembered.
struct World {
    net: Network,
    nodes: Mutex<HashMap<NodeId, DVec3>>,
    links: Mutex<HashMap<(NodeId, NodeId), Arc<Link>>>,
}

impl World {
    fn new(net: Network) -> Self {
        Self {
            net,
            nodes: Mutex::new(HashMap::new()),
            links: Mutex::new(HashMap::new()),
        }
    }

    fn node(&self, id: NodeId) -> DVec3 {
        if let Some(p) = self.nodes.lock().unwrap().get(&id) {
            return *p;
        }
        let p = self.net.node(id);
        self.nodes.lock().unwrap().insert(id, p);
        p
    }

    fn link(&self, from: NodeId, to: NodeId) -> Arc<Link> {
        if let Some(l) = self.links.lock().unwrap().get(&(from, to)) {
            return l.clone();
        }
        let path = self
            .net
            .link_between(from, to, self.node(from), self.node(to));
        let mut lo = DVec3::splat(f64::INFINITY);
        let mut hi = DVec3::splat(f64::NEG_INFINITY);
        for p in &path.pts {
            lo = lo.min(*p);
            hi = hi.max(*p);
        }
        let region = self.net.hollows.region(lo, hi);
        let (mut kind, mut sd) = (Vec::new(), Vec::new());
        for p in &path.pts {
            let (d, k) = region.sd(*p);
            kind.push(if d < 0.0 { 1 + index(k) as u8 } else { 0 });
            sd.push(d as f32);
        }
        let l = Arc::new(Link {
            path,
            kind,
            sd,
            lo,
            hi,
        });
        self.links.lock().unwrap().insert((from, to), l.clone());
        l
    }

    /// Every link that leaves a junction standing in the box.
    fn links_from(&self, lo: DVec3, hi: DVec3) -> Vec<Arc<Link>> {
        let mut out = Vec::new();
        for id in self.net.nodes_in(lo, hi) {
            for to in self.net.outs(id) {
                out.push(self.link(id, to));
            }
        }
        out
    }
}

/// One ride: the links in order, taking a way at random at every split.
fn ride(world: &World, start: NodeId, metres: f64, rng: &mut Rng) -> Vec<Arc<Link>> {
    let mut at = start;
    let mut out = Vec::new();
    let mut len = 0.0;
    while len < metres {
        let outs = world.net.outs(at);
        let to = outs[rng.below(outs.len() as u64) as usize];
        let l = world.link(at, to);
        len += l.path.len;
        out.push(l);
        at = to;
    }
    out
}

/// Where rides start: junctions round the middle of the world.
fn starts(world: &World, n: usize, rng: &mut Rng) -> Vec<NodeId> {
    let ids = world.net.nodes_in(
        DVec3::new(-900.0, -700.0, -900.0),
        DVec3::new(900.0, -200.0, 900.0),
    );
    (0..n)
        .map(|_| ids[rng.below(ids.len() as u64) as usize])
        .collect()
}

/// What rides meet, summed over rides.
#[derive(Default)]
struct Tally {
    metres: f64,
    in_kind: [f64; 4],
    stays: Vec<f64>,
    stays_kind: [Vec<f64>; 4],
    rocks: Vec<f64>,
    splits: usize,
    merges: usize,
    drops: usize,
    links: usize,
    spirals: usize,
    turns: f64,
    grades: Vec<f64>,
    lengths: Vec<f64>,
    junctions: usize,
    junctions_in_air: usize,
    /// The longest run of ride with no junction.
    longest_link: f64,
    /// By how hollow the region is (most solid third, middle, most hollow): metres, in air.
    by_region: [(f64, f64); 3],
}

impl Tally {
    fn add(&mut self, world: &World, r: &[Arc<Link>]) {
        let mut run = 0.0;
        let mut was = 0u8;
        let mut first = true;
        for l in r {
            self.links += 1;
            self.grades.push(l.path.grade);
            self.lengths.push(l.path.len);
            self.longest_link = self.longest_link.max(l.path.len);
            if l.path.turns > 0.0 {
                self.spirals += 1;
                self.turns += l.path.turns;
            }
            match world.net.kind(l.path.from.row) {
                NodeKind::Merge => self.merges += 1,
                NodeKind::SideSplit => self.splits += 1,
                NodeKind::DropSplit => {
                    self.splits += 1;
                    if l.path.to.level < l.path.from.level {
                        self.drops += 1;
                    }
                }
            }
            let h = &world.net.hollows;
            let amount = h.amount_at(l.path.pts[l.path.pts.len() / 2]);
            let third = h.params.amount_spread / 3.0;
            let bin = if amount < h.params.amount - third {
                0
            } else if amount > h.params.amount + third {
                2
            } else {
                1
            };
            self.by_region[bin].0 += l.path.len;
            self.by_region[bin].1 +=
                l.path.len * l.kind.iter().filter(|k| **k > 0).count() as f64 / l.kind.len() as f64;
            self.junctions += 1;
            if l.kind[0] > 0 {
                self.junctions_in_air += 1;
            }
            // A point a metre, the last one being the next link's first.
            let step = l.path.len / (l.path.pts.len() - 1) as f64;
            for &k in &l.kind[..l.kind.len() - 1] {
                self.metres += step;
                if k > 0 {
                    self.in_kind[k as usize - 1] += step;
                }
                if (k > 0) != (was > 0) && run > 0.0 {
                    // The run a ride starts in is cut short: left out.
                    if !first {
                        if was > 0 {
                            self.stays.push(run);
                            self.stays_kind[was as usize - 1].push(run);
                        } else {
                            self.rocks.push(run);
                        }
                    }
                    first = false;
                    run = 0.0;
                }
                was = k;
                run += step;
            }
        }
    }

    fn merge(&mut self, o: Tally) {
        self.metres += o.metres;
        for i in 0..3 {
            self.by_region[i].0 += o.by_region[i].0;
            self.by_region[i].1 += o.by_region[i].1;
        }
        for i in 0..4 {
            self.in_kind[i] += o.in_kind[i];
            self.stays_kind[i].extend(&o.stays_kind[i]);
        }
        self.stays.extend(o.stays);
        self.rocks.extend(o.rocks);
        self.splits += o.splits;
        self.merges += o.merges;
        self.drops += o.drops;
        self.links += o.links;
        self.spirals += o.spirals;
        self.turns += o.turns;
        self.grades.extend(o.grades);
        self.lengths.extend(o.lengths);
        self.junctions += o.junctions;
        self.junctions_in_air += o.junctions_in_air;
        self.longest_link = self.longest_link.max(o.longest_link);
    }

    fn sort(&mut self) {
        self.stays.sort_by(f64::total_cmp);
        self.rocks.sort_by(f64::total_cmp);
        self.grades.sort_by(f64::total_cmp);
        self.lengths.sort_by(f64::total_cmp);
        for v in &mut self.stays_kind {
            v.sort_by(f64::total_cmp);
        }
    }
}

/// The five ways of seeing another line (DECISIONS 2026-12-20), in the order a sighting is
/// named when more than one fits.
const WAYS: [&str; 5] = [
    "at a level crossing",
    "crossing over or under",
    "alongside",
    "through a window",
    "across a hollow",
];

/// Lines in view along rides.
#[derive(Default)]
struct Views {
    /// Places looked from.
    eyes: usize,
    metres: f64,
    /// Places with 0, 1, 2, 3, 4 or more other lines in view.
    lines: [usize; 5],
    /// Places where each way is in view, and how many times each comes into view.
    way_eyes: [usize; 5],
    way_times: [usize; 5],
    /// Places where a line crosses the ride's own, whether seen or not.
    level: usize,
    over_under: usize,
    /// Track within the draw distance of the cart, metres, summed over the eyes.
    near_track: f64,
    /// For the strip picture: lines in view at each eye of the first ride.
    strip: Vec<u8>,
}

impl Views {
    fn merge(&mut self, o: Views) {
        self.eyes += o.eyes;
        self.metres += o.metres;
        for i in 0..5 {
            self.lines[i] += o.lines[i];
            self.way_eyes[i] += o.way_eyes[i];
            self.way_times[i] += o.way_times[i];
        }
        self.level += o.level;
        self.over_under += o.over_under;
        self.near_track += o.near_track;
    }
}

/// Is the straight line from `a` to `b` clear of rock? The first and last metres do not
/// count: a track in a drift sees out through a window.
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

/// Where two links cross seen from above, if they do: metres along the first, and how far
/// the second is over it there. Not counted near a junction they share.
fn crossing(a: &Link, b: &Link) -> Option<(f64, f64)> {
    if a.lo.x > b.hi.x + 2.0
        || b.lo.x > a.hi.x + 2.0
        || a.lo.z > b.hi.z + 2.0
        || b.lo.z > a.hi.z + 2.0
    {
        return None;
    }
    let shared: Vec<NodeId> = [a.path.from, a.path.to]
        .into_iter()
        .filter(|n| *n == b.path.from || *n == b.path.to)
        .collect();
    let near_shared = |l: &Link, i: usize| {
        shared.iter().any(|n| {
            let s = if *n == l.path.from {
                i
            } else {
                l.path.pts.len() - 1 - i
            };
            s < 40
        })
    };
    let mut best: Option<(f64, f64, f64)> = None;
    for i in (0..a.path.pts.len()).step_by(2) {
        if near_shared(a, i) {
            continue;
        }
        let p = a.path.pts[i];
        for j in (0..b.path.pts.len()).step_by(2) {
            let q = b.path.pts[j];
            let d = (p.x - q.x).hypot(p.z - q.z);
            if d < 1.6 && best.is_none_or(|x| d < x.0) && !near_shared(b, j) {
                best = Some((d, i as f64, q.y - p.y));
            }
        }
    }
    best.map(|(_, s, dy)| (s, dy))
}

/// Lines in view along one ride, looked for every `every` metres.
fn views(world: &World, r: &[Arc<Link>], every: usize, keep_strip: bool) -> Views {
    let mut v = Views::default();
    let mut seen_before = [false; 5];
    for (n, l) in r.iter().enumerate() {
        let grow = DVec3::splat(VIEW + 2.0 * world.net.params.link + 60.0);
        let near = world.links_from(l.lo - grow, l.hi + grow);
        let near: Vec<&Arc<Link>> = near.iter().filter(|m| m.id() != l.id()).collect();
        // Lines that cross this link, seen or not; the ride's own next and last links are
        // its own line.
        let mut cross: HashMap<(NodeId, NodeId), (f64, f64)> = HashMap::new();
        for m in &near {
            let own =
                (n > 0 && m.id() == r[n - 1].id()) || (n + 1 < r.len() && m.id() == r[n + 1].id());
            if own {
                continue;
            }
            if let Some(c) = crossing(l, m) {
                if c.1.abs() < 2.5 {
                    v.level += 1;
                    cross.insert(m.id(), c);
                } else if c.1.abs() < 25.0 {
                    v.over_under += 1;
                    cross.insert(m.id(), c);
                }
            }
        }
        let mut i = 0;
        while i + 1 < l.path.pts.len() {
            let p = l.path.pts[i];
            v.eyes += 1;
            v.metres += every as f64;
            let eye = p + DVec3::Y * 1.5;
            let mut ways = [false; 5];
            let mut visible: Vec<&Arc<Link>> = Vec::new();
            let mut near_track = 0.0;
            let can_see = l.sd[i] < WINDOW as f32 + 1.5;
            let region = can_see.then(|| {
                world.net.hollows.region(
                    eye - DVec3::splat(VIEW + 2.0),
                    eye + DVec3::splat(VIEW + 2.0),
                )
            });
            let ahead =
                l.path.pts[(i + 2).min(l.path.pts.len() - 1)] - l.path.pts[i.saturating_sub(2)];
            for m in &near {
                // The nearest point of the other line that is in view.
                let mut best: Option<(f64, usize)> = None;
                let own = (n > 0 && m.id() == r[n - 1].id())
                    || (n + 1 < r.len() && m.id() == r[n + 1].id());
                for j in (0..m.path.pts.len()).step_by(6) {
                    let q = m.path.pts[j];
                    let d = (q - p).length();
                    if d > VIEW {
                        continue;
                    }
                    near_track += 6.0;
                    let Some(region) = &region else { continue };
                    if own || m.sd[j] > WINDOW as f32 + 1.5 || best.is_some_and(|b| b.0 <= d) {
                        continue;
                    }
                    // A line that leaves or joins this link is its own business near the
                    // junction they share.
                    let from_shared = [m.path.from, m.path.to].iter().any(|s| {
                        (*s == l.path.from || *s == l.path.to) && {
                            let along = if *s == m.path.from {
                                j
                            } else {
                                m.path.pts.len() - 1 - j
                            };
                            along < 40
                        }
                    });
                    if from_shared {
                        continue;
                    }
                    if clear(region, eye, q + DVec3::Y) {
                        best = Some((d, j));
                    }
                }
                let Some((_, j)) = best else { continue };
                visible.push(m);
                let q = m.path.pts[j];
                let their =
                    m.path.pts[(j + 2).min(m.path.pts.len() - 1)] - m.path.pts[j.saturating_sub(2)];
                let flat = (q.x - p.x).hypot(q.z - p.z);
                let turn = (ahead.x * their.x + ahead.z * their.z)
                    / (ahead.x.hypot(ahead.z) * their.x.hypot(their.z)).max(1e-9);
                let way = match cross.get(&m.id()) {
                    Some((s, dy)) if (s - i as f64).abs() < 80.0 => {
                        if dy.abs() < 2.5 {
                            0
                        } else {
                            1
                        }
                    }
                    _ if flat < 35.0 && (q.y - p.y).abs() < 12.0 && turn.abs() > 0.82 => 2,
                    _ if l.kind[i] == 0 => 3,
                    _ => 4,
                };
                ways[way] = true;
            }
            v.near_track += near_track;
            // Lines, not links: links in view that join one another are one line.
            let mut group: Vec<usize> = (0..visible.len()).collect();
            for a in 0..visible.len() {
                for b in 0..a {
                    let (x, y) = (&visible[a].path, &visible[b].path);
                    if x.from == y.from || x.from == y.to || x.to == y.from || x.to == y.to {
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
            v.lines[group.len().min(4)] += 1;
            if keep_strip {
                v.strip.push(group.len().min(4) as u8);
            }
            for w in 0..5 {
                if ways[w] {
                    v.way_eyes[w] += 1;
                    if !seen_before[w] {
                        v.way_times[w] += 1;
                    }
                }
            }
            seen_before = ways;
            i += every;
        }
    }
    v
}

/// The sited caverns as hubs: lines through each, junctions in each.
#[derive(Default)]
struct Hubs {
    sites: usize,
    /// Sites with 0, 1, 2, 3, 4 or more lines through.
    lines: [usize; 5],
    junctions: usize,
}

fn hubs(world: &World, half: f64, deep: (f64, f64)) -> Hubs {
    let (lo, hi) = (
        DVec3::new(-half, deep.0, -half),
        DVec3::new(half, deep.1, half),
    );
    let sites = world.net.hollows.sites_in(lo, hi);
    let per = rows(sites.len(), |i| {
        let s = &sites[i];
        let grow = DVec3::splat(2.0 * world.net.params.link + 40.0);
        let links = world.links_from(s.lo - grow, s.hi + grow);
        let mut through: Vec<&Arc<Link>> = Vec::new();
        let mut junctions = 0;
        for l in &links {
            let inside = l
                .path
                .pts
                .iter()
                .zip(&l.kind)
                .filter(|(p, k)| {
                    **k == 1 + index(Kind::Sited) as u8
                        && p.cmpge(s.lo).all()
                        && p.cmple(s.hi).all()
                })
                .count();
            if inside >= 10 {
                through.push(l);
            }
            let p = l.path.pts[0];
            if l.kind[0] == 1 + index(Kind::Sited) as u8
                && p.cmpge(s.lo).all()
                && p.cmple(s.hi).all()
            {
                // A junction has one or two links out: count it once.
                if world.net.outs(l.path.from)[0] == l.path.to {
                    junctions += 1;
                }
            }
        }
        let mut group: Vec<usize> = (0..through.len()).collect();
        for a in 0..through.len() {
            for b in 0..a {
                let (x, y) = (&through[a].path, &through[b].path);
                if x.from == y.from || x.from == y.to || x.to == y.from || x.to == y.to {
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
        (group.len(), junctions)
    });
    let mut h = Hubs {
        sites: sites.len(),
        ..Hubs::default()
    };
    for (lines, junctions) in per {
        h.lines[lines.min(4)] += 1;
        h.junctions += junctions;
    }
    h
}

/// A picture of the hollows through a slab, a sample every 2 m and a pixel a metre:
/// `at(u, v, d)` gives the world point `d` metres into the slab at pixel `(u, v)`.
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
}

const TRACK_AIR: [u8; 3] = [255, 255, 255];
const TRACK_ROCK: [u8; 3] = [255, 130, 40];
const TRACK_FAR: [u8; 3] = [120, 84, 60];
const SPLIT: [u8; 3] = [255, 235, 60];
const MERGE: [u8; 3] = [60, 235, 235];

/// The two maps of a layout: one level from above, and a cut along the fall.
fn maps(world: &World, out: &str, name: &str) -> (String, String) {
    let net = &world.net;
    let (long, wide, deep) = (1500.0, 1000.0, 620.0);
    let slab = 60.0;
    // The middle of the map, in the lattice's frame: on level 0.
    let mid_along = net.row_along(40);
    let level_y = |along: f64| -(net.row_fall() * 40.0) - (along - mid_along) * net.level_slope();
    let x0 = mid_along - long / 2.0;
    let z0 = -wide / 2.0;
    let corners = |y0: f64, y1: f64| {
        let mut lo = DVec3::splat(f64::INFINITY);
        let mut hi = DVec3::splat(f64::NEG_INFINITY);
        for (x, z) in [
            (x0, z0),
            (x0 + long, z0),
            (x0, z0 + wide),
            (x0 + long, z0 + wide),
        ] {
            for y in [y0, y1] {
                let p = net.world(DVec3::new(x, y, z));
                lo = lo.min(p);
                hi = hi.max(p);
            }
        }
        (lo, hi)
    };
    let top_y = level_y(x0) + deep * 0.22;
    let (lo, hi) = corners(top_y - deep, top_y);
    let region = net.hollows.region(lo, hi);
    let links = world.links_from(lo - DVec3::splat(300.0), hi + DVec3::splat(300.0));

    // From above: the slab that level 0 lies in.
    let (w, h) = (long as usize, wide as usize);
    let px = xray(&region, w, h, slab, |u, v, d| {
        net.world(DVec3::new(x0 + u, level_y(x0 + u) + slab / 2.0 - d, z0 + v))
    });
    let mut c = Canvas { px, w, h };
    for l in &links {
        for (p, k) in l.path.pts.iter().zip(&l.kind) {
            let q = net.local(*p);
            let off = q.y - level_y(q.x);
            if off.abs() > slab / 2.0 {
                continue;
            }
            c.dot(
                q.x - x0,
                q.z - z0,
                1,
                if *k > 0 { TRACK_AIR } else { TRACK_ROCK },
            );
        }
    }
    for l in &links {
        let q = net.local(l.path.pts[0]);
        if (q.y - level_y(q.x)).abs() > slab / 2.0 {
            continue;
        }
        let split = net.kind(l.path.from.row) != NodeKind::Merge;
        c.dot(q.x - x0, q.z - z0, 5, [0, 0, 0]);
        c.dot(q.x - x0, q.z - z0, 4, if split { SPLIT } else { MERGE });
    }
    write_png(format!("{out}/{name}_top.png").as_ref(), &c.px, w, h).unwrap();
    let top = format!(
        "One level from above, {long:.0} m by {wide:.0} m, through the {slab:.0} m of rock the level lies in (the level falls to the right, {:.0} m over the picture).",
        long * net.level_slope()
    );

    // From the side: a cut along the fall, through a slab 40 m thick.
    let thick = 40.0;
    let (w, h) = (long as usize, deep as usize);
    let px = xray(&region, w, h, thick, |u, v, d| {
        net.world(DVec3::new(x0 + u, top_y - v, -thick / 2.0 + d))
    });
    let mut c = Canvas { px, w, h };
    for pass in 0..2 {
        for l in &links {
            for (p, k) in l.path.pts.iter().zip(&l.kind) {
                let q = net.local(*p);
                let inside = q.z.abs() <= thick / 2.0;
                if pass == 0 && !inside && q.z.abs() < 180.0 {
                    c.dot(q.x - x0, top_y - q.y, 0, TRACK_FAR);
                } else if pass == 1 && inside {
                    c.dot(
                        q.x - x0,
                        top_y - q.y,
                        1,
                        if *k > 0 { TRACK_AIR } else { TRACK_ROCK },
                    );
                }
            }
        }
    }
    for l in &links {
        let q = net.local(l.path.pts[0]);
        if q.z.abs() > thick / 2.0 {
            continue;
        }
        let split = net.kind(l.path.from.row) != NodeKind::Merge;
        c.dot(q.x - x0, top_y - q.y, 5, [0, 0, 0]);
        c.dot(q.x - x0, top_y - q.y, 4, if split { SPLIT } else { MERGE });
    }
    write_png(format!("{out}/{name}_side.png").as_ref(), &c.px, w, h).unwrap();
    let side = format!(
        "A cut along the fall, {long:.0} m by {deep:.0} m, through a slab {thick:.0} m thick. Bright track is in the slab; the faint brown lines are track up to 180 m in front of or behind it."
    );
    (top, side)
}

/// Rides unrolled, 4 m a pixel: hollow or rock along each, its junctions, lines in view.
fn strips(
    world: &World,
    out: &str,
    name: &str,
    rides: &[(Vec<Arc<Link>>, Vec<u8>)],
    bore: f64,
    every: usize,
) {
    let w = 1500usize;
    let per = 34usize;
    let h = per * rides.len() + 6;
    let mut c = Canvas {
        px: vec![[22, 21, 26]; w * h],
        w,
        h,
    };
    for (n, (r, strip)) in rides.iter().enumerate() {
        let y0 = n * per + 8;
        // The kinds along the ride, a metre a sample.
        let mut kinds: Vec<u8> = Vec::new();
        let mut marks: Vec<(usize, bool)> = Vec::new();
        for l in r {
            marks.push((
                kinds.len(),
                world.net.kind(l.path.from.row) != NodeKind::Merge,
            ));
            kinds.extend(&l.kind[..l.kind.len() - 1]);
        }
        // A short hop of rock between two hollows: a natural bore, if the user says so.
        let mut short = vec![false; kinds.len()];
        let mut i = 0;
        while i < kinds.len() {
            if kinds[i] == 0 {
                let j = (i..kinds.len())
                    .find(|j| kinds[*j] > 0)
                    .unwrap_or(kinds.len());
                if i > 0 && j < kinds.len() && ((j - i) as f64) < bore {
                    short[i..j].iter_mut().for_each(|s| *s = true);
                }
                i = j;
            } else {
                i += 1;
            }
        }
        for x in 0..w {
            let (a, b) = (x * 4, (x * 4 + 4).min(kinds.len()));
            if a >= b {
                break;
            }
            let air = kinds[a..b].iter().copied().filter(|k| *k > 0).max();
            let col = match air {
                Some(k) => colour(Kind::ALL[k as usize - 1]),
                None if short[a] => [150, 112, 70],
                None => [66, 62, 70],
            };
            for y in 0..12 {
                c.px[(y0 + 6 + y) * w + x] = col;
            }
            if let Some(v) = strip.get(a / every) {
                let col = match v {
                    0 => [30, 29, 34],
                    1 => [90, 140, 90],
                    2 => [150, 210, 110],
                    3 => [240, 220, 90],
                    _ => [250, 90, 70],
                };
                for y in 0..6 {
                    c.px[(y0 + 20 + y) * w + x] = col;
                }
            }
        }
        for (at, split) in marks {
            let x = at / 4;
            if x < w {
                for y in 0..5 {
                    c.px[(y0 + y) * w + x] = if split { SPLIT } else { MERGE };
                    if x + 1 < w {
                        c.px[(y0 + y) * w + x + 1] = if split { SPLIT } else { MERGE };
                    }
                }
            }
        }
    }
    write_png(format!("{out}/{name}_rides.png").as_ref(), &c.px, w, h).unwrap();
}

struct Layout {
    name: &'static str,
    title: &'static str,
    what: String,
    params: NetParams,
    hollows: HollowParams,
    /// The rock's own numbers, from `hollows --set <rock>` on seed 1 (the amount even).
    rock: &'static str,
}

struct Measured {
    tally: Tally,
    views: Views,
    hubs: Hubs,
    checked: usize,
}

fn main() {
    let mut seed = 1u64;
    let mut seeds = 4u64;
    let mut n_rides = 24usize;
    let mut km = 6.0;
    let mut view_rides = 2usize;
    let mut view_km = 3.0;
    let mut out = String::from("screenshots/w2/graph");
    let mut only: Option<String> = None;
    let mut bore = 60.0;
    // Only the rides' numbers: no pictures, no lines in view, no hubs (for tuning).
    let mut numbers = false;
    // For trying a setting: `--tune node=60,link=100,amount=0.7` changes layout C
    // (node, link, tries, side, gap, drop, gentlest, steepest, amount, spread, share, fill).
    let mut tune = String::new();
    let v: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < v.len() {
        let next = v.get(i + 1).cloned().unwrap_or_default();
        match v[i].as_str() {
            "--seed" => seed = next.parse().expect("--seed <n>"),
            "--seeds" => seeds = next.parse().expect("--seeds <n>"),
            "--rides" => n_rides = next.parse().expect("--rides <n>"),
            "--km" => km = next.parse().expect("--km <n>"),
            "--view-rides" => view_rides = next.parse().expect("--view-rides <n>"),
            "--view-km" => view_km = next.parse().expect("--view-km <n>"),
            "--bore" => bore = next.parse().expect("--bore <m>"),
            "--out" => out = next,
            "--only" => only = Some(next),
            "--tune" => tune = next,
            "--numbers" => {
                numbers = true;
                i += 1;
                continue;
            }
            "--quick" => {
                seeds = 1;
                n_rides = 6;
                km = 3.0;
                view_rides = 1;
                view_km = 1.5;
                i += 1;
                continue;
            }
            other => panic!("unknown argument {other}"),
        }
        i += 2;
    }
    std::fs::create_dir_all(&out).unwrap();
    let base = NetParams::default();
    let some = HollowParams::some();
    let follow = NetParams {
        follow: true,
        ..NetParams::seeking(40.0, 60.0, 24)
    };
    let mut follow = follow;
    let mut tuned = some;
    // The ribbons lean this share of the levels' own fall (a trial).
    let mut lean = 0.0;
    for kv in tune.split(',').filter(|s| !s.is_empty()) {
        let (k, v) = kv.split_once('=').expect("--tune key=value,...");
        let v: f64 = v.parse().expect("--tune key=number");
        match k {
            "node" => follow.node_reach = v,
            "link" => follow.link_reach = v,
            "tries" => follow.tries = v as u32,
            "side" => follow.side = v,
            "gap" => follow.level_gap = v,
            "drop" => follow.drop_every = v as i64,
            "gentlest" => follow.gentlest = v,
            "steepest" => follow.steepest = v,
            "amount" => tuned.amount = v,
            "spread" => tuned.amount_spread = v,
            "share" => tuned.spread_share = v,
            "fill" => tuned.site_fill = v,
            "flat" => tuned.flatness = v,
            "lean" => lean = v,
            other => panic!("--tune: unknown key {other}"),
        }
    }
    let layouts = [
        Layout {
            name: "blind",
            title: "A: blind",
            what: "The lattice as it falls, not looking at the hollows: the baseline.".into(),
            params: NetParams::blind(),
            hollows: some,
            rock: "some",
        },
        Layout {
            name: "seek",
            title: "B: seeking",
            what: "A junction moves up to 30 m to sit in a hollow; a link bends once, up to 40 m aside, through the most air it finds, at a steady fall.".into(),
            params: NetParams::seeking(30.0, 40.0, 16),
            hollows: some,
            rock: "some",
        },
        Layout {
            name: "follow",
            title: "C: following",
            what: "Longer stays. A junction moves up to 40 m; a link picks its way step by step through the most air within 60 m of the straight line, and its fall changes along the way (3 to 12 degrees) to stay inside a tilted hollow: along a chasm's wall, down a cavern's floor.".into(),
            params: follow,
            hollows: tuned,
            rock: "some",
        },
        Layout {
            name: "follow_many",
            title: "D: following, more hollows",
            what: "As C, the rock with the dial at 'many' (by region, as approved for 'some'): more systems of hollows.".into(),
            params: follow,
            hollows: HollowParams::many(),
            rock: "many",
        },
        Layout {
            name: "follow_wide",
            title: "E: following, wider hollows",
            what: "As C, the rock at 'some' with its ribbons spread wide along most of their length (8 parts in 10, where the approved rock has 4.5): fewer caves, more and longer caverns and chasms. A change to the rock you approved.".into(),
            params: follow,
            hollows: HollowParams::some().wide(),
            rock: "some-wide",
        },
        Layout {
            name: "follow_many_wide",
            title: "F: following, more and wider",
            what: "As C, the rock at 'many' and spread wide: D and E together.".into(),
            params: follow,
            hollows: HollowParams::many().wide(),
            rock: "many-wide",
        },
        Layout {
            name: "close",
            title: "G: as C, the lines closer",
            what: "As C, with the lines of a level 90 m apart and the levels 45 m apart: more lines side by side, shorter spirals between levels.".into(),
            params: NetParams {
                side: 90.0,
                level_gap: 45.0,
                ..follow
            },
            hollows: some,
            rock: "some",
        },
        Layout {
            name: "far",
            title: "H: as C, the lines further apart",
            what: "As C, with the lines of a level 180 m apart and the levels 110 m apart: fewer lines side by side, longer spirals between levels.".into(),
            params: NetParams {
                side: 180.0,
                level_gap: 110.0,
                ..follow
            },
            hollows: some,
            rock: "some",
        },
    ];
    let mut layouts = layouts;
    if lean != 0.0 {
        for l in &mut layouts {
            if l.name == "follow" {
                let net = Network::new(seed, l.params, Hollows::new(seed, l.hollows));
                let fall = net.along * net.level_slope() * lean;
                l.hollows.lean = (fall.x, fall.z);
            }
        }
    }
    let every = 10usize;
    let mut done: Vec<(&Layout, Measured, String, String)> = Vec::new();
    for lay in &layouts {
        if only.as_ref().is_some_and(|o| o != lay.name) {
            continue;
        }
        let t = Instant::now();
        // The pictures: this seed.
        let world = World::new(Network::new(
            seed,
            lay.params,
            Hollows::new(seed, lay.hollows),
        ));
        let (mut top, mut side) = (String::new(), String::new());
        if !numbers {
            (top, side) = maps(&world, &out, lay.name);
            let mut rng = Rng::new(seed, 5, 5);
            let st = starts(&world, 5, &mut rng);
            let shown: Vec<(Vec<Arc<Link>>, Vec<u8>)> = rows(st.len(), |i| {
                let mut rng = Rng::new(seed, i as u64, 6);
                let r = ride(&world, st[i], 6000.0, &mut rng);
                let v = views(&world, &r, every, true);
                (r, v.strip)
            });
            strips(&world, &out, lay.name, &shown, bore, every);
        }
        eprintln!(
            "{}: pictures in {:.0} s",
            lay.name,
            t.elapsed().as_secs_f64()
        );

        // The numbers: every seed.
        let t = Instant::now();
        let mut m = Measured {
            tally: Tally::default(),
            views: Views::default(),
            hubs: Hubs::default(),
            checked: 0,
        };
        for s in seed..seed + seeds {
            let world = World::new(Network::new(s, lay.params, Hollows::new(s, lay.hollows)));
            let mut rng = Rng::new(s, 7, 7);
            let st = starts(&world, n_rides, &mut rng);
            let per = rows(st.len(), |i| {
                let mut rng = Rng::new(s, i as u64, 8);
                let r = ride(&world, st[i], km * 1000.0, &mut rng);
                let mut t = Tally::default();
                t.add(&world, &r);
                let v = (i < view_rides && !numbers).then(|| {
                    let mut len = 0.0;
                    let n = r
                        .iter()
                        .take_while(|l| {
                            len += l.path.len;
                            len < view_km * 1000.0
                        })
                        .count();
                    views(&world, &r[..n.max(1)], every, false)
                });
                (t, v)
            });
            for (t, v) in per {
                m.tally.merge(t);
                if let Some(v) = v {
                    m.views.merge(v);
                }
            }
            let h = if numbers {
                Hubs::default()
            } else {
                hubs(&world, 1600.0, (-1200.0, -100.0))
            };
            m.hubs.sites += h.sites;
            m.hubs.junctions += h.junctions;
            for i in 0..5 {
                m.hubs.lines[i] += h.lines[i];
            }
            // Nothing dead-ends and nothing starts from nowhere: checked, not assumed.
            for id in world.net.nodes_in(
                DVec3::new(-600.0, -900.0, -600.0),
                DVec3::new(600.0, -300.0, 600.0),
            ) {
                let (ins, outs) = (world.net.ins(id), world.net.outs(id));
                assert!(!ins.is_empty() && !outs.is_empty() && ins.len() + outs.len() == 3);
                assert!(outs.iter().all(|o| world.net.ins(*o).contains(&id)));
                m.checked += 1;
            }
        }
        m.tally.sort();
        eprintln!(
            "{}: numbers in {:.0} s",
            lay.name,
            t.elapsed().as_secs_f64()
        );
        done.push((lay, m, top, side));
    }

    // The table: one row a number, one column a layout.
    let mut table: Vec<(String, Vec<String>)> = Vec::new();
    let mut row = |name: &str, f: &dyn Fn(&Layout, &Measured) -> String| {
        table.push((
            name.to_string(),
            done.iter().map(|(l, m, _, _)| f(l, m)).collect(),
        ));
    };
    let share = |a: f64, b: f64| format!("{:.1} %", 100.0 * a / b.max(1e-9));
    let shares = |v: &[usize]| {
        let n: usize = v.iter().sum();
        v.iter()
            .map(|x| format!("{:.0}", 100.0 * *x as f64 / n.max(1) as f64))
            .collect::<Vec<_>>()
            .join(" / ")
    };
    row(
        "**Of a ride, in a hollow** (the target: a little under half)",
        &|_, m| {
            format!(
                "**{}**",
                share(m.tally.in_kind.iter().sum(), m.tally.metres)
            )
        },
    );
    row(
        "of it cave / cavern / chasm / sited cavern, % of the ride",
        &|_, m| {
            m.tally
                .in_kind
                .iter()
                .map(|k| format!("{:.1}", 100.0 * k / m.tally.metres))
                .collect::<Vec<_>>()
                .join(" / ")
        },
    );
    row(
        "the same in the most solid third of the regions / the middle / the most hollow third, %",
        &|_, m| {
            m.tally
                .by_region
                .iter()
                .map(|(len, air)| format!("{:.0}", 100.0 * air / len.max(1e-9)))
                .collect::<Vec<_>>()
                .join(" / ")
        },
    );
    row("The rock: air, share of the world", &|l, _| {
        match l.rock {
            "some" => "2.5 %",
            "many" => "3.7 %",
            "some-wide" => "5.2 %",
            _ => "7.3 %",
        }
        .to_string()
    });
    row("The rock: triangles if the hollows within 60 m are built, average / most (the budget: 500,000)", &|l, _| {
        match l.rock {
            "some" => "19,000 / 66,000",
            "many" => "40,000 / 120,000",
            "some-wide" => "97,000 / 354,000",
            _ => "191,000 / 462,000",
        }
        .to_string()
    });
    row(
        "The rock: triangles if every hollow within 210 m is built, average, millions",
        &|l, _| {
            match l.rock {
                "some" => "1.8",
                "many" => "3.3",
                "some-wide" => "4.8",
                _ => "7.8",
            }
            .to_string()
        },
    );
    row("Hollows entered, a km of ride", &|_, m| {
        format!(
            "{:.1}",
            m.tally.stays.len() as f64 / (m.tally.metres / 1000.0)
        )
    });
    row(
        "A stay in a hollow: median, 1 in 4 over, 1 in 10 over, longest, m",
        &|_, m| {
            let s = &m.tally.stays;
            format!(
                "{:.0}, {:.0}, {:.0}, {:.0}",
                pct(s, 0.5),
                pct(s, 0.75),
                pct(s, 0.9),
                pct(s, 1.0)
            )
        },
    );
    for (i, k) in Kind::ALL.iter().enumerate() {
        row(
            &format!("in a {}: times a km, median stay m", k.name()),
            &|_, m| {
                let s = &m.tally.stays_kind[i];
                format!(
                    "{:.2}, {:.0}",
                    s.len() as f64 / (m.tally.metres / 1000.0),
                    pct(s, 0.5)
                )
            },
        );
    }
    row(
        "Rock between two hollows: median, 1 in 4 over, 1 in 10 over, m",
        &|_, m| {
            let s = &m.tally.rocks;
            format!(
                "{:.0}, {:.0}, {:.0}",
                pct(s, 0.5),
                pct(s, 0.75),
                pct(s, 0.9)
            )
        },
    );
    row(
        "Stretches of rock under 40 / 60 / 90 m (a natural bore, if that is the length), % of them",
        &|_, m| {
            let s = &m.tally.rocks;
            [40.0, 60.0, 90.0]
                .iter()
                .map(|x| {
                    format!(
                        "{:.0}",
                        100.0 * s.iter().filter(|r| **r < *x).count() as f64
                            / s.len().max(1) as f64
                    )
                })
                .collect::<Vec<_>>()
                .join(" / ")
        },
    );
    row("the same as a share of the ride, %", &|_, m| {
        let s = &m.tally.rocks;
        [40.0, 60.0, 90.0]
            .iter()
            .map(|x| {
                format!(
                    "{:.1}",
                    100.0 * s.iter().filter(|r| **r < *x).sum::<f64>() / m.tally.metres
                )
            })
            .collect::<Vec<_>>()
            .join(" / ")
    });
    row("Junctions standing in a hollow", &|_, m| {
        share(m.tally.junctions_in_air as f64, m.tally.junctions as f64)
    });
    row(
        "Splits, merges a km of ride (today: 3.7 splits, no merges)",
        &|_, m| {
            let km = m.tally.metres / 1000.0;
            format!(
                "{:.1}, {:.1}",
                m.tally.splits as f64 / km,
                m.tally.merges as f64 / km
            )
        },
    );
    row(
        "A link: median length, shortest 1 in 20, longest 1 in 20, longest, m",
        &|_, m| {
            let s = &m.tally.lengths;
            format!(
                "{:.0}, {:.0}, {:.0}, {:.0}",
                pct(s, 0.5),
                pct(s, 0.05),
                pct(s, 0.95),
                pct(s, 1.0)
            )
        },
    );
    row(
        "A link's fall: median, gentlest 1 in 20, steepest 1 in 20, degrees",
        &|_, m| {
            let s = &m.tally.grades;
            format!(
                "{:.1}, {:.1}, {:.1}",
                pct(s, 0.5),
                pct(s, 0.05),
                pct(s, 0.95)
            )
        },
    );
    row(
        "Links gentler than 3 degrees (a cart may stall)",
        &|_, m| {
            let s = &m.tally.grades;
            share(
                s.iter().filter(|g| **g < 3.0).count() as f64,
                s.len() as f64,
            )
        },
    );
    row(
        "Changes of level, a km of ride; spirals, a km; turns in a spiral",
        &|_, m| {
            let km = m.tally.metres / 1000.0;
            format!(
                "{:.2}; {:.2}; {:.1}",
                m.tally.drops as f64 / km,
                m.tally.spirals as f64 / km,
                m.tally.turns / m.tally.spirals.max(1) as f64
            )
        },
    );
    row("Rides that dead-end; junctions no line reaches", &|_, m| {
        format!(
            "none; none (by construction, {} junctions checked)",
            m.checked
        )
    });
    row("**Other lines in view**: none / 1 / 2 / 3 / 4 or more, % of the ride (the target: none to three)", &|_, m| {
        format!("**{}**", shares(&m.views.lines))
    });
    for (w, name) in WAYS.iter().enumerate() {
        row(
            &format!("seen {name}: times a km, % of the ride"),
            &|_, m| {
                format!(
                    "{:.2}, {:.1}",
                    m.views.way_times[w] as f64 / (m.views.metres / 1000.0),
                    100.0 * m.views.way_eyes[w] as f64 / m.views.eyes.max(1) as f64
                )
            },
        );
    }
    row(
        "Level crossings, a km of ride; lines crossing over or under within 25 m, a km",
        &|_, m| {
            let km = m.views.metres / 1000.0;
            format!(
                "{:.2}; {:.2}",
                m.views.level as f64 / km,
                m.views.over_under as f64 / km
            )
        },
    );
    row("Other track within 210 m of the cart, km", &|_, m| {
        format!(
            "{:.1}",
            m.views.near_track / m.views.eyes.max(1) as f64 / 1000.0
        )
    });
    row(
        "Sited caverns with no line / 1 / 2 / 3 / 4 or more lines through, % of them",
        &|_, m| format!("{} (of {})", shares(&m.hubs.lines), m.hubs.sites),
    );
    row("Junctions inside a sited cavern, on average", &|_, m| {
        format!(
            "{:.1}",
            m.hubs.junctions as f64 / m.hubs.sites.max(1) as f64
        )
    });

    let mut md = format!(
        "| | {} |\n|---|",
        done.iter()
            .map(|d| d.0.title)
            .collect::<Vec<_>>()
            .join(" | ")
    );
    md += &"---|".repeat(done.len());
    md.push('\n');
    let strip = |s: &str| s.replace("**", "");
    let mut html_table = format!(
        "<table><tr><th></th>{}</tr>\n",
        done.iter()
            .map(|d| format!("<th>{}</th>", d.0.title))
            .collect::<String>()
    );
    for (name, cells) in &table {
        md += &format!("| {} | {} |\n", name, cells.join(" | "));
        let bold = name.starts_with("**");
        html_table += &format!(
            "<tr{}><td>{}</td>{}</tr>\n",
            if bold { " class=key" } else { "" },
            strip(name),
            cells
                .iter()
                .map(|c| format!("<td>{}</td>", strip(c)))
                .collect::<String>()
        );
    }
    html_table += "</table>\n";
    println!("{md}");

    let key = |c: [u8; 3], s: &str| {
        format!(
            "<span class=k style='background:rgb({},{},{})'></span>{s}",
            c[0], c[1], c[2]
        )
    };
    let mut html = String::from(
        "<!doctype html><meta charset=utf-8><title>W2: the network, rough layout</title>\
         <style>body{background:#16151a;color:#ddd;font:15px/1.5 Tahoma,sans-serif;margin:24px;max-width:1560px}\
         img{max-width:100%;border:1px solid #444}h2{margin-top:48px;border-top:1px solid #555;padding-top:16px}\
         table{border-collapse:collapse;margin:12px 0}td,th{border:1px solid #555;padding:4px 10px;text-align:right}\
         th:first-child,td:first-child{text-align:left;max-width:520px}tr.key td{background:#2a2833;font-weight:bold}\
         figure{margin:12px 0}.k{display:inline-block;width:12px;height:12px;margin:0 4px 0 12px}\
         dt{font-weight:bold;margin-top:6px}dd{margin-left:20px}</style>\n",
    );
    let p = &base;
    html += &format!(
        "<h1>W2, second look, page 1: the network of track, a rough layout (seed {seed})</h1>\
         <p><b>What this is.</b> Where the junctions stand and which junction each line runs on to, from the seed and the place alone, drawn over the hollows you approved. The links are plain curves at a steady fall: no real track pieces, no supports, no speeds yet (that is page 2). It is a sketch to pick a layout from: how hard the track seeks the hollows (A to C), what more air would buy and cost (D to F), and how many lines run side by side (G, H).</p>\
         <dl><dt>Junction</dt><dd>A point where lines split or merge. {} a split (one line in, two out), {} a merge (two in, one out).</dd>\
         <dt>Link</dt><dd>The track from one junction to the next, about {:.0} m. {} where it is out in a hollow, {} where it is in rock.</dd>\
         <dt>Level</dt><dd>The junctions stand in rows on sloping sheets, the levels, which fall {:.1} degrees along one heading drawn from the seed (the whole network of a seed runs down the same way; the pictures are turned so that way is to the right). Lines of a level are {:.0} m apart side by side and the levels {:.0} m apart up and down (layouts G and H change both).</dd>\
         <dt>Side split, drop split</dt><dd>At two splits in three the two ways go left and right to the neighbouring lines of the level; at the third, one way stays on the level and the other goes down to the level below. That way down has more fall than a link's length allows, so it gets a spiral: the loops on the maps.</dd>\
         <dt>Seeking</dt><dd>A junction is moved to the best spot of hollow within a reach (a sited big cavern first), and each link bends aside through the most air it can find within a reach.</dd></dl>\
         <p>Hollows: {}{}{}{}. The white bar is 100 m, the faint lines are 100 m apart.</p>\
         <p><b>How it is built, and what follows from it.</b> Every junction is a split or a merge and the two alternate along a ride, so there is a split about every {:.0} m and as many merges; no line dead-ends, none starts from nothing, the number of lines is the same at every depth. Three-way switches are not in this sketch. The numbers below are over {seeds} seeds, {} rides of {km:.0} km a seed taking a way at random at every split; lines in view on {} of those rides for {view_km:.1} km each, looked for every {every} m.</p>\n",
        key(SPLIT, ""),
        key(MERGE, ""),
        p.link,
        key(TRACK_AIR, "white"),
        key(TRACK_ROCK, "orange"),
        p.grade,
        p.side,
        p.level_gap,
        key(colour(Kind::Cave), "cave"),
        key(colour(Kind::Cavern), "cavern"),
        key(colour(Kind::Chasm), "chasm"),
        key(colour(Kind::Sited), "sited big cavern"),
        2.0 * p.link,
        n_rides,
        view_rides.min(n_rides),
    );
    html += "<h2>The numbers, side by side</h2>\n";
    for (l, _, _, _) in &done {
        html += &format!("<p><b>{}.</b> {}</p>\n", l.title, l.what);
    }
    html += &html_table;
    html += "<p><b>How the numbers are counted.</b> In a hollow: the track's own point is in air, as for the blind straight lines of the grill (2.8 % of their length). A line is in view when some point of it is within 210 m of the cart and the straight line between is clear of rock, the first and last 3 m not counted (a drift's wall open onto a hollow is a window); links that join one another count as one line, and the two ways of a split the ride is at are not counted. The five ways are named in the table's order when more than one fits: a line that crosses the ride's own within 80 m at the same height, or over or under it; a line within 35 m running the same way; any other line seen from a drift (a window); any other line seen from inside a hollow (across it).</p>\n";
    for (l, _, top, side) in &done {
        html += &format!(
            "<h2>{}</h2><p>{}</p>\
             <figure><img src='{}_top.png'><figcaption>{top}</figcaption></figure>\
             <figure><img src='{}_side.png'><figcaption>{side}</figcaption></figure>\
             <figure><img src='{}_rides.png'><figcaption>Five rides of 6 km, start at the left, 4 m a pixel. Ticks: {} split {} merge. The thick band: the hollow the track is in (the hollows' colours), {} rock, {} a stretch of rock shorter than {bore:.0} m between two hollows (a natural bore, if that is the length). The thin band: other lines in view, {} none {} one {} two {} three {} four or more.</figcaption></figure>\n",
            l.title,
            l.what,
            l.name,
            l.name,
            l.name,
            key(SPLIT, ""),
            key(MERGE, ""),
            key([66, 62, 70], ""),
            key([150, 112, 70], ""),
            key([30, 29, 34], ""),
            key([90, 140, 90], ""),
            key([150, 210, 110], ""),
            key([240, 220, 90], ""),
            key([250, 90, 70], ""),
        );
    }
    if only.is_none() && !numbers {
        std::fs::write(format!("{out}/index.html"), html).unwrap();
        eprintln!("wrote {out}/index.html");
    }
}
