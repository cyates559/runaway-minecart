# Status

**Phase:** B (implementation rounds). The release is v0.5.0 (R10, approved 2026-12-18). On 2026-12-23 the user said yes to a new mine, dug in places by crews (`notes/rounds/W2-third-look.md`). **Every round that is left, in order: `notes/PLAN.md`.**
**Next step:** step 1 of the plan, two panes. `impl-yard-1` (`X:\Games\minecart`, main): the yard's list of laps, then plunges, lanes and switches to ride (`notes/rounds/yard-1.md`). `impl-mine-1` (`X:\Games\minecart-impl-mine-1`): one line of the new mine to ride, then its generator (`notes/rounds/mine-1.md`). After them, step 2: `yard-2` and `mine-2`.
**Carried over from R10:** "the missing part of the post" (19:18 session, note 3, 2,572 m) is untraced (`notes/rounds/plan-audit.md`, section 10).
**Review passes:** Phase A closed after 5 passes plus a user check-in (2026-11-27 to 2026-12-03). Retrospective in `notes/RETRO.md`.

**Keeping this file light** (RETRO review-r10 item 4; the gate enforces it): the round's pane keeps **Phase** and **Next step** true at every hand-off and names panes that exist. Each pane has **one short row**: its job, its state in a few words, and where its story is (its round file). Details, numbers and play-test history go in the round file, never here. The rows as they stood on 2026-12-18 are in `notes/STATUS-archive.md`.

## Pane log

| # | Agent | Job | State and where to read |
|---|---|---|---|
| 0 | (planning pane) | Game grill, `SPEC.md` v1, the relay process | Done; spawned `review-1`. `SPEC.md`, `notes/PROCESS.md` |
| 22 | `review-pr1` | Review of pull request #1 (Haley's Christmas lights) | Merged, v0.4.0 released. `notes/contrib/christmas-lights-review.md` |
| 23 | `grill-r10-5` | The world-model grill, no code | Done. `notes/rounds/R10.5.md`, DECISIONS "the world model" |
| 24 | `env-retro-2` | Side pane: the eight review-r10 retro items | Done 2026-12-18, all eight on main; its worktree and the `minecart-review` and `minecart-pr-1` worktrees removed. `notes/RETRO.md` "What changed (env-retro-2)" |
| 25 | `impl-r10-5` | Round R10.5 (Gaia, pane w4:pH): pictures, fixed halls, aiming, the plain pass | Stopped by the user 2026-12-19, unapproved, nothing in the game; wrote the W1 to W5 plan. `notes/rounds/R10.5.md`, `notes/rounds/W.md` |
| 26 | `review-pr3` | Review of pull request #3 (Haley's round headlight) | Merged, v0.5.0 released. `notes/contrib/round-headlight-review.md` |
| 27 | `site-guide` | Side pane (worktree `X:\Games\minecart-site`, branch `site-xp`): side supports, halls and the cart's anatomy in the website's Field Guide | Approved and deployed 2026-12-18. `notes/rounds/site-side-supports.md` |
| 28 | `site-w1a` | Round W1a (Opus; worktree `X:\Games\minecart-site`, branch `site-xp`, herdr tab 'site'): caves, caverns, chasms and every support in the Field Guide | Approved and deployed 2026-12-19, with the Linux download button. `notes/rounds/W1.md` "W1a: as built" |
| 29 | `impl-w1b` | Round W1b (Fable, Gaia, herdr tab 'dev'): the test yard, the what-is-around query, then the supports | Handed off to `impl-w1b-b` (2026-12-19): yard of 27 stations, all supports stay, helix core moved to W2; reaches not set. |
| 30 | `env-retro-3` | Side pane (Fable; worktree `X:\Games\minecart-retro`, branch `retro-env-3`): the nine impl-r10-5 retro items | Done 2026-12-19, all nine on main. `notes/RETRO.md` "What changed (env-retro-3)" |
| 31 | `linux-build` | Side pane (Opus, Gaia; worktree `X:\Games\minecart-linux`, branch `linux-build`): a Linux download for v0.5.0 | Published on v0.5.0 2026-12-19; the site button is `site-w1a`'s. PROCESS-release, DECISIONS 2026-12-19 "a Linux download" |
| 32 | `impl-w1b-b` | Round W1b continued (Fable, Gaia, `X:\Games\minecart` on main): the feet fault, the reaches, the choice of a support | Done, W1 finished on the user's word 2026-12-20; handed off to `impl-w2`. `notes/rounds/W1.md` "W1b continued" and "W1 is finished" |
| 33 | `impl-w2` | Round W2, first look (Fable, Gaia): the grill, the hollows alone | Approved 2026-12-20; handed off to `impl-w2-b`. `notes/rounds/W2.md` "W2: the grill and the plan" to "Hand-off to `impl-w2-b`" |
| 34 | `impl-w2-b` | Round W2, second look: the grill and the brief only (the user's word), no code but a measurement (`examples/blind.rs`) | Grill done 2026-12-20; spawned `impl-w2-c` and `site-core`; the user closes the pane. `notes/rounds/W2.md` "W2, second look: the grill" |
| 35 | `env-retro-4` | Side pane (Opus; worktree `X:\Games\minecart-env-retro-4`): the impl-w2 retro items for scripts, the grill skill and the notes | Done 2026-12-20, all on main. `notes/RETRO.md` "What changed (env-retro-4)" |
| 36 | `env-retro-4-views` | Side pane (Opus; worktree `X:\Games\minecart-env-retro-4-views`): the impl-w2 retro items in Rust (a headless view of any field, `--md`) | Done 2026-12-20, on main: `minecart_gen::camera`, `hollows --md`. `notes/RETRO.md` "What changed (env-retro-4-views)" |
| 37 | `impl-w2-c` | Round W2, second look, the building (Fable, Gaia, `X:\Games\minecart` on main) | Handed to `impl-w2-d` 2026-12-21 and closed, on the user's word. `notes/rounds/W2.md` from "page 1: the rough layout" to "hand-off to impl-w2-d" |
| 38 | `site-core` | Side pane (Opus; `X:\Games\minecart-site`, branch `site-xp`): the helix core out of the Field Guide | Deployed 2026-12-20 on the user's word: the core out, a Spiral tab. `notes/rounds/W2.md` "After W2, before W3" |
| 39 | `impl-w2-d` | Round W2, second look, continued (Fable, Gaia, `X:\Games\minecart` on main): turns and banking grilled, the link solver, the requirements made exact, then the rethink in three layers | The rethink's page (`screenshots/w2/rethink.html`) shown 2026-12-23: two of three answers, the lattice not decided. Handed the thinking to `impl-w2-e`; **closed.** `notes/rounds/W2.md` from "the grill on turns", `notes/rounds/W2-rethink.md`, `notes/rounds/W2-handoff.md` |
| 40 | `impl-w2-lattice` | Side pane (Fable; worktree `X:\Games\minecart-impl-w2-lattice`): W2's rethink, the network as a lattice in which tracks can only meet at a node, on paper | **Closed 2026-12-23.** The lattice is on main (`--tune lattice=1`), with long links, flyovers, a side curve, held nodes and turned headings behind dials; junction styles are on the branch `impl-w2-lattice-turnouts`, not on main. `notes/rounds/W2-lattice.md` |
| 41 | `review-w2` | Side pane (Opus 5.6, max effort and ultracode by the user; worktree `X:\Games\minecart-review-w2`): reviews `impl-w2-d`'s decisions, on the user's word 2026-12-22; builds nothing | **Closed 2026-12-23.** Items 1 to 29 answered; the page and its dialog read whole and mended. `notes/rounds/W2-review.md` |
| 42 | `impl-w2-e` | Round W2, third look (Opus 5.6, Gaia; worktree `X:\Games\minecart-impl-w2-e`): ideas of its own for the world, the user grilled first; then the plan of every round left | The user's yes to the mine and to the plan, 2026-12-23; both panes of step 1 started. Closed 2026-12-23 on the user's word. `notes/rounds/W2-third-look.md`, `notes/PLAN.md` |
| 43 | `impl-yard-1` | Round `yard-1` (Opus 5.6, high effort; `X:\Games\minecart` on main): plunges, lanes and switches on the test yard | Started 2026-12-23. `notes/rounds/yard-1.md` |
| 44 | `impl-mine-1` | Round `mine-1` (Opus 5.6, high effort; worktree `X:\Games\minecart-impl-mine-1`): the new mine's tracks | Started 2026-12-23. `notes/rounds/mine-1.md` |
