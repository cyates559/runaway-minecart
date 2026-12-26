# `tunnel-land`: the three tunnel shapes go into the game, on the mixed rock

**Where it stands:** brief written 2026-12-26 by `orchestrator`; a fresh pane `tunnel-land` (Opus 5.6, high effort: the user's yes). Your branch starts from `tunnel-shapes-code` (4abc3a4), the work of `tunnel-shapes`, which is summarized twice and builds no more. Keep this line true.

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
