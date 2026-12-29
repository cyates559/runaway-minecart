//! Easy or hard balance, the player's choice (`RollMode::PLAYER`): made in the menus, remembered for
//! the next start (user, 2026-12-29: "Remember it"). What a ride's score says of it is
//! `CartSim::ridden_mode`.

use bevy::prelude::*;
use minecart_sim::RollMode;

use super::cart::CartSim;

const KEY: &str = "balance";

pub struct BalancePlugin;

impl Plugin for BalancePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, recall).add_systems(Update, save);
    }
}

/// Its name in the menus.
pub fn word(mode: RollMode) -> &'static str {
    match mode {
        RollMode::Kinematic => "Easy",
        RollMode::Physical => "Hard",
        RollMode::Assisted => "Assisted",
    }
}

fn saved_as(mode: RollMode) -> Option<&'static str> {
    match mode {
        RollMode::Kinematic => Some("easy"),
        RollMode::Physical => Some("hard"),
        // (The tuning panel's experiment is for the run it is tried in.)
        RollMode::Assisted => None,
    }
}

fn from_saved(text: &str) -> Option<RollMode> {
    RollMode::PLAYER
        .into_iter()
        .find(|m| saved_as(*m) == Some(text))
}

fn recall(cli: Res<crate::CliOptions>, mut sim: ResMut<CartSim>) {
    // `--roll-mode` is for one run.
    if cli.roll_mode.is_some() {
        return;
    }
    if let Some(mode) = crate::settings::get(KEY).and_then(|v| from_saved(&v)) {
        sim.params.roll_mode = mode;
    }
}

/// Whoever changes it (a menu, the tuning panel), it is written down; what the game started with is
/// not a change.
fn save(sim: Res<CartSim>, mut last: Local<Option<RollMode>>) {
    let mode = sim.params.roll_mode;
    if last.replace(mode).is_some_and(|before| before != mode) {
        info!("roll mode → {}", mode.label());
        if let Some(text) = saved_as(mode) {
            crate::settings::set(KEY, text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_player_can_pick_is_read_back_as_it_was_saved() {
        for mode in RollMode::PLAYER {
            assert_eq!(saved_as(mode).and_then(from_saved), Some(mode));
        }
        assert_eq!(from_saved("something else"), None);
    }

    /// User, 2026-12-29: "if you did most of the ride in hard mode but switched to easy mode for a
    /// few seconds and then back to hard mode, your final score should reflect easy mode".
    #[test]
    fn a_ride_counts_as_the_easiest_mode_ridden_in() {
        let mut sim = CartSim::default();
        let ride = |sim: &mut CartSim, mode| {
            sim.params.roll_mode = mode;
            sim.note_mode();
        };
        ride(&mut sim, RollMode::Physical);
        assert_eq!(sim.ridden_mode(), RollMode::Physical);
        ride(&mut sim, RollMode::Kinematic);
        ride(&mut sim, RollMode::Physical);
        assert_eq!(sim.ridden_mode(), RollMode::Kinematic);
        // On the score card it is changed for the next ride; the one that ended keeps its own.
        let mut hard = CartSim::default();
        ride(&mut hard, RollMode::Physical);
        hard.params.roll_mode = RollMode::Kinematic;
        assert_eq!(hard.ridden_mode(), RollMode::Physical);
        // The next ride begins anew, in the mode picked.
        sim.reset(5.0);
        assert_eq!(sim.params.roll_mode, RollMode::Physical);
        assert_eq!(sim.ridden_mode(), RollMode::Physical);
    }
}
