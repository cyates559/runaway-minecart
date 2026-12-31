# `release-prep`: what the next release needs in the game

**Where it stands (2026-12-30):** brief written; nothing begun. This is the part of `PLAN.md`'s `mine-8` that changes the game.

## The user's words (2026-12-30)

- *"yes, make the new mine the one players get."* The download was to stay the old mine until the new one was polished; *"I believe we're close"*.
- *"another item before we release: remove the "time runs at 100%" from the hud as well as the controls for that, they can live in a dev menu instead of being directly accessible"* (29 December: *"that would be something I'd only want to access from developer tools, it's cheating imo."*)
- *"yes, start the release pane.  The new mine is fine, it doesn't need to match the old mine."* (So nothing of the old mine that the new one lacks has to be built: no beams, open sky, climbs or runaway cart.)

## The job

1. **The new mine is the game:** started plain, the program rides it (`--endless` still accepted). The window title loses "(the new mine)". Go through what differs between the two ways of starting (seed and new ride, the score card, the pause screen, restart, `--seed`, the settings file, the tuning panel, the test yard) and say anything a player would notice. The old generator stays in the code until after the release; say how one still starts it, if it is cheap to keep that.
2. **Time speed:** the line leaves the HUD, and Z / X and LB / RB no longer change it in play. The setting moves to the F2 panel (our reading of "a dev menu"). Check what LB / RB do in the menus: that stays. Help texts and the start-up lines that name these keys go too.
3. **"Fullscreen" is lost over a restart on the Mac** (`rounds/mac-perf.md`, "A fault"): the log says `Could not find monitor for Current`. Mend it so a remembered "Fullscreen" (and `--fullscreen`) is the real one. The MacBook is away: it cannot be tried there; say how the user can tell.

## Ends in

A file to double-click (`ride-release.cmd`, its own copy of the game, started with **no** switches, as a player starts it) and a short report to the orchestrator. **Nothing lands without the user's yes.** README and SPEC go with the landing; `site/` is not yours.

## Has to stay true

The new mine rides as it does today; same seed, same mine. The tests of the old mine stay green while its code is there. Only 0BSD code.

## Whose files

Your branch `release-prep`: `crates/minecart`. `track-rules-b` is landing changes in `crates/minecart_gen` meanwhile: take main in once it has. `wall-and-floor` is paused.

## Read now

This file; `notes/rounds/mac-perf.md`, "A fault". In the code: `crates/minecart/src/main.rs` (the options and `--endless`), `plugins/hud.rs`, `plugins/display.rs`.
