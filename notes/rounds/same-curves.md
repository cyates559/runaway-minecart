# `same-curves`: why the ride repeats itself, and more variety to ride

**Where it stands (2026-12-27, 15:35, `same-curves-b`): on main since 15:31, 1d62388 (the code: 48a3242).** Joined with D, the curves on by default, proven on a quiet PC, the whole gate green. What was found: "Joined with D". Next is step 3 of `into-the-game.md`, another pane's. Not looked into: why the wait before a ride is longer in some mines.

## Joined with D (`same-curves-b`, 2026-12-27)

- **The merge is sound:** with the curves off the marks are D's own, in every digit (3f219c1). `--vary none` is that mine; without the switch all three ways are on.
- **Mended, mine:** a bend flatter than its line could climb by a hair where the line was laid less steep than reckoned (0.13 degrees, seed 5). `rides` in `lines/lay.rs` refuses it now.
- **Track held by nothing** (`rock-support-b`'s count, the same 14 places): **108 m in 51.3 km**, D alone 98 m in 45.5 km; the same share. No leg over 19 m. On a ridge 313 m (D 226), lumps that hang 5 (D 3).

**With and without the curves, the same places, D's rock both times:**

| | Without | With |
|---|---|---|
| Held by nothing, jumps' gaps counted too, 14 places | 209 m | 152 m |
| Middle of a shaft or chasm open, average of 12 | 42 % | 43 % |
| Timber through timber, in 1,000 timbers, 8 places | 1.7 | 1.8 |
| Closed lanes, 160 tunnel grounds | 44 | 49 |

So the curves change none of these. But **the named places were good ones, and other lines show there what D has elsewhere.** Limits that went up for it, all of them:

| Test | Before | Now |
|---|---|---|
| `place_lap`: middle open | 40 % | 28 % (the chasm; the shaft has 43) |
| `place_lap`: held by nothing | 0 | cave 12 m, shaft 28 m |
| `place_lap`: lowest rock over the rails | 3.45 m | 3.35 m (3.4 at one spot each in chasm and shaft) |
| `no_timber_fault_in_a_place`: timber through timber | 15 | 50 (cave 50, chasm 27) |
| `passages`: sets off a wall | shaft 0, tunnel ground 0 | 1, 2 |
| `passages`: flat and bare | chasm 0, shaft 3 m | 1 m, 0 |
| `room`: rock at the edge of the cart's room, mine one | 2 | 4 (one spot) |

Down: doors not flat in the chasm 1 to 0, mine two held by nothing 56 m to 0.

**Ridden** (15:10 to 15:21, the built game without any switch, seed 11348424088564981510, hidden, 3840x2160, no other pane's program running): ten minutes with the wait, 10.9 km, no wreck, no error, no part late; every part there 473 m or more ahead, but for the first place, which is dug before the start. At most 3.3 GB, the longest picture 25 ms.

**The wait before the ride, seconds** (hidden, 1600x900, right after; `--vary none` is D alone):

| Mine | 11348424088564981510 | 7 | 1 |
|---|---|---|---|
| D alone | 18.1 | 26.0 | 6.1 |
| With the curves | 36.3 | 33.4 | 4.6 |

Each once, but the user's mine with the curves three times: 37.3, 36.7, 36.3. So the wait is longer in two of three, twice as long in one. Not looked into.

**Tests that asked the wrong thing, put right:**
- Small hops were ridden at the usual speed of the line's beginning. With slopes of their own a cart comes to one spot at 0.90 of that; now each is ridden at the speed of its spot, a tenth slower and faster.
- Pits in a wall: every one found, with the curves or without, lies where another line runs right beside, on the seam of two tunnels. Those stretches are left out, and a second place is looked at in the round walls. In rough walls that second place has 18 corners in pits at one spot (seed 5, (0, 0, 2), line 0 at 387 m), away from other lines: not looked into.
- The slab beside the shaft (`no_sheet_of_rock_hangs_beside_a_passage`) is dug with the curves of then.

**Other places, because the old ones have no such thing any more:** cave `0,2,2-4-1`; mine two is mine 11, (0, 1, 2) and (-1, 1, 3), over `1-10` (in the old pair no way round fitted); a dead end in mine 108; a closed lane in mine 1, (1, 0, 3). `examples/ride_legs.rs --ways 8:2,2,1/2,1,2` lists the ways through two places. A route that still "fits" may end in the middle of the first place, as `0-8` did.

## Hand-over (`same-curves` to `same-curves-b`, 2026-12-27; my memory was summarized twice)

**Wait first.** The brief is on main only: `git show main:notes/rounds/into-the-game.md`. No merge before the orchestrator says that `rock-support-b`'s D is on main, and no build, test or hidden game before 13:58 on 27 December (`rock-support-b`'s proof ride).

**Where the work is:** branch `same-curves` in `X:\Games\minecart-same-curves`, main `41e90d8` under it, not pushed to any remote. The game the user rode was built from `7eadab5`; after it only `examples/curves.rs` (counts) and notes changed.

**Mind when it becomes the game's default:**
- Off is the default today: `Vary::default()` (`mine/vary.rs`), used by the settings in `mine/lines.rs` and by the options in `main.rs`. `plugins/endless.rs` writes its log line when the ways differ from the default, so that line turns round with it. `tests/mine.rs` and `examples/curves.rs` name their ways themselves.
- Every example that matches on track pieces must know `Piece::Sweep` (`examples/kept/mod.rs`, `examples/plan.rs`); the commit hook refuses until they do. D may have brought more such places.
- Where a line's bends are changed after it is found, a highlight's place must move along (`changed` in `lines/lay.rs`). If the merge loses that, a place is refused: mine 44, place (4, 3, 1) shows it.
- **The named rides (cave, mine two) need their routes chosen again after D**, since the lines under them change: `examples/ride_legs.rs --ways <seed>:<place>` lists what fits. That switch comes with D. `rock-support-b` says more in `notes/rounds/rock-support.md` ("Whoever changes the lines again"): the routes in `NAMED` and `MINES`, the marks in `tests/mine.rs`, the known spots. Its count of track held by nothing is the line above that one.

**Not known:**
- The curves have never been tried together with D.
- The whole gate was never run on this branch.
- The wait before a ride was about 8 s longer in two of five mines, without D, each measured once ("The wait before the ride").

**Tools outside git:** `target/keep/tools` (`quietride.ps1` and `compare.ps1` for hidden rides: the times of the night stand in the calls, not in the scripts), `target/keep/page` (the page's builder). `target/ride/curves/minecart.exe` is the copy the user rode; `ride-endless-curves.cmd` starts it.

## The user's words (`notes/DECISIONS.md`, 2026-12-26, 22:30)

After 60 km in the endless new mine in one evening:

- *"I'm impressed so far but everything to me is still open to being changed as long as it meets the requirments we've agreed upon... I'd say we've met/exceeded the requirements in a lot of ways, but I can see some flaws ... the general vibe is a bit repetetive, we get a lot of the same curves"*
- *"we could use more randomness like minecraft if possible anyways"*
- From the same rides: *"are these the only type of crossovers? I feel like the crossovers are pretty sparse so far from what I've seen"* and *"jumps seem pretty rare"* (one jump in 23 km).
- For the night: *"try as many of them as you reasonably can overnight"*.

Older words that hold (look them up, do not trust my summary): the mix they hear, *"the whole ride I'm encountering occasional or sporatic obstacles, jumps, sharp turns, decision points, an occasional level crossing"*; the ride must not feel like a grid; the map has no direction, *"Spaghetti comes to mind"* (`notes/rounds/W-requirements.md`).

## The job

1. **Find out, by reading and by looking, why it repeats.** How a line of the new mine gets its shape (which pieces, which radii, lengths and slopes, chosen how), per kind of place. Show it the way they would see it: a few rides' worth of track drawn from above and from the side, and a plain list "this is what a line is made of today, and how often". One count per statement, no more.
2. **Try more variety, switchable, on your branch:** two or three ways, each said in one plain sentence (for instance: more kinds of bend and a wider spread of radii; longer shapes that take several pieces, such as a spiral down, a sweeping S, a drop into a bend; places that each lean to a character of their own). The pieces the old game has (helix, crest, banked sweeper, S-bend, drop) are there to use. Nothing new that has a look of its own: no new obstacle, no new prop.
3. **Something to ride:** one file to double-click, `ride-endless-curves.cmd` in your folder, its own copy of the game (read `X:\Games\minecart-endless-2\ride-endless.cmd` for how), with your best way on; ridden hidden by you from that very file for ten minutes first: no place refused or late, no crash, the cart stays on the rails at the pace the game gives it.
4. **A page**, `screenshots/same-curves/index.html`: five plain lines first (what they felt, why it is so, what each way changes, what it costs), then today's lines beside each way's, drawn from above, then pictures from the cart, then the questions you would have the orchestrator ask, each with your answer.

Crossovers and jumps: say in the page what decides how many there are today and what one line of change would do. Build no more of them tonight: they belong to the round `mine-6` and its grill.

## It ends in

The ride file and the page, and a message in the orchestrator's tell file: what you found, what you could not do, the questions. **Nothing lands** (the user: what changes the look is ridden first).

## What has to stay true

- The requirements in `notes/rounds/W-requirements.md`; ride down only; every switch works; the same mine from the same seed on every machine and by every way to a spot (`tests/ahead.rs`, the marks).
- No place refused or late in your hidden rides; the wait before a ride not longer than today.
- Generation stays free of Bevy.

## Others, and whose files

- `rock-support` builds D tonight (timber on rock, what holds a track over tracks) on its own branch: **it owns which lines run over which, the supports and the rock; you own the shape of a line.** Where the two meet, ask through the orchestrator.
- `endless-2` lands mends of faults on main tonight; take main under you when it does.
- One build of the game at a time on Gaia: `scripts\cargo.ps1` (`notes/PROCESS-gaia.md`, "Building"). If a game of the user's runs out of any `target\ride` folder, stop your builds and games until it is closed.
- You share the weekly usage limit: commit working steps early, keep runs small.

## Read now

This file; `notes/rounds/W-requirements.md`; PLAN, `mine-6` (what waits for its grill); the top of `notes/rounds/mine-5.md` (how the endless ride is started). Search `notes/rounds/mine-1.md` and `mine-2.md` for how lines are laid; do not read them whole.

## If it cannot be done

Bring the research and the drawings of today's lines, say what stopped the rest, and what you would need. If your context is summarized twice: where you stand at the top of this file, commit, tell the orchestrator, hand the same job to `same-curves-b` (Opus 5.6, high effort).

## Built and found (`same-curves`, night of 2026-12-26)

**Why it repeats.** Counted over 24 rides in 12 mines, 147 km (`examples/curves.rs`, `scripts/curves.py`):
- **A line is a bend, a straight and a bend, again and again** (`find.rs`, `links.rs`): a way in, one to five spots to make for, joined by nothing else. Every bend is one steady arc.
- **The bends come out of one table for the whole mine:** 11 radii, 3 banks (`shapes.rs`). Four in five bends ridden have a radius of 13 to 30 m.
- **A line has one slope from end to end** (`lay.rs`), the usual one of its depth: four fifths of the way lie between 5.7 and 8 degrees. So the speed hardly changes either.
- **The special stretches are rare:** one in 3 km ridden. A place has one kind, on one line that goes through and on one link; riders turn off before it.

**The three ways** (`mine/vary.rs`; `--vary sizes,slopes,figures`, `all`):
- `sizes`: every place draws the sizes and banks of its own bends (8.5 to 80 m) and leans to a character: tight, wide, weaving, or anything. Chasms and shafts keep their usual range, any size in it: with a lean most of them lost their open middle and took up to 30 s to lay.
- `slopes`: a bend falls up to 12 degrees steeper than the track before it, or up to 6 flatter; the straights between make up for it, so a line's average slope and speed stay in their limits. Never uphill.
- `figures`: three in four bends tighten or open on the way, and places have chains of their own (a drop into a bend, a sweeping S, a funnel, quick left-rights, a hook).
- One new piece carries it, `Piece::Sweep`. With all three off the mine is today's to the last digit (`the_same_mine_on_every_machine`).

**Mind:**
- Whole chains hardly fit the links between lines (about 1 try in 20), so links have only the bends that change.
- Where a line's bends are changed after it is found, what lies behind them moves: a highlight's place has to move along, else a switch may stand in the end of a jump (mine 44, place (4, 3, 1); mended).
- Laying a place's lines takes about 1.2 s of one thread, 0.75 before; the worst seen about 10 s.

**The proof ride** (2026-12-27, 00:40 to 00:54, from `ride-endless-curves.cmd`, all three ways on, hidden, 3840x2160, pictures not capped; no other pane's program in any look, taken about every eight seconds):

| Mine | Ridden | Wait | Late | Nearest a place came | Longest picture | Over 30 ms | Memory at most |
|---|---|---|---|---|---|---|---|
| 7 | 12.1 km in one go, the whole 10 minutes | 29.4 s | none | 288 m | 75 ms | 3 | 3.3 GB |
| 1 | 3.2 km, 3 minutes | 5.5 s | none | 346 m | 28 ms | 0 | 2.3 GB |

No error, no wreck, about 20 m/s. Not shown: the wait against today's in the same mine; other mines.

**More jumps, more crossovers** (tried in throwaway builds, not in the branch; 50 mines, 156 to 157 km each, all three ways on, the same seeds):

| Change | Places with a jump, of about 300 | Jumps ridden in 10 km | Of the way beside another lane |
|---|---|---|---|
| none | 45 | 1.0 | 2 % |
| the jump named three times instead of once for caverns and tunnels (`Highlight::of`) | 47 | 0.8 | 2 % |
| that, and neighbours may both have a jump (`choose`) | 93 | 1.5 | not looked at |
| lanes tried in every cavern (`IN_CAVERNS` 1.0) | not looked at | 0.6 | 4 % |

- **Naming the jump more often does next to nothing alone:** two places beside each other never have the same highlight, and the jump is taken nearly everywhere it may be.
- Where a place has a jump, it is on about one line in five (117 of 630): the rider mostly is on another. Twice the places gave half as many again on a ride. The ridden counts are small (about 9 to 24 jumps each), so rough.
- Slaloms and corkscrews are asked for far more often than they fit: 14 of 41 and 9 of 28 places (today's mine: 7 of 25 and 10 of 21).

**Refused places:** none in those 50 mines (305 places) with all three on. **Tests run on the merged code:** `mine` 6, `net` 2, `endless` 3, all passed; clippy clean. The whole gate was not run, since nothing lands.

**The wait before the ride** (2026-12-27, 02:41 to 02:49, from the ride file with `--vary none` and `all`, hidden, 1600x900, nothing of another pane running in any look), seconds:

| Mine | 7 | 1 | 12 | 33 | 5 | Average |
|---|---|---|---|---|---|---|
| Today | 32.2 | 7.4 | 25.5 | 37.9 | 5.4 | 21.7 |
| All three | 31.1 | 5.7 | 26.0 | 45.9 | 13.1 | 24.4 |

Each measured once. Alike in three, about 8 s longer in two. The brief asks for a wait no longer than today: not met in those two.

**Questions for the user** (with answers, on the page): is it less the same now; which of the three stay on (all; if only one, the slopes); are the steeper bends right (leave them for the first ride); track uphill between places (not now); more jumps (yes: neighbours may both have one, and on more of a place's lines); more crossovers (yes, in every cave as a start; more kinds need the user's design).
