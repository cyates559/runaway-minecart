//! The rides over several places of the mine as they lie beside each other (round `mine-3`,
//! `minecart_gen::mine::joined::MINES`), each in a process of its own: the yard's lap is built
//! once in a process.

mod seen;

use glam::DVec3;
use minecart_gen::camera::par_rows;
use minecart_gen::choose::{self, By};
use minecart_gen::density::level_basis;
use minecart_gen::mine::joined::{Joined, Lines, Mine, MINES};
use minecart_gen::mine::rock::{self, Digging};
use minecart_gen::mine::{Ride, Settings, Stands};
use minecart_gen::rng::{mix64, Rng};
use minecart_gen::supports::{clearance, Built, Rock as _};
use minecart_gen::track::{PlanParams, Planner, Track};
use minecart_gen::yard;

/// Names the ride in the process that rides it.
const MINE: &str = "MINECART_MINE_RIDE";

/// A door between two of the places: the rails go on to the centimetre, and floor, walls and
/// roof run through it without a step or a gap.
fn door(rock: &Joined, line: usize, next: usize) -> Vec<String> {
    let mut faults = Vec::new();
    let (w, v) = (&rock.ways[line], &rock.ways[next]);
    let (e, f) = (w.at(w.len()), v.at(0.0));
    let off = e.pos.distance(f.pos) + e.up.distance(f.up) + e.tangent.distance(f.tangent);
    if off > 0.01 {
        faults.push(format!("rails {off:.3} apart from line {line} to {next}"));
    }
    let ((p, a), (q, b)) = (rock.at[line], rock.at[next]);
    let floors = (rock.parts[p].floor(a, w.len()), rock.parts[q].floor(b, 0.0));
    if floors.0.is_none() || floors.0 != floors.1 {
        faults.push(format!("the floor from line {line} to {next}: {floors:?}"));
    }
    // How far it is from over the rails to each side and up, every 0.4 m for 6 m each way.
    let room = |k: i32| {
        let s = 0.4 * k as f64;
        let g = if s < 0.0 { w.at(w.len() + s) } else { v.at(s) };
        let (right, up) = level_basis(g.tangent);
        let far = |d: DVec3| rock.hit(g.pos + up * 2.0, d, 9.0);
        [right, -right, up, -up].map(|d| far(d).map_or(9.0, |h| h.distance(g.pos + up * 2.0)))
    };
    for k in -15..15 {
        let (a, b) = (room(k), room(k + 1));
        for (side, (a, b)) in a.into_iter().zip(b).enumerate() {
            if a > 6.0 || b > 6.0 || a < 1.0 || (a - b).abs() > 1.3 {
                let s = 0.4 * k as f64;
                faults.push(format!(
                    "{s:.1} m from the door, side {side}: {a:.2}, then {b:.2}"
                ));
            }
        }
    }
    faults
}

/// Looks through a door from both sides of it end where the rock says, not at the door: what the
/// game shows and hides goes by them (`rock::Sights`).
fn looks(rock: &Joined, line: usize, next: usize) -> Vec<String> {
    let (w, v) = (&rock.ways[line], &rock.ways[next]);
    let grids: Vec<_> = rock.parts.iter().map(|r| rock::Grid::of(r)).collect();
    let mut r = Rng::from_key(line as u64);
    let (mut through, mut wrong) = (0, 0);
    for k in 0..2_000 {
        let off = 4.0 + 10.0 * r.unit();
        let (f, on) = match k % 2 {
            0 => (w.at(w.len() - off), 1.0),
            _ => (v.at(off), -1.0),
        };
        let mut x = || r.range(-0.12, 0.12);
        let dir = (f.tangent * on + DVec3::new(x(), x(), x())).normalize();
        let eye = f.pos + DVec3::Y * 2.0;
        let far = |p: Option<DVec3>| p.map_or(60.0, |p| p.distance(eye));
        let looked = rock::look(&grids, eye, dir, 60.0, &mut |_| {});
        let looked = far(looked.map(|[a, b]| 0.5 * (a + b)));
        let hit = far(rock.hit(eye, dir, 60.0));
        // (Either place's own rock is open to 2.5 m past the door. Along a wall the drawn
        // corners and the rock itself part by some metres.)
        through += usize::from(hit > off + 6.0);
        wrong += usize::from(hit > off + 6.0 && looked < off + 3.0);
    }
    println!("{through} looks go through the door, {wrong} are stopped at it");
    if through < 500 || wrong * 50 > through {
        return vec![format!("{wrong} of {through} looks end at the door")];
    }
    Vec::new()
}

/// So many metres of a mine's lines are known to be held by nothing, where another track runs
/// close below (2026-12-27: about one in 500 of the whole mine; the user rode it).
const UNHELD: [(&str, f64); 2] = [("one", 16.5), ("two", 56.5)];

/// What the supports of a line find on all the rock together that they did not find alone, and
/// timber of it that stands in a cart's way in any of the places. And how many metres of it
/// nothing holds, on its own place's rock.
fn stands(lines: &Lines, rock: &Joined, ride: &Ride, line: usize) -> (Vec<String>, f64) {
    let (mut faults, mut unheld) = (Vec::new(), 0.0);
    let ((k, own), w) = (rock.at[line], &rock.ways[line]);
    let part = &rock.parts[k];
    let clear = |b: &Built, a: f64, z: f64| b.beams.iter().all(|m| part.free(m, own, (a, z)));
    let how = choose::Chain::default();
    // (By the same seed as `Rock::hold`: only the other places' rock can make a difference.)
    let seed = mix64(part.seed ^ own as u64);
    let held = choose::along(rock, &|s| w.at(s), 0.0, w.len(), seed, &clear, how);
    let alone = &part.held[own];
    for (held, whose) in [(&held, "all"), (alone, "its own")] {
        for h in held.iter().filter(|h| h.by == By::Nothing) {
            let (a, b) = (h.s0, h.s1);
            // (Where the carts fly there are no rails.)
            if w.is_bare(0.5 * (a + b)) {
                continue;
            }
            // Leaning by more than 45 degrees a track may lie on its floor of rock and still be
            // a hand too high at the low end of its ties for what counts as ground.
            let lies = |s: f64| {
                let down = rock.hit(w.at(s).pos, -DVec3::Y, 1.8);
                part.floor(own, s).is_some() && down.is_some()
            };
            let steps = ((b - a) / 0.25) as usize;
            if b - a < 2.5 && (0..=steps).all(|i| lies(a + 0.25 * i as f64)) {
                println!("line {line} leans on its floor from {a:.1} to {b:.1}");
                continue;
            }
            let said = format!("line {line}: nothing of {whose} rock holds {a:.1} to {b:.1}");
            let known = |h: &choose::Held| h.by == By::Nothing && h.s0 < a + 1.0 && h.s1 > b - 1.0;
            if whose != "all" {
                println!("{said}");
                unheld += b - a;
            } else if !alone.iter().any(known) {
                faults.push(said);
            }
        }
    }
    let l = &lines.all.lines[line];
    // (Right at a door the line goes on in the next place: that one's rails are its own.)
    let at_door = |s: f64| {
        (lines.through(line, l.from) && s < 14.0)
            || (lines.through(line, l.to) && s > w.len() - 14.0)
    };
    for (s, b) in rock.dress(line, ride.shown[line]).beams {
        let near = (-12..=12).map(|k| s + 0.5 * k as f64);
        let mut near = near.filter(|t| *t >= 0.0 && *t <= w.len());
        let mine = near.any(|t| clearance(&b, &w.at(t), 0.25) < -0.02);
        let mut others = rock.parts.iter().enumerate().filter(|(i, _)| *i != k);
        if mine || (!at_door(s) && others.any(|(_, r)| !r.well_clear(&b))) {
            faults.push(format!("line {line}: timber in the way at {s:.0}"));
        }
    }
    (faults, unheld)
}

/// Rides the lap: the places must lie under the rails at every metre, and be open for the cart
/// and the camera behind it.
fn ridden(ride: &Ride, rock: &Joined, to: f64) -> Vec<String> {
    let lap = yard::lap();
    let mut planner = Planner::new(1, PlanParams::lap());
    let mut track = Track::new();
    planner.plan_to(&mut track, to + 60.0);
    let mut stands: Stands = [None, None];
    let mut faults = Vec::new();
    for s in 2..to as usize {
        let s = s as f64;
        stands = ride.stands(lap, &track, s, &stands);
        let f = track.eval(s).expect("track there");
        let lies = stands.iter().flatten().any(|stand| {
            let p = stand.back(f.pos);
            let up = stand.turn.inverse() * f.up;
            !ride.hides(p)
                && rock.ways.iter().zip(&ride.shown).any(|(w, &(a, b))| {
                    (w.samples.iter().filter(|x| x.frame.pos.distance(p) < 0.2)).any(|x| {
                        let g = w.at(x.s + (p - x.frame.pos).dot(x.frame.tangent));
                        let off = g.pos.distance(p) + g.up.distance(up);
                        off < 0.02 && x.s > a - 1.0 && x.s < b + 1.0
                    })
                })
        });
        if !lies {
            faults.push(format!("no rails of the mine under the track at {s:.0}"));
        }
        for (up, side) in [(0.5, 0.0), (1.5, 0.0), (2.2, 0.0), (1.2, 0.8), (1.2, -0.8)] {
            let p = f.pos + f.up * up + f.right * side;
            if ride.depth_in(|p| rock.deep(p), &stands, p) >= 0.0 {
                faults.push(format!(
                    "rock at {s:.0} m, {up} over the rails, {side} aside"
                ));
            }
        }
    }
    faults
}

fn look(mine: &Mine) {
    let t = std::time::Instant::now();
    let took = |what: &str| println!("{what} after {:.0} s", t.elapsed().as_secs_f64());
    let lines = Lines::lay(mine.seed, mine.ids, &Settings::default()).expect("places");
    let (lines, ride) = lines.ride(mine.over).expect("a ride");
    let rock = Joined::dig(mine.seed, &lines, &Digging::default());
    took("dug");
    let over = &ride.legs[0].over;
    let doors: Vec<(usize, usize)> = (over.iter().zip(&over[1..]))
        .map(|(a, b)| (a.0, b.0))
        .filter(|&(a, b)| lines.place(a) != lines.place(b))
        .collect();
    assert_eq!(doors.len(), mine.ids.len() - 1, "every place is ridden");
    let len: f64 = ride.legs.iter().map(|l| l.len).sum();
    println!("{len:.0} m over {} places", mine.ids.len());
    let mut faults: Vec<String> = Vec::new();
    for (a, b) in doors {
        faults.extend(door(&rock, a, b));
        faults.extend(looks(&rock, a, b));
    }
    took("doors");
    let all = par_rows(rock.ways.len(), |n| stands(&lines, &rock, &ride, n));
    let unheld: f64 = all.iter().map(|l| l.1).sum();
    let known = UNHELD.iter().find(|u| u.0 == mine.name).expect("a mine").1;
    if unheld > known {
        faults.push(format!("nothing holds {unheld:.1} m, not {known:.1}"));
    }
    faults.extend(all.into_iter().flat_map(|l| l.0));
    took("supports");
    let ride = ride.lay();
    let drawn = rock.drawn(|m| ride.trim(m));
    let dress = ride.dress_with(|n, shown| rock.dress(n, shown));
    seen::hidden(ride, &rock.parts, &rock.ways, &drawn, &dress);
    took("looked at");
    faults.extend(ridden(
        ride,
        &rock,
        yard::LAP_START + 1.15 * yard::lap().len,
    ));
    took("ridden");
    println!("{} faults\n{}", faults.len(), faults.join("\n"));
    assert!(len >= 1000.0 && faults.is_empty());
}

fn in_a_process_of_its_own(name: &str, test: &str) {
    if std::env::var(MINE).is_ok_and(|v| v == name) {
        look(MINES.iter().find(|m| m.name == name).expect("a ride"));
        println!("{name} ridden.");
        return;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env(MINE, name)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    println!("{said}\n{}", String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && said.contains(&format!("{name} ridden.")));
}

/// A ride of a kilometre or more goes out of one place through a door into the next, all of
/// both as they lie in the mine: nothing in its way, no step at the door, every line held.
#[test]
fn mine_one_is_ridden_from_place_to_place() {
    in_a_process_of_its_own("one", "mine_one_is_ridden_from_place_to_place");
}

#[test]
fn mine_two_is_ridden_from_place_to_place() {
    in_a_process_of_its_own("two", "mine_two_is_ridden_from_place_to_place");
}

/// A mine added to the list needs a test above.
#[test]
fn every_mine_with_a_name_is_ridden() {
    let names: Vec<&str> = MINES.iter().map(|m| m.name).collect();
    assert_eq!(names, ["one", "two"]);
}
