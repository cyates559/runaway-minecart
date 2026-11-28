# Minecart — Game Spec

An endless, procedural, physics-driven minecart run through a strange, never-ending mine. You lean left and right to take switches, ride on two wheels over broken rails, duck past obstacles, and keep from tipping over in curves. Score comes from distance plus the gem veins you pass. Everything is low-poly and flat-shaded, with no textures.

Engine: **Rust + Bevy** (pin the latest stable at project start) with **Avian 3D** for free rigid bodies. Targets: **macOS, Windows, Linux**, keyboard plus **gamepad**.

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
4. A crash (tip-over, obstacle hit, falling through a gap, missed jump, or being hit by a runaway cart) triggers a **slow-mo ragdoll**, then a **score card** with *Retry seed* / *New seed*.
5. High scores and the best run's **ghost** are saved per seed.

---

## 3. Controls

| Action | Keyboard | Gamepad |
|---|---|---|
| Lean (analog axis `u ∈ [-1, 1]`) | A/D or ←/→ (ramped) | Left stick X (proportional) |
| Brake (analog `b ∈ [0, 1]`) | S / ↓ / Space | Right trigger |
| Pause | Esc | Start |
| Quick restart (score card) | R / Enter | A |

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

Each track sample stores the position `p`, tangent `t`, up `n_up` (which includes the designed bank), right `r = t × n_up`, curvature vector `κ`, and arc length `s`.

**Specific force** (what the cart "feels" in its own frame):

```
a        = (dv/dt) t + v² κ                 // track acceleration
f        = g_vec − a                        // specific force
f_t = f·t,   f_r = f·r,   f_u = f·n_up
```

- If `f_u ≥ 0` (nothing pressing the cart into the track), the cart lifts off and goes **Airborne**. Hitting a crest too fast produces airtime naturally.

### 4.3 Roll: a 2-D rigid body in the cross-section

The cart's cross-section is a rigid body that pivots on whichever rail it is resting on.

- Gauge half-width `b`, center-of-mass height `h` above the rail plane, and a lateral **weight shift** `y` that the player controls.
- Roll angle `φ`: `0` means all four wheels are down. `φ > 0` means the left wheels are lifted (pivoting on the right rail), and `φ < 0` is the mirror case.
- Weight shift dynamics are a spring-damper toward the target: `ÿ = k_w (u·y_max − y) − c_w ẏ`. This gives inertia and overshoot.
- **Roll dynamics:** when the cart is on two wheels, it pivots about the contact rail at `(±b, 0)`.
  - The center of mass sits at `c(φ) = R(φ)·(y ∓ b, h)` relative to the pivot.
  - `I_pivot φ̈ = m · cross2(c(φ), (f_r, f_u)) − c_roll φ̇`.
- **Rails are one-sided constraints.** Each rail stops that side from dropping below the rail plane. When `φ` crosses 0, the side that comes down lands with low restitution (this triggers a clatter SFX and camera shake), and the pivot switches rails.
- **Tip-over:** fails when `|φ| > φ_fail` (≈ 45°, tunable). Past the point where the center of mass is above the pivot, gravity carries the cart over, so this fail emerges naturally.

Leaning into a curve moves `y` toward the inside, which balances the moment from `f_r`. Under-banked curves taken fast need an inward lean. Over-banked curves taken slow need an outward lean. Nothing here is a special case.

### 4.4 Along-track speed

```
m dv/dt = m (g_vec · t)                       // gravity along the track
        − c_rr · N · k_2w · sign(v)          // rolling resistance; k_2w < 1 on two wheels (risk/reward)
        − c_scrub · |M_unbalanced| · sign(v) // flange/wheel-load scrub from unbalanced roll moment
        − c_drag · v|v|                      // air drag
        − μ_brake · b · N · sign(v)          // brake shoe; needs normal load N = m·|f_u|
```

- `M_unbalanced` is the roll moment that the rails must resist while all four wheels are down. **Leaning correctly in a curve → less scrub → faster.** Leaning wrong → slower. This is how leaning affects speed.
- Riding on two wheels slightly reduces rolling resistance. It's faster, but riskier.
- Braking has no effect while airborne, because there is no normal load.
- `v` may go negative, which means the cart rolls backward (see 7.6).

### 4.5 Airborne

- Point-mass ballistic motion plus free roll, with `ω` carried over.
- **Landing:** if the trajectory meets the track continuation within `lateral_tol` and `|φ| < φ_land`, the cart reattaches. Normal velocity is lost, tangential velocity is kept, and the impact is reported to SFX and camera. Otherwise it goes to **Derailed**.

### 4.6 Derailed (Avian)

- Spawn a `RigidBody::Dynamic` cart with the current linear and angular velocity. Wheels detach as separate bodies, plus a small number of rock and timber debris pieces.
- Build trimesh colliders from terrain chunk meshes, but only for chunks within ~30 m of the crash point at the moment of the crash.
- Slow-mo with `Time<Virtual>` at 0.25× for ~1.5 s, then ease back, then show the score card.

---

## 5. Track generation

### 5.1 Representation: turtle integration

Tracks are generated by **integrating rate functions** (yaw rate, pitch rate, bank angle) over arc length, not by fitting splines:

- Each sample is `Δs = 0.25 m` apart. This guarantees arc-length parameterization and smooth curvature.
- Position is interpolated between samples with Hermite interpolation. Frames are interpolated with slerp.
- A track is a **graph**: `Segment { id, samples, features, start_node, end_node }`. Node types are `Continue`, `Switch(1→2)`, `Merge(2→1)`, `DeadEnd`.

### 5.2 Pieces

The planner chains pieces. Each piece sets rate functions with clothoid-style easing at both ends, so curvature is continuous:

- **Straight**, **Arc** (radius, angle), **S-bend**, **Helix** (descending spiral), **Drop** (steep pitch-down), **Crest** (pitch up then down, airtime bait), **Banked sweeper**, **Adverse-bank curve** (bank against the turn, forcing a lean).

Parameter ranges come from the current **biome** and **difficulty**.

### 5.3 Planner

The planner runs ahead of the cart to a **horizon** (≈ 250 m of track, or 8 s at the predicted speed, whichever is larger).

- **Predicted speed** comes from energy conservation along the planned profile, with estimated losses. This is used to enforce reaction-time rules (7.1).
- **Clearance:** a spatial hash of all track samples. A piece is rejected if it comes within `clearance` (≈ 6 m) of an existing track, unless it is an intentional crossover with vertical separation ≥ `clearance` (which gets a bridge or tunnel) or a merge.
- **Global descent bias:** average pitch is slightly negative and steepens with difficulty. Per-biome climbs are allowed, so stalling is possible. If tuning shows that a steeper gradient makes the game too hard, reduce friction over time instead (`friction_scale(d)`).

### 5.4 Switches and branches

- At a switch, the two branches start tangent to each other and separate laterally (one goes left, the other right). **Neither branch is marked as the default.**
- **Choice rule:** at the frog, the lean signal is `L = y / y_max`.
  - If `|L| > deadzone`, the cart takes the branch on that side.
  - Otherwise it's a **seeded coin flip**: `hash(seed, switch_id) & 1`. Not leaning is a gamble.
- **Branch kinds** are chosen by the planner, weighted by difficulty:
  - `Safe`: calm, few gems.
  - `Rich`: many gems, more hazards.
  - `Fast`: steep, tight.
  - `Trap`: dead end or collapsed track, ending in a crash.
- Both branches are planned to the horizon. After the choice, the unchosen branch keeps generating only until it is out of view, then ends inside the rock (the tunnel narrows to a closed wall behind fog). It is then pruned.
- **Stable IDs:** `segment_id = hash(parent_id, branch_index)`. The same seed and the same choices always produce the same mine. Ghosts depend on this.

### 5.5 Phantom tracks (connectivity)

These are decorative tracks generated with the same piece generator, but they carry no simulation and no hazards:

- **Parallel runs** visible across caverns.
- **Crossovers** above or below on trestles, or in their own bored tunnels.
- **Merge-ins:** a phantom track joins the player's track from the side through a merge frog. The player can't reach it, because it comes from behind.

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

- The track's **clearance envelope** (the cart's swept volume plus margin) is guaranteed empty. Noise is clamped near it.
- Each chunk stores the list of segments that touch it. When a new segment is added (for example a branch extension or a crossover), the chunks it touches are marked dirty and remeshed.

### 6.2 Meshing: marching tetrahedra, flat-shaded

- **Chunks:** 32³ cells with `cell_size ≈ 0.75–1.0 m` (tunable). Large facets are the look.
- Each cube is split into 6 tetrahedra (Freudenthal/Kuhn split), so there is no cubic grain.
- **Flat shading:** vertices are not shared, and each triangle has its own face normal.
- **Per-triangle color:** `palette(biome, material, strata(y)) + small hash(face_centroid) jitter`. Optionally darken by a cheap AO estimate (density sampled a short distance along the normal), baked into vertex color.
- Material: `StandardMaterial` using vertex colors, high roughness, no textures.
- Meshing runs on `AsyncComputeTaskPool`, with a per-frame budget for uploading results.
- **Streaming:** only chunks inside the track corridor (and inside cavern bounds) are generated. Everything else is never visible, so it is never generated. Chunks are freed once they are well behind the cart.

### 6.3 Track dressing

- **Rails:** a low-poly profile extruded along the samples, with gaps cut where features remove a rail.
- **Ties:** instanced meshes every ~0.6 m, with slight jitter and occasional missing or broken ties as visual tells.
- **Supports:** where the track is above the floor, the density is sampled downward and trestle posts are placed. In caverns these become full trestle bridges. In timbered biomes, timber frames are placed every ~4 m.
- **Wall lamps:** sparse point lights mounted on timber frames.

### 6.4 Floating origin

Runs are endless and keep going deeper, so f32 precision would eventually break down.

- Generation uses **f64 world coordinates** (or i64 chunk coordinates plus an f32 offset).
- When the cart is more than 1 km from the render origin, all entities are rebased. A `WorldOffset` resource keeps the mapping to generation coordinates.

---

## 7. Hazards

### 7.1 Fairness rule (enforced by the planner)

Each hazard has a **tell**: a visible cue such as a missing rail, a buffer stop, rubble, a beam silhouette, or a broken-tie pattern. The planner only places a hazard if its tell is within the line of sight for at least `T_react(d)` seconds at the predicted speed before the point where the player must act.

- `T_react` goes from **3.0 s down to 1.2 s** as difficulty rises.
- Line of sight is checked with a coarse ray against the planned density, plus a track-curvature check.

### 7.2 Catalog

| Hazard | Mechanic (physics, not scripts) | Avoid by |
|---|---|---|
| **Tight curve** | Large `f_r` produces a tipping moment | Brake and/or lean inward |
| **Adverse bank** | Bank against the turn | Lean harder inward |
| **One-sided gap** | One rail is removed over `[s0, s1]`, so that side's constraint is gone. If those wheels are down, the cart rolls into the gap | Lean the other way onto two wheels before `s0` and hold until `s1` |
| **Full gap** | Both rails are removed, so the cart goes airborne | Arrive fast enough to clear it (always placed on a descent with a lip) |
| **Crest** | Speed makes `f_u ≥ 0`, causing lift-off | Brake before it, or land cleanly |
| **Side obstacle** | A low beam or rock spur on one side, defined as a rectangle in the cross-section over `[s0, s1]`. The cart's cross-section polygon (rotated by `φ`) is tested against it every tick | Two-wheel away from it |
| **Center block** | A rock on the track or a collapsed section | Choose the other branch at the switch before it |
| **Dead-end branch** | A buffer stop, or the rails end at a rubble pile | Take the other branch |
| **Runaway cart** | See 7.6 | Don't roll backward for long |

### 7.3 Composition

Hazards are planned as **features** on segments. At higher difficulty they chain together: for example a one-sided gap on the left immediately followed by a side beam on the right, so the player has to flip their lean in time.

### 7.4 Gem coupling

Each segment has a **richness** value `ρ ∈ [0, 1]`. Gem vein density and hazard density both scale with `ρ`. The player should be able to see that a gem-rich branch will be harder.

### 7.5 Difficulty curve

```
d(dist)   = 1 − exp(−dist / D)                // slow rise toward 1, never reaches it
intensity = d · wave(biome)                   // calm biomes pull it down, intense biomes push it up
```

Difficulty controls: descent bias (speed creep), `friction_scale` (decreasing), `T_react`, hazard spacing, trap probability, and the probability that a switch has a `Safe` branch at all.

### 7.6 Rolling backward

- If `v < 0` for more than `T_back` (≈ 3 s), a **runaway cart** spawns behind the player on the same track and closes in. Contact crashes the player.
- Gives a reason not to stall, and fits the theme.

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
| Sunlit Quarry | Open sky, pale stone terraces, bright | Calm |
| Abyss Trestles | Huge dark cavern, long bridges, one-sided gaps | Spike |
| Crystal Grotto | Glowing gem-rich walls, high richness | Spike |
| Magma Vents | Red/black, emissive cracks, steep drops | Spike |
| Fungal Hollow | Teal/purple bioluminescence, winding | Medium |
| Frozen Seam | Blue-white, low friction (fast), adverse banks | Medium |

---

## 9. Rendering and look

- **Lighting:**
  - A cart **lantern** spot light with shadows. It is the primary light source in dark biomes.
  - Wall lamps are point lights. Keep the count capped near the cart.
  - Gems are emissive.
  - Sun biomes use a directional light with cascaded shadows and a sky-color clear.
- **Post-processing:** HDR, bloom (gems, lamps, magma), a tonemapper such as AgX or TonyMcMapface, and `DistanceFog` tinted per biome. Fog also hides the generation horizon.
- **Particles:** wheel sparks (two-wheeling, braking, clatter), dust on landings, drips. Keep them simple, either a GPU particle crate or instanced quads.
- **Cart:** a low-poly flat-shaded tub with 4 visibly spinning wheels and a lantern mount. The visual roll is `φ`. Add a little extra visual sway from `y` so the weight shift can be read.
- **Ghost:** a translucent, unlit cart in a cool tint.

---

## 10. Camera

- A **spring-arm chase camera** that targets a point ahead of the cart on the track (`s + lookahead(v)`), so curves and switches are visible early.
- **Field of view** widens with speed.
- The camera's roll follows `φ` partially (≈ 30%), damped.
- **Terrain collision:** sample the density along the arm and pull the camera in if it would end up inside rock. In tight tunnels it rides lower and closer.
- **Shake:** from clatter impacts, landings and crash.
- **Crash camera:** detaches, orbits slowly around the ragdoll, and keeps it in frame.

---

## 11. Scoring

- **Distance:** 1 point per meter along the chosen path.
- **Gems:** gem **clusters** are crystal meshes attached to terrain surfaces where the material field says "gem vein". They are not pickups on the track. Each cluster is scored once, at the cart's point of closest approach:
  `points = value · falloff(closest_distance) · speed_factor(v)`
  Scoring pops a small chime and a floating "+N" near the cluster.
- **HUD:** distance, score, speed, a subtle lean/balance indicator (optional, can be toggled), and the current biome name shown briefly when entering it.

---

## 12. Seeds, persistence and ghosts

- **Seeds:** a `u64` seed, shown as a short word or base32 code that can be shared.
- **Determinism:** all randomness is a hash of `(seed, stable_id, purpose)` using SplitMix/xxhash style mixing. There are no shared RNG streams, so generation order never matters.
- **High scores:** saved per seed and overall, stored with `directories` + RON in the platform data directory.
- **Ghost:**
  - Recorded at 30 Hz: generation-space position, rotation, `φ`, and branch choices.
  - Played back as transforms rather than re-simulated, so ghosts survive physics tuning changes.
  - Only shown while the player is on the same branch path as the ghost. It fades out where they diverge.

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
│   │   ├── density.rs         density + material field
│   │   └── mesh/              marching tetrahedra, flat-shaded mesh buffers
│   ├── minecart_sim/          pure Rust — cart OnRail/Airborne sim, deterministic, testable
│   └── minecart/              Bevy app
│       ├── plugins/ track_render, terrain_stream, cart, derail (avian), camera,
│       │            lighting, biome_blend, scoring, hud, ghost, audio, input, menus, persist
│       └── assets/biomes/*.ron
```

- Keeping generation and simulation as Bevy-free crates lets them be tested headlessly and fuzzed across seeds.
- Bevy runs the simulation in `FixedUpdate` at 120 Hz. Rendering interpolates between fixed steps.
- Dev-only: `bevy-inspector-egui` / `bevy_egui` **tuning panel** for every physics constant (live), plus debug gizmos: track frames, specific-force vector, center of mass, the clearance envelope, and hazard tells with reaction-time lines.

### Testing

- **Determinism:** the same seed plus the same choices must produce identical segment hashes and chunk hashes.
- **Track continuity:** no curvature jumps above a threshold, and the clearance invariant holds.
- **Physics:** the tip threshold on a flat curve matches the analytic `v²κ·h > g·(b ∓ y)`. Removing one rail with a neutral lean makes the cart fall. The two-wheel line clears a one-sided gap.
- **Fairness bot:** a headless sim runs N seeds with a simple look-ahead AI. It reports every death where the tell was visible for less than `T_react`.

---

## 15. Milestones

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
   - Phantom tracks, crossovers, merge-ins.
5. **M5: Gems and scoring**
   - Vein material, crystal clusters, closest-approach scoring.
   - Richness coupled to hazards, HUD polish.
6. **M6: Meta**
   - Seeds and sharing, local high scores, ghost record and playback, main and pause menus.
7. **M7: Audio and polish**
   - Procedural SFX, particles, camera shake, crash camera, settings menu (bindings, volume, toggle for the balance indicator).

---

## 16. Starting tuning values (all live-editable)

| Constant | Start |
|---|---|
| Gauge half-width `b` | 0.45 m |
| Center-of-mass height `h` | 0.55 m |
| Max weight shift `y_max` | 0.35 m |
| Weight spring `k_w` / damping `c_w` | 40 / 9 |
| Fail roll angle `φ_fail` | 45° |
| Rolling resistance `c_rr` | 0.012 |
| Two-wheel multiplier `k_2w` | 0.8 |
| Drag `c_drag` | 0.0025 |
| Brake `μ_brake` | 0.35 |
| Switch deadzone | 0.25 |
| Start descent | −3° average |
| Reaction time `T_react` | 3.0 s → 1.2 s |
| Difficulty scale `D` | 3000 m |

---

## 17. Deferred / open questions

- **True branch reconvergence:** two playable branches that rejoin. This needs a Hermite bridge solver between two planned endpoints. Not in v1, where merges come from phantom tracks.
- **Pump / forward-back lean** for gaining speed.
- **Rider character:** visible lean, plus ragdoll ejection on a crash.
- **Ore in the cart** that spills on hard turns.
- **Destructible terrain:** crashes carving into the voxels.
- **Daily seed**, **music**, **mobile/touch**.
- Whether the **balance indicator** HUD ships on by default, or whether the cart's visible roll is enough.
