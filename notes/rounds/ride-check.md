# `ride-check`: the refreshed ride version, started and ridden before the user is told

**Where it stands:** half done (2026-12-25, 19:20, pane `ride-check`, Opus 5.6): six of the nine plate spots looked at, waiting for the orchestrator's word to start games again. Keep this line true.

## Found so far (2026-12-25, 19:20; not finished)

The file holds main at 3bea9a5, the build with the mend. Metres are the display's.

| Spot | Before | Now |
|---|---|---|
| Chasm 974 m | a dark plate across both rails | **gone** |
| Shaft 580 m | two dark plates on the wall, one like a flag on a pole | the flag is gone; **a small dark splinter is still there**, beside the track and not in the way. The other dark shape is a face of the rock |
| Shaft 620 m | a spike out of the wall | **gone** |
| Shaft 1,081 m | three black bars at the tunnel's mouth | **gone** |
| Shaft 1,420 m | a loose flake beside the track | **gone**, but for a thin edge on the ground |
| Shaft 1,658 m | the black slab in the joining tunnel | **gone** |
| Cave 35, 460, 1,200 m | the same black slab | not seen looking behind; still to be looked at ahead |

- **Entries:** 2 and 3 started, rode a lap and closed. Still to start: 1 ahead, 4 to 8, 9A to 9F.
- **The lap behind, zoomed out** (cave, `--zoom 1.7 --look 1.496:0`, 87 pictures to 1,740 m): no "More than 65535 distinct" in the log, and at 1,220 m, where the world was gone before, everything is drawn.
- No game was started after the orchestrator asked for quiet at 19:17.

## What it is for

The **ride version** is the one file the user double-clicks, `X:\Games\minecart-impl-mine-1\ride.cmd`, with its own copy of the game (`target\ride\minecart.exe`). It was refreshed on 2026-12-25 with the mend for the dark plates (main at 3bea9a5). The user, when they came back to a night's work nobody had ridden as they ride: *"I don't know what all has been done"*; since then a version goes before them only after a pane other than its maker has started every entry and ridden a lap.

**The dark plates** are thin dark flat slabs that stuck out of the rock where no rock is; one stood right across the rails in the chasm. The maker checked two spots in the chasm; they are gone there. The rest is yours.

## The job: look, change no code

1. **Start every entry of the list from that very file, without a window:** `X:\Games\minecart-impl-mine-1\ride.cmd --hidden <picture options> --notes-dir <a folder of yours> < keys.txt`. The keys are the entry's number and a `Q` (`6Q`; `9FQ` for the last gravel); without the `Q` the list starts the game again without end.
2. **Ride one whole lap with the camera turned round and zoomed out** (behind the cart: `--look 1.496:0`). Search the log for "More than 65535 distinct": when the world vanished, it stood there.
3. **Every spot where a plate was seen**, metres on the display (`--shot-s` counts 20 m more): shaft 580, 620, 1,081, 1,420 and 1,658; cave about 35, perhaps 460 and 1,200; chasm 974. The ones at shaft 1,658 and cave 35 lie in the tunnels that join two places, were called a black slab, and may be another fault: say for each spot whether anything is left.
   Pictures from before the mend: `X:\Games\minecart-fresh-eyes\screenshots\fresh-eyes\r2\` (`plate-stand\view-03.png` is the chasm's plate). How they were taken: `notes/rounds/fresh-eyes.md`. `fresh-eyes` rests and answers questions (`scripts\tell.ps1 fresh-eyes`).
4. Anything else the user would object to on that lap: one line each, with the entry and the metre.

**Never while a game of the user's runs** (`Get-Process minecart*`, one without `--hidden`); they are at the PC. Never start a game with a window.

## It ends in

A page, `screenshots/ride-check/index.html` in your folder: for each plate spot, before and after side by side, and a plain line "gone" or "still there"; then the list of entries with "started" or what went wrong. Tell me (`scripts\tell.ps1 orchestrator`) when it is there; I look, then the user. Your findings go to the top of this file, and that lands.

## Read now

This file; `notes/rounds/fresh-eyes.md`; `notes/PROCESS.md`, "The orchestrator"; `notes/PROCESS-gaia.md`, "Building" and "The user plays on this machine".

## If it cannot be done

Report what you have: which entries started and which spots you saw are worth more than nothing.
