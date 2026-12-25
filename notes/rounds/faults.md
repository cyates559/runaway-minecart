# The fault hunt (`faults`, from 2026-12-24)

One of the user's two days of jobs (`notes/rounds/two-days.md`, section `faults`). **Goal:** find what the user would catch on a ride, before they do: *"they clip"*, *"Timbers/rails Clipping through dirt/rock"*, posts *"that aren't touching the ground"*, sets that *"aren't supporting anything, there's no rock above them"*.

Pane: `faults` (Fable 5.2, from the afternoon of 2026-12-24 Opus 5.6), worktree `X:\Games\minecart-faults`, branch `faults`.

## The tools (built first)

All of it is test code in `crates/minecart/src/plugins/`; none of it is in the game.

- **The pictures show all the game draws.** Until now `pictures.rs` drew rails, ties, bed, timber and sets, and left out the lamps, the lamp posts, the red lanterns, the switch stands, the side obstacles and the buffer stops. The game now builds everything a chunk of track shows in one function (`chunk_meshes` in `track.rs`), and the pictures call that same function (`drawn.rs`), so they cannot drift apart again.
- **The rock is the rock of one moment.** The game never holds a whole mine: it has the track planned about 250 m ahead of the cart and forgets the carve of track 1,000 m behind. `World::focus` builds the rock for a stretch from just that track. Without it, an open cut 750 m further on, lying 76 m straight below, took the rock away from round an earlier tunnel and the hunt called 70 m of track bed "floating" (mine of seed 1, 965 to 1,020 m): something no rider can see, because that track is long gone when the cut is carved.
- **A ride in pictures:** `MINECART_RIDE=<lap or mine:seed> cargo test -p minecart a_ride_in_pictures -- --nocapture`. A picture from where the player's camera sits (5.8 m behind the cart, 2 m over the rails) every 8 m along every track that is drawn, and from the side and from below wherever there is room to stand back. They go to `screenshots/faults/ride/<name>/` (not in git) with a list, `index.tsv`: file, arc length, view, how much of the picture is a hole (magenta) or rock seen from behind (red), and the place in words.
- **Every timber the game draws, as a box:** `timber::drawn::listed` (test builds only) notes each beam as it is drawn, whichever code built it, with the mesh it went into. The checks look at those.
- **The hunt:** `MINECART_HUNT=<lap or mine:seed> cargo test -p minecart a_hunt -- --nocapture` runs every check below over a lap or a mine, writes each finding with its place to `screenshots/faults/hunt/<name>.tsv`, and shoots two pictures (near and far, a green ring round the place) of the first few of each kind that a rider can see.
- **A probe:** `MINECART_PROBE=mine:1 MINECART_PROBE_S=990 cargo test -p minecart a_probe -- --nocapture` says what the rock is at a place, and which stretch of track carved the air under it.
- The headless camera is about six times faster (its grid of triangles is finer: 0.2 s a picture, was 1.3 s), and a picture is written at 800 by 450 as it is shot.

## The checks

Each is a function in `faults.rs` over a stretch as the game shows it. Seven kinds are in the gate (`no_timber_fault_on_any_lap`, `no_timber_fault_in_a_mine`: every lap, eleven mines to 3,000 m, by the rock's field, about a minute); what they still find is the list `KNOWN` there, which may only shrink. They failed on the state they were written against (the numbers under "What was found").

- **Foot in the air:** a timber that stands (within 30 degrees of plumb, 0.8 m or longer) ends at its foot in rock or on another timber.
- **Post holds nothing:** the same timber has a timber or rock at its head (a lamp post is not asked: it carries its lamp).
- **Afloat:** timbers that touch form a group; a group with no timber in rock or on the gravel bed hangs in the air.
- **Timber drawn twice:** one timber lies nine tenths or more inside another (an end shorter than 0.3 m is not counted: a stringer cut where one chunk of track meets the next leaves that much in a cap's notch, and nothing shows).
- **Beam off the ties:** a beam under the rails whose ends lie at the ties' undersides is more than 6 cm over or under them in its middle.
- **Timber in the cart's way:** a timber inside the space a cart needs (1.1 m either side, from the ties' top to 1.3 m up).
- **Set under no rock:** a set's cap (3 m or longer) with no rock within 2.5 m over it.
- **Timber through timber** (in the gate for mines; on the laps listed only): two timbers share more wood than the deepest joint of the yard's catalogue (0.03 cubic metres), or one lies six tenths inside the other. Most of what it finds are the stacked trestle's joints, which read as splices in the pictures.
- **Timber through rock** (listed): 0.3 m or more of rock along a timber's middle line with air at both ends of it. The same in a tunnel's set or girt is **set timber through rock** and is in the gate.
- **Hardly any timber seen**: fewer than 0.7 timbers a metre of track (the thinnest lap, plunges, has 0.77; lanes-bare and crossings have none by design), so a hunt that sees nothing is red.
- **Rock in the ties, rock in the cart's way** (listed, need the rock's mesh): rock over the underside of the ties as far out as a tie reaches; rock over the rails' plane within a metre of the middle. The gate's older check, `rock_in_the_track.rs`, counts the first.
- **Lamp sunk in the rock, lamp off the wall** (listed, need the rock's mesh): from out in the tunnel toward a wall lamp, down its middle and its four long edges, where the drawn rock begins: over the lamp's front, or more than a hand behind its back.

## What was found

Places are a lap or a mine's seed and metres along the track. "Sure" means I looked at a picture and the timber's numbers agree.

1. **Posts hanging at a cavern's mouth** (released game; sure). Where the track runs out of a tunnel into a cavern, the first and the last trestle frames have posts a metre or three long that end in the air, 8 to 16 m over the floor. Seed 1 at 844, 849, 947, 950, 1,483, 1,487, 1,581, 1,585, 2,349, 2,353, 2,453 and 2,457 m; the same at every cavern of every seed looked at. Counted as "foot in the air": 8 to 33 a mine in eight mines, 161 in all. Cause: the ground under a frame is found by a ray that stops at the depth the cavern is said to have there, which at the mouth is still nearly the tunnel's; the rock falls away at once, the ray finds nothing, and the post is cut to a floor that is not there. Probably the "missing part of the post" carried over from R10.
2. **Stringers drawn twice at a hollow's mouth** (yard and released game; sure, subtle). The two long timbers under the rails are laid once for the stretch before the mouth and again by the timbered piece's own 2.4 m lengths, one inside the other. "Timber drawn twice": yard 12, reaches 8, switches 9, transitions 2, and 2 to 9 a mine.
3. **Lamp posts standing in the air on the yard's supports** (yard laps; sure). On brackets, the beam bridge, the long hollow and three tracks side by side the lamp post's foot is where the game's own trestle would have its cap, and these supports have none there. Transitions 991, 1,148, 1,164, 1,180, 1,788, 1,933 to 1,980, 2,107 to 2,154, 2,429, 2,606 to 2,636 m ("foot in the air" 19). Where the lamp should stand on each support is the user's to say: on the page.
4. **Wall lamps sunk into the rock** (every lap and mine; sure). Only a corner or a sliver of the lamp's box shows: 22 places on the plunges lap alone (304, 496, 512, 608, 960, 1,024, 1,424, 1,536 m and on), the new mine's line at 528 and 864 m, yard 2,176 m, seed 1 at 752, 1,392, 1,424 and 1,664 m. Cause: the lamp is hung where `wall_hit` says the wall is, and that asked only the nearest point of the rock's grid; the rock is drawn through the middles between grid points, cell by cell in six wedges, and on a wall that runs askew to the grid the two are up to a third of a metre apart. The same query finds the floor for posts, cribs and the supports' feet.
5. **The floor against the low rail of every banked bend** (curves laps, twists, mines; sure). On each bend of the curves laps the floor comes up to the low rail and covers the low ends of the ties all the way round, with a block of rock against the rail here and there (curves1 at 400 and 656 m; curves2 at 160, 384 m; the mine of seed 23 at 1,872 to 1,882 m; seed 42 at 2,672 to 2,722 m). The cart's clear space in the rock is measured level, and the rock is drawn up to half a grid cell into it. This is where most of the fourteen known places of `rock_in_the_track.rs` are.
6. **To look at still:** ties level with the deck planks of the timber shelf (yard 1,472 to 1,504 m); short timbers under the end of a bridge (yard 2,072 and 2,216 m); the stacked trestle's struts, whose ends show on the far side of the post (yard 2,638 m on); a kerb's stake at a ledge's lip (transitions 2,293 m); groups of timber that touch no rock (reaches 3, plunges 2, four mines 1 to 4 each).

7. **A trestle's lamp posts lean with the track** (released game; sure, the user's to say). On a drop the lamp post leans some 20 degrees downhill, square to the rails, while every post of the trestle under it stands plumb (seed 1 at 840, 856 and 936 m; a few degrees at 872 to 904 and 1,512 to 1,576 m). It was built in the track's frame on purpose, so the lamp stays on its post on a banked bend (R10, the user's note 6). On the page.
8. **Under a switch on a trestle the two ways' timber stands in each other** (seed 1 at 2,360 to 2,416 m; likely). The middle post is drawn twice with a seam down it, three posts fan from one cap end, a cap runs through rock (2,362 to 2,418 m). To be looked at with the checks once the stringers are mended.
9. **The blocking under a bridge's end hangs on the lip** (reaches 1,048, 1,968, 2,112, 2,392, 2,552 m; yard 2,072 and 2,216 m; likely). The short blocks a beam bridge or a truss bears on (the user's notes 3 and 4 of 19 December) show from the seat as a few loose cubes beside the track, some with air under them: the stack stands at the very edge of the rock. Shot again once the rock was asked for as it is drawn: the same. The stack stands half in the rock face, and the ends of its cross blocks poke out. On the page.

**Not a fault, though it looked like one:** magenta over an open cut (the cut has no roof: that is the sky, which the pictures do not draw; seed 1 at 1,744 to 1,792 m); a way of a switch that stops at bare floor and a closed pocket (seed 1 at 832, 2,448, 2,704 and 2,960 m: the far end of the way the plan did not go on with; the game builds on whichever way the cart takes); two long beams from a set's cap back over the camera (they join it to the set behind); a dark hairline, level, across a wall at the camera's own height (rock faces seen edge on); the small magenta dot at the end of a long straight (the picture's world ends there).

## Mended

(One commit each; the check that failed before it is named.)

- **Posts hanging at a cavern's mouth** (the first thing found). Two changes in `ballast.rs`. Where the look for the ground finds nothing as deep as the cavern is said to be at that place, it goes on down 30 m to the rock there is (`ground_at`). And a trestle frame's posts, which stand plumb, now look for the ground plumb, down the line the post's head has under the cap (`ground_plumb`); before, the ray ran square to the track, and on a steep drop met the floor metres along from where the post comes down. Cribs, which are stacked square to the track, look as they did. Check: "foot in the air" in eight mines 161 before, 6 after (three are lamp posts, three are feet a hand short of a stepped floor); floating groups in mines 7 before, 1 after; on the laps yard 3 to 0, reaches 2 to 1 and its 3 floating groups gone, switches 1 to 0. The rails are untouched; the trestle's frames at a mouth are now as tall as the cavern is deep there.

- **Stringers drawn twice** (the second). Two causes, both in `ballast.rs`. A timbered piece's own 2.4 m lengths ran on into the stretch before a pit or a cavern's mouth, where the lip lays its own: they now end where that stretch begins (`whole_bed`). And two caverns nearer to each other than 8 m each laid the whole way between them: each now lays its half. Check: "timber drawn twice" 31 on the laps and 25 in eight mines before (nearly half of them hidden ends that are no longer counted), none anywhere after.

- **Wall lamps sunk in the rock or hung off it** (the third), and with them many posts, cribs and supports. "Where is the rock?" (`DensityField::solid_at`, `wall_hit`) now answers for the surface as it is drawn, not for the nearest point of the rock's grid; the old answer was wrong right behind or before 31 of 100 drawn faces. A lamp also looks for the flattest place within half a metre, so no ledge covers a corner of it. And a post's foot no longer goes through a lip of rock too thin to hold it (`ballast.rs`). Checks: a test of its own (`crates/minecart_gen/tests/drawn_rock.rs`: every drawn face has rock behind it and air before it); on the plunges lap lamps sunk or off the wall 65 before, 2 after with only a corner near the rock; "timber through rock" there 45 before, 4 after (the rest had been the old answer's own mistake); floating groups on plunges 2 to 0; feet in the air on reaches 1 to 0 and in one mine 2 to 0.

- **The floor against the low rail of banked bends** (the fourth). The space kept clear of rock round the cart was level, while the cart, the ties and the timber under them lean with the rails. A banked piece on timber now has that space a second time, leaning with the rails, deeper by the timber under the ties and wider by half a cell of the rock's grid (`envelope_sd` in `density.rs`; from 6 degrees of bank, in full at 12; gravel is left as it was). The low rail and the cribs under it stand clear in a shallow trench. Rock in the ties or in the cart's way: curves1 19 to 0, curves2 43 to 1, twists 76 to 0, the mines of seeds 11, 23 and 42 all their banked places gone; the gate's list in `rock_in_the_track.rs` 14 to 5 (three on the yard's half shelf, which has rock under one side by design, one at a tunnel's mouth, one on a steep drop: 4 to 16 cm each). With it a frame's post on a bank looks for the ground from where the leaning cap puts its head.

- **A jump inside a cavern** (the fifth, found in the fresh seeds). The lips of a gap in the track laid their own frame and stringers as in a tunnel, with the cavern's trestle there as well: posts 4 m long ending 10 to 12 m over the floor, and stringers inside each other (seed 101 at 797 and 808 m). The lip's frame now stands on the cavern's floor and its stringers stop where the trestle's begin (`ballast.rs`). Check: the mine of seed 101 is one of the gate's mines now: "foot in the air" 4 before, 0 after; "timber through timber" 8 before, 0 after.

- **Two rows of frames under a switch in a cavern** (the sixth; the tangle under seed 1's switch, and fresh seeds 105, 113 and 120). Past a switch inside a cavern the way that does not own the cavern began a trestle of its own at the joint, with its own spacing: its frames stood beside and inside the other way's (seed 105 at 797 m, a whole frame 13 m tall, 5 cm from its twin). Both ways now keep to the one row (`on_the_row` in `halls.rs`). A gap's lip frame gives way to a trestle frame closer than 0.6 m; a joint between a gravelled and a timbered piece inside a cavern puts no frame of its own. Check: "timber through timber" is in the gate for mines now, and seeds 105 and 113 are two of its mines: 6 and 4 before, 0 after.

- **A cross brace past the end of its post** (the seventh). Both braces of a trestle frame ended over the ground under the rails' middle; where the floor steps, one ran on past the foot of the post it is nailed to. Each now ends over its own post's ground (`bent_along` in `timber.rs`), as the shared frame's did. "Foot in the air" in seeds 4, 114, 117, 118 and 120: 7 before, 0 after.

- **Ties sunk in the beam under them** (the eighth, from a fresh seed's picture). The beams under the rails run straight from frame to frame, 4 m; in a sharp dip the ties sank up to 0.12 m into them, on a sharp crest they stood up to 0.15 m off (seed 208 at 864 and 872 m). Where the track bows more than 5 cm between two frames the beam is laid in two lengths (`stringers_laid` in `ballast.rs`). Check, new and in the gate: "beam off the ties" 4 on transitions, 2 on twists and 0 to 4 a mine before, 0 after.

- **The user's three answers** (2026-12-24, "yes that all sounds right to me"). (1) `ballast::cross_beams` lists a yard support's level beams across under the ties; a lamp post stands on the nearest one's end, one post to a beam, and on a frame that carries several tracks on that frame's cap. Transitions "foot in the air" 19 to 2. (2) `lamp_post_frame` is upright along the track, for good; test `a_lamp_post_stands_upright_on_a_drop`. (3) `standing_whole` in `supports.rs` leaves off the blocks of a bridge's bearing that come out through the rock face and what would then stand on nothing; test `no_block_comes_out_of_a_rock_face`.
- **Girts through a spur of rock** (from the review). The girt from one set to the next is left out on the side where 0.3 m of rock or more stands between them (`frames::rock_across`). Mine 301 7 to 0, 302 6 to 0, 4 1 to 0.
- **Three thin checks** (from the review). A post's foot no longer counts as standing on its own brace (posts cut 1.2 m short: seed 11 found 210 with the old rule, 344 now); a beam under the rails that is off the ties all along counts too; `wall_lamps_hang_on_rock_at_their_spacing` asks for flat rock behind a lamp (10 of 272 uneven, 93 with the search off, limit one in ten).

## Ten fresh seeds (201 to 210, to 3,000 m, rock included)

Before the eighth mend, with the seven others in: nothing floats, nothing is doubled, no foot in the air. Six lamps with one corner at the rock (the front shows whole or nearly), rock 5 and 10 cm under the rail at two caverns' mouths (201 at 2,594 m, 209 at 2,522 m), and the dip above.

## The last pass: every lap and ten more fresh seeds (211 to 220, to 3,000 m, rock included)

On the landed code with everything above in. No new kind. Nothing afloat, nothing drawn twice, nothing in the cart's way, no girt through rock, no foot in the air in the ten seeds. Left, one place each: ties 6 cm in the beam at a jump's lip (211 at 763 m), rock at the ties on a banked sweeper (217 at 2,029 m), a 0.3 m stub inside a beam at a switch (216 at 1,773 m), two trestle legs two thirds in each other at a fork, not seen from the track (218 at 627 m); and seven wall lamps with a corner in the rock. On the laps: what `KNOWN` holds, a few lamps, rock at the ties at three places of the yard and one of reaches, one place of rock in the cart's way on curves2 (known since the fourth mend).

## Still there, and left

- Rock up to the ties at a cavern's mouth, two in ten seeds, and the five in `rock_in_the_track.rs`.

- Seed 120 at 1,996 m: a mine set at a cavern's mouth stands with one post on a lip 0.3 m thick (one in twenty seeds; nobody sees it from the seat).
- Lamp posts whose foot is a hand to 0.9 m short of the floor beside the trestle: seed 11 at 1,957 and 2,733 m, the long seed 1346... at 2,099 m. (The game's own trestle, so not the yard's supports the user's answer is about.)
- Frames' feet 0.22 m short at transitions 3,513 and 3,529 m; one crib timber 0.27 m up in seed 11 at 2,626 m and one 0.47 m up in seed 115 at 1,987 m.
- "Timber through rock", 23 to 71 a mine: crib timbers and low frames' caps half set in an uneven floor. Looked at in seeds 101, 102 and 106: it reads as blocking bedded in the ground. This set too much aside: the review found the tunnel's girts in it (mended) and three trestle braces (mine 777 at 747 m, 301 at 2,093 m, 302 at 2,177 m; left: without its brace a frame looks unfinished, and nobody has seen one from the seat).
- From the review, left: a foot and sill out of a mouth's edge (mine 777 at 751 m); a stack of blocks hanging at a cavern's mouth in the game's own track (mine 301 at about 866 m); track chunks take about a quarter longer to build than before the hunt (10.2 to 12.8 s for all of the review's chunks), since the ground is now asked for exactly: speed is not this job's, `PLAN.md`'s speed round should know.

## For the user: the doubtful ones

`screenshots/faults/index.html` in the worktree `minecart-faults` (not in git). Three questions, each yes or no; "yes" is what I recommend. **The user, 2026-12-24, to all three: "yes that all sounds right to me".** Built (Mended, above).

1. **Lamp posts that stand on nothing** (the yard's brackets, beam bridges, three-track trestle): move each along to the nearest cross beam and stand it on that beam's end?
2. **A trestle's lamp posts on a drop** (released game) lean with the track: stand them upright, like the posts under them? 
3. **The blocks under a bridge's end** sit half in the rock face and their ends poke out of it: leave off the blocks that come out through the face, and keep those that show whole?

**Open, on the page now: how deep to dig beside the low rail of a banked bend.** The review found what the first page left out: the leaning clearance leaves thin blades of rock beside the track and makes lone tall frames among the cribs (a crib over 1.5 m becomes a frame), which the user has disliked ("more segmented"). Tried by dial, `BANK_CLEAR_BELOW` and a cap on `grow` where `envelope_sd` adds it to the depth (not to the width; it is 0.45 at a full bank, so now the digging goes 1.0 m under the rails, recommended 0.66) (lone frames on banks over 6 degrees; "rock in the ties"):

| Dig | twists | curves2 | curves1 |
|---|---|---|---|
| as landed (0.55, no cap) | 17; 0 | 9; 0 | not counted |
| **0.30, cap 0.36 (recommended)** | 3; 1 | 2; 0 | 0; 1 |
| 0.30, cap 0.30 | 2; 2 | 1; 0 | 0; 1 |
| 0.30, cap 0.20 | 0; 3 | 0; 6 | not tried |

On a yes: set those two numbers, run the hunt with rock over all laps, and `rock_in_the_track.rs`'s list may change.

Not asked, looked at and left: the stacked trestle's joints (they read as splices), ties level with the timber shelf's planks (they read as inlaid).

## Not mine, told to others

## The new mine's places (2026-12-25, `night-panes.md`)

The user, in the shaft at 2,215 m: *"the ties are going into the timber supports, clipping quite a bit"*.

**The hunt over a place:** `MINECART_HUNT_PLACE=shaft cargo test -p minecart a_hunt_in_a_place -- --nocapture` (`plugins/faults/places.rs`; cave, chasm, shaft; list in `screenshots/faults/hunt/place-<name>.tsv`, by line and metre). It asks of what stands along the lines: ties deeper than 5 cm in a timber, timber in timber, feet in the air, posts that hold nothing, lamps with nothing behind them. The test `no_timber_fault_in_a_place` holds a small limit for each kind.

| | cave | chasm | shaft |
|---|---|---|---|
| Ties in timber | 8 to 1 | 100 to 0 | 255 to 0 |
| Timber drawn twice | 9 to 2 | 29 to 0 | 23 to 0 |
| Timber through timber | 5 to 5 | 25 to 11 | 13 to 5 |

**Mended**

- **A timber shelf's floor** (`Run::deck`, `supports.rs`). Its boards lay on the arms, whose tops are where the ties' undersides are: every tie lay 6 cm in the floor, more in a banked bend, where a 4 m board is straight and the track is not. The boards' tops now lie under the ties, the arms a board lower, no board where the two beams under the rails lie, and in a bend the boards come in the same short lengths as those beams, each joint on a joist. Test `the_ties_lie_on_a_shelfs_floor`.
- **The wide fan of planks**: the floor went to the wall however far off it was (up to 9 m). It goes to a wall within 2.4 m of the track's middle; else it is as wide on that side as on the open one and the arms run on bare. **My choice, for the user to say no to.**
- **Two frames where one support ends and the next begins** (`supports::meeting`, called in `dress.rs`): one stands there now.
- **A beam bridge on a bend**: its beams lay closer than they are wide, 4 cm in each other; they are as wide as there is room.
- **A framed bridge of two bays** (cave, line 1 at 49 m; `fresh-eyes` saw it as a diamond in mine two at 959 m): so short a bridge has no beams along its top, and the one frame over the rails held nothing; on a steep bank it stood on its corner. It has no posts and no cap now (`a_framed_bridges_cap_lies_on_something`). **My choice, for the user to say no to.** The bridges the user approved are 22 m and longer and keep theirs.
- **A loose block under a bridge's end** (chasm, line 3 at 80 m): where courses are left off because they come out of the rock, what lies under the gap goes too (`no_block_lies_loose_under_a_gap_in_its_stack`).

These last two showed when `mine-roof`'s rock came to main (`cea2c22`): the cap had touched the thin rock that is gone now. The rock is right, the timber was wrong. Four "feet in the air" in the shaft (line 4, 75 to 87 m) were the hunt's own misreading: a corner shelf's short brace stands upright on a steep bank, and its foot is on the strut.
- **Beam bridges where the track dips** (`mine-roof` asked, 2026-12-25; it builds many more of them): the main beams are straight from seat to seat, and where the track dips between the seats they stood in the beams under the rails, up to 35 cm. They lie as much lower as the track dips, and cross timbers pack up what lies on them (`a_beam_bridge_lies_under_a_track_that_dips`).
- **The stacks under a bridge on a bend** stood in each other, one a beam, the beams 40 cm apart and a stack 1.2 m wide. There are as many as fit side by side now, under one sill that leans with the track (`the_stacks_under_a_deck_of_beams_stand_apart`). The packing and the sill are new timber: **my choice, for the user to say no to.**
- **Stacks under the rails that stood in a bridge's beams** (`dress.rs`, told to `mine-passages`): a beam bridge's beams run 1.2 m onto the ground past its end, and the bed put its own blocks there too. Old, but it showed now: bridges take less timber without the doubled stacks, so more of them are chosen.
- **A post let down into the air beside a thin lip** (shaft, line 10 at 89 m, 11 m over the rock; `mine-passages` found it): where no low bent finds its feet, the support's own frame stands (`no_low_bent_stands_beside_a_lip`).

**Left:** two bridges' long beams that run into each other near the start of the chasm's line 2 (0.37 cubic metres, the largest); kerb stakes beside each other where two ledges meet; the beams under the rails up to 6 cm into a bridge's beams on a slope; a set's post 0.38 m short in the cave (line 0, 374 m: `dress.rs`; mended on `mine-passages`' branch); on a tight bend the outermost beam of a bridge in a trestle's leg (eight places). A trestle's leg goes through a thin ledge of rock in mine two (line 9 near 125 m, seen from far): a post does not stand on a thin lip, so it is left.
