# `node-sketch`: throwaway pictures of a track system that calculates and does not guess

**Where it stands (2026-12-31 22:00):** the page is made and waits for the user: https://claude.ai/artifact/VyTwrDD7eSCpAtPJJWsBx9 (private to them). Code: `notes/prototypes/node-sketch/`. Pane: Opus 5.6, high effort. A throwaway; the game is not touched.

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