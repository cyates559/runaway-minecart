//! Dead end choices in the endless mine (round `mine-obstacles`): laid on top of the track that
//! is there, which stays as it is; whoever does not take one has a way on; and its end is seen
//! before the switch (the user, 2026-12-27: "as long as you can see it a bit before the
//! switch/choice point").

use glam::DVec3;
use minecart_gen::camera::par_rows;
use minecart_gen::mine::net::Net;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{Dug, End, Id, Places, Settings};
use minecart_gen::supports::Rock as _;

/// Metres before the switch from which its end is seen.
const SEEN: f64 = 30.0;

/// The dead end choices of a place: the line, the one it leaves, the metre there, and its stop's.
fn dead(dug: &Dug) -> Vec<(usize, usize, f64, f64)> {
    let mut out = Vec::new();
    for (n, l) in dug.lines.iter().enumerate() {
        if l.to != End::Nowhere {
            continue;
        }
        let End::On(m, s) = l.from else {
            panic!("line {n} leaves no line");
        };
        let own: Vec<f64> = (dug.stops.iter().filter(|x| x.0 == n).map(|x| x.1)).collect();
        assert!(own.len() == 1, "line {n} has {} stops", own.len());
        out.push((n, m, s, own[0]));
    }
    out
}

#[test]
fn they_take_no_choice_away() {
    let ids: Vec<(u64, Id)> = (1..=4)
        .flat_map(|seed| (0..6).map(move |k| (seed, (k % 2, k / 2 % 2, 1 + 2 * k))))
        .collect();
    let all = par_rows(ids.len(), |i| {
        let (seed, id) = ids[i];
        let places = Places::new(seed);
        let set = Settings::default();
        let with = places.dig(id, &set);
        let plain = Settings {
            dead_ends: false,
            ..set
        };
        let without = places.dig(id, &plain);
        assert_eq!(with.lines[..without.lines.len()], without.lines[..]);
        assert_eq!(with.stops[..without.stops.len()], without.stops[..]);
        assert_eq!(with.lanes, without.lanes);
        let net = Net::of([&with]).expect("a net");
        let was = Net::of([&without]).expect("a net");
        let dead = dead(&with);
        assert_eq!(dead.len(), with.lines.len() - without.lines.len());
        for &(n, m, s, stop) in &dead {
            let here = format!("mine {seed} {id:?} line {n}");
            let len = with.lines[n].len;
            assert!(stop < len && stop > len - 6.0 && stop < 30.0, "{here}");
            assert!(!net.leads_out((id, n), 0.0), "{here}: it leads out");
            // Right before the switch and right after it there is the way on that there was.
            for at in [s - 1.0, s + 1.0] {
                let (now, was) = (net.leads_out((id, m), at), was.leads_out((id, m), at));
                assert!(now && was, "{here}: no way on");
            }
        }
        dead.len()
    });
    let n: usize = all.iter().sum();
    println!("{n} dead end choices");
    assert!(n > 8);
}

#[test]
fn the_end_is_seen_before_the_switch() {
    // (`MINECART_DEAD=1-24` looks at other mines.)
    let asked = std::env::var("MINECART_DEAD").ok();
    let (a, b) = asked.as_deref().map_or((1, 4), |n| {
        let (a, b) = n.split_once('-').expect("from-to");
        (a.parse().unwrap(), b.parse().unwrap())
    });
    let ids: Vec<(u64, Id)> = (a..=b)
        .flat_map(|seed: u64| (0..4).map(move |k| (seed, (k % 2, k / 2 % 2, 1 + 2 * k))))
        .collect();
    let all = par_rows(ids.len(), |i| {
        let (seed, id) = ids[i];
        let places = Places::new(seed);
        let dug = places.dig(id, &Settings::default());
        let dead = dead(&dug);
        if dead.is_empty() {
            return Vec::new();
        }
        let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
        let one = |&(n, m, s, stop): &(usize, usize, f64, f64)| {
            let it = rock.ways[n].at(stop).pos + DVec3::Y * 0.6;
            let eye = rock.ways[m].at(s - SEEN).pos + DVec3::Y * 2.0;
            let far = eye.distance(it) - 0.5;
            let hit = rock.hit(eye, (it - eye).normalize(), far);
            let what = format!("mine {seed} {id:?} {:?} line {n}", dug.kind);
            (what, hit.map(|h| eye.distance(h)))
        };
        dead.iter().map(one).collect()
    });
    let all: Vec<_> = all.into_iter().flatten().collect();
    let hidden: Vec<_> = all.iter().filter(|x| x.1.is_some()).collect();
    println!("{} looks, {} hidden: {hidden:#?}", all.len(), hidden.len());
    assert!(all.len() > 3 && hidden.is_empty());
}
