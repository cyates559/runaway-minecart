# mine-chores: the mine's code in order, and the same rock on every machine

Side pane, 2026-12-25 (Opus 5.6, high effort; worktree `X:\Games\minecart-mine-chores`). The brief: `night-panes.md`, "mine-chores". Nothing here changes what the user sees or rides.

## 1. `gen/mine/lines.rs` split up

It had 2,026 lines, 1,400 of them one `impl Work`. Now `lines.rs` holds what a line is and the order a place is dug in (about 480 lines), and the rest lies in `gen/mine/lines/`:

| File | What is in it |
|---|---|
| `find.rs` | Finding one line: the stops of its kind of place, a way by them, which way is best |
| `links.rs` | The links between lines, which are the choices: seats for switches, detours, joins |
| `road.rs` | Lanes (it was there before) |
| `hops.rs` | Small drops and humps in the straights left over |
| `moves.rs` | A way seen from above and in height |
| `clear.rs` | Whether a way is free; the grid of the lines laid |
| `lay.rs` | A way becomes track, at about the usual speed |

- **Moves only.** A script cut the file by item; every line of the old file is in the new ones (counted, `pub(super)` and wrapped signatures aside), and `the_same_mine_on_every_machine` is green with its numbers unchanged.
- One comment had slipped onto the wrong function (`join`'s stood over `detour`); it is back over `join`.
