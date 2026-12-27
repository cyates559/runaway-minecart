//! Where in a ride the metres of its lines are met: `ride_legs cave chasm`.
//!
//! With `--ways 3:0,1,1` instead: what can be ridden there by name, after the lines were laid
//! anew ([`NAMED`], `over`): every way in at one door and out at another, and of these every two
//! and three on end that a lap has room for.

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
    let (seed, id) = word.split_once(':').expect("3:0,1,1");
    let v: Vec<i64> = id.split(',').map(|v| v.parse().expect("a cell")).collect();
    let id: Id = (v[0], v[1], v[2]);
    let dug = Places::new(seed.parse().expect("a seed")).dig(id, &Settings::default());
    let ways = ways(&dug);
    println!("{word}: {ways:?}");
    let lap = |over: &str| {
        let ride = Ride::new(dug.clone(), &dug.routes(over).ok()?)?;
        let len = |l: &minecart_gen::mine::Leg| l.len + l.to_seam + l.past_seam;
        Some(ride.legs.iter().map(len).sum::<f64>())
    };
    for a in &ways {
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
