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

## 2. The rock comes out the same on every machine

- **It already did, on Windows and Linux.** Measured before anything was changed: 14 places (seeds 3 and 5, about 250 to 1,000 m down), dug on Gaia and on zeus, were the same to the last digit: the hollows, what holds the lines, the drawn rock with its colours, timber, gravel and lamps.
- **One leak was open all the same.** How a cart flies over a hump or a jump (`track/flight.rs`) read the rails with glam's `slerp`, which calls the system's sine. The lines ask it whether a jump fits, the rock how much room to leave over it. It now reads them with `eval_samples_alike`, as the rock does everywhere else. Today's planner asks the same function.
- **No difference it made was ever seen**: with `slerp` put back everywhere the two machines still agreed, since the turns between two samples are so small. macOS was not tried; there is none to ask here but GitHub's.
- **Nothing else was found**, by reading what the rock, the supports and the dress ask outside `gen/mine/`: no other call of the system's functions, and hash maps are only looked things up in, never gone through in their own order. Work shared out over threads is put back in order.
- **Clippy now watches it:** its list of forbidden functions is on in `choose.rs`, `supports.rs`, `timber.rs`, `noise.rs`, `mesh.rs`, `rng.rs`, `track/flight.rs` and for the four functions of `density.rs` the rock asks. `eval_samples` and `interpolate` are on the list too. Seen to refuse a planted call.
- The copy of a place that a `--place` ride shows (`Ride::stands`) still asks today's `Track::eval`: that decides what is drawn when, not what stands where.

## 3. A mark for the rock

`gen/tests/same_rock.rs`: a number each for how carts fly, the hollows, what holds the lines, the drawn corners, the colours, and what stands along the lines.

- **`the_same_rock_every_time`** (in the gate): a chasm dug twice is the same, however the threads take turns. Seen to fail with a planted fault that goes by the order of a hash map.
- **`the_same_rock_on_every_machine`** (run by hand for now): prints the marks of a cavern, a chasm, a shaft and a tunnel ground. Windows and Linux agree on all four. Seen to differ on all four with a turn there and back by the system's sine planted in it.
- **Left, once `mine-roof` and `mine-passages` are through** (`impl-mine-2` says when): write the marks down as numbers and take `#[ignore]` off. GitHub then checks Linux and macOS at every push.

To compare two machines, from Git Bash in this folder:

```
T='test -p minecart_gen --test same_rock -- --ignored --nocapture'
tar -cf - Cargo.toml Cargo.lock rust-toolchain.toml crates | ssh carsen@10.0.0.1 "mkdir -p ~/minecart-chores && cd ~/minecart-chores && rm -rf crates && tar -xf - && ~/.cargo/bin/cargo $T" | grep Marks > target/linux.txt
nice -n 5 cargo $T | tr -d '\r' | grep Marks > target/windows.txt
diff target/windows.txt target/linux.txt && echo the same
```

**A trap:** two copies of the repository that share one build folder (`CARGO_TARGET_DIR`) run each other's programs. The first comparison with a planted fault was worth nothing for that reason and was done again.

## 4. Two tests nobody had seen fail

Both do, so neither was changed (`gen/mine/rock.rs`):

- `every_kind_of_rock_comes_up`: red with one kind left out (shares 50, 49, 0) and with one kind twice as often as the others (25, 25, 49).
- `the_kind_of_rock_holds_for_a_stretch_of_the_mine`: red with the kind drawn for each place by itself (1.5 places on end) and with stretches eight times as long (10.3).
