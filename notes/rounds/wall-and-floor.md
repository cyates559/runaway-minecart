# `wall-and-floor`: track along every wall and the floor of a big room

**Where it stands (2026-12-27, 20:55, orchestrator):** briefed, starting (Opus 5.6, high effort). Keep this paragraph true.

## The user's words

- After riding on the morning of 2026-12-27 (note 9): *"I wonder if the problem is that we just have a few types of 'hollows' and we try to put them wherever we can, but really we need one formula that randomly connects track that's close by with cave systems... expanding on what's good in the smaller areas. I still LOVE seeing large caverns like this, but I want to see tracks latching on to every part of the cavern they can find. Attached to the walls, running along the floor... winding in and out like some of the existing tunnels... and maybe some more rock piers"* (the formula is a suggestion).
- Also: *"we're just in a huge room and the tracks aren't being 'creative' they're just going wherever they want in the room"*.
- The same evening: *"I think if every wall (and the floor) had at least one track running along it, I would be happy.  The amount of bridges, trestles, etc that aren't on walls isn't as important as the walls/floor being barren I think (and that I don't ride along the walls/floor that often in large rooms)."*
- To the plan put to them: *"go ahead with the wall-and-floor plan in a new pane, opus high.  But let me know if you want me to test a new ride version"*.

## The plan they said yes to

- **Only the big rooms change.** The small areas they love (mixed supports, views into other tunnels, cracks in the floor, the shaft, tracks that split and run along both walls) stay.
- **Both halves:** track along every wall and the floor, **and** the rider's own way goes along them often. More track alone is not enough.
- **Pictures first:** a few of the rooms they disliked, before and after, from the seat and from a little above, so they say whether that is what they meant. Then a file to ride.
- **Say what cannot be done:** the track keeps falling (`rounds/W-requirements.md`), so some walls or floors may be out of reach. Tell which and why.

A goal, judged by their eyes. Do not chase counts to prove it.

## Their notes and spots

`X:\Games\minecart-endless-2\notes\playtest\2026-12-27_09-56-50\notes.md`, mine 3882251377907651374. Disliked: places -1,0,20; -1,-2,42; -2,-2,48. Loved: 0,-2,43; -1,-2,44; 0,-6,71; 3,-7,81. **They rode the game as it was before D**, and the same seed digs another mine on today's main: to see what they saw, use `X:\Games\minecart-endless-2\target\keep\ride-3a28bf7.exe` (run it, change nothing there). "Before" in your before-and-after pictures is today's main.

## What has to stay true

- `rounds/W-requirements.md`; the track is always held up; fair at any speed.
- No part of the mine late. **The MacBook is already late by about a second in one mine** and draws 50 to 54 pictures a second against a goal of 60: say what your change costs to dig and to draw.
- The same mine from one seed on every machine. Generation stays free of Bevy. The marks are made anew, and you say so.

## Whose files

Your own branch `wall-and-floor`. `mine/net.rs`, `mine/lines/road.rs` and what lays hazards belong to `mine-obstacles-d` (the dead end choices) until that is on main: **if you need them, tell me first** what you would change. Whoever lands second fits theirs to the first. Nothing of yours lands before the user has ridden it.

## Read now

This file; `notes/rounds/rock-support.md`'s top; the top of `notes/rounds/mine-5.md` (how the endless ride is started and pictured). The mine's lines are in `crates/minecart_gen/src/mine/`.

## Ends in

First the pictures, to me, and stop until the user has seen them. Then `ride-endless-walls.cmd` in your folder, with its own copy of the game, ridden hidden for ten minutes on a quiet PC.

## If it cannot be done

`.\scripts\tell.ps1 orchestrator "<text>"`: what is in the way and the choices. When your memory is first summarized: say so at once, come to a clean point, write where things stand at the top of this file, commit; a fresh pane goes on.
