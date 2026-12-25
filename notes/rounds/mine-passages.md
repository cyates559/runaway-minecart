# `mine-passages`: every passage round, or flat with timber that touches the rock

Side pane, started 2026-12-25 (Opus 5.6, high effort; worktree `X:\Games\minecart-mine-passages`). The brief: `night-panes.md`, "`mine-passages`". The user's words: *"it should either have a rounded shape or have a flat and timber supported section"*, *"Some of the timber frames aren't touching any rock"*, *"rock unsupported by frame"*.

## What is different now

- **A passage is a stretch of track with rock low over it, from mouth to mouth.** Each is one of two sorts:
  - **Flat:** the roof lies on the caps, the walls stand at the posts. A set just inside each mouth, however short the passage, the others evenly between, 4 m apart at most.
  - **Round:** an arch whose mouths widen. No timber. Where tracks part, their arches flow into one dome.
- **No timber set stands in the open any more.**
- **In the open the rock over the track is raised** to 6.6 m over the rails, in an arch, so no brow hangs low between two passages.
- **A window** came by itself, for the slabs that carry another track: roof on timber, and the side that is open to the cave stays open. (The user's choice in `PLAN.md`.)

## What I chose, for the user to say no to

1. Flat or round goes by the seed, about half and half, but **always flat under less than 16 m of rock, and at a window**. So near caves nearly everything is timbered, and round ones are mostly found deep in solid rock and at forks.
2. **Round, although the rock over it is thin,** where timber cannot stand: another track within 5 m (every fork), no rock under the rails, a jump. Such a passage changes from flat to round inside.
3. **Where the track leans the passage is wider** (up to 5.5 m, else 4.1), so that the leaning cart has room between upright posts.
4. The shortest passage is 4 m. A shorter one is opened up instead.
5. **At a door between two places a passage is always flat and 4.1 m wide**, with the first set 2 m from the door (asked for by `impl-mine-3`: each place is dug by itself, so only a fixed rule makes both sides match). A door with no rock under its rails is left out.
6. **Under a track that runs above, an arch is cut off level** where it would take that track's ground away.

## How it is made

- `gen/mine/rock/pass.rs`: finds the passages in the rock as it is dug, looks again up to three times (raising the rock over one line can leave another line's ground hanging low, which is a passage too), and gives each stretch its sort. `Rock::passages` lists them.
- The rock is **cut to the passage's true shape**, not to the middle of the grid's edges, as the floor beside the rails was before (`Field::exact_cut`).
- `Rock::solid` now answers for **the rock as it is drawn**, cuts included. Before, it could be 0.4 m off beside a cut. Lamps, supports and timber all ask it.
- `gen/mine/dress.rs` puts the sets where the passages say. `examples/rock_view.rs` draws the game's own timber and lamps now, no longer a stand-in.
- To list a place's passages, and why one has no timber: `cargo run -p minecart_gen --example passages -- "3:0,1,1"`.

- **Order:** `mine-roof`'s thin rock is taken away first, then the passages are looked for in what is left, so nothing it removed comes back (`Rock::ask`, `GONE`).
- **A post's foot** goes to rock that is at least half a metre thick, not to a thin lip (`foot` in `dress.rs`). The corner between floor and wall slopes now; cut square, it left lumps of rock in the air there.

## Checks

- `gen/tests/passages.rs` (cave, chasm, shaft, one tunnel ground): every set has rock on its cap and at both posts, a window's at one; no roof under 5 m is flat without timber for two metres on end; a passage at a door is flat and plain. It was red many times on the way: on sets with 0.2 to 6 m of air beside them, on bare slabs, on doors.
- `pass.rs`, `the_rock_that_is_asked_is_the_rock_that_is_drawn`.

| Four places (cave, chasm, shaft, tunnel ground) | Before | Now, joined with `mine-roof`'s first step |
|---|---|---|
| Timber sets | 810 | 604 (much thin rock is gone, and its passages with it) |
| with over half a metre of air over the cap | 347 | 0 |
| with over a metre of air beside a post | 692 | 0, but for the open side of a window |
| Flat and bare, metres | not counted | 0 |
| Doors in passages that are not flat and plain | not counted | 0 of 20 |

- The timber hunt (`no_timber_fault_in_a_place`) is green on the joined rock with `faults`' limits as they were.
- **Still open when this landed: the wide count** (`rock_seen`, 128 places: is every metre of track held, how much looks big). It was 50 m unheld and 29 % before the ceiling under upper tracks was built; the count since then had not finished. In the three places to ride every metre is held (`place_lap`). The result comes here.
- **Not measured yet:** how long digging a place takes, joined with `mine-roof`'s step.

## To look at

`screenshots/mine-passages/index.html` in `X:\Games\minecart-mine-passages` (not in git): 13 spots in cave, chasm and shaft, before and now, the game's own pictures.

## Next, small

- Two lamp posts side by side between two tracks, one for each (`fresh-eyes`, mine two, 479 m): one will do.

## Told to others

- `faults`: posts under line 10 of the shaft (89 and 95 m) and line 0 of the chasm (26 m) hung over the rock: the low bent in `supports.rs` was built even when its foot found no rock. Mended by `faults`, on main.
