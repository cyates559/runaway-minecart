# W2, reviewed by a second model (review-w2, from 2026-12-22)

On the user's word (DECISIONS 2026-12-22, "a second model reviews the pane's decisions"): `review-w2` (Opus 5.6) reads what `impl-w2-d` decides, forms its own view first, checks the claims and answers AGREE, CHANGE or WRONG. It builds nothing. The verdicts are a pane's advice; nothing here is a decision of the user's. Newest batch last.

| Item | About | Verdict |
|---|---|---|
| 1 | The user's words on rock and timber, as three rules of the caves | CHANGE |
| 2 | How supports hand over along a track | CHANGE |
| 3 | What "in a track's way" means | WRONG |
| 4 | Spirals that tighten as they go down | CHANGE |
| 5 | The flyover question for the user | CHANGE: not yet |
| 6 | Is the lattice the right skeleton | being worked on |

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

- So turning back gives more splits and two to three times the flyovers, and costs long links and links off their slope. Off the slope breaks requirement 30, so it cannot be switched on as it is; item 6 says how to get it cleanly.
- 0.3 and 0.5 cannot be told apart: about 12 and 16 flyovers were ridden.
- Why the goals fight: a ride passes 5.6 nodes a km and each node does one thing. A split every 270 m needs 3.7 of them; add a flyover and a few level crossings a km and nothing is left for plain nodes or long links. The way out is a node that does two things (item 6).
- If you must ask now, in plain words: "Where two tracks meet, they can join, so you get a choice, or one can pass over the other, so you see a track go by but get no choice. How often do you want the second kind: about once a minute and a half of riding, or about once every three minutes with a few more choices?" (at 20 m/s: 0.6 and 0.3 a km). I would recommend the first, once the network can give it without losing splits.

Could not check: how any of this looks (I drew nothing), more than one seed for the table in item 5, more than two for items 2 and 3.
