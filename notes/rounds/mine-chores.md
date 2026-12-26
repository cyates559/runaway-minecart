# mine-chores: the mine's code in order, and the same rock on every machine

Side pane, 2026-12-25 (Opus 5.6, high effort; worktree `X:\Games\minecart-mine-chores`). The brief: `night-panes.md`, "mine-chores". Nothing here changes what the user sees or rides.

## 1. `gen/mine/lines.rs` split up

It had 2,026 lines, 1,400 of them one `impl Work`. Now `lines.rs` holds what a line is and the order a place is dug in (about 480 lines), and the rest lies in `gen/mine/lines/`:

| File | What is in it |
|---|---|
| `find.rs` | Finding one line: the stops of its kind of place, a way by them, which way is best |
| `links.rs` | The links between lines, which are the choices: seats for switches, detours, joins |
| `road.rs` | Lanes (it was there before) |
| `hops.rs` | Small drops and humps in the straights left over |
| `moves.rs` | A way seen from above and in height |
| `clear.rs` | Whether a way is free; the grid of the lines laid |
| `lay.rs` | A way becomes track, at about the usual speed |

- **Moves only.** A script cut the file by item; every line of the old file is in the new ones (counted, `pub(super)` and wrapped signatures aside), and `the_same_mine_on_every_machine` is green with its numbers unchanged.
- One comment had slipped onto the wrong function (`join`'s stood over `detour`); it is back over `join`.

## 2. The rock comes out the same on every machine

- **It already did, on Windows and Linux.** Measured before anything was changed: 14 places (seeds 3 and 5, about 250 to 1,000 m down), dug on Gaia and on zeus, were the same to the last digit: the hollows, what holds the lines, the drawn rock with its colours, timber, gravel and lamps.
- **One leak was open all the same.** How a cart flies over a hump or a jump (`track/flight.rs`) read the rails with glam's `slerp`, which calls the system's sine. The lines ask it whether a jump fits, the rock how much room to leave over it. It now reads them with `eval_samples_alike`, as the rock does everywhere else. Today's planner asks the same function.
- **No difference it made was ever seen**: with `slerp` put back everywhere the two machines still agreed, since the turns between two samples are so small. macOS was not tried; there is none to ask here but GitHub's.
- **Nothing else was found**, by reading what the rock, the supports and the dress ask outside `gen/mine/`: no other call of the system's functions, and hash maps are only looked things up in, never gone through in their own order. Work shared out over threads is put back in order.
- **Clippy now watches it:** its list of forbidden functions is on in `choose.rs`, `supports.rs`, `timber.rs`, `noise.rs`, `mesh.rs`, `rng.rs`, `track/flight.rs` and for the four functions of `density.rs` the rock asks. `eval_samples` and `interpolate` are on the list too. Seen to refuse a planted call.
- The copy of a place that a `--place` ride shows (`Ride::stands`) still asks today's `Track::eval`: that decides what is drawn when, not what stands where.

## 3. A mark for the rock

`gen/tests/same_rock.rs`: a number each for how carts fly, the hollows, what holds the lines, the drawn corners, the colours, and what stands along the lines.

- **`the_same_rock_every_time`** (in the gate): a chasm dug twice is the same, however the threads take turns. Seen to fail with a planted fault that goes by the order of a hash map.
- **`the_same_rock_on_every_machine`** (run by hand for now): prints the marks of a cavern, a chasm, a shaft and a tunnel ground. Windows and Linux agree on all four. Seen to differ on all four with a turn there and back by the system's sine planted in it.
- **Left, once `mine-roof` and `mine-passages` are through** (`impl-mine-2` says when): write the marks down as numbers and take `#[ignore]` off. GitHub then checks Linux and macOS at every push.

To compare two machines, from Git Bash in this folder:

```
T='test -p minecart_gen --test same_rock -- --ignored --nocapture'
tar -cf - Cargo.toml Cargo.lock rust-toolchain.toml crates | ssh carsen@10.0.0.1 "mkdir -p ~/minecart-chores && cd ~/minecart-chores && rm -rf crates && tar -xf - && ~/.cargo/bin/cargo $T" | grep Marks > target/linux.txt
nice -n 5 cargo $T | tr -d '\r' | grep Marks > target/windows.txt
diff target/windows.txt target/linux.txt && echo the same
```

**A trap:** two copies of the repository that share one build folder (`CARGO_TARGET_DIR`) run each other's programs. The first comparison with a planted fault was worth nothing for that reason and was done again.

## 4. Two tests nobody had seen fail

Both do, so neither was changed (`gen/mine/rock.rs`):

- `every_kind_of_rock_comes_up`: red with one kind left out (shares 50, 49, 0) and with one kind twice as often as the others (25, 25, 49).
- `the_kind_of_rock_holds_for_a_stretch_of_the_mine`: red with the kind drawn for each place by itself (1.5 places on end) and with stretches eight times as long (10.3).

## 5. Second job: a place is worked out quicker, with the same numbers

The brief: `night-panes.md`, "`mine-chores`, second job". Counted by `examples/place_cost.rs` (new): 100 places of five mines, 100 m to over 1 km down, by the time the processor worked on zeus (one thread each). It prints a mark over every digit of a place's lines, so two versions are compared by comparing its rows.

| | Before | Now |
|---|---|---|
| The lines of a place, on average | 7.5 s | **0.63 s** |
| The slowest of the hundred | 39.9 s | 7.7 s |

**Every mark of the hundred places is the same as before.**

**Where the time went:** 85 percent into one question, whether a spot of a line is inside the place. The next largest part was no line at all but the doors: to know its highlight, a place looks at the doors of its neighbours and of theirs, some 6,000 pairs of places.

**What does less now**

- **The walls of a place** (`places.rs`, `clear.rs`). What does not hang on the spot is worked out once a wall; of 40 m of line at a time only the walls near them are asked; the first that says no ends it.
- **Doors** (`places.rs`, `share`). 900 spots were tried for every two neighbours, though most share no wall. Now the shared wall is cut down by all the others first; where nothing is left 5 m from them, no spot is tried (a door needs 6). The test `no_door_is_missed` holds that against the full search; seen to fail with 14 m planted for the 5.
- **Bends** (`track/profile.rs`, `track/turtle.rs`: the whole game's). The curve of a bend has 35 corners, and its sum was made anew from the first one four times every 25 cm. The sums up to each corner are kept. Test: `a_profile_of_lines_sums_the_same_from_any_corner`.
- **A way that fails** is laid only as far as it is good, and written out only once it is looked at. The two ends of a line are worked out once, not for every try.
- **Every draw stays where it was**, also for tries that are known to fail, so that nothing after them changes.

**What only a change of the mine would win** (not done):

- A chasm is begun again up to five times when a way in gets no way on (place (0, 2, 12) of mine 8: 5.4 million ways tried, 7.7 s). Fewer tries, or giving up the free middle after the second time, would bring the slowest places near the others, but those chasms would come out differently.
- The hopeless tries cost most of what is left: each has to be drawn to its end to keep the draws in step. Draws of its own for each try would let one stop at once, and let threads share them; it would change every mine.

### The target: a place, lines and rock, under 10 s in the middle and under 30 at worst

Asked for by `impl-mine-2` (05:30), for one thread of this PC when it is quiet; counted by `mine-4` (a ride needs a new place about every 30 s).

Counted on zeus, whose processor is the slower one (i5-7400; Gaia has an i7-8700K, by its clock about a third quicker). Gaia was busy with other panes, so nothing was timed there. 24 places of two mines, each on one processor and one thread, seconds:

| | Middle | Worst |
|---|---|---|
| Lines, before | 6.5 | 23.3 |
| Lines, now | 0.6 | 3.2 |
| Rock (`Rock::new`: dug, held, its surface decided) | 12.9 | 28.2 |
| **Lines and rock, before** | 21.7 | 42.1 |
| **Lines and rock, now** | **13.4** | **29.0** |
| Drawn (`Rock::drawn`: triangles and colours), on top of that | 7.0 | 11.0 |
| All three, now | 20.5 | 40.0 |

- **On zeus the worst is just inside the target and the middle a third over it.** On Gaia lines and rock may come to about 10 s in the middle, but that is worked out from the clocks, not measured.
- **With the triangles it is twice the target in the middle.** They can be made chunk by chunk, those near the cart first, so they need not all be there at once; that is for `mine-5` to decide.
- The slowest lines of the hundred places (7.7 s) are not among these 24.

**Where the rock's time goes** (8 of those places), of its 99 s:

| | Share |
|---|---|
| Whether each corner of the surface grid is rock (`settle`, `corners`) | 70 % |
| What holds the tracks (`hold`) | 12 % |
| Thin rock over a track taken away (`trim`) | 10 % |
| Digging (`dig.rs`) | 3 % |
| The rest | 5 % |

A place is dug two to four times over, three as a rule: where the supports find nothing, the ground is left and everything is asked again. **What should win most, for when the rock may be touched:** from the second round on, ask again only the corners near lumps that have changed. Then the first round would cost as now and the others little, which is about half of the rock's time. Not tried yet.

## 6. The rock quicker, with the same numbers (2026-12-25)

**Where it stands (2026-12-26):** on main, brought there by `dig-speed` without `mine-roof`'s commits (`notes/rounds/dig-speed.md`: what was left out, and the times on main's rock). What follows was written on `mine-roof`'s branch and its numbers are of that rock, which is dearer than main's.

The aim is not reached there: a third to a half is still missing. Next would be the noise in `Rock::hollow` for corners whose hollows changed a little; that waits for `mine-shape`. Nothing begun.

**Why now.** With the round and timbered passages and the timber over crossings the rock had become four times as dear: 48 places on one core of zeus, 56 s on average and 144 at worst (`impl-mine-5` counted the same). The aim (`impl-mine-2`): middle under 8 s, worst under 25, lines included.

**How it is known that nothing changed.** `place_cost --rock` prints a mark over the lumps, what holds every line, the passages, **every corner of the drawn grid** (31 million a place), the floors and walls along the lines and the density about them. 48 places of `mine-roof`, before and after: **every mark is the same.**

Lines and rock of a place, one core of zeus, seconds:

| | Before | Now | Aim |
|---|---|---|---|
| Middle | 57.5 | **12.1** | 8 |
| One in ten takes longer than | 123.6 | 29.6 | |
| Worst | 144.6 | **39.5** | 25 |

The rock alone, on average: caverns 82 to 22 s, chasms 69 to 16, shafts 28 to 7, tunnel grounds 22 to 6.

**Where the time went** (8 places, before): supports looked for 46 %, every corner asked for the first time 24 %, for the second time 14 %, the dig 5 %, passages 5 %, the rest 6 %. And all of it three to six times: a place is dug again while a track is not held.

**What does less now**

- **The supports** (`again.rs`, `pass.rs`). Their rays asked where the surface cuts an edge of the grid 90 million times for four places, mostly for the same edges. The cuts and the rays are remembered; a ray goes through lumps of air without asking; a timber is held only against the spots of tracks it can touch. 139 s became 15.
- **Rock or not** (`Rock::rocky`). Only the sign is needed at a corner, so the cheap questions come first and the noise last, where it still decides.
- **From round to round** (`again.rs`). A corner whose track spots and hollows are as they were is what it was. Less of this than hoped: near the tracks a round changes much more than its lumps say, and of the rays only a fifth can be kept.
- **The noise** (`noise.rs`, the whole game's) remembers the gradients of the cells asked lately.
- **The dig** (`dig.rs`). Which lumps hold a spot is looked up once, and a spot is asked once for each change, not once for every lump of it.
- **Thin rock** (`Layer`) is found by bits, 64 corners at a time.

**Tests, each seen to fail** on a fault planted for it: `what_a_round_takes_over_is_what_it_would_find` (with a lump taken over that nobody had asked, which was a true mistake of mine; with the reach of a corner too short; with rays kept too long), `rock_or_not_is_what_the_density_says` (with the noise's most taken too small, twice), `a_remembered_cell_has_its_own_gradients` (with the seed left out). `thin_rock_is_found_as_by_counting` (with a run of rock cut off where a word of 64 ends).

**For `mine-shape`:** when `Rock::hollow` comes to read the hollows' grid farther about (the slow wave), say so in `READS` in `again.rs`; the first of these tests fails where it is forgotten.

**A trap for whoever compares two versions on zeus:** cargo takes a program for fresh by the dates of the files. Copies in one build folder ran each other's program, and a build that failed left the old one to be measured. Touch the files after copying, and delete the program before building.
