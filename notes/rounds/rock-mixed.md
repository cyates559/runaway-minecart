# `rock-mixed`: the rock the user chose, without its flicker and black faces

**Where it stands (2026-12-26, `rock-mixed`, Opus 5.6):** step one and a second part (what was left unchecked, and the odd rock `ride-check` found) are done and wait for the user's look and ride. The flicker, the known black faces and the slab that hung in the air in the shaft are gone. The code is on the branch `rock-mixed` (main taken in with `4e804e2`, the slab's mend in `efb8804`), on Gaia only, not for main. Step two is at the end of this file.

- **The page:** `X:\Games\minecart-rock-mixed\screenshots\rock-mixed\index.html`
- **The rides:** `ride-cave-mixed.cmd`, `ride-chasm-mixed.cmd` and `ride-shaft-mixed.cmd` in the same folder (`target\ride\slab`).

## What it was, and what is built

1. **The flicker: strips on top of each other.** Where big pieces meet small ones a strip hung from every face's edge into the rock, to close the gap. Neighbouring faces lean differently, so their strips overlapped in one and the same plane. The guess in the brief was near: it is at those edges, but it was strip on strip, not rock drawn twice. The same seams had small holes.
   **Now there are no strips.** A big cube beside a small block takes the small cubes' cuts on that side, and its surface is spanned between its sides as flat as it can be (`blocks`, `cut_sides`, `rings`, `spanned` in `rock/far.rs`).
2. **The black faces: the shade, not the seam.** A face is darkened by rock in front of it, asked at spots 0.4 to 1.7 m out, each at the nearest corner of the grid. For big pieces that corner was often the rock they lie on. They now ask twice as far out, as many cells as small ones do (`colour` in `rock.rs`).

Big pieces keep the shape the user rode; only the row of cubes at a seam is new. Tried and dropped: cutting all big pieces where the small ones are cut. Flat walls then meet exactly, but all big rock turns spiky.

## Counted

| Looks in 100,000, from the eye along every line | as ridden: cave / chasm | mended: cave / chasm | all small: cave / chasm |
|---|---|---|---|
| on two faces in one spot | 143 / 135 | 0 / 0 | 0 / 0 |
| into a hole | 37 / 135 | 0 / 99 | 0 / 99 |
| on a face darker than 0.7 of the middling one | 835 / 722 | 780 / 692 | 747 / 653 |

- The chasm's 99 are the cut ends of two lines (13 at 0 m, 9 at 39 m), the same in all-small rock. In the cave 9 single looks are left, from the same 7 spots as in all-small rock.
- **The last row proves little:** the ridden rock is hardly worse there. That the black faces are gone is seen in pictures, not counted.
- **The game's own pictures** at the user's two spots, the camera moved 2 mm at a time: before, 472 to 14,871 pixels jump from one picture to the next at note 1 and 305 to 662 at note 2, where the user described them; mended, none.
- **Rock in the cart's room:** nowhere that all-small rock has none (cave and chasm, every metre).
- Faces: cave 948,000 (was 1,004,000), chasm 1,151,000 (was 1,224,000).
- The test `two_sizes_meet_edge_to_edge`: every edge belongs to exactly two faces. On the old strips it fails with 4,122 loose edges. All tests of `minecart_gen` passed.
- Again: `cargo run --release -p minecart_gen --example rock_fights -- cave fine,mix:100`, on the branch.

**Ridden hidden:** a whole lap of cave and chasm, looking ahead and looking behind, a picture every 20 to 30 m, all looked at (small, on sheets). No errors.

## The second part: odd rock, spot by spot (metres on the display)

| Spot | What it is | Now |
|---|---|---|
| Shaft 609 m, the slab in the air | **the digging**, the same on main: see below | gone |
| Shaft 583 m, the splinter | a strip of main's far rock | gone with the strips |
| Shaft 587 m, the cracks | undersides of single steps in the wall, on main too | stays |
| Cave 179 m, the triangles (and 119 m) | single steps turned away from the lamps, in all-small rock too, more of them there | stays |
| Mine two 478 m (`--choose-ways`, left four times), the block | the edge of a broad, thick ceiling that runs into the wall | nothing to mend |
| Chasm 1,590 m looking back, the triangle | the shade again, and only in my first mend: a big face on a seam asked the big corners | mended: seam faces ask the small corners (`blocks` in `rock/far.rs`) |

**The slab.** Thin rock is taken away before the passages are dug, so what two passages leave between them was never looked at. At the shaft's 609 m (line 0, 576 m) that was a sheet 0.8 m thick, from the ceiling down to 1.6 m over the rails. `take_curtains` in `rock.rs` now runs after the passages: a sheet at most two corners thick, at least three tall, with open air under it and beside a passage, goes. What a track's bed stands on stays, and so does a rib one corner wide.
- **Held:** no metre of track is held by nothing, in all three places, with the rule and without. One support changes its kind (shaft, line 0, 532 to 540 m: a bracket became beams). A wider first version changed supports in the chasm as well; it was narrowed.
- **What it changes to the eye:** the slab at 609 m; elsewhere in the three laps, ahead and behind, under 2 % of any picture.
- The test `no_sheet_of_rock_hangs_beside_a_passage` fails without the rule.
- **Main has the slab too.** The rule does not need mixed rock, so it could land by itself; it changes the rock of every place a little.

**Checked on the build the rides start:** whole laps of cave, chasm and shaft, ahead and behind, hidden, no errors, no "More than 65535" in any log. The shaft's pictures were all looked at, small, on sheets; for cave and chasm that was done with the build just before, and the last one differs from it by at most 1 % of a picture (the first picture of a lap, still loading, left out). All 439 tests pass (`scripts/run-tests.ps1`). Counted again: no two faces in one spot in any of the three places, holes as in all-small rock (cave 0, chasm 99, shaft 5 in 100,000), rock in the cart's room nowhere that all-small rock has none.

## Left, and not checked

- Zoomed out: one lap, the cave looking behind, with the build before the slab's mend: no errors. Chasm and shaft not ridden zoomed out.
- Mines one and two beyond that one spot: not ridden. Frames a second: not measured.
- `ride_cam::tests::it_rides_through_a_place_without_a_jump` fails under plain `cargo test -p minecart` (another test asks for the lap first, and it is remembered per process); alone, as the gate runs it, it passes. Not from this branch.
- The chasm's picture is empty for the first half second, as before.

## The user's words

- What they could not bear in the game: *"I can see that the LOD increases as you get closer to something and that causes serious problems with the world, the immersion, the feel... I can see it happening in front of me"*.
- After riding rock whose size is set once, when it is dug: *"dug8 looks better honestly... bigger triangles makes the rocks feel bigger and scarier.. it makes me wonder how much farther we could push it. the rock triangles in the game currently might be a bit too small already... I wonder if the bigger sized triangles could be more mixed in with the smaller ones close to the track."*
- After riding that idea ("mixed", `--rock mix:100`) beside `dug8`: *"I still think that the mixed is better than dug8. I did leave some notes about (what I think is) z fighting in the mixed version earlier (it's still there)."*
- Their two notes, cave, `--rock mix:100`, in `X:\Games\minecart-detail-cost\notes\playtest\2026-12-25_21-11-15\` (`notes.md`, with the pictures they flew to):
  - Note 1, 467 m into the run: *"occasional z fighting"*; `--views @93.41:-137.01:380.47:91.75:-135.45:377.19` (a rock face 7.7 m from line 2 at its 386 m).
  - Note 2, 691 m into the run: *"more z fighting in a bunch of spots here... two spots on the ceiling in the middle. several spots on the dirt all around"*; `--views @104.03:-106.54:386.44:97.13:-105.40:393.02` (6.2 m from line 0 at its 132 m).

## What mixed is, and where it lies

Rock whose size is fixed when it is dug and never changes while one rides: small pieces (cells of 0.8 m) at the track; within 8 m of a rail every 6.4 m block gets pieces twice as big, unless it touches the cart's room or timber or a lamp stands on it; twice as big beyond. It was built to measure and to ride, not for main: branch `detail-cost-measure` (commits 467b1cc and 1477730; `rock/far.rs`, `rock/sight.rs`, `plugins/place.rs`, a switch `--rock`). **Your branch starts there.** How it came about and what was measured: `notes/rounds/detail-cost.md`. Its maker, `detail-cost`, measures on the user's MacBook just now and answers questions (`scripts\tell.ps1 detail-cost`).

## Known faults of mixed, from its maker's lap (metres on the display)

- Cave 549 m, in the round tunnel: one big black face low in the left wall, like a hole. The most striking.
- Looking back in the chasm: a flat black slab beside the track at 1,238 m; two thin black ledges over a lamp at 249 m.
- Its maker's guess, and mine for the flicker too, **not looked into by anybody:** edges where a block of big pieces meets a block of small ones; both may draw rock over the same strip. Do not take the guess for the cause: find it.
- Cave 190 m and 300 m: hollows and a narrow slot in the wall are smoothed over. That is the look the user chose; leave it.

## The job, step one (this brief)

1. **See the flicker** at their two spots: stills do not show it, so a run of pictures with the camera moving a little, or whatever shows two surfaces changing places. A check that counts it, seen to fail before the mend.
2. **Find the cause and mend it**, the flicker and the black faces; then look for the same fault along a whole lap of cave and chasm, ahead and behind, not only at the known spots.
3. **Keep true:** no rock in the cart's room that all-small rock does not have; nothing changes size while one rides (zoomed out too: `coarser.rs` stays off for this rock); no metre of track loses its hold.

## It ends in

- **A page**, `screenshots/rock-mixed/index.html` in your folder: their two spots and the black faces, before and after, flipping in place; five plain lines on top saying what it was and what you did, in their words.
- **Rides:** `ride-cave-mixed.cmd` and `ride-chasm-mixed.cmd` in your folder with the mend, each with its own copy of the game, each ridden hidden by you for a whole lap first.
- Your findings at the top of this file; that lands. **The code does not land yet:** making mixed the game's own rock (the switch gone, the 500,000 budget and its test, the far rock's blending, `coarser.rs`, the gravel from afar) is step two, after the user has ridden your mend, and after the MacBook's numbers. Write at the end what step two would take.

## Your files meanwhile

On your branch: `gen/mine/rock/far.rs`, `rock/sight.rs`, `rock.rs`, `mine/joined.rs`, `plugins/place.rs`, `plugins/blend.rs`. `gravel-d` works in `app/bed_edge.rs`, `app/track.rs` and `gen/ground.rs` on a page of its own and lands nothing just now.

## Read now

This file; the top of `notes/rounds/detail-cost.md`; `notes/rounds/mine-far-rock.md` (how the two sizes were blended, and what made the world vanish); `notes/PROCESS.md`, "The orchestrator"; `notes/PROCESS-gaia.md`, "Building" and "The user plays on this machine".

## If it cannot be done

If the cause lies in how blocks of two sizes meet and has no small mend, show me the cause in a picture and say what it would take, before you build it.

## Step two: what making it the game's own rock would take

1. **The switch goes:** `Fineness`, `--rock`, the three `LEVELS`, the old strips (`split`, `parts_of`, `in_rock`). `Drawn` holds one mesh. Which blocks stay small (`touched`, `blocks_of`) stays as it is.
2. **Changing with distance goes for rock:** `plugins/coarser.rs` and the rock's part of `plugins/blend.rs`. Rails and timber still change at 26 m and still need the blending; whether they should is a question for the user.
3. **The budget:** 500,000 in view does not fit. `detail-cost` counted 738,000 (cave) and 827,000 (chasm) at the worst spots, before this mend. A new number and its test, from the MacBook's measurements. Settling the detail (`Sights::detail`) goes; leaving out what cannot be seen stays.
4. **The gravel from afar** has to lie on rock of either size: not looked into. `gravel-d` works in those files, so after it or with it.
5. **To check:** `--mine one` and `two` with their doors, `--choose-ways`, zoomed out, lamps on walls against big pieces, getting ready in seconds, the whole gate.
6. Main was taken in on 2026-12-26 by a merge; the measuring parts (`no_screen`, `--steady`, the counting) stay out or land by themselves.
