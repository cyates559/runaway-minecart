//! Dev conveniences: F12 saves a screenshot, and the `--shot-at`, `--exit-at` and `--autobrake`
//! flags let a pane smoke-test the build without a human at the keyboard.

use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

use super::input::PlayerInput;
use crate::CliOptions;

pub struct DevToolsPlugin;

impl Plugin for DevToolsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShotState>()
            .add_systems(Update, (hotkey_screenshot, scripted_run, log_hitches))
            .add_systems(
                FixedUpdate,
                autobrake
                    .after(super::input::InputSet)
                    .before(super::track::TrackSet),
            );
    }
}

#[derive(Resource, Default)]
struct ShotState {
    next_scripted: usize,
    counter: u32,
}

fn shot_path(dir: &str, counter: u32) -> String {
    std::fs::create_dir_all(dir).ok();
    format!("{dir}/shot-{counter:03}.png")
}

fn hotkey_screenshot(
    keys: Res<ButtonInput<KeyCode>>,
    cli: Res<CliOptions>,
    mut state: ResMut<ShotState>,
    mut commands: Commands,
) {
    if keys.just_pressed(KeyCode::F12) {
        state.counter += 1;
        let path = shot_path(&cli.shot_dir, state.counter);
        info!("screenshot → {path}");
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
}

fn scripted_run(
    time: Res<Time>,
    cli: Res<CliOptions>,
    mut state: ResMut<ShotState>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    let t = time.elapsed_secs_f64();
    if let Some(&at) = cli.shot_at.get(state.next_scripted) {
        if t >= at {
            state.next_scripted += 1;
            state.counter += 1;
            let path = shot_path(&cli.shot_dir, state.counter);
            info!("scripted screenshot at {t:.1}s → {path}");
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path));
        }
    }
    if let Some(exit_at) = cli.exit_at {
        // Leave a little time for the last screenshot to be written.
        if t >= exit_at && state.next_scripted >= cli.shot_at.len() {
            exit.write(AppExit::Success);
        }
    }
}

/// Logs any frame longer than 100 ms of real time, so hitches show up in the terminal with the
/// run time and cart position (SPEC R1: "runs for 5 minutes with no hitch").
fn log_hitches(real: Res<Time<Real>>, virt: Res<Time>, sim: Res<super::cart::CartSim>) {
    let dt = real.delta_secs_f64();
    if dt > 0.1 && virt.elapsed_secs_f64() > 1.0 {
        warn!(
            "frame hitch: {:.0} ms at t = {:.1} s, s = {:.0} m",
            dt * 1000.0,
            virt.elapsed_secs_f64(),
            sim.cur.s
        );
    }
}

/// `--autobrake a-b`: hold the brake fully between `a` and `b` seconds of run time.
fn autobrake(time: Res<Time>, cli: Res<CliOptions>, mut input: ResMut<PlayerInput>) {
    if let Some((a, b)) = cli.autobrake {
        let t = time.elapsed_secs_f64();
        if t >= a && t < b {
            input.cart.brake = 1.0;
        }
    }
}
