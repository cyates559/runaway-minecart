# `yard-2`, the findings: the supports and the transitions between them

What a reader found in the code and the notes, 2026-12-23, for the round `yard-2` of `notes/PLAN.md`. Its recommendation (a round of its own, after the first) is what the plan does. **The plan is right where the two differ:**

- Plumb legs and the wide frame at a switch are built in `yard-2` and not at the start of `yard-1`, which keeps its plunges and lanes in rock.
- The first kilometre (`mine-3`) does not wait for this round.
- The user asked for *all* supports to hand over to one another. The count says which come first; which are left out is a question for the grill.
- "W2j" is this round's old name; `W.md` no longer holds its text.

Read on 2026-12-23 at branch impl-w2-e. Nothing was run or built. Marks: **(read)** in the code or the notes, **(worked out)** reckoned here from sizes in the code, **(guess)**. `src/` means `crates/minecart_gen/src/`.

## In short

- 15 kinds of support exist in code (`supports.rs`). The released game uses none of them. It has its own four: gravel bed, crib, tunnel set, one-storey trestle.
- On the yard the kinds stand on straight track at 3 degrees down, each alone in its hollow, with plain tunnel at both ends. So **no hand-over from one support to another in the open has ever been ridden.**
- The code already decides where each hand-over falls. It builds no joint: it puts the end of one support and the start of the next at the same point.
- No support of the catalogue has been built on a steep, banked or bending piece of track in the game.
- **A trestle's legs would lean with the slope**: 45 degrees off plumb on a 45 degree plunge. This has to be mended before the plunges are ridden over a hollow.
- Nothing carries or covers two or three tracks side by side.
- The transitions are better a round of their own, after the lanes, plunges and switches.

## 1. Which supports exist, and which the game uses

**In the game today, off the yard** (read):

| Support | Where |
|---|---|
| Gravel bed, on a piece up to 8 degrees of slope and 12 of bank | `crates/minecart/src/plugins/ballast.rs:326`; limits `src/density.rs:154-155` |
| Stringers on cribs, on any steeper or more banked piece and within 20 m of a hall | `ballast.rs:532-580`; `src/density.rs:166` |
| One-storey trestle bent, across a hall, at a pit's lip, where a crib would be over 1.5 m | `ballast.rs:665-722`, `:639-664`, `:491`; shape `src/timber.rs:95` |
| Tunnel set, in timbered stretches, under rock only | `crates/minecart/src/plugins/frames.rs:138`, `:70` |

**The catalogue** (`src/supports.rs:28-67`): bare ledge, ledge with a kerb, ledge with posts, half shelf, bracket, timber shelf, corner shelf, trestle, beam bridge, strutted bridge, braced bridge, braced bridge plain, stacked trestle, rock pier rough, rock pier squared. That is 15 kinds. They are drawn in the game only when the yard is on (`ballast.rs:679-692`, `:725`, `:762-767`).

**The chooser** (`src/choose.rs`) is not called by the game at all (searched `crates/minecart/src`). Its only user is the world on paper (`src/grown.rs:2686`, `:2772`).

**Who is not reached by the chooser:** the stacked trestle is never chosen (W1.md:251, "a matter of several tracks"). Rock piers and the strutted bridge are only chosen for a whole gap with ground at both ends (`choose.rs:861-873`; the search along an open part takes only half shelf, wall and trestle, `choose.rs:970`, and spans only as beams or braced, `:544-557`).

**Ridden against seen in pictures.** The user rode the yard on 2026-12-19. What was changed on 2026-12-20 was judged from pictures only: the one trestle formula, its lean, its braces along the track, all the reaches (DECISIONS.md:995, :1000-1033). No note records a ride of the yard after those changes.

## 2. What happens where one support ends and the next begins

### The mechanism (read)

- The chooser returns stretches laid end to end (`choose.rs:496-506`). It charges 40 m of timber for each new support, "a joint to build" (`choose.rs:761-763`). That is only a price; no joint is built.
- Its own comment says so: "how such a join is built is round W2j's" (`choose.rs:487-491`).
- Each stretch is then built whole and by itself, with its own first and last frame (`choose.rs:509-525`, `supports.rs:365-375`).
- The stringers under the rails run through on paper (`grown.rs:2961-3010`), so the rails do not break at a hand-over.
- The game can draw one kind per hollow only (`ballast.rs:683-692`). It cannot show a hand-over today.

### What that does at a joint (worked out from the sizes, not looked at close up)

1. **Two timbers in one place, at every hand-over.** The last cap of one support and the first cap of the next have the same middle and the same height (`supports.rs:317-327`, `:1029`). Faces that coincide may flicker (guess).
2. **A braced bridge misses the trestle under it.** Its bottom beams run 1.9 m from the middle, inner face at 1.75 m (`supports.rs:200`, `:792-818`). A trestle's cap and posts end at 1.35 m (`src/timber.rs:34`). The beams end 0.4 m outside the tower, held only by the bridge's own cross beam, which lies in the same place as the trestle's cap. A wider cap is missing.
3. **A beam bridge hangs under its neighbour.** Its long beams lie below the neighbour's cap, not on it, and stick 1.2 m into the next bay (`supports.rs:716`, `:723-732`, `:218`). They go through the tops of a trestle's X braces and touch a bracket's strut.
4. **Nothing says when a bridge's end stands on no timber.** An end over deep ground gets no blocking, and that is accepted when the end is on a support (`choose.rs:829-836`, `supports.rs:645-659`).
5. **A trestle's braces along the track just stop** at its last frame (`supports.rs:1477`).
6. **Banked track:** on paper the supports stand level and the banked rails are blocked up off them (`grown.rs:2965-3035`). On the yard no station is banked.

### Every pair

**Ridden** = drawn in the game and ridden. **Drawn** = drawn in pictures of the world on paper, two ends put together with no joint. **Can occur** = the chooser may give it, no picture found by me. **No** = nothing can make it today.

"Wall" means bracket, timber shelf or corner shelf. "Braced" has the forms with and without struts.

| | Ground | Ledge | Half shelf | Wall | Trestle | Beam bridge | Strutted | Braced | Pier | Stacked |
|---|---|---|---|---|---|---|---|---|---|---|
| **Ledge** | ridden | drawn | | | | | | | | |
| **Half shelf** | ridden | drawn | same | | | | | | | |
| **Wall** | ridden | drawn | drawn | drawn | | | | | | |
| **Trestle** | ridden | drawn | drawn | drawn | same | | | | | |
| **Beam bridge** | ridden | can occur | can occur | drawn | drawn | no (1) | | | | |
| **Strutted** | ridden | can occur | no | no | no | no | no | | | |
| **Braced** | ridden | drawn | can occur | drawn | drawn | no (1) | no | no (1) | | |
| **Pier** | ridden | can occur | no | no | no | no | no | no | no | |
| **Stacked** | ridden | no | no | no | no (2) | no | no | no | no | (3) |
| **Set in a drift** | ridden, in the game | no | no | no | ridden, the one-storey trestle only | no | no | no | no | no |
| **Wide set over several tracks** | no | no | no | no | no | no | no | no | no | no |
| **Wide frame under a switch's two arms** | no | no | no | no | no | no | no | no | no | no |

- (1) The search lets no bridge begin where another ends (`choose.rs:1084-1087`). The last mending pass could still put one beside another (`choose.rs:1176-1205`); rare, by reading only.
- (2) A stacked trestle turns into a plain trestle under the ridden track where the roof comes down on it (`supports.rs:1237-1252`). That is ridden on the yard. Two separate supports meeting is not made.
- (3) One stacked trestle to another: not made.
- Every "ridden" above is on straight track, 3 degrees down (`src/yard.rs:120`, `:186-228`). The ground side there is the gravel bed, faded out before the hollow, with stringers over the last metres (`ballast.rs:43-48`, `:668-678`).
- The trestle turns into the game's low bent by itself where the floor is near (`supports.rs:388-456`). That part is one support, and is ridden.
- Set to anything of the catalogue is "no" because the yard's tunnel beside a hollow has no sets (`src/yard.rs:1121`).

**Where the "drawn" pairs were seen:** the lattice's real spiral (W2-rethink.md, finding 15: ledge, truss, corner shelves, truss, beams, trestle, truss, brackets, beams); the hand-made spirals (finding 16: half shelf, brackets, beams, trestle, brackets); the ovals (W2-rethink.md:222-223, :239: ledge, half shelves, timber shelf, trestle). I looked at three pictures in `X:\Games\minecart\screenshots\w2` (`timber5\real\spiral_2`, `timber5\real_lap\oval_1`, `timber3\over60_bridges_side`). From tens of metres the changes read well; none of them shows a joint from near.

**Which leave the track unheld:** a hand-over itself does not. What was left unheld on paper is 0.17 to 0.58 percent of a ride (W2-rethink.md, table of finding 22): bends over a deep shaft, a long link over its own shaft, big caverns, bridge ends at a junction with nothing under them. That count is of the old lattice, not of the new design.

**How often a rider meets one:** 13.7 to 14.5 supports and bridges a km on the lattice, about half of them under 8 m long (same table). That is one about every 70 m (worked out). For "places with crews" it is not known: the game's chooser has not been run on that rock (W2-third-look.md, "Not in the test at all").

## 3. What the user has said

- 2026-12-20, the wish: *"the supports (wall supports, bridges, trestles) should all be able to transition to/from one another to create a more natural feel of just grabbing onto whatever is available, and I think the helix is just another track piece that would follow this rule"* (DECISIONS.md:1110). It is requirement 14 (W-requirements.md:27).
- 2026-12-20: where each hand-over falls is chosen in W2, **the timber of each join on the test yard after**, "judged by the user as the supports were" (DECISIONS.md:1111). The round is W2j (W.md:157-159): "Its own grill first; not planned further."
- 2026-12-21: *"ah I thought joins refered to track merging...whoops."* (DECISIONS.md:1192). So the word "joins" misleads the user. Say "transitions between supports".
- 2026-12-21: *"maybe the joins can be started in another pane simultaneously (but if that's more complicated I can be patient and wait for after the grilling)..."* (DECISIONS.md:1195). The answer then was to wait.
- 2026-12-22: *"we should be seeing the supports "get creative", instead of everything just being cut into rock"* (DECISIONS.md:1300); rock is not to be repeated level over level, *"we have to switch to a different type of support"* (:1302).
- 2026-12-23, on the pictures of spirals and laps: *"You definitely got creative in the pictures im seeing on the site with the spirals/laps and I like that."* (DECISIONS.md:1362). The page told them one spiral changed support 19 times. **This is the only approval that touches hand-overs, and it is of pictures.**
- 2026-12-23: transitions *"we still have to test"* *"(I believe)"*, same round or another, *"whichever is more efficient"* (DECISIONS.md:1470). They are right.
- On joints in the game that exist: *"does each transition from timber to ballast have to be a short bent?"*, *"it makes the tracks feel more segmented and makes the player a bit too aware of the track 'pieces'"* (DECISIONS.md:711). They chose a timber stack there. **This is the best guide to a good transition: it should not announce itself.**
- On bridge ends: *"the timbers aren't touching the end of the rock/cavern"* (DECISIONS.md:965). Mended with blocking; no such note after. So timber that visibly rests on nothing is a fault to this user, which is points 2 and 3 above.
- The Field Guide leaves hand-overs out until this round (DECISIONS.md:1121).

**Ridden and approved:** every support alone, with tunnel at both ends (*"I like all the supports"*, DECISIONS.md:986); bed to crib; set to hall. **Ridden, not approved by name:** nothing found. **Not ridden:** any support to any other; any support on a bend, a bank or a steep slope; the trestle as changed on 2026-12-20; any support under two tracks.

## 4. What the new track asks of the supports

### Plunges of 32, 45 and 60 degrees

**The legs lean with the slope.** A trestle's legs go "down" at a right angle to the track, not plumb (`supports.rs:1400`, `:1467`; the direction is `density.rs:316-325`). At 3 degrees nobody can see it. The user asked for plumb posts (DECISIONS.md:715), and the game's own bent is plumb (`timber.rs:86`), so the catalogue breaks a decision on any slope.

| Slope | Legs off plumb | Foot moved along, 10 m down the leg | Deepest floor really reached (rule: 16 m, 18 with slack) | One 4 m bay: down / along |
|---|---|---|---|---|
| 32 | 32 degrees | 5.3 m | 13.6 / 15.3 m | 2.1 / 3.4 m |
| 45 | 45 degrees | 7.1 m | 11.3 / 12.7 m | 2.8 / 2.8 m |
| 60 | 60 degrees | 8.7 m | 8.0 / 9.0 m | 3.5 / 2.0 m |

(worked out)

- Cribs and blocking are stacked at a right angle to the track too (`crates/minecart/src/plugins/timber.rs:146`, `supports.rs:1535`). The game has them ridden to about 32 degrees; steeper has not been seen.
- Tunnel sets also stand square to the track (`frames.rs:158-165`). In a drift that may be right: a choice for the user, with a picture.
- **At 60 degrees the chooser takes a plain timbered tunnel for a drop.** It measures plumb and calls more than 1.8 m "off the ground" (`choose.rs:40`, `:127-143`). That tunnel's floor is 0.95 m under the rails square to the track (`density.rs:394`, `:156`), which is 1.9 m plumb at 60 degrees (worked out).
- Bridges: struts go 45 degrees from the track, not from the level (`supports.rs:756-783`). At 45 degrees one pair is level and the other plumb. Lengths are along the track. A braced bridge at 45 or 60 degrees has never been drawn.
- A plunge begins and ends in a bend up or down. Bridges are refused by how far the track bends seen **from above only** (`choose.rs:157-168`), so a bridge could be laid under a lip that curves away from it.
- The least that lets the user ride plunges: put them in rock, on cribs and sets, which exist; then one over a hollow on a trestle with plumb legs.

### Banked switches

- The game's switch starts only where the bank is exactly 0 (`src/track/planner.rs:1177`). A steady slope is not refused there.
- One flat, tilted plane is good for timber: one straight cap can lie under both arms.
- Over 12 degrees of bank or 8 of slope the whole piece leaves the gravel for cribs (`density.rs:154-155`). So banking a switch changes its look at 12 degrees.
- The tunnel floor stays level under a banked track (`density.rs:314-316`). Two arms 3 m apart in one plane differ in height by 1.0 m at 20 degrees and 1.5 m at 30 (worked out). The high arm's cribs grow; past 1.5 m they become a bent. So a banked switch wants the wide frame even with rock under it.
- What the first test can do without: a switch over a hollow. On rock, both arms on cribs, the overlap is the only question of look.

### A frame under the two arms

- Today each arm builds its own timber from where the rails are 0.12 m apart (`ballast.rs:526`, `crates/minecart/src/plugins/track.rs:97`). Forks in halls are allowed (DECISIONS.md:705), so two one-storey bents stand through each other there. Nobody has noted it.
- A bent is 2.7 m wide, so two stand clear of each other from 2.7 m apart. Cribs clear from about 1.9 m.
- One frame has to serve until about 2.7 m, better until the arms are 3 to 5 m apart. With the game's 120 m arms that is 18 m (wye) to 26 m (turnout) from the split; with the new 71 m start 14 to 20 m. About 4 to 7 frames a switch (worked out, eases left out).
- Widest cap: 2.7 m + 2.7 m = 5.4 m, one stick. It needs a post under each side of each arm or three posts.
- The paper world put rock under every such place as a stand-in "until W2j designs junction timber" (DECISIONS.md:1331; `grown.rs:186-196`). Of 184 junctions 10 needed it (W2-rethink.md:232). So W2j has come to mean two things. **They should be split: the frame under two arms belongs to switches, the transitions to the transitions.**

### A set over three tracks

- Three tracks 3 m apart (DECISIONS.md:1418). With today's stance outside the outer rails (1.9 m, `frames.rs:24`) the posts stand 9.8 m apart and the cap is 10.1 m long (worked out; the design text says about 9.4 m). Under the 12 m limit, so one stick, no post between.
- A post between two lanes would have 0.8 m of free width (3 m less two half spaces of 1.1 m, `density.rs:49`). It fits, but not where a crossover passes.
- **Today's rule would remove every set there:** no set stands while a sibling track is within 5 m (`frames.rs:42`, `:57`). Without the rule three single sets would stand through each other. One owner has to draw one set.
- The rock: three ordinary timbered tunnels side by side leave about 4.2 m over the rails between two lanes, against 3.6 m for the cap's top (worked out; not tried). A carve of its own may not be needed.
- What is under them: on rock, bed or cribs. **Three lanes over a hollow have no support.** The user allows side by side in caverns too (DECISIONS.md:1422). A cap of about 8.7 m would do, on more legs. Not for the first test.

## 5. The same round, or a round of its own

**What the two share** (read; the sizes of the shares are a guess):

| Part | Lanes, plunges, switches | Transitions |
|---|---|---|
| `yard.rs`: a lap, stations, captions | a new lap, **several tracks**; the yard has one line and no switches today (`planner.rs:984-997`) | a new lap, one line; **hollows whose wall and floor change along the way**; a station's hollow has one shape today (`yard.rs:40-46`) |
| `ballast.rs` | one frame under two arms, one owner | several supports in one hollow, taken from the chooser |
| `frames.rs`, the carve | the wide set | nothing |
| `planner.rs`, the pieces, the cart | bank and slope on a switch, steep drops | nothing |
| `choose.rs` | nothing, or the 60 degree fault | first use in the game |
| `supports.rs` | plumb legs, the wide frame | the joints |

Truly shared: **plumb legs**, and **a wide cap with its posts**, which is the frame under two arms and also the head of a tower that takes a braced bridge.

What is judged differs too. Lanes, plunges and switches are judged by how they ride. Transitions are judged by looking, as the supports were.

**Recommended: a round of its own, after the first.**

1. *First round (lanes, plunges, switches):* begin with plumb legs and the wide cap, because the rest stands on them. Keep the lanes and the first switches on rock. One plunge over a hollow.
2. *Second round (transitions):* starts when those two parts are on main. Drawings first (each transition from near, two or three ways), the user picks, then one lap to ride.
3. *Then the first kilometre of the mine.* It needs both. It is the first place where the chooser decides in the game.

**Why this wastes least.** Transitions built first would be built on legs and caps that the plunges and switches then change. Doing both in one round makes one pane hold five things, and its first ride would wait for the slowest. Both at once in two panes would edit `yard.rs`, `ballast.rs` and `supports.rs` together; the drawings and the user's choice could overlap with the first round safely, the code could not.

**The order inside the transitions**, by how often the paper world had them and how wrong they look (my judgement): bracket to trestle; ledge or half shelf to bracket; trestle to braced bridge; trestle or bracket to beam bridge; timbered drift to any of them; one on a bend and one on a bank. Leave out piers, strutted and stacked: they never meet another support today.

**One thing worth a count before that round:** run the chooser over the new design's rock and list which pairs come up and how often. Then only those are built. The builder critic asked for the same run for another reason (`notes/rounds/places/critics/builder.md`, lines 24-27).


## 7. Not checked

I did not run the chooser, draw a joint from near, or test any support on a slope. Points marked worked out are reckoned from the constants. I did not count which pairs come up most; the order above is a judgement from the listed examples.
