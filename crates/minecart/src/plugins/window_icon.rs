//! The game window's icon (user, 2026-12-17, grilled): the plank-sided cart from
//! `assets/icon`, the same as the exe's, the macOS app's and the site's favicon. Set once the
//! winit window exists. The title bar gets the simplified 32 px drawing; on Windows the taskbar
//! gets the full 256 px one. macOS ignores window icons (the Dock uses the app's `.icns`).

use bevy::ecs::system::NonSendMarker;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy::winit::WINIT_WINDOWS;
use winit::window::Icon;

const SMALL_PNG: &[u8] = include_bytes!("../../../../assets/icon/icon-32.png");
#[cfg(target_os = "windows")]
const LARGE_PNG: &[u8] = include_bytes!("../../../../assets/icon/icon-256.png");

pub struct WindowIconPlugin;

impl Plugin for WindowIconPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            set_window_icon.run_if(not(resource_exists::<IconSet>)),
        );
    }
}

/// Present once the icon has been set (or could not be), so the system stops running.
#[derive(Resource)]
struct IconSet;

fn set_window_icon(
    mut commands: Commands,
    window: Query<Entity, With<PrimaryWindow>>,
    // WINIT_WINDOWS is thread-local to the main thread.
    _main_thread: NonSendMarker,
) {
    let Ok(entity) = window.single() else {
        return;
    };
    let set = WINIT_WINDOWS.with_borrow(|winit_windows| {
        let Some(winit_window) = winit_windows.get_window(entity) else {
            return false;
        };
        winit_window.set_window_icon(decode(SMALL_PNG));
        #[cfg(target_os = "windows")]
        {
            use winit::platform::windows::WindowExtWindows;
            winit_window.set_taskbar_icon(decode(LARGE_PNG));
        }
        true
    });
    if set {
        commands.insert_resource(IconSet);
    }
}

fn decode(png: &[u8]) -> Option<Icon> {
    let rgba = image::load_from_memory_with_format(png, image::ImageFormat::Png)
        .ok()?
        .into_rgba8();
    let (w, h) = rgba.dimensions();
    Icon::from_rgba(rgba.into_raw(), w, h).ok()
}
