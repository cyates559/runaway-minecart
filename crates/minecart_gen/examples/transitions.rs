//! Side drawings to scale of the changes between supports (round `yard-2`), each way they can be
//! drawn, as SVG files for the user's page:
//!
//! ```text
//! cargo run -p minecart_gen --example transitions -- screenshots/yard-2
//! ```
//!
//! Seen from the open side, the cart going right. Every beam is the one the game draws.

use std::fmt::Write as _;

use glam::DVec3;
use minecart_gen::chain::{Chain, Look};
use minecart_gen::density::{DensityField, DensityParams};
use minecart_gen::supports::{ground, wall_side};
use minecart_gen::timber::{stringers, Beam};
use minecart_gen::track::{PlanParams, Planner, Track};
use minecart_gen::yard::{self, Hold};

/// Pixels a metre.
const SCALE: f64 = 26.0;

/// The drawings: file, station, from and to (metres from its start), look.
const SHEETS: [(&str, usize, f64, f64, Look); 16] = [
    ("wall-a", 3, 22.0, 46.0, Look::Shared),
    ("wall-b", 3, 22.0, 46.0, Look::Pair),
    ("ledge-a", 4, 14.0, 50.0, Look::Shared),
    ("ledge-b", 4, 14.0, 50.0, Look::Pair),
    ("braced-a", 5, 10.0, 38.0, Look::Shared),
    ("braced-b", 5, 10.0, 38.0, Look::Corbel),
    ("braced-c", 5, 10.0, 38.0, Look::Pair),
    ("beam-a", 6, 14.0, 41.0, Look::Shared),
    ("beam-b", 6, 14.0, 41.0, Look::Pair),
    ("wallbeam-a", 7, 16.0, 44.0, Look::Shared),
    ("wallbeam-b", 7, 16.0, 44.0, Look::Pair),
    ("plunge-a", 15, 0.0, 60.0, Look::Shared),
    ("plunge-b", 15, 0.0, 60.0, Look::Along),
    ("long-a", 10, 0.0, 176.0, Look::Shared),
    ("long-b", 10, 0.0, 176.0, Look::Pair),
    ("lanes-a", 14, 0.0, 40.0, Look::Shared),
];

/// The outline of points seen from the side.
fn hull(mut p: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    p.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let turn = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    let half = |points: &mut dyn Iterator<Item = (f64, f64)>| {
        let mut out: Vec<(f64, f64)> = Vec::new();
        for q in points {
            while out.len() > 1 && turn(out[out.len() - 2], out[out.len() - 1], q) <= 0.0 {
                out.pop();
            }
            out.push(q);
        }
        out.pop();
        out
    };
    let mut out = half(&mut p.iter().copied());
    out.extend(half(&mut p.iter().rev().copied()));
    out
}

fn main() {
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "screenshots/yard-2".into());
    std::fs::create_dir_all(&dir).unwrap();
    assert!(yard::use_lap("transitions"));
    let lap = yard::lap();
    let params = PlanParams::lap();
    let mut track = Track::new();
    Planner::new(1, params).plan_to(&mut track, yard::LAP_START + lap.len + 50.0);
    let rock = DensityField::new_with_space(&track, 1, DensityParams::default(), params.space);
    let eval = |s: f64| track.eval(s).unwrap();
    for (name, no, from, to, look) in SHEETS {
        let st = lap.stations.iter().find(|st| st.no == no).unwrap();
        let Hold::Chain(parts, _) = st.hold else {
            unreachable!("station {no} has one support")
        };
        let base = yard::LAP_START + st.s0;
        let chain = Chain {
            parts: parts.iter().map(|p| p.moved(base)).collect(),
            eval: &eval,
            rock: &rock,
            key: 7,
            look,
            sets: [None, None],
            tracks: if name.starts_with("lanes") {
                (-2.7, 2.7)
            } else {
                (0.0, 0.0)
            },
        };
        let f0 = eval(base + from);
        let along = DVec3::new(f0.tangent.x, 0.0, f0.tangent.z).normalize();
        let flat = |p: DVec3| ((p - f0.pos).dot(along), -(p - f0.pos).y);
        let away = |p: DVec3| (p - f0.pos).dot(f0.right);
        let mut beams: Vec<Beam> = chain.all().beams;
        let mut s = base + from;
        while s < base + to {
            beams.extend(stringers(&eval(s), &eval((s + 2.0).min(base + to)), (7, 0)));
            s += 2.0;
        }
        beams.sort_by(|a, b| away((a.a + a.b) * 0.5).total_cmp(&away((b.a + b.b) * 0.5)));
        let end = flat(eval(base + to).pos);
        let samples: Vec<_> = (0..=((to - from) * 2.0) as usize)
            .map(|i| eval(base + from + i as f64 * 0.5))
            .collect();
        let floor: Vec<(f64, f64)> = samples
            .iter()
            .map(|f| {
                (
                    flat(f.pos).0,
                    flat(f.pos).1 - ground(&rock, f, 1.2).unwrap_or(-26.0),
                )
            })
            .collect();
        let deep = floor
            .iter()
            .map(|p| p.1)
            .fold(0.0, f64::max)
            .min(end.1 + 17.0)
            + 1.0;
        let high = -5.0;
        let (w, h) = (end.0 * SCALE, (deep - high) * SCALE);
        let px = |p: (f64, f64)| (p.0 * SCALE, (p.1 - high) * SCALE);
        let list = |p: &[(f64, f64)]| {
            p.iter().fold(String::new(), |mut out, q| {
                let (x, y) = px(*q);
                let _ = write!(out, "{x:.1},{y:.1} ");
                out
            })
        };
        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w:.0} {h:.0}\" \
             font-family=\"sans-serif\"><rect width=\"100%\" height=\"100%\" fill=\"#d9dde2\"/>"
        );
        // The wall behind, where an arm reaches it.
        for f in &samples {
            if wall_side(f, &rock).is_some_and(|(_, d)| d < 4.6) {
                let x = flat(f.pos).0 * SCALE;
                let _ = write!(
                    svg,
                    "<rect x=\"{:.1}\" y=\"0\" width=\"{:.1}\" height=\"{h:.0}\" fill=\"#b9b4ab\"/>",
                    x - 0.26 * SCALE,
                    0.52 * SCALE
                );
            }
        }
        let mut rim = floor.clone();
        rim.push((end.0, deep));
        rim.push((0.0, deep));
        let _ = write!(svg, "<polygon points=\"{}\" fill=\"#857b6c\"/>", list(&rim));
        for b in &beams {
            let d = (b.b - b.a).normalize();
            let u = (b.up - d * b.up.dot(d)).normalize();
            let v = d.cross(u);
            let mut corners = Vec::new();
            for e in [b.a, b.b] {
                for (i, j) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
                    corners.push(flat(e + u * (i * b.h) + v * (j * b.w)));
                }
            }
            // Lighter toward the eye.
            let t = ((away((b.a + b.b) * 0.5) + 3.5) / 7.0).clamp(0.0, 1.0);
            let c = |a: f64, b: f64| (a + (b - a) * t) as u8;
            let _ = write!(
                svg,
                "<polygon points=\"{}\" fill=\"rgb({},{},{})\" stroke=\"#33200f\" stroke-width=\"1\"/>",
                list(&hull(corners)),
                c(92.0, 196.0),
                c(60.0, 138.0),
                c(36.0, 82.0)
            );
        }
        let rail: Vec<(f64, f64)> = samples.iter().map(|f| flat(f.pos)).collect();
        let _ = write!(
            svg,
            "<polyline points=\"{}\" fill=\"none\" stroke=\"#444b55\" stroke-width=\"4\"/>\
             <path d=\"M12 {y} h{five} m0 -6 v12 m-{five} -12 v12\" stroke=\"#111\" \
             stroke-width=\"2\" fill=\"none\"/><text x=\"18\" y=\"{t}\" font-size=\"15\">5 m</text></svg>",
            list(&rail),
            y = 24,
            t = 18,
            five = 5.0 * SCALE
        );
        std::fs::write(format!("{dir}/{name}.svg"), svg).unwrap();
        println!("{name}.svg {w:.0} x {h:.0}");
    }
}
