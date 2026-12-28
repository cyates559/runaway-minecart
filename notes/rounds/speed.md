# `speed`: a shorter wait, no late place, 60 on the MacBook

**Where it stands (2026-12-27, 21:25, `speed`):** the shorter wait is on branch `speed` (f184aea, 0fc211f put on today's main), its code read, nothing found wrong; the tests `ahead` and `endless` pass, and its new test fails when the farther places are asked for again. The proof ride is at 22:07 to 22:27 (`target/keep/tools/window2207.ps1`), then the whole gate and the landing. Step 2: begun by reading; the MacBook's screen is locked, so no rides there yet. Keep this paragraph true.

## The user's words and decisions

- A late place must never happen in play. The wait before a ride: about 40 s at worst. The MacBook at 720p is the measure; *"the goal is 60fps"* (a goal).
- 2026-12-27 21:03, through the dialog: **yes, add the shorter wait** (only the first 600 m dug before the ride; told: on the MacBook their mine waits 40-41 s where it waited 55, the margin in the first minute falls to 21 s from 47, nothing came late from it). **Yes, start a speed pane**, which lands that first, then the late places, then 60.

## The job, in this order

1. **Land the shorter wait** (0fc211f, branch `same-curves`; its `notes/rounds/same-curves.md`, "The mend", opens with ten points). Read the diff first: its maker worked on a summarized memory. A hidden proof ride on quiet Gaia before it lands.
2. **The late places** on the MacBook in mine 16494096567986432328: (3,0,6) at 3.6 km (up to 1.5 s) and (3,1,10) at 5.9 km (0.6 s). The tables: the end of `notes/rounds/mine-5.md`. The MacBook runs hot and is held at 52 to 60 %.
3. **60 pictures a second on the MacBook** (now 50 to 54, least ten seconds 36 to 47): first say where the time goes and what it would cost in looks; anything that changes how the mine looks or rides is the user's to decide.

## Ends in

The first step: a file the user double-clicks (`ride-endless.cmd` in your folder, its own copy of the game), and a line to me that it is ready. Steps 2 and 3: numbers from the MacBook, before and after, in plain words.

## What has to stay true

The mine from a seed stays the same in every digit, on every machine (say first if that cannot hold). `rounds/W-requirements.md`. Generation free of Bevy.

## Whose files

`mine/net.rs`, `mine/lines/road.rs` and what lays hazards belong to `mine-obstacles-d`; how a big room's track is routed belongs to `wall-and-floor`. **If you need them, tell me first.** The PC is shared: ask me for a quiet window before a proof ride. The user comes first: start nothing while their `minecart.exe` runs.

## Machines

The MacBook (Cronus): `carsen@10.0.0.172`, repo `~/Documents/minecart`; it sleeps when idle: `ssh carsen@10.0.0.209 true`, then `caffeinate -u -t 3`, and `caffeinate -s -i <command>` for the work; leave none behind. A locked screen only the user can unlock. Leave their checkout as you find it.

## Read now

This file; "The mend" on branch `same-curves`; the end of `notes/rounds/mine-5.md`.

## If it cannot be done

`.\scripts\tell.ps1 orchestrator "<text>"`. When your memory is first summarized: say so at once, come to a clean point, write where things stand at the top of this file, commit; a fresh pane goes on.
