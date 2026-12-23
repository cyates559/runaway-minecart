# W2: the world rethought, in three layers (impl-w2-d, from 2026-12-21)

On paper only: nothing in the game changes in this round. It follows the user's words of 2026-12-21 (DECISIONS, "the last four open points of the requirements; the first thing to try" and "the rethink may use more panes and machines"): the requirements are exact (`notes/rounds/W-requirements.md`), any part of the world may be rethought against them, and the first thing to try is *"Bigger caves first, then tracks, and then expand the caves around the tracks (maybe to purposefully put extra tracks in view)"*.

The three layers, each from the seed and the place alone and each knowing only the layers before it:

1. **The hollows** (`minecart_gen::hollows`), which know nothing of the track.
2. **The tracks** (`minecart_gen::roam` for the network, `minecart_gen::link` for a link's real pieces), which may look at the hollows.
3. **The rock near each track shaped for it** (`minecart_gen::grown`, new): caves grown round the tracks.

## The first try: caves grown round the tracks. Built, measured, not judged by the user yet

**What `minecart_gen::grown` does.** It takes the links near a place (each as its rail points every 3 m, a `Strand`) and gives one field of rock and air for all three layers (`Grown::sd`), from four things:

- **The cut**: every track, mined or not, has room for the cart (2.4 m radius, centred 1.3 m over the rails). Where nothing else opens the rock, that is a mined drift.
- **The swell**: where a track is in a hollow or beside one, the hollow's own walls move out round it by up to `swell` metres, fading to nothing `swell_reach` from the track and held back under the rails, so the floor stays about where it was. This is "expand the caves around the tracks" taken literally: the shape is the hollow's own, larger.
- **A cave of the track's own**: how open the rock is at a rail point runs from 0 to 1. It is 1 in a hollow, falls with distance from one (`near`), and is `zone_open` in zones of cavey rock (`zone_share` of the world, from the place alone). It then spreads along the track, falling to nothing over `taper` metres, through the nodes too. Above `drift_under` the track has a cave: a natural bore (3.4 m) at the low end, a tube up to `most` (7.5 m radius) at the high end, rough-walled, its floor a little or well under the rails and the track anywhere between its walls, all from the place. **Where it is most open it spreads as the first layer's ribbons do** (added after the page below): into a cavern (lying flat, to 16 m floor to roof and 70 m wall to wall, pillars left standing) or a chasm (on edge, to 11 m wall to wall and 60 m top to bottom, the track along one wall), which of the two and how much from the place; `spread_share` and `flat_share` are the dials.
- **A room at a junction** (added 2026-12-22): where three lines or more meet and any of them has a cave, every one of them is at least `room` open there (0.85), less along each line to nothing `room_reach` (45 m) on, so the lines that meet stay in each other's sight. A junction in solid rock stays mined.
- **Chambers**: where two tracks that share no node pass within `view` (40 m) of each other, a chamber may join them (the chance `view_chance`), so that each is in the other's sight.
- **Rock kept under every track** (added after the page below was drawn, so not in its numbers): a bar of rock 1.8 m in radius under the rails that another track's cave, a chamber or a swollen hollow may not take. A track that crosses them rides a ledge or a bridge of rock (the user: *"the track could also come with rock piers"*). A track's own cave and the hollows as they were are not held back.

`Grown::made` says what each rail point is in (mined drift, natural bore, cave, a hollow of the first layer) from the room round it in the finished field; `Grown::holds` says what would hold it by the supports' reaches (the drift's floor, the ground within 1.8 m, a trestle's floor within 16 m, a wall within 7.5 m, a bridge where nothing is in reach for at most 36 m, and "piers" where it is longer than that). The field near a track is the same whatever other links are handed in, provided every link that comes within `GrowParams::far` is among them (tested).

**How to run.** `cargo run --release -p minecart_gen --example grown -- [--seed 1] [--seeds 1] [--rides 12] [--km 3] [--numbers] [--only none,less,grown,more,tall] [--tune key=value,...] [--view-rides 2] [--cost 36] [--cost-far 0] [--views 7] [--out screenshots/w2/grown]`. It rides the network with real pieces (8 m turns), prints the table as Markdown and writes `index.html` with maps and views from the cart. `--tune` takes the network's dials (`cell layer fall0 fall1 long second air rocknodes apart in radius`), the growth's (`near swell sreach zone zopen wave bore most taper view chance rough drift`) and the hollows' caps (`tall wide`). Pictures are in `screenshots/w2/grown` (not tracked).

### What it found

All measured 2026-12-21 with the tool above, seed 1: the network's table from runs of 6 rides of 2 km, the rest from the page's run (8 rides, 17 km a setting, on the thinner network of the table's last column; settings A nothing grown, B the cave carries on 12 m after a hollow, C 20 m, D every dial up and 35 m, E as C on hollows twice as thick). Small samples: good for the size of things, not for the last digit. The page is `screenshots/w2/grown/index.html`.

**1. How much of a ride is in the open is now a dial.** With nothing grown 25 % of a ride is out of a mined drift; at B, C and D it is 53 %, 59 % and 75 %. The first dials tried were far too generous (74 to 98 %), because hollows are never far from a track: the dial that matters is `taper`, how far a cave carries on along the track.

**2. The busy network (layout C) does not work with real track, and no dial of this layer can mend that.** Nobody had measured how near real tracks come to each other.

| The network, real pieces, nothing grown | busy C (cells 100 m, layers 15 m, falls 6 to 27 m) | cells 200 m | cells 150 m, layers 22 m, falls 9 to 40 m |
|---|---|---|---|
| Nodes a cubic km | 1,830 | 580 | 659 |
| The nearest track of a link not joined to yours: at a middling place, at 1 place in 4, at 1 in 10 | **13 m**, 8 m, 5 m | 36, 20, 10 | 26, 15, 8 |
| Two tracks run through each other away from a node (within 3.5 m seen from above and 4.5 m in height), a km | **12.1** | 2.0 | 2.8 |
| Another track passes over or under with room (4.5 to 30 m), a km | 38.7 | 7.3 | 10.4 |
| A link: median, 1 in 10 over | 207 m, 252 m | 222, 663 | 279, 363 |
| Splits, merges a km | 2.8, 3.1 | 1.1, 1.8 | 2.0, 1.8 |
| Links that miss their slope band | 3.4 % | 10.3 % | 4.7 % |

- On the busy layout another track is 13 m away at a typical spot, and a track runs through another every 80 m of riding. Grown caves there merge into one space: 74 to 88 % of a ride open at any setting, up to 10 % of it with nothing in reach to stand on.
- Thinning the network to a third leaves 2 to 3 run-throughs a km and costs half the splits.
- **Why (reasoned, not measured):** every line falls about 1 m in 9, so a column of rock 100 m tall holds about 900 m of each line that passes down through it. A network that fills space with links about 200 m long therefore has a track every 15 to 35 m whatever its dials, and tracks laid without knowing of each other cross all the time. For such a network, how often junctions come and how crowded the rock is are one number: twice the junctions is four times the track.

**3. Most links carry tight ovals.** The maps show them on most links: the solver lays ovals and loops to use up length between nodes that are too close for their fall, and to find air. With caves coming to the track, the track no longer has to hunt for air.

**4. The rock is dear exactly where the tracks are.** Triangles of rock in the chunks within 60 m of the cart (the earlier pages' measure of "only what is near the track is built"; the budget for everything in view is 500,000):

| | average | most |
|---|---|---|
| The hollows alone, along the rides (24 places) | 318,000 | 652,000 |
| With every track's cut, nothing grown (A) | 452,000 | 906,000 |
| With caves grown (C) | 462,000 | 847,000 |
| The hollows alone, 400 m to the side of the rides (24 places, an earlier run) | 56,000 | 310,000 |
| The first look's page, at places with no regard to any track ("some") | 19,000 | 66,000 |

The first look measured where no track is. Nodes sit in hollows and links seek them, so a ride lives where the hollows are thickest, and there the approved hollows alone are over the budget at the worst place before any track, timber or grown cave. The cuts of the other tracks near by add about 130,000 more: the network again. Growing caves adds almost nothing. (If everything within 210 m were built it is about 7 million for the hollows and 10 to 11 million with the tracks, 2 places, an earlier run.)

**5. Stays are short.** With nothing grown a stay in a hollow is 15 m at the median (under a second) and a drift 48 m: the ride flickers. Growing caves lengthens the stays (39 m at B, 51 m at C, 147 m at D) but not the drifts (30 to 36 m), because the hollows as approved are many thin sheets that a track meets every 60 m or so.

**6. What holds the track** at C: the drift's floor 40 %, the ground 15 %, a trestle 35 %, a wall 4 %, a bridge 5 %, nothing in reach 0.6 % (a stretch every 8 km, 54 m at the longest). With nothing grown no stretch is out of reach. A trestle that reaches 20 m instead of 16 m (the user's offer) changes little at C (bridges 5 % to 4 %) and halves "nothing in reach" where there is more open air (D: 1.4 % to 0.6 %; E: 4.7 % to 2.5 %).

**7. Other lines in sight.** With nothing grown 74 % of places see no other line. At C 46 % see none and 21 % see four or more, with about 300 m of other track in sight on average and 860 m at one place in ten.

**8. Taller hollows (E)**, the user's question *"if the highest track is 16m off the ground, then why is the highest cavern also 16m?"*: with the hollows twice as thick a ride is 37 % in a hollow of the first layer (22 % before) and every link fits its slope band (5 % missed before), and four or more other lines are in sight at half the places. The price: 4.7 % of the ride has nothing in reach (a stretch every 1.2 km, 96 m at the longest), bridges carry 12 %, and the rock near the cart is 518,000 triangles on average.

**9. A track that does not seek the hollows hardly meets them.** `cargo run --release -p minecart_gen --example lines` lays straight lines falling at their depth's slope, anywhere and any way (60 lines of 1 km, seed 1; the rock's cost at 24 of them):

| The hollows | Of a line in a hollow | A stay: median (1 in 10 under, over) | Rock between two stays: median | Triangles within 60 m: average, most |
|---|---|---|---|---|
| as approved | 2.4 % | 9 m (6, 30) | 129 m | 87,000, 621,000 |
| the sheets twice as far apart (`sheet=190`) | 1.6 % | 12 m (3, 36) | 240 m | 41,000, 277,000 |
| that, thicker and spread wider (`sheet=190,tall=26,wide=16,spread=220`) | 2.4 % | 12 m (6, 42) | 234 m | 58,000, 316,000 |
| `sheet=260,tall=30,wide=18,spread=260` | 2.0 % | 15 m (9, 63) | 213 m | 55,000, 283,000 |

The hollows as approved fill about a fortieth of the rock. The 25 % of a ride in a hollow before today came from putting the nodes in hollows and steering for them. On the lattice a ride meets the first layer's hollows for a few seconds a kilometre, so what a ride is in will be made almost wholly by the third layer; and where the hollows are thick, they alone are over the budget (621,000 at the worst of 24 places), which thinner settings halve.

**10. Caves grown by the first layer's own regions put such a line about half in the open** (2026-12-21, after 9). A track now has a cave of its own wherever it is inside a system of hollows (`Hollows::system_at`, the same gate by region that opens the ribbons; `GrowParams::system`, and `system_in` for how deep in a system the caves begin), so a region's amount is one dial for both layers. The same 60 lines, `--example lines -- --grow`:

| The setting | Not in a mined drift | A natural stretch: median (1 in 10 under, over) | A drift: median | Held by: the cut's floor / the ground / a trestle / a wall / a bridge / nothing in reach | Triangles within 60 m: average, most (the hollows alone) |
|---|---|---|---|---|---|
| nothing grown | 2.9 % | 12 m (6, 33) | 129 m | 96.5 / 1.0 / 2.0 / 0.3 / 0.0 / 0.10 % | 111,000, 644,000 (87,000, 621,000) |
| caves grown, as set (`deeper` 0.1) | 51.6 % | 66 m (15, 420) | 165 m | 48.4 / 30.8 / 19.0 / 1.0 / 0.5 / 0.28 % | 134,000, 639,000 (87,000, 621,000) |
| caves beginning deeper in a system (`deeper=0.2`) | 40.8 % | 45 m (12, 303) | 132 m | 59.2 / 24.4 / 14.9 / 0.8 / 0.5 / 0.28 % | 129,000, 638,000 |
| caves from a system's very edge (`deeper=0.0`) | 63.1 % | 270 m (36, 558) | 192 m | 36.9 / 37.5 / 23.7 / 1.1 / 0.5 / 0.28 % | 139,000, 645,000 |
| as set, the first layer's sheets twice as far apart (`sheet=190`) | 49.9 % | 243 m (36, 429) | 252 m | 50.1 / 30.1 / 18.5 / 1.0 / 0.2 / 0.14 % | 89,000, 424,000 (41,000, 277,000) |

The share is a dial again, by region, with no steering for hollows and no junctions counted yet. The caves themselves are cheap (about 25,000 to 50,000 triangles near a place); what is dear is the first layer where it is thick, and spacing its sheets twice as far apart takes a third off the worst place and makes the stays in the open long (4 to 20 seconds at 20 m/s) instead of flickering.

**11. What is in view, against the budget** (2026-12-22). "Within 60 m" counts rock the cart cannot see and misses what it sees far off, so `--example lines` now also counts the chunks a look from the cart ends in, out to 210 m: 6,000 looks all round, and those within 55° of the way ahead (a camera looking down the track). A chunk counts whole once one look ends in it, so this is over what is seen. Three places on each of 24 lines; rock only, against 500,000 for everything in view:

| The setting | In view ahead: average, most | where the cart is in the open, in a drift | All round (to be built): average, most |
|---|---|---|---|
| nothing grown | 37,000, 235,000 | 142,000, 33,000 | 72,000, 546,000 |
| caves grown, as set | 84,000, 552,000 | 121,000, 38,000 | 168,000, 880,000 |
| caves that never spread (`gspread=0`) | 71,000, 479,000 | 100,000, 34,000 | 141,000, 794,000 |
| caverns to 40 m wide, chasms to 36 m deep (`cwide=40,deep=36`) | 78,000, 524,000 | 111,000, 37,000 | 154,000, 829,000 |

- A typical place in the open has about a quarter of the budget in rock ahead of the cart, a drift under a tenth.
- The worst of the 72 places is at the budget with rock alone, whether or not the caves spread: it is a thick system of the first layer seen through the track's cave. That is to be held by how far the game draws in the open and by the first layer's amount where it is thickest, in W3; it does not hang on the caves' shapes.
- Spacing the first layer's sheets twice as far apart is not the way: seen from above (`--example hollows -- --tune sheet=190`, pictures in `screenshots/w2/hollows-sheet190` beside `hollows-approved`) the systems fall apart into separate rooms and their joining caves into stray arcs, against the requirement that the hollows read as one labyrinth.

**12. The three layers together, on the lattice** (2026-12-22; the lattice: `notes/rounds/W2-lattice.md`). The page: `screenshots/w2/rethink.html` (a start page by hand) and `screenshots/w2/layers/index.html`, made by

`cargo run --release -p minecart_gen --example grown -- --rides 8 --km 2 --cost 16 --sight 12 --out screenshots/w2/layers --tune lattice=1,swingdeep=150,lsecond=1` (15 minutes, most of it the cart views; `--numbers` for the table alone).

How much of the rock is cavey along the tracks is one dial (`GrowParams.system_in`, `--tune deeper=`): how narrowly the first layer's systems of hollows are counted. Three seeds, 8 rides of 2 km each (51 km a column), the lattice as first built:

| `deeper=` | Of a ride, not in a mined drift | The track's own cave as a passage / a cavern / a chasm | A natural stretch: median, 1 in 4 over, 1 in 10 over, m | A mined drift: the same |
|---|---|---|---|---|
| 0.4 (the page's B) | 34 % | 20 / 2.7 / 1.0 % | 81, 126, 333 | 180, 309, 483 |
| **0.25 (as set, C)** | **48 %** | 31 / 4.0 / 2.3 % | 84, 276, 642 | 150, 294, 441 |
| 0.1 (D) | 65 % | 44 / 5.2 / 4.5 % | 147, 513, 807 | 159, 246, 369 |

From the page's own run (seed 1, 17 km a column, the headings turning faster with depth), at C: 43 % of the ride out of a drift; what holds the track: the drift's floor 57 %, the ground 27 %, a trestle 15 %, a wall and a bridge under 1 % together, **nothing out of a support's reach** at 16 m or at 20 m (so the trestle can stay at 16 m); another line in sight at 43 % of places (two at 17 %), about 55 m of other track in sight on average; rock in view ahead within 210 m 86,000 triangles on average and 232,000 at the most of 12 places (132,000 where the cart is in the open, 21,000 in a drift); no two tracks through each other, none off its slope band.

- **A junction in open rock is a room that reaches between its lines** (`GrowParams.between`, 70 m): the rock between two lines that leave a junction, or two that come into it, is open while both are in the room and no further apart than that. Before it each line kept a tube of its own and the other was out of sight 15 m from the junction. With it, on a sample that was 68 % in the open, one other line was in sight at 31 % of places and two at 2 %; now, at 43 % in the open, one at 26 % and two at 17 %.
- **A ride that heads every way is a dial of the lattice** (`swingdeep=150`: the field of headings turning with depth): 11 of 12 points of the compass on a 3 km ride, every claim of the lattice holding. The table is in "Job 2" below.
- **Most of a track's own cave is a passage** 7 to 15 m across; caverns and chasms are about a sixth of it. More of them is one dial (`spread=`); not judged.
- **Windows between tracks that are not joined do nothing on the lattice**: the nearest such track is the one two layers down in the same column, 35 to 42 m under, a steep look from a cart. Not pursued.
- Not measured: more than one seed for the views and the cost; the supports themselves (the reading here is by probes, not the chooser of W1).

**13. The user's two concerns with the lattice, checked** (2026-12-22, after the page; DECISIONS, "two concerns with the lattice"). Rides traced from above are now drawn by `examples/grown` (`<setting>_paths.png`); six rides of 4 km, seed 1, nothing grown, `--tune lattice=1,...`:

| | as first built | `swingdeep=150,lsecond=1` | and `nudge=45` | and `warp=90,warpscale=400` |
|---|---|---|---|---|
| Of the 12 points of the compass a ride heads to (middling, least); how far it ends from its start | 7, 7; 60 % | 12, 12; 14 % | 12, 11; 12 % | 12, 11; 16 % |
| Splits, merges a km | 2.8, 3.3 | 2.1, 3.3 | 1.9, 3.1 | 1.9, 3.2 |
| Links off their band; run-throughs; the nearest an unjoined track comes | not read | not read | 4.7 %; 0; 25 m | 5.6 %; 0; 19 m |
| Tightest bend; degrees turned a km | not read | not read | 8 m; 687 | 8 m; 739 |

- ***"the player isn't traveling in a random direction, always forward or to the side"*: right.** As first built every ride is a staircase heading one way. With the headings turning by depth a ride curls through every direction, but every link is still one step along one of four diagonals: octagons and battlements (pictures in `screenshots/w2/paths-*`). With the nodes far off the grid as well the grid no longer shows in a ride; what it costs is in the table, and the solver's small loops appear where two nodes come too close.
- ***"we won't ever get a track going under another track or above another track"*: right**, and by construction: every link is in a box of its own. Of the nodes 9 to 14 % are level crossings (0.4 to 1.0 ridden over a km) and 22 to 33 % a merge and a split at once.

Two facts say what is free (the pane's reasoning; to be held by a test wherever they are leaned on):

- **A line that keeps falling cannot meet itself.** Two points of one line are apart in height by the grade times the track between them, so within 4.5 m of height they are within 45 to 60 m of track; a track comes back to itself in that length only by a full circle tighter than 4.5 m / (2π · grade): about 10 m, 16 m at the gentle edge of the band at the top. A spiral, a stack of hairpins or any loop is safe in itself whatever its shape.
- **Links of different gaps cannot meet except near a node they share.** Within 4.5 m of the layer between them, the upper link is within 60 m of its end node and the lower within 60 m of its start node, and the nodes of one layer are 200 m apart. Where a link passes over a link of the next gap they are therefore 15 m or more apart in height. The boxes are needed only between links of one gap.

What follows: a track passing **closely** over another (5 to 12 m) can only be had of a line over itself (a loop, a spiral, a switchback: Job 2's long links) or at a node, where two lines that would cross on the level pass one over the other (a **flyover**, item 4 of Job 2). Crossings 15 m and more apart could be had everywhere by shifting each layer's grid against the last; not pursued, they would show only in very tall caves.

**Decided by the pane: the lattice stays as the skeleton; its nodes go far off the grid; it gets flyovers and the long links.** Considered and set aside:

- *Every line a shifted copy of one master curve* (lanes side by side, crossovers between them). Safe by the first fact's reckoning and full of close crossings wherever the curve turns, with flowing lines; but all lines at one depth turn together, so a choice at a split changes nothing of the ride's shape.
- *Every line wandering in a patch of ground of its own, with crossovers between patches.* Free shapes and many loops; a new network to build, its crossovers safe only by checking each against its neighbours, and its shapes those of Job 2's long links anyway.
- *Two lattices woven half a gap apart.* A close crossing in every box, but only while links run straight through the middles of their boxes, which is the grid look again.

**14. A track over a track, in the caves' layer** (2026-12-22, while the long links were being built; `grown.rs`, `examples/grown`). A track passing over a track is worth nothing unseen: in solid rock a spiral is a corkscrew drift and a flyover two tunnels with 0.7 m of rock between. Built, each from the tracks alone:

- **A well** (`GrowParams.well`, `Well`, `Grown.wells`). Where a track goes round and comes back over itself going the same way (found from its points: the first return within 1.5 m from above, 36 to 330 m of track later), the ground it circles is open from 4.5 m over its highest pass to 1.5 m under its lowest: upright, round for a spiral, long for a lap (two half turns with straights between), its wall 0.6 m inside the rails' middle line and a third as rough as a cave's. The rock kept under the rails holds against it, so the track is on a ledge half in the open and every pass sees the others across the well. The track has no cave of its own there (a cave round stacked coils leaves their ledges hanging in air). A stretch whose lap is not a simple one (the well would stand under 7 m or over 34 m from the rails, or 5 m nearer one part than another) gets none.
- **A flyover has a room whatever the rock.** Lines that end at one node at different heights (3 m or more apart) make it a room as open as a junction's (`room`), so the pieces between its lines are made and each line sees the other on its way in. No word from the network is needed for it.
- **A ledge counts as out of a drift**: `Grown::made` says cave where two of the five ways are open and one of them for 12 m (before: three of five). It moves the share of a ride out of a drift a little wherever a track runs along a big room's wall; not re-measured.

Held by tests (`a_spiral_goes_round_a_well_and_every_coil_sees_the_next`, `a_lap_goes_round_a_pit_and_sees_its_far_side`, `at_a_flyover_each_line_sees_the_other_on_its_way_in_whatever_the_rock`, `a_track_that_passes_close_over_another_in_open_rock_rides_a_bridge_of_rock`): ground under every point of a spiral and of a lap, the wall outside a spiral standing, the next and the last coil and the one under that in sight across the well, the far leg of a lap and the way out under the way in in sight.

Looked at from the cart, by hand before the network had any (`--demo spiral`, `--demo lap`, `--demo-flyover 5.5` in cavey rock and `-5.5` in solid rock; `screenshots/w2/round`) and on the lattice's first real spiral (`--long x,layer,z`, seed 1, `lattice=1,swingdeep=150,llong=1`, node [-2,-26,4]; `screenshots/w2/long`): a spiral reads as a shaft with the track winding down its wall, three coils in sight below; a lap as a pit with the far leg on the wall across and the way out below; a flyover as the other track's rails crossing overhead, or passing under on one side. Not good: at a flyover in open rock the upper track hangs over the lower one's cave with a lump of kept rock under it, so it wants a trestle whose bents stand clear of the lower track (the supports are not on this field yet); a ledge is flat rock and a tight turn is banked to 64 degrees; a picture along a long link takes 50 s (`--long` is seven places, ten minutes); the switchback at [0,-26,2] goes round twice on two overlapping laps (two wells), so one pass crosses the other lap's pit on a bar of kept rock under the rock that carries the pass above (told to `impl-w2-lattice`; shown to the user as not judged).

Measured with them (seed 1, six rides of 4 km, 25 km, setting C, `--only grown --numbers --sight 6 --tune lattice=1,swingdeep=150,llong=1`): spirals, switchbacks, ovals 0.48, 0.16, 0.24 a km of ride (a long link every 1.1 km), **wells ridden round 1.37 a km**, least height between two passes 7.7 m; splits, merges 2.4, 3.6 a km; out of a mined drift **53.1 %** (a natural stretch 120 m at the median, a drift 69 m); held by the drift's floor 46.9, the ground 38.9, a trestle 13.0, a wall 0.9, a bridge 0.4, nothing in reach 0.00 %; no link off its band, nothing through anything, no line's end; nodes: one in one out 7, split 20, merge 21, merge and split at once 46, level crossing 6 %, **level crossings ridden 0.3 a km**; rock in view ahead within 210 m 81,000 triangles on average, 187,000 at the most (all round 215,000, 495,000); 1,144 degrees turned a km, half the turning tighter than 16 m; compass 12 of 12, a ride ends 9 % of its length from its start.

**What that says of the flyover.** With long links in, a level crossing is 6 % of the nodes and ridden over once in 3 km, so a flyover at two in three of them (Job 2, item 4 as written) would be met once in 5 km: too rare to answer the user. A merge and a split at once is 46 % of the nodes. So the flyover's share has to be of every two-by-two node that has no long link, and each one costs a split and a merge of the 2.4 and 3.6 a km: a dial for the user, to be asked with the network's own numbers. What would give both at one place is a crossing over with side routes between the two lines (the user's "level crossing with side routes", W2p): within the slope band a side route needs about 100 m to make up 5.5 m of height, more than a node's zone.

**15. What holds a track that passes over a track: rock at one level, timber the next** (2026-12-22, after the user's answers on finding 14's pictures: DECISIONS, "rock carries one level of track"; reviewed by `review-w2`, items 1 to 5 and 7 of `notes/rounds/W2-review.md`). The user: *"A track shouldn't lap itself on a rock shelf"*, *"we can cut into (or add) rock to build train supports, but we can't do that repeatedly on multiple levels, we have to switch to a different type of support"*, the supports should *"get creative"*. Finding 14's well (a wall 0.6 m inside every coil, each coil on its own ledge) and its bar of rock under a track that crosses a cave do not meet that. Built instead, on paper (`grown.rs`, `choose.rs`, `examples/grown`):

- **No rock hangs over a track and none spans air under one.** The rock kept under a track goes straight down, a bank or a buttress (`foot_deep`), never a bar. A track that passes 3 m or more over another's cave keeps none in that cave (by degrees between 2 and 4 m, `passes_over`), and none in a well it goes round.
- **The timber is W1's, chosen from the caves' own rock.** `choose` reads any rock (`choose::Rock`) and walks a track (`choose::along`, `open_part`): the ground where it lies under the rails, and over each open stretch the family that fits with the least timber, handing over where the rock changes. The seed's draw among a family's members holds for 48 m (`DRAW_FOR`). A stretch nothing fits, between two that are held, is bridged (beams to 13 m, a plain truss to 36 m), also when it is short: on the hand-made funnel a half shelf whose posts stood in a lower lap's way had left 10 m unheld. Rock under the rails for less than 4 m with air either side is a sliver and no bank (`SLIVER`): the real spiral's entry had 17 m unheld between two slivers of its wall's wander.
- **Every beam is tested against every cart's space, turned with the bank** (`Grown::in_way_of`; `WAY`, 1.25 m to a side and 3.3 m up from the rail plane; under the track's own support 1.1 and 1.3). The reviewer's recount of the build before (`154a70a`, seeds 1 and 2): 66 of 112 and 75 of 99 supports reached into their own cart's box. A strand carries its bank (`Strand::banked`, from `Link::ups`).
- **A well's wall is plumb, with one ledge** (`Well::wall`, `well_rise`, `Grown::well_low`; the reviewer: a wall steps back, it does not lean). The ledge is under the lowest lap and follows it, down and in and out. From 2 m over it the wall stands back a bracket's reach (4.5 m) from that lap's rails, or as far as the highest pass asks. So laps of one size stand off the wall on timber and the last comes down on rock; a spiral that tightens starts on rock at the rim and leaves the wall as it goes down.
- **A lap is one only where the track runs over itself for a good way** (15 m on the same line or 36 m beside it, headings within 26 degrees): a way out crossing under a coil had made a well from one point.

Made by hand and looked at (banked for 20 m/s less 15 degrees; `--demo spiral|funnel|lap`, `--demo-flyover 5.5`; `screenshots/w2/timber`), nothing unheld in any:

| | What holds it, in the order ridden | Timber |
|---|---|---|
| A, a spiral of one size (12 m, 3.5 coils, 357 m) | the way in on the ground to 28 m; brackets and corner shelves for two and a half coils, 4.5 m off the wall, with 5 m of ground twice where a coil passes the buttress under the way in; a short half shelf; the last lap on its ledge from 232 m | 864 m |
| B, a spiral that tightens (16.5 to 10 m, 2.5 coils, 288 m) | the rim's rock to 52 m; a half shelf to 86 m; brackets to 144 m; then the last lap's bench, with one bridge of beams, 10 m | 321 m |
| A lap (an oval, 330 m) | brackets over its own way out (1 to 34 m); the rest on ledges and the ground, a half shelf and posts in places; the way in on a ledge with posts | 235 m, and 79 m under the way in |
| A flyover, 5.5 m over (cavey rock) | the upper line crosses the room on one braced truss, 29 m, read across the node; the lower line on the ground | 391 m in the truss |

They read as timber that takes hold of whatever is there. A's shaft is full of long props (its wall has to stand 4.5 m off every lap, so it is 33 m across for 12 m turns); B's props are short, every lap below is in view from the top, and its shaft is 32 m across for a first turn of 16.5 m.

**The lattice's real spiral** (seed 1, `lattice=1,swingdeep=150,llong=1`, setting C, node [-2,-26,4]: turns of 16 m, 1.6 laps, 360 m; `--long -2,-26,4`, with `--numbers` what holds it and what is under its rails, without the pictures; `screenshots/w2/timber/real`). In order: ground, a ledge with a kerb, a truss of 21 m over the way in's drop, corner shelves and a second truss round the first lap; then the last lap on beams, a trestle 15 m long (542 m of timber), a truss, brackets and beams, and only its last quarter on its ledge; the way out on the ground with one more trestle. 23 stretches in 360 m, nothing unheld. **Why the last lap is not on its ledge for 69 m:** the way out has a cave of its own there, 49 m wide and 16 m high, which opens under the lap, and a track keeps no rock in a cave it passes over. With the tracks' own caves off, rock is right under the rails at 9 of 11 places there. It is the rule at work (a shaft that opens into a cavern at its foot), not a fault; whether it is wanted is the user's to see.

**Not built:** the reviewer's one search for the cheapest chain of supports with a cost for every hand-over (a support still changes every 16 m on the real spiral); a turn that tightens in the link solver (least radius about 9.5 m by the reviewer's reckoning), if the user wants B; trestles anywhere but beyond a bracket's reach of a wall; the numbers on the network by kind of support (the page's table is from before the timber); the timber of a join (W2j). A junction lies on its cave's floor until then (`node_floor`; the reviewer's item 7: a stand-in, not a rule of the world, since the user has *"forks are allowed inside halls"* and a switch anywhere).

**16. After the review of finding 15: one search, no hanging rock, a shaft's wall kept, a junction's landing** (2026-12-22, written in short when the usage limit was reached; the reviewer's batch 2 and 3 are in `notes/rounds/W2-review.md` and `.git/tell/`; its verdict on batch 3 had not come). Built on paper (`choose.rs`, `grown.rs`, `supports.rs`, `examples/grown`):

- **One search for the cheapest chain of supports** (`choose::open_part`, `Chain`): a cost for every support begun, a bridge only over bays nothing else holds (`GrowParams::bridge_over` off; on is the user's open "bridge or trestle", to be shown as a pair of pictures).
- **Rock rules:** a corner shelf needs a roof within 7 m (`CORNER_ROOF`); no ledge under the last lap where the track tightens; kept rock drawn in where any track passes 2 to 40 m under (`Strand::unkept`); a thin roof under a track cut away, wide only where the roof goes on (`GrowParams::roof`, `Strand::slot`); a well keeps 4 m of its wall against every other cave (`well_shell`). Tests: `no_rock_hangs_in_a_shaft_and_rock_carries_one_level_of_it`, `a_junction_over_a_pit_stands_on_a_landing`.
- **A junction's landing** (`GrowParams::landing` 7 m, `Strand::landing`): where two lines of a junction run nearer than 7 m they lie on rock 7 m to each side, less as they part, none past 60 m; a track 10 m or more under tunnels through. A stand-in until W2j, because nothing in the catalogue carries two lines.

Measured (seed 1, setting C, `lattice=1,swingdeep=150,llong=1,lfly=0.15`, six rides of 4 km, on zeus): held by nothing 1.08 % of a ride with the search alone, 2.34 % with the first three rock rules, 1.84 % (22 stretches) with thin roofs cut and the wall kept. Of the 22, 14 were at a junction at the top of its own switchback's or oval's pit, 7 at a junction over another cave, 1 where a first-layer cavern crosses a shaft. **With the landing: 2 stretches** (that cavern, 40 m, which wants a trestle that straddles a track or the tower with arms; and 44 m into node [6,-40,0], not yet understood). The summary rows of that last run (`net4` in `~/minecart-run/out` on zeus) were not read.

By hand with all the rules (`--demo spiral|funnel|lap --numbers`, `--demo-flyover 5.5 --numbers`), nothing unheld: A is brackets from 17 to 225 m, beams to 232 m, then its last lap on rock; B is rock to 52 m, a half shelf to 84 m, brackets to 168 m, beams, 4 m of trestle, brackets to 213 m, then the floor.

**Not done:** the redraw of the page's pictures (A and B now share three views by laps turned, `lap1_across`, `lap2_across`, `lap3_up`, and pictures are written brighter) and its words by the reviewer's list; the one dialog (which spirals; bridge or trestle); the helper's answer on 40 m of plain track before a lap's pit (it does not fit as laid; see `W2-lattice.md`), on which nothing is decided and the helper waits. Two machines differ: Windows and Linux disagree from about the twelfth digit and now and then in a choice of support; for W3, one pure-Rust maths library and a digest test. Long runs go to zeus (`~/minecart-run`, Rust in `carsen`'s home; the user's word, 2026-12-22).

**17. After the review's batch 3: the timber's faults mended, the landing as added rock, a pit for a lap that tightens** (2026-12-22, evening). The review (`notes/rounds/W2-review.md`, items 11 to 14): keep nodes pushed and held; the landing is sound as a stand-in, with three changes; no plain track before a lap, hairpins of two sizes instead; four faults in the timber to mend before the redraw. The helper built the laps (`LatticeParams::lap_switchback`, `lap_oval`, `lattice::LAP_TIGHT`: a switchback 18 then 8 m, an oval 16.5 then 10 m; off; `ltight=1`). **The reviewer's limit ran out at 17:29, so nothing in this finding has been reviewed.**

Mended in the timber:

- **Stringers laid as chords** (`grown::chord`, in `Grown::timber`). Straight from frame to frame under banked track on a bend, a stringer came up through the ties (the review: 100 of 108 bays on A, up to 0.17 m). It is now lowered until its middle touches the ties and moved half the bow across, with a shim under the ties at each end. (The review said shorter bays: blocking between frames would stand on nothing.) The tool had drawn the ties higher than the game lays them, which hid it: `rails()` now draws rails and ties where the game does.
- **A rail over a drop is not on the ground** (`choose::off_ground`, `TIE_END`): the ground is read under the ties' two ends as well as under the middle.
- **A bridge only where the track is straight enough for it** (`choose::bow`, `Site::bow`; `DECK_BOW` 1.8 m, `STRUT_BOW` 0.15 m, `TRUSS_BOW` 0.5 m). A straight beam bridge had lain on a 12 m bend with the rails up to 0.47 m beside its beams. On a bend a beam bridge is now a **deck of long beams** 0.4 m apart, as wide as the track bows off the line between its seats (`supports::DECK_STEP`, `Run::bows`, `long_beam`: each beam runs on past its seat along its own line). A strutted bridge and a truss are not offered on a bend.
- **A cap across a banked track keeps out of the camera's way** (`grown::CAMERA_WAY`, a level column 1.5 to 2.95 m over any track's middle, in `in_way_of`): no level truss on a steep bank.
- Not mended, on the review's word: the timber shelf refused on banked track by a too-strict test. It needs its weight in the draw first (below).

The landing (the review's item 12; still a stand-in until W2j):

- **Its edge keeps off a track that runs along under it** (`Strand::landing_side`, `LANDING_PAST` 3 m, `LANDING_MOST` 12.5 m): carried 3 m past that track's cut, or ended short of it.
- **A landing is added rock**, 70 m down (`LANDING_DEEP`), and it stands in a hollow of the first layer too (`Near::land`): a junction in a cavern stands on a column from the cavern's floor. This sets aside, for landings only, the rule that rock kept under a track never fills a hollow that was there first.
- Not done: thin rock over a cave under a landing by the thin-roof rule; piers of added rock with trusses between where a plain track crosses a cavern.

**A pit for a lap that tightens** (`GrowParams::tight`, off; `Well::tightened`, `Well::closed`; key `tight`, and `ltight=1` sets it to 21 m with the lattice's dial). Such a lap comes back 10 to 20 m to the inside of its first stretch, so the old search (a later pass within 5 m) found no pit and the lap became a plain tunnel winding round nothing. Now:

- A later pass going the same way up to 21 m to the side, for 36 m, still makes a lap.
- The pit's middle line lies midway between the leg that comes back and the far leg, along the legs' own heading (the spread of such a lap's points lies askew of them).
- **Rock carries the highest level here:** the ledge is under the first lap (the rim: first stretch, wide hairpin, far leg, tight hairpin); the leg that comes back is inside, on timber and then on the pit's floor.
- The rim's end is joined to its start by a plumb wall, so the pit does not open behind the lap's start, where the line into the junction runs.
- By hand (test `a_lap_that_tightens_rides_its_rim_and_comes_down_inside`): half shelves and ground round the rim, brackets on the tight hairpin, a trestle 42 m long down to the floor, nothing unheld.
- The real oval from [0,-36,0] (seed 1, dial on, 342 m, a lap falling 21 m): a pit 75 m long and 32 m deep; ledge and half shelves round the rim, a trestle of 12 m where a cave of the first layer breaks the ledge, nothing unheld. Looked at: from the junction the far leg shows across the pit.
- **Seen there and not mended:** a second line into the junction passes over the pit's narrow end, and its landing (rock 7 m to each side, 70 m down) fills that end, so the lap's tight hairpin runs 57 m in a tunnel through it. And the leg that comes back, 3 to 4.5 m over the floor, got a **timber shelf of 474 m of timber for 20 m of track** where a low trestle would do: the draw within a family (DECISIONS 2026-12-20, "the seed where the rock leaves it open") takes no account of timber, against "where several supports fit, the least timber". For the reviewer and then the user: a member drawn only among those within some factor of the family's least.

Measured on the network (setting C, `lattice=1,swingdeep=150,llong=1,lfly=0.15`, six rides of 4 km a seed, on zeus), **with the timber mended and before the landing's changes** (`net5`): held by nothing 0.51 % of a ride on seed 1 (5 stretches, the longest 44 m), 0.12 % on seed 2 (2; 16 m), 0.05 % on seed 3 (1; 12 m); timber 1,295, 1,073 and 1,426 m a km. Before the mends, seed 1: 0.34 %, 2 stretches, 1,169 m a km. The three new gaps on seed 1 (12, 12 and 16 m) are where a faulty bridge had stood: straight beams on a 12 m bend over a chasm (bow 1.46 m, floor 28 m down), a level truss on a banked stretch. A deck to 1.8 m of bow (as much as 13 m of a 12 m turn bows) holds the first kind. **With it and with the landing's changes** (`net6`, the commit 8cc8ecb, seeds 1 / 2 / 3): out of a mined drift 48.4 / 41.0 / 54.1 % of a ride; held by nothing 0.37 / 0.07 / 0.00 % (3, 1 and 0 stretches, the longest 40 m); timber 1,059 / 904 / 1,139 m a km; rock in view ahead 83,000 / 27,000 / 61,000 triangles on average, 227,000 / 72,000 / 237,000 at the most. With `bridgeover=1` on seed 1: trestles 3.5 to 2.2 % of the ride, bridges 1.1 to 2.3 %, timber 1,059 to 879 m a km, nothing else changed. With `ltight=1` on seed 1: nothing 0.52 % (4 stretches), timber 1,092 m a km.

`examples/grown` gained: `--look <metres>,..` for the hand-made drawings and `--link x,layer,z:x,layer,z --look ..` for any link of the network (each place from beside, under, over and as the cart comes to it); the unheld printout names the half shelf, the bow and what each bridge is in the way of.

**18. After the review of finding 17 (2026-12-22, late; `review-w2`'s notes of 20:50 and 21:05 in `W2-review.md`): rock under a junction only where it is needed, no wall of rock across a pit, the draw by timber, struts back on the long bridge.** What was taken, and how:

- **A landing only where a junction needs one** (`Strand::lands`, `Strand::landed`, `Grown::wants_landing`, `LANDING_READ` 100 m; in the tool `World::lands`). The reviewer measured that a landing at every junction filled 5 to 7 % of the natural hollows about junctions with added rock, went on down through the roofs of caverns below, and took a quarter of the timber out of the world, while 10 of 184 junctions needed one. The rule now: a junction's own lines are grown alone, without landings; if nothing holds some stretch of one of them within 60 m of the junction (each read for 100 m, so that a support may hand over), the junction stands on a landing; otherwise it keeps the supports that stand and its hollow stays open. The answer is the junction's own (its lines, the first layer, the seed), so every box that is built agrees on it. It reads the junction's own lines only, not every track near (the reviewer read the whole field): cheaper, and the same whatever is being built. **Cost:** 0.1 s a junction; one place with 373 junctions about it went from 43 s to 84 s (my first try took 4.6 minutes by asking junctions a landing cannot reach from). There, 10 of 373 want one.
- **A well no longer keeps the rock under another track that crosses it** (found while testing the above). Without a landing, a line that crossed a shaft stood on a wall of kept rock straight across the shaft, which the chooser read as a ledge with posts. That is rock as a bridge (the user, 22 December). A well is now held back only by the rock under its own track's way in and way out; another track through its air is on timber, or on nothing, and that is what gives its junction a landing.
- **A thin roof is cut at a link's ends too** (it was spared for 15 m at every end, so a flyover's upper line lay on a slab 0.75 m thick), but not where a landing stands.
- **The draw within a family goes by timber** (`choose::drawn`): the seed still draws, with odds of one over a member's metres of timber plus the metres of track it carries. The reviewer measured odds of one over the timber alone; the added length is mine, so that a kerb (almost no timber) stays about as likely as a bare ledge (none) instead of one in ten. With it, **the exact clearance test** (`Grown::in_way_of`: the timber's own two ways across tried too), without which the heavier members were the ones let through. The reviewer's numbers for its own odds, seeds 1 / 2 with no landings: timber 1,278 / 912 to 1,085 / 908 m a km, track on a timber shelf 298 / 70 to 87 / 61 m, nothing unheld that was held.
- **Struts back on the long bridge** (`choose::strutted`): the user chose the bridge with struts; between two seats the search offered only the plain truss, and where both fitted the plain one won on timber. Now the truss with struts wherever the rock takes them, reckoned at the plain one's timber.
- **The draw's key is the whole metre** (`choose::draw_key`), not the last bits of a length: most of what made Windows and Linux differ.
- **The released game is the same on Linux:** `golden_seed_hashes` passes on zeus. The difference found between the two machines is in this round's paper code only.
- The real oval from [0,-36,0] under all of this (seed 1, dial on): bare ledge 0 to 7 m, **a trestle 7 to 28 m** where its landing stood, ground, ledge and half shelves round the rim, a timber shelf of 12 m, a trestle of 12 m, ground, **a strutted bridge of 23 m (142 m of timber) where the timber shelf of 474 m stood**, ground. Nothing unheld; its junction needs no landing.

Tests: `a_landing_only_where_a_junction_needs_one` (a fork in solid rock needs none and has none where its lines say so; a junction at the rim of a shaft 50 m across whose line in comes over the shaft needs one), `a_long_bridge_over_a_chasm_has_struts` (fails without the mend); `a_junction_over_a_pit_stands_on_a_landing` now also says that this junction, held by brackets off its pit's wall, is not one that needs its landing.

**Not taken yet:**

- **Pits for every lap that tightens.** By the reviewer's count 33 of 65 such laps get a pit. The one it named (the oval from [0,-30,2], seed 1) goes round twice: after the first lap every hairpin is the tight one, so the second lap's far leg runs right under the first's, while its near leg is 13 m inside the first's. One pit with its ledge under one lap cannot be right for it. The rule it needs is per place round the pit: the ledge under the lowest pass that runs on the outer line there, the passes above it on brackets, the passes further in on timber or the floor. Until then such a lap is a tunnel winding round rock, and `ltight` stays off.
- The reviewer's narrower cut of thin roofs (less sound rock cut, more thin roof left): not decided.
- Requirement 16, a short stretch of rock between two hollows as a natural bore: not built in layer 3 (the reviewer: 2.0 of 3.9 mined drifts a km on seed 1 are under 60 m).
- How two lines' supports stand beside each other at a junction without a landing: not looked at. W2j makes one deck of them.
- The count under the new rules: running on zeus when this was written.

**19. The count under finding 18's rules, and "bridge or trestle" drawn (2026-12-22, night; stopped here by the usage limit, not reviewed).**

- **The landing rule of finding 18 is not good enough yet.** Seed 1 (`net7_s1` on zeus, the commit 2185773, six rides of 4 km): held by nothing **0.81 %** of a ride, 9 stretches (0.37 a km, the longest 44 m), against 0.37 % and 3 with a landing at every junction; timber 1,671 m a km (1,059); 70 of 603 junctions near the rides stand on a landing; out of a mined drift 50.0 %; rock in view ahead 90,000 triangles on average, 216,000 at the most. Six of the nine are at five junctions with a drop of 34 to 52 m under them. Looked at one (seed 1, junction [7,-29,-5], the last 12 m of the link from [6,-28,-6]): the air under it is a cave grown round **another** track, and `wants_landing` reads the junction's own lines alone, so it never sees that cave and answers no. The reviewer read the whole field, which is why its count held.
- **The mend I would make (not built):** at every junction, no well, room or cave of a track that is not one of the junction's own lines opens the rock under its lines where they run side by side (kept rock, which fills no hollow of the first layer); added rock in a first-layer hollow stays only where `wants_landing` asks for it. Then the junction's own lines alone do tell the whole of it, and it stays cheap. The asking is also slow in a link's own box (4 minutes for `--link`), to look at with it.
- **"Bridge or trestle", both rules on one hollow** (`--demo-over <metres>` in the tool; `choose::Chain::trestle_first`, `GrowParams::trestle_first`, key `trestlefirst`, off): a straight track over a hand-made hollow with its floor 10 m under the rails. About 30 m across: a trestle 709 m of timber, a truss with struts 604 m (what "least timber" builds). About 60 m: a trestle all the way 1,380 m (as built), or with `bridgeover=1` a truss of 36 m and a beam bridge between three short trestle towers, 629 m. Pictures in `screenshots/w2/timber3/over30_*` and `over60_*` (side, oblique, floor, coming), looked at: they read well.
- **A bridge is seated back from a bank that runs askew** (`choose::chosen`, `SEAT_BACK` 3 m; test `a_bridge_is_seated_back_from_a_bank_that_runs_askew`, which fails without it): banks are read under the rails and a truss's seats are 1.9 m to each side, so with one seat over air no bridge stood and a trestle took a hollow a bridge was lighter over. Its ends are tried up to 3 m further back. A rule of the chooser changed by me: for the reviewer.
- Redrawn under these rules, in `screenshots/w2/timber3`: the two spirals, the lap that tightens, the flyover (looked at: good). The real spiral and the real lap are **not** redrawn (stopped), and the lattice moved again at 4af0472, so they wait for the landing mend.
- **Still owed before the user's dialog:** the landing mend and a recount; the real pictures; `rethink.html` rewritten (its "A track over a track" section still shows the pictures and numbers of before the review, and the third rides picture is still there); the note to the reviewer on findings 18 and 19; then the two questions (tighter turns going down; bridge or trestle over the 30 m hollow and the 60 m hall).

**20. A junction keeps its rock whatever another track opens under it: the standing (2026-12-23, night; not reviewed yet).**

- **The other counts under finding 18's rules** (zeus, 2185773, six rides of 4 km): held by nothing on seeds 1 / 2 / 3: 9 / 2 / 4 stretches (0.37 / 0.08 / 0.16 a km, the longest 44 / 16 / 20 m); timber 1,671 / 1,456 / 1,589 m a km; junctions on a landing 70 of 603 / 43 of 507 / 65 of 764. Ten of the fifteen stretches are the first or last 11 to 44 m at a junction, with the floor 34 to 52 m down, and one more ends 15 m before a junction; the other four are along long links (two over or beside a shaft, one where a wall 2 m off takes no bracket, one beside the line into its foot).
- **Why:** where another track passes under a line, that line's kept rock is given up to it (`Strand::unkept`: rock carries one level, timber the next). Next to a junction that left two lines side by side over the lower track's cave, and nothing in the catalogue carries two lines side by side. `wants_landing` grows the junction's own lines alone and so never saw it.
- **The rule built (`Strand::stand`, `Strand::stand_from`, set by `Grown::new` at every junction; in `Grown::near` the three kinds of opening are each held back by it):** where a junction's lines run side by side (the landing's own shape: within 7 to 12 m of each other, as far as 60 m along, 7 m to each side, straight down as far as a landing goes), no well, room or cave of a track that is not one of that junction's lines opens the rock. It fills no hollow of the first layer and does not hold back the junction's own caves, room or shaft: those the supports answer for, and the landing (added rock) where they cannot, as before. A track that passes under goes through that rock in its own bore. Where a track passes 4 to 10 m under, the standing narrows to nothing, as a landing does, so no thin roof is left over it.
- With it a junction's own lines alone do tell the whole of it, so `wants_landing` is now asked of the lines with their standing (the tool's `World::lands`), and the tool asks the junctions near a box side by side: a link's own box in 81 s where it took four and a half minutes.
- **Checked:** test `a_junction_keeps_its_rock_over_another_tracks_shaft` (a spiral's shaft that is no line of the junction's, round a middle 10 m off: without the standing the shaft is open 12 m under the line out; with it rock, the shaft open as ever 16 m to the side, and the ground holds the line's first 20 m); the 29 tests of `grown::` and `choose::` pass. The junction looked at in finding 19 (seed 1, [7,-29,-5], the link from [6,-28,-6]): its last 22 m are on the ground now, the whole link held (ground, two half shelves of 8 and 2 m, a bracket of 2 m).
- **The recount** (zeus, d38df1e, seed 1, six rides of 4 km, `net8_s1`): held by nothing 4 stretches where there were 9 (0.16 a km, the longest 40 m; **0.47 %** of a ride where it was 0.81 %), timber 1,575 m a km (1,671), 68 of 603 junctions on a landing, out of a mined drift 49.3 %. With flyovers at 0.3 (`net9`): seed 1 two stretches (0.23 %, timber 1,438 m a km, 59 of 569 junctions on a landing), seed 2 three (0.24 %, 1,751 m, 51 of 613). The other runs of that queue were stopped: finding 21 changed the caves under them.

**21. What the last unheld stretches were, five rules for a track's own cave, and review-w2's batch 5 built (2026-12-23, night; not reviewed yet).**

- **Looked at, not guessed.** Twice I guessed what left a stretch unheld and was wrong (the junction's room; the tall caves of the junction below, which the readout showed to be flat and to end 31 to 39 m under the rails). So the tool now says it: for a stretch nothing holds, the link's own cave there (across, up, how far the floor is under the rails), every lower link's cave and how high it reaches, and every 6 m the rock to each side of the banked rails and whose air it is (`Grown::whose`: a hollow of the first layer, a room or chamber and whose, a well, a cave and whose).
- **What the four stretches of seed 1 were** (`net8_s1`, before these rules):
  - [5,-27,-5] to [6,-28,-6], 148 to 172 m: a chasm of the line's own (floor 10 to 17 m under) inside its junction's room, so the wall was 8 m off.
  - [5,-39,1] to [6,-40,0], 134 to 170 m: its own chasm, 13 m wide with the track near the middle, floor 32 to 40 m under; then, with the width mended, still 28 m of it: a hollow of the first layer open on its right and the track banked 30 to 50 degrees, so no arm reached a wall.
  - [-3,-23,-3] to [-2,-24,-4], 7 to 23 m: a view chamber between it and a track 32 m straight under it, which is a shaft under the upper track.
  - [4,-32,0] to [4,-34,0], 54 to 94 m: a long link over its own well, where a trestle stands but is in its own lower pass's way. **Not mended; known.**
- **The rules built** (`grown.rs`; all five are about a track's own cave or a chamber, none fills a hollow of the first layer):
  1. No chasm under a line in a junction's room (`roomy`): a room's floor stays 6 m under the rails or less.
  2. A chasm no wider than keeps the nearer wall within 4.5 m of the rails where the floor is past a trestle's reach (`CHASM_WALL`, `TRESTLE_FLOOR`).
  3. No chamber between two tracks where one passes steeply over the other (`VIEW_STEEP`: further under than beside).
  4. No chasm within 14 m of a hollow of the first layer (`HOLLOW_NEAR`), which opens the wall beside the track.
  5. No chasm on a bend banked 20 to 35 degrees and more (`BANK_WALL`): a bracket's arm lies in the ties' plane and reaches no wall there.
- **Checked:** the three links are held end to end (the first: ground, half shelf, bracket, trestle, a 12 m beam bridge, timber shelf; the second: ground, two brackets of 60 and 48 m, a trestle of 44 m; the third: ground, half shelf, ledges, four trestles). Tests `in_a_chasm_of_its_own_a_track_keeps_a_wall_in_reach`, `in_a_room_no_chasm_opens_under_a_line`, `near_a_hollow_and_on_a_banked_bend_no_chasm_opens_under_a_track`; the chamber test has a pair that may have a chamber and a steep pair that may not.
- **Still unheld, by kind, as far as I know them** (from `net9`, before these rules): a long link over its own well; a line into a junction over that junction's own long link's well; a deep floor with no wall where the track bends or is banked too much for a truss (a truss's own frames are in its cart's way). The count after the rules says how many are left.
- **The standing's depth** (review-w2, batch 5: agreed, and 70 m deep filled the room of the junction below, 8 and 6 of 34 open junctions near the top losing over half their open space): two thirds of the way to the junction straight below, 20 to 40 m (`Strand::stand_deep`; 24 m near the top, 28 m at 600 m). The landing keeps 70 m.
- **The two faults review-w2 found in finding 19, mended** (`choose.rs`, `supports.rs`):
  - *A bridge from the search could end over air.* `open_part`'s bridges asked for no rock under their ends. An end that lies on the ground now bears on the rock (`Run::seated`), taken back a metre at a time up to 3 m (2 m on a bay of ground inside a part), and the ground under a bridge seated back is the bridge's. Where no seat is found the bridge is kept, dearer in the search (`LOOSE_END`), rather than leave the track to nothing, as the reviewer advised. The test at a floor 10, 19 and 30 m down fails at 19 m without the mend (the bridge ends at the bank as read, 1.5 m short on one side).
  - *`trestlefirst` was not the rule offered.* It dropped the short beam bridges too. It now drops the braced bridge only, and a truss over all of a hollow does not take the place of a chain that holds every metre with a trestle in it.
- **The tool counts a bridge with a loose end as not held** (`Grown::loose`: an end that rests on no timber and has no rock under it; review-w2: a bridge that stops at a junction was called held whatever lay under it, and without the standing 58 line ends near the top stopped at 23 junctions over open air). So "held by nothing" from here on is stricter than in findings 19 and 20.
- **"Bridge or trestle" is two answers, not three** (review-w2, on 70 km of real track at d38df1e): a trestle wherever one can stand differs from what is built at 8 places (146 m of track); bridges between towers at 74 places (917 m), with 9 trestles longer than 24 m where there are 21 and a seventh less timber. The 30 m hollow of my picture hardly occurs. The dialog asks: long trestles through the halls as now, or bridges between short towers.
- **Not built, written down for after the dialog** (review-w2): where the ground lies under one side of the rails only, `families_of` offers the half shelf alone, and where that cannot stand the search bridges the bay on tall blocking (seed 1, [-1,-29,-1] to [-1,-31,-1], 121 to 125 m: 278 m of timber where a trestle needs 19); offer the trestle there only where no half shelf stands. `thin_roof` should look 12 m to each side (135 m of 72.6 km lie on a plate under 6 m thick).

### What follows from it (impl-w2-d's reading)

- Layer 3 does what the user asked of it. Its dials can only be set once layers 1 and 2 are right, because both of them push everything into the open.
- **Layer 2 has to change first.** Tracks must be kept clear of each other, and by construction, not by luck or by repair: see the lattice below.
- **Layer 1 stays as approved, for now** (changed 2026-12-22 by findings 9 to 11). It was "too busy where it matters" only because the old network put its tracks where the hollows are thickest; a lattice track meets it a fortieth of the time. The user's word *"maybe small caves are mostly just made for tracks"* is what the third layer now does, by the first layer's own regions. Thinning the first layer was tried and breaks its look (finding 11).
- The cost is measured as **what is in view from the cart within 210 m** (finding 11), on straight lines so far; on the lattice's real rides once it lands.

## The plan for layer 2: the network as a warped lattice. Designed, not built

*impl-w2-d's design under the user's word that any part may be rethought. It is a suggestion until the user has seen it on paper.*

**The idea.** Give every link a box of rock of its own, so that two tracks can only meet at a node. Then nothing has to be avoided, a link still hangs on its two ends alone, and any spot is known from the seed and the place with no order of working-out at all.

**The lattice.** Layers of nodes lie one under another, a link's fall apart. In a layer the nodes stand on a square grid of side `A`; the next layer's nodes stand under the middles of those squares, the layer after under the corners again (the stacking of a body-centred crystal). Every node has four nodes under it, one in each quadrant round it, and four over it. A link runs from a node to one of the four under it, and its box is that quadrant of the square, between the two layers:

- two links of the same gap between layers are in different quadrants, or meet at their node;
- a link of the gap below is either joined at the shared node or a whole layer lower;
- the same quadrant is used again in the same direction two layers down, about 40 m below.

So every pair of tracks is joined at a node, or at least a layer apart in height, or in another box. No rule about other links is needed.

**Which of the four.** A smooth field of headings, from the place: one angle from noise (a plain number, so the field has no whirls where it is undefined), turning through every direction over a few kilometres and with depth. Each node ranks the four nodes under it by how near they lie to its heading.

- **First line:** every node sends one to the nearest. Always, so no line ends.
- **Second line:** to the second nearest, by a chance (the dial for how often splits come), and only while that node has fewer than two lines in.
- **No node is left without a line in:** where none of the nodes over a node sends it a first line, the first of them (in a fixed order) whose second choice it is sends its second line whatever the chance says.

Each of these asks only about a node's four neighbours above and their four below, so nothing is walked from the top and no choice waits on another. While the field turns less than a quarter turn across the four nodes over any node (about 0.005 radians a metre at most), every node has one or two lines in and one or two out. Kinds follow from the counts as today (`Web::kind`): a split, a merge, a crossing or a merge that splits again. Two lines in from behind-left and behind-right with two out ahead is a level crossing by itself. A third line out (a three-way switch) is a dial to add.

**Headings at a node.** A link has to leave along its node's heading and arrive along the next one's, and its straight line lies up to 45° off that for a first line and up to 90° for a second: gentle S-curves, and hooks of up to about 110° for the worst second lines. A node's heading may therefore be the mean of its own lines' directions instead of the field's, which halves those turns. Either is known from the node's neighbours alone.

**The node's zone.** Within about 50 m of a node its lines run together and apart again, and there, and only there, a link may be in a sister link's box. That zone is where junction designs live (a line that flies over its sister before it joins, a double crossover: round W2p), each worked out from the lines of that node alone.

**Spirals have a place of their own.** The column of rock straight under a node, down to the node two layers below it, is touched by no link's middle: a spiral from one to the other (two turns of about 28 m radius at 6.5°) is a link that fits the same discipline. Not in the first build.

**Not a grid to the eye.** The whole lattice is bent by a smooth displacement from the place (tens of metres sideways over a kilometre) and every node is nudged by its own hash; a node may also move a little towards a hollow. The link between two nodes is a sweep through its box, not the straight line. Lines head every way over a long ride because the field of headings does.

**Sizes to start from.** Quadrants 110 m square, so a link's straight line is about 155 m and its track about 180 m; a layer's gap is that track's fall at the depth's slope (16 m at 5°, 20 m at 6.5°), found for any depth from the slope rule alone. That is about 1,000 nodes a cubic km against the busy layout's 1,830, and about 0.3 km of track in a 100 m cube against 0.7. A node comes every 180 m of riding and each can be a split and a merge at once, so the goal of a split about every 270 m is met with a second line at two nodes in three.

**What it gives up, and what it keeps.**

- Nodes no longer sit where the hollows are (a suggestion, not a requirement): caves come to the nodes instead, as junction rooms (layer 3).
- Tracks cross over and under each other only where it is built on purpose; today's 39 crossings a km are luck. Other lines are in sight at junctions, where sister lines run in to a merge or away from a split, and two layers down in tall hollows. A track not joined to yours is never nearer than about 40 m. A denser stacking was weighed (every layer with a node on every grid point: twice the track, a line 20 m over and under every line): set aside for its cost, and because crossings can be built on purpose in a node's zone.
- Links need no ovals to use up length: the lattice hands each link the right length for its fall, within the slope band. Tight turns, spirals and switchbacks become things placed on purpose, where a box meets a big hollow.
- A level crossing is a node with two lines in and two out that cross without a choice; the user's "crossing with side routes" and "double crossover" are that node with a choice (their own round, W2p).

## Job for `impl-w2-lattice` (side pane, its own worktree)

*Done 2026-12-22: built, measured, on main. What it is and what it found: `notes/rounds/W2-lattice.md`.*

**Build the lattice above as the network's second layout, on paper, and show that it does what the plan claims.** No grill with the user: the design is impl-w2-d's under the user's word (DECISIONS 2026-12-21, "the rethink may use more panes and machines"); park questions in `notes/OPEN_QUESTIONS.md` and tell `impl-w2-d` (`scripts\tell.ps1`). Do not open question dialogs with the user. Your page is shown to the user by `impl-w2-d`.

1. **Read first:** `notes/rounds/W-requirements.md` (what is fixed, what is a goal, what is free), this file, `crates/minecart_gen/src/roam.rs` (the network of cells: `RoamParams`, `Node`, `Web`, `Roam::web`, `ends`, `link`), `src/link.rs` (the solver: `Ask`, `Dials`, `solve`), `examples/grown.rs` (the measures you will be judged by).
2. **The layout.** A second way for `Roam::web` to make its `Web` (nodes, `outs`, `ins`), chosen by a dial in `RoamParams` so that every tool runs on either (`--tune lattice=1` in `examples/roam.rs` and `examples/grown.rs`). Node ids stay `Cell`. Layer heights from the slope rule (`grade_at`) for any depth without walking down from the top more than a fixed, cheap sum. `Roam::margin` can be a couple of squares for the lattice (the cell network needs 4 km; that is why its webs take 30 s).
3. **The links.** `Roam::link` as today, through `link::solve`, kept inside the link's box: the solver's roaming must not leave it, and most links should need no roaming at all (a bend, a straight, a bend). A box is the four-cornered patch between its two nodes and the two bent grid points beside them, so that neighbouring boxes share their edges exactly; outside a node's zone a link keeps a margin from its box's edges. Set the gap between layers so that the middle link sits in the middle of its slope band. Where a link is too short for its fall, prefer a gentle wiggle to a loop; count how many links need either.
4. **Measure, against the cell network** (`examples/grown.rs --only none --numbers`, more seeds and rides than this file's samples): tracks that run through each other a km (the claim: none), the nearest unjoined track, splits and merges a km against the dial for second lines, links outside their slope band, rides that meet a line's end (none), lines that begin below the top, the spread of headings over long rides, the tightest and the typical turn, how much of a ride is in a hollow with nothing grown. Add what is missing to the tool.
5. **Test:** the web of a box is the same inside a larger box; every node has a line out, and a line in unless it is in the top layer; no node has more than two lines in or two out; every link's track stays in its box; no two tracks of a sample come within the clearance away from a node.
6. **Draw:** the maps of `examples/roam.rs` (from above, from the side) for the lattice beside the cell network, and a page with the table. Look at your own pictures before you report.
7. **Yours to decide and to say:** the lattice's sizes, the field of headings, the bending, how a link is shaped in its box. If the body-centred stacking turns out wrong, say why and what you used instead: the requirement is that tracks cannot meet away from a node by construction, not this lattice.
8. **Not yours:** `src/grown.rs` and the caves (impl-w2-d); the hollows' dials; the game. Land in small steps (`.\scripts\push.ps1 -Land`); `examples/grown.rs` is shared, so tell `impl-w2-d` before a large change to it.

## Job 2 for `impl-w2-lattice`: the lattice's ride (2026-12-22)

Under the same word of the user and the same rules as the first job (no dialogs; park questions; your results are shown to the user by `impl-w2-d`).

**Why.** The lattice holds every claim and the caves run on it. What is weak is the ride, by your own account: a ride heads one way for kilometres, a link between two junctions is always the same S, and nothing ever turns back or loops. That is against requirement 19 (*"a line heads any way, turns by any amount, and may loop over itself"*), the user's own list of what the solver should lay (hairpins, switchbacks, spirals down a cavern) and the goal of a split every 270 m. The grid seen from above is not the problem to mend: a rider has no map.

**Measured by impl-w2-d** (seed 1, 12 rides of 3 km, nothing grown, `--tune lattice=1,...`): the headings may turn fast with depth, only sideways they may not.

| | as built (`swingdeep=1500`) | `swingdeep=300` | `swingdeep=150` | `swingdeep=150,lsecond=1` |
|---|---|---|---|---|
| Of the 12 points of the compass a ride heads to (middling, least); how far it ends from its start | 7, 6; 64 % | 8, 6; 60 % | 11, 9; 18 % | 11, 11; 19 % |
| Splits, merges a km | 2.6, 3.1 | 2.1, 3.3 | 1.4, 3.1 | 2.2, 3.6 |
| Run-throughs; nearest unjoined track; links off their band | 0; 36 m; 0 | 0; 35; 0 | 0; 35; 0 | 0; 33; 0 |
| Links plain / bowed | 88 / 12 % | 87 / 13 | 95 / 5 | 96 / 4 |
| Tightest bend; degrees turned a km | 18 m; 642 | 12; 637 | 15; 601 | 18; 624 |

So a ride that heads every way is a dial. What it costs is splits: the rule against turning back leaves a way out more often.

**Words.** A **turn-back**: a line A → M → L where L is the node two layers under A, so the second link would run back under the first, in the same quadrant one gap lower. Today that way is left out. A **long link**: one link from a node to the node two layers under it, with two gaps' fall (about 375 m of track).

1. **A turn-back becomes a long link, where it is clean.** Where M has no other line (its one line in is from A, its one line out would be to L), lay one long link from A to L and M is no longer a node. No node gains or loses a line: L's line in comes from A instead of from M. Both boxes of that quadrant's column are empty then, by your own rule, and the long link owns them. Its shape by its own draw, three kinds:
   - a **switchback**: out along the diagonal, a hairpin near the far corner, back under itself. The two legs lie side by side by the hairpin's width until they are 4.5 m apart in height; after that they may run one over the other (the stacked trestle of W1 holds levels 4.5 to 6.5 m apart; further apart they are two tracks).
   - an **oval**: one wide loop through the quadrant, back to A's column 36 m lower.
   - a **spiral**: a helix in A's own column, 12 to 20 m radius, its coils at least 4.5 m apart in height, clear of A's other line out at its top and of L's other line in at its foot.

   Dials: the share of clean turn-backs that become long links, and the mix of the three. Where M has other lines, leave the way out as today.
2. **Junction styles.** At a node with two lines out, or two in, the node's heading by its own draw: midway between them (a wye, as now), along the first line (a turnout: the first runs straight on, the second hooks away), or along the second. Links then come as a straight, a C, an S or a hook. Requirement 22 names wye and turnout both.
3. **The weave by depth as the default** (`swing_deep` about 150 m) once 1 has given the splits back; say what `lsecond` 0.8 and 1.0 give against the goal of a split every 270 m, and add a dial for how many two-by-two nodes are level crossings if that is what holds it under.

**Added 2026-12-22, after the user saw the page** (finding 13; their words: *"the player isn't traveling in a random direction, always forward or to the side"* and *"I like level crossings, but it's not the only type of crossing I want to see"*). "The grid seen from above is not the problem to mend" above was wrong as far as it shows in a ride. Do these two after 1 and before 2 and 3:

4. **A flyover.** At a two-by-two node that would be a level crossing, by the node's own draw (a dial for the share; begin at two in three), the two lines pass one over the other: the same two straight-over lines, each on its own heading, one `over` (5.5 m, a dial) above the other at the node's place, not joined. Each link's end at such a node is the node's place raised or lowered by half of `over` (an `End` with a rise is the least change I can see; a link's points must then end there too). The line above falls that much less on its way in and that much more on its way out: say how many links leave their band for it, and let which line goes over be chosen by what keeps both nearest their band if the draw alone costs much. A `NodeKind` of its own; a ride runs straight over, as at a level crossing. **Tests:** at the node the two tracks are `over` apart within 0.3 m; nowhere else are they within 4.5 m in height while within 3.5 m from above; the web is otherwise unchanged. **Rows:** flyovers ridden a km. If two-by-two nodes are too few for a flyover about every kilometre of ride, say what would give it (turning merge-and-split nodes into crossings costs splits).
5. **Nodes far off the grid.** `nudge=45` (and `warp=90,warpscale=400`) take the grid out of a ride but put 5 % of links off their band, bring the solver's small loops in and bends down to 8 m (finding 13's table). Make it hold: a node's nudge kept to what its links' lengths allow at its depth, a bow before a loop, no bend under 12 m unless nothing else fits. Then it is the default, with the weave by depth.

**Item 4's share, changed 2026-12-22 after the long link was measured** (finding 14): with long links in, a level crossing is 6 % of the nodes and ridden over once in 3 km, so two in three of them is a flyover once in 5 km. The share is therefore of **every two-by-two node with no long link**, whether it would have been a level crossing or a merge and a split at once: two dials, the share that are flyovers and the share that are level crossings, the rest junctions. Measure splits, merges, flyovers and level crossings ridden a km with the flyovers' share at 0, 0.15, 0.3 and 0.5 (the level crossings' as today): the user sets it from those numbers. The caves need nothing more of it than item 4 says (a room is made wherever lines end at one node 3 m or more apart in height).

**Keep:** every claim's test. **New tests:** a long link stays in its column (its two boxes, or within the zone for a spiral); its own legs and coils keep 4.5 m in height wherever they are within 3.5 m of each other seen from above; every node still has one or two lines in and out, and none begins below the top. **New rows** in the table of `examples/grown.rs`: long links a km by kind; the nearest a long link comes to itself. Add rows only there (impl-w2-d is changing its settings and pictures): pull before you edit it.

**How:** one item at a time, each landed (`.\scripts\push.ps1 -Land`) and told to `impl-w2-d` before the next; small runs. The Fable limit is shared and was hit once: if an item turns out large, land what holds and say what is left.

**Not yours:** the caves and `src/grown.rs`; the page for the user; sisters running side by side after a split (a junction design, round W2p).

## Still to build in the rethink (impl-w2-d, unless handed on)

Done since this list was first written: layer 1 tried thinner and kept as approved (finding 11); the cost as what is in view (11, 12); layer 3 on the lattice with junction rooms (12); the page (12), shown to the user 2026-12-22.

- The lattice's ride (Job 2, `impl-w2-lattice`: the long link landed 2026-12-22 behind `llong`, then its room rule, the flyover, nodes far off the grid), then the page once more on it. The caves round a spiral, a lap and a flyover are built (finding 14); on the page they want the rows "wells ridden round" (there) and "flyovers ridden" (when the network has them) read, and a real switchback and oval looked at.
- What holds the track is built on the caves' field (finding 15) and its drawings are on the user's page. Still open there: the user's word on a spiral's two shapes; one search for the cheapest chain of supports with a cost per hand-over (review item 3); the numbers on the network by kind of support; rock kept under a track where nothing is in reach (the user's "the track could also come with rock piers").
- The lattice (review item 6, turned round 2026-12-22 after a test with the real link solver): keep it; `hold` with nodes pushed 45 m is to be taken up again by `impl-w2-lattice` after the side curve at a flyover, with the gap between links of different layers measured and tested first. For the user when the lattice is shown again: rides from above, as first built beside `nudge=45,hold=1`, and one question, whether they still look as if they follow a grid.
- Other lines in view on purpose beyond the junction rooms: sisters side by side after a split (a junction design, W2p), a tall hall where a line two layers down runs under.
- The worst places for the budget are thick systems of the first layer seen through a track's cave: how far the game draws in the open, in W3.
