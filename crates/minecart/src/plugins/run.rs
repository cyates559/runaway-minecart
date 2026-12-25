//! Run lifecycle: everything a restart has to touch (sim, track, ragdoll, menus, clocks), the
//! "New seed" draw, pausing through `Time<Virtual>`, and the `RollMode` hotkey.

use bevy::prelude::*;
use leafwing_input_manager::prelude::*;

use super::camera::ChaseCamera;
use super::cart::{CartBody, CartSim};
use super::derail::{Crash, Ragdoll};
use super::input::{Action, InputTuning};
use super::terrain::TerrainState;
use super::track::{PlanSettings, SwitchFlash, TrackState};
use super::world::{Pace, Paused, RebaseSettings, WorldOffset};
use crate::RunSeed;

pub struct RunPlugin;

impl Plugin for RunPlugin {
    fn build(&self, app: &mut App) {
        // Tab cycles the note box's tag while it is up, not the roll mode (R10 fix: no key
        // reaches the game under the box).
        app.add_systems(
            Update,
            cycle_roll_mode.run_if(super::tester_notes::note_box_closed),
        );
    }
}

/// Everything a restart has to touch. Also used by the tuning panel's "Restart" button, the
/// menus and the `--restart-after` smoke test.
#[derive(bevy::ecs::system::SystemParam)]
pub struct RunReset<'w, 's> {
    pub sim: ResMut<'w, CartSim>,
    pub track: ResMut<'w, TrackState>,
    pub paused: ResMut<'w, Paused>,
    pub camera: Single<'w, 's, &'static mut ChaseCamera>,
    pub input_tuning: ResMut<'w, InputTuning>,
    pub plan_settings: ResMut<'w, PlanSettings>,
    pub flash: ResMut<'w, SwitchFlash>,
    pub terrain: ResMut<'w, TerrainState>,
    pub seed: ResMut<'w, RunSeed>,
    pub crash: ResMut<'w, Crash>,
    pub virt: ResMut<'w, Time<Virtual>>,
    pub pace: Res<'w, Pace>,
    pub ragdoll: Query<'w, 's, Entity, With<Ragdoll>>,
    pub cart: Single<'w, 's, Entity, With<CartBody>>,
    pub offset: ResMut<'w, WorldOffset>,
    pub rebase: ResMut<'w, RebaseSettings>,
    pub commands: Commands<'w, 's>,
}

impl RunReset<'_, '_> {
    /// Start the current seed over: clears the ragdoll and the crash, shows the cart again, puts
    /// the clock back to its pace and unpauses. Planner settings from the panel apply here.
    pub fn restart(&mut self) {
        info!(
            "restart: run time {:.1} s, s = {:.0} m, seed {}",
            self.sim.run_time, self.sim.cur.s, self.seed.0
        );
        for e in self.ragdoll.iter() {
            self.commands.entity(e).despawn();
        }
        self.commands
            .entity(*self.cart)
            .insert(Visibility::Inherited);
        *self.crash = Crash::default();
        self.virt.set_relative_speed(self.pace.0);
        let seed = self.seed.0;
        let params = self.plan_settings.0;
        // A lap of things to ride begins again with the one the cart had come to.
        if params.yard {
            if let Some(no) = minecart_gen::yard::restart_at(self.sim.cur.s) {
                info!(
                    "the lap begins again at {} {no}",
                    minecart_gen::yard::lap().noun
                );
            }
        }
        self.sim.reset(params.v_start);
        self.track.reset(&mut self.commands, seed, params);
        // The run starts at the generation origin again; every rebased entity is gone with
        // the track and the terrain, the camera re-initialises.
        self.offset.0 = glam::DVec3::ZERO;
        self.terrain.on_restart();
        *self.flash = SwitchFlash::default();
        self.set_paused(false);
        self.camera.initialised = false;
    }

    /// The render origin and how often it has moved (the F2 panel).
    pub fn offset_origin(&self) -> Option<(glam::DVec3, u64)> {
        (self.rebase.count > 0 || self.offset.0 != glam::DVec3::ZERO)
            .then_some((self.offset.0, self.rebase.count))
    }

    /// Draw a fresh random seed for the next restart ("New seed" on the score card).
    pub fn new_seed(&mut self) {
        let seed = crate::random_seed();
        info!("new seed {seed}");
        self.seed.0 = seed;
    }

    /// Pause freezes `Time<Virtual>`, so the fixed loop (sim and Avian) stops while the menu draws.
    pub fn set_paused(&mut self, on: bool) {
        self.paused.0 = on;
        if on {
            self.virt.pause();
        } else {
            self.virt.unpause();
        }
    }
}

fn cycle_roll_mode(actions: Single<&ActionState<Action>>, mut sim: ResMut<CartSim>) {
    if actions.just_pressed(&Action::CycleRollMode) {
        let next = sim.params.roll_mode.next();
        sim.params.roll_mode = next;
        info!("roll mode → {}", next.label());
    }
}
