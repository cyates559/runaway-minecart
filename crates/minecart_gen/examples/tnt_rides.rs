//! Where a ride of the endless mine meets carts full of TNT (round `tnt-cart`): for each mine the
//! ride of someone who never leans at a switch, and every such cart on a way out of a switch on
//! it, with the lean that leads into it.
//!
//! ```text
//! cargo run -p minecart_gen --example tnt_rides -- 1-100 1500 [rock]
//! ```
//!
//! Mines, and metres ridden. With `rock` the rock is dug round each cart that is found (seconds
//! a place), and it is said only if it is still there then.

use std::collections::BTreeMap;

use minecart_gen::camera::par_rows;
use minecart_gen::mine::drive::{Come, Drive};
use minecart_gen::mine::in_way::What;
use minecart_gen::mine::net::Net;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::start::{led_in, way_in, FIRST};
use minecart_gen::mine::{Dug, Id, Places, Settings};
use minecart_gen::track::{Hazard, Route, Side};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (a, b) = args[0].split_once('-').expect("from-to");
    let (a, b): (u64, u64) = (a.parse().unwrap(), b.parse().unwrap());
    let far: f64 = args[1].parse().expect("metres");
    let with_rock = args.get(2).is_some_and(|x| x == "rock");
    let rows = par_rows((b - a + 1) as usize, |i| ride(a + i as u64, far, with_rock));
    let (mut met, mut km) = (0, 0.0);
    let mut closed = Closed::new();
    for (ridden, said, own) in &rows {
        own.iter()
            .for_each(|(k, n)| *closed.entry(k).or_default() += n);
        km += ridden / 1000.0;
        met += said.len();
        said.iter().for_each(|s| println!("{s}"));
    }
    println!(
        "{} mines, {km:.0} km ridden, {met} carts by the way; closed ways: {closed:?}",
        rows.len()
    );
}

/// How many closed ways were passed, by what closes them.
type Closed = BTreeMap<&'static str, usize>;

fn ride(seed: u64, far: f64, with_rock: bool) -> (f64, Vec<String>, Closed) {
    let places = Places::new(seed);
    let mut dugs: BTreeMap<Id, Dug> = BTreeMap::new();
    let mut net = Net::default();
    let first = led_in(places.dig(FIRST, &Settings::default()));
    let Some(line) = way_in(&first) else {
        return (0.0, vec![format!("mine {seed}: no way in")], Closed::new());
    };
    let from = (FIRST, line);
    net.add(&first).expect("the first place");
    dugs.insert(FIRST, first);
    let mut d = Drive::new(&net, from, 0.0, 15.0).expect("a line to begin with");
    let (mut said, mut switches) = (Vec::new(), 0);
    let mut closed = Closed::new();
    while d.s < far {
        for (_, door) in d.ways.held(&net) {
            let Some(door) = door.filter(|x| !net.knows(x.lower)) else {
                continue;
            };
            let dug = places.dig(door.lower, &Settings::default());
            if net.add(&dug).is_err() {
                return (d.s, said, closed);
            }
            dugs.insert(door.lower, dug);
        }
        let come = d.step(&net);
        let Some(Come::Switch(sw, (id, line), at)) = come else {
            match come {
                Some(_) => return (d.s, said, closed),
                None => continue,
            }
        };
        switches += 1;
        let host = net.line((id, line)).expect("a known line");
        let split = host.splits.iter().find(|x| (x.at - at).abs() < 0.5);
        let mut ways: Vec<(Route, usize, f64)> = vec![(Route::Straight, line, at)];
        for (side, other) in split.iter().flat_map(|x| &x.ways) {
            let route = match side {
                Side::Left => Route::Left,
                Side::Right => Route::Right,
            };
            ways.push((route, *other, 0.0));
        }
        for (route, line, on) in ways {
            let way = net.line((id, line)).expect("a known line");
            let to = (way.splits.iter().map(|x| x.at))
                .find(|x| *x > on + 0.5)
                .unwrap_or(way.len);
            let own = way
                .meets
                .iter()
                .find(|m| m.0 > on && m.0 < to && m.1.tnt().is_some());
            // (By what closes it: a stop, a boulder, rails that end, a cart.)
            let shut = |m: &&(f64, Hazard)| m.0 > on && m.0 < to && m.1.side().is_none();
            if let Some((_, h)) = way.meets.iter().find(shut) {
                *closed.entry(h.name()).or_default() += 1;
            }
            let Some((z, h)) = own else { continue };
            let cart = h.tnt().expect("a cart");
            if with_rock {
                let dug = &dugs[&id];
                let rock = Rock::new(&places, dug, &Digging::default(), Look::of(seed, id));
                let there = |w: &What| matches!(w, What::Closed(s) if s.tnt().is_some());
                if !rock.ways[line].in_way.iter().any(there) {
                    continue;
                }
            }
            said.push(format!(
                "mine {seed}: switch {switches} at {:.0} m, {route:?} (nobody leans: {:?}), cart {:.0} m on, off the rails {}, wheels {:?}; {id:?} line {line} at {z:.1}",
                d.s, sw.default_route, z - on, cart.off, cart.wheels()
            ));
        }
        assert!(d.take(&sw, sw.default_route));
    }
    (d.s, said, closed)
}
