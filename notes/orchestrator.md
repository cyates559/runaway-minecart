# The orchestrator's memory

Rewritten at every break in the talk, two pages at most. How to work is in `.claude/skills/orchestrator/SKILL.md`.

**The clock:** look at it (`Get-Date`) before writing a time. Three times a heading ran ahead of the clock (26 December by two hours; 27 December by 14, 6 and 9 minutes): run `Get-Date` in the same command that writes the time.

**Stay awake:** on 27 December two panes waited from 12:40 to 13:38 for my go-ahead, because my turn had ended and nothing woke me. **While any pane works, the watch runs under a Monitor** (`python -u .claude/skills/orchestrator/watch.py`, 30 minutes, re-arm), also while the user is here.

## Where it stands (2026-12-27, 14:40)

**This pane** is the only orchestrator (the pane of the night was closed by the user): Fable 5.2 at high effort, their own setting. **The user's standing word (14:31):** *"you control all the tabs in this space if you need to start up new ones or close down old ones, please do. I do want to avoid the summarizing"*. My reading, told to them: a new pane gets Opus 5.6 at high effort as today; another model is asked first; folders with work that is not on main are not removed without their word; `sound` stays theirs. **A pane that reports its first summary is replaced by a fresh one from its round file.**

**On main today:** the ties' undersides (9489b3a, 14:06); **D with its two ideas (3000267, 14:17)**, proven hidden for ten minutes before (12.1 km, nothing late). With D the open middle of a shaft or chasm is 4 in 10 where it was 8, and three more test limits moved (thin rock over a track, a brace 2.6 cm inside the cart's room in the cave, the shaft's lamp check): told to the user at 14:30, no objection yet; the limits are in commit 44aeb68 and `rounds/rock-support.md`, "In the game".

**At work:**
- **`same-curves-b`** (`X:\Games\minecart-same-curves`): step 2 of `notes/rounds/into-the-game.md`, the curves on top of D. Go given 14:30. It will ask me for a quiet window of about 15 minutes for its hidden ride, then land.
- **`endless-4`** (`X:\Games\minecart-endless-2`, the folder that holds the user's `ride-endless.cmd`: never remove it): step 3, on my word once the curves are on main. Agreed with it (14:40): the second proof ride in the user's mine 1424597614309102006 for about 16 minutes; a quiet window of 35 minutes; short hidden rides looking round and zoomed out for pictures, which **I look at before the user is told**; then the swap of the file (my word, nobody riding), then the MacBook (the night's four mines, old and new game by turns, 16494096567986432328 to its end: last night's "nothing late" there covers only its first 3.4 km), then the marks on Linux and Apple.
- **`obstacle-sketches`** (new, `notes/rounds/obstacle-sketches.md`): the cart full of TNT now; warning signs and what comes out of the wall **once I bring the user's words** (asked 14:40 in plain text).
- **Briefed, not started: `mine-obstacles`** (`notes/rounds/mine-obstacles.md`): starts when the curves are on main. Round A: their picked set into the endless mine as a file to ride. Round B: the dead end choices.

**What I owe:** quiet windows (one pane at a time; tell the others); the go to `endless-4` and the start of `mine-obstacles` when step 2 lands; the user's words on signs and equipment to `obstacle-sketches`; the website's lines for D, the curves and the ties, asked of the user one by one (`rock-support-b`: "that line is still owed"); telling the user when the joined game is in their file.

## Open with the user, one at a time

1. **Asked 14:40, plain text:** what the other warning signs look like; which mining equipment comes through the wall.
2. **The wall-and-floor work** (agreed 12:00, their note 9): the caverns stay, track in a big one keeps to a wall or the floor and crosses open air only on a short bridge or a rock pier; one more file to ride on top of the joined game. Not grilled: it opens with one plain question. Their spots: `--seed 3882251377907651374`; loved: places 0,-2,43; -1,-2,44; 0,-6,71; 3,-7,81; disliked: -1,0,20; -1,-2,42; -2,-2,48 (that ride was the game before D).
3. Floating rock "too much", the long crack "a bit much": look again in the joined game first.
4. The MacBook's numbers when `endless-4` has them; then perhaps a speed job. Goals: 60 on the MacBook; 144 at 4K on Gaia.
5. The folders kept: drop or go on with `mine-roof`, `mine-shape`, `mine-chores`, `impl-mine-5`, `mine-passages`; `site-controls` (the website's controls window and Field Guide drawings wait for their yes); `impl-mine-1` (old `ride.cmd`, three Start menu shortcuts); `pr-2` (a contributor's pull request).
6. More jumps and crossovers (counted, not built); the look of the frame astride; the beam bridge's broad deck on bends; the licence notices in the download; the chasm's lost tunnel at 432 m.
7. Words: they say **highways** for tracks side by side, and "dead end choice" for any way at a junction that ends the game. They do not know "ride version": say "the file you double-click".

## The builds the user has

- `X:\Games\minecart-endless-2\ride-endless.cmd`: still the game of the night (3a28bf7; kept twice in `target/keep`). It becomes the joined game after step 3.
- `X:\Games\minecart-rock-support\ride-endless-D.cmd`, `ride-endless-D-ideas.cmd`; `X:\Games\minecart-same-curves\ride-endless-curves.cmd`: what they rode this morning; they stay until the joined game is ridden.
- "(dev)" in the Start menu: `X:\Games\minecart`, the old mine.
- Rides out of a pane's folder leave their notes in THAT folder's `notes\playtest`: look after every ride.

## Standing words of the user

- `plan.txt` on the website (with `notes/PLAN.md`) may be kept current without asking. `features.txt` lines are asked one by one.
- The endless mine: a late place must never happen in play; start about 40 s at worst; the MacBook at 720p is the measure. Today: land after a test on Gaia, measure the MacBook after, then decide.
- Everything is open to change as long as it meets the requirements agreed upon (`rounds/W-requirements.md`).
- Obstacles: the look is theirs; two lists (what closes a track; what warns of it); there is always a way through, seen in time; a dead end is seen a bit before the choice; red means closed.
- Never tell them, before they have ridden both, which of mine one and mine two was picked and which drawn blindly (`rounds/mine-3.md`).
- Tokens: the weekly limit counts (memory, "helper panes share the usage limit").

## Folders and branches (no pane sits in them unless named above)

| Folder `X:\Games\minecart-…` | What | State |
|---|---|---|
| `rock-support` | D's ride files and count tools | On main; folder goes when the joined game is ridden |
| `mine-roof`, `mine-shape`, `mine-chores`, `impl-mine-5`, `mine-passages` | Begun and left lying, 1 to 4 commits each not on main | The user's word |
| `site-controls` | The website's controls window, Field Guide drawings, 8 commits | Done, waits for the user's yes |
| `impl-mine-1` | Old `ride.cmd`, `cave.cmd`, `chasm.cmd`, `shaft.cmd`, Start menu shortcuts | The user's word |
| `sound` | The user's own pane sits there | Theirs |
| `pr-2` | A contributor's pull request | The user's word |

## Machines

- The PC is shared by **quiet windows**: a proof ride beside another pane's build proves nothing.
- **Cronus**, the MacBook: `carsen@10.0.0.172` (wired), repo at `~/Documents/minecart`, throttles when hot, **sleeps when idle**. To wake it: `ssh carsen@10.0.0.209 true` (Wi-Fi, about 8 s), then `caffeinate -u -t 3` there and `caffeinate -s -i <command>` for the work; leave none behind. If the screen is locked, only the user can unlock it. Zeus is not the measure.
- Two agents in one folder: commit with the files named (`git commit -m "..." -- <paths>`).

## Known and waiting

- Cracks at shaft 587 m, cave 180 m; chasm 1,236 m looking back almost black; the start picture empty for 1.5 to 2 s; timber, ties and rails change at 26 m ("eventually").
- Rock in the ties in the new mine: 8 places. One block of rock beside a high track may hang (the ideas' mine, 6.7 km), not traced.
- The undersides and D together have only been through the gate, not ridden: step 3 rides them.
- Two Windows settings only the user can change (a page file on X:, the virus scanner leaving the build folders out); "the missing part of the post" from R10 is untraced.
