# `endless`: is a place ever late? The mine without an end, on today's main

**Where it stands:** brief written 2026-12-26, 01:15, by `orchestrator`; a fresh pane `endless` for the night (Opus 5.6, high effort: the user's choice for every pane of the day; their word for the night: *"feel free to keep things cooking overnight"*). Keep this line true.

## The user's words

- *"we are still building an endless world that can be built/streamed as you ride, right?"* and *"will you be working toward making the world fully streamable? or do we have more to do first?"*
- When a place is not ready in time: *"I want to optimize the game as much as possible so it never ever happens and if these optimizations aren't possible then we should discuss"*. The game waiting is only the net under that.
- *"fresh, and dig the place again for the dead door"*: every place is dug fresh while one rides, none made beforehand; a place with a door that has no track behind it is dug again until every door has a track.

So the question of this night, for the talk in the morning: **with the digging as quick as it is on main now, does a place ever come late, and if so, what would it take that it never does?**

## What is there

- `impl-mine-5` built the mine without an end in a program without a picture: places dug ahead of a driver on spare threads and let go behind it; 46 rides of 10 km in 23 mines; in the 24th a dead door. Branch **`impl-mine-5`** (commits 5485e7b, 46b7c7b), **not on main**, in `X:\Games\minecart-impl-mine-5`; its round file there, `notes/rounds/mine-5.md`, has the reckoning over a hundred mines, "For the grill" (answered now, above) and "My choices, to say no to". Its ride by the real clock was stopped after four of ten minutes. That pane rests and has been through much: ask it short things (`scripts\tell.ps1 impl-mine-5`).
- Since then on main: the rock of a place in under a third of the time (`notes/rounds/dig-speed.md`: 58 s to 16 on one core of Gaia; getting mine one ready 22.7 s to 16.1).

## The job, on a branch of your own from main; nothing lands but your notes

1. Bring `impl-mine-5`'s two commits onto today's main (your branch; say what clashed).
2. **The dead door:** a place whose door has no track behind it is dug again until every door has one. A check seen to fail on the place that had it (mine 4, after 9 km; 1 place in 800 at the game's settings). Count over as many places as that reckoning used: none left, and what it costs in time.
3. **Is a place ever late?** The ride by the real clock, whole: a driver at the game's speeds, places dug ahead on spare threads, on Gaia. How many seconds before the cart reaches a door is the place behind it ready, at the worst, over a long ride, with two spare threads and with more? Split it by the kind of place (the slowest kinds were chasms begun again). Say plainly: never late by so many seconds; or late so often, at such places.
4. If it can be late: what would bring it to never, in the order of what it wins for what it costs (digging farther ahead, more threads, the slowest kinds made quicker, `mine-chores`' "what should win most": from the second round on ask only the corners near what changed). Reckon, do not build the large ones.

## It ends in

A page the user reads, `screenshots/endless/index.html` in your folder: five plain lines first (their question, the answer, how it was measured, what it would take, what is not known); one small table; a picture if one helps (a strip of time: when each place was ready, when the cart came). In their words: "a place" is one piece of mine with doors to the next. And your findings at the top of this file. For the round `mine-5` itself, write what is left to decide and to build.

## What has to stay true, and whose files

- Nothing a rider sees changes; nothing lands. The rock's files belong to others tonight (`rock-mixed`: `rock/far.rs`, `rock/sight.rs`, `mine/joined.rs`, `plugins/place.rs`; `tunnel-shapes`: `rock/pass.rs`, `mine/dress.rs`). You work in the net and what digs ahead (`impl-mine-5`'s files) and in the digging only for the dead door.
- Long measuring runs at low priority; one build of the game at a time (`notes/PROCESS-gaia.md`, "Building"); nothing with a window; the user may ride in the morning: look for their game.
- Keep counts to what answers the question (the user: *"I'd rather take a look and judge those for myself"*).

## Read now

This file; `git show impl-mine-5:notes/rounds/mine-5.md`; the top of `notes/rounds/dig-speed.md`; `notes/PROCESS.md`, "The orchestrator"; `notes/PROCESS-gaia.md`, "Building".

## If it cannot be done

If the two commits do not go onto main in an hour's work, measure on `impl-mine-5`'s own branch with the old digging and reckon what the new speed makes of it; say that it is reckoned.
