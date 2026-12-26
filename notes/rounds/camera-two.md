# `camera-two`: two riding cameras, the second cart by default

**Where it stands:** brief written 2026-12-26 by `orchestrator`. The pane `camera-bends` builds it (Opus 5.6, high effort: the user's pick in the dialog), in its own folder, **starting when the tunnel shapes (`tunnel-land`) are on main**: the orchestrator tells you. Keep this line true.

## The user's words (`notes/DECISIONS.md`, 2026-12-25 and 2026-12-26)

- The fault: *"the camera (in non-note mode, just while you're playing) just seems to get occasionally hitched on things in the environment, like timbers on a wall as you're going around a curve"*.
- After your page: *"The second cart camera seems more universal and the soft limit seems more cinematic. Second cart is a good default but if we can keep both options that's great."*
- In the dialog: the two are switched by **a setting on the pause screen**, "follow the rails" (default) or "cinematic", remembered between rides. No key.
- Your three details are taken as you suggested, **to be judged on a ride** (means, free to change after it): the second cart only in real passages from mouth to mouth, not under a single frame or in a short hole; the change begins about a second before a mouth and lets go as slowly on the way out; looking round and zoom keep working in tunnels.

## What it ends in

A ride for the user out of your folder: one file to double-click that starts the game on main's tunnels with the new setting, and a few lines saying where on the pause screen the setting is and which bends show the difference best. **Nothing lands before the user has ridden it.**

- "Follow the rails": the second cart in tunnels, today's camera in the open, the limit coming and going softly there.
- "Cinematic": today's camera everywhere, the limit coming and going softly.
- Today's hard limit is gone in both.

## What has to stay true

- No hop in either camera: your measure (the picture's turning changes by no more than 0.25 degrees from frame to frame) as a test, in the cave, the chasm and the shaft, for both settings. It counts once it has been seen to fail on today's camera.
- The camera in a note (F8) and the zoom are as they are.
- The endless tunnels of the released game hold too (`SpaceLayout::open_spans`, your own note).
- Before you call it ready, ride what the trials never did: looking round, zoomed out, leaning, slow and fast, mine one through a door, and the new tunnel shapes. Look at the pictures yourself. Say plainly what you did not try.
- The whole gate green on your branch (the landing itself comes later, on the orchestrator's word).

## Files

- Yours meanwhile: the riding camera (`ride_cam.rs` and what belongs to it), and the one new line in the settings of the pause screen with how it is stored. `menus-xp` built that screen and rests: ask it through the orchestrator if its code is unclear.
- Not yours: anything under the generation of the mine and its rock (`tunnel-land` until it has landed, then `endless-2`). If you need more from the passages than is public, ask the orchestrator first.
- The trial branch `camera-bends-trial` still never lands; take from it what is good.

## Read now

- Your own `notes/rounds/camera-bends.md` (the ways, "For who builds it").
- `notes/rounds/tunnel-land.md`, "What came out" (what changed in the passages).
- `notes/PROCESS-gaia.md`, "Building": one build at a time, and never a hidden ride from a scratch folder while the user rides.

## If it cannot be done

If the two cameras cannot both be kept without hops, or the setting does not fit the pause screen: stop, write what stands in the way at the top of this file, and tell the orchestrator. The second cart alone is the fallback the user named.

## When done

Tell the orchestrator (`.\scripts\tell.ps1 orchestrator`): the file to double-click, what you rode and did not, and the words you would put on the website's features list, if any (the user decides that line).
