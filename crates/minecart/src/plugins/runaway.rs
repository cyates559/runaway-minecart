//! The runaway cart (SPEC §7.6, R7): the visual of `minecart_sim::Runaway`'s scripted mover
//! (a darker copy of the player's cart with its own lamp, riding the rails behind the player),
//! and its hand-over to Avian when it rams the player or when the player crashes while it is
//! chasing. The stall timer and the chase itself run in the sim (`CartSim::runaway`, stepped
//! by `cart.rs`); this plugin only reads its events.

use bevy::prelude::*;
use minecart_sim::{RunawayEvent, RunawayPhase};

use super::cart::{Axles, BodyPose, CartSim, CartVisualSet, Wheel};
use super::cart_model::{build_lantern, build_tub, build_wheel, CartStyle, RUNAWAY_BEAM};
use super::derail::{spawn_bodies, DerailSet, RagdollAssets};
use super::meshes::flat_material;
use super::track::TrackState;
use super::world::WorldOffset;

pub struct RunawayPlugin;

impl Plugin for RunawayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunawayVisual>()
            .add_systems(FixedUpdate, runaway_events.after(DerailSet))
            .add_systems(Update, place_runaway.after(CartVisualSet));
    }
}

/// The runaway's drawn cart, while one is chasing.
#[derive(Component)]
pub struct RunawayCart;

#[derive(Component)]
pub struct RunawayWheel;

#[derive(Resource, Default)]
struct RunawayVisual {
    entity: Option<Entity>,
}

/// The runaway's look: the player's cart, weathered dark, with a dim red-shaded lamp.
fn runaway_style(style: &CartStyle) -> CartStyle {
    let mut st = *style;
    st.wood = [
        style.wood[0] * 0.55,
        style.wood[1] * 0.5,
        style.wood[2] * 0.45,
    ];
    st.steel = [
        style.steel[0] * 0.7,
        style.steel[1] * 0.6,
        style.steel[2] * 0.55,
    ];
    st
}

/// Spawn and place the drawn runaway while the sim says one is chasing; remove it otherwise.
#[allow(clippy::too_many_arguments)]
fn place_runaway(
    sim: Res<CartSim>,
    style: Res<CartStyle>,
    track: Res<TrackState>,
    offset: Res<WorldOffset>,
    mut visual: ResMut<RunawayVisual>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut bodies: Query<&mut Transform, With<RunawayCart>>,
    mut wheels: Query<&mut Transform, (With<RunawayWheel>, Without<RunawayCart>)>,
    lights: Option<Res<super::christmas::CartLights>>,
    mut commands: Commands,
) {
    let Some(s) = sim.runaway.s() else {
        if let Some(e) = visual.entity.take() {
            commands.entity(e).despawn();
        }
        return;
    };
    let Some(frame) = track.track.eval(s) else {
        return;
    };
    let pose = BodyPose::on_rail(&frame, 0.0, 0.0, 0.0, sim.runaway_params.v_runaway);
    let transform =
        Transform::from_translation(offset.render(pose.pos)).with_rotation(pose.rot.as_quat());
    let spin = Quat::from_rotation_x(-(s / style.wheel_radius as f64) as f32);
    let axles = Axles::on(&style, s, &frame, 0.0, |s| track.track.eval(s));
    match visual.entity {
        Some(e) => {
            if let Ok(mut t) = bodies.get_mut(e) {
                *t = transform;
            }
            axles.place(&style, spin, wheels.iter_mut());
        }
        None => {
            let st = runaway_style(&style);
            let tub = meshes.add(build_tub(&st));
            let wheel_meshes = [
                meshes.add(build_wheel(&st, 1.0)),
                meshes.add(build_wheel(&st, -1.0)),
            ];
            let lantern = meshes.add(build_lantern());
            let tub_mat = materials.add(flat_material(0.1, 0.9));
            let wheel_mat = materials.add(flat_material(0.5, 0.6));
            let lantern_mat = materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.6, 0.4),
                emissive: LinearRgba::rgb(10.0, 3.5, 1.5),
                ..default()
            });
            let e = commands
                .spawn((
                    Name::new("Runaway cart"),
                    RunawayCart,
                    transform,
                    Visibility::default(),
                ))
                .with_children(|p| {
                    let mut tub = p.spawn((
                        Name::new("Runaway tub"),
                        Mesh3d(tub),
                        MeshMaterial3d(tub_mat),
                    ));
                    // The runaway wears the same string of lights in December.
                    if let Some(lights) = &lights {
                        tub.with_children(|t| lights.spawn_on(t, Vec3::ZERO));
                    }
                    for pos in st.wheel_offsets() {
                        p.spawn((
                            Name::new("Runaway wheel"),
                            RunawayWheel,
                            Wheel,
                            Mesh3d(wheel_meshes[(pos.x > 0.0) as usize].clone()),
                            MeshMaterial3d(wheel_mat.clone()),
                            axles.wheel(pos, spin),
                        ));
                    }
                    p.spawn((
                        Name::new("Runaway headlight lens"),
                        Mesh3d(lantern),
                        MeshMaterial3d(lantern_mat),
                        Transform::from_translation(st.headlight_pos()),
                    ));
                    // Its lamp throws the player's own shadow ahead: the tell from behind.
                    p.spawn((
                        Name::new("Runaway lamp"),
                        SpotLight {
                            color: Color::srgb(1.0, 0.7, 0.5),
                            intensity: 2_000_000.0,
                            range: 70.0,
                            radius: 0.05,
                            shadow_maps_enabled: false,
                            inner_angle: RUNAWAY_BEAM.inner,
                            outer_angle: RUNAWAY_BEAM.outer,
                            ..default()
                        },
                        Transform::from_translation(st.beam_pos())
                            .looking_to(RUNAWAY_BEAM.aim, Vec3::Y),
                    ));
                })
                .id();
            visual.entity = Some(e);
        }
    }
}

/// The sim's runaway events of this step: a hit or a release hands the runaway to Avian as a
/// second ragdoll at its position and speed (the player's crash, which is live by now, has
/// spawned the environment colliders).
fn runaway_events(
    mut sim: ResMut<CartSim>,
    track: Res<TrackState>,
    offset: Res<WorldOffset>,
    style: Res<CartStyle>,
    assets: Res<RagdollAssets>,
    mut visual: ResMut<RunawayVisual>,
    mut commands: Commands,
) {
    let events = std::mem::take(&mut sim.runaway_events);
    for ev in events {
        match ev {
            RunawayEvent::Spawned { s } => {
                info!(
                    "runaway cart spawned at s = {s:.1} m ({:.0} m behind), after a stall",
                    sim.cur.s - s
                );
            }
            RunawayEvent::Hit { s } | RunawayEvent::Released { s } => {
                let hit = matches!(ev, RunawayEvent::Hit { .. });
                info!(
                    "runaway cart {} at s = {s:.1} m, {:.0} m/s",
                    if hit {
                        "rammed the player"
                    } else {
                        "released into the crash"
                    },
                    sim.runaway_params.v_runaway
                );
                if let Some(frame) = track.track.eval(s) {
                    let pose =
                        BodyPose::on_rail(&frame, 0.0, 0.0, 0.0, sim.runaway_params.v_runaway);
                    let st = runaway_style(&style);
                    spawn_bodies(
                        &mut commands,
                        &pose,
                        &offset,
                        &st,
                        Some(&assets),
                        7_000,
                        false,
                    );
                }
                if let Some(e) = visual.entity.take() {
                    commands.entity(e).despawn();
                }
            }
            RunawayEvent::Gone { s } => {
                info!("runaway cart gone at s = {s:.1} m");
                if let Some(e) = visual.entity.take() {
                    commands.entity(e).despawn();
                }
            }
            RunawayEvent::None => {}
        }
    }
    debug_assert!(matches!(
        sim.runaway.phase,
        RunawayPhase::Idle | RunawayPhase::Chasing { .. }
    ));
}
