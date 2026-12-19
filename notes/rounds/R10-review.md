# R10 review (pane `review-r10`, 2026-12-18 night)

The user, 2026-12-17: "open a fable herdr pane and have it review your code. Do a full code
review, and any obvious fixes or optimizations should be made [...] I'd also like to come up
with some realism or consistency checks in the review. I'll come back in the morning to test
and review."

## Morning report

- **Reviewed:** every commit after `248932d` up to `f7fc0d7` (the R10 fix round, Parts A to D:
  the gravel bed and its clear zone, timber dressing, the 3 m hall zone, the hitch work, world
  halls). The `code-review` skill ran at high effort on the whole range, then I read the
  density, halls, ballast, timber, frames, track and terrain code myself.
- **Fixed, nine commits, each through the gate** (fmt, clippy, tests): five bugs you could
  have seen in play, one latent one, one optimization, one dead-code removal, and the realism
  checks. Nothing you decided was changed and the switch code was not touched.
- **To look at in the play-test** (what changed on screen):
  1. A track that runs through *another* track's hall (the other branch of a fork) now gets
     hall lamps on the trestle bents (it had tunnel wall lamps hanging in the air), and the
     hall's rock is now always drawn around it (it could stay missing after the fork).
  2. Trestle posts: each post now reaches the ground under itself. Before, 10 to 30 % of
     the bents had one foot in the air.
  3. A wall lamp is left out where there is no wall beside the track.
  4. The 3 m clear zone in a hall now follows the rails where the hall wanders sideways.
- **Not fixed, needs your decision** (findings 5, 6 and 7 below): a track that passes through
  a hall's air close to its wall is still dressed as a tunnel, with a gravel bed or tall crib
  stacks over the drop; the gravel's edge hangs 0.3 to 0.6 m over the dirt on about one
  stretch in ten; trap dead ends can now end inside a hall.
- **Merged:** main was marked "Overnight parts done", so `review-r10` (with main merged in)
  is pushed to main on both remotes and the checkout in `X:\Games\minecart` is built from it.
- **No game window was opened.** Everything here is from headless tests and measurements.

## After the morning answers (2026-12-18)

The user: finding 5 "agreed but I don't think gravel would ever be good for this", finding 6
"yes try it", finding 7 "yes we can try removing dead ends from halls". Decisions and the
assumptions taken are in `notes/DECISIONS.md` (2026-12-18 morning).

- **Finding 5, built.** Rails in a hall's air are on a trestle, never on gravel
  (`HallMap::dress_hall`, `minecart_gen/src/halls.rs`); a crib stack is at most 1.5 m tall and
  a bent stands in where the ground is further down (`CRIB_MAX`, `crib_too_tall`,
  `minecart/src/plugins/ballast.rs`); the bed ends 2.5 m before a hall's first bent
  (`MOUTH_BACK`). Five seeds to 3 km: beds over a void 25 probes before, 0 after; crib spots
  over a drop of more than 1.5 m (26 probes, up to 9.3 m) now get a bent.
- **Finding 6, retracted: it was my measuring error.** The ground probe snaps to the 0.8 m
  lattice and read up to 0.6 m low under a bed, but the mesher cuts the bed's floor exactly.
  Measured on the rock field itself: solid 1 m under the rails at every full-bed probe (6 264
  of 6 264) once finding 5 was fixed. Nothing was filled.
- **Finding 7, built.** A Trap's rails never end in a hall or within 25 m of one
  (`SpaceLayout::allows_dead_end`, `minecart_gen/src/space.rs`; the planner tries the drawn
  length, then 68 m, then 90 m, else draws the branch again without a Trap). 64 seeds: Trap
  branches 120 before, 101 after; buffer stops 8 before, 6 after. The planner goldens changed
  for seeds 1 and 7: layouts differ from the first affected switch on.
- **Checks:** the two ignored tests are now real and in the gate
  (`realism_the_bed_lies_on_ground`, on the rock field; `realism_cribs_are_short`), and the
  planner's open-span test asserts no Trap ends in a hall.
- **Found on the way** (parked in OPEN_QUESTIONS): a second hall of a span that starts in the
  middle of the span begins at full size with a round end reaching about 15 m back.

The sections below are the report as written in the night; findings 5, 6 and 7 there describe
the state before these changes.

## What was fixed

| # | Commit | Severity | What | Where |
|---|---|---|---|---|
| 1 | `a9d9bb1` | visible | A track inside another track's hall got tunnel wall lamps, and its bents and lamps were counted from the chunk's edge instead of the hall's end (`open_kind` never answered "cavern" for it, and its runs were clipped to the window asked). The runs are now found once over the whole piece. | `minecart_gen/src/halls.rs:459` (`runs_inside`), `:582` (`open_kind`) |
| 2 | `6bf7154` | visible | The hall's 3 m clear zone and the cart's envelope test were shifted by the hall's sideways offset (`x + n.x_off`), so in a hall that wanders the zone was beside the rails, not around them. | `minecart_gen/src/density.rs:1284` (`carve_sd`), `:1442` (`classify_among`) |
| 3 | `2e0a10d` | visible, rare | Leaving a hall or sky cut the pills go from 2 m apart to 0.5 m apart, and one slab of track had no pill's straight part over it: rock in the cart's envelope (1 hit in 118 seeds: seed 17, s = 2024). | `minecart_gen/src/density.rs:833` |
| 4 | `de35f70` | performance | Track chunk builds 22 % cheaper, see the numbers below. Same meshes. | `halls.rs:515` (`Opens::timbered`), `density.rs:1534` (`wall_hit`) |
| 5 | `be482bb` | visible | Trestle posts: one ground height under the rail centre was used for both feet. Each foot is now probed (`bent_feet`), the sill lies on the lower one. | `minecart/src/plugins/timber.rs:109` |
| 6 | `9693e38` | visible, rare | A wall lamp was hung at the greybox wall's place when the field found no rock within reach (seed 13466426571386268339, s = 770). | `minecart/src/plugins/track.rs:1046` |
| 7 | `e061a5c` | dead code | `FootLine`'s per-metre probe heights, their interpolation and `FOOT_PROBE_SPACING` were never reached since the clear zone replaced Part A's probes. Removed. | `minecart/src/plugins/ballast.rs:188` |
| 8 | `295b6e2` | visible, rare | The bed's joint at a piece's end depends on the next piece, but the planner keeps 250 m planned and meshes reach 260 m: a last chunk could be built before its piece had a child and keep a blunt bed end. It now waits for the child, a dead end, or 200 m. | `minecart/src/plugins/track.rs:199` (`end_joint_known`) |
| 9 | `fa8f69a` | visible | A piece inside another track's hall listed none of the hall's rock chunks. When the hall's owner was the fork branch you did not take, its requests died and the hall stayed unmeshed around you (seed 14519638718076575443, right branch of fork 23, s = 2140). | `minecart_gen/src/density.rs:586` (`asks`), `:699`, `:1149` |

The merge of main (`7297150`) kept Part D's per-segment cache of hall stretches and fills it
from fix 1's whole-piece runs.

### Optimization numbers

Measured with the new bench `track::tests::bench_track_chunk_builds` (ignored; seed
13466426571386268339, 3 km, 167 chunks, main-thread mesh building only):

| Part | Before, average (worst) | After, average (worst) |
|---|---|---|
| Whole chunk | 2.22 ms (4.29) | 1.74 ms (3.58) |
| Ballast bed | 0.32 ms (2.39) | 0.04 ms (0.38) |
| Bed timber (stringers, cribs, bents) | 0.76 ms (2.46) | 0.54 ms (2.35) |
| Lamps | 0.065 ms | 0.030 ms |
| Sets | 0.054 ms | 0.029 ms |
| Ties | 0.61 ms (1.19) | 0.61 ms (1.35), unchanged |

After merging main: 1.72 ms average, worst 3.89 ms. The bed asked "is this piece on timber"
for every ring, and the answer scanned every sample of the piece; it is now remembered per
piece. The ground and wall probes march in 0.1 m steps over a 0.8 m lattice; they now remember
the last two lattice points. What is left is mostly ties (0.6 ms) and the crib ground probes.
Not measured in a running game.

## Findings not fixed (your call, or not obvious)

Numbered for reference from the ignored tests.

5. **A track in a hall's air near its wall is dressed as a tunnel** (design).
   `minecart_gen/src/halls.rs:353`. A second track counts as "inside" a hall only with a full
   tunnel section plus the hall's roughness to spare (about 6.75 m from wall and crown) and
   where the hall is at least half open. Closer than that it is "near": it gets its own
   tunnel carve and tunnel dressing, but the tunnel has been swallowed by the hall's air. So a
   gravel bed lies over nothing (25 of 6 324 bed probes in five seeds, e.g. seed
   14519638718076575443 s = 731 to 736, seed 7 s = 952 to 954) or cribs are stacked 2 to 9 m
   high (71 of 14 752 crib probes; the same happens on the last metres before a hall's mouth).
   Sketch: decide bed, crib or bent from the ground actually found under the rails (more than
   about 1.5 m down: a bent) instead of from the hall test. That changes what you see, so it
   is a decision. Tests waiting: `realism_cribs_are_short`, `realism_the_bed_lies_on_ground`.
6. **The gravel's edge hangs over the dirt** (visual). `minecart/src/plugins/ballast.rs:155`.
   The bed's foot is 0.78 m under the rails on the clear zone's flat floor, but the zone only
   removes rock: where the tunnel's own floor is lower (1.1 to 1.4 m down, 1.5 m out from the
   centre) the shoulder ends in the air. 657 of 6 324 probes, about 10 %. Two ways: fill rock
   up to the plane under the bed (the field), or give the shoulder a skirt down to the dirt
   (the mesh). You are still judging the gravel, so I left it.
7. **Trap dead ends, buffer stops and rubble can lie in a hall** (design).
   `minecart_gen/src/space.rs:312`. Since forks are allowed in halls, a stub or a Trap's dead
   end can end over a hall's floor: the rubble pile is placed on a floor far below and the
   buffer stop stands on tall posts. Not measured. Sketch: keep dead ends out of halls like
   sky cuts do, or build the stop on a bent.
8. **Inside a hall but 2 m over its floor** (not reproduced). `halls.rs:356`. The review
   suspected rock in the envelope for a track just over the floor's roughness. 118 seeds to
   3 km show none, and `no_rock_in_the_carts_way_on_any_branch` now guards it.
9. **A stub cut short could change from bed to timber** (latent). `density.rs:145`.
   `segment_timbered` looks at every sample, so cutting a piece could flip the answer after
   its rock was carved. No flip in 24 seeds; `a_cut_stub_keeps_the_carry_it_was_carved_with`
   guards it.
10. **Small things, not changed.** `HallMap::seen` and the halls themselves are never
    forgotten (`halls.rs:127`; a few kilobytes per kilometre). `changed_since` can miss a box
    if two changes share a version when the list is trimmed (`halls.rs:202`). `forget_before`
    takes a pill out of one grid cell though it is filed under several (`density.rs:941`; the
    pill is marked dead, so only memory). `SpaceLayout::open_spans` walks from s = 0 on every
    call (`space.rs:248`; the cost grows with distance travelled). The apron (width 0) and the
    gravel tint (reach 0) are unused by default but are sliders you decided to keep.
11. **Track chunks on the main thread** (already parked by fix pane 2): still 1.7 ms average,
    3.9 ms worst per chunk after this review. Moving them to the task pool is the real fix.

Determinism: nothing found. The field and the chunk meshes do not depend on build order
(streamed equals replayed, tested), fix 9 adds chunk requests but changes no field value, and
`minecart_gen` and `minecart_sim` still have no Bevy dependency.

## Realism and consistency checks

### Added (run in the gate)

| Check | Catches | Test |
|---|---|---|
| No rock in the cart's way | rock in the clearance envelope on every branch, stub, hall and sky cut; six seeds to 3 km, `MINECART_SEEDS=n` for more | `minecart_gen` `terrain_tests::no_rock_in_the_carts_way_on_any_branch` |
| Every piece asks for the rock around its rails | a hall or tunnel left unmeshed | `terrain_tests::every_piece_asks_for_the_chunks_around_its_rails` |
| The hall's clear zone follows the rails | rock within 3 m of the track in a wandering hall | `terrain_tests::the_hall_clear_zone_follows_the_rails_where_the_hall_wanders` |
| A cut stub keeps its carry | bed drawn over a timber-carved floor or the reverse | `terrain_tests::a_cut_stub_keeps_the_carry_it_was_carved_with` |
| Hall runs do not depend on the window asked | bents and lamps off their spacing at chunk edges | `halls::tests::the_runs_inside_a_hall_do_not_depend_on_the_window_asked` |
| Trestle posts stand on the ground under them | floating posts | `minecart` `realism_tests::realism_trestle_posts_stand_on_the_ground_under_them` |
| Bed and carve agree; no bed is steep or banked | a bed on more than 4° of grade or 12° of bank; a bed over a dropped floor | `realism_tests::realism_bed_and_carve_agree_and_no_bed_is_steep_or_banked` |
| No bed and no set on a trestle | gravel or tunnel sets in a hall | `realism_tests::realism_no_bed_and_no_set_on_a_trestle` |
| Hall lamps stand on the bents | lamps off the bents, or wall lamps in a hall | `track::tests::hall_lamps_stand_on_the_bents_whoever_owns_the_hall` |
| Wall lamps hang on rock at their spacing | lamps off the 14 m spacing, floating off the wall or buried in it | `track::tests::wall_lamps_hang_on_rock_at_their_spacing` |
| A last chunk waits for the next piece | a blunt bed end at a joint | `track::tests::a_last_chunk_waits_for_the_next_piece` |

### Added but ignored (they fail today and state how it should be)

Run with `cargo test -p minecart --bin minecart -- --ignored realism --nocapture`.

- `realism_the_bed_lies_on_ground` (findings 5 and 6).
- `realism_cribs_are_short` (finding 5).
- `realism_measure_supports` prints today's numbers per seed.

### Proposed, with a sketch

- **Dirt over the gravel, as drawn.** `no_dirt_over_the_ballast` tests the field; a stronger
  check meshes the chunks around a bedded stretch and asserts no rock triangle lies above the
  bed's top inside its half width. Costs about a second per seed (meshing).
- **Set posts on the floor.** For every set (`frame_at`), probe the ground under each post as
  `build_frames` does and assert the post's foot is in rock and its top is under the crown by
  at least the cap's thickness. Needs the post positions exposed from `frames.rs`.
- **Cribs sit level and on rock.** Same as the trestle check for `crib_under`: the lowest
  course under the ground found, the stack no taller than a limit (finding 5 decides it).
- **Camera never in rock or in the cart.** The note camera has a test
  (`the_note_camera_stays_out_of_the_cart`). For the chase camera: replay a bot run headless,
  step the camera rig, and assert `density_smooth` at the eye is air and the eye is outside
  the cart's box at every step. Needs the rig's update split from its Bevy system.
- **Nothing hangs in the air.** For every prop, rock, rubble pile and buffer stop: the ground
  under it is within 0.3 m of its base (finding 7 would fail it today).
- **A mine would not build it.** Per piece, from the track alone: no set closer than 2 m to a
  switch frog, no lamp inside a set's post, no bent under a gap, ties never under a missing
  rail. Cheap, each a few lines over `chunks_of`.
- **Spacing as built.** Assert bent pitch within 3.5 to 4.5 m and set pitch equal to
  `FRAME_SPACING` across piece joints (the last set of one piece to the first of the next),
  which is where the eye catches a doubled or missing one.
- **A screenshot sweep.** Not headless: the note camera at fixed arc lengths of the two
  play-test seeds, images compared by eye or by a difference threshold after each round.

## State

- Branch `review-r10`, worktree `X:\Games\minecart-review` (can be removed once merged:
  `git worktree remove X:\Games\minecart-review`).
- Gate at the merge commit: fmt, clippy and tests green (app 41 passed and 4 ignored, gen 85
  passed and 1 ignored, sim 34 passed and 1 ignored).
- Wider sweep by hand: `MINECART_SEEDS=60` on the two field checks, clean.

## Play-test notes of 2026-12-18 (07:06 and 11:02 sessions) and the next round's test list

Both sessions ran the build of `512a847` (the 11:02 game was started before `6314c45` was
built at 11:10), so they show the night review's fixes but not the morning's three answers.
None of the notes is built yet; each needs a grilling round first.

| Session, note | Where | The user's words | State |
|---|---|---|---|
| 07:06 n1 | seed 14791267097708112783, 7521 m | "that single frame behind me is floating... we should come up with a smart way to avoid this" | open; `6314c45` moves the bed's end and the dressing near halls, re-check there |
| 07:06 n2 | same seed, 7638 m | "the frame just ahead of me and the one ahead of the other choice ... are probably a bit too far into the cavern/hall and just look odd... they aren't supporting anything, there's no rock above them, and the spot they are touching the ground looks a bit odd" | open |
| 07:06 n3, n4 | same seed, 78 m | "does each transition from timber to ballast have to be a short bent?" / "a single short bent? I'm seeing a lot of those, it makes the tracks feel more segmented ... just something we can chat about" | open, a chat; it is the user's own decision of 2026-12-17 ("the bed's last tie on a short bent") |
| 07:06 n5 | same seed, 860 m | (no text; the derail card over a dead end, meant as a website shot) | `note-05-small.png` is 1280 wide and no full-size file was kept; the site's shots are 1920×1080 |
| 11:02 n1 | seed 7558482994505139838, 543 m | "with the ballast like this I think we want to try making it a bit shorter/less wide at the bottom" | open |
| 11:02 n2 | seed 14830731029443536619, 1098 m | "I made these dead ends as short as possible in the F2 settings, can we make them even shorter?" | open; the F2 slider `trap_len_min` stops at 65 m |
| 11:02 n3 | seed 11355889199125729176, 1990 m | "trestle posts should probably go straight up, not at an angle" | open; `POST_BATTER` 0.12 in `timber.rs` |
| 11:02 n4 | same seed, 2881 m | (no text; a tunnel piece on timber with no bed, a trestle ahead) | open, meaning unknown |

Also in the 07:06 log: `segment 13 (Straight, 60 m) chunk 0 took 10.8 ms to build` (a hitch
candidate; the bench's worst was 3.9 ms).

Test list for the next round (build `6314c45`):

1. A track near a hall's wall, and a helix through its own hall: trestle, no gravel over air.
2. No timber stack taller than about 1.5 m; a trestle frame stands there instead.
3. The gravel stops 2.5 m before a hall's first trestle frame: does the bare stretch look
   right, or too long?
4. No rubble pile or buffer stop inside a hall or within 25 m of one. Do Traps feel too rare?
5. A fork inside a hall: the branch not taken may still end in the hall, rails stopping on
   the trestle. Acceptable?
6. Fork inside a hall, both branches: the hall's rock is there on the branch taken (no
   see-through hall).
7. Lamps and trestle frames at even spacing where a track crosses another track's hall.
8. Every trestle post reaches the ground; none short, none sunk.
9. Wall lamps hang on rock, none in the air (a lamp may be missing where there is no wall).
10. No blunt gravel end at a piece joint; no piece popping in late at the edge of the fog.
11. No rock in the cart's way leaving a hall or a sky cut.
12. Hitches: any stutter while new track appears.
13. Seed 14791267097708112783 at 7521 and 7638 m again (notes 1 and 2), to see what the
    morning build changed there.

## Built from the play-test notes (2026-12-18 midday, grilled; DECISIONS "2026-12-18 midday")

| Commit | Note | What changed | Check |
|---|---|---|---|
| `c06f281` | 07:06 n3, n4; 11:02 n3 | A crib, not a short bent, at a bed-to-timber joint (`ballast.rs`, `JOINT_CRIB_NEAR`); trestle posts plumb under the cap's ends, sill and braces following (`timber.rs`, `bent_feet`). | `the_bed_ends_on_a_crib_at_a_piece_joint`, the trestle realism checks |
| `10ea815` | 07:06 n1, n2 | A set stands only under rock: `frames::set_stands` (roof within 2 m over the cap, floor under both posts within 1 m); sets, girts and post lamps ask it. 11 of 1051 sets dropped in five seeds, all beside a hall. | `realism_sets_stand_under_rock` |
| `3d31105` | 11:02 n1 | Bed foot 1.75 to 1.55 m, clear-zone floor 0.74 to 0.60 m under the rails (side shows 0.36 m, was 0.50 m). | `no_dirt_over_the_ballast`, `realism_the_bed_lies_on_ground` |
| `218132e` | 11:02 n2 | Dead ends from 50 m past the frog (was 70 m): a short Trap's fork piece is cut at the rails' end (`Planner::close_fork_piece`), `PlanParams::trap_floor`, default range 50 to 70 m, sliders down to 50 m. Goldens refreshed (five of seven seeds). | `realism_a_short_dead_end_has_its_own_tunnel` (rock 2.7 to 4.2 m from every rail end, sibling 9.3 m away or more), `MINECART_SEEDS=60` rock sweeps clean |

Not seen in a game window. To test next, on top of the list above:

14. Bed-to-timber joints: a timber stack like its neighbours, no trestle frame; do the pieces
    still show?
15. Trestle posts straight up, also on banked and sloping trestles; sill and X braces sit on
    the posts.
16. No set standing in a hall's air; the tunnel's last set is under rock. Lamps that hung on a
    dropped set hang on the wall instead.
17. Gravel: narrower foot, lower side. No dirt touching the ties, no gap under the gravel's
    edge.
18. Dead ends 50 to 70 m past the switch: the rubble or buffer stop has its own tunnel, the
    other branch does not show through, and there is still time to read the broken track.

## Built from the play-test notes (2026-12-18 afternoon, grilled; DECISIONS "2026-12-18 afternoon")

| Commit | Note | What changed | Check |
|---|---|---|---|
| `5501efd` | 13:01 n3 | The base descent is 4° + 0.8° × ln(1 + distance / 250 m), never levelling off (`PlanParams::pitch_base`). Two seeds planned to 72 km: about 21.5 m/s at 9 km, 22 to 23 at 36 km, 24 to 25.5 at 72 km, top planned speed 30.4 m/s, no forced pieces. Goldens refreshed (every seed moved). | planner goldens, sim golden, the gate |
| `94c6cfe` | 13:01 n4 | No loose rocks: the dead-end pile, the Trap's strewn rocks, the gap debris and the rockfall's boulders removed; a collapse and a rockfall closed by a rock slope (`density::scree_start`, `Plug::scree`). Found on the way: the plug of a stub cut out of a longer piece had a cart-sized hole (a dead pill's envelope stayed air); fixed (`Local::live`). | `realism_a_short_dead_end_has_its_own_tunnel` (23 dead ends in 25 seeds closed within 3 m), 60-seed sweep of `no_rock_in_the_carts_way_on_any_branch` and `every_piece_asks` |
| `26f5931` | 13:01 n1, n2; 12:06 n2 | Rock within 150 m of the cart is meshed even where the planned track's end is near (a helix's foot): replayed on the played build, 42 chunks within 150 m were held at 3,345 m; none on this build. Pad Back discards an open note like B; discards are logged; the hazards line starts 40 m behind the cart. | replay (scratch, not kept); not seen in a window |

The three "hit the end of the rail" deaths (12:06 derails 2 and 5, 13:01 derail 2) are ordinary: the wheels dropped into a one-sided gap and met the rail's end where it resumes. The record listed no hazard because it only listed hazards ahead; fixed above.

Not seen in a game window. To test next, on top of the lists above:

19. The helix after the banked sweeper (the 13:01 spot was seed 5769921899003309763 at 3,345 m, but that seed's layout has moved): rock all round a helix's hall, no grey tube, no see-through hole.
20. Speed deep in a run: about 21.5 m/s at 9 km as before, creeping to about 23 m/s by 36 km. Curves and switches still readable at that speed?
21. Dead ends: closed by a slope of the mine's own rock, no boxes anywhere; a rockfall is a rock slope over the rails. Does a Trap branch still warn you in time without the strewn rocks?
22. One-sided gaps without the debris beside them: still readable?
23. A cut branch you did not take: its tunnel closed by rock just past the last rail, no cart-sized hole in that wall.
24. Notes: Back opens a note, Back again (or B) discards it; Enter, Start or A saves.
25. Gravel: how much of a long run is on gravel at all (OPEN_QUESTIONS: almost none past the first kilometre).

## Built from the play-test notes (2026-12-18 late afternoon, the 14:25 session; DECISIONS "late afternoon")

| Commit | Note | What changed | Check |
|---|---|---|---|
| `3eac9ab` | (asked in chat) | Gravel a second step narrower and lower: foot 1.45 m, side 0.30 m. | the gate |
| `99d145b` | n3 | Gravel up to 8° (was 4°); a piece touching or within 20 m of a hall rides on timber whole (`Segment::near_hall`); a cut stub keeps its carry (`Segment::timbered_before_cut`). Share on gravel, three seeds to 36 km: 48 % (0 to 3 km), 41 % (6 to 9 km), 21 % (18 to 21 km), 19 % (33 to 36 km); before: 11 %, 0, 0, 0. | `realism_the_bed_lies_on_ground`, `a_cut_stub_keeps_the_carry_it_was_carved_with`, the gate |
| `0e8ac04` | (asked in chat) | Mouse pointer hidden in fullscreen unless a menu, the note box or the F2 panel is up. | `the_pointer_hides_in_fullscreen_unless_something_takes_the_mouse`; not seen in fullscreen |
| `8a0e352` | n2, n4 | The "hole": rock touched only by a branch not taken is meshed when within 150 m of the cart. `--showroom-s <m>` (dev) opens the spinning showroom at an arc length. | Seen in a window: nine views at 979 m of seed 16451432316375423808 (`--choose LC`), the grey patch in four of them before, in none after |

How the hole was found, for the next pane: three headless replays said nothing was missing (the sight test in them was wrong); a temporary dump inside the running game (`TerrainState::recs` near the cart, tubes still showing) named the 12 chunks at once. For a streaming bug, dump the streamer's own state before modelling it.

To test next, on top of the lists above:

26. Gravel, second step: foot 1.45 m out (was 1.55 m), side 0.30 m tall (was 0.36 m). No dirt touching the ties, no gap under the gravel's edge.
27. Gravel on slopes up to 8°: does it sit right on a slope, and at the joints to timber?
28. Pieces next to a hall are all on timber: is that too much timber?
29. Halls after a switch: no grey patch or see-through hole in the wall or floor.
30. Trestles of other tracks in a hall (your 14:25 note 1): do their posts reach the ground now?
31. Sky cuts: is the floating sliver still there?
32. Fullscreen: the pointer hidden while riding, back with the pause menu, the score card, a note and F2.

## Built from the play-test notes (2026-12-18 evening, the 15:37 session; DECISIONS "evening")

Every note was traced on a **headless replay of the user's route** (`realism_tests::Replay`: the planner and the field driven the way the game streams them, one letter per switch from the session's log; all 48 frogs of the 21.5 km run matched). No game window was opened.

| Note | Cause found | Fixed? |
|---|---|---|
| 1, 1,988 m, blocks in the sky | An old stub's plug hanging in a canyon's open sky: 165 m3, 56 m over the rails (`density.rs`, `Plug::sd` "rock whatever the carve says") | Yes, `aae1077`: the plug yields to air carved by other live track |
| 2, 5,445 m, things on the track | Rock teeth to 1.1 m on the canyon floor, 3 to 4.5 m from the centre (the 3 m roughness, fading only in the first metre over the floor) | No: the canyon question is open |
| 3, 8,483 m, floating rock at the switch | A blade between the hall and the cut branch's tunnel 10 m beside it, 8,464 to 8,472 m | Yes, `aae1077`: the melt (`MELT` 4 m) |
| 4, 19,182 m, the cave regenerated | A hall planned late over the tunnel the cart was in: 900,000 m3 of rock to air within 150 m | Mostly, `dd904e2`: a planner rule, 10 to 3 such halls in 24 seeds |
| Derail, 21,546 m, "hit the end of the rail" | The far end of a one-sided gap (the left rail missing 21,555 to 21,565 m): an ordinary death | Nothing to fix |

Numbers: meshing a chunk 15.2 ms with the changes, 14.8 ms without (the `terrain` example, 189 chunks, within its run-to-run noise). The seven reference layouts are unchanged. Forced pieces stay at zero.

Checks added: `realism_no_rock_hangs_in_the_sky_over_a_canyon` and `realism_no_blade_hangs_between_a_hall_and_the_tunnel_beside_it` (both on the replay), `no_hall_opens_over_recent_track` (24 seeds), a unit test of the smooth minimum. Proposed, not built: no rock tooth over 0.3 m within 5.5 m of the rails on a canyon's floor (waits for the canyon decision); no rock changes within 150 m of the cart when a piece is planned (the replay with the field compared before and after each new piece: exact, but about 10 s a piece).

Tools left in the tests (ignored): `tool_snapshots` writes eight PPM pictures of the rock the game would hold at a spot of a play-test (`SNAP_SEED`, `SNAP_ROUTE`, `SNAP_S`, `SNAP_DIR`), missing chunks in magenta and open shells in red. The 15:37 run's route is `SLRLLLRRRRRLLLLSLLLSLRSSRLSSLRSLLSLLLLLLLRRRLLSL` (48 switches to 21,241 m).

Lesson: three of the four notes were found by sampling the field itself on the replay (floating islands by flood fill, cross-sections, the field before and after one planned piece), in minutes each. The mesh-side tools found nothing here.

Test next:

33. Canyons: nothing hanging in the sky, in any direction.
34. A branch you did not take that runs beside your hall: no blade or curtain of rock hanging between its tunnel and the hall; the tunnel opens into the hall as a ledge or gallery.
35. The rock never changing around you. If it does again, a note there helps: 3 halls in 24 test seeds can still do it.
36. Hall mouths and tunnels near halls after the melt: no new thin floors or see-through spots.
37. Canyon floors still have rock teeth beside the track (not changed, see the open canyon question).

## Built from the play-test notes (2026-12-18 night, the 19:18 session; DECISIONS "night")

Traced on a replay of seed 2770036832998779474 (route `LSSSSR`). The session ran the current build (exe built 19:08, game started 19:16).

| Note | Cause found | Fixed? |
|---|---|---|
| 1, 1,325 m, "some kind of overlap" | The helix's own hall (span 1,588 to 1,678 m, hall pills of 14 to 16 m radius 29 m from the piece leading in) had carved the rock around a gravel tunnel piece; the bed's protected plane stood as a causeway | Yes, `683e0c8`: a helix places no hall |
| 2, 1,463 m, "do helixes inherently cause these problems?" | Yes: turns as little as 8 m apart, a hall 20 to 40 m wide, 13 to 33 m tall, tipped by a bank of up to 25 degrees. 71 % of helixes met a hall or sky cut | Same |
| 3, 2,572 m, the floating switch stand | The floor is 0.9 m under the rails 3 m left and 9.3 m under the centre at the frog (a hall's mouth); the stand was placed at floor height with nothing under it | Yes, `2a304e7`: two long ties |
| 3, "the missing part of the post" | Not identified | No |
| 4, 20,399 m, "messed up behind me" | Not traced | No |

F12 during a note works: `screenshots/shot-004.png` (full size) is the user's website shot.

Numbers: helixes in 24 seeds to 6 km: 113 before; 12 with "no helix within 100 m of an open span" (the first attempt, dropped); 84 with the hall skipped instead, 58 of them across a cavern span. Forced pieces zero; reference layouts unchanged. Check added: `no_helix_owns_a_hall`.

Test next:

38. Switch stands: on two long ties at every switch, none floating, also in a hall's mouth.
39. Helixes: a spiral tunnel all the way, no hall or void around the turns or the piece leading in.
40. Are halls now too rare? (A hall that would have fallen on a helix is skipped.)

## Note 4 of the 19:18 session, traced (env-retro-2, 2026-12-18 night)

*"this area is messed up (behind me)"*, 20,399 m into the run, seed 2770036832998779474. Traced
with the new tool on the commit that was played, `.\scripts\replay.ps1
notes\playtest\2026-12-18_19-18-25 4 -Commit 8fb1ca5` (all 56 switches of the replay sit where
the log has them; on today's code the track leaves the route at the fifth switch: the
generation code changed after the session was played). No game window was opened; nothing
was changed.

What the probe shows, 20 to 30 m behind the cart:

- The cart is on a **Crest** (20,358 to 20,500 m) on a 19 degree descent. The piece owns hall 46,
  whose span starts at 20,398 m, in the middle of the piece.
- **The tunnel comes out high in the hall's wall and the ground falls away at once**: 0.6 m
  under the rails at 20,389 m, 5.6 m at 20,399 m, 19.9 m at 20,409 m; the roof goes from 4 m
  to 19 m over the same 20 m. The hall's own section puts its floor 5.9 m under the rails.
- **The air there is two halls, not one.** Under and to the right of the rails the deeper carve
  is the hall of the Arc at 20,715 to 20,827 m: the same route 300 m further on, curling back
  beside this spot (15 m deep in its carve 12 m to the right, where this piece's own hall is
  8 m deep). The 20 m drop is far below this hall's planned floor; which carve dug that deep
  was not probed (`--at 20409` and the "which track's carve" table lower down would say).
- Two more halls lie within 150 m: halls 43 and 44, both carved for the span 19,590 to
  19,722 m by different pieces (the two sides of a switch each own a hall for the same span).
- No rock hangs in the air within 40 m, and no rock is in the cart's way.
- The rendered views looking back (rock only) show the mouth as a small hole in a flat stepped
  wall, and **a large region behind and to the cart's right where the game holds no rock mesh
  at all** (the direction of the second hall). Whether the game drew sky or emptiness there
  cannot be told without a frame looking back; notes now save one (`note-NN-back.png`).

Not established: which of these the user meant, and why no mesh is held to the right. It is
the case the world model of R10.5 exists for (halls as fixed places, not one per piece of
track that happens to pass), so it is recorded here and not fixed in R10's code.
