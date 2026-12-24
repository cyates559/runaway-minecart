# Review of `faults`: the fault hunt

By `review-faults` (Opus 5.6, high effort), 2026-12-24. The user has seen none of this. Reviewed: the hunt's commits on main from 4455653 to 524575c, mine-1's left out, against the section "faults" of `two-days.md` and the user's words there. No code was changed. Line numbers are those of 524575c.

## In short

The hunt does what it was asked for: the kinds it counts are real faults, nearly every fault I planted turned a test red, and the rails did not move.

Four things to act on:

1. **The mend of banked bends changed how they look**, and the round file does not say so. Single tall trestle frames now stand among the low blocking, and the rock beside the low rail stands up in slabs. That is the user's to judge.
2. **"Timber through rock" was set aside too broadly.** Most of it is blocking bedded in the floor, but in tunnels the long timbers between the sets run through spurs of rock at head height, seen from 4 m. That is what the user complained about, word for word.
3. **Some checks are thinner than they look.** The mine test stays red without any timber to look at only because three known faults are still listed.
4. **A chunk of track takes longer to build**, on the main thread: about a quarter more in all, the worst ones about twice as long.

## How I checked

- **Rails:** every sample, piece and hazard of 68 mines (6,000 m each) and all 14 laps, hashed before and after; then the ends of 3,174 segments in 26 mines at full precision.
- **Timber:** every listed timber before (4455653^) and now, compared, and the places that differ shot from the same spot in both.
- **Planted faults:** 17, one at a time, each taken back. Eight ran against the app's whole test suite, one against the hunt's own tests, two against the `minecart_gen` test they belong to, and six in short hunts (mine 1, twists, yard).
- **Rides by pictures:** mines 301 and 777 (600 to 2,200 m, every 10 m), stretches of curves2, twists and transitions, side views, and hunts with rock in ten mines to 3,000 m. I looked at a part of the contact sheets, not at every picture.
- **Speed:** the time to build a chunk of track and to mesh a chunk of rock. Other panes were working on the machine, so read the times as rough.

## Findings, heaviest first

### 1. Banked bends: lone trestle frames, and slabs of rock beside the low rail

`crates/minecart_gen/src/density.rs:1541` (`envelope_sd`), `crates/minecart/src/plugins/ballast.rs:801` and `:868` (`crib_too_tall`); commit 987b4b2.

The space kept clear now leans with the rails and digs the floor away under the low side. Two things follow.

**Lone frames.** Where the floor went down, a crib (the stack of blocks) passes its limit of 1.5 m and a full trestle frame takes its place, one at a time in a row of cribs. Its 2.7 m cap sticks out beside the track. Frames under a single track on a bank of 6 degrees or more that were not there before:

| Where | New frames |
|---|---|
| twists | 17 |
| curves1 | 14 |
| mine 1 | 11 |
| curves2 | 9 |
| mine 23 | 4 |
| mines 301 and 302 | 3 each |
| mine 777, lap mine1 | 2 each |
| mine 42 | 1 |

Places to look at: twists at 764 to 772 m, curves2 at 648 m.

The limit of 1.5 m is written down (DECISIONS, line 701), so the code follows its rule. But the user has said of short bents at joints: *"I'm seeing a lot of those, it makes the tracks feel more segmented and makes the player a bit too aware of the track 'pieces'"* (DECISIONS, line 711), and the decision for steep banks says "Cribs and knee-high bents" (line 622).

**Slabs.** The dug edge is stepped by the rock's grid. Where the floor used to be smooth, upright blades and teeth of rock now stand next to the low rail: mine 777 at 1,170 to 1,250 m (clearest at 1,200 and 1,230), twists at 764 to 788 m, curves2 at 144 m. They do not touch the ties, so no check sees them.

The page for the user says of these bends that "the low side stands clear, with its blocking showing". It mentions neither the frames nor the slabs. I would add a before and after of twists at 768 m and mine 777 at 1,200 m, and ask.

### 2. Timbers do run through rock where a rider sees it

`crates/minecart/src/plugins/faults.rs:707` (`through_rock`), left out of `GATE` at `:1013`; round file, "Timber through rock".

The round file says these are crib timbers and low caps "bedded in the ground", from looking at three seeds. That holds for most. In ten mines to 3,000 m I count 16 to 70 a mine, and among them are two kinds that are not bedded in anything:

- **The long timbers between a tunnel's sets** (girts) go into a spur of the wall and come out again, 0.4 to 1.1 m of rock: 21 places in eight of the ten mines, none in mines 1 and 777. All are seen from 3 to 4 m. Mine 301 alone has seven (1,405, 1,451, 1,497, 1,597, 2,153, 2,482 and 2,501 m), mine 302 six; the longest is mine 4 at 239 m. I looked at 1,405, 1,451 and 1,597 m: a block of rock hangs over the timber in plain view.
- **Braces of a trestle** through a block of rock: mine 777 at 747 m (1.3 m of rock). Mine 301 at 2,093 m and mine 302 at 2,177 m are listed at 1.8 and 1.5 m; I did not look at those two.

These are the user's words of 24 December: *"Timbers/rails Clipping through dirt/rock"*. Sorted by part, the girts could join the gate while the bedded blocks stay out: they are the listed timbers of part `frames`.

### 3. The mine test hardly notices an empty hunt

`faults.rs:1025` (`KNOWN`), `:1034` (`tally`).

I made the hunt see no timber at all. The tests went red only where `KNOWN` expects something: the lap transitions, the play-test seed, mine 4 and mine 11. The other 13 laps and 8 mines passed. When the last known fault is mended, both tests pass with nothing to look at. A lower limit on the number of timbers per lap and mine would close this.

`KNOWN` also holds only counts. A place mended and a new one of the same kind on the same lap cancel out, and nobody is told. This matters most for the 19 on transitions.

### 4. Checks that miss a part of their own kind

- **A post that ends above the ground counts as standing if its own brace is near.** `faults.rs:419` (`held` in `posts`): any timber within 0.25 m of the foot will do, the frame's own brace included. With every bent's posts ending 0.6 m over the ground, the hunt reported 3 of 148 posts on mine 1's stretch, 5 on twists and 3 on the yard. The whole suite does go red, but a single such post would most likely pass. That the brace is the reason is my reading of the code; I did not test it apart.
- **A beam that is off the ties at its ends too is skipped.** `faults.rs:375`: the check returns early if either end is more than 2 cm off. With every beam under the rails 12 cm low, "beam off the ties" stayed silent. The suite went red only through an older test, `one_frame_under_both_ways_of_a_switch`, which is about something else.

### 5. The search for a flat place for a lamp is held by no test

`crates/minecart/src/plugins/track.rs:1570` (`lamp_wall`), the limit at `:1609`.

With the flatness limit switched off (0.12 to 12), the whole suite stays green, while a hunt with rock finds 7 lamps sunk in the rock on plunges (first 1,000 m) and 14 on curves1. So this mend can be lost without a red test. Hanging all lamps 0.6 m off the wall, or sinking them all, does go red, through the older `wall_lamps_hang_on_rock_at_their_spacing`. The hunt's two lamp kinds are not in the gate.

### 6. A chunk of track takes longer to build

`track.rs`, `chunk_meshes` (about line 1283), called on the main thread by `spawn_chunk`, which warns over 10 ms.

| Test build, one thread | Before | Now |
|---|---|---|
| All chunks of 14 laps and 6 mines | 10.2 s | 12.8 s |
| transitions, slowest tenth from | 14.7 ms | 22.0 ms |
| transitions, slowest | 38 ms | 75 ms |
| yard, slowest | 18 ms | 42 ms |
| mine 1, slowest | 8.3 ms | 15.7 ms |
| Bed timber in the play-test seed, average (three runs) | 0.65 ms | 1.07 ms |

The machine was busy during the first five rows, so the slowest ones are the least certain. The last row was measured later, three times each in turn, and agrees in direction. I did not measure the game itself, so I cannot say whether a rider notices.

Meshing a chunk of rock takes about a quarter longer on twists (8.3 to 10.4 ms) and roughly a tenth longer in mine 23. That runs in the background and does not hold up a frame.

### 7. Small ones

- `track.rs:1562`: `LAMP_BOX` was put between `build_lamps` and its doc comment, so the comment now describes the constant.
- `crates/minecart/src/plugins/drawn.rs:271`: `FORGET_BEHIND` and `PLANNED_AHEAD` are copies of numbers in `terrain.rs:503` and the planner. If the game's change, the pictures and the hunt go on with the old ones and nothing says so.
- Mine 777 at 751 m: the foot of a frame's post and its sill poke out of the edge of the rock at a cavern's mouth. Seen from below, hardly from the cart.
- Mine 301 at about 866 m: a stack of blocks hangs at the edge of a cavern's mouth. This is the page's third question ("Blocks under a bridge's end"), but in the released game's own track.

## The planted faults

| Planted | What happened |
|---|---|
| Posts 0.5 m short at the head | red in the hunt |
| Whole frames 2 m over the ground | red in the hunt |
| Posts ending 0.6 m over the ground | suite red, but few of the posts found (finding 4) |
| Posts 0.5 m short at the foot | nothing, rightly: feet are sunk 0.6 m |
| Cribs three courses short | red in the hunt |
| Beams not split in a dip | red in the hunt |
| All beams 12 cm low | suite red, through another test (finding 4) |
| The whole bed drawn twice at a joint | red in the hunt |
| Sets allowed where no rock is above | suite red |
| Switch in a cavern without its one row | suite red |
| All lamps 0.6 m off the wall; all lamps sunk | suite red, through an older test |
| Lamps on uneven rock | **suite green** (finding 5) |
| Hunt sees only lamp posts | suite red |
| Hunt sees no timber | red only through `KNOWN` (finding 3) |
| Rock asked for at the nearest grid point | `drawn_rock` red |
| Leaning clearance off | `rock_in_the_track` red, laps and mines |

"Red in the hunt" means the short hunt found new faults of a kind the gate counts; I did not run the whole suite on those.

## Looked at and found sound

- **The rails.** The first seven mends change not one bit in 68 mines and 14 laps. The eighth touches no track code. mine-1's ccaee9b, which lies between them, does change last digits: in 26 mines no piece differs and no segment's end moves more than 0.0000000000003 m.
- **The yard's supports.** Many of their timbers changed, nearly all at one end only and by little: on the lap yard nine in ten of those I could match moved less than 0.25 m, as feet and braces now follow the drawn ground. I could not match about one in six, mostly blocks and stringers. The three pairs I looked at (yard at 565 and 3,885 m, transitions at 1,925 m) show no difference.
- **A switch in a cavern** (mine 777 at 690 to 730 m) reads as one row of frames. `on_the_row` in `halls.rs` works from the whole segment, so neighbouring chunks agree.
- **A jump inside a cavern** (mine 101 at 795 to 810 m): the beams end with the rails, and nothing floats.
- **Lamps on walls** sit well in every picture I looked at, and hunts with rock on the healthy build found none sunk or off the wall.
- **Trestles at cavern mouths** reach the floor.
- **Healthy build:** the app's suite is green (75 passed), and whole-stretch hunts found no gate kind beyond `KNOWN`.
