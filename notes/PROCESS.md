# Process: Fable pane relay

This project is built by a chain of short-lived Claude panes (model `claude-fable-5-1`, auto permission mode) inside **herdr**. Each pane does one job, writes everything worth keeping into the repo, and, **once the user says so**, starts its successor and closes itself. **Assume nothing survives except files in this repo.**

The user (Carsen) answers questions and play-tests. Ask them questions with `AskUserQuestion`, grill-style: give concrete options and put a recommended option first.

## Rule zero: a human is in the loop at every pane boundary

**No pane spawns another pane until the user has explicitly said to.** Before handing off, every pane posts a short check-in to the user: what it did, which defaults it chose on their behalf, which parked questions have piled up, and what the next pane would do. Then it waits. The user may answer questions, change decisions, redirect the next pane, or stop the relay. Only after they say "go" does the pane commit, push and run `spawn-next.sh`.

This rule was added on 2026-12-03 after Phase A ran five review passes back to back with no human contact (see `notes/RETRO.md`). The user: *"I meant for each pane to have human contact before starting a new pane... so this kind of ran away from me a bit."* The one exception is a continuation pane for the *same* job when a pane runs out of context mid-task (see Handoff rules); even then, tell the user first if they are around.

## Files

| File | Purpose |
|---|---|
| `SPEC.md` | The game spec, including the **round breakdown** (the source of truth for what to build) |
| `notes/PROCESS.md` | This file: how the relay works |
| `notes/STATUS.md` | Current phase, next step, and the pane log. **Read it first and update it before you hand off** |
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

## Play-testing on Gaia (the user's desktop; added 2026-12-13)

The user play-tests on **Gaia**, a Windows desktop (`fatbu@10.0.0.102`, saved in herdr as the machine `Gaia`; `herdr --machine Gaia pane list` / `pane read` reach its panes), with the repo checked out at `X:\Games\minecart` (its `origin` is the zeus bare repo over SMB). Panes run on Cronus (this Mac) and deliver updates themselves:

1. Commit and `git push zeus main` as usual.
2. `scripts/gaia-update.sh`: ships `main` to Gaia as a git bundle over scp (Gaia's `origin` is the zeus SMB share, unreadable from a non-interactive SSH session, and Windows sshd's cmd.exe breaks git-over-ssh), pulls it there and runs `cargo build` (dev profile; ≈ 1–3 minutes for a full rebuild, seconds when nothing changed), printing the last build lines and the new HEAD. Tell the user when it is done; they relaunch.
3. The user launches with `.\scripts\play.ps1 <args>` from `X:\Games\minecart`, which runs a **copy** of `target\debug\minecart.exe`. Windows locks a running executable: a game started with `cargo run` lets the build compile but not replace the exe (`Access is denied (os error 5)`; the script says so), and only closing it lets the next update finish. The copy keeps the build target free, so updates can be built while the user plays and the next launch picks them up.
4. Screenshots the user takes land on Gaia (`X:\Games\minecart\screenshots`); a tuning snapshot from *Copy tuning* lands in `X:\Games\minecart\notes\tuning\latest.toml`. Fetch them with `scp fatbu@10.0.0.102:X:/Games/minecart/<path> .` when the user offers one.
5. The pane's own smoke tests and screenshots still run on Cronus; Gaia is the user's machine, do not launch windows there unless asked.

## Git

- Remote: `zeus` → `10.0.0.1:Documents/minecart` (bare repo). Branch: `main`.
- Commit at every handoff and at every approved round, and push with `git push zeus main`.
- Commit messages end with the attribution line given in the session's system reminder.
