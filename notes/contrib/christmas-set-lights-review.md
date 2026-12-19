# Review of pull request #2: Christmas lights on the tunnel sets (December only)

Reviewed 2026-12-18 on Gaia at Carsen's request (*"lets review the code and the performance. if there's any minor optimizations we can make them"*). Contributor: Haley (haldape), branch `christmas-set-lights` (`a5c7050` the code, `eeac1b8` the notes).

**Recommendation: merge `pr-2-review`** (her two commits, main, and the review's commit). No bug found. Carsen has not played it yet.

## Checks

- The pull request merged with main (`fb8da98`): no conflicts, the whole gate green. GitHub had run no checks on the pull request, so the local gate is the only one.
- App crate only; `minecart_gen` and `minecart_sim` untouched; no new dependency; no point lights, no shadows; nothing per frame; nothing at all outside December.
- "No bulb in wood" was also checked against the girts as they really run to the neighbouring sets (her test uses straight ones): 176 girts over 3 km of three seeds, no bulb vertex inside.
- The screenshots carry no personal metadata.

## Cost (dev test profile, 3 km each of seeds 7, 1 and 13466426571386268339, with the rock field)

| | As submitted | After the review |
|---|---|---|
| Building the lights of a chunk that has a lit set, average per seed | 1.63 to 1.76 ms | 0.80 to 1.16 ms |
| The same, worst chunk | 3.13 ms | 2.14 ms |
| Triangles in the worst 260 m of track | 175,674 | 167,625 |

The build runs on the main thread, one chunk a frame, beside about 1.7 ms for the rest of an average chunk. Six draws per chunk with a lit set; 16 such chunks at most in 260 m, so up to 96 draws. Frame rate in a window was not measured.

## What the review changed

1. Colours are converted to linear once, not once per triangle, and a bulb's rings are computed once, not twice. The vertices and colours are bit-identical (hashed before and after).
2. Each bulb's base cap is gone: three triangles, always hidden against the wider socket.
3. `set_solids` uses the brace and girt sizes of `frames.rs` instead of copies of the numbers.
4. The test that runs the December-only code in every month covers the set lights too, and `bench_track_chunk_builds` has a "set lights" row.

## Left for Carsen

- **Triangles.** In a long timbered stretch the string is about as many triangles as the whole scene was in R9 (140,000 to 220,000, SPEC §18). It casts no shadow, so it should be cheap on Gaia, but a weak laptop GPU is the place to watch. The lever is not drawing the 1.2 cm wire past some distance; that changes the look, so it was not done.
- **Not worth changing:** the lit-set check asks the rock field again after the frames and lamps did, on one set in five only.
- **R10.9** moves timbered stretches from the odometer to places; the lights follow `set_stands` and need no change of their own unless the lamps' spacing rule moves (a test goes red then).
- On merge: her decisions into DECISIONS as one entry, and a Notepad line if wanted.

## For tomorrow (Carsen, 2026-12-18 night)

Not merged yet; Carsen has more thoughts. His first: *"making this a thing that can be disabled for slower pcs"*. Not built; to be grilled first.

- This is a setting for speed. It does not undo Haley's "December only, no exceptions", which is about showing the lights outside December.
- Open: the set lights only or the cart's string too; a player setting in the pause menu or a dev knob on F2 (`GraphicsSettings`); on or off by default; whether a change applies at once or only to track built after it.
- A milder option to weigh beside it: keep the bulbs and stop drawing the thin wire past some distance.
- Unmeasured: frame rate with and without the lights, on Gaia and on a slow machine.
