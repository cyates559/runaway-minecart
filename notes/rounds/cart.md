# `cart`: the user's tuning as the default, and flanges inside the rails

**Where it stands (2026-12-28, orchestrator):** briefed, starting (Opus 5.6, high effort). Keep this paragraph true.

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
