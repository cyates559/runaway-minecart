# `mac-check`: today's main seen on the MacBook

**Where it stands (2026-12-30, 14:50, `mac-check`):** done, all four rides. **On the MacBook today's main draws as on Windows, holds 60 in both mines, has the TNT carts, and the game without `--endless` starts and rides.** Nothing found that speaks against a release; what was not tried is at the end. No code changed. Our folder on the MacBook is deleted, no `caffeinate` of ours is left, the user's checkout is as it was.

The user: *"I also have the macbook unlocked for  you."* A release is in their mind once the track rules are solid.

**The job:** a clean release build of today's main on the MacBook (the one the download is made of; it uses the fork `cyates559/wgpu`), then **rides in a window** (the screen is unlocked; hidden pictures are black there when it is locked): (1) look at the pictures, does it draw right with the fork? (2) `--endless`, five minutes at 720p capped at 60 in two mines: mean, least ten seconds, long pictures, beside the numbers in `rounds/speed.md`; (3) a TNT cart (mine 9 and mine 321, `rounds/tnt-cart.md`) seen there; (4) the game without `--endless` (what a player gets today) starts and rides.

**Ends in:** a short report to the orchestrator in plain words. Change no code and land nothing but this file's notes.

**Read now:** this file; `notes/rounds/speed.md`, the top and "Machines". The MacBook is `carsen@10.0.0.172` (wired), repo `~/Documents/minecart`: leave their checkout as you find it (work in a clone of your own, delete it at the end). It sleeps when idle: `ssh carsen@10.0.0.209 true`, `caffeinate -u -t 3`, then `caffeinate -s -i <command>`; leave none behind.

## What was seen (2026-12-30, 14:19 to 14:47)

**The build:** main at 252cfebd in a clone of our own, empty build folder, `--release --locked`, the Intel half of the download: 10 min 32 s, no warning, eight packages compiled from the fork. All rides in a window on the unlocked screen, on the charger, battery full, bot riding.

**1. It draws right with the fork.** Eight pairs of pictures from the same spots, MacBook beside Windows (hidden; the game behind `ride-endless-tnt.cmd`): same place, light, colours and brightness. 0.1 to 3 % of the colour values differ visibly in seven pairs, 7 % in one, where the cart is a little farther on. No error of the library in any ride.

**2. Five minutes in two mines,** 1280x720 real pixels, capped at 60, bot. Pictures a second are those after the first minute, as in `speed.md`; the lines of 29 December are from there (rides 2 and 3, the same change to the library).

| Mine | Seconds | Wait | Mean | Least 10 s | Stretches at 60 | Pictures over 30 ms | Longest | Late | Nearest a place came | Processor held at |
|---|---|---|---|---|---|---|---|---|---|---|
| 16494096567986432328, today | 300 | 7.2 s | 60.0 | 60 | 24 of 24 | 6 | 36 ms | none | 535 m | 100 % |
| the same, 29 December | 300 | | 60.0 | 59 | 23 of 24 | 26 | | none | | 100 % |
| the user's 11348424088564981510, today | 300 | 14.9 s | 60.0 | 60 | 23 of 23 | 8 | 35 ms | none | 473 m | 100 % |
| the same, 29 December | 270 | | 59.9 | 59 | 17 of 18 | 15 | | none | | 100 % |

- The seconds count from the start of the program, the wait among them. Ridden: 5.5 and 5.0 km.
- **The wait in the user's mine is 15 s; it was 37 to 41 s on 28 December.** That was the development build on a hot machine, this is the release build on a cool one: not a like for like comparison.
- **Memory: at most 4.2 and 4.3 GB, both reached at the very end.** The first ride had 3.3 after a minute and crept up from there; the user's mine stood at 3.4 for minutes and went from 3.7 to 4.3 in the last one. So five minutes do not show where it stops. The PC's rides in `speed.md` had 2.7 to 3.2. Nobody had written it down for the MacBook before, and the two systems may not count alike. Not looked into; a Mac with 8 GB has not been tried.

**3. The TNT carts are there,** red and clearly seen: mine 9 on its rails, mine 321 knocked off them. Both rides ended by "ran into the TNT cart", at 480.2 and 304.6 m, to the decimetre and the tenth of a second where Windows has them.

**4. Without `--endless`** (what a player gets today): two rides of 45 s in the window size a player gets (2560x1440 real pixels), a random seed and seed 7. It starts, rides at 60, quits without an error. A dead straight line across the rock in one picture made me look twice: it is the old mine's blocky rock, seed 7 shows the same kind of edges on Windows.

**Seen beside it**

- **The stop of 1.0 s that `speed-c` saw at its first picture** is the picture being taken, not the ride: it was there again at the first scripted picture (`plain`), and the two long rides, which took none, had nothing over 36 ms.
- Mine 321 was ready after 13.7 s on the MacBook and after 37.8 s on the PC, hidden, with an older build of the game. Not looked into (what else ran on the PC then is not known).

**What this does not show:** the packed app itself (`package-macos.sh`: both processors in one, stripped, signed) was not made or started; nothing was run on an Apple processor; rides over five minutes; the endless mine at the full window size (`speed.md`, ride 5, had 60 for 100 s); a Mac that is charging or on battery; a person riding.

**Kept,** in this folder only (`target/keep/mac-check`, not in git, goes with the worktree): logs, pictures, the pairs (`p9-*`, `p321-*`, `p7-*`: MacBook left, Windows right) and the ride scripts.
