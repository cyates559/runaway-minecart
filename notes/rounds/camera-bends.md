# `camera-bends`: where the riding camera catches in a bend, shown before anything is changed

**Where it stands:** brief written 2026-12-26 by `orchestrator`; a fresh pane `camera-bends` (Opus 5.6, high effort: the user's yes). Keep this line true.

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
