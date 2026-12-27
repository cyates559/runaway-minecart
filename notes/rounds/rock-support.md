# `rock-support`: when rock may hold the track up, shown in pictures

**Where it stands (2026-12-27, 01:18, `rock-support`):** the night's job (the end of this file) is under way; nothing lands. All of it is behind switches, and without them the game is as it was. The new D is `MINECART_ROCK_RULE=bank=199,top=10,slope=0.5,rounds=5,feet=1` with `MINECART_HOLD=legs,astride,lamps`; the user rode `bank=99,top=10,slope=0.5,rounds=1`.

Counted over 14 places of their ride, 47 km of track (`examples/hanging.rs --lamps 1`):

| | Today's game | D as ridden | New D |
|---|---|---|---|
| Held by nothing, without the jumps' gaps | 0 m | 4,713 m | 99 m |
| Frames with a leg over 19 m | 16 | 56 | 0 |
| On a ridge of rock, a drop on both sides | 9,605 m | 730 m | 366 m |
| Lumps of rock that hang, dug under and round | 806 | 407 | 7 |
| More than 12 m from a lamp | 15.8 % | 29.5 % | 9.3 % |

- **The lump of note 5** is D's: in today's game rock stands there down to the ground. But today's game has more of its kind than D had. `Lumps::hanging` takes them away in the new D.
- **A jump:** supports are asked for on each side of the gap by itself; before that a bridge ran through the gap where the cart flies.
- **Tried beside it:** `MINECART_LINES=apart=2` (a line over another in fewer ways: 22.5 % of the track before, 16.4 % after, over eight places; the lines are other lines then) and `vary=1` in the rock rule (more randomness; holds the track as well as without).
- **Of the two ideas:** lines apart leaves the number of tracks as it was (67 and 69 lines over seven places) and helps very unevenly: one cave 21 to 12 %, another 25 to 24 %. More randomness in the rock is hard to see in a still picture.
- **Digging:** the hall alone is dug once for all rounds, and it stops after three rounds when nothing more is gained: 3 to 25 s a place where five rounds took 6 to 76 s beside other work.
- **The first ride from the file (26 December, 23:49, stopped by me after 5 minutes):** one place 0.1 s late, with a build of mine beside it and before digging was made quicker; the bot, which leans at no switch it need not, rode into a closed lane at 3.9 km.
- **Files:** `ride-endless-D.cmd`, `ride-endless-D-ideas.cmd` (both ideas), the page `screenshots/rock-support/index.html` (not in git).
- **The table was counted at 00:26 (14 places),** before the last change of `a5c7fa1`: `choose::open_part` bridges in two passes, and now neither ends a bridge at a jump's edge in the air (test `no_bridge_ends_in_the_air_at_a_jump`; 39 unit tests green at 00:31). Not counted again since.

### Handoff to `rock-support-b` (Opus 5.6, high effort; the brief's rule, my context was summarized twice)

**Read now:** this section, "THE NIGHT" at the end of this file, and the tell file. **Quiet on Gaia: 01:50 to 02:15** (no build, no test, no hidden game).

- **Done:** all code is in `a5c7fa1` on the branch `rock-support`, not pushed, not landed. Both ride files start `target\ride\endless-D\minecart.exe`, built from it at 00:31.
- **The proof rides (00:56 to 01:16, nothing of mine beside them) are NOT yet the ten minutes the brief asks for:** each game ran 600 s, but the bot rode into a closed lane both times and stood still for the rest. Seed 11348424088564981510.
  - `ride-endless-D.cmd`: 3.9 km in 3 min 33 s, 10 switches. `ride-endless-D-ideas.cmd`: 5.2 km in 4 min 29 s, 17 switches.
  - Both: no place late, no error; every place's rock was there 401 m or more ahead (122 m in the ride at 23:49); 170 to 260 frames a second while riding, the longest frame 27 ms; at most 3 GB.
  - Their pictures (`target/rs/ride-D`, `target/rs/ride-ideas`) are not looked at yet.
  - The lean I gave for the closed lane (`--autolean 208.5-211:0.8`, the switch at 3893 m) was read as +1.00 and the cart still went straight on. Try the other side (-0.8); in the ideas' mine the switch is at 5151 m, run time 267 s. `--restart-after` starts again after a wreck, but then the ride is not one of ten minutes.
- **Next, in this order:**
  1. Ride both files again for a full ten minutes past the closed lanes (ask the orchestrator for a window, not 01:50 to 02:15); look at the pictures.
  2. Count again: copy a new `hanging.exe` to `target/rs/hanging-run.exe`, then `MORE="--lamps 1" N=4 bash target/rs/count.sh <name> bank=199,slope=0.5,top=10,rounds=5,feet=1 legs,astride,lamps`. Correct the table here and on the page.
  3. The page, `screenshots/rock-support/index.html` (not in git, pictures in `night/`): written, but never looked at in a browser. `new-e.png` (note 9) was taken at 00:29, one build before the last. The questions are at its end.
  4. The report to the orchestrator, in plain words: both ride files, the page's file:/// link, before and after, what is not right yet.
- **Tools, in `target/rs` (not in git; a deleted `target` loses them):** `count.sh`, `pics.sh` (48 throwaway views first, or the rock is missing), `ride10.ps1` (a hidden ride; stops when the user rides), `readride.sh`, `maps.py`. `patch*.py` are used up. `old-minecart.exe` is the game the user rode.
- **Traps:** the bot leans at no switch, so it can ride into a closed lane (see the proof rides). While a pane holds a turn, programs started by hand nearly stand still: wait, do not work around it.

## The user's words (`notes/DECISIONS.md`, 2026-12-26, 19:15, 20:32 and 20:50)

After their first rides in the endless mine:

- *"my "rock as support" rule was a bit too loose... we're getting obvious rock supports everywhere"*
- *"in general I think more timbers might be better"*
- Their note at 19.0 km: *"this is what I mean about the rock supports being a bit excessive."* The picture: `X:\Games\minecart-endless-2\notes\playtest\2026-12-26_20-20-42\note-03-flown-small.png` (tracks winding along the tops of rock walls and broad ridges as tall as the hall).
- Their idea for the rule, not yet a decision: *"I definitely think the rule should be that the track can use rock to see all the way to the floor or wall of a "place" (possibly limited to some angle) ... what do you think?"* An earlier "triangle" idea is withdrawn; leave it out.
- For the pane: *"yes, set up that pane, opus high research and grill me with the first pane"*. You research and show; the orchestrator grills them with what you bring.

The rule that stands today is theirs of 2026-12-23 (`notes/rounds/W-requirements.md`, item 39): rock that carries a track goes on down below it about as far as the tallest trestle is high (16 m). Also theirs: rock carries a track at one level only; rock is never a bridge; ledges and half shelves cut for a track are wanted (items 39 to 40, DECISIONS 2026-12-22 and 23).

My reading of "see", told to them and not yet confirmed: a straight line through solid rock from the track to the place's own floor below or wall beside it, within some angle. My own thought, told to them as mine: that reading alone lets the ridges of their picture pass, since they stand on the floor; so a limit the other way may be needed (rock may stand only so high above the floor or so far out from the wall, beyond that timber).

## The job

1. **Research, by reading and by counting, no change to the game:** where and how the new mine decides that a stretch of track rests on rock and where on timber, and what leaves the tall walls and ridges of the picture standing. Say it in plain words, with the file and function. How much of the track in a hall rests on rock today, split by the kind of place (cave, chasm, shaft, tunnel ground): one line each, no more counting than that.
2. **Pictures of the user's own spot**, the same view each time: `--place -1,2,26 --seed 1424597614309102006 --views @-71.88:-2605.16:570.10:-80.98:-2605.33:574.24` (check that it shows what their picture shows; `endless-2` gave the line), and one or two more spots you find that show the matter well:
   - (A) as it is now;
   - (B) their idea in my reading: rock holds the track only where it is the place's floor or a ledge on its wall, timber everywhere else;
   - (C) the same with a low bank allowed (your proposal for the height and the angle, said in metres and degrees);
   - a fourth only if the research shows a reading of "see" that fits their words better. Say so.
   The variants live on your branch behind a switch; rough is fine where it does not change what the picture says. Timber that would be needed and cannot be built yet (too tall, no footing) is told, not hidden.
3. **A page** in your folder, `screenshots/rock-support/index.html`: first five plain lines (what they saw, why it is so, what each picture changes, what each costs them), then the pictures flipping in place, then the questions you would have me ask, each with your recommended answer.

## It ends in

That page, and a message in my tell file with what you found, what you could not do, and the questions. **No code lands.** The orchestrator looks, then grills the user.

## What has to stay true

- Their standing rules above; where a variant breaks one, say which.
- Nothing on main changes. `endless-2` is building in the game and the generation right now (round `mine-5`): your branch is yours, main's files are not.
- Generation stays free of Bevy.

## Sharing the PC

- **The user rides the endless mine from `X:\Games\minecart-endless-2\ride-endless.cmd`. While a game of theirs runs, start no build and no hidden game, and stop what runs** (a process `minecart` out of `X:\Games\minecart-endless-2\target\ride`). `endless-2` broke this once today.
- Builds through `scripts\cargo.ps1` (`notes/PROCESS-gaia.md`, "Building"); one build of the game at a time on Gaia.
- You share the weekly usage limit with every pane: commit working steps early, keep runs small.

## Read now

This file; `notes/rounds/W-requirements.md` items 38 to 40; `notes/rounds/mine-roof.md` (timber where one track runs close over another, begun and left); the part of `notes/rounds/mine-1.md` and `mine-2.md` on what holds the track up (search, do not read them whole). The panes `mine-roof` and `mine-shape` rest and know this rock: questions to them go through me.

## If it cannot be done

Bring the research and picture A, say what stopped B or C, and what you would need.

# Found (2026-12-26)

**Why the ridges stand.** `Rock::new` (`gen/mine/rock.rs`) digs a place up to six times. The first time `dig::dig` (`rock/dig.rs`) takes every 4 m lump whose loss leaves each track held by ground, a wall, a trestle or a short bridge (`Lumps::hold`). A trestle only asks for 7 m of rock under its feet (`STAND`), not for rock down to the floor, so what it was to stand on is undercut, cut off and falls away. The game's own supports then find nothing: 76 percent of the hall track at the user's spot. For the next dig all of that is `kept`: ground right up to the rails, with 16 m of rock under it (`foot`), and since rock may not hang it goes on down to the floor. That is the ridge. Leaving the rock higher for the trestles (`tall` 8 to 16) changes nothing.

**Track in halls on rock that stands there for the track alone** (the place's own floor more than 5 m under it), today: the user's cave 74 percent, the tangled cave (0,1,1) of seed 3 87, chasm (0,3,3) 42, shaft (1,1,3) 33. Tunnel ground has no hall. One place of each kind, so rough.

**The ways in the pictures**, by environment variables, in the game and the tools:

| | `MINECART_ROCK_RULE` | `MINECART_TRESTLE_MAX` | rock for the track / timber / nothing, user's spot |
|---|---|---|---|
| A today | | | 74 / 19 / 0 |
| B own floor and walls only | `bank=0,tall=70` | 70 | 0 / 84 / 9 |
| C a bank up to 10 m, 45 degrees | `bank=10,slope=1,tall=70` | 70 | 16 / 67 / 9 |
| D rock up to a trestle's foot | `bank=99,top=10,slope=0.5` | (16) | 19 / 69 / 6 |

D is the fourth reading of "see": from where rock carries something, straight down through rock to the place's own floor. It keeps the 16 m trestle and items 39 and 40; B and C break the 16 m limit (trestles to about 60 m).

**Could not do:** track with another close below it finds no room for legs (the "nothing" column; 19 percent in the shaft with D); lamps have no place on tall timber; the cost of drawing more timber is not measured. In C a lump of rock stands on the track in one chasm picture: `banked` in `rock/dig.rs` is rough and is not to be landed.

**To see it again:** `examples/rock_support.rs` counts (`--seed`, `--at`, `--each 1`). Pictures: the game with `--place -1,2,26 --over 0 --show-all --hidden --views ...`; without `--show-all` that view is empty.

# The ride with D (2026-12-26)

`ride-endless-D.cmd` starts its own copy, `target/ride/endless-D/minecart.exe` (this branch's ordinary build, not in git), with `MINECART_ROCK_RULE=bank=99,top=10,slope=0.5,rounds=1`. One dig a place: `banked` comes out the same each time. Ridden hidden from that file: the user's mine 1424597614309102006 for 1.36 km (170 s), mine 77 for a minute with pictures from the cart; no crash, no place late, about 200 frames a second on Gaia.

**Keep in mind** (the user, through the orchestrator, no picture yet): some rock felt unsupported, *"the rock didn't connect to the floor much"*. Not said of which ride. In D it can still happen: `banked` leaves out rock over a lower track, and ends a hill two lumps under the floor below its middle, so its edge can hang where the floor falls away.

## The user's ride with D (2026-12-26, 21:38:58 to 22:15:27)

1.0 km in mine 10725793620405670055, then 38.5 km in 30 minutes in mine 11348424088564981510. No place late, no error, 143 frames a second on average (worst single frame 78 ms), at most 5 GB in use. Session: `notes/playtest/2026-12-26_21-39-34` in this pane's folder (not in git). Each spot is seen again with `--place`, `--seed` and `--views`.

**Their verdict** (note 5): *"besides all the unsupported track this looks damn good"*.

| Note | Their words | What it is | From D? |
|---|---|---|---|
| 1 | *"why is the default 80% speed?"* | The new mine starts at 60 % (`PACE`, `plugins/place.rs`), from the slow test rides; they had turned it up to 100 | No |
| 2 | *"are these the only type of crossovers? I feel like the crossovers are pretty sparse so far from what I've seen"* | Only the short change between neighbouring lanes is laid (`mine/lines/road.rs`); no level crossings found in the new mine | No |
| 3 | *"unsupported track"* | A long bend hangs free over other lanes. `--place -1,0,2 --seed 10725793620405670055 --views @-173.32:-198.89:59.31:-182.67:-201.07:62.12` | Yes |
| 4 | *"more"* | A fork and both its arms, high in the same hall. `--views @-179.12:-195.01:63.18:-116.30:-160.40:81.39` | Yes |
| 5 | *"besides all the unsupported track this looks damn good"* | A track runs along above the lanes with nothing under it. `--place 0,0,1 --seed 11348424088564981510 --views @139.99:-103.29:190.56:142.75:-108.09:182.23` | Yes |
| 6 | *"couple more super long timbers"* | Single bare posts down into a cleft. `--place 1,1,2`, same seed, `--views @237.65:-170.63:241.89:237.34:-170.49:241.69` | Today's rule; likely more often in D |
| 7 | *"another long one"* | The same. `--place 3,-1,9`, same seed, `--views @751.93:-849.05:-194.74:757.80:-833.19:-192.95` | As 6 |
| 8 | *"not sure if you're aware the switches that denote the actual junction point have been removed"* | Most likely the old game's switch stand (`build_switch_stand`, `plugins/track.rs`); not found in the new mine's drawing. To be confirmed by the user | No |
| 9 | *"jumps seem pretty rare. also tracks are not supported here"* | The first lift-off of the ride, at 23.2 km (6 in all). Both ends of the gap stick out bare. `--place 5,-4,31`, same seed, `--views @1209.25:-3172.68:-658.07:1206.96:-3192.77:-684.41` | Jumps no, support yes |

**What holds a track above others** has to be settled before D goes into the game. Where the track only crosses, a bridge may do; in note 5 it runs along above the lanes, and needs timber astride them or rock beside them. A new shape, so the user designs it. That close lower tracks are the cause is read from the pictures and the earlier counts, not traced spot by spot.

**The long posts** (notes 6 and 7, and *"one long boy"* of the ride before): the 16 m limit is asked of the floor under the middle of the track only; each leg may go down `FLOOR_REACH` (80 m) by itself (`supports.rs`). Read, not traced. The mend is to hold each leg to the limit too; then some trestles fall away and those stretches need something else, so places change.

**Rock that does not reach the floor:** no note names it, but note 5's picture looking back has one: a big lump with a flat, cut-off underside hangs from the roof beside the left-hand track, some metres over the floor. Whether that is what they meant is to be asked, with the picture (`note-05-back.png`). Not traced, so not known whether D or the ordinary dig leaves it.

## For the grill: holding a track where another runs close below

Nothing here is built. "Across": the upper track only crosses the lower. "Along": it runs above it for a stretch.

| Way | For | What it costs | In the game already? |
|---|---|---|---|
| 1. A bridge from a trestle on one side to a trestle on the other | Across | Reaches 13, 22 or 36 m by its kind, and wants nearly straight track; a long or bent crossing stays unheld | Yes, all three bridges |
| 2. A rock bank raised on each side of the lower track, with a short bridge between | Across | More rock again, and a cut for the lower track to run through | The parts yes; where rock may rise is a new rule |
| 3. A timber frame that stands astride the lower track, a leg on each side and a beam over it, the trestle on top | Both | More timber close round the rider's head; over three lanes the beam gets very long | **No: a new shape, the user's to design** |
| 4. A tower beside the lower track with arms out under the upper one | Along | Needs free floor beside the lower track; at most 16 m tall; the upper track must follow the lower closely | The stacked trestle, on the test yard; the mine does not place it. Carrying only an upper track over another line's lanes may need a **changed shape** |
| 5. Arms or a shelf out of the rock wall | Along | Only with a wall within about 6.5 m | Yes |
| 6. Rock left as a shelf along the wall under the upper track | Along | More rock in the hall, only near a wall | The ledge yes; leaving rock there is a new rule |
| 7. Rock over the lower track, which runs through it in a short tunnel or arch | Both | Brings back some of the ridges, and hides the view from the lower track | The rock can do it; an arch's look is **new, the user's to design** |
| 8. Lay the lines so that none runs long above another | Along | Every place changes, and the sight of tracks over one another gets rarer | No shape needed; a new rule for the lines |

Out already: anything hung from the roof (user, 2026-12-19).

**Recommended:** across, 1 and where it does not reach 3; along, 5 near a wall and otherwise 3. So the one shape to design is the frame astride a track. How many unheld stretches each way would mend is not counted.

## The night of 26 to 27 December (orchestrator, 22:50; the user's word in DECISIONS 21:39, 22:30 and 22:45)

The user rode D for 39.5 km: *"besides all the unsupported track this looks damn good"*. Before they left: *"I like all your ideas and fixes and I'd like you to try as many of them as you reasonably can overnight. for 1. What holds a track that runs over other tracks... I would say lets try your ideas but also: maybe we can limit the track formula so that doesn't happen in as many ways and simultaneously play with the rock formula(s) too maybe... we could use more randomness like minecraft if possible anyways... everything to me is still open to being changed as long as it meets the requirments we've agreed upon"*.

**Your job tonight: D with nothing left hanging, to ride in the morning.** On your branch; **nothing of it lands** (their word: what changes the look is ridden first).

1. **A track with another close below**, your own list: a bridge where it only crosses; arms or a shelf from the wall where one is near; elsewhere a timber frame astride the lower track. The frame is a new shape and theirs to design: build it plain and rough, from the timber the game has, say on the ride file's first screen that it is a try, and show it on a page from the cart below and from the side.
2. **Their additions, tried beside it and switchable:** laying the lines so that one runs above another in fewer ways (the track formula); and the rock formula, with more randomness. Say plainly what each changes in a place, with pictures of the same spots.
3. **The long bare posts** (their notes *"one long boy"*, *"couple more super long timbers"*, *"another long one"*): every leg held to the limit, and what then no longer stands gets rock a little wider or another support.
4. **The lump of rock hanging from the roof** in their own picture (`notes\playtest\2026-12-26_21-39-34\note-05-back.png`): trace whether D or the ordinary dig leaves it, and mend it if it is D's. They said some rock *"didn't connect to the floor much"*; whether this is it is not confirmed.
5. Lamps on tall timber, so that D is not darker than today's mine, if time is left.

**It ends in:** `ride-endless-D.cmd` built anew (ridden hidden from that very file for ten minutes, with a count of how much track nothing holds, before and after), and your page brought up to date with the same spots of their notes, before and after. One or two more ride files only if a variant is worth riding by itself (for instance D with the lines laid differently): few, each named for what it is.

**What has to stay true:** the requirements in `notes/rounds/W-requirements.md` (theirs: everything else is open); a trestle 16 m at most; nothing hung from the roof; no place refused or late in your hidden rides; the same mine from the same seed.

**Others:** `endless-2` lands mends of faults on main tonight (take main under you when it does). `same-curves`, a new pane, looks into why the ride repeats the same curves and tries more variety in how a line is laid: **it owns the shapes of a line (curves, pieces); you own which lines run over which, the supports and the rock.** Where the two meet, ask through the orchestrator.

If your context is summarized twice: write where you stand at the top of this file, commit, tell the orchestrator, and hand the same job to `rock-support-b` (Opus 5.6, high effort; PROCESS, Handoff).
