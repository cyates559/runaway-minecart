//! HUD: distance, speed, the current and next piece, the planner's prediction for this piece
//! (difficulty, friction scale, speed band, survivable window), roll mode, the balance indicator
//! (lean target `u`, weight shift `y` with the balance point, roll `φ`), AIRBORNE state, brake,
//! gamepad state, seed, and the PAUSED / DERAILED banners.

use bevy::prelude::*;
use minecart_sim::{Mode, Pivot};

use super::cart::CartSim;
use super::input::PlayerInput;
use super::track::TrackState;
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
struct BannerText;

fn spawn_hud(mut commands: Commands) {
    let font = TextFont {
        font_size: FontSize::Px(19.0),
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
        Name::new("Banner"),
        BannerText,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(44.0),
            ..default()
        },
        TextColor(Color::srgb(1.0, 0.85, 0.4)),
        Node {
            position_type: PositionType::Absolute,
            top: percent(42),
            left: percent(30),
            ..default()
        },
    ));
}

fn update_hud(
    sim: Res<CartSim>,
    input: Res<PlayerInput>,
    seed: Res<RunSeed>,
    paused: Res<Paused>,
    track: Res<TrackState>,
    mut hud: Single<&mut Text, With<HudText>>,
    mut banner: Single<&mut Text, (With<BannerText>, Without<HudText>)>,
) {
    let st = &sim.cur;
    let p = &sim.params;
    let rep = &sim.report;
    let distance = (st.s_max - super::cart::START_S).max(0.0);
    let kmh = st.v * 3.6;
    let (gp, legend) = if input.gamepad_connected {
        (
            format!(
                "{}  (last button: {})",
                if input.gamepad_name.is_empty() {
                    "connected"
                } else {
                    input.gamepad_name.as_str()
                },
                if input.last_pad_button.is_empty() {
                    "-"
                } else {
                    input.last_pad_button.as_str()
                }
            ),
            "\nStick/D-pad lean   LT brake   Start pause   A restart",
        )
    } else {
        ("none".to_string(), "")
    };
    let piece = track
        .track
        .segment_at(st.s)
        .map(|s| s.piece.name())
        .unwrap_or("-");
    let next = track
        .track
        .segments()
        .find(|seg| seg.s_start() > st.s)
        .map(|seg| {
            format!(
                "next: {} in {:.0} m",
                seg.piece.name(),
                seg.s_start() - st.s
            )
        })
        .unwrap_or_default();
    let plan = match track.info_at(st.s) {
        Some(i) => format!(
            "d {:.2}   friction x{:.2}   predicted {:.1}-{:.1} m/s at piece end{}",
            i.d,
            i.friction_scale,
            i.band_end.lo,
            i.band_end.hi,
            i.window
                .map(|(a, b)| format!(
                    "   tightest point {:+.0} m: survivable {a:.0}-{b:.0}, predicted {:.1}-{:.1} m/s",
                    i.window_s - st.s,
                    i.window_band.lo,
                    i.window_band.hi
                ))
                .unwrap_or_default()
        ),
        None => "-".to_string(),
    };
    let wheels = match (st.mode, st.air) {
        (Mode::Airborne, Some(air)) => format!(
            "AIRBORNE {:.1} s, {:.1} m up",
            air.time,
            air.height.max(0.0)
        ),
        (Mode::Derailed, Some(_)) => "crashed from the air".to_string(),
        (_, _) => match st.pivot {
            Pivot::Both => "four wheels".to_string(),
            Pivot::Right => "LEFT WHEELS UP".to_string(),
            Pivot::Left => "RIGHT WHEELS UP".to_string(),
        },
    };
    // Balance indicator: where the lean is (y) and where it would balance the current roll.
    let y_bal = if st.pivot != Pivot::Both {
        p.balance_lean(st.phi, st.pivot, rep.f_r, rep.f_u)
    } else {
        None
    };
    let lean_bar = bar(input.cart.lean, None);
    let y_bar = bar(st.y / p.y_max, y_bal.map(|y| y / p.y_max));
    let phi_bar = bar(st.phi / p.phi_fail, rep.phi_target.map(|t| t / p.phi_fail));
    let tilt = if st.mode == Mode::Airborne {
        "    -".to_string()
    } else {
        format!("{:+5.1}", rep.f_r.atan2(-rep.f_u).to_degrees())
    };
    let text = format!(
        "Distance {distance:7.1} m     {piece}   {next}\n\
         Speed    {:6.1} m/s  ({kmh:5.1} km/h)   scrub {:.2} m/s2\n\
         Plan     {plan}\n\
         Mode     {}   (Tab)\n\
         Lean u   {lean_bar}  {:+.2}\n\
         Shift y  {y_bar}  {:+.2} m{}\n\
         Roll     {phi_bar}  {:+5.1} deg   {wheels}\n\
         Tilt     {tilt} deg  (effective gravity in the track frame)\n\
         Brake    {:.2}      Gamepad {gp}      Seed {}\n\
         \n\
         A/D lean   S/Space brake   Tab roll mode   Esc pause   F2 tuning   F3 gizmos   F12 shot{legend}",
        st.v,
        rep.scrub,
        p.roll_mode.label(),
        input.cart.lean,
        st.y,
        y_bal
            .map(|y| format!("   balance at {y:+.2} (|)"))
            .unwrap_or_default(),
        st.phi.to_degrees(),
        input.cart.brake,
        seed.0
    );
    if ***hud != text {
        ***hud = text;
    }
    let b = if sim.derailed_at.is_some() {
        format!(
            "DERAILED ({})\npress R (gamepad A) to restart",
            st.derail_cause
                .map(|c| format!("{c:?}"))
                .unwrap_or_default()
        )
    } else if paused.0 {
        "PAUSED".to_string()
    } else {
        String::new()
    };
    if ***banner != b {
        ***banner = b;
    }
}

/// `[----|----#----]`: `#` at `value ∈ [-1, 1]`, `|` at the optional mark (or the centre).
fn bar(value: f64, mark: Option<f64>) -> String {
    const W: i32 = 10;
    let pos = (value.clamp(-1.2, 1.2) * W as f64).round() as i32;
    let mark = mark.map(|m| (m.clamp(-1.2, 1.2) * W as f64).round() as i32);
    let mut s = String::from("[");
    for i in -W..=W {
        let mark_here = mark.map_or(i == 0, |m| m == i);
        s.push(if i == pos {
            '#'
        } else if mark_here {
            '|'
        } else {
            '-'
        });
    }
    s.push(']');
    s
}
