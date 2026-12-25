# `tunnel-pictures`: three ideas for the tunnels, as pictures to compare

**Where it stands:** brief written 2026-12-25 by `orchestrator`; a new pane `tunnel-pictures` (Opus 5.6, high effort, the user's word of 2026-12-25). Keep this line true.

## The user's words

After riding the cave and the chasm on 2026-12-25:

*"I think I see what you did to make the rock "less thin" and less blocky overhead, you made a circular(tube-shaped) clearning around the track... you used a square one for the timbered frame sections... it's better but it's too round/square in some spots and should feel more noisy... the round sections either need to feel like a natural cave or like something bored out the circular hole... a bore would be a bit less perfect... maybe it's close enough, but for small overhead sections, it felt too round... not man-made or natural... not sure how to solve that issue we should chat about it."*

The direction they said yes to in outline (`DECISIONS.md`, 2026-12-25), each still theirs to change once they see it:

- **Short bits of rock overhead** look natural: an uneven hole.
- **Long tunnels** look blasted by miners: flat floor, arched roof, rough walls, a small step every few metres.
- **Timbered ones** keep straight timber, with rough rock behind it.

*Pictures to compare before anything is built.*

## What is known

- A round passage today has bumps of 22 cm that are 5 m wide (`UNEVEN` in `gen/mine/rock/pass.rs`), so it reads as a pipe. Short passages under thin rock are always flat and timbered. How today's passages are made: `notes/rounds/mine-passages.md`.
- Rock is drawn in cells of 0.8 m near by. Nothing finer than that shows without more triangles. Whether more triangles are allowed is being measured by another pane (`notes/rounds/detail-cost.md`); so show each idea **in today's cells and in cells half that size**, and say which idea needs the finer ones to read at all.

## The job: pictures, no code for the game

For each of the three ideas, **one spot, the same camera, today beside the idea**, seen as the rider sees it (from the cart, with the cart's lamp and the mine's lamps), and once from outside so the shape can be read. Take spots the user has ridden: the tangled cave and the chasm (`notes/rounds/mine-2.md` says how to get there). Where an idea can be read two ways (how rough, how big the steps), show two strengths, not more.

You may change whatever you like on your own branch to make the pictures (`examples/rock_view.rs` draws a place with the game's own timber and lamps). None of it lands.

## It ends in

**A page**, `screenshots/tunnel-pictures/index.html` in your folder: five plain lines first (what they said, what each idea is), then for each idea today and the idea side by side, large. Plain words; any word they have not used themselves is explained where it first stands. No question dialog: tell me (`tell.ps1 orchestrator`) when the page is there, and I put it before them.

## What has to stay true

- Nothing of the game's code lands; what lands is this file with your findings at the top (what each idea would take to build, what it would cost in triangles, what you would not do).
- The look is the user's to design. Draw what they described; where you had to choose, say so on the page as "my choice, say no".
- Nothing is taken from anybody else's work: no reference pictures.

## Read now

This file; `notes/rounds/mine-passages.md`; `notes/PROCESS.md`, "The orchestrator"; `notes/PROCESS-gaia.md`, "Building" and "The user plays on this machine".

## If it cannot be done

If an idea cannot be drawn without building most of it, draw the other two, and tell me what the third would take.
