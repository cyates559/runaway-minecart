# `cart`: the user's tuning as the default, and flanges inside the rails

**Where it stands (2026-12-29, `cart`):** approved by the user (*"this all looks great, we can make the default 4cm and I approve"*) and landed on main, with a recess of 4 cm. **Left, none of it started:** their other thoughts on the cart (a bit bigger, maybe variations: not said yet, see below), and the website's Field Guide, which draws the cart of the download (due with the release).

## The user's words (2026-12-28)

*"I'll keep playing with the tuning, but here's a less exaggerated version of the cart that I worked on just now. [the Copy tuning snapshot] ...I'll test with that for a while in our future tests if you can make sure that gets set as the default tuning, and I'll continue to tune it as I test your work.  I know that I want the flanges of the wheel to actually sit inside of the rack (it clips through the steel rail right now)"*

"Rack" is read as "rail". Earlier the same day: *"we need to do another pass at the cart.  I have a lot of thoughts about the cart, I think I want to make it look a bit bigger"*, and they may want a few variations. **The rest of their thoughts are not said yet: build none of them.**

## The job

1. **Their snapshot becomes the default.** It is `notes/tuning/user-2026-12-28.toml`, exactly as their panel wrote it. The `[cart]` section is what they worked on. Compare every other section with today's defaults and **tell me each difference before changing it**. Their `preset = "custom"`: the default cart is these numbers; keep the named presets.
2. **The wheel flanges sit inside the rails** and no longer cut through the steel, at their wheel sizes and also when they move the sliders.

## Ends in

Pictures from close by, before and after, of wheel and rail (also in a curve, on a switch and tipped on two wheels), to me; and `ride-cart.cmd` in your folder, its own copy of the game, ridden hidden. Land nothing before the user has ridden it.

## What has to stay true

How the cart rides and what it fits past: say if the new measures change either (the body's physics constants are apart from the look; lanes, obstacles, the riding camera). The December lights sit on the tub. The runaway and the wreck use the same cart.

## Note

The user goes on tuning: their panel writes `X:\Games\minecart\notes\tuning\latest.toml`. Never write there. Your ride file must not override later tuning of theirs without saying so.

## Whose files

`cart_model.rs`, the cart's presets, `rail` drawing where the flange needs it. `mine/` belongs to other panes.

## Read now

This file; the top of `crates/minecart/src/plugins/cart_model.rs`.

## If it cannot be done

`.\scripts\tell.ps1 orchestrator "<text>"`. When your memory is first summarized: say so at once, commit, write where things stand at the top of this file; a fresh pane goes on. The user comes first on the PC: build and run nothing while their `minecart.exe` runs.

## What was built (2026-12-28)

**The snapshot against the defaults:** only `[cart]` differs. Every other section is today's default to the last digit; `roll_mode = "Kinematic"` is what the game starts with already (`player_params`). So nothing else was changed.

- **Their numbers are the default**, as a sixth preset, "Tuned". The five named ones stay. Three of those got a tub narrower at the bottom, so that the flange clears it: Chunky 0.26 to 0.245, Low & long 0.28 to 0.255, Ironbound 0.27 to 0.238 (half widths, metres).
- **The flange** begins past the rail's head (`CartStyle::flange_from`: head, wobble, 6 mm of play, and what the tightest curve, 8.5 m, takes) and is the wheel's inner edge. Before, it began 11 mm from the rail's middle, on a head that reaches 33 mm.
- **Each axle is drawn on the rails under it** (`cart::Axles`): moved by 7 mm at most and turned by 2 degrees in the tightest curve at their wheel spacing. The runaway's too.
- **On two wheels** the drawn cart rests on the edge of the rail's head. It sank about 2 cm into the steel at 30 degrees. Not asked for; found by the check.
- **Level crossings:** the rail that runs on ends a little sooner beside the other line's, so that the flanges pass (`crossing_voids`). Only the test laps have crossings; the endless mine has none.

**The check** (`wheels_tests.rs`, 12 s): the drawn wheels against the drawn rails, on a straight, in 8.5 m curves both ways, flat and tipped to 30 degrees, for every preset and the ends of the wheel sliders; and the default cart over every way of the laps `switches` and `crossings`. It failed everywhere on the old wheel. Hard mode tips to 45 degrees: there the tread still touches by about 2 mm more than the check allows, in the tightest curve.

**Does it ride or fit otherwise?** It rides the same: the sim does not know the look. Obstacles go by a fixed outline 1.30 m long. The drawn cart is about 1.63 m long now (1.44 before), so its nose is about 10 cm deeper in a boulder when the wreck begins. It is narrower than the outline. The wreck's body follows the look: longer and narrower than before.

**The hidden ride from `ride-cart.cmd`** (15:31 to 15:42, mine 1, 1920x1080): 600 s, 11.5 km, no error, no wreck; pictures a second 246, least ten seconds 208, longest picture 26 ms. A second one was made to crash at 25 s: the wreck looks as before. Its game, `target/ride/cart/minecart.exe`, is that of dea2e3f0; only tests and notes have changed since. The whole gate has not run yet; it runs at the landing.

**Left:** the website's drawing of the cart still shows the old default (`site/index.html`, the user's word first).

## The second version (2026-12-28, evening)

The user: *"I like the new wheels except the flange needs to be a bit thicker. giving the new cart tune a second look I definitely like the old cart still, but with the new wheels, if I can tune the flange thickness I'll go in and tune that"*.

- **"Tuned", the default,** is now the body of "Planked" on the wheels of their snapshot (radius, thickness, spokes, holes, hub, rim). The axles are where the old body had them. How much the steel's shade varies is one number for body and wheels: the old body's. Their long cart is no longer a button; its numbers stay in `notes/tuning/user-2026-12-28.toml`.
- **`flange_thickness`** is a number of its own: 0.018 m (0.010 in the version they rode), slider 0.004 to 0.04 under "Wheels", saved by Copy tuning. It grows inward, away from the rail. The wheel's own thickness no longer changes the inside.
- **Chunky, Low & long and Ironbound have their old tubs back.** The first version narrowed them for nothing: the formula for the room between wheel and tub counted the planks twice.
- **The panel's "wheel clearance" is measured** on the drawn meshes (`CartStyle::wheel_clearance`): 55 mm on the default, over 20 mm with the thickest flange.
- **The open F2 panel no longer makes a named cart "custom"**: its colour buttons handed every colour back a hair off.
- The cart is as long and as wide as before the round again, so what "Does it ride or fit otherwise?" says above about its nose and the wreck no longer holds.

## The user's evening ride (2026-12-28, 21:15 to 21:35)

Their note (F8, 21:18): *"this tuning is more what I'm after, but the rim looks too flat, it needs more "depth"... idk how to describe it, but I can't make the inner part deeper.  help me learn words"*

- **The tuning they copied at 21:17** is kept in `notes/tuning/user-2026-12-28-evening.toml`. Against "Tuned", only the wheel changed: `wheel_half_thickness` 0.0545 -> 0.02, `flange_thickness` 0.018 -> 0.0365, `rim_depth` 0.07 -> 0.061.
- **Why it looks flat (read from `build_wheel`):** the disc's half thickness is 0.45 of `wheel_half_thickness`, so it lies 0.55 of it behind the rim's outer face: 30 mm on "Tuned", 11 mm on theirs. A narrow wheel is always a flat one, and no slider changes that. `rim_depth` sounds like it, but sets how broad the ring is, seen from the side.
- **Words:** tread (rolls on the rail), flange (the edge beside the rail), rim (the outer ring), web (the disc with the holes), hub (the middle), and what they miss: the **recess**, how far the web lies behind the rim's face. A web that is curved instead of flat is **dished**.
- **Proposed, not built:** a slider for the recess, apart from the wheel's width. The user's to decide.

## The third version (2026-12-29)

The user said yes to the proposal above (through the orchestrator).

- **`recess`** (`CartStyle`): how far the web, or the spokes, lies behind the rim's outer face. 0.03 m on "Tuned" for the user's ride, 0.04 since they approved; slider 0.005 to 0.08 under "Wheels", saved by Copy tuning. A recess deeper than the wheel ends just before the flange's back; the hub grows inward with it. The other presets keep the recess their width gave them.
- **"Tuned" has the wheels of `user-2026-12-28-evening.toml`:** half thickness 0.02, rim 0.061, flange 0.0365.
- **The gaps at switches are longer** (`RAIL_SPLIT_SEP` 0.12 -> 0.145 m between the rails' middles): that flange is 8.4 cm inside the rail and cut into the inner rails there, up to 3 cm deep. `wheels_tests` now rides both laps with the thickest flange of the slider.
- **A wreck's loose wheels** have a body as wide as the drawn wheel (`wheel_span`). It was as wide as the tread alone: on these wheels they would have lain about 6 cm deep in the floor.
- `rim_depth` says on the panel what it does: how broad the ring is.
