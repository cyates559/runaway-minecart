# `rock-game`: the mixed rock becomes the game's rock

**Where it stands:** brief written 2026-12-26, morning, by `orchestrator`; a fresh pane `rock-game` (Opus 5.6, high effort: the user's yes, *"yes start the fresh pane for the mixed rock"*). Your branch starts from `rock-mixed` (8aa2352). Keep this line true.

## The user's words

- 2026-12-25, of the rock that is fixed when dug: *"dug8 looks better honestly ... bigger triangles makes the rocks feel bigger and scarier ... I wonder if the bigger sized triangles could be more mixed in with the smaller ones close to the track."* Then, after riding: *"I still think that the mixed is better than dug8."*
- 2026-12-26, after riding the mended rides in `X:\Games\minecart-rock-mixed` (cave, chasm, shaft): *"the mixed rock looks great."*
- Of speed, after the MacBook was measured (60 frames a second on average at 1920x1080, 39 at its own 3072x1920; the kind of rock made no difference there, on zeus or on Gaia): *"this seems good enough. hoping that future optimizations will help"*. Their goal, not a requirement: 60 frames a second on that MacBook at about 1080p.
- Of rails and timber: *"now the thing I notice is actaully the timbers/ties/tracks lod changing as I get closer to them. not a huge issue but I would like to look into it eventually."* **Not this job.** Rails and timber keep changing at 26 m as today.

## The job

Step two as `rock-mixed` wrote it: read `notes/rounds/rock-mixed.md` whole, its end ("Step two") is your list. In short:

1. The mixed rock (`--rock mix:100` on the branch), with both mends and the rule that clears a sheet hanging beside a passage (`take_curtains`), is what the game draws, with no switch. The other ways (`main`, `fine`, `dug`), the three `LEVELS` and the old strips go.
2. Rock no longer changes with distance: `plugins/coarser.rs` and the rock's part of `plugins/blend.rs` go. Rails and timber keep theirs.
3. **The 500,000 in view and its test.** It was R9's number, not the user's, and three machines showed that the count of triangles does not decide the speed. My choice, to say no to: the test stays as a guard against rock running away, at a limit you set from what you count at the worst spots of cave, chasm, shaft and both mines, with a fair margin; write the number and where it came from. `SPEC.md` and the notes that name 500,000 are brought in line in the same commit.
4. The measuring parts of the branch (`no_screen`, `--steady`, the counting) stay out, or land by themselves if they are small and useful; say which.
5. To check before it lands: the whole gate; `--mine one` and `two` through their doors; `--choose-ways`; a lap looking behind zoomed out in cave, chasm and shaft (no "More than 65535 distinct"); lamps on walls against big pieces; getting ready in seconds, before and after; frames a second on Gaia at 4K for cave and chasm against main, on a quiet PC (ask me for the quiet minutes; the user rides today).
6. Golden files will change: say which and why.

## Others in your files

- **`gravel-d` is building the user's pick of gravel (C) right now** and lands it: it changes `mine/rock.rs`, `mine/dress.rs`, the ground beside the track (8 cm higher) and golden files. Let it land first, then take main in; talk to it (`scripts\tell.ps1 gravel-d`) if you meet in a file. The gravel seen from afar has to lie on rock of either size (step two, point 4): look into it once C is on main.
- `tunnel-shapes-code` (local branch, not landed, waits for the user's ride) changes `rock/pass.rs` and `mine/dress.rs`. Do not take it in; write what it will meet when it rebases onto you.
- `endless` (branch, not landed): the dead door, in the digging. Not yours.
- `rock-mixed` rests and is worn (summarized twice): short questions only. `detail-cost` rests: it made mixed.

## It ends in

On main, the whole gate green; a short page `screenshots/rock-game/index.html` in your folder: plain words first (what changed for a rider, what was checked, what is not), main against now at the user's two spots (cave, 467 m and 691 m into the ride) and three more; the features list of the website is **not** touched (ask me: it is the user's). A report to me with `scripts\tell.ps1 orchestrator`. The ride version is refreshed afterwards on my word.

## Read now

This file; `notes/rounds/rock-mixed.md`; the top of `notes/rounds/detail-cost.md` and `notes/rounds/dig-speed.md`; `notes/PROCESS.md` ("The orchestrator", "A round"); `notes/PROCESS-gaia.md` ("Building").

## If it cannot be done

If a check of point 5 fails and the mend is not small, land nothing: write what failed, with a picture, and tell me.
