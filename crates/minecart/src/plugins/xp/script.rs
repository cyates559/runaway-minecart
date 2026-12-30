//! `--menu-do <step,step,...>`: hands for a run with nobody there. The steps begin half a second
//! after the first pause or crash and come a quarter of a second apart, each let go before the next. They
//! go in where a device's own would (the pad's raw messages, the keyboard's, the pointer's), so
//! what works here works on the pad.
//!
//! | step | is |
//! |---|---|
//! | `a b x y lb rb l3 start up down left right` | a button of the pad |
//! | `hold:a` `free:a` | the same button kept down over the steps between |
//! | `push:x:y` | the right stick, until the next step |
//! | `key:t` `key:7` `key:esc` `key:enter` | a key |
//! | `hover:x:y` `click:x:y` `press` `release` | the mouse, in the desktop's own pixels; `hover` before a `click` |
//! | `wait` | nothing |
//! | `shot` | a picture, `menu-01.png` and on, in `--shot-dir` |
//! | `quit` | the end |

use bevy::camera::RenderTarget;
use bevy::input::gamepad::{
    GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent,
    RawGamepadButtonChangedEvent, RawGamepadEvent,
};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::ButtonState;
use bevy::picking::pointer::{Location, PointerAction, PointerId, PointerInput};
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowRef};
use leafwing_input_manager::prelude::*;

use crate::plugins::derail::Crash;
use crate::plugins::input::Action;
use crate::plugins::menus::ActiveMenu;

pub struct ScriptPlugin;

impl Plugin for ScriptPlugin {
    fn build(&self, app: &mut App) {
        let cli = app.world().resource::<crate::CliOptions>();
        let Some(steps) = &cli.menu_do else { return };
        let steps = steps.split(',').map(|s| s.trim().to_string()).collect();
        app.insert_resource(Script { steps, ..default() })
            .add_systems(First, play);
    }
}

#[derive(Resource, Default)]
struct Script {
    steps: Vec<String>,
    at: usize,
    /// Real time of the next step; `None` until the first pause or crash.
    next: Option<f64>,
    pad: Option<Entity>,
    /// What is still down: let go before the next step.
    down: Vec<Down>,
    pointer: Vec2,
    shots: u32,
}

enum Down {
    Button(GamepadButton),
    Stick,
    Key(KeyCode),
    /// The mouse button, over this spot.
    Mouse(Vec2),
}

const FIRST: f64 = 0.5;
const STEP: f64 = 0.25;

fn button(name: &str) -> Option<GamepadButton> {
    Some(match name {
        "a" => GamepadButton::South,
        "b" => GamepadButton::East,
        "x" => GamepadButton::West,
        "y" => GamepadButton::North,
        "lb" => GamepadButton::LeftTrigger,
        "rb" => GamepadButton::RightTrigger,
        "l3" => GamepadButton::LeftThumb,
        "start" => GamepadButton::Start,
        "up" => GamepadButton::DPadUp,
        "down" => GamepadButton::DPadDown,
        "left" => GamepadButton::DPadLeft,
        "right" => GamepadButton::DPadRight,
        _ => return None,
    })
}

fn key(name: &str) -> Option<KeyCode> {
    Some(match name {
        "t" => KeyCode::KeyT,
        "w" => KeyCode::KeyW,
        "r" => KeyCode::KeyR,
        "n" => KeyCode::KeyN,
        "." => KeyCode::Period,
        "f2" => KeyCode::F2,
        "f8" => KeyCode::F8,
        "tab" => KeyCode::Tab,
        "esc" => KeyCode::Escape,
        "enter" => KeyCode::Enter,
        "back" => KeyCode::Backspace,
        "up" => KeyCode::ArrowUp,
        "down" => KeyCode::ArrowDown,
        "left" => KeyCode::ArrowLeft,
        "right" => KeyCode::ArrowRight,
        _ => {
            return name
                .parse()
                .ok()
                .and_then(|n: usize| DIGITS.get(n).copied())
        }
    })
}

const DIGITS: [KeyCode; 10] = [
    KeyCode::Digit0,
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];

/// What a typed number hears: the digits, the point, Backspace, Enter and Esc.
fn logical(key: KeyCode) -> Key {
    match key {
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Enter => Key::Enter,
        KeyCode::Escape => Key::Escape,
        KeyCode::Period => Key::Character(".".into()),
        _ => match DIGITS.iter().position(|d| *d == key) {
            Some(n) => Key::Character(n.to_string().into()),
            None => Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
        },
    }
}

#[allow(clippy::too_many_arguments)]
fn play(
    mut script: ResMut<Script>,
    menu: Res<ActiveMenu>,
    crash: Res<Crash>,
    real: Res<Time<Real>>,
    cli: Res<crate::CliOptions>,
    window: Single<(Entity, &Window), With<PrimaryWindow>>,
    mut pads: MessageWriter<RawGamepadEvent>,
    mut connections: MessageWriter<GamepadConnectionEvent>,
    mut keys: MessageWriter<KeyboardInput>,
    mut mouse: MessageWriter<PointerInput>,
    mut exit: MessageWriter<AppExit>,
    mut maps: Query<&mut InputMap<Action>>,
    mut commands: Commands,
) {
    let now = real.elapsed_secs_f64();
    let (window, size) = (window.0, Vec2::new(window.1.width(), window.1.height()));
    let script = &mut *script;
    let Some(next) = script.next else {
        if *menu != ActiveMenu::None || crash.active() {
            script.next = Some(now + FIRST);
            let pad = commands.spawn_empty().id();
            script.pad = Some(pad);
            // The bindings hear the first pad there is, which may be a real one on the desk.
            for mut map in &mut maps {
                map.set_gamepad(pad);
            }
            let connection = GamepadConnection::Connected {
                name: "scripted pad".into(),
                vendor_id: None,
                product_id: None,
            };
            connections.write(GamepadConnectionEvent::new(pad, connection));
        }
        return;
    };
    let Some(pad) = script.pad else { return };
    let mut stick = |x: f32, y: f32| {
        for (axis, v) in [(GamepadAxis::RightStickX, x), (GamepadAxis::RightStickY, y)] {
            let moved = RawGamepadAxisChangedEvent::new(pad, axis, v);
            pads.write(RawGamepadEvent::Axis(moved));
        }
    };
    let mut press_key = |key_code: KeyCode, state: ButtonState| {
        keys.write(KeyboardInput {
            key_code,
            logical_key: logical(key_code),
            state,
            text: None,
            repeat: false,
            window,
        });
    };
    let target = RenderTarget::Window(WindowRef::Primary)
        .normalize(Some(window))
        .expect("the primary window");
    let mut point = |position: Vec2, action: PointerAction| {
        let location = Location {
            target: target.clone(),
            position,
        };
        mouse.write(PointerInput::new(PointerId::Mouse, location, action));
    };
    // Half-way to the next step, let go.
    if now >= next - STEP / 2.0 {
        for down in script.down.drain(..) {
            match down {
                Down::Button(b) => {
                    let up = RawGamepadButtonChangedEvent::new(pad, b, 0.0);
                    pads_button(&mut commands, up);
                }
                Down::Stick => stick(0.0, 0.0),
                Down::Key(k) => press_key(k, ButtonState::Released),
                Down::Mouse(at) => point(at, PointerAction::Release(PointerButton::Primary)),
            }
        }
    }
    if now < next || script.at >= script.steps.len() {
        return;
    }
    let step = script.steps[script.at].clone();
    script.at += 1;
    script.next = Some(now + STEP);
    let (name, rest) = step.split_once(':').unwrap_or((&step, ""));
    let numbers: Vec<f32> = rest.split(':').filter_map(|v| v.parse().ok()).collect();
    let spot = |i: usize| {
        let v = |i: usize| numbers.get(i).copied().unwrap_or(0.0);
        // (The desktop's own pixels over the ride too, where only the tuning panel has them.)
        Vec2::new(v(i), v(i + 1)) * super::look::scale(size)
    };
    if let Some(b) = button(name) {
        pads_button(
            &mut commands,
            RawGamepadButtonChangedEvent::new(pad, b, 1.0),
        );
        script.down.push(Down::Button(b));
        return;
    }
    if let ("hold" | "free", Some(b)) = (name, button(rest)) {
        let v = if name == "hold" { 1.0 } else { 0.0 };
        pads_button(&mut commands, RawGamepadButtonChangedEvent::new(pad, b, v));
        return;
    }
    match name {
        "push" => {
            stick(numbers[0], numbers[1]);
            script.down.push(Down::Stick);
        }
        "key" => match key(rest) {
            Some(k) => {
                press_key(k, ButtonState::Pressed);
                script.down.push(Down::Key(k));
            }
            None => error!("--menu-do: no key {rest}"),
        },
        "hover" => {
            let delta = spot(0) - std::mem::replace(&mut script.pointer, spot(0));
            point(spot(0), PointerAction::Move { delta });
        }
        "click" => {
            let at = spot(0);
            // On the spot already (a `hover` before it): the pointer needs a frame to arrive.
            point(at, PointerAction::Press(PointerButton::Primary));
            script.down.push(Down::Mouse(at));
        }
        // A drag, with a `hover` between: a press and a move in one frame would press where the
        // move ends.
        "press" => point(script.pointer, PointerAction::Press(PointerButton::Primary)),
        "release" => point(
            script.pointer,
            PointerAction::Release(PointerButton::Primary),
        ),
        "shot" => {
            script.shots += 1;
            let name = format!("menu-{:02}.png", script.shots);
            std::fs::create_dir_all(&cli.shot_dir).ok();
            let path = std::path::Path::new(&cli.shot_dir).join(name);
            crate::plugins::shots::take(&mut commands, Some(path), None);
        }
        "wait" => {}
        "quit" => {
            exit.write(AppExit::Success);
        }
        _ => error!("--menu-do: no step {step}"),
    }
}

fn pads_button(commands: &mut Commands, event: RawGamepadButtonChangedEvent) {
    commands.write_message(RawGamepadEvent::Button(event));
}
