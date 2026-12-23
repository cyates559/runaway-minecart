# The world's requirements, as they stand (W rounds)

Compiled by `impl-w2-d` on 2026-12-21 at the user's request, from `notes/DECISIONS.md` (2026-12-18 to 2026-12-21), `notes/rounds/W.md` and `notes/rounds/W2.md`; **sorted by the user the same day** (their words: DECISIONS, "on the list of requirements"). The user has been through the numbered items and the four open points that mattered to the rethink (DECISIONS, "the last four open points"); **the list is exact as far as that pass goes**. Any part of the world may now be rethought against it (the user: *"I'll let you rethink any part of the world you want, you could even use as many panes as you want and think as long and deep as you want about it"*).

**Brought up to date 2026-12-23** with what the user said on 22 and 23 December (each marked with its date); the user has asked to go through the list again, so it is not exact until they have.

**The numbers are those of the first list** (commit 31f8df7), so that what was said about a number still points at it; they are no longer in order. Numbers from 37 are new.

Three kinds, in the user's sorting:

- **Requirement**: must hold.
- **Goal**: aimed for and measured; not pass or fail.
- **Suggestion**: a means the user offered to reach something else; free to change in the rethink.
- **Idea** (2026-12-23): a thought worth keeping, not to be chased for its own sake.

**How the user's remarks of 2026-12-23 were read.** The terminal showed this list's numbers as letters (1 as a, 2 as b, ... 26 as z, 27 as aa, ... 35 as ai), and the user answered by letter. Read by that key every remark fits its item (o is "no timber in any track's way", s "a line heads any way", v the switch shapes, w level crossings, x other lines shown on purpose, ac the busy world, ag the steep bank, ai the pieces, f the labyrinth, h the amount by region, m the least timber). Restated to the user in words the same day so that a misreading would show.

Marks: **(yours)** the user's words or choice; **(agreed)** proposed by a pane and accepted; **(working)** a pane's number nobody has judged.

## Requirements

1. **Any spot is known from the seed and the place alone**: rock or air, track, junction, support, blockage. In the user's words (2026-12-21): *"I could travel to a given spot in the game, and it wouldn't matter how I got there or if I teleported (this would be important for something like multiplayer in my mind, two players seeing the same thing without having to sync the world, just their position/speed)"*. (yours; the first goal of all. The pane's reading: the same on two machines, so nothing of the world may hang on the order things were built in or on one machine's arithmetic.)
2. **Infinite downward and sideways.** (yours)
3. **Ride down only**; the cart has no engine. **Lines begin all across the top of the world, without end; the player's cart always starts on the same one, for now.** (yours, corrected 2026-12-21)
5. **It runs smoothly on ordinary PCs.** 500,000 triangles in view; it is the only limit on spirals and on how many lines are in view. And no hitches while rock is built, the frame rate held: this is 36, "smoothness is guarded first" (2026-12-18), folded in here on the user's word. (yours; the number is the project's)
12. **The track is always held up**, by the supports of W1 within their reaches: gravel bed, ledge, trestle (floor to 16 m; plumb to 8 m, leaning above), beam bridge 13 m, strutted bridge 22 m, braced bridge 36 m, rock pier with spans of 22 m, bracket and shelves (wall to 6.5 m), stacked trestle (levels 4.5 to 6.5 m apart, three tracks at most as a preference). Nothing hung from the roof. No single timber over 12 m. (yours) **Changed 2026-12-21:** the trestle's 16 m may rise to 18 or 20 m if it improves the result; a short helix core is allowed where it keeps to the trestle's rules.
14. **Supports hand over to one another along a track**, grabbing whatever rock is there. (yours)
15. **No timber stands in any track's way.** (agreed; confirmed a requirement by the user 2026-12-23, who adds: *"we can always make more support types or adapt the supports in various ways to allow tracks to come closer together"*)
39. **Rock that carries a track goes on down below it, about as far as the tallest trestle is high** (16 m; 18 or 20 if the trestle is raised). (yours, 2026-12-23: *"rock must go a certain level below track if rock is being used as support, I would say a good number for that is roughly the same as the max trestle height"*. It is what the user means by "rock carries a track at one level only" of 2026-12-22: *"we can cut into (or add) rock to build train supports, but we can't do that repeatedly on multiple levels"*; rock is not a bridge.)
40. **No special rules for spirals and loops: they follow the same support rules as any track, and where those are not enough, more supports are thought up.** (yours, 2026-12-23: *"the supports getting creative just means we need to not make special rules for spirals, they should follow all the other support rules and if the other support rules aren't enough we can come up with more"*; and 2026-12-21: *"I don't want any special rules for the helix"*)
16. **Two looks**: through solid rock a mined drift (timber sets, lamps); through a hollow, natural rock with the track on the terrain. A short stretch of rock between two hollows is a **natural bore**, an untimbered cave at the track's grade (under 60 m, working). (yours)
19. **A line heads any way, turns by any amount, and may loop over itself.** In the user's words of 2026-12-23: *"the map should not be directional, it shouldn't have a "current" like a river. Spahgetti comes to mind."* (yours)
20. **Every line is functional**: lines split and merge; "I could have come from that way". (yours)
22. **Switch shapes: wye, turnout, three-way, and the switchback** (added 2026-12-23: *"also switchback"*; what a switchback is as a switch is asked); **a merge is the same shape ridden backwards.** (yours)
23. **Level crossings exist**; whether they are dangerous is for later. The user, 2026-12-23: a level crossing is like one more of the switch shapes, *"though the difference … is there's no choice"*. (yours)
27. **No line ends ahead of the player without a choice before it.** A blockage behind a junction is a freedom the layout may use, not something that must appear (the user: *"an extra flexibility allowed after some junctions"*; the split into a firm half and a free half is the pane's reading).
30. **Steepness comes from depth alone**, the log curve, in a band (plus or minus 1.5 degrees, working). **Inside a link the height may change freely** (drops, crests, short climbs) as long as the link as a whole follows its depth's slope and the cart keeps to its speed range. (yours; the width is working; the freedom inside a link is the user's *"yes"* of 2026-12-21)
31. **A design speed by depth**, so carts reach a merge at like speeds: alike, not equal (*"emphasis on "like""*). (yours)
32. **One formula for bank**: the balanced bank less a lean drawn per turn, which may be zero. Ridden limits at 20 m/s: a lean to 46 degrees is fine; a wrong-way tilt of 12 degrees is fine and 28 is too much, less on faster lines; bank to 64 degrees and turns to 8 m were fine. (yours)
34. **A switch is a point**: flat and gentle until the ties part (14 to 18 m), anywhere, in a turn too; read from its rails, no markers. (yours) **Allowed 2026-12-21, only if it helps and ridden on the test yard first:** the shared stretch, still one unbent plane, tilted a little as a whole (the pane's reading of *"slight rotation of that flat section"*).
35. **Pieces: straight, bend, grade, lead.** Hairpins, switchbacks, ovals and spirals are what the solver lays, not kinds of piece. The user wants to hear of any new idea for a piece. (yours) **The user, 2026-12-23: *"what is this requiring?"*** Nothing of the world: it records how track is described (one way, not a list of named pieces), decided in the first grill. To come off this list unless the user says otherwise.
37. **At least a quarter to a half of a ride's time is in the big hollows.** (yours, 2026-12-23: *"I think at least 1/4 to 1/2 of the time you should be in a big hollows (that can be a hard requirement)"*. It takes the place of 28.) **How big a hollow is, is not to be set by numbers of its own:** *"I don't want to pick parameters/requirements for that, I want all the other requirements to dictate the size of the hollows"* (the same day). As counted on the lattice: 2.5 % of a ride in a hollow made before the tracks (the first layer), 53 to 57 % in open space of any kind, nearly all of it made round the tracks. The user said this before being told the second figure plainly (*"I'm going off your description though"*); whether the requirement is about the hollows made first or about open hollows of any making is being talked through.

## Goals

- 21. **A choice of way about every 390 m is "probably fine"** (yours, 2026-12-23: *"Choice of track is probably fine at that number"*); it was a split about every 270 m. As many merges as splits.
- 24 and 29. **A busy world, in which other lines are shown on purpose**: across a hollow, over or under, alongside, through a window, at a level crossing; many lines in view, within the triangle budget. The busy layout (C) was the picture of it; calmer ones are acceptable. (yours. 24 was a requirement until 2026-12-23: *"x is more of a goal, because I can't personally quantify it. if you have a good way to quantify let me know"*; *"ac. goes with x, how do I quantify this?"*; and of the same day *"The world feeling busy isn't really a requirement so much as a goal, but it didn't seem like you chased that goal"*. A way to count it is owed to the user. 25, 26 and 38 serve it.)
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
- 6. **The hollows are continuous and labyrinth-like**, not rooms sprinkled about; they need not all connect, but should feel connected. (yours; a requirement until 2026-12-23: *"f is a suggestion"*)
- 13. **Where several supports fit, the least timber.** (yours; a requirement until 2026-12-23: *"m is also a suggestion we can drop from the hard requirements"*)
- 33. **A bank may be steeper than a slow cart can stand on.** (yours; a requirement until 2026-12-23: *"ag a suggestion"*)

## Ideas (the user's fourth kind, 2026-12-23: neither a requirement nor a suggestion; not to be chased for its own sake)

- 8. **The amount of hollow changes slowly by region.** (the user: *"h is an idea, not a requirement or suggestion... it's a distraction from the main requirements"*)
- 38. **Where two tracks would meet away from a junction, make a proper crossing, level or one over the other, rather than keep them apart.** (the user, the same day: first *"Tracks running through each other is perfectly fine if they make the appropriate crossing (level or otherwise)"*, then *"38 is an idea not really requirement, more an idea to increase busyness/spahgettiness, as opposed to culling areas that might cross"*. It serves the busy world.)

## Chosen on 22 and 23 December; the user has not said which kind

- Rock carrying a track at one level only, and the supports "getting creative" along a spiral (both 2026-12-22), are now requirements 39 and 40 in the user's words of 2026-12-23. Of the pictures of spirals and loops on the page the user says: *"You definitely got creative in the pictures im seeing on the site with the spirals/laps and I like that."*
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

**Whether requirement 37 is about the hollows made before the tracks or about open hollows of any making; what a switchback is as a switch; a way to count "busy" (owed by the pane); whether the world is built on the lattice (all 2026-12-23).** A slow stretch before a tight turn; the junction ideas (double crossover, a crossing with side routes, wider angles); whether a blockage is fixed for a seed or for a run; how the wrong-way tilt limit tightens with speed (and the Physical mode has ridden none of the curves); how near two turns of a spiral may pass in open air.

## Where things still pull against each other (the pane's reading)

- **Time in the big hollows against tracks laid without looking at them (2026-12-23).** The hollows as approved fill about a fortieth of the rock, so a track that is not laid for them is in one 2 to 3 % of the time. Layout C had 21 % as real track by putting its junctions in the hollows and steering for them; its tracks then ran through each other every 80 m of riding, because every line went to the same few places and none knew of another. A quarter to a half asks for one of two things: tracks laid to the hollows, with their meetings made into proper crossings (38); or big hollows made where the tracks are.

- **The track has to keep falling; a natural hollow does not.** The track falls 4 to 7 degrees (7 to 12 m in every 100 m) and may vary that only a little. The hollows as built are thin and wander up and down as they please, so real track crosses them rather than staying in them: 35 % of a ride in a hollow or bore against the goal of a little under half (W2.md, "small spaces; why real links are in rock"). The freedoms of 2026-12-21 take most of this away: a cave made round the track falls with it, and a taller cavern leaves the track room to fall inside it.
- **To know any spot without history, a link knows only its two ends.** So it cannot plan round what is far off, and its last stretch home runs blind (10 % in air). If the cave comes to the track that no longer costs air; but about 1 link in 8 still does not suit its slope band, and nothing yet keeps two links from running through each other.
- **Slope by depth fixes how long a link is**: the height it loses divided by the slope (20 m of height is about 200 m of track, however near the two nodes are). How often junctions come, how far apart nodes are and how much length a link must waste in turns are therefore one decision. Freedom in height inside a link (now allowed) gives variety; what loosens the length is a wider band, at the price of speeds at a merge less alike.
- **More to see costs triangles.** Open rock cost about seven times a tunnel's a metre in an earlier round (not re-run), and the busy layout knotted about 280,000 triangles of other track into view at one place in 100 (the sketch's third pass). The budget is a requirement and the busy layout a goal, so the network is thinned where it knots.
- **If the track makes its own cave, something has to come first.** Rock shaped by a track depends on that track, so the track cannot in turn depend on that same rock, or a spot would no longer be known from the seed and the place alone. The user chose the order: big hollows first, the track second, the caves grown round the tracks last. To watch: the caves should still feel as if they were there before the rails.
