# `rock-mixed`: the rock the user chose, without its flicker and black faces

**Where it stands:** brief written 2026-12-25 by `orchestrator`; a fresh pane `rock-mixed` (Opus 5.6, high effort, the user's word of 2026-12-25, about 23:00). Keep this line true.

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
