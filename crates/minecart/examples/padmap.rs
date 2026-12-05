//! Gamepad mapping wizard. Run with `cargo run --example padmap`, press what it asks for, and
//! it appends an SDL-style mapping line for your pad to `assets/gamepad_mappings.txt`, which the
//! game loads at startup (`main.rs` puts the file into `SDL_GAMECONTROLLERCONFIG` before Bevy
//! builds gilrs). Needed because gilrs' built-in database had no entry for the user's Xbox 360
//! pad on macOS (2026-12-05: `No mapping found for UUID 03000000-5e04-0000-8e02-000014010000`),
//! which left Start on D-pad up and the right trigger unmapped.
//!
//! A step is skipped after 10 s without input, so a pad lacking a control still gets a mapping.

use std::io::Write;
use std::time::{Duration, Instant};

use gilrs::{Axis, Button, EventType, Gilrs, Mapping};

const FILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/gamepad_mappings.txt"
);
const NAME: &str = "Minecart user mapping";
const STEP_TIMEOUT: Duration = Duration::from_secs(10);
const QUIET: Duration = Duration::from_millis(400);

enum Want {
    Btn(Button),
    /// A stick axis; the prompt pushes it toward the positive SDL direction (right / down).
    Axis(Axis),
    /// A trigger: a button on some pads, an axis on others.
    Trigger(Button, Axis),
}

const STEPS: &[(&str, Want)] = &[
    ("press A (bottom face button)", Want::Btn(Button::South)),
    ("press B (right face button)", Want::Btn(Button::East)),
    ("press X (left face button)", Want::Btn(Button::West)),
    ("press Y (top face button)", Want::Btn(Button::North)),
    ("press START", Want::Btn(Button::Start)),
    ("press BACK / select", Want::Btn(Button::Select)),
    ("press the guide (big X) button", Want::Btn(Button::Mode)),
    ("press LB (left bumper)", Want::Btn(Button::LeftTrigger)),
    ("press RB (right bumper)", Want::Btn(Button::RightTrigger)),
    (
        "pull LT (left trigger) all the way",
        Want::Trigger(Button::LeftTrigger2, Axis::LeftZ),
    ),
    (
        "pull RT (right trigger) all the way",
        Want::Trigger(Button::RightTrigger2, Axis::RightZ),
    ),
    ("click the LEFT stick", Want::Btn(Button::LeftThumb)),
    ("click the RIGHT stick", Want::Btn(Button::RightThumb)),
    ("press D-pad UP", Want::Btn(Button::DPadUp)),
    ("press D-pad DOWN", Want::Btn(Button::DPadDown)),
    ("press D-pad LEFT", Want::Btn(Button::DPadLeft)),
    ("press D-pad RIGHT", Want::Btn(Button::DPadRight)),
    (
        "push the LEFT stick fully RIGHT",
        Want::Axis(Axis::LeftStickX),
    ),
    (
        "push the LEFT stick fully DOWN",
        Want::Axis(Axis::LeftStickY),
    ),
    (
        "push the RIGHT stick fully RIGHT",
        Want::Axis(Axis::RightStickX),
    ),
    (
        "push the RIGHT stick fully DOWN",
        Want::Axis(Axis::RightStickY),
    ),
];

enum Captured {
    Button(gilrs::ev::Code),
    Axis(gilrs::ev::Code, f32),
    Skipped,
}

fn drain_until_quiet(gilrs: &mut Gilrs) {
    let mut last = Instant::now();
    loop {
        while let Some(ev) = gilrs.next_event() {
            if matches!(
                ev.event,
                EventType::ButtonPressed(..) | EventType::ButtonReleased(..)
            ) {
                last = Instant::now();
            }
            if let EventType::AxisChanged(_, v, _) = ev.event {
                if v.abs() > 0.3 {
                    last = Instant::now();
                }
            }
        }
        if last.elapsed() > QUIET {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn capture(gilrs: &mut Gilrs, prompt: &str) -> Captured {
    print!("  {prompt:<40} ");
    std::io::stdout().flush().ok();
    let start = Instant::now();
    while start.elapsed() < STEP_TIMEOUT {
        while let Some(ev) = gilrs.next_event() {
            match ev.event {
                EventType::ButtonPressed(_, code) => {
                    println!("-> button {code}");
                    return Captured::Button(code);
                }
                EventType::AxisChanged(_, v, code) if v.abs() > 0.6 => {
                    println!("-> axis {code} = {v:+.2}");
                    return Captured::Axis(code, v);
                }
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    println!("-> skipped (no input in {} s)", STEP_TIMEOUT.as_secs());
    Captured::Skipped
}

fn main() {
    let mut gilrs = Gilrs::new().expect("gilrs could not start");
    let id = loop {
        if let Some((id, pad)) = gilrs.gamepads().next() {
            println!(
                "Pad: {} (os name {:?}, uuid {}, mapping source {:?})",
                pad.name(),
                pad.os_name(),
                pad.uuid()
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>(),
                pad.mapping_source()
            );
            break id;
        }
        println!("waiting for a gamepad...");
        while gilrs.next_event().is_some() {}
        std::thread::sleep(Duration::from_millis(500));
    };
    println!(
        "Each step waits {} s, then skips. Release everything between steps.\n",
        STEP_TIMEOUT.as_secs()
    );

    let mut data = Mapping::new();
    let mut trigger_axes: Vec<(Axis, &str)> = Vec::new();
    for (prompt, want) in STEPS {
        drain_until_quiet(&mut gilrs);
        match (capture(&mut gilrs, prompt), want) {
            (Captured::Skipped, _) => {}
            (Captured::Button(code), Want::Btn(b)) => {
                data.insert_btn(code, *b);
            }
            (Captured::Button(code), Want::Trigger(b, _)) => {
                data.insert_btn(code, *b);
            }
            (Captured::Axis(code, _), Want::Trigger(b, a)) => {
                // Written as `leftz:aN`, rewritten below to `lefttrigger:aN`, which gilrs turns
                // into an analog button (SDL style).
                data.insert_axis(code, *a);
                let ident = if *b == Button::LeftTrigger2 {
                    "lefttrigger"
                } else {
                    "righttrigger"
                };
                trigger_axes.push((*a, ident));
            }
            (Captured::Axis(code, v), Want::Axis(a)) => {
                data.insert_axis(code, *a);
                if v < 0.0 {
                    println!("     note: this axis reads negative in that direction; gilrs mappings cannot invert it, so the stick may be mirrored in game");
                }
            }
            (Captured::Button(_), Want::Axis(_)) => {
                println!("     that was a button; a stick axis was expected, skipped");
            }
            (Captured::Axis(..), Want::Btn(_)) => {
                println!("     that was an axis; a button was expected, skipped");
            }
        }
    }

    let mut sdl = match gilrs.set_mapping(id.into(), &data, NAME) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("could not build the mapping: {e}");
            std::process::exit(1);
        }
    };
    for (axis, ident) in trigger_axes {
        let from = match axis {
            Axis::LeftZ => "leftz:",
            _ => "rightz:",
        };
        sdl = sdl.replace(from, &format!("{ident}:"));
    }
    // Re-apply the rewritten line so the verification below uses exactly what the game will.
    if let Err(e) = gilrs.set_mapping(id.into(), &data, NAME) {
        eprintln!("re-apply failed: {e}");
    }

    println!("\nMapping line:\n{sdl}\n");
    match std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(FILE)
        .and_then(|mut f| writeln!(f, "{sdl}"))
    {
        Ok(()) => println!("appended to {FILE}"),
        Err(e) => eprintln!("could not write {FILE}: {e}"),
    }

    println!(
        "\nVerify for 20 s: press things, the mapped names print below. Ctrl-C to quit early."
    );
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(20) {
        while let Some(ev) = gilrs.next_event() {
            match ev.event {
                EventType::ButtonPressed(b, _) => println!("  button {b:?}"),
                EventType::ButtonChanged(b, v, _)
                    if matches!(b, Button::LeftTrigger2 | Button::RightTrigger2)
                        && (v == 1.0 || v == 0.0) =>
                {
                    println!("  trigger {b:?} = {v:.2}")
                }
                EventType::AxisChanged(a, v, _) if v.abs() > 0.9 => {
                    println!("  axis {a:?} = {v:+.2}")
                }
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
