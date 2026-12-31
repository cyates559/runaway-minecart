//! R1 lighting: a lantern spot light on the cart, dim ambient, and plain grey distance fog so
//! the end of the generated track never pops into view (SPEC R1; per-biome fog arrives in R11).

use bevy::prelude::*;

use super::cart::CartBody;
use super::cart_model::HEADLIGHT_BEAM;

pub struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.85, 0.88, 1.0),
            brightness: AMBIENT_BRIGHTNESS,
            ..default()
        })
        .add_systems(Startup, init_graphics)
        .add_systems(PostStartup, spawn_lights)
        .add_systems(Update, apply_graphics);
    }
}

/// Live graphics settings (F2 "Graphics"; `--no-shadow`, `--shadow-range`, `--msaa` set the
/// start values). R5 performance pass: on the user's 16-inch MacBook Pro the GPU load decides
/// how soon the machine throttles, and the headlight's shadow pass was the biggest single item.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct GraphicsSettings {
    pub shadow: bool,
    /// The headlight's range, metres: it is also the far plane of its shadow frustum, so a
    /// shorter range means fewer track meshes in the shadow pass.
    pub headlight_range: f32,
    /// MSAA samples: 1 (off), 2, 4 or 8.
    pub msaa: u32,
    /// Whether tube meshes spawned from now on cast shadows (rails, ties and the cart always do).
    pub tube_casts_shadow: bool,
    /// Vsync off shows the real headroom on the HUD's fps counter.
    pub vsync: bool,
}

impl Default for GraphicsSettings {
    fn default() -> Self {
        Self {
            shadow: true,
            headlight_range: 120.0,
            msaa: 4,
            tube_casts_shadow: true,
            vsync: true,
        }
    }
}

fn init_graphics(mut commands: Commands, cli: Res<crate::CliOptions>) {
    let mut g = GraphicsSettings {
        shadow: !cli.no_shadow,
        tube_casts_shadow: !cli.tube_no_cast,
        vsync: !cli.no_vsync,
        ..GraphicsSettings::default()
    };
    if let Some(r) = cli.shadow_range {
        g.headlight_range = r;
    }
    if let Some(m) = cli.msaa {
        g.msaa = m.max(1);
    }
    commands.insert_resource(g);
}

/// Push changed graphics settings to the headlight, the camera and the window.
fn apply_graphics(
    g: Res<GraphicsSettings>,
    mut lights: Query<&mut SpotLight, With<super::cart::Headlight>>,
    mut cameras: Query<&mut Msaa, With<Camera3d>>,
    mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>,
) {
    if !g.is_changed() {
        return;
    }
    // (A window scale-factor override does not change the Metal drawable size on macOS (R5
    // performance notes): how large the ride is drawn is `draw_size`'s, inside the picture.)
    for mut w in &mut windows {
        let mode = if g.vsync {
            bevy::window::PresentMode::AutoVsync
        } else {
            bevy::window::PresentMode::AutoNoVsync
        };
        if w.present_mode != mode {
            w.present_mode = mode;
        }
    }
    for mut l in &mut lights {
        l.shadow_maps_enabled = g.shadow;
        l.range = g.headlight_range;
    }
    let msaa = match g.msaa {
        0 | 1 => Msaa::Off,
        2 => Msaa::Sample2,
        8 => Msaa::Sample8,
        _ => Msaa::Sample4,
    };
    for mut m in &mut cameras {
        if *m != msaa {
            *m = msaa;
        }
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
    g: Res<GraphicsSettings>,
    cart: Single<Entity, With<CartBody>>,
) {
    // Cart headlight: a forward beam from the lamp on the tub's front face (SPEC §9 "lantern",
    // user R1 feedback: "more of a headlight on the front of the minecart, not like a torch").
    commands.entity(*cart).with_children(|p| {
        p.spawn((
            Name::new("Headlight"),
            super::cart::Headlight,
            SpotLight {
                color: Color::srgb(1.0, 0.92, 0.75),
                intensity: 3_000_000.0,
                range: g.headlight_range,
                radius: 0.05,
                shadow_maps_enabled: g.shadow,
                inner_angle: HEADLIGHT_BEAM.inner,
                outer_angle: HEADLIGHT_BEAM.outer,
                ..default()
            },
            Transform::from_translation(style.beam_pos()).looking_to(HEADLIGHT_BEAM.aim, Vec3::Y),
        ));
        // No fill light over the cart (user, 2026-12-15): the point light 3 m over the tub sat
        // inside the lattice ceiling's facet layer and its hot spot jumped facet to facet at
        // speed, a strobe at the top of the screen. Bevy's render layers cannot keep a light
        // off the rock (they filter per camera, not per mesh), so it is gone; the tub is lit
        // by the wall lamps and its own headlight spill.
    });
}
