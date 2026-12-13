//! HUD: distance, speed, the current and next piece, the planner's prediction for this piece
//! (difficulty, friction scale, speed band, survivable window), roll mode, the balance indicator
//! (lean target `u`, weight shift `y` with the balance point, roll `φ`), AIRBORNE state, brake,
//! gamepad state and seed. (The R2 DERAILED / PAUSED banners became the R4 menus.)

use bevy::prelude::*;
use minecart_sim::{Mode, Pivot};

use minecart_gen::track::{Ahead, BranchKind};

use super::cart::CartSim;
use super::input::PlayerInput;
use super::track::{SwitchFlash, TrackState};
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
}

#[allow(clippy::too_many_arguments)]
fn update_hud(
    sim: Res<CartSim>,
    input: Res<PlayerInput>,
    seed: Res<RunSeed>,
    track: Res<TrackState>,
    flash: Res<SwitchFlash>,
    menu: Res<super::menus::ActiveMenu>,
    real: Res<Time<Real>>,
    mut fps: Local<f32>,
    mut next_update: Local<f64>,
    hud: Single<(&mut Text, &mut Node), With<HudText>>,
) {
    let (mut hud, mut node) = hud.into_inner();
    // Frame rate (user, 2026-12-12): smoothed over about a second.
    let dt = real.delta_secs();
    if dt > 0.0 {
        let inst = 1.0 / dt;
        *fps = if *fps == 0.0 {
            inst
        } else {
            *fps + (inst - *fps) * (dt * 1.5).min(1.0)
        };
    }
    let fps = *fps;
    // The text is re-laid out whenever it changes; 10 Hz is plenty for a readout and saves a
    // text layout on most frames (R5 performance pass).
    // The dev HUD hides behind the menus (user, R4 check-in).
    let want = if *menu == super::menus::ActiveMenu::None {
        Display::Flex
    } else {
        Display::None
    };
    if node.display != want {
        node.display = want;
    }
    let now = real.elapsed_secs_f64();
    if now < *next_update {
        return;
    }
    *next_update = now + 0.1;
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
            "\nStick/D-pad lean   LT brake   Start pause   A select   B back",
        )
    } else {
        ("none".to_string(), "")
    };
    let piece = track
        .track
        .segment_at(st.s)
        .map(|seg| match seg.info.kind {
            BranchKind::Trunk => seg.piece.name().to_string(),
            kind => format!("{} [{} branch, rho {:.1}]", seg.piece.name(), kind.name(), seg.info.rho),
        })
        .unwrap_or_else(|| "-".to_string());
    // What comes next on the path: the next piece, or a switch with its two branch kinds
    // (SPEC R5: "branch kind and ρ floating over each branch start"; the text version).
    let next = match track.track.ahead_of(st.s) {
        Ahead::Segment(seg) => format!(
            "next: {} in {:.0} m",
            seg.piece.name(),
            seg.s_start() - st.s
        ),
        Ahead::Fork(sw) => {
            let kind = |id| {
                track
                    .track
                    .segment_by_id(id)
                    .and_then(|seg| seg.branch)
                    .map_or("?".to_string(), |b| {
                        let rho = track.track.segment_by_id(id).map_or(0.0, |s| s.info.rho);
                        format!(
                            "{} rho {rho:.1}{}",
                            b.kind.name(),
                            if b.default { " [default]" } else { "" }
                        )
                    })
            };
            let lean = minecart_sim::choice_signal(st, rep, p);
            let dz = track.planner.params.switch_deadzone;
            let (side, by_lean) = sw.choose(lean, dz);
            let choosing = match (side, by_lean) {
                (minecart_gen::track::Side::Left, true) => "<<< choosing LEFT by lean".to_string(),
                (minecart_gen::track::Side::Right, true) => "choosing RIGHT by lean >>>".to_string(),
                (s, false) => format!("default route: {} (lean past balance {lean:+.2})", s.name().to_uppercase()),
            };
            let shape = match sw.kind {
                minecart_gen::track::SwitchKind::Wye => "wye",
                minecart_gen::track::SwitchKind::Turnout { .. } => "turnout",
            };
            format!(
                "{shape} SWITCH in {:.0} m:  <<< {}  |  {} >>>   {choosing} (locks at the frog)",
                sw.frog_s - st.s,
                kind(sw.left),
                kind(sw.right)
            )
        }
        Ahead::End => String::new(),
    };
    let switch_line = if sim.run_time < flash.until && !flash.text.is_empty() {
        format!("\nSwitch   {}", flash.text)
    } else {
        String::new()
    };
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
        (Mode::Derailed, _) => format!(
            "CRASHED ({})",
            st.derail_cause
                .map(|c| format!("{c:?}"))
                .unwrap_or_default()
        ),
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
        "Distance {distance:7.1} m     {piece}   {next}{switch_line}\n\
         Speed    {:6.1} m/s  ({kmh:5.1} km/h)   scrub {:.2} m/s2\n\
         Plan     {plan}\n\
         Mode     {}   (Tab)\n\
         Lean u   {lean_bar}  {:+.2}\n\
         Shift y  {y_bar}  {:+.2} m{}\n\
         Roll     {phi_bar}  {:+5.1} deg   {wheels}\n\
         Tilt     {tilt} deg  (effective gravity in the track frame)\n\
         Brake    {:.2}      Gamepad {gp}      Seed {}      {fps:3.0} fps\n\
         \n\
         A/D lean  S/Space brake  Tab mode  Esc pause  R retry  F2 tune  F3 gizmos  F5 showroom  IJKL look  F12 shot{legend}",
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
    if hud.0 != text {
        hud.0 = text;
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
