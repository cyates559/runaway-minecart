//! The places of the new mine that can be ridden by name (round `mine-2`,
//! `minecart_gen::mine::NAMED`), each in a process of its own: the yard's lap is built once in a
//! process.

use std::collections::HashMap;

use glam::DVec3;
use minecart_gen::camera::par_rows;
use minecart_gen::choose::By;
use minecart_gen::mine::rock::{Digging, Look, Rock, Sights, Thing, CHUNK};
use minecart_gen::mine::{Kind, Named, Places, Ride, Settings, Stands, NAMED};
use minecart_gen::rng::Rng;
use minecart_gen::supports::{clearance, Rock as _};
use minecart_gen::track::{PlanParams, Planner, Track};
use minecart_gen::yard;

/// Names the place in the process that rides it.
const PLACE: &str = "MINECART_PLACE_LAP";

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

/// What the game hides of a place for not being seen from the rails (`rock::Sights`): from
/// spots all round where the camera goes, almost nothing of it may be in plain sight.
fn hidden(ride: &Ride, rock: &Rock) {
    const FAR: f64 = 200.0;
    let drawn = rock.drawn(|m| ride.trim(m));
    let dress = ride.dress(rock);
    // The rails in stretches of 12 m, and every lamp.
    let mut rails: Vec<Vec<DVec3>> = Vec::new();
    for (w, (a, b)) in rock.ways.iter().zip(&ride.shown) {
        let own: Vec<f64> = (0..)
            .map(|i| a + 2.0 * i as f64)
            .take_while(|s| *s < b.min(w.len()))
            .collect();
        rails.extend(
            own.chunks(6)
                .map(|c| c.iter().map(|s| w.at(*s).pos).collect()),
        );
    }
    let lamps: Vec<(DVec3, f64)> = (dress.iter().flat_map(|d| &d.lamps))
        .map(|l| (l.light, if l.open { 18.0 } else { 14.0 }))
        .collect();
    let mut things: Vec<Thing> = drawn.iter().map(|d| Thing::Rock(d.mid)).collect();
    things.extend(rails.iter().map(|r| Thing::Stands(r.clone())));
    things.extend(lamps.iter().map(|l| Thing::Lamp(l.0, l.1)));
    let t = std::time::Instant::now();
    let sights = Sights::new(rock, &ride.looked_from(), &things, FAR + 5.0);
    println!("looked round in {:.1} s", t.elapsed().as_secs_f64());
    let chunk = |p: DVec3| (p / CHUNK).floor().as_i64vec3();
    let chunks: HashMap<_, usize> = (drawn.iter().enumerate())
        .map(|(n, d)| (chunk(d.mid), n))
        .collect();

    let legs: Vec<(usize, f64, f64)> = ride.legs.iter().flat_map(|l| l.over.clone()).collect();
    let free = |a: DVec3, b: DVec3| {
        let to = b - a;
        rock.look(a, to.normalize(), to.length() - 1.0, &mut |_| {})
            .is_none()
    };
    let any = |r: &mut Rng| {
        let mut x = || r.range(-1.0, 1.0);
        DVec3::new(x(), x(), x())
    };
    // Of 240 spots: [looked at, hidden] for rock, rails and lamps, and all there is and all
    // that is shown.
    // Over the rails is where was looked from; 12 m over them, where the camera may be zoomed
    // out to, is not, but where another track comes by.
    let over = |up: f64| {
        let (line, a, b) = legs[0];
        let b = b.min(rock.ways[line].len());
        let spots = (0..).map(|i| a + 5.0 * i as f64).take_while(|s| *s < b);
        let known: Vec<bool> = spots
            .map(|s| sights.covers(rock.ways[line].at(s).pos + DVec3::Y * up))
            .collect();
        known.iter().filter(|k| **k).count() as f64 / known.len() as f64
    };
    assert!(over(2.8) == 1.0 && over(12.0) < 0.5);
    let counts = par_rows(240, |i| {
        let mut r = Rng::from_key(i as u64);
        let mut out = ([[0usize; 2]; 3], [0usize; 2]);
        let (line, a, b) = legs[i % legs.len()];
        let w = &rock.ways[line];
        let f = w.at(a + (b.min(w.len()) - a) * r.unit());
        // Up to 5 m to a side, up or back.
        let mid = f.pos + DVec3::Y * 2.4;
        let to = (any(&mut r) * DVec3::new(1.0, 0.4, 1.0)).normalize();
        let wall = rock.look(mid, to, 6.0, &mut |_| {});
        let room = wall.map_or(5.0, |w| w[0].distance(mid) - 0.8);
        let eye = mid + to * room.clamp(0.0, 5.0) * r.unit();
        // (Farther out the game hides nothing.)
        if !sights.covers(eye) {
            return out;
        }
        let seen = sights.from(eye);
        out.1 = [
            things.len(),
            (0..things.len()).filter(|n| seen.has(*n)).count(),
        ];
        let mut met = Vec::new();
        for _ in 0..4_000 {
            let dir = any(&mut r).normalize();
            let Some([a, b]) = rock.look(eye, dir, FAR, &mut |_| {}) else {
                continue;
            };
            met.push(a);
            if let Some(n) = chunks.get(&chunk(0.5 * (a + b))) {
                out.0[0][0] += 1;
                out.0[0][1] += usize::from(!seen.has(*n));
            }
        }
        for (n, spots) in rails.iter().enumerate() {
            let near = |p: &&DVec3| p.distance(eye) < FAR;
            for p in spots.iter().filter(near) {
                // (A hand over the rails: they lie on the rock.)
                if free(eye, *p + DVec3::Y * 0.8) {
                    out.0[1][0] += 1;
                    out.0[1][1] += usize::from(!seen.has(drawn.len() + n));
                }
            }
        }
        for (n, (at, reach)) in lamps.iter().enumerate() {
            let lit = |p: &DVec3| p.distance(*at) < reach - 1.0 && free(*at, *p);
            if met.iter().any(lit) {
                out.0[2][0] += 1;
                out.0[2][1] += usize::from(!seen.has(drawn.len() + rails.len() + n));
            }
        }
        out
    });
    let sum = |k: usize, h: usize| counts.iter().map(|c| c.0[k][h]).sum::<usize>();
    let all = |h: usize| counts.iter().map(|c| c.1[h]).sum::<usize>();
    for (k, (what, of)) in [("rock", 20_000), ("rails", 1_000), ("lamps", 200)]
        .into_iter()
        .enumerate()
    {
        println!(
            "of {} looks that end on {what} {} find it hidden",
            sum(k, 0),
            sum(k, 1)
        );
        assert!(sum(k, 0) > 5_000 && sum(k, 1) * of <= sum(k, 0), "{what}");
    }
    println!("shown: {:.0} %", 100.0 * all(1) as f64 / all(0) as f64);
    assert!(all(1) * 4 < all(0) * 3);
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
    // The middle of a shaft or a chasm is free (user).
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
                if at >= 0.0 && at <= w.len() && clearance(b, &w.at(at), 0.25) < -0.02 {
                    stand_in_it.push((n, *s, b.key));
                    break;
                }
            }
        }
    }
    println!("timber in the cart's way (line, metre, key): {stand_in_it:?}");
    assert!(unheld.is_empty() && stand_in_it.is_empty());
    assert!(low.0 >= 3.45 && open * 10 >= middle * 8);

    hidden(laid, &rock);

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
