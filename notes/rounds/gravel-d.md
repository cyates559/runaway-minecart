# `gravel-d`: the heaps become the game's gravel edge

**Where it stands (2026-12-25, 22:05):** on main (`2737a8155` and the two commits before it), the gate green, no golden file changed. The page is `screenshots/gravel-d/index.html` in `X:\Games\minecart-gravel-d`, keys A and D. The pane rests; the ride version gets it at its next refresh.

## The third job: C is the game's heaps (2026-12-26)

The user: *"my pick for gravel is C (more)."* Built, with no switch: `--gravel` left out draws it. Page, before and after, eleven spots, theirs first: `screenshots/gravel-c/index.html` in `X:\Games\minecart-gravel-d`, keys A and C. All eleven are the C they flipped to; in four of them a few bits of rock differ, by the mends below. 438 tests green. **No golden file changed:** they hold tracks and rides, not rock.

**What is different in the code:**

- The dirt: `BED_CLEAR_TOP` -0.46 (from -0.54), `DensityParams::floor` -0.52 (from -0.6), `TIMBER_FLOOR_DROP` 0.43 (from 0.35), so that under timber it lies where it lay.
- The base: `foot_below_rail` 0.48, `foot_half_width` 1.31 (`app/terrain.rs`). The loose stones: four numbers in `Edge::heaps`, one in `spill` (`app/bed_edge.rs`). The other ways of `--gravel` stand on the same base now.

**What the higher dirt brought out, and what was mended.** The pictures showed none of it; the tests did, and a count of the new mine's ties that nobody had made before:

| rock in the ties | before C | C at first | C as landed |
|---|---|---|---|
| today's laps and eight mines | the 5 known | more on 7 laps and 3 mines | the 5 known |
| the new mine: cave, chasm, shaft | 3, 2, 1 | 8, 9, 2 | 3, 3, 2 |

- **The dirt under gravel is cut to a plane, but not everywhere.** Left out were the wedges on the outside of a bend; and where two tracks meet, the higher one's plane was taken. There the rock was drawn halfway up a cell, 8 cm nearer to the ties than before. Now the wedges are cut too, and of several cuts the one that leaves the least rock is taken: `DensityField::bed_plane_cut`, and `Rock::exact_cut` in the new mine (there also beside another line's passage).
- **Timber on rock put up for it** (new mine) had come up with the gravel's dirt: `PIER_DROP` puts it back.
- **Posts at a jump's lip** were cut to the depth the pit is reckoned to have and ended up to 0.22 m over the rock: they ask the rock now, as the cavern's do (`app/ballast.rs`).
- **What is left in the new mine, none of it from gravel's dirt:** cave line 1 at 212, 224, 232 m (timber on rock put up for it, as before C); shaft line 18 at its start (as before) and line 9 at 223 m (timber); chasm line 2 at 266 m (a bracket's end) and one spot that lines 1 and 8 share (the skirt between two drawn pieces).
- New check: `no_more_rock_stands_in_the_ties_of_a_place` (18 s), seen to fail with `PIER_DROP` at 0: 7 places in the cave.

**For whoever rebases** (`rock-game` / `rock-mixed`, `tunnel-shapes-code`): in `mine/rock.rs` three places: the constant `PIER_DROP` after `FLOOR`, the `floor:` line in `lay()`, and `Rock::exact_cut`, which is written anew (it no longer returns as soon as `passage_cut` has an answer). `mine/dress.rs`, `rock/pass.rs` and `rock/far.rs` are untouched. The new check reads `Rock::drawn`, level 0: other rock may move its counts; look at the spots it prints before raising one.

## The second job: the heaps, a bit less (pictures only, 2026-12-25, 23:55)

**Where it stood:** the page, for the user's pick (C): `screenshots/gravel-tune/index.html` in `X:\Games\minecart-gravel-d`, keys A, B, C, L. The game is unchanged. The code of the pictures is the local branch `gravel-tune` (`3a4bd82`), which never lands: it changes sizes by a switch set at the start.

| key (`--gravel` on that branch) | base over the dirt | width at the ground | largest loose stone, across | loose stones past the edge |
|---|---|---|---|---|
| A, as on main (`heaps`) | 30 cm | 2.90 m | 56 cm | most up to 23 cm, a few 49 |
| B, a little (`heaps-little`) | 26 cm | 2.76 m | 44 cm | most up to 10 cm, a few 30 |
| C, more (`heaps-more`) | 22 cm | 2.62 m | 33 cm | most on the slope, a few 16 |
| L, the loose stones of B, the base of A (`heaps-stones`) | 30 cm | 2.90 m | 44 cm | most up to 10 cm, a few 30 |

(The stones: worked out from the numbers they are drawn with, 40,000 heaps; "largest" is the one in 200, "most" is 95 of 100, to the stone's middle.)

- **The ties stand in the way of a lower top.** They hang 4 cm over the gravel already; a top 4 to 8 cm lower would leave them in the air. So the top stays and **the dirt comes up**: `BED_CLEAR_TOP`, the floor of today's tunnels and the floor of the new mine, all by the same 4 or 8 cm. Under timber the floor stays where it is.
- **`bed_edge::tests` do not stand in the way:** green for all four; the check of the new mine too, run for A and C.
- **Where gravel may lie:** the rule is kept in all pictures. Today's tunnels: grade, bank and halls decide, so nothing moves. New mine, counted on every line: the cave 1054 m of gravel in all three heights (half a metre in C), the shaft 1569 m in all three, **the chasm 976 m, 961 m with B, 927 m with C**: the higher floor changes some rock there, and with it which stretches lie on the ground. A few timbers change too (at 479 m of the chasm a support on the left is gone with C). L changes none of this, which is why it has its own key.
- **What building B or C would mean:** the dirt's height is part of the dug rock, so golden files of the rock will very likely change in both mines (not run), and `mine/rock.rs` and `mine/dress.rs` are touched. Some places have the floor written in as -0.6 (`derail.rs`, `hazard_dress.rs`) and were not looked at. L is numbers in `bed_edge.rs` only.
- **The pictures:** hidden rides with every frame a 60th of a second, so all keys show the same metre; the user's own view without the light the views carry. There a lamp near the track is lit that was off in the user's picture, so it is brighter than theirs.

## Found and built

**What laying the heaps costs.** All on the real chunks of today's track, which are 30 m long (the 16 m of the brief was the length the old check used), 66 of them, seed 3, the best of three each, one thread, the PC quiet for the last column:

| | as it was | the ground asked quicker | on the game's own thread now |
|---|---|---|---|
| the straight edge | 0.27 ms (0.11 quiet) | | 0.11 ms, in the frame that builds the chunk, as before |
| `heaps` | 12.0 ms, the worst 20 | 2.3 ms, the worst 3.5 | nothing in that frame; 0.10 ms, the worst 0.31, in a later frame that builds no chunk |

(12.0 was measured with other panes at work and 2.3 on a quiet PC, so part of that gain is only the quiet; the straight edge gained 0.27 to 0.11 the same way.)

- **How:** a chunk goes up with the plain bed, the same work as before. In frames that have no chunk to build, one step each: hand a bed to another thread, or put a finished one in the plain one's place (`Beds::step`, `app/bed_edge.rs`). What that thread needs is copied for it (`Order`): the piece, its neighbours near the chunk, and the rock round the chunk (`DensityField::part`).
- **Why it does not simply hold the rock's field:** while another thread holds it, the game copies all of it when the track grows, 8 to 9 ms in one frame. The threads that build the rock do hold it, today as before; whether that is felt was not looked at. Somebody's job, perhaps.
- **The ground is asked quicker** (`gen/ground.rs`): from the asked spot outwards until the nearest ground is certain, not 1.4 m every time; an edge of a cell is cut once, not for each tetrahedron. The same answers.
- **What can be seen of it:** track that is built near the cart (after a switch, at the start) shows the straight edge for some frames, then the heaps. How long that is in the game was not measured; in the check, two frames a bed.
- **Ridden, hidden, the old edge against the heaps:** seed 3: 69 chunks of track in 330 ms with either; seed 18: 59 chunks in 151 and in 147 ms. 300 to 330 frames a second on average with both. (Two rides ran at once, so the single slow frames say nothing: 38 and 49, 10 and 11, the track's share of the worst 7.0 and 7.4 ms.)
- **The new mine** lays its beds while the place is loaded, on all threads, as before: no frame there.

**The two known faults from afar** (new mine only), looked at with the heaps and not mended:

- **Over about 46 m the bed is plain with a straight line: true, and plain to see** where another track runs beside the ridden one (the last picture of the page: the cave, 119 m, the track on the left). It is `from_afar` in `app/place.rs`; to do with the new far rock.
- **Loose stones standing off the coarser rock between 32 and 46 m:** not seen on the ridden track in three pictures of the cave at 2560 x 1440. Not measured, and beds seen from the side at that distance were too small and too dark to judge.

**The line for features.txt, "Built, coming in the next release"** (put in on the user's yes, 2026-12-25, with the heading, which had gone with v0.3.0): `Gravel that ends in loose heaps of stones, not in a straight line`

**Checks:** `the_gravel_is_laid_beside_the_game` (`app/track.rs`): two mines, one with an open switch, 67 beds: none is laid on the game's thread, and each is to the last corner the bed that thread would have laid. Seen to fail with the bed laid in the frame: 45 beds. By hand, for the times: `bench_beds` (`--ignored`). `bed_edge::tests` are green with the new default.

**Not mine, met on the way:** `ride_cam::tests::it_rides_through_a_place_without_a_jump` fails (a division by zero in `gen/mine/ride.rs`, `legs_at`) when it runs in one process with another test that lays a lap. Our gate runs each test in a process of its own and never sees it; plain `cargo test`, which GitHub's CI uses, can.

## The user's words

- First: *"I also want to at some point fix the gravel ballast in the game, it has a very distinct and sharp left and right edge."*
- After riding the six ways: *"The new gravel looks good but I haven't decided which is best yet... letting me know which is the most computationally expensive would help me pick."* They were told that the heaps cost the most.
- After flipping through the pictures on 2026-12-25: *"D definitely wins now that I can just flip to compare."* D is `heaps` alone (`notes/rounds/gravel.md`: low heaps of stones 10 to 40 cm across along the edge, closer together in places).

## The job

`heaps` becomes what the game draws without any switch, in today's tunnels and in the new mine, **and laying it costs the rider nothing they can feel**.

- A chunk's bed is built on the game's main thread: the old edge about 0.2 ms, the new ways 4 to 12 ms a 16 m chunk, measured while the PC was busy. Measure `heaps` on a quiet moment first; then bring it off the main thread or bring it down, whichever is the smaller change, until no frame is longer for it. Say what you measured before and after.
- `--gravel` stays, so the other ways can still be looked at; its default changes.
- Everything under "Known, for whoever builds the chosen one in" in `notes/rounds/gravel.md` is yours to read: from afar (over 46 m, new mine) the bed is still plain with a straight line, and between about 32 and 46 m the loose stones may stand off the coarser rock. Look at both with `heaps` and show me pictures; do not mend them without a word, the far rock is about to change (the user chose rock that is fixed when dug, `notes/rounds/detail-cost.md`; not built yet).

## It ends in

1. **On main:** `heaps` as the default, the whole gate green, goldens changed only where the gravel is.
2. **Something the user rides:** nothing new to start, the ride version gets it at its next refresh; so also **a page**, `screenshots/gravel-d/index.html` in your folder: the same six or so spots before and after from the cart (today's tunnels, the chasm, the cave), as dark as the game, and one line on what laying it costs now.
3. Your findings at the top of this file. For the website's features.txt (CLAUDE.md): write the line you would add under "Built, coming in the next release" into your report; `site/` goes live with a push, so I ask the user first and you do not touch it.

## What has to stay true

- The checks in `bed_edge::tests` (nothing loose in the air, nothing near the tie tops, the foot goes on over a joint). `today` still asks the ground for nothing.
- No frame longer than before because a chunk's gravel is laid: a check of yours that has been seen to fail (PROCESS, "A round", step 3).
- Your files meanwhile: `app/bed_edge.rs`, and in `app/place.rs` only what lays the bed. `rock/far.rs`, `plugins/blend.rs` and the rock's sizes belong to others: ask me before you change them.
- One build of the game at a time (`notes/PROCESS-gaia.md`, "Building"); nothing with a window; not while the user rides.

## Read now

This file; `notes/rounds/gravel.md`; `notes/PROCESS.md`, "The orchestrator" and "Git and the gate"; `notes/PROCESS-gaia.md`, "Building". The pane `gravel` rests in `X:\Games\minecart-gravel` and answers questions (`scripts\tell.ps1 gravel`).

## If it cannot be done

If the cost cannot be brought down today, land nothing as the default: tell me what it costs and what it would take, and I ask the user.
