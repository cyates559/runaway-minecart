//! The pause screen as an early-2000s desktop (user, 2026-12-16 and 2026-12-25: "the pause menu
//! is a window open and the camera view of the minecart should feel like the desktop
//! background"): the ride is the wallpaper, a taskbar with a Start button and a clock lies along
//! the bottom, the pause menu is a window, and the options and tools are in the Start menu.
//!
//! - [`windows`]: the window system, without drawing or devices;
//! - [`look`]: colours, letters, icons;
//! - [`view`]: what is on the screen;
//! - [`script`]: `--menu-do`, a pad, a keyboard and a mouse for runs with nobody there;
//! - here: the option, and what the pad, the keys and the mouse do.
//!
//! The old pause menu (`super::menus`) stays the one a player gets until the user has chosen:
//! `--menus xp` for one run, or X / a click of the left stick on either pause screen, which is
//! remembered (`menus = xp` in the settings file). Everything here is our own drawing.

use bevy::ecs::system::SystemParam;
use bevy::picking::pointer::PointerLocation;
use bevy::prelude::*;
use leafwing_input_manager::prelude::*;

use super::camera::Showroom;
use super::cart_model::CartStyle;
use super::display::DisplayMode;
use super::gizmos::DebugGizmos;
use super::hud::HudMode;
use super::input::Action;
use super::menus::{perform, ActiveMenu, MenuAction, MenuSet, SeedEntry};
use super::run::RunReset;
use super::tester_notes::NoteBox;
use super::tuning::TuningPanel;

mod look;
mod script;
mod view;
mod windows;

pub use windows::Desktop;
use windows::{Back, Item, Win};

pub struct XpPlugin;

impl Plugin for XpPlugin {
    fn build(&self, app: &mut App) {
        let menus = XpMenus::load(app.world().resource::<crate::CliOptions>());
        app.insert_resource(menus)
            .init_resource::<Desktop>()
            .init_resource::<Clicks>()
            .add_plugins((view::ViewPlugin, script::ScriptPlugin))
            .add_systems(Update, desktop_input.after(MenuSet).in_set(DesktopSet));
    }
}

/// What was pressed has been done; the drawing comes after it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DesktopSet;

/// Which pause screen the player gets: the desktop, or the old menu (the default for now).
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct XpMenus {
    pub on: bool,
}

impl XpMenus {
    const KEY: &'static str = "menus";

    fn load(cli: &crate::CliOptions) -> Self {
        let saved = crate::settings::get(Self::KEY);
        let which = cli.menus.as_deref().or(saved.as_deref());
        Self {
            on: which == Some("xp"),
        }
    }

    /// Change over, and remember it.
    pub fn set(&mut self, on: bool) {
        self.on = on;
        crate::settings::set(Self::KEY, if on { "xp" } else { "old" });
        info!(
            "pause screen: {}",
            if on { "the desktop" } else { "the old menu" }
        );
    }
}

/// What the mouse chose since the last frame (the observers in [`view`]).
#[derive(Resource, Debug, Default)]
pub struct Clicks(pub Vec<Click>);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Click {
    Item(Item),
    /// The small arrows beside the seed.
    Step(i64),
    /// A window's X.
    Close(Win),
}

/// What a press means on the desktop, whichever device it came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Press {
    Up,
    Down,
    Left,
    Right,
    Choose,
    Back,
    /// Straight back to the ride, whatever is open (the pad's Start).
    Resume,
    StartMenu,
    NextWindow,
    Again,
    NewRide,
    Swap,
}

/// This frame's presses. `held` is where the stick stood, so that one push is one step.
fn presses(
    actions: &ActionState<Action>,
    keys: &ButtonInput<KeyCode>,
    held: &mut Vec2,
) -> Vec<Press> {
    let mut out = Vec::new();
    let nav = Vec2::new(
        actions.clamped_value(&Action::MenuNavX),
        actions.clamped_value(&Action::MenuNav),
    );
    for (now, before, more, less) in [
        (nav.x, held.x, Press::Right, Press::Left),
        (nav.y, held.y, Press::Up, Press::Down),
    ] {
        if now > 0.5 && before <= 0.5 {
            out.push(more);
        } else if now < -0.5 && before >= -0.5 {
            out.push(less);
        }
    }
    *held = nav;
    for (action, press) in [
        (Action::MenuConfirm, Press::Choose),
        (Action::MenuBack, Press::Back),
        (Action::MenuStart, Press::StartMenu),
        (Action::MenuWindow, Press::NextWindow),
        (Action::PadRetry, Press::Again),
        (Action::PadNewSeed, Press::NewRide),
        (Action::MenuSwap, Press::Swap),
    ] {
        if actions.just_pressed(&action) {
            out.push(press);
        }
    }
    if actions.just_pressed(&Action::Pause) {
        // Esc is one step back, as B is; Start goes on with the ride.
        out.push(if keys.just_pressed(KeyCode::Escape) {
            Press::Back
        } else {
            Press::Resume
        });
    }
    out
}

/// How fast the right stick pushes a window, desktop pixels a second.
const PUSH: f32 = 520.0;

/// Everything a choice on the desktop can touch.
#[derive(SystemParam)]
struct Hands<'w, 's> {
    menu: ResMut<'w, ActiveMenu>,
    entry: ResMut<'w, SeedEntry>,
    reset: RunReset<'w, 's>,
    exit: MessageWriter<'w, AppExit>,
    display: ResMut<'w, DisplayMode>,
    hud: ResMut<'w, HudMode>,
    tuning: Option<ResMut<'w, TuningPanel>>,
    guides: ResMut<'w, DebugGizmos>,
    cart: ResMut<'w, CartStyle>,
    showroom: ResMut<'w, Showroom>,
    xp: ResMut<'w, XpMenus>,
}

impl Hands<'_, '_> {
    fn ride(&mut self, action: MenuAction) {
        perform(
            action,
            &self.entry,
            &mut self.reset,
            &mut self.menu,
            &mut self.exit,
        );
    }

    fn act(&mut self, item: Item, desktop: &mut Desktop) {
        match item {
            Item::Resume => self.ride(MenuAction::Resume),
            Item::Retry => self.ride(MenuAction::Retry),
            Item::NewSeed => self.ride(MenuAction::NewSeed),
            Item::Seed if self.entry.value == self.reset.seed.0 => desktop.open(Win::Seed),
            Item::Seed | Item::RideSeed => {
                desktop.close(Win::Seed);
                self.ride(MenuAction::Seed);
            }
            Item::Digit(d) => self.entry.push_digit(d),
            Item::Erase => self.entry.backspace(),
            Item::Balance => {
                let next = self.reset.sim.params.roll_mode.next();
                self.reset.sim.params.roll_mode = next;
                info!("roll mode → {}", next.label());
            }
            Item::NextDisplay => self.display.cycle(),
            Item::Quit => self.ride(MenuAction::Quit),
            Item::Close => {
                desktop.back();
            }
            Item::Open(win) => {
                desktop.start = None;
                desktop.open(win);
            }
            Item::Mode(kind) => self.display.set(kind),
            Item::Readout { dev } => self
                .hud
                .set(if dev { HudMode::Dev } else { HudMode::Simple }),
            Item::ToggleReadout => self.hud.toggle(),
            Item::Tuning => {
                if let Some(panel) = &mut self.tuning {
                    panel.open = !panel.open;
                }
            }
            Item::Guides => self.guides.0 = !self.guides.0,
            Item::NextCart => super::cart::next_cart_style(&mut self.cart),
            Item::LookRound => {
                // The ride stays paused; leaving the camera (Start, Esc) goes on with it.
                *self.menu = ActiveMenu::None;
                self.showroom.open(false);
            }
            Item::OldMenus => self.xp.set(false),
        }
    }
}

/// True on the frame the desktop comes up, at every pause: `was_up` has to follow it down too.
fn came_up(was_up: &mut bool, up: bool) -> bool {
    let before = std::mem::replace(was_up, up);
    up && !before
}

#[allow(clippy::too_many_arguments)]
fn desktop_input(
    actions: Single<&ActionState<Action>>,
    keys: Res<ButtonInput<KeyCode>>,
    real: Res<Time<Real>>,
    note: Res<NoteBox>,
    mut desktop: ResMut<Desktop>,
    mut clicks: ResMut<Clicks>,
    mut hands: Hands,
    mut was_up: Local<bool>,
    mut held: Local<Vec2>,
) {
    let clicked = std::mem::take(&mut clicks.0);
    let up = *hands.menu == ActiveMenu::Pause && hands.xp.on;
    let news = came_up(&mut was_up, up);
    let pressed = presses(&actions, &keys, &mut held);
    if !up {
        return;
    }
    if news {
        // The press that paused the ride is not one on the desktop.
        desktop.arrive();
        return;
    }
    let now = real.elapsed_secs_f64();
    if note.blocks_menus(now) || hands.showroom.blocks_menus(now) {
        return;
    }
    for click in clicked {
        match click {
            Click::Item(item) => hands.act(item, &mut desktop),
            Click::Step(by) => hands.entry.step(by),
            // The pause window's X leaves the pause, as the old menu's Resume.
            Click::Close(Win::Ride) => hands.ride(MenuAction::Resume),
            Click::Close(win) => desktop.close(win),
        }
    }
    for press in pressed {
        let on_pad = desktop.start.is_none() && desktop.active() == Some(Win::Seed);
        match press {
            Press::Up => desktop.up_down(-1),
            Press::Down => desktop.up_down(1),
            Press::Left => desktop.left_right(-1),
            Press::Right => desktop.left_right(1),
            Press::Choose => match desktop.focused() {
                Some(item) => hands.act(item, &mut desktop),
                None => desktop.open(Win::Ride),
            },
            Press::Back => {
                if desktop.back() == Back::Resume {
                    hands.ride(MenuAction::Resume);
                }
            }
            Press::Resume => hands.ride(MenuAction::Resume),
            Press::StartMenu => desktop.toggle_start(),
            Press::NextWindow => desktop.next(1),
            // On the number pad X takes a digit away and Y rides: a slip there must not throw
            // the ride away.
            Press::Again if on_pad => hands.act(Item::RideSeed, &mut desktop),
            Press::NewRide if on_pad => hands.act(Item::Erase, &mut desktop),
            Press::Again => hands.ride(MenuAction::Retry),
            Press::NewRide => hands.ride(MenuAction::NewSeed),
            Press::Swap => hands.xp.set(false),
        }
        if *hands.menu != ActiveMenu::Pause || !hands.xp.on {
            return;
        }
    }
    let push = actions.axis_pair(&Action::Look);
    if let (Some(win), true) = (desktop.active(), push != Vec2::ZERO) {
        let by = Vec2::new(push.x, -push.y) * PUSH * real.delta_secs();
        desktop.move_by(win, by);
    }
}

/// True for a moment after the mouse moved. A window that opens under a resting mouse must not
/// take the focus from the pad.
#[derive(SystemParam)]
struct MouseMoved<'w, 's> {
    pointers: Query<'w, 's, &'static PointerLocation>,
    last: Local<'s, Option<Vec2>>,
}

impl MouseMoved<'_, '_> {
    fn now(&mut self) -> bool {
        let at = self
            .pointers
            .iter()
            .find_map(|p| p.location.as_ref().map(|l| l.position));
        let before = std::mem::replace(&mut *self.last, at);
        before.is_some() && at != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::gamepad::{
        GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent,
        RawGamepadButtonChangedEvent, RawGamepadEvent,
    };

    /// An app with the game's own bindings and one pad.
    fn app_with_a_pad() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::input::InputPlugin,
            InputManagerPlugin::<Action>::default(),
        ))
        .add_systems(Startup, super::super::input::spawn_input_map);
        let pad = app.world_mut().spawn_empty().id();
        let connection = GamepadConnection::Connected {
            name: "pad".into(),
            vendor_id: None,
            product_id: None,
        };
        app.world_mut()
            .write_message(GamepadConnectionEvent::new(pad, connection));
        app.update();
        app.update();
        (app, pad)
    }

    /// What the desktop hears when `event` arrives.
    fn heard(app: &mut App, event: RawGamepadEvent, held: &mut Vec2) -> Vec<Press> {
        app.world_mut().write_message(event);
        app.update();
        let world = app.world_mut();
        let keys = world.resource::<ButtonInput<KeyCode>>().clone();
        let mut actions = world.query::<&ActionState<Action>>();
        presses(actions.single(world).unwrap(), &keys, held)
    }

    #[test]
    fn the_pad_reaches_everything_on_the_desktop() {
        let (mut app, pad) = app_with_a_pad();
        let mut held = Vec2::ZERO;
        use GamepadButton as B;
        for (button, want) in [
            (B::DPadUp, Press::Up),
            (B::DPadDown, Press::Down),
            (B::DPadLeft, Press::Left),
            (B::DPadRight, Press::Right),
            (B::South, Press::Choose),
            (B::East, Press::Back),
            (B::Start, Press::Resume),
            (B::LeftTrigger, Press::StartMenu),
            (B::RightTrigger, Press::NextWindow),
            (B::North, Press::Again),
            (B::West, Press::NewRide),
            (B::LeftThumb, Press::Swap),
        ] {
            let to = |v| RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(pad, button, v));
            assert_eq!(heard(&mut app, to(1.0), &mut held), [want], "{button:?}");
            assert_eq!(heard(&mut app, to(1.0), &mut held), [], "{button:?} held");
            assert_eq!(heard(&mut app, to(0.0), &mut held), [], "{button:?} let go");
        }
    }

    #[test]
    fn one_push_of_the_stick_is_one_step() {
        let (mut app, pad) = app_with_a_pad();
        let mut held = Vec2::ZERO;
        let to = |v| {
            let axis = GamepadAxis::LeftStickX;
            RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(pad, axis, v))
        };
        assert_eq!(heard(&mut app, to(1.0), &mut held), [Press::Right]);
        assert_eq!(heard(&mut app, to(0.9), &mut held), []);
        assert_eq!(heard(&mut app, to(0.0), &mut held), []);
        assert_eq!(heard(&mut app, to(-1.0), &mut held), [Press::Left]);
    }

    /// The press that pauses the ride is not one on the desktop: at the second pause it was, and
    /// ended the pause at once (user, 2026-12-25: "I can only pause once").
    #[test]
    fn every_pause_is_news_not_only_the_first() {
        let mut was_up = false;
        let news =
            [false, true, true, false, true, true, false, true].map(|up| came_up(&mut was_up, up));
        assert_eq!(news, [false, true, false, false, true, false, false, true]);
    }

    #[test]
    fn the_old_menu_stays_until_it_is_chosen_away() {
        let cli = |menus: Option<&str>| crate::CliOptions {
            menus: menus.map(String::from),
            ..Default::default()
        };
        assert!(XpMenus::load(&cli(Some("xp"))).on);
        assert!(!XpMenus::load(&cli(Some("old"))).on);
    }
}
