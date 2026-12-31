# The orchestrator's memory

Rewritten at every break in the talk, two pages at most. How to work is in `.claude/skills/orchestrator/SKILL.md`.

**The clock:** look at it (`date` / `Get-Date`) in the same command that writes a time; headings have run ahead of it before.

**Stay awake:** while any pane works, the watch runs under a Monitor (`python -u .claude/skills/orchestrator/watch.py`, 30 minutes, re-arm), also while the user is here. **After `/clear` it is gone: arm it.**

## Where it stands (2026-12-30, 17:15)

**The user** is about to leave on vacation (day not said) with the MacBook, and will talk over VPN. They want a release soon.

**At work** (the watch was armed until the `/clear`):
- `track-rules-b` (w4:p3X, folder `minecart-track-rules`, branch `track-rules`): lands the track rules, their yes. Keep the folder: ride file, pictures, counts. When it is on main: tell them and close the pane.
- `release-prep` (w4:p3Y, `rounds/release-prep.md`): the new mine as the game, time speed out of play into F2, Mac "Fullscreen" kept over a restart. Ends in `ride-release.cmd`; lands only on their yes, after `track-rules-b`.
- `wall-and-floor-c` (w4:p3Q): PAUSED by their word. `sound` is theirs.

**Done today, on main:** tuning panel (no features line), TNT cart (line live), the fork of `wgpu` for the Mac's 60 (`cyates559/wgpu`; only 0BSD code in our repo), resolution slider + "Settings..." button (untried on a Mac).

## The release

- **In it:** the new mine as the game (their yes); time speed out of play; Mac "Fullscreen" fix; track rules; lower resolution. *"The new mine is fine, it doesn't need to match the old mine"*: no beams, sky, climbs or runaway cart needed.
- **At the release itself:** features.txt (WORKING NOW is what the download has), README (still names Tab), the website's controls window, Windows / Mac / Linux builds; an Apple processor never ran it; the packed Mac app was never made or started. A `v*` tag only on their word.
- **After it:** `purge` (their words: throw out, consolidate, optimise; the game works the same, faster welcome).

## Open with them, none urgent

- features.txt line for the resolution: "Screen resolution: draw the ride with fewer pixels while staying fullscreen" (asked twice, no answer).
- Measuring switches (`--costs`, `--by-turns`, local branch `speed-costs`) to main?
- The wait in their usual mine on the Mac went 15 to 34 s with the track rules (told; accepted); shortening ideas in `rounds/track-rules.md`.
- How they get builds onto the MacBook on vacation: offered a double-click that fetches and builds; no answer. **The MacBook is not ours to reach** unless they lend it.
- Later: their menu redo (one window for crash and pause, controller and key icons, start-up text that grows), words for warning signs and mining equipment, highways, the TNT explosion, Christmas lights PR #2.

## Words and standing words

- They say **highways** for tracks side by side, "dead end choice" for a way that ends the game; say "the file you double-click", not "ride version". Unsent text in a pane's input box is never theirs.
- *"you control all the tabs in this space if you need to start up new ones or close down old ones, please do. I do want to avoid the summarizing"*. A new pane for work they said yes to gets Opus 5.6 high; a summarized pane is replaced.
- `plan.txt` on the website (with `notes/PLAN.md`) may be kept current without asking; `features.txt` lines are asked one by one.
- Obstacles: the look is theirs; there is always a way through, seen in time; red means closed.
- Never tell them, before they have ridden both, which of mine one and mine two was picked and which drawn blindly (`rounds/mine-3.md`).

## Folders and files they ride

- All under `X:\Games`: `minecart-speed\ride-endless.cmd`, `minecart-wall-and-floor\ride-endless-walls.cmd`, `minecart-tnt-cart\ride-endless-tnt.cmd`, `minecart-resolution\ride-resolution.cmd`, `minecart-track-rules\ride-endless-rules.cmd`, `minecart-tuning-panel\ride-endless-tuning.cmd`. Each starts an older build of its own. Their ride notes are in that folder's `notes\playtest`. A folder is not removed without their word.
- "(dev)" in the Start menu: `X:\Games\minecart`.

## Machines

- The PC is shared: the user's game comes first; proof rides need a quiet window.
- **Cronus**, the MacBook (theirs, leaving): details in `rounds/speed.md`, "Machines". Zeus is not the measure.
- Two agents in one folder: commit with the files named.

## Known and waiting

- Cracks at shaft 587 m, cave 180 m; a chasm corner at 1,236 m almost black; empty start picture 1.5 to 2 s.
- Memory crept to 4.3 GB in five minutes on the Mac; not looked into.
- Two 1 s stops in a Mac "Fullscreen" ride, cause unknown.
- Two Windows settings only they can change (a page file on X:, the virus scanner leaving build folders out).
