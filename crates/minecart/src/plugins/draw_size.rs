//! The ride drawn smaller than the screen and stretched over it (user, 2026-12-30: "a way to
//! change the game resolution while still being fullscreen"): the slider in Display Properties.
//! Only the ride is: menus, HUD and notes are put on top of the stretched picture at the
//! screen's own size. The window and the monitor are left alone, so it is the same in a window
//! and in both kinds of fullscreen.
//!
//! The camera draws into the top left corner of its picture (`MainPassResolutionOverride`), then
//! `stretch.wesl` spreads that corner over all of it. At full size neither is there.

use bevy::asset::embedded_asset;
use bevy::camera::MainPassResolutionOverride;
use bevy::core_pipeline::fullscreen_material::{
    FullscreenMaterial, FullscreenMaterialPipelineId, FullscreenMaterialPlugin,
};
use bevy::prelude::*;
use bevy::render::extract_component::ExtractComponent;
use bevy::render::render_resource::{PipelineCache, ShaderType};
use bevy::render::view::ExtractedView;
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::shader::ShaderRef;

pub struct DrawSizePlugin;

impl Plugin for DrawSizePlugin {
    fn build(&self, app: &mut App) {
        let cli = app.world().resource::<crate::CliOptions>();
        let size = DrawSize::load(cli.draw_at);
        embedded_asset!(app, "stretch.wesl");
        app.insert_resource(size)
            .add_plugins(FullscreenMaterialPlugin::<Stretch>::default())
            .add_systems(Update, apply_size);
        let Some(render) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render.add_systems(
            Render,
            draw_smaller
                .after(RenderSystems::ExtractCommands)
                .before(RenderSystems::CreateViews),
        );
    }
}

/// How large the ride is drawn, in percent of the screen's width and height. The percentage is
/// what is remembered, so it fits on another screen too.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrawSize {
    percent: u32,
}

impl DrawSize {
    const KEY: &'static str = "resolution";
    const LEAST: u32 = 50;
    const FULL: u32 = 100;
    const STEP: u32 = 10;

    /// The remembered size, or `--draw-at`'s for this run.
    fn load(cli: Option<u32>) -> Self {
        let saved = || crate::settings::get(Self::KEY).and_then(|v| v.parse().ok());
        Self::of(cli.or_else(saved).unwrap_or(Self::FULL))
    }

    /// The step nearest to `percent`.
    fn of(percent: u32) -> Self {
        let percent = percent.clamp(Self::LEAST, Self::FULL);
        Self {
            percent: (percent + Self::STEP / 2) / Self::STEP * Self::STEP,
        }
    }

    pub fn percent(self) -> u32 {
        self.percent
    }

    /// One step more (1) or less (-1), as far as it goes.
    pub fn step(self, by: i32) -> Self {
        Self::of((self.percent as i32 + by * Self::STEP as i32).max(0) as u32)
    }

    /// Where it stands on the slider, 0 to 1.
    pub fn along(self) -> f32 {
        (self.percent - Self::LEAST) as f32 / (Self::FULL - Self::LEAST) as f32
    }

    /// The step nearest to that place on the slider.
    pub fn at(along: f64) -> Self {
        let span = f64::from(Self::FULL - Self::LEAST);
        Self::of(Self::LEAST + (along.clamp(0.0, 1.0) * span).round() as u32)
    }

    /// Take `size` and remember it.
    pub fn set(&mut self, size: Self) {
        if *self != size {
            *self = size;
            crate::settings::set(Self::KEY, &size.percent.to_string());
            info!("resolution: {} %", size.percent);
        }
    }

    /// The pixels drawn on a screen, or in a window, of `full` pixels.
    pub fn pixels(self, full: UVec2) -> UVec2 {
        // (Never more than there are, never none.)
        ((full * self.percent + Self::FULL / 2) / Self::FULL).max(UVec2::ONE)
    }
}

/// On the camera while the ride is drawn smaller; not there at full size.
#[derive(Component, ExtractComponent, ShaderType, Debug, Clone, Copy, Default, PartialEq)]
#[extract_app(RenderApp)]
pub struct Stretch {
    /// The pixels drawn, from the top left corner; [`draw_smaller`] fills it in.
    size: Vec2,
    percent: u32,
}

impl FullscreenMaterial for Stretch {
    fn fragment_shader() -> ShaderRef {
        "embedded://minecart/plugins/stretch.wesl".into()
    }
}

fn apply_size(
    size: Res<DrawSize>,
    cameras: Query<(Entity, Option<&Stretch>), With<Camera3d>>,
    mut commands: Commands,
) {
    for (camera, now) in &cameras {
        let want = (size.percent < DrawSize::FULL).then_some(size.percent);
        if now.map(|s| s.percent) == want {
            continue;
        }
        match want {
            Some(percent) => commands.entity(camera).insert(Stretch {
                size: Vec2::ZERO,
                percent,
            }),
            None => commands.entity(camera).remove::<Stretch>(),
        };
    }
}

/// In the renderer, before anything asks how large the view is. The size is worked out here, from
/// the picture that is about to be drawn: a window that has just changed its size is never asked
/// for more than it has.
#[allow(clippy::type_complexity)]
fn draw_smaller(
    mut views: Query<(
        Entity,
        &mut ExtractedView,
        Option<&mut Stretch>,
        Option<&FullscreenMaterialPipelineId<Stretch>>,
        Has<MainPassResolutionOverride>,
    )>,
    pipelines: Res<PipelineCache>,
    mut commands: Commands,
) {
    for (entity, mut view, stretch, pipeline, smaller) in &mut views {
        let full = view.viewport.zw();
        // Until the graphics card has the stretching ready (a moment, the first time) the ride is
        // drawn at full size: otherwise its corner would be seen as it is.
        let ready = pipeline.is_some_and(|p| pipelines.get_render_pipeline(p.0).is_some());
        let size = stretch.map(|mut stretch| {
            let percent = if ready {
                stretch.percent
            } else {
                DrawSize::FULL
            };
            let size = DrawSize { percent }.pixels(full);
            stretch.size = size.as_vec2();
            size
        });
        match size.filter(|size| *size != full) {
            Some(size) => {
                // The lamps near a pixel are looked up by where it is in the view.
                view.viewport.z = size.x;
                view.viewport.w = size.y;
                commands
                    .entity(entity)
                    .insert(MainPassResolutionOverride(size));
            }
            None if smaller => {
                commands
                    .entity(entity)
                    .remove::<MainPassResolutionOverride>();
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slider_has_six_steps_and_stops_at_both_ends() {
        let mut size = DrawSize::of(100);
        let mut seen = vec![size.percent()];
        for _ in 0..8 {
            size = size.step(-1);
            seen.push(size.percent());
        }
        assert_eq!(seen, [100, 90, 80, 70, 60, 50, 50, 50, 50]);
        assert_eq!(size.step(1).percent(), 60);
        assert_eq!(DrawSize::of(100).step(1).percent(), 100);
    }

    #[test]
    fn the_thumb_stands_where_the_mouse_let_it_go() {
        for percent in [50, 60, 70, 80, 90, 100] {
            let size = DrawSize::of(percent);
            assert_eq!(DrawSize::at(f64::from(size.along())), size);
        }
        assert_eq!(DrawSize::at(0.27).percent(), 60);
        assert_eq!(DrawSize::at(-3.0).percent(), 50);
        assert_eq!(DrawSize::at(3.0).percent(), 100);
    }

    #[test]
    fn a_size_from_the_file_or_the_command_line_is_one_of_the_steps() {
        for (asked, got) in [
            (0, 50),
            (12, 50),
            (74, 70),
            (75, 80),
            (100, 100),
            (400, 100),
        ] {
            assert_eq!(DrawSize::of(asked).percent(), got, "{asked}");
        }
    }

    #[test]
    fn full_size_is_every_pixel_and_less_is_never_more_than_there_are() {
        let mac = UVec2::new(3072, 1920);
        assert_eq!(DrawSize::of(100).pixels(mac), mac);
        assert_eq!(DrawSize::of(70).pixels(mac), UVec2::new(2150, 1344));
        assert_eq!(DrawSize::of(50).pixels(mac), UVec2::new(1536, 960));
        for w in 1..50 {
            let full = UVec2::new(w, 1);
            for percent in [50, 70, 90, 100] {
                let size = DrawSize::of(percent).pixels(full);
                assert!(size.cmple(full).all() && size.min_element() > 0, "{size}");
            }
        }
    }
}
