# `site-layout`: the controls window's empty space, the guide on a phone

**Where it stands (2026-12-29, `site-layout`):** the user chose the tabs, and the small writing in the phone drawings is fine for now. Both are in `site/index.html` on the branch `site-controls`; the two trial pages are deleted (both in 32f5f217). Not on main, not live: that waits for the user's word.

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

# What was built (2026-12-29)

- **To look at, side by side:** `X:\Games\minecart-site-controls\target\site-layout\compare.html` (pictures; `target` is not in git, so it goes with the folder).
- **Idea 1, wider:** `site/idea-1-wide.html`. The desktop grows to about 1,560 px. *How to install* and *Controls* lie across the whole width with their parts side by side; the first window and the picture viewer end level. The guide's drawings grow to 900 px. Below 1,241 px wide nothing changes, so on a phone the controls stay a long list.
- **Idea 2, tabs:** `site/idea-2-tabs.html`. Riding / Pause menu and score card / Developer tools. The page keeps its shape; the window is as tall as its tallest tab, so it does not jump. It ends 58 px below *How to install* (the live page: about 30, the draft: about 500). It is shorter on a phone too.
- **The guide on a phone, in both and in `site/index.html`:** the drawings shrink to fit. The labels inside them are then about 5 to 6 px high at 360 to 430 px wide (12 on a desktop).

**Chosen by the pane:** the tabs' names; "Flag a moment" is explained under Developer tools, in both; in idea 1 a larger title in the first window, and the viewer no longer hangs lower.

**Checked** in Edge without a window: all 28 drawings of the guide at eight widths from 360 to 1920, none wider than its frame (before: 24 of 28 were, up to 700 px). Every tab of the controls clicked and looked at. The arrow keys move between the tabs. Not tried: a real phone, other browsers.

**Chosen (user, 2026-12-29):** *"tabs is fine and I think the small writing is fine for now"*. Done: the tabs page is `site/index.html`, the trial pages are deleted. Still open: going live, and the questions in `site-controls.md` (names in the guide). `target/site-layout/compare.html` keeps the pictures of both.
