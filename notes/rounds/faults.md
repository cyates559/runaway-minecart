# The fault hunt (`faults`, from 2026-12-24)

One of the user's two days of jobs (`notes/rounds/two-days.md`, section `faults`). **Goal:** find what the user would catch on a ride, before they do: *"they clip"*, *"Timbers/rails Clipping through dirt/rock"*, posts *"that aren't touching the ground"*, sets that *"aren't supporting anything, there's no rock above them"*.

Pane: `faults` (Fable 5.2, high effort), worktree `X:\Games\minecart-faults`, branch `faults`.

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

Each is a function in `faults.rs` over a stretch as the game shows it. The first six are in the gate (`no_timber_fault_on_any_lap`, `no_timber_fault_in_a_mine`: every lap, eight mines to 3,000 m, by the rock's field, about a minute); what they still find is the list `KNOWN` there, which may only shrink. They failed on the state they were written against (the numbers under "What was found").

- **Foot in the air:** a timber that stands (within 30 degrees of plumb, 0.8 m or longer) ends at its foot in rock or on another timber.
- **Post holds nothing:** the same timber has a timber or rock at its head (a lamp post is not asked: it carries its lamp).
- **Afloat:** timbers that touch form a group; a group with no timber in rock or on the gravel bed hangs in the air.
- **Timber drawn twice:** one timber lies nine tenths or more inside another (an end shorter than 0.3 m is not counted: a stringer cut where one chunk of track meets the next leaves that much in a cap's notch, and nothing shows).
- **Timber in the cart's way:** a timber inside the space a cart needs (1.1 m either side, from the ties' top to 1.3 m up).
- **Set under no rock:** a set's cap (3 m or longer) with no rock within 2.5 m over it.
- **Timber through timber** (listed, not in the gate): two timbers share more wood than the deepest joint of the yard's catalogue (0.03 cubic metres), or one lies six tenths inside the other. Most of what it finds are the stacked trestle's joints; see "To look at still".
- **Timber through rock** (listed): 0.3 m or more of rock along a timber's middle line with air at both ends of it.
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

## For the user: the doubtful ones

`screenshots/faults/index.html` (not in git).

## Not mine, told to others
