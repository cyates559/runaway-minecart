//! The score card (SPEC §2, R4), in Bevy UI: a small panel with a focused button. Up / Down (arrows,
//! D-pad, stick) move the focus, Enter / A activate it, the mouse hovers and clicks, and R / N / Q
//! (Y and X on the pad) are hotkeys for Retry / New seed / Quit, on the pause screen too. Its
//! **Seed** row (user, after R6) picks a seed in-game: Left / Right step it, digits type it and Enter
//! restarts with it; A opens its digits for the pad (user, 2026-12-29; `super::seed_entry`). Its
//! **Balance** row is easy or hard for the next ride, and the score names the easiest mode ridden
//! in (user, 2026-12-29). R14
//! replaces it with the real one.
//!
//! Esc / Start pause the ride here; what is on the paused screen is the desktop (`super::xp`), which
//! took the old pause menu's place (user, 2026-12-25).

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use leafwing_input_manager::prelude::*;

use super::balance;
use super::cart::{CartSim, START_S};
use super::derail::{cause_phrase, Crash, CrashPhase};
use super::input::Action;
use super::run::RunReset;
use super::seed_entry::SeedEntry;
use super::tester_notes::NoteBox;
use super::xp::{held_steps, presses, Press};
use crate::RunSeed;

pub struct MenusPlugin;

impl Plugin for MenusPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActiveMenu>()
            .init_resource::<MenuFocus>()
            .init_resource::<PendingClick>()
            .init_resource::<SeedEntry>()
            .add_systems(Startup, spawn_score_card)
            .add_systems(
                Update,
                (
                    menu_input,
                    seed_typing,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Resume,
    Retry,
    NewSeed,
    /// Restart with the seed on the Seed row.
    Seed,
    /// Easy or hard, the other one; on the score card for the next ride.
    Balance,
    Quit,
}

impl MenuAction {
    fn label(self) -> &'static str {
        match self {
            MenuAction::Resume => "Resume  (Esc)",
            MenuAction::Retry => "Retry seed  (Y / R)",
            MenuAction::NewSeed => "New seed  (X / N)",
            MenuAction::Seed => "Seed",
            MenuAction::Balance => "Balance",
            MenuAction::Quit => "Quit  (Q)",
        }
    }
}

const SCORE_ACTIONS: [MenuAction; 5] = [
    MenuAction::Retry,
    MenuAction::NewSeed,
    MenuAction::Seed,
    MenuAction::Balance,
    MenuAction::Quit,
];

#[derive(Component)]
struct MenuRoot;

#[derive(Component)]
struct MenuTitle;

#[derive(Component)]
struct MenuBody;

#[derive(Component)]
struct MenuHint;

/// The two pieces of the Seed row's text after its first: the picked digit, and what follows it.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum SeedPart {
    Picked,
    After,
}

#[derive(Component)]
struct MenuButton {
    index: usize,
    action: MenuAction,
}

const HINT_WIDTH: f32 = 940.0;
const PANEL_BG: Color = Color::srgba(0.08, 0.08, 0.1, 0.94);
const DIM_BG: Color = Color::srgba(0.0, 0.0, 0.0, 0.45);
const BUTTON_BG: Color = Color::srgb(0.18, 0.18, 0.21);
const BUTTON_FOCUS_BG: Color = Color::srgb(0.85, 0.62, 0.2);
const BUTTON_TEXT: Color = Color::srgb(0.92, 0.92, 0.9);
const BUTTON_FOCUS_TEXT: Color = Color::srgb(0.1, 0.08, 0.04);
const TITLE_COLOR: Color = Color::srgb(1.0, 0.85, 0.4);

/// The line at the bottom: what the buttons do where the focus is.
fn hint(on: Option<&MenuAction>, digits_open: bool) -> &'static str {
    if digits_open {
        "Left / Right: which digit    Up / Down: change it    X: take it away    A / Enter: ride it    B / Esc: back"
    } else if on == Some(&MenuAction::Seed) {
        "Left / Right: one less, one more    A: pick its digits    On the keyboard: type it, Enter rides it"
    } else if on == Some(&MenuAction::Balance) {
        "A / Enter: easy or hard, for the next ride"
    } else {
        "Up / Down: choose    A / Enter: select    Start / Esc: the same ride again"
    }
}

fn spawn_score_card(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Score card"),
            MenuRoot,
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
                    MenuTitle,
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
                    MenuBody,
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
                        for (index, &action) in SCORE_ACTIONS.iter().enumerate() {
                            column
                                .spawn((
                                    MenuButton { index, action },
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
                                .with_children(|button| {
                                    let font = || TextFont {
                                        font_size: FontSize::Px(21.0),
                                        ..default()
                                    };
                                    let mut label = button.spawn((
                                        Text::new(action.label()),
                                        font(),
                                        TextColor(BUTTON_TEXT),
                                    ));
                                    if action == MenuAction::Seed {
                                        for part in [SeedPart::Picked, SeedPart::After] {
                                            label.with_child((
                                                part,
                                                TextSpan::default(),
                                                font(),
                                                TextBackgroundColor(Color::NONE),
                                            ));
                                        }
                                    }
                                });
                        }
                    });
                panel.spawn((
                    MenuHint,
                    Text::new(""),
                    // One width for all it says, so that the card keeps its own.
                    Node {
                        width: px(HINT_WIDTH),
                        ..default()
                    },
                    TextLayout {
                        justify: Justify::Center,
                        ..default()
                    },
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

/// Pause (`Esc` / Start), the score card and the hotkeys.
#[allow(clippy::too_many_arguments)]
fn menu_input(
    actions: Single<&ActionState<Action>>,
    keys: Res<ButtonInput<KeyCode>>,
    note: Res<NoteBox>,
    showroom: Res<super::camera::Showroom>,
    real: Res<Time<Real>>,
    mut entry: ResMut<SeedEntry>,
    mut menu: ResMut<ActiveMenu>,
    mut focus: ResMut<MenuFocus>,
    mut held: Local<Vec2>,
    mut erasing: Local<Option<Erasing>>,
    mut reset: RunReset,
    mut exit: MessageWriter<AppExit>,
) {
    let pressed = presses(&actions, &keys, &mut held);
    // The tester's note box owns Esc / Enter / A / B while it is up, and for a moment after;
    // so does the showroom (Start / Esc leave it instead of pausing over it).
    let now = real.elapsed_secs_f64();
    if note.blocks_menus(now) || showroom.blocks_menus(now) {
        return;
    }
    let current = *menu;
    let crashed = reset.crash.active();
    // Esc / Start: pause from gameplay (also during the ragdoll show).
    if current == ActiveMenu::None && actions.just_pressed(&Action::Pause) {
        open_menu(&mut menu, &mut focus, ActiveMenu::Pause);
        reset.set_paused(true);
        return;
    }
    // Enter / A during the ragdoll show skips the wait and opens the score card (user: for
    // power users).
    if crashed && current == ActiveMenu::None && actions.just_pressed(&Action::MenuConfirm) {
        reset.crash.phase = CrashPhase::Settled;
        open_menu(&mut menu, &mut focus, ActiveMenu::ScoreCard);
        return;
    }
    // R during the ragdoll show skips straight to a retry ("restarting is instant"), and so does Y
    // on the pad (user, 2026-12-29). In the menus Y is a press like the others: over open digits it
    // rides them.
    let again = actions.just_pressed(&Action::Retry)
        || (current == ActiveMenu::None && actions.just_pressed(&Action::PadRetry));
    if again && (current != ActiveMenu::None || crashed) {
        perform(MenuAction::Retry, &entry, &mut reset, &mut menu, &mut exit);
        return;
    }
    if current == ActiveMenu::None {
        return;
    }
    if actions.just_pressed(&Action::NewSeed) {
        perform(
            MenuAction::NewSeed,
            &entry,
            &mut reset,
            &mut menu,
            &mut exit,
        );
        return;
    }
    if actions.just_pressed(&Action::Quit) {
        perform(MenuAction::Quit, &entry, &mut reset, &mut menu, &mut exit);
        return;
    }
    // The desktop of the pause screen hears its own presses; the hotkeys above work there too.
    if current == ActiveMenu::Pause {
        return;
    }
    let by_key = keys.any_just_pressed([KeyCode::Enter, KeyCode::Escape]);
    for press in pressed {
        if press == Press::NewRide && entry.digits_open() {
            *erasing = Some(Erasing {
                since: now,
                done: 0,
            });
        }
        if let Some(action) = on_card(press, by_key, &mut focus.0, &mut entry) {
            perform(action, &entry, &mut reset, &mut menu, &mut exit);
            return;
        }
    }
    if let Some(e) = erasing.as_mut() {
        if entry.digits_open() && actions.pressed(&Action::PadNewSeed) {
            while e.done < held_steps(now - e.since) {
                entry.erase_digit();
                e.done += 1;
            }
        } else {
            *erasing = None;
        }
    }
}

/// X held over the open digits: they go one after another, faster and faster, as an arrow of the
/// desktop's seed line counts.
struct Erasing {
    since: f64,
    /// Digits taken since the first.
    done: u64,
}

/// What a press does on the score card: moves the focus or changes the seed, or gives what is to be
/// done. `by_key` is Enter and Esc in place of A and B or Start: Enter on the Seed row rides at
/// once, because the keyboard types its digits, and Esc is a quick retry (user, R4 check-in).
fn on_card(
    press: Press,
    by_key: bool,
    focus: &mut usize,
    entry: &mut SeedEntry,
) -> Option<MenuAction> {
    if entry.digits_open() {
        // As on the desktop's number pad: X takes a digit away and Y rides, so that a slip does not
        // throw the picked digits away.
        match press {
            Press::Up => entry.change_digit(1),
            Press::Down => entry.change_digit(-1),
            Press::Left => entry.pick_digit(-1),
            Press::Right => entry.pick_digit(1),
            Press::NewRide => entry.erase_digit(),
            Press::Back => entry.close_digits(),
            Press::Choose | Press::Again | Press::Resume => return Some(MenuAction::Seed),
            Press::ToolsMenu | Press::NextWindow => {}
        }
        return None;
    }
    let n = SCORE_ACTIONS.len();
    let on = SCORE_ACTIONS[*focus % n];
    match press {
        Press::Up => *focus = (*focus + n - 1) % n,
        Press::Down => *focus = (*focus + 1) % n,
        Press::Left if on == MenuAction::Seed => entry.step(-1),
        Press::Right if on == MenuAction::Seed => entry.step(1),
        Press::Left | Press::Right if on == MenuAction::Balance => return Some(on),
        Press::Choose if on == MenuAction::Seed && !by_key => entry.open_digits(),
        Press::Choose => return Some(on),
        Press::Again | Press::Resume => return Some(MenuAction::Retry),
        Press::Back if by_key => return Some(MenuAction::Retry),
        Press::NewRide => return Some(MenuAction::NewSeed),
        _ => {}
    }
    None
}

/// Digits and Backspace on the keyboard change the seed, on the score card's Seed row and on the
/// desktop. The entry resets to the run's seed whenever a menu opens.
fn seed_typing(
    keys: Res<ButtonInput<KeyCode>>,
    menu: Res<ActiveMenu>,
    focus: Res<MenuFocus>,
    seed: Res<RunSeed>,
    mut desktop: ResMut<super::xp::Desktop>,
    mut entry: ResMut<SeedEntry>,
    mut prev_menu: Local<ActiveMenu>,
) {
    let current = *menu;
    if current != *prev_menu {
        *prev_menu = current;
        entry.reset_to(seed.0);
    }
    if current == ActiveMenu::None {
        return;
    }
    let on_desktop = current == ActiveMenu::Pause;
    let typing = if on_desktop {
        desktop.typing()
    } else {
        SCORE_ACTIONS.get(focus.0) == Some(&MenuAction::Seed)
    };
    if !typing {
        // (The mouse can take the focus off the Seed row while its digits are open.)
        if entry.digits_open() {
            entry.close_digits();
        }
        return;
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
    let mut typed = false;
    for (a, b, d) in DIGITS {
        if keys.just_pressed(a) || keys.just_pressed(b) {
            entry.push_digit(d);
            typed = true;
        }
    }
    if keys.just_pressed(KeyCode::Backspace) {
        entry.backspace();
        typed = true;
    }
    if typed && on_desktop {
        desktop.typed();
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
) {
    let up = *menu == ActiveMenu::ScoreCard;
    for (h, button) in &hovered {
        if h.0 && up {
            focus.0 = button.index;
        }
    }
    if let Some(entity) = pending.0.take() {
        if let Ok(button) = buttons.get(entity) {
            if up {
                perform(button.action, &entry, &mut reset, &mut menu, &mut exit);
            }
        }
    }
}

/// `--restart-after <s>`: retry this many run seconds after a derail; `--pause-at <s>`: open
/// the pause screen once at that run time (smoke tests).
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
        MenuAction::Balance => {
            let mode = &mut reset.sim.params.roll_mode;
            *mode = mode.next();
        }
        MenuAction::Quit => {
            exit.write(AppExit::Success);
        }
    }
}

/// Show the score card, fill its text and colour the focused button.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn sync_menus(
    menu: Res<ActiveMenu>,
    focus: Res<MenuFocus>,
    sim: Res<CartSim>,
    seed: Res<RunSeed>,
    crash: Res<Crash>,
    mut roots: Query<&mut Node, With<MenuRoot>>,
    mut texts: ParamSet<(
        Single<&mut Text, With<MenuTitle>>,
        Single<&mut Text, With<MenuBody>>,
        Single<&mut Text, With<MenuHint>>,
        Query<&mut Text>,
    )>,
    mut buttons: Query<(&MenuButton, &mut BackgroundColor, &Children)>,
    mut colors: Query<&mut TextColor, Without<SeedPart>>,
    mut parts: Query<(
        &SeedPart,
        &mut TextSpan,
        &mut TextColor,
        &mut TextBackgroundColor,
    )>,
    entry: Res<SeedEntry>,
) {
    let up = *menu == ActiveMenu::ScoreCard;
    let want = if up { Display::Flex } else { Display::None };
    for mut node in &mut roots {
        if node.display != want {
            node.display = want;
        }
    }
    if !up {
        return;
    }
    let distance = (sim.cur.s_max - START_S).max(0.0).floor();
    let score = distance;
    // Saved scores will need it too (user, 2026-12-29).
    let mode = balance::word(sim.ridden_mode()).to_lowercase();
    let title = format!("DERAILED\n{}", cause_phrase(crash.cause));
    let body = format!(
        "Distance  {distance:.0} m\nScore  {score:.0}   {mode} mode\nSeed  {}\n\nA new seed means a new mine; a retry replays this one (Y, R or Esc).",
        seed.0
    );
    let hint = hint(SCORE_ACTIONS.get(focus.0), entry.digits_open());
    texts.p0().set_if_neq(Text(title));
    texts.p1().set_if_neq(Text(body));
    texts.p2().set_if_neq(Text(hint.into()));
    for (button, mut bg, children) in &mut buttons {
        let focused = button.index == focus.0;
        bg.0 = if focused { BUTTON_FOCUS_BG } else { BUTTON_BG };
        let ink = if focused {
            BUTTON_FOCUS_TEXT
        } else {
            BUTTON_TEXT
        };
        for child in children.iter() {
            if let Ok(mut color) = colors.get_mut(child) {
                color.0 = ink;
            }
        }
        if button.action == MenuAction::Balance {
            let words = format!("Balance  {}", balance::word(sim.params.roll_mode));
            for child in children.iter() {
                if let Ok(mut text) = texts.p3().get_mut(child) {
                    text.set_if_neq(Text(words.clone()));
                }
            }
        }
        if button.action != MenuAction::Seed {
            continue;
        }
        let open = entry.digits_shown();
        let picking = open.is_some();
        let [before, picked, after] =
            open.unwrap_or_else(|| [entry.value.to_string(), String::new(), String::new()]);
        for child in children.iter() {
            if let Ok(mut text) = texts.p3().get_mut(child) {
                text.set_if_neq(Text(format!("Seed  {before}")));
            }
        }
        for (part, mut span, mut color, mut back) in &mut parts {
            let (words, on, behind) = match part {
                SeedPart::Picked if picking => (&picked, BUTTON_FOCUS_BG, BUTTON_FOCUS_TEXT),
                SeedPart::Picked => (&picked, ink, Color::NONE),
                SeedPart::After => (&after, ink, Color::NONE),
            };
            if span.0 != *words {
                span.0 = words.clone();
            }
            color.set_if_neq(TextColor(on));
            back.set_if_neq(TextBackgroundColor(behind));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_card_defaults_to_retry() {
        assert_eq!(SCORE_ACTIONS[0], MenuAction::Retry);
        assert!(SCORE_ACTIONS.contains(&MenuAction::Seed));
    }

    const SEED_ROW: usize = 2;

    #[test]
    fn y_rides_again_and_x_rides_anew_from_every_row() {
        for row in 0..SCORE_ACTIONS.len() {
            let mut entry = SeedEntry::default();
            entry.reset_to(42);
            let mut at = row;
            let mut on = |press| on_card(press, false, &mut at, &mut entry);
            assert_eq!(on(Press::Again), Some(MenuAction::Retry));
            assert_eq!(on(Press::NewRide), Some(MenuAction::NewSeed));
            assert_eq!(on(Press::Resume), Some(MenuAction::Retry), "Start");
            assert_eq!(on(Press::Back), None, "B has nowhere to go back to");
            assert_eq!(
                on_card(Press::Back, true, &mut at, &mut entry),
                Some(MenuAction::Retry),
                "Esc"
            );
        }
    }

    /// User, 2026-12-29: "Yes pressing A can let you type a seed."
    #[test]
    fn a_on_the_seed_row_opens_its_digits_and_a_rides_them() {
        assert_eq!(SCORE_ACTIONS[SEED_ROW], MenuAction::Seed);
        let mut entry = SeedEntry::default();
        entry.reset_to(42);
        let mut focus = SEED_ROW;
        let mut on = |press| on_card(press, false, &mut focus, &mut entry);
        assert_eq!(on(Press::Right), None, "one more");
        assert_eq!(on(Press::Choose), None);
        for press in [Press::Left, Press::Up, Press::Right, Press::Down] {
            assert_eq!(on(press), None);
        }
        assert_eq!(on(Press::Choose), Some(MenuAction::Seed));
        assert_eq!((focus, entry.value), (SEED_ROW, 52));

        // X takes a digit away, B leaves them, Y rides them: none throws them away.
        let mut on = |press| on_card(press, false, &mut focus, &mut entry);
        assert_eq!(on(Press::NewRide), None);
        assert_eq!(on(Press::Again), Some(MenuAction::Seed));
        assert_eq!(on(Press::Back), None);
        assert_eq!((entry.value, entry.digits_open()), (5, false));
    }

    #[test]
    fn enter_on_the_seed_row_rides_what_the_keyboard_typed() {
        let mut entry = SeedEntry::default();
        entry.push_digit('7');
        let mut focus = SEED_ROW;
        let action = on_card(Press::Choose, true, &mut focus, &mut entry);
        assert_eq!((action, entry.value), (Some(MenuAction::Seed), 7));
    }
}
