# `mine-1`: the mine's tracks

The hand-off to `impl-mine-1`, written by `impl-w2-e` on 2026-12-23. The pane works in its own worktree; the user chose **Opus 5.6 at high effort** for it. The plan around it is `notes/PLAN.md`. **Nothing here has been built in the game or ridden.** The numbers of the test mine are measured, for seed 3 at 250 m down. The remedies in Part 2 are mostly critics' proposals that nobody has run.

## The job

Lay the tangle of the films with the game's own track, so that every line can really be ridden. No caves yet, except one rough one at the end.

**The user, 2026-12-23**, on the two ride films: *"The vibe and the mystery and the spaghetti and the busyness... it's all there ✨ and it's perfect"*. And on what the mine is:

> In my mind this is a crazy mine where random tracks were built in ways that don't always make sense, but sometimes also being arranged in sensible ways. Almost like some hybrid between a roller coaster and a mine.

> I would come into a more open cave where I see other tracks above me that I didn't come from, or tracks below me that I don't see a way to (the mystery).. I might cross over or under those other tracks or pass under tracks I've already been on...

> the tracks should vary in different areas of the mine, spaghetti is found more in large caverns but other sections might have more parrelel track and manmade tunnels... not that large caverns can't also have parralel track.

Every line works, however odd its route. The same mix at every depth, only harder, *"but the spaghetti can get more intense"*. Depth sets *"the average predicted speed range with some error"*, not the steepness.

## Read first

1. `CLAUDE.md`, `notes/PROCESS.md`, `notes/STATUS.md`, `notes/PROCESS-gaia.md`, `notes/PROCESS-playtest.md`, "The website" in `notes/PROCESS-release.md`, then `notes/PLAN.md`.
2. `notes/rounds/W2-third-look.md` (the design) and `notes/rounds/W-requirements.md` (what must hold).
3. `notes/rounds/places/README.md`: the programs behind the films, how they work, how to run them, what is wrong with them. Then `places/critics/`: the builder first.
4. DECISIONS, all of 2026-12-23, and of 2026-12-22 the entry on other machines: one heavy run at a time on this PC, long counts on zeus.
5. The section `mine-1` of `notes/OPEN_QUESTIONS.md`, whose questions belong to your grill, and the rows "The world on paper" in `notes/rounds/plan-audit.md`.
6. Watch the films: `X:\Games\minecart\screenshots\w2e\index.html` (not in git).

Paths here: `gen/` is `crates/minecart_gen/src/`; `places/` is `notes/rounds/places/`.

## Part 1: the ride first

**One line of the mine that nobody picked, 870 m and about 48 seconds, in a plain tunnel**, as a lap of the test yard.

This ride comes before the grill on purpose: it answers the grill's main question. The test mine winds about 1,250 degrees a km; today's game about 520. The user has seen it and not felt it, and everything after rests on it. Tell them so and get their word before you build.

- **The line is there:** `places/real-bends/first-ride.txt`, 13 of the game's own pieces, written by `real4.rs` with `--lap 1`. The rule was fixed first: the first line of 700 m or more that can be laid in real pieces, winds as the mine does, and stays 8 m or more from itself.
- **What the lap still needs:** a grade from the yard's 3 degrees to the line's 6.3 and back. The line falls 96 m.
- **The yard's list of laps is `yard-1`'s first job.** Get your entry ready in your own example, wait for the list to reach `main`, and tell `yard-1` before you touch `gen/yard.rs` (`scripts\tell.ps1`).
- The user's shortcuts start `yard-1`'s build. Yours starts with `.\scripts\play.ps1` from your worktree: give them the line to type.

**Ask: too much winding, right, or too little?** Say how much this stretch winds beside today's game.

- *Right, or too little:* go on as below. If too little, let it wind more where the spaghetti thickens.
- *Too much:* larger places (about 300 m; the test program's `--box`), a limit near 850 degrees a km (`--turn`), or about one line in three crossing a place from side to side, falling about 22 m, instead of winding down in it (that needs a second kind of door). All three are guesses. Choose a line again by the same rule and let them ride it.

Part 2 stays with this pane while its context is whole. Once it has been summarized, Part 2 goes to `impl-mine-1-b`, on the user's word.

## The grill, after that ride

- **How often a choice?** The user called one about every 390 m *"probably fine"*. In the test, caves looked smaller where there were more links, probably because of them (halls looked big 38 % of the time with two or three links a place, 27 % with eight). They have not been told that the two may pull against each other. Recommended: keep the 390 m, put the forks inside the big caves where you see both ways go, and win the space back when the rock is dug.
- **What kinds of place, and how often?** Drawn, not told: spaghetti caverns; chasms with lines along both walls and bridges between them; a shaft with two strangers' lines winding down it; tunnel grounds with single drifts and lanes. Recommended: about 4, 2, 1 and 3 in ten, and never two tunnel grounds in a row. A kind has to follow from the seed and the place alone: for example, a place is tunnel ground when its draw is lower than that of every place it has a door to (reasoned, not run).
- **How large is "some error"?** Recommended: the average over any minute within 10 percent of the usual speed at that depth, 15 in a minute with a plunge. (Worked out: one plunge raises its minute by 4 to 11 percent, near the top by up to 14.)
- The parked questions of your section. First of them: may a line climb a little on its momentum, and how often do spirals, switchbacks and ovals come?

## Part 2: the generator on real bend shapes

New files in `minecart_gen` (`places.rs`, `lines.rs`) and an example that draws and counts. Each step has its test before the next. **Run the count of step 3 again after every later step: each of them changes the lines.**

1. **Places and doors.** A door fixes a spot, a heading, a height, a slope and a lowest and highest speed. The slope is the usual one of its depth, because `link::solve` knows no other. Doors that ran into each other cost the test 25 seconds in its worst place. The builder's remedy: a door gives way to any other possible door of its two places with a lower draw, *whether or not that one stands itself*. Without that last clause a place depends on its neighbour's neighbour, and so on without end. *Test:* a place worked out alone, in two different windows and in another order comes out the same; no two doors run into each other.
2. **Strangers' lines**, searched with a table of real bend shapes, not with bare bends that are swapped afterwards: swapped ones swing 4.5 to 5 m off their way, and only 4.4 m is kept clear. `link::solve`, called with `roam: false`, closes the last leg into the door. *Test:* **every way in has a way on.** With real bends 4 of 1,031 had none, so there must be a last resort that always fits; count how often it is used. A way *out* that gets no line (9 of 1,029) is a line that begins underground, which the user welcomes.
3. **Seats for switches, then the links between lines.** A switch needs about 45 m of gentle track without twist. Left to chance, choices halved: one split per 863 m of track instead of 427. Making every way point a straight of 48 to 75 m gave only one per 757 m. What nobody has tried is seats in pairs: two or three on each line, each with a seat 5 to 25 m lower on another line. `yard-1` is finding out how far a switch may be banked and tilted; keep that as a setting. *Test:* a choice about every 390 m of a ride, and no worse than a split per 450 m of track laid. Report how far apart the speeds are where two lines merge. **Do not go on until this holds.**
4. **The habit of a place, made of track** and not of its outline: the shaft's two spirals half a turn apart, the chasm's lines along both walls. In the test all four kinds looked alike from the cart. *Test:* the user tells the kinds apart from drawings without captions.
5. **The moments made of track:** a plunge, a spiral or a lap round a shaft (both of the user's shapes, one wherever there is room), a jump, a crest, a drop into a tight curve. Small drops, humps and short jumps are ordinary pieces, two to four a place. A plunge is a short way down: slow run-up, fall, easy track; its height is not paid back. Its numbers and the piece for its lip are in `yard-1.md`, first ride. *Test:* it fits in nearly every place and costs no door (in the test 96 of 96 places took one).
6. **Lanes in the mine**, once the user has ridden them on the yard: one line opens into three, and at the end they go to different lines. *Test:* every set of lanes leads to at least two different doors.
7. **Thicker further down:** more lines need more doors. *Test:* clearly more track in a cube of 100 m at 1,000 m down than the test mine's 916 m (885 at 250 m).

**Which line is kept** should be decided by what you see from the cart: at least one stay of 8 to 11 s in the place's big cave, along a wall or across it, and no narrow stretch over 12 to 15 s with nothing in it. Until there is rock, the place's outline stands in for its cave: one stay of 150 to 200 m inside it, and no stretch over 225 to 280 m outside it with nothing on the way. `mine-2` chooses again by the picture.

**From the first line of your own code: one maths library** (`libm`), because Windows and Linux differ today from about the twelfth digit. Added later it changes every line already judged. The track pieces use the system's own functions and belong to `yard-1`: ask before `turtle.rs` or `piece.rs` changes. The test compares a fingerprint with a number written down, and is run on zeus too, because the gate and GitHub's check both run on Windows.

**Each place and line carries its crew's number**, for `mine-7`.

**Count roughly how much of a ride will lie in big hollows.** A quarter to a half is the user's hard requirement. Counted by the outline this comes out far too high: 44 percent there was 24 to 25 percent seen from the cart. Say so when you give the number.

## It ends in a second ride

The same kind of line, with a jump on the way, through **one rough open cave, with strangers' rails above and below it**. The rock may be the crudest thing that works. The strangers' rails reach the yard with the lanes of `yard-1` (segments that are drawn and never ridden): wait for those, and give the rails the arc length of the track they pass, because drawing goes by the distance ridden. If the lanes are not there yet, or this turns out to be much work, say so and leave the ride to `mine-2`.

## Done when

Every way in has a way on; the choices are there, or the user has accepted fewer; the user has ridden the first ride, and the second unless it went to `mine-2`, and said right, less or more.

Keep the website's two lists true in the same commit as the change (CLAUDE.md); a push that touches `site/` goes live at once. Leave `notes/rounds/places/` to `mine-2`, which needs its digging and its pictures.

## What could sink it, in this order

1. Too few choices with real switches (the count in step 3).
2. Too much winding (the first ride).
3. A way in that gets no way on (the test in step 2).

If you reach the end of what this design can do, the critics' next best was lines without places, laid crew after crew; the doubter says why.

## Beside you

`yard-1` is at work in `X:\Games\minecart` and owns the yard, the track pieces, the planner, the graph and the drawing of track. **You own new files only**, one line in `gen/lib.rs`, one in `minecart_gen/Cargo.toml`, and one entry in the yard's list of laps. For a switch use the link solver's settings (`gen/link.rs`) until `yard-1` has better ones: 20 m flat, at the radius that pulls 30 degrees at that depth's speed, which is 62 m at 250 m down.

Not this round: the rock and the timber (`mine-2`), the game's start option (`mine-3`), switches that work in the mine (`mine-4`).
