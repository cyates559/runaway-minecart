# Review of `yard-2`: supports that hand over

By `review-yard-2` (Fable 5.2, medium effort), 2026-12-24, in the night; the user was asleep and has seen none of this. Reviewed: the two commits after `ac54817` (`efe8d16`, `6df3d56`) against `notes/rounds/yard-2.md` and the user's words in it. No code was changed.

## In short

The timber the chain builds is clean. I checked it with a stricter measure than the round's own test and found no timber through another beyond the joints the earlier supports already have, no end in the air beyond a few centimetres, and nothing in a cart's way. The shared frame at a switch takes nothing away from the released game in ten seeds of 8 km.

The weak side is the tests, not the timber. The check for timber through timber can hardly fail, and nothing tests what the game itself draws, so the next change could break either without a red test. One place does show two frames close together: the far mouth of the timbered tunnel on to the braced bridge.

## How I checked

- Read both commits whole, and the pictures and drawings in `screenshots/yard-2/`.
- Ran `transitions_lap` here: both tests pass, with the numbers the page gives.
- **A stricter measure, thrown away afterwards.** For every pair of timbers of every station (seed 1), the volume of the smaller that lies more than 2 cm inside the other, sorted by the kinds of the two, and compared with the trestle and the brackets alone (stations 1 and 2). For every end, the distance from the middle of its end face to the nearest rock or other timber. The tunnel stations were built with their sets given, as the game gives them, which the round's test does not do.
- **Faults planted on purpose**, one at a time, the test run, the change taken back: seven in all, listed under the findings they belong to.
- **The game's own forks.** Ten seeds of the game's track, 8 km each, 67 branches: at every crib place and every bent over a hall, whether a way that gives up its frame has the other way's frame there.
- Built the game crate and shot four pictures of my own with `pictures.rs` (the far mouth twice, the plunge's braces, the half frame), into my worktree's `target/`, which goes with the pane.

## Findings, heaviest first

### The test for timber through timber can hardly fail

`through` in `crates/minecart_gen/src/chain.rs:720`, used with `> 0.36` in `crates/minecart_gen/tests/transitions_lap.rs:131` and with `< 0.25` in `crates/minecart/src/plugins/ballast.rs` (`one_frame_under_both_ways_of_a_switch`).

It counts only the length over which the thinner timber has four points at 0.4 of its width and depth inside the other. Two timbers of one size therefore count only if they lie within about 3 cm of each other sideways and within about 10 degrees in direction. Measured on made-up timbers, 0.3 m square and 4 m long:

| How they lie | `through` gives | Fails at 0.36? |
|---|---|---|
| in the same place | 3.95 m | yes |
| crossing at 10 degrees | 0.35 m | no |
| crossing at 30 degrees | 0.15 m | no |
| crossing at 90 degrees | 0.35 m | no |
| parallel, one half its depth higher, 4 m inside the other | 0.00 m | no |
| a post standing right through a cap | 0.30 m | no |

Planted: a second cap at every change on to a bridge, turned 30 degrees, lying through the first. The test reported "0 through" at all of them. It failed only at the braced bridge, and there because the long cap's ends stuck out into the air; at every change on to a beam bridge in stations 6, 7, 11 and 12 the planted cap passed entirely.

The page says under "Weak" that only a whole width more than 0.36 m inside counts and that let-in stringers and touching braces pass. It does not say that timbers crossing each other pass at every angle. The fault the user named on the level crossing (*"they clip"*) was timbers of one size crossing at an angle, and cribs of two ways standing through each other are of one size too: this check would let both through.

How sure: sure, measured. The stricter measure found the lap itself clean (see "Found sound"), so this is a fault of the test and not of tonight's timber.

### Nothing tests what the game draws

Three things, all sure:

- **The lap's test builds its own chain**, not the game's (`transitions_lap.rs:63`): `sets: [None, None]` and the three tracks' width written in by hand. So the timber at the mouth of a timbered tunnel (the frame like a set, the girts back to the tunnel's last set, the top beams from it; `Chain::portal` and the block in `Chain::bay`) is built in no test at all. Built with the sets given, my measure found it clean apart from the next finding.
- **`build_bed_timber` is tested nowhere for a chain or for a shared frame.** `yard_stations_carry_the_timber_the_game_has` passes a chain station by (`realism_tests.rs:590`). Planted: the shared frame at a switch never drawn (`ballast.rs:671`, a `continue`). All 66 tests of the game crate passed. The pictures show the chain and the frame drawn tonight; nothing keeps it so.
- **Stations 17 and 18, the steep tunnel, are skipped** by the lap's test (`Hold::Set => continue`). The plumb sets in `frames.rs` are in no test. The page's "every station in the rock of three seeds" is sixteen of eighteen.

`one_frame_under_both_ways_of_a_switch` works out where the frames would stand; it does not draw them. Of its checks: the one that no stringer lies in the other way's is real (planted: no stringer ever left out; it failed at the first switch, 0.34 m). The one that the stacks stand clear of each other compares two ways only where both have a frame of their own, which is only where they are 2.2 m apart already, so it guards the number `CRIB_LINK` and cannot find a clash. Its words "and of the other way's later ones" are not tested: it compares at one place at a time. It checks that the shared cap reaches under both ways' rails in plan, not in height; I measured the height myself and it is right (see "Found sound").

### At the far mouth two frames stand a metre apart

Station 8, "timbered tunnel to braced bridge". Not on the page; my picture `far-mouth-side.png` shows two frames close together where the bridge meets the rock.

The tunnel's sets stand every 4 m. The lap puts the hollow's start 3 m past a set (`last_set_before`), and the hollow is 28 m long, so its end falls 1 m before the next set. The bridge ends on its frame like a set, and the tunnel's first set stands 1 m behind it, with girts 0.7 m long between the two. At the near mouth the same two are 3 m apart.

This is not only the lap's lengths. `set_near` in `ballast.rs:838` takes any set more than 0.5 m away, so in a mine the bridge's end frame can stand anywhere from 0.5 to 4 m from a tunnel set. "One frame at each change, never two" (`chain.rs:6`) is not kept at a tunnel's mouth.

How sure: sure of the distances (from the code, and my measure printed the sets at 3 m before and 1 m after). Whether it reads as a doubled frame at speed is the user's eye.

### Over a hall a shared frame is of another make than its neighbours

`ballast.rs:896`, and `ballast.rs:675` beside a hall's mouth. In the released game, where two ways of a switch are within 2.75 m over a hall, the shared frame is the catalogue's trestle (`trestle_under`: legs that lean with the depth, a sill, a cross timber at every storey), standing in a row of the game's own bents (`timber::bent`). Its `sound` is not looked at, so a frame whose legs found no floor would be drawn as it came.

In ten seeds of 8 km this happens at 21 frames. There is no picture of one and no test. How sure: sure of the code; I have not seen how it looks, and neither has anyone.

### Small

- **Braces a few centimetres off their legs on the plunge** (stations 15 and 16). One brace of each X ends about 4 to 7 cm clear of the leg near the top. The likely cause, not proven: a leg is drawn from 0.15 m up the track's own up (`supports.rs`, "Up into the cap"), which on 45 degrees is 0.1 m along the track, while the X braces are placed from the plumb line. It shows at about 40 ends in seed 1, for example the frame 12 m into station 15. Not to be seen at 960 pixels in `plunge-a.png` or in my close picture. Sure of the measure, low weight.
- **An end may hover and pass.** An end counts as held by any timber within 0.1 m of it, or within 0.2 m of a point 0.45 m back along it, and "feet afloat" counts the worked-out feet, not the drawn ends. Planted: every leg ending 2 m above its foot was caught, at every station with a trestle; the shores stopped 0.9 m short of the wall and the knee hung 0.3 m off its leg were both caught. So gross faults are found; a few tenths are not.

## Found sound

- **No timber through timber on the lap** by the stricter measure, beyond joints of the kinds the trestle alone already has (a leg up into its cap, a cross timber through its legs, a stringer let into a cap). What is new is of the same kind: the knee and the shores of the half frame through their leg, the bridge's posts and end posts through the cap they stand on.
- **No end in the air** beyond the braces above. The girts at the tunnel's mouth end on the tunnel's set, which the frames draw.
- **Nothing in a cart's way.** The test's measure is sound here: every timber against the cart's box at every metre. The timber at the mouth, which the test does not build, stands 0.65 m clear to the side and 2 m clear above by its sizes.
- **Legs plumb, cross timbers level over 12 degrees, the lap's length and its 18 things, the cart's weight between 0.29 and 2.63 times its own:** as the page says.
- **The game's bent and cribs are unchanged** where no second track is near: `bent` now calls `bent_along` with the same up, and the direction along works out to the track's own. The sets in `frames.rs` are unchanged off the yard.
- **The shared frame at a switch, on the yard:** at all 18 switches the carried way's rails lie in the carrier's cap plane to the millimetre, up to the 2.2 m at which each way has its own frame again.
- **The shared frame in the released game:** in ten seeds of 8 km, of 124 crib places on timber at a branch, 7 gave their frame up to the other way and the other way had one there every time; over halls 18 bents were given up and every one was carried. The carried rails lay at most 16 mm off the carrier's cap plane. Nothing went missing. (Counted with the layout's halls only, not a world's.) Nothing in the code makes sure the carrier is on timber there; it held in every case found.

## For the ride, not findings

- From the seat most of this timber is under the ties. What the rider sees of a change is the arms at the wall, the edge beam of the ledge and the sides of the braced bridge. The stills cannot say whether the long hollow looks patched: nine supports in 176 m is a change about every second at the lap's speed.
- The frames' spacing changes by 0.3 m at some changes (3.7 m under 26 m of brackets, 4 m under the trestle after them). I do not think it can be seen.

## What was done about it (`impl-yard-2`, 2026-12-24)

**Mended**

- **The test for timber through timber.** `overlap` in `gen/chain.rs` measures how much of the smaller timber lies more than 2 cm inside the other, at any angle. The lap's test has a list of the joints the catalogue makes, with a most for each; any other two timbers in each other fail it. Two caps crossing at 30 degrees, planted again, now fail at every bridge. It found one fault that both earlier measures had missed, on station 13 in two seeds of three: the ledge's edge beam cut a few centimetres into a packing block. That is mended.
- **What the game draws.** `app/transitions_tests.rs` builds the lap's meshes and looks for every timber of every chain in them, corner by corner (3460 timbers), with the tunnels' sets as the game gives them. It also holds the two steep tunnels to square and to plumb. `one_frame_under_both_ways_of_a_switch` now looks for each shared frame in the drawn mesh, and lets no stringer into another at all. The lap's test has the sets at the mouths too.
- **Two frames at the far mouth.** A set of the tunnel nearer than 2 m to the bridge's own end frame gives way to it, and the girts run on to the next set. Only on the yard so far, as the chain itself; `mine-2` takes both together.
- **The shared frame over a hall** has the make of the hall's own frames (`bent_over` in `gen/timber.rs`). `realism_a_shared_frame_over_a_hall_stands_on_the_ground` finds 32 of them in five mines and checks every post. Looked at in two halls: it stands in the row like the others.
- **Braces off their legs on the plunge.** As the review guessed: the leg now runs up into its cap along its own line.

**Not mended, and why**

- **An end may hover a few tenths and pass.** A cap or a girt is meant to reach past what holds it, by up to 0.45 m, and the test cannot tell that from a hover. It would need every timber to name what it rests on. The stricter measure of this review found no such end on the lap.
- **`CRIB_LINK` is guarded and not tested for a clash.** True, but beyond it each way has its own cribs, at least 2.2 m apart, which is the clearance.
