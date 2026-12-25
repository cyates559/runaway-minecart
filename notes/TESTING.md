# Testing strategy

The user asked during R2 (2026-12-03): *"I wonder what kind of tests or proofs we can develop for this game to make it rock solid while we develop."* This is the plan, with what already exists marked. Everything here runs headlessly in the Bevy-free crates (`cargo test`), so it is cheap enough to run on every change. What tests cannot do is tell us whether the game *feels* right; that stays with the user's play-test at the end of every round.

## 1. Analytic physics checks (in place since R1, extended in R2)

Every closed-form result in the spec is a unit test in `minecart_sim`:

- terminal speed on a slope, brake stopping time, rolling back up a climb (R1);
- the tip threshold on a flat curve `v²κ·h > g·(b ∓ y)` (SPEC §14), checked 3 % either side for three leans;
- the balance point `y = b − h·tan φ` is an equilibrium (the sim holds 25° for a second from an exact start);
- the straight-line sign rule: `y > b` lifts the **left** wheels and, held, tips the cart over at `φ_fail`;
- the weight shift overshoots (so the input has momentum) and settles;
- removing one rail with a neutral lean drops the cart into the gap (SPEC §14); dropping back shallow catches the rail, dropping back deep hits the rail end;
- two wheels roll faster than four; leaning on a straight scrubs speed.

These catch sign, unit and convention mistakes, which is where physics code fails most. Add one whenever a new formula enters the spec.

## 2. Bots as proofs of playability (R2: demo audit; R6: fairness bot)

A **four-wheel bot** leans so the effective-gravity line stays between the rails (`x_eff → 0`), and a **balance controller** (`minecart_sim::balance_controller`, PD on the roll error around the balance lean) holds a two-wheel pose. With them, every claim a hand-built or generated track makes becomes a test instead of a hope:

- `demo_loop_survivable_with_the_right_lean_and_lethal_without`: the R2 demo loop is survived twice over by the bot; with no input the cart tips in the under-banked curve; the over-banked curve and the adverse bank each tip without the right lean and are survivable with it. The test also prints the arrival speeds at the three hazard curves, which is how the pieces were tuned.
- `demo_loop_is_playable_in_every_roll_mode`: the same loop in Physical, Assisted and Kinematic.
- R6's **fairness bot** (SPEC §14) is the same idea on seeded tracks: a look-ahead AI drives N seeds and reports every death whose tell was visible for less than `T_react`.

- R7 added the **dodge** (a steeper two-wheel pose past a side beam, started 1.6 s before it) and the proof that no hazard the planner places needs the runaway rule to be wrong: the bot test asserts the runaway never fires on a planned track, and counts dodges (≥ ¼ per seed) so a silent "no obstacles placed" cannot pass it.

The same bots are also available in the app (`--bot`) for soak tests without a human.

## 3. Property tests over seeds (in place since R3)

`planned_tracks_satisfy_every_invariant` (gen) plans 4 km for 40 seeds (`MINECART_SEEDS=N` for more) and asserts on every segment: `R_min`, the helix rule, airtime pieces straight with the flight landing inside them, every other piece pressed on at `v_hi` (`lift_margin`), the speed floor and ceiling, curve survivability at `v_lo`, curvature continuity, bank zero at joins, the clearance invariant beyond `clearance_path_skip`, descent, and zero forced pieces. `planned_track_is_identical_across_step_phases` (sim) drives the real app loop with the cart started 0 / 5 / 10 cm further along and compares segment hashes (SPEC §14). `four_wheel_bot_survives_planned_tracks_in_both_player_modes` (sim) is the playability proof against `Physical` and `Kinematic` over 10 seeds × 2.5 km. `cargo run -p minecart_gen --example plan -- --seeds 40` prints rejection statistics. Since R6 the sweep also checks every hazard record (the fairness rule, holdability with slack, the steady tilt, spacing); R7 added the side-obstacle geometry checks (the resting cart's polygons hit the rectangle, the rolled range clears it by the margin, the depth, the band, the approach tilt) and the Trap-ending checks, plus "not starved" floors so a rule that silently rejects everything fails the test.

## 4. Invariant assertions inside the sim (in place since R3)

`minecart_sim::check_invariants` runs after every `step` in debug builds (which is what `cargo run` builds): `s_max` monotone, finite state, `|y| ≤ 1.5·y_max`, `|φ| ≤ φ_fail` while OnRail, four wheels down only with `φ = 0` and both rails present, air state present exactly while Airborne. Every play-test and every bot test doubles as a fuzz run; a failed assert prints the full state. (Energy monotonicity was left out: scrub and the brake make it fiddly to state exactly.)

## 5. Golden-run regression (in place since R3; agreed 2026-12-04 as the guard for "tune as we go")

Three golden files, compared with small tolerances (2 cm, 2 cm/s, 0.01 rad) so float noise never trips them but any tuning change does:

- `crates/minecart_sim/golden/r2_demo_loop.txt`: the R2 demo loop with a scripted two-wheel window (lean 1.0 at 8–8.5 s, the balance controller holding 25° to 14 s, then the four-wheel bot), 60 s at 0.5 s. **This is the feel guard**: it only depends on `SimParams` and the demo pieces.
- `crates/minecart_sim/golden/seed_1_bot.txt`: planner + sim on seed 1 with the bot, 90 s. Changes whenever the planner or the sim changes.
- `crates/minecart_gen/golden/planner_seeds.txt`: a hash of the planned geometry for seven seeds.

`UPDATE_GOLDEN=1 cargo test` rewrites them; do it in the same commit as the deliberate change and say so in the message.

## 6. Smoke tests of the app (in place since R1)

The pane cannot see the screen, so the app scripts itself: `--shot-at`, `--exit-at`, `--autobrake`, `--autolean`, `--bot`, `--roll-mode`, `--restart-after`, and since R4 `--crash-at` (forced tip-over) and `--pause-at` (opens the pause menu). On the paused desktop (`--menus xp`) `--menu-do <steps>` presses a pad's buttons, keys and the mouse and takes pictures (`plugins/xp/script.rs` lists the steps). `--shot-at` / `--exit-at` count **real** seconds since launch (so they fire while paused or in slow-mo); the sim-side flags count run time. Every round's notes record the command lines used. The frame-hitch log and 60 s summaries make the "runs for N minutes with no hitch" items checkable.

**Locked screen (found in L1, the hard way):** when the user walks away the screensaver locks the screen after 10 minutes (`ioreg -n Root -d1 -a | grep -A1 CGSSessionScreenIsLocked`). From then on a game launched from the pane has no composited window: System Events lists no window for the process, **every screenshot is pure black** (a constant ≈ 57 KB PNG), and timings are garbage (multi-second frames, random ≈ 38 ms stalls, "GPU-bound" phases). Check the lock first whenever screenshots go black or a soak turns strange, and do not draw performance conclusions from a locked session. The pane cannot unlock the screen.

**Window focus (found in L1):** a game launched from a terminal never has keyboard focus, and Bevy's default `WinitSettings::game()` puts an unfocused window into a timer-driven low-power update mode. The app now sets `UpdateMode::Continuous` for both focused and unfocused, so scripted runs behave the same whether or not the window is in front. The log prints `window focused:` events.

**Reading the hitch log:** it prints the frame time, the fixed-loop time, how many fixed steps ran in that frame and the worst step's update / post phase. Several steps per frame = catch-up after a slow frame (capped at 6 by `max_delta`); a phase far above its usual ≈ 1 ms with nothing to do = the thread was descheduled (check the screen lock before anything else).

**GPU-bound frames look like a slow fixed loop:** the hitch log's "fixed loop N ms" grows when the renderer is slow, because the fixed timestep catches up with several steps per frame. Before blaming the sim, check the frame rate (the 60 s summary) and profile with `sample <pid> 8`; if every thread is waiting, it is the GPU or the OS (a locked screen looks exactly like this).

## 7. Headless Avian (in place since R4)

`ragdoll_comes_to_rest_inside_the_tube` (app crate) builds a Bevy app from `MinimalPlugins + TransformPlugin + PhysicsPlugins` with `TimeUpdateStrategy::ManualDuration`, spawns the crash bodies (no meshes) and the greybox colliders on seed 1's first straight, runs 8 simulated seconds and asserts the tub is at rest, inside the tube and above its floor. It is the regression guard for the colliders (tunnelling through the trimesh or the rails would fail it) and runs in half a second. `app.finish()` / `app.cleanup()` must be called before updating; Avian registers resources there.

**Performance changes need a screenshot (R5, the hard way):** a render setting that breaks the 3-D view still reports a healthy, even *better*, fps. Every performance experiment and every default change gets a `--shot-at` screenshot read back by the pane before the number is believed.

## 8. Tester notes (in place since 2026-12-13, after R6)

The one test only the user can run (does it feel right?) now leaves data: **F8 / pad Back** freezes the game, screenshots the frozen frame and opens a note box; every note goes into `notes/playtest/<session>/notes.md` with the seed, distance, cart state, next switch and hazards, the last lock, the last 3 s of input (stick, brake, lean past balance, roll at 10 Hz), the log tail (repeats collapsed) and the screenshot's name, and `game.log` holds the whole session's log. Every screenshot (F8, F12, `--shot-at`, `--shot-s`) is saved at full size with a **1280-wide copy** beside it (`note-01-small.png`, `shot-001-small.png`; `plugins/shots.rs`): a 4K frame reads into a pane at 250k–420k characters, the small one at a fraction of that, so **a pane reads the small copy** and opens the full one only for a detail. Every derail writes a **`Derail N` entry** of its own (the same snapshot, headed by the cause, plus `derail-NN-small.png` taken 0.5 s in, small copy only), so a death described after the fact has a record without F8; `--bot` runs write none, `--crash-at <s>` makes one for a smoke test. The pattern (snapshot at the press, freeze, settle, shoot, then draw the box; empty notes save; cancelled notes delete their shot; unpause only if the note paused) came from the HP2 workbench's note feature. Reproduce a note with `--seed <n>` and `--shot-s <distance>`; the pane's own smoke test is `--note-at <s>` (flags at that real time, saves itself a second later; `--notes-dir` keeps it out of `notes/playtest/`). The seed-4 smoke: `cargo run -p minecart -- --seed 4 --bot --note-at 25 --exit-at 28 --notes-dir <scratch>`; check that `note-01.png` has no box in it and the entry names the lock.

## 9. Terrain (in place since R8)

The density field and mesher are pure functions of world position, seed and the carve list, so they are tested headlessly in `minecart_gen`: a sphere meshes **closed** (every directed edge cancelled by its reverse), **outward**, with the **volume** by the divergence theorem within 4 %; two chunks sharing a face produce identical vertices on it (no cracks); the same chunk hashes the same meshed first or last, from a 500 m or a 900 m plan (SPEC §14 chunk-hash determinism); `Planner::extend_to` produces the same segments the horizon rule does (so pre-planning for the terrain changes no track); the rails, the clearance envelope and the space under the ties are **air** at every third sample of three seeds, and no vertex of the first 30 chunks of three seeds lies inside the envelope; pits open under jumps, dead ends get a pocket and close, the run starts in a tunnel that closes behind it; `wall_hit` finds the surface. `chunk_meshing_cost_is_printed` prints the per-chunk cost (`-- --nocapture`). The offline `terrain` example (`cargo run -p minecart_gen --example terrain -- --seed 1 --slice 120 --plan 300 --obj out.obj`) prints ASCII cross-sections and plan views, dumps an OBJ, and `--render out.png --at <s>` draws the chunks from the chase camera with a built-in software rasteriser, so a pane can check the carve and the facets without a window (it caught R8's ceiling blocks). What stays with the screenshot: the look (facet size, colour, AO) and whether anything floats.
