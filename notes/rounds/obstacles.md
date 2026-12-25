# `obstacles`: new things in your way, designed by the user

Pane `obstacles` (Fable 5.2, high effort; worktree `X:\Games\minecart-obstacles`, branch `obstacles`), started 2026-12-24 from `notes/rounds/two-days.md`, section "obstacles". The plan's entry is `notes/PLAN.md`, "`obstacles`. New obstacles, designed by the user".

**The rule of this round:** the look of every new obstacle is the user's. The pane brings no look of its own and none from elsewhere, writes the user's words down as they say them, and draws those. Nothing is built in the game before the user has picked from sketches.

## Where it stands

- 2026-12-24: the grill's opening and one dialog answered; the first page of sketches shown; **the user has picked** (DECISIONS, "after the first page of sketches"): everything drawn stays as variety, but for the largest boulder and rail ends bent down into the ground.
- 2026-12-24, evening: stopped by the user when the Fable credits ran out; 2026-12-25: told by the user to go on (now Opus 5.6).
- 2026-12-25: **the first step is built and can be ridden: `--lap obstacles`** ("The build", below). Not yet ridden by the user.
- 2026-12-25, night: **the damaged timber** is built, with two trestles at the end of the lap, and there are checks of what is drawn.
- 2026-12-25, morning: all of it is on main (6b1b370); the review (`review-obstacles`) is on main: `obstacles-review.md`. **Its findings are mended** but for the ones that are the user's to decide ("After the review", below).
- Next: the user's ride.

**For the user's return.** Everything picked from the sketches is in the game. Ride it with `.\scripts\play.ps1 --lap obstacles`: boulders first (three behind a buffer stop, then three with nothing before them), then what is passed on two wheels, then all in a row, then two trestles. Pictures from the game, on Gaia only: `screenshots/obstacles/built.html`. Asked of them: **what gives a boulder away that has no sign before it** (in the game's own light it is a dark smudge until one is at the lane change, too late to leave the lane); what is not as they pictured it; other kinds of warning sign; what hangs where the beam is; whether the choices under "The build" are right. **The website is untouched** (a push of `site/` needs their word). Ready for `features.txt`, under "Built, coming in the next release": *"New things in your way: boulders that crushed the rails, rails curled or snapped off, rocks that fell on the track, broken trestles"*.

- Still to hear from the user: the other kinds of warning sign; what hangs where the beam is.

## After the review (2026-12-25)

**The user's to decide, asked in the message for their return:**

- **What gives away a boulder with no sign before it.** They want a sign only "sometimes", and their rule is that everything is seen in time. Both hold only if something else shows the rock: a lamp near it, paler freshly broken rock, dust, or their own idea. No look was made up here. Until they say, bare boulders lie only at the end of the lap's first stretch, to be judged there; in the row every boulder has its stop (this pane's choice), and no mine has a boulder yet.
- **The same, less badly, for rocks on one rail:** plain from about 25 m, 1.3 s, being as dark as the bed. Paler rock would help both.
- Whether the slabs, two or three end to end, look like paving; whether the slide's big rocks are too square; how often fallen rocks come in the mines (one in about 35 km today).

**Mended:**

- **Time.** The rock is the same, bit for bit (600 lumps compared). A slab took 7 to 11 ms on the full PC and takes 2.9 (one in a hundred: 12); a small rock 0.7 in place of 1.6. The low rocks on the rail are now made on another thread as soon as the track is planned, and a piece of track further than 150 m ahead waits for them. The last 256 rocks are kept, so a crash fetches them and makes none.
- **A slide between two lanes** is refused by `Sheet::fault()`, also where the kind is left open.
- **Checks on what the game really draws and crashes into**, on this lap (`plugins/obstacles_tests.rs`): a boulder begins, ends and stands where the crash says, no rail runs through it, its steel stays off the next lane's track; the long beam under a missing rail is gone and the kept rail's is there, and no steel hangs beside a trestle; every drawn face of rock in the cart's way is met by the wreck. And `the_place_chooses_the_look`: every look comes up, none by the number of the piece. Seen to fail on the review's six planted faults and on three more (steel hanging beside a trestle, the look by the piece's number, a slide between two lanes).
- The old box-shaped spur is out of `obstacle_props`; `SPEC.md` 7.2 knows this round.

**Ridden by a bot in the hidden game** (2026-12-25, development build, full PC): the whole lap without a crash. The pieces of track that now take longest to build are those with places to change lanes, 14 to 30 ms with or without rock on them; pieces with only fallen rock take 11 to 19. That is the lanes' own cost, older than this round. Not measured: a quiet PC, a release build.

**Not mended, and why:** the fall of only 0.4 m in mine 126 (2068 m). `Segment::truncate_at` cuts what lies at the end of a way that is cut short; it is older than this round, harmless, and a change would move the mines' tracks.

## What the user has said before this round (their words, and where they are written)

Only these were put to the user as their own ideas.

- **The bite**, at a one-sided gap (DECISIONS 2026-12-18, a note at 13:01): *"I want the timber to be damaged or destroyed underneath the missing rail in this spot and I want bent segments of steel connected to the rail... like a big monster took a bite out of the whole track/frame assembly... this is more notes for a future round"*.
- **In the lanes** (DECISIONS 2026-12-23, after the first ride of the three lanes): *"Rocks. TNT. broken track... I can probably think of more as we go."* Later the same day, unasked: *"even better than TNT, a minecart  just filled to the brim with TNT"*.
- **Dead ends** (R6; `notes/OPEN_QUESTIONS-archive.md`, "Trap routes"): a Trap could end in many ways, *"a lot of different comic endings we could add later when we do more detailing"*. **The list that follows that quote in the archive (a collapsed roof, a flooded shaft, a cart graveyard, a drop into nothing) reads as a pane's, not the user's: it was not put to them as theirs.**
- **A stray minecart** (during R1; the archive, "Stray-cart obstacle"): one that crosses in front of the player's cart, or merges in and leaves by a dead end, *"it doesn't have to be a merge if that's too complex.... crossing would be simpler."* Something you slow down for; afterwards it leaves view or wrecks itself.
- **Out of the rock** (DECISIONS, after R7): *"we should attempt to work the obstacles more into the voxel system as we go, but that can be something I am more hands on with."*
- **A dead end is something placed in the way of a line**, and where a runaway cart starts (DECISIONS 2026-12-23): *"a dead end becomes something placed in the way of a track."*
- **New obstacles are to differ from what others have made** (DECISIONS 2026-12-23, "Obstacles, put right"): that is what *"stand out a bit more"* meant, not easier to see.
- **Who designs them** (DECISIONS 2026-12-23): *"I'd absolutely like to build more cute obstacles like that. I'll direct the creative process on that though, that's what the grilling is for... I just don't want to steal anyone's art"*.

## Facts for the grill (looked up 2026-12-24)

**What is in the way today** (`SPEC.md` 7.2; drawn by `crates/minecart/src/plugins/hazard_dress.rs`):

| Thing | How you get past | Hit |
|---|---|---|
| Beam high on a wall (above 0.78 m) | Two wheels, leaning away: the tub's rim swings under | Crash (`HitObstacle`) |
| Rock spur low on a wall (below 0.34 m) | Two wheels: the lifted wheels fly over | Crash |
| One rail missing, 6 to 20 m | Ride the other rail on two wheels | The wheels drop in |
| Full gap | Arrive fast enough; a lip throws the cart | Short landing |
| Buffer stop | Take the other way or lane | Crash (`HitBufferStop`); the ragdoll piles into it |
| Rockfall at a dead end | Take the other way | Crash (`HitRockfall`) |
| Runaway cart from behind | Do not stop | Rammed |

- **The moves a player has:** lean left or right (onto two wheels), brake, speed for a jump, the way taken at a switch, the lane. No duck, no jump on command.
- **Between 0.34 and 0.78 m nothing at the side can be dodged**: the tub's waist leaves no room (DECISIONS, R7). A side obstacle is low or high.
- **In the three lanes** only the buffer stop is used, with a red lantern (red always means closed), right after the place to change over (`STOPS_AT`, 40 m; the user: *"it should be like right after the switch"*). Three lanes at most. Which of the game's own obstacles work beside an open lane: `notes/rounds/yard-1.md`, second ride (missing rail: any lane; beam and spur: outer lanes on the wall's side; rockfall and full gap need work).
- **Standing rules, the user's:** there is always a way through and you see it in time to lean; an obstacle never forces a lean against a turn (in a curve it is on the outer side); on a bridge over a cavern there are gaps and nothing from the side; no Trap dead end in or within 25 m of a hall.
- **Seen in time** means `T_react` 3.0 s near the top down to 1.2 s deep, plus 0.8 s for a dodge: at 20 m/s that is 76 m down to 40 m. The fog caps a tell at 150 m.
- **An obstacle that is hit is a box in the section today** (`HazardKind::SideObstacle`, a rectangle; `Block` for a stop or a rockfall). A new shape needs its own outline tested against the leaning cart; the sketch program does that test from the first drawing (below).
- **Open, for the end of the round** (`notes/OPEN_QUESTIONS.md`): `CONTRIBUTING.md` names a new obstacle as an example of what a visitor may add. The user designs new ones themselves now: does the example stay?

**Sizes the sketches use** (all from the code; listed at the top of `scripts/obstacle-sketch.py`): rails 0.90 m apart, 0.12 m high; ties 1.3 m wide every 0.6 m; the gravel bed flat to 0.85 m and down to the floor 0.6 m under the rails; the cart 1.00 m wide and 1.10 m high over the rails, 1.30 m long (1.44 over the rim's steel), wheels 0.39 m across; timber 0.3 m square, a set's cap 3.45 m over the rails, its posts 1.9 m outside the track, a set every 4 m; lanes 2.7 m apart; the seat is the chase camera 5.8 m behind and 2.0 m above the cart.

## The grill

**Opening, in plain talk (2026-12-24).** The user was reminded of the ideas above and of what the game has, and asked: *when you picture the ride with more in your way, what do you see? Start with the one you would most like to ride first: what it looks like, where it stands, how you get past it, what happens when you hit it.*

**The user's answers (2026-12-24), word for word in `notes/DECISIONS.md`, "to obstacles, the opening of its grill".** In short:

| Thing | What it looks like | Where | Past it | Hit |
|---|---|---|---|---|
| **Boulder** | Large, different by seed, *"made to look just like the rocks and caves in the game"*; it *"tells a story of a large boulder falling hard right on the two rails"*, which it mangles | *"in the middle of the track"*; one of the things that close a whole track | Not on that track (the other lane or way) | A crash, as with the stop (the pane's reading, said in the dialog, not objected to) |
| **Warning sign** | *"of varying kinds"*, by seed and maybe depth; **the buffer stop is one of them** | *"in front of"* what closes a track, *"sometimes"* | | |
| **Rocks that fell on one side** (today's low rock) | The mine's own rock; *"it should look like rocks fell on the track one way or another"* | Where the low rock is today | The lifted wheels pass over, as today | As today |
| **The beam** | Today's until the user has a picture: *"why would someone build a platform there?"* | As today | As today | As today |
| **Mangled rail ends** | *"bent and/or broken off to the side"* | At gaps and under boulders only | | |
| **Damaged timber** | Where a gap is on timber, *"those timbers (like a trestle) look damaged along with the rail"*; earlier: *"like a big monster took a bite out of the whole track/frame assembly"* | Under a gap on timber | | |

**Two lists, the user's own structure:** what closes a whole track (a boulder, damaged track, the end of a line) and what warns of it (a buffer stop, other signs, sometimes nothing). The pane had asked about the stop as a rival of the boulder and was put right.

**Still open, to be asked:** which kinds of warning sign (a look, theirs: asked in plain talk, no answer yet); what would hang where the beam is; whether the red lantern stays on a stop that stands before a boulder (to be asked on a seat picture).

**What the sketches must leave open and show two or three ways** (their words do not say): how big the boulder is beside the cart; how the two rails under it are mangled; how far before it a stop or sign stands; which way a rail end bends (never up into the path of the lifted wheels: tested); how much of a trestle is gone under a gap.

## The sketch page

`python scripts/obstacle-sketch.py` writes `screenshots/obstacles/index.html` and its pictures (not in git), in about 6 s. No packages: the script paints flat-shaded pictures itself.

- **Three views:** `side_view` (the cart travels to the right), `front_view` (along the track), `seat_view` (the chase camera). `top_view` is there for a plan.
- **A scene is a list of solids** in the track's coordinates (x right, y up from the top of the rails, z along). The game's things are functions: `track`, `lanes`, `tunnel`, `cart(phi_deg=...)`, `buffer_stop`. An obstacle is drawn from `box`, `bar`, `prism`, `hull2`.
- **The leaning cart:** `section_test(outlines, side)` puts an obstacle's outline in the section against the cart at rest, at the 25 degrees a dodge asks for and at 40 (the wobble room), with the game's own section (`track::section`). A sketch of anything passed on two wheels shows the result.
- **`--proof`** also writes `proof-<name>.png` with the drawn-over lines plotted into the picture, so a pane can read where the labels land without a browser.
- **The base, drawn 2026-12-24:** the cart on its track from the side; from the front with the two-wheel poses; the three lanes from the seat and from the front with today's buffer stop.

### First sketches, shown to the user 2026-12-24

Everything below is on the page; each row differs only where the user's words leave something open. **Picked 2026-12-24: all of it but the 2.6 m boulder and the rail ends bent down on a gravel bed.**

| Part of the page | What differs between the sketches | Function |
|---|---|---|
| The boulder: how large | 1.5 m across and 1.0 m over the rails; 2.1 and 1.6; 2.6 and 2.3 (the most a lane takes: the next lane's cart, leaning toward it at 40 degrees, still clears it, by the number in the caption) | `boulder`, `boulder_track`, `beside` |
| The boulder: the rails | driven into the bed; snapped with the ends sprung up; one torn off and thrown aside, the other humped | `boulder_track(mangle=...)` |
| The boulder: seed and facets | four seeds; facets every 0.8 m (the walls' own) or every 0.5 m | `boulder(cell=...)` |
| What stands before it | nothing; the buffer stop with its red lantern 5 m before | `buffer_stop` |
| One rail missing: the ends | bent down; curled off to the side; broken off with the piece lying beside the track | `gap_track`, tested by `lifted_clear` |
| A gap on timber | the stringer gone and the ties snapped; the two bents under the gap also lose their cap end, the top of a post and half a brace; the same with the ties' broken edge in four round bites | `trestle_gap` |
| Rocks that fell on one side | a slide from the wall; a handful from the roof (could lie in any lane); one slab | `fallen_rocks`, tested against the cart at rest, at 25 and at 40 degrees |

- **How the boulder is made:** `lattice` is the game's own way of cutting rock (`mesh.rs`, the lattice style: only whether a grid point is rock counts, the surface cuts the tetrahedra's edges in the middle), on a lump from the seed whose grid is turned any way, since it tumbled. A lump is kept in one piece and set to its stated size. In the game this would be a mesh made once per boulder by `minecart_gen::mesh`, with the rock's own shading.
- **An earlier decision it must not undo** (DECISIONS 2026-12-18): loose rocks were taken out because they were *"square blocks"* that *"don't fit with the world"*. A boulder cut like the walls is the answer to that; a box is not.
- **What the pane did not do:** it did not open the two photographs (the browser tool asked the user to choose a browser first); the steel is drawn from their words.
- **Looked at as pictures by the pane:** every figure. Mended on the way: boulders in several pieces, boulders not of their stated size, rocks that seemed to float (each is now the top of a lump half in the ground), a dark patch where two timbers shared a face.

### To ask the user after they have looked (no dialog before)

- The boulder: which size or sizes, which of the three rails, which facet size.
- Whether a buffer stop before a boulder keeps its red lantern, and how far before it stands.
- The kinds of warning sign (theirs to describe).
- Rail ends at a gap: which, or a mix by seed.
- The timber: which of the three, or by seed.
- The fallen rocks: which story or stories; whether the loose ones may lie in a middle lane.
- What would hang where the beam is.

## The build

**`--lap obstacles`**: three lanes, three stretches. (1) Six boulders, each alone: small and large by turns, the rails under them three ways, the first three behind a buffer stop, the last three bare. (2) What is passed on two wheels, each alone: a rail curled aside, a rail broken off, loose rocks, a slab, a slide from the wall. (3) All of it in a row. Then two trestles, a low one of the game's own and a tall one of the catalogue, each with three missing rails, the timber under them damaged the three ways.

| Part | Where | What it does |
|---|---|---|
| The rock | `minecart_gen/src/rocks.rs` | A lump from a seed, cut by the walls' own rule in the walls' own 0.8 m cell, in one closed piece, of exactly the size asked for. About 2 ms each |
| What lies on a lane | `track/sheet.rs` (`Closed`, `InWay`), `track/planner.rs` (`lane_stops`) | A sheet says it; the planner makes hazards of it |
| The look | `track/graph.rs`: `Hazard.look`, `look_of` | 0: by the seed and the place; a lap can fix it |
| The drawing | `hazard_dress.rs` (`boulders`, `bent_rails`, `fallen`), `track.rs` | Rails bent along a line with their own section; rock faces in the walls' colour |
| The timber under a missing rail | `minecart_gen/src/bite.rs`; drawn by `Wood` in `ballast.rs`, splinters by `timber::draw_broken` | Takes any beams and gives back what is left: the long beam gone from 0.9 m before the gap to 0.9 m past it; the cap snapped past the middle, the post a stump, half of the braces that hung on it; the ties' edge in round bites. A frame that carries other tracks too stays whole. No lamp stands on a lost side |
| The crash | `derail.rs` | The rock that is drawn is the rock the wreck hits |

**Choices of the pane, to be told to the user:**

- The cart crashes where a boulder's rails leave their line, up to 3.6 m before the rock; the wreck then runs into the rock.
- A stop before a boulder stands 5 m before it and keeps its red lantern.
- The bent ends lie inside the gap, so the rail one rides is true right up to it.
- The low rock in today's mines is now fallen rocks too, one of the three stories by place. The tracks are the same as before.
- Today's mines get all of it too, where a missing rail lies over a trestle or a timbered piece; which damage is by the place.
- On timber no broken length of rail lies beside the track: there is no bed for it.
- Only the walls' own facet size is built, not the finer one of the sketches.

**Checks:** `rocks::tests` (size, one closed piece, faces outward, the same by seed); `sheet::tests` (a thing at a bad place is refused); `gen/tests/obstacles_lap.rs` (each thing is drawn once and met where it is drawn); `sim/tests/obstacles_lap.rs` (riders who choose an open lane and lift their wheels come through in both roll modes; one who sits still hits the boulder; one who never lifts comes off at the first missing rail). In a row the places to change over were 110 m apart at first: a rider who leaned early was still coming down from two wheels and tipped over. They are 120 m apart now.

Of what is drawn (`hazard_dress::tests`, on pieces of six mines): every face of the rocks on one rail is clear of the cart at any roll from 25 to 40 degrees, and there is rock in the way of a cart on four wheels all along, with no bare stretch as long as the cart; bent rail ends are clear of the lifted wheels from 15 degrees on; a boulder and its rails leave the next lane free for a cart leaning toward it. **It found a fault in what had landed:** some slabs did not reach the rail as drawn, so a rider crashed into rock that was not to be seen; a few were a knob over the rails with a broad shelf at rail height that touched the leaning cart. Which rocks lie where is now in `minecart_gen/src/fallen.rs`: placed by the part that shows, the shelf cut off, and a lump that comes to the cart with only a corner made again from the next seed (eight tries at most). `fallen::tests` look at 150 slabs and 40 of each other kind: at most 1.1 m with nothing to hit, 0.5 m past the ends, no touch on two wheels. Faults planted to see the checks fail: a boulder 0.8 m to the side, a rail curled inwards, the long beam left whole. `bite::tests`: nothing left where the bite is, both feet stand, the other side untouched. The fault hunt excuses a post or brace only if its end is one of the broken ends drawn.

**Station numbers:** on a lap with both stations and marks (this one is the first) they now share one row of numbers, so `--station` finds each.

**Seen as pictures** (`MINECART_SHOTS`), not in the game's window: all six boulders, both rail ends, the three falls of rock, the three damages on both trestles.
