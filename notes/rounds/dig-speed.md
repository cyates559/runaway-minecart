# `dig-speed`: a place's rock in a quarter of the time, onto main

**Where it stands:** brief written 2026-12-25, midnight, by `orchestrator`; to start when a slot frees (a fresh pane `dig-speed`, Opus 5.6, high effort: the user's word of 2026-12-25, about 23:55). Keep this line true.

## The user's words

- *"we are still building an endless world that can be built/streamed as you ride, right?"* and, of a place that is not ready in time: *"I want to optimize the game as much as possible so it never ever happens and if these optimizations aren't possible then we should discuss"*.
- Asked whether the speed-up may go onto main tonight **if every test is green and the rock is unchanged**: yes.

It serves the endless mine: a place takes about a minute of one core to get ready and is ridden through in 30 to 40 s.

## What is there

`mine-chores` made the rock of a place in about a quarter of the time, every number the same (48 places, checked by `place_cost --rock`, which prints a mark over every corner of the drawn grid): commit **ee68c11** on the branch `mine-chores`, in `X:\Games\minecart-mine-chores`. It sits on three commits of `mine-roof` (1bd0f7f, ac0600f, 9d2f266) that are **not** to land: that job is unfinished and red. `notes/rounds/mine-chores.md` on that branch says how it was done and how it is known that nothing changed. `mine-chores` rests and answers questions (`scripts\tell.ps1 mine-chores`); it has been through much, so ask it short things.

## The job

1. Bring ee68c11 onto today's main **without** `mine-roof`'s commits (a branch of your own from main; cherry-pick, and where it leans on `mine-roof`'s code, carry over only what the speed-up needs, and say what).
2. **Prove the rock is the same:** the marks of the same 48 places before (main) and after, equal in every digit. If one differs, stop: land nothing, tell me which and why.
3. The whole gate (`scripts\check.ps1 -Quiet`), then `scripts\push.ps1 -Land -Quiet`. No golden file changes; if one would, stop and tell me.
4. Time it on Gaia, a few places before and after, one core: one line.

## It ends in

On main: the speed-up, green, the rock unchanged. To me: the commit, the times before and after, and what you had to leave out. Your findings at the top of this file. Nothing for the user to look at but a shorter wait; say how many seconds a start is shorter in the ride version's places, if you can measure it cheaply.

## What has to stay true, and whose files

- Nothing a rider sees changes. Not a metre of track, not a corner of rock.
- You change the digging (`gen/mine/rock.rs` and what ee68c11 touches under `gen/mine/`). **Two panes work on branches near you and land nothing tonight:** `rock-mixed` (`rock/far.rs`, `rock/sight.rs`, `mine/joined.rs`, `plugins/place.rs`) and `tunnel-shapes` (`rock/pass.rs`, `mine/dress.rs`). Keep your change out of those files where you can, and tell me which of them you had to touch, so that I can warn them before they rebase.
- One build of the game at a time (`notes/PROCESS-gaia.md`, "Building"). The user is away for the night; nothing with a window.

## Read now

This file; `git show mine-chores:notes/rounds/mine-chores.md` (its second half, "a place is worked out quicker"); `notes/PROCESS.md`, "The orchestrator" and "Git and the gate"; `notes/PROCESS-gaia.md`, "Building".

## If it cannot be done

If the speed-up cannot be had without `mine-roof`'s changes, land nothing and tell me what it hangs on.
