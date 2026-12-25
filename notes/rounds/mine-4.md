# `mine-4`: every switch works

Pane `impl-mine-4`, begun in the night of 2026-12-25 ahead of its grill (Opus 5.6, high effort; worktree `X:\Games\minecart-impl-mine-4`). The brief: `night-panes.md`, "`impl-mine-4`"; the round: `notes/PLAN.md`, `mine-4`. **The user is away; what they should answer is under "For the user".** To ride: "In the game" below, **after** the two rides of `mine-3`.

## In short

A cart can choose its way at every switch of the new mine, through a door into the next place, and come to one track by two ways. A driver program has ridden every line and taken every way out of every switch over two pairs of places and a tunnel ground with lanes; the game's own cart, simulated, has done the same.

- **Step 1, the net: done** (`gen/mine/net.rs`).
- **Step 2, the driver: done** (`gen/mine/drive.rs`, `tests/net.rs`, and with the real cart `minecart_sim/tests/net_cart.rs`).
- **Step 3, counted for the grill: done** (`examples/net_rides.rs`; "Counted" below).
- **Step 4, in the game: done** behind `--choose-ways`, on the two rides of `mine-3`; ridden by the bot without a window and looked at in pictures. Nobody has ridden it by hand.

## How it works

- **A line of a place is the real track.** It is there once. What is drawn, dug and held goes by the line and the metre along it (`Rail`), never by which way anybody came.
- **A way is what the cart rides** (`Ways`): segments of the game's `Track` that lie on the lines and are marked "only ridden" (`Show::Ridden`, from the lanes of `yard-1`). Two ways to one track are two rows of segments on the same rails, each with metres of its own.
- **Laid two choices ahead**, 250 m at the least and 700 m where no choice comes. A way not taken is dropped; nothing is walled up, and the track it lay on stays.
- **Places are added and forgotten one by one** (`Net::add`, `Net::forget`); two find each other by the door they share. `Ways::held` says which door the laid track has come to without knowing what is behind, `Net::unknown` which come next and how far off they are: for `mine-5`.
- **Doing nothing stays on the line**; a way out needs a lean to its side.

**For whoever lays the next mine:** in the game `Ways::maintain`, `choose` and `drop_before` stand where the planner's `maintain`, `resolve` and `Track::drop_before` stand today (`app/track.rs`, `maintain_track`). `Ways::place` says where in the place the cart is. `Host::splits` and `Host::joins` say which tracks part and meet where, and to which side, for the drawing of the rails there.

## In the game (2026-12-25)

`choose-one.cmd` and `choose-two.cmd` in `X:\Games\minecart-impl-mine-4` (or `minecart.exe --mine one --choose-ways`). Without `--choose-ways` the rides are as `mine-3` built them.

- **Lean to a side at a switch and you leave by it. Do nothing and you ride exactly the ride of `mine-3`.** No sign, no lamp, no new word on the screen; the length named there stays the known ride's, whichever way you take.
- **It never runs out.** Every way ends in a door behind which nothing is dug yet. From each of them (four in mine one, three in mine two) a drift leads back to the beginning, with a timber doorway, as from the end of the known ride. The nearest any comes to another track is 21 m.
- **One thing differs in mine one even if you do nothing:** the drift that closes the lap bends to the other side, so that all four fit.
- **How:** `gen/mine/choose.rs` (`every_way`). At the end of a drift back the places stand anew, turned and moved, as they do for the lap (`net::Stand`).

Checked in `tests/choose.rs`: doing nothing gives the known track to 2 cm and stands the places as the known ride does; 96 km by chance came round by every way out, with no jump over 3 mm. Seen to fail on three planted faults (coming round a bend too early, the old copy gone before the doorway, a lean that is not there). Two more budget tests hold every way to the 500,000 triangles (477,000 at most).

Ridden without a window, leaning at the switches: both mines more than two rounds by different ways, nobody came off. Mine two had one hitch over 0.1 s in two minutes on a quiet PC; mine one had 118, with other panes at work, so that says nothing yet.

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

## Counted

18 rides that choose by chance, 45 km in three mines from the first level down, about 41 minutes of riding; and 76 switches in 12 places looked at with their rock. The places were dug with fewer tries than the game's (`--full 1` for the game's), so take the numbers as sizes, not to the digit.

- **The track never ended ahead of the cart.** At the joints of these rides it was off by 5 mm at worst.
- **From one switch to the next: about 20 seconds** (380 m) in the middle. One in ten comes within 5.4 seconds, one in ten takes over 39; the shortest was 3.1, the longest 84.
- **A switch comes in sight late.** Half of them are seen less than 2.2 seconds before the points, one in ten less than 1.3. All the ways out are seen a little later still: 2.0 and 1.0 seconds. The tunnels are the worst (middle 1.5), lanes the best (3.8). Timber was not asked, so in the game it is rather less. Today's game shows a hazard 3.0 seconds ahead at the start and 1.2 at the hardest.
- **Nearly half the switches (46 of 100) have less than half a second without a bend before them.**
- **Three tracks at once are rare:** two switches in 45 km with three ways out, and two lines running in at one spot never happened. A line runs into yours about twice a kilometre.

Under load, with other panes testing: 85 to 115 s for each of the two new tests in the gate, nearly all of it digging.

## Found on the way

1. **A switch can stand right behind a bend.** In mine 5 one is 1.25 m past the end of a tight curve. In the easy mode a rider who only holds the lean the curve asks for is sent to that side (six rides, all at this one switch; in Physical none). The generator asks for straight track after a switch, not before one (`lines/links.rs`, `seats`). Question 1.
2. **Today's game could look along the wrong way.** Past a switch that is still open the track answered with whichever way's piece began last, not with the way the cart takes if nobody leans; in three tracks looked at, that was a spot 390 to 730 m away. The camera asks for it when it looks ahead. Mended (`Track::eval`), with a test that failed before. A first mend of mine was wrong and the gate stopped it. Three tests of the old rock (`density.rs`) had probed the wrong way by luck; they now name the way they probe, the same spots as before (the default way there is a spiral, which has no hall by the user's decision).
3. **For `mine-5`: two choices ahead is too short a warning for the digging.** The nearest unknown place was 242 m ahead when it was asked for, about 13 seconds, and a ride needs a new place at least every 600 m. One place took 6 to 34 s here at the game's settings on a busy PC, and far longer at low priority. Places have to be asked for well before the track is laid into them.

## For the user

1. **May switches keep a little distance from the bend before them**, so that the lean for the curve is not taken for a choice? Recommended: yes, half a second (10 m). It moves tracks in every place, so it is not built; it should go in when no place you are to ride hangs on it.
2. **How early must a switch be seen?** Half of them show themselves about two seconds before you are there. Recommended: ride it first (`mine-4` in the game), then decide whether switches need a longer view, or a sign or lamp before them. What such a sign looks like is yours to say.
3. **Is a choice about every 20 seconds right?** Recommended: judge it by riding.
4. Still open from the plan, and not to be judged without a picture: junctions at wider angles, a curve that joins two lines where they cross on the level, and how three tracks coming together read at speed. The last is rare enough to wait.

## My choices, for the user to say no to

- Doing nothing at a switch means straight on along the line you are on, in every place.
- 250 m laid ahead at the least, as in today's game.
- After a crash the ride begins at its beginning again, not where you were.
