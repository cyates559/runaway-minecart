//! Live tuning panel (SPEC §14, R2): every physics constant that exists in the code, the
//! `RollMode` switch, gizmo toggle and a restart button. **F2** shows / hides it. Hand-written
//! egui rather than bevy-inspector-egui, because the tunables live in the Bevy-free sim crate.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};
use minecart_sim::RollMode;

use super::gizmos::DebugGizmos;
use super::run::RunReset;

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
    panel: Res<TuningPanel>,
    mut gizmos: ResMut<DebugGizmos>,
    mut reset: RunReset,
) -> Result {
    if !panel.open {
        return Ok(());
    }
    let ctx = contexts.ctx_mut()?;
    let mut restart = false;
    egui::Window::new("Tuning (F2)")
        .anchor(egui::Align2::RIGHT_TOP, [-12.0, 12.0])
        .default_width(330.0)
        .vscroll(true)
        .show(ctx, |ui| {
            let p = &mut reset.sim.params;
            ui.horizontal(|ui| {
                ui.label("Roll mode:");
                for mode in RollMode::ALL {
                    ui.radio_value(&mut p.roll_mode, mode, mode.name());
                }
            });
            ui.small("Tab cycles. Physical: raw balance. Assisted: + k_assist pull toward the balance angle. Kinematic: roll follows how far the effective gravity falls outside the rails.");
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
            ui.collapsing("Assisted mode", |ui| {
                slider(ui, "k_assist", &mut p.k_assist, 0.0..=20.0);
                ui.small("≈ 7 cancels the pendulum's instability at small angles; below that it only slows the fall.");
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
                    reset.sim.params = minecart_sim::SimParams::default();
                }
            });
        });
    if restart {
        reset.restart();
    }
    Ok(())
}
