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
| ~~Helix core (posts inside the spiral)~~ | | | dropped by the user 2026-12-20: a spiral is an ordinary piece held by the supports above |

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

**Every page of a generator says what the thing is for, in numbers, beside the pictures**
(RETRO impl-w2 item 4): connected, rideable, in reach, cost. The user should not have to ask
"how connected are the caves?" or "can a track follow a cave?" to get a table.

Exit: the user looks at the maps and the numbers and says go, change, or stop.

### W2j: the joins, on the test yard

Added by the user's answers of 2026-12-20 (DECISIONS, "the network of track through the hollows"): supports hand over to one another along a track, "grabbing onto whatever is available". W2 decides where each hand-over falls; this round builds the timber of each join (a trestle carrying a bridge's end, brackets into a trestle, a ledge into a bridge) in `supports.rs` and puts it on the yard for the user to ride. Its own grill first; not planned further.

### W2p: pieces and junctions (proposed by the user, 2026-12-21; not grilled, not planned in detail)

After W2j and before W3 (DECISIONS 2026-12-21, "a round for pieces and junctions"). Its own grill first, each idea drawn and then ridden on the test yard's curves lap (`--curves`, W2.md "the curves to feel"), as the turns were. What is on the table:

- **Grilled ahead of this round by `impl-w2-d`, 2026-12-21** (DECISIONS, "turns and banking are one formula, a switch is a point, one description for every piece"; W2.md, "the grill on turns, banking and switches"): the first item below, the last one, and the switch as a point. What is left for W2p's grill: the pieces that turn or wait in a small space, the junctions, freer height.
- **Turns and banking as one formula.** The user: turns can be far tighter than the 18 m ridden if the bank makes up for it. Facts for the grill: every piece is already a set of rate profiles (yaw, pitch, bank) run through one integrator (`track/piece.rs`, `turtle.rs`), so "one formula" is a question of what the planner may ask for, not of new machinery; bank is capped at 40 degrees (`PlanParams.bank_max`) and the cart may tilt 50 more (`theta_curve_max`); at 20 m/s the bank that needs no tilt is 66 degrees at 18 m and 74 at 12 m. W2 measured what a tighter turn buys: layout C is 38 % in a hollow or bore at 18 m, 46 % at 12 m.
- **Pieces that turn or wait in a small space** (the pane's list, which the user liked): hairpins and switchbacks, tight spirals down a cavern, a slow stretch before a tight turn.
- **Junctions:** a double crossover; a level crossing with side routes (the user's "side channel routes", to be drawn before it is named); junctions that take lines at wider angles than a switch's 26 degrees.
- **Freer height** (drops, crests, short climbs inside a link): W2's stand-in says it brings every link home and adds splits (W2.md, "Would more kinds of piece help?").
- **One formula for all pieces instead of a list of kinds:** asked by the user as a question, not decided.

**What it touches:** W2's solver page is built from pieces, so whatever of this is decided before that page is built saves building it twice; the turn-and-bank rule most of all.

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

## The round files

From 2026-12-20 (RETRO impl-w2 item 5) this file keeps only the plan, the words, the user's decisions and the table of supports; each round's story is its own file:

- `notes/rounds/W1.md`: "W1b: what is built so far", "W1b continued", "W1a: as built", "W1 is finished. Hand-off to impl-w2". Older notes that point at those sections "in W.md" mean this file.
- `notes/rounds/W2.md`: "W2: the grill and the plan", the four "W2, first look" sections, "W2, first look approved. Hand-off to `impl-w2-b`", and what W2's panes write after.
- W3 to W5: `notes/rounds/W3.md` and so on, made by the round's pane.
