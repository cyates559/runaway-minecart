# Two days of jobs (2026-12-24 to about 2026-12-26)

Written by `impl-yard-2` on 2026-12-24. The user has tokens to spare for two days, Fable's too, and picked these jobs from a dialog (`notes/DECISIONS.md`, "a list of jobs for two days"). **Your job is one section below; read this page's rules and that section, no more of it.**

## The rules for these jobs

- **Builder:** Fable 5.2, high effort. **Reviewer:** Opus 5.6, high effort. The user chose both, for every job here.
- **A job here may start the next step without the user's word, at night too**: its own reviewer, and the next job on this list. This is an exception to rule zero for this list and these two days only. No release, no website going live, no other pane.
- **Nothing that needs a design choice is settled for the user.** The look and the sound of anything new are theirs. While they are away: no question dialog (an open one stops you until they are back). Make the thing to choose from, write the question in your round file, and go on with what does not depend on it.
- **One of these jobs builds the game at a time** (the PC also carries the new mine's pane, `impl-mine-1-b`). "Builds the game" means a cargo build or test of the workspace. Order: the retro's changes (`impl-yard-2`), then `faults`, then `sound` once the user has picked, then `obstacles` once the user has picked. The one that is done tells the next with `scripts\tell.ps1`. When `sound` has its picks while `faults` is still hunting, it tells `faults`, which lands the step it is in and waits until `sound` has landed. Listening pages, sketches and small programs of your own that do not build the workspace need no turn.
- **Do not build while the user is playing**: `Get-Process minecart*` shows a running game. Never open the game's window without the user's word.
- **Land small and often** (`.\scripts\push.ps1 -Land -Quiet`). Read your tell file before every commit. The gate takes about three minutes.
- **A new check counts once it has failed** on a fault planted for it, or on the state before the fix (RETRO impl-yard-2, item 2).
- **Read the small copy of a picture**, and look at it for what the user catches: rock in the track, timber through timber, anything that floats, ends in the air or is cut off.
- **The review**, when a job has something finished: `.\notes\spawn-on-gaia.ps1 review-<job> -KickoffFile <file> -Model claude-opus-5-6 -Effort high`. No verdict of your own in its kickoff. It changes no code, plants faults, writes `notes/rounds/<job>-review.md`, lands it and tells you. One round of review; say in its file what you did not mend and why.
- **Leave a message for the user's return**: what is finished, what to start or open (a link on a line of its own), what they are asked. Everything you know is in your round file, committed.
- The repository is public: nothing private, no link to other people's models, sounds or pictures. Nothing is taken from someone else's work.

## `faults`: the fault hunt

**Goal.** Find what the user would catch on a ride, before they do. In their words over the rounds: *"they clip"*, *"Timbers/rails Clipping through dirt/rock"*, posts *"that aren't touching the ground"*, sets that *"aren't supporting anything, there's no rock above them"*.

**Why it is worth a pane.** In `yard-2` a picture showed ties buried in dirt; the pane that made it and the reviewer both passed it, and the tests asked other questions. The user saw it on the first ride.

**What you have.** `crates/minecart/src/plugins/pictures.rs` shoots what the game draws without a window, on any lap or in a mine (`mine:<seed>`); it writes the small copy alone, and with `MINECART_SHOTS_LARGE=1` the large one too, for the user's page. `realism_tests.rs` asks questions over five seeds. `chain::overlap` measures timber in timber. `minecart_gen::replay` rides a route.

**The work**

1. **Ride by pictures.** Every lap of the yard and at least ten mines, a picture from the seat every few metres and from the side where there is timber. Look at them. Write each thing found with its place (lap or seed, and `s`), a picture and how sure you are.
2. **Turn each kind of fault into a check** over all laps and many seeds, and see it fail before you mend it. A count of how often it happens goes in the round file.
3. **Mend the clear ones**, one commit a fault: something in something else, floating, or cut off, where there is one right answer and it changes no look the user has chosen (`notes/DECISIONS.md` is where to look it up).
4. **Bring the doubtful ones to the user** as pictures on one page (`screenshots/faults/index.html`, not in git), before and after where you can, each with a yes or no question.

**Not yours:** the new mine's generator (`gen/mine/`, `impl-mine-1-b`'s; tell that pane what you find there), how the track feels, new looks, speed. The released game's track must stay the same for a seed: rock, timber and dressing may change, the rails may not.

**Known places to begin:** `crates/minecart_gen/tests/rock_in_the_track.rs` looks for rock in the ties, as the mesh draws it, on every lap of the yard and 3 km of eight mines. It found fourteen places and holds them in its list `KNOWN` (nothing may be added; take off what you mend). `cargo test -p minecart_gen --test rock_in_the_track -- --nocapture` prints each with its arc length, piece and station: three on the yard's half shelf (`Work::Shelf` in `gen/yard.rs`, asked for at the underside of the timber, where the rock's steps climb over it; the ledges of `gen/yard/transitions.rs` lie `STEP` lower for that reason, with blocks between), eight on tight banked bends and a straight of the laps `twists`, `curves2` and `reaches`, three in the released game's mines (seed 23 at 1,876 and 1,882 m, a banked sweeper; seed 42 at 1,924 m, a drop). Others: the rock spurs on the walls are still boxes (the user, more than once; what they should look like is the user's); "the missing part of the post" (STATUS, "Carried over from R10").

**Done when** a pass over all laps and ten fresh seeds finds nothing new, and the user has answered the page. Round file: `notes/rounds/faults.md`.

## `sound`: hear how fast you go

**Goal.** Hear how fast you go and how close you are to tipping. `notes/PLAN.md` (`sound`), `SPEC.md` section 13 and R15. The game has no sound at all today; Bevy's is switched off in the manifest. No music (decided).

**First, while the user is here: the grill** (`.claude/skills/grill/SKILL.md`). Begin with one open question in plain text: what do they hear when they picture the ride? Then the open choices: made by the program or recorded (SPEC says both; recordings would have to be the user's own); what the wheels sound like; whether a big cave echoes; what must never get on their nerves after an hour; which sounds come first.

**Then, tonight, something to listen to.** For each sound three or so versions as WAV files on one page with a play button each (`screenshots/sound/index.html`, not in git): wheels at a slow, a middle and a high speed, a run up from slow to fast, ticks over the ties and joints, the screech of a curve, two wheels lifting, the brake, a landing, a crash. A small program of its own makes them, so it needs no turn to build the game. Let one page row play a whole ride: take speed, lean and curve from a real one (`minecart_gen::replay`, the cart's own step in `minecart_sim`), since a loop alone does not say how it wears.

**You cannot hear.** Say so to the user, and check what you can measure: level, clipping, clicks at a loop's ends, a spectrum against what the sound should be. The user's ear decides.

**After the user has picked:** the sounds in the game, off and on and a volume in the settings, on every platform the game is built for (Windows, macOS, Linux: see what the Linux build then needs). Switching Bevy's sound on rebuilds Bevy once in every folder: tell the other panes before you land it.

**Done when** the user has ridden with it and says it is right. Round file: `notes/rounds/sound.md`.

## `obstacles`: new things in your way, designed by the user

**Goal.** More kinds of obstacles, thought up by the user: *"I'd absolutely like to build more cute obstacles ... I'll direct the creative process on that though, that's what the grilling is for... I just don't want to steal anyone's art"*. `notes/PLAN.md` (`obstacles`).

**First, while the user is here: they describe, you ask.** Plain talk before any dialog. **Bring no look of your own and none from elsewhere.** Remind them of their own ideas:

- a track with a bite out of it (*"like a big monster took a bite out of the whole track/frame assembly"*), with bent rails and broken timber
- *"Rocks. TNT. broken track..."*, and *"even better than TNT, a minecart  just filled to the brim with TNT"*
- comic endings for dead ends; obstacles that grow out of the rock

For each one they like: what it looks like, where it stands, how you get past it, what happens when you hit it. Write their words down as they say them.

**Then draw what they said**: two or three sketches of each, to scale beside the cart and the track, from the side and from the seat, on one page (`screenshots/obstacles/index.html`, not in git). Where their words leave something open, the sketches differ there and the page says so. **Nothing is built in the game before the user has picked.**

**Rules that hold for every obstacle** (the user's): there is always a way through and you see it in time to lean; it never forces a lean against a turn; on a bridge over a cavern there are gaps and nothing from the side. Test each outline against the leaning cart from the sketch on (`SPEC.md` section 7.2; `notes/rounds/yard-1.md`, "Which of the game's obstacles work beside an open lane").

**After the user has picked:** each one on the yard's lanes, alone and in a row.

**Done when** the user has ridden them. Round file: `notes/rounds/obstacles.md`.
