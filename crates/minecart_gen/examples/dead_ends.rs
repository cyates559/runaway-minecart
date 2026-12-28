//! The dead end choices of some mines (round `mine-obstacles`): where each is, how it lies, what
//! it ends at once the rock is dug, and the words for a picture of it from the seat.
//! `dead_ends [mines] [first] [rock]`
use minecart_gen::mine::in_way::What;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{End, Places, Settings};

fn main() {
    let arg = |n: usize| std::env::args().nth(n);
    let mines: u64 = arg(1).and_then(|n| n.parse().ok()).unwrap_or(4);
    let first: u64 = arg(2).and_then(|n| n.parse().ok()).unwrap_or(1);
    let dig = arg(3).is_some();
    let ids: Vec<(u64, (i64, i64, i64))> = (first..first + mines)
        .flat_map(|seed| (0..6).map(move |k| (seed, (k % 2, k / 2 % 2, 1 + 2 * k))))
        .collect();
    let set = Settings::default();
    let rows = minecart_gen::camera::par_rows(ids.len(), |i| {
        let (seed, id) = ids[i];
        let places = Places::new(seed);
        let dug = places.dig(id, &set);
        let km = dug.lines.iter().map(|l| l.len).sum::<f64>() / 1000.0;
        let rock = (dig && !dug.dead.is_empty())
            .then(|| Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id)));
        let mut text = String::new();
        for d in &dug.dead {
            let l = &dug.lines[d.line];
            let stop = dug.stops.iter().find(|x| x.0 == d.line).unwrap().1;
            // The line before the switch, and the metre of that.
            let split = (dug.lines.iter())
                .filter_map(|x| match x.from {
                    End::On(m, s) if m == d.line && l.to == End::Nowhere => Some((m, s)),
                    _ => None,
                })
                .max_by(|a, b| a.1.total_cmp(&b.1));
            let (host, at, way) = match (split, l.from, l.to) {
                (Some((m, s)), ..) => (m, s, "AHEAD"),
                (_, End::On(m, s), End::Nowhere) => {
                    let lane = dug
                        .lanes
                        .iter()
                        .any(|x| x.line == m && s > x.from && s < x.to);
                    (m, s, if lane { "EXIT" } else { "ASIDE" })
                }
                (_, End::On(m, s), _) => (m, s, "REAL"),
                _ => continue,
            };
            let is = rock.as_ref().map(|r| {
                let own = r.ways[d.line].in_way.iter().find_map(|w| match w {
                    What::Closed(s) if s.z == stop => Some(s.what),
                    _ => None,
                });
                format!(", in the rock {own:?}")
            });
            text += &format!(
                "{way} mine {seed} --place {},{},{} {:?}: line {} from line {host} at {at:.1}, ends at {stop:.1} of {:.1}: {:?}{}\n",
                id.0, id.1, id.2, dug.kind, d.line, l.len, d.what, is.unwrap_or_default()
            );
        }
        (text, dug.dead.len(), km)
    });
    for r in &rows {
        print!("{}", r.0);
    }
    let (n, km) = rows.iter().fold((0, 0.0), |a, r| (a.0 + r.1, a.1 + r.2));
    println!("{n} on {km:.1} km");
}
