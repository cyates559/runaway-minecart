# Audit: everything promised and not done (2026-12-23)

Made by a reader for `notes/PLAN.md`, when the plan was written. **A snapshot: it is not kept up to date.** A round's pane reads the rows of its kind before its grill, so that nothing the user asked for is forgotten. Lines about stale notes (section 10) were mostly mended the same day.

| Its word for the round | The round in the plan |
|---|---|
| Yard | `yard-1`, `yard-2`, `obstacles` |
| Paper | `mine-1`, `mine-2` |
| One stretch | `mine-2`, `mine-3` |
| Endless | `mine-4`, `mine-5` |
| Hazards | `mine-6`, `obstacles` |
| Look | `mine-7`; what concerns the rock itself, `mine-2` |
| Start and score | `mine-5`, `mine-6`, `menus` |
| Other carts, Biomes, Gems, Menus, Sound, Polish | `carts`, `regions`, `gems`, `menus`, `sound`, `polish` |
| Housekeeping, Later features, Release | `guide` for the website's drawings; `polish` and `mine-8` for the rest |

Read for it: the notes, the spec and the website's feature list. No program was run. "Not built" means that the notes say so; I did not search the code for every line.

**Sources.** DQ = `notes/DECISIONS.md`, OQ = `notes/OPEN_QUESTIONS.md`, ARC = `notes/OPEN_QUESTIONS-archive.md`, REQ = `notes/rounds/W-requirements.md`, W, W1, W2-… = `notes/rounds/…`, SWEEP = `notes/rounds/W2-handoff-sweep.md`, LOOK3 = `notes/rounds/W2-third-look.md`, SITE = `site/index.html`, RETRO = `notes/RETRO.md`, STATUS = `notes/STATUS.md`, CRIT = the critics' texts, `notes/rounds/places/critics/`. Line numbers are those of 2026-12-23 before the plan was written: OPEN_QUESTIONS has been sorted anew since, and its old text is at the end of `OPEN_QUESTIONS-archive.md`.

**Status words.** *Wanted*: still wanted as written. *Changed*: changed by the decisions of 22 and 23 December. *Overtaken*: nobody dropped it, but a later decision takes its place (my reading, for the user to confirm). *Dropped*: by a named person on a date. *Done*: done after all, the note is stale. *Open*: never decided.

## 1. The yard

| Id | Item | Source | Kind | Status | Round |
|---|---|---|---|---|---|
| Y1 | Side-by-side stretches: several tracks under one timber set, many crossovers, many obstacles | DQ:1414, 1427, 1457, 1468 | Idea, then wanted as a regular part of a ride; go-ahead | Changed 23 Dec: from "for later" to the first step | Yard, first |
| Y2 | Their obstacles are the game's own, with more variation | DQ:1474 | Requirement | Wanted | Yard, first |
| Y3 | A set over three tracks (beam about 9 m), and something that carries two tracks side by side. No support does that today | DQ:1417-1418, 1331; LOOK3:51 | Needed by Y1 | Wanted, not built | Yard, first |
| Y4 | Plunges of 32, 45 and 60 degrees | DQ:1445-1450, 1458, 1463 | Allowed by the user; go-ahead | Changed 23 Dec: replaces "about 25 m". Today's drop tips at most 26 degrees below its slope | Yard, first |
| Y5 | Small drops and humps | DQ:1438 | Picked by the user | Wanted; not in the text of the chosen design | Yard, then one stretch |
| Y6 | Switches on a steady grade and a steady bank: find the most bank; find out whether a most grade is needed | DQ:1469; REQ:40 | Requirement and a test | Changed 23 Dec: from "tilted a little, only if it helps" to "more generous" | Yard |
| Y7 | How flat "flat until the ties part" is (30 degrees of pull, 71 m radius). Never ridden as a real switch with two tracks | OQ:70 | Open question, test | Wanted; same test as Y6 | Yard |
| Y8 | A lean held from a turn may be read as a choice at a split inside that turn | OQ:69; DQ:1205 | Open question, test | Wanted; Y6's bank makes it more likely (worked out) | Yard |
| Y9 | Transitions between supports: trestle to bridge, brackets to trestle, ledge to bridge (round W2j) | DQ:1470; REQ:27; OQ:55; W:157-159 | Requirement, test | Wanted. The choice of where is made on paper; the timber of the joins is not built | Yard |
| Y10 | Holes for a track crossing under a trestle | OQ:39; W1.md:196-198 | The user's question | Open; one hand calculation only | Yard, with Y9 |
| Y11 | One trestle joining a taller one | OQ:39 | The user's question | Open; same family as Y9 | Yard, with Y9 |
| Y12 | Stacked tracks on one trestle, three at most; sway braces along it | DQ:1112; OQ:16, 34, 35; SWEEP:907 | Requirement (it stays); braces open | Wanted. It stands on the yard and the chooser never picks it | Yard, then paper |
| Y13 | Double crossover | REQ:34; DQ:1184, 1382 | Requirement | Changed 23 Dec: its place is now the lanes | Yard, first |
| Y14 | Level crossing with side routes ("side channel routes") | DQ:1186; W:168; REQ:106 | Idea of the user | Open; to be drawn before it is named | Yard |
| Y15 | Junctions that take lines at wider angles than 26 degrees | W:168; REQ:106 | Idea | Open | Yard or paper |
| Y16 | Hairpins and switchbacks; a slow stretch before a tight turn | DQ:1184, 1239; W:167; REQ:106 | Liked by the user ("hairpins sound great"); the slow stretch is open | Wanted / open. The new speed rule makes the slow stretch easier to allow (worked out) | Yard |
| Y17 | The user's own "ideas for joins", which nobody has heard | DQ:1184; SWEEP:240 | Idea | Open; ask in the switch grill | Yard |
| Y18 | Where the wrong-way tilt's limit lies between 12 and 28 degrees, and how it tightens with speed | OQ:68; REQ:39, 106 | Open question, test | Wanted | Yard |
| Y19 | Physical mode has ridden none of the curves laps | OQ:68; REQ:106 | Test | Wanted; plunges, lanes and banked switches need it too | Yard |
| Y20 | The wall of rock drawn across the track (`--curves1`, seed 1, s = 2362 m). The rock is open there, the drawn mesh is not | OQ:62; DQ:1176 | Bug, cause not found | Wanted. It can appear on any new lap and spoil a verdict | Yard, before the first ride |
| Y21 | Riding a piece of the test mine's real winding (1,150 to 1,250 degrees a km against 520 today) | LOOK3:61; CRIT (rider) | Critic's proposal | Open | Yard, late, or one stretch |
| Y22 | Trestle to 18 or 20 m | REQ:26, 29, 90; DQ:1250 | Freedom | Optional | Yard |
| Y23 | Rock piers brought by the track, ledges and shelves cut by the track | DQ:1250; REQ:88 | Freedom; the user's idea | Wanted where nothing else holds; piers not built in the network | Paper |
| Y24 | Clearances of deep ledge posts and frames as in the corner shelf's strut | OQ:14 | Open question | Mostly done: every yard station clears by 0.10 m, the timber shelf's planks by 0.04 m (W1.md:163) | Housekeeping |
| Y25 | Splice joints fall at equal parts of a timber, not at a cross timber | OQ:36 | Open question, look | Open | Look |

## 2. The world on paper

| Id | Item | Source | Kind | Status | Round |
|---|---|---|---|---|---|
| P1 | "Places with crews" on real bend shapes: places, doors, strangers, links, rock last, timber, crews | LOOK3:42-63; DQ:1468 | Go-ahead | Changed 23 Dec: takes the place of the lattice and of layout C | Paper |
| P2 | Switch seats laid on purpose; a split per 450 m or less (real switches: one per 863 m) | LOOK3:57; REQ:45 | Goal (about 390 m) | Wanted; Y6 decides how hard it is | Paper |
| P3 | As many merges as splits; every line works; no relics | REQ:33, 45; DQ:1439 | Requirement, goal | Wanted | Paper |
| P4 | A quarter to a half of a ride in big hollows | REQ:41; LOOK3:58 | Requirement | Not met yet: about a quarter looks open; 51 percent with more rock face | Paper |
| P5 | Mystery: tracks above you did not come from, tracks below with no way to them | DQ:1430; REQ:46 | Goal | Wanted; the test has it | Paper |
| P6 | Other lines shown in five ways, among them **through a window** (a drift whose wall is open onto a hollow) | DQ:1105; REQ:46 | Goal | Wanted. The window is not in the new design's text | Paper |
| P7 | Landmarks: several lines meet in each big sited cavern | DQ:1107; REQ:61 | Suggestion | Nearly lost: the new design sites no great cavern, and one set area makes all hollows alike in size (CRIT, doubter) | Paper |
| P8 | Areas of the mine differ in the kind of track | DQ:1429; LOOK3:60 | The user's words, no kind given | Wanted; the four kinds of place look alike in the test | Paper |
| P9 | The spaghetti thicker with depth | DQ:1441 | The user's words | Wanted; the test is hardly thicker at 1 km (CRIT, doubter) | Paper |
| P10 | From one cavern to another through a small natural cave; natural bore under 60 m of rock | DQ:1431; REQ:31, 49 | Requirement (bore), goal | Wanted; not built in the last network (W2-rethink:247) | Paper |
| P11 | Tracks over, under and beside each other; a level crossing now and then | REQ:35, 75; DQ:1432 | Requirement, wanted | Wanted | Paper |
| P12 | Spirals in both shapes, wherever there is room, no special rules | REQ:30, 76, 79; DQ:1301, 1344 | Requirement (rules), chosen (rest) | Wanted. The tightening shape was not built on the lattice | Paper |
| P13 | Wye, turnout and three-way, each also as a merge | REQ:34; DQ:1113; OQ:57, 87 | Requirement | Wanted. The three-way is in the game, not in any paper network | Paper, then one stretch |
| P14 | Jumps, crests, drops, climbs, S-bends in the new network | DQ:1401, 1432; REQ:48 | Goal; the ride in the user's words has jumps | Wanted; not in the test at all (LOOK3:63) | Paper, then one stretch |
| P15 | Lanes, plunges and obstacles in a generated place | LOOK3:63; DQ:1427 | Wanted | Wanted; not in the test | Paper |
| P16 | Not a grid; no current; any heading | REQ:32, 47 | Requirement, goal | Changed: the lattice was never approved. OQ:76-82 (grid, S links, crossing and flyover shares) fall away with it | Paper |
| P17 | Rock under a track goes down about 16 m | REQ:29 | Requirement | Wanted; the last paper code used up to 40 m (SWEEP:899) | Paper |
| P18 | No timber in any track's way; the track always held | REQ:26, 28; OQ:18 | Requirement | Wanted; 1.6 to 5.4 m a km held by nothing in the test | Paper |
| P19 | The game's own support chooser on the new rock | LOOK3:63 | Untested | Wanted | Paper |
| P20 | Two doors run into each other; unserved doors | LOOK3:62; CRIT (doubter) | Fault to mend | Wanted. An unserved door breaks "no line ends without a choice" (REQ:36) | Paper |
| P21 | The top of the world: lines begin all across it without end; the player's always on the same one | REQ:24; LOOK3:63 | Requirement | Wanted; not in the test | Paper, before one stretch |
| P22 | Line starts underground, buffer stop, siding, parked cart | REQ:62; DQ:1150; W:183 | Suggestion ("probably fine") | Open: the new design has none, every line comes through a door (my reading of LOOK3:46-49) | Paper |
| P23 | Speeds at merges; a design speed by depth, "like" speeds | REQ:38; OQ:21, 48; W:143-145 | Requirement; a promised measurement | Changed 23 Dec by the speed rule; still unmeasured in the new design | Paper |
| P24 | How large the "some error" of the speed is | DQ:1464; LOOK3:40 | Requirement, size open | Changed 23 Dec: replaces the slope band. The pane proposes 10 percent over any minute | Paper; the plunges give the first figure |
| P25 | May a line climb a little on its momentum | OQ:24; REQ:24 | Open question | Easier under the speed rule (worked out), not answered | Paper |
| P26 | Bank with a lean drawn per turn, by seed and place | DQ:1202; REQ:39 | Requirement | Wanted; only on the curves laps so far | Paper, one stretch |
| P27 | Combined pieces; stretches with their own character | SPEC.md:862-863; SITE:707-710 | Promise on the website | Changed: crews and lanes take over a large part (my reading) | Paper |
| P28 | Planned loops through a hall | SPEC.md:865; ARC:199 | The user's wish of 17 Dec | Changed: passing under tracks you were on is in the ride in the user's words (DQ:1422) | Paper |
| P29 | Amount of hollow by region | REQ:69 | Idea | Parked by the user 23 Dec ("a distraction") | None |
| P30 | Labyrinth feel; least timber; bank steeper than a slow cart can stand on | REQ:63-65 | Suggestions since 23 Dec | Changed: were requirements | Paper |
| P31 | How near two turns of a spiral may pass in open air | REQ:106 | Open question | Open | Paper or yard |
| P32 | About half of a ride out of a mined drift | REQ:78 | Chosen, kind unknown | Open beside P4: two counts of a similar thing | Paper |
| P33 | A braced bridge only where the floor is too deep for a trestle | OQ:33, 45 | Open question | Open; only the long hall is answered (DQ:1345) | Paper |
| P34 | Lines that cross a place instead of winding down in it; one lane opening into three; places kept as files | CRIT (doubter) | Critics' proposals | Not decided. Files would bend "never the same mine twice" (SPEC.md:17) | Paper grill |
| P35 | The dozen parked mends of the lattice's caves | W2-rethink:294 on (finding 22); SWEEP:529-545 | Parked mends | Overtaken with the lattice, unless its cave code is reused | None |

## 3. One stretch in the game

| Id | Item | Source | Kind | Status | Round |
|---|---|---|---|---|---|
| S1 | One kilometre on real track in the game's rock and timber | LOOK3:65 | Next step after the yard | Wanted | One stretch |
| S2 | Build only the rock that can be seen from the rails | LOOK3:59; REQ:25 | Needed for the 500,000 triangle limit | Wanted | One stretch |
| S3 | What other lines cost to draw; smoothness before and after | OQ:22, 64; W:179, 196 | Requirement, unmeasured | Wanted | One stretch |
| S4 | The game uses W1's supports and chooser. Its hall trestle sets feet unchecked and has its own 15 m limit | OQ:37; W1.md:151, 259 | Open question, in effect a must | Wanted | One stretch |
| S5 | The camera: roofs, wide sets and crossing tracks must clear the chase eye (2.8 m; a set's cap is at 3.45 m); how it follows a 60 degree plunge | DQ:618; SWEEP:140 | Standing rule; the plunge is not covered in what I read | Wanted | Yard for sets and plunges, then one stretch |
| S6 | More camera options: arm, free look, near and far | ARC:96 | The user's wish, 12 Dec | Wanted | Polish |
| S7 | A 3 m zone clear of rock round the track in a hall | DQ:650 | Standing rule | Wanted; not restated in REQ | One stretch |
| S8 | Thin rock between a hall and a tunnel melts | DQ:742; ARC:251 | Standing rule | Wanted; not restated | One stretch |
| S9 | A set stands only under rock; no gravel in a hall's air | DQ:712, 701 | Standing rules | Wanted; not restated | One stretch |
| S10 | Headroom over a jump by the predicted flight | SPEC.md:223 | As built today | Wanted in the new rock (worked out) | One stretch |
| S11 | Start the game at any coordinates; say in words what is at any coordinates | OQ:38, 47; DQ:1050 | Pane's offer, twice not taken | Open. The start is useful for riding a chosen stretch | One stretch |
| S12 | Do the R10 halls survive | OQ:29 | Open question | Overtaken by hollows opened round tracks; not said by the user | One stretch |
| S13 | The feel of a fixed world: curves, crests and gaps no longer sized to your speed | OQ:21, 48 | Risk told to the user | Wanted; a ride decides | One stretch |

## 4. The endless world

| Id | Item | Source | Kind | Status | Round |
|---|---|---|---|---|---|
| E1 | Any spot known from the seed and the place; without end down and sideways | REQ:22-23 | Requirement | Wanted; not in the game | Endless |
| E2 | The same world on every machine: `libm` and a digest test. Windows and Linux differ today | OQ:89-93; ARC:21; LOOK3:63 | Requirement | Wanted. Cheapest before the generator is moved into the game (worked out) | Paper, checked again in endless |
| E3 | Rounds W3 and W4 as written (link solver for one line, then merges, blockages, starts) | W:174-185; SPEC.md:852-853 | Plan | Changed: the new order is LOOK3:65 | Endless |
| E4 | Lines that rejoin in the game: distance per route, rails behind you through a merge | SPEC.md:574; ARC:253, 273; SWEEP:119 | Was deferred | Changed: a requirement (REQ:33) | Endless ("switches that work") |
| E5 | The replay tool needs a position in place of switch letters | OQ:27; W:199-200 | Tool | Wanted; without it no note can be traced in the new world | One stretch |
| E6 | Rock and track chunks without hitches; track chunks on the task pool | ARC:202, 211; REQ:25 | Requirement (no hitches) | Wanted | Endless |
| E7 | Resolve burst, sealed tunnels, crash collider cost | ARC:165-168 | Parked notes | Partly overtaken: branches are no longer discarded | Endless |
| E8 | Specks of floating rock | ARC:242 | Parked fault | Wanted | Endless or look |
| E9 | Several starts; multiplayer | OQ:26; W:86 | Later idea | Wanted later | Other carts |
| E10 | Golden runs refreshed once, on purpose; old planner removed | W:178-179, 199 | Plan | Wanted | Endless |

## 5. Hazards and difficulty

| Id | Item | Source | Kind | Status | Round |
|---|---|---|---|---|---|
| H1 | Difficulty by depth, not by distance ridden | DQ:1428, 1441; OQ:24; SPEC.md:310-315 | Yes from the user, 23 Dec | Changed: was open. What each step of depth does is not written | Hazards |
| H2 | New obstacles, designed by the user in a grill | DQ:1475; ARC:136 | Wish, and a requirement on how | Wanted | Hazards, own grill |
| H3 | A hazard only where it can be seen in time; spacing; the test rider | SPEC.md:269-276; SWEEP:336-337 | Rule of today's game | Not restated for the new world; the user has not dropped it | Hazards |
| H4 | An obstacle never forces a wrong-way lean in a turn | DQ:634 | Standing rule, the user's, said more than once | Wanted; not in REQ. Lanes have turns too | Yard, first |
| H5 | On a cavern bridge: gaps yes, side obstacles no | DQ:600 | Standing rule | Wanted; lanes in caverns touch it | Hazards |
| H6 | Blockages only after a switch; fixed per seed or per run | REQ:36, 106; OQ:19; DQ:863 | Requirement (switch); open (seed or run) | Open; middle way on record: blockage per seed, falling rocks per run | Hazards |
| H7 | Dead ends as short as possible; none in a hall | DQ:714, 703 | Standing rules | Not restated | Hazards |
| H8 | Branch kinds safe, rich, fast, trap | SPEC.md:181-186; SWEEP:320 | Today's game | Open: a line with several ways in has no single kind (worked out) | Hazards |
| H9 | Bent rails and broken timber at a one-sided gap ("monster took a bite") | DQ:727; ARC:135, 226 | The user, for a future round | Wanted | Hazards or look |
| H10 | Rock spurs are still boxes; obstacles as part of the rock, the user hands-on | ARC:157, 224; SPEC.md:866 | The user's wish | Wanted | Hazards, with H2 |
| H11 | More endings for a trap; a clearer tell | ARC:134, 225 | The user's wish; open | Wanted | Hazards |
| H12 | Two hazards in a row rarely fit | ARC:143 | Fault | Wanted; lanes may answer it | Hazards |
| H13 | Attention-span mode: long peace, then a burst | SPEC.md:583; ARC:55 | "definitely wants" | Wanted | Later features |
| H14 | Danger at a level crossing; its rail gaps; a three-way merge read at speed | OQ:56-57 | Open questions | Open | Hazards |
| H15 | The feel at 23 m/s and more, deep down | ARC:227 | Untested | Wanted; the speed rule and depth difficulty touch it | Hazards |
| H16 | How many jumps | ARC:71; DQ:275 | Tabled by the user until more obstacles exist | Open; due once H2 is in | Hazards |
| H17 | Landing nose down, full gaps in easy mode, rail catch window | ARC:69, 123, 127 | Parked notes | Open; plunges make landings matter more | Yard, watch for it |

## 6. Look

| Id | Item | Source | Kind | Status | Round |
|---|---|---|---|---|---|
| L1 | Two looks: squared mined drift with sets and lamps throughout; natural rock in a hollow; the change at the mouth | REQ:31; DQ:915; W:187-191 | Requirement | Wanted (was W5) | Look |
| L2 | Timbered country: patches over a third of the world | DQ:811; SPEC.md:835-840; SITE:715 | Decision of 18 Dec; promise on the website | Overtaken: every drift now has sets (DQ:915). Nobody told the user that it goes | Look; ask |
| L3 | Crews with their own timber colour, set shape and lamp | LOOK3:60; CRIT (doubter: per line, not per place) | Pane's proposal | Open. It must not become a marker of your own way (DQ:866) | Look; ask |
| L4 | Light: how a big cavern and strangers' lines are lit | SWEEP:145, 345 | Not covered in any plan I read | Open. An unlit track above you is no mystery, it is not seen (worked out) | One stretch, then look |
| L5 | The generated mine's look: how switches meet, the rock | DQ:1456 | The user's criticism | Wanted | One stretch |
| L6 | Better lamps, real lanterns and brackets | SITE:721; DQ:628; SPEC.md:883 | Promise on the website | Wanted | Look |
| L7 | Switch timbers are a stand-in; sets at a switch throat; sets lean with the grade | ARC:102, 217-218 | Parked | Open | Look |
| L8 | Braces from girt to post | ARC:188 | The user: "at least not yet" | Open | Look |
| L9 | Gravel nearly vanishes after the first kilometre; 20 m rule near halls to confirm | ARC:223, 234 | Open question | Open; the speed rule allows flatter track, so more gravel (worked out) | Look |
| L10 | Cart look pass (bigger wheels) | ARC:82 | The user's wish | Not checked whether L1's cart settled it | Look |
| L11 | Open sky | DQ:1057; OQ:20, 46 | Idea | Dropped by the user 20 Dec. Its terraces, mouths, slivers and canyon teeth go with it (ARC:194-195, 233, 239) | None |

## 7. Start and score

| Id | Item | Source | Kind | Status | Round |
|---|---|---|---|---|---|
| B1 | The first minute: the same mix from the start, only easier | DQ:1441; OQ:24 | Picked by the user | Changed. "No hall in the first 600 m" (DQ:815) no longer fits (worked out) | Start and score |
| B2 | What the start looks like: the opening drop stays or goes; top of a shaft | SPEC.md:25; ARC:81; OQ:24 | Open question | Open | Start and score |
| B3 | Score when lines rejoin: distance ridden or depth | SPEC.md:381 | Not decided for a graph | Open; a circling route would score by distance (worked out) | Start and score |
| B4 | More on the score card | ARC:88 | Idea | Open | Start and score |
| B5 | High scores per seed and overall | SITE:726; SPEC.md:918 | Promise on the website | Wanted | Start and score |

## 8. Other carts

| Id | Item | Source | Kind | Status | Round |
|---|---|---|---|---|---|
| C1 | Other carts on other lines, which can hit you; later perhaps other players | DQ:1440; OQ:25 | The user, "I don't know the details yet" | Changed 23 Dec: new and wider than the runaway cart | Other carts |
| C2 | The runaway cart that starts from the far side of a blockage | DQ:863; W:92, 184; ARC:140 | The user's idea | Wanted | Other carts |
| C3 | The runaway behind you when you stop, in a world of merges | SPEC.md:317-321; SWEEP:119 | Today's game | Must be carried over | Endless |
| C4 | A stray cart that crosses or merges ahead | SPEC.md:582; ARC:54 | The user's idea, 3 Dec | Changed: becomes part of C1 | Other carts |

## 9. Later features

| Id | Item | Source | Kind | Status | Round |
|---|---|---|---|---|---|
| F1 | Biomes | SITE:719-720; SPEC.md:877-891 | Promise on the website | Changed: a chain along the ride does not fit a world by place (SWEEP:344). "Sunlit quarries" needs the dropped open sky | Biomes |
| F2 | Other tracks across, over, under, merging from behind | SITE:722-723; SPEC.md:893-903 | Promise on the website | Changed: real lines take the place of phantom ones | Endless |
| F3 | Gems; richer branches harder | SITE:724-725; SPEC.md:905-914 | Promise on the website | Wanted; "branch" has to become "line" or "place" | Gems |
| F4 | Early-2000s menus, HUD, seeds as words | SITE:726-727; ARC:172 | Promise on the website | Wanted | Menus |
| F5 | Sound | SITE:728-729; SPEC.md:927-937; ARC:8 | Promise on the website | Wanted; made or recorded is open | Sound |
| F6 | Dust, drips, camera shake, settings, key rebinding, volume | SITE:730; SPEC.md:939-946 | Promise on the website | Wanted | Polish |
| F7 | One-piece wreck that breaks up on impact | ARC:93 | The user's wish | Wanted | Polish |
| F8 | Softer landing shake; roll feel pass | ARC:95, 62 | The user's remarks | Wanted | Polish |
| F9 | Switch feel (when the choice locks) | ARC:171 | Tabled by the user | Open; Y6 is a natural moment to ask | Yard |
| F10 | Leaning forward and back | ARC:116; SPEC.md:575 | The user, "not for this round" | Later | Later |
| F11 | Rider, ore spill, terrain that breaks, daily seed, music, mobile, balance indicator | SPEC.md:576-580; OQ:5 | Ideas | Later | Later |
| F12 | Ghost of the best run | SPEC.md:581 | Idea | Dropped by the user 27 Nov | None |
| F13 | Low-end graphics preset, render scale | ARC:109, 163 | Parked | Open; REQ:25 asks for ordinary PCs | Polish |
| F14 | Mac: notarization, Apple chip never run, F12, notes folder; Linux pads and a real graphics card | ARC:179-183; DQ:901; PROCESS-release.md:23 | Open | Open | Polish, release |

## 10. Housekeeping

| Id | Item | Source | Kind | Status | Round |
|---|---|---|---|---|---|
| K1 | "The missing part of the post" (19:18 session, note 3, 2,572 m) | STATUS:5; ARC:258, 275 | Play-test note | Untraced. Only traceable on the version that was played | Housekeeping, before the old planner goes |
| K2 | 19:18 note 4 (20,399 m) | STATUS:5; RETRO:151 | Play-test note | Done: traced. ARC:257 and 275 are stale | None |
| K3 | 11:02 note 4 (2,881 m, no text) | ARC:215 | Play-test note | Untraced | Housekeeping |
| K4 | 14:25 note 1: trestles that did not meet the ground (1,516 m) | ARC:232, 243 | Play-test note | Untraced | Housekeeping |
| K5 | 14:25 note 5 (sliver over a sky cut), note 2 (hole, taken as the same bug) | ARC:233, 235 | Play-test notes | Untraced; note 5 goes with open sky | Housekeeping |
| K6 | One frame of 85 ms (1,603 m) | ARC:200 | Play-test finding | Untraced | Housekeeping |
| K7 | Yard chunks over the 50 ms budget, worst 84 ms | W1.md:129 | Finding | Not looked into | Yard |
| K8 | The helix core in the Field Guide | OQ:44, 53 | Correction | Done 20 Dec (STATUS:31; a Spiral tab at SITE:602). OQ:44 and 53 are stale | None |
| K9 | Field Guide: handing over between supports; lanes, plunges, crews | DQ:1121 | Promise to the site | Wanted, after the yard | Housekeeping (site) |
| K10 | Christmas lights | SITE:701; DQ:782-787 | Contribution | Done in v0.4.0, December only | None |
| K11 | SITE:703 says "Windows and macOS builds"; Linux is out for v0.5.0 | PROCESS-release.md:18 | Website line | Stale | Housekeeping (site) |
| K12 | SITE:707 lists three-way switches as coming; the game has them | DQ:1113 | Website line | Stale | Housekeeping (site) |
| K13 | SITE:711 says the hollows are there before the track | LOOK3:50 | Website line | Changed: the rock now comes last | Housekeeping (site) |
| K14 | SITE:698 "keeps getting steeper the deeper you go" | DQ:1464 | Website line | True of today's download; changes when the speed rule ships | Release |
| K15 | The master plan on the website, hand-offs written | DQ:1472 | Requirement | Wanted now | Now |
| K16 | W.md and SPEC.md section 18 know nothing of places, crews, lanes, plunges or the new order | W:134-191; SPEC.md:846-854 | Plan | Stale | Now |
| K17 | "Nobody has said build" and "in the grill" | LOOK3:3, 38; STATUS:4, 35 | Notes | Stale since DQ:1468 | Now |
| K18 | OQ:16-17 call the stacked trestle and the bridge's struts undecided | DQ:964, 986, 1112 | Notes | Done | Housekeeping |
| K19 | The design text, the critics' texts and the test mine's program are in a temporary folder only | LOOK3:67 | Risk | Wanted: keep what the next pane needs | Now |
| K20 | Leftovers: `C:\Program Files\Git\hooktest`, worktree `minecart-pr-2`, branch `impl-w2-lattice-turnouts` | RETRO:217, 219; W2-handoff.md:82 | The user's call | Open; not checked on disk | Housekeeping |
| K21 | The website shot of the derail card exists only 1280 wide | ARC:216 | Picture | Open | Housekeeping (site) |

## Field Guide: what no longer matches a decision (for the round `guide`)

| Where in `site/index.html` | What is drawn or said | What was decided |
|---|---|---|
| Braced bridge | Two open frames, no top, no struts | A cap across the track at every post, and struts from the walls where the rock allows (DQ:963-964) |
| Trestle | Straight up in three storeys, about 14 m | Straight to 8 m, then the legs lean more with height (DQ:1016) |
| Tall trestle | Four storeys, about 19 m | 16 m is the limit; 18 or 20 if it helps (REQ, item 12) |
| Spiral | A ring mostly in solid rock, one support a turn | A shaft opened round the spiral, laps of one size or tightening, supports that change along the track (DQ:1344, 1382) |
| Drift | Dug "where there was no hollow to follow" | The hollows no longer come first |

Missing: several tracks side by side under one set; double crossover, level crossing, merge, three-way switch; one line over another; strangers' lines and crews; plunges; the small natural cave between two caverns; one support handing over to another. Not to be drawn before the user has designed them: new obstacles.
