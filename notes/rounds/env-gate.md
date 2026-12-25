# env-gate: builds and test runs take turns, then a quicker test run

Side pane, started 2026-12-25 (Opus 5.6, high effort). The brief: `night-panes.md`, "env-gate".

## 1. Turns (built 2026-12-25)

At 00:54 the PC ran out of memory with several panes compiling the game at once, so this grew from "one landing at a time" to two turns that all worktrees share (`scripts/gate-lock.ps1`):

- **build**: compiling the game's own crate. `scripts/cargo.ps1` takes it for a pane's command, `check.ps1` for its clippy and for compiling the tests. It also waits until 10 GB of commit memory are free (14 at first: with nothing building only 13 are, and the queue stood still for six minutes) and limits cargo to 4 jobs.
- **tests**: a full run of the gate. `push.ps1` holds it from before the last rebase until both remotes have the commits, so what was tested is what lands.

How to use it: `notes/PROCESS-gaia.md`, "Building".

**Chosen without the user:**
- The lock is an open file, not a file somebody deletes: Windows closes it when a run ends, killed or not. First come, first served.
- A landing without Rust changes does not wait. If one lands during another pane's tests, that pane goes on top of it and does not test again; before, its push would have failed after ten minutes of tests.
- zeus is pushed before `main` in `X:\Games\minecart` moves, so a refused push leaves that folder as it was.

**Tried** in a throwaway clone with two fake remotes and a tiny crate: two Rust landings and one of notes at once, a landing whose test fails (nothing pushed, turn given back), the holder killed, a waiting run killed, exit codes through `cargo.ps1`.

**Known:** killing `cargo.ps1` or `push.ps1` frees the turn even if a compiler it started lives on for a moment.

## 2. Memory of a build

To be measured: fewer jobs, less debug information for the game's crate.

## 3. A quicker test run

Next.
