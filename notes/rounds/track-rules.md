# `track-rules`: the generator should not be able to make these mistakes

**Where it stands (2026-12-30, 17:10):** built and counted; the user said *"yes, add the track rules"* (DECISIONS on main). **Not landed yet.** The pane `track-rules` had its memory summarized, so by the orchestrator's word it hands the landing to a fresh pane: "Hand-off: the landing", next. Everything is committed on the branch `track-rules`; the branch is not pushed.

## Hand-off: the landing

**Read now:** this section, then "What was found and built" at the end of this file. PROCESS for how a landing goes.

**The job, in the orchestrator's words (17:06):** *"LAND IT (rebase on today's main, which has the TNT carts, the resolution setting and the wgpu fork; marks; full gate; SPEC if it needs it)."* No change to features.txt. Change nothing about the wait for now. `wall-and-floor` is paused, its conflicts are later. Report to the orchestrator when it is on main.

1. **Rebase** on `zeus/main`. The branch began at 87e20d8f and already has the TNT carts. At 17:07 main (3de3bfd6) had changed no file that this branch changes.
2. **Marks.** `tests/mine.rs` (`the_same_mine_on_every_machine`) was green here on Windows without a change. The two ignored tests of `tests/same_rock.rs` print the marks of the 13 places to compare by hand: **not run by me, on any machine.** The rock differs from main's wherever track was unheld, and the lines in about 1 place of 12, so other marks than main's are expected there: make them anew and say so. What has to agree is this code with itself on two machines. Linux was not tried. The MacBook has been given back; ask the orchestrator before using it.
3. **Full gate.** Ran once, before the last commit: 530 green, 2 red. Both tests were mended and run again by themselves, green. The whole gate has **not** run since, and not on today's main. About 16 minutes.
4. **SPEC.** Not changed. I looked for a passage on these rules by a few words only (spiral, frame, way in, first place) and saw none that is wrong now; read what it says of the new mine before you leave it.
5. **Land** with `.\scripts\push.ps1 -Land`.

**Keep the folder `X:\Games\minecart-track-rules`** until the orchestrator says otherwise: the user's ride file runs `target/ride/rules/minecart.exe`, and the pictures (`screenshots/track-rules/`) and all counts (`target/u-*.txt`, `target/wayin-last.txt`) are only there.

### The longer wait before a ride, and what would shorten it

On the MacBook the user's mine is ready after 34.2 s, 14.9 s before (one ride; `mac-perf.md`). Nothing came late. The first place's rock took 16.5 s, was 5.2; the second's 9.5, was 4.1. The other mine there waits as long as before.

**The likely cause, not checked in that mine:** a place with unheld track is now dug again up to 8 times (`Rock::new`), where it used to stop at the third without gain, and each time is work on the whole place.

**What could shorten it. Ideas only, none tried or measured:**

- **Dig again only round the track that is unheld.** The other rock stays as it is, so most of each further time is saved, and nothing is given up. The most work to build; the places must stay the same on every machine.
- **Larger steps** (`bank::MORE`): fewer times until the rock is near enough. Costs rock nearer to the rails than it needed to be.
- **Stop earlier where little is left**, say under 10 m. The simplest, but it brings back some track held by nothing, which the user did not want.

First count how many times the first two places of the user's mine are dug, and what each time gains.

## The user's words (2026-12-30)

- *"the algorithm/formula that we use to generate the tracks/world should not be capable of these mistakes"*
- *"the stricter rules should apply to the track, so that track can't be so close together that it causes that spiral, right?  Then do we really need 2?"* ("2" was a final check that redoes a place; answered: not a redo in play, a test over many mines; a redo only if that test still finds some.)
- *"what actually caused the first room to have no door available?  I wonder if the track formula can create track that goes above the starting point (infinitely?)?  I think I noticed this in one of my last runs"*
- *"yes, start that pane and pause the walls"*

## The two faults (both on main, neither from `wall-and-floor`)

- **Mine seed 261 has no way in:** `mine/start.rs` `led_in` finds no line in the first place from a door above, so `way_in` is `None` and a ride would wait for ever. `every_mine_has_a_way_in` looks at seeds 1 to 60 only.
- **Mine seed 87, place 0,1,1:** a spiral that lies over itself, 64 m held by nothing. More unheld track is at switches over other tracks.

## The job, in this order

1. **Say what causes 261**, by running it (not by reading): no door above the first place, a door dropped in a clash, or no line that fits from it. `cargo run --release -p minecart_gen --example mine -- --seed 261 --n 1 --layers 1:2` separates the last from the first two; add temporary prints in `places.rs` for the rest. Count how many of many mines (a thousand or more) have no way in.
2. **Say whether track can be above the start** and whether the user could have seen it: which track it is, in a picture if you can.
3. **Count what is unheld** over many mines on main, split by cause (track over itself, switches, other). Then try rules on how track is laid, so that track over track leaves room for a support, and count again. Say what each rule costs: mines that change, switches and choices lost, digging time.
4. **A way in that cannot fail**, if possible without changing the mines that work today.

## Ends in

A short account to the orchestrator in plain words, with the numbers before and after, a picture of the spiral's spot before and after, and, if the rules hold, a file to double-click (`ride-endless-rules.cmd` in your folder, its own copy of the game). **Nothing lands without the user's yes**: the rules change what a seed digs, and the marks with it.

## Has to stay true

`rounds/W-requirements.md` (the track keeps falling; always held up; fair at any speed). The same mine from one seed on every machine. Generation free of Bevy. Only 0BSD code.

## Whose files

Your branch `track-rules`: `mine/places.rs`, `mine/start.rs`, `mine/clear.rs`, `mine/lines*`. `wall-and-floor` is paused and also changes `mine/lines*` (its branch is not yours to merge); `tnt-cart` waits for a ride with changes in `mine/in_way.rs` and `track/sheet.rs`: tell me before touching those.

## Read now

This file; `notes/rounds/W-requirements.md`; the top of `notes/rounds/mine-5.md`. Code: `crates/minecart_gen/src/mine/start.rs`, `places.rs` around the doors (about 400 to 545), `clear.rs`. In `X:\Games\minecart-wall-and-floor\notes\rounds\wall-and-floor.md`, "What stays" (read only) has how unheld track was counted.

## If it cannot be done

Say which mistake stays possible and why, and what a redo in play would cost instead.

## What was found and built (2026-12-30)

### No way in

- **Mine 261 has three doors above its first place; no line fits from any of them.** The place is tall and narrow and its one way out lies 69 to 80 m under the ways in, so a line has to wind 570 to 980 m inside it. Of the ways drawn at random none stayed inside the walls, in 48 rounds.
- **How often:** 1 of the 3,000 mines 1 to 3000 (261 alone). The same can hit a place later in a ride: the cart would ride into rock.
- **Two mends.** (1) After the 48 rounds, up to 200 more in which lines wind down a ring as in a shaft (`WOUND`, `lines.rs`). Only a place that found nothing until then gets there, so no other mine changes. 261 has all three doors on track after 169 rounds, 15 s on one thread. (2) If a first place has no way in all the same, the ride begins in the next place beside it (`start::after`, `endless.rs`): there is no mine left that waits for ever.
- **Counted after:** 3,000 of 3,000 mines have a way in; of 4,175 ways into 1,313 places of mines 3001 on, at every depth to layer 22, none is without a line.

### Track above the start

- **Yes, in about 1 mine of 4** (691 of 3,000), and never without end: all track falls, so none is higher than the highest door into its place, and the mine has a top.
- It is track of the first place itself, from its other ways in. At most 37 m higher than the start, and never nearer than 79 m seen from above, so not over one's head but across the cave. The places after it hardly ever reach the start's height: 3 m over it at the most (999 mines).
- Those lines come from places that are never dug, and no cart comes down them. Whether the user saw one is likely and not proven: no picture was made of it.

### Track held by nothing

Counted over 200 places (four each of mines 1 to 50, at layers 1, 2, 4 and 8), jumps' gaps left out. "Over itself" and so on go by the first of these that fits.

| | Before | Now |
|---|---|---|
| Track | 609 km | 612 km |
| Held by nothing | 1,238 m (0.20 %) | 296 m (0.05 %) |
| Places with any | 53 | 19 |
| over itself | 380 m | 82 m |
| at a switch | 336 m | 90 m |
| across another track | 210 m | 70 m |
| along another track | 58 m | 20 m |
| no track under it | 254 m | 34 m |

(Counted again on the last code: the same. On 32 places of mines 51 to 58, which nobody had looked at while the rules were made: 162 m before, 42 m now.)

**Two causes, two rules:**

1. **Laps of a banked spiral that lie too close.** The old rule asked for 5.5 m of height between two tracks and knew nothing of the bank. In mine 87 two laps 6.6 m over one another lean over 50 degrees: 3.7 m apart as they lean, and a cart needs 3.3 m. The timber of the upper lap stood in the lower one's way. Now a line that runs along over itself has to leave room for a whole frame, legs and cap (`laps_fit` in `lines/lay.rs`, `has_room` in `supports/astride.rs`, the measures of the frame that is built).
2. **The digging gave up too early.** Where nothing holds a track, the rock comes nearer to the rails each time the place is dug again; after a third time without gain it stopped, though a later one helps. `wall-and-floor` found that for its big caves. Now it goes on until all is held or 8 times are done, and there are three more steps (`bank::MORE`). **For whoever joins the two branches:** `MORE_HUG` and `enough` there are the same mend.

**What it costs:**

- **17 of the 200 places have other lines** (1 in 12); the other places' lines are the same in every digit. The rock differs wherever something was unheld.
- **No choice is lost:** 1,354 ways out of switches, 1,341 before (4 places have fewer, 7 more).
- **Digging takes about a quarter longer on the average:** 16.0 s a place before, 20.1 s now (32 places, both codes at once on Gaia, five places at a time each). It falls on the places with unheld track. On the MacBook 15.5 s a place, 11.1 before, and nothing late in 9 rides (`mac-perf.md`). A place that needs the ring takes longest: 15 s and more for its lines alone, on one thread.
- The 13 marks were not run; `the_same_mine_on_every_machine` is green on Windows.

**Tried and dropped:** the same question asked over every other track too. 236 m to 204 m in the 36 worst places, for 4 choices and more changed mines.

**What stays possible:** some 10 to 25 m of unheld track in about 1 place of 10. Mostly a line high over two to four other tracks, or over a floor 19 to 25 m down with a track beside it: some frames stand there, not all. A line is laid before the rock is there, so no rule on lines can know. A redo in play would be: dig the place, and if track is left unheld, leave out the switch line it is on and dig once more, 10 to 20 s more for 1 place in 10. It could not help where the track is a place's own way through. Better timber for those spots would reach both.

### Tests and tools

- `tests/track_rules.rs` (all three fail on the old code, the second by waiting for ever): mine 261's line; a ride that begins in the next place; no unheld track in three places (87: 64 m before, 39: 100 m, 33: 24 m).
- `examples/unheld.rs` (metres by cause; `--places 87:0,1,1`), `examples/way_in.rs`, `examples/stuck.rs`.
- `tests/ahead.rs` took a dead end choice that is laid ahead for a hole in the track. It had been lucky: the old code fails the same way in 14 of 30 mines (`many_mines_have_no_end`, 2 km each). Now it passes over them, and whoever comes to an end of the track still fails it. 29 of the 30 are green; in mine 21 a door of place (1,5,3) has no line with that test's few tries, and has one with the game's settings (61 rounds, 16 s).
- `tests/passages.rs`: in the named cave one post stands 0.3 m off its wall now; written down as known, as in three other places.
- Ridden hidden with the bot: mines 261 (ready after 18 s) and 87 (23 s), about 52 s each, 740 to 850 m, no wreck.

### Files outside the brief's list

`mine/rock.rs`, `rock/bank.rs`, `rock/dig.rs`, `mine/endless.rs`, `supports/astride.rs`. `wall-and-floor` changes the first two and `lines/apart.rs` on its paused branch.
