# `mine-2`: rock and timber

## Hand-off to `impl-mine-2` (written by `impl-mine-1-b`, 2026-12-24)

You take over the folder `X:\Games\minecart-impl-mine-1` and its branch `impl-mine-1`, on the user's word, with **Opus 5.6 at high effort**. The Start Menu's "(mine)", "(twists)" and "(hops)" start this folder, so it stays. `faults` builds beside you: one heavy build at a time where you can.

The new mine's tracks are done (`notes/rounds/mine-1.md`) and used by nothing in the game. This round digs the rock round them, holds them up with the game's own timber, and ends in **the user riding slowly through one place in the game**. `mine-1`'s last ride, through a rough stand-in cave, was left out for this one (*"yes agreed. skip the temp cave"*). Goal, what it builds and when it is done: `notes/PLAN.md`, `mine-2`.

**Read now:** `notes/PROCESS.md`, Phase and Next step in `notes/STATUS.md`, `notes/PROCESS-gaia.md`, the grill skill, `mine-2` in `notes/PLAN.md` and in `notes/OPEN_QUESTIONS.md`, and this page. The rest is named where it is needed.

**First the grill: the look of the rock is the user's.** Of the films' rock: *"they "look" awful, but I think you know that (like the way the switches meet, the rock, etc)"*. Of the same films: *"The vibe and the mystery and the spaghetti and the busyness... it's all there ✨ and it's perfect"*. So the character stays and the look goes. Ask with pictures to look at, in plain words, one dialog a round; they judge by looking, not by counts. Open besides: what is in `notes/OPEN_QUESTIONS.md`, `mine-2`.

**Before any picture, the greatest risk:** run the game's own support chooser over ten places and see how much track nothing holds. The films counted rock up to 4.2 m under the rails as ground, the game counts 1.8 m.

**What must hold, in the user's words or picks** (look up: `W-requirements.md` 12, 16, 37, 39; DECISIONS 2026-12-23 and 24):

- The track is always held up. Nothing hangs from the roof. *"we can always make more support types or adapt the supports in various ways"*.
- *"I think at least 1/4 to 1/2 of the time you should be in a big hollows (that can be a hard requirement)"*. Count what is seen from the cart; counted by a place's outline it comes out nearly twice too high (44 percent against 24).
- Rock that carries track goes on down below it about as far as the tallest trestle is high.
- **No more of anything further down** (2026-12-24): *"the player will be streaming terrain faster as well as the terrain having more triangles"*. The budget is 500,000 triangles in view.
- The four kinds of place can be told apart from the cart: the user named eight of eight in stand-in rock. Show them again without names once the real rock is in.
- A way back into a cave lower down, now and then: "The tall cave" in `mine-1.md`. It is this round's to dig; the way to do it and what to settle is written there.

**What the tracks need from the rock:** shafts and chasms keep their middle free of track, so it can be dug out; a jump needs its roof raised and no rails over the gap; a slalom was meant to weave round pillars, a zigzag to go down a cave's wall, a knot to lie in the open (the user rode all three in plain tunnel); lanes lie 2.7 m apart, two or three under one wide frame; a closed lane (`Dug::stops`) is only a place in a list and needs its rockfall or barrier and its red lantern.

**Where things are:** `gen/mine/`: `Places::new(seed).dig(id, &Settings::default())` gives a `Dug` with its lines, lanes and stops. A place takes 3 to 11 s to work out, 38 at the worst, so not while riding. The stand-in rock and the film maker: `notes/rounds/places/` (`new-mine/through.rs.txt`), which this round deletes when the game draws the same. Supports: `gen/supports.rs`, `gen/choose.rs`, and `gen/chain.rs` for those that hand over.

**The same mine on every machine:** the tracks are, to the last digit (`mine-1.md`, last section). Rock must be too: use `crate::maths`, not `.sin()`, in anything new that decides what stands where, and add its mark to `the_same_mine_on_every_machine`.

**Left over from `mine-1`, not this round's unless it is easy:** in `mine-1.md`, "What is not in it".

# As built

## The rock, first dig (`impl-mine-2`, 2026-12-24)

`gen/mine/rock.rs` and `rock/dig.rs`: the hollows are dug round the finished lines in lumps of 4 m, as in the films (`places/test-mine/dig.rs.txt`), then made into rock on the game's own grid (0.8 m), with every line's drift, a bed of rock where ground is close under it, and room kept clear. One source answers the mesher and the supports. Rock that hangs in the air is taken away corner by corner (`Rock::settle`).

- **The greatest risk, counted before any picture** (`examples/rock.rs`, seed 3, ten places 200 to 350 m down, 36 km): dug once, the game's own supports leave **9.1 percent** of the track to nothing, 14 in caverns. The place is then dug again with the ground left where they found nothing: **0.8 percent** after a second dig, 0.6 after four, with as much rock face open as before.
- **How much looks big from the cart** (over 26 percent of the picture further off than 20 m, the rider critic's rule; eight places, by metres of track, not by rides): 13 percent at the films' digging size (`--out 62`), **26 percent at 90** (caverns 43, chasm 22, shaft 23, tunnel grounds 0), with 1.9 percent of the track held by nothing after two digs. Not settled yet.
- **What it takes:** a place's rock 8 to 30 s with several at once on this PC, after its lines; far too slow to do while riding, and not looked at yet.
- **Three looks to choose from** (`Look::LUMPY`, `LAYERED`, `BROKEN`): `screenshots/mine-2/index.html` (not in git), pictures by `examples/rock_view.rs`, the headless camera with lamps along the tracks.
- **Seen and not mended:** long beams laid as one wide fan of planks inside a tight bend; crumbs of rock beside the track where a hollow's floor meets the room kept clear.

## Two jobs from `impl-mine-1-b`, after the user's grill (2026-12-24, on the user's yes after a retro)

Neither is urgent and neither goes before the grill about the rock.

1. **Split `gen/mine/lines.rs`** (2,026 lines). Suggested seams: finding one line, the links between lines, the checks. Moves only: `the_same_mine_on_every_machine` stays green with its numbers unchanged.
2. **One film command in the project**, when films from the cart are needed again: in git where the next pane finds it, saying plainly when ffmpeg is missing (it is not on this PC's path in Git Bash today). `examples/rock_view.rs` already draws the new rock from the cart, one still at a time; it takes the place of the text copy `places/new-mine/through.rs.txt`.

Beside this round comes `env-retro-5`, in its own worktree: `check.ps1`, `.gitattributes`, the CI workflow, PROCESS, and a clippy rule against the system's `sin` and `cos` in `gen/mine` and the track code it uses. It says so before it touches a Rust file. **For that rule and for "the same mine on every machine":** `mine/rock.rs` reads its frames through `track::eval_samples`, which turns between two samples with glam's `slerp` (`track/graph.rs`, `interpolate`). That file is not under the rule, so clippy will not name it: this round has to mend it for the rock. The rock's own files call none of the system's functions directly (looked through 2026-12-24). And the rock has no mark in `the_same_mine_on_every_machine` yet.

## The plan after the grill's first answers (2026-12-24)

Decided: all three kinds of rock, by stretches of the mine (`DECISIONS.md`, 2026-12-24). In order:

1. **Bigger caves with nothing unheld**: a quarter to a half of the ride looks big from the cart, and no metre of track held by nothing.
2. **Which kind a place gets**, from the seed and where the place lies, so that neighbours mostly agree.
3. **Within the budget**: triangles in view counted, the slow digging looked at, a mark for the rock in `the_same_mine_on_every_machine`.
4. **Four stills without captions**, one of each kind of place, then one place as a lap the user rides slowly.

## Bigger caves with every track held (2026-12-24)

Counted with `examples/rock.rs` on the same eight places (seed 3, 200 to 350 m down, 31 km), at `Digging::default()`: `out` 110 (was 62), up to six digs (was four). The timings were taken with several counts running at once and while another pane compiled.

- **Held:** every metre in the four caverns, the chasm and the shaft. Left: **10 m in one tunnel ground** ((0,0,2), line 0, 192 to 202), where rock is 1.0 to 1.7 m under the rails and the supports call it off the ground past 1.8 (`choose::ON_GROUND`); digging again does not mend it. (Cause found and mended the same night, see "The chasm and the shaft show again".)
- **How:** nearly every bare stretch was 5 to 24 m of bend with another line close under it, where legs cannot stand and a bridge may cross only 13 m. Where leaving the ground was not enough, a **pier of rock** stays under the rails (12 m wide, 16 m down, `Digging::foot`) and the lower line runs through it in its own drift.
- **Looks big from the cart** (by metres of track, not yet by rides): caverns 38 to 64 percent, chasm 28, shaft 27, tunnel grounds 0; **30 percent of all**, inside the user's quarter to a half.
- **Too much to draw in the worst spots:** rock alone ahead of the cart is over 500,000 triangles at 8 of 80 spots (two of 19 in cavern (0,1,2), six of 36 in the chasm, none of 25 in the shaft); a finer look found 944,000 at worst. Track and timber come on top, uncounted. **Reckoned, not built:** cells twice as wide beyond 64 m leave 2 of 80 over, 507,000 at worst. That keeps the caves' size; the plan's "digging stops at the budget" would shrink them. Seams between fine and coarse rock are the thing to solve.

## Kinds of rock by stretches, and four places without names (2026-12-24)

- **Which rock where** (`Look::of`): spots strewn one to every five places each way draw a kind, and a place goes with the nearest. Counted: 3.8 places on end along 18 rides of 12 places (seed 3), each kind a third of the time (256 seeds). Two tests keep it.
- **Far rock drawn coarser** is tried in `rock_view --coarse 64`: it looks the same, with a few hairline seams where fine meets coarse. Not in the game yet.
- **Lumps beside the track on a sloping floor** are steps of the 0.8 m grid; evening the floor's roughness did not move them. Today's game cuts that floor to a plane and lays gravel on it: carry both over when the rock goes into the game.
- **The tunnel ground's 10 m that nothing holds:** the picture shows another line close beside it at another height. It was not that line: see "The chasm and the shaft show again".
- **A shaft hardly shows from a camera that looks straight ahead.** Its middle is open (about 90 percent of the disc at most levels, no track in it, two shafts), but the pit lies beside the cart and the wall in front. Hence three pictures a place, one ahead and two glancing aside. To the pane's own eye the shaft is the weakest of the four.
- **Shown to the user:** `screenshots/mine-2/four.html` (not in git). Answers: 1 chasm (0,3,3), 2 tunnel ground (1,1,1), 3 shaft (1,1,3), 4 cavern (0,1,1), seed 3.
- **What the user said:** 2 rightly a tunnel ground, 3 (the shaft) taken for a chasm, 1 (chasm) and 4 (cavern) not told apart; *"Nothing looks wrong ... looks great"*. So the kinds have to be made to show again and shown once more without names (the next section but one).

## The first place to ride: the tangled cave (2026-12-24)

Place 4 of the page without names, (0,1,1) of seed 3, in the real game as a lap of three legs: two lines through it, then one over two switches. 1,718 m, 42 percent looks big from the cart (the hard quarter, counted by a ride for the first time).

- **To start it:** double-click `cave.cmd` (or `chasm.cmd`, `shaft.cmd`) in this folder (not in git; they start `target\cave\minecart.exe`, a kept good build, so a pane can go on building). Digging takes 7 to 10 seconds on a quiet PC before the window opens. Anywhere else: `play.ps1 --place cave`, or `--place i,j,k --over <lines>` for any place of `--seed`. Time runs at 0.6; Z and X change it, or the mouse wheel, or LB and RB. (It was minus and plus only: the user's keyboard has neither. Give letters for anything the user has to press.)
- **Stand-ins the user should hear about:** a fork is ridden through, not chosen; a timbered doorway joins the end of one line to the start of the next; the lamps; the light is the game's own, so darker than the pages' pictures, which had a lamp at the eye.
- **How it is made:** `gen/mine/ride.rs` lays the lap over whole lines and stands the place twice, for the line the cart is on and for the next (`Ride::stands`); `gen/mine/dress.rs` says what stands along a line (gravel, cribs, lamps, timber); `gen/mine/rock/far.rs` the rock in three sizes of cells (from 52 and 112 m on twice and four times as wide), with skirts so that no light shows between them; `app/place.rs` draws it all and follows a wreck with rock, `app/views.rs` takes pictures from any spot.
- **Kept by a test** (`gen/tests/place_lap.rs`, two laps and a restart): the place lies under the rails at every metre, its rock is open for cart and eye, every metre of track is held, no timber stands in a cart's way. Each seen to fail on a planted fault.
- **Without a window:** `--hidden` with `--bot --shot-s ...` or `--views ...` runs the real game while someone else is at the PC. This is the way to look at anything new here.
- **Smoothness on this PC at 4K** (RTX 4060 Ti): 170 to 190 frames a second on average, 90 and up in the worst hundredth. **The lamps are nearly all the cost, not the triangles:** 268 with no lamps at all, 85 to 115 before far lamps were given a smaller patch (`LAMP_FADE`).
- **Triangles:** rock ahead of the cart 744,454 at worst; 162 of 271 spots over 400,000, against the budget of 500,000 with track and timber. Not solved.
- **Paint:** the dirt on the rock now goes by its slope over two cells, not face by face (`Rock::colour`): even slopes had come out as a chessboard of brown tops and grey sides.
- **Seen and left:** dots where one size of rock fades into the next; one framed support passes close to the eye (815 m on the HUD); a wreck is lost from sight for a moment when it falls behind an edge.

## The chasm and the shaft show again (2026-12-24, night)

- **Why they did not, tested:** the caves had been made bigger by digging every kind out to 110, where the films the user named rightly were dug to 62 (60 is a place's own outline). Then 54 percent of a chasm's hollow, 70 of a shaft's and 77 of a cavern's lay outside its outline: one wide cave each. Besides, a ride through a chasm is only a fifth in the crack itself, mostly straight across it; and a shaft's wall stood 8 m behind its winding tracks, out of the brackets' reach, so ground stayed standing under them, 16 m deep, in front of the tracks below.
- **What a place is dug to now** (`rock/shape.rs`; the settings are in `Digging`): a cavern and tunnel ground as before. A shaft and a chasm keep to their outline (`walled` 66), their middle is dug out first (`core`), what a track needs of it stands as a pillar down to the floor, and they close in over 24 m past their own height, so there is no flat floor and no roof to be seen (`tail`). A shaft's wall stands 3.5 m behind its tracks (`behind`). A chasm has a **side crack along every line that leaves it**, to one side of the rails, narrower and lower the farther off, 110 m long (`along`). Tried and left out: a chasm only as wide as its tracks need, which changed nothing one could see.
- **Counted over 128 places** (seeds 3 and 8, 317 km of track, `examples/rock_seen.rs`, by rides): **31 percent of a ride looks big** (caverns 47, chasms 36, shafts 23, tunnel grounds 0) and **nothing is unheld, 0 m**.
- **The last bare metres**, the old 10 m in tunnel ground (0,0,2) among them: where a track leans near 45 degrees, the room cut free under the rails went from under the ties' low ends, to 1.8 or 1.9 m, just past what the supports call ground (1.8). That room now narrows to the ties and ends at the floor. On level track it had cut a groove under the gravel, 0.46 m deep as a rule.
- **No rock lower than 3.5 m over the rails** in any line (it was 2.6 m in a drift, and another line's bed reached down into it).
- **Two more places to ride**, both of seed 8: `--place chasm` ((2,2,1), 1,367 m, 54 percent looks big) and `--place shaft` ((0,3,1), 1,721 m, 43 percent), two lines each. The list is `NAMED` in `gen/mine/ride.rs`, shared by the game and the test, which goes over every place on it. New in the test, each seen to fail: no rock under 3.45 m, and the middle of a shaft or a chasm four fifths open.
- **Tools:** `rock_seen` (what a rider sees, kind by kind, and every place with bare track), `rock_cuts` (plans and cuts of a place, the best way to see its shape), `rock_laps` (which lines of a place make a good lap). All take the settings by name: `--digs "/out=62,walled=62"`.

## Digging is four times quicker (2026-12-24, night)

- **The rock of a place takes 2.2 s on average, it was 9.3**; at worst 7.1, it was 20 (48 places of seeds 3 and 8, with other work running). The rock, what holds the tracks and every drawn triangle came out the same in all 48.
- **How:** the order in which the lumps are taken is worked out once a place, not once a dig, and on every core (`dig::Order`); lumps that are plainly rock or plainly open are settled whole (`Rock::far_from_it_all`), and the mesher skips them (`Rock::all_about`); where two lines meet is looked up only for lines that do meet (`Rock::shares`).
- **Kept by a test**, seen to fail on two planted faults: `what_is_skipped_is_all_rock_or_all_air`.

## The first ride (the user, 2026-12-24, 23:05 to 23:20): nine notes

They rode the tangled cave, the chasm and the shaft. Their words are in `DECISIONS.md` (2026-12-25). The spots, in metres as on the HUD (a track's own `s` is 20 more):

| Where | What they noted | What the pictures show |
|---|---|---|
| cave 1,832 | details flicker as they come into view, *"but it's not z-fighting"* | to be found; the cave ahead, 25 to 60 m off |
| cave 1,880 | rock over the track behind is unsupported, frames touch no rock | a slab of rock overhead; single timber sets in the open |
| cave 2,413 | rock feels unsupported | a thin flat slab on a few thin pillars, one bit hanging |
| cave 3,514 | *"rock unsupported by frame"* | a flat slab across the track, the timber set stands beyond it |
| chasm 884 | maybe the lighting causes the flicker | |
| chasm 1,483 | camera stuck; rocks float overhead | a box of rock standing out at the side, a thin fin in the roof |
| chasm 3,322 | the rule: rock is held above as it is below, and is rounded, or flat with timber | a square overhang with nothing under it |
| shaft 2,092 | rocks too thin | thin columns and slabs between the track and the open shaft |
| shaft 2,215 | ties go into the timber supports | the plank floor of a tight bend, ties sunk into it |

**Where the rock overhead comes from:** where one track runs close over another, the upper one keeps a pier of rock under its rails and the lower one tunnels through it. Nothing looks after the rock *above* a track: how thick it is, what it hangs on, or its shape.

**The camera** is `impl-camera`'s (`notes/rounds/camera.md`).

## Handed over (2026-12-25, noon)

The user asked for one pane that only talks with them and directs the others. That is `orchestrator` now; what `impl-mine-2` coordinated went to it (`notes/orchestrator.md`). **The round is not finished:** the user's comments after the second ride (DECISIONS, last section) are about this round's rock and its tunnels. What is open here is given out by the orchestrator, to a fresh pane rather than to this one, whose context has been summarized fourteen times.
