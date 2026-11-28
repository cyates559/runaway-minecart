# Status

**Phase:** A (spec review loop)
**Next step:** review pass 4 (`review-4`): check review-3's edits (SPEC §4.3 balance condition, §5.3 exemptions (i)/(ii) + segment = piece + DeadEnd leaves, §5.4 `switch_sep_len` 30 m / `trap_len` 40–80 m, §6.1 "discarding never un-carves", §7.2 dodge pose `φ_dodge`, §14 determinism test wording, §16 new rows, §18 R2/R6/R8 notes) and the defaults logged in DECISIONS.md. review-1's physics (§4.3 lift thresholds) and review-2's planner timing (§5.3 segment-entry events) have each been verified by a later pass and need no re-check. Three passes in a row have found blocking issues; if pass 4 is clean, start Phase B.
**Review passes so far:** 3 of max 5 before asking the user

## Pane log

| # | Agent | Job | Result |
|---|---|---|---|
| 0 | (planning pane) | Grilled the user on the game, wrote `SPEC.md` v1, grilled the user on the relay process, wrote `notes/`, ran git init, spawned `review-1` | Done |
| 1 | `review-1` | Spec review pass 1 | **Not clean.** Added the missing round breakdown (SPEC §18, 17 rounds), fixed two-wheeling being impossible (`y_max > b`, balance knobs), made the planner deterministic (fixed stubs, canonical extension order, branch cap), added missing tuning constants, Bevy version rule. No user questions asked; all defaults logged in DECISIONS.md. Spawned `review-2` |
| 2 | `review-2` | Spec review pass 2 | **Not clean.** Verified review-1's §4.3 physics numerically (OK). Fixed planner determinism (planning only at segment-entry events), the clearance check rejecting all piece joins and switches (path-distance exemption, `R_min`, `switch_sep_len`), predicted speed split into `v_lo`/`v_hi`, dead ends no longer depend on R7's obstacle test, plus small round-breakdown clarifications (fog in R1, tube fork culling in R5, merge-ins generated backwards). No user questions asked; defaults logged in DECISIONS.md. Spawned `review-3` |
| 3 | `review-3` | Spec review pass 3 | **Not clean.** The clearance exemption still rejected every switch (sibling path distance is the sum of both offsets, so review-2's 40 m skip covered only 20 m of separation) → explicit sibling exemption, `switch_sep_len` 30 m. The two-wheel balance had the wrong sign (`y = b − h·tan φ`, not `+`), which made review-2's §7.2 side-obstacle pose unholdable → fixed `φ_dodge` pose with a holdability check. `trap_len` raised above `switch_sep_len`. Added "discarding never un-carves" to §6.1 and small clarifications (segment = piece, DeadEnd leaves, determinism test phases, R6 bot fallback, R8 pre-mesh). No user questions asked; defaults logged in DECISIONS.md. Spawned `review-4` |
