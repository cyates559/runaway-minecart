# `yard-2`: supports that hand over

The hand-off to `impl-yard-2`, written by `impl-yard-1-b` on 2026-12-23, late. You work in `X:\Games\minecart` on `main`; the user chose **Opus 5.6 at high effort**. Nothing of this round is built.

**Read now, and no more than this:** `notes/PROCESS.md`, Phase and Next step in `notes/STATUS.md`, `notes/PROCESS-gaia.md`, this page, and the section `yard-2` of `notes/PLAN.md` and of `notes/OPEN_QUESTIONS.md`. Then `notes/rounds/yard-2-findings.md`, section by section as you reach its subject. The long files (DECISIONS, W-requirements, PLAN) are for looking things up.

## This round runs through a night

The user's words when they said go (2026-12-23, about midnight): *"Opus 5.6 high effort.  Have Fable review it on medium effort when done in another pane. I'll review in the morning I'm going to sleep."*

How the pane that wrote this reads it (not asked back, they were going to bed):

- **Nobody answers a question before the morning, and an open dialog stops you for the night.** So no `AskUserQuestion` until they are back. Look the facts up as for a grill, settle each open choice with the answer you would have recommended, and write it down as **yours, not theirs** in this file, under "Chosen for the user". They get those choices in the morning as the grill's questions.
- **The look of anything new stays the user's.** For each change of support draw two or three ways, to scale and from near, on one page (`screenshots/yard-2/`, not in git). Build the one you recommend, so that there is something to ride, and build it so that another can take its place without tearing up the rest. Take nothing from someone else's work.
- **A smaller thing that is finished is worth more than all of it half done.** If the night is short, stop after a step of "The work" and have that reviewed.
- **When it is done, before the user is back: the review**, see the end of this page. They named the model and effort for it, so it needs no other word.
- **Do not start any other pane**, no `mine-2`, no next round. Do not cut a release or change the website.
- Leave the build finished (`cargo build`), everything pushed, and a morning message: what to start from the Start Menu, what they see, which looks to pick (open the page in their browser only when they are back), what the review found and what you did about it.
- The PC's sleep and hibernate timers were **already off** when this was written, and `impl-yard-1-b` did not turn them off: leave them as they are, and mention it to the user in the morning.
- Another agent sits in this folder too (herdr pane `w9:p1`), so commit with your files named by path.

`impl-mine-1-b` works beside you in `X:\Games\minecart-impl-mine-1` (its own new files, one entry in `LAPS`). All panes share one weekly limit: land finished steps early.

## The job, in the user's words

> the supports (wall supports, bridges, trestles) should all be able to transition to/from one another to create a more natural feel of just grabbing onto whatever is available

What makes a bad one: *"it makes the tracks feel more segmented and makes the player a bit too aware of the track 'pieces'"*. A good transition does not announce itself. Timber that visibly rests on nothing, or two timbers in one place, is a fault to this user every time: on the level crossing they saw it at once (*"they clip.. we should come up with another idea"*).

The user also wants to see **how well Opus handles supports compared with Fable**, which built most of those in the game. Put new timber beside old in the pictures and in the lap.

Say "transitions between supports", never "joins": the user took that word for merging tracks. Explain bents, cribs, stringers and girts in plain words before you use them with the user.

## What `yard-1` changed since the findings were written

The findings were read before `yard-1`: **their line numbers and some sizes are old.** What is new on main:

- **Laps are a list** (`LAPS` in `gen/yard.rs`), one file a lap under `gen/yard/` (`plunges.rs`, `lanes.rs`, `switches.rs`, `crossings.rs`). A lap has marks with captions; a restart begins at the mark you had come to. The lap is chosen once per process, so each lap's tests need a test file of their own (`crates/*/tests/<lap>_lap.rs`). Start Menu entries: `scripts/install-shortcut.ps1`.
- **Lanes stand 2.7 m apart** (the findings say 3), three at most, under one wide set with a double beam (`WideSets` in `gen/track/graph.rs`, drawn in `app/frames.rs`).
- **Switches may be banked up to 25 degrees and lie on slopes up to 30**, in one plane until the ties have parted (`gen/yard/switches.rs`). A bank over 12 or a slope over 8 degrees stands on timber, and there **the two ways' cribs stand through each other**: the user has been told that this round mends it. Ride `--lap switches` for the places.
- **Level crossings** at 35 to 125 degrees, all on the gravel bed so far (`gen/yard/crossings.rs`).
- **Plunges** of 32, 45 and 60 degrees are ridden and stay, all in rock on cribs.

Paths: `gen/` is `crates/minecart_gen/src/`, `app/` is `crates/minecart/src/plugins/`.

## The work, in this order

1. **Legs that stand plumb on a slope** (findings, section 4). The user asked for plumb posts long ago, so this needs no question. Then a plunge over a hollow. Whether tunnel sets on a steep drift stand plumb or square to the track is the user's to pick: draw both.
2. **One frame under both tracks of a switch** until they part, on the banks and slopes above, and under three lanes over a hollow.
3. **The transitions.** `mine-2` has not counted which come up, so take the findings' order (section 5, "The order inside the transitions"): bracket to trestle, ledge or half shelf to bracket, trestle to braced bridge, trestle or bracket to beam bridge, timbered drift to any of them. The user asked for all of them; how far down the list to go is a question for the morning.
4. **A lap:** each change by itself, then several in one long hollow, one in a bend and one on a bank. **Do a plain version of the long hollow early:** the round's greatest risk is that supports change so often that the track looks patched.

**A test for each kind of timber that came from `yard-1` and paid for itself:** no timber in another, none in a cart's way, none that ends in the air (`a_level_crossing_is_drawn_once` in `app/track.rs` shows the pattern). A picture from the seat and one from near, looked at by you, before you call a thing done: you cannot open the game at night without the user's word for a window on their desktop.

**Done when** the user says which transitions stay, no timber stands in a cart's way and none ends in the air.

## The review, when your work is done

1. Gate green, committed and pushed; "As built" written in this file, with what you chose for the user and what you know is weak. Do not put your verdict on the work into the reviewer's kickoff.
2. Start it: `.\notes\spawn-on-gaia.ps1 review-yard-2 -KickoffFile <file> -Model claude-fable-5-2 -Effort medium`. It gets a worktree of its own; its first build there takes about 16 minutes and 10 GB, so it builds only if it needs to.
3. Its job: read the round's commits against this page and the user's words; look at the drawings; look for timber through timber, timber on nothing, timber in a cart's way, and for tests that would pass anyway. It changes no code. It writes `notes/rounds/yard-2-review.md`, lands it, and tells you with `scripts\tell.ps1 impl-yard-2`. Tell it that the user is asleep.
4. Mend what you agree with, say in the review file what you did not mend and why, run the gate, push, build. One round of review, not a loop.
5. Leave both panes open for the user.
