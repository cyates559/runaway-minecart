//! Trace a play-test note without a window (RETRO "review-r10" item 1): replay the tester's
//! route from the session's `game.log` to the note's spot and print the standard probe.
//!
//! ```text
//! cargo run -p minecart_gen --example replay -- notes\playtest\2026-12-18_19-18-25 4
//! cargo run -p minecart_gen --example replay -- <session> 2 --derail          # the automatic "Derail 2" entry
//! cargo run -p minecart_gen --example replay -- <session> 4 --at 20350        # probe another arc length of that run
//! cargo run -p minecart_gen --example replay -- <session> 4 --pictures out    # + eight PNG views of the rock (slow in a dev build: add --release)
//! cargo run -p minecart_gen --example replay -- --seed 4 --route LSR --at 900 # no session: a seed, a route (one letter per switch), a place
//! ```
//!
//! Other switches: `--no-islands` skips the search for rock hanging in the air (a few
//! seconds), `--scan-back <m>` and `--scan-ahead <m>` set the stretch of the one-line-per-10-m
//! scan (100 m behind and 60 m ahead by default; the game keeps 120 m of track behind the cart).
//!
//! **Use `.\scripts\replay.ps1 <session> <note>`**: it runs this example on the commit the
//! session was played on (a worktree under `target\`), which is the only code that plans the
//! track the tester rode. Run directly, the replay runs **today's** generation code. The first lines say whether every switch of
//! the replay sits where the log has it; if not, the code has changed since the session and
//! the probe shows another track. An example and not a test: it takes arguments, prints to the
//! terminal, builds without Bevy in seconds, and the map tool of R10.5 can call the same
//! library (`minecart_gen::replay`).

use std::path::PathBuf;

use minecart_gen::replay::{probe, read_spot, scan, views, Replay, Spot};

fn fail(msg: &str) -> ! {
    eprintln!("replay: {msg}");
    eprintln!("usage: replay <session folder> <note number> [--derail] [--at <s>] [--pictures <dir>] [--no-islands] [--scan-back <m>] [--scan-ahead <m>]");
    eprintln!("   or: replay --seed <seed> [--route <L/S/R letters>] --at <s> [...]");
    std::process::exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut positional: Vec<&str> = Vec::new();
    let (mut derail, mut islands, mut anyway) = (false, true, false);
    let (mut at, mut seed, mut route): (Option<f64>, Option<u64>, Option<String>) =
        (None, None, None);
    let mut pictures: Option<PathBuf> = None;
    let (mut back, mut ahead) = (100.0, 60.0);
    let mut i = 0;
    let value = |i: &mut usize| -> &str {
        *i += 1;
        args.get(*i)
            .map(String::as_str)
            .unwrap_or_else(|| fail(&format!("{} needs a value", args[*i - 1])))
    };
    let number = |text: &str| -> f64 {
        text.replace(',', "")
            .parse()
            .unwrap_or_else(|_| fail(&format!("not a number: {text}")))
    };
    while i < args.len() {
        match args[i].as_str() {
            "--derail" => derail = true,
            "--no-islands" => islands = false,
            "--anyway" => anyway = true,
            "--at" => at = Some(number(value(&mut i))),
            "--scan-back" => back = number(value(&mut i)),
            "--scan-ahead" => ahead = number(value(&mut i)),
            "--seed" => {
                seed = Some(
                    value(&mut i)
                        .parse()
                        .unwrap_or_else(|_| fail("--seed takes a whole number")),
                )
            }
            "--route" => route = Some(value(&mut i).to_uppercase()),
            "--pictures" => pictures = Some(PathBuf::from(value(&mut i))),
            a if a.starts_with("--") => fail(&format!("unknown switch {a}")),
            a => positional.push(a),
        }
        i += 1;
    }

    let spot: Option<Spot> = match (positional.as_slice(), seed) {
        ([session, n], None) => {
            let n = n
                .parse()
                .unwrap_or_else(|_| fail("the note number is a whole number"));
            Some(read_spot(&PathBuf::from(session), derail, n).unwrap_or_else(|e| fail(&e)))
        }
        ([], Some(_)) => None,
        _ => fail("give a session folder and a note number, or --seed"),
    };
    let (seed, route, s) = match &spot {
        Some(sp) => {
            println!("{}: \"{}\"", sp.what, sp.text);
            println!(
                "seed {}, s = {:.1} m, {} switch(es) taken: {}",
                sp.seed,
                sp.s,
                sp.switches.len(),
                if sp.switches.is_empty() {
                    "-".to_string()
                } else {
                    sp.route()
                }
            );
            println!(
                "played on: {}",
                sp.build.as_deref().unwrap_or(
                    "a build that did not log its commit (before the build line of game.log)"
                )
            );
            (
                sp.seed,
                route.unwrap_or_else(|| sp.route()),
                at.unwrap_or(sp.s),
            )
        }
        None => (
            seed.unwrap(),
            route.unwrap_or_default(),
            at.unwrap_or_else(|| fail("--seed needs --at <s>")),
        ),
    };

    let started = std::time::Instant::now();
    let mut r = Replay::new(seed);
    let stale = "The generation code has changed since this session was played (or the log is not this run's): today's code does not plan the track the tester rode.\nReplay on the commit that was played: .\\scripts\\replay.ps1 <session> <note> does it by itself for a session whose game.log names its build (since 2026-12-19); for an older one add -Commit <hash>, picked by the session's time.";
    if pictures.is_some() {
        r.track_held = false;
        if let Err(e) = r.try_ride(&route, s - 299.0) {
            eprintln!("ROUTE CHECK FAILED: {e}.\n{stale}");
            std::process::exit(1);
        }
        r.track_held = true;
    }
    if let Err(e) = r.try_ride(&route, s + 1.0) {
        eprintln!("ROUTE CHECK FAILED: {e}.\n{stale}");
        std::process::exit(1);
    }
    println!(
        "replayed to {:.0} m in {:.1} s, {} switch(es) taken",
        r.s,
        started.elapsed().as_secs_f64(),
        r.frogs.len()
    );
    if let Some(sp) = &spot {
        // Only the switches before the probed place can be compared.
        let frogs: Vec<f64> = r.frogs.iter().copied().filter(|f| *f <= s).collect();
        let logged = Spot {
            switches: sp
                .switches
                .iter()
                .copied()
                .filter(|(f, _)| *f <= s + 1.5)
                .collect(),
            ..sp.clone()
        };
        match logged.check_frogs(&frogs) {
            Ok(n) => {
                println!("route check: all {n} switch(es) of the replay sit where the log has them")
            }
            Err(e) => {
                eprintln!("ROUTE CHECK FAILED: {e}.\n{stale}");
                if !anyway {
                    eprintln!("(--anyway prints the probe of today's track regardless)");
                    std::process::exit(1);
                }
            }
        }
    }
    println!();
    println!("== Scan, {back:.0} m behind to {ahead:.0} m ahead ==");
    print!("{}", scan(&r, s - back, s + ahead, 10.0));
    println!();
    print!("{}", probe(&r, s, islands));
    if let Some(dir) = pictures {
        match views(&r, s, &dir) {
            Ok(files) => {
                println!(
                    "\n== Pictures (grey rock, red = rock seen from behind, magenta = nothing) =="
                );
                for f in files {
                    println!("{}", f.display());
                }
            }
            Err(e) => fail(&e),
        }
    }
}
