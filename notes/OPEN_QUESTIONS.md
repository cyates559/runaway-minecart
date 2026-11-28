# Open questions (non-blocking)

These are parked here so they don't hold up the current phase. Promote one to the spec or DECISIONS.md once it's decided.

- These are already listed in SPEC.md §17: branch reconvergence, pump/forward lean, rider, ore spill, destructible terrain, daily seed, music, mobile, and whether the balance indicator is on by default.

## Parked by review-1 (2026-11-27)

- **Camera target at an unresolved switch:** §10 looks ahead along "the track"; before the choice there are two. Default: continue along the trunk tangent (or the midpoint of the two branches) until the frog. impl-r5 picks.
- **Audio wording:** §13 says "small samples modulated in real time" while DECISIONS says "procedural SFX only". Decide at R16 whether SFX are synthesized or sample-based; both are "no music".
- **Rolling backward edge cases:** rolling back through a frog puts the cart on the trunk (fine); rolling back over a gap does whatever the physics does. Accept until a play-test says otherwise.
- **Two-wheel angle on straights:** with `h = 0.55`, the steady two-wheel roll is small on straights. If it reads as too subtle, lower `h` or raise the visual sway. R2 tuning.
- **Pillar wording:** §1 says "no scripted fail checks", but `φ_fail`, the obstacle polygon test and `rail_catch` are threshold checks. They are geometric consequences, not scripts, but the wording could be softened.
- **Stub visibility in caverns:** a 60 m stub may be fully visible in a huge cavern and end in a wall mid-air. R10 may need stubs to end in a collapsed-trestle rubble pile instead of rock when there is no rock to end in.
- **Spec §5.3 clearance for stubs:** stubs stay in the clearance hash forever; fine for memory, but a later track may want to pass where a stub's tunnel was carved. Accepted.
- **CI for Windows/Linux:** R17 only requires those builds to compile. Real testing on those platforms is out of scope unless the user has machines.

## Parked by review-2 (2026-11-27)

- **R9 is the most likely split:** streaming + branch remesh + derail colliders + floating origin + camera terrain collision. Floating origin touches every system (camera, planner coordinates, Avian, ghost recording). If impl-r9 splits, floating origin is the natural second half.
- **Keyboard two-wheeling:** holding the balance needs `u ≈ 0.75–0.85` (`y ≈ b + h·tan φ`), which on a ramped key means tap-modulating. If R2 finds it unholdable on keyboard but fine on a stick, options are a slower ramp near full lean, a "half lean" modifier key, or `k_assist`. R2 decides.
- **Steep banks:** tipping inward on an over-banked curve needs a bank of ~50°+ at low speed with the current `h/b`. Either accept that over-banked tips are rare and velodrome-like (fits the "weird infinity mine"), or lower `h`. Tuning, not spec.
- **Cross-platform seed sharing:** `sin`/`cos`/`exp` in generation can differ in the last ulp across OSes and CPUs, which could flip a clearance decision and give a different mine for the same seed on Windows vs macOS. If sharing seeds across platforms matters, use a deterministic math crate (`libm`) in `minecart_gen`. Accept for v1.
- **Chunk-hash determinism test (§14):** chunk contents depend on which segments existed when the chunk was meshed. The test should hash chunks in their final (fully remeshed) state, or mesh them after planning to a fixed distance.
- **`lateral_tol` name:** §4.5 uses it for both the lateral miss and the "below the rails" miss on landing. Rename to `land_tol` or split it when R3 implements landing.
- **Tube frame under bank:** should the greybox tube follow the banked frame or only yaw/pitch (level floor)? impl-r1 picks; level floor looks less odd on sweepers.
