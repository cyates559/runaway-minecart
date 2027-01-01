# `mac-ready`: the cleaned-up game on the user's MacBook, and what their release rides say

**Where it stands (2026-12-31 17:41):** briefed. Pane: Opus 5.6, high effort.

## The user's words (2026-12-31)

*"I want to be able to test out the code optimizations you've made on my mac, I ran that command, can you get it setup?"* Earlier: *"I tried out the release many times today and last night, had a crash or two and noticed a weird visual artifact in one spot."*

## The way in

`ssh -o HostKeyAlias=10.0.0.172 -p 2222 carsen@localhost`: a tunnel they opened from the MacBook, which they are using. It closes when they press Ctrl+C or it sleeps; then report and wait. Nothing on their Mac is changed outside the folder you make and one file on the Desktop: not their checkout `~/Documents/minecart`, not the installed release or its folder, no settings. No window of the game opens without their say; a `--hidden` start is fine. Leave no program running.

## Ends in

1. Today's main (the clean-up, **not** `wall-and-floor`), built in release in a folder of your own on the Mac, and one file on their Desktop to double-click that starts it, with its own copy of the game and its own notes folder, starting from a copy of their release settings. Started `--hidden` once. Tell them how to ride the same mine number as in the release.
2. **What the five release sessions say** (`~/Library/Application Support/Runaway Minecart/notes/playtest`): copy them here under an ignored `notes/playtest/`; for each crash (the program closing, or a cart wreck that should not have been) and the odd picture they saw: mine, place, what the log says, likely cause. Say which it was for each; mend nothing.

Report each to the orchestrator as it is ready, the file first.
