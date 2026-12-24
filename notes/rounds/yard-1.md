# `yard-1`: plunges, lanes and switches on the test yard

The hand-off to `impl-yard-1`, written by `impl-w2-e` on 2026-12-23. You work in `X:\Games\minecart` on `main`; the user chose **Opus 5.6 at high effort**. **Nothing here has been built in the game or ridden by the user.** Facts about the code were read and checked by a second reader. "Worked out" means sums; "run" means ridden by the game's own cart step outside the game.

**Read now, and no more than this:** `notes/PROCESS.md`, Phase and Next step in `notes/STATUS.md`, `notes/PROCESS-gaia.md`, the grill skill, this page, and the section `yard-1` of `notes/OPEN_QUESTIONS.md`. Each part below names what to look up when you get there. The long files (DECISIONS, W-requirements, PLAN, the findings) are for looking things up, not for reading through.

**Three looks in one round, on purpose:** the user asked for one pane for this step. Stop after each ride for their verdict, then go on here while your context is whole. Once it has been summarized, the next ride goes to `impl-yard-1-b`, on the user's word (PROCESS, "Handoff").

Paths: `gen/` is `crates/minecart_gen/src/`, `app/` is `crates/minecart/src/plugins/`, `sim/` is `crates/minecart_sim/src/`.

## The job, in the user's words (2026-12-23)

> yes, start with the lanes and plunges on the test yard. lets also run tests on switches, I believe we can make them more generous. they have to be "flat" in the sense that they don't twist or bend/change grade, but I think they can have a (consistent) grade and even a bank. we want to find the maximum bank, and see if there should be a maximum grade.

**The lanes:**

> multiple track segments in parralel could have the timbered frames (a set) cover them all at once (instead of just one track at a time)... we can also have these sections have lots of crossover type choices with lots of obstacles.

*"easier or harder depending on the depth"*. Their obstacles are the game's own (*"we have our own obstacles"*), with *"more variation"*.

**The plunges:** *"I think we should allow the plunges to be as steep (if not steeper) than they are in the game today already"*, and of the 32, 45 and 60 degree ones in the films: *"All three heights of plunges are fine as well"*.

**And over all of it:** *"We are trying to make a fun game remember haha"*.

**The look of anything new is the user's to design**: ask, and draw what they say. No pane invents an obstacle or takes one from someone else's work.

## The grill, before any code

**The first two are answered (2026-12-23): one placeholder, a buffer stop across both rails, in any lane; the variety is a later round's** (DECISIONS, "one placeholder in the lanes"). It overrules what stands below about beams, spurs, missing rails, rockfalls and jumps in the lanes. The third is answered too: a level crossing with one connecting curve, as the user drew it, goes into the third ride (DECISIONS, "the level crossing with a connecting curve").

- **What varies in the lanes' obstacles?** Recommended: which of the game's obstacles comes, in which lane, on which side, how close together, and whether one or two lanes are closed at once, never all three. New looks are their own round.
- **Which obstacle in which lane?** Recommended: a missing rail or a closed lane (its rails end at a buffer stop and begin again behind it) in any lane; beams and rock spurs in the outer lanes only, because they hang from the tunnel wall. A rockfall or a jump beside an open lane needs work first (second ride). If the user wants more in the middle, they say how it stands there.
- **Junctions.** The user has named two ideas: the double crossover, which is your lanes, and a level crossing with *"side channel routes"*, which nobody has drawn. Ask what the second looks like and whether there are more. What can be ridden here goes into the third ride, the rest to `mine-4`.

**Ask this one after the third ride, not before:** on a tilted switch, should a cart whose rider does nothing roll down to the low side, or keep to the default way? Decided so far: no lean means the default way, in a curve too (DECISIONS 2026-12-12 and 13). On a bank today's arithmetic gives the low side from about 7.5 degrees. Say that the low side would change a decision, and build it so that both can be ridden.

## Groundwork

*Look up: `notes/rounds/yard-1-findings.md`, section 4.*

**First, before the plunges, and landed at once** (`mine-1` waits for the list):

- **The yard's laps as a list, chosen by name with one start option.** Today each lap is a branch in `yard::lap()` with its own flag. A new lap becomes one entry; the old flags keep working. **Each entry names its start speed:** the yard starts every run and every new try at 8 m/s (`PlanParams::yard`), and the plunges and `mine-1`'s ride need 20 (`PlanParams::curves`).
- **Stations made of several pieces.** The planner's yard branch lays one piece and returns before any switch or obstacle code (`gen/track/planner.rs:982`).
- **The wall of rock drawn across an open track.** The user rode through it on 21 December (`--curves1`, seed 1, 2,362 m), and it can strike any lap. **The cause is found** (replayed outside the game, not mended). A piece of track laid while a chunk it touches is being meshed marks that chunk for another go (`app/terrain.rs:634`). When the old mesh lands, `place_chunk` wipes the mark (`:987`), and the old mesh is cached under the new track's key (`:931`). Mend both: clear the mark only where a mesh is started or taken from the cache, and store a finished mesh under the key it was started with. With only the first, the old mesh comes back from the cache. To check: that lap, the second time round.

**After the first ride, before the lanes:**

- **A lap holds a switch with its ways, an obstacle, and a *closing piece*** that brings the track back to the lap's slope, heading and no bank from wherever it really is. It also makes every way equally long **and of equally many pieces**: laps, stations and captions go by the distance ridden (`lap_of`), but the next piece by the count of pieces laid on that way (`planner.rs:985`). A change of lane is about 0.2 m longer than going straight on.
- **No more than two open choices at once.** That limit sits behind the point where the yard's branch returns; without it the open ends multiply. Hold an end back in `extend_all` itself (`planner.rs:956`): it loops until every live end has reached its goal, so a branch that lays nothing makes it run for ever.
- New laps get their own small test file, like `crates/minecart_gen/tests/curves_lap3.rs`. The yard's old test says there are no switches and no obstacles; leave it for the old lap.

## First ride: plunges

*Look up: the findings, section 5. The films: `X:\Games\minecart\screenshots\w2e\index.html`, part 4 (not in git). Before you hand over a build: `notes/PROCESS-playtest.md`.*

32, 45 and 60 degrees, each **after a slow, nearly level run-up**, so that you see it coming, with easy track after the foot. The 45 degree one also once straight from the usual speed, to compare.

For 350 m down, usual speed 19.2 m/s. At the lip 9 to 14 % of the weight is left, at the foot it is about 4 g (run):

| | Run-up | Speed at the lip | Lip / straight / foot | Falls | Speed at the foot |
|---|---|---|---|---|---|
| 32° | 110 m at 1.5° | 15.2 m/s | 23 / 25 / 15 m | 25 m | 24.0 m/s |
| 45° | 110 m at 1.5° | 15.2 m/s | 36 / 12 / 23 m | 33 m | 26.5 m/s |
| 60° | 160 m at 1.0° | 13.1 m/s | 55 / 6 / 37 m | 58 m | 31.4 m/s |
| 45°, no run-up | none | 19.2 m/s | 49 / 0 / 25 m | 33 m | 28.1 m/s |

- **The lips belong to a new piece whose bend eases off as the cart speeds up**, with the 6 m of easing at both ends that every piece has (`EASE_LEN`, `gen/track/piece.rs`). The films had no easing and so were shorter. **Laid that short with the easing, the cart leaves the rails** at the 32 and 45 degree lips and the 9 m foot presses nearly 7 g (run). Today's `Grade` bends at one steady rate: from 15.2 m/s it needs about 28 m to 32 degrees, two in a row about 57 m to 45, and it cannot do 60.
- **A cart 10 % too fast** hops up to 6 cm at the first three, half a metre at the one without a run-up (run).
- **The lap falls at 6.1 degrees**, which holds 19.2 m/s (the yard's own 3 degrees hold 12.6). Leave about 330 m of it after the 32 degree plunge, 430 after the 45 and 550 after the 60 before the next run-up. After only 100 m the cart reaches the next lip at 17 to 20 m/s and flies.
- **Keep them in solid rock**, on cribs. Trestle legs stand square to the track and would lean 45 degrees on a 45 degree plunge; that is `yard-2`'s.
- **Look at:** the camera at the lip and the foot, and the cribs and ties, never yet seen steeper than about 32 degrees.
- **Ask the user:** which stay, whether the run-up is right, whether steeper is wanted.

## Second ride: lanes

*Look up: DECISIONS 2026-12-23, "one timber set over several tracks"; `W-requirements.md`, items 41 to 43.*

Three tracks 3 m apart under one timber set, with many places to change over. One stretch easy, as near the top; one hard, as deep down.

**First, bare:** two tracks, one change of lane, no timber, no obstacle. Nothing walled up, nothing drawn twice. If the approach fails, stop and tell the user.

- **The graph is a tree**: a segment has one parent, so lanes cannot run together again. A way round it that is *read in the code and not tried*: a segment marked `stub` is drawn and carved and never ridden, and walled up only if it ends dead. So the lanes beside you can be such segments with open ends. After a change of lane the cart rides its own copy of the next lane, which must not be drawn, carved or timbered again: that needs a new mark, "ridden, not drawn". Each obstacle then stands twice: on the drawn lane to be seen, on the ridden copy to be hit (the cart tests only the hazards of the segment it is on, `sim/lib.rs:568`). Do not build the general net here; that is `mine-4`.
- **The game does not draw where a change of lane ends**, nor the crossing in the middle of a double crossover. Broken rails and shared ties exist only between the ways of one switch (`Siblings`, `app/track.rs:625`, `:752`, `:1609`). Let the yard say which tracks part and meet where, and draw those ends from that. This belongs to the bare test: it is work to do, not the failure that stops you.
- **The lane you leave must stay open.** Today the way not taken is cut to 120 m and closed with rock.
- **One owner draws one wide set over all three.** Today no set stands within 5 m of a sibling track, and past the switch's first piece the game no longer knows the neighbour, so single sets would stand through each other.

Sizes to start from (worked out): posts about 4.8 m either side of the middle lane and a beam of about 10 m, under the user's limit of 12 m for one timber. A change of lane is 24 to 34 m long for a firm lean at 15 to 21 m/s, and 31 to 43 m for an easy one of about 2 seconds.

**How far apart the obstacles stand.** On a yard lap nothing checks any of this.

| Between two things to dodge | 100 m down | 350 m | 1,000 m |
|---|---|---|---|
| Same lane, other side, as close as today's game ever sets them (time to change wheels) | 28 m | 26 m | 25 m |
| The same, plus the time to react: a start for the easy stretch | 72 m | 60 m | 52 m |
| With a change of lane between, before a missing rail | 80 to 90 m | | |
| The same, before a beam or a rock spur, which need 1.5 s of steady track in front | 95 to 105 m | | |

Each must be in sight for the time to react (2.4, 1.7 and 1.3 s; 0.8 s more for a beam). End an obstacle 40 m before a crossover's point, as the game does: a cart on two wheels counts as a full lean there and picks the lane by itself.

**Which of the game's obstacles work beside an open lane** (only the buffer stop is used this round; the rest is for `obstacles`):

| Obstacle | In a lane |
|---|---|
| One rail missing | Any lane, as it is |
| Buffer stop | Drawn only where a track ends (`app/hazard_dress.rs`, `ending`): the lane is cut in two there |
| Beam, rock spur | Outer lanes, on the wall's side |
| Rockfall | Needs work: the neighbour's open tunnel cuts it away (`gen/density.rs`, `plugged`). In the middle lane nothing is left to see, and the cart still crashes there |
| Full gap | Needs work: it is a jump, which lifts its lane 2 to 8 m, and its pit undermines the next one |

**Rules that hold here:** there is always a way through, and you see it in time to lean. An obstacle never forces a lean against a turn.

- **Ask the user:** how close together the things in the way may come, near the top and deep down; whether three lanes is right; what they would like to see in the way. That last answer starts the `obstacles` round.

## Third ride: switches

*Look up: the findings, sections 1 to 3; DECISIONS 2026-12-21, "turns and banking are one formula" and "after riding the third curves lap"; `W-requirements.md`, items 22, 30, 32 and 34; `notes/rounds/W2.md`, "the curves to feel", for how laps with captions were built.*

The same switch on growing banks, then on growing grades, then both. The caption names the numbers. Usual speed about 20 m/s (slope 6.5 degrees).

**What keeps a switch flat today** is not the cart. It is the piece (`Piece::Fork` has its bank written as 0), the planner's gate (no bank at the point) and the turtle, which turns about the world's vertical: two tracks laid on a 20 degree bank would lie 0.57 m apart in height where their ties part. A steady grade is not forbidden at all.

**To build:** a way out of a switch that turns inside its own tilted plane (a change in `gen/track/turtle.rs`, not only in `piece.rs`); a stretch before it that rolls into the bank and holds it; a roll-out on each way; the switch stand tilted with the track.

**What the sums say to expect:**

| Bank, on straight track | What happens |
|---|---|
| 7.5° | With no lean the cart takes the way on the low side, if there is one. A curve to the high side is not taken |
| 12 to 28° | Somewhere here the wrong-way tilt on the high side gets to be too much (12 was fine at 20 m/s, 28 *"just a tiny bit too intense"*) |
| 15° | Easy mode lifts wheels with no lean |
| 39° | Physical mode lifts, then tips, with no lean |
| 44° | A full lean no longer reaches the high side |

So a switch with one way to each side is probably limited near 20 degrees, and one whose curve goes to the *low* side may go to 30 or 40. In a banked turn what counts is the pull past the bank, so it may go further still.

- **A grade does not trouble the choice; it makes the cart faster.** Lay the curve from the speed at the point: a 71 m curve would pull 40 to 50 degrees at the foot of 25 m of 30 degree track.
- **After a tilted switch the two ways differ in slope** (20 degrees of bank on 6.5 of slope: 1.7 and 11 degrees after 20 m). Hence the closing piece.
- **A bank over 12 degrees or a slope over 8 puts the track on timber**, and two sets of cribs then stand through each other at the switch. Tell the user before the ride; the frame that mends it is `yard-2`'s.
- **A ladder to start from**, 18 stations: flat (2); curve to the low side at 10, 20, 30, 40 degrees; to the high side at 10, 20, 30; one way to each side at 10, 20, 30; two in a banked turn; grades of 10, 20, 30 with no bank; 20 of both. Ride it in **both modes**: Physical has ridden none of the curves laps.
- **Ask the user:** the most bank for each of the three kinds, whether a grade needs a limit, the question about doing nothing, and whether a choice should lock earlier or later than it does (they set that aside on 2026-12-16: *"I'll probably want to adjust it slightly"*).

## Done when

The user has ridden all three and said: which plunges stay; how close together the things in the way may come in the lanes, near the top and deep down; the most bank of a switch, by kind; whether there is a most grade. Write the answers to DECISIONS and the numbers to `W-requirements.md` (22, 30, 32, 34). `mine-1` takes them over as its settings.

Keep the website's two lists true in the same commit as the change (CLAUDE.md). A push that touches `site/` goes live at once: read "The website" in `notes/PROCESS-release.md` first.

## Not this round

- A plunge or lanes over a hollow, plumb legs, the wide frame at a switch: `yard-2`.
- New obstacles: `obstacles`. Real merges and the net: `mine-4`. Anything of the mine itself: `mine-1` to `mine-3`.

## Beside you

`mine-1` works in its own folder on new files only and needs your list of laps: land that first and tell it (`scripts\tell.ps1`). You own `gen/yard.rs`, `gen/track/piece.rs`, `turtle.rs`, `planner.rs`, `graph.rs`, `gen/density.rs`, and the app's `track.rs`, `frames.rs`, `ballast.rs`, `terrain.rs`, `hazard_dress.rs`, `hud.rs`. `main.rs` takes the start option, in one small landing.

If your context runs low, hand over right after a ride the user has judged, not in the middle of one.

# As built

## Groundwork (2026-12-23)

- **The laps are a list:** `LAPS` in `gen/yard.rs`, chosen with `--lap <name>` (a wrong name prints the list): `yard`, `reaches`, `curves1`, `curves2`, `curves3`. The old flags are other names for the same (`--curves` is `curves3`). A new lap is a function that returns a `Lap` and one `LapEntry` with its name, a line about it and its start speed; ride it with `PlanParams::lap()`.
- **How a lap is built:** `Lap::new(slope in degrees)`, `push(piece)`, and `mark(words, run_up, pieces)` for a thing to ride made of several pieces. The HUD names the marks ("lap 1, next: curve 3 of 6: ..."). The last piece must come back to the lap's slope; `every_lap_of_the_list_can_be_repeated` checks it for every entry.
- **`--station <n>`** also begins a lap at its n-th mark, except on the three curves laps, which ease to their slope first.
- **The wall of rock across the track is mended** in `app/terrain.rs`, both halves: only starting a mesh (or taking one from the cache) clears the mark for another go, and a finished mesh is stored under the key of the rock it was begun from. `track_laid_while_a_chunk_is_meshed_is_dug_out_of_it` replays the race; it fails with either half taken out. **Not yet ridden:** `--lap curves1`, seed 1, 2,362 m, the second time round.

## First ride: the plunges (built and ridden 2026-12-23: *"all four plunges stay"*)

**How to ride:** the Start Menu's "Runaway Minecart (plunges)", or `.\scripts\play.ps1 --lap plunges`. `--station <n>` begins before the n-th plunge. A lap is 3,174 m, falls about 415 m and takes a little over two and a half minutes (both worked out).

- **The piece** is `Piece::Plunge` (`gen/track/piece.rs`): a lip whose bend is laid from the cart's speed and eases off as it runs faster, a straight, and a foot that presses evenly. The lap is `gen/yard/plunges.rs`.
- **Ridden by the cart's own step** (`crates/minecart_sim/tests/plunges_lap.rs`; nobody leans or brakes; the easy and the Physical mode differ by 0.2 m/s at most):

| | Lip / straight / foot | At the lip | Weight left, least | At the foot | Falls | Out at | 10 % too fast: hop |
|---|---|---|---|---|---|---|---|
| 32° | 23 / 25 / 15 m | 15.2 m/s | 13 % | 3.9 g | 25 m | 24.0 m/s | 0.08 m |
| 45° | 36 / 12 / 23 m | 15.2 m/s | 13 % | 3.7 g | 34 m | 26.5 m/s | 0.30 m |
| 60° | 55 / 6 / 37 m | 13.2 m/s | 10 % | 3.8 g | 58 m | 31.2 m/s | 0.45 m |
| 45°, no run-up | 49 / 0 / 25 m | 19.2 m/s | 13 % | 3.7 g | 33 m | 28.0 m/s | 0.61 m |

- **Other than the hand-off said:** a cart 10 percent too fast hops 0.3 to 0.45 m at the 45 and 60 degree ones, not 6 cm. Nobody who only rolls gets there that fast. The easy track after the feet is longer (400, 520, 700 m), because at 330 to 550 m the cart still came to the next lip up to 0.5 m/s too fast.
- **The camera** (`the_camera_rides_down_the_plunges`): stays 1.2 m or more clear of rock and never flips over, but it looks down 53, 66 and 82 degrees at the most on the 32, 45 and 60 degree ones: on the 60 almost straight down. The track one second ahead is then just inside the picture. To be judged on the ride.
- **The cribs** (`realism_the_plunges_stand_on_cribs`): 0.45 m tall in the middle, 1.06 at the most, none on a bent; as in today's mine. Drawn square to the track, never seen that steep.
- **Answered after the ride** (DECISIONS 2026-12-23, "all four stay"): run-ups sometimes at 32 and 45 degrees, always at 60; nothing steeper than 60; the camera on the 60 stays as it is.

# Hand-off to `impl-yard-1-b` (2026-12-23, after the first ride)

`impl-yard-1`'s context was summarized during the first ride, so the lanes and the switches are yours. **Done:** the grill, the first groundwork, the plunges. **No line of the lanes is written.** Start at "Groundwork, after the first ride", then the bare test of the second ride. The user has said "go ahead" to the lanes.

- **From the grill:** the only thing in the way is a buffer stop across both rails, in any lane, and at least one lane stays open. The third ride's crossing is in DECISIONS; the pane calls its curve a "connecting curve" (the user's "side channel" was *"just a term i made up"*; they have not objected to the new name).
- **Not yet ridden by the user:** the mended wall of rock (`--lap curves1 --seed 1`, 2,362 m).
- **`mine-1`** has been told the list of laps is on main and will add its own entry (`mine1`) after `reaches` in `gen/yard.rs`.

**Read in the code for the lanes, nothing of it tried:**

- `Track::resolve` (`gen/track/graph.rs`) cuts every way not taken to `stub_len` and marks the end of the last piece it keeps `DeadEnd`, **even when nothing had to be cut**. The rock plug goes to segments that are `stub` and end dead (`app/terrain.rs:673`). So a lane you leave stays open only if `resolve` itself learns to leave it alone; a longer `stub_len` is not enough.
- `resolve` touches only descendants of the way not taken (`descendants_of`, by `parent`). A lane laid as its own run of segments with no parent in the switch would not be touched.
- `live_segments`, `segment_at`, `rails_at` and `hazards_ahead` pass over stubs, so a drawn-only lane is never ridden or hit. `segments()` includes them, and the rock, the meshes and the clearance hash (`Planner::commit`) go by that: a ridden copy needs its "not drawn" mark checked in each of those places.
- The app builds `Siblings` from `seg.branch` alone, so only the first piece after a switch knows its neighbours (`app/track.rs:625`). Rail gaps, shared ties, lamps, ballast and timber sets all take their neighbours from it.
- `Siblings` compares two tracks **at the same `s`**. After a change of lane, about 0.2 m longer, the lanes no longer agree in `s`.
- The choice locks within three steps of the switch's point, from the last lean past the deadzone in the last half second (`maintain_track`, `latched_lean`).

**Working here:** build in the background (`impl-mine-1` builds too, and a linker can take 6 GB); run the lint before the full gate, which takes about 200 s; run the gate once, after the notes are written, and the commit and push reuse its pass. This pane cannot open a game window: the user starts it from the Start Menu.

# Second ride: the bare test (built and ridden 2026-12-23: "it looks perfect")

**How to ride:** `.\scripts\play.ps1 --lap lanes-bare` (the Start Menu's "lanes" now starts the three lanes). A lap is 876 m, about 45 seconds. Two stretches: a second track comes alongside on the right, then one on the left. In each there is one change over to it, 36 m long, 50 m after it has come alongside; sitting still keeps you on your own track. 60 m further on the second track runs into yours again.

**To look at:** is it clear that there is a second track and where it can be reached; does the change feel right (1.9 s at 19 m/s); does anything jump, get walled up or stand twice; the wide opening the two tunnels make.

**How it works, and it is not the way the hand-off proposed.** No ridden copy of a lane, no `stub` with open ends:

- **A sheet** (`gen/track/sheet.rs`): the stretch is laid at once, each of its tracks one segment marked `Show::Drawn` (drawn and carved, never under the cart). The cart rides on segments marked `Show::Ridden` (never drawn or carved), laid only up to the next choices (`Planner::lay_sheet`, `extend_walk`). A choice drops the ridden segments of the other way whole, so the track left behind stays open by itself.
- **Counted along the sheet, not by the track's own length** (`Piece::Shift`): a change of lane is counted as 36 m though it is about 0.2 m longer. So all lanes agree on `s` side by side, every way over the sheet is equally long, and all end on the one track that goes on, which is laid once and far ahead. No closing piece and no equal count of pieces is needed for lanes. The cart's speed is off by 1.2 % at the most, in the middle of a change.
- **At most two open choices:** a way waits at its next choice while two are open (`Leaf::held`).
- **Where tracks part and meet is found from the tracks themselves** (`Siblings::of`, `sheet_rail_voids` in the app's `track.rs`): the gaps in the rails and the shared ties are the same at both ends of a change. Written so that a track crossing another is read too; **not tried yet**, that is the double crossover.
- `Sheet::fault` says what is wrong with a layout (a way that ends, two ways to one side).
- The grey stand-in tunnel is not drawn along a sheet: where the rock came late there would be nothing to see.

**Tested:** `lanes_bare_lap.rs` in `minecart_gen` (both ways are one lap, rock clear of every track, nothing drawn is touched by a choice) and in `minecart_sim` (both ways, both modes, five ways of leaning: nobody comes off; let go half a second after the points the easy mode rolls 15 degrees, the Physical one none), and `a_change_of_lane_is_drawn_from_end_to_end` in the app. With `MINECART_SHEET_OBJ=<file>` that test writes the drawn track out, to be looked at from above. **Nobody has seen it in the game yet.**

**For a test of tracks side by side inside the app:** the yard's lap is chosen once in a process and the app's tests share one, so `use_lap` there works alone and fails in company. Lay the sheet with `Planner::lay_sheet_here` instead.

# Second ride: three lanes (built and ridden 2026-12-23: "feels right. lets move on.")

**How to ride:** the Start Menu's "Runaway Minecart (lanes)", or `.\scripts\play.ps1 --lap lanes`; "Runaway Minecart (hard lanes)" (`--station 2`) begins at the hard stretch. A lap is 1,424 m, about 75 seconds: an easy stretch, then a hard one.

| | Easy, as near the top | Hard, as deep down |
|---|---|---|
| A place to change over every | 100 m (5.2 s) | 60 m (3.1 s) |
| Buffer stops after it | 40 m (70 m on the first ride) | 40 m (48 m) |
| Closed after each place | M, L, R, M | M, L+R, M, L, L+M, R |

- **The user's choices** (DECISIONS 2026-12-23): tracks 2.7 m apart, a change of lane 36 m, the wide set "C. Double beam". The distances in the table are the pane's.
- **At every place each lane has a way to the lane beside it**, both ways, so the changes cross. From the middle it is a three-way choice.
- **A lane is not cut at a buffer stop:** the rails run on behind it. `Sheet::fault` holds the rule that whoever comes to a place to choose has a way through.
- **One row of sets, carried by the main track** (`Segment::sets`), posts 4.6 m either side of the middle, beams 9.5 m; the rock is carved 0.35 m wider there for the second beam. The lamps hang on its posts.
- **Tracks whose ties would touch share one long tie** (`Siblings::on_tie`), as under a real crossover.

**Tested:** `lanes_lap.rs` in `minecart_gen` (air round every track, no post or beam in the rock, ground under the posts, every stop hit where it is drawn) and in `minecart_sim` (both modes, three kinds of rider, four ways of leaning: always the lane they meant, nobody comes off; sitting still ends at the first stop); `three_lanes_are_drawn_once` in the app. **Nobody has seen it in the game yet.**

**After the first ride** (session 2026-12-23_21-29-27; DECISIONS, the same day):

- Both crashes were closed lanes they had not seen: sitting still at the first place, then over into the closed right lane at the third. The hard stretch was not reached.
- The stops stand 40 m after the points now, 4 m behind where the changes come onto the lanes. Nearer is not possible: a change would come onto the closed lane behind its stop.
- A red lantern on every closed lane's stop (`build_lanterns`; `closed_lane_stops`). A Trap's buffer stop has none: a Trap is read from its track.
- A chunk of the main lane took 10 to 12 ms to build in the game. Its neighbours are now looked up for the chunk alone (`Siblings::around`) and the rail gaps searched in strides: 1.65 ms for ties and rails on average, 3.1 before, 4.0 at the worst, 7.1 before (`three_lanes_are_drawn_once -- --nocapture`).

**Judged after the second ride** (session 2026-12-23_21-46-15, both stretches from end to end): right as they are.

# Third ride, first half: the tilted switches (built and ridden 2026-12-23: 25 degrees of bank at the most, slopes to 30 fine)

`--lap switches`, 18 switches, 4,400 m, about 3 min 40 s (`gen/yard/switches.rs`). The level crossing with its connecting curve is the second half and not begun.

- **How:** `Piece::Roll` brings the track into a plane (slope, bank, bend, all smooth), `Piece::Plane` runs in that plane about its own upright, so both ways lie in one plane until they are 2.2 m apart (20 m, or longer where the curve is wider); a second `Roll` brings each way back to the lap's slope with no bank. All ways of a switch have the same length and number of pieces. No closing piece for the heading: the lap goes on from whichever way was taken.
- **A switch on a lap:** `yard::Switch` (ways, default), `Lap::switch`; the planner lays it in `lay_yard_switch`, and after the choice `piece_on` gives that way's pieces. Tests: `Planner::lay_switch_here`.
- **A lean only reaches a way named for its side.** The way out of a banked turn is therefore Left or Right, never Straight; the turn itself is Straight.
- **The curves are laid for the speed the cart has there** (71 m radius at 19.2 m/s, wider when faster).
- **A restart on a lap of marks begins with the mark the cart had come to** (`yard::restart_at`); before, a crash cost the way back.
- **Not mended:** a bank over 12 or a slope over 8 degrees stands on timber, and at such a switch the two ways' cribs stand through each other. `yard-2`'s frame does that.

**What the simulated rides say** (`crates/minecart_sim/tests/switches_lap.rs`, both modes):

| Rider | What happens |
|---|---|
| Does nothing | Never comes off. From 10 degrees of bank on takes the way to the low side where there is one; in a banked turn goes out of it |
| Balances the cart, leans only to choose | Gets the way they want at all 18, stays on |
| Leans fully and lets go 0.3 s after the points, easy mode | Comes off at 40 degrees to the low side; at 30 degrees the lean no longer reaches the high side |
| The same, Physical | Comes off at 30 and 40 to the low side, at 20 and 30 to the high side |

A slope alone (10, 20, 30 degrees) changes nothing.

**Answered** (DECISIONS, "a switch may be banked up to 25 degrees"). Doing nothing may mean the low side; the choice locks as it does. **Still open:** Physical mode.

# Third ride, second half: the level crossings (ridden twice 2026-12-23, all fine)

**The first ride's verdict** (DECISIONS, "crossings at every angle"): the X of two timbers clipped, so the ties are the first idea again; crossings come at every angle, never only square; the connecting curve may be a tad tighter.

`--lap crossings`, 1,735 m, about 95 s (`gen/yard/crossings.rs`): three crossings without a choice (90 and 35 degrees, and 125 to the left), then five with a connecting curve (50 right, 70 left, 90 right, 40 left, 60 right).

- **How:** both lines fall 5.5 degrees, so the plane they share is tilted to the side the other line heads to, more the wider the angle (5.5 degrees at a right angle), and the curve lies in that plane. The curve has a radius of 60 m (it was 71). `with_curve(angle)` takes 40 to 90 degrees: under 40 the curve has no room between its points and the join, over 90 it gets long and steep enough to need timber. A crossing without a curve may have any angle that was tried here (35 to 125).
- **The other line** is one straight segment that is only drawn (`Show::Drawn`), 70 m before the crossing and on to where the curve joins it (70 m past it where nothing joins). After the curve the cart's own track goes on along it. Laid whole with the switch (`Planner::lay_other_line`); `Segment::crossed` says where the two cross, at what angle and whose rails run on, `Segment::joins` which pieces run together without a switch.
- **The drawing** (`app/track.rs`): a flange's gap in the rails inside each corner, longer the sharper the angle; the other line's rails end against ours. One line's ties run on, which one by the seed and the place (`Crossed::ties_run`, the user after the second ride; the same whichever line the cart is on); at a slant they reach under the other line's rails (`crossing_ties`) until its own ties have room (`tie_gives_way`, `tie_place`). No lamps, loose stones or timber sets there.
- **The simulated rides**, both modes: straight over or by the curves, never off; roll at most 24 degrees in the easy mode, 6 in Physical; 17.9 to 19.3 m/s.
- **Tests:** `crossings_lap.rs` in `minecart_gen` (air on every line, before and after the choice) and in `minecart_sim` (the rides, the angle between the lines); `a_level_crossing_is_drawn_once` in the app (no rail through a rail, no tie in a tie, a tie within 0.6 m of every rail, at all five angles, with either line's ties running on).

**The second ride's verdict** (DECISIONS, "whose ties run on"): all angles fine, the tightest ones nice; the ties by seed and place, built after it. **For the mine:** the sharp crossings are the ones the user likes. Physical mode has not been ridden here or on the switches.

# The round in short (done 2026-12-23, on the user's word)

- **Plunges:** 32, 45 and 60 degrees after a slow run-up, and 45 from the usual speed: all four stay.
- **Lanes:** three at most, two is fine too; 2.7 m apart, a change is 36 m long; one wide set with a double beam. A closed lane has a red lantern on its buffer stop, 40 m after the points. A place to change every 100 m on the easy stretch and every 60 m on the hard one: right as they are.
- **Switches:** at most 25 degrees of bank, slopes to 30. Doing nothing may mean the low side. The choice locks as before.
- **Level crossings:** any angle from 35 to 125 degrees, 40 to 90 with a connecting curve; the sharpest are the nicest; whose ties run on goes by seed and place.
- **Not ridden:** Physical mode on the switches and the crossings; the mended wall of rock; whose ties run on. In `notes/OPEN_QUESTIONS.md`.
- **For later rounds:** pointier frogs (artistic, not urgent); rocks, TNT, broken track and a minecart filled to the brim with TNT as things in the way (`obstacles`); two connecting curves at one crossing (`mine-4`).
