# `mac-perf`: the new changes timed on the MacBook

**Where it stands (2026-12-30 16:11):** brief written.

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
