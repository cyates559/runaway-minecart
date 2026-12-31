# `purge`: the clean-up after the release

**Where it stands (2026-12-30):** the abandoned track experiments are out, and the wait before a ride is about a sixth shorter. Next: the old generator (`--old-mine`), then what nobody calls. Pane: Opus 5.6, high effort.

## What went

- **The abandoned track experiments:** `grown`, `roam`, `lattice`, `link`, `network`, `hollows` of `minecart_gen` and the eight examples that only showed them (`blind`, `graph`, `grown`, `hollows`, `lines`, `roam`, `wander`, `small`): about 21,900 lines. The game never called them.
- **Aiming the old mine at halls** (`track/aim.rs`, `world.rs`): tried in R10.5, switched off since; about 2,000 lines. The example `map` now draws only the test yard (`scripts/reaches.py` uses it).

## What got faster

The wait before a ride: digging the places round the beginning, on ten threads, nothing else running, two turns each. The rock drawn is the same number for number (`mark`).

| mine | before | after | work before | work after |
|---|---|---|---|---|
| 7 | 12.6 s | 10.0 to 10.4 s | 70 s | 53 to 58 s |
| 39 | 7.5 s | 6.1 to 6.3 s | 52 s | 37 s |
| 1424597614309102006 | 3.9 s | 3.2 s | 15 s | 11 s |

Measured with `cargo run --release -p minecart_gen --example first_wait -- <seed> ..` (here on the dev build, both sides), not yet in the game itself. What did it: a face's colour remembers the corners its neighbours asked for, rounding no longer goes through the system's library, and the rounds of one digging share what stays the same between them.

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
