# `same-curves`: why the ride repeats itself, and more variety to ride

**Where it stands (2026-12-26, 22:50, orchestrator):** briefed; a fresh pane starts for the night (Opus 5.6, high effort: the user's word). Keep this paragraph true, with where you are.

## The user's words (`notes/DECISIONS.md`, 2026-12-26, 22:30)

After 60 km in the endless new mine in one evening:

- *"I'm impressed so far but everything to me is still open to being changed as long as it meets the requirments we've agreed upon... I'd say we've met/exceeded the requirements in a lot of ways, but I can see some flaws ... the general vibe is a bit repetetive, we get a lot of the same curves"*
- *"we could use more randomness like minecraft if possible anyways"*
- From the same rides: *"are these the only type of crossovers? I feel like the crossovers are pretty sparse so far from what I've seen"* and *"jumps seem pretty rare"* (one jump in 23 km).
- For the night: *"try as many of them as you reasonably can overnight"*.

Older words that hold (look them up, do not trust my summary): the mix they hear, *"the whole ride I'm encountering occasional or sporatic obstacles, jumps, sharp turns, decision points, an occasional level crossing"*; the ride must not feel like a grid; the map has no direction, *"Spaghetti comes to mind"* (`notes/rounds/W-requirements.md`).

## The job

1. **Find out, by reading and by looking, why it repeats.** How a line of the new mine gets its shape (which pieces, which radii, lengths and slopes, chosen how), per kind of place. Show it the way they would see it: a few rides' worth of track drawn from above and from the side, and a plain list "this is what a line is made of today, and how often". One count per statement, no more.
2. **Try more variety, switchable, on your branch:** two or three ways, each said in one plain sentence (for instance: more kinds of bend and a wider spread of radii; longer shapes that take several pieces, such as a spiral down, a sweeping S, a drop into a bend; places that each lean to a character of their own). The pieces the old game has (helix, crest, banked sweeper, S-bend, drop) are there to use. Nothing new that has a look of its own: no new obstacle, no new prop.
3. **Something to ride:** one file to double-click, `ride-endless-curves.cmd` in your folder, its own copy of the game (read `X:\Games\minecart-endless-2\ride-endless.cmd` for how), with your best way on; ridden hidden by you from that very file for ten minutes first: no place refused or late, no crash, the cart stays on the rails at the pace the game gives it.
4. **A page**, `screenshots/same-curves/index.html`: five plain lines first (what they felt, why it is so, what each way changes, what it costs), then today's lines beside each way's, drawn from above, then pictures from the cart, then the questions you would have the orchestrator ask, each with your answer.

Crossovers and jumps: say in the page what decides how many there are today and what one line of change would do. Build no more of them tonight: they belong to the round `mine-6` and its grill.

## It ends in

The ride file and the page, and a message in the orchestrator's tell file: what you found, what you could not do, the questions. **Nothing lands** (the user: what changes the look is ridden first).

## What has to stay true

- The requirements in `notes/rounds/W-requirements.md`; ride down only; every switch works; the same mine from the same seed on every machine and by every way to a spot (`tests/ahead.rs`, the marks).
- No place refused or late in your hidden rides; the wait before a ride not longer than today.
- Generation stays free of Bevy.

## Others, and whose files

- `rock-support` builds D tonight (timber on rock, what holds a track over tracks) on its own branch: **it owns which lines run over which, the supports and the rock; you own the shape of a line.** Where the two meet, ask through the orchestrator.
- `endless-2` lands mends of faults on main tonight; take main under you when it does.
- One build of the game at a time on Gaia: `scripts\cargo.ps1` (`notes/PROCESS-gaia.md`, "Building"). If a game of the user's runs out of any `target\ride` folder, stop your builds and games until it is closed.
- You share the weekly usage limit: commit working steps early, keep runs small.

## Read now

This file; `notes/rounds/W-requirements.md`; PLAN, `mine-6` (what waits for its grill); the top of `notes/rounds/mine-5.md` (how the endless ride is started). Search `notes/rounds/mine-1.md` and `mine-2.md` for how lines are laid; do not read them whole.

## If it cannot be done

Bring the research and the drawings of today's lines, say what stopped the rest, and what you would need. If your context is summarized twice: where you stand at the top of this file, commit, tell the orchestrator, hand the same job to `same-curves-b` (Opus 5.6, high effort).