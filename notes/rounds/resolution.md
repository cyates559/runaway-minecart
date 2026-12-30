# `resolution`: a lower resolution while fullscreen

**Where it stands (2026-12-30, 15:05):** step 1 is ready for the user: three looks and the ride at 100, 75 and 50 %, on a page (this folder only, not in git): file:///X:/Games/minecart-resolution/screenshots/resolution/index.html . Waits for their choice. In the working tree, not committed: a rough version that draws smaller (`plugins/draw_size.rs`, `stretch.wesl`, `--draw-at <percent>`) and the looks as pictures only (`MOCK` in `xp/view.rs`, to be thrown away).

**Recommended:** the slider in Display Properties and the line in the pause window, both; six steps, 100 to 50 %; the percentage is remembered, the pixels are shown.

**How it works:** the camera draws the ride into the corner of its picture (Bevy's `MainPassResolutionOverride`), one pass blends that over the whole of it, then menus and HUD come on top at the screen's size. Window and monitor are not touched. Two things found out: the override alone looks the lamps up in the wrong place (`ExtractedView::viewport` has to shrink too, `draw_smaller`), and Bevy's fullscreen pass takes the nearest pixel, in blocks (blended in the shader instead).

**Still to do or to check:** the settings file; mouse, pad, note box and F2 panel at a lower size; both kinds of fullscreen; that the first picture after a change is never the unstretched corner; what it saves and that full size costs nothing (nothing measured yet); the size in the F1 readout. Nothing is tried on a Mac.

## The user's words (2026-12-30)

*"also we will want a way to change the game resolution while still being fullscreen.  I'm taking my macbook with me on vacation [...] I'll be testing from the macbook if I have some free time, I'll want to keep it full screen while possibly using a lower resolution... that can come with this release ideally"*. A goal, for the release that makes the new mine the game. To the offer of a pane that first shows how the choice looks on the pause screen: *"yes start it, opus high."*

## What is known

No render-scale setting exists. R5 found that a window scale-factor override does not change the Metal drawable size on macOS (`plugins/lighting.rs`, `apply_graphics`): so it is likely drawn into a smaller picture and stretched over the screen (check this; say if there is a better way).

## The job, in this order

1. Look at how the pause screen's windows do a row like "Display" (`plugins/xp`, `plugins/display.rs`). **Then show before building:** a page or screenshots with two or three ways the choice could look (where it sits, what the values are called: percentages or pixel sizes), sent to the orchestrator, with your recommendation. The user chooses.
2. Build it: the choice is remembered (the settings file), works in both fullscreen kinds, the menus and the HUD stay sharp and clickable if that can be had (say if not), mouse and pad work, and it costs nothing at full resolution. A command-line switch for trying it.
3. A file to double-click on this PC (`ride-resolution.cmd`, its own copy of the game).

**The MacBook is no longer reachable** (the user cut it off on 30 December): it cannot be tried there. Build so that nothing in it is Windows-only, say plainly what is untried on a Mac, and give the user a few lines on how to tell on the MacBook that it works (with the readout F1: pictures a second, and the size drawn).

## Ends in

The file to ride and a short report to the orchestrator. **Nothing lands without the user's yes.**

## Has to stay true

The game looks and runs as today at full resolution. Only 0BSD code. Generation free of Bevy (this does not touch it).

## Whose files

Your branch `resolution`: `plugins/display.rs`, the graphics settings, the pause screen's windows. `track-rules` works in `crates/minecart_gen`: not yours.
