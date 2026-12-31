# `purge`: the clean-up after the release

**Where it stands (2026-12-30):** v0.6.0 is out; started 19:41. Pane: Opus 5.6, high effort.

## The user's words (2026-12-30)

`purge`, from `PLAN.md`: a review of the whole codebase for code to throw out, consolidate or optimise, the old generator with it; the game works the same as before; faster is welcome. In the dialog they chose that this may go on while they are away: one pane removes unused code and speeds up the start, the game plays the same, nothing is released.

**They may not be back at this computer.** No questions can wait on them: what needs their say is left as it is and written down here.

## Ends in

Main with less code and, if found, a shorter start, and a list here in plain words: what went, what got faster (measured before and after), what was left because it needs their say.

## Has to stay true

Same seed, same mine (`tests/same_rock.rs`, `same-mine` on all three systems). The gate is green before every landing. Land in small steps. No release, no tag, no change under `site/`, no change to how the game looks or plays. Folders with files they ride under `X:\Games` stay. The paused branch `wall-and-floor` also changes `mine/rock.rs`, `rock/bank.rs`, `lines/apart.rs`: leave its merge as easy as you can, and say here what you moved there. Only 0BSD code.

## Read now

This file; `notes/PLAN.md`, the `purge` paragraph; `notes/rounds/release-prep.md`, what still starts the old generator.
