//! Live tuning panel (SPEC §14, R2): every physics constant that exists in the code, the
//! `RollMode` switch, gizmo toggle, a restart button and **Copy tuning**, which puts the current
//! values on the clipboard as TOML and writes them to `notes/tuning/latest.toml` so the user can
//! hand a feel they like straight to the next pane. **F2** shows / hides it. Hand-written egui
//! rather than bevy-inspector-egui, because the tunables live in the Bevy-free sim crate.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};
use minecart_gen::track::{PlanParams, Reject};
use minecart_sim::{RollMode, SimParams};

use super::cart_model::CartStyle;
use super::gizmos::DebugGizmos;
use super::input::InputTuning;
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
    /// Status line under the buttons ("copied ..." or an error).
    pub status: String,
}

/// The current tuning as TOML. Hand-formatted on purpose: no serde in the sim crate, and the
/// file is for humans and the next pane, not for loading back (the defaults live in code).
#[allow(clippy::too_many_arguments)]
pub fn tuning_toml(
    p: &SimParams,
    input: &InputTuning,
    plan: &PlanParams,
    runaway: &minecart_sim::RunawayParams,
    cart: &CartStyle,
    terrain: &super::terrain::TerrainSettings,
    seed: u64,
    run_time: f64,
) -> String {
    let d = |r: f64| r.to_degrees();
    let t = &terrain.density;
    let sp = &plan.space;
    let space_toml = format!(
        "\n[space]\nenabled = {}\nfirst_cavern_s = {}\ncavern_gap = [{}, {}]\ncavern_len = [{}, {}]\ncavern_half_width = [{}, {}]\ncavern_depth = [{}, {}]\ncavern_height = [{}, {}]\nfirst_sky_s = {}\nsky_gap = [{}, {}]\nsky_len = [{}, {}]\nsky_half_width = {}\nsky_flare = {}\nsky_wall_height = {}\nmouth = {}\ntimber_len = [{}, {}]\ntimber_fraction = {}\ntimber_radius = {}\ntimber_ramp = {}\nswitch_lead = {}\n",
        sp.enabled, sp.first_cavern_s, sp.cavern_gap.0, sp.cavern_gap.1, sp.cavern_len.0, sp.cavern_len.1, sp.cavern_half_width.0, sp.cavern_half_width.1, sp.cavern_depth.0, sp.cavern_depth.1, sp.cavern_height.0, sp.cavern_height.1, sp.first_sky_s, sp.sky_gap.0, sp.sky_gap.1, sp.sky_len.0, sp.sky_len.1, sp.sky_half_width, sp.sky_flare, sp.sky_wall_height, sp.mouth, sp.timber_len.0, sp.timber_len.1, sp.timber_fraction, sp.timber_radius, sp.timber_ramp, sp.switch_lead,
    );
    let terrain_toml = format!(
        "\n[terrain]\nenabled = {}\nplan_ahead = {}\nbranch_lead = {}\nfree_behind = {}\ncull_beyond = {}\nmesh_style = \"{:?}\"\ntunnel_radius = {}\naxis_height = {}\nfloor = {}\npit_half_width = {}\nwall_noise = {}\nnoise_scale = {}\nnoise_octaves = {}\nnoise_gain = {}\nfloor_noise = {}\nradius_wobble = {}\nradius_wobble_len = {}\nenvelope_margin = {}\ncell_size = {}\nao_strength = {}\nao_reach = {}\ncolor_jitter = {}\nstrata_height = {}\nstrata_contrast = {}\ngrid_yaw_deg = {}\ngrid_pitch_deg = {}\ngrid_yaw_seeded_deg = {}\ndither = {}\ncavern_noise = {}\ncavern_noise_scale = {}\ngravel_reach = {}\nrock = [{:.2}, {:.2}, {:.2}]\ndirt = [{:.2}, {:.2}, {:.2}]\ngravel = [{:.2}, {:.2}, {:.2}]\n\n[ballast]\nenabled = {}\ncolor = [{:.2}, {:.2}, {:.2}]\ntop_half_width = {}\ntop_below_rail = {}\nfoot_below_rail = {}\nfoot_half_width = {}\napron_width = {}\njitter = {}\nvertex_jitter = {}\nstones_per_m = {}\ntaper_drop = {}\n",
        terrain.enabled, terrain.plan_ahead, terrain.branch_lead, terrain.free_behind, terrain.cull_beyond, t.mesh_style, t.tunnel_radius, t.axis_height, t.floor, t.pit_half_width, t.wall_noise, t.noise_scale, t.noise_octaves, t.noise_gain, t.floor_noise,
        t.radius_wobble, t.radius_wobble_len, t.envelope_margin, t.cell_size, t.ao_strength, t.ao_reach, t.color_jitter, t.strata_height, t.strata_contrast, t.grid_yaw_deg, t.grid_pitch_deg, t.grid_yaw_seeded_deg, t.dither, t.cavern_noise, t.cavern_noise_scale, t.gravel_reach,
        t.rock[0], t.rock[1], t.rock[2], t.dirt[0], t.dirt[1], t.dirt[2], t.gravel[0], t.gravel[1], t.gravel[2],
        terrain.ballast.enabled, terrain.ballast.color[0], terrain.ballast.color[1], terrain.ballast.color[2], terrain.ballast.top_half_width, terrain.ballast.top_below_rail, terrain.ballast.foot_below_rail, terrain.ballast.foot_half_width, terrain.ballast.apron_width, terrain.ballast.jitter, terrain.ballast.vertex_jitter, terrain.ballast.stones_per_m, terrain.ballast.taper_drop,
    );
    let cart_toml = format!(
        "\n[cart]\npreset = \"{}\"\nwheel_radius = {}\nwheel_half_thickness = {}\nspokes = {}\nwheel_holes = {}\nhub_radius = {}\nrim_depth = {}\nflange_thickness = {}\nrecess = {}\naxle_half_spacing = {}\n\
         tub_bottom = {}\ntub_top = {}\nhalf_width_bottom = {}\nhalf_width_top = {}\nhalf_len_bottom = {}\nhalf_len_top = {}\n\
         planks = {}\nplank_gap = {}\nplank_thickness = {}\nplank_jitter = {}\n\
         strap_width = {}\nstrap_thickness = {}\nrim_height = {}\ncorner_len = {}\ncorner_height = {}\ncorner_thickness = {}\nbands = {}\nrivet_radius = {}\nrivet_spacing = {}\n\
         wood = [{:.2}, {:.2}, {:.2}]\nwood_jitter = {}\nwood_relief = {}\nsteel = [{:.2}, {:.2}, {:.2}]\nsteel_jitter = {}\nseed = {}\n",
        cart.preset_index().map_or("custom", |i| CartStyle::PRESETS[i].0),
        cart.wheel_radius, cart.wheel_half_thickness, cart.spokes, cart.wheel_holes, cart.hub_radius, cart.rim_depth, cart.flange_thickness, cart.recess, cart.axle_half_spacing,
        cart.tub_bottom, cart.tub_top, cart.half_width_bottom, cart.half_width_top, cart.half_len_bottom, cart.half_len_top,
        cart.planks, cart.plank_gap, cart.plank_thickness, cart.plank_jitter,
        cart.strap_width, cart.strap_thickness, cart.rim_height, cart.corner_len, cart.corner_height, cart.corner_thickness, cart.bands, cart.rivet_radius, cart.rivet_spacing,
        cart.wood[0], cart.wood[1], cart.wood[2], cart.wood_jitter, cart.wood_relief, cart.steel[0], cart.steel[1], cart.steel[2], cart.steel_jitter, cart.seed,
    );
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
         kin_phi_max_deg = {kin_phi_max:.1}\nkin_deadband = {kin_deadband}\nkin_rate = {kin_rate}\nkin_air_phi_max_deg = {kin_air_phi_max:.1}\n\
         \n\
         [assisted]\n\
         k_assist = {k_assist}\n\
         \n\
         [along_track]\n\
         gravity = {gravity}\nc_rr = {c_rr}\nk_2w = {k_2w}\nc_scrub = {c_scrub}\nc_tilt = {c_tilt}\n\
         c_drag = {c_drag}\nmu_brake = {mu_brake}\n\
         \n\
         [airborne]\n\
         phi_land_deg = {phi_land:.1}\nland_tol = {land_tol}\nk_air = {k_air}\n\
         \n\
         [input]\n\
         lean_ramp_rate = {lean_ramp_rate}\n\
         \n\
         [planner]\n\
         v_start = {v_start}\nfirst_straight = {first_straight}\nopening_drop_angle_deg = {opening_drop_angle:.1}\nopening_drop_hold = {opening_drop_hold}\nclearance = {clearance}\nhorizon_min = {horizon_min}\nv_min_plan = {v_min_plan}\nv_max_plan = {v_max_plan}\nv_climb_min = {v_climb_min}\n\
         theta_curve_max_deg = {theta_curve_max:.1}\nlift_margin = {lift_margin}\n\
         t_react_start = {t_react_start}\nt_react_end = {t_react_end}\n\
         difficulty_scale = {difficulty_scale}\nfriction_slope = {friction_slope}\n\
         pitch_base_start_deg = {pitch_base_start:.1}\npitch_base_gain_deg = {pitch_base_gain:.2}\npitch_base_dist = {pitch_base_dist}\nbank_max_deg = {bank_max:.1}\n\
         switch_chance = {switch_chance}\nfirst_switch_s = {first_switch_s}\nswitch_spacing_min = {switch_spacing_min}\nstub_len = {stub_len}\nfork_radius = {fork_radius}\nfork_len = {fork_len}\nswitch_sep_len = {switch_sep_len}\nswitch_deadzone = {switch_deadzone}\nbranch_len_min = {branch_len_min}\nbranch_len_max = {branch_len_max}\n\
         first_hazard_s = {first_hazard_s}\nhazard_spacing_start = {hazard_spacing_start}\nhazard_spacing_end = {hazard_spacing_end}\ngap_chance = {gap_chance}\ngap_len_min = {gap_len_min}\ngap_len_start = {gap_len_start}\ngap_len_end = {gap_len_end}\ngap_phi_deg = {gap_phi:.1}\njump_weight = {jump_weight}\njump_gap_max = {jump_gap_max}\ntrap_len_min = {trap_len_min}\ntrap_len_max = {trap_len_max}\n\
         obstacle_chance = {obstacle_chance}\nobstacle_len_min = {obstacle_len_min}\nobstacle_len_start = {obstacle_len_start}\nobstacle_len_end = {obstacle_len_end}\nphi_dodge_deg = {phi_dodge:.1}\nphi_dodge_min_deg = {phi_dodge_min:.1}\nobstacle_margin = {obstacle_margin}\nobstacle_min_depth = {obstacle_min_depth}\nobstacle_extra_react = {obstacle_extra_react}\n\
         chain_d_start = {chain_d_start}\nchain_chance_max = {chain_chance_max}\nchain_flip_start = {chain_flip_start}\nchain_flip_end = {chain_flip_end}\nending_weights = [{ew0}, {ew1}, {ew2}]\n\
         \n[runaway]\nv_stall = {v_stall}\nt_back = {t_back}\nspawn_behind = {spawn_behind}\nv_runaway = {v_runaway}\ngive_up_behind = {give_up_behind}\n{space_toml}{cart_toml}{terrain_toml}",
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
        kin_air_phi_max = d(p.kin_air_phi_max),
        k_assist = p.k_assist,
        gravity = p.gravity,
        c_rr = p.c_rr,
        k_2w = p.k_2w,
        c_scrub = p.c_scrub,
        c_tilt = p.c_tilt,
        c_drag = p.c_drag,
        mu_brake = p.mu_brake,
        phi_land = d(p.phi_land),
        land_tol = p.land_tol,
        k_air = p.k_air,
        lean_ramp_rate = input.lean_ramp_rate,
        v_start = plan.v_start,
        first_straight = plan.first_straight,
        opening_drop_angle = d(plan.opening_drop_angle),
        opening_drop_hold = plan.opening_drop_hold,
        clearance = plan.clearance,
        horizon_min = plan.horizon_min,
        v_min_plan = plan.v_min_plan,
        v_max_plan = plan.v_max_plan,
        v_climb_min = plan.v_climb_min,
        theta_curve_max = d(plan.theta_curve_max),
        lift_margin = plan.lift_margin,
        t_react_start = plan.t_react_start,
        t_react_end = plan.t_react_end,
        difficulty_scale = plan.difficulty_scale,
        friction_slope = plan.friction_slope,
        pitch_base_start = d(plan.pitch_base_start),
        pitch_base_gain = d(plan.pitch_base_gain),
        pitch_base_dist = plan.pitch_base_dist,
        bank_max = d(plan.bank_max),
        switch_chance = plan.switch_chance,
        first_switch_s = plan.first_switch_s,
        switch_spacing_min = plan.switch_spacing_min,
        stub_len = plan.stub_len,
        fork_radius = plan.fork_radius,
        fork_len = plan.fork_len,
        switch_sep_len = plan.switch_sep_len,
        switch_deadzone = plan.switch_deadzone,
        branch_len_min = plan.branch_len_min,
        branch_len_max = plan.branch_len_max,
        first_hazard_s = plan.first_hazard_s,
        hazard_spacing_start = plan.hazard_spacing_start,
        hazard_spacing_end = plan.hazard_spacing_end,
        gap_chance = plan.gap_chance,
        gap_len_min = plan.gap_len_min,
        gap_len_start = plan.gap_len_start,
        gap_len_end = plan.gap_len_end,
        gap_phi = d(plan.gap_phi),
        jump_weight = plan.jump_weight,
        jump_gap_max = plan.jump_gap_max,
        trap_len_min = plan.trap_len_min,
        trap_len_max = plan.trap_len_max,
        obstacle_chance = plan.obstacle_chance,
        obstacle_len_min = plan.obstacle_len_min,
        obstacle_len_start = plan.obstacle_len_start,
        obstacle_len_end = plan.obstacle_len_end,
        phi_dodge = d(plan.phi_dodge),
        phi_dodge_min = d(plan.phi_dodge_min),
        obstacle_margin = plan.obstacle_margin,
        obstacle_min_depth = plan.obstacle_min_depth,
        obstacle_extra_react = plan.obstacle_extra_react,
        chain_d_start = plan.chain_d_start,
        chain_chance_max = plan.chain_chance_max,
        chain_flip_start = plan.chain_flip_start,
        chain_flip_end = plan.chain_flip_end,
        ew0 = plan.ending_weights[0],
        ew1 = plan.ending_weights[1],
        ew2 = plan.ending_weights[2],
        v_stall = runaway.v_stall,
        t_back = runaway.t_back,
        spawn_behind = runaway.spawn_behind,
        v_runaway = runaway.v_runaway,
        give_up_behind = runaway.give_up_behind,
    )
}

fn save_tuning(toml: &str) -> std::io::Result<()> {
    let path = crate::paths::tuning_file();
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

#[allow(clippy::too_many_arguments)]
fn draw_panel(
    mut contexts: EguiContexts,
    mut panel: ResMut<TuningPanel>,
    mut gizmos: ResMut<DebugGizmos>,
    mut cart: ResMut<CartStyle>,
    mut camera_tuning: ResMut<super::camera::CameraTuning>,
    mut graphics: ResMut<super::lighting::GraphicsSettings>,
    mut terrain_settings: ResMut<super::terrain::TerrainSettings>,
    mut reset: RunReset,
    mut measured: Local<Option<(CartStyle, f32)>>,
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
            ui.small("The pause screen's Balance row, too. Kinematic: roll follows how far the effective gravity falls outside the rails. Physical: raw balance. Numbers are provisional until R8.");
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
                ui.radio_value(&mut p.roll_mode, RollMode::Assisted, "Try Assisted (not on the pause screen)");
                slider(ui, "k_assist", &mut p.k_assist, 0.0..=20.0);
                ui.small("Pendulum + k_assist pull toward the balance angle. ≈ 7 cancels the instability at small angles; below that it only slows the fall. The user found it too muted (2026-12-04).");
            });
            ui.collapsing("Kinematic mode", |ui| {
                angle_slider(ui, "kin_phi_max  roll at full lean", &mut p.kin_phi_max, 5.0..=60.0);
                slider(ui, "kin_deadband  x_eff with no roll", &mut p.kin_deadband, 0.0..=0.45);
                slider(ui, "kin_rate  smoothing /s", &mut p.kin_rate, 1.0..=30.0);
                angle_slider(ui, "kin_air_phi_max  roll cap in the air", &mut p.kin_air_phi_max, 0.0..=60.0);
                ui.small("Easy mode's in-air roll is capped under φ_land (user, R4), so a held lean lands on one rail instead of crashing.");
            });
            ui.collapsing("Along-track (§4.4)", |ui| {
                slider(ui, "c_rr  rolling resistance", &mut p.c_rr, 0.0..=0.05);
                slider(ui, "k_2w  two-wheel multiplier", &mut p.k_2w, 0.3..=1.0);
                slider(ui, "c_scrub", &mut p.c_scrub, 0.0..=0.3);
                slider(ui, "c_tilt  two-wheel flange scrub", &mut p.c_tilt, 0.0..=0.02);
                slider(ui, "c_drag", &mut p.c_drag, 0.0..=0.01);
                slider(ui, "μ_brake", &mut p.mu_brake, 0.1..=1.0);
                slider(ui, "g", &mut p.gravity, 1.0..=20.0);
                ui.small(format!(
                    "friction_scale from the planner: x{:.2} (set per segment, not editable)",
                    p.friction_scale
                ));
            });
            ui.collapsing("Airborne (§4.5)", |ui| {
                angle_slider(ui, "φ_land  max roll to land", &mut p.phi_land, 5.0..=60.0);
                slider(ui, "land_tol  landing tolerance", &mut p.land_tol, 0.05..=1.0);
                slider(ui, "k_air  roll authority in the air", &mut p.k_air, 0.0..=5.0);
            });
            ui.collapsing("Input", |ui| {
                slider(
                    ui,
                    "lean_ramp_rate  keys /s",
                    &mut reset.input_tuning.lean_ramp_rate,
                    0.5..=10.0,
                );
            });
            ui.collapsing("Runaway cart (§7.6, R7, live)", |ui| {
                let r = &mut reset.sim.runaway_params;
                slider(ui, "v_stall  m/s below which the cart counts as stalled", &mut r.v_stall, 0.0..=3.0);
                slider(ui, "T_back  s of stall before it appears (0: the moment you stop)", &mut r.t_back, 0.0..=10.0);
                slider(ui, "spawn_behind  m", &mut r.spawn_behind, 10.0..=100.0);
                slider(ui, "v_runaway  m/s", &mut r.v_runaway, 3.0..=30.0);
                slider(ui, "give_up_behind  m", &mut r.give_up_behind, 50.0..=400.0);
                let rw = &reset.sim.runaway;
                ui.small(format!(
                    "now: {}{}",
                    match rw.s() {
                        Some(s) => format!("chasing, {:.0} m behind", reset.sim.cur.s - s),
                        None => "none".to_string(),
                    },
                    if rw.stalled_for > 0.0 { format!(", stalled {:.1} s", rw.stalled_for) } else { String::new() }
                ));
            });
            ui.collapsing("Planner (§5.3, applies on restart)", |ui| {
                let q = &mut reset.plan_settings.0;
                slider(ui, "v_start  push-off speed m/s", &mut q.v_start, 0.0..=15.0);
                angle_slider(ui, "opening drop angle (0 = none)", &mut q.opening_drop_angle, 0.0..=35.0);
                slider(ui, "opening drop hold  m", &mut q.opening_drop_hold, 5.0..=80.0);
                slider(ui, "first straight  m", &mut q.first_straight, 25.0..=150.0);
                slider(ui, "clearance  m", &mut q.clearance, 4.0..=12.0);
                slider(ui, "horizon_min  m", &mut q.horizon_min, 150.0..=600.0);
                slider(ui, "v_min_plan  m/s", &mut q.v_min_plan, 1.0..=8.0);
                slider(ui, "v_max_plan  m/s", &mut q.v_max_plan, 15.0..=45.0);
                slider(ui, "v_climb_min  no climbs below  m/s", &mut q.v_climb_min, 4.0..=25.0);
                angle_slider(ui, "θ_curve_max", &mut q.theta_curve_max, 20.0..=62.0);
                slider(ui, "lift_margin  g", &mut q.lift_margin, 0.0..=0.6);
                slider(ui, "T_react start  s", &mut q.t_react_start, 1.0..=5.0);
                slider(ui, "T_react end  s", &mut q.t_react_end, 0.5..=3.0);
                slider(ui, "D  difficulty scale  m", &mut q.difficulty_scale, 500.0..=10000.0);
                slider(ui, "friction_scale slope", &mut q.friction_slope, 0.0..=0.6);
                angle_slider(ui, "pitch_base at the start", &mut q.pitch_base_start, -10.0..=0.0);
                angle_slider(ui, "pitch_base gain  (× ln(1 + dist / pitch_base_dist))", &mut q.pitch_base_gain, 0.0..=3.0);
                slider(ui, "pitch_base_dist  m", &mut q.pitch_base_dist, 50.0..=5000.0);
                angle_slider(ui, "bank_max", &mut q.bank_max, 10.0..=60.0);
                ui.separator();
                ui.small("Switches (§5.4, R5)");
                slider(ui, "switch_chance  per piece once allowed", &mut q.switch_chance, 0.0..=1.0);
                slider(ui, "first_switch_s  m", &mut q.first_switch_s, 50.0..=800.0);
                slider(ui, "switch_spacing_min  m", &mut q.switch_spacing_min, 50.0..=400.0);
                slider(ui, "stub_len  m", &mut q.stub_len, 20.0..=150.0);
                slider(ui, "fork_radius  m", &mut q.fork_radius, 60.0..=250.0);
                slider(ui, "fork_len  m", &mut q.fork_len, 30.0..=80.0);
                slider(ui, "switch_deadzone  lean past balance below = default route", &mut q.switch_deadzone, 0.0..=0.8);
                slider(ui, "branch_len_min  m", &mut q.branch_len_min, 50.0..=600.0);
                slider(ui, "branch_len_max  m", &mut q.branch_len_max, 50.0..=800.0);
                ui.separator();
                ui.small("Hazards (§7, R6)");
                slider(ui, "first_hazard_s  m", &mut q.first_hazard_s, 50.0..=1000.0);
                slider(ui, "hazard_spacing at d=0  m", &mut q.hazard_spacing_start, 40.0..=600.0);
                slider(ui, "hazard_spacing at d=1  m", &mut q.hazard_spacing_end, 30.0..=400.0);
                slider(ui, "gap_chance  per eligible piece (x 0.5+rho)", &mut q.gap_chance, 0.0..=1.0);
                slider(ui, "gap_len_min  m", &mut q.gap_len_min, 3.0..=15.0);
                slider(ui, "gap_len max at d=0  m", &mut q.gap_len_start, 4.0..=25.0);
                slider(ui, "gap_len max at d=1  m", &mut q.gap_len_end, 4.0..=30.0);
                angle_slider(ui, "gap_phi  two-wheel pose demanded", &mut q.gap_phi, 5.0..=30.0);
                slider(ui, "jump_weight  candidate weight at d=0", &mut q.jump_weight, 0.0..=0.4);
                slider(ui, "jump_gap_max  m", &mut q.jump_gap_max, 4.0..=25.0);
                slider(ui, "jump_margin  v_lo landing / gap length", &mut q.jump_margin, 1.0..=2.5);
                slider(ui, "trap_len_min  m past the frog", &mut q.trap_len_min, 50.0..=200.0);
                slider(ui, "trap_len_max  m past the frog", &mut q.trap_len_max, 50.0..=250.0);
                ui.checkbox(&mut q.frog_visible, "Traps only where the frog is in sight T_react ahead");
                ui.separator();
                ui.small("Side obstacles, blocks, chaining (§7.2-7.3, R7)");
                slider(ui, "obstacle_chance  per eligible piece without a gap (x 0.5+rho)", &mut q.obstacle_chance, 0.0..=1.0);
                slider(ui, "obstacle_len_min  m", &mut q.obstacle_len_min, 1.0..=10.0);
                slider(ui, "obstacle_len max at d=0  m", &mut q.obstacle_len_start, 2.0..=20.0);
                slider(ui, "obstacle_len max at d=1  m", &mut q.obstacle_len_end, 2.0..=25.0);
                angle_slider(ui, "phi_dodge  roll the dodge demands (keep < kin_phi_max 30)", &mut q.phi_dodge, 10.0..=35.0);
                angle_slider(ui, "phi_dodge_min  lowered to this where not holdable", &mut q.phi_dodge_min, 5.0..=30.0);
                slider(ui, "obstacle_margin  m the dodge clears by", &mut q.obstacle_margin, 0.0..=0.3);
                slider(ui, "obstacle_min_depth  m into the resting cart", &mut q.obstacle_min_depth, 0.05..=0.4);
                slider(ui, "obstacle_extra_react  s on top of T_react", &mut q.obstacle_extra_react, 0.0..=2.0);
                slider(ui, "chain_d_start  difficulty where chains begin", &mut q.chain_d_start, 0.0..=1.0);
                slider(ui, "chain_chance_max  at d=1", &mut q.chain_chance_max, 0.0..=1.0);
                slider(ui, "chain_flip at d=0  s between a chained pair", &mut q.chain_flip_start, 0.5..=4.0);
                slider(ui, "chain_flip at d=1  s", &mut q.chain_flip_end, 0.5..=4.0);
                slider(ui, "ending weight: collapse", &mut q.ending_weights[0], 0.0..=1.0);
                slider(ui, "ending weight: buffer stop", &mut q.ending_weights[1], 0.0..=1.0);
                slider(ui, "ending weight: rockfall", &mut q.ending_weights[2], 0.0..=1.0);
                let st = &reset.track.planner.stats;
                ui.small(format!(
                    "this run: {} one-sided gaps ({} draws unplaceable), {} side obstacles ({} unplaceable), {} full gaps, {} dead ends ({} buffer stops, {} rockfalls), {} chained pairs ({} without room); {} switches without a Trap (frog hidden)",
                    st.gaps, st.gap_rejects, st.obstacles, st.obstacle_rejects, st.jumps, st.dead_ends, st.buffer_stops, st.rockfalls, st.chains, st.chain_misses, st.frog_hidden
                ));
                let st = &reset.track.planner.stats;
                let rejected: Vec<String> = Reject::ALL
                    .iter()
                    .zip(st.rejections)
                    .filter(|(_, n)| *n > 0)
                    .map(|(r, n)| format!("{} {n}", r.name()))
                    .collect();
                ui.small(format!(
                    "this run: {} segments from {} candidates, {} fallbacks, {} forced; {} switches, {} choices ({} by default), {} open leaves; rejected: {}",
                    st.segments,
                    st.candidates,
                    st.fallbacks,
                    st.forced,
                    st.switches,
                    st.choices,
                    st.defaults,
                    reset.track.planner.open_leaves(),
                    if rejected.is_empty() { "none".to_string() } else { rejected.join(", ") }
                ));
                if ui.button("Restart with these planner settings").clicked() {
                    restart = true;
                }
                if ui.button("Reset planner settings").clicked() {
                    *q = PlanParams::default();
                }
            });
            ui.collapsing("Space: caverns, sky cuts, timber (R10, applies on restart)", |ui| {
                let sp = &mut reset.plan_settings.0.space;
                ui.checkbox(&mut sp.enabled, "enabled (off: plain tunnel everywhere)");
                slider(ui, "first_cavern_s  m", &mut sp.first_cavern_s, 100.0..=3000.0);
                slider(ui, "cavern_gap min  m of tunnel before a cavern", &mut sp.cavern_gap.0, 100.0..=3000.0);
                slider(ui, "cavern_gap max  m", &mut sp.cavern_gap.1, 100.0..=3000.0);
                slider(ui, "cavern_len min  m", &mut sp.cavern_len.0, 30.0..=400.0);
                slider(ui, "cavern_len max  m", &mut sp.cavern_len.1, 30.0..=400.0);
                slider(ui, "cavern_half_width min  m", &mut sp.cavern_half_width.0, 5.0..=40.0);
                slider(ui, "cavern_half_width max  m", &mut sp.cavern_half_width.1, 5.0..=40.0);
                slider(ui, "cavern_depth min  m (rails over the floor)", &mut sp.cavern_depth.0, 2.0..=30.0);
                slider(ui, "cavern_depth max  m", &mut sp.cavern_depth.1, 2.0..=30.0);
                slider(ui, "cavern_height min  m (crown over the rails)", &mut sp.cavern_height.0, 4.0..=40.0);
                slider(ui, "cavern_height max  m", &mut sp.cavern_height.1, 4.0..=40.0);
                slider(ui, "first_sky_s  m", &mut sp.first_sky_s, 100.0..=5000.0);
                slider(ui, "sky_gap min  m between sky cuts", &mut sp.sky_gap.0, 200.0..=5000.0);
                slider(ui, "sky_gap max  m", &mut sp.sky_gap.1, 200.0..=5000.0);
                slider(ui, "sky_len min  m", &mut sp.sky_len.0, 30.0..=500.0);
                slider(ui, "sky_len max  m", &mut sp.sky_len.1, 30.0..=500.0);
                slider(ui, "sky_half_width  m at the rails", &mut sp.sky_half_width, 3.0..=20.0);
                slider(ui, "sky_flare  m per m of height", &mut sp.sky_flare, 0.0..=1.5);
                slider(ui, "sky_wall_height  m carved", &mut sp.sky_wall_height, 10.0..=80.0);
                slider(ui, "mouth  m (the section blends over this)", &mut sp.mouth, 3.0..=40.0);
                slider(ui, "timber_len min  m", &mut sp.timber_len.0, 50.0..=800.0);
                slider(ui, "timber_len max  m", &mut sp.timber_len.1, 50.0..=800.0);
                slider(ui, "timber_fraction  of the tunnel", &mut sp.timber_fraction, 0.0..=1.0);
                slider(ui, "timber_radius  m carved in a timbered stretch", &mut sp.timber_radius, 3.0..=5.0);
                slider(ui, "timber_ramp  m of swell before and after a stretch", &mut sp.timber_ramp, 2.0..=40.0);
                slider(ui, "switch_lead  m before an open span with no switch node", &mut sp.switch_lead, 60.0..=300.0);
            });
            ui.collapsing("Graphics (live)", |ui| {
                let g = &mut *graphics;
                ui.checkbox(&mut g.shadow, "headlight shadow");
                let mut r = g.headlight_range as f64;
                slider(ui, "headlight range  m (= shadow reach)", &mut r, 20.0..=160.0);
                g.headlight_range = r as f32;
                ui.horizontal(|ui| {
                    ui.label("MSAA:");
                    for m in [1u32, 2, 4, 8] {
                        ui.radio_value(&mut g.msaa, m, if m == 1 { "off".to_string() } else { format!("{m}x") });
                    }
                });
                ui.checkbox(&mut g.tube_casts_shadow, "tube casts shadows (new chunks)");
                ui.checkbox(&mut g.vsync, "vsync (off: the fps counter shows the real headroom)");
                ui.small("R5 performance pass: on the 16-inch MacBook Pro the frame cost is driver overhead plus the laptop's power states, not the scene; these knobs are for checking that on other machines.");
            });
            ui.collapsing("Camera (live)", |ui| {
                let c = &mut *camera_tuning;
                slider(ui, "arm_back  m behind the cart", &mut c.arm_back, 2.0..=14.0);
                slider(ui, "arm_up  m above the rails", &mut c.arm_up, 0.5..=6.0);
                slider(ui, "look_base  m ahead (sets the angle only)", &mut c.look_base, 0.0..=30.0);
                slider(ui, "look_per_mps  m per m/s", &mut c.look_per_mps, 0.0..=1.5);
                let mut rate = c.pos_rate as f64;
                slider(ui, "pos_rate  eye smoothing /s", &mut rate, 2.0..=30.0);
                c.pos_rate = rate as f32;
                let mut shake = c.landing_shake as f64;
                slider(ui, "landing_shake  0 = off (user, R6)", &mut shake, 0.0..=2.0);
                c.landing_shake = shake as f32;
                ui.small("The camera always aims at the cart; the look-ahead point only decides where behind it the camera sits. User (R5): a long look-ahead swung the camera ahead of bends and through junctions.");
                if ui.button("Reset camera").clicked() {
                    *c = super::camera::CameraTuning::default();
                }
            });
            ui.collapsing("Cart look (L1, live; F4 cycles presets)", |ui| {
                let c = cart.bypass_change_detection();
                let before = *c;
                ui.horizontal_wrapped(|ui| {
                    for (i, (name, preset)) in CartStyle::PRESETS.iter().enumerate() {
                        if ui.selectable_label(c.preset_index() == Some(i), *name).clicked() {
                            *c = *preset;
                        }
                    }
                });
                let f = |ui: &mut egui::Ui, label: &str, v: &mut f32, range: std::ops::RangeInclusive<f32>| {
                    ui.add(egui::Slider::new(v, range).text(label));
                };
                ui.label("Wheels");
                f(ui, "wheel_radius", &mut c.wheel_radius, 0.15..=0.45);
                f(ui, "wheel_half_thickness", &mut c.wheel_half_thickness, 0.02..=0.08);
                let mut spokes = c.spokes as i32;
                ui.add(egui::Slider::new(&mut spokes, 0..=12).text("spokes (0 = disc)"));
                c.spokes = spokes.max(0) as u32;
                let mut holes = c.wheel_holes as i32;
                ui.add(egui::Slider::new(&mut holes, 0..=10).text("wheel_holes (0 = spokes)"));
                c.wheel_holes = holes.max(0) as u32;
                f(ui, "hub_radius", &mut c.hub_radius, 0.04..=0.15);
                f(ui, "rim_depth  how broad the ring is", &mut c.rim_depth, 0.03..=0.15);
                f(ui, "flange_thickness  the edge beside the rail (not on a disc)", &mut c.flange_thickness, CartStyle::FLANGE_THICKNESS);
                f(ui, "recess  how far the disc with the holes sits behind the rim", &mut c.recess, CartStyle::RECESS);
                f(ui, "axle_half_spacing", &mut c.axle_half_spacing, 0.3..=0.9);
                ui.label("Tub");
                f(ui, "tub_bottom", &mut c.tub_bottom, 0.1..=0.6);
                f(ui, "tub_top", &mut c.tub_top, 0.6..=1.4);
                f(ui, "half_width_bottom", &mut c.half_width_bottom, 0.2..=0.6);
                f(ui, "half_width_top", &mut c.half_width_top, 0.3..=0.8);
                f(ui, "half_len_bottom", &mut c.half_len_bottom, 0.3..=1.0);
                f(ui, "half_len_top", &mut c.half_len_top, 0.4..=1.2);
                let mut planks = c.planks as i32;
                ui.add(egui::Slider::new(&mut planks, 0..=8).text("planks per side (0 = greybox)"));
                c.planks = planks.max(0) as u32;
                f(ui, "plank_gap", &mut c.plank_gap, 0.0..=0.04);
                f(ui, "plank_thickness", &mut c.plank_thickness, 0.0..=0.08);
                f(ui, "plank_jitter", &mut c.plank_jitter, 0.0..=0.03);
                ui.label("Steel");
                f(ui, "strap_width", &mut c.strap_width, 0.0..=0.2);
                f(ui, "strap_thickness", &mut c.strap_thickness, 0.0..=0.05);
                f(ui, "rim_height", &mut c.rim_height, 0.0..=0.12);
                f(ui, "corner_len  cap leg along each face", &mut c.corner_len, 0.0..=0.35);
                f(ui, "corner_height", &mut c.corner_height, 0.0..=0.4);
                f(ui, "corner_thickness  cap proud of the rim by this minus strap_thickness", &mut c.corner_thickness, 0.0..=0.12);
                let mut bands = c.bands as i32;
                ui.add(egui::Slider::new(&mut bands, 0..=3).text("horizontal bands (1 = rim only)"));
                c.bands = bands.max(0) as u32;
                f(ui, "rivet_radius", &mut c.rivet_radius, 0.0..=0.04);
                f(ui, "rivet_spacing", &mut c.rivet_spacing, 0.08..=0.4);
                ui.label("Colours");
                ui.horizontal(|ui| {
                    // (The button hands every colour back a hair off, touched or not: taken as it
                    // is, no cart would be its preset any more once the panel is open.)
                    for (name, colour) in [("wood", &mut c.wood), ("steel", &mut c.steel)] {
                        ui.label(name);
                        let mut picked = *colour;
                        if ui.color_edit_button_rgb(&mut picked).changed() {
                            *colour = picked;
                        }
                    }
                });
                f(ui, "wood_jitter", &mut c.wood_jitter, 0.0..=0.2);
                f(ui, "wood_relief  hewn facets", &mut c.wood_relief, 0.0..=0.02);
                f(ui, "steel_jitter", &mut c.steel_jitter, 0.0..=0.2);
                let mut seed = c.seed as i32;
                ui.add(egui::Slider::new(&mut seed, 1..=99).text("imperfection seed"));
                c.seed = seed.max(1) as u64;
                // (Measured anew only when something changed.)
                if measured.is_none_or(|(of, _)| of != *c) {
                    *measured = Some((*c, c.wheel_clearance()));
                }
                let clearance = measured.map_or(0.0, |(_, gap)| gap);
                if clearance < 0.005 {
                    ui.colored_label(
                        egui::Color32::from_rgb(255, 120, 80),
                        format!("wheels clip the tub by {:.0} mm (smaller wheels, narrower bottom or axles further in)", -clearance * 1000.0),
                    );
                } else {
                    ui.small(format!("wheel clearance {:.0} mm", clearance * 1000.0));
                }
                ui.small("Copy tuning writes a [cart] section; tell the pane which numbers to bake in.");
                if *c != before {
                    cart.set_changed();
                }
            });
            ui.collapsing("Ballast bed (applies on restart)", |ui| {
                let b = &mut terrain_settings.ballast;
                ui.checkbox(&mut b.enabled, "enabled");
                ui.horizontal(|ui| {
                    ui.label("colour");
                    ui.color_edit_button_rgb(&mut b.color);
                });
                slider(ui, "top_half_width  m", &mut b.top_half_width, 0.8..=2.0);
                slider(ui, "top_below_rail  m", &mut b.top_below_rail, 0.15..=0.6);
                slider(ui, "foot_below_rail  m", &mut b.foot_below_rail, 0.4..=2.5);
                slider(ui, "foot_half_width  m from centre", &mut b.foot_half_width, 1.2..=3.0);
                slider(ui, "apron_width  dirt apron past the foot, m", &mut b.apron_width, 0.0..=2.0);
                let mut jit = b.jitter as f64;
                slider(ui, "jitter  (per-face brightness)", &mut jit, 0.0..=0.3);
                b.jitter = jit as f32;
                slider(ui, "vertex_jitter  m", &mut b.vertex_jitter, 0.0..=0.08);
                slider(ui, "stones_per_m  (loose stones on the shoulders)", &mut b.stones_per_m, 0.0..=8.0);
                slider(ui, "taper_drop  m (the top sinks this far at a pit lip)", &mut b.taper_drop, 0.0..=1.0);
            });
            ui.collapsing("Terrain (§6, R8–R9)", |ui| {
                let t = &mut *terrain_settings;
                ui.checkbox(&mut t.enabled, "Voxel terrain (off: the R7 greybox; applies on rebuild)");
                ui.checkbox(&mut t.show_tube, "Show the greybox tube inside the rock (F6)");
                ui.checkbox(&mut t.cast_shadows, "Chunks cast the headlight shadow (new chunks)");
                ui.small("Streaming (R9; live):");
                slider(ui, "plan_ahead  m the plan is kept extended past the cart", &mut t.plan_ahead, 250.0..=1500.0);
                slider(ui, "branch_lead  m past an unresolved frog meshed before the choice", &mut t.branch_lead, 60.0..=600.0);
                slider(ui, "free_behind  m behind the cart chunks are freed", &mut t.free_behind, 40.0..=400.0);
                let mut cull = t.cull_beyond as f64;
                slider(ui, "cull_beyond  m (chunks farther than this are not drawn; 0 = all; new chunks)", &mut cull, 0.0..=600.0);
                t.cull_beyond = cull as f32;
                let mut n = t.chunks_per_frame as i32;
                ui.add(egui::Slider::new(&mut n, 1..=16).text("chunk uploads per frame"));
                t.chunks_per_frame = n.max(1) as usize;
                slider(ui, "upload budget  ms per frame", &mut t.upload_budget_ms, 0.5..=16.0);
                let mut f = t.max_in_flight as i32;
                ui.add(egui::Slider::new(&mut f, 1..=48).text("mesh tasks in flight"));
                t.max_in_flight = f.max(1) as usize;
                ui.small("Budget (breaches are logged once per fps window):");
                let mut tris = t.budget.live_tris_max as f64;
                slider(ui, "live triangles max", &mut tris, 100_000.0..=3_000_000.0);
                t.budget.live_tris_max = tris as usize;
                slider(ui, "frontier min  m ahead the next needed chunk must be meshed", &mut t.budget.frontier_min, 30.0..=400.0);
                slider(ui, "chunk mesh time max  ms", &mut t.budget.chunk_ms_max, 2.0..=100.0);
                slider(ui, "upload time max  ms per frame", &mut t.budget.upload_ms_max, 0.5..=16.0);
                ui.separator();
                ui.small("Field knobs apply with Rebuild terrain (everything meshed so far re-meshes).");
                let dp = &mut t.density;
                ui.horizontal(|ui| {
                    ui.label("mesh_style");
                    for (style, name, hint) in [
                        (minecart_gen::mesh::MeshStyle::Lattice, "lattice", "tetrahedral lattice voxels: vertex bits, midpoint cuts (the pick)"),
                        (minecart_gen::mesh::MeshStyle::Smooth, "smooth", "marching tetrahedra, interpolated (R8 as first built)"),
                        (minecart_gen::mesh::MeshStyle::Honeycomb, "honeycomb", "tetrahedral-octahedral cells, equilateral faces only"),
                        (minecart_gen::mesh::MeshStyle::Wedges, "wedges", "whole wedge cells on the cube split, no midpoint cuts"),
                        (
                            minecart_gen::mesh::MeshStyle::Pyramids,
                            "pyramids",
                            "six square pyramids per cube, whole cells",
                        ),
                        (
                            minecart_gen::mesh::MeshStyle::Bcc,
                            "bcc",
                            "body-centred tetrahedra, twelve per cube, whole cells",
                        ),
                        (
                            minecart_gen::mesh::MeshStyle::BccLattice,
                            "bcc lattice",
                            "lattice slicing on corners + cube centres (symmetric, but axis-aligned planes corrugate)",
                        ),
                    ] {
                        ui.selectable_value(&mut dp.mesh_style, style, name).on_hover_text(hint);
                    }
                });
                slider(ui, "tunnel_radius  m", &mut dp.tunnel_radius, 2.5..=6.0);
                slider(ui, "axis_height  m above the rails", &mut dp.axis_height, 0.0..=2.0);
                slider(ui, "floor  m (below the rails)", &mut dp.floor, -3.0..=-0.3);
                slider(ui, "pit_half_width  m", &mut dp.pit_half_width, 1.0..=3.5);
                slider(ui, "wall_noise  m", &mut dp.wall_noise, 0.0..=1.0);
                slider(ui, "noise_scale  m wavelength", &mut dp.noise_scale, 1.5..=20.0);
                let mut oct = dp.noise_octaves as i32;
                ui.add(egui::Slider::new(&mut oct, 1..=5).text("noise_octaves"));
                dp.noise_octaves = oct.max(1) as u32;
                slider(ui, "noise_gain", &mut dp.noise_gain, 0.2..=0.8);
                slider(ui, "floor_noise  m", &mut dp.floor_noise, 0.0..=0.3);
                slider(ui, "radius_wobble  m", &mut dp.radius_wobble, 0.0..=1.0);
                slider(ui, "radius_wobble_len  m", &mut dp.radius_wobble_len, 10.0..=120.0);
                slider(ui, "envelope_margin  m", &mut dp.envelope_margin, 0.1..=2.0);
                slider(ui, "cell_size  m", &mut dp.cell_size, 0.4..=1.5);
                slider(ui, "grid_yaw_deg  (grid rotation about up)", &mut dp.grid_yaw_deg, 0.0..=45.0);
                slider(ui, "grid_pitch_deg  (tilts the floor layers: terraces)", &mut dp.grid_pitch_deg, 0.0..=20.0);
                slider(
                    ui,
                    "grid_yaw_seeded_deg  (± per-seed yaw added)",
                    &mut dp.grid_yaw_seeded_deg,
                    0.0..=45.0,
                );
                slider(ui, "dither  m (breaks repeating facets)", &mut dp.dither, 0.0..=0.3);
                slider(ui, "cavern_noise  m (R10: slow roughness in halls and canyons)", &mut dp.cavern_noise, 0.0..=8.0);
                slider(ui, "cavern_noise_scale  m wavelength", &mut dp.cavern_noise_scale, 6.0..=60.0);
                slider(ui, "gravel_reach  m (rock shaded as gravel beside the bed)", &mut dp.gravel_reach, 0.0..=3.0);
                slider(ui, "ao_strength", &mut dp.ao_strength, 0.0..=1.0);
                slider(ui, "ao_reach  m", &mut dp.ao_reach, 0.3..=3.0);
                slider(ui, "color_jitter", &mut dp.color_jitter, 0.0..=0.3);
                slider(ui, "strata_height  m", &mut dp.strata_height, 0.5..=10.0);
                slider(ui, "strata_contrast", &mut dp.strata_contrast, 0.0..=0.5);
                ui.horizontal(|ui| {
                    ui.label("rock");
                    ui.color_edit_button_rgb(&mut dp.rock);
                    ui.label("floor dirt");
                    ui.color_edit_button_rgb(&mut dp.dirt);
                });
                ui.horizontal(|ui| {
                    if ui.button("Rebuild terrain").on_hover_text("Re-mesh everything planned so far with these knobs").clicked() {
                        reset.terrain.rebuild();
                    }
                    if ui.button("Reset terrain knobs").clicked() {
                        let keep = (t.enabled, t.show_tube, t.plan_ahead);
                        *t = super::terrain::TerrainSettings::default();
                        (t.enabled, t.show_tube, t.plan_ahead) = keep;
                    }
                });
                let st = &reset.terrain.stats;
                ui.small(format!(
                    "{} chunks live, {} triangles live; solid {} m ahead; {} in flight, {} waiting, {} held; {} pills, {} plugs; this window: {} meshed at {:.1} ms each (worst {:.1}), uploads {:.1} ms (worst frame {:.1}); run: {} meshed, {} remeshed, {} from cache, {} freed",
                    st.chunks_live,
                    st.tris_live,
                    if st.solid_ahead.is_finite() { format!("{:.0}", st.solid_ahead) } else { "∞".into() },
                    st.in_flight,
                    st.waiting,
                    st.held,
                    st.pills,
                    st.plugs,
                    st.win_meshed,
                    st.mesh_ms_per_chunk(),
                    st.win_worst_ms,
                    st.win_upload_ms,
                    st.win_worst_upload_ms,
                    st.meshed_total,
                    st.remeshed_total,
                    st.cached_total,
                    st.freed_total
                ));
                for b in &st.win_breaches {
                    ui.colored_label(egui::Color32::from_rgb(255, 120, 80), format!("budget: {b}"));
                }
                if let Some(origin) = reset.offset_origin() {
                    ui.small(format!("floating origin at {:?} ({} rebase(s))", origin.0, origin.1));
                }
            });
            ui.separator();
            ui.checkbox(&mut gizmos.0, "Debug gizmos (F3)");
            ui.horizontal(|ui| {
                if ui.button("Restart run").clicked() {
                    restart = true;
                }
                if ui.button("Reset tuning to defaults").clicked() {
                    // (Easy or hard is the player's own choice, not tuning.)
                    reset.sim.params = SimParams {
                        roll_mode: reset.sim.params.roll_mode,
                        ..super::cart::player_params()
                    };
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
            &reset.plan_settings.0,
            &reset.sim.runaway_params,
            &cart,
            &terrain_settings,
            reset.seed.0,
            reset.sim.run_time,
        );
        ctx.copy_text(toml.clone());
        panel.status = match save_tuning(&toml) {
            Ok(()) => format!(
                "copied to clipboard and {}",
                crate::paths::tuning_file().display()
            ),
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
        let s = tuning_toml(
            &SimParams::default(),
            &InputTuning::default(),
            &PlanParams::default(),
            &minecart_sim::RunawayParams::default(),
            &CartStyle::default(),
            &crate::plugins::terrain::TerrainSettings::default(),
            7,
            12.0,
        );
        for key in [
            "roll_mode = \"Physical\"",
            "[roll_body]",
            "h = 0.55",
            "phi_fail_deg = 45.0",
            "[kinematic]",
            "kin_phi_max_deg = 30.0",
            "[along_track]",
            "mu_brake = 0.45",
            "[airborne]",
            "phi_land_deg = 25.0",
            "[input]",
            "lean_ramp_rate = 3",
            "[planner]",
            "clearance = 8",
            "[cart]",
            "preset = \"Tuned\"",
            "flange_thickness = 0.0365",
            "recess = 0.04",
            "[terrain]",
            "cell_size = 0.8",
        ] {
            assert!(s.contains(key), "missing {key} in\n{s}");
        }
    }
}
