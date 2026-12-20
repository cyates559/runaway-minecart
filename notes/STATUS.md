# Status

**Phase:** B (implementation rounds). R10 approved 2026-12-18; the release is v0.5.0. On 2026-12-19 the user stopped R10.5 and went back to the drawing board: one world from the seed and the place, a graph of track through caves, in rounds W1 to W5 (`notes/rounds/W.md`, SPEC §18, DECISIONS 2026-12-19).
**Next step:** W1 is finished (user, 2026-12-20): every support stays, the reaches are set, the choice of a support is built. **W2, the world on paper**, is with `impl-w2` (Fable, Gaia, `X:\Games\minecart` on main): grilled (DECISIONS 2026-12-20); the first look, the hollows alone, is built and waits for the user (`notes/rounds/W.md`, "W2, first look"); tracks through them are the second look. Never `impl-t1` before W5 is approved.
**Carried over from R10:** "the missing part of the post" (19:18 session, note 3, 2,572 m) is untraced. Note 4 of that session (20,399 m) is traced: `notes/rounds/R10-review.md`, last section; it is a world-model case for R10.5.
**Review passes:** Phase A closed after 5 passes plus a user check-in (2026-11-27 to 2026-12-03). Retrospective in `notes/RETRO.md`.

**Keeping this file light** (RETRO review-r10 item 4; the gate enforces it): the round's pane keeps **Phase** and **Next step** true at every hand-off and names panes that exist. Each pane has **one short row**: its job, its state in a few words, and where its story is (its round file). Details, numbers and play-test history go in the round file, never here. The rows as they stood on 2026-12-18 are in `notes/STATUS-archive.md`.

## Pane log

| # | Agent | Job | State and where to read |
|---|---|---|---|
| 0 | (planning pane) | Game grill, `SPEC.md` v1, the relay process | Done; spawned `review-1`. `SPEC.md`, `notes/PROCESS.md` |
| 1 | `review-1` | Spec review pass 1 | Not clean: round breakdown added, two-wheeling and planner determinism fixed. DECISIONS |
| 2 | `review-2` | Spec review pass 2 | Not clean: clearance exemptions, `v_lo`/`v_hi`, planning at segment entry. DECISIONS |
| 3 | `review-3` | Spec review pass 3 | Not clean: sibling exemption, balance sign, dodge pose. DECISIONS |
| 4 | `review-4` | Spec review pass 4 | Not clean: Trap tell from the frog, stall floor, runaway timer, f64. DECISIONS |
| 5 | `review-5` | Spec review pass 5, then the user check-ins | Pass cap reached; ghost replay dropped, **rule zero** added, roll modes behind a toggle; spawned `impl-r1`. `notes/RETRO.md`, DECISIONS |
| 6 | `impl-r1` | Round 1: workspace, along-track sim, greybox | Approved. `notes/rounds/R1.md` |
| 7 | `impl-r2` | Round 2: roll body, roll modes, pad mapping | Approved 2026-12-11. `notes/rounds/R2.md`, `notes/TESTING.md` |
| 8 | `impl-r3` | Round 3: the seeded planner, airtime | Approved 2026-12-11. `notes/rounds/R3.md` |
| 9 | `impl-r4` | Round 4: ragdoll, menus; then look round L1 (the cart model) | Both approved 2026-12-12. `notes/rounds/R4.md`, `notes/rounds/L1.md` |
| 10 | `impl-r5` | Round 5: switches and branches | Approved 2026-12-13. `notes/rounds/R5.md` |
| 11 | `impl-r6` | Round 6: gaps, jumps, Traps, the fairness bot; tester notes (F8), the Gaia loop | Approved 2026-12-13. `notes/rounds/R6.md` |
| 12 | `impl-r7` | Round 7 (Gaia): side obstacles, Trap endings, the runaway cart | Approved 2026-12-13. `notes/rounds/R7.md` |
| 13 | `impl-r8` | Round 8 (Gaia): the rock (density field, mesher); public repo, website, v0.1.0 | Approved 2026-12-14. `notes/rounds/R8.md`, `notes/PROCESS-release.md` |
| 14 | `impl-r9` | Round 9 (Gaia): streaming terrain, floating origin, real turnouts | Approved 2026-12-16. `notes/rounds/R9.md` |
| 15 | `mac-build` | Side pane (Cronus): the macOS build | Done, v0.2.0 with both zips. `notes/PROCESS-release.md`, DECISIONS 2026-12-15 |
| 16 | `env-retro` | Side pane: the eight impl-r9 retro items (the gate, small screenshots, derail entries) | Done 2026-12-17. `notes/RETRO.md` "What changed (env-retro)" |
| 17 | `impl-r10` | Round 10 (Gaia): caverns, sky cuts, dressing; two play-tests grilled | Built; handed the thirteen fixes to `impl-r10-fix`. `notes/rounds/R10.md` |
| 18 | `impl-r10-fix` | The thirteen R10 play-test fixes; the third play-test grilled | Built; handed items 14 to 22 to `impl-r10-fix2`. `notes/rounds/R10.md` "Fix pane" |
| 19 | `site-xp` | Side pane: the website's XP desktop, field guide, app icon | Deployed 2026-12-17. `notes/PROCESS-release.md`, DECISIONS |
| 20 | `impl-r10-fix2` | R10 fixes 14 to 22 (dressing, clear zone, hitches, world halls) | Built 2026-12-18. `notes/rounds/R10.md` "Fix pane 2" |
| 21 | `review-r10` | Code review of the R10 fixes, then six play-test sessions built, v0.3.0 | **R10 approved 2026-12-18.** `notes/rounds/R10-review.md`, `notes/RETRO.md` "Retro of review-r10" |
| 22 | `review-pr1` | Review of pull request #1 (Haley's Christmas lights) | Merged, v0.4.0 released. `notes/contrib/christmas-lights-review.md` |
| 23 | `grill-r10-5` | The world-model grill, no code | Done. `notes/rounds/R10.5.md`, DECISIONS "the world model" |
| 24 | `env-retro-2` | Side pane: the eight review-r10 retro items | Done 2026-12-18, all eight on main; its worktree and the `minecart-review` and `minecart-pr-1` worktrees removed. `notes/RETRO.md` "What changed (env-retro-2)" |
| 25 | `impl-r10-5` | Round R10.5 (Gaia, pane w4:pH): pictures, fixed halls, aiming, the plain pass | Stopped by the user 2026-12-19, unapproved, nothing in the game; wrote the W1 to W5 plan. `notes/rounds/R10.5.md`, `notes/rounds/W.md` |
| 26 | `review-pr3` | Review of pull request #3 (Haley's round headlight) | Merged, v0.5.0 released. `notes/contrib/round-headlight-review.md` |
| 27 | `site-guide` | Side pane (worktree `X:\Games\minecart-site`, branch `site-xp`): side supports, halls and the cart's anatomy in the website's Field Guide | Approved and deployed 2026-12-18. `notes/rounds/site-side-supports.md` |
| 28 | `site-w1a` | Round W1a (Opus; worktree `X:\Games\minecart-site`, branch `site-xp`, herdr tab 'site'): caves, caverns, chasms and every support in the Field Guide | Approved and deployed 2026-12-19, with the Linux download button. `notes/rounds/W.md` |
| 29 | `impl-w1b` | Round W1b (Fable, Gaia, herdr tab 'dev'): the test yard, the what-is-around query, then the supports | Handed off to `impl-w1b-b` (2026-12-19): yard of 27 stations, all supports stay, helix core moved to W2; reaches not set. |
| 30 | `env-retro-3` | Side pane (Fable; worktree `X:\Games\minecart-retro`, branch `retro-env-3`): the nine impl-r10-5 retro items | Done 2026-12-19, all nine on main. `notes/RETRO.md` "What changed (env-retro-3)" |
| 31 | `linux-build` | Side pane (Opus, Gaia; worktree `X:\Games\minecart-linux`, branch `linux-build`): a Linux download for v0.5.0 | Published on v0.5.0 2026-12-19; the site button is `site-w1a`'s. PROCESS-release, DECISIONS 2026-12-19 "a Linux download" |
| 32 | `impl-w1b-b` | Round W1b continued (Fable, Gaia, `X:\Games\minecart` on main): the feet fault, the reaches, the choice of a support | Done, W1 finished on the user's word 2026-12-20; handed off to `impl-w2`. `notes/rounds/W.md` "W1b continued" and "W1 is finished" |
| 33 | `impl-w2` | Round W2 (Fable, Gaia, `X:\Games\minecart` on main): the world on paper | Grilled; first look on its second page (one ribbon formula for every hollow), waiting for the user. `notes/rounds/W.md` "W2, first look, second page" |
