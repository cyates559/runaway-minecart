# `mac-perf`: the new changes timed on the MacBook

**Where it stands (2026-12-30, 16:55):** done, all rides over, the MacBook given back (our folder deleted, nothing of ours running, the user's checkout as it was). **Short: 1280x720 in a window still holds 60. Fullscreen can draw more than that and hold 60 for about two minutes; no fullscreen size was found that holds it for a long ride. The real "Fullscreen" does better than "Fullscreen windowed", but had two stops of a second. With the track rules nothing came late.** No code changed; the build with the rules is not on this branch.

## The user's words (2026-12-30, about 16:05)

*"Okay I've done what I need to do with my macbook.  you can have it for an hour.  test these changes, is the max resolution still 720p at 60fps?  I'll want you to test this with the new resolution/fullscreen changes so prepare that please... you can try different fullscreen modes see which performs better... have an opus high pane take charge of this."* Then: *"while that's going I'm going to test on this pc"*.

**The MacBook is yours until 17:11, not longer.** Leave yourself time to clean up: rides end by 16:55.

## The job

1. **The build:** today's main **with `track-rules` merged in** (local branch `track-rules`, f055d590; a merge on your own branch, clean on 30 December; main already has the resolution setting and the TNT carts). Release build on the MacBook. Nothing of it lands on main.
2. **The question in their words: is 720p still the most that holds 60?** Ride in windows on the screen, fullscreen, in **both kinds** ("Fullscreen windowed" and "Fullscreen"), at the slider's steps (`--draw-at <percent>`, `rounds/resolution.md`). Find the highest drawn size that holds 60 (mean, least ten seconds, long pictures), after the machine is warm; say which kind of fullscreen does better. Say the screen's size and each drawn size in pixels. Endless mine, the two mines of `rounds/speed.md`.
3. **The track rules on the Mac:** they make digging about a quarter slower on the PC. Is any place late, how near did one come, how long is the wait before the ride? Beside the numbers in `rounds/mac-check.md`.
4. **The pictures:** does the lower resolution draw right on a Mac (nothing in a corner, no wrong light, not black)? See `rounds/resolution.md`, "On the MacBook".

Do the most useful first: (2) and (4), then (3); a short true answer in time is better than a full one late.

**Ends in:** a short report to the orchestrator in plain words, with a small table. Change no code.

**Read now:** this file; `notes/rounds/mac-check.md` ("What was seen"); `notes/rounds/speed.md`, "Machines". The MacBook: `carsen@10.0.0.172` (wired), repo `~/Documents/minecart`: leave their checkout as you find it (a clone of your own, deleted at the end). It sleeps when idle: `ssh carsen@10.0.0.209 true`, `caffeinate -u -t 3`, then `caffeinate -s -i <command>`; leave none behind. If the screen is locked, say so at once.

**The PC:** the user is testing on it: build and run nothing heavy here.

## What was measured (2026-12-30, 16:23 to 16:55)

**The build:** main at 972c0996 with `track-rules` (f055d590) merged in, clean, `--release --locked`, 11 min 3 s, no warning. Endless, bot, capped at 60, 4 samples. On the charger.

**The sizes:** the panel has 3072x1920 pixels, but the desktop is set so that a fullscreen game gets **3584x2240**. So 100 % on the slider is more than the panel can show. 70 % is 2509x1568, 60 % is 2150x1344, 50 % is 1792x1120. 1280x720 has less than half the pixels of 50 %.

### Which size holds 60

Mine 16494096567986432328, pictures a second in seconds 61 to 111 of the ride, one ride each. The processor is slowed by the Mac itself when it gets hot; "slowed after" is when that began, "to" the least it was held at.

| Drawn | Kind | Mean | Least 10 s | Pictures over 30 ms | Slowed after | To |
|---|---|---|---|---|---|---|
| 1280x720 | window | 60.0 | 60 | 1 | never (130 s) | 100 % |
| 50 % | Fullscreen windowed | 59.8 | 59 | 10 | 60 s | 31 % |
| 60 % | Fullscreen windowed | 57.3 | 46 | 39 | 60 s | 31 % |
| 70 % | Fullscreen windowed | 48.0 | 33 | 171 | 40 s | 31 % |
| 70 % | **Fullscreen** | 60.0 | 60 | 0 | 90 s | 39 % |
| 100 % | Fullscreen windowed (begun hot, at 54 %) | 38.0 | 28 | 58 | from the start | 33 % |
| 100 % | **Fullscreen** | 51.0 | 33 | 108 | 60 s | 35 % |

- **Longer than two minutes it drops:** 50 % Fullscreen windowed had one stretch of 50 at 131 s.
- **The user's mine (11348424088564981510), 70 %, Fullscreen, 210 s ridden:** after the first minute mean 56.6, least 49, 7 of 15 stretches at 60.
- **Two stops of 1.0 s in that ride,** at 599 and 3,405 m (seconds 42 and 196). The game's own work in those pictures was 7 and 27 ms, so it waited for something outside it. None in the other two rides in real Fullscreen, none in any other kind. The cause is not known.
- **Heat decides it:** in the cool first 40 seconds every size up to 70 % holds 60 in this mine. The likeliest reason is that a busy graphics chip heats the processor beside it.

**What this does not show:** real Fullscreen at 50, 60 or 80 % was not ridden, so the best size there for a long ride is open. One ride each, with at most 60 s to cool between them and an 11 minute build before them. The 1280x720 ride was 130 s; `mac-check` had 300 s in both mines, without the track rules.

### A fault: "Fullscreen" is not there at the start

Started with `--fullscreen` and the kind "Fullscreen", the log says `Could not find monitor for Current; falling back to borderless fullscreen`: one gets Fullscreen windowed. Chosen in the pause menu during the ride it is the real one (the picture stands for 1.5 s while it changes). The game reads a remembered "Fullscreen" the same way (`main.rs`, the window's `mode`), so by the code a player who chose it gets the other kind after the next start, while the menu says "Fullscreen". Not tried through the remembered setting, nor on Windows. Until it is mended: choose Fullscreen again after each start.

The rides `a100x`, `a50x` and `pic70x` in the logs were meant as Fullscreen and are Fullscreen windowed for this reason; they are not in the table.

### The track rules on the MacBook

| | Without (this morning, `mac-check`) | With |
|---|---|---|
| Late | none | none, in 9 timed rides |
| Nearest a place came, mine 16494096567986432328 | 535 m | 535 m; 390 and 204 m in the two 100 % Fullscreen windowed rides begun hot |
| Nearest, the user's mine | 473 m | 473 m |
| Wait, mine 16494096567986432328 | 7.2 s | 7.1 to 7.9 s (10.1 once, begun hot) |
| **Wait, the user's mine** | **14.9 s** | **34.2 s** (one ride) |
| Digging a place, the same 21 places, 1280x720 window | 11.1 s | 15.5 s |

- **The longer wait** is the first place's rock: 16.5 s, was 5.2; the second's 9.5, was 4.1. The processor was at full speed both times. It is inside the "about 40 s at worst" of `speed.md`, and near it.
- Memory at most 3.6 GB.

### The pictures

At 50 and at 70 % (Fullscreen windowed) beside 100 % from the same spots: same place, light and brightness, nothing in a corner, not black. Edges a little softer, letters as sharp as before. In real Fullscreen only the pause window at 70 % was looked at; it was right too. These are the game's own pictures, not photographs of the screen.

**Kept** in this folder only (`target/keep/mac-perf`, not in git): logs, pictures, ride scripts.
