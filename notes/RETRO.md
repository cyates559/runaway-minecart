# Retrospective: Phase A (five review passes), written by `review-5` on 2026-11-27

Asked for by the user. Keep this short and append to it at later checkpoints (end of M1, end of M2, …).

## What worked

- **Reviewers re-deriving each other's math.** Pass 3 caught a sign error in pass 2's balance equation that would have made side obstacles unplaceable; pass 3's fix was then verified numerically by pass 4. Fresh eyes per pass is the single most valuable thing the relay did.
- **"Fix with the obvious default, log it, move on."** No pass blocked on the user. The spec went from "milestones only" to a 16-round breakdown with checklists in one day of wall-clock time.
- **The notes survive pane death.** Each pane's DECISIONS entry reads as a complete story; review-5 could reconstruct everything from the repo alone.
- **The round breakdown rule (every round ends in `cargo run`)** forced real ordering decisions early (ragdoll before hazards, f64 from R1, tube colliders until R9) instead of leaving them to be discovered mid-implementation.

## What did not work

- **Five passes with zero user contact.** Every pass found something, so the loop never terminated by itself and the user saw none of ~25 defaults until the cap forced a conversation. When the user finally looked, they cut a whole feature (ghost) in one sentence, which four passes had spent effort making robust. **The cap did its job but too late.**
- **The "clean pass" exit criterion is unreachable for a spec this size.** A careful reviewer of a 750-line physics-and-procgen spec will always find a substantive hole. The loop should have been bounded by *diminishing returns*, not by cleanliness.
- **Reviewers optimised for a goal the user did not hold.** Much of the planner-determinism work (sub-step timing, step-phase tests) was justified by ghosts and bit-exact replays. Nobody asked whether the user cared about bit-exactness. A single question at pass 2 ("how deterministic does this need to be?") would have saved work.
- **The spec grew denser with every pass.** Long parenthetical derivations now live inside normative text (§5.3, §5.4, §7.2). Correct, but harder for an impl pane to scan.

## Changes to try in Phase B

1. **Check in with the user at every round boundary with a short recap of defaults chosen**, not only "please test". PROCESS already requires user approval per round, which gives the cadence for free.
2. **Batch non-blocking spec questions and ask them in bulk** at the round boundary (via `AskUserQuestion`, grill-style) instead of parking everything indefinitely in OPEN_QUESTIONS.
3. **Ask "do you care about X?" before engineering for X.** If a rule exists only to serve a feature, name the feature in the spec so it can be cut with the feature.
4. **If a future spec review loop is needed, cap it at 2–3 passes** and make the exit criterion "the last pass changed nothing an impl pane would build differently *in the next three rounds*", not "the spec is clean".
5. **Keep derivations out of normative text.** Put them in a "Why" sub-bullet or in `notes/`, keep the rule itself one sentence.
