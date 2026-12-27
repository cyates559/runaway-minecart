# `mine-obstacles`: the user's obstacles in the endless mine, then the dead end choices

**Where it stands (2026-12-27, 14:40, orchestrator):** briefed; not started. A fresh pane `mine-obstacles` (Opus 5.6, high effort) starts when the curves are on main (`notes/rounds/into-the-game.md`, step 2). Keep this paragraph true.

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
