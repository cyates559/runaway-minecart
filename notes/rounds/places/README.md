# The test mine: the program behind the films

Throwaway programs from 2026-12-23 that lay out a mine from a seed and draw a ride through it. The user on the two ride films: *"The vibe and the mystery and the spaghetti and the busyness... it's all there ✨ and it's perfect"*, and that they *"look" awful*, which was not the point. They are kept as the yardstick and as the starting point for `mine-1`. They are **not part of the game**, no gate checks them, and `mine-2` deletes this folder once the game digs and draws what they did (`mine-1` lays no rock and leaves it).

The programs are stored as text (`places.rs.txt`), because the gate builds and tests the whole game for any `.rs` file in a commit, and cargo never reads these. They get their real names back in your copy (below).

| Folder | What it is |
|---|---|
| `test-mine/` | The mine of the films: places, doors, lines, links, rock, timber, pictures. Plain Rust, no libraries |
| `real-bends/` | A critic's version that searches with bends as wide as the game's banked ones and, with `--real 1`, lays the found lines again in the game's own pieces: `real4.rs` with `core6.rs`. `lap.rs` writes out one line for `mine-1`'s first ride: `first-ride.txt`. `wide2.rs` with `core5.rs`: three lanes across a wide door |
| `critics/` | Three critics on the design, word for word: the builder, the rider, the doubter |

The films, the drawings and a page that explains how one cavern was made: `X:\Games\minecart\screenshots\w2e\index.html` (not in git).

## Running it

```
# in Git Bash; first copy test-mine/ to a folder outside the repo and go there: it writes its files where it runs
for f in *.rs.txt; do mv "$f" "${f%.txt}"; done
rustc -O --edition 2021 -A warnings places.rs -o places.exe
B="--n 6 --nk 9 --tries 20000 --links 14 --y 32 --area 45000 --rough 1.6 --arch 1 --archrise 0.45 --keep 80 --rmax 200 --threads 6 --gap 0 --depth 250 --seed 3"
./places.exe $B --metres 3400 --ride 1 --list 14    # fourteen rides, each with how open it is
./places.exe $B --metres 3400 --ride 12 --from 94 --every 3.8    # a sheet of pictures along ride 12
```

It takes about a minute on six threads. `--film 1 --wide 960 --high 540 --fps 24 --secs 150` writes a film to standard output (y4m). The films were ride 2 from the start for 150 s (`ride_open`) and ride 1 for 90 s (`ride_tight`). Ride 1 is the least open of the fourteen and winds the least at its start (855 degrees a km against 1,256 for the mine). Checked on 2026-12-23: the saved files compile and make the same mine.

`real4.rs` and `wide2.rs` use the game's crate. Both compile with plain `rustc` once `glam` and `minecart_gen` have been built as libraries (`rustc --crate-type rlib`), or as examples of that crate in a scratch copy:

```
rustc -O --edition 2021 -A warnings --extern glam=libglam.rlib --extern minecart_gen=libminecart_gen.rlib -L . real4.rs -o real4.exe
C="--tries 20000 --links 14 --y 32 --arch 1 --archrise 0.45 --keep 80 --threads 6 --depth 250 --seed 3 --real 1 --rounds 3"
./real4.exe --n 6 --nk 9 $C              # the critic's counts, about two minutes
./real4.exe --n 2 --nk 9 $C --lap 1      # the pieces of the first ride, seconds
```

The window of 36 places gives the same first ride as the window of 324.

## How it works

All lengths in metres; the numbers are for 250 m down, seed 3.

1. **Places.** One centre in every box 220 wide and 830 x tan(slope) tall (85 at 250 m down), moved off the box's middle by up to 0.36 of its width and 0.2 of its height; columns of boxes start at different heights. A place is the rock nearest to its centre, with height counted 2.2 x 90 / the box's height (2.34 times here).
2. **Doors.** Two neighbours work out from their own centres and those of their neighbours, and from nothing else, whether there is a door between them, where, how high and which way it points. Each place sends lines to about three lower neighbours and makes sure of at least one from above. Ways in lie at least 14 x the box's height / 90 above a place's middle (13 here), ways out as far below. The first 30 behind a door are kept free. Where the centres are at most 260 apart and little apart in height, the door is an arch (30 to 54 wide, 22 to 36 high), so that two caverns run together.
3. **Strangers.** Two to four lines go from a way in to a way out. For each, up to 20,000 random routes out of bends and straights; a route is dropped if it leaves the place, runs into itself or comes too near an older line; of the first 80 that work the best ride is kept. Two tracks pass with 5.5 between their rails, or cross level.
4. **Links** from one line to another: one split, one join, falling 3 to 28, at most 260 long. They are the choices.
5. **Rock last.** Lumps of 4 are taken out from the middle of the tangle outwards, each only if every track stays held (rock under it and on down for 16, a wall within 6.5, a trestle to 16, a gap of at most 13 in a bend and 36 on a straight) and no rock is left hanging by less than 8. It stops at 45,000 m² of rock face a place. That number is what stops it in all 324 places tried.

## What is known to be wrong with it

- **Bare bends.** No eases, no banks, no switch leads. With the game's sizes 13 of 2,060 doors get no line (3 with bare bends), and choices halve.
- **Too little open space**: a quarter of the ride looks open. With 120,000 m² a place it was half, and 5.4 m of every km of track were held by nothing instead of 1.6.
- **It winds** about 1,250 degrees a km against 520 in today's game. `--turn` does not limit that; it only says where winding begins to cost points.
- **Many lines are too slow for their depth:** 40 to 48 percent of the minutes are more than 10 percent off the usual speed without leaning, because a line's slope may lie anywhere within 1.5 degrees of the usual and bends cost speed (run, seeds 3 and 5).
- **The kinds of place look alike.** The habit is only the outline the lines are drawn through.
- **Two doors can run into each other**, which costs up to 25 s (more when the PC is busy) and leaves doors unserved.
- **Not in it at all:** lanes, plunges, jumps, humps, obstacles, the top of the world, the game's own rock and supports.
- Everything was looked at for one seed, nearly always 250 m down.

## The new mine's own track in the films' rock (`new-mine/kinds.rs.txt`, 2026-12-23)

`kinds.rs` puts places of `minecart_gen::mine` into the renderer above, one at a time, to see from the cart what kind a place is. To run it: copy `test-mine/` to a scratch cargo project that depends on `minecart_gen` and `glam` (`places.rs` becomes `src/main.rs`), then

- in `main.rs`: `use minecart_gen as mg;` and, as the last line, `include!("kinds.rs");`; in `rest.rs`: rename `main` to `main_old`;
- in `Heart::deep`, before the last line, upright walls: `match self.kind { 2 => return (u * u + v * v).sqrt().max(w.abs()), 1 => return (v.abs() / (1.0 - 0.75 * u.powi(6)).max(0.05).sqrt()).max(u.abs()).max(w.abs()), _ => {} }`, and the 6 m added to `a` and `b` only for kind 0.

`kinds.exe --kind 1 --skip 0 --threads 3 --area 200000 --rmax 62 --tall 25` writes a sheet of twelve pictures along the ride (kind 0 cavern, 1 chasm, 2 shaft, 3 tunnel ground; `--skip` takes the next place of the kind). With `--film 1 --secs 24 --fps 24` it writes a film (y4m) to standard output, for ffmpeg; about 40 s a film on six threads.
