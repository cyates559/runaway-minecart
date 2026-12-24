# `yard-1`, the findings: switches, lanes, plunges and the test yard

What a reader found in the code and the notes for `notes/rounds/yard-1.md`, 2026-12-23. The hand-off says what to do; this is where to look things up. The hand-off is right where the two differ. **Corrected since:**

- The order is plunges, lanes, switches, and each is a lap of its own in the list of laps.
- With the pieces there are, a lip needs one `Grade` of 19 m to reach 32 degrees from 12 m/s and 28 m from 15.2; two in a row of about 40 m and 57 m to reach 45. 60 cannot be done with them.
- Of the game's obstacles only a missing rail and a closed lane with a buffer stop fit in any lane as they are.
- Cribs have been ridden to about 32 degrees.
- **The plunge lengths in section 5** come out up to 3 m short at 32 and 45 degrees once the bend has the 6 m of easing that every piece has, and a lip that is too short lifts the cart off. Use the table in the hand-off, which was ridden with the cart's own step.
- Real merges and the general net are `mine-4`, not W3. Line numbers are those of commit f40140a; the open questions are now in the section `yard-1` of `OPEN_QUESTIONS.md`.


Read at commit f40140a. Nothing was built, run or ridden. Each number says how it was found: **looked up** (in code or notes), **worked out** (small programs with the cart's own numbers) or **guessed**. No number here was measured in the game.

Short paths: `gen` = `crates/minecart_gen/src`, `sim` = `crates/minecart_sim/src`, `app` = `crates/minecart/src`.

## In short

- Nothing in the cart's physics needs a switch to be flat. Three things keep it flat: the fork piece has no bank in it, the planner asks for zero bank at the point, and the turtle turns about the world's vertical, so two arms laid on a bank would not lie in one plane.
- A steady grade is not forbidden at all. Today's switches already lie on the slope of the track.
- The first thing a bank breaks is the choice, not the balance. From 7.5 degrees of bank on straight track, a rider who does not lean always gets the arm on the low side. Past 43.8 degrees nobody can choose the high arm.
- The yard has one track, no switch and no hazard, by construction. The shortest way is a new lap in `yard.rs` with its own flag, plus a small "switch" item in the planner's yard branch.
- A plunge of 60 degrees needs a new piece whose lip bends more gently as the cart speeds up. The present Drop and Grade pieces bend at one steady rate, and that lifts the cart off or makes the lip very long.

## 1. How a switch is made today

### The parts

| Part | Where | What it does |
|---|---|---|
| The arm | `gen/track/piece.rs:93`, profile `:166` | `Piece::Fork { side, radius, angle }`: an arc with its bank written as 0. |
| Its size | `gen/track/planner.rs:279-282`, `fork_piece` `:430` | Radius 120 m, length 60 m, choice deadzone 0.12. |
| May there be one here | `planner.rs:1169` `switch_allowed` | Spacing, open switches (at most 2, `:277`), hazards behind, **bank under 1e-9 (`:1177`)**, room in the rock. No test of the grade. |
| Laying it | `planner.rs:1864` `try_switch` | Picks wye, turnout or three-way. The straight arm is a plain `Straight` (`:1908`). Every arm is checked like any piece; then one segment per arm is committed and the switch added (`:2069`). |
| The arms against each other | `planner.rs:281`, `blocked` | Arms may be closer than the 8 m clearance until 60 m past the point. |
| The choice | `sim/lib.rs:513` `choice_signal`; `gen/track/graph.rs:619` `Switch::choose` | The lean past balance, read from the stick. Over 0.12 toward an arm takes that arm; else the default. On two wheels the signal is plus or minus 1. |
| When | `app/plugins/track.rs:254` `latched_lean`, `:366` `maintain_track` | The newest lean past the deadzone in the last 0.5 s, read at the point itself. |
| After | `graph.rs:905` `resolve`; `planner.rs:278` | The arm not taken is cut to a stub of 120 m. |
| The new solver's lead | `gen/link.rs:67-68`, `:311-321` | 20 m of `Piece::Fork`, so flat too; radius from a pull of 30 degrees (71 m at 20 m/s). The game does not use `link.rs` yet. |

### What is drawn

- Both outer rails run on through the switch. The inner rails have the same gap at the point and at the frog (`app/plugins/track.rs:752` `inner_rail_voids`).
- Ties are shared while the centrelines are under 1.6 m apart (`:98`, `:1610`, `:1683`). They follow the track's own right and up.
- **No guard rails are drawn at all.** The frog is a gap in the rails, not a casting.
- The switch stand is built upright (`:1793-1795`, `level_basis`).

### What forces it to be flat and unbanked

| Kind | What | Verdict |
|---|---|---|
| Piece | Bank is 0 inside `Piece::Fork` (`piece.rs:166`) | Forces it by construction. The turtle does carry a starting bank through (`gen/track/turtle.rs:130`), so this is less strict than it looks. |
| Planner gate | `leaf.cursor.bank.abs() < 1e-9` (`planner.rs:1177`) | Forbids it. In practice always true today, because every catalogue piece ends at bank 0. |
| Geometry | The turtle yaws about the world's vertical at constant pitch (`turtle.rs:91-101`) | **The real obstacle.** See below. |
| Sim | None | The cart feels only the frame and the curvature. |
| Drawing | The stand only | Rails, ties and frog are right by themselves if the arms share one plane. |
| Grade | None | Allowed today; switches sit on the usual slope. |

### Why the geometry matters

If a bank is simply added to today's arms, they do not lie in one plane. Worked out where the ties part (1.6 m apart), radius 71 m:

| Grade | Bank | Wye: height step between the beds | Wye: twist between the beds | Turnout: step | Turnout: twist |
|---|---|---|---|---|---|
| 6.5° | 0° | 0.03 m | 1.9° | 0.03 m | 1.4° |
| 20° | 0° | 0.08 m | 6.0° | 0.08 m | 4.3° |
| 30° | 0° | 0.13 m | 9.2° | 0.12 m | 6.5° |
| 6.5° | 10° | 0.30 m | 3.5° | 0.29 m | 2.5° |
| 6.5° | 20° | 0.57 m | 6.1° | 0.56 m | 4.4° |
| 6.5° | 30° | 0.82 m | 8.7° | 0.81 m | 6.2° |
| 20° | 20° | 0.62 m | 8.2° | 0.58 m | 5.9° |

A tie is one straight timber, so a step of 0.3 m already shows. On a pure grade the fault is small up to about 10 degrees and visible at 20 to 30 (guessed).

### What to change

1. **An arm that turns inside its own plane.** Freeze right and up at the point (`r0`, `u0`, `t0`) and turn about `u0`: tangent = cos(psi)·t0 − side·sin(psi)·r0; up stays `u0`. Pitch, yaw and bank for the turtle follow from that frame. With it the step and the twist are 0 at every bank and grade (worked out). The straight arm is a `Straight`, which already holds pitch and bank.
2. **A roll-in before the point**: a straight whose bank goes from 0 to the test value and stays there. `Profile::lines` can end on a value other than 0; no catalogue piece does so.
3. **A hold** of steady track before the point, then the arms in one plane for the whole lead (20 m covers a wye's 13.6 m and a turnout's 18.1 m at 71 m radius).
4. **A roll-out** on each arm after the ties part.
5. **The planner gate** `:1177` goes, or asks for "steady" instead of "zero". The yard does not reach that gate, so the test does not wait for it.
6. **The stand** takes the frame's right and up in place of `level_basis`.

### What happens to the arms on a bank

- **The high arm climbs and the low arm dips** relative to the trunk, because the plane is what stays unbent. At 6.5 degrees of grade and 20 degrees of bank, radius 71 m, the high arm is at −1.7 degrees after 20 m and the low arm at −11.0; at 30 degrees of bank +0.4 and −13.2 (worked out). So "no change of grade" holds for the plane and the trunk, not for each arm's own slope. The user should hear this once.
- **The low arm is an ordinary banked turn.** The high arm is a turn banked the wrong way, by the full bank. That makes the high arm the limit.
- **Frog and rails** look as they do now, tilted as one piece. There are no guard rails to fix.
- **What the rider sees:** the camera stays upright (`app/plugins/camera.rs:693`, `:806`) and follows 30 percent of the cart's own roll (`:257`), so a banked switch appears tilted by its full bank.
- **The bank does pull the choice to one side.** The figures are in section 3.
- **In a turn it is different.** What counts is the pull past the bank, not the bank. In a turn banked to balance, the signal with no lean is near 0 and the choice reads as on flat track, however steep the bank (worked out).

## 2. What is already decided or measured

- The task itself, DECISIONS.md:1469: *"I believe we can make them more generous. they have to be "flat" in the sense that they don't twist or bend/change grade, but I think they can have a (consistent) grade and even a bank. we want to find the maximum bank, and see if there should be a maximum grade."*
- Earlier, DECISIONS.md:1258: *"maybe we can allow slight rotation of that flat section (it not being able to bend would still be true though)... only if that helps, and I would want to test the feel of that in a test yard."*
- DECISIONS.md:1204: *"Yes, flat until the ties part"*. The 71 m radius at a pull of 30 degrees is the pane's working number there.
- DECISIONS.md:1205, may a split sit in a turn: *"Anywhere, in a turn too"*. That both ways then carry the trunk's bank is the pane's reading, not asked.
- DECISIONS.md:1216, how a switch is read: *"all that's required for us to read it really is the rails themselves, the split at the beginning and the frog at the end always tell us we are looking at a choice ahead"*. So the test switches get no markers.
- DECISIONS.md:1219-1225, ridden at 20 m/s in the easy (Kinematic) mode: a pull of 46 degrees is fine. 12 degrees of wrong-way tilt is fine; 28 is not: *"the wrong way tilt was too extreme for that speed"*, *"It's just a tiny bit too intense"*. Bank to 64 degrees was fine.
- DECISIONS.md:429: *"basically any lean at all should allow you to change routes."* A steep bank works against this for the high arm.
- `notes/rounds/W-requirements.md:40`: a switch is a point, flat and gentle until the ties part, a slight tilt allowed once ridden.
- `notes/OPEN_QUESTIONS.md:66-70`: open are the wrong-way limit between 12 and 28 degrees, a lean held from a turn misread as a choice, and the 71 m lead, which was never ridden as a real switch.
- `notes/rounds/W2-third-look.md:57`: needing flat, gentle track halves the choices (one per 863 m against 427). More generous switches are what could win them back.
- SPEC.md:861 and `notes/OPEN_QUESTIONS-archive.md:117` say the same as section 1: banked switches first need pieces that carry their bank on.
- Lanes, DECISIONS.md:1412-1418: *"multiple track segments in parralel could have the timbered frames (a set) cover them all at once (instead of just one track at a time)... we can also have these sections have lots of crossover type choices with lots of obstacles."* Sizes worked out there: tracks 3 m apart, one beam of about 9 m over three.
- Lanes use the game's own obstacles, *"we have our own obstacles"*, with *"more variation"* (DECISIONS.md:1474). New ones are designed by the user in a grill (:1475).
- Plunges: *"All three heights of plunges are fine as well"* (DECISIONS.md:1458). The rule on steepness is now *"depth sets the average predicted speed range with some error"* (:1464).

## 3. The physical side

The cart's numbers (looked up, SPEC section 16 and `sim/lib.rs`): half gauge 0.45 m, height of the centre 0.55 m, tub travel 0.6 m, tip-over 45 degrees, deadband of the easy mode 0.15 m.

### Which bank a cart stands on, on straight track

Worked out. **These do not depend on speed or on grade**, because on a straight only the bank tilts the weight. So 15, 18 and 21 m/s give the same answer; speed matters only on the arms.

| Bank | What happens |
|---|---|
| 7.5° | The signal without a lean passes the deadzone. From here on, no lean means the low arm. |
| 15.3° | Easy mode: the high wheels lift with no lean. |
| 39.3° | Physical mode: the cart with no lean lifts, and then tips over. |
| 43.8° | Full lean uphill no longer reaches the high arm. |
| 53.7° | Easy mode: wheels lift even at full uphill lean. |
| 56.3° | Easy mode: tips with no lean. |
| 62.4° | Physical mode: lifts even at full uphill lean. |

### How much lean the choice needs (1 = full stick; minus = uphill)

| Bank | Signal with no lean | Lean that balances | Lean for the high arm |
|---|---|---|---|
| 0° | 0.00 | 0.00 | −0.12 |
| 10° | 0.16 | −0.16 | −0.28 |
| 20° | 0.33 | −0.33 | −0.45 |
| 30° | 0.53 | −0.53 | −0.65 |
| 40° | 0.77 | −0.77 | −0.89 |
| 50° | 1.09 | not reachable | not reachable |

The straight of a three-way is held only in a window of 0.12 either side of the balancing lean. (A turnout's straight is also kept by any lean away from its curve: a side without a way counts as the default, `graph.rs:619-633`.) On a bank of 30 degrees that is between 0.41 and 0.65 uphill.

### The arms: pull past the bank, radius 71 m

Plus means toward the low side of the bank. The user has ridden 46 degrees and called it fine, in a turn banked the right way or up to 12 degrees the wrong way.

| Speed | Bank | Low arm | Straight arm | High arm | Lean to keep four wheels on the high arm, easy mode |
|---|---|---|---|---|---|
| 15 | 0° | −18° | 0° | 18° | 0.05 |
| 15 | 10° | −9° | 10° | 27° | 0.21 |
| 15 | 20° | 1° | 20° | 35° | 0.40 |
| 15 | 30° | 11° | 30° | 44° | 0.62 |
| 15 | 40° | 23° | 40° | 52° | 0.91 |
| 18 | 0° | −25° | 0° | 25° | 0.18 |
| 18 | 10° | −17° | 10° | 33° | 0.35 |
| 18 | 20° | −8° | 20° | 41° | 0.54 |
| 18 | 30° | 2° | 30° | 48° | 0.77 |
| 18 | 40° | 13° | 40° | 55° | over 1 |
| 21 | 0° | −33° | 0° | 33° | 0.33 |
| 21 | 10° | −25° | 10° | 40° | 0.50 |
| 21 | 20° | −17° | 20° | 46° | 0.71 |
| 21 | 30° | −9° | 30° | 53° | 0.95 |
| 21 | 40° | 0° | 40° | 59° | over 1 |

With today's 120 m radius the high arm at 20 degrees of bank pulls 30, 33 and 37 degrees at 15, 18 and 21 m/s.

A small simulation of the roll alone agrees (worked out, not the game's own code): in Physical mode a cart with no lean tips at 40 and 50 degrees of bank and holds at 30; at 50 degrees a full uphill lean still reads as the low side.

### What fails first, in order

1. No lean stops meaning "the default" (7.5 degrees). This is a change of rule, not a crash.
2. The wrong-way tilt on the high arm (somewhere between 12 and 28 degrees at 20 m/s, from the user's own ride).
3. The easy mode lifts wheels with no lean (15 degrees). It looks busy but is harmless up to about 50.
4. Physical mode tips a cart with no lean (39 degrees).
5. The high arm cannot be chosen (44 degrees).

So a wye's limit is probably near 20 degrees (guessed). A turnout whose curved arm goes to the **low** side has no wrong-way arm and may go to 30 or 40. A switch in a banked turn may go further still.

### Grades

Grade hardly touches the choice or the balance. It touches speed. Worked out for 18 m/s at the start of a 20 m ramp, then 25 or 45 m on the grade to the point:

| Grade | Speed at the point | Coasting speed of that grade | Pull on a 71 m arm | Radius for a pull of 30° |
|---|---|---|---|---|
| 10° | 19 to 20 m/s | 25 | 29 to 30° | 67 to 71 m |
| 20° | 22 to 24 m/s | 36 | 36 to 40° | 90 to 105 m |
| 30° | 24 to 27 m/s | 44 | 44 to 50° | 118 to 144 m |

- What fails first on a grade is the pull on the arms, if the radius is not laid for the speed there. **Lay the radius from the speed at the point.**
- Second is sight: a point close behind the lip of a grade is hidden until the lip. Keep the point well past the lip.
- Third is the frame of the bed: track over 8 degrees of grade or 12 of bank is on timber, not gravel (`gen/density.rs:154-155`), and shared ties over a timber bed at a switch have not been looked at.

### The ladder to ride

| Group | Stations |
|---|---|
| Control | Wye and turnout at 0° bank, usual slope, 71 m radius |
| Turnout, curved arm to the low side | 10, 20, 30, 40° |
| Turnout, curved arm to the high side | 10, 20, 30° |
| Wye | 10, 20, 30° |
| In a banked turn | Two: one arm keeps the turn, the other goes wider or straight |
| Grade, no bank | 10, 20, 30° |
| Both | 20° grade with 20° bank |

That is 2 + 4 + 3 + 3 + 2 + 3 + 1 = 18 stations. Alternate left and right. 50 degrees on straight track is left out: the high arm cannot be chosen and Physical mode tips. The three-way is left out on banks at first. Ride it in both modes; the earlier limits come from the easy mode only, which is also the mode the game starts in (`app/plugins/cart.rs:96`).

## 4. The test yard

### How it works

- `gen/yard.rs`: a `Lap` (`:143`) is a list of pieces and a list of stations (`:86`). It is built once per process (`lap()` `:242`).
- A plain station is **one** piece in plain tunnel (`Lap::plain` `:169`); `hall` (`:186`) and `crossing` (`:206`) add hollows. `build()` is at `:379`.
- `piece(k)` (`:928`) hands the k-th piece to the planner; the lap repeats for ever.
- The planner's yard branch (`gen/track/planner.rs:982-994`) lays that piece unchecked, with no branch, and **returns before any switch or hazard code**.
- The curves laps are a second list of pieces (`build_curves2` `:873`, `CURVES` at −6.5 degrees, 20 m/s) chosen by `use_curves` (`:594`). Captions come from `curve_caption` (`:839`).
- Flags in `app/main.rs`: `--yard` `:220`, `--curves`, `--curves2`, `--curves1` `:223-231`, `--station <n>` `:232-237`, seed 1 and plan parameters `:317-325`. `--station` turns the lap so that station comes first (`starting_at` `:908`).
- The yard's slope is −3 degrees (`:120`), on which a cart coasts at 12.6 m/s (worked out).

### Can it have these today?

| Wanted | Today |
|---|---|
| A second track | No. One leaf, one list of pieces. |
| A switch | No. The yard branch passes `None` for the branch and returns first. |
| Three tracks side by side | No. Also, the track graph is a tree: each segment has one parent (`graph.rs:417`), and `NodeKind::Merge` (`:143`) is named but not built. |
| A hazard | No. `evaluate_unchecked` (`planner.rs:2209`) always gives an empty list. |

### Shortest way: a new lap with its own flag

Not the yard's own lap: its test asserts that it has no switches and no hazards (`the_yard_lays_its_pieces_lap_after_lap`, `gen/yard.rs:1283`; it also asserts that the lap only falls and never comes within 30 m of itself), and it has 27 stations before a new one. The curves laps already show the pattern: a new `build_...()` in `yard.rs`, a new number for `use_curves`, a flag in `main.rs`, captions, and a small test file of its own like `crates/minecart_gen/tests/curves_lap3.rs`, because the lap is built once per process. Proposed: one lap with three groups (switches, lanes, plunges), so `--station n` jumps to any of them.

**Needed for all three:** stations made of several pieces. `plain` takes one.

**Switches on banks and grades**
1. The in-plane arm, the roll-in and the roll-out (section 1).
2. A "switch" item in the lap, and in the planner's yard branch the last part of `try_switch` without its checks: commit two arms with their `Branch`, split the leaf, call `add_switch`.
3. No merge is needed. Both arms have the same length and share the lap index, so each lays the rest of the lap from its own end. Whichever arm is taken, the next station comes. The arm not taken is cut to its stub as in the game.
4. Do not lay a second switch while one is open, or the open ends multiply. Stations at least about 150 m apart (guessed; the stub is 120 m).
5. The yard checks no clearance, so tracks from different arms can run into each other. Alternate the sides and look at the plan drawing before riding.

**Lanes with crossovers**
1. The hard part is that lanes come together again and the graph cannot merge. Two ways:
   - **A lane sheet for the yard only (shorter).** Three straight lanes are drawn once. At each crossover the ridden track has a switch: stay, or change. The changed arm goes on along the next lane's line as its own copy. Copies of a lane must not be drawn twice.
   - **Real merges in the graph (longer).** The mine needs them anyway (W3). Then the lanes are an ordinary use of them.
2. A change of lane over 3 m (worked out, one smooth S, flat): at a pull of 30 degrees 24, 29 and 34 m at 15, 18 and 21 m/s, 1.6 s; at 20 degrees 31, 37 and 43 m, 2.0 s.
3. Hazards laid by the lap: `Hazard` records on the segments. Sizes from `section::obstacle_inner`, as `place_obstacle` does (`planner.rs:2800`).
4. The game's obstacles hang from the tunnel's wall and are drawn out to 4.4 m (`app/plugins/hazard_dress.rs:187`); the cart is tested out to 3.5 m (`sim/lib.rs:31`). With lanes 3 m apart, a beam from the wall into an outer lane fits. **A middle lane has no wall**, and an obstacle for it would reach into its neighbour. Missing rails fit any lane; a buffer stop does where the lane is cut in two; a rockfall and a full gap need work first (the table in the hand-off). Beams and rock spurs work for the two outer lanes. How a beam or spur stands in the middle lane is a look, so it is the user's to say.
5. One timber set over all three: posts at about 4.9 m either side of the middle lane, a cap of about 10 m (worked out from the post distance 1.9 m, `app/plugins/frames.rs:24`). That is under the 12 m limit for one stick (`gen/supports.rs:248`). Today no set stands within 5 m of a sibling track (`frames.rs:42`, `:57`); that rule must be off here.
6. The rock: one round tunnel per track. At 3 m apart they run together into one wide opening by themselves. Whether that shape looks right is unseen.

**Plunges:** section 5. They need no second track and no switch, so they are the quickest group to ride.

**Order of building (proposed):** plunges, then switches, then lanes. The lanes use the switch item.

## 5. What the plunge needs

### Forbidden or missing today

| What | Where | In the yard? |
|---|---|---|
| Drawn drops tip at most 26° below the slope | `gen/track/planner.rs:3255` | Does not matter; the lap names its pieces |
| Lift-off is refused outside airtime pieces (under 20 % of weight) | `planner.rs:259`, `:2366` | Not checked |
| An airtime piece must land on straight, unbanked track in the piece | `planner.rs`, `evaluate_full`; SPEC.md:167 | Not checked |
| Planned speed at most 32 m/s | `planner.rs:257` | Not checked |
| The lip and foot of `Piece::Drop` have one common length | `gen/track/piece.rs`, `Drop` | **Matters** |
| `Drop` and `Grade` bend at one steady rate | `piece.rs` | **Matters** |
| No limit on pitch as such | None found in turtle, sim or carving | Free |

The game's planner needs all of the first four changed when plunges go into the mine; the yard needs none of them.

### The lip

A cart speeds up over the lip, so a steady bend is right at the top and too sharp at the bottom. Worked out:

- `Drop` at 45 degrees with 30 m ramps, entered at 12 m/s: the weight falls below zero, so the cart lifts off. At 60 degrees more so.
- `Grade` as the lip, keeping 15 percent of the weight: 45 degrees from 12 m/s takes 76 m; 60 degrees cannot be done within 400 m.
- A lip that bends less as the speed grows does 45 degrees in 23 m and 60 degrees in 47 m.

So a new piece is needed, "plunge": a lip whose bend is laid from the predicted speed, a straight, and a foot, each with its own length. Table with 10 to 17 percent of the weight left at the lip and 3.5 g at the foot, ending on 3 degrees:

| Steepness | Speed at the lip | Lip / straight / foot | Falls | Speed leaving the foot | Level track to be back at 16 m/s |
|---|---|---|---|---|---|
| 32° | 12 m/s | 14 / 25 / 11 m | 21 m | 21.5 m/s | 105 m |
| 45° | 10 m/s | 17 / 12 / 15 m | 22 m | 21.3 m/s | 101 m |
| 45° | 12 m/s | 23 / 12 / 18 m | 25 m | 23.2 m/s | 132 m |
| 60° | 10 m/s | 35 / 6 / 30 m | 42 m | 27.3 m/s | 192 m |
| 60° | 12 m/s | 47 / 6 / 37 m | 53 m | 30.2 m/s | 230 m |

A cart 10 percent faster than planned keeps 3 to 5 percent of its weight, so it just stays on. One faster than that flies, which the sim can do.

### The slow run-up

The yard's own −3 degrees gives 12.6 m/s. From there, 80 m at 1 degree gives 10.6 m/s and 160 m gives 9.1 (worked out). From 18.8 m/s, 160 m at 1 degree gives 13.0. So for 45 degrees the yard's slope is enough; for 60 degrees add about 120 m at 1 degree.

### Supports and looks on a steep track

- Every support is built square to the track, not plumb: `level_basis` (`gen/density.rs:316`) and all of `gen/supports.rs`. On a 60 degree plunge the legs lean 60 degrees from upright.
- Trestle height is limited to 16 m (`supports.rs:160`), measured along the track's own up.
- Pieces over 8 degrees are timbered whole (`density.rs:154`, `:186`), so a plunge is on cribs and stringers in rock. That should hold (guessed); nothing steeper than about 21 degrees has been looked at.
- Lay the first plunges in plain tunnel. A plunge through a hollow needs legs that stand plumb, which belongs with the supports work.
- Not seen at 45 to 60 degrees: the camera's arm at the lip and the foot, the ties and cribs, the facets of the tunnel.

## Not known

- How any of this feels. The wrong-way limit is known only as "between 12 and 28 degrees at 20 m/s", in the easy mode.
- Whether a timber bed at a switch is drawn well on a steep grade or bank.
- Whether three tunnels 3 m apart make a good opening.
