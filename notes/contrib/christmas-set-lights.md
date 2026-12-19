# Christmas lights on the tunnel sets

Contributor: Haley, via Claude Code on her Mac, 2026-12-18. Branch `christmas-set-lights`, built on `christmas-lights` (the cart lights, `notes/contrib/christmas-lights.md`; its pull request is reviewed and merged first).

## What it is

In December, every fifth tunnel set (the square timber arch of a timbered stretch, R10: two posts and a cap, a set every 4 m, so a lit one every 20 m) is wrapped in the same classic multicoloured Christmas lights as the cart: one dark green string from the ground up one post, across the cap and down the other, an even spiral along the whole of each, with bulbs pointing out of the wood. Like the cart's, the bulbs glow but light nothing, don't blink, and appear only in December.

## Decisions (the contributor's answers; the recommended option was offered first each time)

| Question | Her answer |
|---|---|
| What and where | Her words: *"I want to add more christmas lights with the same december only limitation for the holiday season. I want to add it to the tunnel set specifically wrapped around the cap and the post"* |
| Which sets | First **every set**; after the play-test, **every fifth set** (every 20 m): *"the lights are way to busy now and its slowing down the game. I don't like it on every single one, I think it would be better to be every 5"* |
| How tight a wrap | **One turn every 40 cm** |
| How much of the wood | **The full length** of both posts and the cap (play-test: *"The lights on the cap and post don't go all the way through the piece of wood.. They look too short"*). Where another timber joins: first **the string hops over on the free side**; after the second play-test (*"the string doesnt wrap around the post next to the knee brace or the cap and knee brace section"*) she chose wrapping the braces too, which turned out not to fit (below), and then **the wire tucks behind the joints**: one even spiral, the wire squeezing behind a brace or girt end for a few centimetres, any bulb that would land in that wood left out |
| Bulbs | **7 cm C9-style bulbs, 30 cm apart** (the cart's rounded shape scaled up; the cart's 4 cm bulbs would be specks at 4–30 m) |
| Pull request | **Its own**, built on the cart lights branch, so Carsen can take the cart lights first while the sets are still being reworked by the relay |
| Unchanged from the cart lights | The same five colours (red, green, blue, yellow, orange), steady, glow only (no `PointLight`), December only by the computer's local date at startup, no off-season switch |

## Chosen on her behalf (Claude's choice, not hers; change if Carsen or she prefers)

- **Only the posts and the cap** are wrapped (her words), not the girts or the knee braces.
- **How the string runs:** from 15 cm above the ground, one even spiral up each post to the cap's underside, up the post's outer front edge over the cap's end to its top front edge, one even spiral along the whole cap, and the same down the other post. Each spiral is whole turns from and back to that edge, the 40 cm pitch stretched a little to fit, so the string is one continuous piece. About 100 bulbs (≈ 30 m of wire) per lit set.
- **At the joints** (the knee brace's foot and the girt ends at a post's top, the post tops and braces under the cap): the wire runs on through them 1.2 cm off the wrapped timber, so it disappears behind the joining wood for a few centimetres; every bulb is tested against the set's other timbers and the lamp (`set_solids`) and left out, with its socket, if any of it would be inside one. The colours keep their order either side. Carsen's L1 rule is that nothing clips: the bulbs never do; the wire does, on purpose, at the joints (her choice). Recommended to her as the realistic look and flagged in the pull request.
- **Why not wrap the braces** (her first pick for the corners, which Claude had recommended without checking the sizes): a knee brace is ≈ 85 cm long with both ends buried in the post and the cap, leaving ≈ 15 cm a spiral could go round without hitting wood, under half a 40 cm turn. Claude told her so before building and offered the tuck instead.
- **Wall lamps:** the string still hops past a lamp on the post's outer front edge (12 cm clear above and below the housing) rather than tucking behind it.
- **Bulbs point out of the wood**, square to the face they sit on (diagonally out of the edge along the straight runs), the way wrapped lights sit; not hanging down like the cart's.
- **The spiral is square:** the wire runs flat along each face and turns at the corners, 1.2 cm off the nominal faces (the hewn facets only sink into the wood). The wire is 1.2 cm thick (the cart's is 6 mm) so it reads from the cart. Five-sided bulbs and sockets, since there are thousands of them.
- **Which sets:** `set_lit`, the sets at multiples of 20 m along the track.
- **Built with the chunk**, in `set_lights.rs` beside `frames::build_frames`, on the same sets (`set_stands`), only when the cart lights' `CartLights` resource exists (December). Per chunk: one wire mesh and one mesh per colour sharing the cart string's five emissive materials, so six draw calls per chunk however many sets it has. No shadows.
- **Which post has a lamp** is `lamp_side_at`, the rule of `track::build_lamps` (every 14 m snapped to the nearest set, alternating sides); a test checks it against the lamps `build_lamps` really hangs, so a change to the lamps shows up as a red test rather than lights through a lamp. (`build_lamps` became `pub(super)` for that test.)

## Tests (no window needed)

- `lamp_side_at` on known sets, and against `build_lamps` over 3 km of seed 7.
- Every fifth set is lit (`set_lit`); over 3 km of seed 7 each lit set (up to 40) gets 70–130 bulbs, all finite, no bulb vertex inside a post, the cap, a knee brace, a girt or a wall lamp housing (boxes built independently of `set_solids`), no wire vertex inside the cap or a post (but for the 3 cm tuck under the cap), and each unlit set gets none.

## Play-test (2026-12-18, her Mac, PS4 controller)

- First version (every set, wraps stopping short of the joints): *"the lights are way to busy now and its slowing down the game"*, and the wraps *"look too short"*. Changed to every fifth set and the full-length string above: about a quarter of the bulbs on screen.

- Second version (every fifth set, straight runs past the joints): ran smoothly (no frame hitches over 1.35 km of seed 7), but *"the string doesnt wrap around the post next to the knee brace or the cap and knee brace section"* (`christmas-set-lights/straight-runs-at-the-joints.jpg`). Changed to the tucked even spiral above.

- Third version (the tucked even spiral): her F8 note, titled *"Love this"*: *"this looks good"* (`christmas-set-lights/tucked-spiral-love-this.jpg`). No frame hitches over 2.15 km of seed 7. Done.

## Left open

- As with the cart lights, Carsen's review has to happen in December.
