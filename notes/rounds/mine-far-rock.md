# The flicker, and no more rock than the budget (side pane `mine-far-rock`)

Brief: `night-panes.md`, "`mine-far-rock`". Opus 5.6, high effort. Started 2026-12-25.

## What it was, in plain words

*"seems like as the details come into view they sort of flicker as if there's z-fighting, but it's not z-fighting"* and *"maybe it's the lighting causing the flickering"*. Rock far off is drawn in bigger pieces than rock near by. Over 10 m of the way both sizes are there at once, and two things went wrong meanwhile:

1. **Dots.** The engine gave each whole pixel to one size or the other, in a pattern that stands still on the screen while the picture moves.
2. **Shadows** (from reading the engine's source: `specialize` of the shadow pass runs no fragment shader for opaque things, so nothing is left out there). Both sizes threw their whole shadow from the cart's lamp, one a metre or two in front of the other, so each could shade the other in patches.

## What is built

- **`plugins/blend.rs`**, the material of everything in a place that comes in more than one size, with the game's first two shaders:
  - `blend.wesl`: the picture has four samples a pixel; the two sizes share them out, so a pixel is a mixture of both. Half a sample more goes to every other pixel, like the black squares of a chessboard, and in the next picture to the white ones.
  - `blend_shadow.wesl`: while two sizes are there, what throws the shadow is moved 2 m away from the lamp, so that they shade what is behind them both and not each other.
- With one sample a pixel (`--msaa 0`) it falls back to the engine's dots.
- `examples/speckle.rs` counts dots in pictures.
- **Only what can be seen from the rails is drawn** (`Sights`, begun by `impl-mine-2`), and as fine as 500,000 triangles in view allow. Looked from up to 4 m beside the rails and 2.6 m over them. Farther out than that (`Sights::covers`, about 5 m) everything is drawn, so that a camera zoomed out never sees a hole; it costs triangles there.
- **The pace keys:** Z and X, LB and RB. The mouse wheel is left to `impl-camera`'s zoom, and the keys rest while the camera flies on its own (F5, a note).

## My choices, for the user to say no to

- The chessboard of half steps, swapped every picture. Without it a change goes in four visible steps; with a pattern that stands still there were faint dots again where one size reaches past the other. At a low picture rate (30 a second) it might shimmer faintly.

## Seen and counted

- **Dots, camera at the same nine spots of the cave** (`--views`, line 0, 160 to 360 m, 2.8 m over the rails, 1920 x 1080), share of the picture before and after: 1.02 and 0.05 percent, 1.73 and 0.23, 3.06 and 0.71, 2.29 and 0.14, 0.86 and 0.05, 0.66 and 0.09, 0.38 and 0.03, 0.02 and 0.01, 0.91 and 0.02. What is left is the chessboard, which a single picture shows and the next one turns round. "Before" is the unfinished branch, which changes sizes from about 26 m on, nearer than what the user rode.
- Other settings at 174 m: 2 samples 2.12 percent, 8 samples 0.08, 1 sample 3.10 (the engine's dots). No errors.
- **Budget:** at most 475,000 triangles in view in the cave, 492,000 in the chasm, 477,000 in the shaft, wherever the rider looks. A test for each (`plugins/place.rs`).
- **Nothing in plain sight is hidden** (`place_lap`, all three places): of 960,000 looks that end on rock at most 20 find it hidden, of about 40,000 on rails at most 25.

## Not checked

- DirectX 12: the game cannot start there with a hidden window, with or without this change. The game takes Vulkan on this PC. Metal (macOS) and Linux: not run.
- How it looks in motion: only the user can say. The chessboard especially.
- Whether the shadow half of the change shows: it is reasoned from the engine's source, no picture has been made of it alone.
- Pictures a second at 3840 x 2160: the PC was too busy with other panes' builds for a number to mean anything.

## Next

- **Look from as far out as the camera now goes:** up to 12 m from the cart, every way (`impl-camera`, `ride_cam::FARTHEST`), so that the budget holds there too. More will be seen from there, so more of it has to be coarse: whether 500,000 still hold is to be counted.
- A build with the shadow's 2 m set to 0, and one with the least detail at 0.9: the first shows what the shadow half does, the second has to turn the chasm's budget test red.
