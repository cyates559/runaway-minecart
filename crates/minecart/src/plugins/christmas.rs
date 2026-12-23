//! Christmas lights on the carts (contrib `christmas-lights`, notes/contrib/christmas-lights.md).
//! In December (the computer's local date, read once when the game starts) every cart's tub
//! wears a string of steady multicoloured bulbs round its top rim: the player's cart, the runaway
//! and both ragdoll tubs. No dev switch, by the contributor's choice: outside December this
//! plugin adds nothing. The geometry lives in `cart_model` (`light_layout`).

use bevy::prelude::*;
use chrono::Datelike;

use super::cart_model::{build_light_bulbs, build_light_wire, CartStyle, BULB_GLOW, LIGHT_COLOURS};
use super::meshes::flat_material;

/// The month rule: the lights are up in December (month 12) only.
pub fn christmas_lights_on(month: u32) -> bool {
    month == 12
}

pub struct ChristmasPlugin;

impl Plugin for ChristmasPlugin {
    fn build(&self, app: &mut App) {
        if christmas_lights_on(chrono::Local::now().month()) {
            // PreStartup, so the cart, the runaway and the ragdoll assets (Startup) find it.
            app.add_systems(PreStartup, setup_lights)
                .add_systems(Update, rebuild_lights);
        }
    }
}

/// The string's shared meshes and materials; present only in December.
#[derive(Resource, Clone)]
pub struct CartLights {
    wire: Handle<Mesh>,
    bulbs: [Handle<Mesh>; 5],
    wire_mat: Handle<StandardMaterial>,
    bulb_mats: [Handle<StandardMaterial>; 5],
}

impl CartLights {
    /// Spawn the string as children of a tub whose mesh sits at `offset` in the parent's frame.
    /// Six entities: the wire and one per bulb colour. They cast no shadows.
    pub fn spawn_on(&self, parent: &mut ChildSpawnerCommands, offset: Vec3) {
        let at = Transform::from_translation(offset);
        parent.spawn((
            Name::new("Christmas lights wire"),
            Mesh3d(self.wire.clone()),
            MeshMaterial3d(self.wire_mat.clone()),
            at,
            bevy::light::NotShadowCaster,
        ));
        for (mesh, mat) in self.bulbs.iter().zip(&self.bulb_mats) {
            parent.spawn((
                Name::new("Christmas lights bulbs"),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(mat.clone()),
                at,
                bevy::light::NotShadowCaster,
            ));
        }
    }

    /// Spawn a track chunk's set lights (`set_lights.rs`) as children, with the cart string's
    /// shared materials: the wire and one entity per bulb colour, casting no shadows.
    pub fn spawn_set_lights(
        &self,
        parent: &mut ChildSpawnerCommands,
        wire: Handle<Mesh>,
        bulbs: [Handle<Mesh>; 5],
    ) {
        parent.spawn((
            Name::new("Set lights wire"),
            Mesh3d(wire),
            MeshMaterial3d(self.wire_mat.clone()),
            bevy::light::NotShadowCaster,
        ));
        for (mesh, mat) in bulbs.into_iter().zip(&self.bulb_mats) {
            parent.spawn((
                Name::new("Set lights bulbs"),
                Mesh3d(mesh),
                MeshMaterial3d(mat.clone()),
                bevy::light::NotShadowCaster,
            ));
        }
    }
}

fn setup_lights(
    mut commands: Commands,
    style: Res<CartStyle>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let bulb_mat = |c: [f32; 3]| {
        let base = Color::srgb(c[0], c[1], c[2]);
        StandardMaterial {
            base_color: Color::WHITE,
            emissive: base.to_linear() * BULB_GLOW,
            perceptual_roughness: 0.4,
            ..default()
        }
    };
    commands.insert_resource(CartLights {
        wire: meshes.add(build_light_wire(&style)),
        bulbs: std::array::from_fn(|c| meshes.add(build_light_bulbs(&style, c))),
        wire_mat: materials.add(flat_material(0.0, 0.7)),
        bulb_mats: LIGHT_COLOURS.map(|c| materials.add(bulb_mat(c))),
    });
}

/// A style change (F4, the F2 sliders) rebuilds the meshes in place, so every cart on screen
/// that wears the string follows.
fn rebuild_lights(
    style: Res<CartStyle>,
    lights: Option<Res<CartLights>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(lights) = lights else {
        return;
    };
    if !style.is_changed() {
        return;
    }
    let _ = meshes.insert(&lights.wire, build_light_wire(&style));
    for (c, h) in lights.bulbs.iter().enumerate() {
        let _ = meshes.insert(h, build_light_bulbs(&style, c));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn on(y: i32, m: u32, d: u32) -> bool {
        christmas_lights_on(NaiveDate::from_ymd_opt(y, m, d).unwrap().month())
    }

    #[test]
    fn the_lights_are_up_in_december_only() {
        assert!(!on(2026, 11, 30));
        assert!(on(2026, 12, 1));
        assert!(on(2026, 12, 31));
        assert!(!on(2027, 1, 1));
        for m in 1..=11 {
            assert!(!christmas_lights_on(m), "month {m}");
        }
    }

    /// The December-only path (`setup_lights`, `spawn_on`) runs here in every month, so a change
    /// to the carts made in the other eleven cannot break the lights unseen (review of PR #1).
    #[test]
    fn the_string_spawns_as_six_children_of_a_tub() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<CartStyle>()
            .add_systems(PreStartup, setup_lights)
            .add_systems(Update, rebuild_lights);
        app.update();
        let lights = app.world().resource::<CartLights>().clone();
        let tub = app
            .world_mut()
            .commands()
            .spawn(Transform::default())
            .with_children(|t| lights.spawn_on(t, Vec3::ZERO))
            .id();
        app.world_mut().flush();
        app.update();
        let children = app.world().get::<Children>(tub).expect("the string");
        assert_eq!(children.len(), 1 + LIGHT_COLOURS.len());
        let meshes = app.world().resource::<Assets<Mesh>>();
        assert!(meshes.get(&lights.wire).is_some());
        assert!(lights.bulbs.iter().all(|h| meshes.get(h).is_some()));

        // The tunnel sets' string shares the materials (review of PR #2).
        let chunk = app
            .world_mut()
            .commands()
            .spawn(Transform::default())
            .with_children(|c| {
                lights.spawn_set_lights(c, lights.wire.clone(), lights.bulbs.clone())
            })
            .id();
        app.world_mut().flush();
        let children = app.world().get::<Children>(chunk).expect("the set lights");
        assert_eq!(children.len(), 1 + LIGHT_COLOURS.len());
        for c in children.iter() {
            assert!(app.world().get::<bevy::light::NotShadowCaster>(c).is_some());
        }
    }
}
