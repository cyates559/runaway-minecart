//! Input bindings (SPEC §3) through leafwing-input-manager, plus the keyboard lean ramp.

use bevy::prelude::*;
use leafwing_input_manager::prelude::*;
use minecart_sim::CartInput;

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(InputManagerPlugin::<Action>::default())
            .init_resource::<PlayerInput>()
            .init_resource::<InputTuning>()
            .add_systems(Startup, spawn_input_map)
            .add_systems(FixedUpdate, sample_input.in_set(InputSet));
    }
}

/// Runs first in `FixedUpdate`; the cart step reads [`PlayerInput`] after it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InputSet;

#[derive(Actionlike, PartialEq, Eq, Clone, Copy, Hash, Debug, Reflect)]
pub enum Action {
    /// Digital lean (A/D, arrows, gamepad D-pad): a virtual axis that is ramped to feel analog.
    #[actionlike(Axis)]
    LeanKeys,
    /// Gamepad lean: left stick X, used proportionally.
    #[actionlike(Axis)]
    LeanStick,
    /// Analog on the LEFT trigger (racing convention: LT brake, RT gas; user 2026-12-11), digital on keys.
    Brake,
    /// Esc / Start: pause, and resume from the pause menu.
    Pause,
    /// Menus (R4): Up / Down on the arrows, D-pad and left stick move the focus.
    #[actionlike(Axis)]
    MenuNav,
    /// Enter / gamepad A (South): activate the focused menu button.
    MenuConfirm,
    /// Gamepad B (East): back out of the pause menu.
    MenuBack,
    /// R: retry the seed (score card, pause menu, or during the ragdoll show).
    Retry,
    /// N: new seed (menus only).
    NewSeed,
    /// Q: quit (menus only).
    Quit,
    /// Menus: Left / Right (arrows, D-pad, left stick) adjust the seed row.
    #[actionlike(Axis)]
    MenuNavX,
    /// The desktop of the pause screen (`super::xp`): S / LB opens the Start menu.
    MenuStart,
    /// W / RB: the next window to the front.
    MenuWindow,
    /// X / a click of the left stick: the old menus and the desktop change places.
    MenuSwap,
    /// Pad Y and X on the desktop: same ride again, new ride (the keys have R and N).
    PadRetry,
    PadNewSeed,
    /// F8 / pad Back (View): flag a moment for the tester notes (freeze, screenshot, note box).
    Flag,
    /// Tab: toggle `RollMode` between the two player modes (keyboard only; the user wants no
    /// pad button spent on it, 2026-12-04).
    CycleRollMode,
    /// Free look (user, 2026-12-12): right stick, or I / J / K / L. In play it swings the chase
    /// camera round the cart and springs back. (In F5 and under the note box the camera flies and
    /// reads the pad and the keys itself: `fly`; the zoom does too: `ride_cam`.)
    #[actionlike(DualAxis)]
    Look,
}

/// Keyboard lean ramp rate `lean_ramp_rate`, per second (SPEC §16).
pub const LEAN_RAMP_RATE: f64 = 3.0;
/// Below this stick deflection the keyboard ramp drives the lean.
const STICK_DEADZONE: f32 = 0.08;

/// Live-tunable input constants (tuning panel).
#[derive(Resource, Debug, Clone, Copy)]
pub struct InputTuning {
    pub lean_ramp_rate: f64,
}

impl Default for InputTuning {
    fn default() -> Self {
        Self {
            lean_ramp_rate: LEAN_RAMP_RATE,
        }
    }
}

/// Player input as the sim sees it, plus HUD facts.
#[derive(Resource, Debug, Clone, Default)]
pub struct PlayerInput {
    pub cart: CartInput,
    /// Raw keyboard axis before ramping, for the HUD.
    pub keys_raw: f32,
    pub stick_raw: f32,
    pub gamepad_connected: bool,
    /// Name of the connected pad and the last raw button Bevy reported for it, for mapping
    /// problems (the user's Xbox 360 pad reports Start on the wrong button).
    pub gamepad_name: String,
    pub last_pad_button: String,
}

pub fn spawn_input_map(mut commands: Commands) {
    // The user's pad reports the sticks' Y axes upside down on macOS through the SDL mapping
    // (menu up/down was backwards, 2026-12-12); on Windows the pad is read through XInput with
    // the normal sign, and the same inversion made it backwards there (R6). Lean uses only the
    // X axis, so these are the only places the sign matters.
    let macos = cfg!(target_os = "macos");
    let menu_stick_y = GamepadControlAxis::LEFT_Y.with_deadzone_symmetric(0.3);
    let menu_stick_y = if macos {
        menu_stick_y.with_processor(AxisProcessor::Inverted)
    } else {
        menu_stick_y
    };
    let look_stick = GamepadStick::RIGHT.with_deadzone_symmetric(0.15);
    let look_stick = if macos {
        look_stick.inverted_y()
    } else {
        look_stick
    };
    let mut map = InputMap::default()
        .with_axis(Action::LeanKeys, VirtualAxis::ad())
        .with_axis(
            Action::LeanStick,
            GamepadControlAxis::LEFT_X.with_deadzone_symmetric(STICK_DEADZONE),
        )
        .with(Action::Brake, KeyCode::KeyS)
        .with(Action::Brake, KeyCode::ArrowDown)
        .with(Action::Brake, KeyCode::Space)
        .with(Action::Brake, GamepadButton::LeftTrigger2)
        .with(Action::Pause, KeyCode::Escape)
        .with(Action::Pause, GamepadButton::Start)
        .with(Action::MenuConfirm, KeyCode::Enter)
        .with(Action::MenuConfirm, GamepadButton::South)
        .with(Action::MenuBack, GamepadButton::East)
        .with(Action::Retry, KeyCode::KeyR)
        .with(Action::NewSeed, KeyCode::KeyN)
        .with(Action::Quit, KeyCode::KeyQ)
        .with(Action::MenuStart, KeyCode::KeyS)
        .with(Action::MenuStart, GamepadButton::LeftTrigger)
        .with(Action::MenuWindow, KeyCode::KeyW)
        .with(Action::MenuWindow, GamepadButton::RightTrigger)
        .with(Action::MenuSwap, KeyCode::KeyX)
        .with(Action::MenuSwap, GamepadButton::LeftThumb)
        .with(Action::PadRetry, GamepadButton::North)
        .with(Action::PadNewSeed, GamepadButton::West)
        .with(Action::Flag, KeyCode::F8)
        .with(Action::Flag, GamepadButton::Select)
        .with_axis(Action::MenuNavX, VirtualAxis::horizontal_arrow_keys())
        .with_axis(
            Action::MenuNavX,
            GamepadControlAxis::LEFT_X.with_deadzone_symmetric(0.5),
        )
        .with_axis(Action::MenuNav, VirtualAxis::vertical_arrow_keys())
        .with_axis(Action::MenuNav, menu_stick_y)
        .with(Action::CycleRollMode, KeyCode::Tab)
        .with_dual_axis(Action::Look, look_stick)
        .with_dual_axis(
            Action::Look,
            VirtualDPad::new(KeyCode::KeyI, KeyCode::KeyK, KeyCode::KeyJ, KeyCode::KeyL),
        );
    map.insert_axis(Action::MenuNav, VirtualAxis::dpad_y());
    map.insert_axis(Action::MenuNavX, VirtualAxis::dpad_x());
    map.insert_axis(Action::LeanKeys, VirtualAxis::horizontal_arrow_keys());
    // Every cart control has a gamepad binding (user, 2026-12-04): the D-pad is a digital lean
    // that goes through the same ramp as the keys.
    map.insert_axis(Action::LeanKeys, VirtualAxis::dpad_x());
    commands.spawn((
        Name::new("Player input"),
        map,
        ActionState::<Action>::default(),
    ));
}

/// Keyboard / D-pad lean ramps toward ±1 at `lean_ramp_rate` and drifts back to 0 when released
/// (SPEC §3). A deflected stick overrides the ramp with its proportional value.
fn sample_input(
    actions: Single<&ActionState<Action>>,
    gamepads: Query<(&Gamepad, Option<&Name>)>,
    time: Res<Time<Fixed>>,
    tuning: Res<InputTuning>,
    mut input: ResMut<PlayerInput>,
    mut axis_active: Local<[bool; 3]>,
) {
    let dt = time.delta_secs_f64();
    let keys = actions.clamped_value(&Action::LeanKeys);
    let stick = actions.clamped_value(&Action::LeanStick);
    input.keys_raw = keys;
    input.stick_raw = stick;
    input.gamepad_connected = !gamepads.is_empty();
    if let Some((pad, name)) = gamepads.iter().next() {
        input.gamepad_name = name.map(|n| n.to_string()).unwrap_or_default();
        for button in pad.get_just_pressed() {
            input.last_pad_button = format!("{button:?}");
            info!("gamepad button {button:?} ({})", input.gamepad_name);
            log_pad_event(&format!("{} button {button:?}\n", input.gamepad_name));
        }
        // Axes are logged once when they pass half deflection, not every step.
        for (i, axis) in [
            GamepadAxis::LeftStickX,
            GamepadAxis::RightZ,
            GamepadAxis::LeftZ,
        ]
        .into_iter()
        .enumerate()
        {
            let v = pad.get(axis).unwrap_or(0.0);
            let active = v.abs() > 0.5;
            if active && !axis_active[i] {
                log_pad_event(&format!("{} axis {axis:?} = {v:.2}\n", input.gamepad_name));
            }
            axis_active[i] = active;
        }
    }

    let lean = if stick.abs() > STICK_DEADZONE {
        stick as f64
    } else {
        let target = keys as f64;
        let cur = input.cart.lean;
        let step = tuning.lean_ramp_rate * dt;
        if (target - cur).abs() <= step {
            target
        } else {
            cur + (target - cur).signum() * step
        }
    };
    input.cart.lean = lean.clamp(-1.0, 1.0);
    input.cart.brake = actions.clamped_button_value(&Action::Brake).clamp(0.0, 1.0) as f64;
}

/// Raw pad events are appended so a pane can read them after the user's run (the pane cannot
/// see the terminal). The file is small, under `target/` (see `paths::pad_log`).
fn log_pad_event(line: &str) {
    use std::io::Write;
    let path = crate::paths::pad_log();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = f.write_all(line.as_bytes());
    }
}
