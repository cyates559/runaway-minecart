# `dig-speed`: a place's rock in a quarter of the time, onto main

**Where it stands (2026-12-26, night):** done. The rock of a place takes about 3.5 times less work, and it is the same rock.

## What came out

**The rock is the same.** The 48 places of `mine-chores`, dug by main as it was (1ef33f4) and with the speed-up, both on Gaia: every mark is equal (lumps, what holds the lines, passages, every corner of the drawn grid, floors, walls, the density about the lines). `start_cost`'s mark over all that is drawn in mine one and mine two (every point, normal and colour) is equal too.

**Times on Gaia.** One core each, the rock of a place, seconds on the clock: 57.7 to 16.1, 49.9 to 13.7, 58.0 to 17.0 (three caverns; six ran side by side, one to a core).

A start of the ride version's two mines, all cores, one run each, seconds on the clock (`start_cost`, which has no window and does not start the game itself):

| | Rock dug, before | Now | The whole start, before | Now |
|---|---|---|---|---|
| Mine one | 14.0 | 7.3 | 22.7 | **16.1** |
| Mine two | 18.3 | 9.5 | 27.7 | **19.1** |

What is left of a start is mostly the drawing (3 to 4 s) and looking round for what is in sight (about 4 s); neither was touched. With all cores the gain on the clock is smaller than in work (mine one's dig: 71 s of processor time to 23); probably because parts of a dig run on one thread (not looked into).

**Left out, all of it `mine-roof`'s:** trestles astride a lower track, "firm" rock (two lumps thick) as the only rock that holds, the lower trestles of a second try (`tight`), carrying loose rock down to the floor (`mend`), the rock kept under trestles and behind brackets (`Need`), and its settings. Where the speed-up read those, it reads main's own rules: rock is `solid`, a wall is looked at 0.5, 4.5 and 8.5 m down, 7 m of rock lie under a trestle's foot, only beds keep thin rock. From the speed-up itself only one thing fell away: asking a spot once for several lumps, since main takes one lump at a time.

**For whoever rebases:** changed are `mine/rock.rs`, `rock/dig.rs`, `rock/pass.rs` (`drawn_solid`, `is_rock`), `noise.rs`, and new is `rock/again.rs`. Not touched: `far.rs`, `sight.rs`, `joined.rs`, `dress.rs`, `place.rs`. **Whoever changes what makes a corner rock changes it twice**: in `Rock::density` and in `Rock::rocky`, which says the same without how far; and whoever makes a drift, a bed or the room wider looks at `Pill::reaches`. Two tests fail where that is forgotten (`rock_or_not_is_what_the_density_says`, `what_a_round_takes_over_is_what_it_would_find`).

**For `mine-roof`, when it goes on:** its branch and main now differ in the same places. `mine-chores` (ee68c11) is the speed-up on top of its rules: take that side where the two meet.

**A trap:** a copy of the code under this folder's `target\` whose `Cargo.toml` is missing builds this folder's code instead, without a word. My first "before" was such a one; compare the two programs' `sha1sum` before believing them.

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
