//! What lies in the way in the endless mine (round `mine-obstacles`), met with the cart's own
//! step: everything on single track can be passed, by whoever comes slowest and fastest, in both
//! modes of the game; and whoever does nothing about it comes to grief there.

use minecart_gen::camera::par_rows;
use minecart_gen::mine::in_way::What;
use minecart_gen::mine::net::{Net, Ways};
use minecart_gen::mine::{grade_at, Dug, Id, Places, Settings};
use minecart_gen::track::{SpeedModel, Thing, Track};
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

/// Rides at one thing from `z0` to `z1` of a line. `Err`: how the cart came off, and how many
/// metres past its beginning.
fn meet(
    net: &Net,
    dug: &Dug,
    line: usize,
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
    let from = (z0 - BEFORE).max(0.0);
    let v = fast * usual(-dug.lines[line].start.pos.y);
    let mut track = Track::new();
    let mut ways = Ways::new(net, (dug.id, line), from, from, v, 0.0).unwrap();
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
            for mode in [RollMode::Kinematic, RollMode::Physical] {
                for fast in SPEEDS {
                    let [with, without] =
                        [true, false].map(|x| meet(&net, &dug, *line, (w.z0, w.z1), fast, mode, x));
                    let here = format!(
                        "mine {seed} {id:?} line {line} at {:.0} m, {mode:?} {fast}, {:?}",
                        w.z0, w.thing
                    );
                    out.push((rocks, here, with, without));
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

/// Whoever stays on a lane with a boulder ends there: at the buffer stop before it, or where the
/// bare one's rails leave their line; and nowhere before.
#[test]
fn a_boulder_ends_the_ride() {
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
                let good = matches!(end, Err((_, past)) if (-0.1..1.0).contains(&past));
                out.push((s.stop_face().is_some(), good, here));
            }
        }
        out
    });
    let all: Vec<_> = rows.into_iter().flatten().collect();
    let n = [true, false].map(|warned| all.iter().filter(|x| x.0 == warned).count());
    println!("rides at a boulder: {} behind a stop, {} bare", n[0], n[1]);
    let wrong: Vec<_> = all.iter().filter(|x| !x.1).collect();
    wrong.iter().for_each(|x| println!("{}", x.2));
    assert!(n[0] > 0 && n[1] > 0 && wrong.is_empty());
}
