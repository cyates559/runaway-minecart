//! The lap of supports that hand over (round `yard-2`), in a process of its own: the yard's lap
//! is built once in a process.

use glam::DVec3;
use minecart_gen::chain::{through, Chain, What};
use minecart_gen::density::{DensityField, DensityParams};
use minecart_gen::supports::{clearance, Run};
use minecart_gen::timber::{stringers, Beam};
use minecart_gen::track::{Frame, PlanParams, Planner, Track};
use minecart_gen::yard::{self, Hold};

/// How far `p` is from the box of `b` (0 inside it).
fn off(b: &Beam, p: DVec3) -> f64 {
    let d = (b.b - b.a).normalize_or_zero();
    let u = (b.up - d * b.up.dot(d)).normalize_or_zero();
    let v = d.cross(u);
    let r = p - (b.a + b.b) * 0.5;
    DVec3::new(
        (r.dot(d).abs() - b.len() * 0.5).max(0.0),
        (r.dot(u).abs() - b.h * 0.5).max(0.0),
        (r.dot(v).abs() - b.w * 0.5).max(0.0),
    )
    .length()
}

/// Every station of the lap in the rock of three seeds: every foot stands in rock, no timber is
/// in the cart's way, none lies through another, none ends in the air.
#[test]
fn the_supports_hand_over_without_a_fault() {
    assert!(yard::use_lap("transitions"));
    let mut faults = Vec::new();
    // (A thread each.)
    std::thread::scope(|scope| {
        let runs: Vec<_> = (1..=3)
            .map(|seed| scope.spawn(move || ride(seed)))
            .collect();
        for run in runs {
            faults.extend(run.join().unwrap());
        }
    });
    assert!(faults.is_empty(), "{faults:?}");
}

fn ride(seed: u64) -> Vec<(u64, usize, &'static str)> {
    let lap = yard::lap();
    let params = PlanParams::lap();
    let mut faults = Vec::new();
    {
        let mut track = Track::new();
        Planner::new(seed, params).plan_to(&mut track, yard::LAP_START + lap.len + 50.0);
        let rock =
            DensityField::new_with_space(&track, seed, DensityParams::default(), params.space);
        for st in &lap.stations {
            let base = yard::LAP_START + st.s0;
            let eval = |s: f64| -> Frame { track.eval(s).unwrap() };
            // (Where each timber belongs, for the report.)
            let mut built: Vec<(String, Beam)> = Vec::new();
            let mut sound = true;
            let mut feet = Vec::new();
            match st.hold {
                Hold::Set => continue,
                Hold::Chain(parts, look) => {
                    let chain = Chain {
                        parts: parts.iter().map(|p| p.moved(base)).collect(),
                        eval: &eval,
                        rock: &rock,
                        key: 7,
                        look,
                        sets: [None, None],
                        // (The sheet's own middle track; a lane to either side.)
                        tracks: if st.name.starts_with("three tracks") {
                            (-2.7, 2.7)
                        } else {
                            (0.0, 0.0)
                        },
                    };
                    for slot in chain.slots() {
                        let b = chain.build(slot.what);
                        if !b.sound {
                            sound = false;
                            println!("seed {seed} {}: {:?} not sound", st.name, slot.what);
                        }
                        let name = match slot.what {
                            What::Change(j) => format!("change {j} at {:.0}", slot.s - base),
                            w => format!("{w:?} at {:.0}", slot.s - base),
                        };
                        built.extend(b.beams.into_iter().map(|b| (name.clone(), b)));
                        feet.extend(b.feet);
                    }
                }
                _ => {
                    let b = Run {
                        kind: st.kind().unwrap(),
                        s0: base,
                        s1: yard::LAP_START + st.s1,
                        eval: &eval,
                        rock: &rock,
                        key: 7,
                    }
                    .all();
                    sound &= b.sound;
                    built.extend(b.beams.into_iter().map(|b| ("alone".to_string(), b)));
                    feet.extend(b.feet);
                }
            }
            let len = st.s1 - st.s0;
            let n = (len / 2.0).ceil() as usize + 2;
            let rails: Vec<Beam> = (0..n)
                .flat_map(|i| {
                    let at = |i: usize| eval(base - 2.0 + 2.0 * i as f64);
                    stringers(&at(i), &at(i + 1), (7, i as u64))
                })
                .collect();
            let afloat = feet.iter().filter(|p| !rock.solid_at(**p)).count();
            let (mut tight, mut tightest) = (f64::INFINITY, 0);
            for i in 0..=(len as usize) {
                let f = eval(base + i as f64);
                for (_, b) in &built {
                    let c = clearance(b, &f, 0.5);
                    if c < tight {
                        (tight, tightest) = (c, b.key.2);
                    }
                }
            }
            let (mut clip, mut air) = (Vec::new(), Vec::new());
            for (i, (at, a)) in built.iter().enumerate() {
                for (bt, b) in &built[i + 1..] {
                    if a.a.distance(b.a) > a.len() + b.len() + 1.0 {
                        continue;
                    }
                    let d = through(a, b);
                    if d > 0.36 {
                        clip.push(format!("{d:.2} m: {at} {} in {bt} {}", a.key.2, b.key.2));
                    }
                }
                let dir = (a.b - a.a).normalize_or_zero();
                let u = (a.up - dir * a.up.dot(dir)).normalize_or_zero();
                let v = dir.cross(u);
                for p in [a.a, a.b] {
                    // The middle of its end or an edge of it, on something.
                    let held = [(0.0, 0.0), (0.5, 0.0), (-0.5, 0.0), (0.0, 0.5), (0.0, -0.5)]
                        .into_iter()
                        .map(|(x, y)| p + v * (x * a.w) + u * (y * a.h))
                        .any(|p| {
                            rock.solid_at(p)
                                || rock.solid_at(p - DVec3::Y * 0.2)
                                || rails.iter().any(|b| off(b, p) < 0.1)
                                || (built.iter().enumerate())
                                    .any(|(k, (_, b))| k != i && off(b, p) < 0.1)
                        });
                    // (A cap reaches past its posts, a girt past its legs.)
                    let past = rock.solid_at(
                        p + ((a.a + a.b) * 0.5 - p).normalize_or_zero() * 0.45 - DVec3::Y * 0.2,
                    ) || built.iter().enumerate().any(|(k, (_, b))| {
                        // (A bridge's long beam reaches further past its seat.)
                        let by = if (50..80).contains(&a.key.2) {
                            0.62
                        } else {
                            0.45
                        };
                        let back = p + ((a.a + a.b) * 0.5 - p).normalize_or_zero() * by;
                        k != i && off(b, back) < 0.2
                    });
                    // (A kerb's stake stands in the shelf.)
                    let stake = a.key.2 == 41 && rock.solid_at(a.b);
                    if !held && !past && !stake {
                        let f = eval(base);
                        let r = p - f.pos;
                        air.push(format!(
                            "{at} {} at {:.2} right, {:.2} up of the rails there",
                            a.key.2,
                            r.dot(f.right),
                            r.dot(f.up)
                        ));
                    }
                }
            }
            println!(
                "seed {seed} {:2} {:58} {:4} timbers, sound {sound}, {afloat} feet afloat, clearance {tight:.2} ({tightest}), {} through, {} in the air",
                st.no, st.name, built.len(), clip.len(), air.len()
            );
            for t in clip.iter().take(6) {
                println!("      through {t}");
            }
            for t in air.iter().take(6) {
                println!("      in the air: {t}");
            }
            if !sound || afloat > 0 || tight < 0.03 || !clip.is_empty() || !air.is_empty() {
                faults.push((seed, st.no, st.name));
            }
        }
    }
    faults
}

/// A cart that comes at the lap's speed and does nothing stays on its rails: it is never lighter
/// than a fifth of its weight nor heavier than three and a half times it; and no rock is in its
/// way.
#[test]
fn the_lap_can_be_ridden() {
    use minecart_gen::track::{Band, SpeedModel};
    assert!(yard::use_lap("transitions"));
    let lap = yard::lap();
    let params = PlanParams::lap();
    let mut track = Track::new();
    let end = yard::LAP_START + lap.len;
    Planner::new(1, params).plan_to(&mut track, end + 50.0);
    let rock = DensityField::new_with_space(&track, 1, DensityParams::default(), params.space);
    let model = SpeedModel::default();
    let v = yard::YARD_SPEED;
    let mut band = Band { lo: v, hi: v };
    let (mut light, mut heavy) = ((f64::INFINITY, 0.0), (0.0f64, 0.0));
    let mut fastest = 0.0f64;
    let mut blocked = Vec::new();
    let mut s = 1.0;
    while s < end {
        let seg = track.segment_at(s).unwrap();
        let bands = model.integrate(&seg.samples, band, 1.0);
        for (i, w) in seg.samples.windows(3).enumerate() {
            let v = bands[i + 1].hi;
            let bend = (w[2].frame.tangent - w[0].frame.tangent) / (w[2].s - w[0].s);
            let load = v * v * bend.dot(w[1].frame.up) / 9.81 + w[1].frame.up.y;
            if load < light.0 {
                light = (load, w[1].s);
            }
            if load > heavy.0 {
                heavy = (load, w[1].s);
            }
            fastest = fastest.max(v);
            let f = &w[1].frame;
            for (up, side) in [(0.5, 0.0), (1.5, 0.0), (2.2, 0.0), (1.2, 0.8), (1.2, -0.8)] {
                if rock.density(f.pos + f.up * up + f.right * side) >= 0.0 {
                    blocked.push((w[1].s, up, side));
                }
            }
        }
        band = *bands.last().unwrap();
        s = seg.s_end() + 0.01;
    }
    println!("lightest {light:.2?}, heaviest {heavy:.2?}, fastest {fastest:.1}, lap {end:.0} m");
    for st in &lap.stations {
        println!("{:2} at {:.0} {}", st.no, yard::LAP_START + st.s0, st.name);
    }
    assert!(blocked.is_empty(), "rock in the cart's way: {blocked:?}");
    assert!(light.0 > 0.2 && heavy.0 < 3.5);
}
