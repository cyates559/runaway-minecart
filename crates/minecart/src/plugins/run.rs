//! Run lifecycle: everything a restart has to touch (sim, track, ragdoll, menus, clocks), the
//! "New seed" draw, and pausing through `Time<Virtual>`.

use bevy::prelude::*;

use super::camera::ChaseCamera;
use super::cart::{CartBody, CartSim};
use super::derail::{Crash, Ragdoll};
use super::input::InputTuning;
use super::terrain::TerrainState;
use super::track::{PlanSettings, SwitchFlash, TrackState};
use super::world::{Pace, Paused, WorldOffset};
use crate::RunSeed;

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
    pub pace: ResMut<'w, Pace>,
    pub ragdoll: Query<'w, 's, Entity, With<Ragdoll>>,
    pub cart: Single<'w, 's, Entity, With<CartBody>>,
    pub offset: ResMut<'w, WorldOffset>,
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

    /// Draw a fresh random seed for the next restart ("New seed" on the score card).
    pub fn new_seed(&mut self) {
        let seed = crate::random_seed();
        info!("new seed {seed}");
        self.seed.0 = seed;
    }

    /// How fast time runs from now on (the F2 panel). A crash has its own slow motion and comes back
    /// to this.
    pub fn set_pace(&mut self, pace: f32) {
        if self.pace.0 == pace {
            return;
        }
        info!("time runs at {:.0} %", pace * 100.0);
        self.pace.0 = pace;
        if !self.crash.active() {
            self.virt.set_relative_speed(pace);
        }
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
