# Several panes at once, while the user is away (from 2026-12-25, 00:35)

Written by `impl-mine-2`, who no longer writes code but gathers what the panes make. The user's words: *"I wont be able to talk to you for many hours so feel free to keep busy, start new panes with new tasks to get us further along ... I think you should stop writing code and delegate your findings to new panes."* and *"opus high for all the new panes you start"*.

**Read the rules, the table and your own section, no more of this page.**

## Rules

- **The user cannot be asked.** No question dialog: an open one stops you until they are back. What is settled below, build. A choice that is open: take the way recommended here or in `PLAN.md`, say in your round file that it was your choice, and leave the question there. **The look of anything new stays theirs**: make it so that they can see it and say no.
- **Your files are in the table.** To change a file of another pane, tell that pane first (`scripts\tell.ps1`), keep it to a few lines and land it soon. New tests go into a file of your own.
- **The PC is shared.** One build of the game and one full test run at a time: put `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/cargo.ps1` where `cargo` stood for every command that compiles the game itself (`-p minecart`, `--workspace`, clippy); it waits for its turn and for memory (`PROCESS-gaia.md`, "Building"). Commits and `push.ps1 -Land` take their turns by themselves. `-p minecart_gen` alone is small: plain `cargo`. An out-of-memory error is no fault in your code: build again. (At 00:54 the PC ran out of memory with six panes building.) Land when a step is whole, not every commit. **Counting and picture programs** (`rock_seen`, `rock_view` and the like) and tests run by hand get `nice -n 5` in front of them in Bash, one at a time per pane: at 02:08 they had ten of the twelve cores and a single build took ten minutes.
- **No cargo and no game window while the user plays**: a `minecart.exe` or `minecart-<n>.exe` (`target\play\minecart-1.exe`: what their shortcuts start) whose command line has no `--hidden` is theirs. The turns wait for it by themselves. Never open a window yourself: `--hidden` with `--bot` and `--shot-s` or `--views` runs the real game without one.
- **A new check counts once it has failed**: on a fault planted for it, or on the state before the mend.
- **Look at your pictures** (the small copies) for what the user catches: rock overhead that nothing holds, timber in timber, anything that floats, ends in the air or is cut off.
- Write in your own round file `notes/rounds/<your name>.md`, not in `mine-2.md`. The repository is public: nothing private. Nothing is taken from someone else's work.
- **When a step has landed that the user can see, or that another pane waits for, tell `impl-mine-2`**: what changed, how to look at it, what the user should answer. Then go on, or stay open. Nobody closes a pane but the user.
- The user reads plain words first and numbers after. A page for them: `screenshots/<your name>/index.html` (not in git), with the same spot before and after. Give letter keys and a pad button for anything they have to press: their keyboard has no minus and no plus.

## Who has which files

`gen/` is `crates/minecart_gen/src/`, `app/` is `crates/minecart/src/plugins/`.

| Pane | Job | Its files |
|---|---|---|
| `impl-camera` | A note's camera flies anywhere, the cart in the middle, zoom (`camera.md`) | `app/camera.rs`, `app/tester_notes.rs` |
| `mine-roof` | Rock over a track is held too | `gen/mine/rock/dig.rs`, `gen/mine/rock/shape.rs`, `gen/mine/rock.rs` up to `struct Pill` |
| `mine-passages` | Every passage round, or flat with timber that touches the rock | `gen/mine/rock.rs` from `struct Pill` on, `gen/mine/dress.rs` |
| `mine-shape` | No boxes, ruled edges or flat plates in the rock | in `gen/mine/rock.rs` only `struct Look`, `Rock::share`, `Rock::hollow`, `Rock::block`; new files of its own |
| `mine-far-rock` | The flicker; no more rock drawn than the budget | `app/place.rs`, `gen/mine/rock/far.rs`, `gen/mine/rock/sight.rs`, `gen/mine/ride.rs`, `gen/tests/place_lap.rs` |
| `faults` | Timber in timber in the new mine's places | `gen/supports.rs`, `gen/timber.rs`, `app/faults.rs` |
| `mine-chores` | `lines.rs` split up; the same rock on every machine: **done**, but for the rock's mark | `gen/mine/lines.rs`, `gen/mine/lines/`, `gen/tests/mine.rs` |
| `impl-mine-3` | The first kilometre: from one place through the door into the next. **On main** | `gen/mine/joined.rs`, `gen/mine/ride.rs` |
| `impl-mine-4` | Every switch works: the part without a picture is **on main**; now in the game | `app/place.rs`, `gen/mine/net.rs`, `gen/mine/drive.rs`, `gen/track/graph.rs` |
| `impl-mine-5` | No end: the part without a picture, begun ahead | `gen/mine/ahead.rs` (new) and examples and tests of its own; `gen/mine/net.rs` after a word with `impl-mine-4` |
| `fresh-eyes` | Rides all that is new and looks with the user's eyes | none: it changes no code |
| `gravel` | The gravel's sharp edges: ways to end the bed, for the user to choose | `app/ballast.rs`, `BallastLook` in `app/terrain.rs` |
| `env-gate` | A quicker test run, one at a time | `scripts/check.ps1`, `scripts/push.ps1`, `notes/spawn-on-gaia.ps1` |
| `menus-xp` | The menus as a Windows XP desktop | `app/menus.rs` and new files of its own |
| `site-controls` | The website's controls window (done, waits for the user); then the Field Guide catches up (`guide` in `PLAN.md`) | `site/index.html`, on its own branch only |
| `obstacles` | Its own round (`obstacles.md`) | as there |

`main.rs`, `app/mod.rs` and `gen/lib.rs` may get a line or two from each.

## For the user, when they are back (kept by `impl-mine-2`)

Each pane's own file has the whole of it.

- **First, to ride:** `X:\Games\minecart-impl-mine-1\ride.cmd`, one numbered list of all that is new (cave, chasm, shaft, the two mines, the same with switches to choose, the obstacles, the gravel's edges). Its game is a build of main known to start. (The cave, chasm and shaft each have their old file beside it, on the same build.)
- **First, to look at:** `file:///X:/Games/minecart-impl-mine-1/screenshots/mine-2/ride.html`, their nine notes with their own pictures beside the same spots today.

- **`site-controls`:** the website's controls window has the columns Actions, Controller, Keyboard. `file:///X:/Games/minecart-site-controls/site/index.html#controls`. (1) May it go live? (2) Y for "same ride again" and X for "new ride", in the menus? (3) Is easy or hard balance something for players? It is the one player action a pad cannot reach. (4) How should a pad enter a seed? Today it only steps by one.
  - And the **Field Guide** on the same branch: five new drawings (lanes, plunge, level crossing, other lines, supports handing over) and four redrawn ones. `file:///X:/Games/minecart-site-controls/site/index.html#guide/lane`. (5) May it go live, with the controls window or after it? (6) Does a drawing show something else than what you have in mind? (7) Are the names of the tabs right: Lanes, Plunge, Level crossing, Other lines, Handing over? Its branch goes live as a whole; the controls window alone is commit `c873bfe`. On a desktop the drawings shrink to the width there is, on a phone they are moved sideways: our choice.
- **`mine-roof`:** the thin rock over the tracks in the open caves is gone, and with it every lone pillar thinner than two lumps (8 m). Pictures of six of their spots, before and now: `file:///X:/Games/minecart-mine-roof/screenshots/mine-roof/index.html`. (1) Should some thick pillars come back, as something to ride round? (2) In a closed tunnel 5 m of rock up to another track counts as enough, not 16: the pane's choice, since a rider in there sees one mass of rock. (3) In the chasm, where timber finds no ground for its legs: fewer tracks above each other, or longer bridges?
- **`impl-mine-3`, the first ride out of one place into the next:** entries 4 and 5 of `X:\Games\minecart-impl-mine-1\ride.cmd` (the pane and its folder are closed). One of the two was picked, the other drawn blindly; which is which stands in `mine-3.md` and **is not told before they have ridden both**. Pictures: `file:///X:/Games/minecart-impl-mine-3/screenshots/impl-mine-3/index.html`. Its six questions are there; the last is the planned point for "go on, change something, or stop".
- **`mine-far-rock`:** (1) is the flicker of the rock 20 to 60 m ahead gone? (2) Does anything still shimmer? Only a ride can show it.
- **`impl-mine-4`, every switch works** (to ride after `mine-one` and `mine-two`: entries 6 and 7 of `X:\Games\minecart-impl-mine-1\ride.cmd`; lean at a switch and you leave by it, it never runs out; `mine-4.md`): (1) may switches keep half a second, 10 m, from the bend before them, so that the lean for the curve is not taken for a choice? Nearly half do not. It moves tracks in every place. (2) How early must a switch be seen? Half come in sight about two seconds ahead. (3) Is a choice about every 20 seconds right? The last two are better answered after riding it.
- **`impl-camera`:** (1) with the zoom where they like it, is the usual distance or height still wrong? (2) Is the range right, and are D-pad up and down the right buttons? (3) Looking round: does the camera ever tug? (4) In a note: is the flying fast enough?
- **`menus-xp`:** (1) does the desktop become the pause screen, and the old menu goes? The rest are the same as `site-controls` 2 to 4: Y and X, balance for players; a pad now has a number pad for the seed.
- **`gravel`:** `file:///X:/Games/minecart-gravel/screenshots/gravel/index.html` (keys A to F change every picture at once); to ride one, double-click `X:\Games\minecart-gravel\gravel.cmd`. (1) Which way to end the bed, or which two together? Its pick: `frayed` with `sunk`. (2) Enough, too much, too little? (3) Is the grey itself right?
- **`mine-passages`:** flat or round goes by the seed, but always flat with timber where the rock over it is thin: its choice.
- **`fresh-eyes`** (rode all of it, looking for what they would object to; `file:///X:/Games/minecart-fresh-eyes/screenshots/fresh-eyes/index.html`): (1) may timber pass between you and your cart, or should it make way? (2) Should the grey gravel run on, or come and go as it does?
- **`env-gate`, two Windows settings, left alone:** a page file on X: ends "out of memory" for good (C: is full); the virus scanner could leave the game's build folders out.
- **`obstacles`** (`--lap obstacles`; pictures `file:///X:/Games/minecart-obstacles/screenshots/obstacles/built.html`): (1) does each one look as they pictured it; (2) which other warning signs besides the buffer stop, theirs to describe; (3) what would really hang high on one side in a mine? From its review: (4) **the one that comes first: what gives a boulder away that has no sign before it?** In the game's own light it is a dark smudge until one is at the change of lane; until they say, no mine has a boulder. (5) Does the slab look like one that fell? The review sees paving. (6) Are some rocks of the slide too square? (7) How often should fallen rock lie in the mines? Today's game has one in 35 km.
- **The website's list (`features.txt`, "Built, coming in the next release")** needs their word for lines of `impl-camera` and `obstacles`; both have them ready in their round files.
- **`mine-chores`:** nothing to ask. Windows and Linux dig the same rock in all 14 places compared.
- **`faults`:** (1) how deep to dig beside the low rail of a banked bend (its page has the pictures). (2) The floor of a timber shelf no longer fans out to a wall more than 2.4 m away: its choice. (3) So are the cross timbers between a bridge's beams and the track where it dips, and (4) no frame over the rails on a very short braced bridge, where it carried nothing. Pictures: `file:///X:/Games/minecart-faults/screenshots/faults/index.html`.
- **`sound`** stands still because the user left it so when the Fable credits ran out on 2026-12-24 (`DECISIONS.md`); **nobody starts it but them**. (`impl-mine-2` woke it by mistake at 00:58 on 2026-12-25 and took that back three minutes later.) To ask: does it go on, and with Opus? Its one open question stands: *when you picture the ride with your eyes closed, what do you hear, and what would get on your nerves after an hour?*
- **PR #2** of a contributor (lights off on slower PCs): reviewed in `X:\Games\minecart-pr-2`, waits for the user.

## Known to all who work on the new mine

- Three places can be ridden: `--place cave`, `chasm`, `shaft` (seed and place in `NAMED`, `gen/mine/ride.rs`). A lap is 1,718 m, 1,367 m and 1,721 m; metres run on from lap to lap. On the HUD they are 20 less than a track's own `s`, which `--shot-s` takes.
- The user's ride of 2026-12-24 is in `X:\Games\minecart-impl-mine-1\notes\playtest\2026-12-24_23-05-03` (cave), `..._23-08-44` (chasm), `..._23-19-13` (shaft): `notes.md` and pictures ahead and behind (read the `-small` ones). The list of the nine notes: `mine-2.md`, "The first ride".
- What must stay true, whatever you change: every metre of track is held (`examples/rock_seen.rs`: 0 m unheld over 128 places); **a quarter to a half of a ride looks big** (31 percent now; the user's hard requirement); a chasm's and a shaft's middle stays open; nothing lower than 3.45 m over the rails; the test `place_lap`; sines and the like from `crate::maths` only (clippy says so).
- How the rock comes about: `dig.rs` takes 4 m lumps away from solid rock round the finished tracks, each only if every track stays held; `rock.rs` makes them into a natural surface, with each line's own drift and bed; the game's supports are then asked, and where they find nothing the ground stays and it is dug again (`Rock::new`). The pictures of a place's plans and cuts: `examples/rock_cuts.rs`.

---

## `mine-roof`: rock over a track is held too

**What the user said** (six of nine notes): *"this rock above the track behind me is so unsupported"*, *"this rock, again feels very unsupported"*, *"a bunch of rocks behind me were basically floating above me again"*, *"some of the rocks behind me and in front of me feel too "thin""*, and the rule: *"we might need to make a rule that rock needs to supported upward the same way its supported below (I remember mentioning something about the height of the tresle)... we also want to avoid the rock being square and unsupported"*.

**How it was read** (told to the user, who did not correct it): rock over a track goes up as far as rock under a track goes down, 16 m, or to the roof of the cave. Otherwise there is open air over the track.

**What is known.** Counted over 30 km in eight places (`mine-2-overhead.rs.txt`: copy it to `examples/overhead.rs`; `--each` names the stretches): over **27 percent of the track** hangs rock thinner than 16 m, over 14 percent thinner than 4. In half of that another track lies on it, the rest is left over in the open cave. Chasms are worst (24 to 40 percent), tunnel ground best (13 to 15). Straight up from three spots across the track; check it before you trust it. Why it happens:

- `Lumps::hold` asks what is under a track. Nothing asks what is over one.
- A lower line's own drift more than 4 m under a track is no hole in what carries it (`hold`, `rock(..)`), so the rock between two tracks may be a single lump thick.
- Where the supports found nothing a pier of rock stays, 12 m wide and 16 m down, and the lower line runs through it.
- Strings and spikes are cleared away only where no track asks for them (`stout`: two lumps thick each way).

**The work, each step landed by itself**

1. **Leftovers in the open** (about half): thin rock over a track that carries nothing goes, up to the next rock that is thick enough. No slab, fin or column thinner than two lumps where a rider sees it. Where thin rock has to stay for a track's sake, it is made thicker, never left.
2. **Rock between two tracks** (the other half). Best is no rock at all and the upper track on timber: legs on both sides of the lower track's way. `PLAN.md` has it as the stacked trestle *"where lines run one above the other, three tracks at most"* (the user's choice), and they said *"we can always make more support types or adapt the supports in various ways"*. Look first at what the chooser can do today (a trestle handing over to a beam bridge of up to 13 m in a bend); what is missing is nearly always a bend of 5 to 24 m close over another line. A new support goes into a file of its own, in the trestle's timber and joints. Where rock stays after all, it is a thick mass with a passage through it, which `mine-passages` timbers.
3. **Pictures** for the user at their spots (cave 1,880, 2,413 and 3,514; chasm 1,483 and 3,322; shaft 2,092), before and after.

**Not a way out:** smaller caves, or tracks nothing holds.

**Check to leave behind:** no thin rock over any track of the three places and some more; red on today's rock.

---

## `mine-passages`: every passage round, or flat with timber that touches it

**What the user said:** *"Some of the timber frames aren't touching any rock"*, *"rock unsupported by frame"*, and: *"it should either have a rounded shape or have a flat and timber supported section... I think some of the square sections I'm going through without supports just happen to be short enough to not have suppports so maybe there's a workaround for that"*.

**What is known.** Counted as above: of 348 passages with a low roof (rock less than 6 m over the rails) only 33 have their full row of timber sets; 111 of the others are shorter than 8 m. Of 2,492 sets, 42 percent have more than half a metre of air over the cap and 86 percent more than a metre beside a post; 77 stand singly. Why:

- `Dress::set` lets a set stand with up to 2.0 m of air over its cap (`ROOF`) and walls up to 4.2 m from the rails (`WALLS`), its posts being at 1.9.
- Sets stand at fixed steps of 4 m along the line, so a short passage gets one or none.
- A drift by itself is round (`DRIFT`: a circle of 3.25 m). It turns square where it meets a hollow, whose surface comes from 4 m lumps, and in `Look::BROKEN` with its flat blocks.

**What to build.** A passage is a stretch of a line with rock low over it and on both sides, from mouth to mouth. Each is one of two kinds, all the way through:

- **Timbered:** a flat roof that lies on the caps and plumb walls at the posts, so that the timber touches rock above and at both sides. A set just inside each mouth, however short the passage, the others evenly between, 4 m apart at most. The floor beside the rails is already cut to a true plane (`exact_cut`); the roof and the walls can be cut the same way.
- **Round:** an arch, its mouths rounded too, no timber.

Which one: by the seed, about half and half (your choice, to be told); always timbered where less than 16 m of rock lies over it; round where another line runs too close for posts (`ALONE`). **No set stands in the open any more.** On a bank or a slope a set stands upright, as now. The rider's eye is up to 2.8 m over the rails and needs half a metre.

Then, if there is time: **a window**, a timbered passage whose one wall is open onto the cave beside it (the user's choice, `PLAN.md`).

**Check to leave behind:** every set touches rock above and at both sides; no passage is flat and bare. Red on today's rock. Pictures at cave 1,880 and 3,514, chasm 3,322, and one short passage in each place, before and after.

---

## `mine-far-rock`: the flicker, and no more rock than the budget

**What the user said:** *"seems like as the details come into view they sort of flicker as if there's z-fighting, but it's not z-fighting"*, *"maybe it's the lighting causing the flickering"*.

**What it is, seen in their own pictures:** where one size of rock changes to the next, the engine draws both and leaves out every other pixel of each (`VisibilityRange`, a pattern of dots fixed to the screen, over 10 m). The two do not lie on each other, so it shimmers as you move. A quarter of the picture in the cave, a fifth in the chasm. Not the lamps. (Measured by counting pixels that differ from both neighbours.)

**You start from unfinished work:** your branch has one commit more than main (`aa9dc3b`), `impl-mine-2`'s: what of a place can be seen from its rails (`Sights`), detail as high as 500,000 triangles in view allow (`Sights::detail`), `--show-all`, the test `hidden()` in `place_lap`, the budget's test in `place.rs`. **It brings the change of sizes nearer, from about 26 m, so it must not land before the flicker is solved.** (The keys for the pace are in it too and land by themselves tonight; your rebase meets the same lines.)

**The work**

1. **The change of sizes, unseen.** The game draws with four samples a pixel (`Msaa::Sample4`). Shared out between the two sizes, each pixel becomes a true blend of both and the dots are gone: a fragment shader of our own that writes `@builtin(sample_mask)` where the engine's `visibility_range_dither` throws the pixel away; one size takes the samples the other leaves. It would be the game's first shader (`ExtendedMaterial`; the engine's own are WESL files in `bevy_pbr-0.20.1/src/render/`: `pbr.wesl`, `forward_io.wesl`, `pbr_functions.wesl`). With one sample it falls back to dots. It has to work on Windows, macOS and Linux. If it does not come out right, say so and try another way; the user judges it by riding.
2. **The budget:** detail 0.8 is tested for the cave alone (475,178 in view); check chasm and shaft (at 0.9 the chasm was over, 550,347) and let the test go over all three. Compare pictures with `--show-all`. Rails, ties and lamps must not vanish in plain sight.
3. Frames a second at 3840 x 2160 before and after; the user's screen shows 144.

`impl-camera` will tell you how far from the rails its camera may go: that is `EYE` in `sight.rs`.

---

## `faults`: timber in timber in the new mine

**What the user said** (shaft, 2,215 m): *"the ties are going into the timber supports, clipping quite a bit"*. The picture shows the plank floor of a timber shelf in a tight bend with the ties sunk into it. Known besides: a wide fan of planks on the inside of tight bends (`supports.rs`, `deck`).

**The work.** Mend these two. Then put your hunt (`plugins/faults.rs`) over the three places: timber in timber, ties in timber, posts with a foot in the air, lamps on nothing. What lies in `dress.rs` or in the rock you tell `mine-passages` or `mine-roof`. Your open question about banked bends waits for the user as it is.

---

## `env-gate`: a quicker test run, one at a time

**Why.** The full run at a landing took three minutes on the morning of 2026-12-24, seven and a half that evening, and 621 s tonight with another pane's beside it. Eight panes want to land.

1. **One at a time, by itself:** a lock in the folder all worktrees share (`X:\Games\minecart\.git`), which says who holds it and since when, lets others wait and tell them so, and does not outlive a run that was killed. Land this first.
2. **Quicker, with nothing tested less:** measure first which tests take the time. `cargo test --workspace` runs the test programs one after another, while many hold a single long test. Same tests, same seeds, same limits; a failing test still fails the run (see it fail). No new tool to install. Leave the other panes room to work on this PC (12 threads).
3. **A new worktree with a finished build:** copying `target\debug` and `target\lint` without the `incremental` folders took 10 s for 18 GB, and the first build then compiled three crates in 1 min 51 s in place of 15 min 47 s. Put it into `spawn-on-gaia.ps1` (copy to another name, rename at the end, never while the source is building) and into `PROCESS-gaia.md`.

Drive C: has 4 GB free: see that nothing of this writes much there.

---

## `menus-xp`: the menus as a Windows XP desktop

**Decided** 2026-12-16 (`DECISIONS.md`): XP Luna: blue title bars with the red X, grey panels, raised buttons, Tahoma-like text, *"menus as little XP dialog windows"*. **New, in the user's words** (typed in an idle pane and never sent, found 2026-12-25; the wish is clear, the details are to be confirmed): *"I want the menu in the game to be windows xp themed.  when you pause the game it should feel like the pause menu is a window open and the camera view of the minecart should feel like the desktop background. We would have a taskbar at the bottom where we keep more options... the pause menu window again should feel like a window in windows xp, and should contain the options for the running game, whereas the start menu can be for options and other tools.  We should use an actual window system with the pause menu, controls config, and other tools."*

**The work.** The pause screen as that desktop: the ride behind it as the wallpaper, a taskbar with a Start button and a clock, the pause window with what it holds today (`app/menus.rs`), a Start menu with the options and tools there are. A small window system of our own: several windows, one on top, moved by the title bar, closed by the X. **Everything works with the pad first**, then keys and mouse. The website (`site/index.html`) has the same look in our own drawing: match it, so that game and site are one. **Nothing of Microsoft's**: no logo, icon, sound, picture or font file. Changing the controls in a window of its own is a later step: put up the window that shows them.

Keep the old menu until the user has said yes: the new one behind an option, with pictures and a line on how to start it. The score card stays as it is for now. The theme of the HUD is a question for them (*"Lets discuss as we work on the menus"*).

---

## `site-controls`: the website's controls window

**The user's words** (same unsent text): *"For the website, we could start a pane to fix the controls window, the game is going to be a controller first game.  We may want to fix some of the controls themselves as well.  Only developer tools (excluding the F8 back key) should be keyboard only.  The "does" column should be first and should be rephrased to "Actions". the controller/gamepad controls should be a second column and the keyboard controls a third."*

**The work.** The window with three columns: Actions, Controller, Keyboard. What it says must be true of the download (`v0.5.0`, `app/input.rs` there), not of main. Then a list for the user in your round file: which actions have no pad button today, on main too (`R`, `Tab`, `F11` ...), which of them are developer tools, and a button you would give each of the others, checked against what the buttons do already and what `impl-camera` and the `--place` rides use.

**A push that touches `site/` goes live at once, and that needs the user's word.** Stay on your branch and do not land; give a `file:///` link to your copy. No cargo.

---

## `mine-chores`: the mine's code in order, and the same rock on every machine

Builds `minecart_gen` only, so it needs no waiting. Three jobs, each landed by itself.

1. **Split `gen/mine/lines.rs`** (2,026 lines, 1,400 of them one `impl Work`). Its author went back into it more than a dozen times and it filled their context. Suggested seams: finding one line, the links between lines (seats, switches, detours, lanes), the checks. `gen/mine/lines/road.rs` shows how a part is split off. **Moves only:** `the_same_mine_on_every_machine` (`gen/tests/mine.rs`) stays green with its numbers unchanged.
2. **The system's maths out of the rock's way.** The user's requirement: two players see the same mine. The tracks are the same to the last digit on Windows, Linux and macOS (`mine-1.md`, near line 285); nobody has looked at the rock. Known: `mine/rock.rs` reads its frames through `track::eval_samples`, whose `interpolate` (`track/graph.rs`) turns with glam's `slerp`. Look through everything else the rock and its supports ask outside `gen/mine/` (`chain`, `grown`, `choose`, `supports`, `timber`, `density`, `space`, `mesh`, noise) for the system's `sin`, `cos`, `acos`, `powf`, `exp`, `hypot` and what hides them in glam, and for anything that depends on the order of a `HashMap` or of threads. Today's game uses the same code: its tests must stay as they are, or the mine gets a copy of its own. A place in `rock.rs` or `dig.rs` you tell `mine-roof`, in `dress.rs` `mine-passages`, in `supports.rs` or `timber.rs` `faults`.
3. **A mark for the rock.** The rock changes tonight with every step of `mine-roof` and `mine-passages`, so no number written down can hold yet. Make the mark (hollows, drawn corners, what the dress puts where), take it on this PC and on Linux from the same commit, and compare. Written down as a number in the test it becomes once those two are through; `impl-mine-2` tells you.

And two tests nobody has seen fail: `every_kind_of_rock_comes_up` and `the_kind_of_rock_holds_for_a_stretch_of_the_mine` (`gen/mine/rock.rs`). Plant a fault for each; if it stays green, mend the test.

---

## `impl-mine-3`: the first kilometre

**Goal** (`PLAN.md`): ride from one place through the door into the next, with other people's tracks above and below you. It is **the planned point to change the design or stop**, so the user has to ride it, and the sooner it can be ridden the better.

**Its grill waits for the user.** Taken meanwhile, as recommended in `PLAN.md`: the way is fixed, the switches are drawn but do nothing yet, except in the lanes. Not touched: today's great halls and sky cuts (a question for them).

**What is there.** `--place <name>` rides some lines of one place one after the other (`gen/mine/ride.rs`, `app/place.rs`). From the end of one line to the start of the next goes a stand-in: a drift that is dug twice, with a timber doorway where the picture changes from the place as it stood to a copy of it, turned and moved. All other lines of the place are already dug, held, drawn and lit: those are the strangers.

**The steps.** The first needs `minecart_gen` alone, in files of your own: start with it, and look at it with the headless camera (`examples/rock_view.rs`, `rock_cuts.rs`). The others need `app/place.rs` and `gen/mine/ride.rs`, which `mine-far-rock` has tonight: ask it when it is through with them.

1. **Two places as they lie in the mine**, joined by a door they really share (`gen/mine/places.rs`, `Door`): a line of the one ends in it, a line of the other begins in it, at the same spot, heading and slope. No copy, no turning, no doorway. Look first at what the two places' rock does at the door: each is dug by itself. No step, no slit of light, no wall across the track, also where a door is an opening two caves share (`Door::open`) or goes through a floor (`Door::graze`).
2. **A ride of a kilometre or more over the two**, `--mine <name>`: find two of different kinds that sit well together. Two rides, one picked by you and one drawn blindly, and say in your file which is which, not in the game.
3. **What it costs:** digging both before the window opens may take ten seconds; memory, triangles in view and frames a second are counted. How the next place could be dug while you ride is `mine-5`; note what you find.
4. A stretch of lanes and a few of the game's own obstacles, if there is time: a step of its own.

**The user's questions to it** (put them on your page): do the caves look big, do you notice the strangers, does it feel like going round in circles, does it feel like a grid?

---

## `gravel`: the bed's sharp edges

**The user's words:** *"I also want to at some point fix the gravel ballast in the game, it has a very distinct and sharp left and right edge."* Earlier ones that still hold: *"less uniform and more noisy and gravely"*, *"the ballast comes up so high, like a mountain"*, *"a bit shorter/less wide at the bottom"*, *"I want to see gravel ~1.7m away from the track and not dirt"*.

**Why it is so.** `app/ballast.rs`, `profile`: the foot of the shoulder is a ruled line 1.45 m from the middle on both sides (`BallastLook::foot_half_width`), its points are the only ones without any jitter, the whole bed is one grey, and the loose stones end on the shoulder. So grey stops at brown along a straight line. A dirt-coloured apron is there and switched off.

**The work.** Three or four ways to end the bed, built behind one option and drawn at the same spots, in today's tunnels and in the new mine: for the user to choose, the look is theirs. For example: an edge that wanders and thins out with loose stones beyond it; gravel and dirt mixed facet by facet over the last strip; low heaps of bigger stones along it; or the bed sinking into the dirt. Flat-shaded facets, no textures. Say what each costs in triangles per metre. Whatever is chosen: no gravel in the air, no stair steps of the dirt showing through, nothing over the tie tops.

---

## `impl-mine-4`: every switch works (its core, begun ahead)

**Goal** (`PLAN.md`, `mine-4`): choose your way through the places, and end up on a track you saw from another one. The user has not ridden `mine-3` yet and may still say "change" or "stop" there. So build now only what any version of the new mine needs: without pictures, in `minecart_gen`, in files of your own.

**What is there**

- A place's lines (`gen/mine/lines.rs`, `Dug`): each begins and ends in a door or on another line (`End`), some are changes of lane. `Dug::routes` strings some together with the way fixed; `Ride` (`gen/mine/ride.rs`) makes a lap of them.
- `impl-mine-3` joins two places at a door into one list of lines (`gen/mine/joined.rs`, on its branch, soon on main).
- The cart rides a `Track` (`gen/track/graph.rs`): segments in a tree, each with one parent; at a `Switch` the lean chooses. Two ways to the same metre of rail are two segments there. `yard-1` met that with the lanes and found a way round (`notes/rounds/yard-1.md`, near lines 83 and 284: `Show`, `Segment::joins`): what is drawn and carved is one thing, what the cart rides may be a copy.

**The steps**

1. **The net.** From where the cart is, what it may ride, worked out two choices ahead out of the places' lines and forgotten behind. Each real track is one thing for the drawing, the rock and the supports, whichever way you came. Nothing behind you is walled up or taken away.
2. **A driver without a picture** rides every line of two places and takes every switch each way, by chance and by aim. Checked at every joint: place, heading, slope and bank go on; the speed stays inside what the cart holds; no way ends ahead of the cart, on many seeds. And one ride that comes to the same place by two ways.
3. **Counted for the grill:** the time between two choices, how far ahead a switch and its two ways can be seen, how often three tracks come together at once.
4. In the game: once `impl-mine-3` has landed and `app/place.rs` is free.

**Left open for the user's grill:** junctions at wider angles, connecting curves at level crossings, how a three-way merge reads at speed.

---

## `mine-chores`, second job: a place is worked out quicker, with the same numbers

**Why.** In `mine-5` ("No end") places are worked out ahead of the cart on spare threads, and its greatest risk is *"not smooth"* (`PLAN.md`). Today `mine-roof` counted 8 to 100 seconds to find the lines of one place, on a full PC; the user waits 10 to 30 seconds before a ride starts, and every tool and test pays it again.

**The work**

1. **Know first.** Where the time of one place goes: finding lines, their links, the checks, then the digging, the supports asked, the surface. Over at least ten places of all four kinds, the slow ones too. By processor time or by counted steps, not by the clock: other panes use the PC.
2. **The lines** (`gen/mine/lines/`): do less for the same answer. Nothing asked twice, cheap checks before dear ones, a hopeless try given up early where that cannot change the outcome.
3. **The rock** (`rock/dig.rs`, `rock.rs`) only when `mine-roof` and `mine-passages` are through: I say when.

**What must stay true:** every number the same. `the_same_mine_on_every_machine`, `same_rock.rs` and the laps' tests prove it, and a comparison of all lines of a hundred places before and after. No step may depend on the time it has or on how many threads there are. If something can only be won by changing the mine, write it down with what it would win; do not do it.

---

## `fresh-eyes`: ride all that is new and see what the user would see (starts when `mine-passages`, `mine-roof` and `impl-mine-3` are on main)

**Why.** In `yard-2` a picture showed ties buried in dirt; the pane that made it and the reviewer both passed it, and the user saw it on the first ride (`two-days.md`). Every pane of this night has looked at its own work only.

**The work.** You change no code. Build the game from main, ride it without a window and look at the pictures yourself, ahead **and behind** (six of the user's nine notes were about what lay behind them): `--place cave`, `chasm`, `shaft`, `--mine one`, `--mine two`, a picture each way every 20 m over a whole lap, on contact sheets of a dozen; then single ones in full size where something looks odd. What the rider sees: `--shot-s`; from anywhere: `--views` (`app/views.rs`).

**Look with the user's eyes, not with the panes' numbers.** What they have objected to so far, in their words: rock that is *"so unsupported"*, *"basically floating above me"*, *"too thin"*, *"square and unsupported"*; frames that *"aren't touching any rock"*; ties *"going into the timber supports, clipping quite a bit"*; an edge that is *"very distinct and sharp"*; supports that look *"more segmented"* than they need to be; details that *"flicker"*. Beyond those: a lamp or a post in the cart's way, rails that lead into rock, holes to the outside, timber that carries nothing.

**What comes out.** `notes/rounds/fresh-eyes.md`: a short list, worst first, each with its place and metre, a picture and one sentence in plain words; what is fine is said in one line. Send each finding to the pane whose file it is (the table above) with `scripts\tell.ps1`, and look again when it says it is mended. A page with the ten pictures the user should see first, five good and five doubtful: `screenshots/fresh-eyes/index.html`.

---

## `impl-mine-5`: no end (its part without a picture, begun ahead)

**Goal** (`PLAN.md`, `mine-5`): ride down for as long as you like, and the same place is there however you come to it. The user has not ridden `mine-3` yet and may still say "change" or "stop"; so again only what any version needs, in `minecart_gen`, in files of your own. Nothing in the game, nothing about the start at the top: that is the user's grill.

**What there is**

- The net (`gen/mine/net.rs`, `notes/rounds/mine-4.md`): places are added and forgotten one by one, `Net::unknown` says which doors lead to a place nobody has dug and how far off they are.
- **Counted by `mine-4` and `mine-chores`:** a ride needs a new place about every 600 m, 30 seconds; with two choices ahead the nearest unknown one was 242 m off, 13 seconds, when it was first asked for. A place takes 13 seconds in the middle and 29 at worst, lines and rock, on one thread of zeus; its triangles 7 more, and those can be made piece by piece. The rock gets quicker still (`mine-chores`).

**The steps**

1. **Reckon before you build.** With those times as a table and rides by chance over the net of a hundred seeds: how far ahead must places be asked for, with one, two and three spare threads, so that the cart never comes to a door before the place behind it is there? How many are held at once, how much memory is that, how many are dug for nothing? Which rule asks best (nearest in seconds, both ways out of the next switches, down before sideways)?
2. **The digger** (`gen/mine/ahead.rs`): asked for a place, digs it on a spare thread, hands it over whole; drops what nobody needs any more. The same place whichever way it is come to, in whatever order and on however many threads: a mark per place, compared.
3. **The endless driver:** rides ten kilometres and more on many seeds with places really dug ahead (few tries, as in `tests/net.rs`), forgets them behind. No line ends ahead of the cart, no jump at a door, memory that stays level. One spot come to by two ways is the same spot.
4. **For the grill, with numbers:** always fresh, or some hundreds made beforehand (against *"never the same mine twice"*, SPEC section 1)? What happens when a place is late after all: ride slower, a longer drift, a closed door? Do not decide it; say what each costs.

---

## `mine-shape`: rock that is not made of boxes

**Why.** The user, in the chasm: *"we also want to avoid the rock being square and unsupported"*; and what they chose for passages: *"rounded, or flat with timber"*. `fresh-eyes` rode the two mines and found this first (`fresh-eyes.md`): broad flat plates over the track that end in a straight edge (mine two, 840 to 879 m and 1,119 m; mine one, 780 m), big blocks with ruled edges (mine one, 1,057 m behind, 1,120 m), square pits and cubes in the floor (mine one, 120 m; mine two, 300 m behind), and rows of small dark triangles like fish scales on some walls (mine one, 961 m).

**Where it comes from.** The rock is dug in lumps of 4 m (`dig.rs`). The surface follows how full of rock a spot is (`Rock::share`, a grid of 2 m), and only then come the looks (`Rock::hollow`, `Look`): shapes of 0.8 to 2 m, layers of 1.6 m, blocks of 2.4 m. That is less than a lump, so the lumps' straight edges stay to be seen wherever a face is longer than a few of them.

**The work**

1. **A measure first**, one that sees what the eye sees: straight edges longer than about 6 m, flat undersides wider than about 5 m that are no timbered passage. Count it over the three places and the two mines, and look whether it finds the spots above.
2. **The surface.** For example: ask how full a spot is from a place pushed aside by a slow wave of 2 m or so, so that no edge runs straight; undersides that arch in place of lying flat; corners taken off more where rock hangs over. Try two or three, look at pictures of the same spots, keep what works.
3. **The three kinds of rock stay, and stay apart** (the user, 2026-12-24: *"they each just seem like they could be different variations in the world...I like them all"*): rounded, layered in level ledges, broken along flat faces. A flat face a few metres wide is the *broken* kind's look; a ruled edge of fifteen is not.
4. **Pictures** for the user, before and now, at the spots above and at the ones of their notes: `screenshots/mine-shape/index.html`.

**What must stay true:** the list under "Known to all"; 500,000 triangles in view (`budget` tests); no rock nearer to the cart; the floor beside the track stays as it is.

**With the others:** `mine-passages` and `mine-roof` change the same file elsewhere and land before you; `mine-chores` makes the asking quicker (`settle`), not what is asked. Begin from main now, land after those two.
