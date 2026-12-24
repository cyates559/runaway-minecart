# Open questions (non-blocking)

These are parked here so they don't hold up the current phase. Promote one to the spec or DECISIONS.md once it's decided.

- These are already listed in SPEC.md §17: branch reconvergence, pump/forward lean, rider, ore spill, destructible terrain, daily seed, music, mobile, and whether the balance indicator is on by default.

- **Older questions** (review-1 to grill-r10-5, 2026-11-27 to 2026-12-18) are in `notes/OPEN_QUESTIONS-archive.md`. Read them only when a round takes up the thing they are about.

## One world (W1 to W5), parked by impl-r10-5, 2026-12-19

"The world model, after the grill" (now in `notes/OPEN_QUESTIONS-archive.md`) belongs to R10.5's plan, which the user stopped (`notes/rounds/W.md`, DECISIONS 2026-12-19). Its still-open lines matter only where W2 reuses the hall sites. Open for the new plan, each for the grill of the round named:

- ~~**How far each support reaches, and where one version gives way to the next** (W1b, on the yard).~~ Settled: DECISIONS 2026-12-20. The words, the supports and their looks are settled (DECISIONS 2026-12-19, site-w1a).
- **The corner shelf's long strut passes close to the cart on the open side** (W1b): measure the clearance, the arm may have to be longer than drawn. The same for the braced bridge's frames (3B) and the deep ledge's posts (1D).
- **Ideas for supports, the user's, 2026-12-19, not decided** (W1b: the user talks them through with that pane: *"All these are ideas I'm going to give to the support building pane, but it doesn't have to keep all the ideas"*). The Field Guide shows the first (user: *"and yes add the stacked trestle"*), not the second; correct it to what is kept.
  - **The helix core used outside a helix, to stack tracks** (built on the yard as stations 20 to 25, three levels, one-sided and two-sided, for the user to ride; whether the game keeps it is not decided): *"I think the helix core could also be used outside the helix to stack tracks... good idea?"* site-w1a's thoughts: a straight tower beside the tracks, arms and struts out to each level, on one side or both; posts straight down from an upper track would stand in the lower cart's way, the tower does not. Only for tracks that run alongside each other, over a floor the tower can stand on; the levels need headroom for the cart and the camera (a set's cap is 3.45 m over the rails for that; the gap itself is unmeasured). It needs no helix piece, so it could stand on the yard before the core does. Where two lines run stacked has to be placed on purpose (W2). Called "stacked trestle" in the guide.
  - **Struts under the braced bridge (3B)** (built on the yard as station 17 beside the plain one, station 16, for the user to compare; not decided): *"Can the braced bridge also have a strut on the bottom?"* site-w1a's thoughts: from sockets in both walls up to the bottom beam, under the posts, one set below each side frame; for the very widest, where both walls have rock below the track; plain 3B where they do not.
- **Nothing holds track that is far from floor and walls**, now that hung track is out: the hollows of W2 must never ask for it.
- **Blockages fixed per seed or per run** (W4). Fixed: "I know what is there" stays true, seeds are shareable, multiplayer works; against: a replayed seed has no surprises. The pane's middle: the blockage fixed, the falling rocks per run.
- **Open sky**: given up for now if need be; the user has ideas (ask in W2).
- **Speed at merges**: a fixed track cannot size its curves, crests and gaps for the cart that arrives. Unmeasured; W2 reports it before anything is thrown away.
- **Smoothness with other lines in view** and with more rock surface: unmeasured (W2, then every round).
- **How busy**: junction spacing that gives zero to three lines in view (W2).
- **Difficulty by depth** in place of distance ridden: yes (the user, DECISIONS 2026-12-23: "easier or harder depending on the depth"; the same mix of places, only harder). Open: what the start looks like, and whether "ride down only" ever lets a line climb a little on momentum (W3).
- **Other carts** (the user, 2026-12-23): wanted on the other lines, "possibly even piloted by other players", and they can hit you; "I don't know the details yet". Open: how often, how you are warned at a crossing or a merge, whether they obey the switches, what a hit does. Not for W2; the world must leave room to see a crossing and a merge in time.
- **Several starts, multiplayer**: later, the user's idea.
- **The replay tool** is keyed by a route of switch letters; in a world by place it wants a position (W3).
- **T1, R11 onward**: re-read when W5 is approved; the Notepad's "Other tracks" (R12, phantom lines) is largely taken over by W4's real lines.
- **Do the R10 halls survive as set pieces** (great halls placed among the hollows, the pane's option C), or do hollows from the field replace them (W2)?

## Left open by W1b (impl-w1b-b, 2026-12-20), for the grill of the round named

- **A braced bridge only where the floor is too deep for a trestle?** (W2) With "least timber" a hollow under 36 m long with a mouth at each end gets a bridge, not a trestle, unless the floor is about 4 to 5 m under. Offered to the user twice as a stronger rule (braced bridges for chasms, trestles for halls); not answered.
- **The yard's stacked stations carry every level** (up to seven tracks, 5 to 7 km of timber a station) though the user prefers three tracks at most on a trestle. Left as a display of the parts; whoever lays tracks on a stack (W4) follows the preference.
- **The stacked trestle has no sway braces along the track**, only girts; the plain trestle has both. Not asked.
- **Splice joints fall at equal parts of a member**, not at a storey's cross timber. Not asked.
- **The game's own hall trestle** (`timber::bent` with the app's ground) still sets a foot 0.6 m under the ray's ground unchecked, and `track/aim.rs` has its own `TRESTLE_MAX` of 15 m. W2 or W3, when supports are built anywhere, sends everything through `supports` and `choose`.
- **A lookup in words for any coordinates, and a start at any coordinates** (W2, W3): offered, not taken into the plan (DECISIONS 2026-12-20).
- **Holes for a track crossing under a trestle, and one trestle joining a taller one** (W4): the user asked; W.md "The user's verdicts on the first ladder" has the hand calculation, nothing is built.

## Left open by W2's grill (impl-w2, 2026-12-20)

- **The limits on a spiral that cuts into a cavern** (the user: "could intersect a cavern partially but we have to have limitations"): how much of a turn may be in the air, what holds it there (bracket, trestle, the stacked trestle's tower), how many turns may show. Asked when tracks are drawn through the hollows (W2's second look).
- **The helix core as a free-standing showpiece in a cavern**: not chosen; it is still drawn in the Field Guide. Correct the guide when the spiral's limits are set.
- **Bridge or trestle over a short hollow**: W2 draws both rules and counts; the user chooses from the maps (second look).
- **Open sky is dropped** (DECISIONS 2026-12-20). If it returns it must not change how the world is made.
- **A lookup in words for any coordinates**: offered a second time as part of the first look, not chosen.
- **What a fixed world costs the feel** (track no longer sized to the arriving speed): told to the user, unmeasured; W2 reports the speeds at merges.

## Left open by W2's second grill (impl-w2-b, 2026-12-20)

- ~~**The limits on a spiral that cuts into a cavern**~~ and ~~**the helix core as a showpiece**~~ (the section above): settled, DECISIONS 2026-12-20 "the network of track": no special rule, no core.
- **The Field Guide still draws the helix core** (`site/index.html`, the "In a ring: the core of a helix" panel and the "Core" term). A site pane (Opus) removes it on the user's word; the stacked trestle's own drawing stays.
- **Chosen on the implementer's pages, not asked yet** (each needs a picture): how strongly the layout seeks the hollows; how many lines exist side by side (zero to three in view); the length under which a hop of rock is a natural bore (guess 60 m); bridge or trestle over a short hollow, both rules drawn; how often each of the five ways of seeing another line comes up; the speed range at each depth.
- **The joins between supports** (a trestle carrying a bridge's end, brackets into a trestle, a ledge into a bridge): a round on the test yard after W2 and before W3, not planned in detail.
- **A level crossing's danger** (a runaway cart crossing the player's path), and the rail gaps of the crossing piece itself (W4).
- **A three-way merge** brings two lines into the player's at once: how it reads at speed is unseen (W4).
- **"Just a tad under half" in a hollow at 2.5 % air** is unproven; a blind track gets 2.8 %.

## Left open by impl-w2-c (2026-12-21)

- **A wall of rock drawn across the track on the curves lap** (`--curves`, seed 1, s = 2362 m, session `2026-12-21_10-34-31`): the rock is open there, the drawn mesh is not; cause not found (W2.md, "The curves lap ridden"). To find before the network puts lines beside one another in the game.
- **A turn tighter than 18 m** was not ridden; 18 m "felt nice" and wide turns "a little less fun" (DECISIONS 2026-12-21). Turns of 12 m and 8 m are on the second curves lap (impl-w2-d, below).
- **What other lines cost to draw** (W2.md, "the user aims for layout C"): triangles a metre of track, full and plain, and the timber under it, to measure when the first other line is built.

## Left open by impl-w2-d's grill on turns, banking and switches (2026-12-21)

- **The dials of the bank formula** are set at 20 m/s by three laps (DECISIONS 2026-12-21). Open: where the wrong-way tilt's limit lies between 12 and 28 degrees and how it tightens with speed; the upper ends of radius, bank, roll and pull (none found); the same in Physical mode (ridden in Kinematic only).
- **A lean held from a turn read as a choice at a split inside that turn** (R6 found it; the user allows splits in turns, DECISIONS 2026-12-21): to play-test when the first split in a turn is ridden (W3 or W4).
- **How flat "flat until the ties part" is**: the pane's 30 degrees of pull on the shared stretch (71 m radius at 20 m/s) is a working number, not ridden as a real switch; the lap has one leg alone, no second track.

## Left open by impl-w2-lattice (2026-12-22; `notes/rounds/W2-lattice.md`)

For the user, when the lattice's page is shown (none blocks the caves on it):

- **From above the lattice is plainly a grid** (a weave like a chain-link fence, nodes in rows; from the side, nodes in columns). Bending it harder does not hide it and costs tighter bends. A rider does not see the map. Is a network that is a grid on the map acceptable if the ride does not feel like one, or must the grid go? (The pane's recommendation: ride it on paper first, in the views from the cart that impl-w2-d draws, before judging by the map.)
- **Three junctions in ten with two lines each way are level crossings**, where there is no choice (the cell network's share, kept). With that share a split comes every 290 m at best and every 385 m as built, against the goal of 270 m. Fewer crossings, or smaller quadrants (about 100 m)? (Recommended: fewer crossings first; it costs nothing.)
- **A link between two junctions is an S with two corners of 60 to 70 degrees on bends of 18 to 26 m**, because two lines that share a node leave it on one heading. The way to mend it without leaving the lattice is the user's own junction ideas (a crossing with side routes, a double crossover: both lines run straight through and the choice is a short curve between them), which belong to round W2p. Until then: are such S links fine to ride? (Bends of 18 m "felt nice", DECISIONS 2026-12-21.)
- **A ride on the lattice keeps its direction for kilometres** (a 3 km ride ends two thirds of its length from its start; on the cell network a fifth). The headings may not turn faster without breaking the rule that every node has one or two lines each way. Fine, or should lines wander more?

- **(Added 2026-12-22, job 2.) How often should a ride come to a spiral, a switchback or an oval, and in what mix?** A long link is a second way out of a junction that goes round on the spot down to the node two layers under it. With every one the lattice has room for, a ride meets one every 1.5 km; the draw is 4 spirals, 3 switchbacks, 3 ovals in 10 (as laid, about 5, 1 and 3: a switchback is often too large for its place). Recommended: every one there is room for, and the mix judged once the caves round them can be seen.
- **(Added 2026-12-22, job 2.) How many of the junctions with two lines each way should be flyovers?** Each one costs a split and a merge, and they stand only where two lines each way meet with no long link: 2 nodes in 10 in the fast weave. Measured (12 rides of 3 km): a share of 0.15 gives a flyover every 9 km of ride, 0.3 every 3 km, 0.5 every 2.3 km, with splits 2.3, 2.2 and 2.1 a km (2.5 with none). A flyover about every kilometre needs every node to send its second line (then 0.87 a km at a share of 0.5, splits 1.8 a km, and half as many long links). impl-w2-d asks this with the caves to look at. The table: `notes/rounds/W2-lattice.md`, "The flyover".

For the next pane on the network:

- Not measured on the lattice: more than one seed, rides over 3 km, the top of the world (layers 0 to 2), `seek`, `lroam` and `sweep` (built, off).
- Not built: three-way switches, junction designs in a node's zone (the plan's, not this job's). (A spiral in the column under a node is built: the long link.)

## The same world on every machine (for W3; found 2026-12-22 by impl-w2-d)

- Windows (Gaia) and Linux (zeus) do not build exactly the same world from the same seed today: the arithmetic differs from about the twelfth digit (the system's own `sin`, `cos`, `powf`), and now and then that flips a choice, such as which support holds a stretch of track. Each machine agrees with itself.
- The user's requirement, in their words: "two players seeing the same thing without having to sync the world". So before the world is built in the game on more than one kind of machine: one pure-Rust maths library for the generation crate (`libm`) in place of the system's, and a test that compares a digest of a piece of the world against a number written down (review-w2: requirement 1 already asks for it; W3 is late enough).
- Until then: a before and an after, and all the pictures of one place, are made on one machine.
