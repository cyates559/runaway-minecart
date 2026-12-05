//! Run lifecycle for the greybox rounds: the placeholder DERAILED overlay and restart (SPEC R2,
//! replaced by R4's ragdoll and score card), and the `RollMode` hotkey.

use bevy::prelude::*;
use leafwing_input_manager::prelude::*;

use super::camera::ChaseCamera;
use super::cart::CartSim;
use super::input::{Action, InputTuning};
use super::track::TrackState;
use super::world::Paused;

pub struct RunPlugin;

impl Plugin for RunPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (restart_after_derail, cycle_roll_mode));
    }
}

/// Everything a restart has to touch. Also used by the tuning panel's "Restart" button and the
/// `--bot` smoke test.
#[derive(bevy::ecs::system::SystemParam)]
pub struct RunReset<'w, 's> {
    pub sim: ResMut<'w, CartSim>,
    pub track: ResMut<'w, TrackState>,
    pub paused: ResMut<'w, Paused>,
    pub camera: Single<'w, 's, &'static mut ChaseCamera>,
    pub input_tuning: ResMut<'w, InputTuning>,
    pub commands: Commands<'w, 's>,
}

impl RunReset<'_, '_> {
    pub fn restart(&mut self) {
        info!(
            "restart: run time {:.1} s, s = {:.0} m",
            self.sim.run_time, self.sim.cur.s
        );
        self.sim.reset();
        self.track.reset(&mut self.commands);
        self.paused.0 = false;
        self.camera.initialised = false;
    }
}

fn restart_after_derail(
    actions: Single<&ActionState<Action>>,
    cli: Res<crate::CliOptions>,
    mut reset: RunReset,
) {
    let Some(derailed_at) = reset.sim.derailed_at else {
        return;
    };
    let scripted = cli
        .restart_after
        .is_some_and(|wait| reset.sim.run_time >= derailed_at + wait);
    if actions.just_pressed(&Action::Restart) || scripted {
        reset.restart();
    }
}

fn cycle_roll_mode(actions: Single<&ActionState<Action>>, mut sim: ResMut<CartSim>) {
    if actions.just_pressed(&Action::CycleRollMode) {
        let next = sim.params.roll_mode.next();
        sim.params.roll_mode = next;
        info!("roll mode → {}", next.label());
    }
}
