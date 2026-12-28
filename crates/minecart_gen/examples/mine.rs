//! The new mine, counted (round `mine-1`): how many ways in get a way on, how often a line
//! splits, how much it winds and how fast it is, by kind of place.
//!
//! ```text
//! cargo run --release -p minecart_gen --example mine -- --seed 3 --n 4 --layers 2:7 --threads 4
//! ```
//!
//! "Riders by chance" is worked out, not ridden: compare settings by that line, on the same
//! seeds. Rides by chance differ by a third from one seed to the next.
//!
//! `--rides 8 --km 6` rides from line to line instead, choosing by chance, and digs only the
//! places it comes to: how often a choice comes, and how far the average speed over any
//! minute is from the usual one of its depth.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use std::collections::HashMap;

use minecart_gen::mine::{grade_at, Dug, End, Highlight, Id, Kind, Places, Settings, Small};
use minecart_gen::rng::Rng;
use minecart_gen::track::{Band, Sample, SpeedModel, Turtle};

fn arg(name: &str) -> Option<String> {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1)
}
fn num(name: &str, or: f64) -> f64 {
    arg(name).and_then(|v| v.parse().ok()).unwrap_or(or)
}
fn at(v: &mut [f64], q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(((v.len() as f64 - 1.0).max(0.0) * q) as usize)
        .copied()
        .unwrap_or(f64::NAN)
}

/// Every place of a window, dug on several threads.
fn dig(seed: u64, ids: &[Id], set: &Settings, threads: usize) -> Vec<(Dug, f64)> {
    let (next, out) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let places = Places::new(seed);
                while let Some(&id) = ids.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let t = Instant::now();
                    let dug = places.dig(id, set);
                    let secs = t.elapsed().as_secs_f64();
                    out.lock().unwrap().push((dug, secs));
                }
            });
        }
    });
    let mut out = out.into_inner().unwrap();
    out.sort_by_key(|x| x.0.id);
    out
}

/// What a ride met.
#[derive(Default)]
struct Ridden {
    len: f64,
    choices: Vec<f64>,
    places: usize,
    /// Of them: with a highlight wanted, with one on the line come in by, with one at all.
    wanted: usize,
    on_door: usize,
    on_any: usize,
    /// The highlights ridden whole.
    highlights: Vec<Highlight>,
    merges: usize,
    /// Places to change lanes come to.
    changes: usize,
    stuck: bool,
    /// The average speed over each minute, over the usual there: no lean, and leaning right.
    minutes: Vec<(f64, f64)>,
    kinds: Vec<(Kind, f64)>,
}

fn usual(depth: f64) -> f64 {
    let m = SpeedModel::default();
    let g = grade_at(depth).to_radians();
    ((m.gravity * g.sin() - m.c_rr * m.gravity * g.cos()) / m.c_drag).sqrt()
}

fn ride(places: &Places, set: &Settings, start: Id, km: f64, rng: &mut Rng) -> Ridden {
    let mut out = Ridden::default();
    let mut id = start;
    let mut dug = places.dig(id, set);
    let Some(mut l) = dug
        .lines
        .iter()
        .position(|l| matches!(l.from, End::Door(d) if dug.is_in(d)))
    else {
        return out;
    };
    let mut s = 0.0;
    let mut way: Vec<Sample> = Vec::new();
    while out.len < km * 1000.0 {
        // On to the next switch, or to the end of the line.
        let line = &dug.lines[l];
        let next = dug
            .lines
            .iter()
            .enumerate()
            // (Nobody takes a dead end choice.)
            .filter(|x| x.1.to != End::Nowhere)
            .filter_map(|(i, x)| match x.from {
                End::On(m, t) if m == l && t > s + 1e-6 => Some((t, i)),
                _ => None,
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let to = next.map_or(line.len, |x| x.0);
        let mut at = line.start;
        for p in &line.pieces {
            let (w, e) = Turtle::integrate(at, p);
            at = e;
            way.extend(
                w.into_iter()
                    .skip(1)
                    .filter(|w| w.s > s && w.s <= to)
                    .map(|w| Sample {
                        s: out.len + w.s - s,
                        ..w
                    }),
            );
        }
        out.len += to - s;
        out.kinds.push((dug.kind, to - s));
        if let Some((h, a, b)) = line.highlight {
            if s <= a && b <= to {
                out.highlights.push(h);
            }
        }
        if let Some((t, i)) = next {
            if dug.lines[i].change {
                out.changes += 1;
            } else {
                out.choices.push(out.len);
            }
            (l, s) = if rng.chance(0.5) { (i, 0.0) } else { (l, t) };
            continue;
        }
        match line.to {
            End::On(m, t) => {
                out.merges += 1;
                (l, s) = (m, t);
            }
            End::Lane(_) | End::Nowhere => unreachable!("no way a rider takes"),
            End::Door(d) => {
                let door = dug.doors[d];
                id = door.lower;
                dug = places.dig(id, set);
                let on = dug.lines.iter().position(|l| {
                    matches!(l.from, End::Door(e) if dug.doors[e].upper == door.upper && dug.doors[e].lower == id)
                });
                let Some(on) = on else {
                    out.stuck = true;
                    break;
                };
                (l, s) = (on, 0.0);
                out.places += 1;
                out.wanted += usize::from(dug.highlight.is_some());
                out.on_door += usize::from(dug.lines[on].highlight.is_some());
                out.on_any += usize::from(dug.lines.iter().any(|l| l.highlight.is_some()));
            }
        }
    }
    if way.is_empty() {
        return out;
    }
    let v0 = usual(-way[0].frame.pos.y);
    let bands = SpeedModel::default().integrate(&way, Band { lo: v0, hi: v0 }, 1.0);
    let minute = |v: &dyn Fn(usize) -> f64| -> Vec<f64> {
        let (mut t, mut from, mut metres, mut want, mut v_out) =
            (0.0, 0usize, 0.0, 0.0, Vec::new());
        for i in 1..way.len() {
            let d = way[i].s - way[i - 1].s;
            t += d / v(i);
            metres += d;
            want += d / usual(-way[i].frame.pos.y);
            while t > 60.0 {
                v_out.push(want / t);
                // Ten seconds on.
                let mut cut = 0.0;
                while cut < 10.0 {
                    from += 1;
                    let d = way[from].s - way[from - 1].s;
                    cut += d / v(from);
                    metres -= d;
                    want -= d / usual(-way[from].frame.pos.y);
                }
                t -= cut;
            }
        }
        let _ = metres;
        v_out
    };
    let (lo, hi) = (
        minute(&|i| bands[i].lo.max(0.5)),
        minute(&|i| bands[i].hi.max(0.5)),
    );
    out.minutes = lo.into_iter().zip(hi).collect();
    out
}

fn rides(seed: u64, set: &Settings, n: usize, km: f64, threads: usize) {
    let (next, all) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    let clock = Instant::now();
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let places = Places::new(seed);
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= n {
                        break;
                    }
                    let start = (7 * i as i64, 3 * i as i64, num("from", 2.0) as i64);
                    let mut rng = Rng::new(seed, i as u64, 77);
                    let r = ride(&places, set, start, km, &mut rng);
                    all.lock().unwrap().push((i, r));
                }
            });
        }
    });
    let mut all = all.into_inner().unwrap();
    all.sort_by_key(|x| x.0);
    let len: f64 = all.iter().map(|x| x.1.len).sum();
    let choices: usize = all.iter().map(|x| x.1.choices.len()).sum();
    let mut gaps: Vec<f64> = all
        .iter()
        .flat_map(|x| x.1.choices.windows(2).map(|w| w[1] - w[0]))
        .collect();
    println!(
        "seed {seed}: {} rides, {:.1} km in {:.0} s; stuck {}; a choice every {:.0} m (middle gap {:.0}, nine in ten under {:.0}); merges {}",
        all.len(),
        len / 1000.0,
        clock.elapsed().as_secs_f64(),
        all.iter().filter(|x| x.1.stuck).count(),
        len / choices.max(1) as f64,
        at(&mut gaps, 0.5),
        at(&mut gaps, 0.9),
        all.iter().map(|x| x.1.merges).sum::<usize>()
    );
    for (name, f) in [("no lean", 0), ("leaning right", 1)] {
        let mut v: Vec<f64> = all
            .iter()
            .flat_map(|x| {
                x.1.minutes
                    .iter()
                    .map(move |m| if f == 0 { m.0 } else { m.1 })
            })
            .collect();
        let off = v.iter().filter(|x| (*x - 1.0).abs() > 0.1).count();
        println!(
            "  {name}: over a minute {:.2} to {:.2} of the usual, {:.2} in the middle; {:.1} % of {} minutes over 10 % off",
            at(&mut v, 0.0),
            at(&mut v, 1.0),
            at(&mut v, 0.5),
            100.0 * off as f64 / v.len().max(1) as f64,
            v.len()
        );
    }
    let met: Vec<Highlight> = all.iter().flat_map(|x| x.1.highlights.clone()).collect();
    let twice: usize = all
        .iter()
        .map(|x| x.1.highlights.windows(2).filter(|w| w[0] == w[1]).count())
        .sum();
    let mut sorts: HashMap<Highlight, usize> = HashMap::new();
    for h in &met {
        *sorts.entry(*h).or_default() += 1;
    }
    println!(
        "  highlights: {} in {} places (wanted in {}, on any line of {}, on the way in of {}), one every {:.0} m, the same twice in a row {twice} times: {sorts:?}",
        met.len(),
        all.iter().map(|x| x.1.places).sum::<usize>(),
        all.iter().map(|x| x.1.wanted).sum::<usize>(),
        all.iter().map(|x| x.1.on_any).sum::<usize>(),
        all.iter().map(|x| x.1.on_door).sum::<usize>(),
        len / met.len().max(1) as f64
    );
    let mut by: HashMap<Kind, f64> = HashMap::new();
    for (k, l) in all.iter().flat_map(|x| &x.1.kinds) {
        *by.entry(*k).or_default() += l / len * 100.0;
    }
    let mut by: Vec<_> = by.into_iter().collect();
    by.sort_by(|a, b| b.1.total_cmp(&a.1));
    println!(
        "  of the ride: {}",
        by.iter()
            .map(|(k, p)| format!("{k:?} {p:.0} %"))
            .collect::<Vec<_>>()
            .join(", ")
    );
}

/// The places as numbers for a page to draw: outlines, doors, and each line's spots.
fn write(out: &[(Dug, f64)], path: &str) {
    let mut s = String::from("[");
    for (n, (d, _)) in out.iter().enumerate() {
        let h = &d.heart;
        s += &format!(
            "{}{{\"id\":[{},{},{}],\"kind\":\"{:?}\",\"c\":[{:.1},{:.1},{:.1}],\"heart\":[{:.1},{:.1},{:.1},{:.3}],\"lines\":[",
            if n > 0 { "," } else { "" }, d.id.0, d.id.1, d.id.2, d.kind,
            h.c.x, h.c.y, h.c.z, h.a, h.b, h.h, h.psi
        );
        for (i, l) in d.lines.iter().enumerate() {
            let door = |e: End| matches!(e, End::Door(_));
            s += &format!(
                "{}{{\"from\":{},\"to\":{},\"len\":{:.0},\"way\":[",
                if i > 0 { "," } else { "" },
                door(l.from),
                door(l.to),
                l.len
            );
            for (j, w) in l.way.iter().enumerate() {
                s += &format!(
                    "{}[{:.2},{:.2},{:.2}]",
                    if j > 0 { "," } else { "" },
                    w.at.x - h.c.x,
                    w.at.y - h.c.y,
                    w.at.z - h.c.z
                );
            }
            s += "]}";
        }
        s += "]}";
    }
    s += "]";
    std::fs::write(path, s).expect("the page's numbers");
}

/// Riders come in by every way in alike and take either way at each split: how many metres
/// they ride through a place, how many splits they come to and how many highlights and small
/// drops and humps they ride, for each rider. Worked out, not ridden, so it holds still where rides by chance do not.
fn flow(dug: &Dug) -> Option<[f64; 5]> {
    enum What {
        Begin(usize),
        End(usize),
        Special(usize, f64),
        Small(usize, f64),
    }
    // Track only goes down, so whatever is higher comes first.
    let mut all: Vec<(f64, What)> = Vec::new();
    for (i, l) in (dug.lines.iter().enumerate()).filter(|x| x.1.to != End::Nowhere) {
        all.push((l.start.pos.y, What::Begin(i)));
        all.push((l.way.last()?.at.y, What::End(i)));
        if let Some((_, a, _)) = l.highlight {
            let w = l.way.iter().find(|w| w.s >= a)?;
            all.push((w.at.y, What::Special(i, w.s)));
        }
        for &(_, a, _) in &l.small {
            let w = l.way.iter().find(|w| w.s >= a)?;
            all.push((w.at.y, What::Small(i, w.s)));
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    // Riders on each line, and the metre they have come to.
    let mut now = vec![(0.0_f64, 0.0_f64); dug.lines.len()];
    let (mut riders, mut out) = (0.0, [0.0; 5]);
    for (_, what) in all {
        match what {
            What::Begin(i) => match dug.lines[i].from {
                End::Door(_) | End::Lane(_) | End::Nowhere => {
                    now[i].0 += 1.0;
                    riders += 1.0;
                }
                End::On(m, s) => {
                    out[0] += now[m].0 * (s - now[m].1);
                    out[if dug.lines[i].change { 4 } else { 1 }] += now[m].0;
                    now[m] = (now[m].0 / 2.0, s);
                    now[i].0 += now[m].0;
                }
            },
            What::End(i) => {
                out[0] += now[i].0 * (dug.lines[i].len - now[i].1);
                if let End::On(m, s) = dug.lines[i].to {
                    out[0] += now[m].0 * (s - now[m].1);
                    now[m] = (now[m].0 + now[i].0, s);
                }
            }
            What::Special(i, s) => {
                out[0] += now[i].0 * (s - now[i].1);
                out[2] += now[i].0;
                now[i].1 = s;
            }
            What::Small(i, s) => {
                out[0] += now[i].0 * (s - now[i].1);
                out[3] += now[i].0;
                now[i].1 = s;
            }
        }
    }
    (riders > 0.0).then(|| out.map(|x| x / riders))
}

fn main() {
    let d = Settings::default();
    let set = Settings {
        tries: num("tries", d.tries as f64) as usize,
        keep: num("keep", d.keep as f64) as usize,
        split_every: num("split", d.split_every),
        bare: num("bare", d.bare),
        off: num("off", d.off),
        roads: num("roads", d.roads as f64) as usize,
        ..d
    };
    let (seed, n) = (num("seed", 3.0) as u64, num("n", 3.0) as i64);
    if let Some(r) = arg("rides") {
        return rides(
            seed,
            &set,
            r.parse().unwrap(),
            num("km", 6.0),
            num("threads", 4.0) as usize,
        );
    }
    let layers = arg("layers").unwrap_or("2:5".into());
    let (a, b) = layers.split_once(':').expect("--layers from:to");
    let layers = a.parse::<i64>().unwrap()..b.parse::<i64>().unwrap();
    let ids: Vec<Id> = (0..n)
        .flat_map(|i| (0..n).map(move |j| (i, j)))
        .flat_map(|(i, j)| layers.clone().map(move |k| (i, j, k)))
        .collect();
    // `--only Tunnels`: places of one kind.
    let ids: Vec<Id> = match arg("only") {
        Some(k) => {
            let places = Places::new(seed);
            let of = |id: &Id| k.split(',').any(|k| format!("{:?}", places.kind(*id)) == k);
            ids.into_iter().filter(of).collect()
        }
        None => ids,
    };
    let clock = Instant::now();
    let out = dig(seed, &ids, &set, num("threads", 4.0) as usize);
    if let Some(path) = arg("json") {
        write(&out, &path);
    }
    let count = |f: &dyn Fn(&Dug) -> usize| out.iter().map(|x| f(&x.0)).sum::<usize>();
    let ins = count(&|d| (0..d.doors.len()).filter(|&i| d.is_in(i)).count());
    let outs = count(&|d| d.doors.len()) - ins;
    let bad = count(&|d| d.unserved.iter().filter(|&&i| d.is_in(i)).count());
    let bad_out = count(&|d| d.unserved.len()) - bad;
    let mut secs: Vec<f64> = out.iter().map(|x| x.1).collect();
    println!(
        "seed {seed}, {} places in {:.0} s; a place {:.2} s in the middle, {:.2} at most",
        out.len(),
        clock.elapsed().as_secs_f64(),
        at(&mut secs, 0.5),
        at(&mut secs, 1.0)
    );
    println!("doors in {ins}, without a way on {bad}; doors out {outs}, without a line {bad_out}");
    println!("kind      places  lines  through  track m  splits  a split every  winds: a tenth / middle / nine tenths  speed no lean / leaning  time");
    for kind in [
        None,
        Some(Kind::Cavern),
        Some(Kind::Chasm),
        Some(Kind::Shaft),
        Some(Kind::Tunnels),
    ] {
        let of: Vec<&(Dug, f64)> = out
            .iter()
            .filter(|x| kind.is_none_or(|k| x.0.kind == k))
            .collect();
        let lines: Vec<_> = of.iter().flat_map(|x| &x.0.lines).collect();
        let track: f64 = lines.iter().map(|l| l.len).sum();
        let splits = lines
            .iter()
            .filter(|l| matches!(l.from, End::On(..)) && !l.change)
            .count();
        let through: Vec<_> = lines
            .iter()
            .filter(|l| matches!((l.from, l.to), (End::Door(_), End::Door(_))))
            .collect();
        let mut w: Vec<f64> = through.iter().map(|l| l.winds).collect();
        let mean = |f: &dyn Fn(&minecart_gen::mine::Line) -> f64| {
            lines.iter().map(|l| f(l) * l.len).sum::<f64>() / track.max(1.0)
        };
        println!(
            "{:<9} {:>6} {:>6} {:>8} {:>8.0} {:>7} {:>13.0}   {:>6.0} {:>6.0} {:>6.0} {:>20.2} {:.2} {:>8.2}",
            kind.map_or("all".into(), |k| format!("{k:?}")),
            of.len(),
            lines.len(),
            through.len(),
            track,
            splits,
            track / splits.max(1) as f64,
            at(&mut w, 0.1),
            at(&mut w, 0.5),
            at(&mut w, 0.9),
            mean(&|l| l.speed.0),
            mean(&|l| l.speed.1),
            of.iter().map(|x| x.1).sum::<f64>() / of.len().max(1) as f64,
        );
    }
    let flows: Vec<[f64; 5]> = out.iter().filter_map(|x| flow(&x.0)).collect();
    let sum = |i: usize| flows.iter().map(|f| f[i]).sum::<f64>();
    println!(
        "riders by chance: {:.1} km through {} places, {:.2} splits and {:.2} highlights; a split every {:.0} m, a highlight every {:.0} m; {:.2} small drops and humps, one every {:.0} m; {:.2} places to change lanes, one every {:.0} m",
        sum(0) / 1000.0,
        flows.len(),
        sum(1),
        sum(2),
        sum(0) / sum(1),
        sum(0) / sum(2),
        sum(3),
        sum(0) / sum(3),
        sum(4),
        sum(0) / sum(4)
    );
    // Lanes: the stretch from where two run side by side to where they last do.
    for kind in [Kind::Tunnels, Kind::Cavern] {
        let of: Vec<&Dug> = out
            .iter()
            .map(|x| &x.0)
            .filter(|d| d.kind == kind)
            .collect();
        let with: Vec<&&Dug> = of.iter().filter(|d| !d.lanes.is_empty()).collect();
        let mut long: Vec<f64> = Vec::new();
        let mut counts: HashMap<String, usize> = HashMap::new();
        for d in &with {
            let on = |z: f64| {
                let here = |l: &&minecart_gen::mine::Lane| z >= l.at && z <= l.at + l.to - l.from;
                d.lanes.iter().filter(here).count()
            };
            let many: Vec<usize> = (0..300).map(|z| on(z as f64)).collect();
            long.push(many.iter().filter(|n| **n > 1).count() as f64);
            let mut runs = many.clone();
            runs.dedup();
            let runs: Vec<String> = runs
                .iter()
                .filter(|n| **n > 0)
                .map(|n| n.to_string())
                .collect();
            *counts.entry(runs.join("-")).or_default() += 1;
        }
        println!(
            "{kind:?} with lanes: {:?}",
            with.iter()
                .map(|d| (d.id, d.lanes.len(), d.stops.len()))
                .collect::<Vec<_>>()
        );
        let changes: usize = with
            .iter()
            .map(|d| d.lines.iter().filter(|l| l.change).count())
            .sum();
        let stops: usize = with.iter().map(|d| d.stops.len()).sum();
        println!(
            "lanes in {} of {} {kind:?}: side by side for {:.0} m in the middle ({:.0} to {:.0}); {changes} changes, {stops} closed; lanes along the way {counts:?}",
            with.len(), of.len(), at(&mut long, 0.5), at(&mut long, 0.0), at(&mut long, 1.0)
        );
    }
    // Metres of a ride for one choice, forks and changes of lane together (user, 2026-12-24:
    // the same at every depth).
    for kind in [
        None,
        Some(Kind::Cavern),
        Some(Kind::Chasm),
        Some(Kind::Shaft),
        Some(Kind::Tunnels),
    ] {
        let of = out
            .iter()
            .map(|x| &x.0)
            .filter(|d| kind.is_none_or(|k| d.kind == k));
        let (mut n, mut m, mut track, mut choices) = (0.0, 0.0, 0.0, 0.0);
        for (d, f) in of.filter_map(|d| flow(d).map(|f| (d, f))) {
            n += 1.0;
            m += f[0];
            choices += f[1] + f[4];
            track += d.lines.iter().map(|l| l.len).sum::<f64>();
        }
        if n > 0.0 {
            println!(
                "choices {:<8} {n:>3} places: one every {:.0} m ({choices:.1} in {m:.0} m); {:.0} m of track a place",
                kind.map_or("all".into(), |k| format!("{k:?}")),
                m / choices,
                track / n
            );
        }
    }
    for what in [Small::Drop, Small::Hump] {
        let of = |l: &minecart_gen::mine::Line| l.small.iter().filter(|x| x.0 == what).count();
        println!(
            "{what:?}: {} laid",
            count(&|d| d.lines.iter().map(of).sum())
        );
    }
    let mut gaps: Vec<f64> = Vec::new();
    for p in out.iter().flat_map(|x| &x.0.lines).flat_map(|l| &l.pieces) {
        if let Some((a, b)) = p.gap_span() {
            gaps.push(b - a);
        }
    }
    println!("gaps in the track, metres: {gaps:.1?}");
    // The highlights: how many places would like each, and how many lines through them have it.
    for h in [
        Highlight::Slalom,
        Highlight::Zigzag,
        Highlight::Knot,
        Highlight::Spiral,
        Highlight::Plunge,
        Highlight::Corkscrew,
        Highlight::Hump,
        Highlight::Jump,
    ] {
        let of: Vec<&Dug> = out
            .iter()
            .map(|x| &x.0)
            .filter(|d| d.highlight == Some(h))
            .collect();
        let through = |d: &Dug| {
            d.lines
                .iter()
                .filter(|l| matches!((l.from, l.to), (End::Door(_), End::Door(_))))
                .count()
        };
        let has = |d: &Dug| d.lines.iter().filter(|l| l.highlight.is_some()).count();
        println!(
            "{h:?}: {} places, {} have it; {} of {} lines through",
            of.len(),
            of.iter().filter(|d| has(d) > 0).count(),
            of.iter().map(|d| has(d)).sum::<usize>(),
            of.iter().map(|d| through(d)).sum::<usize>()
        );
    }
    println!(
        "no highlight wanted: {} places",
        out.iter().filter(|x| x.0.highlight.is_none()).count()
    );
}
