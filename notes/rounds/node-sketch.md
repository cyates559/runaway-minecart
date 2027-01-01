# `node-sketch`: throwaway pictures of a track system that calculates and does not guess

**Where it stands (2027-01-01):** two pages are made, both private to the user: the first https://claude.ai/artifact/VyTwrDD7eSCpAtPJJWsBx9 and, after their words on it, the second with open caves https://claude.ai/artifact/VwgwrNd4tc5T75geGFUyco, which waits for them. Code: `notes/prototypes/node-sketch/` and `node-sketch-2/`. Pane: Opus 5.6, high effort. A throwaway; the game is not touched.

## The user's words (2026-12-31)

*"what I'm trying to solve for is what I'd call [...] "brute forcing" [...] the brute forcing to me just feels like it's not the solution I want [...] part of it is the performance"*. *"if nothing changed about the existing world, but we removed the guesswork/brute forcing, then I would be very happy"*. *"I'd want to try to solve the guessing for the rocks."*

Their idea: *"the world is divided into uniform cubes, the faces of the cubes have door nodes, neighboring cubes share doors. Step 1 for figuring out what's in a cube (based on the seed): we start with a bunch of points, but only in two dimensions (we don't think about the height of each point yet). doors become points on the edge of the square cross section/top view.  Step 2 would be to randomly connect those points together in a graph such that each door point can go at least one another door point. this graph can be directed (since doors should also be directed).  Tracks crossing (level or not) would only happen at these points. (and maybe step 1 and 2 could get combined somehow to build an even more natural network?) [...] we'd have to have a formula for the vertical change in each line (from point to point) to go from 2D to 3D (and decide how tracks intersect, whether they go under or over each other at the original 2D points or whether they are level and whether they get to form a junction or a level crossing).. and then lastly generate the rock around the track.."*

Several layers per cube: theirs too (*"I was going to suggest several layers per cube next"*). Wish list to keep in mind: level crossings, better highways (tracks side by side), more plunges, more obstacles, jumps, fewer spirals. Said yes to: *"yes lets have an opus pane come up with some throwaways"*.

## What was proposed to them (a proposal, try it and say where it fails)

Points with a minimum spacing, triangulated, a random choice of the edges (so nothing crosses on the flat); height per point, every line running from the higher end to the lower, every point but an exit with a lower neighbour; the height over the distance makes a line gentle, a plunge or a jump; a point with two heights for over and under; rock calculated from the track (nothing underneath a track in a layer, so a support reaches the floor). **Open and the hard part:** supports through lower layers; smooth, bounded bends where lines leave a point; the track's real limits (`rounds/W-requirements.md`: it keeps falling).

## Ends in

A **private artifact** (they are on the MacBook and cannot open files): a few neighbouring cubes, first the flat drawing, then 3D they can turn and zoom, layer by layer, with a button for another seed. Rough rock only if it comes cheap. With it, in plain words and short: what is calculated without a single retry, where you had to guess or it broke, and what you would ask them next. Nothing retries: where your method fails, show it failing. Code under `notes/prototypes/node-sketch/`, not in the crates, nothing under `site/`. Report the link to the orchestrator.

## What was made (2026-12-31)

`gen.js` is the network (a pure function of seed and place), `view.js` and `index.html` the page (flat drawing in five steps, 3D, a ride with switches), `check.js` the count: `node check.js 4 25 1` (cubes a side, seeds, first seed; about 30 s). Gaia has no Node on the path; `~/.lmstudio/.internal/utils/node.exe` runs it.

**How it works.** A cube is 360 m wide with 8 layers of 45 m. In each layer a cube either gathers (all doors lead in, one drop leads down) or spreads (the drop from above leads to all doors), alternating like a chessboard in all three directions; so doors have a direction and no compass direction is favoured. Points: one per 60 m patch, moved a little, dropped by rule where too near a door or the drop. Joined by a Delaunay triangulation. Heights: one set of linear equations (each point the weighted mean of its neighbours), so every point has a lower and a higher neighbour. Each door gets one line to the drop, picked by the seed among the ways that bend well (one sweep from the drop outward). Each bend stays in its point's circle; everything at a point lies in one tilted plane. Six fixed points stand round a drop, used in turn by lines in and lines out, so these never lie over each other.

**Counted over 100 seeds** (8,000 cube-layers, 12,500 km): 0 doors without a way, 0 tracks through each other, 0 rides stuck (2,000 rides of 5 km); a cube made alone is the same as after its neighbours (30 of 30). Ride: 5.4 degrees on average, a choice every 430 m, a plunge every 185 m. About 1.3 ms a cube-layer in JavaScript, track only.

**Where it breaks:**
- Few crossings: 1,571 level and 256 over and under, one cube-layer in four. Lines to one drop join instead of crossing.
- Plunge tops: half are steeper than 32 degrees (59 at most), and nearly every crest is under the 41 m radius that holds a cart down at 20 m/s (8 m at the tightest).
- Bends: 2.8 % under 18 m, the tightest 10.4 m; no easing, no bank.
- Supports: about 12 % of the samples are over the open hole round a drop, with nothing under them; 0.8 % are over 16 m (21 at most); 2.5 % dip into the floor.
- Not tried: walls, roofs, caverns, obstacles, whether a jump lands.

**Proved and only counted are two things:** the lower neighbour, and no crossing away from a point within a cube's layer, follow from the method; clearance between layers near a drop is only counted.

**Asked on the page:** does the gather, drop, spread pattern show in a ride; crossings first (two drops in some layers) or plunges that can be ridden first; a cave floor under each layer, or mostly tunnels.

## The user after seeing the page (2026-12-31, in this pane)

- On whether the gather, drop, spread pattern shows: *"1 yes I notice where the lines meet up and often 3 lines cross each other creating a sort of hexagon... maybe we just need more 2D points but a lower limit on how many connections a point can have? Or maybe I'm misunderstanding"*. (The hexagon is the sketch's own doing: six fixed points round every drop, up to three lines in and three out. They had missed the ride button at first.)
- "Crossings first or rideable plunges first" was not clear to them: *"What do you mean?"* Not answered yet.
- On the rock: *"I don't want a cave floor under each layer and I don't want mostly tunnels with a cavern here and there .. I just kinda want as many caverns generated around the tracks as is reasonable, I want the formula to put walls right next to tracks (so that we get wall supports), and I'd want the caves to span the whole cube (not just one layer at a time)... but curious what you think here, am I going past the other limittations?"*
## The second page (2027-01-01)

The user's *"yes proceed"* to: several small drops, fewer connections, caves as tall as the cube with walls beside the tracks. Code: `notes/prototypes/node-sketch-2/` (`gen.js` the network, `rock.js` the rock, `work.js` makes them in the background, `check.js` and `rockcheck.js` the counts; the page needs a web server, a `file:///` link does not run its worker).

**The network.** A cube is 480 m with 10 layers of 48 m and three or four drops a layer; a drop takes one line in and lets one or two out below, on its far side. Each line is laid once, in a fixed order, by one sweep over the falling edges: dear are bends under 18 m and a fifth connection, cheap is crossing a line already laid. Over 80 seeds (2,880 cube-layers, 7,400 km): 0 doors or drops without a line, 0 tracks through each other, 0 rides stuck; 15 points of some 95,000 with more than four connections; 3,928 level crossings and 777 over and under (0.64 a km, 0.15 on the first page); ride 5.1 degrees, a choice every 380 m, a plunge every 200 m; 3.8 % of bends under 18 m, the tightest 5.2 m; steepest fall 78 degrees. About 6 ms a cube-layer.

**The rock.** All cave to begin with. For every stretch of track the triangle on one side is rock, from 4 to 11 m above the track's surface to 17 m below; columns of 22 m radius run through all layers, one every 240 m; each wall is joined to a column by a rib 18 m wide along the shortest row of triangles; then room for the cart is cut. Over 32 seeds (384 blocks, a 4 m grid): 78 % cave; held by a wall 92 %, by rock below 3 %, by nothing 5 % (one gap over 36 m, 58 over 22 m); 78 % of the track has 20 m or more open to a side, 5 % is tunnel; 111 of some 156,000 supports stand in another track's way; 290 loose rocks left, 960 m3 the largest. 195 ms a block with four counts running side by side, about 90 to 110 ms alone, on Gaia in JavaScript.

**Left alone or broken:** plunge tops are still far too sudden; no easing, no bank, no obstacles. The ribs cross open cave much like bridges, against "rock is never a bridge" (DECISIONS, 2026-12-22); asked on the page.

**Asked on the page:** is this the kind of cave they meant, more open or more rock; are the ribs fine or should walls stand on rock all the way down where they can; the plunges next?

## The second page, changed (2027-01-01, later)

The user on it: *"1 this seems fine, it's hard to understand the visualization, I'd have to try I think.  2 the cave being less open to feel more real is probably fine. 3 yes..."* (1: is this the kind of cave; 2: may walls stand on rock all the way down in place of bars; 3: the plunges next). Same page, same code folder.

- **Plunges.** Each straight has a least and a most it can fall while it tips over on a radius of 60 m or more (24 m/s stays on) and levels out on 14 m or more, at 45 degrees at the most. Heights for the chosen lines only: a share of the fall by length, more for a plunge; then all limits are met together as difference rules (shortest ways between points), loosening only the stretches that contradict each other, in at most 30 steps. A door lies lower the nearer it is to a drop on the side it feeds. Lines under 250 m are dear. A switch lies in a plane that slopes with its line.
- **Counted over 56 seeds** (2,016 cube-layers, 5,600 km): 0 doors without a way (1 drop of some 6,800 without a line), 0 tracks through each other, 0 of 1,120 rides of 5 km stuck. A simulated cart lifts off the rails 0.76 times a km; the version before, by the same count over 3 seeds, 8.3. 6 % of straights are past their limit, mostly on short lines. A plunge every 460 m (200 before), a choice every 445 m, 4.4 degrees on average. Bends under 18 m: 4.4 %, the tightest 5.2 m. 123 of some 70,000 edges do not fall. About 11 ms a cube-layer.
- **Rock.** A wall with rock of the layer below under it goes all the way down; half of them do. To get there the side of the track that becomes rock follows a map that is the same in all layers. The others keep their bar to a column. Over 24 seeds: 74 % cave, 93 % held by a wall, 3 % by rock below, 4 % by nothing (one gap over 36 m), 13 % tunnel (5 % before).
- **The page** opens on one cube; in the ride the track is gravel and timber, a cart is in front, and its speed follows the slope.

**Asked on the page:** do the plunges feel right, or some bigger; is it time to try this in the real game, in a test world of its own.
