# `resolution`: a lower resolution while fullscreen

**Where it stands (2026-12-30):** done; the user rode it: *"the resolution works for me, it's ready for the next release"*. Landed on main on that word. Open: the website's line (the orchestrator asks), and nothing of it is tried on a Mac.

**What the user chose (30 December):** the slider in Display Properties, no Resolution line on the pause window, a small button beside the Display box there that opens Display Properties.

## What is built

- **The slider** "Screen resolution" at the bottom of Display Properties: 100 to 50 % in steps of 10, the pixels under it. Left and right on pad and keys, or the mouse. It works at once, also behind the open windows, in a window and in both kinds of fullscreen. The settings file has it as `resolution = 70`; `--draw-at 70` is for one run and is not remembered.
- **"Settings..."** beside the Display box on the pause window: right from the box, then A; or a click.
- **F1** names the size drawn at the end of the line with "fps".
- **How** (`plugins/draw_size.rs`, `stretch.wesl`): the camera draws the ride into the corner of its picture (Bevy's `MainPassResolutionOverride`), one pass blends that over the whole of it, then menus and HUD come on top at the screen's size. Window and monitor are not touched, nothing in it is Windows-only.
- **Found on the way:** the override alone looks the lamps up in the wrong place (`ExtractedView::viewport` has to shrink too); Bevy's fullscreen pass takes the nearest pixel, in blocks (blended in the shader instead); until the graphics card has the pass ready the ride is drawn at full size, or its corner would flash.

## What was tried (hidden, on the PC)

- Pad and mouse: the button, the slider, the settings file after it. F1, F2 and the note box at 50 %: sharp and in their places.
- Every frame while the slider went 100 to 50 and back: no flash (at most 0.47 of 255 in the rock beside the windows; the planted one gives 5.2).
- Full size costs nothing: 338 and 334 pictures a second, today's main 337 and 339 (3840 x 2160, the test yard).
- What it saves shows only where the graphics card is the limit. At 3840 x 2160 this PC is not there: about 335 at every step. At 7680 x 4320 with 8 samples: 134 and 137 at 100 %, 186 at 70 %, 219 at 50 %. Less than the pixels saved, because the picture itself keeps its full size.

**Not tried:** real fullscreen, both kinds (every run was hidden, in a window); **anything on a Mac**.

## On the MacBook: does it work?

1. F1. The line with "fps" ends in the size drawn, for example `drawn 2150 x 1344 (70 %)`.
2. Ride a minute at 100 %, until it is warm, and read the fps. Then pause, Settings..., pull the slider to 60 or 70 %, ride on: the size drawn is smaller, and the fps should go up if they were under 60 (they stop at the screen's own 60).
3. The rock gets a little softer, the letters do not. A ride in one corner of the screen, wrong light, or a black picture would be a fault: F8.
4. Quit and start again: the slider stands where it was.

## For the landing

README and SPEC have their line. The website does not: `features.txt` ("Built, coming in the next release") needs the user's word, for example "Screen resolution: draw the ride with fewer pixels while staying fullscreen".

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
