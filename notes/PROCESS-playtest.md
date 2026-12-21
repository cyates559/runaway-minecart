# Play-testing

For the pane building a round the user plays, and any pane reading what a play-test left behind. The index is `notes/PROCESS.md`.

The user play-tests on Gaia after every round; the round is finished only when they say so.

## How the user launches

- The Start Menu shortcuts **"Runaway Minecart (dev)"**, **"Runaway Minecart (yard)"** and **"Runaway Minecart (curves)"** (made by `.\scripts\install-shortcut.ps1 -Root X:\Games\minecart`), or `.\scripts\play.ps1 <args>` from `X:\Games\minecart` for a seed or dev flags. A herdr pane's shell cannot launch the game (it runs in Windows session 0: scripts are refused there, and a game started there has no window); use a shortcut or a terminal of the user's own. All run a **copy** of `X:\Games\minecart\target\debug\minecart.exe`.
- **Never tell the user to `cargo run`.** Windows locks a running executable: a game started that way lets the build compile but not replace the exe (`Access is denied (os error 5)`). The copy keeps the build free, so the pane builds while the user plays, says when the build is done, and the next launch picks it up.
- So the round's pane, which works in `X:\Games\minecart`, delivers an update by `cargo build` there and one line to the user. A pane in another worktree (a pull-request review) has the user run `.\scripts\play.ps1` from that worktree instead.
- **Which build is it?** The first line of `game.log` and the header of `notes.md` name it: version, commit (with "+ uncommitted changes" when the tree was not clean), build time, and how far it is from the last release ("33 commits past v0.5.0, game code changed: yes", or "release v0.5.0 exactly"). Compiled in by `crates/minecart/build.rs`, so a shipped exe says it too. Never work the build out from file times, and read this line before answering whether something is already released.
- Screenshots the user takes (F12) land in `X:\Games\minecart\screenshots`; a tuning snapshot from *Copy tuning* in `notes\tuning\latest.toml`.

## Tester notes

While playing, the user presses **F8 or the pad's Back button** to flag a moment: the game freezes, saves a screenshot, and opens a note box (Enter / A saves, Esc / B cancels, Tab / D-pad picks a tag; an empty note still saves). Everything lands in `notes\playtest\<launch time>\` (gitignored; quote what matters in the round notes):

- `notes.md`: one entry per note with the text, the seed, the distance, the cart state, the next switch and hazards, the last lock, the last 3 s of input, the log tail and the screenshot's name. **Every derail also writes a `Derail N` entry by itself**, so a death described afterwards has a record; bot runs write none.
- `note-NN.png` with a 1280-wide `note-NN-small.png`, and `note-NN-back.png` with its small copy: the same frozen moment looking back along the track (derail entries have none).
- `game.log`: the whole session's log.

**After a round, read `notes.md` first**; it replaces guessing at feel complaints. From Cronus, `scripts/gaia-report.sh` fetches the newest session.

**Read the small picture, always.** A picture costs context by its pixels: a 4K frame is 250k+ characters. Every tool here writes a `-small` copy beside the full one, and the full one is for the user's eyes.

**A new batch of notes goes to a fresh pane.** A pane whose context has been summarized does not take the next session's notes: it writes its state to its round file and STATUS, tells the user, and on their word a fresh pane grills and builds the batch. (The wrong numbers of one retro clustered in a pane that built notes for a day across many summaries.) The pane that built a fix may still take the notes that test that fix, while its context is whole.

## Tracing a note is one command

`.\scripts\replay.ps1 notes\playtest\<session> <note number>` replays the tester's route headlessly (the seed from `notes.md`, the switch choices from `game.log`) and prints the standard probe of the spot: a scan of the 100 m behind and 60 m ahead, the piece, the hall placement, the ground under the rails, a cross-section of the rock, which track's carve opened the air, rock hanging in the air.

- `--derail` takes a `Derail N` entry, `--at <s>` another arc length, `--pictures <dir>` adds eight views of the rock (about 7 minutes).
- It replays **on the commit the session was played on** (named in `game.log`'s first line; `-Commit <hash>` for sessions before 2026-12-19), because today's planner plans another track. Its route check says whether the commit is right.
- The library is `minecart_gen::replay` (Bevy-free: `Replay`, `probe`, `scan`, `views`, `png`, `write_png`). Never copy switch choices by hand or write a scratch test for this.
- The in-game **Seed** row on the pause menu and score card lets the user replay a seed a note names.

## Map pictures

`cargo run --release -p minecart_gen --example map -- ...` draws a seed's track from above and from the side, and with `--yard` the test yard's cuts and views (`notes/rounds/W.md`). **Each picture has a small copy beside it, `<name>-small.png`** (longer edge at most 800 px); the tool prints its path after "read". Read that one.
