# Review of the round `obstacles`

Pane `review-obstacles` (Opus 5.6), 2026-12-25. Reviewed: main at 6b1b370 (the code commits e65cf9f, b3247c7, 6b1b370). No code changed.

## For the user

**The obstacles are there, and they look like what you described and picked.** The boulders are the mine's own rock and the rails under them are pressed, snapped or torn. Rail ends curl aside or are broken off. Rocks lie on one rail as if they fell there. The timber under a missing rail is broken along with it, and you see that from your seat as you ride over it. A bot rode all three stretches and both trestles in the real game, and came through when it took the open lane and leaned.

**One thing should be mended before you judge the ride: you cannot see a boulder in time when nothing warns of it.** In the game's own light, a boulder without a buffer stop is a dark smudge until you are at the place where you change lanes. By the time you clearly see a rock, you can no longer leave the lane. With a buffer stop and its red lantern in front, you see it from far off. The first three boulders of the lap have no stop.

file:///X:/Games/minecart-review-obstacles/screenshots/obstacles-review/1-boulder-seen-from-the-points.png

**Only you can answer these:**

- **What should give a boulder away?** You said a sign stands in front "sometimes", so some boulders have none. Without a sign, something else must show it: a lamp near it, paler freshly broken rock, dust, or more track between the lane change and the rock.
- **Does the slab look like one that fell?** Each fall is two or three long flat plates, end to end. On the lap all three lanes have one side by side, and to me that looks like paving. You picked one slab.
- **Are some rocks of the slide too square?** A few of the big ones beside the track are nearly cubes, and you once had loose rocks taken out for being "square blocks".
- **How often do you want fallen rocks in the mines?** Today you will hardly ever meet them: one fall in about 35 km of track. Boulders are only on the yard's lap; no mine has one yet.

The slab and the slide:

file:///X:/Games/minecart-review-obstacles/screenshots/obstacles-review/6-slab-and-slide.png

(The pictures are on this PC only and go when this pane is closed.)

## What I found, heaviest first

### A boulder without a stop is not seen in time

- **Where:** the first stretch of `--lap obstacles`: the boulders 40 m after the lane changes at 310, 430 and 550 m. The row has unwarned ones too.
- **What I saw** (hidden game, its own light, 1280 × 720, about 19 m/s), at the first boulder:

| Where the cart is | Boulder alone | Boulder behind a stop |
|---|---|---|
| 40 m before the lane change | nothing | a red light |
| 15 m before | a dark smudge a few pixels wide | the red light, plain |
| 3 m before | a dim shape | not looked at closely |
| 8 m past | a rock, too late to change | |

- **Against the rule:** "seen in time" is 40 to 76 m at this speed (`obstacles.md`, "Facts for the grill"), and here the lean has to come before the lane change as well.
- **Why the checks pass:** the riders in `sim/tests/obstacles_lap.rs` are told which lane is open. Nothing asks whether it can be seen.
- **How to see it:** `--hidden --lap obstacles --bot --choose LRSLRS --shot-s 270,295,307,318`. The test pictures (`MINECART_SHOTS`) are much brighter than the game, so do not judge this by them.

### What is passed on two wheels is seen late too, less badly

- **Where:** the second stretch, the things at 1442, 1562, 1682, 1802 and 1922 m.
- **What I saw:** plain from about 25 m, which is 1.3 s; faint at 50 m. The curled rail and the pale break of the timber show best, the rocks worst, because they are as dark as the bed around them. On the two trestles a missing rail shows from about 40 m.
- **How much it matters:** missing rails were like this before the round. The rocks are new, and they are the ones to make easier to see.

file:///X:/Games/minecart-review-obstacles/screenshots/obstacles-review/2-rails-and-rocks-coming.png

### Building a fall of rock takes one or two pictures' time during the ride

Measured per chunk of the lap, best of three, development build, **with the PC at 100 % from about six other panes**:

| Chunk | Time |
|---|---|
| Without obstacles (398 of them) | 3.3 ms in the middle, one in ten over 18.8, worst 43.9 |
| With fallen rocks | 18 to 41 ms, of which the rocks 15 to 34 |
| With a boulder | 0.9 to 1.4 ms more |
| With a missing rail or damaged timber | no difference I could measure |

- At 60 pictures a second there are 16.7 ms for each, so a fall can show as a small hitch. The slabs at 1802 m are the worst (34 ms for the rocks).
- At a crash all fallen rock of the nearby pieces is made a second time (`derail.rs`, `spawn_environment`): up to 75 ms on the lap's long pieces.
- **Not measured:** a release build, or a quiet PC. Both will be faster; by how much I do not know.

### A slide on an inner side would block the lane beside it, and nothing refuses it

- A slide reaches 3.25 m from the middle of its own track, and the next lane is 2.7 m away. In 100 of 100 seeds it stood in the next lane's cart. Loose rocks (1.55 m) and slabs (1.96 m) never did.
- **Today's lap is right:** its slides lie against the walls, and a test holds that for this lap's own table.
- **The hole:** `Sheet::fault()` accepts a slide anywhere. If a sheet leaves the kind open (`fallen: None`), the place chooses, and it may choose a slide. This matters once lanes with obstacles go into the new mine.

### Six things could break without any check noticing

I planted 16 faults one at a time and took each one back. These went unnoticed by the round's own tests (and, for whole timber, by the timber check on this lap):

| Fault planted | What a rider would get |
|---|---|
| Boulder drawn 6 m further along | A crash into nothing |
| Boulder 1 m higher | A floating rock |
| Rails drawn straight through the boulder | No mangled rails under it |
| Timber under a missing rail drawn whole | None of the damage the user picked |
| Fallen rock left out of the crash | The wreck passes through the rock |
| Torn rail thrown across the next lane's rails | A rail lying over an open lane: the check looks at the cart there, not at its rails |

The first four are what the round is about, so they are worth a check. Also unnoticed, and smaller: a broken length of rail hanging in the air beside a trestle; every fall being a slide; every damage being the same kind; the look changing with a piece's number instead of its place.

**Noticed, as they should be:** rocks 0.35 m further out, rocks 5 m further along, rail ends bent inward, the long beam left in place, the wrong half of a post kept, and a lamp post on the lost side.

### Small things

- **Dead code:** `hazard_dress.rs`, `obstacle_props`: after `if rock { continue; }` the old box-shaped spur is still there in `if rock { … }`, and can never run.
- **`SPEC.md` 7.2 still describes the old rock spur** and does not know boulders, fallen rocks, bent rail ends or damaged timber.
- **One fall in the mines is only 0.4 m long** (mine 126, 2068 m), where the shortest should be 3 m. I did not look into why, or whether it is older than this round.

## What I checked and found right

- **Always a way through.** Every place on the lap has a lane that is open or passable on two wheels. The bot rode the boulders and the five things alone as far as 2088 m, and in a second run the whole row and both trestles, without a crash on an open lane. (Told to take a closed lane, or no lane at all, it hit the stop or the boulder there, as it should.)
- **Drawn is where it is met, in the mines too.** For all 27 falls I found in 26 mines, in each of the three kinds: no face touches a cart leaning as far as the game asks or up to 15 degrees more. The rock begins and ends within about half a metre of where the crash does, and the longest stretch without rock in it is 0.8 m, shorter than the cart.
- **Nothing hangs in the air, as far as I looked.** Fallen rocks in seven mines, four of them on timber where the floor is lower (111, 228, 335, 349): the big rocks reach the floor and the small ones lie on the ties.

file:///X:/Games/minecart-review-obstacles/screenshots/obstacles-review/3-rocks-in-four-mines.png

- **Damaged timber in the mines** (mines 3, 7 twice, 9, 13, 15 on a banked curve, and 20): the long beam gone, posts snapped with pale splinters, tie ends bitten off, the other side whole, no lamp on the lost side.

file:///X:/Games/minecart-review-obstacles/screenshots/obstacles-review/4-timber-in-three-mines.png
file:///X:/Games/minecart-review-obstacles/screenshots/obstacles-review/5-trestles-in-the-game.png

- **The next lane is free** beside a boulder, loose rocks and slabs, also for a cart leaning toward them.
- **The mines' tracks are as they were:** the file with the planner's known results was not touched by the round, and its test passes.
- **The round's own tests pass** on this commit: the drawing, track and gravel tests of the app, the rock, damage and sheet tests, both lap tests, and the timber check on this lap.
- **The website was left alone on purpose.** The line for `features.txt` is ready in `obstacles.md` and waits for the user's word.

## What I could not check

- **How it feels.** Whether a lean comes in time for a person is for the user's ride. My distances come from still pictures.
- **Smoothness.** The PC was full all night and the hidden game ran at 2 to 6 pictures a second.
- **The wreck against a boulder or fallen rocks.** I read the code and saw that a crash happens, but did not watch one.
- **"Nothing forces a lean against a turn" and "gaps only on a bridge over a cavern", for these obstacles.** The lap's lanes are straight. In the mines the rules sit in the planner, which this round did not change; I did not test them again.
- **The whole test suite** on this commit: I ran only the parts named above.
