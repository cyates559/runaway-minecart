//! What the game really draws and really crashes into on the obstacles' lap (round `obstacles`):
//! the meshes of [`super::track::chunk_meshes`] and the colliders of
//! [`super::derail::spawn_environment`], held against where the planner put each thing. The
//! review of 2026-12-25 planted faults the round's other checks did not notice: a boulder drawn
//! further on or in the air, rails straight through it, timber under a missing rail drawn whole,
//! fallen rock left out of the crash, a torn rail over the next lane.

use avian3d::prelude::Collider;
use bevy::prelude::*;
use glam::DVec3;
use minecart_gen::camera::par_rows;
use minecart_gen::track::{HazardKind, Mangled, Segment, Show, CART_LENGTH};
use minecart_gen::yard::lanes::APART;

use super::ballast::{bites, ground_at};
use super::drawn::{Part, World as Lap};
use super::track::GAUGE_HALF;
use super::world::WorldOffset;

/// Set in the process that has the lap (a process has one lap).
const IN_IT: &str = "MINECART_OBSTACLES_LAP";

#[test]
fn the_game_draws_the_obstacles_where_they_are_met() {
    if std::env::var(IN_IT).is_ok() {
        let w = Lap::of("obstacles", 0.0);
        boulders_lie_on_mangled_rails(&w);
        timber_under_a_missing_rail_is_damaged(&w);
        a_wreck_meets_the_rock_that_is_drawn(&w);
        return;
    }
    let run = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "plugins::obstacles_tests::the_game_draws_the_obstacles_where_they_are_met",
            "--nocapture",
        ])
        .env(IN_IT, "1")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&run.stdout);
    println!("{said}");
    assert!(
        run.status.success() && said.contains("looked at in the crash"),
        "{said}{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

/// A point in the track's own coordinates: metres to the right, metres up from the rails, arc
/// length; looked for from `near` on.
fn on_track(seg: &Segment, near: f64, p: DVec3) -> DVec3 {
    let mut s = near;
    for _ in 0..6 {
        let f = seg.eval(s);
        s += (p - f.pos).dot(f.tangent);
    }
    let f = seg.eval(s);
    DVec3::new((p - f.pos).dot(f.right), (p - f.pos).dot(f.up), s)
}

type Tri = [DVec3; 3];

fn least(t: &Tri, of: fn(&DVec3) -> f64) -> f64 {
    t.iter().map(of).fold(f64::INFINITY, f64::min)
}

fn most(t: &Tri, of: fn(&DVec3) -> f64) -> f64 {
    t.iter().map(of).fold(f64::NEG_INFINITY, f64::max)
}

/// Everything drawn on the chunks of `seg` that touch `a..b`.
fn drawn(w: &Lap, seg: &Segment, a: f64, b: f64) -> Vec<Part> {
    let chunks: Vec<_> = w
        .chunks_between(a, b)
        .into_iter()
        .filter(|(g, _)| g.id == seg.id)
        .collect();
    par_rows(chunks.len(), |i| w.drawn(chunks[i].0, chunks[i].1))
        .into_iter()
        .flatten()
        .collect()
}

/// The triangles of the parts of this name between `a` and `b`, in the track's coordinates.
fn tris(parts: &[Part], name: &str, seg: &Segment, a: f64, b: f64) -> Vec<Tri> {
    let mid = (a + b) * 0.5;
    parts
        .iter()
        .filter(|p| p.name == name)
        .flat_map(|p| &p.paint)
        .map(|t| t.tri.map(|p| on_track(seg, mid, p)))
        .filter(|t| most(t, |p| p.z) > a && least(t, |p| p.z) < b)
        .collect()
}

/// Every boulder: its rock begins where the crash says it does, stands in the bed with its top
/// at its own height, and is in the cart's way; no rail runs through it in its line, some steel
/// lies out of its line, and none of that over the next lane's track.
fn boulders_lie_on_mangled_rails(w: &Lap) {
    let mut seen = Vec::new();
    for seg in w.track.segments().filter(|g| g.show == Show::Drawn) {
        for hz in &seg.hazards {
            let Some(boulder) = hz.boulder() else {
                continue;
            };
            let what = format!("{boulder:?} at {:.1}", hz.s0);
            // Where the cart's front is when it crashes, and the rock's near face after that.
            let from = hz.s0 + CART_LENGTH * 0.5;
            let near = from + boulder.rails.reach();
            let parts = drawn(w, seg, near - 8.0, near + 12.0);
            // (A buffer stop's braces end 3.3 m before the rock.)
            let rock = tris(&parts, "dressing", seg, near - 3.0, near + 12.0);
            assert!(rock.len() > 50, "{what}: no rock ({})", rock.len());
            let ext = |of: fn(&DVec3) -> f64| {
                let lo = rock
                    .iter()
                    .map(|t| least(t, of))
                    .fold(f64::INFINITY, f64::min);
                let hi = rock
                    .iter()
                    .map(|t| most(t, of))
                    .fold(f64::NEG_INFINITY, f64::max);
                (lo, hi)
            };
            let ((x0, x1), (y0, y1), (s0, s1)) = (ext(|p| p.x), ext(|p| p.y), ext(|p| p.z));
            assert!(
                (s0 - near).abs() < 0.2,
                "{what}: begins at {s0:.2}, not {near:.2}"
            );
            assert!(
                s1 - s0 < boulder.across() * 1.3,
                "{what}: {:.2} long",
                s1 - s0
            );
            assert!(
                (y1 - boulder.high()).abs() < 0.1,
                "{what}: its top is at {y1:.2}, not {:.2}",
                boulder.high()
            );
            assert!(y0 < -0.3, "{what}: its lowest point is at {y0:.2}");
            let half = boulder.across() * 0.5;
            assert!(
                (x0 + half).abs() < 0.15 && (x1 - half).abs() < 0.15,
                "{what}: {x0} {x1}"
            );

            let rails = tris(&parts, "rails", seg, near - 5.0, s1 + 3.0);
            let through = rails.iter().find(|t| {
                least(t, |p| p.z) < s1 - 0.3
                    && most(t, |p| p.z) > near + 0.3
                    && t.iter()
                        .all(|p| (p.x.abs() - GAUGE_HALF).abs() < 0.1 && p.y > -0.05)
            });
            assert!(
                through.is_none(),
                "{what}: a rail runs through it: {through:?}"
            );
            let bent = (rails.iter().flatten())
                .filter(|p| p.y > 0.05 || p.y < -0.2 || (p.x.abs() - GAUGE_HALF).abs() > 0.2)
                .count();
            assert!(bent > 8, "{what}: no steel out of its line");
            // The next lane's near rail, with its foot.
            let theirs = APART - GAUGE_HALF - 0.1;
            let far = rails
                .iter()
                .flatten()
                .map(|p| p.x.abs())
                .fold(0.0, f64::max);
            assert!(far < theirs, "{what}: its steel reaches {far:.2} m");
            seen.push((boulder.across_cm, boulder.rails));
        }
    }
    println!("{} boulders drawn where they are met", seen.len());
    for rails in Mangled::ALL {
        assert!(seen.iter().any(|b| b.1 == rails), "{rails:?}");
    }
}

/// Every missing rail over timber: the long beam under it is gone and the kept rail's is not,
/// wood is broken there, and no length of rail hangs beside the trestle.
fn timber_under_a_missing_rail_is_damaged(w: &Lap) {
    let opens = w.opens();
    let mut gaps = 0;
    for seg in w.track.segments().filter(|g| g.show != Show::Ridden) {
        for bite in bites(seg, &opens) {
            let hz = seg.hazards.iter().find(|h| h.s0 == bite.s0).unwrap();
            let HazardKind::OneSidedGap { side } = hz.kind else {
                panic!("a bite with no missing rail");
            };
            let (a, b) = (hz.s0, hz.s1);
            let what = format!("the missing rail at {a:.1}");
            let parts = drawn(w, seg, a - 6.0, b + 6.0);
            // How much of the gap has a beam lying along it under each rail.
            let under = |x: f64| {
                const N: usize = 30;
                let mut held = [false; N];
                for beam in parts
                    .iter()
                    .filter(|p| p.name != super::timber::drawn::BROKEN)
                    .flat_map(|p| &p.beams)
                {
                    let (p, q) = (on_track(seg, a, beam.a), on_track(seg, a, beam.b));
                    if (q.z - p.z).abs() < 0.9 * p.distance(q) {
                        continue;
                    }
                    for (k, held) in held.iter_mut().enumerate() {
                        let z = a + (b - a) * (k as f64 + 0.5) / N as f64;
                        let t = (z - p.z) / (q.z - p.z);
                        let at = p + (q - p) * t;
                        *held |= (0.0..=1.0).contains(&t)
                            && (at.x - x).abs() < 0.15
                            && at.y < -0.1
                            && at.y > -0.8;
                    }
                }
                held.iter().filter(|h| **h).count() as f64 / N as f64
            };
            let lost = side.x_sign() * GAUGE_HALF;
            let (gone, kept) = (under(lost), under(-lost));
            assert!(
                gone == 0.0,
                "{what}: {gone:.2} of the beam under it is there"
            );
            assert!(
                kept > 0.9,
                "{what}: the kept rail has {kept:.2} of its beam"
            );
            let broken = parts
                .iter()
                .filter(|p| p.name == super::timber::drawn::BROKEN)
                .flat_map(|p| &p.beams)
                .count();
            assert!(broken >= 2, "{what}: {broken} broken ends");
            // (The curled and broken ends themselves reach 2 m into the gap.)
            let hangs = tris(&parts, "rails", seg, a + 2.2, b - 2.2)
                .into_iter()
                .find(|t| most(t, |p| p.z) < b - 2.0 && t.iter().any(|p| p.x * lost > 0.0));
            assert!(hangs.is_none(), "{what}: steel hangs there: {hangs:?}");
            gaps += 1;
        }
    }
    println!("{gaps} missing rails over damaged timber");
    assert!(gaps >= 6);
}

/// The wreck runs into the rock one sees: at a boulder and at each kind of fallen rock there
/// is a collider of rock with every drawn face of it on its surface.
fn a_wreck_meets_the_rock_that_is_drawn(w: &Lap) {
    let opens = w.opens();
    let floor = w.density.floor;
    let ground =
        |seg: &Segment, s: f64, x: f64| ground_at(seg, s, x, Some(&w.field), &opens, floor);
    let offset = WorldOffset(DVec3::ZERO);
    let mut looks = Vec::new();
    for seg in w.track.segments().filter(|g| g.show == Show::Drawn) {
        for hz in &seg.hazards {
            // One of each thing is enough: a boulder, and a fall of each look.
            let look = match hz.boulder() {
                Some(_) => 100,
                None if hz.is_fallen_rocks() => hz.look,
                None => continue,
            };
            if looks.contains(&look) {
                continue;
            }
            looks.push(look);
            let what = format!("{} (look {}) at {:.1}", hz.name(), hz.look, hz.s0);
            let mut world = bevy::ecs::world::World::new();
            let mut queue = bevy::ecs::world::CommandQueue::default();
            let mut commands = Commands::new(&mut queue, &world);
            super::derail::spawn_environment(
                &mut commands,
                &w.track,
                hz.s0,
                &offset,
                None,
                &ground,
            );
            queue.apply(&mut world);
            let mut q = world.query::<(&Name, &Collider)>();
            let rocks: Vec<&Collider> = q
                .iter(&world)
                .filter(|(name, _)| name.as_str().contains("fallen rock"))
                .map(|(_, c)| c)
                .collect();
            let (a, b) = (hz.s0 - 1.0, hz.s0 + 9.0);
            let parts = drawn(w, seg, a, b);
            // What the drawn rock has over the rails in the cart's way.
            let near: Vec<Vec3> = parts
                .iter()
                .filter(|p| p.name == "dressing")
                .flat_map(|p| &p.paint)
                .map(|t| (t.tri[0] + t.tri[1] + t.tri[2]) / 3.0)
                .filter(|p| {
                    let at = on_track(seg, hz.s0, *p);
                    at.z > a && at.z < b && at.x.abs() < 0.8 && at.y > 0.02
                })
                .map(|p| p.as_vec3())
                .collect();
            // (A buffer stop before the boulder is timber and steel, with colliders of its own.)
            let met = near
                .iter()
                .filter(|p| {
                    rocks
                        .iter()
                        .any(|c| c.distance_to_point(Vec3::ZERO, Quat::IDENTITY, **p, false) < 0.02)
                })
                .count();
            let share = met as f64 / near.len().max(1) as f64;
            println!("{what}: {met} of {} drawn faces are met", near.len());
            assert!(near.len() > 10, "{what}: nothing drawn");
            let least = if look == 100 { 0.5 } else { 0.99 };
            assert!(share > least, "{what}: {share:.2} of it is met");
        }
    }
    assert!(looks.len() >= 4, "{looks:?}");
    println!("{} things looked at in the crash", looks.len());
}
