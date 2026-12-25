# `mine-4`: every switch works

Pane `impl-mine-4`, begun in the night of 2026-12-25 ahead of its grill (Opus 5.6, high effort; worktree `X:\Games\minecart-impl-mine-4`). The brief: `night-panes.md`, "`impl-mine-4`"; the round: `notes/PLAN.md`, `mine-4`. **The user is away; what they should answer is under "For the user".** There is nothing to see yet: this is the part without a picture.

## In short

A cart can choose its way at every switch of the new mine, through a door into the next place, and come to one track by two ways. A driver program has ridden every line and taken every way out of every switch over two pairs of places and a tunnel ground with lanes; the game's own cart, simulated, has done the same.

- **Step 1, the net: done** (`gen/mine/net.rs`).
- **Step 2, the driver: done** (`gen/mine/drive.rs`, `tests/net.rs`, and with the real cart `minecart_sim/tests/net_cart.rs`).
- **Step 3, counted for the grill:** under way (`examples/net_rides.rs`).
- **Step 4, in the game:** waits for `impl-mine-3` (`app/place.rs`).

## How it works

- **A line of a place is the real track.** It is there once. What is drawn, dug and held goes by the line and the metre along it (`Rail`), never by which way anybody came.
- **A way is what the cart rides** (`Ways`): segments of the game's `Track` that lie on the lines and are marked "only ridden" (`Show::Ridden`, from the lanes of `yard-1`). Two ways to one track are two rows of segments on the same rails, each with metres of its own.
- **Laid two choices ahead**, 250 m at the least and 700 m where no choice comes. A way not taken is dropped; nothing is walled up, and the track it lay on stays.
- **Places are added and forgotten one by one** (`Net::add`, `Net::forget`); two find each other by the door they share. `Ways::held` says which door the laid track has come to without knowing what is behind, `Net::unknown` which come next and how far off they are: for `mine-5`.
- **Doing nothing stays on the line**; a way out needs a lean to its side.

**For step 4:** in the game `Ways::maintain`, `choose` and `drop_before` stand where the planner's `maintain`, `resolve` and `Track::drop_before` stand today (`app/track.rs`, `maintain_track`). `Ways::place` says where in the place the cart is. `Host::splits` and `Host::joins` say which tracks part and meet where, and to which side, for the drawing of the rails there.

## What the driver checked

At the game's own settings (the tests in the gate dig with fewer tries, by the same rules):

| | Lines | Ways out of switches | Rides |
|---|---|---|---|
| Mine 8, a chasm into a tangled cave (`--mine two`) | 18 | 24 | 29 |
| Mine 106, a shaft into a chasm (`--mine one`) | 15 | 18 | 23 |
| Mine 5, a tunnel ground with lanes | 13 | 19 | 22 |

- **Every metre of every line** was ridden and every way out taken.
- **At the joints** (nearly 4,000 looked at, also of ways not taken) the track is off by 3 mm at worst; heading, slope and bank go on exactly.
- **What is laid lies on the lines** to a centimetre.
- **Two ways, one track:** 103 times the same track was laid by two ways at once, and 40 spots were come to by another way than before: the same rails under the cart.
- **The simulated cart**, leaning at the switches as a player does, rode 105 km in the easy mode and in Physical and never came off, at 16.7 to 20.5 m/s. It stopped only at the buffer stops of closed lanes.
- Planted faults and real ones that the checks have caught: a switch moved by a metre; lines nobody began a ride on; a switch that stood on neither of two segments because of the last digit of a number.

## Found on the way

1. **A switch can stand right behind a bend.** In mine 5 one is 1.25 m past the end of a tight curve. In the easy mode a rider who only holds the lean the curve asks for is sent to that side. The generator asks for straight track after a switch, not before one (`lines/links.rs`, `seats`). Question 1.
2. **Today's game had a fault of the same kind as the lanes' camera:** past a switch that is still open, the track answered with whichever way's piece began last, not with the one the cart takes if nobody leans. So the camera could look along the wrong way for a moment. Mended (`Track::segment_at`), with a test that failed before.

## For the user

1. **May switches keep a little distance from the bend before them**, so that the lean for the curve is not taken for a choice? Recommended: yes, half a second (10 m). It moves tracks in every place, so it is not built; it should go in when no place you are to ride hangs on it.

## My choices, for the user to say no to

- Doing nothing at a switch means straight on along the line you are on, in every place.
- 250 m laid ahead at the least, as in today's game.
