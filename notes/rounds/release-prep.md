# `release-prep`: what the next release needs in the game

**Where it stands (2026-12-30, 19:55):** **v0.6.0 is released** (tag on ac5ea944): the gate and CI green, all three downloads up, the website live. Left: the user's look at it on the MacBook ("The release", at the end). This was the part of `PLAN.md`'s `mine-8` that changes the game, and the release.

## 2026-12-30 17:17: the user's yes to the release (read this first)

*"I'm leaving soon and I may not have access to this computer.  Don't assume I will be back.  If everything passes you can release and I'll check the release on my macbook later.  I may get a chance to test locally here before I leave so make sure that is ready also if possible."*

This replaces "Nothing lands without the user's yes" below, and "site/ is not yours" for the release's own changes. In this order:

1. **First, the file for them to test here** (`ride-release.cmd`, no switches, its own copy of the game), as early as can be: your jobs as far as they are done, with `track-rules` in it if it merges cleanly. Start it `--hidden` once and report to the orchestrator with its path and what is not in it yet. Never swap the copy while the game runs. Heavy builds and test runs wait while the user rides.
2. Finish the jobs. Land after `track-rules-b` has landed (the orchestrator says when).
3. **The release** (`notes/PROCESS-release.md`, "A release is a tag"): the next version, README, the website's controls window (it may name Tab, Z / X, LB / RB), features.txt ("Built, coming in the next release" to WORKING NOW) and plan.txt with `notes/PLAN.md`. Only when the whole gate and CI are green, then the tag; then see that all three downloads are up and the site deployed. Unpack the Windows zip from the release and start it once. If something does not pass and you cannot mend it safely, do not tag: report it.
4. Say what nobody has tried (the Mac app, an Apple processor, the Fullscreen mend), in words the user can check on the MacBook.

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

**Website line approved (user):** "Screen resolution: draw the ride with fewer pixels while staying fullscreen". It goes into WORKING NOW with the release.

## What was built (2026-12-30)

1. **Started plain, the game is the endless mine**; `--endless` is still taken and changes nothing. The old mine: `--old-mine` (its window says so). `--no-terrain` only does something with it. The laps, `--place` and `--mine` are as they were.
2. **Time speed:** no line on the HUD, no keys and no pad buttons in a ride. It is on the F2 panel, Ride, Speed, the last line, 20 to 100 %; not in *Copy tuning*, and *Load my last copy* leaves it alone. LB and RB in the pause screen (Tools, next window) and RB while the camera flies are as before.
3. **"Fullscreen" over a restart:** no monitor is known when the window is made, so Bevy made it the windowed kind, by its code on every system and not only on the Mac. The window now begins as Fullscreen windowed on purpose and becomes the real one after 2 s, while the mine is dug, by the same step as the pause menu's (`plugins/display.rs`).

**What a player notices beside that**
- The wait at the start, "Digging mine ...", also after a new ride.
- A seed from v0.5.0 gives another mine.
- No runaway cart, beams, open sky or climbs (the user: it need not match the old mine).

**How to tell the real Fullscreen on the MacBook:** choose Fullscreen, quit, start again. About two seconds in, over "Digging mine", the screen fades to black and back. Without the mend nothing happens there. The log (`notes/playtest/<session>/game.log`) says `the window is now: Fullscreen`.

**Not tried by anybody:** that change on any real screen; it is tested only as far as the game asks the window for it.

**Found:** the player readmes named `--help`, which does not exist (the line is gone); README named Tab for easy or hard, which left the ride on 29 December.

## The release (2026-12-30)

- **Checked:** the Windows zip of the release was unpacked and started hidden with nothing of ours: it calls itself "0.6.0, release v0.6.0 exactly", began after 11.4 s, rode, paused, and saved a note beside itself. The landed build on a quiet PC: began after 8.7 s, 1 km, no picture over 24 ms, no place late. The live page is the released one.
- **Only looked at, never started:** the Mac app (0.6.0, for Intel and Apple processors) and the Linux build.
- **The user left no play-test notes in this folder** before the release; whether they rode `ride-release.cmd` is not known here.
- GitHub had no free Mac: the job was cancelled after 15 minutes unstarted (`PROCESS-release.md`, "A release is a tag"). The second try worked; from tag to downloads it took 71 minutes.

**For the user on the MacBook**
1. The app opens (System Settings, Privacy & Security, Open Anyway, as before) and "Digging mine ..." gives way to the ride.
2. Fullscreen over a restart: "How to tell the real Fullscreen on the MacBook", above.
3. Whether it stays smooth, with "Screen resolution" at 100 % and lower.
4. If something is wrong: F8, and the folder `~/Library/Application Support/Runaway Minecart/notes/playtest`.
