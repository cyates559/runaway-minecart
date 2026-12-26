# `endless`: is a place ever late? The mine without an end, on today's main

**Where it stands (2026-12-26, morning, `endless`, Opus 5.6):** done, waits for the user's look. The page: `X:\Games\minecart-endless\screenshots\endless\index.html`. **The dead door's mend is on main** (the user, 2026-12-26: *"yes to the dead-door mend"*), alone. The rest of the code is on the branch `endless` (Gaia only), **not on main**: `impl-mine-5`'s two commits (digging ahead, and a switch a hair from a joint put on it, which can move a switch in any place) and the measuring programs.

## What came out

**Is a place ever late? Its tracks and rock: no. All that is needed to show it: yes, when the PC is busy.** Digging is only 27 % of a place's work; 32 % are the faces of the rock and what stands along the lines, 40 % the looks that find out what is seen from where (`rock/sight.rs`). So the brief's question had two answers.

**Rides by the clock**, ten minutes and 12 km each, mines 1 and 2, 38 places, really made on Gaia at the game's settings (1,200 m ahead, tracks 1,800):

| Made ahead of the cart | Threads | Late | Least time to spare | In the middle |
|---|---|---|---|---|
| tracks and rock, PC busy | 2 | 0 of 38 | 28 s | 51 and 57 s |
| all that is needed to show a place, PC quiet | 4 | 0 of 38 | 12 s | 36 and 40 s |
| the same, PC busy | 4 | 4 of 38 | 14 s late | 13 and 24 s |

**Reckoned over 100 mines**, 5 minutes each, about 930 places come to, from the cost of 90 places (`ahead_times.in`, `GAIA`). Tracks and rock: none late, on two threads either, the closest 6 s (a chasm). With all that is needed to show them:

| | PC quiet | busy, as the table was made | half as quick as that |
|---|---|---|---|
| four threads, a place each (as it is built) | 0.1 % late | 5.4 % (8.8 % under 10 s) | 60 % |
| four threads together on the nearest place | none, closest 10 s | 0.1 % | 19 % |
| and the showing in half the time | none, 18 s | none, 6 s | 1.0 % |
| the same with six threads | none, 18 s | none, 14 s | 0.3 % |

- **By kind** (as built, PC busy): 38 of 474 caverns and 11 of 175 chasms late, no shaft and no tunnel ground.
- **What a place costs one thread**, PC busy, middle and worst: tracks and rock 7 and 27 s; all of it 28 and 97 s. The two heaviest take 51 and 46 s when the PC has nothing else to do; "quiet" is the whole table times 0.55, from those two.
- **More threads alone do not help** (six in place of four: 3.6 % for 5.4): a place is one thread's work, and the way to it is known about a minute ahead.
- **Several threads on one place** share well: the heaviest, 51 s on one core, takes 16 s on four and 12 s on six (measured, quiet).

## What would bring it to never, what wins most for its cost first

1. **All spare threads on the nearest place**, in place of one place each. `par_rows` shares the work out already; `ahead::Digger` turns that off (`alone`), and would hand it a number of threads. Small. 5.4 % to 0.1.
2. **Break off what nobody can come to any more.** Small; alone 5.4 % to 3.7. It is counted in all the "together" rows.
3. **The showing in half the time.** The biggest piece of work, and `rock-mixed` changes just that code: measure the mixed rock first, it draws one size in place of three. Then the looks: they are sent from every line of a place at once.
4. **Farther ahead** (1,800 m): with 1 it wins nothing; alone it was only reckoned by an earlier table that was too dark (45 % to 40). Not worth it.
5. `mine-chores`' "what should win most" is on main already (`rock/again.rs`, by `dig-speed`).

## The dead door

- **Mended, and digging again was not enough:** 200 more rounds left mine 4's door (place (3, 0, 3)) dead. It points across the first metres of the door beside it; the only way out is a tight bend at once, and a line always began with 16 m of straight. Now a place that still has a dead door after its 8 rounds gets up to 40 more, and every second one may bend after 10 m (`AGAIN`, `at_door` in `mine/lines.rs`). Every other place is dug as before.
- **Counted at the game's settings:** the 800 places of the older reckoning and 3,000 more: 6 had a dead door, none has one now; 9 s at most for such a place, tracks alone. With the few tries of the tests: 8 of 800 dug again, none left; in the reckoning's mines 1 of about 10,800 is still dead by those settings.
- **Only such places change:** the lines of the 800 places before and after, the game's settings: 799 the same to the last digit, and mine 4's (3, 0, 3). No golden file changes.
- **Seen to fail:** the count finds the door on main's code; the test `a_dead_door_is_dug_again` failed with plain further rounds, and rides every way of the place now.

## Not known

- With the game itself running beside it: not measured. It should lie between quiet and busy.
- The mixed rock the user chose: its faces and looks were not timed.
- A place was shown by itself: looks that go on through a door into the next place are not in it, nor rails and ties as meshes of the game.
- "Late" is counted at the door. A place is seen through the door before that, up to 205 m or 10 s; for that, count what has under 10 s.
- Other PCs: only reckoned. The rock of the six mended places: not looked at.

## For the round `mine-5`

**Decided by the user:** places always fresh; a dead door is dug again; a late place must never happen, the game waiting is only the net.

**To decide:**
- How long may the start take? For everything within 600 m, four threads, PC quiet: 17 s in the middle and 56 at worst as built, 10 and 39 together. All cores may help, nobody rides yet.
- Which PC is the slowest it has to hold on? Half as quick as a busy Gaia needs all of 1 to 3 and is still late now and then.
- How many threads may it take from the game: four here, six help only a little.

**To build, in this order:** the branch `endless` onto main (the dead door is there already); threads together on the nearest place, and breaking off; the mixed rock's cost measured, then the showing made cheaper; places coming and going in the game itself (nothing of that exists); then this ride again with the game's picture.

## How it was measured, and traps

- `ahead_ride --seed 1 --minutes 10 --threads 4 --shown 1`; `ahead_cost --places 90 --shown 90`; `ahead_reckon --times gaia --only pcs` (or `shown`, `ideas`, `team`); `ahead_reckon --blind 3000 --seed 101 --game 1`.
- **The clock of the wall lies while other panes work:** a first ride had 4 of 17 places late with the rock alone, because its threads got half their time. The ride's clock now goes by the work the digging threads get done.
- **"PC busy"** is my own programs side by side, 6 to 11 threads, and now and then other panes' builds.
- **What clashed** when `impl-mine-5` came onto main: `notes/STATUS.md` only; main's side was kept. `notes/rounds/mine-5.md` is on the branch.
- **Tests:** every test of `minecart_gen` passes on the branch; those of the game's own crate were not run.

# The brief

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
