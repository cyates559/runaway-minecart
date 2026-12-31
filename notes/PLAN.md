# The plan: every round that is left, in order

Written by `impl-w2-e` on 2026-12-23, after the user's yes to the mine of the films (DECISIONS, that day): *"we should take a second to look a the whole plan and update it, then write handoff(s) so that other panes can start"*. It replaces W2 to W5, W2j, W2p, R10.6 to R10.10, T1 and R12; the last table says where each went.

- **What the mine is:** `notes/rounds/W2-third-look.md` (the design, "places with crews").
- **What every round must keep:** `notes/rounds/W-requirements.md`.
- **Everything promised and not done, with its source:** `notes/rounds/plan-audit.md`. Whoever writes a round's hand-off goes through the rows of its kind; without a hand-off the round's pane does, before its grill.
- **The player's version** is `plan.txt` on the website (`site/index.html`). Whoever finishes, adds, drops or moves a round changes both in the same commit.

The user fixed the first step and left the place of the support transitions to the pane. The rest was the pane's proposal; the user looked at it and said yes to the order the same day.

## The order

| Step | Main folder (the user's shortcut starts it) | Beside it, in its own folder (its pane says how to start it) |
|---|---|---|
| 1 | `yard-1` Plunges, lanes and switches: **done 2026-12-23** | `mine-1` The mine's tracks: **done 2026-12-24** |
| 2 | `yard-2` Supports that hand over: **done 2026-12-24** | `mine-2` Rock and timber: **under way** |
| 3 | `mine-3` The first kilometre | `obstacles` New obstacles, designed by the user |
| 4 | `mine-4` Every switch works | `sound` Sound |
| 5 | `mine-5` No end | nothing on this PC |
| 6 | `mine-6` What happens on the way | `mine-7` The crews |
| 7 | `mine-8` The new mine becomes the game: **released as v0.6.0, 2026-12-30** | nothing |
| After | `regions`, `carts`, `menus`, `gems`, `polish` | `guide` The Field Guide catches up (any time after `yard-2`) |

The rounds on the right need the user too: with two panes, step 1 is two grills and five rides. With one pane at a time: `yard-1`, `mine-1`, `mine-2`, `yard-2`, `mine-3`, then on as above.

## How the rounds run

- **One pane builds what the user rides next; at most two more work beside it** (agreed with the user 2026-12-25, after a night with up to fourteen; it was one more until then). The `orchestrator` gives out the jobs. They share the PC and may share a usage limit. If it runs short, the main folder goes first.
- **A round ends in something the user rides or looks at**, and is finished when they say so. They judge by riding and looking, not by counts.
- **Every round opens with its own grill.** Its open choices are listed here and in `notes/OPEN_QUESTIONS.md`; numbers here are proposals unless a line says the user chose them.
- **The look of anything new is the user's.** Ask, and draw what they describe (DECISIONS 2026-12-23).
- **The new mine is the game and the download since v0.6.0** (`mine-8`); `purge` took the old one out (47da45ec, 2026-12-30). What is left of steps 3 to 6 comes after it: the walls and the floor of the big rooms (`rounds/wall-and-floor.md`), more obstacles and difficulty by depth (`mine-6`), the crews (`mine-7`), `sound`. Before that: (The pane's proposal. Sound or new obstacles could come out in today's game before that: ask the user when such a round is done.)
- A file has one owner at a time. `gen/lib.rs`, `plugins/mod.rs` and `main.rs` may get one line from each pane: land small and often.
- Before any pane starts, the user names its model and effort level (PROCESS, rule zero). For now they want **Opus for every pane** (2026-12-23), to try Opus 5.6 and to save tokens. Suggest that, and still ask.

Paths below: `gen/` is `crates/minecart_gen/src/`, `app/` is `crates/minecart/src/plugins/`, `sim/` is `crates/minecart_sim/src/`.

---

## Step 1

### `yard-1`. Plunges, lanes and switches on the test yard (done 2026-12-23)

**What came out of it:** `notes/rounds/yard-1.md`, last section, "The round in short".

**Goal.** Ride steep plunges, change lanes between tracks side by side, and find out how tilted and how steep a switch may be.

Three rides, in this order. The whole hand-off is `notes/rounds/yard-1.md`.

1. **Plunges** of 32, 45 and 60 degrees.
2. **Lanes:** three tracks side by side under one timber set, many places to change over, and one placeholder in the way, a buffer stop that closes a lane (the user, 2026-12-23; the variety comes with `obstacles`); one stretch easy, as near the top, one hard, as deep down.
3. **Switches** on growing banks and growing grades.

**Greatest risk.** In today's code the tracks form a tree, so two lanes cannot run together again. There is a way round it that nobody has tried. The lanes begin with that test: two bare tracks and one change of lane.

**Done when** the user has ridden all three and said which plunges stay, how close together the things in the way may come in the lanes, near the top and deep down, how far a switch may be banked, and whether its grade needs a limit.

### `mine-1`. The mine's tracks

**Goal.** The tangle of the films, laid with the game's own track, so that every line can really be ridden.

The whole hand-off is `notes/rounds/mine-1.md`. Two parts:

1. **A ride first:** one line that nobody picked, 870 m and about 48 seconds, in a plain tunnel, as a lap of the yard. Its pieces are ready. The test mine winds more than twice as much as today's game (about 1,250 degrees a km against 520). The user liked it on film and has not ridden it. If it is too much, places get larger and get a limit on winding, or lines cross them, and only this round is done again.
2. **The generator on real bend shapes:** places, doors, strangers' lines, links, and the moments that are made of track: plunges, spirals and laps round a shaft, jumps, crests, humps, small drops, a drop into a tight curve. Average speed by depth; a choice as often per metre at every depth, and no more track further down (the user, 2026-12-24).

**It ended in** films from the cart and three laps. The ride through one rough open cave was left out on the user's word (2026-12-24): `mine-2` ends in one with real rock.

**Greatest risk.** Too few choices: with real switches the test had half as many. A count shows it before any rock is dug.

**Beside** `yard-1`: it owns new files only.

---

## Step 2

### `yard-2`. Supports that hand over

**Done 2026-12-24**, all of the list below but the count (2.), which waits for `mine-2`. The game's own halls do not use the transitions yet: which support stands where is `mine-2`'s.

**Goal.** Ride along track where one support becomes the next, and nothing looks cut off.

**Why its own round** (the user: *"whichever is more efficient"*): it is judged by looking and the first step by riding; the two share little code; and both at once would edit the same timber files. The user was right that it is untested: every support has been ridden alone, with tunnel at both ends, and no change from one support to another has ever been ridden.

**Builds**, in this order. The hand-off: `notes/rounds/yard-2.md`. Details with file and line: `notes/rounds/yard-2-findings.md`.

1. Legs that stand plumb on a slope. Today they stand square to the track, 45 degrees off plumb on a 45 degree plunge. Then a plunge over a hollow.
2. A count, as soon as `mine-2` has run the chooser over its ten places: which changes of support come up, and how often. The common ones are built first. The user asked for all of them, so the grill settles how far down the list to go.
3. The timber of each change, drawn from near in two or three ways for the user to pick.
4. One wide frame under both tracks of a switch until they part, and under three lanes over a hollow.
5. A lap: each change by itself, then all of them in one long hollow, one in a bend and one on a bank.

**What makes a good one**, in the user's words: the supports *"should all be able to transition to/from one another to create a more natural feel of just grabbing onto whatever is available"*; and of a joint they disliked, *"it makes the tracks feel more segmented and makes the player a bit too aware of the track 'pieces'"*.

**For its grill:** the look of each change; a track crossing under a trestle, and a trestle joining a taller one (both the user's questions); whether sets on a steep drift stand plumb or square to the track. Say "transitions between supports", not "joins": the user took that word for merging tracks.

**Greatest risk.** Support changes so often that the track looks patched. One long mixed hollow with plain ends shows it before any joint is modelled.

**The user wants to see here how well Opus handles supports compared with Fable**, which built most of the ones in the game (2026-12-23). Put the new timber beside the old in the pictures and in the lap.

**Done when** the user says which transitions stay, no timber stands in a cart's way and none ends in the air.

### `mine-2`. Rock and timber

**Goal.** See the caves of the mine as the game draws them, looking out from the cart.

**Builds**
- The rock dug last, as one source that answers the mesher (`Field`, `gen/mesh.rs`) and the support chooser (`Rock`, `gen/supports.rs`).
- Rock in the game's own style in place of the test's 4 m lumps. Between two big caverns a small natural cave: uneven, with a pocket or a second way round.
- **A quarter to a half of a ride in big hollows** (the user's hard requirement), counted by what you see on the screen. The test reached a quarter; with more digging a half, but with more track held by nothing. The two are solved together.
- A plain timbered drift with the game's own sets. Now and then a window: a drift whose wall is open onto the cave beside it (the user's choice).
- The stacked trestle where lines run one above the other, three tracks at most (the user's choice; the chooser never picks it today).
- Rough lamps along every line, other people's too, as in the films. A track nobody can see is no mystery.
- One place as a lap of the yard, so that it can be ridden.
- Digging stops where what is seen from the rails reaches the triangle budget, not at one fixed size. Only rock that can be seen from the rails is built.

**The user sees** four stills of four kinds of place, without captions, then rides slowly through one place in the game, however rough.

**For its grill:** the look of the rock. Of the films the user said they *"look" awful ... (like the way the switches meet, the rock, etc)*.

**Greatest risk.** Far more timber than the test showed, or track that nothing holds: the test counted rock up to 4.2 m under the rails as ground, the game counts 1.8 m. The game's own chooser, run over ten places before any picture, shows it. What the user has offered for it: ledges and shelves that the track cuts, rock piers it brings, a trestle of 18 to 20 m, a short helix core (`W-requirements.md`, 12 and the freedoms).

**Done when** the hard quarter is met, nothing in the stretch shown is unheld, what is in sight fits the budget, and the user says the look is right or what to change.

**Needs** `mine-1`. It uses the support chooser as it is and picks up the transitions when they land. It deletes the test mine (`notes/rounds/places/`) once the game digs and draws what that did.

---

## Step 3

### `mine-3`. The first kilometre

**Goal.** Ride through two caverns and what lies between them, with other people's tracks above and below you.

**Builds**
- A start option that loads two places and the door between them.
- Strangers' tracks, drawn, carved and lit, not yet ridden.
- One stretch of lanes as ridden in `yard-1`, and a few of the game's own obstacles.
- Notes and replay by position, since a route of switch letters no longer finds a spot (the old `gen/replay.rs` went in `purge`; its probe is in git at 9cf27e6a, so this starts anew).

**The user rides** a kilometre twice: one the pane picked and one it took blindly, and it says which is which. The ride comes before any map.

**For its grill:** may the way be fixed, with switches that are drawn but do nothing yet, except in the lanes? (Recommended: yes. It puts the caves under them one round sooner.) Do today's great halls and sky cuts go with the old mine?

**Greatest risk.** It does not feel like the films. Do the caves look big, are the strangers noticed, does it feel like going round in circles, does it feel like a grid (*"I would have to see that in person"*)? **This is the planned point to change the design or stop.**

**Done when** the user says go on, change, or stop.

**Needs** `mine-2` and the lanes of `yard-1`. It does not wait for `yard-2`.

### `obstacles`. New obstacles, designed by the user

**Goal.** More kinds of things in your way, thought up by the user: *"I'd absolutely like to build more cute obstacles ... I'll direct the creative process on that though, that's what the grilling is for... I just don't want to steal anyone's art"*.

**The grill comes first and is most of the round.** It opens with the user's own older ideas: a track with a bite out of it (*"like a big monster took a bite out of the whole track/frame assembly"*), comic endings for dead ends, obstacles that grow out of the rock, bent rails and broken timber. The pane draws their words and brings no look of its own and none from elsewhere.

**Also here:** the mix in the lanes. `yard-1` closes lanes with one placeholder, a buffer stop; the user wants *"more randomized options"* there later. Their first ideas for it (2026-12-23): *"Rocks. TNT. broken track..."*, and better than plain TNT, *"a minecart  just filled to the brim with TNT"*. Which of the game's own obstacles work beside an open lane is in `notes/rounds/yard-1.md`, second ride.

**The user sees** sketches first, then rides each obstacle on the yard's lanes, alone and in a row.

**Greatest risk.** One that looks good and cannot be dodged fairly. Its outline is tested against the leaning cart from the sketch on.

**Needs** the lanes of `yard-1` to stand on. Nothing waits for it, so it can start whenever the user feels like designing.

---

## Step 4

### `mine-4`. Every switch works

**Goal.** Choose your way through the two caverns, and end up on a track you saw from another one.

**Builds** the net: what the cart may ride is worked out two choices ahead, each real track is drawn once, and nothing is walled up behind you. Rails where lines run together. Level crossings, drawn.

**For its grill:** junctions at wider angles (a pane's idea); level crossings where either line may have a connecting curve onto the other (the user's drawing, 2026-12-23; one curve is ridden in `yard-1`, at any angle from 40 to 90 degrees); how a three-way merge reads at speed.

**Greatest risk.** Two ways to the same track, which today's graph would hold twice. `yard-1` meets this first, with the lanes.

**Done when** a driver program has ridden every line of the two places and the user has reached one place by two ways.

### `sound`. Sound (was R15)

**Goal.** Hear how fast you go and how close you are to tipping (SPEC R15).

It needs nothing from the new mine and changes every ride after it, so it can run beside any round. Bevy's sound is switched off in the game's manifest; switching it on rebuilds Bevy once in every folder.

**For its grill:** what the wheels sound like; sounds made by the program or recorded; whether a big cave echoes.

**Done when** the user has ridden with it and says it is right.

---

## Step 5

### `mine-5`. No end

**Goal.** Start at the top and ride down for as long as you like. And the user's first goal: pick any spot, and the same mine is there however you get to it.

**Builds**
- Places worked out ahead of the cart on spare threads; rock and track built by what can be seen, and let go behind.
- The top of the mine: in theory endlessly many starting points, of which the player uses the default one, for now; the others need not work yet, and nothing has to lie side by side there (the user, 2026-12-26). The first minute is the same mix as later, only easier.
- The same mine from one seed on every machine and by every way to a spot, checked by a fingerprint on Windows and Linux.
- The runaway cart that comes when you stand still, carried over.

**For its grill:** what the start looks like (does the opening drop stay?). Whether the user wants to start at a spot they pick, to see their first goal for themselves. And whether places are always made fresh, or laid from some hundreds made beforehand: that removes the slow worst case, but you would now and then meet a place again, against *"never the same mine twice"* (SPEC section 1). Recommended: fresh, with the prepared ones as the way out.

**Greatest risk.** Not smooth. In the test a place took about half a second to work out and more than 20 at worst, and one place has more rock than the whole triangle budget. A driver program rides a hundred seeds before the user does.

**Done when** a ten minute ride from the top (still almost without obstacles) has no hitch the user notices and does not feel like a grid, no line ends ahead of the cart on any seed tried, the fingerprint is the same on both machines, and a build has run on another of the user's PCs.

**Alone on this PC:** smoothness cannot be judged while another pane builds.

---

## Step 6

### `mine-6`. What happens on the way

**Goal.** Obstacles, gaps, jumps and lanes all through the ride, harder the deeper you are.

**Builds** obstacles laid last, the user's new ones too, clear of switches and seen in time; difficulty by depth in place of distance; blockages only behind a choice; the mix as the user hears it: *"the whole ride I'm encountering occasional or sporatic obstacles, jumps, sharp turns, decision points, an occasional level crossing"*.

**The user's standing rules hold** (DECISIONS 2026-12-16 to 18): an obstacle never makes you lean against the turn; on a bridge over a cavern there are gaps but nothing from the side; a dead end is as short as it can go, and never inside a hall.

**For its grill:** how many jumps (tabled by the user until there are more obstacles); blockages per seed or per run; what a safe, rich, fast or trap way is when a line has several ways in; how the score counts a line that comes round again.

**Greatest risk.** Unfair at the speed you arrive with, now that you may arrive by several ways or straight off a plunge. The driver program tries the slowest and the fastest arrival first.

**Done when** the user recognises the ride they described.

### `mine-7`. The crews

**Goal.** Tell by looking whose ground you are in, and whose track that is across the cave.

**Builds** a few crews that come back, each with its own timber colour, set and lamp; a line keeps its own crew's timber in a cave it shares with others. The two looks, timbered drift and natural hollow, and how one turns into the other. Real lamps, and enough light to see a stranger's track.

**For its grill:** the look of each crew. ("Timbered country", patches over a third of the world, was dropped on 2026-12-23: crews that timber their tunnels take its place.) The colour says whose a track is and never which is yours (the user turned that down 2026-12-19).

**Greatest risk.** Places still look alike: in a blind test on the test mine a critic named the kind right 12 times in 24. `mine-2`'s four stills show it early.

**Done when** the user rides from one crew's ground into the next and says which is which.

**Beside** `mine-6`: that one lays, this one draws.

---

## Step 7

### `mine-8`. The new mine becomes the game

**Goal.** The download is the new mine.

**Builds** the change of the default, a lower resolution while fullscreen (a goal; user, 2026-12-30: they test on the MacBook on vacation), (done), the time-speed line and its controls out of play and into the F2 panel, "Fullscreen" kept over a restart on the Mac, a last pass over the user's notes, the Windows, Mac and Linux builds, and the website's lists. The old generator is taken out after the release is approved, not before.

**Greatest risk.** It runs badly on an ordinary PC. `mine-5` is not done before a build has run on a second one.

**Done when** the user says it is better than v0.5.0.

---

## After the release

**First: `purge`** (done 2026-12-30, not ridden by the user; `rounds/purge.md`) (user, 2026-12-30): a review of the whole codebase for code to throw out, consolidate or optimise, the old generator with it. The game works the same as before; faster is welcome.

| Round | What it is | Changed since it was planned |
|---|---|---|
| `regions` | Stretches of mine with their own rock, light and fog (SPEC R11) | They come from the place and the depth, not from the distance ridden. The habits of the track belong to the crews. "Sunlit quarries" are dropped (the user, 2026-12-23). Each region's own sound comes with it |
| `carts` | Other carts on the other lines, *"possibly even piloted by other players, and yes to collision as well"* | New. Takes over R10.10 (the runaway from behind a blockage) and the stray cart. *"I don't know the details yet"*: its grill is most of the round |
| `menus` | Menus, seeds you can type, high scores (SPEC R14), and game modes | (The pause screen has its Windows XP look since 2026-12-25, `rounds/menus-xp.md`.) With the attention-span mode the user definitely wants: long calm, then a burst. A score keeps the version of the mine it was made in |
| `gems` | Crystals to pass close to (SPEC R13) | "Richer branches" become richer lines or places. Their chime comes with them |
| `polish` | Dust, drips, camera shake, settings, key bindings (SPEC R16) | With the user's older wish: a cart that stays whole until the crash breaks it. (Their other one, more camera options, is being built by `impl-camera` since 2026-12-25, `rounds/camera.md`) |
| `guide` | The Field Guide catches up (website, Opus) | Lanes, plunges and strangers' lines are missing (crews wait for `mine-7`); five drawings no longer match a decision (`plan-audit.md`, "Field Guide"). Transitions between supports were held back for it until `yard-2` |

---

## The ride in the user's words, and the round that brings each part

The ride is in DECISIONS, 2026-12-23.

| Part of the ride | First ridden in |
|---|---|
| Tracks side by side under one timber set, crossovers, obstacles, easier or harder by depth | `yard-1`; in the mine from `mine-3` |
| A solo timbered section | `mine-2` |
| An open cave with tracks above you that you did not come from, and tracks below with no way you can see | `mine-1`, rough; `mine-3` |
| Over and under other tracks, and under track you were on | `mine-1`; `mine-3` |
| From one big cavern to another through a small natural cave | `mine-3` |
| Plunges, jumps, sharp turns | `yard-1` (plunges); `mine-1` |
| Decision points, an occasional level crossing | `mine-4` |
| Obstacles now and then, the whole way | `mine-6` |
| Areas that differ | `mine-1` (how the track lies); `mine-7` (who built it) |
| The same mix at every depth, only harder; as many choices per metre, no more track | `mine-1`; `mine-6` |
| Every line works, however odd its route | `mine-4` |

## Where the old rounds went

| Old | Now |
|---|---|
| W1, W2 | Finished; W2 with this plan |
| W2j, "joins between supports" | `yard-2`; the frame under a switch's two tracks too |
| W2p, pieces and junctions | Turns and bank were settled 2026-12-21. Double crossover: `yard-1`. Connecting curves at a level crossing: one ridden in `yard-1`, built in `mine-4`; wider angles: `mine-4`. Freer height, a slow stretch before a tight turn: `mine-1` |
| W3, one line in the game | `mine-1`, `mine-3`, `mine-5` |
| W4, merges, splits, blockages, line starts | `mine-4`, `mine-6`; line starts in `mine-1`; the runaway from a blockage in `carts` |
| W5, the two looks | `mine-2`, `mine-7` |
| R10.6 to R10.10 | `yard-2`, `mine-2`, `mine-7`, `carts` |
| T1, track variety | Switches: `yard-1`, `mine-1`. Stretch character: `mine-1`, `mine-7`. Combined pieces and more variation among the pieces: `mine-1`. Obstacles out of the rock: `obstacles` |
| R11, R13, R14, R15, R16 | `regions`, `gems`, `menus`, `sound`, `polish` |
| R12, phantom tracks | Gone: every line is real and can be ridden |

## Kept for later, in no round

- Several starts and playing together. `mine-5` makes the mine the same on every machine, which it needs.
- Music, a daily seed, mobile, a rider, ore that spills, rock that breaks, leaning forward and back (SPEC section 17).
- A turntable, collapsing trestles, a pure speed run (T1's experiments, never promised).
- Open sky was dropped by the user on 2026-12-20, who has ideas for it that nobody has heard.
