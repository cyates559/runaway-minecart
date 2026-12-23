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

# Job 2: the lattice's ride (2026-12-22)

The job is in `notes/rounds/W2-rethink.md`, "Job 2 for `impl-w2-lattice`", with two items added after the user saw the three layers' page (a flyover; nodes far off the grid). Order: the long link (below, landed), the flyover, nodes far off the grid, junction styles, the fast weave as the default. One item at a time, each landed and told to impl-w2-d.

## The long link (built, off unless asked: `--tune llong=1`)

**In one paragraph.** A node with one line out may send a second line straight down, to the node two layers under it. That line has 43 m to fall and no distance to cover, so it goes round on the spot: a **spiral**, a **switchback** or an **oval**, within 65 m of its column. It is where a track passes over itself (7.7 m between two passes at the least, on the rides measured). With every long link there may be, in the fast weave (`swingdeep=150`), a ride meets one every 1.6 km and its splits go from 1.4 to 2.5 a km; no link leaves its slope band, no two tracks run through each other, and a long link has only the room its column has, so that nothing it is not joined to can come within 12 m of where it may be. Of 2,145 laid, one comes within 5 m of the line it merges with (see "What is left").

**Words.** *Column*: the line straight down through a node. *Top* and *foot*: a long link's two nodes. *Sister*: the other line out of the top, or the other line into the foot. *Zone*: how far from its two nodes, seen from above, a long link may go (65 m).

**Why not the job's rule.** The job asked for a turn-back whose middle node has no other line (A to M to L, L two layers under A) to become one long link. Counted first (`probe_turn_backs`, seed 1, 12,800 nodes, fast weave): that case is 0.23 % of nodes, about one in 80 km of ride, so it could not give the splits back. What does cost the splits: the rule that no line turns back bars a node's second way at 30 % of nodes in the fast weave (16 % in the slow one), so 47 % of nodes have one line out (32 %).

**Tried and dropped: taking the barred way** (the dial `back`, `--tune lback=`, left at 0). With every barred way taken, nodes with one line out fall to 26 %, but 1.5 % of links are then too long for their fall (a line that goes sideways to a node it would otherwise have reached from above: 231 to 284 m for a 21 m fall) and bends of 18 m or tighter go from 5 % to 11 % of all bends.

**Built instead** (`Lattice::long`): a node with one line out to the layer under it sends a long link to the node two layers under it, if that node has one line in from the layer over it, by the top node's own draw (`long`, the share: 0 by default), and only where its column has the room (below). The lines allow one at 20 % of nodes in the fast weave, 12 % in the slow; the room at 96 % of those. Why it keeps the lattice's claims:

- **No node has more than two lines either way**, and whether a long link exists hangs on the ordinary links alone, never on another long link.
- **The four boxes round its column are empty or its sisters'.** In the gap under the top node, the only link in those boxes is the top's one line out; in the gap over the foot node, the foot's one line in.
- **A node's heading ignores its long links**, so nothing about the ordinary links changes when the dial is turned (except that the top's line out, where it has to bow, bows to its own side of the junction).
- **A node with a long link is never a level crossing** (nor a flyover; `Web::set`): a long link has no line to run straight over into.
- **Nothing that is not joined to it can reach it** (`Lattice::long_room`, added after the first landing). A track that is not joined to a long link is a link of one of the nodes round its column: the four of the layer between, the four over and the four under those, and the four beside each of its own two nodes. Such a link keeps inside its box, and all those boxes lie outside the ring of the four boxes round the column, or within 60 m of its node; or it is a long link itself, under this same rule. So a long link's zone is the least of 65 m, the distance to each of those nodes less 60 m, half the distance to each (two long links share what is between them) and the distance to the ring's edges, each less a clearance of 12 m (`LONG_CLEAR`). A column with less than 55 m of room (`LONG_NEED`) has no long link. All of it is known from where sixteen nodes stand.

**Its track** (`Lattice::long_link`). At each junction the long link leaves to the side its sister is not on, and its first turns go that way. Then one of:

- a **spiral**: whole turns of one circle (radius 12, 13.5, 15 or 16.5 m), one to four of them;
- a **switchback**: a half turn of 12 m radius, a leg of 40 to 70 m back past the node, a half turn, a leg out again under the first;
- an **oval**: the same with 16.5 m turns and legs of 5 to 35 m.

Which, by the link's own draw (`long_mix`: 4 in 10 spirals, 3 switchbacks, 3 ovals); the other two if that one cannot be laid. Then the way home (a bend, a straight, a bend), whose last bend turns away from the sister at the foot, round once more if that is what fits. Each shape is tried in many sizes; the ones whose length is nearest the slope of the depth and whose turns stay in the zone are solved first, and the first that is clear is taken. A second, wider search (turns in eighths, a tighter way home) runs only where the first finds nothing.

**Clear** means: on its node, in its slope band, in its zone, and wherever two passes of track are within 5 m of each other seen from above they are 5 m apart in height (`APART`; the job asked 4.5 m within 3.5 m). That holds between the long link and itself and between it and each sister, away from the 25 m round the junction they share.

**The link solver** gained: the sides of the two bends of the way home may be fixed (`Ask::sides`), and each may go round whole turns besides (`Ask::laps`: a spiral is then one bend about one middle, where separate bends would creep forward by their eases); the rough way home is on offer before anything is solved (`link::rough_way`), which is what ranks the sizes; `How` has `Spiral`, `Switchback`, `Oval`.

### Measured

Seed 1, 12 rides of 3 km (37 km a column), real pieces, nothing grown: `cargo run --release -p minecart_gen --example grown -- --only none --numbers --cost 0 --view-rides 0 --rides 12 --km 3 --tune lattice=1,swingdeep=150,llong=1`.

| | Fast weave, no long links | half of them (`llong=0.5`) | **every one (`llong=1`)** | Slow weave, every one |
|---|---|---|---|---|
| Splits, merges a km of ride (goal 3.7 each) | 1.4, 3.1 | 2.2, 3.3 | **2.5, 3.7** | 3.1, 3.4 |
| Long links a km of ride: spirals, switchbacks, ovals | none | 0.24, 0.03, 0.03 | 0.24, 0.13, 0.24 | 0.13, 0.16, 0.08 |
| The least height between two passes of a long link, one over the other | | 7.7 m | 7.7 m | 7.8 m |
| Links that miss their slope band | 0 | 0 | 0 | 0 |
| Two tracks run through each other, a km | 0 | 0 | 0 | 0 |
| Two tracks that share a node within 5 m of each other further than 40 m from it, a km | 0 | 0 | 0 | 0 |
| The nearest track of a link not joined to the ride's | 35 m | 25 m | 25 m | 36 m |
| The tightest bend; the radius half the turning is tighter than | 15; 30 m | 12; 22 m | 12; 16 m | 12; 22 m |
| Degrees turned a km | 601 | 815 | 960 | 850 |
| Compass points of 12 a ride heads to (the middling ride, the least) | 11, 9 | 12, 9 | 12, 9 | 9, 7 |
| A ride ends this far from its start, of its length | 18 % | 15 % | 17 % | 56 % |
| Nodes: one line in and out / split / merge / merge and split / level crossing | 24 / 27 / 29 / 14 / 6 % | 15 / 25 / 27 / 28 / 6 % | 8 / 20 / 22 / 44 / 6 % | 3 / 21 / 13 / 49 / 14 % |

A dozen rides meet about 23 long links: good for the size of things, not for the mix. (Measured again with the room rule in; the first landing's numbers differed by a tenth here and there.)

Every long link of six boxes of 1.8 km by 320 m of depth (`LAT_SEED=1 LAT_TUNE=swingdeep=150,long=1 cargo test --release -p minecart_gen probe_long -- --ignored --nocapture`; seeds 1, 2, 4 and 6 in the fast weave, 3 in the slow, 5 between; second lines 0.5, 0.8 and 1.0): **2,145 long links, every one on its node, in its slope band, in its zone and clear of itself; one comes within 5 m of a sister** (seed 5: 4.3 m from above at one height, 55 m before the junction where they merge). Before the room rule there were 2,229, so 4 in 100 columns lack the room. Track 304 to 433 m, 368 at the middle (the band allows 306 to 491 for that fall). Full turns 1.6 to 3.9, 2.3 at the middle. A zone is 55 to 65 m, 63.6 at the middle, under 60 for one in ten; a long link goes 53 m from its nodes at the middle, 9 in 10 under 57 m. Of seed 1's 350: 190 spirals, 112 ovals, 48 switchbacks; the switchback is the largest of the three and is the one most often given up for another.

Maps: `cargo run --release -p minecart_gen --example roam -- --only lattice --seeds 1 --rides 6 --km 3 --view-rides 0 --tune swingdeep=150,llong=1 --out screenshots/w2/lattice_long` (not tracked). From above a long link is a small knot of loops beside a node. To find one to look at, the probe above names two of each shape with their place (seed 1 in the tests' settings: a spiral at -221, -474, 437, node `[-2, -26, 4]`; a switchback at -2, -474, 216, node `[0, -26, 2]`; an oval at -335, -537, -108, node `[-3, -29, -1]`).

### Tests (`cargo test --release -p minecart_gen lattice`)

- `every_node_has_one_or_two_lines_each_way` now counts long links (none, every one, half): one or two lines out, at most two in, a line in from the layer over it for every node below the top (so none begins a line), every link down one layer across one quadrant or two layers in its own column, what a node sends the other end takes.
- `long_links_keep_to_their_column_and_clear_of_what_they_pass` (new): in a box of the fast weave with every long link, each is a spiral, a switchback or an oval (all three occur), ends on its node in its band, keeps to its zone and between its nodes' heights, keeps `APART` from itself and from its sisters; and with them in, no two tracks that share no node come within 20 m.
- `the_web_of_a_box_is_the_same_inside_a_larger_box` runs with long links and compares the kinds of nodes too.
- `nothing_that_is_not_joined_to_a_long_link_can_reach_it` (new): for every long link of a box, no point within its zone and 11.5 m more of either of its nodes is inside the box, or within the zone, of any link that is not joined to it and shares some of its height. At the default nudge (41 long links in the box's middle), with nodes pushed 25 m and the bend 60 m (12), and pushed 45 m with the bend 90 m, where no column has the room (none).

### What is left

- **One long link in 2,145 comes within 5 m of the line it merges with**, in a column with little room (a zone of 59.8 m): its last bend comes round through the other line's side, because every size that keeps to its own side missed its node in the solver. Tried and taken out again: making the other line keep to its own side of the junction; it brought bends of 8 m and did not mend the case. To be mended in the solver (it does not find the way home when both bends turn the same way and the straight between them is short), or by leaving such a column without a long link.
- **Nodes pushed far off the grid and long links want the same room.** With `nudge=45,warp=90,warpscale=400` no column has 55 m of room, so there are no long links at all; with `nudge=25,warp=60,warpscale=500` about a third as many. This is for the item on nodes far off the grid.
- **The nearest track not joined to the ride's is 25 m with long links** (35 m without): the rule holds 12 m seen from above and no more.
- **Cost:** 350 long links take 10 s on every core of this machine, many times an ordinary link, because each solves up to 26 sizes of each shape until one is clear. Fine on paper; too slow for the game as it is.
- **Not measured:** rides longer than 3 km or more than one seed of rides; the caves round a long link (impl-w2-d); a cart's speed down a spiral in the game's own model (the solver's speed band is held); the top of the world.
- **The goal of a split every 270 m is not met by this alone:** 2.5 a km is one every 400 m. The item on the fast weave as the default looks at second lines and the share of level crossings.

## The flyover (built, off unless asked: `--tune lfly=0.3`)

**In one paragraph.** At a node with two lines each way, each from the layer over it and to the layer under it, the two lines may pass one over the other, 5.5 m apart, and not be joined: a flyover. A ride runs straight through, as at a level crossing, and sees the other line cross over or under it. Every claim holds with half of those nodes flyovers; what it costs is a split and a merge each, more links that bow, and now and then a small loop. **In the fast weave such nodes are only 2 in 10 of all nodes, so even with half of them flyovers a ride meets one every 2.3 km.**

**The share** is impl-w2-d's change of the job (2026-12-22): of every two-by-two node with no long link, a share are flyovers (`fly`, `--tune lfly=`, 0 by default), a share level crossings (`cross`, `lcross=`, 0.3 as before), the rest a merge and a split at once. One draw a node (`Lattice::pass`); with no flyovers the level crossings are the nodes they were.

**How it is laid.** Each of the node's four links ends over or under the node's place by half of `over` (5.5 m, `lover=`): `End::rise`, which the link solver adds to the place it is asked to leave or reach; `Link::points` ends there too, so the caves see two tracks 5.5 m apart at one node. The node's cell is in all four links' keys as before. `NodeKind::Flyover`; `Web::passes` says whether a node's lines run straight through (a level crossing or a flyover).

**Which line goes over is not drawn: the line along one diagonal of the lattice always passes over the line along the other.** A link keeps its diagonal from end to end, so a link between two flyovers passes both over or both under and falls what any link falls. With a draw, one link in four between two flyovers would have had to climb from an under line to an over line: 5.5 m less fall in 21 m, which is off the slope band for any link of middling length and cannot be mended by lengthening. As built, a link next to one flyover falls 2.75 m more or less than its gap, which a bow takes up.

### Measured

Seed 1, 12 rides of 3 km, nothing grown, the fast weave with every long link (`--tune lattice=1,swingdeep=150,llong=1,lfly=...`); level crossings 3 in 10 of the two-by-two nodes throughout.

| The flyovers' share | 0 | 0.15 | 0.3 | 0.5 |
|---|---|---|---|---|
| Flyovers ridden over or under, a km | 0 | 0.11 | 0.32 | 0.43 |
| Level crossings ridden over, a km | 0.3 | 0.3 | 0.3 | 0.3 |
| Splits, merges a km of ride | 2.5, 3.7 | 2.3, 3.6 | 2.2, 3.3 | 2.1, 3.2 |
| Of the nodes: flyovers / level crossings / a merge and a split at once | 0 / 6 / 44 % | 3 / 6 / 40 % | 6 / 6 / 37 % | 10 / 6 / 33 % |
| Links that miss their slope band | 0 | 0 | 0 | 0 |
| Two tracks run through each other, a km | 0 | 0 | 0 | 0 |
| Links that bow / go round a loop | 7 / 0 % | 8 / 1 % | 12 / 1 % | 15 / 0 % |
| The tightest bend | 12 m | 8 m | 8 m | 12 m |
| Long links a km | 0.61 | 0.57 | 0.64 | 0.73 |
| Compass points of 12 (the middling ride, the least); ends this far from its start | 12, 9; 17 % | 12, 9; 21 % | 12, 9; 18 % | 12, 10; 15 % |

**What would give a flyover about every kilometre.** The two-by-two nodes a flyover can stand at are 2 in 10 of all nodes in the fast weave (the rule that no line turns back takes the second way out of many nodes), so a larger share alone does not: at 0.7, with every such node a flyover or a level crossing, 14 % of nodes are flyovers and the dozen rides met one 0.43 times a km again (a small sample: about 16 flyovers ridden). More second lines do, and cost splits and long links, because all three want the same nodes:

| | Flyovers 0.5, second lines 0.8 (as above) | Flyovers 0.5, second lines 1.0 (`lsecond=1`) | Flyovers 1.0, no level crossings, second lines 1.0 |
|---|---|---|---|
| Flyovers ridden, a km | 0.43 | 0.87 | 1.65 |
| Level crossings ridden, a km | 0.3 | 0.5 | 0 |
| Splits, merges a km | 2.1, 3.2 | 1.8, 2.9 | 1.6, 2.6 |
| Long links a km | 0.73 | 0.32 | 0.35 |
| Of the nodes: flyovers | 10 % | 16 % | 31 % |
| Links that miss their slope band; that bow; the tightest bend | 0; 15 %; 12 m | 0; 18 %; 8 m | 0; 26 %; 10 m |

In the test's box with half the share (29 flyovers of 330 nodes): the two lines are 5.5 m apart at the node and never under 4.9 m apart in height where one is within 3.5 m of the other seen from above; no link is off its band.

### Tests

- `flyovers_pass_one_over_the_other` (new): with half the two-by-two nodes flyovers, the web's nodes and links are what they were and only kinds change, from a merge and a split at once to a flyover; every link ends where it should in its band; a link between two flyovers has the same rise at both ends; at each flyover each line is one track, the two are `over` apart within 0.3 m about the node's place, and nowhere within 4.5 m in height while within 3.5 m from above.

### What is left

- *(Mended the same day: a short link bows before it loops, below. At shares 0.15 and 0.3 no link goes round a loop and the tightest bend is 12 m; nothing else in the table moved.)* As first landed, one link in 100 ridden went round a loop of 8 m radius: a link already short for its fall that must lose 2.75 m more.
- **Not measured:** the caves at a flyover (impl-w2-d's layer makes the room); more than one seed; flyovers without long links or in the slow weave.

## The side curve at a flyover (built, off unless asked: `--tune lslip=1` in `examples/roam`)

Asked by `impl-w2-d` on 2026-12-22 after the review's item 6 ("a node that does two things"), built with `review-w2`'s numbers for the bare curve. **Build it for the look, not for the split count** (`impl-w2-d`, the same day): it turned out so.

**What it is** (`Lattice::slip`, `LatticeParams.slip`: the share of flyovers that are asked for one). A curve from the lower line, before the crossing, to the upper line, after it: whoever rides the lower line meets a split, whoever rides the upper line a merge, where a track already passes over a track. It brings two nodes, the **split** and the **merge**, each 60 to 90 m from the crossing, and makes five links of two: what is left of the lower line's link, a straight stretch from the split to the crossing, the curve, a straight stretch from the crossing to the merge, what is left of the upper line's link. At the two new nodes the line runs straight on and the curve parts from it by a lead, as at a turnout. The new nodes have made-up cells (`Lattice::slip_cell`, `slip_of`: far outside the lattice's own, unique, the same on every machine).

**Why it is only where it is proved.** The lower line's link into a flyover loses a layer's 21.3 m and 2.75 m more in about 155 m of straight line: 172 m of track at the band's steep end. With 60 m or more of that a straight stretch, what is left of the link has to be 18 to 26 % longer than the straight line between its own two nodes, in a little over half a link's ground. The solver has two ways there and little between: the short way (too steep, often by under a degree) and the way round a loop (too gentle). A bow adds 10 m at most (traced on six that fail: 88 m to 98 m with 12 m bends, then the jump to 167 m). The upper line's link out of the flyover is the same. So a side curve exists at the flyovers whose falls happen to be kind, and nowhere else; the curve itself never fails.

**How one is proved** (`Lattice::slip`, `slip_plans`, `laid`, `woven`, `link_by`):

- The places that might do are listed by the lattice alone (the two distances from the crossing, 60 to 90 m; the stretches 0, 0.7 or 1.4 degrees steeper than the depth's own slope, `review-w2`'s finding), those first whose leftover links fit their slope band laid plainly with one of the bends the solver tries, then those that lack 10 m of track or less.
- The flyover and its four nodes are put in a web of their own (with the nodes their lines go to), and the five links are solved there as `Lattice::link` solves them first: plain, then, for what is left of a link, one bow whose angle is sought by halving between too steep and too gentle, with bends of 18 or 12 m. Each must be on its nodes, within its slope band and inside its ground, and the curve 10 m from the flyover's two other links. The first set of places that passes is the side curve; a flyover goes without once three places of one of its new nodes have failed.
- **Nothing else in the lattice hangs on a side curve**, so nothing else has to be proved: both lines pass the crossing headed as they would without one; a line's end at a node looks past a new node to the node the line had (`Roam::ends`); there is none where a long link is laid beside a link that would be cut (out of the node the lower line comes from, into the node the upper line goes to). And the five links hang on no other side curve: of flyovers next to each other that are both asked, only the one with the least key is tried.

### Measured

The lattice's probe (`LAT_TUNE=swingdeep=150,long=1 cargo test --release -p minecart_gen --lib probe_slips -- --ignored --nocapture`: seed 4, a box of 1.4 km by 200 m of depth, half the two-by-two nodes flyovers, every one asked):

- **Of 189 flyovers asked, 54 have a side curve** (29 %): 112 are first among their neighbours, 78 of those have places worth trying, 54 are proved. With 3 flyovers in 10 instead of 5 (the rides below) it is over a third: about 1,085 side curves in a web of 42,250 nodes.
- Of the 21 whose four nodes have all their lines in the box, every one of the five links is on its nodes, in its band and in its ground. What is left of a link: 72 to 168 m (middling 127 and 149), 8 and 7 of 21 bowed. The stretches: 66 to 91 m. The curve: 115 to 145 m (middling 134), always a bend, a straight and a bend.
- The curve comes within 20 m of a track it shares no node with, and within 6.1 m of a line it has left 40 m behind (`review-w2` reckoned 6.7 m).

Rides (`examples/roam --only lattice --numbers --rides 12 --km 3 --tune lattice=1,swingdeep=150,llong=1,lfly=0.3,...`: 4 seeds, 48 rides of 3 km). A different web sends a ride other ways, so 0.1 or 0.2 between two columns is noise.

| | Level crossings 0.3 | with side curves | Level crossings 0.1 | with side curves |
|---|---|---|---|---|
| Splits a km | 2.4 | 2.6 | 2.8 | 2.8 |
| Merges a km | 3.1 | 3.3 | 3.3 | 3.6 |
| Level crossings a km | 0.4 | 0.4 | 0.1 | 0.1 |
| Flyovers passed a km | 0.4 | 0.3 | 0.4 | 0.3 |
| Real links with no way onto their node / too steep / too gentle | 0 / 0 / 0.1 % | 0 / 0 / 0 | 0 / 0 / 0.1 % | 0 / 0 / 0.1 % |
| A link, shortest 1 in 20 | 159 m | 126 m | 162 m | 120 m |
| Rides that came to a line's end | 0 of 48 | 0 of 48 | 0 of 48 | 0 of 48 |
| Of all nodes: split / merge / level crossing / merge and split / flyover, % | 22 / 21 / 7 / 37 / 7 | 23 / 23 / 6 / 35 / 6 | 22 / 21 / 2 / 41 / 7 | 23 / 23 / 2 / 39 / 6 |
| Working out the web of 42,250 nodes | 2 s | 67 s | 2 s | 77 s |

- **Level crossings at 0.1 beside 0.3** (asked with this job): 0.4 more splits a km and 0.2 more merges, 0.1 level crossings a km instead of 0.4.
- **Side curves move the counts by a tenth or two**, as said. Fewer flyovers are passed because half of those who come to one on the lower line take the curve.
- The 0.1 % of links too gentle is there without side curves (this tool counts four seeds; the flyover's table above, one).

### What it costs

One try at a link takes 10 ms (the solver walks the whole chain sample by sample, four times for every step of its search), and a flyover's proof is 8 to 60 tries: the web of 42,250 nodes takes 67 s on 12 threads against 2 s. Two things would cut it, neither built: a turtle that gives only where a chain ends, for the search (about half); and a better guess of which places hold, so that fewer are tried (two places in three that are tried first fail).

### Tests

- `a_side_curve_leaves_the_lower_line_and_joins_the_upper` (new): on a sample of 26 side curves, every node of the web without them stands as it did and has its kind, and every link but the two a side curve cuts has the ends and the box it had; no flyover next to one with a side curve has one; of the six with all their lines in the box, the new nodes are a split and a merge, the five links and the flyover's two others are on their nodes, in their bands and in their ground, the pieces are one track at the new nodes, the stretches are straight and 5.5 m one over the other at the crossing, and the curve keeps 4.5 m from a line it has left 40 m behind (6.6 m measured) and 10 m from any other track (21 m). It is slow: 10 to 35 s.
- `a_line_through_a_node_keeps_its_diagonal` (new), for a fault found on the way: where the headings turn fast with depth, 1 two-by-two node in 400 sends a line back down the side one came in by (a line was made to come to it). A flyover there stepped 5.5 m in height. Such a node is a merge and a split whatever its draw (`Lattice::pass`).

### What is left

- **Where there is none.** 2 flyovers in 3 go without: a neighbour that is asked too (27 % at 3 flyovers in 10, 41 % at 5 in 10), a long link beside, or no places that hold. More would have one if the two cut links had less to lose (a flyover's lower line 2.75 m under its node and its upper line 2.75 m over is what costs), not by trying harder.
- **Not looked at:** the bank at the two switches, the caves and supports at the new nodes (`impl-w2-d`'s layer; it reads cells only as keys, so the made-up ones are safe), more than one seed for the probe, the slow weave, flyovers without long links.
- `examples/grown` has no key for it (it was `impl-w2-d`'s that day): `"lslip" => roam_params.lat.slip = v`.

### The review's word (`review-w2`, 2026-12-22, on 98bfa1b)

**Agreed as built; leave it off until W2p and spend no more on it now.** The user's own "crossing with side routes" is W2p's (DECISIONS), so it is shown to them there before anyone makes it faster or more frequent.

- **Level crossings stay at 0.3** (the user: "I like level crossings"; 0.1 leaves one in 10 km). The reviewer measures less for 0.1 than the table above: 2.6 and 2.6 splits a km at 0.3 against 2.8 and 2.7 at 0.1 (seeds 1 and 2, 60 rides of 3.1 km each). Either figure can be off by 0.1 to 0.2.
- **The curve the other way round is ruled out** (off the upper line, down onto the lower; the reviewer's test of the bare curve): the two links it cuts would mostly fit, but the curve has 5.5 m more to lose, and kept 6 m clear of both lines with one bow at most it held at none of 36 settings 570 and 1,200 m down and at 1 of 18 at 300 m.
- **If more flyovers should have one later:** draw the flyovers from the nodes where a curve holds, instead of trying harder at those already drawn. Not tested; it means proving more nodes.
- **For W3:** a proof takes 0.1 to 0.6 s on one thread, so in the game it has to run well ahead of the player, off the main thread.

## Nodes far off the grid (`hold`: finished 2026-12-22, behind its dial, off)

**Where it stands.** Held once on the review's first answer to its item 6, taken up again on `impl-w2-d`'s word when the review turned that answer round (keep the lattice; `hold` with a push of 45 m). **It now holds every claim of the lattice on what was measured, and has its test.** It is still off by default: whether rides look less like a grid with it is the user's to say (rides from above, as first built beside `nudge=45,lhold=1`; `impl-w2-d` shows them). In `examples/roam`: `--tune nudge=45,lhold=1`. `examples/grown` has `nudge` but no key for `hold` (`"lhold" => roam_params.lat.hold = v > 0.5`). What was finished, and what it measures now, is under "Finished" below; the table and the paragraphs round it are from the first build.

**A short link bows before it loops** (`Lattice::link`). A link too short for its fall tries, with bends of 12 m or wider: a bow of 20 to 80 degrees to one side, then of 100 to 140, then the way home with its two bends on the sides that make it longer, then a loop of 12 m or wider. Only then the same with bends of 10 and 8 m. Before, a bow of 20 degrees with an 8 m bend came before a bow of 30 with a wide one, and a loop took the tightest bend first.

**Why a pushed node breaks links** (the lattice's probe, seed 4, a box of 1.4 km by 200 m of depth, the fast weave, every long link; `LAT_TUNE=... cargo test --release -p minecart_gen --lib probe_links -- --ignored --nocapture`). Every link off its band was too long for its fall, never too short. They are the S-shaped links whose straight line lies 55 to 60 degrees off both nodes' headings: 45 to 70 m longer than the straight line between their nodes, so a link whose nodes are 180 m apart is already at risk (3 % of those, half of those 220 m apart). A long link has no room at all once its neighbours may stand 45 m nearer.

| Nodes pushed by up to | Off their band | Bow | Round a loop | Long links, of all links | Tightest bend | Nearest two tracks that share no node |
|---|---|---|---|---|---|---|
| 10 m (the default), as it was | 0 | 7.7 % | 0 | 8.1 % | 12 m | 35 m |
| 20 m | 0.1 % | 13.9 % | 0.1 % | 4.8 % | 8 m | 31 m |
| 30 m | 0.9 % | 19.4 % | 0.2 % | 1.5 % | 8 m | 28 m |
| 45 m | 4.7 % | 20.3 % | 0.8 % | 0.1 % | 8 m | 19 m |
| 45 m, and the lattice bent 90 m over 400 m | 10.9 % | 19.4 % | 1.1 % | 0.4 % | 8 m | 9 m |
| bent 90 m over 400 m alone | 1.5 % | 17.9 % | 0.6 % | 2.7 % | 8 m | 28 m |
| 45 m, layers further apart (`len` 200 / 210 / 220) | 0.9 / 0.2 / 0.1 % | 27 / 36 / 41 % | 2.4 / 3.0 / 6.1 % | 0.2 % | 8 m | about 20 m |
| 45 m, a short link bows before it loops | 4.7 % | 21.0 % | 0 | 0.1 % | 8 m at 1 bend in 500 | 19 m |
| 45 m, held (`hold`), as first landed | 0.2 % | 13.4 % | 0 | 8.7 % | 10 m at 1 bend in 500 | 27 m |
| **45 m, held, as finished** | **0** | 12.2 % | 0 | **8.7 %** | 10 m | 29 m |
| 10 m, held | 0 | 4.4 % | 0 | 8.7 % | 12 m | 35 m |

(The held rows count a wider sample, 1,994 links against about 1,500 to 1,700, because the web of a box reaches further when nodes may be moved.)

**What `hold` does** (`Lattice::flat`, `rules`, `kept`, `settle`, `guess`):

- **Ground.** A node's own draw is moved, by as little as does it, inside these edges, each made from bent grid points and from which links there are, never from where another node stands, so two nodes each inside their own ground hold what is between them: at least 0.65 of a quadrant's diagonal between any two nodes a quadrant off each way; at most 1.4 of it between two that are linked (each keeps within half of that of the middle between their grid points); the two nodes of a column that asks for a long link within 8 m of their grid points, and the twelve nodes round it far enough off for the room a long link needs and, as finished, 12 m more (`Lattice::long_asked` is `long` without the room, so it hangs on no node's place).
- **Height.** A node stands up to 5 m over or under its layer. For each of its links a guess of the shortest it can be laid (straight on for 25 m at each end, between those a bend, a straight and a bend of 12 m, and 15 m more: as measured, a link laid with 8 m bends is within 15 m of that at 99 links in 100) gives the least fall it can have; what its fall on the layers has over that is its margin; the node at its top may sink by half the margin and the node at its foot rise by half, and if the margin is less than nothing they must move apart (by half of what lacks each as first built; as finished by the whole of it each, and then the rise, below). Within that the node takes 0.7 of the mean of what its links ask for a middling slope.

### Finished 2026-12-22

Three things were wrong, each found with the probe (`LAT_TUNE=swingdeep=150,long=1,nudge=45,hold=1 LAT_SEEDS=4,1,2,3 cargo test --release -p minecart_gen --lib probe_held -- --ignored --nocapture`).

- **A link's least fall was reckoned too low.** A link's two ends lie at the depth's own slope whatever the slope of its middle: its two changes of slope and each lead, 10 to 50 m of track at 6.4 degrees where the band's gentle edge is 4.9. That is up to 1.3 m of fall, and a node used it to sink (`Lattice::margin`, `SETTLE_ENDS`).
- **A node with a line in and a line out both too long stood midway, and one of them lost.** Height is now settled in two steps (`Lattice::settle`). First each node takes a height from its own links, as before (`rough`). Then **a link that still lacks fall is mended from above** (`rise`): the node at its top rises by what lacks, and if that leaves a link into that node short, the node over it rises in its turn. Followed four links down, so a node's height hangs on the nodes within two links of it and up to six links under it, and on nothing further.
- **A long link found no way clear of the other line at its foot**, 3 of 377 with nodes pushed 45 m (it crossed that line 50 m from the node, 2 m apart in height); none of 282 without the push. The push had brought the nodes round a column to the very least room a long link is laid in (1 column in 4 had under 57 m, where without the push 1 in 10 has under 60). The nodes round a column that asks for a long link are now held 12 m further off (`HOLD_ROOM`): none of 376. With 6 m: 1.

And it was slow, by the review's count 99 and 161 s against 27 and 31 s for the same rides: every node asked again where each node within two links of it stands. The lattice now keeps what it has been asked (`Lattice::ins_how`, `flat`, `margin`, `rough`): the four seeds of rides below take 25 s with `hold` against 18 s without, the web of 43,091 nodes about 2 s more.

**Measured** (four seeds; the probe's box of 1.4 km by 200 m of depth, the fast weave, every long link; only links whose two nodes have all their lines in the box, see "A web's rim" below):

| | As now (nodes pushed 10 m) | Pushed 45 m, held |
|---|---|---|
| Links off their slope band | 1 of 3,249 (too gentle) | **0 of 4,603** |
| Links whose straight line runs within 5 degrees of one of the grid's four directions | 82 to 84 % | **48 to 53 %** |
| A link's straight line: shortest 1 in 20, median, longest 1 in 20, longest | 140, 156, 172, 192 m | 121, 156, 191, 218 m |
| A node off its layer: median, 1 in 20 over, most | 0 | 0.6, 1.9, 4.2 m |
| **Two links of different layers that share no node: the least they are apart** | 30.5 m | **28.9 m** |
| **The least height between them where one passes over the other** | 30.3 m | **29.2 m** |
| Links that bow / go round a loop (seed 4) | 7.7 % / 0 | 12.2 % / 0 |
| Tightest bend (seed 4) | 12 m | 10 m |
| Long links not clear of themselves or of the lines at their nodes (seed 4, a larger box) | 0 of 282 | 0 of 376 |

- **The gap between layers is not touched by nodes leaving their layer's height.** Two links one over the other in the same quadrant and next gaps always share a node, so links that share none are two gaps apart or in different quadrants: 29 m at the least, where the reasoning of finding 13 asked for 15.
- Before the long links were given their room the second row read 44 to 46 %: with every column that may have a long link having one (`long=1`), many nodes stand round such a column. With fewer long links it would read lower again; not measured.

Rides (`examples/roam --only lattice --numbers --rides 12 --km 3 --tune lattice=1,swingdeep=150,llong=1,lfly=0.3` and the same with `,nudge=45,lhold=1`; 4 seeds, 48 rides of 3 km):

| | As now | Pushed 45 m, held |
|---|---|---|
| Splits, merges, level crossings, flyovers a km | 2.4, 3.1, 0.4, 0.4 | 2.4, 3.1, 0.4, 0.4 |
| A link: median, shortest 1 in 20, longest 1 in 20 | 180, 159, 372 m | 183, 153, 378 m |
| Full turns a km | 2.8 | 3.0 |
| Real links with no way onto their node / too steep / too gentle | 0 / 0 / 0.1 % | 0 / 0 / 0 |
| A cart that left at its node's coasting speed arrives off the next node's by: slowest 1 in 20, median, fastest 1 in 20 | -1.4, +0.2, +1.0 m/s | -1.9, +0.2, +0.9 m/s |
| The most pull past the bank along a link: median, 1 in 20 over, most | 31, 40, 42 degrees | 31, 39, 43 degrees |
| Rides that came to a line's end | 0 of 48 | 0 of 48 |

**Test:** `nodes_pushed_far_off_the_grid_are_held` (new): with the nodes pushed 45 m and held, in the fast weave with every long link, every claim of `long_links_keep_to_their_column_and_clear_of_what_they_pass` holds (each link on its node and in its box, long links clear of themselves and of the lines at their nodes, no two tracks that share no node within 20 m), every link whose two nodes have all their lines in the web is in its slope band, and two links of different layers that share no node are 20 m or more apart in height where one passes over the other.

**A web's rim** (true without `hold` too; it was hidden while links had fall to spare). The web of a box leaves out a line whose other node is outside it. A node at the rim that has lost a line is then laid as another kind than it is (a node with two lines each way as a start, with its lines parting by a lead where they should run straight through), so **a link at a web's rim is not the link the same two nodes have in a larger web**. With `hold` such a link can also miss its slope, since its nodes' heights were reckoned for the headings it really has. Whoever lays links from a web (W3) must take a box a node's reach larger than what it uses, and use only links whose two nodes have all their lines (`Lattice::ins`, `outs` say how many there are).

### Mended after the review (2026-12-22, `review-w2`'s batch 3, "nodes pushed 45 m and held")

The review agreed to keep it and found two faults and a test too narrow. All three reproduced here, then mended. Measured with `LAT_TUNE=swingdeep=150,long=1,nudge=45,hold=1,fly=0.3`, seeds 1, 5 and 6, a box 1,400 m wide, 60 to 260 m down and 500 to 700 m down (`probe_held`, which now takes `LAT_Y` and counts links outside their box).

| | Before | After |
|---|---|---|
| Links too gentle beside a flyover (seeds 1 and 5: of 2,406 near the top, of 2,357 deep) | 1, 2 | 0, 0 (and 0 of 2,419 on seed 6) |
| Links outside their box | 1 (seed 1 near the top, by 30 m) | 0 |
| Two links of different layers that share no node, at the least, near the top: seeds 1, 5, 6 | 21.0, 16.0 m | 21.3, 16.5, 22.0 m |
| The same 500 to 700 m down | 29.5, 28.1 m | 28.4, 29.0, 27.8 m |

- **A flyover's 2.75 m was left out of a link's least fall.** At a flyover a line leaves or arrives 2.75 m over or under the node, so a link with one flyover at an end has that much more or less fall than its nodes' heights say. `Lattice::margin` now counts it (`Lattice::flies`).
- **A link that held its slope but left its box had nothing else to try.** `link_by` tried a bow, the long way round and a loop only for a link too steep. It now tries the same for one outside its box (and gives no loop outside its box for it).
- **The test runs at three depths with flyovers** (`nodes_pushed_far_off_the_grid_are_held`: 120 to 240 m, 520 to 640 m and 1,140 to 1,260 m down, three in ten of the two-by-two nodes flyovers). It asks for 15 m between links of different layers that share no node, which is what the caves count on (W2-rethink.md, finding 13); it measures 21.9, 27.2 and 32.7 m. The layers are nearer each other near the top because the slope is gentler there. It takes 34 s where it took 9.
- **Rides as before** (four seeds, 48 rides of 3 km, `nudge=45,lhold=1,lfly=0.3`): splits, merges, level crossings, flyovers a km 2.4, 3.1, 0.4, 0.4; no real link off its slope; 27 s.
- **Left for W3, as the review says:** `Lattice::pass` draws a node's kind from its cell without the seed, so every world has its flyovers and level crossings at the same cells. Mixing the seed in is two lines, but it moves every flyover `impl-w2-d` has drawn, so it waits.

### Two lines of one junction crossed away from it (found by `review-w2` on 580b559; mended 2026-12-22)

With the nodes pushed and held, two ordinary lines that leave one node, or come to one, could cross each other 50 to 60 m from it, a metre or two apart. Nothing looked for it: the claim "no two tracks within 20 m" leaves out pairs that share a node, and only long links were tested against their sisters. Reproduced with the review's measure (every two ordinary links out of one node or into one; both points 36 m or more of track from that node; within 5 m seen from above and in height: `sisters_cross`, printed by `probe_held`). `swingdeep=150,long=1,nudge=45,hold=1`, a box 1,400 m wide:

| Pairs that cross: out of one node / into one node | Before | After |
|---|---|---|
| 20 to 200 m down, seed 1 | 13 of 421 / 30 of 415 | 0 / 0 |
| seed 2 | 7 of 435 / 21 of 453 | 0 / 0 |
| seed 5 | not counted | 0 of 444 / 0 of 412 |
| 500 to 660 m down, seed 1 | 2 of 305 / 10 of 369 | 0 / 0 |
| seed 2 | 4 of 274 / 12 of 304 | 0 / 0 |
| seed 5 | not counted | 0 of 358 / 0 of 369 |

Of the 99 pairs before, 93 came within 2 m. Without `hold` none crosses (the review: 0 of 715 and 0 of 675).

- **Why**, as the review read it: held nodes can stand near each other, a short link between two of them takes a long way round to lose its fall, and within 60 m of a node a link's box lets it go anywhere.
- **The mend** (`Keep` in `lattice.rs`; the rule the review's checker tried in a Python port): from 32 to 62 m from a node where it has a sister, seen from above, an ordinary link keeps 2.5 m or more to its own side of that node's heading (`SIDE_FROM`, `SIDE_TO`, `SIDE_KEEP`). Its own side is the one its lead takes it to; at a node whose two lines run straight through (a level crossing, a flyover) it is the side its other node is on. Where the link's other node lies on the wrong side of the heading the rule is left out for that end. A try that does not keep to its side counts as one that leaves its box, so `link_by` goes on to a bow, the long way round or a loop inside its box.
- **Only with `hold`.** Long links and a side curve's links are not asked (a long link goes all round its node at other heights; it is tested against its sisters in three dimensions, as before).
- **Nothing else moved** (the same boxes with three in ten two-by-two nodes flyovers, seeds 1, 2 and 5): no link off its own side, off its slope or out of its box, of 3,857 near the top and 2,920 deeper. Links of different layers that share no node: 16.5 to 17.7 m apart at the least near the top, 28.4 to 29.4 m deeper. Rides (four seeds, 48 rides of 3 km, `nudge=45,lhold=1,lfly=0.3`): splits, merges, level crossings, flyovers a km 2.4, 3.1, 0.4, 0.4, 3.0 full turns a km, a link 183 m at the median, all as before; 24 s.
- The port lost links to the rule (12 of 8,202 and 30 of 5,991 with no way that fits). Here none did; the two things done differently are the rule left out where the other node is on the wrong side, and the ways `link_by` already had for a link outside its box.
- **Tests.** `nodes_pushed_far_off_the_grid_are_held` now also claims that no two lines out of one node or into one cross (three depths, flyovers on). `the_web_of_a_box_is_the_same_inside_a_larger_box` and `nothing_that_is_not_joined_to_a_long_link_can_reach_it` run with `hold` too, as the review noted they did not.

### The same rule asked always: two lines out of a flyover ran through each other (found by `review-w2` on 40ad4bc; mended 2026-12-22)

A fault in the lattice **as it stands, without `hold`**, that the measure above could not see because it left out the first 36 m of each line. At a flyover near the top the line that leaves 2.75 m over its node goes a long way round to lose that height (about 295 m of track for 160) and comes back through the line under it 24 to 45 m from the node.

- **The measure is now the review's** (`sisters_cross`): every two ordinary lines out of one node or into one, leaving out only the places where both are within the junction (`junction_at`), as `clear_of` does for a long link. "Near" is within 5 m seen from above and in height; "carts would touch" is within 2.5 m from above and 3.3 m in height.
- **Measured** (`swingdeep=150,long=1,fly=0.3`, 20 to 200 m down, a box 1,400 m wide, `probe_held` with `sides=0` and `sides=1`):

| Two lines out of one node, outside their junction | Rule off: near / carts would touch | Rule on |
|---|---|---|
| seed 1 | 11 of 338 / 6 | 0 / 0 |
| seed 3 | 11 of 375 / 8 | 0 / 0 |

  All at flyovers. Two lines into one node: none either way. 500 to 700 m down none either way (seeds 1, 3).
- **The mend:** the own-side rule of the section above is asked of every ordinary link, behind a dial that is **on** (`LatticeParams.sides`; `sides=0` in the lattice's probes and `lsides=0` in `examples/roam` switch it off).
- **What it moves in the lattice as it stands:** 20 and 36 of 1,011 and 1,058 links near the top, 21 and 21 of 810 and 811 at 500 to 700 m (2 to 3 %). Near the top most of them are the long ways round, now 86 to 127 m shorter. Deeper most were plain links that ran within 2.5 m of their node's heading without coming near their sister; they now bow, 10 m longer at the median. In the tests' box 353 of 399 ordinary links are plain where nine in ten were (the two tests that asked nine in ten now ask 85 in 100).
- No link is off its slope or out of its box for it (the one link too gentle 500 to 700 m down on seed 1 is too gentle without the rule as well). Rides are the same (four seeds, 48 rides of 3 km: 2.4, 3.1, 0.4, 0.4; a link 180 m at the median; 2.8 full turns a km), 12 s against 8.
- **With `hold`, and with `hold` and headings turned**, under the new measure: none near on seeds 1, 2 and 5 at both depths.
- **Test:** `two_lines_of_one_node_keep_clear_of_each_other` (seeds 1 and 3 near the top with flyovers; and with the rule off on seed 3 two lines touch, so the measure sees the fault). `tracks_in`, which every test of a box of links goes through, uses the same measure.

### A junction is larger where carts are fast (`junction_at`; the review's second point, 2026-12-22)

A lead may be no tighter than a flat turn is allowed at the depth's speed, so far down two lines that part by leads take longer to stand 5 m apart. `JUNCTION` (25 m) said where two lines of one node count as one junction; 4.9 to 5 km down that was 4.6 to 4.9 m of the 5 asked, so nearly every way of a long link failed against its sister and the best of a bad lot was laid.

- **Measured** (`hold`, 4.9 to 5 km down, `probe_long` with `LAT_Y=-5000,-4900`): long links not clear of the other line at one of their nodes, by the probe's own test, 26 of 171 on seed 1 and 19 of 122 on seed 2 (one of those also out of its room). All but one a seed were 23 to 26 m from the node.
- **The mend:** `junction_at(depth)`: 25 m down to about 250 m, 26.5 m at 600 m, 27.8 m at 1,300 m, 30.0 m at 5 km, 31.2 m at 10 km (where two leads have parted by 5 m, and 4 m more; `probe_junction` prints it). `clear_of` uses it. After: 1 of 171 and 1 of 122, and the probe takes half as long (38 and 24 s against 72 and 52), since a long link no longer goes through every try.
- **What is left, and it is older than `hold`:** a long link whose way home comes within 5 m of the line into its foot 50 to 58 m of track before that node, 3.7 to 5.0 m apart seen from above and 1.0 to 1.4 m in height. One a seed in those two boxes at 5 km; 1 of 479 and 0 of 499 at 440 to 760 m with `hold`; 1 of 283 at 90 to 260 m down **as the lattice stands** (seed 1, no `hold`), and none of 350 at 440 to 760 m. The two tracks run side by side there on their way to one merge. Every way the long link tries fails against that sister, so the one laid is its best. **Mended 2026-12-23, and it was worse than written here** (carts would touch on some): see "A long link through a line it shares a node with" below.

### Two smaller things from the same review (2026-12-22)

- **Of the ways that miss their slope `link_by` keeps the nearest miss**, not the one with the widest bend (its first). The review counted 5 of 3,410 links at 4.8 to 5 km and 1 of 1,843 at 1.5 km where they differ. Not counted again here.
- A lap's "under" is now reckoned to 0.8 of the link's own fall, not to 35 m (see the laps of two sizes below).

**What is left.**

- **Whether a ride looks less like a grid** is not measured here: the second row above is of links, not of rides. By the review's count `hold` does not spread a ride's directions any better (the weave by depth does that); it hides the rows of nodes.
- Its numbers (0.65, 1.4, 8 m, 0.7, 5 m, 15 m) were set once and not turned; only the long links' room was. Tried and not taken: linked nodes at most 1.3 or 1.2 of a diagonal apart instead of 1.4 (before the rise was built, 1.2 left no link too gentle, at 55 % of links along the grid against 45 %).
- A node asked for alone, outside a web, asks about every node within six links of it. Not timed.
- The lattice bent harder with `hold` (`warp=90,warpscale=400`) leaves 1.2 % of links off their slope by the review's count: not to be done. `back` stays at 0 (the review: links that turn 90 degrees or more at both ends together are not mended).

### A long link through a line it shares a node with (found and traced by `review-w2`; mended 2026-12-23)

What the section above leaves as "what is left" was a real fault. By the review's count on the lattice as it stands 4 of 1,482 long links ran so near a line they share a node with that carts would touch (seeds 1 to 6, 20 m to 5 km down), and 3 of 2,114 with `hold`. Three causes, each with its mend.

1. **The solver gave up on ways that exist** (`link.rs`). A step of its solve can make the straight between the way home's two bends shorter than nothing. `chain` lays such a straight 0.01 m long whatever its number, so its length no longer moves the end, the determinant is nothing and the way came back as no way at all: 45 of 61 and 63 of 82 ways at two failing nodes, the clear ones among them. **Mend (the review's, one line):** the straight is kept over nothing between steps. By the review's count none of 3,832 ways found before is lost or changed, one failed way in three is now found, no ordinary link of 581 is laid another way and about 1 long link in 17 is. The ways that have no answer now run all 40 steps (the review has a rule to stop them early; not taken, rides take no longer).
2. **The own-side rule's own doing** (4af0472). An ordinary link beside a long link went round a loop to reach its own side of their node, and the loop stood over or under the long link's first 35 m (2.4 and 3.5 m from above, 4.8 and 4.9 m in height on two of 453 long links in my boxes; 1.5 and 0.7 m on the review's). The long link is laid after its sisters and had no clear way left.
   - First try, the review's, built and measured: the rule not asked at an end beside a long link. It cleared those three and made a new one (seed 4: the ordinary line from [-3,-65,5] 4.1 m beside the spiral into [-4,-66,6] at the same height, 50 m before their node).
   - **What is built, the review's softer rule:** beside a long link the rule is asked of the plain link and of the bows only. A link that would have to go the long way round or round a loop to keep it is laid without the rule at that end (`Keep::eased`, `Lattice::ordinary`). In my boxes 1 ordinary link in 8,532 is.
3. **No way in its room at all** (one link: seed 5, [-1,-209,5] to [-1,-211,5], 5 km down; it ran 0.5 m from the line into its foot seen from above, 2.4 m in height). I printed all 121 ways it tries. Down there a bend eases in and out over about 14 m, and the middle of its spiral and the middle of its last bend stand nearer each other than that: every way home on its own side ends with the straight at nothing and 0.3 to 7 m off its node. With the widest spiral (16.5 m) the own-side way solves and is clear of both sisters, but 1.8 m out of its room (58.7 m from its nodes; the room is 56.9 m). Every way round the sister's side runs through the sister, which comes in along the node's own heading for its last 40 m. **Mend:** of the ways that are not as they should be, a long link takes one that is on its nodes and its slope, clear of itself and of its sisters and up to 3 m out of its room (`LONG_SLACK`), before one that is in its room and through its sister. A long link keeps 12 m from where any track it is not joined to may be (`LONG_CLEAR`), so 9 m are left. About one long link in 1,500. Not built: laying such a link as the two ordinary links it replaced, or asking more room of a long link where carts are fast (the review: no need).

**Measured with all three** (`swingdeep=150,long=1,fly=0.3`, and with `nudge=45,hold=1`; `probe_long`, `probe_held`):

| | With the three mends |
|---|---|
| Long links, seven boxes 1,800 m wide (as it stands: 90 to 260 m seed 1, 1.2 to 1.4 km seed 4, 1.5 to 1.7 km seed 2, 2.9 to 3 km seed 3, 4.9 to 5 km seed 5; held: 440 to 760 m seed 1, 4.9 to 5 km seed 2) | 1,764: none within 5 m of a line it shares a node with outside their junction (seven of them were, before), none near itself, none off its slope; one 1.8 m out of its room |
| Ordinary links, eight boxes 1,400 m wide (as it stands seeds 1 and 3, held seeds 1 and 2; 20 to 200 m and 500 to 700 m down) | 8,532: none out of its box, none off its own side, 1 laid without the rule beside a long link; of 2,749 pairs of lines out of one node and 2,940 into one, none within 5 m outside their junction |
| Rides, four seeds, 48 rides of 3 km | as before: splits, merges, level crossings, flyovers a km 2.5, 3.1, 0.4, 0.4; a link 180 m at the median; no ride to a line's end; 12 s as it stands, 40 s held (the machine was busy) |

**Test:** `long_links_that_found_no_clear_way_are_clear_of_their_sisters`: six real cases, each in a box of 900 m round its node (two of the first cause, three of the second, the one of the third). All six are on their nodes, in their slope band and clear of themselves and of their sisters; five are in their rooms and the sixth is out by no more than `LONG_SLACK`. Checked by hand: the first two fail without the solver's line, the next three with the rule asked of every way.

**The review's own count of the three together** (`review-w2`, 2026-12-23; 72 boxes: as it stands seeds 1 to 8, held seeds 1 to 4; 5 to 200, 500 to 660, 1,300, 1,900, 2,900 and 4,900 m down; every two lines of one node, leaving out only where both are within `junction_at`; eight of the boxes laid again with this tree's two files, every point of 4,408 links the same):

| | Pairs of lines of one node | of them with a long link | Within 5 m | Carts would touch |
|---|---|---|---|---|
| As it stands | 49,421 | 11,202 | 1 | 0 |
| Held | 24,876 | 6,594 | 2 | 0 |

None of the 17,796 pairs with a long link comes within 5 m. The three that do are a line into a flyover and the line out on its side (below).

**Known and not mended:**

- **Ordinary links too gentle for their depth, older than these mends** (looked into 2026-12-23; no cheap cure as the lattice stands, a test counts them). 33 of 34,142 by the review's count (29 of 22,847 as it stands, 4 of 11,295 held), by up to 0.9 degrees; no long link of 4,621. 21 of the 29 are in one box: seed 3, 4,880 to 5,000 m down.
  - **Cause:** a link's first and last 30 m lie at the depth's own slope, and the rest must hold the band. With a layer's fall (a link of 170 m at the depth's slope) that lets a link be about 213 m of track. Where the field of headings turns from one pair of diagonals to the next, a node's heading is along a diagonal, so one line into it comes in a quarter turn off its straight line; with its other end an eighth turn off the same way such a link is 216 to 264 m at the least (bends of 8 m, on straight lines of 147 to 186 m). In that box the field turns right across it (154 long links where other seeds have 40 to 86). The 2.75 m of a flyover is a second, smaller cause (1 of the 21).
  - **What cures it is `hold`,** which sets each node at the height its links ask: in that box 17 of 286 ordinary links are too gentle as it stands, 2 of 286 pushed and held, 1 with the headings turned as well (`probe_held`, a wider box: 21 of 392, 3 of 507, 1 of 507). What is left with `hold` is a node at the most it may move off its layer (5 m, `SETTLE_MOST`) or a link 7 m longer than `hold` guessed (bends ease over 14 m down there; `SETTLE_OVER` was measured higher up). As the lattice stands a node cannot move, and nothing else I found shortens such a link.
  - **It is a fault of slope only.** Such a link is the best of ways that all miss, and 3 of the 17 leave their box as well (by 1.6, 4.2 and 7.7 m); none comes within 36 m of an ordinary link it shares no node with.
  - **Test:** `links_too_gentle_for_their_depth_are_counted_five_km_down`: that box, as it stands at most one ordinary link in 14, held at most one in 100, none too gentle by a degree, none too steep, every one home, none within 20 m of an ordinary link it does not join. The other tests look no deeper than 1,260 m, where no link is off its slope.
- **A line into a flyover and the line out on its side:** mended, next section.

### A line into a flyover and the line out on its side (found by `review-w2`; mended 2026-12-23)

At a flyover the two lines run straight through, so a line in and the other line's way out are on one side of the node. Near the top the line that leaves 2.75 m over the node is soon as low as the line that came in 2.75 m under it, and a link's box lets it go anywhere within 60 m of a node. Nothing looked at such a pair: `sisters_cross` asks two lines out or two lines in.

- **The measure:** `in_and_out_cross` (tests), the same as `sisters_cross` for a line into a node and a line out of it: within 5 m seen from above and in height, leaving out only where both are within the junction; marked where carts would touch.
- **The mend** (`Keep::ahead`, under the dial `sides`, on): at a node whose two lines run straight through (a flyover, a level crossing), from 32 to 62 m from it, a line out keeps 2.5 m or more ahead of the node along its heading and a line in as far behind it. Like the own-side rule it hangs on the link and its node alone.
- **Counted** (`probe_held`, `swingdeep=150,long=1,fly=0.3`, a box 1,400 m wide, 5 to 200 m down; every pair of a line in and a line out of one node, all of them at flyovers):

| | Seeds | Pairs | Within 5 m before | carts touch | Within 5 m now | carts touch |
|---|---|---|---|---|---|---|
| As it stands | 1, 4 | 2,689 | 1 | 0 | 0 | 0 |
| Pushed and held | 1, 4, 9, 16, 20 | 8,939 | 8 | 1 | 1 (4.7 m apart) | 0 |
| Held and turned 35 degrees | 1, 4 | 3,439 | 6 | 2 | 1 (5.2 m apart) | 0 |
| Held and turned 35 degrees | 9, 16, 20 | 5,500 | not counted | | 0 | 0 |

- **Deeper, with the rule:** none of 2,869 pairs turned and 1,979 as it stands at 500 to 700 m (seeds 1 and 3); none of 478 and 351 at 4.9 km (seed 3).
- **No harm found:** in those boxes no link more misses its slope or leaves its box, and no two lines out of one node or into one come within 5 m. It lays 2 of 1,011 links another way as it stands, 12 of 1,275 held and 14 of 1,275 turned (seed 1, near the top); all but three of those 28 become shorter, by 42 to 123 m: the long way round that came back past the node is no longer taken. Rides are the same (4 seeds, 48 rides of 3 km: every row as before, as it stands and turned).
- **Tests:** `two_lines_of_one_node_keep_clear_of_each_other` asks that no line in and line out come near (seeds 1 and 3, no `hold`); the helper of `nodes_pushed_far_off_the_grid_are_held` and `junction_headings_turned_by_a_draw_hold`, and of every test of a box of links, asks that carts touch on none.
- **Not the same count as the review's** (6 of 820 where carts touch in the first 70 m, `hold`, the same five seeds): mine leaves out the places where both lines are within the junction, as `clear_of` does, and found 1 where carts touch.
- **Not measured:** seeds other than these, `fly` other than 0.3, and the two pairs that stay within 5 m were not drawn.

## Junction styles (built in part, then held 2026-12-22 on impl-w2-d's word; not on main)

`impl-w2-d` asked that nothing new be started while the reviewer looks at a finding on long links (next section). Its message came when this was already built, so it is **set aside on the local branch `impl-w2-lattice-turnouts`** (one commit on top of 9e8aeec, not pushed, not for main as it is).

- **What it is** (`LatticeParams.turnout`, off: the share of nodes asked). A node with two lines out or two lines in, whose lines do not run straight through and that has no long link, lays its heading along one of those lines by its own draw: that line runs straight on with no lead, the other of its side hooks away by a lead (`Lattice::straight`, `Web.straight`, `Roam::ends`). The rest are wyes as now, the heading midway.
- **Only where every link keeps its fall.** A line that hooks is about 30 m longer. A node is a turnout only if each of its links then has 0.5 m of fall to spare on the layers, whether the node at the link's other end is a wye or the turnout it is asked to be, so that no node's style hangs on another's.
- **Found: about 1 junction in 9 holds as a turnout** (seeds 4 and 1, every node asked: 102 and 98 of about 895 such nodes, of which 593 and 532 could be asked, the rest having a long link). Trying each of a node's lines in turn gave no more (117 and 88). With nodes pushed 45 m and held: 110 and 108 of about 1,200. No link left its slope band for it. More turnouts would take links with more fall to spare (layers further apart), not a better draw.
- **Unfinished:** a hooking link can leave its box: 1 of 46 turnouts in the test's box (the link from [3, -33, -5] to [4, -34, -4]). The test `a_turnouts_heading_lies_along_one_of_its_lines` is written and ignored for that. `examples/roam` has the key `lturnout` and a row for turnouts passed on that branch; rides were not measured.

## A long link's lap at its node (asked by impl-w2-d 2026-12-22; answered from the code, nothing built)

`impl-w2-d` found that on a switchback and on an oval the track first passes over itself right at its node (the junction stands 19 to 27 m over the link's own lower pass), and asked whether they could keep 40 m of plain track at each end inside the room they have.

- **Why it is so: it is built in.** Their lap is laid as hairpin, leg, hairpin, leg (`Lattice::link`, the long link's `firsts`), beginning 10 to 30 m from the node (the change of slope, and the lead where there is one). Two equal hairpins bring the second leg back onto the node's own line, so it runs under the node and the link's first stretch, one lap lower (a switchback's lap is 155 to 215 m of track, an oval's 114 to 174 m). A spiral's coil touches that line 30 m out and lies to one side of it, which is why a spiral's start is sound.
- **Moved 40 m out as it is laid, it does not fit.** The lap would reach 40 m and a leg and a hairpin from the node: 92 to 122 m for a switchback (legs 40 to 70 m, hairpins 12 m), 62 to 92 m for an oval (legs 5 to 35 m, hairpins 16.5 m). The room is 55 to 65 m. No switchback, and an oval only with its shortest leg in the widest rooms.
- **Laid beside the node's line, as a spiral is, it fits by the room.** Both legs to one side of the line (10 and 34 m off it, say), entered by a turn after the 40 m: with legs of 40 to 60 m it reaches 50 to 55 m, and the least room is 55. How often the solver finds one clear of the two sister lines and onto the foot's heading is not known without building. A guess: a quarter to a third of today's switchbacks and ovals would find no way and come out as spirals (today about 1 in 9 already does: spirals are 47 % of long links where the draw asks for 40 %).
- **One case nothing mends:** the two nodes stand one over the other, so where the foot's heading is near the reverse of the top's, the last 40 m into the foot lie under the first 40 m out of the top. Not counted.
- **A half measure of a few lines:** a second hairpin of another radius than the first (12 and 16.5 m) lays the lower pass 9 m beside the node's line instead of under it, in the same room. The junction is then off its own lower pass, though only by 9 m; where the track then first passes over itself hangs on the way home, not known without building.

## Laps of two hairpin sizes (built 2026-12-22, behind its dial, off: `--tune ltight=1` in `examples/roam`)

The review's answer to the section above ("no lead; the lap tightens instead"), ordered by `review-w2` and confirmed by `impl-w2-d`.

**In one paragraph.** A switchback's and an oval's lap is a hairpin, a leg, a hairpin and a leg. With both hairpins of one size the second leg comes back right under the link's first stretch and its node. With the second hairpin tighter than the first it comes back to the inside of the first stretch: about 17 m beside it for a switchback (hairpins of 18 then 8 m) and 10.5 m for an oval (16.5 then 10 m). The junction then stands on the rim of the lap, not over its lower pass.

- **The dial** is the hairpins themselves: `LatticeParams.lap_switchback` and `.lap_oval`, each (first, second) in metres of radius; as they stand (12, 12) and (16.5, 16.5). `LAP_TIGHT` holds the review's sizes. Keys: `ltight=1` in `examples/roam`; `tight=1` in the lattice's own probes, with `sfirst`, `ssecond`, `ofirst`, `osecond` for trials. `examples/grown` is `impl-w2-d`'s and gets its key there.
- **A way that leaves its junction alone is preferred.** Of the ways that are as they should be (on their node, in their slope band, in their room, clear of themselves and of their sisters), a lap that tightens takes the first that passes under neither its own first 40 m nor the last 50 m of a line into its node (`under_its_start`, `passes_under`: from 2 m lower to 0.8 of the link's own fall, `lap_deep`, and within 8.2 m seen from above, the review's measure; it was 35 m until the review found that near the top, where a long link falls 34 to 39 m, its own foot then counted as "under"). Where no way does, it takes the first that is as it should be, so the shape is kept.
- The way home and everything else of a long link are unchanged, and so is every link while the dial is off.

### Measured (seed 1, 350 long links in a box 1,800 m wide 440 to 760 m down, `swingdeep=150,long=1,fly=0.15`; `probe_long`)

| | As they stand | Hairpins of two sizes |
|---|---|---|
| Spirals, switchbacks, ovals laid | 190, 48, 112 | 180, 28, 142 |
| Long links not as they should be | 0 | 0 |
| Switchbacks with under 20 m of track before the first place a later pass going the same way lies within 5 m under it | all 48 | none of 28 |
| Ovals with under 20 m before it | all 112 | 5 of 142 |
| Switchbacks: the nearest pass 8 to 30 m under the node, seen from above | 2.2 m (median) | 17.3 m |
| Ovals: the same | 5.6 m | 16.2 m (within 8 m on 11 of 142) |
| Switchbacks that pass under the last 50 m of a line into their node | 41 of 48 | 0 of 28 |
| Ovals that do | 96 of 112 | 16 of 142 |
| Switchbacks that pass under their own first 40 m | 48 of 48 | 10 of 28 |
| Ovals that do | 112 of 112 | 74 of 142 |

- **What is left under a lap's own start is mostly its way home**, one level further down (about 29 m under the first 10 m, 7 to 8 m off seen from above): the link's foot is under its top, so its last turn comes round near there. It is not the lap's own lower leg.
- **Fewer switchbacks** (28 against 48): the first hairpin of 18 m reaches 55 m from the node, which is the least room a long link has. The rest come out as ovals, so there are as many laps (170 against 160).
- **Tried for ovals and not taken:** 16.5 then 8 m (127 laid, 71 under their own start, 15 under a line in) and 18 then 10 m (120, 61, 15). Tried first for switchbacks, as the review first had it: 16.5 then 10 m (30 laid, 25 under a line into their node).
- **Rides** (four seeds, 48 rides of 3 km, `llong=1,lfly=0.15`, with and without `ltight=1`): splits, merges, level crossings, flyovers a km 2.7, 3.3, 0.4, 0.2 both; no real link off its slope; no ride to a line's end; 10 s against 7.

### Places to look at (seed 1, `swingdeep=150,llong=1,lfly=0.15,ltight=1`)

- A switchback: from [9, -31, -3], at (1008, -580, -331), 376 m of track. It was a switchback before.
- An oval: from [0, -36, 0], at (10, -685, -9), 340 m. It was an oval before.
- An oval: from [4, -36, 2], at (433, -685, 242), 395 m. It was an oval before.
- The switchback `impl-w2-d` first looked at, from [0, -26, 2], is an oval now (366 m). So are those from [3, -27, -3], [4, -34, 0], [0, -26, -6] and [-3, -23, 1].

### Tests

`a_lap_that_tightens_comes_back_beside_its_start`: with the review's sizes every claim of a box of links still holds (seed 4); each lap begins with the two hairpins asked for; 22 of 26 laps have 60 m or more of track before the first place a later pass going the same way lies within 5 m under it (none of 25 has 20 m with hairpins of one size); 3 of 26 pass under a line into their node (21 of 25).

### Near the top, and a wider berth for a line into the junction (measured 2026-12-22, after the review of 580b559)

With "under" reckoned to 0.8 of the link's own fall. Seed 1 and seed 2, 90 to 260 m down, `swingdeep=150,long=1,fly=0.15,tight=1`:

| | Seed 1 | Seed 2 |
|---|---|---|
| Spirals, switchbacks, ovals laid | 138, 31, 114 | 80, 22, 87 |
| Switchbacks that pass under the last 50 m of a line into their node | 11 of 31 | 4 of 22 |
| Ovals that do | 12 of 114 | 10 of 87 |
| Switchbacks that pass under their own first 40 m | 21 of 31 | 12 of 22 |
| Ovals that do | 66 of 114 | 44 of 87 |

- Near the top the switchback is the weak one, as the review says: a third of them still pass under a line in. At 440 to 760 m the figures are as in the table above (ovals under a line in 15 of 142, where it was 16).
- **A wider berth, asked by `impl-w2-d`** (a landing reaches 7 to 12.5 m to each side of a line, so a lap 8.2 m clear of a line into its junction can still run through that line's landing: the oval from [0, -36, 0] has 57 m of tunnel in one). Tried with a temporary switch, **not built**: the lap prefers a way that keeps 13 m from the last 50 m of a line in. It costs no laps and no time (the same shapes are laid: 180, 28, 142 and 138, 31, 114). Counted at 13 m, laps that pass under a line in: ovals 46 of 142 to 31 at 440 to 760 m and 44 of 114 to 32 near the top; switchbacks 14 of 28 and 26 of 31 both ways. So it frees about a third of the ovals and no switchback: a switchback has no other way to offer.

### What is left

- **The pits are fitted by `impl-w2-d`** (`GrowParams::tight`, its word of 2026-12-22): a later pass up to 21 m to the inside still makes a lap.
- **Not measured:** seeds other than 1 and 2 (and 4 in the test); with nodes pushed 45 m and held; how a lap with an 8 m hairpin rides.
- A long link now asks for the lines into its top node as well as for its sisters, when the dial is on: 19 s against 12 for the 350 links of the probe.
- **Next, on `impl-w2-d`'s word (2026-12-22): junction headings turned by their own draw** (the section below).

## Junction headings turned by a draw (`LatticeParams.turn`, degrees; `lturn` in `examples/roam`, `turn` in the lattice's probes; built, off, on main with its test)

`review-w2`'s idea, taken up on `impl-w2-d`'s word (2026-12-22). On this grid a junction's heading is midway between its lines, which is always along x or z; a link runs along a diagonal from node to node, so every link is an S with both ends along x or z. That is the brick pattern seen from above. With `hold`, each junction's heading is turned by its own draw, up to `turn` degrees either way; not at a level crossing or a flyover, whose lines run straight through.

- **Cut back, not the bare draw** (`Lattice::turn`): the whole turn, 0.6 or 0.3 of it, or none: the first at which every link of the node (a) keeps 0.5 m of fall to spare on the layers, or as much as it has unturned, whether the node at its other end is turned or not, and (b) leaves the node no more than 75 degrees off the straight line to its other node, or no further than unturned (`TURN_PARTS`, `TURN_SPARE`, `TURN_OFF`).
- **Why (b):** a link's box is a corner of about 90 degrees at its node. With the bare draw one link in 2,000 found no way in its box (86 degrees off its straight line, 51 unturned) and 4 in 1,000 grazed the box's edge by 0.5 to 0.7 m between two of the link's own checks. A limit of 55 degrees cut half the turns to nothing (a junction's turn 0 to 2 degrees at the median); 65 and 75 are both sound, and 75 keeps nearly the whole draw. With `turn` on a link also checks its box at every fourth sample, not every eighth (`Keep::every`).

### Measured (`swingdeep=150,long=1,nudge=45,hold=1,fly=0.3`, with and without `turn=35`; `probe_held`, a box 1,400 m wide)

| | Held | Held and turned |
|---|---|---|
| Links off their slope, out of their box, off their own side; sisters near each other (seeds 1, 2 and 5, near the top and 500 to 700 m down; 7,332 links) | none | none |
| Nodes asked a turn that get the whole, a part, none (seed 1, 500 to 700 m) | | 409, 143, 188 of 740 |
| A junction's turn: median, 1 in 4 over, most (seeds 1, 2, 5; near the top / deeper) | | 10, 18, 35 / 3 to 9, 15 to 17, 35 degrees |
| **Of the 30 m next to each junction, track within 10 degrees of x or z** (seeds 1, 2, 5), 20 to 200 m down | 35.1, 35.3, 34.7 % | **27.1, 27.0, 26.2 %** |
| the same, 500 to 700 m down | 44.6, 47.5, 40.7 % | **30.9, 32.3, 31.0 %** |
| Of all the track, within 10 degrees of x or z, 500 to 700 m down (any way at all: 22.2 %) | 28.0, 28.8, 26.7 % | 23.7, 24.5, 23.2 % |
| Links of different layers that share no node, at the least (500 to 700 m) | 28.4, 29.4, 29.0 m | 26.2, 24.1, 25.0 m |
| Long links (seed 1, 2) | 132, 146 | 132, 146 |

- The lattice as it stands, 500 to 700 m down: 44.4 and 46.6 % next to a junction (seeds 1, 3), 28.9 and 29.2 % of all the track. So `hold` alone changes neither; the turn brings the track next to a junction two thirds of the way to "any way at all".
- **A correction.** An earlier version of this note said the turn showed no drop here. That was a fault in `probe_held`, found by `review-w2`: it counted, for every link, a straight line from the link's end to the world's origin. Mended; the count of the 30 m next to a junction is the review's.
- The straight line from node to node is not touched by the turn: it runs along a diagonal as before (within 5 degrees of the grid's four directions on 45 to 53 % of links held, 82 to 84 % as it stands).
- **Rides** (four seeds, 48 rides of 3 km, `nudge=45,lhold=1,lfly=0.3,lturn=35`): splits, merges, level crossings, flyovers a km 2.4, 3.1, 0.4, 0.4; a link 186 m at the median; 2.9 full turns a km; no link off its slope; no ride to a line's end. **103 s against 24 s without the turn**: a node's turn asks for the fall to spare of each of its links, both ways, at up to three sizes. Not looked into.

### Test

`junction_headings_turned_by_a_draw_hold`: at two depths (120 to 240 m and 520 to 640 m down, flyovers on) every claim of `nodes_pushed_far_off_the_grid_are_held` holds with `turn` at 35; a node whose two lines run straight through is not turned; none is turned by more than asked; one node in three is turned 5 degrees or more.

### The pictures (drawn 2026-12-22; not tracked: `X:\Games\minecart-impl-w2-lattice\screenshots\w2\turn\`)

`today_`, `held_` and `turned_` each with `_top.png` (a slab 1,500 by 1,000 m from above, 800 m down) and `_paths.png` (eight rides of 3 km from above, the same eight in all three; the white bar is 500 m). Seed 1, `lattice=1,swingdeep=150,llong=1,lfly=0.3`, then `nudge=45,lhold=1`, then `lturn=35` as well; `examples/roam --seeds 1 --rides 8 --km 3 --view-rides 0 --starts cells --out <dir> --tune <those>`. `--starts cells` (new) picks rides by their first node's place on the grid, so the three settings ride the same rides.

| Four seeds, 48 rides of 3 km, the same rides (`--starts cells`) | Today | Held | Held and turned |
|---|---|---|---|
| **180 m on, a ride heads the same way (within 45 degrees) / to a side / back** (any way at all: 25 / 50 / 25) | 50 / 40 / 11 % | 47 / 42 / 11 % | 46 / 43 / 11 % |
| Splits, merges, level crossings, flyovers a km | 2.5, 3.1, 0.4, 0.4 | the same | the same |
| A link at the median; full turns a km | 180 m; 2.6 | 183 m; 2.7 | 186 m; 2.7 |
| Time | 14 s | 29 s | 43 s (103 s once, with other work on the machine) |

- **By eye** (mine): in the slab the turned junctions no longer all face along x or z and the brickwork is weaker; the rows of nodes still show. The rides from above look much alike in all three.
- **What a caption must not say** (`review-w2`): the user's words were "always forward or to the side". A ride goes forward or to a side 89 to 90 % of the time in all three. The turn changes the map, not the ride.
- No page was made of them: the files are for `impl-w2-d`'s page.

### Owed

- **Mended since (315896a):** a line into a flyover and the line out of it on the same side, which could touch with `hold` (the section "A line into a flyover and the line out on its side").
- **The time it takes, looked at 2026-12-23 and left:** four seeds of 12 rides of 3 km build in 59 s held and turned, against 20 s as the lattice stands (the same machine, the same hour). About half of the difference is placing the nodes of the measured box: 7 s for its 43,000 nodes a seed against under 1 s, which is 0.16 ms a node and nothing in the game, where a few hundred are placed at a time. The other half is the links: 11 s against 4.5 s for a seed's rides, since a turned heading asks a bow or a way round more often. Not looked into further; it matters for W3 only if links are laid on the main thread.
- Not measured: more than four seeds, depths over 700 m, with laps that tighten or the side curve.
