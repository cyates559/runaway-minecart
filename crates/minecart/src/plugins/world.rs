//! The f64 → f32 boundary. Generation and simulation work in f64 world coordinates; everything
//! rendered is expressed relative to [`WorldOffset`], which R9's floating origin will move.

use bevy::prelude::*;
use glam::DVec3;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldOffset>().init_resource::<Paused>();
    }
}

/// Render origin in generation coordinates (SPEC §6.4). Zero until R9.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct WorldOffset(pub DVec3);

impl WorldOffset {
    /// Convert a generation-space point to render space.
    pub fn render(&self, p: DVec3) -> Vec3 {
        (p - self.0).as_vec3()
    }
}

/// Esc / Start freezes the simulation (the visuals keep drawing).
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct Paused(pub bool);
