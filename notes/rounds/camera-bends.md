# `camera-bends`: where the riding camera catches in a bend, shown before anything is changed

**Where it stands (2026-12-26):** found and shown; nothing in the game is changed. The page waits for the user: `screenshots/camera-bends/index.html` in `X:\Games\minecart-camera-bends`. Then the talk (questions below), then somebody builds. The trial code is on the local branch `camera-bends-trial` (da49536), **never to land**.

## What was found

- **The catch is the tunnel limit going off and on.** In `ride_cam.rs`, `Ways::eye`, the eye may leave the tunnel limit (`clamp_in_tube`) by `mind.room` metres. Where rock is near, `room` is 0; where none is within `SPARE` it is aimed at 12 m (`FARTHEST`), and 1 percent of that is 12 cm in the very first frame. The eye needs only 0.1 to 0.7 m, so it is out in one to four frames. Back in it goes at `HURRY`, 12 m/s: as abrupt. In a bend the arm hangs to the outside, so there is more to let go of.
- It hops mostly 5 to 20 cm, half a metre at the most among rock in the tightest bend; the picture jerks by up to 0.9 degrees in a frame.
- **34 hops** in one ride each of cave (10), chasm (4), shaft (20) at 17.5 m/s: about one in every 80 m of bend (tighter than 80 m), none on a straight. Two seeds of the endless tunnels: two small ones each, on straights.
- **Timber is not what holds it**, but at 23 of the 34 timber stood within 1.1 m of the eye, and that is so on only 35 percent of the bends. So the user sees it as catching on a post.
- It came with f21602c (2026-12-25), which was in the build they rode that morning (26835c18d). The game's own eye, logged in a hidden ride, hops at the same metres as the trace.
- A hop counts as such where the picture's direction changes its turning by more than 0.25 degrees from one frame to the next, at 144 frames a second.

## The ways to mend it (tried behind `CAM_WAY` on the trial branch)

| Way | Hops left | What else |
|---|---|---|
| 1, **second cart**: in a tunnel the eye is over the rails 7.3 m behind the cart, 2.8 m up; in the open today's; from one to the other on a soft spring, about a second | 0 | Posts within 0.8 m of the eye in bends: cave 21 to 12, shaft 12 to 6, chasm 5 as today. Looks into a bend 2 to 4 degrees later than today |
| 2, **soft limit**: today's eye, the way out taken as a share on a soft spring | 0 | Feels most like today; posts as near or a little nearer (cave 25, shaft 14, chasm 6) |
| 3, **limit always on** unless the rider looks round | 0 | Held in a little in the open too; no pictures |

For who builds it:
- **Do not ask the rock in every frame whether it is a tunnel.** The first trial did, and hopped worse than today (up to 2.6 degrees), as the answer jumps where rock is ragged; a spring hid it. The mine knows its passages from mouth to mouth (`Rock::passages`, one list for each line, with where each begins and ends: public already). The endless tunnels need their own answer (`SpaceLayout::open_spans`).
- Not tried: looking round, zoom, other speeds than 17.5 with the new ways, leaning, `--mine`, the tunnel shapes (`tunnel-land`).
- A test for it: no hop over 0.25 degrees in the three places. `it_rides_through_a_place_without_a_jump` allows 0.25 m a frame, so it never saw this; the chasm alone is ridden there.

## For the talk

1. **Which way?** Recommended: the second cart in tunnels, with the soft limit for the rest.
2. **What counts as a tunnel?** Recommended: the passages the mine knows from digging, from mouth to mouth; a single frame or a short hole does not count, or the camera would change over and back in a moment.
3. **What happens at a mouth?** Recommended: the change begins about a second before it, so that the eye is over the rails when the walls close in; coming out it lets go as slowly.
4. **Looking round and zoom in a tunnel?** Recommended: both stay, from the second cart's place, with the limit as now.

**Ridden on** main of 9cb921d: the mixed rock, without the tunnel shapes. The page's tools are in `screenshots/camera-bends/tools` (not committed); the trace is `ride_cam/trace.rs` on the trial branch: `CAM_PLACE=cave CAM_OUT=<file> <test exe> ride_cam::trace::trace --ignored`.

**What went wrong:** from about 11:09:50 to 11:11 the trace ran while the user was riding, from a folder the watch does not look at. A look for the user's game has to stop the command, not only print.

## The user's words

- 2026-12-25, after riding with `impl-camera`'s camera: *"The flying camera in note mode is much better, but now the camera (in non-note mode, just while you're playing) just seems to get occasionally hitched on things in the environment, like timbers on a wall as you're going around a curve. I don't know what we're doing wrong with the camera there but we have to talk that one out too..."*
- Agreed in outline the same day (*"this all sounds good..."*), still to be talked through: **in tunnels the camera follows the rails behind the cart, like a second cart; in the open it swings freely as now.**
- Earlier words that stand: *"It honestly needs to center on the cart"* (looking round while riding); and what must not come back (`notes/rounds/camera.md`, "What must not come back"): the camera bobbing with the roof, and swinging ahead of a bend (*"the camera is moving too far in advance of a turn"*).

## The job: find it, show it, say why. Change nothing in the game.

1. **Find the catching.** Ride timbered bends hidden, in the cave, the chasm, the shaft and today's tunnels, at the game's speeds, and record the eye's place every frame. A catch is where the eye stops following smoothly: it jumps, lags, or is pushed aside by a frame, a post or a wall. Find the worst handful; say how often it happens per kilometre of bend, roughly (one number, no more).
2. **Show it.** For each of the worst spots: a short strip of pictures from the game's own camera across the catch (so that they see what they saw), and one drawing from above: the rails, the timber, the path the eye took, the path a smooth eye would take.
3. **Say why, in plain words.** Which rule moves the eye there (`plugins/camera.rs`: `settle_eye`, `clamp_in_tube`, what `impl-camera` built on 2026-12-25), and what it runs into.
4. **Lay out the ways to mend it, not built:** the agreed one (in tunnels the eye rides the rails behind the cart, like a second cart; say where "tunnel" begins and ends, and what happens at a mouth), and any other you find worth their look, each with what it would feel like and what it risks of the things that must not come back. If a way can be shown cheaply as the same strip of pictures with the eye where it would be, do that on a branch; nothing lands.

## It ends in

A page for the user, `screenshots/camera-bends/index.html` in your folder: plain words first (what happens, why, what the choices are), then the strips and drawings; the pictures as dark as the game. Your findings at the top of this file, and the questions for the talk, each with your recommended answer. A report to me with `scripts\tell.ps1 orchestrator`.

## Know

- Main changes under you today: the mixed rock becomes the game's rock (`rock-game`), then the tunnel shapes (rough walls, steps). The camera's code is not theirs, but what it meets is: say on the page which rock you rode.
- `impl-camera` rests (`X:\Games\minecart-impl-camera`); its work is on main; `notes/rounds/camera.md` has what it measured and its open questions. Ask it short things.
- Builds: one at a time (`notes/PROCESS-gaia.md`, "Building"); **no build and no game while I have asked for quiet** (I tell you), and look for the user's game before each.
- Keep counts to what the user can picture (*"I'd rather take a look and judge those for myself"*).

## Read now

This file; `notes/rounds/camera.md`; `crates/minecart/src/plugins/camera.rs`; `notes/PROCESS.md` ("The orchestrator"); `notes/PROCESS-gaia.md` ("Building").

## If it cannot be found

If hidden rides show no catch, say so with what you tried, and ask me: the user can ride with F8 and mark a spot.
