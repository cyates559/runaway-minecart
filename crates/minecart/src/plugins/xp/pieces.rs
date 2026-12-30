//! Pieces of a window in the desktop's look, at any scale: the desktop itself is drawn at
//! [`look::scale`] through `UiScale`, but a window that stands over the ride shares the screen with a
//! HUD that has its own size, so it brings its scale along. The tuning panel is made of these.

use bevy::prelude::*;

use super::look::{self, down, hex, Face, Icon, Look};

/// Draws with the desktop's letters and icons, `k` times its own pixels.
pub struct Pen<'a> {
    pub look: &'a Look,
    pub k: f32,
}

/// How wide a slider's thumb is.
pub const THUMB: f32 = 10.0;

impl Pen<'_> {
    pub fn px(&self, v: f32) -> Val {
        Val::Px(v * self.k)
    }

    pub fn all(&self, v: f32) -> UiRect {
        UiRect::all(self.px(v))
    }

    pub fn axes(&self, x: f32, y: f32) -> UiRect {
        UiRect::axes(self.px(x), self.px(y))
    }

    /// Left, right, top, bottom.
    pub fn sides(&self, l: f32, r: f32, t: f32, b: f32) -> UiRect {
        UiRect::new(self.px(l), self.px(r), self.px(t), self.px(b))
    }

    pub fn round(&self, v: f32) -> BorderRadius {
        BorderRadius::all(self.px(v))
    }

    pub fn round_top(&self, v: f32) -> BorderRadius {
        BorderRadius::top(self.px(v))
    }

    pub fn text(
        &self,
        face: Face,
        size: f32,
        colour: Color,
        text: impl Into<String>,
    ) -> impl Bundle {
        self.look.text(face, size * self.k, colour, text)
    }

    pub fn icon(&self, icon: Icon, size: f32) -> impl Bundle {
        self.look.icon(icon, size * self.k)
    }

    /// Takes the room that is left in a line.
    pub fn gap(&self) -> Node {
        Node {
            flex_grow: 1.0,
            ..default()
        }
    }

    /// A push button without its words.
    pub fn button(&self, node: Node) -> impl Bundle {
        (
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: self.px(5.0),
                border: self.all(1.0),
                border_radius: self.round(3.0),
                flex_shrink: 0.0,
                ..node
            },
            BorderColor::all(hex(0x003c74)),
            look::push(false),
        )
    }

    /// A white box with a thin blue edge.
    pub fn field(&self, node: Node) -> impl Bundle {
        (
            Node {
                align_items: AlignItems::Center,
                border: self.all(1.0),
                flex_shrink: 0.0,
                ..node
            },
            BorderColor::all(hex(0x7f9db9)),
            BackgroundColor(Color::WHITE),
        )
    }

    /// The small blue button at the end of a box that goes through a few values.
    pub fn drop(&self, box_: &mut ChildSpawnerCommands, size: f32) {
        box_.spawn((
            Node {
                width: self.px(size),
                height: self.px(size),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: self.round(2.0),
                flex_shrink: 0.0,
                ..default()
            },
            down(&[(0xe1eafe, 0.0), (0xc3d3fd, 60.0), (0xaec8f7, 100.0)]),
        ))
        .with_child(self.icon(Icon::Down, 9.0));
    }

    /// The red X of a title bar.
    pub fn close(&self) -> impl Bundle {
        let red = hex(0xd9542b);
        (
            Node {
                width: self.px(21.0),
                height: self.px(21.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: self.all(1.0),
                border_radius: self.round(3.0),
                ..default()
            },
            BorderColor::all(Color::WHITE),
            BackgroundGradient::from(LinearGradient::new(
                LinearGradient::TO_BOTTOM_RIGHT,
                vec![
                    ColorStop::percent(Color::mix(&red, &Color::WHITE, 0.45), 0.0),
                    ColorStop::percent(red, 55.0),
                    ColorStop::percent(red, 100.0),
                ],
            )),
        )
    }

    /// A slider's groove and thumb inside `area`, which takes the mouse. Both let it through.
    /// `groove` and `thumb` are what the caller finds them by; the thumb stands at `left` percent.
    pub fn slider(
        &self,
        area: &mut ChildSpawnerCommands,
        height: f32,
        groove: impl Bundle,
        thumb: impl Bundle,
    ) {
        let thick = 4.0;
        area.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: self.px((height - thick) / 2.0),
                height: self.px(thick),
                border: self.all(1.0),
                border_radius: self.round(2.0),
                ..default()
            },
            BorderColor {
                top: hex(0x9d9c99),
                left: hex(0x9d9c99),
                right: Color::WHITE,
                bottom: Color::WHITE,
            },
            BackgroundColor(hex(0xf3f2ea)),
            Pickable::IGNORE,
            groove,
        ));
        area.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: self.px(THUMB),
                top: self.px(1.0),
                bottom: self.px(1.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|way| {
            way.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(0),
                    width: self.px(THUMB),
                    height: percent(100),
                    border: self.all(1.0),
                    border_radius: BorderRadius {
                        top_left: self.px(2.0).into(),
                        top_right: self.px(2.0).into(),
                        bottom_left: self.px(5.0).into(),
                        bottom_right: self.px(5.0).into(),
                    },
                    ..default()
                },
                BorderColor::all(hex(0x778892)),
                down(&[
                    (0x3cb43c, 0.0),
                    (0x3cb43c, 17.0),
                    (0xf7f6f1, 18.0),
                    (0xdcd9cb, 100.0),
                ]),
                Pickable::IGNORE,
                thumb,
            ));
        });
    }
}

/// Where on a slider `x` is, 0 at the left end of its thumb's way to 1: `x` from its middle and
/// `thumb`, both in parts of its width.
pub fn along(x: f32, thumb: f32) -> f64 {
    f64::from((x + 0.5 - thumb / 2.0) / (1.0 - thumb)).clamp(0.0, 1.0)
}

/// How far along the slider under the pointer is; its thumb is `thumb` wide.
pub fn pulled(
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_thumb_stands_under_the_mouse() {
        assert_eq!(along(-0.5, 0.1), 0.0);
        assert!(along(-0.45, 0.1) < 1e-6);
        assert!((along(0.0, 0.1) - 0.5).abs() < 1e-6);
        assert!((along(0.45, 0.1) - 1.0).abs() < 1e-6);
        assert_eq!(along(3.0, 0.1), 1.0, "pulled past the end");
    }
}
