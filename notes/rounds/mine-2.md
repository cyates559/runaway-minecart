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
