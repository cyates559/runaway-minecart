# `ride-check`: the refreshed ride version, started and ridden before the user is told

**Where it stands:** looked at three times (pane `ride-check`, Opus 5.6). The third time, 2026-12-26 13:44 to 14:35, the file at main df6eb50 (mixed rock, new tunnel shapes): **every entry starts, nothing is in the way or missing; a few almost black faces in the rough walls are what the user might object to.** The page is `X:/Games/minecart-ride-check/screenshots/ride-check/index.html` (on this PC only), the third look at its top. Next: `orchestrator` looks at it, then the user. Keep this line true.

## The third look (the file at main df6eb50)

- **Almost black faces in the rough walls** (stills, none in the way): cave 537 m looking behind, a niche on the right; shaft 538 m, two on the left, one beside a lamp; cave 960 m behind, two on a lit wall; chasm 1,360 m, narrow ones by the steps; cave 617 m, a few; shaft 737 m, one. The small dark triangles at cave 180 m are still there. Why they are that dark was not looked into.
- **Flicker: none found.** 28 spots (cave 10, chasm 9, shaft 9), eight pictures each, the camera 2 mm on each time; counted are pixels that change by more than 8 of 255 and are back a picture later. At most 25 of 921,600. The control, `mix100` in `minecart-detail-cost` at the user's two spots of `rock-mixed.md`: up to 633 and 151; the 12:12 file there: 1 and 14. `--views` has no shadows, so flickering shadows are not covered.
- **Rough rock behind the timber shows** where a lamp or the cart's light falls on it (cave 939 to 1,118 m behind); hardly in the dark. Blasted steps and natural arches show clearly (cave 540 to 617 m, chasm 1,317 to 1,378 m, shaft 817 to 898 m).
- **The pale sliver, cave line 3 at 141 m, is not seen from the cart.** `tunnel-land` found that the view stood inside the rock. Ridden past at a picture a metre ahead, behind, and to the left and right zoomed out: no sliver, the camera did not go into the wall. Entry 1's lap never rides line 3 (`--over 3` does).
- **Switches:** 6 and 7, each to the left and to the right, to 780 m, whole; 8 too.
- **Entries:** 1 to 8 and 9A to 9F start, go back to the list, close on Q; no error, no "More than 65535". Whole laps ahead of 1 to 5 and a lap of 1 behind, zoomed out (double pace, a picture every 20 m): nothing missing, nothing seen hanging. The shaft's slab at 609 m was not in the pictures at 600 and 620 m; not looked at from the side.
- **Not checked:** the grey start alone at the file's pace (three at once and double pace: drawn from between 20 and 98 m); stutter; two pale patches on the ground at cave 1,499 and 1,517 m behind, which look like the cart's light through timber.

## The second look (the file at main 6486735)

- **Entries:** 1 to 8 and 9A to 9F start, go back to the list, close on Q; no error in the logs. Ridden: a lap of 1 (behind), 2, 3, 4 and 5; 6 to 238 m, 7 to 382 m, 8 to 325 m; 9 past the gravel at 121 m.
- **Looking behind, zoomed out** (cave, one lap, double pace, 44 pictures): all drawn, no "More than 65535 distinct".
- **Heaps** in the three places, both mines and the obstacles. Not equally thick: some metres have few stones or none and a smooth edge (mine one about 95 to 105 m). That is how `Edge::heaps` lays them (its chance goes up and down along the track), not a bed left plain, as far as the code and the pictures tell.
- **The straight edge after a switch: not seen.** Mine one at 90 and 225 m, mine two at 255 and 369 m, the obstacles at 290 m; the file's own pace, a picture a metre, about 0.1 s apart. A change shorter than that can slip between two pictures. In the mines the log says "0 planned" at the switch: the way turned into was there already.
- **The list in `ride.cmd`** still calls 9A "as it is today"; that is the old edge, the game now has D.
- **Not done:** the grey start was not timed again, because the user began to ride at 22:31. With three games at once and double pace the shaft was still grey at 59 m, once; the first look had it alone at 1.5 to 2 s.

## The first look, 20:50 (the file held main at 3bea9a5; metres are the display's)

| Spot | Before | Now |
|---|---|---|
| Chasm 974 m | a dark plate across both rails | **gone** |
| Shaft 580 m | two dark shapes on the wall, one like a flag | the flag is gone; **a small dark splinter is still there** (583 m, right of the lamp post), not in the way. The larger shape looks like a face of the rock |
| Shaft 620 m | a spike out of the wall | **gone** |
| Shaft 1,081 m | three black bars at the tunnel's mouth | **gone** |
| Shaft 1,420 m | a loose flake beside the track | **gone**, but for a thin edge on the ground |
| Shaft 1,658 m | the black slab in the joining tunnel | **gone** |
| Cave about 35 and 460 m | the same black slab | **gone** |
| Cave 1,200 m | only suspected, no picture ahead | nothing there |

- **Entries:** 1 to 5 started and rode a whole lap; 6, 7 and 8 rode 380 m, 9A to 9F about 200 m (the six edges differ, seen at chasm 117 m). Each went back to the list, and Q closed it. In 6 and 7 the bot stayed on the ride; a second ride of each turned off (6: right at 110 m; 7: left at 275 and 389 m) and rode on to 480 m with everything drawn.
- **The lap behind, zoomed out** (cave, `--zoom 1.7 --look 1.496:0`, the file's own pace, 87 pictures to 1,740 m): no "More than 65535 distinct" in the log, and everything is drawn, at 1,220 m too.

### What the user might still object to

- Shaft 609 m, right: a broad flap of rock hangs down between two tracks and ends in the air (looked at from the side too: a slab hanging from above, not in the way).
- Cave 180 m, right: small dark triangles in a line up the wall.
- Mine two with choosing, 479 m after two left turns, top right: a block of rock that also seems to end in the air (one picture).
- Shaft 587 m, right: thin dark cracks along the wall.
- Every start: the picture is black or grey for the first 1.5 to 2 s while the cart already rolls 5 to 7 m (entries 2, 3 and 5, one game of mine at a time). `fresh-eyes`' older shaft ride began black too.

These are stills: flicker and stutter only a ride can tell.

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
