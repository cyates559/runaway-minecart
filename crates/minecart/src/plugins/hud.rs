//! HUD: distance, speed, lean readout, brake, gamepad state, seed, pause.

use bevy::prelude::*;

use super::cart::CartSim;
use super::input::PlayerInput;
use super::world::Paused;
use crate::RunSeed;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_hud)
            .add_systems(Update, update_hud);
    }
}

#[derive(Component)]
struct HudText;

#[derive(Component)]
struct PauseText;

fn spawn_hud(mut commands: Commands) {
    let font = TextFont {
        font_size: FontSize::Px(20.0),
        ..default()
    };
    commands.spawn((
        Name::new("HUD"),
        HudText,
        Text::new(""),
        font.clone(),
        TextColor(Color::srgb(0.92, 0.92, 0.9)),
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            left: px(14),
            ..default()
        },
    ));
    commands.spawn((
        Name::new("Pause text"),
        PauseText,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(44.0),
            ..default()
        },
        TextColor(Color::srgb(1.0, 0.85, 0.4)),
        Node {
            position_type: PositionType::Absolute,
            top: px(40),
            left: px(14),
            ..default()
        },
    ));
}

fn update_hud(
    sim: Res<CartSim>,
    input: Res<PlayerInput>,
    seed: Res<RunSeed>,
    paused: Res<Paused>,
    mut hud: Single<&mut Text, With<HudText>>,
    mut pause: Single<&mut Text, (With<PauseText>, Without<HudText>)>,
) {
    let st = &sim.cur;
    let distance = (st.s_max - super::cart::START_S).max(0.0);
    let kmh = st.v * 3.6;
    let lean_bar = lean_bar(input.cart.lean);
    let gp = if input.gamepad_connected {
        "connected"
    } else {
        "none"
    };
    let text = format!(
        "Distance {distance:7.1} m\nSpeed    {:6.1} m/s  ({kmh:5.1} km/h)\nLean     {lean_bar}  {:+.2}   (keys {:+.1}, stick {:+.2})\nBrake    {:.2}\nGamepad  {gp}\nSeed     {}\n\nA/D or arrow keys lean (no effect yet)   S / Down / Space brake   Esc pause   F12 screenshot",
        st.v, input.cart.lean, input.keys_raw, input.stick_raw, input.cart.brake, seed.0
    );
    if ***hud != text {
        ***hud = text;
    }
    let p = if paused.0 { "PAUSED" } else { "" };
    if ***pause != p {
        ***pause = p.to_string();
    }
}

fn lean_bar(lean: f64) -> String {
    const W: i32 = 10;
    let pos = (lean * W as f64).round() as i32;
    let mut s = String::from("[");
    for i in -W..=W {
        s.push(if i == 0 && pos != 0 {
            '|'
        } else if i == pos {
            '#'
        } else {
            '-'
        });
    }
    s.push(']');
    s
}
