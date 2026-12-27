//! Where in a ride the metres of its lines are met: `ride_legs cave chasm`.
//!
//! With `--ways 3:0,1,1` instead: what can be ridden there by name, after the lines were laid
//! anew ([`NAMED`], `over`): every way in at one door and out at another, and of these every two
//! and three on end that a lap has room for. `8:2,2,1/2,1,2` is two places joined ([`MINES`]);
//! of these only the ways that go through more than one of them.

use minecart_gen::mine::joined::{Lines, MINES};
use minecart_gen::mine::{Dug, End, Id, Places, Ride, Settings, NAMED};

/// Every way from a door to a door over at most three lines.
fn ways(dug: &Dug) -> Vec<String> {
    let door = |e: End| matches!(e, End::Door(_));
    let lines = &dug.lines;
    let mut todo: Vec<Vec<usize>> = (0..lines.len())
        .filter(|&n| door(lines[n].from))
        .map(|n| vec![n])
        .collect();
    let mut out = Vec::new();
    while let Some(way) = todo.pop() {
        if dug.route(&way).is_none() {
            continue;
        }
        if door(lines[way[way.len() - 1]].to) {
            let names: Vec<String> = way.iter().map(|n| n.to_string()).collect();
            out.push(names.join("-"));
        }
        if way.len() < 3 {
            let on = (0..lines.len()).filter(|n| !way.contains(n));
            todo.extend(on.map(|n| [way.clone(), vec![n]].concat()));
        }
    }
    out.sort();
    out
}

fn find(word: &str) {
    let (seed, ids) = word.split_once(':').expect("3:0,1,1");
    let cell = |id: &str| -> Id {
        let v: Vec<i64> = id.split(',').map(|v| v.parse().expect("a cell")).collect();
        (v[0], v[1], v[2])
    };
    let ids: Vec<Id> = ids.split('/').map(cell).collect();
    let lines = Lines::lay(seed.parse().expect("a seed"), &ids, &Settings::default());
    let lines = lines.expect("places");
    let dug = lines.all.clone();
    let mut ways = ways(&dug);
    ways.retain(|w| {
        let mut of = w.split('-').map(|n| lines.place(n.parse().unwrap()));
        let first = of.next();
        ids.len() == 1 || of.any(|p| Some(p) != first)
    });
    println!("{word}: {ways:?}");
    let lap = |over: &str| {
        let ride = Ride::new(dug.clone(), &dug.routes(over).ok()?)?;
        let len = |l: &minecart_gen::mine::Leg| l.len + l.to_seam + l.past_seam;
        Some(ride.legs.iter().map(len).sum::<f64>())
    };
    for a in &ways {
        if let Some(len) = lap(a).filter(|_| ids.len() > 1) {
            println!("  {a}: a lap {len:.0}");
        }
        for b in ways.iter().filter(|b| *b != a) {
            let two = format!("{a},{b}");
            if let Some(len) = lap(&two) {
                println!("  {two}: a lap {len:.0}");
            }
            for c in ways.iter().filter(|c| *c != a && *c != b) {
                let three = format!("{two},{c}");
                if let Some(len) = lap(&three) {
                    println!("  {three}: a lap {len:.0}");
                }
            }
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1).peekable();
    if args.next_if(|a| a == "--ways").is_some() {
        args.for_each(|w| find(&w));
        return;
    }
    for name in args {
        let Some(n) = NAMED.iter().find(|n| n.name == name) else {
            let Some(m) = MINES.iter().find(|m| m.name == name) else {
                continue;
            };
            let ids: Vec<String> = (m.ids.iter())
                .map(|i| format!("{},{},{}", i.0, i.1, i.2))
                .collect();
            println!("{name}: {} over {}", ids.join("/"), m.over);
            let lines = Lines::lay(m.seed, m.ids, &Settings::default()).expect("places");
            match lines.ride(m.over) {
                Ok((_, ride)) => println!(
                    "  fits, {:.0} m",
                    ride.legs.iter().map(|l| l.len).sum::<f64>()
                ),
                Err(e) => println!("  {e}"),
            }
            continue;
        };
        let dug = Places::new(n.seed).dig(n.id, &Settings::default());
        let routes = dug.routes(n.over).expect("lines of the place");
        let ride = Ride::new(dug, &routes).expect("a named ride");
        let mut s = 0.0;
        println!("{name}");
        for leg in &ride.legs {
            println!(
                "  at {s:.1}: into {:.1}, own {:.1}, to seam {:.1}, past {:.1}, over {:?}",
                leg.into.len(),
                leg.len,
                leg.to_seam,
                leg.past_seam,
                leg.over
            );
            s += leg.len + leg.to_seam + leg.past_seam;
        }
        println!("  a lap {s:.1}");
    }
}
