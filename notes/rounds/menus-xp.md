# The pause screen as a Windows XP desktop (side pane `menus-xp`)

Opus 5.6, high effort. Started 2026-12-25; the brief is in `night-panes.md`. **It is the game's pause screen since 2026-12-25**, on the user's word after riding with it (`notes/DECISIONS.md`); the old pause menu is gone.

## For the user

**What it is.** Pause, and the ride becomes the wallpaper of a desktop: a taskbar along the bottom with a green Tools button and a clock, and the pause menu as a window you can push about, put down into the taskbar and close. The Tools menu holds the options and the tools. It has the website's look: the same blue title bars, buttons and icons.

**How to see it.** Pause the game.

Pictures of the old and the new one (in this pane's folder):

file:///X:/Games/minecart-menus-xp/screenshots/menus-xp/index.html

**With the pad**

| Button | Does |
|---|---|
| D-pad or left stick, A | move, choose |
| B | one step back: closes the Tools menu, then the window in front, then goes back to the ride |
| Start | straight back to the ride |
| LB | the Tools menu |
| RB | the next window |
| Right stick | pushes the window in front |
| Y, X | same ride again, new ride |

Keyboard: arrows and Enter, Esc, T for the Tools menu, W for the next window, I J K L push the window; R, N and Q as before; digits typed on the seed's line go into the seed, and Enter rides it. The mouse does what it does in Windows.

**What there is**

- **The pause window:** resume, same ride again, new ride, seed, balance (easy or hard), display, quit. The seed's line has a left arrow, the number, a right arrow, Digits... and Ride; left and right go from one to the next, A presses it, and an arrow held down counts on, faster and faster.
- **Pick a Seed:** a number pad. Until now a pad could only step the seed by one.
- **Controls:** what does what; action first, then controller, then keyboard, as you wanted it for the website. Changing them comes later.
- **Display Properties:** window or fullscreen, and the small or the full readout.
- **About:** which build this is.
- **Tools menu, right side:** full readout, tuning panel, forces on the cart, next cart, fly the camera. They had only F-keys before.

**Answered 2026-12-25** (the user's words and choices are in `notes/DECISIONS.md`): it becomes the pause screen; "tools" in place of "start"; the seed's line; Y, X and the balance row stay.

**Still open**

- **The score card and the HUD in the same look?** ("Lets discuss as we work on the menus.") Part of the round `menus`.
- **The letters** are Tahoma and Trebuchet as they are installed on the player's machine; nothing comes with the game, and on Linux others stand in. An open font of our own would look the same everywhere.

## What I chose

- The desktop is always 600 of its own pixels high, so on a large screen the letters are large, to be read from a sofa.
- The ride is not darkened behind it. The pause window opens left of the cart.
- What the focus is on has a thick orange edge; XP's own thin dotted line cannot be seen from a distance.
- The X of the pause window goes back to the ride. A window that is put down leaves the whole picture to look at.
- Windows stay where they were left, also over the next pause; the pause window is always in front, on "Resume".
- A window cannot leave the screen. Changing a window's size is not built.
- A mouse that lies still does not take the focus from the pad.
- Ride rides the number shown, also when it is still the ride's own.
- From above or below the focus comes to the seed's line at the left arrow.

## How it is built

`crates/minecart/src/plugins/xp/`:

| File | Is |
|---|---|
| `windows.rs` | the window system, without drawing or devices: what is open, in front, where, the focus, the Tools menu |
| `look.rs` | colours (from `site/index.html`), letters, icons |
| `view.rs` | what is on the screen; the mouse |
| `mod.rs` | the pad and the keys, what each choice does |
| `script.rs` | `--menu-do`: a pad, a keyboard and a mouse for hidden runs |

- `menus.rs` is the score card. It also opens the pause, does every action (`perform`), and has the hotkeys and the typing of a seed for both.
- Icons: `assets/xp/icons.svg`, all our own; `scripts/xp-icons.ps1` makes the PNG that is built in.
- **A new window:** a name in `Win`, its `items` and `lines`, a function in `view.rs`. A new choice: an `Item`, and what it does in `Hands::act`.
- Looking at it without a window on the desktop: `minecart.exe --hidden --bot --window 1280x720 --pause-at 9 --shot-dir <dir> --menu-do "shot,lb,shot,down,a,wait,shot,quit"`. Set `MINECART_ROOT` to another folder, or the options it changes are the player's.

## What was checked (2026-12-25)

- Hidden runs, every picture looked at: all five windows and the Tools menu by pad alone; the mouse (hover, click, dragging a title bar), the keys; the swap to the old menu and back; a 4K screen and a narrow window; a note (F8) taken over the desktop. Riding a seed picked on the number pad and one typed on the keyboard, the same ride again, and flying the camera leave the desktop as they should.
- The tools name, the seed's line and holding an arrow (pad and mouse, also when the mouse leaves it), a 20-digit seed in a wide, a narrow and a 4K window: hidden runs, pictures looked at.
- Every test seen to fail on a planted fault.
- First ride by the user (2026-12-25, 20:29): "I can only pause once." The press that paused was taken as Resume from the second pause on; mended, with a test and hidden runs of several pauses.
- Not checked: Linux.
- Seen and left: the last line of help in the note box lies over the taskbar and is hard to read there.

## Not done

- Changing the controls; the score card and the HUD in this look; high scores.
- The website's features.txt says it since 2026-12-26 (the user's yes: `notes/DECISIONS.md`, about 12:30): "A new pause screen: a retro desktop with your ride as the wallpaper". The Planned line keeps what is not built, high scores and seeds as a word. plan.txt is unchanged: its "Menus" there is the round `menus` (the score card in the same look).
