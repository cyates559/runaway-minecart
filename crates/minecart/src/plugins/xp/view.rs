//! What is on the screen while the desktop is up: the windows, the taskbar and the Tools menu,
//! spawned when they open and despawned when they close, and kept in step with [`Desktop`] every
//! frame. The mouse's presses are heard here and handed on.

use bevy::ecs::system::SystemParam;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use bevy::window::PrimaryWindow;

use super::look::{self, across, down, hex, Face, Icon, Look};
use super::pieces::{pulled, Pen, THUMB};
use super::windows::{Desktop, Item, Win, PAD_COLUMNS, START};
use super::{Click, Clicks, DesktopSet, MouseMoved, ViewSet};
use crate::plugins::balance;
use crate::plugins::cart::{CartSim, START_S};
use crate::plugins::cart_model::CartStyle;
use crate::plugins::display::{DisplayKind, DisplayMode};
use crate::plugins::draw_size::DrawSize;
use crate::plugins::gizmos::DebugGizmos;
use crate::plugins::hud::HudMode;
use crate::plugins::input::PlayerInput;
use crate::plugins::menus::ActiveMenu;
use crate::plugins::ride_cam::Follow;
use crate::plugins::seed_entry::SeedEntry;
use crate::RunSeed;

pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                hover,
                put_up,
                (spawn_windows, spawn_tasks),
                (place_windows, light_choices, light_bars, say, mark, slide),
            )
                .chain()
                .in_set(ViewSet)
                .after(DesktopSet),
        );
    }
}

/// The whole desktop; the ride shows through it.
#[derive(Component)]
struct Root;

#[derive(Component)]
struct WindowOf(Win);

/// Part of a window that differs between the front one and the others.
#[derive(Component)]
struct TitleBar(Win);

#[derive(Component)]
struct Tasks {
    shown: Vec<Win>,
}

#[derive(Component)]
struct TaskOf(Win);

#[derive(Component)]
struct StartMenu;

#[derive(Component)]
struct StartButton;

/// Where a choice stands: item `at` of a window, or a column and row of the Tools menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Window(Win, usize),
    Start(usize, usize),
}

/// How a choice shows that the focus is on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A push button: warm, with a glow round it.
    Push,
    /// A line of the Tools menu: white on blue.
    Line,
    /// A line of the blue strip under the Tools menu.
    Strip,
    /// A row with a box in it: a glow round the row.
    Row,
}

/// Something the focus can be on.
#[derive(Component)]
struct Choice {
    place: Place,
    kind: Kind,
    lit: Option<bool>,
}

/// The label in a choice: its colour follows the focus.
#[derive(Component)]
struct Label;

/// Text that follows the game.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    Where,
    Seed,
    Balance,
    Display,
    /// The pixels the ride is drawn with.
    Resolution,
    Cart,
    Hint(Hint),
    Clock,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hint {
    Choose,
    Back,
    Start,
    Next,
    /// The number pad's.
    Digits,
}

/// A dot or a tick that shows while this option is the one that holds.
#[derive(Component)]
struct Mark(Item);

/// The thumb of the resolution's slider.
#[derive(Component)]
struct SizeThumb;

/// The desktop comes up a frame after the pause: the HUD has gone by then, so it is never seen at
/// the desktop's size.
#[allow(clippy::too_many_arguments)]
fn put_up(
    mut commands: Commands,
    menu: Res<ActiveMenu>,
    root: Query<Entity, With<Root>>,
    look: Option<Res<Look>>,
    (mut fonts, mut images): (ResMut<Assets<Font>>, ResMut<Assets<Image>>),
    window: Single<&Window, With<PrimaryWindow>>,
    mut scale: ResMut<UiScale>,
    mut desktop: ResMut<Desktop>,
    mut waited: Local<bool>,
) {
    let up = *menu == ActiveMenu::Pause;
    if !up {
        *waited = false;
        for e in &root {
            commands.entity(e).despawn();
            scale.0 = 1.0;
        }
        return;
    }
    let size = Vec2::new(window.width(), window.height());
    if size.min_element() < 1.0 {
        return;
    }
    let Some(look) = look else {
        commands.insert_resource(Look::load(&mut fonts, &mut images));
        return;
    };
    if !std::mem::replace(&mut *waited, true) {
        return;
    }
    let want = look::scale(size);
    if scale.0 != want {
        scale.0 = want;
    }
    let area = size / want - Vec2::new(0.0, look::BAR);
    if desktop.area != area {
        desktop.set_area(area);
    }
    if root.is_empty() {
        spawn_desktop(&mut commands, &look);
    }
}

fn spawn_desktop(commands: &mut Commands, look: &Look) {
    commands
        .spawn((
            Name::new("Desktop"),
            Root,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            GlobalZIndex(10),
        ))
        // A click on the wallpaper puts the Tools menu away.
        .observe(|_: On<PointerClick>, mut desktop: ResMut<Desktop>| desktop.start = None)
        .with_children(|root| {
            spawn_taskbar(root, look);
            spawn_start_menu(root, look);
        });
}

fn spawn_taskbar(root: &mut ChildSpawnerCommands, look: &Look) {
    root.spawn((
        Name::new("Taskbar"),
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            bottom: px(0),
            height: px(look::BAR),
            align_items: AlignItems::Stretch,
            ..default()
        },
        look::taskbar(),
        GlobalZIndex(70),
    ))
    .observe(|mut click: On<PointerClick>| click.propagate(false))
    .with_children(|bar| {
        bar.spawn((
            StartButton,
            Node {
                align_items: AlignItems::Center,
                column_gap: px(6),
                padding: UiRect::new(px(10), px(20), px(0), px(2)),
                margin: UiRect::right(px(10)),
                border_radius: BorderRadius::right(px(12)),
                ..default()
            },
            look::start_button(false),
            look::shadow(4.0),
        ))
        .observe(
            |mut click: On<PointerClick>, mut desktop: ResMut<Desktop>| {
                click.propagate(false);
                desktop.toggle_start();
            },
        )
        .with_children(|b| {
            b.spawn(look.icon(Icon::CartSmall, 20.0));
            b.spawn((
                look.text(Face::Start, 18.0, Color::WHITE, "tools"),
                TextShadow {
                    offset: Vec2::splat(1.0),
                    color: hex(0x174d13),
                },
            ));
        });
        bar.spawn((
            Tasks { shown: Vec::new() },
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                align_items: AlignItems::Center,
                column_gap: px(3),
                overflow: Overflow::clip(),
                ..default()
            },
        ));
        bar.spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(8),
                padding: UiRect::axes(px(13), px(0)),
                border: UiRect::left(px(1)),
                ..default()
            },
            BorderColor::all(hex(0x1042af)),
            look::tray(),
        ))
        .with_children(|tray| {
            tray.spawn(look.icon(Icon::Lamp, 16.0));
            tray.spawn((Says::Clock, look.text(Face::Text, 12.0, Color::WHITE, "")));
        });
    });
}

/// The name and the icon of a line in the Tools menu, with the key that does the same in the
/// ride where there is one.
fn start_line(item: Item) -> (Icon, &'static str, &'static str) {
    match item {
        Item::Resume => (Icon::Go, "Resume the ride", ""),
        Item::Open(Win::Controls) => (Icon::Pad, "Controls", ""),
        Item::Open(Win::Display) => (Icon::Monitor, "Display", ""),
        Item::Open(Win::About) => (Icon::About, "About", ""),
        Item::Retry => (Icon::Again, "Same ride again", ""),
        Item::ToggleReadout => (Icon::Dial, "Full readout", "F1"),
        Item::Tuning => (Icon::Sliders, "Tuning panel", "F2"),
        Item::Guides => (Icon::Guides, "Forces on the cart", "F3"),
        Item::NextCart => (Icon::Cart, "Next cart", "F4"),
        Item::LookRound => (Icon::LookRound, "Fly the camera", "F5"),
        Item::Quit => (Icon::Quit, "Quit the game", ""),
        _ => (Icon::About, "", ""),
    }
}

const START_WIDTH: f32 = 424.0;

fn spawn_start_menu(root: &mut ChildSpawnerCommands, look: &Look) {
    let frame = hex(0x1c51c4);
    root.spawn((
        Name::new("Tools menu"),
        StartMenu,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            bottom: px(look::BAR),
            width: px(START_WIDTH),
            flex_direction: FlexDirection::Column,
            border: UiRect::new(px(2), px(2), px(0), px(0)),
            border_radius: BorderRadius::top(px(8)),
            display: Display::None,
            ..default()
        },
        BackgroundColor(frame),
        BorderColor::all(frame),
        look::shadow(12.0),
        GlobalZIndex(69),
    ))
    .observe(|mut click: On<PointerClick>| click.propagate(false))
    .with_children(|menu| {
        // Who is at the machine: the cart.
        menu.spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(10),
                padding: UiRect::axes(px(8), px(7)),
                border_radius: BorderRadius::top(px(6)),
                ..default()
            },
            down(&[
                (0x1b62cf, 0.0),
                (0x3f8bee, 12.0),
                (0x2a72dc, 50.0),
                (0x1f5fcb, 100.0),
            ]),
        ))
        .with_children(|head| {
            head.spawn((
                Node {
                    padding: UiRect::all(px(3)),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                BorderColor::all(hex(0xd6e4fb)),
                BackgroundColor(hex(0xf4f4ee)),
            ))
            .with_child(look.icon(Icon::Cart, 36.0));
            head.spawn((
                look.text(Face::Title, 18.0, Color::WHITE, "Runaway Minecart"),
                TextShadow {
                    offset: Vec2::splat(1.0),
                    color: hex(0x0f3480),
                },
            ));
        });
        // The orange line under the head.
        menu.spawn((
            Node {
                height: px(2),
                ..default()
            },
            across(&[(0x1c51c4, 0.0), (0xf08a24, 50.0), (0x1c51c4, 100.0)]),
        ));
        menu.spawn(Node {
            align_items: AlignItems::Stretch,
            ..default()
        })
        .with_children(|body| {
            for (column, items) in START.iter().enumerate() {
                let (colour, ink) = if column == 0 {
                    (Color::WHITE, look::INK)
                } else {
                    (hex(0xd3e5fa), hex(0x0a246a))
                };
                body.spawn((
                    Node {
                        width: percent(50),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(px(5)),
                        row_gap: px(2),
                        ..default()
                    },
                    BackgroundColor(colour),
                ))
                .with_children(|list| {
                    let (_, lines) = items.split_last().expect("a column has lines");
                    for (row, item) in lines.iter().enumerate() {
                        let place = Place::Start(column, row);
                        spawn_line(list, look, *item, place, Kind::Line, ink);
                    }
                });
            }
        });
        menu.spawn((
            Node {
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::axes(px(6), px(5)),
                ..default()
            },
            down(&[(0x4a8df0, 0.0), (0x2368d6, 14.0), (0x1c51c4, 100.0)]),
        ))
        .with_children(|strip| {
            for (column, items) in START.iter().enumerate() {
                let row = items.len() - 1;
                let place = Place::Start(column, row);
                spawn_line(strip, look, items[row], place, Kind::Strip, Color::WHITE);
            }
        });
    });
}

fn spawn_line(
    list: &mut ChildSpawnerCommands,
    look: &Look,
    item: Item,
    place: Place,
    kind: Kind,
    ink: Color,
) {
    let (icon, name, key) = start_line(item);
    let (size, letters) = match kind {
        Kind::Line => (24.0, 13.0),
        _ => (20.0, 12.0),
    };
    let mut line = list.spawn((
        Node {
            align_items: AlignItems::Center,
            column_gap: px(7),
            padding: UiRect::axes(px(6), px(4)),
            border_radius: BorderRadius::all(px(2)),
            ..default()
        },
        BackgroundColor(Color::NONE),
    ));
    choice(&mut line, place, kind, item);
    line.with_children(|l| {
        l.spawn(look.icon(icon, size));
        let says = (item == Item::NextCart).then_some(Says::Cart);
        let mut label = l.spawn((Label, look.text(Face::Text, letters, ink, name)));
        if let Some(says) = says {
            label.insert(says);
        }
        l.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        if matches!(item, Item::ToggleReadout | Item::Tuning | Item::Guides) {
            l.spawn((Mark(item), look.icon(Icon::Tick, 12.0)));
        }
        if !key.is_empty() {
            l.spawn((Label, look.text(Face::Text, 11.0, hex(0x5f7396), key)));
        }
    });
}

/// Make this node something the focus can be on, and the mouse can choose.
fn choice(node: &mut EntityCommands, place: Place, kind: Kind, item: Item) {
    node.insert((
        Choice {
            place,
            kind,
            lit: None,
        },
        Hovered::default(),
        Outline::new(px(2), px(0), Color::NONE),
    ))
    .observe(
        move |mut click: On<PointerClick>, mut clicks: ResMut<Clicks>| {
            click.propagate(false);
            // (An arrow beside the seed has done its step when the mouse went down.)
            if !matches!(item, Item::StepSeed(_)) {
                clicks.0.push(Click::Item(item));
            }
        },
    );
}

/// The mouse over a choice puts the focus there, once it moves.
fn hover(mut moved: MouseMoved, choices: Query<(&Hovered, &Choice)>, mut desktop: ResMut<Desktop>) {
    if !moved.now() {
        return;
    }
    for (_, choice) in choices.iter().filter(|(h, _)| h.0) {
        match choice.place {
            Place::Window(win, at) => desktop.focus_item(win, at),
            Place::Start(column, row) if desktop.start.is_some() => {
                desktop.start = Some((column, row));
            }
            Place::Start(..) => {}
        }
    }
}

fn icon_of(win: Win) -> Icon {
    match win {
        Win::Ride => Icon::CartSmall,
        Win::Controls => Icon::Pad,
        Win::Display => Icon::Monitor,
        Win::About => Icon::About,
        Win::Seed => Icon::NewSeed,
        Win::Tuning => Icon::Sliders,
    }
}

fn spawn_windows(
    mut commands: Commands,
    root: Query<Entity, With<Root>>,
    look: Option<Res<Look>>,
    desktop: Res<Desktop>,
    windows: Query<(Entity, &WindowOf)>,
) {
    let (Ok(root), Some(look)) = (root.single(), look) else {
        return;
    };
    for (e, of) in &windows {
        if desktop.pane(of.0).is_none() {
            commands.entity(e).despawn();
        }
    }
    // (The tuning panel draws itself: it stands over the ride too.)
    for pane in desktop.stack.iter().filter(|p| p.win != Win::Tuning) {
        if !windows.iter().any(|(_, of)| of.0 == pane.win) {
            commands
                .entity(root)
                .with_children(|root| spawn_window(root, &look, pane.win));
        }
    }
}

fn spawn_window(root: &mut ChildSpawnerCommands, look: &Look, win: Win) {
    root.spawn((
        Name::new(win.title()),
        WindowOf(win),
        Node {
            position_type: PositionType::Absolute,
            flex_direction: FlexDirection::Column,
            border: UiRect::new(px(3), px(3), px(0), px(3)),
            border_radius: BorderRadius::top(px(8)),
            ..default()
        },
        BackgroundColor(look::FACE),
        BorderColor::all(look::frame(true)),
        look::shadow(12.0),
        // Unseen until it has its place.
        Visibility::Hidden,
        GlobalZIndex(20),
    ))
    .observe(move |_: On<PointerPress>, mut desktop: ResMut<Desktop>| {
        desktop.start = None;
        desktop.raise(win);
    })
    .observe(|mut click: On<PointerClick>| click.propagate(false))
    .with_children(|w| {
        spawn_title_bar(w, look, win);
        match win {
            Win::Ride => ride(w, look),
            Win::Controls => controls(w, look),
            Win::Display => display(w, look),
            Win::About => about(w, look),
            Win::Seed => number_pad(w, look),
            Win::Tuning => {}
        }
    });
}

fn spawn_title_bar(w: &mut ChildSpawnerCommands, look: &Look, win: Win) {
    w.spawn((
        TitleBar(win),
        Node {
            height: px(29),
            align_items: AlignItems::Center,
            column_gap: px(5),
            padding: UiRect::new(px(4), px(3), px(0), px(0)),
            // Over the frame at both sides.
            margin: UiRect::axes(px(-3), px(0)),
            border_radius: BorderRadius::top(px(8)),
            ..default()
        },
        look::title_bar(true),
    ))
    .observe(
        move |drag: On<PointerDrag>, scale: Res<UiScale>, mut desktop: ResMut<Desktop>| {
            if drag.button == PointerButton::Primary {
                desktop.move_by(win, drag.delta / scale.0);
            }
        },
    )
    .with_children(|bar| {
        bar.spawn(look.icon(icon_of(win), 16.0));
        bar.spawn((
            look.text(Face::Title, 13.0, Color::WHITE, win.title()),
            TextShadow {
                offset: Vec2::splat(1.0),
                color: hex(0x0f1089),
            },
        ));
        bar.spawn(Node {
            flex_grow: 1.0,
            min_width: px(16),
            ..default()
        });
        title_button(bar, look, Icon::Minimise, 0x2f6be4).observe(
            move |mut click: On<PointerClick>, mut desktop: ResMut<Desktop>| {
                click.propagate(false);
                desktop.minimise(win);
            },
        );
        title_button(bar, look, Icon::Close, 0xd9542b).observe(
            move |mut click: On<PointerClick>, mut clicks: ResMut<Clicks>| {
                click.propagate(false);
                clicks.0.push(Click::Close(win));
            },
        );
    });
}

fn title_button<'a>(
    bar: &'a mut ChildSpawnerCommands,
    look: &Look,
    icon: Icon,
    rgb: u32,
) -> EntityCommands<'a> {
    let lighter = Color::mix(&hex(rgb), &Color::WHITE, 0.45);
    let mut button = bar.spawn((
        Node {
            width: px(21),
            height: px(21),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(3)),
            ..default()
        },
        BorderColor::all(Color::WHITE),
        BackgroundGradient::from(LinearGradient::new(
            LinearGradient::TO_BOTTOM_RIGHT,
            vec![
                ColorStop::percent(lighter, 0.0),
                ColorStop::percent(hex(rgb), 55.0),
                ColorStop::percent(hex(rgb), 100.0),
            ],
        )),
    ));
    button.with_child(look.icon(icon, 11.0));
    button
}

/// The white head of a window: an icon, a name and a line under it.
fn banner(w: &mut ChildSpawnerCommands, look: &Look, icon: Icon, name: &str, under: impl Bundle) {
    w.spawn((
        Node {
            align_items: AlignItems::Center,
            column_gap: px(12),
            padding: UiRect::axes(px(14), px(8)),
            border: UiRect::bottom(px(1)),
            ..default()
        },
        across(&[(0xffffff, 0.0), (0xffffff, 40.0), (0xd6dff7, 100.0)]),
        BorderColor::all(hex(0xc5c2b2)),
    ))
    .with_children(|b| {
        b.spawn(look.icon(icon, 44.0));
        b.spawn(Node {
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .with_children(|t| {
            t.spawn(look.text(Face::Title, 20.0, look::HEADING, name));
            t.spawn(under);
        });
    });
}

fn body(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(px(12)),
        row_gap: px(gap),
        ..default()
    }
}

/// A push button with its icon at the left and its key at the right.
fn push(
    parent: &mut ChildSpawnerCommands,
    look: &Look,
    place: Place,
    item: Item,
    (icon, name, key): (Option<Icon>, &str, &str),
    node: Node,
) {
    let mut button = parent.spawn((
        Node {
            align_items: AlignItems::Center,
            column_gap: px(8),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(3)),
            ..node
        },
        BorderColor::all(hex(0x003c74)),
        look::push(false),
    ));
    choice(&mut button, place, Kind::Push, item);
    button.with_children(|b| {
        if let Some(icon) = icon {
            b.spawn(look.icon(icon, 18.0));
        }
        b.spawn(look.text(Face::Text, 13.0, look::INK, name));
        if !key.is_empty() {
            b.spawn(Node {
                flex_grow: 1.0,
                ..default()
            });
            b.spawn(look.text(Face::Text, 11.0, look::PALE, key));
        }
    });
}

/// The OK at the bottom right of a window.
fn ok(parent: &mut ChildSpawnerCommands, look: &Look, win: Win) {
    let at = win.items().len() - 1;
    push(
        parent,
        look,
        Place::Window(win, at),
        Item::Close,
        (None, "OK", ""),
        Node {
            width: px(80),
            padding: UiRect::axes(px(0), px(3)),
            justify_content: JustifyContent::Center,
            align_self: AlignSelf::End,
            ..default()
        },
    );
}

/// A white box with a thin blue edge, as text stands in.
fn field(node: Node) -> impl Bundle {
    (
        Node {
            align_items: AlignItems::Center,
            border: UiRect::all(px(1)),
            ..node
        },
        BorderColor::all(hex(0x7f9db9)),
        BackgroundColor(Color::WHITE),
    )
}

/// A row with a name and a box, the whole of it one choice.
fn row(
    parent: &mut ChildSpawnerCommands,
    look: &Look,
    (at, item, name): (usize, Item, &str),
    inside: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let mut row = parent.spawn((
        Node {
            align_items: AlignItems::Center,
            column_gap: px(6),
            padding: UiRect::axes(px(6), px(3)),
            border_radius: BorderRadius::all(px(3)),
            ..default()
        },
        BackgroundColor(Color::NONE),
    ));
    choice(&mut row, Place::Window(Win::Ride, at), Kind::Row, item);
    row.with_children(|r| {
        r.spawn(Node {
            width: px(62),
            ..default()
        })
        .with_child(look.text(Face::Text, 13.0, look::INK, name));
        inside(r);
    });
}

/// The box of a row that goes through a few values, with its small arrow.
fn list_box(r: &mut ChildSpawnerCommands, look: &Look, says: Says) {
    r.spawn(field(Node {
        flex_grow: 1.0,
        padding: UiRect::new(px(6), px(1), px(1), px(1)),
        justify_content: JustifyContent::SpaceBetween,
        ..default()
    }))
    .with_children(|b| {
        b.spawn((says, look.text(Face::Text, 13.0, look::INK, "")));
        small_button(b, look, Icon::Down, 18.0);
    });
}

fn small_button<'a>(
    parent: &'a mut ChildSpawnerCommands,
    look: &Look,
    icon: Icon,
    height: f32,
) -> EntityCommands<'a> {
    let mut b = parent.spawn((
        Node {
            width: px(17),
            height: px(height),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(2)),
            ..default()
        },
        down(&[(0xe1eafe, 0.0), (0xc3d3fd, 60.0), (0xaec8f7, 100.0)]),
    ));
    b.with_child(look.icon(icon, 9.0));
    b
}

fn ride(w: &mut ChildSpawnerCommands, look: &Look) {
    let place = look.text(Face::Text, 12.0, hex(0x333333), "");
    banner(w, look, Icon::Cart, "Paused", (Says::Where, place));
    w.spawn(Node {
        width: px(450),
        ..body(6.0)
    })
    .with_children(|b| {
        let wide = || Node {
            padding: UiRect::axes(px(10), px(4)),
            ..default()
        };
        for (at, item) in Win::Ride.items().iter().enumerate() {
            let named = match item {
                Item::Resume => (Some(Icon::Go), "Resume the ride", "Start    Esc"),
                Item::Retry => (Some(Icon::Again), "Same ride again", "Y    R"),
                Item::NewSeed => (Some(Icon::NewSeed), "New ride", "X    N"),
                Item::Quit => (Some(Icon::Quit), "Quit the game", "Q"),
                Item::StepSeed(-1) => {
                    seed_line(b, look, at);
                    continue;
                }
                // (In the seed's line.)
                Item::StepSeed(_) | Item::Open(_) | Item::RideSeed => continue,
                Item::Balance => {
                    row(b, look, (at, *item, "Balance"), |r| {
                        list_box(r, look, Says::Balance);
                    });
                    continue;
                }
                _ => {
                    display_line(b, look, at);
                    continue;
                }
            };
            push(b, look, Place::Window(Win::Ride, at), *item, named, wide());
        }
    });
    status_bar(
        w,
        look,
        &[Hint::Choose, Hint::Back, Hint::Start, Hint::Next],
    );
}

/// The display on one line: its box, then a small button to all its settings. `first` is the box's
/// place among the window's items.
fn display_line(b: &mut ChildSpawnerCommands, look: &Look, first: usize) {
    b.spawn(Node {
        align_items: AlignItems::Center,
        // (The button ends where the boxes above do.)
        padding: UiRect::right(px(6)),
        ..default()
    })
    .with_children(|line| {
        line.spawn(Node {
            flex_direction: FlexDirection::Column,
            flex_grow: 1.0,
            ..default()
        })
        .with_children(|l| {
            row(l, look, (first, Item::NextDisplay, "Display"), |r| {
                list_box(r, look, Says::Display);
            });
        });
        push(
            line,
            look,
            Place::Window(Win::Ride, first + 1),
            Item::Open(Win::Display),
            (None, "Settings...", ""),
            Node {
                height: px(24),
                padding: UiRect::axes(px(8), px(0)),
                justify_content: JustifyContent::Center,
                ..default()
            },
        );
    });
}

/// The seed on one line: the number between its arrows, then the number pad and the ride. `first` is
/// the left arrow's place among the window's items; the others follow it.
fn seed_line(b: &mut ChildSpawnerCommands, look: &Look, first: usize) {
    let place = |n| Place::Window(Win::Ride, first + n);
    let wide = |width| Node {
        width: px(width),
        height: px(24),
        justify_content: JustifyContent::Center,
        ..default()
    };
    b.spawn(Node {
        align_items: AlignItems::Center,
        column_gap: px(5),
        padding: UiRect::axes(px(6), px(3)),
        ..default()
    })
    .with_children(|r| {
        r.spawn(Node {
            width: px(62),
            ..default()
        })
        .with_child(look.text(Face::Text, 13.0, look::INK, "Seed"));
        arrow(r, look, place(0), -1, Icon::Left);
        // Wide enough for the longest seed there is, 20 digits.
        r.spawn(field(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            height: px(24),
            justify_content: JustifyContent::Center,
            overflow: Overflow::clip(),
            ..default()
        }))
        .with_child((Says::Seed, look.text(Face::Text, 13.0, look::INK, "")));
        arrow(r, look, place(1), 1, Icon::Right);
        let digits = (None, "Digits...", "");
        push(r, look, place(2), Item::Open(Win::Seed), digits, wide(64.0));
        push(
            r,
            look,
            place(3),
            Item::RideSeed,
            (None, "Ride", ""),
            wide(46.0),
        );
    });
}

/// An arrow beside the seed. It counts from when the mouse goes down, for as long as it is held.
fn arrow(r: &mut ChildSpawnerCommands, look: &Look, place: Place, by: i64, icon: Icon) {
    let mut button = r.spawn((
        Node {
            width: px(24),
            height: px(24),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(3)),
            ..default()
        },
        BorderColor::all(hex(0x003c74)),
        look::push(false),
    ));
    choice(&mut button, place, Kind::Push, Item::StepSeed(by));
    button
        .observe(move |press: On<PointerPress>, mut clicks: ResMut<Clicks>| {
            if press.button == PointerButton::Primary {
                clicks.0.push(Click::Hold(by));
            }
        })
        .observe(|_: On<PointerRelease>, mut clicks: ResMut<Clicks>| clicks.0.push(Click::LetGo))
        .observe(|_: On<PointerOut>, mut clicks: ResMut<Clicks>| clicks.0.push(Click::LetGo))
        .with_child(look.icon(icon, 11.0));
}

fn status_bar(w: &mut ChildSpawnerCommands, look: &Look, hints: &[Hint]) {
    w.spawn((
        Node {
            column_gap: px(2),
            padding: UiRect::new(px(3), px(3), px(3), px(2)),
            border: UiRect::top(px(1)),
            ..default()
        },
        BorderColor::all(Color::WHITE),
    ))
    .with_children(|bar| {
        for hint in hints {
            bar.spawn((
                Node {
                    flex_grow: 1.0,
                    padding: UiRect::axes(px(6), px(1)),
                    border: UiRect::new(px(1), px(1), px(1), px(1)),
                    ..default()
                },
                BorderColor {
                    left: hex(0xa7a69b),
                    top: hex(0xa7a69b),
                    right: Color::WHITE,
                    bottom: Color::WHITE,
                },
            ))
            .with_child((
                Says::Hint(*hint),
                look.text(Face::Text, 11.0, look::INK, ""),
            ));
        }
    });
}

/// What does what: the action first, then the pad, then the keyboard (the user's order).
const CONTROLS: &[(&str, &[[&str; 3]])] = &[
    (
        "The ride",
        &[
            ["Lean", "Left stick, D-pad", "A D, arrows"],
            ["Brake", "Left trigger", "S, down, Space"],
            ["Look around", "Right stick", "I J K L"],
            [
                "Camera nearer, farther",
                "D-pad up, down",
                "U O, mouse wheel",
            ],
            ["Pause", "Start", "Esc"],
            ["Take a note", "Back", "F8"],
        ],
    ),
    (
        "This desktop",
        &[
            ["Move and choose", "D-pad or left stick, A", "Arrows, Enter"],
            ["Close, one step back", "B", "Esc"],
            ["Tools menu", "LB", "T"],
            ["Next window", "RB", "W"],
            ["Move the window", "Right stick", "I J K L, or drag it"],
            ["Same ride again", "Y", "R"],
            ["New ride", "X", "N"],
            ["Quit", "in the menus", "Q"],
        ],
    ),
    (
        "Tools",
        &[
            [
                "Easy or hard balance",
                "in the pause window",
                "in the pause window",
            ],
            ["Window or fullscreen", "in the pause window", "F11"],
            ["Readout, tuning, forces", "in the Tools menu", "F1, F2, F3"],
            ["Next cart, fly the camera", "in the Tools menu", "F4, F5"],
            ["Screenshot", "", "F12"],
        ],
    ),
];

fn controls(w: &mut ChildSpawnerCommands, look: &Look) {
    const WIDTHS: [f32; 3] = [160.0, 150.0, 130.0];
    let cells = |parent: &mut ChildSpawnerCommands, texts: &[&str; 3], face, colour| {
        for (text, width) in texts.iter().zip(WIDTHS) {
            parent
                .spawn(Node {
                    width: px(width),
                    padding: UiRect::axes(px(8), px(1)),
                    ..default()
                })
                .with_child(look.text(face, 12.0, colour, *text));
        }
    };
    w.spawn(body(8.0)).with_children(|b| {
        b.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px(1)),
                ..default()
            },
            BorderColor::all(hex(0x7f9db9)),
            BackgroundColor(Color::WHITE),
        ))
        .with_children(|list| {
            list.spawn((
                Node {
                    border: UiRect::bottom(px(2)),
                    padding: UiRect::axes(px(0), px(2)),
                    ..default()
                },
                BorderColor::all(hex(0xd8d5c4)),
                down(&[(0xffffff, 0.0), (0xf1efe2, 85.0), (0xe3e0d1, 100.0)]),
            ))
            .with_children(|head| {
                let names = ["Actions", "Controller", "Keyboard"];
                cells(head, &names, Face::Text, look::INK);
            });
            for (part, lines) in CONTROLS {
                list.spawn(Node {
                    padding: UiRect::new(px(8), px(8), px(5), px(1)),
                    ..default()
                })
                .with_child(look.text(Face::Bold, 12.0, hex(0x215dc6), *part));
                for (n, line) in lines.iter().enumerate() {
                    let shade = if n % 2 == 1 { 0xf5f7fc } else { 0xffffff };
                    list.spawn((Node::default(), BackgroundColor(hex(shade))))
                        .with_children(|l| cells(l, line, Face::Text, look::INK));
                }
            }
        });
        ok(b, look, Win::Controls);
    });
}

fn display(w: &mut ChildSpawnerCommands, look: &Look) {
    w.spawn(Node {
        width: px(300),
        ..body(8.0)
    })
    .with_children(|b| {
        b.spawn(Node {
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_child(look.icon(Icon::Monitor, 84.0));
        let radio = |g: &mut ChildSpawnerCommands, at: usize, name: &str| {
            let item = Win::Display.items()[at];
            let mut line = g.spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(7),
                    padding: UiRect::axes(px(6), px(3)),
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ));
            choice(&mut line, Place::Window(Win::Display, at), Kind::Row, item);
            line.with_children(|l| {
                l.spawn((
                    Node {
                        width: px(13),
                        height: px(13),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BorderColor::all(hex(0x1c5180)),
                    BackgroundColor(Color::WHITE),
                ))
                .with_child((
                    Mark(item),
                    Node {
                        width: px(7),
                        height: px(7),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(hex(0x2f9e2f)),
                ));
                l.spawn(look.text(Face::Text, 13.0, look::INK, name));
            });
        };
        group(b, look, "The game's window", |g| {
            for (at, kind) in [
                DisplayKind::Windowed,
                DisplayKind::FullscreenWindowed,
                DisplayKind::Fullscreen,
            ]
            .into_iter()
            .enumerate()
            {
                radio(g, at, kind.label());
            }
        });
        group(b, look, "While riding, show", |g| {
            radio(g, 3, "Speed and distance");
            radio(g, 4, "The full readout");
        });
        group(b, look, "The camera", |g| {
            for (at, follow) in Follow::ALL.into_iter().enumerate() {
                radio(g, 5 + at, follow.label());
            }
        });
        group(b, look, "Screen resolution", |g| resolution(g, look, 7));
        ok(b, look, Win::Display);
    });
}

/// The slider for how large the ride is drawn, the pixels under it. The whole of it is one choice,
/// item `at` of its window.
fn resolution(g: &mut ChildSpawnerCommands, look: &Look, at: usize) {
    let mut line = g.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(2),
            padding: UiRect::axes(px(6), px(3)),
            border_radius: BorderRadius::all(px(3)),
            ..default()
        },
        BackgroundColor(Color::NONE),
    ));
    let place = Place::Window(Win::Display, at);
    choice(&mut line, place, Kind::Row, Item::Resolution);
    line.with_children(|l| {
        l.spawn(Node {
            width: percent(100),
            align_items: AlignItems::Center,
            column_gap: px(8),
            ..default()
        })
        .with_children(|r| {
            r.spawn(look.text(Face::Text, 12.0, look::INK, "Less"));
            slider(r, look);
            r.spawn(look.text(Face::Text, 12.0, look::INK, "More"));
        });
        l.spawn((Says::Resolution, look.text(Face::Text, 13.0, look::INK, "")));
    });
}

/// It takes the mouse: a press puts the thumb there, and it follows until it is let go.
fn slider(r: &mut ChildSpawnerCommands, look: &Look) {
    const TALL: f32 = 20.0;
    let pull = |pointer: Vec2,
                area: Entity,
                nodes: &Query<(&ComputedNode, &UiGlobalTransform)>,
                window: &Window| {
        let (node, at) = nodes.get(area).ok()?;
        pulled(pointer, node, at, window, THUMB)
    };
    r.spawn(Node {
        flex_grow: 1.0,
        height: px(TALL),
        ..default()
    })
    .observe(
        move |press: On<PointerPress>,
              nodes: Query<(&ComputedNode, &UiGlobalTransform)>,
              window: Single<&Window, With<PrimaryWindow>>,
              mut clicks: ResMut<Clicks>| {
            if press.button == PointerButton::Primary {
                let to = pull(press.pointer.position, press.entity, &nodes, &window);
                clicks.0.extend(to.map(Click::Slide));
            }
        },
    )
    .observe(
        move |drag: On<PointerDrag>,
              nodes: Query<(&ComputedNode, &UiGlobalTransform)>,
              window: Single<&Window, With<PrimaryWindow>>,
              mut clicks: ResMut<Clicks>| {
            if drag.button == PointerButton::Primary {
                let to = pull(drag.pointer.position, drag.entity, &nodes, &window);
                clicks.0.extend(to.map(Click::Slide));
            }
        },
    )
    .with_children(|area| Pen { look, k: 1.0 }.slider(area, TALL, (), SizeThumb));
}

/// A thin box round things that belong together, its name in blue over them.
fn group(
    parent: &mut ChildSpawnerCommands,
    look: &Look,
    name: &str,
    inside: impl FnOnce(&mut ChildSpawnerCommands),
) {
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(4)),
                padding: UiRect::new(px(6), px(6), px(4), px(6)),
                row_gap: px(1),
                ..default()
            },
            BorderColor::all(hex(0xc9c7b3)),
        ))
        .with_children(|g| {
            g.spawn(Node {
                padding: UiRect::axes(px(6), px(1)),
                ..default()
            })
            .with_child(look.text(Face::Text, 12.0, look::GROUP, name));
            inside(g);
        });
}

fn about(w: &mut ChildSpawnerCommands, look: &Look) {
    let version = format!("Version {}", env!("CARGO_PKG_VERSION"));
    let under = look.text(Face::Text, 12.0, hex(0x333333), version);
    banner(w, look, Icon::Cart, "Runaway Minecart", under);
    w.spawn(Node {
        width: px(330),
        ..body(3.0)
    })
    .with_children(|b| {
        let built = crate::build_info::built_at();
        for line in [
            format!("Built {built}"),
            format!("From commit {}", crate::build_info::COMMIT),
            "Free and open source".to_string(),
            "runawayminecart.com".to_string(),
        ] {
            b.spawn(look.text(Face::Text, 13.0, look::INK, line));
        }
        ok(b, look, Win::About);
    });
}

fn number_pad(w: &mut ChildSpawnerCommands, look: &Look) {
    w.spawn(Node {
        width: px(220),
        ..body(8.0)
    })
    .with_children(|b| {
        b.spawn(field(Node {
            height: px(30),
            padding: UiRect::axes(px(8), px(0)),
            justify_content: JustifyContent::End,
            overflow: Overflow::clip(),
            ..default()
        }))
        .with_child((Says::Seed, look.text(Face::Text, 16.0, look::INK, "")));
        let items = Win::Seed.items();
        for (row, keys) in items.chunks(PAD_COLUMNS).enumerate() {
            b.spawn(Node {
                column_gap: px(6),
                ..default()
            })
            .with_children(|r| {
                for (column, item) in keys.iter().enumerate() {
                    let at = row * PAD_COLUMNS + column;
                    let mut digit = [0; 4];
                    let name = match item {
                        Item::Digit(d) => &*d.encode_utf8(&mut digit),
                        Item::Erase => "Erase",
                        _ => "Ride",
                    };
                    push(
                        r,
                        look,
                        Place::Window(Win::Seed, at),
                        *item,
                        (None, name, ""),
                        Node {
                            flex_grow: 1.0,
                            flex_basis: px(0),
                            height: px(32),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                    );
                }
            });
        }
    });
    status_bar(w, look, &[Hint::Digits]);
}

/// The taskbar's buttons, made anew when a window opens or closes.
fn spawn_tasks(
    mut commands: Commands,
    look: Option<Res<Look>>,
    desktop: Res<Desktop>,
    mut tasks: Query<(Entity, &mut Tasks)>,
) {
    let (Ok((e, mut tasks)), Some(look)) = (tasks.single_mut(), look) else {
        return;
    };
    if tasks.shown == desktop.tasks {
        return;
    }
    tasks.shown = desktop.tasks.clone();
    commands.entity(e).despawn_children().with_children(|bar| {
        for win in &desktop.tasks {
            let win = *win;
            bar.spawn((
                TaskOf(win),
                Node {
                    width: px(160),
                    height: px(24),
                    flex_shrink: 1.0,
                    align_items: AlignItems::Center,
                    column_gap: px(5),
                    padding: UiRect::axes(px(8), px(0)),
                    border_radius: BorderRadius::all(px(3)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                look::task_button(false),
            ))
            .observe(
                move |mut click: On<PointerClick>, mut desktop: ResMut<Desktop>| {
                    click.propagate(false);
                    desktop.task(win);
                },
            )
            .with_children(|b| {
                b.spawn(look.icon(icon_of(win), 16.0));
                b.spawn(look.text(Face::Text, 12.0, Color::WHITE, win.short_title()));
            });
        }
    });
}

/// Where the windows stand, which is over which, and how large each came out.
fn place_windows(
    mut desktop: ResMut<Desktop>,
    mut windows: Query<(
        &WindowOf,
        &mut Node,
        &ComputedNode,
        &mut GlobalZIndex,
        &mut Visibility,
    )>,
    mut start: Query<&mut Node, (With<StartMenu>, Without<WindowOf>)>,
) {
    for (of, mut node, drawn, mut z, mut seen) in &mut windows {
        let win = of.0;
        let Some(pane) = desktop.pane(win).copied() else {
            continue;
        };
        let size = drawn.size() * drawn.inverse_scale_factor();
        if !pane.min && size.min_element() > 1.0 {
            // (Only a size that is new may touch the resource.)
            desktop.bypass_change_detection().measured(win, size);
            seen.set_if_neq(Visibility::Inherited);
        }
        let at = desktop.place(win);
        let show = if pane.min {
            Display::None
        } else {
            Display::Flex
        };
        if (node.left, node.top, node.display) != (px(at.x), px(at.y), show) {
            node.left = px(at.x);
            node.top = px(at.y);
            node.display = show;
        }
        z.set_if_neq(GlobalZIndex(desktop.layer(win)));
    }
    for mut node in &mut start {
        let show = if desktop.start.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != show {
            node.display = show;
        }
    }
}

#[allow(clippy::type_complexity)]
fn light_choices(
    desktop: Res<Desktop>,
    mut choices: Query<(
        &mut Choice,
        &mut Outline,
        &mut BackgroundColor,
        Option<&mut BackgroundGradient>,
        &Children,
    )>,
    mut labels: Query<&mut TextColor, With<Label>>,
    mut inks: Local<Vec<(Entity, Color)>>,
) {
    let front = desktop.active();
    for (mut choice, mut outline, mut ground, gradient, children) in &mut choices {
        let lit = match choice.place {
            Place::Start(column, row) => desktop.start == Some((column, row)),
            Place::Window(win, at) => {
                desktop.start.is_none()
                    && front == Some(win)
                    && desktop.pane(win).is_some_and(|p| p.focus == at)
            }
        };
        if choice.lit == Some(lit) {
            continue;
        }
        choice.lit = Some(lit);
        let glow = if lit { look::GLOW } else { Color::NONE };
        match choice.kind {
            Kind::Push => {
                outline.color = glow;
                if let Some(mut gradient) = gradient {
                    *gradient = look::push(lit);
                }
            }
            Kind::Row => {
                outline.color = glow;
                ground.0 = if lit { hex(0xfff6df) } else { Color::NONE };
            }
            Kind::Strip => {
                outline.color = glow;
                ground.0 = if lit { hex(0x3f86ee) } else { Color::NONE };
            }
            Kind::Line => {
                ground.0 = if lit { look::PICKED } else { Color::NONE };
                for child in children {
                    let Ok(mut colour) = labels.get_mut(*child) else {
                        continue;
                    };
                    if lit {
                        inks.push((*child, colour.0));
                        colour.0 = Color::WHITE;
                    } else if let Some(i) = inks.iter().position(|(e, _)| e == child) {
                        colour.0 = inks.swap_remove(i).1;
                    }
                }
            }
        }
    }
}

/// Title bars, frames, the taskbar's buttons and Start: which is in front, which is pressed.
#[allow(clippy::type_complexity)]
fn light_bars(
    desktop: Res<Desktop>,
    mut titles: Query<(&TitleBar, &mut BackgroundGradient), Without<TaskOf>>,
    mut frames: Query<(&WindowOf, &mut BorderColor)>,
    mut tasks: Query<(&TaskOf, &mut BackgroundGradient)>,
    mut start: Query<
        &mut BackgroundGradient,
        (With<StartButton>, Without<TaskOf>, Without<TitleBar>),
    >,
) {
    let front = desktop.active();
    for (title, mut colours) in &mut titles {
        colours.set_if_neq(look::title_bar(front == Some(title.0)));
    }
    for (of, mut colour) in &mut frames {
        colour.set_if_neq(BorderColor::all(look::frame(front == Some(of.0))));
    }
    for (task, mut colours) in &mut tasks {
        colours.set_if_neq(look::task_button(front == Some(task.0)));
    }
    for mut colours in &mut start {
        colours.set_if_neq(look::start_button(desktop.start.is_some()));
    }
}

/// The options as they stand.
#[derive(SystemParam)]
struct Now<'w, 's> {
    sim: Res<'w, CartSim>,
    seed: Res<'w, RunSeed>,
    entry: Res<'w, SeedEntry>,
    display: Res<'w, DisplayMode>,
    size: Res<'w, DrawSize>,
    window: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    hud: Res<'w, HudMode>,
    follow: Res<'w, Follow>,
    guides: Res<'w, DebugGizmos>,
    desktop: Res<'w, Desktop>,
    cart: Res<'w, CartStyle>,
    input: Res<'w, PlayerInput>,
}

impl Now<'_, '_> {
    fn holds(&self, item: Item) -> bool {
        match item {
            Item::Mode(kind) => self.display.kind == kind,
            Item::Readout { dev } => (*self.hud == HudMode::Dev) == dev,
            Item::ToggleReadout => *self.hud == HudMode::Dev,
            Item::Camera(follow) => *self.follow == follow,
            Item::Guides => self.guides.0,
            Item::Tuning => self.desktop.shows(Win::Tuning),
            _ => false,
        }
    }

    fn words(&self, says: Says) -> String {
        match says {
            Says::Where => {
                let far = (self.sim.cur.s_max - START_S).max(0.0);
                format!("{far:.0} m into seed {}", self.seed.0)
            }
            Says::Seed => self.entry.value.to_string(),
            Says::Balance => balance::word(self.sim.params.roll_mode).into(),
            Says::Display => self.display.kind.label().into(),
            Says::Resolution => {
                let full = self.window.single().map(Window::physical_size);
                let drawn = self.size.pixels(full.unwrap_or_default());
                let percent = self.size.percent();
                format!("{} by {} pixels ({percent} %)", drawn.x, drawn.y)
            }
            Says::Cart => {
                let name = self.cart.preset_index().map(|i| CartStyle::PRESETS[i].0);
                format!("Cart: {}", name.unwrap_or("your own"))
            }
            Says::Clock => clock(&chrono::Local::now()),
            Says::Hint(hint) => {
                let (pad, keys) = match hint {
                    Hint::Choose => ("A  choose", "Enter  choose"),
                    Hint::Back => ("B  back", "Esc  back"),
                    Hint::Start => ("LB  Tools", "T  Tools"),
                    Hint::Next => ("RB  next window", "W  next window"),
                    Hint::Digits => (
                        "A  type    X  erase    Y  ride",
                        "Type it, or click the digits",
                    ),
                };
                if self.input.gamepad_connected {
                    pad
                } else {
                    keys
                }
                .into()
            }
        }
    }
}

/// "9:40 PM", as on the website's taskbar.
fn clock<Tz: chrono::TimeZone>(t: &chrono::DateTime<Tz>) -> String {
    use chrono::Timelike;
    let (pm, hour) = t.hour12();
    let half = if pm { "PM" } else { "AM" };
    format!("{hour}:{:02} {half}", t.minute())
}

fn say(now: Now, mut texts: Query<(&Says, &mut Text)>) {
    for (says, mut text) in &mut texts {
        let want = now.words(*says);
        if text.0 != want {
            text.0 = want;
        }
    }
}

fn slide(size: Res<DrawSize>, mut thumbs: Query<&mut Node, With<SizeThumb>>) {
    let left = percent(size.along() * 100.0);
    for mut node in &mut thumbs {
        if node.left != left {
            node.left = left;
        }
    }
}

fn mark(now: Now, mut marks: Query<(&Mark, &mut Visibility)>) {
    for (mark, mut seen) in &mut marks {
        seen.set_if_neq(if now.holds(mark.0) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn the_clock_reads_as_the_sites() {
        let at = |h, m| clock(&chrono::Utc.with_ymd_and_hms(2026, 12, 25, h, m, 0).unwrap());
        assert_eq!(at(0, 5), "12:05 AM");
        assert_eq!(at(12, 0), "12:00 PM");
        assert_eq!(at(21, 40), "9:40 PM");
    }

    #[test]
    fn every_line_of_the_start_menu_has_a_name() {
        for item in START.into_iter().flatten() {
            assert!(!start_line(*item).1.is_empty(), "{item:?}");
        }
    }
}
