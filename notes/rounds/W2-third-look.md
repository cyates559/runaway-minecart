# W2, third look (`impl-w2-e`, Opus 5.6, from 2026-12-23)

The job is `W2-handoff.md`: ideas of the pane's own for how the world is generated, the user grilled first. **Nothing is built, on paper or in the game.** What is below was counted with throwaway programs outside the repo, to know what is true before asking.

## What was counted before the grill (2026-12-23)

**The yardstick: near enough to share a hall.** Another line that is not yours and does not join yours, within 35 m to the side and 16 m up or down (a trestle's height). Real pieces, 300 to 600 m down unless it says otherwise, one seed.

| | Track in a 100 m cube | Of the track, with such a line near | Nearest such line, median |
|---|---|---|---|
| The lattice as counted on the page (`lattice=1, swingdeep=150, llong=1, lfly=0.3`) | 367 m | 0 % | 41 m |
| The same, junctions pushed 45 m and turned | 378 m | 0 % | 42 m |
| Lines by the game's own planner, each laid alone, thrown at random | 281 m | 50 to 52 % | 29 m |
| Lines in three passes, each pass keeping clear of the lines before it | 229 to 300 m | 42 to 58 % | 27 to 33 m |

So growing the caves alone cannot give what the user asked for: on the lattice there is no stranger to grow towards. The track rules have to loosen as well. That answers both halves of the user's question of 2026-12-23.

- **Thrown at random, lines run through each other** 1.4 times a km (281 m in a cube), 2.5 times (421 m).
- **Letting both lines rise and dip to clear each other does not mend it:** 9 % of the clashes left after 16 rounds at best, on slopes no cart can ride.
- **Laying them in three passes does:** no run-through left. 1 to 2 % of the lines found no way; 20 to 31 % were thrown away because two of one pass ran into each other.
- **A new line can leave an old one and merge into another lower down** from 95 to 98 % of the places tried and from 95 % of the old lines' loose ends (`link::solve`, 12 targets at most, on its depth's slope, clear of every old line, once parted staying parted). It is about 370 m long. Not counted: such new lines running into each other.
- **Chance meetings alone give too few junctions:** one every 1 to 2 km. They have to be made on purpose.
- **The game's planner lays 2 km of one line in 12 ms** with jumps, crests, drops and spirals in it, and turns about 520 degrees a km (the lattice about 1,050).
- **Rock costs about 14 triangles a square metre of wall:** a hall of 80 x 24 x 50 m about 114,000, of 120 x 32 x 70 m about 234,000, against 500,000 for everything in view.

Not counted: the halls themselves, the supports in them, what is in view.

The page: `screenshots/w2e/index.html` (in the pane's own folder, not tracked): how one cavern was made, the ride films, the lanes, the plunges, the user's three minutes.

## The grill (2026-12-23)

The user's ride and answers are in `notes/DECISIONS.md`, the last entries, in their words. In short:

- A crazy mine, half roller coaster; crews; every line works, however odd its route; the same mix of places at every depth, only harder, the spaghetti thicker further down; other carts later, that can hit you.
- **The films:** the vibe, the mystery, the spaghetti and the busyness of the generated test mine are right (its look is not); the side-by-side hallway is right, its obstacles were only for testing: the final ones get a look of our own and more variation; plunges of 32, 45 and 60 degrees are all fine.
- **Depth sets the average predicted speed, with some error**, no longer the steepness.
- **First ride, if it is built:** the lanes and the plunges on the test yard.
- **Build it? Not yet:** they asked first how it was done. **Nobody has said "build".**

**What "some error" could be** (worked out with the game's speed model, not ridden; the pane's proposal, not decided): the average over any minute within 10 percent of the usual speed at that depth. One plunge raises its minute by 4 to 11 percent from 250 m down on; near the top a 60 degree one by 13 to 14. Two of 45 degrees within 300 m raise it by 10 to 17.

## The design as it stands (the pane's, not decided): places with crews

The generator behind the films is the ride-first designer's (*dug-out knots*); the crews, the lanes, the plunges and the changes at the end are added to it. A copy of it filmed one cavern being made, step by step: the page, part 1.

1. **Places.** The rock is divided into irregular blocks about 220 m across and 85 m tall (the height follows the depth), each the ground nearest to a centre drawn from the seed.
2. **Doors.** Two neighbours work out the doors between them from their centres alone, so no place needs another's drawing and nothing chains. A wide door (arch) lets two caverns run together.
3. **Strangers.** Two to four lines go from a way in to a way out. For each: thousands of guesses out of random bends and straights; those that leave the block, hit themselves or come too near an older line are dropped; of the first 80 that work the best ride is kept. An older line is passed over, under, beside or level.
4. **Links** from one line to another: one split and one join each. They are the choices.
5. **The rock last.** 4 m lumps go from the middle of the tangle outwards, each only if every track stays held and the rock round it hangs together, up to a set area of rock face.
6. **Timber** by the existing chooser, plus a set over three tracks and a wide frame.
7. **Crews** give each place its habit (cavern of spaghetti, chasm, shaft with two strangers' spirals, straight tunnels side by side), and a last crew lays only what is in the way.

**What the second critics found (all three would build it, changed):**

- **It fits real track.** With the game's wider banked bends 13 of 2,060 doors got no line; found lines laid again in the game's own pieces end 3 to 8 cm from their door; a 45 degree plunge fitted in 96 of 96 places. The search has to draw from real bend shapes, not have them swapped in afterwards.
- **Choices halve with real switches** (one per 863 m of track instead of 427), because a switch needs flat, gentle track: the strangers' lines must lay seats for switches on purpose. Before any rock is dug: one split per 450 m or less.
- **Only a quarter of the ride looks open** through the window (42 percent by the kinder count first used). The set area of rock face is what stops the digging: at 120,000 m2 instead of 45,000 it is 51 percent, no ride under a quarter, at the price of 5.4 m of track per km held by nothing instead of 1.6. Both have to be solved together with the supports.
- **One place's rock is over the triangle budget** unless only rock that can be seen from the rails is built.
- **The four kinds of place look alike** in the test: the habit has to be in the track, not in the shape of the hollow. Crews need their own timber to be told apart.
- **It winds** about 1,150 to 1,250 degrees a km against 520 in today's game. The user has seen it and calls it perfect; the ride will tell.
- **Two doors can run into each other** (the 24 s worst case): test doors against each other when they are drawn.
- **Not in the test at all:** lanes, plunges, jumps and obstacles in a generated place, the top of the world, the same result on two machines, the game's own support chooser on this rock.

**Order of work proposed:** the lanes and plunges on the test yard; then one kilometre of the mine on real track in the game's own rock and timber; then switches that work; then the endless mine.

The six designers' and the critics' texts and programs are in the pane's scratchpad only.
