# Open questions (non-blocking)

These are parked here so they don't hold up the current phase. Promote one to the spec or DECISIONS.md once it's decided.

- These are already listed in SPEC.md §17: branch reconvergence, pump/forward lean, rider, ore spill, destructible terrain, daily seed, music, mobile, and whether the balance indicator is on by default.

## Parked by review-1 (2026-11-27)

- **Camera target at an unresolved switch:** §10 looks ahead along "the track"; before the choice there are two. Default: continue along the trunk tangent (or the midpoint of the two branches) until the frog. impl-r5 picks.
- **Audio wording:** §13 says "small samples modulated in real time" while DECISIONS says "procedural SFX only". Decide at R16 whether SFX are synthesized or sample-based; both are "no music".
- **Rolling backward edge cases:** rolling back through a frog puts the cart on the trunk (fine); rolling back over a gap does whatever the physics does. Accept until a play-test says otherwise.
- **Two-wheel angle on straights:** ~~with `h = 0.55`, the steady two-wheel roll is small on straights~~ *(corrected by review-3: there is no steady angle; the pose is an inverted pendulum and any angle up to `φ_fail` is a balance point with `y = b − h·tan φ`. The angle is whatever the player holds.)* If the typical held angle reads as too subtle, raise the visual sway. R2 tuning.
- **Pillar wording:** §1 says "no scripted fail checks", but `φ_fail`, the obstacle polygon test and `rail_catch` are threshold checks. They are geometric consequences, not scripts, but the wording could be softened.
- **Stub visibility in caverns:** a 60 m stub may be fully visible in a huge cavern and end in a wall mid-air. R10 may need stubs to end in a collapsed-trestle rubble pile instead of rock when there is no rock to end in.
- **Spec §5.3 clearance for stubs:** stubs stay in the clearance hash forever; fine for memory, but a later track may want to pass where a stub's tunnel was carved. Accepted.
- **CI for Windows/Linux:** R17 only requires those builds to compile. Real testing on those platforms is out of scope unless the user has machines.

## Parked by review-2 (2026-11-27)

- **R9 is the most likely split:** streaming + branch remesh + derail colliders + floating origin + camera terrain collision. Floating origin touches every system (camera, planner coordinates, Avian, ghost recording). If impl-r9 splits, floating origin is the natural second half.
- **Keyboard two-wheeling:** *(2026-12-04: `Kinematic` is now the easy mode, which is the keyboard-friendly answer; `Physical` on keyboard stays a hard-mode trait. The ramp rate is live if it needs softening.)* holding the balance needs `u = (b − h·tan φ)/y_max` (≈ 0.75 at a shallow angle, ≈ 0.4 at 20°, 0 at ≈ 39°; corrected by review-3), which on a ramped key means tap-modulating. If R2 finds it unholdable on keyboard but fine on a stick, options are a slower ramp near full lean, a "half lean" modifier key, or `k_assist`. R2 decides. *(impl-r2: left to the user's play-test; the ramp rate is now live on the tuning panel, and `Kinematic` is the keyboard-friendly fallback.)*
- **Steep banks:** tipping inward on an over-banked curve needs a bank of ~50°+ at low speed with the current `h/b`. Either accept that over-banked tips are rare and velodrome-like (fits the "weird infinity mine"), or lower `h`. Tuning, not spec.
- **Cross-platform seed sharing:** `sin`/`cos`/`exp` in generation can differ in the last ulp across OSes and CPUs, which could flip a clearance decision and give a different mine for the same seed on Windows vs macOS. If sharing seeds across platforms matters, use a deterministic math crate (`libm`) in `minecart_gen`. Accept for v1.
- **Chunk-hash determinism test (§14):** chunk contents depend on which segments existed when the chunk was meshed. The test should hash chunks in their final (fully remeshed) state, or mesh them after planning to a fixed distance.
- ~~**`lateral_tol` name:**~~ *(resolved by impl-r3: renamed `land_tol`, used for both.)*
- **Tube frame under bank:** ~~should the greybox tube follow the banked frame or only yaw/pitch (level floor)?~~ *Decided by impl-r1: level frame (yaw/pitch only). See DECISIONS 2026-12-03 R1.*

## Parked by review-3 (2026-11-27)

- **Stub plug pop-in (R9+):** the rock plug at the stub end is added at the moment of choice, so that chunk remeshes while possibly in view. In tunnels the fog or a bend in the first 60 m usually hides it; R9 may want the planner to require a bend in the unchosen branch's first `stub_len`, and caverns need review-1's collapsed-trestle idea. Related: "Stub visibility in caverns" above.
- **Phantom tracks and the clearance hash (R12):** phantoms should be planned by the same planner at segment-entry events and go into the clearance hash, otherwise a later player piece could cross one. §5.5 doesn't say so; impl-r12 should assume yes.
- **Rail catch window:** with `rail_catch` = 5 cm the dipped wheel catches only while `|φ| ≲ 3°` (`2b·sin φ ≤ 0.05`). The R6 test expects "drop back a little early → catch" to be observable; raise `rail_catch` to ~0.1 m if it never happens.
- **Side obstacles need curves or straights:** with the corrected balance, dodging by lifting the *outer* wheels in a curve is impossible past `θ ≈ 15°`, so the planner will mostly place beams on the inner wall of curves (lift the inner wheels) or on straights. Expected, not a problem; noted so R7 isn't surprised.
- **Airborne through a frog:** §4.5 advances `s` along the branch while airborne; if the frog is crossed in the air the choice rule still applies (`y` keeps simulating). Fine, but impl-r5/r6 should make sure the sim handles a node change while Airborne.
- **Torque sign in §4.3:** ~~the written `cross2(c, (f_r, f_u))` gives the wrong sign for the stated `φ` convention if `R(φ)` is a standard counter-clockwise rotation.~~ *Resolved by impl-r2: the code uses the negated cross product and the straight-line test passes. See DECISIONS 2026-12-03 R2.*

## Parked by review-4 (2026-11-27)

- **Dodge start margin on straights:** starting a lift on a straight needs `y > b = 0.45 m`, and the §7.2 startability bound is `0.8·y_max = 0.48 m`. That 3 cm margin means side obstacles on straights are only just placeable, and lifting the *outer* wheels in a curve passes the test only below `θ ≈ 3°`. If R7 finds too few side-obstacle placements, raise `y_max` to ~0.65 or loosen the 0.8 factor; both are tuning.
- **Trap tell visibility past the fork in voxel rounds (R9+):** the §5.4 argument used the 3.5 m greybox tube. Once tunnels have per-biome radii, the fork could be carved wider ("one widening cave") so the pile itself is visible too. Cosmetic as long as the broken-track tell starts at the frog.
- **Greybox LOS budget:** in a 3.5 m tube the sight line through a curve of radius `R` is about `4·√(R·3.5)` m (53 m at R = 50, 92 m at R = 150), so with `T_react = 3 s` at 20–25 m/s the planner can only place hazards after straights or gentle curves early in a run. Expected; R6 should check that hazards are not starved at `d ≈ 0`.
- **Camera eye vs. cart for line of sight:** the fairness ray should start from roughly the chase camera's position (a few metres behind and above the cart), not the cart itself. impl-r6 picks; the camera position is a worse case so using it is the safe default.
- ~~**`v_min_plan` vs. the start:**~~ *(done by impl-r3: the floor arms once `v_lo` first exceeds it.)*

## Parked by review-5 (2026-11-27)

- **Trap branch stub vs `trap_len`:** `stub_len` (60 m) can be longer than `trap_len` (40–80 m). Default: when the *unchosen* branch is a Trap, keep the whole Trap branch (≤ 80 m) instead of cutting a stub; it already ends in a rubble pile. impl-r6 picks.
- **Fog in biome blends (§7.1):** during the 60 m blend the fog density is interpolated; the planner should use the denser of the two biomes' `vis_range` for tells planned inside the blend. impl-r11.
- **Two-wheel balance is quick:** with the §16 values the roll inertia about the pivot is ≈ 0.87 m² and the inverted-pendulum time constant `√(I/(g·h))` ≈ 0.4 s, while the weight-shift spring (`k_w` 40, `c_w` 9) lags ≈ 0.16 s. Humans balance ~0.4 s pendulums with visual feedback, but on a stick through a lagging spring it may be twitchy. R2 knobs in order: raise `r_g` (slower pendulum), raise `c_roll`, raise `k_w` (faster weight shift), then `k_assist`. Already covered by the §16 fallback note; the numbers are here so R2 doesn't rederive them.
- **R2 tuning panel scope:** "every constant in §16" means every constant that exists in the code by R2; planner constants arrive with R3+.
- ~~**`v_brk` and the start:**~~ *(impl-r3: checked from the first piece; at a standing start the tilt is near zero so no arming rule was needed.)*
- **Clearance hash memory estimate (§5.3):** 100 km at `Δs` 0.25 m is 400 k samples, ~13 MB at 32 B each. "A few MB" is slightly optimistic but the conclusion (no pruning) holds.

## Parked by impl-r1 (2026-12-03)

- **Stray-cart obstacle (user idea, during the R1 build):** a stray minecart that **crosses** in front of the player's cart (simplest), or **merges** into the player's branch and then quickly leaves it via a trap/dead end, as an obstacle you have to slow down for. After the player avoids it, the stray cart should leave view, or better, crash into something or otherwise stop / destroy itself. User: *"it doesn't have to be a merge if that's too complex.... crossing would be simpler."* Natural home: R7 (obstacle catalog, §7.2) for the crossing version, with the merge version reusing R12's phantom merge-ins and R6's dead ends. The user also encourages panes to invent further obstacle types; collect them here.
- **Game modes / map modes (user idea, during the R1 build):** the user definitely wants an **attention-span mode**: long stretches of peaceful track that lull the player, then a sudden round of obstacles. User: *"it gives you stretches of peaceful track to catch you off guard for a while and then surprises you with a round of obstacles."* Other modes are open. Natural home: §7.3 composition / §7.5 difficulty curve as a selectable *pacing profile* (lull length, burst density) chosen from the menu (R14), with the fairness rule (§7.1) still applying to every burst. Spec hook added to §17.

## Parked by impl-r2 (2026-12-03)

- **Screenshots hitch every time now (≈ 150 ms each), not just the first.** R1 saw one hitch at the first screenshot. Dev-only, the soak without screenshots is clean, so not chased. If it ever matters, encode the PNG off the main thread.
- ~~**Kinematic mode is more forgiving in curves than the physical cart**~~ *(resolved 2026-12-04: Kinematic is the easy mode, so the ≈ 10° extra margin is a feature. The planner plans against Physical.)*
- **Xbox 360 pad mapping on macOS (2026-12-04/05):** the user's 360 pad fired Pause on D-pad up, nothing on Start, and no brake. Cause (from the pane log): `gilrs: No mapping found for UUID 03000000-5e04-0000-8e02-000014010000`, so gilrs used a fallback mapping (Start → LeftTrigger2, D-pad up → Start, right trigger dropped as an unknown axis). Fix: `cargo run --example padmap` (mapping wizard) → `assets/gamepad_mappings.txt` → `SDL_GAMECONTROLLERCONFIG` at startup. *2026-12-11: the user ran the wizard twice; impl-r2 merged the runs (left stick click b6 and D-pad left b13 came from the SDL database layout, which the rest matched exactly) into `assets/gamepad_mappings.txt`. Verified on the user's machine: no gilrs warning, pad named, brake 0 at rest. The user confirmed Start / LT (brake moved to the left trigger) / A in game on 2026-12-11.* Follow-ups: R17 must ship the mappings file beside the executable; a stick that reads inverted cannot be fixed by a gilrs mapping (would need a sign flip in `input.rs`).
- **Roll feel pass at R8:** the user said both player modes "might need a bit of tuning to be perfect". Deferred on purpose until generated track exists; the knobs and their order are in `notes/rounds/R2.md`. Whoever runs R8 should budget a play-test round for it and ask for `Copy tuning` snapshots.
- ~~**Over-banked curves punish braking**~~ *(impl-r3: generated banks are capped at `bank_max` 40°, see DECISIONS 2026-12-11; the 60° demo curve stays in the R2 loop only.)*
- **Landing bounce** (`e_land` 0.1) produces a second, tiny clatter on hard landings. Camera shake ignores it; once SFX exist (R15) the second impact should probably be dropped below a threshold.

## Parked by impl-r3 (2026-12-11)

- **Clearance 8 m vs the spec's 6 m:** 8 m is only there because the greybox tube is 3.5 m in radius. When R8/R9 give tunnels per-biome radii, decide whether `clearance` goes back to 6 m or becomes `2·tunnel_radius + margin` per biome. Helices at 8 m per turn look like stacked tubes; the voxel world may want more.
- **Airborne orientation:** the body keeps its lift-off pitch rate (nose-down over a crest). On a long flight it can land visibly nose-down and then snap to the track frame. If it reads wrong, blend the pitch toward the velocity direction, or damp the pitch rate; both are visual only.
- **Kinematic lean in the air** follows the lean directly (30° at full lean within ~0.3 s), so an easy-mode player who holds a full lean over a crest lands past `φ_land` and crashes. Physical mode needs ~1 s of full lean for the same. It is "physics decides", but the easy mode may want a lower in-air target. R4 (real crash) is the round to judge it.
- **Drops rarely produce airtime** at generated speeds (a 15–20° ramp lifts off above ≈ 20–23 m/s), so crests carry most of the "visible airtime" test. *User (2026-12-11): the amount of airtime is tabled until the R6–R7 obstacles and the other fun items are mixed in; then judge the number of jumps (crest weight and angles are planner ranges).*
- **Line of sight model:** the planner's ray only checks the tube wall around the track axis (the floor, lamps and the cart itself are ignored) and only for bends that need braking. R6 will reuse it for hazard tells and may want the eye to follow the camera's actual height/arm.
- **`v_max_plan` 32 m/s and `pitch_base` −3° → −7°** set the long-run speed (≈ 17–25 m/s past 2 km). Both are on the panel (apply on restart). The user's play-test decides whether the late game is too fast or too tame.
- **Helix frequency and length:** 5 % weight, 1–2.25 turns at R 18–45, 7–11° of pitch gives 200–450 m helices; two can appear within a kilometre. Lower the weight or the turn count if they feel repetitive.
- **Planner constants are not in the golden-run guard for the sim:** the seed-1 golden run changes whenever the planner changes (expected; R5 will update it deliberately). The R2 demo-loop golden run is the pure feel guard.
- **Restart keeps the seed**; "New seed" arrives with R4's score card. Until then a new seed means relaunching with `--seed`.

## Parked by impl-r4 (2026-12-12)

- ~~**Kinematic lean in the air**~~ *(resolved 2026-12-12: the user chose the cap; `kin_air_phi_max` = 18°, see DECISIONS.)*
- **Opening pace:** the user found the standing start very slow; R4 ended with a fixed opening drop (15°, see DECISIONS). Knobs on the F2 Planner section: angle, hold length, first straight. The "top of a shaft" start of SPEC §2 should grow out of this piece (a vertical shaft mouth above the lead-in) in R10's dressing or R11's lighting.
- **Cart look pass (user, R4):** *"I definitely want wheels to be a bit bigger and maybe for the cart to be a different size."* No round owns the cart model; propose a short visual pass whenever the user wants (it is a one-pane job: meshes in `cart.rs` / `derail.rs`, constants `WHEEL_RADIUS`, `TUB_*`). Couplings to respect: the wheel radius is visual only (axle height = radius, so bigger wheels raise the tub bottom or poke through it); the tub box (`§16` cross-section) feeds R7's obstacle test and the clearance envelope; `b` (gauge) and `h` (centre of mass) are physics and must move through the F2 panel, not the mesh. Ask the user for a sketch or reference before the pass.
- **Crest apex curvature rate:** the steepest in-piece curvature ramp is a high-difficulty crest apex (≈ 0.05 /m², seed 28 at d ≈ 0.6); fine for the sim, but the invariant test's tolerance had to go from 0.010 to 0.0125 per sample. If crests ever look kinked, lengthen `over_len` at high `d` or raise `CREST_APEX_EASE`.
- ~~**HUD behind the score card**~~ *(done 2026-12-12 at the user's request: the HUD hides behind the menus.)*
- **Ragdoll in the voxel world (R9):** `derail::spawn_environment` builds the greybox colliders; R9 replaces the tube trimesh with terrain-chunk trimeshes within ~30 m (SPEC §4.6) and keeps the rail capsules and tie boxes. `CollisionMargin` 2 cm on the trimesh helped stability; keep it.
- **Debris that leaves the colliders' reach** (110 m ahead) would fall forever; nothing has done so in testing, and a restart despawns everything. If it ever matters, despawn ragdoll bodies that drop 10 m below the track.
- **Crash camera in curves:** the orbit is clamped inside the tube around the frame at the cart's `s`, which is a few metres behind the tub if it slid far. Fine in the greybox; R9's terrain-aware camera should clamp against the density field instead.
- **Score card could show more** (max speed, longest air time): cheap once R13 scoring exists.
