# The orchestrator's memory

Rewritten at every break in the talk, two pages at most. How to work is in `.claude/skills/orchestrator/SKILL.md`.

**The clock:** look at it (`Get-Date`) before writing a time. On 2026-12-26 the notes and DECISIONS headings between "noon" and "afternoon" ran about two hours ahead: the mixed rock landed at 10:59, not 13:00.

## Where it stands (2026-12-26, 11:50), after a `/clear`

**At work (2 of 3):**
- **`tunnel-land`** (Opus 5.6 high, `rounds/tunnel-land.md`, folder `X:\Games\minecart-tunnel-land`): the three tunnel shapes on the mixed rock. Its commit 9ce42d1 is on its branch and it is landing; its round file already says "on main", main did not have it at 11:48. Page `screenshots/tunnel-land/index.html` in its folder: **look at it before telling the user.** It rewords the new-mine item of `features.txt` (the user's yes, DECISIONS: "tunnels blasted out of the rock or held up by timber"), no other line. The old folder `X:\Games\minecart-tunnel-shapes` (branch `tunnel-shapes-code`, on no remote) stays until this has landed.
- **`endless-2`** (Opus 5.6 high, `rounds/endless-2.md`, branch from `endless`): times a place on the mixed rock, all threads on the nearest place, the cores setting, the start. It will ask for quiet minutes on Gaia and then for the MacBook.

**Done, before the user, not yet looked at by them: the camera in bends** (`camera-bends`, rests, changed nothing). Page: `file:///X:/Games/minecart-camera-bends/screenshots/camera-bends/index.html` (I read it and saw the lamp-post pictures). What it found: in tunnels a limit keeps the camera off the walls; where a tunnel widens or narrows the limit goes off or on at once and the camera hops 5 to 20 cm in one to four frames; 34 hops in one ride each of cave, chasm and shaft, all in bends; timber does not hold it but stands near at 23 of 34. Since the camera work of 2026-12-25. **Its four questions are the next talk** (plain text after they have looked, then the dialog): which way (its pick: second cart in tunnels plus a limit that comes and goes softly); what counts as a tunnel (the passages the mine knows from digging, mouth to mouth); at a mouth (the change begins a second ahead); looking round and zoom in a tunnel (both stay). Not tried: looking round, zoom, leaning, other speeds, the new tunnel shapes; nobody rode the trials by hand. Trial code on its local branch `camera-bends-trial`, must not land. Whoever builds it starts after `tunnel-land` (needs the passages). A builder needs the user's yes with model and effort.

**When the tunnels are on main, in this order:** (1) `impl-mine-2` refreshes the ride version, `ride-check` checks it (both at rest, tell them); (2) a build of main in `X:\Games\minecart` for the user's "(dev)" shortcut (the user's yes of 2026-12-26; whose hands: ask a pane); (3) tell the user what each of the two holds.

**To tell the user, not told yet:** `rock-game` chose a limit for what is in view, 1.1 million triangles ahead and 1.4 zoomed out, theirs to say no to. `camera-bends` ran three hidden rides while they rode mine one at about 11:10 (a minute of possible stutter, its mistake).

## The builds the user has (say which file, what is in it, what not)

- **The ride version:** `X:\Games\minecart-impl-mine-1\ride.cmd`, a list of nine entries, its own copy of the game (`target\ride\minecart.exe`), main at c04f0dc since 09:53. In it: gravel C (entry 9 shows it as letter D), the new pause screen, the quicker digging. Not in it: the mixed rock, the tunnel shapes, the dead-door mend. `ride-check` has not checked this refresh.
- **"Runaway Minecart (new menu)"** in the Start menu: `menus-xp`'s folder's build. **"(dev)"**: `X:\Games\minecart`, old until the build above.
- Rides out of a pane's folder leave their notes in THAT folder's `notes\playtest`: look after every ride.

## Open with the user

- The camera's four questions (above). Then, from earlier: the short timbered bits (`tunnel-pictures`: one frame up to about 5 m and two to 8 m? two frames where a side is open to the cave?); the shaft and entries 4 to 7 of the ride version (no word yet whether they rode them); the website's controls window and Field Guide drawings (`site-controls`, live only on their word); what becomes of `mine-roof`, `mine-shape`, `mine-chores`, `impl-mine-5`.
- Pinned: timber, ties and rails change as one comes near (now at 26 m everywhere, `FULL` in `plugins/place.rs`): they notice it; "eventually", no job yet. Also not picked: the rock behind the timber (dark between frames).
- Never tell them before they have ridden both which of mine one and mine two was picked and which was drawn blindly (`rounds/mine-3.md`).
- Many panes rest and cost memory; closing is on their word (`close-pane` skill). Candidates once their branch is not needed: `faults`-era panes are gone; still open and done: `gravel`, `gravel-d`, `tunnel-pictures`, `detail-cost`, `ride-check` (after the next check), `dig-speed`, `endless`, `rock-mixed`, `rock-game`, `tunnel-shapes` (after the landing), `camera-bends` (after the talk), `mine-passages`, `site-controls`, `menus-xp`, `impl-camera`.

## Standing words of the user

- `plan.txt` on the website (with `notes/PLAN.md`) may be kept current without asking; it goes when all is done. `features.txt` lines are asked one by one; a fix to something no player has seen gets no line.
- The endless mine: a late place must never happen in play; start about 40 s at worst; the measure is the MacBook at 720p with no place late, else talk; all cores by default, a setting for the most.
- 60 frames on a MacBook at about 1080p is the goal; measured 2026-12-25, "good enough for now", no pixel setting asked.
- Tokens: the two free days end about today; after that the weekly limit counts (memory, "helper panes share the usage limit").

## What lies on branches, not on main

| Branch | What | State |
|---|---|---|
| `tunnel-land` | The tunnel shapes | Landing |
| `endless`, `endless-2` | The mine without an end | At work |
| `camera-bends-trial` (local) | Trials of the camera's ways | Never lands |
| `mine-roof` | A trestle where one track runs close over another | Red, rests; the 500,000 limit that held it is gone |
| `mine-shape` | Rock that looks less like boxes | Red, rests, no page |
| `mine-passages`, the rest | One lamp post between two tracks; a door mend unfinished | Rests |
| `site-controls` | The website's controls window, Field Guide drawings | Done, waits for the user's word |
| `rock-mixed` | Measuring parts | Kept, not to land |

## The panes and machines

- `impl-mine-2` (`X:\Games\minecart-impl-mine-1`) keeps the ride version; that folder must not go before the ride version has moved.
- `sound` (Fable) stands still because the user left it so. Only they start it. The pane without a name, w4:p1H, holds an unsent draft of the user's: leave it. Not ours: every herdr workspace but w4.
- A pane the user talks to directly may work and land without me. A silent pane may have lost its connection: `herdr agent list`.
- **Cronus**, the MacBook: `carsen@10.0.0.172` over SSH from Gaia, repo at `~/Documents/minecart`, not in herdr, on and unlocked, throttles when hot. Zeus is not the measure.

## Known and waiting

- Real steps in the rock that stay: cracks at shaft 587 m, cave 180 m. Chasm 1,236 m looking back is almost black. The start picture is empty for 1.5 to 2 s.
- Rock in the ties in the new mine: 8 places (`gravel-d`'s check). Two points of rock between the ties in the chasm, line 0, about 398 m.
- Two Windows settings only the user can change (a page file on X:, the virus scanner leaving the build folders out); pull request 2 of a contributor (`X:\Games\minecart-pr-2`).
- "The missing part of the post" from R10 is untraced (STATUS).
