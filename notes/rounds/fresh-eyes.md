# Fresh eyes: everything new, ridden and looked at (side pane `fresh-eyes`)

Brief: `night-panes.md`, "`fresh-eyes`". Opus 5.6. Started 2026-12-25. No code changed.

**First list: `--mine one` and `--mine two`, main at 4df7a72**, before `mine-passages`, the second step of `mine-roof` and `faults`' bridges. Once those are on main: build again, the cave, the chasm, the shaft and both mines once more.

## For the user

**Both rides hold together.** The bot came through a lap of each. The caves look big, other tracks and their lamps are in view nearly everywhere, and you cannot see where one place ends and the next begins. In the pictures nothing stands in the cart's way, no rails run into rock and there is no hole to the outside.

**What you would most likely object to is rock that still looks made of boxes:** broad flat plates over the track, cut off square, and big blocks with ruled edges. After that, a timber frame that stands on its corner in the open, and slanting props that hide your cart when you look behind you in the shaft.

Ten pictures, five good and five doubtful:

file:///X:/Games/minecart-fresh-eyes/screenshots/fresh-eyes/index.html

(On this PC only; they go when this pane is closed.)

**Only you can answer these:**

- **May timber pass between you and your cart?** The camera keeps out of rock but not out of timber. In the shaft the props of the track above cross the picture. It shows how deep in the timber you are, and it hides the cart for a moment.
- **Should the grey gravel run on, or come and go?** It lies in short pieces between stretches on timber, some only about 10 m long, each with a pointed end. (Which edge the gravel gets is `gravel`'s question; this one is about how often it starts and stops.)

## The list, worst first

Metres are what the game shows at the bottom left. Pictures: `screenshots/fresh-eyes/`, `one-ahead/shot-006.png` and so on; "behind" is the camera swung right round.

| | Where | What you see | Picture | With |
|---|---|---|---|---|
| Flat plates | mine two, 840 to 879 m | A broad flat plate of rock hangs over the track for 40 m and ends in a straight, square edge; a few posts stand under it | `two-behind/shot-043`, `two-views/view-01` | `mine-roof` |
| | mine two, 1,119 m | Looking back: one ruled edge right across over two tracks, with thin ribs and slots in it. Ahead: thin flat plates overhead | `two-behind/shot-056`, `two-ahead/shot-056` | `mine-roof` |
| | mine one, 780 m | A square slab comes out of the wall over the track | `one-ahead/shot-039`, `one-views/view-05` | `mine-roof` |
| Boxes | mine one, 1,057 m, behind | A huge block with ruled edges hangs out of the wall beside the track | `one-behind/shot-053` | `mine-shape` |
| | mine one, 1,120 m | Square blocks in steps over the mouth of a timbered passage | `one-ahead/shot-056`, `one-views/view-14` | `mine-shape` |
| | mine one, 120 m; mine two, 300 m, behind | Square pits and cubes in the floor under a flat ceiling; a stepped mass with a flat underside | `one-ahead/shot-006`, `two-behind/shot-015` | `mine-shape` |
| Frame on its corner | mine two, 959 m, behind, on the track that leaves to the right | A whole four-sided timber frame round the banked track stands on one corner like a diamond, in the open, and holds nothing | `two-behind/shot-048`, `two-extra/view-05` | `faults` |
| Props before the camera | mine one, 301 to 460 m, worst at 439 m, behind | Slanting props of the track above cross the picture; at 439 m one hides the cart. They do reach the wall | `one-behind/shot-022`, `one-views/view-04` | `impl-camera` |
| | mine two, 861 m | A trestle's leg passes close beside the camera | `two-ahead/shot-043` | `impl-camera` |
| Patterns in the rock | mine one, 961 m (clearest), 220, 657, 1,081 m; mine two, 1,139, 1,218 m | Small dark triangles in even rows, like fish scales or a chessboard; at 1,218 m like a ploughed field | `one-ahead/shot-048`, `crop-scales.png` | `mine-shape` |
| | mine two, 300, 959 m | Dark bands with square corners on far walls, like pipes drawn on them | `two-ahead/shot-048`, `two-behind/shot-015` | `mine-shape` |
| Rock at the rail | mine one, 961 and 980 m, on the neighbouring track | Two or three stumps of rock stand up at the near rail and cover it from your side. In the picture from above the rails themselves look free | `one-ahead/shot-049`, `crop-stump.png`, `one-views/view-10` | `mine-roof` |
| Gravel in pieces | mine one, 120, 700, 780, 900 m; mine two, 340, 758, 840 m | The grey bed stops and starts with pointed, ruled ends; at 340 m an island of about 10 m | `two-ahead/shot-017` | `gravel` |
| Two lamps | mine two, 479 m, behind | Two lamp posts right beside each other between two tracks, one for each | `two-behind/shot-024` | `mine-passages` |

## Looked at and dropped

- The feet of the shaft's slanting props: they go into the wall (`one-views/view-02`, `view-04`).
- Fine dots near lamps (mine one 780 and 978 m, behind; mine two 81 m; `crop-dots.png`): the half step of the size blend, which turns round with every picture. `mine-far-rock` tested it on one still view: an odd number of pictures apart the pattern is turned round, an even number apart it is the same but for one pixel. Any still of rock that is changing size shows it; whether it can be seen in motion only the user can tell.
- A lump that seemed to hang from the ceiling at 340 m in mine two: part of the ceiling (`two-views/view-06`).
- The lamp post at 1,080 m in mine one that seemed to stand in a beam: it stands on the ground beside the track (`one-views/view-12`).
- A trestle's leg with a piece missing, seen from 1,059 m in mine two, on a track far below: not settled. A strip of rock seems to lie across it (`crop-post.png`).

## How it was looked at

- Four rides with the bot, one lap each, a picture every 20 m: 57 ahead and 57 behind in mine one, 70 and 70 in mine two. All were looked at on sheets, some forty in full size. Then 34 pictures from the side at the doubtful places.
- **What this cannot tell:** whether anything flickers or stutters. These are stills, on a PC that other panes had busy.
- The ways that leave the two rides were seen from the rides only, not ridden.
- Left out because it is known and being worked on: single frames that touch no rock, thin rock between two tracks, beams of short bridges lying in each other. Skipped: `--lap obstacles` (`obstacles-review.md`).

## State

- First list: done, the owners told. Next: wait for `impl-mine-2`'s word that the three have landed.
- **To look at again when `mine-roof` says its second step is on main:** the flat plates (mine two 840 to 879 and 1,119 m, mine one 780 m). That step may change them; `mine-roof` has not looked at those spots yet, so they count as open. It does not aim at the boxes, the patterns in the rock or the stumps at the rail; the cause of the last two is not known yet. All four are in its round file.
- **Who has what** (`impl-mine-2`): the boxes, ruled edges, square pits and fish scales went from `mine-roof` to the new pane `mine-shape`; `mine-roof` keeps the slabs over a track. The dark bands on far walls were not named; I put them with `mine-shape`, as the same kind as the fish scales. The stumps at the rail were not named either and stay with `mine-roof`.
- **The frame on its corner:** `faults` found it to be the one cross frame of a framed bridge of two bays, with no beams along its top. It leaves the posts and the cap out of a bridge that short and tells me when that is on main. Then look again there and at the beam bridges (changed at bb26d224c). The strip of rock across the trestle's leg on line 9 near 125 it looks at next.
- **Found through the chequered lamp:** rock far off can lie in front of a lamp on a wall, so some lamps fade out of sight (7 of 100 looks from 70 m on). It is `mine-far-rock`'s and in its round file.
