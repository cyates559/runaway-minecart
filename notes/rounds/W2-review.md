# W2, reviewed by a second model (review-w2, from 2026-12-22)

On the user's word (DECISIONS 2026-12-22, "a second model reviews the pane's decisions"): `review-w2` (Opus 5.6) reads what `impl-w2-d` decides, forms its own view first, checks the claims and answers AGREE, CHANGE or WRONG. It builds nothing. The verdicts are a pane's advice; nothing here is a decision of the user's. Newest batch last.

| Item | About | Verdict |
|---|---|---|
| 1 | The user's words on rock and timber, as three rules of the caves | CHANGE |
| 2 | How supports hand over along a track | CHANGE |
| 3 | What "in a track's way" means | WRONG |
| 4 | Spirals that tighten as they go down | CHANGE |
| 5 | The flyover question for the user | CHANGE: not yet |
| 6 | Is the lattice the right skeleton | AGREE: keep it, and push its nodes 45 m off the grid with `hold`. (First answer, to drop the grid: withdrawn, tested and wrong) |
| 7 | A junction lies on its cave's floor | AGREE until W2j, CHANGE as a rule of the world |
| 8 | What holds a track over a track, second build (`7d9f04a`) | AGREE on the cart's space, on one ledge for laps of one size and on the search next. CHANGE: rock hangs, and a spiral that tightens has rock under two levels |
| 9 | Three questions for the user on spirals and supports | CHANGE: redraw first, then one question |
| 10 | The side curve at a flyover (`98bfa1b`) | AGREE: built right, leave it off until W2p. Level crossings stay at 0.3 |
| 11 | Nodes pushed 45 m and held (9e8aeec; mends b446f77) | The mends: AGREE. Not ready all the same: two lines that share a junction cross 50 to 60 m from it (I missed it) |
| 12 | A landing of rock under a junction | CHANGE: only at the junctions that need one, 10 of 184. (My advice to carry it down to a cavern's floor everywhere: withdrawn) |
| 13 | 40 m of lead before a lap | NO; hairpins of two sizes: an oval 16.5 then 10 m, a switchback 18 then 8 m |
| 14 | Faults in the timber before the redraw | Measured, five of them |
| 15 | Laps of two hairpin sizes (580b559) | AGREE; near the top, measure "under" by the link's own fall |
| 16 | Finding 17 (8cc8ecb): the timber's faults mended, a pit for a lap that tightens | AGREE; half the laps get no pit, the bridge with struts is missing over deep hollows, a member is drawn without its timber |
| 17 | Held nodes mended (40ad4bc), then the own-side rule always on (4af0472) | AGREE on held nodes. CHANGE 4af0472 (my request): beside a long link the rule sends an ordinary link round a loop into it; see batch 5 |
| 18 | Finding 18 (2185773): landings only where needed, the draw by timber, struts back | CHANGE (first "AGREE by reading"): a junction over another track's cave got no landing. Mended by the standing, item 20 |
| 19 | Finding 19 (3b1d81b): a bridge seated back, "a trestle first" | CHANGE: a bridge from the search can end over air (on hand-made rock; none on 26 km of real links), blocking piled up where a trestle stands. Mended in c2f6b3b but for the half shelf offered alone |
| 20 | Finding 20 (d38df1e): the standing, a junction's rock under any other track's cave | AGREE; its depth from 70 m to two thirds of the way to the next junction below |
| 21 | The page of 23 December and its dialog | CHANGE, taken: three questions, not four; "bridge or trestle" two answers, not three; the network's rides set beside today's game |
| 22 | impl-w2-lattice's three mends for long links that ran through a neighbour | AGREE on the solver's line and on 3 m of slack; the narrower rule (my idea) has a fault, a softer one is clean |
| 23 | What was built on batch 5 (c2f6b3b, finding 21) | AGREE |
| 24 | Five rules for a track's own cave | Four AGREE; "no view between two lines on a steep pair" WRONG, it closed every view there is. Taken out (773d57c) |
| 25 | The page and the dialog again, read whole | CHANGE, taken: what a yes to the network gives up, two wrong numbers of mine, a picture of rock over rock |
| 26 | Links too gentle for their depth | AGREE: no cheap mend but `hold` |
| 27 | A line into a flyover beside the line out on its side (315896a) | AGREE; counted with my own tool |

## Batch 1, items 1 to 5. Verdicts: 1 CHANGE, 2 CHANGE, 3 WRONG (the space and the planned exemption), 4 CHANGE, 5 CHANGE (do not ask it yet).

How it was measured: a copy of your uncommitted choose.rs, grown.rs and supports.rs, taken about 12:40 while you were still editing, with a probe of mine; nothing of it is committed. "Real" means every link whose middle is in a box of 520 by 520 by 100 m at 570 m down, `lattice=1,swingdeep=150,llong=1,lfly=0.3`, seeds 1 and 2: 79 links, 17 km. If you have changed the code since, check the number again before you act on it.

### Item 1. The reading of the user's words: CHANGE

What I would do: the first lap on a cut ledge ("it reads well doing the first lap"), every lap under it further from the wall on another kind of support, the lowest on the floor; no rock under a track with air under the rock.

- R1 and R2: AGREE. One thing to look at: the test in R2 is a hard switch on the height of the nearest rail point (`o.rails < s.rails + q.over`), so where two lines draw apart in height the bank ends in one plane across the track. I read this in the code; I have not seen it drawn.
- R3 stacks the other way round from your own recorded reading. DECISIONS (2026-12-22, "rock carries one level") has: first lap on the ledge, the next tighter and 3 to 6.5 m off the wall, then trestles, the lowest on the floor, "to be confirmed with a drawing before anything is built". R3 builds the ledge at the lowest pass and timber above it, and no drawing has been confirmed.
- R3 lets rock carry two levels running. The wall leans back 0.22 m a metre, so one coil up (8 m) the rails have moved off it by about 1.2 m: a half shelf, which is cut rock again, right over the ledge. The user allows half shelves as a kind, "but we can't do that repeatedly on multiple levels". Let the wall step back at least 3 m between the lowest pass and the next, instead of sloping.
- "Get creative" is not met yet. Ten seeds of your 12 m spiral: 51 % of the track on the wall family, 14 % half shelf, 6 % ledge, 0 % trestle. In the first seed one run of brackets holds two coils (75 m each). No trestle can stand because each coil is exactly under the next. Only coils that are offset from each other give trestles room, so the user's "tighter" is worth more than a variant.
- Ask the user, with two drawings side by side: ledge at the top and timber below as the coils tighten, or ledge at the bottom and timber above as the wall leans back. Both may be wanted.

### Item 2. How supports hand over: CHANGE

What I would do: one search for the cheapest way along the whole open stretch, not windows. Positions every 4 m (a frame), every kind that stands between two of them, timber plus a fixed cost for each hand-over, the cheapest chain wins.

- Your newest version already mends three things I had against the first: the glued run is built and tested again, a span is tested against other tracks, ledges are found.
- Supports overlap: 13 times in 8.3 km (seed 1), 51 m in all. `whole` reads from `r0 - 6.0`, which reaches back into the open part before it, and `c.s0` then starts there (your spiral, seed 31: half shelves at 210.1 to 253.0 and 248.0 to 281.0).
- It changes support too often: 24 of 46 supports on seed 1's long links are under 12.5 m, 47 of 63 on its ordinary links. Your lap goes bracket, half shelf, bracket, half shelf, bracket, half shelf in 216 m. Nothing charges for a hand-over, and each is a joint W2j has to build.
- It is not the least timber (requirement 13) in a long opening. A bridge is only tried where the window has ground at both ends or where nothing reaches. In your own test the trestle over a 10 m floor takes 1,658 m of timber for 54 m of track, 31 a metre; W1.md puts a braced bridge at about 12. A search would find bridges between trestle towers. Whether the user wants that look over one long trestle is a question for them; "bridge or trestle over a short hollow" is still open.
- Track that nothing holds (requirement 12): 1.9 and 1.3 % on seed 1's long and ordinary links, 0.9 and 0.2 % on seed 2. On seed 1, 15 of the 16 stretches do get a support when `clear` is left out, so the cause is item 3.
- Every support is asked with a level frame at the height of the rails' middle, but the track there is banked. 67 of 109 supports reach into their own cart's box: 0.36 m deep at the middle where the track leans 20 to 40 degrees, 0.51 m over 40. That is about 0.65 m times the sine of the bank: the low end of the tie. Lower the timber by that much, or turn the track about its low rail.

### Item 3. "In a track's way": WRONG, both the space and the planned exemption

What I would do: test each beam, with its thickness, against the cart's own box turned with the track's real bank. `supports::clearance` does exactly this and W1's tests use it. `Link.samples` has the banked frames; `Strand::new` drops them, so keep the bank in the strand.

- The 2.0 m round does not hold the cart. The box's far low corner is 2.11 m from your line on level track, 2.40 at 25 degrees, 2.63 at 64. The beam's half thickness (about 0.15 m) is not counted either.
- It is too large elsewhere: it refuses timber that lies under a neighbouring track's ties.
- Measured three ways on the 79 links (supports with a beam in another cart's banked box; track unheld on seed 1 long, seed 1 ordinary, seed 2 long, seed 2 ordinary):

| | In another cart's box | Unheld, % |
|---|---|---|
| As built | 1 | 1.9, 1.3, 0.9, 0.2 |
| As built, joined lines let off within 35 m of the node (your plan, near enough) | 12 | 0.4, 0.0, 0.1, 0.0 |
| A level box of 1.25 m either side, from the ties' top to 2.8 m | 5 | 1.1, 0.4, 0.0, 0.0 |

- So the exemption buys its result by putting timber through the sister line's cart. Do not exempt joined lines, and do not exempt the support's own track either: that exemption is what hid the 67 of 109 in item 2.
- What is left unheld after the banked box is where two lines are too near for a support each and too far apart to share ties. That needs one wide support under both, which is a junction's design. Count those places and leave them to W2p/W2j.
- The camera is my reasoning, not measured: the eye sits 5.8 m back and 2.8 m over the rails (`camera.rs`, `chase_arm`), and in a 12 m turn about 2 m outside the track. Give the box 3.3 m of height, and more room on the outside of tight turns, or posts will pass through the view.

### Item 4. Spirals that tighten: CHANGE (worth building for the supports, not for the room)

What I would do: build it as a second kind of spiral, after the chooser is settled and after item 6, with a least radius of about 9.5 m.

- It does not need less room. Seed 4, 118 spirals of today's kind: how far they go from their nodes at the middle is 52, 51, 53 and 55 m for turns of 12, 13.5, 15 and 16.5 m. The way in and the way home set the room, not the turns. Take that reason out of the job.
- It is the only thing here that lets a trestle stand under a coil, and it is the user's own suggestion.
- 16.5 m down to 8 m at 3 to 3.5 m a turn is three coils. They fall about 26 m of the long link's 43, so the length fits.
- The third coil is 6 to 7 m from a plumb wall, at or past a bracket's 6.5 m, so it must be on a trestle or the floor.
- Coils 3 to 3.5 m apart count as "near" in `clear_of_itself`, which wants 5 m of height. A coil of 8 m falls 4.6 m at 100 m down and passes 5 m only below about 200 m; 9.5 m passes from about 50 m.
- Your well code does not know the shape yet. The same probe on 16.5, 13, 9.5 m with a plumb wall finds 3 wells instead of one and leaves 71 % of the track on the ground, which is shelf over shelf again.
- `Piece::Bend` has one radius. A compound bend is a change to the game's track code; say so in the job, or lay it as bends whose eases join.
- The ride: 8 m is 4.8 g at 350 m down and 5.9 g at 2 km. The user rode 8 m as one turn at 20 m/s in Kinematic mode, never as a full turn, and never in Physical.

### Item 5. The flyover question: CHANGE. Do not ask it yet

What I would do: use a share of 0.3 as a working number, show the user a flyover with its timber, and ask how often once the network is settled (item 6 bears on it directly).

- The numbers behind the question are not the best the lattice can do. The helper dropped the dial `back` (a line may turn back under the line it came by) for 1.5 % of links off their slope. It was never measured together with flyovers and fewer level crossings. Same tool, 12 rides of 3 km, seed 1, `swingdeep=150`:

| | Splits, merges a km | Flyovers a km | Level crossings a km | Long links a km | Off their slope |
|---|---|---|---|---|---|
| `llong=1,lfly=0.3` (today's middle choice) | 2.2, 3.3 | 0.32 | 0.3 | 0.64 | 0 % |
| the same, `lcross=0.1` | 2.6, 3.5 | 0.22 | 0.0 | 0.84 | 0 % |
| `lback=1,llong=1,lfly=0.3,lcross=0.1` | 2.5, 3.5 | 0.83 | 0.3 | 0.24 | 4.2 % |
| `lback=1,llong=1,lfly=0.2,lcross=0.05` | 2.8, 3.9 | 0.61 | 0.1 | 0.26 | 3.7 % |
| `lback=1`, no long links, no flyovers | 2.5, 3.6 | 0 | 0.9 | 0 | 1.5 % |
| none of these dials | 1.4, 3.1 | 0 | 0.2 | 0 | 0 % |
| `lback=1,lfly=0.3`, no long links | 1.4, 2.7 | 0.93 | 1.0 | 0 | 1.5 % |
| `lback=1,llong=1,lfly=0.3` | 1.9, 3.3 | 0.81 | 0.8 | 0.21 | 0.5 % |
| the same, `lfly=0.5` | 1.4, 2.7 | 1.34 | 0.9 | 0.22 | 0.5 % |
| `lback=1,llong=1,lfly=0.3,lsecond=1` | 1.7, 2.7 | 0.95 | 1.3 | 0.03 | 0 % |

- So turning back gives two to four times the flyovers, and costs long links and links off their slope. It gives more splits only while there are no long links (1.4 to 2.5 a km); with them it gives none (2.6 to 2.5 at `lcross=0.1`, 2.2 to 1.9 at 0.3). *(Corrected the same day: the first answer said "more splits" without that limit and left out the last five rows of the table.)* Off the slope breaks requirement 30, so it cannot be switched on as it is; item 6 says how to get it cleanly.
- 0.3 and 0.5 cannot be told apart: about 12 and 16 flyovers were ridden.
- Why the goals fight: a ride passes 5.6 nodes a km and each node does one thing. A split every 270 m needs 3.7 of them; add a flyover and a few level crossings a km and nothing is left for plain nodes or long links. The way out is a node that does two things (item 6).
- If you must ask now, in plain words: "Where two tracks meet, they can join, so you get a choice, or one can pass over the other, so you see a track go by but get no choice. How often do you want the second kind: about once a minute and a half of riding, or about once every three minutes with a few more choices?" (at 20 m/s: 0.6 and 0.3 a km). I would recommend the first, once the network can give it without losing splits.

Could not check: how any of this looks (I drew nothing), more than one seed for the table in item 5, more than two for items 2 and 3.

## Item 6, first answer: withdrawn the day it was sent (2026-12-22)

It said: keep the layers, drop the grid and the box per link, put the nodes anywhere in squares of 220 m, let each own the rock nearest to it and let a link pass from one node's rock to the next. That came from a model with straight ways and no real track, and the real link solver refutes it (below). Also withdrawn with it: a table of side curves worked out by hand, and the advice to tell the user that the four directions stay visible in a ride. The full text is in commit `847951e`.

## Item 6, second answer: AGREE with finding 13, keep the lattice. My first answer was WRONG

I tested the construction I had proposed (no grid, the rock shared out among the nodes) with your real link solver. It fails where your lattice holds. **You held "nodes far off the grid" because of that answer. Please take it up again once the side curve is done.**

**Why mine fails.** The lines at a switch share one heading, so a link that has to turn far at its two ends together comes out too long for its fall. On a grid most nodes have two ways down that turn little. With nodes anywhere, most have one or none:

| Nodes off the grid by up to | Nodes with two good ways down or more (seeds 1, 2) | Splits a km |
|---|---|---|
| 0 m | 80, 70 % | 3.8, 2.9 |
| 20 m | 73, 62 % | 3.3, 2.8 |
| 44 m | 47, 40 % | 2.2, 1.5 |
| 77 m | 17, 12 % | 0.4, 0.0 |

That is after I had repaired it as well as I could. As first sketched, 43 to 51 % of the links could not be laid at 77 m. Packing the nodes closer does not help: 0.7, 0.7, 0.6 and 0 splits a km in squares of 220, 185, 160 and 130 m (seed 1).

**What your lattice gives.** 60 rides of 3 km a seed, all between 540 and 960 m down, `long=1,fly=0.3,cross=0.1,swingdeep=150`:

| | Now (nodes pushed 10 m) | Pushed 45 m, `hold=1` | Pushed 45 m, `warp=90,warpscale=400`, no `hold` |
|---|---|---|---|
| Splits a km (seeds 1, 2, 3) | 2.8, 2.7, 3.0 | 2.9, 2.8, 3.0 | 1.4, 1.6, 1.8 |
| Long links a km | 0.66, 0.61, 0.59 | 0.68, 0.63, 0.60 | 0.01 (seed 1) |
| Flyovers a km | 0.19, 0.30, 0.25 | 0.19, 0.29, 0.24 | 0.25 (seed 1) |
| Links off their slope | 0 | 0 of 2,702 | 6.4 % (seed 1) |
| Links whose straight line runs within 5 degrees of one of the grid's four directions (11 % if there were no grid) | 83, 81 % (seeds 1, 2) | 54, 52 % (seeds 1, 3) | 24 % (seed 1) |

- **Take `hold` with a push of 45 m.** It costs nothing on a ride, leaves the ride's directions as they are, and hides the grid better. Two things come first, both named by impl-w2-lattice: measure the gap between links of different layers, now that the nodes of a layer no longer stand at one height, and write its test. It is also slower: 99 and 161 s against 27 and 31 s for the same number of rides, on a shared machine.
- **Do not bend it further.** `hold` with `warp=90,warpscale=400` (seed 1): 2.4 splits and 0.44 long links a km, 1.2 % of links off their slope.

**The user's first concern** (*"always forward or to the side"*). Where a ride heads one link (180 m) later:

| | Forward | To a side | Back | A ride's favourite quarter of the compass holds |
|---|---|---|---|---|
| Headings as first built (`swingdeep=1500`; seeds 1, 2) | 62, 62 % | 27, 28 % | 11, 10 % | 56, 62 % of it |
| Now (seeds 1, 2, 3) | 43, 48, 49 % | 45, 41, 40 % | 12, 11, 11 % | 37, 40, 40 % |
| No preference at all | 25 % | 50 % | 25 % | 25 % |

So the turning headings answer most of it, and a ride still turns back about half as often as chance would have it. I had written "tell the user plainly that the four directions stay visible in a ride". That was wrong: they show from above, in the lines between nodes, not in where a ride goes.

**A split every 270 m (goal 21, 3.7 a km) did not come together with long links and flyovers** in anything I tried: 2.7 to 3.3 a km. Only without both, with lines allowed to turn back, did it reach 3.4 and 3.8. No gain from a lattice a seventh smaller (2.2, hardly any long links left), nodes closer with links as long as now (2.3), or a second line asked of every node (2.9). This needs no new question: the user took 2.4 splits a km when they picked every spiral and lap there is room for.

**`back` trades one for the other.** At 0.5, flyovers rise to 0.53 and 0.59 a km, long links fall to 0.44 and 0.40, splits stay at 2.7 and 2.8. But 0.8 and 1.3 % of the links leave their slope (0.9 and 2.1 % with `hold`), all of them links that turn 90 degrees or more at their two ends together. I tried a limit on that turning; it removes a third to a half of the misses. Leave `back` at 0 until those links are mended.

**The side curve at a flyover.** The numbers are with impl-w2-lattice.
- Between two straight lines your solver lays it at every depth from 75 m out, if the stretches beside the crossing are 0.7 degrees steeper than the depth's own slope. My table by hand was too hopeful.
- Beside today's links as they lie it is clear of all other track at 4 flyovers in 10 at best, so the flyover's own links have to be laid for it. impl-w2-lattice is doing that.
- It gives back about half the splits that flyovers cost, not all, as I had written: whoever rides the upper line meets a merge. By reckoning that is 0.12 splits a km at today's number of flyovers. Build it for the look, not for goal 21.

**For the user, when you show the lattice again:** rides from above, as first built beside `nudge=45,hold=1`, and one question: "Do these rides still look as if they follow a grid?"

Not checked: how any of it looks (I drew nothing), other depths, caves grown round a held lattice.

## Item 7. A junction lies on its cave's floor (`GrowParams.node_floor`, 15 m): AGREE until W2j, CHANGE as a rule of the world

What I would do: let a junction stand on timber where the rock gives no floor; until the timber of a join is built, keep it on the ground.

- It helps a little and I found no harm. The first 18 m of every line at 114 junctions, with the rule and without (seeds 1, 2): on the ground 95, 97 % against 90, 96 %; held by nothing 1.3, 1.8 % against 2.9, 2.3 %.
- As a rule it goes against the user: *"forks are allowed inside halls"* (2026-12-17, DECISIONS), and requirement 34 has a switch "anywhere, in a turn too". Write it into W2j's job as a stand-in that goes when the timber of a join exists.
- It does not reach everywhere: at seven line ends on seed 1, all where a long link leaves, the node is still in the air. About two thirds of that track is in natural hollow.

## Recount on `154a70a` (batch 1, item 2)

- Supports overlap nowhere now: 8.3 and 8.5 km, seeds 1 and 2.
- Track that nothing holds: 1.5 and 0.5 % on the long links, 0.1 % on the others. Three of seed 1's four such stretches begin 13 or 14 m from a junction where a long link leaves it, with the floor 17 to 22 m below.
- The cart's box turned with the bank is not in that commit: 66 of 112 and 75 of 99 supports reach into their own cart's box.

# Batch 2 (2026-12-22): items 8, 9 and 10

How it was measured: a copy of `7d9f04a` with probes of mine, nothing of it committed. "Hand-made" means impl-w2-d's own drawings at its seed 33. "The long links" means the 26 long links with their middle in a box of 660 by 150 by 660 m, 500 to 650 m down, seeds 1 and 2 (9.4 km). Four readers of mine worked beside this, one of them reading the page as the user would, and a sceptic checked what that one found. impl-w2-d redrew its pictures with its new search while I was at it, so what is said of a picture is of the one drawn for `7d9f04a`.

## Item 9. The questions for the user: CHANGE, redraw first and then ask one

What I would do: the user gave the rule themselves on 22 December and was promised a drawing of our reading of it. Show a drawing that keeps the rule, ask which spiral they want, settle the rest without them.

**To mend before the user sees the page:**

1. **B (each lap tighter) has rock under two levels at once.** Where one pass lies over another in the shaft, both are on rock for 48 of 144 m; in A (one size) for 12 of 201 m. Cause: a ledge is laid under the whole last lap (`Well.lowest`). Where the track tightens there should be none. With `well_rise` at -100 (no ledge) and `well_off` 3: rock to 82 m, brackets to 165, beams over the way out to 177, brackets to 213, then the floor; 5 stretches, nothing unheld, never rock under both, 492 m of timber. That is the user's own picture: half the first lap on rock, then the track leaves the wall as it tightens.
2. **Rock hangs**, against the page's "no rock hangs over a track" and "rock never bridges open air".
   - A: the bank under the way in goes 40 m down through the shaft and every lap below bores through it, which leaves blocks 2.5 to 2.8 m thick over the lap below (at 102, 177 and 255 m).
   - The real spiral [-2,-26,4]: from 93 to 99 m the lap runs on a block 1.8 m thick at its thinnest, 8 m of air under it, open on both sides.
   - The long links: 23 of 26 have track on a slab under 6 m thick with air under it; nine of those slabs are bars open on both sides (117 m).
3. **The long beams across the shaft are corner shelves in the wrong place.** The seed alone picks them. DECISIONS: "along a wall with a roof close above", and "within a family the rock's detail decides where it can". In A their struts are 28 to 30 m long: 276 of 863 m of timber for 24 m of track. With a roof required within 7 m of the rails A takes 651 m and the shaft is open.
4. The page contradicts itself (rock "at one level only", then top and bottom both rock), says B's middle laps are on timber (not as drawn), that B tightens to 10 m (it is 8.2), shows a half shelf under the caption "on the rock ledge", and tells the user that 22 changes of support are too many, which is theirs to say.
5. The pictures are dark, and A and B are not shown from the same places.

**The questions:** 1, the rule: do not ask; four of its five parts are the user's own words, and the choice of drawing confirms the fifth. Rock at the rim and at the foot is fine as long as a lap on timber lies between. 2, the spiral's shape: ask this one, without the timber totals (3.5 laps against 2.5, and B's was low because rock carried two thirds of it). 3, a shaft whose foot opens into a cavern: do not ask; they settled it on 20 December (*"A spiral can meet a cavern if it can be supported essentially by the existing support system"*, *"I don't want any special rules for the helix"*). The wording I would send is in impl-w2-d's tell file. The hand-over search need not come before the page, but the three spirals need redrawing anyway; then show the real one before and after, and let the user say how often a support should change.

## Item 8. What was built on batch 1

- **Laps of one size: impl-w2-d is right and my item 1 was wrong.** A first lap on a ledge puts rock over every lap below it, so only the last can be on rock.
- **The cart's space: AGREE.** Recount on batch 1's 79 links (17 km): no support in another track's cart space, 1 of 161 grazes its own (141 of 211 before), none overlap. Stringers and blocking counted too: 0 of 5,407 beams.
- **Held by nothing:** 0.9 and 0.0 % (seed 1, long and ordinary links), 0.6 and 0.0 % (seed 2). On the long links it is five stretches, all on laps and a switchback, each from 13 or 14 m to 28 to 41 m after the junction. The floor is 18 to 22 m down there (a trestle reaches 16), no wall is near, and the sister line's cart is in the truss's way. My idea, not tried: where a long link leaves a junction, let the cave's floor fall no deeper than 16 m under it until the two lines are 40 m from the node.
- **The game's camera** (5.8 m back, 2.8 m over the rails) comes within 0.3 m of the track's own support in one place on the 26 long links: inside a truss, 11 of its 23 m, where the track leans 36 degrees.

**A remedy for the hanging rock (my idea, tried in my copy; `ROOF=7` beside it):**

| On the long links, seeds 1 and 2 together | As built | 1. A bank is kept only where it stands on rock all the way down | 1, and 2. a thin roof left between two caves under a track is cut away where it is a bar | 1, and 2. cut away where it is open on any side |
|---|---|---|---|---|
| Bars, open on both sides | 9, 117 m | 4, 51 m | 1, 18 m | 0 |
| Slabs under 6 m, open on one side | 39, 360 m | 34, 288 m | 32, 282 m | 0 |
| Held by nothing (batch 1's links) | 0.9, 0.0, 0.6, 0.0 % | not counted | the same | the same |

- A loses all its hanging blocks by the first half alone.
- **It needs the search.** With the windows of `7d9f04a`, 45 m of the page's real spiral then goes unheld (25 to 70 m): the bank that seated the truss is gone, and the windows step over a bracket that stands at 52 to 57 m. That leaves gaps of 27 and 13 m, both within a truss's reach. Not run with the search.
- Worth a test of its own: no rock with air under it right over or under a track in a shaft. Today's spiral test looks at one point.

## Item 10. The side curve at a flyover (`98bfa1b`): AGREE, leave it off until W2p

What I would do: the user's own junction ideas, "the crossing with side routes" among them, are W2p's (DECISIONS). So keep what is built, show it to them there, and spend no more on it now.

- Its two tests pass here (11 s). I did not run the probe or its rides again.
- **Keep level crossings at 0.3.** The user: *"I like level crossings"*. Going to 0.1 leaves one in 10 km, and I measure less for it than impl-w2-lattice did: 2.6 and 2.6 splits a km at 0.3 against 2.8 and 2.7 at 0.1 (seeds 1 and 2, 60 rides of 3.1 km each), not 2.4 against 2.8.
- **Correction to item 6:** all my ride counts there were at level crossings 0.1. At the default of 0.3 the network gives a split about every 385 m, not every 350.
- **Tried and ruled out: the curve the other way round**, off the upper line and down onto the lower. The two links it cuts would mostly fit (at 570 m down, -9 to +25 % more track than their straight line, against +25 to +69 % today). But the curve has 5.5 m more to lose. Kept 6 m clear of both lines, with at most one bow before the way home, it held at none of 36 settings 570 and 1,200 m down, and at 1 of 18 at 300 m.
- If more flyovers should have one: draw the flyovers from the nodes where a curve holds, instead of trying harder at those drawn. Not tested, and it proves more nodes.
- For W3: by impl-w2-lattice's numbers a proof takes 0.1 to 0.6 s on one thread, so in the game it has to run well ahead of the player and off the main thread.

# Batch 3 (2026-12-22): items 11 to 14

Measured in my own copies: 9e8aeec with impl-w2-d's working files of 17:13 (the landing in), `lattice=1,swingdeep=150,llong=1,lfly=0.15`, every link in a box 660 m wide and 150 m deep round 575 m down (20 to 23 km a seed). My usage limit ran out here, so four code readers were stopped unfinished (the one search, the rock rules, the user's words, the lattice code), and nothing was drawn.

## Item 12, the landing: AGREE as a stand-in, with three changes

- **It does its job.** Held by nothing, landing off and on: seed 1 84 m and 0, seed 2 190 m and 92. Seeds 3, 4, 5 with it on: 111, 0, 120 m.
- **CHANGE 1, its edge hangs over a track that runs beside it.** Of 2,136 m of track right under a landing (five seeds), 243 m have no rock at all on one side of their cut and 723 m under 3 m: a shelf of rock over the lower track, which is "how is all this rock holding up all the track". My idea: where a lower track runs along under the edge, end the landing short of its cut, or carry it 3 m past it.
- **CHANGE 2, thin rock over a cave.** 2.1 % of the places under landings on seed 1 and 1.1 % on seed 2 have under 6 m of rock with a cave's air under it. Same rule as your thin roofs.
- **CHANGE 3, natural caverns. (Partly withdrawn: a landing down to the floor at every junction cuts caverns in two, and "cut a roof only where something can hold the track afterwards" goes against "rock is no bridge". See "Batch 3, the rest".)** All five stretches longer than 10 m that are still unheld (48 to 92 m; seeds 2, 3, 5) cross or graze a cavern of the first layer, its floor 19 to 44 m down and no wall in reach. Neither the landing nor a lead can mend them, and seed 1 has none, so your table does not show them. The user: "we can cut into (or add) rock", "the track could also come with rock piers"; and for hollows deeper than 20 m, "bridges, brackets and piers". So: piers of added rock from the cavern's floor with trusses between, and at a junction the landing itself down to that floor. On seed 3 part of it looks like the thin-roof rule taking away the only rock in reach (not tested with that rule off): cut a roof only where something can hold the track afterwards.

## Item 13, the lead: NO. Hairpins of two sizes instead (the helper's own half measure, taken further)

- 40 m of lead does not fit, as the helper worked out. But the lap needs no lead if it tightens: **first hairpin 16.5 m, second 10 m** (`long_link`, the two `bend(r, 0.5)`). The lower leg then runs 13 m inside the upper one and the junction stands on the pit's rim, not over it. It is the user's sentence, "the turn could get tighter and find supports on the wall", with pieces the solver has.
- **Tried with the real solver:** all 218 long links near the start of seed 1 still lay clean, 120 of them laps (98 today).
- **Held by nothing, landing OFF, every long link asked to be a lap:** seed 1 289 m to 0; seed 2 413 to 170, and what is left there is ordinary links, none over its own pit.
- **Its cost is in your layer:** `laps` takes a later pass within 5 m (`LAP_NEAR`), so 12 of 15 such laps lost their pit. With that at 14 m, and 14 for the 6.5 in `Well::of`, every one has a pit and no junction over its own pit is unheld, but 3 of 26 are unheld for 56 to 64 m in mid lap: the pit has to be fitted to a lap that tightens, as you did for the funnel.
- **Order for the helper:** the two mends of item 11; the two hairpins; then junction styles. The landing stays for junctions over another cave.

## Item 11, nodes pushed 45 m and held (9e8aeec): AGREE to keep it; two small mends before it is switched on (and a third fault, found later: "Batch 3, the rest")

- It holds on fresh seeds: 5 to 8 at 600 m, 0 of 4,834 links off their slope, layers 27 to 31 m apart.
- **With flyovers on (0.3), 14 of 11,069 links are too gentle**, each with one flyover at an end: `Lattice::margin` leaves out the 2.75 m by which a flyover's lines pass over and under its node. Counted, 0 of 6,418 where 10 missed.
- **4 links in about 15,000 leave their box by 30 to 35 m** (seed 1, [-1,-9,7] to [0,-10,6]): `link_by` tries other ways round only for a link that is too steep. Letting it try them for one outside its box mends all four. None came within 22 m of a track it does not join.
- **Near the top the layers are nearer:** 15.5 m at the least at 100 to 200 m down (seed 5), not 29. Finding 13 asks for 15. The test runs one seed at 580 m; as written it fails on seed 5 at 100 m and on seeds 5 and 6 at 200 m. Run it at three depths, with flyovers.
- For W3: `Lattice::pass` draws from the cell without the seed, so every world asks for its flyovers at the same places.

## Item 14, faults in the timber, before the redraw

Measured in Rust on the same tree (line numbers move, so by function):

- **Stringers come up through the ties on banked bends** (`Grown::timber`): 100 of 108 on A, 82 of 82 on B, up to 0.17 m over the ties' underside; 905 of 1,712 on real long links, 5 of 1,854 on ordinary ones. Your tool draws the ties higher than the game does, so the pictures hide it. Shorter bays on bends.
- **A rail over a drop that is read as ground:** the lap at 74 to 76 m (15 m deep) and 177 to 182 m (4 m), B at 26 to 28 m (6 m). On real long links the rock is more than 1 m under a rail's bed on 288 of 5,883 m.
- **A straight beam bridge on a bend:** on B at 168 to 176 m the rails are up to 0.47 m beside the beams over half its length.
- **The timber shelf is refused on banked track by a test that is too strict** (`Grown::in_way_of` compares along the cart's axes only). Do not mend that alone: with an exact test it returns (0 to 499 m on seed 1's long links) and the timber doubles, 10.1 to 20.1 km. It needs its weight in the draw first (requirement 13).
- **One truss banked 63 degrees** (seed 1) has its caps in the camera's way for 5 m. A level truss on a steep bank should not be offered.
- No rock stands in the leaning cart's space on seed 1 (0.03 m to spare at the least).

## Not checked

The one search itself; the two machines (requirement 1 already asks for it, so W3 is late enough); how a landing looks. Before the user sees the page, look at one junction over its own pit yourself. The dialog as you word it is fine.

# Batch 3, the rest (2026-12-22, evening): items 11 to 13 again, 15 and 16

The four stopped code readers were run again, each followed by a sceptic; what they found was then measured in Rust, and what is here held up. Measured on 8cc8ecb unless said; seeds 1 / 2 / 3, about 575 m down.

## Item 12 again, the landing: CHANGE. Only where it is needed

Every line that touches a junction in a box 660 m wide and 150 m deep (27 to 34 km a seed), laps of two sizes with their pits:

| | No landing | At every junction (as built) | Only where needed |
|---|---|---|---|
| Nothing holds | 64 / 211 / 214 m | 48 / 100 / 149 m | 64 / 147 / 149 m |
| Natural hollows filled with rock | 0 | 7.4 / 4.7 / 7.1 % | 0.0 / 0.7 / 2.0 % |
| Of the track, on timber | 22.3 / 14.2 / 22.5 % | 16.6 / 9.9 / 17.1 % | 22.1 / 13.6 / 21.9 % |

- Needed: where, with no landing, a stretch nothing holds lies within 60 m. 1 of 69, 5 of 52, 4 of 63 junctions (15 of 184 with laps of one size).
- Most others stand on their own cave's floor. Their block goes on down through the roof of the cavern below: under [-2,-34,-2] on seed 1 it cuts a cavern in two, 54 m under the junction. The user chose junctions inside the big caverns (20 December), "forks are allowed inside halls" (17 December).
- At a lap's own pit it also puts the upper track behind a blank wall of rock, seen from the pit. A lap that tightens can still need one: [0,-26,2] on seed 1 has nothing under it from 11 to 27 m.
- Do: `held` with no landings, then landings at the junctions that need one. Not measured: how two lines' supports stand beside each other there until W2j.

## Item 11 again, nodes pushed and held: the mends are right, a third fault is not mended

- b446f77, both mends: AGREE, measured.
- **Two ordinary lines that share a junction cross each other 50 to 60 m from it** (within 5 m from above and in height): held, 80 of 2,740 pairs on two seeds and two depths, 73 of them within 2 m; today's nodes, none of 1,390. About one in 4 to 5 km near the top. `tracks_in` skips pairs that share a node, so no test sees it. A checker's mend, tried in Python only: between 30 and 62 m from a shared node a link keeps to its own side of the node's heading.
- **It does not hide the grid.** Half the junctions move under 11 m; 29 % of the track lies within 10 degrees of the grid's directions with and without. My idea, each junction's heading turned by up to 35 degrees: 23 %, and 20 % on rides (27 today). From above the brick pattern is weaker, not gone, and rides look nearly alike. After the mend, not before.
- Far down: 5 of 3,410 links too gentle at 5 km (`link_by` keeps the widest bend, not the nearest miss), and long links that hit the other line at their junction (2 of 112 at 5 km).

## Item 15, laps of two hairpin sizes (580b559): AGREE

- 16.5 and 10 m is right for ovals. For switchbacks it was not: 24 of 25 still passed under a line into their junction; with 18 and 8 m 1 of 22. Built so.
- `LAP_UNDER`, 35 m, is about a long link's whole fall near the top (34 to 39 m), so its own foot spoils the choice: laps under a line in, 25 of 86 on seed 1 by the 35 m, 16 by 0.8 of the fall.

## Item 16, finding 17 (8cc8ecb): AGREE, with these

The 24 tests of `grown::` and `choose::` pass in my checkout. The timber's mends (chords and shims, a rail over a drop, how straight a bridge must be, the camera's way): read, no fault found.

- **Half the laps that tighten get no pit:** 33 of 65 have one. 24 of the others fail `far <= 34.0` in `Well::tightened`, 5 `slot`, 3 `inner`.
- **The timber shelf (474 m of timber for 20 m of track): draw a member with odds of one over its own timber, together with the exact clearance test.** Timber a km, seeds 1 / 2: 1,278 / 912 m as built, 1,085 / 908 so; track on a timber shelf 298 / 70 and 87 / 61 m. A cap on a member's timber drops the timber shelf from the world; the exact test alone gives 1,827 / 1,292 m.
- **WRONG: the braced bridge has lost the struts the user chose** (DECISIONS:964, 1002) over hollows 26 to 34 m across that are too deep for a trestle: `span_for` gives only the plain one. Build the one with struts where it is clear, reckoned at the plain one's timber.
- Thin roofs (measured on f2bfd42, the rule is the same): a flyover's upper line can lie on a slab 0.75 m thick (1 of 10), because 15 m are spared at every link's end; and the cut takes 160 to 228 m of sound rock a seed, because it is widened to its neighbours.
- The draw hangs on the last bits of a length (`to_bits`): links longer by 1 in 10^13 change 22 of 74 supports; keyed to a whole metre, 2 of 73.
- Requirement 16 (a natural bore through under 60 m of rock) is not built: 2.0 short mined drifts a km.
- Bridge or trestle: over 18 to 34 m with the floor 6 to 14 m under, a bridge stands whichever way `bridge_over` is set. The switch matters only past 39 m, so a pair of pictures of the real spiral does not show the case left open.
- The website says "minecart.exe --seed 18 is the same track for everyone"; the one test of it runs on Windows only. To be run once on zeus.

**Checked and dropped:** bridges' ends in the air (29 of 29 seats beside rock have rock under both beams); a higher price for leaving the draw; beam bridges over niches.

**The page and the dialog** (sent before it went to the user): the third picture of the rides is a setting that was ruled out; spirals and laps in one question; a hollow of 30 m and a hall of 60 m for "bridge or trestle".

# Batch 4 (2026-12-22, night): items 17 and 18. Cut short by the usage limit

## Item 17, two lines of one junction (40ad4bc, 4af0472): AGREE

"Touch" is under 2.5 m apart from above and under 3.3 m in height, wherever not both lines are within `junction_at` of their node.

- **WRONG until 4af0472, in the lattice as it stood: two lines out of a flyover ran through each other, 20 to 200 m down.** `fly=0.3`: 5 of 263, 5 of 148, 1 of 126, 1 of 110 pairs on seeds 1, 3, 4, 6, none on 2 and 5; `fly=0.15`: 2 of 137 and 3 of 148 on seeds 1 and 3. The upper line starts 2.75 m higher, goes a long way round to lose it and comes back 24 to 45 m from the node. My "none of 1,390" had flyovers off and left out the first 36 m of each line.
- The own-side rule cures it without `hold`: none on seeds 1, 3, 4, 6 (tried before 4af0472, the same rule). 4af0472 itself, run since: 890 pairs near the top, none near.
- With `hold`: no two ordinary lines out of one node or into one touch (seeds 1, 3, 4, 6, 8 down to 660 m; 5, 7, 1 at 1.3, 3 and 5 km). A line in and a line out of one flyover come within 4.1 and 5.0 m (seeds 1, 3), no nearer.
- **A long link and the ordinary line into its foot: 2 of 1,150 touch on today's lattice** (seeds 1 to 4, 20 m to 5 km down; both 1.3 to 2.0 km down, 1.3 and 1.7 m from above), 0 of 926 with `hold`; one more with `hold` on seed 7 at 3 km. So "3.7 m at the least" does not hold. The cause and the mend: batch 5, item 22.
- **The heading count in `probe_held` took in a line from each link's end to the world's origin** (`points(DVec3::ZERO)`). Without it: track within 10 degrees of x or z 28.3 % today, 23.1 % turned (seed 1); in the 30 m next to a junction 45 to 47 % and 30 %.
- **Turned headings change the map, not where a ride goes.** (Corrected in batch 5: the turning from one junction to the next does change.) 180 m on, a ride heads the same way, to a side, back: 50, 40, 11 % today, 47, 42, 11 held, 46, 43, 11 turned (impl-w2-lattice, four seeds). The user's words were "always forward or to the side". The idea was mine and I put it too high in the order; it is built, off, and needs no more work until the user has seen the maps.
- The wider berth (13 m) for a lap: not needed now that a landing stands only where a junction needs one.

## Item 18, finding 18 (2185773): AGREE by reading (wrong: CHANGE, see batch 5)

Each change does what its note says and the two new tests cover the faults I had reported. **Not measured:** `wants_landing` asks a junction's own lines only, where I had read the whole field, so a junction whose ground another track's cave takes away may be missed; how two lines' supports stand beside each other; the count under the new rules.

## On nobody's list

- **The three-way switch.** Requirement 22, the user's: "Switch shapes: wye, turnout, three-way"; "there are three ways in the current game..." (DECISIONS:1113). The lattice sends out two lines at most, and round W2p's list (W.md) does not name it. Put it there and say on the page that it is missing.
- **The network itself is in no planned dialog.** They have said neither yes nor no (DECISIONS:1288-1292). When the maps are ready, ask whether the world's tracks should be built on this network, and say both things: over a 3 km ride it heads to every point of the compass; from one stretch to the next it goes on forward or to a side nine times in ten.
- By a checker's reading, not checked by me: lines shown across a hollow or through a window (two of the user's five ways, DECISIONS:1105) are not in the network either.

## Stopped by the limit

(Their results were read later and are in batch 5.) Four checks were stopped unfinished: the own-side rule, the long link's mend, the turn's design, what the long ways round are like to ride. Their files are in `target/review-h2-side`, `-long`, `-turn`, `-ride` of this worktree (not tracked).

# Batch 5 (2026-12-23, night): items 19 to 22, and what batch 4 left open

## Item 20, the standing (d38df1e, finding 20): AGREE, but not so deep

500 m boxes, `lfly=0.15`. "Open": share in the air of the points 4.5 to 10 m beside the first 40 m of a junction's lines, 1.5 to 7 m up. "In sight": pairs of a junction's lines that see each other 24 m out.

| | No standing, no landing | 70 m deep, as built | 28 m |
|---|---|---|---|
| Held by nothing, 500 to 650 m down, seeds 1 / 2 / 3 | 90 / 72 / 250 m | 48 / 0 / 90 | 48 / 0 / 90, the same stretches |
| Held by nothing, 50 to 200 m down, seeds 1 / 2 | 510 / 462 m | 58 / 61 | 63 / 61 |
| Open, deep | 22.6 / 15.5 / 31.4 % | 18.2 / 13.4 / 26.5 | 20.7 / 15.2 / 29.5 |
| Open, near the top | 41.6 / 37.6 % | 28.9 / 26.3 | 35.8 / 32.1 |
| In sight, deep (of 594) | 401 | 378 | 394 |
| In sight, near the top (of 498) | 354 | 266 | 327 |
| Timber near the top, m a km | 2,613 / 1,942 | 1,675 / 1,243 | 2,038 / 1,499 |

- **Its depth: two thirds of the way to the next junction in the column** (24 m near the top, 28 m at 600 m), not 70 and not 40. 224 of 244 junctions have another right under them, 36 m under near the top and 42 m at 600 m, and a 70 m standing walls up that one's rooms. The user asked to see other lines and allowed forks inside halls.
- A lower track's tunnel through a standing: agreed, a pillar with a bore through it, no second shelf. `STAND_MOST` 4: enough.
- **What 70 m does, in one cut:** seed 2, [2,-8,0], across its line to [1,-9,1] 12 m out. The room of the junction below, 25 m wide and 20 m high without a standing and with one of 28 m, is solid rock with two bores in it. Of 34 open junctions near the top (seeds 1, 2) 8 and 6 lose more than half of their open space, at 28 m 3 and 1.
- **28 m leaves no more rock hanging than no standing at all**, but for 2 % in one box: edges in the open of rock with air over and under it, within 40 m of a junction, 4,160 / 3,876 m near the top and 1,082 / 1,272 / 2,708 deep without; 3,160 / 3,178 and 862 / 1,300 / 2,382 at 28 m. 20 m is too little: there the block itself hangs.
- **It is worth more than the count of "held by nothing" says.** A bridge that stops at a junction is called held whatever is under that end. Without the standing 58 line ends near the top (569 m of bridge, seeds 1 and 2) stop at 23 junctions with no rock within 6 m, and at 22 of them no other line stands on anything. With it none; at 28 m one, 11 m, beside a line that stands.
- **Thin rock under a track** (every metre of the five boxes, 72.6 km): 135 m lie on a plate under 6 m thick that ends in open air 2 to 17 m to a side; 84 m without a standing, 141 m at 28 m. The clearest: seed 2, [2,-8,0], both lines 12 to 18 m out, 1.2 m of rock over 13 m of a natural cavern. `thin_roof` looks 4.5 m to each side and calls the plate sound; mend, not tried: 12 m. (Wrong twice the same night, both corrected: "2 m of rock at 4 junctions near the top", whose lines stand on timber, then "none".)
- What stays unheld deep down is 41 to 133 m out from a junction, none at one.

## Item 19, finding 19 (3b1d81b): CHANGE

Measured by a helper on hand-made and random rock, gone over by a sceptic, then counted by me on real track.

- **New, a fault still in d38df1e: stacks of blocking where a trestle stands.** Where the ground lies under one side of the rails only, `families_of` offers the half shelf and nothing else (`choose.rs:411`); where that cannot stand the search bridges the bay. Seed 1, [-1,-29,-1] to [-1,-31,-1], 121 to 125 m: a 4 m bridge on 278 m of timber, where a trestle stands clear on 19. Mend, tried on 77 km: offer the trestle there only where no half shelf stands. 18 places change, no half shelf is lost, 1.6 % less timber, 14 m less unheld. Offered always, 384 m of half shelves turn into trestles. The page's spiral is the same either way.
- **A bridge from the search can end over air.** Seating a bridge back is in `choose::chosen` only; the bridges of `along` (`choose.rs:949`, 819, 1116) never ask for rock under an end. On hand-made rock whose bank steps back beside the ties, all 12 straight trusses of 26 m and more end over air on one side. **On 26 km of real links none** (15 ends on the ground), so it is not urgent. A mend must keep a bridge where no seat is found within 3 m, or track goes unheld.
- **`trestlefirst`** lets a bridge over the whole gap stand where only some bays are too deep for a trestle, which the rule as offered allows and its own text does not. Made stricter bay by bay it must touch only a whole-gap choice that is a bridge, or rock piers and wall supports go too.
- Holds: the draw by timber (6.5 m of timber a metre of wall, 12.2 with even odds), struts on the long bridge, the clearance test, no gap and no overlap on 174 km and on 77 km of real links.
- **Heavy members: no fault.** The 12 m beam bridge at 323 m of timber on the real spiral stands on cribs up to 5 m high; no trestle stands there. A bent of that height takes about a third; worth having in W2j, a crib to 2 m and a bent above.

## Item 21, the page and the dialog: three questions

- **Spirals and laps** (each turn tighter, the same, both): ask it. Both shafts are about 33 m across, so B does not need more room, as the page said.
- **Bridge or trestle: two answers, not three.** On real track (d38df1e, five boxes, 70.2 km) "a trestle wherever one can stand" is today's world but for 8 places:

| | Least timber, as built | A trestle wherever one can stand | Bridges between towers (`bridgeover`) |
|---|---|---|---|
| Places that differ | | 8 (146 m) | 74 (917 m) |
| On trestles / on bridges | 1,866 / 1,041 m | 2,012 / 895 | 1,253 / 1,618 |
| Trestles longer than 24 m | 21 | 22 | 9 |
| Timber a km | 1,138 m | 1,148 | 981 |

  Recommend "as built": the user cut the braced bridge at 36 m so that halls get trestles, and "bridges between towers" undoes that. The 30 m hollow of the page's picture hardly occurs.
- **How often tracks cross one over the other:** do not ask. The share goes to 0.3, as many flyovers as level crossings, 0.1 split a km less; how often is right is for riding.
- **The network:** ask it, and answer their worry first. Counted alike (48 rides of 3 km each; the network at `fly=0.3`, seeds 1 and 2; held and turned, seed 1):

| Further on, the same way / to a side / back, % | Today's game | The network | Held and turned | Any way at all |
|---|---|---|---|---|
| 60 m | 87 / 13 / 0 | 50 / 41 / 8 | 50 / 39 / 11 | 25 / 50 / 25 |
| 180 m | 53 / 44 / 3 | 47 / 41 / 11 | 40 / 45 / 14 | |
| 500 m | 30 / 51 / 18 | 28 / 50 / 22 | 27 / 49 / 25 | |
| 1,000 m | 24 / 53 / 23 | 26 / 50 / 24 | 25 / 51 / 24 | |
| Turned a km | 430 degrees | about 1,050 | about 1,150 | |

(The last column is one world, seed 1, which gives 45 / 42 / 13 as it stands: moving and turning takes 4 or 5 points off, not 7. Corrected in batch 6.)

They read the map right: from one junction to the next a ride goes on the same way (about 6 in 10) or a quarter turn to one side, never back (0 of 3,175). But a ride is no more one-way than in the game they know, and half a kilometre on it heads any way. It turns more than twice as much, which no page said.

- **Correction to batch 4:** with headings turned, the change of heading from one junction to the next is a multiple of 45 degrees half the time (chance 44 %), where it is 99.8 % today. So they do change the ride from junction to junction, not where it goes.

## Item 22, a long link through the line at its foot: found and mended

- **Cause** (`link.rs`, the solver): a step can make the straight's length negative; it is laid as 0.01 m, the search stops and the way counts as none. The clear way was there and was not found. **Mend:** `x.y = x.y.max(0.02);` after the clamp of `x.z`. Of 3,832 ways found before, none is lost or changed. Of 7 long links in 3,596 that touched a neighbour, 2 stay.
- **Seed 2, [-7,-65,1] to [-7,-67,1]: the own-side rule's own doing** (always on since 4af0472, at my request). The ordinary link beside the spiral went round a loop to keep its side, into the spiral. Two more by impl-w2-lattice (seeds 4 and 3).
- **My first cure, the rule only between two ordinary links, has a fault too:** seed 4, [-3,-65,5] to [-4,-66,6] then runs through the spiral into the same node.
- **The softer rule:** beside a long link the rule is asked of the plain link and the bows; only if none keeps it, it is dropped at that end. No loop for its sake.
- **Seed 5, [-1,-209,5] to [-1,-211,5]** has no clear way in its room; up to 3 m out of it (9 m stay to any other track): AGREE.
- **The three together: landed as 44bef2f.** 72 boxes at `fly=0.3` (today's lattice seeds 1 to 8, held seeds 1 to 4; 5 to 200, 500 to 660, 1,300, 1,900, 2,900 and 4,900 m down), every two lines of one node, leaving out only where both are within `junction_at`: 74,297 pairs, 17,796 of them with a long link. Carts touch on none. Three come within 5 m, all a line into a flyover beside the line out on its side near the top (one of them on today's lattice). Counted with my version of the softer rule; impl-w2-lattice's code lays the same 4,408 links in eight of the boxes to the last bit, and main has that code.
- **Left, and older than these mends:** ordinary links too gentle for their depth, 33 of 34,142, by up to 0.9 degrees; 21 of them in one box (seed 3, 4,900 to 5,000 m down, 21 of 392), which has 154 long links where the other seeds have 40 to 86. No long link of 4,621. impl-w2-lattice takes them next.

# Batch 6 (2026-12-23, night): items 23 to 27, the last check before the user is asked

## Item 23, what was built on batch 5 (c2f6b3b, finding 21): AGREE, read in the code

- A bridge from the search is seated on rock at an end that lies on the ground, kept (and dearer) where no seat is found; `trestle_first` drops the braced bridge only; the standing goes two thirds of the way to the next junction below; a bridge with an end on nothing is counted as unheld (`Grown::loose`).
- Left for after the dialog: the half shelf offered alone, `thin_roof` at 12 m.

## Item 24, five new rules for the caves, two of them not shown to me first: four AGREE, one WRONG and taken out

- **Rule 3, no view between two lines on a steep pair: it closed every view there is.** 50 to 200 m down, seeds 1 / 2 (500 m boxes): 19 to 0 and 9 to 0. Of 4,731 pairs of lines within 40 m, 4,728 are steeper than 1 in 1: one line passes over another, it hardly ever passes beside it. Another line in sight 41.8 to 29.5 % and 43.3 to 31.8 %. The user asked for other lines shown on purpose. It had been made for one stretch of 16 m. Out since 773d57c, before the counts for the page.
- **Rules 1, 2, 4, 5** (a floor or a wall in reach of a track's own cave): they cost next to nothing. Own cave's floor more than 12 m under the rails 1.3 / 0.1 % with none of them, 0.8 / 0.1 with rule 4, 1.1 / 0.0 with rule 5; a drop of more than 12 m beside the rails 8.6 / 6.0 %, 8.4 / 6.0, 8.5 / 5.9. The drops a rider sees come from the hollows, the shafts and the views.
- **My idea for the views, not built: set the shaft to one side.** Both ends of the chamber moved the same way along the upper track's level side by its radius less 3 m, towards the lower track, or to the inside of the bend where that lies right under. The upper track then keeps a wall 3 m from its rails. Seeds 1 / 2 near the top:

| | Views | Nothing holds | Bridges with a loose end | Timber, m a km |
|---|---|---|---|---|
| With rule 3 | 0 / 0 | 62 / 31 m | 32 / 0 m | 1,545 / 1,283 |
| Without it, as on main | 19 / 9 | 63 / 31 m | 74 / 0 m | 1,729 / 1,442 |
| The shaft set to one side | 19 / 9 | 63 / 31 m | 32 / 0 m | 1,713 / 1,392 |

- **Why views stop about 500 m down, and what follows (my idea):** a line passes over another two layers up, 36 m near the top, 42 at 600 m, 48 at 5 km, and `view` is 40 m. So in a box 500 to 650 m down only 340 pairs of lines lie within 40 m and 2,486 within 45, about as many as near the top within 40. With `view` 50 m and the shaft set to one side, against 40 m as built, seeds 1 / 2:

| 500 to 650 m down | `view` 40 m | 50 m, the shaft to one side |
|---|---|---|
| Views in a 500 m box | 0 / 0 | 17 / 12 |
| Another line in sight | 22 / 10 % of places | 44 / 28 |
| Out of a mined drift | 41 / 24 % | 62 / 44 |
| Nothing holds | 16 / 0 m | 32 / 0 (104 / 0 with the shaft where it is now) |
| Timber, m a km | 920 / 760 | 1,195 / 927 |

  So: `view` two layers and 5 m more at every depth, the shaft to one side first, and then the draw (3 in 100) down until a ride is at the half the user set.

## Item 25, the page and the dialog: CHANGE, taken

Three helpers read the page against its pictures, the notes and the code; a fourth tried to refute them. What bore on the questions:

- **Spirals:** "it asks more lean with every lap" was not so (both are banked to leave the same). What grows in the spiral that tightens is the press into the cart. By the game's own speed model a cart slows down on both: A 3.2 times its weight at the top and 2.4 at the bottom, B 2.4 and 3.4. (My first figure for B, 5.0, was for a cart held at 20 m/s.) A was drawn with three and a half laps and B with two and a half, and the page did not say it. One pair of pictures was not the same view, on my own advice.
- **A yes to the network takes the place of layout C**, which the user picked themselves: fewer lines in view, junctions no longer inside the hollows, a choice about every 400 m where the game today has one every 270. The page did not say so; it does now. (I first gave C "a choice every 290 m". That is its paper sketch; laid as real track it had 1.8 to 2.8 splits a km in four counts, one every 360 to 550 m. So against C a yes gives up no choices. Found by the fourth helper.)
- **"The same way 180 m on: 40 % with the junctions moved and turned, 47 as it stands" was my number and oversold it.** The 40 is one world, which gives 45 as it stands; over four worlds (impl-w2-lattice) 46 and 50. "It never comes straight back" holds between two ordinary stretches; a spiral or a lap turns a ride right round about 1 time in 4.
- **Bridge or trestle:** the recommendation (long trestles) goes against the user's own rule of least timber, and that the cut to 36 m was *for* trestles is the pane's reading. Both are said now. Bridges between towers were never offered on 20 December; they are the pane's own idea.
- **The counts began 350 m down** (`examples/grown.rs`, `roam.rs`), so nothing in them was from the first 3.7 km of a ride. Added: a run from the top (`--top`).
- **Rock over rock in the real spiral** (seed 1, [-2,-26,4]): 16 m of its first lap, 93 to 109 m, lie on a rock shelf right over the last lap where it leaves through its tunnel, which is what the user ruled out. Cause: `Grown::well_low` takes the ledge from the lowest *lap*, and the way out still runs under that lap's start. Mend, tried: take the way out's height for the ledge where it passes within `cut + foot` from above. The first lap then hangs on brackets to 102 m, and the 7 m of rock left lie 4.5 m beside the way out. **Withdrawn once counted:** on two boxes 500 to 650 m down (seeds 1 / 2) it takes rock over rock from 237 to 213 m and from 135 to 129 m, for 921 to 979 and 760 to 974 m of timber a km. What the count shows as built: 17 of 21 spirals and loops have some, 372 m of 7.6 km (5 %), all but 9 m of it with the lower pass in its own tunnel, so no shelf hangs over a shelf in an open shaft there.

## Item 26, links too gentle for their depth (impl-w2-lattice): AGREE, no cheap mend

29 of 22,847 ordinary links as the lattice stands (21 of them in one place 4.9 km down), 4 of 11,295 with the nodes held; no link too steep. The cure is `hold`. What it still had against it, a line into a flyover beside the line out on its side, is mended: item 27.

## For after the dialog: rock piers, where nothing else holds (not built; the user's suggestion of 21 December)

- Tried in a copy: no added rock at junctions at all, and a pier of rock under what is left unheld. In three boxes 500 to 650 m down nothing is unheld; near the top 509 / 446 m become 0 / 14 m.
- Not ready to build. The columns end 72 m under the rails whatever is there, not on the first floor; 4 of 25 stand over a lower pass, 3 of them over the line's own lap, which the user ruled out; timber near the top is 2,383 / 1,695 m a km against 1,527 / 1,185 with a junction's kept rock. So: keep the standing, and a pier only as the last resort, down to the first floor, never over a pass of its own line.
- `World::lands` asks a junction's own lines alone and missed one: seed 1, [6,-28,-6], 8 to 10 m of rock over 30 m of cave. The smallest mend: ask the field with every track near.
- Timber was blocked by another line at 17 of 24 such stretches. The real cure is timber made for two lines (W2j).

## Item 27, a line into a flyover beside the line out on its side (315896a): AGREE

At a node whose two lines run straight through, a line out keeps 2.5 m ahead of the node and a line in as far behind it, 32 to 62 m from it. impl-w2-lattice counted 8,939 pairs with the nodes moved and as many moved and turned: carts touch on none. My trial rule had made one pair of lines out touch; this one asks all four lines of the node. Counted with my own tool, 5 to 200 m down, every kind of pair of lines of one node: moved 11,463 pairs (seeds 1, 4, 9, 16, 20), moved and turned 11,447, as the lattice stands 4,418 (seeds 1, 4). Carts touch on none; one pair in each of the first two comes within 5.2 m. No link off its slope.

## Item 28, the finished page and the dialog, read once more (04:02): the numbers right, one MUST

- **Every row of the new tables was reckoned again** from impl-w2-d's nine count files (three worlds from the top, three from 350 m down, three with bridges between towers): right. Trifles: 7 bends over a deep shaft, not 8 (18 places in all).
- **MUST: the table of what a yes gives up left out the largest thing.** Of a ride, in the hollows of the first layer the user approved: layout C as sketched 36 % (W2.md:339), as real track 21 % (W2.md:612), the new network 2.5 % (1.9 to 3.5 in six counts), in the big caverns 0.4 %. What else is open (47 to 54 %) is caves grown round the tracks. The share became a dial on 21 December, so no rule is broken, but it belongs in the table and in question 3. Sent at 04:02; whether it was taken I have not seen.
- **Bridge or trestle:** the recommendation (long trestles) stands on the user's own words of 20 December ("in response to that consequence lets cut off the braced bridge before 44m"; the consequence was a bridge and not a trestle). The pane's reading is only that it holds in halls wider than one bridge.
- **1.1 % of a ride held by nothing in one world** is no reason to hold the question on the network: agreed.
- **The other half of that row (sent 04:18): the approved hollows are lost, big spaces are not.** Rail points of four boxes 500 m wide (59 km of track; free space from 2 m over the rails): a cave grown round the track is 22 m wide and 14 to 15 m tall at the median near the top, 20 / 32 m and 13 / 19 m at 500 to 650 m down (seeds 1 / 2); of all track 41 / 38 % near the top and 23 / 18 % deeper lies in a space 18 m or more wide or tall. An open stretch lasts 106 to 111 m at the median (finding 22); a stay in a hollow in layout C's sketch lasted 27 m (W2.md:340).
- **The lattice's own dial `seek`** (a junction's push goes to the best of so many spots, by the hollow there), with `nudge=45,hold=1`, 2 seeds, 24 rides of 3 km: junctions in a hollow 2 % at random, 7 % with 24 tries, 9 % with 60; of a ride in a hollow 3.0, 4.2, 4.5 %; splits, merges and flyovers the same, and no slower. So it does not win C's share back: hollows fill a fortieth of the rock, and `hold` leaves a junction little ground. In ten boxes (21,629 pairs) no link off its slope, but at one level crossing (seed 9, [-3,-11,-5]) the two lines out cross again 42 m on, with and without turned headings: `Keep` is left out where a line's other node lies on the wrong side. Not ready to be switched on.

## Item 29, a wall that supports stand on sometimes hangs (found on the page's picture `spiral_2_in`)

- `well_shell` keeps 4 m of a shaft's wall against other caves, but only as high as the shaft. Where a deeper cave lies behind it and under it, a curtain of rock is left with the brackets on it. On the page's real spiral 18 of 105 m; in four boxes (seeds 1, 2, near the top and 500 to 650 m down) 270 of 8,470 m of track on a wall's supports, 3 %, half of it in shafts. (My first count said 42 m on the spiral: the probe had taken the open side of a half shelf for its wall.)
- **Tried and wrong:** a support asks that its wall stands. 60 m of that spiral are then held by nothing.
- **Tried and right:** the kept wall gets a foot. Under the shaft's floor it goes on down 24 m, half a metre thicker for every metre. The spiral: none hangs, timber 1,647 to 1,276 m, nothing unheld. The four boxes: hanging in shafts 135 to 69 m, elsewhere 135 to 129; timber 1,729 / 1,442 / 921 / 760 to 1,663 / 1,446 / 917 / 701 m a km; held by nothing the same; open rock round a junction near the top 39.4 / 34.4 to 38.4 / 33.1 %. For after the dialog.
