pub mod balance;
pub mod ballast;
pub mod bed_edge;
pub mod blend;
pub mod camera;
pub mod cart;
pub mod cart_model;
pub mod christmas;
pub mod derail;
pub mod devtools;
pub mod digging;
pub mod display;
pub mod endless;
pub mod fly;
pub mod frames;
pub mod gizmos;
pub mod hazard_dress;
pub mod hud;
pub mod in_way;
pub mod input;
pub mod lighting;
pub mod menus;
pub mod meshes;
pub mod packed;
pub mod place;
pub mod ride_cam;
pub mod run;
pub mod runaway;
pub mod seed_entry;
pub mod shots;
pub mod sparks;
pub mod terrain;
pub mod tester_notes;
pub mod timber;
pub mod track;
pub mod tuning;
pub mod views;
pub mod window_icon;
pub mod world;
pub mod xp;

#[cfg(test)]
mod ahead_tests;
#[cfg(test)]
mod drawn;
#[cfg(test)]
mod faults;
#[cfg(test)]
mod obstacles_tests;
#[cfg(test)]
mod pictures;
#[cfg(test)]
mod realism_tests;
#[cfg(test)]
mod transitions_tests;
#[cfg(test)]
mod wheels_tests;

use bevy::prelude::*;

/// Fixed simulation rate (SPEC §4.1).
pub const FIXED_HZ: f64 = 120.0;

/// All game plugins, in dependency order.
pub struct GamePlugins;

impl Plugin for GamePlugins {
    fn build(&self, app: &mut App) {
        let no_egui = app
            .world()
            .get_resource::<crate::CliOptions>()
            .is_some_and(|c| c.no_egui);
        if !no_egui {
            app.add_plugins(tuning::TuningPlugin);
        }
        app.add_plugins((
            world::WorldPlugin,
            input::InputPlugin,
            track::TrackPlugin,
            terrain::TerrainPlugin,
            christmas::ChristmasPlugin,
            cart::CartPlugin,
            derail::DerailPlugin,
            runaway::RunawayPlugin,
        ));
        app.add_plugins((
            camera::CameraPlugin,
            lighting::LightingPlugin,
            hud::HudPlugin,
            display::DisplayPlugin,
            window_icon::WindowIconPlugin,
            balance::BalancePlugin,
            menus::MenusPlugin,
            xp::XpPlugin,
            tester_notes::TesterNotesPlugin,
            sparks::SparksPlugin,
            gizmos::GizmoPlugin,
            devtools::DevToolsPlugin,
            blend::BlendPlugin,
            (place::PlacePlugin, endless::EndlessPlugin),
            (views::ViewsPlugin, digging::DiggingPlugin),
        ));
    }
}
