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

### What changed (env-retro-2, 2026-12-18 night)

All eight are on `main`, one commit each, from the worktree `X:\Games\minecart-env` (since removed; branch
`env-retro-2`), each rebased onto the round's commits and pushed to both remotes, with one line
to the round's pane after each (`grill-r10-5`, then `impl-r10-5` once it existed; one line could
not be delivered because that pane was waiting in a question dialog, and went with the next).
In the order built:

6. **`notes\spawn-on-gaia.ps1`** splits from the calling pane (`HERDR_PANE_ID`) and starts
   `claude-fable-5-2`; `-Machine` without `-FromPane` is refused. The two bash spawn scripts got
   the model too. *Dry-run only: this pane may spawn nothing.*
3. **One grill rule**: a number that describes what an option would do comes from a headless
   run of that option, named before the dialog, or carries "(unmeasured)"; after a context
   summary every number is unmeasured again.
8. **One PROCESS line** (Play-testing on Gaia, item 7): a new batch of notes goes to a fresh
   pane, not to one that has been summarized.
5. **`scripts\check.ps1` remembers the tree it passed on** (`target\check-passed.txt`: the git
   tree of the files on disk, plus `rustc -vV` and `RUSTFLAGS`). The hook asks about the
   staged tree, so it skips only when what is committed is what was tested. Measured on a
   staged Rust change: the hook alone 119 s (41 s when forced with everything warm; the tests
   took 32 to 105 s through the evening, the machine was busy), **2.5 s after a manual pass**;
   the next real commit (item 2) took 1 s. Thirteen cases run, among them an
   edited file, an added untracked file, and a staged tree that differs from the disk.
4. **`notes/STATUS.md` is 4.9 KB** (it was 34.9 KB): one short row per pane with a pointer to
   its round file, the old file word for word in `notes/STATUS-archive.md` (checked: no line
   of it is missing). The gate fails over 8,000 bytes or a line over 500 characters, in the
   hook too. The round's pane was told before and after.
2. **A note names its build and looks behind.** `build.rs` compiles in the commit (with
   "+ uncommitted changes" when the tree was not clean) and the build time; the first line of
   `game.log` and the header of `notes.md` carry them, the shipped exe included. Every F8 note
   saves `note-NN-back.png` and its small copy: after the forward shot the camera stands over
   the cart looking back for six frames, then returns before the box opens (about 55 ms more
   at 144 fps, and the view visibly flicks back and forth). Derail entries get none: the
   crash camera owns the view and the game is not frozen. Four new unit tests.
1. **Tracing a note is one command**: `.\scripts\replay.ps1 <session> <note>`. The library is
   `minecart_gen::replay` (Bevy-free: `Replay`, `floating_rocks` and the snapshot camera lifted
   out of `realism_tests.rs`, plus the session reader, the probe, a scan along the track, PNG
   views and a PNG writer), the tool is the example `replay`, an example and not a test
   because it takes arguments, builds without Bevy and the R10.5 map tool calls the same
   library. **Found while trying it: a replay is only right on the commit that was played.**
   On today's code the 19:18 route leaves the log at the fifth switch; so the script checks out
   the session's commit under `target\` and the tool refuses to probe when a switch is not
   where the log has it. The 20.4 km replay takes 0.9 s, the probe a few seconds, the eight
   pictures about 7 minutes. Note 4 of 19:18 is traced (`notes/rounds/R10-review.md`, last
   section): the tunnel comes out high in a hall's wall where a second hall overlaps it, with
   a 20 m drop under the rails within 20 m.
   The two realism checks that ride `Replay` pass unchanged.
7. **The site waits for the downloads.** The Pages workflow first asks
   (`scripts/site-release-check.sh`) whether both zips of the version in `Cargo.toml` can be
   downloaded and skips the deploy if not; the Release workflow's new last job starts the
   Pages workflow once they can. No tag was pushed by this pane. It met a real case by
   chance: another pane released v0.5.0 while this was built, and the Pages run of this commit
   (`8bfd325`) passed its gate job and **skipped the deploy** while those packages were
   building. Locally the script says deploy for 0.3.0 and 0.4.0, hold for 9.9.9.

**Not tested, and why:**

- *Needs a window* (the user was at the machine with a game running all evening): the
  look-back frame (that `note-NN-back.png` shows the track behind, that the forward frame is
  still the chase view, that the camera returns and the orbit starts where it did), and the
  build line in a real session's `game.log` and `notes.md`. The next play-test shows all of
  it; if a back frame shows the forward view, raise the frame counts in `back_step`.
- The first real spawn through `spawn-on-gaia.ps1`, and the new model name in the two bash
  scripts on Cronus.
- The Pages gate letting a deploy through in CI: so far it has only held (v0.5.0 was still building when this was written). The first site push after those downloads exist shows it; if the deploy job is skipped then, read the gate job's log.
- The Release workflow's `site` job: it runs at the next tag. If it fails, the site of that
  release stays held; *Run workflow* on Pages (with `force` if needed) deploys it.
- `scripts\replay.ps1` reading the commit from a real new-format log: run on a copy of the
  19:18 session with the build line added by hand (it found the commit and all switches).
- The copied-in tool compiled against one old commit (`8fb1ca5`); an older one may differ.

**Left for the next pane:** "the missing part of the post" (19:18, note 3) is still untraced:
it is timber, which the probe does not look at.

**Cleaned up on the user's word (2026-12-18 night):** the worktree `X:\Games\minecart-env`
(with its scratch checkout of `8fb1ca5`) and the branch `env-retro-2` are removed, and so are
the finished worktrees `X:\Games\minecart-review` and `X:\Games\minecart-pr-1` (clean, nothing
unmerged). `minecart-site` and `minecart-pr-2` belong to live panes and were left.

## Retro of impl-r10-5 (2026-12-18 night to 19), written by impl-r10-5; the user: "agreed with all your ideas/concerns, lets implement all the fixes"

The pane grilled and built R10.5 overnight (hall sites, the map tool, an aiming planner, all switched off), then talked the user through a new plan (W1 to W5), spawned three panes and renamed the remote. 282 shell calls, 81 file reads, four context summaries. Nine changes to the environment, worst first; `env-retro-3` builds them in its own worktree.

1. **Every pane has its own worktree.** `impl-w1b` and this pane shared `X:\Games\minecart`; the pane committed with `git add -A` six times and the last time found three of `impl-w1b`'s Rust files uncommitted in the tree. The user: *"tbh I thought we were already using worktrees but I realize we never talked through that."* Wanted: the spawn script makes a worktree per pane by default; the commit hook refuses a commit from a checkout that more than one live agent sits in unless the files were named by path.
2. **The spawn script covers the spawns that happen.** None of this session's three spawns fitted `spawn-on-gaia.ps1`: it always splits (the site tab had an idle shell), cannot open a tab (linux), closes the caller unless `-Keep`, refuses a dirty tree, and takes the kickoff as an argument (the "no double quotes" rule). Three one-off scripts were written. Wanted: `-InPane <id>`, `-NewTab <label>`, `-KickoffFile <path>`, and the caller kept unless it hands off its own round; the quoting paragraph in PROCESS goes.
3. **A pane waiting on a dialog can be told something.** herdr answers `agent_blocked` while a question dialog is open; two corrections (no measurements in the site grill, the remote's new name) never arrived and the user relayed both. Wanted: `scripts\tell.ps1 <agent> <text>` that retries until the agent is free and also appends to a file the agent's kickoff says to read.
4. **The map tool writes a small picture too.** Its PNGs cost 45 to 70 KB of context each and were read about a dozen times. Wanted: a small copy beside each, as F8 notes have; PROCESS says read the small one.
5. **A round fits one pane.** R10.5's kickoff held a grill, a tool, a world model, a planner, a carve, deletions and a golden refresh: four summaries. Wanted: a size rule in the grill skill: a pane's round ends at the first thing the user must look at.
6. **A world-level grill starts open.** Seven dialogs and a night's build went into rectangular halls; the user's real wish (continuous caves, a graph, "know what's there") came out the next morning in free talk. Wanted: the grill skill opens any world-level change with one open question (what the user pictures, what they would give up for it) before the option dialogs.
7. **A question is asked by the pane that can show the answer.** This pane told the site pane to grill reach numbers; the user: *"I wonder if that's the wrong place to decide that?"* Wanted: one line in the grill skill.
8. **`PROCESS.md` is split by branch.** 25 KB, read whole twice, mixing Gaia panes, play-testing, releases and the website, and contributions, with history in it. Wanted: four files and a short index, so a site pane does not load the play-test loop.
9. **Smaller.** (a) One push command, `scripts\push.ps1` (pull, push both remotes, report), so kickoffs stop restating it: the stale name `origin` reached two fresh panes that way. (b) The build line says how far the build is from the release ("N commits past v0.5.0, game code changed: yes/no"): the user asked to release what was already out. (c) The pane's own habit, no fix owed: about ten throwaway Python patch scripts where the Edit tool does it directly.

What worked: the STATUS length check stopped an over-long line at commit time; the remembered gate made notes-only commits take seconds.

### What changed (env-retro-3, 2026-12-19)

All nine are on `main` (`a5e2501..0c0c3ad` and the commit of this section), built in the worktree `X:\Games\minecart-retro` (branch `retro-env-3`), landed with the new `scripts\push.ps1 -Land`, which fast-forwarded the round's folder without touching `impl-w1b`'s uncommitted files. The user was asked one dialog of four questions about item 1 (DECISIONS, "one checkout per pane") and allowed one real spawn test.

1. **One checkout per pane.** The user's choices: the round's pane keeps `X:\Games\minecart` and hands it on, so the shortcut and `play.ps1` do not change; every other pane gets `X:\Games\minecart-<name>` on its own branch with its own build folder; a pane removes its worktree before it closes. Built: the spawn script makes the worktree by default; `scripts\check.ps1` in hook mode asks herdr who sits in the folder and refuses a plain commit when it is more than one agent, passing a commit that names its files (git gives the hook a `next-index-<pid>.lock` index for those) and a merge or rebase being finished; without herdr it passes. `scripts\close-pane.ps1` and the `close-pane` skill check (nothing uncommitted, branch on main, main on zeus), close the pane and remove the worktree and branch. Measured for the dialog: cold build 15 min 47 s and 10.2 GB, a game-crate rebuild 16 s, a second worktree into a shared build folder 56 s. *Tested:* the hook's check against the real shared folder (three agents: refused; named paths: passed; my own folder: passed), by running the function with each index name, not by a real commit there. `close-pane.ps1 -Agent` closed the test agent and removed its worktree and branch. *Not tested:* a pane closing **itself** (the detached helper): this pane's own close is the first run. A real refused commit in a shared folder: the first plain commit by `impl-w1b`, `linux-build` or `impl-r10-5` shows it.
2. **The spawn script** (`notes\spawn-on-gaia.ps1`): `-InPane`, `-NewTab`, `-KickoffFile`, `-Handoff` (the only case that closes the caller and takes the screen), `-Cwd`, `-Worktree`, `-Branch`; no dirty-tree refusal; four lines added to every kickoff (folder and branch, tell file, push command, how to close). herdr is started with an exact command line (`scripts\herdr-lib.ps1`), so quotes in a kickoff are safe and the no-double-quotes paragraph is gone from PROCESS. *Tested for real, on the user's word:* `spawn-test` in a new tab with its own worktree, the kickoff from a file with double and single quotes; it answered with its folder, its branch and the quotes intact, and was closed and removed. *Dry run only:* `-InPane`, the default split, `-Handoff`, `-Machine`. The trust prompt did not appear in the test. The two bash scripts on Cronus got a comment and nothing else; untested.
3. **`scripts\tell.ps1 <agent> <text>`** appends to `<the clone's .git>\tell\<agent>.md` (every kickoff names it) and retries the prompt while herdr answers `agent_blocked`. *Tested:* delivered to `impl-w1b` and `linux-build`; `site-w1a` was in a dialog, seven tries were refused and the script gave up at its one-minute limit with the message in the file, then a background run kept trying (`-Resend`). Whether that run delivered is not known at the time of writing: its log is not kept.
4. **The map tool writes `<name>-small.png`** beside each picture (longer edge at most 800 px, block means; `minecart_gen::replay::write_png` and `shrink`, one new unit test) and prints its path after "read". Seen: seed 1's side view at 800 by 500 with the numbers and the scale readable. The yard's views are 640 by 360 already; their small copy is the same picture.
5. 6. 7. **Three grill rules**: a pane's round ends at the first thing the user must look at; a world-level change opens with one open question; the pane that can show the answer asks.
8. **`notes/PROCESS.md` is an index** (7.4 KB, it was 28.6 KB) with four branch files: `PROCESS-gaia.md`, `PROCESS-playtest.md`, `PROCESS-release.md`, `PROCESS-contrib.md`. Phase A, the history of each fix and the workarounds the scripts replaced are out; RETRO and DECISIONS keep them. CLAUDE.md, the contrib README, the STATUS rows and one Rust comment point at the new files; PROCESS lists where each old section name went, for the round files that still use them.
9. (a) **`scripts\push.ps1`**: fetch, rebase, the gate (`check.ps1 -Since`, which skips cargo when no Rust differs from what zeus has), both remotes, a report; `-Land` from a worktree. Used for this landing. *Not tested:* the plain form on main, a conflict, a failed push. (b) **The build line** ends with "38 commits past v0.5.0, game code changed: yes" or "release v0.5.0 exactly" (`build.rs`; game code is the crates, assets, manifest, lock and toolchain files, uncommitted changes included). Seen as a string inside the built exe; not seen in a real `game.log` (no window was opened), and "exactly" only by reading the code.

**Found on the way:** cargo kept a stale build of a file edited while its first build was still running (the gate failed with "cannot find function"; touching the file fixed it). Do not edit Rust during a cold build.

**Slips of this pane:** a scratch git repository was created in `C:\Program Files\Git\hooktest` by an empty variable, and a safety check stopped its removal: the user's to delete. A mistyped test created the worktree `minecart-t`; removed at once.

**Left open:** `linux-build` and `impl-r10-5` still sit in `X:\Games\minecart` beside `impl-w1b`; each was told (or will read) how to move and chooses its moment. `X:\Games\minecart-pr-2` has no pane and a branch that is not on main: the user's call.
## Retro of impl-w2 (2026-12-20), written by impl-w2; the user: "write all of them into RETRO.md and spawn env-retro-4... use multiple panes if it's more efficent and can we use opus?"

The round: W2's grill and first look (the hollows alone), three pages of pictures in one pane, handed to `impl-w2-b`. Wanted, most severe first. Two Opus panes take them: **`env-retro-4`** (scripts, the grill skill, the notes: items 1, 3 to 7, 8b, 8c) and **`env-retro-4-views`** (Rust: items 2 and 8a), since the Rust items need a build folder and touch code `impl-w2-b` is about to use.

1. **The gate's output can be trimmed without losing its exit code.** To keep `check.ps1`'s long output out of context the pane ran `check.ps1 | grep ... | tail && git commit` on two commits; `&&` then tests `tail`, not the gate. PROCESS forbids this for cargo ("a failing test shipped that way"). The pre-commit hook caught nothing only because nothing was wrong. Wanted: `scripts\check.ps1 -Quiet` (and the same on `push.ps1`): only the `check:` lines and the first failure, the real exit code; PROCESS names it as the way to run the gate from a pane.
2. **The headless view draws any field** (`env-retro-4-views`). `minecart_gen::replay::snapshot` and `snapshot_with` take a `Replay`, so a field with no track (the hollows) could not be drawn; the pane wrote a throwaway ray-marcher in `examples/hollows.rs` (`view`) whose pictures were smooth and dim. The user: *"it's hard to tell how connected they are from the pictures I'll go more off your word"*. Wanted: the snapshot takes any `mesh::Field` and an eye, with the game's faceted rock and lighting; `examples/hollows.rs` uses it and its own `view` goes. `impl-w2-b` needs it for tracks through hollows: tell it when it lands.
3. **A dialog about a shape offers only what is drawn.** The grill skill already says the pane that can show the answer asks; the pane still asked "how tall should caverns be?" with four heights it had not drawn, and the answer corrected the premise instead (one formula for every hollow). The four separate kinds had been built and tuned an hour before and were thrown away. Wanted, two lines in `.claude/skills/grill/SKILL.md`: a dialog about a shape or a size offers only options already drawn; for a generator, show the cheapest first sketch before tuning it, because the first reaction decides the model.
4. **A page says what the thing is for, beside the pictures.** The user had to ask "how connected are the caves?" and "can a track follow a cave?"; each cost a round trip and each was measured in minutes (51 systems, the largest 78 % of the air; a median run of 0 m). Wanted: one line in `notes/rounds/W.md`'s W2 plan (or the round file that replaces it, item 5): every page of a generator reports its purpose in numbers next to the pictures (connected, rideable, in reach, cost).
5. **The start-up reading is mostly sediment.** The kickoff's reading list cost about 60 k tokens. `notes/OPEN_QUESTIONS.md` is 300 lines of which about 30 concern the W rounds; `notes/rounds/W.md` is over 600 long lines, most of it W1's story, and holds a section ("W2, first look: the hollows alone") describing four kinds of hollow that no longer exist. Wanted: the sections of OPEN_QUESTIONS from before the W rounds moved to an archive file behind one pointer line; one file per round (`W1.md`, `W2.md`), `W.md` keeping the plan, the words and the table of supports; a superseded section says so at its heading. **`impl-w2-b` is writing in `W.md` now: tell it before the split (`scripts\tell.ps1`) and land it at a moment it names.**
6. **A finished pane no longer counts as sharing the checkout.** Every commit of this session printed "2 agents share this checkout (impl-w2, linux-build)"; STATUS says `linux-build` finished on 2026-12-19 in its own worktree (and RETRO env-retro-3, "Left open", says it still sat in `X:\Games\minecart`). Wanted: find out whether `linux-build` is still registered in herdr against this folder and, on the user's word, close it; `scripts\close-pane.ps1` takes the agent out of herdr's count as well as removing the worktree.
7. **A hand-off spawn says it landed before it closes the caller.** `spawn-on-gaia.ps1 -Handoff` closed the calling pane while the caller's own tool call was still running: exit 137, "may be half done", and the caller could not tell whether the kickoff arrived (it had printed "spawned impl-w2-b in w4:pT"; this pane then went on answering the user). Wanted: the script prints a last line once the kickoff is delivered, then closes the caller from a detached, delayed step; and it is checked whether the caller is closed at all.
8. **Smaller.** (a) (`env-retro-4-views`) `examples/hollows.rs --md` prints its tables as Markdown: every table in `W.md` was retyped by hand from the tool's lines. (b) `scripts\status-archive.ps1`: moves the oldest rows of STATUS to `STATUS-archive.md`; done by an ad hoc script this time to stay under the 8,000 bytes. (c) The pane's own habit, no fix owed: about fifteen Python patch scripts where PROCESS-gaia says to use the Edit tool.

What worked: the open question before any dialog (it settled open sky, the helix and "tame, a healthy mix" in one message); measuring before answering (the user's two questions were answered with a table each); the pre-commit hook remembering the tree it passed.

### What changed (env-retro-4, 2026-12-20)

Items 1, 3 to 7, 8b and 8c, built in the worktree `X:\Games\minecart-env-retro-4` (branch `env-retro-4`) and landed with `push.ps1 -Land`. Items 2 and 8a are `env-retro-4-views`'.

1. **`scripts\check.ps1 -Quiet`** and **`scripts\push.ps1 -Quiet`**: only the `check:`/`push:` lines; on a failure the first error, fmt diff or failing test (up to 40 lines) and the test summary; cargo's whole output in `target\check-last.log`; the exit code is the gate's own. The pre-commit hook runs it quietly, but only where that checkout's `check.ps1` knows `-Quiet` (a worktree on an older branch would otherwise refuse every commit); the hook was reinstalled after the landing. PROCESS names `-Quiet` as the way a pane runs the gate and forbids shortening it with a pipe. *Tested:* a harness loads the step functions and runs a passing and a failing fake step (exit 101 comes back, the excerpt shows the panic and the summary once); `push.ps1 -Land -DryRun -Quiet`; both scripts parse. *Not tested:* a real failing cargo run (this worktree has no build folder; a cold build is 16 min).
3. **Two grill rules** (`.claude/skills/grill/SKILL.md`): a dialog about a shape or a size offers only what is drawn; for a generator, the cheapest first sketch before any tuning.
4. **One line in `W.md`'s "W2: the world on paper"**: every page of a generator says what the thing is for in numbers beside the pictures (connected, rideable, in reach, cost).
5. **The split.** `notes/rounds/W.md` keeps the plan, the words, the decisions and the table of supports, with a "The round files" section naming where each moved section went; W1's story is `W1.md`, W2's `W2.md` (where `impl-w2-b` now writes; it named the moment and was told when it landed, e68e21d). The superseded "the hollows alone" section says so at its heading; "The reaches ... not decided yet" points at where they were decided. `OPEN_QUESTIONS.md` keeps only the W sections (47 lines, was 317); the rest is `OPEN_QUESTIONS-archive.md` behind one pointer line. STATUS's pointers follow.
6. **`linux-build` was still registered** in herdr against `X:\Games\minecart` (pane w4:pK, idle). Closed on the user's word with `close-pane.ps1 -Agent linux-build`; closing the pane is what takes it out of herdr's count, so the script needed no change. The third "agent" in that folder was `impl-w2` itself, nameless (item 7).
7. **The hand-off close.** Found: `impl-w2`'s pane (w4:pV) was never closed; herdr dropped its agent name, so it counted as an unnamed agent sharing the folder. The spawn script had closed the calling pane from inside the caller's own tool call. Now `-Handoff` prints "kickoff delivered to <name>", then starts a detached helper (`close-pane.ps1 -Finish -DelaySec 8`, the path that has closed panes reliably) that closes the pane after the call has ended, checks herdr no longer lists it, and logs the result to `.git\tell\closed.log`. *Tested:* the helper on a throwaway shell pane (closed, checked, logged); `-Handoff -DryRun`. *Not tested:* a real hand-off; the next one is the test: read `closed.log` after it.
8. (b) **`scripts\status-archive.ps1`**: moves the oldest pane rows (never row 0, never the newest 8) to the end of `STATUS-archive.md` under a dated heading, until STATUS is under 6,500 bytes, or `-Rows N`; `-DryRun`. The gate's STATUS message names it. *Tested:* dry runs and a real run, reverted. (c) No fix owed; this pane used three small Python patches too, where the Edit tool was the rule.

### What changed (env-retro-4-views, 2026-12-20)

Items 2 and 8a, built in the worktree `X:\Games\minecart-env-retro-4-views` and landed with `push.ps1 -Land`. Grilled first (DECISIONS 2026-12-20 "one headless camera for any field"; all four recommendations).

2. **`minecart_gen::camera`, the headless camera for any field.** `snapshot_field(field, cell, style, eye, forward, paint, size)` meshes every chunk within 260 m of the eye with the game's mesher and takes the picture; `Scene` (`add_mesh`, `add_paint`, `shoot`) is the same in parts, for a field with its own grid rotation or a chosen set of chunks. The look is the game's, approximated: the field's face colours (strata, dirt, occlusion), the game's ambient, a lamp at the eye shining like the headlight (all round; never nearer than 3 m, as the cart's lamp is to a wall), the game's fog (95 % at 180 m), a tone curve in place of Bevy's. Rock seen from behind stays red, nothing within 260 m magenta. Triangles are binned in 4 m cells and a ray walks the bins, so a picture of 1.8 million triangles is seconds, not minutes; rows run on every core. `replay::snapshot`/`snapshot_with`/`views` and `examples/map.rs` now draw through it (same files, sizes and `Paint`); `examples/hollows.rs`'s own ray-marcher (`view`) is gone and its inside views are the camera's, the rock in the game's colours (`DensityField::occlusion` split out of the chunk shader for it). *Tested:* three unit tests (a closed room lit all round with no hole and no back face; seen from inside the rock red, an empty scene magenta; the nearer face wins, paint shows from both sides); pictures of seed 1's hollows at "some" (four views, about 9 s each at 800 by 450) and of seed 4's track at 600 m, looked at. *Not done:* the wall lamps along a track are not drawn; the hollows' rock is meshed on an unrotated grid (the game turns its grid), so their facets line up more than the game's will.
8. (a) **`hollows --md`**: Markdown on stdout (a heading per setting, the air line, the kind table, "How connected", "Cost of the rock", the views as image links), the timings and files written on stderr; `--slopes --md` gives its table too.

## Note of impl-w2-e (2026-12-23): hand-offs

1. **The reading lists were the weight, not the hand-offs.** `yard-1` would have read 35,600 words before its first step and `mine-1` 38,500, most of it DECISIONS, the requirements, the plan and the findings. Now 8,700 and 9,700: the hand-off carries the few facts a wrong build would come from, names a short "Read now", and says at each step what to look up. The rule is in PROCESS, "A round". It is item 5 of impl-w2's retro again (60 k tokens at the start), one round later.
2. **A last reader who plays the new pane pays off, if told to run the numbers and not only read the text.** Two of them found twelve faults in hand-offs that had been checked twice before. Among them: plunges that would have thrown the cart off the rails when laid by the table, no test at all for the user's rule about speed, and a remedy for too much winding that would have given the same winding back. One also found why a wall of rock was drawn across the track on 21 December. It took them half an hour and 54 minutes at max effort, so start them while something else is still being written.

## Retro of impl-yard-2 (2026-12-24), written by impl-yard-2; the user: *"would love to do all 6"*

The round: supports that hand over, built 23:59 to 00:46 while the user slept, reviewed by `review-yard-2` (Fable) by 01:13, mended by 01:27, ridden at 08:24: *"they all look great"*, one note. Most severe first.

1. **The one fault the user found was in a picture the pane had looked at.** The ledge's rock buried the ties for metres at a time on three stations. `ledge-a-seat.png`, on the page made for the user, shows the ties vanishing. The pane read it and looked at the timber; the reviewer looked at the same folder; every test compared timber with timber, or rock with the cart. Nobody asked whether rock stands in the track. The lap's test asks it now. Wanted: the same check over every lap of the yard and the mines of `realism_tests` (rock over the underside of the ties or in the stringers), not one lap; the older half shelf on the yard's own lap is asked for at the same height and was never measured.
2. **A test nobody had seen fail.** "No timber through another" passed for any two timbers that crossed, and was reported to the reviewer as a check. The reviewer planted a fault and it stayed green. Wanted, one line in PROCESS, "A round", step 3: a new check counts once it has failed on a fault planted for it, or on the state before the fix.
3. **The gate takes a little over three minutes, and nearly all of it is one program** (185 of about 206 s in `minecart_gen`'s own tests; every other test program ends in 9 s or less). `no_hall_opens_over_recent_track` runs over a minute; `roam::nodes_and_links_come_from_the_seed_and_the_place_alone` ends last. Wanted: the few longest split by seed so that the cores share them, with the same seeds and the same asserts. How much it saves is not measured.
4. **Two rules pull against each other.** `plan.txt` changes in the same commit as `PLAN.md`; a site change goes live only on the user's word, and any push of `site/` puts it live. The pane had written the change before it read the second rule. Wanted: the question "is the round done?" also asks for the site's line, and PROCESS, "A round", step 6 says so.
5. **Pictures are read at full size.** 59 of 61 this session, where PROCESS-playtest says always the small copy; the session's context was summarized twice in 75 minutes. Wanted: `app/pictures.rs` writes the small copy alone unless asked for the large one.
6. **The night was over at 01:27.** The hand-off had one job and no second. Wanted, if the user likes it: a night hand-off names what may follow when the first job is done early (it costs the shared weekly limit).
7. The pane's own habit: twenty Python patch scripts where PROCESS-gaia says to use the Edit tool. Third retro that says so.

**What worked:** choices written down as the pane's and not the user's, so that the morning was one ride and one answer; a reviewer of another model that planted faults in place of reading only; the note's fix built eight minutes after the note, since the lap names its places on the screen.

**Opus and Fable**, which the user wanted to compare: Opus built every change on the list in a night's first hour; Fable's review found the weak tests and the doubled frame; neither saw the buried ties. One round is not a comparison of the two.

**What changed** (2026-12-24, impl-yard-2)

1. `crates/minecart_gen/tests/rock_in_the_track.rs`: every lap of the yard and 3 km of eight mines, on the rock as the mesh draws it (asked of the field it gave 364 places, nearly all false: the floor under gravel is cut to a plane by the mesh). Seen to fail on the state before the ledge's fix: nine places, all on the three ledges. It found fourteen places nobody knew of, three of them in the released game's mines; they are held in its list `KNOWN` and are the first work of `faults`.
2. PROCESS, "A round", step 3.
3. **The proposal was wrong: a split by seed would have saved nothing.** The longest test alone keeps the processor full (442 s of processor time in 56 s). Its work was made cheaper: `Roam::web` looked up some three billion cells in a hash map (now a flat table, its last serial step spread over the cores), and the link solver built every sample of a chain of track to learn its end (`Turtle::end`). Webs and links compared bit for bit with the old ones. `minecart_gen`'s own tests 185 s to 101 s; the new check adds 22 s. A push also ran every test again that the commit hook had just passed on the same tree; now it asks only for the formatting of the whole workspace, which the hook leaves out (`scripts/check.ps1`). `gen/mine/lines.rs` and `shapes.rs` still ask `Turtle::integrate(..).1` where `Turtle::end` would do; they are `impl-mine-1-b`'s.
4. PROCESS, "A round", step 5: the question whether a round is done asks for the site's line too.
5. `app/pictures.rs` writes the small copy alone; `MINECART_SHOTS_LARGE=1` writes both.
6. PROCESS, rule zero: a hand-off for a night names what may follow; the first list is `notes/rounds/two-days.md`.

## Retro of impl-mine-1-b (2026-12-24), built by `env-retro-5` on the user's yes

Most severe first. Two more items went to `impl-mine-2` (splitting `gen/mine/lines.rs`, a film command).

1. **The same mine on every machine was checked by hand.** GitHub ran the tests on Windows only; `the_same_mine_on_every_machine` was run on Linux from a command line, and an Apple processor was never compared. Wanted: jobs on Linux and macOS that run that test, and a check by clippy that the mine's code never calls the system's `sin`, `cos`, `atan` and the like.
2. **A wrong reason given from a small sample.** The pane told the user that choices get rarer with depth, from 18 places a depth. The deep sample had more shafts in it; depth had nothing to do with it. Wanted, one line in PROCESS, "A round": a comparison given to the user is split by what else differs between the samples.
3. **The full tests ran twice for one piece of work**, at the commit and again at landing when main had moved: 15 full runs, about 85 minutes, six of them (33 minutes) at landing. Wanted: on a worktree's own branch the commit hook runs fmt and clippy, and `push.ps1 -Land` runs everything; on main nothing changes, and nothing reaches main untested.
4. **`notes/DECISIONS.md` clashed twice** when two panes had each added to its end. Wanted: `merge=union` for that file.
5. **A rule nobody follows.** "Edit files with the Edit tool, not with throwaway patch scripts" (PROCESS-gaia): about 74 patch scripts and no Edit call in that session, and two retros before said the same. Wanted: the sentence deleted.

### What changed (env-retro-5, 2026-12-24)

Items 2, 4 and 5 are small and landed first, each by itself.

2. PROCESS, "A round", step 3: the line about comparisons.
4. `.gitattributes`: `notes/DECISIONS.md merge=union`. *Tested* in a throwaway clone: two branches that both add to the end, one rebased on the other, with short entries and with long ones that share a line. Without the rule both stop with a conflict; with it both entries are there, whole and one after the other. The blank line between the two entries is lost (it is on both sides), which changes nothing on the page.
5. The sentence is gone from PROCESS-gaia.
3. **The commit hook runs no tests on a worktree's own branch** (`scripts/check.ps1`: a linked worktree on a branch other than main, also in the middle of a rebase): fmt and clippy, remembered as `quick`, which never stands in for a run with the tests. `push.ps1 -Land` runs everything, as before. On main, and in a contributor's plain clone, the hook is as it was. **Found on the way:** the tests read the files on disk, not the commits, so with the light hook an uncommitted fix could have hidden a failing commit; `-Land` now refuses while a Rust, manifest or golden file is uncommitted and the commits change Rust too. *Tested* in a tiny throwaway repository with the real scripts, the real hook and two remotes of its own: a planted failing test is refused by the hook on main; on the worktree's branch it is committed, and `-Land` stops at it although the same tree has just passed the light hook, with neither remote nor main moved; the fix uncommitted on disk is refused; a real change on a moved main lands after one full run. *What it gives up:* the tests see the end of a branch, not each commit on the way.
1. **GitHub runs the new mine's tests on Linux and macOS** (`same-mine` in `ci.yml`, under two minutes each, beside the Windows job). The first run was green on all three: **an Apple processor (`aarch64-apple-darwin`) comes to the same marks to the last digit**, with nothing changed for it. With it, clippy refuses the system's `sin`, `cos`, `atan`, `exp`, `powf`, `hypot` and the like, and glam's turns that call them (`from_axis_angle`, `slerp`, ...), in everything under `gen/mine/` and in `gen/track/piece.rs`, `turtle.rs` and `speed.rs`; the message names `crate::maths`. The list is `crates/minecart_gen/clippy.toml`; it is off for the rest of the crate and for tests. *Tested:* five such calls planted in `mine/lines/road.rs` and in `turtle.rs` were each refused; the code as it stood had none outside its tests. *Not covered:* a file outside those that the mine comes to use; it needs the same line at its top.

**Seen while landing:** the first landing of item 1 ran the tests for 21 minutes (a cold build folder, with other panes at work) and was then refused, since a pane had landed a page of notes meanwhile; the second took six and a half. A landing after a main that moved by notes alone still runs everything, because the remembered pass is of the whole tree, notes included. Not changed: it was not asked for.
