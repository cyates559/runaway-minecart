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
