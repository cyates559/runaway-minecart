# `rock-support`: when rock may hold the track up, shown in pictures

**Where it stands (2026-12-26, 21:40, `rock-support`):** the user looked at the page: *"I like D, timber on rock ... I would love to try D if that would be quick"*. `ride-endless-D.cmd` in `X:\Games\minecart-rock-support` rides the endless mine with D, rough; waits for their ride. Nothing lands. What was found: "Found", at the end.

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
