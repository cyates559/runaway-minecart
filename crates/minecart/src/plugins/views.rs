//! Pictures of a place of the new mine from anywhere in it, drawn by the game itself
//! (`--views`, with `--place` and `--hidden`): for a pane that wants to look at a spot from
//! the side. What the rider sees is `--shot-s`.
//!
//! ```text
//! minecart --place cave --hidden --views 2:288:-4:1.5:3:0,0:190:3:2:6:0 --shot-dir <dir>
//! ```
//!
//! A view is `line:s:right:up:ahead:down`: from `right` and `up` metres off the rails of a line
//! at its metre `s`, looking at the rails `ahead` metres on and `down` metres under them. The
//! A view may also be `@x:y:z:x:y:z`, from one spot to another in the place's own metres: a
//! tester note says it for where its camera flew to (`fly::Whereabouts`). The
//! run stands still meanwhile and ends after the last one. A light is carried along, or half
//! the spots worth looking at would be black.

use bevy::prelude::*;
use glam::DVec3;
use minecart_gen::density::level_basis;

use super::camera::{CameraSet, ChaseCamera};
use super::place::Place;
use super::world::{Paused, WorldOffset};
use crate::CliOptions;

/// Frames before the first picture (the pipelines are built meanwhile), for each picture, and
/// after the last one.
const WARM: u32 = 240;
const EACH: u32 = 12;
const AFTER: u32 = 60;

pub struct ViewsPlugin;

impl Plugin for ViewsPlugin {
    fn build(&self, app: &mut App) {
        let wanted = |cli: Res<CliOptions>| !cli.views.is_empty();
        app.add_systems(
            Update,
            show_views
                .after(CameraSet)
                .run_if(resource_exists::<Place>)
                .run_if(wanted),
        );
    }
}

/// One picture asked for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum View {
    /// Off the rails of a line: `line:s:right:up:ahead:down`.
    Rails([f64; 6]),
    /// From here to there: `@x:y:z:x:y:z`.
    Spots([f64; 6]),
}

impl View {
    pub fn parse(v: &str) -> Option<View> {
        let v = v.trim();
        let (spots, v) = v.strip_prefix('@').map_or((false, v), |v| (true, v));
        let v: Option<Vec<f64>> = v.split(':').map(|x| x.trim().parse().ok()).collect();
        let v = v?.try_into().ok()?;
        Some(if spots {
            View::Spots(v)
        } else {
            View::Rails(v)
        })
    }

    /// The eye and what it looks at, in the place's own metres.
    fn eye_and_target(&self, place: &Place) -> Option<(DVec3, DVec3)> {
        match *self {
            View::Spots([a, b, c, x, y, z]) => Some((DVec3::new(a, b, c), DVec3::new(x, y, z))),
            View::Rails([line, s, right, up, ahead, down]) => {
                let way = place.rock.ways.get(line as usize)?;
                let f = way.at(s);
                let eye = f.pos + level_basis(f.tangent).0 * right + DVec3::Y * up;
                let to = way.at((s + ahead).clamp(0.0, way.len())).pos - DVec3::Y * down;
                Some((eye, to))
            }
        }
    }
}

#[derive(Component)]
struct Carried;

#[allow(clippy::too_many_arguments)]
fn show_views(
    mut frame: Local<u32>,
    cli: Res<CliOptions>,
    place: Res<Place>,
    offset: Res<WorldOffset>,
    mut camera: Single<&mut Transform, With<ChaseCamera>>,
    mut light: Query<&mut Transform, (With<Carried>, Without<ChaseCamera>)>,
    mut paused: ResMut<Paused>,
    mut virt: ResMut<Time<Virtual>>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    if *frame == 5 {
        paused.0 = true;
        virt.pause();
        commands.spawn((
            Carried,
            PointLight {
                intensity: 400_000.0,
                range: 60.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::default(),
        ));
    }
    let k = (frame.saturating_sub(WARM) / EACH) as usize;
    if k >= cli.views.len() {
        if *frame > WARM + EACH * cli.views.len() as u32 + AFTER {
            exit.write(AppExit::Success);
        }
        return;
    }
    let (Some((eye, to)), Some(stand)) = (
        cli.views[k].eye_and_target(&place),
        place.stands().min_by_key(|s| s.leg),
    ) else {
        return;
    };
    let (eye, to) = (stand.out(eye), stand.out(to));
    **camera =
        Transform::from_translation(offset.render(eye)).looking_at(offset.render(to), Vec3::Y);
    for mut at in &mut light {
        at.translation = camera.translation;
    }
    if frame
        .checked_sub(WARM)
        .is_some_and(|n| n % EACH == EACH / 2)
    {
        let path = std::path::Path::new(&cli.shot_dir).join(format!("view-{:02}.png", k + 1));
        info!(
            "view {} from {:?} → {}",
            k + 1,
            cli.views[k],
            path.display()
        );
        super::shots::take_pair(&mut commands, &path);
    }
}

#[cfg(test)]
mod tests {
    use super::View;

    #[test]
    fn a_view_is_off_the_rails_or_between_two_spots() {
        let six = [2.0, 288.0, -4.0, 1.5, 3.0, 0.0];
        assert_eq!(View::parse("2:288:-4:1.5:3:0"), Some(View::Rails(six)));
        assert_eq!(View::parse(" @2:288:-4:1.5:3:0"), Some(View::Spots(six)));
        assert_eq!(View::parse("2:288:-4:1.5:3"), None);
        assert_eq!(View::parse("@2:288:-4:x:3:0"), None);
    }
}
