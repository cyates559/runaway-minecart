//! R1 lighting: a lantern spot light on the cart, dim ambient, and plain grey distance fog so
//! the end of the generated track never pops into view (SPEC R1; per-biome fog arrives in R11).

use bevy::prelude::*;

use super::cart::CartBody;

pub struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.8, 0.85, 1.0),
            brightness: 120.0,
            ..default()
        })
        .add_systems(PostStartup, spawn_lights);
    }
}

/// Fog colour: close to the lit-wall grey so the horizon fades rather than greys out.
pub const FOG_COLOR: Color = Color::srgb(0.11, 0.11, 0.125);
/// Fog visibility range, metres. Must stay well under `track::AHEAD` so the generation horizon
/// is hidden; from R6 the planner also treats this as the line-of-sight budget (SPEC §7.1).
pub const FOG_VIS_RANGE: f32 = 180.0;

fn spawn_lights(mut commands: Commands, cart: Single<Entity, With<CartBody>>) {
    // Cart lantern: the primary light (SPEC §9), parented to the cart, pointing ahead and down.
    commands.entity(*cart).with_children(|p| {
        p.spawn((
            Name::new("Lantern light"),
            SpotLight {
                color: Color::srgb(1.0, 0.9, 0.7),
                intensity: 6_000_000.0,
                range: 140.0,
                radius: 0.05,
                shadow_maps_enabled: true,
                inner_angle: 0.55,
                outer_angle: 0.95,
                ..default()
            },
            Transform::from_xyz(0.0, 1.15, -0.75).looking_to(Vec3::new(0.0, -0.15, -1.0), Vec3::Y),
        ));
        // Soft fill from above the cart so the tub itself reads.
        p.spawn((
            Name::new("Fill light"),
            PointLight {
                color: Color::srgb(0.9, 0.95, 1.0),
                intensity: 150_000.0,
                range: 25.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(0.0, 3.0, 2.0),
        ));
    });
}
