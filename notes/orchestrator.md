# The orchestrator's memory

Rewritten at every break in the talk, two pages at most. How to work is in `.claude/skills/orchestrator/SKILL.md`.

**The clock:** look at it (`Get-Date`) before writing a time. On 2026-12-26 the notes and DECISIONS headings between "noon" and "afternoon" ran about two hours ahead: the mixed rock landed at 10:59, not 13:00.

## Where it stands (2026-12-26, 13:50)

**My mistake of the noon hour:** I read only the tail of my tell file and missed two reports for an hour and a half (`impl-mine-2` 12:13, `camera-bends` 12:53). At the start of every turn: list the headings since the last one read (`Select-String '^## 2026'`), read every new one.

**At work (3 of 3):**
- **`endless-2`** (Opus 5.6 high, `rounds/endless-2.md`): on the MacBook since about 13:45 (my yes; folder `~/Documents/minecart-endless-2`, deleted afterwards): ten-minute rides, then the same with the hidden game at 720p beside it; about an hour, fans loud. On Gaia: no place late while busy (38 places, nearest 28 s early), none reckoned over 100 mines from four threads up; frames: ten threads digging cost next to nothing, all twelve a third of the slowest frames, so "all but two" for the default (the user's to decide when built). Its quicker drawing is on main (f15db82; cave 7.4 to 5.7 s, chasm 9.0 to 7.6, shaft 10.5 to 8.3). Not in it: the endless mine as one game with a window (round mine-5 proper).
- **`ride-check`**: checks the ride version swapped at 12:12 (told 13:47). When it reports: look at its pictures, then tell the user.
- **`tunnel-land`**: a thin pale sliver beside the track at cave line 3, 141 m, came with the shapes (told 13:47: find and mend if small, tell me before landing).

**Before the user, to ride: the two cameras** (`camera-bends`, 12:53, rests; on its branch, gate green, nothing on main). `X:\Games\minecart-camera-bends\ride-cameras.cmd` (asks which place; starts with "Follow the rails"). The setting: pause, Tools (T, on a pad LB), Display, "The camera" at the bottom. They differ most at cave 341, 970, 1,041 m; chasm 67, 669; shaft 59, 172. Left: looking square to the side and zoomed out all the way, small jerks at one to three spots. Not tried: by hand; whether a normal start takes the saved choice up again; `--choose-ways`, mine two. To judge: tunnels under 16 m do not count; under 2.5 s between two tunnels the camera stays over the rails; the change begins a second before a mouth. Its features line for the user to decide: "Two riding cameras: one follows the rails through tunnels, one swings freely. Pick yours on the pause screen." It lands on my word after the ride. Its build lacks nothing the user decided, but is main as of its branch (tunnels in).

**The ride version (`impl-mine-2`, swapped 12:12, main at df6eb50):** mixed rock, tunnels, door mend, gravel C; not the quicker drawing. Before it: `target\ride\before-0953-c04f0dc.exe`. **The user has had the list open since 11:06: whatever they start from it is the new, unchecked version.** Do not promise a shorter wait (100 s of processor time for a start against 75). **"(dev)" in the Start menu starts a fresh build (12:10) but shows the OLD mine:** without `--place` or `--mine` the game runs the old tunnels until round mine-8; no shortcut was changed. Ask the user whether they want a shortcut with `--mine one`.

**The tunnels are on main (0cd7733, `tunnel-land`).** The user, from pictures: "the new photos look good". The two-frame timbered tunnel at chasm 432 m is gone since some commit after 09c492d (asked `tunnel-land` whether it can tell cheaply). `X:\Games\minecart-tunnel-shapes` could close with `-Abandon` on the user's word.

**A reader of the code is out** (subagent, 13:40): by how many doors a place can be entered and whether routes merge, for the user's multiplayer idea (OPEN_QUESTIONS). Earlier answer given to the user: how generation works (places, lines first, three grids 4 m, 2 m, 0.8 m).
**Closed 12:02 on the user's word ("close the finished panes"), folders and branches gone:** `gravel-d`, `dig-speed`, `rock-game`, `rock-mixed`, `impl-camera`. Their pages went with the folders. The user's play-test session out of `rock-mixed`'s folder is kept in `X:\Games\minecart\notes\playtest\2026-12-26_08-51-27_from-rock-mixed`. **Not closed, each for a reason to tell the user:** `gravel` (one commit of notes not on main, an uncommitted `gravel.cmd`), `detail-cost` (uncommitted ride files), `endless` (6 commits, `endless-2` builds on them), `mine-passages`, `mine-chores`, `mine-roof`, `mine-shape`, `impl-mine-5` (work not on main: go on or drop is the user's), `tunnel-pictures` (its pictures of the short timbered bits still wait for the user's answer), `site-controls` (waits for their word), `menus-xp` (the Start menu's "(new menu)" build lies in its folder), `tunnel-shapes`, `tunnel-land`, `ride-check`, `impl-mine-2` (in use).
## The builds the user has (say which file, what is in it, what not)

- **"Runaway Minecart (new menu)"** in the Start menu: `menus-xp`'s folder's build. **"(dev)"**: `X:\Games\minecart`, old until the build above.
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
| `endless`, `endless-2` | The mine without an end | At work |
| `camera-bends-trial` (local) | Trials of the camera's ways | Never lands |
| `mine-roof` | A trestle where one track runs close over another | Red, rests; the 500,000 limit that held it is gone |
| `mine-shape` | Rock that looks less like boxes | Red, rests, no page |
| `mine-passages`, the rest | One lamp post between two tracks; a door mend unfinished | Rests |
| `site-controls` | The website's controls window, Field Guide drawings | Done, waits for the user's word |

## The panes and machines

- `impl-mine-2` (`X:\Games\minecart-impl-mine-1`) keeps the ride version; that folder must not go before the ride version has moved.
- `sound` (Fable) stands still because the user left it so. Only they start it. The pane without a name, w4:p1H, holds an unsent draft of the user's: leave it. Not ours: every herdr workspace but w4.
- A pane the user talks to directly may work and land without me. A silent pane may have lost its connection: `herdr agent list`.
- **Cronus**, the MacBook: `carsen@10.0.0.172` (wired) over SSH from Gaia, repo at `~/Documents/minecart`, not in herdr, throttles when hot. **It sleeps now when idle** (the user's word, 2026-12-26; the `caffeinate` of 12 December is stopped, "Wake for network access" is on, it sleeps after a minute). **To wake it: `ssh carsen@10.0.0.209 true`** (its Wi-Fi address; tried twice, awake in about 8 s, then the wired address answers too). A wake packet to the wired port did nothing. It falls asleep again after a minute without work: a pane that measures there keeps it awake with its own `caffeinate -i <command>` and leaves none behind. Not tried: whether the game's window opens after such a wake (the screen may be locked). If it will not wake, ask the user. Zeus is not the measure.

## Known and waiting

- Real steps in the rock that stay: cracks at shaft 587 m, cave 180 m. Chasm 1,236 m looking back is almost black. The start picture is empty for 1.5 to 2 s.
- Rock in the ties in the new mine: 8 places (`gravel-d`'s check). Two points of rock between the ties in the chasm, line 0, about 398 m.
- Two Windows settings only the user can change (a page file on X:, the virus scanner leaving the build folders out); pull request 2 of a contributor (`X:\Games\minecart-pr-2`).
- "The missing part of the post" from R10 is untraced (STATUS).
