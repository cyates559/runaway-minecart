//! R1 lighting: a lantern spot light on the cart, dim ambient, and plain grey distance fog so
//! the end of the generated track never pops into view (SPEC R1; per-biome fog arrives in R11).

use bevy::prelude::*;
use minecart_gen::space::SpaceKind;

use super::cart::{CartBody, CartSim};
use super::cart_model::HEADLIGHT_BEAM;
use super::track::TrackState;

pub struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.85, 0.88, 1.0),
            brightness: AMBIENT_BRIGHTNESS,
            ..default()
        })
        .init_resource::<Sky>()
        .add_systems(Startup, (init_graphics, spawn_sun))
        .add_systems(PostStartup, spawn_lights)
        .add_systems(Update, (apply_graphics, blend_sky));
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

/// The open sky over a sky cut (R10, user 2026-12-16: canyon cuts "lit by a flat bright sky
/// colour and a plain sun" until R11's Sun lighting mode). `t` is how far the cart is into
/// the open: 0 in the tunnel, 1 under the open sky, eased over a second so the mouth does not
/// snap.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct Sky {
    pub t: f32,
}

/// The sun: a directional light that comes up as the cart enters a sky cut.
#[derive(Component)]
pub struct Sun;

pub const SKY_COLOR: Color = Color::srgb(0.58, 0.74, 0.92);
/// Full sun, lux: a hazy afternoon, bright enough to wash out the lamps.
pub const SUN_ILLUMINANCE: f32 = 18_000.0;
pub const SUN_COLOR: Color = Color::srgb(1.0, 0.96, 0.88);
/// Ambient brightness under the open sky.
pub const SKY_AMBIENT: f32 = 2_400.0;

fn spawn_sun(mut commands: Commands) {
    commands.spawn((
        Name::new("Sun"),
        Sun,
        DirectionalLight {
            color: SUN_COLOR,
            illuminance: 0.0,
            // Cascaded shadows arrive with R11's Sun lighting mode.
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.6, -0.95, 0.0)),
    ));
}

/// Blend the sky in and out with the cart's place in the layout: clear colour and fog toward
/// the sky colour, the sun up, the ambient up.
#[allow(clippy::too_many_arguments)]
fn blend_sky(
    time: Res<Time>,
    track: Res<TrackState>,
    cart: Res<CartSim>,
    mut sky: ResMut<Sky>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut suns: Query<&mut DirectionalLight, With<Sun>>,
    mut fogs: Query<&mut DistanceFog>,
) {
    let sec = track.planner.space().section_at(cart.cur.s);
    let target = if sec.kind == SpaceKind::Sky {
        sec.t as f32
    } else {
        0.0
    };
    let k = 1.0 - (-time.delta_secs() * 3.0).exp();
    let t = sky.t + (target - sky.t) * k;
    if (t - sky.t).abs() < 1e-4 && (t - target).abs() < 1e-4 && t == 0.0 {
        return;
    }
    sky.t = t;
    let mix = |a: Color, b: Color| -> Color {
        let (a, b) = (a.to_linear(), b.to_linear());
        Color::LinearRgba(LinearRgba {
            red: a.red + (b.red - a.red) * t,
            green: a.green + (b.green - a.green) * t,
            blue: a.blue + (b.blue - a.blue) * t,
            alpha: 1.0,
        })
    };
    let color = mix(FOG_COLOR, SKY_COLOR);
    clear.0 = color;
    for mut fog in &mut fogs {
        fog.color = color;
    }
    ambient.brightness = AMBIENT_BRIGHTNESS + (SKY_AMBIENT - AMBIENT_BRIGHTNESS) * t;
    for mut sun in &mut suns {
        sun.illuminance = SUN_ILLUMINANCE * t;
    }
}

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
