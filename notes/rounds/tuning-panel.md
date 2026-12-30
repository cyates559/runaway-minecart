# `tuning-panel`: the F2 panel in the XP theme, friendlier

**Where it stands (2026-12-29, tuning-panel-b; its memory was summarized once, before any Rust was written):** built, committed on `tuning-panel`, **ready for the user to ride: `X:\Games\minecart-tuning-panel\ride-endless-tuning.cmd`** (not in git, its own copy of the game in `target/ride/tuning/`). Tried in hidden rides with a scripted pad, mouse and keys, over the ride and paused, in the old mine and the endless one; nobody has had it in the hand. The game's own tests and clippy pass; the whole gate runs at the landing. Not pushed, and nothing lands before the user says yes. Before landing: `notes/tuning/latest.toml` in this folder is changed on purpose (see the checklist) and is not committed: keep what the user copied there, then `git checkout` it. Keep this paragraph true.

## For the user to try

Double-click the file, F2 once the ride begins.

1. **Over the ride, with the mouse:** open Cart, pull a slider, see the cart change. Does the panel stand in the way? Its title bar moves it.
2. **Look at the cart** (top right of Cart): the camera goes to its side and the ride waits. The side is rather dark there; is it enough to judge a cart by?
3. **Paused, with the pad:** RB goes to the panel; left and right change a value, held it runs; X puts it back.
4. **Click a number and type one.** Enter keeps it, Esc drops it.
5. **Changed:** lists what you changed, each with a green arrow back.
6. **Copy tuning, Reset all, Load my last copy.** The copy that lies there is yours of 28 December, 21:17; it is today's cart, so loading it first changes nothing you see.
7. **The names:** is any of them not clear, or is something missing that you used?

The page: file:///X:/Games/minecart-tuning-panel/notes/rounds/tuning-panel/index.html

## The user's words (2026-12-28)

*"we can also have a pane work on the tuning panel, make it fit the XP theme... we'll have a whole UI library sooner or later haha... we can explore how to make it a bit more user friendly as well"*

"XP theme": find what already looks that way (the website, `site/index.html`, and whatever the game's own menus do) and match it. A UI library is where they see it going, not this job; keep the parts reusable where it costs nothing.

## The user's choice (2026-12-29, through the orchestrator)

*"for the tuning menu I like option 1 the tabs"*

- Built from the pause screen's windows (`plugins/xp`), not today's panel painted over.
- **Copy tuning** also writes the camera and picture settings, at the end of the file; the lines it writes today stay as they are.
- A button **Load my last copy**; the game still starts with the defaults.
- The settings that do nothing in the endless mine are left out (no Old mine tab): each is checked in the code before it goes, and what went is listed here.
- Speeding time up and slowing it down is not part of this job (it belongs to the redo of their menu, DECISIONS 29 December).

## What went, and what was decided in the build (2026-12-29)

**Left out, because the endless mine does not look at them** (read from the code): Planner but the push at the start and the lean for a switch; all of Space; the Ballast bed; Terrain but "rock throws shadows"; "tubes cast shadows"; "Rebuild terrain" and the figures of the old planner. Copy tuning still writes all the lines it had. A few of the Terrain values still moved the camera's limit, and `floor` the ground for stones after a crash; both now keep their defaults.

**Chosen by the pane, for the user to change if they do not like it:**

- Load my last copy is on the first tab, Changed. A value an older file lacks gets the game's own; easy or hard is never loaded or reset.
- Over the ride only the mouse works the panel, since the arrows and the pad steer. On the paused desktop the pad and the arrows do: left and right change a value, A opens it for typing, X puts it back.
- A box with a few choices goes to the next one at each click, as in the pause window. Colours are red, green and blue sliders that show the colour they make.
- "Start from" comes round to the user's own cart again, so looking at the older ones does not lose it.
- "Changed", the arrows back, Reset and Load go by the values the game started with, not the code's defaults. The endless mine starts with the runaway cart switched off (`t_back` infinite, user 2026-12-26); the panel shows "never", and only the user's own hand on that slider brings the cart. Whether it then rides properly in the endless mine was not tried.
- A copy from the old mine has `t_back = 0`, the user's of 28 December in `X:\Games\minecart` too: Load does not let that 0 switch the runaway cart on in the endless mine. A time the user set themselves is loaded.
- Assisted stays in the choice of easy and hard: it does act.
- The wheel zooms the camera while the panel is open, unless the mouse is on the panel.

## The job

Explore first. Pictures (a page of mock-ups, or shots of a throwaway build) of the panel in that theme, with two or three ways to make it easier to use: how it is grouped, what a player sees first, names in plain words, reset and copy. What each would take. Say what is in today's panel that a mock-up leaves out.

**Then stop.** The user chooses; nothing is built into the game before.

## What has to stay true (for the build later)

Every value there today can still be set; **Copy tuning** writes the same file (`notes/tuning/latest.toml`), since their numbers come to us through it; F2 shows and hides it.

## Whose files

`crates/minecart/src/plugins/tuning.rs` is `cart`'s until the cart is on main (it adds a flange thickness slider there). You read it and change nothing that is landed. `site/` is nobody's.

## Read now

This file; the top of `plugins/tuning.rs`; the style block of `site/index.html`.

## If it cannot be done

`.\scripts\tell.ps1 orchestrator "<text>"`. When your memory is first summarized: say so at once, commit, write where things stand at the top of this file. The user comes first on the PC: build and run nothing while their `minecart.exe` runs.

## The page (2026-12-28)

`notes/rounds/tuning-panel/index.html`: three drawings that work (sliders, buttons, search), over a picture out of the game. In the look of `site/index.html` and the pause screen (`plugins/xp/look.rs`: same colours, same 600 px high desktop, our icons).

- **Tabs** (the pane's pick): opens on what the user changed; Cart (by part), Ride, Camera, Picture, Old mine.
- **A list with a search box:** groups at the left, sliders at the right; the widest.
- **A small window of one's own:** only the sliders the user puts there.

In all three: plain names, cart in whole centimetres (the file keeps metres and halves), changed values bold with a way back for each, numbers typed, Copy tuning always in sight. The plain names, ranges and defaults are the table `VALUES` in the page; it can be the start of the game's.

**The questions** (recommended answer first in each): which of the three (tabs); built from the pause screen's windows or today's egui panel painted over (the windows); shall Copy tuning also write camera and picture settings, added at the end of the file (yes); a button "Load my last copy" (yes, the start stays with the defaults).

## What was found in today's panel

- **About 135 of its about 210 settings do nothing in the endless mine** (read from the code, not tried one by one): Planner but for `v_start` and `switch_deadzone`, all of Space, Ballast bed, Terrain but for `cast_shadows`, and `tube_casts_shadow`. `place.rs` draws with `BallastLook::default()`, `mine/start.rs` lays with `PlanParams::default()`, the rock has its own numbers. A few Terrain values (`wall_noise`, `radius_wobble`, `cell_size`, `mesh_style`) still move the camera's limit (`camera.rs`, `follow_cart`), and nothing else.
- **Copy tuning leaves out** the camera, the graphics, `jump_margin`, `frog_visible`, `cast_shadows`, `show_tube` and the streaming limits.
- **"Reset tuning to defaults"** resets `SimParams` and the key ramp only.
- **In the hidden pictures at 1920 x 1080** the panel ends at "Debug gizmos": Restart, Reset and Copy tuning have to be scrolled to.
- `r_g`, `c_roll` and `k_air` act in hard mode only, the `kin_` values in easy mode only.

## For the build

- `cart` is on main (25c3aa53, 2026-12-29), so `plugins/tuning.rs` is free: rebase first, the panel has `flange_thickness` and `recess` now. The page has both, and its cart defaults are the "Tuned" preset of that commit. **The build still waits for the user's choice.**
- One table of settings (file name, plain name, range, unit, default) from which the panel and the file are made; today each is written out twice. A test that the file is the same, line for line.
- Bevy 0.20's `bevy_ui_widgets` is in `Cargo.lock` already; whether its slider serves was not tried. `plugins/xp` has no slider, no scrolling and no text box yet, and its windows exist only while paused: the panel has to stand over the ride too.
- "Look at the cart": the showroom camera is there (`camera.rs`, `Showroom`). `--showroom-s` holds the endless mine at "Digging mine" (seen 2026-12-28, 30 s), so it cannot be photographed that way.
- Pictures of the panel, hidden: `--hidden --endless --seed 7 --bot --pause-at 9 --menu-do "lb,right,down,a,wait,shot,start,wait,wait,shot,wait,quit"`, with `MINECART_ROOT` on another folder.
