//! The world in three layers, on paper (round W2, the rethink of 2026-12-21): the hollows, the
//! tracks through them, and the caves grown round the tracks (`minecart_gen::grown`). No
//! window, nothing of the game changes.
//!
//! cargo run --release -p minecart_gen --example grown -- [--seed 1] [--seeds 1] [--rides 12]
//!     [--km 3] [--out screenshots/w2/grown] [--numbers] [--only <name>] [--tune key=value,...]
//!     [--view-rides 2] [--cost 6] [--views 6] [--top 350]
//!
//! The rides begin within 120 m under `--top` (metres down). Unless it is given that is 350 m
//! down, so the first kilometres of a ride from the surface are in no count: ask for
//! `--top 20` to have them (review-w2, 2026-12-23).
//!
//! Rides the network with real pieces and says, for each setting of the third layer: what a
//! ride is in (a mined drift, a natural bore, a grown cave, a hollow), what holds the track
//! (by the supports' reaches), how much other track is in sight, and what the rock costs.
//! Writes `index.html` with maps and views from the cart (unless `--numbers`), and prints the
//! table as Markdown.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use glam::DVec3;
use minecart_gen::camera::{
    chunks_within, mesh_chunks, par_rows as rows, snapshot_field, triangles_in_sight, Paint,
};
use minecart_gen::density::{DensityField, DensityParams};
use minecart_gen::grown::{
    Air, GrowParams, Grown, Hold, Made, Strand, Well, LANDING_MOST, LANDING_REACH,
};
use minecart_gen::hollows::{HollowParams, Hollows, Kind, Lobe, Region, Site};
use minecart_gen::mesh::{mesh_chunk_styled, BlockClass, ChunkCoord, Field, MeshStyle};
use minecart_gen::replay::{paint_beam, write_png};
use minecart_gen::rng::Rng;
use minecart_gen::roam::{grade_at, Cell, NodeKind, Roam, RoamParams, Web, STEP};

const ROCK: [u8; 3] = [34, 32, 36];
const GROWN: [u8; 3] = [70, 200, 175];
const CUT: [u8; 3] = [200, 120, 50];
/// The mesher's cell, metres (the hollows tool's).
const CELL: f64 = 0.8;
/// How far the game draws.
const VIEW: f64 = 210.0;

fn colour(k: Kind) -> [u8; 3] {
    match k {
        Kind::Cave => [170, 140, 60],
        Kind::Cavern => [90, 140, 220],
        Kind::Chasm => [200, 90, 200],
        Kind::Sited => [240, 240, 250],
    }
}

fn made_colour(m: Made) -> [u8; 3] {
    match m {
        Made::Drift => [96, 70, 52],
        Made::Bore => [226, 150, 60],
        Made::Cave => GROWN,
        Made::Hollow(k) => colour(k),
    }
}

fn made_index(m: Made) -> usize {
    match m {
        Made::Drift => 0,
        Made::Bore => 1,
        Made::Cave => 2,
        Made::Hollow(k) => 3 + Kind::ALL.iter().position(|x| *x == k).unwrap(),
    }
}

fn hold_index(h: Hold) -> usize {
    match h {
        Hold::Cut => 0,
        Hold::Ground => 1,
        Hold::Trestle => 2,
        Hold::Wall => 3,
        Hold::Bridge => 4,
        Hold::Pier => 5,
    }
}

fn blend(a: [u8; 3], b: [u8; 3], t: f64) -> [u8; 3] {
    let m = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t).round() as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2])]
}

fn pct(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[((sorted.len() - 1) as f64 * q).round() as usize]
}

/// A setting of the third layer, on some rock.
#[derive(Clone)]
struct Variant {
    name: &'static str,
    title: &'static str,
    what: &'static str,
    grow: GrowParams,
    rock: HollowParams,
}

/// A link's track as laid by the solver.
struct Laid {
    pts: Vec<DVec3>,
    /// The rail plane's up at each of them: the track's bank.
    ups: Vec<DVec3>,
    home: bool,
    /// How the solver shaped it: plain, bowed, roamed, looped; a long link's spiral,
    /// switchback, oval.
    how: usize,
    /// A long link: the least height between two passes of it, one over the other.
    own: Option<f64>,
    /// Its bends: radius, metres, and angle, radians.
    bends: Vec<(f64, f64)>,
}

/// What a link is in and what holds it, under one variant.
struct Look {
    made: Vec<Made>,
    /// With a trestle's reach of 16 m and of 20 m.
    holds: [Vec<Hold>; 2],
    chambers: usize,
    /// Other links that share no node with this one and run through it: within 3.5 m
    /// seen from above and 4.5 m in height.
    through: usize,
    /// Other links that pass over or under it with room: within 3 m seen from above, 4.5 to
    /// 30 m higher or lower.
    over: usize,
    /// How far each point is from the nearest track of a link that shares no node with
    /// this one (60 where none is nearer).
    other: Vec<f32>,
    /// The track's own cave at each point: half its width and half its height (0 in a
    /// drift).
    shape: Vec<(f32, f32)>,
    /// Links that do share a node with this one and come within 5 m of it further than
    /// 40 m from that node.
    sister: usize,
}

/// What holds a link's track, by the supports themselves ([`Grown::held`], `--held`).
#[derive(Default)]
struct Timbered {
    /// Metres of the link on: rock under the rails in a drift, rock under the rails in the
    /// open, a cut ledge, a half shelf, timber from the wall, a trestle, a bridge, a rock
    /// pier, nothing.
    on: [f64; 9],
    /// Each support and bridge that begins on this link: its length and its timber, m, and
    /// 5 for a trestle, 6 for a bridge, 0 for any other.
    each: Vec<(f64, f64, u8)>,
    /// Each stretch of it nothing holds, m: with those under a bridge that has a loose end
    /// (`Grown::loose`), which are in `loose` too.
    bare: Vec<f64>,
    loose: Vec<f64>,
}

/// What has been worked out for a link under a setting, kept.
type Kept<T> = Mutex<HashMap<(usize, (Cell, Cell)), Arc<T>>>;

const BUCKET: f64 = 300.0;

struct World {
    roam: Roam,
    web: Web,
    lo: DVec3,
    hi: DVec3,
    buckets: HashMap<[i32; 3], Vec<Cell>>,
    laid: Mutex<HashMap<(Cell, Cell), Arc<Laid>>>,
    strands: Kept<Strand>,
    looks: Kept<Look>,
    timbered: Kept<Timbered>,
    /// Whether each junction asked about needs a landing ([`World::lands`]).
    lands: Mutex<HashMap<(usize, Cell), bool>>,
}

fn bucket_of(p: DVec3) -> [i32; 3] {
    [
        (p.x / BUCKET).floor() as i32,
        (p.y / BUCKET).floor() as i32,
        (p.z / BUCKET).floor() as i32,
    ]
}

fn bounds(pts: &[DVec3]) -> (DVec3, DVec3) {
    let (mut lo, mut hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
    for p in pts {
        lo = lo.min(*p);
        hi = hi.max(*p);
    }
    (lo, hi)
}

/// How far `p` is from the box.
fn off_box(p: DVec3, lo: DVec3, hi: DVec3) -> f64 {
    (lo - p).max(p - hi).max(DVec3::ZERO).length()
}

impl World {
    fn new(roam: Roam, lo: DVec3, hi: DVec3) -> Self {
        let m = roam.margin();
        let grow = DVec3::new(m, 0.3 * m, m);
        let web = roam.web(lo - grow, hi + grow);
        let mut buckets: HashMap<[i32; 3], Vec<Cell>> = HashMap::new();
        for n in web.nodes.values() {
            if web.outs.contains_key(&n.cell) {
                buckets.entry(bucket_of(n.p)).or_default().push(n.cell);
            }
        }
        for b in buckets.values_mut() {
            b.sort_unstable();
        }
        Self {
            roam,
            web,
            lo,
            hi,
            buckets,
            laid: Mutex::new(HashMap::new()),
            strands: Mutex::new(HashMap::new()),
            looks: Mutex::new(HashMap::new()),
            timbered: Mutex::new(HashMap::new()),
            lands: Mutex::new(HashMap::new()),
        }
    }

    fn inside(&self, p: DVec3) -> bool {
        p.cmpge(self.lo).all() && p.cmple(self.hi).all()
    }

    fn laid(&self, key: (Cell, Cell)) -> Arc<Laid> {
        if let Some(l) = self.laid.lock().unwrap().get(&key) {
            return l.clone();
        }
        let link = self.roam.link(&self.web, key.0, key.1);
        use minecart_gen::link::How;
        use minecart_gen::track::Piece;
        let l = Arc::new(Laid {
            pts: link.points(self.web.nodes[&key.1].p),
            ups: link.ups(),
            home: link.miss.is_none(),
            how: match link.how {
                How::Plain => 0,
                How::Swept => 1,
                How::Roamed => 2,
                How::Looped => 3,
                How::Spiral => 4,
                How::Switchback => 5,
                How::Oval => 6,
            },
            own: minecart_gen::lattice::Lattice::is_long(key.0, key.1)
                .then(|| minecart_gen::lattice::nearest_to_itself(&link.points(DVec3::ZERO))),
            bends: link
                .pieces
                .iter()
                .filter_map(|p| match p {
                    Piece::Bend { radius, angle, .. } => Some((*radius, angle.abs())),
                    _ => None,
                })
                .collect(),
        });
        self.laid.lock().unwrap().insert(key, l.clone());
        l
    }

    /// Every link that may come within `far` of the box.
    fn pairs_near(&self, lo: DVec3, hi: DVec3, far: f64) -> Vec<(Cell, Cell)> {
        let q = &self.roam.params;
        let reach = self.roam.reach() + far + 100.0;
        let grow = DVec3::new(reach, q.long.max(1.0) * q.fall.1 + far + 40.0, reach);
        let (a, b) = (bucket_of(lo - grow), bucket_of(hi + grow));
        let mut out = Vec::new();
        for x in a[0]..=b[0] {
            for y in a[1]..=b[1] {
                for z in a[2]..=b[2] {
                    let Some(cells) = self.buckets.get(&[x, y, z]) else {
                        continue;
                    };
                    for c in cells {
                        let from = self.web.nodes[c].p;
                        let d0 = off_box(from, lo, hi);
                        for to in &self.web.outs[c] {
                            let end = self.web.nodes[to].p;
                            let g = grade_at(-0.5 * (from.y + end.y));
                            // No longer than its fall at the band's gentlest end, or than
                            // a wander between its nodes; with room for its leads.
                            let long = ((from.y - end.y) / (g - q.band).to_radians().tan())
                                .max(1.4 * from.distance(end))
                                + 80.0;
                            if d0 + off_box(end, lo, hi) <= long + 2.0 * far {
                                out.push((*c, *to));
                            }
                        }
                    }
                }
            }
        }
        out.sort_unstable();
        out
    }

    fn strand(&self, vi: usize, q: &GrowParams, key: (Cell, Cell)) -> Arc<Strand> {
        if let Some(s) = self.strands.lock().unwrap().get(&(vi, key)) {
            return s.clone();
        }
        let l = self.laid(key);
        let (lo, hi) = bounds(&l.pts);
        let pad = DVec3::splat(q.near + 8.0);
        let region = self.roam.hollows.region(lo - pad, hi + pad);
        let s = Arc::new(
            Strand::new(self.roam.seed, q, &region, key, l.pts.clone()).banked(l.ups.clone()),
        );
        self.strands.lock().unwrap().insert((vi, key), s.clone());
        s
    }

    /// Whether the junction at `cell` stands on a landing: the junction's own answer,
    /// whatever box is being built ([`Grown::wants_landing`], asked of a field of its own
    /// lines grown without landings). Worked out once.
    fn lands(&self, vi: usize, q: &GrowParams, cell: Cell) -> bool {
        if q.landing <= 0.0 {
            return false;
        }
        if let Some(&known) = self.lands.lock().unwrap().get(&(vi, cell)) {
            return known;
        }
        let none = Vec::new();
        let keys: Vec<(Cell, Cell)> = (self.web.ins.get(&cell).unwrap_or(&none).iter())
            .map(|from| (*from, cell))
            .chain((self.web.outs.get(&cell).unwrap_or(&none).iter()).map(|to| (cell, *to)))
            .collect();
        let wants = keys.len() >= 3 && {
            // Its own lines, with their standing and without a landing.
            let lines: Vec<Strand> = keys
                .iter()
                .map(|key| (*self.strand(vi, q, *key)).clone().landed([false; 2]))
                .collect();
            let (mut lo, mut hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
            for s in &lines {
                let (a, b) = bounds(&s.pts);
                (lo, hi) = (lo.min(a), hi.max(b));
            }
            let grow = DVec3::splat(80.0);
            let region = self.roam.hollows.region(lo - grow, hi + grow);
            Grown::new(self.roam.seed, *q, region, lines).wants_landing(cell)
        };
        self.lands.lock().unwrap().insert((vi, cell), wants);
        wants
    }

    /// The field of the three layers in a box, and `pad` round it.
    fn grown(&self, vi: usize, q: &GrowParams, lo: DVec3, hi: DVec3, pad: f64) -> Grown {
        let pairs = self.pairs_near(lo, hi, q.far() + pad);
        // A link whose track in fact stays away is left out.
        let far = q.far() + pad;
        // A landing changes the field only where its own rock is, no further than this
        // from its junction: one further from where the field is asked is not asked about.
        let reach = pad + LANDING_REACH + LANDING_MOST + 8.0;
        let lands = |cell: Cell| {
            (self.web.nodes.get(&cell)).is_some_and(|n| off_box(n.p, lo, hi) <= reach)
                && self.lands(vi, q, cell)
        };
        let near: Vec<Arc<Strand>> = rows(pairs.len(), |i| self.strand(vi, q, pairs[i]))
            .into_iter()
            .filter(|s| {
                let (a, b) = bounds(&s.pts);
                (lo - b).max(a - hi).max_element() <= far
            })
            .collect();
        // Their junctions asked side by side (each asking grows a junction's lines alone),
        // so that what follows only looks the answers up.
        let mut cells: Vec<Cell> = near.iter().flat_map(|s| [s.key.0, s.key.1]).collect();
        cells.sort_unstable();
        cells.dedup();
        rows(cells.len(), |i| lands(cells[i]));
        let strands: Vec<Strand> = near
            .into_iter()
            .map(|s| (*s).clone())
            .map(|s| {
                let ends = [lands(s.key.0), lands(s.key.1)];
                s.landed(ends)
            })
            .collect();
        let grow = DVec3::splat(pad + 40.0);
        let region = self.roam.hollows.region(lo - grow, hi + grow);
        Grown::new(self.roam.seed, *q, region, strands)
    }

    fn look(&self, vi: usize, q: &GrowParams, key: (Cell, Cell)) -> Arc<Look> {
        if let Some(l) = self.looks.lock().unwrap().get(&(vi, key)) {
            return l.clone();
        }
        let l = self.laid(key);
        let (lo, hi) = bounds(&l.pts);
        let g = self.grown(vi, q, lo, hi, 30.0);
        let s = g.strand(key).expect("the link's own strand");
        let made = g.made(s);
        // The other tracks near: a hash of their points.
        let bin = |p: DVec3| {
            [
                (p.x / 20.0).floor() as i32,
                (p.y / 20.0).floor() as i32,
                (p.z / 20.0).floor() as i32,
            ]
        };
        let mut bins: HashMap<[i32; 3], Vec<(u32, DVec3)>> = HashMap::new();
        let mut sister = 0;
        for (si, o) in g.strands.iter().enumerate() {
            let shared = [key.0, key.1]
                .into_iter()
                .find(|c| o.key != key && (o.key.0 == *c || o.key.1 == *c));
            if let Some(c) = shared {
                let node = self.web.nodes[&c].p;
                let far = |p: &DVec3| (p.x - node.x).hypot(p.z - node.z) > 40.0;
                let near = s.pts.iter().filter(|p| far(p)).any(|p| {
                    o.pts.iter().any(|x| {
                        far(x) && (p.x - x.x).hypot(p.z - x.z) < 5.0 && (p.y - x.y).abs() < 4.5
                    })
                });
                sister += near as usize;
            }
            let joined = shared.is_some() || o.key == key;
            if !joined {
                for p in &o.pts {
                    bins.entry(bin(*p)).or_default().push((si as u32, *p));
                }
            }
        }
        let mut nearest: HashMap<u32, (bool, bool)> = HashMap::new();
        let other: Vec<f32> = s
            .pts
            .iter()
            .map(|p| {
                let c = bin(*p);
                let mut best: f64 = 60.0;
                for dx in -3..=3 {
                    for dy in -3..=3 {
                        for dz in -3..=3 {
                            if let Some(v) = bins.get(&[c[0] + dx, c[1] + dy, c[2] + dz]) {
                                for (si, o) in v {
                                    let d = p.distance(*o);
                                    best = best.min(d);
                                    let flat = (p.x - o.x).hypot(p.z - o.z);
                                    let dy = (p.y - o.y).abs();
                                    if flat < 3.5 && dy < 30.0 {
                                        let e = nearest.entry(*si).or_insert((false, false));
                                        e.0 |= dy < 4.5;
                                        e.1 |= flat < 3.0 && dy >= 4.5;
                                    }
                                }
                            }
                        }
                    }
                }
                best as f32
            })
            .collect();
        let look = Arc::new(Look {
            holds: [g.holds(s, &made, 16.0), g.holds(s, &made, 20.0)],
            made,
            chambers: g
                .chambers
                .iter()
                .filter(|c| !c.room && (c.between.0 == key || c.between.1 == key))
                .count(),
            through: nearest.values().filter(|e| e.0).count(),
            over: nearest.values().filter(|e| e.1 && !e.0).count(),
            other,
            shape: s
                .across
                .iter()
                .zip(&s.up)
                .map(|(a, u)| (*a as f32, *u as f32))
                .collect(),
            sister,
        });
        self.looks.lock().unwrap().insert((vi, key), look.clone());
        look
    }

    /// What holds a link's track, by the supports themselves. A support that crosses a
    /// node is counted with the link it begins on; the metres are the link's own.
    fn timbered(&self, vi: usize, q: &GrowParams, key: (Cell, Cell)) -> Arc<Timbered> {
        use minecart_gen::choose::{By, Family};
        if let Some(t) = self.timbered.lock().unwrap().get(&(vi, key)) {
            return t.clone();
        }
        let l = self.laid(key);
        let (lo, hi) = bounds(&l.pts);
        let g = self.grown(vi, q, lo, hi, 30.0);
        let s = g.strand(key).expect("the link's own strand");
        let made = g.made(s);
        let len = s.length();
        let mut t = Timbered::default();
        let held = g.held(key);
        let loose = g.loose(key, &held);
        for (h, loose) in held.into_iter().zip(loose) {
            let (a, b) = (h.s0.max(0.0), h.s1.min(len));
            // A bare ledge is rock: no support to build and no hand-over. A trestle is 5,
            // a bridge 6, as in `on`; anything else 0.
            if h.timber > 0.0 && (0.0..len).contains(&h.s0) {
                let what = match h.by {
                    By::Support(kind) => match Family::of(kind) {
                        Some(Family::Trestle) => 5,
                        Some(Family::Beams | Family::Strutted | Family::Braced) => 6,
                        _ => 0,
                    },
                    By::Span(_) => 6,
                    By::Ground | By::Nothing => 0,
                };
                t.each.push((h.s1 - h.s0, h.timber, what));
            }
            if b <= a {
                continue;
            }
            // A stretch nothing holds: where, how the chooser reads it, and of each kind
            // it admits whether it stands in the rock and is clear of every cart.
            if h.by == By::Nothing {
                let p = s.pts[((0.5 * (a + b) / STEP) as usize).min(s.pts.len() - 1)];
                let mut say = format!(
                    "unheld {key:?} {:.0} to {:.0} of {len:.0} m at ({:.0}, {:.0}, {:.0})",
                    h.s0, h.s1, p.x, p.y, p.z
                );
                if let Some(why) = g.why(key, h.s0, h.s1) {
                    let w = &why.site;
                    say += &format!(
                        ": banks {}, gap {:.0}, floor {:?}, wall {:?}, column {}, half {};",
                        w.banks,
                        w.gap,
                        w.floor.map(|d| d.round()),
                        w.wall.map(|d| d.round()),
                        w.column.is_some(),
                        w.half
                    );
                    for (kind, sound, clear) in &why.kinds {
                        say += &format!(" {kind:?} stands {sound} clear {clear},");
                    }
                    for (kind, hit) in &why.spans {
                        say += &format!(" span {kind:?} in the way of {hit:?},");
                    }
                }
                // What opened the ground under it: what is under the rails at its middle,
                // down to 60 m, how many lines meet at each end of the link, and the well
                // it is over, if it is over one.
                let what = |d: f64| match g.sd(p - DVec3::Y * d) {
                    (sd, _) if sd > 0.0 => "rock".to_string(),
                    (_, air) => format!("{air:?}"),
                };
                say += " under the rails:";
                let mut from = 2.0;
                let mut d = 3.0;
                while d <= 60.0 {
                    if d == 60.0 || what(d) != what(from) {
                        say += &format!(" {} to {d:.0} m,", what(from));
                        from = d;
                    }
                    d += 1.0;
                }
                let lines = |c: Cell| {
                    g.strands
                        .iter()
                        .filter(|o| o.key.0 == c || o.key.1 == c)
                        .count()
                };
                say += &format!(" lines at its ends {} and {}", lines(key.0), lines(key.1));
                let over = g.wells.iter().find(|w| {
                    let t = ((p - w.a).dot(w.b - w.a) / (w.b - w.a).length_squared().max(1e-9))
                        .clamp(0.0, 1.0);
                    let m = w.a + (w.b - w.a) * t;
                    (p.x - m.x).hypot(p.z - m.z) < w.radius + q.well_off + q.well
                        && (p.y - m.y).abs() < w.half
                });
                if let Some(w) = over {
                    say += &format!(", over the well of {:?}", w.key);
                }
                eprintln!("{say}");
                t.bare.push(b - a);
            }
            // A bridge with an end that rests on no timber and has no rock under it: the
            // chooser calls it held; here it is not.
            if loose {
                let p = s.pts[((0.5 * (a + b) / STEP) as usize).min(s.pts.len() - 1)];
                eprintln!(
                    "loose {key:?} {:.0} to {:.0} of {len:.0} m at ({:.0}, {:.0}, {:.0}): {:?}",
                    h.s0, h.s1, p.x, p.y, p.z, h.by
                );
                t.bare.push(b - a);
                t.loose.push(b - a);
                t.on[8] += b - a;
                continue;
            }
            let on = match h.by {
                By::Ground => {
                    // Metre by metre: in a drift or in the open.
                    let n = ((b - a).ceil() as usize).max(1);
                    let step = (b - a) / n as f64;
                    for i in 0..n {
                        let at = a + step * (i as f64 + 0.5);
                        let k = ((at / STEP) as usize).min(made.len() - 1);
                        t.on[(made[k] != Made::Drift) as usize] += step;
                    }
                    continue;
                }
                By::Support(kind) => match Family::of(kind) {
                    Some(Family::Ledge) => 2,
                    Some(Family::HalfShelf) => 3,
                    Some(Family::Wall) => 4,
                    Some(Family::Trestle) => 5,
                    Some(Family::Pier) => 7,
                    _ => 6,
                },
                By::Span(_) => 6,
                By::Nothing => 8,
            };
            t.on[on] += b - a;
        }
        let t = Arc::new(t);
        self.timbered.lock().unwrap().insert((vi, key), t.clone());
        t
    }
}

/// One ride from `start`: a way at random at every split, straight over at a crossing.
struct Ride {
    path: Vec<(Cell, Cell)>,
    /// Splits and merges passed (a node that is both counts as both), level crossings and
    /// flyovers.
    splits: usize,
    merges: usize,
    crossings: usize,
    flyovers: usize,
    ended: bool,
    left_box: bool,
}

fn ride(world: &World, start: Cell, metres: f64, rng: &mut Rng) -> Ride {
    let mut r = Ride {
        path: Vec::new(),
        splits: 0,
        merges: 0,
        crossings: 0,
        flyovers: 0,
        ended: false,
        left_box: false,
    };
    let (mut at, mut from, mut ridden) = (start, None::<Cell>, 0.0);
    while ridden < metres {
        if !world.inside(world.web.nodes[&at].p) {
            r.left_box = true;
            break;
        }
        let kind = world.web.kind(at);
        if from.is_some() {
            match kind {
                NodeKind::Split => r.splits += 1,
                NodeKind::Merge => r.merges += 1,
                NodeKind::MergeSplit => {
                    r.splits += 1;
                    r.merges += 1;
                }
                NodeKind::Crossing => r.crossings += 1,
                NodeKind::Flyover => r.flyovers += 1,
                _ => {}
            }
        }
        let Some(outs) = world.web.outs.get(&at) else {
            r.ended = true;
            break;
        };
        let to = match kind {
            NodeKind::Crossing | NodeKind::Flyover => {
                let i = world.web.ins[&at]
                    .iter()
                    .position(|c| Some(*c) == from)
                    .unwrap_or(0);
                outs[i]
            }
            _ => outs[rng.below(outs.len() as u64) as usize],
        };
        let l = world.laid((at, to));
        ridden += (l.pts.len() - 1) as f64 * STEP;
        r.path.push((at, to));
        from = Some(at);
        at = to;
    }
    r
}

#[derive(Default, Clone)]
struct Tally {
    metres: f64,
    made: [f64; 7],
    natural: Vec<f64>,
    drifts: Vec<f64>,
    holds: [[f64; 6]; 2],
    piers: Vec<f64>,
    chambers: usize,
    through: usize,
    over: usize,
    other: Vec<f32>,
    link_len: Vec<f64>,
    links: usize,
    missed: usize,
    rides: usize,
    ended: usize,
    left_box: usize,
    splits: usize,
    merges: usize,
    crossings: usize,
    flyovers: usize,
    /// Nodes in the box by what they are: one line in and one out, a split, a merge, a merge
    /// and a split at once, a level crossing, a line's start or end, a flyover.
    kinds: [usize; 7],
    sister: usize,
    /// Links by how the solver shaped them: plain, bowed, roamed, looped; long links as
    /// spirals, switchbacks, ovals.
    how: [usize; 7],
    /// Of each long link ridden, the least height between two passes of it.
    own: Vec<f64>,
    /// Wells ridden round: what a track circles where it comes back over itself.
    wells: usize,
    /// Every bend ridden: radius, metres, and angle, radians.
    bends: Vec<(f64, f64)>,
    /// A ride: how many of the twelve points of the compass it heads to for at least a
    /// fiftieth of its length, and how far it ends from its start for its length.
    compass: Vec<f64>,
    crow: Vec<f64>,
    /// Steps of a ride after which, 180 m on, it heads the same way (within 45 degrees),
    /// to a side, back.
    ahead: [f64; 3],
    /// Nodes in the box, those with no line in, those with no line out; the box, m^3.
    nodes: [usize; 3],
    volume: f64,
    /// Other track in sight: eyes, eyes with 0, 1, 2, 3, 4 or more other lines, and the
    /// metres of other track seen from each eye.
    eyes: usize,
    lines: [usize; 5],
    seen: Vec<f64>,
    /// Metres of a ride in a cave of the track's own that is a passage, a cavern (18 m wide
    /// or more and half again as wide as tall) and a chasm (18 m tall or more and half
    /// again as tall as wide).
    shapes: [f64; 3],
    /// Triangles of rock within 60 m: all three layers, and the hollows alone.
    tris: Vec<(usize, usize)>,
    /// Triangles of rock in sight within the game's view ([`in_view`]): all round, ahead,
    /// and whether the cart is out of a drift there.
    in_view: Vec<(usize, usize, bool)>,
    /// By the supports themselves (`--held`, [`Timbered`]): metres by what the track is
    /// on, each support and bridge ridden, its length and timber, and each stretch
    /// nothing holds.
    on: [f64; 9],
    each: Vec<(f64, f64, u8)>,
    bare: Vec<f64>,
    loose: Vec<f64>,
    /// Of every ride, how far down it begins and how far down it ends, m.
    deep: Vec<(f64, f64)>,
}

impl Tally {
    fn merge(&mut self, o: Tally) {
        self.metres += o.metres;
        for i in 0..7 {
            self.made[i] += o.made[i];
        }
        self.natural.extend(o.natural);
        self.drifts.extend(o.drifts);
        for t in 0..2 {
            for i in 0..6 {
                self.holds[t][i] += o.holds[t][i];
            }
        }
        self.piers.extend(o.piers);
        self.chambers += o.chambers;
        self.through += o.through;
        self.over += o.over;
        self.other.extend(o.other);
        self.link_len.extend(o.link_len);
        self.links += o.links;
        self.missed += o.missed;
        self.rides += o.rides;
        self.ended += o.ended;
        self.left_box += o.left_box;
        self.splits += o.splits;
        self.merges += o.merges;
        self.crossings += o.crossings;
        for i in 0..7 {
            self.kinds[i] += o.kinds[i];
        }
        self.flyovers += o.flyovers;
        self.sister += o.sister;
        for i in 0..7 {
            self.how[i] += o.how[i];
        }
        self.own.extend(o.own);
        self.wells += o.wells;
        self.bends.extend(o.bends);
        self.compass.extend(o.compass);
        for i in 0..3 {
            self.ahead[i] += o.ahead[i];
        }
        self.crow.extend(o.crow);
        for i in 0..3 {
            self.nodes[i] += o.nodes[i];
        }
        self.volume += o.volume;
        self.eyes += o.eyes;
        for i in 0..5 {
            self.lines[i] += o.lines[i];
        }
        self.seen.extend(o.seen);
        self.tris.extend(o.tris);
        self.in_view.extend(o.in_view);
        for i in 0..3 {
            self.shapes[i] += o.shapes[i];
        }
        for i in 0..9 {
            self.on[i] += o.on[i];
        }
        self.each.extend(o.each);
        self.bare.extend(o.bare);
        self.loose.extend(o.loose);
        self.deep.extend(o.deep);
    }
}

/// What a ride is in and held by, point by point; its tally. `held`: the supports
/// themselves are chosen and counted too, which is slow.
fn along(world: &World, vi: usize, q: &GrowParams, r: &Ride, held: bool) -> (Tally, Vec<Made>) {
    let mut t = Tally {
        rides: 1,
        ended: r.ended as usize,
        left_box: r.left_box as usize,
        splits: r.splits,
        merges: r.merges,
        crossings: r.crossings,
        flyovers: r.flyovers,
        ..Tally::default()
    };
    let mut made: Vec<Made> = Vec::new();
    let mut holds: [Vec<Hold>; 2] = [Vec::new(), Vec::new()];
    let mut heads = [0usize; 12];
    let mut yaws: Vec<f64> = Vec::new();
    let mut ends: Option<(DVec3, DVec3)> = None;
    for key in &r.path {
        let look = world.look(vi, q, *key);
        let laid = world.laid(*key);
        t.links += 1;
        t.missed += !laid.home as usize;
        t.how[laid.how] += 1;
        t.own.extend(laid.own);
        t.wells += Well::round(*key, &laid.pts, q).len();
        t.sister += look.sister;
        t.bends.extend(&laid.bends);
        for w in laid.pts.windows(2) {
            let yaw = (w[1].z - w[0].z).atan2(w[1].x - w[0].x);
            heads[((yaw / std::f64::consts::TAU).rem_euclid(1.0) * 12.0) as usize % 12] += 1;
            if (w[1].x - w[0].x).hypot(w[1].z - w[0].z) > 1e-6 {
                yaws.push(yaw.to_degrees());
            }
        }
        ends = Some((ends.map_or(laid.pts[0], |e| e.0), *laid.pts.last().unwrap()));
        t.chambers += look.chambers;
        t.through += look.through;
        t.over += look.over;
        t.other.extend(&look.other);
        t.link_len.push((look.made.len() - 1) as f64 * STEP);
        let n = look.made.len() - 1;
        for i in 0..n {
            if look.made[i] == Made::Cave {
                let (across, up) = look.shape[i];
                let kind = if across >= 9.0 && across >= 1.5 * up {
                    1
                } else if up >= 9.0 && up >= 1.5 * across {
                    2
                } else {
                    0
                };
                t.shapes[kind] += STEP;
            }
        }
        made.extend(&look.made[..n]);
        for k in 0..2 {
            holds[k].extend(&look.holds[k][..n]);
        }
        if held {
            let timbered = world.timbered(vi, q, *key);
            for i in 0..9 {
                t.on[i] += timbered.on[i];
            }
            t.each.extend(&timbered.each);
            t.bare.extend(&timbered.bare);
            t.loose.extend(&timbered.loose);
        }
    }
    t.metres = made.len() as f64 * STEP;
    // Where the ride heads 180 m on against where it heads now, at every step (as
    // `examples/roam` counts it).
    let lag = (180.0 / STEP) as usize;
    for i in 0..yaws.len().saturating_sub(lag) {
        let d = ((yaws[i + lag] - yaws[i] + 180.0).rem_euclid(360.0) - 180.0).abs();
        t.ahead[usize::from(d >= 45.0) + usize::from(d >= 135.0)] += 1.0;
    }
    if let Some((a, b)) = ends {
        t.deep.push((-a.y, -b.y));
        // Only rides that ran their length say how a long ride heads.
        if !r.left_box && !r.ended {
            let all: usize = heads.iter().sum();
            t.compass
                .push(heads.iter().filter(|h| **h * 50 >= all).count() as f64);
            t.crow
                .push((b.x - a.x).hypot(b.z - a.z) / t.metres.max(1.0));
        }
    }
    for m in &made {
        t.made[made_index(*m)] += STEP;
    }
    for k in 0..2 {
        for h in &holds[k] {
            t.holds[k][hold_index(*h)] += STEP;
        }
    }
    // Runs: natural stretches, drifts, stretches that ask for piers.
    let runs = |is: &dyn Fn(usize) -> bool, n: usize| -> Vec<f64> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < n {
            if !is(i) {
                i += 1;
                continue;
            }
            let mut j = i;
            while j < n && is(j) {
                j += 1;
            }
            // A run cut off by the ride's start or end is not a whole one.
            if i > 0 && j < n {
                out.push((j - i) as f64 * STEP);
            }
            i = j;
        }
        out
    };
    t.natural = runs(&|i| made[i].natural(), made.len());
    t.drifts = runs(&|i| !made[i].natural(), made.len());
    t.piers = runs(&|i| holds[0][i] == Hold::Pier, made.len());
    (t, made)
}

/// The hollows and the tracks' layer as the mesher sees them.
struct Rock<'a>(&'a Grown);

impl Field for Rock<'_> {
    fn density(&self, p: DVec3) -> f64 {
        self.0.sd(p).0
    }
    fn shade(&self, _c: DVec3, _n: DVec3) -> [f32; 3] {
        [0.5, 0.5, 0.5]
    }
    fn classify(&self, centre: DVec3, half_diag: f64) -> BlockClass {
        // The hollows' `sd` is a rough distance: trust it only with room to spare.
        if self.0.region.sd(centre).0 > half_diag * 2.0 + 2.0
            && self.0.no_track_within(centre, half_diag + 1.0)
        {
            BlockClass::Solid
        } else {
            BlockClass::Mixed
        }
    }
}

/// The hollows alone.
struct Bare<'a>(&'a Region);

impl Field for Bare<'_> {
    fn density(&self, p: DVec3) -> f64 {
        self.0.sd(p).0
    }
    fn shade(&self, _c: DVec3, _n: DVec3) -> [f32; 3] {
        [0.5, 0.5, 0.5]
    }
    fn classify(&self, centre: DVec3, half_diag: f64) -> BlockClass {
        if self.0.sd(centre).0 > half_diag * 2.0 + 2.0 {
            BlockClass::Solid
        } else {
            BlockClass::Mixed
        }
    }
}

/// [`Rock`] in the game's face colours, for the views.
struct Seen<'a> {
    rock: Rock<'a>,
    look: DensityField,
}

impl Field for Seen<'_> {
    fn density(&self, p: DVec3) -> f64 {
        self.rock.density(p)
    }
    fn shade(&self, c: DVec3, n: DVec3) -> [f32; 3] {
        self.shade_probed(c, n, &|p| self.density(p) > 0.0)
    }
    fn shade_probed(&self, c: DVec3, n: DVec3, solid: &dyn Fn(DVec3) -> bool) -> [f32; 3] {
        let occlusion = self.look.occlusion(c, n, solid);
        self.look.shade_at(c, n, occlusion, None)
    }
    fn classify(&self, centre: DVec3, half_diag: f64) -> BlockClass {
        self.rock.classify(centre, half_diag)
    }
}

/// Other track in sight along the first `metres` of a ride, an eye every 30 m.
fn sights(world: &World, vi: usize, q: &GrowParams, r: &Ride, metres: f64, t: &mut Tally) {
    let mut ridden = 0.0;
    for (n, key) in r.path.iter().enumerate() {
        if ridden >= metres {
            break;
        }
        let l = world.laid(*key);
        ridden += (l.pts.len() - 1) as f64 * STEP;
        let (lo, hi) = bounds(&l.pts);
        let g = world.grown(vi, q, lo, hi, VIEW + 10.0);
        let own = g.strand(*key).unwrap();
        let eyes: Vec<usize> = (0..own.pts.len() - 1).step_by(10).collect();
        let per = rows(eyes.len(), |e| {
            let i = eyes[e];
            let eye = own.pts[i] + DVec3::Y * 1.5;
            let mut metres_seen = 0.0;
            let mut visible: Vec<(Cell, Cell)> = Vec::new();
            // From inside a drift there is nothing to see but the drift.
            if own.made[i] == Made::Drift {
                return (0usize, 0.0);
            }
            for s in &g.strands {
                if s.key == *key
                    || (n > 0 && s.key == r.path[n - 1])
                    || (n + 1 < r.path.len() && s.key == r.path[n + 1])
                {
                    continue;
                }
                let mut seen = false;
                for j in (0..s.pts.len()).step_by(2) {
                    let p = s.pts[j];
                    if s.made[j] == Made::Drift || p.distance(eye) > VIEW {
                        continue;
                    }
                    // A line that leaves or joins this link is its own business near the
                    // node they share.
                    let shared = (s.key.0 == key.0 || s.key.0 == key.1) && (j as f64) * STEP < 40.0
                        || (s.key.1 == key.0 || s.key.1 == key.1)
                            && ((s.pts.len() - 1 - j) as f64) * STEP < 40.0;
                    if g.clear(eye, p + DVec3::Y * 1.2) {
                        metres_seen += 2.0 * STEP;
                        seen = seen || !shared;
                    }
                }
                if seen {
                    visible.push(s.key);
                }
            }
            // Lines, not links: links in view that join one another are one line.
            let mut group: Vec<usize> = (0..visible.len()).collect();
            for a in 0..visible.len() {
                for b in 0..a {
                    let (x, y) = (visible[a], visible[b]);
                    if x.0 == y.0 || x.0 == y.1 || x.1 == y.0 || x.1 == y.1 {
                        let (ga, gb) = (group[a], group[b]);
                        for v in &mut group {
                            if *v == ga {
                                *v = gb;
                            }
                        }
                    }
                }
            }
            group.sort_unstable();
            group.dedup();
            (group.len().min(4), metres_seen)
        });
        for (lines, m) in per {
            t.eyes += 1;
            t.lines[lines] += 1;
            t.seen.push(m);
        }
    }
}

fn tris_of<F: Field + Sync>(field: &F, coords: &[ChunkCoord]) -> usize {
    mesh_chunks(coords, |c| {
        mesh_chunk_styled(field, c, CELL, MeshStyle::Lattice)
    })
    .iter()
    .map(|m| m.triangles())
    .sum()
}

/// The rock's triangles in the chunks whose middles are within `reach` of `n` places of a
/// ride (60 m is the earlier pages' "only what is near the track is built"; 210 m is all the
/// game could draw): the three layers, and the hollows alone.
fn cost(
    world: &World,
    vi: usize,
    q: &GrowParams,
    r: &Ride,
    n: usize,
    reach: f64,
) -> Vec<(usize, usize)> {
    let pts: Vec<DVec3> = r
        .path
        .iter()
        .flat_map(|k| world.laid(*k).pts.clone())
        .collect();
    (0..n)
        .map(|k| {
            let on_ride = pts[(pts.len() - 1) * (2 * k + 1) / (2 * n)];
            // `GROWN_COST_ANYWHERE=1`: at places with no regard to the track, 400 m to the
            // side, as the hollows' own page measured.
            let eye = if std::env::var("GROWN_COST_ANYWHERE").is_ok() {
                on_ride + DVec3::new(400.0, 0.0, 400.0)
            } else {
                on_ride
            };
            let pad = DVec3::splat(reach + 30.0);
            let g = world.grown(vi, q, eye - pad, eye + pad, 0.0);
            let coords: Vec<_> = chunks_within(eye, reach, CELL)
                .into_iter()
                .filter(|c| c.centre(CELL).distance(eye) <= reach)
                .collect();
            (
                tris_of(&Rock(&g), &coords),
                tris_of(&Bare(&g.region), &coords),
            )
        })
        .collect()
}

/// The rock in sight from `n` places of a ride within the game's view
/// ([`triangles_in_sight`]): all round, ahead, and whether the cart is out of a drift there.
fn in_view(
    world: &World,
    vi: usize,
    q: &GrowParams,
    r: &Ride,
    n: usize,
) -> Vec<(usize, usize, bool)> {
    let places: Vec<((Cell, Cell), usize)> = r
        .path
        .iter()
        .flat_map(|k| (0..world.laid(*k).pts.len() - 1).map(move |i| (*k, i)))
        .collect();
    (0..n)
        .map(|k| {
            let (key, i) = places[(places.len() - 1) * (2 * k + 1) / (2 * n)];
            let l = world.laid(key);
            let eye = l.pts[i] + DVec3::Y * 1.7;
            let ahead = (l.pts[i + 1] - l.pts[i]).normalize();
            let pad = DVec3::splat(VIEW + 30.0);
            let g = world.grown(vi, q, eye - pad, eye + pad, 0.0);
            let open = g.strand(key).is_some_and(|s| s.made[i] != Made::Drift);
            let (all, front) = triangles_in_sight(&Rock(&g), eye, ahead, 55.0, VIEW, 6000, CELL);
            (all, front, open)
        })
        .collect()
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

    fn seg(&mut self, a: (f64, f64), b: (f64, f64), r: i64, c: [u8; 3]) {
        let n = ((a.0 - b.0).hypot(a.1 - b.1)).ceil().max(1.0) as usize;
        for i in 0..=n {
            let t = i as f64 / n as f64;
            self.dot(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, r, c);
        }
    }
}

/// The air of a slab `depth` thick, looked through: `at(u, v, d)` is the place of pixel
/// `(u, v)` (2 pixels a metre) `d` metres into the slab.
fn xray(
    g: &Grown,
    w: usize,
    h: usize,
    depth: f64,
    at: impl Fn(f64, f64, f64) -> DVec3 + Sync,
) -> Vec<[u8; 3]> {
    let lines = rows(h, |j| {
        (0..w)
            .map(|i| {
                // Hollows by kind, grown, cut.
                let mut air = [0.0f64; 6];
                let mut d = 1.0;
                while d < depth {
                    let (sd, a) = g.sd(at(i as f64 * 0.5, j as f64 * 0.5, d));
                    if sd < 0.0 {
                        air[match a {
                            Air::Hollow(k) => Kind::ALL.iter().position(|x| *x == k).unwrap(),
                            Air::Grown => 4,
                            Air::Cut => 5,
                        }] += 2.0;
                    }
                    d += 2.0;
                }
                let (best, most) =
                    air.iter()
                        .enumerate()
                        .fold((0, 0.0), |b, (i, a)| if *a > b.1 { (i, *a) } else { b });
                let mut c = if most > 0.0 {
                    let tint = match best {
                        4 => GROWN,
                        5 => CUT,
                        k => colour(Kind::ALL[k]),
                    };
                    blend(ROCK, tint, 0.30 + 0.35 * (most / 14.0).min(1.0))
                } else {
                    ROCK
                };
                if i % 100 == 0 || j % 100 == 0 {
                    c = blend(c, [120, 120, 130], 0.14);
                }
                c
            })
            .collect::<Vec<_>>()
    });
    let mut px: Vec<[u8; 3]> = lines.into_iter().flatten().collect();
    // A bar of 50 m.
    for y in (h - 22)..(h - 16) {
        for x in 20..120 {
            px[y * w + x] = [255, 255, 255];
        }
    }
    px
}

/// A slab from above and a cut from the side round `mid`, 2 pixels a metre.
fn maps(world: &World, vi: usize, q: &GrowParams, mid: DVec3, out: &str, name: &str) {
    let (long, wide, deep, slab, thick) = (640.0, 420.0, 300.0, 40.0, 30.0);
    let half = DVec3::new(long / 2.0, deep / 2.0, wide / 2.0);
    let (lo, hi) = (mid - half, mid + half);
    let g = world.grown(vi, q, lo, hi, 0.0);
    let track = |c: &mut Canvas,
                 inside: &dyn Fn(DVec3) -> bool,
                 near: &dyn Fn(DVec3) -> bool,
                 to: &dyn Fn(DVec3) -> (f64, f64)| {
        for pass in 0..2 {
            for s in &g.strands {
                for (i, pair) in s.pts.windows(2).enumerate() {
                    let (a, b) = (to(pair[0]), to(pair[1]));
                    if pass == 0 && !inside(pair[0]) && near(pair[0]) {
                        c.seg(a, b, 0, [110, 100, 96]);
                    } else if pass == 1 && inside(pair[0]) {
                        c.seg(
                            a,
                            b,
                            1,
                            blend(made_colour(s.made[i]), [255, 255, 255], 0.35),
                        );
                    }
                }
            }
        }
    };
    let (w, h) = ((long * 2.0) as usize, (wide * 2.0) as usize);
    let px = xray(&g, w, h, slab, |u, v, d| {
        DVec3::new(lo.x + u, mid.y + slab / 2.0 - d, lo.z + v)
    });
    let mut c = Canvas { px, w, h };
    track(
        &mut c,
        &|p| (p.y - mid.y).abs() <= slab / 2.0,
        &|p| (p.y - mid.y).abs() < 70.0,
        &|p| ((p.x - lo.x) * 2.0, (p.z - lo.z) * 2.0),
    );
    write_png(format!("{out}/{name}_top.png").as_ref(), &c.px, w, h).unwrap();
    let (w, h) = ((long * 2.0) as usize, (deep * 2.0) as usize);
    let px = xray(&g, w, h, thick, |u, v, d| {
        DVec3::new(lo.x + u, hi.y - v, mid.z - thick / 2.0 + d)
    });
    let mut c = Canvas { px, w, h };
    track(
        &mut c,
        &|p| (p.z - mid.z).abs() <= thick / 2.0,
        &|p| (p.z - mid.z).abs() < 80.0,
        &|p| ((p.x - lo.x) * 2.0, (hi.y - p.y) * 2.0),
    );
    write_png(format!("{out}/{name}_side.png").as_ref(), &c.px, w, h).unwrap();
}

/// Rides unrolled, 3 m a pixel, coloured by what the track is in.
fn strips(out: &str, name: &str, rides: &[Vec<Made>]) {
    let (w, per) = (1400usize, 20usize);
    let h = per * rides.len() + 6;
    let mut px = vec![[22u8, 21, 26]; w * h];
    for (n, made) in rides.iter().enumerate() {
        let y0 = n * per + 6;
        for x in 0..w.min(made.len()) {
            let c = made_colour(made[x]);
            for y in 0..12 {
                px[(y0 + y) * w + x] = c;
            }
        }
    }
    write_png(format!("{out}/{name}_rides.png").as_ref(), &px, w, h).unwrap();
}

/// The rides from above, each in a colour of its own and fading from pale to full as it goes
/// down: a white dot where it begins, a dark one at every node it passes, a bar of 500 m.
fn paths(out: &str, name: &str, world: &World, rides: &[Ride]) {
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
    let lines: Vec<Vec<DVec3>> = rides
        .iter()
        .map(|r| {
            r.path
                .iter()
                .flat_map(|k| world.laid(*k).pts.clone())
                .collect()
        })
        .collect();
    let all: Vec<DVec3> = lines.iter().flatten().copied().collect();
    if all.is_empty() {
        return;
    }
    let (lo, hi) = bounds(&all);
    let size = 1400usize;
    let side = (hi.x - lo.x).max(hi.z - lo.z) + 200.0;
    let (mid, s) = (0.5 * (lo + hi), size as f64 / side);
    let at = |p: DVec3| {
        (
            (p.x - mid.x) * s + size as f64 / 2.0,
            (p.z - mid.z) * s + size as f64 / 2.0,
        )
    };
    let mut c = Canvas {
        px: vec![[22, 21, 26]; size * size],
        w: size,
        h: size,
    };
    for (n, line) in lines.iter().enumerate() {
        for (i, w) in line.windows(2).enumerate() {
            let t = 0.45 + 0.55 * i as f64 / line.len() as f64;
            c.seg(at(w[0]), at(w[1]), 1, blend([22, 21, 26], HUES[n % 8], t));
        }
    }
    for (r, line) in rides.iter().zip(&lines) {
        for (a, _) in r.path.iter().skip(1) {
            let (x, y) = at(world.web.nodes[a].p);
            c.dot(x, y, 2, [12, 12, 14]);
        }
        if let Some(p) = line.first() {
            let (x, y) = at(*p);
            c.dot(x, y, 5, [255, 255, 255]);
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
    eprintln!("{name}: the rides from above, {:.0} m across", side);
}

/// Rails and ties of every strand near `eye`, as paint.
fn rails(g: &Grown, eye: DVec3, within: f64) -> Vec<Paint> {
    let mut out = Vec::new();
    for s in &g.strands {
        for (i, pair) in s.pts.windows(2).enumerate() {
            if pair[0].distance(eye) > within {
                continue;
            }
            // The rail plane at each end of the piece, banked as the track is. Rails and
            // ties where the game lays them (the rails' tops in the rail plane, the ties
            // under them, 0.6 m apart), so that timber that comes up through them shows.
            use minecart_gen::timber::{GAUGE_HALF, RAIL_HEIGHT, TIE_THICKNESS};
            let ((r0, u0), (r1, u1)) = (s.across_at(i, 0.0), s.across_at(i, 1.0));
            for side in [-GAUGE_HALF, GAUGE_HALF] {
                out.extend(paint_beam(
                    pair[0] + r0 * side - u0 * (0.5 * RAIL_HEIGHT),
                    pair[1] + r1 * side - u1 * (0.5 * RAIL_HEIGHT),
                    u0,
                    0.09,
                    RAIL_HEIGHT,
                    [150, 150, 160],
                ));
            }
            for k in 0..5 {
                let t = k as f64 / 5.0;
                let (r, u) = s.across_at(i, t);
                let p = pair[0] + (pair[1] - pair[0]) * t - u * (RAIL_HEIGHT + 0.5 * TIE_THICKNESS);
                out.extend(paint_beam(
                    p - r * minecart_gen::choose::TIE_END,
                    p + r * minecart_gen::choose::TIE_END,
                    u,
                    0.2,
                    TIE_THICKNESS,
                    [112, 80, 50],
                ));
            }
        }
    }
    out
}

/// Pictures from the cart along a ride: one where it is in each thing, and one where a
/// chamber joins it to another track. Returns what each shows.
fn views(
    world: &World,
    vi: usize,
    q: &GrowParams,
    r: &Ride,
    n: usize,
    out: &str,
    name: &str,
) -> Vec<(String, String)> {
    // The ride's points, what each is in and held by, and whether a chamber is at its link.
    let mut pts: Vec<DVec3> = Vec::new();
    let mut made: Vec<Made> = Vec::new();
    let mut holds: Vec<Hold> = Vec::new();
    let mut shape: Vec<(f32, f32)> = Vec::new();
    // Where each link of the ride ends, and what kind of node that is.
    let mut nodes: Vec<(usize, NodeKind)> = Vec::new();
    for key in &r.path {
        let (l, look) = (world.laid(*key), world.look(vi, q, *key));
        let m = l.pts.len() - 1;
        pts.extend(&l.pts[..m]);
        made.extend(&look.made[..m]);
        holds.extend(&look.holds[0][..m]);
        shape.extend(&look.shape[..m]);
        nodes.push((pts.len(), world.web.kind(key.1)));
    }
    // A node of a kind that lies in open rock, seen from `back` points before it.
    let junction = |kinds: &[NodeKind], back: usize| -> Option<usize> {
        nodes
            .iter()
            .find(|(i, k)| {
                kinds.contains(k) && *i >= 30 && *i + 12 < pts.len() && made[*i] != Made::Drift
            })
            .map(|(i, _)| i - back)
    };
    // The place where the track's own cave is most of something, a little before it.
    let most = |of: &dyn Fn((f32, f32)) -> f32| -> Option<usize> {
        let last = pts.len().saturating_sub(12);
        (30..last.max(30))
            .filter(|i| of(shape[*i]) > 0.0)
            .max_by(|a, b| of(shape[*a]).total_cmp(&of(shape[*b])))
            .map(|i| i.saturating_sub(4))
    };
    // A place well inside a run of what is asked for.
    let find = |is: &dyn Fn(usize) -> bool, from: usize| -> Option<usize> {
        let mut i = from;
        while i + 12 < pts.len() {
            if (i..i + 9).all(is) {
                return Some(i + 2);
            }
            i += 1;
        }
        None
    };
    let mut wanted: Vec<(String, Option<usize>)> = vec![
        (
            "24 m before a split in open rock".into(),
            junction(&[NodeKind::Split, NodeKind::MergeSplit], 8),
        ),
        (
            "36 m before a merge in open rock".into(),
            junction(&[NodeKind::Merge], 12),
        ),
        (
            "24 m before a level crossing in open rock".into(),
            junction(&[NodeKind::Crossing], 8),
        ),
        (
            "where the track's own cave spreads widest (a cavern)".into(),
            most(&|(a, u)| if a > 2.0 * u { a } else { 0.0 }),
        ),
        (
            "where the track's own cave is deepest (a chasm)".into(),
            most(&|(a, u)| if u > 2.0 * a { u } else { 0.0 }),
        ),
        (
            "in a cave grown round the track".into(),
            find(&|i| made[i] == Made::Cave && holds[i] == Hold::Ground, 30),
        ),
        (
            "in a grown cave, the floor well under the rails (a trestle's place)".into(),
            find(&|i| made[i] == Made::Cave && holds[i] == Hold::Trestle, 30),
        ),
        (
            "in a natural bore".into(),
            find(&|i| made[i] == Made::Bore, 30),
        ),
        (
            "in a cavern of the first layer".into(),
            find(&|i| made[i] == Made::Hollow(Kind::Cavern), 30),
        ),
        (
            "in a chasm of the first layer".into(),
            find(&|i| made[i] == Made::Hollow(Kind::Chasm), 30),
        ),
        (
            "where nothing is in reach for a bridge's length".into(),
            find(&|i| holds[i] == Hold::Bridge, 30),
        ),
        (
            "coming out of a mined drift".into(),
            find(&|i| made[i] == Made::Drift, 30).and_then(|i| {
                (i..pts.len() - 12)
                    .find(|j| made[*j] != Made::Drift)
                    .map(|j| j.saturating_sub(6))
            }),
        ),
    ];
    wanted.truncate(n);
    let mut shown = Vec::new();
    for (k, (what, at)) in wanted.into_iter().enumerate() {
        let Some(i) = at else {
            continue;
        };
        let eye = pts[i] + DVec3::Y * 1.7;
        let ahead = (pts[(i + 5).min(pts.len() - 1)] - pts[i]).normalize_or(DVec3::X);
        let pad = DVec3::splat(minecart_gen::camera::REACH + 10.0);
        let g = world.grown(vi, q, eye - pad, eye + pad, 0.0);
        let seen = Seen {
            rock: Rock(&g),
            look: DensityField::empty(world.roam.seed, DensityParams::default()),
        };
        let paint = rails(&g, eye, 200.0);
        let (w, h) = (800, 450);
        let px = snapshot_field(&seen, CELL, MeshStyle::Lattice, eye, ahead, &paint, (w, h));
        let file = format!("{name}_view{k}.png");
        write_png(format!("{out}/{file}").as_ref(), &px, w, h).unwrap();
        eprintln!(
            "   view {k}: {what} at ({:.0}, {:.0}, {:.0})",
            eye.x, eye.y, eye.z
        );
        shown.push((
            file,
            format!("{what}, at ({:.0}, {:.0}, {:.0})", eye.x, eye.y, eye.z),
        ));
    }
    shown
}

/// Pictures from the cart along the long link that leaves `cell` (`--long x,layer,z`):
/// seven places along it, each looking ahead and, where it is at a well, into the well.
fn long_views(world: &World, vi: usize, q: &GrowParams, cell: Cell, out: &str, pictures: bool) {
    let key = (cell, [cell[0], cell[1] - 2, cell[2]]);
    let leaves = world
        .web
        .outs
        .get(&cell)
        .is_some_and(|o| o.contains(&key.1));
    assert!(leaves, "no long link leaves {cell:?}");
    let l = world.laid(key);
    let (lo, hi) = bounds(&l.pts);
    let pad = DVec3::splat(minecart_gen::camera::REACH + 10.0);
    let g = world.grown(vi, q, lo - pad, hi + pad, 0.0);
    let kind = [
        "plain",
        "bowed",
        "roamed",
        "looped",
        "spiral",
        "switchback",
        "oval",
    ][l.how];
    eprintln!(
        "a {kind} from {cell:?} at ({:.0}, {:.0}, {:.0}): {:.0} m of track",
        l.pts[0].x,
        l.pts[0].y,
        l.pts[0].z,
        (l.pts.len() - 1) as f64 * STEP
    );
    let wells: Vec<&Well> = g.wells.iter().filter(|w| w.key == key).collect();
    for w in &wells {
        eprintln!(
            "   a well {:.0} m long, {:.1} m to its wall, {:.0} m from roof to floor, round points {} to {}",
            w.a.distance(w.b) + 2.0 * w.radius,
            w.radius,
            2.0 * w.half,
            w.round.0,
            w.round.1
        );
    }
    let seen = Seen {
        rock: Rock(&g),
        look: DensityField::empty(world.roam.seed, DensityParams::default()),
    };
    let n = l.pts.len();
    let wood = timber(&g, &[key], &l.pts);
    // With `--numbers`: what holds it, what is under the rails every 6 m where it goes
    // round a well, and no pictures.
    if !pictures {
        // The link from above every 12 m, with its own cave's size there.
        if let Some(s) = g.strands.iter().find(|s| s.key == key) {
            for i in (0..n).step_by(4) {
                eprintln!(
                    "   own {:5.0} m: at ({:6.1}, {:6.1}, {:6.1}), open {:4.2}, its cave {:4.1} m to a side and {:4.1} m up and down",
                    i as f64 * STEP,
                    s.pts[i].x,
                    s.pts[i].y,
                    s.pts[i].z,
                    s.open[i],
                    s.across[i],
                    s.up[i]
                );
            }
        }
        // Every other track that comes near a well of it: where, how high, how big a cave.
        for w in &wells {
            let mid = (w.a + w.b) * 0.5;
            for s in g.strands.iter().filter(|s| s.key != key) {
                let near: Vec<usize> = (0..s.pts.len())
                    .filter(|&i| {
                        (s.pts[i].x - mid.x).hypot(s.pts[i].z - mid.z) < w.far + 14.0
                            && (s.pts[i].y - mid.y).abs() < w.half + 14.0
                    })
                    .collect();
                let (Some(&i0), Some(&i1)) = (near.first(), near.last()) else {
                    continue;
                };
                let cave = near.iter().map(|&i| s.across[i]).fold(0.0, f64::max);
                eprintln!(
                    "   beside the well: {:?}, its {:.0} to {:.0} m, {:.1} to {:.1} m over the well's lowest pass, its cave up to {:.1} m to a side",
                    s.key,
                    i0 as f64 * STEP,
                    i1 as f64 * STEP,
                    s.pts[i1].y.min(s.pts[i0].y) - w.low,
                    s.pts[i1].y.max(s.pts[i0].y) - w.low,
                    cave
                );
            }
        }
        for w in &wells {
            for i in (w.round.0..=w.round.1.min(n - 1)).step_by(2) {
                let p = l.pts[i];
                let (low, out) = g.well_low(w, p);
                let t = ((p - w.a).dot(w.b - w.a) / (w.b - w.a).length_squared().max(1e-9))
                    .clamp(0.0, 1.0);
                let m = w.a + (w.b - w.a) * t;
                let from = (p.x - m.x).hypot(p.z - m.z);
                // Straight down from the rails: how far to rock, and what the air is.
                let floor = (0..60)
                    .map(|k| 0.5 * k as f64)
                    .find(|d| g.sd(p - DVec3::Y * *d).0 > 0.0);
                // Level from under the ties, away from the well's middle and towards it:
                // how far to the wall.
                let away = DVec3::new(p.x - m.x, 0.0, p.z - m.z).normalize_or(DVec3::X);
                let arm = p - DVec3::Y * 0.4;
                let wall = |dir: DVec3| {
                    g.free(arm, dir, 30.0)
                        .map_or("none within 30 m".into(), |d| format!("{d:.1} m"))
                };
                // What the air is where the well's own wall should stand, 7 m outwards.
                let beyond = match g.sd(arm + away * 7.0) {
                    (d, _) if d > 0.0 => "rock".to_string(),
                    (_, air) => format!("{air:?}"),
                };
                eprintln!(
                    "   {:5.0} m: {:5.1} m from the middle, the lowest lap there {:5.1} m out and {:5.1} m under; rock {} under the rails; the wall {} outwards ({beyond} 7 m out), {} inwards; the air 3 m under them is {:?}",
                    i as f64 * STEP,
                    from,
                    out,
                    p.y - low,
                    floor.map_or("not within 30 m".into(), |d| format!("{d:.1} m")),
                    wall(away),
                    wall(-away),
                    g.sd(p - DVec3::Y * 3.0)
                );
            }
        }
        return;
    }
    for (k, share) in [0.06, 0.2, 0.34, 0.48, 0.62, 0.76, 0.9].iter().enumerate() {
        let i = ((n as f64 * share) as usize).min(n - 2);
        // The rider's eye leans with the cart.
        let eye = l.pts[i] + l.ups[i] * 1.7;
        let way = (l.pts[i + 1] - l.pts[i]).normalize();
        // Into the well it is at: towards the middle line, a little down.
        let into = wells
            .iter()
            .filter(|w| i >= w.round.0 && i <= w.round.1)
            .map(|w| {
                let ab = w.b - w.a;
                let t = ((eye - w.a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
                let to = w.a + ab * t - eye;
                DVec3::new(to.x, 0.0, to.z)
            })
            .find(|to| to.length() > 1.0)
            .map(|to| (to.normalize() * 0.94 + way * 0.25 - DVec3::Y * 0.3).normalize());
        for (tag, ahead) in [("", Some(way)), ("_in", into)] {
            let Some(ahead) = ahead else {
                continue;
            };
            let mut paint = rails(&g, eye, 200.0);
            paint.extend(wood.iter().copied());
            let (w, h) = (800, 450);
            let px = snapshot_field(&seen, CELL, MeshStyle::Lattice, eye, ahead, &paint, (w, h));
            let file = format!("{kind}_{k}{tag}.png");
            write_lit(&format!("{out}/{file}"), &px, w, h);
            eprintln!(
                "   {file}: {:.0} m along, at ({:.0}, {:.0}, {:.0})",
                i as f64 * STEP,
                eye.x,
                eye.y,
                eye.z
            );
        }
    }
}

/// `--look <metres>,..`: places along a track (its points and its bank at each), each from
/// beside the track and from under it on the side the air is, from over it, and as the
/// cart comes to it. Written as `<to>_at_<metres>_<view>.png`.
fn look_shots(
    g: &Grown,
    seen: &Seen,
    (pts, ups): (&[DVec3], &[DVec3]),
    wood: &[Paint],
    looks: &[f64],
    to: &str,
) {
    let (w, h) = (800, 450);
    for &m in looks {
        let i = ((m / STEP) as usize).clamp(4, pts.len() - 2);
        let spot = pts[i];
        let way = (pts[i + 1] - pts[i]).normalize();
        let side = DVec3::new(-way.z, 0.0, way.x).normalize();
        let air = |to: DVec3| g.sd(spot + to * 5.0 + DVec3::Y).0;
        let open = if air(side) < air(-side) { side } else { -side };
        let shots = [
            ("beside", spot + open * 6.0 + DVec3::Y * 2.0 - way * 5.0),
            ("under", spot + open * 4.5 - DVec3::Y * 2.5 - way * 4.0),
            ("over", spot + open * 3.0 + DVec3::Y * 9.0 - way * 6.0),
            ("coming", pts[i - 4] + ups[i - 4] * 1.7),
        ];
        for (name, eye) in shots {
            if g.sd(eye).0 > 0.0 {
                eprintln!("at {m:.0} m, {name}: the eye would be in rock, left out");
                continue;
            }
            let ahead = (spot + DVec3::Y * 0.3 - eye).normalize();
            let mut paint = rails(g, eye, 200.0);
            paint.extend(wood.iter().copied());
            let px = snapshot_field(seen, CELL, MeshStyle::Lattice, eye, ahead, &paint, (w, h));
            let file = format!("{to}_at_{m:.0}_{name}.png");
            write_lit(&file, &px, w, h);
            eprintln!("{file}");
        }
    }
}

/// `--link <cell>:<cell> --look <metres>,..`: one link of the network as it is laid, what
/// holds it, and those places along it ([`look_shots`]).
fn link_views(
    world: &World,
    vi: usize,
    q: &GrowParams,
    key: (Cell, Cell),
    looks: &[f64],
    out: &str,
) {
    let l = world.laid(key);
    let (lo, hi) = bounds(&l.pts);
    let pad = DVec3::splat(minecart_gen::camera::REACH + 10.0);
    let g = world.grown(vi, q, lo - pad, hi + pad, 0.0);
    eprintln!(
        "{key:?} from ({:.0}, {:.0}, {:.0}): {:.0} m of track",
        l.pts[0].x,
        l.pts[0].y,
        l.pts[0].z,
        (l.pts.len() - 1) as f64 * STEP
    );
    let seen = Seen {
        rock: Rock(&g),
        look: DensityField::empty(world.roam.seed, DensityParams::default()),
    };
    let wood = timber(&g, &[key], &l.pts);
    let name = format!("{out}/link_{}_{}_{}", key.0[0], -key.0[1], key.0[2]);
    look_shots(&g, &seen, (&l.pts, &l.ups), &wood, looks, &name);
}

/// A track that falls 1 in 10 from `from`, heading along +X at first: each piece is metres
/// of track and the radius it turns to the right at (0: straight).
fn turtle(from: DVec3, pieces: &[(f64, f64)]) -> Vec<DVec3> {
    let (mut p, mut heading) = (from, 0.0f64);
    let mut out = vec![p];
    for &(len, radius) in pieces {
        let n = (len / STEP).ceil();
        let (level, fall) = (0.995 * len / n, 0.0995 * len / n);
        for _ in 0..n as usize {
            let turn = if radius > 0.0 { level / radius } else { 0.0 };
            heading += 0.5 * turn;
            p += DVec3::new(heading.cos(), 0.0, heading.sin()) * level - DVec3::Y * fall;
            heading += 0.5 * turn;
            out.push(p);
        }
    }
    out
}

/// A spiral to the right that tightens as it goes down, falling 1 in 10: from `from`
/// heading along +X, `turns` whole turns from the radius `r0`, each `tighter` metres
/// tighter than the one over it. Points [`STEP`] apart.
fn tightening(from: DVec3, r0: f64, tighter: f64, turns: f64) -> Vec<DVec3> {
    let (mut p, mut heading, mut r) = (from, 0.0f64, r0);
    let mut out = vec![p];
    let (level, fall) = (0.995 * STEP, 0.0995 * STEP);
    while heading < turns * std::f64::consts::TAU {
        let turn = level / r;
        heading += 0.5 * turn;
        p += DVec3::new(heading.cos(), 0.0, heading.sin()) * level - DVec3::Y * fall;
        heading += 0.5 * turn;
        r -= tighter * turn / std::f64::consts::TAU;
        out.push(p);
    }
    out
}

/// The rail plane's up along a hand-made track, banked as the solver banks a turn: the
/// bank that balances it at `speed`, less `pull` degrees left to lean against, 64 degrees
/// at the most, rolling in and out over about 12 m.
fn lean(pts: &[DVec3], speed: f64, pull: f64) -> Vec<DVec3> {
    let n = pts.len();
    let flat = |v: DVec3| DVec3::new(v.x, 0.0, v.z).normalize_or(DVec3::X);
    let way = |i: usize| pts[(i + 1).min(n - 1)] - pts[i.min(n - 2)];
    // What each point asks, degrees, to the right positive.
    let asked: Vec<f64> = (0..n)
        .map(|i| {
            if i == 0 || i + 1 >= n {
                return 0.0;
            }
            let (a, b) = (flat(way(i - 1)), flat(way(i)));
            let turn = (a.x * b.z - a.z * b.x).clamp(-1.0, 1.0).asin() / STEP;
            let balanced = (speed * speed * turn.abs() / 9.81).atan().to_degrees();
            (balanced - pull).clamp(0.0, 64.0) * turn.signum()
        })
        .collect();
    (0..n)
        .map(|i| {
            let (lo, hi) = (i.saturating_sub(2), (i + 2).min(n - 1));
            let bank = (asked[lo..=hi].iter().sum::<f64>() / (hi - lo + 1) as f64).to_radians();
            let (right, up) = minecart_gen::density::level_basis(way(i).normalize_or(DVec3::X));
            up * bank.cos() + right * bank.sin()
        })
        .collect()
}

/// Writes a picture of what holds a track, its darks lifted: the camera's lamp is at the
/// eye and dims with distance, and a shaft's far wall and the timber on it are 25 m off.
/// What is brighter stays brighter.
fn write_lit(path: &str, px: &[[u8; 3]], w: usize, h: usize) {
    let lit: Vec<[u8; 3]> = px
        .iter()
        .map(|c| c.map(|v| ((v as f64 / 255.0).powf(0.6) * 255.0).round() as u8))
        .collect();
    write_png(path.as_ref(), &lit, w, h).unwrap();
}

/// How far along a track it has turned `turns` times round, seen from above.
fn at_turns(pts: &[DVec3], turns: f64) -> f64 {
    let mut done = 0.0;
    for i in 1..pts.len() - 1 {
        let (a, b) = (pts[i] - pts[i - 1], pts[i + 1] - pts[i]);
        let turn = (a.x * b.z - a.z * b.x).atan2(a.x * b.x + a.z * b.z);
        done += turn.abs();
        if done >= turns * std::f64::consts::TAU {
            return i as f64 * STEP;
        }
    }
    (pts.len() - 2) as f64 * STEP
}

/// The timber that holds the strands of the field, as paint: each link's supports as they
/// are chosen from the rock ([`Grown::held`]). `tell`: the links to say it of, stretch by
/// stretch. `round`: only the strands that come within 60 m of these points.
fn timber(g: &Grown, tell: &[(Cell, Cell)], round: &[DVec3]) -> Vec<Paint> {
    let mut beams = Vec::new();
    for s in &g.strands {
        let near = round.is_empty()
            || s.pts
                .iter()
                .step_by(4)
                .any(|p| round.iter().step_by(4).any(|r| r.distance(*p) < 60.0));
        if !near {
            continue;
        }
        let held = g.held(s.key);
        if tell.contains(&s.key) {
            eprintln!("what holds {:?}:", s.key);
            let loose = g.loose(s.key, &held);
            for (h, loose) in held.iter().zip(loose) {
                eprintln!(
                    "  {:6.1} to {:6.1} m: {:?}, {:.0} m of timber{}",
                    h.s0,
                    h.s1,
                    h.by,
                    h.timber,
                    if loose {
                        " (a bridge with an end on no rock: counted as not held)"
                    } else {
                        ""
                    }
                );
                // Where nothing holds it, or a bridge does where no bank is: the site as
                // read, and of each kind it admits whether it stands in the rock and
                // whether it is clear of the carts.
                if matches!(
                    h.by,
                    minecart_gen::choose::By::Nothing | minecart_gen::choose::By::Span(_)
                ) {
                    if let Some(why) = g.why(s.key, h.s0, h.s1) {
                        let site = &why.site;
                        // What the air under its middle is, 3, 8 and 20 m down.
                        let mid = s.frame(0.5 * (h.s0 + h.s1)).pos;
                        let under: Vec<String> = [3.0, 8.0, 20.0]
                            .iter()
                            .map(|d| format!("{:?}", g.sd(mid - DVec3::Y * *d)))
                            .collect();
                        eprintln!(
                            "      under it: {}; its junctions' landings: {:?}",
                            under.join(", "),
                            s.lands
                        );
                        // Its standing and what of its kept rock is given up, at its
                        // start, middle and end; and the other tracks near under its
                        // middle (within 14 m from above, 3 to 60 m down).
                        let at = |m: f64| ((m / STEP).round() as usize).min(s.pts.len() - 1);
                        let three = [h.s0, 0.5 * (h.s0 + h.s1), h.s1].map(at);
                        let lower: Vec<String> = g
                            .strands
                            .iter()
                            .filter(|o| o.key != s.key)
                            .filter_map(|o| {
                                // With how far its own cave there reaches up, against
                                // these rails (+ over them).
                                o.pts
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, p)| (p.x - mid.x).hypot(p.z - mid.z) < 14.0)
                                    .map(|(j, p)| (mid.y - p.y, j))
                                    .filter(|(d, _)| (3.0..60.0).contains(d))
                                    .min_by(|a, b| a.0.total_cmp(&b.0))
                                    .map(|(d, j)| {
                                        format!(
                                            "{:?} {d:.0} m down (its cave {:.1} x {:.1}, to {:+.0})",
                                            o.key,
                                            o.across[j],
                                            o.up[j],
                                            o.centre[j].y + o.up[j] - mid.y
                                        )
                                    })
                            })
                            .collect();
                        eprintln!(
                            "      standing {:.2?}, given up {:.1?}; under its middle: {}",
                            three.map(|i| s.stand[i]),
                            three.map(|i| s.unkept[i]),
                            if lower.is_empty() {
                                "no other track".to_string()
                            } else {
                                lower.join(", ")
                            }
                        );
                        // Its own cave there: half its width and height, how far its
                        // middle is over the rails and to a side, how far its floor is
                        // under them; and the room pieces and view chambers within reach
                        // of its middle, each with how far its floor is under the rails.
                        let own: Vec<String> = three
                            .iter()
                            .map(|&i| {
                                let off = s.centre[i] - s.pts[i];
                                format!(
                                    "{:.1} x {:.1}, {:+.1} up, {:+.1} aside, floor {:.1} under",
                                    s.across[i],
                                    s.up[i],
                                    off.y,
                                    off.dot(s.lat[i]),
                                    s.up[i] - off.y
                                )
                            })
                            .collect();
                        let rooms: Vec<String> = g
                            .chambers
                            .iter()
                            .filter_map(|c| {
                                let ab = c.b - c.a;
                                let t = ((mid - c.a).dot(ab) / ab.length_squared().max(1e-9))
                                    .clamp(0.0, 1.0);
                                let m = c.a + ab * t;
                                let d = (mid.x - m.x).hypot(mid.z - m.z);
                                (d < c.radius + 4.0 && (mid.y - m.y).abs() < 30.0).then(|| {
                                    format!(
                                        "{} {:.0} m off, radius {:.0}, floor {:.1} under",
                                        if c.room { "room" } else { "view" },
                                        d,
                                        c.radius,
                                        mid.y - (m.y - c.radius * c.tall)
                                    )
                                })
                            })
                            .take(4)
                            .collect();
                        eprintln!(
                            "      its own cave: {}; {} m long; near its middle: {}",
                            own.join(" | "),
                            (s.pts.len() - 1) as f64 * STEP,
                            if rooms.is_empty() {
                                "no room".to_string()
                            } else {
                                rooms.join(", ")
                            }
                        );
                        // Every 6 m along it: the track's bank, how far the rock is to
                        // the left and to the right at the arm's height (level, to
                        // 20 m), and whose air it is 7 m out on each side.
                        let mut m = h.s0;
                        while m <= h.s1 {
                            let f = s.frame_banked(m);
                            let from = f.pos - DVec3::Y * 0.4;
                            let level = DVec3::new(f.right.x, 0.0, f.right.z).normalize();
                            let wall = |dir: DVec3| match g.free(from, dir, 20.0) {
                                Some(d) => format!("{d:.1}"),
                                None => "none".to_string(),
                            };
                            eprintln!(
                                "      at {m:.0} m, banked {:.0}: rock left {}, right {}; left: {}; right: {}",
                                f.up.y.clamp(-1.0, 1.0).acos().to_degrees(),
                                wall(-level),
                                wall(level),
                                g.whose(from - level * 7.0).join(", "),
                                g.whose(from + level * 7.0).join(", ")
                            );
                            m += 6.0;
                        }
                        eprintln!(
                            "      open {:?}, banks {}, gap {:.1}, floor {:?}, wall {:?}, column {:?}, half {}, bow {:.2}",
                            site.open, site.banks, site.gap, site.floor, site.wall, site.column, site.half, site.bow
                        );
                        for (kind, sound, clear) in &why.kinds {
                            eprintln!("      {kind:?}: stands {sound}, clear {clear}");
                        }
                        for (kind, hit) in &why.spans {
                            eprintln!("      {kind:?} as one run: in the way of {hit:?}");
                        }
                    }
                }
            }
        }
        beams.extend(g.timber(s.key, &held));
    }
    minecart_gen::replay::paint_timber(&beams)
}

/// A track that comes back over itself, by hand, before the network has any (`--demo
/// spiral`, `--demo funnel` or `--demo lap`), in rock with no hollows: the well it goes
/// round, from the cart and from the middle of the well, with the timber that holds it.
/// A spiral and a funnel are drawn from the same places: on the first lap and on the
/// second looking across the shaft, and on the third looking up it. `numbers`: only what
/// holds the track, no pictures.
fn demo_round(out: &str, what: &str, q: &GrowParams, numbers: bool, looks: &[f64]) {
    let seed = 33;
    let hollows = Hollows::new(
        seed,
        HollowParams {
            amount: 0.0,
            amount_spread: 0.0,
            site_fill: 0.0,
            thin_least: 0.0,
            tall: 0.0,
            wide: 0.0,
            spread: 0.0,
            ..HollowParams::some()
        },
    );
    let region = hollows.region(DVec3::splat(-700.0), DVec3::splat(700.0));
    let q = GrowParams {
        zone_share: 0.0,
        system: 0.0,
        view_chance: 0.0,
        // A lap that tightens has its well only with the dial on.
        tight: if what == "tight" { 21.0 } else { q.tight },
        ..*q
    };
    let node = DVec3::new(0.0, -300.0, 0.0);
    let coil = std::f64::consts::TAU * 12.0 / 0.995;
    // The line into the node, and the long link out of it. Each view: a name, how far
    // along the link the cart is, and how far it looks to its right and down (degrees).
    let way_in: Vec<DVec3> = (0..=30)
        .rev()
        .map(|i| {
            let s = i as f64 * STEP;
            node - DVec3::X * (s * 0.995) + DVec3::Y * (s * 0.0995)
        })
        .collect();
    type Shot = (&'static str, f64, f64, f64);
    // The same places on any track that goes round a shaft, by how far it has turned.
    let laps = |link: &[DVec3]| -> Vec<Shot> {
        let (one, two, three) = (
            at_turns(link, 0.3),
            at_turns(link, 1.5),
            at_turns(link, 2.3),
        );
        vec![
            ("coming_in", 12.0, 0.0, 0.0),
            ("lap1_ahead", one, 0.0, 0.0),
            ("lap1_across", one, 65.0, 22.0),
            ("lap2_ahead", two, 0.0, 0.0),
            ("lap2_across", two, 65.0, 5.0),
            ("lap3_up", three, 70.0, -30.0),
        ]
    };
    let (link, views): (Vec<DVec3>, Vec<Shot>) = match what {
        "spiral" => {
            let pts = turtle(node, &[(30.0, 0.0), (3.5 * coil, 12.0), (60.0, 0.0)]);
            let views = laps(&pts);
            (pts, views)
        }
        "lap" => (
            turtle(
                node,
                &[
                    (30.0, 0.0),
                    (0.5 * coil, 12.0),
                    (60.0, 0.0),
                    (0.5 * coil, 12.0),
                    (160.0, 0.0),
                ],
            ),
            vec![
                ("at_the_node", 0.0, 0.0, 0.0),
                ("at_the_node_across", 3.0, 55.0, 20.0),
                ("first_turn", 30.0 + 0.25 * coil, 0.0, 0.0),
                ("far_leg", 30.0 + 0.5 * coil + 15.0, 0.0, 0.0),
                ("far_leg_across", 30.0 + 0.5 * coil + 15.0, 70.0, 0.0),
                ("under_the_way_in", 30.0 + coil + 75.0, 0.0, 0.0),
            ],
        ),
        "funnel" => {
            // 30 m in, two and a half turns from 16.5 m, each 3.3 m tighter, 60 m out.
            let mut pts = turtle(node, &[(30.0, 0.0)]);
            let top = *pts.last().unwrap();
            pts.extend(tightening(top, 16.5, 3.3, 2.5).into_iter().skip(1));
            let (a, b) = (pts[pts.len() - 2], pts[pts.len() - 1]);
            let way = (b - a).normalize();
            pts.extend((1..=20).map(|k| b + way * (k as f64 * STEP)));
            let views = laps(&pts);
            (pts, views)
        }
        "tight" => {
            // The lattice's oval with hairpins of two sizes (`lattice::LAP_TIGHT`): 36 m
            // in, a half turn of 16.5 m, 40 m back, a half turn of 10 m, and out again
            // 13 m to the inside of the way in.
            let half = |r: f64| std::f64::consts::PI * r / 0.995;
            let (wide, tight) = (half(16.5), half(10.0));
            let down = 36.0 + wide + 40.0 + tight;
            (
                turtle(
                    node,
                    &[
                        (36.0, 0.0),
                        (wide, 16.5),
                        (40.0, 0.0),
                        (tight, 10.0),
                        (150.0, 0.0),
                    ],
                ),
                vec![
                    ("at_the_node", 3.0, 0.0, 0.0),
                    ("at_the_node_across", 9.0, 60.0, 25.0),
                    ("wide_turn", 36.0 + 0.5 * wide, 0.0, 0.0),
                    ("far_leg_across", 36.0 + wide + 20.0, 70.0, 10.0),
                    ("tight_turn", 36.0 + wide + 40.0 + 0.4 * tight, 0.0, 0.0),
                    ("coming_down", down + 14.0, 0.0, 0.0),
                    ("coming_down_up", down + 30.0, -65.0, -35.0),
                ],
            )
        }
        other => panic!("--demo spiral, funnel, lap or tight, not {other}"),
    };
    let (up, here, down) = ([0, 1, 0], [0, 0, 0], [0, -2, 0]);
    // Banked as real track is: for 20 m/s, 15 degrees left to lean against.
    let ups = lean(&link, 20.0, 15.0);
    let strands = vec![
        Strand::new(seed, &q, &region, (up, here), way_in),
        Strand::new(seed, &q, &region, (here, down), link.clone()).banked(ups.clone()),
    ];
    let g = Grown::new(seed, q, region, strands);
    for w in &g.wells {
        eprintln!(
            "a well {:.0} m long, {:.1} m to its wall, {:.0} m from roof to floor",
            w.a.distance(w.b) + 2.0 * w.radius,
            w.radius,
            2.0 * w.half
        );
    }
    let seen = Seen {
        rock: Rock(&g),
        look: DensityField::empty(seed, DensityParams::default()),
    };
    let wood = timber(&g, &[(up, here), (here, down)], &[]);
    if numbers {
        return;
    }
    let (w, h) = (800, 450);
    // `--look <metres>,..`: only those places along the link.
    if !looks.is_empty() {
        look_shots(
            &g,
            &seen,
            (&link, &ups),
            &wood,
            looks,
            &format!("{out}/{what}"),
        );
        return;
    }
    for (name, along, right, down) in views {
        let i = ((along / STEP) as usize).min(link.len() - 2);
        // The rider's eye leans with the cart.
        let eye = link[i] + ups[i] * 1.7;
        let way = (link[i + 1] - link[i]).normalize();
        let side = DVec3::new(-way.z, 0.0, way.x).normalize();
        let level = (way * right.to_radians().cos() + side * right.to_radians().sin()).normalize();
        let ahead =
            (level * down.to_radians().cos() - DVec3::Y * down.to_radians().sin()).normalize();
        let mut paint = rails(&g, eye, 200.0);
        paint.extend(wood.iter().copied());
        let px = snapshot_field(&seen, CELL, MeshStyle::Lattice, eye, ahead, &paint, (w, h));
        write_lit(&format!("{out}/{what}_{name}.png"), &px, w, h);
        eprintln!("{what}_{name}.png: {along:.0} m along the link");
    }
    // From the middle of the well, where no cart is: the whole of it at a look, at three
    // heights and looking three ways.
    if let Some(well) = g.wells.first() {
        let mid = 0.5 * (well.a + well.b);
        let shots = [
            ("high", well.half - 6.0, 0.0, 20.0),
            ("middle", 0.0, 120.0, 5.0),
            ("low", 4.0 - well.half, 240.0, -25.0),
        ];
        for (name, lift, turn, down) in shots {
            let eye = mid + DVec3::Y * lift;
            let (turn, down): (f64, f64) = (f64::to_radians(turn), f64::to_radians(down));
            let ahead = DVec3::new(
                turn.cos() * down.cos(),
                -down.sin(),
                turn.sin() * down.cos(),
            );
            let mut paint = rails(&g, eye, 200.0);
            paint.extend(wood.iter().copied());
            let px = snapshot_field(&seen, CELL, MeshStyle::Lattice, eye, ahead, &paint, (w, h));
            write_lit(
                &format!("{out}/{what}_from_the_middle_{name}.png"),
                &px,
                w,
                h,
            );
            eprintln!("{what}_from_the_middle_{name}.png");
        }
    }
}

/// A flyover by hand, before the network has any (`--demo flyover`): two lines cross at a
/// node in cavey rock, one `over` metres above the other, and the cart looks at it from
/// both. Rock with no hollows, every track with a cave of its own. `numbers`: only what
/// holds the tracks, no pictures.
fn demo_flyover(out: &str, over: f64, q: &GrowParams, numbers: bool) {
    let seed = 31;
    let hollows = Hollows::new(
        seed,
        HollowParams {
            amount: 0.0,
            amount_spread: 0.0,
            site_fill: 0.0,
            thin_least: 0.0,
            tall: 0.0,
            wide: 0.0,
            spread: 0.0,
            ..HollowParams::some()
        },
    );
    let region = hollows.region(DVec3::splat(-700.0), DVec3::splat(700.0));
    // A negative `over`: the same in solid rock, where only the crossing has a room.
    let (over, name) = (over.abs(), if over < 0.0 { "rock" } else { "flyover" });
    let q = GrowParams {
        zone_share: if name == "rock" { 0.0 } else { 1.0 },
        zone_open: 0.5,
        system: 0.0,
        view_chance: 0.0,
        ..*q
    };
    // Falling 6 degrees through `pass`, 150 m either side of it.
    let line = |pass: DVec3, dir: DVec3, from: f64, to: f64| -> Vec<DVec3> {
        let n = ((to - from) / STEP) as usize;
        (0..=n)
            .map(|i| {
                let s = from + i as f64 * STEP;
                pass + dir * (s * 0.9945) - DVec3::Y * (s * 0.1045)
            })
            .collect()
    };
    let node = [9, 0, 9];
    let top = DVec3::new(0.0, -300.0 + 0.5 * over, 0.0);
    let low = DVec3::new(0.0, -300.0 - 0.5 * over, 0.0);
    let strands = vec![
        Strand::new(
            seed,
            &q,
            &region,
            ([0, 0, 0], node),
            line(top, DVec3::X, -150.0, 0.0),
        ),
        Strand::new(
            seed,
            &q,
            &region,
            (node, [1, 0, 0]),
            line(top, DVec3::X, 0.0, 150.0),
        ),
        Strand::new(
            seed,
            &q,
            &region,
            ([2, 0, 0], node),
            line(low, DVec3::Z, -150.0, 0.0),
        ),
        Strand::new(
            seed,
            &q,
            &region,
            (node, [3, 0, 0]),
            line(low, DVec3::Z, 0.0, 150.0),
        ),
    ];
    let g = Grown::new(seed, q, region, strands);
    let seen = Seen {
        rock: Rock(&g),
        look: DensityField::empty(seed, DensityParams::default()),
    };
    let shots = [
        ("over_far", top, DVec3::X, 34.0),
        ("over_near", top, DVec3::X, 12.0),
        ("under_far", low, DVec3::Z, 34.0),
        ("under_near", low, DVec3::Z, 12.0),
    ];
    let keys: Vec<(Cell, Cell)> = g.strands.iter().map(|s| s.key).collect();
    let wood = timber(&g, &keys, &[]);
    if numbers {
        return;
    }
    for (shot, pass, dir, back) in shots {
        let at = pass - dir * (back * 0.9945) + DVec3::Y * (back * 0.1045);
        let eye = at + DVec3::Y * 1.7;
        let ahead = (dir * 0.9945 - DVec3::Y * 0.1045).normalize();
        let mut paint = rails(&g, eye, 200.0);
        paint.extend(wood.iter().copied());
        let (w, h) = (800, 450);
        let px = snapshot_field(&seen, CELL, MeshStyle::Lattice, eye, ahead, &paint, (w, h));
        write_lit(&format!("{out}/{name}_{shot}.png"), &px, w, h);
        eprintln!("{name}_{shot}.png: {back} m before the crossing");
    }
}

/// "Bridge or trestle", by hand (`--demo-over <metres>`): a straight track over a hollow
/// about that far across with its floor 10 m under the rails, in rock with no other
/// hollows, held under each of the three rules there are: a trestle wherever one stands
/// (`trestle`), whichever needs the least timber between two banks and a trestle in a hall
/// too long for one bridge (`least`, as built), bridges wherever a chain with them needs
/// less (`bridges`). Each from beside the track, from near one bank, from the floor and as
/// the cart comes to it. `numbers`: only what holds the track.
fn demo_over(out: &str, across: f64, q: &GrowParams, numbers: bool) {
    let seed = 35;
    let hollows = Hollows::new(
        seed,
        HollowParams {
            amount: 0.0,
            amount_spread: 0.0,
            site_fill: 0.0,
            thin_least: 0.0,
            tall: 0.0,
            wide: 0.0,
            spread: 0.0,
            ..HollowParams::some()
        },
    );
    let mut region = hollows.region(DVec3::splat(-700.0), DVec3::splat(700.0));
    // The hollow: one lobe lying across the track, with a level floor.
    let mid = DVec3::new(0.0, -300.0, 0.0);
    let centre = mid - DVec3::Y * 3.0;
    let radii = DVec3::new(0.5 * across, 16.0, 55.0);
    region.sites.push(Site {
        id: 1,
        cell: [0, 0, 0],
        lobes: vec![Lobe { centre, radii }],
        floor: mid.y - 10.0,
        lo: centre - radii - DVec3::splat(8.0),
        hi: centre + radii + DVec3::splat(8.0),
    });
    // Falling 6 degrees along +X through the hollow's middle.
    let (level, fall) = (0.9945, 0.1045);
    let reach = 0.5 * across + 110.0;
    let n = (2.0 * reach / STEP) as usize;
    let pts: Vec<DVec3> = (0..=n)
        .map(|i| {
            let s = i as f64 * STEP - reach;
            mid + DVec3::X * (s * level) - DVec3::Y * (s * fall)
        })
        .collect();
    let key: (Cell, Cell) = ([0, 0, 0], [1, 0, 0]);
    let rules = [
        ("trestle", true, false),
        ("least", false, false),
        ("bridges", false, true),
    ];
    for (rule, trestle_first, bridge_over) in rules {
        let q = GrowParams {
            zone_share: 0.0,
            system: 0.0,
            view_chance: 0.0,
            trestle_first,
            bridge_over,
            ..*q
        };
        let strands = vec![Strand::new(seed, &q, &region, key, pts.clone())];
        let g = Grown::new(seed, q, region.clone(), strands);
        eprintln!("--- over {across:.0} m, rule {rule}:");
        let wood = timber(&g, &[key], &[]);
        if numbers {
            continue;
        }
        let seen = Seen {
            rock: Rock(&g),
            look: DensityField::empty(seed, DensityParams::default()),
        };
        // The cart's eye 22 m before the hollow's middle line meets its bank.
        let before = ((reach - 0.5 * across - 22.0) / STEP) as usize;
        let cart = pts[before] + DVec3::Y * 1.7;
        let shots = [
            (
                "side",
                mid + DVec3::new(0.0, -1.0, -0.8 * across),
                mid - DVec3::Y * 4.0,
            ),
            (
                "oblique",
                mid + DVec3::new(-0.35 * across, -2.5, -15.0),
                mid + DVec3::new(0.2 * across, -5.0, 0.0),
            ),
            (
                "floor",
                mid + DVec3::new(-0.25 * across, -8.4, -11.0),
                mid + DVec3::new(0.1 * across, -1.5, 0.0),
            ),
            ("coming", cart, cart + DVec3::X * level - DVec3::Y * fall),
        ];
        let (w, h) = (800, 450);
        for (name, eye, to) in shots {
            if g.sd(eye).0 > 0.0 {
                eprintln!("{name}: the eye would be in rock, left out");
                continue;
            }
            let ahead = (to - eye).normalize();
            let mut paint = rails(&g, eye, 200.0);
            paint.extend(wood.iter().copied());
            let px = snapshot_field(&seen, CELL, MeshStyle::Lattice, eye, ahead, &paint, (w, h));
            let file = format!("{out}/over{across:.0}_{rule}_{name}.png");
            write_lit(&file, &px, w, h);
            eprintln!("{file}");
        }
    }
}

fn starts(world: &World, n: usize, rng: &mut Rng) -> Vec<Cell> {
    let mut ids: Vec<Cell> = world
        .web
        .nodes
        .values()
        .filter(|node| {
            node.p.x.abs() < 500.0
                && node.p.z.abs() < 500.0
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

fn main() {
    let (mut seed, mut seeds, mut n_rides, mut km) = (1u64, 1u64, 12usize, 3.0);
    let mut top = 350.0f64;
    let mut out = String::from("screenshots/w2/grown");
    let mut only: Option<String> = None;
    let (mut numbers, mut tune) = (false, String::new());
    let mut held = false;
    let mut demo: Option<f64> = None;
    let mut demo_over_m: Option<f64> = None;
    let mut demo_what: Option<String> = None;
    let mut looks: Vec<f64> = Vec::new();
    let mut long: Option<Cell> = None;
    let mut one_link: Option<(Cell, Cell)> = None;
    let (mut view_rides, mut n_cost, mut n_views) = (2usize, 36usize, 10usize);
    let mut n_sight = 12usize;
    let v: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < v.len() {
        let next = v.get(i + 1).cloned().unwrap_or_default();
        match v[i].as_str() {
            "--seed" => seed = next.parse().expect("--seed <n>"),
            "--seeds" => seeds = next.parse().expect("--seeds <n>"),
            "--rides" => n_rides = next.parse().expect("--rides <n>"),
            "--km" => km = next.parse().expect("--km <n>"),
            "--top" => top = next.parse().expect("--top <metres down>"),
            "--out" => out = next,
            "--look" => {
                looks = next
                    .split(',')
                    .map(|m| m.parse().expect("--look <metres>,.."))
                    .collect()
            }
            "--only" => only = Some(next),
            "--tune" => tune = next,
            "--view-rides" => view_rides = next.parse().expect("--view-rides <n>"),
            "--cost" => n_cost = next.parse().expect("--cost <n>"),
            "--sight" => n_sight = next.parse().expect("--sight <n>"),
            "--views" => n_views = next.parse().expect("--views <n>"),
            "--demo-flyover" => demo = Some(next.parse().expect("--demo-flyover <metres>")),
            "--demo-over" => demo_over_m = Some(next.parse().expect("--demo-over <metres>")),
            "--demo" => demo_what = Some(next),
            "--long" => {
                let c: Vec<i64> = next
                    .split(',')
                    .map(|x| x.parse().expect("--long x,layer,z"))
                    .collect();
                long = Some([c[0], c[1], c[2]]);
            }
            "--link" => {
                let c: Vec<i64> = next
                    .split([',', ':'])
                    .map(|x| x.parse().expect("--link x,layer,z:x,layer,z"))
                    .collect();
                one_link = Some(([c[0], c[1], c[2]], [c[3], c[4], c[5]]));
            }
            "--numbers" => {
                numbers = true;
                i += 1;
                continue;
            }
            "--held" => {
                held = true;
                i += 1;
                continue;
            }
            other => panic!("unknown argument {other}"),
        }
        i += 2;
    }
    std::fs::create_dir_all(&out).unwrap();
    let mut roam_params = RoamParams {
        real: true,
        radius: 8.0,
        ..RoamParams::default()
    };
    let mut tuned = GrowParams::default();
    let mut rock = HollowParams::some();
    for kv in tune.split(',').filter(|s| !s.is_empty()) {
        let (k, v) = kv.split_once('=').expect("--tune key=value,...");
        let v: f64 = v.parse().expect("--tune key=number");
        match k {
            "radius" => roam_params.radius = v,
            "cell" => roam_params.cell = v,
            "layer" => roam_params.layer = v,
            "fall0" => roam_params.fall.0 = v,
            "fall1" => roam_params.fall.1 = v,
            "long" => roam_params.long = v,
            "second" => roam_params.second_out = v,
            "air" => roam_params.air_nodes = v,
            "rocknodes" => roam_params.rock_nodes = v,
            "apart" => roam_params.apart = v,
            "in" => roam_params.most_in = v as usize,
            "lattice" => roam_params.lattice = v != 0.0,
            "quad" => roam_params.lat.quad = v,
            "len" => roam_params.lat.len = v,
            "lsecond" => roam_params.lat.second = v,
            "llong" => roam_params.lat.long = v,
            "lspiral" => roam_params.lat.long_mix.0 = v,
            "lswitch" => roam_params.lat.long_mix.1 = v,
            "lback" => roam_params.lat.back = v,
            "lfly" => roam_params.lat.fly = v,
            "lcross" => roam_params.lat.cross = v,
            "lover" => roam_params.lat.over = v,
            "swing" => roam_params.lat.swing = v,
            "swingscale" => roam_params.lat.swing_scale = v,
            "swingdeep" => roam_params.lat.swing_deep = v,
            "jitter" => roam_params.lat.jitter = v,
            "warp" => roam_params.lat.warp = v,
            "warpscale" => roam_params.lat.warp_scale = v,
            "heave" => roam_params.lat.heave = v,
            "nudge" => roam_params.lat.nudge = v,
            "seek" => roam_params.lat.seek = v as u32,
            "lradius" => roam_params.lat.radius = v,
            "lzone" => roam_params.lat.zone = v,
            "margin" => roam_params.lat.margin = v,
            "sweep" => roam_params.lat.sweep = v,
            "lroam" => roam_params.lat.roam = v != 0.0,
            "near" => tuned.near = v,
            "swell" => tuned.swell = v,
            "sreach" => tuned.swell_reach = v,
            "drift" => tuned.drift_under = v,
            "zone" => tuned.zone_share = v,
            "zopen" => tuned.zone_open = v,
            "wave" => tuned.zone_wave = v,
            "bore" => tuned.bore = v,
            "most" => tuned.most = v,
            "taper" => tuned.taper = v,
            "view" => tuned.view = v,
            "chance" => tuned.view_chance = v,
            "rough" => tuned.rough = v,
            "cavern" => tuned.cavern.0 = v,
            "cwide" => tuned.cavern.1 = v,
            "chasm" => tuned.chasm.0 = v,
            "deep" => tuned.chasm.1 = v,
            "spread" => tuned.spread_share = v,
            "flat" => tuned.flat_share = v,
            "pillars" => tuned.pillars = v,
            "foot" => tuned.foot = v,
            "system" => tuned.system = v,
            "deeper" => tuned.system_in = v,
            "room" => tuned.room = v,
            "reach" => tuned.room_reach = v,
            "between" => tuned.between = v,
            "well" => tuned.well = v,
            "bridgeover" => tuned.bridge_over = v > 0.5,
            "trestlefirst" => tuned.trestle_first = v > 0.5,
            "roof" => tuned.roof = v,
            "wellshell" => tuned.well_shell = v,
            "landing" => tuned.landing = v,
            "lslip" => roam_params.lat.slip = v,
            "lhold" => roam_params.lat.hold = v > 0.5,
            // Junction headings turned by a draw, degrees (with `lhold=1,nudge=45`).
            "lturn" => roam_params.lat.turn = v,
            "lsides" => roam_params.lat.sides = v > 0.5,
            // Laps of two hairpin sizes, and their wells with them.
            "ltight" => {
                if v > 0.5 {
                    [roam_params.lat.lap_switchback, roam_params.lat.lap_oval] =
                        minecart_gen::lattice::LAP_TIGHT;
                    tuned.tight = 21.0;
                }
            }
            "tight" => tuned.tight = v,
            "tall" => rock.tall = v,
            "wide" => rock.wide = v,
            other => panic!("--tune: unknown key {other}"),
        }
    }
    if let Some(over) = demo {
        demo_flyover(&out, over, &tuned, numbers);
        return;
    }
    if let Some(across) = demo_over_m {
        demo_over(&out, across, &tuned, numbers);
        return;
    }
    if let Some(what) = demo_what {
        demo_round(&out, &what, &tuned, numbers, &looks);
        return;
    }
    let variants = [
        Variant {
            name: "none",
            title: "A: nothing grown",
            what: "The first layer's hollows and the tracks alone: a track is in a hollow only where it happens to pass through one, and in a mined drift everywhere else.",
            grow: GrowParams::none(),
            rock,
        },
        Variant {
            name: "fewer",
            title: "B: fewer caves",
            what: "A track has a cave of its own where it runs through one of the first layer's systems of hollows, the systems counted narrowly.",
            grow: GrowParams {
                system_in: tuned.system_in + 0.15,
                ..tuned
            },
            rock,
        },
        Variant {
            name: "grown",
            title: "C: as set",
            what: "The same, the systems counted as set.",
            grow: tuned,
            rock,
        },
        Variant {
            name: "more",
            title: "D: more caves",
            what: "The same, the systems counted widely.",
            grow: GrowParams {
                system_in: tuned.system_in - 0.15,
                ..tuned
            },
            rock,
        },
    ];
    let chosen: Vec<(usize, &Variant)> = variants
        .iter()
        .enumerate()
        .filter(|(_, v)| {
            only.as_ref()
                .is_none_or(|o| o.split(',').any(|n| n == v.name))
        })
        .collect();
    // The piece of world the rides stay in. They begin within 120 m under its top.
    let (lo, hi) = (
        DVec3::new(-2000.0, -top - 160.0 * km - 120.0, -2000.0),
        DVec3::new(2000.0, -top, 2000.0),
    );
    if let Some(key) = one_link {
        let (vi, var) = chosen[0];
        let roam = Roam::new(seed, roam_params, Hollows::new(seed, var.rock));
        let world = World::new(roam, lo, hi);
        link_views(&world, vi, &var.grow, key, &looks, &out);
        return;
    }
    if let Some(cell) = long {
        let (vi, var) = chosen[0];
        let roam = Roam::new(seed, roam_params, Hollows::new(seed, var.rock));
        long_views(
            &World::new(roam, lo, hi),
            vi,
            &var.grow,
            cell,
            &out,
            !numbers,
        );
        return;
    }
    let t0 = Instant::now();
    let mut tallies: Vec<Tally> = vec![Tally::default(); variants.len()];
    let mut pictures: Vec<(usize, Vec<(String, String)>)> = Vec::new();
    for s in seed..seed + seeds {
        // One world a kind of rock.
        let mut worlds: Vec<(HollowParams, World)> = Vec::new();
        for (vi, var) in &chosen {
            if !worlds.iter().any(|w| w.0 == var.rock) {
                let w = World::new(Roam::new(s, roam_params, Hollows::new(s, var.rock)), lo, hi);
                let inside: Vec<_> = w.web.nodes.values().filter(|n| w.inside(n.p)).collect();
                let outs: usize = inside
                    .iter()
                    .map(|n| w.web.outs.get(&n.cell).map_or(0, Vec::len))
                    .sum();
                let vol = (hi - lo).x * (hi - lo).y * (hi - lo).z;
                eprintln!(
                    "seed {s}: {} nodes in {:.0} s; in the box a node every {:.0} m cubed ({:.0} a cubic km), {:.2} links out a node",
                    w.web.nodes.len(),
                    t0.elapsed().as_secs_f64(),
                    (vol / inside.len().max(1) as f64).cbrt(),
                    inside.len() as f64 / (vol / 1e9),
                    outs as f64 / inside.len().max(1) as f64
                );
                worlds.push((var.rock, w));
            }
            let world = &worlds.iter().find(|w| w.0 == var.rock).unwrap().1;
            let mut rng = Rng::new(s, 7, 7);
            let st = starts(world, n_rides, &mut rng);
            let rides: Vec<Ride> = rows(st.len(), |i| {
                let mut rng = Rng::new(s, i as u64, 8);
                ride(world, st[i], km * 1000.0, &mut rng)
            });
            let per = rows(rides.len(), |i| {
                along(world, *vi, &var.grow, &rides[i], held)
            });
            for n in world.web.nodes.values().filter(|n| world.inside(n.p)) {
                tallies[*vi].nodes[0] += 1;
                tallies[*vi].nodes[1] += !world.web.ins.contains_key(&n.cell) as usize;
                tallies[*vi].nodes[2] += !world.web.outs.contains_key(&n.cell) as usize;
                let kind = match world.web.kind(n.cell) {
                    NodeKind::Waypoint => 0,
                    NodeKind::Split => 1,
                    NodeKind::Merge => 2,
                    NodeKind::MergeSplit => 3,
                    NodeKind::Crossing => 4,
                    NodeKind::Start | NodeKind::End => 5,
                    NodeKind::Flyover => 6,
                };
                tallies[*vi].kinds[kind] += 1;
            }
            tallies[*vi].volume += (hi - lo).x * (hi - lo).y * (hi - lo).z;
            let mut unrolled = Vec::new();
            for (t, made) in per {
                tallies[*vi].merge(t);
                unrolled.push(made);
            }
            eprintln!(
                "seed {s} {}: rides in {:.0} s",
                var.name,
                t0.elapsed().as_secs_f64()
            );
            {
                let lands = world.lands.lock().unwrap();
                let asked = lands.keys().filter(|k| k.0 == *vi).count();
                let yes = lands.iter().filter(|(k, v)| k.0 == *vi && **v).count();
                println!(
                    "seed {s} {}: {yes} of {asked} junctions near the rides stand on a landing",
                    var.name
                );
            }
            for r in rides.iter().take(view_rides) {
                sights(world, *vi, &var.grow, r, 1500.0, &mut tallies[*vi]);
            }
            if view_rides > 0 {
                eprintln!(
                    "seed {s} {}: sights in {:.0} s",
                    var.name,
                    t0.elapsed().as_secs_f64()
                );
            }
            if n_cost + n_sight > 0 {
                // Places spread over all the rides.
                for (n, r) in rides.iter().enumerate() {
                    let places = n_cost / rides.len() + (n < n_cost % rides.len()) as usize;
                    let got = cost(world, *vi, &var.grow, r, places, 60.0);
                    tallies[*vi].tris.extend(got);
                }
                for (n, r) in rides.iter().enumerate() {
                    let places = n_sight / rides.len() + (n < n_sight % rides.len()) as usize;
                    let got = in_view(world, *vi, &var.grow, r, places);
                    tallies[*vi].in_view.extend(got);
                }
                eprintln!(
                    "seed {s} {}: cost in {:.0} s",
                    var.name,
                    t0.elapsed().as_secs_f64()
                );
            }
            if s == seed {
                paths(&out, var.name, world, &rides);
            }
            if !numbers && s == seed {
                strips(&out, var.name, &unrolled);
                // The maps round a place a kilometre into the first ride.
                let l = world.laid(rides[0].path[(rides[0].path.len() / 3).max(1)]);
                maps(
                    world,
                    *vi,
                    &var.grow,
                    l.pts[l.pts.len() / 2],
                    &out,
                    var.name,
                );
                eprintln!(
                    "seed {s} {}: maps in {:.0} s",
                    var.name,
                    t0.elapsed().as_secs_f64()
                );
                if n_views > 0 && var.name != "none" {
                    let shown = views(world, *vi, &var.grow, &rides[0], n_views, &out, var.name);
                    pictures.push((*vi, shown));
                    eprintln!(
                        "seed {s} {}: views in {:.0} s",
                        var.name,
                        t0.elapsed().as_secs_f64()
                    );
                }
            }
        }
    }

    // The table.
    let mut table: Vec<(String, Vec<String>)> = Vec::new();
    let mut row = |name: &str, f: &dyn Fn(&mut Tally) -> String| {
        let cells = chosen
            .iter()
            .map(|(vi, _)| f(&mut tallies.clone()[*vi]))
            .collect();
        table.push((name.to_string(), cells));
    };
    let share = |x: f64, t: &Tally| format!("{:.1} %", 100.0 * x / t.metres.max(1.0));
    row(
        "**Of a ride, not in a mined drift** (in a natural bore, a grown cave or a hollow)",
        &|t| format!("**{}**", share(t.metres - t.made[0], t)),
    );
    row("in a mined drift", &|t| share(t.made[0], t));
    row(
        "in a natural bore (a cave of the track's own, little wider than the cut)",
        &|t| share(t.made[1], t),
    );
    row("in a cave grown round the track", &|t| share(t.made[2], t));
    row(
        "that cave as a passage / a cavern (18 m wide or more, half again as wide as tall) / a chasm (18 m tall or more, half again as tall as wide)",
        &|t| {
            format!(
                "{} / {} / {}",
                share(t.shapes[0], t),
                share(t.shapes[1], t),
                share(t.shapes[2], t)
            )
        },
    );
    row(
        "in a hollow of the first layer: cave / cavern / chasm / big cavern",
        &|t| {
            format!(
                "{:.1} / {:.1} / {:.1} / {:.1} %",
                100.0 * t.made[3] / t.metres.max(1.0),
                100.0 * t.made[4] / t.metres.max(1.0),
                100.0 * t.made[5] / t.metres.max(1.0),
                100.0 * t.made[6] / t.metres.max(1.0)
            )
        },
    );
    row(
        "A natural stretch: median, 1 in 4 over, 1 in 10 over, longest, m",
        &|t| {
            t.natural.sort_by(f64::total_cmp);
            format!(
                "{:.0}, {:.0}, {:.0}, {:.0}",
                pct(&t.natural, 0.5),
                pct(&t.natural, 0.75),
                pct(&t.natural, 0.9),
                pct(&t.natural, 1.0)
            )
        },
    );
    row(
        "A mined drift: median, 1 in 4 over, 1 in 10 over, longest, m",
        &|t| {
            t.drifts.sort_by(f64::total_cmp);
            format!(
                "{:.0}, {:.0}, {:.0}, {:.0}",
                pct(&t.drifts, 0.5),
                pct(&t.drifts, 0.75),
                pct(&t.drifts, 0.9),
                pct(&t.drifts, 1.0)
            )
        },
    );
    for (k, reach) in [(0usize, 16), (1, 20)] {
        row(
            &format!("**What holds the track, a trestle reaching {reach} m**: the drift's floor / the ground / a trestle / a wall / a bridge / nothing in reach (piers)"),
            &|t| {
                let h = t.holds[k];
                let m = t.metres.max(1.0) / 100.0;
                format!(
                    "{:.1} / {:.1} / {:.1} / {:.1} / {:.1} / **{:.2}** %",
                    h[0] / m,
                    h[1] / m,
                    h[2] / m,
                    h[3] / m,
                    h[4] / m,
                    h[5] / m
                )
            },
        );
    }
    row(
        "A stretch with nothing in reach (16 m trestle): how many a km, longest, m",
        &|t| {
            t.piers.sort_by(f64::total_cmp);
            format!(
                "{:.2}, {:.0}",
                t.piers.len() as f64 / (t.metres / 1000.0).max(1e-9),
                pct(&t.piers, 1.0)
            )
        },
    );
    if held {
        row(
            "**By the supports themselves, built**: rock under the rails in a drift / rock under the rails in the open / a cut ledge / a half shelf / timber from the wall / a trestle / a bridge / a rock pier / nothing",
            &|t| {
                let m = t.on.iter().sum::<f64>().max(1.0) / 100.0;
                let o = t.on;
                format!(
                    "{:.1} / {:.1} / {:.1} / {:.1} / {:.1} / {:.1} / {:.1} / {:.1} / **{:.2}** %",
                    o[0] / m,
                    o[1] / m,
                    o[2] / m,
                    o[3] / m,
                    o[4] / m,
                    o[5] / m,
                    o[6] / m,
                    o[7] / m,
                    o[8] / m
                )
            },
        );
        row(
            "A stretch nothing holds: how many a km, the longest, m; of them under a bridge with an end on no rock: how many, metres",
            &|t| {
                let km = (t.on.iter().sum::<f64>() / 1000.0).max(1e-9);
                t.bare.sort_by(f64::total_cmp);
                format!(
                    "{:.2}, {:.0}; {}, {:.0}",
                    t.bare.len() as f64 / km,
                    pct(&t.bare, 1.0),
                    t.loose.len(),
                    t.loose.iter().sum::<f64>()
                )
            },
        );
        row(
            "Supports and bridges of timber a km (each one a hand-over); those under 8 m long, a km; metres of timber a km",
            &|t| {
                let km = (t.on.iter().sum::<f64>() / 1000.0).max(1e-9);
                format!(
                    "{:.1}; {:.1}; {:.0}",
                    t.each.len() as f64 / km,
                    t.each.iter().filter(|e| e.0 < 8.0).count() as f64 / km,
                    t.each.iter().map(|e| e.1).sum::<f64>() / km
                )
            },
        );
        row(
            "A support or bridge: its length at the median, 1 in 10 and the longest, m",
            &|t| {
                let mut len: Vec<f64> = t.each.iter().map(|e| e.0).collect();
                len.sort_by(f64::total_cmp);
                format!(
                    "{:.0}, {:.0}, {:.0}",
                    pct(&len, 0.5),
                    pct(&len, 0.9),
                    pct(&len, 1.0)
                )
            },
        );
        row(
            "Trestles a km, of them longer than 24 m, the longest, m; bridges a km, of them longer than 13 m (trusses), the longest, m",
            &|t| {
                let km = (t.on.iter().sum::<f64>() / 1000.0).max(1e-9);
                let of = |what: u8, over: f64| {
                    let mut len: Vec<f64> =
                        t.each.iter().filter(|e| e.2 == what).map(|e| e.0).collect();
                    len.sort_by(f64::total_cmp);
                    format!(
                        "{:.2}, {:.2}, {:.0}",
                        len.len() as f64 / km,
                        len.iter().filter(|l| **l > over).count() as f64 / km,
                        pct(&len, 1.0)
                    )
                };
                format!("{}; {}", of(5, 24.0), of(6, 13.0))
            },
        );
    }
    row("Chambers joining the ride's track to another, a km", &|t| {
        format!("{:.1}", t.chambers as f64 / (t.metres / 1000.0).max(1e-9))
    });
    row("Other tracks (of links not joined to this one): the nearest is this far off at a middling place, at 1 place in 4, at 1 in 10, m", &|t| {
        let mut v: Vec<f64> = t.other.iter().map(|x| *x as f64).collect();
        v.sort_by(f64::total_cmp);
        format!("{:.0}, {:.0}, {:.0}", pct(&v, 0.5), pct(&v, 0.25), pct(&v, 0.1))
    });
    row("Two tracks run through each other away from a node (within 3.5 m from above, 4.5 m in height), a km", &|t| {
        format!("**{:.1}**", t.through as f64 / (t.metres / 1000.0).max(1e-9))
    });
    row(
        "Another track passes over or under with room (4.5 to 30 m), a km",
        &|t| format!("{:.1}", t.over as f64 / (t.metres / 1000.0).max(1e-9)),
    );
    row(
        "The nearest any track of a link not joined to the ride's comes, m (60: none within 60)",
        &|t| format!("{:.0}", t.other.iter().fold(60.0_f32, |a, b| a.min(*b))),
    );
    row(
        "Two tracks that do share a node within 5 m of each other further than 40 m from it, a km",
        &|t| format!("{:.1}", t.sister as f64 / (t.metres / 1000.0).max(1e-9)),
    );
    row("A link: median, 1 in 10 over, m", &|t| {
        t.link_len.sort_by(f64::total_cmp);
        format!("{:.0}, {:.0}", pct(&t.link_len, 0.5), pct(&t.link_len, 0.9))
    });
    row(
        "**Other lines in sight**: none / one / two / three / four or more, % of places",
        &|t| {
            if t.eyes == 0 {
                return "not measured".into();
            }
            let e = t.eyes as f64 / 100.0;
            format!(
                "{:.0} / {:.0} / {:.0} / {:.0} / {:.0}",
                t.lines[0] as f64 / e,
                t.lines[1] as f64 / e,
                t.lines[2] as f64 / e,
                t.lines[3] as f64 / e,
                t.lines[4] as f64 / e
            )
        },
    );
    row(
        "Other track in sight: average, 1 place in 10 over, most, m",
        &|t| {
            if t.eyes == 0 {
                return "not measured".into();
            }
            t.seen.sort_by(f64::total_cmp);
            format!(
                "{:.0}, {:.0}, {:.0}",
                t.seen.iter().sum::<f64>() / t.seen.len() as f64,
                pct(&t.seen, 0.9),
                pct(&t.seen, 1.0)
            )
        },
    );
    let tris = |v: &[(usize, usize)]| -> String {
        if v.is_empty() {
            return "not measured".into();
        }
        let n = v.len() as f64;
        format!(
            "**{:.0},000**, {:.0},000 ({:.0},000, {:.0},000)",
            v.iter().map(|x| x.0).sum::<usize>() as f64 / n / 1000.0,
            v.iter().map(|x| x.0).max().unwrap() as f64 / 1000.0,
            v.iter().map(|x| x.1).sum::<usize>() as f64 / n / 1000.0,
            v.iter().map(|x| x.1).max().unwrap() as f64 / 1000.0
        )
    };
    row(
        "**Triangles of rock within 60 m** (budget for everything in view 500,000): average, most (the hollows alone: average, most)",
        &|t| tris(&t.tris),
    );
    // What is in sight within 210 m, as thousands: average, most, and the averages where the
    // cart is in the open and in a drift.
    let seen = |v: &[(usize, usize, bool)], of: &dyn Fn(&(usize, usize, bool)) -> usize| {
        if v.is_empty() {
            return "not measured".to_string();
        }
        let mean = |open: Option<bool>| {
            let part: Vec<usize> = v
                .iter()
                .filter(|x| open.is_none_or(|o| o == x.2))
                .map(of)
                .collect();
            match part.len() {
                0 => "none".to_string(),
                n => format!(
                    "{:.0},000",
                    part.iter().sum::<usize>() as f64 / n as f64 / 1000.0
                ),
            }
        };
        format!(
            "**{}**, {:.0},000 ({}, {})",
            mean(None),
            v.iter().map(of).max().unwrap() as f64 / 1000.0,
            mean(Some(true)),
            mean(Some(false))
        )
    };
    row(
        "**Triangles of rock in view ahead within 210 m** (the chunks a look within 55 degrees of the way ahead ends in): average, most (average where the cart is in the open, in a drift)",
        &|t| seen(&t.in_view, &|x| x.1),
    );
    row(
        "The same all round (what would be built): average, most (in the open, in a drift)",
        &|t| seen(&t.in_view, &|x| x.0),
    );
    row("Splits, merges a km of ride", &|t| {
        let km = (t.metres / 1000.0).max(1e-9);
        format!("{:.1}, {:.1}", t.splits as f64 / km, t.merges as f64 / km)
    });
    row("Links that miss their slope band", &|t| {
        format!("{:.1} %", 100.0 * t.missed as f64 / t.links.max(1) as f64)
    });
    row(
        "Links by shape: a bend, a straight and a bend / bowed to one side first / roamed for air / round a loop",
        &|t| {
            let n = t.links.max(1) as f64 / 100.0;
            format!(
                "{:.0} / {:.0} / {:.0} / {:.0} %",
                t.how[0] as f64 / n,
                t.how[1] as f64 / n,
                t.how[2] as f64 / n,
                t.how[3] as f64 / n
            )
        },
    );
    row(
        "Long links a km of ride: spirals, switchbacks, ovals; the least height between two passes of one, one over the other, m",
        &|t| {
            let km = (t.metres / 1000.0).max(1e-9);
            let least = t.own.iter().copied().fold(f64::INFINITY, f64::min);
            format!(
                "{:.2}, {:.2}, {:.2}; {}",
                t.how[4] as f64 / km,
                t.how[5] as f64 / km,
                t.how[6] as f64 / km,
                if least.is_finite() {
                    format!("{least:.1}")
                } else {
                    "none passes over itself".into()
                }
            )
        },
    );
    row(
        "Wells ridden round, a km: where a track comes back over itself the ground it circles is open, so every pass sees the others",
        &|t| format!("{:.2}", t.wells as f64 / (t.metres / 1000.0).max(1e-9)),
    );
    row(
        "Bends of 10 degrees or more: the tightest; the radius half the turning is tighter than; 1 in 10 of it, m; degrees turned a km",
        &|t| {
            let mut v: Vec<(f64, f64)> = t.bends.iter().copied().filter(|b| b.1 >= 10f64.to_radians()).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            let all: f64 = v.iter().map(|b| b.1).sum();
            let at = |q: f64| {
                let mut acc = 0.0;
                for (r, a) in &v {
                    acc += a;
                    if acc >= q * all {
                        return *r;
                    }
                }
                0.0
            };
            format!(
                "{:.0}; {:.0}; {:.0}; {:.0}",
                v.first().map_or(0.0, |b| b.0),
                at(0.5),
                at(0.1),
                t.bends.iter().map(|b| b.1).sum::<f64>().to_degrees() / (t.metres / 1000.0).max(1e-9)
            )
        },
    );
    row(
        "A ride that ran its length: of the 12 points of the compass, how many it heads to (the middling ride, the least); how far it ends from its start for its length",
        &|t| {
            if t.compass.is_empty() {
                return "no ride ran its length".into();
            }
            t.compass.sort_by(f64::total_cmp);
            t.crow.sort_by(f64::total_cmp);
            format!(
                "{:.0}, {:.0}; {:.0} %",
                pct(&t.compass, 0.5),
                pct(&t.compass, 0.0),
                100.0 * pct(&t.crow, 0.5)
            )
        },
    );
    row(
        "180 m on, a ride heads the same way (within 45 degrees) / to a side / back, % (any way at all: 25 / 50 / 25)",
        &|t| {
            let all = t.ahead.iter().sum::<f64>().max(1.0) / 100.0;
            format!(
                "{:.0} / {:.0} / {:.0}",
                t.ahead[0] / all,
                t.ahead[1] / all,
                t.ahead[2] / all
            )
        },
    );
    row(
        "Nodes in the box: a cubic km; with no line in (a line begins); with no line out (a line ends)",
        &|t| {
            let n = t.nodes[0].max(1) as f64 / 100.0;
            format!(
                "{:.0}; {:.1} %; {:.2} %",
                t.nodes[0] as f64 / (t.volume / 1e9).max(1e-9),
                t.nodes[1] as f64 / n,
                t.nodes[2] as f64 / n
            )
        },
    );
    row(
        "Of the nodes: one line in and one out / a split / a merge / a merge and a split at once / a level crossing / a line's start or end; level crossings ridden over, a km",
        &|t| {
            let n = t.kinds.iter().sum::<usize>().max(1) as f64 / 100.0;
            format!(
                "{:.0} / {:.0} / {:.0} / {:.0} / {:.0} / {:.0} %; {:.1}",
                t.kinds[0] as f64 / n,
                t.kinds[1] as f64 / n,
                t.kinds[2] as f64 / n,
                t.kinds[3] as f64 / n,
                t.kinds[4] as f64 / n,
                t.kinds[5] as f64 / n,
                t.crossings as f64 / (t.metres / 1000.0).max(1e-9)
            )
        },
    );
    row(
        "Flyovers (two lines pass one over the other, not joined): of the nodes; ridden over or under, a km",
        &|t| {
            let n = t.kinds.iter().sum::<usize>().max(1) as f64 / 100.0;
            format!(
                "{:.0} %; {:.2}",
                t.kinds[6] as f64 / n,
                t.flyovers as f64 / (t.metres / 1000.0).max(1e-9)
            )
        },
    );
    row("Rides, km ridden; rides that met a line's end", &|t| {
        format!("{}, {:.0}; {}", t.rides, t.metres / 1000.0, t.ended)
    });
    row(
        "How far down the rides begin (the highest, the lowest) and end (the highest, the lowest), m",
        &|t| {
            let ends = |f: &dyn Fn(&(f64, f64)) -> f64| {
                let v: Vec<f64> = t.deep.iter().map(f).collect();
                (
                    v.iter().copied().fold(f64::INFINITY, f64::min),
                    v.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                )
            };
            let (b, e) = (ends(&|d| d.0), ends(&|d| d.1));
            format!("{:.0}, {:.0}; {:.0}, {:.0}", b.0, b.1, e.0, e.1)
        },
    );

    let mut md = String::from("| |");
    for (_, v) in &chosen {
        md += &format!(" {} |", v.title);
    }
    md += "\n|---|";
    for _ in &chosen {
        md += "---|";
    }
    md += "\n";
    for (name, cells) in &table {
        md += &format!("| {name} |");
        for c in cells {
            md += &format!(" {c} |");
        }
        md += "\n";
    }
    println!("{md}");
    if numbers {
        return;
    }

    // The page.
    let bold = |s: &str| {
        let mut out = String::new();
        let mut on = false;
        let mut rest = s;
        while let Some(i) = rest.find("**") {
            out += &rest[..i];
            out += if on { "</b>" } else { "<b>" };
            on = !on;
            rest = &rest[i + 2..];
        }
        out + rest
    };
    let mut html = String::from(
        "<!doctype html><meta charset=utf-8><title>W2: caves grown round the tracks</title>\
<style>body{font:15px/1.5 system-ui,sans-serif;max-width:1500px;margin:24px auto;padding:0 20px;color:#ddd;background:#18171c}\
h1{font-size:24px}h2{margin-top:40px;border-top:1px solid #444;padding-top:14px}\
table{border-collapse:collapse;margin:10px 0}td,th{border:1px solid #444;padding:4px 9px;text-align:right;vertical-align:top}\
th{background:#26252c}td:first-child,th:first-child{text-align:left;max-width:520px}\
img{max-width:100%;display:block}figure{margin:10px 0}figcaption{color:#aaa;font-size:13px}\
.row{display:flex;flex-wrap:wrap;gap:10px}.row figure{flex:1 1 380px;max-width:800px}\
.key span{display:inline-block;width:14px;height:14px;vertical-align:-2px;margin:0 4px 0 12px}</style>\n",
    );
    html += "<h1>W2: the world in three layers. Caves grown round the tracks</h1>\n";
    html += "<p>Three layers, each known from the seed and the place alone. <b>First the hollows</b>, as approved, which know nothing of the track. <b>Then the tracks</b>. <b>Then the caves</b>: the rock near each track is shaped for it.</p>\n<ul>\
<li>Where a track runs through one of the first layer's systems of hollows it has a cave of its own: a passage 7 to 15 m across, which spreads here into a cavern (to 70 m wide and 16 m tall, pillars left standing) and there into a chasm (to 60 m deep). Outside the systems it runs in a mined drift. So one dial by region, the amount of hollow, serves both layers.</li>\
<li>A junction in open rock is a room: the rock between two lines that part there, or two that meet there, is open until they are 70 m apart, so the line not taken stays in sight.</li>\
<li>A hollow of the first layer swells by up to 6 m round a track in it or beside it.</li>\
<li>Rock is kept under every track: another track's cave does not take it.</li></ul>\n";
    html += &format!(
        "<p>Made by <code>cargo run --release -p minecart_gen --example grown</code>: {seeds} seed(s) from {seed}, {n_rides} rides of {km} km a seed, real pieces, the network with <code>--tune {tune}</code> (empty: the earlier busy layout C). Other lines in sight: the first {view_rides} rides, 1.5 km each, a place every 30 m. Triangles within 60 m: {n_cost} places spread over the rides; in view within 210 m: {n_sight} places. Nothing holds the track in these pictures: no timber is drawn, only rails and ties.</p>\n"
    );
    html += "<h2>The numbers</h2>\n<table><tr><th></th>";
    for (_, v) in &chosen {
        html += &format!("<th>{}</th>", v.title);
    }
    html += "</tr>\n";
    for (name, cells) in &table {
        html += &format!("<tr><td>{}</td>", bold(name));
        for c in cells {
            html += &format!("<td>{}</td>", bold(c));
        }
        html += "</tr>\n";
    }
    html += "</table>\n";
    let sw = |c: [u8; 3], what: &str| {
        format!(
            "<span style='background:rgb({},{},{})'></span>{what}",
            c[0], c[1], c[2]
        )
    };
    let key = format!(
        "<p class=key>{}{}{}{}{}{}{}</p>",
        sw(made_colour(Made::Drift), "mined drift"),
        sw(made_colour(Made::Bore), "natural bore"),
        sw(GROWN, "grown cave or chamber"),
        sw(colour(Kind::Cave), "cave"),
        sw(colour(Kind::Cavern), "cavern"),
        sw(colour(Kind::Chasm), "chasm"),
        sw(colour(Kind::Sited), "big cavern")
    );
    for (vi, var) in &chosen {
        html += &format!("<h2>{}</h2>\n<p>{}</p>\n{key}\n", var.title, var.what);
        html += &format!(
            "<figure><img src='{0}_rides.png'><figcaption>The rides unrolled, 3 m a pixel, coloured by what the track is in.</figcaption></figure>\n",
            var.name
        );
        html += &format!(
            "<div class=row><figure><img src='{0}_top.png'><figcaption>From above: a slab 40 m thick, 640 m by 420 m; the white bar is 50 m. Tracks inside the slab are bright, coloured by what they are in; tracks above and below it are grey.</figcaption></figure>\
<figure><img src='{0}_side.png'><figcaption>From the side: a cut 30 m thick through the same place, 640 m by 300 m.</figcaption></figure></div>\n",
            var.name
        );
        if let Some((_, shown)) = pictures.iter().find(|p| p.0 == *vi) {
            html += "<div class=row>";
            for (file, what) in shown {
                html += &format!("<figure><img src='{file}'><figcaption>From the cart, {what}.</figcaption></figure>");
            }
            html += "</div>\n";
        }
    }
    std::fs::write(format!("{out}/index.html"), html).unwrap();
    eprintln!(
        "wrote {out}/index.html in {:.0} s",
        t0.elapsed().as_secs_f64()
    );
}
