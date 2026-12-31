//! The test yard in pictures, without opening a window (round W1b):
//!
//! ```text
//! cargo run --release -p minecart_gen --example map -- --out screenshots/w1b
//! ```
//!
//! `--reaches` draws the ladder of sizes in place of the yard (each support at several sizes
//! in a row; `scripts/reaches.py`); `--first <n> --station <n>` makes one station's pictures
//! quickly; `--no-views` skips the 3D views.

use glam::DVec3;
use minecart_gen::track::{PlanParams, Planner, Track};

struct Args {
    out: String,
    views: bool,
    only: Option<usize>,
    reaches: bool,
}

fn args() -> Args {
    let mut a = Args {
        out: "maps".into(),
        views: true,
        only: None,
        reaches: false,
    };
    let v: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < v.len() {
        let next = v.get(i + 1).cloned().unwrap_or_default();
        // The ladder of sizes in place of the yard (each support at several sizes in a row).
        if v[i] == "--reaches" {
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
        // (Its only business since the maps of the first mine went.)
        if v[i] == "--yard" {
            i += 1;
            continue;
        }
        match v[i].as_str() {
            "--out" => a.out = next.clone(),
            other => panic!("unknown argument {other}"),
        }
        i += 2;
    }
    a
}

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

const BG: [u8; 3] = [24, 24, 30];
const WHITE: [u8; 3] = [245, 245, 245];

fn main() {
    let a = args();
    yard_pictures(&a.out, a.views, a.only, a.reaches);
}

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
