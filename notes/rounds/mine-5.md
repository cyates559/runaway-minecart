# `mine-5`: the endless mine in the game

**Where it stands (2026-12-27, 04:00, `endless-3`).** On main: the endless mine, the mends of the night (`a765a4552`, `10bc8144f`) and the chasm that was late on the MacBook (`02a84fe84`, landed 03:01 with `3a28bf707`; whole gate green, the 13 marks alike on Windows, Linux and Apple). **`ride-endless.cmd` starts the game of `3a28bf707` since 03:54 and is ready for the user**: ridden hidden on a quiet PC first, no place late ("The ride file of 03:54", at the end). Nothing is being built. Open, all the user's: their ride and word; how to meet a buffer stop less suddenly (item 4); on the MacBook with a window 60 frames are not held (54 to 56), and the wait in mine 16494096567986432328 is 49 to 52 s, over their 40. Not to be chased without their word.

**Now (2026-12-27, 16:15, `endless-4`): the joined game is built and proven on quiet Gaia ("the joined game proven") and in `ride-endless.cmd` since 16:11. To go back: `target/keep/ride-3a28bf7.exe` over `target/ride/endless/minecart.exe`. Left: the MacBook and the marks.** **Step 3 of `into-the-game` (the proof of the joined game, the swap, the MacBook): everything a fresh pane needs is in the last section, "For whoever takes step 3".** The tie undersides are on main since (`9489b3a`, `tie-undersides.md`), not in the ride file.

**To ride it hidden again:** `target/keep/tools/quietride.ps1 -At "<time>" -Seed <seed> -Secs <s> -Out <name>` (waits until no other pane's program runs, logs what else is busy and the game's priority, stops ours if the user starts a game), then `sum.sh <the newest log in notes/playtest>`. The ride file must be called by its whole path. **The bot goes straight on where nobody chooses, and straight on can be a closed lane:** look for `DERAILED` in the log before counting the minutes. In mine 1424597614309102006 it hits a buffer stop at 3909 m, after 210 s; in mine 1 it rides on.

Traps: `ride-endless.cmd` is not in git on purpose. `target/keep/ride-4593b5f.exe` is the game the user rode before. `target/keep/ride-10bc814.exe` is the one the file started until 03:54 on 2026-12-27: to go back, copy it over `target/ride/endless/minecart.exe`. Never a game without `--hidden`; the user's own ride stops everything of ours at once.

**Before that (18:00):** steps 1, 2, 3 and 5 are built on the branch `endless-2` and ridden hidden (`--endless`); nothing is on main yet. The whole gate was green at 17:57 with `tunnel-land`'s mend under it; a note says where in the mine it was written since then. The file the user starts is `X:\Games\minecart-endless-2\ride-endless.cmd` (not in git; its own copy of the game in `target\ride\endless`). The orchestrator said at 18:36: land, then build that file again from main; the MacBook may be used (own folder, nothing left behind); zeus only after the user's answer, which it is asking for. Left: the landing, the marks on Linux and an Apple processor (step 4), the MacBook with a window at 720p, a fresh pane that rides the file first. What was found is in "Built and measured" at the end.

## The user's words (all in `notes/DECISIONS.md`, 2026-12-26 from 12:55 on)

- *"I'd still rather just be able to test the endless world with all the decisions we've made up to today (whenever that's ready, I'm patient)"*
- *"yes, build the endless mine into the game, opus high. The next thing I want to test is that along with the new camera and anything else that's ready that I haven't tested."*
- *"the runaway cart when you stand still can be dropped for now. I want to test the whole round otherwise."*
- After a crash: *"the way the menu works in the release now is fine. You have the option to retry or start a new mine after a crash"*
- Which mine: *"we have the ability to choose a seed, if I want to replay I can play the same seed..."*
- The starting points: *"My only requirement was that there "theoretically" be an infinite number of starting points to go with the infinite world, and that for now the player only uses one/the default starting point. The other starting points don't have to work the same way as the actual player starting point for now, I just want the door open for massive multiplayer at some point."*
- Standing: a late place must never happen in play; the start about 40 s at worst; the measure is the MacBook at 720p; 60 frames there is the goal.

They picture this test as the game itself with the endless new mine in it (its menu, its seed), not as one more test lap. That reading is mine.

## Decided for it (dialog, 2026-12-26 about 15:20)

- Cores that dig by default: **all but two**; `all` stays in the settings file.
- **The switch a hair from a joint may land** (`JOINT_NEAR`, `snapped`).
- **The wait before a ride and a late place: plain for now.** The wait as today; a late place makes the ride stand still until it is there, and the log says so. The look is the user's, after they have ridden.

## The job, in this order; each step lands when green, by my word

1. **Your correction first:** time the shapes of rails, ties, timber, gravel and lamps, put them into the crew's work, ride by the clock again. If a place is late then, stop and tell me.
2. **The endless ride** (your path b to g of 15:12 in my tell file): the cart over the endless net, every switch works; places come to the graphics card a little each frame and go behind; the door (rock on both sides as one, the next place seen through it; all of the next place near a door is fine for now); wreck, both cameras and notes ask the place the cart is in; the net for a late place; a driver over many mines; a hidden ten-minute ride with the frames counted.
3. **The game's own menu holds in it:** the seed picks the mine (`--seed`, the score card's Seed row, the pause screen's seed line); "Retry seed" starts the same mine again without a new wait; "New seed" really digs another mine (today the number changes and the mine stays: `menus.rs` about 496 to 543, `main.rs` about 415; `--mine` knows only "one" and "two").
4. **The same mine from one seed on every machine and by every way to a spot**, checked by a fingerprint (PLAN, `mine-5`). The MacBook with a window at 720p before the round is called done.
5. **The start of the mine, as in the release** (user, 15:50): *"I want the cart to essentially start stopped or almost stopped, but on a hill so it starts up quickly.. that's the current release"*. The released game: a standing start, a short straight, then an opening drop (SPEC section 2 and 16). What must hold besides is their sentence above: the default start is one of endlessly many in theory; the others need not work. Nothing side by side is required. They are open to more elaborate starting pieces later; build none.

**Out:** the runaway cart; obstacles other than what the new mine has today (jump gaps); the menu line for the cores; a nicer wait; the map.

**The choices must be there** (user, 15:50: *"I do want the choices to be there to get the real feel of the game"*): every switch the mine has can be taken, dead ends too. **A dead end gets the released game's buffer stop, drawn** (*"the existing buffer stops are fine for now"*; hazard_dress.rs about 356, 	rack.rs about 2728): never an invisible stop. The new obstacles of the round obstacles are not wanted in this test.

## It ends in

One thing the user starts by double-click: the game with the endless new mine, the two cameras, the quicker start and the mended tunnel walls if they are on main by then, at 0.6 speed with X for faster like the other rides (your choice; theirs to say no to). Before they are told: a fresh pane rides it from that very file (skill `orchestrator`, "Before the user rides or looks"). Tell me what is new in it and what is still wrong with it.

## What has to stay true

- The rides of the list (`ride.cmd` entries 1 to 9F) and the released game's old mine start and ride as before; `place_lap`, `mine_ride`, `plates`, `ahead`, `net`, `hands` and the whole gate green at each landing.
- A place comes out the same whoever digs which part (your tests in `hands.rs`, `tests/ahead.rs`).
- Generation and simulation stay free of Bevy (SPEC section 14).

## Others, and whose files

- `tunnel-land` mends almost black faces in the rough tunnel walls (the rock's faces where tunnels are blasted): ask it through me before you change those files. No other pane builds now.
- `X:\Games\minecart-impl-mine-1` holds the user's ride file: touch nothing there.
- Your questions and reports go into my tell file. Land early and often; you share the usage limit with every pane.

## Read now

This file; your own `notes/rounds/endless-2.md`; PLAN, `mine-5`; `notes/rounds/mine-4.md` (switches, retry in `--mine`).

## If it cannot be done

Say which step, what you tried and what you saw, in my tell file, and go on with the next step that does not hang on it.

## Built and measured (`endless-2`, 2026-12-26)

**Where things are.** `minecart_gen`: `mine/start.rs` (the way in on a hill, as in the release: 26 m at 4 degrees down, a drop at 15 degrees, 25 m), `mine/endless.rs` (`Endless`: the mine of a seed, dug ahead, with the ways of the cart; free of Bevy), `mine/ahead.rs` (`also`: what the game makes of a place on the digging threads; `keep`: the places a ride begins in are never let go). Game: `plugins/endless.rs` (what a place is to the game, bringing it up a little each picture, the doors, the wait, the net for a late place), `--endless` in `main.rs`. Tests: `tests/endless.rs`, `mine/start.rs`, `rock/far.rs`.

**The track's shapes** cost 0.4 s of about 42 s of one thread for a place (22 places). They were not the danger I feared.

**By the clock, everything made that the game draws**, ten minutes each, alone on Gaia, ten threads: mine 1, 17 places, none late, closest 28 s before the cart; mine 2, 21 places, none late, closest 31 s.

**In the game one place was late** (mine 1, chasm (0, 2, 5), 0.6 s; 4K without a cap on the pictures): it takes ten threads 20 s, its neighbours 4 to 7, and drawing takes its share of the processor. Reckoned over 20 mines with one place in 17 three times as dear (`ahead_reckon --only far`): digging rock from 1200 m ahead the closest was 2 s, from 1500 m 17 s, from farther no more. So `Reach` is now 1500 m for rock, 2100 for lines. On a PC with six threads that are half as quick, 7 % would be late with such places, whatever the reach.

**Stutters, found one after the other:** the rock round the cart put together anew (90 ms: the tracks' points are shared now), the chunks at a door brought up all at once (100 ms: a little each picture now), a place freed (up to 257 ms, and all threads wait for the memory: a thread of its own and another memory library, `mimalloc`; now 4 ms).

**Mind:**
- Two rides side by side starve each other; ride one at a time to learn whether a place is late.
- `--endless` rides uncapped with `--no-vsync`: harder on the digging than play is.
- Dead ends come only with tracks side by side. To see one: `--endless --seed 157 --choose R` (262 m), `--seed 44 --choose L`, `--seed 51 --choose R`.
- The buffer stop is drawn wherever a lane is closed, so in `--mine one` and `two` as well, where it was invisible before.
- The marks for step 4 (**all 13 are new since the gravel mend**, so Linux has to be compared again too): `cargo test -p minecart_gen --test same_rock -- --ignored --nocapture`, on each machine, and compare (`mine-chores.md` has the way to zeus). Windows' are made; no other machine's yet.
- Ten minutes in the game after the mends (mine 1, 4K, no cap): 11.8 km, none late, no frame over 0.06 s, memory up to 3.4 GB.

## The user's first ride (2026-12-26, 18:54 to 19:03)

Mine 16494096567986432328, `notes/playtest/2026-12-26_19-03-28` and `notes/playtest/endless-64896353.log` in this checkout. 8.9 km in 7 min 37 s, 23 switches, ended at the buffer stop of a closed lane. No place late, no error, about 144 frames a second. What they say of it is in `DECISIONS.md` (19:15). They paused twice, about 24 s at 2085 m and 42 s at 6374 m; the digging ran out of work within the pauses (it goes no further than 1500 m ahead), and between and after them no new place came nearer than 798 m before it was ready.

What the log shows, to be mended:

- **The buffer stop comes out of nowhere** (the user: "maybe the LOD optimizations made it invisible for a bit"): so it is. `place.rs` joins its body to the stretch's full wood, which is drawn within `FULL` (26 m) only; the mesh for afar (`from_afar`) has no stop in it, so beyond that there is just the lantern's glass. They had turned onto that track 39 m before the stop. **Mended:** the stop is in the far mesh too (picture: `screenshots/endless-2/buffer-stop.png`, from the switch and from 99 m, before and after).
- **The buffer stop is drawn but not solid:** the wreck goes through it (place -3,0,13, line 0 at 316 m). The released game's wreck gets the stop's colliders from `derail.rs` `spawn_environment`; in the new mine it had 0 static colliders. `--mine one/two` draws the stops in the same way: look there too. **Mended:** `spawn_environment` makes the stops of the ridden track solid in a place. (A stop on another lane beside the wreck is still only drawn.)
- **The wait was 43.9 s** (the bar is about 40): three big places lie within the first 600 m that have to be dug before the start (rock done after 14, 31, 37 and 44 s).
- **Memory: 5.9 GB in RAM** in a crowded part (13 places made at once), 5.8 at the end; it did not come down again. The 3.4 GB measured before was mine 1 only. Too much for a PC with 8 GB.
- **Four long frames in 7.5 min:** 56, 54, 77 and 64 ms, each while a new place is brought up, three of them within a second and a half after a switch. The game's own work in them was 7 to 9 ms: the rest is not explained yet (perhaps handing the meshes to the graphics card).

- **Memory, what holds it (in work, not on `main`):** three quarters of a made place were its meshes waiting to go to the graphics card, and while a place is made, all its rock's faces at once. Now the meshes wait packed (`packed.rs`, lossless), and a place's rock and track are drawn, packed and let go piece by piece (`drawn_by`). After that a finished place keeps the corners of its rock only where they differ (`rock/kept.rs`; before, a grid of 31.5 MB a place). The same hidden 200 s in the user's first mine: at most 4.7 GB before all this, 4.1 packed, 3.4 piece by piece, 3.3 with the corners; usually 3.1 before, 2.5 now. The faces are the same and the digging is as quick (each timed three times, turn about). By that share the user's 6.3 GB would be about 4.5: reckoned, not ridden. (An earlier version of this line said "3.2 before the second step, 2.4 after": wrong, that ride was disturbed.)

## The user's second and third ride (2026-12-26, 20:11 to 20:38)

`notes/playtest/2026-12-26_20-20-42` and `notes/playtest/endless-216515540.log`, the same build as the first (`4593b5f`).

- Mine 11514462982503980445: paused at the start until 20:17:46, then 3.1 km in 2 min 54 s, 9 switches, tipped over in a bend with the stick held left for a second. A build and a hidden game of `endless-2` ran beside the digging before the ride (its guard only noticed rides that start later; mended), so its wait, 38.6 s, says nothing.
- "Same ride again" was ready in 0.1 s; after a few seconds they took a new ride.
- **Mine 1424597614309102006: 19.0 km in 15 min 41 s, 47 switches, 97 places, none late, no error.** They closed the game themselves. Ready after 23.7 s. The nearest a place came while riding: ready 716 m ahead of the cart (about 34 s). 138 to 144 frames a second, slowest 1 in 100 78 to 98; one frame over 0.05 s in the riding (0.054), two (0.074, 0.093) on leaving the third note. Memory up to 6.3 GB, 7.7 for a moment while the game stood frozen for a note and five places were made at once.

Their three F8 notes, in their words:

1. **"floating gravel"** (13.0 km; place -1,2,18, line 0 at 93 m, near a joining track): the bed of gravel hangs in the air, open space between it and the brown floor. **Mended on the branch, see below.** `--place -1,2,18 --seed 1424597614309102006 --views @-92.71:-1728.13:536.39:-96.47:-1729.48:536.60`
2. **"one long boy"** (15.0 km; place -2,1,20, line 1 at 448 m): one thin post, well over 20 m tall by eye, beside the track, holds up one end of a bridge high above. Joke or fault: to be asked. `--place -2,1,20 --views @-284.40:-2023.04:341.06:-315.39:-1993.11:330.33`
3. **"this is what I mean about the rock supports being a bit excessive."** (19.0 km; place -1,2,26): tracks on top of walls and ridges of rock as tall as the hall. Belongs to the question of what holds the track up, not to this round. `--place -1,2,26 --views @-71.88:-2605.16:570.10:-80.98:-2605.33:574.24`

**The floating gravel** (commit 68fa17d). Where two tunnels join, their melting together (0.75 m, `rock/pass.rs` `together`) also ate the floor: at the user's spot it lay 1.20 m under the rails instead of 0.46. Now it opens nothing below the higher of the two floors. Where another track close by and lower took the ground away across the whole width, the line gets blocking instead of gravel (`dress.rs` `bears_gravel`). `tests/passages.rs` looks for it: before, 867 of about 4930 m in five places had a hole under the gravel; now none across the whole width. **Left as it is:** about 1 m in 30 has a hollow under one edge, up to 0.43 m, beside a track on timber; in two cart-view pictures of such stretches it did not show. Picture: `screenshots/endless-2/gravel.png`. None of the marks kept in the repo changed; of the 13 printed `same_rock` marks all did (rock drawn, colours, dress; tracks and hollows in none).

**What the whole gate found in these mends (2026-12-26, 22:44; both mended, neither was ever on main):**
- *Small holes where chunks meet.* Since the rock is drawn piece by piece, a face lying exactly on the border of two chunks was counted as the next chunk's and thrown away: 66 in the two places of the test. A face now stays with the chunk that makes it (`by_chunk` in `rock/far.rs`).
- *A spike of rock in the ties* (chasm, line 6 at 182 m, up to 0.09 m under the rails). An old fault that the hole under the fork had hidden: looking for the surface along an edge of the grid, `passage_cut` asked at a spot that counts as nobody's passage, gave up and took the middle of the edge. It asks for the plain distance now, which is known everywhere.

**The long pictures (better, not proven gone).** Bevy keeps meshes in a few big buffers on the graphics card, and one that is full is made anew half as big again and copied over, in the middle of the ride. In the endless mine they now have one fixed size, 64 MB (`BUFFER` in `endless.rs`). Hidden rides of 105 to 110 s on a quiet PC, turn about, Bevy's own against 64 MB: pictures over 20 ms 2 to 0, 6 to 1 (mine 1424597614309102006), 5 to 2 (mine 16494096567986432328); over 12 ms 19 to 7, 35 to 19, 18 to 9. It costs 0.5 to 0.8 GB more on the card (at most 3.9 GB in use there with everything else on the PC); 32 MB costs nothing more but brings 3 and 4 of them back. **None of these short rides had a picture as long as the user's worst (54 to 93 ms), with either size, so whether those are gone only a long ride can tell.** What is left comes without any work of the game itself in it. "Same ride again" still has one of 43 to 48 ms as it begins.

**A ride of the user's disturbed by this pane:** on 2026-12-26 from 21:38:57 to 21:42:44 hidden games of `endless-2` ran beside their ride of `rock-support`'s file; its guard only knew its own ride file. It now looks for the game as `gate-lock.ps1` does.

Linux dug the same mine as Windows before the gravel mend (13 marks alike, seeds 1, 2 and 157, zeus, 2026-12-26). To be compared again with the new marks, and with Apple.

## The night of 26 to 27 December (orchestrator, 22:50; the user's word in DECISIONS 22:30 and 22:45)

The user rode the endless mine three times today (*"that was quite something"*, *"overcome with how well that ran"*) and is away until morning. Yours tonight, in this order; **mends of faults may land on main by themselves once the whole gate is green** (their word), one landing at a time, a line in the orchestrator's tell file each time:

1. The longer pictures as places come and go; then the whole gate; land what you have (buffer stop, gravel, memory, pictures).
2. **The ride starts at 100 percent** in the endless mine (their note: *"why is the default 80% speed?"*; it was 60, a leftover of test rides). The other list rides stay as they are.
3. **The switch stand of the released game at every switch of the new mine** (their note: *"not sure if you're aware the switches that denote the actual junction point have been removed"*; `track.rs`, `build_switch_stand`). As it was, nothing new about its look.
4. **The buffer stop met too late:** they hit one 40 m after a switch, twice, once by going straight on. Change no rule. Write down, for the user, what the ways are (for instance: straight on never leads into a closed lane; a longest and shortest distance from switch to stop; the lantern larger), each with what it costs, one line each. Their standing rule: a dead end is as short as it can go, never inside a hall.
5. **The MacBook is unlocked** (the user, 22:45): the ride with a window at 720p, and Apple's marks. Then the marks on Linux again (zeus is allowed), since the gravel mend changed them.
6. When all that is on main: build `ride-endless.cmd` anew from main (nobody rides tonight), ride ten minutes hidden from that very file, and tell the orchestrator what is in it and what is still wrong.

Not yours: D, what holds a track over tracks, the long bare posts (`rock-support`); the same curves (`same-curves`). They build on their own branches; a build of theirs and yours share the PC by `scripts\cargo.ps1`.

If your context is summarized once more: write where you stand at the top of this file, commit, tell the orchestrator, and hand the same job to `endless-3` (Opus 5.6, high effort; PROCESS, Handoff).

## The night, as it goes (`endless-2`)

- **Landed 23:12, `a765a4552`:** list item 1 (buffer stop far and solid, floating gravel, memory, longer pictures, the two faults the gate found).
- **Items 2 and 3, landed 23:33, `10bc8144f`:** the endless mine starts at 100 percent (`--place` and `--mine` keep 60, they are there to be looked at). The released game's switch stand is at the points of every switch, on the side the other track does not leave to, seen as far as the track is (`switch_stand` in `place.rs`; picture `screenshots/endless-2/switch-stand.png`; a test looks for it at every switch of the named places).

**Item 4: the ways to meet a buffer stop less suddenly** (nothing changed, the user's to choose). What is so today:
- The stop stands 40 m after the points, always: about two seconds. That nearness is the user's own (2026-12-23, on the yard: *"not enough warning, it should be like right after the switch"*): the rider is to see the stop **before** deciding.
- In the endless mine they could not: the stop itself was drawn only within 26 m, so after the points. Both their crashes were ridden so (the build of D has no mend for it either). **Since tonight it is seen from as far as the track is.** So this may be cured already: the first question is how it feels now.
- The closed lane is always the one that runs straight on, and whoever changes into it at the same points meets the stop too.

If it is still too sudden, one or more of these:
1. **Straight on never leads into a closed lane:** only who leans gets there. Costs: a dead end becomes a wrong choice made, no longer one of not choosing; and the lanes have to be laid differently, so every mine changes.
2. **The stop farther from the points, 60 to 80 m instead of 40:** three to four seconds. Costs: it goes against "right after the switch", and there is less room before the next change of lane (60 m deep down).
3. **A bigger or a second lantern, a red one at the points as well:** seen before deciding, also round a bend. Costs: a new look, which is the user's to design; an hour or two of work.
4. **No dead end where the stop cannot be seen some three seconds before the points** (the released game's rule for its traps). Costs: fewer dead ends in winding stretches; how many has to be counted first.

My advice: ride tonight's build first; if it is not enough, 4, then 3.

**The marks (item 5):** Windows, Linux (zeus) and Apple (the MacBook) dig the same mine: all 13 marks alike with the code of `10bc8144f`. Both folders there are deleted.

**The MacBook with a window (item 5): to talk through with the user.** Mine 1 at full speed, 270 s, past one very big chasm, (0,2,5) at 3.4 km. A ride each, on a processor that gets hot and slows down, so differences of a few seconds between them prove little.

| Window | Digging threads | Asked for | Late | Frames a second (mean, least 10 s) | Slowest 1 in 100 (mean) |
|---|---|---|---|---|---|
| 2560x1440 (ten minutes) | 14 | 1500 m ahead | 20.2 s | 48, 37 | 24 |
| 2560x1440 | 8 | 1500 m | 19.3 and 0.4 s | 54, 43 | 28 |
| **1280x720** | 14 | 1500 m | 13.8 s | 55, 46 | 34 |
| **1280x720** | 8 | 1500 m | 9.0 s | 58, 51 | 37 |
| 1280x720 | 14 | 2100 m | 6.0 and 0.8 s | 55, 48 | 32 |
| 1280x720 | 8 | 2100 m | 11.2, 1.2 and 0.5 s | 58, 49 | 36 |

- `--window 1280x720` gives 2560x1440 real points on its fine screen; 640x360 gives a true 1280x720.
- **So:** a very big chasm is late there in all six, and 60 frames are not held. The ride without a picture (no place late) had not shown it.
- **Tried:** 8 threads instead of 14: smoother in both sizes. Asking from 2100 m: better with 14, not with 8, and other small lateness came with it. Not settled, and not kept.
- **Next I would try,** in this order: all threads on the nearest place until it is there (places farther off were finished before this chasm in the first ride); then a chasm's rock made cheaper; and only then the user's choice of a slower start speed or fewer very big chasms on slow machines.

**The crooked ties in `switch-stand.png`** (the orchestrator's question): what is under them is the blocking for where there is no gravel, a stack under each rail (`crib` in `dress.rs`), as meant. Every tie is also laid up to 2.6 degrees askew on purpose, as in the released game (`TIE_YAW_JITTER`). That they all lean to one side looks like the track's bank in the bend; judged from the picture, not measured.

## The ride from the file (2026-12-27, 00:05 to 00:24, `endless-3`)

`ride-endless.cmd`, hidden, 3840x2160, pictures not capped (harder on the digging than play), no program of another pane running in any of the looks taken about every ten seconds. Two rides, since the bot ended the first one at a buffer stop:

| Mine | Ridden | Wait | Late | Nearest a place came | Longest picture | Over 30 ms | Memory at most |
|---|---|---|---|---|---|---|---|
| 1424597614309102006 | 3.9 km, 210 s, then the wreck lay there | 27.0 s | none | 408 m | 26 ms | 0 | 3.2 GB |
| 1 (with the very big chasm (0, 2, 5)) | 9.4 km, about 8 min, 23 switches | 7.4 s | none | 428 m | 39 ms | 4 | 3.0 GB |

- No error in either. The pictures a second while riding: 169 to 304 on average over ten seconds, the slowest 1 in 100 mostly over 100, never under 80.
- **The ride of 23:38 (two places late, pictures up to 7.6 s) was the same game in the same mine;** on a quiet PC none of it came back. So the work beside it is the cause as far as can be shown. One way it may have worked, not shown (nobody logged it): `scripts/gate-watch.ps1` gives every hidden game the lowest priority while another pane holds a build turn. The user's own game never gets that. **A hidden ride beside a build proves nothing.**
- **What this does not show:** ten minutes in one go (the longest was eight); the crowded part of the user's 19 km ride, where memory went to 6.3 GB before the mends; any mine but these two.

## The chasm that is late on the MacBook (the night, `endless-3`; on the branch, not landed)

**Why it is late.** Not for want of threads on the nearest place: the digging does that already wherever the work can be shared (`hands.rs`). But of the 18.7 s that chasm (0, 2, 5) of mine 1 takes on the MacBook with nothing beside it, **10.6 s ran on one thread**: it is dug over in six rounds, and in each of them the search for rock that hangs loose (three times), the copies of the grid and the laying of the tracks were done by one thread. The others meanwhile dug places farther off and heated the processor. So farther places were there before it.

**The mend:** those steps are shared out layer by layer (`by_parts` in `hands.rs`; `settle`, `ask`, `lay`, `trim`, `of` in `rock.rs`; `still_left`, `Picture` in `rock/again.rs`). The sums are the same, only who does them changes. Alone on the MacBook: 18.7 to 12.0 s, one thread's part 10.6 to 2.8 (before `lay` was shared as well). **The rock is the same in every digit:** the 13 marks of `same_rock` are those of the game before, on Apple's system.

**In the log now:** `rock of (0, 2, 5) took ... s, ... threads at it`, for every place.

**Trap:** copies of the source on the MacBook share one build folder, and cargo goes by file times: an older copy counts as built, and another copy's game comes out. `target/keep/tools/macbuild.sh` touches the files first and looks in the log whose source was built.

### The rides on the MacBook, before and after

(Window, 1280x720 real pixels, hot: the processor held at 56 to 78 %; the first two rows old and new by turns, 240 s each):

| Game | Mine | Rides | Late | The chasm was there |
|---|---|---|---|---|
| `10bc8144f` | 1 | 4 | **every time: 6.3, 7.0, 7.0, 9.1 s** | at the door |
| with the mend | 1 | 3 | none | 545, 484, 438 m before the cart |
| with the mend | 1, ten minutes, 11.6 km | 1 | none (nearest place 479 m) | 497 m |
| with the mend | 2, ten minutes, 10.6 km | 1 | none (nearest 515 m) | |
| with the mend | 1424597614309102006, to the buffer stop at 3.9 km | 1 | none (nearest 408 m) | |
| with the mend | 16494096567986432328, **the first 181 s (3.4 km) of 300** | 1 | none up to there (nearest 361 m); the rest was never read | |

- Frames there are as before: 54 to 56 a second, the least ten seconds 41 to 48. **60 are still not held.**
- The wait before a ride there, twice each: mine 1424597614309102006 36 and 38 s before, 30 and 31 now; mine 16494096567986432328 53 and 58 before, **49 and 52 now: still over the 40 s.**

### The rides on quiet Gaia, before and after

(01:50 to 02:11, hidden, 4K, uncapped, mine 1, ten minutes each, no other pane's program in any look):

| Game | Late | Chasm there | Wait | Longest picture | Over 30 ms | Pictures a second (mean, least 10 s) | Slowest 1 in 100 (mean, least) | Memory |
|---|---|---|---|---|---|---|---|---|
| `10bc8144f` | none | 491 m before | 7.1 s | 42 ms | 3 | 234, 176 | 134, 67 | 2.8 GB |
| with the mend | none | 801 m before | 6.1 s | 27 ms | 0 | 233, 161 | 137, 88 | 2.7 GB |

One ride each: the longer pictures may be chance.

**The marks:** all 13 alike on Apple's system before and after the mend, and with it on Linux (zeus, 02:13; the folder there is deleted) and Windows (looked at right before the landing).

### The ride file of 03:54

The game of main (`3a28bf707`), hidden, 3840x2160, pictures not capped, 03:40 to 03:54, no other pane's program in any look. Ridden from a copy of `ride-endless.cmd` that differs only in its folder line and in which game it starts; then the game was put into the ride file's place (byte for byte the same) and the real file started once for 45 s: ready after 6.0 s, no error.

| Mine | Ridden | Wait | Late | Nearest place | Longest picture | Over 30 ms | Pictures a second (mean, least 10 s) | Memory |
|---|---|---|---|---|---|---|---|---|
| 1 | ten minutes, over 10.6 km | 6.1 s | none | 521 m | 45 ms (at 31 s) | 2 | 233, 163 | 2.7 GB |
| 1424597614309102006 | 3.9 km, to the buffer stop | 24.4 s | none | 408 m | 28 ms | 0 | 228, 176 | 2.6 GB |

The 45 ms picture is one; the old game had one of 42 and one of 39 ms in the same mine. What made it was not looked for.

## Step 3 of `into-the-game`: the joined game proven (`endless-4`, 2026-12-27, 15:35 to 16:10)

**The game:** main's, the code of `1d62388` (D, its two ideas, the varied curves, the ties' undersides), built in this folder, sha256 begins 246321e3, in `target/keep/main/minecart.exe`. **In the ride file since 16:11:57**, on the orchestrator's word, kept once more as `target/keep/ride-1d62388.exe`; the real file started once, hidden, for 45 s: ready after 6.0 s, no error (a measuring program of `same-curves-b` ran beside it, so no numbers from that). **To go back:** `target/keep/ride-3a28bf7.exe` over `target/ride/endless/minecart.exe`.

Hidden, 3840x2160, pictures not capped, one ride after the other. No other pane's program in any of 159 looks; the busiest other program took 3.9 % of the processor.

| Mine | Game | Ridden | Wait | Late | Nearest place | Longest picture | Over 30 ms | Pictures a second (mean, least 10 s) | Slowest 1 in 100 (mean, least) | Memory |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | joined | ten minutes, over 11.4 km | 4.4 s | none | 411 m | 36 ms | 3 | 229, 171 | 128, 91 | 2.7 GB |
| 1 | `3a28bf7` (03:40) | ten minutes, over 11.6 km | 6.1 s | none | 521 m | 45 ms | 2 | 233, 163 | 136, 84 | 2.7 GB |
| 1424597614309102006 | joined | 16 minutes, over 19.5 km | 11.2 s | none | 567 m | 30 ms | 1 | 239, 171 | 141, 89 | 2.8 GB |

No wreck and no error in either. One ride each, and the same seed digs another mine now, so small differences to the night say nothing.

- **Still not shown:** memory in a stretch as crowded as the user's 19 km ride. This ride was as long, but in another mine; nothing says it was as crowded. And the wait in the mines where the curves made it longer (`same-curves.md`: 18 to 36 s in 11348424088564981510): neither of these two is one of them. The MacBook will show it sooner.
- **Two games at once:** in the picture rides of mine 1, ridden in pairs, place (-1, 0, 1) came 22 s late, both times. In the quiet ride it was there 530 m ahead. So it is the load, as known; but it is that much on a PC with half the processor to itself.

**The pictures** (`screenshots/endless-2/raw/`, not in git; sheets `sheet-left-1.jpg`, `sheet-right-1.jpg`, `sheet-zoom-1.jpg`, `sheet-both-1.jpg`, `sheet-legs-1.jpg`, the full ones in the `pic-` folders and `legs`): `--look` and `--zoom` work in the endless mine. Big caverns: right 4, zoom 4, both 8 and 9. A track overhead with its ties seen from below: both 9. To be looked at:
(The orchestrator has looked: right as the joined game; the three spots go to the user as "still rough", nothing to mend now.)
- *Zoom 11 and legs 5 to 9* (mine 1424597614309102006, 960 to 1010 m): slanted legs of a track overhead spread to both side walls above the tracks below. By eye they end at the walls; not measured.
- *Zoom 7* (the same mine, 640 m): one post leans across behind a tunnel frame.
- *Both 9* (mine 1, 820 m): two small black triangles in the rock floor. Not looked into.

**Tools:** `step3-proof.sh`, `step3-pictures.sh`, `sheets.ps1` in `target/keep/tools`. Rides in pairs wait 25 to 33 s instead of 11 before they start: reckon that in, or no picture is taken.

### The marks and the MacBook, where they stand (`endless-4`, 2026-12-27, 17:20)

- **Windows and Linux (zeus) dig the same mine: all 13 marks alike** (code of `1d62388` and the sample place below; `target/keep/marks-j-win.txt`, `marks-j-linux2.txt`). Apple is still to be compared: it waits for the MacBook.
- **The marks' test failed on main since the curves, on its own sample and not on a difference between machines; mended:** `PLACES` in `tests/same_rock.rs` wants a tunnel ground where carts fly, and mine 3, (1, 0, 7) has no such stretch since the lines are laid otherwise. `(5, (1, 1, 7), Kind::Tunnels)` stands there now. The gate leaves that test out, so nobody saw it: whoever changes the lines runs it by hand. For Apple's marks take this commit's test, not `1d62388`'s. (4 of 30 tunnel grounds looked through have a flight now; how many had one before was not counted.)
- **The MacBook** answers a ping on its Wi-Fi address but not on its ssh port (16:13 to 16:18, from Gaia and zeus). The orchestrator asks the user to open it; no more tries before its word.

## For whoever takes step 3 of `into-the-game` (`endless-3`, 2026-12-27, 14:30)

The job itself is in `into-the-game.md`, step 3. Here is only how it was done in the night, with what I have not tried marked so. **Start nothing before the orchestrator says that step 2 is on main; ask it for a quiet window before the proof ride and for its word before the swap.**

### Settled with the orchestrator (`endless-4`, 2026-12-27, before anything was built)

- **Start only when it says that the curves are on main;** then ask it for the quiet window of 35 minutes, and it tells the others.
- **The two proof rides:** mine 1 for ten minutes, then the user's mine 1424597614309102006 for about 16, as long as their own ride there (memory went to 6.3 GB in it, and the night tested nothing that long).
- **The pictures in short hidden rides of their own after those two:** looking left, looking right, zoomed out, and both. Any spots, but some where a track runs overhead (the ties' undersides and D have never been ridden together) and some in a big cavern. The orchestrator looks at them before the user is told.
- **The MacBook after the swap:** the night's four mines, old and new game by turns, 16494096567986432328 to its end. Screen locked: stop and tell the orchestrator.
- A late place, a wreck or an error on a quiet PC: tell it, tune nothing, do not swap.
- Read in the code, not tried: `--shot-s` counts the metres of the whole ride, over all places; `--look` and `--zoom` reach the camera in the endless mine too.
- **Trap:** `gsum.sh` takes the log in `notes/playtest`, never the `.log` in `target/keep`, which it writes itself.

### The folder comes first

**Work in `X:\Games\minecart-endless-2`, and do not let it be removed.** `ride-endless.cmd`, the game it starts (`target/ride/endless/minecart.exe`), the kept games and every tool below lie only there, not in git. So the pane is handed over with `spawn-on-gaia.ps1 -Handoff` (same folder, same branch), not given a new worktree. `close-pane.ps1` refuses while `ride-endless.cmd` lies there uncommitted: do not delete it or pass anything by to get round that; ask the orchestrator.

| File in `target/keep/` | What it is |
|---|---|
| `ride-3a28bf7.exe` | the game the ride file started until 27 December, 16:11 (sha256 begins 6f02971e): **the way back** |
| `ride-10bc814.exe`, `ride-4593b5f.exe` | the two games before it |
| `main/minecart.exe` | the game of `1d62388`, the same as `ride-1d62388.exe` and the ride file's (sha256 begins 246321e3); the next build goes there, over it |
| `ties/minecart.exe` | the tie undersides on my branch before their landing; not a game for the user |
| `proof1.txt`, `proof1.log`, `proof2.txt`, `proof2.log` | the proof rides of the night, to compare with |
| `mac-*.txt` | the MacBook's logs of the night (names in the table below) |

### 1. Build main's game beside the proven one

1. Bring the branch to main: `git fetch zeus`, then `git rebase zeus/main` (main is also in `X:\Games\minecart`, which is not yours to touch).
2. `bash target/keep/tools/build.sh build -p minecart` (cargo through `scripts/cargo.ps1`, so it takes the build turn; it stops by itself if the user starts a ride).
3. `cp target/debug/minecart.exe target/keep/main/minecart.exe`. **Never build or copy into `target/ride/endless` before the swap.** The debug folder's game is the right one: it is what the user has ridden all along.
4. Write down the commit it was built from.

### 2. The proof ride on quiet Gaia

`target/keep/tools/window0340.sh` is the pattern: copy it under a new name and change **every date and time in it** (the start of the wait, the two `-At`, the `0354` after which it does not begin the second ride) and the names `proof1`, `proof2`, which would write over the night's. It makes `ride-main.cmd` out of the ride file (another game, a fixed folder, nothing else) and `quietride-main.ps1` out of `quietride.ps1`, and rides:

| Ride | Seed | Seconds | Why |
|---|---|---|---|
| 1 | 1 | 600 | ten minutes; in the night's game it had the very big chasm (0, 2, 5) |
| 2 | 1424597614309102006 | 235 | the user's mine; in the night's game the bot met a buffer stop at 3909 m after 210 s |

- **The joined game digs another mine from the same seed.** The chasm may not be there, the stop may be elsewhere, and D brings a test driver that steers away from closed lanes. So the numbers can be compared, the places cannot. Give ride 2 more seconds if it no longer ends at a stop, and ask for a window that holds both (the night's took 14 minutes).
- **`quietride.ps1` waits up to `-WaitMin` minutes for other panes' programs to end, then gives up with "NOT QUIET".** While it rides it writes down every few seconds memory, priority and what else was busy, and stops ours if the user starts a game. A ride with another pane's program in its looks proves nothing: `gate-watch.ps1` gives hidden games the lowest priority beside a build.
- Then `bash target/keep/tools/gsum.sh <the log in notes/playtest> <the quietride output>`, for each ride: wait, late places, errors, `DERAILED`, longest picture, pictures a second, memory. Its "chasm" line looks for (0, 2, 5) only.
- **The pictures looking round and zoomed out need rides of their own.** `--look <x:y>` (-1 to 1 each) and `--zoom <0.45 to 1.7>` hold for a whole ride, and `quietride.ps1` passes neither on: add them to its long argument line in a copy. `--shot-s` is in metres, not seconds. Make the `--shot-dir` folder first: in a `--place` ride a missing one meant no pictures. **Not tried by me: `--look` and `--zoom` together with `--endless`.** The night's pictures (`screenshots/endless-2/raw/proof1`, not in git) all look straight ahead.
- `stopat.sh "<date time>"` ends whatever of this folder still runs at that time. It is meant to spare the user's ride from `target/ride`, but stop the timer itself as soon as you do not need it.

What the night's game did, to put beside yours: the table "The ride file of 03:54" above. **Not tested then either:** a stretch as crowded as the user's 19 km ride, where memory went to 6.3 GB before the mends.

### 3. The swap, and the way back

Only on the orchestrator's word, and with `bash target/keep/tools/free.sh` silent (nobody rides):

```
cmp target/ride/endless/minecart.exe target/keep/ride-3a28bf7.exe     # the way back is really there
cp  target/keep/main/minecart.exe target/ride/endless/minecart.exe
cmp target/ride/endless/minecart.exe target/keep/main/minecart.exe
cp  target/keep/main/minecart.exe target/keep/ride-<commit>.exe       # the next pane's way back
```

`ride-endless.cmd` itself does not change. Then start the real file once, hidden: `quietride.ps1 -At "<now>" -Secs 45 -Seed 1 -Out fromfile2` (that one rides the ride file itself). **Way back:** `ride-3a28bf7.exe` over `target/ride/endless/minecart.exe`; write that line where the user and the orchestrator find it.

### 4. The MacBook

Own folder `~/Documents/minecart-endless-2` there (deleted now, make it again), the user's `~/Documents/minecart` untouched. I used the Wi-Fi address in `notes/orchestrator.md` throughout, called `$M` here.

1. Wake it and look: `ssh $M 'caffeinate -u -t 3; ioreg -n Root -d1 -a | grep -A1 ScreenIsLocked; pmset -g therm'`. **If the screen is locked, stop and say so:** rides then give black pictures and false numbers. In the night it was not locked and the window opened.
2. Keep it awake: `caffeinate -s -i -t 21600` in the background, its process number in a file.
3. The source: `git archive <commit> | ssh $M 'mkdir -p ~/Documents/minecart-endless-2/j ~/Documents/minecart-endless-2/logs; tar x -C ~/Documents/minecart-endless-2/j'`; the same with `3a28bf7` into a folder `n`, for the old game by turns on the same day. Copy `macbuild.sh` and `macride.sh` there with `scp`.
4. `bash macbuild.sh j`, then `n`. **The copies share one build folder and cargo goes by file times;** the script touches the files and looks in the log whose source was built. Look for `exit 0`.
5. `bash macride.sh <j|n> <name> <seconds> [--seed <seed>]`: a window of 1280x720 real pixels (640x360 in the option, the screen counts double), mine 1 unless a seed is given, and the heat written down beside it. Put the rides in one script under `nohup`, old and new by turns: **a cold first ride is faster, and one ride each settled nothing.**
6. **Read a log only when its last line is `exit 0`.** `bash target/keep/tools/macsum.sh <name>` on Gaia fetches it to `target/keep/mac-<name>.txt` and sums it up. Fetching is a copy of that moment: I took f3 too early, see below.
7. At the end fetch every log first, then stop the `caffeinate` and delete the folder.

**The night's rides one by one** (seconds asked for; pictures a second from 30 s on; "limit" is how far the processor was held back by heat):

| Log | Game | Mine | Seconds | Wait | Late | Pictures a second: mean, least 10 s, slowest 1 in 100 | Limit: mean, least |
|---|---|---|---|---|---|---|---|
| a1 | `10bc8144f` | 1 | 240 | 18.8 s | 6.3 s | 55.9, 46, 31 | 76, 64 % |
| b1 | the same, more in the log | 1 | 240 | 9.7 s | 7.0 s | 55.4, 44, 32 | 67, 62 % |
| a2 | `10bc8144f` | 1 | 240 | 9.5 s | 7.0 s | 55.6, 44, 31 | 66, 62 % |
| a3 | `10bc8144f` | 1 | 240 | 9.8 s | 9.1 s | 54.6, 43, 30 | 64, 60 % |
| e1 | with the mend | 1 | 240 | 7.4 s | none | 55.4, 44, 33 | 73, 62 % |
| e2 | with the mend | 1 | 240 | 7.5 s | none | 54.4, 44, 32 | 64, 60 % |
| e3 | with the mend | 1 | 240 | 7.7 s | none | 55.0, 44, 34 | 63, 60 % |
| f1 | with the mend | 1 | 600 | 7.5 s | none | 55.8, 43, 34 | 69, 60 % |
| g1 | with the mend | 2 | 600 | 13.7 s | none | 55.2, 41, 34 | 63, 56 % |
| f2 | with the mend | 1424597614309102006 | 240 | 29.3 s | none | 56.2, 47, 35 | 65, 58 % |
| f3 | with the mend | 16494096567986432328 | **read to 181 of 300** | 48.5 s | none up to there | 56.4, 48, 37 | 66, 60 % |

The wait in two short rides each, old and new by turns: mine 1424597614309102006 36.3 and 38.0 s before, 30.1 and 30.5 with the mend; mine 16494096567986432328 53.2 and 58.3 before, 49.3 and 51.9 with it. (These short logs are deleted; the numbers were read when all were done.)

**f3, a mistake of mine:** I fetched its log while it still rode (3.4 km) and never fetched the rest, which is deleted. The table further up and my report of 02:11 called it 300 s with no late place; only its first 181 s are known. Ride that mine to the end.

"With the mend" was my branch before the landing, the rock the same as in `3a28bf7` by the 13 marks. `3a28bf7` itself was not ridden there.

### 5. The marks on the three systems

`cargo test -p minecart_gen --test same_rock -- --ignored --nocapture`, then `grep 0x <output> | tr -d '\r' | LC_ALL=C sort`, and compare the three files. **Compare them with each other, not with `marks-*.txt` of the night:** D and the curves change the mine. There were 13 lines; look first how many there are now, so that a missing one is not taken for alike.

- **Windows:** not beside a proof ride, and through `build.sh test ...`.
- **Apple:** in the MacBook's folder `j`, with `CARGO_TARGET_DIR` set as in `macbuild.sh`, not beside its rides.
- **Linux:** zeus (address in `notes/orchestrator.md` and PROCESS), own folder `~/minecart-endless-3`: `git archive <commit>` into it, cargo is `~/.cargo/bin/cargo`. It took about two and a half minutes. Delete the folder afterwards.

## The MacBook: all that is left of step 3 (`endless-4` for `endless-5`, 2026-12-27, 18:50)

I hand over because my memory was summarized once. **Nothing has been started on the MacBook for this;** the user opened it, logged in and put it on the charger at about 18:45. All the rest of step 3 is done and on main. The orchestrator's order, 18:45: the night's four mines, old and new game by turns, 16494096567986432328 to its end, window 1280x720, Apple's marks against Windows and Linux. Mend nothing; the numbers go to it. If the screen locks or the machine sleeps, stop and tell it.

**Read of this file only** "The rides on the MacBook, before and after", "4. The MacBook" and the Apple line of "5. The marks", both just above. Not the rest, not the older panes' talk, no code.

**The commands** (`$M` = the Wi-Fi address in `notes/orchestrator.md`; from Git Bash in this folder):

1. `ssh $M 'caffeinate -u -t 3; ioreg -n Root -d1 -a | grep -A1 ScreenIsLocked; pmset -g therm; pmset -g batt'`, then `caffeinate -s -i -t 21600` in the background there, its process number in a file.
2. `j`, the joined game: `git archive 163e880e9`, the code of `1d62388` that the user rides, with the mended marks' test. `n`, the old game: `git archive 3a28bf7`. Both into `~/Documents/minecart-endless-2/` there, beside a folder `logs`; `scp target/keep/tools/macbuild.sh target/keep/tools/macride.sh` there. The user's `~/Documents/minecart` stays untouched.
3. `bash macbuild.sh j`, then `bash macbuild.sh n`; both build logs must end in `exit 0`.
4. The rides in one script under `nohup`, `bash macride.sh <j|n> <name> <seconds> [--seed <seed>]`, seeds 1, 2, 1424597614309102006, 16494096567986432328. The night rode 240 s, and 600 for the long ones; one ride each settles nothing.
5. `bash target/keep/tools/macsum.sh <names>` on Gaia, only once a log's last line is `exit 0`.
6. Apple's marks after the rides, in `j`: `CARGO_TARGET_DIR=$HOME/Documents/minecart-endless-2/target ~/.cargo/bin/cargo test -p minecart_gen --test same_rock -- --ignored --nocapture`, the lines with `0x` sorted against `target/keep/marks-j-win.txt` (13 lines, the same as Linux's).
7. Fetch every log, stop your `caffeinate`, delete that one folder.

**What the user decides from**, beside the night's numbers for the old game: any part late (none with `3a28bf7`'s mend), the wait before the ride (their mark about 40 s; 49 and 52 s in 16494096567986432328, 30 and 31 in 1424597614309102006), pictures a second (goal 60; 54 to 56 while digging).

**To know:**

- The same seed digs another mine in the joined game than in the old one. The two games are compared as rides, not place by place, and the line "chasm" of `macsum.sh` speaks of a place of the old mine 1.
- The curves made the wait longer in some mines: `same-curves-b` measured 36 s instead of 18 on Gaia in 11348424088564981510. So the wait is the number to look at first.
- The bot of the joined game steers away from closed lanes, the old one's does not: look for `DERAILED` before counting an old ride's minutes. In the old mine 1424597614309102006 it ends at a buffer stop after about 210 s.
- `3a28bf7` itself was never ridden there; the night's "with the mend" was the branch before its landing, with the same rock.
- I have not tried any of these commands today; they are the night's.
- This worktree stays: `ride-endless.cmd` (the user's, untracked, never committed), `target/ride/endless` and `target/keep` exist only here.

### The rides (`endless-5`, 2026-12-27, 19:01 to 20:22)

`j` is the joined game, `n` the old one (`3a28bf7`); a window of 1280x720 real pixels, by turns, the second round in the reverse order. The margin is how far off a place was when its rock came, on the way; its seconds are those this cart really took for as many metres (`target/keep/tools/macmargin.sh`). "Held" is the speed the heat left the processor. The same seed is another mine in the two games.

| Log | Mine | Seconds | Wait | Late | Least margin | Pictures a second: mean, least 10 s | Held at, mean |
|---|---|---|---|---|---|---|---|
| j1a | 1 | 240 | 5.3 s | none | 297 m, 15 s | 54, 47 | 67 % |
| j1b | 1 | 240 | 5.6 s | none | 175 m, 9 s | 53, 43 | 53 % |
| n1a | 1 | 240 | 7.8 s | **0.4 s** | 183 m, 9 s | 52, 36 | 57 % |
| n1b | 1 | 240 | 8.6 s | **2.9 s** | 58 m, 4 s | 51, 42 | 53 % |
| j2a | 2 | 240 | 21.4 s | none | 498 m, 27 s | 50, 38 | 53 % |
| j2b | 2 | 240 | 22.4 s | none | 527 m, 28 s | 51, 38 | 54 % |
| n2a | 2 | 240 | 14.6 s | none | 474 m, 27 s | 52, 41 | 54 % |
| n2b | 2 | 240 | 15.6 s | none | 457 m, 26 s | 52, 42 | 53 % |
| jAa | 1424597614309102006 | 270 | 18.0 s | none | 578 m, 39 s | 53, 40 | 53 % |
| jAb | 1424597614309102006 | 270 | 18.3 s | none | 579 m, 40 s | 54, 42 | 55 % |
| nAa | 1424597614309102006, to its buffer stop at 3.9 km | 270 | 33.6 s | none | 427 m, 21 s | 50, 39 | 55 % |
| nAb | the same | 270 | 32.5 s | none | 459 m, 23 s | 52, 42 | 53 % |
| jBa | 16494096567986432328 | 300 | 14.0 s | **1.5 s** | 97 m, 7 s | 51, 41 | 52 % |
| jBb | 16494096567986432328, 11.6 km | 600 | 14.8 s | **1.0 s and 0.6 s** | 122 m, 7 s | 51, 39 | 52 % |
| nBa | 16494096567986432328 | 300 | 49.4 s | none | 347 m, 19 s | 50, 36 | 57 % |
| nBb | 16494096567986432328, 10.8 km | 600 | 54.5 s | none | 447 m, 22 s | 51, 36 | 54 % |

- **The joined game is late there, at the same spot in both rides:** mine 16494096567986432328, place (3, 0, 6) at 3.6 km; in the long ride also (3, 1, 10) at 5.9 km.
- **The old game is late there too, in both rides of mine 1**, at the chasm (0, 2, 5) that its mend was for. In the night it was never late with the mend; the processor was held at 63 to 73 % then, at 53 and 57 % now. So the mend does not hold on a hotter MacBook.
- The wait: 5 to 22 s in the joined game's four mines, 8 to 55 in the old one's.
- 60 pictures a second are held by neither.
- nAa's window stood still for 31 s and its drawing thread crashed ("attempt to add with overflow", Render thread) while closing, after the ride had ended at the buffer stop; nAb did not.
- The whole build there took 12 minutes for three games (the first 9 min 30 s).

### The shorter wait against the joined game (`endless-5`, 2026-12-27, 20:22 to 21:02)

`m` is `same-curves-b`'s mend 0fc211f (only the first 600 m are dug before the ride), `j` the joined game; 300 s each, by turns. "At 3.6 km" is the place (3, 0, 6), late in the joined game before.

| Log | Mine | Wait | Late | Least margin in the first minute | Least margin of the ride | Pictures a second: mean, least 10 s | Held at, mean |
|---|---|---|---|---|---|---|---|
| jUa | 11348424088564981510 (the user's) | **55.8 s** | none | 727 m, 47 s | the same | 54, 40 | 57 % |
| jUb | the same | **54.8 s** | none | 724 m, 46 s | 802 m, 45 s | 54, 40 | 57 % |
| mUa | the same | **40.9 s** | none | 399 m, 23 s | the same | 54, 43 | 60 % |
| mUb | the same | **40.5 s** | none | 362 m, 21 s | the same | 54, 42 | 58 % |
| jBc | 16494096567986432328 | 14.5 s | 0.3 s at 3.6 km | 879 m | 154 m, 8 s | 52, 41 | 54 % |
| jBd | the same | 14.3 s | none | 884 m | 189 m, 10 s | 53, 42 | 54 % |
| mBa | the same | 11.5 s | 0.5 s at 3.6 km | 737 m | 153 m, 8 s | 51, 42 | 54 % |
| mBb | the same | 11.9 s | 0.6 s at 3.6 km | 751 m | 141 m, 8 s | 52, 42 | 55 % |

- The mend takes 14 to 15 s off the wait in the user's mine and 3 s in the other. With it the user's mine begins at 40 to 41 s, just at their mark; without it at 55.
- It costs margin in the first minute (about 725 to 360-400 m in the user's mine, still 21 s), and no place there came late.
- The late place at 3.6 km comes with the mend and without: 3 of 4 rides of the joined game, 2 of 2 with the mend. Two rides are too few to say whether the mend changes it; the rock there takes 68 s to dig.

### Apple's marks, and the end of step 3 (`endless-5`, 2026-12-27, 21:04)

- **The 13 marks of the joined game (163e880e9) are the same on Apple, Windows and Linux**: all three systems dig the same mine (`target/keep/marks-j-apple.txt`).
- The MacBook is as it was: our folder there deleted, our `caffeinate` stopped, `~/Documents/minecart` untouched. All 24 logs are in `target/keep/mac-<name>.txt`.
- New tools in `target/keep/tools`: `macrides5.sh` (the list of rides, stops when the screen is locked or the charger is out), `macwait.sh`, `macmargin.sh`.
- **Open, for the orchestrator:** whether 0fc211f lands; the late places of the joined game in 16494096567986432328 at 3.6 and 5.9 km, and the old one's chasm. Nothing was mended here.
