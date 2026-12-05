//! Live tuning panel (SPEC §14, R2): every physics constant that exists in the code, the
//! `RollMode` switch, gizmo toggle, a restart button and **Copy tuning**, which puts the current
//! values on the clipboard as TOML and writes them to `notes/tuning/latest.toml` so the user can
//! hand a feel they like straight to the next pane. **F2** shows / hides it. Hand-written egui
//! rather than bevy-inspector-egui, because the tunables live in the Bevy-free sim crate.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};
use minecart_sim::{RollMode, SimParams};

use super::gizmos::DebugGizmos;
use super::input::InputTuning;
use super::run::RunReset;
use crate::RunSeed;

/// Where "Copy tuning" writes, relative to the repo (dev builds run from the checkout).
pub const TUNING_FILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../notes/tuning/latest.toml"
);

pub struct TuningPlugin;

impl Plugin for TuningPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EguiPlugin::default())
            .init_resource::<TuningPanel>()
            .add_systems(Update, toggle_panel)
            .add_systems(EguiPrimaryContextPass, draw_panel);
    }
}

#[derive(Resource, Default)]
pub struct TuningPanel {
    pub open: bool,
    /// Status line under the buttons ("copied ..." or an error).
    pub status: String,
}

/// The current tuning as TOML. Hand-formatted on purpose: no serde in the sim crate, and the
/// file is for humans and the next pane, not for loading back (the defaults live in code).
pub fn tuning_toml(p: &SimParams, input: &InputTuning, seed: u64, run_time: f64) -> String {
    let d = |r: f64| r.to_degrees();
    format!(
        "# minecart tuning snapshot (Copy tuning on the F2 panel)\n\
         # seed {seed}, {run_time:.0} s into the run; angles in degrees\n\
         roll_mode = \"{mode}\"\n\
         \n\
         [roll_body]\n\
         b = {b}\nh = {h}\nr_g = {r_g}\nc_roll = {c_roll}\n\
         y_max = {y_max}\nk_w = {k_w}\nc_w = {c_w}\n\
         phi_fail_deg = {phi_fail:.1}\ne_land = {e_land}\nrail_catch = {rail_catch}\n\
         \n\
         [kinematic]\n\
         kin_phi_max_deg = {kin_phi_max:.1}\nkin_deadband = {kin_deadband}\nkin_rate = {kin_rate}\n\
         \n\
         [assisted]\n\
         k_assist = {k_assist}\n\
         \n\
         [along_track]\n\
         gravity = {gravity}\nc_rr = {c_rr}\nk_2w = {k_2w}\nc_scrub = {c_scrub}\n\
         c_drag = {c_drag}\nmu_brake = {mu_brake}\n\
         \n\
         [input]\n\
         lean_ramp_rate = {lean_ramp_rate}\n",
        mode = p.roll_mode.name(),
        b = p.b,
        h = p.h,
        r_g = p.r_g,
        c_roll = p.c_roll,
        y_max = p.y_max,
        k_w = p.k_w,
        c_w = p.c_w,
        phi_fail = d(p.phi_fail),
        e_land = p.e_land,
        rail_catch = p.rail_catch,
        kin_phi_max = d(p.kin_phi_max),
        kin_deadband = p.kin_deadband,
        kin_rate = p.kin_rate,
        k_assist = p.k_assist,
        gravity = p.gravity,
        c_rr = p.c_rr,
        k_2w = p.k_2w,
        c_scrub = p.c_scrub,
        c_drag = p.c_drag,
        mu_brake = p.mu_brake,
        lean_ramp_rate = input.lean_ramp_rate,
    )
}

fn save_tuning(toml: &str) -> std::io::Result<()> {
    let path = std::path::Path::new(TUNING_FILE);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, toml)
}

fn toggle_panel(keys: Res<ButtonInput<KeyCode>>, mut panel: ResMut<TuningPanel>) {
    if keys.just_pressed(KeyCode::F2) {
        panel.open = !panel.open;
    }
}

fn slider(ui: &mut egui::Ui, label: &str, v: &mut f64, range: std::ops::RangeInclusive<f64>) {
    ui.add(egui::Slider::new(v, range).text(label));
}

fn angle_slider(ui: &mut egui::Ui, label: &str, v: &mut f64, range: std::ops::RangeInclusive<f64>) {
    let mut deg = v.to_degrees();
    ui.add(egui::Slider::new(&mut deg, range).text(label).suffix("°"));
    *v = deg.to_radians();
}

fn draw_panel(
    mut contexts: EguiContexts,
    mut panel: ResMut<TuningPanel>,
    mut gizmos: ResMut<DebugGizmos>,
    seed: Res<RunSeed>,
    mut reset: RunReset,
) -> Result {
    if !panel.open {
        return Ok(());
    }
    let ctx = contexts.ctx_mut()?;
    let mut restart = false;
    let mut copy = false;
    egui::Window::new("Tuning (F2)")
        .anchor(egui::Align2::RIGHT_TOP, [-12.0, 12.0])
        .default_width(330.0)
        .vscroll(true)
        .show(ctx, |ui| {
            let p = &mut reset.sim.params;
            ui.horizontal(|ui| {
                ui.label("Roll mode:");
                for mode in RollMode::PLAYER {
                    ui.radio_value(&mut p.roll_mode, mode, mode.label());
                }
            });
            ui.small("Tab / Select toggles. Kinematic: roll follows how far the effective gravity falls outside the rails. Physical: raw balance. Numbers are provisional until R8.");
            ui.separator();

            ui.collapsing("Roll body (§4.3)", |ui| {
                slider(ui, "b  gauge half-width", &mut p.b, 0.3..=0.6);
                slider(ui, "h  centre-of-mass height", &mut p.h, 0.3..=0.9);
                slider(ui, "r_g  roll gyration radius", &mut p.r_g, 0.2..=1.5);
                slider(ui, "c_roll  roll damping", &mut p.c_roll, 0.0..=6.0);
                slider(ui, "y_max  max weight shift", &mut p.y_max, 0.4..=0.9);
                slider(ui, "k_w  weight spring", &mut p.k_w, 5.0..=120.0);
                slider(ui, "c_w  weight damping", &mut p.c_w, 0.0..=30.0);
                angle_slider(ui, "φ_fail  tip-over", &mut p.phi_fail, 20.0..=80.0);
                slider(ui, "e_land  landing restitution", &mut p.e_land, 0.0..=0.6);
                slider(ui, "rail_catch", &mut p.rail_catch, 0.0..=0.2);
            });
            ui.collapsing("Assisted mode (dev only)", |ui| {
                ui.radio_value(&mut p.roll_mode, RollMode::Assisted, "Try Assisted (not in the Tab cycle)");
                slider(ui, "k_assist", &mut p.k_assist, 0.0..=20.0);
                ui.small("Pendulum + k_assist pull toward the balance angle. ≈ 7 cancels the instability at small angles; below that it only slows the fall. The user found it too muted (2026-12-04).");
            });
            ui.collapsing("Kinematic mode", |ui| {
                angle_slider(ui, "kin_phi_max  roll at full lean", &mut p.kin_phi_max, 5.0..=60.0);
                slider(ui, "kin_deadband  x_eff with no roll", &mut p.kin_deadband, 0.0..=0.45);
                slider(ui, "kin_rate  smoothing /s", &mut p.kin_rate, 1.0..=30.0);
            });
            ui.collapsing("Along-track (§4.4)", |ui| {
                slider(ui, "c_rr  rolling resistance", &mut p.c_rr, 0.0..=0.05);
                slider(ui, "k_2w  two-wheel multiplier", &mut p.k_2w, 0.3..=1.0);
                slider(ui, "c_scrub", &mut p.c_scrub, 0.0..=0.3);
                slider(ui, "c_drag", &mut p.c_drag, 0.0..=0.01);
                slider(ui, "μ_brake", &mut p.mu_brake, 0.1..=1.0);
                slider(ui, "g", &mut p.gravity, 1.0..=20.0);
            });
            ui.collapsing("Input", |ui| {
                slider(
                    ui,
                    "lean_ramp_rate  keys /s",
                    &mut reset.input_tuning.lean_ramp_rate,
                    0.5..=10.0,
                );
            });
            ui.separator();
            ui.checkbox(&mut gizmos.0, "Debug gizmos (F3)");
            ui.horizontal(|ui| {
                if ui.button("Restart run").clicked() {
                    restart = true;
                }
                if ui.button("Reset tuning to defaults").clicked() {
                    reset.sim.params = SimParams::default();
                    *reset.input_tuning = InputTuning::default();
                }
                if ui
                    .button("Copy tuning")
                    .on_hover_text("Clipboard + notes/tuning/latest.toml")
                    .clicked()
                {
                    copy = true;
                }
            });
            if !panel.status.is_empty() {
                ui.small(panel.status.as_str());
            }
        });
    if copy {
        let toml = tuning_toml(
            &reset.sim.params,
            &reset.input_tuning,
            seed.0,
            reset.sim.run_time,
        );
        ctx.copy_text(toml.clone());
        panel.status = match save_tuning(&toml) {
            Ok(()) => format!("copied to clipboard and {TUNING_FILE}"),
            Err(e) => format!("copied to clipboard; file write failed: {e}"),
        };
        info!("{}", panel.status);
    }
    if restart {
        reset.restart();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tuning_snapshot_lists_every_section() {
        let s = tuning_toml(&SimParams::default(), &InputTuning::default(), 7, 12.0);
        for key in [
            "roll_mode = \"Physical\"",
            "[roll_body]",
            "h = 0.55",
            "phi_fail_deg = 45.0",
            "[kinematic]",
            "kin_phi_max_deg = 30.0",
            "[along_track]",
            "mu_brake = 0.45",
            "[input]",
            "lean_ramp_rate = 3",
        ] {
            assert!(s.contains(key), "missing {key} in\n{s}");
        }
    }
}
