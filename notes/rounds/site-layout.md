# `site-layout`: the controls window's empty space, the guide on a phone

**Where it stands (2026-12-29, orchestrator):** briefed, starting (Opus 5.6, high effort). Keep this paragraph true.

## The user's words (2026-12-29)

*"My thoughts on the site are: A) when viewing the website on desktop, there's a huge empty space that came into existence recently by way of the controls menu getting longer.  A couple ideas to fix that: 1 make the layout more flexible somehow and take up more space sideways; 2 split the controls menu into tabs so that it shortens up.  B) On mobile, the field guide pictures sometimes scroll horizontally, we should make them shrink instead of scroll in that case."*

## The job

Work in the folder `X:\Games\minecart-site-controls`, branch `site-controls` (the new controls window and Field Guide drawings, **not live**); bring it up to today's main first.
- **A:** find the empty space and try both of their ideas. Show them side by side; they choose.
- **B:** the guide's drawings shrink to fit a phone, no sideways scrolling. An earlier pane kept the scroll because labels get small; do what the user asks and show a phone-width picture, so they see the labels.

## Ends in

Two local pages they can open (one per idea for A, B in both), pictures at desktop and phone width, and a line to me. **Nothing of `site/` lands on main: a push of it goes live** (`notes/PROCESS-release.md`).

## Note

The controls window describes the download: the pad changes now being built (`pad-menus`) do not go into it yet.

## Read now

This file; `notes/rounds/site-controls.md` on the branch; `notes/PROCESS-release.md`.

## If it cannot be done

`.\scripts\tell.ps1 orchestrator "<text>"`. When your memory is first summarized: say so at once, commit, write where things stand at the top of this file.
