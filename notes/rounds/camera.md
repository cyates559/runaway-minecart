# The camera (side pane `impl-camera`)

Asked for by the user on 2026-12-25, after riding the first places of the new mine: *"I wonder if we can spin up another pane to look into my camera issues"*. Opus 5.6, high effort (their pick). Written by `impl-mine-2`, who goes on with the rock.

**Read now:** this file, `.claude/skills/grill/SKILL.md`, and `crates/minecart/src/plugins/camera.rs` (nearly all of the job is in it). Look up the rest where a step names it.

## What the user wants

Their words are in `notes/DECISIONS.md`, the last section (2026-12-25), under "The camera".

1. **The camera of a note (F8) and of F5 flies anywhere:** right stick turns the view, left stick flies, through rock too. The note keeps one more picture, from where the user stopped, so that they can show the very rock they mean. Settled.
2. **While riding, the cart is in the middle of the picture, always**, also while they look round: *"It honestly needs to center on the cart"*. The camera swings round the cart, out to its full length wherever the rock leaves room. This is `impl-mine-2`'s reading of a typed answer: let them ride it early.
3. **Zoom:** *"lets add the ability to zoom somehow.."*. They ticked "distance or height" as what else bothers them. How is open.

**To grill before building** (one dialog, options they can picture): what zooms, on the pad and without one; how near and how far; whether it is remembered for the next ride; how a note's camera flies without a pad (the note box owns the keyboard, so only the mouse is free). Whether the usual distance or height is wrong as well, or zoom is enough.

## What is wrong today (measured 2026-12-24 with a throwaway test in a copy)

- **"Stuck" in a note, seen again at the user's spot** (`--place chasm`, 1,503 m along the track, 1,483 m on the HUD, second lap): the orbit is 3.0 m round the cart and keeps 1.14 m from rock (0.45 and 0.69 for a facet). In that narrow cutting 9 of 12 directions ended at one and the same spot, 1.7 m straight over the cart (`clamp_orbit_in_place`, its way out when there is no room). Reported four times since 2026-12-17, in tunnels too.
- **Looking round while riding is held by the old tunnel.** `clamp_in_tube` keeps the eye within 2.05 m of a line 0.8 m over the rails (3.5 less 0.45 less 1.0). Turned 90 degrees in the open cave (1,851 m), the arm wants 6.1 m from the cart, the rock would leave all of it, and the eye is held at 1.9 to 2.4 m.
- **The cart is not in the middle at speed** (worked out from the rates, not measured): the point looked at follows at 9 per second, so at 18 m/s it trails the cart by 2 m, and the eye by 1.5 m. From behind that does not show; from the side, 2 m away, it does.
- **In a place nothing but the tube keeps the riding eye out of rock:** `settle_eye` does its work for `Walls::Rock` only. If the tube goes, places need it (`wall_reach` knows them already, by `Place::depth`).

## What must not come back

- **The camera bobbing with the roof** (2026-12-15, DECISIONS "chase camera clamps to the tube again"): under a rough ceiling the eye was held by the rock and moved with it. In a drift it is held by a fixed limit for that reason.
- **Swinging ahead of a bend** (2026-12-12: *"the camera is moving too far in advance of a turn"*).
- In a note no key reaches the game, and Start, Enter or Esc resumes with the camera where it was (2026-12-17: *"no camera issues"*).

## Where this meets `impl-mine-2`'s work

- **What cannot be seen from the rails is not drawn any more** (`minecart_gen::mine::rock::Sights`, landing soon): it looks from up to 4 m beside the rails, 2.6 m up. In F5, in a note and after a crash everything is drawn. **Tell `impl-mine-2` how far from the cart the riding camera may go** (sideways, up, zoomed out) as soon as it is settled: that number goes into `EYE` in `mine/rock/sight.rs`.
- **The mouse wheel, LB and RB change how fast time runs in a `--place` ride** (`change_pace` in `plugins/place.rs`, landing soon). That is a tool; if zoom wants them, take them away there and in the hint in `plugins/hud.rs`. Z and X stay. The user's keyboard has no minus and no plus: give letters.
- `impl-mine-2` does not touch `camera.rs`.

## How to try it

- `.\play.ps1 --place cave`, `chasm` or `shaft` (7 to 10 s of digging first). The user plays with an Xbox 360 pad plugged in, at 3840 x 2160.
- Never open a window while the user is at the PC: `--hidden` with `--bot --shot-s <metres>` runs the real game without one.

## As built (2026-12-25, in the night; the user has not ridden it yet)

**How to try it:** `.\scripts\play.ps1 --place cave` (or `chasm`, `shaft`). The spots: 1,503 m along the track in the chasm (1,483 m on the HUD, second lap), 1,851 m in the cave.

1. **A note's camera (F8) and F5's fly anywhere** (`app/fly.rs`, `app/tester_notes.rs`). They start from the view of the ride, no longer from a circle round the cart. Left stick flies, right stick looks, RT up, LT down, RB held is four times as fast. Without a pad: the wheel goes ahead and back, right-drag looks, middle-drag slides. In F5 the keys fly as well (W A S D, Q and E down and up, I J K L look, Shift faster); in a note the box has the keyboard. A note's label is picked with the D-pad or Tab only, since the left stick flies.
   - If the camera was moved, saving takes a third picture, `note-NN-flown.png`, and the note says in words where the camera stopped, how far the rock it looked at is, and the same as a `--views @...` that takes a pane to the spot.
2. **The cart is in the middle of the picture** (`app/ride_cam.rs`). Everything is reckoned from the cart as it is now; only the arm to the eye is smoothed. In a drift the old tunnel limit still holds the eye. In the open it goes round the cart at the arm's full length.
3. **Zoom:** D-pad up nearer, down farther; U nearer, O farther; the mouse wheel. Remembered for the next ride. `--zoom <times>` for scripted runs, `--look <x>:<y>` holds the right stick.

**Measured** on the three places at 18 m/s (144 frames a second, `the_places`): in the usual view no jump of more than 0.25 m in a frame, and the eye never in rock, in any of six ways to look. Turned to the side or zoomed all the way out, up to seven short tugs a lap are left, the largest 0.8 m (cave, 1,336 m, turned to the side), where a rock wall comes close. 0.1 to 0.2 ms a frame.

**Found on the way:** near its rails a place's `depth` is no distance: it stays at about -0.1 for many metres with no rock there. Whoever asks "is rock near" must ask at spots round the point (`Ways::in_rock`), not compare one depth with a margin. The first build did, and the eye snapped to the cart four times a lap.

**Timber can hide the cart** (found by `fresh-eyes`, 2026-12-25): only rock holds the eye back. In `--mine one`, looking behind in the shaft, the slanting props of the track above cross the picture from 301 to 460 m, and at 439 m one hides the cart; in `--mine two` at 861 m a trestle's leg stands close beside the eye. Not checked, but likely: the wider swing made this more frequent, since the eye used to stay inside the tunnel limit. Nothing is built for it before the user has answered (question 6).

### The pane's own choices, all easy to change

- Zoom's keys, its range (0.45 to 1.7 times the usual arm: about 3.4 to 12 m from the cart), and that it is remembered.
- Zoomed out the eye goes back, not up: a drift has no more height.
- **The usual distance and height are as they were.** Whether they are wrong, or zoom is enough, is the first question below.
- Flying: 7 m/s, 28 with RB; no farther than 200 m; the keys above; no lamp of its own.
- The riding eye is never lower than 0.5 m over the rails, never farther than 12 m from the cart. Timber does not hold it back, only rock.

### To ask the user

1. With the zoom where you like it best: is the usual distance or height still wrong, or is that it?
2. Is the range right: near enough, far enough? Are D-pad up and down the right buttons?
3. Looking round in the cave and the chasm: is the cart where you want it, and does the camera ever tug?
4. In a note: is the flying fast enough, and could you show the rock you meant?
5. For the website's `features.txt`, under "Built, coming in the next release" (not pushed; a change of the site needs your word): "Zoom the camera in and out", "The camera keeps the cart in the middle when you look round".

6. May timber pass between you and your cart? (The same question stands in `notes/rounds/fresh-eyes.md`, with the pictures: ask it once.) If not, the eye could come in before a prop as it does before rock, which means more movement of the camera in the shaft.

## Ends in

The user flies a note's camera round the rocks they mean, and rides with zoom, in the cave and the chasm. Done when they say so.
