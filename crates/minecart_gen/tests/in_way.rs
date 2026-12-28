//! What lies in the way in the endless mine (round `mine-obstacles`), held against the rock as it
//! is dug: rocks and boulders lie on ground and never on a bridge, and everything is seen in time.
//! (`MINECART_IN_WAY=<from>-<to>`: these mines, and what is found in them.)

use glam::DVec3;
use minecart_gen::camera::par_rows;
use minecart_gen::choose::By;
use minecart_gen::mine::in_way::{Rails, Track, What};
use minecart_gen::mine::net::{Net, Ways};
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{Id, Places, Settings};
use minecart_gen::supports::Rock as _;
use minecart_gen::track::{Hazard, Thing, Track as Laid};

/// How deep under the rails the ground may be at the most, metres.
const DEEP: f64 = 1.6;

struct Found {
    /// Rocks, boulders, missing rails; and looks at them.
    n: [usize; 3],
    looks: usize,
    wrong: Vec<String>,
}

fn look(seed: u64, id: Id) -> Found {
    let places = Places::new(seed);
    let dug = places.dig(id, &Settings::default());
    let mut out = Found {
        n: [0; 3],
        looks: 0,
        wrong: Vec::new(),
    };
    if dug.in_way.is_empty() {
        return out;
    }
    let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
    let rails = Rails::of(&dug);
    let there = rock.ways.iter().enumerate();
    for (line, what) in &there
        .flat_map(|(n, w)| w.in_way.iter().map(move |x| (n, *x)))
        .collect::<Vec<_>>()
    {
        let way = &rock.ways[*line];
        let (kind, a, b) = match what {
            // (A stop alone is no news.)
            What::Closed(s) if s.boulder().is_none() => continue,
            What::Closed(s) => (1, s.z, s.z + 7.0),
            What::Passed(w) if matches!(w.thing, Thing::Rocks { .. }) => (0, w.z0, w.z1),
            What::Passed(w) => (2, w.z0, w.z1),
        };
        out.n[kind] += 1;
        let here = format!("mine {seed} {id:?} {:?} line {line} at {a:.0}", dug.kind);
        if std::env::var("MINECART_IN_WAY").is_ok() {
            // (For a picture from the seat, 20 m before it: `--place i,j,k --seed <mine> --views`.)
            println!(
                "{here}: {what:?}\n    --views {line}:{:.0}:0:2:20:0",
                a - 20.0
            );
        }
        if kind != 2 {
            // Rock under both rails and between them, all along.
            let ground = |s: f64, x: f64| {
                let f = way.at(s.min(way.len()));
                (3..=30)
                    .map(|k| 0.1 * k as f64)
                    .find(|y| rock.solid(f.pos + f.right * x - f.up * *y))
                    .unwrap_or(9.0)
            };
            let spots = (0..=((b - a) / 0.5) as usize).map(|k| a + 0.5 * k as f64);
            let deepest = spots
                .flat_map(|s| [-0.7, 0.0, 0.7].map(|x| ground(s, x)))
                .fold(0.0, f64::max);
            let held = (rock.held[*line].iter()).find(|h| a < h.s1 && b > h.s0);
            let bridge = held.filter(|h| !matches!(h.by, By::Ground));
            if deepest > DEEP {
                let by = bridge.map(|h| h.by);
                let what = ["rocks", "a boulder"][kind];
                (out.wrong).push(format!("{here}: {what} over {deepest:.1} m, {by:?}"));
            }
        }
        // From as far as the rules ask, past whatever rock there is.
        let track = Track::of(&rails, *line);
        let far = match kind {
            1 => minecart_gen::yard::lanes::STOPS_AT,
            _ => track.seen_from(a, kind == 0),
        };
        let it = way.at(a).pos + DVec3::Y * 0.3;
        for from in rails.before(*line, a, far) {
            let eye = from + DVec3::Y * 2.0;
            out.looks += 1;
            if let Some(hit) = rock.hit(eye, (it - eye).normalize(), eye.distance(it) - 0.5) {
                (out.wrong).push(format!(
                    "{here}: not seen from {far:.0} m, rock {:.0} m before it",
                    hit.distance(it)
                ));
            }
        }
    }
    out
}

#[test]
fn it_lies_on_ground_and_is_seen_in_time() {
    let asked = std::env::var("MINECART_IN_WAY").ok();
    let (a, b) = asked.as_deref().map_or((1, 24), |n| {
        let (a, b) = n.split_once('-').expect("from-to");
        (a.parse().unwrap(), b.parse().unwrap())
    });
    let ids: Vec<(u64, Id)> = (a..=b)
        .map(|k: u64| (k, ((k % 2) as i64, (k / 2 % 2) as i64, (k % 11) as i64 + 1)))
        .collect();
    // (Boulders are rare: places that have one, behind a stop and bare.)
    let boulders = [
        (1, (1, 0, 3)),
        (1, (1, 1, 7)),
        (2, (1, 0, 11)),
        (7, (1, 0, 3)),
        (7, (1, 1, 7)),
        (9, (0, 0, 9)),
    ];
    let more = boulders.into_iter().filter(|_| asked.is_none());
    let ids: Vec<(u64, Id)> = more.chain(ids).collect();
    let all = par_rows(ids.len(), |i| look(ids[i].0, ids[i].1));
    let n = [0, 1, 2].map(|k| all.iter().map(|f| f.n[k]).sum::<usize>());
    let looks: usize = all.iter().map(|f| f.looks).sum();
    println!("rocks, boulders, missing rails: {n:?}; {looks} looks");
    let wrong: Vec<&String> = all.iter().flat_map(|f| &f.wrong).collect();
    wrong.iter().for_each(|w| println!("{w}"));
    assert!(wrong.is_empty(), "{} things wrong", wrong.len());
    assert!(n.iter().all(|n| *n > 0) && looks > 20);
}

/// What was laid for a cart before the rock of a place was dug is afterwards what it would be if
/// it had been laid only then. (In this place something is hidden and rocks lay on a bridge.)
#[test]
fn a_track_laid_before_the_rock_is_dug_is_told() {
    let (seed, id) = (12, (0, 0, 2));
    let places = Places::new(seed);
    let dug = places.dig(id, &Settings::default());
    let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
    let mut net = Net::of([&dug]).expect("a net");
    let mut changed = 0;
    for line in 0..dug.lines.len() {
        let own: Vec<What> = (dug.in_way.iter())
            .filter(|x| x.0 == line)
            .map(|x| x.1)
            .collect();
        let Some(first) = own.first() else { continue };
        let from = (first.at() - 100.0).max(0.0);
        let lay = |net: &Net| {
            let mut track = Laid::new();
            let mut ways = Ways::new(net, (id, line), from, from, 15.0, 0.0).expect("the line");
            ways.maintain(net, &mut track, from);
            (track, ways)
        };
        let all = |t: &Laid| -> Vec<Vec<Hazard>> {
            t.live_segments().map(|s| s.hazards.clone()).collect()
        };
        let mut before = Net::of([&dug]).expect("a net");
        let (mut track, ways) = lay(&before);
        let was = all(&track);
        before.dug(id, &rock);
        ways.again(&before, &mut track, id);
        net.dug(id, &rock);
        assert_eq!(all(&track), all(&lay(&net).0), "line {line}");
        changed += usize::from(was != all(&track));
    }
    assert!(changed >= 2, "{changed} lines changed");
}
