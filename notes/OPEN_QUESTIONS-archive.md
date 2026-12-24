# Open questions from before the W rounds (archive)

Moved out of `notes/OPEN_QUESTIONS.md` on 2026-12-20 (RETRO impl-w2 item 5): everything parked from review-1 to grill-r10-5, unchanged. A question here is still open unless it is struck through or answered in place; one that matters again goes back into `OPEN_QUESTIONS.md` under the round that takes it up.

## Parked by review-1 (2026-11-27)

- ~~**Camera target at an unresolved switch:**~~ *(impl-r5: `Track::eval` returns the midpoint of the two branches past an unresolved frog, so the camera needs no special case. See DECISIONS 2026-12-12 R5.)*
- **Audio wording:** §13 says "small samples modulated in real time" while DECISIONS says "procedural SFX only". Decide at R16 whether SFX are synthesized or sample-based; both are "no music".
- **Rolling backward edge cases:** rolling back through a frog puts the cart on the trunk (fine); rolling back over a gap does whatever the physics does. Accept until a play-test says otherwise.
- **Two-wheel angle on straights:** ~~with `h = 0.55`, the steady two-wheel roll is small on straights~~ *(corrected by review-3: there is no steady angle; the pose is an inverted pendulum and any angle up to `φ_fail` is a balance point with `y = b − h·tan φ`. The angle is whatever the player holds.)* If the typical held angle reads as too subtle, raise the visual sway. R2 tuning.
- **Pillar wording:** §1 says "no scripted fail checks", but `φ_fail`, the obstacle polygon test and `rail_catch` are threshold checks. They are geometric consequences, not scripts, but the wording could be softened.
- ~~**Stub visibility in caverns:** a 60 m stub may be fully visible in a huge cavern and end in a wall mid-air. R10 may need stubs to end in a collapsed-trestle rubble pile instead of rock when there is no rock to end in.~~ *(resolved 2026-12-16, R10 grilling: no switch node inside a cavern span, so every stub ends in rock; DECISIONS.)*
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
- ~~**Airborne through a frog:**~~ *(impl-r5: cannot happen; airtime pieces must land ≥ 4 m before their own end (§5.3) and a fork is a separate piece, so the cart is on the rails at every frog. The app resolves the choice from `y` regardless of mode anyway.)*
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
- **Cart look pass (user, R4):** *"I definitely want wheels to be a bit bigger and maybe for the cart to be a different size."* **Reference (user, 2026-12-12; a stock "cartoon mine cart" model the user showed, link kept out of the repo by their choice):** a tapered planked tub with steel corner straps and rivet rows, big spoked wheels with hubs on axle blocks, rails on spiked ties. Its planks, straps, rivets and spokes are real geometry (wireframe view); only grain and rust are image textures. The user wants that design but **brighter colours**, wood like ours but with **"a bit of physical texture"** (geometry, not raster textures), and **minor imperfections on the ties, rails and the cart's steel** without image textures. Build it procedurally in `FlatMesh` (planks as separate slats with small offsets, bevelled straps, rivet domes, spoked wheels, per-tie jitter in position / rotation / length, slight rail sag, nicks by vertex displacement, per-face colour jitter), which keeps SPEC pillar 5. Not a purchase: the model is a design reference only. No round owns the cart model; propose a short visual pass whenever the user wants (it is a one-pane job: meshes in `cart.rs` / `derail.rs`, constants `WHEEL_RADIUS`, `TUB_*`). Couplings to respect: the wheel radius is visual only (axle height = radius, so bigger wheels raise the tub bottom or poke through it); the tub box (`§16` cross-section) feeds R7's obstacle test and the clearance envelope; `b` (gauge) and `h` (centre of mass) are physics and must move through the F2 panel, not the mesh. Ask the user for a sketch or reference before the pass.
- **Crest apex curvature rate:** the steepest in-piece curvature ramp is a high-difficulty crest apex (≈ 0.05 /m², seed 28 at d ≈ 0.6); fine for the sim, but the invariant test's tolerance had to go from 0.010 to 0.0125 per sample. If crests ever look kinked, lengthen `over_len` at high `d` or raise `CREST_APEX_EASE`.
- ~~**HUD behind the score card**~~ *(done 2026-12-12 at the user's request: the HUD hides behind the menus.)*
- ~~**Ragdoll in the voxel world (R9):** `derail::spawn_environment` builds the greybox colliders; R9 replaces the tube trimesh with terrain-chunk trimeshes within ~30 m (SPEC §4.6) and keeps the rail capsules and tie boxes. `CollisionMargin` 2 cm on the trimesh helped stability; keep it.~~ *(done in R9: chunk trimeshes 30 m behind to 80 m ahead, the tube only as a fallback)*
- **Debris that leaves the colliders' reach** (110 m ahead) would fall forever; nothing has done so in testing, and a restart despawns everything. If it ever matters, despawn ragdoll bodies that drop 10 m below the track.
- ~~**Crash camera in curves:** the orbit is clamped inside the tube around the frame at the cart's `s`, which is a few metres behind the tub if it slid far. Fine in the greybox; R9's terrain-aware camera should clamp against the density field instead.~~ *(done in R9: the orbit marches against the density field from the tunnel axis)*
- **Score card could show more** (max speed, longest air time): cheap once R13 scoring exists.
- **Headlight shadow (R11):** kept on after L1 (an experiment that switched it off was invalid, see above). If it ever costs too much, give the spot light a short shadow distance (≈ 25 m) or render shadows only for the cart; the track meshes are ≈ 1500 vertices per metre and the shadow pass doubles that cost.
- **Track mesh budget (R8/R9):** ties with plates and spikes dominate the geometry (≈ 350 vertices per tie). If the voxel world needs the budget, drop the spikes (4-sided already) or plate every other tie. Chunks are 30 m and build in ≈ 2–5 ms each.
- **L1 performance re-measurement (user, morning of 2026-12-13):** the pane's soak numbers after 07:56 UTC were taken under a locked screen. Run `cargo run -- --seed 1 --bot --exit-at 70` with the screen awake and report the 61 s frame summary; if frames over 100 ms appear, the hitch log's "over N steps; worst step" fields say whether it is catch-up, a slow fixed step or the renderer. The headlight shadow and the default task pools are the first two knobs if the renderer is the problem.

- **One-piece ragdoll that breaks on impact (user, 2026-12-12).** Today the ragdoll splits the cart into tub, wheels and debris at the crash instant. The user would rather the cart stayed whole and shed pieces as it hits the tube, rails and obstacles. Needs the environment (R7 obstacles, R8 set dressing) to exist first; the pieces could be spawned from `cart_model` parts on contact events (Avian `CollisionStarted`) with an impulse threshold. Revisit after R8.

- **Landing shake weight (user, 2026-12-12):** the 9 Hz / 0.12 m shake "feels really good but a bit heavier than the cart actually feels". Tune later (`camera.rs` `SHAKE_*`); candidate: scale amplitude by impact more steeply so small rail catches are subtle and only real landings thump. Expose on F2 when tuned.
- **More camera options (user, 2026-12-12):** arm length / height, free-look range, maybe a close and a far preset. Later round.
- **Headlight (user, 2026-12-12):** "I'll want to change the light on the front eventually." No brief yet; ask when the user raises it (shape, colour, beam).

## Parked by impl-r5 (2026-12-12)

- **Pop at the frog (R5 → R6/R9):** the discarded branch beyond the 60 m stub is despawned the instant the choice is made (the planner must forget it before planning on). From the frog the other tunnel is visible ≈ 80 m down its 120 m curve, so the far part vanishing and the wall appearing can be caught in the corner of the eye. If the play-test sees it: keep the discarded meshes for ~1 s before despawning (visual only), or draw the stub's closing wall as rubble from the start. Related to "Stub plug pop-in (R9+)" above.
- **Switch timbers are a greybox stand-in:** real switches have a frog casting, check rails and a points blade. The L1-style detail pass for switches (and the Trap tell: broken ties, bent rails, no lamps) belongs with R6's track dressing.
- **Lean-to-choose vs lean-to-balance:** the lean that chooses the branch is also a lean into the fork's own 120 m curve, which is what the bot does anyway; but a player balancing on two wheels through a frog chooses with whatever `y` they happen to hold. Fine for now (the deadzone is 0.25); revisit if the play-test finds accidental choices.
- **Two identical branch kinds** (Safe | Safe happens twice on seed 1) are allowed. If the user wants every switch to be a real decision, force the kinds to differ (one `rng` draw instead of two).
- **Branch kind length** (200–350 m) ends in the middle of nowhere: a Fast run simply becomes trunk again. The biome system (R11) is the natural owner of "where a branch's character ends".
- **Fork meshes rebuild nothing on the chosen side**, but the truncated stub segment is rebuilt from scratch as one chunk (≤ 12 m, cheap). If R8's voxel chunks make a truncation expensive, truncate at a chunk boundary instead.
- **The user's screen lock voids every measurement and screenshot (again, R5):** the screensaver locks after 10 min idle; a locked screen gives black screenshots and fake frame rates (169 fps flat with every setting identical). The lock state is `ioreg -n Root -d1 -a | grep -A1 CGSSessionScreenIsLocked`. **2026-12-12: the user approved changing it.** impl-r5 set `defaults -currentHost write com.apple.screensaver idleTime -int 0` (was 600) and left `caffeinate -dimsu` running. To restore: `defaults -currentHost write com.apple.screensaver idleTime -int 600` and `pkill -f 'caffeinate -dimsu'`.
- **Laptop thermal throttling (R5):** the 16-inch MacBook Pro collapses to ≈ 15 fps (CPU under 1 GHz) after ≈ 40 s of uncapped rendering and recovers when cooler; vsync-capped play held 60 fps plugged in. Performance work should be judged on the desktop or with vsync on; a frame-rate cap (vsync) is also the right default for battery life.
- **Graphics settings are not in `Copy tuning` yet** and there is no settings menu (R14 / R16). A render-scale option would need a real render-target downscale (a window scale-factor override does not change the Metal drawable on macOS); only worth it if a machine turns out pixel-bound, which the user's laptop is not.
- **Per-frame GPU buffer uploads are the laptop's frame floor (R5 trace):** ≈ 40 `wgpu` staging-buffer allocations per frame from Bevy's own render systems cost ≈ 4 ms on the Metal/AMD driver. Turning off the GPU instance-buffer builder (`PbrPlugin`) is **not** a lever: on this machine it renders nothing (R5). Further levers: a Bevy / wgpu upgrade that reuses staging buffers (wgpu's Metal backend allocates a new `MTLBuffer` per `write_buffer`), or trimming unused render features (fog via a shader instead of `DistanceFog`, light probes). Check on the desktop first; it may be a non-issue there.
- **Spark polish (R16):** the R5 sparks are flat unlit streaks with no bloom, no sound and no light; R16 (bloom, particles) and R15 (audio) own the look and sound. Different spark effects for different causes (lean vs brake vs two wheels) are a knob in `sparks.rs` (`RATE_*`, `strength`).
- **Switch lever (user idea, dropped for now):** decoration only once the default route reads from the track; could return as dressing in R10.

## Parked by impl-r5 (2026-12-13, user ideas during the R5 play-test)

- **Forward / backward lean (user; "definitely not for this round"):** a second rigid-body axis, pitch about the front or rear axle, mirroring the roll model's pivot on a rail. No friction cost (rolling resistance follows the total load). Uses: on a crest, weight back lifts the front axle first (a wheelie) and weight forward keeps the nose down, so the lean changes when and how the cart leaves the track; in the air it lets the player rotate to meet the landing, with a nose-high / nose-low landing as a new failure or hard thump; weight back under hard braking. Obstacles are a weaker fit (no rider to duck). Costs: the sim's 2-D roll body becomes 3-D when roll and pitch lift together, the planner's point-mass flight model needs the pitch moment in the lift-off check, and the input needs a free axis (stick Y; S is the brake). Determinism unaffected. Natural home: after R7, with the roll feel pass, so it is tuned against real crests and gaps. SPEC §17 already lists "pump / forward lean".
- **More track-piece variety (user) → decided 2026-12-13: SPEC §18 round T1 after R10** (switch variety first, then variation among the existing pieces, combination pieces; the rest as experiments). Original note: the catalog is fixed at ten pieces and variety was meant to come from biome parameter ranges (R11) and the world (R10); more shapes are not planned anywhere and should be. Candidates: **banked switches** (needs a "carry the bank" piece family first, since every piece eases its bank to zero at its end and forks require a level frog; same work as cambered straights and banked S-bends), a **switch inside a curve** (one branch keeps the arc, the other tightens or opens it), humps and dips, a pitch wave, tilted straights that force a held lean, compound pieces (drop into a tight curve), a jump piece once gaps exist (R6). Proposed: a short variety round like L1 after R7, because every new piece must pass the planner's rules and the fairness bot and hazards change what pieces are for.

## Parked by impl-r6 (2026-12-13)

- **Lean lag at frogs:** coming out of a curve the balancing lean lags the curve's easing by ≈ 0.2 s (the weight-shift spring), so right at the frog the lean past balance can briefly exceed the 0.25 deadzone toward the inside of that curve and pick that route. The planner keeps Traps off that side; a human may still take a non-Trap route they did not mean to. Options if the play-test sees it: a short straight (≥ 10 m) before every frog, or averaging the choice signal over the last ≈ 0.3 s, or a larger deadzone. Related to R5's "lean-to-choose vs lean-to-balance".
- **Trap tell strength in the greybox:** from the trunk the Trap's first metres are a darker tunnel with rocks and askew ties; in a 3.5 m tube from 15–45 m back that is subtle. R8/R10 can carve the Trap's tunnel as a visible collapse (rubble in the voxel field, a lower ceiling). If the user finds it unreadable now, cheap levers: bigger rocks at the frog, a fallen timber frame across the Trap's mouth, or a lamp *on* the other route only.
- **Rail catch window** (review-3's note still stands): with `rail_catch` 5 cm the dipped wheels catch only while |φ| ≲ 3°; "drop back a little early → catch" is hard to hit by hand. Raise to 0.1 m if the play-test never sees a catch.
- **Rubble and rocks are boxes**; the pile's closing wall is a flat disc. Voxel rounds own the look. The pile colliders are the drawn boxes, so a ragdoll piles into them convincingly already.
- **Jump reference line has curvature steps** at the lip and at the far rails (nobody rides them; the invariant test exempts the span). The tunnel dips with it; if the dip reads wrong, the reference could stay level and only the drawn tube/pit change (the sim's height test would then need the gap's own reference).
- **Hazard density** is tuned by eye: ≈ one gap or jump per 300–400 m of ridden path early on, more later. `gap_chance`, `jump_weight` and the spacing are on F2 (apply on restart). The attention-span mode (user idea) would modulate the spacing.
- **Full gaps in the easy mode:** the kinematic air roll is capped at 18° and the bot levels out, but a kinematic player holding a lean over a jump lands on one rail like any crest. Same as R4's decision; noted because jumps are now common.
- **`hazards_ahead` stops at an unresolved frog:** the HUD and the bot see a branch's hazards only after the choice; the branch markers (F3) already show the Trap. If a one-sided gap sits early on a branch (it cannot: hazards start ≥ 70 m past a frog), the bot would read it late.

## Parked by impl-r6 (2026-12-13, user's cosmetic notes from the R6 play-test)

The user: *"most of my complaints now are cosmetic... I really want a lot more of everything, because it's so good, more variety will be a big thing we focus on in later rounds."* Collected for the look rounds (R8–R11 voxel world, biomes, dressing) and the variety round parked after R7:

- **Trap routes ("dark routes") are too long most of the time.** `trap_len` cut from 80–110 m to 68–90 m in R6 (the floor is `fork_len` 60 m plus a few metres of tail). Longer-term: a Trap could end in many different ways, *"a lot of different comic endings we could add later when we do more detailing"*: a collapsed roof, a flooded shaft, a buffer stop into rock (R7's buffer stops are one), a cart graveyard, a drop into nothing.
- **Mangled, bent rails wherever the track ends or breaks:** at a one-sided gap's rail ends, at a jump's lip and far rails, at a dead end. Today rails stop with a flat cut cap. Candidates: rail ends curling down / outward (a bent extrusion past the cap), a torn-up tie or two, splinters.
- **"A lot more of everything":** more hazard kinds (R7 obstacles, the stray cart), more piece shapes (the variety round), more world (caverns, sky, biomes), more endings.

## Parked by impl-r7 (2026-12-13)

- **The runaway cart's own fate:** today it vanishes at the first hazard it cannot cross and never crashes on its own. A runaway that flies a jump, hits a beam or runs off a dead end behind the player (audible, visible in a glance back) would sell it; needs the sim's step to drive a second `CartState` (cheap) and a second ragdoll (exists since R7). Also open: should it chase through a frog along the player's chosen branch only (it does: it runs the committed path).
- **`section.rs` bakes `b` = 0.45** into the wheel box; a different `b` on F2 moves the sim's pivot but not the polygons. Make the section a function of `b` if `b` ever becomes a real knob.
- **Obstacle placement rate** (104 per 60 seeds × 4 km, 247 draws unplaceable): the holdability of the +15° steeper pose in curves and the approach tilt rule reject most draws; `obstacle_chance`, `OBSTACLE_PHI_SLACK` and `obstacle_approach` are the levers if the user wants more beams.
- **Chained pairs rarely fit** (63 requests without room vs 27 placed): a pair needs ≈ 60–80 m of one piece; carrying to the next piece helps, forks drop the request. A planner that reserves a longer piece for a chain would place more.
- **Beams, rocks and buffer stops are flat boxes** (a strut per 3 m, a steel plate on the buffer stop); the voxel rounds own the look, as with R6's rubble. A broken, splintered inner end on the beam and bent rails at the buffer stop would help the read.
- **The HUD names the Trap ending** (collapse / buffer stop / rockfall) from the block record; the tell in the tunnel does not differ between endings yet (same dark tunnel, same rubble look at the end until the last 6 m). Comic endings (user, R6) can start here.
- **Rolling backward through a one-sided gap** with the wheels down: the physics does what it does (the R1 note stands); with the runaway now counting backward rolling, a cart that rolls back into a gap derails by `FellInGap` before the runaway arrives.

## Parked by impl-r8 (2026-12-13 → 14, the overnight terrain round)

- **Thin rock between tunnels at the 8 m clearance.** The planner keeps centre lines 8 m apart; two tunnels of radius 3.5 ± 0.6 m then share a wall of 1 m nominal and 0.3 m at the roughest, below the 0.8 m cell, so marching tetrahedra may open a cave window between parallel tunnels. Options: `clearance` 9–10 m (changes every seed's track; refresh the goldens deliberately), or damp the roughness where another tunnel is within reach (cheap, local). Decide when it is seen in play (helix turns are 8 m apart vertically and fine: 2.5 m of rock).
- ~~**Stub plug at the moment of choice (R9):** the cut stub's tunnel keeps its full carve in the static field; only a rebuilt field (F2 *Rebuild terrain*) adds the 1 m pocket and plug. R9's dirty-chunk remesh should add the plug when the choice is made, hidden by the 120 m stub and a bend (see "Stub plug pop-in" above).~~ *(done in R9: the plug and the remesh happen at the choice; the pop-in question above stays)*
- ~~**Ragdoll on the hidden tube (R9, SPEC R8 as written):** where the rock wall sits outside the tube wall the ragdoll can rest in the air, where it bulges in it can sink into rock, by up to 0.6 m. R9 swaps the colliders for chunk trimeshes within ~30 m.~~ *(done in R9)*
- ~~**Camera in rough tunnels:** the clamp pulls in by 0.6 m; curves can still show the camera close to a bulge. R9's density-sampled arm (SPEC §10) is the fix.~~ *(done in R9: density-sampled arm)*
- **Triangle budget:** ≈ 450 k triangles (1.35 M vertices, ≈ 54 MB) for 800 m at `cell_size` 0.8. If the frame rate or memory suffers on R9's streaming, a 1.0 m cell halves it, and the floor (flat) could be meshed coarser than the walls.
- **Tube chunks are still built under the rock** (rails, ties and lamps are needed; the tube mesh itself is a few ms per chunk wasted); skip the tube mesh when its chunks are already up, keeping F6 working for new chunks only, if the build cost ever shows.
- **Terrain switched on mid-run** (F2) leaves tube chunks spawned before the field with no chunk list, so they never hide; restart.
- **Obstacles into the voxel system (the user hands-on, T1):** R8 only buries the prop ends. Proposals with screenshots are in the R8 check-in (rock spurs as density bulges from the wall, rockfall boulders as carved debris continuous with the pocket, beams as the timber-frame family with the frame's uprights in the rock).

- ~~**Gravelly ballast**~~ *(taken up in R10, grilled 2026-12-16: DECISIONS)* (user F8 note, 2026-12-14 22:32, seed 5626953042577234205 at 663 m):** "The ballast looks really great but I hope in a future round we can make it look less uniform and more noisy and gravely." Today the bed is a smooth trapezoid strip with per-face brightness jitter at the 0.5 m ring spacing. Levers, cheapest first: (1) jitter the ring vertices (±3 cm height and width per ring, hashed) so the facets tilt and the silhouette breaks; (2) split the top and shoulders into 2–3 strips with their own jitter, so facets are ~0.4 m rather than 2.5 m wide; (3) scatter a few hundred small stone tetrahedra per chunk along the shoulders, like the loose-rock dressing; (4) per-biome in R11 (fresh grey, washed-out, sunken). Do (1)+(2) in R10 with the supports pass, since both touch the bed mesh.

## Parked by impl-r9 (2026-12-14 → 15, streaming)

- **No cheap GPU to measure on.** Gaia exposes only the RTX 4060 Ti (no iGPU adapter), so the budget target was met by numbers (live triangles, chunk and upload times, the 210 m draw cull) rather than a frame time on the target class of GPU. When the user names the GPU (or a laptop), run `--no-vsync --bot --exit-at 120` there and read the fps-window lines; the levers are `--cell 1.0` (half the triangles), `--cull-beyond 150`, `--no-shadow`, `--no-lamps`, `--msaa 0`. A `--low-gpu` preset bundling them is cheap to add once one is measured.
- **The held branch beyond the lead shows the tube.** Chunks more than `branch_lead` (200 m) past an unresolved frog are not meshed, so the greybox tube is what stands there until the choice; it is beyond the fog's 180 m from the frog and nobody has seen it. If a straight long branch ever shows it, raise `branch_lead` on F2 or mesh the default route's chunks in full.
- **The resolve burst.** The choice releases every chunk of the chosen branch beyond the lead at once (≈ 30 chunks, ≈ 150 ms of pool time across three workers); they are 200 m ahead, so nothing is late, but the log shows a `frontier` dip of a window. Spreading the release is a one-line change if it ever matters.
- **Remeshed chunks keep their old mesh up** until the new one lands (a plug's chunk shows the open tunnel for a frame or two after the choice, 120 m past the frog, inside the fog). Fine today.
- **Stale sealed tunnels.** A chunk the cut branch carved that the cart can no longer reach keeps its mesh (a tunnel sealed in the rock) rather than remeshing; it is freed with everything else. The memory it holds is a few chunks per switch.
- **Crash colliders are built at the crash** from the chunk meshes (≈ 10 trimeshes of 2–3 k triangles; Avian builds their BVHs in the same frame, a few ms). If a crash ever hitches, build them once per chunk when meshed instead.
- **`--rebase-at` below a chunk** (25.6 m) is untested; the default is 1 km.
- **`minecart_gen` is now opt-level 3 in the dev profile** so the play build meshes at release speed; its own build is a few seconds longer when it changes.
- **Switch feel, tabled by the user at the R9 wrap-up (2026-12-16):** the lock is at the node (where the gauge starts to widen, the white switch stand marks it), read on one of the last three fixed steps before the cart's centre reaches it (≤ 0.5 m early) and latched over the last 0.5 s; the turnout is drawn with no route telling. The user: *"I still have to test a lot to figure out if I like the current behaviour as is now that I know how it works. I'll probably want to adjust it slightly."* Candidates when they do: read exactly when the cart's centre (or nose) passes the stand; the latch window; the deadzone (0.12); the lamps and the HUD's `[default]` as the remaining tells.
- **Windows XP (Luna) theme for the menus, R14 (user, 2026-12-16):** blue gradient title bars with the red X, grey panels, bevelled raised buttons, Tahoma-style text, each menu a little XP dialog window; whether the player HUD follows (an XP status bar / taskbar strip?) is to be discussed in that round. See DECISIONS 2026-12-16.
- ~~**Wall lamp lights sit inside the lattice's facet layer**~~ *(user 2026-12-16: fix in R10)* (0.37 m off the smooth wall; facets bulge to 0.74 m at p99.9): the user saw the walls flicker at speed on 2026-12-15 but said "don't change the wall lamps yet". Ready when wanted: move each light 1.2 m in from the wall, give it a 0.15 m source radius, retune the intensity.
- ~~**The chase camera rides clamped nearly all the time.**~~ Resolved 2026-12-15: the user chose the R8 tube clamp back (DECISIONS). The tuned arm (`arm_up` 2.0 → eye 2.8 m above the rails, the user's 2026-12-12 feel) sits 0.65–1.25 m under the smooth ceiling of a 3.25 m tunnel, inside the 1.14 m margin (0.45 + the lattice's 0.69 m bulge), so the eye rides 0.5–1 m lower than the arm asks for, smoothly since the 2026-12-15 fix. If the user wants the camera higher: lower the margin's facet share (the bulge is 0.57 m at the 99th percentile; rare facet grazes), a larger `tunnel_radius`, or accept it. If they want it lower anyway: a smaller `arm_up` default.


## Parked by mac-build (2026-12-15, the macOS release)

- **The arm64 slice has never been run.** Cronus is an Intel Mac; the universal app's arm64 half only compiles (locally and on the `macos-latest` runner, which is Apple Silicon but builds headless). The first Apple Silicon player is the first test. If the user or a friend has an M-series Mac, a 2-minute ride and an F8 note settle it.
- **Notarization:** needs a paid Apple Developer Program membership (the user has none). With one: a Developer ID Application certificate and an app-specific password as GitHub secrets, `codesign --options runtime` with a timestamp, `xcrun notarytool submit --wait`, `xcrun stapler staple` in `package-macos.sh`. Removes the *Open Anyway* step.
- ~~**App icon** (both platforms)~~ *(user 2026-12-17: the plank-sided cart, `assets/icon`, built by `scripts/make-icons.ps1` into the exe (build.rs), the `.app` (`package-macos.sh`), the window and the favicon; DECISIONS)*: the user chose the generic icon for now. A Mac icon is an `.icns` (`iconutil` from a 1024 px PNG) in `Contents/Resources` plus `CFBundleIconFile`; Windows needs a resource (`winres` / `embed-resource`).
- **F12 screenshots in a Finder-launched `.app`** go to `screenshots/` relative to the working folder, which is `/` (not writable), so F12 does nothing there. Players use F8 (its screenshots follow `paths::notes_root`, fine). Fix: default `CliOptions::shot_dir` through `paths::root()`; left alone because `main.rs` was outside mac-build's scope while impl-r9 was working.
- **Finding the notes folder on a Mac:** players must paste a path into Finder's *Go to Folder*. A "Show notes folder" item in the pause menu (`open <dir>` / `explorer <dir>`) would make sending notes easier on both platforms.
- **Old download links:** v0.1.0's asset keeps its versioned name; the site's direct links work from v0.2.0 on. Any link someone saved to `releases/latest/download/runaway-minecart-v0.1.0-windows-x64.zip` breaks once v0.2.0 is latest (the releases page still has it).

## Parked by impl-r10 (2026-12-17, the R10 play-test)

- **Girt-to-post knee braces.** The sets get girts and cap-to-post knee braces first; the user: *"lets start with just the cap-post and not the girt-post knee braces (at least not yet)"*. Add the along-track braces if the sets still look loose once the girts are in.
- **Free look through a set's post.** Free look can sweep the eye through a post at 1.9 m; the user chose to leave it. Revisit only if it shows up in the notes.
- **Lamp detail (user, 2026-12-17: "Wondering if we have a plan to add more detail to lamps in a future round?").** No round plans the lamp's shape: today a wall lamp is one glowing box on a wall, a set's post or a trestle post (`build_lamps` in `track.rs`). R11 brings bloom and the per-biome palette ("warm lamps" in Timbered Shaft), which changes how the box glows but not its shape. A dressing pass (bracket or hook, a cage or glass box, a chain or a hanging lantern, the housing's size to the 0.3 m timber) goes in **R11** with bloom (user, 2026-12-17: *"lamps in R11 sounds good"*); the user's play-test notes say what it should look like.

## Parked by impl-r10-fix (2026-12-17, the thirteen R10 fixes)

- **The terraces on a sky cut's walls** (the user's "look at" in item 12): the lattice draws the 0.4 m-per-metre flare (22° off vertical) as whole-cell stairs and the 24 m roughness bends them into the long horizontal bands seen in notes 2, 6 and 7; the 0.25 m dither breaks such ledges on near-vertical walls (R8) but a 0.8 m tread on the flare is wider than the dither moves. Left as is: a look call. The lever, if the user wants them ragged: a stronger dither inside open spans (`d_weight` × (1 + `big`) in `density_among_opts` doubles it in halls and cuts), or a steeper flare.
- **The mouths of a sky cut** are a crevice: the canyon narrows to a crack over the 15 m mouth and, with the plateau, that crack now rises the full 45 m to the rim before closing. Check how it reads from inside; a portal (the rim dropping to meet the tunnel crown over the mouth) would be the alternative.
- **Mouse orbit under the note box is a right-button drag** (0.005 rad per pixel; the left button is egui's). The user said "the right stick or mouse"; if they expect a bare mouse move, drop the button test in `follow_cart`.
- **No keyboard discard for a note.** Enter, Esc and Start all save (the user: Start "should resume normally"); only the pad's B discards. An empty note still saves the screenshot and the state, so a stray F8 costs nothing but a line.
- **The hall's far wall** (item 6) is diagnosed from the log (held by an open leaf near it, not slow) and fixed by meshing unsettled chunks within the frontier budget; the bot verification (`--seed 3719199978019651539 --bot --shot-s 1380,1399,1420`) waits for a window with the user away from the machine.
- **Planned loops through a hall (T1, user 2026-12-17):** once halls are world volumes (R10 item 16), T1 adds a planner rule that steers the track back through a hall it has left: a helix or a sweeper pair behind the hall's wall re-entering lower or higher through the far wall, subject to the fairness and horizon rules. The user wants this deliberately, not only by chance.
- **The hitch reproduction** (R10 item 20): the 85 ms frame at t = 669 s of the 18:29 session (s = 1603 of seed 14519638718076575443, a timbered stretch just past a hall) is one sample; the 1 %-low line is there to catch the next.
- **World halls and the planner (R10 item 16, fix pane 2):** the planner does not know the world halls; side obstacles are still gated by arc length, so a track inside another track's hall at an arc length outside every span keeps the tunnel rules there. A hall placed later over track planned earlier (a loop) rebuilds that track's dressing but its own tunnel pills keep carving inside the hall's air (invisible). Revisit with T1's planned loops.
- **Track chunks on the task pool (R10 item 20, left over):** a track chunk costs 2–6 ms on the main thread and its upload makes the next frame 11–16 ms; at 144 Hz both drop a frame about once a second while chunks stream. Building the chunk meshes on the task pool fixes it; not done in fix pane 2.

## Parked by review-r10 (2026-12-18, the R10 code review)

Findings 5, 6 and 7 were answered by the user on 2026-12-18 (DECISIONS, "R10 review ... the user's answers"). Left open:

- **Fewer Traps since they stay out of halls:** 101 Trap branches where there were 120 (64 seeds), 6 buffer stops where there were 8. If Traps feel too rare, raise the Trap weight in `draw_kind` or widen `trap_len` (68 to 90 m) so more of them find an end clear of a hall.
- **A cut stub can still end in a hall** (the branch not taken at a fork inside a hall): its rails end on the trestle with nothing behind them. Not changed; say if it reads wrong.
- **A hall that starts in the middle of its span** (a second hall of the same span, placed by a branch that enters far from the first) begins at full size, and its round end reaches about 15 m back over the piece before it. That piece is dressed as a trestle over the whole span (Part D's follow-up), which is safe but more trestle than the hall. A hall that opens over its mouth length there would be the real fix.
- **Track chunks on the task pool** is still the larger win for the hitches (1.7 ms average, 3.9 ms worst per chunk on the main thread after the review's saving).

## Parked by review-r10, 2026-12-18 midday

- **Note 4 of the 11:02 session** (seed 11355889199125729176, 2881 m, no text): a tunnel piece on timber with no bed and a trestle ahead. What did the user mean to flag?
- **The website shot** (07:06 note 5, the derail card over a dead end): only the 1280-wide copy exists; the site's shots are 1920×1080. Retake with F12 (seed 14791267097708112783, 860 m, though the seed's layout may have moved with the shorter dead ends) or use it small?
- **Sets at a switch throat**: the roof there is up to 1.4 m over the cap, so those sets hold nothing up either. Leave, or drop sets wherever the roof is more than about 1 m over the cap?
- **Tunnel sets lean with the grade** (their posts follow the track's normal, as before); the trestle posts are now plumb. Make the sets plumb too?
- **Traps are short and so more alike**: 50 to 70 m by default now. Wider range again, or keep?

## Parked by review-r10, 2026-12-18 afternoon

- **Gravel nearly vanishes after the first kilometre.** The bed is laid only on pieces under 4° (`TIMBER_GRADE_DEG`, the user's "timber where the track is too steep"), and the base descent passes 4° at once: measured bedded share 14 % of the track in 0 to 3 km, 0 % at 6 to 9 km and at 33 to 36 km (it was nearly the same under the old ramp). Raise the gravel's slope limit with the base descent (for example base + 1°), keep a fixed higher limit, or accept timber as the deep mine's look?
- **The rock spurs on the walls are still boxes** (the user's "square blocks ... from all obstacles"): they are hazards the cart can hit, so they were not removed. Redraw them as part of the rock (SPEC §13's "obstacles into the voxel system"), as angular boulders, or leave?
- **A Trap without its strewn rocks**: the tell is now the broken and missing ties, the sagging rails and the rock slope at the end. If Traps read too late in play, bring back a non-box cue (fallen timbers, a lamp out).
- **"Monster bite" one-sided gaps** (the user, for a future round): damaged or destroyed timber under the missing rail, bent steel still attached to the rail ends.
- **Deep speeds**: the log curve gives 24 to 25.5 m/s at 72 km; curve radii and switch reading time were tuned near 20 m/s. No forced pieces to 72 km in two seeds, but the feel at 23+ m/s is untested.
- **Lost notes**: the note flagged at 13:06:52 (1,844 m, 13:01 session) was discarded with B after 2 min 45 s; its text is gone. Note 6 of 13:01 (35.6 km, on the derail card) has no text.

## Parked by review-r10, 2026-12-18 late afternoon

- **Trestles that did not meet the ground on a track behind the cart** (14:25 note 1, seed 9665315573054138005 at 1,516 m): not investigated on its own. The hole fix (`8a0e352`) may be the cause (the ground under a branch not taken was never built, so its posts ended in the void); if it still shows, the next suspect is posts cut to the ground as it was when the track was built, before a later hall lowered it.
- **"Stuff" in the sky over a sky cut** (14:25 note 5, seed 16451432316375423808 at 1,621 m): a thin sliver of rock floating over the cut. Not investigated; suspect a rim chunk meshed while the rock above it is never asked for.
- **Gravel near halls**: the pane's 20 m rule (DECISIONS, late afternoon) is the user's to confirm; it leaves about 20 % of a deep run on gravel. A smaller reach per hall (from its real size) would give some back.
- **The first "hole" note** (14:25 note 2, seed 9665315573054138005 at 4,393 m) was not replayed; it has the same look and sits just past two switches, so it is taken as the same bug.

## Parked by review-r10, 2026-12-18 evening

- **Canyons "more like halls"** (the user's idea, DECISIONS evening; asked, answered "-"). The choice: (a) a hall with no roof: floor 5 to 15 m under the rails, trestle, a fixed world place any track crosses on its own trestle (the pane's recommendation; the biggest build: `SpaceKind::Sky` in `HallMap`, the section's depth, the dressing, the lid and the plugs); (b) deep floor and trestle only; (c) a shared place with the track still on the floor; (d) canyons as they are with a flat floor. Until decided the canyon floor's rock teeth stay (up to 1.1 m tall, 3 to 4.5 m from the track centre; the cheap fix is the big roughness fading in over 5 m above a canyon's floor).
- **Halls over recent track where no other piece is legal**: 3 in 24 seeds to 6 km still open over track from the 700 m before (the rule is waived there, `stats.hall_keep_waived`). The next step would be to steer the track away before it enters the span, or to pinch the hall to a tunnel beside recent track.
- **Later track beside an earlier hall** (T1's planned loops): a tunnel planned 250 m or more ahead that comes out in the wall of the hall the cart is crossing would pop into view the same way. A planned loop has to be planned with its hall, not when the cart is inside it.
- **Specks**: single floating cells of rock (0.1 m3) from the roughness, 32 in a canyon's box of 120 x 60 x 120 m, 144 in a hall's (most just over the floor). Sketch: drop closed mesh components under about 0.5 m across when a chunk is meshed.
- **Not re-reported this session, still open from the afternoon**: trestles of another track not meeting the ground (14:25 note 1).

## Parked by review-r10, 2026-12-18 night: the world model (the next round's grill)

The user's model (DECISIONS, night): halls, roofed or open, are fixed shapes of the world from the seed, level, independent of any track; every piece asks "rock or air, how far down is the floor" and is dressed from that. What exists: halls stored by position (`HallMap`), dressing mostly by position after R10. To decide before code:
- **Where halls are**: the track drops about 120 m a kilometre, so hall sites have to be scattered in 3D where a track can reach them (a lattice of sites from the seed, generated by region).
- **Rhythm**: today a hall is due every 500 to 900 m of track. With fixed halls the planner must aim at the next one, or a run can miss them for kilometres.
- **How a track may cross**: grazing a wall leaves slivers of rock; rails far over a floor need a very tall trestle; a helix inside a hall stacks trestles. Entry angle, height over the floor and the longest trestle need rules.
- **Tunnels beside a hall**: the melt (`MELT`) is still needed.
- **What goes**: the spans by arc length (`SpaceLayout`), hall ownership, the hall keep-out and its waiver, `HALL_TIMBER_REACH`, the helix stop-gap, sky cuts as their own kind.
- **Merges and the graph**: merge-ins (SPEC 5.5) first, rejoining branches later (bridge solver; arc length per route).
- **The canyon answers** (8 to 14 m either side, no lamps in daylight) carry over as the open halls' starting sizes.

Also open from the 19:18 session:
- **Note 4** (20,399 m, *"this area is messed up (behind me)"*): not traced; the frame looks forward. Needs the 60-switch route replayed to 20 km.
- **"The missing part of the post"** (note 3, 2,572 m): not identified from the frame (a trestle bent at the frog in a hall's mouth).
- **Halls rarer by the helix stop-gap**: 58 of the cavern spans in 24 seeds to 6 km fell on a helix and now have no hall.

## The world model, after the grill (grill-r10-5, 2026-12-18 night)

The section above was answered: `notes/DECISIONS.md` "the world model", plan in `notes/rounds/R10.5.md`. Still open:

- **How often the sky rule makes the planner swerve** (promised to the user): measure in R10.5 and report. If often, open halls get rarer still or the column lower.
- **Hall density and layer spacing** that give a hall every 500 to 900 m with no gap over 1.5 km: found with the map tool; the user looks at the pictures first.
- **The hall's shape in detail** (the pane's assumption: today's dome over a box, level, walls wandering; great halls the same, bigger). Irregular plans (two or three rooms run together) were not asked.
- **Does steering show?** The user did not pick "the feel of the track" to guard, but compare the piece mix, radii and speeds before and after anyway.
- **Brackets' limits** (4 m from the wall, 8 m over the floor) and what a bracket looks like: grill when R10.7 opens.
- **The helix core's look** and the smallest hall that takes a tower (about 60 m across): grill when R10.8 opens.
- **A floor pass must be nearly level or in a cutting**: how long a level run the speed floor allows deep in a run, untested.
- **A hall the cart never enters is never meshed**; a hall seen only through another track's mouth across a shared hall is. Check nothing shows an unmeshed hall.
- **Rejoining branches** (rideable merges, arc length per route): after R10.10.
- **T1's loop through a hall**: with fixed halls it is the planner aiming at a hall it has left; revisit T1's text when it opens.
- Carried from R10, untraced: the 19:18 note 4 (20,399 m) and "the missing part of the post" (2,572 m). Layouts change in R10.5, so these can only be traced on v0.4.0.

## OPEN_QUESTIONS as it stood on 2026-12-23, sorted by the old rounds W1 to W5

Archived by `impl-w2-e` when the plan was rewritten (`notes/PLAN.md`). What is still open was carried into the new `OPEN_QUESTIONS.md`; the questions about the lattice fell away with it.

These are parked here so they don't hold up the current phase. Promote one to the spec or DECISIONS.md once it's decided.

- These are already listed in SPEC.md §17: branch reconvergence, pump/forward lean, rider, ore spill, destructible terrain, daily seed, music, mobile, and whether the balance indicator is on by default.

- **Older questions** (review-1 to grill-r10-5, 2026-11-27 to 2026-12-18) are in `notes/OPEN_QUESTIONS-archive.md`. Read them only when a round takes up the thing they are about.

### One world (W1 to W5), parked by impl-r10-5, 2026-12-19

"The world model, after the grill" (now in `notes/OPEN_QUESTIONS-archive.md`) belongs to R10.5's plan, which the user stopped (`notes/rounds/W.md`, DECISIONS 2026-12-19). Its still-open lines matter only where W2 reuses the hall sites. Open for the new plan, each for the grill of the round named:

- ~~**How far each support reaches, and where one version gives way to the next** (W1b, on the yard).~~ Settled: DECISIONS 2026-12-20. The words, the supports and their looks are settled (DECISIONS 2026-12-19, site-w1a).
- **The corner shelf's long strut passes close to the cart on the open side** (W1b): measure the clearance, the arm may have to be longer than drawn. The same for the braced bridge's frames (3B) and the deep ledge's posts (1D).
- **Ideas for supports, the user's, 2026-12-19, not decided** (W1b: the user talks them through with that pane: *"All these are ideas I'm going to give to the support building pane, but it doesn't have to keep all the ideas"*). The Field Guide shows the first (user: *"and yes add the stacked trestle"*), not the second; correct it to what is kept.
  - **The helix core used outside a helix, to stack tracks** (built on the yard as stations 20 to 25, three levels, one-sided and two-sided, for the user to ride; whether the game keeps it is not decided): *"I think the helix core could also be used outside the helix to stack tracks... good idea?"* site-w1a's thoughts: a straight tower beside the tracks, arms and struts out to each level, on one side or both; posts straight down from an upper track would stand in the lower cart's way, the tower does not. Only for tracks that run alongside each other, over a floor the tower can stand on; the levels need headroom for the cart and the camera (a set's cap is 3.45 m over the rails for that; the gap itself is unmeasured). It needs no helix piece, so it could stand on the yard before the core does. Where two lines run stacked has to be placed on purpose (W2). Called "stacked trestle" in the guide.
  - **Struts under the braced bridge (3B)** (built on the yard as station 17 beside the plain one, station 16, for the user to compare; not decided): *"Can the braced bridge also have a strut on the bottom?"* site-w1a's thoughts: from sockets in both walls up to the bottom beam, under the posts, one set below each side frame; for the very widest, where both walls have rock below the track; plain 3B where they do not.
- **Nothing holds track that is far from floor and walls**, now that hung track is out: the hollows of W2 must never ask for it.
- **Blockages fixed per seed or per run** (W4). Fixed: "I know what is there" stays true, seeds are shareable, multiplayer works; against: a replayed seed has no surprises. The pane's middle: the blockage fixed, the falling rocks per run.
- **Open sky**: given up for now if need be; the user has ideas (ask in W2).
- **Speed at merges**: a fixed track cannot size its curves, crests and gaps for the cart that arrives. Unmeasured; W2 reports it before anything is thrown away.
- **Smoothness with other lines in view** and with more rock surface: unmeasured (W2, then every round).
- **How busy**: junction spacing that gives zero to three lines in view (W2).
- **Difficulty by depth** in place of distance ridden: yes (the user, DECISIONS 2026-12-23: "easier or harder depending on the depth"; the same mix of places, only harder). Open: what the start looks like, and whether "ride down only" ever lets a line climb a little on momentum (W3).
- **Other carts** (the user, 2026-12-23): wanted on the other lines, "possibly even piloted by other players", and they can hit you; "I don't know the details yet". Open: how often, how you are warned at a crossing or a merge, whether they obey the switches, what a hit does. Not for W2; the world must leave room to see a crossing and a merge in time.
- **Several starts, multiplayer**: later, the user's idea.
- **The replay tool** is keyed by a route of switch letters; in a world by place it wants a position (W3).
- **T1, R11 onward**: re-read when W5 is approved; the Notepad's "Other tracks" (R12, phantom lines) is largely taken over by W4's real lines.
- **Do the R10 halls survive as set pieces** (great halls placed among the hollows, the pane's option C), or do hollows from the field replace them (W2)?

### Left open by W1b (impl-w1b-b, 2026-12-20), for the grill of the round named

- **A braced bridge only where the floor is too deep for a trestle?** (W2) With "least timber" a hollow under 36 m long with a mouth at each end gets a bridge, not a trestle, unless the floor is about 4 to 5 m under. Offered to the user twice as a stronger rule (braced bridges for chasms, trestles for halls); not answered.
- **The yard's stacked stations carry every level** (up to seven tracks, 5 to 7 km of timber a station) though the user prefers three tracks at most on a trestle. Left as a display of the parts; whoever lays tracks on a stack (W4) follows the preference.
- **The stacked trestle has no sway braces along the track**, only girts; the plain trestle has both. Not asked.
- **Splice joints fall at equal parts of a member**, not at a storey's cross timber. Not asked.
- **The game's own hall trestle** (`timber::bent` with the app's ground) still sets a foot 0.6 m under the ray's ground unchecked, and `track/aim.rs` has its own `TRESTLE_MAX` of 15 m. W2 or W3, when supports are built anywhere, sends everything through `supports` and `choose`.
- **A lookup in words for any coordinates, and a start at any coordinates** (W2, W3): offered, not taken into the plan (DECISIONS 2026-12-20).
- **Holes for a track crossing under a trestle, and one trestle joining a taller one** (W4): the user asked; W.md "The user's verdicts on the first ladder" has the hand calculation, nothing is built.

### Left open by W2's grill (impl-w2, 2026-12-20)

- **The limits on a spiral that cuts into a cavern** (the user: "could intersect a cavern partially but we have to have limitations"): how much of a turn may be in the air, what holds it there (bracket, trestle, the stacked trestle's tower), how many turns may show. Asked when tracks are drawn through the hollows (W2's second look).
- **The helix core as a free-standing showpiece in a cavern**: not chosen; it is still drawn in the Field Guide. Correct the guide when the spiral's limits are set.
- **Bridge or trestle over a short hollow**: W2 draws both rules and counts; the user chooses from the maps (second look).
- **Open sky is dropped** (DECISIONS 2026-12-20). If it returns it must not change how the world is made.
- **A lookup in words for any coordinates**: offered a second time as part of the first look, not chosen.
- **What a fixed world costs the feel** (track no longer sized to the arriving speed): told to the user, unmeasured; W2 reports the speeds at merges.

### Left open by W2's second grill (impl-w2-b, 2026-12-20)

- ~~**The limits on a spiral that cuts into a cavern**~~ and ~~**the helix core as a showpiece**~~ (the section above): settled, DECISIONS 2026-12-20 "the network of track": no special rule, no core.
- **The Field Guide still draws the helix core** (`site/index.html`, the "In a ring: the core of a helix" panel and the "Core" term). A site pane (Opus) removes it on the user's word; the stacked trestle's own drawing stays.
- **Chosen on the implementer's pages, not asked yet** (each needs a picture): how strongly the layout seeks the hollows; how many lines exist side by side (zero to three in view); the length under which a hop of rock is a natural bore (guess 60 m); bridge or trestle over a short hollow, both rules drawn; how often each of the five ways of seeing another line comes up; the speed range at each depth.
- **The joins between supports** (a trestle carrying a bridge's end, brackets into a trestle, a ledge into a bridge): a round on the test yard after W2 and before W3, not planned in detail.
- **A level crossing's danger** (a runaway cart crossing the player's path), and the rail gaps of the crossing piece itself (W4).
- **A three-way merge** brings two lines into the player's at once: how it reads at speed is unseen (W4).
- **"Just a tad under half" in a hollow at 2.5 % air** is unproven; a blind track gets 2.8 %.

### Left open by impl-w2-c (2026-12-21)

- **A wall of rock drawn across the track on the curves lap** (`--curves`, seed 1, s = 2362 m, session `2026-12-21_10-34-31`): the rock is open there, the drawn mesh is not; cause not found (W2.md, "The curves lap ridden"). To find before the network puts lines beside one another in the game.
- **A turn tighter than 18 m** was not ridden; 18 m "felt nice" and wide turns "a little less fun" (DECISIONS 2026-12-21). Turns of 12 m and 8 m are on the second curves lap (impl-w2-d, below).
- **What other lines cost to draw** (W2.md, "the user aims for layout C"): triangles a metre of track, full and plain, and the timber under it, to measure when the first other line is built.

### Left open by impl-w2-d's grill on turns, banking and switches (2026-12-21)

- **The dials of the bank formula** are set at 20 m/s by three laps (DECISIONS 2026-12-21). Open: where the wrong-way tilt's limit lies between 12 and 28 degrees and how it tightens with speed; the upper ends of radius, bank, roll and pull (none found); the same in Physical mode (ridden in Kinematic only).
- **A lean held from a turn read as a choice at a split inside that turn** (R6 found it; the user allows splits in turns, DECISIONS 2026-12-21): to play-test when the first split in a turn is ridden (W3 or W4).
- **How flat "flat until the ties part" is**: the pane's 30 degrees of pull on the shared stretch (71 m radius at 20 m/s) is a working number, not ridden as a real switch; the lap has one leg alone, no second track.

### Left open by impl-w2-lattice (2026-12-22; `notes/rounds/W2-lattice.md`)

For the user, when the lattice's page is shown (none blocks the caves on it):

- **From above the lattice is plainly a grid** (a weave like a chain-link fence, nodes in rows; from the side, nodes in columns). Bending it harder does not hide it and costs tighter bends. A rider does not see the map. Is a network that is a grid on the map acceptable if the ride does not feel like one, or must the grid go? (The pane's recommendation: ride it on paper first, in the views from the cart that impl-w2-d draws, before judging by the map.)
- **Three junctions in ten with two lines each way are level crossings**, where there is no choice (the cell network's share, kept). With that share a split comes every 290 m at best and every 385 m as built, against the goal of 270 m. Fewer crossings, or smaller quadrants (about 100 m)? (Recommended: fewer crossings first; it costs nothing.)
- **A link between two junctions is an S with two corners of 60 to 70 degrees on bends of 18 to 26 m**, because two lines that share a node leave it on one heading. The way to mend it without leaving the lattice is the user's own junction ideas (a crossing with side routes, a double crossover: both lines run straight through and the choice is a short curve between them), which belong to round W2p. Until then: are such S links fine to ride? (Bends of 18 m "felt nice", DECISIONS 2026-12-21.)
- **A ride on the lattice keeps its direction for kilometres** (a 3 km ride ends two thirds of its length from its start; on the cell network a fifth). The headings may not turn faster without breaking the rule that every node has one or two lines each way. Fine, or should lines wander more?

- **(Added 2026-12-22, job 2.) How often should a ride come to a spiral, a switchback or an oval, and in what mix?** A long link is a second way out of a junction that goes round on the spot down to the node two layers under it. With every one the lattice has room for, a ride meets one every 1.5 km; the draw is 4 spirals, 3 switchbacks, 3 ovals in 10 (as laid, about 5, 1 and 3: a switchback is often too large for its place). Recommended: every one there is room for, and the mix judged once the caves round them can be seen.
- **(Added 2026-12-22, job 2.) How many of the junctions with two lines each way should be flyovers?** Each one costs a split and a merge, and they stand only where two lines each way meet with no long link: 2 nodes in 10 in the fast weave. Measured (12 rides of 3 km): a share of 0.15 gives a flyover every 9 km of ride, 0.3 every 3 km, 0.5 every 2.3 km, with splits 2.3, 2.2 and 2.1 a km (2.5 with none). A flyover about every kilometre needs every node to send its second line (then 0.87 a km at a share of 0.5, splits 1.8 a km, and half as many long links). impl-w2-d asks this with the caves to look at. The table: `notes/rounds/W2-lattice.md`, "The flyover".

For the next pane on the network:

- Not measured on the lattice: more than one seed, rides over 3 km, the top of the world (layers 0 to 2), `seek`, `lroam` and `sweep` (built, off).
- Not built: three-way switches, junction designs in a node's zone (the plan's, not this job's). (A spiral in the column under a node is built: the long link.)

### The same world on every machine (for W3; found 2026-12-22 by impl-w2-d)

- Windows (Gaia) and Linux (zeus) do not build exactly the same world from the same seed today: the arithmetic differs from about the twelfth digit (the system's own `sin`, `cos`, `powf`), and now and then that flips a choice, such as which support holds a stretch of track. Each machine agrees with itself.
- The user's requirement, in their words: "two players seeing the same thing without having to sync the world". So before the world is built in the game on more than one kind of machine: one pure-Rust maths library for the generation crate (`libm`) in place of the system's, and a test that compares a digest of a piece of the world against a number written down (review-w2: requirement 1 already asks for it; W3 is late enough).
- Until then: a before and an after, and all the pictures of one place, are made on one machine.
