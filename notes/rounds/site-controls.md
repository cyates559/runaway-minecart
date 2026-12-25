# The website's controls window (side pane `site-controls`)

Opus 5.6, high effort. Started 2026-12-25; the brief is in `night-panes.md`. The change is one commit on the branch `site-controls`. **It is not on main and not live: that needs the user's word.**

## For the user

**What changed.** The controls window has three columns: Actions, Controller, Keyboard. It is sorted into riding, menus and developer tools. Every row was read off the code of the download (v0.5.0).

**Look at it here** (the Controls window, on the right under the screenshots):

file:///X:/Games/minecart-site-controls/site/index.html#controls

**What the old window got wrong or left out**

- "R: same ride again" sounded as if it worked while riding. It works when paused, on the score card and during a crash. The new window says so.
- Missing: the arrow keys, the D-pad, looking around, pause, skipping the crash, everything in the menus, easy or hard balance (`Tab`), the tuning panel, the screenshot key.

**Please answer**

1. May the new window go live?
2. Y for "same ride again" and X for "new ride", as in the list below?
3. Is easy or hard balance something for players? If so it gets a row in the pause menu, which the pad can reach.
4. How should a pad enter a seed? See the list below.

## What has no pad button today

The bindings are the same in the download and on main (`app/input.rs` has not changed since v0.5.0).

### For players

| Action | Keyboard | With the pad today | Suggested |
|---|---|---|---|
| Same ride again | R | choose *Retry seed* in the menu; after a crash A twice | **Y**, at the same times as R: paused, on the score card, during a crash. Not while riding, so a slip costs nothing |
| New ride | N | choose *New seed* in the menu | **X**, in the two menus only, like N |
| Easy or hard balance | Tab | **no way at all** | **A row in the pause menu**, no button. On 2026-12-04 you wanted no button spent on it; a row keeps to that. It could be remembered too: today every start of the game is on easy |
| Type a seed | digits, Backspace | the *Seed* row goes up or down by one, so a seed someone gives you is out of reach | **A on the Seed row opens the digits**: left and right pick one, up and down change it, A starts, B goes back. Belongs in the new menus |
| Window or fullscreen | F11 | *Display* in the pause menu | nothing more |
| Quit | Q | *Quit* in the menu | nothing more: a button for it would be pressed by accident |
| Type the words of a note | keys | not possible; the pad picks the note's label with the D-pad, saves with A or Start, drops it with B or Back | nothing more |

### Developer tools, keyboard only as you asked

F1 full readout, F2 tuning panel, F3 forces drawn on the cart, F4 cart styles, F5 the camera round the cart (Back opens the same one, with a note) with `[` and `]` for nearer and farther, F6 the old tube, F12 screenshot. On main also Page Up and Page Down, plus and minus, for the pace of a `--place` ride.

### Which buttons are taken

| Button | Riding | In the menus | In a note |
|---|---|---|---|
| Left stick | lean | choose | label |
| Right stick | look around | | turn the camera |
| D-pad left, right | lean | step the seed | |
| D-pad up, down | **free** | choose | label |
| A | skips a crash | select | save |
| B | **free** | leaves the pause menu | drop |
| X, Y | **free** | **free** | **free** |
| LT | brake | | |
| RT | kept for a push or gas (SPEC section 3) | | |
| LB, RB | slower, faster in a `--place` ride only (on the branches `impl-mine-1` and `mine-far-rock`, not on main yet) | **free** | **free** |
| Stick clicks | **free** | **free** | **free** |
| Start | pause | resume; on the score card the same ride again | save |
| Back | note | note | drop |

- **Zoom** is `impl-camera`'s to settle. D-pad up and down are free while riding and would leave LB and RB to the pace.
- `impl-camera` will have the left stick fly the camera in a note. The stick picks the label there today, so the label would be left to the D-pad.

## What I chose

- **`Tab` stands under Riding with a dash for the pad**, not under developer tools, because it changes how the ride feels.
- **Three developer tools are listed** (F1, F2, F12), the ones the README names. The old window had F1 only.
- **The long line about where notes are saved** moved under the table.
- The buttons have their Xbox names, and a line says so.
- The window is about twice as tall as before, so more of the wallpaper shows under "How to install" on a wide screen.

## Checked

- Drawn in Edge without a window: the whole page 1,400 wide, and the controls window at its desktop width and at a phone's. Nothing is cut off.
- Bindings and when each works: read from `input.rs`, `menus.rs`, `run.rs`, `camera.rs`, `tester_notes.rs`, `display.rs`, `hud.rs`, `tuning.rs`, `devtools.rs` at the tag v0.5.0. **Nothing was tried in the game itself.**
- From reading only: F12 saves into a folder `screenshots` in whatever folder the game was started from. On a Mac, started from the Finder, that may be one it cannot write to.

## Not touched

- `README.md` and `scripts/README-players.txt` have the old order (keyboard first), and R without saying when it works. To follow the window once it is approved.
- When a button changes, the window changes with the **release**, not before: it describes the download.

## Going live

On the user's yes: `.\scripts\push.ps1 -Land -Quiet` from this folder (one landing at a time, `night-panes.md`), then look at runawayminecart.com after about 80 s.
