# `tuning-panel`: the F2 panel in the XP theme, friendlier

**Where it stands (2026-12-28, orchestrator):** briefed, starting (Opus 5.6, high effort). Keep this paragraph true.

## The user's words (2026-12-28)

*"we can also have a pane work on the tuning panel, make it fit the XP theme... we'll have a whole UI library sooner or later haha... we can explore how to make it a bit more user friendly as well"*

"XP theme": find what already looks that way (the website, `site/index.html`, and whatever the game's own menus do) and match it. A UI library is where they see it going, not this job; keep the parts reusable where it costs nothing.

## The job

Explore first. Pictures (a page of mock-ups, or shots of a throwaway build) of the panel in that theme, with two or three ways to make it easier to use: how it is grouped, what a player sees first, names in plain words, reset and copy. What each would take. Say what is in today's panel that a mock-up leaves out.

**Then stop.** The user chooses; nothing is built into the game before.

## What has to stay true (for the build later)

Every value there today can still be set; **Copy tuning** writes the same file (`notes/tuning/latest.toml`), since their numbers come to us through it; F2 shows and hides it.

## Whose files

`crates/minecart/src/plugins/tuning.rs` is `cart`'s until the cart is on main (it adds a flange thickness slider there). You read it and change nothing that is landed. `site/` is nobody's.

## Read now

This file; the top of `plugins/tuning.rs`; the style block of `site/index.html`.

## If it cannot be done

`.\scripts\tell.ps1 orchestrator "<text>"`. When your memory is first summarized: say so at once, commit, write where things stand at the top of this file. The user comes first on the PC: build and run nothing while their `minecart.exe` runs.
