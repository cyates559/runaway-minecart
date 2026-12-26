# `camera-two`: two riding cameras, the second cart by default

**Where it stands:** built 2026-12-26 by `camera-bends` on its own branch, not on main: **the user rides it next** (`ride-cameras.cmd` in `X:\Games\minecart-camera-bends`); it lands only after that, on the orchestrator's word. What came out is at the end. Keep this line true.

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

## What came out

- **The setting:** pause, Tools (T, on a pad LB), Display, "The camera" at the bottom: "Follow the rails" or "Cinematic". Remembered between rides.
- **Where to look:** the two differ most in tunnels that bend. By the metres at the bottom left: cave 341, 970 and 1041; chasm 67 and 669; shaft 59 and 172. In the open and on straights they are the same.
- **The test** (`no_hop_in_the_places`, a process for each place) was seen to fail on the camera before: 77 frames over 0.25 degrees in the cave, 23 in the chasm, 69 in the shaft, up to 0.9. With both new ones: none, 0.03 at most. The same for the endless tunnels on one seed (`no_hop_in_the_endless_tunnels`).
- **Worked out without pictures** (`more_rides`, by hand), cave, chasm, shaft and all of mine one, both cameras: 6, 17.5 and 28 m/s, zoom 0.45 and 1.7, looking to both sides and back. The eye is never in rock.
- **What is left:** looking square to the side **and** zoomed out all the way, the picture jerks a little at some spots (up to 0.48 degrees; cave 1 to 3 spots, chasm 1, mine one 1 or 2, shaft none): there the eye slides past an edge of rock. Not compared with the camera before.
- **Ridden hidden in the game**, a picture every 24 to 60 m, all looked at: cave (both cameras, zoomed out, looking to the side), chasm (both), shaft, mine one through its door (rails, and cinematic zoomed out), the endless tunnels (both). The bot leaned and braked.
- **Not tried:** nobody has ridden it by hand. That a normal start takes the saved choice up again: it is written to the settings file, but hidden runs do not read it, as with the zoom. `--choose-ways`, mine two, the test yard.
- **Two choices of mine, free to change:** tunnels under 16 m do not count (`HOLE`); between two tunnels closer than 2.5 s the eye stays over the rails (`BETWEEN`).
- **Cost:** 0.05 to 0.4 ms a frame, measured with several rides at once.
