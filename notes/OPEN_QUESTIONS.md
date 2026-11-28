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
