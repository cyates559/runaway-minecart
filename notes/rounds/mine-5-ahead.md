# `mine-5`, the part begun ahead (`impl-mine-5`, 2026-12-25): digging ahead of a cart, without a picture

Pane `impl-mine-5`, begun on 2026-12-25 ahead of its grill (Opus 5.6, high effort; worktree `X:\Games\minecart-impl-mine-5`). The brief: `night-panes.md`, "`impl-mine-5`"; the round: `notes/PLAN.md`, `mine-5`. **The user is away.** Built is only what any version needs and what needs no picture; nothing in the game has changed. What the user should answer is under "For the grill".

## Where it stands (2026-12-25, 10:00)

- Everything below is built and committed on the branch `impl-mine-5`, **not on main**: the user asked to slow down, so the landing was taken out of the queue. Nothing in the game has changed.
- The lint and the tests of the net pass (`ahead`, `net`, `choose`, `net_cart`, on zeus); the whole test run has not been made. It has to go on top of main first.
- Open: the ride by the real clock was stopped after four of its ten minutes; the door with no track behind it is not mended. Nothing is running.

## In short

- **The mine goes on for ever, in a program without a picture.** A driver rides on and on through places that are dug ahead of it on spare threads and forgotten behind it: 46 rides of 10 km in 23 mines. The track went on at every door, nothing jumped at a joint, and the number of places held stayed level, six at most (tracks alone, dug 900 m ahead).
- **In the 24th mine a ride came to a real dead end** (mine 4, after 9 km): a door behind which no track begins. At the game's settings 1 place in 800 has such a door. Not mended; "Found on the way", 1.
- **The same place is there however you come to it:** two rides through one mine that choose differently, on one and on three threads, were given the same places to the last digit.
- **Whether it can be done while you ride hangs on what a place costs**, and that is too much today: below.

## How far ahead (step 1)

Reckoned by `examples/ahead_reckon.rs`: rides by chance over the real net of the mines, by the clock, the digging counted by a table of measured times (one core of zeus, an i5-7400; Gaia is by its clock about a third quicker, not measured). "Spare" is how many seconds a place was ready before the cart came to its door.

**With the rock as it was on the evening before** (lines and rock 12 s in the middle, 34 at worst), 100 mines, 4 minutes each:

| Spare threads | Dug ahead | One place in a hundred had less spare than | In the middle | Too late |
|---|---|---|---|---|
| 1 | 1,200 m | 31 s too late | 26 s | 9.9 % |
| 2 | 600 m | 3 s too late | 20 s | 3.9 % |
| 2 | 900 m | 6 s | 33 s | 0.3 % |
| **2** | **1,200 m** | **9 s** | **44 s** | **0.1 %** |
| 2 | 1,500 m | 9 s | 52 s | 0.1 % |
| 3 | 1,200 m | 18 s | 48 s | 0.0 % |

- **1,200 m, about a minute of riding, is far enough**; farther ahead only digs more for nothing. It is the setting in `ahead::Reach`; tracks are laid 1,800 m ahead, since they cost a twentieth of the rock and only they show which places come next.
- **Which first:** the nearest. "What you come to if you do nothing" first is no better, "down first" is worse (1.7 % too late in place of 0.1).
- **Dug for nothing:** 43 of 100 places, because you ride only one way out of each switch.
- **Held at once:** six places with rock on average, 13 at most, and the tracks of up to 26.
- **On a PC half as quick as zeus** two threads are late for 23 places in a hundred, three for 8.
- **Before the ride begins** 18 s of digging in the middle and 48 at worst, on two threads, if everything within 600 m is to be there. If only the first place is, 3 in 100 come too late.

**Two things have to become cheaper before this can go into the game:**

1. **The rock.** Since the passages are round or timbered (`b726ae3`) it takes three times as long to dig: the same 48 places 36 s in the middle and 157 at worst, in place of 10 and 28, on a zeus that others used too; by processor time, over eight of them, 3.0 times. `mine-chores` works on it; the aim is 8 s in the middle and 25 at worst, lines included.
2. **What is seen of a place**, the meshes and the looks that find out what can be seen: 48 to 60 s of processor time (`mine-3.md`). With that on top of the older rock, six threads are late for more than half of the places. At 12 s, three threads are late for 2 in 100 and four for 1. So it has to come down to about a fifth, or be done for what is near only.

**With today's rock, and with what `mine-chores` aims for** (24 mines, 4 minutes each, 1,200 m ahead; without what is seen of a place, point 2):

| Spare threads | Today's rock: too late | The aim: too late | The aim: least spare |
|---|---|---|---|
| 2 | 56 % | none | 14 s |
| 3 | 34 % | none | 18 s |
| 4 | 24 % | none | 18 s |
| 6 | 15 % | none | 18 s |

- **With today's rock it cannot be done while riding**, on however many threads. With the aim two threads are enough, and the start takes 15 s in the middle and 34 at worst.
- Today's times were measured by the clock while others used zeus, so they are somewhat too high (3.4 times the older ones, against 3.0 by processor time).

## The digger (step 2)

`gen/mine/ahead.rs`. For whoever brings it into the game:

- **`Ahead`** keeps the net and the places in step with a ride. `begin` asks for the first place; `before` for what a cart that is to start there needs; then every frame or so `ride(ways, track, s)`: it takes in what is done, asks for what is next, lets go what nobody can come to any more, and says what is new and what is gone. `net()` is what `Ways::maintain` lays on, `place(id)` has the lines and, once dug, the rock.
- **Lines first, then rock, the nearest first** (`next`); what to dig is asked anew each time, so a choice at a switch changes the order at once. A place being dug is finished, never begun twice.
- **It takes as many cores as it has threads and no more.** The rock used to share itself out over every core; inside `camera::alone` it does not. The threads have the usual priority: the game may want to lower it.
- **`wrong`** has the places no cart could ride and those whose digging broke off. They are not asked for again, and the ride goes on.
- A place's rock takes about 45 MB by its grids, reckoned; the triangles come on top.

## The endless driver (step 3)

- `tests/ahead.rs`, in the gate: two mines, two rides of 2 km each, dug with few tries and without rock; and one place with its rock, dug on a spare thread and on all cores. 15 to 45 s each on a full PC.
- By hand, `many_mines_have_no_end`: `MINES=1-24 KM=10 cargo test --release -p minecart_gen --test ahead -- --ignored --nocapture`. About five minutes in four parts on zeus.
- In those 460 km the two rides of a mine were given 193 of the same places and came to 96 of the same switches, 39 of them by ways of different length: the same places, the same rails.
- `examples/ahead_ride.rs` rides by the real clock at the game's settings with the rock really dug.
- **Seen to fail** with threads that dig by other settings, and with places that are never let go.

**A ride by the real clock**, mine 1, two threads on zeus, the rock really dug at the game's settings (as it was before the passages), stopped after four of ten minutes: eight places come to, none late, each there for 27 to 50 s before the cart was; three or four places with rock held and 360 to 590 MB of memory, without triangles. One ride, too short to prove the table.

## Found on the way

1. **A door behind which no track begins.** The place above leads a track through it, the place below found no way on from there (`Dug::unserved`, a door in). 1 of 800 places at the game's settings has one (mine 4, place (3, 0, 3); the long ride met another, place (3, -1, 13), dug with few tries), 7 with the few tries of the tests. A cart would ride into rock. `Ways::held` shows it as soon as the lower place's lines are known, 1,800 m ahead, so there is time; what to do is question 4.
2. **At a switch, ask from the track that is laid, not from where the cart is.** Right after it has taken a way to the side, a cart still stands on the end of the line it leaves. My first digger asked for the wrong places there and the ride stood still for good.
3. **A place that is not wanted is dug again and again** if the rule and the net disagree about it: that is how the dead door first showed itself. A test holds it now.
4. **The net refused a whole place over a third of a millimetre** (mine 23, place (1, 5, 10), dug with few tries): a track left another 0.3 mm before the end of a bend, and nothing may leave in a bend. Within a millimetre of a joint it is now taken to be the joint (`net.rs`, after a word with `impl-mine-4`). The rides of `--mine` cut their tracks in `ride.rs`, which still refuses such a spot; that is `impl-mine-3`'s file and no ride in the game has one.

## For the grill

1. **Always fresh, or some hundreds of places made beforehand?** Fresh costs two to four cores all the time you ride and a start of about 20 s. Prepared ones cost nothing while you ride, but sooner or later you would meet a place again, against *"never the same mine twice"* (SPEC section 1), and every change of the rock means making them again. Recommended: fresh, and look again once the rock and what is seen of it are cheaper.
2. **When a place is late after all?** (a) Ride slower: felt, and it takes from the player what they are playing for. (b) A longer drift before the door: cannot be added any more, the track there is laid and seen. (c) The way is closed in time: before the last switch that leads elsewhere the way to the late place gets a buffer stop. It costs a choice, not speed, but where there is no other way it does not help. (d) The game waits, as it does at the start. Recommended: (c), and (d) where there is no other way.
3. **How long may the start take?** About 20 s on two threads until everything within 600 m is there; much less with all cores, since nobody rides yet.
4. **The dead door** (1 in 800 places): a buffer stop before it where another way is left, or the place is dug again until every door has a track? Recommended: the second; it is a fault of the digging. It changes such places, so it should go in when no place you are to ride hangs on it.

## My choices, to say no to

- 1,200 m for rock and 1,800 m for tracks; two spare threads as the default of the programs here.
- Places are forgotten as soon as no way leads to them and no laid track lies in them (150 m behind the cart). If they are wanted again they are dug again, the same.
