//! Facts and drawings for the grill on turns, banking and switches (round W2, impl-w2-d,
//! 2026-12-21): what a turn of a given radius and bank asks of a cart at a line's speed, and
//! how soon the two tracks of a switch part when its legs are ordinary turns.
//!
//! cargo run --release -p minecart_gen --example turns
//!
//! Prints the tables and writes `screenshots/w2/turns/index.html` (`--out <dir>`). The turns
//! are real pieces through the game's integrator and speed model; the switch legs are the
//! game's rate profiles integrated seen from above (no piece has a long ease yet).

use glam::DVec3;
use minecart_gen::track::{Band, Piece, SpeedModel, Trapezoid, Turtle, TurtleState};
use std::fmt::Write as _;

/// The speed and grade of the curves lap (`yard::CURVES_SPEED`, `CURVES_PITCH_DEG`).
const V: f64 = minecart_gen::yard::CURVES_SPEED;
const PITCH_DEG: f64 = minecart_gen::yard::CURVES_PITCH_DEG;
const G: f64 = 9.81;
/// Tilt past the bank a cart stands with no lean (atan(b / h)), with a full lean
/// (atan((b + y_max) / h)), degrees.
const NO_LEAN: f64 = 39.3;
const FULL_LEAN: f64 = 62.4;

fn ideal_bank(r: f64, v: f64) -> f64 {
    (v * v / (r * G)).atan().to_degrees()
}

struct TurnRow {
    ideal: f64,
    side_g: f64,
    load_g: f64,
    tilt: f64,
    slow_no_lean: f64,
    slow_full_lean: f64,
    v_out: f64,
    roll_rate: f64,
}

/// A banked half turn to the left at the lap's speed and grade.
fn turn(r: f64, bank: f64) -> TurnRow {
    let model = SpeedModel::default();
    let ease = 12.0;
    let piece = Piece::BankedSweeper {
        radius: r,
        angle: std::f64::consts::PI,
        bank: bank.to_radians(),
        bank_ease: ease,
    };
    let at = TurtleState::new(DVec3::ZERO, 0.0, PITCH_DEG.to_radians());
    let (samples, _) = Turtle::integrate(at, &piece);
    let bands = model.integrate(&samples, Band { lo: V, hi: V }, 1.0);
    let frame = &samples[samples.len() / 2].frame;
    // Signed: positive pulls the cart to the outside of the turn.
    let tilt = |v: f64| {
        let (f_r, f_u) = model.specific_force(frame, v);
        f_r.atan2(-f_u).to_degrees()
    };
    let (f_r, f_u) = model.specific_force(frame, V);
    let mut slow_no_lean = 0.0;
    let mut slow_full_lean = 0.0;
    let mut v = 60.0;
    while v > 0.0 {
        let t = tilt(v);
        if t < -NO_LEAN && slow_no_lean == 0.0 {
            slow_no_lean = v;
        }
        if t < -FULL_LEAN && slow_full_lean == 0.0 {
            slow_full_lean = v;
        }
        v -= 0.05;
    }
    TurnRow {
        ideal: ideal_bank(r, V),
        side_g: V * V / r / G,
        load_g: -f_u / G,
        tilt: f_r.atan2(-f_u).to_degrees(),
        slow_no_lean,
        slow_full_lean,
        v_out: bands.last().unwrap().lo,
        roll_rate: bank / ease.min(piece.len() / 2.0) * V,
    }
}

/// A switch leg seen from above: curvature and bank along it.
struct Leg {
    name: String,
    kappa: Box<dyn Fn(f64) -> f64>,
    bank: Box<dyn Fn(f64) -> f64>,
    len: f64,
}

const DS: f64 = 0.02;

impl Leg {
    /// Points (along, sideways) every `DS` metres.
    fn path(&self) -> Vec<(f64, f64)> {
        let mut out = vec![(0.0, 0.0)];
        let (mut x, mut y, mut yaw) = (0.0f64, 0.0f64, 0.0f64);
        let n = (self.len / DS).round() as usize;
        for i in 0..n {
            let s = (i as f64 + 0.5) * DS;
            yaw += (self.kappa)(s) * DS;
            x += yaw.cos() * DS;
            y += yaw.sin() * DS;
            out.push((x, y));
        }
        out
    }
    /// How far apart the two tracks are at each point: against its mirror (a wye) or
    /// against the straight (a turnout).
    fn apart(&self, wye: bool) -> Vec<f64> {
        self.path()
            .iter()
            .enumerate()
            .map(|(i, (x, y))| {
                if wye {
                    2.0 * y.abs()
                } else {
                    (x - i as f64 * DS).hypot(*y)
                }
            })
            .collect()
    }
    fn first(&self, wye: bool, sep: f64) -> Option<f64> {
        self.apart(wye)
            .iter()
            .position(|d| *d >= sep)
            .map(|i| i as f64 * DS)
    }
    fn tilt(&self, s: f64) -> f64 {
        (V * V * (self.kappa)(s) / G).atan().to_degrees() - (self.bank)(s)
    }
    fn peak_tilt(&self) -> f64 {
        (0..(self.len / DS) as usize)
            .map(|i| self.tilt(i as f64 * DS))
            .fold(0.0, f64::max)
    }
    /// Where it has turned by `deg` degrees.
    fn turned(&self, deg: f64) -> Option<f64> {
        let mut yaw = 0.0;
        for i in 0..(self.len / DS) as usize {
            yaw += (self.kappa)((i as f64 + 0.5) * DS) * DS;
            if yaw >= deg.to_radians() {
                return Some(i as f64 * DS);
            }
        }
        None
    }
}

fn ramp(s: f64, from: f64, over: f64) -> f64 {
    ((s - from) / over).clamp(0.0, 1.0)
}

/// Today's fork piece: 120 m radius over 60 m, unbanked.
fn fork_today() -> Leg {
    let t = Trapezoid::new(60.0, 1.0 / 120.0, 6.0);
    Leg {
        name: "Today's fork: 120 m radius, 60 m long, flat".into(),
        kappa: Box::new(move |s| t.value(s)),
        bank: Box::new(|_| 0.0),
        len: 60.0,
    }
}

/// An ordinary turn as the curves lap lays it: curvature eased over 6 m, bank over 12 m.
fn plain(r: f64, bank: f64) -> Leg {
    Leg {
        name: format!("An ordinary turn of {r:.0} m, banked {bank:.0} from the point"),
        kappa: Box::new(move |s| ramp(s, 0.0, 6.0) / r),
        bank: Box::new(move |s| bank * ramp(s, 0.0, 12.0)),
        len: 60.0,
    }
}

/// A leg that is a point switch by the turn's own rule: flat while the two tracks share
/// their ties, so no tighter there than a flat turn that pulls `flat_tilt` (eased over 6 m);
/// from where the ties part it tightens to `r` and banks, both over 12 m. The leg, the
/// radius of its flat part and where the ties part.
fn flat_first(r: f64, bank: f64, wye: bool, flat_tilt: f64) -> (Leg, f64, f64) {
    let gentle = (V * V / (G * flat_tilt.to_radians().tan())).max(r);
    let make = |from: f64| {
        Leg {
        name: format!(
            "Flat and no tighter than {gentle:.0} m until the ties part, then a turn of {r:.0} m banked {bank:.0}"
        ),
        kappa: Box::new(move |s| {
            ramp(s, 0.0, 6.0) / gentle + (1.0 / r - 1.0 / gentle) * ramp(s, from, 12.0)
        }),
        bank: Box::new(move |s| bank * ramp(s, from, 12.0)),
        len: 90.0,
    }
    };
    let at = make(1e9).first(wye, 1.6).unwrap_or(90.0);
    (make(at), gentle, at)
}

/// Two tracks of a wye from behind where their ties part (1.6 m apart), each rolled by
/// `bank` into its own turn.
fn parting_svg(bank: f64, label: &str) -> String {
    let px = 46.0;
    let mut s = String::from(r##"<svg viewBox="0 0 330 170" width="330" height="170">"##);
    for side in [-1.0, 1.0] {
        let _ = write!(
            s,
            r##"<g transform="translate({:.1} 110) rotate({:.1})"><rect x="{:.1}" y="0" width="{:.1}" height="6" fill="#7a5a3a" fill-opacity="0.8"/><rect x="{:.1}" y="-5" width="4" height="5" fill="#9aa3ad"/><rect x="{:.1}" y="-5" width="4" height="5" fill="#9aa3ad"/></g>"##,
            165.0 + side * 0.8 * px,
            side * bank,
            -0.65 * px,
            1.3 * px,
            -0.45 * px - 2.0,
            0.45 * px - 2.0
        );
    }
    let _ = write!(
        s,
        r##"<text x="165" y="20" text-anchor="middle" font-weight="bold">{label}</text><text x="165" y="160" text-anchor="middle" fill="#666">the two tracks 1.6 m apart, from behind</text></svg>"##
    );
    s
}

/// The cart from behind on a left turn: the track rolled by `bank`, the pull on the cart.
fn cross_section(r: f64, bank: f64, w: f64) -> String {
    let px = 46.0;
    let alpha = ideal_bank(r, V);
    let tilt = alpha - bank;
    let total = (1.0 + (V * V / r / G).powi(2)).sqrt();
    let (cx, cy) = (w / 2.0, 150.0);
    let mut s = String::new();
    let _ = write!(
        s,
        r##"<svg viewBox="0 0 {w} 250" width="{w}" height="250"><g transform="translate({cx} {cy}) rotate({rot})">"##,
        rot = -bank
    );
    // Tie, rails, wheels, tub, the cart's own down.
    let _ = write!(
        s,
        r##"<rect x="{}" y="0" width="{}" height="6" fill="#7a5a3a"/>"##,
        -0.65 * px,
        1.3 * px
    );
    for side in [-1.0, 1.0] {
        let _ = write!(
            s,
            r##"<rect x="{}" y="-5" width="4" height="5" fill="#9aa3ad"/><circle cx="{}" cy="-11" r="6" fill="#444c55"/>"##,
            side * 0.45 * px - 2.0,
            side * 0.45 * px
        );
    }
    let _ = write!(
        s,
        r##"<path d="M{} -52 L{} -52 L{} -16 L{} -16 Z" fill="#b5651d" stroke="#5c3310"/>"##,
        -0.62 * px,
        0.62 * px,
        0.5 * px,
        -0.5 * px
    );
    let _ = write!(
        s,
        r##"<line x1="0" y1="-30" x2="0" y2="46" stroke="#888" stroke-dasharray="4 3"/></g>"##
    );
    // The pull, from the tub's middle: down, tipped to the outside (the right) by alpha.
    let (bx, by) = {
        let b = bank.to_radians();
        (cx - 30.0 * b.sin(), cy - 30.0 * b.cos())
    };
    let len = 34.0 + 22.0 * total.min(5.5);
    let a = alpha.to_radians();
    let (ex, ey) = (bx + len * a.sin(), by + len * a.cos());
    let colour = if tilt.abs() < 3.0 {
        "#2e9e4f"
    } else if tilt.abs() < NO_LEAN {
        "#d08a00"
    } else {
        "#d03030"
    };
    let _ = write!(
        s,
        r##"<line x1="{bx:.1}" y1="{by:.1}" x2="{ex:.1}" y2="{ey:.1}" stroke="{colour}" stroke-width="4"/><circle cx="{ex:.1}" cy="{ey:.1}" r="5" fill="{colour}"/>"##
    );
    let ask = if tilt.abs() < 3.0 {
        "nothing to lean against".to_string()
    } else if tilt > 0.0 {
        format!("pulls {tilt:.0}° to the outside")
    } else {
        format!("pulls {:.0}° to the inside", -tilt)
    };
    let _ = write!(
        s,
        r##"<text x="{cx}" y="20" text-anchor="middle" font-weight="bold">{r:.0} m turn, banked {bank:.0}°</text><text x="{cx}" y="38" text-anchor="middle" fill="{colour}">{ask}</text><text x="{cx}" y="244" text-anchor="middle" fill="#666">the pull is {total:.1} g</text></svg>"##
    );
    s
}

/// Half turns from above, to scale.
fn half_turns_svg(radii: &[f64]) -> String {
    let px = 4.0;
    let mut s = String::new();
    let w: f64 = radii.iter().map(|r| 2.0 * r + 22.0).sum::<f64>() * px + 20.0;
    let h = (2.0 * 35.0 + 50.0) * px;
    let _ = write!(
        s,
        r##"<svg viewBox="0 0 {w} {h}" width="{w}" height="{h}">"##
    );
    let mut x0 = 10.0;
    for &r in radii {
        let piece = Piece::BankedSweeper {
            radius: r,
            angle: std::f64::consts::PI,
            bank: 0.5,
            bank_ease: 12.0,
        };
        let (samples, _) = Turtle::integrate(TurtleState::new(DVec3::ZERO, 0.0, 0.0), &piece);
        // The turn goes up the page first (−z), then left (−x): put its start bottom right.
        let ox = x0 + (2.0 * r + 8.0) * px;
        let oy = h - 30.0;
        let mut d = format!("M{ox:.1} {:.1} L{ox:.1} {oy:.1}", oy + 20.0);
        for smp in samples.iter().step_by(4) {
            let _ = write!(
                d,
                " L{:.1} {:.1}",
                ox + smp.frame.pos.x * px,
                oy + smp.frame.pos.z * px
            );
        }
        let end = samples.last().unwrap().frame.pos;
        let _ = write!(d, " L{:.1} {:.1}", ox + end.x * px, oy + end.z * px + 20.0);
        let _ = write!(
            s,
            r##"<path d="{d}" fill="none" stroke="#7a5a3a" stroke-width="{:.1}"/><path d="{d}" fill="none" stroke="#e8e0d0" stroke-width="{:.1}"/><text x="{:.1}" y="{:.1}" text-anchor="middle" font-weight="bold">{r:.0} m</text><text x="{:.1}" y="{:.1}" text-anchor="middle" fill="#666">{:.0} m of track</text>"##,
            1.3 * px,
            0.8 * px,
            ox - r * px,
            oy - (r + 12.0) * px - 16.0,
            ox - r * px,
            oy - (r + 12.0) * px,
            piece.len()
        );
        x0 += (2.0 * r + 22.0) * px;
    }
    // A hollow's median stay, for scale.
    let _ = write!(
        s,
        r##"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#8cc0e8" fill-opacity="0.25" stroke="#5a90c0" stroke-dasharray="5 4"/><text x="{:.1}" y="{:.1}" text-anchor="start" fill="#356">27 m: a line's median stay in a hollow</text><line x1="10" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#333" stroke-width="2"/><text x="10" y="{:.1}" fill="#333">10 m</text></svg>"##,
        13.5 * px + 14.0,
        13.5 * px + 14.0,
        13.5 * px,
        4.0,
        27.0 * px + 32.0,
        h - 6.0,
        10.0 + 10.0 * px,
        h - 6.0,
        h - 12.0
    );
    s
}

/// A switch from above, to scale: the leg and its mirror (a wye) or the straight (a turnout).
fn switch_svg(leg: &Leg, wye: bool, show: f64) -> String {
    let px = 11.0;
    let path = leg.path();
    let n = ((show / DS) as usize).min(path.len() - 1);
    let (w, h) = (show * px + 30.0, 26.0 * px);
    let mid = if wye { h / 2.0 } else { h - 4.0 * px };
    let line = |sign: f64, off: f64| {
        let mut d = String::new();
        for (i, (x, y)) in path[..=n].iter().enumerate().step_by(10) {
            // Offset sideways by `off` metres along the local normal (rails).
            let (nx, ny) = if i + 10 <= n {
                let (x1, y1) = path[i + 10];
                let l = (x1 - x).hypot(y1 - y).max(1e-9);
                (-(y1 - y) / l, (x1 - x) / l)
            } else {
                (0.0, 1.0)
            };
            let _ = write!(
                d,
                "{}{:.1} {:.1}",
                if i == 0 { "M" } else { " L" },
                15.0 + (x + nx * off) * px,
                mid - sign * (y + ny * off) * px
            );
        }
        d
    };
    let mut s = format!(r##"<svg viewBox="0 0 {w:.0} {h:.0}" width="{w:.0}" height="{h:.0}">"##);
    let straight = |off: f64| {
        format!(
            "M15 {:.1} L{:.1} {:.1}",
            mid - off * px,
            15.0 + show * px,
            mid - off * px
        )
    };
    let mut tracks: Vec<Box<dyn Fn(f64) -> String>> = vec![Box::new(|off| line(1.0, off))];
    if wye {
        tracks.push(Box::new(|off| line(-1.0, off)));
    } else {
        tracks.push(Box::new(straight));
    }
    for t in &tracks {
        let _ = write!(
            s,
            r##"<path d="{}" fill="none" stroke="#7a5a3a" stroke-opacity="0.75" stroke-width="{:.1}"/>"##,
            t(0.0),
            1.3 * px
        );
    }
    for t in &tracks {
        for off in [-0.45, 0.45] {
            let _ = write!(
                s,
                r##"<path d="{}" fill="none" stroke="#dfe5ea" stroke-width="1.6"/>"##,
                t(off)
            );
        }
    }
    for (sep, label, colour) in [(1.6, "ties part", "#d08a00"), (8.0, "8 m apart", "#2e9e4f")] {
        if let Some(at) = leg.first(wye, sep).filter(|at| *at <= show) {
            let x = 15.0 + path[(at / DS) as usize].0 * px;
            let _ = write!(
                s,
                r##"<line x1="{x:.1}" y1="6" x2="{x:.1}" y2="{:.1}" stroke="{colour}" stroke-dasharray="5 4"/><text x="{:.1}" y="16" fill="{colour}">{label}, {at:.0} m</text>"##,
                h - 6.0,
                x + 4.0
            );
        }
    }
    let _ = write!(
        s,
        r##"<line x1="15" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#333" stroke-width="2"/><text x="15" y="{:.1}" fill="#333">10 m (half a second at 20 m/s)</text></svg>"##,
        h - 4.0,
        15.0 + 10.0 * px,
        h - 4.0,
        h - 9.0
    );
    s
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args
        .iter()
        .position(|a| a == "--out")
        .and_then(|i| args.get(i + 1))
        .cloned()
        .unwrap_or_else(|| "screenshots/w2/turns".into());
    let mut md = String::new();
    let mut html = String::from(
        r##"<!doctype html><meta charset="utf-8"><title>W2: turns, banking and switches</title>
<style>body{font:15px/1.45 system-ui,sans-serif;max-width:1500px;margin:24px auto;padding:0 20px;color:#222;background:#faf8f4}
h1{font-size:24px}h2{margin-top:36px;border-top:2px solid #ccc;padding-top:14px}
table{border-collapse:collapse;margin:10px 0}td,th{border:1px solid #bbb;padding:3px 9px;text-align:right}th{background:#eee}
td:first-child,th:first-child{text-align:left}.row{display:flex;flex-wrap:wrap;gap:6px;align-items:flex-start}
.card{background:#fff;border:1px solid #ccc;padding:6px;margin:4px 0}.bad{color:#c22;font-weight:bold}.ok{color:#2e7d32}
svg text{font:13px system-ui,sans-serif}.scroll{overflow-x:auto}</style>
<h1>W2: turns, banking and switches. The facts for the grill</h1>
<p>Everything here is at <b>20 m/s on a grade of 6.5 degrees</b>, the speed and grade of the curves lap you rode. Made by <code>cargo run --release -p minecart_gen --example turns</code>.</p>
<h2>1. The words</h2>
<ul>
<li><b>Bank</b>: how far the track is rolled over, the outer rail higher than the inner one. Flat is 0°, a wall is 90°. The game's most today is 40°.</li>
<li><b>The pull</b>: in a turn the cart is pressed outwards as well as down. The line in each drawing is the direction the cart is pressed, and its length how hard (in g: 1 g is the cart standing still).</li>
<li><b>Balanced</b>: the bank at which the pull goes straight into the track's own floor (green). The cart sits as on a straight, only heavier. Nothing to lean against.</li>
<li><b>The pull past the bank</b> (the code's "tilt"): the angle between the pull and the track's own down (the dashed line). It is what you lean against. With no lean the cart lifts its inner wheels past 39°; with a full lean it goes over past 62°; the planner never asks for more than 50°.</li>
<li><b>Ease</b>: the length over which a turn tightens from straight to its radius (6 m today) and over which the bank rolls in (12 m on the lap).</li>
</ul>
"##,
    );

    // 1. Cross-sections: what you rode, and the same turns balanced; then tighter.
    html.push_str("<h2>2. The cart from behind, in a left turn</h2><p>Top row: what you rode on the lap (every turn banked 40°). The 35 m turn asked least of you, the 18 m turn most.</p><div class=row>");
    for r in [35.0, 25.0, 18.0] {
        let _ = write!(
            html,
            "<div class=card>{}</div>",
            cross_section(r, 40.0, 250.0)
        );
    }
    html.push_str("</div><p>The 18 m turn at other banks: flat (the cart goes over), as ridden, and balanced.</p><div class=row>");
    for bank in [0.0, 40.0, 55.0, ideal_bank(18.0, V)] {
        let _ = write!(
            html,
            "<div class=card>{}</div>",
            cross_section(18.0, bank, 250.0)
        );
    }
    html.push_str("</div><p>Tighter than you have ridden, 12 m and 8 m, at today's most (40°), at 60° and balanced.</p><div class=row>");
    for r in [12.0, 8.0] {
        for bank in [40.0, 60.0, ideal_bank(r, V)] {
            let _ = write!(
                html,
                "<div class=card>{}</div>",
                cross_section(r, bank, 250.0)
            );
        }
    }
    html.push_str("</div>");

    // 2. The table of turns.
    let radii = [35.0, 25.0, 18.0, 12.0, 8.0];
    let head = "| Radius | Banked | Balanced at | Sideways | Pressed down | Pull past the bank | Too slow, no lean | Too slow, full lean | Speed after a half turn | Rolls in at |\n|---|---|---|---|---|---|---|---|---|---|\n";
    md.push_str("## A banked half turn at 20 m/s on 6.5 degrees\n\n");
    md.push_str(head);
    html.push_str("<h2>3. In numbers</h2><p>\"Too slow\": a cart that brakes below this speed in the turn falls to the <i>inside</i>, because the bank is steeper than its speed holds up. Today's 40° was chosen so that this never happens without a lean (it is 39° where an unleaned cart starts to lift).</p><table><tr><th>Radius<th>Banked<th>Balanced at<th>Sideways<th>Pressed down<th>Pull past the bank<th>Falls inward below, no lean<th>Falls inward below, full lean out<th>Speed after a half turn<th>The bank rolls in at</tr>");
    for &r in &radii {
        let ideal = ideal_bank(r, V);
        for bank in [40.0, 55.0, 70.0, ideal] {
            if bank > ideal + 0.01 {
                continue;
            }
            let t = turn(r, bank);
            let slow = |v: f64| {
                if v <= 0.0 {
                    "never".to_string()
                } else {
                    format!("{v:.0} m/s")
                }
            };
            let balanced = (bank - ideal).abs() < 0.01;
            let _ = writeln!(
                md,
                "| {r:.0} m | {bank:.0}°{} | {:.0}° | {:.1} g | {:.1} g | {:.0}° | {} | {} | {:.1} m/s | {:.0}°/s |",
                if balanced { " (balanced)" } else { "" },
                t.ideal,
                t.side_g,
                t.load_g,
                t.tilt,
                slow(t.slow_no_lean),
                slow(t.slow_full_lean),
                t.v_out,
                t.roll_rate
            );
            let _ = write!(
                html,
                "<tr><td>{r:.0} m<td>{bank:.0}°{}<td>{:.0}°<td>{:.1} g<td>{:.1} g<td class={}>{:.0}°<td>{}<td>{}<td>{:.1} m/s<td>{:.0}°/s</tr>",
                if balanced { " (balanced)" } else { "" },
                t.ideal,
                t.side_g,
                t.load_g,
                if t.tilt > NO_LEAN { "bad" } else { "ok" },
                t.tilt,
                slow(t.slow_no_lean),
                slow(t.slow_full_lean),
                t.v_out,
                t.roll_rate
            );
        }
    }
    html.push_str("</table>");
    // A full turn passing under itself.
    md.push_str("\n## A full turn over itself\n\n| Radius | Falls in one turn | Clear of itself by 8 m |\n|---|---|---|\n");
    html.push_str("<p>A full turn passes under its own start. Two tracks need 8 m between them (the game's clearance):</p><table><tr><th>Radius<th>Falls in one full turn at 6.5°<th>At 8° (the band's steepest)</tr>");
    for &r in &radii {
        let fall = |deg: f64| (std::f64::consts::TAU * r + 6.0) * deg.to_radians().sin();
        let _ = writeln!(
            md,
            "| {r:.0} m | {:.1} m at 6.5°, {:.1} m at 8° | {} |",
            fall(6.5),
            fall(8.0),
            if fall(6.5) >= 8.0 { "yes" } else { "no" }
        );
        let _ = write!(
            html,
            "<tr><td>{r:.0} m<td class={}>{:.1} m<td class={}>{:.1} m</tr>",
            if fall(6.5) >= 8.0 { "ok" } else { "bad" },
            fall(6.5),
            if fall(8.0) >= 8.0 { "ok" } else { "bad" },
            fall(8.0)
        );
    }
    html.push_str("</table><h2>4. Half turns from above, to scale</h2><div class=scroll>");
    html.push_str(&half_turns_svg(&radii));
    html.push_str("</div>");

    // 3. Switches.
    html.push_str("<h2>5. A switch from above, to scale</h2><p>Brown is the bed of ties (1.3 m wide), the pale lines the rails. Two tracks share their ties until they are 1.6 m apart (\"ties part\"); in rock each has a tunnel of its own from about 8 m apart. A <b>wye</b> is a switch whose two ways both turn away; a <b>turnout</b> is one way straight on and one turning away.</p>");
    md.push_str("\n## A switch's legs at 20 m/s\n\n| Leg | Shape | Rails part | Ties part | 8 m apart | Rolled over where the ties part | Pull there if kept flat till then | Most pull along it | 90 degrees turned after |\n|---|---|---|---|---|---|---|---|---|\n");
    let mut table = String::from("<table><tr><th>Leg<th>Shape<th>Rails part<th>Ties part<th>8 m apart<th>Each track rolled over where the ties part<th>Pull there if kept flat till then<th>Most pull along the leg<th>90° turned after</tr>");
    let ridden = |r: f64| ideal_bank(r, V) - 25.0;
    let mut legs: Vec<(Leg, bool, f64)> = Vec::new();
    for wye in [true, false] {
        legs.push((fork_today(), wye, 60.0));
        for r in [35.0, 18.0] {
            legs.push((plain(r, ridden(r)), wye, 40.0));
        }
        for r in [35.0, 18.0, 12.0] {
            let (leg, _, _) = flat_first(r, ridden(r), wye, 30.0);
            legs.push((leg, wye, 60.0));
        }
    }
    for (leg, wye, show) in &legs {
        let shape = if *wye { "wye" } else { "turnout" };
        let m = |x: Option<f64>| x.map_or("not in 60 m".to_string(), |v| format!("{v:.0} m"));
        let ties = leg.first(*wye, 1.6);
        let at = ties.unwrap_or(leg.len);
        let flat = (V * V * (leg.kappa)(at) / G).atan().to_degrees();
        let rolled = (leg.bank)(at);
        let row = [
            leg.name.clone(),
            shape.to_string(),
            m(leg.first(*wye, 0.12)),
            m(ties),
            m(leg.first(*wye, 8.0)),
            format!("{rolled:.0}°"),
            format!("{flat:.0}°"),
            format!("{:.0}°", leg.peak_tilt()),
            m(leg.turned(90.0)),
        ];
        let _ = writeln!(md, "| {} |", row.join(" | "));
        table.push_str("<tr>");
        for (i, c) in row.iter().enumerate() {
            let bad = (i == 6 && flat > NO_LEAN) || (i == 7 && leg.peak_tilt() > NO_LEAN);
            let _ = write!(table, "<td{}>{c}", if bad { " class=bad" } else { "" });
        }
        table.push_str("</tr>");
        let _ = write!(
            html,
            "<div class=card><b>{}</b>, {shape}<div class=scroll>{}</div></div>",
            leg.name,
            switch_svg(leg, *wye, *show)
        );
    }
    table.push_str("</table>");
    html.push_str("<h2>6. The switch in numbers</h2><p>The banked legs are banked 25° short of balanced, the pull you rode on the 18 m turn. \"Flat until the ties part\" turns no tighter than a flat turn that pulls 30° (71 m at this speed) while the ties are shared, then tightens and banks together over 12 m.</p><div class=row>");
    let _ = write!(
        html,
        "<div class=card>{}</div><div class=card>{}</div><div class=card>{}</div></div>",
        parting_svg(0.0, "Flat until the ties part"),
        parting_svg(21.0, "35 m turns banked from the point: 21° each"),
        parting_svg(28.0, "18 m turns banked from the point: 28° each")
    );
    html.push_str(&table);

    print!("{md}");
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(format!("{out}/index.html"), html).unwrap();
    eprintln!("wrote {out}/index.html");
}
