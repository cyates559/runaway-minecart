# Decisions log

Append new entries at the bottom. Each entry gives the date, who asked, the decision, and (where useful) the user's own words.

## 2026-11-27: Initial grilling (planning pane)

### Game

- **Camera:** third-person chase.
- **Physics:** hybrid. A custom on-rail sim handles the cart on the track, and the cart becomes an Avian ragdoll when it derails. The user wants to "rely on physics wherever possible".
- **Fail states:**
  - Tip-over, obstacle hit, gaps, and stalling.
  - Stalling only applies because a brake exists.
  - User: *"track gaps can be one sided, forcing the player to lean one way or the other over the side that has a gap"*.
- **Branches:** use every branch kind (safe/rich/fast/trap).
  - User: *"the trap should only apply if the user has enough time to react … (this could get harder as you progress)"*.
  - Gems are **part of the terrain, not floating pickups**. More gems nearby means more points, and also harder obstacles.
- **Speed control:** brake only, for now. The user also wants **leaning to affect speed**. In the spec this is scrub from an unbalanced roll moment, plus lower rolling resistance on two wheels.
- **Switch choice:** decided by which way you lean at the frog. User: *"i don't want the default path to be marked, it should be a gamble if the user doesn't lean at all"*. A neutral lean means a seeded coin flip.
- **Lean range:** the cart can go up on two wheels.
- **Platforms:** macOS, Windows, Linux, with gamepad support. No web or mobile for v1.
- **Terrain:** marching tetrahedra, flat-shaded, one color per triangle, no textures.
- **Biomes:** User: *"Biome should shift back and forth as you go. Some sections could be sunlight, some could feel deep underground, and it doesn't have to make sense exactly, it can be a weird infinity mine."*
- **Space:**
  - Tight tunnels, huge caverns, and other tracks visible around the player's.
  - Destructible terrain is low priority.
  - User idea: tracks **merge into** the player's branch for a sense of connectivity. The player can't reach those tracks because the cart can't go backwards.
  - User: *"if you do go backwards too long maybe another cart could crash into you"*. This became the runaway cart.
- **Scoring:** distance plus gem proximity.
- **Difficulty:** biome-driven spikes, rarer safe options, less reaction time, and creeping speed. User: *"we could also reduce the friction over time if adding gradient is too difficult"*.
- **Meta:** seeded runs, local high scores, ghost replay.
- **Crash:** slow-mo ragdoll, then restart.
- **Audio:** procedural SFX only, no music for v1.
- **Physics crate:** Avian.
- **Rider:** none in v1, cart only.
- **Lean feel:** analog with momentum.
- **First milestone:** a feel-first greybox (cart physics on simple tube walls before any voxel work).

### Process

- Fable panes run in herdr as a relay (see `PROCESS.md`). Every pane closes itself after handing off, and that includes the original planning pane.
- **Review loop stop rule:** stop when a pass finds no blocking issues. Nitpicks go to OPEN_QUESTIONS. Cap at 5 passes, then ask the user.
- **Between rounds:** each round pane does a scoped review of its own section, then builds. There is no full review loop between rounds.
- **The user tests after every round.** A round pane closes only after the user explicitly approves the round.
- Spawned panes run in **auto** permission mode.
- **Git:** remote `zeus` at `10.0.0.1:Documents/minecart`. Commit at every handoff and every approved round.

## 2026-11-27: Review pass 1 (`review-1`)

No user questions were asked. Every item below had an obvious default, so review-1 chose it and wrote it into `SPEC.md`. `review-2` should check them; the user can veto any of them.

### Blocking: the spec had no round breakdown

- `PROCESS.md` makes the round breakdown the source of truth for Phase B, but `SPEC.md` only had milestones. Added **§18** with 17 rounds (R1–R17), each with a build list, a "How to test" checklist and an exit criterion. §15 now points to §18.
- **Ragdoll before hazards:** R4 (Avian derail, slow-mo, score card) comes before switches (R5) and hazards (R6–R7), so every later hazard round is testable with a real crash. R2–R3 use a placeholder "DERAILED — press R" freeze overlay that R4 deletes.
- **Greybox tube** for R1–R7: an inside-out flat-shaded ring tube, radius 3.5 m, flat floor 1.2 m below the rails. It also serves as the ragdoll collider until voxels exist (R9).
- **Splitting a round:** if an impl pane finds a round too big, it ships a playable subset, inserts the remainder as a new round right after, and renumbers. Recorded in §18.

### Blocking: two-wheeling was impossible with the starting values

- With `y_max = 0.35 < b = 0.45`, the center of mass can never pass the rail on a straight, so the inside wheels can only lift in curves. The user wants two-wheeling and one-sided gaps, so **`y_max` must exceed `b`** (now 0.6 m).
- Consequence: the two-wheel pose is an **unstable balance** (inverted pendulum, like a wheelie in Trials). Added roll inertia `r_g`, roll damping `c_roll` and an optional balance assist `k_assist` (off by default) as the tuning knobs, and made this R2's explicit job.
- Fallbacks if R2 can't make it feel good: raise `k_assist`; last resort is kinematic roll (lean drives `φ` directly), which needs the user's decision because it weakens the "physics decides" pillar.
- Made the four-wheel → two-wheel transition explicit (`x_eff` rule), defined `M_unbalanced` so scrub is computable, and made the roll state `(pivot, φ)` so a missing rail is representable.
- **Rail catch:** over a one-sided gap, wheels that dip into the gap catch the resumed rail if they are less than `rail_catch` (5 cm, flange height) below it; deeper → derail.

### Other defaults chosen

- **Bevy version rule:** pin the newest Bevy that Avian, leafwing-input-manager and bevy_egui/bevy-inspector-egui all support, not "latest stable". impl-r1 records the versions.
- **Planner determinism:** pure function of (seed, choice sequence); never reads live cart state; always extends the live branch that ends soonest (ties by `segment_id`). The unchosen branch becomes a fixed **60 m stub** kept in the clearance hash. "Generate until out of view" was removed because it depended on camera timing and would have broken determinism.
- **Branch cap:** at most 2 unresolved switches ahead (≤ 4 live leaves), switches ≥ 80 m apart.
- **Trap branches:** the action point is the frog, so the tell must be visible `T_react` before the frog.
- **Full gaps:** sized so the un-braked predicted speed clears them with ≥ 20 % margin.
- **Side obstacles:** the planner places the rectangle in the region the cart covers at rest but not in the intended two-wheel pose, and rejects it if that region is thinner than 0.15 m. Note: on a straight the steady two-wheel angle is small, so side obstacles will mostly be viable in curves.
- **Runaway cart:** spawns 40 m behind along the path travelled, scripted mover at 12 m/s, no sim of its own; track/terrain kept ≥ 120 m behind the cart.
- **Distance score:** furthest point reached, so rolling back and forth earns nothing.
- **Floating origin:** rebase only while OnRail, never during Airborne/Derailed.
- Brake input renamed `β` (it collided with gauge half-width `b`). Coordinate frame stated (Bevy default, +Y up, meters). Cart cross-section dimensions added to §16 for the obstacle test and the tub mesh.

## 2026-11-27: Review pass 2 (`review-2`)

Checked review-1's edits (§4.3–4.5, §5.3–5.4, §7, §16, §18). The physics in §4.3 holds up: the `x_eff` rule, the lift thresholds (≈ 0.8 g no lean, ≈ 1.9 g full inward lean) and the two-wheel balance point (`y ≈ b + h·tan φ`) all check out against the §16 values. No user questions were asked; every item below had an obvious default. `review-3` should check them; the user can veto any of them.

### Blocking: planner timing broke the determinism claim

- §5.3 said the planner is a pure function of `(seed, choice sequence)` but also planned "to a horizon ahead of the cart". How much of the unchosen branch had been planned (and therefore which pieces it blocked through the clearance check) at the moment of a frog crossing depended on sub-step timing, so two runs with the same seed and choices could differ, and ghosts would desync.
- **Fix:** the planner runs only at **segment-entry events** and plans every live leaf to `H = max(250 m, 8 s·v_hi)` past the end of the segment just entered. At a frog the order is fixed: record the choice, cut the stub and drop the rest from the clearance hash, then plan. Added a step-phase determinism test to §14 and R3.
- Also resolved the §5.3 contradiction between "the hash keeps every sample ever planned" and "the rest is discarded": discarded samples are removed.

### Blocking: the clearance check rejected every switch and every piece join

- A new piece's samples are always within 6 m of the previous piece's last samples, and a switch's two branches start on top of each other. Without an exemption the check rejects everything.
- **Fix:** samples less than `clearance_path_skip` (40 m) apart along the graph are not checked against each other. Within that distance geometry is kept apart by a minimum arc radius `R_min` (8 m), the explicit helix rule and a `switch_sep_len` (40 m) over which branches diverge to ≥ `clearance`.

### Blocking: predicted speed used for both fairness and gap sizing

- Reaction-time checks need an *upper* bound on arrival speed; full-gap sizing needs a *lower* bound (an un-braked but badly leaning player must still clear it). One number can't be conservative for both.
- **Fix:** the plan gives a band `v_lo` (four wheels, no lean, no brake) / `v_hi` (two wheels where possible, zero scrub). Fairness uses `v_hi`, gaps use `v_lo`.

### Blocking: R6 dead-end crash depended on R7's obstacle test

- R6 said taking a Trap branch "ends in a crash into the buffer", but the buffer stop needs the cross-section polygon test that R7 builds.
- **Fix:** running off the end of the rails at a `DeadEnd` goes straight to Derailed (Avian does the falling); §4.5 states this. R6 dead ends are broken rails at a rubble pile `trap_len` (30–80 m) past the frog; buffer stops and center blocks arrive in R7. Landing (§4.5) now also requires rails to exist at the landing `s`.

### Other defaults chosen

- **Greybox fork rendering (R5):** two overlapping inside-out tubes would show each other's walls cutting across the view and hide the other branch, which the R5 test needs visible. Tube triangles whose centroid lies inside the sibling branch's tube are dropped.
- **Merge-ins (§5.5, R12):** generated by running the turtle backwards from the merge frog (a switch in reverse), so no bridge solver is needed.
- **Side obstacle pose (§7.2):** the "intended two-wheel pose" is the balance angle at `y = (b + y_max)/2`, not full lean, because full lean is past the balance point and can't be held.
- **One-sided gap length** `gap_len` 5 → 20 m with difficulty (new §16 row). The two-wheel pose is an unstable balance, so hold time must be bounded.
- **`friction_scale(d) = 1 − 0.3·d`** (was named but never defined).
- **Distance fog from R1** (plain grey) so the generated track's end never pops into view in the greybox rounds.
- **R2 checklist notes:** with `h/b = 1.22`, "over-banked curve taken slow tips inward" needs a bank ≳ 50° at low speed, so the demo piece uses one; `k_2w = 0.8` gives only ~1.6 % speed difference, so the test says to lower it if invisible.
