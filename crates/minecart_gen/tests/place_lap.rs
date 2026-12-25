//! One place of the new mine as a lap to ride (round `mine-2`), in a process of its own: the
//! yard's lap is built once in a process.

use minecart_gen::choose::By;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{Places, Ride, Settings, Stands};
use minecart_gen::supports::clearance;
use minecart_gen::track::{PlanParams, Planner, Track};
use minecart_gen::yard;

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

/// The place that `--place cave` rides (`minecart::plugins::place::NAMED`): it lies under the
/// rails and is open all the way, for more than two laps and after a restart that begins with
/// another of its lines; every metre of its lines is held by something, and no timber stands
/// in a cart's way.
#[test]
fn a_place_lies_under_the_lap_that_rides_it() {
    let (places, id) = (Places::new(3), (0, 1, 1));
    let dug = places.dig(id, &Settings::default());
    let routes: Option<Vec<_>> = [&[2][..], &[0], &[2, 4, 1]]
        .iter()
        .map(|l| dug.route(l))
        .collect();
    assert_eq!(dug.route(&[2, 1]), None);
    let laid = Ride::new(dug, &routes.expect("three routes")).expect("a ride");
    let rock = Rock::new(&places, &laid.dug, &Digging::default(), Look::of(3, id));
    let laid = laid.lay();
    assert_eq!(PlanParams::lap().v_start, laid.speed());

    let mut unheld = Vec::new();
    for (n, held) in rock.held.iter().enumerate() {
        let none = held.iter().filter(|h| h.by == By::Nothing);
        unheld.extend(none.map(|h| (n, h.s0, h.s1)));
    }
    println!("held by nothing (line, from, to): {unheld:?}");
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

    let len = yard::lap().len;
    ride(laid, &rock, 2.0, yard::LAP_START + 2.2 * len);
    // A restart on the second line begins the lap with that one.
    assert_eq!(yard::restart_at(yard::LAP_START + 700.0), Some(2));
    ride(laid, &rock, 2.0, yard::LAP_START + 1.1 * len);
}
