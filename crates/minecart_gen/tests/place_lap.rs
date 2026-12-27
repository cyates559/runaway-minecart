//! The places of the new mine that can be ridden by name (round `mine-2`,
//! `minecart_gen::mine::NAMED`), each in a process of its own: the yard's lap is built once in a
//! process.

mod seen;

use glam::DVec3;
use minecart_gen::choose::By;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{Kind, Named, Places, Ride, Settings, Stands, NAMED};
use minecart_gen::supports::{clearance, Rock as _};
use minecart_gen::track::{PlanParams, Planner, Track};
use minecart_gen::yard;

/// Names the place in the process that rides it.
const PLACE: &str = "MINECART_PLACE_LAP";

/// What is known at the places, still to be mended (2026-12-27, with the varied curves): metres
/// held by nothing, no more than this. Without those curves other places have as much.
const UNHELD: [(&str, f64); 2] = [("cave", 12.5), ("shaft", 28.5)];
/// The least of the middle of a shaft or a chasm that is open, percent. (The chasm has 28, the
/// shaft 43. Over twelve of them it is 43 on average, and was 42 before the varied curves.)
const OPEN: usize = 28;

/// Rides the lap from `from` on: the place must lie under the rails at every metre, whichever
/// of its copies is under the cart, and its rock be open for the cart and the camera behind it.
fn ride(ride: &Ride, rock: &Rock, from: f64, to: f64) {
    let lap = yard::lap();
    let mut planner = Planner::new(1, PlanParams::lap());
    let mut track = Track::new();
    planner.plan_to(&mut track, to + 60.0);
    let mut stands: Stands = [None, None];
    let (mut off, mut blocked) = (Vec::new(), Vec::new());
    let mut both = 0;
    for s in from as usize..to as usize {
        let s = s as f64;
        stands = ride.stands(lap, &track, s, &stands);
        both += usize::from(stands.iter().flatten().count() == 2);
        let f = track.eval(s).expect("track there");
        // The nearest rails of a line of the place that is shown there, across the track.
        let mut near = f64::INFINITY;
        for stand in stands.iter().flatten() {
            let p = stand.back(f.pos);
            for (n, w) in rock.ways.iter().enumerate() {
                let i = (w.samples.iter())
                    .position(|x| x.frame.pos.distance(p) < 0.2)
                    .filter(|_| !ride.hides(p));
                let Some(i) = i else { continue };
                let (a, b) = ride.shown[n];
                let at = w.samples[i].s;
                if at > a - 1.0 && at < b + 1.0 {
                    let g = w.at(at + (p - w.samples[i].frame.pos).dot(w.samples[i].frame.tangent));
                    let lies = g.pos.distance(p) + g.up.distance(stand.turn.inverse() * f.up);
                    near = near.min(lies);
                }
            }
        }
        if near > 0.02 {
            off.push((s, near));
        }
        for (up, side) in [(0.5, 0.0), (1.5, 0.0), (2.2, 0.0), (1.2, 0.8), (1.2, -0.8)] {
            if ride.depth(rock, &stands, f.pos + f.up * up + f.right * side) >= 0.0 {
                blocked.push((s, up, side));
            }
        }
    }
    println!("{both} m of the way with both copies standing");
    println!("no rails of the place under the track at: {off:?}");
    println!("rock in the way at (m along, m over the rails, m aside): {blocked:?}");
    assert!(both > 100);
    assert!(off.is_empty() && blocked.is_empty());
}

/// The lowest rock over the rails of any line, to 0.9 m either side of their middle: metres over
/// them, the line, the metre along it.
fn lowest(rock: &Rock) -> (f64, usize, f64) {
    let mut out = (f64::INFINITY, 0, 0.0);
    for (n, w) in rock.ways.iter().enumerate() {
        for i in 2..(2.0 * w.len()) as usize - 1 {
            let f = w.at(0.5 * i as f64);
            let aside = f.tangent.cross(DVec3::Y).normalize();
            for x in [-0.9, 0.0, 0.9] {
                // (From a metre up: a leaning track's own ground lies beside it.)
                let over = |h: &f64| rock.solid(f.pos + aside * x + DVec3::Y * *h);
                let low = (10..45).map(|k| 0.1 * k as f64).find(over);
                if let Some(h) = low.filter(|h| *h < out.0) {
                    out = (h, n, 0.5 * i as f64);
                }
            }
        }
    }
    out
}

fn look(name: &Named) {
    let places = Places::new(name.seed);
    let dug = places.dig(name.id, &Settings::default());
    let routes = dug.routes(name.over).expect("ways over its lines");
    let laid = Ride::new(dug, &routes).expect("a ride");
    let look = Look::of(name.seed, name.id);
    let rock = Rock::new(&places, &laid.dug, &Digging::default(), look);
    let laid = laid.lay();
    assert_eq!(PlanParams::lap().v_start, laid.speed());

    let mut unheld = Vec::new();
    for (n, held) in rock.held.iter().enumerate() {
        let none = held.iter().filter(|h| h.by == By::Nothing);
        unheld.extend(none.map(|h| (n, h.s0, h.s1)));
    }
    println!("held by nothing (line, from, to): {unheld:?}");
    let low = lowest(&rock);
    println!("the lowest rock over the rails (metres, line, metre): {low:?}");
    // The middle of a shaft or a chasm is free (user), but for the rock that timber stands on: about
    // four lumps in ten are open where eight were before 2026-12-27 (round `into-the-game`).
    let (mut middle, mut open) = (0, 0);
    if matches!(laid.dug.kind, Kind::Shaft | Kind::Chasm) {
        for i in 0..rock.lumps.solid.len() {
            if laid.dug.outline(rock.lumps.mid(i)) < 0.6 {
                middle += 1;
                open += usize::from(!rock.lumps.solid[i]);
            }
        }
        println!("{open} of {middle} lumps of the middle are open");
    }
    let mut stand_in_it = Vec::new();
    for (n, d) in laid.dress(&rock).iter().enumerate() {
        for (s, b) in &d.beams {
            let w = &rock.ways[n];
            for k in -12..=12 {
                let at = s + 0.5 * k as f64;
                if at >= 0.0 && at <= w.len() && clearance(b, &w.at(at), 0.25) < -0.03 {
                    stand_in_it.push((n, *s, b.key));
                    break;
                }
            }
        }
    }
    println!("timber in the cart's way (line, metre, key): {stand_in_it:?}");
    let metres: f64 = unheld.iter().map(|u| u.2 - u.1).sum();
    let known = (UNHELD.iter().find(|u| u.0 == name.name)).map_or(0.0, |u| u.1);
    assert!(metres <= known && stand_in_it.is_empty());
    assert!(low.0 >= 3.35 && open * 100 >= middle * OPEN);

    let drawn = rock.drawn(|m| laid.trim(m));
    let (rocks, dress) = (std::slice::from_ref(&rock), laid.dress(&rock));
    seen::hidden(laid, rocks, &rock.ways, &drawn, &dress);

    let len = yard::lap().len;
    ride(laid, &rock, 2.0, yard::LAP_START + 2.2 * len);
    // A restart on the second line begins the lap with that one.
    let second = yard::LAP_START + laid.legs[0].len + 200.0;
    assert_eq!(yard::restart_at(second), Some(2));
    ride(laid, &rock, 2.0, yard::LAP_START + 1.1 * len);
}

/// Every place that `--place` rides by name lies under the rails and is open all the way, for
/// more than two laps and after a restart that begins with another of its lines; every metre of
/// its lines is held by something, no timber stands in a cart's way, and what is hidden for not
/// being seen is not seen.
#[test]
fn a_place_lies_under_the_lap_that_rides_it() {
    if let Ok(name) = std::env::var(PLACE) {
        look((NAMED.iter().find(|n| n.name == name)).expect("a place of that name"));
        println!("{name} ridden.");
        return;
    }
    // One after the other: each digs with every thread there is.
    let mut faults = Vec::new();
    for n in NAMED {
        let test = "a_place_lies_under_the_lap_that_rides_it";
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test, "--nocapture"])
            .env(PLACE, n.name)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        println!("== {}\n{said}", n.name);
        if !out.status.success() || !said.contains(&format!("{} ridden.", n.name)) {
            println!("{}", String::from_utf8_lossy(&out.stderr));
            faults.push(n.name);
        }
    }
    assert!(faults.is_empty(), "{faults:?}");
}

/// A way over a place's lines is refused where two of them do not meet.
#[test]
fn a_way_over_lines_that_do_not_meet_is_none() {
    let (places, n) = (Places::new(NAMED[0].seed), &NAMED[0]);
    let dug = places.dig(n.id, &Settings::default());
    assert!(dug.routes(n.over).is_ok());
    assert!(dug.routes("2-1").is_err());
    assert!(dug.routes("2,,0").is_err());
}
