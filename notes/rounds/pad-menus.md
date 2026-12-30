# `pad-menus`: what the controller cannot do today

**Where it stands (2026-12-29, pad-menus):** the user rode it with their Xbox 360 pad (session 2026-12-29_16-37-31: Y, the digits, hard; no errors, no F8 notes) and said *"yes, put the controller menus and the HARD plate in"* (19:05). It goes onto main with this commit. Their later wishes for the menus (one window for pause and crash, controller icons, no key names, no time control) are in `DECISIONS.md`, 2026-12-29 16:52: another job. The line for features.txt is the orchestrator's to ask.

## The user's words (2026-12-29)

Asked: should the pad get Y for "same ride again" and X for "new ride"; should easy/hard balance get a row in the pause menu; should A on the Seed row let one type a seed. *"yes to X and Y.  We should remove the tab key as the switch from easy/hard, and keep that in the menus.  Yes pressing A can let you type a seed."*

Later the same day, on two questions of this pane: *"Remember it.  We also need to brainstorm a hud indicator to show that you're in hard mode."* And: *"Add the row, yes, but if the setting was changed at all during the run your final score should always say the easiest mode you were in... this will be important later if we start actually saving scores.  If you did most of the ride in hard mode but switched to easy mode for a few seconds and then back to hard mode, your final score should reflect "easy mode""*

## For the user

To try, double-click `X:\Games\minecart-pad-menus\ride-pad.cmd`. Pictures of the menus, and three drawings of a sign for hard mode:

file:///X:/Games/minecart-pad-menus/screenshots/pad-menus/index.html

**Look for**

1. Crash, and press Y at once; crash again, wait for the score card, and press X.
2. On the card, A on the Seed row: enter a seed with the pad.
3. Set Balance to hard on the card, ride, quit, start again: it is still hard.
4. Ride on hard, switch to easy in a pause for a moment and back: the score says easy mode.
5. Tab does nothing.
6. On hard, the red plate HARD over the speed; after step 4, its outline with "counts as easy"; on the next ride the plate again.

**Chosen, 2026-12-29 16:26** (*"I like the red hard hud indicators, lets go with that"*): the red plate, built with its second look (`HardSign` in `plugins/hud.rs`; with the player HUD only, the full readout names the mode itself). It had been one of three:  1 a yellow mine sign with a tipping cart (recommended), 2 a red plate HARD, 3 the numbers in yellow. Each has a second look for a ride on hard that already counts as easy.

## What was built

The brief's table describes the download. On main the pause screen already had Y, X, the Balance row and a number pad; those are untouched.

- **Y** on the score card and during a crash; **X** on the score card. Neither while riding.
- **A on the score card's Seed row** opens the digits (`plugins/seed_entry.rs`). Past the last digit is an empty place where another begins.
- **Balance row** on the score card, under Seed. The Tab binding is gone (Tab in a note still changes its label).
- **Remembered** as `balance` in the settings file (`plugins/balance.rs`), whoever changes it, the F2 panel too; `--roll-mode` is for one run and not written down.
- **The score's mode** is `CartSim::ridden_mode`, the easiest mode of every step ridden since the restart. Saved scores should take it from there.
- Key hints: the score card (its bottom line now follows the focus), the Controls window, the full readout, the F2 panel, SPEC sections 2 and 3.

## What I chose

- On the digits **X erases** (held: one after another) **and Y rides**, as on the pause screen's number pad: a seed can have 20 digits, and a slip should not throw the picked ones away. Start rides them as well.
- **Enter on the Seed row rides at once**, as before, because the keyboard types its digits. So Enter and A differ there.
- B leaves the digits and keeps the number.
- A switch to easy and back within one pause, without riding, does not count as easy.
- "Reset tuning to defaults" on the F2 panel leaves easy or hard alone; it used to set easy.

## Checked

- Hidden rides with a scripted pad, pictures looked at: all of the above, a 20-digit seed, a start with hard remembered, Y during a crash in the endless mine, both looks of the plate (hard, easy, hard again, the same ride anew) in the game and in the endless mine. With a real pad: the user's ride, above.
- Seen and left: in a window 540 high the score card's bottom line is half cut off. At 720 it fits.

## At the landing and the release

- `tuning.rs` is changed in three small places (two texts, and the reset that keeps easy or hard); they stand beside `cart`'s changes without a conflict.
- `README.md` and the website's controls window still name Tab: they describe the download and change with the release. features.txt and plan.txt are not touched (`site/` is not this pane's).

## The job

The table "What has no pad button today" in `notes/rounds/site-controls.md` (branch `site-controls`) is what they answered:
- **Y:** same ride again, at the times R works (paused, score card, during a crash; not while riding). **X:** new ride, in the two menus only, like N.
- **Easy or hard** is chosen in a menu row (reachable by pad, mouse and keyboard); **the Tab key no longer switches it.** Whether it is remembered between starts was proposed, not asked: ask me.
- **A on the Seed row** opens the digits: left and right pick one, up and down change it, A starts, B goes back.
- Wherever the game shows the keys (menu hints, the score card), they stay true.

## Ends in

`ride-pad.cmd` in your folder, its own copy of the game, ridden hidden, and pictures of the menus. Land nothing before the user has tried it.

## Note

`site/` is not yours: the website's controls window describes the download and changes with a release.

## Read now

This file; that table; `crates/minecart/src/plugins/input.rs` and the menu code.

## If it cannot be done

`.\scripts\tell.ps1 orchestrator "<text>"`. When your memory is first summarized: say so at once, commit, write where things stand at the top of this file. The user comes first on the PC: build and run nothing while their `minecart.exe` runs.
