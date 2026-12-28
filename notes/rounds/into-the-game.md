# `into-the-game`: D with its two ideas and the varied curves become the game

**Where it stands (2026-12-27, 12:10, orchestrator):** briefed. Step 1 is `rock-support-b`'s, step 2 `same-curves`', step 3 `endless-3`'s. Each pane keeps its own line here true (one line, at the top of its step) and its story in its own round file.

## The user's words (`notes/DECISIONS.md`, 2026-12-27, 11:50, 12:00 and 12:05)

After riding the three files of the night:

- *"I played 1, 2 and 3. I like all the changes youve done with 2 and 3, I think the D ideas are great."* In the ideas file: *"this is probably the best version of the endless that I've played yet"*.
- *"the old orchestrator is asking me whether D with the two ideas and the varied curves go into the game and I say yes to that. The wall-and-floor work would build on it, agreed."*
- Who: the two panes that made them, in turn, Opus 5.6 at high effort.
- The test: *"Land the changes after a test on Gaia. After that run a test on the Macbook and we can determine if it needs any more optimizations. the goal is 60fps."*

How long they rode: D for 20 minutes, D with the ideas for 3 minutes, the curves for three and a half. **Nobody has ridden the three together.** So the game they get must be what they rode, joined, and nothing tuned beyond it.

## What it ends in

One file for the user to double-click, `X:\Games\minecart-endless-2\ride-endless.cmd`, that starts main's game with D, both ideas and all three curve changes in it, proven by a pane that did not make them. And the numbers of the MacBook beside today's.

## The steps, one pane at a time

### Step 1, `rock-support-b`: D with both ideas lands

**(2026-12-27, 14:17) DONE, on main: 3000267.** Proven on a quiet PC (ten minutes, no place late, no wreck). What step 2 has to know is in `rock-support.md`, "In the game" and "The named rides' routes".

- Take main under your branch (it is 12 commits ahead of your base; the chasm mend of 3a28bf7 shares the rock's work out over the threads, in `rock.rs` and `rock/again.rs`, which you changed too).
- **What `ride-endless-D-ideas.cmd` starts becomes what the game does without any switch:** the rock rule of the new D, what holds the track (legs, the frame astride, lamps), lines apart, more randomness in the rock. The switches may stay, to go back and to compare. The frame astride goes in as the plain try it is; its look is the user's to design later.
- Before landing: a hidden ride of ten minutes from the built game on a quiet PC (ask me for the window), no part of the mine late, no wreck; your count over the user's 47 km again, to see that taking main under you lost nothing (track held by nothing, long posts, hanging lumps). Then `.\scripts\push.ps1 -Land -Quiet`: the whole gate, with the marks and golden files made anew where the mine has changed, and said in the commit that they changed and why.
- The test driver that steers away from closed lanes lands with it (off for the tests that ride into closed lanes on purpose, as you have it).
- Tell me when it is on main, with the commit. `same-curves` starts only then.

### Step 2, `same-curves`: the curves land on top

- Wait for my word that step 1 is on main. Then take main under your branch. You both changed `mine/lines.rs`, `lines/find.rs`, `lines/links.rs` and `examples/kept/mod.rs`: where the two meet and it is not plain what D means, ask `rock-support-b` through me.
- **`--vary all` becomes what the game does without the switch**; the switch may stay to turn a way off.
- Before landing: a hidden ride of ten minutes on a quiet PC (ask me for the window), no part late, no wreck, and `rock-support-b`'s count on the joined game (ask it for the command): the curves must not bring back track held by nothing. If they do, tell me before landing; do not tune D.
- Then land, whole gate, marks and golden files made anew. Tell me the commit.

### Step 3, `endless-3`: the proof, the file, the MacBook

**(2026-12-27, 16:15, `endless-4`) Proven on quiet Gaia and in `ride-endless.cmd` since 16:11** (`mine-5.md`, "the joined game proven"). Left: the MacBook and the marks.

- Wait for my word that step 2 is on main. Build main's game beside the proven one, as in the night.
- **The proof, as a pane that made neither:** hidden, quiet Gaia (ask me for the window): mine 1 for ten minutes and one of the user's mines to the end of what you can ride; no part late, the wait before the ride, the longest picture, memory. Turn the camera round and zoom out on the way and take pictures: I look at them before the user is told.
- Then swap `ride-endless.cmd` (only on my word: nobody may be riding), with the way back written down.
- **After that, the MacBook** (Cronus, `notes/orchestrator.md` says how to wake it), a window at 1280x720, the same mines as in your tables of the night: parts late, the wait before the ride, pictures a second while it digs. Today's numbers beside the new ones. **Mend nothing there**: the user decides from the numbers whether it needs more work. Their goal is 60 pictures a second.
- The marks on Linux (zeus) and Apple against Windows, with the joined game.

## What has to stay true

- The same mine from one seed on every machine and by every way to a spot: nothing in the digging may depend on time or on how many threads there are (`tests/ahead.rs`, the marks of `same_rock`). D stops its rounds "when nothing more is gained": that must be a count, not a clock.
- Ride down only; every switch works; no line ends ahead of the cart (`tests/mine.rs`, `net`, `endless`).
- Generation stays free of Bevy.
- On Gaia no part of the mine late in a hidden ride on a quiet PC. Beside a full load D was up to two minutes late in the night: tell the others before a proof ride, through me.

## Whose files

- Step 1: everything under `crates/minecart_gen/src/mine/rock*`, `supports*`, `choose.rs`, `chain.rs`, `grown.rs`, `mine/dress.rs`, `mine/lines/apart.rs`, `minecart_sim/src/bot.rs`. Step 2: `mine/vary.rs`, `mine/shapes.rs`, `mine/lines/lay.rs`, `moves.rs`, `clear.rs`, `track/*`, `maths.rs`, `mine/endless.rs`, `plugins/endless.rs`, `main.rs`. The shared ones (`lines.rs`, `lines/find.rs`, `lines/links.rs`, `examples/kept/mod.rs`) are step 1's until it has landed, then step 2's.
- `endless-3` draws the undersides of the ties meanwhile (`notes/rounds/tie-undersides.md`) in the drawing code of the game (`crates/minecart/src/plugins`), which neither of you changes but for `devtools.rs` (step 1) and `endless.rs` (step 2).
- Nobody touches `site/`. What the website's lists say about this is asked of the user by me.

## Read now

This file; your own round file (`rock-support.md`, `same-curves.md`, `mine-5.md`); `notes/PROCESS-gaia.md`, "Building", if it is not fresh in your mind.

## If it cannot be done

Stop and tell me (`.\scripts\tell.ps1 orchestrator "<text>"`): what is in the way, what you tried, what the choices are. A part late on quiet Gaia, a count that got worse, a mark that differs between two runs: none of these is mended by tuning what the user rode. If your memory has been summarized more than once, say so before you start; a fresh pane then takes your step from this file.
