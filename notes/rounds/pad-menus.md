# `pad-menus`: what the controller cannot do today

**Where it stands (2026-12-29, orchestrator):** briefed, starting (Opus 5.6, high effort). Keep this paragraph true.

## The user's words (2026-12-29)

Asked: should the pad get Y for "same ride again" and X for "new ride"; should easy/hard balance get a row in the pause menu; should A on the Seed row let one type a seed. *"yes to X and Y.  We should remove the tab key as the switch from easy/hard, and keep that in the menus.  Yes pressing A can let you type a seed."*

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
