//! Minecart: the Bevy app. Generation and simulation live in the Bevy-free crates
//! `minecart_gen` and `minecart_sim`; this crate renders them and reads input.

mod plugins;

use bevy::prelude::*;

/// `--seed <u64>` from the command line. Parsed and shown from R1, used by the planner from R3.
#[derive(Resource, Debug, Clone, Copy)]
pub struct RunSeed(pub u64);

/// Command-line options.
///
/// ```text
/// --seed <u64>          run seed (random if absent; unused by generation until R3)
/// --shot-dir <dir>      where screenshots go (default: screenshots/)
/// --shot-at <s,s,...>   take screenshots at these run times, seconds
/// --exit-at <s>         quit at this run time, seconds
/// --autobrake <a>-<b>   hold the brake fully between a and b seconds
/// ```
#[derive(Resource, Debug, Clone, Default)]
pub struct CliOptions {
    pub seed: Option<u64>,
    pub shot_dir: String,
    pub shot_at: Vec<f64>,
    pub exit_at: Option<f64>,
    pub autobrake: Option<(f64, f64)>,
}

fn parse_cli() -> CliOptions {
    let mut opts = CliOptions {
        shot_dir: "screenshots".into(),
        ..default()
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    let value = |i: &mut usize, name: &str| -> Option<String> {
        let a = &args[*i];
        if let Some(v) = a.strip_prefix(&format!("{name}=")) {
            return Some(v.to_string());
        }
        if a == name {
            *i += 1;
            return args.get(*i).cloned();
        }
        None
    };
    while i < args.len() {
        if let Some(v) = value(&mut i, "--seed") {
            opts.seed = v.parse().ok();
        } else if let Some(v) = value(&mut i, "--shot-dir") {
            opts.shot_dir = v;
        } else if let Some(v) = value(&mut i, "--shot-at") {
            opts.shot_at = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            opts.shot_at.sort_by(f64::total_cmp);
        } else if let Some(v) = value(&mut i, "--exit-at") {
            opts.exit_at = v.parse().ok();
        } else if let Some(v) = value(&mut i, "--autobrake") {
            let mut parts = v.split('-').filter_map(|x| x.trim().parse::<f64>().ok());
            if let (Some(a), Some(b)) = (parts.next(), parts.next()) {
                opts.autobrake = Some((a, b));
            }
        } else {
            eprintln!("unknown argument: {}", args[i]);
        }
        i += 1;
    }
    opts
}

fn random_seed() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    // splitmix64 finaliser, so consecutive launches don't give neighbouring seeds.
    let mut z = (nanos as u64) ^ 0x9E37_79B9_7F4A_7C15;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn main() {
    let cli = parse_cli();
    let seed = cli.seed.unwrap_or_else(random_seed);
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Minecart".into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(RunSeed(seed))
        .insert_resource(cli)
        .insert_resource(Time::<Fixed>::from_hz(plugins::FIXED_HZ))
        .add_plugins(plugins::GamePlugins)
        .run();
}
