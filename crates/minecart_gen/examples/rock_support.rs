//! What the track of a place rests on, and how much of the rock under it stands there for the
//! track alone (round `rock-support`).
//!
//! ```text
//! cargo run --release -p minecart_gen --example rock_support -- --seed 3 --at 0,1,1/0,3,3
//! ```
//!
//! The place is dug twice: as in the game, and as if no track needed rock (`Digging::bare`):
//! what is rock then is the place's own floor and walls.

use std::collections::BTreeMap;

use glam::DVec3;
use minecart_gen::choose::By;
use minecart_gen::density::level_basis;
use minecart_gen::mine::rock::{Digging, Look, Rock, EVERY};
use minecart_gen::mine::{Id, Places};
use minecart_gen::supports::Rock as _;

mod kept;

fn text(name: &str) -> Option<String> {
    let mut a = std::env::args().skip_while(|a| a != &format!("--{name}"));
    a.nth(1)
}

fn f_pos(w: &minecart_gen::mine::rock::Way, s: f64) -> DVec3 {
    w.at(s).pos
}

fn main() {
    let seed: u64 = text("seed").map_or(3, |v| v.parse().unwrap());
    let place = |t: &str| -> Id {
        let v: Vec<i64> = t.split(',').map(|v| v.parse().unwrap()).collect();
        (v[0], v[1], v[2])
    };
    let ids: Vec<Id> = text("at").unwrap().split('/').map(place).collect();
    let digging = Digging::but(&text("dig").unwrap_or_default()).expect("--dig");
    let mut kinds: BTreeMap<String, (f64, BTreeMap<String, f64>)> = BTreeMap::new();
    for id in ids {
        let places = Places::new(seed);
        let dug = kept::dig(&places, id);
        let look = Look::of(seed, id);
        let rock = Rock::new(&places, &dug, &digging, look);
        let own = Rock::new(
            &places,
            &dug,
            &Digging {
                bare: true,
                rounds: 1,
                ..digging
            },
            look,
        );
        let mut here: BTreeMap<String, f64> = BTreeMap::new();
        let mut hall = 0.0;
        let mut all = 0.0;
        for (n, w) in rock.ways.iter().enumerate() {
            for k in 0..(w.len() / EVERY) as usize {
                let s = (k as f64 + 0.5) * EVERY;
                let f = w.at(s);
                let (r, _) = level_basis(f.tangent);
                all += EVERY;
                // In a hall: the place's own hollow is round the rider's head.
                let head = f.pos + DVec3::Y * 2.0;
                let open = |p: DVec3| own.hollow(p) <= 0.0;
                let about = [r * 5.0, r * -5.0, DVec3::Y * 5.0, DVec3::ZERO];
                if about.iter().filter(|&&v| open(head + v)).count() < 3 || w.is_bare(s) {
                    continue;
                }
                hall += EVERY;
                let mut add = |what: String| *here.entry(what).or_insert(0.0) += EVERY;
                let held = rock.held[n].iter().find(|h| s >= h.s0 && s < h.s1);
                let by = held.map_or(By::Nothing, |h| h.by);
                // How far down the place's own floor lies.
                let floor = (1..=80).find(|&k| !open(f.pos - DVec3::Y * k as f64));
                let floor = floor.unwrap_or(80);
                let wall = (1..=30).find(|&k| {
                    [1.0, -1.0]
                        .iter()
                        .any(|x| !open(f.pos + r * (x * k as f64) - DVec3::Y))
                });
                let wall = wall.unwrap_or(30);
                let lies = match by {
                    By::Ground => true,
                    By::Support(k) => format!("{k:?}").starts_with("Ledge"),
                    _ => false,
                };
                let deep = match floor {
                    0..=5 => "own floor within 5 m",
                    6..=16 => "own floor 6 to 16 m down",
                    17..=30 => "own floor 17 to 30 m down",
                    _ => "own floor deeper",
                };
                let near = if wall <= 7 {
                    "wall within 7 m"
                } else {
                    "no wall near"
                };
                if lies {
                    add(format!("1 rock: {deep}, {near}"));
                    if floor > 5 {
                        let i = ((s / EVERY).round() as usize).min(rock.lumps.stays[n].len() - 1);
                        add(format!("3 why left: {:?}", rock.lumps.stays[n][i]));
                    }
                } else {
                    let what = match by {
                        By::Support(k) | By::Span(k) => format!("{k:?}"),
                        _ => "nothing".into(),
                    };
                    add(format!("2 timber: {what}"));
                    if by == By::Nothing {
                        let i = ((s / EVERY).round() as usize).min(rock.lumps.held[n].len() - 1);
                        let said = rock.lumps.held[n][i];
                        let deep = |f: &dyn Fn(DVec3) -> bool| {
                            (2..=80)
                                .find(|&k| f(f_pos(w, s) - DVec3::Y * k as f64))
                                .unwrap_or(80)
                        };
                        let near = |d: i32| match d {
                            0..=17 => "to 17 m",
                            18..=30 => "18 to 30 m",
                            31..=45 => "31 to 45 m",
                            46..=60 => "46 to 60 m",
                            _ => "over 60 m",
                        };
                        let real = near(deep(&|p| rock.solid(p)));
                        add(format!(
                            "4 held by nothing: digging said {said:?}, rock really {real} down"
                        ));
                    }
                    if format!("{by:?}").contains("Trestle") {
                        let d = (2..=80)
                            .find(|&k| rock.solid(f.pos - DVec3::Y * k as f64))
                            .unwrap_or(80);
                        add(format!(
                            "5 trestle, floor {:02} to {:02} m down",
                            d / 8 * 8,
                            d / 8 * 8 + 7
                        ));
                    }
                }
            }
        }
        println!(
            "{:?} {id:?}: {all:.0} m of track, {hall:.0} in the hall; face {:.0} m2, own {:.0}",
            dug.kind, rock.lumps.face, own.lumps.face
        );
        let k = kinds.entry(format!("{:?}", dug.kind)).or_default();
        k.0 += hall;
        for (w, m) in &here {
            if text("each").is_some() {
                println!("    {w}: {m:.0} m, {:.0}%", 100.0 * m / hall);
            }
            *k.1.entry(w.clone()).or_insert(0.0) += m;
        }
    }
    for (kind, (hall, by)) in kinds {
        println!("== {kind}: {hall:.0} m in halls");
        for (w, m) in by {
            println!("    {w}: {m:.0} m, {:.0}%", 100.0 * m / hall);
        }
    }
}
