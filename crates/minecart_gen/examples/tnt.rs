//! Carts full of TNT as they are laid (round `tnt-cart`), before the rock takes some away:
//! `cargo run -p minecart_gen --example tnt -- 1-40`: each of them with how it stands, and how
//! many there are of all closed tracks and to a km of track. With `rock` after it the rock is dug
//! where there is one (seconds a place), and what is left of each is said.

use minecart_gen::camera::par_rows;
use minecart_gen::mine::in_way::What;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{Id, Places, Settings};
use minecart_gen::supports::Rock as _;
use minecart_gen::tnt::Wheel;

fn main() {
    let asked = std::env::args().nth(1).unwrap_or("1-40".into());
    let (a, b) = asked.split_once('-').expect("from-to");
    let (a, b): (u64, u64) = (a.parse().unwrap(), b.parse().unwrap());
    let with_rock = std::env::args().nth(2).is_some_and(|x| x == "rock");
    let ids: Vec<(u64, Id)> = (a..=b)
        .flat_map(|seed| (0..6).map(move |k| (seed, (k % 2, k / 2 % 2, 1 + 2 * k))))
        .collect();
    let rows = par_rows(ids.len(), |i| {
        let (seed, id) = ids[i];
        let places = Places::new(seed);
        let dug = places.dig(id, &Settings::default());
        let km: f64 = dug.lines.iter().map(|l| l.len).sum::<f64>() / 1000.0;
        let (mut n, mut said) = ([0usize; 6], Vec::new());
        let tnt = |w: &What| matches!(w, What::Closed(s) if s.tnt().is_some());
        let rock = (with_rock && dug.in_way.iter().any(|x| tnt(&x.1)))
            .then(|| Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id)));
        n[0] = dug.stops.len();
        for (line, what) in &dug.in_way {
            let What::Closed(s) = what else { continue };
            n[1] += usize::from(s.boulder().is_some());
            let Some(cart) = s.tnt() else { continue };
            n[2] += 1;
            n[3] += usize::from(cart.off);
            let broken = cart.wheels().map(|w| match w {
                Wheel::Whole => 'o',
                Wheel::Off => '/',
                Wheel::Gone => '-',
            });
            let left = rock.as_ref().map_or(String::new(), |rock| {
                let way = &rock.ways[*line];
                let own = way.in_way.iter().filter(|w| w.at() == s.z);
                let mut own = own.filter_map(|w| match w {
                    What::Closed(s) => s.tnt(),
                    What::Passed(_) => None,
                });
                let own = own.next();
                n[4] += usize::from(own.is_some());
                n[5] += usize::from(own.is_some_and(|c| c.off));
                // The deepest ground under it, so far to both sides.
                let deep = |wide: f64| {
                    let spots = (0..=6).map(|k| way.at((s.z - 1.0 + 0.5 * k as f64).max(0.0)));
                    let one = |f: minecart_gen::track::Frame, x: f64| {
                        let solid = |y: &f64| rock.solid(f.pos + f.right * x - f.up * *y);
                        (3..=30).map(|k| 0.1 * k as f64).find(solid).unwrap_or(9.0)
                    };
                    spots
                        .flat_map(|f| [-wide, 0.0, wide].map(|x| one(f, x)))
                        .fold(0.0, f64::max)
                };
                format!(
                    "; dug: {}, ground {:.1} (0.7 m to each side), {:.1} (1 m)",
                    own.map_or("a plain stop", |c| if c.off {
                        "off"
                    } else {
                        "on the rails"
                    }),
                    deep(0.7),
                    deep(1.0)
                )
            });
            said.push(format!(
                "--place {},{},{} --seed {seed} --over {line} at {:.1} of {:.0}, {:?}, dead end {}, off {}, wheels {}{left}",
                id.0, id.1, id.2, s.z, dug.lines[*line].len, dug.kind,
                dug.dead.iter().any(|d| d.line == *line), cart.off, broken.iter().collect::<String>()
            ));
        }
        (km, n, said)
    });
    let km: f64 = rows.iter().map(|r| r.0).sum();
    let n = [0, 1, 2, 3, 4, 5].map(|k| rows.iter().map(|r| r.1[k]).sum::<usize>());
    rows.iter().flat_map(|r| &r.2).for_each(|s| println!("{s}"));
    println!(
        "{} places, {km:.0} km of track: {} closed tracks, {} with a boulder, {} with TNT ({} off the rails); a cart every {:.1} km; with the rock dug {} are left ({} off)",
        rows.len(), n[0], n[1], n[2], n[3], km / n[2].max(1) as f64, n[4], n[5]
    );
}
