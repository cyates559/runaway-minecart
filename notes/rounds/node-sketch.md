# `node-sketch`: throwaway pictures of a track system that calculates and does not guess

**Where it stands (2026-12-31 21:41):** briefed. Pane: Opus 5.6, high effort. A throwaway; the game is not touched.

## The user's words (2026-12-31)

*"what I'm trying to solve for is what I'd call [...] "brute forcing" [...] the brute forcing to me just feels like it's not the solution I want [...] part of it is the performance"*. *"if nothing changed about the existing world, but we removed the guesswork/brute forcing, then I would be very happy"*. *"I'd want to try to solve the guessing for the rocks."*

Their idea: *"the world is divided into uniform cubes, the faces of the cubes have door nodes, neighboring cubes share doors. Step 1 for figuring out what's in a cube (based on the seed): we start with a bunch of points, but only in two dimensions (we don't think about the height of each point yet). doors become points on the edge of the square cross section/top view.  Step 2 would be to randomly connect those points together in a graph such that each door point can go at least one another door point. this graph can be directed (since doors should also be directed).  Tracks crossing (level or not) would only happen at these points. (and maybe step 1 and 2 could get combined somehow to build an even more natural network?) [...] we'd have to have a formula for the vertical change in each line (from point to point) to go from 2D to 3D (and decide how tracks intersect, whether they go under or over each other at the original 2D points or whether they are level and whether they get to form a junction or a level crossing).. and then lastly generate the rock around the track.."*

Several layers per cube: theirs too (*"I was going to suggest several layers per cube next"*). Wish list to keep in mind: level crossings, better highways (tracks side by side), more plunges, more obstacles, jumps, fewer spirals. Said yes to: *"yes lets have an opus pane come up with some throwaways"*.

## What was proposed to them (a proposal, try it and say where it fails)

Points with a minimum spacing, triangulated, a random choice of the edges (so nothing crosses on the flat); height per point, every line running from the higher end to the lower, every point but an exit with a lower neighbour; the height over the distance makes a line gentle, a plunge or a jump; a point with two heights for over and under; rock calculated from the track (nothing underneath a track in a layer, so a support reaches the floor). **Open and the hard part:** supports through lower layers; smooth, bounded bends where lines leave a point; the track's real limits (`rounds/W-requirements.md`: it keeps falling).

## Ends in

A **private artifact** (they are on the MacBook and cannot open files): a few neighbouring cubes, first the flat drawing, then 3D they can turn and zoom, layer by layer, with a button for another seed. Rough rock only if it comes cheap. With it, in plain words and short: what is calculated without a single retry, where you had to guess or it broke, and what you would ask them next. Nothing retries: where your method fails, show it failing. Code under `notes/prototypes/node-sketch/`, not in the crates, nothing under `site/`. Report the link to the orchestrator.
