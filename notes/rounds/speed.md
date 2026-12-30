# `speed`: a shorter wait, no late place, 60 on the MacBook

**Where it stands (2026-12-29, 19:55, `speed`):** steps 1 and 2 are **on main** (the shorter wait a6a5fd90c, the late places' mend beda0b998, on the user's yes: *"The macbook fixes can go in as well"*), and main's game with both, the dead ends and the controller menus is behind the file to double-click, `X:\Games\minecart-speed\ride-endless.cmd`. **The user has not ridden it yet.** Way back: `target/keep/ride-a6a5fd90c.exe` over `target/ride/endless/minecart.exe`. **Step 3 (60 on the MacBook): reached in the two mines ridden, with a change that alters nothing to see (`speed-b`, 2026-12-29); it means carrying a changed graphics library, which is the user's to decide. Not landed: "Step 3: what costs the pictures" at the end.** My folder on the MacBook (`~/Documents/minecart-speed`, built libraries) stays for it and is to be deleted at the end. Keep this paragraph true.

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

## Step 1: the proof of the shorter wait (`speed`, 2026-12-27, 22:07 to 22:24)

From `ride-endless.cmd`, hidden, 3840x2160, pictures not capped, no other pane's program in any look:

| Mine | Ride | Wait | Late | Nearest a place came | Pictures a second: mean, least 10 s | Memory at most |
|---|---|---|---|---|---|---|
| 11348424088564981510 (the user's) | 7.8 km, 415 s, then the wreck lay there | 25.8 s (38.6 before the mend) | none | 476 m, 28 s before the cart | 220, 163 | 3.2 GB |
| 16494096567986432328 (with the late places) | 4.2 km | 9.1 s | none | 554 m, 28 s | 237, 184 | 2.9 GB |
| the user's, begun again from the menu at 20 s and after a wreck at 60 s | | 25.8, then 0.1 and 0.1 s | none | 498 m | 217, 195 | 2.8 GB |

- No error in any. **Begun again in the game itself** had never been tried with the mend: it is there at once, both ways.
- **The new test was seen to fail** with the farther places asked for again (15 places dug instead of 2).
- **Not from this change, but seen:** the bot ran into fallen rocks at 7,755.7 m of the user's mine (22 m/s), and about 6 s after that wreck one picture took 1.3 s. The mend does nothing once a ride has begun. The second wreck (made by `--crash-at`) had no such picture.

## Step 2: why a place comes late (`speed`, 2026-12-27, 21:20 to 21:35)

**Measured** with `same-curves-b`'s recorder (which counts the processor's work, not the clock; a copy with it is in `target/keep/zz`, not in git): three places dug by themselves, seconds of one thread.

| | (3, 0, 6) at 3.6 km | (3, 1, 10) at 5.9 km | mine 1's chasm (0, 2, 5) |
|---|---|---|---|
| All of it | 84 | 58 | 43 |
| Finding out what is seen from where (`rock/sight.rs`) | **29** | **20** | **16** |
| Drawing the rock (`rock/far.rs`) | 13 | 12 | 14 |
| How often it is dug over | 5 times | 3 times | once |
| What can only be done by one thread | 4 | 3 | 1 |

- **Not a want of threads that can share it:** by itself 14 threads could do the place at 3.6 km in about 12 s of this PC's time. On the MacBook it had 4.3 of 14 threads on average for 69 s: nearer places, and places to the other side of a switch, came first or were being dug beside it.
- **A third of a place's work is only for speed of drawing:** the looks that find out what need not be drawn. A place can be ridden without them.

**Tried (branch `speed-late`, not landed):** a place is there as soon as its rock and track are made; the looks come after it as work of less hurry (after the rock of places up to 500 m farther off). Until they are done all of that place is drawn. The mine is the same: nothing that is dug or drawn is touched. A ride still begins only when the first place has been looked at. To be measured on the MacBook: late or not, and what a place costs in pictures a second while it has not been looked at.

### The mend ridden on Gaia with few threads (23:30 to 23:47)

Quiet, hidden, 3840x2160, not capped, `--cores 4` (10 is usual), 250 s each in mine 16494096567986432328, by turns: without, with, with, without.

| | Without | With the mend |
|---|---|---|
| Wait before the ride | 12.9, 12.8 s | 9.0, 9.0 s |
| (3, 0, 6), late on the MacBook: there | 291, 276 m before (15.0, 14.2 s) | 508, 511 m (25.9, 26.1 s) |
| Late | none | none |
| Pictures a second: mean, least 10 s | 250, 188 and 251, 192 | 252, 188 and 252, 187 |
| Places dug on the way | 16, 16 | 21, 21 |

- **Every place looked at was so at least 268 m before the cart came to it,** so none of them was ever ridden with all of it drawn. Of those whose looks were not logged, the ride ended or the cart turned off first; not traced one by one.
- **What this does not show:** nothing came late without the mend either, so that a late place is cured has not been seen. This PC with 4 threads is still quicker than the hot MacBook, and what a place costs there while all of it is drawn is not known.
- A side effect: the wait gets shorter again, by 4 s here.
- Tools: `target/keep/tools/window-late.ps1`, `quietride-of.ps1`, `places.py` (not in git).

### The mend on the MacBook (2026-12-28, 14:08 to 14:54)

Window of 1280x720 real pixels, 14 threads to dig, in this order: sB1, lB1, lB2, sB2, sU1, lU1, l11, s11. `s` is main with the shorter wait, `l` that with the mend. The margin is how far off a place was when it was there, the least of the ride.

| Log | Mine | Seconds | Wait | Late | Least margin | Pictures a second: mean, least 10 s | Held at, mean |
|---|---|---|---|---|---|---|---|
| sB1 (the first, still cool) | 16494096567986432328 | 420 | 14.8 s | none | 377 m, 19 s | 56.7, 50 | 70 % |
| sB2 | the same | 420 | 11.8 s | **0.1 s** at 5.9 km | 148 m, 7 s | 53.3, 42 | 55 % |
| lB1 | the same | 420 | 8.1 s | none | 637 m, 32 s | 54.7, 46 | 61 % |
| lB2 | the same | 420 | 8.7 s | none | 524 m, 27 s | 53.8, 43 | 57 % |
| sU1 | 11348424088564981510 (the user's) | 270 | 40.9 s | none | 392 m, 22 s | 54.2, 42 | 58 % |
| lU1 | the same | 270 | 37.1 s | none | 497 m, 29 s | 53.3, 41 | 58 % |
| s11 | 1 | 240 | 4.9 s | **0.2 s** at 4.1 km | 144 m, 8 s | 52.5, 42 | 53 % |
| l11 | 1 | 240 | 4.6 s | none | 305 m, 16 s | 51.2, 40 | 54 % |

- **The late place at 3.6 km, (3, 0, 6):** there 377 and 170 m before the cart without the mend, 637 and 524 with it; the one at 5.9 km, (3, 1, 10): 461 and 148, now 692 and 578.
- **Mine 1 was late too** without the mend, at another place, (1, -1, 5). With it that place is the nearest thing of all eight: 16 s.
- **Pictures a second:** with the mend about 1 fewer in three of the four pairs, half a one more in the fourth. The rides differ by as much through heat alone, so whether the mend costs any is open. No place was come to before it had been looked round in (137 m off at the nearest), so drawing all of one is not the reason.
- The wait is 4 s shorter in the user's mine: 37 instead of 41.
- **What this does not show:** other mines, and rides longer than seven minutes.

## The new game behind the ride file (2026-12-29, 19:38 to 19:52)

Built from beda0b998, hidden, 3840x2160, not capped, the user's mine (11348424088564981510):

| Ride | Wait | Late | Nearest a place came | Pictures a second: mean, least 10 s | Memory at most |
|---|---|---|---|---|---|
| 6.5 km, 352 s, quiet | 22.6 s (25.8 without the late places' mend) | none | 576 m, 34 s before the cart (476 m, 28 s) | 229, 164 | 3.0 GB |
| begun again from the menu at 15 s and after a wreck at 40 s, another pane's program beside part of it | 25.3, then 0.1 and 0.1 s | none | | 192, 177 | 2.4 GB |

- No error in either. `ride-endless.cmd` itself was then started once, hidden, 40 s in mine 1: ready after 3.0 s.
- The long ride was to last 380 s; a game that was not hidden started on this PC at 19:48, and mine stopped at once.
- **Trap:** `quietride-of.ps1 -More` takes its text as it is. With quotes of its own round it the game gets one long word and ignores it without saying so: my first restart test tested nothing, seen only because its log had no `restart:`.

## Step 3: the handoff (2026-12-29, 20:55, `speed`, memory summarized)

**The order (orchestrator, 20:49):** 60 pictures a second on the MacBook at 720p. Work and build on the MacBook, kept awake with `caffeinate` while you work, none left behind; on this PC only through the scripts that wait their turn. Report what costs the pictures before anything looks different; a change of look is the user's to choose. Land nothing without their word.

**Done so far: only looking.** Nothing built, ridden or changed there for this step.

- **The machine, 20:50:** `carsen@10.0.0.172`, unlocked, on the charger, 98 %, processor not held back, nothing of ours running. The game uses the AMD Radeon Pro 5500M (4 GB), not the Intel chip.
- **Our folder there:** `~/Documents/minecart-speed`; `bin/l` has the late places' mend, `bin/s` has not. Both are of 27 December, before the dead ends and the controller menus: build main anew before measuring.
- **From the logs of 28 December** (`target/keep/mac-<name>.txt`, not in git), pictures a second in each stretch: mostly 50 to 60, the lowest 43 in `lB2`, 41 in `lU1`, 40 in `l11`. Many stretches stand at exactly 60, so those rides look capped: use `--no-vsync` to see the room there is.
- **In the few slow pictures I read** (`lB2`, 10 to 44 ms) the game's own work (`main world`) was 4 to 8 ms. The rest is the drawing, on the processor or on the graphics chip: **not told apart yet.** That is the first thing to find out.
- **Older numbers** (`detail-cost.md`, another state of the game, some of them one ride on a hot machine): fewer pixels helped most; edge smoothing and the headlight's shadow cost something; the lamps were not measured then.
- **Switches the game has for it:** `--no-shadow`, `--no-lamps`, `--msaa 0|2|4|8`, `--no-vsync`, `--window WxH`, `--shadow-range`. All of these but `--no-vsync` and the window change the look: to measure with, not to keep.
- **To check first:** the help text says Retina doubles `--window`, so 1280x720 may be drawn as 2560x1440. See what size was really drawn.
- **Heat** alone changed the rides by about as much as the mend did: ride by turns, and look at `pmset -g therm`.
- **Tools** (`target/keep/tools`, not in git, only in this folder): `macbuild.sh`, `macride.sh`, `macrides-late.sh`, `macmargin.sh`. Closing this pane's folder deletes them: copy them first.

## Step 3: what costs the pictures (2026-12-29, from 20:51, `speed-b`)

Measured on the MacBook, unlocked and on the charger, window of 1280x720 real pixels (drawn so: the log says it), mine 16494096567986432328, pictures not capped. New in the game for it, on this branch only: `--costs` (what each picture costs the game, the drawing thread and the graphics chip) and `--by-turns <s>` (parts of the picture off and on again every so many seconds of the same ride, so that heat and place are alike). The chip cannot be asked for single parts there: Metal on AMD has no such clock.

- **The drawing thread is what a picture waits for, and most of its work has nothing to do with the look.** One ride of 75 s by turns, development build, milliseconds a picture:

| | A picture | Drawing thread | Chip |
|---|---|---|---|
| As it is | 11.4 | 10.4 | 9.7 |
| No headlight shadow | 9.5 | 8.4 | 7.9 |
| No lamps | 11.1 | 10.0 | 9.3 |
| Edges not smoothed | 13.2 (few pictures, not to be trusted) | 12.3 | 10.7 |
| Edges half smoothed | 11.4 | 10.4 | 9.7 |
| A quarter of the pixels | 10.6 | 9.7 | 8.9 |
| Nothing of the mine drawn | 10.0 | **8.9** | 4.7 |

- **Where it goes** (the Mac's `sample`, 6 s): making and freeing small buffers. Every small write to the graphics card makes a new one, a call into the kernel each time. R5 found the same in December (`R5.md`, "42 GPU buffer allocations and frees every frame", a floor of 4 ms on the chip too); nobody took it away.
- **All MacBook numbers so far are of the development build.** The download is a release build, without the checks that cost some of this (`msg_send_check`: every call to Metal is looked up and verified). Not measured yet when this was written.
- **Digging** holds 11 threads for the whole ride (4,700 thread-seconds in 420 s), and with it the processor's heat. On the cool machine, 2 threads instead of 14 changed little (prepare 3.5 ms instead of 3.7).
- **The change (built and measured on the MacBook only, 2026-12-29):** the graphics library (`wgpu-core` 30.0.2) keeps its small buffers and writes them again, on the Mac only; Windows and Linux go on as before. 70 lines, `notes/rounds/speed-wgpu-core.patch`, built with `target/keep/tools/macpatched.sh` (not in git). **Nothing looks different** (a picture from the same spot of each build), no error of the library.

### The numbers (2026-12-29, 21:13 to 21:44)

Release builds of 9577f319 with `--costs`, 1280x720 real pixels. "As it is" is what the download would be.

Cool machine, not capped, seconds 11 to 21 of the ride, mine 16494096567986432328, one ride each: development build 111 pictures a second, as it is 127 (112 on a hotter machine), with the change 185. A picture 7.6 ms, with the change 5.1; "prepare" 3.4 and 1.4; the chip 6.9 and 4.0.

Capped at 60, as the user plays, what is after the first minute:

| Ride, in this order | Seconds | Mean | Least 10 s | Stretches at 60 | Pictures over 30 ms (whole ride) | Processor held at |
|---|---|---|---|---|---|---|
| 1, mine 16494096567986432328, as it is (battery still charging) | 300 | 58.1 | 54 | 7 of 24 | 357 | 62 to 79 % after the first minute |
| 2, the same, with the change | 300 | 60.0 | 59 | 23 of 24 | 26 | 100 % |
| 3, the user's 11348424088564981510, with the change | 270 | 59.9 | 59 | 17 of 18 | 15 | 100 % |
| 4, the same, as it is (battery full) | 270 | 59.2 | 55 | 13 of 18 | 227 | 64 to 100 % |
| 28 December, development build, both mines | 270, 420 | 53.5 to 54.5 | 43 to 46 | | | 57 to 61 % (means) |

| 5, as ride 1, but the window a player gets by default (2560x1440 real pixels), with the change | 100 | 60 | 60 | 4 of 4 | 4 | 54 to 75 % |
| 6, the same, as it is | 100 | 55 | 52 | 0 of 4 | 107 | 52 to 58 % |

- **At four times the pixels** (rides 5 and 6, seconds 80 to 90) the chip has 11 to 12 of the 16.7 ms to do with the change, 15 to 18 without. That is where a heavier spot would show first.
- **Two steps:** the build the download is made of gives 4 to 5 pictures a second more than the development build all earlier numbers are of; the change does the rest.
- **Charging makes heat too:** ride 4 was held back less than ride 1. So the first two rides show the change larger than it is; rides 3 and 4 are the fairer pair, and there it rode first.
- Nothing came late in any of the four; the digging was as early with the change as without (48 and 49 s before the cart in rides 1 and 2, 33.7 and 33.5 in 3 and 4).
- **What this does not show:** other mines, rides longer than five minutes, a battery that charges with the change in an unlucky mine, and any other Mac.
- **What carrying it means:** a copy of the library in the repository (2.1 MB, its own licences MIT and Apache 2.0) and one line in `Cargo.toml`; every folder and the shared libraries compile once anew; at every change of Bevy the 70 lines are to be put in again or dropped. Or a fork on GitHub instead of the copy. Offering it to the library's makers is a third thing, the user's to decide. The question is the user's; nothing is landed.
