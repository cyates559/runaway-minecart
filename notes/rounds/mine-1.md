# `mine-1`: the mine's tracks

**Built, 2026-12-24** (*"skip the temp cave and finish this round"*). What came of it: the sections from "The generator" down. What is not in it: the last section. Next: `notes/rounds/mine-2.md`.

## Hand-off to `impl-mine-1-b` (2026-12-23)

Written by `impl-mine-1`, whose context was summarized. You take over its folder and branch (`X:\Games\minecart-impl-mine-1`, `impl-mine-1`), on the user's word, with **Opus 5.6 at high effort**. The first ride and the grill are done; the generator lays track for all four kinds of place and is on main, used by nothing in the game yet.

**The user, 2026-12-23, on the drawings:** asked whether they could tell the four kinds of place apart: *"I cannot tell"*. Asked whether a real choice about every 390 m is enough for now: *"yes"*.

**So step 4 of Part 2 has failed its test, and that is your first job.** The four kinds have to be told apart. Nothing else they said explains why, so what follows is a guess:

- *It may be the drawings:* eight tangles of bare line, no rock, no hole to see a shaft or a chasm by, grey links over everything. A kind may show only once its hollow is drawn round it.
- *It may be the track:* a tunnel ground winds about 800 degrees a km where the plan said 500; the links run across the pattern in every kind; a shaft has one or two lines in its ring and the rest go past it; caverns and shafts both have round laps.
- Look at the page yourself first (below), answers hidden. To `impl-mine-1`'s own eye one shaft, one tunnel ground and both chasms read well and the others did not.

**Before you build, ask them** (the dialog, plain words, pictures to look at): what they expected to see, and which form of the next look suits them: the same drawings with the hollow drawn round the track, one kind at a time beside another, or from the cart. Recommended: the hollow drawn in and the kinds made stronger. **They judge by looking, not by counts:** do not come back with a better number for "pattern".

**Read now, and no more:** `notes/PROCESS.md`, Phase and Next step in `notes/STATUS.md`, `notes/PROCESS-gaia.md`, the grill skill, on this page "The job", "Part 2" and "As built", and the three entries "to impl-mine-1" of 2026-12-23 in `notes/DECISIONS.md`. Then the code in `gen/mine/`.

**After that, in order:** the moments (step 5; each of the four twisty bits is ridden before it stays), small drops, humps and climbs; lanes (step 6, once `impl-yard-1-b` has them ridden); thicker deeper (step 7); the maths library in the three older files and the fingerprint on zeus; the second ride, or leave it to `mine-2`. Count the forks again after each: 390 m is accepted **for now**, 330 stays the aim, and the user was told that lanes and blocked ways come on top and that it would be counted again then.

**Worth knowing:**

- A build folder of its own for the generator crate (`CARGO_TARGET_DIR` in your scratchpad) keeps your builds from waiting on the game's. A release build of the example takes about 45 s, longer while the other pane compiles.
- The page: `scripts/mine-page.py` (its header has both commands) writes `screenshots/mine-1/index.html`, which is not in git. The user opens it with Win+R and the path.
- The commit hook counts the user's own PowerShell tab in this folder as a second agent: commit by naming files.
- Yard messages go to `impl-yard-1-b`. The Start Menu shortcut "Runaway Minecart (mine)" starts the build in this folder: remove it or re-point it before the folder goes.

The hand-off to `impl-mine-1`, written by `impl-w2-e` on 2026-12-23. You work in a worktree of your own; the user chose **Opus 5.6 at high effort**. **Nothing here has been built in the game or ridden.** Counts of the test mine are for seed 3 at 250 m down unless they say otherwise. "Run" means a reader or critic ran it with the test programs; "a guess" means nobody did.

**(For the first pane; `impl-mine-1-b` has its own list above.)** Read now, and no more than this: `notes/PROCESS.md`, Phase and Next step in `notes/STATUS.md`, `notes/PROCESS-gaia.md`, the grill skill, this page, `notes/rounds/places/README.md` (the programs behind the films), and the section `mine-1` of `notes/OPEN_QUESTIONS.md`. Each part below names what to look up when you get there. The long files (DECISIONS, W-requirements, PLAN, the critics) are for looking things up, not for reading through.

Paths: `gen/` is `crates/minecart_gen/src/`; `places/` is `notes/rounds/places/`.

## The job

Lay the tangle of the films with the game's own track, so that every line can really be ridden. No caves yet, except one rough one at the end.

**The user, 2026-12-23**, on the two ride films (`X:\Games\minecart\screenshots\w2e\index.html`, not in git; watch them): *"The vibe and the mystery and the spaghetti and the busyness... it's all there ✨ and it's perfect"*. And on what the mine is:

> In my mind this is a crazy mine where random tracks were built in ways that don't always make sense, but sometimes also being arranged in sensible ways. Almost like some hybrid between a roller coaster and a mine.

> I would come into a more open cave where I see other tracks above me that I didn't come from, or tracks below me that I don't see a way to (the mystery).. I might cross over or under those other tracks or pass under tracks I've already been on...

> the tracks should vary in different areas of the mine, spaghetti is found more in large caverns but other sections might have more parrelel track and manmade tunnels... not that large caverns can't also have parralel track.

The same mix at every depth, only harder, *"but the spaghetti can get more intense"*. They judge by riding and looking, not by counts.

**What must hold** (the numbers are those of `W-requirements.md`, where the user's words stand):

- Any spot follows from the seed and the place alone (1), without end (2). Ride down only (3).
- **Depth sets *"the average predicted speed range with some error"*, not the steepness** (30), so that carts reach a merge at like speeds (31).
- Every line works, however odd its route (20). None ends ahead of the player without a choice before it (27). About as many merges as splits.
- A line heads any way, turns by any amount and may loop over itself; the map has no current (19) and must not feel like a grid.
- Bank by the one formula (32): the balanced bank less a lean drawn per turn. Fine at 20 m/s: a pull of 46 degrees, a wrong-way tilt of 12, bank to 64, turns to 8 m. A wrong-way tilt of 28 was too much.
- A switch is a point, read from its rails, no markers (34): wye, turnout, three-way, double crossover; a merge is the same ridden backwards (22). Level crossings now and then (23).
- No special rules for spirals (40). Stretches of several tracks side by side are a regular part of a ride (41).
- A quarter to a half of a ride in big hollows (37). `mine-2` digs them; your lines have to make them possible.

## Part 1: the ride first

*Before you hand over a build: `notes/PROCESS-playtest.md`.*

**One line of the mine that nobody picked, 870 m and about 48 seconds, in a plain tunnel**, as a lap of the test yard.

This ride comes before the grill on purpose: it answers the grill's main question. The test mine winds about 1,250 degrees a km; today's game about 520. The user has seen it and not felt it, and everything after rests on it. Tell them so and get their word before you build.

- **The line is there:** `places/real-bends/first-ride.txt`, 13 of the game's own pieces, written by `real4.rs` with `--lap 1`. The rule was fixed first: the first line of 700 m or more that can be laid in real pieces, winds as the mine does, and stays 8 m or more from itself. (Run with the game's own track code: its bends and banks suit the cart; as a repeating lap it never comes nearer than 18 m to itself.)
- **What the lap still needs:** a grade of about 30 m from the yard's 3 degrees to the line's 6.3 and one back, **and a start at 20 m/s** (`PlanParams::curves`). The yard starts every run and every new try at 8 m/s; the cart would come near the mine's speed only after 300 m. The line falls 96 m.
- **The yard's list of laps is `yard-1`'s first job**, and each entry there names its own start speed. Get your entry ready in your own example, wait for the list to reach `main`, and tell `yard-1` before you touch `gen/yard.rs` (`scripts\tell.ps1`).
- The user's shortcuts start `yard-1`'s build. Yours starts with `.\scripts\play.ps1` from your worktree: give them the line to type.

**Ask: too much winding, right, or too little?** Say how much this stretch winds beside today's game.

- *Right, or too little:* go on as below. If too little, let it wind more where the spaghetti thickens.
- *Too much:* places about 300 m across (`--box 300`) **together with a limit**: drop every line from a way in to a way out that winds more than 850 degrees a km. The program has no such limit; it is one line in `core6.rs` after `let turn`: `if ask.from.is_none() && ask.to.is_none() && turn > 850.0 { return None; }`. (Run, two seeds: those lines then wind about 770 instead of 1,240, nearly as many doors get a line, and a split comes every 630 m instead of 840.) Larger places alone hardly help, and `--turn` is no limit: it only says where winding begins to cost points. Or, a guess: about one line in three crosses a place from side to side, falling about 22 m, instead of winding down in it. Choose a line again by the same rule with the window in `lap.rs` (now 1,150 to 1,350) set to 700 to 900, and let them ride it.

Part 2 stays with this pane while its context is whole. Once it has been summarized, Part 2 goes to `impl-mine-1-b`, on the user's word.

## The grill, after that ride

*Look up: `W2-third-look.md`, "The design"; "ask the user" at the end of each critic in `places/critics/`.*

- **How often a choice?** The user called one about every 390 m *"probably fine"*. In the test, caves looked smaller where there were more links, probably because of them (halls looked big 38 % of the time with two or three links a place, 27 % with eight). They have not been told that the two may pull against each other. Recommended: keep the 390 m, put the forks inside the big caves where you see both ways go, and win the space back when the rock is dug.
- **What kinds of place, and how often?** Drawn, not told: spaghetti caverns; chasms with lines along both walls and bridges between them; a shaft with two strangers' lines winding down it; tunnel grounds with single drifts and lanes. Recommended: about 5, 2, 1 and 2 in ten, and never two tunnel grounds in a row. Say with it that a tunnel ground has no big cave, so it takes from the quarter of a ride they asked for, and that two in ten means lanes only about every three minutes, unless lanes also run through a wide door between two caverns.
- **How large is "some error"?** Recommended: the average over any minute within 10 percent of the usual speed at that depth, 15 in a minute with a plunge. (Worked out: one plunge raises its minute by 4 to 11 percent, near the top by up to 14.)
- The parked questions of your section. First of them: may a line climb a little on its momentum, and how often do spirals, switchbacks and ovals come?

## Part 2: the generator on real bend shapes

New files in `minecart_gen` (`places.rs`, `lines.rs`) and an example that draws and counts. Each step has its test before the next. **Run the count of step 3 again after every later step: each of them changes the lines.**

1. **Places and doors.** *(Critics: builder, "The 24 second place".)* A door fixes a spot, a heading, a height, a slope and a lowest and highest speed. The slope is the usual one of its depth, because `link::solve` knows no other. Two doors of one place can run into each other; that cost the test 25 seconds in its worst place. The remedy: a door gives way to any other possible door of its two places with a lower draw, *whether or not that one stands itself*. Without that last clause a place depends on its neighbour's neighbour, and so on without end. *Test:* a place worked out alone, in two different windows and in another order comes out the same; no two doors run into each other.
2. **Strangers' lines.** *(Builder, "Lines must be searched with real bend shapes".)* Search with a table of real bend shapes, not with bare bends that are swapped afterwards: swapped ones swing 4.5 to 5 m off their way, and only 4.4 m is kept clear. `link::solve`, called with `roam: false`, closes the last leg into the door. Two tests:
   - **Every way in has a way on.** With real bends 4 of 1,031 had none, so there must be a last resort that always fits; count how often it is used. A way *out* that gets no line (9 of 1,029) is a line that begins underground, which the user welcomes.
   - **The speed holds:** over every minute of a ride from line to line the average predicted speed stays within the error the user chose, for a cart that never leans and for one that leans right. **So a line's slope is chosen for its speed**, not anywhere within 1.5 degrees of the usual as in the test. (Run, two seeds, no plunges: laid as in the test, 40 to 48 percent of the minutes are more than 10 percent off without leaning and 22 to 26 leaning right, nearly all too slow. With every line dropped whose own average is more than 7 percent off, none is, and nearly as many doors get a line. A degree of slope is worth about 9 percent of speed; 1,000 degrees of winding a km cost about 5 without leaning, 3 leaning right.)
3. **Seats for switches, then the links between lines.** *(Builder, "With real switches"; doubter, "'Two or three links'".)* A switch needs about 45 m of gentle track without twist. Left to chance, choices halved: one split per 863 m of track instead of 427. Making every way point a straight of 48 to 75 m gave only one per 757 m. What nobody has tried is seats in pairs: two or three on each line, each with a seat 5 to 25 m lower on another line. `yard-1` is finding out how far a switch may be banked and tilted; keep that as a setting. *Test:* a choice about every 390 m of a ride, which is a split about every 450 m of track laid. Report how far apart the speeds are where two lines merge. **Do not go on until this holds.**
4. **The habit of a place, made of track** and not of its outline: the shaft's two spirals half a turn apart, the chasm's lines along both walls. *(Doubter, "The four kinds"; rider, "Crews are not felt".)* In the test all four kinds looked alike from the cart. A kind has to follow from the seed and the place alone: a place is tunnel ground when its draw is lower than that of every place it has a door to, and in a second pass when it has no door to such a place and its draw is lower than that of every neighbour that has none either. (Run, three seeds: the first pass makes 14 percent of the places tunnel ground, both together 20. Three in ten is about the most there can be with never two in a row, and it chains from place to place.) *Test:* the user tells the kinds apart from drawings without captions.
5. **The moments made of track:** a plunge, a spiral or a lap round a shaft (both of the user's shapes, one wherever there is room), a jump, a crest, a drop into a tight curve. *(Rider, "Jumps, humps and small drops"; the numbers of a plunge and the piece for its lip: `yard-1.md`, first ride.)* Small drops, humps and short jumps are ordinary pieces, two to four a place. A plunge is a short way down: slow run-up, fall, easy track; its height is not paid back. *Test:* it fits in nearly every place and costs no door (run with a run-up of 110 m: 45 degrees in 96 of 96 places, 60 in 88).
6. **Lanes in the mine**, once the user has ridden them on the yard: one line opens into three, and at the end they go to different lines. *(Builder, "The wide road"; doubter, "The lanes".)* *Test:* every set of lanes leads to at least two different doors.
7. *(Dropped by the user 2026-12-24: no more track further down, because a faster cart streams more rock already. In its place: a choice as often per metre at every depth.)* **Thicker further down:** more lines need more doors. *(Builder, "More lines deeper".)* *Test:* clearly more track in a cube of 100 m at 1,000 m down than the test mine's 916 m (885 at 250 m).

**Which line is kept** should be decided by what you see from the cart: at least one stay of 8 to 11 s in the place's big cave, along a wall or across it, and no narrow stretch over 12 to 15 s with nothing in it. Until there is rock, the place's outline stands in for its cave: one stay of 150 to 200 m inside it, and no stretch over 225 to 280 m outside it with nothing on the way. (Run: 231 of 257 lines can have such a stay when the choice asks for it, 97 of 256 when it does not.) `mine-2` chooses again by the picture.

**From the first line of your own code: one maths library** (`libm`), because Windows and Linux differ today from about the twelfth digit. Added later it changes every line already judged. The test compares a fingerprint with a number written down, and is run on zeus too (one heavy run at a time on this PC, long counts there; DECISIONS 2026-12-22), because the gate and GitHub's check both run on Windows. Your lines also go through older code that uses the system's functions:

- `gen/link.rs`, `gen/roam.rs` (`grade_at`, `way_home_by`) and `gen/track/speed.rs`: neither pane owns them. Change them yourself, in one small landing, and run the goldens of both crates after it.
- `piece.rs` and `turtle.rs`, which also turns the frame with glam's `DQuat::from_axis_angle`: `yard-1`'s, so ask first.
- Until all of these are changed, a difference on zeus need not be your code's.

**Each place and line carries its crew's number**, for `mine-7`.

**Count roughly how much of a ride will lie in big hollows.** Counted by the outline this comes out far too high: 44 percent there was 24 to 25 percent seen from the cart. Say so when you give the number.

## It ends in a second ride

The same kind of line, with a jump on the way, through **one rough open cave, with strangers' rails above and below it**. The rock may be the crudest thing that works. The strangers' rails reach the yard with the lanes of `yard-1` (segments that are drawn and never ridden): wait for those, and give the rails the arc length of the track they pass, because drawing goes by the distance ridden. If the lanes are not there yet, or this turns out to be much work, say so and leave the ride to `mine-2`.

## Done when

Every way in has a way on; the speed holds; the choices are there, or the user has accepted fewer; the user has ridden the first ride, and the second unless it went to `mine-2`, and said right, less or more.

Keep the website's two lists true in the same commit as the change (CLAUDE.md). A push that touches `site/` goes live at once: read "The website" in `notes/PROCESS-release.md` first. Leave `notes/rounds/places/` to `mine-2`, which needs its digging and its pictures.

## What could sink it, in this order

1. Too few choices with real switches (the count in step 3).
2. Too much winding (the first ride).
3. A way in that gets no way on (the test in step 2).

If you reach the end of what this design can do, the critics' next best was lines without places, laid crew after crew; the doubter says why.

## Beside you

`yard-1` is at work in `X:\Games\minecart` and owns the yard, the track pieces, the planner, the graph and the drawing of track. **You own new files only**, the three older ones named under the maths library, one line in `gen/lib.rs`, one in `minecart_gen/Cargo.toml`, and one entry in the yard's list of laps. For a switch use the link solver's settings (`gen/link.rs`) until `yard-1` has better ones: 20 m flat, at the radius that pulls 30 degrees at that depth's speed, which is 62 m at 250 m down.

Not this round: the rock and the timber (`mine-2`), the game's start option (`mine-3`), switches that work in the mine (`mine-4`).

# As built

## The first ride (2026-12-23)

The user's word before it was built: *"Yes, ride first"* (over two rides to compare, and over grilling first). The lap is `mine1` in the yard's list: `gen/first_line.rs`, its test in `tests/first_line_lap.rs`. **Ridden the same day.**

- **To ride it:** the Start Menu shortcut "Runaway Minecart (mine)" (`play.ps1 --lap mine1` from this worktree; made by hand on the user's word, not by `install-shortcut.ps1`). **Remove it, or point it at `X:\Games\minecart`, before this worktree goes.** Typed lines failed twice: Windows refuses scripts in a plain shell, and a long line copied from a pane carries the terminal's line break.
- Measured with the game's own track code: 870 m and 30 m of grade at each end; 1,096 degrees of turning, 1,260 a km; 50 s without a lean, at 17.8 to 20.0 m/s; pulls 27 degrees at most; never nearer than 18.4 m to itself over three laps; the rock is open round the cart all the way.
- The bends' numbers are kept with all their digits: the last bend is exactly as short as its eases allow, and rounded to three decimals it cannot be laid.
- **The verdict:** not too much; *"a slight more curvy"*, in some sections and places (DECISIONS 2026-12-23, "the mine may wind as much as it does").
- **The test mine does not give that by itself** (run, 51 lines of 700 m or more, seeds 3, 5 and 8, 250 m down, `real4.rs` with `lap.rs` printing every line): half wind less than 1,100 degrees a km, a third more than the ridden 1,260, an eighth more than 1,600. The ridden line's calmest 300 m wind about 880, its twistiest about 1,590 (worked out from its pieces).

## The generator, as far as it is (2026-12-23)

`crates/minecart_gen/src/mine/`: `places.rs` (the blocks, their kinds, the doors two neighbours agree on), `shapes.rs` (the bends and the switch, from the game's own pieces), `lines.rs` (the strangers' lines, then the links). The maths is `gen/maths.rs` (libm only, so every machine gets the same mine). Nothing in the game uses it yet.

- **To count:** `cargo run --release -p minecart_gen --example mine -- --seed 3 --n 4 --layers 2:4 --threads 5`; add `--rides 6 --km 3` to ride from place to place choosing by chance, or `--json <file>` for the numbers behind the drawings.
- **How often a real fork comes (measured, 57 km of rides over seeds 3, 5 and 8, from about 200 m down): every 390 m, about 20 seconds.** The aim is 330. By seed 385, 380 and 410. Blocked ways and lane changes are not in it. Laid track has a split about every 505 m.
- **Every way in has a way on** in the 64 places of seeds 3 and 8 counted last; a few ways out lead from nowhere (3 of 200), so nobody rides out of them.
- **Speed:** no minute of 200 was more than 10 % from the usual of its depth, never leaning or always leaning right: 0.91 to 1.07.
- **Winding, middle of the lines (seed 3):** caverns 1,516 degrees a km, chasms 944, shafts 1,144, tunnel grounds 798 (the aim there was 500: corners between the straights).
- **Why more forks are hard:** a switch needs 20 m of straight at both ends of a link and clear room between; attempts run dry because nothing that fits is clear of the other lines. Straighter lines and tighter spacing of switches both gave more; the patterns of the four kinds cost some. Shafts have fewest.
- **Shaft lines** were refused for speed, not for room: near the usual slope they fit (hence five times the tries there). That makes shafts the slowest to dig: 34 s was the worst place on seed 8, 3 to 4 s the middle one.
- **Tests:** `tests/mine.rs` (a place is the same however it is come by; lines are real pieces, end where they should, always fall and keep clear) and `a_bend_ends_where_its_plain_arc_does`.
- **The drawings for the user:** `screenshots/mine-1/index.html` in this worktree (not in git), the first two places of each kind on seed 3, without captions. The page is made from `--json` by `scripts/mine-page.py`. **Shown 2026-12-23: *"I cannot tell"*.**

## The four kinds from the cart (`impl-mine-1-b`, 2026-12-23)

The user on what was missing in the drawings: *no cave to see*, and *all the same tangle*; the next look is **from the cart**.

- **Why they looked alike, seen from the cart in rough rock:** a tunnel ground was plain at once. The other three were the same lumpy cave, because lines ran through the middle of the hole and rock had to stay there to hold them.
- **Now** (`Work::open_middle` in `mine/lines.rs`): in a shaft nothing comes inside the ring; in a chasm a line runs within 10 m of a wall or goes over at 60 degrees or more to it. A chasm's line is chosen for its time in the crack. Where a way in would get no way on, the rule is given up for that place (without this 2 rides of 12 ran into a dead end; with it none of 12).
- **Cost, measured:** a real fork every 415 m of a ride (38.6 km, seeds 3 and 8) against 390 before. Nearly all of the loss is in chasms and shafts, where links seldom fit. Speed still within 10 percent in all 135 minutes.
- **The look:** `screenshots/mine-1/films.html` (not in git), eight films without names, the first two places of each kind on seed 3. The rock is the films' of `notes/rounds/places`, not the game's.
- **Weak spots seen by the pane:** the first chasm (film C) is in the crack for only about a third of its film; chasms and shafts have few forks.
- **The verdict, 2026-12-23: all eight named rightly, *"I like them all"*.** Step 4 of Part 2 has passed its test. Now and then a ride comes back to a place it has left: next section.

## The tall cave: coming back to a place lower down (user, 2026-12-23; not built)

*"was hoping for the rare chance to at least have that second option"*, then, on the idea below, *"your idea sounds good enough"*: leave a cave, ride through one other place, come out into the same cave near its floor, the old track high above.

- **The idea:** doors still only lead down. Where a way goes from a big place A through a neighbour B to a place A2 that lies under A, the rock between A and A2 is opened, so that the two are one tall cave. The track needs no new kind of door; the digging (`mine-2`) opens the floor.
- **Counted** (`places/new-mine/back.rs.txt`; seeds 3, 5 and 8, 437 big places; A2's middle within 80 m of A's seen from above): 103 of them, about one in four, have such a way through one other place, almost none through two. The middles are about 90 m apart in height. A rider who takes every door equally often would take it from about 3 in 100 big places; at about half a minute a place that is roughly once in 20 minutes (worked out, not ridden).
- **To settle when it is built:** which pairs are joined (a place may lie under two others); that both halves are of one kind and stand over each other, since today each draws its own kind, middle and direction; lines of A near its floor, which the opening leaves without rock under them; and that every place still follows from the seed and its neighbours alone.

## The four twisty bits to ride (`--lap twists`, built and ridden 2026-12-23: *"all four stay.. everything here felt great."*)

The user's *"yes"* to one test ride with all four, one after another, a yes or no to each. **To ride:** the Start Menu's "Runaway Minecart (twists)" (made by hand; it starts this worktree's build, so **remove it, or point it at `X:\Games\minecart`, before the worktree goes**, like "(mine)"). The lap is `gen/twists.rs`, its test `crates/minecart_sim/tests/twists_lap.rs`. 2,099 m; a restart begins at the twist you had come to.

| Ridden by the cart's own step, no lean, easy mode | Long | Time | Speed | Most weight |
|---|---|---|---|---|
| Slalom: seven turns of 24 m radius, 70 degrees each way | 229 m | 12.0 s | 18.8 to 19.4 m/s | 1.7 g |
| Zigzag: four hairpins of 13 m, 20 m of straight between | 270 m | 14.6 s | 18.2 to 18.9 | 2.7 g |
| Knot: a loop of 270 degrees left, then one right, 16 m | 285 m | 15.4 s | 18.3 to 18.7 | 2.3 g |
| Corkscrew: a 32 degree plunge, then two turns of 15 m | 269 m | 13.2 s | 14.7 to 23.9 | 3.8 g |

- Nobody comes off in either mode; the track keeps 10 m from itself; no rock in the cart's way.
- **Plain tunnel, so half of what they are for is missing:** no pillars to weave round, no cave wall below the hairpins, and in the knot you do not see the track you cross. The ride judges the feel only.
- **They go into the mine at these sizes.** One highlight a place, never the same kind twice in a row, more often deeper down (DECISIONS 2026-12-23, the rest of the grill).

## The highlights in the mine (built 2026-12-24; the user has seen the films: "they all look good")

`gen/mine/highlights.rs` says which place has which; `Work::special` in `lines.rs` lays it. Slalom, zigzag, knot, big spiral, plunge (32 or 45 degrees) and corkscrew. **Jumps are not in.**

- **Which place:** places choose in turn, those with the fewest kinds to choose from first; none takes what a neighbour with a door to it has (tested). A chasm has only the plunge, straight across the crack; a shaft its own spiral; a tunnel ground slalom, plunge or corkscrew; a cavern any.
- **Where on a line:** first, with a straight for a switch before it and after it, never one within. One link of a place has it as well. Further along the line most riders had turned off before it.
- **Smaller than ridden, where the cave is too small:** a slalom has three to five main bends (ridden: five) and weaves along a gentle curve; a zigzag three or four hairpins (ridden: four). The bends themselves are as ridden, scaled with the speed at that depth.
- **After a plunge** the rest of the line may be flatter, and a line is turned down if it ends more than 12 percent too fast or presses with more than 4.6 g.

**Forks against highlights** (three seeds, about 50 km for each row, choosing by chance at each fork):

| | A choice every | A highlight every |
|---|---|---|
| Without highlights, as on main | 376 m | |
| **A switch may stand right before a highlight (chosen)** | 433 m | 1.8 km, one place in three |
| None before it | about 680 m | 1.2 km, one place in two |

- **Then the user asked for a touch more forks and a tad fewer highlights** (2026-12-24). A link now leaves first from the longest stretch of a line without a split (`Settings::bare`, 170 m; `Work::barest`), because riders went longest without a choice on a few long lines. Worked out for riders who choose by chance, six seeds, 48 places (`riders by chance` in the example; it reads higher than the rides in the table above, so compare only within this one):

| | A split every | Highlights a place |
|---|---|---|
| As in the films | 498 m | 0.34 |
| **Links from the barest stretch first, 170 m (chosen)** | 454 m | 0.29 |
| The same from 250 m, or from 120 m | 455 m, 460 m | 0.27, 0.29 |
| From 250 m, and 6 places in 10 want a highlight instead of 17 in 20 | 442 m | 0.22 |
| Only fewer places that want one | 464 m | 0.25 |

- More links wanted (`split_every` 190) changed next to nothing: no room is found for them. For many more forks the lines themselves would have to change.
- **Short of what was decided:** "about one a place" is one in three when choosing by chance. Riding towards them, 24 rides of three places met about one a kilometre.
- **"Never the same kind twice in a row" is kept between neighbours only:** where a place in between shows none, the same kind can follow (choosing by chance: 3 times among 28 highlights met; not solved).
- Nobody was stuck. Speed over a minute stayed within 10 percent of the usual on the chosen setting (189 minutes); a place takes about as long to work out as before.
- **To see them:** `screenshots/mine-1/rides.html` (not in git), three rides picked to show all six. Film maker: `notes/rounds/places/new-mine/through.rs.txt`.


## Drops, humps and jumps to ride (`--lap hops`, ridden 2026-12-24: "these felt fine at this speed", longer gaps further down)

`gen/hops.rs`, made like the twists: plain tunnel, a lap of 1,355 m, begun at 20 m/s, easy track between them. Start Menu: "Runaway Minecart (hops)", which starts this worktree. Ridden by the cart's own step with nobody leaning, in both roll modes (`sim/tests/hops_lap.rs`):

| | Sizes | Speed, m/s | Felt |
|---|---|---|---|
| Two small drops, 25 m apart | 12 degrees steeper, 18 m in, 6 m, 18 m out | 19 to 23 | wheels stay on; 1.9 g at the foot |
| Two humps, 15 m apart | 9 degrees up, 16 m; over in 20 m | 19 to 20 | wheels stay on; 1.7 g |
| Big hump | 14 degrees up, 20 m; over in 13 m | 18 to 19 | 1.2 s in the air, 1.1 m up |
| Jump over missing track | lip 18 degrees, 14 m; 7 m without rails | 17 to 19 | 0.9 s in the air, 0.4 m over the line of the track |

- **A cart that leaves the lip slower than 13.5 m/s falls short**, so only braking on purpose does it. The HUD says not to brake.
- **A test lap now leaves the rails out over a gap** and raises the roof over a flight: the planner checks a lap's flown pieces as it does the game's (`planner.rs`, the yard's branch of `extend`). Until then a `Piece::Jump` on a lap had its rails drawn.
- How often each comes was not said again. Decided before: two to four small drops and humps a place; the jump as one of the special stretches.

## Drops, humps and jumps in the mine (built 2026-12-24)

- **The big hump and the jump over missing track are special stretches** (`Highlight::Hump`, `Highlight::Jump`; `Fall::hump`, `Fall::jump` in `gen/mine/shapes.rs`): in caverns and tunnel grounds both, over a chasm the jump, its gap in the middle of the crack.
- **Longer gaps further down** (the user): the lip goes from 14 degrees at the top towards 28 (18 at 350 m, 23 at 1,500 m) and the gap is always the same share of a cart's flight, that of the 7 m they rode. So 6.4 m at about 250 m down, 10.5 m at about 1,450 m, and the same margin everywhere: a line is only kept if a cart a tenth slower than the slowest that never brakes clears it, and one an eighth faster than the fastest lands before its run-out ends (`flights_fit`).
- **Small drops and humps** (`gen/mine/small.rs`) go last, into straights that no switch and no special stretch needs, so they cost no fork. Each begins and ends on its straight; nothing else moves. They are as sharp as ridden for the speed there; the angle is as large as the straight has room for: humps 4.5 to 9 degrees (ridden: 9), drops 6 to 12 (ridden: 12, which needs 69 m here; most are 6 to 8).
- **A mistake of the day before, mended:** a special stretch was recorded 16 to 30 m too far along its line, so a switch could stand in its first metres. A test holds it now.
- **Counted** as in the second table above (six seeds, 48 places): a split every 430 m (454 before), 0.34 special stretches a place (0.29), 0.8 small drops and humps a place, one every 740 m; two humps to a drop. **Short of the two to four a place that were decided:** switches need the same straights, and the user asked for forks first. More would mean longer straights, so less winding, or fewer forks.
- Tests: `gen/tests/mine.rs`; `sim/tests/mine_lines.rs` rides every hop of 16 places with the cart's own step, a tenth slower, as usual and a tenth faster.
- **To see them:** `screenshots/mine-1/jumps.html` (not in git): a jump of 7 m in a cave near the top, one of 10.5 m far down, one over a chasm. Film maker as before (`notes/rounds/places/new-mine/through.rs.txt`); the films' `timber` in `film.rs` also skips points whose `st` is negative, which are those over a gap.

## Lanes in the mine (built 2026-12-24; the user has seen the films: "this is fine")

The user (DECISIONS, the same day): *"one lane leaves and the total is down to 2, then maybe another one joins and it's up to 3... or maybe enough leave to bring it back to one lane... variation"*; now and then, about 300 m, two or three changes of lane, mostly in tunnel grounds, sometimes across a cavern.

- **Lanes are lines of the place** (`gen/mine/lines/road.rs`), not a piece: a straight of 240 to 300 m is laid through the place first, at the usual slope (a dead straight of about 300 m fits nearly every place, 232 at the worst). The middle lane comes from a door and goes to a door; one or two more join it at 2.7 m, from a door where one is in reach, else split off the middle one; each leaves to a door of its own, else runs back into the middle one. At least one besides the middle leads elsewhere, else no lanes are laid. Doors go to the lane on their own side: at random, 13 of 133 found a way out.
- **Which straight:** 2,400 are drawn, those that most doors can reach at a usual slope are tried first, and the longest of the first four that work is kept. A tunnel ground's axis follows its lanes.
- **Changes of lane** (`Line::change`, 36 m) at the same metre for all lanes, every 100 m near the top to 60 m from 1,200 m down, and 58 m from where the middle lane's own ties are shared. **Closed lanes** (`Dug::stops`) 40 m after the points, never all, and never one whose own way out would be lost by it.
- **While lanes are laid, tracks may come as near as 2.6 m by them**; every line after that keeps the usual 4.4. No other switch, hop or special stretch stands on a lane.
- **How often:** 15 of 20 tunnel grounds have them (seeds 3 and 5, 200 to 350 m down), 3 of 8 caverns (3 in 10 try). Two or more tracks run fully side by side for 101 to 168 m, about 40 m more at each end where they split or join: shorter than the 300 m that were put to the user. Most common: one, two, three, two, one.
- **What they cost, tunnel grounds only, the same places with and without:** a fork every 447 m, 385 without; 1.9 special stretches in 20 places, 6.7 without. In eight caverns, three of them with lanes: a fork every 414 m, 380 without. Laying more side tracks (`split_every` 180, `bare` 110) won nothing back: there is no room for them. Changes of lane are not in these counts; the user counts them as forks too, and with them it is a choice every 332 m in tunnel grounds.
- **Tests:** `lanes_run_side_by_side_and_lead_apart` (seen to fail on a stop 10 m too far, on lanes that all lead to one place, on all lanes closed at once).
- **To see them:** `screenshots/mine-1/lanes.html` (not in git).
- **Not done:** no lane begins or ends in the middle of the stretch but where a door allows it; the cart has not ridden these (the yard's lanes are the same pieces); a stop is a place in a list, not yet anything in the game.

## A choice as often at every depth (2026-12-24)

The user: the distance between choices, not the time, stays the same from the top down, and no more track further down (DECISIONS). Forks and places to change lanes counted together.

- **It was never the depth, it was the kind of place.** Caverns had a choice every 378 m near the top and every 377 m far down; chasms 433 and 505; shafts practically none far down (one in 5.5 km). A window with more shafts in it looked like a poorer depth, and the pane had first told the user so.
- **Why:** `join` threw a link away unless a fifth of it followed the pattern of the place. A link beside a chasm or round a shaft lies in the rock and never does. For those two kinds it is not asked any more; `open_middle` still keeps their middles free (stills of one of each looked at: they look as before).
- **Now** (36 places a depth, seeds 5 and 8): a choice every **387 m** at 200 to 350 m down, **420** at about 1,000 m, **403** at about 1,900 m. Track a place: 3,070, 3,010 and 2,960 m, so no more further down; about 5 percent more than before near the top.
- **Left: shafts**, still only a choice every 560 to 2,100 m by window (few places, so rough). A line winds in one steady bend there, and a switch needs 20 m of straight. The user: *"fine for now"*.
- `examples/mine.rs` prints it by kind ("choices"); `--only Chasm,Shaft` digs those alone.

## The same mine on every machine (2026-12-24)

- **Measured first:** 36 places (seeds 3 and 5, about 250 and 1,000 m down) dug on Gaia (Windows) and zeus (Linux) already had the same lines: as many, each of as many pieces and as long to the millimetre. Every line differed in its last digits, which one day flips a choice.
- **Mended:** the pieces, the turtle and the speed model (`gen/track/piece.rs`, `turtle.rs`, `speed.rs`) use `gen/maths.rs` too. Now all 36 are the same **to the last digit**, rails included, and by that same measure as they were before. The roads of today's game are unchanged (its goldens, both crates).
- **`link.rs` and `roam.rs` were left as they are:** the new mine does not use them (they are the old lattice's). But `link.rs` and `twists.rs` worked out the balancing bank themselves, with the system's `atan`, and took `bank_for`'s off it: a hair below nothing, which a bend refuses (the gate caught it, eight of the lattice's tests). All of them now call `track::balanced`. So was the rest of today's planner: today's game may still differ between machines.
- **The test:** `the_same_mine_on_every_machine` in `gen/tests/mine.rs`, one place of each kind, one of them far down. Seen to fail with the system's sine put back in one spot. The gate runs it on Windows; since `env-retro-5` GitHub runs it on Linux and macOS (an Apple processor) too, at every push to main. To know before a landing, run it on zeus, from Git Bash in this folder:

```
tar -cf - Cargo.toml Cargo.lock rust-toolchain.toml crates | ssh carsen@10.0.0.1 'mkdir -p ~/minecart-mine1 && cd ~/minecart-mine1 && rm -rf crates && tar -xf - && ~/.cargo/bin/cargo test --release -p minecart_gen --test mine'
```

## What is not in it

- **A line that climbs on its momentum**, up to about 8 m (decided 2026-12-23: "may", now and then): not built. Only the humps and the ramps of jumps go up.
- **Level crossings:** `mine-4`, with the switches. The speeds of two lines where they meet were not looked at either.
- **Short of what was decided:** a special stretch in about one place in three, not in each; small drops and humps a bit under one a place, not two to four; lanes side by side for 101 to 168 m, not 300; hardly a choice in shafts. The user has been told each and let it stand, shafts "for now".
- **The same kind of special stretch can come twice in a row** where a place between shows none.
- **Nobody has ridden a line of the generator in the game but the first one**; its special stretches, hops and lanes were ridden as laps of their own.
- The Start Menu's "(mine)", "(twists)" and "(hops)" start this worktree: remove or re-point them before it goes.
