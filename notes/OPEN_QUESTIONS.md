# Open questions (non-blocking)

Parked here so they don't hold up the current work. **Sorted by the rounds of `notes/PLAN.md`** (2026-12-23): a round's pane takes its section into its grill, together with the questions the plan itself lists for that round. Move one to SPEC or DECISIONS once it is decided.

- Later ideas are listed in SPEC section 17 and at the end of the plan.
- Older questions are in `notes/OPEN_QUESTIONS-archive.md`; its last section is this file as it stood before it was sorted anew. "Archive 171" below means line 171 of that file.

## `yard-1`: plunges, lanes, switches

- ~~A wall of rock drawn across the track~~ on the first curves lap: a lost remesh, mended 2026-12-23 (`yard-1.md`, "As built"). To be seen on a ride: `--lap curves1`, seed 1, 2,362 m, the second time round.
- **How flat "flat until the ties part" is:** 30 degrees of pull on the shared stretch (71 m radius at 20 m/s) is a pane's working number, never ridden as a real switch with two tracks.
- **A lean held from a turn, read as a choice at a split inside that turn** (R6 found it; the user allows splits in turns). More likely on a bank.
- **The limits of the bank formula** are set at 20 m/s and in the easy mode only: where the wrong-way tilt's limit lies between 12 and 28 degrees, how it tightens with speed, and the same in Physical mode. The upper ends of radius, bank, roll and pull: none found yet.
- ~~When a switch's choice locks~~: asked after the tilted switches, 2026-12-23: leave it as it is.
- **To watch on the rides:** landing nose down after a long flight, full gaps in the easy mode, how hard the rail is to catch again (archive 69, 123, 127).
- **Nothing hangs lower than 3.45 m over the rails**, because the camera rides at 2.8 m (DECISIONS 2026-12-17). It holds for the wide set too.
- **To be ridden once in Physical mode**: the tilted switches (`--lap switches`) and the level crossings (`--lap crossings`). The user rode both in the easy mode only.

## `yard-2`: supports that hand over

- **Holes for a track crossing under a trestle, and one trestle joining a taller one.** The user asked; there is a hand calculation (W1.md, "The user's verdicts on the first ladder") and nothing built.
- **A braced bridge only where the floor is too deep for a trestle?** With "least timber" a hollow under 36 m long gets a bridge unless its floor is about 4 to 5 m down. Offered twice, not answered; a long hall gets a trestle (DECISIONS 2026-12-23).
- **The stacked trestle has no sway braces along the track**, only girts. Not asked. It stands on the yard with up to seven tracks; the user prefers three at most.
- **Splice joints fall at equal parts of a timber**, not at a storey's cross timber. Not asked.

## `mine-1`: the mine's tracks

- **What a fixed world costs the feel.** Curves, crests and gaps can no longer be sized for the speed you arrive with. Told to the user; a ride decides. A line fixes a lowest and highest speed at each door.
- **How large the "some error" of the average speed may be.** Proposed: 10 percent over any minute.
- **A line that climbs a little on its momentum:** allowed by the user 2026-12-23 (up to about 8 m, now and then), not built in `mine-1`. Which round builds it?
- **How near two turns of a spiral may pass in open air**, and how often a spiral, a switchback or an oval comes. The user wants a spiral *wherever there is room for one*, in both shapes (`W-requirements.md`).
- **A slow stretch before a tight turn**: never decided (DECISIONS 2026-12-21).
- **How far apart the speeds are where two lines merge**: promised to the user, not measured in the new design (requirements 22 and 31).
- **The three-way split as a shape in the mine.** Today's game has it; the test mine did not.

## `mine-2`: rock and timber

- **The game's own hall trestle** sets a foot 0.6 m under the ray's ground unchecked and has its own limit of 15 m (`track/aim.rs`). Everything goes through `supports` and `choose` when supports are built anywhere.
- **What other lines cost to draw**, in triangles a metre of track with the timber under it: unmeasured. So is smoothness with more rock in view.
- **Nothing holds track that is far from floor and walls**, now that hung track is out: the rock must never ask for it.
- **Rules of today's halls to carry over, unless the user says otherwise:** 3 m clear of rock round the track, thin rock between two hollows melts, a set only under rock, no gravel in the air, nothing lower than 3.45 m over the rails, the roof raised over a jump's flight.
- **Specks**: single floating cells of rock from the roughness (archive 242).
- **How short a hop of rock between two caverns is a natural cave** and not a timbered drift: 60 m is a pane's guess, never asked.
- **How often each of the five ways to see another line comes up** (across a cave, over or under, alongside, through a window, at a level crossing): left to be asked.

## `mine-3`: the first kilometre

- **Do today's great halls and sky cuts survive as set pieces?** The new mine has none; the user has not been asked. A critic's offer in their place: about one place in twelve a landmark, where several lines meet in one big cave (the user chose such places on 2026-12-20).
- **After the ride: does it feel like a grid?** And does "about half of a ride out of a mined drift" (2026-12-22) still stand beside the hard quarter in big hollows (2026-12-23)?

## `mine-4`: every switch works

- **A level crossing's danger** and the rail gaps of the crossing itself.
- **A three-way merge** brings two lines into yours at once: how it reads at speed is unseen. (Counted: rare, `notes/rounds/mine-4.md`.)
- **How early a switch must be seen, and how far from the bend before it:** half come in sight about two seconds ahead, and nearly half stand within half a second of a bend. Questions 1 and 2 in `notes/rounds/mine-4.md`.

## `mine-5`: no end

- **Four questions for its grill, with what each costs**, are in `rounds/mine-5.md`: fresh or prepared places, a place that is late, the length of the start, the door with no track behind it.
- **The start:** does the opening drop stay, or is it the top of a shaft? The first minute is the same mix, only easier (DECISIONS 2026-12-23).
- **The same mine on every machine.** Windows (Gaia) and Linux (zeus) do not build exactly the same world from one seed today: the system's own `sin`, `cos` and `powf` differ from about the twelfth digit, and now and then that flips a choice. The user's requirement: *"two players seeing the same thing without having to sync the world"*. The new mine's *tracks* are the same to the last digit since `mine-1` (2026-12-24, tested on both and on an Apple processor, by GitHub at every push); this round checks the rock and timber too. Until then all pictures of one place are made on one machine.

- **A start at any coordinates, and a lookup in words** ("what is there"). The user's first goal (*"I could teleport to any spot"*); offered twice, not yet answered.
- **Hitches and weak PCs:** rock pieces that take over 50 ms to build (worst 84; W1.md), a burst of work when a choice is made, the crash's colliders, a setting for weak machines (archive 109, 163, 165 to 168).

## `mine-6`: what happens on the way

- **Blockages fixed per seed or per run.** Fixed: "I know what is there" stays true, seeds can be shared, playing together works; against it, a replayed seed has no surprises. The middle way: the blockage fixed, the falling rocks per run.
- **The score when lines come round again:** distance ridden or depth?
- **Decided and not built yet:** the plunge of 60 degrees in the mine, always after a slow run-up (the user, 2026-12-23, `DECISIONS.md`). `gen/mine/shapes.rs` lays 32 and 45 only. It moves every line of every seed, so it goes in when no named place is being ridden.
- **Small ones:** a clearer sign that a way is a dead end (archive 225); two hazards in a row rarely fit (143); the feel at 23 m/s and more (227).

## `mine-7`: the crews

- ~~Timbered country~~: dropped, 2026-12-23.
- **Small ones:** braces from girt to post (the user: *"at least not yet"*; archive 188); the switch's timbers and rails are stand-ins (102); frogs and points *"more pointy feeling"* (the user, 2026-12-23, an artistic note for later); gravel almost vanishes after the first kilometre (223, 234).

## The rounds beside the mine and after it

- **`obstacles`:** `CONTRIBUTING.md` names a new obstacle as an example of what a visitor may add. The user designs new ones themselves now: does the example stay?
- ~~`regions`: sunlit quarries~~: dropped, 2026-12-23.
- **`sound`:** made by the program or recorded? SPEC section 13 says both.
- **`menus`:** more on the score card: top speed, longest flight (archive 88).
- **`polish`:** a pass on the roll feel (62); on a Mac the F12 picture key does nothing, the notes folder is hard to find, the app is not notarized and has never run on an Apple chip (179 to 183).
- **`guide`:** the picture of the derail card exists only 1280 wide (216).

## `carts`: other carts

- **The user wants them** on the other lines, *"possibly even piloted by other players"*, and they can hit you; *"I don't know the details yet"*. Open: how often, how you are warned at a crossing or a merge, whether they obey the switches, what a hit does. The mine must leave room to see a crossing and a merge in time.

## Anywhere

- **Untraced play-test notes** (`plan-audit.md`, section 10): "the missing part of the post" (R10, 2,572 m) and some smaller ones (archive 200, 215, 232, 233, 235). `scripts/replay.ps1` runs them on the version that was played, but copies in today's `gen/replay.rs`: trace them before `mine-3` changes that file, or let them go.
- **Leftovers on this PC, for the user to say:** the folders `C:\Program Files\Git\hooktest` and `X:\Games\minecart-pr-2` (a pull request's review), and the branch `impl-w2-lattice-turnouts`.

## Ideas the user typed and never sent (found 2026-12-25 in the input line of an idle pane; to be confirmed)

Their words, in full: *"I want to document some ideas while the other herdr panes work.  please don't interrupt them.  Some of these ideas are for future rounds, some we might be able to implement now.  I want the menu in the game to be windows xp themed.  when you pause the game it should feel like the pause menu is a window open and the camera view of the minecart should feel like the desktop background. We would have a taskbar at the bottom where we keep more options... the pause menu window again should feel like a window in windows xp, and should contain the options for the running game, whereas the start menu can be for options and other tools.  We should use an actual window system with the pause menu, controls config, and other tools. I also want to at some point fix the gravel ballast in the game, it has a very distinct and sharp left and right edge.  For the website, we could start a pane to fix the controls window, the game is going to be a controller first game.  We may want to fix some of the controls themselves as well.  Only developer tools (excluding the F8 back key) should be keyboard only.  The "does" column should be first and should be rephrased to "Actions". the controller/gamepad controls should be a second column and the keyboard controls a third."*

- **The XP pause screen:** the game's pause screen since 2026-12-25 (`rounds/menus-xp.md`). Open: the score card and the HUD in the same look; a font of our own.
- **The website's controls window:** `site-controls` makes it on its branch; it goes live only on the user's word. With it comes a list of the actions that have no pad button.
- **The gravel's sharp edges:** `gravel` has built four ways to end it, behind `--gravel`; the user chooses (`rounds/gravel.md`).

## Multiplayer, an idea only (user, to orchestrator, 2026-12-26)

- *"what interests me the most is the opportunities for multiplayer ... (we don't have to plan for this just hypothetical) where two players meet for the first time entering the same room from completely different entrances, possibly even ride the same track together ... it could happen all the time from one player's perspective in an massively multiplayer situation"*. Not planned. What it would lean on: every place follows from seed and position alone, the same on every machine. Answered from the code the same day (read, not run): a door is one-way, from the upper place into the lower; `WANTS = (3, 1)` in `mine/places.rs` are wishes (three ways down, one sure way in from above), not limits, so several higher neighbours can each open a door into the same place: the places form a net with merges, not a tree. An older count (the prototype, `rounds/places/critics/builder.md`): 3.2 doors in and 3.2 out a place. Inside, a way in without a way out of its own joins another line, and links join lines, so riders from different doors can often reach one track, not for every pair. Tunnel-ground places lay two or three lanes side by side, fed from separate ways in where they reach. Not measured: how often riders would meet.
