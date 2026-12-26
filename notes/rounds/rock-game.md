# `rock-game`: the mixed rock becomes the game's rock

**Where it stands (2026-12-26, `rock-game`, Opus 5.6):** built, checked and on main; the whole gate is green. The user has not ridden this build. The ride version waits for the orchestrator's word, and so does the website's line.

- **The page:** `X:\Games\minecart-rock-game\screenshots\rock-game\index.html`

## What was built

1. **Rock has one size for good, settled when it is dug.** Small pieces (0.8 m) wherever the cart's room, timber, a lamp or a crib is near, within 8 m of a rail, in blocks of 6.4 m; everything else twice as big. No switch: `--rock`, the three `LEVELS` and the old strips are gone. The rule is `small_blocks` in `mine/rock/far.rs`, the drawing `drawn` beside it.
2. **Rock no longer changes with distance.** `plugins/coarser.rs` is gone, and `blend.rs` is for rails and timber only. A piece of rock comes and goes whole at 205 m, in the fog.
3. **The sheet of rock beside a passage** is dug away (`take_curtains`, from `rock-mixed`).
4. **The limit of what is in view:** 1,100,000 triangles looking ahead, 1,400,000 zoomed out and looking round (`MOST_IN_VIEW` in `plugins/place.rs`, tests `keeps_to_the_budget`). It is some 30 percent over the worst spot counted, and there to catch rock that runs away, not to promise a speed: three machines showed that the count does not decide it. `SPEC.md`, `W-requirements.md` and `mine-far-rock.md` say so too.

| Triangles in view at the worst spot, thousands | ahead | zoomed out, looking round |
|---|---|---|
| cave | 709 | 948 |
| chasm | 847 | 1,093 |
| shaft | 468 | 798 |
| mine one | 634 | 946 |
| mine two | 847 | 1,104 |

**Landed of the measuring parts:** `--steady` alone (every picture a sixtieth of a second after the last, so two builds take their pictures from the same spots). **Left out,** still on the branch `rock-mixed`: `no_screen`, `MINECART_COUNT`, the examples `rock_fights`, `rock_sizes`, `rock_slice`, and the `ride-*-mixed.cmd`.

**Golden files:** none changed. No expected-result file holds the shape of the rock; the whole gate is green with every one of them as it is on main. (The brief expected some to change.)

## What was checked

- **The same rock as the user rode:** before gravel C came in, the rock of mine one and mine two was the same, mark for mark, as the old `--rock mix:100`.
- **The whole gate:** green on 2026-12-26, 10:41, with main of `1f60939` taken in.
- **Hidden rides, every picture looked at** (490, small, on sheets): cave, chasm and shaft looking behind and zoomed out, two laps and more each, a picture every 40 m; mine one and mine two through their doors and mine two with every switch taken to the left, some 2,150 m each, every 25 m. No errors, no derailing, no "More than 65535 distinct". No holes, no lamp standing off its wall. One face is nearly black: the bottom of a deep corner at the foot of the right wall in the chasm, 1,236 m, looking back; it was there in the rides the user liked. They were ridden before the dead-door mend was taken in.
- **Rock in the cart's room:** nowhere that all-small rock has none, in cave, chasm, shaft and tunnel ground (`tests/plates.rs`; seen to fail with the small blocks switched off).
- **Gravel seen from afar lies on small pieces everywhere** (`gravel_lies_on_small_pieces`; seen to fail with `BESIDE` at 0). So the gravel from afar needed no change.
- **Rock in the ties** (gravel-d's check): cave 3 places, chasm 0 where it was 3, shaft 2. The chasm's limit is now 0.
- **The first moment of a ride** (mine one, three starts each): the picture is empty for some 5 to 8 m of the ride on main too; now about 2 m, a tenth of a second, longer in all three. The cause was not looked for.

| At 3840 x 2160, hidden, vsync off, quiet PC, RTX 4060 Ti; two runs each, order main, now, now, main | main | now |
|---|---|---|
| Cave, frames a second in the busiest ten seconds (slowest 1 in 100) | 162, 170 (95, 97) | 206, 208 (117, 109) |
| Chasm, the same | 171, 165 (105, 103) | 190, 194 (120, 120) |
| Getting ready, cave, seconds | 8, 7 | 7, 7 |
| Getting ready, chasm, seconds | 9, 9 | 9, 9 |

The first 32 s of each ride, looking ahead. Main is `e99dd2d` (gravel C in it), now is this branch before the dead-door mend came in. Not measured: the MacBook, the shaft and the mines.

## For the orchestrator or the user to say no to

- **Rails and timber change at 26 m everywhere now.** On main that distance went with the detail of the spot: 21 to 49 m, about 46 m in the cave. So in many places they change nearer than on main, as in the rides the user accepted, where they noticed it. A larger distance is one number (`FULL` in `plugins/place.rs`) and rock no longer depends on it.
- The limits of 1.1 and 1.4 million.

## For `tunnel-shapes` when it lands on this

- `Rock::of`, `density` and `rocky` are where they were; `take_curtains` runs in `Rock::of` **after** the passages are dug, so uneven walls go through it. Look whether it eats a step or a thin rib.
- `Rock::drawn` returns `Drawn { mid, mesh }`, one mesh and no levels; `Joined::drawn` works the same. A test that wants the faces as drawn takes `Drawn::faces()`.
- **How near big pieces come:** a block of 6.4 m is small if the cart's room, timber or a lamp comes within 0.5 m of it. A passage's wall may therefore be big pieces where it stands further off than that. `tests/room.rs` asks `Rock::solid` and would not see it; `tests/plates.rs` shows how to ask the rock as drawn.
- **"Is this rock, as drawn?"** has no single function yet. In a small block it is `Rock::solid`, which is the rock in 0.8 m pieces: ask `small_blocks(ways, dress)` whether the spot's block is in it (block = spot / 6.4, rounded down). In a big block only the drawn faces know: `Drawn::faces()`.
- Frames set further apart mean less timber, so fewer small blocks.

# The brief

## The user's words

- 2026-12-25, of the rock that is fixed when dug: *"dug8 looks better honestly ... bigger triangles makes the rocks feel bigger and scarier ... I wonder if the bigger sized triangles could be more mixed in with the smaller ones close to the track."* Then, after riding: *"I still think that the mixed is better than dug8."*
- 2026-12-26, after riding the mended rides in `X:\Games\minecart-rock-mixed` (cave, chasm, shaft): *"the mixed rock looks great."*
- Of speed, after the MacBook was measured (60 frames a second on average at 1920x1080, 39 at its own 3072x1920; the kind of rock made no difference there, on zeus or on Gaia): *"this seems good enough. hoping that future optimizations will help"*. Their goal, not a requirement: 60 frames a second on that MacBook at about 1080p.
- Of rails and timber: *"now the thing I notice is actaully the timbers/ties/tracks lod changing as I get closer to them. not a huge issue but I would like to look into it eventually."* **Not this job.** Rails and timber keep changing at 26 m as today.

## The job

Step two as `rock-mixed` wrote it: read `notes/rounds/rock-mixed.md` whole, its end ("Step two") is your list. In short:

1. The mixed rock (`--rock mix:100` on the branch), with both mends and the rule that clears a sheet hanging beside a passage (`take_curtains`), is what the game draws, with no switch. The other ways (`main`, `fine`, `dug`), the three `LEVELS` and the old strips go.
2. Rock no longer changes with distance: `plugins/coarser.rs` and the rock's part of `plugins/blend.rs` go. Rails and timber keep theirs.
3. **The 500,000 in view and its test.** It was R9's number, not the user's, and three machines showed that the count of triangles does not decide the speed. My choice, to say no to: the test stays as a guard against rock running away, at a limit you set from what you count at the worst spots of cave, chasm, shaft and both mines, with a fair margin; write the number and where it came from. `SPEC.md` and the notes that name 500,000 are brought in line in the same commit.
4. The measuring parts of the branch (`no_screen`, `--steady`, the counting) stay out, or land by themselves if they are small and useful; say which.
5. To check before it lands: the whole gate; `--mine one` and `two` through their doors; `--choose-ways`; a lap looking behind zoomed out in cave, chasm and shaft (no "More than 65535 distinct"); lamps on walls against big pieces; getting ready in seconds, before and after; frames a second on Gaia at 4K for cave and chasm against main, on a quiet PC (ask me for the quiet minutes; the user rides today).
6. Golden files will change: say which and why.

## Others in your files

- **`gravel-d` is building the user's pick of gravel (C) right now** and lands it: it changes `mine/rock.rs`, `mine/dress.rs`, the ground beside the track (8 cm higher) and golden files. Let it land first, then take main in; talk to it (`scripts\tell.ps1 gravel-d`) if you meet in a file. The gravel seen from afar has to lie on rock of either size (step two, point 4): look into it once C is on main.
- `tunnel-shapes-code` (local branch, not landed, waits for the user's ride) changes `rock/pass.rs` and `mine/dress.rs`. Do not take it in; write what it will meet when it rebases onto you.
- `endless` (branch, not landed): the dead door, in the digging. Not yours.
- `rock-mixed` rests and is worn (summarized twice): short questions only. `detail-cost` rests: it made mixed.

## It ends in

On main, the whole gate green; a short page `screenshots/rock-game/index.html` in your folder: plain words first (what changed for a rider, what was checked, what is not), main against now at the user's two spots (cave, 467 m and 691 m into the ride) and three more; the features list of the website is **not** touched (ask me: it is the user's). A report to me with `scripts\tell.ps1 orchestrator`. The ride version is refreshed afterwards on my word.

## Read now

This file; `notes/rounds/rock-mixed.md`; the top of `notes/rounds/detail-cost.md` and `notes/rounds/dig-speed.md`; `notes/PROCESS.md` ("The orchestrator", "A round"); `notes/PROCESS-gaia.md` ("Building").

## If it cannot be done

If a check of point 5 fails and the mend is not small, land nothing: write what failed, with a picture, and tell me.
