//! The cart's drawn wheels on the drawn rails: a flange runs beside the rail and never through
//! the steel (user, 2026-12-28: "I want the flanges of the wheel to actually sit inside"), on
//! straight track, in the tightest curves, over switches and level crossings, and tipped.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use glam::DVec3;
use minecart_gen::camera::par_rows;
use minecart_gen::track::{Piece, RepeatingSource, Segment, Track, TurtleState};

use super::cart::{drawn_on_rail, player_params, Axles, BodyPose};
use super::cart_model::{build_wheel, CartStyle};
use super::drawn::World as Lap;
use super::track::{build_rails, Siblings, GAUGE_HALF};
use super::world::WorldOffset;

type Tri = [Vec3; 3];

/// The box round a triangle.
fn extent(t: &Tri) -> (Vec3, Vec3) {
    (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]))
}

fn meet(a: (Vec3, Vec3), b: (Vec3, Vec3)) -> bool {
    a.0.cmple(b.1).all() && b.0.cmple(a.1).all()
}

fn triangles(mesh: &Mesh) -> Vec<Tri> {
    let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return Vec::new();
    };
    let at = |i: usize| Vec3::from_array(pos[i]);
    let corners: Vec<usize> = match mesh.indices() {
        Some(ix) => ix.iter().collect(),
        None => (0..pos.len()).collect(),
    };
    corners
        .as_chunks::<3>()
        .0
        .iter()
        .map(|t| t.map(at))
        .collect()
}

/// Where the edges of `a` go through the face `b`.
fn through(a: &Tri, b: &Tri) -> Vec<Vec3> {
    let (e1, e2) = (b[1] - b[0], b[2] - b[0]);
    (0..3)
        .filter_map(|i| {
            let (from, along) = (a[i], a[(i + 1) % 3] - a[i]);
            let h = along.cross(e2);
            let det = e1.dot(h);
            if det.abs() < 1e-12 {
                return None;
            }
            let to = from - b[0];
            let u = to.dot(h) / det;
            let q = to.cross(e1);
            let v = along.dot(q) / det;
            let t = e2.dot(q) / det;
            (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&t))
                .then(|| from + along * t)
        })
        .collect()
}

/// The tread rolls on the rail's top, which waves up and down by up to a centimetre; what is
/// further down than this is the flange.
const TREAD: f32 = 0.0125;

/// The spots where the wheels of a cart that stands at `s` go through these rails below the
/// rail's top, in the track's coordinates (right, up).
fn cuts(
    (st, wheels): &(CartStyle, [Vec<Tri>; 2]),
    seg: &Segment,
    s: f64,
    phi: f64,
    rails: &[Tri],
) -> Vec<Vec2> {
    let f = seg.eval(s);
    // (Close to the cart, so that single precision holds.)
    let o = f.pos;
    let pivot = GAUGE_HALF * phi.signum() * (phi != 0.0) as u8 as f64;
    let pose: BodyPose = drawn_on_rail(&f, phi, 0.0, pivot, 0.0, st.tips_on());
    let (at, rot) = ((pose.pos - o).as_vec3(), pose.rot.as_quat());
    let axles = Axles::on(st, s, &f, phi, |s| Some(seg.eval(s)));
    let (right, up) = (f.right.as_vec3(), f.up.as_vec3());
    let mut out = Vec::new();
    for w in st.wheel_offsets() {
        // The wheels in the air touch nothing.
        if phi != 0.0 && (w.x as f64) * phi < 0.0 {
            continue;
        }
        let hub = at + rot * axles.wheel(w, Quat::IDENTITY).translation;
        let reach = Vec3::splat(st.wheel_radius + 0.1);
        let round = (hub - reach, hub + reach);
        let rails: Vec<(&Tri, _)> = rails.iter().map(|t| (t, extent(t))).collect();
        let rails: Vec<_> = rails.iter().filter(|(_, e)| meet(*e, round)).collect();
        for turn in 0..2 {
            // (The wheels have 24 sides: a corner down, and a side down.)
            let spin = Quat::from_rotation_x(turn as f32 * std::f32::consts::PI / 24.0);
            for t in &wheels[(w.x > 0.0) as usize] {
                let t = t.map(|p| hub + rot * (axles.wheel(w, spin).rotation * p));
                if t.iter().all(|p| p.dot(up) > -TREAD) {
                    continue;
                }
                let box_of_t = extent(&t);
                for (r, e) in &rails {
                    if !meet(*e, box_of_t) {
                        continue;
                    }
                    for p in through(&t, r).into_iter().chain(through(r, &t)) {
                        let v = Vec2::new(p.dot(right), p.dot(up));
                        if v.y < -TREAD {
                            out.push(v);
                        }
                    }
                }
            }
        }
    }
    out
}

/// How many places along `s0..s1` have a wheel in the steel, and the worst of them in words.
fn walk(
    what: &str,
    st: &CartStyle,
    seg: &Segment,
    (s0, s1): (f64, f64),
    phi: f64,
    rails: &[[DVec3; 3]],
) -> usize {
    let cart = (
        *st,
        [1.0, -1.0].map(|inner| triangles(&build_wheel(st, inner))),
    );
    let n = ((s1 - s0) / 0.09) as usize;
    let mut bad = 0;
    let mut worst: Option<(f32, String)> = None;
    for i in 0..=n {
        let s = s0 + (s1 - s0) * i as f64 / n.max(1) as f64;
        let o = seg.eval(s).pos;
        let near: Vec<Tri> = rails
            .iter()
            .filter(|t| t.iter().any(|p| p.distance(o) < 1.6))
            .map(|t| t.map(|p| (p - o).as_vec3()))
            .collect();
        let cut = cuts(&cart, seg, s, phi, &near);
        bad += !cut.is_empty() as usize;
        for v in cut {
            if worst.as_ref().is_none_or(|(y, _)| v.y < *y) {
                let mm = |m: f32| m * 1000.0;
                worst = Some((
                    v.y,
                    format!(
                        "{:.0} mm deep at {s:.2}, {:.0} mm inside the rail's middle",
                        -mm(v.y),
                        mm(GAUGE_HALF as f32 - v.x.abs())
                    ),
                ));
            }
        }
    }
    if let Some((_, w)) = worst {
        println!("{what}: {bad} of {} places in the steel, {w}", n + 1);
    }
    bad
}

/// Every named cart, and the wheels at both ends of their sliders on the F2 panel.
fn styles() -> Vec<(String, CartStyle)> {
    let mut all: Vec<(String, CartStyle)> = CartStyle::PRESETS
        .iter()
        .map(|(n, st)| (n.to_string(), *st))
        .collect();
    let own = CartStyle::default();
    for r in [0.15, 0.45] {
        for h in [0.02, 0.08] {
            let st = CartStyle {
                wheel_radius: r,
                wheel_half_thickness: h,
                ..own
            };
            all.push((format!("wheels {r} by {h}"), st));
        }
    }
    for thick in [0.004, 0.04] {
        let st = CartStyle {
            flange_thickness: thick,
            ..own
        };
        all.push((format!("flange of {thick}"), st));
    }
    all.push(("axles far apart".into(), {
        CartStyle {
            axle_half_spacing: 0.9,
            ..own
        }
    }));
    all
}

/// A straight and the tightest curves of the endless mine (8.5 m), both ways.
fn bends() -> Track {
    let bend = |a: f64| Piece::Arc {
        radius: 8.5,
        angle: f64::to_radians(a),
        bank_in: 0.0,
    };
    let pieces = vec![
        Piece::Straight { len: 12.0 },
        bend(80.0),
        bend(-80.0),
        Piece::Straight { len: 12.0 },
    ];
    let mut track = Track::new();
    let mut source = RepeatingSource::new(pieces, TurtleState::new(DVec3::ZERO, 0.0, -0.05));
    source.extend_to(&mut track, 60.0);
    track
}

#[test]
fn the_flanges_run_beside_the_rails() {
    let track = bends();
    let offset = WorldOffset(DVec3::ZERO);
    let rails: Vec<[DVec3; 3]> = track
        .segments()
        .flat_map(|seg| triangles(&build_rails(seg, &seg.samples, None, &[], &offset)))
        .map(|t| t.map(|p| p.as_dvec3()))
        .collect();
    // (As far as the player's cart tips and rides on.)
    let most = player_params().kin_phi_max.to_degrees();
    let all = styles();
    let bad: usize = par_rows(all.len(), |i| {
        let (name, st) = &all[i];
        let mut bad = 0;
        for seg in track.segments().take(4) {
            for deg in [0.0, 5.0, most, -5.0, -most] {
                let what = format!("{name}, {:?}, tipped {deg:.0}", seg.piece);
                let span = (seg.s_start() + 0.6, seg.s_end() - 0.6);
                bad += walk(&what, st, seg, span, deg.to_radians(), &rails);
            }
        }
        bad
    })
    .into_iter()
    .sum();
    assert_eq!(bad, 0, "places with a wheel in the steel");
}

/// Set in the process that has the lap (a process has one lap): its name.
const IN_IT: &str = "MINECART_WHEELS_LAP";

fn over_a_lap(lap: &str) {
    if let Ok(name) = std::env::var(IN_IT) {
        return ride(&Lap::of(&name, 0.0));
    }
    let run = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            &format!("plugins::wheels_tests::over_{lap}"),
            "--nocapture",
        ])
        .env(IN_IT, lap)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&run.stdout);
    println!("{said}");
    assert!(
        run.status.success() && said.contains("metres of track ridden"),
        "{said}{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn over_switches() {
    over_a_lap("switches");
}

#[test]
fn over_crossings() {
    over_a_lap("crossings");
}

/// The player's cart along every drawn way of the lap, each with every rail that lies near; with
/// the thickest flange the F2 panel gives, which the gaps in the rails must let through.
fn ride(w: &Lap) {
    let st = CartStyle {
        flange_thickness: *CartStyle::FLANGE_THICKNESS.end(),
        ..CartStyle::default()
    };
    let offset = WorldOffset(DVec3::ZERO);
    let rails: Vec<(f64, f64, Vec<[DVec3; 3]>)> = w
        .chunks_between(w.from, w.end)
        .into_iter()
        .map(|(seg, c)| {
            let samples = &seg.samples[c.first..=c.last];
            let (lo, hi) = (samples[0].s, samples[samples.len() - 1].s);
            let sibs = Siblings::around(&w.track, seg, lo, hi);
            let mesh = build_rails(seg, samples, sibs.as_ref(), &[], &offset);
            let t = triangles(&mesh);
            (lo, hi, t.iter().map(|t| t.map(|p| p.as_dvec3())).collect())
        })
        .collect();
    let ways = w.chunks_between(w.from, w.end);
    let ridden = par_rows(ways.len(), |i| {
        let (seg, c) = ways[i];
        let (a, b) = (seg.samples[c.first].s, seg.samples[c.last].s);
        let near: Vec<[DVec3; 3]> = rails
            .iter()
            .filter(|(lo, hi, _)| *hi > a - 3.0 && *lo < b + 3.0)
            .flat_map(|(_, _, t)| t.iter().copied())
            .collect();
        (walk(&w.place(seg, a), &st, seg, (a, b), 0.0, &near), b - a)
    });
    let bad: usize = ridden.iter().map(|r| r.0).sum();
    let len: f64 = ridden.iter().map(|r| r.1).sum();
    println!("{len:.0} metres of track ridden");
    assert_eq!(bad, 0, "places with a wheel in the steel");
}
