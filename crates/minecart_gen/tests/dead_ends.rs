//! Dead end choices in the endless mine (round `mine-obstacles`): laid on top of the track that
//! is there, which stays where it is; whoever does not take one has a way on; and its end is seen
//! before the switch (the user, 2026-12-27: "as long as you can see it a bit before the
//! switch/choice point").

use std::collections::BTreeMap;

use glam::DVec3;
use minecart_gen::camera::par_rows;
use minecart_gen::mine::in_way::What;
use minecart_gen::mine::net::Net;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{Dug, End, Id, Places, Settings};
use minecart_gen::supports::Rock as _;
use minecart_gen::track::Closed;

/// Metres before the switch from which its end is seen, and where doing nothing ends the ride.
const SEEN: f64 = 30.0;
const SEEN_AHEAD: f64 = 38.0;
/// Metres from the stop of a highway's closed lane to an exit that ends.
const PAST_STOP: f64 = 60.0;

/// How a dead end choice lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Way {
    /// A short way one leans into, out of a single track or a highway's outer lane.
    Aside,
    Exit,
    /// Straight on ends, and one leans to go on.
    Ahead,
    /// A boulder on a track that another way joins further on.
    Real,
}

struct Choice {
    /// The line that ends and the metre of its end; the line before the switch, and the metre of
    /// that.
    line: usize,
    stop: f64,
    host: usize,
    at: f64,
    way: Way,
    what: Closed,
}

fn dead(dug: &Dug) -> Vec<Choice> {
    let one = |d: &minecart_gen::mine::DeadEnd| {
        let (n, what) = (d.line, d.what);
        let l = &dug.lines[n];
        let own: Vec<f64> = (dug.stops.iter().filter(|x| x.0 == n).map(|x| x.1)).collect();
        assert!(own.len() == 1, "line {n} has {} stops", own.len());
        let stop = own[0];
        let split = |x: &minecart_gen::mine::Line| match x.from {
            End::On(m, s) if m == n && s < stop => Some(s),
            _ => None,
        };
        let (host, at, way) = match (l.to, l.from) {
            (End::Nowhere, End::On(m, s)) if !dug.lines.iter().any(|x| split(x).is_some()) => {
                let lane = dug.lanes.iter().find(|x| x.line == m);
                let exit = lane.is_some_and(|x| s > x.from && s < x.to);
                (m, s, if exit { Way::Exit } else { Way::Aside })
            }
            (End::Nowhere, _) => {
                let last = dug.lines.iter().filter_map(split).fold(0.0, f64::max);
                (n, last, Way::Ahead)
            }
            (_, End::On(m, s)) => (m, s, Way::Real),
            _ => panic!("line {n} leaves no line"),
        };
        Choice {
            line: n,
            stop,
            host,
            at,
            way,
            what,
        }
    };
    dug.dead.iter().map(one).collect()
}

fn name(what: Closed) -> &'static str {
    match what {
        Closed::Stop => "a stop",
        Closed::RailsEnd(_) => "rails that end",
        Closed::Boulder { warned: true, .. } => "a boulder behind a stop",
        Closed::Boulder { warned: false, .. } => "a bare boulder",
        Closed::Tnt(_) => "a cart full of TNT",
    }
}

/// (`MINECART_DEAD=1-24` looks at other mines.)
fn places(usual: u64) -> Vec<(u64, Id)> {
    let asked = std::env::var("MINECART_DEAD").ok();
    let (a, b) = asked.as_deref().map_or((1, usual), |n| {
        let (a, b) = n.split_once('-').expect("from-to");
        (a.parse().unwrap(), b.parse().unwrap())
    });
    // (Straight on ends so rarely that the usual mines hardly have one: these places do.)
    let ahead = [
        (19, (0, 1, 5)),
        (26, (0, 0, 9)),
        (32, (1, 0, 3)),
        (37, (0, 0, 9)),
        (38, (0, 0, 9)),
    ];
    (a..=b)
        .flat_map(|seed: u64| (0..6).map(move |k| (seed, (k % 2, k / 2 % 2, 1 + 2 * k))))
        .chain(ahead.into_iter().filter(|_| asked.is_none()))
        .collect()
}

#[test]
fn they_take_no_choice_away() {
    let ids = places(8);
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
        // Every spot of track that there is without them is there with them.
        let near = |p: DVec3| {
            let ways = with.lines.iter().flat_map(|l| l.way.windows(2));
            ways.map(|w| {
                let (a, d) = (w[0].at, w[1].at - w[0].at);
                let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                p.distance(a + d * t)
            })
            .fold(f64::INFINITY, f64::min)
        };
        for (n, l) in without.lines.iter().enumerate() {
            let off = l.way.iter().map(|w| near(w.at)).fold(0.0, f64::max);
            assert!(off < 0.08, "mine {seed} {id:?}: line {n} is {off:.2} m off");
        }
        // Every line leaves and joins others where they are.
        for (n, l) in with.lines.iter().enumerate() {
            for (end, it) in [(l.from, l.way[0].at), (l.to, l.way[l.way.len() - 1].at)] {
                let End::On(m, s) = end else { continue };
                let host = &with.lines[m];
                let k = host.way.partition_point(|w| w.s < s);
                let on = (k.saturating_sub(1)..=k).filter_map(|k| host.way.get(k));
                let off = on.map(|w| w.at.distance(it)).fold(f64::INFINITY, f64::min);
                let here = format!("mine {seed} {id:?}: line {n} at {s:.1} of line {m}");
                assert!(s < host.len + 0.1 && off < 3.0, "{here}: {off:.1} m off it");
            }
        }
        let doors = |d: &Dug| {
            let of = |f: fn(&minecart_gen::mine::Line) -> End| {
                let mut v: Vec<usize> = (d.lines.iter())
                    .filter_map(|l| match f(l) {
                        End::Door(k) => Some(k),
                        _ => None,
                    })
                    .collect();
                v.sort();
                v
            };
            (of(|l| l.from), of(|l| l.to))
        };
        assert_eq!(doors(&with), doors(&without), "mine {seed} {id:?}");
        let net = Net::of([&with]).expect("a net");
        let mut n: BTreeMap<(Way, &str), usize> = BTreeMap::new();
        for c in dead(&with) {
            let here = format!(
                "mine {seed} {id:?} line {} {:?} {:?}",
                c.line, c.way, c.what
            );
            *n.entry((c.way, name(c.what))).or_default() += 1;
            // The dead way ends the ride wherever one is on it, and is short.
            let first = if c.way == Way::Ahead { c.at + 1.0 } else { 0.0 };
            assert!(c.stop - first < 45.0, "{here}: its end is far");
            assert!(!net.leads_out((id, c.line), first), "{here}: it leads out");
            // Right before the switch there is a way on, and past it on the good way.
            assert!(net.leads_out((id, c.host), c.at - 1.0), "{here}: no way on");
            let good = match c.way {
                Way::Ahead => {
                    let from = End::On(c.line, c.at);
                    let m = with.lines.iter().position(|l| l.from == from);
                    (m.expect("the way one leans into"), 0.0)
                }
                _ => (c.host, c.at + 1.0),
            };
            assert!(
                net.leads_out((id, good.0), good.1),
                "{here}: no way past it"
            );
            if c.way == Way::Exit {
                // (Its buffer stop would hide the end.)
                let own = with.stops.iter().filter(|x| x.0 == c.host);
                let hid = own.map(|x| x.1).any(|s| s < c.at && s > c.at - PAST_STOP);
                assert!(!hid, "{here}: right behind the stop of a closed lane");
            }
            if c.way == Way::Real {
                let past = |l: &minecart_gen::mine::Line| matches!(l.to, End::On(m, s) if m == c.line && s > c.stop);
                assert!(
                    with.lines.iter().any(past),
                    "{here}: nobody comes behind it"
                );
            }
        }
        n
    });
    let mut n: BTreeMap<(Way, &str), usize> = BTreeMap::new();
    for (k, v) in all.into_iter().flatten() {
        *n.entry(k).or_default() += v;
    }
    println!("{n:#?}");
    if std::env::var("MINECART_DEAD").is_ok() {
        return;
    }
    for way in [Way::Aside, Way::Exit, Way::Ahead, Way::Real] {
        assert!(n.keys().any(|k| k.0 == way), "none of {way:?}");
    }
    for what in [
        "a stop",
        "rails that end",
        "a boulder behind a stop",
        "a bare boulder",
    ] {
        assert!(n.keys().any(|k| k.1 == what), "none ends at {what}");
    }
}

#[test]
fn the_end_is_seen_before_the_switch() {
    let ids = places(4);
    let all = par_rows(ids.len(), |i| {
        let (seed, id) = ids[i];
        let places = Places::new(seed);
        let dug = places.dig(id, &Settings::default());
        let dead = dead(&dug);
        if dead.is_empty() {
            return Vec::new();
        }
        let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
        let one = |c: &Choice| {
            // (What stays there now that the rock is dug.)
            let shut = |w: &What| match w {
                What::Closed(s) if s.z == c.stop => Some(s.what),
                _ => None,
            };
            let what = (rock.ways[c.line].in_way.iter().find_map(shut)).unwrap_or(Closed::Stop);
            let up = if what == Closed::Stop { 0.6 } else { 0.3 };
            let it = rock.ways[c.line].at(c.stop).pos + DVec3::Y * up;
            let from = if c.way == Way::Ahead {
                SEEN_AHEAD
            } else {
                SEEN
            };
            let free = |before: f64| {
                let eye = rock.ways[c.host].at(c.at - before).pos + DVec3::Y * 2.0;
                let far = eye.distance(it) - 0.5;
                rock.hit(eye, (it - eye).normalize(), far).is_none()
            };
            // Where it is hidden from there: the metre before the switch from which on it is seen.
            let late = (!free(from)).then(|| {
                let hid = (0..from as usize).map(|d| d as f64).find(|d| !free(*d));
                hid.unwrap_or(from) - 1.0
            });
            let here = format!(
                "mine {seed} {id:?} {:?} line {} at {:.1}, {:?}: laid {}, is {}",
                dug.kind,
                c.line,
                c.stop,
                c.way,
                name(c.what),
                name(what)
            );
            (here, late)
        };
        dead.iter().map(one).collect()
    });
    let all: Vec<_> = all.into_iter().flatten().collect();
    if std::env::var("MINECART_DEAD").is_ok() {
        all.iter().for_each(|x| println!("{}", x.0));
    }
    let hidden: Vec<_> = all.iter().filter(|x| x.1.is_some()).collect();
    println!("{} looks, {} hidden: {hidden:#?}", all.len(), hidden.len());
    assert!(all.len() > 8 && hidden.is_empty());
}
