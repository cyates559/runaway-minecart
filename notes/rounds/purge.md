# `purge`: the clean-up after the release

**Where it stands (2026-12-30):** done. The abandoned track experiments, the old mine and what nobody called are out, about 31,000 lines; the wait before a ride is about a third shorter in the game itself. What needs the user's say is under "Left for the user". Pane: Opus 5.6, high effort.

## What went

- **The abandoned track experiments:** `grown`, `roam`, `lattice`, `link`, `network`, `hollows` of `minecart_gen` and the eight examples that only showed them (`blind`, `graph`, `grown`, `hollows`, `lines`, `roam`, `wander`, `small`): about 21,900 lines. The game never called them.
- **Aiming the old mine at halls** (`track/aim.rs`, `world.rs`): tried in R10.5, switched off since; about 2,000 lines. The example `map` now draws only the test yard (`scripts/reaches.py` uses it).
- **The old mine** (`--old-mine`, `--no-terrain`): the planner that chose pieces by chance, its safe, rich, fast and trap branches, its dead ends with rockfalls, sky cuts and seeded halls; about 7,000 lines. With it went the examples `plan`, `terrain` and `replay` and `scripts/replay.ps1`, which replayed a note of the old mine (the script is in git at `9cf27e6a`). The test yard and its laps stay as they were: track and rock of all fifteen laps are the same number for number.
- **Tests that only the old mine had:** the ones over its seeded tracks, `realism_a_short_dead_end_has_its_own_tunnel`, `realism_no_rock_hangs_in_the_sky_over_a_canyon`, `realism_no_blade_hangs_between_a_hall_and_the_tunnel_beside_it`, `no_rock_stands_in_the_ties_of_a_mine`, `no_timber_fault_in_a_mine`, `dead_ends_derail_and_gaps_kill_a_four_wheel_cart`, the golden files `planner_seeds` and `seed_1_bot`.
- **Tests that ride something else now:** a fixed run of every kind of piece (`track/varied.rs`), the yard, or the obstacles' lap (`tests/shared_halls.rs`, the bot in `minecart_sim`, the golden file `obstacles_bot`). Limits that changed with it: counts fit the smaller tracks; `hall_lamps_stand_on_the_bents` looks only at halls with their own trestle; a wall lamp may miss the wall in under 1 of 100; the cavern camera test takes only hollows over 40 m; the checks for clear rock in halls leave out hollows where the yard puts rock back on purpose.
- **Functions nothing called** in `choose`, `density`, `space`, `rng`, `piece` and the cart's step.

Two things differ, neither in a ride: the developer's readouts (F3, notes) no longer name a branch's kind or its speed window, and the test driver (`--bot`) no longer tips over when it chooses a way right after a dodge (found by its new test).

## What got faster

**In the game itself:** from the start of the program's digging to "ready", release builds, hidden, nothing else running, two turns each, one after the other.

| mine | before | after |
|---|---|---|
| 7 | 30.5 and 30.7 s | 21.6 and 22.3 s |
| 39 | 17.8 and 18.5 s | 11.6 and 11.4 s |

"Before" is the build of `7739170e`, whose generator is v0.6.0's line for line (the app around it differs a little; both were started with `--endless`). It is this PC and two mines; another PC has other seconds.

**The digging alone**, as first measured:

The wait before a ride: digging the places round the beginning, on ten threads, nothing else running, two turns each. The rock drawn is the same number for number (`mark`).

| mine | before | after | work before | work after |
|---|---|---|---|---|
| 7 | 12.6 s | 10.0 to 10.4 s | 70 s | 53 to 58 s |
| 39 | 7.5 s | 6.1 to 6.3 s | 52 s | 37 s |
| 1424597614309102006 | 3.9 s | 3.2 s | 15 s | 11 s |

Measured with `cargo run --release -p minecart_gen --example first_wait -- <seed> ..` (here on the dev build, both sides). What did it: a face's colour remembers the corners its neighbours asked for, rounding no longer goes through the system's library, and the rounds of one digging share what stays the same between them.

## Left for the user

- **The runaway cart** stays, switched off in the endless mine: it is a setting on the F2 panel and may come back.
- **The switches that dig by older rules, to compare** (`MINECART_ROCK_RULE=old`, `MINECART_LINES`, `MINECART_HOLD`): players never meet them. Two of the three sit in files `wall-and-floor` also changes, so taking them out is better done after its merge, if the older rules need not be looked at again.
- **The demo loops of the first rounds** (`r1_demo`, `r2_demo`) are only ridden by tests; the second guards the feel approved in R2, so both stay.
- **A shorter start still:** most of what is left goes into the shading of the rock's faces, its exact cuts, and asking every corner twice in the first round.

## Moved in the files `wall-and-floor` also changes

- `mine/rock.rs`: the fields `spots`, `bins` and `by_timber` are now in `self.lie` (`self.lie.bins`), built by `Lie::of` instead of in `lay`; the new field `low` is the drawn grid's first corner; `ask` takes `Option<&Answers>`; `take_curtains` uses `ByColumn` instead of hash maps; `.floor()`/`.round()` of a spot are `floor3`/`round3` in the busy places. `WAY` is in `supports.rs`.
- `rock/bank.rs`: one line, `order.reach(j, || vary.reach(m))` for `vary.reach(m)`.
- `rock/dig.rs`: `Order` has a new field `reach`; the drifts are only worked out where nothing is banked.

## The user's words (2026-12-30)

`purge`, from `PLAN.md`: a review of the whole codebase for code to throw out, consolidate or optimise, the old generator with it; the game works the same as before; faster is welcome. In the dialog they chose that this may go on while they are away: one pane removes unused code and speeds up the start, the game plays the same, nothing is released.

**They may not be back at this computer.** No questions can wait on them: what needs their say is left as it is and written down here.

## Ends in

Main with less code and, if found, a shorter start, and a list here in plain words: what went, what got faster (measured before and after), what was left because it needs their say.

## Has to stay true

Same seed, same mine (`tests/same_rock.rs`, `same-mine` on all three systems). The gate is green before every landing. Land in small steps. No release, no tag, no change under `site/`, no change to how the game looks or plays. Folders with files they ride under `X:\Games` stay. The paused branch `wall-and-floor` also changes `mine/rock.rs`, `rock/bank.rs`, `lines/apart.rs`: leave its merge as easy as you can, and say here what you moved there. Only 0BSD code.

## Read now

This file; `notes/PLAN.md`, the `purge` paragraph; `notes/rounds/release-prep.md`, what still starts the old generator.
