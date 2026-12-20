# W1 to W5: one world, a graph of track through caves

Written by `impl-r10-5` on 2026-12-19 after a conversation with the user (no dialogs, no code).
The user's words are in `notes/DECISIONS.md` → "2026-12-19 (user, talking with impl-r10-5): one
world, a graph of track through caves"; what is open is in `notes/OPEN_QUESTIONS.md` → "One
world (W1 to W5)". **Nothing here is grilled yet and nothing is built.** Each round opens with
its own grill (`.claude/skills/grill/SKILL.md`); the numbers below are the pane's proposals
unless a line says the user chose them, and every one is unmeasured.

This plan replaces R10.5's aiming and R10.6 to R10.10 (see "What happens to R10.5" at the end).

## Why (the user, 2026-12-19)

The released game (v0.5.0) is the best so far: *"The consistency of the world is at its best...
no immersion breaking issues really."* What is missing is the magic and mystery of the world
(the user's words, paraphrased). The rules about when a track may enter a hall are *"part of the reason our caverns are
rectangles"*. The user wants caves *"more like minecraft where it's somewhat continuous. We
would ride in and out of these caverns, see other tracks running in and out of them... not just
rectangular rooms sprinkled, but a sort of labyrinthian set of caves"*.

And the larger goal: *"a cave system and track 'graph' system where tracks poke in and out of
caves, the tracks are properly supported in the various ways but most importantly, I could pick
any position in the infinite world (infinite down and horizontally) and know 'what's there'...
I could teleport to any spot or travel to that spot, as long as I was in the same seed I would
see the same thing"*. *"I'd sacrifice a lot for this, the open sky certainly."*

## The model in plain words

Everything is decided by the seed and the place, never by where the cart came from.

- **The rock and its hollows** come from one field: ask any point "rock or air" with no history.
- **The track is a graph.** Junction points are scattered by the seed. Each links to a few
  neighbours **below** it (the cart has no engine: ride down only). The track of a link is
  solved to join its two ends: curves, grade, supports. Lines split and merge.
- **Teleport anywhere:** the game builds the nearby junctions and links and gets the same
  result every time.
- **One hard rule is left: the track is always held up.** Wherever it passes, some rock is
  within reach of some support. The world is tuned so this cannot fail (the hollows are limited
  to what the supports can hold); the planner does not dodge.
- **Two looks, by what is there** (the user's idea):
  - through solid rock, a **mined drift**: a cut people made, timber sets, lamps;
  - through a hollow, the track **uses the terrain**: on the floor, on a ledge, on a trestle,
    on brackets, on a bridge; natural rock, no lining.

### Words (cave, cavern, chasm and drift confirmed by the user, DECISIONS 2026-12-19 site-w1a)

| Word | Shape | What is near the track |
|---|---|---|
| **Cave** | a winding passage, about as wide as tall, a few metres across | rock on every side |
| **Cavern** | a big room, wide and long | a floor below, a roof above; walls may be far |
| **Chasm** | a deep crack, narrow and very tall | both walls; the floor may be out of reach |
| **Drift** | a tunnel people dug through solid rock | the cut itself |
| **Junction** | a point of the graph where lines split or merge | |
| **Link** | the track between two junctions | |
| **Line start** | where a line begins: a siding with a buffer stop, maybe a parked cart | |
| **Blockage** | a rockfall or buffer stop placed across a link; the line goes on behind it | |

### Supports decide the hollows

A hollow may be any shape in which every spot the track uses has rock within some support's
reach. More supports, more shapes; so the supports come first (the user: *"limit the cavern
geometry to what is acceptable for building our track supports, but more track supports could
come first to allow for more cavern geometries"*).

| Support | Reaches | Hollow it allows | In the game today |
|---|---|---|---|
| Gravel bed on the floor | rock right there | any, along its floor | yes |
| Ledge cut into a wall | rock right there | any, along its walls | no |
| Trestle | the floor below (15 m today) | low, wide caverns | yes |
| Tiered trestle (storeys of X bracing) | the floor further below (25 m was chosen for R10.7) | tall caverns | no |
| Wall brackets | a wall beside | any height, along a wall | no (drawn on the site) |
| Timber bridge, wall to wall | both walls | deep narrow chasms, any depth | no |
| Rock pier left standing, short spans between | the floor far below | wide deep chasms | no |
| Corner shelf (added by the user) | a wall beside and the roof above | along a wall, close under a roof | no |
| ~~Hung from the roof~~ | | | dropped by the user 2026-12-19 |
| Helix core (posts inside the spiral) | the floor below | a spiral in a cavern | no (drawn on the site) |

The versions of each support and where each is used: DECISIONS 2026-12-19 (site-w1a), drawn in
`notes/rounds/w1a-sketches.html`.

## What the user decided

| Topic | Decision |
|---|---|
| Direction | Ride down only |
| The start | One fixed spot per seed, for now; several starts (multiplayer) is a later idea |
| What is where | From the seed and the place alone: caves, track, supports, blockages |
| Hollows | Limited to what the supports can hold; more supports first |
| Lines in view | Zero to three at once is the target; *"I don't want it *that* busy"*, to be dialled in |
| Which rails are mine | No markers, no rail colour: *"you'd just follow the rails ahead"* |
| Every line | Functional: *"oh I could have come from that way instead"* |
| Dead ends | Something placed in the way of a line; the far side can be where a runaway cart starts |
| Blockages | *"maybe it's fixed for a seed"*; pros and cons still to talk through (open) |
| Open sky | May be given up for this; the user has ideas for it (open) |
| The Field Guide | May run ahead of the release, as a spoiler; it is part of the first round |
| Who builds | Opus panes do the whole website (the Field Guide included); Opus may also build the supports, as long as they follow and reuse the look of the supports the game has; Fable panes do the rest |
| The look | Keep it: *"I'm very happy with the look"* |
| Supports | *"as many support options as possible at least planned out before we start... I'd love to just test those first"* |

## The rounds

Each round: its own pane, a grill first, a play-test or a look, the user's approval. The pane
of a round spawns the next only on the user's word.

### W1: the Field Guide chapter (W1a), the support catalogue and the test yard (W1b)

Split by the user on 2026-12-19: **W1a** is the website part (item 1, pane `site-w1a`, Opus, in
the herdr tab "site"), **W1b** is items 2 and 3. W1a's grill settles the words, which
supports are drawn and how each looks, and writes them to DECISIONS; W1b builds from those
answers and does not ask them a second time. **Measurements (how far each support reaches)
are W1b's**: the user decides them on the test yard, not from a drawing (user, 2026-12-19:
*"the site tab is asking about measurements... I wonder if that's the wrong place to decide
that?"*); the Field Guide draws the supports without reach numbers.

1. **W1a, the Field Guide chapter** (an **Opus** pane; site worktree `X:\Games\minecart-site`, branch
   `site-xp`; habits in `notes/rounds/site-side-supports.md`). A cut through the rock showing
   cave, cavern, chasm and drift, with a track crossing each on the support that suits it, and
   every support of the table above that is not on the site yet. Already drawn there: the set,
   trestle and crib, the wall bracket, the hall wall, the helix core, the open hall. It may
   show what is planned. It is the reference for the yard: what is drawn is what gets built.
   The words above and each support's look are grilled with the user first; no reach numbers.
2. **W1b, the support catalogue** (an Opus pane may build it, on the condition that the new supports
   follow and reuse the look and feel of the existing ones: same timber sizes, colours,
   joints and lamps as the set, the trestle and the crib; otherwise a Fable pane): each new support as Bevy-free geometry answering
   "what holds the track here" from what is around (floor below, wall beside, roof above, both
   walls), with a headless test per support (every foot in rock, nothing in the cart's way).
3. **W1b, the test yard**: one fixed piece of track across made-up hollows (a pit, a chasm, a wall, a
   high roof), each support on it; pictures first, then a seed or flag the user can ride.
   Nothing about the world changes, so the look is judged on its own.

Exit: the user has seen the chapter, ridden the yard, and says which supports stay and how far
each reaches.

### W2: the world on paper

**Also decided here (moved from W1 by the user, 2026-12-19): the helix.** Whether the one world has helixes at all, as something the link solver uses to lose height in a small space or as a set piece placed in a cavern, and with it the helix core (the stacked trestle's tower bent into a ring, drawn in the Field Guide, not built).

Headless only; the game does not change. The map tool (`crates/minecart_gen/examples/map.rs`)
draws a piece of the world from above and from the side: the hollows from the field, the
junctions, the solved links, line starts, blockages. It reports, over many seeds:

- how often a link cannot be solved, and why;
- the speeds that arrive at each merge from every way in (the largest risk to the feel: today
  curves, crests and gaps are sized for the speed the cart arrives with, and a fixed world
  cannot adapt);
- lines in view along a ride (target zero to three);
- whether any spot of track is out of every support's reach (must be none);
- floating rock, and the cost of building what is in view (smoothness, which the user guards
  first).

Exit: the user looks at the maps and the numbers and says go, change, or stop.

### W3: one line in the game

The link solver replaces the forward-growing planner for a single line with no junction
choices beyond today's switches. The field carves the hollows; the track is carved and
supported from what is around. Difficulty goes by depth instead of by distance ridden.
Goldens are refreshed once, on purpose. Smoothness before and after.

### W4: merges, splits, blockages, line starts

Splits and merges in balance so the number of lines stays steady going down. Blockages placed
on links; line starts with a buffer stop; the runaway cart starts from one (this takes over
R10.10). Other lines in view are built and are real: any of them can be ridden.

### W5: the two looks

Mined drift against natural hollow: where the cut is squared and timbered, where it is left
raw, and how the change reads at the mouth. Timbered country (R10.9's patches) is settled
here.

## Risks, said to the user, all unmeasured

- **Speed at merges** (W2 measures it first).
- **Smoothness**: more rock surface in hollows, and rock and timber for lines that are not
  the player's.
- **The size**: larger than any round so far; the pane's guess was four to six rounds.
- **What is thrown away**: the forward-growing planner and its goldens, routes by switch
  letters (the replay tool is keyed by them), halls made by the track, and most of R10.5's
  aiming. **What stays**: the cart physics, the track pieces, the mesher, the density field,
  timbers, trestles, lamps, the look, R10.5's hall sites (`minecart_gen::world`) and map tool.

## What happens to R10.5

Stopped on the user's word, not approved, nothing of it in the game: `PlanParams.aim` is off
and the app never reads `minecart_gen::world`. Kept in the tree for W2 to use or delete:

- `crates/minecart_gen/src/world.rs`: sites from the seed and the place alone (a jittered
  lattice); the pattern for junctions and for where large caverns sit.
- `crates/minecart_gen/src/track/aim.rs` `approach`: joins a pose to a fixed mouth exactly
  (turn, weaving run, turn, grade); a small version of a link solver.
- `crates/minecart_gen/examples/map.rs`: the map pictures and the summary lines.

Its measurements are in `notes/rounds/R10.5.md` (end). R10.6 to R10.10 are not built as
written: R10.6 (dressing by what is around) and R10.9 (timbered country) fold into W5, R10.7
(tall trestles, brackets) and R10.8 (the helix core) into W1, R10.10 (merges, the runaway
cart) into W4. T1 and R11 onward wait behind W5 and are re-read when it is approved.

## W1b: what is built so far (impl-w1b, 2026-12-19)

Not approved. The user rode the first yard (eight stations, the game's trestle in every
hollow): *"okay, no real notes what's next... new supports? there's basically only trestles
here, but the concept is there"*. The supports below are built since and **not ridden yet**.
The yard grill's answers are in DECISIONS ("the test yard, how it is reached and what it
holds"); which supports exist and how each looks is site-w1a's grill (DECISIONS "the words of
the world, and how each support looks", sketches `notes/rounds/w1a-sketches.html`).

**The yard** (`minecart_gen::yard`): a fixed lap of 64 pieces, 3,849 m, falling 224 m a lap, with 25 stations since the stacked trestle (below); before it 52 pieces, 2,667 m, falling 162 m a lap (the last two pieces are a drop, 18 degrees steeper than the descent, 20 m ramps and a 40 m hold, falling 24 m, and a 30 m straight: the user, 2026-12-19; the predicted speed without the brake peaks at 21.5 m/s after it, 15.3 before it was added) at
3 degrees, repeating forever; 19 stations (named in the Field Guide's words since 2026-12-19: station 4 is "trestle, one storey", 5 "trestle", 6 "tall trestle", 11 "bracket", 16 "braced bridge, plain" and 17 "braced bridge", which finds its own struts; the rock piers are 18 and 19) with a plain tunnel and a gentle S-bend between each.
`PlanParams::yard()` turns it on (`PlanParams.yard`, `SpaceParams.yard`, both off by default:
no seed and no golden changes).

**How to see it:**
- In the game: the Start Menu shortcut "Runaway Minecart (yard)", or `.\scripts\play.ps1 --yard`.
  The window title says "test yard", the simple HUD names the station, and there is no
  runaway cart there (the brake may stop the cart; F5 orbits the camera).
- Pictures and numbers, no window: `cargo run --release -p minecart_gen --example map -- --yard --out screenshots/w1b`.
  `yard_cuts.png`: every station cut along and across the rails, the query's rays and the
  support's timbers as lines. `yard_<nn>_<name>.png`: one 3D view of each station with a
  hollow, the support painted in (about a minute and a half each; `--no-views` skips them).
  `--station N` draws one station alone, its cut closer and larger (`yard_cut_<nn>.png`).
  `screenshots/` is not tracked.

**The what-is-around query** (`minecart_gen::around`): at a point of the rails, the distance
to the floor, the roof, the wall on each side at 0.5 m over the rails and again 2.5 m under
them, by rays through the density field; `None` past the reach asked for.

**The supports** (`minecart_gen::supports`, Bevy-free): a `Run` of track is held by one `Kind`
in frames 4 m apart at most, like the trestle's bents (`Run::frame`: what stands at one;
`Run::bay`: what reaches to the next; the stringers and the lamps on the cap ends are the
game's, as over a hall). Every member finds its own rock by a ray (`Rock::hit`) and is sunk
until the rock as meshed holds it. The beams are the game's stock: the bent and the stringers
moved to `minecart_gen::timber` unchanged, the game draws the list with its hewn-timber mesh
and palette (`timber::draw_beams`), the map tool paints the same list. Where the floor is
close under both posts (a hall's ends) the game's own bent stands. The test
`every_support_stands_on_its_station` builds each on its station from the rock alone: every
member found rock, every foot is in rock, nothing passes through the cart's space.

The rock the yard needed that the layout's halls cannot make (`yard::Work`): a **ledge** is
the plain bedded tunnel with pills beside it that open a drop from the shelf's edge outward
(and, for an open ledge, one more that takes the tunnel's roof away); a **crossing** is a
piece of its own whose hall opens at once, the rock put back fore and aft as plugs with rough
faces, so its walls stand where the piece starts and ends; a **shelf** and a **column** are
plugs under the track (`density::Plug` gained `round` and `rough`).

**Measured** (the map tool's run of 2026-12-19, seed 1, one thread; "reach" columns are what
the station has, the pane's placeholders, not decisions):

| # | Station | Sketch | What holds it | Query: floor, left, right, roof (m) | Triangles | Slowest chunk, ms |
|---|---|---|---|---|---|---|
| 1 | gravel bed | | the game's | 0.3, 3.6, 2.9, 3.7 | 26,444 | 19 |
| 2 | timber sets | | the game's | 0.8, 3.2, 3.3, 4.0 | 28,624 | 20 |
| 3 | cribs on a grade | | the game's | 0.7, 3.5, 3.0, 4.1 | 20,026 | 17 |
| 4 | trestle | | the game's bent, one storey however tall | 10.5, 12.5, 13.4, 10.3 | 78,922 | 46 |
| 5 | trestle | 2A | plumb posts, a girt and an X brace every 3.2 m | 13.4, 10.1, 10.1, 9.0 | 60,908 | 66 |
| 6 | tall trestle | 2C | legs leaning out 0.2 m a metre, girts and X braces | 26.4, 12.2, 13.8, 10.4 | 82,818 | 48 |
| 7 | ledge, bare shelf | 1A | gravel; the edge 3.4 m from the centre line | 0.4, 3.0, 19.6, 13.2 | 112,562 | 84 |
| 8 | ledge with a kerb | 1B | gravel, a kerb timber and stakes; the edge 1.9 m out | 1.0, 3.5, 18.4, 13.4 | 109,942 | 49 |
| 9 | ledge under the rock, posts | 1D | gravel, a kerb, a post every 4 m up to the rock; the edge 2.1 m out | 0.7, 3.1, 17.9, 4.1 | 101,944 | 63 |
| 10 | half shelf | 1C | rock under the inner rail, arm and strut under the outer | 0.3, 3.8, 16.4, 6.9 | 67,692 | 50 |
| 11 | bracket | guide | arm from a socket, strut 50 degrees under the level; the wall 3.2 m away | 18.3, 3.1, 17.2, 6.5 | 63,226 | 49 |
| 12 | timber shelf | 1E | the bracket with a plank deck, no railing | 18.6, 3.2, 16.2, 7.8 | 70,428 | 67 |
| 13 | corner shelf | 1F | arm, long strut 36 degrees off plumb from the wall below into the roof, short brace | 18.2, 4.1, 10.5, 5.8 | 54,806 | 48 |
| 14 | beam bridge | 3C | two long beams under the stringers; 7 m across | 24.4, 13.3, 12.5, 13.2 | 53,398 | 36 |
| 15 | strutted bridge | 3A | struts from sockets in both walls, a straining beam; 16 m | 24.8, 11.6, 11.8, 13.6 | 63,172 | 65 |
| 16 | braced bridge, plain | 3B | braced frames 1.9 m either side, top beams 3.15 m and a cap at every post 3.45 m over the rails (a tunnel set's cap); blocking under the beam ends; 28 m | (not measured again) | (not measured again) | (not measured again) |
| 17 | braced bridge | 3B + struts | the same, and a strut from a socket in each wall up under the second post of each frame (12.3 m long) wherever all four find rock; 28 m | 24.3, 11.7, 11.8, 12.5 | 79,400 | 53 |
| 18 | rock pier, rough | 4A | a round column, cribs on top, struts from the walls; 30 m, two spans | 1.1, 11.5, 11.9, 11.7 | 87,392 | 57 |
| 19 | rock pier, squared | 4B | a squared column, a cap, struts fanning from it; 30 m | 0.6, 11.2, 12.2, 12.2 | 92,602 | 76 |

From the supports' test: the cart's space is clear by 0.10 m at the least (the caps under the
ties; the deck's planks 0.04 m) on every station; the longest single timbers are the
spreading trestle's legs (27.7 m) and the corner shelf's strut (18.5 m). The corner shelf's
strut crosses the rail plane 1.8 m out from the centre line (the sketch has it nearer; the
cart's space is 1.1 m), so the arm is longer than drawn (OPEN_QUESTIONS).

Against the game's budget (`TerrainBudget`: 50 ms a chunk on a background task, 500,000
triangles alive): the ride holds at most 403,190 triangles (at 720 m); eight stations have a
chunk over 50 ms (the worst 84 ms, the bare ledge), the game's own kind of hall 46 ms. The
planner's speed model predicts 10.4 to 15.3 m/s without the brake. **Frame times and the
timber's triangle count in the game are not measured**: no window was opened while the user
was at the machine.

**Not built:** the helix core (moved to W2 by the user, 2026-12-19) and the choice of a version from the query
alone (each station is told its support; `wall_side`, `ground` and `kerb_point` are the
pieces of that choice that exist).

**The pane's own choices, to be changed on the user's word:** every size above and in
`supports.rs`; the rolling start at 8 m/s with no opening drop; seed 1 for the yard's rock
unless `--seed` is given; no runaway cart on the yard; one of each version, in the order of
the sketches; how the bridge's parts join (one beam or strut under each rail, as the guide
draws it).

**After the ride of 2026-12-19 19:31** (session `2026-12-19_19-31-08`, five notes, all on the braced bridges; DECISIONS): the frames are raised and capped at every post where a tunnel set's cap sits; the braced bridge builds its struts where all four find rock (`Kind::Framed`), plain otherwise (`Kind::FramedPlain` forces the plain form for station 16, whose walls do have rock); every bridge's beam ends and end caps (beam, strutted, braced, both piers) stand on blocking down to the rock (`Run::bearing`), because the floor at a hollow's mouth is lower than the tunnel's. Frame rate on that ride: 144 fps average, 1 % low about 129, no hitch over 100 ms. Not asked yet: the stacked trestle; the reaches.

**The stacked trestle** (user, 2026-12-19, DECISIONS; `Kind::Stacked { side, level, both }`, stations 20 to 25, each in a hall 80 m long): a trestle in storeys of half a level standing on the floor 3.25 m beside the ridden track, three levels 5.4 m apart, at each level an arm across the tower out under each track and a strut from the tower's post up to the arm; a girt along each post line at every level. Stations 20 to 22: tower on the left, tracks on one side, the cart on the low, middle and top level. Stations 23 to 25: tower on the right, tracks on both sides (six in all), the cart on the low, middle and top level of the near side. The tracks nobody rides are beams (stringers, ties, rails in steel: `timber::STEEL_KEY`) and run into the hall's end walls. Toward a hall's ends, where its roof comes down onto the tower's top, a plain trestle holds the ridden track. Tests: every foot in rock, the cart's space clear by 0.10 m. Measured headlessly for two of the six (stations 20 and 24): 109,534 and 111,202 triangles of rock, slowest chunk 64 and 56 ms (over the 50 ms budget); 1,094 to 1,836 beams a station, whose cost in a frame is not measured.

**A track along the tower's top** (user's note, session `2026-12-19_20-15-40`, DECISIONS): `Kind::Stacked(Stack { side, level, both, over })`; with `over` the tower rises one level more, carries a cap and a track centred over its posts; `level == STACK_LEVELS` rides it. Stations 26 and 27 ride it, one-sided and two-sided. The lap is now 68 pieces, 4,244 m, 27 stations, falling 244 m. Station 27 measured headlessly: 123,540 triangles, slowest chunk 67 ms; 2,199 beams. On the user's ride of stations 1 to 25: 144 fps average, 1 % low never under 127, no hitch over 100 ms; 52 chunks over the 50 ms meshing budget, the worst 84 ms (the yard's big halls; not looked into).

**Starting at a station** (`--station <n>`, which implies `--yard`; `yard::start_at_station`): the lap is turned so that station's pieces come first after the 38 m lead; stations keep their numbers. The lap is built once in a process, so the flag is read before anything asks for it. **Found with it, not fixed:** with the lap turned (checked at 9, 17 and 24: `YARD_FIRST=<n> cargo test -p minecart_gen --lib -- supports::tests::every_support --nocapture`, that test alone) the stations sit in other rock and one foot in about thirty on two or three stations is not in the meshed rock (`solid_at`): a ledge post's top, a ledge kerb's stake, a tall trestle's leg, a mouth bent's foot under a stacked station. At the lap's own start all feet pass, so the gate is green, partly by luck of where the roughness falls. Letting a foot sink 4 m in place of 2 m changed nothing, so it is not depth; whether `solid_at` is wrong away from the carved air or the ray's surface differs from the mesh's is not known. It matters beyond the yard: W2 builds supports anywhere.

**The uncapped frame-time run, measured** (session `2026-12-19_21-11-31`, commit c94b010, `--yard --no-vsync`, borderless fullscreen, i7-8700K and RTX 4060 Ti, one lap, nobody at the controls): 268 to 278 fps average in every 10 s window of the lap (about 3.6 ms a frame), the stacked trestle stations (s 2,615 to 4,200 m) the same as plain tunnel; 1 % low 188 to 212 fps everywhere; the worst frame of a window 8 to 14 ms before the stacked stations and 12 to 21 ms in them; no hitch over 100 ms; 46 chunks over the 50 ms meshing budget. The average being the same everywhere suggests something other than the scene sets it; not looked into. Launched from a one-off scheduled task with `/it` (run on the logged-on user's desktop), since panes are in session 0; the task was deleted after.

**Why the first try failed** (kept for the next pane): the run could not be made from this pane: it runs in Windows session 0, so a game it starts has no window on the desktop and stalls before its first frame (the log stops after "Gamepad connected"; no "window focused" line). The user runs it: `.\scripts\play.ps1 --yard --no-vsync --note-at 328 --exit-at 336`; the scripted note makes the session folder with `game.log`, whose fps windows give the frame time by arc length.

### Hand-off to `impl-w1b-b` (2026-12-19)

**Done and approved in parts by the user:** the yard (27 stations, `--yard`, `--station <n>`), the what-is-around query, 15 new supports and the stacked trestle with a track along its top; every one stays (DECISIONS). Ridden three times; the braced bridge and the stacked trestle were changed from the notes. Round W1b is not finished: the user has not set the reaches.

**Next, in this order:**

1. *(Done by impl-w1b-b: "W1b continued" below.)* **The feet not in rock on a turned lap** ("Starting at a station" above): find why, fix it, and make the test check several starts, not one. Until then "every foot in rock" holds only at the lap's own start.
2. **The reaches**, the user's on the yard, each offered number built and measured first: how tall before a trestle is in storeys and then on spreading legs; how wide each bridge spans (beam, strutted, braced, the piers' spans); how far a bracket and each shelf stand off; the gap between a stacked trestle's levels and the height of the track along its top. Every size in `supports.rs` and `yard.rs` is a placeholder (5.4 m and 3.25 m for the stack are the Field Guide's sketch numbers).
3. **The choice of a support from the query alone** (each station is told its support today; `wall_side`, `ground`, `kerb_point` and the braced bridge's own struts are the parts that exist).
4. Write which supports stay (all) and how far each reaches to DECISIONS and here; then the user says whether W1 is finished and whether W2 starts.

**Moved out:** the helix core, to W2 (DECISIONS).

**Gotchas:**
- Panes here run in Windows session 0: a game started from a pane has no window and stalls. To run the game on the desktop without the user, a one-off scheduled task with `/it` works (`schtasks /create /tn <name> /tr <a .cmd that runs scripts\play.ps1 ...> /sc once /st 23:59 /it /f`, `/run`, then `/delete`); say so first. `GetLastInputInfo` from a pane is meaningless for the same reason.
- `--note-at <real seconds>` makes the session folder with `game.log` on a run nobody plays; `--exit-at` closes it.
- The lap (`yard::lap()`) is built once in a process; `start_at_station` must be called before it.
- 46 to 52 chunks a lap take over the 50 ms meshing budget (the big halls, worst 84 ms); frame rate does not show it; not looked into.
- With the lap 4.2 km long, the map tool's whole-yard run with views takes long; `--station <n>` draws one (the map tool's `--station` draws one station; the game's starts the lap there).
- The older pictures in `screenshots\w1b\` carry station names and numbers from before the renames.
- A new batch of play-test notes after a context summary goes to a fresh pane (PROCESS-playtest); the user twice let this pane take small batches on what it had just built.

## W1b continued (impl-w1b-b, 2026-12-19)

### The feet not in rock: found and fixed (hand-off item 1)

It was neither `solid_at` nor the ray: both agree with the mesh. Four things in `supports.rs` trusted the first rock a ray met, and the roughness decided whether that went wrong:

| What stood in the air | Why | Now |
|---|---|---|
| A ledge's stake or post (stations 8, 9) | Where the side hollow opens, a knob of the rough face was read as the shelf; the kerb point lay in the air beside it | Rock at the ray's own start is not a shelf; the shelf is read under the kerb itself; no rock under it, no post |
| A leg, a strut, a bracket's socket | The member's line clipped a nub (the corner of one lattice cell) and ended in the air behind it; sinking on 2 m or 4 m never met rock | `anchor`: a nub with air behind holds nothing, the line goes on to the rock behind |
| A mouth bent's foot (under any tall support's ends) | The game's bent puts the foot 0.6 m under the ground found; that point can be a neighbouring cell that is air, or a crack one cell wide | The ground under each post is the rock that holds (`footing`), and is taken lower until the meshed rock has the foot |
| A bridge's bearing block, a pier's crib | The check point 0.5 m under the ground, same cause | Blocking is stacked down to rock that holds |

Found on the way, same family (a station "not sound", no foot in the air): a half shelf whose rock rises over the arm's height under the centre line (the wall was looked for from inside the rock; with the ledge and the bent fixed, 20 of the 27 turned starts still failed, most of them this way, which the three starts tried before did not show); a bracket's strut whose head is already on rock (none is built); a corner shelf's strut starting in the rock at a mouth; a bearing block 4.3 m tall at a mouth whose rough face stands back (`BEARING_DEPTH` 3 m to 5 m).

**The test** (`every_support_stands_on_its_station`) now builds every station in three seeds' roughness and on two laps (the second lap lies 244 m lower, in other rock): 144 station builds in 0.5 s. `YARD_SEEDS`, `YARD_LAPS` and `YARD_FIRST` widen it. **Measured 2026-12-19:** 60 seeds by 4 laps (5,760 station builds), and the lap turned to each of the 27 stations (3 seeds, 2 laps each): every member finds rock, every foot is in the meshed rock, the cart's space is clear.

Not changed: the game's own trestle in a hall (`timber::bent` with the app's ground) still puts a foot 0.6 m under the ray's ground with no check; W2 should send it through `footing` when it builds supports anywhere.

### The reaches: splices and the ladder of sizes (hand-off item 2, not decided yet)

The user's answers (DECISIONS 2026-12-19 night): the reaches are judged from **pictures only**; **no single timber over about 12 m**, a longer member is spliced; the sizes below.

**Splices** (`supports::spliced`, `MAX_STICK` 12 m): `Run::frame` and `Run::bay` cut every member over 12 m into equal sticks and put a plate on either face across each joint (1.2 m long). On the yard the longest stick went from 27.7 m to 12.0 m. The joints fall at equal parts of the member, not at a storey's girt (not asked).

**The ladder** (`yard::use_reaches`, `build_reaches`): a second lap in place of the yard's, 36 stations, 5,673 m; the yard itself is unchanged. `Stack` gained `gap_dm` (its levels' gap, per station); `WALL_REACH` went from 6 m to 7.5 m so the bracket 5.5 m from its wall finds it at every frame. The game has no flag for it (pictures only).

**How to make the pictures:** `cargo build --release -p minecart_gen --example map`, then `python scripts/reaches.py` (all 36, six at a time, about 25 minutes; `--page` rebuilds the page only; station numbers redraw those). The page is `screenshots/w1b/reaches/index.html` (not tracked): each support small to large, the 3D view over the cuts, the build's numbers under them. One station by hand: `map --reaches --first <n> --station <n> --out <dir>`. `YARD_REACHES=1 cargo test -p minecart_gen --lib -- supports::tests::every_support` (that test alone) checks the ladder's stations.

**Measured** (the map tool, seed 1, 2026-12-20; every station sound, every foot in the meshed rock, the cart's space clear by 0.10 m, the timber shelf's planks 0.04 m):

| # | Station | Timbers | Longest stick, m | Timber in all, m |
|---|---|---|---|---|
| 1, 2 | trestle one storey (the game's), floor 4 and 8 m under | (the game's bent, not counted) | | |
| 3 to 7 | trestle in storeys, floor 4, 8, 13, 20, 26 m under | 72, 135, 252, 324, 468 | 5.1, 9.1, 7.1, 10.6, 9.1 | 284, 563, 904, 1,322, 1,747 |
| 8 to 11 | trestle on leaning legs, floor 13, 20, 26, 40 m under | 240, 312, 519, 1,116 | 7.7, 10.8, 12.0, 12.0 | 1,172, 2,002, 3,045, 5,801 |
| 12 to 14 | beam bridge, 5, 7, 10 m across | 28, 28, 30 | 7.4, 9.4, 6.2 | 49, 53, 59 |
| 15 to 17 | strutted bridge, 12, 16, 22 m | 50, 59, 57 | 5.3, 7.0, 9.9 | 94, 117, 138 |
| 18 to 20 | braced bridge, 22, 28, 36 m | 82, 89, 110 | 11.6, 11.8, 5.4 | 302, 344, 389 |
| 21, 22 | rock pier rough, two spans of 15, 22 m | 109, 96 | 6.2, 8.4 | 162, 160 |
| 23, 24 | rock pier squared, two spans of 15, 22 m | 51, 54 | 6.2, 8.4 | 112, 129 |
| 25 to 27 | bracket, wall 3.2, 4.5, 5.5 m away | 26, 26, 26 | 7.2, 9.6, 11.5 | 125, 148, 171 |
| 28 to 30 | timber shelf, wall 3.2, 4.5, 5.5 m | 175, 195, 223 | 7.2, 9.6, 11.5 | 721, 824, 959 |
| 31 to 33 | corner shelf, wall 3.2, 4.5, 5.5 m | 61, 61, 61 | 11.1, 10.2, 10.4 | 277, 298, 317 |
| 34 to 36 | stacked trestle (both sides, cart on the middle level), levels 4.5, 5.4, 6.5 m apart | 1,765, 1,728, 1,695 | 9.2, 9.5, 10.6 | 5,108, 5,098, 5,184 |

Seen by the pane in the pictures, for the user to judge: the braced bridge at 36 m found no rock for its struts and stands plain (4 feet, not 8); the rock piers at 22 m spans have struts only near the walls and the column, the stringers between them unpropped for about 12 m; the leaning legs at 40 m are a wall of timber (5.8 km of it in 44 m of track).

(The user looked: next section. The table above is the first ladder; its trestle rows are no longer what is built.)

### The user's verdicts on the first ladder, and the one trestle formula (2026-12-20)

The user's words and the three answers of the dialog that followed are in DECISIONS (2026-12-20, two entries). In short: the game's one-storey bent is right at a floor 4 m under the rails and stretched at 8 m; plumb storeys are right to 8 m; leaning legs to 20 m; 26 m and 40 m are too tall; every other row looked right to its largest size; the 36 m braced bridge must have its struts; and regular, leaning and stacked trestles become one formula.

**Built from that:**
- **`Kind::Trestle`** replaces `Tiered` and `Spread` (`supports::trestle`, `lean_for`): storeys of 3.2 m under a cap, the legs plumb while the floor is up to 8 m under the rails (`LEAN_FROM`), the lean rising evenly to 0.2 m per metre (`BATTER`) at 20 m (`TRESTLE_MAX`); a floor more than 1 m past that (`TRESTLE_SLACK`, the rock's roughness) is out of reach, not sound. The lean is taken at each frame from the floor under it, so the legs draw in toward a hollow's ends.
- **The stacked trestle is the same trestle** (its tower is `trestle` in storeys of half a level): one lean for the whole run, from the tower's height over the floor under the run's middle (`Run::stack_lean`), so the side tracks stay straight. A side track lies as far outside the leg at its own level as before (`Stack::track_out`), so a lower track lies further from the tower's centre than a higher one once the legs lean. Both forms stay: a track on the cap, or side tracks only.
- **The yard:** station 5 "trestle" (floor 13 m) now leans a little; station 6 "tall trestle" stands over a floor 18 m under, not 26 m; the stacked halls' floors are 4.5 m under the lowest level (3 m where a track runs along the top), not 7 m, so the tallest tower (a track along its top, four levels of 5.4 m) is 19.2 m.
- **The braced bridge's struts** rise to a post at most 8.5 m from the wall, so the 36 m and 44 m bridges have them.
- **`WALL_REACH` 9 m and `STRUT_REACH` 18 m** (from 7.5 and 14), so the supports along a wall 6.5 m away can be drawn; the reaches the user picks replace them.
- **The ladder is redrawn with 42 stations**: the trestle at floors 4, 6, 8, 10, 13, 16, 20 m; one size past what looked right for every other row (beam bridge 13 m, strutted 28 m, braced 44 m, pier spans 30 m, wall 6.5 m, stacked levels 7.5 m apart); a stacked trestle with a track on its top.

**Two questions of the user's, answered by the pane (nothing built for either):**
- *Can a track pass under a trestle, across it?* There is room. Frames stand 4 m apart, the opening between two is 3.7 m, the cart's clear space 2.2 m wide; the X braces lie in each frame's own plane. At a right angle a track fits between two frames as they are, down to about 65 degrees by hand calculation (not built, not measured); flatter than that one frame is left out and the track above spans 8 m on beams (a beam bridge inside the trestle; beam bridges looked right to 10 m). A stacked trestle has timbers along the track at each level, so a crossing passes between levels. Nothing leaves such a hole today: W4's business.
- *Which joins between supports are not available?* Today all of them: a stretch is told one support for its length and nothing joins two. Trestle to bridge, bracket or shelf: one ends on a frame where the next begins. Two tracks merging at one height on a trestle: a wider cap. A trestle joining a stacked one: the stacked tower stands beside its tracks and a regular trestle under its track; with the one formula the joining track becomes an arm of the taller tower, or the tower's top track. Out of reach on principle: leaning legs beside a wall nearer than their spread (about 5 m at 20 m), and anything that needs rock where there is none.

## W1a: as built (site-w1a, 2026-12-19)

Approved by the user after the regrouping (*"yes agreed"*, with the bridge breakdowns asked for in
the same message) and deployed 2026-12-19. The answers are in DECISIONS ("the words
of the world, and how each support looks"), the agreed sketches in `notes/rounds/w1a-sketches.html`.

- The Field Guide has five chapters (user): Timber and track; **Side supports** (shelves, ledges,
  stacked trestle); **Caves** (the big cut, cave, cavern, chasm, drift); **Crossings** (trestle,
  tall trestle, beam, strutted and braced bridge, rock pier); The cart. Each drawing has a
  `data-view` id and a name in `TERMS` gives the id of its home drawing, so tabs can be moved
  without renumbering. `twoUp` makes the two-picture layout most tabs share.
- Drawn by the page's script: `pen(g, cx, cy, S)` draws in metres with the track's middle at the
  top of the rails as (0, 0); timber, ties, stringers and stances are the game's sizes
  (`timber.rs`); `rockShape` cuts the faceted rock to a shape. The big cut is not to scale.
- **Each bridge taken apart** (user: *"make sure we also have a breakdown of each bridge/crossing type
  if not already"*): side and end-on with the parts named. How the parts join is the pane's, not asked:
  one main beam or strut under each rail, and the braced bridge's cross beams lying on the bottom
  beams, frames 1.9 m either side like a set's posts. W1b may change it; then correct the drawings.
- **Nothing in it states a size or a reach.** The distances drawn (shelf widths, gaps, storey
  heights) are the pane's, for the picture only: W1b decides them, then correct the drawings.
- The existing drawings were checked against the support table: the gravel bed, set, crib, trestle,
  wall bracket, wall and helix core keep their shapes. One text was corrected: "Side support"
  said there were two kinds.
- The guide says cavern where it said hall; the released game still has halls (features.txt).
- Checked headless: every name lights its piece, every piece of the chapter can be clicked, and
  the 390 px phone layout scrolls the wide drawings sideways.
- The same branch carries the site's **Download for Linux** button (asked for by `linux-build`,
  DECISIONS "a Linux download for v0.5.0").

### The trestle tied along the track, and two reaches from the second page (2026-12-20)

The user, on the second page: the 20 m trestle cannot be judged "without the side struts/cross beams". The plain trestle had none: its frames had only the rails between them (the stacked trestle has a girt along each leg line at every level). Built: `trestle_bay` in `supports.rs`, on each leg line a girt at every storey both frames have and a sway brace across each storey, zigzag from bay to bay. Measured on the ladder (pictures 1 to 7 redrawn): the trestle over a 20 m floor goes from 324 timbers and 2,121 m of timber to 566 and 3,204 m; over 4 m from 72 and 285 m to 94 and 400 m; every one sound, every foot in rock. The stacked trestle has the girts and no sway braces yet.

Reaches the user has given so far (DECISIONS, 2026-12-20): the strutted bridge to 22 m, wider is a braced bridge; a rock pier's spans to 22 m, rough or squared. Still open: the trestle's 20 m with the new timbers, the beam bridge (13 m drawn), the braced bridge (44 m drawn), the wall's distance for the bracket and the two shelves (6.5 m drawn), the stacked levels' gap (7.5 m drawn).

### The reaches, given (2026-12-20)

The user, on the third page: trestles to "16 or so m", the stacked one too; "everything else is great"; three tracks on a trestle at most, as a preference. DECISIONS has the list. In the code (`supports.rs`): `TRESTLE_MAX` 16, `LEAN_FULL` 20 (the lean's rate is the one drawn: 0.13 at 16 m), `TRESTLE_SLACK` 2 (at 1 m the stations at exactly 16 m were refused in some seeds, the rough floor dipping deeper). The other reaches are not constants yet: they are what the choice of a support (hand-off item 3) will test against, and are listed in DECISIONS.

The yard under the limit: the tall trestle's floor is 16 m under (was 18); a stacked tower with a track along its top has its levels 4.5 m apart and its floor 2.5 m under the lowest (16.0 m), the others keep 5.4 m (15.3 m). The ladder is cut to the reaches: 35 stations (no 20 m trestle, 28 m strutted bridge, 30 m pier spans or 7.5 m stacked gap; the tower with a top track at 4.5 m).

Found on the way: a trestle frame whose cap meets rock on one side (a knob at a hollow's end, seed 24 on the ladder) was refused; the cap now lies on the rock there with a plumb post under its other end. The stacked tower still gives way to a trestle under the ridden track where the roof comes down on its top.

Checked: `every_support_stands_on_its_station` with `YARD_SEEDS=40`, on the yard (`YARD_LAPS=4`) and on the ladder (`YARD_REACHES=1 YARD_LAPS=3`): every station sound, every foot in rock.

### The choice of a support from the rock alone (2026-12-20)

Grilled (DECISIONS, "the choice of a support"): the least timber that fits; within a family the rock's detail, then the seed; where nothing fits the track may not go, and the reaches are the terrain's constraints.

Built: `minecart_gen::choose` (Bevy-free). `site(field, eval, s0, s1)` reads a stretch every metre with the what-is-around query and the supports' own probes (`ground`, `kerb_point`, `wall_side`): the part whose floor is not the ground under the rails, whether it has ground at both ends (banks), how far across it is, its deepest floor, the farthest its nearer wall gets, a column of rock inside it, and on the ground a drop beside the track, rock hanging over the drop's edge, ground under only one side of the rails. `choose(.., seed)` lists the families that fit by the reaches (constants at the top of the file), builds every member of each on the stretch (`Run::all`), drops what does not stand, and takes the family whose cheapest member needs the least timber; the seed picks the member. The rock's detail so far: posts on a ledge where rock hangs within 5 m over its edge and only there; a corner shelf, a strutted or a braced bridge only where their own members find rock (their own `sound`). Rough against squared pier is the seed's: nothing in the rock tells them apart.

The families: ledge (bare, kerb, posts); half shelf; wall (bracket, timber shelf, corner shelf); beam bridge; strutted bridge; braced bridge; trestle; rock pier (rough, squared). The stacked trestle is not chosen from the rock: it is a matter of several tracks (W4).

Measured (test `the_choice_on_the_yard`, seeds 1 to 3): on every one of the yard's 27 stations the choice is of the family the station was told (the trestle under a stacked one's ridden track; the ground for the bed, the sets and the cribs). On the ladder (`YARD_REACHES=1`, run alone) it differs only where the rule says so: the 12 m "strutted" gap gets a beam bridge (80 m of timber against 109 m), the 22 m "braced" gap a strutted bridge, and one 6.5 m wall station in one seed a braced bridge along its 44 m hall, the rough wall being past reach there.

What follows from "least timber", for the rounds that make the world: a hollow up to 44 m long with a tunnel mouth at each end is a gap, and a bridge across it takes less timber than a trestle of any height (a braced bridge about 12 m of timber per metre of track, a trestle over a 10 m floor about 27 m). A trestle is chosen in hollows longer than 44 m, or where the bridge's members find no rock.

Reaches as the chooser reads them: gaps are read up to 1 m wider than made, and a wall "6.5 m away" as made is 6.9 to 7.3 m at its farthest place along the ladder's stations, so the chooser's limit is 7.5 m as read.

The yard still tells each station its support (it is the catalogue); nothing in the game calls the chooser yet. W2 is its first user.

The user, on that consequence: the braced bridge stops at 36 m (`BRACED_REACH`; DECISIONS). Hollows 36 m and longer get a trestle where the floor is within 16 m. Shorter ones still get a bridge unless the floor is shallow: the measured timber per metre of track is about 12 m for a braced bridge, 9 m for a trestle over a 4 m floor and 16 m over a 6 m floor.

## W1 is finished (user, 2026-12-20). Hand-off to impl-w2

The user: "lets kick off the next round". The plan of W2 to W5 above stands unchanged.

**What W1 leaves you** (all Bevy-free, in `crates/minecart_gen/src`):

- `supports.rs`: every support as a `Run` over a stretch (`Run::all()` gives the beams, the feet and `sound`). Each member finds its own rock; no stick is over 12 m (`spliced`). The trestle is one formula (`trestle`, `lean_for`, `TRESTLE_MAX` 16 m plus 2 m of rough floor), the stacked trestle stands on it.
- `around.rs`: the what-is-around query. `choose.rs`: `site` reads a stretch, `choose` picks the family that fits with the least timber; the reaches are the constants at its top (beam 13 m, strutted 22 m, braced 36 m, pier spans 22 m, wall 6.5 m as made and 7.5 m as read).
- `yard.rs`: the test yard (27 stations, `--yard`, `--station <n>`) and the ladder of sizes (37 stations, pictures only: `map --reaches`, `scripts/reaches.py`, the page in `screenshots/w1b/reaches/index.html`, untracked).
- Tests: `every_support_stands_on_its_station` (run alone with `YARD_SEEDS`, `YARD_LAPS`, `YARD_FIRST`, `YARD_REACHES=1` to widen it) and `the_choice_on_the_yard`.

**What the reaches mean for W2** (DECISIONS 2026-12-20, the user: "the limits for the supports tell us the constraints for generating terrain"): wherever a track runs through a hollow there is ground under the rails, or a floor within 16 m, or a wall within 6.5 m, or the gap is 36 m across at most with ground at both ends, or a column of rock stands in it with spans of 22 m at most. W2's report "is any spot of track out of every support's reach" is `choose` returning no kind over an open stretch.

**Yours to do, in the plan's order:** read "W2: the world on paper" above and `notes/OPEN_QUESTIONS.md` ("One world" and "Left open by W1b"); grill the user (the helix, open sky, whether the R10 halls survive, how busy, and the braced-bridge question left open); then the maps and the numbers, headless. The user's goal in their words is in DECISIONS 2026-12-20: to look at any spot in the world and know from the seed what is there, and to see it come to life.

**Gotchas:** the lap of the yard is built once in a process (`use_reaches` and `start_at_station` before anything asks for it; tests that switch it run alone). Python scripts that edit notes must read and write bytes (text mode writes CRLF). Two panes share this checkout while `linux-build` lives: commit by named paths. The gate's STATUS limit is 500 characters a line.

## W2: the grill and the plan (impl-w2, 2026-12-20)

The answers are in DECISIONS ("the hollows of the one world, the helix, the first look"). In short: tame hollows from noise everywhere plus rarer big irregular caverns at sites from the seed; open sky dropped; spirals in rock, cutting partly into a cavern within limits not yet set; bridge against trestle decided from the maps.

**W2 in looks** (a pane's round ends at the first thing the user must look at):

1. **The hollows alone** (impl-w2, this pane): the field that says rock or air from the seed and the place, no track. Pictures from above and from the side of one piece of world at two or three settings, the share of air, how much of it is tame by the reaches, and the cost of building the rock. The user picks the feel of the caves.
2. **Tracks through the hollows**: junctions, solved links, the supports the chooser picks, both bridge rules counted, the spiral's limits asked; the numbers of "W2: the world on paper" above (links that cannot be solved, speeds at merges, lines in view, track out of reach).
3. Whatever the user asks to change, then go, change or stop for W3.

### W2, first look: the hollows alone (impl-w2, 2026-12-20). Built, not looked at by the user yet

**What is built** (Bevy-free, nothing in the game reads it):

- `crates/minecart_gen/src/hollows.rs`: `Hollows::new(seed, HollowParams)`, `region(lo, hi)`, `Region::sd(p)` (metres, positive in rock, with the kind of the nearest hollow), `Region::at(p)` (the kind, or rock). Four kinds:
  - **cave**: the tube round the curve where two noises are both zero, radius 2.2 to 4.5 m, in regions about 380 m across that pinch shut at their edges;
  - **cavern**: one sheet of rooms per 70 m layer of the world, floor to roof 14 m at most (`cavern_height`), steep walls, a rolling roof, rock pillars about 36 m apart, thicker at floor and roof;
  - **chasm**: a crack along the zero line of a noise seen from above, 12 m wide at most (`chasm_width`), 45 to 110 m deep, leaning a little, in bands of 180 m; it pinches shut where the line would widen into a blob;
  - **sited cavern**: two to four lobes run together with one level floor, 60 to 120 m across a lobe and about 25 to 40 m tall, one in half the cells of a lattice 520 m by 160 m (`site_in_cell`, from the seed and the cell alone).
  Three settings: `HollowParams::few()`, `some()`, `many()`. Every size and share is the pane's, for the user to judge.
- `crates/minecart_gen/examples/hollows.rs`: `cargo run --release -p minecart_gen --example hollows -- --seed 1` writes `screenshots/w2/hollows/index.html` (untracked) with, per setting, a picture from above through one 70 m layer, one from the side through a 30 m slab, a view from inside one hollow of each kind (a sketch: a lamp at the eye, no facets, no roughness) and the numbers. `--set few|some|many`, `--no-views`, `--no-cost`, `--out`. About a minute for all three.
- Tests (`hollows::tests`): a point's answer is the same from any region; every setting holds every kind and more of each from few to many; no cavern taller than its limit, no point of a chasm more than 6 m from a wall.

**Measured** (the tool, seed 1, a box 1,200 m square and 700 m deep, 2026-12-20):

| | few | some | many |
|---|---|---|---|
| Air, share of the world | 2.2 % | 3.8 % | 6.9 % |
| of it cave / cavern / chasm / sited | 0.2 / 1.6 / 0.2 / 0.1 | 0.5 / 2.7 / 0.3 / 0.2 | 1.4 / 4.7 / 0.5 / 0.4 |
| Sited caverns in the box | 3 | 9 | 14 |
| Cave, cavern, chasm: points out of every support's reach | none | none | none |
| Sited cavern: points out of reach | 29 % | 24 % | 24 % |
| Chunks (25.6 m) with rock surface, of 2,560 | 608 | 928 | 1,489 |
| Building one, average / slowest, ms | 19 / 56 | 22 / 75 | 25 / 91 |
| Triangles a surface chunk, average / most | 6,832 / 23,198 | 7,216 / 24,470 | 7,820 / 30,374 |
| Triangles if everything within 210 m were built, average | 2.5 million | 3.9 million | 7.0 million |
| Triangles if only what is within 60 m, average / most | 31,000 / 218,000 | 53,000 / 259,000 | 117,000 / 309,000 |

How "in reach" is counted: a point of air is **held** if rock is within 16 m under it or within 6.5 m beside it (99.2 % or more of every tame kind); otherwise it is a **gap** if along some line the track is held again both ways within 36 m in all (the rest of the tame kinds: a chasm through a cavern's floor, two hollows meeting); otherwise out of reach. A cave, cavern or chasm is asked with the sited caverns left out, so where one opens into a sited cavern the spot counts as the sited cavern's.

**What the numbers say, for the rounds after:**
- The tame kinds are tame as measured. A gap between two trestles (a chasm through a cavern's floor) needs a span carried by the trestle on each side: W1 has no such join.
- **The rock is the cost.** A wide low cavern is a floor and a roof: about 7,000 triangles a chunk against a tunnel's 2,000 to 3,000 (R9's figure, not re-run), and a chunk takes about four times a tunnel chunk's 5 ms (R9's figure) to build. The times were taken with every core busy and nothing optimised (no cheap bound on the noise; a chunk of solid rock costs 3.5 to 6 ms where it should cost nearly nothing). Everything within the 210 m draw distance is five to fourteen times the game's 500,000 triangle budget, so **the game can only build the hollows the track passes through or near**, not everything in range: W3 needs a rule for that (within some distance of a track, or connected to its air), and the far side of a big cavern may have to be coarser.
- The share of caverns drives it: a cavern 100 m square is about 16 chunks, about 110,000 triangles.

**Not done:** the track's own carve and the rock's roughness are not in this field (W3 joins `hollows` to `density`); the sited caverns' shape is the pane's first guess; nothing varies with depth; the settings were tuned on seed 1 alone.

### W2, first look, second page: one formula (impl-w2, 2026-12-20). Built, not looked at by the user yet

The user's answers on the first page are in DECISIONS ("one formula, hollow by region"). The four separate rules of the section above are gone from the code (the first page's pictures stay in `screenshots/w2/hollows/`, untracked; its code is commit b324144).

**What is built** (`hollows.rs`, `Hollows::ribbon_sd`): every hollow but the sited caverns is a **ribbon** of air. It lies along the surface where one noise is zero (wavelength 95 m, the world squeezed 1.5 times up and down so more of it lies flat), is as thick as its tilt allows, and spreads along that surface inside a band of a second, slower noise (to 150 m; narrow for about half its length). A point is called a cave where the band is as narrow as the ribbon is thin, a cavern where it spreads lying flatter than 45 degrees, a chasm where it spreads steeper. Rock pillars stand in the spread parts.

- **The one rule** (`tall` 18 m, `wide` 12 m): the thin dimension is capped at nine tenths of 18 m times how flat the ribbon lies or 12 m times how upright, whichever is more. So lying flat it is 16 m floor to roof at most, on edge 11 m wall to wall, and at the worst tilt about 9 m.
- **The dial and the regions** (`amount`, `amount_spread`, `amount_wave`): `few()`, `some()`, `many()` are the dial at 0.35, 0.55, 0.75; a region strays up to 0.30 either way over about 1,300 m (`amount_at`). `even()` switches the regions off, which the page does for its three comparisons.
- The sited caverns are as before, fewer (a third of the cells of a lattice 520 m by 160 m at "some").
- The tool writes `screenshots/w2/ribbon/index.html`: the three comparisons, then one map 4 km square of the world as meant (amount by region). Where a cart fits is now counted as 3 m of air overhead. `--no-wide` skips the wide map.
- Tests: the same answer from any region; the dial adds air and every kind is there; in a ribbon, wherever a cart fits, a floor is within 16 m or a wall within 6.5 m for at least 97 points in 100 (seed 11, "many").

**Measured** (the tool, seed 1, the same box, the amount even, 2026-12-20):

| | few | some | many |
|---|---|---|---|
| Air, share of the world | 1.2 % | 2.3 % | 3.4 % |
| of it cave / cavern / chasm / sited | 0.2 / 0.6 / 0.4 / 0.0 | 0.3 / 1.1 / 0.8 / 0.1 | 0.3 / 1.7 / 1.1 / 0.2 |
| Sited caverns in the box | 1 | 3 | 8 |
| Ribbon, where a cart fits: held by a floor or a wall | 100.0 % | 100.0 % | 100.0 % |
| Sited cavern: points out of reach | 24 % | 31 % | 27 % |
| Chunks with rock surface, of 2,560 | 213 | 523 | 787 |
| Building one, average / slowest, ms | 11 / 34 | 13 / 48 | 15 / 48 |
| Triangles a surface chunk, average / most | 4,640 / 20,592 | 6,207 / 30,044 | 7,463 / 31,842 |
| Triangles if everything within 210 m were built, average | 0.33 million | 1.5 million | 3.3 million |
| Triangles if only what is within 60 m, average / most | 800 / 8,400 | 20,000 / 67,000 | 42,000 / 124,000 |

Against the first page at the same names: less air (the ribbon's "many" is about the four kinds' "some"), no gaps left between two hollows of different kinds, a chunk of solid rock under 1 ms (the place gate is asked first), and about half the triangles. **One chunk in 366 differed** at "many" when deep rock was skipped by the rough distance: the skip is not safe as written and needs a true bound before the game uses it (W3).

**Seen by the pane in the pictures, for the user to judge:** the ribbons are shells of domes and bowls (a cavern on top tipping over into a chasm at its rim), so from above a cavern is often ringed by chasm; caves are long gentle strands, fewer and less tangled than the first page's; the regions show on the wide map but softly.

### W2, first look: the hollows joined up (impl-w2, 2026-12-20). Built, not looked at by the user yet

The user on the second page (DECISIONS): the ribbon is better; the caves could feel more connected, "I'll go more off your word".

**Measured first** (new in the tool, `joined`: a box 800 m square and 400 m deep in 2 m cells, flood-filled; systems under 400 cubic metres left out): on the second page at "some" 89 separate systems, the largest 32 % of the air, the median system 76 m from end to end. The user's read was right.

**Changed** (`hollows.rs`): two things cut a ribbon into pieces.
- A system of hollows ended at the edge of its place (`place_wave` 380 m). Now its **caves run on** past that edge at their least bore, out to a lower gate (`link` 0.3, a share like `amount`), and that is what joins one system to the next. Inside a system nothing changes.
- A ribbon **pinched shut** wherever its surface's noise was flatter than 0.9 per wavelength, which was often. Now 0.45 (`pinch`); at 0.25 nothing more is gained.

**Measured after** (seed 1, the amount even):

| | few | some | many |
|---|---|---|---|
| Air | 1.4 % | 2.5 % | 3.7 % |
| Separate systems in the 800 m box (of them running out of the box) | 61 (46) | 51 (41) | 42 (35) |
| The largest system's share of the air | 22 % | 78 % | 87 % |
| Air in systems over 200 m from end to end | 64 % | 84 % | 91 % |
| Ribbon, where a cart fits: held / gap / out of reach | 99.9 / 0.1 / none | 99.9 / 0.1 / none | 99.9 / 0.1 / none |
| Triangles within 60 m, average / most | 10,000 / 39,000 | 19,000 / 66,000 | 40,000 / 120,000 |
| Building a surface chunk, average / slowest, ms | 11 / 45 | 13 / 53 | 15 / 43 |

So at "some" and "many" most of the air in a neighbourhood is one system; at "few" the systems stay islands (the dial at its low end does not reach across). The price of pinching less: 0.2 % of cavern points are no longer held by a floor or a wall alone but are a gap a bridge spans; none is out of reach. The skip of deep rock still differs on 1 or 2 chunks in 366.

### W2, first look: can a track follow a cave? (impl-w2, 2026-12-20)

The user's question; the answer and the decision are in DECISIONS ("how track and caves relate"). Measured with `cargo run --release -p minecart_gen --example hollows -- --seed 1 --slopes` (about 35,000 cave points, the amount even at "some"; a run is walked the downhill way along the cave until it ends, stops being a cave, climbs, or falls steeper than 10 degrees):

| Sheet / cave flatness | Median slope | Under 4, 4 to 10, over 10 degrees | A run: median, 1 in 4 over, 1 in 10 over |
|---|---|---|---|
| 1.5 / 1 (as built) | 20 | 12 %, 15 %, 73 % | 0 m, 2 m, 12 m |
| 1.5 / 2 | 16 | 14 %, 19 %, 67 % | 0 m, 4 m, 20 m |
| 1.5 / 3.5 | 12 | 20 %, 24 %, 57 % | 0 m, 12 m, 32 m |
| 2.5 / 3.5 | 10 | 23 %, 28 %, 49 % | 2 m, 16 m, 34 m |
| 1.5 / 6 | 8 | 28 %, 32 %, 40 % | 6 m, 24 m, 54 m |

`HollowParams::cave_flatness` (1 as built) squeezes the line a cave follows; `Hollows::cave_way(p)` gives the way a cave runs at a point.

**What it means for the second look:** a link is not laid along a noise cave. It crosses caves (a window, a short bridge), runs inside chasms and caverns where there is height for its own fall (by hand, not measured: 130 m of track through a cavern 16 m tall at 7 degrees, about 800 m along the wall of a chasm 100 m deep), and through solid rock it is either a mined drift or, for some links, a **natural bore**: the link's own tunnel carved irregular and left untimbered, a cave made by the graph. How many links are natural, and how a natural bore differs from a drift in the rock, is asked in the second look and in W5 (the two looks).

## W2, first look approved (user, 2026-12-20). Hand-off to `impl-w2-b`: tracks through the hollows

The user approved the first look and said to spawn `impl-w2-b`. Read, in this file: "W2: the world on paper", "W2: the grill and the plan", then the four "W2, first look" sections (the first of them describes four separate kinds that are **gone**; the ribbon of the second page replaced them). In DECISIONS: the five entries of 2026-12-20 by impl-w2.

**What you have** (Bevy-free, nothing in the game reads it):
- `minecart_gen::hollows`: `Hollows::new(seed, HollowParams::some())`, `region(lo, hi)`, `Region::sd(p)` (metres, positive in rock; rough, not a true distance), `Region::at(p)` (cave, cavern, chasm, sited cavern, or rock), `Hollows::sites_in(lo, hi)` (the sited caverns, which the layout may aim at), `amount_at(p)` (how hollow the region is), `cave_way(p)`.
- `examples/hollows.rs`: the page (`screenshots/w2/ribbon/index.html`, untracked), the reach count, the connectivity count (`joined`), the rock's cost, `--slopes`.
- From W1: `supports`, `around`, `choose` (they read a `DensityField`, which knows nothing of `hollows` yet), `world.rs` (the jittered lattice: the pattern for junctions), `track/aim.rs` `approach` (a small exact solver), `examples/map.rs`.

**Your job: W2's second look, on paper.** Grill first (`.claude/skills/grill/SKILL.md`); these are open and the user's:
1. **Junctions and links**: how far apart, how many links down from each, how many lines in view (target zero to three, "not *that* busy"). Show it on maps before asking for numbers.
2. **The spiral's limits** where it cuts into a cavern (OPEN_QUESTIONS, "Left open by W2's grill").
3. **Bridge or trestle over a short hollow**: draw both rules on the same world and count (the user chose "decide from the maps").
4. **Which links get a natural bore** and how often (DECISIONS, "how track and caves relate").
Then build the junctions and the link solver and report the numbers of "W2: the world on paper": links that cannot be solved and why, speeds at merges, lines in view, track out of every support's reach, the cost of what is in view.

**Decided, do not ask again:** the ribbon formula with sited big caverns; hollow by region round one dial at "some"; hollows connected; open sky dropped; ride down only; tracks cross noise caves, follow chasms and caverns, some links are caves; the reaches (16 m floor, 6.5 m wall, 36 m gap, 22 m pier spans).

**Not done, yours or W3's:**
- `hollows` is not joined to `density`: the supports and the chooser cannot see a hollow yet. The second look needs at least a field that answers rock or air from `hollows` plus a link's own carve.
- Every size inside the formula and the sited caverns' shape are impl-w2's guesses, tuned on seed 1 alone; nothing varies with depth.
- How long a track stays inside a chasm or a cavern is a hand calculation (130 m, 800 m), not measured.
- **The skip of deep rock is not exact**: `Rock::classify` in the tool trusts the rough distance, and 1 or 2 chunks in 366 differ from sampling every point. It touches only the cost figures today; before the game uses hollows it needs a proven bound and a test of zero differences (W3).
- A gap between two trestles (one hollow opening under another) needs a span carried by the trestle on each side; W1 built no such join.
- The cost: everything within 210 m is 1.8 million triangles at "some" (budget 500,000), so only hollows near or joined to the track can be built; within 60 m it is 19,000 on average and 66,000 at the most. A surface chunk took 13 ms on average and 53 ms at the slowest with every core busy, unoptimised.

**Gotchas:** the tool's inside views are sketches (no facets, no roughness); the user judged the hollows from the maps and from impl-w2's numbers ("I'll go more off your word"), so measure what you claim. The amount of air is low next to the first page (2.5 % at "some"); the dial can go up. Two panes may share this checkout (`linux-build`): commit by named paths. Python that edits notes reads and writes bytes.
