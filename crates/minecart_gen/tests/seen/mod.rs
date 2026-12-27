//! The check of what the game hides (`rock::Sights`), for the tests of one place and of
//! several with doors into each other.

use std::borrow::Borrow;

use std::collections::HashMap;

use glam::DVec3;
use minecart_gen::camera::par_rows;
use minecart_gen::mine::dress::Dress;
use minecart_gen::mine::rock::{look, Drawn, Grid, Rock, Sights, Thing, Way, CHUNK};
use minecart_gen::mine::Ride;
use minecart_gen::rng::Rng;

/// What the game hides of a place for not being seen from the rails (`rock::Sights`): from
/// spots all round where the camera goes, almost nothing of it may be in plain sight.
pub fn hidden(
    ride: &Ride,
    rocks: &[impl Borrow<Rock> + Sync],
    ways: &[Way],
    drawn: &[Drawn],
    dress: &[Dress],
) {
    const FAR: f64 = 200.0;
    // The rails in stretches of 12 m, and every lamp.
    let mut rails: Vec<Vec<DVec3>> = Vec::new();
    for (w, (a, b)) in ways.iter().zip(&ride.shown) {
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
    let sights = Sights::new(rocks, ways, &ride.looked_from(), &things, FAR + 5.0);
    println!("looked round in {:.1} s", t.elapsed().as_secs_f64());
    let grids: Vec<Grid> = rocks.iter().map(|r| Grid::of(r.borrow())).collect();
    let chunk = |p: DVec3| (p / CHUNK).floor().as_i64vec3();
    let chunks: HashMap<_, usize> = (drawn.iter().enumerate())
        .map(|(n, d)| (chunk(d.mid), n))
        .collect();

    let legs: Vec<(usize, f64, f64)> = ride.legs.iter().flat_map(|l| l.over.clone()).collect();
    let free = |a: DVec3, b: DVec3| {
        let to = b - a;
        look(&grids, a, to.normalize(), to.length() - 1.0, &mut |_| {}).is_none()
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
        let b = b.min(ways[line].len());
        let spots = (0..).map(|i| a + 5.0 * i as f64).take_while(|s| *s < b);
        let known: Vec<bool> = spots
            .map(|s| sights.covers(ways[line].at(s).pos + DVec3::Y * up))
            .collect();
        known.iter().filter(|k| **k).count() as f64 / known.len() as f64
    };
    assert!(over(2.8) == 1.0 && over(12.0) < 0.5);
    // With the usual eye, and with one that is `swung` out up to 12 m from the cart;
    let count = |swung: bool| {
        par_rows(240, |i| {
            let mut r = Rng::from_key(i as u64);
            let mut out = ([[0usize; 2]; 3], [0usize; 2]);
            let (line, a, b) = legs[i % legs.len()];
            let w = &ways[line];
            let f = w.at(a + (b.min(w.len()) - a) * r.unit());
            // Up to 5 m to a side, up or back.
            let mid = f.pos + DVec3::Y * 2.4;
            let to = (any(&mut r) * DVec3::new(1.0, 0.4, 1.0)).normalize();
            let wall = look(&grids, mid, to, 6.0, &mut |_| {});
            let room = wall.map_or(5.0, |w| w[0].distance(mid) - 0.8);
            let mut eye = mid + to * room.clamp(0.0, 5.0) * r.unit();
            if swung {
                let cart = f.pos + DVec3::Y * 0.8;
                let to = (any(&mut r) * DVec3::new(1.0, 0.5, 1.0) + DVec3::Y * 0.4).normalize();
                let wall = look(&grids, cart, to, 13.0, &mut |_| {});
                let room = wall.map_or(12.0, |w| w[0].distance(cart) - 0.5);
                eye = cart + to * room.clamp(0.0, 12.0) * r.range(0.4, 1.0);
            }
            if sights.covers(eye) == swung {
                return out;
            }
            let seen = sights.from(eye).expect("as far as the camera goes");
            out.1 = [
                things.len(),
                (0..things.len()).filter(|n| seen.has(*n)).count(),
            ];
            let mut met = Vec::new();
            for _ in 0..4_000 {
                let dir = any(&mut r).normalize();
                let Some([a, b]) = look(&grids, eye, dir, FAR, &mut |_| {}) else {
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
        })
    };
    for swung in [false, true] {
        let counts = count(swung);
        println!("{}", if swung { "zoomed out:" } else { "as usual:" });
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
            assert!(
                sum(k, 0) > if swung { 1_000 } else { 5_000 } && sum(k, 1) * of <= sum(k, 0),
                "{what}"
            );
        }
        println!("shown: {:.0} %", 100.0 * all(1) as f64 / all(0) as f64);
        // (Zoomed out most of an open cave is in sight.)
        assert!(swung || all(1) * 4 < all(0) * 3);
    }
}
