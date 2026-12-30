# `track-rules`: the generator should not be able to make these mistakes

**Where it stands (2026-12-30):** brief written; nothing begun.

## The user's words (2026-12-30)

- *"the algorithm/formula that we use to generate the tracks/world should not be capable of these mistakes"*
- *"the stricter rules should apply to the track, so that track can't be so close together that it causes that spiral, right?  Then do we really need 2?"* ("2" was a final check that redoes a place; answered: not a redo in play, a test over many mines; a redo only if that test still finds some.)
- *"what actually caused the first room to have no door available?  I wonder if the track formula can create track that goes above the starting point (infinitely?)?  I think I noticed this in one of my last runs"*
- *"yes, start that pane and pause the walls"*

## The two faults (both on main, neither from `wall-and-floor`)

- **Mine seed 261 has no way in:** `mine/start.rs` `led_in` finds no line in the first place from a door above, so `way_in` is `None` and a ride would wait for ever. `every_mine_has_a_way_in` looks at seeds 1 to 60 only.
- **Mine seed 87, place 0,1,1:** a spiral that lies over itself, 64 m held by nothing. More unheld track is at switches over other tracks.

## The job, in this order

1. **Say what causes 261**, by running it (not by reading): no door above the first place, a door dropped in a clash, or no line that fits from it. `cargo run --release -p minecart_gen --example mine -- --seed 261 --n 1 --layers 1:2` separates the last from the first two; add temporary prints in `places.rs` for the rest. Count how many of many mines (a thousand or more) have no way in.
2. **Say whether track can be above the start** and whether the user could have seen it: which track it is, in a picture if you can.
3. **Count what is unheld** over many mines on main, split by cause (track over itself, switches, other). Then try rules on how track is laid, so that track over track leaves room for a support, and count again. Say what each rule costs: mines that change, switches and choices lost, digging time.
4. **A way in that cannot fail**, if possible without changing the mines that work today.

## Ends in

A short account to the orchestrator in plain words, with the numbers before and after, a picture of the spiral's spot before and after, and, if the rules hold, a file to double-click (`ride-endless-rules.cmd` in your folder, its own copy of the game). **Nothing lands without the user's yes**: the rules change what a seed digs, and the marks with it.

## Has to stay true

`rounds/W-requirements.md` (the track keeps falling; always held up; fair at any speed). The same mine from one seed on every machine. Generation free of Bevy. Only 0BSD code.

## Whose files

Your branch `track-rules`: `mine/places.rs`, `mine/start.rs`, `mine/clear.rs`, `mine/lines*`. `wall-and-floor` is paused and also changes `mine/lines*` (its branch is not yours to merge); `tnt-cart` waits for a ride with changes in `mine/in_way.rs` and `track/sheet.rs`: tell me before touching those.

## Read now

This file; `notes/rounds/W-requirements.md`; the top of `notes/rounds/mine-5.md`. Code: `crates/minecart_gen/src/mine/start.rs`, `places.rs` around the doors (about 400 to 545), `clear.rs`. In `X:\Games\minecart-wall-and-floor\notes\rounds\wall-and-floor.md`, "What stays" (read only) has how unheld track was counted.

## If it cannot be done

Say which mistake stays possible and why, and what a redo in play would cost instead.
