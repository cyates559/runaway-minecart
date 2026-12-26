# The pause screen as a Windows XP desktop (side pane `menus-xp`)

Opus 5.6, high effort. Started 2026-12-25; the brief is in `night-panes.md`. **The old pause menu is still what a player gets**, until the user has said yes to this one.

## For the user

**What it is.** Pause, and the ride becomes the wallpaper of a desktop: a taskbar along the bottom with a green Start button and a clock, and the pause menu as a window you can push about, put down into the taskbar and close. The Start menu holds the options and the tools. It has the website's look: the same blue title bars, buttons and icons.

**How to see it.** Pause the game and **click the left stick** (or press **X** on the keyboard). It is remembered; the same press brings the old menu back. Or start the game with it, from `X:\Games\minecart`:

    .\scripts\play.ps1 --menus xp

Pictures of the old and the new one (in this pane's folder):

file:///X:/Games/minecart-menus-xp/screenshots/menus-xp/index.html

**With the pad**

| Button | Does |
|---|---|
| D-pad or left stick, A | move, choose |
| B | one step back: closes the Start menu, then the window in front, then goes back to the ride |
| Start | straight back to the ride |
| LB | the Start menu |
| RB | the next window |
| Right stick | pushes the window in front |
| Y, X | same ride again, new ride |

Keyboard: arrows and Enter, Esc, S for the Start menu, W for the next window, I J K L push the window; R, N and Q as before. The mouse does what it does in Windows.

**What there is**

- **The pause window:** resume, same ride again, new ride, seed, balance (easy or hard), display, quit.
- **Pick a Seed:** a number pad. Until now a pad could only step the seed by one.
- **Controls:** what does what; action first, then controller, then keyboard, as you wanted it for the website. Changing them comes later.
- **Display Properties:** window or fullscreen, and the small or the full readout.
- **About:** which build this is.
- **Start menu, right side:** full readout, tuning panel, forces on the cart, next cart, fly the camera. They had only F-keys before.

**Please answer**

1. **Does it become the pause screen**, and the old menu goes?
2. **Y for "same ride again" and X for "new ride"?** One press and the ride is gone, as with R and N today. (On the number pad X takes a digit away and Y rides the seed, so that a slip there costs nothing.) They work on this desktop only; the score card would get them too if you like them.
3. **Is easy or hard balance something for players?** It was on Tab only. It stands in the pause window now.
4. **Display stands in two places**, the pause window and the Start menu. You said the pause window is for the running ride and the Start menu for options: should it leave the pause window?
5. **The letters** are Tahoma and Trebuchet as they are installed on the player's machine, as on the website; nothing comes with the game. On Linux others stand in. Or an open font of our own, the same everywhere?
6. **The score card, and the HUD:** in the same look? ("Lets discuss as we work on the menus.")
7. **Icons on the desktop** at the left, as on the website? I left them out: they cover the ride.

## What I chose

- The desktop is always 600 of its own pixels high, so on a large screen the letters are large, to be read from a sofa.
- The ride is not darkened behind it. The pause window opens left of the cart.
- What the focus is on has a thick orange edge; XP's own thin dotted line cannot be seen from a distance.
- The X of the pause window goes back to the ride. A window that is put down leaves the whole picture to look at.
- Windows stay where they were left, also over the next pause; the pause window is always in front, on "Resume".
- A window cannot leave the screen. Changing a window's size is not built.
- A mouse that lies still does not take the focus from the pad.
- In the seed's row A opens the number pad while the seed is the ride's own, and rides it once it is another; the button beside it says which.

## How it is built

`crates/minecart/src/plugins/xp/`:

| File | Is |
|---|---|
| `windows.rs` | the window system, without drawing or devices: what is open, in front, where, the focus, the Start menu |
| `look.rs` | colours (from `site/index.html`), letters, icons |
| `view.rs` | what is on the screen; the mouse |
| `mod.rs` | the option, the pad and the keys, what each choice does |
| `script.rs` | `--menu-do`: a pad, a keyboard and a mouse for hidden runs |

- `menus.rs` still opens and ends the pause and does every action (`perform`); while the desktop is up it keeps only its hotkeys and the typing of a seed.
- Icons: `assets/xp/icons.svg`, all our own; `scripts/xp-icons.ps1` makes the PNG that is built in.
- **A new window:** a name in `Win`, its `items`, a function in `view.rs`. A new choice: an `Item`, and what it does in `Hands::act`.
- Looking at it without a window on the desktop: `minecart.exe --hidden --bot --window 1280x720 --pause-at 9 --menus xp --shot-dir <dir> --menu-do "shot,lb,shot,down,a,wait,shot,quit"`. Set `MINECART_ROOT` to another folder, or the options it changes are the player's.

## What was checked (2026-12-25)

- Hidden runs, every picture looked at: all five windows and the Start menu by pad alone; the mouse (hover, click, dragging a title bar), the keys; the swap to the old menu and back; a 4K screen and a narrow window; a note (F8) taken over the desktop. Riding a seed picked on the number pad and one typed on the keyboard, the same ride again, and flying the camera leave the desktop as they should.
- 14 tests, each seen to fail on a planted fault.
- First ride by the user (2026-12-25, 20:29): "I can only pause once." The press that paused was taken as Resume from the second pause on; mended, with a test and hidden runs of several pauses.
- Not checked: Linux.
- Seen and left: the last line of help in the note box lies over the taskbar and is hard to read there.

## Not done

- Changing the controls; the score card and the HUD in this look; high scores.
- The website's features.txt and plan.txt are not touched: anything under `site/` goes live, and this waits for the user's yes.
