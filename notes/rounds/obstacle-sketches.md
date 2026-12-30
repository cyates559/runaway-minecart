# `obstacle-sketches`: the next new things in the way, drawn from the user's words

**Where it stands (2026-12-29, obstacle-sketches):** the cart full of TNT is drawn (job 1) and the user has chosen (`notes/DECISIONS.md`, 2026-12-28 14:41 and 2026-12-29 19:55); pane `tnt-cart` builds it from `notes/rounds/tnt-cart.md`. **Not drawn: the warning signs and what comes out of the wall (job 2), which wait for the user's words.** This pane's memory was summarized once, so a fresh pane draws them. Keep this paragraph true.

**The rule of this round, as of the first one** (`notes/rounds/obstacles.md`): the look of every new obstacle is the user's. You bring no look of your own and none from elsewhere, you write nothing down as theirs that they did not say, and nothing is built in the game from a sketch until they have picked.

## The user's words

From `notes/DECISIONS.md`, 2026-12-24 (the first round) and 2026-12-27 (the grill, rounds 1 and 2):

- **The cart full of TNT** (2026-12-23): *"Rocks. TNT. broken track..."* and, unasked, *"even better than TNT, a minecart  just filled to the brim with TNT"*. It is one of the things that close a whole track.
- **Warning signs** (2026-12-24): *"Sometimes maybe there's a warning sign in front of it of varying kinds... again based on the seed (maybe the depth too)."* And their structure: *"the buffer stop is one of the warning sign options, the boulder is one of the "whole track" obstacle options"*. What the other signs look like they have not said yet: **the orchestrator asks them and brings you their words. Draw no sign before that.**
- **What one leans under** (2026-12-27), in place of today's wood platform (*"why would someone build a platform there?"*): *"how about some piece of mining equipment coming through the wall that you have to lean under...or something else coming out of the wall. if that's too complicated for the endless world and/or you don't have other ideas, we can just remove the platform for now"*. Which equipment they picture is asked by the orchestrator too.
- **For later, not now:** *"A comic ending to me involves being flug off a high track or crashing into a bunch of TNT and exploding... we don't have to work on that yet though"*.

## The job

1. **Now, without waiting:** the cart full of TNT, sketched two or three ways where their words leave it open (how full, how the TNT is stacked, whether it stands on the rails or has come off them, how big beside the player's cart), each seen from the rider's seat at the distance where one must have decided, and from the side. It closes a track as a boulder does.
2. **When the orchestrator brings their words:** the warning signs and what comes out of the wall, the same way.
3. For what one leans under, the outline that can be passed is fixed by the cart: nothing at the side between 0.34 and 0.78 m above the rails can be dodged; a thing above 0.78 m is passed on two wheels, leaning away. The game tests the leaning cart against one rectangle (`minecart_gen/src/track/section.rs`, `cart_hits_rect`, `obstacle_inner`). Draw only what can be passed fairly, and say on the page what each sketch would need.

## It ends in

A page in your folder, `screenshots/obstacle-sketches/index.html`, made the way the first page was (`scripts/obstacle-sketch.py` drew `screenshots/obstacles/index.html`; the user said of it *"Everything looks great"*): first five plain lines (what they asked for, what each sketch shows, what is left open), then the sketches, then the questions you would have me ask, each with your recommended answer. And a message in my tell file. Nothing lands but your round file and the script.

## What has to stay true

- Flat-shaded low-poly, no textures, the game's own colours for wood, steel and rock.
- Red means closed, always (the buffer stop's lantern).
- No game code changes. No game window while the user may be riding; pictures out of the game only on a quiet PC, and ask me first.

## Whose files

`scripts/obstacle-sketch.py` (or a new script beside it), this round file, your `screenshots` folder. Nothing under `crates/`, nothing under `site/`.

## Read now

This file; `notes/rounds/obstacles.md` from "What the user has said before this round" to the end of "The sketch page".

## If it cannot be done

Tell me (`.\scripts\tell.ps1 orchestrator "<text>"`). When your memory is summarized for the first time: finish the sketch you are at, write where things stand at the top of this file, commit, and tell me; a fresh pane goes on.

## The TNT cart's page (drawn 2026-12-27)

`python scripts/obstacle-sketch-2.py` writes `screenshots/obstacle-sketches/index.html` and its pictures (not in git) in about 12 s. The script takes its tools and sizes from `obstacle-sketch.py`.

**What the user chose:** bundles, always overflowing, with bundles and single sticks on the ground; on the rails or knocked off, by the seed; the same cart as the player's; red; no warning before it. The table is what was offered.

| Left open by their words | Drawn | The pane's recommendation (not the user's word) |
|---|---|---|
| How the TNT lies | on end; lying like firewood; bundles of seven thrown in | bundles |
| How full | level with the brim; heaped 0.4 m over it; overflowing 0.6 m, some on the track | heaped, now and then overflowing |
| On its rails | on them; off them, askew | both by seed, mostly on |
| How large | the player's own cart; half as large again (1.6 m across, 2.0 m high) | the same as the player's |
| Colour | red; plain paper | red: it already means closed |
| A warning before it | bare; a buffer stop 5 m before it | both, as the boulder |

- **The pane's own choices, to be told to the user:** sticks with a paler end and a short fuse, thicker than real ones; a dark band round a bundle; the cart is the game's own, without its headlight.
- **What the seat pictures showed:** at 40 m (`STOPS_AT`, where one must have chosen) only what stands over the brim is seen. Level full is a thin red line; standing sticks are half hidden by their pale fuses. A buffer stop's lantern shows far better, but the stop hides much of the cart. At 76 m the bare cart is a few red dots.
- **The seat pictures' light is an estimate** from the settings in `lighting.rs` and `track.rs` (`mine_light`), cut pixel for pixel from a 1920 x 1080 screen. Checked only against the review's words about the bare boulder ("a dim shape" near 43 m), which it matches. No picture from the game was taken; how a bare TNT cart shows in the ride is not proven.
- **The script stops if** a sketch could be passed at any lean up to 60 degrees, or comes within 0.3 m of a cart in the next lane that leans toward it. The least room is 0.55 m, beside the cart off its rails.
- Not drawn: a cart on its side (no longer "filled to the brim"); the explosion (theirs, for later).
