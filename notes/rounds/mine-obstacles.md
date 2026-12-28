# `mine-obstacles`: the user's obstacles in the endless mine, then the dead end choices

**Where it stands (2026-12-27, 17:03, `mine-obstacles`):** round A is half built, on the branch `mine-obstacles`, not on main. The obstacles are laid in the endless mine and the driver program gets past them; **nothing is drawn yet, so the game on this branch has obstacles one cannot see: do not give it to anyone to ride.** The pane's memory was summarized; a fresh pane goes on from "Handoff" below, in the same folder. Keep this paragraph true.

Two rounds, each ending in a file the user rides. **Round A is this pane's. Round B is the next pane's** unless your memory is still whole when A has been ridden.

## The user's words (`notes/DECISIONS.md`, 2026-12-27, the obstacles' grill, rounds 1 and 2; 2026-12-24 for the looks)

- *"I also would like the other things we've been waiting on built in with this.  More obstacles types, dead end choices"*.
- What comes first: the set they picked on 24 December goes into the endless mine, as a file to ride.
- A boulder with no sign before it: *"Bare ones too, I judge in the ride"*.
- The dead end choices, in full in DECISIONS. The heart of it: *"I want track to come to an obvious end right after a switch that's not in a multi-lane area (I call the multi lane areas highways).. so the player has to make a more suprise decision. We can end the track in any way (randomly based on the seed/location as usual)... there can be a buffer stop, there can be mangled rails that just end (and send the cart flying off), there can be a boulder on the track as we've tested in other areas... and the track can even continue on after the boulder... we want to try to not reduce number of actual good choices a player can make (at intersections)... it's why I see most of the dead choices being sprinkled on top of the existing track (adding new choices that quickly come to an end in one direction insetad of turning good choices into dead ones). A dead end choice is any route/choice I can make at a junction that causes automatic death/ end of game... we have these on highways now in the endless mode and they are great, but outside the highways is mainly what I'm after."*
- Which way ends: either, by seed and place. Where: *"anywhere, even a highway exit, as long as you can see it a bit before the switch/choice point"*. Behind a boulder: mostly a short piece of track for show that soon ends or runs into rock; now and then a boulder on a real track that another way still reaches.
- **"Highways" is their word** for the stretches with tracks side by side. Use it with them.

## Round A: what they picked, on the endless mine's track

**Builds.** The endless mine lays only a jump gap and a buffer stop on a closed track of a highway today (`Ways::piece` in `mine/net.rs`; closed tracks by `Work::changes` in `mine/lines/road.rs`). Into it go, laid last and by seed and place:
- on a highway's closed track, in place of some buffer stops: a boulder behind a buffer stop, and a boulder with nothing before it;
- on single track: one rail missing, with its ends curled aside or snapped off and the timber under it broken; rocks fallen on one rail (a slide, a handful, a slab).
- Not the wood platform to lean under: it stays out until the user's mining equipment is sketched (`notes/rounds/obstacle-sketches.md`).

All of it exists and is checked on the test yard (`--lap obstacles`; `yard/obstacles.rs`, `track/sheet.rs`, `fallen.rs`, `rocks.rs`, `bite.rs`, `hazard_dress.rs`): `notes/rounds/obstacles.md`, "The build". Use it; draw nothing new.

**How often** is your first try, said in the file's opening lines; the user judges it in the ride. Harder the deeper one is (PLAN, `mine-6`).

**Ends in** `ride-endless-obstacles.cmd` in your folder, its own copy of the game (read `X:\Games\minecart-endless-2\ride-endless.cmd` for how), ridden hidden by you for ten minutes on a quiet PC first. Nothing lands before the user has ridden it.

## Handoff (2026-12-27, to `mine-obstacles-b`)

**Read only:** this file down to Round B; in `notes/rounds/obstacles.md` only "The build"; the functions named below. **Not needed:** the rest of `obstacles.md`, `mine-5.md`, `into-the-game.md`, `track/planner.rs`, the yard, `mine/lines/`. The rules inside `in_way.rs` only if the user wants more, fewer or other places.

**What lays what** (`crates/minecart_gen/src/mine/`)
- `in_way.rs`: `laid(seed, &dug, &often)` gives `(line, What)`. `What::Closed(Stop)` is a boulder on a closed lane, behind a stop or bare; `What::Passed(InWay)` a missing rail or rocks. `What::hazards()` is each as `Hazard`s in metres of its line. How often: `Often::default()`; the rules' numbers: the constants under it.
- `lines.rs`: the end of `Places::dig` fills `Dug::in_way`; `Settings::in_way = None` leaves it empty. Empty on purpose in the named rides (`joined.rs`) and the first 100 m after the drop (`start.rs`, `FREE`).
- `rock.rs`: `Rock::new` copies it to `Way::in_way`. **This is what the drawing takes; nothing reads it yet.** `Way::stops` still has every closed lane's metre, the boulders' too.
- `net.rs`: `Host::meets`, used in `Ways::piece`: what the cart meets. Done. `minecart_sim/src/bot.rs`: any block ends a way. Done.

**0. First, a whole gate** (`scripts/check.ps1 -Quiet`, after `endless-4`'s turn, about 17:30). Of these changes only the simulator's tests have run to the end (all passed). **The generator's tests never have:** two starts were cut off, by the quiet window and by this handover. They would show whether moving `tilt_steady`, `Stop::hazards` and `InWay::hazard` out of the planner changed the yard, and whether the lines are still main's (`tests/mine.rs`, `same_rock.rs`, `endless.rs`). The game's tests have not run either. `tilt_steady` now takes `maths::atan2`, not the system's (the mine must be the same on every machine; clippy sees only what `mine/` calls directly): the marks of today's mines must still hold with it.

**1. Drawing.** Open `crates/minecart/src/plugins/place.rs`: `segment`, `stretch`, `closed`, `from_afar`. All the looks exist:
- `segment` makes hazards of the gaps only: add `What::hazards()`. `build_rails` and `build_ties` (`track.rs`) then leave the rail out and bend its ends; they and `stretch`'s timber want `Bite::all(&seg)` (`minecart_gen/src/bite.rs`) where `&[]` stands now, but only those with timber under them, not on gravel (`dress.gravel`).
- Timber: `bitten`, then `draw_beams` and `draw_broken`, as `Wood::lay` in `ballast.rs` does. Give `from_afar` the bitten beams too.
- Rocks and boulders: `hazard_dress::rock_faces`, coloured as at the end of the builder above `fallen_rock_color` in `track.rs`. Their ground: the probe inside `closed`. Also into `far`, as the stops are.
- `closed` draws a buffer stop and a lantern at every metre of `way.stops`: not for a bare boulder; for a warned one the stop stands before the boulder (`Stop::hazards` has both).
- **Trap:** a stretch is 12 m (`STRETCH`), and these builders take a segment's ends as open, so a thing near a cut is drawn twice or cut in two. Move the cuts, or give each thing to one stretch.
- The looks come from `Segment::place_seed`, the spot in the world, so the drawn and the ridden track agree by themselves.

**2. Wreck.** `crates/minecart/src/plugins/derail.rs`, the last part of `spawn_environment` (`rock.follows`): a place gets only `stop_shapes`, so boulders and rocks are air to the wreck. The `rock_faces` block above it is the pattern; the ground must be the one the drawing used, or the wreck hits rock that is not where one sees it.

**3. Tests still to write,** each with a planted fault: drawn once and where it is met; seen in time against the dug rock (`Rails::seen` looks only along a tube round the track); rocks and boulders over ground; a boulder stops the cart.

**4. Ride file.** Bring main in first (the way back is there now). Copy `X:\Games\minecart-endless-2\ride-endless.cmd` to `ride-endless-obstacles.cmd` in this folder (not in git), with its game at `target\ride\endless\minecart.exe` of this folder, and say how often in its opening lines. Then ten hidden minutes in a quiet window asked of the orchestrator. Nothing lands before the user has ridden it.

**Numbers.** A kilometre of the top has 0.75 missing rails and 0.10 rocks, deep down 1.08 and 0.17 (10 mines, `cargo run -p minecart_gen --example room -- 10`). Closed lanes were 3 at the top and 4 deep down, 5 of the 7 with a boulder; the bare ones' share was raised after that and not counted again. Boulders lie in `Tunnels` places only, never on a bridge.

**Proven** by `minecart_sim/tests/in_way_cart.rs`: every missing rail and rock of 40 mines ridden at 0.85 and 1.15 of the usual speed in both modes, 2,976 rides, none came off, none got past without a lean (as a test it takes 12 mines). It says nothing about boulders or about being seen in time. Two early wrecks came from hard sideways pull just after the thing, while the wheels come down: hence `PULL` and `DOWN`.

**While the user may ride** (`X:\Games\minecart-endless-2`), run every build, test and game through `scripts/unless-riding.ps1`: it waits while their game runs, stops the work when it starts, and begins again.

## Round B: the dead end choices outside the highways

New switches laid on top of the track that is there, one way of which comes to an end as close after the switch as it can; no good choice is turned into a dead one. Ends by seed and place: a buffer stop; mangled rails that just end and send the cart flying off; a boulder, with or without a short piece of track for show behind it. Now and then a boulder on a real track that another way still reaches. Also at a highway's exit. Ends in a second file to ride. **Before it is built, bring me what the first sketch of such a switch looks like from the seat** (pictures from the game at two or three places), so the user sees one before the numbers are tuned.

## What has to stay true

- **The user's standing rules** (DECISIONS 2026-12-16 to 18 and 2026-12-27): there is always a way through and it is seen in time to lean; **a dead end is seen a bit before the place where one chooses**; an obstacle never makes one lean against the turn; on a bridge over a cavern there are gaps and nothing from the side; red means closed.
- Clear of switches; fair at the slowest and the fastest speed one can arrive with (the driver program rides both first).
- Round A changes no track: the same seed gives the same mine as on main, with things laid on it. Round B adds switches, so the mine's lines change: the marks are made anew, and it is said so.
- The same mine from one seed on every machine and by every way to a spot. Generation stays free of Bevy.
- No part of the mine late in a hidden ride on quiet Gaia.

## Whose files

Yours, once the curves have landed: `crates/minecart_gen/src/mine/net.rs`, `mine/lines/road.rs`, and what lays hazards. Nobody else builds in `crates/` then, but ask me before a landing. `site/` is nobody's.

## Read now

This file; `notes/rounds/obstacles.md`, "The build" and "After the review"; the top of `notes/rounds/mine-5.md` (how the endless ride is started and proven).

## If it cannot be done

Tell me (`.\scripts\tell.ps1 orchestrator "<text>"`): what is in the way and the choices. When your memory is summarized for the first time: come to a clean point, write where things stand at the top of this file, commit, tell me; a fresh pane goes on.
