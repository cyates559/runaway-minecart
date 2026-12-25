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

## Ends in

The user flies a note's camera round the rocks they mean, and rides with zoom, in the cave and the chasm. Done when they say so.
