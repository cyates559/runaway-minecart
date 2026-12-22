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
