//! The file **Copy tuning** writes (`notes/tuning/latest.toml`, and the clipboard), through which a
//! feel the user likes reaches the panes, and the way back: **Load my last copy**.
//!
//! The lines are the ones it always had, old mine's settings included; the camera and the picture
//! came at its end with the tabs (user, 2026-12-29).

use minecart_gen::track::PlanParams;
use minecart_sim::SimParams;

use super::settings::{Shape, Values, SETTINGS};
use crate::plugins::cart_model::CartStyle;
use crate::plugins::input::InputTuning;
use crate::plugins::terrain::TerrainSettings;

/// All of it, as it stands.
pub fn write(v: &Values, terrain: &TerrainSettings, seed: u64, run_time: f64) -> String {
    let mut out = tuning_toml(
        &v.sim, &v.input, &v.plan, &v.runaway, &v.cart, terrain, seed, run_time,
    );
    let (c, g) = (&v.camera, &v.graphics);
    out += &format!(
        "\n[camera]\narm_back = {}\narm_up = {}\nlook_base = {}\nlook_per_mps = {}\npos_rate = {}\nlanding_shake = {}\n\
         \n[picture]\nheadlight_range = {}\nshadow = {}\ncast_shadows = {}\nmsaa = {}\nvsync = {}\n",
        c.arm_back, c.arm_up, c.look_base, c.look_per_mps, c.pos_rate, c.landing_shake,
        g.headlight_range, g.shadow, v.cast_shadows, g.msaa, g.vsync,
    );
    out
}

/// The panel's settings as a copied file has them, and how many it had. One it does not have (an
/// older file has no recess) is as at the start, `home`; easy or hard stays as it is.
pub fn read(text: &str, now: &Values, home: &Values) -> (Values, usize) {
    let mut out = *home;
    out.sim.roll_mode = now.sim.roll_mode;
    // (Not in the file.)
    out.gizmos = now.gizmos;
    out.pace = now.pace;
    let mut section = "";
    let mut found = 0;
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name;
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        for s in SETTINGS {
            if s.is_players() || (s.section, s.key) != (section, key.trim()) {
                continue;
            }
            if let Some(v) = number(value, s.part, s.shape == Shape::Tick) {
                s.put(&mut out, v);
                found += 1;
            }
        }
    }
    // Every copy from the old mine has a 0 here, which nobody chose: it does not send the runaway
    // cart after a rider in a mine that starts without it.
    if home.runaway.t_back.is_infinite() && out.runaway.t_back == 0.0 {
        out.runaway.t_back = home.runaway.t_back;
    }
    (out, found)
}

/// `3.5`, `true`, or the `part`-th of `[0.50, 0.36, 0.23]`.
fn number(text: &str, part: usize, tick: bool) -> Option<f64> {
    let text = text.trim();
    if tick {
        return text.parse::<bool>().ok().map(|on| f64::from(u8::from(on)));
    }
    let one = match text.strip_prefix('[') {
        Some(list) => list.trim_end_matches(']').split(',').nth(part)?,
        None => text,
    };
    one.trim().parse().ok().filter(|v: &f64| v.is_finite())
}

/// The last copy, if there is one.
pub fn last_copy() -> std::io::Result<String> {
    std::fs::read_to_string(crate::paths::tuning_file())
}

/// The current tuning as TOML. Hand-formatted on purpose: no serde in the sim crate, and the
/// file is for humans and the next pane; the defaults live in code.
#[allow(clippy::too_many_arguments)]
fn tuning_toml(
    p: &SimParams,
    input: &InputTuning,
    plan: &PlanParams,
    runaway: &minecart_sim::RunawayParams,
    cart: &CartStyle,
    terrain: &TerrainSettings,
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

pub fn save(toml: &str) -> std::io::Result<()> {
    let path = crate::paths::tuning_file();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, toml)
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecart_sim::RollMode;

    fn text(v: &Values) -> String {
        write(v, &TerrainSettings::default(), 7, 12.0)
    }

    #[test]
    fn tuning_snapshot_lists_every_section() {
        let s = text(&Values {
            sim: SimParams::default(),
            ..Values::default()
        });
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
            "[ballast]",
            "[camera]\narm_back = 5.8",
            "[picture]\nheadlight_range = 120\nshadow = true",
        ] {
            assert!(s.contains(key), "missing {key} in\n{s}");
        }
    }

    /// Whatever the panel can set reaches the file and comes back from it: a setting in the table
    /// that the file lacks, or has under another name, shows here.
    #[test]
    fn every_setting_goes_into_the_file_and_comes_back() {
        let home = Values::default();
        let in_file = || {
            SETTINGS
                .iter()
                .filter(|s| !s.is_players() && !s.key.is_empty())
        };
        for s in in_file() {
            let mut v = home;
            s.nudge(&mut v, 1);
            if !s.changed(&v, &home) {
                s.nudge(&mut v, -1);
            }
            let (back, found) = read(&text(&v), &home, &home);
            assert_eq!(found, in_file().count());
            let (is, was) = ((s.get)(&back), (s.get)(&v));
            assert!(
                (is - was).abs() < 1e-6,
                "{}: {was} came back as {is}",
                s.name
            );
            assert!(s.changed(&back, &home), "{}", s.name);
        }
    }

    /// The endless mine keeps the runaway cart away; a copy made there must not bring it back.
    #[test]
    fn a_time_without_end_comes_back_as_it_was() {
        let mut home = Values::default();
        home.runaway.t_back = f64::INFINITY;
        let (back, _) = read(&text(&home), &Values::default(), &home);
        assert_eq!(back.runaway.t_back, f64::INFINITY);
        // Nor one from the old mine, as the user's of 28 December is; a time they set does.
        let mut old = home;
        old.runaway.t_back = 0.0;
        let load = |v: &Values| read(&text(v), &home, &home).0.runaway.t_back;
        assert_eq!(load(&old), f64::INFINITY);
        old.runaway.t_back = 2.5;
        assert_eq!(load(&old), 2.5);
    }

    /// The user's real files, as their panel wrote them, without what the panel had not got yet.
    #[test]
    fn the_users_own_copies_load() {
        let mut home = Values::default();
        home.runaway.t_back = f64::INFINITY;
        let files: [(&str, &[&str]); 2] = [
            ("user-2026-12-28.toml", &["flange_thickness", "recess"]),
            ("user-2026-12-28-evening.toml", &["recess"]),
        ];
        for (file, lacks) in files {
            let path = format!("{}/../../notes/tuning/{file}", env!("CARGO_MANIFEST_DIR"));
            let copy = std::fs::read_to_string(path).expect("the user's copy");
            let of_old = SETTINGS
                .iter()
                .filter(|s| !s.key.is_empty() && !["camera", "picture"].contains(&s.section));
            let missing: Vec<&str> = of_old
                .filter(|s| !copy.contains(&format!("\n{} = ", s.key)))
                .map(|s| s.key)
                .collect();
            assert_eq!(missing, lacks, "{file}");
            let (v, _) = read(&copy, &home, &home);
            assert_eq!(v.cart.wheel_holes, 4, "{file}");
            assert_eq!(v.runaway.t_back, f64::INFINITY, "{file}");
            assert_eq!(v.cart.recess, home.cart.recess, "{file}");
        }
    }

    /// The user's own file of 28 December, from before the recess.
    #[test]
    fn an_older_file_is_read_with_the_start_for_what_it_lacks() {
        let old = "# seed 7\nroll_mode = \"Kinematic\"\n\n[roll_body]\nb = 0.45\nh = 0.7\n\n\
                   [cart]\npreset = \"custom\"\nwheel_half_thickness = 0.0545\n\
                   wood = [0.50, 0.30, 0.23]\nsteel_jitter = 99\nseed = no\n";
        let mut now = Values::default();
        now.sim.roll_mode = RollMode::Physical;
        now.cart.recess = 0.07;
        now.pace = 0.5;
        let (v, found) = read(old, &now, &Values::default());
        assert_eq!(found, 7);
        assert_eq!(v.sim.h, 0.7);
        assert_eq!(v.cart.wheel_half_thickness, 0.0545);
        assert_eq!(v.cart.wood, [0.5, 0.3, 0.23]);
        assert_eq!(v.cart.steel_jitter, 0.2, "kept in its range");
        assert_eq!(v.cart.seed, CartStyle::default().seed);
        assert_eq!(v.cart.recess, CartStyle::default().recess);
        assert_eq!(v.sim.roll_mode, RollMode::Physical, "the player's own");
        assert_eq!(v.pace, 0.5, "no copy changes how fast time runs");
    }
}
