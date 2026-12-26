# The flicker, and no more rock than the budget (side pane `mine-far-rock`)

**Overtaken 2026-12-26 by `rock-game`:** rock no longer changes with distance, so `LEVELS`, `Sights::detail`, `coarser.rs` and the strips described here are gone. Leaving out what cannot be seen stays, and so does the trap with the engine's table of distances (below).

Brief: `night-panes.md`, "`mine-far-rock`". Opus 5.6, high effort. Started 2026-12-25.

## Where it stands (2026-12-25, 10:06; at rest, the user wants to slow down)

- On main (dcd06e6): the flicker's mend, no more drawn than can be seen and at most 500,000 triangles, zoomed out too, a place ready sooner, and the mend of the vanishing world. Nothing unlanded but these lines.
- Not begun: lamps on walls that go out of sight from about 70 m on; pictures a second at 3840 x 2160.
- For the user to say: is the flicker 20 to 60 m ahead gone, does anything still shimmer, and does rock jump or change shape while zooming out and looking round?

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
- **Only what can be seen from the rails is drawn** (`Sights`, begun by `impl-mine-2`), and as fine as 500,000 triangles in view allow. Looked from up to 4 m beside the rails and 2.6 m over them. Zoomed out farther than that, see below.
- **The pace keys:** Z and X, LB and RB. The mouse wheel is left to `impl-camera`'s zoom, and the keys rest while the camera flies on its own (F5, a note).

## My choices, for the user to say no to

- The chessboard of half steps, swapped every picture. Without it a change goes in four visible steps; with a pattern that stands still there were faint dots again where one size reaches past the other. At a low picture rate (30 a second) it might shimmer faintly.

## Seen and counted

- **Dots, camera at the same nine spots of the cave** (`--views`, line 0, 160 to 360 m, 2.8 m over the rails, 1920 x 1080), share of the picture before and after: 1.02 and 0.05 percent, 1.73 and 0.23, 3.06 and 0.71, 2.29 and 0.14, 0.86 and 0.05, 0.66 and 0.09, 0.38 and 0.03, 0.02 and 0.01, 0.91 and 0.02. What is left is the chessboard, which a single picture shows and the next one turns round. "Before" is the unfinished branch, which changes sizes from about 26 m on, nearer than what the user rode.
- Other settings at 174 m: 2 samples 2.12 percent, 8 samples 0.08, 1 sample 3.10 (the engine's dots). No errors.
- **The chessboard does turn round with every picture** (asked by `fresh-eyes`, who saw fine dots near lamps in stills; until then it was only what the shader says). The same still view of the cave, 13 and 26 pictures apart: 13 apart 150,000 of 2 million pixels differ, and of neighbours that both differ 97 in 100 go opposite ways; 26 apart 1 pixel differs. The chequered lamp in their picture has two brightnesses, 217 and 190: one sample of four, the half step. Stills will always show it.
- **A fault of mine, on main from d1940b4 until 6851b20's landing: who looked round or zoomed out for a while lost rock and track** (found by `fresh-eyes`). The engine keeps every distinct `VisibilityRange` there ever was in a table of 65,535 and frees none; the gliding factor of `coarser.rs` made new ones in every frame. My own rides were too short to fill it and I had not looked how the engine keeps them. Now the factor moves in hundredths, and a test counts what can come of it: over 65,535 the old way, under 20,000 the new. Ridden by `impl-mine-2`, old and mended side by side, the cave with the camera swung round to about 1,400 m: the old one wrote the engine's warning and had lost all the rock at 1,380 m, the mended one wrote nothing and all is there. Whoever sets a `VisibilityRange` anew while the game runs: only from a small set of values.
- **Getting ready is quicker** (`impl-mine-3` counted that the looks are the biggest part of the start). The beams' spots took most of it; now of spots nearer than 1 m to each other only one is looked at by itself. Processor time of `Sights::new`: `--mine one` 53 to 31 s, shaft 55 to 34, cave 41 to 29. Set against every spot, from every 4 m of the rails: of 18,000, 30,000 and 35,000 stretches in sight 28, 35 and 67 are no longer known, none nearer than 32 m, each of them seen by a single spot through a gap. At 1.5 m it is 1 to 5 s less and up to nearly twice as many lost; with the rails alone 1,700 of 18,000 would be missing.
- **Budget:** at most 475,000 triangles in view in the cave, 492,000 in the chasm, 477,000 in the shaft, wherever the rider looks. A test for each (`plugins/place.rs`).
  Seen to fail: with the least detail at 1.1 in place of 0.8 the cave counts 583,000 and the chasm 649,000, both red. The shaft stays at 477,000 and green: its own test has not been seen red.
- **The shadow half does something, a little.** Six spots of the cave with a copy of the cart's headlight 6 m ahead of the camera, once with the 2 m and once with 0: at 260 m dark stripes and a wedge on the far wall are gone but for a small wedge, at most 0.13 percent of a picture, next to all of it lighter. The dots were by far the bigger part. (`--views` as it is cannot show this: its own lamp throws no shadow.)
- **Zoomed out behind the cart** (`--zoom 1.7`, counted by the game on a ride): at most 453,000 triangles in the cave, 407,000 in the chasm. The shaft's ride was stopped after half an hour on the busy PC, no number.
- **Zoomed out and looking round** (24 ways out from the cart, 7 and 12 m far, from every spot; counted without a ride). Before: cave 606,000, chasm 584,000, shaft 838,000, because everything was drawn there. Now at most 479,000 in the three places and in `--mine one` and `two`, and the usual view is as fine as before. Two things do it:
  - What no rails within 60 m of the eye see is left out (`Sights::from`). Of 1.9 million looks at rock from out there none finds it hidden, of 145,000 at rails 31. With 8 m, as for the usual view, it was up to 275 of 34,000: too little out there.
  - All distances at which rock and track turn coarser are taken times 0.62 to 0.74, by the place, and by and by as the eye goes out (`plugins/coarser.rs`). Not with F5, a note or after a crash.
  - Dropped: letting those views choose the detail for all. Half of the cave went to the least detail in the usual view, and it still counted 571,000.
  - Looked at in pictures of two rides (cave to the side, `--mine one` from above): nothing missing. How it looks while one zooms, only the user can say.
- **Nothing in plain sight is hidden** (`place_lap`, all three places): of 960,000 looks that end on rock at most 20 find it hidden, of about 40,000 on rails at most 25.

## Not checked

- DirectX 12: the game cannot start there with a hidden window, with or without this change. The game takes Vulkan on this PC. Metal (macOS) and Linux: not run.
- How it looks in motion: only the user can say. The chessboard especially.
- Pictures a second at 3840 x 2160: the PC was too busy with other panes' builds for a number to mean anything.

## Next

- **Some lamps on walls go out of sight far off.** Rock far off is drawn in wide cells, and those can lie in front of a lamp on a wall, so it fades out as one rides away and in as one comes near. Counted in all five rides, from spots of the rails that see the lamp past the finest rock: lamps on walls and timber are covered in 7 of 100 looks from 70 to 180 m (19 of 191 lamps from most of those spots) and in 1 of 100 from 28 to 70 m; lamps in the open next to never. What they light stays lit. Not mended.

- Pictures a second at 3840 x 2160, when the PC is quiet.
