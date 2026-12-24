//! Pictures of a yard lap or a mine as the game draws it, without a window: everything the game
//! puts on its track (`drawn.rs`: rails, ties, bed, timber, sets, lamps, switch stands, buffer
//! stops) and the rock, seen by the headless camera. For a pane that works while the user
//! sleeps. Nothing here is in the game.
//!
//! ```text
//! MINECART_SHOTS=shots.txt cargo test -p minecart pictures -- --nocapture
//! MINECART_RIDE=transitions cargo test -p minecart a_ride_in_pictures -- --nocapture
//! ```
//!
//! Only the small copy is written, `file-small.png`, 800 by 450: a pane pays for a picture by its
//! pixels (retro of `impl-yard-2`, item 5). `MINECART_SHOTS_LARGE=1` shoots at twice that and
//! writes the large one too, for a page made for the user.
//!
//! `shots.txt`: a line per picture, `file.png lap s right up ahead down [route]`: from `right`
//! and `up` metres off the rails at arc length `s`, looking at the rails `ahead` metres on and
//! `down` metres under them. An `s` of `#3+20` is 20 m past the start of station (or mark) 3.
//! All the lines of one file are of one lap; `mine:4` for a lap is the mine of seed 4. `route` (L, S, R): the way at the first switch
//! ahead whose track the eye follows. `MINECART_LOOK=pair` or `corbel` draws the changes of support
//! another way.
//!
//! A ride (`MINECART_RIDE`, a lap or `mine:<seed>`): a picture from where the player's camera
//! sits every `MINECART_RIDE_EVERY` metres (8) along every track that is drawn, and from the side
//! and from below wherever there is room to stand back. They go to
//! `screenshots/faults/ride/<name>/` (or under `MINECART_RIDE_OUT`) with a list, `index.tsv`:
//! file, arc length, view, place. `MINECART_RIDE_FROM` and `_TO` ride a part; `MINECART_RIDE_END`
//! is how far a mine is ridden (3000).

use glam::DVec3;
use minecart_gen::camera::Scene;
use minecart_gen::density::level_basis;
use minecart_gen::track::Segment;
use minecart_gen::yard;

use super::drawn::{Built, World};

/// How far round the eye the track and the rock are built, metres.
const NEAR: f64 = 75.0;

/// The size a picture is shot at: one a pane reads as it is, or for a page made for the user
/// (`MINECART_SHOTS_LARGE`) twice that, with the small copy beside it.
pub fn size() -> (usize, usize) {
    if std::env::var("MINECART_SHOTS_LARGE").is_ok() {
        (1600, 900)
    } else {
        (800, 450)
    }
}

/// The picture of `scene` from `right` and `up` metres off the rails of `on` at `s`, looking at
/// the rails `ahead` metres on and `down` metres under them.
fn eye_and_look(on: &Segment, s: f64, [right, up, ahead, down]: [f64; 4]) -> (DVec3, DVec3) {
    let f = on.eval(s);
    let (r, _) = level_basis(f.tangent);
    let eye = f.pos + r * right + DVec3::Y * up;
    let to = s + ahead;
    let to = if on.contains(to) {
        on.eval(to).pos
    } else {
        f.pos + f.tangent * ahead
    };
    (eye, (to - DVec3::Y * down - eye).normalize())
}

/// Writes a picture shot at [`size`]: its small copy, and for the user's page the large one
/// too. (Packed by the `image` crate: a tenth of the bytes of `replay::png`'s stored ones, and
/// a ride is thousands of pictures.)
pub fn write(path: &std::path::Path, px: &[[u8; 3]]) -> std::path::PathBuf {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    let save = |path: &std::path::Path, px: &[[u8; 3]], w: usize, h: usize| {
        let bytes: Vec<u8> = px.iter().flatten().copied().collect();
        image::RgbImage::from_raw(w as u32, h as u32, bytes)
            .expect("a picture of that size")
            .save(path)
            .unwrap();
    };
    let (w, h) = size();
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let small = path.with_file_name(format!("{stem}-small.png"));
    if std::env::var("MINECART_SHOTS_LARGE").is_ok() {
        save(path, px, w, h);
        let (less, sw, sh) = minecart_gen::replay::shrink(px, w, h, w / 2);
        save(&small, &less, sw, sh);
        path.to_path_buf()
    } else {
        save(&small, px, w, h);
        small
    }
}

/// (A path in a list is one from the repository's root.)
fn root() -> std::path::PathBuf {
    std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).to_path_buf()
}

#[test]
fn pictures() {
    let Ok(list) = std::env::var("MINECART_SHOTS") else {
        return;
    };
    let list = std::fs::read_to_string(list).expect("the list of shots");
    let shots: Vec<Vec<&str>> = list
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>())
        .filter(|l| l.len() >= 7)
        .collect();
    let mine = shots[0][1].starts_with("mine:");
    assert!(mine || yard::use_lap(shots[0][1]), "no lap {}", shots[0][1]);
    let place = |s: &str| -> f64 {
        let Some(rest) = s.strip_prefix('#') else {
            return s.parse().unwrap();
        };
        let lap = yard::lap();
        let (no, by) = rest.split_once('+').unwrap_or((rest, "0"));
        let (no, by): (usize, f64) = (no.parse().unwrap(), by.parse().unwrap());
        let from = lap.stations.iter().find(|st| st.no == no).map(|st| st.s0);
        let from = from.or_else(|| lap.marks.iter().find(|m| m.no == no).map(|m| m.s0));
        yard::LAP_START + from.expect("that number on the lap") + by
    };
    let number = |s: &str| s.parse::<f64>().unwrap();
    let last = shots.iter().map(|l| place(l[2])).fold(0.0, f64::max);
    let mut w = World::of(shots[0][1], last);
    for l in &shots {
        let t0 = std::time::Instant::now();
        let s = place(l[2]);
        w.focus(s, s);
        let w = &w;
        let mut built = Built::default();
        let on = w
            .track
            .drawn_segments()
            .filter(|g| g.contains(s))
            .find(|g| {
                l.get(7).is_none_or(|r| {
                    g.branch
                        .is_none_or(|b| format!("{:?}", b.route).starts_with(r))
                })
            })
            .expect("track there");
        let scene = built.scene(w, s - NEAR, s + NEAR).scene;
        let (eye, look) = eye_and_look(on, s, [3, 4, 5, 6].map(|i| number(l[i])));
        let px = scene.shoot(eye, look, size());
        let written = write(&root().join(l[0]), &px);
        println!(
            "{} in {:.1} s",
            written.file_name().unwrap().to_string_lossy(),
            t0.elapsed().as_secs_f64()
        );
    }
}

/// The player's camera: this far behind the cart and over the rails (`camera::CameraTuning`),
/// looking at the rails this far on.
const SEAT: [f64; 4] = [0.0, 2.0, 16.0, 0.0];
/// From the side and from below, wherever the eye is in the air and sees the rails: right, up,
/// ahead, down.
const SIDES: [[f64; 4]; 6] = [
    [9.0, 1.0, 0.0, 1.5],
    [-9.0, 1.0, 0.0, 1.5],
    [6.0, 0.5, 0.0, 1.5],
    [-6.0, 0.5, 0.0, 1.5],
    [5.0, 2.0, 0.0, 1.0],
    [-5.0, 2.0, 0.0, 1.0],
];
const UNDER: [[f64; 4]; 4] = [
    [8.0, -4.0, 0.0, 0.5],
    [-8.0, -4.0, 0.0, 0.5],
    [5.0, -3.0, 0.0, 0.5],
    [-5.0, -3.0, 0.0, 0.5],
];
/// A window of a ride: its scene serves the pictures of this much track.
const WINDOW: f64 = 96.0;
/// How far ahead of a ride's window the world is built.
const AHEAD: f64 = 200.0;

/// How much of a picture is a hole in the world (magenta: nothing there within reach) and how
/// much is rock seen from behind (red: the eye is in the rock, or the rock is open).
fn holes(px: &[[u8; 3]]) -> (f64, f64) {
    let n = px.len() as f64;
    let magenta = px.iter().filter(|p| **p == [255, 0, 255]).count() as f64;
    let red = (px.iter())
        .filter(|p| p[0] >= 90 && p[1] == 0 && p[2] == 0)
        .count() as f64;
    (magenta / n, red / n)
}

#[test]
fn a_ride_in_pictures() {
    let Ok(name) = std::env::var("MINECART_RIDE") else {
        return;
    };
    let var = |key: &str| std::env::var(key).ok().and_then(|v| v.parse::<f64>().ok());
    let every = var("MINECART_RIDE_EVERY").unwrap_or(8.0);
    let mut w = World::of(&name, var("MINECART_RIDE_END").unwrap_or(3000.0));
    let from = var("MINECART_RIDE_FROM").unwrap_or(w.from);
    let to = var("MINECART_RIDE_TO").unwrap_or(w.end);
    let out = std::env::var("MINECART_RIDE_OUT").map_or_else(
        |_| root().join("screenshots/faults/ride"),
        std::path::PathBuf::from,
    );
    let dir = out.join(name.replace(':', "-"));
    std::fs::create_dir_all(&dir).unwrap();
    let mut index = String::new();
    let t0 = std::time::Instant::now();
    let (mut count, mut built_in) = (0, 0.0);
    // Windows of arc length; every track that runs through one is ridden in it.
    let mut a = (from / WINDOW).floor() * WINDOW;
    while a < to {
        let b = a + WINDOW;
        // (The fog hides what is 200 m off; nearer than that an unbuilt tunnel would show.)
        let t1 = std::time::Instant::now();
        // (The rock the game has while the cart is in this window, built anew for each.)
        w.focus(a, b);
        let w = &w;
        let mut segs: Vec<&Segment> = w.track.drawn_segments().collect();
        segs.sort_by(|a, b| a.s_start().total_cmp(&b.s_start()));
        let scene = Built::default().scene(w, a - NEAR, b + AHEAD).scene;
        built_in += t1.elapsed().as_secs_f64();
        let seen = |eye: DVec3, at: DVec3| {
            !w.field.solid_at(eye)
                && w.field.density(eye) < -0.3
                && w.field.wall_hit(eye, at - eye, eye.distance(at)).is_none()
        };
        for seg in segs.iter().filter(|g| g.s_end() > a && g.s_start() < b) {
            let mut k = (a.max(from).max(seg.s_start()) / every).ceil();
            while k * every < b.min(to).min(seg.s_end()) {
                let s = k * every;
                k += 1.0;
                let mut views: Vec<(&str, [f64; 4])> = vec![("seat", SEAT)];
                if (k as i64) % 2 == 0 {
                    let f = seg.eval(s);
                    let pick = |list: &[[f64; 4]]| {
                        list.iter().copied().find(|v| {
                            let (eye, _) = eye_and_look(seg, s, *v);
                            seen(eye, f.pos - DVec3::Y * v[3])
                        })
                    };
                    views.extend(pick(&SIDES).map(|v| ("side", v)));
                    views.extend(pick(&UNDER).map(|v| ("under", v)));
                }
                for (view, v) in views {
                    let (eye, look) = eye_and_look(seg, s, v);
                    let px = shoot(&scene, eye, look);
                    let way = seg
                        .branch
                        .map_or(String::new(), |b| format!("{:?}", b.route)[..1].to_string());
                    let file = format!("{:05.0}{way}-{:03x}-{view}.png", s, seg.id.0 % 4096);
                    let written = write(&dir.join(&file), &px);
                    let (magenta, red) = holes(&px);
                    index += &format!(
                        "{}\t{s:.0}\t{view}\t{:.3}\t{:.3}\t{}\n",
                        written.file_name().unwrap().to_string_lossy(),
                        magenta,
                        red,
                        w.place(seg, s)
                    );
                    count += 1;
                }
            }
        }
        std::fs::write(dir.join("index.tsv"), &index).unwrap();
        println!(
            "{name}: to {b:.0} m, {count} pictures, {:.0} s ({built_in:.0} s of it building)",
            t0.elapsed().as_secs_f64()
        );
        a = b;
    }
}

fn shoot(scene: &Scene, eye: DVec3, look: DVec3) -> Vec<[u8; 3]> {
    scene.shoot(eye, look, size())
}
