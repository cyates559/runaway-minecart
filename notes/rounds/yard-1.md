# `yard-1`: plunges, lanes and switches on the test yard

The hand-off to `impl-yard-1`, written by `impl-w2-e` on 2026-12-23. The pane works in `X:\Games\minecart` on `main`; the user chose **Opus 5.6 at high effort** for it. The plan around it is `notes/PLAN.md`. **Nothing here has been built or ridden.** Facts about the code were read, not run; sizes marked "worked out" are sums.

**Three looks in one round, on purpose:** the user asked for one pane for this step. Stop after each ride for their verdict, then go on here while your context is whole. Once it has been summarized, the next ride goes to `impl-yard-1-b`, on the user's word.

## The job, in the user's words (2026-12-23)

> yes, start with the lanes and plunges on the test yard. lets also run tests on switches, I believe we can make them more generous. they have to be "flat" in the sense that they don't twist or bend/change grade, but I think they can have a (consistent) grade and even a bank. we want to find the maximum bank, and see if there should be a maximum grade.

**The lanes:**

> multiple track segments in parralel could have the timbered frames (a set) cover them all at once (instead of just one track at a time)... we can also have these sections have lots of crossover type choices with lots of obstacles.

*"easier or harder depending on the depth"*. Their obstacles are the game's own: *"we have our own obstacles"*, with *"more variation"*.

**The plunges:** *"I think we should allow the plunges to be as steep (if not steeper) than they are in the game today already"*, and of the 32, 45 and 60 degree ones they saw: *"All three heights of plunges are fine as well"*.

**And over all of it:** *"We are trying to make a fun game remember haha"*.

Work from these words. **The look of anything new is the user's to design**: ask, and draw what they say. No pane invents an obstacle or takes one from someone else's work (DECISIONS 2026-12-23).

## Read first

1. `CLAUDE.md`, `notes/PROCESS.md`, `notes/STATUS.md`, `notes/PROCESS-gaia.md`, `notes/PROCESS-playtest.md`.
2. `notes/PLAN.md`: the order, and what is *not* this round. With it `notes/rounds/W-requirements.md`, the rows "The yard" in `notes/rounds/plan-audit.md`, and the section `yard-1` of `notes/OPEN_QUESTIONS.md`.
3. `notes/rounds/yard-1-findings.md`: every fact below with file and line, and the sums. Look things up there before you search the code.
4. DECISIONS: all of 2026-12-23, and 2026-12-21 on turns, banking and the curves laps. How those laps were built and ridden: `notes/rounds/W2.md`, "the curves to feel".
5. The plunges they saw: `X:\Games\minecart\screenshots\w2e\index.html`, part 4 (films, not in git).

Paths here: `gen/` is `crates/minecart_gen/src/`, `app/` is `crates/minecart/src/plugins/`, `sim/` is `crates/minecart_sim/src/`.

## The grill, before any code

The first two in one dialog; the third in plain text.

- **What varies in the lanes' obstacles?** Recommended: which of the game's obstacles comes, in which lane, on which side, how close together, and whether one or two lanes are closed at once, never all three. New looks are their own round, which the user directs.
- **Which obstacle in which lane?** Recommended: a missing rail or a closed lane (its rails end at a buffer stop and begin again behind it) in any lane, beams and rock spurs in the outer lanes only: they hang from the tunnel wall, and the middle lane has none. A rockfall or a jump beside an open lane needs work first (second ride, below). If the user wants something in the middle, they say how it stands there.
- **Junctions.** The user has named two ideas: the double crossover, which is your lanes, and a level crossing with *"side channel routes"*, which nobody has drawn. Ask what the second looks like, whether there are more (junctions at wider angles are a pane's idea, not theirs), and take what can be ridden here into the third ride; the rest goes to `mine-4`.

**One question to ask after the third ride, not before:** on a tilted switch, should a cart whose rider does nothing roll down to the low side, or keep to the default way? Decided so far is that no lean means the default way, in a curve too (DECISIONS 2026-12-12 and 13). On a bank today's arithmetic gives the low side from about 7.5 degrees (below), so say in the question that the low side would change a decision. Build it so both can be ridden.

## Groundwork

**First, before the plunges, and landed at once** (`mine-1` needs the list too):

- **The yard's laps as a list, chosen by name with one start option.** Today each lap is a branch in `yard::lap()` with its own flag. A new lap becomes one entry; the old flags keep working.
- **Stations made of several pieces.** The planner's yard branch lays one piece today and returns before any switch or obstacle code (`gen/track/planner.rs:982`).

**After the first ride, before the lanes:**

- **A lap holds a switch with its ways, an obstacle, and a *closing piece*** that brings the track back to the lap's slope, heading and no bank from wherever it really is. It also makes every way equally long: laps, stations and captions are found by the distance ridden (`gen/yard.rs`, `lap_of`), and a change of lane is about 0.2 m longer than going straight on.
- **No more than two open choices at once.** That limit sits behind the point where the yard's branch returns; without it the open ends multiply. Hold an end back in `extend_all` itself (`planner.rs:956`): it loops until every live end has reached its goal, so a branch that lays nothing makes it run for ever.
- **The wall of rock drawn across an open track** (`--curves1`, seed 1, 2,362 m; `notes/OPEN_QUESTIONS.md`): the rock is open there and the drawn mesh is not. Tracks beside each other are where it would show again and spoil a verdict, so find it before the lanes.
- New laps get their own small test file, like `crates/minecart_gen/tests/curves_lap3.rs`. The yard's old test says there are no switches and no obstacles; leave it for the old lap.

## First ride: plunges

32, 45 and 60 degrees, each **after a slow, nearly level run-up**, so that you see it coming, with easy track after the foot. The 45 degree one also once straight from the usual speed, to compare.

As in the films (worked out for 350 m down, usual speed 19.2 m/s; 15 % of the weight left at the lip, 3 g on top of the weight at the foot):

| | Run-up | Speed at the lip | Lip / straight / foot | Falls | Speed at the foot |
|---|---|---|---|---|---|
| 32° | 110 m at 1.5° | 15.2 m/s | 17 / 25 / 9 m | 21 m | 23.2 m/s |
| 45° | 110 m at 1.5° | 15.2 m/s | 30 / 12 / 16 m | 28 m | 25.4 m/s |
| 60° | 160 m at 1.0° | 13.1 m/s | 48 / 6 / 29 m | 50 m | 30.2 m/s |
| 45°, no run-up | none | 19.2 m/s | 43 / 0 / 18 m | 27 m | 27.0 m/s |

- **The lips in this table belong to a new piece, whose bend eases off as the cart speeds up.** Lay all three with it; then they are as in the films. Today's `Grade` bends at one steady rate: from the table's 15.2 m/s it needs about 28 m to reach 32 degrees, and two in a row about 57 m to reach 45. **Laid as short as the table says it throws the cart off the rails** (worked out twice, not ridden). 60 cannot be done with it at all.
- **Keep them in solid rock**, on cribs. Trestle legs stand square to the track and would lean 45 degrees on a 45 degree plunge; that belongs to `yard-2`.
- **Look at:** the camera at the lip and the foot, and the cribs and ties, which have never been seen steeper than about 32 degrees.
- **Ask the user:** which stay, whether the run-up is right, whether steeper is wanted.

## Second ride: lanes

Three tracks 3 m apart under one timber set, with many places to change over. One stretch easy, as near the top; one hard, as deep down.

**First, bare:** two tracks, one change of lane, no timber, no obstacle. Nothing walled up, nothing drawn twice. If this fails, stop and tell the user.

- **The graph is a tree**: a segment has one parent, so lanes cannot run together again. A way round it that is *read in the code and not tried*: a segment marked `stub` is drawn and carved and never ridden, and it is walled up only if it ends dead. So the lanes beside you can be such segments with open ends. After a change of lane the cart rides its own copy of the next lane, which must not be drawn, carved or timbered a second time: that needs a new mark on the segment, "ridden, not drawn". Each obstacle then stands twice: on the drawn lane to be seen, and on the ridden copy to be hit (the cart tests only the hazards of the segment it is on, `sim/lib.rs:568`). Do not build the general net here; that is `mine-4`.
- **The lane you leave must stay open.** Today the way not taken is cut to 120 m and closed with rock.
- **One owner draws one wide set over all three.** Today no set stands within 5 m of a sibling track, and past the switch's first piece the game no longer knows the neighbour, so single sets would stand through each other.
- **A double crossover has a crossing in its middle**: rails crossing level, which the game does not draw yet.

Sizes to start from (worked out): posts about 4.8 m either side of the middle lane and a beam of about 10 m, under the user's limit of 12 m for one timber. A change of lane is 24 to 34 m long for a firm lean at 15 to 21 m/s, and 31 to 43 m for an easy one of about 2 seconds.

**How far apart the obstacles stand.** By the game's own rule (time to react, plus time to come down and lift the other wheels) two dodges in the *same* lane need about 72 m near the top (100 m down), 60 at 350 m and 52 at 1,000 m. With a change of lane between them count on 80 to 90 m. End an obstacle 40 m before a crossover's point, as the game does: a cart on two wheels counts as a full lean there and picks the lane by itself. On a yard lap nothing checks any of this.

**Which of the game's obstacles work beside an open lane** (read in the code and worked out):

| Obstacle | In a lane |
|---|---|
| One rail missing | Any lane, as it is |
| Buffer stop | Drawn only where a track ends (`app/hazard_dress.rs`, `ending`): the lane is cut in two there |
| Beam, rock spur | Outer lanes, on the wall's side |
| Rockfall | Needs work: it is rock 4 m to either side of its track, and the neighbour's open tunnel cuts it away (`gen/density.rs`, `plugged`). In the middle lane nothing is left to see, and the cart still crashes there |
| Full gap | Needs work: it is a jump, which lifts its lane 2 to 8 m above the others, and its pit undermines the next one |

**Rules that hold here:** there is always a way through, and you see it in time to lean (told to the user, who did not object). An obstacle never forces a lean against a turn (DECISIONS, the user, more than once).

- **Ask the user:** how close together the things in the way may come, near the top and deep down; whether three lanes is right; what they would like to see in the way. That last answer starts the `obstacles` round.

## Third ride: switches

The same switch on growing banks, then on growing grades, then both. The caption names the numbers, as on the curves laps. Usual speed about 20 m/s (slope 6.5 degrees; the yard's own 3 degrees gives only 12.6).

**What keeps a switch flat today** is not the cart. It is the piece (`Piece::Fork` has its bank written as 0), the planner's gate (no bank at the point) and the turtle, which turns about the world's vertical: two tracks laid on a 20 degree bank would lie 0.57 m apart in height where their ties part. A steady grade is not forbidden at all.

**To build:** a way out of a switch that turns inside its own tilted plane (a change in `gen/track/turtle.rs`, not only in `piece.rs`); a stretch before it that rolls into the bank and holds it; a roll-out on each way; the switch stand tilted with the track.

**What the sums say to expect:**

| Bank, on straight track | What happens |
|---|---|
| 7.5° | With no lean the cart takes the way on the low side, if there is one. A curve to the high side is not taken |
| 12 to 28° | Somewhere here the wrong-way tilt on the high side gets to be too much (12 was fine at 20 m/s, 28 *"just a tiny bit too intense"*) |
| 15° | Easy mode lifts wheels with no lean |
| 39° | Physical mode lifts, then tips, with no lean |
| 44° | A full lean no longer reaches the high side |

So a switch with one way to each side is probably limited near 20 degrees, and one whose curve goes to the *low* side may go to 30 or 40. In a banked turn what counts is the pull past the bank, so it may go further still.

- **A grade does not trouble the choice; it makes the cart faster.** Lay the curve from the speed at the point: a 71 m curve would pull 40 to 50 degrees at the foot of 25 m of 30 degree track.
- **After a tilted switch the two ways differ in slope** (20 degrees of bank on 6.5 of slope: 1.7 and 11 degrees after 20 m). Hence the closing piece.
- **A bank over 12 degrees or a slope over 8 puts the track on timber**, and two sets of cribs then stand through each other at the switch. Tell the user before the ride; the wide frame that mends it is `yard-2`'s.
- **A ladder to start from**, 18 stations: flat (2); curve to the low side at 10, 20, 30, 40 degrees; to the high side at 10, 20, 30; one way to each side at 10, 20, 30; two in a banked turn; grades of 10, 20, 30 with no bank; 20 of both. Ride it in **both modes**: Physical has ridden none of the curves laps.
- **Ask the user:** the most bank for each of the three kinds, whether a grade needs a limit, the question about doing nothing, and whether a choice should lock earlier or later than it does (they set that aside on 2026-12-16: *"I'll probably want to adjust it slightly"*).

## Done when

The user has ridden all three and said: which plunges stay; how close together the things in the way may come in the lanes, near the top and deep down; the most bank of a switch, by kind; whether there is a most grade. Write the answers to DECISIONS and the numbers to `W-requirements.md` (22, 30, 32, 34). `mine-1` takes them over as its settings.

Keep the website's two lists true in the same commit as the change (CLAUDE.md). A push that touches `site/` goes live at once: read "The website" in `notes/PROCESS-release.md` first.

## Not this round

- A plunge or lanes over a hollow, plumb legs, the wide frame at a switch: `yard-2`.
- New obstacles: `obstacles`. Real merges and the net: `mine-4`. Anything of the mine itself: `mine-1` to `mine-3`.

## Beside you

`mine-1` may be at work in its own folder. It owns new files only and needs the list of laps from your groundwork: land that first and tell it (`scripts\tell.ps1`). You own `gen/yard.rs`, `gen/track/piece.rs`, `turtle.rs`, `planner.rs`, `graph.rs`, `gen/density.rs`, and the app's `track.rs`, `frames.rs`, `ballast.rs`, `terrain.rs`, `hazard_dress.rs`, `hud.rs`. `main.rs` takes the start option, in one small landing.

If your context runs low, hand over right after a ride the user has judged, not in the middle of one (PROCESS, "Handoff").
