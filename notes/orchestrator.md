# The orchestrator's memory

Rewritten at every break in the talk, two pages at most. How to work is in `.claude/skills/orchestrator/SKILL.md`.

**The clock:** look at it (`Get-Date`) before writing a time. On 2026-12-26 the notes and DECISIONS headings between "noon" and "afternoon" ran about two hours ahead (the mixed rock landed at 10:59, not 13:00), and those from "14:45" to "15:10" about a quarter of an hour: the hand-over was at 14:50.

## Where it stands (2026-12-26, 15:00 by the clock): a new orchestrator pane has read up and greeted the user

**The user is riding the list in `X:\Games\minecart-impl-mine-1\ride.cmd` right now** ("I can test my ride version really quick"): the mixed rock and the tunnels, as of 12:12, with the known black faces. Look for a new session in `X:\Games\minecart-impl-mine-1\notes\playtest` and ask them how it was. They know there is "no endless mode yet". Greet them in ten lines: what the ride showed is theirs to say first.

**Read every new heading of the tell file at the start of each turn** (`Select-String '^## 2026'` on it, then every message since the last one read: the last read is 15:12 from `endless-2`). I missed two reports for an hour and a half at noon by reading only the tail.

**`endless-2` builds round `mine-5` since 15:40 (Opus 5.6 high, the user's go): the endless mine in the game.** Brief: `notes/rounds/mine-5.md` (their words, the order of steps). Decided 15:10 to 15:50 (DECISIONS): cores all but two; the switch mend lands; a plain wait, a late place makes the ride stand still; the release's crash menu and seed hold (retry the same seed, a new seed digs a new mine); every switch can be taken, a dead end gets the released game's buffer stop drawn; the start as in the release (stopped or almost, on a hill); the runaway cart is out; the same mine on every machine is in. The requirement for starting points is corrected: endlessly many in theory, the player uses the default one, nothing side by side (`W-requirements.md` item 3 and PLAN still carry the old wording: mend with the next PLAN change, plan.txt in the same commit). **Their next test:** the game itself with the endless mine, by one double-click, with the cameras and all that is ready; a fresh pane rides it first. The pane's first step is its correction (its test left out rails, ties, timber, gravel, lamps; told the user 15:25): if a place is late then, it stops and I tell the user. The user chatted with a pane `obstacles` (closed 2026-12-25; its boulders are in the test lap, `yard/obstacles.rs`); they do not need the new obstacles in this test. They are open to more elaborate starting pieces: an idea to bring up after they have ridden. The ride file of 12:12 "looks fine".
**At work (2 of 3): `endless-2` (round `mine-5`) and `tunnel-land` (the black faces); `ride-check` is done.**
- **`endless-2`'s final report (14:42), told the user in the greeting at 15:00, page seen by me: `file:///X:/Games/minecart-endless-2/screenshots/endless-2/index.html`.** No place late: Gaia 40 minutes, 76 places, nearest 13 s, busy; MacBook 30 minutes, 55 places, nearest 9 s (something unknown ran beside it for four minutes), the clean hot ride 29 s. Wait before a ride: Gaia 13 s (20 busy), MacBook 16 to 27. Frames on the MacBook at 720p in a real ten-minute ride: 107 in the middle, slowest 1 in 100 in the worst ten seconds 53. **Three things wait for the user's word:** (a) the default of the cores: its advice is all but two, with "all" in the setting (truly all: slowest frames from 129 to 80 on Gaia, 89 to 30 on the MacBook; no place sooner); the code still says all, one line; (b) go on to round mine-5 proper, the endless mine as one game to ride (what it has to decide and build: `notes/rounds/endless-2.md` on its branch), with model and effort; a fresh pane or `endless-2` itself: ask it how often it was summarized; (c) NOT for main without their word: a switch lying less than 1 mm from a joint is put onto the joint (under a millimetre, nobody can see it, but it changes places; the endless mine needs it). On main is only f15db82; the rest is committed on the branch `endless-2`, not pushed, the whole gate has not run on it. The MacBook is clean and may sleep. The paragraph below is the state before this report.
- **`endless-2`** (Opus 5.6 high, `rounds/endless-2.md`): measures on the MacBook since about 14:04 (ten-minute rides, then the same with the hidden game at 720p beside it; folder `~/Documents/minecart-endless-2` there, deleted afterwards). **Its report is the next thing for the user:** late or not, how near, the wait before the ride, frames at 720p. On Gaia: no place late in 55 while busy, nearest 13 s early; none reckoned over 100 mines from four threads up; ten threads digging cost the frames next to nothing, all twelve a third of the slowest: "all but two" as the default (the user's to decide when built). Its quicker drawing is on main (f15db82). What its test does not tell: the endless mine as one game with a window (round mine-5 proper): **that is what the user waits for** ("I'd still rather just be able to test the endless world with all the decisions we've made up to today (whenever that's ready, I'm patient)"). After the MacBook: brief that step, their yes with model and effort.
- **`ride-check` is done (14:33), rests, summarized three times: never again, a fresh pane for the next check.** The ride version of 12:12 holds: every entry starts, laps with nothing missing or hanging, switches in 6 and 7 work, no flicker at 28 spots, the sliver is not in sight from the cart. **Its one finding, told the user 14:55: a few almost black faces in the new rough tunnel walls** beside the track, none in the way: cave 537 m looking behind (a niche on the right), shaft 538 m (two on the left), cave 960 m behind, small ones chasm 1,360 m; the dark triangles at cave 180 m remain. I saw the two pictures: plain to see, at the steps of the blasted walls. Cause not looked into; a job for `tunnel-land` (it made the walls) **on the user's word, asked 14:55**. Also: rough rock behind timber shows only where light falls. Page: `file:///X:/Games/minecart-ride-check/screenshots/ride-check/index.html`.
- **The MacBook, first word (`endless-2`, 14:31), told the user 14:55:** no place late. Mine one alone: nearest 29 s early. Mine two with the hidden game at 1280x720 beside it, hot: nearest 9 s (in minutes when something else kept the Mac busy), middle 40. Wait before the ride 27 and 16 s. Frames at 720p hot: about 120 without digging (slowest 1 in 100: 88); digging on all but two 87 and 53; on all sixteen 79 and 30. One more ride and its page follow. By the user's measure ("if it can run endlessly then I think we're good right?") this holds, with the caution that the digging ran as a program beside the game, not as the game's own endless mine.

**On main since 14:21: the two cameras** (14758af, `camera-bends`, gate green) and their features line (f66572d, the user's yes, live). The user rode: "I think the camera settings are fine for now. they work". Left open (`rounds/camera-two.md`): small jerks looking square to the side zoomed all the way out; nobody saw a normal start take the saved choice up again. `camera-bends` rests; `ride-cameras.cmd` lies in its folder. It could close on the user's word (trial branch `camera-bends-trial` is local and never lands: `-Abandon` would not be needed for the pane's own branch, check with `-DryRun`).

**On main since 11:58: the tunnels** (0cd7733, `tunnel-land`, rests). The user, from pictures: "the new photos look good"; not ridden yet in `ride.cmd`. The "sliver" at cave line 3, 141 m is no fault (a view from inside the rock). The two-frame timbered tunnel at chasm 432 m is gone since some commit after 09c492d; `tunnel-land` can find it in some minutes (its guess: 1f60939): offered to the user twice, no answer; not sent.

**The ride version (`impl-mine-2`, swapped 12:12, main at df6eb50):** `X:\Games\minecart-impl-mine-1\ride.cmd`: mixed rock, tunnels, door mend, gravel C. Not in it: the quicker drawing, the two cameras. Before it: `target\ride\before-0953-c04f0dc.exe`. Do not promise a shorter wait. **Next refresh:** after `ride-check`'s report, to main with the cameras (ask `impl-mine-2`, then a check by a fresh pane). **"(dev)" in the Start menu** starts a build of 12:10 in `X:\Games\minecart` and shows the OLD mine (the new one only behind `--place` and `--mine` until round mine-8); told the user, who has not asked for a shortcut into the new mine.

**Closed today on the user's word, folders and branches gone:** at 12:02 `gravel-d`, `dig-speed`, `rock-game`, `rock-mixed`, `impl-camera`; at 14:30 `tunnel-pictures`, `detail-cost`, `endless` (its commits live in `endless-2`), `gravel` and `tunnel-shapes` (abandoned; their work is on main through their successors). The user's play-test sessions out of those folders are in `X:\Games\minecart\notes\playtest\*_from-<pane>`.
**`menus-xp` closed 15:00 on the user's word** (its "(new menu)" shortcut removed before; its play-test sessions kept in the main folder). Three other Start menu shortcuts (hops, mine, twists) start out of `X:\Games\minecart-impl-mine-1`: tell the user before that folder ever goes.
**`tunnel-land` works since 15:00 (the user's yes): the black faces** in the tunnel walls; it shows before and after and tells me before landing.
**The user does not know the word "ride version"** (asked 15:00; answered: one file, `ride.cmd`, that opens a list of rides in the new mine and starts a set-aside copy of the game that changes only when we swap it). Say that, not the bare word.
**Still open, each for a reason:** `site-controls` (8 commits, wait for the user's word on the website's controls window and Field Guide drawings), `mine-roof`, `mine-shape`, `mine-chores`, `mine-passages`, `impl-mine-5` (work not on main: go on or drop is the user's), `tunnel-land`, `camera-bends`, `ride-check`, `impl-mine-2` (in use or just done).

**Told the user today, parked:** how generation works; places can be entered by several doors and routes merge (multiplayer, an idea only: OPEN_QUESTIONS).
## The builds the user has (say which file, what is in it, what not)

- **"(dev)"** in the Start menu: `X:\Games\minecart`, old until the build above.
- Rides out of a pane's folder leave their notes in THAT folder's `notes\playtest`: look after every ride.

## Open with the user

- From earlier: the short timbered bits (`tunnel-pictures`: one frame up to about 5 m and two to 8 m? two frames where a side is open to the cave?); the shaft and entries 4 to 7 of the ride version (no word yet whether they rode them); the website's controls window and Field Guide drawings (`site-controls`, live only on their word); what becomes of `mine-roof`, `mine-shape`, `mine-chores`, `impl-mine-5`.
- Pinned: timber, ties and rails change as one comes near (now at 26 m everywhere, `FULL` in `plugins/place.rs`): they notice it; "eventually", no job yet. Also not picked: the rock behind the timber (dark between frames).
- Never tell them before they have ridden both which of mine one and mine two was picked and which was drawn blindly (`rounds/mine-3.md`).

## Standing words of the user

- `plan.txt` on the website (with `notes/PLAN.md`) may be kept current without asking; it goes when all is done. `features.txt` lines are asked one by one; a fix to something no player has seen gets no line.
- The endless mine: a late place must never happen in play; start about 40 s at worst; the measure is the MacBook at 720p with no place late, else talk; all cores by default, a setting for the most.
- **144 frames at 4K on Gaia is a goal** (2026-12-26), slowest moments too (they stand at 113 to 132 in the cave); **but first the endless mine to ride**, "whenever that's ready, I'm patient": no speed job before it, then propose one. `endless-2` may land its quicker drawing alone (their yes).
- 60 frames on a MacBook at about 1080p is the goal; measured 2026-12-25, "good enough for now", no pixel setting asked.
- Tokens: the two free days end about today; after that the weekly limit counts (memory, "helper panes share the usage limit").

## What lies on branches, not on main

| Branch | What | State |
|---|---|---|
| `endless-2` | The mine without an end | At work |
| `mine-roof` | A trestle where one track runs close over another | Red, rests; the 500,000 limit that held it is gone |
| `mine-shape` | Rock that looks less like boxes | Red, rests, no page |
| `mine-passages`, the rest | One lamp post between two tracks; a door mend unfinished | Rests |
| `site-controls` | The website's controls window, Field Guide drawings | Done, waits for the user's word |

## The panes and machines

- `impl-mine-2` (`X:\Games\minecart-impl-mine-1`) keeps the ride version; that folder must not go before the ride version has moved.
- `sound` (Fable) stands still because the user left it so. Only they start it. The pane without a name, w4:p1H, holds an unsent draft of the user's: leave it. Not ours: every herdr workspace but w4.
- A pane the user talks to directly may work and land without me. A silent pane may have lost its connection: `herdr agent list`.
- **Cronus**, the MacBook: `carsen@10.0.0.172` (wired) over SSH from Gaia, repo at `~/Documents/minecart`, not in herdr, throttles when hot. **It sleeps now when idle** (the user's word, 2026-12-26; the `caffeinate` of 12 December is stopped, "Wake for network access" is on, it sleeps after a minute). **To wake it: `ssh carsen@10.0.0.209 true`** (its Wi-Fi address; it answers in about 8 s, but only half awake: then `caffeinate -u -t 3` there, and `caffeinate -s -i <command>` for the work). A wake packet to the wired port did nothing. It falls asleep again after a minute without work: a pane that measures there keeps it awake with its own `caffeinate -i <command>` and leaves none behind. Not tried: whether the game's window opens after such a wake (the screen may be locked). If it will not wake, ask the user. Zeus is not the measure.

## Known and waiting

- Real steps in the rock that stay: cracks at shaft 587 m, cave 180 m. Chasm 1,236 m looking back is almost black. The start picture is empty for 1.5 to 2 s.
- Rock in the ties in the new mine: 8 places (`gravel-d`'s check). Two points of rock between the ties in the chasm, line 0, about 398 m.
- Two Windows settings only the user can change (a page file on X:, the virus scanner leaving the build folders out); pull request 2 of a contributor (`X:\Games\minecart-pr-2`).
- "The missing part of the post" from R10 is untraced (STATUS).
