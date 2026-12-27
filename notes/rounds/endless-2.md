# `endless-2`: the mine without an end, first step: no place late, all cores, a setting

**Where it stands (2026-12-26, `endless-2`, Opus 5.6):** measured and written, **waits for the user's look** at `X:\Games\minecart-endless-2\screenshots\endless-2\index.html`. No place is late any more, on a busy Gaia (closest 13 s) or on the MacBook with the game at 720p beside it (closest 9 s). On main: only the quicker drawing and looking round (f15db822d). The rest is on the branch `endless-2` (Gaia only): all threads on the nearest place, breaking off, the cores setting, the measuring programs, and `mine-5`'s two commits. Open: the default of the setting (below).

# What came out

## What was built (on the branch `endless-2`, nothing on main)

- **All threads on the nearest place** (`gen/hands.rs`, `Crew`): what falls into rows (`par_rows`) is laid open to every thread of the crew, and whoever has nothing nearer to do lends a hand. What one place cannot use goes to the next. `ahead::Digger` works with it; together they never take more of the processor than there are threads. A place comes out the same whoever does which part (tests in `hands.rs` and `tests/ahead.rs`).
- **Broken off:** a place nobody can come to any more is given up between two rows of its work.
- **The rock is drawn in a third to a half of the time, the very same faces** (`rock/far.rs`): the mixed rock had made tunnel ground nearly twice as dear (3.7 to 7.1 s of one thread), because a whole chunk of 26 m was asked for one small block, once a size. Now block by block, and an edge that is cut is worked out once, not five times.
- **Looking round takes two thirds of the time, the very same result** (`rock/sight.rs`): the grid of 31 MB is packed, a bit a corner.
- Both hold for the game as it is, too: the wait before a ride is shorter: `--place` cave 7.4 to 5.7 s, chasm 9.0 to 7.6, shaft 10.5 to 8.3, `--mine` some 2 s less. **On main by themselves (f15db822d, the user: yes)**, equal by marks over every face and all that is seen (`start_cost` prints them).
- **The cores setting:** `cores = all` or a number in the settings file (`notes/settings.txt` beside the game, where the zoom and the display stand), `--cores <n|all>` for one run (`plugins/digging.rs`). The threads that dig have the lowest priority of all on the PC, so the game's own go first. No menu line yet. The game itself digs nothing ahead yet; the setting is used by `--dig-beside <mine>`, which digs places on and on beside a ride, to measure.

## A place's cost now

Seconds of one thread with twelve places made side by side on a quiet Gaia, the mean over 72 places of 14 mines (`ahead_times.in`, `MIXED`; `ahead_cost`):

| Kind (how many) | Lines | Rock | Faces | Looks | Worst: rock, faces and looks |
|---|---|---|---|---|---|
| Shaft (6) | 0.7 | 16.9 | 10.0 | 11.2 | 55 |
| Cavern (31) | 0.6 | 16.7 | 10.2 | 15.2 | 70 |
| Tunnels (16) | 0.5 | 7.8 | 8.8 | 7.8 | 33 |
| Chasm (19) | 1.7 | 16.9 | 10.9 | 14.6 | 69 |

- **What the mixed rock did**, before the quicker drawing: the faces of a cavern cheaper (11.0 to 8.5 s of one thread), of tunnel ground nearly twice as dear (3.7 to 7.1); the looks unchanged. The rough tunnels then made the digging dearer too (seven places: rock 23.7 to 29.6 s, faces 41 to 56, looks 51 to 57).
- **All twelve threads on one place, quiet:** a chasm 5.7 s, two caverns 7.0 and 9.0 s, faces and looks included (not the track's meshes, see "Is a place late?"). The heaviest took 51 s on one thread, 16 on four. 8 to 11 % of the work cannot be shared.

## Is a place late?

**No place was late, on Gaia or on the MacBook.** Rides of ten minutes and 12 km, no picture, by the clock on the wall (`ahead_ride --minutes 10 --shown 1 --wall 1`), seconds a place was ready before the cart:

| Ride | Threads | Beside it | Places | Least | Middle | Start |
|---|---|---|---|---|---|---|
| Gaia, mine 1 | 12 | mine 2's ride, builds, tests | 17 | 28 | 52 | 22 s |
| Gaia, mine 2 | 12 | mine 1's ride, builds, tests | 21 | 29 | 52 | 18 s |
| Gaia, mine 1 | 10 | nothing; in the last 3 minutes another pane's whole build and tests | 17 | 13 | 53 | 13 s |
| Gaia, mine 2 | 10 | a game (the user's, I think) | 21 | 32 | 53 | 13 s |
| MacBook, mine 1 | 14 | nothing | 17 | 29 | 53 | 27 s |
| MacBook, mine 2 | 14 | the game at 720p; something else for four minutes | 21 | 9 | 40 | 16 s |
| MacBook, mine 1, hot | 14 | the game at 720p | 17 | 29 | 44 | 22 s |

**Corrected 2026-12-26, afternoon: I had called this "everything needed to show a place", and it is not.** The rides make the rock, its faces and the looks; the game also builds the meshes of rails, ties, timber, gravel and lamps for every stretch (`draw_track` in `plugins/place.rs`) and turns the faces into its own meshes. None of that is in the rides, the cost tables, the reckoning or the seconds of `start_cost`. (Timed since, in `mine-5`: the track's shapes are 0.4 s of about 42 s of one thread for a place; with everything made, none was late on Gaia by the clock.) Each place was also drawn alone: at a door the rock of both sides has to be drawn together (`Joined` does), and looks go through the door.

Before (`endless`): 4 of 38 late on a busy Gaia, by up to 14 s.

Reckoned over 100 mines, 5 minutes each, 929 places (`ahead_reckon --times mixed --only crew --own 0.1`), late / closest in seconds (below 0: too late) / the start, middle and worst. "Slow": each thread takes so many times as long as Gaia's.

| Threads | Gaia | 2 times as slow | 3 times | 4 times |
|---|---|---|---|---|
| 4 | none / 2 / 16, 48 | 26 % | 76 % | 88 % |
| 6 | none / 12 / 12, 33 | 1.5 % / -12 / 23, 64 | 32 % | 68 % |
| 8 | none / 17 / 10, 26 | 0.1 % / -2 / 20, 50 | 6.1 % / -20 / 28, 74 | 35 % |
| 10 | none / 17 / 8, 20 | none / 3 / 17, 40 | 0.6 % / -13 / 24, 60 | 13 % |
| 12 | none / 17 / 8, 18 | none / 6 / 16, 34 | 0.2 % / -8 / 22, 50 | 4.3 % / -22 / 30, 67 |
| 16 | none / 17 / 7, 14 | none / 11 / 13, 28 | 0.2 % / -2 / 20, 42 | 0.4 % / -15 / 26, 56 |

(Two threads: 21 % late on Gaia.) So the halved showing (job 4) is not needed on Gaia.

## The MacBook

16-inch of 2019, i9-9880H, 8 cores and 16 threads, on the cable. The game (dev build) hidden, 1280 x 720 pixels (`--window 640x360`: sizes on a Mac are in points; checked on a picture), cave, bot. A hidden window does not wait for the screen, so it draws all it can and heats more than play would. Average (slowest 1 in 100), the middle of nine stretches of ten seconds, hot, the processor held at 52 to 64 %: no digging 119 (89), digging without a pause on 14 threads 87 (53), on all 16 78 (30). **Beside the ride of mine 1, ten minutes: 107 (70) in the middle, the worst ten seconds 86 (53), no frame over 35 ms.** Beside the ride of mine 2: some 95 (57), but only 24 to 70 in its first four minutes, when something else kept the machine busy (load up to 95; Spotlight's workers were started, the trackpad was touched at 14:20; not found out).

- **Waking it:** `ssh carsen@10.0.0.209 true` wakes it only half (`DarkWake` in `pmset -g log`): it sleeps again in spite of `caffeinate -i`, and the processor is held at 20 %. `caffeinate -u -t 3` wakes it fully (the screen goes on), `caffeinate -s -i -t 7200` holds it. Start long work with `nohup`: the connection may drop.
- The digging threads had the class "utility" there, as in the game (`taskpolicy -c utility`).

## What the digging does to the frames

Game hidden, 4K, vsync off, `--place cave --bot --pace 1`, `--dig-beside 3` digging without a pause, dev build, nothing else running (runs during which another pane's game or build started were thrown away). The busiest ten seconds (from 21 s), average and the slowest 1 in 100, two rides each: no digging 218 (132), 212 (125); ten threads 209 (120), 209 (122); twelve 202 (80), 196 (79). No frame over 30 ms in any of them. **Two threads left free cost the digging nothing that counts and keep the frames.** Suggested default: all but two, with `all` to be had in the setting; the user decides.

## For the round `mine-5`: the endless mine in the game

To decide (the user):
- **The default of the cores setting: all, or all but two?** They said "all my cores ... if that makes sense and is feasible". Measured: all but two is as good for the digging and much better for the slowest frames, on both machines. My advice: all but two, `all` to be had in the setting. In the code the default is still all: one line in `plugins/digging.rs` (`most`).
- What the rider sees when the wait before a ride is on (8 to 20 s here, up to about 30 on the MacBook), and what the game does in the worst case, should a place be late after all (waiting is the net; how it looks is open).
- The line in the settings menu, with the menus' own round.

To build:
- The ride of the game over `Ahead` in place of the fixed lap: `Ahead::new(.., reach, crew)` with `Crew::new(digging::hands(cli), digging::stand_back)`; faces and looks are made by the same crew (`Digger::also`, `faces`, `sights`).
- **Handing a finished place to the graphics card in small helpings, and letting go of the ones behind.** Nothing here measures that; it is where a hitch can still come from. Measure on the MacBook at 720p with a window.
- Looks through a door into the next place: `sights` here looks at one place by itself and ends at the door.
- The collision blocks of a place (`Blocks`), choosing at every switch, the map, seeds.

## A switch a hair from a joint (NOT for main without a word from the user)

`mine-5`'s commits also carry `JOINT_NEAR` and `snapped` in `mine/net.rs`: a switch that lies less than 1 mm from the joint of two pieces of track is put onto the joint. What for: tracks are laid to a fraction of a millimetre, and a switch meant for the end of a bend could lie 0.3 mm inside it; the net then refused the whole place ("joins another in a bend", mine 23, place 1,5,10, dug with few tries). It moves such a switch by less than a millimetre, in any place that has one, so nobody can see it; but it does change places. The endless mine needs it, or a ride can end at a refused place. Two tests hold it (`tests/ahead.rs`, the two "a hair inside a bend").

## Not known, not done

- The game with an endless mine; whether a new place hitches as it comes on the screen.
- The memory on the MacBook (`ahead_ride` reads it only on Windows; on Gaia the rides held 200 to 1,300 MB).
- An Apple chip. A PC with fewer than four cores: reckoned, two threads are not enough (1 place in 5 late).
- The whole gate has not been run on this branch, only on the part that landed. Run and green: the lint of everything; the tests of `hands`, the rock, `ahead`, `net`, `mine_ride`, `place_lap`, `plates`; the setting's own.

# The brief

## The user's words (all in `notes/DECISIONS.md`, 2026-12-25 and 26)

- *"we are still building an endless world that can be built/streamed as you ride, right?"*
- A late place: *"I want to optimize the game as much as possible so it never ever happens and if these optimizations aren't possible then we should discuss"*. The game waiting is only the net.
- *"fresh, and dig the place again for the dead door"* (the mend is on main, 1f60939).
- The wait before a ride: about 40 s at worst (10 in the middle, as reckoned for all threads together).
- The measure: *"lets try the macbook in 720p and see what it can do. if it can't do that lets chat. if it can run endlessly then I think we're good right?"*
- Threads: *"I'd like to use all the processor cores/threads available to a given PC and be able to change the max number of cores in settings, that way if I want to play but still have a core free I can, but the default could be 'use all my cores' if that makes sense and is feasible?"* Answered: feasible; to settle when built: whether "all" leaves out what the game itself needs for its frames (my suggestion to them: the default leaves those, the setting goes up to truly all; theirs to decide when they see it).
- The order they chose: wait for the mixed rock (on main since 77f68f1), **then time the showing again, then all threads together on the nearest place, then the showing in half the time if still needed**, then the MacBook.

## What is there

`notes/rounds/endless.md`, whole: what was measured (digging is 27 % of a place's work, the faces 32 %, the looks of `rock/sight.rs` 40 %), the tables, "What would bring it to never", "For the round `mine-5`", "Not known". The measuring programs are on your branch. `git show impl-mine-5:notes/rounds/mine-5.md` for the round's older notes and "My choices, to say no to".

## The job, on your branch; no code lands without my word

1. **Take main in** (the mixed rock: one size of drawn rock in place of three; gravel C; soon the tunnel shapes, see below) and **time a place's work again**, by kind of place, quiet and busy as `endless` did. Say what the mixed rock made of the faces and the looks.
2. **All spare threads on the nearest place** (`ahead::Digger`, `par_rows`), and breaking off what nobody can come to any more. Then the rides by the clock again (ten minutes, both mines, quiet and busy) and the reckoning over 100 mines: how many late, least time to spare.
3. **The number of threads:** by default all the cores the PC has; one number caps it (a setting in the game's settings and a switch on the command line; where the settings live, look at how the game keeps its others; the settings menu itself is a later round, so a file and a switch are enough, say which). Measure what "truly all" does to the frames of a running game against "all but two", on Gaia, on a quiet PC (ask me for the quiet minutes): that is the fact the user needs for the default.
4. **If a place is still late on a busy Gaia:** the showing in half the time, as `endless` reckoned it; say what it takes before building a large change.
5. **The start:** what the wait before a ride is now, middle and worst.
6. **The MacBook** (Cronus, `carsen@10.0.0.172`, SSH from Gaia works; it is on and unlocked; 2019 16-inch, i9, it gets hot and macOS then holds the processor at a third to a half): when 1 to 3 hold on Gaia, ask me; I ask the user. The test is theirs: the mine without an end ridden at 1280x720 with no place late. Whether that needs the endless mine in the game with a window (the round `mine-5` proper) or can be answered first by the hidden rides by the clock there, say which and what each would tell.

## It ends in

A page for the user, `screenshots/endless-2/index.html` in your folder: five plain lines first (is a place ever late now; what was built; what the cores setting does; what the start takes; what is not known), one small table, the strip of time if it helps. "A place" is a piece of mine with doors to the next. Your findings at the top of this file; what the round `mine-5` still has to decide and build (the endless mine in the game itself, with a window). A report to me (`scripts\tell.ps1 orchestrator`).

## Others

- **`tunnel-land` lands the tunnel shapes on main today** (`rock/pass.rs`, `mine/dress.rs`, `rock.rs`: rough walls cost a little more rock): take main in again after it, and time again if the cost moved.
- `camera-bends` rides hidden today. One build of the game at a time (`notes/PROCESS-gaia.md`, "Building"); long measuring runs at low priority; **nothing while the user rides** unless it is at low priority and you have told me; look for their game. Do not count frames or seconds while another pane builds.
- `endless` and `impl-mine-5` rest: short questions only. On your branch the test `a_dead_door_is_dug_again` is there twice (`tests/net.rs` on main, `tests/ahead.rs` on the branch): drop the second. `mine-5`'s commits also put a switch that lies a hair from a joint onto the joint, in any place: that changes places a rider sees, the user has not been asked; keep it off main and tell me what it is for.

## Read now

This file; `notes/rounds/endless.md`; `notes/PROCESS.md` ("The orchestrator", "A round"); `notes/PROCESS-gaia.md` ("Building").

## If it cannot be done

If all threads together and the halved showing still leave a place late on a busy Gaia, stop there: the user said that is when we talk. Bring the numbers and what else could be done.
