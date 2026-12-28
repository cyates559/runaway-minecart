# `mine-obstacles`: the user's obstacles in the endless mine, then the dead end choices

**Where it stands (2026-12-28, `mine-obstacles-f`):** round A and the first dead end switch are on main. The other endings and highway exits are finished and proven on the branch `mine-obstacles`; **nothing of it, nor the rocks rule, lands before the user has ridden it** (`ride-endless-all-ends.cmd`). See "The other endings, proven". The file with main as it is, `ride-endless-dead-ends.cmd`, stays too.

Two rounds, each ending in a file the user rides. **Round A is this pane's. Round B is the next pane's** unless your memory is still whole when A has been ridden.

## The user's words (`notes/DECISIONS.md`, 2026-12-27, the obstacles' grill, rounds 1 and 2; 2026-12-24 for the looks)

- *"I also would like the other things we've been waiting on built in with this.  More obstacles types, dead end choices"*.
- What comes first: the set they picked on 24 December goes into the endless mine, as a file to ride.
- A boulder with no sign before it: *"Bare ones too, I judge in the ride"*.
- The dead end choices, in full in DECISIONS. The heart of it: *"I want track to come to an obvious end right after a switch that's not in a multi-lane area (I call the multi lane areas highways).. so the player has to make a more suprise decision. We can end the track in any way (randomly based on the seed/location as usual)... there can be a buffer stop, there can be mangled rails that just end (and send the cart flying off), there can be a boulder on the track as we've tested in other areas... and the track can even continue on after the boulder... we want to try to not reduce number of actual good choices a player can make (at intersections)... it's why I see most of the dead choices being sprinkled on top of the existing track (adding new choices that quickly come to an end in one direction insetad of turning good choices into dead ones). A dead end choice is any route/choice I can make at a junction that causes automatic death/ end of game... we have these on highways now in the endless mode and they are great, but outside the highways is mainly what I'm after."*
- Which way ends: either, by seed and place. Where: *"anywhere, even a highway exit, as long as you can see it a bit before the switch/choice point"*. Behind a boulder: mostly a short piece of track for show that soon ends or runs into rock; now and then a boulder on a real track that another way still reaches.
- **"Highways" is their word** for the stretches with tracks side by side. Use it with them.

## The other endings, proven (2026-12-28, `mine-obstacles-f`)

**What is built** (`mine/lines/dead.rs`; what a dead end ends at is `Dug.dead`). Mines 1 to 40, 725 km of track, 161 dead ends: 46 buffer stops, 49 rails that end, 31 boulders behind a stop, 35 bare boulders.

| Where | How many |
|---|---|
| To the side, from a single track | 113 |
| A highway's exit (60 m clear of a closed lane's stop: it would hide the end) | 19 |
| A boulder on a real track that another way joins further on | 23 |
| Straight on ends, the leaned way is good | 6 |

- Behind a boulder there may be track for show; behind rails that end there is none.
- **Never judged by the user:** straight on's end is seen from 38 m before it, lowered from 45 by `mine-obstacles-e` to find any more than 4 of them (`SEEN_AHEAD`, in the code and in its test).

**For the user to judge: can the end be seen in time?** The page with every kind, not in git: `screenshots/mine-obstacles/ends/index.html`.
- With the red lantern: yes, from 30 m before the switch as a dot, from 15 m clearly.
- Rails that end and bare boulders: hardly, even 4 m before the switch. A boulder has the colour of the rock behind it. The headlight shows it only after the choice.
- Straight on: the player's own cart also covers the end.
- Mines 5 to 40 looked at by hand too (`MINECART_DEAD=5-12`, two or three ranges side by side): two ends are hidden 30 m before the switch, but seen from 28 m (mine 34, place 1,0,11) and 22 m (mine 11, place 1,1,7); both became plain stops with the lantern. Left so: "a bit before the switch" holds. The gate looks at mines 1 to 4 and five more places.
- In the dug rock a boulder that would lie on a bridge becomes a plain stop: about every third one (10 of 25 in mines 5 to 20).
- The test asks only for a clear line of sight, so it says nothing about this. No sign was invented: the look is the user's.

**Ridden hidden into each kind** (`target/keep/tools/endrides.sh`; mine and the letters for `--choose`). All came off at the metre and in the way they should:

| Kind | Mine | End at |
|---|---|---|
| To the side: bare boulder / boulder behind a stop | 26 RR / 46 L | 384 m / 349 m |
| To the side: rails that end | 16 RL, 37 RRR | 381 m, 464 m |
| Exit: bare boulder | 9 CCR, 51 CCRR | 480 m, 438 m |
| Exit: rails that end / boulder behind a stop | 2 CCCCCCR / 20 CCLL | 1,141 m / 1,206 m |
| Real track: bare boulder / behind a stop | 39 RL / 44 RRCCR | 740 m / 1,213 m |
| Straight on: bare boulder / rails that end | 32 CLRRC / 16 CRRCCCC | 1,596 m / 1,592 m |
| Straight on's good way, leaned | 32 CLRRL | rides on, past 1,850 m |

- Not ridden in the game: a plain stop at an exit and on straight on (the stop itself was ridden to the side in mine 8).
- Two or three games at once made places come 7 to 29 s late (mines 32 and 44); each alone, none was late. Such rides: start one when the one before has begun to ride, and judge lateness only alone.

**The ten hidden minutes from the ride file** (01:25 to 01:35, quiet PC, mine 1): 600 s, 38 switches, no wreck; no place late (nearest 367 m), no error; wait 3.0 s; pictures a second 231, least ten seconds 176, longest picture 28 ms; 2.85 GB. As fast as main (227, 175, 34 ms). Its game, `target/ride/all-ends/minecart.exe`, is that of 562c8ba0; only tests and notes have changed since.

**Tests**
- `whatever_lies_in_the_way_can_be_passed` was red: it started its cart before the new boulder on a real track (mine 11). It now comes by the lines that join behind the boulder, as a player does. No obstacle was moved for it.
- `a_closed_track_ends_the_ride` (was `a_boulder_ends_the_ride`) rides rails that end too and checks the cause.
- `dead_ends.rs`: every line leaves and joins others where they really are; no exit within 60 m behind a closed lane's stop; five more places where straight on ends.
- **Eight planted faults, all caught.** One was not at first (lines past a straight end left on the wrong track): that is what the check of joints is for. `target/keep/tools/plant-ends.sh`.
- **Marks:** the cavern's and the tunnel ground's lines and rails in `the_same_mine_on_every_machine` are new, since track is added there; all doors, the chasm and the shaft stayed. Linux and macOS are compared by GitHub's CI when it lands.
- The empty picture (mine 1, `--place 0,1,5`, line 0 at 199 m) was the first start of a newly built game; taken again it is fine.

**Tools** (`target/keep`, not in git): `kinds.exe <first mine> <metres> <seconds>` finds rides that reach each kind early (source `tools/kinds_tmp.rs`); `endlist.exe 40` lists all; `tools/ends.sh`, `endsheet.ps1`, `crop.ps1`, `ridesheet.ps1` make the pictures; `tools/quietall.ps1` is the ten minutes.

**Do not touch, commit or delete** the three `ride-endless-*.cmd` and their games in `target/ride/` (`endless`, `dead-ends`, `all-ends`). `site/` is left alone: its lines are the user's, the orchestrator asks them. Never a game without `--hidden`.

## The file with the first dead ends (2026-12-27, `mine-obstacles-e`)

`ride-endless-dead-ends.cmd` (not in git, like the other one: do not commit or delete it) starts `target/ride/dead-ends/minecart.exe`, main at f8dda4a4: the shorter wait and the first dead end switches.

- **The hidden ride from that file, 23:11 to 23:21, mine 1:** 600 s, 37 switches; no place late (nearest 378 m), no error, no wreck; wait 4.3 s; pictures a second 227, least ten seconds 175, longest picture 34 ms; 2.8 GB. Another pane's game ran in the first ten seconds; no figure is off for it. Two dead end switches passed.
- **A hidden ride into a dead end, the first in the game itself:** mine 8, no lean at the first two switches, a lean to the right at the third (1,239 m, 74 s): the buffer stop at 1,262.9 m, 18.4 m/s, 1.3 s after the switch. The wait there was 9.9 s. The file's opening lines name this spot. (`target/keep/tools/deadend.sh`; pictures in `screenshots/mine-obstacles/raw/end8CCR`.)
- A mine with a dead end early for who never leans is found by `target/keep/early.exe <from> <to> <metres>`: in mines 1 to 24, one within 1,500 m.
- Two games and a build at once made mine 8 wait 38 to 43 s and one place come 13.5 s late: that says nothing about the game, only that such rides are done one at a time.

## Rocks behind a join (found 2026-12-27; mended on the branch, not on main)

**Mended (`mine-obstacles-e`):** no rocks where another line joins in the 30 m before them (`JOINED` in `mine/in_way.rs`): they lie at a later spot or a rail is missing instead. The test rides every way that joins before rocks (`rocks_are_passed_by_whoever_joins_before_them`; other mines with `MINECART_JOINS=4-9`).

| Mines 4 to 9, 270 places | Falls of rock | Came off, easy | Came off, hard |
|---|---|---|---|
| No rule: joined within 15 m / 15 to 30 m | not counted | 27 of 70 / 0 of 12 | 65 of 70 / 1 of 12 |
| Rule of 15 m: 15 to 30 m | 90 | 0 of 32 | 6 of 32 |
| **Rule of 30 m** | 75 | none | none |

- **Its price: fewer rocks.** In mines 1 to 3 (135 places) 38 falls, where the first count had 71. Not made up for: how often is the user's to say.
- No line changes and no mark of a mine changed.

What was found:

In `speed`'s hidden ride the driver program ran into fallen rocks at 7,755.7 m of mine 11348424088564981510: place (3,0,10), line 0, rocks at 249.5 m.

- **Seen in time: yes.** `fair` asks for a free look from 53.7 m (2.4 s) before, on every way there.
- **Dodged: hardly.** Another line joins 5.2 m before the rocks and bends (about 75 m radius) until just before it joins. The bend pushes the cart about while it is being tilted. Leans held still, 108 tried: 6 pass on easy, 0 on hard. On the line itself, without the bend: 17 on easy, 0 on hard; the driver program passes there on both.
- **Why it was laid:** `in_way::Track::asked` asks for steady track on the line itself only. `Rails::seen` looks along the lines that join, the steadiness rules do not.
- **How often** (mines 1 to 3, 135 places, laid things before `fair` sorts them; driver program at 22 m/s): of 71 rocks, 24 ways join within 15 m before them; it wrecks on 8 of the 24 on easy, 18 on hard. On the 80 other ways to rocks: never. Missing rails: 136 such ways, 0 on easy, 4 on hard.
- **Proposed, not tried:** no rocks where a line joins in the last 30 m before them (a later spot or a missing rail instead); or ask the steadiness rules along the joining way too. It moves obstacles, so marks change; the test is the count above, red before it.
- The probe: `target/keep/rocks` (not in git), `joins.exe 1,2,3 1` in 31 s; with a third argument `3,0,10` one place and the held leans.
- The picture of 1.3 s after that wreck was not looked into: the log gives the game's own work in it as 10.6 ms, so the time went elsewhere.

## Handoff to `mine-obstacles-d` (2026-12-27, from `mine-obstacles-c`): round B

**Why a fresh pane:** my memory was summarized. **No code of round B is written.** What stands here under "Read in the code" is from reading, nothing of it tried.

**Your job, in this order:**
1. One dead end switch, laid by the seed in the endless mine, at two or three places.
2. Pictures of it from the seat, before the switch and at it, to the orchestrator. **Stop there until the user has seen them**: no numbers are tuned before that.
3. Then the rest of round B, and a second file to ride with its own copy of the game (own name, own folder under `target/ride/`), ridden hidden for ten minutes first. Nothing lands before the user has ridden it.

**Read:** the user's words at the top of this file; "Round B"; "What has to stay true"; DECISIONS, 2026-12-27, "the obstacles' grill, round 2: the dead end choices" and the last section. The user, after riding round A: *"the obstacles don't add much on their own, but i wonder if adding the dead end choices will add more stuff to avoid in the game"*. **Not:** the handoff to `mine-obstacles-c`, but for its commands (the checks, `quietride.ps1`, `--views`) and "How it hangs together".

**Read in the code:**
- *Lines* (`mine/lines.rs`, `lines/links.rs`): `Places::dig_once` lays lines from door to door, then links between them (`barest`, `join`), then small drops (`small`); `Places::dig` lays what lies in the way last. `Work::seats(true)` gives the spots where a switch to leave a line can stand; it keeps clear of other switches, highways, highlights and a line's ends, so a highway's exit needs a rule of its own.
- *A line has no way yet to end nowhere:* `End` is a door, a spot on a line or, while digging, a lane. `join`, `lay` and `judge` all want a goal to arrive at, and `judge` the usual speed there.
- *An end for the cart is there already:* `Dug::stops` (line, metre) closes a line; `Net::leads` counts a way that meets a stop as not leading out; `Ways::open` lays a first segment on every way out of a switch; `in_way::What::Closed` is a stop or a boulder at such a metre, drawn and hit. A highway's closed lane goes on behind its stop; a short dead way would not.
- *Not looked at:* mangled rails that end and send the cart off, in the endless mine; what the drawing and the rock do with a line that just ends; how the driver program chooses at a switch with a dead way (`leads_out` is what the tests ask).

**Two ways to lean:** the user wants both that straight on ends and that the leaned way ends. The first means that at such a switch the good way is the one that leaves, which a new way laid on top of good track does not give by itself. How it is laid is open; no good choice may be lost by it.

**The marks** of the mines change in round B, since lines are added; round A's rule "do not make them anew" is for round A only. Say so when you make them.

**Do not touch, commit or delete:** `ride-endless-obstacles.cmd` and `target/ride/endless/` (the user's round A file and its game). `target/keep/tools` has the helpers, `target/keep/copy` a copy of that game for hidden rides.

**Always:** never a game without `--hidden`; if the user starts a ride, stop everything heavy (`target/keep/tools/watch-rider.sh <seconds>` ends when they do); read your tell file before every commit; if you are summarized, say so at once: I did not, and told the orchestrator the opposite by mistake.

## Round B, the first switch (2026-12-27, `mine-obstacles-d`)

**What there is:** a short way out of a new switch on single track, 24 to 28 m to a buffer stop with its red lantern, 3 m of track behind it, then rock (or, over a chasm, the end of its trestle). One leans to die, straight on is the good way. It goes to either side by the seed.

- **Laid last, on top** (`mine/lines/dead.rs`, `Work::dead_ends`; `Settings::dead_ends`; `End::Nowhere` is the end of such a line). Every other line is the same with and without them: `examples/dead_ends.rs` asserts it in 48 places of 8 mines, and lists each one (`cargo run -p minecart_gen --example dead_ends -- 8`).
- **First guesses, untuned:** one for 400 m of track is asked for; 26 were laid on 134 km (one in 5 km), so room is what limits it, not the number. It wants 30 m of straight before the switch, 20 m after it, 60 m to another switch, 20 m to a small drop, the stop 3.4 m beside the good track, and a free look at the stop from 30 m before the switch (reckoned on the lines, not in the dug rock).
- **Pictures** (not in git), `screenshots/mine-obstacles/dead`: `sheet.png` as from the seat, `near.png` with the middle enlarged, and a folder for each place. Made by `target/keep/tools/dead.sh target/keep/dead.txt`, then `deadsheet.ps1` (20 s). Passage: mine 1 (0,1,5) line 1 at 484.3. Cavern: mine 2 (0,0,1) line 2 at 144.8. Chasm: mine 5 (1,0,3) line 1 at 264.2.
- **What they show:** the rock, the timber, the gravel, the switch stand and the trestle take it as any other switch. The stop is red and lit, but *small*: from 30 m before the switch (1.6 s) it is a dot, from 15 m (0.8 s) one sees what it is. In all three an ordinary lamp post stands close by the stop and competes with its red.

**The user's answer (2026-12-27, about 21:12):** *"I like the dead end switches for now lets add them"*. Told that the end is easy to miss, they keep it as drawn.

**Checked:** `tests/dead_ends.rs`: no other track changes and no way on is lost (24 places); every end is seen from 30 m before its switch in the dug rock (19 looks in 8 mines, 4 mines in the gate; `MINECART_DEAD=1-24` for more). Red on three planted faults: laid before the small drops, without a stop, laid without the look. The marks of the cavern, the chasm and the tunnels in `the_same_mine_on_every_machine` are made anew, since track is added there; the shaft's and all doors' stayed. `net.rs` lets a track end right behind a buffer stop.

**The named rides (`--mine`, `--place <name>`) have no dead ends** (`Settings::named`): they stay as they were ridden. The first whole gate found that they had them, three tests red of 484; all three green since.

**The hidden ride (2026-12-27, 21:50 to 22:00, quiet PC, mine 1):** 600 s, about 11.5 km, 37 switches; no place late (nearest 383 m), no error, no wreck; wait 4.3 s; pictures a second 232, least ten seconds 177, longest picture 29 ms; 2.9 GB (round A's ride: 230, 173, 31 ms). It passed **two dead end switches**, at 3,342 m and 4,891 m, both to the right, and took neither. Nobody has run into such an end in the game itself yet; that is ridden only by the cart of the tests. Made with `target/keep/tools/quietdead.ps1` and a game of its own, `target/keep/dead/`.

**Left of round B:** straight on ends and the leaned way is good; mangled rails that just end; the boulder, with and without track for show behind it; a boulder on a real track; a highway's exit; how often; the file to ride. *An idea for straight on, not tried:* cut a good line in two where a bend begins: straight on becomes the short dead way, the bend the way out of the switch; no choice is lost and no new good track is needed.

## Round A: what they picked, on the endless mine's track

**Builds.** The endless mine lays only a jump gap and a buffer stop on a closed track of a highway today (`Ways::piece` in `mine/net.rs`; closed tracks by `Work::changes` in `mine/lines/road.rs`). Into it go, laid last and by seed and place:
- on a highway's closed track, in place of some buffer stops: a boulder behind a buffer stop, and a boulder with nothing before it;
- on single track: one rail missing, with its ends curled aside or snapped off and the timber under it broken; rocks fallen on one rail (a slide, a handful, a slab).
- Not the wood platform to lean under: it stays out until the user's mining equipment is sketched (`notes/rounds/obstacle-sketches.md`).

All of it exists and is checked on the test yard (`--lap obstacles`; `yard/obstacles.rs`, `track/sheet.rs`, `fallen.rs`, `rocks.rs`, `bite.rs`, `hazard_dress.rs`): `notes/rounds/obstacles.md`, "The build". Use it; draw nothing new.

**How often** is your first try, said in the file's opening lines; the user judges it in the ride. Harder the deeper one is (PLAN, `mine-6`).

**Ends in** `ride-endless-obstacles.cmd` in your folder, its own copy of the game (read `X:\Games\minecart-endless-2\ride-endless.cmd` for how), ridden hidden by you for ten minutes on a quiet PC first. Nothing lands before the user has ridden it.

## Handoff to `mine-obstacles-c` (2026-12-27, from `mine-obstacles-b`)

**STATE (2026-12-27, 19:48, `mine-obstacles-c`):** all four steps are done, and the user has ridden round A (`ride-endless-obstacles.cmd`, 20:24). Its game, `target/ride/endless/minecart.exe`, is that of `8abd9a9` (written 18:56) and stays as it is.

- **The ten hidden minutes, 19:12 to 19:22, from the ride file:** mine 1, 600 s, about 11.5 km, 35 switches; no place late (nearest 436 m), no error, no wreck; the wait 4.3 s; pictures a second 230, least ten seconds 173, longest picture 31 ms; 2.8 GB. **Met:** 9 missing rails (7 curled, 2 snapped), a handful, a slab; passed beside: 2 boulders behind stops.
- **Open, for the user's judgement in the ride; nothing tuned:**
  - *The spacing is uneven*: rocks after 213 m already, then 1.9 km with nothing between the second thing and the third and 2.4 km between 6.6 and 9.0 km, but three within 850 m after that.
  - *Boulders are rare, bare ones rarer*: none in those ten minutes; 20 in 1,081 km of track laid, 8 of them bare.
  - *Seen early enough?* In pictures from the cart 25 m before them, the rocks and the snapped rail are small and dark, and the cart hides part of the track. The driver program knows of everything, so that it passes says nothing about this.
- **Two mines to see the rare ones, ridden hidden with the ride file's game, never leaning at a switch** (metres as the screen counts them, 21 fewer than in the log):
  - *Mine 36: a bare boulder* on the track to the left at 348 m, some 20 s after the start. A second one is laid at about 1,600 m, not ridden to.
  - *Mine 7: a slide* on the right rail at 1,686 m, some 95 s after the start, where a bridge goes into a passage; a snapped left rail at 653 m on the way.
- **Planted faults: 20 tried, every check of the round has been red once** (`target/keep/tools/plant.py`, `plant-run.sh`; taken back, never committed). Two of them, in the timber under a missing rail, stayed green at first: the four places of `what_lies_in_the_way_is_drawn_once_and_where_it_is_met` have missing rails on gravel only. Mine 12 (0,0,2), with three over timber, is in the test now, and the test fails if it ever meets no boulder, no rocks, or no missing rail over gravel or over timber.
- **The ride file** says how often things come (60 mines, 1,081 km of track, as laid): a missing rail 0.9 a km, fallen rocks 0.16 a km, 48 closed lanes, of them 20 with a boulder (12 behind a stop, 8 bare). Its game is that of `8abd9a9`; only a test has changed since.
- **Pictures** in `screenshots/mine-obstacles/seat` (not in git): `sheet-1` to `-5` as from the seat, `near-1` to `-5` the middle enlarged; left from 20 m, right from 10 m. All kinds are drawn as they should be. The slab and the slide have the walls' own colour and stand out little, the slab least; that is for the user to judge in the ride.
- **`--place i,j,k` shows the obstacles** since 2026-12-27 (`Lines::lying`; the orchestrator's yes), to look at: its cart does not meet them. Named places and `--mine` stay as they were ridden. The pictures in `seat` were taken before that with a copy that did the same.
- **What a ride met** is counted from its log by `target/keep/tools/met_tmp.rs`, an example kept out of git (`met.exe <mine> <last metre> <log without colours>`): it rides the log's switches again. `seeds_tmp.rs` beside it looks for mines with a thing early; what it finds has to be looked at in the dug rock too (mine 20's slide lies on a bridge, so the game has a missing rail there).
- `--shot-dir` has to exist, or the pictures are lost with an error in the log; `quietride.ps1` makes it now. The first start of a newly built game may draw no rock yet in `--views`: take those again.

**Your job, only this, in this order:** 1. the branch green; 2. the ride file; 3. ten hidden minutes in a quiet window; 4. pictures of each kind from the seat. Everything is designed and written. What seems undecided is a question to the orchestrator (`scripts/tell.ps1 orchestrator "<text>"`), not yours to settle. Nothing lands on main before the user has ridden it.

**Do NOT read:** the rest of this file but "The drawing, and what the dug rock showed" and "What has to stay true"; `obstacles.md`, `mine-5.md`, `into-the-game.md`, `obstacle-sketches.md`; `track/planner.rs`, `yard/`, `mine/lines/`, `mine/rock.rs` beyond the end of `Rock::new`; the placing rules in `mine/in_way.rs` (`Track::asked`, `laid`, `Often`); `derail.rs`; Round B.

**What you may have to touch**
- `minecart_gen/src/mine/in_way.rs`: `fair` (what of the laid things stays once the rock is dug) and `grounded` under it.
- `minecart_gen/src/mine/net.rs`: `Host::met`, `Net::dug`, `Ways::again` (the cart is told of it).
- `minecart/src/plugins/in_way.rs`: `Lying`, `OnLine`, `ground`, and its two tests.
- `minecart/src/plugins/place.rs`: `cuts`, `stretch`, `closed`, `from_afar`, `rock_for_wreck`.

**1. Green: it is.** Left of this step are only the planted faults (below). For whenever you change code: from this folder, in Git Bash; game builds only through `scripts/cargo.ps1`, all in the background:

```
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/cargo.ps1 clippy --workspace --all-targets -- -D warnings
cargo test -p minecart_gen --test in_way -- --nocapture
cargo test -p minecart_sim --test in_way_cart -- --nocapture
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/cargo.ps1 test -p minecart in_way -- --nocapture
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check.ps1 -Quiet
```

- The gate takes about 12 minutes. If a mark of a mine differs after a change (`tests/mine.rs`, `same_rock.rs`, `endless.rs`), do not make it anew: tell the orchestrator.
- Places with boulders, for the pictures: mine 1 (1,0,3) line 2 at 111, behind a stop, snapped rails; mine 7 (1,1,7) line 2 at 326, behind a stop, pressed rails; mine 9 (0,0,9) line 2 at 219, bare, torn rails; mine 1 (1,1,7) line 2 at 109 and mine 2 (1,0,11) line 2 at 139, bare. Rocks: a slide in mine 7 (1,0,3) line 7 at 158, a slab in mine 9 (0,0,9) line 8 at 192, loose ones in mine 2 (1,0,11) line 11 at 126.
- **Each new check wants one planted fault** that turns it red, then taken back: none was tried.

**2. The ride file.** `ride-endless-obstacles.cmd` lies in this folder. It is NOT in git and must not be committed or deleted. It lacks one thing: how often things come, in its opening lines, in player words. Count after step 1: `cargo run -p minecart_gen --example room -- 10` counts what is LAID, before the check against the rock takes some away, so say "about". Its game:

```
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/cargo.ps1 build -p minecart
mkdir -p target/ride/endless && cp target/debug/minecart.exe target/ride/endless/minecart.exe
```

(The debug folder's game is the right one: the user has ridden it all along.) If the game asks for files beside it, look at what lies in `X:\Games\minecart-endless-2\target\ride\endless`; read there, change nothing.

**3. Ten hidden minutes.** Ask the orchestrator for a quiet window of 15 minutes and wait for its time. Then, in the background:

```
powershell -NoProfile -ExecutionPolicy Bypass -File target/keep/tools/quietride.ps1 -At "<date time>" -Seed 1 -Out ride1 > target/keep/ride1.txt
bash X:/Games/minecart-endless-2/target/keep/tools/gsum.sh notes/playtest/<the new endless-*.log> target/keep/ride1.txt
```

`quietride.ps1` here is a copy with this folder's name in it, not tried yet. Good is: no place late, no error, no wreck, pictures a second about those of the game without obstacles (mine 1: mean 229, least ten seconds 171, longest picture 36 ms). A wreck of the driver program at an obstacle is a finding: which thing, which mine, which metre; to the orchestrator.

**4. Pictures from the seat,** of each kind: a missing rail with curled ends, one with snapped ends, broken timber under it, a slide, a handful, a slab, a boulder behind its stop, a bare boulder, and a plain stop. `MINECART_IN_WAY=1-24` prints for each thing a ready `--views` (20 m before it, 2 m over the rails):

```
target/debug/minecart.exe --place <i,j,k> --seed <mine> --over <line> --views <line>:<s>:0:2:20:0 --hidden --window 1920x1080 --shot-dir screenshots/mine-obstacles/seat
```

(Put together from the code, not tried; `--over` wants a line that can be ridden.) `screenshots/` is not in git. Look at every picture yourself, then send the orchestrator the folder and what you see in each.

**Always:** never a game without `--hidden`; read `X:\Games\minecart\.git\tell\mine-obstacles-c.md` after every dialog and before every commit; while the user may ride, run long work through `scripts/unless-riding.ps1`.

**How it hangs together:** `Places::dig` lays things into `Dug::in_way` (lines only). `Rock::new` ends with `fair` and puts what stays into `Way::in_way`: this is drawn and wrecked against. `Net::add` knows `Dug::in_way` until the rock is there, then `Net::dug` replaces it with the same list the drawing has.

### The drawing, and what the dug rock showed (`mine-obstacles-b`, 2026-12-27)

- **Drawn** by `crates/minecart/src/plugins/in_way.rs` (`Lying`: one thing with the line round it; `OnLine`: a line's timber less what broke) and `place.rs`. No stretch is cut within a thing (`cuts`). Everything is also in the mesh for afar, which begins at 26 m: a missing rail is missing there too, or one would see it only at the last moment.
- **The wreck** hits the same faces (`in_way::rocks_near`, called in `rock_for_wreck`), turned and moved as the place is.
- **Laid before the rock is dug, some of it was unfair in it.** Held against the dug rock in 36 places (one of each of 36 mines): of 166 looks from where a thing has to be seen, 28 met rock; 6 of 15 falls of rock lay on a bridge. Stricter rules on the lines alone did not cure it (10 of 81 looks in 20 places), because how a hollow comes out is known only when it is dug. So `in_way::fair` sifts once the rock is there: what is hidden goes; rocks on a bridge become a missing rail; a boulder on a bridge or hidden becomes a plain stop with its lantern. The net is told (`Net::dug`), and so is track that is laid already (`Ways::again`).
- **A bridge's own big beams stay whole** under a missing rail; only the long beam directly under the rail goes.
- `scripts/unless-riding.ps1` took our own test programs for the user's game and stopped the work again and again; mended.
- Tests: `minecart_gen/tests/in_way.rs` (ground, sight, the track laid before), `plugins::in_way::tests` (drawn once and where it is met), `minecart_sim/tests/in_way_cart.rs` (a boulder ends the ride). `MINECART_IN_WAY=5-12` looks at one place of each of those mines.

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
