# `mine-roof`: rock over a track is held too

Side pane beside `impl-mine-2`, from the night of 2026-12-25 (Opus 5.6, high effort; worktree `X:\Games\minecart-mine-roof`). The brief: `night-panes.md`, "`mine-roof`". The user is away; what they should answer is at the end.

## In short

Riding a place of the new mine, there is now open air over the track up to a roof that is thick, not slabs and thin pillars.

- **Step 1, leftovers in the open cave: done.** Track under thin rock that carries nothing: 13.5 percent before, 0.3 after (the three places that can be ridden, 9.2 km).
- **Step 2, rock between two tracks: next.** Track under rock thinner than 16 m that another track lies on: about 12 percent, as before.

## Step 1: leftovers in the open (2026-12-25)

**Most of it was never asked for by any track.** Of the 4 m lumps only 4 to 9 percent of the spots had thin rock over them; as drawn it was 22 to 40. Four causes, each mended:

1. **A track's own drift was filled in again.** The lump over a track counted as open only with two open sides, so a drift with the cave right over it came out as a slab one lump thick (`Lumps::open_up`).
2. **Beds of rock hung in the air.** A track's bed spreads to 5.7 m each side and 7 m down, also where nothing lies under that side. It now ends where there is rock to stand on (`Rock::bears`).
3. **Lumps left over.** Thin rock over a track goes, lump by lump, wherever every track stays held without it (`Lumps::thin_over`).
4. **Sheets, stubs and thin pillars left by the smoothing**, finer than a lump: a sheet over a track goes as a whole, back to where the rock is thick, so no slot is cut through it (`Rock::trim`); columns under 6.4 m both ways and fins under 3.2 m go everywhere, but for rock a bed stands on (`Rock::shave`).

**What counts as thin** (`rock/over.rs`): straight up from three spots across the track, the first rock is under 16 m thick. **My choice, for the user to know:** in a closed tunnel 5 m of rock up to another track is enough. A rider in there sees one mass of rock; the first try at the full 16 m bit pockets into the solid rock round a shaft's tunnels.

**Kept true:** nothing unheld; what looks big from the cart 37 percent of the track before, 42 after.

**The check:** `tests/place_roof.rs`, three places and a tunnel ground, at most 1 m in 100. On the old rock it fails with 311, 646 and 198 m.

## Tools

- `examples/overhead.rs`: how much track lies under thin rock and what lies on it, `--each` for the longest stretches, `--digs "roof=0,trim=0"` for the old rock.
- `examples/kept/`: keeps the lines of a place in `target/lines/`. They take 8 to 100 s to find; a tool that only digs differently need not find them again. `overhead`, `rock_view` and `rock_cuts` use it. Changing the code that lays lines finds them anew.
- `rock_view --shots 2:139:180` looks back from line 2 at its metre 139, without building the game.

**The user's spots as line and metre** (seed and place in `NAMED`): cave 1,880 = 2:139; cave 2,413 = 0:128; cave 3,514 = 2:63; chasm 1,483 = 0:86; chasm 3,322 = 0:557; shaft 2,092 = 0:341; shaft 2,215 = 0:464.

## For the user

1. The caves have no thin rock pillars any more, since every one under two lumps went. Should some thick ones come back, as something to ride round?
