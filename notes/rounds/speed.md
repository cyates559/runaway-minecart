# `speed`: a shorter wait, no late place, 60 on the MacBook

**Where it stands (2026-12-29, 19:55, `speed`):** steps 1 and 2 are **on main** (the shorter wait a6a5fd90c, the late places' mend beda0b998, on the user's yes: *"The macbook fixes can go in as well"*), and main's game with both, the dead ends and the controller menus is behind the file to double-click, `X:\Games\minecart-speed\ride-endless.cmd`. **The user has not ridden it yet.** Way back: `target/keep/ride-a6a5fd90c.exe` over `target/ride/endless/minecart.exe`. **Step 3 (60 on the MacBook): reached in the two mines ridden, with a change that alters nothing to see (`speed-b`, 2026-12-29).** It lies in the graphics library: our public fork `cyates559/wgpu`, branch `minecart-30.0.2`, named in the root `Cargo.toml` (user, 2026-12-30: the fork under the library's own licences; only 0BSD code in this repository, so none of the library's and no patch file). **Landed by `speed-c` on 2026-12-30; what was checked, before and after: "Step 3: landing the fork" at the end.** The user's ride file still has the game from before it. The measurements are in "Step 3: what costs the pictures". Our folder on the MacBook is deleted. Keep this paragraph true.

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

Measured on the MacBook, unlocked and on the charger, window of 1280x720 real pixels (drawn so: the log says it), mine 16494096567986432328, pictures not capped. New in the game for it, on the local branch `speed-costs`, not on main and not asked about yet: `--costs` (what each picture costs the game, the drawing thread and the graphics chip) and `--by-turns <s>` (parts of the picture off and on again every so many seconds of the same ride, so that heat and place are alike). The chip cannot be asked for single parts there: Metal on AMD has no such clock.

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
- **The change (measured on the MacBook, 2026-12-29):** the graphics library (wgpu 30.0.2) keeps its small buffers and writes them again, on the Mac only; Windows and Linux go on as before. Some 70 lines, in our fork (`CHANGED.md` there says which). **Nothing looks different** (a picture from the same spot of each build), no error of the library.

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
- **What carrying it means:** the root `Cargo.toml` names the fork at one fixed commit and says how to drop it; the test `crates/minecart/tests/library.rs` fails if a build does not use it (cargo itself only warns). At a new Bevy before the library's makers have mended it (issue 9123 there), the fork needs a branch of the version that Bevy asks for. The first build of a clone fetches the fork's whole history from GitHub. Nothing was opened or said at the makers' own repository.

## Step 3: the hand-off for landing the fork (`speed-b`, 2026-12-30)

**The orders** (orchestrator, 2026-12-30; the user's words in `DECISIONS.md`, 11:07, 11:09 and 11:14): the changed `wgpu` lives in a public fork under its own licences, marked as changed; no pull request, no comment, nothing opened at gfx-rs. Our repository only names it, at a fixed commit: none of its code and no patch file here or in the history, our own words only. Full gate, a picture on Windows, check that the release build and CI take the fork, then land. Clean the folder on the MacBook after. No `site/` change.

**Done**

- **The fork is public:** `https://github.com/cyates559/wgpu`, branch `minecart-30.0.2`, commit `78d1be245edf7ec33abed4cd4374dd924383f708`: the original's tag `v30.0.2` (`2b38d994`) and one commit of ours, with `CHANGED.md`, a line at the top of the README and of both changed files. `wgpu-core/src` at that tag is the same as the package on crates.io. Nothing was opened at gfx-rs.
- **Our side:** `[patch.crates-io]` in the root `Cargo.toml` (`wgpu` and `wgpu-types`; the other eight packages come with them), `Cargo.lock`, the test `crates/minecart/tests/library.rs`, a sentence at SPEC's version pin. It is the commit "The game draws with our fork of wgpu" on the local branch `speed`; if that commit is not there, the same files lie changed in `X:\Games\minecart-speed`.
- **The patch file is out of the history to be landed:** it had been committed on the local branches only, never pushed; `speed` and `speed-costs` were rewritten without it. No branch, here or on the remotes, holds it. The old commits (a29ebb68, f7fd9133) are still among this PC's loose objects: do not bring them back.
- **Release build on the MacBook with the fork:** `cargo build --release --locked -p minecart` from an export of our files, 10 min 41 s, no error; its log shows six packages compiled from the fork. That binary has not been run. (The rides in the table above were with the same change put into the crates.io package.)

**The libraries are published** (`scripts\shared-libs.ps1 -Publish`, 11:30, 13 min): the other folders take the fork's finished libraries instead of compiling them. Until this lands, a new folder made from main compiles the graphics library and Bevy above it itself.

**Left, in this order**

1. The full gate. It has not run with the fork, and neither has the new test.
2. A picture on Windows from a hidden ride, looked at. `target/keep/tools/quietride-of.ps1` shows the options; nothing while the user rides.
3. Land: `speed` stood on a4bc25a7, main has moved since. `push.ps1 -Land` takes the whole branch: these notes and the fork, not the measuring switches.
4. After landing: a clean build from main on the MacBook, and CI on GitHub green. `ci.yml` (Windows) builds the game, so the new test speaks there. The release builds (`package.ps1`, `package-macos.sh`, `package-linux.sh`) run plain `cargo build --release` from the root and so should take the fork; seen only in the MacBook build above. **No build for an Apple processor or for Linux has been made with it.**
5. The folder `~/Documents/minecart-speed` on the MacBook (about 9 GB, all ours: source copies, builds, logs). Its scripts are in `target/keep/tools`; copy `logs/` first if wanted. The user's own checkout `~/Documents/minecart` stays. At the last try (about 11:30) the MacBook did not answer; nothing of ours was left running there on purpose, but that could not be checked.

**Good to know**

- `--costs` and `--by-turns` (our own code, to measure with) are on the local branch `speed-costs`. The orchestrator was told of them on 2026-12-30; no answer about them yet.
- `target/keep` (the tools, the changed copy of the library, earlier builds) is only in this folder and goes with the worktree when the pane is closed.
- `ride-endless.cmd` is the user's file to double-click: not tracked, leave it.

## Step 3: landing the fork (`speed-c`, 2026-12-30)

- **The full gate with the fork: green** (11:32 to 11:45), the new test among it.
- **On Windows nothing changed.** Two hidden rides after each other in the user's mine (11348424088564981510), 3840x2160, not capped, 61 s ridden each, no other pane's program beside them:

| | Wait | Pictures a second: mean, least 10 s | Late | Errors | Memory at most |
|---|---|---|---|---|---|
| With the fork (today's main and this branch) | 22.6 s | 228, 201 | none | none | 3.0 GB |
| The game behind the ride file (beda0b998) | 22.3 s | 228, 201 | none | none | 2.7 GB |

- The pictures at 200 m, looked at side by side: the same place, light and track. The game's file names the fork's folder, so it was really built from it. The rides are too short to say anything about the difference in memory.
- **Landed:** f17895a25, 12:01, on zeus and github; the full gate ran again for it, green.
- **A clean build from main on the MacBook** (f17895a25, an empty build folder, `--release --locked`, both processors in one command): 17 min, no error, no warning; its log shows eight packages compiled from the fork. So the fork builds for an Apple processor too; **on one it has never been run**, and no Linux release build has been made with it.
- **That Intel build ridden once on the MacBook,** hidden (its screen was locked), 41 s in mine 1, not capped: no error of the library, 143 to 188 pictures a second. One stop of 1.0 s, 6 s into the ride, at the moment of the first picture taken; the ride before it had stood still for 72 s because the MacBook went to sleep. Not looked into.
- **Trap: a hidden ride's pictures on the locked MacBook are black, with the change and without it** (the build without it gave the same black file). So the landed build's picture there has not been seen; the picture of 2026-12-29, with the same change, was.
- **Trap: the MacBook goes to sleep between two commands** even with the charger in. `caffeinate -i` has to run before the work starts, not with it.
- **The folder on the MacBook is deleted** (it held only our copies, builds and logs), nothing of ours runs there, the user's checkout was not touched. Kept, in `X:\Games\minecart-speed\target\keep` (not in git, goes with the worktree): all its logs (`macbook-logs`), two source copies and the first changed library (`macbook-src`). The measuring scripts are committed on the local branch `speed-costs` (`scripts/measure`), beside `--costs`, which they need.
- **CI on GitHub: green** for f17895a25 (all three jobs). The Windows tests took 56 min; whole runs earlier that day took 24 to 38. Likely the fork's libraries compiled for the first time there; whether the next runs are quicker has not been looked at.
