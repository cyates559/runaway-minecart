//! How speckled pictures of the game are (round `mine-2`, pane `mine-far-rock`): a dot is a pixel
//! that is lighter than all four of its neighbours, or darker than all four, by a few steps of
//! 255. Where the engine changes one size of rock for the next by leaving out every other
//! pixel, a quarter of a picture is dots; plain rock has hardly any.
//!
//! ```text
//! cargo run -p minecart --example speckle -- [--steps 6] [--marked <dir>] <picture.png> ...
//! ```
//!
//! Prints the share of dots of every picture; with `--marked` writes a copy of each with its
//! dots in red. Give it full pictures: the small copies have the dots averaged away.

use std::path::{Path, PathBuf};

use image::{GrayImage, Rgb, RgbImage};

/// The dots of a picture.
fn dots(img: &GrayImage, steps: i32) -> Vec<(u32, u32)> {
    let (w, h) = img.dimensions();
    let at = |x: u32, y: u32| img.get_pixel(x, y).0[0] as i32;
    let mut out = Vec::new();
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let own = at(x, y);
            let by = [at(x - 1, y), at(x + 1, y), at(x, y - 1), at(x, y + 1)].map(|v| own - v);
            if by.iter().all(|d| *d >= steps) || by.iter().all(|d| *d <= -steps) {
                out.push((x, y));
            }
        }
    }
    out
}

/// What is said of one picture.
fn tell(path: &Path, steps: i32, marked: Option<&Path>) -> String {
    let img = match image::open(path) {
        Ok(img) => img,
        Err(e) => return format!("{}: {e}", path.display()),
    };
    let found = dots(&img.to_luma8(), steps);
    if let (Some(dir), Some(name)) = (marked, path.file_name()) {
        let mut out: RgbImage = img.to_rgb8();
        for (x, y) in &found {
            out.put_pixel(*x, *y, Rgb([255, 0, 0]));
        }
        if let Err(e) = out.save(dir.join(name)) {
            return format!("{}: {e}", path.display());
        }
    }
    let of = (img.width() * img.height()) as f64;
    let share = 100.0 * found.len() as f64 / of;
    format!("{share:6.2} % dots  {}", path.display())
}

fn main() {
    let (mut steps, mut marked, mut files) = (6, None, Vec::<PathBuf>::new());
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--steps" => steps = args.next().and_then(|v| v.parse().ok()).expect("a number"),
            "--marked" => marked = args.next().map(PathBuf::from),
            _ => files.push(a.into()),
        }
    }
    let marked = marked.as_deref();
    // (Each on a thread of its own: a 4K picture takes a good second in a dev build.)
    let told: Vec<String> = std::thread::scope(|s| {
        let all: Vec<_> = (files.iter())
            .map(|f| s.spawn(move || tell(f, steps, marked)))
            .collect();
        all.into_iter().map(|t| t.join().unwrap()).collect()
    });
    told.iter().for_each(|t| println!("{t}"));
}
