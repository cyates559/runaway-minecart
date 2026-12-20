//! A map of a seed without opening a window (R10.5): its halls and its planned track, from
//! above and from the side, and how the track meets the halls.
//!
//! ```text
//! cargo run --release -p minecart_gen --example map -- --seed 1 --dist 6000 --out maps
//! cargo run --release -p minecart_gen --example map -- --seeds 12 --dist 12000   # numbers only
//! ```
//!
//! `--reaches` draws the ladder of sizes in place of the yard (each support at several sizes
//! in a row; `--first <n> --station <n>` makes one station's pictures quickly).
//! `--yard` draws the test yard instead (round W1b; `--no-views` skips its 3D views):
//!
//! ```text
//! cargo run --release -p minecart_gen --example map -- --yard --out screenshots/w1b
//! ```
//!
//! `--cell`, `--layer`, `--fill` try another hall lattice. The pictures: the track is coloured
//! by depth (yellow at the start, through green and blue to magenta at the bottom), a hall's
//! outline has the colour of its own depth, so a hall the colour of the track beside it is at
//! the track's level. Roofed halls are outlines, open halls are hatched, great halls have a
//! double outline. White dots with a number are kilometres of track; cut branches are grey.

use glam::DVec3;
use minecart_gen::track::{PlanParams, PlanStats, Planner, Track};
use minecart_gen::world::{Hall, HallKind, World, WorldParams};

/// A proper pass is at least this long inside a hall; otherwise a track keeps this far away.
const PASS_MIN: f64 = 40.0;
const KEEP: f64 = 12.0;

struct Args {
    seed: u64,
    seeds: u64,
    dist: f64,
    out: String,
    world: WorldParams,
    aim: bool,
    yard: bool,
    views: bool,
    only: Option<usize>,
    reaches: bool,
}

fn args() -> Args {
    let mut a = Args {
        seed: 1,
        seeds: 0,
        dist: 6000.0,
        out: "maps".into(),
        world: WorldParams::default(),
        aim: false,
        yard: false,
        views: true,
        only: None,
        reaches: false,
    };
    let v: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < v.len() {
        let next = v.get(i + 1).cloned().unwrap_or_default();
        let num = || {
            next.parse::<f64>()
                .unwrap_or_else(|_| panic!("{} needs a number", v[i]))
        };
        if v[i] == "--aim" {
            a.aim = true;
            i += 1;
            continue;
        }
        if v[i] == "--yard" {
            a.yard = true;
            i += 1;
            continue;
        }
        // The ladder of sizes in place of the yard (each support at several sizes in a row).
        if v[i] == "--reaches" {
            a.yard = true;
            a.reaches = true;
            minecart_gen::yard::use_reaches();
            i += 1;
            continue;
        }
        // The lap turned so that station comes first (its pictures are then quick to make).
        if v[i] == "--first" {
            minecart_gen::yard::start_at_station(next.parse().expect("--first"));
            i += 2;
            continue;
        }
        if v[i] == "--station" {
            a.only = Some(next.parse().expect("--station"));
            i += 2;
            continue;
        }
        if v[i] == "--no-views" {
            a.views = false;
            i += 1;
            continue;
        }
        match v[i].as_str() {
            "--seed" => a.seed = next.parse().expect("--seed"),
            "--seeds" => a.seeds = next.parse().expect("--seeds"),
            "--dist" => a.dist = num(),
            "--out" => a.out = next.clone(),
            "--cell" => a.world.cell = num(),
            "--layer" => a.world.layer = num(),
            "--fill" => a.world.fill = num(),
            other => panic!("unknown argument {other}"),
        }
        i += 2;
    }
    a
}

/// One metre of track.
#[derive(Clone, Copy)]
struct Pt {
    s: f64,
    pos: DVec3,
    /// On a branch that was cut at its switch.
    stub: bool,
    seg: u64,
}

fn plan(seed: u64, dist: f64, a: &Args) -> (Track, Vec<Pt>, PlanStats) {
    let params = PlanParams {
        world: a.world,
        aim: a.aim,
        ..PlanParams::default()
    };
    let mut planner = Planner::new(seed, params);
    let mut track = Track::new();
    planner.plan_to(&mut track, dist);
    let mut pts = Vec::new();
    for seg in track.segments() {
        for smp in seg.samples.iter().step_by(4) {
            pts.push(Pt {
                s: smp.s,
                pos: smp.frame.pos,
                stub: seg.stub,
                seg: seg.id.0,
            });
        }
    }
    (track, pts, planner.stats)
}

fn plan_line(st: &PlanStats) -> String {
    format!(
        "planner: {} proper passes, {} targets picked, {} given up, {} approaches laid, {} broken; {} forced, {} fallbacks, {} tails forced; rejected {} for a hall clip, {} for the sky rule; {} switches, {} dead ends",
        st.hall_passes,
        st.targets,
        st.targets_dropped,
        st.approaches,
        st.approaches_broken,
        st.forced,
        st.fallbacks,
        st.tail_forced,
        st.rejections[10],
        st.rejections[11],
        st.switches,
        st.dead_ends
    )
}

fn bounds(pts: &[Pt], margin: f64) -> (DVec3, DVec3) {
    let mut lo = DVec3::splat(f64::INFINITY);
    let mut hi = DVec3::splat(f64::NEG_INFINITY);
    for p in pts {
        lo = lo.min(p.pos);
        hi = hi.max(p.pos);
    }
    (lo - DVec3::splat(margin), hi + DVec3::splat(margin))
}

/// How a seed's track meets its halls.
#[derive(Default, Clone)]
struct Meet {
    km: f64,
    passes: Vec<(f64, f64, u64)>,
    clips: Vec<(f64, f64, u64)>,
    /// Halls the planner could aim at, at points 100 m apart along the ridden track.
    choices: Vec<usize>,
}

/// Runs of track inside or within [`KEEP`] of a hall, per segment chain. A run with
/// [`PASS_MIN`] or more inside the hall is a pass; any other is a clip.
fn meet(pts: &[Pt], halls: &[Hall], world: &World, dist: f64) -> Meet {
    let sky = world.params.sky_column;
    let mut m = Meet {
        km: dist / 1000.0,
        ..Default::default()
    };
    // (hall, first s, last s, metres inside)
    let mut run: Option<(u64, f64, f64, f64)> = None;
    let mut prev: Option<Pt> = None;
    let close = |run: &mut Option<(u64, f64, f64, f64)>, m: &mut Meet| {
        if let Some((id, s0, s1, inside)) = run.take() {
            if inside >= PASS_MIN {
                m.passes.push((s0, s1, id));
            } else {
                m.clips.push((s0, s1, id));
            }
        }
    };
    for p in pts.iter().filter(|p| !p.stub) {
        let jump = prev.is_some_and(|q| q.pos.distance(p.pos) > 3.0);
        if jump {
            close(&mut run, &mut m);
        }
        let hit = halls
            .iter()
            .map(|h| (h.sd_box(p.pos, sky), h.id))
            .filter(|(d, _)| *d < KEEP)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        match (hit, run.as_mut()) {
            (Some((d, id)), Some(r)) if r.0 == id => {
                r.2 = p.s;
                if d < 0.0 {
                    r.3 += 1.0;
                }
            }
            (Some((d, id)), _) => {
                close(&mut run, &mut m);
                run = Some((id, p.s, p.s, if d < 0.0 { 1.0 } else { 0.0 }));
            }
            (None, _) => close(&mut run, &mut m),
        }
        prev = Some(*p);
    }
    close(&mut run, &mut m);
    m.passes.sort_by(|a, b| a.0.total_cmp(&b.0));

    // What an aiming planner would have to choose from: halls 300 to 900 m of track ahead
    // (taken as 1.3 times the distance seen from above, the track winds) whose mouth, 8 m over
    // the floor, is reached on a fall of 4 to 10 degrees.
    let mut next = 0.0;
    for p in pts.iter().filter(|p| !p.stub) {
        if p.s < next {
            continue;
        }
        next = p.s + 100.0;
        let n = halls
            .iter()
            .filter(|h| {
                let d = ((h.centre - p.pos) * DVec3::new(1.0, 0.0, 1.0)).length() - h.radius();
                let run = 1.3 * d.max(0.0);
                let fall = p.pos.y - (h.floor() + 8.0);
                (300.0..=900.0).contains(&run)
                    && fall >= run * 4f64.to_radians().sin()
                    && fall <= run * 10f64.to_radians().sin()
            })
            .count();
        m.choices.push(n);
    }
    m
}

fn report(seed: u64, m: &Meet) -> String {
    let mut gaps: Vec<f64> = Vec::new();
    let mut last = 0.0;
    for (s0, s1, _) in &m.passes {
        if *s0 > last {
            gaps.push(s0 - last);
        }
        last = last.max(*s1);
    }
    gaps.push(m.km * 1000.0 - last);
    let longest = gaps.iter().copied().fold(0.0, f64::max);
    let none = m.choices.iter().filter(|c| **c == 0).count();
    let mean = m.choices.iter().sum::<usize>() as f64 / m.choices.len().max(1) as f64;
    format!(
        "seed {seed}: {:.2} passes and {:.2} clips per km, longest run with no hall {:.0} m; halls in reach of a point: {:.1} on average, none at {:.0} % of points",
        m.passes.len() as f64 / m.km,
        m.clips.len() as f64 / m.km,
        longest,
        mean,
        100.0 * none as f64 / m.choices.len().max(1) as f64
    )
}

// ---------------------------------------------------------------------------------------
// Drawing.

struct Canvas {
    w: usize,
    h: usize,
    px: Vec<[u8; 3]>,
}

const DIGITS: [[u8; 5]; 10] = [
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b010, 0b010, 0b010],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
];

impl Canvas {
    fn new(w: usize, h: usize, bg: [u8; 3]) -> Self {
        Self {
            w,
            h,
            px: vec![bg; w * h],
        }
    }

    fn dot(&mut self, x: f64, y: f64, r: i64, c: [u8; 3]) {
        let (cx, cy) = (x.round() as i64, y.round() as i64);
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy > r * r + r {
                    continue;
                }
                let (px, py) = (cx + dx, cy + dy);
                if px >= 0 && py >= 0 && (px as usize) < self.w && (py as usize) < self.h {
                    self.px[py as usize * self.w + px as usize] = c;
                }
            }
        }
    }

    fn line(&mut self, a: (f64, f64), b: (f64, f64), r: i64, c: [u8; 3]) {
        let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil() as usize).max(1);
        if n > 20_000 {
            return;
        }
        for i in 0..=n {
            let t = i as f64 / n as f64;
            self.dot(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, r, c);
        }
    }

    fn number(&mut self, x: f64, y: f64, n: u64, scale: i64, c: [u8; 3]) {
        let text = n.to_string();
        let mut x0 = x.round() as i64;
        let y0 = y.round() as i64;
        for ch in text.bytes() {
            let g = DIGITS[(ch - b'0') as usize];
            for (row, bits) in g.iter().enumerate() {
                for col in 0..3 {
                    if bits & (0b100 >> col) == 0 {
                        continue;
                    }
                    for sy in 0..scale {
                        for sx in 0..scale {
                            let px = x0 + col * scale + sx;
                            let py = y0 + row as i64 * scale + sy;
                            if px >= 0
                                && py >= 0
                                && (px as usize) < self.w
                                && (py as usize) < self.h
                            {
                                self.px[py as usize * self.w + px as usize] = c;
                            }
                        }
                    }
                }
            }
            x0 += 4 * scale;
        }
    }

    /// Writes the picture as a PNG with a small copy beside it, by the replay tool's writer
    /// (no second one), and returns the small copy's path: the one a pane reads.
    fn write(&self, path: &str) -> String {
        minecart_gen::replay::write_png(path.as_ref(), &self.px, self.w, self.h)
            .unwrap()
            .display()
            .to_string()
    }
}

/// Yellow at the top of the run through green, cyan and blue to magenta at the bottom.
fn depth_colour(t: f64) -> [u8; 3] {
    let stops: [[f64; 3]; 5] = [
        [255.0, 230.0, 60.0],
        [90.0, 220.0, 90.0],
        [60.0, 210.0, 230.0],
        [90.0, 120.0, 255.0],
        [240.0, 80.0, 220.0],
    ];
    let x = t.clamp(0.0, 1.0) * 4.0;
    let i = (x.floor() as usize).min(3);
    let f = x - i as f64;
    let c = |k: usize| (stops[i][k] + (stops[i + 1][k] - stops[i][k]) * f) as u8;
    [c(0), c(1), c(2)]
}

const BG: [u8; 3] = [24, 24, 30];
const GREY: [u8; 3] = [110, 110, 118];
const WHITE: [u8; 3] = [245, 245, 245];
const RED: [u8; 3] = [255, 60, 50];

struct View {
    scale: f64,
    ox: f64,
    oy: f64,
    /// Horizontal axis and (for the top view) the second level axis; `None` = height.
    u: DVec3,
    v: Option<DVec3>,
}

impl View {
    fn at(&self, p: DVec3) -> (f64, f64) {
        let x = p.dot(self.u);
        let y = match self.v {
            Some(v) => p.dot(v),
            None => -p.y,
        };
        (self.ox + x * self.scale, self.oy + y * self.scale)
    }
}

fn fit(pts: &[Pt], halls: &[Hall], u: DVec3, v: Option<DVec3>, w: usize, h: usize) -> View {
    let mut view = View {
        scale: 1.0,
        ox: 0.0,
        oy: 0.0,
        u,
        v,
    };
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    let mut grow = |p: DVec3| {
        let (x, y) = view.at(p);
        x0 = x0.min(x);
        x1 = x1.max(x);
        y0 = y0.min(y);
        y1 = y1.max(y);
    };
    for p in pts {
        grow(p.pos);
    }
    for hall in halls {
        for c in hall.corners() {
            grow(c);
            grow(c + DVec3::Y * hall.height);
        }
    }
    let m = 40.0;
    let scale = ((w as f64 - 2.0 * m) / (x1 - x0)).min((h as f64 - 2.0 * m) / (y1 - y0));
    view.scale = scale;
    view.ox = m - x0 * scale + 0.5 * ((w as f64 - 2.0 * m) - (x1 - x0) * scale);
    view.oy = m - y0 * scale + 0.5 * ((h as f64 - 2.0 * m) - (y1 - y0) * scale);
    view
}

#[allow(clippy::too_many_arguments)]
fn draw(
    pts: &[Pt],
    halls: &[Hall],
    m: &Meet,
    world: &World,
    u: DVec3,
    v: Option<DVec3>,
    w: usize,
    h: usize,
) -> Canvas {
    let mut cv = Canvas::new(w, h, BG);
    let view = fit(pts, halls, u, v, w, h);
    let (y_top, y_bot) = pts.iter().fold((f64::MIN, f64::MAX), |a, p| {
        (a.0.max(p.pos.y), a.1.min(p.pos.y))
    });
    let depth = |y: f64| depth_colour((y_top - y) / (y_top - y_bot).max(1.0));

    // Halls first, the track over them.
    for hall in halls {
        let col = depth(hall.floor() + 8.0);
        let c = hall.corners();
        let ring: Vec<(f64, f64)> = if v.is_some() {
            c.iter().map(|p| view.at(*p)).collect()
        } else {
            // From the side: the box's silhouette along the view axis.
            let (lo, hi) = c.iter().fold((f64::MAX, f64::MIN), |a, p| {
                (a.0.min(p.dot(u)), a.1.max(p.dot(u)))
            });
            let top = match hall.kind {
                HallKind::Roofed => hall.roof(),
                HallKind::Open => hall.floor() + world.params.rim,
            };
            [(lo, hall.floor()), (hi, hall.floor()), (hi, top), (lo, top)]
                .iter()
                .map(|(x, y)| view.at(u * *x + DVec3::Y * *y))
                .collect()
        };
        let open = hall.kind == HallKind::Open;
        let n = ring.len();
        for i in 0..n {
            // An open hall seen from the side has no top edge.
            if open && v.is_none() && i == 2 {
                continue;
            }
            cv.line(
                ring[i],
                ring[(i + 1) % n],
                if hall.great { 2 } else { 1 },
                col,
            );
        }
        if open {
            // Hatching: lines across the room.
            for k in 1..8 {
                let t = k as f64 / 8.0;
                let a = (
                    ring[0].0 + (ring[1].0 - ring[0].0) * t,
                    ring[0].1 + (ring[1].1 - ring[0].1) * t,
                );
                let b = (
                    ring[3].0 + (ring[2].0 - ring[3].0) * t,
                    ring[3].1 + (ring[2].1 - ring[3].1) * t,
                );
                cv.line(a, b, 0, col);
            }
        }
    }

    let mut prev: Option<Pt> = None;
    for p in pts {
        if let Some(q) = prev.filter(|q| q.seg == p.seg || q.pos.distance(p.pos) < 3.0) {
            let col = if p.stub { GREY } else { depth(p.pos.y) };
            cv.line(
                view.at(q.pos),
                view.at(p.pos),
                if p.stub { 0 } else { 1 },
                col,
            );
        }
        prev = Some(*p);
    }
    // Passes in white over the track, clips in red.
    for p in pts.iter().filter(|p| !p.stub) {
        if m.passes.iter().any(|(s0, s1, _)| p.s >= *s0 && p.s <= *s1) {
            let (x, y) = view.at(p.pos);
            cv.dot(x, y, 2, WHITE);
        } else if m.clips.iter().any(|(s0, s1, _)| p.s >= *s0 && p.s <= *s1) {
            let (x, y) = view.at(p.pos);
            cv.dot(x, y, 2, RED);
        }
    }
    // Kilometre marks.
    let mut next_km = 0.0;
    for p in pts.iter().filter(|p| !p.stub) {
        if p.s >= next_km {
            let (x, y) = view.at(p.pos);
            cv.dot(x, y, 5, WHITE);
            cv.dot(x, y, 3, BG);
            cv.number(x + 8.0, y - 8.0, (next_km / 1000.0) as u64, 3, WHITE);
            next_km += 1000.0;
        }
    }
    // A 500 m scale bar, bottom left.
    let y = h as f64 - 22.0;
    cv.line((30.0, y), (30.0 + 500.0 * view.scale, y), 1, WHITE);
    cv.line((30.0, y - 6.0), (30.0, y + 6.0), 1, WHITE);
    let x1 = 30.0 + 500.0 * view.scale;
    cv.line((x1, y - 6.0), (x1, y + 6.0), 1, WHITE);
    cv.number(x1 + 10.0, y - 8.0, 500, 3, WHITE);
    cv
}

/// The halls worth drawing: within 150 m, seen from above, and 80 m in height of some track.
fn near_halls(pts: &[Pt], halls: &[Hall]) -> Vec<Hall> {
    halls
        .iter()
        .filter(|h| {
            pts.iter().step_by(10).any(|p| {
                let d = (p.pos - h.centre) * DVec3::new(1.0, 0.0, 1.0);
                d.length() < h.radius() + 150.0
                    && p.pos.y > h.floor() - 80.0
                    && p.pos.y < h.roof() + 80.0
            })
        })
        .copied()
        .collect()
}

fn main() {
    let a = args();
    if a.yard {
        yard_pictures(&a.out, a.views, a.only, a.reaches);
        return;
    }
    if a.seeds > 0 {
        let mut all = Meet::default();
        let mut longest = 0.0f64;
        // Track between one hall and the next (not the run-in before a seed's first hall,
        // nor what is left after its last), and where each seed's first hall begins.
        let mut gaps: Vec<f64> = Vec::new();
        let mut firsts: Vec<f64> = Vec::new();
        let mut count = 0usize;
        for seed in 1..=a.seeds {
            let (_, pts, st) = plan(seed, a.dist, &a);
            println!("  {}", plan_line(&st));
            let world = World::new(seed, a.world);
            let (lo, hi) = bounds(&pts, 100.0);
            let halls = world.halls_in(lo, hi);
            count += halls.len();
            let m = meet(&pts, &halls, &world, a.dist);
            println!("{}", report(seed, &m));
            let mut last = 0.0;
            for (k, (s0, s1, _)) in m.passes.iter().enumerate() {
                longest = longest.max(s0 - last);
                if k == 0 {
                    firsts.push(*s0);
                } else if *s0 > last {
                    gaps.push(s0 - last);
                }
                last = last.max(*s1);
            }
            longest = longest.max(a.dist - last);
            all.km += m.km;
            all.passes.extend(m.passes);
            all.clips.extend(m.clips);
            all.choices.extend(m.choices);
        }
        let none = all.choices.iter().filter(|c| **c == 0).count();
        println!(
            "\ncell {} m, layer {} m, fill {}: {} seeds to {:.0} m; {:.2} passes and {:.2} clips per km by chance, longest run with no hall {:.0} m; halls in reach of a point {:.1} on average, none at {:.0} % of points; {} halls in the tracks' boxes",
            a.world.cell,
            a.world.layer,
            a.world.fill,
            a.seeds,
            a.dist,
            all.passes.len() as f64 / all.km,
            all.clips.len() as f64 / all.km,
            longest,
            all.choices.iter().sum::<usize>() as f64 / all.choices.len().max(1) as f64,
            100.0 * none as f64 / all.choices.len().max(1) as f64,
            count
        );
        gaps.sort_by(f64::total_cmp);
        firsts.sort_by(f64::total_cmp);
        let share = |lo: f64, hi: f64| {
            100.0 * gaps.iter().filter(|g| **g >= lo && **g < hi).count() as f64
                / gaps.len().max(1) as f64
        };
        let at = |v: &[f64], q: f64| v.get(((v.len() as f64 - 1.0) * q) as usize).copied();
        println!(
            "track between halls: {} gaps, median {:.0} m, 1 in 10 over {:.0} m; under 500 m {:.0} %, 500 to 900 m {:.0} %, 900 to 1500 m {:.0} %, over 1500 m {:.0} %; a seed's first hall begins at {:.0} m at the earliest (median {:.0} m)",
            gaps.len(),
            at(&gaps, 0.5).unwrap_or(0.0),
            at(&gaps, 0.9).unwrap_or(0.0),
            share(0.0, 500.0),
            share(500.0, 900.0),
            share(900.0, 1500.0),
            share(1500.0, f64::INFINITY),
            firsts.first().copied().unwrap_or(0.0),
            at(&firsts, 0.5).unwrap_or(0.0)
        );
        return;
    }

    let (_, pts, st) = plan(a.seed, a.dist, &a);
    println!("{}", plan_line(&st));
    let world = World::new(a.seed, a.world);
    let (lo, hi) = bounds(&pts, 250.0);
    let halls = world.halls_in(lo, hi);
    let m = meet(&pts, &halls, &world, a.dist);
    println!("{}", report(a.seed, &m));
    let shown = near_halls(&pts, &halls);
    println!(
        "{} halls in the track's box, {} near the track ({} open, {} great)",
        halls.len(),
        shown.len(),
        shown.iter().filter(|h| h.kind == HallKind::Open).count(),
        shown.iter().filter(|h| h.great).count()
    );

    // The side view looks across the line from the start to the end of the ridden track.
    let live: Vec<&Pt> = pts.iter().filter(|p| !p.stub).collect();
    let span = (live.last().unwrap().pos - live[0].pos) * DVec3::new(1.0, 0.0, 1.0);
    let u = if span.length() > 1.0 {
        span.normalize()
    } else {
        DVec3::X
    };
    std::fs::create_dir_all(&a.out).unwrap();
    let top = draw(
        &pts,
        &shown,
        &m,
        &world,
        DVec3::X,
        Some(DVec3::Z),
        1600,
        1600,
    );
    let side = draw(&pts, &shown, &m, &world, u, None, 1600, 1000);
    for (name, cv) in [("top", &top), ("side", &side)] {
        let path = format!("{}/seed{}_{name}.png", a.out, a.seed);
        println!("wrote {path} (read {})", cv.write(&path));
    }
}

// ---------------------------------------------------------------------------------------
// The test yard (round W1b): `--yard`.

const AIR: [u8; 3] = [16, 17, 22];
const RAIL: [u8; 3] = [255, 214, 64];

/// Rock at a height, banded like the game's strata.
fn rock_colour(y: f64) -> [u8; 3] {
    let band = ((y / 2.6).floor() as i64).rem_euclid(3) as u8;
    let g = 96 + band * 12;
    [g + 8, g + 2, g - 4]
}

/// The yard's pictures and numbers: every station cut through the rock along the rails and
/// across them with what the what-is-around query finds, the cost of meshing each, and views
/// of the rock with the rails from the approach and from inside each hollow.
fn yard_pictures(out: &str, views: bool, only: Option<usize>, reaches: bool) {
    let prefix = if reaches { "reach" } else { "yard" };
    use minecart_gen::around::{around, Around, EYE, LOW};
    use minecart_gen::density::{level_basis, DensityField, DensityParams};
    use minecart_gen::mesh::mesh_chunk_styled;
    use minecart_gen::replay::{paint_beam, paint_timber, snapshot_with, Paint, Replay};
    use minecart_gen::yard;

    let lap = yard::lap();
    let seed = 1;
    let mut planner = Planner::new(seed, PlanParams::yard());
    let mut track = Track::new();
    planner.plan_to(&mut track, yard::LAP_START + lap.len + 80.0);
    let params = DensityParams::default();
    let field = DensityField::new_with_space(&track, seed, params, planner.space().params);
    std::fs::create_dir_all(out).unwrap();
    println!(
        "the yard: a lap of {:.0} m in {} pieces, {} stations, falling {:.1} m a lap",
        lap.len,
        lap.pieces.len(),
        lap.stations.len(),
        track.eval(yard::LAP_START).unwrap().pos.y
            - track.eval(yard::LAP_START + lap.len).unwrap().pos.y
    );
    // The speed the planner's model predicts (no brake): slowest and fastest over the lap.
    let (mut v_lo, mut v_hi) = (f64::INFINITY, 0.0f64);
    for seg in track.segments().filter(|g| g.s_start() >= yard::LAP_START) {
        v_lo = v_lo.min(seg.info.band_end.lo);
        v_hi = v_hi.max(seg.info.band_end.hi);
    }
    println!("predicted speed without the brake: {v_lo:.1} to {v_hi:.1} m/s");

    // ---- the cuts -------------------------------------------------------------------------
    // A station alone is drawn closer and larger.
    #[allow(non_snake_case)]
    let PX: f64 = if only.is_some() { 14.0 } else { 4.0 };
    // (A deep or tall hollow drawn alone gets the room it needs.)
    let alone = only.and_then(|n| lap.stations.iter().find(|st| st.no == n)?.hollow);
    let (y_top, y_bot) = if only.is_some() {
        (
            alone.map_or(16.0, |h| (h.height + 4.0).max(16.0)),
            alone.map_or(-30.0, |h| (-h.depth - 8.0).min(-30.0)),
        )
    } else {
        (32.0, -56.0)
    };
    let (s_half, x_half) = if only.is_some() {
        (34.0, 16.0)
    } else {
        (65.0, 30.0)
    };
    let ph = ((y_top - y_bot) * PX) as usize;
    let (pw_side, pw_cross) = ((2.0 * s_half * PX) as usize, (2.0 * x_half * PX) as usize);
    let gap = 12usize;
    let pw = pw_side + gap + pw_cross;
    // `--station N`: that station alone, on a picture of its own.
    let shown: Vec<(usize, &yard::Station)> = lap
        .stations
        .iter()
        .map(|st| (st.no - 1, st))
        .filter(|(i, _)| only.is_none_or(|n| n == i + 1))
        .collect();
    let cols = shown.len().min(2);
    let rows = shown.len().div_ceil(cols);
    let mut cv = Canvas::new(cols * (pw + gap) + gap, rows * (ph + gap) + gap, BG);
    let fmt = |d: Option<f64>| d.map_or("  none".to_string(), |d| format!("{d:6.1}"));
    println!("\nwhat is around the rails at the middle of each station (metres; none = no rock within 60 m):");
    println!(" #  station            floor   left  right  left-low right-low   roof");
    for (slot, (i, st)) in shown.iter().copied().enumerate() {
        let mid = yard::LAP_START + (st.s0 + st.s1) * 0.5;
        let (x0, y0) = (
            gap + (slot % cols) * (pw + gap),
            gap + (slot / cols) * (ph + gap),
        );
        // Along the rails: a vertical cut through the centre line.
        for px in 0..pw_side {
            let s = mid - s_half + (px as f64 + 0.5) / PX;
            let Some(f) = track.eval(s) else { continue };
            for py in 0..ph {
                let y = y_top - (py as f64 + 0.5) / PX;
                let solid = field.density(f.pos + DVec3::Y * y) > 0.0;
                cv.px[(y0 + py) * cv.w + x0 + px] =
                    if solid { rock_colour(f.pos.y + y) } else { AIR };
            }
        }
        let rail_y = y0 as f64 + y_top * PX;
        cv.line(
            (x0 as f64, rail_y),
            ((x0 + pw_side - 1) as f64, rail_y),
            0,
            RAIL,
        );
        // Across the rails at the middle, looking along the ride (left is left).
        let f = track.eval(mid).unwrap();
        let (right, _) = level_basis(f.tangent);
        let cx0 = x0 + pw_side + gap;
        for px in 0..pw_cross {
            let x = -x_half + (px as f64 + 0.5) / PX;
            for py in 0..ph {
                let y = y_top - (py as f64 + 0.5) / PX;
                let solid = field.density(f.pos + right * x + DVec3::Y * y) > 0.0;
                cv.px[(y0 + py) * cv.w + cx0 + px] =
                    if solid { rock_colour(f.pos.y + y) } else { AIR };
            }
        }
        let a: Around = around(&field, &f, 60.0);
        let at = |x: f64, y: f64| (cx0 as f64 + (x + x_half) * PX, y0 as f64 + (y_top - y) * PX);
        let clip = |p: (f64, f64)| {
            (
                p.0.clamp(cx0 as f64, (cx0 + pw_cross - 1) as f64),
                p.1.clamp(y0 as f64, (y0 + ph - 1) as f64),
            )
        };
        let mut ray = |from: (f64, f64), to: (f64, f64), c: [u8; 3]| {
            cv.line(clip(at(from.0, from.1)), clip(at(to.0, to.1)), 0, c);
        };
        if let Some(d) = a.floor {
            ray((0.0, EYE), (0.0, -d), [80, 220, 110]);
        }
        if let Some(d) = a.roof {
            ray((0.0, EYE), (0.0, d), [240, 90, 80]);
        }
        if let Some(d) = a.left {
            ray((0.0, EYE), (-d, EYE), [90, 200, 255]);
        }
        if let Some(d) = a.right {
            ray((0.0, EYE), (d, EYE), [90, 200, 255]);
        }
        if let Some(d) = a.left_low {
            ray((0.0, -LOW), (-d, -LOW), [70, 110, 255]);
        }
        if let Some(d) = a.right_low {
            ray((0.0, -LOW), (d, -LOW), [70, 110, 255]);
        }
        // The support standing here, as lines on both cuts (every frame on the cut across).
        if let Some(kind) = st.kind() {
            let (s0, s1) = (yard::LAP_START + st.s0, yard::LAP_START + st.s1);
            let eval = |q: f64| track.eval(q).unwrap();
            let built = minecart_gen::supports::Run {
                kind,
                s0,
                s1,
                eval: &eval,
                rock: &field,
                key: 1,
            }
            .all();
            let afloat = built.feet.iter().filter(|p| !field.solid_at(**p)).count();
            let tight = built
                .beams
                .iter()
                .map(|b| minecart_gen::supports::clearance(b, &f, (s1 - s0) * 0.5 + 10.0))
                .fold(f64::INFINITY, f64::min);
            let timbers: Vec<f64> = built
                .beams
                .iter()
                .filter(|b| b.key.2 != minecart_gen::timber::STEEL_KEY)
                .map(|b| b.len())
                .collect();
            println!(
                "support\t{}\t{}\t{} timbers\tlongest {:.1} m\t{:.0} m of timber\tsound {}\t{afloat} of {} feet not in rock\tclearance {tight:.2} m",
                i + 1,
                st.name,
                timbers.len(),
                timbers.iter().copied().fold(0.0, f64::max),
                timbers.iter().sum::<f64>(),
                built.sound,
                built.feet.len()
            );
            let tangent = f.tangent;
            for b in &built.beams {
                let place = |p: DVec3| {
                    let along = (p - f.pos).dot(tangent);
                    let rail = track.eval(mid + along).map_or(f.pos.y, |g| g.pos.y);
                    (along, (p - f.pos).dot(right), p.y - rail)
                };
                let (a0, a1) = (place(b.a), place(b.b));
                let side = |q: (f64, f64, f64)| {
                    (
                        (x0 as f64 + (q.0 + s_half) * PX)
                            .clamp(x0 as f64, (x0 + pw_side - 1) as f64),
                        (y0 as f64 + (y_top - q.2) * PX).clamp(y0 as f64, (y0 + ph - 1) as f64),
                    )
                };
                cv.line(side(a0), side(a1), 0, [214, 150, 80]);
                cv.line(
                    clip(at(a0.1, a0.2)),
                    clip(at(a1.1, a1.2)),
                    0,
                    [214, 150, 80],
                );
            }
        }
        let c = at(0.0, 0.0);
        cv.dot(c.0 - 0.45 * PX, c.1, 1, RAIL);
        cv.dot(c.0 + 0.45 * PX, c.1, 1, RAIL);
        cv.number(x0 as f64 + 6.0, y0 as f64 + 6.0, i as u64 + 1, 4, WHITE);
        println!(
            "{:2}  {:28} {} {} {}    {}    {} {}",
            i + 1,
            st.name,
            fmt(a.floor),
            fmt(a.left),
            fmt(a.right),
            fmt(a.left_low),
            fmt(a.right_low),
            fmt(a.roof)
        );
    }
    let path = match only {
        Some(n) => format!("{out}/{prefix}_cut_{n:02}.png"),
        None => format!("{out}/{prefix}_cuts.png"),
    };
    println!("read {}", cv.write(&path));
    println!("wrote {path} (each station: a cut along the rails, 130 m wide, and a cut across them, 60 m wide; 4 px a metre; the rails yellow; green to the floor, red to the roof, light blue to the walls, dark blue to the walls 2.5 m under the rails)");

    // ---- the cost of the rock ---------------------------------------------------------------
    println!("\nmeshing (one thread; the game's budget: 50 ms a chunk, 500,000 triangles alive):");
    println!(" #  station            chunks  with rock  triangles  mesh ms  slowest chunk ms");
    let cell = params.cell_size;
    for (i, st) in shown.iter().copied() {
        let (a, b) = (yard::LAP_START + st.s0, yard::LAP_START + st.s1);
        let mut chunks = std::collections::BTreeSet::new();
        for seg in track.segments() {
            for (c, s_min, s_max) in field.chunks_of_segment(seg.id) {
                if s_max >= a && s_min <= b {
                    chunks.insert(c);
                }
            }
        }
        let (mut tris, mut with, mut total, mut worst) = (0usize, 0usize, 0.0f64, 0.0f64);
        for c in &chunks {
            let t0 = std::time::Instant::now();
            let m = mesh_chunk_styled(&field.chunk_field(*c), *c, cell, params.mesh_style);
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            total += ms;
            worst = worst.max(ms);
            tris += m.triangles();
            with += usize::from(!m.is_empty());
        }
        println!(
            "{:2}  {:28} {:6} {:10} {:10} {:8.0} {:17.1}",
            i + 1,
            st.name,
            chunks.len(),
            with,
            tris,
            total,
            worst
        );
    }

    // ---- the ride: what the game would hold -------------------------------------------------
    let mut r = Replay::with_params(seed, PlanParams::yard());
    r.track_held = true;
    let mut tri_of: std::collections::HashMap<minecart_gen::mesh::ChunkCoord, usize> =
        Default::default();
    let mut live_max = (0usize, 0.0f64);
    // The rails and ties as paint, for the views.
    let paint_near = |r: &Replay, s: f64| -> Vec<Paint> {
        let mut paint = Vec::new();
        let mut q = (s - 60.0).max(0.0);
        while q < s + 200.0 {
            if let (Some(f0), Some(f1)) = (r.track.eval(q), r.track.eval(q + 2.0)) {
                for side in [-0.45, 0.45] {
                    paint.extend(paint_beam(
                        f0.pos + f0.right * side + f0.up * 0.06,
                        f1.pos + f1.right * side + f1.up * 0.06,
                        f0.up,
                        0.07,
                        0.12,
                        [150, 150, 160],
                    ));
                }
                for k in 0..3 {
                    let Some(f) = r.track.eval(q + 0.3 + k as f64 * 0.66) else {
                        continue;
                    };
                    paint.extend(paint_beam(
                        f.pos - f.right * 0.65 - f.up * 0.16,
                        f.pos + f.right * 0.65 - f.up * 0.16,
                        f.tangent,
                        0.2,
                        0.08,
                        [120, 86, 52],
                    ));
                }
            }
            q += 2.0;
        }
        // What holds the track at every station in view: the catalogue's support built from
        // the rock (`minecart_gen::supports`), or the game's trestle (a bent every 4 m or so
        // down to the ground under each post), with stringers between the frames.
        for (_, st, a, b) in yard::stations_between(s - 60.0, s + 200.0) {
            let eval = |q: f64| r.track.eval(q).unwrap();
            if r.track.eval(a).is_none() || r.track.eval(b).is_none() {
                continue;
            }
            let run = minecart_gen::supports::Run {
                kind: st.kind().unwrap_or(minecart_gen::supports::Kind::Trestle),
                s0: a,
                s1: b,
                eval: &eval,
                rock: &r.field,
                key: a as u64,
            };
            let (pitch, n) = run.pitch();
            match st.hold {
                yard::Hold::New(_) => paint.extend(paint_timber(&run.all().beams)),
                yard::Hold::Trestle => {
                    for k in 0..=n {
                        let f = eval(a + k as f64 * pitch);
                        let ground = |x: f64| {
                            minecart_gen::supports::ground(&r.field, &f, x).unwrap_or(-70.0)
                        };
                        let (beams, _) = minecart_gen::timber::bent(&f, &ground, (a as u64, k));
                        paint.extend(paint_timber(&beams));
                    }
                }
                _ => continue,
            }
            if st.hollow.is_none() {
                continue;
            }
            for k in 0..n {
                paint.extend(paint_timber(&minecart_gen::timber::stringers(
                    &eval(a + k as f64 * pitch),
                    &eval(a + (k + 1) as f64 * pitch),
                    (a as u64, 1000 + k),
                )));
            }
        }
        paint
    };
    let size = if reaches {
        (960usize, 540usize)
    } else {
        (640usize, 360usize)
    };
    let mut shots: Vec<(f64, String, f64, f64, f64, f64)> = Vec::new();
    for st in lap.stations.iter() {
        let i = st.no - 1;
        if only.is_some_and(|n| n != i + 1) {
            continue;
        }
        let (a, b) = (yard::LAP_START + st.s0, yard::LAP_START + st.s1);
        // One view of each station from the open side of its hollow, a little over the rails:
        // (where on the track, name, metres right, metres up, look at the rails this far
        // ahead, and this far under the eye).
        let name = format!("{prefix}_{:02}_{}", i + 1, st.name.replace([' ', ','], "_"));
        let shot = match (st.hollow, st.work) {
            // The ladder of sizes: the whole of the support in the picture. A bridge from
            // beside its near end; a trestle from beside its first bents, part way down.
            (Some(h), _) if reaches && st.crossing() => (
                a + (b - a) * 0.12,
                name,
                h.half_width * 0.85,
                2.5,
                (b - a) * 0.5,
                -6.5,
            ),
            (Some(h), _) if reaches && h.x_off == 0.0 && h.half_width >= 20.0 => {
                let y = 1.5 - 0.3 * h.depth;
                (
                    a + 2.0,
                    name,
                    h.half_width * 0.6,
                    y,
                    (b - a) * 0.6,
                    -0.5 * h.depth - y,
                )
            }
            (None, yard::Work::Ledge(l)) => (a + 14.0, name, l.edge + 7.0, 3.0, 16.0, -4.5),
            (None, _) => continue,
            (Some(h), _) if st.crossing() => {
                let at = a + (b - a) * 0.3;
                (at, name, h.half_width * 0.72, 3.5, (b - a) * 0.2, -6.5)
            }
            (Some(h), _) => {
                let side = if h.half_width > 8.0 {
                    h.x_off + 0.4 * h.half_width
                } else {
                    h.x_off + 0.7 * h.half_width
                };
                let up = (h.height * 0.45).min(5.0);
                (a + 12.0, name, side, up, (b - a) * 0.42, -up - 6.0)
            }
        };
        shots.push(shot);
    }
    let mut next = 0;
    let mut s = 0.0;
    let end = yard::LAP_START + lap.len;
    while s < end {
        s += 10.0;
        r.ride("", s);
        // (One station alone: no count of the ride's triangles, and no ride past its view.)
        if only.is_none() {
            for c in r.held.keys() {
                tri_of.entry(*c).or_insert_with(|| {
                    mesh_chunk_styled(&r.field.chunk_field(*c), *c, cell, params.mesh_style)
                        .triangles()
                });
            }
            let live: usize = r.held.keys().map(|c| tri_of[c]).sum();
            if live > live_max.0 {
                live_max = (live, s);
            }
        }
        while views && next < shots.len() && shots[next].0 <= s {
            let (at, name, x, y, ahead, down) = shots[next].clone();
            next += 1;
            let f = r.track.eval(at).unwrap();
            let (right, _) = level_basis(f.tangent);
            let eye = f.pos + right * x + DVec3::Y * y;
            let look = f.pos + f.tangent * ahead + DVec3::Y * (y + down) - eye;
            let t0 = std::time::Instant::now();
            let px = snapshot_with(&r, eye, look, &paint_near(&r, at), size);
            let path = format!("{out}/{name}.png");
            let small =
                minecart_gen::replay::write_png(path.as_ref(), &px, size.0, size.1).unwrap();
            println!(
                "wrote {path} ({:.0} s; read {})",
                t0.elapsed().as_secs_f64(),
                small.display()
            );
        }
        if only.is_some() && (!views || next >= shots.len()) {
            return;
        }
    }
    println!(
        "\nthe ride: at most {} triangles of rock held at once (at {:.0} m), of the budget's 500,000",
        live_max.0, live_max.1
    );
}
