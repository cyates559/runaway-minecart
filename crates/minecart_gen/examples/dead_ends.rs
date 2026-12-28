//! The dead end choices of some mines (round `mine-obstacles`): where each is, what kind of
//! place, and how it lies. `dead_ends [mines]`
use minecart_gen::mine::{End, Places, Settings};

fn main() {
    let mines = std::env::args().nth(1).and_then(|n| n.parse().ok());
    let ids: Vec<(u64, (i64, i64, i64))> = (1..=mines.unwrap_or(4u64))
        .flat_map(|seed| (0..6).map(move |k| (seed, (k % 2, k / 2 % 2, 1 + 2 * k))))
        .collect();
    let set = Settings::default();
    let rows = minecart_gen::camera::par_rows(ids.len(), |i| {
        let (seed, id) = ids[i];
        let dug = Places::new(seed).dig(id, &set);
        let plain = Settings {
            dead_ends: false,
            ..set
        };
        let without = Places::new(seed).dig(id, &plain);
        assert_eq!(without.lines[..], dug.lines[..without.lines.len()]);
        let km = without.lines.iter().map(|l| l.len).sum::<f64>() / 1000.0;
        let mut text = String::new();
        let mut n = 0;
        for (k, l) in dug.lines.iter().enumerate() {
            let (End::On(m, s), End::Nowhere) = (l.from, l.to) else {
                continue;
            };
            n += 1;
            let stop = dug.stops.iter().find(|x| x.0 == k).unwrap().1;
            let host = &dug.lines[m];
            let (a, b) = (l.start.pos, l.way[l.way.len() - 1].at);
            text += &format!(
                "mine {seed} place {},{},{} {:?}: line {k} leaves line {m} ({:.0} m, {:?} to {:?}) at {s:.1}, stop at {stop:.1} of {:.1}, falls {:.1}\n",
                id.0, id.1, id.2, dug.kind, host.len, host.from, host.to, l.len, a.y - b.y
            );
        }
        (text, n, km)
    });
    let (mut n, mut km) = (0, 0.0);
    for r in rows {
        print!("{}", r.0);
        n += r.1;
        km += r.2;
    }
    println!("{n} on {km:.1} km");
}
