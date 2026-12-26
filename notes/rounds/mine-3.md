# `mine-3`: the first kilometre

Pane `impl-mine-3`, begun in the night of 2026-12-25 ahead of its grill (Opus 5.6, high effort; worktree `X:\Games\minecart-impl-mine-3`). The brief: `night-panes.md`, "`impl-mine-3`"; the round: `notes/PLAN.md`, `mine-3`. **The user is away; what they should answer is under "For the user".**

## Where it stands (2026-12-25, morning: at rest, the user asked to slow down)

- **Done and on main:** two places joined at their door, `--mine one` and `--mine two`, what can be seen goes on through a door, the rock drawn a little cheaper. Nothing of mine is half done or waits to land.
- **To ride:** `ride.cmd` in `X:\Games\minecart-impl-mine-1`, numbers 4 and 5 (6 and 7 with the ways to choose). This pane's own start files, its build and its page of pictures went with its folder (closed 2026-12-25, evening).
- **Not begun, waits for the user's words:** a fresh build; the stutter and the start by the clock on a quiet PC; lanes and obstacles (step 4). The questions are under "For the user".

## In short

You can go out of one place of the new mine through the door into the next, as they really lie beside each other. The door cannot be seen: rails, floor, walls and roof run through it.

- **Step 1, two places joined at a door they share: done**, looked at with the headless camera.
- **Step 2, the ride in the game (`--mine one`, `--mine two`): done**, ridden by the bot past the end of a lap, looked at in pictures. How smooth it runs and how long it digs is still to be measured on a quiet PC.

## Step 1: two places joined (2026-12-25)

`gen/mine/joined.rs`. Every place is dug by itself and is solid rock past its own walls. So the rock of two is simply **open wherever one of them is open**, and their lines go into one list, joined where one ends in a door and another begins in it. Nothing is moved or turned.

Looked at: 14 doors of nine mines (`examples/doors.rs`), by an opening that two caves share and through a floor among them.

- Rails go on to 2 mm at worst, the same heading and slope.
- Floor, walls and roof have no step at the door. On both sides it is a straight drift.
- The two places are open to each other at the door and nowhere else; the nearest two tracks of two places came to each other was 12.8 m.
- The game's supports, asked again on the joined rock, hold all they held alone; no timber stands in the other place's way.

**A door "by an opening two caves share" is no opening today:** 10 m of rock stay between the two hollows, and the track goes through in a drift like any other. Nothing is wrong with it. A real opening, one cave seen from the other, would be something new to dig (question 4 below).

**The check:** `tests/mine_ride.rs` rides both mines from end to end.

## Step 2: the two rides

Both are more than a kilometre, one line in each place, and lead back to their beginning through a drift with a timber doorway, as in `--place`.

| | From | Into | Length | Looks big | Other tracks in view, on average |
|---|---|---|---|---|---|
| `--mine one` | a shaft | a chasm | 1,112 m | 37 percent | 2.0 |
| `--mine two` | a chasm, through its floor | a tangled cave | 1,374 m | 53 percent | 2.4 |

**Which is which, only here and not in the game:** *two* was picked, as the best of five pairs of places near the ones that can be ridden already. *One* was drawn blindly by a rule fixed before anything was looked at: mines 101, 102 and so on, in each the first door between two different kinds of place, and the first ride with a single line in each place that is longer than 1 km. That was mine 106. (101, 103: only over switches; 102, 104, 105: shorter.) The other blind ones looked big for 2 to 45 percent of the way, so a ride through a shaft and tunnels can be nearly all tunnel.

`examples/mine_rides.rs` finds the rides over any places that have doors into each other.

## In the real game (2026-12-25, without a window, the bot driving)

- Both rides go through the door with nothing wrong to be seen at it. Both were followed past the end of a lap into the next; the change-over cannot be seen in the pictures.
- **Stutter: not judged yet.** Every run was made on a full PC, at low priority. Frames over a second long, in runs one after another: `--place chasm` 50, `--mine one` 12, `--mine two` 30, `--place chasm` 21; with the newer build one 1, two 26, chasm 22. The older ride varies as much by itself as the new ones differ from it, so these numbers say nothing about the new rides, neither good nor bad. To be measured on a quiet PC.

### On top of `mine-far-rock`: what can be seen goes on through a door

The game draws only what can be seen from the rails. A look now goes on in the next place where it comes to a door (`rock::look`): one place's rock ends 2.5 m past it. Checked against the rock itself, for looks through the door from both sides; the check was seen to fail with looks that end there. From random spots of the camera 4 of 930,000 looks at rock find it hidden, and 12 of 37,000 at rails. Shown at a time: 16 and 22 percent of all there is. **Triangles in view: 476,000 at most in ride one and 473,000 in ride two** (the limit is 500,000).

### The start, and what `mine-5` can expect

By the clock the window took 73 to 498 s to open, which only shows how full the PC was. So the processor time was counted, which the load changes less (2026-12-25; `examples/start_cost.rs` prints a line per step):

| Seconds of processor time | `--mine one` | `--mine two` |
|---|---|---|
| Laying the tracks (`mine-chores` made it quicker) | 2 | 2 |
| Digging | 33 | 41 |
| Drawing the rock | 36 | 47 |
| Meshes, track, the triangle budget | 3 | 5 |
| Finding out what can be seen (`Sights::new`) | 53 | 54 |
| **Together** | **128** | **149** |

Shared over twelve cores that is 11 to 12 s at best, on an empty PC; the aim is ten. Most memory in use: 1.2 and 1.8 GB.

- **Drawing the rock:** each place was asked about every spot of the other, and far from its own grid it works a spot out anew. Now it is asked only within its reach: 31 to 28 s and 49 to 37 s in the same count, the picture the same to the last bit.
- **What can be seen:** 20 s with the rails alone; the rest seems to go into looking at every beam of what is not seen yet. `mine-far-rock` has the numbers.

**For `mine-5`, the next place dug while riding:** a place takes about 17 to 21 s of processor time to dig and 46 to 53 s to build. It is ridden through in 30 to 40 s. So one place ahead fits only if two or three cores work on it all the time, and the building has to become cheaper first. Every place is dug by itself already. Its rock is drawn as one with its neighbour's today, and the looks go through the door: for one place at a time, the chunks at a shared door and what is seen through it need both.

### Still to do

1. Frames a second and the time to the window by the clock, on a quiet PC, beside `--place chasm`.
2. The building made cheaper, if the start is too slow for the user.

## My choices, for the user to say no to

- The way is fixed. Switches are drawn and do nothing yet (as recommended in the plan).
- A drift at a door between two places is always flat and timbered: neither place knows what the other made of its side, and a round side against a flat one would be a step. (`mine-passages` built it; six doors joined again on it, both sides meet. The wall steps back a little 1.6 m before and after the door: told to `mine-passages`.)

## For the user

After the ride:

1. Do the caves look big?
2. Do you notice the other people's tracks?
3. Does it feel like going round in circles? Does it feel like a grid?
4. Should you sometimes see from one cave straight into the next, through a big opening in the wall? Today there is always a drift between two places.
5. The great halls and sky cuts of today's game: do they go with the old mine?
6. Go on, change something, or stop? This is the planned point for that.
