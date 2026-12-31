//! The tuning panel (SPEC §14): **F2** shows and hides it, over the ride and on the paused desktop. A
//! window with tabs in the desktop's look since 2026-12-29 (user: "for the tuning menu I like option
//! 1 the tabs"); before, a long egui list with the code's own names.
//!
//! - [`settings`]: the table of everything it sets;
//! - [`panel`]: tabs, focus and typing, without drawing or devices;
//! - [`file`]: what **Copy tuning** writes and **Load my last copy** reads;
//! - [`view`]: what is on the screen;
//! - here: the pad, the keys and the mouse, and the way into the game's values.
//!
//! Over a ride the mouse alone works it: the arrows and the pad drive. On the paused desktop, and
//! while the camera looks at the cart, the D-pad or the arrows do too.

use bevy::ecs::system::SystemParam;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::ButtonState;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy_egui::EguiClipboard;
use leafwing_input_manager::prelude::*;

use super::camera::{CameraTuning, Showroom};
use super::cart::CartPose;
use super::cart_model::CartStyle;
use super::fly::Flight;
use super::gizmos::DebugGizmos;
use super::input::Action;
use super::lighting::GraphicsSettings;
use super::menus::ActiveMenu;
use super::run::RunReset;
use super::terrain::TerrainSettings;
use super::tester_notes::NoteBox;
use super::xp::{held_steps, Desktop, DesktopSet, MouseMoved, Press, ViewSet, Win};

mod file;
mod panel;
mod settings;
mod view;

use panel::{Deed, Panel, Spot};
use settings::Values;
use view::Hand;

pub struct TuningPlugin;

impl Plugin for TuningPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TuningPanel>()
            .add_systems(Update, toggle_panel.before(DesktopSet))
            .add_systems(
                Update,
                (
                    work_panel,
                    view::draw,
                    (
                        view::place,
                        view::light,
                        view::say,
                        view::mark,
                        view::scroll,
                    ),
                )
                    .chain()
                    .after(ViewSet),
            );
    }
}

/// Whether it is up, and where, the desktop knows ([`Win::Tuning`]).
#[derive(Resource, Default)]
pub struct TuningPanel {
    panel: Panel,
    /// The game's values as they stand, and as this game started with them: a run option may have
    /// set one, as the endless mine keeps the runaway cart away.
    now: Values,
    home: Values,
    started: bool,
    /// What the paused desktop heard while this window was in front.
    pub presses: Vec<Press>,
    hands: Vec<Hand>,
    /// The mouse is over it: the wheel is the panel's.
    pub mouse_on: bool,
    /// The pad and the keys work it.
    in_hand: bool,
    /// The camera looks at the cart (or flies: F5).
    looking: bool,
    /// Between the wheels and the tub, metres.
    clearance: f32,
    /// What was just done, and until when it is said.
    said: Option<(String, f64)>,
    /// It has had its first place on the screen.
    placed: bool,
}

/// How long the line at the foot says what was done, seconds.
const SAID_SECS: f64 = 5.0;

impl TuningPanel {
    fn say(&mut self, text: impl Into<String>, now: f64) {
        self.said = Some((text.into(), now + SAID_SECS));
    }
}

fn toggle_panel(keys: Res<ButtonInput<KeyCode>>, mut desktop: ResMut<Desktop>) {
    if keys.just_pressed(KeyCode::F2) {
        desktop.toggle(Win::Tuning);
    }
}

/// Everything the panel sets.
#[derive(SystemParam)]
struct Live<'w, 's> {
    reset: RunReset<'w, 's>,
    cart: ResMut<'w, CartStyle>,
    camera: ResMut<'w, CameraTuning>,
    graphics: ResMut<'w, GraphicsSettings>,
    terrain: ResMut<'w, TerrainSettings>,
    gizmos: ResMut<'w, DebugGizmos>,
}

impl Live<'_, '_> {
    fn read(&self) -> Values {
        Values {
            sim: self.reset.sim.params,
            input: *self.reset.input_tuning,
            plan: self.reset.plan_settings.0,
            runaway: self.reset.sim.runaway_params,
            cart: *self.cart,
            camera: *self.camera,
            graphics: *self.graphics,
            cast_shadows: self.terrain.cast_shadows,
            gizmos: self.gizmos.0,
            pace: self.reset.pace.0,
        }
    }

    fn write(&mut self, v: &Values) {
        self.reset.sim.params = v.sim;
        self.reset.sim.runaway_params = v.runaway;
        *self.reset.input_tuning = v.input;
        self.reset.plan_settings.0 = v.plan;
        // (A new cart is a new mesh, and the picture's settings go to the window: only a change.)
        self.cart.set_if_neq(v.cart);
        self.graphics.set_if_neq(v.graphics);
        *self.camera = v.camera;
        if self.terrain.cast_shadows != v.cast_shadows {
            self.terrain.cast_shadows = v.cast_shadows;
        }
        self.gizmos.0 = v.gizmos;
        self.reset.set_pace(v.pace);
    }
}

/// Left or right held on a slider.
struct Holding {
    by: i32,
    row: Spot,
    since: f64,
    /// Steps taken since the first.
    done: u64,
}

/// The pad, the keyboard and the mouse, as the panel takes them.
#[derive(SystemParam)]
struct Devices<'w, 's> {
    actions: Single<'w, 's, &'static ActionState<Action>>,
    pads: Query<'w, 's, &'static Gamepad>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    typed: MessageReader<'w, 's, KeyboardInput>,
    buttons: Res<'w, ButtonInput<MouseButton>>,
    moved: MouseMoved<'w, 's>,
    root: Query<'w, 's, &'static Hovered, With<view::Root>>,
    spots: Query<'w, 's, (&'static Hovered, &'static view::OnSpot)>,
}

/// While the camera flies, its sticks and letters are its own: the D-pad and the arrows are left.
const IN_FLIGHT: [(GamepadButton, KeyCode, Press); 5] = [
    (GamepadButton::DPadUp, KeyCode::ArrowUp, Press::Up),
    (GamepadButton::DPadDown, KeyCode::ArrowDown, Press::Down),
    (GamepadButton::DPadLeft, KeyCode::ArrowLeft, Press::Left),
    (GamepadButton::DPadRight, KeyCode::ArrowRight, Press::Right),
    (GamepadButton::South, KeyCode::Enter, Press::Choose),
];

impl Devices<'_, '_> {
    fn in_flight(&self) -> Vec<Press> {
        let pressed =
            |b, k| self.keys.just_pressed(k) || self.pads.iter().any(|p| p.just_pressed(b));
        IN_FLIGHT
            .into_iter()
            .filter(|(b, k, _)| pressed(*b, *k))
            .map(|(_, _, press)| press)
            .collect()
    }

    /// Left (-1) or right (1) is held.
    fn across(&self, flying: bool) -> f32 {
        if !flying {
            return self.actions.clamped_value(&Action::MenuNavX);
        }
        let down = |want: Press| {
            IN_FLIGHT.iter().any(|(b, k, press)| {
                *press == want && (self.keys.pressed(*k) || self.pads.iter().any(|p| p.pressed(*b)))
            })
        };
        f32::from(u8::from(down(Press::Right))) - f32::from(u8::from(down(Press::Left)))
    }
}

#[allow(clippy::too_many_arguments)]
fn work_panel(
    mut ui: ResMut<TuningPanel>,
    mut live: Live,
    mut devices: Devices,
    mut desktop: ResMut<Desktop>,
    mut menu: ResMut<ActiveMenu>,
    mut showroom: ResMut<Showroom>,
    mut clipboard: Option<ResMut<EguiClipboard>>,
    note: Res<NoteBox>,
    pose: Option<Res<CartPose>>,
    real: Res<Time<Real>>,
    mut was_up: Local<bool>,
    mut holding: Local<Option<Holding>>,
    mut measured: Local<Option<CartStyle>>,
) {
    let ui = &mut *ui;
    let time = real.elapsed_secs_f64();
    let mut presses = std::mem::take(&mut ui.presses);
    let hands = std::mem::take(&mut ui.hands);
    if !std::mem::replace(&mut ui.started, true) {
        ui.home = live.read();
        ui.now = ui.home;
    }
    let up = desktop.shows(Win::Tuning);
    let moved = devices.moved.now();
    // (First, whatever `up` is: closed has to be noted too.)
    let came = !std::mem::replace(&mut *was_up, up) && up;
    if !up {
        devices.typed.clear();
        *holding = None;
        ui.panel.typing = None;
        (ui.mouse_on, ui.in_hand) = (false, false);
        return;
    }
    let mut now = live.read();
    if came {
        ui.panel.arrive(&now, &ui.home);
    }
    // The note box has the keys while it is up.
    let noting = !note.is_closed() || showroom.note;
    let paused = *menu == ActiveMenu::Pause;
    let flying = showroom.on && !noting;
    ui.looking = flying;
    ui.in_hand =
        flying || (paused && desktop.start.is_none() && desktop.active() == Some(Win::Tuning));
    ui.mouse_on = devices.root.iter().any(|h| h.0);

    if moved && !devices.buttons.pressed(MouseButton::Left) {
        if let Some((_, on)) = devices.spots.iter().find(|(h, _)| h.0) {
            ui.panel.point_at(on.spot);
        }
    }
    if noting {
        ui.panel.typing = None;
    }
    let typing = ui.panel.typing.is_some();
    for key in devices.typed.read() {
        if !typing || key.state != ButtonState::Pressed {
            continue;
        }
        match &key.logical_key {
            Key::Backspace => ui.panel.erase(),
            Key::Character(c) => c.chars().for_each(|c| ui.panel.key(c)),
            // The desktop hears these itself.
            Key::Enter if !paused && !flying => presses.push(Press::Choose),
            Key::Escape if !paused => presses.push(Press::Back),
            _ => {}
        }
    }
    if flying {
        presses.extend(devices.in_flight());
    }

    let busy = !presses.is_empty() || !hands.is_empty();
    let mut deeds = Vec::new();
    for hand in hands {
        match hand {
            Hand::Choose(spot) => {
                ui.panel.point_at(spot);
                deeds.extend(ui.panel.choose(spot, &mut now, &ui.home));
            }
            Hand::Slide(row, f) => {
                ui.panel.finish_typing(&mut now);
                ui.panel.point_at(Spot::Row(row));
                settings::SETTINGS[row].slide_to(&mut now, f);
            }
            Hand::PutBack(row) => ui.panel.put_back(row, &mut now, &ui.home),
            Hand::Close => deeds.push(Deed::Close),
        }
    }
    for press in presses {
        if let (Press::Left | Press::Right, Some(_)) = (press, ui.panel.slider()) {
            *holding = Some(Holding {
                by: if press == Press::Left { -1 } else { 1 },
                row: ui.panel.focus,
                since: time,
                done: 0,
            });
        }
        deeds.extend(ui.panel.hear(press, &mut now, &ui.home));
    }
    let mut stepped = false;
    if let Some(h) = holding.as_mut() {
        let on =
            ui.in_hand && ui.panel.focus == h.row && devices.across(flying) * h.by as f32 > 0.5;
        match ui.panel.slider().filter(|_| on) {
            Some(s) => {
                let due = held_steps(time - h.since);
                if due > h.done {
                    s.nudge(&mut now, i64::from(h.by) * (due - h.done) as i64);
                    h.done = due;
                    stepped = true;
                }
            }
            None => *holding = None,
        }
    }

    for deed in deeds {
        match deed {
            Deed::Copy => {
                let toml = file::write(
                    &now,
                    &live.terrain,
                    live.reset.seed.0,
                    live.reset.sim.run_time,
                );
                if let Some(clipboard) = &mut clipboard {
                    clipboard.set_text(&toml);
                }
                match file::save(&toml) {
                    Ok(()) => {
                        info!("tuning copied to {}", crate::paths::tuning_file().display());
                        ui.say("Copied, and saved to the file.", time);
                    }
                    Err(e) => {
                        warn!("could not write the tuning file: {e}");
                        ui.say(format!("Copied, but the file was not written: {e}"), time);
                    }
                }
            }
            Deed::Load => match file::last_copy() {
                Ok(text) => {
                    let found;
                    (now, found) = file::read(&text, &now, &ui.home);
                    if found > 0 {
                        ui.panel.arrive(&now, &ui.home);
                        ui.say("Your last copy is back.", time);
                    } else {
                        ui.say("There is nothing to load in the file.", time);
                    }
                }
                Err(_) => ui.say("There is no copy yet.", time),
            },
            Deed::Close => desktop.close(Win::Tuning),
            Deed::Restart | Deed::Look => {}
        }
        // (What the ride does comes after the values are in the game.)
        if matches!(deed, Deed::Restart | Deed::Look | Deed::Load) {
            live.write(&now);
        }
        match deed {
            Deed::Restart => {
                if showroom.on {
                    showroom.close(time);
                }
                *menu = ActiveMenu::None;
                live.reset.restart();
                now = live.read();
                ui.say("The ride starts again.", time);
            }
            Deed::Look if showroom.on => {
                showroom.close(time);
                live.reset.set_paused(false);
            }
            Deed::Look => match pose.as_deref().filter(|_| !live.reset.crash.active()) {
                Some(pose) => {
                    *menu = ActiveMenu::None;
                    live.reset.set_paused(true);
                    showroom.open(false);
                    showroom.flight = Some(Flight::from(&beside(pose)));
                }
                None => ui.say("There is no cart to look at just now.", time),
            },
            _ => {}
        }
    }
    if busy || stepped {
        live.write(&now);
    }
    ui.panel.keep_list(&now, &ui.home);
    // (It builds the tub: only for a cart that is new.)
    if *measured != Some(now.cart) {
        *measured = Some(now.cart);
        ui.clearance = now.cart.wheel_clearance();
    }
    ui.now = now;
}

/// Where the camera stands to look at the cart: at its right side, with the cart left of the middle,
/// clear of the panel.
fn beside(pose: &CartPose) -> Transform {
    const OFF: f32 = 2.7;
    const UP: f32 = 0.75;
    const AHEAD: f32 = 0.7;
    let ahead = pose.frame.tangent.as_vec3().normalize_or(Vec3::NEG_Z);
    let right = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
    // (Looking left across the track, ahead of the cart is to the picture's right.)
    let middle = pose.body_pos + Vec3::Y * 0.45 + ahead * AHEAD;
    Transform::from_translation(middle + right * OFF + Vec3::Y * UP).looking_at(middle, Vec3::Y)
}
