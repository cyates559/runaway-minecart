# The world's requirements, as they stand (W rounds)

Compiled by `impl-w2-d` on 2026-12-21 at the user's request, from `notes/DECISIONS.md` (2026-12-18 to 2026-12-21), `notes/rounds/W.md` and `notes/rounds/W2.md`; **sorted by the user the same day** (their words: DECISIONS, "on the list of requirements"). The user has been through the numbered items and the four open points that mattered to the rethink (DECISIONS, "the last four open points"); **the list is exact as far as that pass goes**. Any part of the world may now be rethought against it (the user: *"I'll let you rethink any part of the world you want, you could even use as many panes as you want and think as long and deep as you want about it"*).

**Brought up to date 2026-12-23** with what the user said on 22 and 23 December (each marked with its date); the user has asked to go through the list again, so it is not exact until they have.

**The numbers are those of the first list** (commit 31f8df7), so that what was said about a number still points at it; they are no longer in order. Numbers from 37 are new.

Three kinds, in the user's sorting:

- **Requirement**: must hold.
- **Goal**: aimed for and measured; not pass or fail.
- **Suggestion**: a means the user offered to reach something else; free to change in the rethink.

Marks: **(yours)** the user's words or choice; **(agreed)** proposed by a pane and accepted; **(working)** a pane's number nobody has judged.

## Requirements

1. **Any spot is known from the seed and the place alone**: rock or air, track, junction, support, blockage. In the user's words (2026-12-21): *"I could travel to a given spot in the game, and it wouldn't matter how I got there or if I teleported (this would be important for something like multiplayer in my mind, two players seeing the same thing without having to sync the world, just their position/speed)"*. (yours; the first goal of all. The pane's reading: the same on two machines, so nothing of the world may hang on the order things were built in or on one machine's arithmetic.)
2. **Infinite downward and sideways.** (yours)
3. **Ride down only**; the cart has no engine. **Lines begin all across the top of the world, without end; the player's cart always starts on the same one, for now.** (yours, corrected 2026-12-21)
5. **It runs smoothly on ordinary PCs.** 500,000 triangles in view; it is the only limit on spirals and on how many lines are in view. And no hitches while rock is built, the frame rate held: this is 36, "smoothness is guarded first" (2026-12-18), folded in here on the user's word. (yours; the number is the project's)
6. **The hollows are continuous and labyrinth-like**, not rooms sprinkled about; they need not all connect, but should feel connected. (yours)
8. **The amount of hollow changes slowly by region.** A dial for it would be nice, not required. (yours)
12. **The track is always held up**, by the supports of W1 within their reaches: gravel bed, ledge, trestle (floor to 16 m; plumb to 8 m, leaning above), beam bridge 13 m, strutted bridge 22 m, braced bridge 36 m, rock pier with spans of 22 m, bracket and shelves (wall to 6.5 m), stacked trestle (levels 4.5 to 6.5 m apart, three tracks at most as a preference). Nothing hung from the roof. No single timber over 12 m. (yours) **Changed 2026-12-21:** the trestle's 16 m may rise to 18 or 20 m if it improves the result; a short helix core is allowed where it keeps to the trestle's rules.
13. **Where several supports fit, the least timber.** (yours)
14. **Supports hand over to one another along a track**, grabbing whatever rock is there. (yours)
15. **No timber stands in any track's way.** (agreed)
16. **Two looks**: through solid rock a mined drift (timber sets, lamps); through a hollow, natural rock with the track on the terrain. A short stretch of rock between two hollows is a **natural bore**, an untimbered cave at the track's grade (under 60 m, working). (yours)
19. **A line heads any way, turns by any amount, and may loop over itself.** (yours)
20. **Every line is functional**: lines split and merge; "I could have come from that way". (yours)
22. **Switch shapes: wye, turnout, three-way; a merge is the same shape ridden backwards.** (yours)
23. **Level crossings exist**; whether they are dangerous is for later. (yours)
24. **Other lines are shown on purpose**: across a hollow, over or under, alongside, through a window, at a level crossing. (yours)
27. **No line ends ahead of the player without a choice before it.** A blockage behind a junction is a freedom the layout may use, not something that must appear (the user: *"an extra flexibility allowed after some junctions"*; the split into a firm half and a free half is the pane's reading).
30. **Steepness comes from depth alone**, the log curve, in a band (plus or minus 1.5 degrees, working). **Inside a link the height may change freely** (drops, crests, short climbs) as long as the link as a whole follows its depth's slope and the cart keeps to its speed range. (yours; the width is working; the freedom inside a link is the user's *"yes"* of 2026-12-21)
31. **A design speed by depth**, so carts reach a merge at like speeds: alike, not equal (*"emphasis on "like""*). (yours)
32. **One formula for bank**: the balanced bank less a lean drawn per turn, which may be zero. Ridden limits at 20 m/s: a lean to 46 degrees is fine; a wrong-way tilt of 12 degrees is fine and 28 is too much, less on faster lines; bank to 64 degrees and turns to 8 m were fine. (yours)
33. **A bank may be steeper than a slow cart can stand on.** (yours)
34. **A switch is a point**: flat and gentle until the ties part (14 to 18 m), anywhere, in a turn too; read from its rails, no markers. (yours) **Allowed 2026-12-21, only if it helps and ridden on the test yard first:** the shared stretch, still one unbent plane, tilted a little as a whole (the pane's reading of *"slight rotation of that flat section"*).
35. **Pieces: straight, bend, grade, lead.** Hairpins, switchbacks, ovals and spirals are what the solver lays, not kinds of piece. The user wants to hear of any new idea for a piece. (yours)
37. **At least a quarter to a half of a ride's time is in the big hollows.** (yours, 2026-12-23: *"I think at least 1/4 to 1/2 of the time you should be in a big hollows (that can be a hard requirement)"*. It takes the place of 28. **Open: what counts as a big hollow.** On the lattice as counted: 2.5 % of a ride in a hollow of the first layer, 53 to 57 % out of a mined drift.)
38. **Where two tracks meet away from a junction they make a proper crossing, level or one over the other.** Tracks need not be kept apart. (yours, 2026-12-23: *"Tracks running through each other is perfectly fine if they make the appropriate crossing (level or otherwise)"*; it joins 23 and 24.)

## Goals

- 21. **A choice of way about every 390 m is "probably fine"** (yours, 2026-12-23: *"Choice of track is probably fine at that number"*); it was a split about every 270 m. As many merges as splits.
- 29. **A busy world.** The busy layout (C) was the picture of it; calmer ones are acceptable. (yours; 2026-12-23: *"The world feeling busy isn't really a requirement so much as a goal, but it didn't seem like you chased that goal"*)
- **Many lines in view**: other track is often in sight, within the triangle budget. (yours, named 2026-12-21: *"the goal of having many lines in view"*; 25 and 26 serve it)
- **Tracks travel naturally through small caves.** (yours, 2026-12-21: *"I would love for tracks to naturally travel through small caves"*)

## Suggestions (means; free to change)

- 17. **Nodes come from the seed and the place; a link depends on its two end nodes alone.** The pane's means to 1. It may be loosened: a link may also look at the links within a fixed distance of it, in a fixed order, so that links keep clear of each other, cross on purpose and come into view on purpose (the user: *"Yes"*, 2026-12-21).
- 28. **Replaced 2026-12-23 by requirement 37.** It was: how much of a ride is in a hollow or a natural bore is a choice to tune, no longer a goal (the user, 2026-12-21: *"more of a choice(we can tune) and less of a goal"*).
- 4. **The look stays** (flat-shaded, low-poly) unless a change is grilled: *"I can compromise on the look, but we'd have to grill through it."* Open sky is dropped (2026-12-20).
- 7. **One formula for cave, cavern and chasm** (today the ribbon), and **rarer big caverns at places the seed picks**.
- 9. **Tame hollows, leaning to a mix**: a track may pass through at any height without looking.
- 10. **Hollows sized to what the supports can hold** (a floor within 16 m, a wall within 6.5 m, a gap of 36 m at most). What is firm is 12: the track is always held up.
- 11. **Small caves are crossed and big hollows followed.** Big hollows need not be followed; for small caves see the goal above.
- 18. **Nodes in hollows on purpose; not every node a junction.** Raised again by the user 2026-12-23 as the means to a busy world: *"I'm also confused why we didn't deliberately put (some?) junctions inside hollows... this solves the problem of making hollows feel busy"*. The lattice does not do it (junctions in a hollow: about 2 in 100, by chance).
- 25. **Several lines meet in each big sited cavern**; the sited caverns themselves.
- 26. **Line starts below the top**, about one node in six: *"probably fine"*.

## Chosen on 22 and 23 December; the user has not said which kind

- **Rock carries a track at one level only; the next level is on timber.** *"we can cut into (or add) rock to build train supports, but we can't do that repeatedly on multiple levels, we have to switch to a different type of support"*; *"A track shouldn't lap itself on a rock shelf"*; rock is not a bridge, *"but they can and should be other supports that we cut, like ledges and half shelfs"*. (yours, 2026-12-22)
- **Along a spiral or a loop the supports "get creative"**, *"instead of everything just being cut into rock"*. (yours, 2026-12-22)
- **Tracks pass over and under each other**: a spiral round a shaft, a loop round a pit, a flyover in a room (*"yes to all 3"*); level crossings are *"not the only type of crossing I want to see"*. (yours, 2026-12-22)
- **A spiral or a loop wherever the network has room for one**: *"Every one there is room for"*. (yours, 2026-12-22)
- **A ride should not go "always forward or to the side".** (yours, 2026-12-22, a concern with the lattice. Counted: from junction to junction it does; 180 m on it heads the same way 47 % of the time, against 53 % in the game today.)
- **About half of a ride out of a mined drift**: *"About half, setting C"*. (yours, 2026-12-22. How this stands beside requirement 37 is open: it counted any cave grown round the track, not the big hollows.)
- **A spiral in both shapes**: each lap tighter than the one above where it goes round two and a half times at the most, every lap the same where it goes round more. (yours, 2026-12-23)
- **A hall too wide for one bridge is crossed on one long trestle.** (yours, 2026-12-23)

## Freedoms given on 2026-12-21 (may be used, need not be)

- **The rock may be shaped for the track near it**, still from the seed and the place: small caves *"mostly just made for tracks"*; a track that cuts *"its own ledges and shelves into the rock"*; a track that comes *"with rock piers"*. (The general statement is the pane's reading of the three; not yet confirmed.)
- **A cavern may be taller than a trestle.** The 16 m came from suggestion 9, not from the supports: a track right under the roof had to reach the floor. A track that keeps near the floor or a wall, or brings a pier, needs no such cap. (The pane's answer to the user's question; the cap uses only the trestle's and the bracket's reach, nothing else of the catalogue.)
- The trestle to 18 or 20 m; a helix core within the trestle's rules; the switch's plane tilted (see 12 and 34).

## The first thing to try (the user, 2026-12-21)

*"Bigger caves first, then tracks, and then expand the caves around the tracks ( maybe to purposefully put extra tracks in view.)... that's probably the first thing we should try."*

1. The big hollows, from the seed and the place, knowing nothing of the track.
2. The tracks, which may look at those hollows.
3. The rock near each track shaped for it: caves grown round the tracks, on purpose too so that other tracks come into view; ledges, shelves and piers where a track needs them.

## Still to decide, in their own rounds

**What counts as a big hollow (asked 2026-12-23); whether the world is built on the lattice (not decided 2026-12-23).** A slow stretch before a tight turn; the junction ideas (double crossover, a crossing with side routes, wider angles); whether a blockage is fixed for a seed or for a run; how the wrong-way tilt limit tightens with speed (and the Physical mode has ridden none of the curves); how near two turns of a spiral may pass in open air.

## Where things still pull against each other (the pane's reading)

- **Time in the big hollows against tracks laid without looking at them (2026-12-23).** The hollows as approved fill about a fortieth of the rock, so a track that is not laid for them is in one 2 to 3 % of the time. Layout C had 21 % as real track by putting its junctions in the hollows and steering for them; its tracks then ran through each other every 80 m of riding, because every line went to the same few places and none knew of another. A quarter to a half asks for one of two things: tracks laid to the hollows, with their meetings made into proper crossings (38); or big hollows made where the tracks are.

- **The track has to keep falling; a natural hollow does not.** The track falls 4 to 7 degrees (7 to 12 m in every 100 m) and may vary that only a little. The hollows as built are thin and wander up and down as they please, so real track crosses them rather than staying in them: 35 % of a ride in a hollow or bore against the goal of a little under half (W2.md, "small spaces; why real links are in rock"). The freedoms of 2026-12-21 take most of this away: a cave made round the track falls with it, and a taller cavern leaves the track room to fall inside it.
- **To know any spot without history, a link knows only its two ends.** So it cannot plan round what is far off, and its last stretch home runs blind (10 % in air). If the cave comes to the track that no longer costs air; but about 1 link in 8 still does not suit its slope band, and nothing yet keeps two links from running through each other.
- **Slope by depth fixes how long a link is**: the height it loses divided by the slope (20 m of height is about 200 m of track, however near the two nodes are). How often junctions come, how far apart nodes are and how much length a link must waste in turns are therefore one decision. Freedom in height inside a link (now allowed) gives variety; what loosens the length is a wider band, at the price of speeds at a merge less alike.
- **More to see costs triangles.** Open rock cost about seven times a tunnel's a metre in an earlier round (not re-run), and the busy layout knotted about 280,000 triangles of other track into view at one place in 100 (the sketch's third pass). The budget is a requirement and the busy layout a goal, so the network is thinned where it knots.
- **If the track makes its own cave, something has to come first.** Rock shaped by a track depends on that track, so the track cannot in turn depend on that same rock, or a spot would no longer be known from the seed and the place alone. The user chose the order: big hollows first, the track second, the caves grown round the tracks last. To watch: the caves should still feel as if they were there before the rails.
