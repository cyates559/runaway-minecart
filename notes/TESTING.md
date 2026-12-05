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

The same bots are also available in the app (`--bot`) for soak tests without a human.

## 3. Property tests over seeds (R3 on)

For thousands of seeds the planner's invariants are asserted on every planned segment: curvature never jumps, the clearance hash holds, `v_lo` never falls below `v_min_plan`, every turning piece has a survivable speed window, nothing airborne is on a curve, same seed gives identical segment hashes across fixed-step phases (SPEC §14). They fuzz the planner for free and should run in CI.

## 4. Invariant assertions inside the sim (proposed for R3)

Debug-only `debug_assert!`s that fire during the user's own play-tests: `s_max` monotone, the cart never rests on a pivot whose rail is missing, energy never increases on a flat, `|φ| ≤ φ_fail` while OnRail. Every play-test then doubles as a fuzz run.

## 5. Golden-run regression (R3; agreed 2026-12-04 as the guard for "tune as we go")

Record the sim trace (`s`, `v`, `φ` every 0.5 s) for a fixed seed and scripted inputs, and diff it in a test. A tuning change that alters the trace has to be deliberate (update the golden file in the same commit). Protects the feel the user approved from drifting under later rounds.

## 6. Smoke tests of the app (in place since R1)

The pane cannot see the screen, so the app scripts itself: `--shot-at`, `--exit-at`, `--autobrake`, `--autolean`, `--bot`, `--roll-mode`, `--restart-after`. Every round's notes record the command lines used. The frame-hitch log and 60 s summaries make the "runs for N minutes with no hitch" items checkable.
