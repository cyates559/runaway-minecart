# `mine-5`: the endless mine in the game

**Where it stands (2026-12-26, 18:00, `endless-2`):** steps 1, 2, 3 and 5 are built on the branch `endless-2` and ridden hidden (`--endless`); nothing is on main yet. The whole gate was green at 17:57 with `tunnel-land`'s mend under it; a note says where in the mine it was written since then. The file the user starts is `X:\Games\minecart-endless-2\ride-endless.cmd` (not in git; its own copy of the game in `target\ride\endless`). The orchestrator said at 18:36: land, then build that file again from main; the MacBook may be used (own folder, nothing left behind); zeus only after the user's answer, which it is asking for. Left: the landing, the marks on Linux and an Apple processor (step 4), the MacBook with a window at 720p, a fresh pane that rides the file first. What was found is in "Built and measured" at the end.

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
- The marks for step 4: `cargo test -p minecart_gen --test same_rock -- --ignored --nocapture`, on each machine, and compare (`mine-chores.md` has the way to zeus). Windows' are made; no other machine's yet.
- Ten minutes in the game after the mends (mine 1, 4K, no cap): 11.8 km, none late, no frame over 0.06 s, memory up to 3.4 GB.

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