//! What lies in the way in the endless mine (round `mine-obstacles`), met with the cart's own
//! step: everything on single track can be passed, by whoever comes slowest and fastest, in both
//! modes of the game; and whoever does nothing about it comes to grief there.

use minecart_gen::camera::par_rows;
use minecart_gen::mine::in_way::What;
use minecart_gen::mine::net::{Net, Ways};
use minecart_gen::mine::{grade_at, Dug, End, Id, Places, Settings};
use minecart_gen::track::{Closed, SpeedModel, Thing, Track};
use minecart_sim::bot::{drive, four_wheel_lean, BotParams};
use minecart_sim::{step, CartInput, CartState, DerailCause, Mode, RollMode, SimParams};

const DT: f64 = 1.0 / 120.0;
/// Metres before a thing at which the cart begins, and after it at which it has passed.
const BEFORE: f64 = 90.0;
const AFTER: f64 = 25.0;
/// The slowest and the fastest one comes along, over the usual speed there.
const SPEEDS: [f64; 2] = [0.85, 1.15];

fn usual(depth: f64) -> f64 {
    let m = SpeedModel::default();
    let g = grade_at(depth).to_radians();
    ((m.gravity * g.sin() - m.c_rr * m.gravity * g.cos()) / m.c_drag).sqrt()
}

/// Rides at one thing from `z0` to `z1` of a line, along it. `Err`: how the cart came off, and how
/// many metres past its beginning.
fn meet(
    net: &Net,
    dug: &Dug,
    line: usize,
    (z0, z1): (f64, f64),
    fast: f64,
    mode: RollMode,
    leans: bool,
) -> Result<(), (DerailCause, f64)> {
    let from = (z0 - BEFORE).max(0.0);
    come(
        net,
        dug,
        line,
        (line, from, from),
        (z0, z1),
        fast,
        mode,
        leans,
    )
}

/// Where one comes from to a spot of a line: from further back on it; or, where a boulder of a dead
/// end choice lies on the way (a real track that is blocked), by the lines that join behind that.
fn ways_to(dug: &Dug, line: usize, z: f64) -> Vec<(usize, f64, f64)> {
    let from = (z - BEFORE).max(0.0);
    let shut = (dug.stops.iter())
        .filter(|x| x.0 == line && x.1 < z && x.1 > from - 10.0)
        .map(|x| x.1)
        .fold(f64::NEG_INFINITY, f64::max);
    if shut == f64::NEG_INFINITY {
        return vec![(line, from, from)];
    }
    (dug.lines.iter().enumerate())
        .filter_map(|(k, l)| match l.to {
            End::On(m, x) if m == line && x > shut && x < z => {
                let run = l.len.min(x).min(BEFORE);
                Some((k, l.len - run, x - run))
            }
            _ => None,
        })
        .collect()
}

/// The same from any spot from which one comes there: a line, the metre along it, and what that
/// is in metres of the thing's own line.
#[allow(clippy::too_many_arguments)]
fn come(
    net: &Net,
    dug: &Dug,
    line: usize,
    (on, at, from): (usize, f64, f64),
    (z0, z1): (f64, f64),
    fast: f64,
    mode: RollMode,
    leans: bool,
) -> Result<(), (DerailCause, f64)> {
    let params = SimParams {
        roll_mode: mode,
        ..SimParams::default()
    };
    let bot = BotParams::default();
    let v = fast * usual(-dug.lines[line].start.pos.y);
    let mut track = Track::new();
    let mut ways = Ways::new(net, (dug.id, on), at, from, v, 0.0).unwrap();
    ways.maintain(net, &mut track, from);
    let mut st = CartState::at_speed(from + 0.5, v);
    let mut report = Default::default();
    while st.s < (z1 + AFTER).min(dug.lines[line].len - 1.0) {
        ways.maintain(net, &mut track, st.s);
        while let Some(sw) = track
            .next_switch()
            .copied()
            .filter(|x| x.frog_s < st.s + 2.0)
        {
            ways.choose(&mut track, sw.id, 0.0, 0.12).unwrap();
        }
        let input = if leans {
            drive(&track, &st, &report, &params, &bot).0
        } else {
            CartInput {
                lean: four_wheel_lean(&params, &report),
                brake: 0.0,
            }
        };
        report = step(&mut st, &input, &params, &track, DT);
        if st.mode == Mode::Derailed {
            return Err((st.derail_cause.unwrap(), st.s - z0));
        }
    }
    Ok(())
}

#[test]
fn whatever_lies_in_the_way_can_be_passed() {
    let ids: Vec<(u64, Id)> = (1..=12)
        .flat_map(|seed| (0..6).map(move |k| (seed, (k % 2, k / 2 % 2, 1 + 2 * k))))
        .collect();
    let rows = par_rows(ids.len(), |i| {
        let (seed, id) = ids[i];
        let dug = Places::new(seed).dig(id, &Settings::default());
        let net = Net::of([&dug]).expect("a net");
        let mut out = Vec::new();
        for (line, what) in &dug.in_way {
            let What::Passed(w) = what else { continue };
            let rocks = matches!(w.thing, Thing::Rocks { .. });
            for from in ways_to(&dug, *line, w.z0) {
                for mode in [RollMode::Kinematic, RollMode::Physical] {
                    for fast in SPEEDS {
                        let [with, without] = [true, false]
                            .map(|x| come(&net, &dug, *line, from, (w.z0, w.z1), fast, mode, x));
                        let here = format!(
                            "mine {seed} {id:?} line {line} at {:.0} m from {from:?}, {mode:?} {fast}, {:?}",
                            w.z0, w.thing
                        );
                        out.push((rocks, here, with, without));
                    }
                }
            }
        }
        out
    });
    let all: Vec<_> = rows.into_iter().flatten().collect();
    for rocks in [false, true] {
        let of = || all.iter().filter(|x| x.0 == rocks);
        println!(
            "{}: {} rides, {} came off, {} passed without a lean",
            if rocks { "rocks" } else { "missing rails" },
            of().count(),
            of().filter(|x| x.2.is_err()).count(),
            of().filter(|x| x.3.is_ok()).count()
        );
    }
    let off: Vec<_> = all.iter().filter(|x| x.2.is_err()).collect();
    let free: Vec<_> = all.iter().filter(|x| x.3.is_ok()).collect();
    off.iter().for_each(|x| println!("off: {} {:?}", x.1, x.2));
    free.iter()
        .for_each(|x| println!("without a lean: {}", x.1));
    assert!(all.len() > 200 && off.is_empty() && free.is_empty());
}

/// Fallen rocks are passed by whoever comes onto their line shortly before them, too. (Found in a
/// hidden ride, 2026-12-27: a line joined 5 m before rocks, and its bend threw the cart off.)
#[test]
fn rocks_are_passed_by_whoever_joins_before_them() {
    // (`MINECART_JOINS=1-9` looks at other mines.)
    let asked = std::env::var("MINECART_JOINS").ok();
    let (a, b) = asked.as_deref().map_or((1, 3), |n| {
        let (a, b) = n.split_once('-').expect("from-to");
        (a.parse().unwrap(), b.parse().unwrap())
    });
    let ids: Vec<(u64, Id)> = (a..=b)
        .flat_map(|seed: u64| (-1..=1).flat_map(move |x| (-1..=1).map(move |y| (seed, x, y))))
        .flat_map(|(seed, x, y)| [1, 3, 5, 8, 11].map(|z| (seed, (x, y, z))))
        .collect();
    let rows = par_rows(ids.len(), |i| {
        let (seed, id) = ids[i];
        let dug = Places::new(seed).dig(id, &Settings::default());
        let net = Net::of([&dug]).expect("a net");
        let mut out = Vec::new();
        let mut rocks = 0;
        for (line, what) in &dug.in_way {
            let What::Passed(w) = what else { continue };
            if !matches!(w.thing, Thing::Rocks { .. }) {
                continue;
            }
            rocks += 1;
            for (k, l) in dug.lines.iter().enumerate() {
                let End::On(m, x) = l.to else { continue };
                if m != *line || x > w.z1 || x < w.z0 - 70.0 {
                    continue;
                }
                let run = l.len.min(x).min(60.0);
                let from = (k, l.len - run, x - run);
                for mode in [RollMode::Kinematic, RollMode::Physical] {
                    for fast in SPEEDS {
                        let end = come(&net, &dug, *line, from, (w.z0, w.z1), fast, mode, true);
                        let here = format!("mine {seed} {id:?} line {line} at {:.0} m", w.z0);
                        out.push((w.z0 - x, here, mode, fast, end));
                    }
                }
            }
        }
        (rocks, out)
    });
    let rocks: usize = rows.iter().map(|x| x.0).sum();
    let all: Vec<_> = rows.into_iter().flat_map(|x| x.1).collect();
    println!("{rocks} falls of rock");
    for (lo, hi) in [(-9.0, 15.0), (15.0, 30.0), (30.0, 45.0), (45.0, 70.0)] {
        let of = || all.iter().filter(|x| x.0 >= lo && x.0 < hi);
        for mode in [RollMode::Kinematic, RollMode::Physical] {
            let off = of().filter(|x| x.2 == mode && x.4.is_err()).count();
            let n = of().filter(|x| x.2 == mode).count();
            println!("joined {lo} to {hi} m before, {mode:?}: {n} rides, {off} came off");
        }
    }
    let off: Vec<_> = all.iter().filter(|x| x.4.is_err()).collect();
    off.iter().for_each(|x| println!("off: {x:?}"));
    // (The rule leaves few ways that join near rocks: that there are rocks is what counts.)
    assert!(rocks > 20 && !all.is_empty() && off.is_empty());
}

/// Whoever stays on a track with a boulder or a cart full of TNT, or whose rails just end, ends
/// there: at the buffer stop before the boulder, where the bare one's rails leave their line, at
/// the cart's near end, or by running off the last rail; and nowhere before.
#[test]
fn a_closed_track_ends_the_ride() {
    let ids: Vec<(u64, Id)> = (1..=12)
        .flat_map(|seed| (0..6).map(move |k| (seed, (k % 2, k / 2 % 2, 1 + 2 * k))))
        .collect();
    let rows = par_rows(ids.len(), |i| {
        let (seed, id) = ids[i];
        let dug = Places::new(seed).dig(id, &Settings::default());
        let net = Net::of([&dug]).expect("a net");
        let mut out = Vec::new();
        for (line, what) in &dug.in_way {
            let What::Closed(s) = what else { continue };
            let first = s.hazards().next().expect("something closes it");
            for fast in SPEEDS {
                let end = meet(
                    &net,
                    &dug,
                    *line,
                    (first.s0, first.s0),
                    fast,
                    RollMode::Physical,
                    false,
                );
                let here = format!("mine {seed} {id:?} line {line} {s:?} at {fast}: {end:?}");
                let (kind, cause) = match s.what {
                    Closed::RailsEnd(_) => (2, DerailCause::RanOffEnd),
                    Closed::Tnt(_) => (3, DerailCause::HitTntCart),
                    _ if s.stop_face().is_some() => (0, DerailCause::HitBufferStop),
                    _ => (1, DerailCause::HitBoulder),
                };
                let good =
                    matches!(end, Err((why, past)) if why == cause && (-0.1..1.0).contains(&past));
                out.push((kind, good, here));
            }
        }
        out
    });
    let all: Vec<_> = rows.into_iter().flatten().collect();
    let n = [0, 1, 2, 3].map(|kind| all.iter().filter(|x| x.0 == kind).count());
    println!(
        "rides at a boulder: {} behind a stop, {} bare; at rails that end: {}; at TNT carts: {}",
        n[0], n[1], n[2], n[3]
    );
    let wrong: Vec<_> = all.iter().filter(|x| !x.1).collect();
    wrong.iter().for_each(|x| println!("{}", x.2));
    assert!(n.iter().all(|n| *n > 0) && wrong.is_empty());
}
