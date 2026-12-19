# Process: Fable pane relay

This project is built by a chain of short-lived Claude panes (model `claude-fable-5-2`, auto permission mode; since 2026-12-19 the user wants **Opus** panes for all website work under `site/`, and allows Opus for the track supports of round W1 if they reuse the existing look: DECISIONS 2026-12-19) inside **herdr**. Each pane does one job, writes everything worth keeping into the repo, and, **once the user says so**, starts its successor and closes itself. **Assume nothing survives except files in this repo.**

The user (Carsen) answers questions and play-tests. Ask them questions with `AskUserQuestion`, grill-style: give concrete options and put a recommended option first.

## Rule zero: a human is in the loop at every pane boundary

**No pane spawns another pane until the user has explicitly said to.** Before handing off, every pane posts a short check-in to the user: what it did, which defaults it chose on their behalf, which parked questions have piled up, and what the next pane would do. Then it waits. The user may answer questions, change decisions, redirect the next pane, or stop the relay. Only after they say "go" does the pane commit, push and run `spawn-next.sh`.

This rule was added on 2026-12-03 after Phase A ran five review passes back to back with no human contact (see `notes/RETRO.md`). The user: *"I meant for each pane to have human contact before starting a new pane... so this kind of ran away from me a bit."* The one exception is a continuation pane for the *same* job when a pane runs out of context mid-task (see Handoff rules); even then, tell the user first if they are around.

## Files

| File | Purpose |
|---|---|
| `SPEC.md` | The game spec, including the **round breakdown** (the source of truth for what to build) |
| `notes/PROCESS.md` | This file: how the relay works |
| `notes/STATUS.md` | Current phase, next step, and the pane log. **Read it first and update it before you hand off.** Kept light: the round's pane keeps **Phase** and **Next step** true and naming panes that exist; each pane has one short row (job, state in a few words, where its story is). The story goes in the round file. The gate (`scripts\check.ps1`) fails over 8,000 bytes or a line over 500 characters; move the oldest rows to `notes/STATUS-archive.md` then |
| `notes/STATUS-archive.md` | The long rows of every pane up to 2026-12-18, word for word, and rows moved out of STATUS since |
| `notes/DECISIONS.md` | Every user decision and its reasoning, plus quotes where wording matters. Append to it; never silently rewrite it |
| `notes/OPEN_QUESTIONS.md` | Non-blocking questions and nitpicks that are parked for later |
| `notes/rounds/RN.md` | Per-round notes: what was built, how to run it, the test checklist, known issues, and feedback |
| `notes/spawn-next.sh` | Starts the successor pane and then closes the current one |

## Phase A: Spec review loop (one pane per pass)

Agent names: `review-1`, `review-2`, …

1. Read `CLAUDE.md`, all of `notes/`, and `SPEC.md`.
2. Review the spec for:
   - Ambiguities, contradictions, and missing decisions.
   - Anything that isn't feasible in Bevy/Avian as written.
   - Above all, **the round breakdown**. Every round must:
     - fit in one pane session;
     - end with a build the user can **run and play-test** (`cargo run`);
     - have an explicit **"How to test"** checklist and exit criteria;
     - build on the previous round with no big-bang rewrites.
     Split the milestones into rounds as needed (M1 is probably several rounds).
3. Classify each finding:
   - **Blocking:** it would change what gets built. Ask the user, or fix it yourself if the default is obvious, and log the fix in DECISIONS.md.
   - **Non-blocking:** park it in `OPEN_QUESTIONS.md`. Nitpicks never trigger another pass.
4. Update `SPEC.md`, `DECISIONS.md`, `OPEN_QUESTIONS.md`, and add your entry to the log in `STATUS.md`.
5. Commit and push (see Git below).
6. Check in with the user (rule zero): summarise the findings and the defaults you chose, recommend either another pass or starting Phase B, and **wait**.
7. Hand off as the user directs:
   - Another pass: spawn `review-<N+1>`. Your own edits are then checked by a fresh reviewer.
   - Start building: set STATUS to Phase B, round 1, and spawn `impl-r1`.
   - Recommend starting Phase B as soon as a pass changes nothing that the next three rounds would build differently; a spec this size is never "clean".

## Phase B: Implementation rounds (one pane per round)

Agent names: `impl-r1`, `impl-r2`, …

1. Read `CLAUDE.md`, all of `notes/`, `SPEC.md`, and the previous round's notes.
2. **Scoped review:** check only this round's section and whatever it depends on. If something blocking is unclear, ask the user, then update SPEC/DECISIONS. Do not re-run a full spec review. Rules that exist only to serve a feature should name that feature, so they can be cut with it.
3. Implement the round.
   - Keep `cargo build`, `cargo clippy`, and `cargo test` clean.
   - Launch the game yourself briefly to make sure it starts.
4. Write `notes/rounds/R<N>.md`: what was built, how to run it, the test checklist, tuning values, and known issues. Commit and push.
5. Tell the user the round is ready to test, and include the checklist **plus a short list of the defaults you chose on their behalf and any parked questions worth asking now** (ask them in bulk, grill-style).
   - Iterate on their feedback **in this same pane** until they **explicitly approve** the round.
   - Log any feedback that affects future rounds in SPEC/DECISIONS.
6. Once the user approves the round **and says to start the next one** (rule zero):
   - Finish `R<N>.md`, update `STATUS.md`, commit `Round N: <summary>`, push.
   - Spawn `impl-r<N+1>`. After the final round, spawn nothing and tell the user the spec is complete.

## Handoff rules

- **Never close your own pane until all notes are committed and pushed** and the successor has started. `spawn-next.sh` closes your pane last, and only if the spawn succeeded.
- **If the spawn fails,** do not close your pane. Tell the user what happened.
- **Running low on context mid-job:**
  1. Write a handoff section in STATUS.md (what's done, what's next, gotchas).
  2. Commit.
  3. Tell the user, then spawn a continuation pane named `<your-name>-b` (then `-c`, …) for the same job. This is the only spawn that does not wait for a "go"; it continues a job the user already approved.
- Usage:
  ```
  notes/spawn-next.sh <agent-name> "<one-line kickoff>"
  ```
  Kickoff template:
  ```
  You are <agent-name> in the minecart pane relay. Read CLAUDE.md, notes/PROCESS.md and notes/STATUS.md, then do your job (<Phase A pass N | Phase B round N>).
  ```
- Only close panes you or your predecessors created for this relay. Never touch other herdr workspaces.

## Grilling before a change (user, 2026-12-15)

Every change the user asks for, in a round or between rounds, starts with a **grilling session** (`.claude/skills/grill/SKILL.md`, adapted from Matt Pocock's `grilling`): the pane looks the facts up (tester notes, SPEC, DECISIONS, the code), then asks the user rounds of numbered questions with a recommended answer each, until nothing is left assumed. The decisions go into `notes/DECISIONS.md` before any code is written. The user can skip it with "just do it". A pane that starts a round from a brief still grills the user on the round's open choices before building, instead of choosing defaults on their behalf (the "defaults chosen without the user" sections of DECISIONS are the thing this replaces).

## Play-testing on Gaia (the user's desktop; added 2026-12-13)

The user play-tests on **Gaia**, a Windows desktop (`fatbu@10.0.0.102`, saved in herdr as the machine `Gaia`; `herdr --machine Gaia pane list` / `pane read` reach its panes), with the repo checked out at `X:\Games\minecart` (its `origin` is the zeus bare repo over SMB). Panes run on Cronus (this Mac) and deliver updates themselves:

1. Commit and `git push zeus main` as usual.
2. `scripts/gaia-update.sh`: ships `main` to Gaia as a git bundle over scp (written when Gaia's remote was the zeus SMB share, unreadable from a non-interactive SSH session, and Windows sshd's cmd.exe breaks git-over-ssh), pulls it there and runs `cargo build` (dev profile; ≈ 1–3 minutes for a full rebuild, seconds when nothing changed), printing the last build lines and the new HEAD. Tell the user when it is done; they relaunch.
3. The user launches from the **Start Menu shortcut "Runaway Minecart (dev)"** (on the desktop until 2026-12-18) (made by `.\scripts\install-shortcut.ps1 -Root X:\Games\minecart`; user, 2026-12-17), or with `.\scripts\play.ps1 <args>` from `X:\Games\minecart` for a seed or dev flags. Both run a **copy** of `target\debug\minecart.exe`. **Never tell the user to `cargo run`**: Windows locks a running executable, so a game started that way (or from the build exe itself) lets the build compile but not replace the exe (`Access is denied (os error 5)`), and only closing it lets the next update finish; the R9 pane lost about nine waits to that. The copy keeps the build target free, so the pane builds while the user plays, says when the build is done, and the next launch picks it up.
4. Screenshots the user takes land on Gaia (`X:\Games\minecart\screenshots`); a tuning snapshot from *Copy tuning* lands in `X:\Games\minecart\notes\tuning\latest.toml`. Fetch them with `scp fatbu@10.0.0.102:X:/Games/minecart/<path> .` when the user offers one.
5. The pane's own smoke tests and screenshots still run on Cronus; Gaia is the user's machine, do not launch windows there unless asked (a pane *running on* Gaia, see below, may run brief scripted smoke tests when the user is not mid-run; say so first).
6. **Tester notes (since 2026-12-13, after R6):** while playing, the user presses **F8 or the pad's Back button** to flag a moment: the game freezes, saves a screenshot of the frozen frame, and opens a note box at the bottom of the screen (Enter / A saves, Esc / B cancels, Tab / D-pad picks a tag; an empty note still saves). Everything lands in `notes/playtest/<launch time>/` on the machine the game runs on: `notes.md` (one entry per note: the text, the seed, the distance, the cart state, the next switch and hazards, the last lock, the last 3 s of input, the log tail, the screenshot's name), `note-NN.png` with a 1280-wide `note-NN-small.png` beside it (**read the small one**; a 4K frame costs 250k+ characters of context), `note-NN-back.png` and its small copy (since 2026-12-18: the same frozen moment **looking back along the track** from over the cart, for a note that says "behind me"; derail entries have none), and `game.log` (the whole session's log). **The build is named** in the header of `notes.md` and the first line of `game.log` (version, commit with "+ uncommitted changes" if the tree was not clean, build time; compiled in by `crates/minecart/build.rs`, so the shipped exe says it too): never work the build out from file times. **Every derail also writes a `Derail N` entry by itself** (same block, headed by the cause, with `derail-NN-small.png`), so a death the user describes afterwards has a record even without F8; bot runs write none. **After a round, read `notes.md` first**; it replaces guessing at feel complaints. From Cronus, `scripts/gaia-report.sh` fetches the newest session (`--all` for every new one) into `notes/playtest/gaia/` and prints it; a pane on Gaia reads `notes\playtest\<session>\notes.md` directly. The folder is gitignored; quote what matters in the round notes. **Tracing a note is one command** (RETRO review-r10 item 1): `.\scripts\replay.ps1 notes\playtest\<session> <note number>` replays the tester's route headlessly (the seed from `notes.md`, the switch choices from `game.log`) and prints the standard probe of the spot: a scan of the 100 m behind and 60 m ahead, the piece, the hall placement, the ground under the rails at five offsets, a cross-section of the rock, which track's carve opened the air, rock hanging in the air. `--derail` takes a `Derail N` entry, `--at <s>` another arc length of that run, `--pictures <dir>` adds eight PNG views of the rock (about 7 minutes). It replays **on the commit the session was played on** (named in `game.log`'s first line; `-Commit <hash>` for sessions before 2026-12-19, picked by the session's time), because today's planner plans another track; its route check (every switch where the log has it) says whether the commit is right. The library is `minecart_gen::replay` (Bevy-free; `Replay`, `probe`, `scan`, `views`, `png`), which the realism checks and the R10.5 map tool also use: never copy switch choices by hand or write a scratch test for this again. The in-game **Seed** row on the pause menu and score card (Left / Right or typed digits, Enter) lets the user replay a seed a note names.

7. **A new batch of play-test notes goes to a fresh pane** (RETRO review-r10 item 8). A pane whose context has been summarized does not take the next session's notes: it writes its state to its round file and STATUS, tells the user, and on their word (rule zero) a fresh pane grills and builds the batch. A review pane that built notes for a day across many summaries is where the wrong numbers of that retro clustered. The pane that built a fix may still take the notes that test that same fix, while its context is whole.

### Panes on Gaia (since 2026-12-13)

The user may ask for the next pane to run **on Gaia** itself (herdr machine `Gaia`, workspace `minecart`, checkout `X:\Games\minecart`, Claude Code installed), so builds and play-tests share one machine. **Spawning: `.\notes\spawn-on-gaia.ps1 <agent-name> "<kickoff>"`** (from a pane on Gaia; from Git Bash prefix it with `powershell -NoProfile -ExecutionPolicy Bypass -File`). It splits a pane off the calling pane (`HERDR_PANE_ID`; a fixed pane id went stale once and the spawn failed), checks the shell is in the checkout, starts Claude, answers the first-launch trust prompt if one appears, waits for the agent to be ready, sends the kickoff, focuses it and closes the caller (`-Keep` leaves it open, `-DryRun` prints the commands). `-Machine`, `-FromPane`, `-Cwd` and `-Model` retarget it: a side pane on Cronus is `-Machine Cronus -FromPane w6:p<J> -Cwd /Users/carsen/Documents/minecart`, another model `-Model claude-opus-5-5`. From Cronus (bash) `notes/spawn-on-gaia.sh` does the same for Gaia and `notes/spawn-next.sh` spawns locally; both need `jq`. Differences for a pane on Gaia:

- **No double quotes in a kickoff passed to `spawn-on-gaia.ps1`** (impl-r10, 2026-12-17): PowerShell 5.1 hands a native exe the argument with its embedded `"` unescaped, so herdr saw the text split at the first quoted phrase (`unknown option: before`) and the prompt step threw after the agent had started. Write the kickoff with single quotes, or replace `"` with `'` before the call; if it happens anyway, the agent is idle in its pane and `herdr agent prompt <name> <text>` finishes the hand-off. Call the script in-process (`& .\notes\spawn-on-gaia.ps1 ...`), not through a nested `powershell -File`, which splits the kickoff on spaces.
- **Windows.** PowerShell, not zsh: no `head`, `grep`, `sed` on cmd.exe paths; use PowerShell equivalents or Git Bash. Paths are `X:\Games\minecart\...`.
- **Long scripts go to a file.** A Bash call over a few thousand characters fails as too long for the Windows shell (impl-r9 lost two); write a long patch or python script to the session's scratchpad folder and run it from there.
- **Git:** the private remote is named **`zeus`** and goes over SSH (`carsen@10.0.0.1:Documents/minecart`; user, 2026-12-19: it was `origin` over the SMB share `\\10.0.0.1\carsen\Documents\minecart`, which began to answer *Access is denied* that day while SSH worked): `git push zeus main` is the push. `scripts/gaia-update.sh` is for panes on Cronus only; a pane on Gaia just `cargo build`s.
- **The user plays on the same machine:** they launch from the Start Menu shortcut or `.\scripts\play.ps1 <args>` (a copy of the exe, so `cargo build` keeps working while they play; never `cargo run`, item 3 above); the pane runs `cargo build`, tells them when it is done and they relaunch. The tester notes are local: `notes\playtest\<session>\notes.md`.
- **Smoke tests open a window on the user's desktop.** Keep them short (`--exit-at`), use `--window 960x540`, and do not run them while the user is mid-run; screenshots land in `screenshots\` and the pane reads them as usual. To know whether the user is at the machine, read the input idle time (impl-r9): `GetLastInputInfo` through `Add-Type` in PowerShell gives seconds since the last key or mouse event, and `Get-Process minecart*` shows a running game; 30+ minutes idle and no game is a safe window. Bevy's log goes to **stderr** (redirect it, not stdout, when a run is started with `Start-Process`).
- **First launch in a folder** shows Claude Code's "Is this a project you trust?" prompt; the ps1 script answers it. By hand: `pane send-keys <pane> down enter`, wait for `agent get <name>` to be idle, then `agent prompt`. Never trust a home folder.
- **Git identity on Gaia:** the checkout had no `user.name` / `user.email` and the first commit failed with "Author identity unknown". impl-r7 set them **repo-locally** (`git config user.name` / `user.email`, the same author as every commit in the log); a fresh clone on another machine needs the same.
- **Overnight runs:** Gaia's power plan sleeps after 2 h of no input and hibernates after 3 h; builds and the game do not count as activity, and a sleeping machine kills the pane. For an overnight round set both to never (`powercfg /change standby-timeout-ac 0; powercfg /change hibernate-timeout-ac 0`) and restore them in the morning (`7200` and `10800` seconds, as minutes: `standby-timeout-ac 120`, `hibernate-timeout-ac 180`). The monitor turning off is fine; screenshots still work. Do not lock the screen.
- **Claude Code plugins on Gaia** (user, 2026-12-15/16): `mattpocock-skills` and `rust-analyzer-lsp`, both from `claude-plugins-official`, installed at user scope (`claude plugin install <name>@claude-plugins-official`); a new pane picks them up. The LSP plugin gives rust-analyzer diagnostics and references as tools (the binary is in `~/.cargo/bin`); keep `cargo clippy -D warnings` and `cargo test` as the gate before every commit regardless.
- **A side pane on Cronus from Gaia** (impl-r9, 2026-12-15, `mac-build`): the ps1 script with `-Machine Cronus -FromPane w6:p<J> -Cwd /Users/carsen/Documents/minecart` (the minecart workspace there is `w6`); it re-`cd`s the shell when a split ignores `--cwd`, which that one did. `send-keys` takes key names only; `pane run` / `send-text` take text.
- **Cronus stays the fallback:** if anything about Gaia blocks a pane (SMB push, toolchain), spawn the next pane on Cronus with `notes/spawn-next.sh` from there, or ask the user.

## Contributions from other people (user, 2026-12-18)

People other than the user can add side features and suggestions (the user's partner: Christmas lights). `CONTRIBUTING.md` is the guide **their** Claude follows; the website's **Contribute** wizard sends them there with one line to type. Two paths:

- **A pull request**, from Claude Code (the Code tab of the Claude app): the contributor is grilled and decides, exactly as the user is here; their decisions go in `notes/contrib/<branch>.md` (never in DECISIONS, STATUS or the rounds, so pull requests never collide with the relay), with their play-test notes and a few shrunk screenshots in `notes/contrib/<branch>/`.
- **An idea**, from a Claude chat (no file access): the same grilling, ending in a GitHub issue they post.

**Reviewing one (the user's way):** the user reads it, has a pane review it, plays it, and decides. A pane asked to review fetches it into its own worktree (`git fetch github pull/<n>/head:pr-<n>`, `git worktree add ..\minecart-pr-<n> pr-<n>`), reads `notes/contrib/<branch>.md`, reviews the diff against CLAUDE.md, SPEC and DECISIONS (Bevy-free gen and sim, tests, the gate, the look), builds it and tells the user how to play it (a copy of that worktree's exe, as `play.ps1` does). Never merge without the user's word. On merge, the pane copies the contributor's decisions into DECISIONS as one dated entry (*"from PR #n by <name>"*) and, if the change finished a features-list item, updates the Notepad as CLAUDE.md says. An idea from an issue the user takes on is grilled with the user like any change, quoting the issue.

## Git

- Remotes: **`zeus`** is the private working remote, a bare repo on the user's server (`carsen@10.0.0.1:Documents/minecart` over SSH, on Gaia since 2026-12-19 and on macOS; there is no remote named `origin` any more, and older notes that say `origin` mean this one); **`github` is the public repo `git@github.com:cyates559/runaway-minecart.git`** (SSH; Gaia's `~/.ssh/id_ed25519` and, since 2026-12-15, Cronus's `~/.ssh/id_rsa` are registered with the user's account; Cronus's remote is named `github` too). Branch: `main`.
- Commit at every handoff and at every approved round, and push to **both**: `git pull --rebase zeus main && git push zeus main && git push github main`. The GitHub push runs CI (tests + clippy `-D warnings` on windows-latest). **The local gate is one command, `.\scripts\check.ps1`** (`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, real exit codes; never pipe cargo through `grep` inside an `&&` chain, which is how a failing test shipped in R9). `.\scripts\install-hooks.ps1` installs it as the pre-commit hook of the clone (every worktree shares it; a fresh clone runs it once); in hook mode a commit that stages no Rust, manifest or golden file skips the cargo steps, and `git commit --no-verify` skips the hook once. **It remembers the tree it last passed on** (`target\check-passed.txt`: the git tree of the files on disk, plus the toolchain), so run it by hand, stage, commit, and the hook answers in about 2 s instead of running the tests a second time (41 to 119 s); any changed, added or removed file is another tree and runs everything, `-Force` runs it regardless. Run it before every push to GitHub regardless. CI had been red since it was set up (impl-r8): the runner checks files out with CRLF, and the planner golden compared raw text; fixed by impl-r9 (the test normalises line endings, `.gitattributes` keeps `golden/*.txt` LF). Job logs need admin rights through the API; the job page in Chrome shows them without signing in.
- Commit messages end with the attribution line given in the session's system reminder.
- **The repo is public** (0BSD). Nothing private goes into tracked files: no play-test sessions (`notes/playtest/` is ignored), no credentials, and keep machine details to what PROCESS already has (LAN addresses and the `fatbu` login are there; the user accepted that on 2026-12-14).

## Public release and the website (set up 2026-12-14 by impl-r8)

- **Repo:** https://github.com/cyates559/runaway-minecart (public, 0BSD, `LICENSE`, `README.md` with the player controls). The Cargo manifest's `license` field is `0BSD`.
- **A release = a tag.** `git tag vX.Y.Z && git push github vX.Y.Z` runs `.github/workflows/release.yml`: it calls `scripts\package.ps1 -Version vX.Y.Z` on windows-latest and attaches `dist/runaway-minecart-vX.Y.Z-windows-x64.zip` (release exe, `assets/gamepad_mappings.txt`, `LICENSE`, `README.txt` for players) to a GitHub release with generated notes. A cold build takes 20–30 min; later ones use the cache. If a tag push right after another push starts no run, delete and re-push the tag (`git push github :refs/tags/vX.Y.Z && git push github vX.Y.Z`). Bump `version` in `Cargo.toml` for a new release; the zip name takes the tag.
- **Local packaging:** `.\scripts\package.ps1` writes the same zip into `dist\` (ignored).
- **macOS build (mac-build, 2026-12-15):** the release workflow has a `macos-latest` job running `scripts/package-macos.sh <tag>`: a **universal** (arm64 + x86_64, `lipo`) release binary in `Runaway Minecart.app` (`Contents/MacOS/minecart`, `Contents/Resources/gamepad_mappings.txt`, a generated `Info.plist`, macOS 11+), **ad-hoc signed, not notarized**, zipped with `LICENSE` and `README.txt` (from `scripts/README-players-macos.txt`) into `dist/runaway-minecart-macos.zip`. A third job (`release`) collects both zips and creates the release, so the two builds never race to create it; if either build fails, no release is made (fix, delete and re-push the tag). On Cronus, `scripts/package-macos.sh` makes the same zip (≈ 2 cold release builds); Cronus is an **Intel** Mac, so only the x86_64 slice can be run here. Gatekeeper: macOS 15+ has no right-click → Open bypass; players use *System Settings → Privacy & Security → Open Anyway* or `xattr -dr com.apple.quarantine "Runaway Minecart.app"` (the site and the README say so). A Mac `.app` writes its F8 notes, tuning and pad log to `~/Library/Application Support/Runaway Minecart/` (`paths.rs`; the bundle stays untouched and its folder is read-only under App Translocation).
- **Zip names carry no version** (since v0.2.0): `runaway-minecart-windows-x64.zip`, `runaway-minecart-macos.zip`; the version is on the README's first line and in the app's `Info.plist`. The site's two buttons link `releases/latest/download/<name>` directly, so renaming a zip breaks the site.
- **Shipped-exe paths (`crates/minecart/src/paths.rs`):** when the checkout the exe was built from no longer exists (a friend's machine), the gamepad mappings, F8 notes (`notes\playtest\`), `Copy tuning` (`notes\tuning\latest.toml`) and the pad log all resolve next to the exe; `MINECART_ROOT` overrides. Dev builds run from the checkout keep using the repo. A tester sends back their `notes\playtest\<session>` folder.
- **Website:** `site/` is deployed by `.github/workflows/pages.yml` (GitHub Actions source) on every push that touches `site/**`; `site/CNAME` holds `runawayminecart.com`. The landing page's two download buttons (Windows, macOS; the visitor's platform first) point at `releases/latest/download/<zip>`, so a new tag updates them with no site change. The screenshots are `site/shots/01.jpg`… (1920×1080 JPEG, 100–230 KB each; the picture viewer steps through them with back / next, and `01.jpg` is the link preview). Since 2026-12-17 they are eight of the user's F12 shots from that evening (`screenshots/shot-001` cropped above the note box, 011, 021, 013, 028, 031, 033, 034); to change them, edit the files and the `SHOTS` list (captions, alt text) in `index.html`. The **features.txt Notepad** at the bottom of the page lists what works, what's in development and what's planned, in player words with no dates: the rule is in `CLAUDE.md`: a commit that finishes or changes an item updates its line in the same commit, a finished feature waits under IN DEVELOPMENT → "Built, coming in the next release", and **cutting a release moves those lines to WORKING NOW** (do it in the commit before the tag). **The site waits for the downloads** (RETRO review-r10 item 7): the Pages workflow first runs `scripts/site-release-check.sh`, which asks whether both zips of the version in `Cargo.toml` can be downloaded; for a release commit they cannot yet, so the deploy is skipped (the run says *Site held*), and the Release workflow's last job (`site`) starts the Pages workflow again once the release is up. So the release commit must bump `version` in `Cargo.toml` in the same push as the Notepad change, and the version is never bumped at any other time (a bumped version with no tag holds every site deploy; *Run workflow* with `force` on the Pages workflow overrides). The page is an early-2000s desktop: the wallpaper is `site/wallpaper.svg`, drawn by `python scripts/site_wallpaper.py`; the app icon and favicon come from `assets/icon/*.svg` via `scripts/make-icons.ps1`.
- **DNS (GoDaddy, done 2026-12-14):** `@` A → 185.199.108/109/110/111.153, `www` CNAME → `cyates559.github.io`, TXT `_github-pages-challenge-cyates559` for the Pages domain verification. Enforce HTTPS is ticked in Settings → Pages once GitHub's DNS check passes.
- **Unsigned exe:** Windows SmartScreen warns; players click *More info → Run anyway*. The player README and the site say so. Code signing (and Mac notarization, which needs a paid Apple Developer account the user does not have) is a later decision.
- **Status checks without `gh`:** the anonymous GitHub API allows 60 requests an hour per address; poll the release page HTML (`/releases/expanded_assets/<tag>`) or read the Actions page in Chrome instead of hammering the API.
