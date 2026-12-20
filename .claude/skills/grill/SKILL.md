---
name: grill
description: Grill the user about a change before building it. Use for every change the user asks for in this project (a feel problem, a feature, a rework), unless they say to skip it. Interview in rounds of numbered questions with a recommended answer each, facts looked up by the agent first, decisions the user's, nothing built until the shared understanding is confirmed and written to notes/.
---

Adapted for minecart from Matt Pocock's `grilling` skill (github.com/mattpocock/skills, MIT; user's request 2026-12-15). The user wants to be grilled on every change before it is built.

## The interview

Interview the user until you reach a shared understanding. Map the change as a **design tree**: every decision branches into the decisions that hang off it.

Work the tree in **rounds**. The **frontier** is every decision whose prerequisites are already settled: the questions you can ask _now_ without guessing at answers you have not heard yet. Ask the whole frontier in one round, at most five questions: number each question and give your recommended answer. Then wait for the user's answers before the next round.

Format a round like so:

```
❓ **Q1** - **<question title>**: <question body, might be multiple paragraphs, including multiple choices>

➡️ <your recommended answer>

---

❓ **Q2** - **<question title>**: <question body>

➡️ <your recommended answer>
```

Word each question so "yes" accepts your recommended answer.

Each round the user answers reshapes the tree: settled decisions push the frontier outward and unblock questions that depended on them. Recompute the frontier and ask the next round. A question whose answer depends on another question still open in this round belongs to a _later_ round, not this one.

Finding _facts_ is your job, never the user's. The _decisions_ are the user's: put each to them and wait.

## Minecart rules

- **Ask through the question dialog** (the `AskUserQuestion` tool; user, 2026-12-15: "I like for the questions to come in the special Claude Code question window"). Put the evidence summary in the message before the call, then one call per round with the round's questions (the dialog takes up to four a call, two to four options each; the recommended option first, marked "(Recommended)"; the user can always type their own answer). Each question must stand on its own: name the thing it is about and the numbers in the question text, because the user may see only the dialog. Fall back to the written format above only when the tool is unavailable.
- **A world-level change opens with one open question** (RETRO impl-r10-5 item 6: seven option dialogs and a night's build went into rectangular halls; the user's real wish, continuous caves on a graph, came out the next morning in free talk). When the change reshapes the world, the track or the whole plan, ask in plain text first: what do you picture, and what would you give up for it? Hear the answer in the user's own words, then build the option dialogs on it.
- **The pane that can show the answer asks the question** (RETRO impl-r10-5 item 7: reach numbers were sent to the site pane's grill; the user: "I wonder if that's the wrong place to decide that?"). A choice the user makes by looking (a size, a reach, a feel, a look) is asked where they can see it: in the game, on the test yard, in a picture. A pane that cannot show it writes the question into the round file of the pane that can.
- **A dialog about a shape or a size offers only what is drawn** (RETRO impl-w2 item 3: "how tall should caverns be?" came with four heights nobody had drawn; the answer corrected the premise, one formula for every hollow, and an hour's tuning of four separate kinds was thrown away). Every option is a picture the user has already seen; an option you cannot draw is not ready to be asked.
- **For a generator, show the cheapest first sketch before tuning it**: the first reaction decides the model, so put a rough picture in front of the user before any time goes into its numbers.
- **A pane's round ends at the first thing the user must look at** (RETRO impl-r10-5 item 5: one kickoff held a grill, a tool, a world model, a planner, a carve, deletions and a golden refresh, and took four context summaries). Close the grill by cutting the plan there: this pane builds up to that first look, and each later look is its own pane's round, named in the round file.
- **Evidence first.** Before round 1 read the user's tester notes (`notes/playtest/<latest>/notes.md` and the screenshots it names), the matching SPEC section, `notes/DECISIONS.md` and `notes/OPEN_QUESTIONS.md`, and look the mechanism up in the code. Open the round with what you found, in a few lines, so every question stands on evidence and the user is not asked anything you could have looked up.
- **Facts come from the code, the notes and headless tests** (`cargo test`, examples, the bot). Never open a game window while the user is at the machine.
- **Earlier decisions are facts.** If a question would undo something in `notes/DECISIONS.md`, say so in the question and quote the user's words that decided it.
- **After a correction, re-ask one question, not a new batch** (RETRO impl-r9 item 7: 14 of 33 dialogs came back rejected, mostly batches of three or four questions resting on a premise the user then corrected). When an answer corrects a premise, the rest of that round is void: ask the single question the correction raises, hear it, then recompute the frontier.
- **A number in a question is measured, or says it is not** (RETRO review-r10 item 3: three dialogs carried a wrong number: gravel sizes read from a stale comment, 65 % gravel quoted where 48 % was built, a rule that would have removed nine helixes in ten). A number that describes what an option would do (a share, a count, a size, a time) comes from a headless run of *that option* made for this question (a test, an example, the bot, the replay tool), and the message before the dialog names the run. A number read from a comment, a note, memory or an earlier summary is not measured: run it, or write "(unmeasured)" beside it in the question. After a context summary every number is unmeasured until it has been run again.
- **Numbers belong in the question.** When the choice turns on a size, a time or a distance, give it (how far the cart drifts, how long the blend is), not an adjective.
- **Done when the frontier is empty**: every branch visited, every fact looked up, nothing silently assumed. Then write the shared understanding down before any code: the decisions into `notes/DECISIONS.md` (dated, with the user's words), what stays open into `notes/OPEN_QUESTIONS.md`, the plan into the round's `notes/rounds/R<n>.md`. Only then build.
- **Skipping.** "Just do it", "no grill" or "skip the questions" means build on the stated recommendations and say which assumptions were taken.
