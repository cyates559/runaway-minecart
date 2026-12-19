# Christmas lights on the minecart

Contributor: Haley (Carsen's partner), via her Claude, 2026-12-18. Branch `christmas-lights`.
Grilled in three rounds in a Claude chat (cloud session); built and play-tested in Claude Code on her Mac, per `CONTRIBUTING.md`.

## What it is

In December, the minecart wears a string of classic multicoloured Christmas lights around its top rim. The bulbs glow but don't light the tunnel. They hang in small swoops between hooks. The runaway cart gets the same string. The lights stay on the tub, still lit, when the cart crashes and tumbles.

## Decisions (the contributor's answers; the recommended option was offered first each time)

| Question | Her answer |
|---|---|
| Where on the cart | **Along the top rim**: one string all the way around the top edge (≈ 4.3 m around on the Planked preset: rim 1.3 m × 0.86 m), in small swoops between hooks |
| Colours | **Classic multicolour**: repeating red, green, blue, yellow, orange |
| Light the walls? | **Bulbs glow only**: emissive material, **no** `PointLight`/`SpotLight` (cost; Carsen: *"I love an optimized game"*) |
| Blinking | **Steady, no blinking** (she picked this over the recommended gentle twinkle) |
| When | Her own words: *"it should only appear only during december"*. Then **the computer's local date, December 1–31**, checked when the game starts |
| Off-season switch for testing | **"No, December only, no exceptions."** She declined the recommended F2 toggle / `--christmas` flag. No dev switch, no CLI flag. **Consequence:** the lights can only be seen in a window during December. Tests cover the month rule without a window. |
| Bulb count | **About 30, 15 cm apart** around the rim |
| Bulb look | (offered in the question, accepted) a small rounded **C7-style bulb about 3 cm long** on a **dark green wire** |
| Runaway cart | **Both carts**: the runaway gets the same string (she picked this over the recommended "only the player's cart") |
| Crash | **Stay on the tub, still lit**: the string is part of the tumbling tub in the ragdoll |
| Droop | **Small droop, about 4 cm**, hooks about 30 cm apart (so about two bulbs per swoop) |

## Chosen on her behalf (Claude's choice, not hers; change if Carsen or she prefers)

- **The date check:** a pure function `christmas_lights_on(month)`, true only for month 12, with unit tests (Nov 30 false, Dec 1 true, Dec 31 true, Jan 1 false). The app reads `chrono::Local::now()` once at startup into a resource (`ChristmasLights`). A game left running past midnight on Dec 31 keeps the lights until restart, which matches "checked when the game starts".
- **Geometry as pure mesh builders** next to `build_tub` in `cart_model.rs`, built from `CartStyle` so the string follows the rim on every preset (F4): `light_layout` (where the hooks and bulbs go), `build_light_wire` and `build_light_bulbs(&style, colour)`. One bulbs mesh per colour with five shared emissive materials, so the whole string is six draw calls per cart, not 30+.
- **The string's path:** a rectangle just outside everything at the top of the tub (rim band, corner caps, rim rivets), 1.5 cm clear of the steel, at the rim's height. The corners are hooks; the hooks on each side are spaced evenly, as close to 30 cm as the side allows; each swoop is a parabola sagging 4 cm; bulbs sit evenly along each swoop, as close to 15 cm apart as allowed, hanging straight down. On Planked that is 32 bulbs (the rectangle is a little bigger than the rim itself, so the string is ≈ 4.9 m long).
- **Bulb emissive strength** (`BULB_GLOW` in `cart_model.rs`), in the same range as the headlight; she was happy with it in the play-test.
- **Nothing clips** (the L1 rule): a test checks every wire and bulb vertex against the real tub mesh on every preset.
- **Where they attach:** child entities of the tub in `cart.rs` (`spawn_cart`), `runaway.rs` (the runaway's tub) and `derail.rs` (the ragdoll tub, which the runaway's crash uses too), spawned only when the resource says December. A style change (F4, F2 sliders) rebuilds the meshes in place, so every cart on screen follows.
- **Website:** no change to `site/` (it is not on the features list). Left for Carsen.

## Play-test (2026-12-18, her Mac, PS4 controller)

- The lights showed on the player's cart, on the runaway, and stayed lit on both tumbling tubs when the runaway rammed her (`christmas-lights/rammed-lights-stay-lit.jpg`).
- Her words: *"the light color is perfect and the shape. I would like them to be a little bigger"*. The bulbs and sockets are now 1.4× the first size (`BULB_SCALE`, the bulb about 4 cm long instead of 3 cm), and the string sits 2 cm off the steel instead of 1.5 cm so the fatter bulbs still clear it.
- After a ride with the bigger bulbs: *"They look good"*. Done.
- Seen in passing: on her Mac the first session's automatic derail screenshot came out all black (the second session's were fine). Not related to the lights.

## Left open

- Carsen's review has to happen in December (no off-season switch, by the contributor's choice), or he adds his own way to check later.
