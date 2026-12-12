pub mod camera;
pub mod cart;
pub mod cart_model;
pub mod derail;
pub mod devtools;
pub mod gizmos;
pub mod hud;
pub mod input;
pub mod lighting;
pub mod menus;
pub mod meshes;
pub mod run;
pub mod track;
pub mod tuning;
pub mod world;

use bevy::prelude::*;

/// Fixed simulation rate (SPEC §4.1).
pub const FIXED_HZ: f64 = 120.0;

/// All game plugins, in dependency order.
pub struct GamePlugins;

impl Plugin for GamePlugins {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            world::WorldPlugin,
            input::InputPlugin,
            track::TrackPlugin,
            cart::CartPlugin,
            derail::DerailPlugin,
            camera::CameraPlugin,
            lighting::LightingPlugin,
            hud::HudPlugin,
            run::RunPlugin,
            menus::MenusPlugin,
            gizmos::GizmoPlugin,
            tuning::TuningPlugin,
            devtools::DevToolsPlugin,
        ));
    }
}
