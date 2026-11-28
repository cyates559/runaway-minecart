# Status

**Phase:** A (spec review loop)
**Next step:** review pass 3 (`review-3`): check review-2's edits (SPEC §4.5 landing/dead end, §5.3 segment-entry planning + clearance exemption + speed band, §5.4 switch geometry, §5.5 merge-ins, §7.2, §14 tests, §16 new rows, §18 R1/R2/R3/R5/R6/R7/R12) and the defaults logged in DECISIONS.md. review-1's physics (§4.3) was verified by review-2 and needs no re-check.
**Review passes so far:** 2 of max 5 before asking the user

## Pane log

| # | Agent | Job | Result |
|---|---|---|---|
| 0 | (planning pane) | Grilled the user on the game, wrote `SPEC.md` v1, grilled the user on the relay process, wrote `notes/`, ran git init, spawned `review-1` | Done |
| 1 | `review-1` | Spec review pass 1 | **Not clean.** Added the missing round breakdown (SPEC §18, 17 rounds), fixed two-wheeling being impossible (`y_max > b`, balance knobs), made the planner deterministic (fixed stubs, canonical extension order, branch cap), added missing tuning constants, Bevy version rule. No user questions asked; all defaults logged in DECISIONS.md. Spawned `review-2` |
| 2 | `review-2` | Spec review pass 2 | **Not clean.** Verified review-1's §4.3 physics numerically (OK). Fixed planner determinism (planning only at segment-entry events), the clearance check rejecting all piece joins and switches (path-distance exemption, `R_min`, `switch_sep_len`), predicted speed split into `v_lo`/`v_hi`, dead ends no longer depend on R7's obstacle test, plus small round-breakdown clarifications (fog in R1, tube fork culling in R5, merge-ins generated backwards). No user questions asked; defaults logged in DECISIONS.md. Spawned `review-3` |
