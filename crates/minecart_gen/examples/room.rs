//! How often something is in the way on the endless mine's single track (round
//! `mine-obstacles`): what is laid, and where there would be room. `room [mines]`
use minecart_gen::mine::in_way::{deep, laid, Often, Rails, Track, What, RULES};
use minecart_gen::mine::{Places, Settings};
use minecart_gen::track::{Closed, Thing};

fn main() {
    let mines: u64 = std::env::args()
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or(4);
    let ids: Vec<(u64, (i64, i64, i64))> = (1..=mines)
        .flat_map(|seed| (0..6).map(move |k| (seed, (k % 2, k / 2 % 2, 1 + 2 * k))))
        .collect();
    let t = std::time::Instant::now();
    let rows = minecart_gen::camera::par_rows(ids.len(), |i| {
        let (seed, id) = ids[i];
        let dug = Places::new(seed).dig(id, &Settings::default());
        let t = std::time::Instant::now();
        let lies = laid(seed, &dug, &Often::default());
        let took = t.elapsed().as_secs_f64();
        let mut n = [0usize; 6];
        for (_, w) in &lies {
            n[match w {
                What::Passed(w) if matches!(w.thing, Thing::Gap { .. }) => 0,
                What::Passed(_) => 1,
                What::Closed(s) if matches!(s.what, Closed::Boulder { warned: true, .. }) => 2,
                What::Closed(_) => 3,
            }] += 1;
        }
        n[4] = dug.stops.len();
        let rails = Rails::of(&dug);
        let mut km = 0.0;
        let mut without = [0usize; RULES.len() + 1];
        for (k, l) in dug.lines.iter().enumerate().filter(|x| !x.1.change) {
            km += l.len / 1000.0;
            let (track, mut s) = (Track::of(&rails, k), 0.0);
            // Where there would be room if one rule were not there.
            let mut last = [f64::NEG_INFINITY; RULES.len() + 1];
            let mut z = 0.0;
            while z + 7.0 < l.len {
                let (_, against) = track.asked(z, z + 7.0, false);
                for k in 0..=RULES.len() {
                    if against & !(1 << k) == 0 && z - last[k] >= 87.0 {
                        last[k] = z;
                        without[k] += 1;
                    }
                }
                z += 3.0;
            }
            while s < l.len {
                let room = track.room(s, s + 7.0).is_some();
                n[5] += usize::from(room);
                s += if room { 80.0 } else { 3.0 };
            }
        }
        (
            format!("{:?}", dug.kind),
            deep(-dug.heart.c.y),
            km,
            n,
            took,
            without,
        )
    });
    println!(
        "{} places in {:.0?}; laying took {:.1} ms at the most",
        ids.len(),
        t.elapsed(),
        1000.0 * rows.iter().map(|r| r.4).fold(0.0, f64::max)
    );
    for kind in ["Tunnels", "Cavern", "Chasm", "Shaft", ""] {
        for deeper in [false, true] {
            let of: Vec<_> = rows
                .iter()
                .filter(|r| r.0.starts_with(kind) && (r.1 > 0.3) == deeper)
                .collect();
            let km: f64 = of.iter().map(|r| r.2).sum();
            let n = |k: usize| of.iter().map(|r| r.3[k]).sum::<usize>();
            println!("{kind:8} {}: {km:5.1} km; a km: {:.2} rails missing, {:.2} rocks, room for {:.2}; closed lanes {}: {} boulders behind a stop, {} bare",
                if deeper { "deep" } else { "top " }, n(0) as f64 / km, n(1) as f64 / km, n(5) as f64 / km, n(4), n(2), n(3));
        }
    }
    let km: f64 = rows.iter().map(|r| r.2).sum();
    for k in 0..=RULES.len() {
        let n = rows.iter().map(|r| r.5[k]).sum::<usize>();
        println!(
            "room a km without \"{}\": {:.2}",
            RULES.get(k).unwrap_or(&"(all rules)"),
            n as f64 / km
        );
    }
}
