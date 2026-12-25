# Panes on Gaia

For every pane running on Gaia, the user's Windows desktop (`fatbu@10.0.0.102`, herdr machine `Gaia`, workspace `minecart`). The index is `notes/PROCESS.md`.

## One checkout per pane (user, 2026-12-19)

A **worktree** is a second folder of the same repository on its own branch: two panes in two worktrees never see each other's half-finished files. Two panes in one folder do: one committed with `git add -A` six times and the last time found three of the other's Rust files in its tree.

- **The round's pane works in `X:\Games\minecart`, on `main`.** That is the pane building the round the user plays; it hands the folder to the next round's pane (`-Handoff`). The Start Menu shortcut and `scripts\play.ps1` launch from this folder, so nothing changes for the user and nothing is built twice.
- **Every other pane gets its own worktree**, `X:\Games\minecart-<agent-name>` on a branch named after the agent, made from `main` by the spawn script. (Site work once had a standing one, `X:\Games\minecart-site`; it is gone, and a site pane gets its own like any other.)
- **Each worktree has its own build folder** (`target\`). The first build there compiles our three crates only: the libraries are copied ("Building", below); without the copy it took 15 min 47 s. A pane that never compiles (most site work) pays nothing. (One shared build folder for side panes was measured at 56 s for a second worktree's first build; the user chose separate folders.)
- **Never edit a file in another pane's folder.** To change a file another pane is working on, tell it first what and when (`scripts\tell.ps1`), keep the change small, and land it on main where it can pick it up.
- **Landing on main from a worktree: `.\scripts\push.ps1 -Land`.** It puts your branch on top of main (a rebase; `-Merge` for a long-lived branch such as the site's), runs the gate, fast-forwards `main` in `X:\Games\minecart` and pushes both remotes. Land in small steps; never force. The round's folder gains your files by that fast-forward; if one of its edited files is in the way the fast-forward is skipped and that pane picks the commits up at its own next `push.ps1`.
- **A pane removes its worktree before it closes**: the `close-pane` skill, `.\scripts\close-pane.ps1`. It refuses while anything is uncommitted, not on main, or not on zeus.
- **The commit hook backs this up.** In a folder where herdr shows more than one agent, a plain `git commit` is refused; name your files: `git commit -m "..." -- <path> <path>` (a new file: `git add <path>` first). Git shows the hook a named-path commit as a temporary index file, which is how it tells. A merge or rebase being finished passes. Where herdr cannot be asked (a contributor's clone, CI, a pane over plain SSH) there is nothing to count and the commit passes.
- **Moving a running pane into a worktree** (a pane that shares `X:\Games\minecart` and is not the round's): at a quiet moment, commit your own files by path, then `git worktree add -b <your-name> X:\Games\minecart-<your-name> main`, tell the user, and have them (or the pane that spawned you) restart you there with `-Cwd`. Uncommitted files do not travel with a worktree; commit first.

## Building: one pane at a time

On 2026-12-25 at 00:54 the PC ran out of memory because too many panes compiled the game at once. So every cargo command that compiles the game's own crate (`-p minecart`, `--workspace`, clippy) takes **turns**. Put this where `cargo` stood, the same in Bash and in PowerShell:

```
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/cargo.ps1 test -p minecart faults -- --nocapture
```

- It waits for the build turn and for enough free memory, says so while it waits, limits cargo's jobs, and gives cargo's exit code. Waiting can take minutes: run it in the background.
- **The libraries (Bevy and the rest) are compiled once for all folders** and copied: the first build in a turn does it by itself. To have them before that, right after a rebase that changed them: `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/shared-libs.ps1`. After a change of Bevy, the toolchain or the libraries' profile in `Cargo.toml`: the same command with `-Publish` in your folder, and land the change after that; otherwise every folder compiles for a quarter of an hour or more.
- `-p minecart_gen` and `-p minecart_sim` are small: plain `cargo`, no turn.
- `check.ps1`, `push.ps1` and the commit hook take their turns by themselves. A full test run has a turn of its own (one at a time); others may build while its tests run. A push without Rust changes waits for nobody.
- The limits are in `scripts/gate-lock.ps1`; a line in `X:\Games\minecart\.git\gate\limits.txt` (`BuildFreeGB 8`) changes one at once, for the runs that already wait too. Who waits two minutes for memory gives the turn back.
- Who has which turn, and who waits: `powershell -NoProfile -File scripts/gate-lock.ps1 -Show`. A run that was killed gives its turn back; there is nothing to clean up.
- **What holds a turn runs below normal priority**, with everything it starts, so that terminals and small commands come first. While anybody holds a turn, every program under `X:\Games\minecart*\target` that belongs to no turn (counting, pictures, a test run by hand) gets the lowest priority, and its own back afterwards: it goes on, but slowly, and may nearly stand still while a landing's tests run. That is meant so. How long each full test run took: `X:\Games\minecart\.git\gate\test-runs.txt`.
- **While the user rides, nobody gets a new turn**; the waiting line and `-Show` say THE USER IS RIDING. Who holds a turn goes on at the lowest priority, and so does every program under `X:\Games\minecart*\target`; when the game has ended, everything gets its priority back. Nothing to do for a pane, and nothing is stopped: wait. The user's game is `minecart.exe` or `minecart-<n>.exe` (the copy their shortcuts start) without `--hidden`; so never start one without `--hidden` yourself. `scripts/gate-watch.ps1` does this, one hidden process for all folders, started by whoever is at the gate. Plain `cargo` outside the turns (`-p minecart_gen`) it does not see: leave that until the game has ended.
- "LLVM ERROR: out of memory", "the paging file is too small", "memory allocation failed" and "found invalid metadata files" are no fault in the code: build again.

## Spawning: `.\notes\spawn-on-gaia.ps1 <agent-name> "<kickoff>" -Model <id> -Effort <level>`

Only on the user's word, with the model and effort level the user named for this pane (rule zero); the script stops without both. The script's header lists every switch; the ones that matter:

| You want | Switches |
|---|---|
| A side pane beside you, in its own worktree | none: that is the default |
| The same in an existing idle shell pane, or in a new tab | `-InPane <id>` / `-NewTab <label>` |
| Your successor for the same round (takes your folder, closes you about 8 s after it prints "kickoff delivered": end your turn there) | `-Handoff` |
| A pane in an existing folder (a pull request's) | `-Cwd <path>`, or `-Worktree <path> -Branch <name>` to make one |
| A long kickoff, or one with quotes | `-KickoffFile <path>` (quotes in a text argument are safe too) |
| Website work (the user's usual choice for it is Opus) | `-Model claude-opus-5-6`, and the effort they name |
| A pane on Cronus | `-Machine Cronus -FromPane w6:p<J> -Cwd /Users/carsen/Documents/minecart` |
| To see the commands without running them | `-DryRun` |

The caller stays open unless it hands off. "kickoff delivered" means that the new agent works; if the kickoff stood unsent in its input line, the script pressed Enter once more (only on its own text). "NOT STARTED" says why, and a hand-off then closes nothing. The script answers Claude Code's first-launch trust prompt, waits for the agent, and adds four lines to the kickoff: the agent's folder and branch, its tell file, the push command, how it closes. By hand, if a step fails: `herdr pane send-keys <pane> down enter` answers the trust prompt, `herdr agent prompt <name> <text>` sends a kickoff. Never trust a home folder. `send-keys` takes key names only; `pane run` and `send-text` take text.

## Telling another pane something: `.\scripts\tell.ps1 <agent> "<text>"`

herdr refuses a prompt while the agent has a question dialog open (`agent_blocked`), and a dialog can stay open for an hour. `tell.ps1` appends the message to the agent's tell file (`X:\Games\minecart\.git\tell\<agent>.md`, shared by every worktree, never committed) and retries the prompt until it lands. Run it in the background and carry on. **Read your own tell file** when you start, after every question dialog and before every commit.

## The user plays on this machine

- They launch from the Start Menu shortcut or `.\scripts\play.ps1` (`notes/PROCESS-playtest.md`); the round's pane runs `cargo build` in `X:\Games\minecart`, says when it is done, and they relaunch.
- **Do not run cargo or open a game window while the user is playing.** `Get-Process minecart*` shows a running game; `GetLastInputInfo` through `Add-Type` gives the seconds since the last key or mouse event. 30+ minutes idle and no game is a safe window.
- **Smoke tests open a window on the user's desktop.** Keep them short (`--exit-at`), use `--window 960x540`, say so first. Bevy's log goes to **stderr** (redirect that, not stdout, with `Start-Process`).

## Windows habits

- PowerShell, not zsh: no `head`, `grep`, `sed` on cmd.exe paths; use PowerShell equivalents or Git Bash.
- **Long scripts go to a file.** A shell call over a few thousand characters fails as too long; write a long script to the session's scratchpad folder and run it from there.
- **Git identity** is set repo-locally (`user.name`, `user.email`, the same author as every commit in the log); a fresh clone needs the same or the first commit fails with "Author identity unknown".
- **Overnight runs:** Gaia sleeps after 2 h without input and hibernates after 3 h; builds and the game do not count as activity, and a sleeping machine kills the pane. For an overnight round: `powercfg /change standby-timeout-ac 0; powercfg /change hibernate-timeout-ac 0`, and restore in the morning (`standby-timeout-ac 120`, `hibernate-timeout-ac 180`). The monitor turning off is fine. Do not lock the screen.
- **Claude Code plugins** (user scope, picked up by a new pane): `mattpocock-skills` and `rust-analyzer-lsp` from `claude-plugins-official`. The LSP gives rust-analyzer diagnostics as tools; the gate stays `scripts\check.ps1` regardless.

## Cronus (the Mac) is the fallback

If anything about Gaia blocks a pane, spawn the next one on Cronus (`notes/spawn-next.sh` from there), or ask the user. A pane on Cronus delivers a build to Gaia with `scripts/gaia-update.sh` (it ships `main` as a git bundle over scp, pulls it there and runs `cargo build`) and reads play-test sessions with `scripts/gaia-report.sh`. Cronus has no PowerShell: the push there is `git pull --rebase zeus main && git push zeus main && git push github main`.
