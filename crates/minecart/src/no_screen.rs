//! The game without a window (`--no-screen`, `detail-cost`, a measurement): the camera draws into
//! a picture in memory as large as the window would be. For a machine that has a graphics card
//! and no screen.

use std::sync::OnceLock;
use std::time::Duration;

use bevy::app::ScheduleRunnerPlugin;

use bevy::camera::{RenderTarget, ShadowLodOrigin};
use bevy::prelude::*;
use bevy::render::render_resource::{PollType, TextureFormat};
use bevy::render::renderer::RenderDevice;
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::window::PrimaryWindow;

use crate::plugins::camera::ChaseCamera;

static PICTURE: OnceLock<Handle<Image>> = OnceLock::new();

/// What is drawn into, if there is no window.
pub fn picture() -> Option<Handle<Image>> {
    PICTURE.get().cloned()
}

pub struct NoScreenPlugin;

impl Plugin for NoScreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
            .add_systems(PostStartup, draw_into_memory);
        // With no screen to wait for, pictures would be ordered faster than the card draws them:
        // each is waited for.
        app.sub_app_mut(RenderApp)
            .add_systems(Render, wait.in_set(RenderSystems::Cleanup));
    }
}

fn draw_into_memory(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<Entity, With<ChaseCamera>>,
) {
    let (w, h) = (window.physical_width(), window.physical_height());
    let image = Image::new_target_texture(w, h, TextureFormat::Rgba8UnormSrgb, None);
    let image = images.add(image);
    let _ = PICTURE.set(image.clone());
    commands
        .entity(*camera)
        .insert((RenderTarget::Image(image.into()), ShadowLodOrigin));
    info!("no screen: {w} x {h} into memory");
}

fn wait(device: Res<RenderDevice>) {
    let _ = device.poll(PollType::wait_indefinitely());
}
