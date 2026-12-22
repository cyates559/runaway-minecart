//! Facts and drawings for the grill on pieces that turn or wait in a small space (round W2,
//! impl-w2-d, 2026-12-21): the hairpin, the switchback, the spiral and the slow stretch, as
//! real pieces at 20 m/s on 6.5 degrees, against the sizes of the hollows.
//!
//! cargo run --release -p minecart_gen --example small
//!
//! Prints the tables and writes `screenshots/w2/small/index.html` (`--out <dir>`).

use glam::DVec3;
use minecart_gen::link::{bend, Dials};
use minecart_gen::track::{Band, Piece, Sample, SpeedModel, Turtle, TurtleState};
use std::fmt::Write as _;

const V: f64 = 20.0;
const PITCH_DEG: f64 = -6.5;
const PULL_DEG: f64 = 25.0;

fn lay(pieces: &[Piece], pitch_deg: f64) -> Vec<Sample> {
    let mut at = TurtleState::new(DVec3::ZERO, 0.0, pitch_deg.to_radians());
    let mut out: Vec<Sample> = Vec::new();
    for p in pieces {
        let (s, end) = Turtle::integrate(at, p);
        out.extend(if out.is_empty() { &s[..] } else { &s[1..] });
        at = end;
    }
    out
}

fn turn(radius: f64, degrees: f64) -> Piece {
    let d = Dials {
        radius,
        ..Dials::default()
    };
    bend(degrees.to_radians(), V, PULL_DEG.to_radians(), &d).unwrap()
}

/// Seen from above: how far the track reaches across (x) and along (z), metres.
fn footprint(s: &[Sample]) -> (f64, f64) {
    let (mut lo, mut hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
    for p in s {
        lo = lo.min(p.frame.pos);
        hi = hi.max(p.frame.pos);
    }
    (hi.x - lo.x, hi.z - lo.z)
}

fn fall(s: &[Sample]) -> f64 {
    s[0].frame.pos.y - s.last().unwrap().frame.pos.y
}

fn length(s: &[Sample]) -> f64 {
    s.last().unwrap().s - s[0].s
}

/// The track from above (x across the page, −z up it) as an SVG path, `px` a metre.
fn plan(s: &[Sample], ox: f64, oy: f64, px: f64) -> String {
    let mut d = String::new();
    for (i, p) in s.iter().step_by(4).enumerate() {
        let _ = write!(
            d,
            "{}{:.1} {:.1}",
            if i == 0 { "M" } else { " L" },
            ox + p.frame.pos.x * px,
            oy + p.frame.pos.z * px
        );
    }
    format!(
        r##"<path d="{d}" fill="none" stroke="#7a5a3a" stroke-width="{:.1}"/><path d="{d}" fill="none" stroke="#e8e0d0" stroke-width="{:.1}"/>"##,
        1.3 * px,
        0.8 * px
    )
}

/// The track from the side (x across the page, height up it).
fn side(s: &[Sample], ox: f64, oy: f64, px: f64) -> String {
    let mut d = String::new();
    for (i, p) in s.iter().step_by(4).enumerate() {
        let _ = write!(
            d,
            "{}{:.1} {:.1}",
            if i == 0 { "M" } else { " L" },
            ox + p.frame.pos.x * px,
            oy - p.frame.pos.y * px
        );
    }
    format!(r##"<path d="{d}" fill="none" stroke="#7a5a3a" stroke-width="3"/>"##)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args
        .iter()
        .position(|a| a == "--out")
        .and_then(|i| args.get(i + 1))
        .cloned()
        .unwrap_or_else(|| "screenshots/w2/small".into());
    let mut md = String::new();
    let mut html = String::from(
        r##"<!doctype html><meta charset="utf-8"><title>W2: pieces for a small space</title>
<style>body{font:15px/1.45 system-ui,sans-serif;max-width:1500px;margin:24px auto;padding:0 20px;color:#222;background:#faf8f4}
h1{font-size:24px}h2{margin-top:36px;border-top:2px solid #ccc;padding-top:14px}
table{border-collapse:collapse;margin:10px 0}td,th{border:1px solid #bbb;padding:3px 9px;text-align:right}th{background:#eee}
td:first-child,th:first-child{text-align:left}.row{display:flex;flex-wrap:wrap;gap:8px;align-items:flex-start}
.card{background:#fff;border:1px solid #ccc;padding:6px;margin:4px 0}.bad{color:#c22;font-weight:bold}.ok{color:#2e7d32}
svg text{font:13px system-ui,sans-serif}</style>
<h1>W2: pieces that turn or wait in a small space. The facts for the grill</h1>
<p>Real pieces at <b>20 m/s on 6.5 degrees</b>, every turn leaving 25 degrees to lean against (the second lap's turns 2, 4 and 5, which you rode). Blue is air, grey is rock. Made by <code>cargo run --release -p minecart_gen --example small</code>.</p>
<h2>1. The words, and how big the hollows are</h2>
<ul>
<li><b>Hairpin</b>: one half turn at the tightest radius, so the track runs back beside itself.</li>
<li><b>Switchback</b>: hairpins one after another, left then right, so the track zig-zags down in legs.</li>
<li><b>Spiral</b>: a turn that carries on past a full circle, each turn passing under the last.</li>
<li><b>Slow stretch</b>: track that takes speed off the cart (it has no brake of its own to rely on): a climb, or a long flat.</li>
<li><b>The hollows are thin.</b> A <b>cavern</b> is a wide room at most 16 m floor to roof, its rock pillars about 36 m apart. A <b>chasm</b> is at most 12 m wall to wall and 45 to 110 m deep. A <b>cave</b> is a tube 4 to 9 m across. A <b>big cavern</b> (one in half the cells of a 520 m lattice) is 60 to 120 m across and 25 to 40 m tall. A line's median stay in a hollow is 27 m.</li>
</ul>
"##,
    );

    // The hairpin.
    md.push_str(
        "## A hairpin\n\n| Radius | Track | Across | Deep | Falls |\n|---|---|---|---|---|\n",
    );
    html.push_str("<h2>2. The hairpin</h2><p>From above, to scale, on a cavern's floor between two pillars 36 m apart (left), and in a chasm 12 m wide (right): in the chasm the turn itself is cut into the rock, and the track crosses the air twice.</p><div class=row>");
    let mut rows = String::new();
    for r in [12.0, 8.0] {
        let s = lay(
            &[
                Piece::Straight { len: 20.0 },
                turn(r, 180.0),
                Piece::Straight { len: 20.0 },
            ],
            PITCH_DEG,
        );
        let t = lay(&[turn(r, 180.0)], PITCH_DEG);
        let (w, deep) = footprint(&t);
        let _ = writeln!(
            md,
            "| {r:.0} m | {:.0} m | {w:.0} m | {deep:.0} m | {:.1} m |",
            length(&t),
            fall(&t)
        );
        let _ = write!(
            rows,
            "<tr><td>{r:.0} m<td>{:.0} m<td>{w:.0} m<td>{deep:.0} m<td>{:.1} m</tr>",
            length(&t),
            fall(&t)
        );
        let px = 6.0;
        // A cavern floor with two pillars.
        let _ = write!(
            html,
            r##"<div class=card><b>{r:.0} m hairpin in a cavern</b><br><svg width="420" height="330"><rect width="420" height="330" fill="#cfe6f5"/><circle cx="{:.0}" cy="120" r="{:.0}" fill="#999"/><circle cx="{:.0}" cy="120" r="{:.0}" fill="#999"/><text x="8" y="18" fill="#356">cavern floor; pillars 36 m apart</text>{}</svg></div>"##,
            210.0 - 18.0 * px - 4.0 * px,
            4.0 * px,
            210.0 + 18.0 * px + 4.0 * px,
            4.0 * px,
            plan(&s, 210.0 + w / 2.0 * px, 310.0, px)
        );
        let _ = write!(
            html,
            r##"<div class=card><b>{r:.0} m hairpin in a chasm</b><br><svg width="300" height="330"><rect width="300" height="330" fill="#999"/><rect x="{:.0}" y="0" width="{:.0}" height="330" fill="#cfe6f5"/><text x="8" y="18" fill="#fff">chasm, 12 m wide</text>{}</svg></div>"##,
            150.0 - 6.0 * px,
            12.0 * px,
            plan(&s, 150.0 + w / 2.0 * px, 310.0, px)
        );
    }
    let _ = write!(html, "</div><table><tr><th>Radius<th>Track in the turn<th>Across<th>Deep<th>Falls</tr>{rows}</table>");

    // The switchback and the oval.
    md.push_str("\n## A switchback of four legs, and an oval of two laps\n\n| Shape | Radius | Leg | Track | Across | Long | Falls | Between one leg and the leg under it |\n|---|---|---|---|---|---|---|---|\n");
    html.push_str("<h2>3. The switchback and the oval</h2><p>From above, to scale. A <b>switchback</b> (hairpins left, right, left) marches sideways, so it needs a floor: a cavern, with a pillar every 36 m or so to go round. An <b>oval</b> (hairpins all the same way: a spiral pulled long) stays where it is and goes down, each lap under the last: one of its long legs can run inside a chasm 12 m wide while the other, and both ends, are cut into the rock (its legs are 16 m apart at 8 m).</p><div class=row>");
    let mut rows = String::new();
    let bounds = |s: &[Sample]| {
        let (mut lo, mut hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
        for p in s {
            lo = lo.min(p.frame.pos);
            hi = hi.max(p.frame.pos);
        }
        (lo, hi)
    };
    let px = 5.0;
    let leg = 40.0;
    for (name, r, same) in [
        ("Switchback", 8.0, false),
        ("Switchback", 12.0, false),
        ("Oval", 8.0, true),
        ("Oval", 12.0, true),
    ] {
        let mut pieces = vec![Piece::Straight { len: leg }];
        for i in 0..3 {
            pieces.push(turn(r, if same || i % 2 == 0 { 180.0 } else { -180.0 }));
            pieces.push(Piece::Straight { len: leg });
        }
        if same {
            pieces.push(turn(r, 180.0));
        }
        let s = lay(&pieces, PITCH_DEG);
        let (w, long) = footprint(&s);
        let lap = lay(
            &[
                Piece::Straight { len: leg },
                turn(r, 180.0),
                Piece::Straight { len: leg },
                turn(r, 180.0),
            ],
            PITCH_DEG,
        );
        let under = if same {
            format!("{:.1} m", fall(&lap))
        } else {
            "none is under another".to_string()
        };
        let what = if same { "two laps" } else { "four legs" };
        let _ = writeln!(md, "| {name}, {what} | {r:.0} m | {leg:.0} m | {:.0} m | {w:.0} m | {long:.0} m | {:.1} m | {under} |", length(&s), fall(&s));
        let _ = write!(rows, "<tr><td>{name}, {what}<td>{r:.0} m<td>{leg:.0} m<td>{:.0} m<td>{w:.0} m<td>{long:.0} m<td>{:.1} m<td>{under}</tr>", length(&s), fall(&s));
        let (lo, hi) = bounds(&s);
        let (ox, oy) = (40.0 - lo.x * px, 40.0 - lo.z * px);
        let (sw, sh) = ((hi.x - lo.x) * px + 80.0, (hi.z - lo.z) * px + 80.0);
        let ground = if same {
            // The chasm round the first leg (x = 0).
            format!(
                r##"<rect width="100%" height="100%" fill="#999"/><rect x="{:.0}" y="0" width="{:.0}" height="100%" fill="#cfe6f5"/><text x="6" y="16" fill="#fff">chasm 12 m wide</text>"##,
                ox - 6.0 * px,
                12.0 * px
            )
        } else {
            format!(
                r##"<rect width="100%" height="100%" fill="#cfe6f5"/><text x="6" y="16" fill="#356">cavern floor</text><line x1="40" y1="{0:.0}" x2="{1:.0}" y2="{0:.0}" stroke="#356" stroke-width="2"/><text x="44" y="{2:.0}" fill="#356">36 m, pillar to pillar</text>"##,
                sh - 12.0,
                40.0 + 36.0 * px,
                sh - 16.0
            )
        };
        let _ = write!(
            html,
            r##"<div class=card><b>{name}, {r:.0} m, legs of {leg:.0} m</b><br><svg width="{sw:.0}" height="{sh:.0}">{ground}{}</svg></div>"##,
            plan(&s, ox, oy, px)
        );
        if same && r == 8.0 {
            let _ = write!(
                html,
                r##"<div class=card><b>The 8 m oval from the side</b><br><svg width="{:.0}" height="{:.0}"><rect width="100%" height="100%" fill="#eef4f8"/>{}</svg></div>"##,
                (hi.z - lo.z) * px + 80.0,
                fall(&s) * px + 60.0,
                {
                    let mut d = String::new();
                    for (i, p) in s.iter().step_by(4).enumerate() {
                        let _ = write!(
                            d,
                            "{}{:.1} {:.1}",
                            if i == 0 { "M" } else { " L" },
                            40.0 + (p.frame.pos.z - lo.z) * px,
                            30.0 - p.frame.pos.y * px
                        );
                    }
                    format!(r##"<path d="{d}" fill="none" stroke="#7a5a3a" stroke-width="3"/>"##)
                }
            );
        }
    }
    let _ = write!(html, "</div><table><tr><th>Shape<th>Radius<th>A leg<th>Track<th>Across<th>Long<th>Falls<th>Between one leg and the leg under it</tr>{rows}</table>");

    // The spiral.
    md.push_str("\n## A spiral\n\n| Radius | Across | Track a turn | Falls a turn at 6.5 | at 8 degrees |\n|---|---|---|---|---|\n");
    html.push_str("<h2>4. The spiral</h2><p>Three turns from the side, to scale, beside a big cavern 30 m tall and a cavern 16 m tall; and from above over a chasm 12 m wide, which each turn crosses twice. Two tracks in rock need 8 m between them (a tunnel each); in the open nothing has been decided.</p><div class=row>");
    let mut rows = String::new();
    for r in [12.0, 10.0, 8.0] {
        let per = |pitch: f64| {
            let a = lay(&[turn(r, 720.0)], pitch);
            let b = lay(&[turn(r, 360.0)], pitch);
            (fall(&a) - fall(&b), length(&a) - length(&b))
        };
        let (f65, len) = per(-6.5);
        let (f8, _) = per(-8.0);
        let _ = writeln!(
            md,
            "| {r:.0} m | {:.0} m | {len:.0} m | {f65:.1} m | {f8:.1} m |",
            2.0 * r
        );
        let _ = write!(
            rows,
            "<tr><td>{r:.0} m<td>{:.0} m<td>{len:.0} m<td class={}>{f65:.1} m<td class={}>{f8:.1} m</tr>",
            2.0 * r,
            if f65 >= 8.0 { "ok" } else { "bad" },
            if f8 >= 8.0 { "ok" } else { "bad" }
        );
        let s = lay(
            &[
                Piece::Straight { len: 10.0 },
                turn(r, 1080.0),
                Piece::Straight { len: 10.0 },
            ],
            PITCH_DEG,
        );
        let px = 6.0;
        let lo_x = s
            .iter()
            .map(|p| p.frame.pos.x)
            .fold(f64::INFINITY, f64::min);
        let h = fall(&s);
        let _ = write!(
            html,
            r##"<div class=card><b>{r:.0} m spiral, three turns: falls {h:.0} m</b><br><svg width="330" height="{:.0}"><rect width="330" height="100%" fill="#eef4f8"/><rect x="230" y="20" width="36" height="{:.0}" fill="#cfe6f5" stroke="#5a90c0"/><text x="232" y="16" fill="#356">30 m</text><rect x="278" y="20" width="36" height="{:.0}" fill="#cfe6f5" stroke="#5a90c0"/><text x="280" y="16" fill="#356">16 m</text>{}</svg></div>"##,
            h.max(30.0) * px + 50.0,
            30.0 * px,
            16.0 * px,
            side(&s, 30.0 - lo_x * px, 20.0, px)
        );
    }
    {
        let s = lay(
            &[
                Piece::Straight { len: 10.0 },
                turn(12.0, 360.0),
                Piece::Straight { len: 10.0 },
            ],
            PITCH_DEG,
        );
        let px = 6.0;
        let _ = write!(
            html,
            r##"<div class=card><b>A 12 m spiral over a chasm, from above</b><br><svg width="300" height="300"><rect width="300" height="300" fill="#999"/><rect x="{:.0}" y="0" width="{:.0}" height="300" fill="#cfe6f5"/>{}</svg></div>"##,
            150.0 - 6.0 * px,
            12.0 * px,
            plan(&s, 150.0 + 12.0 * px, 230.0, px)
        );
    }
    let _ = write!(html, "</div><table><tr><th>Radius<th>Across<th>Track a turn<th>Falls a turn at 6.5°<th>at 8° (the band's steepest)</tr>{rows}</table>");

    // The slow stretch.
    let model = SpeedModel::default();
    let slow = |pitch: f64, to: f64| -> Option<(f64, f64)> {
        let s = lay(&[Piece::Straight { len: 600.0 }], pitch);
        let bands = model.integrate(&s, Band { lo: V, hi: V }, 1.0);
        let i = bands.iter().position(|b| b.lo <= to)?;
        Some((s[i].s, s[i].frame.pos.y - s[0].frame.pos.y))
    };
    md.push_str(
        "\n## A slow stretch, from 20 m/s\n\n| Track | To 14 m/s | To 10 m/s |\n|---|---|---|\n",
    );
    html.push_str("<h2>5. The slow stretch</h2><p>What it takes to slow a cart from 20 m/s with track alone (the speed model's cart, nobody braking). Radius for the same lean goes with the square of the speed: an 8 m turn at 20 m/s is a 4 m turn at 14 m/s and a 2 m turn at 10 m/s.</p><table><tr><th>Track<th>Down to 14 m/s after<th>Down to 10 m/s after</tr>");
    for (name, pitch) in [("Level", 0.0), ("Climbing 5°", 5.0), ("Climbing 10°", 10.0)] {
        let cell = |to: f64| match slow(pitch, to) {
            Some((len, up)) => format!("{len:.0} m of track, {up:+.0} m of height"),
            None => "not within 600 m".to_string(),
        };
        let _ = writeln!(md, "| {name} | {} | {} |", cell(14.0), cell(10.0));
        let _ = write!(
            html,
            "<tr><td>{name}<td>{}<td>{}</tr>",
            cell(14.0),
            cell(10.0)
        );
    }
    html.push_str("</table>");

    print!("{md}");
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(format!("{out}/index.html"), html).unwrap();
    eprintln!("wrote {out}/index.html");
}
