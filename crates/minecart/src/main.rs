//! Minecart: the Bevy app. Generation and simulation live in the Bevy-free crates
//! `minecart_gen` and `minecart_sim`; this crate renders them and reads input.

mod build_info;
mod paths;
mod plugins;
mod settings;

use bevy::prelude::*;

#[global_allocator]
static MEMORY: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// `--seed <u64>` from the command line (random if absent). The planner's seed: the same seed
/// gives the same mine (SPEC §12).
#[derive(Resource, Debug, Clone, Copy)]
pub struct RunSeed(pub u64);

/// Command-line options.
///
/// ```text
/// --seed <u64>          run seed (random if absent); the same seed gives the same track
/// --shot-dir <dir>      where screenshots go (default: screenshots/)
/// --notes-dir <dir>     where tester-note sessions go (default: notes/playtest/); F8 / pad Back flags a moment
/// --note-at <s,s,...>   flag a moment at these real times (smoke tests; the note saves itself a second later)
/// --shot-at <s,s,...>   take screenshots at these real times since launch, seconds
/// --shot-s <m,m,...>    take screenshots when the cart passes these arc lengths, metres
/// --cam-back <m>, --cam-up <m>   chase camera arm (default 5.8 / 2.0), for wide screenshots
/// --exit-at <s>         quit at this real time since launch, seconds
/// --autobrake <a>-<b>   hold the brake fully between a and b seconds
/// --autolean <a>-<b>:<u>  hold lean u between a and b seconds (repeatable)
/// --bot                 the fairness bot drives (balances curves, lifts for gaps, flies jumps, avoids Trap defaults)
/// --roll-mode <physical|assisted|kinematic>
/// --restart-after <s>   restart automatically this many run seconds after a derail
/// --crash-at <s>        force a tip-over derail at this run time (ragdoll smoke tests)
/// --pause-at <s>        open the pause menu at this run time (menu smoke tests)
/// --menu-do <steps>     press these on the paused desktop, a quarter of a second apart (`plugins::xp::script`)
/// --cart <n|name>       start with this cart preset (F4 cycles them)
/// --showroom            start frozen with the camera going round the cart by itself (F5 leaves; F5 in play lets it fly)
/// --showroom-radius <m> orbit radius for --showroom (default 3)
/// --gizmos              start with the debug gizmos on
/// --panel               start with the tuning panel open
/// --choose <LRC...>     script the branch choices: the k-th letter decides the k-th switch
///                       (L / R = lean that way, C = neutral, so the default route is taken)
/// --no-shadow           headlight without its shadow map (performance experiments)
/// --no-lamps            wall lamps without their point lights (performance experiments)
/// --msaa <0|2|4|8>      MSAA samples (default 4)
/// --mesh-ahead <m>      only build track meshes this far ahead of the cart (default 260)
/// --no-vsync            uncapped frame rate, so the fps log shows the real headroom
/// --shadow-range <m>    headlight range (= its shadow frustum), default 120
/// --tube-no-cast        tube meshes do not cast shadows
/// --fixed-hz <n>        fixed-step rate for performance experiments only (default 120)
/// --no-egui             do not add egui: a note saves at once, without its box (performance experiments)
/// --window <WxH>        window size in logical pixels (default 1280x720; Retina doubles it), windowed for this run
/// --fullscreen          start in the fullscreen kind last used (F11 / the pause menu switch; the choice is remembered)
/// --draw-at <percent>   draw the ride at 50 to 100 % of the screen's width and height and stretch it, for this
///                       run (the slider in Display Properties; `plugins::draw_size`)
/// --no-terrain          with --old-mine: R7 greybox only: no voxel terrain (R8)
/// --show-tube           draw the greybox tube inside the rock too (F6 toggles)
/// --terrain-ahead <m>   metres of track the planner is kept extended past the cart for the rock (default 400)
/// --cell <m>            terrain cell size (default 0.8; 1.0 halves the triangles)
/// --cull-beyond <m>     do not draw terrain chunks farther than this from the camera (default 210; 0 = draw all)
/// --yard                the test yard (round W1b): a fixed lap of track across made-up hollows, a station per
///                       support, in place of the seed's mine; no runaway cart, so the brake may stop the cart
/// --station <n>         the test yard begun at station n (its lap turned so that station comes first)
/// --lap <name>          the test yard with another of its laps (`minecart_gen::yard::LAPS`; a wrong name prints
///                       the list), begun at the speed that lap is ridden at
/// --curves              the same as --lap curves3: the third curves to feel (round W2) in place of the yard's stations, begun at 20 m/s:
///                       turns that pull 34 to 50 degrees, flat or rolled the wrong way
///                       (`minecart_gen::yard::CURVES_LAP3`); the HUD names each curve
/// --curves2             the second curves lap: half turns of 18, 12, 12 and 8 m banked by the one formula, a
///                       full turn of 12 m, a switch leg alone (`minecart_gen::yard::CURVES_LAP2`)
/// --curves1             the first curves lap: half turns of 35, 25 and 18 m banked 40 degrees, then full
///                       turns of 25 and 18 m
/// --place <name|i,j,k>  one place of the new mine to ride (round mine-2; `plugins::place`): "cave", "chasm" or
///                       "shaft" (`minecart_gen::mine::NAMED`), or a cell of the mine of `--seed`, with `--over` for
///                       the lines ridden
/// --over <lines>        the lines ridden in a place, a leg each: `2,0`; dashes over switches: `2,0,2-4-1`
/// --mine <name>         a ride over several places of the new mine as they lie beside each other, out of
///                       one through a door into the next (round mine-3): "one" or "two"
/// --choose-ways         with --mine: every switch works (round mine-4); lean to a side to leave by it, do
///                       nothing to stay on the ride
/// --endless             the game, as it is without this option too (it had to be asked for until 30 December
///                       2026): the mine of the seed without an end, dug ahead of the cart (round mine-5);
///                       every switch works, a retry rides the same mine and a new seed digs another
/// --old-mine            the first mine, which was the game up to v0.5.0; it goes after the release
/// --vary <ways>         in the endless mine: only these more kinds of curve (round same-curves), with commas: sizes,
///                       slopes, figures; or none, as it was until 27 December 2026; or all (default)
/// --pace <x>            how fast time runs (default 1; in a place or a mine to look at 0.6); in the game it is
///                       on the F2 panel, Ride, Speed
/// --views <line:s:right:up:ahead:down,...>  with --place: a picture from each of these spots, then quit
///                       (`plugins::views`); `@x:y:z:x:y:z` is from one spot to another, as a tester note
///                       gives it
/// --zoom <x>            the ride's camera so many times as far from the cart (0.45 to 1.7)
/// --camera <name>       how the ride's camera follows: rails (in tunnels like a second cart) or cinematic
/// --look <x:y>          the look-round stick held there for the whole ride (-1 to 1 each), for pictures
/// --fly <right:up:ahead:right:up>  a scripted note's camera flies: metres, then degrees turned
/// --show-all            with --place: draw what cannot be seen from the rails too (to compare)
/// --gravel <name>       how the gravel ends beside the track: today, frayed, mixed, heaps, sunk, or several
///                       put together, frayed+sunk (`plugins::bed_edge::WAYS`); heaps if left out
/// --steady              every picture is a sixtieth of a second on from the last, however long it took: two
///                       rides take their screenshots from the very same spots
/// --cores <n|all>       how many of the processor's cores the mine ahead is dug on, for this run; the settings
///                       file has it as `cores = all` (`plugins::digging`)
/// --dig-beside <mine>   digs places of that mine on and on beside the ride and throws them away: what
///                       digging does to the pictures
/// --hidden              no window on the desktop: scripted runs while someone else is at the machine
/// --rebase-at <m>       floating origin: move the render origin once the cart is this far from it (default 1000)
/// ```
#[derive(Resource, Debug, Clone, Default)]
pub struct CliOptions {
    pub seed: Option<u64>,
    pub shot_dir: String,
    pub notes_dir: Option<String>,
    pub note_at: Vec<f64>,
    pub shot_at: Vec<f64>,
    pub shot_s: Vec<f64>,
    pub cam_back: Option<f64>,
    pub cam_up: Option<f64>,
    pub exit_at: Option<f64>,
    pub autobrake: Option<(f64, f64)>,
    pub autolean: Vec<(f64, f64, f64)>,
    pub bot: bool,
    pub roll_mode: Option<minecart_sim::RollMode>,
    pub restart_after: Option<f64>,
    pub crash_at: Option<f64>,
    pub pause_at: Option<f64>,
    pub menu_do: Option<String>,
    pub cart: Option<String>,
    pub showroom: bool,
    pub showroom_radius: Option<f32>,
    /// `--showroom-s <m>`: the scripted showroom opens when the cart reaches this arc length
    /// (not at the start), to look round a spot a note names.
    pub showroom_s: Option<f64>,
    pub gizmos: bool,
    pub panel: bool,
    pub choose: Vec<char>,
    pub no_shadow: bool,
    pub no_lamps: bool,
    pub msaa: Option<u32>,
    pub mesh_ahead: Option<f64>,
    pub no_vsync: bool,
    pub shadow_range: Option<f32>,
    pub tube_no_cast: bool,
    pub fixed_hz: Option<f64>,
    pub no_egui: bool,
    pub window: Option<(u32, u32)>,
    pub fullscreen: bool,
    /// Percent of the screen's width and height the ride is drawn at.
    pub draw_at: Option<u32>,
    pub no_terrain: bool,
    pub show_tube: bool,
    pub terrain_ahead: Option<f64>,
    pub cell: Option<f64>,
    pub cull_beyond: Option<f64>,
    pub rebase_at: Option<f64>,
    pub yard: bool,
    pub place: Option<String>,
    pub mine: Option<String>,
    /// The mine without an end: the game, unless another ride is asked for.
    pub endless: bool,
    pub old_mine: bool,
    /// More kinds of curve in the endless mine.
    pub vary: minecart_gen::mine::vary::Vary,
    pub choose_ways: bool,
    pub over: Option<String>,
    pub pace: Option<f32>,
    pub hidden: bool,
    pub cores: Option<String>,
    pub dig_beside: Option<u64>,
    pub steady: bool,
    pub show_all: bool,
    pub views: Vec<plugins::views::View>,
    pub fly: Option<[f32; 5]>,
    pub zoom: Option<f64>,
    pub camera: Option<plugins::ride_cam::Follow>,
    pub look: Option<(f32, f32)>,
}

fn parse_cli(args: &[String]) -> CliOptions {
    let mut opts = CliOptions {
        shot_dir: "screenshots".into(),
        ..default()
    };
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
        } else if let Some(v) = value(&mut i, "--notes-dir") {
            opts.notes_dir = Some(v);
        } else if let Some(v) = value(&mut i, "--note-at") {
            opts.note_at = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            opts.note_at.sort_by(f64::total_cmp);
        } else if let Some(v) = value(&mut i, "--shot-at") {
            opts.shot_at = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            opts.shot_at.sort_by(f64::total_cmp);
        } else if let Some(v) = value(&mut i, "--shot-s") {
            opts.shot_s = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            opts.shot_s.sort_by(f64::total_cmp);
        } else if let Some(v) = value(&mut i, "--cam-back") {
            opts.cam_back = v.parse().ok();
        } else if let Some(v) = value(&mut i, "--cam-up") {
            opts.cam_up = v.parse().ok();
        } else if let Some(v) = value(&mut i, "--exit-at") {
            opts.exit_at = v.parse().ok();
        } else if let Some(v) = value(&mut i, "--autobrake") {
            let mut parts = v.split('-').filter_map(|x| x.trim().parse::<f64>().ok());
            if let (Some(a), Some(b)) = (parts.next(), parts.next()) {
                opts.autobrake = Some((a, b));
            }
        } else if let Some(v) = value(&mut i, "--autolean") {
            // "a-b:u"
            if let Some((span, u)) = v.split_once(':') {
                let mut parts = span.split('-').filter_map(|x| x.trim().parse::<f64>().ok());
                if let (Some(a), Some(b), Ok(u)) = (parts.next(), parts.next(), u.trim().parse()) {
                    opts.autolean.push((a, b, u));
                }
            }
        } else if let Some(v) = value(&mut i, "--restart-after") {
            opts.restart_after = v.parse().ok();
        } else if let Some(v) = value(&mut i, "--crash-at") {
            opts.crash_at = v.parse().ok();
        } else if let Some(v) = value(&mut i, "--pause-at") {
            opts.pause_at = v.parse().ok();
        } else if let Some(v) = value(&mut i, "--menu-do") {
            opts.menu_do = Some(v);
        } else if let Some(v) = value(&mut i, "--cart") {
            opts.cart = Some(v);
        } else if args[i] == "--bot" {
            opts.bot = true;
        } else if let Some(v) = value(&mut i, "--showroom-radius") {
            opts.showroom_radius = v.parse().ok();
        } else if let Some(v) = value(&mut i, "--showroom-s") {
            opts.showroom_s = v.parse().ok();
            opts.showroom = true;
        } else if args[i] == "--showroom" {
            opts.showroom = true;
        } else if args[i] == "--gizmos" {
            opts.gizmos = true;
        } else if args[i] == "--panel" {
            opts.panel = true;
        } else if let Some(v) = value(&mut i, "--choose") {
            opts.choose = v.chars().filter(|c| !c.is_whitespace()).collect();
        } else if args[i] == "--no-shadow" {
            opts.no_shadow = true;
        } else if args[i] == "--no-lamps" {
            opts.no_lamps = true;
        } else if let Some(v) = value(&mut i, "--msaa") {
            opts.msaa = v.parse().ok();
        } else if let Some(v) = value(&mut i, "--mesh-ahead") {
            opts.mesh_ahead = v.parse().ok();
        } else if args[i] == "--no-vsync" {
            opts.no_vsync = true;
        } else if let Some(v) = value(&mut i, "--shadow-range") {
            opts.shadow_range = v.parse().ok();
        } else if args[i] == "--tube-no-cast" {
            opts.tube_no_cast = true;
        } else if let Some(v) = value(&mut i, "--fixed-hz") {
            opts.fixed_hz = v.parse().ok();
        } else if args[i] == "--no-egui" {
            opts.no_egui = true;
        } else if let Some(v) = value(&mut i, "--window") {
            if let Some((w, h)) = v.split_once('x') {
                if let (Ok(w), Ok(h)) = (w.parse(), h.parse()) {
                    opts.window = Some((w, h));
                }
            }
        } else if args[i] == "--fullscreen" {
            opts.fullscreen = true;
        } else if let Some(v) = value(&mut i, "--draw-at") {
            opts.draw_at = v.trim_end_matches('%').parse().ok();
        } else if args[i] == "--yard" {
            opts.yard = true;
        } else if let Some(v) = value(&mut i, "--place") {
            // A place is a lap with its own rock in place of the game's.
            opts.place = Some(v);
            opts.yard = true;
            opts.no_terrain = true;
        } else if let Some(v) = value(&mut i, "--mine") {
            opts.mine = Some(v);
            opts.yard = true;
            opts.no_terrain = true;
        } else if args[i] == "--endless" {
            // (What there is without it.)
        } else if args[i] == "--old-mine" {
            opts.old_mine = true;
        } else if let Some(v) = value(&mut i, "--vary") {
            match minecart_gen::mine::vary::Vary::named(&v) {
                Ok(v) => opts.vary = v,
                Err(e) => eprintln!("{e}"),
            }
        } else if args[i] == "--choose-ways" {
            opts.choose_ways = true;
        } else if let Some(v) = value(&mut i, "--over") {
            opts.over = Some(v);
        } else if let Some(v) = value(&mut i, "--pace") {
            opts.pace = v.parse().ok().filter(|p| *p > 0.0);
        } else if let Some(v) = value(&mut i, "--views") {
            opts.views = (v.split(','))
                .filter_map(plugins::views::View::parse)
                .collect();
        } else if let Some(v) = value(&mut i, "--zoom") {
            opts.zoom = v.parse().ok();
        } else if let Some(v) = value(&mut i, "--camera") {
            opts.camera = plugins::ride_cam::Follow::from_key(&v);
        } else if let Some(v) = value(&mut i, "--look") {
            opts.look =
                (v.split_once(':')).and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)));
        } else if let Some(v) = value(&mut i, "--fly") {
            let v: Vec<f32> = v.split(':').filter_map(|x| x.trim().parse().ok()).collect();
            opts.fly = v.try_into().ok();
        } else if let Some(names) = value(&mut i, "--gravel") {
            // Before anything asks how the bed looks.
            if !plugins::bed_edge::choose(&names) {
                eprintln!("no gravel named {names}; the ways it can end are:");
                for (name, about, _) in plugins::bed_edge::WAYS {
                    eprintln!("  {name:<10} {about}");
                }
                std::process::exit(2);
            }
        } else if let Some(v) = value(&mut i, "--cores") {
            opts.cores = Some(v);
        } else if let Some(v) = value(&mut i, "--dig-beside") {
            opts.dig_beside = v.parse().ok();
        } else if args[i] == "--hidden" {
            opts.hidden = true;
        } else if args[i] == "--steady" {
            opts.steady = true;
        } else if args[i] == "--show-all" {
            opts.show_all = true;
        } else if let Some(name) = match args[i].as_str() {
            "--curves" => Some("curves3".to_string()),
            "--curves2" => Some("curves2".to_string()),
            "--curves1" => Some("curves1".to_string()),
            _ => value(&mut i, "--lap"),
        } {
            // The lap is built once, on first use: say which it is before anything asks.
            if !minecart_gen::yard::use_lap(&name) {
                eprintln!("no lap named {name}; the laps are:");
                for e in minecart_gen::yard::LAPS {
                    eprintln!("  {:<10} {}", e.name, e.about);
                }
                std::process::exit(2);
            }
            opts.yard = true;
        } else if let Some(v) = value(&mut i, "--station") {
            // The lap is built once, on first use: say where it begins before anything asks.
            if let Ok(no) = v.parse::<usize>() {
                minecart_gen::yard::start_at_station(no);
            }
            opts.yard = true;
        } else if args[i] == "--no-terrain" {
            opts.no_terrain = true;
        } else if args[i] == "--show-tube" {
            opts.show_tube = true;
        } else if let Some(v) = value(&mut i, "--terrain-ahead") {
            opts.terrain_ahead = v.parse().ok();
        } else if let Some(v) = value(&mut i, "--cell") {
            opts.cell = v.parse().ok();
        } else if let Some(v) = value(&mut i, "--cull-beyond") {
            opts.cull_beyond = v.parse().ok();
        } else if let Some(v) = value(&mut i, "--rebase-at") {
            opts.rebase_at = v.parse().ok();
        } else if let Some(v) = value(&mut i, "--roll-mode") {
            use minecart_sim::RollMode;
            opts.roll_mode = match v.to_lowercase().as_str() {
                "physical" => Some(RollMode::Physical),
                "assisted" => Some(RollMode::Assisted),
                "kinematic" => Some(RollMode::Kinematic),
                _ => {
                    eprintln!("unknown roll mode: {v}");
                    None
                }
            };
        } else {
            eprintln!("unknown argument: {}", args[i]);
        }
        i += 1;
    }
    opts.endless = !opts.yard && !opts.old_mine;
    // (It has its own rock.)
    opts.no_terrain |= opts.endless;
    opts
}

/// A fresh random seed (launch without `--seed`, and "New seed" on the score card).
pub fn random_seed() -> u64 {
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

/// Extra SDL-style gamepad mappings (one per line), produced by `cargo run --example padmap`.
/// Loaded into `SDL_GAMECONTROLLERCONFIG` before Bevy builds gilrs, which reads that variable.
/// Next to the checkout in a dev build, next to the exe when shipped (`paths::root`).
fn load_gamepad_mappings() {
    let file = paths::gamepad_mappings();
    let Ok(text) = std::fs::read_to_string(&file) else {
        return;
    };
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    if lines.is_empty() {
        return;
    }
    let mut value = std::env::var("SDL_GAMECONTROLLERCONFIG").unwrap_or_default();
    for line in &lines {
        if !value.is_empty() {
            value.push('\n');
        }
        value.push_str(line);
    }
    // Edition 2021: setting an env var is safe here, before any other thread exists.
    std::env::set_var("SDL_GAMECONTROLLERCONFIG", value);
    eprintln!(
        "loaded {} gamepad mapping(s) from {}",
        lines.len(),
        file.display()
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cli = parse_cli(&args);
    // The yard is the same on every launch: its rock's roughness comes from seed 1 unless a
    // seed is given.
    let seed = cli
        .seed
        .unwrap_or_else(|| if cli.yard { 1 } else { random_seed() });
    if cli.choose_ways && cli.mine.is_none() {
        eprintln!("--choose-ways goes with --mine one or --mine two");
        std::process::exit(2);
    }
    // (Before anything asks for the lap: it lays its own.)
    use plugins::place::Place;
    let mine = (cli.mine.as_deref()).map(|name| Place::mine(name, cli.choose_ways));
    let named = |name| Place::named(name, cli.seed, cli.over.as_deref());
    let place = mine.or_else(|| cli.place.as_deref().map(named));
    let place = place.map(|place| {
        place.unwrap_or_else(|why| {
            eprintln!("{why}");
            std::process::exit(2);
        })
    });
    let place = place.or(cli.endless.then(Place::endless));
    let pace = cli.pace.unwrap_or(match place {
        // (The endless mine is ridden as the game is; the others are there to be looked at.)
        Some(_) if !cli.endless => plugins::place::PACE,
        _ => 1.0,
    });
    let mut plan = if cli.yard {
        minecart_gen::track::PlanParams::lap()
    } else {
        minecart_gen::track::PlanParams::default()
    };
    // (The mine brings its own hollows.)
    plan.space.enabled &= !cli.endless;
    load_gamepad_mappings();
    // (R5 performance pass: `PbrPlugin { use_gpu_instance_buffer_builder: false }` was tried to
    // cut per-frame GPU uploads; on this Metal/AMD machine it rendered nothing at all, so the
    // PBR plugin stays at Bevy's defaults. See notes/rounds/R5.md.)
    let mut app = App::new();
    if let Some(mut place) = place {
        if let Some(choosing) = place.choosing.take() {
            app.insert_resource(plugins::place::Choices::Known(Box::new(choosing)));
        }
        app.insert_resource(place);
    }
    app.insert_resource(plugins::world::Pace(pace))
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: match (cli.mine.as_ref().or(cli.place.as_ref()), cli.yard) {
                            _ if cli.old_mine => "Minecart (the old mine)".into(),
                            (Some(_), _) => "Minecart (a place of the mine)".into(),
                            (None, true) => "Minecart (test yard)".into(),
                            (None, false) => "Minecart".into(),
                        },
                        visible: !cli.hidden,
                        resolution: cli
                            .window
                            .map(|(w, h)| bevy::window::WindowResolution::new(w, h))
                            .unwrap_or_default(),
                        // The remembered display mode (or a flag's) from the first frame on.
                        mode: plugins::display::DisplayMode::load(&cli).kind.first_mode(),
                        // Vsync is applied from `GraphicsSettings` at startup.
                        ..default()
                    }),
                    ..default()
                })
                .set(bevy::log::LogPlugin {
                    // Every log line also goes to the tester notes' session log (game.log).
                    custom_layer: plugins::tester_notes::log_layer,
                    ..default()
                }),
        )
        // Keep updating when the window is unfocused, so scripted runs launched from a
        // terminal (never focused) behave like a focused game. Note: a *locked* screen still
        // throttles the app and blanks screenshots; see notes/TESTING.md §6.
        .insert_resource(bevy::winit::WinitSettings {
            focused_mode: bevy::winit::UpdateMode::Continuous,
            unfocused_mode: bevy::winit::UpdateMode::Continuous,
        })
        .insert_resource(RunSeed(seed))
        .insert_resource(plugins::track::PlanSettings(plan))
        .insert_resource(Time::<Fixed>::from_hz(
            cli.fixed_hz.unwrap_or(plugins::FIXED_HZ),
        ))
        .insert_resource(cli.clone())
        // Cap the fixed-step catch-up after a slow frame: with 120 Hz steps a 100 ms frame
        // would otherwise run 12 steps and stay slow. 50 ms = at most 6 steps per frame; the
        // sim dilates briefly instead.
        .insert_resource(Time::<Virtual>::from_max_delta(
            std::time::Duration::from_millis(50),
        ))
        .add_plugins(plugins::GamePlugins);
    if cli.steady {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1.0 / 60.0),
        ));
    }
    app.run();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn started(args: &str) -> CliOptions {
        let args: Vec<String> = args.split_whitespace().map(str::to_string).collect();
        parse_cli(&args)
    }

    /// User, 2026-12-30: "make the new mine the one players get."
    #[test]
    fn started_plain_it_is_the_endless_mine() {
        for args in ["", "--endless", "--seed 18", "--endless --seed 18"] {
            let cli = started(args);
            assert!(cli.endless && cli.no_terrain && !cli.old_mine, "{args}");
        }
        assert_eq!(started("--seed 18").seed, Some(18));
        for args in ["--old-mine", "--yard", "--place cave", "--mine one"] {
            assert!(!started(args).endless, "{args}");
        }
        assert!(!started("--old-mine").no_terrain);
        assert!(started("--old-mine --no-terrain").no_terrain);
    }
}
