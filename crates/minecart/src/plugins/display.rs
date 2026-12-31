//! Display mode (user, 2026-12-16, grilled): a regular window, a borderless window over the
//! whole monitor ("fullscreen windowed") or exclusive fullscreen at the monitor's current
//! video mode. The pause menu's Display row cycles the three (so the pad can), F11 switches
//! between the window and the fullscreen kind last used, and the choice is remembered in the
//! settings file; `--window` and `--fullscreen` set the mode for one run without saving it.

use bevy::prelude::*;
use bevy::window::{
    CursorOptions, MonitorSelection, PrimaryWindow, VideoModeSelection, WindowMode,
};

pub struct DisplayPlugin;

impl Plugin for DisplayPlugin {
    fn build(&self, app: &mut App) {
        let cli = app.world().resource::<crate::CliOptions>();
        app.insert_resource(DisplayMode::load(cli))
            .add_systems(Update, (toggle_display, apply_display, hide_cursor).chain());
    }
}

/// How long after the start a remembered "Fullscreen" becomes the real one, seconds: the window has
/// been made and the Mac has slid it over the screen. The mine is still being dug then, so nobody
/// rides while the screen goes dark for the change.
const SETTLE: f32 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayKind {
    Windowed,
    /// A borderless window over the monitor at the desktop resolution.
    FullscreenWindowed,
    /// Exclusive fullscreen at the monitor's current video mode.
    Fullscreen,
}

impl DisplayKind {
    const ALL: [DisplayKind; 3] = [
        DisplayKind::Windowed,
        DisplayKind::FullscreenWindowed,
        DisplayKind::Fullscreen,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DisplayKind::Windowed => "Windowed",
            DisplayKind::FullscreenWindowed => "Fullscreen windowed",
            DisplayKind::Fullscreen => "Fullscreen",
        }
    }

    fn key(self) -> &'static str {
        match self {
            DisplayKind::Windowed => "windowed",
            DisplayKind::FullscreenWindowed => "fullscreen-windowed",
            DisplayKind::Fullscreen => "fullscreen",
        }
    }

    fn from_key(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.key() == s)
    }

    pub fn next(self) -> Self {
        let i = Self::ALL.iter().position(|k| *k == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }

    pub fn window_mode(self) -> WindowMode {
        match self {
            DisplayKind::Windowed => WindowMode::Windowed,
            DisplayKind::FullscreenWindowed => {
                WindowMode::BorderlessFullscreen(MonitorSelection::Current)
            }
            DisplayKind::Fullscreen => {
                WindowMode::Fullscreen(MonitorSelection::Current, VideoModeSelection::Current)
            }
        }
    }
}

impl DisplayKind {
    /// The mode the window is made with. Which monitor it is on is not known before it is there, and
    /// without one Bevy makes a "Fullscreen" the windowed kind and leaves it at that (seen on the
    /// Mac, `notes/rounds/mac-perf.md`, "A fault"). So it begins as that kind, and [`apply_display`]
    /// makes it the real one, the way the pause menu does.
    pub fn first_mode(self) -> WindowMode {
        match self {
            DisplayKind::Fullscreen => DisplayKind::FullscreenWindowed.window_mode(),
            kind => kind.window_mode(),
        }
    }
}

/// The current display mode and the fullscreen kind F11 returns to.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayMode {
    pub kind: DisplayKind,
    pub last_fullscreen: DisplayKind,
    /// Set by a `--window` / `--fullscreen` flag: the mode is for this run only until the
    /// player changes it.
    pub from_cli: bool,
}

impl DisplayMode {
    const KEY: &'static str = "display";
    const KEY_FULL: &'static str = "fullscreen_kind";

    /// The saved mode, overridden for this run by `--fullscreen` or `--window`.
    pub fn load(cli: &crate::CliOptions) -> Self {
        let saved = crate::settings::get(Self::KEY)
            .and_then(|v| DisplayKind::from_key(&v))
            .unwrap_or(DisplayKind::Windowed);
        let last_fullscreen = crate::settings::get(Self::KEY_FULL)
            .and_then(|v| DisplayKind::from_key(&v))
            .filter(|k| *k != DisplayKind::Windowed)
            .unwrap_or(if saved == DisplayKind::Windowed {
                DisplayKind::FullscreenWindowed
            } else {
                saved
            });
        let (kind, from_cli) = if cli.fullscreen {
            (last_fullscreen, true)
        } else if cli.window.is_some() {
            (DisplayKind::Windowed, true)
        } else {
            (saved, false)
        };
        Self {
            kind,
            last_fullscreen,
            from_cli,
        }
    }

    /// Switch to `kind` and remember it.
    pub fn set(&mut self, kind: DisplayKind) {
        self.kind = kind;
        if kind != DisplayKind::Windowed {
            self.last_fullscreen = kind;
        }
        self.from_cli = false;
        crate::settings::set(Self::KEY, kind.key());
        crate::settings::set(Self::KEY_FULL, self.last_fullscreen.key());
        info!("display: {}", kind.label());
    }

    /// The pause menu's Display row: Windowed → Fullscreen windowed → Fullscreen → Windowed.
    pub fn cycle(&mut self) {
        self.set(self.kind.next());
    }

    /// F11: the window ↔ the fullscreen kind last used.
    pub fn toggle(&mut self) {
        if self.kind == DisplayKind::Windowed {
            self.set(self.last_fullscreen);
        } else {
            self.set(DisplayKind::Windowed);
        }
    }
}

fn toggle_display(keys: Res<ButtonInput<KeyCode>>, mut mode: ResMut<DisplayMode>) {
    if keys.just_pressed(KeyCode::F11) {
        mode.toggle();
    }
}

/// The window in the mode that was chosen: at once when it changes, and the one the game started with
/// after [`SETTLE`].
fn apply_display(
    mode: Res<DisplayMode>,
    real: Res<Time<Real>>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut settled: Local<bool>,
) {
    let chosen = mode.is_changed() && !mode.is_added();
    let due = !*settled && real.elapsed_secs() >= SETTLE;
    if !chosen && !due {
        return;
    }
    *settled = true;
    let want = mode.kind.window_mode();
    if window.mode != want {
        window.mode = want;
        info!("the window is now: {}", mode.kind.label());
    }
}

/// The mouse pointer is hidden in either fullscreen mode while nothing on screen takes the
/// mouse (user, 2026-12-18: "hide the mouse in fullscreen (unless a menu is showing)"): it
/// shows with the pause menu, the score card, the note box and the F2 panel, and always in a
/// window.
fn hide_cursor(
    mode: Res<DisplayMode>,
    menu: Res<super::menus::ActiveMenu>,
    note: Option<Res<super::tester_notes::NoteBox>>,
    desktop: Option<Res<super::xp::Desktop>>,
    mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
) {
    let want = cursor_shown(
        mode.kind,
        *menu != super::menus::ActiveMenu::None,
        note.is_some_and(|n| !n.is_closed()),
        desktop.is_some_and(|d| d.shows(super::xp::Win::Tuning)),
    );
    if cursor.visible != want {
        cursor.visible = want;
    }
}

fn cursor_shown(kind: DisplayKind, menu: bool, note: bool, panel: bool) -> bool {
    kind == DisplayKind::Windowed || menu || note || panel
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pointer_hides_in_fullscreen_unless_something_takes_the_mouse() {
        for kind in [DisplayKind::FullscreenWindowed, DisplayKind::Fullscreen] {
            assert!(!cursor_shown(kind, false, false, false));
            assert!(cursor_shown(kind, true, false, false));
            assert!(cursor_shown(kind, false, true, false));
            assert!(cursor_shown(kind, false, false, true));
        }
        assert!(cursor_shown(DisplayKind::Windowed, false, false, false));
    }

    /// A remembered "Fullscreen" is the real one soon after the start, and what the player chooses
    /// before that holds.
    #[test]
    fn a_remembered_fullscreen_becomes_the_real_one() {
        let start = |kind: DisplayKind| {
            let mut app = App::new();
            app.insert_resource(DisplayMode {
                kind,
                last_fullscreen: DisplayKind::Fullscreen,
                from_cli: true,
            })
            .init_resource::<Time<Real>>()
            .add_systems(Update, apply_display);
            let mode = kind.first_mode();
            let window = Window { mode, ..default() };
            app.world_mut().spawn((window, PrimaryWindow));
            app
        };
        let after = |app: &mut App, secs: f32| {
            let step = std::time::Duration::from_secs_f32(secs);
            app.world_mut()
                .resource_mut::<Time<Real>>()
                .advance_by(step);
            app.update();
            let mut windows = app.world_mut().query::<&Window>();
            windows.single(app.world()).expect("the window").mode
        };
        let real = DisplayKind::Fullscreen.window_mode();
        for kind in DisplayKind::ALL {
            // Never asked for before there is a monitor.
            assert!(!matches!(kind.first_mode(), WindowMode::Fullscreen(..)));
            let mut app = start(kind);
            assert_eq!(after(&mut app, 0.1), kind.first_mode());
            assert_eq!(after(&mut app, SETTLE), kind.window_mode());
        }
        let mut app = start(DisplayKind::Windowed);
        after(&mut app, 0.1);
        app.world_mut().resource_mut::<DisplayMode>().kind = DisplayKind::Fullscreen;
        assert_eq!(after(&mut app, 0.1), real, "chosen early, at once");
        app.world_mut().resource_mut::<DisplayMode>().kind = DisplayKind::Windowed;
        assert_eq!(after(&mut app, 0.1), WindowMode::Windowed);
        assert_eq!(after(&mut app, SETTLE), WindowMode::Windowed);
    }

    #[test]
    fn the_display_row_cycles_and_f11_returns_to_the_last_fullscreen_kind() {
        assert_eq!(
            DisplayKind::Windowed.next(),
            DisplayKind::FullscreenWindowed
        );
        assert_eq!(
            DisplayKind::FullscreenWindowed.next(),
            DisplayKind::Fullscreen
        );
        assert_eq!(DisplayKind::Fullscreen.next(), DisplayKind::Windowed);
        for k in DisplayKind::ALL {
            assert_eq!(DisplayKind::from_key(k.key()), Some(k));
        }
        assert_eq!(DisplayKind::from_key("sideways"), None);
    }
}
