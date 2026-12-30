//! HUD: distance, speed, the current and next piece, the planner's prediction for this piece
//! (difficulty, friction scale, speed band, survivable window), roll mode, the balance indicator
//! (lean target `u`, weight shift `y` with the balance point, roll `φ`), AIRBORNE state, brake,
//! gamepad state and seed. (The R2 DERAILED / PAUSED banners became the R4 menus.)

use bevy::prelude::*;
use bevy::text::LetterSpacing;
use minecart_sim::{Mode, Pivot, RollMode};

use minecart_gen::track::{Ahead, BranchKind, HazardKind, Side};

use super::cart::CartSim;
use super::input::PlayerInput;
use super::track::{SwitchFlash, TrackState};
use crate::RunSeed;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(HudMode::load())
            .add_systems(Startup, spawn_hud)
            .add_systems(Update, (toggle_hud, update_hud, show_hard_sign).chain());
    }
}

/// The dev HUD: the full readout at the top left.
#[derive(Component)]
struct HudText;

/// The player HUD: the distance at the bottom left and the speed at the bottom right, so
/// the track in the middle of the screen stays clear (user, 2026-12-16).
#[derive(Component)]
struct SimpleHudText {
    /// `true` for the speed on the right, `false` for the distance on the left.
    speed: bool,
}

/// Which HUD is drawn (user, 2026-12-16): the **simple** one by default (speed and distance at
/// the bottom, the same font) or the **dev** HUD (the full readout, F1 toggles between the
/// two). Remembered in the settings file (`crate::settings`).
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudMode {
    Simple,
    Dev,
}

impl HudMode {
    const KEY: &'static str = "hud";

    fn load() -> Self {
        // "shown" is the 2026-12-15 build's full HUD, "hidden" its hidden one: both now start
        // on the simple HUD unless the dev HUD was chosen since.
        match crate::settings::get(Self::KEY).as_deref() {
            Some("dev") => HudMode::Dev,
            _ => HudMode::Simple,
        }
    }

    /// The other one (F1, the desktop's Start menu), remembered.
    pub fn toggle(&mut self) {
        self.set(match *self {
            HudMode::Simple => HudMode::Dev,
            HudMode::Dev => HudMode::Simple,
        });
    }

    pub fn set(&mut self, mode: HudMode) {
        *self = mode;
        self.save();
    }

    fn save(self) {
        crate::settings::set(
            Self::KEY,
            match self {
                HudMode::Simple => "simple",
                HudMode::Dev => "dev",
            },
        );
    }
}

/// The sign for hard mode over the player HUD's speed (user, 2026-12-29: "I like the red hard hud
/// indicators"): a red plate HARD. On easy there is none.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum HardSign {
    /// The ride counts as hard.
    Plate,
    /// Hard now, but ridden on something easier before: the score will say easy
    /// (`CartSim::ridden_mode`), so the plate is an outline and says it.
    Outline,
}

impl HardSign {
    /// The look for the mode set now and the one the ride counts as.
    fn of(now: RollMode, counts_as: RollMode) -> Option<Self> {
        match (now, counts_as) {
            (RollMode::Physical, RollMode::Physical) => Some(Self::Plate),
            (RollMode::Physical, _) => Some(Self::Outline),
            _ => None,
        }
    }
}

/// Each look is its own node; the one that holds is shown, with the player HUD.
fn show_hard_sign(
    sim: Res<CartSim>,
    menu: Res<super::menus::ActiveMenu>,
    mode: Res<HudMode>,
    mut signs: Query<(&HardSign, &mut Node)>,
) {
    let up = *menu == super::menus::ActiveMenu::None && *mode == HudMode::Simple;
    let look = HardSign::of(sim.params.roll_mode, sim.ridden_mode()).filter(|_| up);
    for (sign, mut node) in &mut signs {
        let want = if look == Some(*sign) {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != want {
            node.display = want;
        }
    }
}

fn spawn_hard_sign(commands: &mut Commands, sign: HardSign) {
    let red = Color::srgb_u8(0xc8, 0x40, 0x2b);
    let (back, ink) = match sign {
        HardSign::Plate => (red, Color::WHITE),
        HardSign::Outline => (
            Color::srgba(0.0, 0.0, 0.0, 0.3),
            Color::srgb_u8(0xe9, 0x82, 0x70),
        ),
    };
    let font = |size| TextFont {
        font_size: FontSize::Px(size),
        ..default()
    };
    commands
        .spawn((
            Name::new(format!("Hard mode sign: {sign:?}")),
            sign,
            Node {
                position_type: PositionType::Absolute,
                // Over the speed, at its right edge.
                bottom: px(46),
                right: px(18),
                align_items: AlignItems::Center,
                column_gap: px(10),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|row| {
            if sign == HardSign::Outline {
                row.spawn((
                    Text::new("counts as easy"),
                    font(15.0),
                    TextColor(Color::srgb(0.92, 0.92, 0.9)),
                ));
            }
            row.spawn((
                Node {
                    padding: UiRect::axes(px(12), px(2)),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                BackgroundColor(back),
                BorderColor::all(red),
            ))
            .with_child((
                Text::new("HARD"),
                font(18.0),
                LetterSpacing::Px(2.0),
                TextColor(ink),
            ));
        });
}

fn toggle_hud(keys: Res<ButtonInput<KeyCode>>, mut mode: ResMut<HudMode>) {
    if keys.just_pressed(KeyCode::F1) {
        mode.toggle();
    }
}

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
    for sign in [HardSign::Plate, HardSign::Outline] {
        spawn_hard_sign(&mut commands, sign);
    }
    for speed in [false, true] {
        let mut node = Node {
            position_type: PositionType::Absolute,
            bottom: px(18),
            ..default()
        };
        if speed {
            node.right = px(18);
        } else {
            node.left = px(18);
        }
        commands.spawn((
            Name::new(if speed {
                "Player HUD speed"
            } else {
                "Player HUD distance"
            }),
            SimpleHudText { speed },
            Text::new(""),
            font.clone(),
            TextColor(Color::srgb(0.92, 0.92, 0.9)),
            node,
        ));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_hud(
    sim: Res<CartSim>,
    input: Res<PlayerInput>,
    seed: Res<RunSeed>,
    track: Res<TrackState>,
    flash: Res<SwitchFlash>,
    menu: Res<super::menus::ActiveMenu>,
    mode: Res<HudMode>,
    (pace, place, size): (
        Res<super::world::Pace>,
        Option<Res<super::place::Place>>,
        Res<super::draw_size::DrawSize>,
    ),
    window: Single<&Window, With<bevy::window::PrimaryWindow>>,
    real: Res<Time<Real>>,
    mut fps: Local<f32>,
    mut next_update: Local<f64>,
    hud: Single<(&mut Text, &mut Node), (With<HudText>, Without<SimpleHudText>)>,
    mut simple: Query<(&SimpleHudText, &mut Text, &mut Node), Without<HudText>>,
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
    // Both HUDs hide behind the menus (user, R4 check-in); F1 picks which one is up (user,
    // 2026-12-15 / 16).
    let in_play = *menu == super::menus::ActiveMenu::None;
    let show = |on: bool| if on { Display::Flex } else { Display::None };
    let want = show(in_play && *mode == HudMode::Dev);
    if node.display != want {
        node.display = want;
    }
    let want_simple = show(in_play && *mode == HudMode::Simple);
    for (_, _, mut simple_node) in &mut simple {
        if simple_node.display != want_simple {
            simple_node.display = want_simple;
        }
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
    let endless = place.as_ref().is_some_and(|p| p.ride.is_none());
    let runs = || {
        let how = if input.gamepad_connected {
            "Z or LB slower, X or RB faster"
        } else {
            "Z slower, X faster"
        };
        format!("time runs at {:.0} % ({how})", pace.0 * 100.0)
    };
    for (which, mut text, _) in &mut simple {
        let want = if which.speed {
            format!("{:.1} m/s  ({kmh:.0} km/h)", st.v)
        } else {
            // The test yard names the station the cart is at.
            match minecart_gen::yard::station_at(st.s).filter(|_| track.planner.params.yard) {
                Some((station, _, _)) => format!(
                    "{distance:.0} m   station {}: {}",
                    minecart_gen::yard::station_no(station),
                    station.name
                ),
                // The laps to ride name the curve or plunge the cart is in or coming to.
                None => match minecart_gen::yard::caption(st.s) {
                    _ if endless => format!("{distance:.0} m\n{}", runs()),
                    Some(caption) if place.is_some() => {
                        format!("{distance:.0} m   {caption}\n{}", runs())
                    }
                    Some(caption) => format!("{distance:.0} m   {caption}"),
                    None => format!("{distance:.0} m"),
                },
            }
        };
        if text.0 != want {
            text.0 = want;
        }
    }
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
            kind => format!(
                "{} [{} branch, rho {:.1}]",
                seg.piece.name(),
                kind.name(),
                seg.info.rho
            ),
        })
        .unwrap_or_else(|| "at the points".to_string());
    // What comes next on the path: the next piece, or a switch with its two branch kinds
    // (SPEC R5: "branch kind and ρ floating over each branch start"; the text version).
    let next = match track.track.ahead_of(st.s) {
        Ahead::Segment(seg) => format!(
            "next: {} in {:.0} m",
            seg.piece.name(),
            seg.s_start() - st.s
        ),
        Ahead::Fork(sw) => {
            let routes: Vec<String> = sw
                .routes()
                .map(|(route, id)| {
                    let seg = track.track.segment_by_id(id);
                    let kind = seg
                        .and_then(|seg| seg.branch)
                        .map_or("?", |b| b.kind.name());
                    let rho = seg.map_or(0.0, |s| s.info.rho);
                    let default = seg.and_then(|s| s.branch).is_some_and(|b| b.default);
                    format!(
                        "{} {kind} rho {rho:.1}{}",
                        route.name(),
                        if default { " [default]" } else { "" }
                    )
                })
                .collect();
            let dz = track.planner.params.switch_deadzone;
            let lean = super::track::latched_lean(
                &flash.trace,
                minecart_sim::choice_signal(st, rep, p, input.cart.lean),
                dz,
            );
            let (route, by_lean) = sw.choose(lean, dz);
            let choosing = if by_lean {
                format!("choosing {} by lean", route.name().to_uppercase())
            } else {
                format!(
                    "default route: {} (lean past balance {lean:+.2})",
                    route.name().to_uppercase()
                )
            };
            let decide = super::track::decision_s(&track.track, sw);
            format!(
                "{} SWITCH in {:.0} m:  {}   {choosing} (locks where the gauge starts to widen)",
                sw.kind.name(),
                decide - st.s,
                routes.join("  |  ")
            )
        }
        Ahead::End => String::new(),
    };
    let switch_line = if sim.run_time < flash.until && !flash.text.is_empty() {
        format!("\nSwitch   {}", flash.text)
    } else {
        String::new()
    };
    // The runaway cart (SPEC §7.6, R7): the stall timer, then the chase from behind.
    let runaway_line = match sim.runaway.s() {
        Some(rs) => format!(
            "\nRUNAWAY  cart {:.0} m behind, closing at {:.0} m/s",
            st.s - rs,
            sim.runaway_params.v_runaway - st.v
        ),
        None if sim.runaway.stalled_for > 0.3 => format!(
            "\nSTALLED  {:.1} s: a runaway cart comes from behind at {:.0} s",
            sim.runaway.stalled_for, sim.runaway_params.t_back
        ),
        None => String::new(),
    };
    // The nearest hazard on the path (R6 dev readout): what it is, how far, what to do.
    let hazard_line = track
        .track
        .hazards_ahead(st.s)
        .into_iter()
        .find(|(_, h)| h.s1 + 2.0 >= st.s)
        .map(|(seg, h)| {
            let dist = h.s0 - st.s;
            let what = match h.kind {
                HazardKind::OneSidedGap { side } => {
                    let (lean, up) = match side {
                        Side::Left => ("RIGHT", "left"),
                        Side::Right => ("LEFT", "right"),
                    };
                    format!(
                        "GAP on the {} rail, {:.0} m long: lean {lean}, {up} wheels up, hold to the far end",
                        side.name(),
                        h.s1 - h.s0
                    )
                }
                HazardKind::FullGap => format!(
                    "JUMP: {:.1} m gap, keep your speed (no brake)",
                    h.s1 - h.s0
                ),
                HazardKind::DeadEnd => match super::hazard_dress::ending(seg) {
                    Some(super::hazard_dress::Ending::BufferStop) => "DEAD END: this branch ends at a buffer stop",
                    Some(super::hazard_dress::Ending::Rockfall) => "DEAD END: this branch ends under a rockfall",
                    _ => "DEAD END: this branch collapses, rails end at the rubble",
                }
                .to_string(),
                HazardKind::SideObstacle { side, y_lo, phi, .. } => {
                    let (lean, up) = match side {
                        Side::Left => ("RIGHT", "left"),
                        Side::Right => ("LEFT", "right"),
                    };
                    let what = if y_lo < super::hazard_dress::OBSTACLE_ROCK_BELOW { "ROCK on the" } else { "BEAM on the" };
                    format!(
                        "{what} {} wall, {:.0} m long: lean {lean}, {up} wheels up past {:.0} deg, hold to the far end",
                        side.name(),
                        h.s1 - h.s0,
                        phi.to_degrees()
                    )
                }
                HazardKind::Block { kind } if seg.show == minecart_gen::track::Show::Ridden => format!("{} across the rails: this lane is closed", kind.name().to_uppercase()),
                HazardKind::Block { kind } => format!("{} across the rails: this branch is a dead end", kind.name().to_uppercase()),
            };
            let when = if dist > 0.0 {
                format!("in {dist:.0} m")
            } else if st.s < h.s1 {
                "NOW".to_string()
            } else {
                "passed".to_string()
            };
            format!(
                "\nHazard   {what}   {when}   (tell in sight from {:.0} m before = {:.1} s at {:.0} m/s)",
                h.tell_dist(),
                h.tell_dist() / h.v_hi.max(0.1),
                h.v_hi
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
        (Mode::Derailed, _) => format!(
            "CRASHED ({})",
            st.derail_cause.map(|c| c.phrase()).unwrap_or_default()
        ),
        (_, _) => {
            let rails = match (rep.rails.left, rep.rails.right) {
                (true, true) => "",
                (false, true) => "   NO LEFT RAIL",
                (true, false) => "   NO RIGHT RAIL",
                (false, false) => "   NO RAILS",
            };
            match st.pivot {
                Pivot::Both => format!("four wheels{rails}"),
                Pivot::Right => format!("LEFT WHEELS UP{rails}"),
                Pivot::Left => format!("RIGHT WHEELS UP{rails}"),
            }
        }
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
    let drawn = size.pixels(window.physical_size());
    let text = format!(
        "Distance {distance:7.1} m     {piece}   {next}{switch_line}{hazard_line}{runaway_line}\n\
         Speed    {:6.1} m/s  ({kmh:5.1} km/h)   scrub {:.2} m/s2\n\
         Plan     {plan}\n\
         Mode     {}\n\
         Lean u   {lean_bar}  {:+.2}\n\
         Shift y  {y_bar}  {:+.2} m{}\n\
         Roll     {phi_bar}  {:+5.1} deg   {wheels}\n\
         Tilt     {tilt} deg  (effective gravity in the track frame)\n\
         Brake    {:.2}      Gamepad {gp}      Seed {}      {fps:3.0} fps   drawn {} x {} ({} %)\n\
         \n\
         A/D lean  S/Space brake  Esc pause  R retry  F1 player hud  F2 tune  F3 gizmos  F5 fly  F6 tube  IJKL look  U/O zoom  F8 note  F12 shot{legend}",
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
        seed.0,
        drawn.x,
        drawn.y,
        size.percent()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hard_sign_says_what_the_ride_counts_as() {
        use RollMode::{Assisted, Kinematic, Physical};
        assert_eq!(HardSign::of(Physical, Physical), Some(HardSign::Plate));
        assert_eq!(HardSign::of(Physical, Kinematic), Some(HardSign::Outline));
        assert_eq!(HardSign::of(Physical, Assisted), Some(HardSign::Outline));
        // Off hard there is no sign, whatever was ridden before.
        assert_eq!(HardSign::of(Kinematic, Kinematic), None);
        assert_eq!(HardSign::of(Kinematic, Physical), None);
    }
}
