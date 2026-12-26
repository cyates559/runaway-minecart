# `detail-cost`: what it costs when rock never changes in front of the rider

**Where it stands (2026-12-25, `detail-cost`, Opus 5.6):** measured, and the user rode it and chose **dug8**: fixed when dug, small pieces within 8 m of a rail (`DECISIONS.md`). Then, from a page of pictures with bigger pieces: *"So far I like C from the pictures."* They rode it and **chose C, mixed** (`--rock mix:100`). The pane `rock-mixed` mends its flicker and black faces, from the branch `detail-cost-measure`; this pane rests, keeps its folder and that branch, and answers questions. The weak card is measured (below). Their MacBook, not zeus, is the measure: 60 frames a second, and it was measured on the evening of 2026-12-25 (next section). The code is on the branch `detail-cost-measure`, on Gaia only, not for main.

## Cronus, the user's MacBook: is 60 held?

The user's goal, in place of the 500,000 triangles: *"if it can keep 60fps at a reasonable resolution (ideally the native resolution, but hopefully at least somewhere around 1080p... if the game can at least do that I feel it will be efficient enough for the wider audience"*.

**At 1920 x 1080 nearly: 60 on average, with single late frames. At the native 3072 x 1920 no: 36 to 39 once it is hot.** Heat decides, not how the rock is drawn.

16-inch MacBook Pro of 2019, i9-9880H, on the **AMD Radeon Pro 5500M** (in every log), macOS 26.7.3, on the cable and charging, low power mode off (it is on only on battery). A release build of `detail-cost-measure`, in a window. Average (slowest 1 in 100, the middle one of the ten-second stretches); "lowest" is the lowest ten seconds.

| As one plays: capped at the screen's 60, four minutes, already hot | average | lowest | slowest 1 in 100 |
|---|---|---|---|
| 1080p cave, C | 60 | 59 | 43 |
| 1080p cave, as on main | 58 | 51 | 41 |
| 1080p cave, dug8 | 58 | 51 | 43 |
| 1080p chasm, C | 60 | 59 | 43 |
| native cave, C | 39 | 23 | 20 |
| native cave, as on main | 36 | 20 | 19 |

They ran in the order C, main, dug8, so C's lead in the cave may be heat. The chasm on C came after those three and held.

| Without the cap, three minutes each, one after another | main | dug8 | C |
|---|---|---|---|
| 1080p cave | 96 (61) cold, 65 (41) hot | 76 (51) | 70 (48) |
| 1080p chasm | 66 (32) | 71 (37) | 71 (37) |
| native cave | 43 (25) | 45 (30) | 55 (39) |
| native chasm | 41 (25) | 46 (31) | 46 (28) |

- **How the rock is drawn makes no difference here:** in turn on the hot machine, 1080p cave, first 90 s, twice each: main 64 and 65, dug8 66 and 67, C 67 and 67, with 0.45, 1.02 and 0.77 million triangles in view.
- **Heat:** after the first ride macOS held the processor at 29 to 45 percent of its speed under load. The first ten seconds of a ride had about 90 to 110 frames at 1080p, later ones 55 to 70. It was charging as well, which adds heat. After a pause it is at 100 again.
- **What costs most is the number of pixels.** C, cave, first minute, no cap, hot: native 50; about a tenth of the pixels, 960 x 540, 99. Native without edge smoothing 57, without the headlight's shadow 54. One run each on a hot machine, so the last two are rough. The lamps have no switch; not measured.
- **Trap: sizes on a Mac are in points.** `--window 1920x1080` gave 3584 x 2116 pixels. And **over the whole screen the game draws 3584 x 2240 there, more than the screen has** (macOS scales it down): 38 on average, 20 in the lowest ten seconds. A setting for how many pixels are drawn would be the first thing to try; the game has none.
- Drawing into memory (`--no-screen`) gave half the window's frames there: not usable for a Mac.
- **Not measured:** an Apple chip, the Intel chip of this Mac, dug8 and main capped in the chasm, the shaft, a game without the bot riding.
- Nothing installed, no setting changed; my folder there is removed (the user's word: *"this seems good enough"*).

## Bigger pieces, pictures first (done: C chosen)

The user: *"dug8 looks better honestly. I deliberated this for a while. bigger triangles makes the rocks feel bigger and scarier.. it makes me wonder how much farther we could push it. the rock triangles in the game currently might be a bit too small already... I wonder if the bigger sized triangles could be more mixed in with the smaller ones close to the track. just an idea..."* They said yes to a page that flips in place. **A ride only for what they pick**, and nothing of the code lands.

The page: `screenshots/bigger-rock/index.html` in `X:\Games\minecart-detail-cost`, nine views, keys A to F. A block is 6.4 m on each side; pieces are 0.8 m, twice as big 1.6 m, four times 3.2 m.

| | `--rock` | what | triangles in view at the worst spot, thousands: cave / chasm |
|---|---|---|---|
| A | `dug:8` | as ridden | 986 / 1,025 |
| B | `mix:60` | A, and within 8 m of a rail 60 of 100 allowed blocks twice as big, by chance | 857 / 920 |
| C | `mix:100` | the same, every allowed block | 738 / 827 |
| D | `dug:4` | small within 4 m only | 817 / 864 |
| E | `dug:8:25` | A, and four times as big from 25 m on | 980 / 1,017 |
| F | `dug:8:8` | four times as big from 8 m on (added: E hardly differs from A) | 869 / 919 |

- **Allowed** is a block the cart does not pass through and no timber or lamp stands on.
- **Seen:** C changes the walls at the track most, without bars or steps in the pictures; small shapes there are smoothed away. F draws dark bars and steps on smooth walls, E a few. I would let them ride C first.
- **Rock in the cart's way:** looks along the rails through the cart's room (1 m to each side, up to 2.2 m), every metre: no way has any where all-small rock has none. All-small has it on 13 m of 2,597 in the cave and 4 of 3,232 in the chasm; not looked into. The check does find it when made to: with 3.2 m pieces right up to the track, 289 m more. (`cargo run -p minecart_gen --example rock_sizes -- cave fine,mix:100`, on the branch.)
- **Big pieces err both ways** about equally often: 8 to 29 m off, 1.6 m pieces draw the wall half a metre or more too near in 20 of 100 looks and too far in 18; 3.2 m pieces in 40 and 28.
- The archway at 820 m of the cave, closed on main, is open in all six. Other arches: not looked at.
- **Same spots for every way:** `--steady` moves every picture on by a sixtieth of a second, however long it took.

**The rides:** `ride-cave-mixed.cmd` and `ride-chasm-mixed.cmd` (C), beside `ride-cave-dug8.cmd` and `ride-chasm-dug8.cmd` (A), in `X:\Games\minecart-detail-cost`, not in git. C's copy of the game was built in another folder, so its files set `MINECART_ROOT` to this one: same settings, same place for F8 notes. Ridden hidden: C's copy more than a lap of both places, looking ahead and looking behind, in both ways at the same spots every 30 m (464 pairs of pictures compared); A's own copy a lap of both, looking behind. No errors.

**Where C stands out beside A** (metres as the display shows them):
- Cave 190 and 300 m: hollows and a narrow slot in the wall are smoothed over.
- Cave 549 m, in the round tunnel: one big black face, like a hole, low in the left wall. The most striking one.
- Cave 1,270 m: the rock left of the track is a bigger lump and hides a stretch of the track below.
- Chasm 220 m: bigger, darker lumps left and right of the track. Chasm 1,209 m: the wall on the left is broken into big slabs, and a tall post ends lower in the rock.
- Chasm 1,238 m, looking back: a flat black slab beside the track. Chasm 249 m, looking back: two thin black ledges over the lamp. My guess: edges where big and small blocks meet, not looked into.
- The start: the picture is empty for the first half second in the chasm, in A as in C. Not looked into on main.

## Findings

**On this PC rock that never changes costs no frames.** What I would take: all rock fine, always. If a weak card cannot do it, fixed when dug with fine rock within 8 m of any rail: a third fewer triangles.

| | as on main | all fine | fixed, 8 m | fixed, 16 m | fixed, 25 m |
|---|---|---|---|---|---|
| Triangles in view at the worst spot, thousands: cave | 463 | 1,433 | 986 | 1,237 | 1,385 |
| chasm | 466 | 1,495 | 1,025 | 1,285 | 1,446 |
| shaft | 479 | 528 | 504 | 519 | 527 |
| `--mine one` | 483 | 1,308 | 926 | 1,155 | 1,245 |
| Zoomed out and looking round, the most of the four | 480 | 2,217 | 1,461 | 1,886 | 2,142 |
| Nothing hidden left out (`Sights` off), cave | 568 | 2,123 | 1,356 | 1,712 | 1,970 |
| the same, chasm | 604 | 2,399 | 1,593 | 2,051 | 2,319 |
| Frames a second at 4K, cave (slowest 1 in 100) | 171 (103) | 191 (107) | 205 (112) | | |
| the same, chasm | 180 (109) | 194 (129) | 206 (140) | | |
| Drawing the rock, processor seconds, cave | 30 | 20 | 18 | 20 | 22 |
| the same, chasm | 35 | 23 | 21 | 24 | 24 |

- **Why the distances of "fixed" hardly matter:** nearly all rock lies near some rail; nothing in the cave and the chasm is more than about 40 m from one. Sizes are given out in pieces of 6.4 m; in the drawn chunks of 25.6 m it saved less still.
- **Frames:** hidden window, 3840 x 2160, vsync off, pace 1, quiet PC, RTX 4060 Ti at 99 percent; the busiest ten seconds of the first 32 s of the ride, one run each. As on main ran first; repeated last in the cave it gave 173 (99), so the order is not the reason. All fine in the chasm at `--zoom 1.7`: 203 (135). Why the unchanging ways are quicker I have not looked into; a guess: where one size gives way to the next both are drawn.
- **The 500,000:** on this PC it can go up to 1.5 million. For a weak card nobody knows. (More was not in view while frames were counted.)
- **Getting ready:** a third of the time for drawing the rock falls away. Looking for what cannot be seen (`Sights`, about 30 processor seconds) does not: without it the worst spots have half as much again, up to twice in `--mine one`. Settling the detail falls away, it was 0.3 s. On the clock the cave is ready in 9 s in place of 10.
- **What the user saw, in pictures:** at 860 m of the chasm main draws dark bars on a smooth wall, at 820 m of the cave it closes an open archway, both from the bigger cells. Neither is there in the two other ways.
- **Rails and timber still change** at 26 m in the unchanging ways. In full always (`--rock fine+track`) the worst spots have 1,894 (cave), 1,951 (chasm), 797 (shaft) and 1,632 (`one`) thousand. Its frames are not measured.
- **Rock near a rail in 1.6 m cells?** With 8 m the rock beyond is as coarse as main's middle size and stays so when the rider passes at 9 m. I saw nothing wrong in the pictures; only a ride tells.

**Not measured:** frames looking round zoomed out (up to 2.2 million), frames in the shaft and `--mine one`, DirectX, memory on the card.

**The weak card (zeus, 2026-12-25): the game runs there, far too slowly, and the rock's triangles are not why.** Intel HD 630 (a processor's built-in graphics of 2017), i5-7400, Mesa 25.2.8, Ubuntu 24.04; 1920 x 1080, pace 1, the first ten seconds of the ride (the busiest of the cave), one run each:

| | as on main | dug8 | all fine | C (`mix:100`) |
|---|---|---|---|---|
| Cave, frames a second (slowest 1 in 100) | 15 (6), repeated 13 (7) | 15 (7), repeated 14 (7) | 13 (6) | 15 (7) |
| Chasm | 16 (8) | 16 (9) | 16 (8) | |
| Most triangles in view there, cave, thousands | 411 | 1,019 | 1,503 | 769 |

- Two and a half times the triangles cost nothing that one run can show, all fine at most a tenth. **So the 500,000 was not what a weak card needs**, at least not at this speed of frames.
- **What does cost:** pixels in part (cave, as on main: 23 at 1280 x 720, 36 at 640 x 360; dug8: 23 and 34). Without the headlight's shadow 15, without edge smoothing 18, without both 20 (at 640 x 360: 48). What is left then, 21 ms a picture, is probably the processor: in the slow frames the log gives the game's own work there about 20 ms.
- The game itself took 17 s to get the cave ready there, 25 s the chasm; dug8 two seconds less.
- **It does not start on a virtual screen (Xvfb):** the released v0.5.0 finds the chip, then "No DRI3 support" and no way to show pictures. So these are drawn into memory (`--no-screen`, on the branch), each picture waited for. A game in a window may be a little slower or quicker.
- The folder `~/minecart-weak-card` is removed (the user's word). The user had put `carsen` into the group `render` and installed four `-dev` packages; those are still there.

**How to do it again:** `--rock main | fine | dug:<m>[:<m>]`, `+track` behind it for full timber; the variable `MINECART_COUNT=main,fine,dug:8` prints the counts of every way on one dig and quits.

## The user's words

- *"I can see that the LOD increases as you get closer to something and that causes serious problems with the world, the immersion, the feel... I can see it happening in front of me, there's things in the way of the track or sticking out of the wall that disappear as you get closer."*
- *"I'm not married to the 500k triangle limit, that's a limit you came up with and I'm following along with."* And: if the budget is the trouble, *"we should discuss options, such as making (some parts) of the world less detailed or just seeing how we can make the engine faster and more efficient"*.
- The direction they said yes to in outline (`DECISIONS.md`, 2026-12-25): how fine a piece of rock is drawn is **set once, when it is dug**: fine near any track, coarser where none comes close, so that nothing changes while one rides. *First it is measured what that costs.*

Theirs is the aim behind the 500,000: big rooms at speed on a much cheaper graphics card than this PC's. The number itself is R9's, of 2026-12-14, and nobody has measured a weak card.

## The job: measure, change nothing on main

Three ways, at the same spots, the same seeds:

- **As on main** (cells of 0.8 m, from 26 to 61 m on 1.6 m, from 51 to 122 m on 3.2 m; `LEVELS` in `rock/far.rs`, `DETAIL` in `app/place.rs`).
- **All fine:** every piece in the 0.8 m cells, always.
- **Fixed when dug:** fine within so many metres of any rail, coarser beyond, and never changed afterwards. Try two or three distances; say which you would take and why.

For each: triangles in view at the worst spots (the cave, the chasm, the shaft; zoomed out too), frames a second at 4K on this PC, and the seconds it takes to get a place ready (nearly a third of that time goes into finding rock that cannot be seen, mostly for the 500,000: does that work fall away?). Say what is not measured.

**The weak card:** find out what a measurement on one would take (zeus, the user's server, has an Intel HD 630; whether the game starts there is not known). Do not install or change anything on zeus or in the PC's settings: write down what would be needed, and I ask the user.

## What `mine-far-rock` knows and its round file may not say

(That pane is closed.)

- **Frames a second at 4K were never measured:** the PC was never quiet. It needs a quiet PC and the user not riding, so plan that run first and tell me when you want it; I ask the user for the quiet.
- Nobody has counted all rock fine. The nearest: with the fine rock reaching only somewhat farther (`DETAIL` 1.1) the worst views had 583,000 (cave), 649,000 (chasm) and 477,000 (shaft) triangles. So all fine is expected well over 500,000; whether the limit can go up, only the frames say.
- **Two things are easily mixed up:** leaving out rock nobody can see (`Sights`, `sight.rs`) and changing a piece's size with distance (`LEVELS`, `DETAIL`, and `coarser.rs` when zoomed out). The first is not meant to change anything in front of the rider and could stay in all three ways: count each way with it and without it.
- `coarser.rs` makes rock coarser when the camera zooms out. For rock that never changes it has to be off too.
- Time to get ready, processor seconds for `--mine one` (counted by `impl-mine-3`): digging 33, drawn rock 36, `Sights` 53 (about 31 since). With one size only, part of the 36 should fall away; not measured.
- The budget test in `place.rs` will go red for the finer ways. Expected on your branch, not a fault.
- Pictures: `--views` uses a lamp of its own without shadows, so take pictures from a hidden ride where shadows matter; ride a whole lap and look behind too (short rides missed the vanishing world).

## It ends in

1. **A page the user reads**, `screenshots/detail-cost/index.html` in your folder: five plain lines first (what they saw, why it happens, the ways tried, what each costs, what you would do), then pictures of the same view in each way, then the numbers in a small table. Their words, not ours: no "LOD" without saying what it is.
2. **Something to ride**, if a way holds up on this PC: a `.cmd` in your folder for each way worth riding, each with its own copy of the game, started once by you with `--hidden` for a whole lap. They judge by riding, not by the table.
3. Your findings at the top of this file.

## What has to stay true

- Nothing of the game's code lands. Your changes stay on your branch (`rock/far.rs`, `app/place.rs`, `plugins/blend.rs` and what you need beside them are yours there); what lands is this file. If a way turns out right, landing it is a job of its own, after the user has ridden it.
- `mine-roof` and `mine-shape` are held up by the 500,000 and wait for your answer: say early, through `tell.ps1 orchestrator`, if the limit can plainly go up.
- Keep measuring runs small (memory: judge by looking). One number a way a spot is enough.

## Read now

This file; `notes/rounds/mine-far-rock.md`; `notes/PROCESS.md`, "The orchestrator"; `notes/PROCESS-gaia.md`, "Building".

## If it cannot be done

Tell me what stands in the way and what you have so far. A half answer today is worth more than a whole one tomorrow.
