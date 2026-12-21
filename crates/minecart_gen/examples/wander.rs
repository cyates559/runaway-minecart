//! A measurement for W2's second look (impl-w2-c, 2026-12-20, the user's idea): how much of a
//! ride can be in a hollow if a line is free? One line, no junctions to reach: it starts in
//! a hollow and runs downhill at the steepness its depth gives (today's log curve read from
//! depth) within a band, turning any way, and at every step looks a little ahead for the way
//! with the most air; in rock it makes for the nearest hollow.
//!
//! ```text
//! cargo run --release -p minecart_gen --example wander -- --seeds 4 --lines 40 --km 3
//! ```
//!
//! Prints, for a band of 0, 1 and 2 degrees either side of the curve: the share of the line
//! in a hollow, the stays and the stretches of rock between, how much it turns. `--set`,
//! `--radius` (the tightest turn, m), `--look` (how far ahead it looks, m), `--out <dir>`
//! writes a picture of some lines from above.

use glam::DVec3;
use minecart_gen::camera::par_rows as rows;
use minecart_gen::hollows::{HollowParams, Hollows, Kind, Region};
use minecart_gen::replay::write_png;
use minecart_gen::rng::Rng;

const STEP: f64 = 3.0;

/// Today's base descent (SPEC §13: 4° + 0.8° · ln(1 + dist / 250 m)) read from depth: a ride
/// falls about 0.114 m a metre, so 250 m of ride is about 28.5 m of depth. The pane's
/// reading; degrees.
fn grade_at(depth: f64) -> f64 {
    4.0 + 0.8 * (1.0 + depth.max(0.0) / 28.5).ln()
}

fn pct(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[((sorted.len() - 1) as f64 * q).round() as usize]
}

#[derive(Clone, Copy)]
struct State {
    p: DVec3,
    yaw: f64,
    score: f64,
    /// The first step of the way that led here: turn and grade offset.
    first: (f64, f64),
}

struct Line {
    pts: Vec<DVec3>,
    /// 0 in rock, else 1 + the kind's index.
    kind: Vec<u8>,
    turned: f64,
}

fn index(k: Kind) -> usize {
    Kind::ALL.iter().position(|x| *x == k).unwrap()
}

/// One free line from `start`, `metres` long.
fn wander(
    hollows: &Hollows,
    start: DVec3,
    yaw: f64,
    metres: f64,
    band: f64,
    radius: f64,
    look: f64,
) -> Line {
    let mut region = hollows.region(start - DVec3::splat(500.0), start + DVec3::splat(500.0));
    let mut centre = start;
    let mut at = State {
        p: start,
        yaw,
        score: 0.0,
        first: (0.0, 0.0),
    };
    let mut line = Line {
        pts: vec![start],
        kind: vec![1],
        turned: 0.0,
    };
    let most = STEP / radius;
    let turns = [-most, -0.5 * most, 0.0, 0.5 * most, most];
    let grades: &[f64] = if band > 0.0 {
        &[-1.0, 0.0, 1.0]
    } else {
        &[0.0]
    };
    let horizon = (look / STEP).round().max(2.0) as usize;
    let advance = |s: &State, turn: f64, off: f64, region: &Region| -> State {
        let yaw = s.yaw + turn;
        let g = (grade_at(-s.p.y) + off * band).to_radians();
        let p = s.p + DVec3::new(yaw.cos() * g.cos(), -g.sin(), yaw.sin() * g.cos()) * STEP;
        let (d, _) = region.sd(p);
        // A metre in air is a metre; in rock, the nearer to air the better; turning costs.
        let gain = if d < 0.0 { STEP } else { -0.02 * d.min(60.0) } - 0.15 * turn.abs() / most;
        State {
            p,
            yaw,
            score: s.score + gain,
            first: s.first,
        }
    };
    let mut done = 0.0;
    while done < metres {
        if (at.p - centre).length() > 250.0 {
            centre = at.p;
            region = hollows.region(centre - DVec3::splat(500.0), centre + DVec3::splat(500.0));
        }
        // Look ahead: the best ways so far, each tried with every turn and grade.
        let mut beam = vec![State { score: 0.0, ..at }];
        for depth in 0..horizon {
            let mut next: Vec<State> = Vec::with_capacity(beam.len() * 15);
            for s in &beam {
                for &t in &turns {
                    for &g in grades {
                        let mut n = advance(s, t, g, &region);
                        if depth == 0 {
                            n.first = (t, g);
                        }
                        next.push(n);
                    }
                }
            }
            next.sort_by(|a, b| b.score.total_cmp(&a.score));
            // Keep ways that differ: at most a few from the same place and heading.
            let mut kept: Vec<State> = Vec::with_capacity(40);
            for n in next {
                let near = kept
                    .iter()
                    .filter(|k| (k.p - n.p).length() < 2.0 && (k.yaw - n.yaw).abs() < 0.1)
                    .count();
                if near < 2 {
                    kept.push(n);
                }
                if kept.len() == 40 {
                    break;
                }
            }
            beam = kept;
        }
        // At the end of the look, being near air counts for a little more.
        let best = beam
            .iter()
            .max_by(|a, b| {
                let end = |s: &State| s.score - 0.2 * region.sd(s.p).0.clamp(0.0, 60.0);
                end(a).total_cmp(&end(b))
            })
            .unwrap();
        let (turn, off) = best.first;
        at = advance(&at, turn, off, &region);
        at.score = 0.0;
        line.turned += turn.abs();
        let (d, k) = region.sd(at.p);
        line.pts.push(at.p);
        line.kind.push(if d < 0.0 { 1 + index(k) as u8 } else { 0 });
        done += STEP;
    }
    line
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let text = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let get = |name: &str, d: f64| text(name).and_then(|v| v.parse().ok()).unwrap_or(d);
    let seeds = get("--seeds", 4.0) as u64;
    let lines = get("--lines", 40.0) as usize;
    let km = get("--km", 3.0);
    let radius = get("--radius", 18.0);
    let look = get("--look", 45.0);
    let set = text("--set").unwrap_or("some".into());
    let params = HollowParams::named(&set).expect("few, some, many, some-wide or many-wide");
    println!(
        "{seeds} seeds, {lines} free lines a seed of {km} km, the hollows at '{set}' by region; the tightest turn {radius} m, looking {look} m ahead; the steepness {:.1} degrees at 300 m down, {:.1} at 1,000 m\n",
        grade_at(300.0),
        grade_at(1000.0)
    );
    println!("| Band either side of the curve | In a hollow | cave / cavern / chasm / sited, % | Hollows entered a km | A stay: median, 1 in 4 over, 1 in 10 over, longest, m | Rock between: median, 1 in 4 over, 1 in 10 over, m | Turned, full turns a km |");
    println!("|---|---|---|---|---|---|---|");
    for band in [0.0, 1.0, 2.0] {
        let mut total = 0.0;
        let mut in_kind = [0.0f64; 4];
        let (mut stays, mut rocks): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
        let mut turned = 0.0;
        let mut shown: Vec<Line> = Vec::new();
        for seed in 1..=seeds {
            let hollows = Hollows::new(seed, params);
            // Start in a hollow, where a cart has some room.
            let mut rng = Rng::new(seed, 91, 3);
            let mut starts = Vec::new();
            while starts.len() < lines {
                let p = DVec3::new(
                    rng.range(-3000.0, 3000.0),
                    rng.range(-900.0, -200.0),
                    rng.range(-3000.0, 3000.0),
                );
                let r = hollows.region(p - DVec3::splat(2.0), p + DVec3::splat(2.0));
                if r.sd(p).0 < -1.5 {
                    starts.push((p, rng.range(0.0, std::f64::consts::TAU)));
                }
            }
            let done = rows(starts.len(), |i| {
                wander(
                    &hollows,
                    starts[i].0,
                    starts[i].1,
                    km * 1000.0,
                    band,
                    radius,
                    look,
                )
            });
            for l in done {
                turned += l.turned;
                let (mut run, mut was, mut first) = (0.0, 1u8, true);
                for &k in &l.kind {
                    total += STEP;
                    if k > 0 {
                        in_kind[k as usize - 1] += STEP;
                    }
                    if (k > 0) != (was > 0) {
                        // The stay a line starts in is cut short: left out.
                        if !first {
                            if was > 0 {
                                stays.push(run);
                            } else {
                                rocks.push(run);
                            }
                        }
                        first = false;
                        run = 0.0;
                    }
                    was = k;
                    run += STEP;
                }
                if seed == 1 && shown.len() < 6 {
                    shown.push(l);
                }
            }
        }
        stays.sort_by(f64::total_cmp);
        rocks.sort_by(f64::total_cmp);
        let k = total / 1000.0;
        println!(
            "| {band:.0} degrees | **{:.1} %** | {} | {:.1} | {:.0}, {:.0}, {:.0}, {:.0} | {:.0}, {:.0}, {:.0} | {:.1} |",
            100.0 * in_kind.iter().sum::<f64>() / total,
            in_kind
                .iter()
                .map(|x| format!("{:.1}", 100.0 * x / total))
                .collect::<Vec<_>>()
                .join(" / "),
            stays.len() as f64 / k,
            pct(&stays, 0.5),
            pct(&stays, 0.75),
            pct(&stays, 0.9),
            pct(&stays, 1.0),
            pct(&rocks, 0.5),
            pct(&rocks, 0.75),
            pct(&rocks, 0.9),
            turned / std::f64::consts::TAU / k
        );
        if let Some(out) = text("--out") {
            // Six lines of seed 1 from above, each in its own square 700 m across, 1 m a
            // pixel: white in a hollow, orange in rock, the start a green dot.
            std::fs::create_dir_all(&out).unwrap();
            let (cell, cols) = (700usize, 3usize);
            let (w, h) = (cell * cols, cell * 2);
            let mut px = vec![[22u8, 21, 26]; w * h];
            for (n, l) in shown.iter().enumerate() {
                let (ox, oy) = ((n % cols) * cell, (n / cols) * cell);
                let (mut lo, mut hi) =
                    (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
                for p in &l.pts {
                    lo = lo.min(*p);
                    hi = hi.max(*p);
                }
                let mid = (lo + hi) * 0.5;
                let mut dot = |p: DVec3, c: [u8; 3], r: i64| {
                    let x = (p.x - mid.x) as i64 + cell as i64 / 2;
                    let y = (p.z - mid.z) as i64 + cell as i64 / 2;
                    for dy in -r..=r {
                        for dx in -r..=r {
                            let (x, y) = (x + dx, y + dy);
                            if x >= 0 && y >= 0 && (x as usize) < cell && (y as usize) < cell {
                                px[(oy + y as usize) * w + ox + x as usize] = c;
                            }
                        }
                    }
                };
                for (p, k) in l.pts.iter().zip(&l.kind) {
                    dot(
                        *p,
                        if *k > 0 {
                            [255, 255, 255]
                        } else {
                            [255, 130, 40]
                        },
                        1,
                    );
                }
                dot(l.pts[0], [90, 230, 110], 5);
            }
            write_png(
                format!("{out}/wander_band{band:.0}.png").as_ref(),
                &px,
                w,
                h,
            )
            .unwrap();
        }
    }
}
