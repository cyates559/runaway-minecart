//! The score card and the pause menu (SPEC §2, R4), in Bevy UI. Both are small panels with a
//! focused button: Up / Down (arrows, D-pad, stick) move the focus, Enter / A activate it, the
//! mouse hovers and clicks, and R / N / Q are hotkeys for Retry / New seed / Quit. Esc / Start
//! pause and resume; B also backs out of the pause menu. The **Seed** row (user, after R6) picks
//! a seed in-game: Left / Right step it, digits type it, Enter / A restarts with it. R14 replaces
//! these with the real menus.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use leafwing_input_manager::prelude::*;

use super::cart::{CartSim, START_S};
use super::derail::{cause_phrase, Crash, CrashPhase};
use super::input::Action;
use super::run::RunReset;
use super::tester_notes::NoteBox;
use super::world::Paused;
use crate::RunSeed;

pub struct MenusPlugin;

impl Plugin for MenusPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActiveMenu>()
            .init_resource::<MenuFocus>()
            .init_resource::<PendingClick>()
            .init_resource::<SeedEntry>()
            .add_systems(Startup, spawn_menus)
            .add_systems(
                Update,
                (
                    menu_input,
                    seed_row_input,
                    menu_mouse,
                    scripted_restart,
                    sync_menus,
                )
                    .chain()
                    .in_set(MenuSet),
            );
    }
}

/// The menus' own systems; the desktop (`super::xp`) runs after them.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MenuSet;

/// Which menu is up. `None` is gameplay (or the ragdoll show).
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActiveMenu {
    #[default]
    None,
    Pause,
    ScoreCard,
}

/// Index of the focused button on the active menu.
#[derive(Resource, Debug, Default)]
pub struct MenuFocus(pub usize);

/// A button the mouse clicked this frame (set by the click observer, consumed by `menu_mouse`).
#[derive(Resource, Debug, Default)]
struct PendingClick(Option<Entity>);

/// The seed shown on the menus' Seed row: starts at the run's seed whenever a menu opens,
/// Left / Right step it, typed digits replace it (Backspace deletes), Enter / A restarts with it.
#[derive(Resource, Debug, Default)]
pub struct SeedEntry {
    pub value: u64,
    pub typed: String,
}

impl SeedEntry {
    fn reset_to(&mut self, seed: u64) {
        self.value = seed;
        self.typed.clear();
    }

    /// A typed digit replaces the stepped value (at most 20 digits, a `u64`).
    pub fn push_digit(&mut self, d: char) {
        if self.typed.len() >= 20 {
            return;
        }
        self.typed.push(d);
        if let Ok(v) = self.typed.parse() {
            self.value = v;
        } else {
            self.typed.pop();
        }
    }

    pub fn backspace(&mut self) {
        self.typed.pop();
        self.value = self.typed.parse().unwrap_or(0);
    }

    pub fn step(&mut self, by: i64) {
        self.typed.clear();
        self.value = self.value.saturating_add_signed(by);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Resume,
    Retry,
    NewSeed,
    /// Restart with the seed on the Seed row.
    Seed,
    /// Cycle the display mode (window / fullscreen windowed / fullscreen); the label shows the
    /// current one.
    Display,
    Quit,
}

impl MenuAction {
    fn label(self) -> &'static str {
        match self {
            MenuAction::Resume => "Resume  (Esc)",
            MenuAction::Retry => "Retry seed  (R)",
            MenuAction::NewSeed => "New seed  (N)",
            MenuAction::Seed => "Seed",
            MenuAction::Display => "Display",
            MenuAction::Quit => "Quit  (Q)",
        }
    }
}

const PAUSE_ACTIONS: [MenuAction; 6] = [
    MenuAction::Resume,
    MenuAction::Retry,
    MenuAction::NewSeed,
    MenuAction::Seed,
    MenuAction::Display,
    MenuAction::Quit,
];
const SCORE_ACTIONS: [MenuAction; 4] = [
    MenuAction::Retry,
    MenuAction::NewSeed,
    MenuAction::Seed,
    MenuAction::Quit,
];

fn actions_of(menu: ActiveMenu) -> &'static [MenuAction] {
    match menu {
        ActiveMenu::None => &[],
        ActiveMenu::Pause => &PAUSE_ACTIONS,
        ActiveMenu::ScoreCard => &SCORE_ACTIONS,
    }
}

#[derive(Component)]
struct MenuRoot(ActiveMenu);

#[derive(Component)]
struct MenuTitle(ActiveMenu);

#[derive(Component)]
struct MenuBody(ActiveMenu);

#[derive(Component)]
struct MenuButton {
    menu: ActiveMenu,
    index: usize,
    action: MenuAction,
}

const PANEL_BG: Color = Color::srgba(0.08, 0.08, 0.1, 0.94);
const DIM_BG: Color = Color::srgba(0.0, 0.0, 0.0, 0.45);
const BUTTON_BG: Color = Color::srgb(0.18, 0.18, 0.21);
const BUTTON_FOCUS_BG: Color = Color::srgb(0.85, 0.62, 0.2);
const BUTTON_TEXT: Color = Color::srgb(0.92, 0.92, 0.9);
const BUTTON_FOCUS_TEXT: Color = Color::srgb(0.1, 0.08, 0.04);
const TITLE_COLOR: Color = Color::srgb(1.0, 0.85, 0.4);

const HINT: &str = "Up / Down: choose    Enter / A: select    Esc / Start / B: back    Seed row: Left / Right or type digits";

fn spawn_menus(mut commands: Commands) {
    for menu in [ActiveMenu::Pause, ActiveMenu::ScoreCard] {
        spawn_menu(&mut commands, menu);
    }
}

fn spawn_menu(commands: &mut Commands, menu: ActiveMenu) {
    let name = match menu {
        ActiveMenu::Pause => "Pause menu",
        _ => "Score card",
    };
    commands
        .spawn((
            Name::new(name),
            MenuRoot(menu),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            BackgroundColor(DIM_BG),
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(36), px(26)),
                    row_gap: px(14),
                    border: UiRect::all(px(2)),
                    min_width: px(420),
                    ..default()
                },
                BackgroundColor(PANEL_BG),
                BorderColor::all(Color::srgb(0.4, 0.36, 0.3)),
            ))
            .with_children(|panel| {
                panel.spawn((
                    MenuTitle(menu),
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(40.0),
                        ..default()
                    },
                    TextColor(TITLE_COLOR),
                    TextLayout {
                        justify: Justify::Center,
                        ..default()
                    },
                ));
                panel.spawn((
                    MenuBody(menu),
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(20.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.88, 0.88, 0.86)),
                    TextLayout {
                        justify: Justify::Center,
                        ..default()
                    },
                ));
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Stretch,
                        row_gap: px(8),
                        margin: UiRect::top(px(8)),
                        min_width: px(300),
                        ..default()
                    })
                    .with_children(|column| {
                        for (index, &action) in actions_of(menu).iter().enumerate() {
                            column
                                .spawn((
                                    MenuButton {
                                        menu,
                                        index,
                                        action,
                                    },
                                    Hovered::default(),
                                    Node {
                                        padding: UiRect::axes(px(22), px(9)),
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(px(1)),
                                        ..default()
                                    },
                                    BackgroundColor(BUTTON_BG),
                                    BorderColor::all(Color::srgb(0.3, 0.3, 0.33)),
                                ))
                                .observe(on_click)
                                .with_child((
                                    Text::new(action.label()),
                                    TextFont {
                                        font_size: FontSize::Px(21.0),
                                        ..default()
                                    },
                                    TextColor(BUTTON_TEXT),
                                ));
                        }
                    });
                panel.spawn((
                    Text::new(match menu {
                        ActiveMenu::Pause => format!(
                            "{HINT}\nX / click the left stick: the new pause screen (a try)"
                        ),
                        _ => HINT.to_string(),
                    }),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.55, 0.55, 0.55)),
                ));
            });
        });
}

/// Open a menu with its first button focused.
pub fn open_menu(menu: &mut ActiveMenu, focus: &mut MenuFocus, which: ActiveMenu) {
    *menu = which;
    focus.0 = 0;
}

/// Pause (`Esc` / Start), menu navigation and hotkeys.
#[allow(clippy::too_many_arguments)]
fn menu_input(
    actions: Single<&ActionState<Action>>,
    note: Res<NoteBox>,
    showroom: Res<super::camera::Showroom>,
    real: Res<Time<Real>>,
    entry: Res<SeedEntry>,
    mut menu: ResMut<ActiveMenu>,
    mut focus: ResMut<MenuFocus>,
    mut nav_prev: Local<f32>,
    mut reset: RunReset,
    mut exit: MessageWriter<AppExit>,
    mut display: ResMut<super::display::DisplayMode>,
    mut xp: ResMut<super::xp::XpMenus>,
) {
    // The tester's note box owns Esc / Enter / A / B while it is up, and for a moment after;
    // so does the showroom (Start / Esc leave it instead of pausing over it).
    let now = real.elapsed_secs_f64();
    if note.blocks_menus(now) || showroom.blocks_menus(now) {
        return;
    }
    let entry = &*entry;
    let current = *menu;
    let crashed = reset.crash.active();
    // The desktop of the pause screen moves its own focus; the hotkeys are the same on both.
    let desktop = current == ActiveMenu::Pause && xp.on;
    // Esc / Start: pause from gameplay (also during the ragdoll show), resume from the pause menu.
    if !desktop && actions.just_pressed(&Action::Pause) {
        match current {
            ActiveMenu::None => {
                open_menu(&mut menu, &mut focus, ActiveMenu::Pause);
                reset.set_paused(true);
                return;
            }
            ActiveMenu::Pause => {
                perform(MenuAction::Resume, entry, &mut reset, &mut menu, &mut exit);
                return;
            }
            ActiveMenu::ScoreCard => {
                // User (R4 check-in): Esc on the score card is a quick retry.
                perform(MenuAction::Retry, entry, &mut reset, &mut menu, &mut exit);
                return;
            }
        }
    }
    if current == ActiveMenu::Pause && !desktop && actions.just_pressed(&Action::MenuBack) {
        perform(MenuAction::Resume, entry, &mut reset, &mut menu, &mut exit);
        return;
    }
    // Enter / A during the ragdoll show skips the wait and opens the score card (user: for
    // power users).
    if crashed && current == ActiveMenu::None && actions.just_pressed(&Action::MenuConfirm) {
        reset.crash.phase = CrashPhase::Settled;
        open_menu(&mut menu, &mut focus, ActiveMenu::ScoreCard);
        return;
    }
    // R during the ragdoll show skips straight to a retry ("restarting is instant").
    if actions.just_pressed(&Action::Retry) && (current != ActiveMenu::None || crashed) {
        perform(MenuAction::Retry, entry, &mut reset, &mut menu, &mut exit);
        return;
    }
    if current == ActiveMenu::None {
        return;
    }
    if actions.just_pressed(&Action::NewSeed) {
        perform(MenuAction::NewSeed, entry, &mut reset, &mut menu, &mut exit);
        return;
    }
    if actions.just_pressed(&Action::Quit) {
        perform(MenuAction::Quit, entry, &mut reset, &mut menu, &mut exit);
        return;
    }
    if desktop {
        return;
    }
    if current == ActiveMenu::Pause && actions.just_pressed(&Action::MenuSwap) {
        xp.set(true);
        return;
    }
    let items = actions_of(current);
    let nav = actions.clamped_value(&Action::MenuNav);
    let up = nav > 0.5 && *nav_prev <= 0.5;
    let down = nav < -0.5 && *nav_prev >= -0.5;
    *nav_prev = nav;
    if up {
        focus.0 = (focus.0 + items.len() - 1) % items.len();
    } else if down {
        focus.0 = (focus.0 + 1) % items.len();
    }
    if actions.just_pressed(&Action::MenuConfirm) {
        if let Some(&action) = items.get(focus.0) {
            if action == MenuAction::Display {
                display.cycle();
            } else {
                perform(action, entry, &mut reset, &mut menu, &mut exit);
            }
        }
    }
}

/// The Seed row: Left / Right step the seed, digits type it, Backspace deletes. The entry
/// resets to the run's seed whenever a menu opens.
#[allow(clippy::too_many_arguments)]
fn seed_row_input(
    actions: Single<&ActionState<Action>>,
    keys: Res<ButtonInput<KeyCode>>,
    menu: Res<ActiveMenu>,
    focus: Res<MenuFocus>,
    seed: Res<RunSeed>,
    (xp, desktop): (Res<super::xp::XpMenus>, Res<super::xp::Desktop>),
    mut entry: ResMut<SeedEntry>,
    mut prev_menu: Local<ActiveMenu>,
    mut nav_prev: Local<f32>,
) {
    let current = *menu;
    if current != *prev_menu {
        *prev_menu = current;
        entry.reset_to(seed.0);
        *nav_prev = 0.0;
    }
    if current == ActiveMenu::None {
        return;
    }
    let (on_seed_row, typing) = if current == ActiveMenu::Pause && xp.on {
        (desktop.on_seed_row(), desktop.typing())
    } else {
        let on = actions_of(current).get(focus.0) == Some(&MenuAction::Seed);
        (on, on)
    };
    if !typing {
        return;
    }
    let nav = actions.clamped_value(&Action::MenuNavX);
    let right = nav > 0.5 && *nav_prev <= 0.5;
    let left = nav < -0.5 && *nav_prev >= -0.5;
    *nav_prev = nav;
    if right && on_seed_row {
        entry.step(1);
    } else if left && on_seed_row {
        entry.step(-1);
    }
    const DIGITS: [(KeyCode, KeyCode, char); 10] = [
        (KeyCode::Digit0, KeyCode::Numpad0, '0'),
        (KeyCode::Digit1, KeyCode::Numpad1, '1'),
        (KeyCode::Digit2, KeyCode::Numpad2, '2'),
        (KeyCode::Digit3, KeyCode::Numpad3, '3'),
        (KeyCode::Digit4, KeyCode::Numpad4, '4'),
        (KeyCode::Digit5, KeyCode::Numpad5, '5'),
        (KeyCode::Digit6, KeyCode::Numpad6, '6'),
        (KeyCode::Digit7, KeyCode::Numpad7, '7'),
        (KeyCode::Digit8, KeyCode::Numpad8, '8'),
        (KeyCode::Digit9, KeyCode::Numpad9, '9'),
    ];
    for (a, b, d) in DIGITS {
        if keys.just_pressed(a) || keys.just_pressed(b) {
            entry.push_digit(d);
        }
    }
    if keys.just_pressed(KeyCode::Backspace) {
        entry.backspace();
    }
}

fn on_click(click: On<PointerClick>, mut pending: ResMut<PendingClick>) {
    pending.0 = Some(click.entity);
}

/// Mouse: hovering focuses a button, clicking activates it.
#[allow(clippy::too_many_arguments)]
fn menu_mouse(
    hovered: Query<(&Hovered, &MenuButton), Changed<Hovered>>,
    buttons: Query<&MenuButton>,
    mut pending: ResMut<PendingClick>,
    entry: Res<SeedEntry>,
    mut menu: ResMut<ActiveMenu>,
    mut focus: ResMut<MenuFocus>,
    mut reset: RunReset,
    mut exit: MessageWriter<AppExit>,
    mut display: ResMut<super::display::DisplayMode>,
) {
    let current = *menu;
    for (h, button) in &hovered {
        if h.0 && button.menu == current {
            focus.0 = button.index;
        }
    }
    if let Some(entity) = pending.0.take() {
        if let Ok(button) = buttons.get(entity) {
            if button.menu == current {
                if button.action == MenuAction::Display {
                    display.cycle();
                } else {
                    perform(button.action, &entry, &mut reset, &mut menu, &mut exit);
                }
            }
        }
    }
}

/// `--restart-after <s>`: retry this many run seconds after a derail; `--pause-at <s>`: open
/// the pause menu once at that run time (smoke tests).
fn scripted_restart(
    cli: Res<crate::CliOptions>,
    mut menu: ResMut<ActiveMenu>,
    mut focus: ResMut<MenuFocus>,
    mut paused_once: Local<bool>,
    entry: Res<SeedEntry>,
    mut reset: RunReset,
    mut exit: MessageWriter<AppExit>,
) {
    if let Some(at) = cli.pause_at {
        if !*paused_once && reset.sim.run_time >= at && *menu == ActiveMenu::None {
            *paused_once = true;
            open_menu(&mut menu, &mut focus, ActiveMenu::Pause);
            reset.set_paused(true);
            return;
        }
    }
    let (Some(wait), Some(at)) = (cli.restart_after, reset.sim.derailed_at) else {
        return;
    };
    if reset.sim.run_time >= at + wait {
        perform(MenuAction::Retry, &entry, &mut reset, &mut menu, &mut exit);
    }
}

pub fn perform(
    action: MenuAction,
    entry: &SeedEntry,
    reset: &mut RunReset,
    menu: &mut ActiveMenu,
    exit: &mut MessageWriter<AppExit>,
) {
    match action {
        MenuAction::Resume => {
            *menu = ActiveMenu::None;
            reset.set_paused(false);
        }
        MenuAction::Retry => {
            *menu = ActiveMenu::None;
            reset.restart();
        }
        MenuAction::NewSeed => {
            *menu = ActiveMenu::None;
            reset.new_seed();
            reset.restart();
        }
        MenuAction::Seed => {
            *menu = ActiveMenu::None;
            info!("seed picked on the menu: {}", entry.value);
            reset.seed.0 = entry.value;
            reset.restart();
        }
        MenuAction::Quit => {
            exit.write(AppExit::Success);
        }
        // Handled by the callers, which hold the display resource; the menu stays up.
        MenuAction::Display => {}
    }
}

/// Show the active menu, fill its text and colour the focused button.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn sync_menus(
    menu: Res<ActiveMenu>,
    focus: Res<MenuFocus>,
    sim: Res<CartSim>,
    seed: Res<RunSeed>,
    crash: Res<Crash>,
    paused: Res<Paused>,
    mut roots: Query<(&MenuRoot, &mut Node)>,
    mut titles: Query<(&MenuTitle, &mut Text), Without<MenuBody>>,
    mut bodies: Query<(&MenuBody, &mut Text), Without<MenuTitle>>,
    mut buttons: Query<(&MenuButton, &mut BackgroundColor, &Children)>,
    mut texts: Query<&mut TextColor>,
    mut labels: Query<&mut Text, (Without<MenuTitle>, Without<MenuBody>)>,
    entry: Res<SeedEntry>,
    display: Res<super::display::DisplayMode>,
    xp: Res<super::xp::XpMenus>,
) {
    // The desktop stands in for the pause menu.
    let current = match *menu {
        ActiveMenu::Pause if xp.on => ActiveMenu::None,
        menu => menu,
    };
    for (root, mut node) in &mut roots {
        let want = if root.0 == current {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != want {
            node.display = want;
        }
    }
    if current == ActiveMenu::None {
        return;
    }
    let distance = (sim.cur.s_max - START_S).max(0.0).floor();
    let score = distance;
    let title = match current {
        ActiveMenu::Pause => "PAUSED".to_string(),
        _ => format!("DERAILED\n{}", cause_phrase(crash.cause)),
    };
    let body = match current {
        ActiveMenu::Pause => format!(
            "Seed {}     Distance {distance:.0} m{}",
            seed.0,
            if paused.0 { "" } else { "   (not paused?)" }
        ),
        _ => format!(
            "Distance  {distance:.0} m\nScore  {score:.0}\nSeed  {}\n\nA new seed means a new mine; a retry replays this one (R or Esc).",
            seed.0
        ),
    };
    for (t, mut text) in &mut titles {
        if t.0 == current && text.0 != title {
            text.0 = title.clone();
        }
    }
    for (b, mut text) in &mut bodies {
        if b.0 == current && text.0 != body {
            text.0 = body.clone();
        }
    }
    for (button, mut bg, children) in &mut buttons {
        if button.menu != current {
            continue;
        }
        let focused = button.index == focus.0;
        bg.0 = if focused { BUTTON_FOCUS_BG } else { BUTTON_BG };
        if matches!(button.action, MenuAction::Seed | MenuAction::Display) {
            let label = match button.action {
                MenuAction::Seed if focused => {
                    format!("Seed  {}   ◀ ▶ or type, Enter restarts", entry.value)
                }
                MenuAction::Seed => format!("Seed  {}", entry.value),
                _ => format!("Display: {}   (F11)", display.kind.label()),
            };
            for child in children.iter() {
                if let Ok(mut text) = labels.get_mut(child) {
                    if text.0 != label {
                        text.0 = label.clone();
                    }
                }
            }
        }
        for child in children.iter() {
            if let Ok(mut color) = texts.get_mut(child) {
                color.0 = if focused {
                    BUTTON_FOCUS_TEXT
                } else {
                    BUTTON_TEXT
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_card_defaults_to_retry_and_pause_to_resume() {
        assert_eq!(SCORE_ACTIONS[0], MenuAction::Retry);
        assert_eq!(PAUSE_ACTIONS[0], MenuAction::Resume);
        assert!(actions_of(ActiveMenu::None).is_empty());
        assert!(SCORE_ACTIONS.contains(&MenuAction::Seed));
        assert!(PAUSE_ACTIONS.contains(&MenuAction::Seed));
    }

    #[test]
    fn seed_entry_types_steps_and_deletes() {
        let mut e = SeedEntry::default();
        e.reset_to(42);
        e.step(1);
        assert_eq!(e.value, 43);
        e.push_digit('7');
        assert_eq!(
            e.value, 7,
            "the first typed digit replaces the stepped value"
        );
        e.push_digit('0');
        assert_eq!(e.value, 70);
        e.backspace();
        assert_eq!(e.value, 7);
        e.backspace();
        assert_eq!(e.value, 0);
        e.step(-1);
        assert_eq!(e.value, 0, "saturates at zero");
        for _ in 0..25 {
            e.push_digit('9');
        }
        assert_eq!(e.typed.len(), 19, "stops at what fits a u64");
    }
}
