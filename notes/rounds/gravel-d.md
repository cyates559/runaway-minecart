# `gravel-d`: the heaps become the game's gravel edge

**Where it stands:** brief written 2026-12-25 by `orchestrator`; a fresh pane `gravel-d` (Opus 5.6, high effort, the user's word of 2026-12-25, evening). Keep this line true.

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
