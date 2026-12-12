//! R1 lighting: a lantern spot light on the cart, dim ambient, and plain grey distance fog so
//! the end of the generated track never pops into view (SPEC R1; per-biome fog arrives in R11).

use bevy::prelude::*;

use super::cart::CartBody;

pub struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.85, 0.88, 1.0),
            brightness: AMBIENT_BRIGHTNESS,
            ..default()
        })
        .add_systems(PostStartup, spawn_lights);
    }
}

/// Even base lighting so the whole greybox reads (user, R1 feedback: "evenly lit is probably
/// better, with lanterns placed at intervals").
pub const AMBIENT_BRIGHTNESS: f32 = 420.0;
/// Fog colour: close to the ambient-lit wall grey so the horizon fades rather than greys out.
pub const FOG_COLOR: Color = Color::srgb(0.16, 0.16, 0.18);
/// Wall lamp spacing along the track, metres, alternating sides.
pub const LAMP_SPACING: f64 = 14.0;
/// Wall lamp height above the rail plane, metres.
pub const LAMP_HEIGHT: f64 = 2.1;
pub const LAMP_COLOR: Color = Color::srgb(1.0, 0.82, 0.55);
pub const LAMP_INTENSITY: f32 = 60_000.0;
pub const LAMP_RANGE: f32 = 16.0;
/// Fog visibility range, metres. Must stay well under `track::AHEAD` so the generation horizon
/// is hidden; from R6 the planner also treats this as the line-of-sight budget (SPEC §7.1).
pub const FOG_VIS_RANGE: f32 = 180.0;

fn spawn_lights(
    mut commands: Commands,
    style: Res<super::cart_model::CartStyle>,
    cart: Single<Entity, With<CartBody>>,
) {
    // Cart headlight: a forward beam from the lamp on the tub's front face (SPEC §9 "lantern",
    // user R1 feedback: "more of a headlight on the front of the minecart, not like a torch").
    commands.entity(*cart).with_children(|p| {
        // No shadow map on the headlight: with the L1 track detail its shadow pass re-rendered
        // every chunk in range each frame and the helix's stacked turns pushed frames past
        // 100 ms (121 fps without it). R11 can revisit with a short shadow distance.
        p.spawn((
            Name::new("Headlight"),
            super::cart::Headlight,
            SpotLight {
                color: Color::srgb(1.0, 0.92, 0.75),
                intensity: 3_000_000.0,
                range: 120.0,
                radius: 0.05,
                shadow_maps_enabled: false,
                inner_angle: 0.35,
                outer_angle: 0.6,
                ..default()
            },
            Transform::from_translation(style.headlight_pos() - Vec3::Z * 0.08)
                .looking_to(Vec3::new(0.0, -0.08, -1.0), Vec3::Y),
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
