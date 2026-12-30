# The orchestrator's memory

Rewritten at every break in the talk, two pages at most. How to work is in `.claude/skills/orchestrator/SKILL.md`.

**The clock:** look at it (`Get-Date`) before writing a time. Three times a heading ran ahead of the clock (26 December by two hours; 27 December by 14, 6 and 9 minutes): run `Get-Date` in the same command that writes the time.

**Stay awake:** on 27 December two panes waited from 12:40 to 13:38 for my go-ahead, because my turn had ended and nothing woke me. **While any pane works, the watch runs under a Monitor** (`python -u .claude/skills/orchestrator/watch.py`, 30 minutes, re-arm), also while the user is here.

## Where it stands (2026-12-29, 20:08)

**This pane** is the orchestrator (Sonnet 5.6). **The user's standing word:** *"you control all the tabs in this space if you need to start up new ones or close down old ones, please do. I do want to avoid the summarizing"*. A new pane for work they said yes to gets Opus 5.6 high; `sound` is theirs.

**Walking the user through everything open, one thing at a time.** Done: controller menus, HARD plate, late places' mend on main; all finished folders and the five early experiments removed (their branches kept: `impl-mine-5 mine-shape mine-roof mine-chores mine-passages`; notes and pictures in `X:\Games\minecart-kept`); PR #2 waits for the new world. **Asked: may `impl-mine-1` and its three Start menu shortcuts go.** After: highways, website tab names, features lines, floating rock and crack, ideas for later.

**At work** (watch armed): `tuning-panel-b` (panel committed, holds builds), `wall-and-floor-b` (quiet ride for `ride-endless-walls.cmd`; says when over, then free the others), `tnt-cart` (holds builds; `rounds/tnt-cart.md`). `speed` rests; its folder holds the user's `ride-endless.cmd`; 60 pictures a second needs the MacBook unlocked. Warning signs and mining equipment: the user's words still open. The menu redo (DECISIONS 29 December) starts after the walk-through.

## Waiting for the user, one at a time

1. **`pad-menus`**: try `X:\Games\minecart-pad-menus\ride-pad.cmd` (has the approved cart), pick a hard-mode sign (`screenshots\pad-menus\index.html`; pane picks the yellow mine sign). Not tried with a real pad. Lands on their word; its features.txt line is in its message of 29 15:42. README still names Tab: with the release.
2. **`tuning-panel`**: drawings `minecart-tuning-panel\notes\rounds\tuning-panel\index.html`; four questions (tabs; the pause screen's windows; Copy writes camera and picture too; a Load button; pane recommends all yes). Free to build (tuning.rs) once answered.
3. **`wall-and-floor-b`**: `screenshots\wall-and-floor-2\index.html`; is the note-9 room with today's tracks enough, or wall tracks even if a way out is lost? Branch not on main.
4. **`speed`**: the late-spot fix on `speed-late` (MacBook: none late in 4 rides with it, 2 of 4 without), yes or no to land; then 60 on the MacBook (user unlocks it). Agreed already.
5. **TNT cart** (their description in DECISIONS, 28 December): built from the player cart, now approved. Told them as readings: red, sometimes behind a buffer stop, sometimes bare; crash like a boulder until the explosion, a round of its own. Sketch questions: `minecart-obstacle-sketches`. Words still wanted: the other warning signs; which mining equipment comes through the wall.
6. **Cart, later:** a bit bigger, maybe variations; not said yet.
7. **Highways** (wish, not grilled): more random crossovers, not always the full width; longer highways or more frequent crossovers and obstacles; "a bit like a maze". I offered it as the next big job.
8. **Website, later:** names of the Field Guide's new tabs; features.txt lines for D, curves, ties, dead ends (one by one).
9. **Contributor's PR #2** (Christmas lights on tunnel frames, open since 19 December).
10. Older: floating rock and the long crack "too much" (look in the joined game); folders to keep or drop (`mine-roof`, `mine-shape`, `mine-chores`, `impl-mine-5`, `mine-passages`, `impl-mine-1`, `pr-2`); more jumps and crossovers; the look of the frame astride; the licence notices in the download.

Words: they say **highways** for tracks side by side, "dead end choice" for a way that ends the game; say "the file you double-click", not "ride version". Unsent text in a pane's input box is never theirs.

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
| `site-controls`, `cart` | Website and cart, both done | On main and live; folders may go (nothing lost) |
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
