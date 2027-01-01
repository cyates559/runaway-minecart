# `mac-ready`: the cleaned-up game on the user's MacBook, and what their release rides say

**Where it stands (2026-12-31, 18:00):** both parts done: the file is on the Mac's Desktop, not ridden by the user yet; the release sessions are read, nothing mended. **The crash they had can come back in this build too.** Pane: Opus 5.6, high effort.

## The user's words (2026-12-31)

*"I want to be able to test out the code optimizations you've made on my mac, I ran that command, can you get it setup?"* Earlier: *"I tried out the release many times today and last night, had a crash or two and noticed a weird visual artifact in one spot."*

## The way in

`ssh -o HostKeyAlias=10.0.0.172 -p 2222 carsen@localhost`: a tunnel they opened from the MacBook, which they are using. It closes when they press Ctrl+C or it sleeps; then report and wait. Nothing on their Mac is changed outside the folder you make and one file on the Desktop: not their checkout `~/Documents/minecart`, not the installed release or its folder, no settings. No window of the game opens without their say; a `--hidden` start is fine. Leave no program running.

## Ends in

1. Today's main (the clean-up, **not** `wall-and-floor`), built in release in a folder of your own on the Mac, and one file on their Desktop to double-click that starts it, with its own copy of the game and its own notes folder, starting from a copy of their release settings. Started `--hidden` once. Tell them how to ride the same mine number as in the release.
2. **What the five release sessions say** (`~/Library/Application Support/Runaway Minecart/notes/playtest`): copy them here under an ignored `notes/playtest/`; for each crash (the program closing, or a cart wreck that should not have been) and the odd picture they saw: mine, place, what the log says, likely cause. Say which it was for each; mend nothing.

Report each to the orchestrator as it is ready, the file first.

## The game on the Mac (built 17:44 to 17:55)

- **On the Desktop: `Runaway Minecart (cleaned up)`**, beside the release's `Runaway Minecart`. Double-click. It is main at 4da3aa790 (`purge` in it, not `wall-and-floor`), `--release --locked`, for this Intel Mac only.
- **Its own folder:** `~/runaway-minecart-test`. The settings (a copy of the release's: Fullscreen, 50 %, easy) and the ride notes are in `play/notes`; the source and the build in `src`. The file on the Desktop needs this folder. To remove everything: the file and the folder.
- **Tried without a window, 17:55 to 17:57, three times:** it starts as by a double-click, a note lands in its own folder, its settings and the release's whole folder stayed as they were, no new report of the graphics chip. Not tried: a window or Fullscreen, the pad, a long ride. The trial note is deleted, nothing of ours runs.
- **The wait in mine 3052192401920200309: 7.7 s**, in the release 14.6 s. One start each, and not alike: theirs was Fullscreen and ridden by hand, ours had no window. So it is a hint, not a measurement.
- The first try (`open -g`, no window) waited 18.9 s and had 50 stops of 0.1 to 0.2 s; the same mine started directly had none. Likely macOS slowing a program without a visible window. **For timing on the Mac start the game directly, not with `open -g`.**

**The same mine as in the release:** in the release press Start (Esc): the pause window shows the mine's number in the row "Seed". In the other game press Start, type the number on the keyboard (or "Digits..." with the pad), then "Ride" in the same row. The waits of the release, first start of each mine: 3052192401920200309 14.6 s, 9926595302740660115 10.4, 3705392356870605136 12.4, 6184137171334962237 18.3, 16813628093224184440 25.3. **Count only the first start of a mine after opening the game:** a second one is ready at once.

## What the five release sessions say (read 2026-12-31, 17:45 to 17:55)

Copied to `notes/playtest/` of this folder (not in git), all v0.6.0. Beside them, the Mac's own reports in `/Library/Logs/DiagnosticReports`. Times are the Mac's.

### The crash: one, and it froze the whole Mac

Session `2026-12-31_08-47-42`, mine 9926595302740660115, one start of the game from 08:45 to 09:27, real Fullscreen at 50 %. The picture stood still three times; the third time it did not come back.

| When | Where | What happened |
|---|---|---|
| 08:52:06 | 6,536 m, place -1,2,9, just after a wreck | Stops of 1 and 6 s in turn for 21 s; the Mac restarted its graphics chip 3 times |
| 09:16:03 | 982 m (paused), then 1,179 and 1,196 m, place 0,0,2 | The same for 42 s, 4 restarts |
| 09:25:39 | 8,697 m | Up to 12 s a picture, 10 restarts. At 09:27:18 the game's drawing gave up (`Buffer size 4294967296 is greater than the maximum`) and the log ends. At 09:31 the Mac was switched off with the power button (its own record: "Power button pressed for > 4 sec") |

- **The cause, as far as the reports go:** the game's drawing read graphics memory that had already been given back. Four of the 17 reports of that morning say so of `minecart` (`VA status: FREE`), the first three among them. The chip stops, macOS restarts it, and the game goes on with damaged data. The huge buffer at the end fits that: a size read back from the chip was nonsense. That last link is an inference.
- **It is older than the release.** The same fault, with the same words, is in the Mac's reports of 2026-12-27, 19:26: one of our test rides with the old game `n` (`3a28bf7`, `mine-5.md`, "The rides"), in a 1280x720 window; `nAa`, which stood still for 31 s, fits, but its log is gone. So it did not begin with our change to the graphics library (2026-12-30), nor with the clean-up, and it does not need Fullscreen.
- **So today's main can do it too.** The clean-up changed neither the graphics library nor how places are brought up and freed (`endless.rs`, `meshes.rs`, `packed.rs` are the same).
- **Not known:** which piece of memory it is. Rock of a new place arrived within about a second of two of the three first stops (09:16:03, 09:25:39), and at 08:52 new places were being brought up; but that happens all the time in a ride. The first suspect is how meshes are given back and moved while places come and go. **Next, if the user wants it mended:** the same mine on the Mac with Apple's checks for graphics memory switched on.
- It happened in 1 of 5 sessions, 7 minutes after the start.
- "A crash or two": the logs have only this one. The other four sessions end as a closed game does.

### The odd picture: a glowing green slab, from the same fault

Session `2026-12-31_08-47-42`, note 3 at 09:17 (*"some kind of bug?"*), same mine, 1,194 m, place 0,0,2: beside the track stands a flat slab, bright green to white with a black foot (`note-03-flown-small.png`).

- **It is not in the mine.** The same spot drawn on the PC from the note's own numbers (v0.6.0's line, hidden) has no slab: `--place 0,0,2 --over 2 --seed 9926595302740660115 --views @201.59:-222.11:182.39:193.48:-238.74:194.66`.
- The edge of something black and white stands at the same spot in note 2, looking back, at 09:16:37.
- Both notes were taken during or seconds after the chip's four restarts of 09:16, so damaged graphics memory is the likely cause. Whether it was there before them, no picture shows.
- The other notes of the five sessions have no text, and their pictures show nothing like it.

### The wrecks: 20, every one by the game's rules

| How many | What | Why |
|---|---|---|
| 15 | One-sided gap (14 "hit the end of the rail", 1 "fell into the gap") | 6 without a real lean; 7 leaned the right way, but only in the last 0.1 to 0.4 s, with the cart already at the gap; 22:08:43 leaned to the wrong side first; 10:07:11 see below |
| 2 | Fallen rocks | The lean began 0.5 and 0.1 s before |
| 2 | Tipped over, hard balance, the same bend (mine 9926595302740660115, 1,272 m) | No lean, and too little of it |
| 1 | The TNT cart (10:13:48) | They had turned left into that way 1.7 s before |

- **10:07:11** (mine 6184137171334962237, 7,514 m, easy): the stick was let go 2.3 s before. Without a lean the cart tilted 11 degrees to the left by itself 1.4 s before, came back level just as the gap began, and fell into it. The right rail was missing, so it needed a held lean to the left.
- **15 of 20 are the one-sided gap**, 13 of them with no lean or a late one. Whether the gap is seen too late is a question of feel, theirs to say.

