//! One place as a lap to ride (`mine::Ride`), in numbers: what holds its tracks, how much of
//! the lap looks big, what stands along the lines, whether the drifts between the lines are
//! buried where they must be, and how many triangles of rock lie ahead of the cart.
//!
//! `cargo run --release -p minecart_gen --example ride -- --seed 3 --at 0,1,1 --over 2/0`
//! (`--over`: the lines ridden, one leg after the other; a leg over switches is
//! `2:0:94.84+4+1:190.05`)

use std::collections::HashMap;
use std::time::Instant;

use glam::DVec3;
use minecart_gen::choose::By;
use minecart_gen::mine::dress::Dress;
use minecart_gen::mine::rock::{Digging, Look, Rock, CHUNK, LEVELS, LOOKS_BIG};
use minecart_gen::mine::{Id, Part, Places, Ride, Settings};
use minecart_gen::supports::{clearance, Rock as _};
use minecart_gen::track::Frame;

fn arg(name: &str) -> Option<String> {
    let name = format!("--{name}");
    std::env::args().skip_while(|a| *a != name).nth(1)
}

fn route(words: &str) -> Vec<Part> {
    let part = |w: &str| {
        let mut v = w.split(':');
        let mut next = |or: f64| v.next().map_or(or, |v| v.parse().expect("a number"));
        (next(0.0) as usize, next(0.0), next(1e9))
    };
    words.split('+').map(part).collect()
}

/// Whether anything stands in a cart's way on any line, or where the player's eye goes.
fn clear(ride: &Ride, rock: &Rock, dress: &[Dress]) {
    type Spot = (usize, f64, Frame);
    let cell = |p: DVec3| (p / 4.0).floor().as_ivec3().to_array();
    let mut rails: HashMap<[i32; 3], Vec<Spot>> = HashMap::new();
    let mut eyes: HashMap<[i32; 3], Vec<(usize, f64, DVec3)>> = HashMap::new();
    let mut in_rock = [0; 2];
    for (n, w) in rock.ways.iter().enumerate() {
        let (a, b) = ride.shown[n];
        let mut stuck: Vec<(f64, f64)> = Vec::new();
        for i in 0..(2.0 * (b.min(w.len()) - a)) as usize {
            let s = a + 0.5 * i as f64;
            let f = w.at(s);
            rails.entry(cell(f.pos)).or_default().push((n, s, f));
            // Where the camera sits: behind the cart and over the rails.
            let eye = f.pos + DVec3::Y * 2.2;
            eyes.entry(cell(eye)).or_default().push((n, s, eye));
            let hit = [-1.1, -0.5, 0.0, 0.5, 1.1].iter().any(|x| {
                [0.0, 0.7, 1.3, 2.2]
                    .iter()
                    .any(|y| rock.solid(f.pos + f.right * *x + f.up * *y))
            });
            if hit {
                let at = [-1.1, -0.5, 0.0, 0.5, 1.1].iter().flat_map(|x| {
                    let ys = [0.0, 0.7, 1.3, 2.2].map(|y| (*x, y));
                    ys.into_iter()
                });
                let at = at.filter(|q| rock.solid(f.pos + f.right * q.0 + f.up * q.1));
                println!("  line {n} at {s:.1}: rock at {:?}", at.collect::<Vec<_>>());
            }
            in_rock[0] += usize::from(hit);
            in_rock[1] += usize::from(rock.density(eye) > -0.45);
            if hit {
                match stuck.last_mut() {
                    Some(r) if s - r.1 < 0.6 => r.1 = s,
                    _ => stuck.push((s, s)),
                }
            }
        }
        for (a, b) in stuck {
            println!("  line {n}: rock in the cart's way from {a:.1} to {b:.1}");
        }
    }
    println!(
        "rock in the cart's way at {} spots, near the eye at {}",
        in_rock[0], in_rock[1]
    );
    let (mut carts, mut views) = (0, 0);
    for (own, d) in dress.iter().enumerate() {
        for (at, b) in &d.beams {
            let steps = b.len().ceil().max(1.0) as usize;
            let mut worst: Option<(f64, usize, f64)> = None;
            let mut nearest: Option<(f64, usize, f64)> = None;
            for k in 0..=steps {
                let p = b.a.lerp(b.b, k as f64 / steps as f64);
                let c = cell(p);
                for d in 0..27 {
                    let c = [c[0] + d % 3 - 1, c[1] + d / 3 % 3 - 1, c[2] + d / 9 - 1];
                    for (n, s, f) in rails.get(&c).into_iter().flatten() {
                        let c = clearance(b, f, 0.25);
                        if c < 0.0 && worst.is_none_or(|w| c < w.0) {
                            worst = Some((c, *n, *s));
                        }
                    }
                    for (n, s, eye) in eyes.get(&c).into_iter().flatten() {
                        let t = (*eye - b.a).dot(b.b - b.a) / (b.b - b.a).length_squared();
                        let off =
                            eye.distance(b.a.lerp(b.b, t.clamp(0.0, 1.0))) - 0.5 * b.w.max(b.h);
                        if off < 0.3 && nearest.is_none_or(|w| off < w.0) {
                            nearest = Some((off, *n, *s));
                        }
                    }
                }
            }
            let what = |w: (f64, usize, f64)| {
                println!(
                    "    {:.2} m, line {} at {:.1}: a timber of line {own} at {at:.1}, \
                     {:.2} x {:.2} x {:.1}, key {:?}",
                    w.0,
                    w.1,
                    w.2,
                    b.w,
                    b.h,
                    b.len(),
                    b.key
                )
            };
            if let Some(w) = worst.filter(|w| w.0 < -0.02) {
                carts += 1;
                println!("  in the cart's way:");
                what(w);
            }
            if let Some(w) = nearest {
                views += 1;
                println!("  where the eye goes:");
                what(w);
            }
        }
    }
    println!("timbers in a cart's way: {carts}, where the player's eye goes: {views}");
}

fn main() {
    let seed: u64 = arg("seed").map_or(3, |v| v.parse().unwrap());
    let id: Id = {
        let at = arg("at").unwrap_or("0,1,1".into());
        let v: Vec<i64> = at.split(',').map(|v| v.parse().unwrap()).collect();
        (v[0], v[1], v[2])
    };
    let routes: Vec<Vec<Part>> = (arg("over").unwrap_or("2/0".into()).split('/'))
        .map(route)
        .collect();
    let t = Instant::now();
    let places = Places::new(seed);
    let dug = places.dig(id, &Settings::default());
    println!("{:?}, laid in {:.1} s", dug.kind, t.elapsed().as_secs_f64());
    let ride = Ride::new(dug, &routes).expect("a ride");
    println!(
        "{} lines with the drifts, {} seams, nearest a drift comes to another line {:.1} m",
        ride.dug.lines.len(),
        ride.seams.len(),
        ride.apart
    );
    let t = Instant::now();
    let digging = Digging {
        rounds: arg("rounds").map_or(Digging::default().rounds, |v| v.parse().unwrap()),
        ..Default::default()
    };
    let rock = Rock::new(&places, &ride.dug, &digging, Look::of(seed, id));
    println!("dug in {:.1} s", t.elapsed().as_secs_f64());
    for (n, held) in rock.held.iter().enumerate() {
        for h in held.iter().filter(|h| h.by == By::Nothing) {
            println!("  line {n}: nothing holds {:.0} to {:.0}", h.s0, h.s1);
        }
    }

    // The way on to the next line, as the place stands and with nothing dug for it past the
    // seam: solid rock, or the other side would show through its walls.
    for (seam, n) in ride.seams.iter().map(|s| (s, s.line)) {
        let far = |p: DVec3| {
            (0..26)
                .filter(|k| k % 13 != 0 || *k > 0)
                .map(|k| {
                    let v = DVec3::new((k % 3) as f64, (k / 3 % 3) as f64, (k / 9) as f64);
                    (v - DVec3::ONE) * 5.0
                })
                .filter(|v| v.length() > 4.0 && !rock.solid(p + DVec3::Y + *v))
                .count()
        };
        let open: Vec<usize> = seam.beyond.iter().map(|p| far(*p)).collect();
        println!(
            "  seam of line {n}: {} spots past it, of 26 looks round each at most {} meet a hollow",
            open.len(),
            open.iter().max().unwrap_or(&0)
        );
    }

    let t = Instant::now();
    let dress = ride.dress(&rock);
    let sum = |f: &dyn Fn(&Dress) -> usize| dress.iter().map(f).sum::<usize>();
    println!(
        "dressed in {:.1} s: {} timbers, {} cribs, {} lamps, {:.0} m of gravel, {:.0} m of track",
        t.elapsed().as_secs_f64(),
        sum(&|d| d.beams.len()),
        sum(&|d| d.cribs.len()),
        sum(&|d| d.lamps.len()),
        (dress.iter().flat_map(|d| &d.gravel))
            .map(|g| g.1 - g.0)
            .sum::<f64>(),
        rock.ways.iter().map(|w| w.len()).sum::<f64>(),
    );

    if std::env::args().any(|a| a == "--lines") {
        for (n, d) in dress.iter().enumerate() {
            let w = &rock.ways[n];
            let on_timber = (0..w.len() as usize)
                .filter(|s| w.timbered(*s as f64))
                .count();
            let bed = (0..w.len() as usize).filter(|s| rock.floor(n, *s as f64).is_some());
            println!(
                "  line {n}: {:.0} m, shown {:?}, {} m steep or leaning, {} m on the ground, \
                 {} cribs, {} lamps, gravel {:?}, held by {:?}",
                w.len(),
                ride.shown[n],
                on_timber,
                bed.count(),
                d.cribs.len(),
                d.lamps.len(),
                d.gravel,
                (rock.held[n]
                    .iter()
                    .map(|h| (h.s0 as i32, h.s1 as i32, h.by)))
                .collect::<Vec<_>>()
            );
        }
    }
    if std::env::args().any(|a| a == "--clear") {
        clear(&ride, &rock, &dress);
    }
    let t = Instant::now();
    let drawn = rock.drawn(|m| ride.trim(m));
    let count = |l: usize| drawn.iter().map(|d| d.levels[l].triangles()).sum::<usize>();
    println!(
        "meshed in {:.1} s: {} chunks, triangles in cells of 0.8, 1.6 and 3.2 m: {}, {}, {}",
        t.elapsed().as_secs_f64(),
        drawn.len(),
        count(0),
        count(1),
        count(2),
    );
    // Of a leg: how much of it looks big, and the rock ahead of the cart (what lies within the
    // camera's cone, chunk by chunk, whether rock hides it or not).
    let mut worst = 0;
    let mut over = 0;
    let mut spots = 0;
    let (mut big, mut long) = (0.0, 0.0);
    for (k, leg) in ride.legs.iter().enumerate() {
        let (mut b, mut l) = (0.0, 0.0);
        let mut tris = Vec::new();
        for &(n, a, z) in &leg.over {
            let z = z.min(rock.ways[n].len());
            let mut s = a;
            while s < z {
                l += 5.0;
                b += if rock.far_off(n, s) >= LOOKS_BIG {
                    5.0
                } else {
                    0.0
                };
                let f = rock.ways[n].at(s);
                let eye = f.pos + DVec3::Y * 2.8 - f.tangent * 5.8;
                let ahead = f.tangent;
                let seen = |mid: DVec3| {
                    let c = mid - eye;
                    let r = CHUNK * 0.87;
                    let far = c.length();
                    // The game's lens at speed: 75 degrees up and down, 16 by 9.
                    far < r || {
                        let angle = (c.dot(ahead) / far).clamp(-1.0, 1.0).acos();
                        angle < 57f64.to_radians() + (r / far).min(1.0).asin()
                    }
                };
                let mut t = 0;
                for d in &drawn {
                    let far = d.mid.distance(eye);
                    if far < 230.0 && seen(d.mid) {
                        let level = LEVELS.iter().rposition(|l| far >= *l).unwrap_or(0);
                        t += d.levels[level].triangles();
                    }
                }
                tris.push(t);
                s += 5.0;
            }
        }
        tris.sort_unstable();
        println!(
            "leg {}: {:.0} m, {:.0}% looks big; triangles of rock ahead: half the spots under {}, \
             worst {}",
            k + 1,
            leg.len,
            100.0 * b / l,
            tris[tris.len() / 2],
            tris[tris.len() - 1]
        );
        big += b;
        long += l + leg.to_seam + leg.past_seam;
        spots += tris.len();
        over += tris.iter().filter(|t| **t > 400_000).count();
        worst = worst.max(tris[tris.len() - 1]);
    }
    println!(
        "the lap: {:.0} m with the drifts between, {:.0}% looks big; {over} of {spots} spots with \
         more than 400,000 triangles of rock ahead, worst {worst}",
        long,
        100.0 * big / long
    );
}
