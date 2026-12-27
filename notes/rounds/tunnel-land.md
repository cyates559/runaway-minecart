# `tunnel-land`: the three tunnel shapes go into the game, on the mixed rock

**Where it stands (2026-12-26, `tunnel-land`, Opus 5.6):** the three tunnel shapes are on main, on the mixed rock, the whole gate green. The black faces that `ride-check` found in them are mended and on main too (the orchestrator looked at the niche at cave 540 m and gave the word). The user has not ridden this build; the ride version and the "(dev)" shortcut wait for the orchestrator's word. Keep this line true.

- **The page:** `X:\Games\minecart-tunnel-land\screenshots\tunnel-land\index.html` (before against now, flipping in place).

## What came out

- **The shapes look on the mixed rock as the user rode them.** The steps of a blasted tunnel, the uneven holes and the rock between two timber sets are drawn in small pieces anyway: the cart's room and the timber keep the blocks round them small. No rule for the size of the pieces had to change.
- **Triangles in view at the worst spot:** at most 1 percent more than main in cave, chasm, mine one and mine two; shaft 505,917 ahead (468,266 on main), 822,331 looking round (798,271). The limits are 1.1 and 1.4 million.
- **A frame lost the rock on its cap** (mine one, before the door, line 2 at 307 m): between two sets the rock falls back, what is left over a cap is a rib, and `take_curtains` took that for a hanging sheet. A sheet that lies on a cap stays now (`Pill::on_a_set`).
- **`ROOM` is 5 cm wider and higher** (1.5 by 3.4): one tip of rock reached 2 cm into the corner of the cart's box in mine one.
- **`tests/room.rs` asks the rock as it is drawn**, small pieces, big ones and what joins them, against the plain passages as they are drawn. Seen to fail in the cave and the chasm twice: with the room rule off, and with every block big. The old question (`Rock::solid`) does not notice the second.
- **Loose thin rock** (`place_roof`): cave 5 m, chasm 20 (27 on the old branch, 28 is the limit), shaft 18, tunnel ground 4.
- **Golden files:** none changed.
- **Ridden hidden**, cave, chasm, shaft and mine one, 2,300 m each, ahead and behind, a picture every 25 m, all looked at: nothing in the way, nothing missing, no error.
- `Digging::rough` (on) still switches to the plain passages: `tests/room.rs` compares the two.

## The black faces (2026-12-26, the user: mend them)

`ride-check` found almost black faces at the steps and niches of the rough walls: cave 537 and 960 m behind, shaft 538 m, chasm 1,360 m. Page: `screenshots/tunnel-land/black.html` (this PC only).

- **The cause is the shade in corners** (`DensityField::occlusion`), no hole and no lamp: with it off all of them are gone. A face asks seven spots before it, each at the nearest corner of the grid. A passage's walls are cut to their own shape between those corners, so open steps read as rock. Big pieces and seams ask twice as far out (`rock-mixed.md`), and in a niche that is always rock: the one at cave 537 m.
- **The mend:** by a passage a face counts at most two of the seven (`DARKEST`, `Rock::dark` in `rock.rs`). Only colours change.
- **Tried and dropped:** asking the rock as it is drawn (`drawn_solid`) is right more often, but alone it left the niche and others black; with the limit it looks the same as the limit alone, and drawing mine one took 8 s, not 3.
- **The test** `no_black_faces_by_a_passage` reads the colours of the cave as drawn; it fails without the limit.
- Rock away from passages is shaded as before. Left: a dark diamond beside a lamp at 740 m in the shaft and a dark patch of floor at 618 m in the cave, hardly changed; not looked into.
- **Checked:** laps of cave, chasm and shaft, ahead and behind, old against new, a picture every 20 m: once the rock is loaded, no picture is darker anywhere. The whole gate is green, no golden file changed. Starts, one program with the limit on and off, eight pairs (shaft, double pace, faster than the clock): the rock is all there at 120 m and at 116 m on average, 85 to 145 and 105 to 145; no difference to be seen in that spread.

## Found on the way, not from the tunnels

- **The short timbered tunnel at about 432 m in the chasm (line 0, 400 to 406) is gone from main.** Main's own game does not have it, nor do the plain passages. It was there at 09c492d. Which commit took it was not looked for.
- The first moment of a ride is empty, on main too (`rock-game.md`). In the one pair of starts I took it was a little longer with the tunnels (chasm, double pace, two games at once: main showed its rails at 32 m, this build not yet at 33 m; both had everything at 58 m). One pair says little.
- Looking at mine one from the cart, a timber brace covers the picture for a moment at 1,732 m ahead and 2,085 m behind: the camera, which is `camera-bends`' matter.

**Not checked:** flicker while moving, frames a second, mine two in the game (its triangles were counted).

# The brief

## The user's words

- 2026-12-25, of the pictures: *"I agree with the conclusion. A little for short areas, a lot for longer ones and timbered sections is probably good. We should also double check that shorter timbered sections (like one single frame, which should be the minimum btw) look right"*.
- 2026-12-26, after riding the three rides: *"the tunnel shapes look a lot better, I'm excited for them to be added to the game with the mixed LOD we picked..."*
- So: natural a little for short holes, blasted a lot for long tunnels, timbered a lot (rough rock behind straight timber), one single frame the least. `tunnel-shapes`' own choices stand, they did not say no: one frame to about 5 m, two to 8 m, two where a side is open, short is under 16 m, a step every 3.2 to 3.6 m, uneven walls just outside a mouth, plain rock next to a door, rock behind timber back up to about 1.2 m.

## The job

`notes/rounds/tunnel-shapes.md`, "To land it (for the fresh pane)", is your list; read that file whole. And `notes/rounds/rock-game.md`, "For tunnel-shapes when it lands on this": the mixed rock is on main since 77f68f1 (a block of 6.4 m is small if the cart's room, timber, a lamp or a crib comes within 0.5 m of it and a rail is within 8 m; there is no single function for "is this rock, as drawn": in a small block `Rock::solid`, in a big one only `Drawn::faces()`).

1. Take main in (the mixed rock 77f68f1, gravel C 85fe812 with `mine/rock.rs` changed in three places, the dead-door mend 1f60939, the quicker digging).
2. **Look at the shapes on the mixed rock before anything else**: the same spots as the page `tunnel-shapes` made, today's main against the shapes. The user accepted what they rode on 0.8 m pieces: it has to look like that still. If the steps of a blasted tunnel or the rock between two timber sets blur where bigger pieces reach a wall, mend it so that it looks as it did (for instance: a block a rough wall passes through stays small) and say what it costs in triangles; if that is not small, stop and tell me, with pictures.
3. The cart's room: `tests/room.rs` must ask the rock as it is drawn now, and be seen to fail again with the room rule off.
4. The whole gate; `place_roof` in the chasm stood at 27 m of 28. Golden files that change: name them.
5. Land. Reword what says "never to land"; the ride files of the old folder are not yours to change.

## It ends in

On main, the whole gate green. A page `screenshots/tunnel-land/index.html` in your folder: main before against now, flipping in place, at the spots of the old page and the single frame (cave, 330 m); plain words first: what a rider sees, what was checked, what was not. A report to me (`scripts\tell.ps1 orchestrator`).

**The website's features line is not yours to write**: CLAUDE.md wants it in the same commit, but lines under `site/` are the user's one by one. Ask me before you land; I bring their answer.

## Others

- `X:\Games\minecart-tunnel-shapes` holds the old pane's build, pictures and scripts (`screenshots/tunnel-shapes/tools/`): read and copy from it, change nothing there; its pane answers short questions (`scripts\tell.ps1 tunnel-shapes`). `rock-game` stays open for questions about the rock.
- `camera-bends` rides bends hidden today and changes nothing. One build of the game at a time (`notes/PROCESS-gaia.md`, "Building"); look for the user's game before each.
- After you: the ride version and the user's "(dev)" shortcut get a fresh build, on my word.

## Read now

This file; `notes/rounds/tunnel-shapes.md`; `notes/rounds/rock-game.md`; `notes/PROCESS.md` ("The orchestrator"); `notes/PROCESS-gaia.md` ("Building").

## If it cannot be done

If the shapes cannot be kept as the user rode them on the mixed rock without a large change, land nothing and show me pictures of what differs: the user decides.
