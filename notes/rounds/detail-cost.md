# `detail-cost`: what it costs when rock never changes in front of the rider

**Where it stands:** brief written 2026-12-25 by `orchestrator`; a fresh pane `detail-cost` (Opus 5.6, high effort, the user's word of 2026-12-25, evening; `mine-far-rock` declined, its context was worn). Keep this line true.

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

It rests in `X:\Games\minecart-mine-far-rock` and answers questions (`scripts\tell.ps1 mine-far-rock`).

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
