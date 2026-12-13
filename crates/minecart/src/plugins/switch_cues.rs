//! Switch feedback (user, R5 play-test: "I don't have enough feedback to know which way I'm
//! going and when it's too late"): at every switch ahead a pair of **point blades** between the
//! stock rails whose tips slide toward the side the current lean selects (centred while the lean
//! is inside the deadzone, i.e. a coin flip), and a **lamp** on each side of the frog of which
//! the selected side's is lit. When the cart passes the frog the choice is made and the cues
//! lock on the side taken. Diegetic first (the track itself says where you go), the HUD line is
//! the dev truth.

use bevy::prelude::*;
use minecart_gen::track::{NodeId, Side};
use std::collections::HashMap;

use super::cart::CartSim;
use super::meshes::{flat_material, FlatMesh};
use super::track::{SwitchFlash, TrackState, GAUGE_HALF, KEEP_BEHIND, TUBE_AXIS_HEIGHT, TUBE_RADIUS};
use super::world::WorldOffset;

pub struct SwitchCuesPlugin;

impl Plugin for SwitchCuesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SwitchCues>()
            .add_systems(Startup, setup_cue_assets)
            .add_systems(Update, update_switch_cues);
    }
}

/// Blade length (heel to tip) and how far the tips travel; a real point blade moves about
/// 10 cm. Lamps sit on the tube wall at the frog.
const BLADE_LEN: f32 = 7.0;
const BLADE_TRAVEL: f32 = 0.14;
const BLADE_INSET: f32 = 0.11;
const BLADE_RATE: f32 = 8.0;
/// Signal lamps: lower than the wall lamps (2.1 m) so they read as something else.
const LAMP_HEIGHT: f64 = 1.5;
const LAMP_SIZE: f32 = 0.34;
/// Cues exist for switches this far ahead.
const CUE_RANGE: f64 = 400.0;

#[derive(Resource)]
struct CueAssets {
    blade: Handle<Mesh>,
    lamp: Handle<Mesh>,
    steel: Handle<StandardMaterial>,
    /// Signal colours: green = the open route, red = the closed one, amber = undecided (a
    /// coin flip at the frog).
    green: Handle<StandardMaterial>,
    red: Handle<StandardMaterial>,
    amber: Handle<StandardMaterial>,
}

struct Cue {
    root: Entity,
    blades: [Entity; 2],
    lamps: [Entity; 2],
    /// Current tip offset (+ toward the cart's right), smoothed.
    tip: f32,
}

#[derive(Resource, Default)]
pub struct SwitchCues {
    cues: HashMap<NodeId, Cue>,
}

fn setup_cue_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // A blade: a tapered rail from the heel (z = 0) to the tip (z = +BLADE_LEN, toward the
    // frog, i.e. backward along the track), 0.1 m tall, 7 cm wide at the heel, a point at the tip.
    let mut m = FlatMesh::new();
    let (w, h) = (0.035, 0.1);
    let b = [
        Vec3::new(-w, 0.0, 0.0),
        Vec3::new(w, 0.0, 0.0),
        Vec3::new(0.008, 0.0, BLADE_LEN),
        Vec3::new(-0.008, 0.0, BLADE_LEN),
    ];
    let t = b.map(|p| p + Vec3::Y * h);
    m.hexahedron(b, t, Color::srgb(0.85, 0.86, 0.9), false, false);
    let blade = meshes.add(m.build());
    let mut l = FlatMesh::new();
    let s = LAMP_SIZE / 2.0;
    let lb = [
        Vec3::new(-s, -s, -s),
        Vec3::new(s, -s, -s),
        Vec3::new(s, -s, s),
        Vec3::new(-s, -s, s),
    ];
    let lt = lb.map(|p| p + Vec3::Y * LAMP_SIZE);
    l.hexahedron(lb, lt, Color::WHITE, false, false);
    commands.insert_resource(CueAssets {
        blade,
        lamp: meshes.add(l.build()),
        steel: materials.add(flat_material(0.8, 0.35)),
        green: materials.add(StandardMaterial {
            base_color: Color::srgb(0.3, 1.0, 0.4),
            emissive: LinearRgba::rgb(1.0, 9.0, 1.5),
            ..default()
        }),
        red: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.2, 0.15),
            emissive: LinearRgba::rgb(6.0, 0.4, 0.3),
            ..default()
        }),
        amber: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.7, 0.2),
            emissive: LinearRgba::rgb(6.0, 3.5, 0.5),
            ..default()
        }),
    });
}

/// The side the lean would pick right now (`None` inside the deadzone = coin flip).
fn selection(sim: &CartSim, deadzone: f64) -> Option<Side> {
    let lean = sim.cur.y / sim.params.y_max;
    if lean > deadzone {
        Some(Side::Right)
    } else if lean < -deadzone {
        Some(Side::Left)
    } else {
        None
    }
}

#[allow(clippy::too_many_arguments)]
fn update_switch_cues(
    mut cues: ResMut<SwitchCues>,
    assets: Option<Res<CueAssets>>,
    track: Res<TrackState>,
    flash: Res<SwitchFlash>,
    sim: Res<CartSim>,
    offset: Res<WorldOffset>,
    time: Res<Time>,
    mut commands: Commands,
    mut transforms: Query<&mut Transform>,
    mut mats: Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    let Some(assets) = assets else { return };
    let s_cart = sim.cur.s;
    let deadzone = track.planner.params.switch_deadzone;
    // Every switch that should have cues: unresolved ones ahead, resolved ones not yet behind.
    let mut wanted: Vec<(NodeId, f64, Option<Side>, bool)> = Vec::new();
    for sw in track.track.switches() {
        if sw.frog_s < s_cart + CUE_RANGE {
            wanted.push((sw.id, sw.frog_s, selection(&sim, deadzone), false));
        }
    }
    for (id, side, frog_s) in &flash.locked {
        if *frog_s > s_cart - KEEP_BEHIND {
            wanted.push((*id, *frog_s, Some(*side), true));
        }
    }
    // Despawn cues of switches that are gone.
    let keep: Vec<NodeId> = wanted.iter().map(|w| w.0).collect();
    let gone: Vec<NodeId> = cues.cues.keys().filter(|id| !keep.contains(id)).copied().collect();
    for id in gone {
        if let Some(cue) = cues.cues.remove(&id) {
            commands.entity(cue.root).despawn();
        }
    }
    let dt = time.delta_secs();
    for (id, frog_s, sel, _locked) in wanted {
        let Some(frame) = track.track.eval(frog_s - 0.01) else { continue };
        let rot = frame.rotation().as_quat();
        let frog = offset.render(frame.pos);
        let right = frame.right.as_vec3();
        let up = frame.up.as_vec3();
        let tangent = frame.tangent.as_vec3();
        let cue = cues.cues.entry(id).or_insert_with(|| {
            let root = commands
                .spawn((Name::new("Switch cues"), Transform::IDENTITY, Visibility::default()))
                .id();
            let mut blades = [Entity::PLACEHOLDER; 2];
            let mut lamps = [Entity::PLACEHOLDER; 2];
            commands.entity(root).with_children(|p| {
                for (k, x) in [-1.0f32, 1.0].into_iter().enumerate() {
                    blades[k] = p
                        .spawn((
                            Name::new("Point blade"),
                            Mesh3d(assets.blade.clone()),
                            MeshMaterial3d(assets.steel.clone()),
                            Transform::from_translation(frog + right * (x * (GAUGE_HALF as f32 - BLADE_INSET))),
                        ))
                        .id();
                    // Lamps on the tube wall, each side of the frog.
                    let dy = LAMP_HEIGHT - TUBE_AXIS_HEIGHT;
                    let wall_x = (TUBE_RADIUS * TUBE_RADIUS - dy * dy).sqrt() - 0.3;
                    lamps[k] = p
                        .spawn((
                            Name::new("Switch lamp"),
                            Mesh3d(assets.lamp.clone()),
                            MeshMaterial3d(assets.amber.clone()),
                            Transform::from_translation(
                                frog + right * (x * wall_x as f32) + up * LAMP_HEIGHT as f32,
                            )
                            .with_rotation(rot),
                        ))
                        .id();
                }
            });
            Cue {
                root,
                blades,
                lamps,
                tip: 0.0,
            }
        });
        // Blade tips slide toward the selected side (left = −right).
        let target = match sel {
            Some(Side::Left) => -BLADE_TRAVEL,
            Some(Side::Right) => BLADE_TRAVEL,
            None => 0.0,
        };
        let k = 1.0 - (-BLADE_RATE * dt).exp();
        cue.tip += (target - cue.tip) * k;
        for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
            if let Ok(mut t) = transforms.get_mut(cue.blades[i]) {
                // Heel BLADE_LEN past the frog; the mesh runs from the heel back to the tip at
                // the frog, so the local +Z axis points against the track direction.
                let heel = frog + tangent * BLADE_LEN + right * (x * (GAUGE_HALF as f32 - BLADE_INSET));
                let yaw = (cue.tip / BLADE_LEN).atan();
                t.translation = heel + up * 0.02;
                // Local +Z = −tangent: rotate the frame by 180° about up, then yaw the tip.
                t.rotation = rot * Quat::from_rotation_y(std::f32::consts::PI - yaw);
            }
        }
        for (i, side) in [Side::Left, Side::Right].into_iter().enumerate() {
            if let Ok(mut m) = mats.get_mut(cue.lamps[i]) {
                let want = match sel {
                    Some(s) if s == side => &assets.green,
                    Some(_) => &assets.red,
                    None => &assets.amber,
                };
                if m.0 != *want {
                    m.0 = want.clone();
                }
            }
        }
    }
}
