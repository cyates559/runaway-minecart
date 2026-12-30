//! How the desktop looks: the colours of the website's windows (`site/index.html`), the letters,
//! our own icons, and the pieces a window is put together from. All sizes are the desktop's own
//! pixels, [`HEIGHT`] of them from top to bottom; `UiScale` makes them the screen's.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// The desktop is this high, whatever the screen: large letters, to be read from a sofa.
pub const HEIGHT: f32 = 600.0;
/// And at least this wide, on a narrow window.
const WIDTH_MIN: f32 = 800.0;
/// The taskbar.
pub const BAR: f32 = 32.0;

/// What `UiScale` has to be in a window of this size (logical pixels).
pub fn scale(window: Vec2) -> f32 {
    (window.y / HEIGHT).min(window.x / WIDTH_MIN).max(0.3)
}

pub const FACE: Color = hex(0xece9d8);
pub const INK: Color = Color::BLACK;
pub const PALE: Color = hex(0x6b6858);
pub const HEADING: Color = hex(0x1c3f94);
pub const GROUP: Color = hex(0x0046d5);
/// Behind the chosen line of a list.
pub const PICKED: Color = hex(0x316ac5);
/// Round whatever the focus is on.
pub const GLOW: Color = hex(0xffa81f);

pub const fn hex(rgb: u32) -> Color {
    Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

/// A gradient from top to bottom: colours, each with its place in percent.
pub fn down(stops: &[(u32, f32)]) -> BackgroundGradient {
    linear(LinearGradient::TO_BOTTOM, stops)
}

pub fn across(stops: &[(u32, f32)]) -> BackgroundGradient {
    linear(LinearGradient::TO_RIGHT, stops)
}

fn linear(angle: f32, stops: &[(u32, f32)]) -> BackgroundGradient {
    let stops = stops.iter().map(|(c, at)| ColorStop::percent(hex(*c), *at));
    LinearGradient::new(angle, stops.collect())
        .in_color_space(InterpolationColorSpace::Srgba)
        .into()
}

pub fn title_bar(front: bool) -> BackgroundGradient {
    if front {
        down(&[
            (0x0997ff, 0.0),
            (0x0053ee, 8.0),
            (0x0050ee, 40.0),
            (0x0066ff, 88.0),
            (0x0066ff, 93.0),
            (0x003dd7, 97.0),
            (0x003dd7, 100.0),
        ])
    } else {
        down(&[
            (0x9db4ec, 0.0),
            (0x7a96df, 10.0),
            (0x7b98e2, 60.0),
            (0x86a2ea, 92.0),
            (0x6d88cf, 100.0),
        ])
    }
}

pub fn frame(front: bool) -> Color {
    if front {
        hex(0x0831d9)
    } else {
        hex(0x7a93dc)
    }
}

/// A push button, lit while the focus is on it.
pub fn push(lit: bool) -> BackgroundGradient {
    if lit {
        down(&[(0xfffdf5, 0.0), (0xfff1cf, 80.0), (0xf7dca0, 100.0)])
    } else {
        down(&[(0xffffff, 0.0), (0xecebe6, 86.0), (0xd6d0c5, 100.0)])
    }
}

pub fn taskbar() -> BackgroundGradient {
    down(&[
        (0x1f2f86, 0.0),
        (0x3165c4, 3.0),
        (0x4490e6, 10.0),
        (0x2b71e0, 15.0),
        (0x235bd6, 20.0),
        (0x2157d6, 38.0),
        (0x2562df, 86.0),
        (0x1d4ec0, 95.0),
        (0x1941a5, 100.0),
    ])
}

pub fn tray() -> BackgroundGradient {
    down(&[
        (0x0c59b9, 0.0),
        (0x139ee9, 6.0),
        (0x18b5f2, 10.0),
        (0x1290e8, 19.0),
        (0x0d8dea, 63.0),
        (0x0f9eed, 88.0),
        (0x095bc9, 100.0),
    ])
}

pub fn start_button(lit: bool) -> BackgroundGradient {
    if lit {
        down(&[
            (0x2c6e25, 0.0),
            (0x2f8a28, 30.0),
            (0x2a7a24, 60.0),
            (0x378f30, 100.0),
        ])
    } else {
        down(&[
            (0x8fd884, 0.0),
            (0x4fb043, 14.0),
            (0x3c9a33, 45.0),
            (0x2f8a28, 60.0),
            (0x3e9c38, 88.0),
            (0x2a7a24, 100.0),
        ])
    }
}

pub fn task_button(front: bool) -> BackgroundGradient {
    if front {
        down(&[(0x1a4bb0, 0.0), (0x1e52b7, 20.0), (0x245fcb, 100.0)])
    } else {
        down(&[(0x5b9bff, 0.0), (0x3c81f3, 18.0), (0x3a7cec, 100.0)])
    }
}

pub fn shadow(blur: f32) -> BoxShadow {
    BoxShadow::new(
        Color::srgba(0.0, 0.0, 0.0, 0.45),
        px(2),
        px(4),
        px(0),
        px(blur),
    )
}

/// The icons of `assets/xp/icons.svg`, in its order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    CartSmall,
    Pad,
    About,
    Monitor,
    Dial,
    Sliders,
    Guides,
    LookRound,
    Again,
    Quit,
    Lamp,
    Close,
    Minimise,
    Left,
    Down,
    Cart,
    NewSeed,
    Go,
    Right,
    Tick,
}

const SHEET: &[u8] = include_bytes!("../../../../../assets/xp/icons.png");
const CELL: u32 = 128;
const COLUMNS: u32 = 8;
/// The sheet and four halvings of it: cells of 128 down to 8.
const MIPS: u32 = 5;

/// Which letters a text is set in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Text,
    Bold,
    Title,
    Start,
}

/// The letters and the icons, loaded when the desktop first opens.
#[derive(Resource)]
pub struct Look {
    faces: [Handle<Font>; 4],
    sheet: Handle<Image>,
}

/// The machine's own letters, in the order of the website's style sheet; none come with the
/// game. Where a system has none of these, the engine's own stand in.
fn system_font(face: Face) -> Option<Vec<u8>> {
    const DIRS: [&str; 5] = [
        "C:/Windows/Fonts",
        "/System/Library/Fonts/Supplemental",
        "/usr/share/fonts/truetype/dejavu",
        "/usr/share/fonts/TTF",
        "/usr/share/fonts/dejavu-sans-fonts",
    ];
    let names: &[&str] = match face {
        Face::Text => &["tahoma.ttf", "Tahoma.ttf", "DejaVuSans.ttf"],
        Face::Bold => &["tahomabd.ttf", "Tahoma Bold.ttf", "DejaVuSans-Bold.ttf"],
        Face::Title => &[
            "trebucbd.ttf",
            "Trebuchet MS Bold.ttf",
            "DejaVuSans-Bold.ttf",
        ],
        Face::Start => &[
            "trebucbi.ttf",
            "Trebuchet MS Bold Italic.ttf",
            "DejaVuSans-BoldOblique.ttf",
            "DejaVuSans-Bold.ttf",
        ],
    };
    let files = DIRS
        .iter()
        .flat_map(|d| names.iter().map(move |n| format!("{d}/{n}")));
    files.filter_map(|f| std::fs::read(f).ok()).next()
}

/// The sheet with its smaller copies, so that a 16 px icon on a small window is not ragged.
fn sheet() -> Image {
    let base = image::load_from_memory_with_format(SHEET, image::ImageFormat::Png)
        .expect("the icon sheet is a png")
        .into_rgba8();
    let (w, h) = base.dimensions();
    let mut data = base.as_raw().clone();
    let mut last = base;
    for _ in 1..MIPS {
        last = halved(&last);
        data.extend_from_slice(last.as_raw());
    }
    let mut image = Image::new_uninit(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = MIPS;
    image.data = Some(data);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::linear());
    image
}

/// Half the size, each pixel the mean of four, weighted by how solid they are (a clear pixel
/// has no colour to give).
fn halved(img: &image::RgbaImage) -> image::RgbaImage {
    image::RgbaImage::from_fn(img.width() / 2, img.height() / 2, |x, y| {
        let mut sum = [0u32; 4];
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let p = img.get_pixel(2 * x + dx, 2 * y + dy).0.map(u32::from);
            for (s, v) in sum.iter_mut().zip(p).take(3) {
                *s += v * p[3];
            }
            sum[3] += p[3];
        }
        let solid = sum[3].max(1);
        image::Rgba([
            (sum[0] / solid) as u8,
            (sum[1] / solid) as u8,
            (sum[2] / solid) as u8,
            (sum[3] / 4) as u8,
        ])
    })
}

impl Look {
    pub fn load(fonts: &mut Assets<Font>, images: &mut Assets<Image>) -> Self {
        let faces =
            [Face::Text, Face::Bold, Face::Title, Face::Start].map(|f| match system_font(f) {
                Some(bytes) => fonts.add(Font::from_bytes(bytes)),
                None => {
                    info!("no system letters for {f:?}: the engine's own");
                    Handle::default()
                }
            });
        Self {
            faces,
            sheet: images.add(sheet()),
        }
    }

    pub fn font(&self, face: Face) -> FontSource {
        self.faces[face as usize].clone().into()
    }

    pub fn text(
        &self,
        face: Face,
        size: f32,
        colour: Color,
        text: impl Into<String>,
    ) -> impl Bundle {
        (
            Text::new(text),
            TextFont {
                font: self.font(face),
                font_size: FontSize::Px(size),
                ..default()
            },
            TextColor(colour),
            TextLayout::no_wrap(),
        )
    }

    pub fn icon(&self, icon: Icon, size: f32) -> impl Bundle {
        let n = icon as u32;
        let corner = UVec2::new(n % COLUMNS, n / COLUMNS) * CELL;
        (
            Node {
                width: px(size),
                height: px(size),
                flex_shrink: 0.0,
                ..default()
            },
            ImageNode {
                image: self.sheet.clone(),
                rect: Some(Rect::from_corners(
                    corner.as_vec2(),
                    (corner + CELL).as_vec2(),
                )),
                ..default()
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sheet_holds_every_icon_and_its_smaller_copies() {
        let base = image::load_from_memory_with_format(SHEET, image::ImageFormat::Png)
            .unwrap()
            .into_rgba8();
        assert_eq!(base.width(), CELL * COLUMNS);
        for n in 0..=Icon::Tick as u32 {
            let (x, y) = (n % COLUMNS * CELL, n / COLUMNS * CELL);
            assert!(y + CELL <= base.height(), "icon {n} is off the sheet");
            let solid = (0..CELL * CELL)
                .filter(|i| base.get_pixel(x + i % CELL, y + i / CELL).0[3] > 128)
                .count();
            assert!(solid > 300, "icon {n} is empty: run scripts/xp-icons.ps1");
        }
        let bytes: u32 = (0..MIPS)
            .map(|m| (base.width() >> m) * (base.height() >> m) * 4)
            .sum();
        assert_eq!(sheet().data.unwrap().len() as u32, bytes);
    }

    #[test]
    fn the_desktop_fits_the_window() {
        assert_eq!(scale(Vec2::new(1066.0, 600.0)), 1.0);
        assert_eq!(scale(Vec2::new(3840.0, 2160.0)), 3.6);
        assert_eq!(scale(Vec2::new(400.0, 600.0)), 0.5, "narrow");
    }
}
