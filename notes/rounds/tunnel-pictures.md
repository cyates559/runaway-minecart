# `tunnel-pictures`: three ideas for the tunnels, as pictures to compare

**Where it stands:** pictures and page done 2026-12-25 (`tunnel-pictures`, Opus 5.6, high effort); the user read the page the same day and agrees with the pick below, as a direction to build and ride (`notes/DECISIONS.md`, "the strengths of the three tunnel ideas"): `screenshots/tunnel-pictures/index.html` in `X:\Games\minecart-tunnel-pictures` (not in git). Nothing of the game has changed. A new part at the page's top, later the same day, shows short timbered bits with one frame; it waits for the user.

## Short timbered bits: one frame, two, or as today

The user: *"shorter timbered sections (like one single frame, which should be the minimum btw) look right... I can look for that if you have something for me to try."* Five spots, each as today, with two frames and with one, the last two with the rough rock "a lot"; from the cart twice, from outside, and cut open along the track. The page flips them in place (keys 1, 2, 3).

What the hole has over and beside **one** frame, 0.2 m inside its mouths (at the frame itself the rock is within 0.15 m, but for the open side in the third row):

| Spot | Long | Frames today | Hole higher by up to | Wider on a side by up to | To my eye |
|---|---|---|---|---|---|
| Chasm line 4, 91.0 to 94.5 (a side track) | 3.5 m | 2, 1.3 m apart | 1.25 m | 1.15 m | right, better than two |
| Cave line 3, 139.0 to 142.5 (a side track, a bend) | 3.5 m | 2 | 1.35 m | 1.10 m | right |
| Cave line 2, 276 to 281 (on the lap) | 5.0 m | 2 | 0.65 m | 0.95 m; the left is open | weak: the left post stands free, 3 to 4 m from the wall, as today |
| Chasm line 0, 400 to 406 (on the lap) | 6.0 m | 2 | 1.65 m | 1.30 m | just about right |
| Chasm line 1, 157.0 to 164.5 (on the lap) | 7.5 m | 3 | 1.85 m | 1.10 m | not right: small in the middle of a wide hole |

**What I would take (on the page as "say no"):** one frame up to about 5 m, two from there to 8 m, longer ones as today; two where a side is open to the cave. Not yet asked of the user.

**What a build has to do:** the sets are placed in `stand_sets` (`dress.rs`), always one at each end; the rock's shape has to ask the same source where they stand. Between frames the noise can still bring the roof down to a frame's height with no frame under it (chasm line 0 at 400.7, one frame): keep it higher there.

**Checked in the cave and the chasm, one frame and two:** no metre of track is held by nothing. In every bit under 8 m that is not at a line's beginning just the one frame, or the two, stand; none falls out. Rock in the strict cart box: cave 49 and 54 spots of 685 (63 with the rough rock and today's frames), chasm 76 and 82 of 928 (84).

**A fault seen beside it, in the game as it is:** two points of rock stick up between the ties of chasm line 0, about 398 m, just before that passage, on a bridge's end. In today's picture too. I changed nothing.

**Not looked at:** the ideas moving, in the game. The drawings are of main at `20418c6`, before the new gravel edge and the mend of the dark plates. At the cave's line 3 the timber of the track above changes a little with the rougher rock.

## What came out

All three ideas could be drawn, each in two strengths (a little, a lot), in the tangled cave, at spots on the user's lap. **None needs finer cells to read.** Cells of 0.4 m make the blasted steps crisper and cost four times the triangles.

| Triangles a metre of tunnel | Today | A little | A lot | A lot, cells of 0.4 m |
|---|---|---|---|---|
| Short, natural (line 1, 250 to 258) | 392 | 373 | 356 | 1,446 |
| Long, blasted (line 0, 24 to 48) | 300 | 287 | 305 | 1,226 |
| Timbered (line 0, 394 to 414) | 258 | 281 | 308 | 1,271 |

These count the hole's own surface at one spot each, not the whole view.

**What I would take:** natural a little, blasted a lot, timbered a lot, today's cells.

**What each would take to build.** All three are a change of the passage's shape in `Pill::shape_at` (`rock/pass.rs`); the mesher follows any shape there by itself.

- **Natural:** big bumps on the hole, and on the roof under a line that runs above (without that it stays an arch), and on the raised rock beside the passage (without that the tube goes on outside it). A lot breaks windows through thin rock: not to be built so.
- **Blasted:** a profile that flares over 3 to 4 m and steps back. It has to know where its passage begins and ends.
- **Timbered:** rock on the cap and posts within 0.4 m of a set, back from them between. It has to know where the sets stand: in the drawing the rule from `dress.rs` is copied and leaves out doors; a build needs one source for both. `find_holes` has to look farther out for the wall, or every bay counts as a window.

**Checked in the cave and the chasm (seeds 3 and 8), each idea in both strengths:** no metre of track loses its hold.

**Not right in the drawings, a build must see to it:**

- **The cart's room.** A rough count (a box 2.2 m wide, up to 3.1 m over the rails, leaning with them, every half metre of passage) meets rock at 60 spots of 686 in today's cave and 14 of 930 in today's chasm, so the box itself is stricter than the game. With the ideas it is up to 117 and 114. Only natural a little stays at today's count (56 and 14). The room for the leaning cart needs a rule of its own under any rough shape.
- Changing one idea moves some passages between round and timbered, because the sort goes by where a passage begins. The picture spots were held as today by hand.
- Lamps go from the wall to a post where the wall is too uneven to hang them.

**Not looked at:** the camera against rough walls; the time to get a place ready; the ideas in the game itself, moving. The pictures are the headless camera's, brighter than the game.

**What I would not do:** halve the cells for this; build natural a lot; turn today's short timbered passages into natural holes without asking (they stayed timbered here).

**My choices, on the page as "say no":** short is under 16 m; a step every 3.2 or 3.7 m; upright walls for 2.5 m; the rock behind the timber falls back up to about 0.6 or 1.2 m.

The drawing code is on the local branch `tunnel-pictures-code` (`examples/tunnel_pictures.rs`, `--idea 11` to `32`), never to land.

## The user's words

After riding the cave and the chasm on 2026-12-25:

*"I think I see what you did to make the rock "less thin" and less blocky overhead, you made a circular(tube-shaped) clearning around the track... you used a square one for the timbered frame sections... it's better but it's too round/square in some spots and should feel more noisy... the round sections either need to feel like a natural cave or like something bored out the circular hole... a bore would be a bit less perfect... maybe it's close enough, but for small overhead sections, it felt too round... not man-made or natural... not sure how to solve that issue we should chat about it."*

The direction they said yes to in outline (`DECISIONS.md`, 2026-12-25), each still theirs to change once they see it:

- **Short bits of rock overhead** look natural: an uneven hole.
- **Long tunnels** look blasted by miners: flat floor, arched roof, rough walls, a small step every few metres.
- **Timbered ones** keep straight timber, with rough rock behind it.

*Pictures to compare before anything is built.*

## What is known

- A round passage today has bumps of 22 cm that are 5 m wide (`UNEVEN` in `gen/mine/rock/pass.rs`), so it reads as a pipe. Short passages under thin rock are always flat and timbered. How today's passages are made: `notes/rounds/mine-passages.md`.
- Rock is drawn in cells of 0.8 m near by. Nothing finer than that shows without more triangles. Whether more triangles are allowed is being measured by another pane (`notes/rounds/detail-cost.md`); so show each idea **in today's cells and in cells half that size**, and say which idea needs the finer ones to read at all.

## The job: pictures, no code for the game

For each of the three ideas, **one spot, the same camera, today beside the idea**, seen as the rider sees it (from the cart, with the cart's lamp and the mine's lamps), and once from outside so the shape can be read. Take spots the user has ridden: the tangled cave and the chasm (`notes/rounds/mine-2.md` says how to get there). Where an idea can be read two ways (how rough, how big the steps), show two strengths, not more.

You may change whatever you like on your own branch to make the pictures (`examples/rock_view.rs` draws a place with the game's own timber and lamps). None of it lands.

## It ends in

**A page**, `screenshots/tunnel-pictures/index.html` in your folder: five plain lines first (what they said, what each idea is), then for each idea today and the idea side by side, large. Plain words; any word they have not used themselves is explained where it first stands. No question dialog: tell me (`tell.ps1 orchestrator`) when the page is there, and I put it before them.

## What has to stay true

- Nothing of the game's code lands; what lands is this file with your findings at the top (what each idea would take to build, what it would cost in triangles, what you would not do).
- The look is the user's to design. Draw what they described; where you had to choose, say so on the page as "my choice, say no".
- Nothing is taken from anybody else's work: no reference pictures.

## Read now

This file; `notes/rounds/mine-passages.md`; `notes/PROCESS.md`, "The orchestrator"; `notes/PROCESS-gaia.md`, "Building" and "The user plays on this machine".

## If it cannot be done

If an idea cannot be drawn without building most of it, draw the other two, and tell me what the third would take.
