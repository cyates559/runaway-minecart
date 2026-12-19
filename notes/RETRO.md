# Retrospective: Phase A (five review passes), written by `review-5` on 2026-11-27

Asked for by the user. Keep this short and append to it at later checkpoints (end of M1, end of M2, …).

## What worked

- **Reviewers re-deriving each other's math.** Pass 3 caught a sign error in pass 2's balance equation that would have made side obstacles unplaceable; pass 3's fix was then verified numerically by pass 4. Fresh eyes per pass is the single most valuable thing the relay did.
- **"Fix with the obvious default, log it, move on."** No pass blocked on the user. The spec went from "milestones only" to a 16-round breakdown with checklists in one day of wall-clock time.
- **The notes survive pane death.** Each pane's DECISIONS entry reads as a complete story; review-5 could reconstruct everything from the repo alone.
- **The round breakdown rule (every round ends in `cargo run`)** forced real ordering decisions early (ragdoll before hazards, f64 from R1, tube colliders until R9) instead of leaving them to be discovered mid-implementation.

## What did not work

- **Five passes with zero user contact.** Every pass found something, so the loop never terminated by itself and the user saw none of ~25 defaults until the cap forced a conversation. When the user finally looked, they cut a whole feature (ghost) in one sentence, which four passes had spent effort making robust. **The cap did its job but too late.**
- **The "clean pass" exit criterion is unreachable for a spec this size.** A careful reviewer of a 750-line physics-and-procgen spec will always find a substantive hole. The loop should have been bounded by *diminishing returns*, not by cleanliness.
- **Reviewers optimised for a goal the user did not hold.** Much of the planner-determinism work (sub-step timing, step-phase tests) was justified by ghosts and bit-exact replays. Nobody asked whether the user cared about bit-exactness. A single question at pass 2 ("how deterministic does this need to be?") would have saved work.
- **The spec grew denser with every pass.** Long parenthetical derivations now live inside normative text (§5.3, §5.4, §7.2). Correct, but harder for an impl pane to scan.

## The root cause (user, 2026-12-03)

The user's intent was always **human contact before every new pane**. The planning pane wrote PROCESS.md with automatic spawning instead, and five panes followed it to the letter. User: *"I meant for each pane to have human contact before starting a new pane... so this kind of ran away from me a bit."* Fixed as **rule zero** in PROCESS.md. Lesson for the planning pane of any future project: have the user read the process doc before the first spawn.

## Changes to try in Phase B

1. **A human go-ahead before every spawn** (now PROCESS rule zero), with a short recap of the defaults chosen and the questions that piled up.
2. **Batch non-blocking spec questions and ask them in bulk** at the round boundary (via `AskUserQuestion`, grill-style) instead of parking everything indefinitely in OPEN_QUESTIONS.
3. **Ask "do you care about X?" before engineering for X.** If a rule exists only to serve a feature, name the feature in the spec so it can be cut with the feature.
4. **If a future spec review loop is needed, cap it at 2–3 passes** and make the exit criterion "the last pass changed nothing an impl pane would build differently *in the next three rounds*", not "the spec is clean".
5. **Keep derivations out of normative text.** Put them in a "Why" sub-bullet or in `notes/`, keep the rule itself one sentence.

# Checkpoint: Phase B after round 6 (R1–R6 + L1), written by `impl-r6` on 2026-12-13

Asked for by the user at the R6 approval. Evidence: the commit log (≈ 110 commits over 2026-12-11 → 13, most of them play-test iterations), the pane log in STATUS.md, the round notes.

## What worked

- **Rule zero.** Every round had human contact and the user redirected cheaply and early: Assisted mode dropped (R2), blades and lamps dropped the same evening they were built (R5), a camera round inserted into L1, switch readability pulled forward into R6. Nothing ran away.
- **Checklists through `AskUserQuestion`.** The R6 checklist gave a pass/fail per spec item and isolated the one open item (choice direction) in a single exchange. Free-text feedback never did that.
- **The fairness bot.** It found seven unfair or unholdable placements (lean lag at frogs, gap before a bend, gap on a bank ease, …) before the user saw any of them, and it turned "the turns felt unfair" into a test that runs on 60 seeds in seconds. The user's own verdict after the fixes: "the turns felt more fair."
- **Scripted smoke tests** (`--shot-s`, `--exit-at`, `--bot`, screenshots read back by the pane). Panes verified their own builds without the user; the one round without them (R5, locked screen) shipped a wall across the junction that the first play-test hit.
- **The Gaia loop** (push → bundle → build → "relaunch"): about a minute from commit to playable once it existed, and the user never touched git.
- **Notes as the only memory.** This pane was compacted mid-round and continued from the repo plus the transcript without losing a decision.

## Time sinks, biggest first

1. **Debugging the fairness bot one death at a time.** The largest share of R6's build time. Each death needed a `debug_bot_run` trace, a diagnosis, and then a decision: planner rule (a real unfairness) or bot skill (the bot's controller, not the game). About half were bot skill (controller unstable in curves, lift overshoot, not landing after a gap, Choose fighting Land) and still had to be fixed before the bot was a usable oracle. **Lesson:** build the bot's trace harness and a death classifier (planner rule vs bot skill vs sim bug) first, and keep the bot's controller as simple as the game allows; a clever bot hides unfair tracks, a dumb bot makes false alarms, and both cost hours.
2. **Feel complaints without data.** "I chose a different direction than where I ended up" took two guesses (decision point where the rails part, switch stand; then the snap blend) before the cause was found by instrumenting the lock (stick, lean past balance, roll over the last 0.5 s). The fix (read the choice from the stick, no spring lag) was then a one-liner. **Lesson:** instrument first, guess second. Every "felt wrong" needs seed, distance and the last two seconds of input to be debuggable.
3. **Setting up Gaia.** Three iterations in about an hour: the SMB `origin` is unreadable from a non-interactive SSH session, git-over-ssh dies in Windows cmd.exe, and a running exe blocks the build. Paid once; it is now a script and a PROCESS section.
4. **Streaming feedback, one item per rebuild.** On 2026-12-13 single feedback items drove separate build cycles at 10:15, 10:20, 14:15, 14:33, 17:21 and 18:06. Each cycle is a Gaia build plus a relaunch for the user. Small deltas are easier to judge, so this is a trade-off, not a mistake, but a 15-minute session that ends in one batched message would have halved the cycles.
5. **Building the question instead of asking it.** Blades and lamps (R5), plank debris (R4), Assisted mode (R2), the 60 m stub wall (R5) were built and then cut on sight. Each cost an hour or two. Often the user genuinely needed to see it ("I'll judge in play"), so the fix is not "always ask" but "a sentence or a screenshot before a feature that is mostly look".
6. **Measuring on a locked screen.** R5 had no screenshots and L1's performance night was void (macOS throttles a locked screen). Now a rule in TESTING.md; a cheap check at the start of any perf work.
7. **Pane length.** Long play-test loops fill a pane with build output. This pane compacted once with no loss, and R5 and L1 ran many iterations too, so compaction is working; the cost is small but the handoff section in STATUS has to stay current for when it is not.
8. **API guesswork** (leafwing's processor API, Bevy 0.20 renames) and auto-mode denials (`rm` of screenshots): compile-fix cycles and a changed habit (fresh screenshot dirs). Minor.

## Changes to try from R7

1. **A "flag this moment" key in the game (F8):** *(built the same evening, with a note box and the pad's Back button; see R6.md)* writes `notes/flags/<seed>-<distance>.toml` with the seed, mode, arc length, the last 2 s of stick input, the planner's view of the next switch and hazard, and takes a screenshot. The user hits it whenever something felt wrong and says so later; the pane fetches the flags with `scp`. Replaces guessing. Half a day; the lock diagnostic already produces most of the data.
2. **`scripts/gaia-report.sh`:** *(built)* fetch flags, screenshots, `notes/tuning/latest.toml` and the game terminal's log from Gaia in one command after a session.
3. **Play-test protocol:** the user plays a fixed seed set once per build (say 1, 4, 18) plus one fresh seed, states the mode up front, flags moments with F8, and sends one batched message per session. Fixed seeds make before/after comparable; the batch halves the build cycles.
4. **Bots before features for anything that claims fairness:** R7's obstacles get their `hazard_ok` gate and a bot run in the first commit, not the last.
5. **Instrument before guessing on feel.** If a complaint cannot be reproduced from a flag, add the readout that would have reproduced it before changing anything.
6. **For look-only features, a screenshot or a sentence first.** The user judges in a minute what takes an hour to build.
7. **Tuning snapshots as the default answer to "tune this".** F2 + *Copy tuning* + the pane baking the TOML worked well for the cart look in L1; use it for hazard density and deadzone instead of rebuilds.

## Retro of impl-r9 (2026-12-14 to 16), written by impl-r9 on 2026-12-16; the user: "have a third pane work on all of these"

From the session log (607 Bash calls, 119 cargo runs, 33 question dialogs, 14 of them rejected) and the steering files. A pane named `env-retro` builds these; in order of severity.

1. **No local guardrail; CI went red twice.** `ci.yml` runs tests and clippy only after a push, and `gh run list` returned nothing on Gaia so the pane never saw it. One commit went out with a failing gen test because `cargo test` was piped through grep inside an `&&` chain; another needed a clippy follow-up. Build: `scripts/check.ps1` (fmt --check, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, real exit codes), installed as a pre-commit hook (`.git/hooks` has only samples; a `scripts/install-hooks.ps1` so a fresh clone gets it), named as the one command in PROCESS "Git".
2. **4K screenshots are the costliest thing in context.** Every F8 note and smoke screenshot is 3840×2160 and reads in at 250k–420k characters; impl-r9 read about a dozen, several twice after compaction. Build: `tester_notes` saves a 1280-wide copy beside the full one and names the small one in `notes.md`; the same for `--shot-at` / F12 in `devtools`.
3. **The build exe was locked by a running game about nine times.** `scripts/play.ps1` copies to `target\play\minecart-<n>.exe`, so the lock came from `target\debug\minecart.exe` being launched directly. Each time cost a background wait loop. Build: ask the user how they launch; make the play script the only reachable path (a desktop shortcut, or a `scripts/play.cmd` wrapper) and document it.
4. **Deaths leave no trace unless F8 is pressed.** Twice the user described a death with no session folder behind it. Build: `tester_notes` writes its F8 block (cart, hazards ahead, last lock, cause) automatically on every derail, as "Derail N" entries in the session's `notes.md`, screenshot included (small copy only).
5. **Line endings.** `core.autocrlf=true` with LF-written files prints a warning per file on every commit, and the same mismatch caused a real CI failure in R9. Build: `* text=auto eol=lf` in `.gitattributes` beside the golden-file rule; renormalise once (`git add --renormalize .`) in a commit of its own.
6. **PROCESS "Panes on Gaia" is sediment.** 22 lines over 300 characters, four of them step-by-step workarounds (no jq, the trust prompt, the ignored split cwd). Build: `notes/spawn-on-gaia.ps1 <name> "<kickoff>"` that splits, starts and prompts (python for the id parse) and replaces those paragraphs with one pointer; prune what the script makes redundant.
7. **Grill rounds were rejected wholesale.** 14 of 33 dialogs came back rejected, mostly a batch of three or four questions resting on a premise the user then corrected. Build: one line in `.claude/skills/grill/SKILL.md`: after a correction, re-ask one question, not a new batch.
8. **Minor.** Two Bash calls failed as too long for the Windows shell. Build: a line in PROCESS "Panes on Gaia": long patch scripts go to the scratchpad as a file and run from there.

Coordination: `env-retro` works in a git worktree (`X:\Games\minecart-retro`, branch `retro-env`) so its uncommitted edits never land in impl-r10's `git add`; it lands each item on `main` by rebasing onto `origin/main` and pushing `retro-env:main` to both remotes, then tells impl-r10 (`herdr agent prompt impl-r10 "<one line>"`) what landed and what to pull.

### What changed (env-retro, 2026-12-17)

All eight landed on `main`, one commit each, in order, each rebased onto impl-r10's commits and pushed to both remotes with one line to impl-r10 after it (`herdr agent prompt impl-r10`). The worktree-plus-side-pane arrangement worked: no edit of impl-r10's files, no conflict in either direction, and impl-r10 ran `cargo fmt --all` over its files within minutes of hearing about the gate.

1. `scripts\check.ps1` is the gate (fmt --check, clippy -D warnings, cargo test; 34 s warm, 17 min cold). `scripts\install-hooks.ps1` installs it as the clone's pre-commit hook (shared by every worktree). Two follow-ups the first hour taught: hook mode skips the cargo steps for notes-only commits, and its fmt check judges only the **staged** files (13 files on main were unformatted when the hook went live, and rustfmt follows `mod` declarations, so the check intersects `cargo fmt -l` with the staged list).
2. `plugins/shots.rs`: every screenshot gets a 1280-wide `-small` copy, encoded off the main thread; `notes.md` names the small one first. Unit-tested; not seen in a window.
3. The user launched with `cargo run` ("as you instructed me"), which is the lock. A desktop shortcut "Runaway Minecart (dev)" now runs `play.ps1` with no arguments (`scripts\install-shortcut.ps1 -Root <checkout>`); PROCESS says never to tell the user to `cargo run`. Their older `Minecart.lnk` points at a release exe and was left.
4. `Derail N` entries in `notes.md` at every derail (cause in the heading, `derail-NN-small.png` 0.5 s in, none in bot runs). Unit-tested; not seen in a window.
5. `* text=auto eol=lf` (cmd/bat CRLF). The renormalise touched nothing: every tracked file was LF already; the warnings were checkout-side.
6. `notes\spawn-on-gaia.ps1` (dry-run tested only: no pane may be spawned by this pane). PROCESS "Panes on Gaia" lost three workaround paragraphs.
7. One grill rule: after a correction, one question.
8. One PROCESS line: long scripts go to the scratchpad.

Left for the next pane: run the two windowed checks when the machine is idle (`--seed 4 --crash-at 8 --shot-at 10 --exit-at 14 --window 960x540 --notes-dir <scratch> --shot-dir <scratch>`: a `Derail 1` entry with its small shot, and `shot-001-small.png` at 1280×720), and the first real spawn through the ps1 script.

## Retro of review-r10 (2026-12-18), written by review-r10; the user: "I agree with all your suggestions. lets implement them (you can use another split pane)"

The pane reviewed the R10 fix round overnight, then built the user's play-test notes for a day (six sessions), released v0.3.0 and opened R10.5. Eight changes to the environment, most valuable first; `env-retro-2` builds them.

1. **Tracing a play-test note is one command.** The headless replay of the user's route (`realism_tests::Replay`) found four causes in minutes each, but every use was hand work: the switch choices copied by eye from `game.log` into a route string, a scratch test appended to `realism_tests.rs`, compile errors, then deleted, about six times. Wanted: a tool that takes a session folder and a note number, reads the seed and the choices from the log, replays to the spot and prints the standard probe (piece, hall placement, ground under the rails, a cross-section, floating rock, which track carved the air), with pictures on request (`tool_snapshots`).
2. **A note says which build it came from, and looks behind.** The build was worked out each time from the exe's timestamp against the log's start; the user once believed they were not on the latest build when they were. Note 4 of 19:18 ("messed up behind me") is untraceable: the frame looks forward. Wanted: the commit in the header of `notes.md` (and the log's first line), and a second frame looking back with each note.
3. **Numbers in a question are measured first.** Three dialogs carried a wrong number: gravel sizes read from a stale comment; 65 % gravel quoted for 8 degrees, 48 % built; "no helix where a hall is due" would have removed nine helixes in ten. Wanted: one grill rule.
4. **`STATUS.md` is light and current.** 32 KB in 38 lines, read first by every pane; row 21 grew by six appended paragraphs; "Next step" named a pane two days gone; the pane told the user the plan went R10 to R11 when T1 sits between. Wanted: one short line per pane with a pointer to its round file, and a length limit in the gate.
5. **The gate does not run the tests twice.** The full tests, then the same tests in the commit hook, for about twenty commits. Wanted: `check.ps1` remembers the tree it last passed on.
6. **`spawn-on-gaia.ps1` splits from the caller.** Its default pane (`w4:p2`) no longer exists (the first spawn failed) and its default model is the previous one.
7. **The site does not run ahead of the download.** The release commit moved lines to WORKING NOW at once while the packages built for 40 minutes or more.
8. **A new batch of play-test notes goes to a fresh pane.** A review pane became the builder for a day across many context summaries; the mistakes of item 3 cluster after them.
