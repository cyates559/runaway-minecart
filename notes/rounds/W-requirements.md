# The world's requirements, as they stand (W rounds)

Compiled by `impl-w2-d` on 2026-12-21 at the user's request, from `notes/DECISIONS.md` (2026-12-19 to 2026-12-21), `notes/rounds/W.md` and `notes/rounds/W2.md`. The user is to cull and add; **until they have, this is a reading of the decisions, not a decision**. After that, any part of the world may be rethought against it (the user: *"I'll let you rethink any part of the world you want"*).

Marks: **(yours)** the user's own words or choice; **(agreed)** proposed by a pane and accepted; **(working)** a pane's number nobody has judged.

## A. The world

1. **Any spot is known from the seed and the place alone**: rock or air, track, junction, support, blockage. Teleport or travel there and it is the same. (yours; the first goal)
2. **Infinite downward and sideways.** (yours)
3. **Ride down only**; the cart has no engine. One fixed start per seed for now. (yours)
4. **The look stays**: flat-shaded, low-poly. Open sky is dropped. (yours)
5. **It runs on ordinary PCs.** The budget is 500,000 triangles in view; it is the only limit on spirals and on how many lines are in view. (yours; the number is the project's)

## B. The hollows

6. **Continuous and labyrinth-like**, not rooms sprinkled about; they need not all connect, but should feel connected. (yours)
7. **One formula for cave, cavern and chasm** (today the ribbon), plus **rarer big irregular caverns at places the seed picks**. (yours)
8. **The amount of hollow changes slowly by region** (few, some, many; the average near "some"). A dial for it would be nice, not required. (yours)
9. **Tame, leaning to a mix**: track both cuts across hollows on timber and winds along floors and walls. (yours)
10. **Hollows are sized to what the supports can hold**: wherever a track runs, a floor within 16 m below, or a wall within 6.5 m, or a gap of at most 36 m. Where no support fits, no track goes. (yours)
11. **Small noise caves are crossed and looked into, big hollows are followed**; small caves keep their own slope. (yours)

## C. The supports

12. **The track is always held up.** The catalogue and reaches of W1: gravel bed, ledge, trestle (floor to 16 m; plumb to 8 m, leaning above), beam bridge 13 m, strutted bridge 22 m, braced bridge 36 m, rock pier with spans of 22 m, bracket and shelves (wall to 6.5 m), stacked trestle (levels 4.5 to 6.5 m apart, three tracks at most as a preference). Nothing hung from the roof; no helix core. No single timber over 12 m. (yours)
13. **Where several fit, the least timber.** (yours)
14. **Supports hand over to one another along a track**, grabbing whatever rock is there. (yours)
15. **No timber stands in any track's way.** (agreed)
16. **Two looks**: through solid rock a mined drift (timber sets, lamps); through a hollow, natural rock with the track on the terrain. A short stretch of rock between two hollows is a **natural bore**, an untimbered cave at the track's grade (under 60 m, working). (yours)

## D. The network

17. **Nodes come from the seed and the place; a link depends on its two end nodes alone.** (agreed; it is what makes 1 true)
18. **Nodes are put in hollows on purpose**; only some are junctions (others: a crossing, a turn). (yours)
19. **A line heads any way, turns by any amount, and may loop over itself.** (yours)
20. **Every line is functional**: lines split and merge; "I could have come from that way". (yours)
21. **A split about every 270 m of ride, and as many merges as splits.** (yours)
22. **Switch shapes: wye, turnout, three-way; a merge is the same shape ridden backwards.** (yours)
23. **Level crossings exist**; whether they are dangerous is for later. (yours)
24. **Other lines are shown on purpose**: across a hollow, over or under, alongside, through a window, at a level crossing. (yours)
25. **Several lines meet in each big sited cavern.** (yours)
26. **Line starts are welcome**, about one node in six. (yours)
27. **A blockage is something placed on a line, always in front of one way out of a junction**; no line ends ahead of the player without a choice before it. (yours)
28. **A little under half of a ride is in a hollow or a natural bore.** If seeking cannot reach it: longer stays first, then more air, the cost shown. (yours)
29. **Aim for the busy layout (C)**; calmer ones are acceptable. (yours)

## E. The track's feel

30. **Steepness comes from depth alone**, the log curve, in a band (plus or minus 1.5 degrees, working). (yours; the width is working)
31. **A design speed by depth**, so carts reach a merge at like speeds. (yours)
32. **One formula for bank**: the balanced bank less a lean drawn per turn, which may be zero. Ridden limits at 20 m/s: a lean to 46 degrees is fine; a wrong-way tilt of 12 degrees is fine and 28 is too much, less on faster lines; bank to 64 degrees and turns to 8 m were fine. (yours)
33. **A bank may be steeper than a slow cart can stand on.** (yours)
34. **A switch is a point**: flat and gentle until the ties part (14 to 18 m), anywhere, in a turn too; read from its rails, no markers. (yours)
35. **Pieces: straight, bend, grade, lead.** Hairpins, switchbacks, ovals and spirals are what the solver lays, not kinds of piece. A spiral is held by ordinary supports. (yours)
36. **Smoothness is guarded first.** (yours, 2026-12-18)

## F. Not decided

- A slow stretch before a tight turn; the junction ideas (double crossover, a crossing with side routes, wider angles); height that changes freely inside a link (drops, crests, short climbs). All parked for W2p.
- Whether a blockage is fixed for a seed or for a run.
- Bridge or trestle over a short hollow (to be shown both ways on the maps).
- How far the wrong-way tilt limit tightens with speed; the Physical mode has not ridden any of the curves.
- How near two turns of a spiral may pass in open air.

## G. Where the requirements pull against each other (the pane's reading)

- **28 against 10, 30 and 12.** The track falls 4 to 7 degrees and cannot change that; the tame hollows are thin (16 m floor to roof, 12 m wall to wall) and do not fall with it. Real track is in a hollow 35 % of a ride against the target of a little under half (W2.md, "small spaces; why real links are in rock").
- **17 against 28.** A link that depends on its two ends alone must come home; the run home is blind and 10 % in air.
- **21 against 30.** A link's length is the height it loses divided by the grade, so how often junctions come is tied to how far apart in height the nodes are.
- **29 against 5.** The busy layout puts knots of track in view (about 280,000 triangles one place in 100 in the sketch).
- **30 leaves no freedom in height**, which is what made every link suit its nodes when it was tried as a stand-in (a band of 3 degrees: no link missed).
