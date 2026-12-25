//! The two rides over places of the new mine with every switch working (round `mine-4`).

use std::collections::BTreeSet;

use glam::DVec3;
use minecart_gen::mine::choose::{every_way, Choosing};
use minecart_gen::mine::joined::{Lines, MINES};
use minecart_gen::mine::{Dug, End, Ride, Settings, Stands};
use minecart_gen::rng::Rng;
use minecart_gen::track::{eval_samples, Piece, Route, Sample, Track, Turtle, TurtleState};

const DEADZONE: f64 = 0.12;

/// One test for both, since every test is a process of its own and would dig them again.
#[test]
fn the_rides_come_round_whichever_way_is_taken() {
    std::thread::scope(|scope| {
        for m in MINES {
            scope.spawn(move || {
                let lines = Lines::lay(m.seed, m.ids, &Settings::default()).expect("places");
                let (_, ride, choosing) = every_way(lines, m.over).expect("a ride");
                println!(
                    "{}: drifts {:.1} m from any track, {} stretches besides",
                    m.name,
                    ride.apart,
                    ride.aside.len()
                );
                who_does_nothing_rides_what_is_known(&ride, choosing.clone());
                every_way_comes_round(m.name, &ride, choosing);
            });
        }
    });
}

/// The track of the known ride, put together piece by piece as its lap is, for some rounds.
fn known(ride: &Ride, rounds: usize) -> Vec<(f64, DVec3)> {
    let leg = &ride.legs[0];
    let straight = leg.on[2];
    let lap: Vec<Piece> = [leg.into]
        .into_iter()
        .chain(leg.pieces.iter().copied())
        .chain(leg.on)
        .collect();
    let mut at = TurtleState::new(DVec3::ZERO, 0.0, ride.lap().pitch_deg.to_radians());
    let mut out = Vec::new();
    let all = std::iter::once(straight).chain((0..rounds).flat_map(|_| lap.clone()));
    for p in all {
        let (samples, end) = Turtle::integrate(at, &p);
        out.extend(samples.iter().map(|x| (x.s, x.frame.pos)));
        at = end;
    }
    out
}

fn who_does_nothing_rides_what_is_known(ride: &Ride, mut choosing: Choosing) {
    let (mut track, lap) = (Track::new(), ride.lap());
    let (mut was, mut had): (Stands, Stands) = ([None; 2], [None; 2]);
    let known = known(ride, 3);
    let (mut next, mut switches) = (0, 0);
    let end = known[known.len() - 1].0;
    let mut s = 0.0;
    while s < end - 1.0 {
        choosing.maintain(&mut track, s, 15.0);
        while let Some(sw) = track.next_switch().copied().filter(|x| x.frog_s <= s + 0.5) {
            let c = choosing.choose(&mut track, sw.id, 0.0, DEADZONE).unwrap();
            assert!(c.route == Route::Straight && !c.by_lean);
            switches += 1;
        }
        while known[next].0 <= s {
            let (at, want) = known[next];
            let got = track.eval(at).expect("track").pos;
            assert!(got.distance(want) < 0.02, "{at:.1} m: {got} not {want}");
            next += 1;
        }
        // The places stand as the known ride has them stand.
        was = choosing.stands(&track, s, &was);
        had = ride.stands(&lap, &track, s, &had);
        for (a, b) in was.iter().zip(&had) {
            match (a, b) {
                (Some(a), Some(b)) => {
                    let p = ride.legs[0].start.pos;
                    let far = a.out(p).distance(b.out(p));
                    assert!(a.leg == b.leg && far < 0.02, "{s:.1} m: {a:?} not {b:?}");
                }
                (None, None) => {}
                _ => panic!("{s:.1} m: stands {was:?}, not {had:?}"),
            }
        }
        choosing.drop_before(&mut track, s - 120.0);
        s += 0.5;
    }
    assert!(switches > 3, "{switches} switches");
}

fn every_way_comes_round(name: &str, ride: &Ride, choosing: Choosing) {
    let outs = |d: &Dug| {
        let known = |x: End| d.lines.iter().any(|l| l.from == x);
        let door = |l: &&minecart_gen::mine::Line| matches!(l.to, End::Door(_)) && !known(l.to);
        d.lines.iter().filter(door).count()
    };
    // The pieces of every line, laid once.
    let lines: Vec<Vec<Vec<Sample>>> = (ride.dug.lines.iter())
        .map(|l| {
            let mut at = TurtleState { s: 0.0, ..l.start };
            let lay = |p| {
                let (samples, end) = Turtle::integrate(at, p);
                at = end;
                samples
            };
            l.pieces.iter().map(lay).collect()
        })
        .collect();
    let (mut left_by, mut taken, mut metres) = (BTreeSet::new(), BTreeSet::new(), 0.0);
    let (mut worst, mut apart) = (0.0_f64, 0.0_f64);
    for seed in 0..8 {
        let (mut rng, mut choosing) = (Rng::new(seed, 0, 4), choosing.clone());
        let mut track = Track::new();
        let mut was: Stands = [None; 2];
        let (mut s, mut last): (f64, Option<(f64, DVec3, DVec3)>) = (0.0, None);
        while s < 6_000.0 {
            choosing.maintain(&mut track, s, 15.0);
            while let Some(sw) = track.next_switch().copied().filter(|x| x.frog_s <= s + 0.5) {
                let lean = rng.range(-1.0, 1.0);
                let at = choosing.ways().unwrap().place(&track, sw.frog_s).unwrap();
                let c = choosing.choose(&mut track, sw.id, lean, DEADZONE).unwrap();
                taken.insert((at.0, (at.1 * 10.0) as i64, c.route.name()));
            }
            assert!(track.s_end().unwrap() > s + 240.0, "the track ends");
            // Nothing jumps and nothing bends on the way, round after round.
            let f = track.eval(s).expect("track under the cart");
            if let Some((from, pos, tangent)) = last {
                let on = pos + (tangent + f.tangent) * 0.5 * (s - from);
                worst = worst.max(on.distance(f.pos));
            }
            last = Some((s, f.pos, f.tangent));
            // Where the cart is by the places as they stand, it is on the line it is said to be
            // on; and of those that stand one shows the track there.
            let ways = choosing.ways().unwrap();
            let (rail, at) = ways.place(&track, s).expect("a line");
            was = choosing.stands(&track, s, &was);
            let shown = was.iter().flatten().any(|x| !ride.hides(x.back(f.pos)));
            assert!(shown, "{name} {s:.0} m: the cart is where nothing is shown");
            let seg = track.segment_at(s).unwrap();
            let own = ways.stand(seg).unwrap().standing();
            let line = &lines[rail.1];
            let k = line.partition_point(|x| x[0].s <= at + 1e-6).max(1) - 1;
            let there = eval_samples(&line[k], at);
            apart = apart.max(own.back(f.pos).distance(there.pos));
            if choosing.net().comes_round(rail).is_some() {
                left_by.insert(rail);
            }
            choosing.drop_before(&mut track, s - 120.0);
            s += 1.0;
        }
        metres += s;
    }
    println!(
        "{name}: {:.0} km, {} ways taken at switches, {} ways back ridden; at most {worst:.4} m \
         off from one metre to the next, {apart:.4} m off the lines",
        metres / 1000.0,
        taken.len(),
        left_by.len()
    );
    assert!(worst < 0.02 && apart < 0.02);
    // (All the drifts back there are; what ends at other doors nobody can come to.)
    let back = ride.seams.len() - 1;
    assert!(back > 2 && left_by.len() == back, "{left_by:?} of {back}");
    assert!(outs(&ride.dug) >= back);
}
