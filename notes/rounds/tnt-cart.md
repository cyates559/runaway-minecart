# `tnt-cart`: the cart full of TNT, built into the endless mine

**Where it stands (2026-12-29, 20:45, written by `tnt-cart` at its first summary; a fresh pane goes on).** Keep this paragraph true. Nothing has landed and the user has not ridden it.

**Built, on branch `tnt-cart`:** the cart, its heap, the spill, the broken wheels, the sag and the spill's lean to the low side (`minecart_gen/src/tnt.rs`); where carts come (`mine/in_way.rs`, stream 94, only in place of bare boulders and plain stops); the drawing and what a wreck hits (`plugins/tnt_cart.rs`); the crash card "ran into the TNT cart". The game compiles.

**Checked:** the 8 tests of `tnt.rs`; `tests/in_way.rs` (3), `tests/dead_ends.rs` (2) and the sim's `in_way_cart.rs` (3, with 22 rides into TNT carts) were green at 20:33. After that only the spill's lean and an unused function changed; only the `tnt.rs` tests were run again. **No check has been red on a planted fault yet**, so by this file's rule none of them counts.

**Seen in hidden pictures** (`screenshots/tnt/`, not in git; sheets a to d): six spots. Bundles, December lights, sagging corners, loose wheels and bare axle ends show as meant. Not yet held beside `near-over.png` by its exact lens.

**How often:** `cargo run -p minecart_gen --example tnt -- 1-30` lists every cart laid: 26 in 180 places, one to 21 km of track (all tracks together, not what is ridden), 12 of them meant to be off the rails. That is before `fair` looks at the rock, which takes some away.

**Known faults and what is open, first things first**
1. **Knocked-off carts end up on their rails.** `fair` keeps `off` only with rock within `TNT_BED` 0.6 m under the track, 1 m to each side; both picture spots laid as off (`--seed 10 --place 0,0,9`, line 22; `--seed 2 --place 1,0,11`, line 13) stood on their rails. No knocked-off cart has been seen in the game. Find out how many are left after `fair`, then loosen the rule or choose their spots by the ground.
2. How many carts are left after `fair` at all, and whether that is often enough to meet one.
3. Still to write: that the wreck hits what is drawn; that the next lane is free of a cart leaning toward it (the furthest reaches 1.10 m to a side); a planted fault for each check.
4. Pictures from the seat at 40 m (one so far: the cart is a small red dot there) and 20 m, in a lane and before a switch, with and without the lights.
5. Steps 4 and 5 below: the ride file, its hidden rides, the user's ride.

**Traps**
- Pictures: one hidden game at a time. With two at once the first picture was taken before rock and cart were drawn (`target/keep/tools/again.sh`).
- `target/keep/tools/when-free.ps1` runs a command only while no visible game runs. Use it for every test and picture: plain cargo runs of this pane ran during the user's ride of 20:14 to 20:30.
- The note below that `CartStyle`'s colours are linear is wrong: `cart_model.rs` gives them to `Color::srgb`; the page's values go in as they are.

## The user's words (`notes/DECISIONS.md`)

- **2026-12-29, 19:55, the look:** *"I want the tnt to be spilled on the ground. we can use the same cart now that we've agreed on the design... right?  It doesn't need a warning before it..."* and *"I want it exactly like on obstacle-sketches/index.html... Tied bundles and single sticks (at least on the ground).  It's the fourth option on the site.  The spill could be random based on the seed/location"*. Through the dialog: the cart stands full with sticks fallen around it, not tipped over; on the rails or knocked off, by the seed; red.
- **2026-12-28, 14:41, how it works:** *"I like the TNT cart with the brim overflowing and spilling on the ground.  I like that it has a mixture of indivudual sticks and bundles.  Better if it (at least the ones on the ground) are random with the seed. ... I want it to work like any other obstacle... but I do want it to explode and the explosion can be a whole round of its own... the seed should always determine where TNT carts are so it's always the same for every player ... It is okay for any obstacle/blockage to be directly in a player's path, as long as they have a choice to get out of the way the same way we do today ... We'll use the same cart as the player cart for TNT ... I may want to make a few cart variations which would mean I have a few TNT cart variations as well.  The TNT carts definitely need the same December christmas lights though. And yes I think they should mostly lie on the rails, but can be a bit off as long as the general obstacle rules follow."*
- **2026-12-23, where it began:** *"even better than TNT, a minecart  just filled to the brim with TNT"*.

## What to build

| Part | What it is |
|---|---|
| Cart | The player's approved cart, same size, without its headlight (as on the page) |
| Load | Tied bundles of seven, overflowing: always, not now and then |
| On the ground | Bundles **and** single sticks, laid by the seed and the place |
| Stands | Mostly on the rails, sometimes knocked off them, askew; by the seed |
| Colour | Red |
| December | The same lights round its rim as every cart |
| Broken wheels | 0 to 4, an even chance of each, by the seed and place (user, 20:08): come off and lying beside it, or gone. The cart sags onto that corner |
| The spill's side | A slight bias to where the cart leans (user, 20:14): about 2 in 3 of what lies beside the track |
| Warning | **None, ever:** no buffer stop before it |
| Does | Closes its track, as a boulder does; running into it is a crash, as with a boulder |

**Not in this round:** the explosion (a round of its own), anything for multiplayer, other cart shapes, warning signs, mining equipment. The last two wait for the user's words.

**Not said by the user, so yours to try first and to say in the ride file's opening lines:** how often it comes; how many are off the rails (the sketch page proposed "mostly on"); the words of the crash card (say, "ran into the TNT cart").

## The look, in numbers

The picture is `near-over.png`. The pictures are not in git: `python scripts/obstacle-sketch-2.py` makes them all in 12 s, in your own `screenshots/obstacle-sketches/`. Read `stick`, `bundle`, `thrown('over')`, `spilled` and `tnt_cart(off=True)` there. Metres; x to the right, y up from the top of the rails, z along the track.

- **Bundle:** seven sticks, six round one, each 0.045 in radius and 0.42 long, one dark band 0.07 wide. Only the middle stick has a fuse. A loose stick is 0.05 in radius, 0.42 long, eight-sided. A stick's ends are paler.
- **Load:** 24 bundles in four layers, each smaller than the one under it, from the brim to 1.56 over the rails (0.55 over the brim). It fits the approved cart as it is: the page's opening was 0.43 by 0.65 (half sizes) with its brim at 1.01, and "Tuned" has the same.
- **Spill on the page:** two bundles and four sticks, from 1.7 m before the cart's middle to 0.7 behind it, 1.05 to a side at most.
- **Knocked off:** turned 24 degrees, leaning 9 to the right, near end 5 down, 0.12 aside, wheels 0.24 under the rails' top. The page showed this pose with a *heap*; overflowing in it is not drawn, only measured: it closes its track at every lean up to 60 degrees and leaves 0.54 m to a cart in the next lane that leans toward it.
- **Colours** on the page are sRGB (stick 0.78, 0.16, 0.11; band 0.20, 0.18, 0.17; fuse 0.80, 0.76, 0.66). `CartStyle`'s are linear: convert.

## What a wrong build would come from

1. **The cart copied instead of shared.** Build it from the live `CartStyle` (`build_tub`, `build_wheel`, `tub_box`), and size the load by the tub. The user goes on tuning the cart and may want variations; they asked whether that means a second pass at the TNT cart. Built this way it does not.
2. **Moving what is there.** `lines/dead.rs` and `in_way::laid` draw from shared random streams. One more draw in them moves lines and obstacles that the user has ridden, and changes the marks of the mines. Give the TNT cart a stream of its own. *Proposed, not tried:* choose it after everything else, in place of some bare boulders and plain stops. A plain stop's short way has only 3 m of track behind it.
3. **A stop that comes back.** `Closed::Boulder` has `warned`; the TNT cart has no such thing. `in_way::fair` turns what is hidden or lies on a bridge into a plain stop. That is fine: then there is no TNT there.
4. **On a bridge.** The spill lies on the ground, so ask for ground under it, as a boulder does (`grounded`).
5. **Its rails are whole.** A boulder mangles them (`Mangled`, `boulder_rail`); a cart does not. The crash is where the cart's front meets the tub's near end, not a `reach` before it. A knocked-off cart begins elsewhere: take its own near end.
6. **Riding through the spill.** What lies before the cart is passed before the crash: nothing on a rail's head, nothing as high as the player's tub floor (0.355). Beside the track, stay clear of the next lane's wheels too.
7. **Seen too late.** The rule stands: an end is seen a bit before one must choose (30 m before a dead end's switch, `STOPS_AT` 40 m in the lanes). The test asks only for a clear line of sight, not for light, and bare boulders are hardly seen in the mine. From the sketches (their light is an estimate) the red heap shows small at 40 m and is a few dots at 76 m. The bulbs may help, but in December only: take the pictures with and without them (`christmas_lights_on`). If it shows badly, tell the orchestrator with pictures; invent no sign or lamp.

## Where it goes

| Step | Where |
|---|---|
| A kind of its own beside the boulder | `track/sheet.rs` (`Closed`, `Stop::hazards`), `track/graph.rs` (`BlockKind` and its names), `tester_notes.rs` (the name in a note) |
| Laid by the seed | `mine/in_way.rs` (`laid`, `fair`), `mine/lines/dead.rs` |
| Shape of the load and spill from seed and place, free of Bevy | a file of its own in `minecart_gen/src/`, as `rocks.rs` is for boulders |
| Drawn | `plugins/in_way.rs` (`Lying`), `plugins/place.rs`; lights with `CartLights::spawn_on`, as `runaway.rs` does |
| Crash | `minecart_sim/src/lib.rs` (`DerailCause` and its phrase). The wreck hits what is drawn (`in_way::rocks_near`, `rock_for_wreck`). The TNT cart stands still in the wreck, as a boulder does |

Draw the load as one mesh a cart, not an entity a stick: the page's is about 1,750 faces. No place may come late because of it.

## The steps

1. One cart in one known place, on its rails and knocked off. Take a picture from where the page's `near-over` was drawn (eye -4.0, 2.5, -5.4, looking at 0, 0.45, -1.35, 44 degrees up and down) and hold the two side by side. "Exactly like" is the measure.
2. Laid by the seed, with the checks. Extend the boulder's: `tests/in_way.rs`, `tests/dead_ends.rs` (both in `minecart_gen`), `minecart_sim/tests/in_way_cart.rs`, `plugins::in_way::tests`. New: the same seed gives the same carts and spill, another place another spill; no TNT cart has a stop before it; the knocked-off cart leaves the next lane free; every line and mark of the mines is as before. A check counts once it has been red on a planted fault.
3. Pictures from the seat at 40 m and 20 m, before a switch and in a lane, looked at by you.
4. **`ride-endless-tnt.cmd`** in your folder, not in git, with its own copy of the game in `target/ride/tnt/`. Model: `X:\Games\minecart-wall-and-floor\ride-endless-walls.cmd`, whose mine is chosen so that the new thing comes early. The opening lines say how often it comes, where the first one is and which lean leads to it. Ride it hidden for ten minutes first, and hidden once into a TNT cart on its rails and once into one off them.
5. The file and the pictures to the orchestrator. **Nothing lands before the user has ridden it.** With the landing: `SPEC.md` 7.2, and the features.txt line, which the orchestrator asks the user about.

## Whose files

- **Yours:** what the table above names.
- **`mine/lines.rs`, `lines/find.rs`, `lines/links.rs`, `mine/rock/`, `mine/mod.rs`: hands off.** Branch `wall-and-floor` changes them, is not on main, and the user is judging it.
- **`tester_notes.rs`, `plugins/mod.rs`, `main.rs`:** `tuning-panel` has changes there that are not landed. Keep yours to a line or two.
- `site/`: nobody's without the user's word.

## Read now

1. This file.
2. `scripts/obstacle-sketch-2.py`, the functions named under "The look", and `near-over.png` and `near-off.png` once you have made them.
3. The top of `crates/minecart_gen/src/mine/in_way.rs`, and `laid` and `fair` in it; `crates/minecart/src/plugins/in_way.rs` down to its tests.
4. `notes/PROCESS-gaia.md`, "Building" and "The user plays on this machine".

**Look up when you get there:** `notes/rounds/mine-obstacles.md`, "Handoff to `mine-obstacles-c`", for the commands (checks, `--views` pictures, the hidden ride) and "How it hangs together". Its folder is gone, and with it the tools it names under `target/keep`; `quietride.ps1` and `gsum.sh` are still in `X:\Games\minecart-wall-and-floor\target\keep\tools`: copy them, change nothing there.

## Always

- The user comes first on the PC: while their game runs, build and run nothing. Never a game without `--hidden`.
- Questions go to the orchestrator (`.\scripts\tell.ps1 orchestrator "<text>"`), and so does anything here that turns out wrong.
- When your memory is summarized for the first time: come to a clean point, write where things stand at the top of this file, commit, and say so; a fresh pane goes on.
