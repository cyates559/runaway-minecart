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
