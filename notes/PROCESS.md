# Process: Fable pane relay

This project is built by a chain of short-lived Claude panes (model `claude-fable-5-1`, auto permission mode) inside **herdr**. Each pane does one job, writes everything worth keeping into the repo, starts its successor, and closes itself. **Assume nothing survives except files in this repo.**

The user (Carsen) answers questions and play-tests. Ask them questions with `AskUserQuestion`, grill-style: give concrete options and put a recommended option first.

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
6. Hand off:
   - The pass found **any blocking issue** (questions asked or substantive spec edits): spawn `review-<N+1>`. Your own edits must be checked by a fresh reviewer.
   - The pass was **clean** (nothing that would change what gets built): set STATUS to Phase B, round 1, and spawn `impl-r1`.
   - **Cap:** if this is pass 5 and it is still not clean, ask the user whether to keep reviewing or start implementing.

## Phase B: Implementation rounds (one pane per round)

Agent names: `impl-r1`, `impl-r2`, …

1. Read `CLAUDE.md`, all of `notes/`, `SPEC.md`, and the previous round's notes.
2. **Scoped review:** check only this round's section and whatever it depends on. If something blocking is unclear, ask the user, then update SPEC/DECISIONS. Do not re-run a full spec review.
3. Implement the round.
   - Keep `cargo build`, `cargo clippy`, and `cargo test` clean.
   - Launch the game yourself briefly to make sure it starts.
4. Write `notes/rounds/R<N>.md`: what was built, how to run it, the test checklist, tuning values, and known issues. Commit and push.
5. Tell the user the round is ready to test, and include the checklist.
   - Iterate on their feedback **in this same pane** until they **explicitly approve** the round.
   - Log any feedback that affects future rounds in SPEC/DECISIONS.
6. Once the user approves:
   - Finish `R<N>.md`, update `STATUS.md`, commit `Round N: <summary>`, push.
   - Spawn `impl-r<N+1>`. After the final round, spawn nothing and tell the user the spec is complete.

## Handoff rules

- **Never close your own pane until all notes are committed and pushed** and the successor has started. `spawn-next.sh` closes your pane last, and only if the spawn succeeded.
- **If the spawn fails,** do not close your pane. Tell the user what happened.
- **Running low on context mid-job:**
  1. Write a handoff section in STATUS.md (what's done, what's next, gotchas).
  2. Commit.
  3. Spawn a continuation pane named `<your-name>-b` (then `-c`, …) for the same job.
- Usage:
  ```
  notes/spawn-next.sh <agent-name> "<one-line kickoff>"
  ```
  Kickoff template:
  ```
  You are <agent-name> in the minecart pane relay. Read CLAUDE.md, notes/PROCESS.md and notes/STATUS.md, then do your job (<Phase A pass N | Phase B round N>).
  ```
- Only close panes you or your predecessors created for this relay. Never touch other herdr workspaces.

## Git

- Remote: `zeus` → `10.0.0.1:Documents/minecart` (bare repo). Branch: `main`.
- Commit at every handoff and at every approved round, and push with `git push zeus main`.
- Commit messages end with the attribution line given in the session's system reminder.
