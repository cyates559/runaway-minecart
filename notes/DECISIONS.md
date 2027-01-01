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

## 2026-11-27: Review pass 3 (`review-3`)

Checked review-2's edits (§4.5, §5.3–5.5, §7.2, §14, §16, §18) and re-derived the two-wheel balance. No user questions were asked; every item below had an obvious default. `review-4` should check them; the user can veto any of them.

### Blocking: the clearance exemption still rejected every switch

- review-2's exemption skipped samples less than `clearance_path_skip` (40 m) apart *along the graph*. For the two branches of a switch that path distance is the **sum** of their distances past the frog, so two sibling samples 20 m past the frog (40 m apart along the graph, about 2 m apart in space) were checked and failed. Every switch would have been rejected.
- **Fix (§5.3):** a second explicit exemption: sibling branch samples are not checked against each other while both are less than `clearance_path_skip` past the frog. `switch_sep_len` drops 40 → 30 m so the branches are already ≥ `clearance` apart (and still diverging) when the check resumes. Verified that `R_min = 8 m` keeps a single path from self-approaching within 6 m in less than 40 m of path (a 315° arc of radius 8 is 44 m), so exemption (i) is safe.

### Blocking: the two-wheel balance had the wrong sign, which broke the side-obstacle rule

- review-2 wrote the balance point as `y ≈ b + h·tan φ`. It is `y_bal = b − h·tan φ` (right pivot, straight): with the center of mass above and outside the pivot, rotating further moves it further out, so holding a steeper angle takes **less** lean, and every angle up to `φ_fail` is holdable on a straight. In a curve with tilt `θ`: `b − h·tan(φ + θ)` for lifting the inner wheels, `b − h·tan(φ − θ)` for the outer wheels (which cannot even be started once `θ ≳ 15°`). §4.3 now states this.
- Consequence for §7.2: the "intended two-wheel pose" at `y = (b + y_max)/2 > b` is **past** the balance point and cannot be held, so no side obstacle was ever placeable. **Fix:** the dodge pose is a fixed roll `φ_dodge` (25°, lowered in 5° steps to `φ_dodge_min` = 10° if needed) that must be startable and holdable with `|y_bal| ≤ 0.8·y_max` at both ends of the speed band; the shrink margin got a value (`obstacle_margin` 0.1 m).
- Also corrected the two parked notes that relied on the wrong sign (OPEN_QUESTIONS: "two-wheel angle on straights", "keyboard two-wheeling").

### Blocking: a Trap dead end could sit inside the other branch's clearance

- `trap_len` started at 30 m while the branches only reached `clearance` apart after `switch_sep_len`. **Fix:** `trap_len` 40–80 m, always > `switch_sep_len` (now 30 m).

### Other defaults chosen

- **Discarding never un-carves (§6.1):** when the unchosen branch is cut to its stub, its tunnel stays carved in the density; only rails, ties and hazards are removed and a rock plug is added at the stub end. Un-carving would remesh visible chunks into rock right after a choice.
- A segment is one piece; `Continue` nodes are piece joins. `H` uses `v_hi` at the current segment's end. `DeadEnd` leaves are never extended, so "plan to the horizon" excludes Trap branches. Discarding a branch also drops its descendants.
- §14 determinism test: "step phases" means the same scripted inputs with the cart started 0, ⅓, ⅔ of a step's travel further along, so frogs are crossed at different sub-step positions.
- R6 fairness bot: needs a PD balance controller for one-sided gaps; if too much for R6, ship a planner audit (tell duration at `v_hi`, pose holdability) and move the AI bot to R7.
- R8: pre-mesh whatever the planner produced at run start (≥ `H` past the first segment) rather than "~400 m", so R8 doesn't need a different horizon from every other round.

## 2026-11-27: Review pass 4 (`review-4`)

Checked review-3's edits (§4.3 balance condition, §5.3 exemptions, §5.4 lengths, §6.1, §7.2 dodge pose, §14, §16, §18) and re-derived them numerically: the balance sign `y_bal = b − h·tan φ` is right (the rotated center of mass sits over the pivot to 1e-17), the 62° inner-lift and 15° outer-lift limits hold, a 6 m self-approach on `R_min = 8 m` needs 44 m of path, the 25° dodge moves the tub edge 0.15 m (bottom) / 0.45 m (top) inward, and 3 m of lateral offset over 30 m is a ~150 m radius yaw. All of that stands. No user questions were asked; every item below had an obvious default. `review-5` should check them; the user can veto any of them.

### Blocking: a Trap tell at the dead end alone fails line of sight

- §5.4 put the Trap tell at the rubble pile / buffer stop `trap_len` (40–80 m) past the frog. From `T_react·v_hi` (60–75 m) before the frog, a point 40 m past it on a branch yawing away at ~150 m radius is already 3.2–3.5 m lateral of the trunk (the greybox tube radius is 3.5 m); at 60–80 m it is 6–10 m out, behind the wall. The fairness check would have rejected almost every trap, so the branch kind the user explicitly wants would hardly ever appear.
- **Fix:** the tell starts **at the frog**: broken and missing ties, bent rails and no lamps along the whole Trap branch, with the pile only closing it off. The fairness ray targets the first metres past the frog. §5.4, §7.2 and R6 updated.

### Blocking: the planner could generate unavoidable stalls

- §5.3 allowed climbs ("stalling is possible") with no bound. A climb that brings the predicted `v_lo` to zero kills an un-braked, neutrally leaning player with nothing they could have done, which breaks pillar 4.
- **Fix:** speed floor `v_min_plan` (4 m/s) on `v_lo` along every planned piece. Stalls now come only from braking or leaning wrong. Test added to §14 and R3.

### Blocking: braking to a stop on a flat was a soft lock

- §7.6 started the runaway timer only for `v < 0`. On a flat piece a cart braked to rest has `v = 0` and gravity along the track is zero, so nothing ever happens.
- **Fix:** the timer runs while `v < v_stall` (0.5 m/s), armed once the cart has exceeded `v_stall` for the first time so the standing start (≈ 1.3 s to reach 0.5 m/s on the −3° start) does not trigger it.

### Blocking: f64 in the pure crates from R1

- §6.4 wants f64 generation coordinates but R1 did not say so, and R9 (floating origin) would otherwise have to rewrite the sample, graph, hash and sim types from f32. PROCESS forbids big-bang rewrites between rounds. **Fix:** R1's build list requires f64 positions and arc lengths in `minecart_gen` and `minecart_sim`; only the Bevy crate converts to f32.

### Other defaults chosen

- **Fog counts toward line of sight (§7.1):** a tell is visible only while fog transmittance ≥ `fog_vis_min` (0.5); the planner caps tell distance at the fog's `vis_range`. Fog that hides the ≥ 250 m horizon must still leave ~60–90 m plus the hazard length clear. Constrains R1's grey fog and R11's biome fog.
- **One-sided gap rail choice (§7.2):** the planner removes a rail only where lifting that side passes the same startable/holdable test as the dodge pose, so in curves the missing rail is nearly always the inner one. R6's planner audit already implied this.
- **Clearance envelope (§6.1)** is the cross-section swept over all roll angles up to `φ_fail` about either rail (~±1.1 m, 1.3 m up), not the resting cart.
- **Discarded segments stay in the carve list** for the whole run so chunk contents never depend on when a chunk was first meshed (needed for the §14 chunk-hash test).
- Wording: the side-obstacle row no longer says two-wheeling is "easiest in curves, where the angle is large" (that relied on the old wrong balance sign); R8 notes that ragdoll colliders stay on the hidden tube until R9; §4.6's "R1–R7" became "R1–R8".

## 2026-11-27: Review pass 5 (`review-5`)

Checked review-4's edits (§5.3 `v_min_plan`, §5.4 tell at the frog, §6.1 envelope and carve list, §7.1 fog, §7.2 gap rail choice, §7.6 `v_stall`, §14/§16 rows, R1 f64, R3/R6/R7/R8 notes) and re-derived the numbers: the 45° envelope reaches x = 1.09 m and y = 1.27 m (so ±1.1 / 1.3 m is right), the 62° full-lean lift limit holds, exp² or linear fog can leave ~110 m clear while hiding 250 m. All of review-4's edits stand. The §5.4 parenthetical understated the lateral offset (a 150 m radius gives ≈ 5 m at 40 m past the frog, not 3–3.5 m); corrected in passing, the conclusion is unchanged. No user questions were asked about the items below; every one had an obvious default. **Per PROCESS, pass 5 was not clean, so the user was asked whether to keep reviewing or start Phase B** (see STATUS.md for the answer).

### Blocking: the planner could build unsurvivable curves

- §5.3 bounded stalls (`v_min_plan`) but nothing bounded curves. A radius-`R_min` arc at `v_hi` is many g; full inward lean only holds ≈ 1.9 g (62° tilt) on four wheels, and full braking over `T_react` sheds only ~10 m/s on a descent early on and ~5 m/s late. The §7.1 fairness rule checks only that the tell is *visible*, so the R6 fairness bot would have reported "zero unfair deaths" while a perfect player tips over on a visible bend. Same pillar-4 reasoning as review-4's speed floor.
- **Fix (§5.3 "Curve survivability"):** `θ(v) = atan(v²κ/g) − bank`; the survivable window `|θ(v)| ≤ θ_curve_max` (50°, leaving ⅓ of the lean range as margin: at 50° staying flat needs 34 % inward lean) must contain `v_lo` and overlap `[v_brk, v_hi]`, where `v_brk` is full braking from `v_hi` over `T_react(d)`. New §16 row, §14 test, R3 build item and checklist line.

### Blocking: airborne sections in curves

- An airborne cart flies straight; `lateral_tol` is 0.3 m but a 15 m flight over a 50 m-radius curve drifts 2.25 m. Nothing said crests, drops or full gaps must be straight, and nothing stopped a turning piece from reaching `f_u ≥ 0` at `v_hi`.
- **Fix (§5.3 "Airborne only on straights"):** Crest, Drop and full gaps have zero yaw and zero bank through the landing; turning pieces keep `f_u ≤ −lift_margin·g` (0.2 g) at `v_hi`. §7.2 rows, §14 test, R3 and R6 updated.

### Blocking: a switch could have two Trap branches

- Branch kinds were drawn independently, so both branches of a switch could be `Trap`, a guaranteed death. **Fix (§5.4):** at most one Trap per switch; the coin flip may still pick it (the user's intended gamble). R5 build item updated.

## 2026-11-27: User decisions after review pass 5 (via `review-5`)

The user read the recap of passes 1–5 and decided:

- **Ghost replay is dropped from v1.** User: *"we can drop the ghost feature honestly. that sounds like it's complicating things."* Removed from §2, §9, §12, §14, M6 and the round list; old R15 (Ghost) deleted, so the breakdown is now **16 rounds** (R15 Audio, R16 Polish/release). Parked in §17 with the transform-playback idea in case it returns.
- **Determinism is scoped to track and terrain.** User: *"The seeds don't need to be completely deterministic, but there should be some determinism involved, like I suppose just the tracks and terrain itself."* §12 now promises only that the same seed and branch choices give the same track graph, hazards and terrain. The sim, scoring, particles and audio need not be reproducible. The §5.3 segment-entry planning rule stays, because it is what keeps the *track* independent of frame timing (and it is simpler than a continuous horizon anyway); the §14 determinism test compares segment and chunk hashes only.
- **The defaults chosen by review-1 through review-5 stand.** User: *"the other decisions seem like you've got the hang of things."*

## 2026-12-03: Process correction (user, via `review-5`)

- **Every pane must get the user's explicit go-ahead before spawning the next pane.** User: *"I meant for each pane to have human contact before starting a new pane... so this kind of ran away from me a bit."* The planning pane's PROCESS.md had automatic spawning; that was a transcription error of the user's intent, not a decision. PROCESS.md now has this as rule zero, Phase A step 6–7 and Phase B step 5–6 were rewritten, and `notes/RETRO.md` records the root cause. The only exception is a same-job continuation pane when context runs out.

## 2026-12-03: Creative-feel review with the user (via `review-5`)

The user read a summary of the feel-affecting decisions from passes 1–5 and:

- **Tabled the two-wheel balance model.** User: *"maybe for two wheel balancing we can table that decision... I'll want to try the game to get a feel for which actually feels right with the difficulty of the game. it's possible I'll want both modes (easy vs hard)."* R2 now builds three `RollMode`s behind a live toggle: `Physical` (raw inverted pendulum), `Assisted` (`k_assist > 0`) and `Kinematic` (lean drives `φ` directly, rail constraints and tip-over still physical). The user decides after playing R2, possibly keeping two as an easy/hard setting. §4.3, §16 note and R2 updated. The planner's holdability tests (§7.2) are written against the physical model and are trivially satisfied in kinematic mode.
- **Approved everything else** in the feel summary: hazard poses around 25°, the four fairness rules, trap tells from the frog, 60 m stubs, stop-for-3 s runaway, crashes in R4, fog as a gameplay constraint, furthest-point scoring, greybox tube for R1–R7. User: *"I like everything else so far."*

## 2026-12-03: Round 1 defaults (`impl-r1`)

No user questions were asked; every item had an obvious default. The user can veto any of them at the R1 check-in. Details in `notes/rounds/R1.md`.

- **Versions:** Rust 1.100.1 pinned in `rust-toolchain.toml` (the machine's default stable was 1.69, Bevy 0.20 needs ≥ 1.97). Bevy 0.20.1, leafwing-input-manager 0.22.0; avian3d 0.8.0, bevy_egui 0.43.1 and bevy-inspector-egui 0.38.0 are recorded for R2/R4 but not yet depended on. Bevy features `3d` + `ui`, audio off.
- **Greybox tube follows the level frame** (yaw/pitch only; floor stays level under bank). Resolves the parked "tube frame under bank" question. Tube axis sits 0.8 m above the rail plane so the floor chord is 1.2 m below the rails and ~5.7 m wide.
- **Cart starts 20 m into the track** so the camera has tube behind it from frame one.
- **Keyboard lean** ramps up and decays at the same 3 /s; a deflected stick (> 0.08) overrides the keys with its proportional value.
- **Esc pauses** the sim already in R1 (free, useful for testing). R4 owns the real pause menu.
- **Ties are one merged mesh per segment** rather than GPU instances; same look, simpler.
- **Dev tools added beyond the R1 list:** F12 screenshot, `--shot-at`, `--exit-at`, `--autobrake`, and a frame-hitch log. Reason: panes cannot see the screen, and the user's screen-recording permission is not needed if the game screenshots itself. Keep these for every later round.
- **Piece conventions:** yaw positive = left, pitch positive = nose up, geometric bank = right-hand rotation about the tangent (positive raises the left rail); `Piece::Arc { bank_in }` chooses the sign so positive is "into the turn".

## 2026-12-03: R1 play-test feedback (user, via `impl-r1`)

- **Lighting: evenly lit greybox with wall lamps at intervals; the cart light is a headlight, not a torch.** User: *"evenly lit is probably better, with lanterns placed at intervals... if the light only goes forward it should be more of a headlight on the front of the minecart, not like a torch."* Ambient brightness 420, wall lamps every 14 m alternating sides (point lights, no shadows), headlight spot on the tub's front face. The user also noted a lit cart "will be useful for different biomes", so R11 should keep a dark-biome option where the headlight carries the scene. SPEC §9 wording ("lantern" / "wall lamps") stands; the lantern is a headlight.
- **Camera feel approved** as built (6.5 m back, 2.4 m up, lookahead 6 + 0.6·v, FOV 62°→84°).
- **Brake `μ_brake` 0.35 → 0.45.** User: *"a tad more aggressive... close enough for now."* §16 updated.
- Two ideas parked for later (OPEN_QUESTIONS "Parked by impl-r1"): **stray-cart obstacle** and **game / map modes** including an attention-span mode (peaceful stretches, then a burst of obstacles).

## 2026-12-03: Round 2 defaults (`impl-r2`)

No user questions were asked before the build; every item had an obvious default. The user can veto any of them at the R2 check-in. Details in `notes/rounds/R2.md`.

- **Torque sign (parked by review-3) resolved:** `φ > 0` (left wheels up) is a clockwise rotation seen from behind, so the two-wheel torque in code is `c_y·f_r − c_x·f_u`, the negative of the spec's `cross2`. Verified by the straight-line test (`y > b` → `φ̇ > 0`, then tip-over at `φ_fail`). SPEC §4.3 now says so.
- **`Assisted` = the raw pendulum plus `τ_assist = −k_assist·(φ − φ_balance)`** with `φ_balance` computed from the *current* lean and clamped to the pivot's side (so a full lean still lifts the wheels instead of chattering at the threshold). `k_assist = 5`: below the pendulum's own stiffness (≈ 5.4), so it slows the fall-over without making the pose stable. The slider goes to 20 for a fully stable variant.
- **`Kinematic` is defined on `x_eff`, not on `u`.** `φ_target` is proportional to how far the effective-gravity line falls outside a deadband (0.15 m), reaching 30° at `y_max`, smoothed at 8 /s. On a straight that is exactly "lean drives φ"; in a curve the tilt is included so leaning *inward* still keeps four wheels down (a pure `u → φ` mapping would have lifted the outer wheels when leaning into a curve, the one pose that is unholdable). Tip-over still happens in curves taken too fast, ≈ 10° later than the physical cart. Wheels in a gap always follow the physics.
- **Landing restitution:** a landing whose bounce `e_land·ω` is below 0.15 rad/s settles straight to four wheels; a harder one bounces once on the pivot. Kinematic landings always settle.
- **Rails are a per-step input (`Rails {left, right}`)**, always both present in R2; the §14 gap tests already run against it so R6 only has to supply the data.
- **Demo loop** (`RepeatingSource::r2_demo`): 180 m straight, S-bend, 20° drop, under-banked arc R 45 (arrival ≈ 21 m/s, tilt ≈ 50°), a climb (a `Drop` with a negative angle) to ≈ 12 m/s, over-banked sweeper R 60 bank 60° (tilt ≈ −46°), adverse bank R 40 bank 20° (tilt ≈ 43° at ≈ 12 m/s), banked sweeper home. The bank on the over-banked curve was lowered from 65° to 60° so a player who brakes into it to 5 m/s (tilt −58°) can still hold it with a full outward lean (limit 62°).
- **Tuning panel is hand-written egui**, not bevy-inspector-egui: the tunables live in the Bevy-free sim crate and cannot derive `Reflect`. F2 toggles it; Tab / gamepad Select cycles the roll mode; F3 gizmos.
- **Restart (R / Enter / A) works only while DERAILED** (plus a button on the panel), so a stray key cannot end a run. `--restart-after` scripts it for soak tests.
- **Camera roll follows φ at 30 % (6 /s smoothing); shake 0.035 m per rad/s of landing impact, capped 0.22 m, decaying at 7 /s.** Tub sway 6° at full weight shift.
- **HUD uses ASCII** (`deg`, `m/s2`): Bevy's default font has no Greek or degree glyphs.
- Wrote `notes/TESTING.md` (the testing strategy the user asked about mid-round) and `balance_controller` in the sim crate for tests and the R6 bot.

## 2026-12-04: R2 play-test feedback (user, via `impl-r2`)

- **Roll modes: `Kinematic` is the easy mode, `Physical` the hard mode, `Assisted` dropped from the player's cycle.** User: *"the kinematic feels like close to a good easy mode and the physics mode feels like a good hard mode. the assisted mode feels too muted."* `Assisted` stays in the code behind a dev radio on the panel because `k_assist` is also the spec's fallback knob for `Physical`. Tab now toggles between the two player modes (keyboard only: user, *"we won't need a controller shortcut for roll mode"*). The planner (R3+) plans survivability against `Physical`.
- **Tune as we go, structure fixed now.** User asked whether to settle the tuning before proceeding; agreed to proceed: every roll constant is live on the panel and read parametrically by later rounds, so number changes stay cheap, while the *set* of modes is what later rounds depend on. The roll numbers in SPEC §16 are **provisional through R8** (real generated track + fairness bot); a proper feel pass happens then rather than against the hand-built demo loop. R3 should add the golden-run regression (`notes/TESTING.md` §5) so approved feel cannot drift by accident.
- **Copy tuning:** the F2 panel gained a button that puts the live `SimParams` + keyboard ramp on the clipboard as TOML and writes `notes/tuning/latest.toml`, so a feel found mid-run can be handed to the current pane as numbers. The pane that receives one moves them into `SimParams::default()` and §16.
- **Every cart control has a gamepad binding.** User: *"lets make sure each button that controls the cart also has a controller button."* Audit: lean = left stick (and now D-pad, ramped like the keys), brake = right trigger, roll mode = Tab only (no pad button, by the user's choice), pause = Start, restart = A. The user's Xbox 360 pad was mis-mapped (no gilrs database entry for its UUID on macOS: Start on D-pad up, no right trigger), so the app now loads `assets/gamepad_mappings.txt` into `SDL_GAMECONTROLLERCONFIG` and `cargo run --example padmap` writes a mapping for the connected pad. **Brake moved to the left trigger (2026-12-11):** racing convention is LT brake / RT gas; the right trigger stays free for a gas-like input (§17 pump). User: *"convention is more important"* over a one-handed layout; note that lean (left stick) + brake (LT) is in fact playable with the left hand alone. Reading the user's game pane with `herdr pane read` (user offered it) is how the cause was found; panes may do that when the user offers. The HUD shows the gamepad legend when a pad is connected; the DERAILED banner names both keys. Dev tools (F2/F3/F12) stay keyboard-only. SPEC §3 updated.

## 2026-12-11: Round 3 defaults (`impl-r3`)

No user questions were asked before the build; every item had an obvious default. The user can veto any of them at the R3 check-in. Details in `notes/rounds/R3.md`.

- **Greybox clearance is 8 m, not 6 m.** The clearance hash keeps track *centrelines* apart, and the greybox tube is 3.5 m in radius, so two tracks 6 m apart would have interpenetrating tubes (the R3 checklist says "the track never intersects itself"). `PlanParams::clearance` is 8 m until the voxel tunnels arrive; §16 says so. `R_min` 8 m and `clearance_path_skip` 40 m still hold with it (40 m of path on an 8 m radius ends 9.6 m away).
- **A `Grade` piece joins the catalog.** The spec's descent bias "steepens with difficulty", but every existing piece restores the pitch it started with (Drop is net zero), so nothing could change the base pitch. `Grade { len, pitch_delta }` is a straight that changes the pitch; the planner emits one whenever the running pitch is more than a degree from `pitch_base(d)` (−3° → −7°). §5.2 lists it.
- **Speed ceiling `v_max_plan` = 32 m/s on `v_hi`.** The spec expects 5–30 m/s and bounded nothing from above; without a ceiling a steep seed keeps accelerating. Above 85 % of it the planner stops drawing drops, helices and crests and favours climbs.
- **Generated banks are capped at `bank_max` = 40°.** The §5.3 window only has to *overlap* `[v_brk, v_hi]`, so a 60° bank like the R2 demo's would pass yet tip a braked cart inward (parked by impl-r2). Banked sweepers take `bank ≈ atan(v_lo²κ/g) × 0.6–1.3`, clamped to 8–40°.
- **Crest sizing:** crests are 9–15° (+5°·d) humps whose apex curvature is chosen so the fastest cart (`v_hi`, after losing the up-ramp's height) lifts off at 62–85 % of its apex speed, so a full-speed cart visibly jumps (the track falls away behind the apex) while a braked one rolls over; the run-out is `2.2·v_apex + 10` m and the flight check (`v_lo`, mid, `v_hi`, `1.1·v_hi`) must land ≥ 4 m before the piece ends. (A first cut at 75–92 % hugged the track: 0.1 m of height over 0.75 s.) Drops lift off only when fast (≈ 20+ m/s on a 15–20° ramp), which is natural and left alone.
- **Lift-off is exactly `f_u ≥ 0`**, with the §4.5 hysteresis as a one-step `just_landed` flag. The cart leaves with its track velocity and keeps the track's pitch rate (nose-down over a crest). In the air the lean rolls the body with `k_air` (1.0 rad/s² at full lean, damped by `c_roll`; `Kinematic` follows the lean directly). Landing under ≈ 3° of roll is flat; up to `φ_land` (25°) lands on the low side's rail and the pendulum continues; beyond that, or `land_tol` (0.3 m) beside or below the rails, is a `BadLanding` derail. `lateral_tol` is renamed `land_tol` (parked by review-2).
- **The planner's speed model is a copy of the sim's constants** (`SpeedModel::default()` mirrors `SimParams::default()`, asserted by a test) rather than the live-tuned values: the plan must be a pure function of the seed, so the F2 panel cannot feed it. Planner constants (`PlanParams`) are on the panel but apply at the next restart.
- **Line of sight in the greybox** is a 1 m-step ray from the chase camera's position (6.5 m back, 2.4 m up) to the piece start, blocked wherever it leaves the 3.5 m tube around the level-frame axis. It is only required when the bend needs braking (`tilt(v_hi) > θ_curve_max`), per §5.3 "the bend itself is the tell".
- **The speed floor arms once `v_lo` first exceeds `v_min_plan`** (parked by review-4); the survivability window is checked from the first piece (at a standing start the tilt is tiny, so the "after arming" rule parked by review-5 makes no difference and was not added).
- **The first piece is always a 100 m straight** at −3°, so every seed starts calm (the "top of a shaft" start comes later).
- **Segment meshes are built one per fixed step** after the first frame (the plan is ≥ 250 m ahead, the fog 180 m), so an entry event that plans several segments cannot hitch.
- **Testing (notes/TESTING.md §3–5 delivered):** property tests over seeds (`MINECART_SEEDS=N` raises the count), debug-only invariant asserts in `minecart_sim::step`, golden runs for the R2 demo loop and seed 1 plus a golden planner hash list (`UPDATE_GOLDEN=1 cargo test` refreshes them deliberately).
- `cargo run -p minecart_gen --example plan -- --seed N` prints a seed's plan; `--seeds N` prints rejection statistics.

## 2026-12-11: R3 check-in answers (user, via `impl-r3`, before the play-test)

- **Pace stays as built:** calm 8–12 m/s start, 17–25 m/s past 2 km, 32 m/s ceiling. Tune later with the fairness bot (R8).
- **Air roll stays "physics decides" in both modes:** a held lean over a crest can ruin the landing in either mode; `Kinematic` just reacts faster. Judge again with the real crash in R4.
- **Airtime amount is tabled.** User: *"I think it's fine for now but table, I want to see more obstacles and other fun items mixed in before i judge the number of jumps."* Revisit the crest weight and angles once the R6–R7 hazards and the stray-cart / game-mode ideas are in play. Logged in OPEN_QUESTIONS.
- **Helices stay as built** (5 % weight, 1–2.25 turns, R 18–45, near-full inward lean at speed in hard mode).

## 2026-12-12: Round 4 defaults (`impl-r4`)

No user questions were asked before the build; every item had an obvious default. The user can veto any of them at the R4 check-in. Details in `notes/rounds/R4.md`.

- **Avian 3D 0.8.0 with features `3d`, `parry-f32`, `parallel` only** (no debug plugin, picking or scene). It runs in `FixedPostUpdate`, inside the game's 120 Hz fixed loop, so slow-mo and pause apply to it without special handling.
- **The ragdoll inherits the exact rendered pose** (`cart::BodyPose`: pivot-rail roll, track turning rate, roll rate; in the air the flight velocity and carried pitch rate). A `BadLanding` ragdoll therefore starts mid-air.
- **Bodies:** tub cuboid (density 1), four wheel cylinders (density 4) kicked outward 1.2–2.4 m/s, 5 planks + 4 rocks. **Wheels and debris carry damping** as a stand-in for rolling resistance; without it the wheels rolled down the tube for the whole 9 s and the card only ever opened on the timeout.
- **Static colliders are built at crash time** for segments from 30 m behind to 110 m ahead: tube trimesh (same rings as the drawn tube), rail capsules every metre, tie boxes. Building them for every segment all the time would cost memory for nothing.
- **Slow-mo 0.25× held 1.5 s, eased back over 1 s** (smoothstep), all on the real clock; the spec's "~1.5 s" made concrete.
- **Score card timing:** when the **tub** has been still (0.3 m/s, 0.6 rad/s) for 0.6 sim seconds, never before 2.5 real seconds, at 9 real seconds regardless. The tub decides, not the wheels or debris.
- **Crash camera:** orbit 4.5 m out, 2 m up, 0.35 rad/s on the real clock (keeps moving in slow-mo), starting from the angle the chase camera already had, still clamped inside the tube.
- **Menus in plain Bevy UI with a focused button** (Up / Down, D-pad, stick; Enter / A; mouse hover + click), not egui: the score card is player-facing and the egui panel is a dev tool. Hotkeys R / N / Q. **Esc / Start** pause and resume; **B** backs out of the pause menu; Esc on the score card does nothing. The pause menu's default focus is *Resume*, the score card's is *Retry seed*, so A on the pad does the obvious thing on each. R14 restyles.
- **Pause is `Time<Virtual>::pause()`**, which freezes the whole fixed loop (sim, Avian, interpolation). Pausing during the ragdoll show is allowed.
- **R during the ragdoll show retries immediately** ("restarting is instant"); the player does not have to wait for the card.
- **Score = floor(distance)** until R13's gems. The card shows distance, score and seed.
- **New seed draws a random seed** with the launch generator; typed seeds arrive with R14's menus.
- **The ragdoll's headlight is an emissive box, not a light** (the cart's spot light hides with the cart). Revisit if crashes are too dark in the voxel world.
- **`--shot-at` / `--exit-at` count real seconds** from now on (they used `Time` before, which R4's slow-mo and pause would stall); new dev flags `--crash-at`, `--pause-at`.
- **Testing:** a headless Avian regression test (TESTING §7) plus unit tests for the slow-mo curve, the trimesh indices and the menu defaults.

## 2026-12-12: R4 check-in answers (user, via `impl-r4`)

- **Easy-mode lean in the air is capped:** `kin_air_phi_max` = 18°, under `φ_land` 25°, so a held lean in `Kinematic` lands on one rail and the pendulum takes over. Hard mode stays "physics decides" (≈ 1 s of full lean still crashes). Resolves the question parked by impl-r3.
- **Slow-mo stays as built** (0.25× for 1.5 s, 1 s ease). **The score card waits for the tub to rest** (9 s cap, R skips).
- **Menus:** fine for now (R14 restyles); **Esc on the score card = quick retry**; **the HUD hides behind the menus**.
- **Opening drop, standing start.** User, mid-round: *"the game start always feels very slow."* Cause: a standing start on the 3° opening straight needs ≈ 15 s to reach 7 m/s. A 6 m/s push-off was tried first; the user: *"the start feels better but would be even more natural with a 'starting piece'... you start would slow but accelerate down a hill right at the beginning. I'd rather actually keep the original starting speed but do the steep start piece."* So: `v_start` back to 0, and every seed opens with a 26 m lead-in straight (6 m of flat ahead of the cart) and a fixed 15° drop (8 m ramps, 25 m hold) → ≈ 14 m/s in ≈ 6 s. All on the F2 Planner section (apply on restart). Planner goldens refreshed deliberately; the invariant test's per-sample curvature tolerance went 0.010 → 0.0125 (a high-difficulty crest apex on seed 28 ramps at 0.0101). The "top of a shaft" start of SPEC §2 can grow out of this piece.

## 2026-12-12: R4 second check-in, user questions (via `impl-r4`)

- **Cart look (bigger wheels, maybe a different cart size):** no round owns the cart model explicitly; R10 is "dressing" for the world and R16 is polish. The user wants to rework the cart's details. Recorded as a parked item in OPEN_QUESTIONS with the physics couplings (wheel radius is visual only; the tub box feeds the obstacle test from R7 and the clearance envelope; `h`/`b` are physics).
- **When the cart slows down:** answered from SPEC §4.4 (rolling resistance always, scrub when the roll moment is unbalanced, drag, brake, climbs; two wheels are *faster*: less rolling resistance and no scrub).
- **Cart look reference (user, 2026-12-12):** a stock "cartoon mine cart" model the user showed (link kept out of the repo by their choice; the user will help work through the design) is the look they want: *"I just want the colors to be brighter and for the wood to be less textured sort of like the wood you have right now but I'd love for it to have just a bit of physical texture (instead of like raster textures)... I'd love for the track ties and the steel parts of the cart and the track rails to have minor imperfections as well without raster textures."* To be built procedurally (geometry + vertex colours, no image textures) in a dedicated look pass; details in OPEN_QUESTIONS "Cart look pass".

## 2026-12-12: R4 approved; look round L1 inserted (user, via `impl-r4`)

- User: *"I approve of R4, but I do want the intermediate round to work on the cart model and track exactly as you described, and I also want to test a few times to possibly fine tune how quickly the game gets going."* → SPEC §18 gains **L1** (cart model, track and steel imperfections, pace tuning) between R4 and R5. The next pane is `impl-l1`.
- Pace observation: *"at a few points (even with the new starting piece) I was getting down to about 10 m/s which maybe felt a bit slow."* L1 tunes numbers (`pitch_base`, `v_min_plan`, climb weights, friction) with the user testing; the R3 "pace stays as built" decision is superseded for the low end.
- The external model link was removed from the notes and from git history (force-pushed, user's request); the cart brief stays in the user's words.

## 2026-12-12: L1 defaults (`impl-r4`, same pane)

- **Procedural cart from a live `CartStyle`** (presets + F2 sliders + F4 / F5) rather than a fixed mesh, so the user can "work through the design" in play and the pane bakes in the numbers afterwards. *Planked* is the default: wheel radius 0.30 (was 0.22), tub 0.32–1.0 m tall, 0.64–1.0 m wide, 1.04–1.44 m long, 4 planks per side, straps 9 cm, rivets every 16 cm, wood (0.78, 0.5, 0.28) sRGB with 7 % jitter, steel (0.4, 0.41, 0.46) with 6 %.
- **Imperfections are geometry + vertex colours only** (user's brief): tie jitter ±5 cm along / ±2° yaw / ±5 cm width / ±1.2 cm thickness / ≤ 1.2 cm sink, spike plates on every tie, rail wobble 6 mm vertical + 4 mm lateral on 2.3 / 5.7 / 3.1 m wavelengths, 5 % nicks of 1.2 cm, 5 % steel brightness jitter. Wobble is a function of the global `s` so segment joins have no seam.
- **Pace:** `pitch_base(0)` −4° and `v_climb_min` 14 m/s (no climbs below it). Chosen from a 24-seed analysis: the dips to ≈ 10 m/s the user felt were climbs drawn at 10–13 m/s and the −3° base pitch's 12.6 m/s terminal speed. Goldens refreshed deliberately. The user tests and may move both on the F2 Planner section.
- **Headlight** is now a small lamp face in a steel housing on the front; the first cut (a 0.32 m white slab) read wrong in the showroom.
- **L1 first-look feedback (user, 2026-12-12):** wheels smaller and the tub narrower at the bottom so nothing clips (a clearance check guards it); corner brackets as face plates + corner posts + rim band + cap so the steel reads as bolted to the wood; stronger wood jitter on the cart and ties; 24-sided wheels and round bearing housings; a real I-profile rail. The user offered to drop the rail imperfections if the profile needed it; both were kept. Quote: *"other than that the design and feel is actually quite perfect."*
- **Corner caps (user screenshot, 2026-12-12 late):** the corner piece the user meant is a solid cast L-shaped cap at each top corner, not a strap junction; built with `corner_*` style fields, plus `bands` and an *Ironbound* preset. User: *"everything else is looking good so far"*; they test in the morning and gave the pane free rein to iterate meanwhile.
- **Continuous updates when unfocused (impl-r4, L1):** scripted runs launched from a terminal are never focused; the app now updates continuously whether focused or not (the 8–21 s frames that prompted it turned out to be the locked screen, but the setting is still right for smoke tests). Trade-off: an unfocused window keeps burning CPU/GPU; revisit with a pause-on-focus-loss in R14 / R16 if battery matters.
- **Segment meshes in 30 m chunks** (L1): the detailed ties and rails made long segments too heavy for one frame; chunks are built one per fixed step.
- ~~**Headlight shadow map off** (L1)~~ *reverted the same night: the "GPU-bound" measurement was taken under a locked screen.*
- **Loop settings after the L1 performance night (impl-r4), corrected:** most of that night's measurements were taken under a locked screen (the screensaver locks 10 minutes after the user left) and are void. Kept on their own merits: continuous updates when unfocused, segment meshes in 30 m chunks built one per rendered frame in `Update`, `Time<Physics>` paused unless a crash is live, `Time<Virtual>` `max_delta` 50 ms. Reverted: the headlight shadow stays on, task pools stay default. The user re-measures with the screen awake (`notes/rounds/L1.md`).

## 2026-12-12 morning play-test (`impl-r4`, L1 round 3)

- **Steel edges stay, caps added (user, with a second reference photo):** the vertical corner straps the user liked from the night before were never meant to go; the "a lot more metal" was the extra corner posts added with the caps. Now: tapered corner straps (narrower at the bottom) down every edge with a rivet through every plank along the strap's inner edge, the cast cap on top with an overhanging lip, the rim band, and optional lower hoops. No posts.
- **Steel sits on the wood:** the earlier steel was offset from the tub's outer ring by a full plank thickness, so every strap floated 35 mm off the planks (the user's "not attached"). Straps, bands and caps now sit on the plank they cross; the vertical straps are built in one segment per plank so they step with the planks.
- **Wood texture is geometry:** `FlatMesh::hewn_slab` sinks facet vertices into the wood (never out, so straps touch the ridges), with a per-facet shade jitter. Cart planks (`wood_relief`, 12 mm on Planked, F2 slider) and ties (`TIE_RELIEF` 12 mm). Plank rows line up around the tub and alternate through / butt at the corners (log-cabin), so wood meets wood under the straps.
- **Lower hoops only on rows that clear the wheels** (`CartStyle::hoop_rows`); Ironbound gets 4 planks so its two hoops fit. The wheel-clearance test caught Ironbound's low hoop clipping the wheels.
- **Two wheels are not faster (user):** "I don't want a speed boost from being on two wheels." New `c_tilt` flange scrub on two wheels, default `c_rr · (1 − k_2w)` = 0.0024, cancels the lighter rolling resistance exactly (sim and planner `v_hi`); two wheels still avoid the moment scrub of a mis-leaned cart, so leaning right in a curve is still the fast line. Goldens refreshed (R2 feel-guard run included; this is a deliberate tuning decision). SPEC §4.4 / §16 updated.
- **Performance with the screen awake:** `--seed 1 --bot --exit-at 70` gave 3593 visible frames in 61 s, 0 hitches over 100 ms, worst 38 ms (at the first helix) with the headlight shadow on. The chunked builds alone fixed it; the shadow stays.

## 2026-12-12 play-test, continued (`impl-r4`, L1 round 4)

- **Wheel flanges inside the rails (user, "as a train nerd"):** the one wheel mesh put the flange on +X for all four wheels, so the right pair had it outside. `build_wheel(style, inner)` now builds a left and a right mesh (cart and ragdoll).
- **Inside of the tub textured like the outside:** the same hewn plank rows on the inner walls (darker wood) and a hewn floor.
- **Wheel variant with holes (user):** `wheel_holes` (0 = spokes) builds a solid cast web with round openings; Chunky 5, Ironbound 6, F2 slider, `[cart]` toml.
- **Enter / A during the ragdoll opens the score card at once** (user: for power users); R still retries directly.
- **Corner straps wrap the corner** as far as the neighbouring strap's outer face so the two straps close into an L, and the cap's corner block is axis-aligned with the faces (square corner, lip all round) instead of a diamond. Checked numerically at a corner: the straps, the through plank and the butt plank overlap as intended; a wood band that looked like a gap in showroom shots was the far face seen edge-on.
- **One-piece crash with break-up on impact (user idea):** the cart should stay whole when it derails and break into pieces as it hits the environment. Parked in OPEN_QUESTIONS until the environment rounds (R7/R8) exist to collide with.
- **Cap dimensions are the user's to tune:** F2 → Cart look → `corner_len` / `corner_height` / `corner_thickness` / `strap_width` / `rim_height`, then *Copy tuning* puts a `[cart]` block on the clipboard for the pane to bake in.
- **Left stick Y inverted for the menus (user, 2026-12-12):** the pause menu moved backwards on the left analog stick; arrows and D-pad were right. The stick's Y sign through the user's SDL mapping on macOS is upside down, so `MenuNav` inverts `LEFT_Y`. Lean only reads X, so nothing else changes.
- **Flat-topped rim and caps that come inside the cart (user reference 3, a cart seen from above, 2026-12-12):** the rim is now a horizontal steel frame on top of the walls, flat on top, overhanging outside and inside by the strap thickness; the caps are solid corner blocks with a flat top and a lip, overhanging the rim inside and out by `corner_thickness − strap_thickness`, with `corner_len` legs along the outer faces. Sides of both follow the wall's taper so nothing floats off the tilted planks. Dimensions stay the user's to tune on F2.
- **Caps as one flush L (user, 2026-12-12):** block and both legs share one flat top, no lip; all sides vertical so the cap is a rectangle seen from the front or the side (the legs thicken toward the bottom to stay on the tapered wall); the edge strap widens from `strap_width` at the bottom to the cap's full footprint along the face at the top, so it meets the corner piece edge to edge.
- **Caps are an L in plan (user reference 4, 2026-12-12):** two bars over the wall tops meeting at the corner, each from the inner overhang to the outer overhang and `corner_len` long from the corner edge, one flat top, vertical sides; no block filling the inside corner, no bolts on the cap. The edge strap's inner edge ends flush with the bar's end (the bar is 4 mm wider), corrected for the taper's shift along the face. Default `corner_height` dropped to 0.1 (0.09–0.12 across presets) to match the photo's proportions.
- **Housekeeping (user, 2026-12-12):** HUD frame-rate counter (smoothed over ~1 s). Free look on the right stick or I / J / K / L (`Action::Look`, a dual axis; the stick's Y is inverted like the left stick's, assumed): in play it swings the chase camera up to 120° / 50° and springs back; in the F5 showroom it orbits the cart, which no longer spins on its own (`--showroom` keeps the spin for scripted screenshots). Cap bars no longer overlap (z-fighting). Edge straps are one continuous plate again, sitting on the proudest plank, with a wooden packing piece under it over thinner planks (the per-plank segments read as "matching the wood", not steel).
- **Planked preset baked from the user's tuning (notes/tuning/latest.toml, 2026-12-12 11:20):** wheel_holes 4 (the user's favourite wheel), tub_top 1.02, half_len_top 0.65, strap_width 0.083, rim_height 0.066, corner_len 0.145, corner_height 0.09, corner_thickness 0 (cap flush with the rim), bands 0, rivets 0.018 / 0.16. The Copy tuning clipboard had been silently off (bevy_egui's `manage_clipboard` feature); on now, and the file write always worked.
- **Round wheel holes:** the hole is a true 16-gon circle bridged to the sector boundary along rays (plus the four corner directions), replacing the 12-point loop that made holes lumpy at the rim.
- **Chase camera centred on the cart (user: it sometimes felt first-person):** the look target is the cart pulled only 25 % toward the look-ahead point (`LOOK_AHEAD_BLEND`), and the arm is shorter and lower (5.8 m back, 2.0 m up).
- **Third-person camera (user, 2026-12-12, second ask):** the camera is always aimed at the cart; the look-ahead point only sets the angle it sits at (behind the cart as seen from the upcoming track, 5.8 m back, 2.0 m up), so bends swing the camera round the cart instead of turning its aim away. Free look orbits the eye round the cart on the same arm. The landing / rail-catch shake was 23 Hz up to 0.22 m and read as jitter; now 9 Hz up to 0.12 m.
- **Steel bottom (user, 2026-12-12, last L1 ask):** a steel plate under the whole floor replaces the two wooden beams; the bearing brackets bolt straight to it (two bolts each); the inside floor is beaten steel (reference 3). Done inside L1 rather than deferred: a one-pass change.
- **L1 approved (user, 2026-12-12):** "this looks great"; further cart detail is the user's on F2 (Copy tuning → `[cart]` block → bake on request). Headlight change wanted later. R5 go.

## 2026-12-12: Round 5 defaults (`impl-r5`)

SPEC §18 R5 built as specified; these are the choices the spec left open. Vetoable.

- **Fork geometry:** each branch is an unbanked arc of radius 120 m over 48 m (`Piece::Fork`), i.e. `switch_sep_len` made concrete: ≈ 3 m of lateral offset each at 30 m, ≥ 8 m (greybox clearance) apart at `clearance_path_skip` 40 m and still diverging; tilt 41° at `v_max_plan`, so a fork never needs braking and leaning toward the branch you want is also leaning into its turn.
- **Switch frequency:** a leaf may fork once past `first_switch_s` 220 m, `switch_spacing_min` 80 m past its last frog and under the cap of 2 open switches; it does so with `switch_chance` 0.3 per extension. ≈ one switch every 240 m with the defaults (every 12–15 s). On F2 (apply on restart). A switch is skipped, never forced, when either fork fails a check.
- **Branch kinds:** weights by difficulty Safe 0.40 − 0.25·d, Rich 0.25 + 0.10·d, Fast 0.25 + 0.05·d, Trap 0.10 + 0.10·d (the second branch cannot be a Trap if the first is, SPEC §5.4). The kind lasts 200–350 m (`branch_len`), then the leaf is trunk again. What it changes: Safe draws its pieces at `0.6·d` with fewer adverse banks, helices and crests; Rich at `d + 0.25` with more banked sweepers, adverse banks and crests; Fast and Trap at `d + 0.15`, a 2° steeper pitch target, 2.5× drops, 2× helices, no climbs. ρ: Safe 0.05–0.3, Rich 0.65–1.0, Fast 0.3–0.6, Trap 0.7–1.0 (bait), trunk 0.25 + 0.25·d. Nothing uses ρ yet (R6 hazards, R13 gems).
- **Trap = Fast until R6:** the spec says so; the HUD and gizmo already label it Trap.
- **Escape probes and reservations (new planner rule, SPEC §5.3):** two live branches of nested switches could converge until one leaf had no legal continuation (8 forced pieces in 60 seeds; the forced counter must stay zero). Now every candidate must leave an escape (a 45 m straight or a 55° arc of R 60 either way, clear of all other track) and that probe is reserved in the clearance hash until the leaf extends, so no other branch can plan into it; and turns in the first 180 m past a frog bend away from the sibling. 0 forced in 200 seeds × 4 km afterwards.
- **Choice timing:** evaluated when the cart is within `max(0.5 m, 3 fixed steps · v)` of the frog (≤ 0.5 m early at any speed) rather than exactly at it, so the sim never steps onto an unresolved fork. The lean signal is the sim's weight shift `y / y_max`, as §5.4 says, not the raw stick.
- **Camera before the choice:** `Track::eval` past an unresolved frog returns the midpoint of the two branches (position mean, slerp rotation), which is the parked review-1 default. The camera needs no special case.
- **Fork rendering:** the spec's "drop triangles whose centroid is inside the sibling's tube" was replaced by snapping ring points that fall inside the sibling's tube onto the union outline (the circle intersections) and dropping quads whose four corners were snapped. Same intent ("one widening cave, the other branch visible"), but it leaves no holes or double walls at the seams and both tubes meet at the same pinch line. `TUBE_ARC_POINTS` 12 → 13 so a shared ring point sits on top.
- **Switch dressing:** the left branch's rails begin where the centrelines are 12 cm apart (they peel off the right branch's like switch points); the right branch's ties reach across under the left branch's rails while the two are closer than 1.6 m (switch timbers) and the left branch draws none there; no wall lamp is placed inside the other tube.
- **The stub's end:** the tunnel narrows to 55 % over its last 12 m and closes with a flat wall (SPEC §5.4 "the tunnel narrows to a closed wall"). Rubble / broken track dressing is R6's.
- **Drop at the frog:** the discarded branch beyond the stub is despawned at the choice, as §5.4 orders; the possible pop down the other tunnel is noted in R5.md for the play-test.
- **HUD / dev:** a 2.5 s flash saying which branch was taken and why; the "next" field announces a switch with both kinds and ρ; F3 markers + labels over each open branch; `--choose LRC...` scripts choices for smoke tests; `MINECART_DEBUG_FORCED=1` explains forced pieces in the `plan` example.
- **Goldens refreshed deliberately** (the planner changed every seed past 220 m): `planner_seeds.txt` now hashes the path and the stubs and records the choice count; `seed_1_bot.txt` re-recorded.

## 2026-12-12: R5 play-test, first fixes (user, via `impl-r5`)

- **Frog wall:** a wall across the junction (sign error in the merged tube's frog ring) was fixed the same evening; see R5.md.
- **Camera look-ahead cut to 3 m, not speed-scaled (user):** *"the camera is moving too far in advance of a turn, and this isn't really desired in the first place."* The camera now sits behind the cart along the cart's own heading; the arm and look-ahead are live on F2 "Camera" (the parked "more camera options" item is now partly done).
- **Performance:** measured rather than guessed (R5.md "performance findings"): with the screen awake, nothing in the scene moves the frame rate; an Instruments trace shows ≈ 4 ms of rendering plus ≈ 4 ms of driver page work for Bevy's ≈ 40 per-frame buffer uploads, and the laptop's GPU power states explain the drop on battery. (an attempt to turn off Bevy's GPU instance-buffer builder rendered nothing and was reverted); meshes built only within 260 m; HUD text at 10 Hz; live graphics knobs (shadow, headlight range, MSAA, vsync) on F2 for other machines. User: *"I love an optimized game"* and has a desktop available.
- **Screen saver and sleep (user, 2026-12-12):** *"I approve you preventing the computer from going to sleep or changing the screen saver setting."* The screen saver idle time is set to never and a `caffeinate` keeps the display awake while panes measure; how to restore is in OPEN_QUESTIONS.
- **Stub length 120 m (user, 2026-12-12 evening):** the user's screenshots past two frogs showed the unchosen tunnel ending in a visible wall 60 m away (*"an overoptimization"*); the wall now sits 120 m past the frog, beyond the ≈ 80 m sight line of the fork's curve. The R6 question of rubble vs. wall stands; the pop at the choice is now out of sight as well.

## 2026-12-12 (late): R5 play-test, round 2 (user, via `impl-r5`)

- **Checklist item 1 ("both branches visible early") is deferred to R6.** User: *"I don't really see far enough ahead... I think it might be addressed more when we add hazards. You should be able to see a hazard and avoid it (by choosing the other path at the junction)."* That is SPEC §7.1's fairness rule applied at a frog; R6 owns it.
- **Stubs do not have to end in rock.** User: *"there's no requirement that the unchosen branch ends in rock. It can end in darkness though."* The closing wall and the taper were removed; a stub's tunnel simply runs on (120 m, into the fog).
- **Switch feedback (user ask):** *"some kind of feedback to show that 'I'm definitely going this way'... make the tracks actually move, make a switch lever that moves when you lean enough, or just some hud indicator."* Built all three layers except the lever: **point blades** between the stock rails whose tips slide toward the side the current lean selects (centred inside the deadzone), **signal lamps** on both walls at the frog (green = the route the lean selects, red = the other, amber = no lean / coin flip), and the HUD line *"choosing LEFT (locks at the frog)"* → *"LOCKED"*. Blades and lamps lock on the side taken when the frog is passed, which is the "too late" moment. A lever was skipped as decoration without extra information; the lamps carry the far-away read, the blades the close-up one.
- **Ragdoll debris:** the R4 placeholder planks were dropped (they read as vestigial); ore rocks only until the one-piece break-up.
- **Cart tuning** from the user's snapshot baked into Planked (wheels 0.195 m, 10 cm wide; axles 3.5 cm inward to clear the corner straps; wood matched to the ties).

## 2026-12-12 (night): switches rebuilt around a readable default route (user, via `impl-r5`)

- **Blades and lamps dropped** (see above). User: *"I don't want the default route to be unreadable by the player, I should be able to look at the track and see the default route... maybe this was a miscommunication, apologies."* This reverses the 2026-11-27 "no marked default, a gamble" decision; recorded as the user's call.
- **Both switch shapes** (user: *"we need as much variety as possible, any reason not to do both?"*): turnouts (straight through + one diverging branch, straight is the default) and wyes (symmetric, the default side drawn by hash). The default route reads from the track: its rails and lamps run through the frog unbroken, the other branch's rails peel off where there is room and its fork piece is unlit. The accidental one-sided rail gap the user had read as a cue is now that cue, deliberately.
- **Choice = lean past balance** (`minecart_sim::choice_signal`: `x_eff / y_max` on four wheels, the pivot side on two). The coin flip is gone; no lean past the deadzone takes the default. Deadzone stays 0.25.
- **Traps may be the default route** (user: "yes, anywhere").
- **Sparks now** (user: *"sparks fly out... whenever you reach basically any friction penalty... if leaning matches the friction penalty, bam, you have an indicator"*): `sparks.rs`, driven by the same choice signal past the deadzone, the actual scrub, two-wheel flange scrub and the brake. Deliberately rough; R16 polishes, R15 adds sound. User: *"they don't have to be pretty."*
- **Stubs cut at a nested frog**: with 120 m stubs and 80 m switch spacing a switch can sit inside a stub; the stub now ends at that frog instead of leaving two cut-off forks.
- **Three-way switches built the same night** (user: *"go ahead and build the 3 way"*): straight plus a branch each side, straight the default; opened only when no other switch is open ahead on that path (≤ 6 live leaves). The switch model became "a subset of {left, straight, right} with a default" (`Route`, `Switch::branches`, `Branch::siblings`), the merged tunnel handles two siblings (nearest axis first), and the stub cut takes every unchosen route.
- **R5 approved (user, 2026-12-13):** "I approve R5, go ahead and spawn impl-r6." Open feel items carried into the notes: switch rhythm (≈ one per 240 m), same-kind branches allowed, spark look, deadzone 0.25.

## 2026-12-13: Round 6 defaults (`impl-r6`)

SPEC §18 R6 built as specified; these are the choices the spec left open. No user questions were asked before the build (the user was not around); every item had a defensible default and all of them are vetoable at the R6 check-in. Details in `notes/rounds/R6.md`.

- **Hazards are records on segments** (`Hazard { kind, s0, s1, tell_s, see_from_s, t_react, v_hi }`), not pieces, except the full gap, which is a dedicated `Piece::Jump` because its geometry (a lip, a reference line that drops away across the gap, a run-out) is a piece shape. The sim reads the rails from the track (`Track::rails_at`); nothing else in the sim knows about hazards.
- **One-sided gap placement:** chance 0.5 × (0.5 + ρ) per eligible piece (not a fork, helix or airtime piece; past `first_hazard_s` 300 m; `hazard_spacing(d)` 200 → 90 m after the last hazard start on the path; ≥ 70 m past a frog; never on a Trap), 6–9 → 20 m long, the removed rail the first drawn side whose two-wheel pose is startable and holdable at both band ends for 15° **and** 7° **and** 30° (a 15° pose in a 36° tilt is statically holdable but has no room to wobble: the bot ran away from it), and 1.2 s · `v_hi` of the same piece left after the gap to come back down (a gap right before a tight bend left the bot up on the outer rail into the bend). A frog comes no sooner than 40 m after a hazard's end.
- **Full gap sizing:** lip 16–26° (+3°·d) over 12–18 m; gap `0.7·a·v_lip²/g` clamped to 4–16 m (the analytic clearance condition is `L ≤ a·v²/g`; 0.7 leaves the 20 % landing margin with room); the reference line across the gap pitches back down at a constant rate with no easing (with easing the parabola dipped under the reference in the first metre and every jump was rejected); run-out sized for the `1.1·v_hi` flight. Jumps only when `v_lo` ≥ 12 m/s (a slow cart makes a 4 m hole). The tube floor drops 3 m under the gap so the fall reads.
- **Traps:** `trap_len` 80–110 m (the spec's 40–80 m predates the 60 m fork piece); the tail is the leaf's clear escape probe shortened, so it needs no new clearance search; an unchosen Trap keeps its whole dead end (parked by review-5: resolved by `stub_len` 120 m being longer than any Trap). **A Trap is only drawn where the frog is in sight `T_react·v_hi` ahead** (the switch is still placed, without a Trap; this is the R5 "see far enough ahead" item applied where it matters). **No Trap on the inside of the curve the trunk arrives on** (the balancing lean lags the curve's easing, so at the frog the lean past balance briefly points inside; found by the fairness bot on seed 17). The Trap's tell: no lamps, a darker browner tunnel, ties missing / askew from the frog, sagging kinked rails, loose rocks (dense and bigger in the first 30 m), the pile and a wall.
- **Sim rules:** both rails missing → lift-off (a full gap); a cart that comes down inside a full gap derails (`MissedGap`) once `land_tol` below the rail plane; the pivot rail vanishing under a two-wheeled cart → `FellInGap`; running past a dead-end segment's end → `RanOffEnd` at exactly the end; the easy mode's kinematic roll hands over to the physics over a missing rail unless the lean asks for the lift (otherwise it sat at φ = 0 and never fell). `NoRails` removed.
- **The fairness bot is a sim-crate module** (`minecart_sim::bot`) so the app's `--bot` and the tests share it; its switch policy (lean away from a Trap default toward Safe > Fast > Rich) is also the `plan` example's neutral walk, so goldens and listings never end in a Trap.
- **Balance controller gains scale with the balance curve's slope in curves** (R2's values on straights, so the R2 feel golden is untouched). It is a test tool, not a feel parameter.
- **HUD / gizmos:** a `Hazard` line (what, how long, what to do, how far, how long the tell has been in sight) and the rails under the cart; F3 draws the reaction window per hazard. Dev readouts, like the switch line.
- **Dev flags:** `--shot-s` (screenshots by arc length), `--cam-back` / `--cam-up`.
- **Goldens refreshed deliberately** (hazards change every seed past 300 m; the seed-1 run now drives the bot).

## 2026-12-13: R6 check-in answers (user, via `impl-r6`, before the full play-test)

- **Hazard density stays as built** for now; the user judges in play (F2 knobs apply on restart).
- **Trap rules stay** (Traps only where the frog is in sight `T_react` ahead, never on the inside of the curve the trunk arrives on).
- **The Trap is readable before the frog, but the frog itself is not.** User: *"on my last play (physical/hard) I was having a hard time knowing where the frog is and I always react too late. I'll keep testing this but a note for this round for sure (even though switches were last round)."* And on the lean lag: *"Yeah I think this was the problem I just described, I'll test more and see what ideas we can come up with."* impl-r6's response in this round: the choice is now evaluated where the rails **visibly** part (the decision point moves from the frog node to the arc length where the branches' centrelines are `RAIL_SPLIT_SEP` apart, ≈ 5 m further, so the player decides at the thing they can see), the HUD counts down to that point, and a static railway **switch stand** (a post with a target plate beside the track at the points) marks every switch from a distance without being a game cue. Both vetoable; the user keeps testing.

## 2026-12-13: R6 play-test, round 2 (user, via `impl-r6`)

- **Checklist:** gaps, jumps, Traps and visibility all passed on Gaia; the one open item was the choice direction (*"occasionally I still feel like I chose a different direction than where I ended up going"*), with the lock point itself not yet confirmed as clear.
- **User's proposed resolution: a much lower required lean, "basically any lean at all should allow you to change routes."** Built as: the choice signal is now the lean past balance read **from the stick** (`u·y_max − h·f_r/f_u`) instead of from the weight shift, which removes the spring's ≈ 0.2 s lag that caused both symptoms, and the **deadzone is 0.12** (was 0.25). Not literally zero: in a curve a neutral stick must still mean the default route, and the balancing lean must not count, so the residual deadzone absorbs stick drift and imperfect balancing. impl-r6's concern logged: with the threshold this low, balancing a curve slightly over-leaned at a frog chooses the inside route; the planner's "no Trap on the inside of the arriving curve" rule makes that non-lethal.
- **Landing camera shake off by default** (`CameraTuning::landing_shake` 0, F2 slider to bring it back): the user wants to feel the game without it. The crash camera is unchanged.
- **Stick Y inversion is macOS-only:** the R2/L1 inversion (menus, free look) came from the user's SDL mapping on the Mac; on Windows the pad reads through XInput with the normal sign, so the same inversion had made up/down backwards there.
- **Cosmetics parked** (Trap length cut to 68–90 m now; comic Trap endings, bent rails at every break, "more of everything" in OPEN_QUESTIONS).

## 2026-12-13: R6 approved (user, via `impl-r6`)

- *"At this point, I think I can approve this round. The turns felt more fair, and I think we can fine tune anything else some more later if needed."* Deadzone 0.12 and the hazard density stay as built, tunable on F2. The user asked for a retrospective of the process so far → appended to `notes/RETRO.md` (Phase B checkpoint after R6). No go for `impl-r7` yet.

## 2026-12-13: Tester notes, seed picker, panes on Gaia (user, via `impl-r6`)

- After approving R6 and reading the retrospective, the user asked for the "flag this moment" key **now**, on the Xbox pad too, as a **freeze + bottom-of-screen note box** like the HP2 workbench's (whose manager pane described its implementation on request), with everything about the game captured and **all of a round's notes readable as one text file** afterwards. Built as F8 / pad Back → `notes/playtest/<session>/notes.md` + screenshots + `game.log` (R6.md "Built after the approval"; PROCESS item 6; TESTING §8).
- **In-game seed picking** did not exist → the Seed row on the pause menu and score card.
- **The next round may run on Gaia** ("we could also spawn the next round over here too if that helps speed things up"), with the MacBook as the fallback "if there's issues" → `notes/spawn-on-gaia.sh`, PROCESS "Panes on Gaia". The user gave the pane access to the Gaia PC for the night.
- Retrospective proposals adopted so far: the flag key (built), `scripts/gaia-report.sh` (built), the play-test protocol (fixed seeds + batched notes; for the user to try), bot-first for R7's obstacles (in STATUS for impl-r7).

## 2026-12-13: Round 7 defaults (`impl-r7`, on Gaia)

SPEC §18 R7 built as specified; these are the choices the spec left open. No user questions were asked before the build; every item is vetoable at the R7 check-in. Details in `notes/rounds/R7.md`.

- **Obstacles come in two height bands only:** low rocks (`y` < 0.34, flown over by the lifted wheels) and high beams (`y` > 0.78, the tub's rim swings under). The §16 cross-section leaves no dodgeable depth at the tub's waist, so a rectangle there is either missed by the resting cart or hit by the dodging one. Found by the section test, not chosen for looks.
- **The dodge must clear and hold over `φ_dodge`..`φ_dodge + 15°`,** not only at `φ_dodge`: a steeper roll lifts the wheel corner into a low beam (the invariant test caught it), and a player on two wheels wobbles. In the easy mode the roll caps at 30°, inside that range, so a full lean dodges every beam.
- **A beam is its own tell** (no ties-going-missing lead-in like a gap's) with `obstacle_extra_react` 0.8 s on top of `T_react(d)`: a dodge is a steeper pose and slower to set up than a gap's 15°.
- **The steady-tilt rule covers the approach** (`obstacle_approach` 1.5 s · `v_hi` before the obstacle): the bot was rolled over by a banked sweeper's bank ease while it was getting up onto two wheels 40 m before a beam (seed 51, both modes). A gap's window (8 m before) stays as in R6.
- **Trap endings** are drawn [0.4 collapse, 0.3 buffer stop, 0.3 rockfall]; the buffer stop's face is 1.5 m before the end of the rails (the dark wall moves to 2.5 m past them), the rockfall starts 6 m before. The cart stops where its *front* meets the face and ragdolls into it; nothing of either ending reaches the cart's section before the face.
- **Chaining** starts at `d` 0.25 (≈ 1.4 km) with the partner always on the other side and `chain_flip_time` 1.8 → 1.2 s between the first hazard's end and the second's start; a request without room is carried to the leaf's next piece and dropped at a fork. Chains are rare at play-test distances (27 pairs in 60 seeds × 4 km); the F2 sliders bring them forward.
- **The runaway cart is a scripted mover that gives up** at the first gap, obstacle or block it would have to cross, at 160 m behind, or off the track; it does not fly, brake or crash on its own. It becomes a ragdoll only on the hit or when the player has already crashed while it chases. Its lamp has no shadow map (cost).
- **The fairness bot's dodge** starts 1.6 s before a beam with a gentle lift (0.16 m past the pivot rail; a full lean reached 40° before the hold could catch it in a curve, seed 34) and holds `φ + 7°`, capped at 0.93 · `kin_phi_max` in the easy mode (a target above the cap saturates the lean and a bank then rolls the cart to `φ_fail`, seed 51). Test tool, not a feel parameter.
- **Goldens:** the gen golden refreshed deliberately (obstacles and endings change every seed past 300 m); the sim goldens are byte-for-byte unchanged (the R2 feel guard untouched).

## 2026-12-13: R7 play-test, first pass (user, via `impl-r7`)

- The user approved every R7 default but one: **the runaway cart spawns the moment the player comes to a complete stop**, not after 3 s. User: *"If a player comes to a complete stop at all I think the runaway cart should spawn behind it... save us that three seconds, no stopping in this railway."* `T_back` is now 0 (the F2 slider goes down to 0; the HUD's `STALLED` countdown only shows if it is raised again). SPEC §7.6 / §16 / §18 updated. The other three parked questions (beam readability, obstacle density, whether the runaway should crash on its own) stand as parked.

## 2026-12-13: R7 approved; the track-variety round T1 (user, via `impl-r7`)

- **R7 approved** after one change (the instant runaway). The user watched the last smoke test: *"it looks good."* The parked questions (beam readability, obstacle density, the runaway's own fate) stay parked.
- **Track variety gets its own round, T1, after R10** (SPEC §18). The user, on being shown that nothing after R7 adds new track geometry: *"I like all your ideas for new track pieces, but I mostly see them as experiments... except the variety of switch tracks, that's exactly what I was thinking. We'll want those and also a variety or at least more variation amongst the track pieces we already have, tighter curves (do they get tighter as you get further I haven't figured that out yet?), and combination track pieces if you can come up with any."* So: **switch variety is the must-have**, **more variation among the existing pieces** (a stretch character, wider ranges, tighter curves as real knobs) and **combination pieces** are wanted, and the rest (vertical pieces, landing on a lower track, the stray cart, collapsing trestles, pacing profiles) are **experiments**, prototyped one at a time and kept only if they read. Curves already tighten with distance (arc radius 60–160 m → 25–70 m over `D` = 3 km); the user had not noticed, which is itself a note for T1.
- **Obstacles into the voxel system, user hands-on:** *"we should attempt to work the obstacles more into the voxel system as we go, but that can be something I am more hands on with."* The voxel rounds (R8–R10) should propose options with screenshots rather than decide; the R7 collision rectangle stays the truth.
- **R8 runs overnight on Gaia** at the user's request (*"I'd like you to be able to refine it as much as possible overnight tonight"*): `impl-r8` builds, smoke-tests, self-reviews and polishes with no play-test until the morning.

## 2026-12-13 → 14 (impl-r8, overnight on Gaia): R8 defaults chosen without the user

No user contact during the build (they asked for the round to be refined overnight). Every default is vetoable in the morning check-in; see `notes/rounds/R8.md` "Defaults chosen on the user's behalf".

- **The tunnel section is the greybox tube's** (3.5 m radius, axis 0.8 m up, floor 1.2 m down). Every R1–R7 prop, the obstacle rectangles' wall at 3.5 m and the camera clamp assume it; SPEC's per-biome radius arrives with R11 and should move those together.
- **Roughness on walls and ceiling only** (0.35 m), the floor near-flat (0.05 m): the R6–R7 rocks, posts and piles sit on the floor instead of floating. The clearance envelope is forced to air whatever the knobs say.
- **800 m of terrain at run start** via `Planner::extend_to` (SPEC R8 said "what the planner produced", ≈ 300 m). Generation is hashed by segment id, so pre-extending changes no segment (gen test `pre_extending_the_plan_does_not_change_the_track`); the morning ride through rock is a minute, not twenty seconds. `--terrain-ahead 0` restores the spec's behaviour.
- **Chunks near an open leaf end (60 m) that are not behind its plane are left unmeshed**, and **a later segment that touches a meshed chunk drops it** (the tube shows there) rather than running through rock. R9's remesh replaces both.
- **F6 toggles the greybox tube** (SPEC said F4; L1 took F4 for the cart presets).
- **Lamps hang on the rock surface by ray cast; beams and spurs reach 4.4 m into the wall** (was 3.4) so the roughness never leaves an end floating. The hazard rectangle is unchanged.
- **The dead end's dark disc goes with the hidden tube**; the rock pocket closes the Trap.
- **Clearance stays 8 m** even though two tunnels that close share a wall of ≈ 1 m nominal, ≈ 0.3 m at the roughest (parked in OPEN_QUESTIONS).
- **Chunk colour**: grey-brown rock (0.46, 0.44, 0.41) with strata and a warm/cool tint per band, floor dirt (0.42, 0.35, 0.27), AO 55 %. All on F2.

## 2026-12-14 (user, R8 morning): the terrain look is the tetrahedral lattice, not smooth marching tetrahedra

The user wanted "Minecraft-style voxels but with triangular faces". Offline renders of seed 1 (`screenshots/r8/lattice/`, `screenshots/r8/honeycomb/`) compared the smooth R8 surface, a **lattice** style (solid/air at the grid vertices, every tetrahedron cut at edge midpoints: full, empty, corner-cut or wedge) at 0.8 / 0.5 / 0.3 m, and the true tetrahedral-octahedral honeycomb (whole regular cells, equilateral faces only, which has no flat faces at all: diamond corridors, sawtooth floor). **The user picked the lattice at 0.8 m** (`lat_0.8_60.png`, `lat_0.8_200.png`). It is now `DensityParams::default().mesh_style = MeshStyle::Lattice`; F2 → Terrain has a `mesh_style` picker (lattice / smooth / honeycomb) and the smooth code stays (tag `r8-smooth-terrain` keeps the original R8 too). The 0.8 m came from SPEC §16, not Minecraft; the user is open to other sizes, with the sampling cost (CPU, about six times from 0.8 to 0.3 m) as the limit, and wants "special block types" to add detail later rather than a finer global grid.

## 2026-12-14 (user, R8 evening): terrain radius 3.25 m, dither on, per-seed grid yaw

After playing the lattice with many F2 settings: **`tunnel_radius` default 3.25 m** (was the greybox's 3.5; the hidden tube and its colliders stay 3.5 until R9 swaps them, so a ragdoll can rest 0.25 m inside the rock wall until then). **`dither` 0.25 m** stays on (the user's F8 note at 20:41 flagged the repeating ledges on straights; the offline renders in `screenshots/r8/pattern/` showed the dither breaking them while a rotated grid only slanted them and a pitched grid terraced the floor). **The grid yaw is seeded**: `grid_yaw_seeded_deg` 20 adds a per-seed yaw in ±20° so runs differ in how the grid meets the track (the user's idea); pitch stays 0 by default because any pitch terraces level floors.

## 2026-12-14 (user, R8 evening): easy mode is the default

**`Kinematic` (easy) is the player's starting roll mode**; Tab still switches to `Physical` (hard). The sim library's `SimParams::default()` stays `Physical` because the planner's holdability tests and the goldens are written against it; the app applies `cart::player_params()` at start and on *Reset tuning to defaults*.

## 2026-12-14 (user, R8 evening): a ballast bed under the ties, in its own colour

User: the ties and the floor dirt were one colour, which hid the Trap's askew-tie tell. **A graded ballast bed** (`BallastLook` in `TerrainSettings`, built by `track::build_ballast` as an extruded trapezoid strip per track chunk: top 2.5 m wide at 0.22 m under the rail plane, shoulders down 1.7 m into the floor, slate grey `[0.36, 0.38, 0.43]` with per-face jitter) connects the track to the ground now rather than in R10; R10's trestles take over where the floor drops away. It stops at full gaps, peels off the default route at a fork like the rails, and a non-default branch's bed sits 12 mm lower so the two never z-fight. F2 → "Ballast bed" (applies on restart); in the TOML as `[ballast]`.

## 2026-12-14 (user, R8 evening): the floor closer to the rails, a shorter bed

User on the bed: "perfect except it should be shorter and the tracks should be closer to the dirt". **`floor` −0.8 m** (was −1.2; the lattice puts the surface within ±0.4 of it) and the bed's shoulders 0.8 m wide down to 1.3 m under the rails (were 1.1 / 1.7). The greybox tube and its colliders keep their −1.2 m floor until R9, so a ragdoll sinks up to 0.4 m into the visible floor until then.

## 2026-12-16 (user): R9 approved

*"I think everything looks great for now. The switch stuff could maybe be tabled, because I still have to test a lot to figure out if I like the current behaviour as is now that I know how it works. I'll probably want to adjust it slightly but would you agree that we can wrap up the round?"* Round 9 closed; the switch feel parked (OPEN_QUESTIONS). impl-r10 waits for the user's go (rule zero).

## 2026-12-16 (user): the menus go Windows XP in R14; a player HUD now, the full readout is the dev HUD

User: *"I think this is for a later round, but I've decided that we should make the menu (and possibly the hud) early 2000s, maybe like windows XP, themed."* Grilled: the look is **XP Luna** (blue gradient title bars with the red X, grey panels, bevelled raised buttons, Tahoma-style system text; menus as little XP dialog windows); it lands in **R14** (menus, seeds, high scores). The HUD's theme: *"Lets discuss as we work on the menus (in that round)."* Parked in OPEN_QUESTIONS for the R14 pane.

Now: *"I would like it if we did a quick pass at the hud. I just want some text to show the speed and distance at the bottom of the screen, it can be just like the font we are already. this should show by default, and F1 should toggle between that and the 'full' hud we have now (we can refer to that as the dev hud from now on)."* Built: the **player HUD**, the same font, on by default; *user, later: "can we put the speed on the right side of the screen and the distance on the left? so that we aren't covering the track?"* → the distance sits at the bottom left and the speed at the bottom right; **F1** swaps it for the **dev HUD** (the full readout); the choice is remembered (`hud = simple | dev`; the 2026-12-15 build's `shown` / `hidden` values start on the player HUD). Both hide behind the menus.

## 2026-12-16 (user, grilled): fullscreen

User: *"can we add a fullscreen mode?"* Offered borderless vs exclusive: **"both in the menu"**; toggle: **F11 and a pause-menu entry** (the pad can switch); default and persistence: **"remember fullscreen or fullscreen windowed or just a regular window mode"**. Built: the pause menu's Display row cycles Windowed → Fullscreen windowed (borderless, current monitor, desktop resolution) → Fullscreen (exclusive, current video mode); F11 switches between the window and the fullscreen kind last used; both are remembered in `notes/settings.txt` (`display`, `fullscreen_kind`); first launch windowed; `--fullscreen` and `--window` set the mode for one run without saving it.

## 2026-12-16 (user, R9 play-test, grilled): the crest clip, obstacles only on the inner wall of a curve, the switch read latched

User notes after the 2026-12-15 evening build (no F8 session, from the message): *"I think the crest causes the cart to clip through the ceiling for a bit. The obstacles on a turn where you have to lean the opposite way of the turn feel unfair and I think we should make the turns only contain obstacles where you lean with the turn. I also wonder what determines switch choice, because there were a few times I felt like (only at a three way) that I didn't get the choice I wanted even though I had sparks on the choice side."*

- **Crest clip**, measured headlessly: the bot flies up to 2.0 m above the rails over a crest (seed 11, 19 m/s), the tub is 1.1 m tall, the smooth ceiling is 4.05 m above the rails nominally and 3.45 m at its lowest, and lattice facets bulge up to 0.9 m into the air, so the tub top can sit 0.5 m inside the facets. The chase eye itself never came within 0.9 m of the smooth rock on any piece (six seeds, 20 m/s). Offered: carve the tunnel over the predicted flight, cap crest flights at about 1 m, or both. **User: carve the tunnel over the flight** (the air stays as it is).
- **Obstacles on turns**: the planner tried both walls and kept a side if the two-wheel pose was holdable, so in a gentle curve a beam could land on the outer wall, where the dodge lifts the outer wheels and leans against the turn. Offered: inner wall only in any curve, obstacles only on straights, or outer wall allowed under 5° of tilt. **User: inner wall only in any curve** (radius under about 400 m anywhere across the obstacle or its lead-in; either wall on straights; chained pairs, which alternate walls, only on straights). *Same evening, tester note 22:25 on a banked sweeper with the right rail missing: "This was a wrong way lean on this turn, I thought we fixed this...?"* The first build covered beams only; the rule now covers **one-sided gaps** too: in a curve the missing rail is the inner one.
- **Switch read**: explained: the lean counts in the last 25 ms before the node; on four wheels it is the tub's sway (the stick) minus the sway that balances the curve, past the 0.12 deadzone; on two wheels the lifted side decides; the sparks show the same signal; at a three-way the straight is always the default and a lean picks a side. In the last logged session two locks went to the default right after a full lean with sparks (3828 m: two-wheeling left until 0.1 s before the node, then the stick went right and the cart came down, read +0.06; 1366 m: a 0.61 left stick in a right-leaning curve of 8.6° read +0.14). User asked *"the lean of the tub or the lean of the full cart?"*: both, by the wheels (four wheels: the tub's sway; two wheels: the whole cart). Offered: the same read latched over the last 0.5 s, two wheels only, the stick alone, or keep. **User: the same read, latched over the last 0.5 s** (the most recent read past the deadzone in the half second before the node decides; none in that window means the default).

## 2026-12-15 (user, grilled): F1 hides the text HUD, remembered on disk

User: *"If there's not a key to turn off the text HUD we should add one."* There was none. **F1** (free, beside the other F-keys), hides **all the text including the key legend** (menus and the F2 panel untouched), **shown by default and remembered on disk** (`notes/settings.txt` under the game's root, `hud = hidden`), so a hidden HUD stays hidden next launch.

## 2026-12-15 (user, R9 play-test, grilled): spike plates follow the rails; a frog void on every inner rail

Tester note (19:19): *"no spikes on one side of the track"*, at a switch. Cause: the default route's timbers reach across under the other route's rails, but plates and spikes were drawn only at the timber's own two rails, so the other route's rails sat on bare timbers until its own ties started; and since the turnout drawing the timbers before an inner rail's start still carried a plate with no rail on it. **User: plates and two spikes wherever a rail of either route crosses a timber, and no plate where there is no rail** (none before an inner rail starts, none inside a rail gap).

Then (user, mid-round): *"I think we should add a small aesthetic only gap before the frog point on the rail just like at the beginning of the switch."* The two inner rails of a turnout cross about 15 m past the node (centrelines one gauge apart) and passed through each other. Offered a throat gap before the point (the rail stops short and starts again at the crossing, so the two rails rejoin as the frog's point), a void around the crossing, or a cut face only: **throat gap before the point**; its length **"same as the one at the node"**, that is the same rule (`RAIL_SPLIT_SEP`, 12 cm of lateral clearance), which makes the frog void about 1 m long at the 120 m fork radius (0.7 m at a wye). Aesthetic only: the sim never sees it. Plates follow it.

## 2026-12-15 (user, R9 play-test, grilled): the ceiling strobe is the cart's fill light; removed; wall lamps untouched for now

Tester note 1: *"There's a strobe lighting effect on the top of the screen/ceiling when you start to go faster."* Measured headlessly: the cart's fill light (a point light 3 m over the tub, 2 m behind it, 25 m range, 150 k) sat on average 0.54 m under the smooth ceiling of seed 3's first 1,200 m and within 0.5 m of it a third of the time, while lattice facets bulge up to 0.74 m (p99.9) / 0.92 m (worst) past the smooth surface, so the light was regularly inside the facet layer and its hot spot jumped from facet to facet as they passed (≈ 25 Hz at 20 m/s), at the top of the screen where the screenshot shows the bright patch. The user first chose "light the cart only"; Bevy 0.20's render layers filter lights per camera view, not per mesh (`bevy_light::cluster::assign`), so that is not possible with one camera; offered a short-range light hugging the tub, a downward spot, or removal: **the user chose to remove the fill light.** The wall lamps' lights sit 0.37 m off the smooth wall and the user saw the walls flicker too; offered moving the light 1.2 m in with a 0.15 m source radius: **"don't change the wall lamps yet."**

## 2026-12-15 (user, R9 play-test, grilled): switches drawn as real turnouts, the lock at the node, no averaged path

Tester notes 3, 5 and 6 (2026-12-15 15:04 session): *"it feels like it goes with the turn for half a second until you let the cart go with the default route, and the cart/camera hitches back"*, *"it definitely felt like the cart was going to go left for half a second before I went straight... it's like the cart is averaging out between the routes."* Cause found: since R6 the choice locked 5–8 m past the diverge node (where the rails were drawn parting) and over that stretch `Track::eval` rode the mean of the branches (6 cm, 1.6° at 120 m fork radius) and snapped at the lock, heading unblended, camera on the raw frame. Grilled in the question dialog; the user's decisions:

- **Lock at the moment the gauge starts to widen, no window:** *"I want the lock to happen the moment when the rails part and the gauge widens"*, *"there's just an exact point where we measure the lean and decide the direction"*, *"as soon as the gauge is starting to widen we follow the outer rail represented by our choice or lack thereof."* With the outer rails continuous (below) the gauge widens from the diverge node, so the lock is the node (`decision_s` = `frog_s`; the lean is still read within three fixed steps before it). Takes back R6's "lock where the rails part" (user then: "hard to know where the frog is"); the switch stand and the HUD countdown now mark the node. No step at the lock (the routes coincide there), so nothing to blend; past an unresolved node `Track::eval` follows the **default route** instead of the mean (only the camera's 3 m look-ahead ever sees it).
- **Switches drawn as a real turnout:** *"the outside of a switch should all be one connected piece. the inside should have the gaps"*; then *"just make the default route have the same gap as the non-default. I pictured the Y split in my head and it doesn't feel right, I think having the default route remain a mystery is going to come along with this, it isn't important for the player to be able to know the route. This fixes issues with the 3 way split I think too."* Gap size: *"there's already a gap on some spots in the switch, just use the same size gap for now"* = today's branch-rail start, where the centrelines are `RAIL_SPLIT_SEP` 12 cm apart. So: both outer rails run through the node unbroken (the trunk's rail becomes each outer route's outer rail); every inner rail (a rail with a sibling route on its side) starts where it is 12 cm from that sibling's rail, default or not, with a cut face; a three-way's straight has two inner rails. Takes back the rails half of R5's "the default route reads from the track"; the lamps (none on a non-default fork piece) and the HUD's `[default]` **stay for now** (user: keep both; judge in the play-test).
- Order (impl-r9's reading, not asked again): this first, the ceiling strobe (note 1) next with its own grilling, the ballast height (notes 2, 4) in R10's gravel rework as the user wrote.

## 2026-12-15 (user, R9 play-test): grill every change first

User: *"I'd like to try out some of Matt Pocock's skills, ideally the grill one, basically for every change I ask for I want to be grilled on it first"* and, in a tester note, *"we need to discuss this, I want you to use Matt Pocock's grill skill, we can adapt it for this project."* Done: `mattpocock-skills` installed as a user-scope Claude Code plugin on Gaia (so `/grill-me`, `/grill-with-docs` and the rest are there to try), and a project skill `.claude/skills/grill/SKILL.md` adapted from his `grilling` primitive (MIT) with the minecart rules: evidence from the tester notes, SPEC, DECISIONS and the code before round 1; at most five questions a round; earlier decisions quoted when a question would undo one; numbers in the questions; decisions written to DECISIONS before any code; "just do it" skips. PROCESS → "Grilling before a change" makes it the rule for every pane.

## 2026-12-15 (user, R9 play-test): chase camera clamps to the tube again, the rock is a safety net

The user found extreme camera jitter under the ceiling, then a visible bob after the first fix, and asked for the cause before any change: R8 clamped the eye to the tube's fixed 2.85 m limit, which the 2.8 m eye sits under, so it hardly ever fired; R9's density clamp (1.14 m margin under a 3.45–4.3 m rough ceiling) held the eye nearly all the time and moved with the rock. Offered: (1) back to the R8 tube clamp with the rock as a rare safety net, (2) the density clamp with the facet allowance dropped, (3) tune the bob. **The user chose option 1.** As built: `clamp_in_tube` with R8's allowance (`wall_noise + radius_wobble + 0.5 · cell`) is the chase camera's limit; the dither-free density at `WALL_MARGIN` 0.45 m is a smoothed pull-in net (`settle_eye`); the crash orbit and the showroom keep the full-margin rock clamp.

## 2026-12-14 → 15 (impl-r9, on Gaia): R9 defaults chosen without the user

The user was away from the machine for the build (idle since 22:44); every default is vetoable at the check-in, see `notes/rounds/R9.md` "Defaults chosen on the user's behalf".

- **The plan is kept 400 m ahead of the cart, capped at the first open frog's horizon** (`Planner::extend_ahead`): extending further past an open switch changed which switches the leaves draw (gen test), so the mine stays the one the horizon rule produces.
- **Chunks past 200 m beyond an unresolved frog wait for the choice** (`branch_lead`); the tube stands there, beyond the fog.
- **The cut branch past its stub is un-carved** (SPEC §6.1 said "discarding never un-carves"; that rule was written for the visible stub, which keeps its carve); the plug is a 3 m box 1 m past the stub end, added at the choice.
- **Chunks are freed 120 m behind** (the track's `KEEP_BEHIND`), pills forgotten 1 km behind; a 150-chunk mesh cache keeps Retry instant.
- **Chunks beyond 210 m from the camera are not drawn** (`cull_beyond`; the fog is 95 % at 180 m), whatever is meshed.
- **Budget defaults:** 500 k live triangles, the rock solid ≥ 150 m ahead, ≤ 50 ms a chunk on its worker thread (the mean is 5–9 ms; forks and big rooms reach 50), ≤ 4 ms of uploads a frame; a breach is logged once per fps window and shown on F2.
- **The ragdoll's rock reaches 80 m ahead** of the crash (the tube's colliders went to 110 m); the tube trimesh only where a chunk is not up.
- **Floating origin at 1 km, snapped to whole metres**, `--rebase-at` for testing.
- **The camera keeps 0.45 m + 0.69 m (half a lattice cube's diagonal) from the field's zero level**, marching from the look target.
- **`minecart_gen` at opt-level 3 in the dev profile** (the play build meshes in 5 ms, not 8–35).


## 2026-12-15 (user, grilled by mac-build on Cronus): a macOS build on the website

The user: *"make sure the website offers a macOS build of the game next to the Windows one."* Grilled in the question dialog in three rounds. Facts that framed it: Cronus is an Intel Mac (x86_64), so an arm64-only build is untestable here; there is no signing identity on Cronus; since macOS 15 an unsigned app can no longer be opened with right-click → Open, only through *System Settings → Privacy & Security → Open Anyway* or `xattr -dr com.apple.quarantine`; a quarantined app runs from a read-only random copy (App Translocation), so "next to the exe" is not writable on a first run. The user's decisions:

- **Universal binary** (arm64 + x86_64 merged with `lipo`): one Mac download for every Mac. The Intel slice is tested on Cronus; the arm64 slice only compiles here (OPEN_QUESTIONS).
- **Not signed or notarized:** no Apple Developer Program membership. The app is ad-hoc signed (`codesign -s -`); the site and the player README explain *Open Anyway* and the `xattr` line, like SmartScreen's *Run anyway* on Windows. Notarizing is a later decision.
- **Built in CI and by a local script:** `.github/workflows/release.yml` gets a `macos-latest` job; `scripts/package-macos.sh` mirrors `package.ps1` and makes the same zip on Cronus.
- **A zipped `.app`:** `Runaway Minecart.app` (`Contents/MacOS/minecart`, the pad mappings in `Contents/Resources`, `Info.plist`, macOS 11+), plus `LICENSE` and `README.txt`.
- **Mac players' writable files go to `~/Library/Application Support/Runaway Minecart/`** (F8 notes in `notes/playtest/`, Copy tuning, the pad log): always writable, no permission prompt, never inside the bundle. Windows is unchanged (beside the exe).
- **Two direct download buttons on the site** (Windows, macOS) through `releases/latest/download/<file>`, so the zips lose the version in their names (`runaway-minecart-windows-x64.zip`, `runaway-minecart-macos.zip`) from v0.2.0 on; the visitor's platform is listed first, both always visible.
- **v0.2.0 is tagged from main**, R9 as it stands (the user chose this over a v0.1.1 branch release of R8), as soon as the Mac zip passes on Cronus, with no further check-in before the tag.
- **No app icon yet** (generic icon; the Windows exe has none either).
- **Site copy:** "Windows and macOS" in the description; the stale "the rock ends after 800 m" line replaced with an early-build line; a new screenshot if one is newer, taken with the game window filling the screen.
- **GitHub from Cronus:** the user added Cronus's SSH key (`~/.ssh/id_rsa.pub`) to their GitHub account; Cronus now has the `github` remote and pushes like Gaia.

## 2026-12-16 (user, R10 opening, grilled in three rounds): the gravelly ballast, the bed's height, banks, gap lips, lamps, caverns, sky, timber

The round opened with the user's ballast asks (F8 note 2026-12-14 22:32: *"The ballast looks really great but I hope in a future round we can make it look less uniform and more noisy and gravely"*; note 2 of 2026-12-15 15:04 on a banked sweeper: *"the main problem is just that the ballast comes up so high, like a mountain above the actual tracks its supporting... realistically it should be leveled out, but I also think the wood supports would just look better at this angle... but the leveling out could possibly apply to other situations"*; note 4 on a jump: *"just a note for when you rework the gravel/ballast as well"*). Evidence put to the user: the bed is a smooth trapezoid, top 2.5 m wide (ties 1.3 m) 0.22 m under the rails, shoulders 0.8 m out and 1.3 m down; the carved floor is level and 0.8 m under the rail centre, so the bed stands 0.58 m over the dirt on a straight, and on a bank (8°–40°) the outer shoulder stands 1.0 m (20°) to 1.6 m (40°) high because the bed banks with the rails while the floor stays level; at a pit lip the bed ends in a flat 4 m cut face over the hole. Every recommendation was taken:

- **Gravel:** ring vertices jittered a few centimetres, the top and shoulders split into ≈ 0.4 m strips with their own jitter, loose stone tetrahedra scattered along the shoulders. Per-biome colours wait for R11.
- **Profile on ordinary track:** top 1.7 m wide (0.2 m past the tie ends), shoulders at 1:1.5, and the **carved floor raised from 0.8 m to 0.6 m under the rails** (the bed then stands ≈ 0.38 m over the dirt; the ties keep their height). Takes the 2026-12-14 "floor −0.8" one step further in the direction the user asked for then ("the tracks should be closer to the dirt").
- **Banks:** up to **12° of bank the bed tilts with the rails** (outer shoulder under 0.85 m); steeper, **the bed stays level under the low rail and the high rail rides on stacked timber cribs** built with this round's supports.
- **Gap and jump lips:** the bed **tapers into the floor over the last 3 m** before a pit and the **final metres of rail stand on a timber bent**, so the broken end reads as unsupported track.
- **Wall lamp flicker, fix now** (the user had said "don't change the wall lamps yet" on 2026-12-15): each light 1.2 m in from the wall, a 0.15 m source radius, intensity retuned; done together with the lamps' move onto the timber frames.
- **Caverns:** one about every **500–900 m** of ridden track, **80–160 m long, 20–40 m across**, the track **5–15 m above the cavern floor on a trestle**.
- **Sky this round:** **canyon cuts every 1.2–2 km, 100–200 m long**: the ceiling carved away, the walls opened into a trench, a flat bright sky colour and a plain directional sun until R11's Sun mode; a tunnel mouth at each end.
- **Timber:** **square-sawn 0.3 m timbers**: posts, caps and diagonal braces, bents every 4 m along a trestle; cribs as crossed stacked timbers; tunnel frames as two posts and a cap every 4 m in timbered stretches with the lamps on the posts; dark brown with the ties' jitter.
- **Switches in caverns: no switch node inside a cavern span** (the node and its stubs' 60 m stay in the tunnels), so every stub still ends in rock. Resolves OPEN_QUESTIONS "Stub visibility in caverns".
- **Hazards on a cavern bridge: gaps yes (one-sided and full, as a missing span of trestle), side obstacles no** (beams, spurs and rockfall need a wall).
- **Timber frames before biomes: timbered stretches 150–400 m long, about a third of all tunnel**, marked by the planner; frames every 4 m there with the lamps on the posts, lamps on the rock elsewhere; R11's biomes take the flag over.

Build order (impl-r10's, not asked): ballast and its cribs and lip bents first (the user's ask), then the timber family and the lamps, then caverns with trestles, then the sky cuts.

## 2026-12-17 (user, asked by env-retro): how the game is launched on Gaia

RETRO "impl-r9" item 3: the build exe was locked by a running game about nine times in R9, which only happens when `target\debug\minecart.exe` itself is run. Asked how they launch, the user: *"cargo run, as you instructed me to run for development. I use a pane in this same herdr space always. Just tell me what to change if anything. I can use a desktop shortcut if that's the plan."* They chose the **desktop shortcut** and **no default arguments** ("Fullscreen and the roll mode are remembered settings now").

- The shortcut **"Runaway Minecart (dev)"** on the desktop runs `scripts\play.ps1` in `X:\Games\minecart` (a copy of the build exe); `scripts\install-shortcut.ps1 -Root <checkout>` recreates it on a fresh machine. The user's `Minecart.lnk` from 2026-12-12 points at `target\release\minecart.exe` and was left alone.
- What changes for the user: **click the shortcut instead of typing `cargo run`**; the pane builds and says when the build is done. Flags still go through the terminal: `.\scripts\play.ps1 --seed 18`.
- PROCESS "Play-testing on Gaia" item 3 now says never to tell the user to `cargo run`.


## 2026-12-17 (user, R10 play-test iteration, grilled; discussion only, the fixes go to a separate pane)

The user watched the retro check run and said: *"the camera is clipping through the timber"*. Facts: the chase eye sits 2.8 m over the rails, the sets' flat cap at 2.6–2.9 m, the crown 4.05 m at the centre and 3.4 m over the posts. Offered an arched cap, posts moved in, a lower camera or a clamp, the user corrected the premise: *"lets try to make the mine bigger for areas with ...what do we call these sections? supported sections... this way the supported sections go above the camera"* (they are **timbered stretches**).

- **Timbered stretches are carved bigger: radius 3.75 m** (7.5 m wide, crown 4.55 m at the centre, 4.0 m over the posts at 1.9 m), swelling over about 10 m at each end; **the cap at 3.45 m**, 0.65 m clear over the eye, enough for crests. Camera untouched. Free look through a post: *"Leave it"*.
- **Sets get girts and knee braces** (user: *"we should add joists parrelel with the track that meet the posts adjacent to where the perpendicular joists touch the posts. the joists and the perpendicular posts should also have a 45deg supporting wood bracket"*). Terms settled with a diagram the user asked for (`https://claude.ai/artifact/5dxrFQRw6QtngS5F7cXRoW`): the along-track post-to-post timbers are **girts** (0.2 m, at the top of the post under the cap; "stringers" stays the trestle's beams under the ties), the 45° pieces **knee braces** (0.6 m legs). User: *"For knee braces lets start with just the cap-post and not the girt-post knee braces (at least not yet)."*
- **The centre blocking wedge on the cap goes** (*"I don't know what's going on in the center of the perpendicular joists, they have a piece in the center, I think we should try removing that"*).
- **Timber drawn like the ties** (*"render the wood frame pieces the same way as we are the railroad ties (give it the same texture, reuse the code where possible)"*): the ties' palette and per-piece jitter (`build_ties` in `track.rs`: base 0.38 + 0.09·j, warm 0.72 + 0.06·j, relief), shared by `timber.rs` rather than its darker `timber_color`.
- **Steep banks (over 12°) carry the track on timber alone, no bed** (the 10:01 note on the helix: *"wood supports clipping through the track. wondering if we can try this without the ballast"*; the cribs' level courses rise through the tilted ties). Cribs and knee-high bents, the top course cut to the tie plane; the bed returns where the bank eases; gentle banks keep the tilted bed.
- **F8 merges with the F5 showroom** (notes 3 and 5: *"Any reason F5 and F8 can't be the same tool? One issue with F8 is typing actually moves the camera with certain keypresses in the notes box"*, *"If I press the start button on the controller while in F8 or F5 or whatever, the game should resume normally, no camera issues"*): F8 or pad Back freezes the game and opens the note box, the right stick or mouse orbits the cart as F5 does, no keystroke reaches the game, Start / Enter / Esc saves and resumes with the camera where it was. F5 stays the plain showroom.
- **Process:** the user: *"maybe this session should be discussion only, and we should start a new intermediate pane/agent when we are ready to fix all these things"*. impl-r10 writes the decisions and the fix list (`notes/rounds/R10.md` → "Play-test 2026-12-17"); the fixes are built by a new pane when the user says so.

Bugs found in the same notes, no decision needed (impl-r10's reading): sets standing in the middle of the track just past a fork (each branch's sets at 1.9 m land on the other branch while they are still close; `frame_at` only skips the merged span); the far wall of a hall missing in the 11:55 screenshot (the offline render of seed 3719199978019651539 at 1399 m is closed, so it is the streaming backlog entering a hall, not the carve); lamp housings floating off the trestle posts on a banked sweeper (the post is built in the banked frame, the housing in the level basis).

- **Lamp detail goes in R11** (user, 2026-12-17: *"Wondering if we have a plan to add more detail to lamps in a future round?"* → none planned → *"lamps in R11 sounds good"*): SPEC §18 R11 build list; the shape waits on the user's notes.

## 2026-12-17 (user, second R10 play-test, session 14:44, grilled; discussion only, built by the fix pane)

The user: *"yes you should read the session notes and grill me on them. It sounds like we should replace more and more of the ballast with timber. the timber mostly looks great..."* Eight notes and six derails (the derails are the user coasting while typing). Measured first (temporary tally in the mesh test, 1.1 km of seed 1): the ballast bed is 44 triangles per metre of track, the timber sets 12 per metre inside a timbered stretch, the ties 197, the rails 96, the rock lattice about 470; neither dressing decides the frame rate.

- **The curve rule for hazards was backwards and is flipped** (note 3: *"I keep getting these and I thought we fixed them. I know I asked about this multiple times and thought it was already fixed. The obstacles should never force you to lean the opposite way you'd lean through a turn."*). Probed: seed 10728712782765915442, the Arc 884–972 m turns **left** (84 m radius, unbanked) and the one-sided gap at 903–913 m removed the **left** rail, the inner one, exactly as the 2026-12-16 rule says (gaps on the inner rail, beams on the inner wall). Riding the outer rail there is a lean past balance to the right, away from the turn; the balancing lean through a left turn is to the left. The 2026-12-16 framing ("lifting the outer wheels leans against the turn") was wrong: lifting the outer wheels is a lean further into the turn. **User: flip it**: in a curve the missing rail is the **outer** one and a beam hangs on the **outer** wall; the planner's holdable test still drops what the pose cannot hold.
- **Timber carries the track on every grade over 4° and every bank over 12°** (user: *"replace more and more of the ballast with timber"*; note 1: *"I do notice sometimes the track is touching dirt on some steep steps. Maybe at that some grade (up or down) we should switch from ballast to timber"*): ties on a pair of stringers under the rails, the stringers on short cribs every 2.4 m, about 0.4 m over the dirt; the gravel bed stays on near-level track. Roughly half the track on timber.
- **Where the bed stays it gets wider, not taller** (note 1: *"I want to remove the sawtooth pattern I'm getting in the ballast. I think making the ballast just a bit beefier in one direction or the other is the solution. Or maybe we can blend it more with the dirt."*): the shoulders laid back to a 1:2.5 slope, about 2.6 m out, blending into the dirt; the height stays 0.38 m over the dirt (offered 0.7 m tall; the user chose **"Wider only"**, knowing the lattice's ±0.4 m can still cut the top strips on steep steps, which the grade rule above now sends to timber).
- **The trestle is wider**: posts 1.2 m out at the cap (cap 2.7 m wide), batter 12 cm per metre (note 4: *"I think the trestle should be wider. this will keep the lamps from being so close to the cart and make it look more realistic. I think it should also tapir wider more at the base, just a tiny bit"*); the lamp posts stand on the cap ends.
- **Note 2** (*"I just saw the sky not sure if that was intentional"*): yes, the R10 sky cuts (every 1.2–2 km, 100–200 m), decided on 2026-12-16.

Bugs from the same notes, no decision needed: the top of a sky cut's walls ends in floating blocks where the meshed chunks stop at the 45 m wall height (note 6, *"was this intentional?"*: no); the rocks the cart ran through in sky cuts (notes 7, 8) are the dirt lattice reaching the rails on banked or sloping track in a cut, covered by the grade rule and the wider shoulders, to be verified at seed 10728712782765915442 s = 3304 and 4913; *"floating bricks behind me from an obstacle"* (note 5, just past the one-sided gap at 1615–1627 m) is debris or an obstacle's block stack placed at the nominal floor while the lattice dips under it (probe the floor as the lamps and bents do).

## 2026-12-17 (R10, third play-test, 18:29 session; grilled by `impl-r10-fix` in read-only mode, to be built by a new pane)

The user played the thirteen fixes (twelve notes, three derails: the derails are the one-sided-gap ending, *"hit the end of the rail"* when the lifted wheels meet the resuming rail too deep, not bugs) and asked for discussion only: *"You're in read only mode, we'll discuss how we want to fix some of the issues and then task another session with the fixes."* The hall's far wall (item 6) was confirmed fixed by the bot shots at 1378 / 1398 m of seed 3719199978019651539 while the user was away.

- **Halls become fixed places in the world, and the track may pass in and out of the same hall** (note 10, *":O"*: a sibling branch's hall had opened into the user's timbered tunnel, and the user: *"One of the caverns that I noted that seemed to accidentally open up to other tracks gave me the idea: we should allow a track to pass in and out of the same cavern if this is feasible"*). Offered: world halls now with planned loops in T1, world halls only, planned loops only, leave. **The user chose world halls now, planned loops in T1.** A hall keeps the shape its own stretch placed (centre line with its wander, floor 5–15 m under those rails, crown, half-width) as a volume; any track inside the volume gets the hall treatment (the carve, no bed, a trestle to the hall floor, the lamps on the cap ends). **A track lower than the hall floor or over the crown stays in rock** (offered: the floor drops to the lowest track; always open it; the user chose "stay in rock unless the rails clear the floor": a track counts as in the hall only where its rails are at least 2 m above the floor and under the crown). **Forks are allowed inside halls** (offered "no fork inside a hall", recommended; **the user chose "Allow forks in halls"**: a switch on the trestle, both branches on their own bents). T1 gets a planner rule that loops the track back through a hall on purpose.
- **The ballast's foot is a fixed line 2.0 m from the track centre** (note 1: *"asking for the ballast to be wider was a mistake. the desire is for it to take up the same width on the floor and the extremes of this currently are both too extreme... too wide and too narrow in some spots, you can see both here right next to each other"*). Offered 2.0 m (recommended), 1.7 m, 2.4 m; **the user chose 2.0 m**: the slope follows from the floor's depth, the foot sinks into the dirt as before.
- **Ballast or timber per track piece, never mixed** (note 2: *"I want to try without mixing the ballast and timber, just either or"*). Offered per piece (recommended), at the threshold with a 20 m hold, timber everywhere; **the user chose per piece**: a whole piece is bedded or timbered by its steepest grade (4°) and bank (12°), the change at a piece joint, the bed's last tie on a short bent so nothing floats; the floor drop follows the piece.
- **The gravel look** (note 3: *"this isn't perfect, but looks pretty decent as supports especially compared to the gravel which is looking kinda bleh right now"*): **wait for the foot fix, then judge** (offered colour, shape).
- **The hall's rock keeps a 3 m clear zone around the track** (note 9: *"so many rocks in the track in this cavern"*, the user's own words when asked: *"Rocks from the cavern in the way of the cart"*, confirmed as the hall's rough floor and walls rising into and beside the track): inside a hall the roughness and the floor stay 3 m clear of the track on either side and 1.5 m under the rails; the trestle still stands on the real floor.
- **Brief hitches, not a lower rate** (the user: *"The framerate also seemed to drop a bit as I was going faster..."*; the log: 135–144 fps averages, dips during meshing bursts, one 85 ms frame at a hall entry, track chunks built on the game thread up to 47 ms per ten-second window). Offered steady / hitches / both; **the user chose brief hitches**: the track chunk builds and uploads get a per-frame budget (or the task pool), and the fps window gains a 1 %-low and the worst frame's cost split.
- Bugs from the notes, no decision needed: **lamp posts in halls stand between bents on nothing** (notes 4 *"lots of lanterns aren't connected to any other timber"*, 6, 7, 11): the lamps go on every fourth bent (16 m) with the post on the cap end; **tunnel sets' posts float** (note 8: *"I've been seeing occassonal posts ... that aren't touching the ground...posts for the mine not for the trestle i mean"*): the sets stand on the nominal floor while the carried track's floor is 0.35 m lower; probe the ground as the bents do; **the chase camera inside the rock** (note 5: *"I'm inside rocks haha"*, seed 13466426571386268339 at 7513–7533 m, an Arc at 87 km/h inside the sky cut 7462–7599 m; the screenshot shows the eye under the track inside the cut's wall): reproduce with the bot and fix.
- **Display mode** (the user asked which is faster on this PC): both fullscreen modes present the same way on Windows 11 and the log holds 144 fps in either; exclusive Fullscreen for the last bit of pacing and latency, Fullscreen windowed for alt-tab; the hitches are CPU-side and no mode changes them.


## 2026-12-17 (R10, fix pane 2, after Part A)

- **One part at a time, each reviewed by the user before the next** (the user, while Part A was being played: *"please do one part at a time and let me review each one (from now on)"*). The pane builds a part, tells the user, and waits for their review before starting the next part; Part B had been started in parallel and was stopped at the diagnosis (nothing committed).
- **The sawtooth where the gravel meets the dirt** (the user: *"I still think the ballast has a sawtooth look because of the stair steps of the dirt. is there any way that we can blend the middle section of the dirt with the gravel... we could even undo our last change to the ballast"*). Facts: the lattice style cuts the rock only at grid-edge midpoints, so the floor descending with the track is a staircase (0.8 m treads, up to 0.4 m risers); the bed's shoulder, probed or not, meets those steps. Offered: a smooth dirt strip under the track (exact cuts within a few metres of the rails, blending to the lattice look; recommended), a dirt-coloured apron around the foot, undoing the Part A foot change. **The user chose the apron first** (*"I want to try 2 (then 1 if that doesn't look right) without undoing part a first"*), **keeps the 2.0 m probed foot** (*"keep for now"*), and if the apron does not look right the smooth strip is the backup at **2 m** from the centre line (*"2m, it's a backup if the gravel doesn't show up"*).
- **Gravel to about 1.7 m, the same width everywhere, no dirt at the ties** (the user, after playing the apron, 20:30 session: *"honestly it doesn't look different at all"*; then: *"if there's going to be gravel I want to see gravel ~1.7m away from the track and not dirt... that's the goal, right now there's some spots where dirt is still touching the ties/rails... gravel should be under the rails in those parts and should be spread away from the tracks an equal amount"*). The cause: the carved floor is 0.6 m under the rails, but the lattice puts the dirt surface up to 0.4 m above the last solid grid point, so the dirt reached 0.2 m under the rails, level with the tie undersides and over the gravel's top (0.24 m). Built: a **clear zone in the rock** under every bedded piece (air within 2.3 m of the centre line from 0.74 m under the rails up to the rail plane; the dirt then stays at least 0.34 m under the rails and beside the bed it becomes a shallow ditch), and the gravel's **top flat to 1.4 m** with a steep shoulder to a foot **1.7 m** out buried under the deepest dirt, so the gravel's edge lies 1.4–1.6 m out wherever it meets the dirt. The apron is off (knob kept, 0) and the dirt probe of Part A is gone; the 2.0 m foot rule is replaced by this.
- **Correction: the gravel stays sloped; the dirt near the track is shaded as gravel** (the user, on the flat 1.4 m top: *"ah you took me very literally. The gravel should still be sloped towards the ground. That creates a problem with the stair-stepped ground. we need to solve that problem. I suggested just making the dirt look just like gravel in those areas (1.75m or so)"*; and *"you may have messed up the look of the gravel, it kinda just looks like rock at this point"*, to be judged in play). Built: the bed back to its sloped profile (top 0.85 m, shoulder to a foot 2.0 m out, buried under the deepest dirt), the clear zone kept (no dirt at the ties), and every rock face near the floor within **1.75 m** of a bedded track's centre line shaded in the gravel's colour, treads and risers alike, fading to the dirt over the next 0.5 m (`DensityParams::gravel_reach`, `gravel`; F2 slider).
- **The dirt beside the gravel is an exact flat floor; the gravel's edge at 1.75 m everywhere** (the user on A4: *"the 'dirt colored as gravel' comes out too far and doesn't meet the actual gravel (which does look more like gravel now) often enough.. the gravel being sloped is probably the issue"*). Facts: the sloped shoulder met the stepped dirt anywhere from 1.0 to 1.9 m out while the tint stopped at a fixed 1.75–2.25 m. Offered: flat dirt with the slope ending at 1.75 m and no tint (recommended), the same keeping the tint, or keeping the steps with a narrower tint; **the user chose flat dirt, slope ends at 1.75 m.** The gravel tint is off by default (`gravel_reach` 0, slider kept).


## 2026-12-17 (user, grilled; side pane `site-xp`, worktree `X:\Games\minecart-site`, branch `site-xp`): the website goes Windows XP

User: *"can you work on a theme for the website... I have notes about the xp/ early 2000s theming I want to do for the menus later, I'd like to approximate that look on the website."* The look is the R14 menu theme (XP Luna, DECISIONS 2026-12-16). One dialog round:

- **A full XP desktop** with a wallpaper, a taskbar with a Start button and a clock, and the content in windows. The wallpaper is our own, not Bliss: *"If you can draw the desktop background somehow with a minecart tracks on it (try to match the game's look)... have tunnels in the hills if possible... I guess go nuts with that and if it doesn't work out we'll try something else."* Drawn as flat-shaded low-poly SVG in the game's colours by `scripts/site_wallpaper.py`.
- **Several windows**: the main window (pitch and downloads), the screenshot in a picture-viewer window, Install and Controls as smaller dialogs; one column on phones.
- **Downloads: big green Start-style button** for the visitor's platform, a plain XP button for the other.
- **Mostly static**: the clock shows the real time, the title-bar buttons light on hover; no dragging.
- Nothing is pushed to `main` (which deploys the site) until the user has looked at it locally.
- **A field guide window on the site** (user, mid-pane: *"Would be great to integrate this sort of thing into the website somehow, make the website more interactive... the function of the diagram was to teach me about all the timber terms and I think having a breakdown of those terms on the website in a similar way could be fun too"*, pointing at the timber-terms artifact). Grilled: **a clickable diagram window** (terms down the left, the diagram on the right, a click on either picks the other, a details pane; tabs for the views); **flat 2D diagrams in the game's colours** (the artifact's views redrawn); **timber and track terms** (set, post, cap, girt, knee brace, bent, stringer, crib, blocking, rail, tie, ballast, switch, frog); **the wallpaper stays a backdrop** (no hotspots).
- **A second click lets go** (user, after the first look: *"if I click on an item (in the sidebar or the diagram) in the field guide that's already selected, we should deselect it"*): clicking the picked term, or any piece of it, clears the glow and the details pane. Small and fully specified, so not grilled.

## 2026-12-17 (user, grilled; side pane `site-xp`): the cart icon is the app icon

User: *"I think we should decide on an icon for now. I like what you've come up with but I want to change the side of the cart to be wood (not the top rim, I like that how it is). I want that to be the favicon as well as the app icon for macos or windows."* (The cart drawn for the site's desktop icon and title bars.) One dialog round:

- **The sides are plain planks** in the timber colour (offered: planks with steel corner straps, plain planks, one flat brown); the steel rim, the ore, the wheels and the rail stay.
- **A simplified drawing at 16 and 32 px** (fewer, bigger ore lumps, one seam, no hubs); the full drawing from 48 px up.
- **Used everywhere:** the favicon and the site's own icons, the Windows `.exe` (resource), the macOS `.app` (`.icns`), and the game window's icon (set at startup; Windows and Linux, macOS uses the app's).
- **Lands with the site branch** (`site-xp`): the build script, `Cargo.toml` and `package-macos.sh`, beside the R10 work on main. Closes the parked "App icon" item (OPEN_QUESTIONS, mac-build).
- **No cart on the download buttons** (user, after seeing the icon on the site: *"we have the icon on the website too much lets remove it from the download for windows button"*): the green button is text only (the macOS one too, which takes the same place on a Mac).
- **The site's screenshot is the user's "Love this" note** (user: *"I also left a screenshot ("this one") we should use that for the website"*; session 2026-12-17 21:28, note 2: the cart on a trestle through a hall, 653 m in). Then, asked which, the user chose **note 1, the shot before it** (21:28:39, 620 m in, straight on, no sparks) over note 2. Scaled to 1920×1080 JPEG (8 MB PNG → 160 KB) as `site/screenshot.jpg`, also the link preview image; `screenshot.png` removed.
- **Many screenshots with navigation** (user, after taking 35 F12 shots: *"lets use many screenshots with navigation buttons"*): the picture viewer steps through eight (my pick, for the range: the hall trestle, two timbered stretches, the cart under a set, two tunnels with sparks and a lamp, the sky cut twice) with round back / next buttons, a click on the picture, or the arrow keys; caption and "N of 8" in its status bar. `site/shots/NN.jpg`; the first is the link preview. Replaces the single screenshot.
- **Picture viewer, second pass** (user: *"instead of a description, just put a date/time in the status bar for each picture, maybe a filename (it can be made up). I don't like the navigation buttons, can we try to figure out what they used to look like for windows xp?"*): the status bar shows a file name (`shot-NNN.jpg`, the F12 shot's number) and its capture time (12/17/2026 9:40 PM style). The round blue buttons are gone; in their place a flat toolbar like the old picture viewer's: small green round arrow icons with a white arrow, no frame until hover (a light raised box), pressed sinks; tooltips "Previous Image (Left Arrow)" / "Next Image (Right Arrow)". Drawn from memory of XP's viewer; a web search confirmed the Previous / Next Image controls but not their artwork.

## 2026-12-17 night (R10 fix pane 2, overnight)

- **The rest of the fix round overnight, without a review between parts** (user, 22:30: *"go ahead with the rest of the parts for this fix round for the night. I wont be back for 8 hours."*): Parts B (hall clear zone, the chase eye), C (hitches) and D (world halls) are built one after the other tonight, each gated and pushed on its own; the user tests and reviews in the morning. The open camera bug from the 20:30 notes (*"my camera keeps getting stuck inside the cart when I go to make a note"*) goes with Part B.
- **A code review by a Fable pane after midnight** (user: *"At midnight or so, my fable credits come back and I'd like you to open a fable herdr pane and have it review your code. Do a full code review, and any obvious fixes or optimizations should be made, /code-review skill can be used. I'd also like to come up with some "realism" or consistency checks in the review."*): `impl-r10-fix2` spawns a review pane on Gaia with `-Model claude-fable-5-1` after midnight; it reviews the round's code (commits since `248932d`), fixes the obvious and gates them, and proposes realism and consistency checks (headless tests where possible) for the user's morning review.
- Gaia's sleep and hibernate set to never for the night (PROCESS "Overnight runs"); restore in the morning: `powercfg /change standby-timeout-ac 120; powercfg /change hibernate-timeout-ac 180`.
- **Item 17 covers sky cuts too** (impl-r10-fix2's reading, for the user to confirm in the morning): note 9's spot is a sky cut, where the canyon floor's slow roughness rose to the rails within 3 m of the track; the clear zone applies in halls (down to 1.5 m under the rails) and in sky cuts (down to 0.5 m, the track runs on the canyon floor).

## 2026-12-18 morning (R10 review, pane `review-r10`: the user's answers to findings 5, 6 and 7)

The recommendations were put in the review's morning report (`notes/rounds/R10-review.md`); the user answered all three in one message. No further grilling round: what the answers left open is listed as assumptions below.

- **A track in a hall's air is carried on timber by the ground found, never on gravel** (finding 5; user: *"agreed but I don't think gravel would ever be good for this"*). Built: wherever a piece's rails are 0.5 m or more into another track's hall air and the hall's floor is 0.3 m or more lower than a tunnel's floor, the piece is dressed like one inside the hall (no bed, no sets, trestle bents on the ground found, hall lamps), also for a piece that meets its own hall again more than 20 m along its rails (a helix). A crib stack is at most 1.5 m tall; where the ground is further down a bent is built instead. The bed ends 2.5 m before a hall's first bent and starts 2.5 m after its last, because a hall's end is round and its floor is gone from under the last metres of tunnel.
- **Finding 6 (fill the rock up to the bed's underside): approved (*"yes try it"*) but nothing was built, because the finding was a measuring error of the review.** The ground probe snaps to the 0.8 m lattice and read up to 0.6 m low under a bed; the mesher cuts the bed's floor exactly, and the rock field is solid 1 m under the rails at every full-bed probe of five seeds once finding 5 was fixed (it was the same 25 void spots).
- **No Trap dead end in a hall** (finding 7; user: *"yes we can try removing dead ends from halls"*). Built in the planner: a Trap's rails never end inside a hall's span or within 25 m of it (the 15 m mouth and 10 m for the pocket with the pile or the buffer stop). The drawn `trap_len` is tried first, then the shortest and the longest allowed (68 and 90 m); if none ends clear the branch is drawn again without a Trap and the switch stays.
  - Consequence: fewer Traps. In the 64-seed sweep 120 Trap branches became 101 and buffer stops 8 became 6. The layouts of seeds change from the first affected switch on (planner goldens refreshed: seeds 1 and 7 of the seven), so positions in older play-test notes no longer match on those seeds.
- **Assumptions taken (review-r10's reading, to confirm in the play-test):** "dead ends" means Trap dead ends (the rubble pile, the buffer stop). The cut stub of a fork branch not taken can still end in a hall, since forks are allowed in halls (2026-12-17: *"forks are allowed inside halls"*); its rails just end on the trestle. The planner still knows halls only by arc length, so a Trap ending inside *another* track's hall is not caught (already parked: "World halls and the planner").

## 2026-12-18 midday (pane `review-r10`: the play-test notes of the 07:06 and 11:02 sessions, grilled in one round)

Asked through the question dialog, four questions, each with the evidence first. The user on the 2026-12-17 "short bent" line: *"I must have mistakenly suggested that the bed's last tie should always be a short bent"* (it was part of the option text they picked, not their words).

- **The joint between a bedded and a timbered piece gets a timber stack** (notes 3 and 4 of 07:06: *"does each transition from timber to ballast have to be a short bent?"*, *"I'm seeing a lot of those, it makes the tracks feel more segmented and makes the player a bit too aware of the track 'pieces'"*). Offered: a timber stack like the timbered piece's others (recommended), nothing (the bed ends blunt at the first stack), keep the frame; **the user chose the timber stack**. Built: a crib under each rail at the joint, none where one of the piece's own cribs stands within 1 m, a bent only where the ground is more than 1.5 m down; the bed still tapers out over 1.5 m under the stringers. This replaces "the bed's last tie on a short bent" of 2026-12-17.
- **A tunnel set stands only under rock** (notes 1 and 2 of 07:06: *"that single frame behind me is floating... we should come up with a smart way to avoid this"*, *"a bit too far into the cavern/hall ... they aren't supporting anything, there's no rock above them"*). Offered: each set checks the rock (recommended), a fixed 6 m back from a hall's end, both; **the user chose the rock check**. Built: a roof within 2 m over the cap and floor under both posts within 1 m of the carved floor. The question said 1 m over the beam; a switch throat's roof is up to 1.4 m over the cap, so 1 m would have stripped the sets at switches (pane's call, say if 2 m still leaves a set you would not build).
- **The gravel bed narrower and lower** (note 1 of 11:02: *"with the ballast like this I think we want to try making it a bit shorter/less wide at the bottom"*). Offered: narrower and lower (recommended), narrower only, lower only, tune it in F2; **the user chose narrower and lower**. Built: foot 1.75 m to 1.55 m from the centre, the floor beside the bed 0.74 m to 0.60 m under the rails, so the side shows 0.36 m where it showed 0.50 m. The question's numbers (top flat to 1.4 m, foot 1.7 to 1.5 m, side 0.55 to 0.4 m) were from a stale comment; the flat top is 0.85 m either side and unchanged, and the change is the same in proportion.
- **Dead ends as short as they can go** (note 2 of 11:02: *"I made these dead ends as short as possible in the F2 settings, can we make them even shorter?"*). Offered: about 45 m, about 30 m, as short as it can go (the pane measures); **the user chose as short as it can go**. Measured over 37 switches of 40 seeds: the two branches are 7.3 m apart 45 m past the frog, 9.1 m at 50 m, 12.8 m at 60 m; two 3.25 m tunnels need 6.5 m plus a wall. **The limit is 50 m** (`PlanParams::trap_floor`, `fork_len − 10`), and the default range is 50 to 70 m (68 to 90 m before). Up to 60 m the fork piece itself is cut short and ends dead; lengths between 60 and 70 m snap to 60 m (a tail under 10 m has no room for a buffer stop). The F2 sliders go down to 50 m.
- **Trestle posts plumb** (note 3 of 11:02, not asked: *"trestle posts should probably go straight up, not at an angle"*). Built as written: no outward lean (0.12 m per metre before, from the user's "taper wider more at the base" of 2026-12-17), and plumb under the cap's ends on banked and graded track too; the stance stays 1.2 m either side.


## 2026-12-18 afternoon (pane `review-r10`: the play-test notes of the 12:06 and 13:01 sessions, grilled in three rounds)

Asked through the question dialog, evidence first. The 13:01 run reached 35.6 km (seed 5769921899003309763).

- **The track's base descent is one log curve over the whole game** (note 3 of 13:01, at 21.2 km: *"I seem to be topping out at around 21 m/s, I do want the tracks to get steeper as the game progresses"*). Round 1 offered three ramps past 9 km; the user: *"I like the idea that the first 9km stays as is, but I do want it really creep on very very slowly, I want the game to last a long long time but I'd love it to continue getting steeper in smaller steps like a log function or something"*. Round 2 offered +1°, +0.5° or +1.5° per doubling after 9 km; the user: *"we should just make the log curve cover the whole game including the first 9km, but we could make it roughly fit how the existing 9km while being as short of a curve as possible... am I remembering right that log curves increase forever but slower and slower?"* (yes: it never levels off, and each doubling of distance adds the same amount). Round 3 offered three curves through 6.9° at 9 km; **the user chose "Flatter later": 4° + 0.8° × ln(1 + distance / 250 m)**: 6.1° at 3 km, 6.9° at 9 km, 7.4° at 18 km, 8.0° at 36 km, 8.5° at 72 km. Built (`5501efd`): `PlanParams::pitch_base(dist)`, fields `pitch_base_start`, `pitch_base_gain`, `pitch_base_dist` (F2 sliders, tuning file keys). Measured, two seeds planned to 72 km: about 21.5 m/s at 9 km, 22 to 23 at 36 km, 24 to 25.5 at 72 km. Every seed's layout changed.
- **No loose rocks** (note 4 of 13:01: *"we should remove all the square blocks (behind me) from rubble from all obstacles and traps... they don't fit with the world"*). Offered: angular boulders (recommended), remove loose rocks, fewer boulders; **the user chose "Remove loose rocks"**. Asked whether the warning rocks strewn along a Trap branch and beside a one-sided gap go too; **the user chose "Remove them too"**. Built (`94c6cfe`): the dead-end pile, the Trap's strewn rocks, the gap debris and the rockfall's boulders are gone; a collapse and a rockfall are closed by the rock itself, a slope 0.7 m high at the rails' end (or at the rockfall's face) rising 1.3 m per metre to the roof. The buffer stop, the beams and the rock spurs on the walls are unchanged (the spurs are still boxes: OPEN_QUESTIONS). The fairness bot reads only the track's hazards, never the rocks, so its results are unchanged by construction; whether a Trap still reads in time without the rocks is for the play-test.
- **Back and B both cancel a note** (note 2 of 12:06: *"pressing back again on the controller should cancel the note"*). A typed note had been lost at 13:06 to B with no trace; offered: Back cancels and typed text is kept (recommended), Back cancels only an empty note, Back and B both cancel; **the user chose "Back and B both cancel"** (text discarded). Built (`26f5931`); a discard is now written to the log with the number of characters typed.
- **The 12:06 note at 43 m with no text**: asked; *"Nothing, drop it"*.
- **Not asked, fixed as bugs** (`26f5931`): the hole and grey tube in the helix's hall (notes 1 and 2 of 13:01, *"gray tube and possible hole in the world?"*, *"more crazyness"*), and the note's hazards line now starts 40 m behind the cart.
- **A future round, the user's words** (note 5 of 13:01, at a one-sided gap): *"I want the timber to be damaged or destroyed underneath the missing rail in this spot and I want bent segments of steel connected to the rail... like a big monster took a bite out of the whole track/frame assembly... this is more notes for a future round"*. Parked in OPEN_QUESTIONS.

- **The gravel a second small step narrower and lower** (the user, after the afternoon build: *"can we make the gravel appear just a tiny bit less wide and/or short?"*). Offered: narrower and lower (recommended), narrower top too, narrower only, lower only; **the user chose narrower and lower**. Built: foot 1.55 m to 1.45 m from the centre, the floor beside the bed 0.60 m to 0.54 m under the rails, so the side shows 0.30 m (was 0.36 m); the flat top stays 0.85 m.

## 2026-12-18 late afternoon (pane `review-r10`: the play-test notes of the 14:25 session, grilled in one round)

- **Gravel on track up to 8°** (note 3: *"being that the gravel looks better I would say we can start to use it a bit more, say on a bit steeper of grades... we can try it"*). Offered with the measured share of track on gravel: up to 8° (recommended), up to 10°, up to 6°; **the user chose 8°**. Built (`99d145b`, `TIMBER_GRADE_DEG`).
- **Not asked, the pane's own rule, for the user to confirm in play:** a piece that touches a hall or ends within 20 m of one rides on timber whole (`HALL_TIMBER_REACH`). At 8° the checks found gravel over a void near halls in most seeds (a hall's round end scoops the floor out up to about 15 m past the hall); the user had said of gravel near a hall *"I don't think gravel would ever be good for this"*. It costs gravel: 48 % of the track in 0 to 3 km, 41 % at 6 to 9 km, 21 % at 18 to 21 km, 19 % at 33 to 36 km, where the dialog had quoted 65, 58, 36 and 30 % for 8° without the rule.
- **The mouse pointer hidden in fullscreen** (the user, mid-turn: *"can you also hide the mouse in fullscreen (unless a menu is showing)?"*). Built as written (`0e8ac04`), not asked further; taken to mean both fullscreen kinds, and "a menu" as the pause menu, the score card, the note box and the F2 panel.
- **A game window while the user is at the machine, once:** asked for the two "hole in the floor" notes; the user: *"Yes, go ahead now"*. Five runs of about 80 s at 960×540 on seed 16451432316375423808. This was a one-time approval, not a change to the PROCESS rule.

## 2026-12-18 evening (user, grilled by review-r10): the 15:37 play-test notes

Session `notes/playtest/2026-12-18_15-37-32` (seed 17816902216333056244, one run of 21.5 km on the build of `fcddcff`), replayed headless with the route from its log (every frog of the replay matches).

- **Thin rock between a hall and a tunnel beside it melts** (note 3, 8,483 m: *"floating rock behind me from the switch behind me meeting the cavern"*; found in cross-sections: the cut branch's tunnel ran 10 m beside the hall and a blade of rock hung from the roof between the two, down to 3 m over the rails, from 8,464 to 8,472 m). Offered: melt thin walls (recommended), keep the branch 12 m outside the hall's wall (layouts change), leave it. **The user chose "Melt thin walls".** Built (`aae1077`): where a tunnel is `HallPlace::Near` a hall, the two carves are joined with a smooth minimum 4 m wide (`MELT`): rock thinner than about 2 m between them is gone, the edge rounded by up to 1 m. Only the rock changes.
- **Blocks in the sky, not asked (a bug)** (note 1, 1,988 m: *"weird blocky things in the sky in multiple directions I think"*; the 14:25 note 5 *"stuff up there in the sky"* is taken as the same cause, not replayed). A cut branch's plug was rock whatever was carved there, so a canyon's open sky crossing an old stub's end left the plug hanging: a box of 165 m3, 56 m over the rails. Built (`aae1077`): a plug yields where other track the cart can still reach has carved air.
- **The cave regenerating, not asked (a bug); the rule is the pane's** (note 4, 19,182 m: *"something just happened. the cave regenerated around me :O"*). The cart was in a plain tunnel; the hall of a piece 400 m further on, which curled back past it, was planned then and took 900,000 m3 of rock away within 150 m of the cart. Built: a hall keeps 12 m clear of any track from the 700 m before it by arc length (its own approach excepted); where no other piece is legal the rule gives way. In 24 seeds to 6 km: 10 such halls before, 3 after. **World halls stand** (2026-12-17): track planned *later* may still pass through a hall.
- **Canyons: asked, not decided** (note 2, 5,445 m: *"couple of things on the track (and also behind me)"*: rock teeth up to 1.1 m tall on the canyon floor, 3 to 4.5 m from the track centre, at the edge of the 3 m clear zone, 5,456 to 5,474 m). Offered: flat floor with rough walls (recommended), a 4.5 m clear zone, leave. The user asked *"is a canyon different from a hall?  Is a canyon part of the world?"* (it is: an open-sky trench, the track on its floor, private to its stretch; only caverns are world halls), then *"what if we made them just work more like halls... if that makes sense."* Asked which hall features (a hall with no roof, recommended; deep floor and trestle only; shared place only; keep canyons with a flat floor), **the answer was "-": no decision.** Canyons are unchanged and the teeth are still there (OPEN_QUESTIONS).

## 2026-12-18 night (user, with review-r10): the 19:18 notes, and the world comes first

Session `notes/playtest/2026-12-18_19-18-25` (on the build of `8fb1ca5`; seed 2770036832998779474 replayed headless, route `LSSSSR` to 2,600 m).

- **Canyons: "a hall with no roof"** (the user: *"lets make canyons a hall with no roof, that's what I meant to pick"*; then 8 to 14 m either side at rail level, no lamps on its trestle, both the recommended answers). **Not built: superseded the same evening** by the next entry; it falls out of the world model.
- **The world comes first (the user's idea, the direction for the next round; nothing built):** *"I think a helix, or any track piece really, ideally should be able to pass in and out of a hall at basically any orientation without issues... To me the world is like a pattern of halls (open or closed ceiling, as nonsensical as that is to have an open ceiling) and the track would pass through that world in various ways, split and merge. What we have is honestly pretty good except for the occasional odd cavern or floating post... maybe we should release what we have and rethink how the world is being generated"*. The pane agreed: today a hall exists only once a track's arc length reaches a scheduled span and is carved around that track's rails (its curve, slope and bank), which is the root of the cave regenerating, the helix halls, the five overlapping halls of one span and the bed chosen by arc length. **Agreed plan: the switch stand fix, a helix stop-gap, release, then grill the world model before any code** (hall shapes and spacing, how the track may cross, open or roofed, where merges fit). OPEN_QUESTIONS has what the model does not solve by itself.
- **A graph, not a tree (the user, chat; nothing decided):** *"if we're gonna have merges, I would kinda want the track to be more like a graph than a tree. and the graph would have the same 'trap endings' but behind those endings a new track could start (with a runaway minecart timed to mess with your run at some point...)"*. The pane's answer: the track is stored as a graph already (`NodeKind::Merge`), the planner only grows a tree; a track that starts behind a Trap's end and merges into yours is the merge-in of SPEC 5.5 (grown backwards from the merge frog, not rideable), moderate work; two rideable branches rejoining needs a bridge solver and arc length stops being one number (halls, hazards and the score use it), a larger step. Suggested order: merge-ins and the runaway cart first.
- **The switch stand on two long ties** (note 3: *"the floating switch"*; the user chose "On two long ties (Recommended)", at every switch). Built, `2a304e7`.
- **Helixes: the stop-gap** (notes 1 and 2: *"some kind of overlap here"*, *"do helixes just inherintly cause these type of problems?"*; asked "No hall on a helix / one big shaft / leave", the user asked *"why does it swallow?"* and then took the talk to the world model; the pane proposed *"no helix where a hall is due"* as a stop-gap for the release and the user said *"yes build both and get the release ready"*). **Built differently from the wording, the pane's call, for the user to confirm:** rejecting helixes near halls left 12 of 113 in 24 seeds, so the helix stays and its hall goes: a helix places no hall (a spiral tunnel through the span), and no helix within 60 m of a sky cut (`683e0c8`). 84 helixes of 113 remain; halls get rarer by the 58 that fell on a helix.

## 2026-12-18 night (user): R10 approved, v0.3.0 released, round R10.5 opened

- **Release:** asked whether to push the release branch to main and the tag `v0.3.0`, the user: *"yes go ahead"*. Done (`6109c48`, tag `v0.3.0`).
- **R10 approved:** *"it all seems fine for now. I'm ready to start the new round I think, this will be an intermedate round right?"*; asked whether to record R10 as approved and start `grill-r10-5`, the user: *"yes go ahead"*.
- **R10.5, "the world comes first"**: an intermediate round, before T1 and R11 (the pane's placing: T1's planned loops through halls and R12's merge-ins build on it). It starts with a grill, no code.
- **A pane for a contributor's pull request:** *"lets spin up a pane to review haley's pull request. I watched it in-game, I mostly want a code review... we could optimize anything we see worth optimizing... new pane though..."*: `review-pr1`, in its own worktree, no merge and no comment on GitHub without the user.

## 2026-12-18 (user, grilled; side pane `site-xp`): a features Notepad on the site

The user: *"at the bottom of the page we could add a notepad.exe with features that are currently working or planned or in development"*. Answers: a full-width **"features.txt - Notepad"** window under the Field Guide, with a taskbar button; **plain text in three sections** (WORKING NOW, IN DEVELOPMENT, PLANNED, dashed lists, monospace, no colour, as a real .txt); **hand-written in player words** from SPEC, the rounds and STATUS, and each round's pane updates it when a feature ships (PROCESS); **Planned is specific but has no dates**, under a line saying plans change.
- **Keeping the Notepad current** (user: *"we should add a note to claude.md so all sessions remember to update these notes when they commit something. We don't need to put every tiny change in here, but when we knock out one of these items or change course with one of them for example we should update the page in the same commit"*; grilled): a line in CLAUDE.md. **A line moves to WORKING NOW only with a release** (the user's pick), because the site deploys on every push to main but the download is the latest release; finished work waits in IN DEVELOPMENT under "Built, coming in the next release". At the time the release was v0.2.0 (2026-12-15, R1–R9), so the four R10 lines (halls and trestles, sky cuts, timbered stretches, gravel ballast) moved there, with the new icon.

## 2026-12-18 (user, grilled; side pane `site-xp`): contributors, through their own Claude

The user: *"I want to make sure someone who is less technical can create a pull request and follow the exact same process I'm following with claude. they should be writing code on the same level as we are, doing grilling, etc. We should put a guide to contributing in the repo for claude and a guide for non-technical contributors on the website (who will use claude and then claude will read and follow the repo docs). they should only have to put in the website and ask claude to follow the pull request guide"*. Answers:

- **The same flow as the user's**: the contributor is grilled and decides about their change; then the user reviews the pull request his own way (*"I'll review it, I'll have you review it. and then I'll decide to merge it or not"*).
- **Scope: anything**, side things and suggestions (*"my partner wants to add christmas lights... I'm developing the main features of the game for the most part, this is just for side stuff/suggestions"*); no claiming first.
- **They play-test their change (F8 notes) and the user plays it too** before merging.
- **The website gets a Contribute wizard** (XP-style, Back / Next) ending in one line to type.
- **Which Claude** (user: *"they won't all be using claude code... probably regular claude"*): the wizard sends them to the **Code tab** of the Claude app (paid plans), which can do the whole flow; **a chat is the fallback**: the same grilling ending in a GitHub issue the user's relay builds.
- Defaults taken (pane): the guide is `CONTRIBUTING.md` (GitHub links it from every pull request page); a contributor's decisions live in `notes/contrib/<branch>.md`, never in DECISIONS / STATUS / rounds, so pull requests don't collide with the relay; they reach DECISIONS when the user merges. CLAUDE.md sends any Claude not working for the user to CONTRIBUTING.md. Contributions are under the repo's 0BSD licence.

## 2026-12-18 night: Christmas lights on the carts in December, from PR #1 by Haley

The first contribution through `CONTRIBUTING.md`. The decisions are the contributor's, grilled by her Claude; the full table with her words is `notes/contrib/christmas-lights.md`. The user watched it in the game, had `review-pr1` review the code (`notes/contrib/christmas-lights-review.md`: no bug, nothing per frame, no optimization worth making) and said *"yeah go ahead and merge it"*.

- **What:** in December every cart's tub wears one string of lights round its top rim: the player's cart, the runaway, and both tumbling tubs after a crash, still lit.
- **Look:** classic multicolour (red, green, blue, yellow, orange), small C7-style bulbs about 4 cm long (*"the light color is perfect and the shape. I would like them to be a little bigger"*) on a dark green wire, about 15 cm apart, in swoops of about 4 cm between hooks about 30 cm apart. Steady, no blinking.
- **Glow only:** emissive bulbs, no point or spot lights, no shadows (cost).
- **When:** *"it should only appear only during december"*: the computer's local date, December 1 to 31, read once when the game starts. **No off-season switch, no flag: "No, December only, no exceptions."** A test runs the December-only code in every month instead (added in review).
- Not on the website's Notepad (it was not an item there); the user may add a line.

## 2026-12-18 night (user, grilled by grill-r10-5): the world model

A grill with no code, seven dialogs. The user's idea, from the entry above: *"To me the world is like a pattern of halls (open or closed ceiling...) and the track would pass through that world in various ways, split and merge."* Evidence put first: the planner cannot aim today (turn direction is a coin flip, only the slope is steered); the track drops about 120 m per km; halls scattered on a grid and met by chance gave about 5 clips for each proper pass (`notes/rounds/R10.5.md` has the table). The plan in rounds is in `notes/rounds/R10.5.md`.

- **Halls come from the seed and the place only** (offered: dropped ahead of the track; fixed sites dug on approach). The same halls whichever branches are taken; the planner learns to aim at them and to keep away from the others.
- **Floor and roof level** (offered: tilted with the descent; level in steps).
- **A hall about every 500 to 900 m**, roofed and open together (offered: 300 to 500 m, 1 to 1.5 km, uneven on purpose). **A gap up to 1.5 km now and then** (about 1 in 10); longer fails a test (offered: never over 1 km, up to 2.5 km).
- **A track passes properly or stays 12 m away** (40 m or more inside, or 12 m of rock; offered: clips as windows, galleries on purpose). The melt stays as a safety net.
- **The fall inside a hall: the planner picks what fits**, the normal slope where the hall is tall enough, flatter (to about 2°) where not (offered: always flatten, never flatten).
- **Trestles up to 25 m**, storeys of bracing on the tall ones (offered: 15 m, 40 m).
- **Mouths in walls at any angle, and down into the floor** (the user chose "Walls, and down into the floor" over "Walls only", the recommendation, and "Any face, roof included"). A track may come down to the floor and leave by a cutting. **This replaces "rails at least 2 m over the floor" of 2026-12-17**, said so in the question. Never through the roof.
- **On the floor: trestle, touch-down or floor pass**, the planner picks (offered: touch-down only; floor passes in open halls only).
- **A helix may be in a hall, on a tower, as its own part.** The user: *"1 but yes the tower could have a wood structure on the inside of the helix that holds the tracks from the side. I was also going to ask about structures holding tracks from the side as a separate question (kinda unrelated)"*. Until that part a helix stays in rock, 12 m from halls.
- **Side supports: the helix core, and brackets along hall walls** (offered: core only; also in tunnels and shafts). A track within about 4 m of a hall wall and more than 8 m over the floor rides on brackets; this is a third allowed way to be near a hall. The 4 m and 8 m were the question's numbers, to be tuned.
- **Open halls: the same rooms with the roof off, 1 hall in 8.** First asked with 1 in 4 recommended; the user: *"couln't 1 cause a lot of issues? the track goes down forever, so limiting what can be above a certain spot... what does that mean? is there a certain limit above maybe?"* Explained: only earlier, higher track can be above; nothing past 210 m is drawn, so the limit is 200 m up, which is the 1.7 km of track ridden before the hall; later track is never affected. Asked again alone, **the user chose "Fewer open halls, 1 in 8"**. Walls to a rim about 45 m over the floor, no lamps. The pane promised to measure how often the planner swerves for the sky rule and report it.
- **Sizes: today's but taller, plus rare great halls**: 80 to 160 m long, 20 to 40 m wide, 15 to 40 m tall inside; 1 in 6 is 150 to 250 m long, 60 to 100 m wide, 30 to 50 m tall (offered: no great halls; bigger across the board).
- **Branches may share a hall whenever it falls that way** (offered: prefer it; one branch per hall).
- **The dressing changes at the hall's wall, and "gravel or timber per piece" is dropped.** The user: *"Yes change at the wall and drop the rule about gravel/timber per piece"*. Asked alone what then decides inside rock: **by the track's slope, in runs of 20 m or more** (gravel to 8° of slope and 12° of bank, timber stacks elsewhere; offered: one material from hall to hall; no minimum run). Replaces "per piece" (2026-12-17) and the pane's rule "a piece within 20 m of a hall is all timber" (2026-12-18 late afternoon).
- **Merges, the graph and the runaway from behind a Trap: their own round right after** (offered: last part of this round; leave in R12).
- **Pictures first**: a headless map of a seed's halls and track, from above and from the side, before the game changes.
- **Order after the first part: dressing, tall trestles and brackets, helix tower.**
- **Timbered tunnel stretches move to places now** (the user chose this over the recommendation, "leave until biomes"): **patches 150 to 400 m across, a third of the world** (offered: large zones; tied to halls).
- **Guard smoothness first** (of: the feel of the track, the look, smoothness, switches and Traps; the user picked only smoothness).
- **Five short rounds.** The user, mid-grill: *"please feel free to split this into as many rounds as needed"*; asked, they chose R10.5 (pictures, halls, aiming, plain pass to 15 m), R10.6 (dressing), R10.7 (25 m trestles, brackets), R10.8 (helix tower), R10.9 (timbered zones), then R10.10 (merge-ins and the runaway). T1 follows.

Carried over without asking, now by place instead of by odometer (told to the user, no objection): forks in halls, no Trap end in or within 25 m of a hall, wall obstacles only at a wall, gaps on trestles, the 3 m clear zone, lamps on every fourth frame, frames only under rock, no hall in the first 600 m.

**Not asked, the pane's assumptions, for the pictures to confirm:** a hall's cross-section stays today's (a dome over a box, walls wandering), only level; halls sit on a jittered lattice hashed from the seed; a mouth is at least 5 m under the roof.

## 2026-12-18 night: a round headlight in a steel can with a hood, from PR #3 by Haley

The second contribution through `CONTRIBUTING.md`. The decisions are the contributor's, grilled by her Claude; the full table with her words is `notes/contrib/round-headlight.md`. The user watched it run on a small MacBook, had `review-pr3` review the code (`notes/contrib/round-headlight-review.md`: no bug, no per-frame cost), checked the cleanups in the game (*"it looks fine"*) and said *"I approve the PR and you can release it"*.

- **What:** the headlight is a round glowing lens 12 cm across in a short steel can with a bezel ring and a curved hood over its top half, like an old locomotive lamp. The beam is unchanged.
- **The steel is the cart's steel** and changes with the cart style; the lamp is on every cart (the player's, the runaway, the crash tub).
- **The lens rides the tub**, so it sways with the can at a hard lean.
- Released as v0.5.0 with a line on the site's Notepad under WORKING NOW.

## 2026-12-18 late night (user, grilled by impl-r10-5): R10.5's open choices, first dialog

Evidence put first: the new headless map tool (`cargo run --release -p minecart_gen --example map`), seed 1 to 6 km at three hall densities (`screenshots/r10-5/`), and the same three over 8 seeds to 12 km with today's track, which does not aim yet. "In reach" = halls 300 to 900 m of track ahead on a fall of 4 to 10 degrees (the pane's proxy for what an aiming planner can choose from).

- **Hall density: "Some"**: cells of 400 m seen from above, layers 90 m apart (measured: 4.3 halls in reach on average, none in reach at 1 % of points; offered: 260 m / 70 m with 7.9 and 0 %, 550 m / 120 m with 2.1 and 10 %). The pane's promise: the rhythm (a hall every 500 to 900 m) is tested once the planner aims, and the user is asked again if this density cannot meet it.
- **Hall shape: one plain room**, as today only level: a rectangle seen from above with wandering walls, a flat floor, a domed roof; great halls the same, bigger (offered: about 1 in 4 of two or three rooms run together; plain now and ask again later).
- **The start: a hall-free circle, sized by test** so that no track meets a hall before 600 m in 24 seeds; the pane reports the radius (offered: no circle and the planner waits; the 350 m of the first pictures as drawn).

The pane's own, not asked: halls face any way seen from above; a hall may stand over another with 12 m of rock between; candidates are drawn great or open a little more often than 1 in 6 and 1 in 8 because large and open ones are crowded out more often, and a test holds the shares of the halls that stay (measured 16.6 % great, 12.4 % open at the chosen density).

## 2026-12-18 night (user, grilled; side pane `site-guide`): the side supports on the website

The four drawings of the artifact "Side supports: every piece and its name" go on the site with the Field Guide's four. Answers:

- **Now, and not marked as planned**, though none of it is in the game: *"Now, no need to mark as planned, just more maint"* (offered: marked planned; after R10.5's grill; when the game has them). So R10.6 to R10.8 correct the drawings if they build something else. The guide's intro drops "every timber here is built by the game", which would no longer be true.
- **All four drawings**: bent beside bracket, along a hall wall, helix core, and the hall words (the last against the pane's recommendation).
- **The core's shape and the bracket numbers follow `grill-r10-5`** (*"coordinate details with the other herdr tab in this space. the right most pane is working on all this stuff"*), read from its DECISIONS entry above and `notes/rounds/R10.5.md`: the core stands inside the spiral with arms to each turn (its look is grilled in R10.8), so the ring of posts stays; the 4 m and 8 m limits of brackets are to be tuned in R10.7, so the drawings leave them out.
- **One Field Guide window with two chapters**, "Timber and track" and "Side supports and halls", each with its own four tabs and names (first *"A second window, collate the windows"*, then *"I think I'm rethinking the collate. What other options do we have?"*; offered: eight tabs in one row; a second window rolled up; a second window always open).
- **The round headlight joins the guide** (the user sent Haley's options page: *"the one with the hood was what was chosen, I believe it has merged so you can take a look yourself if you want"*). Drawn from `lamp_case` in `cart_model.rs` and `notes/contrib/round-headlight.md`. **The pane's call, for the user to confirm:** it sits in a third chapter, "The cart", with one tab, since it is neither timber nor a hall.
- **The full cart anatomy in "The cart" chapter** (user: *"would love to have the full minecart anatomy as well"*; the side supports approved first: *"it looks good enough I approve it"*). **Side, front cut open, and wheel**, beside the headlight (offered: one big side view; those plus an exploded view). **The Christmas lights show in December only**, by the visitor's date, as in the game (offered: all year; left out). The standard cart (Planked) is drawn, not the other F4 styles.
- **The maximize button works, and the picture viewer's middle button does the same** (first *"lets add a fullscreen button on the photo viewer"*, then *"can we make the maximize button work? also put the fullscreen button in between the back/forward buttons and make it just do the same thing as the maximize button. I think the maximize button should make the window take up most of the screen but not the entire screen necessarily... we might be able to use it on other windows"*). So no true full screen. It works on every window that had the button drawn: Runaway Minecart, Screenshots, Field Guide, features.txt. The pane's defaults: the taskbar stays clear; one window at a time; the button again, a double click on the title bar, Esc, or a taskbar link to another window puts it back; F in the viewer. Minimize and close stay drawn only.
- **No black bars in the maximized picture viewer** (user: *"remove black bars on the side?"*): its window takes the pictures' 16:9 shape, centred, instead of filling the screen's.
- **The X of a maximized window restores it** (user: *"when maximized, x button can work as the unmaximize"*); on the desktop the X stays drawn only.
- **The download window (Runaway Minecart) has no maximize button** (user: *"lets remove the maximize button for the download window"*), so it works on three: Screenshots, Field Guide, features.txt.

## 2026-12-19 (user, talking with impl-r10-5): one world, a graph of track through caves

A conversation, not a grill: no dialogs, nothing measured for it. The plan is `notes/rounds/W.md`; each of its rounds is grilled when it opens. R10.5's aiming was shown first (the map pictures in `screenshots/r10-5/`, the 24-seed table in `notes/rounds/R10.5.md`).

- **v0.5.0 is the version to have out**: *"I think this is the best version of the game we've created so far from my tests. we can release it. as is."* It was already the release (nothing that changes play landed after the tag), so no new tag was cut.
- **R10.5 stops here, unapproved; a new plan replaces R10.5's aiming and R10.6 to R10.10**: *"I want to go back to the drawing board to think about this, I'd sacrifice a lot for this, the open sky certainly... though I have ideas for that."* *"start modifying the plan to incorporate 1-5 (with the field guide being before or a part of 1)."*
- **Why**: *"I think we are being very restrictive towards when a track can enter a cavern/hall and that feels like part of the reason our caverns are rectangles.... I'd love a cavern to be more like minecraft where it's somewhat continuous. We would ride in and out of these caverns, see other tracks running in and out of them... not just rectangular rooms sprinkled, but a sort of labyrinthian set of caves... they don't have to all connect."*
- **The goal**: *"a cave system and track 'graph' system where tracks poke in and out of caves, the tracks are properly supported in the various ways but most importantly, I could pick any position in the infinite world (infinite down and horizontally) and know 'what's there'... tracks, caves, etc... I could teleport to any spot or travel to that spot, as long as I was in the same seed I would see the same thing... the graph is an important part of this idea too."*
- **Ride down only; one fixed start per seed for now**: *"ride down only... start at a fixed spot for now, (though I wonder if this could open up the door for multiplayer with multiple starting points... that's a later idea.)"*
- **Every line is functional, merging and splitting**: *"I want to see a decent amount of minecart tracks in the game, merging and splitting, and I really would like them all to be a functional part of the game. I like thinking 'oh I could have come from that way instead'."*
- **A dead end is something placed in the way of a line**, and where a runaway cart starts: *"My 'dead-end being the starting point for a runaway cart' idea, fits into this... a dead end becomes something placed in the way of a track."* Fixed per seed or per run: *"maybe it's fixed for a seed... we can chat through the pros/cons"* (open).
- **Two looks, by whether the track follows the terrain**: *"Tracks could follow the terrain or they could not follow it.... and maybe when the tracks don't follow the terrain, we change the look, add timbers and anything else to make it feel like people made the hole instead of built the track in existing area."*
- **The hollows are limited to what the supports can hold, and more supports come first**: *"yes, limit the cavern geometry to what is acceptable for building our track supports, but more track supports could come first to allow for more cavern geometries."* *"I definitely think we need to have as many support options as possible at least planned out before we start... I'd love to just test those first."*
- **No markers for the player's own rails**: *"lamps or a rail color to show which rails are yours is unnecessary, you'd just follow the rails ahead... humans are pretty good at reading the lines of rails as a network...and I don't want it *that* busy haha.. we'll have to dial that in."*
- **Lines in view: zero to three**: *"zero to 3 lines in view at once would be a good target I think."*
- **The Field Guide may run ahead of the release, and is part of the first round**: *"I am fine with the field guide being ahead of the release as a spoiler. Lets add that to the first round. I want to be able to see a diagram of cave/cavern/chasm etc as well as all the new supports if they aren't already on the latest website."*
- **Models**: *"We use opus to write the field guide, fable should be doing basically everything else."* Corrected a little later: *"opus for the whole website not just the field guide. Also fine with using opus to make the supports as long as they just follow/reuse the look and feel of the existing supports..."* So: Opus for everything under `site/`; Opus allowed for the supports of W1 on that condition; Fable for the rest.
- **The look stays**: *"I'm very happy with the look."*

The pane's own, said to the user and not objected to, none of it decided: the working meanings of cave, cavern, chasm and drift; the support table and its reaches; the round order W1 to W5; "the world is tuned so the held-up rule cannot fail" in place of a planner that dodges; splits and merges in balance; line starts as sidings with a buffer stop; blockages fixed per seed with the falling rocks staying per run.
- **The private remote is named `zeus`, over SSH** (a little later the same day): *"origin should be renamed to zeus in git config. we should fix the connection to zeus... I mean I have ssh connection to zeus so I'm confused.."* The SMB share refused the pane (*Access is denied*; the machine's other drive from that server showed as unavailable), SSH as `carsen@10.0.0.1` worked, so Gaia's remote is now `zeus` → `carsen@10.0.0.1:Documents/minecart`. Why the share refuses is not looked into.

## 2026-12-19 (user, grilled by impl-w1b): the test yard, how it is reached and what it holds

Round 1 of W1b's grill, through the question dialog; no numbers were offered (nothing built or measured yet). The words and each support's look are `site-w1a`'s grill, not this one.

- **Reached by a second Start Menu shortcut and a flag**: "Runaway Minecart (yard)" beside the dev shortcut, and `--yard` for `scripts\play.ps1` (offered: the flag only; those plus a pause-menu row). A reserved seed was not offered: it would change that seed's layout.
- **One line, station after station**: a single track with no switches; each support has its own station (one hollow, one support), with plain tunnel between stations (offered: hollows shared by several supports in a row; switches that pick the station).
- **The lap repeats forever**: after the last station the same stations come again, lower down (offered: a buffer stop, then restart).
- **The supports the game has stand on the yard too, first on the lap**: the timber set, the trestle, the crib, the gravel bed, so the new ones are compared with them on the same ride (offered: new supports only).

## 2026-12-19 (user, grilled by env-retro-3): one checkout per pane

The retro of impl-r10-5, item 1 (*"tbh I thought we were already using worktrees but I realize we never talked through that"*). One dialog, four questions. Measured for it that afternoon in the new worktree `X:\Games\minecart-retro`: a cold `cargo build` 15 min 47 s and 10.2 GB; a rebuild after a change in the game crate 16 s; a second worktree's first build into an already-filled shared build folder 56 s (whether two worktrees alternating in one folder rebuild each time was not measured: the one reading was spoiled by an edit).

- **The round's pane stays in `X:\Games\minecart`**, on main, and hands the folder to the next round's pane; every other pane gets its own worktree. The Start Menu shortcut and `play.ps1` are unchanged and nothing is built twice (offered: every pane moves out and the user plays only what is landed on main, a second build of 16 to 56 s per update; every pane moves out and the shortcut follows the round's folder).
- **Each side pane has its own build folder** (offered and recommended by the pane: one shared build folder for side panes, 56 s instead of 15 min 47 s for a first build; the user chose separate folders).
- **A pane removes its own worktree before it is closed**: *"before the owning pane is closed it must remove its worktree. we could build a cleanup skill"* (offered: the next spawn removes finished worktrees by itself; listed and removed on the user's word; only when asked). Built as the `close-pane` skill and `scripts\close-pane.ps1`.
- **A real spawn test was allowed**: a throwaway agent `spawn-test` in a new tab with its own worktree, closed and removed again by the pane.

The pane's own, not the user's: worktrees are `X:\Games\minecart-<agent-name>` on a branch named after the agent; a side pane lands on main with `scripts\push.ps1 -Land` (rebase onto main, the gate, fast-forward main in the round's folder, both remotes; `-Merge` for the site's long-lived branch); the commit hook refuses a plain commit in a folder herdr shows more than one agent in, and passes one that names its files; where herdr cannot be asked, it passes.

## 2026-12-19 (user, grilled by linux-build): a Linux download for v0.5.0

Grilled in the question dialog in two rounds, after the facts were read from the release files. They were: the game has no sound compiled in; `paths.rs` already writes beside the exe on Linux; zeus is Ubuntu 24.04, headless, with an Intel HD 630.

- **The download is a `tar.gz` folder**, `runaway-minecart-linux-x64.tar.gz`, 64-bit Intel/AMD (offered: an AppImage, which is read-only inside and would need a code change; a plain zip, which can lose the execute mark).
- **Built by a GitHub runner**, as the other two are (offered: WSL on Gaia, zeus).
- **Tested on zeus on a virtual screen, in a herdr space there**: *"1 but make sure to use herdr... like you can control a herdr pane running the build etc. I can type my password there if needed for installing stuff"*. Gamepads and the feel of the game stay untested on Linux, and the player README says so about gamepads.
- **It joins v0.5.0**, built from the tag's own code; the tag and the Windows and macOS files stay as they are. The user is asked again before the file goes public.
- **The site gets a third button** beside Windows and macOS, the visitor's platform first, made by `site-w1a` once the file is public (offered: a small link underneath; nothing yet).
- **The plan approved**: *"I agree with the plan, you can run those commands, I'll type my password in the pane when you ask"*.
- **Published** (the user, shown the zeus pictures and what stays untested: *"go ahead"*): `runaway-minecart-linux-x64.tar.gz` added to v0.5.0, built from `52efacc`; the other two files and the tag untouched.

## 2026-12-19 (user, grilled by site-w1a): the words of the world, and how each support looks

Through the question dialog, on sketches drawn for it. **The sketches are `notes/rounds/w1a-sketches.html`** (open it in a browser; the letters below are its letters; not to scale). Settles W1a and W1b both. **No sizes or reaches here**: a first dialog with widths in it was stopped by the user: *"the measurements should get decided by the 1b pane"*.

**The four words, confirmed by shape only:**
- **Cave**: a natural passage winding through the rock, about as wide as tall, rock close on every side.
- **Cavern**: a big natural room, a floor below and a roof above, walls maybe far off.
- **Chasm**: a deep natural crack, narrow and very tall, a wall on each side, the floor maybe out of sight.
- **Drift**: a tunnel people dug through solid rock. **A squared cut** (flat floor, straighter walls, flatter roof than a cave) **with timber sets and lamps throughout** (offered: sets only in stretches; today's round tunnel with sets).

**The supports.** The user on the sketches: *"I like almost everything. different versions of different supports (abc) could be used for different situations I would think. The only ones I don't like are 2B or anything from 5"*. So several versions of each stay, and **what is around the track picks the version** (offered: the seed picks where more than one fits):

| Support | Version | Where |
|---|---|---|
| Ledge (rock shelf) | 1A gravel on the bare shelf | the shelf is broad |
| | 1B gravel held by a timber kerb | the edge is close to the rails |
| | 1C half shelf: inner side on rock, outer side on an arm and strut | the wall is too steep for a full rock shelf |
| | 1D cut deep, the rock overhanging, **posts on the open edge up to the rock** | steep wall with rock to spare above |
| Timber shelf | 1E plank deck on arms and struts, **no railing** | steep wall, no rock to spare |
| **Corner shelf** | 1F, the user's own drawing: an arm out of the wall, one long strut from the wall below past the arm's end up into the roof, a short brace between them | along a wall with a roof close above |
| Tiered trestle | 2A straight up, every storey the same width | the usual tall trestle |
| | 2C legs spreading toward the floor | the very tallest, in the open |
| Bridge, wall to wall | 3C plain long beams | narrow cracks |
| | 3A struts from sockets in both walls | ordinary chasms |
| | 3B braced frames up both sides of the track | the widest crossings |
| Rock pier | 4A natural rough column, timber blocking on top | where a column stands in a cave or cavern |
| | 4B squared column with a timber cap | where people cut the rock away, near mined places |

- **Out: 2B** (stepped storeys) **and track hung from the roof in any form** (timber hangers, rods, chains). The roof now helps only the corner shelf.
- **2C is an exception** to "trestle posts should probably go straight up" (2026-12-18), for the tallest trestles only; said so in the question.
- **1D and 1E**, the user's words: *"Keep both, but 1F drop the kerb or railing (that's what I'm calling it, on the right )....1D make the railing go all the way to the top of the rock to act as a support."* The pane read "1F" as 1E, the one with a railing on the right, and told the user.
- **The corner shelf has stringers**, frames spaced out like the other supports. The user first noted *"my drawing doesn't have cross beams going along the track"*; asked with a side view, they chose stringers (offered: no stringers and a frame under every tie; no stringers and spaced frames).
- Unchanged, already in the guide: gravel bed, set, crib, one-storey trestle, wall bracket, helix core.

**The Field Guide:** a **fourth chapter, "Caves and crossings"**, the approved chapters untouched (offered: regroup; add to "Side supports and halls"). **The big cut**: one line downhill from left to right through a drift with sets, a cavern (tall trestle, then along the floor), a winding cave, a chasm on a strutted bridge, and into another drift; **a second line passes in the background on a wall ledge**.

**Regrouped after the first preview** (the user: *"we need to get rid of the halls chapter.  we should break up the caves and crossings chapter into literally caves and crossings.  Side supports should be it's own chapters (there's no halls right?)"*): five chapters, Timber and track, Side supports, Caves, Crossings, The cart. This replaces the fourth chapter "Caves and crossings" above. The open hall drawing and the words hall, open hall, rim, mouth, touch-down and cutting are out of the guide, and what it called a hall is a cavern. The pane's reading: the ledges and shelves go with the side supports. features.txt keeps "halls" under WORKING NOW, since the released game has them.

**Split up after the first deploy** (the user: *"I want the caves split up into the different cave types.  I want to remove the tab with all the bridges, I think it's redundant because we have a tab for each bridge.  we can split the trestles similarly to the bridges, tall and regular tabs.  The bracket tab under side supports doesn't fit any more what should we do about that one?"*). Then through the dialog: **the bracket and cavern wall tabs become one bracket tab**, from the side and end-on, the bent beside it dropped (offered: a panel among the shelves; only drop the bent); **the big cut stays as the first tab of Caves**, before cave, cavern, chasm and drift (offered: remove it); **"Trestle" is the straight-up one in storeys, "Tall trestle" the one on spreading legs** (offered and recommended: one storey against stacked storeys; three tabs); **ledges and shelves are two tabs**, ledges cut in rock (plain, kerb, deep) and shelves held by timber (half, timber, corner) (offered: six tabs; as it was).

**Brackets and shelves are one tab called "Shelves"** (the user, on the preview: *"is the bracket and the shelf not the same thing?"*, then *"one tab called shelves... lets go with that"*). The plain bracket is the first of four; the half shelf, timber shelf and corner shelf are described as a bracket with one thing added; a row of brackets along the wall runs underneath. This replaces the separate bracket tab above. For W1b: the timber shelf differs from the bracket only by its planks, so the user may judge on the yard whether the game needs both.

**The stacked trestle is in the guide** (the user: *"I think the helix core could also be used outside the helix to stack tracks... good idea?"*, then *"and yes add the stacked trestle"*): a straight tower beside the tracks with arms out to one track above another, on one side or both, and the helix core as the same tower bent into a ring, on one tab in place of "Helix core". Whether the game builds it is not decided: the user talks it through with W1b (OPEN_QUESTIONS).

The pane's own, not asked: the split of 1D and 1E by how much rock there is above (from the option text of a dialog the user answered in their own words).

## 2026-12-19 (user, to impl-w1b): the yard's lap ends in a drop; a braced bridge with struts stands beside the plain one

- *"after each run through the test track we should have a nice drop"*. Built at the end of the lap, after the last station: the size is the pane's placeholder (18 degrees steeper than the yard's descent, the steep end of the game's own drops at the start of a run; it falls 24 m; the planner's model predicts 21.5 m/s after it without the brake), the user's to change after riding.
- *"do the rename and the strutted braced bridge first"*: the yard's stations carry the Field Guide's names (trestle, tall trestle, bracket, braced bridge; the game's own trestle is "trestle, one storey"), and the user's idea of struts under the braced bridge is built as station 17 beside the plain one (16) to compare. Whether it stays is not decided.

## 2026-12-19 (user, grilled by impl-w1b on the notes of session 2026-12-19_19-31-08): the braced bridge

Five notes, all on the two braced bridges of the yard (stations 16 and 17). The ride ran at 144 frames a second on average, the slowest 1 % at about 129, no hitch over 100 ms.

- **Who builds these notes**: this pane, these five (its memory has been summarized, so by PROCESS-playtest a fresh pane would take a new batch; the user chose to let it take the notes on what it had just built). The next batch goes to a fresh pane.
- **Caps** (notes 1 and 5: *"needs a timber (cap?) across the top... maybe a bit taller as well so it makes the cart look smaller"*, *"they both need caps"*): a cap across the track joins the two side frames **at every post**, and it sits **where a tunnel set's cap sits** (its centre 3.45 m over the rails, `frames::FRAME_CAP_Y`; the frames were 2.7 m and the camera rode above them). Offered and not chosen: about 4.5 m; both to compare; caps at the ends and middle only; knee braces.
- **Struts where rock allows** (note 5: *"second bridge is better"*): the braced bridge gets a strut from a socket in each wall up under each frame wherever both walls have rock below the track; where they do not it is built plain. One bridge, two forms, picked from what is around. Offered and not chosen: always with struts; keep both for now.
- **The ends** (notes 3 and 4: *"the timbers aren't touching the end of the rock/cavern"*, *"same for the end of the bridge"*): a fault, not a choice. The floor at a hollow's mouth lies about 0.9 m lower than the tunnel's, so the bridge's bottom beams ended in the air. Every bridge's beam ends and end caps now stand on blocking (the crib's stacked timber) built down to the rock found under them.

## 2026-12-19 (user, to impl-w1b): the stacked trestle on the yard

Asked how the single-line yard should show a stacked trestle, the user closed the dialog and answered in words: *"I want 3 different levels and I want to experience each level and from both sides... give me lots of variants basically where I'm at different angles... I don't care if all the tracks are used on each one, whatever's easiest"*.

- **Three levels**, the cart on each in turn; the tracks it does not ride are laid to be looked at (rails nobody rides).
- **From both sides**: built as a one-sided tower on the cart's left (three stations) and a two-sided tower on its right with three more tracks beyond it (three stations).
- Not asked, the pane's placeholders: 5.4 m from one level's rails to the next and 3.25 m from the tower's centre line to a track's (both as the Field Guide draws them). The user judges them on the ride. Whether the game keeps the stacked trestle is still open (OPEN_QUESTIONS).

## 2026-12-19 (user, grilled by impl-w1b on the note of session 2026-12-19_20-15-40): a track along the stacked trestle's top

One note with text, left past station 22 (the other was a mistake, the user's word): *"we should be able to cross directly over the top if not already possible"*. It was not possible: every track hung on an arm beside the tower.

- **It means a track along the tower's top**, centred over its two posts like the track on an ordinary trestle, as well as the tracks on arms beside it (offered and not chosen: a track crossing over the tower from one side of the hall to the other; both).
- **Who builds it**: this pane, this one note; the hand-over to a fresh pane comes when the round moves on to the reaches.
- Built as two more stations, 26 and 27, ridden along the top, the three levels below on one side and on both. The top track sits one level (5.4 m, the placeholder) over the highest arms; that height was not asked.
- That ride: 144 frames a second on average, the slowest 1 % never under 127, no hitch over 100 ms, the stacked trestle's timber included. 52 chunks took over the 50 ms budget to mesh, the worst 84 ms.

## 2026-12-19 (user, to impl-w1b): every support stays; the helix core moves to W2; a fresh pane takes the rest of W1b

- **Every support of the yard stays** (*"I like all the supports. they all have different uses right?"*). Two pairs differ in look, not in use, and are kept for variety: the bracket and the timber shelf (the same with planks), the rough and the squared rock pier.
- **The helix core is decided in W2, not built in W1** (*"move the helix core to W2"*). Why: whether a helix exists in the one world at all (as something the link solver uses to lose height in a small space, or as a set piece placed in a cavern) is not decided, and the stacked trestle already shows the tower the core is made of.
- **A fresh pane, `impl-w1b-b`, takes the rest of W1b** (*"spawn the fresh pane"*): the feet-not-in-rock fault first, then the reaches, then the choice of a support from what is around.
- Measured for the user's question whether the stacked trestle is too much for a slower computer: with the frame cap off the yard runs at 268 to 278 frames a second on the user's machine everywhere, stacked stations included (W.md). A slower machine was not measured.

## 2026-12-19 night (user, grilled by impl-w1b-b): how the reaches are set

One dialog, three questions. Before it: the feet fault fixed (W.md, "W1b continued"), and the longest single timbers of the yard as measured in that day's test run (27.7 m the tall trestle's legs, 24.4 m the stacked tower with a track along its top, 18.8 m the corner shelf's strut).

- **The reaches are judged from pictures, not from a ride** (the user chose "Pictures only" over a ladder lap to ride, the pane's recommendation, and over giving rules with nothing built): each support drawn headlessly at several growing sizes, cuts and 3D views.
- **No single timber longer than about 12 m; a longer member is spliced** (sticks joined end to end, the joint drawn). The 12 m is the pane's proposal, accepted; not chosen: no rule, or capping every reach at what one 12 m stick spans (which would have limited how deep and wide the world's hollows can be).
- **The sizes to draw** (accepted as proposed; if a family still looks right at its largest, one more beyond it): trestle floors 4, 8, 13, 20, 26 and 40 m under the rails; beam bridge 5, 7, 10 m across; strutted 12, 16, 22 m; braced 22, 28, 36 m; rock pier spans 15 and 22 m; the wall 3.2, 4.5 and 5.5 m from the centre line for the bracket and the shelves (a hall lets no wall nearer than 3.2 m); stacked levels 4.5, 5.4 and 6.5 m apart.
- Still the user's, from those pictures: every reach itself, and where a trestle goes from one storey to storeys to leaning legs.

## 2026-12-20 (user, to impl-w1b-b, from the reach pictures): the trestle's heights, and one formula for every trestle

From the page of 36 sizes (`screenshots/w1b/reaches/index.html`; W.md, "The reaches"). The user's words: *"1 looks good. 2 does not, the storey is stretched a bit too tall. 3 and 4 look good, 4 is about the limit before we need a lean and 5, 6, 7, 10, 11 look too tall. Everything else is looking great except A: 20 should have the bottom struts like 18 and 19. and B I want stack tresles basically have the same limitations as regular trestles...I think the lean of the tresle could be variable as well so that regular/leaning trestles are actually the same thing, the lean just allows it to be a bit taller... each storey becomes an opportunity for another support for a different level of track...(if this is ever possible)... so that stacked/lean/regular trestles all are grouped into one formula... sounds crazy right?"*

- **One storey** (the game's bent): right with the floor 4 m under the rails, stretched at 8 m.
- **Plumb posts in storeys**: right at 4 m and 8 m; **8 m is about the limit before the legs must lean**; 13, 20 and 26 m look too tall.
- **Leaning legs**: 13 m and 20 m were not objected to; 26 m and 40 m look too tall. Where between 20 and 26 m the limit lies is not drawn.
- **Everything else looks right up to the largest size drawn**: beam bridge 10 m, strutted 22 m, braced 36 m, rock pier spans 22 m, the wall 5.5 m away for the bracket and both shelves, stacked levels 4.5 to 6.5 m apart. By the rule accepted the night before, one size beyond each is still to be drawn.
- **A: the braced bridge at 36 m gets its struts from the walls**, as at 22 m and 28 m (it stood plain because the struts' rock was past their reach).
- **B: one formula for every trestle** (regular, leaning, stacked): the lean varies with the height, so a plumb trestle and a leaning one are the same thing; a stacked trestle has the same limits as any other; each storey is a place where a track of another level may be carried. To be grilled and drawn before it is built.
- Asked by the user, answered by the pane (W.md): whether a track can pass under a trestle across it, and which joins between supports are not available.

## 2026-12-20 (user, grilled by impl-w1b-b): the one trestle formula

One dialog, three questions, after the pane answered the two questions above.

- **The lean**: plumb while the floor is up to 8 m under the rails; above that the lean rises evenly with the height, to 0.2 m outward per metre down at 20 m. Not chosen: a lean in proportion from the start; two fixed forms.
- **The tallest trestle: 20 m.** Deeper hollows are for bridges, brackets and piers. Not chosen: drawing 22 and 24 m to look for the limit.
- **A trestle with tracks on several levels: both forms.** The tower may carry a track on its cap, or only side tracks on arms (the yard's stations 20 to 27 show both). The pane recommended the tower under the top track only.
- The pane's own reading, to be shown in pictures: a side track sits a fixed distance outside the leg at its own level, so a lower track sits further from the tower's centre than a higher one once the legs lean; one lean for the whole of a stacked run (from its height at the middle), so its side tracks stay straight.

## 2026-12-20 (user, to impl-w1b-b, from the second reach page)

- **The strutted bridge reaches 22 m; wider is a braced bridge.** User on picture 15 (strutted, 28 m across): "feels too long for that bridge type.. I think at around/after 22 meters it should upgrade to a braced bridge".
- **The trestle is tied along the track.** User: "it's hard to say if 20m is too tall without the side struts/cross beams. are those planned?" They were not built: the plain trestle's frames had only the rails between them. Built now (a girt along each leg line at every storey, a sway brace across each storey, zigzag from bay to bay); the 20 m verdict waits on the redrawn pictures.
- **A rock pier's spans reach 22 m, rough or squared.** User on pictures 22 and 25 (two spans of 30 m): "also feel too long... 2 spans of 22m is around the limit for both of those I think".

## 2026-12-20 (user, to impl-w1b-b, from the third reach page): the reaches

User: "I think 16 or so m is a good limit for trestles... including the stacked one.. hopefully that stops us drawing so many timbers... everything else is great... I dont think I want trestles with more than 3 tracks on them at once anyways, that doesn't have to be hard rule though"

- **A trestle stands on a floor up to 16 m under its rails, stacked or not** (this replaces the 20 m of the same day's grilling). The lean keeps the rate the user saw drawn: plumb to 8 m, then rising as it would to 0.2 at 20 m, so 0.13 m outward per metre down at 16 m. The rock's roughness may put the floor up to 2 m deeper before the trestle counts as out of reach (impl-w1b-b's allowance, from the yard in 40 seeds).
- **A trestle carries three tracks at most, as a preference, not a hard rule.** For whoever places tracks on trestles (W4). The yard's stacked stations still show every level filled, as a display of the parts.
- **Everything else on the page is accepted** ("everything else is great"), so the largest size drawn is the reach until a larger one is drawn and judged: beam bridge 13 m; strutted bridge 22 m, wider is a braced bridge; braced bridge 44 m; rock pier spans 22 m; bracket, timber shelf and corner shelf with the wall 6.5 m from the rails; stacked levels 4.5 to 6.5 m apart (7.5 m was drawn and liked, but three levels of it do not fit under 16 m). The trestle's timbers along the track (a girt at every storey, zigzag sway braces) stay as drawn.

## 2026-12-20 (user, grilled by impl-w1b-b): the choice of a support

- **Where more than one support fits, the one that needs the least timber there is built** (chosen: "Least timber"). By the timber per metre of track measured on the ladder: bracket, beam bridge, strutted bridge, a short trestle, braced bridge, a tall trestle.
- **Within a family the rock's detail decides where it can, the seed where the rock leaves it open, the same for a whole stretch** (chosen: "By the rock's detail"). Families: bare ledge, kerb, posts; bracket, timber shelf, corner shelf; rough and squared rock pier.
- **Where nothing fits, the track may not go there; and the reaches are the terrain's constraints.** User: "I think the answer is 1, but ideally we are going to design a world with terrain that allow the supports that we've made to run anywhere in the world right?  the limits for the supports tell us the constraints for generating terrain right?" So: the layout (W4) lays a track only where a support fits, and the rounds that make the hollows (W2, W3) size them so that tracks can run through them within the reaches (a floor within 16 m of a track or a wall within 6.5 m, gaps to 44 m, pier spans to 22 m). The chooser reports a stretch where nothing fits; it builds nothing past a reach.

## 2026-12-20 (user, to impl-w1b-b): the braced bridge reaches 36 m

Told that with "least timber" a hollow up to 44 m long gets a braced bridge and not a trestle, the user: "okay, in response to that consequence lets cut off the braced bridge before 44m... is your recommendation 36m?" impl-w1b-b: yes, 36 m, a size the user saw drawn and accepted. This replaces the 44 m of the same day. For the terrain: a gap with no floor within 16 m and no wall within 6.5 m is 36 m across at most.

## 2026-12-20 (user, to impl-w1b-b): W1 is finished, W2 starts, the plan stands

Asked whether W1 is finished and W2 should start, after the rounds W2 to W5 were described and a link solver explained, the user: "No you don't need to change the plans, it sounds like we are on the right track... pun not intended.. lets kick off the next round." Before that, on the goal: "I think I want to make sure we are focused on the goal of being able to look at any spot in the world and know, based on our seed, that 'there's tracks here', 'there's a line merging right here', 'there's a cave here', 'there's a a cavern here', 'the track passes through a drift here'... etc ... I guess I want to know the plan for that and how I get to see it come to life".

- **W1 is finished**: every support stays, the reaches are those of this day's entries, the choice is `minecart_gen::choose`.
- **W2 starts, as planned in `notes/rounds/W.md`.** impl-w1b-b offered to add to the plan a lookup that says in words what is at any coordinates (W2) and a flag to start the game at any coordinates (W3); the user declined to change the plan. W2's pane may offer them again in its own grill; they are not decided.

## 2026-12-20 (user, grilled by impl-w2): the hollows of the one world, the helix, the first look

W2's grill. First one open question in plain text (tame hollows the track may cross anywhere, or wild ones the track must find its way through; what the user pictures; open sky; the helix; what to give up), then one dialog of four. Nothing was measured for it; the dialog's one number (a trestle wins "least timber" only over a floor about 4 to 5 m under) was marked as W1's, not re-run.

- **Tame against wild: a mix, leaning tame.** The user: *"wild vs tame, I would say I was thinking more tame, but the best option would be a healthy mix. I think either extreme is acceptable though... I'm curious what's possible/feasible."* On whether the track cuts across hollows on timber or winds along floors and walls: *"a balance of both"*.
- **Open sky is dropped.** *"We can drop the open sky. If I included the idea I think it would be in a way that doesn't impact the world gen significantly."*
- **Spirals stay; the limit is cost.** *"yes we can have spirals I just don't want to make a game that only works on expensive PCs.. that's my only limitation really on that"*.
- **What to give up:** *"what should I give up to get this? I have no idea"*. impl-w2 named four things, none objected to, none decided: track sized to the arriving speed, every current seed and replay, halls that open around the track, a hall on a fixed rhythm.
- **How the hollows are made: tame hollows from noise everywhere, and rarer big irregular caverns at places picked by the seed** (chosen: "Tame noise + sited big caverns"; offered: tame noise only; tame noise with the R10 halls; wild noise everywhere). Tame means any straight track through the hollow is within a support's reach (a floor within 16 m, a wall within 6.5 m, or a gap of 36 m at most). The sited caverns are known to the track layout, which routes through them on purpose; they replace the rectangular R10 halls.
- **The helix: in solid rock, and it may cut partly into a cavern, within limits.** The user typed their own answer: *"In rock, could intersect a cavern partially but we have to have limitations"* (offered: in rock now and a cavern later; both from the start; rock only; no spirals). The limits are not set: they are asked when tracks are drawn through the hollows (OPEN_QUESTIONS). A spiral standing free in a cavern on a helix core was not chosen.
- **Bridge or trestle over a short hollow: decided from the maps** (offered: a bridge only where the floor is deeper than a trestle's 16 m, the recommendation; keep "least timber"). W2 draws both rules on the same piece of world and counts the supports each gives.
- **W2's first look: the hollows alone, in pictures** (offered: hollows and track together; hollows with a lookup in words). Cuts from above and from the side of one piece of world at two or three settings, no track, with the cost of building the rock. impl-w2's round ends there.

## 2026-12-20 (user, grilled by impl-w2 on the first page of hollows): one formula, hollow by region

The user looked at `screenshots/w2/hollows/index.html` (three settings; W.md "W2, first look").

- **The settings: "some", and all three if possible.** *"I like "some"... they all look fine though. Many looks like it could be a lot of fun, but could be very noise and costly for the GPU... but they are all "close enough" and I would even say we could use all of them if that makes sense/is possible. If Im to choose one it would be the "some" or whatever value is reasonable for a GPU."* Asked: **all three by region** (a slow change across the world, the average near "some"; offered: "some" everywhere, by depth, both), and *"would be great to be able to tune this one way or another (not a requirement)"*.
- **The caverns read as very short.** *"I will say the caverns read to me as all being very short... is there a reason for that"*. They were capped at 14 m; the user: *"if trestles can be 16m tall (right?) why are caverns capped at 14m?... that's less."* impl-w2: over-cautious; with the cart's headroom a cavern any track can cross may be about 19 m.
- **One formula for caves, caverns and chasms.** In place of a height, the user: *"I wonder if we can make caverns and chasms (and caves?) just one formula that tracks can traverse in different directions... we don't neeeeed tracks to be able to traverse any path in any spot/any direction, but I could understand how that makes things a bit easier to have a hard rule for that... could we make a formula where a cave could turn into a chasm following rules that allow tracks to be placed (mostly?) everywhere?"* impl-w2 proposed a ribbon of air (a thin dimension and a wide one, winding and tilting: narrow both ways a cave, wide and flat a cavern, wide and on edge a chasm), tame by a cap on the thin dimension. Asked: **yes, the ribbon replaces the three, and the big rooms stay sited** (offered: big rooms from the ribbon too; draw both; keep the four kinds).

## 2026-12-20 (user, to impl-w2, on the second page of hollows): the ribbon stays, the caves more connected

*"ribbon seems better at first glance. I think the caves could feel more connected...it's hard to tell how connected they are from the pictures I'll go more off your word, that's my only thought"*

- **The ribbon formula stays** in place of the four kinds.
- **The hollows are to be more connected**, judged by measurement rather than by the pictures. impl-w2 measured it (W.md, "the hollows joined up") and joined the systems with caves that run on between them; the user has not looked at the result yet.

## 2026-12-20 (user, grilled by impl-w2): how track and caves relate

The user asked: *"are "caves" going to be actually somewhat useful to lay track on for decent stretches... if the track is going down at a continuous angle, is it really going to be able to follow a cave for a decent stretch? maybe a solution is to bias caves towards the track angle(or vice versa? or some mix/something else?)"* Measured for the question (`hollows --slopes`, seed 1, "some"; W.md has the table): the caves' median slope is 20 degrees, 73 % of their length steeper than 10; walking downhill from a random point of a cave, a track that keeps between level and 10 degrees down goes a median of 0 m and over 12 m in 1 case in 10; with the caves squeezed 6 times flatter, a median of 6 m and over 54 m in 1 in 10, because a cave climbs and dips whatever its slope.

- **Tracks cross the noise caves, follow the big hollows, and some links are caves** (chosen, the recommendation). Noise caves are crossed and looked into. Tracks run for long stretches inside chasms and caverns, which have height to spare for a steady fall. Some links of the graph get a natural cave bore in place of a timbered drift, so the cart does ride in a cave at the track's own grade; it comes from the seed and the place because the graph does. Offered and not chosen: the same without track-made caves; also flattening the noise caves 3.5 times; noise caves that themselves descend.
- The noise caves keep their slope as built (`cave_flatness` 1).

## 2026-12-20 (user, grilled by env-retro-4-views): one headless camera for any field, `hollows --md`

For RETRO "Retro of impl-w2" items 2 and 8a. All four recommendations chosen.

- **The headless camera takes any rock field and an eye, with the game's look**: the game's mesher (faceted rock), the field's own face colours, the game's dim ambient, a lamp at the eye in place of the headlight, and the game's grey fog at 180 m. Offered and not chosen: the same brighter with no fog; plain grey with only the facets new.
- **The debug colours stay**: rock seen from behind red, nothing at all magenta; a healthy view shows neither.
- **One camera**: the track pictures (`replay` views, note captures, `map` views) take the same look, same file names and sizes.
- **`hollows --md` prints Markdown on stdout** (each setting's tables and lines, ready to paste into the notes), in place of the plain lines; no file.

## 2026-12-20 (user, grilled by impl-w2-b): the network of track through the hollows

W2's second look. The user changed the pane's job first: *"I don't want you to implement this round. I want you to grill me on it while the retro stuff runs. you'll write/update documentation for this round and have another fable pane actually implement it."* One open question in plain text, then four dialogs. Measured for it, 2026-12-20: `plan --seed 1 --dist 6000` (22 switches in 6 km, one about every 270 m; 781 m fallen, 7.5 degrees on average; about 19 to 22 m/s from 4.5 km on) and the new `blind` example (4 seeds, 600 straight lines of 2 km falling 7.5 degrees, hollows at "some" by region: 2.8 % of the length in air, a hollow entered 1.8 times a km for a median of 10 m, a median of 152 m of rock between two, a sited cavern met once in 25 km, 19 % of the length within 15 m of air).

- **The cadence of choices stays as today's.** *"Today's cadence of choices in the track is good I think.."* Read by the pane as a split about every 270 m of ride.
- **As many merges into the player's line as choices** (offered: junctions of either sort at today's cadence, so half the choices; fewer merges with lines that begin and end). *"I like the number of branches/choices there are for me today, I want just as many merges into my lane as branches/choices"*. So some junction passes about every 135 m (arithmetic).
- **The track seeks the hollows; the rock stays as approved** (offered: seek and more air; more air and a blind track; leave it to chance).
- **The target: "just a tad under half" of a ride is out in a hollow**, the rest in rock (offered: a third, the recommendation; half; most; a tenth). Unmeasured; the implementer reports against it. A natural bore does not count as hollow.
- **If seeking alone cannot reach it: longer stays first, then more air**, the rock's cost reported beside each step and the user choosing on the maps (offered: hold the rock and accept less; hold the target whatever the cost).
- **Other lines are shown on purpose in five ways**: across a hollow, crossing over or under, alongside for a while, through a window (a drift whose wall is open onto a hollow), and, added by the user, at a **level crossing**.
- **A level crossing is a real crossing, its danger settled later** (offered: never dangerous; with a choice): both lines run straight through each other, no choice. On paper it is placed and counted; whether a runaway cart can cross the player's path there is W4's.
- **Several lines meet in each sited big cavern**: junctions inside it, two or three lines through, the landmarks of a seed (offered: one line each; chance only).
- **Natural bores are the short hops**: a stretch of rock shorter than some length between two hollows is carved as an untimbered cave at the track's grade; long stretches are mined drifts (offered: by region; both; a share at random). The length is shown on the maps (the pane's guess, 60 m).
- **A design speed by depth**: every junction has a speed range that depends only on how deep it is; a link is graded so a cart entering in range leaves in range, and its curves, crests and gaps are sized for the range (offered: one range everywhere; measure first). The implementer reports the spread of speeds arriving at merges.
- **No special rule for the spiral, and no helix core.** Asked how to settle the limits of a spiral that cuts into a cavern, the user typed: *"A spiral can meet a cavern if it can be supported essentially by the existing support system. I don't want that helix "core" that's on the website, I guess I don't want any special rules for the helix... the supports (wall supports, bridges, trestles) should all be able to transition to/from one another to create a more natural feel of just grabbing onto whatever is available, and I think the helix is just another track piece that would follow this rule... thoughts?"* impl-w2-b agreed and said what follows from it, not objected to: the limit is two general rules, every stretch of any track is held by some support, and no timber stands in any track's way (so an open turn over another turn hangs on brackets or spans as a bridge, or the spiral is refused at that spot); the same second rule serves a line crossing over or under another and a track passing under a trestle.
- **Supports hand over to one another along a track.** The chooser changes family along an open stretch (W1's picks one for the whole stretch). **The choice is made in this round, the timber of each join on the test yard after** (offered: all in this round; leave joins for W3): a small round of its own before W3, judged by the user as the supports were.
- **The stacked trestle stays**, for lines running one above the other, three tracks at most (offered: it goes with the core; decide from the maps).
- **Every shape of switch stays, and merges mirror them**: wye, turnout, three-way; a merge is the same shape ridden the other way (offered: three-way splits with two-way merges; two-way only). impl-w2-b had first asked this on a false fact ("today every switch is two ways"); the user: *"today every switch is not two ways, not sure where you got that? there are three ways in the current game..."* (`planner.rs`: the three shapes are drawn with equal odds, the three-way only when nothing else is open on the path).
- **The first thing the user sees is a rough layout page**, then the solver page, in one pane (offered: a fresh pane for the solver; solved track straight away). A page is an HTML file of pictures and numbers written by a tool, like `screenshots/w2/ribbon/index.html`.

## 2026-12-20 (user, grilled by site-core): the helix core leaves the Field Guide

The brief (W2.md, "Brief for site-core") carried the user's *"I don't want that helix "core" that's on the website"*. One dialog of three, with a draft drawing first (a spiral cutting into a cavern, three turns held by brackets, a bridge and trestle bents; from above, an arc of its ring out of the rock).

- **The core goes; a spiral on ordinary supports gets its own tab.** A new "Spiral" tab in the side-supports chapter holds the drawing, and the Helix name moves there; the Stacked trestle tab keeps only the tower beside the tracks (offered: the drawing on the stacked tab; nothing in its place; rework the drawing). The "Core" name, the core in the Strut's text and the stacked tab's ring panels are gone.
- **Handing over is not in the guide yet** (offered: in words now, the recommendation; words and a drawing). It waits for the joins round. So the drawing holds each turn on one support only (top turn on brackets, middle on a bridge from rock to rock, lowest on bents), not brackets giving way to something else under one turn; site-core's call, following the answer.
- **The Notepad says "spirals that cut into a cavern, held by the same timber as any track"** in place of "a spiral tower" (offered: just drop it).
- The drawing is marked not to scale: a helix's turns are 20 to 55 m apart in height (radius 18 to 45 m, 7 to 11 degrees, `planner.rs`), drawn about 6 m apart.

## 2026-12-20 (user, talking with impl-w2-c on page 1 of the network): lines go any way, nodes are more than junctions, steepness by depth in a band

The user looked at `screenshots/w2/graph/index.html` (W2.md, "W2, second look, page 1": a lattice of junctions on sloping levels, all running down one heading; a ride 11 % in a hollow on the approved rock, 26 % at the most with far more air, against the target of a little under half) and answered in talk, not in the dialog. Measured for it, 2026-12-20: `graph --seed 1` (4 seeds, 24 rides of 6 km a seed) and `hollows --set <rock>`.

- **Not one direction.** *"why are we only going in one direction? that is not as *magical* haha"*. The single heading was the pane's shortcut (a lattice whose rows cannot turn), not a finding. A line heads **any way and turns by any amount**: *"not just 180... any direction.. right?"*; *"We could have the train turn around 180 and go a different direction"*.
- **Nodes are not only junctions.** *"should nodes (i guess that's my word for the positional points in your system) ONLY be at junctions?"* A node is a place the track goes on purpose: inside a hollow (*"yes absolutely put them purposefully inside hollows"*), where lines cross (*"we could also just have nodes that purposefully cross each other"*), a turn. Only some nodes are junctions.
- **Steepness comes from depth, in a band.** *"depth should be the only determiner of track steepness in my eyes"*; it is today's log curve (SPEC §13, −4° − 0.8° · ln(1 + dist / 250 m)) read from depth instead of distance ridden: *"fixed grade? I thought it was a log function?"* Asked whether a line holds the curve exactly or within a degree or two either side: *"absolutely the band"*. The band's width is not set (the pane measures one and two degrees).
- **A blockage is always in front of one of the ways out of a junction**: *"that's how a player avoids it, just so we're clear"*. No line ends in front of the player without a choice before it.
- **"Hollow"** is accepted as the word for cave, cavern and chasm together: *"is hollows your new word for the caves/caverns/chasms? I accept that"*. The website already uses it (16 times in `site/index.html`), so nothing was sent to the site pane.
- Said by the pane and not objected to: with the heading free a line can double back under itself, so a change of level needs no spiral; with steepness by depth, carts reach a merge at like speeds and lines that start level stay level (level crossings come by themselves); a link's length is then set by the height it loses, so a hollow further away than that length is out of that line's reach; with free nodes the balance of splits and merges is no longer given by a pattern and has to be measured.
- **Page 1's lattice is not chosen.** Its dialog (which rock, how many lines side by side, busyness, the skeleton) was not answered; the next sketch comes first.

## 2026-12-20 (user, to impl-w2-c on the free line): only the steepness changes with depth; a line may loop over itself; any spot still knows its track

Measured for it, 2026-12-20: `wander --seeds 4 --lines 24 --km 6 --look 75` (W2.md, "the free line": a line free to head any way is 39 to 40 % in a hollow on the approved rock; with turns of 30 m or wider the crude search got 24 %).

- **How tight a turn may be at speed: not judged now.** *"I have no way to judge this but the idea of the only thing changing being the steepness seems right to me... maybe we can tune other things later when I can judge the feel?"* So turns are the same at every depth on paper (the pane draws with 18 m as the tightest), and are tuned in the game.
- **A line may loop over its own path** (a spiral, a figure of eight inside one cavern): *"yes absolutely"*.
- **The requirement stands: any spot of the world knows what track is there, from the seed and the place.** The user asked whether the new ideas change it. The pane's answer, which shapes the next sketch: a line that wanders on from its start would break it (a spot would depend on the line's whole history); so nodes come from the seed and the place (a cell picks its own, in a hollow if it has one), and a link depends on its two end nodes alone, roaming between them and coming home. The free line's 40 % is then a ceiling and the lattice's 11 % the floor.

## 2026-12-20 (user, to impl-w2-c on the second sketch): natural bores count as in a hollow; line starts are welcome

Measured for it, 2026-12-20: `roam --seed 1` (W2.md, "the second sketch": 32.5 % of a ride in a hollow, 44 % with the stretches of rock under 60 m between two hollows; 16 % of nodes are line starts).

- **A natural bore counts towards "in a hollow".** Asked "Do natural bores count towards 'in a hollow' after all? With them the sketch is at 44 %; without, 32.5 %", the user: *"yes"*. This changes the earlier reading (bores apart from the target): the target "a little under half" is now measured as hollow plus natural bore. The bore's length (60 m here) is still the pane's working number.
- **Line starts as often as they come up, about one node in six, are welcome.** Asked whether a line start (a siding with a buffer stop, a line that begins and later merges into yours) is welcome that often or nearly every line should come from another line, the user: *"yes"* (welcome). So the sketch need not balance splits against merges by removing line starts.

## 2026-12-20 (user, to impl-w2-c on the second pass): four or more lines in view is not bad in itself; the limit is the GPU budget

Measured for it, 2026-12-20: `roam --seed 1` (W2.md, "second pass": four or more other lines in view 11 % of a ride in B and 21 % in C; 19 to 31 km of other track within 210 m of the cart).

- Asked whether "none to three other lines in view" is still the limit, the user: *"four or more lines being visible at once isn't (necessarily) bad. The question I'd have is would that be too much for the GPU budget?"* So the count of lines in view is no longer a limit of its own; what bounds it is what can be built and drawn (the 500,000 triangle budget). The pane's working figures, from earlier rounds and not re-run: track about 200 triangles a metre (L1), a tunnel's rock about 470 a metre and a cavern's 3,300 (R10). Not yet measured: how many metres of other track are in view at once.

## 2026-12-20 (user, to impl-w2-c on the third pass): aim for layout C, the busier network

Measured for it, 2026-12-20: `roam --seed 1` (W2.md, "third pass": C is 51.6 % of a ride in a hollow or bore, 3.5 splits a km, other track in view 45,000 triangles on average and about 280,000 one place in 100; B 41.5 %, 1.8 splits, 17,000 and 108,000).

- **C is the direction.** The user: *"lets aim high for C. B and D sound like they would honestly be fine but C sound like it might be the magic I'm looking for..."* So the sketch goes on from C (nodes about 100 m apart, links falling 6 to 27 m, every node splitting, next to no nodes in solid rock), and its knots of track in view are to be brought inside the budget. B and D are the fallback the user would accept.

## 2026-12-21 (user, to impl-w2-c): how tight a turn may be is to be felt on the test yard first

Measured for it, 2026-12-20: `roam --numbers --only busy --tune radius=...` (W2.md, "how wide a curve is": layout C is 41 % in a hollow or bore with turns no tighter than 18 m, 33 % at 25 m, 23 % at 50 m).

- **No radius was ever agreed.** The user asked whether 18 m had been; it had not (18 m was the pane's drawing number; DECISIONS 2026-12-20 "only the steepness changes with depth" left the value to feel).
- **The user rides the turns before the round goes further.** Asked "Want me to build those two turns on the test yard, or carry on assuming 25 m for now?", the user: *"yes"*. Built as the yard's curves lap (`--curves`): banked half turns of 35, 25 and 18 m, then full turns of 25 and 18 m, at 20 m/s on a grade of 6.5 degrees. The 35 m turn and the full turns are the pane's additions.

## 2026-12-21 (user, after riding the curves lap): a banked turn of 18 m at 20 m/s is not too tight

Ridden: `--curves` (W2.md, "the curves to feel": half turns of 35, 25 and 18 m radius and full turns of 25 and 18 m, banked 40 degrees, at about 20 m/s; build a3682c8).

- The user: *"None of the turns I went through were too tight, they felt nice. the widest turns are a little less fun but are okay."* So **18 m is allowed as the tightest turn of a line at this speed**, and the sketch's 18 m stands on the user's word rather than the pane's guess. Nothing tighter was ridden, so nothing tighter is decided.
- Seen on that ride, for the pane to find: *"My cart went through a random wall"* (where is not known; the lap's full turns pass 12.7 m under themselves, and the lap repeats lower down).

## 2026-12-21 (user, to impl-w2-c): a round for pieces and junctions after W2j and before W3; ideas, not yet grilled

Measured for it, 2026-12-21: W2.md, "Would more kinds of piece help?" (freer height brings every link home and adds splits; the hollow share hangs on how long a line stays in a small hollow; a 12 m turn gives 46 %).

The user's words, to be grilled in that round (nothing here is decided beyond "there is such a round"):

- *"Joins first? because I have ideas for joins. Would love to see a double crossover in the game. hairpins sound great."* (The pane reads "joins" here as junctions of track; W2j's joins are the timber where one support hands over to the next. To confirm with the user.)
- *"honestly turns can get way tighter than they were in our curves test (but have to be compensated with banking)... we should take some time to grill on that as well, like turns+banking could probably just be one formula..."*
- *"We could have level crossings with side channel routes (idk if that's the right term).."*
- *"I do think it's worth considering if we should combine track pieces into more of a formula instead of separate pieces each with their own formula... but maybe thats unneccesary...I'm just asking."*
- *"Should we take some notes for another round after W2J (before W3)?"* Taken: W.md, "W2p".

## 2026-12-21 (user, to impl-w2-c): the grill on turns and banking goes to a fresh pane now; switches to be looked at by the same light

- **"Joins" was a misreading, cleared up:** *"ah I thought joins refered to track merging...whoops."* W2j stays the timber where supports hand over; the user's junction ideas (the double crossover, the crossing with side routes) are W2p's.
- **A fresh pane grills turns and banking now, before the solver's real pieces:** *"I think we should start the grill on turns and banking just as you suggested, but we should open a fresh pane for this as I'm happy with what you've produced, I just want to nail down the rest of the plan.."* Spawned as `impl-w2-d` (brief: W2.md, "Hand-off to impl-w2-d").
- **Switches, to be put to the same grill:** *"We should evaluate if switch tracks have too many rules around them because they should mostly follow the same rules/formula as turns in my mind... not sure if that causes other issues... maybe the switch piece should be more minimal and/or tunable like the curves, it's really just a single point where the track splits in terms of mechanics, at least in my mind (tell me if I'm oversimplifying)..."*
- **The joins (W2j) in a second pane at once:** offered by the user if it is not more complicated: *"maybe the joins can be started in another pane simultaneously (but if that's more complicated I can be patient and wait for after the grilling)..."* The pane's answer: wait. W.md has W2 decide where each hand-over falls, and that is the solver page, not built; and two grills at once would both want the user.

## 2026-12-21 (user, grilled by impl-w2-d): turns and banking are one formula, a switch is a point, one description for every piece

Measured for it, 2026-12-21: `cargo run --release -p minecart_gen --example turns` (the page `screenshots/w2/turns/index.html`; W2.md, "the grill on turns, banking and switches"). All at 20 m/s on 6.5 degrees. Words used with the user: the **pull** is the direction the cart is pressed in a turn; a bank is **balanced** when the pull goes straight into the track's floor; the **pull past the bank** (the code's tilt) is what the player leans against.

- **One formula for a turn's bank.** Asked whether every turn's bank should be "the bank that balances this radius at the speed the line has there, less a set pull left for you to lean against, up to a most", the bank rolling in over the same length as the turn tightens: *"1, but I don't want it to be perfectly balanced. It should have some wiggle room"*.
- **The pull is drawn per turn from a range**, by the seed and the place. Asked whether "wiggle room" meant that: *"1 yes, but why "never zero"?"* "Never zero" was the pane's reading of "not perfectly balanced" and has no other ground: **the range may reach zero**, so a turn now and then is balanced; no turn is balanced by rule. The ends of the range are set by riding.
- **A turn may be banked steeper than a slow cart can stand on** (today's 40 degrees lets a cart brake to 2 m/s in any turn; at 55 degrees and more an unleaned cart falls inward below about 6 to 9 m/s): *"Yes, allow steeper"*. Braking hard inside a steep bank becomes the player's mistake. This undoes SPEC §5.3's reason for `bank_max` 40 ("so a player who brakes into a banked curve is not tipped inward"); how steep is set by riding.
- **A switch is a point; each way out is an ordinary turn by the same formula, flat until the ties part.** While the two tracks share their ties (under 1.6 m apart: 14 m for a wye, 18 m for a turnout at 20 m/s) they are not rolled against each other, so they turn no tighter there than a flat turn allows (71 m at a pull of 30 degrees, the pane's working number): *"Yes, flat until the ties part"*. The rules of the old planner's switch (the 60 m fork piece, the 120 m stub, the 180 m bend-away, the spacing, the cap on open switches) go with that planner. The user had asked to be told if "a single point" oversimplifies: only by that flat start.
- **A split may sit anywhere, in a turn too.** Asked whether every split should be approached by about a second of straight, flat track (the R6 play-test found a lean held from a turn misread as a choice): *"Anywhere, in a turn too"*. The pane's reading, not asked: inside a banked turn both ways carry the trunk's bank while they share ties. The misread lean is a risk to play-test when splits are ridden (OPEN_QUESTIONS).
- **One description for every piece in the link solver**: a stretch of track is where it turns and how tightly, how it falls, and its bank from the formula; an S-bend is two turns, a spiral a turn longer than a full circle. *"Yes, one description"*. The named pieces stay for the old planner until W3 and for set pieces (crests, jumps).
- **A second curves lap sets the dials by feel** (the range of the pull, the most bank, the tightest radius, how fast the bank rolls in): 18 m at a pull of 10 degrees (banked 56); 12 m at pulls of 26 and 10 (banked 48 and 64); 8 m at a pull of 26 (banked 53, 5.1 g); a full turn of 12 m; one switch leg alone (18 m flat and gentle, then a 12 m turn). *"Yes, that lap"*.

## 2026-12-21 (user, after riding the second curves lap): none too hard; the formula should reach adverse banks; a switch is read from its rails

Ridden: `--curves` as built at 1cc7b10 (W2.md, "the second curves lap": turns of 18, 12 and 8 m banked 48 to 64 degrees, pulls of 9 and 25, a switch leg alone). The lap had no captions and the user was not sure of having reached its end.

- **None of it is the limit.** *"none of the turns felt too hard from my run"*. So 8 m, a bank of 64 degrees, a roll of 103 degrees a second and a pull of 25 degrees are all allowed; where the limit is, is not found.
- **The formula should run on to adverse banks, and those are the harder direction:** *"I wonder if your formula includes all the way to adverse (is that the term?) banks going the other way... Those adverse ones would actually be more difficult IMO and might have to be more limited as you go deeper/faster."* As built it stopped at flat; `bank_for` now takes how far the wrong way a bank may roll. That the adverse end narrows with depth and speed is the user's expectation, to be set after the ride. Also noted by the user: *"there's no obstacles yet"* (the lap judges turns alone).
- **The flat start of a switch leg is right:** *"I do see a section of track that is a flat curve and I do think that would be appropriate for a switch"*.
- **A switch is read from its rails.** *"humans can easily "read" the rails of a switch section of track, we see the track splitting ahead just fine... all that's required for us to read it really is the rails themselves, the split at the beginning and the frog at the end always tell us we are looking at a choice ahead"*. So a split needs no stretch of track of its own to be seen; what it needs is its rails in view.
- **Next, on the user's word:** captions on the curves laps as the yard's stations have (*"little subtitles that show which section we're on"*), and *"different adverse options for me to find the limit in that direction"*. Built as the third curves lap (W2.md).

## 2026-12-21 (user, after riding the third curves lap): a pull of 46 degrees is fine; 28 degrees of wrong-way tilt is too much at 20 m/s

Ridden: `--curves` at 1cc7b10 plus the third lap's changes (session `notes/playtest/2026-12-21_15-33-38`, Kinematic mode; W2.md, "the third curves lap": pulls of 34 to 50 degrees, flat or rolled 6 to 28 degrees the wrong way).

- **Only curve 6 was too much** (100 m, rolled 28 degrees the wrong way, pulling 50), flagged on both laps: *"this is the only one that's too intense"*; *"just to double confirm, this one here again. It's just a tiny bit too intense"*. So a pull of 46 degrees with 12 degrees of wrong-way tilt (curve 5) is allowed, and so is a tight banked turn pulling 40 (curve 3).
- **It was the wrong-way tilt, not the lean.** Asked which of the two made curve 6 too intense: *"the wrong way tilt was too extreme for that speed"*. So the wrong-way tilt has a limit of its own, by speed: 12 degrees is fine at 20 m/s, 28 is not, and it tightens as lines get faster (the user's expectation of the ride before). The pane's working numbers until they are ridden again: the most wrong-way tilt 15 degrees at 20 m/s; the most pull 46 degrees.
- **The dials as they stand after three laps, all at 20 m/s:** radius down to 8 m; bank up to 64 degrees; a roll of up to 103 degrees a second; a pull from zero to 46 degrees; wrong-way tilt up to 12 degrees. None of the upper ends but the wrong-way tilt has been found.

## 2026-12-21 (user, with impl-w2-d): no new pieces for small spaces; the hairpin, switchback, oval and spiral are what the solver lays, not kinds of piece

Shown `screenshots/w2/small/index.html` (`examples/small.rs`: a hairpin, a switchback, an oval and a spiral as real pieces at 20 m/s, against the sizes of the hollows), the user closed the question dialog and wrote:

- *"All of the items on the page seem fine, my thoughts are, wouldn't those be naturally created by the planner/link solver given the limitations we've already set? Why do we need, for example, the hairpin? wouldn't it get naturally created in certain situations or is it more helpful to have these premade options?"*
- *"In my mind the pieces and the hollows are one system.. the pieces and the support types that are available inform the rules for the hollows and the hollows informs the track layout... is that still the plan?"*

Agreed (the pane's answer, then *"yes, lets try it"*):

- **No new kinds of piece.** The solver's pieces are the straight, the bend, the grade and the lead. A hairpin is a bend of 180 degrees, a switchback bends left and right with straights between, an oval bends all one way, a spiral is one bend past a full turn. The search may try such a shape as one move.
- **Turns of 8 m in the solver**, tried on the user's word (ridden on the second curves lap).
- **Pieces, supports and hollows are one system** and that is still the plan. Today only "the hollows shape the track" is built; supports do not yet limit a link, and the hollows' sizes change only by hand, after a measurement.
- A slow stretch before a tight turn was not decided (the dialog was closed); it waits for W2p.

## 2026-12-21 (user, to impl-w2-d, on the list of requirements): which are requirements, which goals, which suggestions

The user asked for the world's requirements as a list (*"I want to make sure we have developed a list of requirements for the world at this point. I want to see if I can cull anything from them or add anything to them... Show me the list of requirements, we'll make sure it's exact, and then I'll let you rethink any part of the world you want, you could even use as many panes as you want and think as long and deep as you want about it."*), was shown 36 numbered items (`notes/rounds/W-requirements.md`, commit 31f8df7) and answered by number. **Anything not named stays a requirement**: *"if I didn't explicitly mention a number, then yes we keep it as a requirement."* The user has not yet been through the list's "not decided" and "pull against each other" parts: *"G is hard to read with the numbers."*

- **3, the start**: *"by "one fixed start" what I mean is actually want the tracks to have infinite starting points at the top of the world, but the playable cart to always start on the same one (for now)."*
- **4, the look**: *"a bit vague, I can compromise on the look, but we'd have to grill through it."*
- **7, one formula for the hollows and the sited caverns**: *"not a requirement, more a suggestion I brought up to solve a problem."*
- **9 and 10, tame hollows sized to the supports**: *"not hard requirements, more suggestions to help guide us to the other goals."* And: *"if the highest track is 16m off the ground, then why is the highest cavern also 16m?"* (The pane's answer: the cap comes from the tame rule, that a track may pass at any height without looking, so a track under the roof must still reach the floor; it uses only the trestle's and the bracket's reach.)
- **11, small caves and big hollows**: *"I would love for tracks to naturally travel through small caves. This goes back to the "shared formula" (smarter track vs hollows shaped for the track)... so maybe small caves are mostly just made for tracks."* And: *"big hollows being followed is not a requirement."*
- **C, the supports**: *"I love all this, but I don't know that we're taking advantage of all this, maybe the track needs to be able to cut its own ledges and shelves into the rock, the track could also come with rock piers. and I have no restriction on the helix core other than it follows the normal trestle rules. we can have a short amount of helix core as long as it meets the height reqirements of a trestle... I also think we could raise the trestle max to 18 or 20m if it improves the result."* This lifts "no helix core" (2026-12-20) to "a core that keeps to the trestle's rules"; nothing is built and the website is not changed.
- **18, nodes that are not junctions**: *"a suggestion not a requirement."*
- **21, a split every 270 m and as many merges**: *"a goal not requirement."*
- **25, lines meeting in a big sited cavern**: *"not a hard requirement, neither is the existence of the "big sited cavern"... meeting at a big sited cavern is a suggestion to meet the goal of having many lines in view."*
- **26, line starts**: *"probably fine but not a hard requirement, goes back to that same goal I believe."*
- **27, blockages**: *"an extra flexibility allowed after some junctions in my mind, that's why i brought it up."*
- **28 and 29, half a ride in a hollow and the busy layout**: *"goals not requirements."*
- **31, speeds at a merge**: *"yes but emphasis on "like"."*
- **34, the switch**: *"maybe we can allow slight rotation of that flat section (it not being able to bend would still be true though)... only if that helps, and I would want to test the feel of that in a test yard."*
- **35, pieces**: *"yes but if any other ideas come up for pieces let me know."*
- **36, smoothness first**: *"not sure what that means or where that one came from, we can re-discuss."* (It is 2026-12-18's "guard smoothness first": how smoothly the game runs, `notes/rounds/R10.5.md`, "What must not get worse".)

The pane's readings, put to the user in its reply and not yet confirmed: the rock near a track may be shaped for it (a cave made round it, a ledge or shelf cut for it, a rock pier left under it), still from the seed and the place; lines may also begin below the top (26); of 27 the firm half is that no line ends ahead of the player without a choice before it; the switch's shared stretch stays one unbent plane that may be tilted a little as a whole.

## 2026-12-21 (user, to impl-w2-d): the last four open points of the requirements; the first thing to try

Answers to the four points of "Still to decide" in `notes/rounds/W-requirements.md` (commit 9f81b5e), three in talk and one in a dialog.

- **The order, and the first thing to try** (asked what counts as "in a hollow" once a cave can be made for the track; the pane had proposed big hollows first, the track second, the track's own caves last): *"you're right. Bigger caves first, then tracks, and then expand the caves around the tracks ( maybe to purposefully put extra tracks in view.)... that's probably the first thing we should try. The target of just under half becomes more of a choice(we can tune) and less of a goal"*. So how much of a ride is in a hollow is a dial now, not a goal.
- **Height may change freely inside a link** (drops, crests, short climbs, as long as the link as a whole follows its depth's slope and the cart keeps to its speed range): *"yes"*.
- **"A link depends on its two end nodes alone" is the pane's means and may be loosened.** First asked as "a requirement, or my way of making 'any spot is known' true?", the user: *"can you ask again?"*. Asked again in a dialog in plain words (a stretch of track may also look at the other stretches within a fixed distance of it, in a fixed order, so that stretches keep clear of each other, cross on purpose and come into view on purpose, at the cost of more computing on arrival; offered: keep it strict), the user chose **"Yes, loosen it"** and put the requirement in their own words: *"I could travel to a given spot in the game, and it wouldn't matter how I got there or if I teleported (this would be important for something like multiplayer in my mind, two players seeing the same thing without having to sync the world, just their position/speed)"*.
- **"Smoothness is guarded first" is folded into "it runs on ordinary PCs"**: *"yes"*.

The pane's reading of the user's words on multiplayer, not asked: the world must come out the same on two machines, so nothing in it may depend on the order things were built in or on one machine's arithmetic. Multiplayer itself stays a later idea (2026-12-19).

## 2026-12-21 (user, to impl-w2-d): the rethink may use more panes and machines

While the first try of the three layers was being built and measured, the user: *"continue sorry. please feel free to pool as many resources as needed for this, including using other panes and other machines via herdr."* It follows their word of the same day that any part of the world may be rethought (*"you could even use as many panes as you want and think as long and deep as you want about it"*).

- This is the user's word for rule zero for the rethink on paper: `impl-w2-d` may start side panes for parts of it, each in its own worktree, and says which and why when it does.
- The pane's reading, not asked: it covers work on paper for W2 (measuring, drawing, the generation code behind it). It does not cover a change to the game, a release or the website, and what the panes build is a suggestion until the user has seen it on a page (`notes/rounds/W2-rethink.md`).

## 2026-12-22 (user, to impl-w2-d): the helper pane finishes its own job

Both panes stopped at the Fable usage limit at about 23:21 on 2026-12-21, the helper `impl-w2-lattice` with the lattice passing its tests but unmeasured, undrawn and uncommitted. Asked in a dialog how its work should be finished (offered: `impl-w2-d` takes it over and the helper is closed, recommended for the limit's sake; the helper finishes; pause the rethink until the limit resets on 25 December), the user chose **"Let the helper finish"**: the user decides in the helper's own limit dialog how it goes on, and `impl-w2-d` carries on with the caves and waits for the lattice to land.

## 2026-12-22 (user, on the page of the three layers, asked by impl-w2-d): two concerns with the lattice; the caves at about half a ride

Asked whether the world's tracks should be built as the lattice (two tracks can only meet at a junction; a grid from above; 95 % of links the same shape), the user picked none of the options and wrote:

> *"My concern with the grid is that the player isn't traveling in a random direction, always forward or to the side (that's how I'm reading it, correct me if I'm wrong). My other concern is that if tracks are only allowed to cross each other at level crossings, we won't ever get a track going under another track or above another track (this makes the world more busy in a good way)... I like level crossings, but it's not the only type of crossing I want to see."*

- **Not a yes to the lattice yet.** Both concerns are requirements already on the list: 19 (a line heads any way) and 24 (other lines shown on purpose, "over or under" among them). The pane's reading: the lattice stands or falls by whether it can meet both.
- **Over and under crossings are wanted, and seen**, beside level crossings: *"it's not the only type of crossing I want to see"*. As built the lattice has none nearer than 35 m, all inside rock (`notes/rounds/W2-lattice.md`).
- **How much of a ride is out of a mined drift: about half, the page's setting C** (the user's pick; a choice to tune, not a goal: W-requirements, suggestion 28). `GrowParams.system_in` 0.25.

## 2026-12-22 (user, on the pictures of a track over a track, asked by impl-w2-d): the three ways are right; rock carries one level, then timber; rock is no bridge

Shown `screenshots/w2/rethink.html`, "A track over a track" (a spiral round a shaft, a lap round a pit, a flyover in a room; rails only, every pass of a spiral or lap on a ledge of rock), and asked three things.

- **The three ways are what was meant**, with a correction to how spirals and laps are carried: *"yes to all 3 but for spirals and laps, they might be too cut and dry, we should be seeing the supports "get creative", instead of everything just being cut into rock. I think you are on the right track I just want to make sure you're seeing the same thing I am"*.
- **Every spiral and lap the network has room for** (offered: every one; about half; decide by riding). On six rides of 4 km that is one every 1.1 km and 2.4 splits a km. (A choice to tune.)
- **Rock carries one level; the next is timber; rock is never a bridge.** Asked whether a lap that crosses its own pit on a bar of rock reads as a natural bridge or a mistake: *"Nice, this is what I was talking about in my first answer. It's not that it's a mistake (at least not all the time entirely. A track shouldn't lap itself on a rock shelf. The turn could get tighter and find supports on the wall instead of "cutting into rock".. basically we can cut into (or add) rock to build train supports, but we can't do that repeatedly on multiple levels, we have to switch to a different type of support... it reads well doing the first lap, but the second lap I'm wondering how all this rock is holding up all the track... so I think you're asking can rocks be a bridge, and I guess I'm actually saying "no, but they can and should be other supports that we cut, like ledges and half shelfs...""*
  - Requirement (their "shouldn't", "can't", "have to", "no"): rock cut or added for a track (a ledge, a half shelf) may carry it, but not level over level; where a track passes over itself the other level is on another kind of support. Rock does not span open air under a track.
  - Suggestion (their "could"): a spiral's turn may tighten so that the next lap stands off the wall and is carried from it.
  - It joins the user's words of 2026-12-20, which stand: *"the supports (wall supports, bridges, trestles) should all be able to transition to/from one another to create a more natural feel of just grabbing onto whatever is available, and I think the helix is just another track piece that would follow this rule"*.
  - The pane's reading, to be confirmed with a drawing before anything is built: the first lap on a ledge cut into the shaft's wall; the next lap tighter, 3 to 6.5 m off the wall, on brackets or a timber shelf; laps under that on trestles from the shaft's floor (or a stacked trestle, three levels at most); the lowest on the floor. What `impl-w2-d` built this morning (every pass on a ledge of kept rock, a bar of kept rock under a track that crosses a cave) does not meet it.

## 2026-12-22 (user, to impl-w2-d): a second model reviews the pane's decisions

*"what if I told you I'd like you to run every decision you make to another claude pane running Opus 5.6... the tokens are essentially free right now and I'm wondering if using a different, newer model can help you review your ideas and refine them more?"*

- Taken as the user's word for one reviewer pane (rule zero): **`review-w2`**, Opus 5.6, worktree `X:\Games\minecart-review-w2`, spawned by `impl-w2-d` the same hour. It reviews and builds nothing; its log is `notes/rounds/W2-review.md`.
- What `impl-w2-d` sends it (the pane's reading of "every decision"; the user may widen or narrow it): every rule about the world and every dial before it is built on; every question before it goes to the user; every job before it goes to the helper pane; every commit's diff. Not sent: the small choices inside a design already reviewed.
- The user, the same hour: *"i set opus to effort max ultracode on. it's a new model that came out literally yesterday."* So the reviewer is the newer model, at the highest effort, and may fan out agents of its own (ultracode); its limit is Opus's, not the Fable limit the two building panes share. (`impl-w2-d` had first written here that Opus 5.6 was not a newer model: wrong, from what it knew of the models before that release.)
- Each item is sent as the problem and the evidence, and the reviewer is asked for its own answer before it weighs the pane's, so that its view is not led by the pane's reasoning.
- Whether this becomes the way every round is worked is not decided (asked once it has been seen to help).

## 2026-12-22 (user, to impl-w2-d): other machines may be used; zeus's repo as a place to run

- The user: *"Are we reaching the limit of resources on this PC? Everything is running slowly and you've been at it a while. I wonder if pooling the resources on other PCs like zeus would help. I can actually turn on and connect even more computers if needed. Also did the PC go to sleep. if so we should prevent that."*
- Measured by `impl-w2-d` the same hour: the PC had not slept (sleep and hibernate on mains were already set to never); its processor was at 100 %, mostly from the pane's own runs side by side. Since then: one heavy run at a time on Gaia, and the long counts go to zeus.
- The user: *"Feel free to open up a claude in the repo on zeus and run an opus there or just run other processes there... install rust or other tools if needed as well. being a git repo that's not used for anything (except as a backup), you can use that like an additional worktree."*
- Taken as (the pane's reading): leave to install tools and run programs on zeus, standing for this round. Done: Rust for the user `carsen` there (rustup, in the home folder), a working clone `~/minecart-run` beside the backup repo (the backup itself is touched only by ordinary pushes) and a second worktree `~/minecart-base`. No second Claude was started there: more machines do not lift the usage limit, which is what stops the panes. To remove all of it, on zeus: `rm -rf ~/.cargo ~/.rustup ~/minecart-run ~/minecart-base ~/minecart-run-setup.log`.
- A finding that came of it, for W3: Windows and Linux do not build exactly the same world today. They differ from about the twelfth digit, and now and then that flips a choice (which support holds a stretch); each machine agrees with itself. The requirement that a spot is known from the seed and the place ("two players seeing the same thing") needs one maths library on every machine and a test that compares the two. Parked in OPEN_QUESTIONS.

## 2026-12-23 (impl-w2-d's own choices under the user's mandate for the rethink, each reviewed by review-w2; not the user's decisions, and theirs to overrule)

Written here so that they are found beside the user's decisions they follow from. The story and the numbers are in `notes/rounds/W2-rethink.md`, findings 15 to 22.

- **Rock carries a track at one level; no rock is kept across a well.** From the user's "we can cut into (or add) rock to build train supports, but we can't do that repeatedly on multiple levels" and "can rocks be a bridge ... no". Kept rock under a track goes straight down like a bank and is given up where another pass or another track's cave lies 3 m or more under it. Where it still fails is counted (finding 22: about 5 % of the length of spirals and loops, a thin wall under 3 % of the track held from a wall).
- **A junction stands on rock (suggestion, a stand-in until W2j designs junction timber).** Nothing in the catalogue carries two tracks side by side. So: no cave, room or well of a track that is not one of the junction's own lines opens the rock under its lines where they run side by side (the standing, as deep as two thirds of the way to the junction below); and rock is added under a junction only where its own lines would otherwise be held by nothing (the landing: 380 of 4,509 junctions counted, about 1 in 12).
- **A track's own cave leaves it a floor or a wall in reach.** No chasm under a line in a junction's room, near a hollow of the first layer or on a steeply banked bend; a chasm no wider than keeps a wall within 4.5 m.
- **Two lines that pass one over the other within 40 m keep the open shaft between them** (the user's "a track going under another track or above another track"), at 3 such places in 100. A rule of mine against it (it left one stretch of 16 m unheld) took every such view out of the world; review-w2 caught it the same night and it is gone. A stretch nothing holds is to be mended by the supports or by the shaft's shape, not by closing the view.
- **The supports are chosen by one search along each open stretch**, by the least timber with a cost for every hand-over; among a family's members the seed draws, with odds by their timber. A long bridge has struts wherever the rock takes them (the user's "second bridge is better", "should have the bottom struts"). A bridge's end on the ground bears on rock, seated back up to 3 m from a bank that runs askew.
- **Flyovers come as often as level crossings** (the dials `lfly` and `lcross` both at 0.3; counted, each is about 1 in 8 of the places where four lines meet, and a ride meets one of each every 2 to 3.5 km). From the user's "I like level crossings, but it's not the only type of crossing I want to see"; how often is right is for riding in W3.
- **"A truss only where the floor is too deep for a trestle" (offered 20 December) is not asked again.** On 70 km of real track it changes 8 places (review-w2). The question that changes the world is long trestles through halls or bridges between towers, asked 23 December.
- **A count is made from the top of the world as well as from deep down.** Every count before 23 December began 350 m down, by a constant in the tool (review-w2); the first 4 km of a ride differ (more views between lines, more stretches nothing holds), so a page for the user gives both.
- **The world is frozen while a page's counts run.** Mends found meanwhile are listed as not right yet and built after the user's answers, then one recount, so that every figure and picture on a page is of one build.

## 2026-12-23 (user, on the page of the rethink, asked by impl-w2-d): both spiral shapes; long trestles through wide halls; the network not decided

Three questions in one dialog, with the page `screenshots/w2/rethink.html`. The user did not say which kind each answer is (requirement, goal or suggestion); both answers below are choices between offered options.

- **A track circling down a shaft: both shapes.** Asked: every lap the same size (A, as the network's spirals are now, each lap right under the one above on timber arms), each lap tighter than the one above (B, the user's idea of 22 December), or both. Answer: "Both (Recommended)": B where a spiral goes round two and a half times at the most, A where it goes round more.
- **A hall too wide for one bridge: long trestles, as now.** Answer: "Long trestles, as now (Recommended)". The option said that this carries the user's cut of 20 December (the braced bridge ends at 36 m) to halls wider than one bridge, that it uses more timber than "least timber" would, and to say so if the pane read it wrong. Bridges between towers are not built.
- **The network (the lattice): not decided.** Asked whether the world's tracks should be built on it, as it stands or with its junctions moved and turned, and told what a yes gives up (a choice about every 390 m; fewer lines in view than layout C's sketch; 2 to 3 % of a ride in the approved hollows against 21 % in C as real track). The user's answer, in full: "Reading this I'm not sure what you spent the last couple days (and all my tokens) working on.  I guess you're meeting all my requirements but I don't understand what changed since I looked at "C"." That is neither a yes nor a no.
  - What the pane takes from it (the pane's reading, not the user's words): the page and the question never said in one place what layout C was (a sketch, not track), why it could not be kept, and what was built in its place; and three panes working for two days is a cost the user feels. The pane answers that in plain words, tells `impl-w2-lattice` and `review-w2` to hold, and builds nothing more on the network until the user has said go, change or stop.

## 2026-12-23 (user, to impl-w2-d, after the plain account of what changed since layout C): time in the big hollows is a hard requirement; a choice every 390 m is fine; tracks may cross where the crossing is a proper one; busy is a goal that was not chased

The user's message, in full: "the opus pane has a table with three items in it.  Tracks running through each other,  time in the big hollows, and a choice of track.  Choice of track is probably fine at that number..  Tracks running through each other is perfectly fine if they make the appropriate crossing (level or otherwise)... I wonder if instead of trying to calibrate these crossings, you tried to remove them instead.  It's not that that's totally bad, I just want to understand the decisions you made, why, etc.  Time in the big hollows is way outside what my goal or requirement would be.  I think at least 1/4 to 1/2 of the time you should be in a big hollows (that can be a hard requirement).  The part I'm confused about is what did we actually try?  It seemed like we were going to try making tracks first, and hollows second, so that we could literally just pick the % of time you're in a hollow, but now that number is 2.5% which I have to admit is quite disappointing.  I'm also confused why we didn't deliberately put (some?) junctions inside hollows... this solves the problem of making hollows feel busy.  The world feeling busy isn't really a requirement so much as a goal, but it didn't seem like you chased that goal. Can we list all of our requirements now?"

- **Requirement ("that can be a hard requirement"): at least a quarter to a half of a ride's time is in the big hollows.** On the lattice it is 2.5 %. Open, and asked: what counts as a big hollow (one of the first layer's approved hollows, or any big open space however it was made).
- **A choice of way about every 390 m is "probably fine at that number".** The goal of a split about every 270 m is relaxed to that.
- **Two tracks may meet away from a junction if they make "the appropriate crossing (level or otherwise)".** Keeping every two tracks apart is not asked. The user wants the reasons for the lattice's choice (remove the crossings instead of making them proper), not a reversal: "It's not that that's totally bad, I just want to understand the decisions you made, why, etc."
- **The world feeling busy is a goal, not a requirement**, and "it didn't seem like you chased that goal". Putting (some) junctions inside hollows on purpose is the user's means to it, raised again: "this solves the problem of making hollows feel busy".
- **The user's picture of the plan:** "making tracks first, and hollows second, so that we could literally just pick the % of time you're in a hollow". The record of 2026-12-21 has: the big hollows first, the tracks second (which may look at them), caves grown round the tracks third. What was built: the tracks do not look at the hollows, and the share that can be picked is the third step's (53 to 57 % of a ride out of a mined drift), which the pane reported beside, and at times as if it were, the hollows' share.
- **The list of requirements is asked for again.** `notes/rounds/W-requirements.md` is brought up to date the same day; the pane's account of what was tried and why is `notes/rounds/W2-rethink.md`, finding 24.

## 2026-12-23 (user, to impl-w2-d, going through the list of requirements): several items change kind; rock under a track goes down a trestle's height; no special rules for spirals; the size of a hollow is not to be set by numbers of its own

The user's message, in full: "f is a suggestion.  h is an idea, not a requirement or suggestion... it's a distraction from the main requirements.  m is also a suggestion we can drop from the hard requirements.  o is a requirement, but I want to keep in mind that we can always make more support types or adapt the supports in various ways to allow tracks to come closer together.  s.  to put this in another way, the map should not be directional, it shouldn't have a "current" like a river.Spahgetti comes to mind. V.  also switchback. W seems like more V haha, though the difference with W is there's no choice.  x is more of a goal, because I can't personally quantify it.  if you have a good way to quantify let me know.  38 is an idea not really requirement, more an idea to increase busyness/spahgettiness, as opposed to culling areas that might cross. ag a suggestion.  ai.. what is this requiring? ac. goes with x, how do I quantify this? - Rock carries a track at one level only, what this means to me is rock must go a certain level below track if rock is being used as support, I would say a good number for that is roughly the same as the max trestle height.  along a spiral, the supports getting creative just means we need to not make special rules for spirals, they should follow all the other support rules and if the other support rules aren't enough we can come up with more.  You definitely got creative in the pictures im seeing on the site with the spirals/laps and I like that.  What I think I need to understand is what formula you used at a high level to create the pictures I'm seeing on the site.  What concerns me is when you say there's only 2.5% of a ride in a hollow and you can't see other lines while you ride... I'm going off your description though... I want to know, are you generating tracks first and then hollows around it.  big hollows first?  You ask what parameters should be used to define a big hollow, I don't want to pick parameters/requirements for that, I want all the other requirements to dictate the size of the hollows... so lets chat about what you've tried"

**How the letters were read (the pane's reading).** The terminal showed the list's numbers as letters (1 as a, ... 26 as z, 27 as aa, ... 35 as ai). Read by that key every remark fits its item; the pane restated each in words to the user the same day.

- **Now suggestions, no longer requirements:** the hollows continuous and labyrinth-like (f, 6); the least timber where several supports fit (m, 13); a bank steeper than a slow cart can stand on (ag, 33).
- **An idea, "a distraction from the main requirements":** the amount of hollow changing slowly by region (h, 8).
- **A requirement, with a freedom:** no timber in any track's way (o, 15): "we can always make more support types or adapt the supports in various ways to allow tracks to come closer together".
- **A line heads any way (s, 19), in new words:** "the map should not be directional, it shouldn't have a "current" like a river. Spahgetti comes to mind."
- **Switch shapes (v, 22): "also switchback".** Level crossings (w, 23) are like more of those shapes, "though the difference with W is there's no choice". What the user means by a switchback as a switch is asked.
- **Goals, because the user cannot put a number on them:** other lines shown on purpose (x, 24) and the busy world (ac, 29), which go together. The user asks the pane for a way to count them.
- **An idea:** a proper crossing where two tracks would meet (38), "to increase busyness/spahgettiness, as opposed to culling areas that might cross".
- **The pieces (ai, 35): "what is this requiring?"** Nothing of the world; it comes off the list unless the user says otherwise.
- **Requirement: rock that carries a track goes on down below it about as far as the tallest trestle is high** (16 m as built). This is what "rock carries a track at one level only" means to the user.
- **Requirement: no special rules for spirals.** They follow the other support rules, "and if the other support rules aren't enough we can come up with more".
- **The pictures of spirals and loops on the page are liked:** "You definitely got creative ... and I like that."
- **The size of a hollow is not to be set by numbers of its own:** "I want all the other requirements to dictate the size of the hollows".
- **Asked of the pane:** the formula behind the pictures at a high level; whether tracks or big hollows are generated first; and a talk about what was tried. The user's worry about "only 2.5% of a ride in a hollow and you can't see other lines while you ride" comes from the pane's description ("I'm going off your description though"): the pane had given the share in the hollows made before the tracks, not the share of a ride in open space (53 to 57 %), and another line is in sight at about 4 places in 10.

## 2026-12-23 (user, to impl-w2-d, after being told the order and the formula): start with the track and grow big caverns round it that put other tracks in view; a fresh Opus pane is to be given everything and grill the user first

The user's message, in full: "the big hollows being before the track sounds like a dead end of an idea, or it at least needs more work... but I'll let you be the judge of that.  and I was going to say (it sounds like you're in agreement), that growing hollows around the tracks seems to be what's working.  My understanding of the spiral is that's being generated around the track and expands on the original tube shape.  That's the perfect example of what I think (but don't know) that we should do/my next idea for you to consider: the "shaft" is generated around a section of track, but it doesn't behave like a a tube that the track goes through, in my mind the tube (i'm thinking back to when the game was literally a gray tube) has been "grown" into a shaft that contains most of the spiral... I think that's where we're heading...it's a big win because you can look across the shaft and see 'other track'... but would be a bigger win if the track you can see wasn't "your track" (it's track that you're about to go on or have just been on)  The main problem I still see is the world doesn't feel "busy" if it's just one line running through a cave... having the spiral definitely helps it feel more busy, but to a limited extent because almost all the lines that you'd see while you're traveling are lines that you are going to use, there should be some mystery in a line of track coming out of nowhere, you wonder where it came from and/or where it goes.... so the spiral pictures have that baseline level business but I wonder if we can improve that mystery feel by just "growing" the caves more so that they put more lines in view.  A secondary problem that I still worry about but can't confirm is the gridlike feel.. But I would have to see that in person I'd think to know how that felt.  So what I'm building to is basically, should we just start with track and grow "big" caverns around the track that put other tracks in view?  Would this allow us to loosen the track generation rules as well to make it seem less gridlike and more like spaghetti?  When I said switchback I misspoke (yes we can have switchbacks)... I meant "double crossover" ... which is two tracks parralel with switches/level crossing in the middle so that you can change lanes.... it's not so much that I want you to program the exact piece in the game, it's more that I want all types of track(not just the double crossover) to "happen" by any means in the generation. I also wonder if we've left some of the original piece designs out (jump, crest)?  For your "counting busy" stuff... that's all fine, but I don't want you to melt the ocean trying to prove those numbers... I'd rather take a look and judge those for myself I think... I feel like growing the caves out more is going to make this easy for us and I'd rather do a  good job at making good track than try to chase those numbers.  What do you think we should try?  I kinda want to try to use Opus 5.6 max effort ultracode in a new pane... give it all the requirements and ideas and see what ideas it comes up with... have it grill me first.  Do you have more thoughts or do you want to just dive in with that?  We can keep using zeus.  if you think it's worth it for me to cluster up more PCs for you to test on I can, but it'll take at least an hour or two for me to help with that in a productive way haha.  To directly answer your last question, yes the main thing I see is that the hollows aren't shared by other lines, the secondary problem I worry about is the grid/honeycomb."

What it settles and what it asks (the pane's reading; none of it was given a kind by the user):

- **The big hollows made before the tracks:** "a dead end of an idea, or it at least needs more work... but I'll let you be the judge of that". The pane's judgement is asked.
- **Growing hollows round the tracks "seems to be what's working".**
- **The idea to consider:** a hollow is grown round a section of track and holds it, as a spiral's shaft does; it is not a tube the track runs through. Proposed as the way on: "should we just start with track and grow "big" caverns around the track that put other tracks in view? Would this allow us to loosen the track generation rules as well to make it seem less gridlike and more like spaghetti?"
- **What is missing, first:** the hollows are not shared by other lines. A world is not busy "if it's just one line running through a cave". Lines seen from a spiral are the rider's own; wanted is **mystery**: "a line of track coming out of nowhere, you wonder where it came from and/or where it goes".
- **What is missing, second:** the grid or honeycomb feel, which the user cannot confirm without seeing it "in person".
- **Switch shapes, corrected:** not the switchback (switchbacks may exist) but the **double crossover**: "two tracks parralel with switches/level crossing in the middle so that you can change lanes". Not a piece to be programmed as such: "I want all types of track(not just the double crossover) to "happen" by any means in the generation."
- **Asked:** whether original piece designs (jump, crest) have been left out. Looked up the same day: the game's planner lays them today (`track/planner.rs`: Jump, Crest, Drop, SBend, Helix, Arc, BankedSweeper, AdverseBank); the paper network lays only straight, bend, grade and the switch's lead (`link.rs`, `lattice.rs`). Left out, and not by any decision: height changing freely inside a link was allowed on 2026-12-21 and never built.
- **Counting "busy":** "I don't want you to melt the ocean trying to prove those numbers... I'd rather take a look and judge those for myself"; "I'd rather do a good job at making good track than try to chase those numbers."
- **A new pane, on the user's word:** Opus 5.6, max effort, ultracode, "give it all the requirements and ideas and see what ideas it comes up with... have it grill me first".
- **Machines:** zeus may still be used; more PCs could be clustered in an hour or two if the pane thinks it worth it.

## 2026-12-23 (impl-w2-d, corrections to its own records of the day, found by the critic of the hand-off's sweep)

Not decisions of the user's; the record set right. The sweep is `notes/rounds/W2-handoff-sweep.md`.

- **Jumps and crests were not left out "without a decision"** (the entry above, and what the pane first wrote in W-requirements.md). It was decided that they stay: the named pieces stay "for set pieces (crests, jumps)" (2026-12-21, "One description for every piece"); a link's "curves, crests and gaps are sized for the range" (2026-12-20, "A design speed by depth"); height may change freely inside a link, "yes" (2026-12-21). The paper network fell short of those decisions: its links hold one steady slope and it lays no jump, crest, drop or climb.
- **"A little over half of a ride is in an open hollow"** (the pane to the user, 2026-12-23) overstated it. 53 to 57 % of a ride is out of a mined drift; most of that is a passage 7 to 15 m across. Of all track, 41 / 38 % near the top and 23 / 18 % at 500 to 650 m down lies in a space 18 m or more wide or tall; an opening shared with a line that is not the rider's own comes 1.2 times a km near the top and 0.1 deeper. Corrected to the user the same day.
- **"36 % of a ride in a hollow" for layout C's sketch** was bought with last turns of 8 m; with honest turns the sketch gave 30.1 % (W2.md, "how wide a curve is"). The fall the pane told as 36, 21, 2.5 is 30, 21, 2.5.
- **Two of the user's "words" in W-requirements.md were option labels the pane wrote and the user picked** ("Every one there is room for", "About half, setting C"); marked as picks there now.
- **"The user chose the order: big hollows first"** read as standing. The pane proposed that order and the user agreed on 2026-12-21; on 2026-12-23 the user doubted it. The order is open.
- **Track first is the user's proposal and question, with the judgement left to the pane**, not a decision. The pane's judgement, given to the user the same day: yes; it is in `notes/rounds/W2-handoff.md`.

## 2026-12-23 (user, to impl-w2-d, while the hand-off was being written): the two side panes are closed

The user: "should we close the other two panes or do you want to keep them?" The pane's answer was to close them: all of `impl-w2-lattice`'s and `review-w2`'s work is on main, their stories are `notes/rounds/W2-lattice.md` and `notes/rounds/W2-review.md`, and a fresh pane takes the thinking on. Closed with `scripts\close-pane.ps1 -Agent` (worktrees and branches removed). Kept: the branch `impl-w2-lattice-turnouts` (junction styles, not on main) and the lattice pane's untracked pictures, copied to `screenshots/w2/from-impl-w2-lattice` first. `impl-w2-d` stays open until the user says otherwise.

## 2026-12-23 (user, to impl-w2-e, while its ideas were being gathered): one timber set over several tracks side by side, with crossovers and obstacles in those stretches (an idea)

The user: "idea for later (or now if it helps), multiple track segments in parralel could have the timbered frames (a set) cover them all at once (instead of just one track at a time)... we can also have these sections have lots of crossover type choices with lots of obstacles."

- **Kind: an idea**, in the user's own framing ("for later (or now if it helps)").
- **How it fits what is already decided (the pane's reading):** it is the double crossover of the same day given a place to happen; an obstacle in a lane behind a crossover is the "blockage behind a junction" that is allowed; and it puts another line beside the rider in solid rock, where a drift alone shows nothing. Nothing in the supports' catalogue covers or carries two tracks side by side yet: this asks for the first that does.
- **Sizes (worked out, not ridden):** a cart's space is 2.5 m wide, so tracks 3 m apart; with no single timber over 12 m, one beam of about 9 m covers three. A change of lane takes about 30 to 36 m at 15 to 20 m/s, a little under 2 seconds.

## 2026-12-23 (user, to impl-w2-e, answering "picture a minute of riding in the finished mine"): a crazy mine, half roller coaster, dug by crews; the ride in the user's words

Asked in plain text: *"picture a minute of riding in the finished mine, about a kilometre. What goes past you, roughly in order? And what could be missing without you minding?"* The user's message (the words in square brackets are the pane's): "I like your ideas and your way of thinking with crews.  In my mind this is a crazy mine where random tracks were built in ways that don't always make sense, but sometimes also being arranged in sensible ways.  Almost like some hybrid between a roller coaster and a mine.  As for my minute long ride, I would say it goes through a section [of several tracks side by side under one timber set, with many crossover choices and obstacles, as described in the entry above] (easier or harder depending on the depth)...it might also go through a solo timbered section for a bit... and for a bit I would come into a more open cave where I see other tracks above me that I didn't come from, or tracks below me that I don't see a way to (the mystery).. I might cross over or under those other tracks or pass under tracks I've already been on... at some point I might go from one larger cavern to another using a small, non man made cave system...the whole ride I'm encountering occasional or sporatic obstacles, jumps, sharp turns, decision points, an occasional level crossing... the tracks should vary in different areas of the mine, spaghetti is found more in large caverns but other sections might have more parrelel track and manmade tunnels... not that large caverns can't also have parralel track.  At this point my ride is probably more like 2 or 3 mins, I'll leave that up to you, I just wanted to cover everything... anything I left out or that I can add more color to?"

How the pane reads it (none of it was given a kind by the user):

- **The crews are liked as a way of thinking**: lines laid in shifts, each crew seeing what the earlier ones dug, the rock opening where lines gather (`notes/rounds/W2-third-look.md`). Not a go to build.
- **The side-by-side stretch of the same day is wanted now**, as a regular part of a ride.
- **Its difficulty goes by depth**: "easier or harder depending on the depth". The pane takes it for all obstacles (told to the user, no answer yet). It bears on the open question "difficulty by depth in place of distance ridden".
- **Areas of the mine differ in the kind of track**: spaghetti more in the big caverns; more side-by-side track and man-made tunnels elsewhere; side-by-side track in caverns too. This is not the amount of hollow by region, which the user called "a distraction" the same day: it is the kind of track that changes.
- **The mystery, made exact**: tracks above that the rider did not come from, tracks below with no way to them in sight.
- **From one big cavern to another through a small natural cave**, as well as through timbered drifts.
- **All through the ride**: obstacles, jumps, sharp turns, choices, now and then a level crossing.

## 2026-12-23 (user, to impl-w2-e, first dialog of the grill): drops, odd tracks, other carts, what depth does

Asked after the user's ride (the entry above), with three drops drawn to scale on `screenshots/w2e/index.html`. Two answers are option labels the pane wrote and the user picked; the user's own words are in quotation marks.

- **Drops: plunges of about 25 m now and then** (picked: "Plunges of about 25 m"), small drops and humps as well. What was told with it: in a line of 370 m at 350 m down the cart goes from 19 to 25 m/s, about 250 m then runs nearly flat to pay the height back, and it reaches the next switch at 16 m/s (worked out with the game's speed model, not ridden). Not picked: only small ones (11 m), and today's biggest (45 m, after which the line has to climb).
- **Every line works, however odd its route** (picked: "Every line works, however odd"). The nonsense of a crazy mine is in where a line goes, not in broken track; a line may be blocked, but only after a switch. No relics that nobody can ride. This keeps the requirement of 2026-12-19 that every line is functional.
- **Other carts, and they can hit you:** "Yes I'd like other carts, possibly even piloted by other players, and yes to collision as well...  But I don't know the details yet." Not for this round. What it asks of the world (the pane's reading): a crossing and a merge must be seen in time, and any spot the same for every player, which is already the first requirement.
- **The same mix of places at every depth, only harder** (picked: "Same mix, only harder"), with the user's note: "1, but the spaghetti can get more intense." So: caverns, side-by-side tunnels and single tunnels from the first minute on; deeper, tighter and more blocked; the tangle in the caverns may grow with depth.

## 2026-12-23 (user, to impl-w2-e, unasked, while the critics' findings were read): plunges as steep as today's game, or steeper

"I'm rethinking my plunges answer, I think we should allow the plunges to be as steep (if not steeper) than they are in the game today already."

- **It replaces the pick of the first dialog** ("Plunges of about 25 m"): what is allowed is now a steepness, at least today's. A permission, not a wish for every plunge to be that steep.
- **What today's are** (looked up): a drop tips 10 to 26 degrees below the slope it starts from (`track/planner.rs`, `Piece::Drop`: 10 to 18 at the start, up to 26 at full difficulty), so about 32 degrees at the steepest on the slope of 350 m down; it falls up to about 45 m.
- **What steeper needs** (worked out with the game's coasting numbers, the cart kept on the rails with 15 % of its weight left at the lip; not ridden): 45 degrees falls about 25 to 28 m in 55 to 60 m of track, hardly more than 32 degrees does; 60 degrees needs about 50 m of fall even with a slow lip (13 m/s after 160 m of nearly level track), 80 m without one.
- **Open:** how steep at most, and how the height is paid back (level track before the lip, flatter track after the foot, or a line that is simply a short way down, which would bend "steepness comes from depth alone" for that line). To be asked with a drawing.

## 2026-12-23 (user, to impl-w2-e, after watching the films on the page): the vibe is right; the lanes are right; all three plunges are fine

They watched two rides through a generated test mine (throwaway program: bare bends and straights, crude rock), three side-by-side stretches laid by hand, and one plunge at 32, 45 and 60 degrees.

- **The generated mine:** "they "look" awful, but I think you know that (like the way the switches meet, the rock, etc)... I assume that's not the point. The vibe and the mystery and the spaghetti and the busyness... it's all there and it's perfect". So the test mine's character is the yardstick for whatever is built: how the tracks lie, how many there are, how strangers' lines cross above and below, how much it winds. Its look is not.
- **Side by side:** the hallway with parallel track "looks perfect", "the look there and the vibe there are perfect". The obstacles in it were only for testing and are gone, with the films of it.
- **Plunges:** "All three heights of plunges are fine as well". So 32, 45 and 60 degrees are all allowed. How the height is paid for is not decided.

## 2026-12-23 (user, to impl-w2-e, second dialog of the third look): not a yes yet; the lanes and plunges first; depth sets the speed, not the steepness

- **Shall the mine from the films be built? Not yet.** "I want to know how you did this before I say yes. But it looks amazing so far." Nothing is built until they have had that account and said yes.
- **If it is built, the first ride:** the lanes and the plunges (32, 45 and 60 degrees) on the test yard, in the game with the real cart and lean. The mine comes after.
- **The rule on steepness changes** (asked what a plunge should cost, given their rule of 2026-12-20): "Can I change my rule from "depth sets how steep the track is" to "depth sets the average predicted speed range with some error"...? We are trying to make a fun game remember haha". It replaces "depth should be the only determiner of track steepness in my eyes" (2026-12-20) and with it requirement 30's band of about 1.5 degrees. Kind: a requirement in the new wording, with the size of the error left open. So a plunge does not have to pay its height back; what has to fit its depth is how fast a cart is expected to go on average.

## 2026-12-23 (user, to impl-w2-e, after the account of how the test mine was made): build it, lanes and plunges first; switches tested for bank and grade; the whole plan updated and on the website

- **Yes to building the mine of the films in the game**, *"start with the lanes and plunges on the test yard"*. Kind: go-ahead for the design "places with crews" (`notes/rounds/W2-third-look.md`), beginning with that step.
- **Switches are to be more generous, and tested:** *"I believe we can make them more generous. they have to be "flat" in the sense that they don't twist or bend/change grade, but I think they can have a (consistent) grade and even a bank. we want to find the maximum bank, and see if there should be a maximum grade."* So "flat" for a switch means: no twist, no change of grade along it. A steady grade and a steady bank are allowed. The most bank is to be found by riding; whether a most grade is needed is to be found out too.
- **Transitions between supports are still to be tested** (*"I believe"*), in the same pane and round or a new one, *"whichever is more efficient"*.
- **Another herdr pane builds this first step:** *"We can use fable high effort."*
- **Before this pane closes:** the whole master plan with all its rounds is looked at and updated, posted on the website, and hand-offs written so that other panes can start.
- **Before any pane is started, the user is asked which model and effort level it gets** (*"that should be a memory for the repo"*). Kind: a rule of the relay.
- **Side-by-side stretches use the game's own obstacles**: *"we have our own obstacles"*, with *"more variation"*. The game has beams, rock spurs, missing rails, full gaps, buffer stops and rockfalls (SPEC section 7.2). Kind: a requirement. A pane that builds these stretches works from the user's description of them (the entry "one timber set over several tracks side by side" and the ride in their words) and from nothing else.
- **New obstacles are wanted, and the user designs them** (the same evening): *"I'd absolutely like to build more cute obstacles like that. I'll direct the creative process on that though, that's what the grilling is for... I just don't want to steal anyone's art"*. So: no pane invents the look of a new obstacle by itself or takes it from someone else's work. The pane that is to build new ones grills the user on them first (what they are, how they look, how you get past them) and draws what the user describes. Until then a stretch uses the obstacles the game has. Kind: a requirement (how it is done) and a wish (more of them).

## 2026-12-23 (impl-w2-e): what was told to the user the same day and not objected to

Not decisions in the user's words; written down because the rounds of `notes/PLAN.md` build on them.

- Everything gets harder with depth, not with how long you have been riding.
- A side-by-side stretch always has a way through that you can see in time.
- Each part of the mine has its own crew with its own habits: one digs straight tunnels side by side, another tangles its lines through the caverns.
- Proposed and not answered: "some error" of the average speed is within 10 percent over any minute. `mine-1` asks.

## 2026-12-23: clicking a picture on the website maximizes it

- The user: clicking a picture does what the maximize button below it does, and the same when maximized (it restores). Clicking no longer goes to the next picture.
- The pointer over the picture is a magnifier (their words: "magnifier cursor"); no hover text.
- They see it before it goes live; built in a worktree.
- Maximized windows (the user): "the edges of the windows xp window can go within just a few pixels of the edge", and "all windows should match when we're done". So every maximized window is 4 px from the top and sides and 4 px above the taskbar; the picture stays whole.

## 2026-12-23 (user, to impl-w2-e, third dialog): the plan is right and goes on the website, two panes start, two old plans go

Asked through the question dialog, with the order of the rounds and the local page to look at.

- **The order of the rounds in `notes/PLAN.md` stands, and plan.txt goes live with the updated features.txt**: the user picked "Yes, post it (Recommended)".
- **`yard-1`: Fable at high effort** (their word earlier that day). **`mine-1` starts beside it, in its own folder: Opus 5.6 at high effort** ("Yes, Opus 5.6, high (Recommended)").
- **"Timbered country" and "sunlit quarries" are dropped** ("Yes, both go (Recommended)"). Timbered tunnels stay: they become the ground of the crews that build that way. This settles DECISIONS 2026-12-18 on the patches over a third of the world.
- **Obstacles, put right:** by *"stand out a bit more"* the user meant that new obstacles should be different from what others have made, not easier to see. `impl-w2-e` had read it the second way and said so to them.

## 2026-12-23 (user, to impl-w2-e, before the two panes started): Opus for every pane, for now

The user asked whether Opus would do for both panes of step 1. The pane recommended Fable for the yard and Opus for the mine's tracks, and Opus for both if the weekly limit runs low. The user: *"honestly lets try opus for everything for now.  Fable has been doing okay but I want to try the new opus and also save tokens.  We'll see how well it handles supports compared to Fable"*.

- **`yard-1` and `mine-1`: Opus 5.6 at high effort.** This replaces Fable for `yard-1` (above).
- **Later panes:** suggest Opus, and still ask for model and effort each time (PROCESS, rule zero). It replaces 2026-12-19, "Fable for basically everything else", for now.
- **Supports are the comparison** (`yard-2`): Opus's beside those Fable built.
- **The two hand-offs were condensed before the start**, on the user's question: *"should any part of the handoffs be condensed  down before we start the new panes?  Seems like they've been reading a while"*. Each has a short "Read now"; everything else is looked up at the step that needs it (PROCESS, "A round").

## 2026-12-23 (user, to impl-yard-1, first dialog of the grill): one placeholder in the lanes, a buffer stop across both rails

Asked what should vary in the lanes' obstacles, and which obstacle may stand in which lane, with the game's own obstacles listed beside it.

- **What varies:** *"just use a buffer stop or a rock or something  simple for  everything for now as a placeholder and we can add more randomized options in another round in the future"*.
- **Which obstacle in which lane:** *"just do one placeholder, like a buffer stop as I mentioned in my last answer.  both rails"*.
- **So, for `yard-1`:** the only thing in the way is a buffer stop that closes a lane, both rails, and it may stand in any of the three. No missing rails, beams, rock spurs, rockfalls or jumps in the lanes this round. It replaces, for this round only, "side-by-side stretches use the game's own obstacles, with more variation" (the same day, above); the variety is a later round's (`obstacles`).
- **What follows from it (the pane's reading):** the only way past is to change lanes, so easy and hard differ in how far apart the closed lanes stand, how early you see them, and whether one or two of the three are closed at once. Never all three: there is always a way through.

## 2026-12-23 (user, to impl-yard-1, second part of the grill): the level crossing with a connecting curve, from the user's own drawing

Asked in plain text what their level crossing with *"side channel routes"* looks like. The user drew two pictures (on their desktop, not in the repo) and picked "Right, and either line may have one (Recommended)" when the pane described them back.

- **A plain level crossing:** two one-way lines run straight through each other at the same height, square to each other in the drawing. No choice for either.
- **With a connecting curve:** the same crossing, and one curve. It leaves your line before the crossing and joins the other line past it, in the direction that line already runs. So you go straight over, or turn off onto the other line.
- **Never against the traffic:** the curve can only bend the way the other line is going. The pane had proposed curves to both sides; that was wrong.
- **Either line may have a curve**, so a crossing has none, one or two.
- **The third ride of `yard-1` gets the one drawn**, seen from the line that has the choice. Two curves wait for `mine-4`.
- **The name:** "side channel" was *"just a term i made up"*, and the user asked for another. "Connecting curve" is the pane's proposal (railways: a chord; a slip where it fits inside a shallow crossing).
- Told to the user: a quarter turn at 71 m radius is about 110 m of track (worked out); lines that cross at a slant make it shorter.

## 2026-12-23 (user, to impl-yard-1, after riding the plunges): all four stay

- *"all four plunges stay"*: 32, 45 and 60 degrees after a slow run-up, and 45 degrees straight in at full speed. So a plunge of 45 degrees does not need a run-up.
- They asked what the slow stretch before a plunge is for (*"to slow me down back to speed?"*). They were told: it brings the cart below its usual speed, so the edge can tip over faster (36 m of lip against 49 at 45 degrees), and you see the drop coming.
- **Then "yes go ahead"** to three things put to them, with the pane's reading of a plain "go" said beforehand: in the mine, 32 and 45 degree plunges come sometimes with a slow run-up and sometimes without, the 60 always with one; the camera on the 60 is fine as it is; 60 degrees is steep enough.

## 2026-12-23 (user, to impl-mine-1, after the first ride): the mine may wind as much as it does, and more in places

They rode `--lap mine1` (one line of the test mine nobody picked, 1,260 degrees a km against about 520 in today's game, plain tunnel). *"it could be a slight more curvy... I would think this would be one variation... it's not bad it's just I think some sections in some places (give me your ideas if you have any) could be more curvy... I know we're also going to have some straight sections that meet other track, right?"*

- **Not too much winding.** No limit on it, and no larger places to calm it.
- **It varies by place:** this line is one variation, some stretches wind more, and there are straight ones where tracks meet. Where and how much: the grill.

## 2026-12-23 (user, to impl-mine-1, first dialog of the grill): each kind of place winds its own way; the kinds 5, 2, 1 and 2 in ten

- **Winding by kind of place** (recommended, taken over riding a twistier line first and over mixing it everywhere): spaghetti caverns about 1,600 degrees a km all the way through, chasms about 900 in long sweeps, shafts one steady spiral, tunnel grounds about 500 with straight track beside other track; all a bit twistier deeper down. The numbers are the pane's aims, anchored on the ridden line (its calmest 300 m about 880, its twistiest about 1,590); a ride may move them.
- **Four short twisty bits, all wanted**, now and then, mostly in the big caverns: a **zigzag** (hairpins stacked down a cave wall), a **knot** (the line over and then under itself), a **slalom** (quick left-rights round pillars of rock), a **corkscrew** (a tight spiral straight after a plunge). Told to the user: none is drawn or built, and they ride each before it stays.
- **The kinds of place, in ten:** 5 spaghetti caverns, 2 chasms, 1 shaft, 2 tunnel grounds, and never two tunnel grounds in a row.

## 2026-12-23 (user, to impl-mine-1, the rest of the grill): forks about every 330 m, speed within 10 percent, climbs, one highlight a place; "Yes, build it"

- **A real fork about every 330 m** of a ride, anywhere, caves and tunnels alike: *"maybe a bit more often than 390 but also anywhere"*. They asked whether that number held dead ends and double crossovers. It holds only forks where both ways lead on; **blocked ways and lane changes come on top**. It replaces "a choice about every 390 m" and the pane's proposal of forks inside the big caves. Told to the user: a goal that is counted and reported, and may fall short.
- **"Some error" of the speed: 10 percent over any minute, 15 in a minute with a plunge.**
- **A line may climb on its momentum now and then**, up to about 8 m, only where even a slow cart makes it over, and it still ends lower than it began.
- **About one highlight a place** (plunge, big spiral, zigzag, knot, slalom, corkscrew, jump), never the same kind twice in a row, more often deeper down: *"1 is fine but I assume this doesn't include obstacles and choices"*. It does not; small drops and humps, two to four a place, come besides.
- **The plan as a whole:** *"Yes, build it"*. The next look is drawings of the four kinds of place without captions, after the count of forks.

## 2026-12-23 (user, to impl-yard-1-b, after riding the bare test of two tracks): it looks perfect

- *"it looks perfect. It could be a tiny more compact if that helps, but it doesn't have to be."* So two tracks side by side, a change of lane of 36 m, the open track left behind and the two tunnels run together stay as they are built, and the three lanes go on from there.
- **Compact is a leave, not a wish** (*"if that helps"*, *"doesn't have to be"*). Whether it means the tracks nearer to each other or a shorter change was not said.
- **Then, from a page of drawings to scale** (`screenshots/yard-1/lanes-set.html`, not in git):
  - **The wide timber set is "C. Double beam"**: two posts, only at the outside, a beam where a tunnel set's beam is, small corner braces, and a second beam on top with blocks between. Recommended was B (long struts); offered too: today's set stretched.
  - **Compact means the tracks 2.7 m apart** (3.0 in the bare test), a change of lane stays 36 m. The beams over three lanes are 9.5 m.

## 2026-12-23 (user, to impl-yard-1-b, after the first ride of the three lanes): the stops nearer the switch, three lanes at most

They rode the easy stretch as far as the closed lane after its third place, twice into a buffer stop; the hard one is not ridden yet.

- **The stops come right after the switch** (note at the first crash): *"not enough warning, it should be like right after the switch"*. They stood 70 m past it (48 on the hard stretch).
- **A red lantern stands on the buffer stop of a closed lane** (recommended; offered too: hung from the timber set over the lane, pale striped boards, only moving the stops). The user was told: every other lamp is warm white, so red always means closed. Asked because a stop 57 m off was only a dark bar in their picture.
- **How close together the closed lanes come:** *"they feel right so far, I don't know if I got very far"*. Asked again after the hard stretch.
- **Three lanes at the most, two are fine too:** *"three lanes the max, 2 lanes is okay as well though"*.
- **In the way later** (for `obstacles`): *"Rocks. TNT. broken track... I can probably think of more as we go."* Later the same day, unasked: *"even better than TNT, a minecart  just filled to the brim with TNT"*. An idea; its look and what it does when hit are for that round's grill.
- **Later, not now:** *"more of an artistic note we don't have to take care of now but I'd like the frogs and other points to be more pointy feeling"* (the places where rails cross or part; OPEN_QUESTIONS).

## 2026-12-23 (user, to impl-mine-1, after the drawings of the four kinds of place): they cannot be told apart; a fork every 390 m will do for now

- Shown eight places without captions, two of each kind, track only, and asked whether they could tell the kinds apart: *"I cannot tell"*. **The kinds have to be made plainer before the generator goes further.** They did not say why; the reasons in `notes/rounds/mine-1.md` are guesses.
- **A real fork about every 390 m is enough for now** (measured, 57 km of rides; they had asked for about 330). 330 stays the aim; it is counted again once lanes and blocked ways are in.
- **The rest of the round goes to `impl-mine-1-b`**, Opus 5.6 at high effort.

## 2026-12-23 (user, to impl-yard-1-b, after riding both stretches of the lanes): the lanes are right

- *"feels right. lets move on."* Asked beforehand: does the red lantern show early enough, and are the closed lanes on the hard stretch too close, too far or right. They rode all ten places of both stretches in one go (session 2026-12-23_21-46-15).
- **So, for the mine:** near the top a place to change over every 100 m with one lane closed; deep down every 60 m with one or two closed; the stops 40 m after the points with a red lantern; three lanes at the most, two are fine.

## 2026-12-23 (user, to impl-yard-1-b, after riding the tilted switches): a switch may be banked up to 25 degrees, and be as steep as 30

Two and a half laps, 50 switches, easy mode only, no crash (session 2026-12-23_22-19-32).

- **At most 25 degrees of bank at a switch, of any kind, for now:** *"I think I'd just set the limit at 25 or so for now, 35 was too much for sure, and the past 30 ones all felt a bit excessive as well."* On the way there: *"10 degrees feels fun"*, *"20 degrees also fun"*, *"30 feels like a tad past the limit"* (to the low side), *"30 feels too much that direction too"* (to the high side), *"30 still too much"* (one to each side).
- **In a banked turn it felt more natural**, and may go to 30 one day: *"I honestly feel better about 30 degrees in that type of switch, it felt more natural"*. Their last word is 25 for all.
- **Slopes of 20 and 30 degrees, and 20 of both, need no limit:** *"the last 3 are all fine"*.
- **Not ridden:** Physical mode; in the simulated rides a full lean to the high side at 20 degrees tips the cart there.
- **Then, by dialog: doing nothing may mean the low side** (*"Yes, the low side pulls"*; from about 10 degrees of bank; offered: always straight on). **The choice locks as it does** (offered: a quarter of a second earlier; a lean remembered for a full second).
- **How a level crossing looks:** *"1 but I think we make the wood ties make an x (from our perspective on the track) right in the middle"*. The "1" is "bare rails and ties": the rails of both tracks run through each other with a small gap at each corner where a wheel passes (offered: planked over; crossed boards on a post beside it). The pane's reading of the X: two long timbers laid corner to corner in the middle square, under the four places where the rails cross; both tracks' own ties stop beside it.

## 2026-12-23 (user, to impl-mine-1-b): why the kinds of place could not be told apart, and the next look is from the cart

- **What was missing**, picked from four: *no cave to see* (bare lines; they expected the hole, the crack or the tunnels the track runs through) and *all the same tangle* (the track itself looks alike everywhere; a shaft or a tunnel ground should be laid out in a completely different way from a cavern). Not picked: too much at once, and that a drawing from outside cannot tell them.
- **The next look is from the cart:** pictures or a short film riding through one place of each kind, with rough rock. Recommended was one large drawing of each kind with its cave drawn in. They were told that it takes the most work before they see anything, and that the track of the four kinds is made more different first.

## 2026-12-23 (user, to impl-mine-1-b, after eight films from the cart without names): the four kinds are told apart, and they like them all

- They named **all eight rightly** (A and G shafts, B and E tunnel grounds, C and F chasms, D and H spaghetti caverns): *"I like them all"*. So a shaft's track keeps to its wall, a chasm's to its two walls or straight over, and the middle stays empty.
- They asked whether a line comes back to a place it has left, lower down, or is done with it for good. As built: for good, because every door leads to a lower place; inside one place a line does leave the open cave and come back to it lower. **Not enough by itself**, see the next line.
- **Now and then the cart comes back to a place it has left, lower down**: *"was hoping for the rare chance to at least have that second option"*. The second option as put to them: leave a cavern, ride through a tunnel ground or a chasm, and come out into that same cavern near its floor, with the old track high above; a now-and-then surprise, not the rule. They were told it is a real change to how places connect, and that the cavern must be much taller or the ride in between short. **How:** one extra-tall cave made of two places on top of each other, so that the way places connect does not change: *"your idea sounds good enough"*. How often it comes was not asked; the count is in `notes/rounds/mine-1.md`, "The tall cave".

## 2026-12-23 (user, to impl-yard-1-b, after riding the level crossings): crossings at every angle, the curve a tad tighter, plain ties in the middle

- **The X goes:** *"I didn't think about this but they clip.. we should come up with another idea, maybe your original idea"*. Back to the first idea: the ties of your track run on, the other track's stop beside it.
- **Any angle, never only square:** *"I think square doesn't have to be a requirement (it never was)...I'd like all kinds of level crossings at different angles ideally, I never wanted it to occur at only one angle, I want it t obe variable."* It overrules the pane's reading of the drawing ("square to each other").
- **The connecting curve a bit tighter:** *"I also think we can afford the curve being a tad tighter at the same time."* Asked because of their note at the switch, *"does the spacing need to be this big?"*: 74 m from the points to the crossing. The pane takes 60 m of radius instead of 71.

## 2026-12-23 (user, to impl-mine-1-b, after riding the four twisty bits): all four stay

- *"all four stay.. everything here felt great."* The slalom, the zigzag, the knot and the corkscrew, as ridden on `--lap twists` (sizes in `notes/rounds/mine-1.md`, "The four twisty bits"). Nothing was asked to be tighter, longer or shorter.
- They were told that it was plain tunnel, so they judged the feel, not the look: the pillars, the cave wall and the crossing you can see come with the digging.

## 2026-12-23 (user, to impl-yard-1-b, after two laps of the crossings at every angle): all fine; whose ties run on is up to the seed and the place

- **The angles:** *"these are all fine.  the tightest ones are nice."* 35 to 125 degrees without a choice, 40 to 90 with a connecting curve of 60 m radius. (Easy mode only.)
- **The ties in the middle:** *"this seems fine but it shouldn't be based on the direction I'm going it should be random"*, and asked what that meant: *"I was just talking about the ties.  I want them to be one direction or the other based on the seed/location"*. Until then the ties of the line the cart was on always ran on. The rails stay as they were.

## 2026-12-23 (user, to impl-yard-1-b): `yard-1` is done; `yard-2` starts for the night

- **The round is done**: asked whether it is, and whether to finish the notes and close the pane, *"yes what is next?"*.
- **`yard-2` starts now:** *"Opus 5.6 high effort.  Have Fable review it on medium effort when done in another pane. I'll review in the morning I'm going to sleep."* How it runs without them: `notes/rounds/yard-2.md` (the pane's reading, not asked back).
- **The website's plan.txt**: plunges, lanes and switches move to DONE, with level crossings added.

## 2026-12-24 (user, to impl-yard-2, after riding the supports that hand over): they all look great

- *"I left one note.. they all look great."* The pane's reading: every change stays, with the look that is built (`notes/rounds/yard-2.md`, "Chosen for the user"). Where the lap shows two ways side by side (cross timbers down a plunge, sets in a steep tunnel) both please, so what is built stays: cross timbers level, sets square to the track.
- **The note**, on the ledge that narrows to brackets: *"Timbers/rails Clipping through dirt/rock"*. A fault, mended the same morning: the ledge's steps climbed over the ties.
- **`yard-2` is done:** *"yeah this round can be done.  Retro?"*

## 2026-12-24 (user, to impl-yard-2): the retro's six changes, and a list of jobs for two days

- **The retro:** *"would love to do all 6."* `notes/RETRO.md`, "Retro of impl-yard-2".
- **Tokens:** *"for 6, not sure what other jobs to give, but at this rate we have 2 days to use a near infinite amount of tokens, including fable tokens"*.
- **The jobs, chosen in a dialog:** the fault hunt, sound, new obstacles. Not chosen: the Field Guide. The jobs that build the game take turns, since the PC takes about one such pane beside the new mine's.
- **Model and effort for them:** Fable 5.2 at high effort does each job, Opus 5.6 at high effort reviews it.
- **The next job of the list may start without a word from the user, at night too**, for these two days, with that model and effort. No release, no website going live, nothing that needs a design choice from them.
- **The website's plan.txt:** supports that turn into one another go to DONE, live now.

## 2026-12-24 (user, to impl-mine-1-b, after the films of three rides through the new mine): a touch more forks, a tad fewer highlights; all six look good

- *"I'd like a touch more forking and I'd sacrifice the highlights a tad. they all look good."* Asked with these numbers in front of them: a fork about every 430 m and a highlight in about one cave out of three as built, against a fork every 680 m and one in every second cave. So the balance moves a little further towards forks from what was built, and slalom, zigzag, knot, big spiral, plunge and corkscrew stay as filmed. It overrules "about one a place".
- "Highlight" is our word, not theirs: they asked what it means. To the user, say "special stretch" or name the kind.

## 2026-12-24 (user, to obstacles, the opening of its grill): a boulder on the track, warning signs before what closes a track, rocks that fell where the low rock is, mangled rail ends

Asked in plain talk what they picture when there is more in the way, after being reminded of their own earlier ideas. Then one dialog about rules (not looks), with their typed answers.

- **The boulder** (their picture, a wish and the first to be drawn): *"A boulder, which is randomized based on the seed, and made to look just like the rocks and caves in the game... it lies in the middle of the track... it doesn't have to move or anything, but it tells a story of a large boulder falling hard right on the two rails, would be great if it was enough to mangle those two rails."*
- **Warning signs:** *"Sometimes maybe there's a warning sign in front of it of varying kinds... again based on the seed (maybe the depth too)."*
- **Two kinds of thing, in their words** (a correction of the pane, which had asked where a boulder may lie with the buffer stop as a rival kind): *"A buffer stop is a "warning sign" for something directly ahead of you that you can't pass such as a boulder and/or damaged track or just the end of a line.  the buffer stop is one of the warning sign options, the boulder is one of the "whole track" obstacle options"*. So: what closes a whole track (a boulder, damaged track, the end of a line) is one list; what stands before it as a warning (a buffer stop, other signs, sometimes nothing) is another. Kind: a requirement on how the mix is built.
- **Today's looks are not the game's:** *"The obstacles we have now are fucntional, but not what I want in the game in terms of looks."*
  - **The beam:** *"The wood platform that sticks out in the way doesn't really make sense, why would someone build a platform there?"* In the dialog: the move (leaning under something high on one side) stays, with today's beam until they have a picture of what would hang there; the pane asks again.
  - **The low rock:** *"the rock you have to lean over right now, it doesn't match the look of the world, so that could be fixed"*. In the dialog (offered: the mine's own rock, coming out of the wall or fallen against it): *"1 but it should look like rocks fell on the track one way or another"*. So: the same place and the same move, made like the mine's rock, and it reads as rocks that fell onto the track, not as a spur built or grown there.
- **Gaps:** *"The gaps in the rails are okay but I'd like to see the mangled bits of rail (maybe bent and/or broken off to the side ...)"*, and *"When these gaps occur on top of some timbers it would be great if  we could make those timbers (like a trestle) look damaged along with the rail."* They showed the pane two photographs of real rails that end broken; those stay out of the repo, and the game's look is drawn from their words.
- **Where rail ends are mangled:** at gaps and under boulders only (their pick; offered too: everywhere rails end, or only where one rail is missing). A jump's edges and a dead end keep their clean ends for now.
- **Not answered yet:** what kinds of warning signs they picture (asked in plain talk, since the answer is a look).

## 2026-12-24 (user, to impl-mine-1-b, after riding the drops, humps and jumps): fine at this speed; longer gaps further down

- *"as you go deeper in the actual game, the jumps can cross longer gaps. these felt fine at this speed though."* The small drops, the humps, the big hump and the 7 m of missing track stay as ridden on `--lap hops` at 19 to 20 m/s (sizes in `notes/rounds/mine-1.md`); the gap grows with depth.

## 2026-12-24 (user, to impl-mine-1-b, after the films of the jumps in the mine): "this looks great so far"

- The jumps, big humps, small drops and humps in the new mine stay as filmed. Asked whether about one small drop or hump a place is fine or they want more at the cost of forks or winding, they did not say; the pane leaves it at that (`notes/rounds/mine-1.md`, "Drops, humps and jumps in the mine").

## 2026-12-24 (user, to impl-mine-1-b, dialog on the lanes in the mine): lanes leave and join as you go; a stretch now and then

- **What happens to the lanes of a side-by-side stretch** (offered: each goes its own way; back into one track; some of each): *"Essentially 1, but we should be able to add/remove lanes as we go... one lane leaves and the total is down to 2, then maybe another one joins and it's up to 3... or maybe enough leave to bring it back to one lane... variation"*. So the number of lanes changes along the stretch, one at a time, between one and three (three at the most stands). A lane that leaves goes its own way, to another place; a lane that joins is another line coming in.
- **How much: now and then** (recommended; offered too: often but short, rare but long). About 300 m, some 20 seconds with two or three changes of lane, roughly every two to three minutes; mostly in tunnel grounds, sometimes across a cavern. It is the choice that costs the ordinary forks the least, and was put to them that way.
- How the lanes look and ride stays as ridden on the yard: 2.7 m apart, a change of lane 36 m, a closed lane's buffer stop 40 m after the points with a red lantern.

## 2026-12-24 (user, to impl-mine-1-b): the Fable credits are used up; `faults` goes on with Opus, the other two stay stopped

- *"I switched the faults tab to opus, we ran out of fable credits very quickly. The other tabs I left stopped... you should have it continue"*. Told to `faults` the same minute, with the building turn, which it had given to `obstacles`.

## 2026-12-24 (user, to impl-mine-1-b, after the films of the lanes in the mine): fine as they are; changes of lane count as forks

- *"this is fine. I count the forks from lanes as a supplament to the forks in tunnels"*. Asked whether the lanes look right and whether losing some forks for them is worth it. So the lanes stay, in as many places as now.
- **Places to change lanes count together with the forks**, in tunnel grounds at least. It replaces "lane changes come on top" (2026-12-23) for that count. Counted so, tunnel grounds have a choice every 330 m or so (385 without lanes): the 330 m of the aim.

## 2026-12-24 (user, to impl-mine-1-b): a choice as often per metre at every depth; no more track lower down

- Asked how much more track the deepest caverns should have, a third more or twice as much, they first wrote: *"I would rather the number choices (per minute, not per meter, key difference) stay consistent... that would be the top priority. I think adding more tracks lower down will shoot us in the foot because the player will be streaming terrain faster as well as the terrain having more triangles"*. Minutes later: *"I'm rethinking it. perminute is wrong, per distance is more correct because the player should have to make more choices per minute as the game gets harder/deeper... so probably per distance"*.
- **Top priority: the distance between choices stays the same from the top down**, so a faster cart meets them faster: part of how the game gets harder. Forks and places to change lanes count together (the same day). "Probably": a goal, theirs to change after riding.
- **No more track further down.** It replaces "thicker deeper" (step 7 of `notes/rounds/mine-1.md`) and the leave that the tangle in the caverns may grow with depth (2026-12-23). The reason holds for anything else that would grow with depth: a faster cart needs rock and timber sooner, and there would be more of it.

## 2026-12-24 (user, to impl-mine-1-b): shafts may stay short of choices, for now

- *"this all seems fine for now"*. Told that choices now come every 390 to 420 m at every depth, that it cost about 5 percent more track near the top, and that a shaft still has hardly any (the pane would leave it: the long spiral is the special part, and a breather). "For now": to be asked again once shafts are ridden.

## 2026-12-24 (user, to impl-mine-1-b): no ride through a rough cave at the end of `mine-1`; it goes to `mine-2`

- *"yes agreed. skip the temp cave and finish this round"*. The second ride of `mine-1` (one rough open cave with strangers' rails) is left out: `mine-2` ends in a ride through one place with real rock. What is left of `mine-1` is the maths library in the older files and the fingerprint test; then `mine-2`, which opens with its grill about the look of the rock.

## 2026-12-24 (user, to impl-mine-1-b): `mine-1` is finished; `mine-2` starts; the website's plan says so

- *"1 and 2 sound good"*: (1) a fresh tab for `mine-2`, rock and timber, with **Opus 5.6 at high effort**, which takes over the folder `X:\Games\minecart-impl-mine-1`; (2) in plan.txt on the website "The new mine's tracks" goes to DONE and "Rock and timber" to FIRST. Told with it what fell short: climbs on momentum not built, fewer special stretches and small drops than planned, hardly a choice in shafts, no line of the generator ridden with its lanes and hops.

## 2026-12-24 (user, to `faults`): lamp posts stand on a beam and upright; no loose blocks under a bridge's end

- *"yes that all sounds right to me"*, to the three questions of the fault hunt's page, each a yes: (1) on the yard's supports a lamp post that stands on nothing moves along to the nearest cross beam and stands on its end; (2) a trestle's lamp posts stand upright on a drop, like the trestle's own posts (before, they leaned with the track; the lamp still stays on its post on a banked bend, R10 note 6); (3) under a bridge's end the blocks that come out through the rock face are left off, and those that show whole stay.
- The answer does not cover what the review found afterwards about banked bends (lone trestle frames among the cribs, slabs of rock beside the low rail): the page did not show it.
## 2026-12-24 (user, to impl-mine-2, after the page with three kinds of rock): all three stay, as variations in the world

- *"everythink looks great so far. they each just seem like they could be different variations in the world...I like them all"*. Shown at seven spots from the cart in a cavern, a shaft and a chasm: rounded (like today's big halls), layered (level ledges), broken (flat faces, sharp corners). None is dropped and none is the main one. In the code: `Look::LUMPY`, `LAYERED`, `BROKEN` (`gen/mine/rock.rs`).
- They were told that the lamps, timber sets and brightness on the page are stand-ins, and that the caves have to grow: about 13 percent of the track looks big from the cart, where they asked for a quarter to a half.
- **Which rock where: by stretches of the mine** (picked in the dialog; recommended). Several places in a row share one kind, then it changes, in the narrow tunnel between two places. Offered too: every place its own by chance, by kind of place, mixed inside one cave. How long a stretch is was not asked. The later round `regions` (`notes/PLAN.md`) can give the same stretches their own light and fog.

## 2026-12-24 (user, to impl-mine-2, after four places from the cart without names): looks great; the big places are not told apart any more

- *"Nothing looks wrong, I'd love to ride it, but I also have to leave in several mins. I can't tell 1 from 4 but I think 2 is a tunnel ground and 3 is a chasm... looks great"*. The answers: 1 chasm, 2 tunnel ground, 3 shaft, 4 tangled cave. **One of four named rightly**; in the bare films of `mine-1` it was eight of eight. The look of the rock is liked as it is; what has to come back is the shape of a chasm and of a shaft, seen from the cart.
- They want to ride it. Which place was left to the pane: the tangled cave, place 4 (seed 3, (0,1,1)).

## 2026-12-25 (user, to impl-mine-2, after riding the tangled cave, the chasm and the shaft in the game): rock over a track is held too; the camera gets a pane of its own

Nine notes left with F8 (the rides of 2026-12-24, 23:05 to 23:20; where and why: `notes/rounds/mine-2.md`, "The first ride").

- **Rock above a track, in the user's words:** *"this rock above the track behind me is so unsupported. Some of the timber frames aren't touching any rock also"*, *"this rock, again feels very unsupported"*, *"rock unsupported by frame"*, *"a bunch of rocks behind me were basically floating above me again"*, and the rule they made of it: *"we might need to make a rule that rock needs to supported upward the same way its supported below (I remember mentioning something about the height of the tresle)... we also want to avoid the rock being square and unsupported... it should either have a rounded shape or have a flat and timber supported section... I think some of the square sections I'm going through without supports just happen to be short enough to not have suppports so maybe there's a workaround for that"*.
  - The pane's reading, told to the user, who did not correct it: rock over a track goes up as far as rock under a track goes down (16 m, the tallest trestle; 2026-12-23), or to the roof; a passage through rock is either rounded, or flat with timber that touches the rock; short flat passages get timber too. To be shown at their own spots, before and after.
- **Rock too thin** (shaft): *"some of the rocks behind me and in front of me feel too "thin""*.
- **Flicker** (cave, chasm): *"seems like as the details come into view they sort of flicker as if there's z-fighting, but it's not z-fighting"*, *"maybe it's the lighting causing the flickering"*.
- **Ties through timber** (shaft): *"the ties are going into the timber supports, clipping quite a bit"*.
- **The camera:** *"the camera is stuck for some reason"* (chasm, making a note), then *"I wonder if we can spin up another pane to look into my camera issues... or at least start by grilling me on them"*. The dialog:
  - The camera of a note (F8, and F5): **fly anywhere**. The right stick turns the view, the left stick flies, through rock too; the note also keeps a picture from where the user stopped. Not chosen: going on circling the cart, through rock or clear of it. (It follows the merge of F5 and F8 of 2026-12-17; that they are one tool stays.)
  - Looking round while riding: *"It honestly needs to center on the cart"*, typed in place of an option. The pane's reading: the cart is in the middle of the picture at all times, so no turning of the head away from it; the camera swings round the cart, as far out as the rock leaves room. The camera that always aims at the cart (2026-12-12) stands.
  - What else bothers them: ticked "distance or height", with *"lets add the ability to zoom somehow.."*. How is open.
  - **A pane for it: Opus, high effort.** `impl-camera`, `notes/rounds/camera.md`.
## 2026-12-24 (user, to obstacles, after the first page of sketches): all of it stays as variety, but for the largest boulder and rail ends bent into the ground

The page (`screenshots/obstacles/index.html`, drawn by `scripts/obstacle-sketch.py`) showed the boulder in three sizes, its rails mangled three ways, two facet sizes, with and without a buffer stop before it; rail ends at a gap three ways; the timber under a gap three ways; rocks fallen on one side three ways.

- The user: *"the third size is a bit too large but the other too look great.  Everything looks great.  The only thing I'd get rid of besides the largest boulder is this [the picture of a rail end at a gap bent down into the gravel] because the rails just disappear into the ground (though this is okay for the other one with the boulder on top of it).  Everything else creates a lot of variation and options"*.
- **So, picked:**
  - **Boulder:** about the cart's size (1.5 m across, 1.0 m over the rails) and half as big again (2.1 and 1.6). The 2.6 m one is out.
  - **Its rails:** all three (driven into the bed, snapped with the ends sprung up, one torn off and thrown aside).
  - **Rail ends where one rail is missing:** curled off to the side, or broken off with the piece beside the track. **Not bent down into the ground.**
  - **Timber under a gap:** all three (the stringer gone; the bents under the gap losing their side too; the same with the ties' edge in round bites).
  - **Rocks that fell on one side:** all three (a slide from the wall, a handful from the roof, one slab).
- **The pane's readings, said to the user and not yet answered:** a boulder may be any size between the two that stay, by seed; both facet sizes stay as variety; on timber the rail ends still hang down, since there they hang in the air and do not disappear into the ground (it is what all three timber sketches show); the buffer stop before a boulder keeps its red lantern and stands about 5 m before it, as drawn; which of the kinds a place gets is by seed, each as likely as the others.
- **Still theirs to describe:** the other kinds of warning sign, and what hangs where the beam is.

## 2026-12-25 (user, to impl-mine-2, 00:33 and 00:36): many panes at once while they are away

- *"I wont be able to talk to you for many hours so feel free to keep busy, start new panes with new tasks to get us further along. Note there's a lot running right now, feel free to take stock of what's in this space. . I think you should stop writing code and delegate your findings to new panes."*
- *"opus high for all the new panes you start"*. That is rule zero answered for this night; it sets aside `PLAN.md`'s "at most one more works beside it" for as long as they are away.
- What came of it: `notes/rounds/night-panes.md` (the panes, their jobs, their files). `impl-mine-2` writes no more code and gathers what the others make.

## 2026-12-25 (user, to impl-mine-2, about 09:57 and 11:30, after riding the cave, the chasm, the obstacles and the gravel): slow down; the tunnels are too perfect; detail must not change before one's eyes; the 500,000 triangles are not theirs; one orchestrator

- *"I think we need to slow down a bit here. You've been working all night and I don't know what all has been done. I have a lot of comments on the things I have seen so far"*. All panes were told to come to a clean point and rest. Nothing begins and nothing lands until the user has been heard.
- **Endless, asked again:** *"Firstly, just to double check, we are still building an endless world that can be built/streamed as you ride, right? Maybe you can elaborate to me how that is all going to work in the latest plan."*
- **Gravel, still open:** *"The new gravel looks good but I haven't decided which is best yet... letting me know which is the most computationally expensive would help me pick."*
- **Obstacles:** *"All the new obstacles I saw looked great."* (Which of them they came to was not said.)
- **Not seen yet:** *"I haven't seen the pause screen or any of that yet."*
- **The round and the timbered tunnels, not settled:** *"I think I see what you did to make the rock "less thin" and less blocky overhead, you made a circular(tube-shaped) clearning around the track... you used a square one for the timbered frame sections... it's better but it's too round/square in some spots and should feel more noisy... the round sections either need to feel like a natural cave or like something bored out the circular hole... a bore would be a bit less perfect... maybe it's close enough, but for small overhead sections, it felt too round... not man-made or natural... not sure how to solve that issue we should chat about it."*
- **Detail that changes as one comes nearer, not settled:** *"I can see that the LOD increases as you get closer to something and that causes serious problems with the world, the immersion, the feel... I can see it happening in front of me, there's things in the way of the track or sticking out of the wall that disappear as you get closer."*
- **The triangle limit is ours, not theirs:** *"I do think that if we are having issues keeping the triangle budget we should discuss options, such as making (some parts) of the world less detailed or just seeing how we can make the engine faster and more efficient... I'm not married to the 500k triangle limit, that's a limit you came up with and I'm following along with."* (It is R9's number of 2026-12-14, when the tunnels had 140,000 to 220,000. Theirs is the aim behind it: big rooms at speed on a much cheaper graphics card than this PC's.)
- **The camera:** *"The flying camera in note mode is much better, but now the camera (in non-note mode, just while you're playing) just seems to get occasionally hitched on things in the environment, like timbers on a wall as you're going around a curve. I don't know what we're doing wrong with the camera there but we have to talk that one out too..."*
- **One orchestrator:** *"I also wonder if you've had to summarize your context many times and if that's causing issues. I'm thinking maybe we have one Claude fable we use as an orhastrator for everything, it shouldn't do any work, just keep track of the plan and chat with me about the requirements and direct the other panes, keep track of what they're doing... I'd recommend making a claude skill just for this orchestrator (that's a word i cannot spell haha). give me your thoughts..."*
  - The answer they were given, and *"this all sounds good..."* to the whole of it (about 11:45). So these directions are agreed in outline, and each is still talked through when its turn comes:
    - **Detail:** set once, when the rock is dug: fine near any track, coarser where none comes close, so that nothing changes while one rides. First it is measured what that costs, on this PC and on a weak one; the 500,000 may go up.
    - **Tunnels:** short bits of rock overhead look natural, an uneven hole; long tunnels look blasted by miners (flat floor, arched roof, rough walls, a small step every few metres); timbered ones keep straight timber with rough rock behind it. Pictures to compare before anything is built.
    - **Camera:** in tunnels it follows the rails behind the cart, like a second cart; in the open it swings freely as now.
    - **The orchestrator:** a fresh pane, no coding or building; it talks, keeps the plan, briefs and checks the panes; two or three panes at a time, each with one job that ends in something they can see, none without their yes; one page that says what is new, what to try and what waits for them; fresh starts from its notes instead of summaries.
  - **Model and effort for it:** *"I think I'll try medium effort fable for now."* The pane had recommended high.

## 2026-12-25 (user, to orchestrator, about 12:30): the first two jobs, and the plates mend

Asked "what should we work on next?", then in the dialog:

- **May start now:** measuring the rock's detail (`notes/rounds/detail-cost.md`) and the pictures of the tunnel ideas (`notes/rounds/tunnel-pictures.md`). **The camera in bends was not ticked:** it does not start; ask again when its turn comes.
- **Model and effort for these panes:** Opus 5.6, high.
- **The mend for the thin dark plates** (`mine-passages`, 4e7d644) goes onto main, and the ride version is refreshed with it while they are not riding.
- Not asked again, so still open: the gravel pick; whether they rode the shaft and the longer rides.

## 2026-12-25 (user, to orchestrator, about 17:00, after reading the page of `tunnel-pictures`): the strengths of the three tunnel ideas

- *"read that tunnel-pictures page and I agree with the conclusion. A little for short areas, a lot for longer ones and timbered sections is probably good."* So: natural a little, blasted a lot, timbered a lot. "Probably": a direction to build and ride, not yet a requirement.
- *"We should also double check that shorter timbered sections (like one single frame, which should be the minimum btw) look right... I can look for that if you have something for me to try."* The least a timbered stretch has is one single frame (theirs, said as a rule). Today a set stands just inside each mouth, so two. The orchestrator's reading, not their words: short bits under thin rock may stay timbered, if they look right; they want to see them.
- Gravel: *"I think I did have a preference"*; they will look again. Still open.
- The fresh pane for the rock measuring: asked at 16:50, no answer yet.

## 2026-12-25 (user, to orchestrator, about 17:10): the gravel edge is D

- *"D definitely wins now that I can just flip to compare."* D is the heaps (`notes/rounds/gravel.md`). It costs the most of the six, by our estimate 1 to 3 % of the picture; they were told so before they picked. Making it the game's gravel is a job not yet given out: a piece takes 4 to 12 ms to lay against 0.2, so it has to be laid off the main thread first.
- A page that flips in place is how they compare best.

## 2026-12-25 (user, to orchestrator, about 18:45): the pane that measures the rock starts

- *"yes start the pane to measure the rock."* A fresh pane `detail-cost`, Opus 5.6 at high effort as named for this job at 12:30. The check of the ride version and the short timbered pictures were not answered: they do not start.

## 2026-12-25 (user, to orchestrator, about 19:00): the pane that checks the ride version starts

- *"yes start the pane to check the ride version"*. A fresh pane `ride-check`, Opus 5.6 at high effort (asked so in the same message). `notes/rounds/ride-check.md`.

## 2026-12-25 (user, to orchestrator, about 20:00, after riding the three ways of `detail-cost`): rock fixed when dug, and bigger triangles may be the better look

- *"dug8 looks better honestly. I deliberated this for a while. bigger triangles makes the rocks feel bigger and scarier.. it makes me wonder how much farther we could push it. the rock triangles in the game currently might be a bit too small already... I wonder if the bigger sized triangles could be more mixed in with the smaller ones close to the track. just an idea..."*
  - **Chosen:** fixed when dug (small pieces within 8 m of a track, bigger beyond), over all rock fine. Chosen for its look, not for its cost.
  - **A suggestion of theirs, to be shown before it is built:** bigger pieces mixed in among the small ones close to the track too; and how much farther bigger could go. *"just an idea"*.
- *"yes please try on zeus if that will yield some worthwhile results."* The weak card may be tried on zeus. They have to run `sudo usermod -aG render carsen` there themselves.
- Not answered: whether the timber's change from boxes to beams at 26 m bothers them.

## 2026-12-25 (user, to orchestrator, about 20:10): the timber's change with distance is not noticed

- *"i guess I don't notice the timber..."* So the timber may go on being drawn simpler far off (it changes at 26 m); nothing is to be done about it unless they see it one day.
- Then, told what it is: *"put a pin in that one. ask me again later now that I'm aware that's being done... I had my eyes glued to rock haha..."* So it is **open, not settled**: ask again after a later ride.

## 2026-12-25 (user, to orchestrator, about 20:20): the flip page of bigger triangles may be made

- Asked whether `detail-cost` may make one page that flips in place (the rock fixed when dug as ridden; bigger pieces mixed in near the track, a little and a lot; bigger altogether, two ways), then a ride for the ones they pick: *"yes"*. Pictures and rides only; nothing of the game's code lands.

## 2026-12-25 (user, to orchestrator, about 20:45, after flipping through the six ways of bigger rock): C so far

- *"So far I like C from the pictures."* C is bigger pieces mixed in near the track, a lot (every block that may be bigger is, none that touches the cart's room or carries timber or a lamp). "So far", and from pictures: a ride comes before it counts as chosen.

## 2026-12-25 (user, to orchestrator, about 21:00): gravel D goes into the game

- In the dialog, for the free slot: "Gravel D into the game", on Opus 5.6 at high effort. A fresh pane `gravel-d`, `notes/rounds/gravel-d.md`. Not picked this time: the pictures of short timbered bits, the camera in bends.

## 2026-12-25 (user, to orchestrator, about 21:25, after the numbers from zeus): the weak machine to measure on is a MacBook; the folder on zeus goes

- *"yeah remove the zeus folder."* (`~/minecart-weak-card`, `detail-cost`'s own.)
- *"I think we should test on a macbook and if it can keep 60fps at a reasonable resolution (ideally the native resolution, but hopefully at least somewhere around 1080p... if the game can at least do that I feel it will be efficient enough for the wider audience... but I may be naive to that. I also have other pcs with lesser graphics cards. I think zeus is a bad example for testing because it just has the intel integrated card and is a server...I'm setting up the macbook now for you to connect over herdr and I'll let you know when I have it ready"*
  - **A goal, in their words not a fixed requirement** ("I feel", "I may be naive"): 60 frames a second on a MacBook at its native resolution if it can be, at least around 1080p. That stands in place of R9's 500,000 triangles as what "efficient enough for the wider audience" is measured by.
  - Zeus is not the measure: an integrated chip in a server. Other PCs of theirs with lesser cards could be tried too.
  - Which MacBook, and whether it is Cronus (the Mac of `PROCESS.md`), was not said. Wait for their word that it is ready.

## 2026-12-25 (user, to orchestrator, about 21:50): the test on Cronus may run

- *"yes run the test on Cronus. Note it's where development originally started, I opened the repo in a new space for you on cronus so you know where to start. it's plugged in and charging. it may be in low power mode or something since it was dead.. feel free to start a claude opus high ON cronus but also feel free to use the existing panes we have here, whatever is more efficient for the task."* Asked with it and so allowed: Rust installed or brought up to date there if it is missing. A pane on Cronus, if one is started, is Opus at high effort.
- Cronus is `carsen@10.0.0.172`, added to herdr on Gaia again this evening (label `Cronus`).

## 2026-12-25 (user, to orchestrator, about 22:25): short timbered pictures; eight panes close

- In the dialog: the free slot goes to the pictures of short timbered bits (`tunnel-pictures`, Opus 5.6, high). The hanging slab in the shaft and the camera in bends were not picked this time.
- **May close, with their folders:** `faults`, `obstacles`, `review-obstacles`, `env-gate`, `impl-mine-3`, `impl-mine-4`, `fresh-eyes`, `mine-far-rock`. They were told that pictures in those folders that are not in git go with them.

## 2026-12-25 (user, to orchestrator, about 22:40): three yeses after gravel D

- *"yes to all three, the flicker page can go"*:
  - `mine-far-rock` closes and its before-and-after page of the flicker goes with the folder.
  - The website's features list gets, under "Built, coming in the next release": **"Gravel that ends in loose heaps of stones, not in a straight line"**. It goes live with the push; this is their word for it.
  - The ride version (`ride.cmd`) is refreshed with gravel D once that is on main, and checked again before they are told.

## 2026-12-25 (user, play-test note 1 of 22:38 in the ride version, entry 1, the cave, and to orchestrator after it): the heaps are good but too much

The note (`X:\Games\minecart-impl-mine-1\notes\playtest\2026-12-25_22-33-35\notes.md`, with the picture they flew to, at line 8 of the cave, its 90 m):

- *"I think the gravel right now looks good but it's too much now. The base part should be shorter just a tiny bit, which would make it also get a bit less wide where it connects with the ground I would think, and we could move the extra loose pieces... (sorry not sure the term) closer inward to compensate. I also think some of the loose pieces are too big, we should decrease the max size for themand also make them a tad less "spread" from the edge."*
- To the orchestrator: *"I realize that my requested changes could possibly impact the rules where gravel is allowed, I'm okay with that (but I'm not reqiring that)"*. So the rules for where gravel may lie may change with it; that is allowed, not asked for.

The orchestrator's reading, to be confirmed by pictures: the bed (the bank of gravel the ties lie on) a little lower, so its foot is a little narrower; the loose stones nearer the bed; the largest stones smaller; the stones scattered less far out. How much of each is not said: "a tiny bit", "a tad".
- Asked whether `gravel-d` (Opus 5.6, high) may make a page that flips between the heaps as they are and two strengths of these changes, nothing in the game changing before they pick: *"yes"* (about 22:50).

## 2026-12-25 (user, to orchestrator, about 23:00, after riding C and A in cave and chasm): mixed is the rock; it flickers in spots

- *"I still think that the mixed is better than dug8. I did leave some notes about (what I think is) z fighting in the mixed version earlier (it's still there). Let me know if help is needed in pinpointing it"*
  - **Chosen after riding:** C, "mixed": rock fixed when it is dug, small pieces at the track, bigger pieces mixed in near it wherever a block does not touch the cart's room or carry timber or a lamp, bigger beyond. Over A (`dug8`).
  - **To mend before it is the game's rock:** what they take for z-fighting (two surfaces flickering through each other). Their two notes, in the cave with `--rock mix:100`, in `X:\Games\minecart-detail-cost\notes\playtest\2026-12-25_21-11-15\notes.md`:
    - Note 1, 21:11, 467 m into the run: *"occasional z fighting"*; they flew to a rock face 7.7 m from line 2 at its 386 m (`--views @93.41:-137.01:380.47:91.75:-135.45:377.19`).
    - Note 2, 21:12, 691 m into the run: *"more z fighting in a bunch of spots here... two spots on the ceiling in the middle. several spots on the dirt all around"* (`--views @104.03:-106.54:386.44:97.13:-105.40:393.02`, 6.2 m from line 0 at its 132 m).
  - The orchestrator did not know of these notes until now: a ride from a pane's own folder leaves its notes there, and nobody was looking.
- Asked whether a fresh pane may find and mend the flicker and the black faces of the mixed rock, the rock becoming the game's own only after they have ridden the mend: *"yes start the rock-mixed pane"* (Opus 5.6, high). `notes/rounds/rock-mixed.md`.

## 2026-12-25 (user, to orchestrator, about 23:20, after the MacBook's numbers): good enough

- *"this seems good enough. hoping that future optimizations will help... at least it could probably run perfectly smoothly at 720p or something I'd assume. You may delete that folder for now. that's good enough"*
  - The game's speed on the MacBook (60 on average at about 1080p, 36 to 39 at its native size, the rock making no difference) is **good enough for now**. No job for a setting of how many pixels are drawn; "future optimizations" is a hope, not an order. 720p there was not measured; their guess.
  - With it the 500,000 triangles no longer stand in anybody's way: on Gaia, zeus and Cronus the number of triangles did not decide the speed. (The orchestrator's conclusion from their words and the numbers; the budget's test is changed when mixed becomes the game's rock.)
  - `~/minecart-mac-measure` on Cronus goes.

## 2026-12-25 (user, to orchestrator, about 23:30): the night

- *"can you put the cronus machine to sleep and then remove it from herdr?"* Done: removed from herdr on Gaia. `pmset sleepnow` was sent twice; the Mac only goes into a half sleep, because a `caffeinate` of the user's own (running for 318 hours) and another program keep it awake. Not touched.
- *"I'm leaving for the night, feel free to keep things cooking overnight..."* They named no jobs, no number of panes and no model. **How the orchestrator reads it, by what they chose all day:** three panes at work at most; Opus 5.6 at high effort; only work that follows from what they decided today and ends in something to look at or ride in the morning; **nothing of the game's code lands on main, nothing under `site/`, no pane is closed, no release**; the ride version is not swapped. If that is too little or too much, it is theirs to say in the morning.
  - Running: `gravel-d` (the page to tune the heaps), `rock-mixed` (flicker and black faces of the rock they chose). Started on this word: `tunnel-shapes` (the three tunnel ideas built to ride, `notes/rounds/tunnel-shapes.md`).

## 2026-12-25 (user, to orchestrator, about 23:55, before leaving for the night): the speed-up may land; the endless mine's questions

Asked "can I unblock anything", and whether the world will be made fully streamable. In the dialog:

- **The fourfold speed-up of the digging** (`mine-chores`, commit ee68c11, built on `mine-roof`'s unfinished branch) may go onto main tonight, once a slot frees, by a fresh pane on Opus 5.6 at high effort, **if every test is green and the rock is unchanged**; otherwise it reports and lands nothing.
- **When a place is not ready in time** (endless mine): they chose the third option, the game waits, with this: *"I want to optimize the game as much as possible so it never ever happens and if these optimizations aren't possible then we should discuss"*. So: a requirement of theirs in spirit, that a late place never happens in play; waiting is only the net under it; closing a way with a buffer stop and riding slower are not chosen.
- **Fresh places or places made beforehand:** *"not sure I understand the pros and cons"*. Open; explain again.
- **The dead door (1 place in 800):** *"I don't understand this either... is there a reason we wouldn't just do 1? pros and cons?"* Open; explain again. (Option 1 was: dig the place again until every door has a track.)

## 2026-12-26 (user, to orchestrator, about 00:05, after the two questions were explained again): fresh places; a place with a dead door is dug again

- *"fresh, and dig the place again for the dead door"*.
  - **Every place of the endless mine is dug fresh while one rides**, from the seed; none is made beforehand.
  - **A place with a door that has no track behind it is dug again** until every door has a track; no buffer stop before a dead door.
- With 23:55: a late place must never happen in play; the game waiting is only the net under it. The start (about 20 s until everything within 600 m is there) was named to them and not objected to; not asked as a question.
- So the grill of `mine-5` has its four answers; what is left for it is under "My choices, to say no to" in `notes/rounds/mine-5.md` on the branch `impl-mine-5`.
## 2026-12-25 (user, to menus-xp, about 23:15, after riding with it): the desktop is the pause screen

- *"I think the onyl things I want to change are instead of "start" lets have it say "tools" and we have to come up with a better number selector control in the pause menu under seed. I think we should always show both the "digits..." and "Ride" buttons next to each other, and instead of up/down buttons we should have left right buttons and the left/right movement of the controller stick should navigate between all these buttons instead of increasing/decreasing the seed number."*
- Asked in one round (their choices):
  - **The seed row is one line in a wider window**: left arrow, the number, right arrow, Digits..., Ride. (Over two lines in a window as wide as before.) Left and right only go from button to button.
  - **Holding A (or the mouse) on an arrow counts on, faster and faster.** A press is one step.
  - **"Tools" everywhere**, also in the hints and the Controls window; the key is T in place of S. LB stays.
  - **The old pause menu goes**, and the left stick's click and X that swapped the two. The score card stays as it is.
- Taken from "the only things I want to change", and told to them: Y for the same ride again, X for a new ride and the balance row stay as built.

## 2026-12-26 (user, to orchestrator, morning, after flipping through the page of tuned heaps): C

- *"my pick for gravel is C (more)."*
  - **The heaps become C:** the base part 22 cm over the ground (from 30) and 2.62 m wide at the ground (from 2.90), the largest loose piece 33 cm across (from 56), loose pieces at most 16 cm past the edge (from 49).
  - They were told before picking what C brings with it: the ties stand in the way of lowering the gravel's top, so the ground beside the track comes up 8 cm; that moves a little of the dug ground in the new mine (in the chasm 927 m of gravel where there are 976, one support differs). On 2026-12-25 they said of such changes: *"I'm okay with that (but I'm not reqiring that)"*.
- `gravel-d` builds it (the pane that made D and the page; Opus 5.6 high, the user's choice for it on 2026-12-25) and lands it as D landed: the whole gate green, golden files that change named.

## 2026-12-26 (user, to orchestrator, morning, after riding the mended mixed rock in `X:\Games\minecart-rock-mixed`)

- *"the mixed rock looks great.  I think now the thing I notice is actaully the timbers/ties/tracks lod changing as I get closer to them. not a huge issue but I would like to look into it eventually."*
  - **The mixed rock, mended, is accepted after a ride.** Step two of `rock-mixed` (it becomes the game's rock on main) may be briefed; it goes to a fresh pane, which needs their yes with model and effort.
  - **The pinned question of 2026-12-25 is answered:** they do notice timbers, ties and rails changing as they come near. Not urgent ("eventually"): a job to look into, not started. It is also `rock-mixed`'s question (rails and timber still change at 26 m).

## 2026-12-26 (user, to orchestrator, morning, after reading the endless mine's page): the round `mine-5`, four answers

- **The wait before a ride:** "About 40 s worst" (10 s in the middle, 39 at worst on Gaia, with all threads together on the nearest place).
- **Which PC a place must never be late on:** *"lets try the macbook in 720p and see what it can do.  if it can't do that lets chat.  if it can run endlessly then I think we're good right?"* So the measure is: **the MacBook (Cronus) rides the mine without an end at 1280x720 with no place late.** If it cannot, talk before building more. A goal with a talk behind it, not a requirement.
- **Threads:** *"I'd like to use all the processor cores/threads available to a given PC and be able to change the max number of cores in settings, that way if I want to play but still have a core free I can, but the default could be "use all my cores" if that makes sense and is feasible?"* So: **by default the making of the mine uses all the cores a PC has; a setting gives the most it may take.** Asked as a question ("if that makes sense and is feasible"): the orchestrator answered that it is feasible, and named one thing to settle when it is built (whether "all" leaves out what the game itself needs to keep its frames).
- **What is built next toward it:** wait for the mixed rock to be on main; then time the showing again, then all threads together on the nearest place, then the showing in half the time if still needed.
- With 2026-12-25/26: places always fresh; a dead door dug again; a late place must never happen in play, waiting is the net.

## 2026-12-26 (user, to orchestrator, late morning): the dead-door mend may land; the MacBook is on

- *"yes to the dead-door mend."* Asked: may the dead-door mend go into the game by itself (it changes only the few places that had a dead door, 6 in 3,800). `endless` lands it, the whole gate green.
- *"I powered on and unlocked the macbook fyi."* For the ride at 720p later; nothing runs there yet (it is not in herdr since 2026-12-25; `carsen@10.0.0.172`).

## 2026-12-26 (user, to orchestrator, about noon, after riding the tunnels in `X:\Games\minecart-tunnel-shapes`)

- *"the tunnel shapes look a lot better, I'm excited for them to be added to the game with the mixed LOD we picked..."*
  - **The three tunnel shapes are accepted after a ride and go into the game**, on the mixed rock. The pane's choices they did not say no to stand (one frame to about 5 m, two to 8 m, two where a side is open, short is under 16 m, a step every 3.2 to 3.6 m, uneven walls just outside a mouth, plain rock next to a door, rock behind timber back up to about 1.2 m).
  - Order: `rock-game` lands the mixed rock first; then `tunnel-shapes` takes main in, looks at its shapes on the bigger pieces (its steps are about 0.3 m and may blur there), the whole gate, and lands.

## 2026-12-26 (user, to orchestrator, about 12:30, in the dialog): a website line, the dev build, the camera next

- **The website:** yes to the line "A new pause screen: a retro desktop with your ride as the wallpaper" under "Built, coming in the next release"; the "Planned" line about desktop-style menus goes with it. Only that line: other lines are asked for one by one.
- **The "(dev)" shortcut:** a fresh build of main in `X:\Games\minecart` once the mixed rock and the tunnels have landed, not before.
- **The free slot: the camera in bends.** Their words of 2026-12-25 stand: *"the camera (in non-note mode, just while you're playing) just seems to get occasionally hitched on things in the environment, like timbers on a wall as you're going around a curve ... we have to talk that one out too"*; first pictures of where it catches, then the talk. Not picked this time: timber and rails changing as one comes near; the rock behind the timber.

## 2026-12-26 (user, to orchestrator, about 12:45): two fresh panes

- Asked: a fresh pane for the camera in bends now, and a second fresh pane to land the tunnels as soon as the mixed rock is on main, both on Opus 5.6 at high effort. *"yes to both"*.

## 2026-12-26 (user, to orchestrator, early afternoon): the website's plan may be kept current without asking

- Asked whether the features list may get lines for the rock and the tunnels: *"WHich part of the website? the plan? you can update the plan part as you go, I'd like that eventually removed when we're all done"*.
  - **`plan.txt` on the website (with `notes/PLAN.md`) may be updated as the work goes, without asking each time.** It is to be **removed from the website when all of it is done**.
  - The features list (`features.txt`) was what the question meant; they have not answered for it. Its lines stay theirs one by one until they say otherwise.
- *"I'm not priivy to what's been put in the ride.cmd since I last played. (is ride.cmd the same as the dev shortcut?)"*: they do not have the two apart, nor what each holds. Say it plainly whenever a build is named: which file, what is in it, what is not.

## 2026-12-26 (user, to orchestrator, afternoon): what belongs on the features list

- Of the proposed line "Rock that no longer changes shape as you ride towards it": *"'...no longer...' is not really describing a 'feature' so much as a fix (for something that I don't think is in the existing release) ... rigth?"* Right: the new mine is not released. **A fix to something no player has seen gets no line on the features list.** No line for the rock.
- Asked: may the new-mine item be reworded to say "tunnels blasted out of the rock or held up by timber" (in place of "straight timbered tunnels") when the tunnels land, with no other lines added: *"yes, reword the new-mine item when the tunnels land"*.

## 2026-12-26 (user, to orchestrator, afternoon, in the dialog): the free slot goes to the endless mine

- "Endless mine, first step", on Opus 5.6 at high effort. A fresh pane `endless-2`, `notes/rounds/endless-2.md`. Not picked this time: timber and rails changing as one comes near; the rock behind the timber.

## 2026-12-26 (user, to orchestrator, 11:51): the camera in bends, both ways kept

- After looking at `camera-bends`' page (today's camera beside a limit that comes and goes softly, and a camera that rides the rails behind the cart like a second cart): *"The second cart camera seems more universal and the soft limit seems more cinematic. Second cart is a good default but if we can keep both options that's great."*
  - **The second cart is the default** (their choice). **Keeping the soft-limit camera as a second option is a wish**, not a must ("if we can").
- In the dialog, the same talk:
  - **How to switch:** a setting on the pause screen, "follow the rails" (default) or "cinematic", remembered between rides. No key.
  - **The details, as `camera-bends` suggested, to be judged on a ride** (means, free to change after it): the second cart only in real passages from mouth to mouth, not under a single frame or in a short hole; the change begins about a second before a mouth and lets go as slowly; looking round and zoom keep working in tunnels.
  - **Who builds:** `camera-bends` goes on, Opus 5.6 at high effort, once the tunnels are on main. It ends in a ride with both cameras.

## 2026-12-26 (user, to orchestrator, about 12:15): the tunnels on main, from pictures

- Of `tunnel-land`'s page (before and now): *"the new photos look good"*. From pictures only; the ride is still to come.

## 2026-12-26 (user, to orchestrator, about 12:30): the MacBook may sleep

- *"if the macbook is not needed could we allow it to sleep. tbh it probably supports WOL"*. They turned on "Wake for network access" themselves and said *"go ahead"* to stopping the `caffeinate` that had kept it awake since 12 December. Of waking it: *"not a big deal, you can always ask me and I'll wake it"*.
  - **The MacBook sleeps when nobody measures on it.** A pane that needs it tries to wake it first; if that fails, the orchestrator asks the user.

## 2026-12-26 (user, to orchestrator, about 12:45): the quicker drawing may land alone

- Asked whether `endless-2` may put its quicker drawing of a place (the same faces, a shorter wait before a ride) onto main ahead of the rest: *"yes, put the quicker drawing in"*. Then: *"It sounds like we have to brainstorm our options for making digging faster?"* (answered: not shown to be needed yet; the MacBook's test decides).

## 2026-12-26 (user, to orchestrator, about 12:55): 144 frames at 4K on Gaia is a goal; riding the endless mine comes first

- *"this pc should be able to do 144hz ideally. so if we can't do that in 4k I'm already starting to wonder if there's some more optimizations to be had... but I'd still rather just be able to test the endless world with all the decisions we've made up to today (whenever that's ready, I'm patient)"*
  - **A goal** ("ideally"): 144 frames a second at 4K on Gaia, also in the slowest moments. Where it stood when said: on average about 210 to 220 in the cave's busiest stretch, the slowest 1 in 100 frames 113 to 132, with or without digging.
  - **The order is theirs:** first the endless mine to ride, with all that is decided up to today. No job for more speed before that.

## 2026-12-26 (user, to orchestrator, about 14:10): the two cameras

- After `camera-bends`' ride with both cameras and the setting: *"I think the camera settings are fine for now. they work"*. Accepted "for now": they land as built (second cart by default, cinematic beside it, the setting under Tools, Display). The details that were to be judged on a ride (tunnels under 16 m do not count; over the rails between two tunnels less than 2.5 s apart; the change a second before a mouth) drew no comment.

## 2026-12-26 (user, to orchestrator, about 14:20): a features line for the cameras

- *"yes, add the camera line to the website"*: "Two riding cameras: one follows the rails through tunnels, one swings freely. Pick yours on the pause screen." under "Built, coming in the next release", once the cameras are on main. Only that line.

## 2026-12-26 (user, to orchestrator, about 14:45): the "(new menu)" shortcut goes

- *"can we remove that shortcut?"*: the Start menu's "Runaway Minecart (new menu)", which started the game out of `menus-xp`'s folder, is removed. Closing the pane `menus-xp` itself was not said.

## 2026-12-26 (user, to orchestrator, about 15:00): the black faces, the pause-screen pane

- Asked whether the tunnel pane shall mend the almost black faces in the new tunnel walls, and whether `menus-xp` may close: *"yes to both, mend the black faces and close the pause-screen pane. But what is "ride version"?"* They do not know the word "ride version": say what it is whenever it is named.

## 2026-12-26 (user, to orchestrator, about 15:10): a new orchestrator in a new pane

- *"okay, so no endless mode yet... I can test my ride version really quick while you start a new orchestrator in a new herdr pane, close this orchestrator when ready."* Started as a hand-off of the same job, so on the model and effort of the pane it continues (Fable 5.2, medium: their choice of 2026-12-25 for the orchestrator); told them so, not asked again while they rode.

## 2026-12-26 (user, to orchestrator, about 15:10): build the endless mine into the game; the ride file looks fine

- Asked for their word on building the endless mine into the game: *"yes, build the endless mine into the game, opus high. The next thing I want to test is that along with the new camera and anything else that's ready that I haven't tested. I tried the current ride version in minecart-impl-mine-1 and it looks fine..."*
  - **The go for round `mine-5` proper**, on Opus 5.6 at high effort.
  - **What they test next (theirs):** one version with the endless mine, the two cameras and whatever else is ready and not yet ridden by them (the quicker start; the mended black faces once done).
  - The ride file of 12:12 (mixed rock, tunnels): "looks fine". Which entries they rode was not said.
## 2026-12-26 (user, to orchestrator, about 15:20): the endless mine's first ride: cores, the switch mend, the wait

- Asked through the dialog, each with the measurements in the question:
  - **The cores that dig by default: all but two** (chosen as recommended; "all" stays to be had in the settings file). This replaces their earlier "all" as the default. A means, not a requirement: the requirement stays that no place is late.
  - **The switch mend may land:** a switch lying less than 1 mm beside a joint of two track pieces is put onto the joint (`JOINT_NEAR`, `snapped` in `mine/net.rs`), though it changes such places by under a millimetre.
  - **The wait before a ride and a late place: plain for now.** The wait as it is today; if a place is late the ride stands still until it is there. The real look is theirs to design after they have ridden.
  - How much goes into the first ride: not answered; they asked *"what's the whole round? what's the top of the mine changes?"*
## 2026-12-26 (user, to orchestrator, about 15:20): the whole round `mine-5` but the runaway cart; what the starting points must be

- *"the runaway cart when you stand still can be dropped for now. I want to test the whole round otherwise."* So their next test holds the endless ride, the start of the mine and the same mine on every machine; the runaway cart is out of `mine-5` for now.
- *"Did I make it a requirement that the start of the world has tracks side-by-side? My only requirement was that there "theoretically" be an infinite number of starting points to go with the infinite world, and that for now the player only uses one/the default starting point. The other starting points don't have to work the same way as the actual player starting point for now, I just want the door open for massive multiplayer at some point."*
  - **Requirement, in their words now:** in theory there is an infinite number of starting points, to go with the infinite world; the player uses one, the default, for now. The other starting points need not work, nor work the same way, for now. What for: the door stays open for massive multiplayer.
  - **Not a requirement:** tracks side by side at the top. On 2026-12-21 they had said *"infinite starting points at the top of the world"*; "lines begin all across the top" (`W-requirements.md` item 3, `PLAN.md`) was our wording and said more than they did.
## 2026-12-26 (user, to orchestrator, about 15:35): after a crash, the seed, obstacles (answers that corrected the questions)

- Asked where a crash in the endless mine puts them: *"the way the menu works in the release now is fine. You have the option to retry or start a new mine after a crash"*. So: the release's crash menu, retry or a new mine, as it is.
- Asked whether the ride-list entry is always the same mine or a new one: *"I think I'm confused about what's being asked. we have the ability to choose a seed, if I want to replay I can play the same seed..."* So: the seed decides, as in the game; no separate entries are wanted for it.
- Asked what to do with closed lanes whose buffer stops the new mine does not draw: *"I thought we already had the obstacles working"*. Not answered; they took the obstacles of the released game to be in the new mine already. To be told plainly what the new mine has and lacks.
- My reading, not their words: they picture the next test as the game itself (its menu, its seed, its obstacles) with the endless new mine in it, not as another entry in a list of test rides.
## 2026-12-26 (user, to orchestrator, about 15:50): buffer stops, the choices, the start of the mine

- Asked whether switches into dead ends stay shut or get the released game's buffer stop, and what they picture at the start: *"the existing buffer stops are fine for now. But I did have an obstacles pane I was chatting with fyi. I don't care if the new obstacles are availble for me to test yet, but I do want the choices to be there to get the real feel of the game... I hope this is not too much extra work. For the start of the mine, the way it starts in the current release is fine... to get the basics: I want the cart to essentially start stopped or almost stopped, but on a hill so it starts up quickly.. that's the current release. But I'm open to other ideas for more elaborate starting sequences/starting pieces."*
  - **Dead ends:** open in the endless ride, with the released game's buffer stop drawn at their end ("fine for now").
  - **The choices must be there** (a requirement for this test: "to get the real feel of the game"): my reading is every switch the mine has, dead ends too. The new obstacles of the `obstacles` round need not be in the test.
  - **The start, the basics (requirement):** the cart starts stopped or almost stopped, on a hill, so that it gets going quickly, as in the release. **Open, an invitation:** more elaborate starting sequences or starting pieces; none asked for now.
- **The memory library `mimalloc` in the game** (round `mine-5`; asked through the orchestrator, 2026-12-26): *"mimalloc is fine"*. It frees an old place without a stutter; the game takes more memory with it (up to 3.4 GB in the endless mine on Gaia, 2.5 before).
## 2026-12-26 (user, to orchestrator, about 18:35): mimalloc

- Told that the endless mine takes one new library for its memory (mimalloc, MIT licence), which took the stutter when a place comes or goes from 0.16 s to 0.06 s: *"mimalloc is fine... does that impact my 0BSD license?"* Answered: no (see `notes/orchestrator.md`).
## 2026-12-26 (user, to orchestrator, about 18:40): zeus; they ride the endless mine themselves, watched

- zeus may be used for the same-mine check on Linux (a folder of the pane's own, deleted afterwards): yes.
- Asked which model and effort a fresh pane gets that rides the endless mine before them: *"can I ride it while an opus pane monitors my game?"* So no pane rides it first this time: they ride, and an Opus pane watches the game's log and their notes meanwhile (`endless-2`, its maker, already Opus 5.6 high).
## 2026-12-26 (user, to orchestrator, about 19:15): the first ride of the endless mine

- *"that was quite something. I probably have a lot of notes, but my first thought is that I think my "rock as support" rule was a bit too loose... we're getting obvious rock supports everywhere... it's still pretty awesome though, at this point I'm honestly a bit overcome with how well that ran... the buffer stop seemed to come out of nowhere on me, maybe the LOD optimizations made it invisible for a bit... I wonder if we have a plan to put obstacles in the mines and such still... and dead end choices as well? I assume that's part of the plan just want to double check."*
- *"my thoughts on the "rock as support" rule: in general I think more timbers might be better but I have an idea for a better rule: rock supports have to be able to make a "triangular support" all the way to the ground at any point in the track(at least where it's supported by rock)... this would encourage more rock piers, but it would also not limit us to only rock piers, another level of track could still pass directly under... maybe you can rephrase my idea in a better way... anyways, that was a great ride I'm ready for your thoughts. should I run a longer ride? I paused for a long time (to tell my friends how awesome it was) and the pause probably gave my computer a long head start on generation."*
  - **A wish, with an idea of theirs for the rule (a suggestion, to be grilled, nothing built):** rock that holds the track up shows too plainly and too often; more timber in general; where rock supports the track it should be able to widen downwards like a triangle all the way to the ground, at any point of the track, while another level of track may still pass under.
  - **A fault they saw:** the buffer stop came out of nowhere.
  - **A question:** are obstacles and dead-end choices still in the plan. Answered from `PLAN.md`.
## 2026-12-26 (user, F8 notes in the endless mine, 20:32 to 20:38): the second, long ride

Session `X:\Games\minecart-endless-2\notes\playtest\2026-12-26_20-20-42`, seed 1424597614309102006, read by `endless-2`:
- At 13.0 km: *"floating gravel"*. A fault: the gravel bed under a straight stretch near a switch hangs in the air (place -1,2,18, line 0 at 93 m).
- At 15.0 km: *"one long boy"*. One thin post, well over 20 m tall, alone beside the track, holding one end of a bridge high above (place -2,1,20). Whether a joke or a fault was not said: to ask.
- At 19.0 km: *"this is what I mean about the rock supports being a bit excessive."* Tracks wind along the tops of rock walls and broad ridges as tall as the hall (place -1,2,26). The picture for the talk about their rock-as-support idea; seen again with `--place -1,2,26 --seed 1424597614309102006 --views @-71.88:-2605.16:570.10:-80.98:-2605.33:574.24`.
## 2026-12-26 (user, to orchestrator, about 20:50): the rock-as-support idea, second wording

- *"I think the triangle idea was me thinking wrong about something, nevermind that... I definitely think the rule should be that the track can use rock to see all the way to the floor or wall of a "place" (possibly limited to some angle) ... what do you think?"*
  - The triangle idea of 19:15 is withdrawn.
  - **An idea for the rule, not yet a decision** ("what do you think?"): a track may rest on rock where it can "see" all the way to the floor or wall of the place, possibly within some angle. What "see" means was asked back.
## 2026-12-26 (user, to orchestrator, about 20:55): a pane for the rock-as-support rule

- Asked whether a pane shall show their note's spot two or three ways, and on which model and effort: *"yes, set up that pane, opus high research and grill me with the first pane... or ask a pane that is already loaded with the correct context first if that makes sense."* So: a pane `rock-support`, Opus 5.6 at high effort, researches and makes pictures; the orchestrator grills them with it. A fresh pane was chosen: the resting panes that know this rock (`mine-roof`, `mine-shape`) have been open for two days; their round files are in its reading list.
## 2026-12-26 (user, to orchestrator, about 21:35): D, timber on rock

- After the page `rock-support` made: *"I like D, timber on rock. I realize I didn't get a shot of the rock that felt unsupported to me (the rock didn't connect to the floor much).... I would love to try D if that would be quick, otherwise I'll just run the same build again and get some more shots for you."*
  - **They like D** (rock rises from the floor only to a trestle's foot, wider downwards; trestles stay at 16 m). Not yet a decision to build it into the game: they want to try it on a ride first. The details (how steep, track close over track) are not asked yet.
  - **Another thing they saw and have no picture of:** rock that felt unsupported, "the rock didn't connect to the floor much". They will take shots on the next ride.
## 2026-12-26 (user, F8 notes on the ride of D, 21:39 to 21:51)

Sessions in `X:\Games\minecart-rock-support\notes\playtest`, read by `rock-support` (its readings in the orchestrator's tell file, 21:40 to 21:51). `endless-2`'s hidden games ran beside this ride until 21:42:44.
- (1) *"why is the default 80% speed?"* The new mine starts at 60 % (a leftover of the slow test rides). To ask: start at 100 %?
- (2) *"are these the only type of crossovers? I feel like the crossovers are pretty sparse so far from what I've seen"*. Not from D. Fact: the new mine lays one kind only, a short line from a lane to its neighbour, on side-by-side stretches; level crossings are not built.
- (3) *"unsupported track"* and (4) *"more"*: in D, track with another close below hangs in the air, here for tens of metres and at a fork (seed 10725793620405670055, place -1,0,2).
- (5) *"besides all the unsupported track this looks damn good"* (seed 11348424088564981510, place 0,0,1): **they like the look of D**; the hanging track is the one thing they name against it.
- (6) *"couple more super long timbers"* and (7) *"another long one"*: single bare posts several times as long as a trestle is high. So "one long boy" of the earlier ride is a fault. Cause as read: the 16 m limit is asked under the middle of the track only; a leg that misses its rock may go down 80 m. In today's game too.
- (8) *"not sure if you're aware the switches that denote the actual junction point have been removed"*: reading (to confirm): the switch stand of the old game, a post with a plate beside the points, is not drawn in the new mine.
- Also in that ride: they hit a buffer stop at 1026 m, having gone straight on at a switch 40 m before it.
- (9) At 23.2 km: *"jumps seem pretty rare. also tracks are not supported here"*. Jumps: the first lift-off of the ride, one in 23.2 km and 57 switches; not from D; "how many jumps" was tabled by them until there are more obstacles (`PLAN.md`, `mine-6`). Not supported: the straight that ends at the gap hangs free in a deep shaft, lines run below (seed 11348424088564981510, place 5,-4,31).
## 2026-12-26 (user, to orchestrator, about 22:30): after the ride of D; the night

- *"I like all your ideas and fixes and I'd like you to try as many of them as you reasonably can overnight. for 1. What holds a track that runs over other tracks... I would say lets try your ideas but also: maybe we can limit the track formula so that doesn't happen in as many ways and simultaneously play with the rock formula(s) too maybe... we could use more randomness like minecraft if possible anyways... I'm impressed so far but everything to me is still open to being changed as long as it meets the requirments we've agreed upon... I'd say we've met/exceeded the requirements in a lot of ways, but I can see some flaws in both of our ideas/requirements: the rock supports (or in D lack of supports) as you already know; the general vibe is a bit repetetive, we get a lot of the same curves; maybe some more I forgot (it's late). any final thoughts/ discussions before I leave and let you run wild overnight?"*
  - **A go for the night:** try as many of the ideas and fixes named today as is reasonable (the supports for a track over tracks; the long posts; the start speed; the switch stand; the buffer stop's warning).
  - **For a track over tracks, their additions (suggestions):** limit the track formula so that it happens in fewer ways; play with the rock formula too; more randomness.
  - **Standing:** everything is open to change as long as it meets the requirements agreed upon.
  - **Flaws they name:** the rock supports, or in D the lack of supports; the ride is a bit repetitive, "a lot of the same curves".
## 2026-12-26 (user, to orchestrator, about 22:45): the night of 26 to 27 December

Asked through the dialog before they left:
- **Three panes through the night, Opus 5.6 at high effort:** `endless-2` (the endless mine's faults and small fixes), `rock-support` (D with nothing left hanging), a fresh pane for the same curves. A pane whose memory fills hands the same job to a successor on the same model and effort (PROCESS, Handoff).
- **What may land on main overnight: only mends of faults**, once the whole gate is green: the buffer stop, the floating gravel, memory, the longer pictures, the start at 100 percent, the switch stands. D, the frame astride, changes to how track is laid and to the rock stay on branches as files for them to ride first.
- **The orchestrator hands over** to a new orchestrator pane (Fable 5.2, medium effort) once the night's jobs are out; that pane watches the night and writes the morning page.
- **The MacBook:** *"Yes, I unlock it now"*: the test with a window at 720p may run tonight.

## 2026-12-27 (user, to orchestrator, about 11:50): after riding the three files of the night

- *"I played 1, 2 and 3. I like all the changes youve done with 2 and 3, I think the D ideas are great. I was wondering what you think about some of my notes. I played 1 blind before I even read much of your 1, 2, 3 list and had a lot of thoughts, some of which were definitely addressed in 2 and 3..."*
  - **Liked:** D (timber on rock), D with the two ideas ("great"), and the varied curves. In their note on the ideas file: *"this is probably the best version of the endless that I've played yet"*. No word yet on what goes into the game.
- **Their notes on file 1 (the game as it is), `X:\Games\minecart-endless-2\notes\playtest\2026-12-27_09-56-50\notes.md`, in their words:**
  - Too much: *"a lot of floating rock. a little is fine but in this build it's too much"*; *"rock above track holding other track"*; rock supports *"floating in what feels like space"*.
  - Cracks in the rock *"on occasion is actually really cool"*, that one *"a bit much/long"*.
  - The big rooms: *"we're just in a huge room and the tracks aren't being 'creative' they're just going wherever they want in the room"*.
  - What they love (notes 7, 8, 10 to 18): small areas where *"all the different supports mix so well together and we can peer into other tunnels with different lines"*; cracks in the ground with another track seen through them; the shaft, *"one of the better rooms"*; tracks that *"split and run along both walls"*; wall supports: *"the supports are really one of the best parts about the game right now"*.
  - **Their idea (a suggestion, note 9):** *"I wonder if the problem is that we just have a few types of 'hollows' and we try to put them wherever we can, but really we need one formula that randomly connects track that's close by with cave systems... expanding on what's good in the smaller areas. I still LOVE seeing large caverns like this, but I want to see tracks latching on to every part of the cavern they can find. Attached to the walls, running along the floor... winding in and out like some of the existing tunnels... and maybe some more rock piers"*.
  - **A question (note 13):** *"maybe we should render the bottom of the ties in situations like this?"* (a track seen from below).

## 2026-12-27 (user, to orchestrator, about 12:00): D with the two ideas and the varied curves go into the game

The orchestrator pane of the night had answered their notes at 11:51 and asked whether D with the two ideas and the varied curves go into the game. Their answer, given to the new orchestrator pane:
- *"the old orchestrator is asking me whether D with the two ideas and the varied curves go into the game and I say yes to that.  The wall-and-floor work would build on it, agreed."*
  - **Decision:** D (timber on rock, nothing left hanging), its two ideas (tracks over one another in fewer ways; more randomness in the rock) and the varied curves become the game on main.
  - **Agreed as the direction after it (a goal, not yet grilled):** the caverns stay, and how track runs through a big one changes: it keeps to a wall or the floor and crosses open air only on a short bridge or a rock pier. Their own picture of it is note 9 above. It is built on top of D, as one more file to ride.
- **How long they rode each file, by the logs** (so that nobody reads more into a short ride): file 1 for 69 minutes and 67 km; D for 20 minutes; D with the ideas for 3 minutes, 2.9 km; the curves for three and a half minutes, 2.9 km, no notes. The three have never been ridden together in one game.
- **Still theirs to say:** the undersides of the ties (their note 13); the look of the frame astride; which of the three curve changes stay if one is not felt.

## 2026-12-27 (user, to orchestrator, about 12:05): who builds it in, the test before it lands, the ties

Asked through the dialog:
- **Who builds D with its two ideas and the curves into the game:** the two panes that made them, in turn, both Opus 5.6 at high effort as they are: first the one that built D (`rock-support-b`), then the one that built the curves (`same-curves`).
- **What it must prove before it lands** (their own words in place of the three options offered): *"Land the changes after a test on Gaia.  After that run a test on the Macbook and we can determine if it needs any more optimizations.  the goal is 60fps."*
  - **Decision:** it lands on a clean test on Gaia; the MacBook is measured after the landing, and what it shows is talked through with them.
  - **Goal (not a bar for the landing):** 60 pictures a second on the MacBook.
- **The undersides of the ties** (their note 13): *"Yes, and land it unseen"*: a resting pane draws them, and it goes into the game once all tests pass; they see it in their next ride.

## 2026-12-27 (user, to orchestrator, about 12:07): the other things we have been waiting on

- *"I also would like the other things we've been waiting on built in with this.  More obstacles types, dead end choices... anything else pending?"*
  - **A wish, not yet grilled:** more kinds of obstacle and the choices that lead into a dead end are to be built now too, beside the joining of D and the curves. The plan has them as the rounds `obstacles` (the look is theirs to design, sketches first) and `mine-6` (obstacles all through the ride; blockages only behind a choice).
  - "Dead end choices": the orchestrator's reading, to be confirmed: more kinds of thing that close a track than today's one buffer stop, and how the choice at a switch that leads into one is met (`notes/rounds/mine-5.md`, "Item 4", four ways).
  - They ask for the list of what else is pending; it is on their page (`notes/now.html`).

## 2026-12-27 (user, to orchestrator, 13:38 to about 14:15): a fresh pane for the curves; the obstacles' grill, round 1

- *"yes, start the fresh pane.  I closed the old orchestrator.  Grill me on the obstacles"*: `same-curves-b` (Opus 5.6, high effort) takes the curves over from `same-curves`, whose memory was summarized twice.
- Told plainly before the dialog: the set they picked on 24 December is built and lies only on the test yard and in the old mine; the endless mine has only jump gaps and buffer stops.
- **What comes first: the picked set goes into the endless mine first** (boulders, rocks fallen on one rail, rail ends curled or snapped at a missing rail, the broken timber under it), as a file to ride, once D and the curves have landed. New kinds are sketched beside it.
- **"Dead end choices", in their words** (typed in place of the options; it corrects the orchestrator's reading):
  - *"In the released version we have some options at switches (choices) that are obviously bad.  Buffer stops or just dead ends... Right now in the endless mode we only have buffer stops and only in multi-lane areas... I want track to come to an obvious end right after a switch that's not in a multi-lane area (I call the multi lane areas highways).. so the player has to make a more suprise decision. We can end the track in any way (randomly based on the seed/location as usual)... there can be a buffer stop, there can be mangled rails that just end (and send the cart flying off), there can be a boulder on the track as we've tested in other areas... and the track can even continue on after the boulder... we want to try to not reduce number of actual good choices a player can make (at intersections)... so if the track is going to continue on after a boulder then ideally that would not cost us a valid line/route... and it's why I see most of the dead choices being sprinkled on top of the existing track (adding new choices that quickly come to an end in one direction insetad of turning good choices into dead ones).   A dead end choice is any route/choice I can make at a junction that causes automatic death/ end of game... we have these on highways now in the endless mode and they are great, but outside the highways is mainly what I'm after."*
  - **Their word:** the stretches with tracks side by side are **highways**.
  - **Wish:** outside the highways, new switches whose one way comes to an obvious end right after the switch; added on top of the track that is there, so that no good choice is lost. **How it ends, by seed and place:** a buffer stop; mangled rails that just end and send the cart flying off; a boulder, after which the track may even go on (then ideally not at the cost of a real line).
  - **Their definition:** a dead end choice is any way one can take at a junction that ends the game. The ones on the highways today "are great".
- **A boulder with no sign before it:** *"Bare ones too, I judge in the ride"*.
- **To be sketched next, from their words:** other warning signs; the cart full of TNT. And typed:
  - *"In place of the thing I'm supposed to lean under, how about some piece of mining equipment coming through the wall that you have to lean under...or something else coming out of the wall. if that's too complicated for the endless world and/or you don't have other ideas, we can just remove the platform for now, it's not that much different from other obstacles."* (A suggestion; taking the platform out for now is allowed.)
  - *"A comic ending to me involves being flug off a high track or crashing into a bunch of TNT and exploding... we don't have to work on that yet though, more an idea for later..."* (For later.)

## 2026-12-27 (user, to orchestrator, about 14:30): the obstacles' grill, round 2: the dead end choices

Asked through the dialog, after being told that their rules of 17 and 18 December (no dead end in a hall; as short as it can go) were made for the old mine, and that in the new mine every track drawn can be ridden.
- **Which way ends at a new dead end switch:** either, by seed and place. Sometimes straight on ends and one must lean to live, sometimes the way one leans into ends.
- **Where they may stand** (typed, wider than the options): *"anywhere, even a highway exit, as long as you can see it a bit before the switch/choice point"*. **Requirement:** the end is seen a bit before the place where one chooses. The rule of 17 December about halls is set aside for the new mine.
- **Behind a boulder:** both: mostly a short piece of track for show that soon ends or runs into rock (nobody rides it, no real way is lost); now and then a boulder on a real track that another way still reaches.
- **The proof before their ride:** a fresh pane (Opus 5.6, high effort) takes step 3 of `into-the-game` over from `endless-3`, whose memory was summarized twice.
- **Taken as said, told to them before the dialog and not objected to:** the end stands as close after the switch as it can; the wood platform to lean under stays out of the endless mine until their mining equipment is sketched.

## 2026-12-27 (user, to orchestrator, about 14:31): clean up; the orchestrator controls the tabs; avoid the summarizing

- *"any panes or worktrees need closing? we should clean them up... you control all the tabs in this space if you need to start up new ones or close down old ones, please do.  I do want to avoid the summarizing"*
  - **Standing word:** the orchestrator starts and closes the panes of the minecart workspace as the work needs, without asking each time.
  - **Goal:** no pane works on with a summarized memory; a fresh pane takes over from the notes instead.
  - **The orchestrator's reading, told to them:** a new pane gets Opus 5.6 at high effort, as they chose for every pane today; another model or effort is still asked first. Folders that hold work which is not in the game are not removed without their word. The pane `sound` stays theirs.
- **Closed on it, 14:35:** `tunnel-land`, `ride-check`, `camera-bends` with folder and branch (all of it on main; a ride log of theirs kept in `X:\Games\minecart\notes\playtest`). Panes only, folders and branches kept: `rock-support-b`, `impl-mine-2`, `mine-roof`, `mine-passages`, `site-controls`, `mine-chores`, `impl-mine-5`, `mine-shape`.
- **The obstacles' two jobs, started on that word:** `obstacle-sketches` (the cart full of TNT now; warning signs and what comes out of the wall once they have said what they picture) and `mine-obstacles` (their picked set into the endless mine, then the dead end choices; starts when the curves have landed). Briefs: `notes/rounds/obstacle-sketches.md`, `notes/rounds/mine-obstacles.md`.

## 2026-12-27 about 18:30: resting panes are no longer summarized; the MacBook

The orchestrator had asked whether to turn off the setting by which Claude Code summarizes a pane that sits idle. The user: *"yes turn off idleCompaction. I'll get the macbook up in a few.."*

- Done at 18:31: `"idleCompaction": false` in the user's own Claude Code settings (their home folder, not this repo). Nothing else in that file was changed. Whether panes that are already running pick it up is not known; a pane started from now on does.
- A pane whose memory fills while it works is still summarized; that is another thing (two builders reached it today after 50 and 27 minutes) and the rule "no pane works on summarized" stays.
- The MacBook: the user wakes it; `endless-4` starts its measuring there when they say it is up.

## 2026-12-27 (user, to orchestrator, about 20:34): after riding the obstacles file

- *"I rode the obstacles file.  It seems fine for now, the obstacles don't add much on their own, but i wonder if adding the dead end choices will add more stuff to avoid in the game.  does the obstacles ride include any of the other changes we've been working on?"*
- Not yet said: whether the obstacles go into the game, and whether the dead end choices start now (asked).
- One F8 note with no text at 315 m (`X:\Games\minecart-mine-obstacles\notes\playtest\2026-12-27_20-24-44`, mine 17142666499134212666, place 0,0,1), camera flown above and beside the timber: what was meant is asked.

## 2026-12-27 (user, to orchestrator, about 20:43): the obstacles go in; the dead end choices start

- *"yes, add the obstacles and start the dead ends.  My note was a mistake most likely.  Is there also a pane working on having tracks/caves align more so that tracks are more likely to run along walls and such?... I remember having a conversation about that..."*
  - **Decision:** round A of the obstacles lands on main as ridden; the pane `mine-obstacles-c` (Opus 5.6, high effort) builds round B, the dead end choices.
  - The empty F8 note was a slip.
  - The wall-and-floor work has no pane yet; its one plain question was put to them.

## 2026-12-27 (user, to orchestrator, about 20:49): what the big rooms should do

Asked in plain text: when riding through a big cavern, how much of the time out over open air.

- *"I think if every wall (and the floor) had at least one track running along it, I would be happy.  The amount of bridges, trestles, etc that aren't on walls isn't as important as the walls/floor being barren I think (and that I don't ride along the walls/floor that often in large rooms).  Curious what you want to do about it"*
  - **A goal (their "I would be happy"):** in a large room every wall, and the floor, has at least one track running along it; and the rider's own way goes along a wall or the floor often.
  - The amount of bridges and trestles out in the open matters less. This loosens what was agreed at 12:00 (open air only on a short bridge or a rock pier).
  - A proposal for how to go about it was put to them.

## 2026-12-27 (user, to orchestrator, about 20:56): the wall-and-floor pane starts

- *"go ahead with the wall-and-floor plan in a new pane, opus high.  But let me know if you want me to test a new ride version"*
  - **Decision:** a pane `wall-and-floor` (Opus 5.6, high effort), pictures first. Brief: `notes/rounds/wall-and-floor.md`.

## 2026-12-27 21:03 (user, to orchestrator, through the dialog): the shorter wait goes in; a speed pane

- **Add the shorter wait** (yes). Told in the question: on the MacBook their mine waits 55 s now, 40 to 41 s with it; margin in the first minute as little as 21 s instead of about 47; nothing came late from it.
- **Start a speed pane** (yes), Opus 5.6, high effort: the late places on the MacBook, then 60 pictures a second; it adds the shorter wait first. Brief: `notes/rounds/speed.md`.

## 2026-12-27 (user, to orchestrator, about 21:12): the dead end switches

Shown the first switch in three places, and told the orchestrator found the end too easy to miss.
- *"I like the dead end switches for now lets add them"*
  - **Decision:** the end stays as drawn (stop, red lantern, lamps as they are). They go into the game.
  - **The orchestrator's reading, told to them:** this first kind lands once the tests and a hidden ride pass; the other ways of ending (straight on ending, mangled rails, boulders, highway exits) follow with a file to ride.

## 2026-12-28 14:08 (user, to orchestrator): after trying the file with every kind of dead end

- *"I tried ride-endless-all-ends.cmd and it seems fine from what I tried... I say we leave it for now.  did that include the changes that put more tracks on walls like we were talking?  the macbook is unlocked and plugged."*
  - "Leave it for now": whether that means the dead ends go in as they are, or stay out, was asked back.

## 2026-12-28 14:12 (user, to orchestrator): the new dead ends and the rocks rule go in

Asked: add the new dead ends and the rocks fix to the game (half as many rock falls), and make a file to ride the wall tracks?
- *"yes, no more changes needed for the obstacles for now.  what other things do we have pending before we start on the wall track stuff, and where do I see the wall track pictures?"*
  - **Decision:** branch `mine-obstacles` (d6c94f8a) lands. No further obstacle changes for now.
  - The wall-track file waits: they look at the pictures first and ask what else is pending.

## 2026-12-28 14:41 (user, to orchestrator): the TNT cart, the cart itself, highways

- *"I like the TNT cart with the brim overflowing and spilling on the ground.  I like that it has a mixture of indivudual sticks and bundles.  Better if it (at least the ones on the ground) are random with the seed.  Here's how I want it to work and I'm not sure if this clears up all the questions:  I want it to work like any other obstacle... but I do want it to explode and the explosion can be a whole round of its own... and this will impact any multiplayer ideas (though I have ideas for when we come across this)...because we have to reset the obstacle (basically I think we reset it when/where we can but either way if a player runs into it, they died).   the seed should always determine where TNT carts are so it's always the same for every player, just like other obstacles/blockages.  It is okay for any obstacle/blockage to be directly in a player's path, as long as they have a choice to get out of the way the same way we do today with the obstacles/blockages I just tried.  We'll use the same cart as the player cart for TNT, but before we can implement the TNT I think we need to do another pass at the cart.  I have a lot of thoughts about the cart, I think I want to make it look a bit bigger, I was playing with the tuning a bit already.  I worry messing with the tuning after the TNT could cause us to need to take another pass at the TNT cart, but I'll let you tell me whether or not that's correct.  I may want to make a few cart variations which would mean I have a few TNT cart variations as well.  The TNT carts definitely need the same December christmas lights though. And yes I think they should mostly lie on the rails, but can be a bit off as long as the general obstacle rules follow.  I would also say highways need some work, the crossovers aren't random enough and always span the full highway, either highways need to be longer or the crossovers and obstacles need to be more frequent...it should feel a bit like a maze..."*
  - **TNT cart:** overflowing and spilled on the ground; single sticks and bundles mixed; the spilled ones at least vary with the seed; mostly on the rails, sometimes a bit off; the player's cart model; the December lights; placed by the seed, the same for every player.
  - **Requirement, for every obstacle and blockage:** it may stand directly in the player's path as long as there is a way out, as today.
  - **Wish, a round of its own:** it explodes. Reset for multiplayer: their ideas when we come to it.
  - **Order:** another pass at the cart comes before the TNT cart. They want it to look a bit bigger, and may want a few variations.
  - **Wish, highways (not yet grilled):** crossovers more random and not always the full width; longer highways, or more crossovers and obstacles; *"it should feel a bit like a maze"*.

## 2026-12-28 15:01 (user, to orchestrator): their cart tuning becomes the default; flanges inside the rails

- *"I'll keep playing with the tuning, but here's a less exaggerated version of the cart that I worked on just now. [Copy tuning snapshot: `notes/tuning/user-2026-12-28.toml`] ...I'll test with that for a while in our future tests if you can make sure that gets set as the default tuning, and I'll continue to tune it as I test your work.  I know that I want the flanges of the wheel to actually sit inside of the rack (it clips through the steel rail right now)"*
  - **Decision:** this tuning is the default for now ("for a while"); they go on tuning it.
  - **Requirement:** the wheel flanges sit inside the rail ("rack" read as rail).

## 2026-12-28 18:12 (user, to orchestrator): after riding the new cart

- *"I like the new wheels except the flange needs to be a bit thicker.  giving the new cart tune a second look I definitely like the old cart still, but with the new wheels, if I can tune the flange thickness I'll go in and tune that"*
  - **The orchestrator's reading, told to them:** the old cart's body with the new wheels of their snapshot; flanges a bit thicker; a slider for flange thickness.

## 2026-12-28 18:19 (user, to orchestrator): the tuning panel

- *"we can also have a pane work on the tuning panel, make it fit the XP theme... we'll have a whole UI library sooner or later haha... we can explore how to make it a bit more user friendly as well"*
  - **A wish:** the F2 panel in the XP theme, friendlier; explored first. A UI library "sooner or later". Brief: `notes/rounds/tuning-panel.md` (Opus 5.6, high effort).

## 2026-12-29 15:19 (user, to orchestrator): the pad, and the website

- *"yes to X and Y.  We should remove the tab key as the switch from easy/hard, and keep that in the menus.  Yes pressing A can let you type a seed."*
  - **Decision:** Y is "same ride again", X "new ride" (as proposed); easy or hard is set in a menu and the Tab key no longer switches it; A on the Seed row opens the digits. Brief: `notes/rounds/pad-menus.md`.
- *"My thoughts on the site are: A) when viewing the website on desktop, there's a huge empty space that came into existence recently by way of the controls menu getting longer.  A couple ideas to fix that: 1 make the layout more flexible somehow and take up more space sideways; 2 split the controls menu into tabs so that it shortens up.  B) On mobile, the field guide pictures sometimes scroll horizontally, we should make them shrink instead of scroll in that case."*
  - **Wishes:** A, either idea (both to be shown); B, shrink, no sideways scrolling. Nothing about going live yet. Brief: `notes/rounds/site-layout.md`.

## 2026-12-29 15:27 (user, to orchestrator, through the dialog): the wheel's recess, easy and hard

- Wheels: **yes** to a recess slider, their tuning of the evening of 28 December as the default with a 3 cm recess, `ride-cart.cmd` rebuilt.
- *"Remember it.  We also need to brainstorm a hud indicator to show that you're in hard mode."*
  - **Decision:** easy or hard is remembered. **Wish:** a mark on screen for hard mode, to be brainstormed.
- *"Add the row, yes, but if the setting was changed at all during the run your final score should always say the easiest mode you were in... this will be important later if we start actually saving scores.  If you did most of the ride in hard mode but switched to easy mode for a few seconds and then back to hard mode, your final score should reflect "easy mode""*
  - **Requirement:** a run's score shows the easiest mode ridden in during it. The score card gets an easy/hard row.

## 2026-12-29 16:11 (user, to orchestrator): the website goes live

- *"yes put the site live"*
  - **Decision:** branch `site-controls` (the controls window with tabs, the Field Guide drawings) goes onto main and so onto the public site. To `site-layout` they had said: *"tabs is fine and I think the small writing is fine for now"*.
## 2026-12-29 (user, to site-layout): the controls in tabs, the guide's drawings shrink on a phone

- *"tabs is fine and I think the small writing is fine for now"*
  - **Decision:** the website's controls window gets three tabs (not the wider page), which closes the empty space beside it.
  - **For now:** the guide's drawings shrink to fit a phone, with the very small writing that brings. Nothing said about going live. `notes/rounds/site-layout.md`.
## 2026-12-29 16:02 (user, to cart): the cart is approved

- *"this all looks great, we can make the default 4cm and I approve"* (and in the ride, F8: *"4cm looks good"*)
  - **Decision:** the recess is 4 cm by default; the cart's round (the old body on their evening wheels, flanges inside the rails, the sliders for flange and recess) goes onto main.

## 2026-12-29 16:26 (user, to orchestrator): the sign for hard mode is the red plate

- *"I like the red hard hud indicators, lets go with that"*
  - **Decision:** of the three drawings (`pad-menus`), the second: a small red plate HARD over the speed, with its outline look and "counts as easy" for a ride on hard that was on easy earlier. Not said: whether the menus may land; that still waits for their ride.

## 2026-12-29 16:52 (user, to orchestrator): the menus, after seeing `pad-menus`; to be done later

- *"we aren't re-using the "pick a seed" window from the pause menu... we should reuse it.  at this point the crash menu should be redone as a window just like the pause menu as well. [...] I think we could actually make the pause menu and the crash menu the same menu, just with different headings and text in certain places mostly... from the crash menu we should also get access to the taskbar and such."*
- Controller icons: *"We should see if there's some kind of controller icon library.  if someone plugs in a PS4 controller or something we might want a different icon, but for my xbox 360 controller we probably want just a green A... if we can find a library or some pre-made free/open source icons then lets use that, if not that's probably fine"*
- Key names: *"I want the keyboard controls removed from the crash menu and the pause menu, because it's confusing to see "Y / R" or "X / N"... we can keep the functionality of those keys but I don't want to see them on the buttons UNLESS we can find the icons I was talking about (I'd also want keyboard key icons as well)  lets apply this methodology to all menus..."*
- **Decision:** *"I also want to remove the "time runs at x" stuff from the HUD and I want to remove the controls for speeding up and slowing down time, that would be something I'd only want to access from developer tools, it's cheating imo."*
- To brainstorm: *"how to make the hud in game match the theme of the pause menu/xp...but the HARD plate stays until that's decided."*
- **Order:** *"Before we start on any of this new stuff,  lets go through all the in-progress tasks (or finished worker panes/worktrees) and I'll help get them finished up however I need... so all this menu stuff can wait a bit for that"*

## 2026-12-29 19:05 (user, to orchestrator): the controller menus and the late places go in; tidying

- *"yes, put the controller menus and the HARD plate in. The macbook fixes can go in as well."*
  - **Decision:** `pad-menus` lands; then `speed-late` (the late places' mend). The work on 60 pictures a second was not named.
- *"The christmas lights I might decline.  We'll see after the new world is finalized."* (PR #2: no answer to the contributor yet.)
- *"tidy up the cart, website, obstacle and dead end worktrees and panes.    Lets walk through everything else one thing at a time"*

## 2026-12-29 19:18 (user, to orchestrator): the features.txt line for the controller menus

- *"yes, add that line"*: under "Built, coming in the next release": Controller: Y for the same ride again, X for a new one, type any seed, easy or hard is remembered, and a HARD sign shows when you're on hard. Given to `pad-menus` with its landing.

## 2026-12-29 19:34 (user, to orchestrator): the tuning panel

- *"for the tuning menu I like option 1 the tabs..."*
  - **Decisions** (dialog): built from the pause screen's windows; "Copy tuning" also saves camera and picture settings, added at the end of the file; a "Load my last copy" button, the start stays with the defaults; the settings that do nothing in the endless mine are left out now (they chose this over an "Old mine" tab, so the old mine is no longer tuned from the panel).

## 2026-12-29 19:48 (user, to wall-and-floor-b): the walls, after the second pictures

- *"the version with rocks+track changed does seem better. I'd almost want to have it turned up a notch... but I can do a test of it (without turning up a notch)"*
  - A file to ride as it is (`ride-endless-walls.cmd`). Still open: whether a cave may lose a way out for wall tracks (the default keeps them).

## 2026-12-29 19:55 (user, to orchestrator): the cart full of TNT, the look

- *"I want the tnt to be spilled on the ground. we can use the same cart now that we've agreed on the design... right?  It doesn't need a warning before it..."*
- Through the dialog: the cart stands full with sticks fallen around it (not tipped over); on the rails or knocked off, by the seed; red. Of the look: *"I want it exactly like on obstacle-sketches/index.html... we already discussed this I thought.  Tied bundles and single sticks (at least on the ground).  It's the fourth option on the site.  The spill could be random based on the seed/location"*
  - **My reading:** tied bundles, overflowing with bundles and single sticks on the ground (the fourth picture in its row on the sketch page); their approved cart, same size; no warning before it; the spill from the seed and the place.

## 2026-12-29 20:12 (user, to orchestrator): features.txt, the dead ends

- *"yes, add that line"*: under "A new mine": Dead ends: at some switches one way ends in a buffer stop, torn rails or a boulder, so look ahead before you choose.

## 2026-12-29 20:15 (user, F8 note in the wall ride): a fault on the pause screen

- *"keep forgetting to tell you the text when starting up changes size when you're on the pause screen... it gets way bigger."* Goes with the menu redo. Pictures: `X:\Games\minecart-wall-and-floor\notes\playtest\2026-12-29_20-14-25`, note 1.

## 2026-12-29 20:41 (user, to orchestrator): features.txt, the timber on the rock

- *"yes, add that line"*: Timber that stands on the rock: supports rest on ledges and stone under the track, not out in empty air.

## 2026-12-29 20:41 (user, to orchestrator): features.txt, the curves

- *"yes, add that line"*: More kinds of curves, so the ride repeats itself far less.

## 2026-12-29 20:41 (user, to orchestrator): no features line for the ties

- *"skip it"* (tracks overhead show their ties and rails from underneath).

## 2026-12-29 20:46 (user, to orchestrator): the Field Guide names

- *"those names are fine"*: Lanes, Plunge, Level crossing, Other lines, Handing over.

## 2026-12-29 20:48 (user, to orchestrator): the floating rock and the crack are closed

- *"the "a bit much" may have been a reference to a long timber? or maybe it was that we were riding on top of a cave for a long time... kinda hard to fix that one and kinda rare.  I think we can ignore my note for now.  and yes same for the floating rock, I think we've fixed it."*

## 2026-12-29 20:49 (user, to orchestrator): the MacBook is ready for 60 pictures a second

- *"the macbook is unlocked and plugged"*. `speed` begins step 3.

## 2026-12-29 20:57 (user, to orchestrator): the night

- To *"Is it OK for the four panes to keep working overnight with those limits?"* (they finish what they are doing; nothing goes into the game or onto the website; no new jobs; a summarized pane is replaced by a fresh one, Opus, high effort): *"yes"*

## 2026-12-29 21:11 (user, to orchestrator): the new tuning panel goes into the game

- *"I haven't played with every setting on the tuning page, but it all looks and feels right, we can add it"*
  - **Decision:** `tuning-panel` lands tonight, the one exception to "nothing goes in overnight". Not said: the features.txt line (asked separately); whether any number they copied should become the default (my reading: no, it is kept as their copy).

## 2026-12-30 11:04 (user, to orchestrator): no features line for the tuning panel

- *"nah, the F2 panel doesn't need a line on the website."*

## 2026-12-30 11:07 (user, to orchestrator): the game carries the changed graphics library

- To *"Do you want the game to carry our changed copy until then?"*: *"yes, carry it for now."*
  - **Decision:** the game carries its changed copy of `wgpu-core` (the Mac's buffers reused) until the fix is in `wgpu` and Bevy picks it up. `speed-b` puts it in and lands it. Not said: offering anything upstream (nothing public without their word).

## 2026-12-30 11:09 (user, to orchestrator): only 0BSD code in the project

- *"Remember we can only include 0BSD code in this project..."*
  - **Requirement:** no code under another licence is put into the repository. This stops the copy of `wgpu-core` (MIT / Apache 2.0) agreed just before; neither the copy nor the patch file lands. The orchestrator asked without saying the licence plainly. My reading: libraries fetched at build time are not "included" (Bevy, wgpu and mimalloc are used so).

## 2026-12-30 11:14 (user, to orchestrator): the fork; the generator should not be able to make such faults

- *"1 yes you can make the fork with MIT/apache."*
  - **Decision:** the changed `wgpu` lives in a public fork under its own licences; our repository only names it. Given to `speed-b`.
- *"Are either of those caused by the wall-and-floor stuff? [...] that makes me think the wall-and-floor changes we've started exploring is a route we don't want to go down.  In my mind, the algorithm/formula that we use to generate the tracks/world should not be capable of these mistakes, thoughts?"*
  - **Still being talked through** (mine 261's missing way in; the hanging spiral). Nothing decided about the walls.

## 2026-12-30 12:23 (user, to orchestrator): on the track rules, still being talked through

- *"A) the stricter rules should apply to the track, so that track can't be so close together that it causes that spiral, right?  Then do we really need 2? B) what actually caused the first room to have no door available?  I wonder if the track formula can create track that goes above the starting point (infinitely?)?  I think I noticed this in one of my last runs, could that be getting in the way?"*
  - Answered: rules on the track first, the check as a test over many mines rather than a redo in play; the start is one layer under a hard top, track above cannot block the way in; 261's cause needs a run.

## 2026-12-30 12:30 (user, to orchestrator): the track rules first; the walls pause

- *"yes, start that pane and pause the walls"* (Opus 5.6, high effort, as named to them).
  - **Decision:** pane `track-rules` (`rounds/track-rules.md`); `wall-and-floor` paused, its branch and ride file kept.

## 2026-12-30 12:41 (user, to orchestrator): the TNT cart goes into the game

- *"the TNT looks good, we can put that int the game.  I encountered a couple really quickly"*
  - **Decision:** `tnt-cart` lands. Not said: the features.txt line (asked separately); whether how often it comes should change (it stays as built).
## 2026-12-29 20:08 (user, to tnt-cart): broken wheels on the TNT cart

- *"we should give the TNT cart roll a 0 to 4 (even chance) for a number of wheels to be "broken" on the cart... based on the seed/location"*
  - 0, 1, 2, 3 or 4 broken wheels, one chance in five each, by the seed and the place; every TNT cart, on the rails or off.
- Through the dialog: a broken wheel has **come off** and lies on the ground beside the cart, or is **simply gone** (the axle's end is bare); the seed says which. Not chosen: a bent wheel, a wheel with a chunk missing. The cart **sags** at that corner until the axle rests on the rail or the ground; with all four gone it sits flat and low.

## 2026-12-29 20:14 (user, to tnt-cart): the spill goes the way the cart leans

- *"another nice detail would be to give the spill a slight bias towards the missing wheel/lean of the cart"*
  - **My reading:** of what lies beside the track about 2 in 3 on the side the cart leans to (it measures 65 in 100), and a little toward its low end; the rest anywhere; none for a cart that stands level.

## 2026-12-30 13:27 (user, to orchestrator): the TNT line; a release after the track rules; the MacBook

- *"yes add the line.  I think when we figure out this issue with the track rules, if that's rock solid I'm thinking it's time to create a release.  I also have the macbook unlocked for  you."*
  - **Decision:** the features.txt line for the TNT cart. **Intent, not yet the word to release:** a release once the track rules are solid. The MacBook is free to use: `mac-check` looks at today's main there.

## 2026-12-30 14:33 (user, to orchestrator): the next release has the new mine; a clean-up after it

- *"yes, make the new mine the one players get.  I wasn't aware that the old mine was even in the new main branch, after the release we should run a purge/review of the whole codebase, lets find the code that should be thrown out, consolidated, or optimized... as long as the game works the same as it does today (especially if it improves performance)... but yes to clarify, my intent was to have the download/release be the old mine until we have this world polished and I believe we're close (main thing is making the formula bulletproof)"*
  - **Decision:** the next release is the new mine (`PLAN.md`, `mine-8`); until then the download stays the old one. The thing still to do first: the generator cannot make its mistakes (`track-rules`).
  - **Decision:** after that release, a review of the whole codebase: throw out, consolidate, optimise. **Requirement:** the game works the same as before it; faster is welcome.

## 2026-12-30 14:45 (user, to orchestrator): a lower resolution while fullscreen; the MacBook on vacation

- *"also we will want a way to change the game resolution while still being fullscreen.  I'm taking my macbook with me on vacation, I'll communicate with you via VPN... should be mostly a non-issue for you but I'll be testing from the macbook if I have some free time, I'll want to keep it full screen while possibly using a lower resolution... that can come with this release ideally"*
  - **Goal (for this release, "ideally"):** a chosen, lower resolution while the game stays fullscreen, above all on the MacBook. Not asked yet: when they leave; how the choice should look.

## 2026-12-30 14:49 (user, to orchestrator): the resolution pane; the MacBook is cut off

- *"yes start it, opus high.  I'll say I'm cutting you off from the macbook if/when you're done with your current test."*
  - **Decision:** pane `resolution` (Opus 5.6, high). The MacBook is theirs again: `mac-check` is done, nothing of ours runs there; no pane tries to reach it.

## 2026-12-30 15:13 (user, to orchestrator): the resolution setting

- *"I like the slider without the pause screen line... you could put a little button next to the "Display" dropdown in the pause menu though, which could take you to display settings."*
  - **Decision:** the slider in Display Properties (look 1); no "Resolution" line on the pause window; a small button beside the "Display" box there opens Display Properties.

## 2026-12-30 15:50 (user, to orchestrator): the resolution setting goes in

- *"the resolution works for me, it's ready for the next release... now we just have the generation rule fixes right?"*
  - **Decision:** `resolution` lands. Not said: the features.txt line (asked); the track rules (not ridden yet, or not reported).

## 2026-12-30 16:11 (user, to orchestrator): the MacBook for an hour

- *"Okay I've done what I need to do with my macbook.  you can have it for an hour.  test these changes, is the max resolution still 720p at 60fps?  I'll want you to test this with the new resolution/fullscreen changes so prepare that please... you can try different fullscreen modes see which performs better... have an opus high pane take charge of this."*
  - **Decision:** pane `mac-perf` (Opus 5.6, high), until 17:11 (`rounds/mac-perf.md`). Nothing lands.

## 2026-12-30 16:17 (user, to orchestrator): the time controls; the track rules

- *"another item before we release: remove the "time runs at 100%" from the hud as well as the controls for that, they can live in a dev menu instead of being directly accessible... I think the new rules are also fine for now as long as they run reasonably on the macbook... I'm still trying them but I have no issues so far."*
  - **Decision (before the release):** the time-speed line leaves the HUD and its keys and buttons go; the setting lives in a developer menu (my reading: the F2 panel).
  - **Decision (conditional):** the track rules are fine for now if they run reasonably on the MacBook (`mac-perf` is measuring). They are still trying them.

## 2026-12-30 17:06 (user, to orchestrator): the track rules go in

- *"yes, add the track rules. Is that it for the release or do we still need that time control/hud change?"*
  - **Decision:** `track-rules` lands (the MacBook's wait of 34 s in their mine told to them). The time controls are still to do.

## 2026-12-30 17:11 (user, to orchestrator): the release pane; the new mine need not match the old

- *"yes, start the release pane.  The new mine is fine, it doesn't need to match the old mine."*
  - **Decision:** pane `release-prep` (Opus 5.6, high). Nothing that the old mine has and the new one lacks has to be built for the release.

## 2026-12-30 17:16 (user, to orchestrator): release when everything passes; they are leaving

- *"I'm leaving soon and I may not have access to this computer.  Don't assume I will be back.  If everything passes you can release and I'll check the release on my macbook later.  I may get a chance to test locally here before I leave so make sure that is ready also if possible."*
  - **Decision:** the release (`v*` tag, with its website changes) needs no further yes, once everything passes. They check it on the MacBook from the download.
  - **Decision:** a file to double-click with the release's game is made ready on the PC now, in case they test before leaving. The release does not wait for that test (my reading).

## 2026-12-30 17:19 (user, to orchestrator, in the dialog): the website line; what goes on while away

- features.txt may say *"Screen resolution: draw the ride with fewer pixels while staying fullscreen"*.
- While they are away, after the release: **the clean-up** (`purge`), one Opus 5.6 high-effort pane. The game plays the same; nothing is released. My reading: it may land on main if the gate is green and the mine is the same.

## 2026-12-31 13:22 (user, to orchestrator, from the MacBook): try the wall tracks on the cleaned code

- *"before the release we added gaurds to make sure the tracks always work.  does that contain tests and proofs and do the wall and floor changes pass those same proofs? I think for testing we'll figure out how to get you ssh'd into my macbook here so that I can try out your wall and floor changes before we release them.  I tried out the release many times today and last night, had a crash or two and noticed a weird visual artifact in one spot. If you have those proofs and they run on top of the slimmed down codebase, then I'd like to try the two changes at the same time (the slimmed down codebase + the wall-and-floor changes) on the macbook next."*
  - Told: tests over samples, no proofs; `wall-and-floor` has not run them. Their go-ahead for the merge is asked.

## 2026-12-31 17:41 (user, to orchestrator): the clean-up on the Mac; the track system bulletproof first

- *"I want to be able to test out the code optimizations you've made on my mac, I ran that command, can you get it setup?"* Pane `mac-ready` (`rounds/mac-ready.md`).
- *"I also want to prioritize making the track system bulletproof because I know I want to add/change a lot about the tracks.  The track system ideally would be able to run proofs (like lean or rattle or something like that, I haven't messed with proofs but this sounds like the perfect case for it).  I think there should be a more formulaic approach to the track system... I don't know how to explain it, but it seems to me like we are creating nodes and then "trying" to connect them with different track pieces.... right? lets talk it out [...] explain to me once more how it works at a high level."*
  - A priority, in talk; nothing to be built until talked through.

## 2026-12-31 21:41 (user, to orchestrator): calculate, do not guess; throwaways of the layered node graph

- Guessing ("brute forcing") in track and rock goes before new features; the groups idea "hasn't exactly gripped me". Their cube and flat-graph idea, with several layers per cube; *"yes lets have an opus pane come up with some throwaways"* (`rounds/node-sketch.md`).
- Wish list again: level crossings, better highways, more plunges, more obstacles, jumps, fewer spirals.
