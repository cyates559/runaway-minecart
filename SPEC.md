# Minecart — Game Spec

An endless, procedural, physics-driven minecart run through a strange, never-ending mine. You lean left and right to take switches, ride on two wheels over broken rails, duck past obstacles, and keep from tipping over in curves. Score comes from distance plus the gem veins you pass. Everything is low-poly and flat-shaded, with no textures.

Engine: **Rust + Bevy** with **Avian 3D** for free rigid bodies. Targets: **macOS, Windows, Linux**, keyboard plus **gamepad**.

**Version pin:** at project start, pin the newest Bevy release that **Avian**, **leafwing-input-manager** and **bevy_egui / bevy-inspector-egui** all support on crates.io (these crates lag Bevy releases). `impl-r1` checks and records the chosen versions in `notes/rounds/R1.md`. Upgrade only between rounds, never inside one. Since 2026-12-30 Bevy's graphics library, `wgpu`, comes from our public fork (the root `Cargo.toml` says why and how to drop it), so an upgrade of Bevy has that to see to as well.

**Which mine the game is (user, 2026-12-30: "make the new mine the one players get"):** started plain, the program rides the endless mine that crews dug (`minecart_gen::mine`, `plugins/endless.rs`; its story is in `notes/PLAN.md` and `notes/rounds/`). The first mine, which sections 5 to 8 describe, was the game up to v0.5.0 and could be started until v0.6.0; its code is out since 2026-12-30 (`purge`; it is in git at `9cf27e6a`). What those sections say of the planner that chose pieces, of safe, rich, fast and trap branches, of sky cuts and of seeded halls is how it was. What is left of it lays the test yard's laps, with its rock and its way to draw a track. The new one need not have what the old one had (user, same day): no beams, open sky, climbs or runaway cart.

**Coordinates:** Bevy's default right-handed frame, +Y up, units in meters. Cart speeds are expected in the 5–30 m/s range.

---

## 1. Design pillars

1. **Physics decides.** Tipping, two-wheeling, falling through a gap and stalling all come out of one small simulation. There are no scripted fail checks. If the player crashes, they should be able to see why.
2. **One input, many uses.** Left/right lean is the core verb: it picks switches, balances curves, lifts wheels and dodges obstacles. Brake is the only other control.
3. **Never the same mine twice.** Track, terrain, biomes, hazards and gems are all generated from a seed. The mine doesn't need to make geological sense ("infinity mine").
4. **Fair, then hard.** Every hazard must be readable in time. Difficulty comes from less reaction time and fewer safe choices, never from things the player couldn't see.
5. **Pretty without textures.** Faceted geometry, smooth flat colors, strong lighting, fog and glow.

---

## 2. Core loop

1. Pick a seed (random or entered) and the run starts at the top of a shaft.
2. Gravity pulls the cart along the track. The player leans and brakes.
3. Distance and gems add up to the score. Intensity comes in biome waves and rises over the whole run.
4. A crash (tip-over, obstacle hit, falling through a gap, missed jump, or being hit by a runaway cart) triggers a **slow-mo ragdoll**, then a **score card** with *Retry seed* / *New seed*. The score names the mode the ride counts as: the **easiest** one ridden in, for however short a time (user, 2026-12-29); saved scores go by it too.
5. High scores are saved per seed.

---

## 3. Controls

| Action | Keyboard | Gamepad |
|---|---|---|
| Lean (analog axis `u ∈ [-1, 1]`) | A/D or ←/→ (ramped) | Left stick X (proportional); D-pad ←/→ (ramped like the keys) |
| Brake (analog `β ∈ [0, 1]`) | S / ↓ / Space | Left trigger (racing convention; the right trigger is reserved for a gas-like input such as the §17 pump) |
| Pause / resume (Esc on the score card = quick retry) | Esc | Start (B also backs out of the pause screen) |
| Menus (score card, pause; R4): move focus / select | ↑ ↓ / Enter | D-pad or left stick / A |
| Same ride again, new ride (R4; the pad's since 2026-12-29): on the pause screen and the score card; the first also during a crash; neither while riding | R, N (Q quits) | Y, X |
| Roll mode easy/hard (user, 2026-12-29: in the menus only; remembered for the next start; on hard a red plate HARD stands over the player HUD's speed, and as an outline with "counts as easy" once the ride was on easy) | the **Balance** row of the pause window and of the score card, where it is for the next ride | the same |
| Score card: the **Seed** row (user, after R6): pick a seed in-game | ←/→ step it, digits type it, Enter restarts with it | D-pad / left stick ←/→ step it; A opens its digits (user, 2026-12-29): ←/→ pick one, ↑/↓ change it, X erases (held: one after another), A or Y rides it, B back |
| The pause screen, a desktop with windows (2026-12-25; `notes/rounds/menus-xp.md`) | arrows / Enter, Esc back, T tools, W next window, I J K L push the window | D-pad or left stick / A, B back, LB tools, RB next window, right stick pushes, Y same ride, X new ride |
| Its **seed line**: ◀ number ▶ Digits... Ride | ←/→ from button to button, Enter (held on an arrow: counts on); digits type it | the same with the stick and A |
| **Flag a moment** for the tester notes (dev; user, after R6; R10 fix: Enter / Esc / Start save and resume with the camera put back; 2026-12-25: the camera flies under the box and saving takes a picture from where it stopped): freeze, screenshot, fly, note box | F8 | Back / View |
| Look round the cart (springs back) | I J K L | Right stick |
| **Zoom** (2026-12-25; remembered for the next ride) | U nearer, O farther; mouse wheel | D-pad ↑ nearer, ↓ farther |

- **Every control that affects the cart has a gamepad binding** (user, 2026-12-04). Dev tools (F1 swaps the player HUD, the distance at the bottom left and the speed at the bottom right so the track stays clear, for the dev HUD, the full readout, remembered on disk, user 2026-12-16; F2 panel, F3 gizmos, F12 screenshot) are keyboard only, the display mode (window / fullscreen windowed / exclusive fullscreen, user 2026-12-16) is F11 on the keyboard and the pause menu's Display row on the pad, remembered on disk, `--fullscreen` / `--window` for one run (a remembered exclusive fullscreen begins as fullscreen windowed and becomes the real one two seconds later, while the mine is dug: at the start no monitor is known yet, `plugins/display.rs`), and how large the ride is drawn (user 2026-12-30) is a slider in Display Properties, 50 to 100 % of the screen, stretched over it under menus and HUD that stay sharp, remembered on disk, `--draw-at` for one run (`plugins/draw_size.rs`); except the tester-notes flag (F8 **and** the pad's Back button, by the user's request: a play-test on the pad must be able to flag a moment without reaching for the keyboard).
- **Pad mappings:** gilrs' SDL database misses some pads (the user's Xbox 360 on macOS had Start on D-pad up and no right trigger). `cargo run --example padmap` is a wizard that writes an SDL mapping line for the connected pad to `assets/gamepad_mappings.txt`; the game loads that file into `SDL_GAMECONTROLLERCONFIG` at startup. The HUD shows the pad name and the last raw button for diagnosing the rest. R17 ships the file next to the executable.

- Use `leafwing-input-manager` for bindings.
- Keyboard lean ramps toward ±1 at `lean_ramp_rate` and drifts back to 0 when released, so it feels analog.
- Input sets a **target weight shift**, not an angle. The weight shift has momentum (see 4.3).

---

## 4. Cart physics

### 4.1 Two modes

| Mode | When | Who simulates |
|---|---|---|
| **OnRail** | Wheels on track (4 or 2 wheels) | Custom 1-D + roll sim in `FixedUpdate` at 120 Hz |
| **Airborne** | Crest lift-off or a full gap | Custom ballistic integration with roll; reattaches on a valid landing |
| **Derailed** | Any failure | Avian rigid bodies (cart body + detached wheels + debris) |

The custom sim is deterministic and cheap, and it is easy to tune. Avian is only used once things go wrong.

### 4.2 Track frame

Each track sample stores the position `p`, tangent `t`, up `n_up` (which includes the designed bank), right `r = t × n_up` (with Bevy's frame this is +X when `t` points down −Z, so `r` is the cart's right), curvature vector `κ`, and arc length `s`.

**Specific force** (what the cart "feels" in its own frame):

```
a        = (dv/dt) t + v² κ                 // track acceleration
f        = g_vec − a                        // specific force
f_t = f·t,   f_r = f·r,   f_u = f·n_up
```

- If `f_u ≥ 0` (nothing pressing the cart into the track), the cart lifts off and goes **Airborne**. Hitting a crest too fast produces airtime naturally.

### 4.3 Roll: a 2-D rigid body in the cross-section

The cart's cross-section is a rigid body that pivots on whichever rail it is resting on. All quantities are **per unit mass** (`m = 1`).

- Gauge half-width `b`, center-of-mass height `h` above the rail plane, roll radius of gyration about the center of mass `r_g`, and a lateral **weight shift** `y` that the player controls. **`y_max > b`**, so a full lean puts the center of mass outside the rail (think of a rider hanging off the side). Without that, two-wheeling on a straight is impossible.
- Roll state is `(pivot, φ)` with `pivot ∈ {Both, Left, Right}`. `φ = 0` with `pivot = Both` means all four wheels are down. `φ > 0` means the left wheels are lifted (pivoting on the right rail), and `φ < 0` is the mirror case. Pick the rotation sign in code so this convention holds.
- Weight shift dynamics are a spring-damper toward the target: `ÿ = k_w (u·y_max − y) − c_w ẏ`. This gives inertia and overshoot.
- **On four wheels:** the effective-gravity line through the center of mass meets the rail plane at `x_eff = y − h · f_r / f_u` (`f_u < 0` here). While `|x_eff| ≤ b` the cart stays flat and the rails carry the unbalanced moment `M_unbalanced = x_eff · |f_u|` (used for scrub, 4.4). When `x_eff > b` the right rail becomes the pivot and the left wheels lift (`φ̇ > 0`); mirror for `x_eff < −b`.
- **On two wheels:** the pivot is the contact rail at `(p, 0)`, `p = ±b`. The center of mass sits at `c(φ) = R(φ)·(y − p, h)` relative to the pivot, and
  `φ̈ = ( cross2(c(φ), (f_r, f_u)) − c_roll φ̇ + τ_assist ) / (r_g² + |c|²)`.
  `τ_assist = −k_assist · (φ − φ_balance)` is an optional balance assist (default off) for the case where the raw inverted pendulum is too twitchy. `M_unbalanced = 0` on two wheels.
- Two-wheeling is an **unstable balance**, like holding a wheelie: the player holds it by modulating `y` around the point where the center of mass sits over the pivot along the effective-gravity direction. **Balance condition** (`c(φ) ∥ −(f_r, f_u)`), written for the right rail as pivot (mirror for the left): on a straight `y_bal(φ) = b − h·tan φ`. The lean that *starts* the lift (`y > b`) is therefore more than the lean that *holds* it, a steeper angle is held with less lean, and every angle up to `φ_fail` is holdable (at 45°, `y_bal ≈ b − h ≈ −0.1 m`). In a curve let `θ = atan(|f_r| / |f_u|)` be the tilt of the effective gravity. Lifting the **inner** wheels (pivot on the outer rail, the natural tip direction) needs `y_bal = b − h·tan(φ + θ)`: less lean, and the largest holdable angle is `atan((b + y_max)/h) − θ` (≈ 62° − θ). Lifting the **outer** wheels (pivot on the inner rail) needs `y_bal = b − h·tan(φ − θ)`: an inward lean that grows with `θ`; the lift cannot even be started once `b + h·tan θ > y_max` (θ ≳ 15°). The planner uses `y_bal` to decide which two-wheel poses a hazard may demand (7.2). Tune `r_g`, `c_roll`, `k_w`/`c_w` and `k_assist` until this is holdable and fun. That is R2's whole job (see §18).
- **Roll mode (structure decided 2026-12-04, numbers provisional).** After playing R2 the user kept **two modes**: **`Kinematic` is the easy mode** and **`Physical` (this raw balance) is the hard mode**; `Assisted` was "too muted" and stays in the code as a dev experiment only. The constants behind both modes are **provisional until R8**, when generated track and the fairness bot exist; they are tuned in play via the F2 panel and its *Copy tuning* snapshot (`notes/tuning/`). The planner (R3+) must plan survivability against `Physical`, so `Kinematic` is strictly more forgiving. Everything else in this section (the pivot/rail constraints, one-sided gaps, tip-over at `φ_fail`, the balance formulas the planner uses) holds in every mode; in kinematic mode the planner's holdability tests become trivially true and the hazard poses are limited by `φ_fail` and the lean mapping instead. As built in R2 (`minecart_sim`):
  - `Physical`: the equations above with `τ_assist = 0`.
  - `Assisted`: `τ_assist = −k_assist·(φ − φ_balance)` where `φ_balance` is the angle at which the centre of mass sits over the pivot for the *current* `y` (clamped to the pivot's side, so a lean past `b` still lifts). With `k_assist` below the pendulum's own stiffness (≈ `g·h` ≈ 5.4 at small angles with the §16 values) it only slows the fall-over; above it the pose becomes stable. Default 5.
  - `Kinematic`: `φ_target = kin_phi_max · (|x_eff| − kin_deadband) / (y_max − kin_deadband)` on the side of `x_eff` (zero inside the deadband), followed with a first-order lag `kin_rate`. On a straight `x_eff = y`, so this is "lean drives `φ`"; in a curve `x_eff` carries the effective-gravity tilt, so the roll still grows with speed and the cart still tips (at `φ_target > φ_fail`, i.e. `|x_eff| > b_kin_fail ≈ 0.675 m`) in a curve taken too fast, just ≈ 10° later than the physical cart. Wheels that have dropped into a gap (`φ` on the wrong side of the pivot) always follow the physical equations, so one-sided gaps keep their outcomes. Defaults: 30°, 0.15 m, 8 /s.
- **Torque sign.** `φ > 0` lifts the left wheels, which is a *clockwise* rotation seen from behind (+x right, +y up), the opposite of the usual rotation matrix. In code the two-wheel torque is `c_y·f_r − c_x·f_u` (the negative of the `cross2` written above) so that `y > b` on a straight gives `φ̇ > 0`; `minecart_sim` has a test for exactly that.
- **Rails are one-sided constraints.** Each rail stops that side from dropping below the rail plane. When `φ` crosses 0 and the rail on the descending side is present, that side lands with low restitution `e_land` (this triggers a clatter SFX and camera shake) and the state returns to `pivot = Both`. If that rail is **missing** (one-sided gap, 7.2) the cart keeps rotating about the other rail and the wheels drop into the gap. When the rail resumes, the wheels **catch** it if they are less than `rail_catch` (≈ flange height) below the rail top; otherwise they hit the rail end and the cart derails.
- **Tip-over:** fails when `|φ| > φ_fail` (≈ 45°, tunable). Past the balance point gravity carries the cart over, so this fail emerges naturally.

Leaning into a curve moves `y` toward the inside, which balances the moment from `f_r`. Under-banked curves taken fast need an inward lean. Over-banked curves taken slow need an outward lean. Nothing here is a special case. With the starting values in §16 the inside wheels lift at a lateral acceleration of about `(b − y)/h · g`: ≈ 0.8 g with no lean, ≈ 1.9 g with a full inward lean, and a full outward lean lifts them even on a straight.

### 4.4 Along-track speed

Per unit mass, with normal load `N = |f_u|` (zero when airborne):

```
dv/dt = g_vec · t                            // gravity along the track
      − c_rr · N · k_2w · sign(v)            // rolling resistance; k_2w < 1 on two wheels, 1 on four
      − c_scrub · |M_unbalanced| · sign(v)   // four wheels: flange/wheel-load scrub from the unbalanced roll moment (4.3)
      − c_tilt · N · sign(v)                 // two wheels instead: the tilted pair grinds its flanges along the rail
      − c_drag · v|v|                        // air drag
      − μ_brake · β · N · sign(v)            // brake shoe, β = brake input
```

- The three friction terms are multiplied by `friction_scale(d)` (5.3). Friction never reverses `v` within a step (clamp to zero, to avoid chatter around a stall).
- **Leaning correctly in a curve → less scrub → faster.** Leaning wrong, or leaning on a straight, → slower. This is how leaning affects speed.
- Riding on two wheels reduces rolling resistance (`k_2w`) but adds flange scrub (`c_tilt`). With the §16 defaults (`c_tilt = c_rr · (1 − k_2w)`) the two cancel exactly: two-wheeling is as fast as a balanced four-wheel cart, never faster. It still avoids the moment scrub of a mis-leaned cart, so leaning right stays the fast line (user, 2026-12-12; R2 had two wheels faster as risk/reward).
- Braking has no effect while airborne, because there is no normal load.
- `v` may go negative, which means the cart rolls backward (see 7.6).

### 4.5 Airborne

- **Entering:** when `f_u ≥ 0` (crest), or when the track has no rails at the cart's `s` (full gap). The cart leaves with its track velocity.
- Point-mass ballistic motion plus free roll, with `ω` carried over. The weight shift keeps working so the player can fix `φ` before landing: in the air the lean applies a roll torque `k_air · u` (no rail to pivot on, damped by `c_roll`; in `Kinematic` mode `φ` simply follows the lean, **capped at `kin_air_phi_max` < `φ_land`** so a held lean in the easy mode lands on one rail rather than crashing; user decision, R4). The body also keeps the pitch rate it had at lift-off (angular momentum), so a cart that leaves a crest noses down a little as it flies. *(As built in R3; `k_air` is a §16 tunable.)*
- **Landing:** while airborne the cart's `s` keeps advancing along its branch by the along-track component of its velocity. It reattaches when its height above the track at that `s` drops to ≤ 0 with a downward relative velocity, provided **rails exist at that `s`**, it is within `land_tol` of the rails and `|φ| < φ_land`. Normal velocity is lost, tangential velocity is kept, and the impact is reported to SFX and camera. A roll under ≈ 3° lands flat on four wheels; a larger one lands on the low side's rail and the §4.3 pendulum takes over (the wheels clatter down, or the cart tips if the player keeps leaning). If it misses (beside or below the rails by more than `land_tol`, or too much roll) it goes to **Derailed**. A flying cart never re-enters Airborne in the same step it landed (small hysteresis on `f_u`).
- **Running off the end of the rails** (a `DeadEnd` node, 5.4) goes straight to **Derailed** with the current velocity; Avian does the falling. There is no track continuation to land on, so no landing test is needed. *(As built in R6: `RanOffEnd`; a cart that comes down inside a full gap, below the rail plane by more than `land_tol`, derails with `MissedGap`.)*

### 4.6 Derailed (Avian)

- Spawn a `RigidBody::Dynamic` cart with the current linear and angular velocity. Wheels detach as separate bodies, plus a small number of rock and timber debris pieces.
- Build trimesh colliders from terrain chunk meshes, but only for chunks within ~30 m of the crash point at the moment of the crash, plus capsule colliders for the nearby rails. Before the voxel world has colliders (rounds R1–R8 in §18) the ragdoll collides with the greybox tube, its floor and the rails instead. *As built in R9:* every meshed chunk the track from 30 m behind to 80 m ahead of the crash touches becomes a static trimesh (its flat-shaded positions, `CollisionMargin` 2 cm) alongside the rail capsules and tie boxes; the tube trimesh is spawned only when the terrain is off or a needed chunk is not up yet (a runtime fallback rather than a cargo feature, so a late chunk never drops the ragdoll through the floor). The dead end's closing-wall box is kept only with the tube; the rock plug closes it otherwise.
- Slow-mo with `Time<Virtual>` at 0.25× for ~1.5 s, then ease back (1 s), then show the score card once the tub has come to rest (never before 2.5 s, at 9 s at the latest). R during the show retries at once. (Built in R4; numbers in §16.)
- Pause (Esc / Start) is `Time<Virtual>::pause()`: the fixed loop (sim and Avian) stops; it also works during the ragdoll show.

---

## 5. Track generation

### 5.1 Representation: turtle integration

Tracks are generated by **integrating rate functions** (yaw rate, pitch rate, bank angle) over arc length, not by fitting splines:

- Each sample is `Δs = 0.25 m` apart. This guarantees arc-length parameterization and smooth curvature.
- Position is interpolated between samples with Hermite interpolation. Frames are interpolated with slerp.
- A track is a **graph**: `Segment { id, samples, features, start_node, end_node }`. Node types are `Continue`, `Switch(1→2)`, `Merge(2→1)`, `DeadEnd`.

### 5.2 Pieces

The planner chains pieces. Each piece sets rate functions with clothoid-style easing at both ends, so curvature is continuous:

- **Straight**, **Arc** (radius, angle), **S-bend**, **Helix** (descending spiral), **Drop** (steep pitch-down; a negative drop angle is a hump / climb), **Crest** (pitch up then down, airtime bait), **Banked sweeper** (banked into the turn, with a longer bank ease than the curvature ease), **Adverse-bank curve** (bank against the turn, forcing a lean), **Grade** (a straight that changes the base pitch; the planner uses it to steer the global descent bias of 5.3, added in R3).

Parameter ranges come from the current **biome** and **difficulty**.

### 5.3 Planner

The planner runs ahead of the cart to a **horizon** `H = max(250 m, 8 s · v_hi)`, measured from the end of the segment the cart is currently on (`v_hi` is the predicted speed at that segment's end). A segment is one piece; `Continue` nodes are the piece joins.

**When it runs:** only at **segment-entry events**. Whenever the cart enters a new segment (the first one at run start, every `Continue` node, and the chosen branch at a frog), the planner extends live leaves until every leaf reaches at least `H` past the current segment's end. It always extends the live leaf whose planned arc length from the run start is smallest (ties by `segment_id`); `DeadEnd` leaves (Trap branches) are never extended. Between those events nothing is planned. Segment entries are discrete and happen in the same order for the same choice sequence, so the plan state never depends on frame timing or on how far into a fixed step the cart crossed a frog. (A horizon measured continuously from the cart's position would make the amount planned before a choice, and therefore which pieces the discarded branch blocked, depend on sub-step timing, so the same seed and choices could give a different mine.)

- **Predicted speed** comes from energy conservation along the planned profile from the run start, with the §4.4 losses and no brake. It is a band: `v_lo` assumes four wheels and no lean (full rolling resistance plus the scrub of an un-leaned cart), `v_hi` assumes two wheels wherever the curve allows it and zero scrub. Reaction-time rules (7.1) use `v_hi`, the fastest a player can arrive; full-gap sizing (7.2) uses `v_lo`, the slowest an un-braked player can arrive.
- **Clearance:** a spatial hash of the samples of every kept segment (samples of discarded branch segments are removed from it). A piece is rejected if any of its samples comes within `clearance` (≈ 6 m) of an existing sample, unless it is an intentional crossover with vertical separation ≥ `clearance` (which gets a bridge or tunnel) or a merge. **Exemptions:** (i) samples less than `clearance_path_skip` (≈ 40 m) apart along the graph are not checked against each other; this covers a segment's own neighbours and consecutive pieces. (ii) Samples on the two branches of the same switch are not checked against each other while **both** are less than `clearance_path_skip` past the frog. (Path distance alone does not cover this case: two sibling samples 20 m past the frog are 40 m apart along the graph but only a metre or two apart in space.) Within these exemptions geometry is kept apart by the minimum arc radius `R_min` (≈ 8 m: any self-approach within `clearance` on an arc of that radius needs more than 40 m of path, so the hash sees it), by the helix rule below and by `switch_sep_len` (5.4), which is shorter than `clearance_path_skip` so the branches are already ≥ `clearance` apart when the check resumes.
- **Global descent bias:** average pitch is slightly negative and steepens with difficulty (`pitch_base(d)`, −3° → −7°; the planner inserts Grade pieces whenever the running pitch drifts more than a degree from it). Per-biome climbs are allowed, so stalling is possible. If tuning shows that a steeper gradient makes the game too hard, reduce friction over time instead (`friction_scale(d)`). The planner also keeps `v_hi` under `v_max_plan` (≈ 32 m/s) by preferring climbs when the plan gets fast, and caps generated banks at `bank_max` (40°) so a player who brakes into a banked curve is not tipped inward.
- **Speed floor:** a piece is rejected if the predicted `v_lo` anywhere along it would drop below `v_min_plan` (≈ 4 m/s). Climbs must fit inside that budget, so an un-braked cart that leans neutrally never stalls. Stalls therefore only come from braking or from the extra scrub of leaning the wrong way, never from the track alone (pillar 4).
- **Curve survivability:** the tip-over analogue of the speed floor. For a turning piece with curvature `κ` and signed bank `bank` (positive toward the inside of the turn), the tilt of the effective gravity in the track frame at speed `v` is `θ(v) = atan(v²κ / g) − bank`. The cart stays on four wheels with a full inward lean up to `|θ| = atan((b + y_max)/h)` (≈ 62°, §4.3). The planner computes the **survivable speed window** `{v : |θ(v)| ≤ θ_curve_max}` (`θ_curve_max` ≈ 50°, which leaves ~⅓ of the lean range as margin) and rejects the piece unless that window (a) contains `v_lo` (an un-braked player who leans correctly survives) and (b) overlaps `[v_brk, v_hi]`, where `v_brk` is the speed reached by braking fully (`β = 1`, §4.4 losses) from `v_hi` over the last `T_react(d)` seconds before the piece. So the fastest player can always brake into a survivable speed in the time the bend is visible. The bend itself is the tell, so the piece's start must also pass the line-of-sight rule (7.1). Without this rule the fairness bot (§14) would report "zero unfair deaths" while a perfect player tips over on a visible curve.
- **Airborne only on straights:** an airborne cart flies in a straight line, so it can only land within `land_tol` if the track under it is straight and unbanked. Crest and Drop pieces and full gaps (7.2) therefore have zero yaw rate and zero bank from lift-off to beyond the landing point, and turning pieces (Arc, S-bend, Helix, Banked sweeper, Adverse-bank curve) must keep `f_u ≤ −lift_margin·g` (≈ 0.2 g) at `v_hi`, so a cart never leaves the rails in a turn. A piece that violates either is rejected.
- **Determinism:** the planner is a pure function of `(seed, choice sequence)`. The only live input it has is the segment-entry events above (the predicted speed comes only from the plan), and every random draw is `hash(seed, segment_id, purpose)`. At a frog the order is fixed: record the choice, cut the unchosen branch to its stub and drop the rest of it (and every descendant segment) from the track graph and the clearance hash, then run the planner for the newly entered segment. The clearance hash keeps every kept sample for the whole run (a few MB per 100 km, so no pruning is needed).
- **Branch cap:** at most `max_open_switches` (2) unresolved switches ahead of the cart on any path, so at most 4 live leaves are planned at once. Consecutive switches are at least `switch_spacing_min` apart.
- **Escape probes and reservations (R5):** a candidate is also rejected (`DeadEnd`) when no probe from its end (a 45 m straight, or a 55° arc of radius 60 m either way) stays clear of the existing track, and the probe that passed is **reserved** in the clearance hash until that leaf extends again, so no other live branch can plan into it. Without this two live branches of nested switches could converge until one leaf had no legal continuation at all (the forced-piece counter, which must stay zero, caught it). For the first 180 m past a frog a branch's turns bend away from its sibling, so a tight branch never curls back into the other branch's stub.
- **Helix rule:** a helix of radius `R` must descend at least `clearance` per turn (`2πR·tan(pitch) ≥ clearance`). This is checked explicitly because a tight helix's consecutive turns can be closer than `clearance_path_skip` along the path, where the clearance hash does not look.

### 5.4 Switches and branches

- At a switch, the two branches start tangent to each other and separate laterally (one goes left, the other right). The **frog** is the point where the two rail pairs part; the choice is evaluated there. Over the next `switch_sep_len` (≈ 30 m) each branch yaws away from the other so that they are at least `clearance` apart by the end of it (≈ 3 m of lateral offset each, a gentle curve), and they keep diverging until the clearance check resumes at `clearance_path_skip` (5.3). **Neither branch is marked as the default.**
- **Switch shapes (user, 2026-12-12: "as much variety as possible"):** every switch offers a subset of the routes {left, straight, right}: a **wye** (left and right curve away from the trunk's heading), a **turnout** (straight through plus one diverging branch) or a **three-way** (straight plus a branch each side; only where no other switch is open ahead, so at most 6 live leaves). Every switch has a **default route**, readable from the track: the straight when there is one, a wye's drawn side. The default route's rails and wall lamps run through the frog unbroken; the other branch's rails peel off where there is room and its fork piece has no lamps.
- **Choice rule (rebuilt 2026-12-12, re-based on the stick in R6):** the lean signal is the lean **past the balance point**, read from the player's input: `L = (u·y_max − h·f_r/f_u) / y_max` on four wheels (where the effective-gravity line will meet the rail plane once the weight shift has followed the stick `u`: on a straight the stick itself, in a curve zero for a lean that exactly balances the curve) and the pivot side (±1) on two wheels (`minecart_sim::choice_signal`). Reading `u` instead of the weight shift `x_eff` removes the spring's ≈ 0.2 s lag, which made a lean held out of a curve read as a choice toward the inside and a late lean miss the lock (R6 play-test).
  - If `|L| > deadzone` toward a route the switch offers, the cart takes it (a turnout only diverges toward its diverging side; a three-way answers both leans).
  - Otherwise it takes the default route. *(The earlier seeded coin flip is gone: the user wants the default readable, not a gamble.)*
  - The same signal drives the **sparks** from the wheel flanges (§9), so sparks flying means the lean counts.
- **Branch kinds** are chosen by the planner, weighted by difficulty:
  - `Safe`: calm, few gems.
  - `Rich`: many gems, more hazards.
  - `Fast`: steep, tight.
  - `Trap`: dead end or collapsed track, ending in a crash.
- **At most one branch of a switch is a `Trap`**, so every switch has a survivable choice (the other branch may still be `Rich` or `Fast`). A Trap may be the default route (user, 2026-12-12: "yes, anywhere"); its tell (R6) is visible before the frog, so leaning away is always possible.
- Both branches are planned to the horizon (a `Trap` branch only to its dead end). After the choice, the unchosen branch is cut to a fixed **stub** of `stub_len` (≈ 60 m) past the frog that ends inside the rock (the tunnel narrows to a closed wall behind fog). The stub stays in the clearance hash; the rest is discarded. The fixed length keeps generation independent of where the player looked.
- For a `Trap` branch, the point where the player must act is the **frog**, so its tell has to satisfy the fairness rule (7.1) measured from the approach to the frog. The dead end sits `trap_len` (50–70 m since 2026-12-18, never under `fork_len − 10` = 50 m, where the two branches are 9 m apart; up to `fork_len` the fork piece itself is cut short and ends dead; 68–90 m in R6; the spec's 40–80 m predates the 60 m fork piece) past the frog, always beyond `switch_sep_len` so the rubble pile is clear of the other branch. **The tell starts at the frog, not at the dead end:** from the frog onward the Trap branch has broken and missing ties, bent or sagging rails and no wall lamps, and the rubble pile or buffer stop only closes it off. (Seen from `T_react·v_hi` ≈ 60–75 m before the frog, a pile 40 m past it on a branch yawing away at ~150 m radius is already ≈ 5 m lateral of the trunk, at the edge of a 3.5 m tube; at 60–80 m it is 12–20 m out and well behind the wall. A tell at the dead end alone would fail the line-of-sight check for almost every trap.) The fairness ray therefore targets the first metres of the branch past the frog. Reaching it means running off the broken end of the rails (§4.5) or, once obstacles exist (R7), hitting a buffer stop or center block.
- **Traps as built in R6:** a Trap is only drawn at a switch whose frog is in line of sight `T_react·v_hi` before it (`frog_visible`); other switches are placed regardless, without a Trap. No Trap goes on the inside of the curve the trunk arrives on: the lean that balanced that curve lags its easing by a fraction of a second (the weight-shift spring), so at the frog the lean past balance points briefly to the inside and must not read as choosing a Trap. The Trap's fork piece is followed by one tail piece (its clear escape probe, shortened) ending in a `DeadEnd` node at `frog + trap_len`; an unchosen Trap keeps its whole dead end (it is shorter than `stub_len`). The tell from the frog on: no wall lamps, a darker tunnel, ties missing or askew, sagging and kinked rails, loose rocks (dense in the first 30 m) and the rubble pile with a closing wall behind it. *Since the R10 review (user, 2026-12-18):* a Trap's rails never end in a hall or within 25 m of one; the drawn `trap_len` is tried, then 68 m, then 90 m, else the branch is drawn without a Trap.
- **Stable IDs:** `segment_id = hash(parent_id, branch_index)`. The same seed and the same choices always produce the same **track and terrain**. That is the determinism the game promises (§12); the simulation, scoring and effects do not need to be bit-reproducible.
- **As built in R5:** a diverging fork piece is an unbanked arc of `fork_radius` (120 m) and `fork_len` (60 m); a turnout's straight branch is a straight of the same length. The two branches are exempt from the clearance check against each other while both are within `switch_sep_len` (= `fork_len`, 60 m) of the frog, by which point they are ≥ `clearance` apart (13.5 m for a turnout, 27 m for a wye); tilt 41° at `v_max_plan` so a fork never needs braking. A leaf may fork once it is past `first_switch_s` (220 m), `switch_spacing_min` past its last frog and under the branch cap, with probability `switch_chance` (0.3) per extension; a switch is skipped (not forced) when either fork fails a check. A branch keeps its kind's parameter ranges for `branch_len` (200–350 m), then it is trunk again. Kind weights by difficulty: Safe 0.40 − 0.25·d, Rich 0.25 + 0.10·d, Fast 0.25 + 0.05·d, Trap 0.10 + 0.10·d (zero for the second branch when the first is a Trap). Safe draws with `0.6·d` (calmer, fewer adverse banks / helices / crests), Rich with `d + 0.25` (tighter, more adverse banks and crests), Fast and Trap with `d + 0.15` and a 2° steeper pitch target, more drops and helices, no climbs. The choice is evaluated within a few fixed steps of the **decision point** (≤ 0.5 m early at any speed) so the sim never steps past it unresolved; the camera looks at the midpoint of the branches until then. *R6 (user: "hard to know where the frog is, I always react too late"):* the decision point moved a few metres past the node, where the branches' rails were drawn parting, and the cart rode the branches' midpoint until then. *R9 play-test (user, 2026-12-15, grilled):* that window felt like the cart "averaging out between the routes" and hitching back, so **the lock is the switch node again, the moment the gauge starts to widen**, with no window: the lean is read within three fixed steps before it and **latched** (user, 2026-12-16: the most recent choice signal past the deadzone within the last 0.5 s decides, so a lean that made sparks and eased just before the node still counts; none in that window means the default), the cart follows the chosen route (or the default) from the node, and nothing is averaged (`Track::eval` past an unresolved node is the default route's frame). The switch is **drawn as a real turnout set to no route in particular**: both outer rails run through the node unbroken (the trunk's rails become the outer routes' outer rails, so the gauge visibly widens from the node); every inner rail, a rail with a sibling route on its side, starts with a cut face where it is `RAIL_SPLIT_SEP` 12 cm clear of that sibling, about 5 m on, the default route's included (user: "it isn't important for the player to be able to know the route"; a three-way's straight has two inner rails). Each inner rail also has a **frog void** (user, later that day): it stops with a cut face where it comes within the same 12 cm of the sibling's inner rail and starts again at their crossing (centrelines one gauge apart, ≈ 15 m past the node), so the two rails rejoin there as the frog's point; about 1 m long, aesthetic only. Spike plates follow the rails that exist: a timber carries a plate and two spikes under every rail of every route that crosses it and none where a rail is missing. The lamps (none on a non-default fork piece) and the HUD's `[default]` still tell the default for now. A static railway **switch stand** (post and round target plate) stands beside the points on the default route's left as a landmark; it is track furniture, not a game cue.

### 5.5 Phantom tracks (connectivity)

These are decorative tracks generated with the same piece generator, but they carry no simulation and no hazards:

- **Parallel runs** visible across caverns.
- **Crossovers** above or below on trestles, or in their own bored tunnels.
- **Merge-ins:** a phantom track joins the player's track from the side through a merge frog. The player can't reach it, because it comes from behind. It is generated by running the turtle **backwards** from the merge frog, so a merge-in is a switch in reverse and needs no bridge solver.

---

## 6. World: voxel terrain

### 6.1 Density field

`density(x) > 0` means solid. The field is built from:

```
density = base_solid
        − carve_tunnels(x)      // swept-capsule SDF around every track segment (radius per biome, varies along s)
        − carve_caverns(x)      // large noise-warped blobs placed by the planner for cavern biomes
        − carve_sky(x)          // opens the ceiling to the sky in sunlit sections
        + wall_noise(x)         // fbm roughness, kept clear of the track's clearance envelope
```

- The track's **clearance envelope** (the cart's cross-section swept over every roll angle up to `φ_fail` about either rail, plus margin: roughly ±1.1 m laterally and 1.3 m up with the §16 values) is guaranteed empty. Noise is clamped near it.
- Each chunk stores the list of segments that touch it. When a new segment is added (for example a branch extension or a crossover), the chunks it touches are marked dirty and remeshed.
- **Discarding never un-carves.** When the unchosen branch is cut to its stub (5.4), its rails, ties and hazards beyond the stub are removed, but the tunnel it carved stays in the density field, so no terrain visibly fills in after a choice. The stub's closing wall is an added rock plug at the stub end, not a reversal of the carve. Discarded segments therefore stay in the density field's carve list for the rest of the run even though they leave the track graph and the clearance hash; a chunk's contents must not depend on whether it was meshed before or after the choice (§14 chunk-hash determinism).

*As built in R9 (2026-12-14):* the rule above is kept for the stub's carve but **not for the cut beyond it**: the unchosen branch past the stub end is planned only to the horizon and is never in view when it is cut (the stub is the first `stub_len` of a 120 m-plus curve, the choice is made at the frog), so its pills are dropped (`TrackCarve::truncate_segment` / `discard_segment`) and the chunks they touched are remeshed where the cart can still reach them; what nobody can reach keeps its mesh as a sealed tunnel until it is freed. The plug is a box 3 m thick across the whole section 1 m past the stub end (`TrackCarve::add_plug`, `Plug::sd` taking precedence over the carve, the envelope excepted), added at the moment of choice. *Since 2026-12-18:* the plug yields where other track the cart can still reach has carved air (a canyon's sky had left one hanging), and where a tunnel runs beside another track's hall the two carves are joined with a 4 m smooth minimum (`MELT`), so no blade of rock is left between them. The field is incremental (`DensityField::empty` + `add_segment` / `add_plug`; `forget_before` drops the pills of segments a kilometre behind) and copy-on-write (`Arc::make_mut`) under the mesh tasks, so a chunk built from a given set of candidate pills and plugs (`ChunkField::candidate_key`) is the same whenever it is built (tested against a reverse-order field).

*As built in R8 (`minecart_gen::density`, 2026-12-13):* the carve is a **pill** every 0.5 m of every segment with the greybox tube's section (a circle of `tunnel_radius` 3.5 m about an axis 0.8 m above the rails, cut flat by a floor 1.2 m below them; biome radii wait for R11), a trench under a full gap (the R6 pit, `gap_pit_depth`), a pocket past a dead end closed by the last pill's hemisphere (the rock plug), and 10 m of tunnel behind the start. Roughness is a 3-octave gradient-noise fbm (`noise.rs`), 0.35 m on walls and ceiling and 0.05 m on the floor so the dressing sits on it, faded out within 0.6 m of the clearance envelope (±1.1 m, −0.3 … 1.3 m), which is forced to air besides. Trap branches tint their rock. The whole field is a function of world position, seed and the carve list, so a chunk hashes the same whenever it is built (tested). *2026-12-16 (user: "the crest causes the cart to clip through the ceiling"):* over an airtime piece the pills **rise with the tallest predicted flight** (`SegmentInfo::flight_top`, the `v_hi` × 1.1 check, replayed by `simulate_flight_path`): the section's centre rises by half the flight height above the rails and its radius grows by half, so the ceiling follows the flight and the floor, the local coordinates and the envelope stay on the rails; the tub keeps its on-rail headroom in the air (tested on the tallest flight in twelve seeds, about 2 m).

*As built by the R10 fix pane (2026-12-17):* **timbered stretches are carved at 3.75 m** (`SpaceParams::timber_radius`, eased in over `timber_ramp` 10 m by `SpaceLayout::timber_blend`, never inside an open span), so the set's cap at 3.45 m stays inside the rock's roughness and the chase camera never clips it (user: "the camera is clipping through the timber"). **The floor drops 0.35 m under every grade over 4° and bank over 12°** (`density::timber_carry`, eased over 1.5°; `TIMBER_FLOOR_DROP`), where the track rides on stringers and cribs instead of the bed (§6.3). **A sky cut is a canyon in a plateau at the wall height:** every 24 m one lid pill (`CarveSample::top`, `LID_SPACING`) makes the field air above the rim across a box wider and longer than any chunk the cut lists, so the last meshed chunks close the rim instead of ending in the open edge of the last listed chunk (user, note 6 of 2026-12-17: "floating blocks"); the lid pill is filed under its plateau box, its reach sphere covers it, and its listing box reaches the rolling plateau surface (tested: `a_sky_cut_has_a_rim`).

*As built by R10 fix pane 2 (2026-12-17 night, item 16, `minecart_gen::halls`):* **a hall is a fixed volume in the world.** The first track planned through a cavern span places it (slices every 2 m along its rails, carried on by the first-planned child of each owner segment); any other track whose rails are in the hall's air with the tunnel section to spare and at least 2 m over its floor makes no pills there (the hall carves the space), a track under the floor, over the crown or in the walls stays a plain tunnel, and only a track entering the span 12 m or more from every hall of it places another. Plan order decides, so the streamed field equals a replay of the same plan. A point in the clearance envelope of any live pill other than the nearest is air (a stub's plug still wins). A stub cut short inside a hall gets no plug. The open-span clear zone (item 17): no rock within 3 m beside the track or 3 m over it in halls and sky cuts; the bed's clear zone floor is an exact plane 0.74 m under the rails out to 2.25 m (Part A5).

### 6.2 Meshing: marching tetrahedra, flat-shaded

- **Chunks:** 32³ cells with `cell_size ≈ 0.75–1.0 m` (tunable). Large facets are the look.
- Each cube is split into 6 tetrahedra (Freudenthal/Kuhn split), so there is no cubic grain.
- **Flat shading:** vertices are not shared, and each triangle has its own face normal.
- **Per-triangle color:** `palette(biome, material, strata(y)) + small hash(face_centroid) jitter`. Optionally darken by a cheap AO estimate (density sampled a short distance along the normal), baked into vertex color.
- Material: `StandardMaterial` using vertex colors, high roughness, no textures.
- Meshing runs on `AsyncComputeTaskPool`, with a per-frame budget for uploading results.
- **Streaming:** only chunks inside the track corridor (and inside cavern bounds) are generated. Everything else is never visible, so it is never generated. Chunks are freed once they are well behind the cart.

*As built in R8 (`minecart_gen::mesh`, `plugins/terrain.rs`):* 32³ cells of 0.8 m, the six Kuhn tetrahedra per cube, grid points addressed by global integer indices so neighbouring chunks share their face vertices bitwise (no cracks); per-face colour = strata bands by height with a per-band tint + floor dirt where the face points up + a hash jitter, darkened by a seven-probe ambient-occlusion estimate from the density; `ChunkMesh::hash` is the §14 chunk hash. Chunks are meshed on `AsyncComputeTaskPool` (24 in flight) and uploaded 3 per frame / 3 ms. R8 is **static**: the planner is extended 800 m at run start (`Planner::extend_to`, which produces the same segments the horizon rule would), everything it produced is meshed once, chunks near an open leaf end are left for the continuation, and a chunk a later segment touches is dropped (the tube shows there). The greybox tube hides chunk by chunk once its rock is up (F6 shows it); its colliders stay until R9.

*As built in R9 (`plugins/terrain.rs` rewritten, `mesh::sample_grid`):* **streaming.** Every fixed step the planner is kept extended `plan_ahead` (400 m) past the cart (`Planner::extend_ahead`: `extend_to` capped at the first open frog's horizon goal, so the mine is the one the horizon rule produces; tested), every new segment is added to the field and the chunks its pills touch get a record (`(segment, s_min, s_max, live)` per touch). A chunk is meshed when some live touch is reachable: on the trunk, or within `branch_lead` (200 m) past an unresolved frog, in the order of the arc length the cart will reach it (`priority = min s_min`); chunks within 60 m of an open leaf wait for the continuation (R8's `chunk_is_settled`). A chunk a later segment or plug reaches is **remeshed in place** (dirty; its old mesh stays up until the new one lands). Chunks are freed once every touch is `free_behind` (120 m) behind; the greybox tube hides chunk by chunk as before and stands in wherever a chunk is late. **Coarse-first sampling** (`sample_grid`): the 32³ block is classified by the carve's pill distances (`classify_among`: every pill farther than the block's half-diagonal plus the roughness slack → solid, every point inside the carve by more than that → air, a plug nearby → mixed) and split 32 → 16 → 8 → 4 cells; only mixed 4-cell blocks sample the field, so ≈ 7 % of the grid points cost a density call (3 seeds, tested equal to sampling everything). The ambient-occlusion probes read the chunk's own grid (`Field::shade_probed`) instead of seven more density calls per face. A lattice chunk meshes in **≈ 5.4 ms** (release and the play build, `minecart_gen` at opt-level 3) with 3,500 density calls, down from 16.7 ms and 36,000. A content-addressed cache (chunk, candidate key) of 150 meshes makes Retry on the same seed upload without meshing. Chunks past `cull_beyond` (210 m; the fog is 95 % at 180) from the camera are not drawn (`VisibilityRange`). The **budget** (`TerrainBudget`: 500 k live triangles, the nearest needed-but-unmeshed chunk ≥ 150 m ahead, ≤ 50 ms per chunk on its worker thread, ≤ 4 ms of uploads per frame) is checked every frame and a breach is logged once per fps window and shown on F2; the fps-window line carries the live chunk and triangle counts, how far ahead the rock is solid, the window's meshing and upload times and the worst of each.

*R10 fix pane (2026-12-17), streaming:* a chunk waiting on an open leaf within 60 m of it (`chunk_is_settled`) is meshed anyway once its need is within the frontier budget (150 m) of the cart, and remeshed if the leaf grows into it: the far wall of a hall sat near the end of a branch the planner had not grown past an undecided switch and was held until the cart had passed it (the user's note 6: "some issue with rendering the end of the cavern"; the log showed nothing waiting, 28 held, solid 0 m ahead). The fps line splits "held" (behind an undecided switch) from "unsettled" (near a leaf).

### 6.3 Track dressing

- **Rails:** a low-poly profile extruded along the samples, with gaps cut where features remove a rail.
- **Ties:** instanced meshes every ~0.6 m, with slight jitter and occasional missing or broken ties as visual tells.
- **Supports:** where the track is above the floor, the density is sampled downward and trestle posts are placed. In caverns these become full trestle bridges. In timbered biomes, timber frames are placed every ~4 m.
- **Wall lamps:** sparse point lights mounted on timber frames.

*As built by the R10 fix pane (2026-12-17; the user's two 2026-12-17 play-tests, DECISIONS):* **the bed always tilts with the rails**, and **(since 2026-12-18 the grade limit is 8°, and a piece touching or within 20 m of a hall is timbered whole)** **timber carries the track on every grade over 4° and bank over 12°** (`timber_carry`; the user: "replace more and more of the ballast with timber"): the bed fades out there and two stringers under the rails ride on cribs every 2.4 m (`timber::crib_under`: a shim cut to the stringer's tilt over level courses of 0.2 m stock, alternating along and across, down to the ground the field finds and 0.3 m past), about 0.4 m over the dropped floor. Where the bed stays its **shoulders run 1:2.5** (about 2.6 m out) into the dirt, the top unchanged ("wider only"). **The trestle** has its posts 1.2 m out at the cap with 12 cm/m batter and a 2.7 m cap, the lamp posts standing on the cap's ends with the housing built in the same banked frame (the housing had been level and floated off the post on a bank). **Sets** are hewn timber (`FlatMesh::hewn_beam`: edge rows every 0.8 m sunk 7 cm, the ties' palette) with girts post to post and cap-to-post knee braces, the blocking wedge gone, and none within 5 m of a sibling tunnel past a fork. **Floor-sitting rocks and props stand on the probed ground** (`ballast::ground_at`; `Rock::grounded`; the rock-spur and buffer-stop boxes), for the drawer and the crash colliders alike, so none floats over a dip of the lattice. **Every beam** (ties, stringers, cribs, bents, sets, lamp posts) is drawn as hewn timber.

*R10 fix pane 2 (item 16):* the dressing (the bed's cut, the trestle and its lamps, the ground's fallback) asks the world halls per segment (`halls::Opens`): a track inside another's hall gets the trestle and the hall lamps, a track near a hall but not in it keeps the tunnel's bed and wall lamps; a hall placed later rebuilds the built track it changes.

### 6.4 Floating origin

Runs are endless and keep going deeper, so f32 precision would eventually break down.

- Generation uses **f64 world coordinates** (or i64 chunk coordinates plus an f32 offset).
- When the cart is more than 1 km from the render origin, all entities are rebased. A `WorldOffset` resource keeps the mapping to generation coordinates. Rebasing happens only while **OnRail**, never during Airborne or Derailed (Avian bodies must not be teleported).

*As built in R9 (`plugins/world.rs`):* `rebase_origin` runs in `FixedUpdate` after the cart step and before the derail step, only `OnRail` with no crash live; once the cart's track point is `rebase_at` (1 km; `--rebase-at`) from the origin, the origin moves to that point rounded to whole metres and every entity with the `Rebase` marker (segment roots, terrain chunks, the camera) has the same exact vector subtracted from its translation; the camera's smoothed look target and the spark particles shift with it. Segment roots are **anchored**: every mesh of a segment is built relative to its first sample and the root carries the render offset, so a track chunk built after a rebase lines up with one built before. The cart, the runaway's drawn cart and the gizmos recompute from f64 every frame and need no marker; the ragdoll never sees a rebase. A restart puts the origin back at zero. Smoke-tested at 300 m (three rebases in 90 s, nothing visible).

---

## 7. Hazards

### 7.1 Fairness rule (enforced by the planner)

Each hazard has a **tell**: a visible cue such as a missing rail, a buffer stop, rubble, a beam silhouette, or a broken-tie pattern. The planner only places a hazard if its tell is within the line of sight for at least `T_react(d)` seconds at the predicted speed before the point where the player must act.

- `T_react` goes from **3.0 s down to 1.2 s** as difficulty rises.
- Line of sight is checked with a coarse ray against the planned density, plus a track-curvature check.
- *As built in R6:* every hazard record (`Hazard` on its segment) stores where its tell was verified in sight (`see_from_s`), `T_react(d)` and the predicted `v_hi` at the action point; the greybox line of sight is the tube ray of R3 from the chase camera's eye, with the candidate's own samples added to the path. Hazards start at `first_hazard_s` (300 m) and are spaced `hazard_spacing(d)` (200 → 90 m) apart along a path, never on a Trap branch, never within 70 m past a frog, and a frog comes no sooner than 40 m after a hazard's end. The tell distance is capped at `tell_max_dist` (150 m, the grey fog).
- **Fog counts.** A tell is in line of sight only while the fog transmittance at its distance is at least `fog_vis_min` (0.5). The planner uses the current fog's `vis_range` (the distance where transmittance falls to `fog_vis_min`) as a hard cap on the tell distance, so fog that is set to hide the planning horizon (≥ 250 m) must still leave `T_react·v_hi` (≈ 60–90 m) plus the hazard's own length clear. This constrains R1's grey fog and every biome's fog density in R11.

### 7.2 Catalog

| Hazard | Mechanic (physics, not scripts) | Avoid by |
|---|---|---|
| **Tight curve** | Large `f_r` produces a tipping moment. The planner only places curves whose survivable speed window contains `v_lo` and is reachable from `v_hi` by braking over `T_react` (curve survivability, 5.3) | Brake and/or lean inward |
| **Adverse bank** | Bank against the turn (adds to `θ`, so the same survivability window applies) | Lean harder inward |
| **One-sided gap** | One rail is removed over `[s0, s1]`, so that side's constraint is gone. If those wheels are down, the cart rolls into the gap. Length `gap_len` grows with difficulty. The planner removes a rail only where lifting the wheels on that side passes the same startable-and-holdable test as the dodge pose below (at a shallow `φ`, at both ends of the speed band); in a curve the missing rail is the **outer** one (user, 2026-12-17; see the R7 as-built note) | Lean the other way onto two wheels before `s0` and hold until `s1` |
| **Full gap** | Both rails are removed, so the cart goes airborne | Arrive fast enough to clear it. Always placed on **straight, unbanked** track (5.3, airborne only on straights) on a descent with a lip, and sized so the un-braked predicted speed `v_lo` (5.3) clears it with ≥ 20 % margin |
| **Crest** | Speed makes `f_u ≥ 0`, causing lift-off. Crests are straight and unbanked through the landing (5.3) | Brake before it, or land cleanly |
| **Side obstacle** | A beam, or rocks that fell on one rail (round `obstacles`; a rock spur until then), on one side, defined as a rectangle in the cross-section over `[s0, s1]`. The cart's cross-section polygon (§16, rotated by `φ` about the pivot) is tested against it every tick. The planner puts the rectangle inside the region covered by the cart at rest but **not** by the cart in the **dodge pose**: roll `φ_dodge` about the far rail. The pose must be holdable at both ends of the predicted speed band: the lift must be startable (`y_bal(0⁺) ≤ 0.8·y_max`, §4.3) and `|y_bal(φ_dodge)| ≤ 0.8·y_max`. If not, `φ_dodge` is lowered in 5° steps down to `φ_dodge_min`; if no angle in that range is holdable the placement is rejected. The region is shrunk by `obstacle_margin` and the placement is rejected if what remains is thinner than `obstacle_min_depth`. (With the §16 values, a 25° dodge moves the tub's edge on the obstacle side inward by ≈ 0.15 m at the bottom and ≈ 0.45 m at the top, so beams are easiest to place high on the wall) | Two-wheel away from it (lift the wheels on the obstacle's side; the tub swings inward). In a curve the beam is on the outer wall, so the dodge leans further into the turn (user, 2026-12-17) |
| **Center block** | A boulder that fell on both rails and mangled them, a cart full of TNT, or a collapsed section; a sign may stand before it, and the buffer stop is one | Choose the other branch at the switch before it |
| **Dead-end branch** | A buffer stop, or the rails end at a slope of the mine's own rock (no loose rocks since 2026-12-18; a rockfall is the same slope over the rails) | Take the other branch (the tell is the broken track starting at the frog, 5.4, visible from before it) |
| **Runaway cart** | See 7.6 | Don't roll backward for long |

**As built in R6.** *One-sided gap:* placed on a passing non-airtime piece (not a fork or helix) with chance `gap_chance·(0.5 + ρ)`, length `gap_len_min`–`gap_len_max(d)` (6–9 → 20 m), at least `gap_tell_lead` + 4 m into the piece and `gap_settle_time·v_hi` (1.2 s) before its end so the two-wheel pose can be ended before the track changes. The rail removed is the first (drawn) side for which lifting that side's wheels is startable and holdable (`|y_bal| ≤ 0.8·y_max`) at both band ends over the whole gap for a roll of `gap_phi` (15°) **and** 8° shallower **and** 15° steeper (the wobble room a player needs; the bot ran away from a 36° tilt without it), and the tilt of the effective gravity may swing at most 6° from 8 m before the gap to 4 m after it at both band ends (no gaps where a bank or a curve is still ramping in). Ties go missing and break from `gap_tell_lead` (8 m) before the gap; inside it only the kept rail's half-ties remain, with debris beside. *Full gap:* a dedicated `Jump` piece: a lip of 16–26° (+3°·d) over 12–18 m where both rails end, a gap sized at `0.7·a·v_lip²/g` (clamped 4–16 m) whose reference line pitches back down at a constant rate (nobody rides it; the cart leaves along the lip's tangent so the track must fall away from the first metre), then a straight run-out. The planner flies it at `v_lo`, mid, `v_hi` and `1.1·v_hi`: every flight must land past the far rails and inside the piece, and the `v_lo` landing must be `jump_margin` (1.2) gap lengths past the lip. The tube floor drops 3 m under the gap. *Dead end:* see §5.4.

**As built in R7.** *Side obstacle:* the cross-section of §16 lives in `minecart_gen::track::section` (the wheel box and the tub trapezoid as two convex polygons; `cart_polygons(φ, pivot_x)` rolls them about a rail as the sim does; a separating-axis test against the obstacle's rectangle). Placed by the same gate and spacing as a gap, on an eligible piece that did not get a gap, chance `obstacle_chance·(0.5 + ρ)` (0.45 × …), 3 – `obstacle_len_max(d)` m (6 → 10). Only two height bands are placeable: **low** (`y` < 0.34, a rock spur on the rail side that the lifted wheels fly over) and **high** (`y` > 0.78, a beam the tub's rim swings under); the tub's waist between them leaves no dodgeable depth. The demanded roll is `φ_dodge` 25°, lowered in 5° steps to `φ_dodge_min` 10° until the pose **and the pose 15° steeper** (the player's wobble room; a steeper roll lifts the wheel corner *into* a low beam, so the whole range must clear) are startable and holdable at both band ends from 2 m before to 2 m past the obstacle; the rectangle's inner edge is the furthest the resting cart still hits with the rolled range clearing by `obstacle_margin`, and the depth must reach `obstacle_min_depth`. The tilt of the effective gravity must swing ≤ 6° from `obstacle_approach` 1.5 s · `v_hi` before the obstacle to 4 m past it (R6's steady-tilt rule, widened to the approach the player is getting up onto two wheels on). The beam itself is the tell: in sight `(T_react(d) + obstacle_extra_react 0.8 s)·v_hi` before it. The sim tests the rolled polygons against every obstacle whose span touches the cart's length each tick (`HitObstacle`). *Center block / buffer stop:* a Trap tail ends with weights `ending_weights` [0.4, 0.3, 0.3] in the R6 collapse, a **buffer stop** 1.5 m before the end of the rails, or a **rockfall** of boulders across the gauge from 6 m before it; the block record's `s0` is where the cart's front (`CART_LENGTH`/2 ahead of `s`) meets the face, the sim snaps the cart there and derails it (`HitBufferStop` / `HitRockfall`), so the ragdoll piles into the obstacle. The "choose the other branch" avoidance is the Trap's own tell (§5.4). *2026-12-16 / 2026-12-17 (user: a beam that makes you lean against the turn "feels unfair"; "the obstacles should never force you to lean the opposite way you'd lean through a turn"):* in a curve the beam goes on the **outer wall only** (any lateral curvature tighter than `OBSTACLE_CURVE_RADIUS` 400 m across the lead-in and the beam; a lead-in that bends both ways takes none; either wall on a straight; chained pairs, which alternate walls, land on straights), so the dodge lifts the outer wheels, a lean further into the turn, the way the player already leans (`curve_outer_side`, tested). The same rule covers **one-sided gaps**: in a curve the missing rail is the **outer** one. The 2026-12-16 rule had both on the inner side; the user's 2026-12-17 note (a left arc at 884–972 m of seed 10728712782765915442 with its left rail missing: riding the outer rail there is a lean to the right, away from the turn) showed it backwards and it was flipped by the R10 fix pane. The holdable test still drops what the pose cannot hold (lifting the outer wheels needs an inward lean that grows with the tilt, §4.3), so curved gaps and beams are rarer than before.

**As built in round `obstacles`** (2026-12-25; the looks are the user's, `notes/rounds/obstacles.md`). *Boulder* (`BlockKind::Boulder`): a lump of the mine's own rock by seed and place (`minecart_gen::rocks`, cut by the walls' own rule), 1.5 or 2.1 m across, the rails under it pressed down, snapped or torn off. The cart crashes where the rails leave their line. A buffer stop with its red lantern may stand 5 m before it. **Without one it is not seen in time in the game's light**, so until the user has said what gives it away bare boulders lie only on the lap `--lap obstacles`, and no mine has a boulder yet. *Fallen rocks* (`minecart_gen::fallen`): every low side obstacle is a slide from the wall, loose rocks or slabs, drawn where its rectangle is met; a slide needs a wall on its side, and a sheet of lanes with one between two lanes is refused (`Sheet::fault`). *One-sided gap:* the two rail ends are curled aside or broken off, always to the outside and clear of the lifted wheels; where the gap is over timber, the timber under it is damaged with it (`minecart_gen::bite`): the long beam gone, the frames bitten too, or the ties' edge in round bites. Which look comes up is by the place.

**As built in round `tnt-cart`** (2026-12-30; the look is the user's, `notes/rounds/tnt-cart.md`). *Cart full of TNT* (`BlockKind::Tnt`, `minecart_gen::tnt`), in the endless mine: the player's own cart, built from the live `CartStyle` without its headlight, with a heap of 24 tied bundles over its brim, and bundles and single sticks spilled on the ground. By the seed and the place: the heap, the spill, 0 to 4 broken wheels (each number as often; come off and lying beside it, or gone, and the cart sags there), and whether it stands on its rails or was knocked off them (`Often::off`, 1 in 4). About 2 in 3 of what lies beside the track is on the side the cart leans to. In December it wears the lights every cart does. **Nothing ever warns of it** (user, 2026-12-29); its rails are whole. It takes the place of half of the bare boulders and plain buffer stops (`Often::tnt`), chosen last and from a stream of its own, so nothing else moves for it. Once the rock is dug it stays only with ground at most 0.9 m under its rails all round, and seen from where the switch must be chosen; else it is a plain stop again. The cart crashes at its near end (`HitTntCart`, "ran into the TNT cart"); the wreck hits it as it is drawn, and it stays where it is, as a boulder does. It does not explode: that is a round of its own.

### 7.3 Composition

Hazards are planned as **features** on segments. At higher difficulty they chain together: for example a one-sided gap on the left immediately followed by a side beam on the right, so the player has to flip their lean in time.

**As built in R7.** From `d ≥ chain_d_start` (0.25) a placed gap or obstacle draws a partner with chance `chain_chance(d)` rising to `chain_chance_max` 0.75 at `d` = 1: a hazard on the **other** side whose start is `chain_flip_time(d)·v_hi` (1.8 → 1.2 s) past the first one's end, a beam or a gap after a gap and a gap after a beam, placed by the normal rules within the first 10 m of that window. If the piece has no room, the request is carried to the leaf's next piece and dropped at a fork. The hazard-spacing invariant treats such a pair as one hazard (opposite sides, flip room ≥ 0.9 × the flip time).

*R10 fix pane 2 (item 16, user 2026-12-17: "Allow forks in halls"):* switches may sit inside halls (both branches on their own bents); the switch gate blocks only sky cuts.

### 7.4 Gem coupling

Each segment has a **richness** value `ρ ∈ [0, 1]`. Gem vein density and hazard density both scale with `ρ`. The player should be able to see that a gem-rich branch will be harder.

### 7.5 Difficulty curve

```
d(dist)   = 1 − exp(−dist / D)                // slow rise toward 1, never reaches it
intensity = d · wave(biome)                   // calm biomes pull it down, intense biomes push it up
```

Difficulty controls: descent bias (speed creep), `friction_scale` (decreasing), `T_react`, hazard spacing, trap probability, and the probability that a switch has a `Safe` branch at all.

### 7.6 Rolling backward

- If `v < v_stall` (≈ 0.5 m/s, which includes rolling backward) for more than `T_back` (≈ 3 s), a **runaway cart** spawns `runaway_spawn` (≈ 40 m) behind the player along the path they came from, out of view, and runs forward along the track at `v_runaway` as a scripted along-track mover (no physics of its own). Contact derails the player, and the runaway cart becomes an Avian body too. Track and terrain are kept at least `keep_behind` (≈ 120 m) behind the cart so it has somewhere to come from.
- Gives a reason not to stall, and fits the theme. Counting near-zero speed, not only `v < 0`, matters because a cart braked to a stop on a flat piece would otherwise sit there forever with no fail state. The timer is armed once the cart has exceeded `v_stall` for the first time, so the standing start at the top of the shaft does not trigger it.
- **As built in R7** (`minecart_sim::runaway`): the timer counts while the signed `v ≤ v_stall` and the cart is not airborne, and **`T_back` is 0** after the R7 play-test (user: *"If a player comes to a complete stop at all I think the runaway cart should spawn behind it... no stopping in this railway"*), so the runaway appears the moment the cart drops to `v_stall`; the runaway is a scripted mover at `v_runaway` 12 m/s that rams the player when its front reaches them (`Rammed`), is handed to Avian on the hit or when the player crashes while it chases (`Released`), and is **gone** when it falls `give_up_behind` 160 m behind, leaves the track, or would have to cross a gap, obstacle or block (it does not fly or crash on its own). Drawn as a darker copy of the player's cart with an orange lamp. The HUD shows the stall timer and the distance behind.

---

## 8. Biomes

Biomes are a **Markov chain** with weighted transitions. Each biome lasts 300–900 m. At a boundary there is a ~60 m blend: palette, fog and lighting are interpolated, and generation parameters switch at a piece boundary.

Each biome is a `BiomeDef` (data, RON-loadable) with these fields:

- `palette`: rock base, strata bands, accent, and gem colors.
- `space`: tunnel radius range, cavern probability, and sky openness.
- `track`: curvature, pitch and bank ranges, switch frequency, and support style (`Timber`, `Trestle`, `Bare`).
- `lighting`: `Dark` (lantern + lamps) or `Sun` (directional light + sky), plus ambient, fog color and fog density.
- `wave`: an intensity multiplier (a calm breather, or a spike).
- `hazard_weights`: per-hazard probabilities.

Starter set:

| Biome | Feel | Wave |
|---|---|---|
| Timbered Shaft | Tight tunnels, warm lamps, brown/ochre | Calm |
| ~~Sunlit Quarry~~ | Dropped by the user 2026-12-23: the new mine has no open sky | |
| Abyss Trestles | Huge dark cavern, long bridges, one-sided gaps | Spike |
| Crystal Grotto | Glowing gem-rich walls, high richness | Spike |
| Magma Vents | Red/black, emissive cracks, steep drops | Spike |
| Fungal Hollow | Teal/purple bioluminescence, winding | Medium |
| Frozen Seam | Blue-white, low friction (fast), adverse banks | Medium |

---

## 9. Rendering and look

- **Lighting:**
  - A cart **lantern** spot light with shadows. It is the primary light source in dark biomes. *As built:* a headlight on the tub's front; the soft fill point light that rode 3 m over the tub (R1–R9) was **removed on 2026-12-15** (user): under the lattice ceiling it sat inside the facet layer and strobed at speed, and Bevy's render layers cannot keep a light off the rock (they filter per camera, not per mesh).
  - Wall lamps are point lights. Keep the count capped near the cart. *As built:* every 14 m, alternating sides, the light 0.37 m off the smooth wall; the user saw them flicker on the lattice walls at speed (2026-12-15) and chose to leave them for now (OPEN_QUESTIONS).
  - Gems are emissive.
  - Sun biomes use a directional light with cascaded shadows and a sky-color clear.
- **Post-processing:** HDR, bloom (gems, lamps, magma), a tonemapper such as AgX or TonyMcMapface, and `DistanceFog` tinted per biome. Fog also hides the generation horizon.
- **Particles:** wheel sparks (two-wheeling, braking, clatter), dust on landings, drips. Keep them simple, either a GPU particle crate or instanced quads.
- **Cart:** a low-poly flat-shaded tub with 4 visibly spinning wheels and a lantern mount. The visual roll is `φ`. Add a little extra visual sway from `y` so the weight shift can be read.

---

**Sparks (R5, user):** a plain CPU particle system draws streaks from the wheel flanges when the lean is past the balance point (the switch's choice signal: sparks mean "this lean counts"), from the pivot wheels on two wheels, and from all four wheels under the brake. Polished in R16 (bloom, audio in R15).

## 10. Camera

- A **spring-arm chase camera** behind the cart. It aimed at a point ahead of the cart first, and at the cart since 2026-12-12 (user).
- **The cart is in the middle of the picture, always** (user, 2026-12-25: *"it honestly needs to center on the cart"*), also while the rider looks round. *As built (`plugins/ride_cam.rs`):* everything is reckoned from the cart as it is now, only the arm from it to the eye is smoothed; the arm grows with speed by `v / 12` m, which the eye had by trailing before. In a drift the greybox tube holds the eye (below); in the open the eye goes round the cart at the arm's full length: it may leave the tube by as much as the rock leaves free less 2 m, looked up over the next second of track, which is nothing in any drift. No lower than 0.5 m over the rails, never farther than 12 m from the cart (`FARTHEST`).
- **Two riding cameras** (user, 2026-12-26: *"Second cart is a good default but if we can keep both options that's great"*), a setting on the pause screen (Tools, Display, "The camera"), remembered (`ride_cam::Follow`, `camera` in the settings file; `--camera rails|cinematic` for a scripted run). **"Follow the rails"**, the default: in a tunnel the eye rides the rails behind the cart like a second cart, as high as always; in the open it swings behind the cart. **"Cinematic"**: it swings everywhere. *As built:* a tunnel is a passage of the mine from mouth to mouth (`Place::in_passage`) or, in the endless tunnels, everything but the caverns and cuts; under 16 m it is a hole and does not count; the change begins a second before the mouth and goes back once the eye is out; where the next tunnel comes within 2.5 s the eye stays over the rails. The tube limit below and the rock's own come and go on a spring (`Soft`), in both cameras: let go and taken back at once, they made the picture jerk in bends (`notes/rounds/camera-bends.md`). Tested in the cave, the chasm, the shaft and the endless tunnels: from one frame to the next the picture's turning never changes by more than 0.25 degrees.
- **Zoom:** 0.45 to 1.7 times the usual arm. Zoomed out the eye goes back, not up, since a drift has no more height.
- **A note's camera (F8) and F5's fly anywhere**, through rock too (user, 2026-12-25; `plugins/fly.rs`): left stick flies, right stick looks, RT up, LT down, RB faster; mouse: wheel ahead and back, right-drag looks, middle-drag slides; keys in F5 only (W A S D, Q E, I J K L, Shift). A note then keeps a picture from where it stopped, and says where that is.
- **Field of view** widens with speed.
- The camera's roll follows `φ` partially (≈ 30%), damped.
- **Terrain collision:** sample the density along the arm and pull the camera in if it would end up inside rock. In tight tunnels it rides lower and closer.
  *As built in R9, revised 2026-12-15 (user: option 1):* the chase eye is clamped to the **greybox tube** pulled in by R8's allowance (roughness + radius wobble + half a lattice cell: a fixed limit along the tunnel at 2.85 m over the rails, which the tuned arm's 2.8 m eye sits just under, so the camera never bobs with the ceiling). The rock itself is only a **safety net** at the bare 0.45 m margin for what the tube does not describe (plugs, dead ends, a deep bulge): the arm from the look target (in air by construction) to the tube-clamped eye is marched against the **dither-free** field (`DensityField::density_smooth`: the per-point dither that breaks the lattice's repeating facets is white noise at the centimetre scale, so a point query must leave it out; the user's play-test of 2026-12-15 found the camera shaking on it) in steps no longer than the margin, bisected and refined by the density's slope, and stops before the first point within `WALL_MARGIN` 0.45 m plus half a lattice cube diagonal (0.69 m; measured: the lattice mesh bulges into the air past the smooth surface by 0.57 m at the 99th percentile, 0.74 m at the 99.9th and 0.92 m at worst over 400 m, tested) of the surface. The net is a **smoothed pull** along the arm (`settle_eye`): the arm is also tested where the tuning will put it over the next 0.5 s of track (6 samples, 2–10 m), rock ahead pulls the eye in at ≤ 8 m/s, rock in the way now at once, and the pull eases back to zero at 2.5 /s, so a hit never pops and a clear arm is never held short (tested at 13 m/s over 1200 frames: the net never fires on seed 3's first 110 m, the tube holds the eye on 7 % of frames exactly as R8 did, ≈ 55 µs a frame). The smoothed eye is kept apart from both clamps, so neither feeds back into the spring. The crash orbit and the showroom keep clear of the rock with the full lattice allowance (0.45 + 0.69 m), marched from the tunnel axis at the cart's `s`. The greybox clamp remains where there is no field (`--no-terrain`).
- **Shake:** from clatter impacts, landings and crash.
- **Crash camera:** detaches, orbits slowly around the ragdoll, and keeps it in frame.

---

## 11. Scoring

- **Distance:** 1 point per meter of the **furthest point reached** along the chosen path. Rolling back and forth earns nothing.
- **Gems:** gem **clusters** are crystal meshes attached to terrain surfaces where the material field says "gem vein". They are not pickups on the track. Each cluster is scored once, at the cart's point of closest approach:
  `points = value · falloff(closest_distance) · speed_factor(v)`
  Scoring pops a small chime and a floating "+N" near the cluster.
- **HUD:** distance, score, speed, a subtle lean/balance indicator (optional, can be toggled), and the current biome name shown briefly when entering it.

---

## 12. Seeds and persistence

- **Seeds:** a `u64` seed, shown as a short word or base32 code that can be shared.
- **Determinism (scope):** the same seed and the same sequence of branch choices produce the same track graph, hazards and terrain. Generation randomness is a hash of `(seed, stable_id, purpose)` using SplitMix/xxhash style mixing, with no shared RNG streams, so generation order never matters. Nothing else needs to be reproducible: the cart sim, scoring, particles and audio may vary run to run. (User decision, 2026-11-27: "there should be some determinism involved … just the tracks and terrain itself".)
- **High scores:** saved per seed and overall, stored with `directories` + RON in the platform data directory.
- **No ghost replay** in v1 (dropped by the user; see §17).

---

## 13. Audio (procedural SFX)

Use small samples modulated in real time (`bevy_kira_audio` or the current Bevy audio solution, decided at milestone M7):

- Rail clatter loop: pitch and rate follow `v`. Tie-hit ticks play at `v / tie_spacing`.
- Wheel screech: follows `|M_unbalanced|`, two-wheel time and brake input.
- Impact clunks: clatter landings, airtime landings, crash.
- Gem chime: pitch varies by gem color.
- Ambience per biome: cavern wind, magma rumble, water drips, birds in sun biomes.

---

## 14. Architecture

```
minecart/                      (cargo workspace)
├── crates/
│   ├── minecart_gen/          pure Rust, no Bevy — fully unit-testable & deterministic
│   │   ├── rng.rs             hash-based RNG
│   │   ├── track/             pieces, turtle integrator, graph, planner, clearance hash
│   │   ├── hazards.rs         feature placement + fairness checks
│   │   ├── biome.rs           BiomeDef, Markov chain
│   │   ├── density.rs         density + material field (R8: the track carve, roughness, shading)
│   │   ├── noise.rs           hash-based gradient noise / fbm (R8)
│   │   └── mesh.rs            marching tetrahedra, flat-shaded mesh buffers (R8)
│   ├── minecart_sim/          pure Rust — cart OnRail/Airborne sim, deterministic, testable
│   └── minecart/              Bevy app
│       ├── plugins/ track_render, terrain_stream, cart, derail (avian), camera,
│       │            lighting, biome_blend, scoring, hud, audio, input, menus, persist
│       └── assets/biomes/*.ron
```

- Keeping generation and simulation as Bevy-free crates lets them be tested headlessly and fuzzed across seeds.
- Bevy runs the simulation in `FixedUpdate` at 120 Hz. Rendering interpolates between fixed steps.
- **Tuning panel** (F2, live): a window with tabs in the pause screen's look, over the ride and on the paused desktop (user, 2026-12-29; before, a `bevy_egui` list). It has the settings the endless mine uses, in one table (`plugins/tuning/settings.rs`); *Copy tuning* writes them all, *Load my last copy* reads them back. **How fast time runs** (20 to 100 %) is set here and nowhere else during a ride (Ride, Speed; user, 2026-12-29: "it's cheating imo"); it is not in the copy. Dev-only: debug gizmos: track frames, specific-force vector, center of mass, the clearance envelope, and hazard tells with reaction-time lines.

### Testing

- **Determinism (track and terrain only):** the same seed plus the same choices must produce identical segment hashes and chunk hashes, even when the sim is driven with different fixed-step phases (the same scripted inputs, but the cart starts 0, ⅓ and ⅔ of one step's travel further along the first segment, so frogs are crossed at different sub-step positions). The segment-entry rule in 5.3 is what makes this hold. The sim's own state is not compared.
- **Track continuity:** no curvature jumps above a threshold, the clearance invariant holds, the predicted `v_lo` never drops below `v_min_plan`, every turning piece passes the curve-survivability window and keeps `f_u ≤ −lift_margin·g` at `v_hi`, and every airborne span (Crest, Drop, full gap) lies on straight unbanked track (5.3).
- **Physics:** the tip threshold on a flat curve matches the analytic `v²κ·h > g·(b ∓ y)`. Removing one rail with a neutral lean makes the cart fall. The two-wheel line clears a one-sided gap.
- **Fairness bot:** a headless sim runs N seeds with a simple look-ahead AI. It reports every death where the tell was visible for less than `T_react`. *(R6: `minecart_sim::bot` balances curves, lifts the gap-side wheels 0.9 s before a one-sided gap and holds 15° with the balance controller until the rail resumes, flies full gaps un-braked, levels its roll in the air and leans away from a Trap default; `fairness_bot_survives_planned_tracks_with_zero_unfair_deaths` runs it over 20 seeds × 3 km in both player modes and also checks the tell was in view ≥ 0.4 s before each lift had to start. It is also the app's `--bot`.)*
- **Ragdoll (R4):** a headless Avian app (`MinimalPlugins` + `PhysicsPlugins`, manual clock) spawns the crash bodies and the greybox colliders on a planned track and checks the tub comes to rest inside the tube.

---

## 15. Milestones

The milestones are the summary. **The build order is `notes/PLAN.md`** since 2026-12-23; §18 keeps the finished rounds and the briefs the plan points to.

1. **M1: Feel greybox** *(first target)*
   - Turtle-integrated endless track with simple tube walls (no voxels yet).
   - OnRail sim: gravity, friction, scrub, brake, weight shift with momentum, two-wheeling, tip-over.
   - Chase cam, input (keyboard + gamepad), tuning panel, debug gizmos, distance HUD.
   - **Exit criterion:** leaning through curves and riding on two wheels feels good.
2. **M2: Switches and hazards**
   - Switches with the lean choice and the neutral gamble.
   - One-sided gaps, full gaps (Airborne + landing), crests, side obstacles, dead ends.
   - The fairness rule, rolling backward and the runaway cart.
   - Derail into Avian ragdoll, slow-mo, score card and restart.
3. **M3: Voxel world**
   - Density field, marching tetrahedra, flat colors.
   - Async chunk streaming, tunnel and cavern carving, rails/ties/trestles, floating origin.
4. **M4: Biomes and lighting**
   - Biome Markov chain and blending, palettes.
   - Sun sections, lantern and lamps, bloom and fog.
   - Phantom tracks (gone 2026-12-23: every line is real), crossovers, merge-ins.
5. **M5: Gems and scoring**
   - Vein material, crystal clusters, closest-approach scoring.
   - Richness coupled to hazards, HUD polish.
6. **M6: Meta**
   - Seeds and sharing, local high scores, main and pause menus.
7. **M7: Audio and polish**
   - Procedural SFX, particles, camera shake, crash camera, settings menu (bindings, volume, toggle for the balance indicator).

---

## 16. Starting tuning values (all live-editable)

Everything is per unit mass (`m = 1`).

| Constant | Start |
|---|---|
| Gauge half-width `b` | 0.45 m |
| Center-of-mass height `h` | 0.55 m |
| Roll radius of gyration `r_g` | 0.6 m |
| Roll damping `c_roll` | 1.5 |
| Balance assist `k_assist` | 5 in the dev-only `Assisted` mode, ignored in `Physical` (R2) |
| Kinematic roll `kin_phi_max` / `kin_deadband` / `kin_rate` | 30° / 0.15 m / 8 /s (R2, provisional through R8) |
| Kinematic roll cap in the air `kin_air_phi_max` | 18° (< `φ_land`; user decision, R4) |
| Max weight shift `y_max` | 0.6 m (must exceed `b`) |
| Weight spring `k_w` / damping `c_w` | 40 / 9 |
| Keyboard lean ramp `lean_ramp_rate` | 3 /s (live from R2) |
| Fail roll angle `φ_fail` | 45° |
| Landing restitution `e_land` | 0.1 |
| Rail catch depth `rail_catch` | 0.05 m |
| Rolling resistance `c_rr` | 0.012 |
| Two-wheel multiplier `k_2w` | 0.8 |
| Two-wheel flange scrub `c_tilt` | 0.0024 (= `c_rr · (1 − k_2w)`) |
| Scrub `c_scrub` | 0.05 /m |
| Drag `c_drag` | 0.0025 |
| Brake `μ_brake` | 0.45 (0.35 felt a tad soft in R1) |
| Max landing roll `φ_land` | 25° |
| Landing tolerance `land_tol` (beside or below the rails; was `lateral_tol`) | 0.3 m |
| Airborne roll authority `k_air` | 1.0 rad/s² at full lean (R3 default) |
| Switch deadzone | 0.12 (R6: "basically any lean at all should change routes"; was 0.25) |
| Start descent | −3° average |
| Push-off start speed `v_start` | 0 (knob kept; the user preferred a standing start into an opening drop, R4) |
| Opening: first straight / opening drop angle, ramp, hold | 26 m / 15°, 8 m, 25 m (R4; every seed starts slow and accelerates down a hill) |
| Reaction time `T_react` | 3.0 s → 1.2 s |
| Difficulty scale `D` | 3000 m |
| Stall speed `v_stall` / timer `T_back` | 0.5 m/s / 0 s (3 s until the R7 play-test) |
| Runaway spawn / speed | 40 m behind / `v_runaway` = 12 m/s |
| Keep-behind distance `keep_behind` | 120 m |
| Planner horizon `H` | max(250 m, 8 s · `v_hi`) past the current segment's end |
| Friction scale `friction_scale(d)` | `1 − 0.3·d` |
| Planner speed floor `v_min_plan` | 4 m/s (on `v_lo`, from the first point where `v_lo` has exceeded it) |
| Planner speed ceiling `v_max_plan` | 32 m/s (on `v_hi`; R3 default) |
| Base descent `pitch_base(dist)` | since 2026-12-18 a log curve over the whole run, −4° − 0.8° · ln(1 + dist / 250 m): −6.1° at 3 km, −6.9° at 9 km, −8.0° at 36 km, −8.5° at 72 km, without end (user: "get steeper as the game progresses ... like a log function"). Before: −4° at `d = 0` → −7° at `d = 1` (R3 default −3° at the start; L1 pace tuning: terminal speed on the base pitch ≈ 15 m/s instead of 12.6) |
| No-climb floor `v_climb_min` | 14 m/s (L1: the planner draws no climb while `v_lo` is below it; was 2·`v_min_plan` = 8) |
| Max generated bank `bank_max` | 40° (R3 default) |
| Curve tilt limit `θ_curve_max` | 50° (inner wheels lift under a full inward lean at ≈ 62°) |
| Lift-off margin in turns `lift_margin` | 0.2 g (`f_u ≤ −0.2 g` at `v_hi` on turning pieces) |
| Fog visibility threshold `fog_vis_min` | 0.5 transmittance |
| Clearance | 6 m in the voxel world; **8 m while the greybox tube (3.5 m radius) stands in for it** (R3), so tubes never interpenetrate |
| Stub length `stub_len` | 120 m (was 60; R5 play-test: the sight line down the fork's curve is ≈ 80 m, so the wall must sit beyond it) |
| Open switches `max_open_switches` / `switch_spacing_min` | 2 / 80 m (a three-way only opens when nothing else is open: ≤ 6 live leaves) |
| Switch chance per extension `switch_chance` / first switch `first_switch_s` (R5) | 0.3 / 220 m |
| Fork piece `fork_radius` / `fork_len` (R5) | 120 m / 60 m |
| Switch separation `switch_sep_len` (R5: the sibling clearance exemption; = `fork_len`) | 60 m |
| Branch kind length `branch_len` (R5) | 200–350 m |
| Escape probe straight / arc radius and angle; reservation (R5) | 45 m / 60 m, 55°; the probe that passed |
| Post-frog turn-away length (R5) | 180 m |
| Obstacle min depth `obstacle_min_depth` | 0.15 m |
| Obstacle margin `obstacle_margin` | 0.1 m |
| Dodge roll `φ_dodge` / `φ_dodge_min` | 25° / 10° |
| One-sided gap length `gap_len` | 6 m min; max 9 m → 20 m with difficulty (R6) |
| Trap dead-end distance `trap_len` | 68–90 m past the frog (> `fork_len`; R6: 80–110 felt too long, user) |
| First hazard / spacing `hazard_spacing(d)` (R6) | 300 m / 200 → 90 m |
| One-sided gap chance `gap_chance` / pose `gap_phi` / tell lead / settle (R6) | 0.5 per eligible piece × (0.5 + ρ) / 15° (+15° −8° slack) / 8 m / 1.2 s |
| Side obstacle chance `obstacle_chance` / length / `φ_dodge` → `φ_dodge_min` (+15° slack) / margin / min depth (R7) | 0.45 × (0.5 + ρ) / 3 – (6 → 10) m / 25° → 10° / 0.10 m / 0.15 m |
| Obstacle bands / thickness / extra reaction / approach (R7) | low `y` < 0.34 (35 %), high `y` > 0.78, up to 1.25 / 0.16–0.34 m / +0.8 s / 1.5 s |
| Chaining `chain_d_start` / `chain_chance_max` / flip time (R7) | 0.25 / 0.75 / 1.8 → 1.2 s |
| Trap endings `ending_weights` (collapse, buffer stop, rockfall) / faces (R7) | [0.4, 0.3, 0.3] / 1.5 m and 6 m before the end |
| Runaway `v_stall` / `T_back` / `spawn_behind` / `v_runaway` / `give_up_behind` (R7) | 0.5 m/s / 0 s / 40 m / 12 m/s / 160 m |
| Jump weight / gap bounds / margin / min `v_lo` (R6) | 0.09 + 0.05·d (× 0.5 + ρ) / 4–16 m / 1.2 / 12 m/s |
| Tell distance cap `tell_max_dist` (R6, the grey fog) | 150 m |
| Hazard → frog gap `hazard_switch_gap` (R6) | 40 m |
| Minimum arc radius `R_min` | 8 m |
| Clearance path skip `clearance_path_skip` | 40 m |
| Tie spacing | 0.6 m |
| Sample spacing `Δs` | 0.25 m |
| Chunk cell size | 0.8 m (32³ cells, 25.6 m chunks; R8 as planned) |
| Tunnel section (R8) | radius 3.5 m about an axis 0.8 m above the rails, floor 1.2 m below them (the greybox's; biome radii in R11) |
| Wall roughness `wall_noise` / `noise_scale` / octaves / gain, `floor_noise` (R8) | 0.35 m / 6 m / 3 / 0.5, 0.05 m |
| Tunnel radius wobble / wavelength (R8) | 0.25 m / 35 m |
| Envelope margin for the roughness (R8) | 0.6 m (the envelope itself is always air) |
| Terrain shading: AO strength / reach, face jitter, strata height / contrast (R8) | 0.55 / 1.2 m, 6 %, 2.6 m / 12 % |
| Terrain streaming `plan_ahead` / `branch_lead` / `free_behind` / `cull_beyond` (R9) | 400 m / 200 m past an open frog / 120 m / 210 m; upload 3 chunks or 3 ms per frame, 16 mesh tasks in flight |
| Terrain budget: live triangles / solid-ahead minimum / chunk time / upload time (R9) | 500 k / 150 m / 50 ms / 4 ms per frame |
| The new mine's rock (2026-12-26, `mine/rock/far.rs`) | cells of 0.8 m where the cart goes through and where timber or a lamp stands within 8 m of a rail (blocks of 6.4 m), 1.6 m everywhere else; settled when it is dug, never changed by distance |
| The new mine's triangles in view, most (a guard, `MOST_IN_VIEW` in `plugins/place.rs`) | 1.1 M looking ahead, 1.4 M looking round zoomed out; worst counted 847 k and 1,104 k. The 500 k above is the first mine's |
| Floating origin `rebase_at` (R9) | 1 km, OnRail only, snapped to whole metres |
| Camera rock margin (R9) | 0.45 m + half the lattice cube diagonal (0.69 m) from the density's zero level |
| Greybox tube radius / floor depth | 3.5 m / 1.2 m below the rails |
| Slow-mo speed / hold / ease (R4) | 0.25× / 1.5 s real / 1 s real |
| Ragdoll settle: tub speed / spin / for / earliest / timeout (R4) | 0.3 m/s / 0.6 rad/s / 0.6 s / 2.5 s real / 9 s real |
| Crash camera orbit radius / height / rate (R4) | 4.5 m / 2 m / 0.35 rad/s real |
| Crash colliders built behind / ahead (R4) | 30 m / 110 m |

**Cart cross-section.** The obstacle test uses a fixed outline (`minecart_gen::track::section`): 0.50 m to each side, 1.10 m high, 1.30 m long. The drawn cart is `CartStyle::default()`, the preset "Tuned" (the body of "Planked" on the wheels the user tuned on the evening of 2026-12-28, the default while they go on tuning): a tapered tub, edges at `x = ±0.295` at the bottom (0.355 m above the rail plane) widening to `x = ±0.43` at the top (1.01 m), plus the steel outside that; 1.04 m long at the bottom, 1.30 m at the top. Wheels 0.18 m radius; the tread lies on the rail, and the flange, 0.03 m deep and 0.0365 m thick (`flange_thickness`, a slider), runs beside the rail's head on the inside and never through the steel (user, 2026-12-28; `wheels_tests.rs`). For that each axle is drawn on the rails right under it (`cart::Axles`), and on two wheels the drawn cart rests on the edge of the rail's head; the sim still rolls it about the rail's middle. `CartStyle::tub_box()` is the live source.

Note on feel: with `y_max > b` the two-wheel pose is an unstable balance. After R2 the user kept **`Kinematic` as the easy mode and `Physical` as the hard mode** (§4.3 "Roll mode"); the roll rows above (`b`, `h`, `r_g`, `c_roll`, `y_max`, `k_w`/`c_w`, `kin_*`, `lean_ramp_rate`) are **provisional through R8** and are tuned in play. The F2 panel's *Copy tuning* writes a snapshot to `notes/tuning/latest.toml`; whichever pane receives one moves the numbers into `SimParams::default()` and this table.

---

## 17. Deferred / open questions

- **True branch reconvergence:** two playable branches that rejoin. This needs a Hermite bridge solver between two planned endpoints. Not in v1. (Overtaken 2026-12-23: in the new mine lines really run together, `notes/PLAN.md`, `mine-4`.)
- **Pump / forward-back lean** for gaining speed.
- **Rider character:** visible lean, plus ragdoll ejection on a crash.
- **Ore in the cart** that spills on hard turns.
- **Destructible terrain:** crashes carving into the voxels.
- **Daily seed**, **music**, **mobile/touch**.
- Whether the **balance indicator** HUD ships on by default, or whether the cart's visible roll is enough.
- **Ghost replay** of the best run per seed. Dropped from v1 by the user on 2026-11-27 ("it's complicating things"). If it ever returns, record transforms at 30 Hz and play them back rather than re-simulating, so it survives physics tuning.
- **Stray-cart obstacle** (user idea, 2026-12-03): a stray cart crosses the player's track ahead (or merges in and leaves again via a dead end) and must be braked for; afterwards it leaves view or crashes itself. See `notes/OPEN_QUESTIONS.md` (impl-r1). Candidate for the R7 obstacle catalog; the merge variant waits for the plan's `carts` (2026-12-23: the user wants other carts, and they can hit you).
- **Game modes / map modes** (user idea, 2026-12-03): selectable pacing profiles. One the user definitely wants is an **attention-span mode**: long peaceful stretches that lull the player, then a sudden round of obstacles. Fits as a pacing profile over §7.3/§7.5 (lull length, burst density), picked from the menu in R14; the fairness rule (§7.1) still applies to every burst. See `notes/OPEN_QUESTIONS.md` (impl-r1).

---

## 18. Round breakdown (build order, source of truth for Phase B)

**The rounds still to come are in `notes/PLAN.md`** (since 2026-12-23). This section keeps the finished ones and the briefs the plan points to.

Each round is one impl pane (16 rounds, R1–R16). Every round ends with a build that `cargo run` starts and that the user can play. Rounds build on each other; the only things ever thrown away are the placeholders named below. If an impl pane finds its round too big, it finishes a playable subset, moves the remainder into a new round inserted right after it (renumbering the later rounds), records the split in `notes/PLAN.md` and in `notes/STATUS.md`, and then asks the user to test.

Common exit criteria for every round: `cargo build`, `cargo clippy` and `cargo test` are clean, the game launches with `cargo run`, the "How to test" list passes, and the user explicitly approves.

### R1 — Workspace, turtle track, rolling cart (M1)

Build:
- Cargo workspace per §14: `minecart_gen`, `minecart_sim`, `minecart` (Bevy). Pin versions per the rule at the top of this spec and record them in `notes/rounds/R1.md`. **`minecart_gen` and `minecart_sim` use f64 positions and arc lengths from this round** (`glam::DVec3` or equivalent); only the Bevy crate converts to f32 for rendering, through the `WorldOffset` that R9 later makes non-zero (§6.4). Starting in f32 would force a rewrite of both crates in R9.
- `minecart_gen::track`: turtle integrator (yaw rate, pitch rate, bank over `s`, `Δs = 0.25 m`), `Segment` / sample types, Hermite position and slerp frame evaluation at arbitrary `s`. Pieces: Straight, Arc, Drop, with clothoid easing. Track source for this round: a hard-coded repeating piece list (no seed, no planner) that is extended ahead of the cart and dropped behind, so the run is already endless.
- `minecart_sim`: along-track sim (§4.4) with gravity, rolling resistance, drag, brake. No roll yet (`φ ≡ 0`, `y ≡ 0`, `pivot = Both`). Lift-off is ignored this round (clamp `f_u`).
- Bevy app: `FixedUpdate` at 120 Hz with render interpolation; rails as a low-poly extruded profile; instanced ties; the **greybox tube** (a flat-shaded inside-out ring tube, ~12 verts per ring, radius and floor per §16, grey with per-face jitter); cart tub with four spinning wheels; spring-arm chase camera with lookahead and speed FOV, clamped inside the tube; a plain grey `DistanceFog` so the end of the generated track never pops into view (per-biome fog replaces it in R11); `leafwing-input-manager` bindings for keyboard and gamepad (the lean axis is read and shown on the HUD but does nothing yet); HUD with distance and speed.
- `--seed <u64>` CLI flag parsed and stored (unused until R3).

How to test:
- [ ] `cargo run` opens a window with the cart on rails inside a grey tube, rolling forward under gravity.
- [ ] Speed rises on drops and settles on flats. Brake (S / Space / left trigger) slows the cart smoothly; releasing lets it roll again.
- [ ] Camera follows through arcs and looks ahead into the curve, without clipping through the tube.
- [ ] Wheels spin at the right rate for the speed; ties pass at a steady rhythm.
- [ ] Runs for 5 minutes with no hitch as track is created ahead and dropped behind.
- [ ] Gamepad is detected; stick X shows on the HUD lean readout.

Exit: the cart rolls endlessly and camera and brake feel acceptable.

### R2 — Roll, lean, two-wheeling, tip-over (M1)

Build:
- §4.3 in full: weight shift spring-damper, cross-section rigid body with `(pivot, φ)` state, four-wheel → two-wheel transition, one-sided rail constraints with low-restitution landing (camera shake, no audio), tip-over at `φ_fail`.
- **`RollMode` toggle (live, on the tuning panel and a hotkey):** `Physical` (raw inverted pendulum, `k_assist = 0`), `Assisted` (`k_assist > 0`, tuned), `Kinematic` (lean drives `φ` directly: `φ_target = lean_curve(u)`, smoothed, with the rail constraints and `φ_fail` still physical). The user compares them in play; the decision is tabled until then (§4.3). *Outcome (2026-12-04): `Kinematic` = easy, `Physical` = hard, `Assisted` dev-only; numbers provisional through R8.*
- §4.4 couplings: scrub from `M_unbalanced`, `k_2w` on two wheels.
- Pieces added: S-bend, Banked sweeper, Adverse-bank curve. The hard-coded piece list is replaced by one that demonstrates: a long straight for two-wheeling, an under-banked fast curve, an over-banked slow curve, an adverse-bank curve.
- Placeholder crash: on tip-over, freeze the sim and show "DERAILED — press R". R / Enter / gamepad A restarts from the top. (Replaced in R4.)
- Tuning panel (bevy_egui or bevy-inspector-egui) for every constant in §16, live. Debug gizmos (F3): track frame, specific-force vector, center of mass, pivot rail, `φ` arc, `M_unbalanced` bar.
- HUD balance indicator (lean target `u`, weight shift `y`, roll `φ`). Camera roll follows `φ` at ≈ 30 %, damped. Cart visual sway from `y`.

How to test:
- [ ] On the straight, lean fully: the inside wheels lift. Easing the lean back lets you hold the two-wheel pose for a few seconds, like a wheelie (the steeper the angle, the less lean it takes: `y = b − h·tan φ`). Try holding ≈ 25°, the angle hazards will later demand. Dropping the lean lands with a clatter and camera shake.
- [ ] Hold the full lean without easing: the cart tips over → DERAILED → R restarts.
- [ ] Fast under-banked curve with no lean: tips over outward. Same curve with an inward lean: survives.
- [ ] Slow over-banked curve with no lean: tips inward. Outward lean: survives. (With the §16 values this needs a bank of roughly 50° or more at low speed, so the demo piece uses one.)
- [ ] Leaning wrong in a curve visibly slows the cart (speed readout); leaning right is faster; two-wheeling on the straight is slightly faster than four wheels (lower `k_2w` if the difference is invisible on the readout).
- [ ] Keyboard lean ramps and feels analog; gamepad lean is proportional; both show momentum and overshoot.
- [ ] Tuning-panel changes take effect live; gizmos show the force vector tilting in curves.
- [ ] Switch between `Physical`, `Assisted` and `Kinematic` roll modes mid-run; each is playable through the whole demo piece list. Note which the user prefers, and whether they want two of them kept as an easy/hard setting.

Exit: **M1 criterion.** The user says leaning through curves and riding two wheels feels good, picks the roll mode(s) to keep (or defers again, in which case all three stay until the hazards exist in R6–R7), and §16 is updated to the values they settled on.

### R3 — Seeded planner, full piece catalog, airborne (M1 → M2)

Build:
- `minecart_gen::rng`: hash-based RNG over `(seed, stable_id, purpose)`.
- Planner (§5.3) without switches: full piece catalog (adds Helix and Crest), segment-entry horizon rule, predicted speed band from the plan, clearance spatial hash, global descent bias, climbs allowed, difficulty `d(dist)` driving parameter ranges and `friction_scale`. Seed from `--seed` or random; seed shown on the HUD.
- Airborne mode (§4.5): lift-off when `f_u ≥ 0`, ballistic flight with roll, landing and reattach. A failed landing uses the placeholder DERAILED overlay.
- Planner rejection rules from §5.3: speed floor, **curve survivability** (survivable window contains `v_lo` and overlaps `[v_brk, v_hi]`), **airborne only on straights** (Crest/Drop straight and unbanked, turning pieces keep `f_u ≤ −lift_margin·g` at `v_hi`).
- Tests: determinism (same seed → identical segment hashes, including across fixed-step phases), curvature continuity, clearance invariant with the path-skip exemption, helix rule, `R_min`, speed floor (`v_lo ≥ v_min_plan` along every planned segment), curve survivability and no-lift-off-in-turns along every planned segment.

How to test:
- [ ] Two launches with the same `--seed` give the same track; a different seed gives a different one.
- [ ] The track never intersects itself; helices show visible vertical gaps between turns.
- [ ] Taking a crest fast lifts the cart (visible airtime); landing straight reattaches with a thump; landing with too much roll derails.
- [ ] Over ~3 km the descent and curve tightness noticeably increase.
- [ ] No curve tips the cart when taken at the arrival speed with a full inward lean; curves that need braking are visible ≥ 3 s ahead (debug gizmo: the survivable speed window and the current speed at each turning piece).
- [ ] `cargo test` passes in both pure crates.

Exit: endless seeded variety with no visual glitches at piece joins.

### R4 — Derail ragdoll, slow-mo, score card, pause (M2)

Build:
- Avian: on any failure spawn a Dynamic cart body, four wheels and a few debris pieces with the current velocities; colliders for nearby greybox tube rings, the floor and rail capsules.
- `Time<Virtual>` slow-mo at 0.25× for ~1.5 s, then ease back; crash camera orbit; score card (distance, score = distance for now, seed) with *Retry seed* / *New seed*; pause menu on Esc / Start.
- Remove the R2 placeholder overlay.

How to test:
- [ ] Tip over: the cart tumbles in slow motion, wheels fly off, debris scatters, it comes to rest against the tube, the camera orbits it.
- [ ] Score card appears once the ragdoll settles (or after a timeout). Retry restarts the same seed; New seed changes it. R / Enter / A work.
- [ ] Esc pauses (sim frozen, menu shown) and resumes.
- [ ] A failed crest landing from R3 also ragdolls correctly, mid-air.

Exit: crashes are fun to watch and restarting is instant.

### L1 — Cart and track look, pace tuning (inserted by the user after R4) — approved 2026-12-12

Build (a short pane between R4 and R5; user, 2026-12-12):
- **Cart model**, procedural in `FlatMesh`, no image textures: a tapered planked tub (separate slats with small offsets, slight plank colour jitter), steel corner straps with rivet rows, **bigger spoked wheels** with hubs on axle blocks, brighter colours than the greybox cart. The user wants to see a few variants and will help work through the design (the brief is in OPEN_QUESTIONS "Cart look pass"). Keep the §16 cross-section honest: if the tub's box changes, update §16 (it feeds R7's obstacle test and the clearance envelope); `b` and `h` stay physics knobs. The R4 ragdoll reuses the meshes and wheel radius.
- **Track and steel imperfections** without textures: ties jittered in position, rotation and length, slight rail sag between supports, nicks by vertex displacement on steel parts, per-face brightness jitter extended to rails, ties and the cart's steel.
- **Pace fine-tuning**: the user found the run dropping to ≈ 10 m/s at points even with the opening drop, which "felt a bit slow". Knobs: `pitch_base(d)`, `v_min_plan`, the climb / grade weights, `friction_scale`, the opening drop. Change numbers, not rules; record the chosen values in §16 and refresh the goldens deliberately.

How to test:
- [ ] The cart reads as a wooden mine cart with steel straps and big spoked wheels from the chase camera; the ragdoll breaks into the same parts.
- [ ] Ties, rails and steel show small irregularities up close and read clean from the camera; no visible seams at piece joins.
- [ ] Over a 3 km run the speed rarely drops below the pace the user calls comfortable (they test; record the number).
- [ ] `cargo test --workspace` passes; goldens refreshed only for the deliberate pace change.

Exit: the user likes the cart and the pace.

### R5 — Switches and branches (M2) — approved 2026-12-13

Build:
- `Switch(1→2)` node, two branches planned to the horizon, lateral separation geometry at the frog; choice rule with `L = y / y_max`, deadzone and seeded coin flip; stable segment IDs; unchosen branch kept as a fixed stub ending in a closed wall, its discarded samples removed from the clearance hash; branch cap and switch spacing (§5.3); `switch_sep_len` geometry (§5.4).
- Branch kinds Safe / Rich / Fast choose parameter ranges and `ρ`. Trap exists as a kind but has no dead end until R6, so this round it behaves like Fast. At most one branch per switch is a Trap (§5.4).
- Greybox tube forks with the track: tube triangles whose centroid lies inside the sibling branch's tube are dropped, so the fork reads as one widening cave and the other branch stays visible. Debug gizmo: branch kind and `ρ` floating over each branch start. HUD: brief "←" / "→" flash showing which branch was taken, and "coin flip" when the deadzone decided.
- Determinism test extended to choice sequences.

How to test:
- [ ] Approaching a switch, both branches are visible early. Leaning left before the frog takes the left branch; right takes right. *(2026-12-12, user: "I don't really see far enough ahead"; judged again in R6, where the hazard on a branch is what has to be visible, `T_react` before the frog.)*
- [ ] No lean: the choice looks random but is identical for the same seed and the same prior choices.
- [ ] Leaning after the frog does nothing.
- [ ] The unchosen branch visibly continues into the dark; nothing pops in or out in view. *(2026-12-12: "ends in rock" dropped at the user's request; a stub just runs on into the dark.)*
- [ ] Switch feedback (user, 2026-12-12): the default route is readable from the track (continuous rails and lamps; a turnout's straight); sparks fly from the wheels as soon as the lean is past balance (the same signal that chooses), on two wheels, and under the brake; the HUD says what is being chosen and when it is locked. *(Point blades and signal lamps were built and dropped the same night: "too gamey".)*
- [ ] Never more than two unresolved switches ahead; frame rate stable.

Exit: switch choice reads clearly and the neutral gamble is understood.

### R6 — Gaps, dead ends, fairness (M2) — approved 2026-12-13

Build:
- Hazard features on segments (§7.2): one-sided gap (rail removed over `[s0, s1]`, missing ties as the tell, rail-catch rule from §4.3), full gap on straight unbanked track with lip and the 20 % sizing margin against `v_lo`, dead end on Trap branches (broken and missing ties from the frog onward as the tell, §5.4; the rails stop at a rubble pile `trap_len` past the frog and the cart runs off the end into Avian, §4.5; buffer stops arrive with the obstacle test in R7).
- Fairness rule §7.1 with `T_react(d)`. Line of sight in the greybox is the track-curvature check only (the tube follows the track). Hazard spacing by difficulty.
- Headless fairness bot, first version: a look-ahead AI that leans correctly over N seeds; the test reports any hazard whose tell was visible for less than `T_react`. The bot needs a balance controller for one-sided gaps (a PD loop on `φ` driving `y` around `y_bal`, §4.3). If that is too much for this round, ship a planner audit instead (every placed hazard's tell duration at `v_hi` ≥ `T_react`, and every demanded two-wheel pose holdable) and move the AI bot to R7.
- Debug gizmo: hazard tells with reaction-time lines.

How to test:
- [ ] One-sided gap on the left: approach on four wheels → the wheels drop in and the cart derails. Lean right before `s0`, balance, hold → it crosses on two wheels. Drop back a little early → the wheels catch the rail with a clatter.
- [ ] Full gap: untouched speed clears it; heavy braking before it → fall into the gap and ragdoll. The lip and the missing rails are visible well before.
- [ ] Trap branch: the broken track past the frog is readable before the frog; taking it ends with the cart flying off the broken end and ragdolling.
- [ ] Early on, every hazard is visible ≥ 3 s before you must act; by ~3 km it is tighter but never a surprise.
- [ ] `cargo test` runs the fairness bot over ≥ 20 seeds with zero unfair deaths.

Exit: gaps are readable and the two-wheel line works reliably.

### R7 — Obstacles, composition, rolling backward (M2 done) — approved 2026-12-13

Build:
- Side obstacle (beam / rock spur rectangle, cross-section polygon test, placement rule from §7.2) and center block / buffer stop (on Trap branches, in addition to broken-end dead ends).
- Hazard chaining at higher difficulty (§7.3); trap probability and Safe-branch probability by difficulty (§7.5).
- Rolling backward (§7.6): runaway cart spawn, scripted approach, contact derail.

How to test:
- [ ] Side obstacle on the right: four wheels → hit → ragdoll. Lean left onto two wheels (right wheels up) → clears it.
- [ ] A chained gap-then-beam requires flipping the lean; doable early, tight past 3 km.
- [ ] Stall on a climb and roll back: a runaway cart appears from behind at once and hits you → ragdoll. Braking to a stop on a flat does the same the moment you stop.
- [ ] Fairness bot still reports zero unfair deaths.

Exit: **M2 complete.** Every hazard type is in play on the greybox.

*As built (2026-12-13, `impl-r7`): everything above; see §7.2 / §7.3 / §7.6 "As built in R7", §16's new rows and `notes/rounds/R7.md`. Trap probability and Safe-branch probability by difficulty were already R5's `draw_kind`. The section polygons, the obstacle gate and the 60-seed bot run came first, the drawing after (the R6 retrospective's rule).*

### R8 — Marching tetrahedra, static chunks (M3)

Build:
- `minecart_gen::density` (base solid, tunnel capsule carve per segment, clearance-envelope clamp, wall fbm noise) and `minecart_gen::mesh` (32³ chunks, Freudenthal 6-tetrahedra split, flat shading, per-triangle palette and jitter, cheap AO). Tests: a sphere meshes closed; chunk hash determinism.
- Bevy `terrain_stream`, first version: at startup mesh the chunks around everything the planner has produced at run start (≥ `H` past the first segment, so ≈ 250–400 m) on `AsyncComputeTaskPool` and upload them with a per-frame budget. The greybox tube is hidden where chunks exist (F4 toggles it back) but its colliders stay, so a ragdoll in this round still lands on the invisible tube rather than the rock (R9 swaps the colliders). No freeing or streaming yet; past the pre-meshed region the run continues in the tube.

How to test:
- [ ] The first ~400 m run through faceted rock tunnels that hug the track; no rock ever intersects the rails or the cart.
- [ ] Facets are large and flat-shaded, with subtle color jitter and darker crevices; no cubic grain.
- [ ] Startup meshing does not freeze the window.

Exit: the look is right.

*As built (2026-12-13 → 14, `impl-r8`, overnight on Gaia): everything above, see §6.1 / §6.2 "As built in R8", §16's new rows and `notes/rounds/R8.md`. Differences from the text: the planner is pre-extended to 800 m at run start (`terrain_ahead`, 0 restores "what the planner produced"), F6 toggles the tube (F4 is the cart presets since L1), lamps hang on the rock by ray cast, beams and spurs reach 4.4 m into the wall, and a later segment that touches a meshed chunk drops it rather than running through rock.*

### R9 — Streaming, branch carving, derail colliders, floating origin (M3)

Build:
- Chunk streaming along the corridor to the horizon, freeing beyond `keep_behind`; dirty-chunk remesh when new segments touch a chunk (branches, stubs ending in rock).
- Derail colliders from chunk meshes within ~30 m plus rail capsules; tube colliders removed. The greybox tube code is kept behind a feature flag for debugging.
- Floating origin (§6.4): f64 generation space, rebase at > 1 km, only while OnRail.
- Camera terrain collision by density sampling.
- **Budget target (user, 2026-12-14): big rooms must stream at speed on a much cheaper GPU than the dev machine's.** The field sampling goes hierarchical (test a cube coarsely, refine only cubes that straddle the surface; deep air and deep rock are skipped), chunk priority follows where the cart will be rather than distance, and the round measures triangles, chunk times and frame time against a budget, not only on the RTX 4060 Ti.

*As built (impl-r9, 2026-12-14 → 15; details in §6.1, §6.2, §6.4, §4.6, §10 and `notes/rounds/R9.md`):* all of the above. The tube's colliders are a runtime fallback (terrain off, or a chunk not up at the crash) rather than a feature flag. The cheap-GPU half is numbers-driven on this machine (no second GPU here): ≈ 140–220 k live triangles with the 210 m draw cull, ≈ 5 ms a chunk on one worker thread, uploads ≤ 2 ms a frame, 280 fps uncapped at 960×540 on the RTX 4060 Ti; the `--cell 1.0` preset halves the triangles. The remaining GPU cost is the lamps' point lights and the headlight shadow (R11 decides).

How to test:
- [ ] 10+ minute run with no terrain gaps ahead and stable memory.
- [ ] Branch stubs end in a closed rock wall; the chosen branch continues.
- [ ] The ragdoll collides with rock and rails.
- [ ] Past 1 km and 5 km there is no jitter and the rebase is invisible.
- [ ] The camera never clips into rock in tight tunnels.

Exit: terrain is seamless at speed.

### R10 — Caverns, sky, dressing (M3 done)

Build:
- Cavern blobs placed by the planner; sky carve for open sections (a planner "space" mode until biomes arrive in R11); strata-banded colors.
- Supports: trestle posts and bridges from downward density probes; timber frames every ~4 m in timbered mode; sparse wall lamps (point lights capped near the cart). Rails with real gaps; ties with jitter and missing ties.
- The ballast bed (built in R8 as a smooth trapezoid strip, `track::build_ballast`) made gravelly: jittered ring vertices, narrower strips, loose stones along the shoulders (user, 2026-12-14; levers in OPEN_QUESTIONS "Gravelly ballast"). The bed ends where the floor drops away and the trestles take over.
- One-sided gaps on trestles over cavern voids, so the fall is visible.

How to test:
- [ ] A tunnel opens into a huge cavern; the track runs on a trestle bridge; far walls fade into fog.
- [ ] An open-sky section is bright with the ceiling gone, then back into tunnel.
- [ ] Lamps and timbers appear in tunnels; frame rate holds.

Exit: **M3 complete.**

*R10 fix pane (2026-12-17), after the user's two play-tests (thirteen items, `notes/rounds/R10.md` → "Play-test 2026-12-17" and "Fix pane"):* the hazard curve rule flipped to the outer side (§7.2); timbered stretches carved at 3.75 m with the cap at 3.45 m; hewn-timber sets with girts and knee braces, none past a fork; timber on every grade over 4° and bank over 12°, the bed always tilting with the rails, shoulders 1:2.5 (§6.1, §6.3); the trestle 1.2 m out with the lamps on the cap ends; grounded debris; a plateau over every sky cut (§6.1); unsettled chunks meshed within the frontier budget (§6.2); F8 = the F5 orbit + the note box, Start / Esc leaving either with the chase camera restored (§10).

*R10 fix pane 2 (2026-12-17 night, items 14–22, `notes/rounds/R10.md` → "Fix pane 2"):* the bed's clear zone with its exact-plane floor and the gravel shoulder ending 1.75 m out (A–A5), bed or timber per piece, lamps on the bents, set posts on the probed ground; a 3 m rock clear zone in halls and sky cuts and the note camera marched from the tunnel axis (B); the field no longer copied every step, upload and task budgets, the 1 % low in the log (C); world halls, forks allowed inside (D, §6.1, §6.3, §7).

### R10.5 — The world comes first: fixed halls, aiming, the plain pass (inserted by the user 2026-12-18; **stopped by the user 2026-12-19**, unapproved)

**Stopped:** the hall sites, the map tool and an aiming planner behind `PlanParams.aim` (off) are in the tree; nothing of it is in the game. `notes/PLAN.md` replaces the rest of this round and R10.6 to R10.10, whose texts are kept for the grills to read.

Grilled 2026-12-18 night (`grill-r10-5`; `notes/DECISIONS.md` "the world model"; the plan, the measurements and every test in `notes/rounds/R10.5.md`). The halls come first: they sit at fixed places from the seed and the place alone, level, whether or not a track reaches them; the planner aims the track at them; every metre of track asks the world "rock or air, how far down is the ground" and is carved and dressed from the answer. Rounds R10.5 to R10.10 build it in steps, each with its own pane, play-test and approval.

Build:
- A headless **map tool** first: a seed's halls and planned track from above and from the side; the user looks before the game changes.
- The `World` (Bevy-free): halls on a seeded lattice by region. Most 80–160 m long, 20–40 m wide, 15–40 m tall inside; 1 in 6 a great hall (150–250 m by 60–100 m, 30–50 m tall); 1 in 8 open to the sky (walls to a rim about 45 m over the floor, no lamps). Level floor and roof. None in the first 600 m.
- The density field carves halls from the world, tunnels from the track.
- The planner **aims**: a hall about every 500–900 m of track, a gap up to 1.5 km in about 1 of 10 and never longer. A track passes a hall properly (40 m or more inside, mouths in walls at any angle, 5 m or more under the roof) or keeps 12 m of rock away. The fall inside is the normal slope where the hall is tall enough, flatter (to about 2°) where not. Branches may share a hall. The 1.7 km of track before an open hall keeps out of the 200 m of sky over it.
- This round only: the plain trestle pass, trestles capped at 15 m, helixes kept in rock.
- Deleted: open spans by arc length (`space.rs`'s caverns and sky cuts), hall ownership, the hall keep-out and its waiver, the helix stop-gap, sky cuts as their own kind; the switch, dead-end and side-obstacle rules ask the world by place.

How to test:
- [ ] Same seed, different choices: the same halls in the same places.
- [ ] 24 seeds to 12 km: hall gaps as above, none over 1.5 km; no clip anywhere; every pass fits its hall.
- [ ] The rock near the cart never changes when a piece is planned.
- [ ] Forced pieces zero, the fairness bot clean, the R10 realism checks green; smoothness (meshing per hall, frame budget) reported before and after.
- [ ] The user: halls are level rooms entered through a wall; no hall opens around the cart.

Exit: the user approves the world and the aim.

### R10.6 — Dressing by what is around

Build: the dressing asks the world per metre (tunnel floor, air, a hall floor close below). It changes at the hall's wall, mid-piece. In rock: gravel up to 8° of slope and 12° of bank, timber stacks elsewhere, no run under 20 m ("gravel or timber per piece" and "a piece near a hall is all timber" are dropped). Touch-down from a trestle to the hall floor, the cutting out of a hall, the pass on the floor.

How to test:
- [ ] No gravel over air, no trestle frame in rock, no run of gravel or stacks under 20 m; posts on the ground.
- [ ] The user: the change at a hall's wall reads as built; a track on a hall floor and a cutting look right.

### R10.7 — Tall trestles and wall brackets

Build: trestles to 25 m with storeys of X bracing. Track within about 4 m of a hall wall and more than 8 m over the floor rides on timber brackets out of the wall; the planner may lay such a run.

How to test:
- [ ] No frame over 25 m, every storey braced; every bracket's foot in rock.

### R10.8 — The helix tower

Build: a helix in a great hall on a timber core inside the spiral with arms out to each turn (user, 2026-12-18); elsewhere a helix stays a spiral in rock, 12 m from any hall.

How to test:
- [ ] No timber in the cart's envelope on any turn; a helix is wholly in a hall with a tower or wholly in rock.

### R10.9 — Timbered zones

Build: timbered tunnel as patches of the world 150–400 m across covering a third of it, from the seed (not odometer stretches); the wider bore and "a frame only under rock" as now. The last of `space.rs` goes.

How to test:
- [ ] Two branches side by side are both timbered or both bare; about a third of tunnel timbered.

### R10.10 — Merge-ins and the runaway cart

To be grilled when it opens (user, 2026-12-18): behind a Trap's dead end a new track starts and merges into the player's, with a runaway cart timed to meet the run. Merge-ins are grown backwards from the merge frog (5.5), not rideable; R12 keeps the other phantom tracks. Two rideable branches rejoining is a later step.

### What is left: `notes/PLAN.md` (2026-12-23)

**The rounds still to build, their order and what each one ends in are in `notes/PLAN.md`.** It replaces R10.6 to R10.10 above, T1 and R12 below, and the rounds W2 to W5 that stood here. The world it builds is `notes/rounds/W2-third-look.md` ("places with crews"), and what it must keep is `notes/rounds/W-requirements.md`. In short: every spot is known from the seed and the place; the rock is divided into places, each dug by a crew with its own habit; other people's lines only pass through, links between them are your choices; the rock is opened last; the track is always held up. W1 (the Field Guide chapter, the supports, the test yard) is finished: `notes/rounds/W1.md`.

The texts below stay as briefs for the rounds that take them over, changed as the plan says.

### T1 — Track variety (folded into the plan 2026-12-23; kept for its ideas and the user's words)

The user, 2026-12-13, after approving R7: *"I like all your ideas for new track pieces, but I mostly see them as experiments... except the variety of switch tracks, that's exactly what I was thinking. We'll want those and also a variety or at least more variation amongst the track pieces we already have, tighter curves... and combination track pieces if you can come up with any. I also think that we should attempt to work the obstacles more into the voxel system as we go, but that can be something I am more hands on with."* Slotted after R10 so new shapes read against real rock and caverns; the switch and parameter work does not depend on terrain and can be pulled earlier if the user asks.

Build, in priority order:
- **Switch variety (the user's main ask).** Beyond R5's wye and left / right turnouts: a **three-way** (left, straight, right off one frog, or two frogs a few metres apart), a **switch inside a curve** (one branch keeps the arc, the other tightens or opens it), a **crossover**: a second line runs beside yours for 60–150 m and the switch swaps you onto it before the lines split, a **switch on a grade** (the fork at the top or bottom of a drop), tight forks (≈ 60 m radius) next to the 120 m ones, and varied spacing between switches. Every form keeps the R5 / R6 rules: ≤ 1 Trap per switch, no Trap on the lagging-lean side, the tell from the frog, fair `T_react`. Banked switches need a carry-the-bank piece family first (OPEN_QUESTIONS, impl-r5); do them only if that family lands.
- **More variation among the existing pieces.** Today every piece draws its parameters independently from ranges that scale with `d` (an arc's radius is 60–160 m at the start and 25–70 m at `d` = 1, `D` = 3 km, so curves already tighten with distance). Add a **stretch character** drawn per 200–400 m (tight-and-twisty, long sweepers, steep-and-fast, flat-and-switchy) that biases the piece weights and shrinks the ranges, so stretches feel different from each other rather than being an even mix; widen the angle, length and bank ranges; let `R_min` and the tightest radius be real `d`-driven knobs on F2 (today the planner's floor is 8 m and the draws never approach it). Biome `track` ranges (R11) then layer on top.
- **Combination pieces.** Candidates, each a single piece with its own rates so the existing invariants (clearance, `R_min`, helix rule, speed band, curve survivability, airborne-only-on-straights) apply: a **drop into a tight curve**, a **banked helix with a drop inside it**, a **crest with yaw** (S-bend over a hump, no airtime), a **switchback** (two 180° arcs in opposite directions with a grade between, down a shaft), an **adverse-bank exit** off a sweeper (the bank flips sign over the ease), a **helix that ends at a switch**. Keep the ones that pass the fairness bot and read well; drop the rest.
- **Experiments (not promised; prototype one at a time, keep only if it reads):** vertical pieces (a sheer drop with a lift or chain hill, switchback shafts), landing on a lower track off a crest or broken bridge, the **stray cart at a level crossing** (§17), rickety or collapsing trestles, a turntable, **pacing profiles** (the lull-then-burst attention-span mode of §17, a pure speed-run profile).
- **Loops through a hall (user, 2026-12-17).** With halls fixed in the world (R10 fix item 16: a hall is a volume any track inside gets the hall treatment of, rails at least 2 m over its floor), the planner learns to bring the track back through a hall it has left, on purpose: a helix or a pair of sweepers behind the wall, re-entering lower or higher through the far wall, within the fairness and horizon rules. Forks are allowed on the trestle inside a hall. *(Built in R10 fix pane 2: the world halls themselves, `minecart_gen::halls`; a loop that comes back through a hall planned earlier is classified by the hall map like any other track inside it. What T1 adds is the planner steering into it.)* *Planner rule since 2026-12-18 (`Planner::hall_swallows`):* a hall is carved when its piece is planned, 250 to 550 m ahead of the cart, so a piece in a cavern span is rejected where its hall would come within 12 m of any track from the 700 m before it by arc length (its own approach excepted; waived where no other piece is legal): a hall never opens over the tunnel the cart is riding in. A planned loop has to be planned with its hall for the same reason. *Helix stop-gap (2026-12-18 night):* a helix places no hall (`HallMap::take`; a cavern span on it is a spiral tunnel) and none is planned within 60 m of a sky cut (`HELIX_SKY_KEEP`): a hall carved around one turn took the turns above and below. **Next round (user, 2026-12-18): halls become fixed places of the world the track is planned through; see `notes/DECISIONS.md` "night" and `notes/OPEN_QUESTIONS.md` "the world model".**
- **Obstacles into the voxel system (the user hands-on).** R7's beams, rock spurs, rockfall boulders and buffer stops are flat boxes. As the voxel world arrives (R8–R10), move them toward the terrain: rock spurs as density features that bulge from the wall, rockfall boulders as carved debris with the dead-end rubble, beams as the biome's timber frames, so the obstacle reads as part of the mine rather than a prop on a tube. The R7 collision rectangle stays the truth; the mesh follows it. Propose options and screenshots to the user before choosing; they want to steer this one.

How to test:
- [ ] Every new switch form appears in a 60-seed plan with the right route labels and ≤ 1 Trap; the fairness bot (60 seeds × 2 modes) is still clean through them.
- [ ] Two runs of the same length feel different stretch by stretch (character changes are visible: a twisty stretch, then sweepers, then a steep one).
- [ ] Curves are visibly tighter by 3 km than at the start; the tightest radius is an F2 knob.
- [ ] Each kept combination piece passes the invariant sweep and the bot; the gen golden refreshes deliberately.
- [ ] The user names at least one stretch they would not have seen before T1.

Exit: the user says the track has variety.

### R11 — Biomes, lighting, post-processing (M4; the plan's `regions`, its lamps in `mine-7`)

Build:
- `BiomeDef` RON files for the seven starter biomes, Markov chain, 300–900 m lengths, 60 m blends; generation parameters switch at piece boundaries.
- Lighting modes: Dark (lantern spot with shadows plus lamps) and Sun (directional light with cascaded shadows and a sky clear). HDR, bloom, tonemapper, per-biome `DistanceFog`. HUD shows the biome name on entry.
- `wave(biome)` feeds the intensity (§7.5).
- Lamp dressing (user, 2026-12-17): the wall and post lamps get a real shape with the bloom pass (bracket or hook, cage or glass, chain or hanging lantern, sized to the 0.3 m timber); the user's play-test notes say which.

How to test:
- [ ] Biomes change every few hundred meters with a smooth palette and fog blend; names show on the HUD.
- [ ] Timbered Shaft is lantern-lit; Magma Vents glow with bloom.
- [ ] Spike biomes are visibly harder than calm ones.
- [ ] Editing a biome's RON changes the next run.

Exit: each biome is recognizable at a glance.

### R12 — Phantom tracks (gone 2026-12-23: every line is real and can be ridden)

Build: parallel runs across caverns, crossovers above or below with a bridge or tunnel, merge-ins through a `Merge` frog generated backwards from the frog (§5.5). All carved into terrain, none simulated.

How to test:
- [ ] Other tracks are visible across caverns.
- [ ] A track crosses over or under yours.
- [ ] A track merges into yours from behind with a visible frog.
- [ ] None of them affect the sim; the clearance test still passes.

Exit: **M4 complete.**

### R13 — Gems and scoring (M5 done; the plan's `gems`)

Build: vein material in the density and material field, emissive crystal clusters on surfaces, closest-approach scoring with falloff and speed factor, floating "+N", `ρ` scaling both gem and hazard density, HUD score polish, real score on the score card. (The chime arrives in R15.)

How to test:
- [ ] Rich branches glitter and are harder.
- [ ] Passing close to a cluster scores more than passing far; each cluster scores once.
- [ ] Score on the card equals distance plus gems.

Exit: **M5 complete.**

### R14 — Menus, seeds, high scores (M6 done; the plan's `menus`)

Build: main menu (random seed or enter a code, word or base32), pause menu, high scores per seed and overall with `directories` + RON, score card shows the best for the seed.

How to test:
- [ ] Enter a code, play, crash, see the score saved.
- [ ] Relaunch shows the record.
- [ ] The same code in another launch gives the same mine.

Exit: **M6 complete.** Persistence works across launches.

### R15 — Audio (M7; the plan's `sound`)

Build: audio crate decision, clatter loop, tie ticks, screech, impacts, gem chime, per-biome ambience, volume setting.

How to test:
- [ ] Clatter pitch and rate rise with speed; tie ticks match the visible ties.
- [ ] Screech rises when leaning wrong, two-wheeling and braking.
- [ ] Landing, clatter and crash clunks; gem chimes vary by color.
- [ ] Ambience changes with the biome; the volume setting works.

Exit: audio communicates speed and risk.

### R16 — Particles, polish, settings, release builds (M7 done; the plan's `polish`)

Build: sparks, dust and drips; camera shake and crash camera polish; settings menu (bindings, volume, balance indicator toggle) persisted; release profile; macOS release build verified by the user, Windows and Linux builds at least compile (`cargo check --target` or CI).

How to test:
- [ ] Sparks on two-wheeling, braking and clatter; dust on landings; drips in wet biomes.
- [ ] Rebind a key, change the volume, toggle the indicator; all persist across launches.
- [ ] Release build holds 60 fps on the user's machine through a 15-minute run without a software crash.

Exit: **v1 complete.** The spec is done; this pane spawns nothing.
