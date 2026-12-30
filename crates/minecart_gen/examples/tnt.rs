//! Carts full of TNT as they are laid (round `tnt-cart`), before the rock takes some away:
//! `cargo run -p minecart_gen --example tnt -- 1-40`: each of them with how it stands, and how
//! many there are of all closed tracks and to a km of track.

use minecart_gen::camera::par_rows;
use minecart_gen::mine::in_way::What;
use minecart_gen::mine::{Id, Places, Settings};
use minecart_gen::tnt::Wheel;

fn main() {
    let asked = std::env::args().nth(1).unwrap_or("1-40".into());
    let (a, b) = asked.split_once('-').expect("from-to");
    let (a, b): (u64, u64) = (a.parse().unwrap(), b.parse().unwrap());
    let ids: Vec<(u64, Id)> = (a..=b)
        .flat_map(|seed| (0..6).map(move |k| (seed, (k % 2, k / 2 % 2, 1 + 2 * k))))
        .collect();
    let rows = par_rows(ids.len(), |i| {
        let (seed, id) = ids[i];
        let dug = Places::new(seed).dig(id, &Settings::default());
        let km: f64 = dug.lines.iter().map(|l| l.len).sum::<f64>() / 1000.0;
        let (mut n, mut said) = ([0usize; 4], Vec::new());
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
            said.push(format!(
                "--place {},{},{} --seed {seed} --over {line} at {:.1} of {:.0}, {:?}, dead end {}, off {}, wheels {}",
                id.0, id.1, id.2, s.z, dug.lines[*line].len, dug.kind,
                dug.dead.iter().any(|d| d.line == *line), cart.off, broken.iter().collect::<String>()
            ));
        }
        (km, n, said)
    });
    let km: f64 = rows.iter().map(|r| r.0).sum();
    let n = [0, 1, 2, 3].map(|k| rows.iter().map(|r| r.1[k]).sum::<usize>());
    rows.iter().flat_map(|r| &r.2).for_each(|s| println!("{s}"));
    println!(
        "{} places, {km:.0} km of track: {} closed tracks, {} with a boulder, {} with TNT ({} off the rails); a cart every {:.1} km",
        rows.len(), n[0], n[1], n[2], n[3], km / n[2].max(1) as f64
    );
}
