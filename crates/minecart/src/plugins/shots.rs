//! Screenshot saving shared by the tester notes and the dev tools (RETRO "impl-r9" item 2). A 4K
//! frame is 3840×2160 and reads into a pane's context at 250k–420k characters; a 1280-wide copy
//! reads at a fraction of that and shows the same thing. Every shot is saved at full size with a
//! `-small` copy beside it, or as the small copy alone, and the PNGs are encoded off the main
//! thread (Bevy's `save_to_disk` encodes on it, which is a visible stall during slow-mo).

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::tasks::IoTaskPool;
use image::imageops::FilterType;
use image::DynamicImage;

/// Width of the small copy; the height keeps the aspect ratio.
pub const SMALL_WIDTH: u32 = 1280;

/// `note-01.png` → `note-01-small.png`.
pub fn small_name(name: &str) -> String {
    match name.rsplit_once('.') {
        Some((stem, ext)) => format!("{stem}-small.{ext}"),
        None => format!("{name}-small"),
    }
}

/// `dir/name.png` → `dir/name-small.png`.
pub fn small_path(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    path.with_file_name(small_name(&name))
}

/// Shoot the primary window: the full frame to `full` (if given) and the small copy to `small`
/// (if given). Returns at once; the files appear a moment later.
pub fn take(commands: &mut Commands, full: Option<PathBuf>, small: Option<PathBuf>) {
    let shot = match crate::no_screen::picture() {
        Some(image) => Screenshot::image(image),
        None => Screenshot::primary_window(),
    };
    commands
        .spawn(shot)
        .observe(save_full_and_small(full, small));
}

/// Shoot the primary window to `path` and `path-small` (the usual pair).
pub fn take_pair(commands: &mut Commands, path: &Path) {
    take(commands, Some(path.to_path_buf()), Some(small_path(path)));
}

/// The observer behind [`take`]: converts the captured image on the main thread (cheap) and
/// hands the encoding to the IO task pool.
pub fn save_full_and_small(
    full: Option<PathBuf>,
    small: Option<PathBuf>,
) -> impl FnMut(On<ScreenshotCaptured>) {
    move |captured| {
        let img = match captured.image.clone().try_into_dynamic() {
            Ok(img) => img,
            Err(e) => {
                error!("screenshot: cannot convert the captured image: {e}");
                return;
            }
        };
        let (full, small) = (full.clone(), small.clone());
        IoTaskPool::get()
            .spawn(async move { encode_and_save(img, full.as_deref(), small.as_deref()) })
            .detach();
    }
}

/// Drop the alpha channel (it carries brightness under HDR), write the full frame, then the
/// small copy. Pure, so it is unit-tested without a window.
pub fn encode_and_save(img: DynamicImage, full: Option<&Path>, small: Option<&Path>) {
    let rgb = DynamicImage::ImageRgb8(img.to_rgb8());
    if let Some(path) = full {
        match rgb.save(path) {
            Ok(()) => info!("screenshot saved to {}", path.display()),
            Err(e) => error!("screenshot: cannot save {}: {e}", path.display()),
        }
    }
    if let Some(path) = small {
        let small_img = shrink(&rgb);
        match small_img.save(path) {
            Ok(()) => info!(
                "screenshot saved to {} ({}×{})",
                path.display(),
                small_img.width(),
                small_img.height()
            ),
            Err(e) => error!("screenshot: cannot save {}: {e}", path.display()),
        }
    }
}

/// The small copy: [`SMALL_WIDTH`] wide, same aspect; a frame already that small is copied as is.
pub fn shrink(img: &DynamicImage) -> DynamicImage {
    if img.width() <= SMALL_WIDTH {
        return img.clone();
    }
    let h = (u64::from(img.height()) * u64::from(SMALL_WIDTH) / u64::from(img.width())).max(1);
    img.resize_exact(SMALL_WIDTH, h as u32, FilterType::Triangle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_names_sit_beside_the_full_ones() {
        assert_eq!(small_name("note-01.png"), "note-01-small.png");
        assert_eq!(small_name("shot-003.png"), "shot-003-small.png");
        assert_eq!(small_name("noext"), "noext-small");
        assert_eq!(
            small_path(Path::new("a/b/shot-001.png")),
            PathBuf::from("a/b/shot-001-small.png")
        );
    }

    #[test]
    fn shrink_keeps_the_aspect_and_leaves_small_frames_alone() {
        let big = DynamicImage::new_rgb8(3840, 2160);
        let s = shrink(&big);
        assert_eq!((s.width(), s.height()), (1280, 720));
        let odd = DynamicImage::new_rgb8(1920, 1200);
        let s = shrink(&odd);
        assert_eq!((s.width(), s.height()), (1280, 800));
        let small = DynamicImage::new_rgb8(960, 540);
        let s = shrink(&small);
        assert_eq!((s.width(), s.height()), (960, 540));
    }

    #[test]
    fn encode_writes_both_files() {
        let dir = std::env::temp_dir().join(format!("minecart-shots-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let full = dir.join("shot-001.png");
        let small = small_path(&full);
        let mut img = image::RgbaImage::new(2560, 1440);
        img.put_pixel(10, 10, image::Rgba([255, 0, 0, 255]));
        encode_and_save(DynamicImage::ImageRgba8(img), Some(&full), Some(&small));
        let back = image::open(&small).unwrap();
        assert_eq!((back.width(), back.height()), (1280, 720));
        assert!(image::open(&full).unwrap().width() == 2560);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
