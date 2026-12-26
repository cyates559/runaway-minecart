# `gravel`: the bed's sharp edges

Side pane beside `impl-mine-2`, from the night of 2026-12-25 (Opus 5.6, high effort; worktree `X:\Games\minecart-gravel`). The brief: `night-panes.md`, "`gravel`". The user is away; what they should answer is below. **The user chose `heaps` on 2026-12-25; it is the game's edge now, laid on another thread (`gravel-d.md`).**

## In short

The user: *"I also want to at some point fix the gravel ballast in the game, it has a very distinct and sharp left and right edge."* The bed's foot was a ruled line 1.45 m from the middle on both sides, grey to one side of it and brown to the other. There are now four ways to end it, and any two can be put together:

| Way | What it is | Triangles a metre |
|---|---|---|
| `today` | the straight line | 47 |
| `frayed` | the edge wanders by up to 0.26 m, loose stones beyond it, fewer the farther out | 93 |
| `mixed` | over the last 0.65 m single faces are gravel or dirt; single faces of dirt on the shoulder | 79 |
| `heaps` | low heaps of stones 10 to 40 cm across along the edge, closer together in places | 136 |
| `sunk` | dirt lies up against the bed's side, higher here and lower there | 64 |
| `frayed+sunk` | the two together | 111 |

(In today's tunnels; in the chasm of the new mine 48, 104, 103, 163, 70 and 127. Beside them, from an old count: ties 197 a metre, rock about 470.)

**To look:** `file:///X:/Games/minecart-gravel/screenshots/gravel/index.html` (keys A to F change every picture at once, from the same spots). **To ride:** double-click `gravel.cmd` in this pane's folder (it asks which way, and today's tunnels or the chasm); or `.\scripts\play.ps1 --seed 3 --gravel frayed`, or `--place chasm --gravel heaps+sunk`, from a folder whose game is built after this landed.

## For the user

1. Which way, or which two together? My pick: `frayed+sunk`.
2. Enough of it, too much, too little?
3. Is the grey right? The bed is one grey everywhere and no way here changes that.

## How it is built

- `app/bed_edge.rs`: the ways (`WAYS`, a few numbers each) and what lies beyond the foot. `BallastLook::edge` carries the choice, `--gravel` sets it before anything asks (`choose`). With `today` nothing of it runs.
- `gen/ground.rs` (`Drawn`): the ground as the mesh draws it. `wall_hit` and `Rock::hit` do not follow the plane the mesher cuts beside gravel. Beside today's tunnels a third of the spots 1.5 to 2 m out are more than 5 cm off that plane, so loose gravel laid on the plane alone would hang or sink.
- What finds no even ground is left out. Nothing is laid where another track's bed is, nor on a level crossing.
- **The bed's own ends, along the track** (`fresh-eyes` saw them on `--mine one` and `--mine two`: short pieces of gravel, each with a pointed, ruled end). Today the bed narrows evenly over its last 1.5 m, and its top is under the dirt when 40 % of its width is left. With a new way it stays wide and ends round, the one side sooner than the other (`narrow`), its top is uneven so that it goes under in no straight line (`rough`), and loose stones, heaps or single faces lie past it (`spill`). No more triangles a metre than before. Whether the gravel should start and stop so often is a question in `fresh-eyes.md`.
- A place's track is built in stretches of about 12 m. Where one was cut within the last 1.5 m of a bed, the end was cut off in a step, today's too: each bed is now laid out whole and cut afterwards (`stretch` in `app/place.rs`).
- The foot wanders by where it is in the world, so joints and chunk ends do not show.

**Checks** (`bed_edge::tests`): in two mines nothing loose has its lowest corner more than 2.5 cm over the ground or the bed's side, and nothing beyond the foot comes near the tie tops; the foot goes on over a joint; `today` never asks the ground. The first one was red three times on real faults (old shoulder stones 0.55 m in the air over a step, a heap's stone 0.07 m). One more by hand for the rock of the chasm (`new_mine_too`, `--ignored`): 462 m of gravel, nothing in the air (since then 901 m, its ends too).

## Known, for whoever builds the chosen one in

- **Build time.** The bed of a 16 m chunk of track is built on the game's main thread: today about 0.2 ms, the ways 4 to 12 ms, measured while other panes had the PC busy. To be measured on a quiet PC and brought down before one becomes the default.
- **Today's bed has the fault the new ones do not:** where the dirt steps down beside it, its foot and its stones hang over the step: the foot at about one spot in ten of three mines, by up to 0.48 m (`how_far_todays_foot_hangs`, `--ignored`), a stone by up to 0.55 m. It goes when a way is chosen.
- **From afar** (over 46 m, new mine only) the bed is still plain with a straight line: `from_afar` in `app/place.rs`, `mine-far-rock`'s file.
- **Between about 32 and 46 m** (new mine only) the rock is already drawn in wider cells while the track is still drawn in full: loose gravel lies on the fine rock and may stand off the coarse one there. Not looked at yet.
- `heaps+sunk` and `frayed+sunk`: stones lie on the ground, so some are under the dirt that is laid up against the bed.
- The headless pictures (`pictures.rs`) take a way from `MINECART_GRAVEL`.
