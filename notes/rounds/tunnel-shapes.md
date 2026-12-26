# `tunnel-shapes`: the three tunnel ideas, built to ride

**Where it stands:** brief written 2026-12-25, 23:40, by `orchestrator`; a fresh pane `tunnel-shapes` for the night (Opus 5.6, high effort: what the user chose for every pane of the day; their word for the night: *"I'm leaving for the night, feel free to keep things cooking overnight..."*). Keep this line true.

## The user's words

- After riding the cave and the chasm: *"you made a circular(tube-shaped) clearning around the track... you used a square one for the timbered frame sections... it's better but it's too round/square in some spots and should feel more noisy... the round sections either need to feel like a natural cave or like something bored out the circular hole... a bore would be a bit less perfect... for small overhead sections, it felt too round... not man-made or natural"*.
- The direction they said yes to: short bits of rock overhead look natural, an uneven hole; long tunnels look blasted by miners (flat floor, arched roof, rough walls, a small step every few metres); timbered ones keep straight timber with rough rock behind it.
- After the pictures: *"I agree with the conclusion. A little for short areas, a lot for longer ones and timbered sections is probably good. We should also double check that shorter timbered sections (like one single frame, which should be the minimum btw) look right... I can look for that if you have something for me to try."*

So: **natural a little, blasted a lot, timbered a lot; one single frame is the least a timbered stretch has.** "Probably good": a direction to ride, not yet fixed.

## What is there

`notes/rounds/tunnel-pictures.md` is the whole groundwork: what each idea takes to build (all three are a change of the passage's shape in `Pill::shape_at`, `rock/pass.rs`), what a build must see to, and the drawing code on the local branch `tunnel-pictures-code` (`examples/tunnel_pictures.rs`), which you may take from. Its maker `tunnel-pictures` rests in `X:\Games\minecart-tunnel-pictures` and answers questions (`scripts\tell.ps1 tunnel-pictures`).

**Not asked of the user yet, so build its maker's pick and say on your page "my choice, say no":** one frame up to about 5 m, two from there to 8 m, longer as today; two frames where a side is open to the cave; short is under 16 m; a step every 3.2 to 3.7 m; the rock behind the timber falls back up to about 1.2 m.

## The job

Build the three shapes into the rock of the new mine, on your branch, so that they can be ridden:

1. **The cart's room first.** The drawings put rock into the leaning cart's room at more spots than today (all but natural a little). A rule of its own, and a check seen to fail: under any rough shape no rock in the cart's room that today's passages do not have.
2. **One source for where the sets stand** (`stand_sets` in `dress.rs` and the rock's shape ask the same), so that rough rock falls back between the frames and meets them at the frames; no frame stands free, no roof comes down between frames with no frame under it.
3. No metre of track loses its hold; the checks of `mine-passages` stay green or you say which had to change and why.
4. Doors between two places keep their fixed rule (flat, 4.1 m, first set 2 m from the door: each place is dug by itself).

## It ends in

- **Rides the user starts by a double click**, in your folder: `ride-cave-tunnels.cmd`, `ride-chasm-tunnels.cmd`, and one long ride through a door (`--mine one`), each with its own copy of the game, each ridden hidden by you for a whole lap first, looking behind as well. Never a window; never while a game of the user's runs.
- **A page**, `screenshots/tunnel-shapes/index.html`: the picture spots of `tunnel-pictures` and its five short timbered bits, today and built, flipping in place, as dark as the game; five plain lines on top; what you chose for them to say no to; what a ride shows that the pictures do not.
- Your findings at the top of this file; that lands. **No code lands:** the user rides first.

## Your files meanwhile

On your branch: `gen/mine/rock/pass.rs`, `gen/mine/dress.rs`, and what the passages' checks need. **Not yours:** `rock/far.rs`, `rock/sight.rs`, `mine/joined.rs`, `plugins/place.rs`, `plugins/blend.rs` (`rock-mixed` changes how big the rock's pieces are, on a branch of its own; the user chose that rock, and your shapes will be drawn in it later: where a shape of yours only reads in the small pieces, say so). `app/bed_edge.rs`, `app/track.rs`, `gen/ground.rs` are `gravel-d`'s.

## Read now

This file; `notes/rounds/tunnel-pictures.md`; `notes/rounds/mine-passages.md`; `notes/PROCESS.md`, "The orchestrator"; `notes/PROCESS-gaia.md`, "Building" and "The user plays on this machine".

## If it cannot be done

Build what can be: one idea that rides is worth more than three half built. The user is away until morning: questions that are theirs go into your report, with what you chose meanwhile.
