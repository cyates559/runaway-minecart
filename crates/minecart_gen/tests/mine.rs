//! The new mine (round `mine-1`): the same place however it is come by, its doors apart, and
//! its lines what they promise.

use minecart_gen::mine::vary::Vary;
use minecart_gen::mine::{Door, End, Id, Kind, Lane, Places, Settings, NEAR, OVER};
use minecart_gen::track::{Piece, Turtle, TurtleState};

/// Places with lanes: a mine's seed and the place.
const LANES: [(u64, Id); 3] = [(5, (0, 3, 3)), (3, (0, 1, 3)), (5, (3, 3, 2))];

/// Quick settings: fewer ways looked at, the same rules.
fn quick() -> Settings {
    Settings {
        tries: 4000,
        keep: 8,
        rounds: 2,
        split_every: 700.0,
        ..Settings::default()
    }
}

fn window(from: Id, n: i64) -> Vec<Id> {
    (0..n)
        .flat_map(|i| {
            (0..n).flat_map(move |j| (0..n).map(move |k| (from.0 + i, from.1 + j, from.2 + k)))
        })
        .collect()
}

/// A place worked out alone, after a window of others, and after another window backwards has
/// the same doors and is of the same kind; both places of a door have it; and no two doors of
/// a place run into each other.
#[test]
fn a_place_is_the_same_however_it_is_come_by() {
    let id = (1, 1, 3);
    let alone = Places::new(3);
    let want = (alone.kind(id), alone.doors_of(id));
    assert!(!want.1.is_empty());
    let ahead = Places::new(3);
    for i in window((0, 0, 2), 3) {
        ahead.doors_of(i);
    }
    assert_eq!(want, (ahead.kind(id), ahead.doors_of(id)));
    let back = Places::new(3);
    for i in window((1, 1, 3), 3).into_iter().rev() {
        back.kind(i);
    }
    assert_eq!(want, (back.kind(id), back.doors_of(id)));
    let spots = |d: &Door| {
        (-10..=10)
            .map(|t| d.along(t as f64 * 3.0))
            .collect::<Vec<_>>()
    };
    for i in window((0, 0, 2), 3) {
        let doors = ahead.doors_of(i);
        for (a, d) in doors.iter().enumerate() {
            let other = if d.upper == i { d.lower } else { d.upper };
            assert!(ahead.doors_of(other).contains(d), "{d:?}");
            for e in &doors[a + 1..] {
                for p in spots(d) {
                    for q in spots(e) {
                        let apart = ((p.x - q.x).powi(2) + (p.z - q.z).powi(2)).sqrt();
                        assert!(apart > NEAR || (p.y - q.y).abs() > OVER, "{d:?} {e:?}");
                    }
                }
            }
        }
        if ahead.kind(i) == Kind::Tunnels {
            assert!(doors.iter().all(|d| {
                let other = if d.upper == i { d.lower } else { d.upper };
                ahead.kind(other) != Kind::Tunnels
            }));
        }
    }
}

/// Every line is the game's own pieces from its door or switch to its other end, to the
/// centimetre and on its heading and slope; it falls all the way but for its humps and jumps; no two come nearer than they may
/// but where they part and meet; every way in has a way on; and a place dug twice is the same.
#[test]
fn the_lines_of_a_place_are_real_and_clear() {
    let ids = [((0, 0, 2), false), ((1, 0, 3), false), (LANES[0].1, true)];
    real_and_clear(5, &ids, &quick());
}

/// The same without more kinds of curve, with each way by itself and with all together.
#[test]
fn varied_lines_are_real_and_clear() {
    let ids = [((0, 0, 2), false), ((1, 0, 3), false), ((2, 1, 6), false)];
    std::thread::scope(|t| {
        for (seed, ways) in [
            (5, "none"),
            (5, "sizes"),
            (5, "slopes"),
            (5, "figures"),
            (5, "all"),
            (8, "all"),
        ] {
            let set = Settings {
                vary: Vary::named(ways).unwrap(),
                ..quick()
            };
            t.spawn(move || real_and_clear(seed, &ids, &set));
        }
    });
}

fn real_and_clear(seed: u64, ids: &[(Id, bool)], set: &Settings) {
    let places = Places::new(seed);
    for &(id, lanes) in ids {
        let dug = places.dig(id, set);
        assert!(!lanes || dug.lanes.len() > 1);
        assert_eq!(dug.lines, Places::new(seed).dig(id, set).lines);
        assert!(dug.unserved.iter().all(|&d| !dug.is_in(d)), "{id:?}");
        let mut ways = Vec::new();
        for l in &dug.lines {
            let mut at: TurtleState = l.start;
            let mut way = Vec::new();
            for p in &l.pieces {
                let (s, e) = Turtle::integrate(at, p);
                way.extend(s.iter().step_by(8).map(|s| (s.s, s.frame.pos)));
                at = e;
            }
            let hop = |s: f64| {
                let small = l.small.iter().any(|&(_, a, b)| s >= a - 2.0 && s <= b);
                small || l.highlight.is_some_and(|(_, a, b)| s >= a - 2.0 && s <= b)
            };
            assert!(way
                .windows(2)
                .all(|w| hop(w[0].0) || w[1].1.y < w[0].1.y + 1e-9));
            for &(_, a, b) in &l.small {
                for x in dug.lines.iter().flat_map(|x| [x.from, x.to]) {
                    let End::On(m, s) = x else { continue };
                    let near = std::ptr::eq(&dug.lines[m], l) && s > a - 20.0 && s < b + 20.0;
                    assert!(!near, "a switch at {s:.0} m by a small hop");
                }
            }
            let (goal, slope) = match l.to {
                End::Door(d) => (dug.doors[d].at, dug.doors[d].slope),
                End::On(m, s) => {
                    let mut at = dug.lines[m].start;
                    let mut on = None;
                    for p in &dug.lines[m].pieces {
                        if on.is_none() && at.s + p.len() >= s {
                            let rest = Piece::Straight { len: s - at.s };
                            assert!(matches!(p, Piece::Straight { .. }), "{p:?}");
                            on = Some(Turtle::end(at, &rest).pos);
                        }
                        at = Turtle::end(at, p);
                    }
                    let near = |w: &&minecart_gen::mine::Laid| w.s >= s - 2.6;
                    let on_it = dug.lines[m].way.iter().find(near).unwrap();
                    (on.unwrap(), on_it.slope)
                }
                // (A dead end choice has nowhere to arrive at.)
                End::Nowhere => (at.pos, -at.pitch.to_degrees()),
                End::Lane(_) => unreachable!(),
            };
            assert!((at.pos - goal).length() < 0.01, "{:?}", l.to);
            assert!((at.pitch.to_degrees() + slope).abs() < 1e-6);
            ways.push(way);
        }
        for (a, wa) in ways.iter().enumerate() {
            for (b, wb) in ways.iter().enumerate().skip(a + 1) {
                let ends: Vec<_> = [(b, a), (a, b)]
                    .into_iter()
                    .flat_map(|(x, y)| [dug.lines[x].from, dug.lines[x].to].map(|e| (x, y, e)))
                    .filter_map(|(x, y, e)| match e {
                        End::On(m, s) if m == y => Some((x, s, e == dug.lines[x].from)),
                        _ => None,
                    })
                    .collect();
                for (sa, p) in wa {
                    for (sb, q) in wb {
                        let apart = ((p.x - q.x).powi(2) + (p.z - q.z).powi(2)).sqrt();
                        if apart > NEAR - 0.6 || (p.y - q.y).abs() > OVER - 0.6 {
                            continue;
                        }
                        // Lanes, and the metres where a line comes onto one or leaves it.
                        let of = |x: usize, s: f64| {
                            let on =
                                |l: &&Lane| l.line == x && s > l.from - 45.0 && s < l.to + 45.0;
                            dug.lines[x].change || dug.lanes.iter().any(|l| on(&l))
                        };
                        let change = dug.lines[a].change || dug.lines[b].change;
                        if of(a, *sa) && of(b, *sb) && (change || apart > 2.5) {
                            continue;
                        }
                        let at_switch = ends.iter().any(|&(x, s, first)| {
                            let (own, host) = if x == a { (sa, sb) } else { (sb, sa) };
                            let l = dug.lines[x].len;
                            let own = if first { *own } else { l - own };
                            (host - s).abs() < 40.0 && own < 40.0
                        });
                        assert!(
                            at_switch,
                            "lines {a} and {b} of {id:?} at {sa:.0} and {sb:.0} m"
                        );
                    }
                }
            }
        }
    }
}

/// Neighbours never have the same highlight, whichever of them is asked first; and no switch
/// stands within one.
#[test]
fn no_two_places_side_by_side_have_the_same_highlight() {
    let (a, b) = (Places::new(5), Places::new(5));
    let ids: Vec<_> = (0..4)
        .flat_map(|x| (0..4).flat_map(move |z| (1..5).map(move |l| (x, z, l))))
        .collect();
    let mut with = 0;
    for &id in ids.iter().rev() {
        b.highlight(id);
    }
    for &id in &ids {
        let own = a.highlight(id);
        assert_eq!(own, b.highlight(id), "{id:?}");
        with += usize::from(own.is_some());
        for d in a.doors_of(id) {
            let other = if d.upper == id { d.lower } else { d.upper };
            assert!(
                own.is_none() || own != a.highlight(other),
                "{id:?} {other:?}"
            );
        }
    }
    assert!(with * 3 > ids.len() * 2, "{with} of {}", ids.len());
    let dug = a.dig((1, 0, 3), &Settings::default());
    for (i, l) in dug.lines.iter().enumerate() {
        let Some((h, from, to)) = l.highlight else {
            continue;
        };
        assert_eq!(Some(h), dug.highlight);
        assert!(from >= 0.0 && from < to && to <= l.len);
        // It lies where the line says: straight up to it, and not straight in it.
        let mut s = 0.0;
        let begins = l.pieces.iter().any(|p| {
            s += p.len();
            matches!(p, Piece::Straight { .. }) && (s - from).abs() < 1e-3
        });
        assert!(begins, "{h:?} at {from:.1} m of {:?}", l.pieces);
        for x in dug.lines.iter().flat_map(|x| [x.from, x.to]) {
            if let End::On(m, s) = x {
                assert!(m != i || s <= from || s >= to, "a switch at {s:.0} m");
            }
        }
    }
}

/// Lanes lie 2.7 m apart at one height, three at the most; they lead to at least two places; a
/// change of lane goes from one to the next; and from a lane that is closed there is a change to
/// an open one right before the stop.
#[test]
fn lanes_run_side_by_side_and_lead_apart() {
    for (seed, id) in LANES {
        let dug = Places::new(seed).dig(id, &quick());
        let at = |line: usize, s: f64| {
            let way = &dug.lines[line].way;
            let i = way.partition_point(|w| w.s <= s).clamp(1, way.len() - 1);
            let (a, b) = (&way[i - 1], &way[i]);
            a.at + (b.at - a.at) * ((s - a.s) / (b.s - a.s))
        };
        let on = |l: &Lane, z: f64| z >= l.at && z <= l.at + l.to - l.from;
        assert!(dug.lanes.len() > 1, "{id:?}");
        for z in (0..300).step_by(5).map(f64::from) {
            let here: Vec<&Lane> = dug.lanes.iter().filter(|l| on(l, z)).collect();
            assert!(here.len() < 4);
            for (i, a) in here.iter().enumerate() {
                for b in &here[i + 1..] {
                    let d = at(a.line, a.from + z - a.at) - at(b.line, b.from + z - b.at);
                    assert!(
                        (d.length() - (a.x - b.x).abs()).abs() < 0.02,
                        "{d:?} at {z}"
                    );
                    assert!(d.y.abs() < 0.02);
                }
            }
        }
        let mut goes: Vec<Id> = Vec::new();
        for l in &dug.lanes {
            let mut to = dug.lines[l.line].to;
            while let End::On(m, _) = to {
                to = dug.lines[m].to;
            }
            let End::Door(d) = to else { unreachable!() };
            goes.push(dug.doors[d].lower);
        }
        goes.sort();
        goes.dedup();
        assert!(goes.len() > 1, "{id:?}: every lane leads to {goes:?}");
        // Where a lane is, and the metre along the stretch.
        let lane = |line: usize, s: f64| {
            let l = dug.lanes.iter().find(|l| l.line == line).unwrap();
            assert!(s >= l.from && s <= l.to, "{s:.0} m is no lane of {l:?}");
            (l, l.at + s - l.from)
        };
        let changes: Vec<_> = dug
            .lines
            .iter()
            .filter(|l| l.change && l.len < 40.0)
            .map(|l| {
                let (End::On(a, s), End::On(b, t)) = (l.from, l.to) else {
                    unreachable!()
                };
                let (a, b) = (lane(a, s), lane(b, t));
                assert!((b.1 - a.1 - 36.0).abs() < 1e-6);
                assert!(((a.0.x - b.0.x).abs() - 2.7).abs() < 1e-6);
                (a.0.line, b.0.line, a.1)
            })
            .collect();
        assert!(!changes.is_empty());
        let shut: Vec<(usize, f64)> = (dug.stops.iter())
            .filter(|x| !dug.dead.iter().any(|d| d.line == x.0))
            .map(|&(l, s)| (l, lane(l, s).1))
            .collect();
        for &(line, z) in &shut {
            let open = |other: usize| {
                let l = dug.lanes.iter().find(|l| l.line == other).unwrap();
                on(l, z) && !shut.iter().any(|x| x.0 == other && (x.1 - z).abs() < 1.0)
            };
            let way = |c: &&(usize, usize, f64)| c.0 == line && (z - c.2 - 40.0).abs() < 1e-6;
            assert!(changes.iter().filter(way).any(|c| open(c.1)), "{id:?} {z}");
        }
    }
}

/// A number for a text (FNV-1a). Rust writes a float so that it reads back the same, so two
/// texts are alike only where every digit is.
fn mark(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The places compared below: a cavern, a chasm and a shaft, near the top and far down, and a
/// tunnel ground with lanes.
const PLACES: [(u64, Id); 4] = [(3, (0, 0, 3)), (3, (2, 2, 11)), (3, (1, 1, 3)), LANES[0]];
/// Their doors, their lines and lanes, and their rails.
const SAME: [(Kind, u64, u64, u64); 4] = [
    (
        Kind::Cavern,
        0x03cb_3f66_f382_1878,
        0xc5a2_2b43_b17d_13f1,
        0x91e5_7511_e233_d8d9,
    ),
    (
        Kind::Chasm,
        0x0632_1f53_657b_bbaf,
        0x8f38_cf3b_9d00_6761,
        0x8b9c_6fa0_83b2_9ba6,
    ),
    (
        Kind::Shaft,
        0x15eb_0cb9_172a_42d9,
        0x3164_8995_3905_95e9,
        0xdd7a_e425_25c0_db1c,
    ),
    (
        Kind::Tunnels,
        0x8961_c947_ff0d_2a35,
        0x84fb_ca9f_2f5d_5507,
        0x4e95_7aad_7b84_7ef7,
    ),
];

/// Two players with one seed must see the same mine without sending it to each other (user,
/// 2026-12-22), whatever machine each has. So the doors, the lines and the rails of a place of
/// every kind are compared, to the last digit, with numbers written down here. Run it on
/// Windows *and* Linux after a change (zeus: `notes/rounds/mine-1.md`); the gate alone runs on
/// Windows only. A change that is meant: write the new numbers down, from the failure's text.
#[test]
fn the_same_mine_on_every_machine() {
    let set = quick();
    let mut got = Vec::new();
    for (seed, id) in PLACES {
        let places = Places::new(seed);
        let dug = places.dig(id, &set);
        let mut rails = String::new();
        for l in &dug.lines {
            let mut at = l.start;
            for p in &l.pieces {
                let (s, e) = Turtle::integrate(at, p);
                for s in s.iter().step_by(8) {
                    rails += &format!("{:?}{:?}{:?}", s.s, s.frame.pos, s.frame.up);
                }
                at = e;
            }
        }
        got.push((
            places.kind(id),
            mark(&format!("{:?}", places.doors_of(id))),
            mark(&format!("{:?}{:?}{:?}", dug.lines, dug.lanes, dug.stops)),
            mark(&rails),
        ));
    }
    assert_eq!(got, SAME);
}
