//! The tuning panel on the screen: one window in the desktop's look, over the ride and over the
//! paused desktop alike. It is made anew when its page changes; numbers, thumbs and marks follow the
//! values every frame. The mouse is heard here and handed on.

use bevy::input::mouse::MouseScrollUnit;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use bevy::window::PrimaryWindow;

use super::panel::{Spot, Tab, OVER_ROWS, ROW};
use super::settings::{changed, Page, Setting, Shape, SETTINGS};
use super::TuningPanel;
use crate::plugins::cart_model::CartStyle;
use crate::plugins::input::PlayerInput;
use crate::plugins::menus::ActiveMenu;
use crate::plugins::xp::look::{self, down, hex, Face, Icon, Look};
use crate::plugins::xp::pieces::{along, Pen, THUMB};
use crate::plugins::xp::{Desktop, Win};

/// The window's size, in the desktop's own pixels. It ends over the HUD's speed.
const WIDTH: f32 = 384.0;
const HEIGHT: f32 = 548.0;
/// From the edges of the screen, the first time.
const MARGIN: f32 = 10.0;
/// The page's colour.
const PAPER: Color = hex(0xfcfcfe);

/// What the mouse did since the last frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hand {
    Choose(Spot),
    Slide(usize, f64),
    PutBack(usize),
    Close,
}

#[derive(Component)]
pub(super) struct Root;

#[derive(Component)]
pub(super) struct TitleBar;

/// Something the focus can be on, and how it shows it.
#[derive(Component)]
pub(super) struct OnSpot {
    pub spot: Spot,
    lit: Option<bool>,
}

fn on(spot: Spot) -> impl Bundle {
    (
        OnSpot { spot, lit: None },
        Hovered::default(),
        Outline::new(px(2), px(0), Color::NONE),
    )
}

/// Text that follows the values.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Says {
    Changed,
    Name(usize),
    Number(usize),
    Word(usize),
    Preset,
    Look,
    Clearance,
    Help,
    Keys,
}

#[derive(Component)]
pub(super) struct Thumb(usize);

/// The groove of a colour's slider shows the colours it can make.
#[derive(Component)]
pub(super) struct Groove(usize);

#[derive(Component)]
pub(super) struct Ticked(usize);

/// The green arrow that puts a value back.
#[derive(Component)]
pub(super) struct PutBack(usize);

/// The rows, which scroll on Changed, and the bar beside them.
#[derive(Component)]
pub(super) struct List;

#[derive(Component)]
pub(super) struct ListBar;

/// What the window was made for; anything else, and it is made anew.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Made {
    k: f32,
    tab: Tab,
    part: usize,
    rows: Vec<usize>,
}

/// Puts the window up, takes it down, and makes it anew for another page or screen.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    mut commands: Commands,
    root: Query<Entity, With<Root>>,
    look: Option<Res<Look>>,
    (mut fonts, mut images): (ResMut<Assets<Font>>, ResMut<Assets<Image>>),
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut desktop: ResMut<Desktop>,
    mut panel: ResMut<TuningPanel>,
    mut made: Local<Option<Made>>,
) {
    let size = Vec2::new(window.width(), window.height());
    if !desktop.shows(Win::Tuning) || size.min_element() < 1.0 {
        for e in &root {
            commands.entity(e).despawn();
        }
        *made = None;
        return;
    }
    let Some(look) = look else {
        commands.insert_resource(Look::load(&mut fonts, &mut images));
        return;
    };
    let whole = look::scale(size);
    let area = size / whole - Vec2::new(0.0, look::BAR);
    if desktop.area != area {
        desktop.set_area(area);
    }
    if !std::mem::replace(&mut panel.placed, true) {
        let corner = Vec2::new(area.x - WIDTH - MARGIN, MARGIN);
        let by = corner - desktop.place(Win::Tuning);
        desktop.measured(Win::Tuning, Vec2::new(WIDTH, HEIGHT));
        desktop.move_by(Win::Tuning, by);
    }
    let want = Made {
        // (`UiScale` is the desktop's while paused and 1 over the ride.)
        k: whole / scale.0,
        tab: panel.panel.tab,
        part: panel.panel.open_part(),
        rows: panel.panel.rows(),
    };
    if made.as_ref() == Some(&want) && !root.is_empty() {
        return;
    }
    for e in &root {
        commands.entity(e).despawn();
    }
    let pen = Pen {
        look: &look,
        k: want.k,
    };
    spawn_window(&mut commands, &pen, &want, panel.panel.page());
    *made = Some(want);
}

fn spawn_window(commands: &mut Commands, pen: &Pen, made: &Made, page: Option<Page>) {
    commands
        .spawn((
            Name::new("Tuning"),
            Root,
            Hovered::default(),
            Node {
                position_type: PositionType::Absolute,
                width: pen.px(WIDTH),
                height: pen.px(HEIGHT),
                flex_direction: FlexDirection::Column,
                border: pen.sides(3.0, 3.0, 0.0, 3.0),
                border_radius: pen.round_top(8.0),
                ..default()
            },
            BackgroundColor(look::FACE),
            BorderColor::all(look::frame(true)),
            look::shadow(12.0 * pen.k),
            GlobalZIndex(OVER_THE_RIDE),
        ))
        .observe(|_: On<PointerPress>, mut desktop: ResMut<Desktop>| {
            desktop.start = None;
            desktop.raise(Win::Tuning);
        })
        .observe(|mut click: On<PointerClick>| click.propagate(false))
        .with_children(|w| {
            title_bar(w, pen);
            tabs(w, pen, made.tab);
            w.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_height: px(0),
                    margin: pen.axes(7.0, 0.0),
                    padding: pen.axes(8.0, 7.0),
                    row_gap: pen.px(6.0),
                    border: pen.all(1.0),
                    ..default()
                },
                BackgroundColor(PAPER),
                BorderColor::all(hex(0x919b9c)),
            ))
            .with_children(|p| {
                if made.tab == Tab::Cart {
                    start_from(p, pen);
                }
                if made.tab.pages().len() > 1 {
                    parts(p, pen, made);
                }
                rows(p, pen, made, page.map_or("What you changed", Page::name));
                if matches!(page, Some(Page::Wheels | Page::Tub)) {
                    p.spawn((Says::Clearance, pen.text(Face::Text, 11.0, look::PALE, "")));
                }
            });
            foot(w, pen, made.tab);
            status_bar(w, pen);
        });
}

/// Over the score card, which stands at 10; under the desktop's windows while they are up it has its
/// place among them ([`place`]).
const OVER_THE_RIDE: i32 = 15;

fn title_bar(w: &mut ChildSpawnerCommands, pen: &Pen) {
    let k = pen.k;
    w.spawn((
        TitleBar,
        Node {
            height: pen.px(29.0),
            flex_shrink: 0.0,
            align_items: AlignItems::Center,
            column_gap: pen.px(5.0),
            padding: pen.sides(4.0, 3.0, 0.0, 0.0),
            // Over the frame at both sides.
            margin: pen.axes(-3.0, 0.0),
            border_radius: pen.round_top(8.0),
            ..default()
        },
        look::title_bar(true),
    ))
    .observe(
        move |drag: On<PointerDrag>, scale: Res<UiScale>, mut desktop: ResMut<Desktop>| {
            if drag.button == PointerButton::Primary {
                desktop.move_by(Win::Tuning, drag.delta / (scale.0 * k));
            }
        },
    )
    .with_children(|bar| {
        bar.spawn(pen.icon(Icon::Sliders, 16.0));
        bar.spawn((
            pen.text(Face::Title, 13.0, Color::WHITE, Win::Tuning.title()),
            TextShadow {
                offset: Vec2::splat(k),
                color: hex(0x0f1089),
            },
        ));
        bar.spawn(pen.gap());
        bar.spawn(pen.close())
            .observe(
                |mut click: On<PointerClick>, mut panel: ResMut<TuningPanel>| {
                    click.propagate(false);
                    panel.hands.push(Hand::Close);
                },
            )
            .with_child(pen.icon(Icon::Close, 11.0));
    });
}

/// The mouse chooses `spot` by a click on this.
fn chosen_by_click(node: &mut EntityCommands, spot: Spot) {
    node.observe(
        move |mut click: On<PointerClick>, mut panel: ResMut<TuningPanel>| {
            click.propagate(false);
            panel.hands.push(Hand::Choose(spot));
        },
    );
}

fn tabs(w: &mut ChildSpawnerCommands, pen: &Pen, open: Tab) {
    w.spawn(Node {
        align_items: AlignItems::End,
        height: pen.px(28.0),
        flex_shrink: 0.0,
        padding: pen.sides(8.0, 8.0, 5.0, 0.0),
        ..default()
    })
    .with_children(|line| {
        for tab in Tab::ALL {
            let front = tab == open;
            let colours = if front {
                down(&[(0xe68b2c, 0.0), (0xffc73c, 9.0), (0xfcfcfe, 10.0)])
            } else {
                down(&[(0xffffff, 0.0), (0xecebe5, 80.0), (0xd8d0c4, 100.0)])
            };
            let mut button = line.spawn((
                Node {
                    height: pen.px(if front { 23.0 } else { 20.0 }),
                    align_items: AlignItems::Center,
                    padding: pen.axes(9.0, 0.0),
                    border: pen.sides(1.0, 1.0, 1.0, 0.0),
                    border_radius: pen.round_top(3.0),
                    ..default()
                },
                colours,
                BorderColor::all(hex(0x919b9c)),
                on(Spot::Tab(tab)),
            ));
            chosen_by_click(&mut button, Spot::Tab(tab));
            button.with_children(|b| {
                let mut name = b.spawn(pen.text(Face::Text, 12.0, look::INK, tab.name()));
                if tab == Tab::Changed {
                    name.insert(Says::Changed);
                }
            });
        }
    });
}

fn push(
    line: &mut ChildSpawnerCommands,
    pen: &Pen,
    spot: Spot,
    (icon, face, name): (Option<Icon>, Face, &str),
) {
    let mut button = line.spawn((
        pen.button(Node {
            height: pen.px(22.0),
            padding: pen.axes(7.0, 0.0),
            ..default()
        }),
        on(spot),
    ));
    chosen_by_click(&mut button, spot);
    button.with_children(|b| {
        if let Some(icon) = icon {
            b.spawn(pen.icon(icon, 14.0));
        }
        let mut words = b.spawn(pen.text(face, 12.0, look::INK, name));
        if spot == Spot::Look {
            words.insert(Says::Look);
        }
    });
}

fn a_line(pen: &Pen) -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: pen.px(5.0),
        flex_shrink: 0.0,
        ..default()
    }
}

/// The cart to start from, and a look at it from the side.
fn start_from(p: &mut ChildSpawnerCommands, pen: &Pen) {
    p.spawn(a_line(pen)).with_children(|line| {
        line.spawn(pen.text(Face::Text, 12.0, look::INK, "Start from"));
        let mut field = line.spawn((
            pen.field(Node {
                width: pen.px(118.0),
                height: pen.px(21.0),
                padding: pen.sides(5.0, 1.0, 0.0, 0.0),
                ..default()
            }),
            on(Spot::Preset),
        ));
        chosen_by_click(&mut field, Spot::Preset);
        field.with_children(|b| {
            b.spawn((Says::Preset, pen.text(Face::Text, 12.0, look::INK, "")));
            b.spawn(pen.gap());
            pen.drop(b, 17.0);
        });
        line.spawn(pen.gap());
        push(
            line,
            pen,
            Spot::Look,
            (Some(Icon::LookRound), Face::Text, "Look at the cart"),
        );
    });
}

fn parts(p: &mut ChildSpawnerCommands, pen: &Pen, made: &Made) {
    p.spawn(a_line(pen)).with_children(|line| {
        for (n, page) in made.tab.pages().iter().enumerate() {
            let face = if n == made.part {
                Face::Bold
            } else {
                Face::Text
            };
            push(line, pen, Spot::Part(n), (None, face, page.name()));
        }
    });
}

/// The page's settings in a thin box, its name in blue over them.
fn rows(p: &mut ChildSpawnerCommands, pen: &Pen, made: &Made, name: &str) {
    p.spawn(Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(0),
        ..default()
    })
    .with_children(|room| {
        room.spawn((
            List,
            ScrollPosition::default(),
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px(0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
        ))
        .observe(
            |mut wheel: On<PointerScroll>, mut panel: ResMut<TuningPanel>| {
                wheel.propagate(false);
                let by = match wheel.unit {
                    MouseScrollUnit::Line => wheel.y * 2.0 * ROW,
                    MouseScrollUnit::Pixel => wheel.y,
                };
                panel.panel.scroll -= by;
            },
        )
        .with_children(|list| {
            list.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_shrink: 0.0,
                    border: pen.all(1.0),
                    border_radius: pen.round(4.0),
                    padding: pen.sides(5.0, 5.0, 0.0, 4.0),
                    ..default()
                },
                BorderColor::all(hex(0xd0d0bf)),
            ))
            .with_children(|g| {
                g.spawn(Node {
                    height: pen.px(OVER_ROWS),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    padding: pen.axes(3.0, 0.0),
                    ..default()
                })
                .with_child(pen.text(Face::Text, 12.0, look::GROUP, name));
                for i in &made.rows {
                    row(g, pen, *i, &SETTINGS[*i]);
                }
                if made.rows.is_empty() {
                    let none = "Nothing yet. What you change shows up here.";
                    g.spawn(Node {
                        height: pen.px(ROW),
                        padding: pen.axes(3.0, 0.0),
                        ..default()
                    })
                    .with_child(pen.text(Face::Text, 12.0, look::PALE, none));
                }
            });
        });
        room.spawn((
            ListBar,
            Node {
                position_type: PositionType::Absolute,
                right: pen.px(-6.0),
                width: pen.px(4.0),
                border_radius: pen.round(2.0),
                display: Display::None,
                ..default()
            },
            BackgroundColor(hex(0xaec8f7)),
            Pickable::IGNORE,
        ));
    });
}

/// How far along the slider under the pointer is.
fn pulled(
    pointer: Vec2,
    node: &ComputedNode,
    at: &UiGlobalTransform,
    window: &Window,
    thumb: f32,
) -> Option<f64> {
    let spot = node.normalize_point(*at, pointer * window.scale_factor())?;
    let width = node.size().x * node.inverse_scale_factor();
    Some(along(spot.x, thumb / width.max(1.0)))
}

/// One value: its name, its slider and number or its box, and the way back.
fn row(g: &mut ChildSpawnerCommands, pen: &Pen, i: usize, s: &Setting) {
    let mut row = g.spawn((
        Node {
            height: pen.px(ROW),
            flex_shrink: 0.0,
            align_items: AlignItems::Center,
            column_gap: pen.px(6.0),
            padding: pen.axes(3.0, 0.0),
            border_radius: pen.round(3.0),
            ..default()
        },
        BackgroundColor(Color::NONE),
        on(Spot::Row(i)),
    ));
    if !matches!(s.shape, Shape::Slide { .. }) {
        chosen_by_click(&mut row, Spot::Row(i));
    }
    row.with_children(|r| {
        r.spawn(Node {
            width: pen.px(134.0),
            flex_shrink: 0.0,
            overflow: Overflow::clip(),
            ..default()
        })
        .with_child((Says::Name(i), pen.text(Face::Text, 12.0, look::INK, s.name)));
        match s.shape {
            Shape::Slide { .. } => {
                slider(r, pen, i);
                let mut number = r.spawn(pen.field(Node {
                    width: pen.px(62.0),
                    height: pen.px(19.0),
                    justify_content: JustifyContent::End,
                    padding: pen.axes(4.0, 0.0),
                    overflow: Overflow::clip(),
                    ..default()
                }));
                chosen_by_click(&mut number, Spot::Row(i));
                number.with_child((
                    Says::Number(i),
                    TextBackgroundColor(Color::NONE),
                    pen.text(Face::Text, 12.0, look::INK, ""),
                ));
            }
            Shape::Tick => {
                r.spawn(pen.field(Node {
                    width: pen.px(14.0),
                    height: pen.px(14.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                }))
                .with_child((Ticked(i), pen.icon(Icon::Tick, 11.0)));
                r.spawn(pen.gap());
            }
            Shape::Pick(_) => {
                r.spawn(pen.field(Node {
                    width: pen.px(92.0),
                    height: pen.px(20.0),
                    padding: pen.sides(5.0, 1.0, 0.0, 0.0),
                    ..default()
                }))
                .with_children(|b| {
                    b.spawn((Says::Word(i), pen.text(Face::Text, 12.0, look::INK, "")));
                    b.spawn(pen.gap());
                    pen.drop(b, 16.0);
                });
                r.spawn(pen.gap());
            }
        }
        r.spawn((PutBack(i), pen.icon(Icon::Again, 14.0))).observe(
            move |mut click: On<PointerClick>, mut panel: ResMut<TuningPanel>| {
                click.propagate(false);
                panel.hands.push(Hand::PutBack(i));
            },
        );
    });
}

fn slider(r: &mut ChildSpawnerCommands, pen: &Pen, i: usize) {
    const TALL: f32 = 20.0;
    let thumb = THUMB * pen.k;
    r.spawn(Node {
        flex_grow: 1.0,
        height: pen.px(TALL),
        ..default()
    })
    .observe(
        move |press: On<PointerPress>,
              nodes: Query<(&ComputedNode, &UiGlobalTransform)>,
              window: Single<&Window, With<PrimaryWindow>>,
              mut panel: ResMut<TuningPanel>| {
            let Ok((node, at)) = nodes.get(press.entity) else {
                return;
            };
            if press.button == PointerButton::Primary {
                let f = pulled(press.pointer.position, node, at, &window, thumb);
                panel.hands.extend(f.map(|f| Hand::Slide(i, f)));
            }
        },
    )
    .observe(
        move |drag: On<PointerDrag>,
              nodes: Query<(&ComputedNode, &UiGlobalTransform)>,
              window: Single<&Window, With<PrimaryWindow>>,
              mut panel: ResMut<TuningPanel>| {
            let Ok((node, at)) = nodes.get(drag.entity) else {
                return;
            };
            if drag.button == PointerButton::Primary {
                let f = pulled(drag.pointer.position, node, at, &window, thumb);
                panel.hands.extend(f.map(|f| Hand::Slide(i, f)));
            }
        },
    )
    .with_children(|area| pen.slider(area, TALL, Groove(i), Thumb(i)));
}

fn foot(w: &mut ChildSpawnerCommands, pen: &Pen, tab: Tab) {
    w.spawn(Node {
        padding: pen.axes(8.0, 7.0),
        ..a_line(pen)
    })
    .with_children(|line| {
        push(line, pen, Spot::Copy, (None, Face::Bold, "Copy tuning"));
        if tab == Tab::Changed {
            push(
                line,
                pen,
                Spot::Load,
                (None, Face::Text, "Load my last copy"),
            );
        }
        line.spawn(pen.gap());
        let reset = if tab == Tab::Changed {
            "Reset all"
        } else {
            "Reset this page"
        };
        push(line, pen, Spot::Reset, (None, Face::Text, reset));
        push(line, pen, Spot::Restart, (None, Face::Text, "Restart ride"));
    });
}

fn status_bar(w: &mut ChildSpawnerCommands, pen: &Pen) {
    w.spawn((
        Node {
            column_gap: pen.px(2.0),
            padding: pen.sides(3.0, 3.0, 3.0, 2.0),
            border: pen.sides(0.0, 0.0, 1.0, 0.0),
            flex_shrink: 0.0,
            ..default()
        },
        BorderColor::all(Color::WHITE),
    ))
    .with_children(|bar| {
        for (says, width) in [(Says::Help, None), (Says::Keys, Some(92.0))] {
            bar.spawn((
                Node {
                    flex_grow: if width.is_none() { 1.0 } else { 0.0 },
                    flex_basis: width.map_or(px(0), |v| pen.px(v)),
                    flex_shrink: 0.0,
                    height: pen.px(31.0),
                    padding: pen.axes(6.0, 1.0),
                    border: pen.all(1.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BorderColor {
                    left: hex(0xa7a69b),
                    top: hex(0xa7a69b),
                    right: Color::WHITE,
                    bottom: Color::WHITE,
                },
            ))
            .with_children(|cell| {
                cell.spawn((says, pen.text(Face::Text, 11.0, look::INK, "")))
                    .insert(TextLayout::default());
            });
        }
    });
}

/// Where the window stands, and among which.
pub(super) fn place(
    desktop: Res<Desktop>,
    menu: Res<ActiveMenu>,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut root: Query<(&mut Node, &mut GlobalZIndex, &mut BorderColor), With<Root>>,
    mut title: Query<&mut BackgroundGradient, With<TitleBar>>,
) {
    let paused = *menu == ActiveMenu::Pause;
    let front = !paused || desktop.active() == Some(Win::Tuning);
    let k = look::scale(Vec2::new(window.width(), window.height())) / scale.0;
    let at = desktop.place(Win::Tuning) * k;
    for (mut node, mut z, mut frame) in &mut root {
        if (node.left, node.top) != (px(at.x), px(at.y)) {
            node.left = px(at.x);
            node.top = px(at.y);
        }
        z.set_if_neq(GlobalZIndex(if paused {
            desktop.layer(Win::Tuning)
        } else {
            OVER_THE_RIDE
        }));
        frame.set_if_neq(BorderColor::all(look::frame(front)));
    }
    for mut colours in &mut title {
        colours.set_if_neq(look::title_bar(front));
    }
}

/// The focus shows while the pad, the keys or the mouse can use it; over the ride the arrows steer.
pub(super) fn light(
    panel: Res<TuningPanel>,
    mut spots: Query<(
        &mut OnSpot,
        &mut Outline,
        Option<&mut BackgroundColor>,
        Option<&mut BackgroundGradient>,
    )>,
) {
    for (mut on, mut outline, ground, gradient) in &mut spots {
        let lit = (panel.in_hand || panel.mouse_on) && panel.panel.focus == on.spot;
        if on.lit == Some(lit) {
            continue;
        }
        on.lit = Some(lit);
        outline.color = if lit { look::GLOW } else { Color::NONE };
        match on.spot {
            Spot::Row(_) => {
                if let Some(mut ground) = ground {
                    ground.0 = if lit { hex(0xfff6df) } else { Color::NONE };
                }
            }
            Spot::Tab(_) | Spot::Preset => {}
            Spot::Part(n) if n == panel.panel.open_part() => {
                if let Some(mut gradient) = gradient {
                    *gradient = down(&[(0xcfc9bd, 0.0), (0xecebe6, 100.0)]);
                }
            }
            _ => {
                if let Some(mut gradient) = gradient {
                    *gradient = look::push(lit);
                }
            }
        }
    }
}

/// Every word and number on it.
pub(super) fn say(
    panel: Res<TuningPanel>,
    look: Option<Res<Look>>,
    input: Res<PlayerInput>,
    real: Res<Time<Real>>,
    mut texts: Query<(
        &Says,
        &mut Text,
        &mut TextColor,
        &mut TextFont,
        Option<&mut TextBackgroundColor>,
    )>,
) {
    let Some(look) = look else { return };
    let (now, home) = (&panel.now, &panel.home);
    for (says, mut text, mut ink, mut font, behind) in &mut texts {
        let mut colour = ink.0;
        let want = match says {
            Says::Changed => {
                let n = changed(now, home).len();
                format!("Changed ({n})")
            }
            Says::Name(i) => {
                let s = &SETTINGS[*i];
                let face = if s.changed(now, home) {
                    Face::Bold
                } else {
                    Face::Text
                };
                let want = look.font(face);
                if font.font != want {
                    font.font = want;
                }
                s.name.into()
            }
            Says::Number(i) => {
                let typing = panel.panel.typing.as_ref().filter(|t| t.row == *i);
                let picked = typing.is_some_and(|t| t.picked);
                if let Some(mut behind) = behind {
                    behind.set_if_neq(TextBackgroundColor(if picked {
                        look::PICKED
                    } else {
                        Color::NONE
                    }));
                }
                colour = if picked { Color::WHITE } else { look::INK };
                match typing {
                    Some(t) if t.picked => t.text.clone(),
                    Some(t) => format!("{}|", t.text),
                    None => SETTINGS[*i].shown(now),
                }
            }
            Says::Word(i) => SETTINGS[*i].shown(now),
            Says::Preset => {
                let name = now.cart.preset_index().map(|i| CartStyle::PRESETS[i].0);
                name.unwrap_or("Your own").into()
            }
            Says::Look => if panel.looking {
                "Back to the ride"
            } else {
                "Look at the cart"
            }
            .into(),
            Says::Clearance => {
                let gap = panel.clearance * 1000.0;
                if gap < 5.0 {
                    colour = hex(0xc0301c);
                    if gap < 0.0 {
                        format!("The wheels cut {:.0} mm into the tub.", -gap)
                    } else {
                        format!("Only {gap:.0} mm between the wheels and the tub.")
                    }
                } else {
                    colour = look::PALE;
                    format!("{gap:.0} mm between the wheels and the tub.")
                }
            }
            Says::Help => help(&panel, real.elapsed_secs_f64()),
            Says::Keys => if panel.in_hand
                && input.gamepad_connected
                && matches!(panel.panel.focus, Spot::Row(_))
            {
                "X  puts it back"
            } else {
                "F2 hides this"
            }
            .into(),
        };
        if text.0 != want {
            text.0 = want;
        }
        if ink.0 != colour {
            ink.0 = colour;
        }
    }
}

/// The line at the foot: what was just done, else what the value under the focus does and what the
/// file calls it.
fn help(panel: &TuningPanel, now: f64) -> String {
    if let Some((said, until)) = &panel.said {
        if now < *until {
            return said.clone();
        }
    }
    match panel.panel.focus {
        Spot::Row(i) if panel.in_hand || panel.mouse_on => {
            let s = &SETTINGS[i];
            match (s.help, s.key) {
                (help, "") => help.into(),
                ("", key) => format!("In the file: {key}"),
                (help, key) => format!("{help} In the file: {key}"),
            }
        }
        _ => String::new(),
    }
}

/// Thumbs, colours, ticks and the arrows back.
#[allow(clippy::type_complexity)]
pub(super) fn mark(
    panel: Res<TuningPanel>,
    mut thumbs: Query<(&Thumb, &mut Node)>,
    mut grooves: Query<(Entity, &Groove, Option<&mut BackgroundGradient>)>,
    mut seen: Query<
        (Option<&Ticked>, Option<&PutBack>, &mut Visibility),
        Or<(With<Ticked>, With<PutBack>)>,
    >,
    mut commands: Commands,
) {
    let (now, home) = (&panel.now, &panel.home);
    for (thumb, mut node) in &mut thumbs {
        let left = percent(SETTINGS[thumb.0].along(now) as f32 * 100.0);
        if node.left != left {
            node.left = left;
        }
    }
    for (e, groove, gradient) in &mut grooves {
        let Some(ends) = SETTINGS[groove.0].colours(now) else {
            continue;
        };
        let stop = |c: [f32; 3], at| ColorStop::percent(Color::srgb_from_array(c), at);
        let want: BackgroundGradient = LinearGradient::new(
            LinearGradient::TO_RIGHT,
            vec![stop(ends[0], 0.0), stop(ends[1], 100.0)],
        )
        .in_color_space(InterpolationColorSpace::Srgba)
        .into();
        match gradient {
            Some(mut gradient) => {
                gradient.set_if_neq(want);
            }
            None => {
                commands.entity(e).insert(want);
            }
        }
    }
    for (ticked, back, mut seen) in &mut seen {
        let on = match (ticked, back) {
            (Some(t), _) => (SETTINGS[t.0].get)(now) > 0.5,
            (_, Some(b)) => SETTINGS[b.0].changed(now, home),
            _ => true,
        };
        seen.set_if_neq(if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// The list on Changed: scrolled by the wheel, and after the focus.
pub(super) fn scroll(
    mut panel: ResMut<TuningPanel>,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut lists: Query<(&ComputedNode, &mut ScrollPosition), With<List>>,
    mut bars: Query<&mut Node, With<ListBar>>,
) {
    let k = look::scale(Vec2::new(window.width(), window.height())) / scale.0;
    for (node, mut at) in &mut lists {
        let own = node.inverse_scale_factor() / k;
        let (room, all) = (node.size().y * own, node.content_size().y * own);
        // (Not laid out yet.)
        if room < 1.0 {
            continue;
        }
        let panel = &mut panel.bypass_change_detection().panel;
        panel.show_focus(room);
        panel.scroll = panel.scroll.clamp(0.0, (all - room).max(0.0));
        let to = Vec2::new(0.0, panel.scroll * k);
        if at.0 != to {
            at.0 = to;
        }
        for mut bar in &mut bars {
            let (shown, top, tall) = if all > room + 1.0 {
                (Display::Flex, panel.scroll / all, room / all)
            } else {
                (Display::None, 0.0, 0.0)
            };
            let (top, tall) = (percent(top * 100.0), percent(tall * 100.0));
            if (bar.display, bar.top, bar.height) != (shown, top, tall) {
                (bar.display, bar.top, bar.height) = (shown, top, tall);
            }
        }
    }
}
