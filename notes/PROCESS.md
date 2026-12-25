# Process: the pane relay

This project is built by a chain of short-lived Claude panes inside **herdr**. Each pane does one job, writes everything worth keeping into the repo, and, **once the user says so**, starts its successor and closes. **Assume nothing survives except files in this repo.**

The user (Carsen) answers questions and play-tests. Ask them through the question dialog (`AskUserQuestion`), grill-style: concrete options, the recommended one first.

## Read the branch you work on

Every pane reads this file and `notes/STATUS.md`. Then only the file for its work:

| Your work | Read |
|---|---|
| Any pane on Gaia (the user's Windows desktop): your checkout, spawning, telling another pane something, Windows habits | `notes/PROCESS-gaia.md` |
| A round the user will play; reading play-test notes; tracing a note; map pictures | `notes/PROCESS-playtest.md` |
| A release, or anything under `site/` | `notes/PROCESS-release.md` |
| Reviewing a pull request or an idea from someone else | `notes/PROCESS-contrib.md` |

Older notes point at sections this file once held: *Panes on Gaia* is now `notes/PROCESS-gaia.md`, *Play-testing on Gaia* `notes/PROCESS-playtest.md`, *Public release and the website* `notes/PROCESS-release.md`, *Contributions from other people* `notes/PROCESS-contrib.md`, *Grilling before a change* is "A round" below.

## Rule zero: a human is in the loop at every pane boundary

**No pane spawns another pane until the user has explicitly said to.** Before handing off, a pane posts a short check-in: what it did, which defaults it chose on the user's behalf, which parked questions have piled up, and what the next pane would do. Then it waits. Only after the user says "go" does it commit, push and spawn. (Phase A once ran five review passes back to back with no human contact; the user: *"this kind of ran away from me a bit."*)

**The user says which model and which effort level every pane gets** (user, 2026-12-23: *"before you start any pane, you should ask me which model/effort level to use"*). Ask in the same dialog as the go-ahead and recommend one with a reason. The spawn scripts have no default and stop without both.

**A list the user has ticked** is a go for every job on it, with the model and effort they named for the list, also at night; what else holds is on the list's page (first one: `notes/rounds/two-days.md`, user, 2026-12-24). **A hand-off for a night names what may follow** if its first job is done early.

The other exception is a continuation pane for the *same* job when a pane runs out of context mid-task (Handoff, below); even then, tell the user first if they are around, and ask for its model and effort; if they are away it gets the ones of the pane it continues.

## The orchestrator (user, 2026-12-25)

One pane, `orchestrator`, talks with the user, keeps the plan and directs the others; it builds nothing itself (`.claude/skills/orchestrator/SKILL.md`). For every other pane:

- **Your job comes from it, and your questions go to it**, for the user or for another pane: `.\scripts\tell.ps1 orchestrator "<text>"` (into its file; nothing is typed into its pane). It brings you the answers. If the user comes to your pane and talks with you there, answer them, and tell it what they decided.
- **It says who starts, who lands next and who closes**, on the user's word. Three panes at work at most.
- **It keeps `notes/STATUS.md`, `notes/PLAN.md` and the user's page** (`notes/now.html`); you keep your round file true, with where it stands at the top.
- Where this file or a skill has a pane ask the user, spawn its successor or update STATUS, that now goes through the orchestrator.

## Files

| File | Purpose |
|---|---|
| `notes/orchestrator.md`, `notes/now.html` | The orchestrator's memory; the page that tells the user where things stand |
| `SPEC.md` | The game spec: the source of truth for how the game works. Its section 18 keeps the finished rounds |
| `notes/PLAN.md` | **The plan: every round that is left, in order**, with what each builds, what it ends in, what it waits for and what may run beside it. Its player version is `plan.txt` on the website; both change in the same commit |
| `notes/STATUS.md` | Current phase, next step, the pane log. **Read it first; update it before you hand off.** The round's pane keeps **Phase** and **Next step** true and naming panes that exist; each pane has one short row (job, state in a few words, where its story is). The gate fails over 8,000 bytes or a line over 500 characters; move the oldest rows to `notes/STATUS-archive.md` then with `.\scripts\status-archive.ps1` |
| `notes/DECISIONS.md` | Every user decision and its reasoning, with quotes where wording matters. Append; never silently rewrite |
| `notes/OPEN_QUESTIONS.md` | Non-blocking questions, parked |
| `notes/rounds/<round>.md` | Per round: what was built, how to run it, the test checklist, known issues, feedback. A pane's story goes here, not in STATUS |
| `notes/RETRO.md` | What went wrong with the process, and what was changed for it |

## A round (one pane)

A pane's round ends at the first thing the user must look at (the grill skill cuts the plan there).

1. Read `CLAUDE.md`, this file and STATUS, then your hand-off (`notes/rounds/<round>.md`). **If it has a list "Read now", that list is all you read before you start**; the rest is looked up at the step that names it. Without such a list: the branch file for your work, `notes/PLAN.md` (the order, and your round's section), the round's section of `notes/OPEN_QUESTIONS.md`, and its rows in `notes/rounds/plan-audit.md` (what was promised and not built).
   - **Whoever writes a hand-off** goes through those files for the next pane and puts into it what a wrong build would come from, then a short "Read now" and, at each step, what to look up (user, 2026-12-23, who asked whether the hand-offs should be condensed).
2. **Grill before building** (`.claude/skills/grill/SKILL.md`; user, 2026-12-15): look the facts up, then ask the user rounds of questions with a recommended answer each, until nothing is assumed. Decisions go into `notes/DECISIONS.md` before any code. A pane that starts from a brief still grills the round's open choices instead of choosing defaults. The user can skip it with "just do it". This holds for every change the user asks for, in a round or between rounds.
3. Build. Keep the gate green (below). **A new check counts once it has been seen to fail**: on a fault planted for it, or on the state before the fix (retro of impl-yard-2, 2026-12-24). Rules that exist only to serve a feature name that feature, so they can be cut with it.
   - **A comparison given to the user is split by what else differs between the samples** (for the mine: the kind of place), before a reason is named (retro of impl-mine-1-b, 2026-12-24: "choices get rarer with depth" was told from 18 places a depth; the deep sample had more shafts in it, and depth had nothing to do with it).
4. Write `notes/rounds/<round>.md`, commit, push.
5. Tell the user the round is ready to test, with the checklist. Iterate on their feedback **in this pane** until they **explicitly approve**; the round is finished only when the user says so. **The question "is the round done?" also asks for the website's line** (what would change in features.txt or plan.txt): any push that touches `site/` puts it live, so it needs the user's word. Feedback that affects later rounds goes into DECISIONS and the plan.
6. Once the user approves **and says to start the next one** (rule zero): finish the round file, update STATUS, the plan and the website's two lists, commit, push, spawn the successor. After the final round, spawn nothing.

Agent names say the job: `impl-<round>`, `review-<thing>`, `site-<thing>`, `env-retro-<n>`.

## Handoff

- **Never close your pane until all notes are committed and pushed** and the successor has started. If the spawn fails, stay open and tell the user.
- **Running low on context mid-job:** write a handoff section in your round file and a line in STATUS (done, next, gotchas), commit, tell the user, then spawn a continuation pane named `<your-name>-b` (then `-c`, …) for the same job. This is the only spawn that does not wait for a "go".
- **Spawning:** on Gaia, `.\notes\spawn-on-gaia.ps1` (`notes/PROCESS-gaia.md`). On Cronus (the Mac), `notes/spawn-next.sh <agent-name> "<kickoff>"` spawns locally and `notes/spawn-on-gaia.sh` reaches Gaia; both need `jq`.
- **A kickoff** names the agent, its job and where the job is written down, and no more: `You are <agent-name> in the minecart pane relay. Read CLAUDE.md, notes/PROCESS.md and notes/STATUS.md, then do your job (<round>, notes/rounds/<round>.md).` It does not restate the push command, the remotes or the gate: those are in the files, and a restated one goes stale.
- Only close panes you or your predecessors created for this relay. Never touch other herdr workspaces.

## Git and the gate

- **Remotes:** `zeus` is the private working remote (a bare repo on the user's server, `carsen@10.0.0.1:Documents/minecart` over SSH); `github` is the public repo (`git@github.com:cyates559/runaway-minecart.git`). **There is no remote named `origin`**; older notes that say `origin` mean `zeus`. The branch is `main`.
- **Pushing is one command: `.\scripts\push.ps1`** (pull `--rebase` from zeus, the gate, push zeus and github, a report). From a pane's own branch in a worktree it is `.\scripts\push.ps1 -Land`. Never a force push. On a machine without PowerShell (Cronus): `git pull --rebase zeus main && git push zeus main && git push github main`.
- Commit at every handoff and at every approved round. Commit messages end with the attribution line given in the session's system reminder.
- **The gate is one command: `.\scripts\check.ps1`** (`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, every test of the workspace side by side (`scripts\run-tests.ps1`), with real exit codes; GitHub CI runs the same tests through `cargo test`). Never pipe cargo through `grep` inside an `&&` chain: a failing test shipped that way.
  - **From a pane, run it as `.\scripts\check.ps1 -Quiet`** (and `.\scripts\push.ps1 -Quiet`): only the `check:` lines and, on a failure, the first error or failing test; the whole output goes to `target\check-last.log`; the exit code is the gate's own. Never shorten the gate's output with `| grep`, `| tail` or `Select-Object`: the `&&` after a pipe tests the last command, not the gate (RETRO impl-w2 item 1). The hook runs it quietly already.
  - `.\scripts\install-hooks.ps1` installs it as the clone's pre-commit hook, once per clone; every worktree shares it. `git commit --no-verify` skips it once.
  - The hook skips the cargo steps for a commit that stages no Rust, manifest or golden file.
  - **In a worktree, on its own branch, the hook runs fmt and clippy only; `push.ps1 -Land` runs everything**, once, on what is about to reach main, and refuses while a Rust, manifest or golden file is uncommitted (the tests read the files on disk). On main the hook runs the tests too. A light pass is never remembered as a full one (retro of impl-mine-1-b, 2026-12-24).
  - **One build of the game and one full test run at a time on Gaia:** the scripts wait for their turn by themselves; your own cargo commands for the game go through `scripts\cargo.ps1` (`notes/PROCESS-gaia.md`, "Building").
  - It remembers the tree it last passed on (`target\check-passed.txt`): run it by hand, stage, commit, and the hook answers in about 2 s. `-Force` runs everything regardless.
  - The hook refuses a plain commit from a folder that several agents share (`notes/PROCESS-gaia.md`, "One checkout per pane").
- **The repo is public.** Nothing private goes into tracked files (`notes/PROCESS-release.md`).
