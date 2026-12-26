# `tunnel-shapes`: the three tunnel ideas, built to ride

**Where it stands (2026-12-26):** ridden by the user and accepted; the shapes go into the game on the mixed rock (`notes/DECISIONS.md`, 2026-12-26). **No code is on main yet.** It waits for `rock-game` to land the mixed rock; the orchestrator says when. The code is the local branch `tunnel-shapes-code` (4abc3a4, on main as of 09c492d, on no remote) in `X:\Games\minecart-tunnel-shapes`: do not remove that folder or branch before it has landed. The pane that built it is worn out (summarized twice); a fresh one lands it. Keep this line true.

## To land it (for the fresh pane)

Work in `X:\Games\minecart-tunnel-shapes`: the branch, the build, the pictures and the scripts are there.

1. Take main in. A trial merge with c04f0dc (gravel C and the quicker digging in it) had no conflict; `rock-game`'s work was not in it. Expect it in `rock.rs`. My changes there: `Rock::of` takes the whole `&Digging` where it took `trim`; `uneven_beside` is asked in **both** `Rock::density` and `Rock::rocky`, through `Pill::drift`. Forget one and two tests fail.
2. Look at the shapes on the bigger pieces before anything else. All sizes in `rock/pass.rs` (`HOLE`, `ROUND`, `FLARE`, `DIFFERS`, `ROUGH`, `BACK`, `ROOM`) were picked by eye on the 0.8 m pieces. At risk: the steps of a blasted tunnel (about 0.3 m) and the rock between two timber sets.
3. `ROOM` is a little wider than the cart's box because the triangles of the 0.8 m grid cut corners. Bigger pieces near the track would cut more, and **`tests/room.rs` would not notice**: it asks `Rock::solid`, which is the rock as drawn in 0.8 m pieces. Find out how near the track the mixed rock lets bigger pieces come; if they reach a passage's wall, the check must ask for the rock as it is then drawn, and be seen to fail again (switch the room rule off).
4. Before landing: the three `ride-*-tunnels.cmd` say that none of it is on main, and the first commit says "never to land as it is"; drop the one, reword the other. The website's features.txt line belongs in the same commit (CLAUDE.md).
5. The whole gate was never run on this code. The chasm has 27 m of loose thin rock where 28 is the limit (`place_roof`).

**Scripts**, in `screenshots/tunnel-shapes/tools/` (that PC only), run from the checkout's root in Git Bash; the first two want the tests built with `--release`, and write their output beside themselves:

- `checks.sh <tag>`: the cart's room and the passages in the cave, the chasm, the shaft and tunnel ground, four at a time (not mine one: `room` has two more tests for it). `laps.sh`: `place_lap` and `place_roof`. Both take the newest test program there is, so after a failed build they run the old one.
- `pairs.sh <today|tunnels> <cave|chasm>`: the page's spots in the game, from `target/ride/<name>/minecart.exe`. For a before-and-after on the mixed rock, `today` must become a fresh copy of main's game; the one there is older than the mixed rock. `pair.ps1` lays the two side by side.
- `ride.sh <cave|chasm|mine> <ahead|behind> <last metre> <step>`: a hidden ride with pictures (it starts the `ride-*.cmd`); `sheet.ps1` puts them on one sheet. `cuts.sh`: the cuts through the rock.

## What came out

- **Rides** (on the small pieces, before the mixed rock), by double click in `X:\Games\minecart-tunnel-shapes`: `ride-cave-tunnels.cmd`, `ride-chasm-tunnels.cmd`, `ride-mine-tunnels.cmd` (mine one, through its door). All three use one copy of the game, `target\ride\tunnels\`.
- **Ridden hidden**, a whole lap and more each, ahead and behind (double pace, a picture every 25 m): nothing in the way, nothing missing, no "More than 65535 distinct".
- **Blasted tunnels change the most**, and read well in the game's dark. **Natural holes** no longer look bored.
- **Rough rock behind the timber is hard to see while riding.** The rock falls back as planned, but between the frames it is dark; today and new look much alike from the cart. The drawings were brighter and promised more. The page says so. If the user wants more: deeper (`BACK` in `rock/pass.rs`), or light between the frames.
- **One single frame looks right** (cave, 330 m on the display).

## For the user to say no to

One frame up to 5.25 m, two up to 8 m, longer as today; two where a side is open to the cave; short is under 16 m; a step every 3.2 to 3.6 m; rock behind the timber back up to about 1.2 m. Not in the brief, chosen here: the cave's wall just outside a mouth is uneven too; next to a door the rock is plain for 2 m and gets rough over the next 2.

## What was checked

- **The cart's room:** new `tests/room.rs`, plain against rough in the cave, the chasm, the shaft, tunnel ground and both places of mine one. No rock in the cart's room that is not there today (at fewer spots than today everywhere), every frame stands, no roof comes down away from a frame, no metre loses its hold (0 m before and after). **Seen to fail** with the rule switched off: 46 spots of new rock in the cave, 63 in the chasm.
- **One source for the frames:** `Passage::sets()` in `rock/pass.rs`; `dress.rs` and the rock's shape both ask it. The passages themselves (from where to where, flat or round) are the same as today's; only short timbered bits have other frames.
- Green on the final shapes: `passages`, `place_lap`, `place_roof`, `plates`, `same_rock`, `mine_ride`, `drawn_rock`, and the library's tests under `mine::`. **Not run: the whole gate**, since nothing lands.
- **Two checks changed.** `passages`: a natural hole also counts as closed when its roof comes down 2.6 m aside, not only at 2.0, because a track above can cut its uneven roof level. `no_pits_in_a_round_wall` holds unchanged for plain passages; a second one for rough walls lets the face of a step pass.
- Loose thin rock (`place_roof`): cave 5 m, chasm 27, shaft 19. The limit is 28, so the chasm is close to it.

## For whoever goes on

- `Digging::rough` (on by default there) switches between the shapes and today's passages.
- **Not tried with the bigger, mixed rock** of `rock-mixed`. The steps are about 0.3 m high and were only seen in the 0.8 m pieces, so they may blur where bigger pieces reach the wall.
- Not looked at: flicker over the rough walls (all of it is stills), the shaft and mine two in the game, every way of mine one with choosing.
- `examples/tunnel_pictures.rs` draws a spot plain or rough; `examples/ride_legs.rs` prints which line a lap is on, by the metre.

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
