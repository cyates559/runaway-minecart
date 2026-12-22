# W2 rethink: the network as a warped lattice (impl-w2-lattice, 2026-12-21 to 22)

Side pane's story. The job is in `notes/rounds/W2-rethink.md`, "Job for `impl-w2-lattice`"; the plan it builds is that file's "The plan for layer 2". On paper only: nothing in the game reads any of this. The design is a pane's under the user's word that any part of the world may be rethought (DECISIONS 2026-12-21); **the user has not seen it yet**.

**In one paragraph.** The lattice is built, behind a dial, and does what the plan claimed: two tracks never run through each other, a track that is not joined to yours is never nearer than 36 m, every link holds its slope band, no line ends and none begins below the top, and the web of a 4 km box is worked out in under a second (the cell network: 37 s). What it costs: seen from above it is plainly a grid (a weave like a chain-link fence), most links between two junctions are an S with two sharp corners, and with nothing grown 3 % of a ride is in a hollow.

## Words

- **Node**: a place the track goes on purpose; where lines split, merge or cross.
- **Link**: the track from one node down to another.
- **Layer**: all the nodes at one depth. **Gap**: the height between two layers.
- **Quadrant**: the lattice's unit of length seen from above (110 m). A node's four lower neighbours are one quadrant off in x and one in z.
- **Box**: the rock a link has to itself: one quadrant seen from above, between its two layers.
- **Joined**: two links that share a node.
- **Heading**: the way the track points as it passes through a node.

## How to run

- `cargo run --release -p minecart_gen --example grown -- --only none --numbers --cost 0 --view-rides 0 --tune lattice=1` : the measures below (without `lattice=1`: the cell network). The lattice's dials in `--tune`: `quad len lsecond swing swingscale swingdeep jitter warp warpscale heave nudge seek lradius lzone margin sweep lroam`.
- `cargo run --release -p minecart_gen --example roam -- --only lattice --seeds 1 --rides 6 --km 3 --view-rides 0 --out screenshots/w2/lattice` : the maps from above and from the side (`--only busy --tune real=1,radius=8` for the cell network with real pieces; `--only` takes several names).
- `cargo test --release -p minecart_gen lattice` : the five tests. `... probe_links -- --ignored --nocapture` prints what the links of a sample are like.
- The page: `screenshots/w2/lattice/index.html` (not tracked; made by hand from the two tools' output).

## As built (`crates/minecart_gen/src/lattice.rs`)

Chosen by `RoamParams.lattice`; its dials are `RoamParams.lat` (`LatticeParams`). `Roam::web`, `node`, `link`, `track_in`, `ends`, `reach` and `margin` all answer for either network, so every tool runs on both. Node ids stay `Cell`: `[x, -layer, z]`, x and z in quadrants, the layer counted down from 0 at the top of the world (y = 0).

**The stacking is the plan's** (body-centred): a layer's nodes stand on a square grid two quadrants apart; the next layer's stand under the middles of those squares.

**Layer heights.** Layers are a middling link's fall apart at the slope of their own depth (`grade_at`). How many layers lie above a depth is one fixed sum of 64 terms whatever the depth (`layers_above`); the depth of a layer is that turned round in a few steps (`layer_depth`). Tested from the top down to layer 40,000 (over 1,000 km down): each gap is within 0.2 % of the fall the slope asks. Gaps are 14 m at the top, 20 m at 350 m down, 22 m at 800 m.

**Which links exist.** As planned, with three things added:

- A node only ever sends lines to the two lower nodes nearest its heading (within a quarter turn of it): the first always, the second by a chance (`second`, 0.8).
- **No line turns back under the line it came by.** Of those two ways, one is left out if the node above on that side may itself send a line here. Without this a node could send a line back down into the box it had just come through.
- **Each node's heading is off the field's by its own draw** (`jitter`, up to 17 degrees), so that neighbours do not all choose alike.

A node takes every first line sent to it, then second lines up to two lines in all. A node no first line reaches is sent a second line whatever the chance says: 0.3 % of nodes in a sample of 75,600. The last resort (a line outside the sender's two choices) was never needed in that sample; the test fails if it ever is. Each rule asks only about a node's neighbours two layers up and one down.

**The field of headings** is one smooth number from the place (`swing`, `swing_scale` 5,000 m sideways, `swing_deep` 1,500 m in depth). It may not turn faster: across the four nodes over any node it has to turn less than a quarter turn, jitter included.

**A node's heading** is midway between the leftmost and the rightmost of its lines' directions. Tried first: the mean of its lines (the plan's suggestion). With three lines the mean leans to the pair, and the odd line then turns 63 degrees at both its ends, which made links up to 250 m long for a 160 m gap between nodes, too long for their slope band. Midway, no line turns more than about 45 degrees at a node.

**A level crossing** (three in ten of the nodes with two lines each way, as in the cell network) lets each line run straight over, so the two cross at about a right angle and neither turns at all. The cell network's cross at 25 degrees.

**Not a grid:** a smooth bend sideways (`warp` 40 m over `warp_scale` 600 m), up and down (`heave` 4 m), and a nudge of each node (`nudge` 10 m sideways, 0.5 m in height). See "What is not good" for how far that goes.

**A link's box** is its two nodes and the two bent grid points beside them, so boxes side by side share their edges exactly. Within `zone` (60 m) of its own nodes a link may be anywhere; elsewhere it stays inside the box. No margin from the edges is kept, and none is needed: **every box that shares an edge with a link's box, in the same gap, holds a link joined to it** (a sister out of the same split or into the same merge) or nothing. Tracks that are not joined are across a corner (a quadrant away), or in the same column two layers apart, or one and a third gaps apart where a node's zones overlap.

**A link's track** (`Lattice::link`) is a bend, a straight and a bend from the link solver, with bends of 30 m radius where they fit and tighter ones (26, 22, 18, 15, 12, 10, 8 m) only where they do not. A link too short for its fall first **bows**: one bend to a side before the way home (20 to 80 degrees, the least that brings it into its band). Only then a loop. `len` (187 m) is the track of a middling link and sets the gap.

**The link solver** (`src/link.rs`) gained, all off unless asked: a box that roaming must keep to (`Ask::pen`), pieces to lay first (`Ask::first`), `Dials::loops` (off: no loops), `Dials::fine` (the two bends of the way home may be as slight as they come; without it a link that runs nearly straight from node to node found no way onto its end), and `Link::how` (plain, bowed, roamed, looped). The cell network's links are unchanged.

**Built but not measured**, on the word of impl-w2-d (2026-12-22: a track that does not seek the hollows is in one 2.4 % of the time, so the caves come to the track; plain links are right): `seek` (a node takes the best spot of hollow within its nudge), `lroam` (a link roams for air inside its box), `sweep` (every link bows by its own draw).

## What it found

One seed (1), 12 rides of 3 km (37 km a column), real pieces, nothing grown, measured 2026-12-22 with the first command above. Small samples: good for the size of things.

| | The cell network (busy, layout C) | The lattice, second lines 0.5 | **0.8 (as built)** | 1.0 |
|---|---|---|---|---|
| Two tracks run through each other away from a node, a km | 10.0 | 0 | **0** | 0 |
| The nearest track of a link not joined to yours: at a middling place, at 1 place in 4, at 1 in 10 | 14, 8, 5 m | 42, 41, 40 | **42, 41, 40** | 42, 41, 40 |
| The nearest it comes anywhere on the rides | 1 m | 36 | **36** | 36 |
| Another track passes over or under within 30 m, a km | 30.6 | 0 | **0** | 0 |
| Two joined tracks within 5 m of each other further than 40 m from their node, a km | 2.8 | 0 | **0** | 0 |
| Links that miss their slope band | 5.6 % | 0 | **0** | 0 |
| Rides that met a line's end | 0 of 12 | 0 | **0** | 0 |
| Nodes where a line begins below the top | 18.2 % | 0 | **0** | 0 |
| Splits, merges a km of ride (the goal: 3.7 of each) | 2.0, 2.8 | 2.3, 2.9 | **2.6, 3.1** | 3.5, 3.6 |
| A link: median, 1 in 10 over | 204, 282 m | 177, 198 | **177, 198** | 180, 198 |
| Links by shape: bend, straight, bend / bowed / roamed / looped | 46 / 0 / 50 / 4 % | 88 / 12 / 0 / 0 | **88 / 12 / 0 / 0** | 88 / 12 / 0 / 0 |
| Bends of 10 degrees or more: the tightest; half the turning is tighter than; a tenth of it is | 8; 8; 8 m | 18; 26; 22 | **18; 26; 22** | 15; 26; 22 |
| Degrees turned a km | 1,329 | 653 | **642** | 637 |
| A 3 km ride: how many of the 12 points of the compass it heads to (middling ride, least); how far it ends from its start | 12, 10; 20 % of its length | 7, 5; 64 % | **7, 6; 64 %** | 7, 6; 63 % |
| Of a ride, in a hollow | 21.6 % | 2.0 | **2.5** | 3.4 |
| Nodes a cubic km | 1,835 | 1,017 | **1,017** | 1,017 |
| The web of the box (4 km by 4 km by 600 m, and its margin) | 37 s | under 1 s | **under 1 s** | under 1 s |

From the other tool on 6 rides (18 km): a cart that leaves a node at its depth's coasting speed reaches the next within 1.5 m/s under and 0.9 m/s over the speed of that depth (1 link in 20 at each end); the most pull past the bank along a link is 30 degrees at the median and 40 at the most.

1. **Tracks cannot meet away from a node, and do not.** No run-through in 111 km over the three columns; the nearest unjoined track is the link two layers down in the same column, 36 to 42 m off, all along. In the test's own sample (406 links, every pair checked) the nearest is 37.6 m.
2. **Every link fits its slope band** without a loop: 88 % are a bend, a straight and a bend, 12 % bow to one side.
3. **No line ends, none begins below the top**, by the rules themselves.
4. **Junctions come less often than the goal** even with every node asking for a second line (3.5 splits a km against 3.7), because three nodes in ten that have two lines each way are level crossings, where there is no choice. With the built 0.8 a split comes every 385 m. To reach the goal: fewer crossings, or quadrants of about 100 m. Not tried.
5. **Half the turning of before, and gentler**: the tightest bend ridden was 18 m; half of all turning is in bends of 26 m or wider.
6. **A ride keeps its direction for kilometres.** A 3 km ride ends two thirds of its length from where it began and heads to 7 of 12 compass points; on the cell network it wanders (a fifth, all 12). The field of headings may not turn faster (see above), so this is the lattice's nature, not a dial left low.
7. **With nothing grown a ride is 3 % in a hollow**, as impl-w2-d found for any track that does not seek them (W2-rethink.md, finding 9). The caves have to come to the track.

## What is not good (look at `lattice_top.png` and `lattice_side.png`)

- **From above it is plainly a grid.** Where the field heads along the grid's axes, every node sends its lines to the two diagonal neighbours ahead, and the picture is a chain-link fence: rounded squares 220 m across, nodes in rows. The bend and the nudges do not hide it. A harder bend (70 m over 500 m, nudges of 14 m) still holds every claim (nearest unjoined track 33 m, no link off its band) but bows 21 % of links, needs bends down to 10 m, sends a few links round a loop (three on its map, none on the 12 rides), and still reads as a grid (`screenshots/w2/lattice_bent`). A rider does not see the map; whether the ride feels like a grid is not something these numbers say.
- **From the side the nodes stand in columns**, one over another every second layer, 220 m apart.
- **Most links between two junctions are an S with two sharp corners.** Two lines that share a node must leave it on one heading, and the lattice's lower neighbours are a quarter turn apart, so each turns about 45 degrees at the node. A link with such a node at both ends has to move a quadrant sideways in a quadrant forward: 30 m straight out of the node, a bend of 60 to 70 degrees, a straight, the same bend back. That is where the bends of 18 to 26 m are. A link between a junction and a plain node, or along a line that runs straight on, is a gentle curve or nearly straight.
- **The slope band is nearly used up by geometry**: S links are 200 to 220 m, straight ones 155 to 165 m, and the band takes about 23 % either side of the middle. So the lattice cannot be bent or nudged much further, and height cannot vary within a layer by more than a few metres.
- **Other lines are never in sight by luck.** No track passes over or under within 30 m, by construction. What a rider sees of other lines is the sister at a junction and whatever the caves of the third layer open on purpose (the line two layers down is 36 to 42 m under every link).

## The plan's claims, one by one

| The plan said | Built |
|---|---|
| Tracks can only meet at a node | Yes |
| A track not joined to yours is never nearer than about 40 m | 36 m where the rides ran, 350 to 950 m down (it is two gaps less the nudges; about 27 m at the very top of the world, where gaps are 14 m: not ridden) |
| Every node one or two lines in, one or two out | Yes, tested on 75,600 nodes |
| No line ends; a line in for every node under the top | Yes |
| Gentle S-curves, hooks of up to 110 degrees for the worst second lines | No hooks: about 45 degrees at a node at most. But the S between two junctions is sharp, not gentle |
| Links need no ovals | Yes: no loops at all; 12 % bow |
| About 1,000 nodes a cubic km; a link's track about 180 m | 1,017; 177 m |
| A split about every 270 m with a second line at two nodes in three | No: every 385 m at 0.8, every 286 m at 1.0 (level crossings take three in ten) |
| Not a grid to the eye | **No** |
| Lines head every way over a long ride | Over many kilometres only |
| Spirals in the column under a node; three-way switches; junction designs in the zone | Not built (not in the job) |

## Not measured

More than one seed; rides longer than 3 km; lines in sight and the cost in triangles on the lattice (impl-w2-d has the caves and the view); `seek`, `lroam` and `sweep`; the very top of the world (layers 0 to 2 are tested for their links, not ridden); depths past 1,300 m (ridden); the game's own speed model along a ride (only link by link).

## Parked for the user (`notes/OPEN_QUESTIONS.md`, 2026-12-22)

Whether a network that is a grid from above is acceptable if the ride does not feel like one; how often a junction should be a level crossing; whether the S between two junctions should be mended by a different lattice.

## If the grid has to go: what could be tried (not built)

- **Quadrants longer along the heading than across** (say 140 by 80 m) make the S gentle, but then lines can only head one way through a patch of lattice; patches with different headings would have to be stitched together.
- **Fewer shared headings**: at a junction with two lines each way, treat it as a crossing with a choice (the user's "crossing with side routes", "double crossover", round W2p): both lines run straight over and the choice is a short connecting curve between them. Then no link is an S, and the weave becomes straight diagonals crossing.
- **A stronger, slower twist of the whole lattice** (turning the grid itself by region) hides the rows over long distances without stretching single links.
