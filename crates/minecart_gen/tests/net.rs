//! The net of the new mine (round `mine-4`): a driver rides every line of two places and takes
//! every way out of every switch, by aim and by chance; nothing it meets at a joint may jump;
//! and what is come to by two ways is one track.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use minecart_gen::mine::drive::{plans, Come, Drive, Joints};
use minecart_gen::mine::net::{Net, Onward, Rail, AHEAD};
use minecart_gen::mine::{grade_at, Dug, End, Id, Line, Places, Settings};
use minecart_gen::rng::Rng;
use minecart_gen::track::{Frame, Hazard, HazardKind, Route, Segment, Show, SpeedModel};

/// Pairs of places with a door between them: a mine's seed and the two. A chasm over a cave, a
/// shaft over a chasm, and a tunnel ground with lanes over the place under it.
const PAIRS: [(u64, [Id; 2]); 2] = [(8, [(2, 2, 1), (2, 1, 2)]), (106, [(0, 0, 1), (0, 1, 2)])];
/// A place with lanes, one of them closed, alone.
const LANES: (u64, Id) = (1, (1, 0, 3));

/// Fewer ways looked at than the game does, by the same rules and with as many switches: most of
/// the time goes into the digging. (With the game's own settings: `notes/rounds/mine-4.md`.)
fn quick() -> Settings {
    Settings {
        tries: 4000,
        keep: 8,
        rounds: 2,
        ..Settings::default()
    }
}

struct Mine {
    dug: Vec<Dug>,
    net: Net,
}

/// Every mine of the tests, dug once and side by side.
fn mines() -> &'static [Mine] {
    static MINES: OnceLock<Vec<Mine>> = OnceLock::new();
    MINES.get_or_init(|| {
        let mut asked: Vec<(u64, Vec<Id>)> = PAIRS.iter().map(|p| (p.0, p.1.to_vec())).collect();
        asked.push((LANES.0, vec![LANES.1]));
        std::thread::scope(|scope| {
            let dig = |seed: u64, id: Id| {
                scope.spawn(move || {
                    let clock = std::time::Instant::now();
                    let dug = Places::new(seed).dig(id, &quick());
                    println!(
                        "{seed} {id:?} dug in {:.1} s",
                        clock.elapsed().as_secs_f64()
                    );
                    dug
                })
            };
            let work: Vec<Vec<_>> = asked
                .iter()
                .map(|(seed, ids)| ids.iter().map(|&id| dig(*seed, id)).collect())
                .collect();
            let done = work.into_iter().map(|w| {
                let dug: Vec<Dug> = w.into_iter().map(|w| w.join().unwrap()).collect();
                let net = Net::of(&dug).expect("a net of the places");
                Mine { dug, net }
            });
            done.collect()
        })
    })
}

/// The usual speed at the beginning of a line.
fn usual(mine: &Mine, rail: Rail) -> f64 {
    let dug = mine.dug.iter().find(|d| d.id == rail.0).unwrap();
    let m = SpeedModel::default();
    let g = grade_at(-dug.lines[rail.1].start.pos.y).to_radians();
    ((m.gravity * g.sin() - m.c_rr * m.gravity * g.cos()) / m.c_drag).sqrt()
}

fn drive(mine: &Mine, from: Rail) -> Drive {
    Drive::new(&mine.net, from, 0.0, usual(mine, from)).expect("a line to begin with")
}

/// What was laid lies on the real track, by the line's own spots, and is only ridden.
fn lies_on_the_lines(mine: &Mine, d: &Drive) {
    for seg in d.track.segments() {
        if let Some(before) = seg.parent.and_then(|p| d.track.segment_by_id(p)) {
            assert_eq!(before.s_end(), seg.s_start());
        }
        assert_eq!(seg.show, Show::Ridden);
        let (rail, at) = d.ways.place_on(seg, seg.s_start()).unwrap();
        let dug = mine.dug.iter().find(|x| x.id == rail.0).unwrap();
        for w in &dug.lines[rail.1].way {
            if w.s >= at && w.s <= at + seg.len() {
                let off = seg.eval(seg.s_start() + w.s - at).pos.distance(w.at);
                assert!(off < 0.01, "{off:.3} m off line {rail:?} at {:.0} m", w.s);
            }
        }
    }
}

/// The checks below, each on the same mines: one test, since every test is a process of its own
/// and would dig them again.
#[test]
fn the_net_of_two_places_is_ridden() {
    mines();
    std::thread::scope(|scope| {
        scope.spawn(every_line_and_every_way_out_is_ridden);
        scope.spawn(whatever_is_chosen_the_track_goes_on);
        scope.spawn(two_ways_lead_to_the_same_track);
        scope.spawn(a_line_that_does_not_fit_is_noticed);
    });
}

/// A line that leaves another a metre from where it was laid to is seen at the joint.
fn a_line_that_does_not_fit_is_noticed() {
    let mut dug = mines()[0].dug.clone();
    let line = |l: &&mut Line| matches!(l.from, End::On(..));
    let off = dug[0].lines.iter_mut().find(line).expect("a fork");
    let End::On(m, s) = off.from else {
        unreachable!()
    };
    off.from = End::On(m, s + 1.0);
    let net = Net::of(&dug).expect("a net all the same");
    let mut worst = 0.0_f64;
    for (from, plan) in plans(&net, &net.starts()).into_values() {
        let mut d = Drive::new(&net, from, 0.0, 18.0).unwrap();
        d.follow(&net, &plan, f64::INFINITY);
        worst = worst.max(d.joints.apart);
    }
    assert!((worst - 1.0).abs() < 0.01, "{worst:.3} m apart");
}

/// Every line of two places is ridden from end to end and every way out of every switch taken, by
/// aim; at no joint of anything laid ahead does the track jump, turn, tilt or lean over; nobody
/// is pulled harder than a cart that leans can hold; and every ride ends at a door.
fn every_line_and_every_way_out_is_ridden() {
    for (n, mine) in mines().iter().enumerate() {
        let starts = mine.net.starts();
        let plans = plans(&mine.net, &starts);
        let (mut joints, mut most) = (Joints::default(), (0, 0));
        let mut ridden: BTreeSet<(Rail, u64)> = BTreeSet::new();
        let mut pull = (0.0_f64, 0.0_f64);
        let bare = starts.iter().map(|&s| (s, Vec::new()));
        let mut rides = 0;
        for (from, plan) in bare.chain(plans.values().cloned()) {
            let mut d = drive(mine, from);
            let come = d.follow(&mine.net, &plan, f64::INFINITY);
            let ends = matches!(come, Come::Door(_)) || dead_end(mine, &come);
            assert!(ends, "{plan:?}: {come:?}");
            lies_on_the_lines(mine, &d);
            joints = joints.with(d.joints);
            most = (most.0.max(d.most.0), most.1.max(d.most.1));
            for p in &d.passed {
                // (By the middle of every metre.)
                let metre = |x: f64| (x + 0.5) as u64;
                ridden.extend((metre(p.from)..metre(p.to)).map(|m| (p.rail, m)));
                pull = (pull.0.max(p.pull.0), pull.1.max(p.pull.1));
            }
            rides += 1;
        }
        let splits: usize = mine.net.lines().map(|x| x.1.splits.len()).sum();
        let ways: usize = (mine.net.lines())
            .flat_map(|x| &x.1.splits)
            .map(|x| 1 + x.ways.len())
            .sum();
        println!(
            "mine {n}: {} lines, {splits} switches with {ways} ways out, {rides} rides; {joints:?}; \
             pulled {:.0} degrees (no lean), {:.0} (the fastest); at most {} segments and {} ends",
            mine.net.lines().count(), pull.0, pull.1, most.0, most.1
        );
        assert_eq!(plans.len(), ways, "a way out nobody can come to");
        for (rail, host) in mine.net.lines() {
            let not: Vec<u64> = (0..host.len.floor() as u64)
                .filter(|&m| !ridden.contains(&(rail, m)))
                .collect();
            assert!(not.is_empty(), "line {rail:?}: not ridden at {not:?}");
        }
        assert!(joints.apart < 0.005 && joints.heading < 1e-4 && joints.upright < 1e-4);
        assert!(pull.1 < 55.0);
    }
}

/// The most track there is behind what closes a dead end choice, metres.
const SHOWN: f64 = 40.0;

/// Whether a ride has come to the end of a dead end choice: a line that leads nowhere, closed
/// before its end (behind a boulder there may be some track for show).
fn dead_end(mine: &Mine, come: &Come) -> bool {
    let Come::End(rail) = come else { return false };
    let host = mine.net.line(*rail).expect("a line");
    host.onward == Onward::Open && host.stops.iter().any(|s| *s > host.len - SHOWN)
}

/// By chance: whatever is chosen, the track goes on ahead of the cart to a door, for the metres
/// the game asks for; only a closed lane or a dead end choice stops it, and its stops stand right after the switch.
fn whatever_is_chosen_the_track_goes_on() {
    let mut stopped = 0;
    let stops = |h: &Hazard| matches!(h.kind, HazardKind::Block { .. });
    for (n, mine) in mines().iter().enumerate() {
        for from in mine.net.starts() {
            assert!(mine.net.leads_out(from, 0.0), "{from:?}");
            for luck in 0..12 {
                let mut r = Rng::new(luck, from.1 as u64, n as u64);
                let mut d = drive(mine, from);
                loop {
                    let come = d.on(&mine.net);
                    for (s, door) in d.ways.held(&mine.net) {
                        // (Or behind what a dead end choice ends at.)
                        let all = d.track.live_segments().flat_map(|x| x.hazards.clone());
                        let shut = all.filter(stops).any(|h| h.s0 < s && h.s0 > s - SHOWN);
                        assert!(door.is_some() || shut, "the track ends at {s:.0} m");
                    }
                    let Come::Switch(sw, rail, at) = come else {
                        assert!(matches!(come, Come::Door(_)), "{come:?}");
                        break;
                    };
                    // Whoever comes to a switch has a way on.
                    assert!(mine.net.leads_out(rail, at - 1.0), "{rail:?} at {at:.0} m");
                    let ways: Vec<Route> = sw.routes().map(|w| w.0).collect();
                    let route = ways[r.below(ways.len() as u64) as usize];
                    assert!(d.take(&sw, route));
                    let next = d.track.next_switch().map_or(f64::INFINITY, |s| s.frog_s);
                    let ahead = d.track.hazards_ahead(d.s).into_iter().map(|x| x.1);
                    if let Some(h) = ahead.filter(stops).find(|h| h.s0 < next) {
                        assert!(
                            h.s0 - d.s < 45.0,
                            "stops {:.0} m after a switch",
                            h.s0 - d.s
                        );
                        stopped += 1;
                        break;
                    }
                    assert!(
                        d.track.s_end().unwrap() > d.s + AHEAD.0
                            || !d.ways.held(&mine.net).is_empty()
                    );
                }
            }
        }
    }
    println!("{stopped} rides ended at a closed lane's stops");
    assert!(stopped > 0);
}

/// The same rails, to a hundredth of a millimetre.
fn same(a: &Frame, b: &Frame) {
    let off = [a.pos - b.pos, a.tangent - b.tangent, a.up - b.up].map(|v| v.length());
    assert!(off.iter().all(|o| *o < 1e-5), "{off:?}: {a:?} {b:?}");
}

/// One place come to by two ways: the cart counts its metres differently, and the rails under it
/// are the same, whether both ways are laid ahead of it at once or it comes
/// there on two rides that began alike.
fn two_ways_lead_to_the_same_track() {
    let (mut at_once, mut on_two_rides) = (0, 0);
    for mine in mines() {
        for from in mine.net.starts() {
            // Where a ride has come to on the real track, to the millimetre: its own metres and
            // the frame there.
            let mut been: BTreeMap<(Rail, u64), (f64, Frame)> = BTreeMap::new();
            for luck in 0..12 {
                let mut r = Rng::new(luck, from.1 as u64, 5);
                let mut d = drive(mine, from);
                loop {
                    let come = d.on(&mine.net);
                    let (rail, at) = d.ways.place(&d.track, d.s).unwrap();
                    let now = (d.s, d.track.eval(d.s).unwrap());
                    let was = *been
                        .entry((rail, (at * 1000.0).round() as u64))
                        .or_insert(now);
                    same(&was.1, &now.1);
                    on_two_rides += usize::from((was.0 - now.0).abs() > 1.0);
                    // What is laid ahead: where two segments lie on the same metres of a line,
                    // they are the same rails, and the real track has those metres once.
                    let laid: Vec<(Rail, f64, &Segment)> = (d.track.live_segments())
                        .map(|s| (d.ways.place_on(s, s.s_start()).unwrap(), s))
                        .map(|((rail, at), s)| (rail, at, s))
                        .collect();
                    let mut twice = false;
                    for (i, a) in laid.iter().enumerate() {
                        for b in laid[i + 1..].iter().filter(|b| b.0 == a.0) {
                            let (from, to) = (a.1.max(b.1), (a.1 + a.2.len()).min(b.1 + b.2.len()));
                            let steps = ((to - from) / 5.0).ceil() as usize;
                            for k in 0..=steps {
                                let at = from + (to - from) * k as f64 / steps.max(1) as f64;
                                if to - from > 0.1 {
                                    let on = |x: &(Rail, f64, &Segment)| {
                                        x.2.eval(x.2.s_start() + at - x.1)
                                    };
                                    same(&on(a), &on(b));
                                    twice = true;
                                }
                            }
                        }
                    }
                    let all: f64 = laid.iter().map(|x| x.2.len()).sum();
                    let reach = d.ways.reach(&d.track);
                    let real: f64 = reach.values().flatten().map(|(a, b)| b - a).sum();
                    assert_eq!(twice, real < all - 0.05, "{real:.2} of {all:.2} m");
                    at_once += usize::from(twice);
                    let Come::Switch(sw, ..) = come else { break };
                    let ways: Vec<Route> = sw.routes().map(|w| w.0).collect();
                    assert!(d.take(&sw, ways[r.below(ways.len() as u64) as usize]));
                }
            }
        }
    }
    println!("{at_once} times one track was laid by two ways at once; {on_two_rides} spots come to by another way than before");
    assert!(at_once > 0 && on_two_rides > 0);
}

/// Every door in has a track behind it, also where the usual rounds find none: the cart rode into
/// rock at this one after 9 km (mine 4). It is the game's own settings that failed here.
#[test]
fn a_dead_door_is_dug_again() {
    let dug = Places::new(4).dig((3, 0, 3), &Settings::default());
    let dead: Vec<usize> = (dug.unserved.iter().copied())
        .filter(|&d| dug.is_in(d))
        .collect();
    assert!(dead.is_empty(), "no line behind {dead:?}");
    // Worth something only as long as the usual rounds do not do.
    assert!(dug.rounds > 2 * Settings::default().rounds);
    // Its lines may bend sooner behind a door, and are ridden all the same.
    let net = Net::of([&dug]).expect("a net");
    let mut joints = 0;
    for (from, plan) in plans(&net, &net.starts()).into_values() {
        let mut d = Drive::new(&net, from, 0.0, 18.0).unwrap();
        d.follow(&net, &plan, f64::INFINITY);
        let j = d.joints;
        assert!(
            j.apart < 0.005 && j.heading < 1e-4 && j.upright < 1e-4,
            "{j:?}"
        );
        joints += j.seen;
    }
    assert!(joints > 0);
}
